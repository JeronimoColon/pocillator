// SPDX-License-Identifier: MIT OR Apache-2.0
//! The two kinds of response, a file and a plain "not found" (a 404), as the bytes we send. This
//! code uses no other part of the library.

/// The parts of a response that belong to it alone: the first lines of its start (its status line
/// and headers), and its body. We keep them apart so that a file's bytes are sent just as they
/// came, and never copied. The rest of the start is the same for every response, so it isn't kept
/// here.
pub(crate) struct Answer {
    pub(crate) first_lines: Vec<u8>,
    pub(crate) body: Vec<u8>,
}

/// The response that sends a whole file of this type.
pub(crate) fn file_answer(content_type: &str, bytes: Vec<u8>) -> Answer {
    answer("200 OK", content_type, bytes)
}

/// The response to everything else.
pub(crate) fn not_found_answer() -> Answer {
    answer("404 Not Found", "text/plain; charset=utf-8", Vec::new())
}

/// The last lines of every response's start, beginning with `header_lines`.
pub(crate) fn last_lines(header_lines: &str) -> Vec<u8> {
    format!("{header_lines}Connection: close\r\n\r\n").into_bytes()
}

fn answer(status: &str, content_type: &str, body: Vec<u8>) -> Answer {
    let length = body.len();
    let first_lines = format!(
        "HTTP/1.1 {status}\r\n\
        Content-Type: {content_type}\r\n\
        Content-Length: {length}\r\n"
    );
    Answer {
        first_lines: first_lines.into_bytes(),
        body,
    }
}
