// SPDX-License-Identifier: MIT OR Apache-2.0
//! After thousands of connections of every kind, the server holds what it held before them. This
//! test runs as a program of its own, because it counts the memory and open files of the whole
//! program.

use std::io::Read;
use std::io::Write;
use std::net::Ipv4Addr;
use std::net::TcpStream;

use pocillator::File;
use pocillator::Settings;

use server_thread::DEADLINE;
use server_thread::ServerThread;
use server_thread::wait_until;
use this_process::memory_kib;
use this_process::open_files;

#[cfg(test)]
#[path = "support/server_thread.rs"]
mod server_thread;
#[cfg(test)]
#[path = "support/this_process.rs"]
mod this_process;

/// Rounds we run before we start counting. The allocator (the part of the program that hands out
/// memory) holds on to memory that was freed, so it can hand it out again. By the end of these
/// rounds, it holds as much as these connections will ever need.
const WARM_UP_ROUNDS: usize = 500;

/// Rounds we count: 12,000 connections in all.
const ROUNDS: usize = 2000;

/// How much more memory the program may use at the end. It's more than the allocator might still
/// come to hold on to, and less than a leak of 22 bytes for each connection would add up to.
const MEMORY_KEPT_KIB: usize = 256;

#[test]
fn server_has_what_it_had_when_thousands_of_connections_have_ended() {
    let page = File::new("index.html", "text/plain", "a page");
    let server = ServerThread::start(Settings::new([page]));
    for _ in 0..WARM_UP_ROUNDS {
        one_client_of_each_kind(&server);
    }
    wait_until("the first connections end", || server.connections() == 0);
    let open_files_before = open_files();
    let memory_before = memory_kib();

    for _ in 0..ROUNDS {
        one_client_of_each_kind(&server);
    }

    wait_until("every connection ends, and its file with it", || {
        server.connections() == 0 && open_files() == open_files_before
    });
    let memory_more = memory_kib().saturating_sub(memory_before);
    println!("after the connections, {memory_more} KiB more than before");
    assert!(memory_more <= MEMORY_KEPT_KIB, "{memory_more} KiB more");
    server.end();
}

/// Six clients, one after another: two that leave before they've sent a request, one that leaves
/// without reading its response, and three that read theirs.
fn one_client_of_each_kind(server: &ServerThread) {
    drop(connect(server));
    send(&mut connect(server), b"GET /");
    send(&mut connect(server), server.get("index.html").as_bytes());
    answer_to(server, server.get("index.html").as_bytes());
    answer_to(server, server.get("nothing-here").as_bytes());
    answer_to(server, &[b'a'; 10_000]);
}

fn connect(server: &ServerThread) -> TcpStream {
    let address = (Ipv4Addr::LOCALHOST, server.port).into();
    let client =
        TcpStream::connect_timeout(&address, DEADLINE).expect("the server's port takes it");
    client
        .set_read_timeout(Some(DEADLINE))
        .expect("a time limit can be set");
    client
}

fn send(client: &mut TcpStream, bytes: &[u8]) {
    client.write_all(bytes).expect("the server reads it");
}

fn answer_to(server: &ServerThread, request: &[u8]) {
    let mut client = connect(server);
    send(&mut client, request);
    let mut answer = Vec::new();
    client
        .read_to_end(&mut answer)
        .expect("the answer can be read");
    assert!(answer.starts_with(b"HTTP/1.1 "));
}
