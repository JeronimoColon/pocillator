// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the tests share: a running server, and clients to talk to it.

use std::io;
use std::net::Ipv4Addr;
use std::time::Duration;

use pocillator::File;
use pocillator::Server;
use pocillator::Settings;
use tokio::io::AsyncReadExt;
use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

/// How long a test waits before it gives up and fails, so that it never hangs.
pub(crate) const DEADLINE: Duration = Duration::from_secs(20);

// The limits a server has by default. We write the numbers out a second time here on purpose.
pub(crate) const LARGEST_HEAD_BYTES: usize = 8192;
pub(crate) const CONNECTION_TIME: Duration = Duration::from_secs(5);
pub(crate) const MOST_CONNECTIONS: usize = 16;
pub(crate) const MOST_WAITING_CLIENTS: usize = 16;

pub(crate) const HTML: &str = "text/html; charset=utf-8";
pub(crate) const SCRIPT: &str = "text/javascript; charset=utf-8";
pub(crate) const INDEX_HTML: &str = "<!doctype html>\n<title>Greetings</title>\n<p>\u{bd}</p>\n";
pub(crate) const START_JS: &str = "console.log('started');\n";

/// The whole response to every request that doesn't get a file.
pub(crate) const NOT_FOUND: &str = "HTTP/1.1 404 Not Found\r\n\
    Content-Type: text/plain; charset=utf-8\r\n\
    Content-Length: 0\r\n\
    Cache-Control: no-store\r\n\
    X-Content-Type-Options: nosniff\r\n\
    Referrer-Policy: origin\r\n\
    Cross-Origin-Resource-Policy: same-origin\r\n\
    X-Frame-Options: SAMEORIGIN\r\n\
    Connection: close\r\n\
    \r\n";

/// A running server.
pub(crate) struct Serving {
    pub(crate) port: u16,
    stop: oneshot::Sender<()>,
    task: JoinHandle<()>,
}

impl Serving {
    pub(crate) fn host(&self) -> String {
        format!("127.0.0.1:{}", self.port)
    }

    /// A request for `path`, written the way a browser would write it.
    pub(crate) fn get(&self, path: &str) -> String {
        format!("GET {path} HTTP/1.1\r\nHost: {}\r\n\r\n", self.host())
    }

    /// Everything the server sends back in response to `request`, as text.
    pub(crate) async fn answer_to(&self, request: &[u8]) -> String {
        let answer = self.bytes_answered_to(request).await;
        String::from_utf8(answer).expect("the answer is text")
    }

    /// Everything the server sends back in response to `request`.
    pub(crate) async fn bytes_answered_to(&self, request: &[u8]) -> Vec<u8> {
        within_the_deadline(answer_on(a_client_of(self.port).await, request)).await
    }

    /// Asks the server to stop, and waits until it has ended.
    pub(crate) async fn end(self) {
        self.stop.send(()).expect("the server is at work");
        within_the_deadline(self.task)
            .await
            .expect("the server ends without a fault");
    }
}

/// Starts `server`.
pub(crate) fn serve(server: Server) -> Serving {
    let (stop, stopped) = oneshot::channel();
    Serving {
        port: server.port(),
        stop,
        task: tokio::spawn(server.run(stopped)),
    }
}

/// A server running on a free port, with a page and its script.
pub(crate) fn a_server() -> Serving {
    serve(Settings::new(a_page()).bind().expect("a free port"))
}

/// A page, and its script in a folder.
pub(crate) fn a_page() -> [File; 2] {
    [
        File::new("index.html", HTML, INDEX_HTML),
        File::new("scripts/start.js", SCRIPT, START_JS),
    ]
}

pub(crate) async fn within_the_deadline<Work: Future>(work: Work) -> Work::Output {
    tokio::time::timeout(DEADLINE, work)
        .await
        .expect("it ends before the deadline")
}

pub(crate) async fn a_client_of(port: u16) -> TcpStream {
    TcpStream::connect((Ipv4Addr::LOCALHOST, port))
        .await
        .expect("the server's port takes the connection")
}

pub(crate) async fn answer_on(mut client: TcpStream, request: &[u8]) -> Vec<u8> {
    client
        .write_all(request)
        .await
        .expect("the request can be sent whole");
    let mut answer = Vec::new();
    client
        .read_to_end(&mut answer)
        .await
        .expect("the answer can be read to its end");
    answer
}

/// Whether the server let the client go without saying anything. The client reads nothing, and
/// finds either the end of the connection or a reset.
pub(crate) async fn is_let_go_with_nothing_said(client: &mut TcpStream) -> bool {
    let mut read = [0; 1];
    match within_the_deadline(client.read(&mut read)).await {
        Ok(count) => count == 0,
        Err(cause) => cause.kind() == io::ErrorKind::ConnectionReset,
    }
}

/// A request for the page whose start (its first line and headers) is `length` bytes long, padded
/// out with a header nobody reads.
pub(crate) fn a_request_of(serving: &Serving, length: usize) -> Vec<u8> {
    let start = format!(
        "GET /index.html HTTP/1.1\r\nHost: {}\r\nX-Padding: ",
        serving.host()
    );
    let end = "\r\n\r\n";
    let padding = length.saturating_sub(start.len()).saturating_sub(end.len());
    format!("{start}{}{end}", "a".repeat(padding)).into_bytes()
}

/// Gives every task in the runtime many turns, and gives the system just as many chances to pass on
/// its news about the connections. Nothing on 127.0.0.1 takes any time, so after that, whatever was
/// going to happen has happened.
pub(crate) async fn let_everything_settle() {
    for _ in 0..1000 {
        tokio::task::yield_now().await;
    }
}
