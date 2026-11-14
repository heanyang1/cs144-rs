//! An `OutputPort` for a `NetworkInterface` that sends and receives
//! Ethernet frames encapsulated in UDP datagrams on a real network
//! (port of the `Ethernet_over_UDP` helper in `apps/tcp_eth_udp.cc` and
//! `apps/fun_router.cc`).
//!
//! Provided code -- you should not need to modify anything in this module.

use std::io;
use std::sync::{Arc, Mutex};

use crate::network_interface::{NetworkInterface, OutputPort};
use crate::util::ethernet::{EthernetFrame, EthernetHeader};
use crate::util::parser::serialize;
use crate::util::random::get_random_engine;
use crate::util::runtime::sockets::UdpSocket;
use crate::util::socket::Address;

/// An Ethernet-over-UDP output port: the physical socket plus (optionally)
/// the physical destination that frames should be sent to.
pub struct EthernetOverUdpPort {
    pub socket: UdpSocket,
    physical_dest: Mutex<Option<Address>>,
}

impl EthernetOverUdpPort {
    /// Create a port whose frames are sent to `physical_dest`.
    pub fn new(physical_dest: Address) -> io::Result<Arc<EthernetOverUdpPort>> {
        Ok(Arc::new(EthernetOverUdpPort {
            socket: UdpSocket::new()?,
            physical_dest: Mutex::new(Some(physical_dest)),
        }))
    }

    /// Create a port with no physical destination set yet
    /// (it will be learned from the first incoming datagram).
    pub fn unconnected() -> io::Result<Arc<EthernetOverUdpPort>> {
        Ok(Arc::new(EthernetOverUdpPort {
            socket: UdpSocket::new()?,
            physical_dest: Mutex::new(None),
        }))
    }

    /// Bind the physical socket to a local address.
    pub fn bind(&self, address: &Address) -> io::Result<()> {
        self.socket.bind(address)
    }

    /// Set (or overwrite) the physical destination for outgoing frames.
    pub fn connect(&self, physical_dest: Address) {
        eprintln!("DEBUG: Initiating physical tunnel to {physical_dest}.");
        *self.physical_dest.lock().unwrap() = Some(physical_dest);
    }

    /// Has a physical destination been set?
    pub fn is_connected(&self) -> bool {
        self.physical_dest.lock().unwrap().is_some()
    }

    /// Receive one datagram into `buffer`, returning the sender's address.
    pub fn recv(&self, buffer: &mut Vec<u8>) -> io::Result<Address> {
        self.socket.recv(buffer)
    }

    /// The underlying file descriptor (for polling).
    pub fn fd(&self) -> crate::util::runtime::fd::SharedFd {
        self.socket.shared_fd()
    }
}

impl EthernetOverUdpPort {
    fn transmit_inner(&self, x: &EthernetFrame) {
        let dest = self.physical_dest.lock().unwrap();
        match dest.as_ref() {
            Some(dest) => {
                let _ = self.socket.send(&serialize(x), Some(dest));
            }
            None => {
                panic!("attempt to transmit on unconnected Ethernet-over-UDP port");
            }
        }
    }
}

impl OutputPort for EthernetOverUdpPort {
    fn transmit(&self, _n: &NetworkInterface, x: &EthernetFrame) {
        self.transmit_inner(x)
    }
}

/// Convenience: create a `NetworkInterface` with a random private Ethernet
/// address and an Ethernet-over-UDP port bound to `physical_local_port`,
/// sending frames to `physical_dest`. (Matches how `fun_router` and
/// `tcp_eth_udp` construct their interfaces.)
#[allow(clippy::too_many_arguments)]
pub fn make_interface(
    name: &str,
    virtual_addr: &str,
    physical_local_port: u16,
    physical_dest: Address,
) -> io::Result<(NetworkInterface, Arc<EthernetOverUdpPort>)> {
    let port: Arc<EthernetOverUdpPort> = EthernetOverUdpPort::new(physical_dest)?;
    port.bind(&Address::from_ipv4_numeric(0).with_port(physical_local_port))?;

    // random local Ethernet address
    let mut rd = get_random_engine();
    let mut eth = [0u8; 6];
    for b in &mut eth {
        *b = rd.next() as u8;
    }
    eth[0] |= 0x02; // "10" in the last two bits marks a private Ethernet address
    eth[0] &= 0xfe;

    let interface = NetworkInterface::new(
        name,
        port.clone(),
        eth,
        Address::new(virtual_addr, "0")?,
    );
    Ok((interface, port))
}

/// Turn a string like "1.2.3.4:5050" into an Address.
pub fn parse_ip_port(ip_port: &str) -> io::Result<Address> {
    let Some(idx) = ip_port.find(':') else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("could not parse IP:port from \"{ip_port}\""),
        ));
    };
    Address::new(&ip_port[..idx], &ip_port[idx + 1..])
}

// keep referenced
#[allow(unused)]
fn _keep() -> u16 {
    EthernetHeader::TYPE_ARP
}
