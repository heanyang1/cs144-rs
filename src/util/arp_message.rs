//! ARP messages (port of `util/arp_message.{hh,cc}`).

use crate::util::ethernet::{ethernet_address_to_string, EthernetAddress, EthernetHeader};
use crate::util::ipv4::{ip_address_to_string, IPV4_ADDR_LEN};
use crate::util::parser::{Parser, Serializable, Serializer};

/// ARP message (RFC 826).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ARPMessage {
    /// Type of the link-layer protocol (generally Ethernet/Wi-Fi).
    pub hardware_type: u16,
    /// Type of the Internet-layer protocol (generally IPv4).
    pub protocol_type: u16,
    pub hardware_address_size: u8,
    pub protocol_address_size: u8,
    /// Request or reply.
    pub opcode: u16,

    pub sender_ethernet_address: EthernetAddress,
    pub sender_ip_address: u32,

    pub target_ethernet_address: EthernetAddress,
    pub target_ip_address: u32,
}

impl ARPMessage {
    /// ARP message length in bytes.
    pub const LENGTH: usize = 28;
    /// ARP type for Ethernet/Wi-Fi as link-layer protocol.
    pub const TYPE_ETHERNET: u16 = 1;
    pub const OPCODE_REQUEST: u16 = 1;
    pub const OPCODE_REPLY: u16 = 2;

    /// Is this type of ARP message supported by the parser?
    pub fn supported(&self) -> bool {
        self.hardware_type == Self::TYPE_ETHERNET
            && self.protocol_type == EthernetHeader::TYPE_IPv4
            && self.hardware_address_size == 6
            && self.protocol_address_size == IPV4_ADDR_LEN
            && (self.opcode == Self::OPCODE_REQUEST || self.opcode == Self::OPCODE_REPLY)
    }

    /// The ARP message in human-readable format.
    pub fn to_string(&self) -> String {
        let opcode_str = match self.opcode {
            Self::OPCODE_REQUEST => "REQUEST",
            Self::OPCODE_REPLY => "REPLY",
            _ => "(unknown type)",
        };
        format!(
            "opcode={}, sender={}/{}, target={}/{}",
            opcode_str,
            ethernet_address_to_string(&self.sender_ethernet_address),
            ip_address_to_string(self.sender_ip_address),
            ethernet_address_to_string(&self.target_ethernet_address),
            ip_address_to_string(self.target_ip_address),
        )
    }
}

impl Default for ARPMessage {
    fn default() -> ARPMessage {
        ARPMessage {
            hardware_type: ARPMessage::TYPE_ETHERNET,
            protocol_type: EthernetHeader::TYPE_IPv4,
            hardware_address_size: 6,
            protocol_address_size: IPV4_ADDR_LEN,
            opcode: 0,
            sender_ethernet_address: [0; 6],
            sender_ip_address: 0,
            target_ethernet_address: [0; 6],
            target_ip_address: 0,
        }
    }
}

impl Serializable for ARPMessage {
    fn parse(&mut self, parser: &mut Parser) {
        self.hardware_type = parser.integer();
        self.protocol_type = parser.integer();
        self.hardware_address_size = parser.integer();
        self.protocol_address_size = parser.integer();
        self.opcode = parser.integer();

        if !self.supported() {
            parser.set_error();
            return;
        }

        // read sender addresses (Ethernet and IP)
        for b in self.sender_ethernet_address.iter_mut() {
            *b = parser.integer();
        }
        self.sender_ip_address = parser.integer();

        // read target addresses (Ethernet and IP)
        for b in self.target_ethernet_address.iter_mut() {
            *b = parser.integer();
        }
        self.target_ip_address = parser.integer();
    }

    fn serialize(&self, serializer: &mut Serializer) {
        if !self.supported() {
            panic!("ARPMessage: unsupported field combination (must be Ethernet/IP, and request or reply)");
        }

        serializer.integer(self.hardware_type);
        serializer.integer(self.protocol_type);
        serializer.integer(self.hardware_address_size);
        serializer.integer(self.protocol_address_size);
        serializer.integer(self.opcode);

        // write sender addresses (Ethernet and IP)
        for b in &self.sender_ethernet_address {
            serializer.integer(*b);
        }
        serializer.integer(self.sender_ip_address);

        // write target addresses (Ethernet and IP)
        for b in &self.target_ethernet_address {
            serializer.integer(*b);
        }
        serializer.integer(self.target_ip_address);
    }
}
