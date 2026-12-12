//! Port of `tests/byte_stream_test_harness.hh`: the harness and the
//! vocabulary of actions/expectations used to test a `ByteStream`.

#![allow(dead_code)]

use imp::byte_stream::{ByteStream, Reader, Writer};
use imp::byte_stream_helpers::read;

use crate::common::{expectation, pretty_print, TestFailure, TestHarness, TestStep, BLUE, GREEN};

/// Harness for testing a `ByteStream` (port of `ByteStreamTestHarness`).
pub struct ByteStreamTestHarness {
    harness: TestHarness<ByteStream>,
}

impl ByteStreamTestHarness {
    pub fn new(test_name: &str, capacity: usize) -> ByteStreamTestHarness {
        ByteStreamTestHarness {
            harness: TestHarness::new(
                test_name,
                &format!("capacity={capacity}"),
                ByteStream::new(capacity),
                "ByteStream",
            ),
        }
    }

    pub fn execute(&mut self, step: &dyn TestStep<ByteStream>) {
        self.harness.execute(step);
    }

    pub fn peek_size(&self) -> usize {
        Reader::peek(self.harness.object()).len()
    }

    pub fn skipped(&self) -> bool {
        self.harness.skipped()
    }
}

// ---------------------------------------------------------------------------
// helpers for the expectation messages (port of ExpectNumber/ExpectBool)
// ---------------------------------------------------------------------------

fn expect_bool(name: &'static str, expected: bool, actual: bool) -> Result<(), TestFailure> {
    if actual != expected {
        Err(expectation(format!(
            "should have had {name} = {expected}, but instead it was {actual}"
        )))
    } else {
        Ok(())
    }
}

fn expect_num<T: PartialEq + std::fmt::Display>(
    name: &'static str,
    expected: T,
    actual: T,
) -> Result<(), TestFailure> {
    if actual != expected {
        Err(expectation(format!(
            "should have had {name} = {expected}, but instead it was {actual}"
        )))
    } else {
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// actions
// ---------------------------------------------------------------------------

/// Push data to the stream (`Push { "cat" }` in the C++ tests).
pub struct Push {
    data: Vec<u8>,
}

impl Push {
    pub fn new(data: impl Into<Vec<u8>>) -> Push {
        Push { data: data.into() }
    }
}

impl TestStep<ByteStream> for Push {
    fn obj(&self) -> &'static str {
        "Writer"
    }
    fn color(&self) -> i32 {
        BLUE
    }
    fn text(&self) -> String {
        format!(
            "Writer action: push \"{}\" to the stream",
            pretty_print(&self.data)
        )
    }
    fn execute(&self, bs: &mut ByteStream) -> Result<(), TestFailure> {
        Writer::push(bs, self.data.clone());
        Ok(())
    }
}

/// Close the stream.
pub struct Close;

impl TestStep<ByteStream> for Close {
    fn obj(&self) -> &'static str {
        "Writer"
    }
    fn color(&self) -> i32 {
        BLUE
    }
    fn text(&self) -> String {
        "Writer action: close".to_string()
    }
    fn execute(&self, bs: &mut ByteStream) -> Result<(), TestFailure> {
        Writer::close(bs);
        Ok(())
    }
}

/// Signal that the stream suffered an error.
pub struct SetError;

impl TestStep<ByteStream> for SetError {
    fn obj(&self) -> &'static str {
        "ByteStream"
    }
    fn color(&self) -> i32 {
        BLUE
    }
    fn text(&self) -> String {
        "ByteStream action: set_error".to_string()
    }
    fn execute(&self, bs: &mut ByteStream) -> Result<(), TestFailure> {
        bs.set_error();
        Ok(())
    }
}

/// Remove `len` bytes from the buffer.
pub struct Pop(pub usize);

impl TestStep<ByteStream> for Pop {
    fn obj(&self) -> &'static str {
        "Reader"
    }
    fn color(&self) -> i32 {
        BLUE
    }
    fn text(&self) -> String {
        format!("Reader action: pop( {} )", self.0)
    }
    fn execute(&self, bs: &mut ByteStream) -> Result<(), TestFailure> {
        Reader::pop(bs, self.0);
        Ok(())
    }
}

/// Read (peek + pop via the provided `read()` helper) and check the result.
pub struct ReadAll {
    output: Vec<u8>,
}

impl ReadAll {
    pub fn new(output: impl Into<Vec<u8>>) -> ReadAll {
        ReadAll {
            output: output.into(),
        }
    }
}

impl TestStep<ByteStream> for ReadAll {
    fn obj(&self) -> &'static str {
        "Reader"
    }
    fn color(&self) -> i32 {
        BLUE
    }
    fn text(&self) -> String {
        if self.output.is_empty() {
            "Reader action: bytes_buffered() == 0 [buffer empty]".to_string()
        } else {
            format!(
                "Reader action: read \"{}\" and expect empty buffer after",
                pretty_print(&self.output)
            )
        }
    }
    fn execute(&self, bs: &mut ByteStream) -> Result<(), TestFailure> {
        let mut got = Vec::new();
        read(bs, self.output.len(), &mut got);
        if got != self.output {
            return Err(expectation(format!(
                "should have read \"{}\", but found \"{}\"",
                pretty_print(&self.output),
                pretty_print(&got)
            )));
        }
        BufferEmpty(true).execute(bs)
    }
}

// ---------------------------------------------------------------------------
// expectations
// ---------------------------------------------------------------------------

/// Peek at the buffer, popping a local copy, and check the full contents.
pub struct Peek {
    output: Vec<u8>,
}

impl Peek {
    pub fn new(output: impl Into<Vec<u8>>) -> Peek {
        Peek {
            output: output.into(),
        }
    }
}

impl TestStep<ByteStream> for Peek {
    fn obj(&self) -> &'static str {
        "Reader"
    }
    fn color(&self) -> i32 {
        GREEN
    }
    fn text(&self) -> String {
        format!(
            "Reader expectation: peeking (+popping) produces \"{}\"",
            pretty_print(&self.output)
        )
    }
    fn execute(&self, bs: &mut ByteStream) -> Result<(), TestFailure> {
        let mut local_copy = bs.clone();
        let mut got = Vec::new();

        loop {
            let bytes_buffered = Reader::bytes_buffered(&local_copy);
            if bytes_buffered == 0 {
                break;
            }
            let peeked = Reader::peek(&local_copy).to_vec();
            if peeked.is_empty() {
                return Err(expectation("peek() method returned empty string_view"));
            }
            got.extend_from_slice(&peeked);
            Reader::pop(&mut local_copy, peeked.len());
            let bytes_buffered_after = Reader::bytes_buffered(&local_copy);
            if bytes_buffered <= bytes_buffered_after {
                return Err(expectation("pop() method didn't decrease bytes_buffered()"));
            }
            if bytes_buffered - bytes_buffered_after != peeked.len() {
                return Err(expectation(format!(
                    "pop({}) call didn't decrease bytes_buffered() by the correct amount (it decreased by {})",
                    peeked.len(),
                    bytes_buffered - bytes_buffered_after
                )));
            }
        }

        if got != self.output {
            return Err(expectation(format!(
                "should have had \"{}\" in buffer, but found \"{}\"",
                pretty_print(&self.output),
                pretty_print(&got)
            )));
        }
        Ok(())
    }
}

/// Check exactly what the next call to `peek()` returns.
pub struct PeekOnce {
    output: Vec<u8>,
}

impl PeekOnce {
    pub fn new(output: impl Into<Vec<u8>>) -> PeekOnce {
        PeekOnce {
            output: output.into(),
        }
    }
}

impl TestStep<ByteStream> for PeekOnce {
    fn obj(&self) -> &'static str {
        "Reader"
    }
    fn color(&self) -> i32 {
        GREEN
    }
    fn text(&self) -> String {
        format!(
            "Reader expectation: peek() gives exactly \"{}\"",
            pretty_print(&self.output)
        )
    }
    fn execute(&self, bs: &mut ByteStream) -> Result<(), TestFailure> {
        let peeked = Reader::peek(bs);
        if peeked != self.output.as_slice() {
            return Err(expectation(format!(
                "peek() should have returned \"{}\", but instead returned \"{}\"",
                pretty_print(&self.output),
                pretty_print(peeked)
            )));
        }
        Ok(())
    }
}

pub struct IsClosed(pub bool);

impl TestStep<ByteStream> for IsClosed {
    fn obj(&self) -> &'static str {
        "Writer"
    }
    fn color(&self) -> i32 {
        GREEN
    }
    fn text(&self) -> String {
        format!("Writer expectation: is_closed = {}", self.0)
    }
    fn execute(&self, bs: &mut ByteStream) -> Result<(), TestFailure> {
        expect_bool("is_closed", self.0, Writer::is_closed(bs))
    }
}

pub struct IsFinished(pub bool);

impl TestStep<ByteStream> for IsFinished {
    fn obj(&self) -> &'static str {
        "Reader"
    }
    fn color(&self) -> i32 {
        GREEN
    }
    fn text(&self) -> String {
        format!("Reader expectation: is_finished = {}", self.0)
    }
    fn execute(&self, bs: &mut ByteStream) -> Result<(), TestFailure> {
        expect_bool("is_finished", self.0, Reader::is_finished(bs))
    }
}

pub struct HasError(pub bool);

impl TestStep<ByteStream> for HasError {
    fn obj(&self) -> &'static str {
        "ByteStream"
    }
    fn color(&self) -> i32 {
        GREEN
    }
    fn text(&self) -> String {
        format!("ByteStream expectation: has_error = {}", self.0)
    }
    fn execute(&self, bs: &mut ByteStream) -> Result<(), TestFailure> {
        expect_bool("has_error", self.0, bs.has_error())
    }
}

pub struct BufferEmpty(pub bool);

impl TestStep<ByteStream> for BufferEmpty {
    fn obj(&self) -> &'static str {
        "Reader"
    }
    fn color(&self) -> i32 {
        GREEN
    }
    fn text(&self) -> String {
        format!(
            "Reader expectation: bytes_buffered() == 0 [buffer empty] = {}",
            self.0
        )
    }
    fn execute(&self, bs: &mut ByteStream) -> Result<(), TestFailure> {
        expect_bool(
            "bytes_buffered() == 0 [buffer empty]",
            self.0,
            Reader::bytes_buffered(bs) == 0,
        )
    }
}

pub struct AvailableCapacity(pub usize);

impl TestStep<ByteStream> for AvailableCapacity {
    fn obj(&self) -> &'static str {
        "Writer"
    }
    fn color(&self) -> i32 {
        GREEN
    }
    fn text(&self) -> String {
        format!("Writer expectation: available_capacity = {}", self.0)
    }
    fn execute(&self, bs: &mut ByteStream) -> Result<(), TestFailure> {
        expect_num("available_capacity", self.0, Writer::available_capacity(bs))
    }
}

pub struct BytesPushed(pub u64);

impl TestStep<ByteStream> for BytesPushed {
    fn obj(&self) -> &'static str {
        "Writer"
    }
    fn color(&self) -> i32 {
        GREEN
    }
    fn text(&self) -> String {
        format!("Writer expectation: bytes_pushed = {}", self.0)
    }
    fn execute(&self, bs: &mut ByteStream) -> Result<(), TestFailure> {
        expect_num("bytes_pushed", self.0, Writer::bytes_pushed(bs))
    }
}

pub struct BytesPopped(pub u64);

impl TestStep<ByteStream> for BytesPopped {
    fn obj(&self) -> &'static str {
        "Reader"
    }
    fn color(&self) -> i32 {
        GREEN
    }
    fn text(&self) -> String {
        format!("Reader expectation: bytes_popped = {}", self.0)
    }
    fn execute(&self, bs: &mut ByteStream) -> Result<(), TestFailure> {
        expect_num("bytes_popped", self.0, Reader::bytes_popped(bs))
    }
}

pub struct BytesBuffered(pub usize);

impl TestStep<ByteStream> for BytesBuffered {
    fn obj(&self) -> &'static str {
        "Reader"
    }
    fn color(&self) -> i32 {
        GREEN
    }
    fn text(&self) -> String {
        format!("Reader expectation: bytes_buffered = {}", self.0)
    }
    fn execute(&self, bs: &mut ByteStream) -> Result<(), TestFailure> {
        expect_num("bytes_buffered", self.0, Reader::bytes_buffered(bs))
    }
}
