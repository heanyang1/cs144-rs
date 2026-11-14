//! Stanford CS 144: Introduction to Computer Networking -- lab assignments,
//! ported from the official C++ skeleton (<https://cs144.github.io/>) to Rust.
//!
//! The checkpoint-0 assignments live in:
//!
//! - [`byte_stream`] -- the `ByteStream` you implement (the Rust equivalent of
//!   `src/byte_stream.{hh,cc}`)
//! - the `webget` binary (`src/bin/webget.rs`, equivalent of `apps/webget.cc`)
//!
//! Everything else (`util`, and the code under `tests/`) is provided
//! infrastructure and plays the role of `util/` and `tests/` in the C++
//! skeleton.  See `README.md` at the top of the repository for how to build,
//! test, and debug.

// Keep the C++ skeleton's naming conventions (SYN/FIN/RST fields, TYPE_IPv4
// constants, etc.) for parity with the original assignments.
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]

pub mod bidirectional_stream_copy;
pub mod byte_stream;
pub mod byte_stream_helpers;
pub mod ethernet_over_udp;
pub mod network_interface;
pub mod reassembler;
pub mod router;
pub mod tcp_receiver;
pub mod tcp_sender;
pub mod util;
pub mod wrapping_integers;
