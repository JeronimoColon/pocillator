// SPDX-License-Identifier: MIT OR Apache-2.0
//! A client that means well. Like a browser, it tries again when its connection fails.

use std::io;
use std::net::Ipv4Addr;
use std::time::Duration;
use std::time::Instant;

use tokio::io::AsyncReadExt;
use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;

/// How long it waits before it tries again.
const TRY_AGAIN_AFTER: Duration = Duration::from_millis(5);

/// Everything the server on `port` sends back for `request` on the first try that doesn't fail, and
/// the moment the response came. With far too many clients, Linux itself now and then resets a
/// connection before the server even knows about it. That's Linux's SYN cookies at work, a defense
/// against floods of new connections (seen on Linux 7.2).
pub(crate) async fn honest_client(port: u16, request: String) -> (Vec<u8>, Instant) {
    loop {
        if let Ok(answer) = ask(port, &request).await {
            return (answer, Instant::now());
        }
        tokio::time::sleep(TRY_AGAIN_AFTER).await;
    }
}

async fn ask(port: u16, request: &str) -> io::Result<Vec<u8>> {
    let mut client = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).await?;
    client.write_all(request.as_bytes()).await?;
    let mut answer = Vec::new();
    client.read_to_end(&mut answer).await?;
    Ok(answer)
}
