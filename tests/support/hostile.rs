// SPDX-License-Identifier: MIT OR Apache-2.0
//! Clients that mean harm.

use std::net::Ipv4Addr;
use std::time::Duration;

use tokio::io::AsyncReadExt;
use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;

/// How long a slow client waits between two bytes.
const SLOW_PAUSE: Duration = Duration::from_millis(20);

/// What a flooding client sends, over and over. Nothing in it ends the start of a request (its
/// first line and headers).
static FLOOD: [u8; 64 * 1024] = [b'a'; 64 * 1024];

/// How a hostile client behaves.
#[derive(Clone, Copy)]
pub(crate) enum Kind {
    /// It says nothing.
    Silent,
    /// It sends a byte now and then.
    Slow,
    /// It never stops sending.
    Flooding,
}

/// A hostile client of the server on `port`. It ends when the server lets it go, and returns how
/// many bytes it sent.
pub(crate) async fn hostile_client(port: u16, kind: Kind) -> usize {
    let client = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).await;
    // With too many clients, the system may refuse one. That's fine: the client has still done its
    // part.
    match client {
        Ok(client) => stay(client, kind).await,
        Err(_refused) => 0,
    }
}

async fn stay(mut client: TcpStream, kind: Kind) -> usize {
    let mut sent: usize = 0;
    match kind {
        Kind::Silent => {
            let _let_go = client.read(&mut [0; 1]).await;
        }
        Kind::Slow => {
            while client.write_all(b"G").await.is_ok() {
                sent = sent.saturating_add(1);
                tokio::time::sleep(SLOW_PAUSE).await;
            }
        }
        Kind::Flooding => {
            while client.write_all(&FLOOD).await.is_ok() {
                sent = sent.saturating_add(FLOOD.len());
            }
        }
    }
    sent
}
