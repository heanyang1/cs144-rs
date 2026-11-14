//! ★★ CHECKPOINT 6: THIS IS THE FILE YOU IMPLEMENT ★★
//!
//! The Rust port of `src/router.{hh,cc}`.

use std::sync::{Arc, Mutex};

use crate::debug;
use crate::network_interface::NetworkInterface;
use crate::util::socket::Address;

/// A router that has multiple network interfaces and performs
/// longest-prefix-match routing between them.
pub struct Router {
    // The router's collection of network interfaces
    interfaces: Vec<Arc<Mutex<NetworkInterface>>>,
    // ▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼▼
    //
    //   Please add any additional state to the Router here (e.g. the
    //   routing table)...
    //
    // ▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲
}

impl Router {
    pub fn new() -> Router {
        Router {
            interfaces: Vec::new(),
        }
    }

    /// Add an interface to the router.
    ///
    /// Returns the index of the interface after it has been added.
    pub fn add_interface(&mut self, interface: Arc<Mutex<NetworkInterface>>) -> usize {
        self.interfaces.push(interface);
        self.interfaces.len() - 1
    }

    /// Access an interface by index.
    pub fn interface(&self, n: usize) -> Arc<Mutex<NetworkInterface>> {
        self.interfaces[n].clone()
    }

    /// Add a route (a forwarding rule).
    ///
    /// * `route_prefix` - The "up-to-32-bit" IPv4 address prefix to match the
    ///   datagram's destination address against.
    /// * `prefix_length` - For this route to be applicable, how many
    ///   high-order (most-significant) bits of `route_prefix` will need to
    ///   match the corresponding bits of the datagram's destination address?
    /// * `next_hop` - The IP address of the next hop. Will be `None` if the
    ///   network is directly attached to the router (in which case, the next
    ///   hop address should be the datagram's final destination).
    /// * `interface_num` - The index of the interface to send the datagram
    ///   out on.
    pub fn add_route(
        &mut self,
        route_prefix: u32,
        prefix_length: u8,
        next_hop: Option<Address>,
        interface_num: usize,
    ) {
        eprintln!(
            "DEBUG: adding route {}/{}/{} => {} on interface {}",
            Address::from_ipv4_numeric(route_prefix).ip(),
            prefix_length,
            String::new(),
            match &next_hop {
                Some(nh) => nh.ip().to_string(),
                None => "(direct)".to_string(),
            },
            interface_num
        );
        debug!("unimplemented add_route() called");
        // ★ Your code here.
    }

    /// Go through all the interfaces, and route every incoming datagram to
    /// its proper outgoing interface.
    pub fn route(&mut self) {
        debug!("unimplemented route() called");
        // ★ Your code here.
    }
}

impl Default for Router {
    fn default() -> Router {
        Router::new()
    }
}
