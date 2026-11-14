//! The internet checksum algorithm (port of `util/checksum.hh`).

/// The internet checksum (RFC 1071), as used by IPv4 headers, TCP segments
/// (with a pseudo-header), and ICMP.
pub struct InternetChecksum {
    sum: u32,
    parity: bool,
}

impl InternetChecksum {
    pub fn new(sum: u32) -> InternetChecksum {
        InternetChecksum { sum, parity: false }
    }

    /// Add a sequence of bytes to the checksum.
    pub fn add(&mut self, data: &[u8]) {
        for &i in data {
            let mut val = i as u32;
            if !self.parity {
                val <<= 8;
            }
            self.sum = self.sum.wrapping_add(val);
            self.parity = !self.parity;
        }
    }

    /// The current checksum value.
    pub fn value(&self) -> u16 {
        let mut ret = self.sum;
        while ret > 0xffff {
            ret = (ret >> 16) + ((ret & 0xffff) as u16 as u32);
        }
        !(ret as u16)
    }
}
