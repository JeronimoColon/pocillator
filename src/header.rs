// SPDX-License-Identifier: MIT OR Apache-2.0
//! The headers sent with every response: the program's own, and the defaults it didn't replace.
//! This code uses `error.rs`.

use crate::error::BindError;

/// A header to send with every response.
#[derive(Debug)]
pub(crate) struct Header {
    pub(crate) name: String,
    pub(crate) value: String,
}

/// The headers we send unless the program gives one with the same name. They tell the browser to
/// keep nothing for later, not to guess a file's type, and to tell other sites no more of a page's
/// address than its origin (`http://127.0.0.1:<port>`). They also stop any page but the server's
/// own from loading a file as its script, picture, style sheet or the like, or from showing it in
/// a frame.
const DEFAULT_HEADERS: [(&str, &str); 5] = [
    ("Cache-Control", "no-store"),
    ("X-Content-Type-Options", "nosniff"),
    ("Referrer-Policy", "origin"),
    ("Cross-Origin-Resource-Policy", "same-origin"),
    ("X-Frame-Options", "SAMEORIGIN"),
];

/// The headers that only the server decides. It writes the first three itself. It never sends the
/// last one, because it would change how a client reads the rest of the response.
const RESERVED_HEADERS: [&str; 4] = [
    "Content-Type",
    "Content-Length",
    "Connection",
    "Transfer-Encoding",
];

/// The characters a header's name may have besides letters and digits (RFC 9110, 5.6.2).
const NAME_SYMBOLS: &str = "!#$%&'*+-.^_`|~";

/// The header lines for every response: the defaults that `headers` don't replace, then `headers`.
///
/// # Errors
///
/// Returns a [`BindError`] if one of `headers` isn't legal, is one that only the server decides, or
/// is given twice.
pub(crate) fn header_lines(headers: &[Header]) -> Result<String, BindError> {
    let mut lines = String::new();
    for (name, value) in DEFAULT_HEADERS {
        if !headers.iter().any(|header| header.is_named(name)) {
            lines.push_str(&line(name, value));
        }
    }
    for (place, header) in headers.iter().enumerate() {
        check(header)?;
        let earlier_headers = headers.iter().take(place);
        if has_one_named(earlier_headers, &header.name) {
            return Err(BindError::DuplicateHeader(header.name.clone()));
        }
        lines.push_str(&line(&header.name, &header.value));
    }
    Ok(lines)
}

/// Whether one of `headers` has this name, ignoring upper and lower case.
fn has_one_named<'headers>(
    mut headers: impl Iterator<Item = &'headers Header>,
    name: &str,
) -> bool {
    headers.any(|header| header.is_named(name))
}

/// Whether `value` can be sent as a header's value: only visible ASCII characters, with spaces and
/// tabs allowed inside but not at either end. (RFC 9110, 5.5, also allows letters outside ASCII,
/// but programs that read headers don't all read those the same way.)
pub(crate) fn is_legal_value(value: &str) -> bool {
    let has_space_outside = value.starts_with([' ', '\t']) || value.ends_with([' ', '\t']);
    let is_made_of_legal_characters = value
        .chars()
        .all(|character| character.is_ascii_graphic() || matches!(character, ' ' | '\t'));
    is_made_of_legal_characters && !has_space_outside
}

impl Header {
    fn is_named(&self, name: &str) -> bool {
        self.name.eq_ignore_ascii_case(name)
    }
}

fn check(header: &Header) -> Result<(), BindError> {
    if RESERVED_HEADERS.iter().any(|name| header.is_named(name)) {
        return Err(BindError::ReservedHeader(header.name.clone()));
    }
    if !is_legal_name(&header.name) || !is_legal_value(&header.value) {
        return Err(BindError::InvalidHeader(header.name.clone()));
    }
    Ok(())
}

fn is_legal_name(name: &str) -> bool {
    let is_made_of_legal_characters = name
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || NAME_SYMBOLS.contains(character));
    is_made_of_legal_characters && !name.is_empty()
}

fn line(name: &str, value: &str) -> String {
    format!("{name}: {value}\r\n")
}
