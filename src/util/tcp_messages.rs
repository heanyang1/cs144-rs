//! Message types exchanged by the CS144 TCP sender and receiver
//! (ports of `util/tcp_sender_message.hh` and `util/tcp_receiver_message.hh`).

use crate::wrapping_integers::Wrap32;

/// The `TCPSenderMessage` structure contains the information sent from a TCP
/// sender to its receiver.
///
/// It contains five fields:
///
/// 1) The sequence number (`seqno`) of the beginning of the segment. If the
///    `SYN` flag is set, this is the sequence number of the SYN flag.
///    Otherwise, it's the sequence number of the beginning of the payload.
///
/// 2) The `SYN` flag. If set, this segment is the beginning of the byte
///    stream, and the `seqno` field contains the Initial Sequence Number
///    (ISN) -- the zero point.
///
/// 3) The `payload`: a substring (possibly empty) of the byte stream.
///
/// 4) The `FIN` flag. If set, the payload represents the ending of the byte
///    stream.
///
/// 5) The `RST` (reset) flag. If set, the stream has suffered an error and
///    the connection should be aborted.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TCPSenderMessage {
    pub seqno: Wrap32,

    pub SYN: bool,
    pub payload: Vec<u8>,
    pub FIN: bool,

    pub RST: bool,
}

impl TCPSenderMessage {
    /// How many sequence numbers does this segment use?
    pub fn sequence_length(&self) -> u64 {
        self.SYN as u64 + self.payload.len() as u64 + self.FIN as u64
    }
}

/// The `TCPReceiverMessage` structure contains the information sent from a
/// TCP receiver to its sender.
///
/// It contains three fields:
///
/// 1) The acknowledgment number (`ackno`): the *next* sequence number needed
///    by the TCP Receiver. This is an optional field that is empty if the
///    TCPReceiver hasn't yet received the Initial Sequence Number.
///
/// 2) The `window_size`. This is the number of sequence numbers that the TCP
///    receiver is interested to receive, starting from the `ackno` if
///    present. The maximum value is 65,535 ([`u16::MAX`]).
///
/// 3) The `RST` (reset) flag. If set, the stream has suffered an error and
///    the connection should be aborted.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TCPReceiverMessage {
    pub ackno: Option<Wrap32>,
    pub window_size: u16,
    pub RST: bool,
}
