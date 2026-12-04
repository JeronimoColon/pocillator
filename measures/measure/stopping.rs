// SPDX-License-Identifier: MIT OR Apache-2.0
//! How long a server takes to stop while clients keep it busy.

use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::time::Duration;
use std::time::Instant;

use pocillator::File;
use pocillator::Settings;
use tokio::sync::oneshot;

use crate::Failure;
use crate::KIB;
use crate::client::ask;
use crate::times::Times;

/// How many times a server is stopped.
const STOPS: usize = 100;

/// How many clients keep it busy.
const CLIENTS: usize = 16;

/// How many responses it sends before we stop it.
const ANSWERS_BEFORE: usize = 500;

/// How long `run` takes to end after it's told to stop, while [`CLIENTS`] clients keep asking again
/// and again.
pub(crate) fn time_to_stop() -> Result<Times, Failure> {
    Times::of(STOPS, stop_a_busy_server)
}

fn stop_a_busy_server() -> Result<Duration, Failure> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let file = File::new("file", "application/octet-stream", vec![b'a'; KIB]);
    let server = {
        let _inside = runtime.enter();
        Settings::new([file]).bind()?
    };
    let port = server.port();
    let (stop, stopped) = oneshot::channel::<()>();
    let running = std::thread::spawn(move || {
        runtime.block_on(server.run(stopped));
        Instant::now()
    });
    let answers = Arc::new(AtomicUsize::new(0));
    let mut clients = Vec::new();
    for _ in 0..CLIENTS {
        let answers = Arc::clone(&answers);
        clients.push(std::thread::spawn(move || {
            ask_until_it_stops(port, &answers)
        }));
    }
    while answers.load(Ordering::Relaxed) < ANSWERS_BEFORE {
        if running.is_finished() {
            return Err("the server ended by itself".into());
        }
        std::thread::yield_now();
    }
    let told = Instant::now();
    stop.send(()).map_err(|()| "the server ended by itself")?;
    let ended = running.join().map_err(|_panic| "the server panicked")?;
    for client in clients {
        client.join().map_err(|_panic| "a client panicked")?;
    }
    Ok(ended.saturating_duration_since(told))
}

/// Asks again and again, until the server is gone.
fn ask_until_it_stops(port: u16, answers: &AtomicUsize) {
    let mut answer = Vec::new();
    while ask(port, &mut answer).is_ok() {
        answers.fetch_add(1, Ordering::Relaxed);
    }
}
