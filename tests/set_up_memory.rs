// SPDX-License-Identifier: MIT OR Apache-2.0
//! When a server is set up, it keeps each file in memory once, never twice, and the headers once,
//! not once for each file. This test runs as a program of its own, because it reads the most memory
//! the whole program has ever used.

use std::fs;

use pocillator::File;
use pocillator::Settings;

/// The size of the one large file.
const FILE_BYTES: usize = 64 * 1024 * 1024;

/// The most extra memory the program may have used by the time the server is set up: the file once,
/// plus half as much again. A second copy of the file would make it twice the file.
const MOST_MORE_KIB: usize = 96 * 1024;

/// The most memory this process has used at any one time, in KiB (Linux calls it the high-water
/// mark).
fn most_memory_kib() -> usize {
    let status = fs::read_to_string("/proc/self/status").expect("the system tells of this process");
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("VmHWM:") {
            let number = rest.trim().trim_end_matches(" kB");
            return number.parse().expect("a number of KiB");
        }
    }
    panic!("the system tells no high-water mark: {status}");
}

/// How many small files there are, and how long the one header sent with each response is.
const SMALL_FILES: usize = 10_000;
const HEADER_BYTES: usize = 4096;

/// The most extra memory the program may have used by the time the server for the small files is
/// set up. The files, their names and their responses come to a few MiB. A copy of the header for
/// each file would come to at least 40 MiB.
const MOST_MORE_FOR_SMALL_FILES_KIB: usize = 16 * 1024;

/// How much the program's highest memory use went up, in KiB, while `set_up` ran.
fn more_memory_kib_during(set_up: impl FnOnce() -> Settings) -> usize {
    let most_before = most_memory_kib();
    let server = set_up().bind().expect("a free port");
    assert_ne!(server.port(), 0);
    most_memory_kib().saturating_sub(most_before)
}

/// We set up the small files first. The highest memory use can only go up, so if they came after
/// the large file, they wouldn't show.
#[tokio::test]
async fn settings_hold_the_headers_once_and_a_file_once_when_a_server_is_set_up() {
    let for_small_files = more_memory_kib_during(|| {
        let files = (0..SMALL_FILES).map(|number| {
            let name = format!("file-{number}.txt");
            File::new(name, "text/plain", "tiny")
        });
        Settings::new(Vec::from_iter(files)).header("X-Long", "a".repeat(HEADER_BYTES))
    });
    let for_a_large_file = more_memory_kib_during(|| {
        let bytes = vec![b'a'; FILE_BYTES];
        Settings::new([File::new("large.bin", "application/octet-stream", bytes)])
    });

    let most = MOST_MORE_FOR_SMALL_FILES_KIB;
    assert!(for_small_files <= most, "{for_small_files} KiB more");
    assert!(
        for_a_large_file <= MOST_MORE_KIB,
        "{for_a_large_file} KiB more"
    );
}
