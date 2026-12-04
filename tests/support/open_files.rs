// SPDX-License-Identifier: MIT OR Apache-2.0
//! Leaves a test's process with no room to open another file, so that the system won't give it a
//! socket for a connection either. The limit covers the whole process, so a test that uses this
//! sits alone in its file: each file under `tests/` runs as a program of its own.

use std::fs::File;
use std::process::Command;

/// Enough room for the few files a test keeps open, with some to spare.
const OPEN_FILES_ALLOWED: usize = 64;

/// Lets this process open [`OPEN_FILES_ALLOWED`] files and no more.
pub(crate) fn allow_few_open_files() {
    let status = Command::new("prlimit")
        .arg(format!("--pid={}", std::process::id()))
        .arg(format!("--nofile={OPEN_FILES_ALLOWED}:"))
        .status()
        .expect("prlimit starts (it is in util-linux)");
    assert!(status.success(), "{status}");
}

/// Opens files until this process can't open any more. Once they're dropped, it can open files
/// again.
pub(crate) fn every_file_this_process_may_open() -> Vec<File> {
    let mut files = Vec::new();
    while let Ok(file) = File::open("/dev/null") {
        files.push(file);
    }
    files
}
