// SPDX-License-Identifier: MIT OR Apache-2.0
//! The limits a server keeps, and their defaults. A program changes them through the settings in
//! `settings.rs`, which also explain what each one is for. This code uses only the standard
//! library.

use std::num::NonZeroUsize;
use std::time::Duration;

/// Worked out by the compiler, so it can't fail while the program runs.
const DEFAULT_CONNECTIONS: NonZeroUsize = NonZeroUsize::new(16).unwrap();

/// The limits a server keeps.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Limits {
    pub(crate) head_bytes: u64,
    pub(crate) connection_time: Duration,
    pub(crate) connections: NonZeroUsize,
    pub(crate) waiting_clients: u32,
    pub(crate) accept_retry_pause: Duration,
}

/// The safe defaults. Each one is part of what the library promises: it won't change in an update
/// that programs pick up on their own, without being asked.
impl Default for Limits {
    fn default() -> Self {
        Self {
            head_bytes: 8 * 1024,
            connection_time: Duration::from_secs(5),
            connections: DEFAULT_CONNECTIONS,
            waiting_clients: 16,
            accept_retry_pause: Duration::from_millis(250),
        }
    }
}
