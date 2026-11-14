//! Provided helper functions for the `ByteStream` (port of
//! `src/byte_stream_helpers.cc`). Provided code -- do not modify.

use crate::byte_stream::Reader;

/// `read`: a helper function that peeks and pops up to `max_len` bytes
/// from a ByteStream Reader into `out`.
pub fn read<R: Reader + ?Sized>(reader: &mut R, max_len: u64, out: &mut Vec<u8>) {
    out.clear();

    while reader.bytes_buffered() > 0 && (out.len() as u64) < max_len {
        let view = reader.peek();

        if view.is_empty() {
            panic!("Reader::peek() returned empty string_view");
        }

        let take = (max_len - out.len() as u64).min(view.len() as u64) as usize;
        // Don't return more bytes than desired.
        out.extend_from_slice(&view[..take]);
        reader.pop(take as u64);
    }
}
