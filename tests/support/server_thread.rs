// SPDX-License-Identifier: MIT OR Apache-2.0
//! A server on a thread of its own, so that we can count its tasks separately from the test's.

use std::thread::JoinHandle;
use std::time::Duration;
use std::time::Instant;

use pocillator::Settings;
use tokio::runtime::RuntimeMetrics;
use tokio::sync::oneshot;

/// How long a test waits for something before it gives up and fails, so that it never hangs.
pub(crate) const DEADLINE: Duration = Duration::from_secs(60);

/// How long a test waits before it checks again.
const LOOK_AGAIN_AFTER: Duration = Duration::from_millis(1);

/// A server running on a thread of its own.
pub(crate) struct ServerThread {
    pub(crate) port: u16,
    metrics: RuntimeMetrics,
    stop: oneshot::Sender<()>,
    thread: JoinHandle<()>,
}

impl ServerThread {
    /// Starts a server with `settings`.
    pub(crate) fn start(settings: Settings) -> Self {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("a runtime can be made");
        let server = {
            let _inside = runtime.enter();
            settings.bind().expect("a free port")
        };
        let port = server.port();
        let metrics = runtime.metrics();
        let (stop, stopped) = oneshot::channel();
        let thread = std::thread::spawn(move || runtime.block_on(server.run(stopped)));
        Self {
            port,
            metrics,
            stop,
            thread,
        }
    }

    /// How many connections the server has open. Each one is a task, and the server starts no other
    /// tasks.
    pub(crate) fn connections(&self) -> usize {
        self.metrics.num_alive_tasks()
    }

    /// A request for the file `name`.
    pub(crate) fn get(&self, name: &str) -> String {
        let port = self.port;
        format!("GET /{name} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n")
    }

    /// Stops the server.
    pub(crate) fn end(self) {
        drop(self.stop);
        self.thread.join().expect("the server ends without a panic");
    }
}

/// Waits until `has_happened` says yes. If it never does, the test fails with a message that names
/// `what`.
pub(crate) fn wait_until(what: &str, has_happened: impl Fn() -> bool) {
    let start = Instant::now();
    while !has_happened() {
        assert!(start.elapsed() < DEADLINE, "not in time: {what}");
        std::thread::sleep(LOOK_AGAIN_AFTER);
    }
}
