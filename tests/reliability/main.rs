// SPDX-License-Identifier: MIT OR Apache-2.0
//! We send random requests, some right and some broken, cut into random pieces. Every one gets a
//! response, but only a request that's exactly right gets a file, and none of the server's tasks
//! panics. These tests run as a program of their own, because they change what the whole program
//! does when something panics.

#[cfg(test)]
#[path = "../support/client.rs"]
mod client;
#[cfg(test)]
mod requests;
#[cfg(test)]
mod tries;

use proptest::prop_assert;

use requests::changed_requests;
use requests::random_bytes;
use requests::requests_of_parts;
use tries::FILES;
use tries::NOT_FOUND;
use tries::ServerToTry;
use tries::answer_with;
use tries::check_same;

#[test]
fn server_sends_a_file_only_when_every_part_of_the_request_is_right() {
    let server = ServerToTry::new();

    server.try_each(
        &requests_of_parts(&server.host()),
        |request, answer| match request.file {
            Some(file) => check_same(answer, &answer_with(file)),
            None => check_same(answer, NOT_FOUND),
        },
    );

    server.end();
}

#[test]
fn server_sends_only_the_file_asked_for_when_a_right_request_is_changed_at_random() {
    let server = ServerToTry::new();
    let host = server.host();

    server.try_each(&changed_requests(&host), |request, answer| {
        for (path, bytes) in FILES {
            if answer == answer_with(bytes) {
                let start = format!("GET {path} HTTP/1.1\r\n");
                prop_assert!(request.bytes.starts_with(start.as_bytes()));
                prop_assert!(holds(&request.bytes, host.as_bytes()));
                return Ok(());
            }
        }
        check_same(answer, NOT_FOUND)
    });

    server.end();
}

#[test]
fn server_sends_no_file_when_the_bytes_are_random() {
    let server = ServerToTry::new();

    server.try_each(&random_bytes(), |_request, answer| {
        check_same(answer, NOT_FOUND)
    });

    server.end();
}

/// Whether `part` is anywhere in `bytes`.
fn holds(bytes: &[u8], part: &[u8]) -> bool {
    bytes.windows(part.len()).any(|window| window == part)
}
