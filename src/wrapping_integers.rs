//! ★★ CHECKPOINT 2: THIS IS THE FILE YOU IMPLEMENT ★★
//!
//! The Rust port of `src/wrapping_integers.{hh,cc}`.

use crate::debug;

/*
 * The Wrap32 type represents a 32-bit unsigned integer that:
 *    - starts at an arbitrary "zero point" (initial value), and
 *    - wraps back to zero when it reaches 2^32 - 1.
 */

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Wrap32 {
    raw: u32,
}

impl Wrap32 {
    /// Construct a Wrap32 from its raw 32-bit value
    /// (`Wrap32 { 0 }` in the C++ tests).
    pub fn new(raw_value: u32) -> Wrap32 {
        Wrap32 { raw: raw_value }
    }

    /// The raw 32-bit value (available for tests and serialization).
    pub fn raw_value(&self) -> u32 {
        self.raw
    }

    /* Construct a Wrap32 given an absolute sequence number n and the zero point. */
    pub fn wrap(n: u64, zero_point: Wrap32) -> Wrap32 {
        // Your code here.
        debug!("unimplemented wrap( {n}, {} ) called", zero_point.raw);
        Wrap32 { raw: 0 }
    }

    /*
     * The unwrap method returns an absolute sequence number that wraps to this
     * Wrap32, given the zero point and a "checkpoint": another absolute sequence
     * number near the desired answer.
     *
     * There are many possible absolute sequence numbers that all wrap to the same
     * Wrap32. The unwrap method should return the one that is closest to the
     * checkpoint.
     */
    pub fn unwrap(&self, zero_point: Wrap32, checkpoint: u64) -> u64 {
        // Your code here.
        debug!(
            "unimplemented unwrap( {}, {} ) called",
            zero_point.raw, checkpoint
        );
        0
    }
}

impl std::ops::Add<u32> for Wrap32 {
    type Output = Wrap32;
    fn add(self, n: u32) -> Wrap32 {
        Wrap32 {
            raw: self.raw.wrapping_add(n),
        }
    }
}

impl From<u32> for Wrap32 {
    fn from(raw: u32) -> Wrap32 {
        Wrap32::new(raw)
    }
}

/// `Wrap32<137>` (matches the C++ test output via `conversions.hh`).
impl std::fmt::Display for Wrap32 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Wrap32<{}>", self.raw)
    }
}
