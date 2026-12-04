// SPDX-License-Identifier: MIT OR Apache-2.0
//! A server we send many random requests to, and how we watch it for faults.

use std::cell::Cell;
use std::sync::Once;
use std::time::Duration;

use pocillator::File;
use pocillator::Settings;
use proptest::arbitrary::any;
use proptest::collection::vec;
use proptest::prop_assert_eq;
use proptest::sample::Index;
use proptest::strategy::Strategy;
use proptest::test_runner::Config;
use proptest::test_runner::TestCaseError;
use proptest::test_runner::TestRunner;
use tokio::runtime::Runtime;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

use crate::client::answer_to_pieces;
use crate::requests::Request;

/// How many requests each test sends. The number stays the same, but the requests are new on every
/// run.
const REQUESTS: u32 = 1000;

/// The most places we cut one request at.
const MOST_CUTS: usize = 6;

const BASE_PATH: &str = "first/second";
const CONTENT_TYPE: &str = "application/octet-stream";

/// The files the server has: the path of each, and what is in it.
pub(crate) const FILES: [(&str, &[u8]); 2] = [
    ("/first/second/index.html", b"<p>\xc2\xbd</p>\n"),
    ("/first/second/pictures/one.png", b"\x89PNG\r\n\r\n\0\xff"),
];

/// The names those files have under the base path.
const FILE_NAMES: [&str; 2] = ["index.html", "pictures/one.png"];

/// The whole response to every request that doesn't get a file.
pub(crate) const NOT_FOUND: &[u8] = b"HTTP/1.1 404 Not Found\r\n\
    Content-Type: text/plain; charset=utf-8\r\n\
    Content-Length: 0\r\n\
    Cache-Control: no-store\r\n\
    X-Content-Type-Options: nosniff\r\n\
    Referrer-Policy: origin\r\n\
    Cross-Origin-Resource-Policy: same-origin\r\n\
    X-Frame-Options: SAMEORIGIN\r\n\
    Connection: close\r\n\
    \r\n";

/// The whole response that sends a file holding `bytes`.
pub(crate) fn answer_with(bytes: &[u8]) -> Vec<u8> {
    let length = bytes.len();
    let head = format!(
        "HTTP/1.1 200 OK\r\n\
        Content-Type: {CONTENT_TYPE}\r\n\
        Content-Length: {length}\r\n\
        Cache-Control: no-store\r\n\
        X-Content-Type-Options: nosniff\r\n\
        Referrer-Policy: origin\r\n\
        Cross-Origin-Resource-Policy: same-origin\r\n\
        X-Frame-Options: SAMEORIGIN\r\n\
        Connection: close\r\n\
        \r\n"
    );
    [head.as_bytes(), bytes].concat()
}

/// Checks that `answer` is `expected`. If it isn't, we show both as text.
pub(crate) fn check_same(answer: &[u8], expected: &[u8]) -> Result<(), TestCaseError> {
    let answer = answer.escape_ascii().to_string();
    prop_assert_eq!(answer, expected.escape_ascii().to_string());
    Ok(())
}

thread_local! {
    /// How many times a task panicked on this thread. Each test and its server share a thread.
    static FAULTS: Cell<u32> = const { Cell::new(0) };
}

static WATCH: Once = Once::new();

/// Counts every panic from now on, and still shows it. The tokio runtime keeps a task's panic to
/// itself, so a test that didn't count panics would never find out about it.
fn watch_for_faults() {
    WATCH.call_once(|| {
        let show = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |fault| {
            FAULTS.set(FAULTS.get().saturating_add(1));
            show(fault);
        }));
    });
}

/// A running server. It runs on the test's own thread, while each request is being tried.
pub(crate) struct ServerToTry {
    runtime: Runtime,
    port: u16,
    stop: oneshot::Sender<()>,
    running: JoinHandle<()>,
}

impl ServerToTry {
    pub(crate) fn new() -> Self {
        watch_for_faults();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("a runtime can be made");
        let (stop, stopped) = oneshot::channel();
        let (port, running) = runtime.block_on(async {
            let server = settings().bind().expect("a free port");
            (server.port(), tokio::spawn(server.run(stopped)))
        });
        Self {
            runtime,
            port,
            stop,
            running,
        }
    }

    /// What a right request puts in its `Host` header.
    pub(crate) fn host(&self) -> String {
        format!("127.0.0.1:{}", self.port)
    }

    /// Sends [`REQUESTS`] requests made by `requests`, each cut into random pieces, and checks each
    /// response.
    pub(crate) fn try_each(
        &self,
        requests: &impl Strategy<Value = Request>,
        check: impl Fn(&Request, &[u8]) -> Result<(), TestCaseError>,
    ) {
        let config = Config {
            cases: REQUESTS,
            failure_persistence: None,
            ..Config::default()
        };
        let cuts = vec(any::<Index>(), 0..=MOST_CUTS);
        let tried = TestRunner::new(config).run(&(requests, cuts), |(request, cuts)| {
            let pieces = cut(&request.bytes, &cuts);
            let answer = self.runtime.block_on(answer_to_pieces(self.port, &pieces));
            prop_assert_eq!(FAULTS.take(), 0, "a task of the server panicked");
            check(&request, &answer)
        });
        if let Err(failure) = tried {
            panic!("{failure}");
        }
    }

    /// Stops the server. It must have run without a single fault.
    pub(crate) fn end(self) {
        drop(self.stop);
        self.runtime
            .block_on(self.running)
            .expect("the server ends without a fault");
        assert_eq!(FAULTS.take(), 0);
    }
}

fn settings() -> Settings {
    let mut files = Vec::new();
    for ((_path, bytes), name) in FILES.into_iter().zip(FILE_NAMES) {
        files.push(File::new(name, CONTENT_TYPE, bytes));
    }
    Settings::new(files)
        .base_path(BASE_PATH)
        // Long enough that even a slow computer never reaches it.
        .max_connection_time(Duration::from_secs(3600))
}

/// The bytes, cut at each of `cuts`.
fn cut<'bytes>(bytes: &'bytes [u8], cuts: &[Index]) -> Vec<&'bytes [u8]> {
    let places = bytes.len().saturating_add(1);
    let mut places: Vec<usize> = cuts.iter().map(|cut| cut.index(places)).collect();
    places.sort_unstable();
    let mut pieces = Vec::new();
    let mut start = 0;
    for place in places {
        pieces.push(&bytes[start..place]);
        start = place;
    }
    pieces.push(&bytes[start..]);
    pieces
}
