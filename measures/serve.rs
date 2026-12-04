// SPDX-License-Identifier: MIT OR Apache-2.0
//! A program that serves one file until its input ends. You give it the size of the file, in
//! bytes, and it prints the port it's serving on.

use std::error::Error;
use std::io::Read;
use std::io::Write;
use std::io::stdin;
use std::io::stdout;

use pocillator::File;
use pocillator::Settings;
use tokio::sync::oneshot;

#[expect(
    clippy::disallowed_methods,
    reason = "a measuring program, not the library: it prints its port"
)]
fn main() -> Result<(), Box<dyn Error>> {
    let size: usize = match std::env::args().nth(1) {
        Some(size) => size.parse()?,
        None => return Err("give the size of the file, in bytes".into()),
    };
    let (stop, stopped) = oneshot::channel::<()>();
    std::thread::spawn(move || {
        let _read = stdin().read_to_end(&mut Vec::new());
        let _told = stop.send(());
    });
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async {
        let file = File::new("file", "application/octet-stream", vec![b'a'; size]);
        let server = Settings::new([file]).bind()?;
        writeln!(stdout(), "{}", server.port())?;
        server.run(stopped).await;
        Ok(())
    })
}
