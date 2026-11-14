//! CHECKPOINT 7 demo app: `fun_router` (port of `apps/fun_router.cc`).
//!
//! Runs the (student-written) `Router` on top of Ethernet-over-UDP network
//! interfaces, routing between real machines:
//!
//! ```text
//! fun_router interface:eth0:192.168.0.1:9090:10.144.0.5:9091 \
//!            route:10.0.0.0:8:eth0 \
//!            route:0.0.0.0:0:eth0:10.144.0.5
//! ```
//!
//! Each `interface:` config creates a `NetworkInterface` whose Ethernet
//! frames travel in UDP datagrams between `physical local port` and
//! `physical peer addr:port`. Each `route:` config adds a route.

use std::cell::Cell;
use std::collections::HashMap;
use std::process::ExitCode;
use std::sync::{Arc, Mutex};

use imp::ethernet_over_udp::EthernetOverUdpPort;
use imp::network_interface::NetworkInterface;
use imp::router::Router;
use imp::util::ethernet::{ethernet_address_to_string, EthernetAddress, EthernetFrame};
use imp::util::helpers::summary;
use imp::util::parser::parse;
use imp::util::random::get_random_engine;
use imp::util::runtime::eventloop::{Direction, EventLoop};
use imp::util::runtime::timestamp_ms;
use imp::util::runtime::EventLoopResult;
use imp::util::socket::Address;

fn random_router_ethernet_address(rd: &mut imp::util::random::Random) -> EthernetAddress {
    let mut addr: EthernetAddress = [0; 6];
    for b in &mut addr {
        *b = rd.next() as u8;
    }
    addr[0] = 0x02; // "10" in the last two bits marks a private Ethernet address
    addr[1] = 0;
    addr[2] = 0;
    addr
}

fn print_usage(program: &str) {
    eprintln!(
        "Usage: {program} <config> [<config>...]\n\n\
         <config> = interface:<name>:<virtual interface addr>:<physical local port>:<physical peer addr:port>\n\
      or <config> = route:<prefix addr>:<prefix len>:<interface name> (directly attached)\n\
      or <config> = route:<prefix addr>:<prefix len>:<interface name>:<next-hop addr>\n"
    );
}

fn split_config(config: &str) -> Vec<String> {
    config.split(':').map(|s| s.to_string()).collect()
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let program = args
        .first()
        .cloned()
        .unwrap_or_else(|| "fun_router".to_string());

    if let Err(e) = program_body(&args) {
        if e == "__usage__" {
            print_usage(&program);
        } else {
            eprintln!("{e}");
        }
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}

fn program_body(args: &[String]) -> Result<(), String> {
    let mut router = Router::new();
    let mut ports: Vec<Arc<EthernetOverUdpPort>> = Vec::new();
    let mut interfaces: Vec<Arc<Mutex<NetworkInterface>>> = Vec::new();

    if args.len() < 2 {
        return Err("__usage__".to_string());
    }

    let mut rd = get_random_engine();
    let mut iface_name_to_idx: HashMap<String, usize> = HashMap::new();

    for config in args.iter().skip(1) {
        let fields = split_config(config);

        match fields.first().map(|s| s.as_str()) {
            Some("interface") => {
                // add a new interface to the router
                if fields.len() != 6 {
                    return Err(format!("could not parse config \"{config}\""));
                }
                let (
                    name,
                    virtual_addr,
                    physical_local_port,
                    physical_dest_addr,
                    physical_dest_port,
                ) = (&fields[1], &fields[2], &fields[3], &fields[4], &fields[5]);

                if iface_name_to_idx.contains_key(name.as_str()) {
                    return Err(format!("duplicate interface name: {name}"));
                }
                iface_name_to_idx.insert(name.clone(), interfaces.len());

                let physical_dest = Address::new(physical_dest_addr, physical_dest_port)
                    .map_err(|e| format!("bad physical destination: {e}"))?;
                let port = EthernetOverUdpPort::new(physical_dest)
                    .map_err(|e| format!("could not create UDP port: {e}"))?;
                port.bind(
                    &Address::from_ipv4_numeric(0)
                        .with_port(physical_local_port.parse().map_err(|_| "bad local port")?),
                )
                .map_err(|e| format!("could not bind UDP socket: {e}"))?;

                let interface = NetworkInterface::new(
                    name,
                    port.clone(),
                    random_router_ethernet_address(&mut rd),
                    Address::new(virtual_addr, "0")
                        .map_err(|e| format!("bad virtual address: {e}"))?,
                );
                eprintln!(
                    "DEBUG: network interface {} has Ethernet address {}",
                    name,
                    ethernet_address_to_string(interface.ethernet_address())
                );

                let idx = router.add_interface(Arc::new(Mutex::new(interface)));
                ports.push(port);
                interfaces.push(router.interface(idx));
            }
            Some("route") => {
                // add a new route to the router
                if fields.len() != 4 && fields.len() != 5 {
                    return Err(format!("could not parse config \"{config}\""));
                }
                let prefix_addr = &fields[1];
                let prefix_len: u8 = fields[2]
                    .parse()
                    .map_err(|_| format!("bad prefix length \"{}\"", fields[2]))?;
                let iface_name = &fields[3];
                let next_hop = fields
                    .get(4)
                    .map(|nh| Address::new(nh, "0"))
                    .transpose()
                    .map_err(|e| format!("bad next hop: {e}"))?;

                let Some(&idx) = iface_name_to_idx.get(iface_name) else {
                    return Err(format!("interface not found: {iface_name}"));
                };

                router.add_route(
                    Address::new(prefix_addr, "0")
                        .map_err(|e| format!("bad prefix: {e}"))?
                        .ipv4_numeric(),
                    prefix_len,
                    next_hop,
                    idx,
                );
            }
            _ => {
                return Err("__usage__".to_string());
            }
        }
    }

    if ports.len() != interfaces.len() {
        return Err("internal error: #ports != #interfaces".to_string());
    }

    let mut eventloop = EventLoop::new();
    let category = eventloop.add_category("incoming user datagram");

    // configure each interface to receive datagrams from the real world,
    // interpreting them as Ethernet frames and handing them to the router's
    // NetworkInterfaces
    for i in 0..ports.len() {
        let port = ports[i].clone();
        let iface = interfaces[i].clone();
        let port_fd = port.fd();
        eventloop.add_fd_rule(
            category,
            port_fd,
            Direction::In,
            move || {
                let mut payload = Vec::new();
                let incoming = port.recv(&mut payload);

                // parse the datagram's payload as an Ethernet frame
                let mut frame = EthernetFrame::default();
                let _ = incoming;
                if !parse(&mut frame, &payload) {
                    eprintln!("Could not parse user datagram payload as an Ethernet frame");
                    return;
                }

                eprintln!("DEBUG: {}", summary(&frame));

                // give the Ethernet frame to the NetworkInterface
                iface.lock().unwrap().recv_frame(frame);
            },
            || true,
            || {},
            || {},
        );
    }

    let mut last_tick = timestamp_ms();
    loop {
        if eventloop.wait_next_event(100) == EventLoopResult::Exit {
            break;
        }
        let now = timestamp_ms();
        if now > last_tick {
            let ms_since_last_tick = now - last_tick;
            // run at 5x speed to avoid having to wait 30 real seconds for
            // ARP entries to expire
            for iface in &interfaces {
                iface.lock().unwrap().tick(ms_since_last_tick * 5);
            }
        }
        last_tick = now;

        router.route();
    }
    Ok(())
}

// keep referenced
#[allow(unused)]
fn _keep(cell: &Cell<bool>) -> bool {
    cell.get()
}
