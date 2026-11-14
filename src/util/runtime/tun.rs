//! A file descriptor to a Linux TUN/TAP device (port of
//! `util/tun.{hh,cc}`).
//!
//! Provided code -- you should not need to modify anything in this module.
//!
//! To use, a persistent TUN/TAP device must already exist; create one as
//! root first, e.g.:
//!
//! ```text
//! ip tuntap add mode tun user <username> name tun144
//! ```

use std::fs::File;
use std::io;
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::io::AsRawFd;

use super::fd::SharedFd;
use super::os;

const CLONEDEV: &str = "/dev/net/tun";

/// A file descriptor to a Linux TUN (`is_tun = true`, expecting IP
/// datagrams) or TAP (`false`, expecting Ethernet frames) device.
pub struct TunFd {
    pub fd: SharedFd,
}

impl TunFd {
    /// Open an existing persistent TUN or TAP device.
    pub fn new(devname: &str, is_tun: bool) -> io::Result<TunFd> {
        let file = File::options()
            .read(true)
            .write(true)
            .custom_flags(os::O_CLOEXEC)
            .open(CLONEDEV)?;
        let fd = file.as_raw_fd();

        // struct ifreq: ifr_name[IFNAMSIZ] followed by a union whose first
        // member is ifr_flags (a short)
        let mut tun_req = [0u8; 40];
        let flags = if is_tun { os::IFF_TUN } else { os::IFF_TAP } | os::IFF_NO_PI;
        let flag_bytes = flags.to_ne_bytes();
        tun_req[os::IFNAMSIZ..os::IFNAMSIZ + 2].copy_from_slice(&flag_bytes);

        // copy devname to ifr_name, making sure to null-terminate
        let name_bytes = devname.as_bytes();
        let name_len = name_bytes.len().min(os::IFNAMSIZ - 1);
        tun_req[..name_len].copy_from_slice(&name_bytes[..name_len]);
        tun_req[os::IFNAMSIZ - 1] = 0;

        if unsafe { os::ioctl(fd, os::TUNSETIFF, tun_req.as_mut_ptr()) } < 0 {
            return Err(io::Error::last_os_error());
        }

        // keep `file` alive (it owns the fd); wrap its fd in a SharedFd that
        // shares the descriptor without closing it on drop
        std::mem::forget(file);
        Ok(TunFd {
            fd: SharedFd::from_raw_fd(fd),
        })
    }
}
