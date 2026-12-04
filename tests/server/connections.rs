// SPDX-License-Identifier: MIT OR Apache-2.0
//! How a server handles its clients' connections, and the limits on them.

use std::io;
use std::num::NonZeroUsize;
use std::time::Duration;

use pocillator::File;
use pocillator::Settings;
use tokio::io::AsyncReadExt;
use tokio::io::AsyncWriteExt;
use tokio::time::Instant;

use crate::support::CONNECTION_TIME;
use crate::support::LARGEST_HEAD_BYTES;
use crate::support::MOST_CONNECTIONS;
use crate::support::NOT_FOUND;
use crate::support::Serving;
use crate::support::a_client_of;
use crate::support::a_request_of;
use crate::support::a_server;
use crate::support::is_let_go_with_nothing_said;
use crate::support::let_everything_settle;
use crate::support::serve;
use crate::support::within_the_deadline;

/// More bytes than the system will hold for one connection while they're on their way (a few
/// megabytes). So the server can't hand them all over before the client reads.
const LARGE_FILE_BYTES: usize = 64 * 1024 * 1024;

#[tokio::test]
async fn server_answers_with_the_file_when_the_head_is_the_largest_it_reads() {
    let serving = a_server();

    let request = a_request_of(&serving, LARGEST_HEAD_BYTES);
    let answer = serving.answer_to(&request).await;

    assert!(answer.starts_with("HTTP/1.1 200 OK\r\n"), "{answer}");
}

#[tokio::test]
async fn server_answers_404_when_the_head_is_one_byte_too_long() {
    let serving = a_server();

    let request = a_request_of(&serving, LARGEST_HEAD_BYTES + 1);
    let answer = serving.answer_to(&request).await;

    assert_eq!(answer, NOT_FOUND);
}

/// The client sends more than the server reads, all of it before it reads the response. If the
/// server closed the connection with those bytes still unread, the connection would be reset, and
/// the response could be lost.
#[tokio::test]
async fn server_lets_the_client_read_its_answer_when_a_large_body_was_sent() {
    let serving = a_server();
    let mut request = format!(
        "POST /index.html HTTP/1.1\r\nHost: {}\r\nContent-Length: 20000000\r\n\r\n",
        serving.host()
    )
    .into_bytes();
    let length = request.len() + 20_000_000;
    request.resize(length, b'b');

    let answer = serving.answer_to(&request).await;

    assert_eq!(answer, NOT_FOUND);
}

#[tokio::test]
async fn server_answers_once_when_two_requests_come_on_one_connection() {
    let serving = a_server();
    let request = serving.get("/").repeat(2);

    let answer = serving.answer_to(request.as_bytes()).await;

    assert_eq!(answer, NOT_FOUND);
}

/// The client sends one byte every second, so a time limit on each single read would never stop it.
#[tokio::test(start_paused = true)]
async fn server_lets_a_client_go_when_its_head_comes_too_slowly() {
    let serving = a_server();
    let start = Instant::now();
    let mut client = a_client_of(serving.port).await;
    let head = serving.get("/index.html");

    for byte in head.bytes() {
        if client.write_all(&[byte]).await.is_err() {
            break;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }

    let lasted = start.elapsed();
    assert!(lasted >= CONNECTION_TIME, "{lasted:?}");
    assert!(lasted <= CONNECTION_TIME * 2, "{lasted:?}");
}

/// These clients never read anything and never leave, so the server mustn't wait for them to go.
#[tokio::test(start_paused = true)]
async fn server_lets_a_client_go_when_it_never_leaves_after_its_answer() {
    let serving = a_server();
    let mut kept = Vec::new();
    for _ in 0..MOST_CONNECTIONS {
        let mut client = a_client_of(serving.port).await;
        client
            .write_all(serving.get("/index.html").as_bytes())
            .await
            .expect("the request can be sent");
        kept.push(client);
    }

    tokio::time::sleep(CONNECTION_TIME * 2).await;

    let answer = serving.answer_to(serving.get("/").as_bytes()).await;
    assert_eq!(answer, NOT_FOUND);
}

/// The time limit covers the whole connection, including sending the response. That's fine, since
/// the library is meant for small files. There's only one spot, so the second client gets its
/// response only once the first one has been let go. That way the test waits for that response, not
/// for a time it guessed.
#[tokio::test]
async fn server_cuts_an_answer_short_when_the_client_has_not_read_it_by_the_time_limit() {
    let connection_time = CONNECTION_TIME / 5;
    let bytes = vec![b'a'; LARGE_FILE_BYTES];
    let large = File::new("large.bin", "application/octet-stream", bytes);
    let settings = Settings::new([large])
        .max_connections(NonZeroUsize::MIN)
        .max_connection_time(connection_time);
    let serving = serve(settings.bind().expect("a free port"));
    let start = Instant::now();
    let mut slow = a_client_of(serving.port).await;
    slow.write_all(serving.get("/large.bin").as_bytes())
        .await
        .expect("the request can be sent");
    let mut answer = vec![0; "HTTP/1.1 200 OK\r\n".len()];
    within_the_deadline(slow.read_exact(&mut answer))
        .await
        .expect("the answer starts");

    let next_answer = serving.answer_to(serving.get("/").as_bytes()).await;
    let lasted = start.elapsed();
    // Whether the connection ends or is reset, either way the server has let the client go.
    let _let_go = within_the_deadline(slow.read_to_end(&mut answer)).await;

    assert_eq!(next_answer, NOT_FOUND);
    assert!(lasted >= connection_time, "{lasted:?}");
    assert!(answer.starts_with(b"HTTP/1.1 200 OK\r\n"));
    let received = answer.len();
    assert!(received < LARGE_FILE_BYTES, "{received} bytes");
}

/// For a response this large, the system takes one part at a time, and the rest is sent after it,
/// starting where that part ended. The file is a row of numbers counting up, so no two places in it
/// look alike. If a part were sent twice, left out or put in the wrong place, we'd see it.
#[tokio::test]
async fn server_sends_every_byte_once_when_a_file_is_larger_than_the_system_takes_at_once() {
    let numbers = 0..(LARGE_FILE_BYTES / 4 / size_of::<usize>());
    let bytes = Vec::from_iter(numbers.flat_map(usize::to_le_bytes));
    let large = File::new("large.bin", "application/octet-stream", bytes.clone());
    let serving = serve(Settings::new([large]).bind().expect("a free port"));

    let answer = serving
        .bytes_answered_to(serving.get("/large.bin").as_bytes())
        .await;

    let head_end = b"\r\n\r\n";
    let head_bytes = answer
        .windows(head_end.len())
        .position(|window| window == head_end)
        .expect("a head has an end")
        + head_end.len();
    let (head, body) = answer.split_at(head_bytes);
    let head = String::from_utf8_lossy(head);
    let length = format!("Content-Length: {}", bytes.len());
    assert!(head.lines().any(|line| line == length), "{head}");
    assert_eq!(body.len(), bytes.len());
    // We don't use `assert_eq!` here, because it would print both.
    assert!(body == bytes, "the body is not the file, byte for byte");
}

#[tokio::test]
async fn server_keeps_a_client_waiting_when_it_is_one_too_many_and_answers_when_one_ends() {
    let serving = a_server();
    let mut kept = Vec::new();
    for _ in 0..MOST_CONNECTIONS {
        kept.push(a_client_of(serving.port).await);
    }

    let mut one_too_many = a_client_of(serving.port).await;
    let request = serving.get("/index.html");
    one_too_many
        .write_all(request.as_bytes())
        .await
        .expect("the request can be sent");
    let_everything_settle().await;
    let unread = one_too_many.try_read(&mut [0; 1]);
    let kind = unread.expect_err("neither answered nor let go").kind();
    assert_eq!(kind, io::ErrorKind::WouldBlock);

    drop(kept.pop());
    let mut answer = String::new();
    // We wait less than the time limit, which would have let the others go anyway.
    let read = tokio::time::timeout(
        CONNECTION_TIME / 2,
        one_too_many.read_to_string(&mut answer),
    );

    read.await
        .expect("it is answered once one ends")
        .expect("the answer can be read");
    assert!(answer.starts_with("HTTP/1.1 200 OK\r\n"), "{answer}");
}

/// Four times as many clients as the server allows at once, each one gone before the next arrives.
/// Some send nothing, some leave partway through the start of a request, some leave their response
/// unread, and every other one resets its connection.
async fn clients_that_come_and_go(serving: &Serving) {
    for count in 0..MOST_CONNECTIONS * 4 {
        let mut client = a_client_of(serving.port).await;
        match count % 3 {
            0 => {}
            1 => client.write_all(b"GET /").await.expect("it can be sent"),
            _ => client
                .write_all(serving.get("/").as_bytes())
                .await
                .expect("it can be sent"),
        }
        if count % 2 == 0 {
            client.set_zero_linger().expect("the client can be reset");
        }
        drop(client);
        // The server's tasks run on this thread, so we give them a turn.
        tokio::task::yield_now().await;
    }
}

#[tokio::test]
async fn server_serves_a_client_when_the_ones_before_it_have_gone() {
    let serving = a_server();
    clients_that_come_and_go(&serving).await;

    // We wait less than the time limit, which would have let the others go anyway.
    let request = serving.get("/index.html");
    let answer = tokio::time::timeout(CONNECTION_TIME / 2, serving.answer_to(request.as_bytes()))
        .await
        .expect("the server lets go of clients that have gone");

    assert!(answer.starts_with("HTTP/1.1 200 OK\r\n"), "{answer}");
}

/// Lines that end with only a line feed (no carriage return before it) never end the start of a
/// request, so the client is let go when its time is up.
#[tokio::test(start_paused = true)]
async fn server_lets_a_client_go_when_its_lines_end_with_a_bare_line_feed() {
    let serving = a_server();
    let request = format!("GET /index.html HTTP/1.1\nHost: {}\n\n", serving.host());
    let mut client = a_client_of(serving.port).await;
    client
        .write_all(request.as_bytes())
        .await
        .expect("it can be sent");

    assert!(is_let_go_with_nothing_said(&mut client).await);
}
