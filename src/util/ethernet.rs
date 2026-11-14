//! Ethernet frames (port of `util/ethernet_header.{hh,cc}` and
//! `util/ethernet_frame.hh`).

use crate::util::parser::{Parser, Serializable, Serializer};

/// Helper type for an Ethernet address (an array of six bytes).
pub type EthernetAddress = [u8; 6];

/// Ethernet broadcast address (ff:ff:ff:ff:ff:ff).
pub const ETHERNET_BROADCAST: EthernetAddress = [0xff; 6];

/// Ethernet frame header.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EthernetHeader {
    pub dst: EthernetAddress,
    pub src: EthernetAddress,
    pub type_: u16,
}

impl EthernetHeader {
    /// Ethernet header length in bytes.
    pub const LENGTH: u8 = 14;
    /// Type number for IPv4.
    pub const TYPE_IPv4: u16 = 0x800;
    /// Type number for ARP.
    pub const TYPE_ARP: u16 = 0x806;

    /// A header in human-readable format.
    pub fn to_string(&self) -> String {
        let type_str = match self.type_ {
            Self::TYPE_IPv4 => "IPv4".to_string(),
            Self::TYPE_ARP => "ARP".to_string(),
            other => format!("[unknown type {other:x}!]"),
        };
        format!(
            "dst={} src={} type={}",
            ethernet_address_to_string(&self.dst),
            ethernet_address_to_string(&self.src),
            type_str
        )
    }
}

/// Printable representation of an [`EthernetAddress`].
pub fn ethernet_address_to_string(address: &EthernetAddress) -> String {
    address.map(|b| format!("{b:02x}")).join(":")
}

impl Serializable for EthernetHeader {
    fn parse(&mut self, parser: &mut Parser) {
        // read destination address
        for b in self.dst.iter_mut() {
            *b = parser.integer();
        }
        // read source address
        for b in self.src.iter_mut() {
            *b = parser.integer();
        }
        // read frame type (e.g. IPv4, ARP, or something else)
        self.type_ = parser.integer();
    }

    fn serialize(&self, serializer: &mut Serializer) {
        // write destination address
        for b in &self.dst {
            serializer.integer(*b);
        }
        // write source address
        for b in &self.src {
            serializer.integer(*b);
        }
        // write frame type (e.g. IPv4, ARP, or something else)
        serializer.integer(self.type_);
    }
}

/// An Ethernet frame: header plus payload.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EthernetFrame {
    pub header: EthernetHeader,
    pub payload: Vec<u8>,
}

impl Serializable for EthernetFrame {
    fn parse(&mut self, parser: &mut Parser) {
        self.header.parse(parser);
        self.payload = parser.all_remaining();
    }

    fn serialize(&self, serializer: &mut Serializer) {
        self.header.serialize(serializer);
        serializer.buffer(&self.payload);
    }
}
