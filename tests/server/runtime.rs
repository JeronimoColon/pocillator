// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a server needs from the tokio runtime it runs in.

use pocillator::Settings;
use tokio::runtime::Runtime;
use tokio::sync::mpsc;
use tokio::sync::oneshot;

use crate::support::a_page;
use crate::support::within_the_deadline;

/// A runtime with one thread, and with I/O and time turned on.
fn a_runtime() -> Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime can be made")
}

/// The port belongs to the runtime the server was set up in. Once that runtime has ended, nothing
/// can wait on the port anymore, so accepting a connection fails, whichever runtime the server runs
/// in.
#[test]
fn server_tells_of_a_failed_accept_when_the_runtime_it_was_set_up_in_has_ended() {
    let (failures, mut told) = mpsc::unbounded_channel();
    let first = a_runtime();
    let server = first.block_on(async {
        Settings::new(a_page())
            .on_accept_failure(move |_cause| failures.send(()).expect("a reader"))
            .bind()
            .expect("a free port")
    });
    drop(first);

    let was_told = a_runtime().block_on(async {
        let (_stop, stopped) = oneshot::channel::<()>();
        let _running = tokio::spawn(server.run(stopped));
        within_the_deadline(told.recv()).await
    });

    assert_eq!(was_told, Some(()));
}

/// Every client's time limit needs the timer, so without it nobody could be served.
#[test]
fn server_panics_at_once_when_it_runs_in_a_runtime_without_a_timer() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .build()
        .expect("a runtime can be made");

    let ended = runtime.block_on(async {
        let server = Settings::new(a_page()).bind().expect("a free port");
        // We tell it to stop before it starts, so a server that doesn't panic just ends.
        tokio::spawn(server.run(std::future::ready(()))).await
    });

    assert!(ended.expect_err("the server panics").is_panic());
}
