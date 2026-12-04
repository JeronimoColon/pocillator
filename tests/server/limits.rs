// SPDX-License-Identifier: MIT OR Apache-2.0
//! The limits a caller can change. (The pause after a failed accept is tested on its own, in a
//! separate program, `accept_pause.rs`.)

use std::io;
use std::net::Ipv4Addr;
use std::num::NonZeroUsize;
use std::time::Duration;

use pocillator::Settings;
use tokio::io::AsyncReadExt;
use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;
use tokio::time::Instant;

use crate::support::CONNECTION_TIME;
use crate::support::MOST_WAITING_CLIENTS;
use crate::support::NOT_FOUND;
use crate::support::Serving;
use crate::support::a_client_of;
use crate::support::a_page;
use crate::support::a_request_of;
use crate::support::is_let_go_with_nothing_said;
use crate::support::let_everything_settle;
use crate::support::serve;
use crate::support::within_the_deadline;

/// Starts a server with these settings.
fn a_server_with(settings: Settings) -> Serving {
    serve(settings.bind().expect("a free port"))
}

#[tokio::test]
async fn server_reads_a_head_as_long_as_it_is_set_to_when_the_limit_is_changed() {
    let serving = a_server_with(Settings::new(a_page()).max_head_bytes(100));

    let largest = serving.answer_to(&a_request_of(&serving, 100)).await;
    let too_long = serving.answer_to(&a_request_of(&serving, 101)).await;

    assert!(largest.starts_with("HTTP/1.1 200 OK\r\n"), "{largest}");
    assert_eq!(too_long, NOT_FOUND);
}

/// How long a server with these settings holds on to a client that never sends anything. Here the
/// clock only moves forward when nothing else can happen, so the time we get is exactly the limit,
/// down to the millisecond the timer counts in.
async fn time_a_silent_client_is_kept(settings: Settings) -> Duration {
    let serving = a_server_with(settings);
    let start = Instant::now();
    let mut client = a_client_of(serving.port).await;

    assert!(is_let_go_with_nothing_said(&mut client).await);
    start.elapsed()
}

#[tokio::test(start_paused = true)]
async fn server_lets_a_client_go_after_five_seconds_by_default_and_as_soon_as_it_is_set_to() {
    let connection_time = CONNECTION_TIME / 5;

    let by_default = time_a_silent_client_is_kept(Settings::new(a_page())).await;
    let settings = Settings::new(a_page()).max_connection_time(connection_time);
    let when_set = time_a_silent_client_is_kept(settings).await;

    assert_eq!(by_default, CONNECTION_TIME);
    assert_eq!(when_set, connection_time);
}

#[tokio::test]
async fn server_serves_when_the_systems_line_is_set_to_another_length() {
    let serving = a_server_with(Settings::new(a_page()).client_backlog(1));

    let answer = serving.answer_to(serving.get("/").as_bytes()).await;

    assert_eq!(answer, NOT_FOUND);
}

/// How long a client waits to connect before we decide it was turned away. On 127.0.0.1 a
/// connection takes no time, and a client that's turned away won't get in later: the server in
/// these tests never runs, so its line of waiting clients never gets shorter.
const CONNECT_WAIT: Duration = Duration::from_millis(500);

/// Connects clients one after another to a server that has its port but isn't running, and counts
/// how many the system lets in. Since nobody serves them, they all wait in line.
async fn clients_the_line_takes(settings: Settings) -> usize {
    let server = settings.bind().expect("a free port");
    let mut waiting = Vec::new();
    loop {
        let connecting = TcpStream::connect((Ipv4Addr::LOCALHOST, server.port()));
        match tokio::time::timeout(CONNECT_WAIT, connecting).await {
            Ok(Ok(client)) => waiting.push(client),
            Ok(Err(_)) | Err(_) => return waiting.len(),
        }
    }
}

/// We tell the system how many clients may wait in line. Linux lets one more wait than we asked
/// for, so by counting the clients that got in, we can tell what number the system was given.
#[tokio::test]
async fn server_has_the_system_keep_as_long_a_line_as_it_is_set_to() {
    let (by_default, short, long) = tokio::join!(
        clients_the_line_takes(Settings::new(a_page())),
        clients_the_line_takes(Settings::new(a_page()).client_backlog(1)),
        clients_the_line_takes(Settings::new(a_page()).client_backlog(40)),
    );

    assert_eq!(by_default, MOST_WAITING_CLIENTS + 1);
    assert_eq!(short, 1 + 1);
    assert_eq!(long, 40 + 1);
}

#[tokio::test]
async fn server_has_as_many_connections_as_it_is_set_to_when_the_limit_is_changed() {
    let settings = Settings::new(a_page())
        .max_connections(NonZeroUsize::MIN)
        // Long enough that a client's spot only frees up when that client leaves.
        .max_connection_time(Duration::from_secs(3600));
    let serving = a_server_with(settings);
    let first = a_client_of(serving.port).await;
    let mut second = a_client_of(serving.port).await;
    second
        .write_all(serving.get("/").as_bytes())
        .await
        .expect("the request can be sent");

    let_everything_settle().await;
    let unread = second.try_read(&mut [0; 1]);
    let kind = unread.expect_err("neither answered nor let go").kind();
    assert_eq!(kind, io::ErrorKind::WouldBlock);

    drop(first);
    let mut answer = String::new();
    within_the_deadline(second.read_to_string(&mut answer))
        .await
        .expect("the answer can be read");
    assert_eq!(answer, NOT_FOUND);
}
