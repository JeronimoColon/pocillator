// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program of `serve.rs`, running as a separate process.

use std::io::BufRead;
use std::io::BufReader;
use std::path::Path;
use std::process::Child;
use std::process::Command;
use std::process::Stdio;

use crate::Failure;

/// A process that serves a file. Dropping this closes the process's input, and that makes it end.
pub(crate) struct Serving {
    pub(crate) port: u16,
    process: Child,
}

impl Serving {
    /// Starts the program `serve` with a file of `size` bytes.
    pub(crate) fn start(serve: &Path, size: usize) -> Result<Self, Failure> {
        let mut process = Command::new(serve)
            .arg(size.to_string())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let mut port = String::new();
        if let Some(output) = process.stdout.take() {
            BufReader::new(output).read_line(&mut port)?;
        }
        Ok(Self {
            port: port.trim().parse()?,
            process,
        })
    }

    /// Where the system tells us about the process.
    pub(crate) fn told_of(&self, what: &str) -> String {
        format!("/proc/{}/{what}", self.process.id())
    }

    /// Ends the process, and waits until it has ended.
    pub(crate) fn end(mut self) -> Result<(), Failure> {
        drop(self.process.stdin.take());
        self.process.wait()?;
        Ok(())
    }
}
