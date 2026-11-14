//! ★★ CHECKPOINT 3: THIS IS THE FILE YOU IMPLEMENT ★★
//!
//! The Rust port of `src/tcp_sender.{hh,cc}`.

use crate::byte_stream::{ByteStream, Reader, Writer};
use crate::debug;
use crate::util::tcp_messages::{TCPReceiverMessage, TCPSenderMessage};
use crate::wrapping_integers::Wrap32;

/* Type of the `transmit` function that the push and tick methods use to send
 * messages (the C++ skeleton uses a `std::function` here; a `&mut dyn FnMut`
 * is the idiomatic Rust equivalent). */
pub type Transmit<'a> = &'a mut dyn FnMut(TCPSenderMessage);

/// The send half of a TCP connection: sends `TCPSenderMessage`s (with
/// retransmission, window tracking, and exponential backoff) computed from
/// the outbound `ByteStream`, and processes `TCPReceiverMessage`s (acks and
/// window advertisements) from the peer.
#[allow(dead_code)] // `isn`/`initial_rto_ms` stay "unread" until you use them
pub struct TCPSender {
    input: ByteStream,
    isn: Wrap32,
    initial_rto_ms: u64,
    // ▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼
    //
    //   Please add any additional state to the TCPSender here...
    //
    // ▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲
}

impl TCPSender {
    /* Construct TCP sender with given default Retransmission Timeout and possible ISN */
    pub fn new(input: ByteStream, isn: Wrap32, initial_rto_ms: u64) -> TCPSender {
        TCPSender {
            input,
            isn,
            initial_rto_ms,
        }
    }

    /* Generate an empty TCPSenderMessage */
    pub fn make_empty_message(&self) -> TCPSenderMessage {
        debug!("unimplemented make_empty_message() called");
        TCPSenderMessage::default() // Your code here.
    }

    /* Receive and process a TCPReceiverMessage from the peer's receiver */
    pub fn receive(&mut self, msg: TCPReceiverMessage) {
        debug!("unimplemented receive() called");
        let _ = msg;
        // ★ Your code here.
    }

    /* Push bytes from the outbound stream */
    pub fn push(&mut self, transmit: Transmit<'_>) {
        debug!("unimplemented push() called");
        let _ = transmit;
        // ★ Your code here.
    }

    /* Time has passed by the given # of milliseconds since the last time the
     * tick() method was called */
    pub fn tick(&mut self, ms_since_last_tick: u64, transmit: Transmit<'_>) {
        debug!("unimplemented tick({}, ...) called", ms_since_last_tick);
        let _ = transmit;
        // ★ Your code here.
    }

    /// How many sequence numbers are outstanding?
    pub fn sequence_numbers_in_flight(&self) -> u64 {
        debug!("unimplemented sequence_numbers_in_flight() called");
        0 // Your code here.
    }

    /// How many consecutive retransmissions have happened?
    pub fn consecutive_retransmissions(&self) -> u64 {
        debug!("unimplemented consecutive_retransmissions() called");
        0 // Your code here.
    }

    // Accessors
    pub fn writer(&self) -> &dyn Writer {
        &self.input
    }

    pub fn reader(&self) -> &dyn Reader {
        &self.input
    }

    /// Read-only access to the input stream (e.g. to check `has_error()`).
    pub fn stream(&self) -> &ByteStream {
        &self.input
    }

    /// Mutable access to the input stream (used by the test harness; the C++
    /// harness reaches the same state via the non-const `writer()`, which
    /// is-a `ByteStream`).
    pub fn stream_mut(&mut self) -> &mut ByteStream {
        &mut self.input
    }
}
