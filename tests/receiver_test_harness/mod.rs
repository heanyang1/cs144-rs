//! Port of `tests/receiver_test_harness.hh`: the harness for testing a
//! `TCPReceiver`.
//!
//! Reassembler-level steps (`Insert`, `BytesPending`) and ByteStream-level
//! steps (`ReadAll`, `IsClosed`, ...) can be executed directly on a
//! `TCPReceiverTestHarness`: they run against the receiver's Reassembler /
//! output stream (in C++, `DirectReassemblerTest`/`DirectByteStreamTest`
//! forward them).

use imp::byte_stream::ByteStream;
use imp::reassembler::Reassembler;
use imp::tcp_receiver::TCPReceiver;
use imp::util::helpers::pretty_print;
use imp::util::tcp_messages::{TCPReceiverMessage, TCPSenderMessage};
use imp::wrapping_integers::Wrap32;

use crate::byte_stream_test_harness::*;
use crate::common::{expectation, TestFailure, TestHarness, TestStep, BLUE, GREEN};
use crate::reassembler_test_harness::*;

pub use crate::common::sender_message_to_string;

/// Forward a ByteStream test step to the receiver's output stream
/// (port of `DirectByteStreamTest<T>`).
macro_rules! forward_byte_stream_step {
    ($($step:ty),* $(,)?) => {
        $(
            impl TestStep<TCPReceiver> for $step {
                fn obj(&self) -> &'static str {
                    TestStep::<ByteStream>::obj(self)
                }
                fn color(&self) -> i32 {
                    TestStep::<ByteStream>::color(self)
                }
                fn text(&self) -> String {
                    TestStep::<ByteStream>::text(self)
                }
                fn execute(&self, sr: &mut TCPReceiver) -> Result<(), TestFailure> {
                    TestStep::<ByteStream>::execute(self, sr.stream_mut())
                }
            }
        )*
    };
}

/// Forward a Reassembler test step to the receiver's Reassembler
/// (port of `DirectReassemblerTest<T>`).
macro_rules! forward_reassembler_step {
    ($($step:ty),* $(,)?) => {
        $(
            impl TestStep<TCPReceiver> for $step {
                fn obj(&self) -> &'static str {
                    TestStep::<Reassembler>::obj(self)
                }
                fn color(&self) -> i32 {
                    TestStep::<Reassembler>::color(self)
                }
                fn text(&self) -> String {
                    TestStep::<Reassembler>::text(self)
                }
                fn execute(&self, sr: &mut TCPReceiver) -> Result<(), TestFailure> {
                    TestStep::<Reassembler>::execute(self, sr.reassembler_mut())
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

forward_reassembler_step!(Insert, BytesPending);

/// Harness for testing a `TCPReceiver` (port of `TCPReceiverTestHarness`).
pub struct TCPReceiverTestHarness {
    harness: TestHarness<TCPReceiver>,
}

impl TCPReceiverTestHarness {
    pub fn new(test_name: &str, capacity: usize) -> TCPReceiverTestHarness {
        TCPReceiverTestHarness {
            harness: TestHarness::new(
                test_name,
                &format!("capacity={capacity}"),
                TCPReceiver::new(Reassembler::new(ByteStream::new(capacity))),
                "TCPReceiver",
            ),
        }
    }

    pub fn execute(&mut self, step: &dyn TestStep<TCPReceiver>) {
        self.harness.execute(step);
    }

    pub fn skipped(&self) -> bool {
        self.harness.skipped()
    }
}

// ---------------------------------------------------------------------------
// receiver-specific expectations and actions
// ---------------------------------------------------------------------------

fn expect_message_part(
    name: &str,
    expected: impl std::fmt::Display,
    actual: impl std::fmt::Display,
) -> TestFailure {
    expectation(format!(
        "should have had {name} = {expected}, but instead it was {actual}"
    ))
}

/// `ExpectWindow { 4000 }` in the C++ tests.
pub struct ExpectWindow(pub u16);

impl TestStep<TCPReceiver> for ExpectWindow {
    fn obj(&self) -> &'static str {
        "TCPReceiver"
    }
    fn color(&self) -> i32 {
        GREEN
    }
    fn text(&self) -> String {
        format!("TCPReceiver expectation: window_size = {}", self.0)
    }
    fn execute(&self, sr: &mut TCPReceiver) -> Result<(), TestFailure> {
        let actual = sr.send().window_size;
        if actual != self.0 {
            return Err(expect_message_part("window_size", self.0, actual));
        }
        Ok(())
    }
}

/// `ExpectAckno { Wrap32 { 1 } }` or `ExpectAckno { optional<Wrap32> {} }`.
pub struct ExpectAckno(pub Option<Wrap32>);

impl ExpectAckno {
    pub fn none() -> ExpectAckno {
        ExpectAckno(None)
    }
}

impl TestStep<TCPReceiver> for ExpectAckno {
    fn obj(&self) -> &'static str {
        "TCPReceiver"
    }
    fn color(&self) -> i32 {
        GREEN
    }
    fn text(&self) -> String {
        format!(
            "TCPReceiver expectation: ackno = {}",
            test_display_opt(&self.0)
        )
    }
    fn execute(&self, sr: &mut TCPReceiver) -> Result<(), TestFailure> {
        let actual = sr.send().ackno;
        if actual != self.0 {
            return Err(expect_message_part(
                "ackno",
                test_display_opt(&self.0),
                test_display_opt(&actual),
            ));
        }
        Ok(())
    }
}

fn test_display_opt(v: &Option<Wrap32>) -> String {
    match v {
        Some(w) => format!("Some(Wrap32<{}>)", w.raw_value()),
        None => "None".to_string(),
    }
}

/// `ExpectReset { true }` in the C++ tests.
pub struct ExpectReset(pub bool);

impl TestStep<TCPReceiver> for ExpectReset {
    fn obj(&self) -> &'static str {
        "TCPReceiver"
    }
    fn color(&self) -> i32 {
        GREEN
    }
    fn text(&self) -> String {
        format!("TCPReceiver expectation: RST = {}", self.0)
    }
    fn execute(&self, sr: &mut TCPReceiver) -> Result<(), TestFailure> {
        let actual = sr.send().RST;
        if actual != self.0 {
            return Err(expect_message_part("RST", self.0, actual));
        }
        Ok(())
    }
}

/// `ExpectAcknoBetween { isn, checkpoint, min, max }`.
pub struct ExpectAcknoBetween {
    isn: Wrap32,
    checkpoint: u64,
    min: u64,
    max: u64,
}

impl ExpectAcknoBetween {
    pub fn new(isn: Wrap32, checkpoint: u64, min: u64, max: u64) -> ExpectAcknoBetween {
        ExpectAcknoBetween {
            isn,
            checkpoint,
            min,
            max,
        }
    }
}

impl TestStep<TCPReceiver> for ExpectAcknoBetween {
    fn obj(&self) -> &'static str {
        "TCPReceiver"
    }
    fn color(&self) -> i32 {
        GREEN
    }
    fn text(&self) -> String {
        format!(
            "TCPReceiver expectation: ackno unwraps to between {} and {}",
            self.min, self.max
        )
    }
    fn execute(&self, sr: &mut TCPReceiver) -> Result<(), TestFailure> {
        let ackno: Option<Wrap32> = sr.send().ackno;
        let Some(ackno) = ackno else {
            return Err(expectation("ackno did not have value"));
        };
        let ackno_absolute = ackno.unwrap(self.isn, self.checkpoint);
        if ackno_absolute < self.min || ackno_absolute > self.max {
            return Err(expectation("ackno outside expected range"));
        }
        Ok(())
    }
}

/// `HasAckno { true }` in the C++ tests.
pub struct HasAckno(pub bool);

impl TestStep<TCPReceiver> for HasAckno {
    fn obj(&self) -> &'static str {
        "TCPReceiver"
    }
    fn color(&self) -> i32 {
        GREEN
    }
    fn text(&self) -> String {
        format!("TCPReceiver expectation: ackno.has_value() = {}", self.0)
    }
    fn execute(&self, sr: &mut TCPReceiver) -> Result<(), TestFailure> {
        let actual = sr.send().ackno.is_some();
        if actual != self.0 {
            return Err(expect_message_part("ackno.has_value()", self.0, actual));
        }
        Ok(())
    }
}

/// `SegmentArrives {}.with_syn().with_seqno( 0 )` in the C++ tests: delivers
/// a TCPSenderMessage to the receiver, then checks that the receiver's
/// `send()` produces an ackno (unless `.without_ackno()` was specified).
pub struct SegmentArrives {
    msg: TCPSenderMessage,
    ackno_expected: bool,
}

impl SegmentArrives {
    pub fn new() -> SegmentArrives {
        SegmentArrives {
            msg: TCPSenderMessage::default(),
            ackno_expected: true,
        }
    }

    pub fn with_syn(mut self) -> SegmentArrives {
        self.msg.SYN = true;
        self
    }

    pub fn with_fin(mut self) -> SegmentArrives {
        self.msg.FIN = true;
        self
    }

    pub fn with_rst(mut self) -> SegmentArrives {
        self.msg.RST = true;
        self
    }

    pub fn with_seqno(mut self, seqno: impl Into<Wrap32>) -> SegmentArrives {
        self.msg.seqno = seqno.into();
        self
    }

    pub fn with_data(mut self, data: impl Into<Vec<u8>>) -> SegmentArrives {
        self.msg.payload = data.into();
        self
    }

    pub fn without_ackno(mut self) -> SegmentArrives {
        self.ackno_expected = false;
        self
    }
}

impl Default for SegmentArrives {
    fn default() -> SegmentArrives {
        SegmentArrives::new()
    }
}

impl TestStep<TCPReceiver> for SegmentArrives {
    fn obj(&self) -> &'static str {
        "TCPReceiver"
    }
    fn color(&self) -> i32 {
        BLUE
    }
    fn text(&self) -> String {
        let mut out = format!(
            "TCPReceiver action: receive message: {}",
            sender_message_to_string(&self.msg)
        );
        if self.ackno_expected {
            out.push_str(" with ackno expected");
        } else {
            out.push_str(" with ackno not expected");
        }
        out
    }
    fn execute(&self, sr: &mut TCPReceiver) -> Result<(), TestFailure> {
        sr.receive(self.msg.clone());
        // then check that an ackno is (or is not) expected
        let actual = sr.send().ackno.is_some();
        if actual != self.ackno_expected {
            return Err(expect_message_part(
                "ackno.has_value()",
                self.ackno_expected,
                actual,
            ));
        }
        Ok(())
    }
}
