pub use std::net::IpAddr;
use std::{mem::MaybeUninit, net::SocketAddr};

use socket2::{Domain, Protocol, Socket, Type};

#[cfg(feature = "async")]
pub struct AsyncListener {
    handle: std::thread::JoinHandle<()>,
}

pub struct Packet {
    sender: IpAddr,              // 2 bytes
    reciever: IpAddr,            // 2 bytes
    sequence_number: u32,        // 4 bytes
    acknowledgement_number: u32, // 4 bytes
    data_offset: (),             // 4 bit (0.5 byte)
    reserved: (),                // 4 bit (0.5 byte)
    flags: u8,                   // 1 byte
    window: u16,                 // 2 bytes
    checksum: u16,               // 2 bytes
    urgent_pointer: u16,         // 2 bytes
    options: Options,            // 0-40 bytes
    data: Data,                  // The actual payload (max size depends on network?)
}

type Data = Vec<u8>;

struct Options {
    // TODO
}

pub struct Listener {
    addr: SocketAddr,
}

impl Listener {
    pub fn new(addr: impl Into<SocketAddr>) -> Self {
        Self { addr: addr.into() }
    }

    pub fn listen(&self) {
        let mut buf = [MaybeUninit::<u8>::uninit(); 65535];

        let socket = Socket::new(Domain::IPV4, Type::RAW, Some(Protocol::TCP)).unwrap();

        socket.bind(&self.addr.into()).unwrap();

        loop {
            let (n, addr) = socket.recv_from(&mut buf).unwrap();

            let packet = unsafe { std::slice::from_raw_parts(buf.as_ptr().cast::<u8>(), n) };

            println!("Received {n} bytes from {addr:?}");
            println!("{:02x?}", packet);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
}
