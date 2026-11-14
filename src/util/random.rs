//! A pseudo-random engine for the tests (port of `util/random.{hh,cc}`).
//!
//! The C++ skeleton uses `std::default_random_engine`; this is a small,
//! fast generator (xorshift64*) with a similar interface. The tests seed it
//! explicitly where the C++ tests do, so they stay deterministic.

use std::time::{SystemTime, UNIX_EPOCH};

/// A small pseudo-random engine -- the Rust stand-in for
/// `std::default_random_engine`.
pub struct Random {
    state: u64,
}

impl Random {
    /// Engine seeded from an explicit seed (mirrors
    /// `default_random_engine rd { random_seed }`). Deterministic.
    pub fn with_seed(seed: u64) -> Random {
        Random {
            state: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
        }
    }

    /// Nondeterministically-seeded engine (mirrors `get_random_engine()`,
    /// which seeds from `std::random_device`).
    pub fn new() -> Random {
        let mut seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x5DEE_CE66_D000_0000);
        seed ^= (std::process::id() as u64) << 32;
        seed ^= &seed as *const u64 as u64;
        Random::with_seed(seed)
    }

    /// The next pseudo-random 64-bit value (like calling `rd()`).
    pub fn next(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Like `rd() % n`.
    pub fn modulo(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    /// Uniform value in `[lo, hi]` inclusive (like
    /// `uniform_int_distribution<size_t> { lo, hi }`).
    pub fn range(&mut self, lo: u64, hi: u64) -> u64 {
        debug_assert!(lo <= hi);
        let span = hi - lo + 1;
        lo + self.next() % span
    }

    /// Uniform random byte (like `uniform_int_distribution<char>`).
    pub fn byte(&mut self) -> u8 {
        (self.next() >> 33) as u8
    }
}

/// A random engine, nondeterministically seeded (port of `util/random.cc`).
pub fn get_random_engine() -> Random {
    Random::new()
}
