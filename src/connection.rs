// SPDX-License-Identifier: MIT OR Apache-2.0
//! One connection: we read the start of one request (its first line and headers), send one
//! response, and close the connection. The whole thing has one time limit, whatever the client
//! does. This code uses the tokio runtime's socket and timer, plus `limits.rs`, and `site.rs` for
//! the responses.

use std::io;
use std::io::IoSlice;
use std::sync::Arc;

use tokio::io::AsyncBufReadExt;
use tokio::io::AsyncReadExt;
use tokio::io::AsyncWriteExt;
use tokio::io::BufReader;
use tokio::net::TcpStream;

use crate::limits::Limits;
use crate::request::HEAD_END;
use crate::site::Site;

/// Serves one client. However it ends (with a response sent, the client gone, or the time up), all
/// that's left to do is close the connection, and dropping the stream does that.
pub(crate) async fn serve_client(stream: TcpStream, site: Arc<Site>, limits: Limits) {
    let serving = answer_one_request(stream, &site, limits.head_bytes);
    let _ended = tokio::time::timeout(limits.connection_time, serving).await;
}

async fn answer_one_request(
    mut stream: TcpStream,
    site: &Site,
    head_limit_bytes: u64,
) -> io::Result<()> {
    let head = read_head(&mut stream, head_limit_bytes).await?;
    send(&mut stream, site.answer_to(&head)).await?;
    stream.shutdown().await?;
    wait_for_the_client_to_leave(&mut stream).await
}

/// Sends the parts of a response. They all go to the system in one write, so a small response
/// leaves as one piece. If the system doesn't take all of a part, the rest of it is sent after.
async fn send(stream: &mut TcpStream, parts: [&[u8]; 3]) -> io::Result<()> {
    let mut taken = stream.write_vectored(&parts.map(IoSlice::new)).await?;
    for part in parts {
        stream
            .write_all(part.get(taken..).unwrap_or_default())
            .await?;
        taken = taken.saturating_sub(part.len());
    }
    Ok(())
}

/// Reads the start of the request, up to and including its end. If it's too long, or the client
/// stops sending before the end, this returns as much of it as there is.
async fn read_head(stream: &mut TcpStream, limit_bytes: u64) -> io::Result<Vec<u8>> {
    let mut reading = BufReader::new(stream.take(limit_bytes));
    let mut head = Vec::new();
    loop {
        let count = reading.read_until(b'\n', &mut head).await?;
        if count == 0 || head.ends_with(HEAD_END) {
            return Ok(head);
        }
    }
}

/// Closing a socket while bytes the client sent are still unread resets the connection, and the
/// client can lose the response. So we throw away whatever else comes, unread, until the client
/// has gone.
async fn wait_for_the_client_to_leave(stream: &mut TcpStream) -> io::Result<()> {
    tokio::io::copy(stream, &mut tokio::io::sink()).await?;
    Ok(())
}
