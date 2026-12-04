// SPDX-License-Identifier: MIT OR Apache-2.0
//! What happens when a server is told to stop.

use std::io;
use std::net::Ipv4Addr;

use pocillator::Settings;
use tokio::net::TcpSocket;
use tokio::net::TcpStream;

use crate::support::CONNECTION_TIME;
use crate::support::MOST_CONNECTIONS;
use crate::support::NOT_FOUND;
use crate::support::a_client_of;
use crate::support::a_page;
use crate::support::a_server;
use crate::support::is_let_go_with_nothing_said;
use crate::support::serve;

/// A socket that holds a port without listening on it, and the port's number. The server can still
/// listen there, and as long as we keep the socket, the system won't give the port to anyone else.
fn a_port_kept_for_the_server() -> (TcpSocket, u16) {
    let keeper = TcpSocket::new_v4().expect("a socket can be opened");
    keeper
        .set_reuseaddr(true)
        .expect("the port can be shared with the server");
    keeper
        .bind((Ipv4Addr::LOCALHOST, 0).into())
        .expect("a free port");
    let port = keeper.local_addr().expect("it has an address").port();
    (keeper, port)
}

#[tokio::test]
async fn server_refuses_later_clients_when_it_was_asked_to_stop() {
    let (_keeper, port) = a_port_kept_for_the_server();
    let settings = Settings::new(a_page()).ports([port]);
    let serving = serve(settings.bind().expect("the port is kept for it"));
    let answer = serving.answer_to(serving.get("/").as_bytes()).await;
    assert_eq!(answer, NOT_FOUND);

    serving.end().await;

    let later = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).await;
    let kind = later.err().map(|cause| cause.kind());
    assert_eq!(kind, Some(io::ErrorKind::ConnectionRefused));
}

/// The client never sends anything, so a server that waited for it would wait until the
/// connection's time ran out.
#[tokio::test]
async fn server_ends_at_once_and_closes_the_connection_when_stopped_with_a_silent_client() {
    let serving = a_server();
    let mut silent = a_client_of(serving.port).await;
    // Clients are accepted in the order they arrived, so once a later one gets its response, the
    // silent one is already being served.
    let answer = serving.answer_to(serving.get("/").as_bytes()).await;
    assert_eq!(answer, NOT_FOUND);

    // We wait less than the time limit, which would have let the client go anyway.
    let is_let_go = tokio::time::timeout(CONNECTION_TIME / 2, async {
        serving.end().await;
        is_let_go_with_nothing_said(&mut silent).await
    })
    .await
    .expect("the server ends, and lets its client go, without waiting on it");

    assert!(is_let_go);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn server_serves_and_stops_when_the_runtime_has_several_threads() {
    let serving = a_server();
    let mut silent = a_client_of(serving.port).await;

    for _ in 0..MOST_CONNECTIONS * 4 {
        let answer = serving.answer_to(serving.get("/").as_bytes()).await;
        assert_eq!(answer, NOT_FOUND);
    }
    serving.end().await;

    assert!(is_let_go_with_nothing_said(&mut silent).await);
}
