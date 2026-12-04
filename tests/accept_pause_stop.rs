// SPDX-License-Identifier: MIT OR Apache-2.0
//! Stopping a server while it's pausing because accepting a connection failed. This test runs as a
//! program of its own, because it limits how many files the whole program may open.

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
/// the pause.
const DEADLINE: Duration = Duration::from_secs(600);

#[tokio::test(start_paused = true)]
async fn server_ends_at_once_when_stopped_during_the_pause_after_a_failed_accept() {
    let (failures, mut told) = mpsc::unbounded_channel();
    let page = File::new("index.html", "text/plain", "a page");
    let server = Settings::new([page])
        .accept_retry_pause(Duration::from_secs(60))
        .on_accept_failure(move |_cause| failures.send(()).expect("a reader"))
        .bind()
        .expect("a free port");
    let port = server.port();
    let (stop, stopped) = oneshot::channel::<()>();
    let running = tokio::spawn(server.run(stopped));
    allow_few_open_files();
    let client = TcpSocket::new_v4().expect("a client's socket can be opened");
    let files = every_file_this_process_may_open();
    let _client = client
        .connect((Ipv4Addr::LOCALHOST, port).into())
        .await
        .expect("the client waits in the system's line");
    timeout(DEADLINE, told.recv())
        .await
        .expect("the server tells before the deadline")
        .expect("the server tells of the failure");

    let start = Instant::now();
    drop(stop);
    timeout(DEADLINE, running)
        .await
        .expect("the server ends before the deadline")
        .expect("the server ends without a fault");

    // In these tests the clock only moves forward when nothing else can happen, so any wait at all
    // would show up here.
    assert_eq!(start.elapsed(), Duration::ZERO);
    drop(files);
}
