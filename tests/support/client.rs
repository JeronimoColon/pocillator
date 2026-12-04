// SPDX-License-Identifier: MIT OR Apache-2.0
//! A client that sends its request in pieces, for the tests that run as programs of their own.

use std::net::Ipv4Addr;
use std::time::Duration;

use tokio::io::AsyncReadExt;
use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;

/// How long a client waits for its response before the test gives up and fails, so that it never
/// hangs.
const DEADLINE: Duration = Duration::from_secs(60);

/// Everything the server on `port` sends back for a request sent in `pieces`, one after the other,
/// with nothing after the last piece.
pub(crate) async fn answer_to_pieces(port: u16, pieces: &[&[u8]]) -> Vec<u8> {
    tokio::time::timeout(DEADLINE, send_and_read(port, pieces))
        .await
        .expect("the answer ends before the deadline")
}

async fn send_and_read(port: u16, pieces: &[&[u8]]) -> Vec<u8> {
    let mut client = TcpStream::connect((Ipv4Addr::LOCALHOST, port))
        .await
        .expect("the server's port takes the connection");
    // Each piece goes out right away, instead of being held back to go out with the next one.
    client
        .set_nodelay(true)
        .expect("pieces can be sent at once");
    for piece in pieces {
        client
            .write_all(piece)
            .await
            .expect("the server reads whatever is sent");
        // The server's tasks run on this thread, so we give them a turn to read this piece by
        // itself.
        tokio::task::yield_now().await;
    }
    client
        .shutdown()
        .await
        .expect("the client can say it has sent all");
    let mut answer = Vec::new();
    client
        .read_to_end(&mut answer)
        .await
        .expect("the answer can be read to its end");
    answer
}
