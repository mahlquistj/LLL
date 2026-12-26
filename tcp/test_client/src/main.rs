use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener};

use tcp::Listener;

fn main() {
    let listener = Listener::new(SocketAddr::new(Ipv4Addr::LOCALHOST.into(), 0));
    listener.listen();
}
