//! Config for the TCP sender and receiver (port of `util/tcp_config.hh`).

use crate::wrapping_integers::Wrap32;

/// Config for TCP sender and receiver.
#[derive(Clone, Debug)]
pub struct TCPConfig {
    /// Initial value of the retransmission timeout, in milliseconds.
    pub rt_timeout: u16,
    /// Receive capacity, in bytes.
    pub recv_capacity: u64,
    /// Sender capacity, in bytes.
    pub send_capacity: u64,
    /// Initial sequence number.
    pub isn: Wrap32,
}

impl TCPConfig {
    /// Default capacity.
    pub const DEFAULT_CAPACITY: u64 = 64000;
    /// Conservative max payload size for real Internet.
    pub const MAX_PAYLOAD_SIZE: u64 = 1000;
    /// Default re-transmit timeout is 1 second.
    pub const TIMEOUT_DFLT: u16 = 1000;
    /// Maximum re-transmit attempts before giving up.
    pub const MAX_RETX_ATTEMPTS: u32 = 8;
}

impl Default for TCPConfig {
    fn default() -> TCPConfig {
        TCPConfig {
            rt_timeout: TCPConfig::TIMEOUT_DFLT,
            recv_capacity: TCPConfig::DEFAULT_CAPACITY,
            send_capacity: TCPConfig::DEFAULT_CAPACITY,
            isn: Wrap32::new(137),
        }
    }
}
