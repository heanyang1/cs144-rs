//! IPv4 datagrams (port of `util/ipv4_header.{hh,cc}` and
//! `util/ipv4_datagram.hh`).

use crate::util::checksum::InternetChecksum;
use crate::util::parser::{Parser, Serializable, Serializer};

/// Size of an IPv4 address, in bytes.
pub const IPV4_ADDR_LEN: u8 = 4;

/// Format a numeric (host-byte-order) IPv4 address as a dotted-quad string.
pub fn ip_address_to_string(ip: u32) -> String {
    format!(
        "{}.{}.{}.{}",
        (ip >> 24) & 0xff,
        (ip >> 16) & 0xff,
        (ip >> 8) & 0xff,
        ip & 0xff
    )
}

/// IPv4 Internet datagram header (note: IP options are not supported).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IPv4Header {
    /// IP version.
    pub ver: u8,
    /// header length (multiples of 32 bits).
    pub hlen: u8,
    /// type of service.
    pub tos: u8,
    /// total length of packet.
    pub len: u16,
    /// identification number.
    pub id: u16,
    /// don't fragment flag.
    pub df: bool,
    /// more fragments flag.
    pub mf: bool,
    /// fragment offset field.
    pub offset: u16,
    /// time to live field.
    pub ttl: u8,
    /// protocol field.
    pub proto: u8,
    /// checksum field.
    pub cksum: u16,
    /// src address.
    pub src: u32,
    /// dst address.
    pub dst: u32,
}

impl IPv4Header {
    /// IPv4 header length, not including options.
    pub const LENGTH: u8 = 20;
    /// A reasonable default TTL value.
    pub const DEFAULT_TTL: u8 = 128;
    /// Protocol number for TCP.
    pub const PROTO_TCP: u8 = 6;

    pub const fn serialized_length() -> usize {
        Self::LENGTH as usize
    }
}

impl Default for IPv4Header {
    fn default() -> IPv4Header {
        IPv4Header {
            ver: 4,
            hlen: Self::LENGTH / 4,
            tos: 0,
            len: 0,
            id: 0,
            df: true,
            mf: false,
            offset: 0,
            ttl: Self::DEFAULT_TTL,
            proto: Self::PROTO_TCP,
            cksum: 0,
            src: 0,
            dst: 0,
        }
    }
}

impl IPv4Header {
    /// Length of the payload.
    pub fn payload_length(&self) -> u16 {
        self.len - (4 * self.hlen as u16)
    }

    /// Pseudo-header's contribution to the TCP checksum.
    pub fn pseudo_checksum(&self) -> u32 {
        let mut pcksum = (self.src >> 16) + (self.src & 0xffff) as u16 as u32;
        pcksum += (self.dst >> 16) + (self.dst & 0xffff) as u16 as u32;
        pcksum += self.proto as u32;
        pcksum += self.payload_length() as u32;
        pcksum
    }

    /// Set checksum to correct value.
    pub fn compute_checksum(&mut self) {
        self.cksum = 0;
        let mut s = Serializer::new();
        self.serialize(&mut s);

        // calculate checksum -- taken over header only
        let mut check = InternetChecksum::new(0);
        check.add(&s.finish());
        self.cksum = check.value();
    }

    /// A header in human-readable format.
    pub fn to_string(&self) -> String {
        format!(
            "IPv{} len={} proto={} ttl={} src={} dst={}",
            self.ver,
            self.len,
            self.proto,
            self.ttl,
            ip_address_to_string(self.src),
            ip_address_to_string(self.dst)
        )
    }
}

impl Serializable for IPv4Header {
    /// Parse from bytes.
    fn parse(&mut self, parser: &mut Parser) {
        let first_byte: u8 = parser.integer();
        self.ver = first_byte >> 4; // version
        self.hlen = first_byte & 0x0f; // header length
        self.tos = parser.integer(); // type of service
        self.len = parser.integer();
        self.id = parser.integer();

        let fo_val: u16 = parser.integer();
        self.df = (fo_val & 0x4000) != 0; // don't fragment
        self.mf = (fo_val & 0x2000) != 0; // more fragments
        self.offset = fo_val & 0x1fff; // offset

        self.ttl = parser.integer();
        self.proto = parser.integer();
        self.cksum = parser.integer();
        self.src = parser.integer();
        self.dst = parser.integer();

        if self.ver != 4 {
            parser.set_error();
        }
        if self.hlen < 5 {
            parser.set_error();
        }
        if parser.has_error() {
            return;
        }

        parser.remove_prefix((self.hlen as usize * 4) - IPv4Header::LENGTH as usize);

        // Verify checksum
        let given_cksum = self.cksum;
        self.compute_checksum();
        if self.cksum != given_cksum {
            parser.set_error();
        }
    }

    /// Serialize the IPv4Header (does not recompute the checksum).
    fn serialize(&self, serializer: &mut Serializer) {
        // consistency checks
        if self.ver != 4 {
            panic!("wrong IP version");
        }

        let first_byte = ((self.ver as u16) << 4) | (self.hlen as u16 & 0xf);
        serializer.integer(first_byte as u8); // version and header length
        serializer.integer(self.tos);
        serializer.integer(self.len);
        serializer.integer(self.id);

        let fo_val = (if self.df { 0x4000u16 } else { 0 })
            | (if self.mf { 0x2000u16 } else { 0 })
            | (self.offset & 0x1fff);
        serializer.integer(fo_val);

        serializer.integer(self.ttl);
        serializer.integer(self.proto);
        serializer.integer(self.cksum);
        serializer.integer(self.src);
        serializer.integer(self.dst);
    }
}

/// IPv4 Internet datagram.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IPv4Datagram {
    pub header: IPv4Header,
    pub payload: Vec<u8>,
}

impl Serializable for IPv4Datagram {
    fn parse(&mut self, parser: &mut Parser) {
        self.header.parse(parser);
        parser.truncate(self.header.payload_length() as usize);
        self.payload = parser.all_remaining();
    }

    fn serialize(&self, serializer: &mut Serializer) {
        self.header.serialize(serializer);
        serializer.buffer(&self.payload);
    }
}

/// Alias used in the CS144 handout (`InternetDatagram`).
pub type InternetDatagram = IPv4Datagram;
