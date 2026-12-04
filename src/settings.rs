// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a server should serve and how, and setting it up. This code uses the tokio runtime to
//! listen on a port, plus `file.rs`, `header.rs`, `limits.rs`, `site.rs` and `server.rs`.

use std::collections::HashSet;
use std::fmt;
use std::io;
use std::net::Ipv4Addr;
use std::num::NonZeroUsize;
use std::time::Duration;

use tokio::net::TcpListener;
use tokio::net::TcpSocket;

use crate::error::BindError;
use crate::file::File;
use crate::header::Header;
use crate::header::header_lines;
use crate::header::is_legal_value;
use crate::limits::Limits;
use crate::server::AcceptFailed;
use crate::server::Server;
use crate::site::BasePath;
use crate::site::Site;

/// The port number that asks the system to pick any free port for us.
const ANY_FREE_PORT: u16 = 0;

/// What a server should serve, and how. Call [`Settings::bind`] to set up the server.
///
/// Every limit has a safe default, and you only change the ones you need to:
///
/// ```
/// use pocillator::File;
/// use pocillator::Settings;
/// use std::time::Duration;
///
/// let page = File::new("index.html", "text/html; charset=utf-8", "<h1>Hello</h1>");
/// let settings = Settings::new([page]).max_connection_time(Duration::from_secs(30));
/// # drop(settings);
/// ```
#[must_use = "settings do nothing until you call `bind`"]
pub struct Settings {
    files: Vec<File>,
    ports: Vec<u16>,
    base_path: Option<BasePath>,
    headers: Vec<Header>,
    limits: Limits,
    accept_failed: AcceptFailed,
}

impl Settings {
    /// Settings for serving `files` on any free port, with no base path, the default headers and
    /// limits, and nothing to call when accepting a connection fails.
    pub fn new(files: impl Into<Vec<File>>) -> Self {
        Self {
            files: files.into(),
            ports: Vec::new(),
            base_path: None,
            headers: Vec::new(),
            limits: Limits::default(),
            accept_failed: Box::new(|_cause| {}),
        }
    }

    /// The ports to try, in order. The first free one is used. If you give none, the system picks
    /// any free port.
    ///
    /// Port 80 doesn't work for browsers. A browser leaves that port out of its `Host` header (the
    /// line that says which site it's for), so it gets a plain "not found" (a 404).
    pub fn ports(mut self, ports: impl Into<Vec<u16>>) -> Self {
        self.ports = ports.into();
        self
    }

    /// The folder that every address starts with.
    ///
    /// It has one part or more, given without the slashes at its ends. For example, with the base
    /// path `help/pages`, the file `index.html` is at
    /// `http://127.0.0.1:<port>/help/pages/index.html`, and nowhere else.
    ///
    /// It can be a type of your own that hides the text, and wipes it from memory once it's
    /// dropped. We read the text where it is, and never copy or print it. A type that wipes itself
    /// should keep its text on the heap, as a `String` does. That's because handing a value over
    /// moves it, and a move leaves behind a copy of whatever is stored inside the value itself.
    ///
    /// Keep in mind that a request that asks for the path holds the same text, and it passes
    /// through ordinary memory.
    pub fn base_path(mut self, base_path: impl AsRef<str> + Send + Sync + 'static) -> Self {
        self.base_path = Some(Box::new(base_path));
        self
    }

    /// Adds a header to send with every response, even with a 404.
    ///
    /// Five headers are sent by default: `Cache-Control: no-store`,
    /// `X-Content-Type-Options: nosniff`, `Referrer-Policy: origin`,
    /// `Cross-Origin-Resource-Policy: same-origin` and `X-Frame-Options: SAMEORIGIN`. Giving a
    /// header with the same name as one of them, in any mix of upper and lower case, replaces it.
    ///
    /// The last two stop a page that this server didn't serve from loading a file as its script,
    /// picture or style sheet, and from showing it inside a frame. If your program's pages come
    /// from somewhere else, it needs to replace those two.
    ///
    /// [`Settings::bind`] refuses a header given twice, because there's no way to know which of the
    /// two you meant.
    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push(Header {
            name: name.into(),
            value: value.into(),
        });
        self
    }

    /// The longest start of a request (its first line and headers) that we read, in bytes. A
    /// longer one gets a 404. The default is 8,192.
    ///
    /// Every connection may hold that many bytes in memory.
    pub fn max_head_bytes(mut self, max_head_bytes: u64) -> Self {
        self.limits.head_bytes = max_head_bytes;
        self
    }

    /// How long a connection may last, from the moment it's accepted until it's closed, whatever
    /// the client does. The default is 5 seconds.
    ///
    /// This includes sending the response. If the client hasn't finished reading it by then, the
    /// response gets cut off.
    pub fn max_connection_time(mut self, max_connection_time: Duration) -> Self {
        self.limits.connection_time = max_connection_time;
        self
    }

    /// The most connections open at once. The default is 16.
    ///
    /// Past that, the next client waits in the system's line of waiting clients until one of the
    /// open connections ends.
    pub fn max_connections(mut self, max_connections: NonZeroUsize) -> Self {
        self.limits.connections = max_connections;
        self
    }

    /// How many clients the system keeps waiting in line (this line is often called the backlog).
    /// The default is 16.
    pub fn client_backlog(mut self, client_backlog: u32) -> Self {
        self.limits.waiting_clients = client_backlog;
        self
    }

    /// How long to pause after accepting a connection fails, before trying again. The default is
    /// 250 ms.
    ///
    /// The pause keeps a failure that lasts (too many open files, for example) from keeping a
    /// thread busy.
    pub fn accept_retry_pause(mut self, accept_retry_pause: Duration) -> Self {
        self.limits.accept_retry_pause = accept_retry_pause;
        self
    }

    /// A function to call with the system's reason when accepting a connection fails.
    ///
    /// It's called once for each run of failures in a row, and a run ends when a connection is
    /// accepted. The server keeps going on its own.
    ///
    /// It's called on the server's own task, which waits for it to return. If it panics,
    /// [`Server::run`] ends with that panic.
    pub fn on_accept_failure(
        mut self,
        accept_failed: impl FnMut(io::Error) + Send + 'static,
    ) -> Self {
        self.accept_failed = Box::new(accept_failed);
        self
    }

    /// Takes a port at 127.0.0.1, the address a computer uses to talk to itself.
    ///
    /// Clients can connect as soon as this returns, but they only get a response once the server
    /// runs.
    ///
    /// The port belongs to the tokio runtime you call this in. The server has to run in that same
    /// runtime, while the runtime still exists. If a server was set up in a runtime that has ended
    /// since, it responds to nobody: accepting fails, and your function is told so.
    ///
    /// # Errors
    ///
    /// Returns a [`BindError`] if one of the settings can't be used, all the given ports are in
    /// use, or the system refuses a port for another reason.
    ///
    /// # Panics
    ///
    /// Panics if it's called outside a tokio runtime, or in one that doesn't have I/O turned on.
    pub fn bind(self) -> Result<Server, BindError> {
        check_base_path(self.base_path.as_ref())?;
        check_files(&self.files)?;
        let header_lines = header_lines(&self.headers)?;
        let (listener, port) = listen_on_the_first_free(&self.ports, self.limits.waiting_clients)?;
        Ok(Server {
            listener,
            port,
            site: Site::new(port, self.base_path, self.files, &header_lines),
            limits: self.limits,
            accept_failed: self.accept_failed,
        })
    }
}

/// Shows only the ports and the limits.
impl fmt::Debug for Settings {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Settings")
            .field("ports", &self.ports)
            .field("limits", &self.limits)
            .finish_non_exhaustive()
    }
}

fn check_base_path(base_path: Option<&BasePath>) -> Result<(), BindError> {
    match base_path {
        Some(base_path) if has_an_empty_part((**base_path).as_ref()) => {
            Err(BindError::InvalidBasePath)
        }
        Some(_) | None => Ok(()),
    }
}

fn check_files(files: &[File]) -> Result<(), BindError> {
    let mut names = HashSet::new();
    for file in files {
        if has_an_empty_part(&file.name) {
            return Err(BindError::InvalidFileName(file.name.clone()));
        }
        // A header's value may be empty, but a file's type may not: the response would say nothing
        // about what it holds.
        if file.content_type.is_empty() || !is_legal_value(&file.content_type) {
            return Err(BindError::InvalidContentType(file.name.clone()));
        }
        if !names.insert(&file.name) {
            return Err(BindError::DuplicateFileName(file.name.clone()));
        }
    }
    Ok(())
}

/// Whether a part of `path` between slashes is empty. That's the case when `path` is empty, starts
/// or ends with a slash, or has two slashes in a row.
fn has_an_empty_part(path: &str) -> bool {
    path.split('/').any(str::is_empty)
}

/// A listener on the first free port, and that port.
fn listen_on_the_first_free(
    ports: &[u16],
    waiting_clients: u32,
) -> Result<(TcpListener, u16), BindError> {
    if ports.is_empty() {
        let refused = |cause| cannot_listen(ANY_FREE_PORT, cause);
        return listen_on(ANY_FREE_PORT, waiting_clients).map_err(refused);
    }
    for &port in ports {
        match listen_on(port, waiting_clients) {
            Ok(listening) => return Ok(listening),
            Err(cause) if cause.kind() == io::ErrorKind::AddrInUse => {}
            Err(cause) => return Err(cannot_listen(port, cause)),
        }
    }
    Err(BindError::AllPortsTaken)
}

fn cannot_listen(port: u16, cause: io::Error) -> BindError {
    BindError::CannotListen { port, cause }
}

fn listen_on(port: u16, waiting_clients: u32) -> io::Result<(TcpListener, u16)> {
    let socket = TcpSocket::new_v4()?;
    // A port that was just let go still has closed connections on it, which would stop us from
    // taking it again. A port that another program is listening on is still refused.
    socket.set_reuseaddr(true)?;
    socket.bind((Ipv4Addr::LOCALHOST, port).into())?;
    let listener = socket.listen(waiting_clients)?;
    let port = listener.local_addr()?.port();
    Ok((listener, port))
}
