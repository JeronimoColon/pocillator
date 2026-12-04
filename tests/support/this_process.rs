// SPDX-License-Identifier: MIT OR Apache-2.0
//! How many files this process has open, and how much memory it uses. A test that counts them runs
//! as a program of its own, because anything else running in the same program would be counted too.

use std::fs;

/// How many files this process has open, counting its sockets.
pub(crate) fn open_files() -> usize {
    fs::read_dir("/proc/self/fd")
        .expect("the system lists this process's open files")
        .count()
}

/// How much memory this process uses for itself, in KiB, not counting the program's code and other
/// files.
pub(crate) fn memory_kib() -> usize {
    let memory = fs::read_to_string("/proc/self/smaps_rollup")
        .expect("the system tells this process's memory");
    for line in memory.lines() {
        if let Some(rest) = line.strip_prefix("Anonymous:") {
            let number = rest.trim().trim_end_matches(" kB");
            return number.parse().expect("a number of KiB");
        }
    }
    panic!("the system tells no anonymous memory: {memory}");
}
