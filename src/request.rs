// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a request asks for, based on its start (its first line and headers). We only look at two
//! things there: the first line, and the `Host` header (the line that says which site it's for).
//! Only those two have to be text. This code uses no other part of the library.

/// What ends each line in the start of a request.
const LINE_END: &[u8] = b"\r\n";

/// What ends the start of a request: the end of its last line, then an empty line.
pub(crate) const HEAD_END: &[u8] = b"\r\n\r\n";

/// The decoded path that the request starting with `head` asks `host` for. Returns `None` if it's
/// for another host, or isn't a request this server responds to.
pub(crate) fn requested_path(head: &[u8], host: &str) -> Option<String> {
    if !head.ends_with(HEAD_END) {
        return None;
    }
    let (first_line, header_lines) = split_at_first(head, LINE_END)?;
    let path = path_of(str::from_utf8(first_line).ok()?)?;
    if the_only_host_in(header_lines)? != host {
        return None;
    }
    // The slash at the start of a path has to be written as it is. An encoded one counts as part
    // of a name.
    if !path.starts_with('/') {
        return None;
    }
    decoded(path)
}

/// The path in a request's first line, `GET <path> HTTP/1.1`.
fn path_of(first_line: &str) -> Option<&str> {
    first_line.strip_prefix("GET ")?.strip_suffix(" HTTP/1.1")
}

/// `path`, URL-decoded: each `%` and the two hexadecimal digits after it become the byte they stand
/// for (RFC 3986, 2.1).
///
/// Returns `None` if the digits are missing, the bytes aren't UTF-8, the path has a query (a `?`),
/// or it contains, without encoding, a character that isn't visible ASCII (a space, for example).
/// A request has to encode those.
fn decoded(path: &str) -> Option<String> {
    let mut path_bytes = Vec::new();
    let mut bytes = path.bytes();
    while let Some(byte) = bytes.next() {
        match byte {
            b'?' => return None,
            b'%' => path_bytes.push(byte_of_digits(bytes.next()?, bytes.next()?)?),
            _ if byte.is_ascii_graphic() => path_bytes.push(byte),
            _ => return None,
        }
    }
    String::from_utf8(path_bytes).ok()
}

fn byte_of_digits(first: u8, second: u8) -> Option<u8> {
    let high = char::from(first).to_digit(16)?;
    let low = char::from(second).to_digit(16)?;
    u8::try_from(high << 4 | low).ok()
}

/// The value of the one `Host` header among these header lines. Returns `None` if there's no
/// `Host`, more than one, or a line that isn't a header.
///
/// A line whose name has a space or a tab in it doesn't count as a header, because some programs
/// would read `Host : x` as a second `Host`.
fn the_only_host_in(header_lines: &[u8]) -> Option<&str> {
    let mut host = None;
    let mut rest = header_lines;
    while let Some((line, lines_after)) = split_at_first(rest, LINE_END) {
        rest = lines_after;
        if line.is_empty() {
            break;
        }
        let (name, value) = split_at_first(line, b":")?;
        if name.contains(&b' ') || name.contains(&b'\t') {
            return None;
        }
        if !name.eq_ignore_ascii_case(b"host") {
            continue;
        }
        if host.is_some() {
            return None;
        }
        host = Some(str::from_utf8(value).ok()?.trim_matches([' ', '\t']));
    }
    host
}

/// What comes before the first `separator` in `bytes`, and what comes after it. Returns `None` if
/// `separator` isn't there.
fn split_at_first<'bytes>(
    bytes: &'bytes [u8],
    separator: &[u8],
) -> Option<(&'bytes [u8], &'bytes [u8])> {
    let place = bytes
        .windows(separator.len())
        .position(|window| window == separator)?;
    let (before, rest) = bytes.split_at_checked(place)?;
    Some((before, rest.strip_prefix(separator)?))
}
