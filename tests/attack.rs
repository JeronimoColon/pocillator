// SPDX-License-Identifier: MIT OR Apache-2.0
//! We send silent clients, slow ones, ones that never stop sending, and far too many of them, all
//! at once. The server keeps to its limits, and an honest client gets its response once the others
//! are gone. This test runs as a program of its own, because it counts the memory and open files of
//! the whole program.

use std::time::Duration;
use std::time::Instant;

use pocillator::File;
use pocillator::Settings;
use tokio::task::JoinSet;
use tokio::time::timeout;

use honest::honest_client;
use hostile::Kind;
use hostile::hostile_client;
use server_thread::DEADLINE;
use server_thread::ServerThread;
use server_thread::wait_until;
use this_process::memory_kib;
use this_process::open_files;

#[cfg(test)]
#[path = "support/honest.rs"]
mod honest;
#[cfg(test)]
#[path = "support/hostile.rs"]
mod hostile;
#[cfg(test)]
#[path = "support/server_thread.rs"]
mod server_thread;
#[cfg(test)]
#[path = "support/this_process.rs"]
mod this_process;

/// The most connections a server allows at once by default. We write the number out a second time
/// here on purpose.
const MOST_CONNECTIONS: usize = 16;

/// How long this server lets a client stay. It's short, so that the test is short too.
const CONNECTION_TIME: Duration = Duration::from_secs(2);

/// The shortest time the honest client has to wait. Every spot is taken before it arrives, and the
/// spots only free up after the connection time. We ask for half of that, to leave room for a slow
/// computer.
const SHORTEST_WAIT: Duration = Duration::from_secs(1);

/// The clients that come first and take every spot there is.
const FIRST: [(Kind, usize); 3] = [(Kind::Silent, 5), (Kind::Slow, 5), (Kind::Flooding, 6)];

/// The clients that come after them. They're all silent.
const TOO_MANY: usize = 200;

/// All the clients, counting the honest one.
const ALL_CLIENTS: usize = MOST_CONNECTIONS + TOO_MANY + 1;

/// How long we wait between two checks on what the server is holding.
const LOOK_AGAIN_AFTER: Duration = Duration::from_millis(5);

/// How much more memory the program may use during the attack, counting what the clients
/// themselves need.
const MEMORY_MORE_KIB: usize = 8 * 1024;

/// The least the clients send in total. It's four times the memory we allow, so if the server held
/// on to what it was sent, we'd notice.
const FLOOD_BYTES: usize = 4 * MEMORY_MORE_KIB * 1024;

#[tokio::test]
async fn server_keeps_its_limits_under_attack_and_answers_an_honest_client_when_it_is_over() {
    let page = File::new("index.html", "text/plain", "a page");
    let settings = Settings::new([page]).max_connection_time(CONNECTION_TIME);
    let server = ServerThread::start(settings);
    let port = server.port;
    let before = Seen::now(&server);

    let start = Instant::now();
    let mut first = JoinSet::new();
    for (kind, count) in FIRST {
        for _ in 0..count {
            first.spawn(hostile_client(port, kind));
        }
    }
    timeout(DEADLINE, every_place_is_taken(&server))
        .await
        .expect("the first clients take every place");
    let mut too_many = JoinSet::new();
    for _ in 0..TOO_MANY {
        too_many.spawn(hostile_client(port, Kind::Silent));
    }
    let honest = tokio::spawn(honest_client(port, server.get("index.html")));

    let mut most = Seen::now(&server);
    let mut bytes_sent = 0;
    // The first clients all come to an end, since the server lets each one go when its time is up.
    let watching = async {
        while !first.is_empty() {
            most = most.or_more(&Seen::now(&server));
            if let Ok(Some(ended)) = timeout(LOOK_AGAIN_AFTER, first.join_next()).await {
                bytes_sent += ended.expect("a hostile client does not panic");
            }
        }
    };
    timeout(DEADLINE, watching)
        .await
        .expect("the server lets the first clients go");
    too_many.shutdown().await;
    let (answer, answered_at) = timeout(DEADLINE, honest)
        .await
        .expect("the honest client is answered before the deadline")
        .expect("the honest client does not panic");

    // First we check that the attack really happened. Every spot was taken (we checked that above),
    // the honest client had to wait for one to free up, and the clients sent far more than the
    // server may keep.
    let waited = answered_at.duration_since(start);
    assert!(waited >= SHORTEST_WAIT, "answered after {waited:?}");
    assert!(bytes_sent >= FLOOD_BYTES, "{bytes_sent} bytes sent");
    // Then we check that the server kept to its limits.
    assert!(answer.ends_with(b"\r\n\r\na page"));
    assert!(most.connections <= MOST_CONNECTIONS, "{}", most.connections);
    let files_allowed = before.open_files + ALL_CLIENTS + MOST_CONNECTIONS;
    assert!(most.open_files <= files_allowed, "{}", most.open_files);
    let memory_more = most.memory_kib.saturating_sub(before.memory_kib);
    println!("under attack, {memory_more} KiB more than before; {bytes_sent} bytes sent");
    assert!(memory_more <= MEMORY_MORE_KIB, "{memory_more} KiB more");
    wait_until("every connection ends, and its file with it", || {
        server.connections() == 0 && open_files() == before.open_files
    });
    server.end();
}

/// What the server, and the program it runs in, are holding at one moment.
struct Seen {
    connections: usize,
    open_files: usize,
    memory_kib: usize,
}

impl Seen {
    fn now(server: &ServerThread) -> Self {
        Self {
            connections: server.connections(),
            open_files: open_files(),
            memory_kib: memory_kib(),
        }
    }

    /// The larger of the two, for each count.
    fn or_more(&self, other: &Self) -> Self {
        Self {
            connections: self.connections.max(other.connections),
            open_files: self.open_files.max(other.open_files),
            memory_kib: self.memory_kib.max(other.memory_kib),
        }
    }
}

async fn every_place_is_taken(server: &ServerThread) {
    while server.connections() < MOST_CONNECTIONS {
        tokio::time::sleep(LOOK_AGAIN_AFTER).await;
    }
}
