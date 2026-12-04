// SPDX-License-Identifier: MIT OR Apache-2.0
//! A small web server for files, at 127.0.0.1, the address a computer uses to talk to itself.
//!
//! You hand it some files, and it serves them at `http://127.0.0.1:<port>/` to programs on the
//! same computer. You can hand them over one by one, as [`File`]s, or as a folder, which
//! [`files_in`] reads. Either way, every file is in memory from the start, so no file is read while
//! the server is running.
//!
//! Setting it up and running it are two separate steps. [`Settings::bind`] takes a port, and you
//! can then ask which one it got. After that, [`Server::run`] serves until you tell it to stop:
//!
//! ```
//! use pocillator::File;
//! use pocillator::Settings;
//! use tokio::sync::oneshot;
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
//! # runtime.block_on(async {
//! let page = File::new("index.html", "text/html; charset=utf-8", "<h1>Hello</h1>");
//! let server = Settings::new([page]).bind()?;
//! println!("http://127.0.0.1:{}/index.html", server.port());
//!
//! let (stop, stopped) = oneshot::channel::<()>();
//! let running = tokio::spawn(server.run(stopped));
//! // ...and when it is no longer needed:
//! drop(stop);
//! running.await?;
//! # Ok(())
//! # })
//! # }
//! ```
//!
//! # What it responds to
//!
//! A request gets a file when it's a `GET` in HTTP/1.1, its `Host` header (the line that says which
//! site it's for) is exactly `127.0.0.1:<port>`, and its path is exactly that file's. Every other
//! request gets the same plain "not found" (a 404).
//!
//! A path is URL-decoded once and then compared exactly. So a file's name may have a space in it,
//! or a letter outside ASCII. The request has to encode those (`%20` for a space), and a request
//! that writes them as they are gets the 404. A path with a query (a `?`) matches nothing. Each
//! connection gets one response, and then it's closed.
//!
//! Write your addresses with `127.0.0.1`. A browser sent to `localhost` puts that name in its
//! `Host` header, so it gets the 404.
//!
//! # What it needs
//!
//! It runs inside a tokio runtime that has I/O and time turned on, with one thread or several. For
//! now it only works on Linux, on Intel, AMD and ARM processors, and it won't build anywhere else.

#[cfg(not(target_os = "linux"))]
compile_error!("Pocillator only supports Linux for now; see docs/future.md in its repository");
#[cfg(not(any(
    target_arch = "x86_64",
    target_arch = "x86",
    target_arch = "aarch64",
    target_arch = "arm"
)))]
compile_error!(
    "Pocillator only supports Intel, AMD and ARM processors; see docs/spec.md in its repository"
);

mod answer;
mod connection;
mod content_type;
mod error;
mod file;
mod folder;
mod header;
mod limits;
mod request;
mod server;
mod settings;
mod site;

pub use error::BindError;
pub use file::File;
pub use folder::FolderError;
pub use folder::files_in;
pub use server::Server;
pub use settings::Settings;
