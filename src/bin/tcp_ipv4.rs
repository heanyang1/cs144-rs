//! CHECKPOINT 7 demo app: `tcp_ipv4` (port of `apps/tcp_ipv4.cc`).
//!
//! Runs the CS144 TCP implementation over IPv4 datagrams read from and
//! written to a TUN device, and pipes the connection to stdin/stdout, e.g.
//!
//! ```text
//! # as root: ip tuntap add mode tun user $USER name tun144
//! #           ip link set tun144 up; ip addr add 169.254.144.1 peer 169.254.144.9 dev tun144
//! tcp_ipv4 93.184.216.34 80
//! ```

use std::process::ExitCode;
use std::sync::{Arc, Mutex};

use imp::util::runtime::tcp_imp_socket::TCPImpSocket;
use imp::util::runtime::tcp_over_ip::{LossyFdAdapter, TCPOverIPv4OverTunFdAdapter};
use imp::util::runtime::tun::TunFd;
use imp::util::tcp_config::{FdAdapterConfig, TCPConfig};
use imp::util::random::get_random_engine;
use imp::wrapping_integers::Wrap32;
use imp::bidirectional_stream_copy::bidirectional_stream_copy;

const TUN_DFLT: &str = "tun144";
const LOCAL_ADDRESS_DFLT: &str = "169.254.144.9";

fn show_usage(argv0: &str, msg: Option<&str>) {
    println!(
        "Usage: {argv0} [options] <host> <port>\n\n\
         Option                                Default\n\
         ----                                  -------\n\n\
         -l              Server (listen) mode.                (client mode)\n\
         -a <addr>       Source address (client mode only)    {LOCAL_ADDRESS_DFLT}\n\
         -s <port>       Source port (client mode only)       (random)\n\
         -w <winsz>      Window of <winsz> bytes              {}\n\
         -t <tmout>      Set rt_timeout to tmout              {}\n\
         -d <tundev>     Connect to tun <tundev>              {TUN_DFLT}\n\
         -Lu <loss>      Uplink loss rate (float in 0..1)     (no loss)\n\
         -Ld <loss>      Downlink loss rate (float in 0..1)   (no loss)\n\
         -h              Show this message.\n",
        TCPConfig::MAX_PAYLOAD_SIZE,
        TCPConfig::TIMEOUT_DFLT,
    );
    if let Some(msg) = msg {
        println!("{msg}");
    }
    println!();
}

struct AppConfig {
    tcp: TCPConfig,
    filter: FdAdapterConfig,
    listen: bool,
    tundev: String,
}

fn get_config(args: &[String]) -> Result<AppConfig, String> {
    let mut c_fsm = TCPConfig::default();
    c_fsm.isn = Wrap32::new(get_random_engine().next() as u32);

    let mut c_filt = FdAdapterConfig::default();
    let mut tundev = TUN_DFLT.to_string();

    let mut source_address = LOCAL_ADDRESS_DFLT.to_string();
    let mut source_port = (get_random_engine().next() as u16).to_string();

    let mut curr = 1usize;
    let mut listen = false;

    while args.len() - curr > 2 {
        match args[curr].as_str() {
            "-l" => {
                listen = true;
                curr += 1;
            }
            "-a" => {
                source_address = args
                    .get(curr + 1)
                    .ok_or("ERROR: -a requires one argument.")?
                    .clone();
                curr += 2;
            }
            "-s" => {
                source_port = args
                    .get(curr + 1)
                    .ok_or("ERROR: -s requires one argument.")?
                    .clone();
                curr += 2;
            }
            "-w" => {
                let val = args
                    .get(curr + 1)
                    .ok_or("ERROR: -w requires one argument.")?
                    .clone();
                c_fsm.recv_capacity = val.parse().map_err(|_| "ERROR: bad -w value")?;
                curr += 2;
            }
            "-t" => {
                let val = args
                    .get(curr + 1)
                    .ok_or("ERROR: -t requires one argument.")?
                    .clone();
                c_fsm.rt_timeout = val.parse().map_err(|_| "ERROR: bad -t value")?;
                curr += 2;
            }
            "-d" => {
                tundev = args
                    .get(curr + 1)
                    .ok_or("ERROR: -d requires one argument.")?
                    .clone();
                curr += 2;
            }
            "-Lu" => {
                let val: f32 = args
                    .get(curr + 1)
                    .ok_or("ERROR: -Lu requires one argument.")?
                    .parse()
                    .map_err(|_| "ERROR: bad -Lu value")?;
                c_filt.loss_rate_up = (u16::MAX as f32 * val) as u16;
                curr += 2;
            }
            "-Ld" => {
                let val: f32 = args
                    .get(curr + 1)
                    .ok_or("ERROR: -Ld requires one argument.")?
                    .parse()
                    .map_err(|_| "ERROR: bad -Ld value")?;
                c_filt.loss_rate_dn = (u16::MAX as f32 * val) as u16;
                curr += 2;
            }
            "-h" => {
                return Err("__show_usage__".to_string());
            }
            other => {
                return Err(format!("ERROR: unrecognized option {other}"));
            }
        }
    }

    // parse positional command-line arguments
    if listen {
        c_filt.source = Address_from(&args[curr], &args[curr + 1]);
        if c_filt.source.port() == 0 {
            return Err("ERROR: listen port cannot be zero in server mode.".to_string());
        }
    } else {
        c_filt.destination = Address_from(&args[curr], &args[curr + 1]);
        c_filt.source = Address_from(&source_address, &source_port);
    }

    Ok(AppConfig {
        tcp: c_fsm,
        filter: c_filt,
        listen,
        tundev,
    })
}

// Address(hostname-or-ip, port-string)
#[allow(non_snake_case)]
fn Address_from(host: &str, port: &str) -> imp::util::socket::Address {
    imp::util::socket::Address::new(host, port).expect("could not parse address")
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let program = args.first().cloned().unwrap_or_else(|| "tcp_ipv4".to_string());

    if args.len() < 3 {
        show_usage(&program, Some("ERROR: required arguments are missing."));
        return ExitCode::from(1);
    }

    let config = match get_config(&args) {
        Ok(c) => c,
        Err(e) if e == "__show_usage__" => {
            show_usage(&program, None);
            return ExitCode::SUCCESS;
        }
        Err(e) => {
            show_usage(&program, Some(&e));
            return ExitCode::from(1);
        }
    };

    let tun = match TunFd::new(&config.tundev, true) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Exception: could not open TUN device: {e}");
            eprintln!(
                "  (create a persistent TUN device first, e.g. as root:\n   \
                 ip tuntap add mode tun user $USER name {}\n   \
                 ip addr add 169.254.144.1 peer {} dev {}\n   \
                 ip link set {} up)",
                config.tundev,
                LOCAL_ADDRESS_DFLT,
                config.tundev,
                config.tundev
            );
            return ExitCode::from(1);
        }
    };

    let mut tcp_socket = TCPImpSocket::new(LossyFdAdapter::new(TCPOverIPv4OverTunFdAdapter::new(tun)))
        .expect("socketpair");

    let result = if config.listen {
        tcp_socket.listen_and_accept(config.tcp, config.filter)
    } else {
        tcp_socket.connect(config.tcp, config.filter)
    };
    if let Err(e) = result {
        eprintln!("Exception: {e}");
        return ExitCode::from(1);
    }

    let peer = tcp_socket.peer_address().to_string();
    let tcp_socket = Arc::new(Mutex::new(tcp_socket));
    bidirectional_stream_copy(tcp_socket.clone(), &peer);
    tcp_socket.lock().unwrap().wait_until_closed();

    ExitCode::SUCCESS
}
