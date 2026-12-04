// SPDX-License-Identifier: MIT OR Apache-2.0
//! Setting up a server when the system refuses to give it a port. This test runs as a program of
//! its own, because it limits how many files the whole program may open.

use pocillator::BindError;
use pocillator::File;
use pocillator::Settings;

use open_files::allow_few_open_files;
use open_files::every_file_this_process_may_open;

#[cfg(test)]
#[path = "support/open_files.rs"]
mod open_files;

/// A base path. What we're told about the refusal must never include it.
const BASE_PATH: &str = "not-for-all-to-see";

#[tokio::test]
async fn settings_name_the_port_and_the_systems_reason_when_it_refuses_one_that_is_not_taken() {
    allow_few_open_files();
    let reason = "Too many open files (os error 24)";
    let rows = [
        (vec![29_794], 29_794, "cannot listen on port 29794"),
        (vec![], 0, "cannot listen on a free port"),
    ];

    for (ports, refused_port, start) in rows {
        let page = File::new("index.html", "text/plain", "a page");
        let settings = Settings::new([page]).base_path(BASE_PATH).ports(ports);
        let files = every_file_this_process_may_open();
        let error = settings.bind().expect_err("no socket can be opened");
        drop(files);

        assert_eq!(error.to_string(), format!("{start}: {reason}"));
        assert!(!format!("{error:?}").contains(BASE_PATH), "{error:?}");
        let BindError::CannotListen { port, cause, .. } = error else {
            panic!("{error:?}");
        };
        assert_eq!(port, refused_port);
        assert_eq!(cause.raw_os_error(), Some(24));
    }
}
