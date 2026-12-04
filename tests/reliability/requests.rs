// SPDX-License-Identifier: MIT OR Apache-2.0
//! Random requests.

use std::fmt;

use proptest::arbitrary::any;
use proptest::collection::vec;
use proptest::prop_oneof;
use proptest::sample::Index;
use proptest::sample::select;
use proptest::strategy::Just;
use proptest::strategy::Strategy;

use crate::tries::FILES;

/// How many times a part of a request comes out right for each time it comes out wrong.
const RIGHT_FOR_EACH_WRONG: u32 = 15;

/// At least as many characters as the longest path of a file. Every character in those paths is
/// ASCII.
const LONGEST_PATH: usize = 64;

/// Paths that come close to a file's path, but aren't one.
const WRONG_PATHS: [&str; 19] = [
    "",
    "/",
    "*",
    "/index.html",
    "/second/index.html",
    "/first/second",
    "/first/second/",
    "/first/second/index.html/",
    "/first/second//index.html",
    "//first/second/index.html",
    "/first/second/../second/index.html",
    "/first/second/index.htm%256c",
    "/first/second/index.htm%6",
    "/first/second/index.html%",
    "/first/second/index.html%FF",
    "/first/second/index%2Ghtml",
    "/first/second/index.html?again",
    "first/second/index.html",
    "%2Ffirst/second/index.html",
];

/// A request. If we built it from parts, and every part is right, `file` holds the contents of the
/// file it asks for.
#[derive(Clone)]
pub(crate) struct Request {
    pub(crate) bytes: Vec<u8>,
    pub(crate) file: Option<&'static [u8]>,
}

/// Shows the bytes as text, for anyone reading about a request that failed.
impl fmt::Debug for Request {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.bytes.escape_ascii())
    }
}

/// A part of a request, and whether it's right. A path that's right comes with its file.
#[derive(Clone, Debug)]
struct Part {
    text: String,
    is_right: bool,
    file: Option<&'static [u8]>,
}

impl Part {
    fn right(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            is_right: true,
            file: None,
        }
    }

    fn wrong(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            is_right: false,
            file: None,
        }
    }

    fn path_of_a_file(path: &str, bytes: &'static [u8]) -> Self {
        Self {
            text: path.to_owned(),
            is_right: true,
            file: Some(bytes),
        }
    }
}

/// Requests built from parts. Each part is usually right, and now and then wrong.
pub(crate) fn requests_of_parts(host: &str) -> impl Strategy<Value = Request> + use<> {
    let first_line = vec![
        part("GET", &["", "HEAD", "POST", "get", "GETS", " GET"]).boxed(),
        part(" ", &["", "  ", "\t"]).boxed(),
        path().boxed(),
        part(" ", &["", "  ", "\t"]).boxed(),
        part("HTTP/1.1", &["", "HTTP/1.0", "http/1.1", "HTTP/1.1 "]).boxed(),
        part("\r\n", &["\n", "\r", "\r\r\n"]).boxed(),
    ];
    let lines_before_host = vec(other_line(), 0..3);
    let lines_after_host = vec(other_line(), 0..3);
    let head_end = part("\r\n", &["", "\n", "\r"]);
    let head = (
        first_line,
        lines_before_host,
        host_line(host),
        lines_after_host,
        head_end,
    );
    (head, body()).prop_map(|(head, body)| {
        let (mut parts, lines_before_host, host_line, lines_after_host, head_end) = head;
        parts.extend(lines_before_host);
        parts.push(host_line);
        parts.extend(lines_after_host);
        parts.push(head_end);
        put_together(&parts, &body)
    })
}

/// The request made of `parts`, followed by `body`.
fn put_together(parts: &[Part], body: &[u8]) -> Request {
    let mut bytes = Vec::new();
    let mut file = None;
    for part in parts {
        bytes.extend_from_slice(part.text.as_bytes());
        file = file.or(part.file);
    }
    bytes.extend_from_slice(body);
    let is_right = parts.iter().all(|part| part.is_right);
    Request {
        bytes,
        file: file.filter(|_bytes| is_right),
    }
}

fn part(right: &'static str, wrong: &'static [&'static str]) -> impl Strategy<Value = Part> {
    prop_oneof![
        RIGHT_FOR_EACH_WRONG => Just(Part::right(right)),
        1 => select(wrong).prop_map(Part::wrong),
    ]
}

/// A path. When it's a file's path, any of its characters except the first may be encoded.
fn path() -> impl Strategy<Value = Part> {
    let spellings = vec(spelling(), LONGEST_PATH);
    prop_oneof![
        RIGHT_FOR_EACH_WRONG => (select(&FILES), spellings).prop_map(
            |((path, bytes), spellings)| Part::path_of_a_file(&spelled(path, &spellings), bytes)
        ),
        1 => select(&WRONG_PATHS).prop_map(Part::wrong),
    ]
}

/// How a character of a path is written.
#[derive(Clone, Copy, Debug)]
enum Spelling {
    AsItIs,
    EncodedInCapitals,
    EncodedInSmallLetters,
}

fn spelling() -> impl Strategy<Value = Spelling> {
    prop_oneof![
        8 => Just(Spelling::AsItIs),
        1 => Just(Spelling::EncodedInCapitals),
        1 => Just(Spelling::EncodedInSmallLetters),
    ]
}

fn spelled(path: &str, spellings: &[Spelling]) -> String {
    let mut spelled = String::new();
    for (place, (byte, spelling)) in path.bytes().zip(spellings).enumerate() {
        // The slash at the start of a path has to be written as it is. Otherwise it isn't a path.
        let spelling = if place == 0 {
            &Spelling::AsItIs
        } else {
            spelling
        };
        match spelling {
            Spelling::AsItIs => spelled.push(char::from(byte)),
            Spelling::EncodedInCapitals => spelled.push_str(&format!("%{byte:02X}")),
            Spelling::EncodedInSmallLetters => spelled.push_str(&format!("%{byte:02x}")),
        }
    }
    spelled
}

/// The `Host` line, which says which site the request is for.
fn host_line(host: &str) -> impl Strategy<Value = Part> + use<> {
    let right = vec![
        format!("Host: {host}\r\n"),
        format!("host:{host}\r\n"),
        format!("HOST:\t{host} \r\n"),
    ];
    let wrong = vec![
        String::new(),
        String::from("Host:\r\n"),
        String::from("Host: example.com\r\n"),
        String::from("Host: 127.0.0.1\r\n"),
        format!("Host: {host}0\r\n"),
        format!("Host : {host}\r\n"),
        format!("Hos: {host}\r\n"),
        format!("Host {host}\r\n"),
        format!("Host: {host}\n"),
        format!("Host: {host}\r"),
        format!("Host: {host}\r\r\n"),
        format!("Host: {host}\r\nhost: {host}\r\n"),
    ];
    prop_oneof![
        RIGHT_FOR_EACH_WRONG => select(right).prop_map(Part::right),
        1 => select(wrong).prop_map(Part::wrong),
    ]
}

/// A line the server doesn't look at, or now and then, one that makes any request wrong.
fn other_line() -> impl Strategy<Value = Part> {
    let wrong = ["no colon\r\n", "Host: example.com\r\n"];
    prop_oneof![
        RIGHT_FOR_EACH_WRONG => "X-[A-Za-z]{0,8}:[^\r\n]{0,40}\r\n".prop_map(Part::right),
        1 => select(wrong.to_vec()).prop_map(Part::wrong),
    ]
}

/// What comes after the start of a request (its first line and headers): either nothing, or bytes
/// that can't be mistaken for the end of the headers.
fn body() -> impl Strategy<Value = Vec<u8>> {
    prop_oneof![
        Just(Vec::new()),
        vec(any::<u8>(), 0..200).prop_map(|mut body| {
            body.insert(0, b'b');
            body
        }),
    ]
}

/// Right requests, with up to four changes made at random places.
pub(crate) fn changed_requests(host: &str) -> impl Strategy<Value = Request> + use<> {
    let host = host.to_owned();
    (select(&FILES), vec(change(), 1..=4)).prop_map(move |((path, _bytes), changes)| {
        let request =
            format!("GET {path} HTTP/1.1\r\nAccept: */*\r\nHost: {host}\r\nX-Last: 1\r\n\r\n");
        let mut bytes = request.into_bytes();
        for change in changes {
            change.make_in(&mut bytes);
        }
        Request { bytes, file: None }
    })
}

/// Any byte except `%`, because a `%` could turn a path into another way of writing the same path.
fn byte_that_encodes_nothing() -> impl Strategy<Value = u8> {
    any::<u8>().prop_map(|byte| if byte == b'%' { b'&' } else { byte })
}

/// A change to a request: from `start` on, `put_in` replaces the next `length` bytes.
#[derive(Clone, Debug)]
struct Change {
    start: Index,
    length: usize,
    put_in: Vec<u8>,
}

impl Change {
    fn make_in(self, bytes: &mut Vec<u8>) {
        let start = self.start.index(bytes.len().saturating_add(1));
        let end = start.saturating_add(self.length).min(bytes.len());
        bytes.splice(start..end, self.put_in);
    }
}

fn change() -> impl Strategy<Value = Change> {
    let put_in = prop_oneof![
        vec(byte_that_encodes_nothing(), 0..4),
        select(vec![
            b"\r\n".to_vec(),
            b"\r\n\r\n".to_vec(),
            b" ".to_vec(),
            b"/".to_vec()
        ]),
    ];
    (any::<Index>(), 0_usize..8, put_in).prop_map(|(start, length, put_in)| Change {
        start,
        length,
        put_in,
    })
}

/// Bytes that aren't a request at all: none, some, or more than the start of a request may hold.
pub(crate) fn random_bytes() -> impl Strategy<Value = Request> {
    let bytes = prop_oneof![
        8 => vec(any::<u8>(), 0..300),
        8 => vec(select(b"GET /:Host.1\r\n \t%?".to_vec()), 0..300),
        1 => vec(any::<u8>(), 8_000..20_000),
    ];
    bytes.prop_map(|bytes| Request { bytes, file: None })
}
