//! ★★ THIS IS THE FILE YOU IMPLEMENT FOR CHECKPOINT 0 ★★
//!
//! The Rust port of `src/byte_stream.{hh,cc}`.
//!
//! In the original C++ skeleton, `ByteStream` is a base class and `Reader` /
//! `Writer` are subclasses that share the same state (there are static
//! asserts telling you to add member variables to the *base*, not to the
//! subclasses). Rust has no inheritance, so `Reader` and `Writer` are
//! *traits* here, both implemented by `ByteStream`. That preserves the
//! interface split: code that only holds a `Reader` can only pop/peek, and
//! code that only holds a `Writer` can only push/close.
//!
//! Add your private state to the `ByteStream` struct below -- nowhere else.
//! The test harness clones a `ByteStream` in its `Peek` expectation (just
//! like the C++ harness copies one), so every piece of state you add must
//! implement `Clone` (buffers, counters, and flags will).

use crate::debug;
use crate::util::helpers::pretty_print;

/// A read/write interface into a finite-capacity, finite-length stream of
/// bytes.
///
/// A ByteStream can be used in two modes, via its two interfaces:
/// - the **write** interface ([`Writer`]): push bytes, then close the stream
/// - the **read** interface ([`Reader`]): peek at and pop the buffered bytes
///
/// The ByteStream has a fixed capacity: no more than `capacity` bytes may be
/// pushed at a time. Writers should only push when `available_capacity()`
/// allows it, and any excess bytes are discarded. The stream keeps a count
/// of how many bytes have been pushed and popped in total.
///
/// Types: anything that bounds a buffer (`capacity`, `available_capacity()`,
/// `bytes_buffered()`, the `len` passed to `pop()`) is a `usize`, i.e. a
/// memory size. The cumulative counters `bytes_pushed()` / `bytes_popped()`
/// are `u64` on purpose: they are *positions in the byte stream* -- the same
/// space as an absolute sequence number (see `Wrap32`) -- not buffer sizes,
/// and checkpoints 3+ feed them straight into sequence-number arithmetic.
#[derive(Clone)]
#[allow(dead_code)] // `capacity` stays "unread" until you use it in your implementation
pub struct ByteStream {
    capacity: usize,
    error: bool,
    // ▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼
    //
    //   Please add any additional state to the ByteStream here...
    //
    // ▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲
}

impl ByteStream {
    /// Construct a `ByteStream` with a capacity of `capacity` bytes.
    pub fn new(capacity: usize) -> ByteStream {
        ByteStream {
            capacity,
            error: false,
        }
    }

    /// Signal that the stream suffered an error.
    pub fn set_error(&mut self) {
        self.error = true;
    }

    /// Has the stream had an error?
    pub fn has_error(&self) -> bool {
        self.error
    }
}

/// The write half of the `ByteStream` interface.
///
/// In the C++ skeleton this is the `Writer` class; it is a trait here.
pub trait Writer {
    /// Push data to stream, but only as much as available capacity allows.
    fn push(&mut self, data: Vec<u8>);

    /// Signal that the stream has reached its ending. Nothing more will be
    /// written.
    fn close(&mut self);

    /// Has the stream been closed?
    fn is_closed(&self) -> bool;

    /// How many bytes can be pushed to the stream right now?
    fn available_capacity(&self) -> usize;

    /// Total number of bytes cumulatively pushed to the stream.
    fn bytes_pushed(&self) -> u64;
}

/// The read half of the `ByteStream` interface.
///
/// In the C++ skeleton this is the `Reader` class; it is a trait here.
pub trait Reader {
    /// Peek at the next bytes in the buffer -- ideally as many as possible.
    ///
    /// It's not required to return a view of the *whole* buffer, but if the
    /// peeked view is only one byte at a time, it will probably force the
    /// caller to do a lot of extra work.
    fn peek(&self) -> &[u8];

    /// Remove `len` bytes from the buffer.
    fn pop(&mut self, len: usize);

    /// Is the stream finished (closed and fully popped)?
    fn is_finished(&self) -> bool;

    /// Number of bytes currently buffered (pushed and not popped).
    fn bytes_buffered(&self) -> usize;

    /// Total number of bytes cumulatively popped from stream.
    fn bytes_popped(&self) -> u64;
}

// ---------------------------------------------------------------------------
// Writer implementation -- implement each method. (Every one of them is
// checked by the tests, so implement them all.)
// ---------------------------------------------------------------------------

impl Writer for ByteStream {
    /// Push data to stream, but only as much as available capacity allows.
    fn push(&mut self, data: Vec<u8>) {
        debug!(
            "Writer::push(\"{}\") not yet implemented",
            pretty_print(&data)
        );
        // ★ Your code here.
    }

    /// Signal that the stream has reached its ending. Nothing more will be
    /// written.
    fn close(&mut self) {
        debug!("Writer::close() not yet implemented");
        // ★ Your code here.
    }

    /// Has the stream been closed?
    fn is_closed(&self) -> bool {
        debug!("Writer::is_closed() not yet implemented");
        false // Your code here.
    }

    /// How many bytes can be pushed to the stream right now?
    fn available_capacity(&self) -> usize {
        debug!("Writer::available_capacity() not yet implemented");
        0 // Your code here.
    }

    /// Total number of bytes cumulatively pushed to the stream.
    fn bytes_pushed(&self) -> u64 {
        debug!("Writer::bytes_pushed() not yet implemented");
        0 // Your code here.
    }
}

// ---------------------------------------------------------------------------
// Reader implementation -- implement each method.
// ---------------------------------------------------------------------------

impl Reader for ByteStream {
    /// Peek at the next bytes in the buffer -- ideally as many as possible.
    /// It's not required to return a view of the whole buffer, but if the
    /// peeked view is only one byte at a time, it will probably force the
    /// caller to do a lot of extra work.
    fn peek(&self) -> &[u8] {
        debug!("Reader::peek() not yet implemented");
        &[] // Your code here.
    }

    /// Remove `len` bytes from the buffer.
    fn pop(&mut self, len: usize) {
        debug!("Reader::pop({len}) not yet implemented");
        // ★ Your code here.
    }

    /// Is the stream finished (closed and fully popped)?
    fn is_finished(&self) -> bool {
        debug!("Reader::is_finished() not yet implemented");
        false // Your code here.
    }

    /// Number of bytes currently buffered (pushed and not popped).
    fn bytes_buffered(&self) -> usize {
        debug!("Reader::bytes_buffered() not yet implemented");
        0 // Your code here.
    }

    /// Total number of bytes cumulatively popped from stream.
    fn bytes_popped(&self) -> u64 {
        debug!("Reader::bytes_popped() not yet implemented");
        0 // Your code here.
    }
}
