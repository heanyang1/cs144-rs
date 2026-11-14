//! The checkpoint-7 runtime: OS-integration pieces that run the completed
//! TCP/IP stack against real networks (ports of `util/tun.*`,
//! `util/eventloop.*`, `util/file_descriptor.*`, `util/fd_adapter.hh`,
//! `util/lossy_fd_adapter.hh`, `util/tuntap_adapter.*`,
//! `util/tcp_over_ip.*`, and `util/tcp_imp_socket*`).
//!
//! Provided code -- you should not need to modify anything in this module.

pub mod eventloop;
pub mod fd;
pub mod os;
pub mod sockets;
pub mod tcp_imp_socket;
pub mod tcp_over_ip;
pub mod tun;

pub use eventloop::{Direction, EventLoop, Result as EventLoopResult, RuleHandle};
pub use fd::SharedFd;
pub use sockets::{socket_pair, TcpSocket, UnixStreamSocket, UdpSocket};
pub use tcp_imp_socket::{CS144TCPSocket, DatagramAdapter, TCPImpSocket};
pub use tcp_over_ip::{LossyFdAdapter, TCPOverIPv4OverTunFdAdapter, TcpOverIpCore};
pub use tun::TunFd;

/// Millisecond-granularity timestamp (port of the C++ `timestamp_ms()`).
pub fn timestamp_ms() -> u64 {
    use std::time::Instant;
    static ORIGIN: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    ORIGIN
        .get_or_init(Instant::now)
        .elapsed()
        .as_millis() as u64
}
