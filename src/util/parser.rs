//! Provided parser/serializer for wire-format data (port of `util/parser.hh`
//! and `util/parser.cc`).
//!
//! The C++ version parses from a list of buffers; here the input is a single
//! byte buffer (the payloads in this port are `Vec<u8>`), with the same
//! API surface and error semantics.

/// Byte-stream parser with sticky error semantics (port of `Parser`).
pub struct Parser {
    data: Vec<u8>,
    pos: usize,
    error: bool,
}

impl Parser {
    pub fn new(data: Vec<u8>) -> Parser {
        Parser {
            data,
            pos: 0,
            error: false,
        }
    }

    pub fn has_error(&self) -> bool {
        self.error
    }

    pub fn set_error(&mut self) {
        self.error = true;
    }

    fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }

    fn check_size(&mut self, size: usize) {
        if size > self.remaining() {
            self.error = true;
        }
    }

    /// Remove `n` bytes from the front of the stream.
    pub fn remove_prefix(&mut self, n: usize) {
        if n > self.remaining() {
            self.error = true;
            self.pos = self.data.len();
        } else {
            self.pos += n;
        }
    }

    /// Truncate the stream so that only `len` bytes remain
    /// (from the current position).
    pub fn truncate(&mut self, len: usize) {
        if len > self.remaining() {
            self.error = true;
        } else {
            self.data.truncate(self.pos + len);
        }
    }

    /// Peek at all remaining bytes.
    pub fn buffer(&self) -> &[u8] {
        &self.data[self.pos..]
    }

    /// Parse a big-endian unsigned integer.
    pub fn integer<T: UnsignedInt>(&mut self) -> T {
        self.check_size(T::WIDTH);
        if self.has_error() {
            return T::ZERO;
        }
        let mut out = T::ZERO;
        for _ in 0..T::WIDTH {
            let b = self.data[self.pos];
            self.pos += 1;
            out = out.shift_left_8().or_byte(b);
        }
        out
    }

    /// Parse `out.len()` bytes into `out`.
    pub fn string(&mut self, out: &mut [u8]) {
        self.check_size(out.len());
        if self.has_error() {
            return;
        }
        out.copy_from_slice(&self.data[self.pos..self.pos + out.len()]);
        self.pos += out.len();
    }

    /// Read all remaining bytes.
    pub fn all_remaining(&mut self) -> Vec<u8> {
        let out = self.buffer().to_vec();
        self.pos = self.data.len();
        out
    }

    /// Read all remaining bytes into one concatenated vector.
    pub fn concatenate_all_remaining(&mut self) -> Vec<u8> {
        self.all_remaining()
    }
}

/// Unsigned integer types usable with [`Parser::integer`] and
/// [`Serializer::integer`] (big-endian on the wire).
pub trait UnsignedInt: Copy {
    const WIDTH: usize;
    const ZERO: Self;
    fn shift_left_8(self) -> Self;
    fn or_byte(self, b: u8) -> Self;
    fn to_u64(self) -> u64;
    fn from_u64(v: u64) -> Self;
}

macro_rules! unsigned_int_impl {
    ($($t:ty),*) => {$(

impl UnsignedInt for $t {
    const WIDTH: usize = core::mem::size_of::<$t>();
    const ZERO: Self = 0;
    fn shift_left_8(self) -> Self { self.wrapping_shl(8) }
    fn or_byte(self, b: u8) -> Self { self | (b as $t) }
    fn to_u64(self) -> u64 { self as u64 }
    fn from_u64(v: u64) -> Self { v as $t }
}
    )*};
}

unsigned_int_impl!(u8, u16, u32, u64);

/// Serializes wire-format data (port of `Serializer`).
#[derive(Default)]
pub struct Serializer {
    out: Vec<u8>,
}

impl Serializer {
    pub fn new() -> Serializer {
        Serializer { out: Vec::new() }
    }

    /// Serialize a big-endian unsigned integer.
    pub fn integer<T: UnsignedInt>(&mut self, val: T) {
        let mut v = val.to_u64();
        let mut bytes = [0u8; 8];
        for i in 0..T::WIDTH {
            bytes[T::WIDTH - 1 - i] = (v & 0xff) as u8;
            v >>= 8;
        }
        self.out.extend_from_slice(&bytes[..T::WIDTH]);
    }

    /// Serialize a buffer of bytes.
    pub fn buffer(&mut self, buf: &[u8]) {
        self.out.extend_from_slice(buf);
    }

    /// Return the serialized bytes.
    pub fn finish(self) -> Vec<u8> {
        self.out
    }
}

/// Helper to serialize any object (without constructing a Serializer of the
/// caller's own). Example:
/// `ethernet_frame.payload = serialize(&internet_datagram);`
pub fn serialize<T: Serializable>(obj: &T) -> Vec<u8> {
    let mut s = Serializer::new();
    obj.serialize(&mut s);
    s.finish()
}

/// Helper to parse any object (without constructing a Parser of the caller's
/// own). Returns true if successful. Example:
/// `if parse(&mut internet_datagram, &ethernet_frame.payload) { ... }`
pub fn parse<T: Serializable>(obj: &mut T, data: &[u8]) -> bool {
    let mut p = Parser::new(data.to_vec());
    obj.parse(&mut p);
    !p.has_error()
}

/// Types that can parse themselves from / serialize themselves to the wire
/// format (the C++ `parse()`/`serialize()` method convention).
pub trait Serializable {
    fn parse(&mut self, parser: &mut Parser);
    fn serialize(&self, serializer: &mut Serializer);
}
