//! A small port of the parts of the `util/` socket layer (`address.hh`,
//! `file_descriptor.hh`, `socket.hh`) that the `webget` application needs.
//!
//! The full C++ `FileDescriptor`/`Socket` class hierarchy is a lot of
//! machinery; here it is distilled to an [`Address`] (which resolves
//! hostnames) and a [`TCPSocket`] (which wraps a TCP connection) with the
//! same names and semantics as the original.

use std::io::{self, ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};

/// Wrapper around IPv4 addresses and DNS operations (port of
/// `util/address.hh`).
#[derive(Clone, Debug)]
pub struct Address {
    ip: String,
    port: u16,
    sock_addr: SocketAddr,
}

impl Address {
    /// Construct by resolving a hostname and service name, e.g.
    /// `Address::new("stanford.edu", "http")`. A numeric service name
    /// (`"80"`) also works.
    pub fn new(hostname: &str, service: &str) -> io::Result<Address> {
        let port = match service.parse::<u16>() {
            Ok(port) => port,
            Err(_) => match service {
                "http" => 80,
                "https" => 443,
                other => {
                    return Err(io::Error::new(
                        ErrorKind::InvalidInput,
                        format!("unknown service name \"{other}\""),
                    ))
                }
            },
        };
        Address::resolve(hostname, port)
    }

    /// Construct from a dotted-quad IP string (or hostname) and a numeric
    /// port, e.g. `Address::from_ip_port("18.243.0.1", 80)`.
    pub fn from_ip_port(ip: &str, port: u16) -> io::Result<Address> {
        Address::resolve(ip, port)
    }

    fn resolve(hostname: &str, port: u16) -> io::Result<Address> {
        let addrs: Vec<SocketAddr> = (hostname, port).to_socket_addrs()?.collect();
        // The original resolves with AF_INET hints, so prefer IPv4.
        let sock_addr = addrs
            .iter()
            .find(|a| a.is_ipv4())
            .or_else(|| addrs.first())
            .copied()
            .ok_or_else(|| {
                io::Error::new(
                    ErrorKind::NotFound,
                    format!("could not resolve \"{hostname}\""),
                )
            })?;
        Ok(Address {
            ip: sock_addr.ip().to_string(),
            port: sock_addr.port(),
            sock_addr,
        })
    }

    /// Dotted-quad IP address string and numeric port (host byte order).
    pub fn ip_port(&self) -> (&str, u16) {
        (&self.ip, self.port)
    }

    /// Dotted-quad IP address string.
    pub fn ip(&self) -> &str {
        &self.ip
    }

    /// Numeric port (host byte order).
    pub fn port(&self) -> u16 {
        self.port
    }

    /// The resolved socket address.
    pub fn to_socket_addr(&self) -> SocketAddr {
        self.sock_addr
    }

    /// Construct from a resolved socket address.
    pub fn from_socket_addr(sock_addr: SocketAddr) -> Address {
        Address {
            ip: sock_addr.ip().to_string(),
            port: sock_addr.port(),
            sock_addr,
        }
    }

    /// The same address, with a different port.
    pub fn with_port(&self, port: u16) -> Address {
        Address {
            ip: self.ip.clone(),
            port,
            sock_addr: SocketAddr::new(self.sock_addr.ip(), port),
        }
    }

    /// Numeric IP address as an integer (i.e., in host byte order: the first
    /// octet of the dotted-quad is the most significant byte).
    pub fn ipv4_numeric(&self) -> u32 {
        match self.sock_addr.ip() {
            std::net::IpAddr::V4(v4) => u32::from(v4),
            std::net::IpAddr::V6(_) => 0,
        }
    }

    /// Create an Address from a 32-bit raw numeric IP address
    /// (in host byte order: `u32::from(Ipv4Addr)`).
    pub fn from_ipv4_numeric(ip_address: u32) -> Address {
        Address {
            ip: std::net::Ipv4Addr::from(ip_address).to_string(),
            port: 0,
            sock_addr: SocketAddr::new(
                std::net::IpAddr::V4(std::net::Ipv4Addr::from(ip_address)),
                0,
            ),
        }
    }
}

impl std::fmt::Display for Address {
    /// Human-readable string, e.g. "8.8.8.8:53".
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}", self.ip, self.port)
    }
}

/// A wrapper around a TCP socket: the relevant parts of `TCPSocket` +
/// `FileDescriptor` from `util/`.
///
/// - [`TCPSocket::connect`] is like [connect(2)]
/// - [`TCPSocket::write`] is like [write(2)] (may write fewer bytes than
///   requested); [`TCPSocket::write_all`] writes a buffer completely
/// - [`TCPSocket::read`] reads (blocking) into a buffer until it is nonempty
///   or the connection reaches EOF
/// - [`TCPSocket::eof`] reports whether EOF has been reached
/// - [`TCPSocket::shutdown_write`] is like [shutdown(2)] with `SHUT_WR`
/// - [`TCPSocket::wait_until_closed`] shuts down writing and then reads
///   until EOF
///
/// The connection is closed automatically when the socket is dropped
/// (or via [`TCPSocket::close`]).
///
/// [connect(2)]: https://man7.org/linux/man-pages/man2/connect.2.html
/// [write(2)]: https://man7.org/linux/man-pages/man2/write.2.html
/// [shutdown(2)]: https://man7.org/linux/man-pages/man2/shutdown.2.html
pub struct TCPSocket {
    stream: Option<TcpStream>,
    eof: bool,
    read_count: u64,
    write_count: u64,
}

impl TCPSocket {
    /// Default: construct an unbound, unconnected TCP socket.
    pub fn new() -> TCPSocket {
        TCPSocket {
            stream: None,
            eof: false,
            read_count: 0,
            write_count: 0,
        }
    }

    /// Connect the socket to the specified peer address.
    pub fn connect(&mut self, address: &Address) -> io::Result<()> {
        self.stream = Some(TcpStream::connect(address.sock_addr)?);
        Ok(())
    }

    fn stream(&mut self) -> io::Result<&mut TcpStream> {
        self.stream
            .as_mut()
            .ok_or_else(|| io::Error::new(ErrorKind::NotConnected, "socket is not connected"))
    }

    /// Write *from* a buffer; returns the number of bytes actually written.
    pub fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        let n = self.stream()?.write(buffer)?;
        self.write_count += 1;
        Ok(n)
    }

    /// Write a buffer completely.
    pub fn write_all(&mut self, buffer: &[u8]) -> io::Result<()> {
        self.stream()?.write_all(buffer)?;
        self.write_count += 1;
        Ok(())
    }

    /// Read into `buffer` (appending to it) until it is nonempty or EOF is
    /// reached. After EOF, `eof()` returns true and reads do nothing.
    pub fn read(&mut self, buffer: &mut Vec<u8>) -> io::Result<()> {
        if self.eof {
            return Ok(());
        }
        let mut chunk = [0u8; 65536];
        let n = self.stream()?.read(&mut chunk)?;
        self.read_count += 1;
        if n == 0 {
            self.eof = true;
        } else {
            buffer.extend_from_slice(&chunk[..n]);
        }
        Ok(())
    }

    /// Has this socket reached EOF?
    pub fn eof(&self) -> bool {
        self.eof
    }

    /// Shut down writing on this socket (SHUT_WR): the peer will see EOF.
    pub fn shutdown_write(&mut self) -> io::Result<()> {
        self.stream()?.shutdown(std::net::Shutdown::Write)
    }

    /// Shut down writing, then read (and discard) until EOF, waiting for the
    /// peer to close the connection.
    pub fn wait_until_closed(&mut self) -> io::Result<()> {
        if self.stream.is_some() {
            let _ = self.shutdown_write();
        }
        let mut sink = Vec::new();
        while !self.eof {
            self.read(&mut sink)?;
            sink.clear();
        }
        Ok(())
    }

    /// Close the underlying connection. (This also happens when the socket
    /// is dropped.)
    pub fn close(&mut self) {
        self.stream = None;
    }

    /// Number of `read()` calls performed so far.
    pub fn read_count(&self) -> u64 {
        self.read_count
    }

    /// Number of `write()`/`write_all()` calls performed so far.
    pub fn write_count(&self) -> u64 {
        self.write_count
    }
}

impl Default for TCPSocket {
    fn default() -> Self {
        Self::new()
    }
}
