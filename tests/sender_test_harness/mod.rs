//! Port of `tests/sender_test_harness.hh`: the harness for testing a
//! `TCPSender`, plus the sender-specific steps.
//!
//! The harness owns a `SenderAndOutput` (a TCPSender plus the queue of
//! messages it transmits). All steps execute against that pair.

#![allow(dead_code)]

use std::collections::VecDeque;
use std::fmt::Write as _;

use imp::byte_stream::{ByteStream, Writer as _};
use imp::tcp_sender::TCPSender;
use imp::util::helpers::{pretty_print, pretty_print_max};
use imp::util::tcp_config::TCPConfig;
use imp::util::tcp_messages::{TCPReceiverMessage, TCPSenderMessage};
use imp::wrapping_integers::Wrap32;

use crate::common::{
    expectation, sender_message_to_string, TestFailure, TestHarness, TestStep, BLUE, GREEN,
};

pub const DEFAULT_TEST_WINDOW: u16 = 137;

/// A TCPSender paired with the queue of messages it transmits.
pub struct SenderAndOutput {
    pub sender: TCPSender,
    pub output: VecDeque<TCPSenderMessage>,
}

/// The `transmit` function: append the message to the output queue.
pub fn make_transmit(output: &mut VecDeque<TCPSenderMessage>) -> impl FnMut(TCPSenderMessage) + '_ {
    move |x: TCPSenderMessage| output.push_back(x)
}

impl SenderAndOutput {
    /// Pop (and return) the next transmitted message; fail if none.
    pub fn expect_message(&mut self) -> Result<TCPSenderMessage, TestFailure> {
        match self.output.pop_front() {
            Some(m) => Ok(m),
            None => Err(expectation("should have sent a message")),
        }
    }
}

/// Harness for testing a `TCPSender` (port of `TCPSenderTestHarness`).
pub struct TCPSenderTestHarness {
    harness: TestHarness<SenderAndOutput>,
}

impl TCPSenderTestHarness {
    pub fn new(test_name: &str, config: TCPConfig) -> TCPSenderTestHarness {
        TCPSenderTestHarness {
            harness: TestHarness::new(
                test_name,
                &format!(
                    "initial_RTO_ms={} and ISN=Wrap32<{}>",
                    config.rt_timeout,
                    config.isn.raw_value()
                ),
                SenderAndOutput {
                    sender: TCPSender::new(
                        ByteStream::new(config.send_capacity),
                        config.isn,
                        config.rt_timeout as u64,
                    ),
                    output: VecDeque::new(),
                },
                "SenderAndOutput",
            ),
        }
    }

    pub fn execute(&mut self, step: &dyn TestStep<SenderAndOutput>) {
        self.harness.execute(step);
    }

    pub fn skipped(&self) -> bool {
        self.harness.skipped()
    }
}

// ---------------------------------------------------------------------------
// helpers for expectation messages
// ---------------------------------------------------------------------------

fn bool_str(v: bool) -> &'static str {
    if v {
        "true"
    } else {
        "false"
    }
}

// ---------------------------------------------------------------------------
// expectations about the sender itself
// ---------------------------------------------------------------------------

/// `ExpectSeqno { isn + 1 }` in the C++ tests.
pub struct ExpectSeqno(pub Wrap32);

impl TestStep<SenderAndOutput> for ExpectSeqno {
    fn obj(&self) -> &'static str {
        "TCPSender"
    }
    fn color(&self) -> i32 {
        GREEN
    }
    fn text(&self) -> String {
        format!(
            "TCPSender expectation: make_empty_message().seqno = Wrap32<{}>",
            self.0.raw_value()
        )
    }
    fn execute(&self, so: &mut SenderAndOutput) -> Result<(), TestFailure> {
        let seg = so.sender.make_empty_message();
        if seg.sequence_length() != 0 {
            return Err(expectation(
                "make_empty_message() returned non-empty message",
            ));
        }
        if seg.seqno != self.0 {
            return Err(expectation(format!(
                "should have had make_empty_message().seqno = Wrap32<{}>, but instead it was Wrap32<{}>",
                self.0.raw_value(),
                seg.seqno.raw_value()
            )));
        }
        Ok(())
    }
}

/// `ExpectReset { false }` in the C++ tests.
pub struct ExpectReset(pub bool);

impl TestStep<SenderAndOutput> for ExpectReset {
    fn obj(&self) -> &'static str {
        "TCPSender"
    }
    fn color(&self) -> i32 {
        GREEN
    }
    fn text(&self) -> String {
        format!(
            "TCPSender expectation: make_empty_message().RST = {}",
            bool_str(self.0)
        )
    }
    fn execute(&self, so: &mut SenderAndOutput) -> Result<(), TestFailure> {
        let actual = so.sender.make_empty_message().RST;
        if actual != self.0 {
            return Err(expectation(format!(
                "should have had make_empty_message().RST = {}, but instead it was {}",
                bool_str(self.0),
                bool_str(actual)
            )));
        }
        Ok(())
    }
}

/// `ExpectSeqnosInFlight { 1 }` in the C++ tests.
pub struct ExpectSeqnosInFlight(pub u64);

impl TestStep<SenderAndOutput> for ExpectSeqnosInFlight {
    fn obj(&self) -> &'static str {
        "TCPSender"
    }
    fn color(&self) -> i32 {
        GREEN
    }
    fn text(&self) -> String {
        format!(
            "TCPSender expectation: sequence_numbers_in_flight = {}",
            self.0
        )
    }
    fn execute(&self, so: &mut SenderAndOutput) -> Result<(), TestFailure> {
        let actual = so.sender.sequence_numbers_in_flight();
        if actual != self.0 {
            return Err(expectation(format!(
                "should have had sequence_numbers_in_flight = {}, but instead it was {}",
                self.0, actual
            )));
        }
        Ok(())
    }
}

/// `ExpectConsecutiveRetransmissions { 1 }` in the C++ tests.
pub struct ExpectConsecutiveRetransmissions(pub u64);

impl TestStep<SenderAndOutput> for ExpectConsecutiveRetransmissions {
    fn obj(&self) -> &'static str {
        "TCPSender"
    }
    fn color(&self) -> i32 {
        GREEN
    }
    fn text(&self) -> String {
        format!(
            "TCPSender expectation: consecutive_retransmissions = {}",
            self.0
        )
    }
    fn execute(&self, so: &mut SenderAndOutput) -> Result<(), TestFailure> {
        let actual = so.sender.consecutive_retransmissions();
        if actual != self.0 {
            return Err(expectation(format!(
                "should have had consecutive_retransmissions = {}, but instead it was {}",
                self.0, actual
            )));
        }
        Ok(())
    }
}

/// `ExpectNoSegment {}` in the C++ tests.
pub struct ExpectNoSegment;

impl TestStep<SenderAndOutput> for ExpectNoSegment {
    fn obj(&self) -> &'static str {
        "TCPSender"
    }
    fn color(&self) -> i32 {
        GREEN
    }
    fn text(&self) -> String {
        "TCPSender expectation: nothing to send".to_string()
    }
    fn execute(&self, so: &mut SenderAndOutput) -> Result<(), TestFailure> {
        if let Some(front) = so.output.front() {
            return Err(expectation(format!(
                "sent unexpected message: {}",
                sender_message_to_string(front)
            )));
        }
        Ok(())
    }
}

/// `SetError {}` in the C++ tests (sets an error on the sender's input stream).
pub struct SetError;

impl TestStep<SenderAndOutput> for SetError {
    fn obj(&self) -> &'static str {
        "TCPSender"
    }
    fn color(&self) -> i32 {
        BLUE
    }
    fn text(&self) -> String {
        "TCPSender action: set_error".to_string()
    }
    fn execute(&self, so: &mut SenderAndOutput) -> Result<(), TestFailure> {
        so.sender.stream_mut().set_error();
        Ok(())
    }
}

/// `HasError { false }` in the C++ tests.
pub struct HasError(pub bool);

impl TestStep<SenderAndOutput> for HasError {
    fn obj(&self) -> &'static str {
        "TCPSender"
    }
    fn color(&self) -> i32 {
        GREEN
    }
    fn text(&self) -> String {
        format!("TCPSender expectation: has_error = {}", bool_str(self.0))
    }
    fn execute(&self, so: &mut SenderAndOutput) -> Result<(), TestFailure> {
        let actual = so.sender.stream().has_error();
        if actual != self.0 {
            return Err(expectation(format!(
                "should have had has_error = {}, but instead it was {}",
                bool_str(self.0),
                bool_str(actual)
            )));
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// actions
// ---------------------------------------------------------------------------

/// `Push { "ab" }` / `Push { "ab" }.with_close()` / `Push {}` in the C++
/// tests: writes to the input stream (and optionally closes it), then calls
/// `TCPSender::push`.
pub struct Push {
    data: Vec<u8>,
    close: bool,
}

impl Push {
    pub fn new(data: impl Into<Vec<u8>>) -> Push {
        Push {
            data: data.into(),
            close: false,
        }
    }

    pub fn with_close(mut self) -> Push {
        self.close = true;
        self
    }
}

impl TestStep<SenderAndOutput> for Push {
    fn obj(&self) -> &'static str {
        "TCPSender"
    }
    fn color(&self) -> i32 {
        BLUE
    }
    fn text(&self) -> String {
        if self.data.is_empty() && !self.close {
            "TCPSender action: push".to_string()
        } else if self.data.is_empty() && self.close {
            "TCPSender action: close stream, then push".to_string()
        } else {
            format!(
                "TCPSender action: push \"{}\" to stream{}, then push to TCPSender",
                pretty_print(&self.data),
                if self.close { ", close it" } else { "" }
            )
        }
    }
    fn execute(&self, so: &mut SenderAndOutput) -> Result<(), TestFailure> {
        if !self.data.is_empty() {
            so.sender.stream_mut().push(self.data.clone());
        }
        if self.close {
            imp::byte_stream::Writer::close(so.sender.stream_mut());
        }
        let mut transmit = make_transmit(&mut so.output);
        so.sender.push(&mut transmit);
        Ok(())
    }
}

/// `Close {}` in the C++ tests.
pub struct Close;

impl TestStep<SenderAndOutput> for Close {
    fn obj(&self) -> &'static str {
        "TCPSender"
    }
    fn color(&self) -> i32 {
        BLUE
    }
    fn text(&self) -> String {
        "TCPSender action: close stream, then push".to_string()
    }
    fn execute(&self, so: &mut SenderAndOutput) -> Result<(), TestFailure> {
        Push {
            data: Vec::new(),
            close: true,
        }
        .execute(so)
    }
}

/// `Tick { 100 }.with_max_retx_exceeded( false )` in the C++ tests.
pub struct Tick {
    ms: u64,
    max_retx_exceeded: Option<bool>,
}

impl Tick {
    pub fn new(ms: u64) -> Tick {
        Tick {
            ms,
            max_retx_exceeded: None,
        }
    }

    pub fn with_max_retx_exceeded(mut self, val: bool) -> Tick {
        self.max_retx_exceeded = Some(val);
        self
    }
}

impl TestStep<SenderAndOutput> for Tick {
    fn obj(&self) -> &'static str {
        "TCPSender"
    }
    fn color(&self) -> i32 {
        BLUE
    }
    fn text(&self) -> String {
        let mut out = format!("TCPSender action: {} ms pass", self.ms);
        if let Some(v) = self.max_retx_exceeded {
            out.push_str(if v {
                " (max # retransmissions exceeded)"
            } else {
                " (max # retransmissions not exceeded)"
            });
        }
        out
    }
    fn execute(&self, so: &mut SenderAndOutput) -> Result<(), TestFailure> {
        let mut transmit = make_transmit(&mut so.output);
        so.sender.tick(self.ms, &mut transmit);
        if let Some(expected) = self.max_retx_exceeded {
            let actual_exceeded =
                so.sender.consecutive_retransmissions() > TCPConfig::MAX_RETX_ATTEMPTS as u64;
            if expected != actual_exceeded {
                let mut desc = String::new();
                let _ = write!(
                    desc,
                    "after {} ms passed the TCP Sender reported\n\tconsecutive_retransmissions = {}\nbut it should have been\n\t{} {}\n",
                    self.ms,
                    so.sender.consecutive_retransmissions(),
                    if expected { "greater than" } else { "less than or equal to" },
                    TCPConfig::MAX_RETX_ATTEMPTS
                );
                return Err(expectation(desc));
            }
        }
        Ok(())
    }
}

/// `Receive { ... }` / `AckReceived { ackno }` in the C++ tests: delivers a
/// TCPReceiverMessage to the sender, then (by default) pushes.
pub struct Receive {
    msg: TCPReceiverMessage,
    push: bool,
}

impl Receive {
    pub fn new(msg: TCPReceiverMessage) -> Receive {
        Receive { msg, push: true }
    }

    pub fn with_win(mut self, win: u16) -> Receive {
        self.msg.window_size = win;
        self
    }

    pub fn without_push(mut self) -> Receive {
        self.push = false;
        self
    }
}

/// `AckReceived { Wrap32 { isn + 1 } }` in the C++ tests.
#[derive(Clone)]
pub struct AckReceived(pub Wrap32);

impl AckReceived {
    pub fn with_win(self, win: u16) -> Receive {
        let mut msg = TCPReceiverMessage {
            ackno: Some(self.0),
            window_size: DEFAULT_TEST_WINDOW,
            RST: false,
        };
        msg.window_size = win;
        Receive::new(msg)
    }
}

impl From<AckReceived> for Receive {
    fn from(a: AckReceived) -> Receive {
        Receive::new(TCPReceiverMessage {
            ackno: Some(a.0),
            window_size: DEFAULT_TEST_WINDOW,
            RST: false,
        })
    }
}

impl AckReceived {
    /// `AckReceived { ackno }.without_push()` in the C++ tests.
    pub fn without_push(self) -> Receive {
        Receive::from(self).without_push()
    }
}

impl TestStep<SenderAndOutput> for AckReceived {
    fn obj(&self) -> &'static str {
        "TCPSender"
    }
    fn color(&self) -> i32 {
        BLUE
    }
    fn text(&self) -> String {
        let ackno_str = format!("Some(Wrap32<{}>)", self.0.raw_value());
        format!(
            "TCPSender action: receive(ack={}, win={}), then push",
            ackno_str, DEFAULT_TEST_WINDOW
        )
    }
    fn execute(&self, so: &mut SenderAndOutput) -> Result<(), TestFailure> {
        Receive::from(self.clone()).execute(so)
    }
}

impl TestStep<SenderAndOutput> for Receive {
    fn obj(&self) -> &'static str {
        "TCPSender"
    }
    fn color(&self) -> i32 {
        BLUE
    }
    fn text(&self) -> String {
        let ackno_str = match &self.msg.ackno {
            Some(w) => format!("Some(Wrap32<{}>)", w.raw_value()),
            None => "None".to_string(),
        };
        let mut out = format!(
            "TCPSender action: receive(ack={}, win={})",
            ackno_str, self.msg.window_size
        );
        if self.push {
            out.push_str(", then push");
        }
        out
    }
    fn execute(&self, so: &mut SenderAndOutput) -> Result<(), TestFailure> {
        so.sender.receive(self.msg.clone());
        if self.push {
            let mut transmit = make_transmit(&mut so.output);
            so.sender.push(&mut transmit);
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// ExpectMessage
// ---------------------------------------------------------------------------

fn message_expectation_violation(
    msg: &TCPSenderMessage,
    property_name: &str,
    expected: impl std::fmt::Display,
    actual: impl std::fmt::Display,
) -> TestFailure {
    expectation(format!(
        "sent a message {} that should have had {} = {}, but instead it was {}",
        sender_message_to_string(msg),
        property_name,
        expected,
        actual
    ))
}

/// `ExpectMessage {}.with_no_flags().with_syn( true ).with_payload_size( 0 ).with_seqno( isn )`
/// in the C++ tests.
pub struct ExpectMessage {
    syn: Option<bool>,
    fin: Option<bool>,
    rst: Option<bool>,
    seqno: Option<Wrap32>,
    data: Option<Vec<u8>>,
    payload_size: Option<usize>,
}

impl ExpectMessage {
    pub fn new() -> ExpectMessage {
        ExpectMessage {
            syn: None,
            fin: None,
            rst: None,
            seqno: None,
            data: None,
            payload_size: None,
        }
    }

    pub fn with_syn(mut self, v: bool) -> ExpectMessage {
        self.syn = Some(v);
        self
    }

    pub fn with_fin(mut self, v: bool) -> ExpectMessage {
        self.fin = Some(v);
        self
    }

    pub fn with_rst(mut self, v: bool) -> ExpectMessage {
        self.rst = Some(v);
        self
    }

    pub fn with_no_flags(mut self) -> ExpectMessage {
        self.syn = Some(false);
        self.fin = Some(false);
        self.rst = Some(false);
        self
    }

    pub fn with_seqno(mut self, seqno: impl Into<Wrap32>) -> ExpectMessage {
        self.seqno = Some(seqno.into());
        self
    }

    pub fn with_payload_size(mut self, size: usize) -> ExpectMessage {
        self.payload_size = Some(size);
        self
    }

    pub fn with_data(mut self, data: impl Into<Vec<u8>>) -> ExpectMessage {
        self.data = Some(data.into());
        self
    }

    fn is_empty(&self) -> bool {
        self.syn.is_none()
            && self.fin.is_none()
            && self.rst.is_none()
            && self.seqno.is_none()
            && self.data.is_none()
            && self.payload_size.is_none()
    }

    fn message_description(&self) -> String {
        let mut o = String::new();
        if let Some(seqno) = &self.seqno {
            let _ = write!(o, " seqno=Wrap32<{}>", seqno.raw_value());
        }
        if let Some(syn) = &self.syn {
            o.push_str(if *syn { " +SYN" } else { " -SYN" });
        }
        if let Some(data) = &self.data {
            if data.len() <= 32 {
                let _ = write!(o, " payload=\"{}\"", pretty_print_max(data, 32));
            }
        }
        if self.data.is_none() || self.data.as_ref().unwrap().len() > 32 {
            if let Some(ps) = &self.payload_size {
                if *ps != 0 {
                    let _ = write!(o, " payload_len={ps}");
                } else {
                    o.push_str(" (no payload)");
                }
            }
            if let Some(data) = &self.data {
                let _ = write!(o, " payload=\"{}\"", pretty_print_max(data, 32));
            }
        }
        if let Some(fin) = &self.fin {
            o.push_str(if *fin { " +FIN" } else { " -FIN" });
        }
        if let Some(rst) = &self.rst {
            o.push_str(if *rst { " +RST" } else { " -RST" });
        }
        o
    }
}

impl Default for ExpectMessage {
    fn default() -> ExpectMessage {
        ExpectMessage::new()
    }
}

impl TestStep<SenderAndOutput> for ExpectMessage {
    fn obj(&self) -> &'static str {
        "TCPSender"
    }
    fn color(&self) -> i32 {
        GREEN
    }
    fn text(&self) -> String {
        if self.is_empty() {
            "TCPSender expectation: message sent".to_string()
        } else {
            format!(
                "TCPSender expectation: message sent with{}",
                self.message_description()
            )
        }
    }
    fn execute(&self, so: &mut SenderAndOutput) -> Result<(), TestFailure> {
        if let (Some(ps), Some(d)) = (self.payload_size, &self.data) {
            if ps != d.len() {
                panic!("inconsistent test: invalid ExpectMessage");
            }
        }

        let seg = so.expect_message()?;

        if seg.payload.len() > TCPConfig::MAX_PAYLOAD_SIZE {
            return Err(expectation(format!(
                "sent a message with a {}-byte payload, which is longer than the maximum ({})",
                seg.payload.len(),
                TCPConfig::MAX_PAYLOAD_SIZE
            )));
        }
        if let Some(syn) = self.syn {
            if seg.SYN != syn {
                return Err(message_expectation_violation(
                    &seg,
                    "SYN flag",
                    bool_str(syn),
                    bool_str(seg.SYN),
                ));
            }
        }
        if let Some(fin) = self.fin {
            if seg.FIN != fin {
                return Err(message_expectation_violation(
                    &seg,
                    "FIN flag",
                    bool_str(fin),
                    bool_str(seg.FIN),
                ));
            }
        }
        if let Some(rst) = self.rst {
            if seg.RST != rst {
                return Err(message_expectation_violation(
                    &seg,
                    "RST flag",
                    bool_str(rst),
                    bool_str(seg.RST),
                ));
            }
        }
        if let Some(seqno) = &self.seqno {
            if seg.seqno != *seqno {
                return Err(message_expectation_violation(
                    &seg,
                    "sequence number",
                    format!("Wrap32<{}>", seqno.raw_value()),
                    format!("Wrap32<{}>", seg.seqno.raw_value()),
                ));
            }
        }
        if let Some(ps) = self.payload_size {
            if seg.payload.len() != ps {
                return Err(message_expectation_violation(
                    &seg,
                    "payload size",
                    ps,
                    seg.payload.len(),
                ));
            }
        }
        if let Some(data) = &self.data {
            if seg.payload != *data {
                return Err(message_expectation_violation(
                    &seg,
                    "payload",
                    format!("\"{}\"", pretty_print_max(data, 32)),
                    format!("\"{}\"", pretty_print_max(&seg.payload, 32)),
                ));
            }
        }
        Ok(())
    }
}
