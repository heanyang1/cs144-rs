//! Provided helpers (port of `util/helpers.hh` and `util/helpers.cc`, minus
//! the packet-parsing utilities that belong to later checkpoints).

/// Pretty-print a byte string (escaping unprintable characters, with a
/// maximum length of 32 bytes).
pub fn pretty_print(s: &[u8]) -> String {
    pretty_print_max(s, 32)
}

/// Pretty-print a byte string, escaping unprintable characters, with an
/// explicit maximum length.
pub fn pretty_print_max(s: &[u8], max_length: usize) -> String {
    let mut ret = String::new();
    let mut truncated = false;

    for &ch in s {
        if ret.len() >= max_length {
            truncated = true;
            break;
        }

        if (32..=126).contains(&ch) && ch != b'"' {
            ret.push(ch as char);
        } else {
            ret.push_str(&format!("\\x{ch:02x}"));
        }
    }

    if truncated {
        if ret.len() >= 3 {
            let cut = ret.len() - 3;
            ret.replace_range(cut.., "...");
        } else {
            ret.push_str("...");
        }
    }

    ret
}

/// Concatenate a sequence of buffers into one vector of bytes.
pub fn concat(buffers: &[Vec<u8>]) -> Vec<u8> {
    let mut ret = Vec::new();
    for b in buffers {
        ret.extend_from_slice(b);
    }
    ret
}

/// Summarize an Ethernet frame into a string.
pub fn summary(frame: &crate::util::ethernet::EthernetFrame) -> String {
    use crate::util::arp_message::ARPMessage;
    use crate::util::ethernet::EthernetHeader;
    use crate::util::ipv4::InternetDatagram;
    use crate::util::parser::parse;

    let mut out = frame.header.to_string() + " payload: ";
    match frame.header.type_ {
        EthernetHeader::TYPE_IPv4 => {
            let mut dgram = InternetDatagram::default();
            if parse(&mut dgram, &frame.payload) {
                out.push_str(&dgram.header.to_string());
                out.push_str(" payload=\"");
                out.push_str(&pretty_print(&dgram.payload));
                out.push('"');
            } else {
                out.push_str("bad IPv4 datagram");
            }
        }
        EthernetHeader::TYPE_ARP => {
            let mut arp = ARPMessage::default();
            if parse(&mut arp, &frame.payload) {
                out.push_str(&arp.to_string());
            } else {
                out.push_str("bad ARP message");
            }
        }
        _ => out.push_str("unknown frame type"),
    }
    out
}
