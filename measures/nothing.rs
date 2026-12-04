// SPDX-License-Identifier: MIT OR Apache-2.0
//! A program with a tokio runtime that does nothing until its input ends. `serve.rs` is the same
//! program with a server added, so the difference in their sizes shows how much the library adds to
//! a program.

use std::error::Error;
use std::io::Read;
use std::io::stdin;

use tokio::sync::oneshot;

fn main() -> Result<(), Box<dyn Error>> {
    let (stop, stopped) = oneshot::channel();
    std::thread::spawn(move || {
        let _read = stdin().read_to_end(&mut Vec::new());
        let _told = stop.send(());
    });
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async {
        let _stopped = stopped.await;
        Ok(())
    })
}
