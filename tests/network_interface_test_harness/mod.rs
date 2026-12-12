//! Port of `tests/network_interface_test_harness.hh`.

#![allow(dead_code)]

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use imp::network_interface::{NetworkInterface, OutputPort};
use imp::util::ethernet::{ethernet_address_to_string, EthernetAddress, EthernetFrame};
use imp::util::helpers::{pretty_print, summary};
use imp::util::ipv4::InternetDatagram;
use imp::util::parser::serialize;
use imp::util::socket::Address;

use crate::common::{expectation, TestFailure, TestHarness, TestStep, BLUE, GREEN};

/// An output port that records every frame the interface transmits.
pub struct FramesOut {
    pub frames: Mutex<VecDeque<EthernetFrame>>,
}

impl FramesOut {
    pub fn new() -> Arc<FramesOut> {
        Arc::new(FramesOut {
            frames: Mutex::new(VecDeque::new()),
        })
    }

    /// Pop (and return) the next transmitted frame; fail if none.
    pub fn expect_frame(&self) -> Result<EthernetFrame, TestFailure> {
        match self.frames.lock().unwrap().pop_front() {
            Some(f) => Ok(f),
            None => Err(expectation("should have sent an Ethernet frame")),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.frames.lock().unwrap().is_empty()
    }
}

impl OutputPort for FramesOut {
    fn transmit(&self, _sender: &NetworkInterface, x: &EthernetFrame) {
        self.frames.lock().unwrap().push_back(x.clone());
    }
}

pub type InterfaceAndOutput = (NetworkInterface, Arc<FramesOut>);

/// Serialize two objects and compare their bytes (the C++ `equal()` helper).
pub fn equal<T: imp::util::parser::Serializable>(t1: &T, t2: &T) -> bool {
    let t1s = serialize(t1);
    let t2s = serialize(t2);
    t1s == t2s
}

/// Harness for testing a `NetworkInterface`.
pub struct NetworkInterfaceTestHarness {
    harness: TestHarness<InterfaceAndOutput>,
}

impl NetworkInterfaceTestHarness {
    pub fn new(
        test_name: &str,
        ethernet_address: EthernetAddress,
        ip_address: Address,
    ) -> NetworkInterfaceTestHarness {
        let output = FramesOut::new();
        let iface =
            NetworkInterface::new("test", output.clone(), ethernet_address, ip_address.clone());
        NetworkInterfaceTestHarness {
            harness: TestHarness::new(
                test_name,
                &format!(
                    "eth={}, ip={}",
                    ethernet_address_to_string(&ethernet_address),
                    ip_address.ip()
                ),
                (iface, output),
                "NetworkInterface",
            ),
        }
    }

    pub fn execute(&mut self, step: &dyn TestStep<InterfaceAndOutput>) {
        self.harness.execute(step);
    }

    pub fn skipped(&self) -> bool {
        self.harness.skipped()
    }
}

/// `SendDatagram { datagram, next_hop }` in the C++ tests.
pub struct SendDatagram {
    dgram: InternetDatagram,
    next_hop: Address,
}

impl SendDatagram {
    pub fn new(dgram: InternetDatagram, next_hop: Address) -> SendDatagram {
        SendDatagram { dgram, next_hop }
    }
}

impl TestStep<InterfaceAndOutput> for SendDatagram {
    fn obj(&self) -> &'static str {
        "NetworkInterface"
    }
    fn color(&self) -> i32 {
        BLUE
    }
    fn text(&self) -> String {
        format!(
            "NetworkInterface action: request to send datagram (to next hop {}): {} payload=\"{}\"",
            self.next_hop.ip(),
            self.dgram.header.to_string(),
            pretty_print(&self.dgram.payload)
        )
    }
    fn execute(&self, interface: &mut InterfaceAndOutput) -> Result<(), TestFailure> {
        interface
            .0
            .send_datagram(self.dgram.clone(), &self.next_hop);
        Ok(())
    }
}

/// `ReceiveFrame { frame }` / `ReceiveFrame { frame, expected }` in the C++
/// tests.
pub struct ReceiveFrame {
    frame: EthernetFrame,
    expected: Option<InternetDatagram>,
}

impl ReceiveFrame {
    pub fn new(frame: EthernetFrame) -> ReceiveFrame {
        ReceiveFrame {
            frame,
            expected: None,
        }
    }

    pub fn with_expected(frame: EthernetFrame, expected: InternetDatagram) -> ReceiveFrame {
        ReceiveFrame {
            frame,
            expected: Some(expected),
        }
    }
}

impl TestStep<InterfaceAndOutput> for ReceiveFrame {
    fn obj(&self) -> &'static str {
        "NetworkInterface"
    }
    fn color(&self) -> i32 {
        BLUE
    }
    fn text(&self) -> String {
        format!(
            "NetworkInterface action: receive frame ({})",
            summary(&self.frame)
        )
    }
    fn execute(&self, interface: &mut InterfaceAndOutput) -> Result<(), TestFailure> {
        interface.0.recv_frame(self.frame.clone());

        let inbound = interface.0.datagrams_received();

        if self.expected.is_none() {
            if inbound.is_empty() {
                return Ok(());
            }
            return Err(expectation(
                "an arriving Ethernet frame was passed up the stack as an Internet datagram, but was not \
                 expected to be (did destination address match our interface?)",
            ));
        }

        if inbound.is_empty() {
            return Err(expectation(
                "an arriving Ethernet frame was expected to be passed up the stack as an Internet \
                 datagram, but wasn't",
            ));
        }

        if !equal(inbound.front().unwrap(), self.expected.as_ref().unwrap()) {
            return Err(expectation(format!(
                "NetworkInterface::recv_frame() produced a different Internet datagram than was expected: \
                 actual={{{}}}",
                inbound.front().unwrap().header.to_string()
            )));
        }

        inbound.pop_front();
        Ok(())
    }
}

/// `ExpectFrame { frame }` in the C++ tests.
pub struct ExpectFrame {
    expected: EthernetFrame,
}

impl ExpectFrame {
    pub fn new(expected: EthernetFrame) -> ExpectFrame {
        ExpectFrame { expected }
    }
}

impl TestStep<InterfaceAndOutput> for ExpectFrame {
    fn obj(&self) -> &'static str {
        "NetworkInterface"
    }
    fn color(&self) -> i32 {
        GREEN
    }
    fn text(&self) -> String {
        format!(
            "NetworkInterface expectation: frame transmitted ({})",
            summary(&self.expected)
        )
    }
    fn execute(&self, interface: &mut InterfaceAndOutput) -> Result<(), TestFailure> {
        let frame = interface.1.expect_frame()?;
        if !equal(&frame, &self.expected) {
            return Err(expectation(format!(
                "NetworkInterface sent a different Ethernet frame than was expected: actual={}",
                summary(&frame)
            )));
        }
        Ok(())
    }
}

/// `ExpectNoFrame {}` in the C++ tests.
pub struct ExpectNoFrame;

impl TestStep<InterfaceAndOutput> for ExpectNoFrame {
    fn obj(&self) -> &'static str {
        "NetworkInterface"
    }
    fn color(&self) -> i32 {
        GREEN
    }
    fn text(&self) -> String {
        "NetworkInterface expectation: no frame transmitted".to_string()
    }
    fn execute(&self, interface: &mut InterfaceAndOutput) -> Result<(), TestFailure> {
        if !interface.1.is_empty() {
            return Err(expectation(
                "NetworkInterface sent an Ethernet frame although none was expected",
            ));
        }
        Ok(())
    }
}

/// `Tick { ms }` in the C++ tests.
pub struct Tick(pub u64);

impl TestStep<InterfaceAndOutput> for Tick {
    fn obj(&self) -> &'static str {
        "NetworkInterface"
    }
    fn color(&self) -> i32 {
        BLUE
    }
    fn text(&self) -> String {
        format!("NetworkInterface action: {} ms pass", self.0)
    }
    fn execute(&self, interface: &mut InterfaceAndOutput) -> Result<(), TestFailure> {
        interface.0.tick(self.0);
        Ok(())
    }
}
