// SPDX-License-Identifier: MIT OR Apache-2.0
//! The base path: the folder that every address starts with.

use pocillator::BindError;
use pocillator::Settings;

use crate::support::NOT_FOUND;
use crate::support::a_page;
use crate::support::a_server;
use crate::support::serve;

/// A caller's own type for a base path. Nobody can print it or copy it.
struct Hidden(String);

impl AsRef<str> for Hidden {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

#[tokio::test]
async fn server_has_its_files_at_the_top_when_it_has_no_base_path() {
    let serving = a_server();

    let answer = serving
        .answer_to(serving.get("/index.html").as_bytes())
        .await;

    assert!(answer.starts_with("HTTP/1.1 200 OK\r\n"), "{answer}");
}

#[tokio::test]
async fn server_has_its_files_under_the_base_path_when_it_has_two_parts() {
    let settings = Settings::new(a_page()).base_path(Hidden(String::from("first/second")));
    let serving = serve(settings.bind().expect("a free port"));

    for path in ["/first/second/index.html", "/first/second/scripts/start.js"] {
        let answer = serving.answer_to(serving.get(path).as_bytes()).await;

        assert!(
            answer.starts_with("HTTP/1.1 200 OK\r\n"),
            "{path}: {answer}"
        );
    }
    for path in [
        "/index.html",
        "/first/index.html",
        "/second/index.html",
        "/first/second",
        "/first/second/",
        "/first/secondindex.html",
        "/first/second0/index.html",
        "/FIRST/second/index.html",
        "/first/second//index.html",
        "//first/second/index.html",
        "first/second/index.html",
        "/first%252Fsecond/index.html",
        "/first/second/first/second/index.html",
    ] {
        let answer = serving.answer_to(serving.get(path).as_bytes()).await;

        assert_eq!(answer, NOT_FOUND, "{path}");
    }
}

/// With one slash too many, or with nothing at all, a base path could never match any address that
/// someone would actually write.
#[tokio::test]
async fn settings_refuse_a_base_path_when_a_part_of_it_is_empty() {
    for base_path in ["", "/", "/first", "first/", "first//second"] {
        let error = Settings::new(a_page())
            .base_path(base_path)
            .bind()
            .expect_err("the base path is refused");

        assert!(
            matches!(error, BindError::InvalidBasePath),
            "{base_path}: {error:?}"
        );
    }
}

/// A caller can keep its base path a secret.
#[tokio::test]
async fn settings_and_server_never_show_the_base_path_when_printed() {
    let settings = Settings::new(a_page()).base_path(Hidden(String::from("not-for-all-to-see")));
    let settings_shown = format!("{settings:?}");
    let server_shown = format!("{:?}", settings.bind().expect("a free port"));
    let refused = Settings::new(a_page()).base_path(Hidden(String::from("/not-for-all-to-see")));
    let error = refused.bind().expect_err("the base path is refused");

    for shown in [
        settings_shown,
        server_shown,
        format!("{error:?}"),
        error.to_string(),
    ] {
        assert!(!shown.contains("not-for-all-to-see"), "{shown}");
    }
}
