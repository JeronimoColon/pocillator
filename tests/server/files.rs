// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files we hand a server.

use pocillator::BindError;
use pocillator::File;
use pocillator::Settings;

use crate::support::HTML;
use crate::support::INDEX_HTML;

/// With one slash too many, or with nothing at all, a file's name could never match any address
/// that someone would actually write.
#[tokio::test]
async fn settings_refuse_a_file_when_a_part_of_its_name_is_empty() {
    for name in ["", "/", "/index.html", "pages/", "pages//index.html"] {
        let error = Settings::new([File::new(name, HTML, INDEX_HTML)])
            .bind()
            .expect_err("the file is refused");

        assert!(
            matches!(&error, BindError::InvalidFileName(refused) if refused == name),
            "{name}: {error:?}"
        );
    }
}

/// One of the two could never be served.
#[tokio::test]
async fn settings_refuse_a_file_when_another_has_its_name() {
    let files = [
        File::new("index.html", HTML, INDEX_HTML),
        File::new("other.html", HTML, INDEX_HTML),
        File::new("index.html", HTML, "another page"),
    ];

    let error = Settings::new(files)
        .bind()
        .expect_err("the file is refused");

    assert!(
        matches!(&error, BindError::DuplicateFileName(name) if name == "index.html"),
        "{error:?}"
    );
}

#[test]
fn file_shows_everything_but_its_bytes_when_printed() {
    let file = File::new("index.html", HTML, "not-for-all-to-see");

    let shown = format!("{file:?}");

    assert!(shown.contains("index.html"), "{shown}");
    assert!(shown.contains(HTML), "{shown}");
    assert!(!shown.contains("not-for-all-to-see"), "{shown}");
}
