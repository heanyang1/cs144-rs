//! CHECKPOINT 7 demo app: `ip_raw` (port of `apps/ip_raw.cc`).
//!
//! In the C++ skeleton this application is a stub: a place to construct an
//! Internet or user datagram and send it with a raw socket. A raw-socket
//! wrapper is provided by [`imp::util::runtime::sockets`] if you'd like to
//! complete it (it requires root privileges to run).

use std::process::ExitCode;

fn main() -> ExitCode {
    // construct an Internet or user datagram here, and send using a raw
    // socket (a `RawSocket` wrapper can be added to
    // `imp::util::runtime::sockets`; sending requires root privileges)

    ExitCode::SUCCESS
}
