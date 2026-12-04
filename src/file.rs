// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file to serve. This code uses no other part of the library.

use std::fmt;

/// A file to serve: its name, its type and its bytes.
pub struct File {
    pub(crate) name: String,
    pub(crate) content_type: String,
    pub(crate) bytes: Vec<u8>,
}

impl File {
    /// A file named `name`, with the type `content_type` and the contents `bytes`.
    ///
    /// `name` is where the file goes in the address, without a slash at the start. It can include
    /// folders, as in `scripts/start.js`.
    ///
    /// `content_type` is sent exactly as you give it (`text/html; charset=utf-8`, for example),
    /// whatever the name ends with. It can't be empty.
    pub fn new(
        name: impl Into<String>,
        content_type: impl Into<String>,
        bytes: impl Into<Vec<u8>>,
    ) -> Self {
        Self {
            name: name.into(),
            content_type: content_type.into(),
            bytes: bytes.into(),
        }
    }
}

/// Shows everything but the bytes.
impl fmt::Debug for File {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("File")
            .field("name", &self.name)
            .field("content_type", &self.content_type)
            .finish_non_exhaustive()
    }
}
