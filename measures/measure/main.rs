// SPDX-License-Identifier: MIT OR Apache-2.0
//! Measures the library: how much memory it uses, how fast it is, and how fast it stops. You give
//! it the built program of `serve.rs`. It prints one line for each number: what it measures, the
//! number and its unit, with tabs between them.

mod client;
mod memory;
mod serving;
mod speed;
mod stopping;
mod times;

use std::error::Error;
use std::fmt::Display;
use std::io::Write;
use std::io::stdout;
use std::path::Path;
use std::path::PathBuf;

/// Why something couldn't be measured.
pub(crate) type Failure = Box<dyn Error + Send + Sync>;

const KIB: usize = 1024;
const MIB: usize = 1024 * 1024;

fn main() -> Result<(), Failure> {
    let serve = match std::env::args_os().nth(1) {
        Some(path) => PathBuf::from(path),
        None => return Err("give the path of the program of serve.rs".into()),
    };
    let idle = memory::with_clients(&serve, 0)?;
    print("memory, idle", idle, "KiB")?;
    let busy = memory::with_clients(&serve, 16)?;
    print("memory, 16 clients", busy, "KiB")?;
    let set_up = speed::time_to_bind()?;
    print("set-up, median", set_up.median(), "us")?;
    measure_answers(&serve, "1 KB", KIB, 20_000)?;
    measure_answers(&serve, "1 MB", MIB, 2_000)?;
    let stop = stopping::time_to_stop()?;
    print("stopping, 16 clients, median", stop.median(), "us")
}

/// Measures responses with a file of `size` bytes, over `requests` requests.
fn measure_answers(serve: &Path, name: &str, size: usize, requests: usize) -> Result<(), Failure> {
    let times = speed::time_to_answer(serve, size, requests)?;
    print(&format!("answer of {name}, median"), times.median(), "us")?;
    let slowest = times.slowest_hundredth();
    print(&format!("answer of {name}, slowest 1%"), slowest, "us")?;
    let at_once = speed::answers_per_second(serve, size, requests)?;
    print(
        &format!("answers of {name}, 16 clients"),
        at_once,
        "per second",
    )
}

#[expect(
    clippy::disallowed_methods,
    reason = "a measuring program, not the library: it prints its numbers"
)]
fn print(name: &str, number: impl Display, unit: &str) -> Result<(), Failure> {
    writeln!(stdout(), "{name}\t{number}\t{unit}")?;
    Ok(())
}
