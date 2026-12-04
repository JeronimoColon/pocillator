// SPDX-License-Identifier: MIT OR Apache-2.0
//! The headers we hand a server.

use pocillator::BindError;
use pocillator::File;
use pocillator::Settings;

use crate::support::HTML;
use crate::support::INDEX_HTML;
use crate::support::Serving;
use crate::support::a_page;
use crate::support::serve;

/// The start of the response to a request for `path`: its status line and headers.
async fn head_at(serving: &Serving, path: &str) -> String {
    let answer = serving.answer_to(serving.get(path).as_bytes()).await;
    let (head, _body) = answer.split_once("\r\n\r\n").expect("a head and a body");
    head.to_owned()
}

/// The lines in `head` for the header `name`, whatever mix of upper and lower case they use.
fn lines_named<'head>(head: &'head str, name: &str) -> Vec<&'head str> {
    let mut lines = Vec::new();
    for line in head.lines() {
        if let Some((line_name, _value)) = line.split_once(':')
            && line_name.eq_ignore_ascii_case(name)
        {
            lines.push(line);
        }
    }
    lines
}

/// A header name with every symbol a header name may contain (RFC 9110, section 5.6.2), plus some
/// letters and digits.
const ALL_SYMBOLS: &str = "!#$%&'*+-.^_`|~azAZ09";

#[tokio::test]
async fn server_sends_the_given_headers_when_it_answers_with_a_file_or_a_404() {
    let settings = Settings::new(a_page())
        .header("Content-Security-Policy", "default-src 'self'")
        .header("X-Tab", "before\tafter")
        .header("X-Empty", "")
        .header(ALL_SYMBOLS, "all");
    let serving = serve(settings.bind().expect("a free port"));

    for path in ["/index.html", "/nothing-here"] {
        let head = head_at(&serving, path).await;

        for (name, line) in [
            (
                "Content-Security-Policy",
                "Content-Security-Policy: default-src 'self'",
            ),
            ("X-Tab", "X-Tab: before\tafter"),
            ("X-Empty", "X-Empty: "),
            (ALL_SYMBOLS, "!#$%&'*+-.^_`|~azAZ09: all"),
            ("Cache-Control", "Cache-Control: no-store"),
        ] {
            assert_eq!(lines_named(&head, name), [line], "{path}");
        }
    }
}

#[tokio::test]
async fn server_sends_a_default_header_once_with_the_new_value_when_it_is_given_in_any_case() {
    let settings = Settings::new(a_page())
        .header("cache-control", "max-age=60")
        .header("X-CONTENT-TYPE-OPTIONS", "other")
        .header("Referrer-Policy", "no-referrer")
        .header("cross-origin-resource-policy", "cross-origin")
        .header("X-Frame-Options", "DENY");
    let serving = serve(settings.bind().expect("a free port"));

    for path in ["/index.html", "/nothing-here"] {
        let head = head_at(&serving, path).await;

        for line in [
            "cache-control: max-age=60",
            "X-CONTENT-TYPE-OPTIONS: other",
            "Referrer-Policy: no-referrer",
            "cross-origin-resource-policy: cross-origin",
            "X-Frame-Options: DENY",
        ] {
            let (name, _value) = line.split_once(':').expect("a header");
            assert_eq!(lines_named(&head, name), [line], "{path}");
        }
    }
}

#[tokio::test]
async fn settings_refuse_a_header_when_its_name_or_its_value_is_not_legal() {
    let rows = [
        ("", "value"),
        ("X Space", "value"),
        ("X-Colon:", "value"),
        ("X-Line\r\nSet-Cookie", "value"),
        ("X-\u{e9}", "value"),
        ("X-Break", "value\r\nSet-Cookie: a=b"),
        ("X-Break", "value\r"),
        ("X-Break", "value\n"),
        ("X-Nothing", "before\0after"),
        ("X-Delete", "before\u{7f}after"),
        ("X-Letter", "\u{e9}"),
        ("X-Space", " value"),
        ("X-Space", "value\t"),
    ];

    for (name, value) in rows {
        let error = Settings::new(a_page())
            .header(name, value)
            .bind()
            .expect_err("the header is refused");

        assert!(
            matches!(&error, BindError::InvalidHeader(refused) if refused == name),
            "{name:?}: {value:?}: {error:?}"
        );
    }
}

/// There's no way to know which of the two the caller meant. A default header can be replaced only
/// once, like any other.
#[tokio::test]
async fn settings_refuse_a_header_when_it_is_given_twice() {
    let rows = [
        ("X-Other", "X-Other"),
        ("X-Other", "x-other"),
        ("Cache-Control", "CACHE-CONTROL"),
    ];

    for (first, second) in rows {
        let error = Settings::new(a_page())
            .header(first, "one")
            .header(second, "two")
            .bind()
            .expect_err("the header is refused");

        assert!(
            matches!(&error, BindError::DuplicateHeader(refused) if refused == second),
            "{first}: {error:?}"
        );
        assert_eq!(
            error.to_string(),
            format!("the header {second:?} is given twice")
        );
    }
}

#[tokio::test]
async fn settings_refuse_a_header_when_the_server_alone_decides_it() {
    for name in [
        "Content-Type",
        "content-length",
        "CONNECTION",
        "Transfer-encoding",
    ] {
        let error = Settings::new(a_page())
            .header(name, "value")
            .bind()
            .expect_err("the header is refused");

        assert!(
            matches!(&error, BindError::ReservedHeader(refused) if refused == name),
            "{name}: {error:?}"
        );
    }
}

#[tokio::test]
async fn settings_refuse_a_file_when_its_type_is_empty_or_not_a_legal_header_value() {
    for content_type in [
        "",
        "text/html\r\nSet-Cookie: a=b",
        "text/html\n",
        " text/html",
        "\u{e9}",
    ] {
        let files = [
            File::new("index.html", HTML, INDEX_HTML),
            File::new("other.html", content_type, INDEX_HTML),
        ];
        let error = Settings::new(files)
            .bind()
            .expect_err("the file is refused");

        assert!(
            matches!(&error, BindError::InvalidContentType(name) if name == "other.html"),
            "{content_type:?}: {error:?}"
        );
    }
}
