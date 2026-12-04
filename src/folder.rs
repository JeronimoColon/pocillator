// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reading a folder into memory. This code uses the file system, plus `file.rs` and
//! `content_type.rs`.

use std::ffi::OsStr;
use std::fmt;
use std::fs;
use std::fs::DirEntry;
use std::io;
use std::io::Read;
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::path::PathBuf;

use crate::content_type::content_type_of;
use crate::file::File;

/// How many folders deep a file may sit inside the folder we read. Real websites never come close.
/// Our folder reader works its way down one folder at a time, and each level uses a little more
/// stack memory. So a folder tree a thousand levels deep (a hostile one, say) would use it all up
/// and crash the program.
const MOST_FOLDERS_DEEP: usize = 64;

/// Linux's flag for opening a file without waiting (`O_NONBLOCK`). The standard library doesn't
/// have a name for it. It's this number on the processors the library builds for (`lib.rs`),
/// according to the kernel's own list (`include/uapi/asm-generic/fcntl.h`), but a different number
/// on some processors we don't build for.
const WITHOUT_WAITING: i32 = 0o4000;

/// Reads every file in `folder` and its subfolders, ready to hand to
/// [`Settings::new`](crate::Settings::new).
///
/// All the files go into memory right away, however large they are, so changing them on the disk
/// later makes no difference.
///
/// Each file's name is its path inside `folder`, and its type comes from the end of its name
/// (`application/octet-stream` if we don't know the ending). We skip symlinks (shortcuts to other
/// files), hidden files and folders (their names start with a dot), and anything that's neither a
/// file nor a folder. `folder` itself may be hidden or a symlink.
///
/// We never follow a symlink, even one that someone puts in place of a file while we're reading
/// the folder. We check that every file we open is the one we saw when we listed the folder, and if
/// one isn't, we stop and return an error. To check, we ask Linux where the open file is, through
/// `/proc`, so `/proc` has to be there.
///
/// This reads from the disk, which can take a moment, so call it early, before your program gets
/// busy.
///
/// # Errors
///
/// Returns a [`FolderError`] if the folder, or anything in it that we don't skip:
/// - can't be read,
/// - has a name that isn't UTF-8 (no request could ask for it),
/// - was replaced while we were reading the folder, or
/// - is a folder more than 64 folders deep.
pub fn files_in(folder: impl AsRef<Path>) -> Result<Vec<File>, FolderError> {
    let folder = folder.as_ref();
    let real_folder = fs::canonicalize(folder).map_err(|cause| FolderError::new(folder, cause))?;
    let mut walk = Walk {
        real_folder,
        files: Vec::new(),
    };
    walk.add_files_in(folder, "")?;
    Ok(walk.files)
}

/// Why a folder can't be served: which part of it couldn't be read, and the reason.
#[derive(Debug)]
#[non_exhaustive]
pub struct FolderError {
    /// The folder or file that couldn't be read.
    pub path: PathBuf,
    /// Why it couldn't be read.
    pub cause: io::Error,
}

impl FolderError {
    fn new(path: &Path, cause: io::Error) -> Self {
        Self {
            path: path.to_path_buf(),
            cause,
        }
    }
}

impl fmt::Display for FolderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Printed with escapes, because a name may hold line breaks, or codes a terminal would
        // act on.
        write!(formatter, "cannot read {:?}: {}", self.path, self.cause)
    }
}

// The cause is already in the message, so we don't hand it out a second time as the error's
// source.
impl std::error::Error for FolderError {}

/// A folder we're in the middle of reading.
struct Walk {
    /// Where the folder really is, after following any symlinks in its own path. Each file's name
    /// is its path from here.
    real_folder: PathBuf,
    /// The files read so far.
    files: Vec<File>,
}

impl Walk {
    /// Adds the files in `folder`. Their names start with `place`, which is either empty or ends
    /// with a slash.
    fn add_files_in(&mut self, folder: &Path, place: &str) -> Result<(), FolderError> {
        let entries = fs::read_dir(folder).map_err(|cause| FolderError::new(folder, cause))?;
        for entry in entries {
            let entry = entry.map_err(|cause| FolderError::new(folder, cause))?;
            if !is_hidden(&entry.file_name()) {
                self.add_entry(&entry, place)?;
            }
        }
        Ok(())
    }

    fn add_entry(&mut self, entry: &DirEntry, place: &str) -> Result<(), FolderError> {
        let path = entry.path();
        let refused = |cause| FolderError::new(&path, cause);
        // What the entry itself is. We don't follow symlinks, so a symlink counts as neither a file
        // nor a folder.
        let kind = entry.file_type().map_err(refused)?;
        if !kind.is_file() && !kind.is_dir() {
            return Ok(());
        }
        let file_name = entry.file_name();
        let Some(file_name) = file_name.to_str() else {
            return Err(refused(name_is_not_utf_8()));
        };
        let name = format!("{place}{file_name}");
        if kind.is_dir() {
            // A name has one part for each folder, because no entry's own name can contain a
            // slash. So counting the parts tells us how deep we are.
            if name.split('/').count() > MOST_FOLDERS_DEEP {
                return Err(refused(is_too_deep()));
            }
            return self.add_files_in(&path, &format!("{name}/"));
        }
        let real_path = self.real_folder.join(&name);
        let bytes = read_listed_file(&path, &real_path).map_err(refused)?;
        let content_type = content_type_of(&name);
        self.files.push(File::new(name, content_type, bytes));
        Ok(())
    }
}

/// Reads the file that was listed at `path`, which must really be at `real_path`.
///
/// There's a short gap between listing a folder and opening its files. The listing tells us what
/// each entry is, but we open the file a moment later, by its name. If someone put a symlink in its
/// place during that gap, either at the name itself or at a folder above it, opening would follow
/// the symlink. So we ask the system where the opened file really is, and refuse it if it's
/// somewhere else or isn't a regular file. After that, we read from the file we opened, and never
/// look the path up a second time.
///
/// We open the file without waiting. Otherwise, if someone put a named pipe (a special file that
/// one program writes into and another reads from) in its place, we'd wait forever for a writer
/// that never comes. For a regular file, reading works the same either way.
fn read_listed_file(path: &Path, real_path: &Path) -> io::Result<Vec<u8>> {
    let mut opening = fs::OpenOptions::new();
    let mut file = opening
        .read(true)
        .custom_flags(WITHOUT_WAITING)
        .open(path)?;
    let told_at = format!("/proc/self/fd/{}", file.as_raw_fd());
    let opened_at = fs::read_link(&told_at).map_err(|cause| not_told(&told_at, &cause))?;
    if opened_at != real_path || !file.metadata()?.is_file() {
        return Err(was_replaced());
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn is_hidden(file_name: &OsStr) -> bool {
    file_name.as_encoded_bytes().starts_with(b".")
}

fn name_is_not_utf_8() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "its name is not valid UTF-8")
}

fn is_too_deep() -> io::Error {
    io::Error::other(format!("it is more than {MOST_FOLDERS_DEEP} folders deep"))
}

fn was_replaced() -> io::Error {
    io::Error::other("it was replaced while the folder was being read")
}

/// The error for when the system won't tell us where an open file is, because `/proc` isn't there,
/// for example.
fn not_told(told_at: &str, cause: &io::Error) -> io::Error {
    let reason = format!("cannot check the open file through {told_at}: {cause}");
    io::Error::new(cause.kind(), reason)
}
