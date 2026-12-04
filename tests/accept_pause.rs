// SPDX-License-Identifier: MIT OR Apache-2.0
//! The pause after accepting a connection fails, both by default and when the caller sets it. This
//! test runs as a program of its own, because it limits how many files the whole program may open.

use std::net::Ipv4Addr;
use std::time::Duration;

use pocillator::File;
use pocillator::Settings;
use tokio::net::TcpSocket;
use tokio::sync::mpsc;
use tokio::sync::oneshot;
use tokio::time::Instant;
use tokio::time::timeout;

use open_files::allow_few_open_files;
use open_files::every_file_this_process_may_open;

#[cfg(test)]
#[path = "support/open_files.rs"]
mod open_files;

/// How long the test waits before it gives up and fails, so that it never hangs. It's longer than
/// the pause the test measures.
const DEADLINE: Duration = Duration::from_secs(600);

/// How long a server lets a client stay by default, and how long it pauses after accepting a
/// connection fails. We write both numbers out a second time here on purpose.
const CONNECTION_TIME: Duration = Duration::from_secs(5);
const ACCEPT_RETRY_PAUSE: Duration = Duration::from_millis(250);

/// How long it takes, from the moment accepting a connection fails, until a server with these
/// settings lets go of the client it kept waiting, without a word. The client's time limit starts
/// when the server accepts it, after the pause, so the time is the pause plus the limit. In these
/// tests the clock only moves forward when nothing else can happen, so nothing else adds to it.
async fn time_from_a_failed_accept_until_the_client_is_let_go(settings: Settings) -> Duration {
    let (failures, mut told) = mpsc::unbounded_channel();
    let server = settings
        .on_accept_failure(move |_cause| failures.send(Instant::now()).expect("a reader"))
        .bind()
        .expect("a free port");
    let port = server.port();
    let (stop, stopped) = oneshot::channel::<()>();
    let running = tokio::spawn(server.run(stopped));

    let client = TcpSocket::new_v4().expect("a client's socket can be opened");
    let files = every_file_this_process_may_open();
    let client = client
        .connect((Ipv4Addr::LOCALHOST, port).into())
        .await
        .expect("the client waits in the system's line");
    let failed_at = timeout(DEADLINE, told.recv())
        .await
        .expect("the server tells before the deadline")
        .expect("the server tells of the failure");
    drop(files);

    timeout(DEADLINE, client.readable())
        .await
        .expect("the server lets it go before the deadline")
        .expect("the server lets it go");
    let lasted = failed_at.elapsed();
    // We let this server end, and close everything it had open, before we measure the next one. If
    // it closed a file while we measured the next one, that one could accept its client right away.
    drop(stop);
    timeout(DEADLINE, running)
        .await
        .expect("the server ends before the deadline")
        .expect("the server ends without a fault");
    lasted
}

#[tokio::test(start_paused = true)]
async fn server_pauses_250_ms_by_default_and_as_long_as_it_is_set_to_when_accepting_fails() {
    let pause = Duration::from_secs(60);
    let page = || File::new("index.html", "text/plain", "a page");
    allow_few_open_files();

    let by_default =
        time_from_a_failed_accept_until_the_client_is_let_go(Settings::new([page()])).await;
    let settings = Settings::new([page()]).accept_retry_pause(pause);
    let when_set = time_from_a_failed_accept_until_the_client_is_let_go(settings).await;

    assert_eq!(by_default, ACCEPT_RETRY_PAUSE + CONNECTION_TIME);
    assert_eq!(when_set, pause + CONNECTION_TIME);
}
