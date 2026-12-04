// SPDX-License-Identifier: MIT OR Apache-2.0
//! How fast a server is set up, and how fast it responds.

use std::path::Path;
use std::time::Instant;

use pocillator::File;
use pocillator::Settings;

use crate::Failure;
use crate::KIB;
use crate::client::ask;
use crate::serving::Serving;
use crate::times::Times;

/// How many times a server is set up.
const SET_UPS: usize = 2_000;

/// How many clients ask at once.
const CLIENTS: usize = 16;

/// How long it takes to set up a server with one file of 1 KB.
pub(crate) fn time_to_bind() -> Result<Times, Failure> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let _inside = runtime.enter();
    Times::of(SET_UPS, || {
        let file = File::new("file", "application/octet-stream", vec![b'a'; KIB]);
        let start = Instant::now();
        let server = Settings::new([file]).bind()?;
        let took = start.elapsed();
        drop(server);
        Ok(took)
    })
}

/// How long a response with a file of `size` bytes takes, from connecting until its last byte
/// arrives, with one client that asks `requests` times, one after another.
pub(crate) fn time_to_answer(serve: &Path, size: usize, requests: usize) -> Result<Times, Failure> {
    let serving = Serving::start(serve, size)?;
    let mut answer = Vec::new();
    let times = Times::of(requests, || {
        let start = Instant::now();
        ask(serving.port, &mut answer)?;
        Ok(start.elapsed())
    })?;
    serving.end()?;
    Ok(times)
}

/// How many responses with a file of `size` bytes are sent per second, when [`CLIENTS`] clients ask
/// at once, `requests` times in all.
pub(crate) fn answers_per_second(
    serve: &Path,
    size: usize,
    requests: usize,
) -> Result<u128, Failure> {
    let serving = Serving::start(serve, size)?;
    let port = serving.port;
    let requests_each = requests / CLIENTS;
    let start = Instant::now();
    let mut clients = Vec::new();
    for _ in 0..CLIENTS {
        clients.push(std::thread::spawn(move || ask_again(port, requests_each)));
    }
    for client in clients {
        client.join().map_err(|_panic| "a client panicked")??;
    }
    let took = start.elapsed();
    serving.end()?;
    let answers: u128 = requests_each.saturating_mul(CLIENTS).try_into()?;
    let per_second = answers
        .saturating_mul(1_000_000)
        .checked_div(took.as_micros());
    per_second.ok_or_else(|| "too fast to measure".into())
}

fn ask_again(port: u16, requests: usize) -> Result<(), Failure> {
    let mut answer = Vec::new();
    for _ in 0..requests {
        ask(port, &mut answer)?;
    }
    Ok(())
}
