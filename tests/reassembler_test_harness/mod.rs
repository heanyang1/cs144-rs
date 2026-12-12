//! Port of `tests/reassembler_test_harness.hh`: the harness for testing a
//! `Reassembler`, plus the Reassembler-specific steps.
//!
//! ByteStream test steps (`Push`, `Peek`, `IsFinished`, ...) can be executed
//! directly on a `ReassemblerTestHarness`: they run against the
//! Reassembler's output stream (in C++, `ReassemblerTestStep<T>` forwards
//! them to `r.reader()`).

#![allow(dead_code)]

use imp::byte_stream::ByteStream;
use imp::reassembler::Reassembler;

use crate::byte_stream_test_harness::*;
use crate::common::{expectation, pretty_print, TestFailure, TestHarness, TestStep};

/// Forward a ByteStream test step so it executes against the Reassembler's
/// output ByteStream (the Rust port of `ReassemblerTestStep<T>`).
macro_rules! forward_byte_stream_step {
    ($($step:ty),* $(,)?) => {
        $(
            impl TestStep<Reassembler> for $step {
                fn obj(&self) -> &'static str {
                    TestStep::<ByteStream>::obj(self)
                }
                fn color(&self) -> i32 {
                    TestStep::<ByteStream>::color(self)
                }
                fn text(&self) -> String {
                    TestStep::<ByteStream>::text(self)
                }
                fn execute(&self, r: &mut Reassembler) -> Result<(), TestFailure> {
                    TestStep::<ByteStream>::execute(self, r.stream_mut())
                }
            }
        )*
    };
}

forward_byte_stream_step!(
    Push,
    Close,
    SetError,
    Pop,
    ReadAll,
    Peek,
    PeekOnce,
    IsClosed,
    IsFinished,
    HasError,
    BufferEmpty,
    AvailableCapacity,
    BytesPushed,
    BytesPopped,
    BytesBuffered,
);

/// Harness for testing a `Reassembler` (port of `ReassemblerTestHarness`).
pub struct ReassemblerTestHarness {
    harness: TestHarness<Reassembler>,
}

impl ReassemblerTestHarness {
    pub fn new(test_name: &str, capacity: usize) -> ReassemblerTestHarness {
        ReassemblerTestHarness {
            harness: TestHarness::new(
                test_name,
                &format!("capacity={capacity}"),
                Reassembler::new(ByteStream::new(capacity)),
                "Reassembler",
            ),
        }
    }

    pub fn execute(&mut self, step: &dyn TestStep<Reassembler>) {
        self.harness.execute(step);
    }

    pub fn skipped(&self) -> bool {
        self.harness.skipped()
    }
}

/// `Insert { "cat", 3 }.is_last()` in the C++ tests.
pub struct Insert {
    data: Vec<u8>,
    first_index: usize,
    is_last_substring: bool,
}

impl Insert {
    pub fn new(data: impl Into<Vec<u8>>, first_index: usize) -> Insert {
        Insert {
            data: data.into(),
            first_index,
            is_last_substring: false,
        }
    }

    /// Mark this as the last substring (like `.is_last()` in C++).
    pub fn is_last(mut self) -> Insert {
        self.is_last_substring = true;
        self
    }

    /// Mark this as (or as not being) the last substring
    /// (like `.is_last(status)` in C++).
    pub fn is_last_status(mut self, status: bool) -> Insert {
        self.is_last_substring = status;
        self
    }
}

impl TestStep<Reassembler> for Insert {
    fn obj(&self) -> &'static str {
        "Reassembler"
    }
    fn color(&self) -> i32 {
        crate::common::BLUE
    }
    fn text(&self) -> String {
        let mut out = format!(
            "Reassembler action: insert \"{}\" @ index {}",
            pretty_print(&self.data),
            self.first_index
        );
        if self.is_last_substring {
            out.push_str(" [last substring]");
        }
        out
    }
    fn execute(&self, r: &mut Reassembler) -> Result<(), TestFailure> {
        r.insert(self.first_index, self.data.clone(), self.is_last_substring);
        Ok(())
    }
}

/// `BytesPending( 2 )` in the C++ tests.
pub struct BytesPending(pub usize);

impl TestStep<Reassembler> for BytesPending {
    fn obj(&self) -> &'static str {
        "Reassembler"
    }
    fn color(&self) -> i32 {
        crate::common::GREEN
    }
    fn text(&self) -> String {
        format!("Reassembler expectation: count_bytes_pending = {}", self.0)
    }
    fn execute(&self, r: &mut Reassembler) -> Result<(), TestFailure> {
        let actual = r.count_bytes_pending();
        if actual != self.0 {
            return Err(expectation(format!(
                "should have had count_bytes_pending = {}, but instead it was {}",
                self.0, actual
            )));
        }
        Ok(())
    }
}
