//! Kernel socket wrappers for the checkpoint-7 runtime: a full-featured TCP
//! socket (bind/listen/accept/connect), a UDP socket, and a Unix-domain
//! stream socket. Each exposes its [`SharedFd`] so the [`EventLoop`] can
//! poll it. (Ports of the relevant parts of `util/socket.{hh,cc}`.)

use std::io;
use std::os::unix::io::RawFd;

use super::fd::SharedFd;
use super::os;
use crate::util::socket::Address;

fn last_error() -> io::Error {
    io::Error::last_os_error()
}

/// A kernel TCP socket (port of `TCPSocket` + `Socket` + `FileDescriptor`).
#[derive(Clone)]
pub struct TcpSocket {
    fd: SharedFd,
}

/// A kernel UDP socket (port of `UDPSocket` + `DatagramSocket`).
#[derive(Clone)]
pub struct UdpSocket {
    fd: SharedFd,
}

/// A Unix-domain stream socket (port of `LocalStreamSocket`).
#[derive(Clone)]
pub struct UnixStreamSocket {
    fd: SharedFd,
}

/// Create a connected pair of Unix-domain stream sockets
/// (port of `socket_pair_helper<LocalStreamSocket>(AF_UNIX, SOCK_STREAM)`).
pub fn socket_pair() -> io::Result<(UnixStreamSocket, UnixStreamSocket)> {
    let mut fds: [RawFd; 2] = [0; 2];
    if unsafe {
        os::socketpair(
            os::AF_UNIX,
            os::SOCK_STREAM | os::SOCK_CLOEXEC,
            0,
            fds.as_mut_ptr(),
        )
    } < 0
    {
        return Err(last_error());
    }
    Ok((
        UnixStreamSocket {
            fd: SharedFd::from_raw_fd(fds[0]),
        },
        UnixStreamSocket {
            fd: SharedFd::from_raw_fd(fds[1]),
        },
    ))
}

impl TcpSocket {
    /// Construct an unbound, unconnected TCP socket.
    pub fn new() -> io::Result<TcpSocket> {
        let fd = unsafe { os::socket(os::AF_INET, os::SOCK_STREAM | os::SOCK_CLOEXEC, 0) };
        if fd < 0 {
            return Err(last_error());
        }
        Ok(TcpSocket {
            fd: SharedFd::from_raw_fd(fd),
        })
    }

    /// Bind the socket to a local address.
    pub fn bind(&self, address: &Address) -> io::Result<()> {
        let sa = os::sockaddr_in::from_addr(&address.to_socket_addr());
        if unsafe {
            os::bind(
                self.fd.fd_num(),
                &sa,
                std::mem::size_of::<os::sockaddr_in>() as os::socklen_t,
            )
        } < 0
        {
            return Err(last_error());
        }
        Ok(())
    }

    /// Allow the local address to be reused sooner (SO_REUSEADDR).
    pub fn set_reuseaddr(&self) -> io::Result<()> {
        let one: i32 = 1;
        if unsafe { os::setsockopt(self.fd.fd_num(), os::SOL_SOCKET, os::SO_REUSEADDR, &one, 4) }
            < 0
        {
            return Err(last_error());
        }
        Ok(())
    }

    /// Mark the socket as listening for incoming connections.
    pub fn listen(&self, backlog: i32) -> io::Result<()> {
        if unsafe { os::listen(self.fd.fd_num(), backlog) } < 0 {
            return Err(last_error());
        }
        Ok(())
    }

    /// Accept a new incoming connection.
    pub fn accept(&self) -> io::Result<TcpSocket> {
        let mut peer: os::sockaddr_storage = Default::default();
        let mut len: os::socklen_t = std::mem::size_of::<os::sockaddr_storage>() as os::socklen_t;
        let fd = unsafe { os::accept(self.fd.fd_num(), &mut peer, &mut len) };
        if fd < 0 {
            return Err(last_error());
        }
        Ok(TcpSocket {
            fd: SharedFd::from_raw_fd(fd),
        })
    }

    /// Connect the socket to a peer address.
    pub fn connect(&self, address: &Address) -> io::Result<()> {
        let sa = os::sockaddr_in::from_addr(&address.to_socket_addr());
        if unsafe {
            os::connect(
                self.fd.fd_num(),
                &sa,
                std::mem::size_of::<os::sockaddr_in>() as os::socklen_t,
            )
        } < 0
        {
            return Err(last_error());
        }
        Ok(())
    }

    /// The address of the peer (getpeername(2)).
    pub fn peer_address(&self) -> io::Result<Address> {
        self.get_address(true)
    }

    /// The local address of the socket (getsockname(2)).
    pub fn local_address(&self) -> io::Result<Address> {
        self.get_address(false)
    }

    fn get_address(&self, peer: bool) -> io::Result<Address> {
        let mut addr: os::sockaddr_storage = Default::default();
        let mut len: os::socklen_t = std::mem::size_of::<os::sockaddr_storage>() as os::socklen_t;
        let ret = unsafe {
            if peer {
                os::getpeername(self.fd.fd_num(), &mut addr, &mut len)
            } else {
                os::getsockname(self.fd.fd_num(), &mut addr, &mut len)
            }
        };
        if ret < 0 {
            return Err(last_error());
        }
        Ok(Address::from_socket_addr(os::sockaddr_storage_to_addr(
            &addr,
        )?))
    }

    /// Shut down part of the connection (`SHUT_RD`/`SHUT_WR`/`SHUT_RDWR`).
    pub fn shutdown(&self, how: i32) -> io::Result<()> {
        self.fd.shutdown(how)
    }

    /// Shut down writing (SHUT_WR): the peer will see EOF.
    pub fn shutdown_write(&self) -> io::Result<()> {
        self.shutdown(os::SHUT_WR)
    }

    pub fn read(&self, buffer: &mut Vec<u8>) -> io::Result<()> {
        self.fd.read(buffer)
    }
    pub fn write(&self, buffer: &[u8]) -> io::Result<usize> {
        self.fd.write(buffer)
    }
    pub fn write_all(&self, buffer: &[u8]) -> io::Result<()> {
        self.fd.write_all(buffer)
    }
    pub fn eof(&self) -> bool {
        self.fd.eof()
    }
    pub fn set_blocking(&self, blocking: bool) -> io::Result<()> {
        self.fd.set_blocking(blocking)
    }
    pub fn fd_num(&self) -> RawFd {
        self.fd.fd_num()
    }
    pub fn shared_fd(&self) -> SharedFd {
        self.fd.clone()
    }
}

impl UdpSocket {
    /// Construct an unbound, unconnected UDP socket.
    pub fn new() -> io::Result<UdpSocket> {
        let fd = unsafe { os::socket(os::AF_INET, os::SOCK_DGRAM | os::SOCK_CLOEXEC, 0) };
        if fd < 0 {
            return Err(last_error());
        }
        Ok(UdpSocket {
            fd: SharedFd::from_raw_fd(fd),
        })
    }

    /// Bind the socket to a local address.
    pub fn bind(&self, address: &Address) -> io::Result<()> {
        let sa = os::sockaddr_in::from_addr(&address.to_socket_addr());
        if unsafe {
            os::bind(
                self.fd.fd_num(),
                &sa,
                std::mem::size_of::<os::sockaddr_in>() as os::socklen_t,
            )
        } < 0
        {
            return Err(last_error());
        }
        Ok(())
    }

    /// Receive one datagram into `buffer`, returning the sender's address.
    /// (One `recvfrom(2)`; if `buffer` is empty, up to 64 KiB is read.)
    pub fn recv(&self, buffer: &mut Vec<u8>) -> io::Result<Address> {
        let want = if buffer.is_empty() {
            65536
        } else {
            buffer.len()
        };
        let mut tmp = vec![0u8; want];
        let mut src: os::sockaddr_storage = Default::default();
        let mut src_len: os::socklen_t =
            std::mem::size_of::<os::sockaddr_storage>() as os::socklen_t;
        let n = unsafe {
            os::recvfrom(
                self.fd.fd_num(),
                tmp.as_mut_ptr(),
                want,
                0,
                &mut src,
                &mut src_len,
            )
        };
        if n < 0 {
            let err = last_error();
            if self.is_nonblocking() && os::is_would_block(&err) {
                buffer.clear();
                return Ok(Address::from_ipv4_numeric(0));
            }
            return Err(err);
        }
        tmp.truncate(n as usize);
        *buffer = tmp;
        Ok(Address::from_socket_addr(os::sockaddr_storage_to_addr(
            &src,
        )?))
    }

    /// Send a datagram to `destination` (or to the connected peer if `None`).
    pub fn send(&self, payload: &[u8], destination: Option<&Address>) -> io::Result<()> {
        let n = match destination {
            Some(dest) => {
                let sa = os::sockaddr_in::from_addr(&dest.to_socket_addr());
                unsafe {
                    os::sendto(
                        self.fd.fd_num(),
                        payload.as_ptr(),
                        payload.len(),
                        0,
                        &sa,
                        std::mem::size_of::<os::sockaddr_in>() as os::socklen_t,
                    )
                }
            }
            None => unsafe { os::write(self.fd.fd_num(), payload.as_ptr(), payload.len()) },
        };
        if n < 0 {
            return Err(last_error());
        }
        Ok(())
    }

    fn is_nonblocking(&self) -> bool {
        let flags = unsafe { os::fcntl(self.fd.fd_num(), os::F_GETFL) };
        flags >= 0 && (flags & os::O_NONBLOCK) != 0
    }

    pub fn read(&self, buffer: &mut Vec<u8>) -> io::Result<()> {
        self.fd.read(buffer)
    }
    pub fn write(&self, buffer: &[u8]) -> io::Result<usize> {
        self.fd.write(buffer)
    }
    pub fn eof(&self) -> bool {
        self.fd.eof()
    }
    pub fn set_blocking(&self, blocking: bool) -> io::Result<()> {
        self.fd.set_blocking(blocking)
    }
    pub fn fd_num(&self) -> RawFd {
        self.fd.fd_num()
    }
    pub fn shared_fd(&self) -> SharedFd {
        self.fd.clone()
    }
}

impl UnixStreamSocket {
    /// Wrap an owned shared fd (e.g. one end of a socketpair).
    pub fn from_shared_fd(fd: SharedFd) -> UnixStreamSocket {
        UnixStreamSocket { fd }
    }

    pub fn read(&self, buffer: &mut Vec<u8>) -> io::Result<()> {
        self.fd.read(buffer)
    }
    pub fn write(&self, buffer: &[u8]) -> io::Result<usize> {
        self.fd.write(buffer)
    }
    pub fn write_all(&self, buffer: &[u8]) -> io::Result<()> {
        self.fd.write_all(buffer)
    }
    pub fn eof(&self) -> bool {
        self.fd.eof()
    }
    pub fn set_blocking(&self, blocking: bool) -> io::Result<()> {
        self.fd.set_blocking(blocking)
    }
    pub fn fd_num(&self) -> RawFd {
        self.fd.fd_num()
    }
    pub fn shared_fd(&self) -> SharedFd {
        self.fd.clone()
    }
    pub fn shutdown(&self, how: i32) -> io::Result<()> {
        self.fd.shutdown(how)
    }
    pub fn close(&self) -> io::Result<()> {
        self.fd.close()
    }
}
