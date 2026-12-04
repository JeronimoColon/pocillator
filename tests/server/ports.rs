// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which port a server takes.

use std::io;
use std::net::Ipv4Addr;

use pocillator::BindError;
use pocillator::Settings;
use tokio::net::TcpListener;
use tokio::net::TcpStream;

use crate::support::a_page;
use crate::support::serve;

/// A listener that holds a port of its own, so that port is taken.
pub(crate) async fn a_taken_port() -> (TcpListener, u16) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .expect("a free port is bound");
    let port = listener.local_addr().expect("it has an address").port();
    (listener, port)
}

/// Ports that Linux never hands out on its own (the range it picks from starts at 32768), so no
/// other test can grab one of them in the meantime.
const PORTS_NEVER_HANDED_OUT: [u16; 4] = [29_790, 29_791, 29_792, 29_793];

/// 127.0.0.2 also leads to this computer, but it isn't the address the server listens on.
#[tokio::test]
async fn server_refuses_a_client_when_it_comes_to_another_address_of_this_computer() {
    let serving = serve(Settings::new(a_page()).bind().expect("a free port"));

    let other = TcpStream::connect((Ipv4Addr::new(127, 0, 0, 2), serving.port)).await;

    let kind = other.err().map(|cause| cause.kind());
    assert_eq!(kind, Some(io::ErrorKind::ConnectionRefused));
}

#[tokio::test]
async fn server_takes_the_next_port_when_the_ones_before_are_taken() {
    let (_first, first_port) = a_taken_port().await;
    let (_second, second_port) = a_taken_port().await;

    let server = Settings::new(a_page())
        .ports([first_port, second_port, 0])
        .bind()
        .expect("the third port is free");

    let port = server.port();
    assert!(
        port != 0 && port != first_port && port != second_port,
        "{port}"
    );
}

#[tokio::test]
async fn server_takes_a_port_again_when_it_was_just_let_go() {
    let first = Settings::new(a_page())
        .ports(PORTS_NEVER_HANDED_OUT)
        .bind()
        .expect("one of the ports is free");
    let port = first.port();
    let first = serve(first);
    let _answer = first.answer_to(first.get("/").as_bytes()).await;
    first.end().await;

    let second = Settings::new(a_page()).ports([port]).bind();

    assert!(second.is_ok(), "{:?}", second.err());
}

#[tokio::test]
async fn server_takes_a_free_port_when_it_is_given_none() {
    let first = Settings::new(a_page()).ports([]).bind().expect("a port");
    let second = Settings::new(a_page()).bind().expect("a port");

    assert_ne!(first.port(), 0);
    assert_ne!(second.port(), 0);
    assert_ne!(first.port(), second.port());
}

#[tokio::test]
async fn server_says_so_when_all_its_ports_are_taken() {
    let (_first, first_port) = a_taken_port().await;
    let (_second, second_port) = a_taken_port().await;

    let error = Settings::new(a_page())
        .ports([first_port, second_port])
        .bind()
        .expect_err("no port is free");

    assert!(matches!(error, BindError::AllPortsTaken), "{error:?}");
    assert_eq!(error.to_string(), "all the given ports are in use");
}
