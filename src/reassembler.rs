//! ★★ CHECKPOINT 1: THIS IS THE FILE YOU IMPLEMENT ★★
//!
//! The Rust port of `src/reassembler.{hh,cc}`.

use crate::byte_stream::{ByteStream, Reader, Writer};
use crate::debug;
use crate::util::helpers::pretty_print;

/// Puts bytes in the proper order, reassembling substrings (possibly
/// out-of-order and possibly overlapping) into a `ByteStream`.
pub struct Reassembler {
    output: ByteStream,
    // ▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼
    //
    //   Please add any additional state to the Reassembler here...
    //
    // ▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲
}

impl Reassembler {
    /// Construct Reassembler to write into given ByteStream.
    pub fn new(output: ByteStream) -> Reassembler {
        Reassembler { output }
    }

    /// Insert a new substring to be reassembled into a ByteStream.
    ///   `first_index`: the index of the first byte of the substring, as an
    ///                  offset into the stream (a `usize`, like every other
    ///                  buffer size in this port -- sequence numbers stay `u64`)
    ///   `data`: the substring itself
    ///   `is_last_substring`: this substring represents the end of the stream
    ///
    /// The Reassembler's job is to reassemble the indexed substrings (possibly
    /// out-of-order and possibly overlapping) back into the original ByteStream.
    /// As soon as the Reassembler learns the next byte in the stream, it should
    /// write it to the output.
    ///
    /// If the Reassembler learns about bytes that fit within the stream's
    /// available capacity but can't yet be written (because earlier bytes
    /// remain unknown), it should store them internally until the gaps are
    /// filled in.
    ///
    /// The Reassembler should discard any bytes that lie beyond the stream's
    /// available capacity (i.e., bytes that couldn't be written even if
    /// earlier gaps get filled in).
    ///
    /// The Reassembler should close the stream after writing the last byte.
    pub fn insert(&mut self, first_index: usize, data: Vec<u8>, is_last_substring: bool) {
        debug!(
            "unimplemented insert({}, \"{}\", {}) called",
            first_index,
            pretty_print(&data),
            is_last_substring
        );
        // ★ Your code here.
    }

    /// How many bytes are stored in the Reassembler itself?
    /// This function is for testing only; don't add extra state to support it.
    pub fn count_bytes_pending(&self) -> usize {
        debug!("unimplemented count_bytes_pending() called");
        0 // Your code here.
    }

    /// Access output stream reader.
    pub fn reader(&self) -> &dyn Reader {
        &self.output
    }

    /// Access output stream writer, but read-only (can't write from outside).
    pub fn writer(&self) -> &dyn Writer {
        &self.output
    }

    /// Mutable access to the output stream. (The C++ test harness gets the
    /// same access by executing its ByteStream steps against the `Reader&`,
    /// which is-a `ByteStream`.)
    pub fn stream_mut(&mut self) -> &mut ByteStream {
        &mut self.output
    }
}

impl Reassembler {
    /// Read-only access to the output stream (e.g. to check `has_error()`).
    pub fn stream(&self) -> &ByteStream {
        &self.output
    }
}
