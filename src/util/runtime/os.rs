//! Thin, dependency-free bindings to the handful of libc functions the
//! checkpoint-7 runtime needs (`poll`, `ioctl` for TUN, `socketpair`,
//! `fcntl`, ...). Rust's standard library already links libc on Linux, so
//! `extern "C"` declarations need no external crates.
//!
//! Provided code -- you should not need to modify anything in this module.

#![allow(non_camel_case_types, dead_code)]

use std::io;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};
use std::os::unix::io::RawFd;

// ---------------------------------------------------------------------------
// constants (Linux)
// ---------------------------------------------------------------------------

pub const AF_UNIX: i32 = 1;
pub const AF_INET: i32 = 2;
pub const SOCK_STREAM: i32 = 1;
pub const SOCK_DGRAM: i32 = 2;
pub const SOCK_RAW: i32 = 3;
pub const SOCK_NONBLOCK: i32 = 0o4000;
pub const SOCK_CLOEXEC: i32 = 0o2000000;

pub const SOL_SOCKET: i32 = 1;
pub const SO_REUSEADDR: i32 = 2;
pub const SO_ERROR: i32 = 4;

pub const SHUT_RD: i32 = 0;
pub const SHUT_WR: i32 = 1;
pub const SHUT_RDWR: i32 = 2;

pub const F_GETFL: i32 = 3;
pub const F_SETFL: i32 = 4;
pub const O_NONBLOCK: i32 = 0o4000;

pub const O_RDWR: i32 = 2;
pub const O_CLOEXEC: i32 = 0o2000000;

pub const IPPROTO_RAW: i32 = 255;

// poll(2) event flags
pub const POLLIN: i16 = 0x001;
pub const POLLOUT: i16 = 0x004;
pub const POLLERR: i16 = 0x008;
pub const POLLHUP: i16 = 0x010;
pub const POLLNVAL: i16 = 0x020;

// TUN/TAP ioctls (linux/if_tun.h)
pub const TUNSETIFF: u64 = 0x400454ca;
pub const IFF_TUN: u16 = 0x0001;
pub const IFF_TAP: u16 = 0x0002;
pub const IFF_NO_PI: u16 = 0x1000;
pub const IFNAMSIZ: usize = 16;

// ---------------------------------------------------------------------------
// C data structures
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct pollfd {
    pub fd: RawFd,
    pub events: i16,
    pub revents: i16,
}

/// `struct sockaddr_in` (IPv4 socket address).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct sockaddr_in {
    pub sin_family: u16,
    pub sin_port: u16, // network byte order
    pub sin_addr: u32, // network byte order
    pub sin_zero: [u8; 8],
}

impl Default for sockaddr_in {
    fn default() -> sockaddr_in {
        sockaddr_in {
            sin_family: AF_INET as u16,
            sin_port: 0,
            sin_addr: 0,
            sin_zero: [0; 8],
        }
    }
}

impl sockaddr_in {
    /// Build from a Rust `SocketAddr` (IPv4; other families are rejected).
    pub fn from_addr(addr: &SocketAddr) -> sockaddr_in {
        match addr {
            SocketAddr::V4(v4) => sockaddr_in {
                sin_family: AF_INET as u16,
                sin_port: v4.port().to_be(),
                sin_addr: u32::from(*v4.ip()).to_be(),
                sin_zero: [0; 8],
            },
            SocketAddr::V6(_) => {
                let mut sa = sockaddr_in {
                    sin_family: AF_INET as u16,
                    sin_port: 0,
                    sin_addr: 0,
                    sin_zero: [0; 8],
                };
                sa.sin_family = AF_INET as u16;
                sa
            }
        }
    }

    /// Convert back to a Rust `SocketAddr` (host byte order).
    pub fn to_addr(&self) -> SocketAddr {
        SocketAddr::V4(SocketAddrV4::new(
            Ipv4Addr::from(u32::from_be(self.sin_addr)),
            u16::from_be(self.sin_port),
        ))
    }
}

/// Generic socket address storage, big enough for any family we use.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct sockaddr_storage {
    pub ss_family: u16,
    pub data: [u8; 118],
}

impl Default for sockaddr_storage {
    fn default() -> sockaddr_storage {
        sockaddr_storage {
            ss_family: 0,
            data: [0; 118],
        }
    }
}

pub type socklen_t = u32;

// ---------------------------------------------------------------------------
// extern declarations (provided by the libc that std already links)
// ---------------------------------------------------------------------------

unsafe extern "C" {
    pub fn read(fd: RawFd, buf: *mut u8, count: usize) -> isize;
    pub fn write(fd: RawFd, buf: *const u8, count: usize) -> isize;
    pub fn close(fd: RawFd) -> i32;
    pub fn shutdown(fd: RawFd, how: i32) -> i32;
    pub fn fcntl(fd: RawFd, cmd: i32, ...) -> i32;
    pub fn ioctl(fd: RawFd, request: u64, ...) -> i32;
    pub fn poll(fds: *mut pollfd, nfds: u64, timeout: i32) -> i32;
    pub fn socketpair(domain: i32, type_: i32, protocol: i32, sv: *mut RawFd) -> i32;
    pub fn socket(domain: i32, type_: i32, protocol: i32) -> RawFd;
    pub fn bind(fd: RawFd, addr: *const sockaddr_in, len: socklen_t) -> i32;
    pub fn listen(fd: RawFd, backlog: i32) -> i32;
    pub fn accept(fd: RawFd, addr: *mut sockaddr_storage, len: *mut socklen_t) -> RawFd;
    pub fn connect(fd: RawFd, addr: *const sockaddr_in, len: socklen_t) -> i32;
    pub fn getsockname(fd: RawFd, addr: *mut sockaddr_storage, len: *mut socklen_t) -> i32;
    pub fn getpeername(fd: RawFd, addr: *mut sockaddr_storage, len: *mut socklen_t) -> i32;
    pub fn getsockopt(
        fd: RawFd,
        level: i32,
        optname: i32,
        optval: *mut i32,
        optlen: *mut socklen_t,
    ) -> i32;
    pub fn setsockopt(
        fd: RawFd,
        level: i32,
        optname: i32,
        optval: *const i32,
        optlen: socklen_t,
    ) -> i32;
    pub fn recvfrom(
        fd: RawFd,
        buf: *mut u8,
        len: usize,
        flags: i32,
        src_addr: *mut sockaddr_storage,
        addrlen: *mut socklen_t,
    ) -> isize;
    pub fn sendto(
        fd: RawFd,
        buf: *const u8,
        len: usize,
        flags: i32,
        dest_addr: *const sockaddr_in,
        addrlen: socklen_t,
    ) -> isize;
    pub fn __errno_location() -> *mut i32;
}

/// The current `errno`.
pub fn errno() -> i32 {
    unsafe { *__errno_location() }
}

pub fn is_would_block(err: &io::Error) -> bool {
    matches!(
        err.raw_os_error(),
        Some(e) if e == 11 /* EAGAIN */ || e == 4 /* EINTR-ish handled elsewhere */ || e == 115 /* EINPROGRESS */
    )
}

/// Convert a populated `sockaddr_storage` (AF_INET) into a Rust `SocketAddr`.
pub fn sockaddr_storage_to_addr(storage: &sockaddr_storage) -> io::Result<SocketAddr> {
    if storage.ss_family != AF_INET as u16 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "unsupported address family",
        ));
    }
    // for AF_INET, sockaddr_storage's payload begins like sockaddr_in
    // (data starts *after* the 2-byte ss_family field):
    //   data[0..2] = port (network order), data[2..6] = address (network
    //   order, most significant octet first)
    let port = u16::from_be_bytes([storage.data[0], storage.data[1]]);
    let ip = u32::from_be_bytes([
        storage.data[2],
        storage.data[3],
        storage.data[4],
        storage.data[5],
    ]);
    Ok(SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::from(ip), port)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sockaddr_storage_roundtrip() {
        let addr: SocketAddr = "127.0.0.1:8080".parse().unwrap();
        let sa = sockaddr_in::from_addr(&addr);
        let mut storage = sockaddr_storage::default();
        storage.ss_family = sa.sin_family;
        storage.data[..2].copy_from_slice(&sa.sin_port.to_ne_bytes());
        storage.data[2..6].copy_from_slice(&sa.sin_addr.to_ne_bytes());
        // (offsets must match the kernel's sockaddr_in-inside-storage layout)
        assert_eq!(u16::from_be_bytes([storage.data[0], storage.data[1]]), 8080);
        assert_eq!(
            sockaddr_storage_to_addr(&storage).unwrap(),
            "127.0.0.1:8080".parse::<SocketAddr>().unwrap()
        );
    }
}
