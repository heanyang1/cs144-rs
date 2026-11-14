//! ★★ CHECKPOINT 5: THIS IS THE FILE YOU IMPLEMENT ★★
//!
//! The Rust port of `src/network_interface.{hh,cc}`.

#![allow(unused_imports)] // (provided: the types you will most likely need)

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use crate::debug;
use crate::util::arp_message::ARPMessage;
use crate::util::ethernet::{EthernetAddress, EthernetFrame};
use crate::util::ipv4::InternetDatagram;
use crate::util::socket::Address;

// ▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼
//
//   If you need additional helper types (e.g. for ARP state), add them
//   here or in this file...
//
// ▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲

/// A "network interface" that connects IP (the internet layer, or network
/// layer) with Ethernet (the network access layer, or link layer).
///
/// This module is the lowest layer of a TCP/IP stack (connecting IP with the
/// lower-layer network protocol, e.g. Ethernet). But the same module is also
/// used repeatedly as part of a router: a router generally has many network
/// interfaces, and the router's job is to route Internet datagrams between
/// the different interfaces.
///
/// The network interface translates datagrams (coming from the "customer,"
/// e.g. a TCP/IP stack or router) into Ethernet frames. To fill in the
/// Ethernet destination address, it looks up the Ethernet address of the next
/// IP hop of each datagram, making requests with the Address Resolution
/// Protocol (RFC 826). In the opposite direction, the network interface
/// accepts Ethernet frames, checks if they are intended for it, and if so,
/// processes the payload depending on its type. If it's an IPv4 datagram,
/// the network interface passes it up the stack. If it's an ARP request or
/// reply, the network interface processes the frame and learns or replies as
/// necessary.
pub struct NetworkInterface {
    // Human-readable name of the interface
    name: String,

    // The physical output port
    port: Arc<dyn OutputPort>,

    // Ethernet (what ARP calls "hardware") address of the interface
    ethernet_address: EthernetAddress,

    // IP (internet-layer) address of the interface
    ip_address: Address,

    // Datagrams that have been received
    datagrams_received: VecDeque<InternetDatagram>,
    // ▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼
    //
    //   Please add any additional state to the NetworkInterface here...
    //
    // ▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲
}

/// An abstraction for the physical output port where the NetworkInterface
/// sends Ethernet frames.
pub trait OutputPort: Send + Sync {
    fn transmit(&self, sender: &NetworkInterface, frame: &EthernetFrame);
}

impl NetworkInterface {
    /// Construct a network interface with given Ethernet (network-access-layer)
    /// and IP (internet-layer) addresses.
    pub fn new(
        name: &str,
        port: Arc<dyn OutputPort>,
        ethernet_address: EthernetAddress,
        ip_address: Address,
    ) -> NetworkInterface {
        eprintln!(
            "DEBUG: Network interface has Ethernet address {} and IP address {}",
            crate::util::ethernet::ethernet_address_to_string(&ethernet_address),
            ip_address.ip()
        );
        NetworkInterface {
            name: name.to_string(),
            port,
            ethernet_address,
            ip_address,
            datagrams_received: VecDeque::new(),
        }
    }

    /// Sends an Internet datagram, encapsulated in an Ethernet frame (if it
    /// knows the Ethernet destination address). Will need to use ARP to look
    /// up the Ethernet destination address for the next hop. Sending is
    /// accomplished by calling `transmit()` on the output port.
    ///
    /// `next_hop` is the IP address of the interface to send it to (typically
    /// a router or default gateway, but may also be another host if directly
    /// connected to the same network as the destination).
    pub fn send_datagram(&mut self, dgram: InternetDatagram, next_hop: &Address) {
        debug!("unimplemented send_datagram called");
        let _ = (dgram, next_hop);
        // ★ Your code here.
    }

    /// Receives an Ethernet frame and responds appropriately.
    /// If type is IPv4, pushes the datagram to the `datagrams_received` queue.
    /// If type is ARP request, learn a mapping from the "sender" fields, and
    /// send an ARP reply.
    /// If type is ARP reply, learn a mapping from the "sender" fields.
    pub fn recv_frame(&mut self, frame: EthernetFrame) {
        debug!("unimplemented recv_frame called");
        let _ = frame;
        // ★ Your code here.
    }

    /// Called periodically when time elapses.
    pub fn tick(&mut self, ms_since_last_tick: u64) {
        debug!("unimplemented tick({}) called", ms_since_last_tick);
        // ★ Your code here.
    }

    // Accessors
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn output(&self) -> &Arc<dyn OutputPort> {
        &self.port
    }

    pub fn datagrams_received(&mut self) -> &mut VecDeque<InternetDatagram> {
        &mut self.datagrams_received
    }

    /// The interface's Ethernet address (useful for composing frames).
    pub fn ethernet_address(&self) -> &EthernetAddress {
        &self.ethernet_address
    }

    /// The interface's IP address (useful for composing ARP messages).
    pub fn ip_address(&self) -> &Address {
        &self.ip_address
    }

    /// Send an Ethernet frame out of the output port.
    pub fn transmit(&self, frame: EthernetFrame) {
        self.port.transmit(self, &frame);
    }

    /// Parse an ARP message (helper the tests also use).
    pub fn parse_arp(data: &[u8]) -> Option<ARPMessage> {
        let mut arp = ARPMessage::default();
        if crate::util::parser::parse(&mut arp, data) {
            Some(arp)
        } else {
            None
        }
    }
}
