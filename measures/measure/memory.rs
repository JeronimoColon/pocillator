// SPDX-License-Identifier: MIT OR Apache-2.0
//! How much memory a small program that serves one file uses.

use std::fs;
use std::io::Write;
use std::net::TcpStream;
use std::path::Path;
use std::time::Duration;
use std::time::Instant;

use crate::Failure;
use crate::KIB;
use crate::client::connect;
use crate::serving::Serving;

/// How long to wait for the clients to be accepted.
const DEADLINE: Duration = Duration::from_secs(20);

/// The program's resident memory (the memory it really has in use right now), in KiB, once
/// `clients` clients are connected. Each one has sent the start of a request, but the server may
/// not have read all of them yet.
pub(crate) fn with_clients(serve: &Path, clients: usize) -> Result<usize, Failure> {
    let serving = Serving::start(serve, KIB)?;
    let files_before = open_files(&serving)?;
    let mut connected = Vec::new();
    for _ in 0..clients {
        connected.push(a_started_request(serving.port)?);
    }
    let start = Instant::now();
    while open_files(&serving)? < files_before.saturating_add(clients) {
        if start.elapsed() > DEADLINE {
            return Err("the server does not accept the clients".into());
        }
        std::thread::yield_now();
    }
    let memory = resident_kib(&serving)?;
    drop(connected);
    serving.end()?;
    Ok(memory)
}

fn a_started_request(port: u16) -> Result<TcpStream, Failure> {
    let mut client = connect(port)?;
    client.write_all(b"GET /file HTTP/1.1\r\n")?;
    Ok(client)
}

fn open_files(serving: &Serving) -> Result<usize, Failure> {
    Ok(fs::read_dir(serving.told_of("fd"))?.count())
}

fn resident_kib(serving: &Serving) -> Result<usize, Failure> {
    let told = fs::read_to_string(serving.told_of("smaps_rollup"))?;
    for line in told.lines() {
        if let Some(rest) = line.strip_prefix("Rss:") {
            return Ok(rest.trim().trim_end_matches(" kB").parse()?);
        }
    }
    Err("the system does not tell the program's memory".into())
}
