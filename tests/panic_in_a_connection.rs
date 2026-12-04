// SPDX-License-Identifier: MIT OR Apache-2.0
//! A panic in one connection's task ends only that connection. From the outside, the only thing
//! that can cause one is the caller's own type for the base path. This test runs as a program of
//! its own, because it changes what the whole program does when something panics.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::Ordering;

use pocillator::File;
use pocillator::Settings;
use tokio::sync::oneshot;

use client::answer_to_pieces;

#[cfg(test)]
#[path = "support/client.rs"]
mod client;

/// A caller's type for a base path. When we tell it to, it panics the next time it's read.
struct Breakable {
    breaks_next: Arc<AtomicBool>,
}

impl AsRef<str> for Breakable {
    fn as_ref(&self) -> &str {
        assert!(
            !self.breaks_next.swap(false, Ordering::SeqCst),
            "the caller's type broke"
        );
        "pages"
    }
}

/// Counts every panic from now on.
fn counted_panics() -> Arc<AtomicU32> {
    let count = Arc::new(AtomicU32::new(0));
    let counting = Arc::clone(&count);
    std::panic::set_hook(Box::new(move |_panic| {
        counting.fetch_add(1, Ordering::SeqCst);
    }));
    count
}

#[tokio::test]
async fn server_goes_on_when_the_task_of_one_connection_panics() {
    let breaks_next = Arc::new(AtomicBool::new(false));
    let base_path = Breakable {
        breaks_next: Arc::clone(&breaks_next),
    };
    let page = File::new("index.html", "text/plain", "a page");
    let settings = Settings::new([page]).base_path(base_path);
    let server = settings.bind().expect("a free port");
    let port = server.port();
    let (stop, stopped) = oneshot::channel::<()>();
    let running = tokio::spawn(server.run(stopped));
    let request = format!("GET /pages/index.html HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n");

    let panics = counted_panics();
    breaks_next.store(true, Ordering::SeqCst);
    let first_answer = answer_to_pieces(port, &[request.as_bytes()]).await;
    let second_answer = answer_to_pieces(port, &[request.as_bytes()]).await;
    drop(stop);
    let ended = running.await;
    let _default = std::panic::take_hook();

    assert_eq!(first_answer, b"");
    assert!(second_answer.ends_with(b"\r\n\r\na page"));
    ended.expect("the server ends without a panic");
    assert_eq!(panics.load(Ordering::SeqCst), 1);
}
