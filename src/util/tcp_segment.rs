//! The TCP wire segment: a TCPMessage (the CS144 sender+receiver pair)
//! plus the "UDP-like" header fields, with parse/serialize/checksum
//! support. (Port of `util/tcp_segment.{hh,cc}` and the `TCPMessage`
//! definition within it.)

use crate::util::checksum::InternetChecksum;
use crate::util::parser::{Parser, Serializer};
use crate::util::tcp_messages::{TCPReceiverMessage, TCPSenderMessage};
use crate::wrapping_integers::Wrap32;

/// A TCPMessage (a concept used only in CS144) models the full message sent
/// between TCP endpoints, omitting the multiplexing information and
/// checksum: the sender half (seqno/SYN/payload/FIN/RST) and the receiver
/// half (ackno/window/RST) travel together in one TCP header.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TCPMessage {
    pub sender: TCPSenderMessage,
    pub receiver: TCPReceiverMessage,
}

/// Small struct to represent "user datagram" information (the UDP-like
/// portion of the TCP header).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UserDatagramInfo {
    pub src_port: u16,
    pub dst_port: u16,
    pub cksum: u16,
}

/// A TCPSegment represents a complete (STD 7 / RFC 9293) TCP segment: a
/// TCPMessage plus the multiplexing information included in the TCP header.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TCPSegment {
    pub message: TCPMessage,
    pub udinfo: UserDatagramInfo,
}

impl TCPSegment {
    /// TCP header length, not including options.
    pub const HEADER_LENGTH: usize = 20;

    /// Parse from bytes, verifying the checksum against the IPv4
    /// pseudo-header contribution. Returns true on success.
    pub fn parse(&mut self, data: &[u8], datagram_layer_pseudo_checksum: u32) -> bool {
        let mut parser = Parser::new(data.to_vec());

        // verify the checksum over the whole segment
        let mut check = InternetChecksum::new(datagram_layer_pseudo_checksum);
        check.add(parser.buffer());
        if check.value() != 0 {
            return false;
        }

        self.udinfo.src_port = parser.integer();
        self.udinfo.dst_port = parser.integer();

        let raw32: u32 = parser.integer();
        self.message.sender.seqno = Wrap32::new(raw32);

        let raw32: u32 = parser.integer();
        self.message.receiver.ackno = Some(Wrap32::new(raw32));

        let octet: u8 = parser.integer();
        let data_offset = octet >> 4;

        let octet: u8 = parser.integer(); // flags
        if octet & 0b0001_0000 == 0 {
            self.message.receiver.ackno = None; // no ACK
        }

        self.message.sender.RST = octet & 0b0000_0100 != 0;
        self.message.receiver.RST = octet & 0b0000_0100 != 0;
        self.message.sender.SYN = octet & 0b0000_0010 != 0;
        self.message.sender.FIN = octet & 0b0000_0001 != 0;

        self.message.receiver.window_size = parser.integer();
        self.udinfo.cksum = parser.integer();
        let _urgent_pointer: u16 = parser.integer(); // unused

        // skip any options or anything extra in the header
        if (data_offset as usize) < Self::HEADER_LENGTH / 4 {
            return false;
        }
        parser.remove_prefix((data_offset as usize * 4) - Self::HEADER_LENGTH);

        self.message.sender.payload = parser.concatenate_all_remaining();
        !parser.has_error()
    }

    /// Serialize the segment (with the checksum field as it currently is).
    pub fn serialize(&self) -> Vec<u8> {
        let mut serializer = Serializer::new();
        serializer.integer(self.udinfo.src_port);
        serializer.integer(self.udinfo.dst_port);
        serializer.integer(self.message.sender.seqno.raw_value());
        serializer.integer(
            self.message
                .receiver
                .ackno
                .unwrap_or_else(|| Wrap32::new(0))
                .raw_value(),
        );
        serializer.integer(((Self::HEADER_LENGTH / 4) as u8) << 4); // data offset
        let reset = self.message.sender.RST || self.message.receiver.RST;
        let flags = (if self.message.receiver.ackno.is_some() {
            0b0001_0000u8
        } else {
            0
        }) | (if reset { 0b0000_0100u8 } else { 0 })
            | (if self.message.sender.SYN {
                0b0000_0010u8
            } else {
                0
            })
            | (if self.message.sender.FIN {
                0b0000_0001u8
            } else {
                0
            });
        serializer.integer(flags);
        serializer.integer(self.message.receiver.window_size);
        serializer.integer(self.udinfo.cksum);
        serializer.integer(0u16); // urgent pointer
        serializer.buffer(&self.message.sender.payload);
        serializer.finish()
    }

    /// Set the checksum field to the correct value for the given IPv4
    /// pseudo-header contribution.
    pub fn compute_checksum(&mut self, datagram_layer_pseudo_checksum: u32) {
        self.udinfo.cksum = 0;
        let bytes = self.serialize();

        let mut check = InternetChecksum::new(datagram_layer_pseudo_checksum);
        check.add(&bytes);
        self.udinfo.cksum = check.value();
    }

    /// A human-readable summary.
    pub fn to_string(&self) -> String {
        let mut out = String::from("TCP");
        out.push_str(&format!(" seqno={}", self.message.sender.seqno.raw_value()));
        if self.message.sender.SYN {
            out.push_str(" +SYN");
        }
        if !self.message.sender.payload.is_empty() {
            out.push_str(&format!(
                " payload=\"{}\"",
                crate::util::helpers::pretty_print(&self.message.sender.payload)
            ));
        }
        if self.message.sender.FIN {
            out.push_str(" +FIN");
        }
        if self.message.sender.RST || self.message.receiver.RST {
            out.push_str(" +RST");
        }
        if let Some(ackno) = self.message.receiver.ackno {
            out.push_str(&format!(" ACK<{}>", ackno.raw_value()));
        }
        out.push_str(&format!(" winsize={}", self.message.receiver.window_size));
        out.push_str(&format!(" src={}", self.udinfo.src_port));
        out.push_str(&format!(" dst={}", self.udinfo.dst_port));
        out
    }
}

/// A human-readable summary of a TCPMessage (matches the C++
/// `to_string(const TCPSenderMessage&)` used in the harnesses).
pub fn tcp_message_to_string(msg: &TCPMessage) -> String {
    let mut out = String::from("(");
    out.push_str(&format!("seqno={}", msg.sender.seqno.raw_value()));
    if msg.sender.SYN {
        out.push_str(" +SYN");
    }
    if !msg.sender.payload.is_empty() {
        out.push_str(&format!(
            " payload=\"{}\"",
            crate::util::helpers::pretty_print(&msg.sender.payload)
        ));
    }
    if msg.sender.FIN {
        out.push_str(" +FIN");
    }
    if msg.sender.RST || msg.receiver.RST {
        out.push_str(" +RST");
    }
    if let Some(ackno) = msg.receiver.ackno {
        out.push_str(&format!(" ACK<{}>", ackno.raw_value()));
    }
    out.push_str(&format!(" winsize={}", msg.receiver.window_size));
    out.push(')');
    out
}
