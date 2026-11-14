//! Converters between TCP segments and serialized IPv4 datagrams, with the
//! adapters used by the checkpoint-7 demo applications (ports of
//! `util/tcp_over_ip.{hh,cc}`, `util/fd_adapter.hh`,
//! `util/lossy_fd_adapter.hh`, and `util/tuntap_adapter.{hh,cc}`).
//!
//! Provided code -- you should not need to modify anything in this module.

use crate::util::ipv4::{IPv4Header, InternetDatagram};
use crate::util::parser::parse;
use crate::util::parser::serialize;
use crate::util::random::{get_random_engine, Random};
use crate::util::runtime::fd::SharedFd;
use crate::util::runtime::tcp_imp_socket::DatagramAdapter;
use crate::util::runtime::tun::TunFd;
use crate::util::tcp_config::FdAdapterConfig;
use crate::util::tcp_segment::{TCPMessage, TCPSegment};

/// The multiplexing/checksum core shared by all TCP-over-IP adapters (port
/// of `TCPOverIPv4Adapter` + `FdAdapterBase`).
#[derive(Default)]
pub struct TcpOverIpCore {
    pub cfg: FdAdapterConfig,
    pub listening: bool,
}

impl TcpOverIpCore {
    /// Attempt to parse a TCP message out of an IPv4 datagram.
    ///
    /// When `listening`, the first legitimate SYN is taken as the start of
    /// the connection: the peer's address/port are recorded and future reads
    /// are filtered to that connection.
    pub fn unwrap_tcp_in_ip(&mut self, ip_dgram: InternetDatagram) -> Option<TCPMessage> {
        // is the IPv4 datagram for us?
        // (it's valid to bind to address "0" (INADDR_ANY) and reply from the
        // actual address contacted)
        if !self.listening && ip_dgram.header.dst != self.cfg.source.ipv4_numeric() {
            return None;
        }

        // is the IPv4 datagram from our peer?
        if !self.listening && ip_dgram.header.src != self.cfg.destination.ipv4_numeric() {
            return None;
        }

        // does the IPv4 datagram claim that its payload is a TCP segment?
        if ip_dgram.header.proto != IPv4Header::PROTO_TCP {
            return None;
        }

        // is the payload a valid TCP segment?
        let mut tcp_seg = TCPSegment::default();
        if !tcp_seg.parse(&ip_dgram.payload, ip_dgram.header.pseudo_checksum()) {
            return None;
        }

        // is the TCP segment for us?
        if tcp_seg.udinfo.dst_port != self.cfg.source.port() {
            return None;
        }

        // should we target this source addr/port (and use its destination
        // address as our own source) in reply?
        if self.listening {
            if tcp_seg.message.sender.SYN && !tcp_seg.message.sender.RST {
                self.cfg.source = address_from_numeric_with_port(
                    ip_dgram.header.dst,
                    self.cfg.source.port(),
                );
                self.cfg.destination = address_from_numeric_with_port(
                    ip_dgram.header.src,
                    tcp_seg.udinfo.src_port,
                );
                self.listening = false;
            } else {
                return None;
            }
        }

        // is the TCP segment from our peer?
        if tcp_seg.udinfo.src_port != self.cfg.destination.port() {
            return None;
        }

        Some(tcp_seg.message)
    }

    /// Wrap a TCP message in an IPv4 datagram, setting the port numbers and
    /// computing the TCP checksum with the IP pseudo-header.
    pub fn wrap_tcp_in_ip(&self, msg: &TCPMessage) -> InternetDatagram {
        let payload_size = msg.sender.payload.len();
        let mut seg = TCPSegment {
            message: msg.clone(),
            udinfo: Default::default(),
        };

        // set the port numbers in the TCP segment
        seg.udinfo.src_port = self.cfg.source.port();
        seg.udinfo.dst_port = self.cfg.destination.port();

        // create an Internet datagram and set its addresses and length
        let mut ip_dgram = InternetDatagram::default();
        ip_dgram.header.src = self.cfg.source.ipv4_numeric();
        ip_dgram.header.dst = self.cfg.destination.ipv4_numeric();
        ip_dgram.header.len = (ip_dgram.header.hlen as u16) * 4 + 20 + payload_size as u16;

        // set the payload, calculating the TCP checksum from the IP header
        seg.compute_checksum(ip_dgram.header.pseudo_checksum());
        ip_dgram.header.compute_checksum();
        ip_dgram.payload = TCPSegment_serialize(&seg);

        ip_dgram
    }
}

// helper (kept private): Address::from_ipv4_numeric + port
fn address_from_numeric_with_port(ip: u32, port: u16) -> crate::util::socket::Address {
    crate::util::socket::Address::from_ipv4_numeric(ip).with_port(port)
}

fn TCPSegment_serialize(seg: &TCPSegment) -> Vec<u8> {
    seg.serialize()
}

/// An adapter that reads and writes IPv4 datagrams (containing TCP messages
/// related to the current connection) on a TUN device (port of
/// `TCPOverIPv4OverTunFdAdapter`).
pub struct TCPOverIPv4OverTunFdAdapter {
    pub core: TcpOverIpCore,
    tun: TunFd,
}

impl TCPOverIPv4OverTunFdAdapter {
    /// Construct from a TUN device.
    pub fn new(tun: TunFd) -> TCPOverIPv4OverTunFdAdapter {
        TCPOverIPv4OverTunFdAdapter {
            core: TcpOverIpCore::default(),
            tun,
        }
    }

    /// Attempts to read and parse an IPv4 datagram containing a TCP segment
    /// related to the current connection.
    pub fn read(&mut self) -> Option<TCPMessage> {
        // read one IP datagram from the device: header sizes pre-sized, and
        // the rest of the datagram lands in the third buffer
        let mut buf = Vec::new();
        self.tun.fd.read(&mut buf).ok()?;

        let mut ip_dgram = InternetDatagram::default();
        if parse(&mut ip_dgram, &buf) {
            self.core.unwrap_tcp_in_ip(ip_dgram)
        } else {
            None
        }
    }

    /// Creates an IPv4 datagram from a TCP message and writes it to the TUN
    /// device.
    pub fn write(&mut self, seg: &TCPMessage) {
        let ip_dgram = self.core.wrap_tcp_in_ip(seg);
        let bytes = serialize(&ip_dgram);
        let _ = self.tun.fd.write_all(&bytes);
    }

    /// Access the underlying TUN device's file descriptor.
    pub fn fd(&self) -> SharedFd {
        self.tun.fd.clone()
    }

    /// The current configuration.
    pub fn config(&self) -> &FdAdapterConfig {
        &self.core.cfg
    }

    /// The current configuration (mutable).
    pub fn config_mut(&mut self) -> &mut FdAdapterConfig {
        &mut self.core.cfg
    }

    /// Set the listening flag.
    pub fn set_listening(&mut self, l: bool) {
        self.core.listening = l;
    }
}

/// An adapter that adds random dropping behavior to another adapter (port
/// of `LossyFdAdapter`): uplink/downlink loss rates are taken from the
/// configuration.
pub struct LossyFdAdapter<A> {
    rand: Random,
    adapter: A,
}

impl<A: DatagramAdapter> LossyFdAdapter<A> {
    /// Wrap the underlying adapter.
    pub fn new(adapter: A) -> LossyFdAdapter<A> {
        LossyFdAdapter {
            rand: get_random_engine(),
            adapter,
        }
    }

    fn should_drop(&mut self, uplink: bool) -> bool {
        let loss = if uplink {
            self.adapter.config().loss_rate_up
        } else {
            self.adapter.config().loss_rate_dn
        };
        loss != 0 && ((self.rand.next() % (u16::MAX as u64 + 1)) as u16) < loss
    }

    /// Read, potentially dropping the message.
    pub fn read(&mut self) -> Option<TCPMessage> {
        let ret = self.adapter.read();
        if self.should_drop(false) {
            return None;
        }
        ret
    }

    /// Write, potentially dropping the message.
    pub fn write(&mut self, msg: &TCPMessage) {
        if self.should_drop(true) {
            return;
        }
        self.adapter.write(msg)
    }

    /// Passthrough: fd of the underlying adapter.
    pub fn fd(&mut self) -> SharedFd {
        self.adapter.fd()
    }

    /// Passthrough: set the listening flag.
    pub fn set_listening(&mut self, l: bool) {
        self.adapter.set_listening(l)
    }

    /// Passthrough: the current configuration.
    pub fn config(&self) -> &FdAdapterConfig {
        self.adapter.config()
    }

    /// Passthrough: the current configuration (mutable).
    pub fn config_mut(&mut self) -> &mut FdAdapterConfig {
        self.adapter.config_mut()
    }

    /// Passthrough: time elapsed.
    pub fn tick(&mut self, ms_since_last_tick: u64) {
        self.adapter.tick(ms_since_last_tick)
    }
}

impl DatagramAdapter for TCPOverIPv4OverTunFdAdapter {
    fn fd(&mut self) -> SharedFd {
        TCPOverIPv4OverTunFdAdapter::fd(self)
    }
    fn read(&mut self) -> Option<TCPMessage> {
        TCPOverIPv4OverTunFdAdapter::read(self)
    }
    fn write(&mut self, msg: &TCPMessage) {
        TCPOverIPv4OverTunFdAdapter::write(self, msg)
    }
    fn set_listening(&mut self, l: bool) {
        TCPOverIPv4OverTunFdAdapter::set_listening(self, l)
    }
    fn tick(&mut self, _ms: u64) {}
    fn config(&self) -> &FdAdapterConfig {
        &self.core.cfg
    }
    fn config_mut(&mut self) -> &mut FdAdapterConfig {
        &mut self.core.cfg
    }
}


impl<A: DatagramAdapter> DatagramAdapter for LossyFdAdapter<A> {
    fn fd(&mut self) -> SharedFd {
        LossyFdAdapter::fd(self)
    }
    fn read(&mut self) -> Option<TCPMessage> {
        LossyFdAdapter::read(self)
    }
    fn write(&mut self, msg: &TCPMessage) {
        LossyFdAdapter::write(self, msg)
    }
    fn set_listening(&mut self, l: bool) {
        LossyFdAdapter::set_listening(self, l)
    }
    fn tick(&mut self, ms: u64) {
        LossyFdAdapter::tick(self, ms)
    }
    fn config(&self) -> &FdAdapterConfig {
        LossyFdAdapter::config(self)
    }
    fn config_mut(&mut self) -> &mut FdAdapterConfig {
        LossyFdAdapter::config_mut(self)
    }
}
