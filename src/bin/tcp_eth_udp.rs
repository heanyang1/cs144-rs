//! CHECKPOINT 7 demo app: `tcp_eth_udp` (port of `apps/tcp_eth_udp.cc`).
//!
//! Runs the complete CS144 stack -- TCP, IP, and the Ethernet
//! `NetworkInterface` -- encapsulated in UDP datagrams on a real network:
//!
//! ```text
//! tcp_eth_udp client <physical src port> <physical dest addr:port> \
//!             <virtual default router> <virtual local addr> <virtual peer addr:port>
//! tcp_eth_udp server <physical src port> <virtual default router> <virtual local addr:port>
//! ```
//!
//! The peer should run `fun_router`, which routes between Ethernet-over-UDP
//! interfaces.

use std::cell::Cell;
use std::io;
use std::process::ExitCode;
use std::sync::{Arc, Mutex};

use imp::bidirectional_stream_copy::bidirectional_stream_copy;
use imp::ethernet_over_udp::{parse_ip_port, EthernetOverUdpPort};
use imp::network_interface::NetworkInterface;
use imp::util::ethernet::{EthernetAddress, EthernetFrame};
use imp::util::ipv4::InternetDatagram;
use imp::util::parser::parse;
use imp::util::random::get_random_engine;
use imp::util::runtime::fd::SharedFd;
use imp::util::runtime::tcp_imp_socket::{DatagramAdapter, TCPImpSocket};
use imp::util::runtime::tcp_over_ip::TcpOverIpCore;
use imp::util::runtime::timestamp_ms;
use imp::util::socket::Address;
use imp::util::tcp_config::{FdAdapterConfig, TCPConfig};
use imp::util::tcp_segment::TCPMessage;

/// "Adapter" that represents TCP, encapsulated in IP, encapsulated in
/// Ethernet, encapsulated in UDP (port of
/// `TCP_over_IP_over_Ethernet_over_UDP_Adapter`).
struct TcpOverIpOverEthernetOverUdpAdapter {
    core: TcpOverIpCore,
    interface: NetworkInterface,
    physical_port: Arc<EthernetOverUdpPort>,
    next_hop: Address,
    last_tick_ms: u64,
}

impl TcpOverIpOverEthernetOverUdpAdapter {
    fn new(
        physical_src: &Address,
        virtual_src: &Address,
        next_hop: &Address,
    ) -> io::Result<TcpOverIpOverEthernetOverUdpAdapter> {
        let physical_port = EthernetOverUdpPort::unconnected()?;
        physical_port.bind(physical_src)?;

        // random local Ethernet address
        let mut rd = get_random_engine();
        let mut eth: EthernetAddress = [0; 6];
        for b in &mut eth {
            *b = rd.next() as u8;
        }
        eth[0] |= 0x02; // "10" in the last two bits marks a private Ethernet address
        eth[0] &= 0xfe;

        let interface = NetworkInterface::new(
            "TCP over IP over Ethernet over UDP",
            physical_port.clone(),
            eth,
            virtual_src.clone(),
        );

        Ok(TcpOverIpOverEthernetOverUdpAdapter {
            core: TcpOverIpCore::default(),
            interface,
            physical_port,
            next_hop: next_hop.clone(),
            last_tick_ms: timestamp_ms(),
        })
    }

    /// Inform the NetworkInterface that time has passed (at 5x speed, to
    /// avoid waiting 30 real seconds for ARP entries to expire).
    fn tick_network_interface(&mut self) {
        let now = timestamp_ms();
        if now > self.last_tick_ms {
            self.interface.tick((now - self.last_tick_ms) * 5);
        }
        self.last_tick_ms = now;
    }

    fn connect_physical(&self, physical_dest: Address) {
        self.physical_port.connect(physical_dest);
    }

    fn port_is_connected(&self) -> bool {
        self.physical_port.is_connected()
    }
}

impl DatagramAdapter for TcpOverIpOverEthernetOverUdpAdapter {
    fn fd(&mut self) -> SharedFd {
        self.physical_port.fd()
    }

    /// Read a datagram from the physical socket, de-encapsulate Ethernet
    /// and then IP, to produce a TCP message.
    fn read(&mut self) -> Option<TCPMessage> {
        self.tick_network_interface();

        // receive the user datagram and where it came from
        let mut payload = Vec::new();
        let incoming = self.physical_port.recv(&mut payload).ok()?;

        // set the physical reply address if not already set
        if !self.port_is_connected() {
            self.connect_physical(incoming);
        }

        // parse the payload as an Ethernet frame, or return empty
        let mut frame = EthernetFrame::default();
        if !parse(&mut frame, &payload) {
            return None;
        }

        // give the Ethernet frame to the (student-written) NetworkInterface
        self.interface.recv_frame(frame);

        // take the resulting Internet datagram, if any (there may not be
        // one -- e.g. if the frame contained an ARP message)
        let dgram: InternetDatagram = {
            let inbound = self.interface.datagrams_received();
            if inbound.is_empty() {
                return None;
            }
            let dgram = inbound.front().unwrap().clone();
            inbound.pop_front();
            dgram
        };

        // de-encapsulate TCP-in-IP (the same function used by tcp_ipv4)
        self.core.unwrap_tcp_in_ip(dgram)
    }

    /// Encapsulate in IP, then deliver to the (student-written)
    /// NetworkInterface to send.
    fn write(&mut self, msg: &TCPMessage) {
        self.tick_network_interface();
        let dgram = self.core.wrap_tcp_in_ip(msg);
        self.interface.send_datagram(dgram, &self.next_hop);
    }

    fn set_listening(&mut self, l: bool) {
        self.core.listening = l;
    }

    fn tick(&mut self, ms: u64) {
        self.interface.tick(ms);
    }

    fn config(&self) -> &FdAdapterConfig {
        &self.core.cfg
    }

    fn config_mut(&mut self) -> &mut FdAdapterConfig {
        &mut self.core.cfg
    }
}

/// A TCP socket using the adapter above (port of
/// `TCP_over_IP_over_Ethernet_over_UDP_Socket`).
#[derive(Clone)]
struct TcpOverEthernetOverUdpSocket {
    inner: Arc<Mutex<TCPImpSocket<TcpOverIpOverEthernetOverUdpAdapter>>>,
    virtual_src: Address,
}

impl TcpOverEthernetOverUdpSocket {
    fn new(
        physical_src: &Address,
        virtual_src: &Address,
        next_hop: &Address,
    ) -> io::Result<TcpOverEthernetOverUdpSocket> {
        Ok(TcpOverEthernetOverUdpSocket {
            inner: Arc::new(Mutex::new(TCPImpSocket::new(
                TcpOverIpOverEthernetOverUdpAdapter::new(physical_src, virtual_src, next_hop)?,
            )?)),
            virtual_src: virtual_src.clone(),
        })
    }

    /// Connect: set the physical destination address (something the machine
    /// can actually reach) and the virtual destination address, then push
    /// the TCPSender (causing it to send the SYN).
    fn connect(&mut self, physical_dest: &Address, virtual_dest: &Address) -> io::Result<()> {
        self.inner
            .lock()
            .unwrap()
            .adapter_mut()
            .expect("adapter")
            .connect_physical(physical_dest.clone());

        let mut multiplexer_config = FdAdapterConfig::default();

        // random source port for the virtual connection
        let src_port = get_random_engine().next() as u16;
        self.virtual_src = self.virtual_src.with_port(src_port);

        eprintln!("DEBUG: Connecting from {}...", self.virtual_src);
        multiplexer_config.source = self.virtual_src.clone();
        multiplexer_config.destination = virtual_dest.clone();

        self.inner
            .lock()
            .unwrap()
            .connect(TCPConfig::default(), multiplexer_config)
    }

    /// Bind: set the local virtual address/port.
    fn bind(&mut self, virtual_src: &Address) -> io::Result<()> {
        if self.virtual_src.ip() != virtual_src.ip() && virtual_src.ip() != "0.0.0.0" {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("Cannot bind to {virtual_src}"),
            ));
        }
        self.virtual_src = self.virtual_src.with_port(virtual_src.port());
        Ok(())
    }

    /// Wait for and accept an incoming TCP connection.
    fn listen_and_accept(&mut self) -> io::Result<()> {
        let mut multiplexer_config = FdAdapterConfig::default();
        multiplexer_config.source = self.virtual_src.clone();
        self.inner
            .lock()
            .unwrap()
            .listen_and_accept(TCPConfig::default(), multiplexer_config)
    }

    /// The address of the peer.
    fn peer_address(&self) -> Address {
        self.inner.lock().unwrap().peer_address()
    }

    fn wait_until_closed(&mut self) {
        self.inner.lock().unwrap().wait_until_closed()
    }
}

impl imp::bidirectional_stream_copy::StreamSocket for TcpOverEthernetOverUdpSocket {
    fn fd(&self) -> imp::util::runtime::fd::SharedFd {
        self.inner.lock().unwrap().shared_fd()
    }
    fn read(&self, buffer: &mut Vec<u8>) -> io::Result<()> {
        self.inner.lock().unwrap().read(buffer)
    }
    fn write(&self, buffer: &[u8]) -> io::Result<usize> {
        self.inner.lock().unwrap().write(buffer)
    }
    fn eof(&self) -> bool {
        self.inner.lock().unwrap().eof()
    }
    fn shutdown_write(&self) -> io::Result<()> {
        self.inner.lock().unwrap().shutdown_write()
    }
    fn set_blocking(&self, blocking: bool) -> io::Result<()> {
        self.inner.lock().unwrap().set_blocking(blocking)
    }
}

fn be_client(
    physical_src_port: &str,
    physical_dest: &str,
    virtual_default_router: &str,
    virtual_src: &str,
    virtual_dest: &str,
) -> io::Result<()> {
    let mut sock = TcpOverEthernetOverUdpSocket::new(
        &Address::from_ip_port("0", physical_src_port.parse().unwrap())?,
        &Address::new(virtual_src, "0")?,
        &Address::new(virtual_default_router, "0")?,
    )?;

    let physical_dest_addr = parse_ip_port(physical_dest)?;
    let virtual_dest_addr = parse_ip_port(virtual_dest)?;

    sock.connect(&physical_dest_addr, &virtual_dest_addr)?;

    let peer = sock.peer_address().to_string();
    bidirectional_stream_copy(sock.clone(), &peer);
    sock.wait_until_closed();
    Ok(())
}

fn be_server(
    physical_src_port: &str,
    virtual_default_router: &str,
    virtual_src: &str,
) -> io::Result<()> {
    let virtual_src_addr = parse_ip_port(virtual_src)?;

    let mut sock = TcpOverEthernetOverUdpSocket::new(
        &Address::from_ip_port("0", physical_src_port.parse().unwrap())?,
        &virtual_src_addr,
        &Address::new(virtual_default_router, "0")?,
    )?;

    sock.bind(&virtual_src_addr)?;
    sock.listen_and_accept()?;

    let peer = sock.peer_address().to_string();
    let sock = Arc::new(Mutex::new(sock));
    bidirectional_stream_copy(sock.clone(), &peer);
    sock.lock().unwrap().wait_until_closed();
    Ok(())
}

fn print_usage(program: &str) {
    eprintln!(
        "Usage: {program} ARGS\n\n\
         ARGS = client <physical src port> <physical dest addr:port> <virtual default router> \
         <virtual local addr> <virtual peer addr:port>\n\
      or ARGS = server <physical src port> <virtual default router> <virtual local addr:port>"
    );
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let program = args
        .first()
        .cloned()
        .unwrap_or_else(|| "tcp_eth_udp".to_string());

    let result = if args.len() == 7 && args[1] == "client" {
        be_client(&args[2], &args[3], &args[4], &args[5], &args[6])
    } else if args.len() == 5 && args[1] == "server" {
        be_server(&args[2], &args[3], &args[4])
    } else {
        print_usage(&program);
        return ExitCode::from(1);
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(1)
        }
    }
}

// keep the unused-but-idiomatic imports referenced
#[allow(unused)]
fn _keep(cell: &Cell<bool>) -> bool {
    cell.get()
}
