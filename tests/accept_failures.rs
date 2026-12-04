// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a server does when the system won't let it accept any client. This test runs as a program
//! of its own, because it limits how many files the whole program may open.

use std::net::Ipv4Addr;
use std::time::Duration;

use pocillator::File;
use pocillator::Settings;
use tokio::io::AsyncReadExt;
use tokio::io::AsyncWriteExt;
use tokio::net::TcpSocket;
use tokio::sync::mpsc;
use tokio::sync::oneshot;
use tokio::time::timeout;

use open_files::allow_few_open_files;
use open_files::every_file_this_process_may_open;

#[cfg(test)]
#[path = "support/open_files.rs"]
mod open_files;

/// How long the server pauses after accepting a connection fails. We write the number out a second
/// time here on purpose.
const ACCEPT_RETRY_PAUSE: Duration = Duration::from_millis(250);

/// How long the test waits before it gives up and fails, so that it never hangs.
const DEADLINE: Duration = Duration::from_secs(20);

/// A base path. What the server reports about a failure must never include it.
const BASE_PATH: &str = "not-for-all-to-see";

// Whoever is listening for failures shouldn't be told four times a second for as long as they last.
#[tokio::test(start_paused = true)]
async fn server_tells_once_of_each_run_of_failed_accepts_and_serves_when_one_ends() {
    let (failures, mut told) = mpsc::unbounded_channel();
    let page = File::new("index.html", "text/plain", "a page");
    let server = Settings::new([page])
        .base_path(BASE_PATH)
        .on_accept_failure(move |cause| failures.send(cause.to_string()).expect("a reader"))
        .bind()
        .expect("a free port");
    let port = server.port();
    let (stop, stopped) = oneshot::channel::<()>();
    let running = tokio::spawn(server.run(stopped));
    allow_few_open_files();

    for _run in ["the first", "the second"] {
        let client = TcpSocket::new_v4().expect("a client's socket can be opened");
        let files = every_file_this_process_may_open();
        let mut client = client
            .connect((Ipv4Addr::LOCALHOST, port).into())
            .await
            .expect("the client waits in the system's line");
        tokio::time::sleep(ACCEPT_RETRY_PAUSE * 10).await;
        drop(files);
        let request =
            format!("GET /{BASE_PATH}/index.html HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n");
        client
            .write_all(request.as_bytes())
            .await
            .expect("the request can be sent");
        let mut answer = String::new();
        timeout(DEADLINE, client.read_to_string(&mut answer))
            .await
            .expect("the answer comes before the deadline")
            .expect("the answer can be read");
        assert!(answer.ends_with("\r\n\r\na page"), "{answer}");
    }

    drop(stop);
    timeout(DEADLINE, running)
        .await
        .expect("the server ends before the deadline")
        .expect("the server ends without a fault");
    let mut causes = Vec::new();
    while let Some(cause) = told.recv().await {
        causes.push(cause);
    }
    let cause = "Too many open files (os error 24)";
    assert_eq!(causes, [cause, cause]);
}
