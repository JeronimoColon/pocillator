// SPDX-License-Identifier: MIT OR Apache-2.0
//! The running server: it accepts clients and starts a task for each one, until it's told to stop.
//! This code uses the tokio runtime's sockets, tasks and timer, plus `limits.rs`, `site.rs` and
//! `connection.rs`.

use std::fmt;
use std::io;
use std::num::NonZeroUsize;
use std::pin::Pin;
use std::pin::pin;
use std::sync::Arc;
use std::time::Duration;

use tokio::net::TcpListener;
use tokio::net::TcpStream;
use tokio::task::JoinSet;

use crate::connection::serve_client;
use crate::limits::Limits;
use crate::site::Site;

/// The function the program gave us to call when accepting a connection fails.
pub(crate) type AcceptFailed = Box<dyn FnMut(io::Error) + Send>;

/// A server that has taken its port.
#[must_use = "a server answers nothing until you call `run`"]
pub struct Server {
    pub(crate) listener: TcpListener,
    pub(crate) port: u16,
    pub(crate) site: Site,
    pub(crate) limits: Limits,
    pub(crate) accept_failed: AcceptFailed,
}

impl Server {
    /// The port the server is on.
    #[must_use]
    pub fn port(&self) -> u16 {
        self.port
    }

    /// Serves until `stop` completes.
    ///
    /// `stop` can be any future, and whatever it gives back is ignored. The receiving end of a
    /// tokio `oneshot` channel works. Once `stop` completes, the server closes the port and every
    /// connection right away, without waiting for any client, and `run` ends.
    ///
    /// Each connection gets a task of its own, on the runtime that `run` runs on. By the time `run`
    /// ends, all of those tasks have ended too.
    ///
    /// If you drop the future that `run` returns before it ends, the port closes right away. The
    /// connections' tasks are told to end, and they do so the next time the runtime gets to them.
    ///
    /// # Panics
    ///
    /// Panics if it runs outside a tokio runtime, or in one that doesn't have time turned on. It
    /// also panics if the function given to
    /// [`Settings::on_accept_failure`](crate::Settings::on_accept_failure) panics.
    pub async fn run(mut self, stop: impl Future) {
        // Each connection's time limit needs the runtime's timer. If there isn't one, this panics
        // right away, rather than in every connection's task.
        drop(tokio::time::sleep(Duration::ZERO));
        let mut stop = pin!(stop);
        // Shared, because every connection's task reads it. It never changes.
        let site = Arc::new(self.site);
        let most = self.limits.connections;
        let mut connections = JoinSet::new();
        let mut is_failing = false;
        loop {
            match next_event(&self.listener, most, &mut connections, stop.as_mut()).await {
                Event::Accepted(Ok(stream)) => {
                    is_failing = false;
                    connections.spawn(serve_client(stream, Arc::clone(&site), self.limits));
                }
                Event::Accepted(Err(cause)) => {
                    if !is_failing {
                        (self.accept_failed)(cause);
                    }
                    is_failing = true;
                    let pause = self.limits.accept_retry_pause;
                    if let Paused::Stopped = pause_unless_stopped(pause, stop.as_mut()).await {
                        break;
                    }
                }
                Event::ConnectionEnded => {}
                Event::Stopped => break,
            }
        }
        drop(self.listener);
        connections.shutdown().await;
    }
}

/// Shows only the port.
impl fmt::Debug for Server {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Server")
            .field("port", &self.port)
            .finish_non_exhaustive()
    }
}

/// What the server waits for.
enum Event {
    /// A new client, or the system's reason it couldn't be accepted.
    Accepted(io::Result<TcpStream>),
    /// A connection has ended.
    ConnectionEnded,
    /// The server was told to stop.
    Stopped,
}

/// How the pause after a failure ended.
enum Paused {
    /// The pause is over.
    Over,
    /// The server was told to stop.
    Stopped,
}

async fn next_event(
    listener: &TcpListener,
    most: NonZeroUsize,
    connections: &mut JoinSet<()>,
    stop: Pin<&mut impl Future>,
) -> Event {
    // When the most connections are already open, the next client waits in the system's line of
    // waiting clients until one of them ends.
    let has_room = connections.len() < most.get();
    // Check the stop first: it only comes once, and the server ends with it. The other branches
    // are safe to drop when they lose: a connection that has ended stays in its set, and a client
    // that hasn't been accepted yet stays in the system's line.
    tokio::select! {
        biased;
        _ = stop => Event::Stopped,
        // Whether or not it ended with a fault: a fault in one connection only ends that one.
        Some(_ended) = connections.join_next() => Event::ConnectionEnded,
        accepted = listener.accept(), if has_room => {
            Event::Accepted(accepted.map(|(stream, _client)| stream))
        }
    }
}

async fn pause_unless_stopped(pause: Duration, stop: Pin<&mut impl Future>) -> Paused {
    // The stop first, as above. The pause is safe to drop, because it isn't holding anyone's
    // place in a line.
    tokio::select! {
        biased;
        _ = stop => Paused::Stopped,
        () = tokio::time::sleep(pause) => Paused::Over,
    }
}
