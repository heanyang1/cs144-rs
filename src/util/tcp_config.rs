//! Config for the TCP sender and receiver (port of `util/tcp_config.hh`).

use crate::util::socket::Address;
use crate::wrapping_integers::Wrap32;

/// Config for classes derived from FdAdapter (port of
/// `FdAdapterConfig` from `util/tcp_config.hh`): the "multiplexing"
/// information for a connection -- the virtual addresses and ports of each
/// end, plus the loss rates used by `LossyFdAdapter`.
#[derive(Clone, Debug)]
pub struct FdAdapterConfig {
    /// Source address and port.
    pub source: Address,
    /// Destination address and port.
    pub destination: Address,
    /// Downlink loss rate (for LossyFdAdapter).
    pub loss_rate_dn: u16,
    /// Uplink loss rate (for LossyFdAdapter).
    pub loss_rate_up: u16,
}

impl Default for FdAdapterConfig {
    fn default() -> FdAdapterConfig {
        FdAdapterConfig {
            source: Address::from_ipv4_numeric(0),
            destination: Address::from_ipv4_numeric(0),
            loss_rate_dn: 0,
            loss_rate_up: 0,
        }
    }
}

/// Config for TCP sender and receiver.
#[derive(Clone, Debug)]
pub struct TCPConfig {
    /// Initial value of the retransmission timeout, in milliseconds.
    pub rt_timeout: u16,
    /// Receive capacity, in bytes.
    pub recv_capacity: usize,
    /// Sender capacity, in bytes.
    pub send_capacity: usize,
    /// Initial sequence number.
    pub isn: Wrap32,
}

impl TCPConfig {
    /// Default capacity.
    pub const DEFAULT_CAPACITY: usize = 64000;
    /// Conservative max payload size for real Internet.
    pub const MAX_PAYLOAD_SIZE: usize = 1000;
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
