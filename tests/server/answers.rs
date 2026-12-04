// SPDX-License-Identifier: MIT OR Apache-2.0
//! How a server responds to a request.

use pocillator::File;
use pocillator::Settings;

use crate::support::HTML;
use crate::support::INDEX_HTML;
use crate::support::NOT_FOUND;
use crate::support::SCRIPT;
use crate::support::START_JS;
use crate::support::a_server;
use crate::support::serve;

#[tokio::test]
async fn server_serves_each_file_with_its_type_and_length_when_asked_by_name() {
    let serving = a_server();
    let rows = [
        ("index.html", HTML, INDEX_HTML),
        ("scripts/start.js", SCRIPT, START_JS),
    ];

    for (name, content_type, text) in rows {
        let request = serving.get(&format!("/{name}"));
        let answer = serving.answer_to(request.as_bytes()).await;

        let (head, body) = answer.split_once("\r\n\r\n").expect("a head and a body");
        assert!(head.starts_with("HTTP/1.1 200 OK\r\n"), "{name}: {head}");
        assert_eq!(body, text, "{name}");
        let length = format!("Content-Length: {}", text.len());
        let kind = format!("Content-Type: {content_type}");
        assert!(head.lines().any(|line| line == length), "{name}: {head}");
        assert!(head.lines().any(|line| line == kind), "{name}: {head}");
    }
}

#[tokio::test]
async fn server_sends_the_type_it_was_given_when_the_name_ends_otherwise() {
    let file = File::new("picture.png", "text/plain; charset=utf-8", "no picture");
    let serving = serve(Settings::new([file]).bind().expect("a free port"));

    let answer = serving
        .answer_to(serving.get("/picture.png").as_bytes())
        .await;

    let start = "HTTP/1.1 200 OK\r\nContent-Type: text/plain; charset=utf-8\r\n";
    assert!(answer.starts_with(start), "{answer}");
}

#[tokio::test]
async fn server_sends_a_file_byte_for_byte_when_it_is_not_text() {
    let mut bytes = Vec::from_iter(0..=u8::MAX);
    bytes.extend_from_slice(b"\r\n\r\n\xff");
    let file = File::new("picture.png", "image/png", bytes.clone());
    let serving = serve(Settings::new([file]).bind().expect("a free port"));

    let answer = serving
        .bytes_answered_to(serving.get("/picture.png").as_bytes())
        .await;

    assert!(answer.ends_with(&[b"\r\n\r\n", bytes.as_slice()].concat()));
    let length = format!("Content-Length: {}\r\n", bytes.len());
    let head = String::from_utf8_lossy(&answer);
    assert!(head.contains(&length), "{head}");
}

#[tokio::test]
async fn server_answers_404_when_asked_for_any_other_path() {
    let serving = a_server();
    let host = serving.host();
    let paths = [
        "/",
        "*",
        "/favicon.ico",
        "index.html",
        // The slash at the start has to be written as it is, never encoded.
        "%2Findex.html",
        "//index.html",
        "/INDEX.HTML",
        "/index.html/",
        "/index.html?again",
        "/index%252Ehtml",
        "/index.html ",
        "/scripts",
        "/scripts/",
        "/start.js",
        "/scripts/../index.html",
        "/scripts//start.js",
        "/scripts%252Fstart.js",
        &format!("http://{host}/index.html"),
    ];

    for path in paths {
        let answer = serving.answer_to(serving.get(path).as_bytes()).await;

        assert_eq!(answer, NOT_FOUND, "{path}");
    }
}

#[tokio::test]
async fn server_answers_404_when_the_host_is_not_the_bound_address() {
    let serving = a_server();
    let host = serving.host();
    let port = serving.port;
    let rows = [
        String::new(),
        String::from("Host:\r\n"),
        String::from("Host: 127.0.0.1\r\n"),
        format!("Host: localhost:{port}\r\n"),
        format!("Host: example.com:{port}\r\n"),
        format!("Host: {host}0\r\n"),
        format!("Host: {host}\r\nHost: {host}\r\n"),
        format!("Host: {host}\r\nHost: example.com\r\n"),
        format!("Host : {host}\r\n"),
        format!("Host : {host}\r\nHost: {host}\r\n"),
        format!("Host: {host}\r\nHost\t: example.com\r\n"),
        format!("Host: {host}\r\nX Other: a\r\n"),
        format!("Host: {host}\r\n X-Folded: a\r\n"),
        format!("X-Other: a\nHost: {host}\r\n"),
        format!("X-Other: a\rHost: {host}\r\n"),
        format!("Host: {host}\nHost: example.com\r\n"),
    ];

    for host_lines in rows {
        let request = format!("GET /index.html HTTP/1.1\r\n{host_lines}\r\n");
        let answer = serving.answer_to(request.as_bytes()).await;

        assert_eq!(answer, NOT_FOUND, "{host_lines:?}");
    }
}

#[tokio::test]
async fn server_reads_the_host_when_its_name_is_in_another_case() {
    let serving = a_server();
    let request = format!(
        "GET /index.html HTTP/1.1\r\nAccept: */*\r\nhOST:\t{} \r\nAccept-Language: en\r\n\r\n",
        serving.host()
    );

    let answer = serving.answer_to(request.as_bytes()).await;

    assert!(answer.starts_with("HTTP/1.1 200 OK\r\n"), "{answer}");
}

/// Programs sometimes put letters that aren't UTF-8 into headers we don't read.
#[tokio::test]
async fn server_sends_the_file_when_another_header_is_not_utf_8() {
    let serving = a_server();
    let request = [
        b"GET /index.html HTTP/1.1\r\nX-Before: caf\xe9\r\nHost: ",
        serving.host().as_bytes(),
        b"\r\nX-After: \xff\xfe\x00\r\n\r\n",
    ]
    .concat();

    let answer = serving.answer_to(&request).await;

    assert!(answer.starts_with("HTTP/1.1 200 OK\r\n"), "{answer}");
}

#[tokio::test]
async fn server_sends_the_default_headers_when_it_answers_with_a_file() {
    let serving = a_server();

    let answer = serving
        .answer_to(serving.get("/index.html").as_bytes())
        .await;

    let length = INDEX_HTML.len();
    let whole = format!(
        "HTTP/1.1 200 OK\r\n\
        Content-Type: {HTML}\r\n\
        Content-Length: {length}\r\n\
        Cache-Control: no-store\r\n\
        X-Content-Type-Options: nosniff\r\n\
        Referrer-Policy: origin\r\n\
        Cross-Origin-Resource-Policy: same-origin\r\n\
        X-Frame-Options: SAMEORIGIN\r\n\
        Connection: close\r\n\
        \r\n\
        {INDEX_HTML}"
    );
    assert_eq!(answer, whole);
}

#[tokio::test]
async fn server_answers_404_when_the_method_is_not_get() {
    let serving = a_server();
    let host = serving.host();

    for method in [
        "HEAD", "POST", "PUT", "DELETE", "OPTIONS", "TRACE", "get", "GETS",
    ] {
        let request = format!("{method} /index.html HTTP/1.1\r\nHost: {host}\r\n\r\n");
        let answer = serving.answer_to(request.as_bytes()).await;

        assert_eq!(answer, NOT_FOUND, "{method}");
    }
}

#[tokio::test]
async fn server_answers_404_when_the_bytes_are_not_a_request() {
    let serving = a_server();
    let host = serving.host();
    let first_line_not_text = [
        b"GET /index.html\xff HTTP/1.1\r\nHost: ",
        host.as_bytes(),
        b"\r\n\r\n",
    ]
    .concat();
    let host_not_text = [
        b"GET /index.html HTTP/1.1\r\nHost: ",
        host.as_bytes(),
        b"\xff\r\n\r\n",
    ]
    .concat();
    let rows: [(&str, Vec<u8>); 10] = [
        ("a first line that is not text", first_line_not_text),
        ("a host that is not text", host_not_text),
        ("nothing but an end", b"\r\n\r\n".to_vec()),
        (
            "a TLS hello",
            b"\x16\x03\x01\x02\x00\x01\x00\r\n\r\n".to_vec(),
        ),
        ("HTTP/2", b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n".to_vec()),
        (
            "HTTP/1.0",
            format!("GET /index.html HTTP/1.0\r\nHost: {host}\r\n\r\n").into_bytes(),
        ),
        (
            "a line with no colon",
            format!("GET /index.html HTTP/1.1\r\nHost: {host}\r\nnothing\r\n\r\n").into_bytes(),
        ),
        (
            "a first line of two words",
            format!("GET /index.html\r\nHost: {host}\r\n\r\n").into_bytes(),
        ),
        (
            "two spaces",
            format!("GET  /index.html HTTP/1.1\r\nHost: {host}\r\n\r\n").into_bytes(),
        ),
        (
            "a line before the first",
            format!("\r\nGET /index.html HTTP/1.1\r\nHost: {host}\r\n\r\n").into_bytes(),
        ),
    ];

    for (what, request) in rows {
        let answer = serving.answer_to(&request).await;

        assert_eq!(answer, NOT_FOUND, "{what}");
    }
}
