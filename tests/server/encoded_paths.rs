// SPDX-License-Identifier: MIT OR Apache-2.0
//! Paths with some of their characters URL-encoded (`%20` for a space, for example).

use pocillator::File;
use pocillator::Settings;

use crate::support::NOT_FOUND;
use crate::support::Serving;
use crate::support::serve;

/// A server with files whose contents are their own names.
fn a_server_of(names: &[&str]) -> Serving {
    let mut files = Vec::new();
    for &name in names {
        files.push(File::new(name, "text/plain; charset=utf-8", name));
    }
    serve(Settings::new(files).bind().expect("a free port"))
}

#[tokio::test]
async fn server_serves_a_file_when_its_name_is_asked_for_encoded() {
    let rows = [
        ("/a%20page.html", "a page.html"),
        ("/caf%C3%A9.html", "caf\u{e9}.html"),
        ("/caf%c3%a9.html", "caf\u{e9}.html"),
        ("/index%2Ehtml", "index.html"),
        ("/%69ndex.htm%6C", "index.html"),
        ("/scripts%2Fstart.js", "scripts/start.js"),
        ("/100%25.html", "100%.html"),
        ("/a+b.html", "a+b.html"),
        ("/a%2Bb.html", "a+b.html"),
        ("/what%3F.html", "what?.html"),
        // It's decoded only once.
        ("/%2541.html", "%41.html"),
    ];
    let serving = a_server_of(&[
        "a page.html",
        "caf\u{e9}.html",
        "index.html",
        "scripts/start.js",
        "100%.html",
        "a+b.html",
        "what?.html",
        "%41.html",
        "A.html",
    ]);

    for (path, name) in rows {
        let answer = serving.answer_to(serving.get(path).as_bytes()).await;

        assert!(
            answer.starts_with("HTTP/1.1 200 OK\r\n"),
            "{path}: {answer}"
        );
        assert!(
            answer.ends_with(&format!("\r\n\r\n{name}")),
            "{path}: {answer}"
        );
    }
}

#[tokio::test]
async fn server_answers_404_when_an_encoding_is_broken() {
    let serving = a_server_of(&[
        "index.html",
        "100%.html",
        // What some of the paths below would turn into, if the server read them less strictly.
        "caf\u{e9}.html",
        "caf\u{fffd}.html",
        "page ",
        "page\u{2}",
    ]);

    for path in [
        "/index.html%",
        "/index.html%2",
        "/%",
        "/100%.html",
        "/index%2Ghtml",
        "/index%G2html",
        "/index%+Ehtml",
        "/index% 2Ehtml",
        "/index%%2Ehtml",
        "/index%252Ehtml",
        // Bytes that are not UTF-8.
        "/caf%E9.html",
        "/caf%C3.html",
        "/%FF",
        // A digit is missing.
        "/page%2",
    ] {
        let answer = serving.answer_to(serving.get(path).as_bytes()).await;

        assert_eq!(answer, NOT_FOUND, "{path}");
    }
}

/// A request has to encode such a character. Each row has a file's name written as it is, and the
/// same name encoded.
#[tokio::test]
async fn server_answers_404_when_a_path_holds_a_character_that_is_not_visible_ascii() {
    let rows = [
        ("a space", "/a page.html", "/a%20page.html"),
        ("a tab", "/tab\there", "/tab%09here"),
        ("a line feed", "/line\nfeed", "/line%0Afeed"),
        (
            "a carriage return",
            "/carriage\rreturn",
            "/carriage%0Dreturn",
        ),
        ("a bell", "/bell\u{7}", "/bell%07"),
        ("a delete", "/delete\u{7f}", "/delete%7F"),
        ("an accent", "/caf\u{e9}.html", "/caf%C3%A9.html"),
    ];
    let mut names = Vec::new();
    for (_what, as_it_is, _encoded) in rows {
        names.push(as_it_is.trim_start_matches('/'));
    }
    let serving = a_server_of(&names);

    for (what, as_it_is, encoded) in rows {
        let refused = serving.answer_to(serving.get(as_it_is).as_bytes()).await;
        let served = serving.answer_to(serving.get(encoded).as_bytes()).await;

        assert_eq!(refused, NOT_FOUND, "{what}");
        assert!(
            served.starts_with("HTTP/1.1 200 OK\r\n"),
            "{what}: {served}"
        );
    }
}

#[tokio::test]
async fn server_takes_a_plus_for_itself_and_reads_no_query_when_a_path_has_them() {
    let serving = a_server_of(&["a page.html", "what?.html"]);

    for path in ["/a+page.html", "/a%20page.html?", "/what?.html"] {
        let answer = serving.answer_to(serving.get(path).as_bytes()).await;

        assert_eq!(answer, NOT_FOUND, "{path}");
    }
}
