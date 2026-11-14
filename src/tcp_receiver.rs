//! ★★ CHECKPOINT 2: THIS IS THE FILE YOU IMPLEMENT ★★
//!
//! The Rust port of `src/tcp_receiver.{hh,cc}`.

use crate::byte_stream::{ByteStream, Reader, Writer};
use crate::debug;
use crate::reassembler::Reassembler;
use crate::util::tcp_messages::{TCPReceiverMessage, TCPSenderMessage};
#[allow(unused_imports)] // you'll need Wrap32 in your implementation
use crate::wrapping_integers::Wrap32;

/// The receive half of a TCP connection: receives `TCPSenderMessage`s from
/// the peer, reassembles the byte stream, and sends `TCPReceiverMessage`s
/// back (acknowledgments and window advertisements).
pub struct TCPReceiver {
    reassembler: Reassembler,
    // ▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼
    //
    //   Please add any additional state to the TCPReceiver here...
    //
    // ▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲
}

impl TCPReceiver {
    /// Construct with given Reassembler.
    pub fn new(reassembler: Reassembler) -> TCPReceiver {
        TCPReceiver { reassembler }
    }

    /*
     * The TCPReceiver receives TCPSenderMessages, inserting their payload
     * into the Reassembler at the correct stream index.
     */
    pub fn receive(&mut self, message: TCPSenderMessage) {
        debug!("unimplemented receive() called");
        let _ = message;
        // ★ Your code here.
    }

    // The TCPReceiver sends TCPReceiverMessages to the peer's TCPSender.
    pub fn send(&self) -> TCPReceiverMessage {
        debug!("unimplemented send() called");
        TCPReceiverMessage::default() // Your code here.
    }

    /// Access the output.
    pub fn reassembler(&self) -> &Reassembler {
        &self.reassembler
    }

    pub fn reader(&self) -> &dyn Reader {
        self.reassembler.reader()
    }

    pub fn writer(&self) -> &dyn Writer {
        self.reassembler.writer()
    }

    /// Mutable access to the Reassembler (used by the test harness; the C++
    /// harness reaches the same state through the `Reader&`, which is-a
    /// `ByteStream`).
    pub fn reassembler_mut(&mut self) -> &mut Reassembler {
        &mut self.reassembler
    }

    /// Mutable access to the output stream (used by the test harness).
    pub fn stream_mut(&mut self) -> &mut ByteStream {
        self.reassembler.stream_mut()
    }
}
