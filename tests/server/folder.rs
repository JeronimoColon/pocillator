// SPDX-License-Identifier: MIT OR Apache-2.0
//! Serving a folder.

use std::ffi::OsStr;
use std::fs;
use std::fs::Permissions;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::fs::symlink;
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::thread::JoinHandle;

use pocillator::File;
use pocillator::FolderError;
use pocillator::Settings;
use pocillator::files_in;

use crate::scratch_folder::ScratchFolder;
use crate::support::DEADLINE;
use crate::support::HTML;
use crate::support::INDEX_HTML;
use crate::support::NOT_FOUND;
use crate::support::SCRIPT;
use crate::support::START_JS;
use crate::support::Serving;
use crate::support::serve;

/// A server with everything in `folder`.
fn a_server_of(folder: &Path) -> Serving {
    let files = files_in(folder).expect("the folder can be read");
    serve(Settings::new(files).bind().expect("a free port"))
}

/// A folder with a page, and its script in a subfolder.
fn a_folder_with_a_page() -> ScratchFolder {
    let folder = ScratchFolder::new();
    folder.write("index.html", INDEX_HTML);
    folder.write("scripts/start.js", START_JS);
    folder
}

#[tokio::test]
async fn server_serves_a_folder_and_its_subfolders_with_types_from_the_endings_when_given_one() {
    let rows = [
        // Every file ending we know.
        ("index.html", HTML),
        ("old.htm", HTML),
        ("style.css", "text/css; charset=utf-8"),
        ("scripts/start.js", SCRIPT),
        ("scripts/deeper/module.mjs", SCRIPT),
        ("notes.txt", "text/plain; charset=utf-8"),
        ("notes.md", "text/markdown; charset=utf-8"),
        ("table.csv", "text/csv; charset=utf-8"),
        ("data.json", "application/json"),
        ("start.js.map", "application/json"),
        ("site.webmanifest", "application/manifest+json"),
        ("feed.xml", "application/xml"),
        ("paper.pdf", "application/pdf"),
        ("program.wasm", "application/wasm"),
        ("picture.svg", "image/svg+xml"),
        ("picture.two.png", "image/png"),
        ("photo.jpg", "image/jpeg"),
        ("photo.jpeg", "image/jpeg"),
        ("picture.gif", "image/gif"),
        ("picture.webp", "image/webp"),
        ("picture.avif", "image/avif"),
        ("favicon.ico", "image/vnd.microsoft.icon"),
        ("letters.woff", "font/woff"),
        ("letters.woff2", "font/woff2"),
        ("letters.ttf", "font/ttf"),
        ("letters.otf", "font/otf"),
        ("sound.mp3", "audio/mpeg"),
        ("sound.m4a", "audio/mp4"),
        ("sound.ogg", "audio/ogg"),
        ("sound.wav", "audio/wav"),
        ("film.mp4", "video/mp4"),
        ("film.webm", "video/webm"),
        // An ending in capital letters, and endings we don't know.
        ("PHOTO.JPG", "image/jpeg"),
        ("unknown.ending", "application/octet-stream"),
        ("no-ending", "application/octet-stream"),
        ("html", "application/octet-stream"),
        ("ends-with-a-dot.", "application/octet-stream"),
        ("folder.html/no-ending", "application/octet-stream"),
    ];
    let folder = ScratchFolder::new();
    for (name, _content_type) in rows {
        folder.write(name, format!("this is {name}"));
    }
    let serving = a_server_of(folder.path());

    for (name, content_type) in rows {
        let request = serving.get(&format!("/{name}"));
        let answer = serving.answer_to(request.as_bytes()).await;

        let start = format!("HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\n");
        assert!(answer.starts_with(&start), "{name}: {answer}");
        let end = format!("\r\n\r\nthis is {name}");
        assert!(answer.ends_with(&end), "{name}: {answer}");
    }
}

#[tokio::test]
async fn server_leaves_out_links_hidden_files_and_sockets_when_a_folder_has_some() {
    let elsewhere = ScratchFolder::new();
    elsewhere.write("outside.html", INDEX_HTML);
    let folder = a_folder_with_a_page();
    folder.write(".hidden.html", INDEX_HTML);
    folder.write(".hidden/page.html", INDEX_HTML);
    folder.write("scripts/.hidden.js", START_JS);
    let path = folder.path();
    symlink(
        elsewhere.path().join("outside.html"),
        path.join("link.html"),
    )
    .expect("a link to a file");
    symlink(elsewhere.path(), path.join("linked")).expect("a link to a folder");
    symlink("index.html", path.join("same.html")).expect("a link inside the folder");
    symlink("nothing-here", path.join("broken.html")).expect("a link to nothing");
    let _socket = UnixListener::bind(path.join("socket")).expect("a socket, which is no file");
    let serving = a_server_of(path);

    for path in [
        "/.hidden.html",
        "/.hidden/page.html",
        "/scripts/.hidden.js",
        "/link.html",
        "/linked/outside.html",
        "/same.html",
        "/broken.html",
        "/socket",
    ] {
        let answer = serving.answer_to(serving.get(path).as_bytes()).await;

        assert_eq!(answer, NOT_FOUND, "{path}");
    }
    let answer = serving
        .answer_to(serving.get("/index.html").as_bytes())
        .await;
    assert!(answer.starts_with("HTTP/1.1 200 OK\r\n"), "{answer}");
}

/// What's in the file outside the folder we serve.
const OUTSIDE: &str = "outside the folder";

/// The most rounds of swapping we try. The test stops at the first folder that's refused, which
/// happens about every third round. A run where no folder is refused would have tested nothing.
const MOST_SWAP_ROUNDS: usize = 500;

/// How the error message ends when a file was swapped while we read the folder.
const WAS_REPLACED: &str = "it was replaced while the folder was being read";

/// Something else that takes a file's place: where it is, and how we give it one more name.
type Other = (PathBuf, fn(&Path, &Path) -> io::Result<()>);

/// What the test shares with the thread that does the swapping.
#[derive(Default)]
struct Swapping {
    /// Set when the swapping should stop.
    is_over: AtomicBool,
    /// How many times every name has been swapped.
    turns: AtomicUsize,
}

/// On a thread of its own, swaps each of `names` in `folder` for a second name of `other`, then for
/// the file again, and so on, until it's told to stop. That second name is whatever `name_it`
/// makes: a symlink (a shortcut to another file) to `other`, or a hard link, which is a second name
/// for the same file. A name is never missing: what takes its place is made beside it under a
/// hidden name, and then renamed over it. The file itself is kept under a hidden name of its own.
fn keep_swapping(
    folder: &Path,
    names: &[String],
    (other, name_it): Other,
    swapping: &Arc<Swapping>,
) -> JoinHandle<()> {
    let folder = folder.to_path_buf();
    let names = names.to_vec();
    let swapping = Arc::clone(swapping);
    for name in &names {
        fs::hard_link(folder.join(name), folder.join(format!(".kept-{name}")))
            .expect("the file is kept under a second name");
    }
    std::thread::spawn(move || {
        let mut is_other = false;
        while !swapping.is_over.load(Ordering::SeqCst) {
            is_other = !is_other;
            for name in &names {
                let beside = folder.join(format!(".next-{name}"));
                if is_other {
                    name_it(&other, &beside).expect("the other, beside the file");
                } else {
                    let kept = folder.join(format!(".kept-{name}"));
                    fs::hard_link(kept, &beside).expect("the file again, beside the other");
                }
                fs::rename(&beside, folder.join(name)).expect("it takes the name's place");
            }
            swapping.turns.fetch_add(1, Ordering::SeqCst);
        }
    })
}

/// A folder of 100 files, each swapped for a name of `other` while the folder is read. We read it
/// once, on a thread of its own, so that if the reading never ends, we notice. Returns what
/// `files_in` gave back, and the names.
fn a_folder_read_while_its_files_are_swapped(
    other: Other,
) -> (Result<Vec<File>, FolderError>, Vec<String>) {
    let folder = ScratchFolder::new();
    let mut names = Vec::new();
    for number in 0..100 {
        let name = format!("file-{number}.txt");
        folder.write(&name, vec![b'a'; 64 * 1024]);
        names.push(name);
    }
    let swapping = Arc::new(Swapping::default());
    let swapper = keep_swapping(folder.path(), &names, other, &swapping);
    // After an even turn, every name is a file again, and the next turn swaps them. So the folder
    // is listed while they're files, and read while they turn into something else.
    while !swapping.turns.load(Ordering::SeqCst).is_multiple_of(2)
        || swapping.turns.load(Ordering::SeqCst) == 0
    {
        std::thread::yield_now();
    }

    let (reading, read) = mpsc::channel();
    let path = folder.path().to_path_buf();
    std::thread::spawn(move || reading.send(files_in(path)));
    let read = read.recv_timeout(DEADLINE);
    swapping.is_over.store(true, Ordering::SeqCst);
    swapper.join().expect("the swapping does not panic");
    let read = read.expect("the folder is read, or refused, before the deadline");
    let read = read.map_err(|error| {
        // The refusal names one of the files, by the path where it was listed.
        let named = names
            .iter()
            .any(|name| error.path == folder.path().join(name));
        assert!(named, "{error}");
        error
    });
    (read, names)
}

/// A file that's swapped for a symlink after the folder was listed would be opened through the
/// symlink. From the outside, only a race can try that: the swap has to land at just the right
/// moment. So we swap the names back and forth for as long as the folder is being read, in one
/// folder after another, until one is refused because of it. A folder that gets read anyway serves
/// nothing from outside it.
#[tokio::test]
async fn files_in_refuses_a_folder_when_a_file_is_swapped_for_a_link_meanwhile() {
    let elsewhere = ScratchFolder::new();
    elsewhere.write("outside.txt", OUTSIDE);
    let outside = elsewhere.path().join("outside.txt");
    for round in 0..MOST_SWAP_ROUNDS {
        let other: Other = (outside.clone(), |other, name| symlink(other, name));
        let (read, names) = a_folder_read_while_its_files_are_swapped(other);
        let files = match read {
            Ok(files) => files,
            Err(error) => {
                assert!(error.to_string().ends_with(WAS_REPLACED), "{error}");
                return;
            }
        };
        let serving = serve(Settings::new(files).bind().expect("a free port"));
        for name in &names {
            let request = serving.get(&format!("/{name}"));
            let answer = serving.answer_to(request.as_bytes()).await;
            assert!(!answer.ends_with(OUTSIDE), "round {round}: {name}");
        }
        serving.end().await;
    }
    panic!("no folder was refused in {MOST_SWAP_ROUNDS} rounds");
}

/// How many folders we read while their files are swapped for a pipe. If we opened the files the
/// plain way, reading one of the first folders would never end.
const PIPE_ROUNDS: usize = 40;

/// A named pipe, a special file that one program writes into and another reads from. Nobody writes
/// to this one, so opening it the plain way waits forever for a writer. When it takes a file's
/// place after the folder was listed, it mustn't hold up the reading: every folder is either read
/// or refused, and none of them keeps us waiting until the deadline.
#[test]
fn files_in_ends_when_files_are_swapped_for_a_pipe_meanwhile() {
    let elsewhere = ScratchFolder::new();
    let pipe = elsewhere.path().join("pipe");
    let made = Command::new("mkfifo").arg(&pipe).status();
    assert!(made.expect("mkfifo starts (it is in coreutils)").success());
    for _round in 0..PIPE_ROUNDS {
        let other: Other = (pipe.clone(), |other, name| fs::hard_link(other, name));
        let (read, _names) = a_folder_read_while_its_files_are_swapped(other);
        if let Err(error) = read {
            assert!(error.to_string().ends_with(WAS_REPLACED), "{error}");
        }
    }
}

/// The caller chose the folder by that name, even though it's a symlink.
#[tokio::test]
async fn server_serves_a_folder_when_it_is_named_by_a_link() {
    let folder = a_folder_with_a_page();
    let elsewhere = ScratchFolder::new();
    let link = elsewhere.path().join(".link");
    symlink(folder.path(), &link).expect("a link to the folder");
    let serving = a_server_of(&link);

    let answer = serving
        .answer_to(serving.get("/index.html").as_bytes())
        .await;

    assert!(answer.starts_with("HTTP/1.1 200 OK\r\n"), "{answer}");
}

#[tokio::test]
async fn server_answers_404_when_asked_for_a_folder() {
    let folder = a_folder_with_a_page();
    folder.write("scripts/index.html", INDEX_HTML);
    let serving = a_server_of(folder.path());

    for path in ["/", "/scripts", "/scripts/", "/.", "/scripts/.."] {
        let answer = serving.answer_to(serving.get(path).as_bytes()).await;

        assert_eq!(answer, NOT_FOUND, "{path}");
    }
}

#[tokio::test]
async fn server_serves_a_folder_as_it_was_when_it_has_changed_since() {
    let folder = a_folder_with_a_page();
    let serving = a_server_of(folder.path());

    folder.write("index.html", "another page");
    folder.write("new.html", "a new page");
    fs::remove_file(folder.path().join("scripts/start.js")).expect("the script can be removed");

    for (path, text) in [("/index.html", INDEX_HTML), ("/scripts/start.js", START_JS)] {
        let answer = serving.answer_to(serving.get(path).as_bytes()).await;
        let (_head, body) = answer.split_once("\r\n\r\n").expect("a head and a body");
        assert_eq!(body, text, "{path}");
    }
    let answer = serving.answer_to(serving.get("/new.html").as_bytes()).await;
    assert_eq!(answer, NOT_FOUND);
}

/// When `folder` is refused: the path the error names, and the error's whole text.
fn refusal_of(folder: &Path) -> (String, String) {
    let error = files_in(folder).expect_err("the folder is refused");
    (error.path.display().to_string(), error.to_string())
}

#[test]
fn files_in_names_what_it_cannot_read_when_it_is_no_folder() {
    let folder = a_folder_with_a_page();

    for path in [
        folder.path().join("nothing-here"),
        folder.path().join("index.html"),
    ] {
        let (named, text) = refusal_of(&path);

        assert_eq!(named, path.display().to_string());
        let start = format!("cannot read {path:?}: ");
        assert!(text.starts_with(&start), "{text}");
    }
}

/// The text may end up in a log, where a line break would start a new line, and a terminal may act
/// on the codes that come after an escape character.
#[test]
fn files_in_names_what_it_cannot_read_in_one_plain_line_when_its_name_has_other_characters() {
    let folder = a_folder_with_a_page();
    let path = folder.path().join("two\nlines \u{1b}[31m in red");

    let (named, text) = refusal_of(&path);

    assert_eq!(named, path.display().to_string());
    assert!(!text.chars().any(char::is_control), "{text:?}");
    assert!(text.contains("two\\nlines"), "{text:?}");
}

/// A user who can read everything (root, for example) can't run this test, because nothing would be
/// refused.
#[test]
fn files_in_names_what_it_cannot_read_when_a_file_or_a_subfolder_is_not_to_be_read() {
    for name in ["index.html", "scripts"] {
        let folder = a_folder_with_a_page();
        let path = folder.path().join(name);
        let permissions = fs::metadata(&path).expect("it is there").permissions();
        fs::set_permissions(&path, Permissions::from_mode(0o000)).expect("its mode can be set");

        let (named, text) = refusal_of(folder.path());

        fs::set_permissions(&path, permissions).expect("its mode can be set");
        assert_eq!(named, path.display().to_string());
        let start = format!("cannot read {path:?}: ");
        assert!(text.starts_with(&start), "{text}");
    }
}

/// The most folders deep a file may sit. We write the number out a second time here on purpose.
const MOST_FOLDERS_DEEP: usize = 64;

/// The name of a file that sits `depth` folders deep, each folder inside the one before.
fn a_name_this_deep(depth: usize) -> String {
    format!("{}page.html", "d/".repeat(depth))
}

#[tokio::test]
async fn server_serves_a_file_when_it_lies_as_deep_as_a_folder_is_read() {
    let folder = ScratchFolder::new();
    let name = a_name_this_deep(MOST_FOLDERS_DEEP);
    folder.write(&name, INDEX_HTML);
    let serving = a_server_of(folder.path());

    let request = serving.get(&format!("/{name}"));
    let answer = serving.answer_to(request.as_bytes()).await;

    assert!(answer.starts_with("HTTP/1.1 200 OK\r\n"), "{answer}");
}

/// Our folder reader works its way down one folder at a time, and each level uses a little more
/// stack memory. This far down, it would run out.
#[test]
fn files_in_names_a_folder_when_it_lies_deeper_than_folders_are_read() {
    let folder = ScratchFolder::new();
    folder.write(&a_name_this_deep(MOST_FOLDERS_DEEP + 1), INDEX_HTML);
    let too_deep = folder.path().join("d/".repeat(MOST_FOLDERS_DEEP + 1));

    let error = files_in(folder.path()).expect_err("the folder is refused");

    assert_eq!(error.path, too_deep);
    let end = "it is more than 64 folders deep";
    assert!(error.to_string().ends_with(end), "{error}");
}

/// No request could ask for it.
#[test]
fn files_in_names_a_file_when_its_name_is_not_utf_8() {
    let folder = a_folder_with_a_page();
    let path = folder.path().join(OsStr::from_bytes(b"not-\xff-text.html"));
    fs::write(&path, INDEX_HTML).expect("the file can be written");

    let error = files_in(folder.path()).expect_err("the folder is refused");

    assert_eq!(error.path, path);
}
