//! Port of `tests/router.cc`: builds a small simulated network (hosts,
//! network segments, and a 7-interface router) and checks that datagrams
//! flow between hosts according to the routing table.

mod common;
mod network_interface_test_harness;

use std::collections::HashMap;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use imp::network_interface::{NetworkInterface, OutputPort};
use imp::router::Router;
use imp::util::ethernet::{EthernetAddress, EthernetFrame, EthernetHeader};
use imp::util::helpers::{pretty_print, summary};
use imp::util::ipv4::InternetDatagram;
use imp::util::parser::serialize;
use imp::util::random::get_random_engine;
use imp::util::socket::Address;
use network_interface_test_harness::equal;

fn random_host_ethernet_address(rd: &mut imp::util::random::Random) -> EthernetAddress {
    let mut addr: EthernetAddress = [0; 6];
    for byte in &mut addr {
        *byte = rd.next() as u8;
    }
    addr[0] |= 0x02; // "10" in last two binary digits marks a private Ethernet address
    addr[0] &= 0xfe;
    addr
}

fn random_router_ethernet_address(rd: &mut imp::util::random::Random) -> EthernetAddress {
    let mut addr: EthernetAddress = [0; 6];
    for byte in &mut addr {
        *byte = rd.next() as u8;
    }
    addr[0] = 0x02; // "10" in last two binary digits marks a private Ethernet address
    addr[1] = 0;
    addr[2] = 0;
    addr
}

fn ip(str_: &str) -> u32 {
    Address::from_ip_port(str_, 0).unwrap().ipv4_numeric()
}

/// A shared wire connecting several network interfaces: frames transmitted
/// by one interface are delivered to all the others when `run()` is called.
#[derive(Default)]
struct NetworkSegment {
    connections: Mutex<Vec<Arc<Mutex<NetworkInterface>>>>,
    in_flight: Mutex<VecDeque<(String, EthernetFrame)>>,
}

impl NetworkSegment {
    fn new() -> Arc<NetworkSegment> {
        Arc::new(NetworkSegment::default())
    }

    fn connect(&self, interface: Arc<Mutex<NetworkInterface>>) {
        self.connections.lock().unwrap().push(interface);
    }

    fn run(&self) {
        // NOTE: never hold the in_flight lock while delivering frames --
        // delivering causes this segment's transmit() (i.e. lock) to be
        // called again.
        loop {
            let next = self.in_flight.lock().unwrap().pop_front();
            let Some((from_name, frame)) = next else {
                break;
            };
            let connections = self.connections.lock().unwrap().clone();
            for i in connections.iter() {
                let mut interface = i.lock().unwrap();
                if from_name != interface.name() {
                    eprintln!(
                        "Transferring frame from {} to {}: {}",
                        from_name,
                        interface.name(),
                        summary(&frame)
                    );
                    interface.recv_frame(frame.clone());
                }
            }
        }
    }
}

impl OutputPort for NetworkSegment {
    fn transmit(&self, sender: &NetworkInterface, frame: &EthernetFrame) {
        self.in_flight
            .lock()
            .unwrap()
            .push_back((sender.name().to_string(), frame.clone()));
    }
}

/// A simulated host with one network interface.
struct Host {
    name: String,
    my_address: Address,
    interface: Arc<Mutex<NetworkInterface>>,
    next_hop: Address,
    expecting_to_receive: Vec<InternetDatagram>,
}

impl Host {
    fn new(
        name: &str,
        my_address: Address,
        next_hop: Address,
        network: Arc<NetworkSegment>,
        rd: &mut imp::util::random::Random,
    ) -> Host {
        let interface = Arc::new(Mutex::new(NetworkInterface::new(
            name,
            network,
            random_host_ethernet_address(rd),
            my_address.clone(),
        )));
        Host {
            name: name.to_string(),
            my_address,
            interface,
            next_hop,
            expecting_to_receive: Vec::new(),
        }
    }

    fn send_to(
        &self,
        destination: &Address,
        rd: &mut imp::util::random::Random,
    ) -> InternetDatagram {
        self.send_to_with_ttl(destination, 64, rd)
    }

    fn send_to_with_ttl(
        &self,
        destination: &Address,
        ttl: u8,
        rd: &mut imp::util::random::Random,
    ) -> InternetDatagram {
        let mut dgram = InternetDatagram::default();
        dgram.header.src = self.my_address.ipv4_numeric();
        dgram.header.dst = destination.ipv4_numeric();
        dgram.header.proto = 144;
        dgram.payload = format!("Cardinal {}", rd.next() % 1000).into_bytes();
        dgram.header.len = (dgram.header.hlen as u16) * 4 + dgram.payload.len() as u16;
        dgram.header.ttl = ttl;
        dgram.header.compute_checksum();

        eprintln!(
            "Host {} trying to send datagram (with next hop = {}): {} payload=\"{}\"",
            self.name,
            self.next_hop.ip(),
            dgram.header.to_string(),
            pretty_print(&dgram.payload)
        );

        self.interface
            .lock()
            .unwrap()
            .send_datagram(dgram.clone(), &self.next_hop);

        dgram
    }

    #[allow(dead_code)]
    fn address(&self) -> &Address {
        &self.my_address
    }

    #[allow(dead_code)]
    fn interface(&self) -> Arc<Mutex<NetworkInterface>> {
        self.interface.clone()
    }

    fn expect(&mut self, expected: InternetDatagram) {
        self.expecting_to_receive.push(expected);
    }

    #[allow(dead_code)]
    fn name(&self) -> &str {
        &self.name
    }

    fn check(&mut self) {
        loop {
            let dgram_received = {
                let mut interface = self.interface.lock().unwrap();
                match interface.datagrams_received().pop_front() {
                    Some(d) => d,
                    None => break,
                }
            };
            if !self
                .expecting_to_receive
                .iter()
                .any(|x| equal(x, &dgram_received))
            {
                panic!(
                    "Host {} received unexpected Internet datagram: {}",
                    self.name,
                    dgram_received.header.to_string()
                );
            }
            let idx = self
                .expecting_to_receive
                .iter()
                .position(|x| equal(x, &dgram_received))
                .unwrap();
            self.expecting_to_receive.remove(idx);
        }

        if let Some(front) = self.expecting_to_receive.first() {
            panic!(
                "Host {} did NOT receive an expected Internet datagram: {}",
                self.name,
                front.header.to_string()
            );
        }
    }
}

#[allow(dead_code)]
struct Network {
    router: Router,
    segments: Vec<Arc<NetworkSegment>>,
    hosts: HashMap<String, Host>,
    #[allow(dead_code)]
    default_id: usize,
    eth0_id: usize,
    #[allow(dead_code)]
    eth1_id: usize,
    eth2_id: usize,
    uun3_id: usize,
    hs4_id: usize,
    mit5_id: usize,
}

impl Network {
    fn new(rd: &mut imp::util::random::Random) -> Network {
        let upstream = NetworkSegment::new();
        let eth0_applesauce = NetworkSegment::new();
        let eth2_cherrypie = NetworkSegment::new();
        let uun = NetworkSegment::new();
        let hs = NetworkSegment::new();
        let empty = NetworkSegment::new();

        let segments = vec![
            upstream.clone(),
            eth0_applesauce.clone(),
            eth2_cherrypie.clone(),
            uun.clone(),
            hs.clone(),
            empty.clone(),
        ];

        let mut router = Router::new();
        let default_id = router.add_interface(Arc::new(Mutex::new(NetworkInterface::new(
            "default",
            upstream.clone(),
            random_router_ethernet_address(rd),
            Address::from_ip_port("171.67.76.46", 0).unwrap(),
        ))));
        let eth0_id = router.add_interface(Arc::new(Mutex::new(NetworkInterface::new(
            "eth0",
            eth0_applesauce.clone(),
            random_router_ethernet_address(rd),
            Address::from_ip_port("10.0.0.1", 0).unwrap(),
        ))));
        let eth1_id = router.add_interface(Arc::new(Mutex::new(NetworkInterface::new(
            "eth1",
            empty.clone(),
            random_router_ethernet_address(rd),
            Address::from_ip_port("172.16.0.1", 0).unwrap(),
        ))));
        let eth2_id = router.add_interface(Arc::new(Mutex::new(NetworkInterface::new(
            "eth2",
            eth2_cherrypie.clone(),
            random_router_ethernet_address(rd),
            Address::from_ip_port("192.168.0.1", 0).unwrap(),
        ))));
        let uun3_id = router.add_interface(Arc::new(Mutex::new(NetworkInterface::new(
            "uun3",
            uun.clone(),
            random_router_ethernet_address(rd),
            Address::from_ip_port("198.178.229.1", 0).unwrap(),
        ))));
        let hs4_id = router.add_interface(Arc::new(Mutex::new(NetworkInterface::new(
            "hs4",
            hs.clone(),
            random_router_ethernet_address(rd),
            Address::from_ip_port("143.195.0.2", 0).unwrap(),
        ))));
        let mit5_id = router.add_interface(Arc::new(Mutex::new(NetworkInterface::new(
            "mit5",
            empty.clone(),
            random_router_ethernet_address(rd),
            Address::from_ip_port("128.30.76.255", 0).unwrap(),
        ))));

        let mut hosts: HashMap<String, Host> = HashMap::new();
        let mut mkhost = |name: &str, addr: &str, next_hop: &str, segment: Arc<NetworkSegment>| {
            Host::new(
                name,
                Address::from_ip_port(addr, 0).unwrap(),
                Address::from_ip_port(next_hop, 0).unwrap(),
                segment,
                rd,
            )
        };
        hosts.insert(
            "applesauce".to_string(),
            mkhost(
                "applesauce",
                "10.0.0.2",
                "10.0.0.1",
                eth0_applesauce.clone(),
            ),
        );
        hosts.insert(
            "default_router".to_string(),
            mkhost("default_router", "171.67.76.1", "0", upstream.clone()),
        );
        hosts.insert(
            "cherrypie".to_string(),
            mkhost(
                "cherrypie",
                "192.168.0.2",
                "192.168.0.1",
                eth2_cherrypie.clone(),
            ),
        );
        hosts.insert(
            "hs_router".to_string(),
            mkhost("hs_router", "143.195.0.1", "0", hs.clone()),
        );
        hosts.insert(
            "dm42".to_string(),
            mkhost("dm42", "198.178.229.42", "198.178.229.1", uun.clone()),
        );
        hosts.insert(
            "dm43".to_string(),
            mkhost("dm43", "198.178.229.43", "198.178.229.1", uun.clone()),
        );

        upstream.connect(router.interface(default_id));
        upstream.connect(hosts["default_router"].interface());

        eth0_applesauce.connect(router.interface(eth0_id));
        eth0_applesauce.connect(hosts["applesauce"].interface());

        eth2_cherrypie.connect(router.interface(eth2_id));
        eth2_cherrypie.connect(hosts["cherrypie"].interface());

        uun.connect(router.interface(uun3_id));
        uun.connect(hosts["dm42"].interface());
        uun.connect(hosts["dm43"].interface());

        hs.connect(router.interface(hs4_id));
        hs.connect(hosts["hs_router"].interface());

        router.add_route(ip("10.0.0.0"), 8, None, eth0_id);
        router.add_route(ip("172.16.0.0"), 16, None, eth1_id);
        router.add_route(ip("192.168.0.0"), 24, None, eth2_id);
        router.add_route(
            ip("0.0.0.0"),
            0,
            Some(hosts["default_router"].my_address.clone()),
            default_id,
        );
        router.add_route(ip("198.178.229.0"), 24, None, uun3_id);
        router.add_route(
            ip("143.195.0.0"),
            17,
            Some(hosts["hs_router"].my_address.clone()),
            hs4_id,
        );
        router.add_route(
            ip("143.195.128.0"),
            18,
            Some(hosts["hs_router"].my_address.clone()),
            hs4_id,
        );
        router.add_route(
            ip("143.195.192.0"),
            19,
            Some(hosts["hs_router"].my_address.clone()),
            hs4_id,
        );
        router.add_route(
            ip("128.30.76.255"),
            16,
            Some(Address::from_ip_port("128.30.0.1", 0).unwrap()),
            mit5_id,
        );

        Network {
            router,
            segments,
            hosts,
            default_id,
            eth0_id,
            eth1_id,
            eth2_id,
            uun3_id,
            hs4_id,
            mit5_id,
        }
    }

    fn simulate(&mut self, rd: &mut imp::util::random::Random) {
        let _ = rd;
        for _ in 0..256 {
            self.router.route();
            for seg in &self.segments {
                seg.run();
            }
        }

        for (_, host) in self.hosts.iter_mut() {
            host.check();
        }
    }

    fn host(&mut self, name: &str) -> &mut Host {
        self.hosts
            .get_mut(name)
            .unwrap_or_else(|| panic!("unknown host: {name}"))
    }
}

fn network_simulator(rd: &mut imp::util::random::Random) {
    eprintln!("\x1b[32;1mConstructing network.\x1b[m");

    let mut network = Network::new(rd);

    println!("\x1b[32;1m\n\nTesting traffic between two ordinary hosts (applesauce to cherrypie)...\x1b[m\n");
    {
        let mut dgram_sent = network
            .host("applesauce")
            .send_to(&Address::from_ip_port("192.168.0.2", 0).unwrap(), rd);
        dgram_sent.header.ttl -= 1;
        dgram_sent.header.compute_checksum();
        network.host("cherrypie").expect(dgram_sent);
        network.simulate(rd);
    }

    println!("\x1b[32;1m\n\nTesting traffic between two ordinary hosts (cherrypie to applesauce)...\x1b[m\n");
    {
        let mut dgram_sent = network
            .host("cherrypie")
            .send_to(&Address::from_ip_port("10.0.0.2", 0).unwrap(), rd);
        dgram_sent.header.ttl -= 1;
        dgram_sent.header.compute_checksum();
        network.host("applesauce").expect(dgram_sent);
        network.simulate(rd);
    }

    println!("\x1b[32;1m\n\nTesting a few datagrams between applesauce and cherrypie...\x1b[m\n");
    {
        for _ in 0..10 {
            let mut dgram_sent = network
                .host("applesauce")
                .send_to(&Address::from_ip_port("192.168.0.2", 0).unwrap(), rd);
            dgram_sent.header.ttl -= 1;
            dgram_sent.header.compute_checksum();
            network.host("cherrypie").expect(dgram_sent);
        }
        network.simulate(rd);
    }

    println!("\x1b[32;1m\n\nTesting applesauce sending to the Internet.\x1b[m\n");
    {
        let mut dgram_sent = network
            .host("applesauce")
            .send_to(&Address::from_ip_port("1.2.3.4", 0).unwrap(), rd);
        dgram_sent.header.ttl -= 1;
        dgram_sent.header.compute_checksum();
        network.host("default_router").expect(dgram_sent);
        network.simulate(rd);
    }

    println!("\x1b[32;1m\n\nTesting sending to the HS network and Internet.\x1b[m\n");
    {
        let mut dgram_sent = network
            .host("applesauce")
            .send_to(&Address::from_ip_port("143.195.131.17", 0).unwrap(), rd);
        dgram_sent.header.ttl -= 1;
        dgram_sent.header.compute_checksum();
        network.host("hs_router").expect(dgram_sent);
        network.simulate(rd);

        let mut dgram_sent = network
            .host("cherrypie")
            .send_to(&Address::from_ip_port("143.195.193.52", 0).unwrap(), rd);
        dgram_sent.header.ttl -= 1;
        dgram_sent.header.compute_checksum();
        network.host("hs_router").expect(dgram_sent);
        network.simulate(rd);

        let mut dgram_sent = network
            .host("cherrypie")
            .send_to(&Address::from_ip_port("143.195.223.255", 0).unwrap(), rd);
        dgram_sent.header.ttl -= 1;
        dgram_sent.header.compute_checksum();
        network.host("hs_router").expect(dgram_sent);
        network.simulate(rd);

        let mut dgram_sent = network
            .host("cherrypie")
            .send_to(&Address::from_ip_port("143.195.224.0", 0).unwrap(), rd);
        dgram_sent.header.ttl -= 1;
        dgram_sent.header.compute_checksum();
        network.host("default_router").expect(dgram_sent);
        network.simulate(rd);
    }

    println!("\x1b[32;1m\n\nTesting two hosts on the same network (dm42 to dm43)...\x1b[m\n");
    {
        let mut dgram_sent = network
            .host("dm42")
            .send_to(&Address::from_ip_port("198.178.229.43", 0).unwrap(), rd);
        dgram_sent.header.ttl -= 1;
        dgram_sent.header.compute_checksum();
        network.host("dm43").expect(dgram_sent);
        network.simulate(rd);
    }

    println!("\x1b[32;1m\n\nTesting TTL expiration...\x1b[m\n");
    {
        let dgram_sent = network.host("applesauce").send_to_with_ttl(
            &Address::from_ip_port("1.2.3.4", 0).unwrap(),
            1,
            rd,
        );
        network.simulate(rd);
        let _ = dgram_sent;

        let _dgram_sent = network.host("applesauce").send_to_with_ttl(
            &Address::from_ip_port("1.2.3.4", 0).unwrap(),
            0,
            rd,
        );
        network.simulate(rd);
    }

    // test credit: thanawan, rishirv, devanshu
    println!("\x1b[32;1m\n\nTesting network with no default route...\x1b[m\n");
    {
        let mut router = Router::new();
        let addr0 = random_router_ethernet_address(rd);
        let addr1 = random_router_ethernet_address(rd);
        let addr2 = random_router_ethernet_address(rd);

        let frames0 = network_interface_test_harness::FramesOut::new();
        let frames1 = network_interface_test_harness::FramesOut::new();
        let frames2 = network_interface_test_harness::FramesOut::new();

        let eth0 = Arc::new(Mutex::new(NetworkInterface::new(
            "eth0",
            frames0.clone(),
            addr0,
            Address::from_ip_port("18.241.0.1", 0).unwrap(),
        )));
        let eth1 = Arc::new(Mutex::new(NetworkInterface::new(
            "eth1",
            frames1.clone(),
            addr1,
            Address::from_ip_port("10.0.0.1", 0).unwrap(),
        )));
        let eth2 = Arc::new(Mutex::new(NetworkInterface::new(
            "eth2",
            frames2.clone(),
            addr2,
            Address::from_ip_port("192.168.0.1", 0).unwrap(),
        )));

        router.add_interface(eth0);
        let eth1_id = router.add_interface(eth1);
        let eth2_id = router.add_interface(eth2);

        router.add_route(ip("10.0.0.0"), 8, None, eth1_id);

        let mut dg1 = InternetDatagram::default();
        dg1.header.len = 20;
        dg1.header.ttl = 64;
        dg1.header.src = ip("192.168.0.2");
        dg1.header.dst = ip("10.0.0.5");
        dg1.header.compute_checksum();

        let incoming = random_host_ethernet_address(rd);
        router
            .interface(eth2_id)
            .lock()
            .unwrap()
            .recv_frame(EthernetFrame {
                header: EthernetHeader {
                    dst: addr2,
                    src: incoming,
                    type_: EthernetHeader::TYPE_IPv4,
                },
                payload: serialize(&dg1),
            });

        router.route();

        frames1
            .expect_frame()
            .ok()
            .expect("should have sent an ARP request frame");
        if !frames0.is_empty() || !frames1.is_empty() || !frames2.is_empty() {
            panic!("router sent an unexpected frame (after the expected ARP request)");
        }

        let mut dg2 = InternetDatagram::default();
        dg2.header.len = 20;
        dg2.header.ttl = 64;
        dg2.header.src = ip("192.168.0.2");
        dg2.header.dst = ip("18.241.0.5");
        dg2.header.compute_checksum();

        let incoming = random_host_ethernet_address(rd);
        router
            .interface(eth2_id)
            .lock()
            .unwrap()
            .recv_frame(EthernetFrame {
                header: EthernetHeader {
                    dst: addr2,
                    src: incoming,
                    type_: EthernetHeader::TYPE_IPv4,
                },
                payload: serialize(&dg2),
            });

        router.route();

        if !frames0.is_empty() || !frames1.is_empty() || !frames2.is_empty() {
            panic!(
                "router sent an unexpected frame (datagram should have been dropped because there is no \
                 matching route)"
            );
        }
    }

    println!("\n\n\x1b[32;1mCongratulations! All datagrams were routed successfully.\x1b[m\n");
}

#[test]
fn router() {
    let mut rd = get_random_engine();
    network_simulator(&mut rd);
}
