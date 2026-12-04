// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the error says when settings are refused. It never includes the base path, because a caller
//! may want to keep that secret.

use std::error::Error;

use pocillator::BindError;
use pocillator::File;
use pocillator::Settings;

use crate::ports::a_taken_port;
use crate::support::a_page;

/// A base path to look for in what the errors say.
const BASE_PATH: &str = "not-for-all-to-see";

/// One refusal of each kind, all from settings that have the base path.
async fn a_refusal_of_each_kind() -> Vec<BindError> {
    let (_listener, taken_port) = a_taken_port().await;
    let with_base_path = || Settings::new(a_page()).base_path(BASE_PATH);
    let with_file = |name: &str, content_type: &str| {
        let files = [File::new(name, content_type, "text")];
        Settings::new(files).base_path(BASE_PATH)
    };
    let twice = || File::new("twice", "text/plain", "text");
    let refused = [
        with_base_path().ports([taken_port]),
        with_base_path().base_path(format!("{BASE_PATH}/")),
        with_file("/index.html", "text/plain"),
        Settings::new([twice(), twice()]).base_path(BASE_PATH),
        with_file("index.html", "text/plain\n"),
        with_base_path().header("X-Break", "a\r\nb"),
        with_base_path().header("Connection", "close"),
        with_base_path()
            .header("X-Twice", "one")
            .header("x-twice", "two"),
    ];
    let mut refusals = Vec::new();
    for settings in refused {
        refusals.push(settings.bind().expect_err("the settings are refused"));
    }
    refusals
}

/// A number for each kind of refusal except `CannotListen`, which `port_refused.rs` tests. If a new
/// kind is added later, the compiler can't point us here, so `error.rs` reminds whoever adds one.
fn number_of(refusal: &BindError) -> usize {
    match refusal {
        BindError::AllPortsTaken => 0,
        BindError::InvalidBasePath => 1,
        BindError::InvalidFileName(_) => 2,
        BindError::DuplicateFileName(_) => 3,
        BindError::InvalidContentType(_) => 4,
        BindError::InvalidHeader(_) => 5,
        BindError::ReservedHeader(_) => 6,
        BindError::DuplicateHeader(_) => 7,
        _ => panic!("not among the kinds above: {refusal}"),
    }
}

#[tokio::test]
async fn settings_never_tell_the_base_path_when_they_are_refused() {
    for (number, refusal) in a_refusal_of_each_kind().await.iter().enumerate() {
        assert_eq!(number_of(refusal), number, "{refusal:?}");
        for told in [
            refusal.to_string(),
            format!("{refusal:?}"),
            format!("{refusal:#?}"),
        ] {
            assert!(!told.contains(BASE_PATH), "{told}");
        }
        assert!(refusal.source().is_none(), "{refusal:?}");
    }
}
