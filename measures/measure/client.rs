// SPDX-License-Identifier: MIT OR Apache-2.0
//! A client that asks for the one file, and reads the whole response.

use std::io::Read;
use std::io::Write;
use std::net::Ipv4Addr;
use std::net::TcpStream;

use crate::Failure;

/// How a response with a file starts.
const ANSWERED: &[u8] = b"HTTP/1.1 200 OK\r\n";

pub(crate) fn connect(port: u16) -> Result<TcpStream, Failure> {
    Ok(TcpStream::connect((Ipv4Addr::LOCALHOST, port))?)
}

/// Asks the server on `port` for the file, and reads the response into `answer`.
pub(crate) fn ask(port: u16, answer: &mut Vec<u8>) -> Result<(), Failure> {
    let request = format!("GET /file HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n");
    let mut client = connect(port)?;
    client.write_all(request.as_bytes())?;
    answer.clear();
    client.read_to_end(answer)?;
    if answer.starts_with(ANSWERED) {
        return Ok(());
    }
    Err("the server did not send the file".into())
}
