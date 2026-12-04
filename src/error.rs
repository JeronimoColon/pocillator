// SPDX-License-Identifier: MIT OR Apache-2.0
//! Why a server can't be set up. This code uses only the standard library.

use std::fmt;
use std::io;

/// Why a server can't be set up. Later versions may add more reasons.
// Each kind of error has a row in `tests/server/secrecy.rs`, or in `tests/port_refused.rs`.
#[derive(Debug)]
#[non_exhaustive]
pub enum BindError {
    /// Other programs are using all of the ports.
    AllPortsTaken,
    /// The system refused a port, and not because it's taken. Later versions may tell you more.
    #[non_exhaustive]
    CannotListen {
        /// The port, or 0 if any free port would have done.
        port: u16,
        /// The system's reason.
        cause: io::Error,
    },
    /// The base path is empty, starts or ends with a slash, or has two slashes in a row.
    ///
    /// The error doesn't say what the base path was, because your program may want to keep it to
    /// itself.
    InvalidBasePath,
    /// A file's name is empty, starts or ends with a slash, or has two slashes in a row. Holds the
    /// name.
    InvalidFileName(String),
    /// Two files have the same name. Holds that name.
    DuplicateFileName(String),
    /// A file's type is empty, or can't be sent as a header's value. Holds the file's name.
    InvalidContentType(String),
    /// A header's name or value can't be sent. Holds the header's name.
    InvalidHeader(String),
    /// A header is one that only the server decides (`Content-Type`, `Content-Length`,
    /// `Connection` or `Transfer-Encoding`). Holds the header's name.
    ReservedHeader(String),
    /// A header was given twice, even if with different upper and lower case. Holds the header's
    /// name, as it was written the second time.
    DuplicateHeader(String),
}

impl fmt::Display for BindError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AllPortsTaken => formatter.write_str("all the given ports are in use"),
            Self::CannotListen { port: 0, cause } => {
                write!(formatter, "cannot listen on a free port: {cause}")
            }
            Self::CannotListen { port, cause } => {
                write!(formatter, "cannot listen on port {port}: {cause}")
            }
            Self::InvalidBasePath => formatter.write_str(
                "the base path is empty, starts or ends with a slash, or has two slashes in a row",
            ),
            Self::InvalidFileName(name) => write!(
                formatter,
                "the file name {name:?} is empty, starts or ends with a slash, or has two slashes \
                 in a row"
            ),
            Self::DuplicateFileName(name) => {
                write!(formatter, "two files have the name {name:?}")
            }
            Self::InvalidContentType(name) => write!(
                formatter,
                "the content type of {name:?} is empty or not a valid header value"
            ),
            Self::InvalidHeader(name) => write!(
                formatter,
                "the header {name:?} has an invalid name or value"
            ),
            Self::ReservedHeader(name) => {
                write!(formatter, "the header {name:?} is reserved for the server")
            }
            Self::DuplicateHeader(name) => {
                write!(formatter, "the header {name:?} is given twice")
            }
        }
    }
}

// The cause is already in the message, so we don't hand it out a second time as the error's
// source.
impl std::error::Error for BindError {}
