//! Port of `tests/net_interface.cc`.

mod common;
mod network_interface_test_harness;

use std::panic::{catch_unwind, AssertUnwindSafe};

use imp::util::arp_message::ARPMessage;
use imp::util::ethernet::{EthernetAddress, EthernetFrame, EthernetHeader, ETHERNET_BROADCAST};
use imp::util::ipv4::InternetDatagram;
use imp::util::parser::serialize;
use imp::util::random::get_random_engine;
use imp::util::socket::Address;
use network_interface_test_harness::*;

fn random_private_ethernet_address(rd: &mut imp::util::random::Random) -> EthernetAddress {
    let mut addr: EthernetAddress = [0; 6];
    for byte in &mut addr {
        *byte = rd.next() as u8; // use a random local Ethernet address
    }
    addr[0] |= 0x02; // "10" in last two binary digits marks a private Ethernet address
    addr[0] &= 0xfe;
    addr
}

fn make_datagram(src_ip: &str, dst_ip: &str) -> InternetDatagram {
    let mut dgram = InternetDatagram::default();
    dgram.header.src = Address::from_ip_port(src_ip, 0).unwrap().ipv4_numeric();
    dgram.header.dst = Address::from_ip_port(dst_ip, 0).unwrap().ipv4_numeric();
    dgram.payload = b"hello".to_vec();
    dgram.header.len = (dgram.header.hlen as u16) * 4 + dgram.payload.len() as u16;
    dgram.header.compute_checksum();
    dgram
}

fn make_arp(
    opcode: u16,
    sender_ethernet_address: EthernetAddress,
    sender_ip_address: &str,
    target_ethernet_address: EthernetAddress,
    target_ip_address: &str,
) -> ARPMessage {
    let mut arp = ARPMessage::default();
    arp.opcode = opcode;
    arp.sender_ethernet_address = sender_ethernet_address;
    arp.sender_ip_address = Address::from_ip_port(sender_ip_address, 0)
        .unwrap()
        .ipv4_numeric();
    arp.target_ethernet_address = target_ethernet_address;
    arp.target_ip_address = Address::from_ip_port(target_ip_address, 0)
        .unwrap()
        .ipv4_numeric();
    arp
}

fn make_frame(
    src: EthernetAddress,
    dst: EthernetAddress,
    type_: u16,
    payload: Vec<u8>,
) -> EthernetFrame {
    let mut frame = EthernetFrame::default();
    frame.header.src = src;
    frame.header.dst = dst;
    frame.header.type_ = type_;
    frame.payload = payload;
    frame
}

#[test]
fn net_interface() {
    let mut rd = get_random_engine();

    {
        let local_eth = random_private_ethernet_address(&mut rd);
        let mut test = NetworkInterfaceTestHarness::new(
            "typical ARP workflow",
            local_eth,
            Address::from_ip_port("4.3.2.1", 0).unwrap(),
        );

        let datagram = make_datagram("5.6.7.8", "13.12.11.10");
        test.execute(&SendDatagram::new(
            datagram.clone(),
            Address::from_ip_port("192.168.0.1", 0).unwrap(),
        ));

        // outgoing datagram should result in an ARP request
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                local_eth,
                "4.3.2.1",
                [0; 6],
                "192.168.0.1",
            )),
        )));
        test.execute(&ExpectNoFrame);
        let target_eth = random_private_ethernet_address(&mut rd);

        test.execute(&Tick(800));
        test.execute(&ExpectNoFrame);

        // ARP reply should result in the queued datagram getting sent
        test.execute(&ReceiveFrame::new(make_frame(
            target_eth,
            local_eth,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REPLY,
                target_eth,
                "192.168.0.1",
                local_eth,
                "4.3.2.1",
            )),
        )));

        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            target_eth,
            EthernetHeader::TYPE_IPv4,
            serialize(&datagram),
        )));
        test.execute(&ExpectNoFrame);

        // any IP reply directed for our Ethernet address should be passed up the stack
        let reply_datagram = make_datagram("13.12.11.10", "5.6.7.8");
        test.execute(&ReceiveFrame::with_expected(
            make_frame(
                target_eth,
                local_eth,
                EthernetHeader::TYPE_IPv4,
                serialize(&reply_datagram),
            ),
            reply_datagram.clone(),
        ));
        test.execute(&ExpectNoFrame);

        // incoming frames to another Ethernet address (not ours) should be ignored
        let another_eth: EthernetAddress = [1, 1, 1, 1, 1, 1];
        test.execute(&ReceiveFrame::new(make_frame(
            target_eth,
            another_eth,
            EthernetHeader::TYPE_IPv4,
            serialize(&reply_datagram),
        )));
    }

    {
        let local_eth = random_private_ethernet_address(&mut rd);
        let remote_eth = random_private_ethernet_address(&mut rd);
        let mut test = NetworkInterfaceTestHarness::new(
            "reply to ARP request",
            local_eth,
            Address::from_ip_port("5.5.5.5", 0).unwrap(),
        );
        test.execute(&ReceiveFrame::new(make_frame(
            remote_eth,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                remote_eth,
                "10.0.1.1",
                [0; 6],
                "7.7.7.7",
            )),
        )));
        test.execute(&ExpectNoFrame);
        test.execute(&ReceiveFrame::new(make_frame(
            remote_eth,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                remote_eth,
                "10.0.1.1",
                [0; 6],
                "5.5.5.5",
            )),
        )));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            remote_eth,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REPLY,
                local_eth,
                "5.5.5.5",
                remote_eth,
                "10.0.1.1",
            )),
        )));
        test.execute(&ExpectNoFrame);
    }

    {
        let local_eth = random_private_ethernet_address(&mut rd);
        let remote_eth = random_private_ethernet_address(&mut rd);
        let mut test = NetworkInterfaceTestHarness::new(
            "learn from ARP request",
            local_eth,
            Address::from_ip_port("5.5.5.5", 0).unwrap(),
        );
        test.execute(&ReceiveFrame::new(make_frame(
            remote_eth,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                remote_eth,
                "10.0.1.1",
                [0; 6],
                "5.5.5.5",
            )),
        )));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            remote_eth,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REPLY,
                local_eth,
                "5.5.5.5",
                remote_eth,
                "10.0.1.1",
            )),
        )));
        test.execute(&ExpectNoFrame);

        let datagram = make_datagram("5.6.7.8", "13.12.11.10");
        test.execute(&SendDatagram::new(
            datagram.clone(),
            Address::from_ip_port("10.0.1.1", 0).unwrap(),
        ));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            remote_eth,
            EthernetHeader::TYPE_IPv4,
            serialize(&datagram),
        )));
        test.execute(&ExpectNoFrame);
    }

    {
        let local_eth = random_private_ethernet_address(&mut rd);
        let mut test = NetworkInterfaceTestHarness::new(
            "pending mappings last five seconds",
            local_eth,
            Address::from_ip_port("1.2.3.4", 0).unwrap(),
        );

        test.execute(&SendDatagram::new(
            make_datagram("5.6.7.8", "13.12.11.10"),
            Address::from_ip_port("10.0.0.1", 0).unwrap(),
        ));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                local_eth,
                "1.2.3.4",
                [0; 6],
                "10.0.0.1",
            )),
        )));
        test.execute(&ExpectNoFrame);
        test.execute(&Tick(4990));
        test.execute(&SendDatagram::new(
            make_datagram("17.17.17.17", "18.18.18.18"),
            Address::from_ip_port("10.0.0.1", 0).unwrap(),
        ));
        test.execute(&ExpectNoFrame);
        test.execute(&Tick(20));
        // pending mapping should now expire
        test.execute(&SendDatagram::new(
            make_datagram("42.41.40.39", "13.12.11.10"),
            Address::from_ip_port("10.0.0.1", 0).unwrap(),
        ));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                local_eth,
                "1.2.3.4",
                [0; 6],
                "10.0.0.1",
            )),
        )));
        test.execute(&ExpectNoFrame);
    }

    {
        let local_eth = random_private_ethernet_address(&mut rd);
        let mut test = NetworkInterfaceTestHarness::new(
            "active mappings last 30 seconds",
            local_eth,
            Address::from_ip_port("4.3.2.1", 0).unwrap(),
        );

        let datagram = make_datagram("5.6.7.8", "13.12.11.10");
        let datagram2 = make_datagram("5.6.7.8", "13.12.11.11");
        let datagram3 = make_datagram("5.6.7.8", "13.12.11.12");
        let datagram4 = make_datagram("5.6.7.8", "13.12.11.13");
        let datagram5 = make_datagram("5.6.7.8", "13.12.11.14");

        test.execute(&SendDatagram::new(
            datagram.clone(),
            Address::from_ip_port("192.168.0.1", 0).unwrap(),
        ));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                local_eth,
                "4.3.2.1",
                [0; 6],
                "192.168.0.1",
            )),
        )));
        let target_eth = random_private_ethernet_address(&mut rd);
        test.execute(&ReceiveFrame::new(make_frame(
            target_eth,
            local_eth,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REPLY,
                target_eth,
                "192.168.0.1",
                local_eth,
                "4.3.2.1",
            )),
        )));

        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            target_eth,
            EthernetHeader::TYPE_IPv4,
            serialize(&datagram),
        )));
        test.execute(&ExpectNoFrame);

        // try after 10 seconds -- no ARP should be generated
        test.execute(&Tick(10000));
        test.execute(&SendDatagram::new(
            datagram2.clone(),
            Address::from_ip_port("192.168.0.1", 0).unwrap(),
        ));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            target_eth,
            EthernetHeader::TYPE_IPv4,
            serialize(&datagram2),
        )));
        test.execute(&ExpectNoFrame);

        // another 10 seconds -- no ARP should be generated
        test.execute(&Tick(10000));
        test.execute(&SendDatagram::new(
            datagram3.clone(),
            Address::from_ip_port("192.168.0.1", 0).unwrap(),
        ));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            target_eth,
            EthernetHeader::TYPE_IPv4,
            serialize(&datagram3),
        )));
        test.execute(&ExpectNoFrame);

        // after another 11 seconds, need to ARP again
        test.execute(&Tick(11000));
        test.execute(&SendDatagram::new(
            datagram4.clone(),
            Address::from_ip_port("192.168.0.1", 0).unwrap(),
        ));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                local_eth,
                "4.3.2.1",
                [0; 6],
                "192.168.0.1",
            )),
        )));
        test.execute(&ExpectNoFrame);

        // should not generate ARP message because original request still pending
        // test credit: Matt Reed
        test.execute(&Tick(4900));
        test.execute(&SendDatagram::new(
            datagram5.clone(),
            Address::from_ip_port("192.168.0.1", 0).unwrap(),
        ));
        test.execute(&ExpectNoFrame);

        // ARP reply again
        let new_target_eth = random_private_ethernet_address(&mut rd);
        test.execute(&ReceiveFrame::new(make_frame(
            new_target_eth,
            local_eth,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REPLY,
                new_target_eth,
                "192.168.0.1",
                local_eth,
                "4.3.2.1",
            )),
        )));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            new_target_eth,
            EthernetHeader::TYPE_IPv4,
            serialize(&datagram4),
        )));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            new_target_eth,
            EthernetHeader::TYPE_IPv4,
            serialize(&datagram5),
        )));
        test.execute(&ExpectNoFrame);
    }

    {
        let local_eth = random_private_ethernet_address(&mut rd);
        let remote_eth1 = random_private_ethernet_address(&mut rd);
        let remote_eth2 = random_private_ethernet_address(&mut rd);
        let mut test = NetworkInterfaceTestHarness::new(
            "different ARP mappings are independent",
            local_eth,
            Address::from_ip_port("10.0.0.1", 0).unwrap(),
        );

        // first ARP mapping
        test.execute(&ReceiveFrame::new(make_frame(
            remote_eth1,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                remote_eth1,
                "10.0.0.5",
                [0; 6],
                "10.0.0.1",
            )),
        )));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            remote_eth1,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REPLY,
                local_eth,
                "10.0.0.1",
                remote_eth1,
                "10.0.0.5",
            )),
        )));
        test.execute(&ExpectNoFrame);

        test.execute(&Tick(15000));

        // second ARP mapping
        test.execute(&ReceiveFrame::new(make_frame(
            remote_eth2,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                remote_eth2,
                "10.0.0.19",
                [0; 6],
                "10.0.0.1",
            )),
        )));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            remote_eth2,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REPLY,
                local_eth,
                "10.0.0.1",
                remote_eth2,
                "10.0.0.19",
            )),
        )));
        test.execute(&ExpectNoFrame);

        test.execute(&Tick(10000));

        // outgoing datagram to first destination
        let datagram = make_datagram("5.6.7.8", "13.12.11.10");
        test.execute(&SendDatagram::new(
            datagram.clone(),
            Address::from_ip_port("10.0.0.5", 0).unwrap(),
        ));

        // outgoing datagram to second destination
        let datagram2 = make_datagram("100.99.98.97", "4.10.4.10");
        test.execute(&SendDatagram::new(
            datagram2.clone(),
            Address::from_ip_port("10.0.0.19", 0).unwrap(),
        ));

        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            remote_eth1,
            EthernetHeader::TYPE_IPv4,
            serialize(&datagram),
        )));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            remote_eth2,
            EthernetHeader::TYPE_IPv4,
            serialize(&datagram2),
        )));
        test.execute(&ExpectNoFrame);

        test.execute(&Tick(5010));

        // outgoing datagram to second destination (mapping still alive)
        let datagram3 = make_datagram("150.140.130.120", "144.144.144.144");
        test.execute(&SendDatagram::new(
            datagram3.clone(),
            Address::from_ip_port("10.0.0.19", 0).unwrap(),
        ));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            remote_eth2,
            EthernetHeader::TYPE_IPv4,
            serialize(&datagram3),
        )));
        test.execute(&ExpectNoFrame);

        // outgoing datagram to second destination (mapping has expired)
        let datagram4 = make_datagram("244.244.244.244", "3.3.3.3");
        test.execute(&SendDatagram::new(
            datagram4,
            Address::from_ip_port("10.0.0.5", 0).unwrap(),
        ));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                local_eth,
                "10.0.0.1",
                [0; 6],
                "10.0.0.5",
            )),
        )));
        test.execute(&ExpectNoFrame);
    }

    // test credit: Matthew Harvill
    {
        let local_eth = random_private_ethernet_address(&mut rd);
        let target_eth1 = random_private_ethernet_address(&mut rd);
        let target_eth2 = random_private_ethernet_address(&mut rd);

        let mut test = NetworkInterfaceTestHarness::new(
            "pending datagrams sent to correct dst when ARP replies received out-of-order",
            local_eth,
            Address::from_ip_port("4.3.2.1", 0).unwrap(),
        );

        let datagram1 = make_datagram("5.6.7.8", "13.12.11.10");
        let datagram2 = make_datagram("5.6.7.8", "13.12.11.11");

        // Try to send datagram1, but we don't know target_eth1 yet, so send ARP request to get it
        test.execute(&SendDatagram::new(
            datagram1.clone(),
            Address::from_ip_port("192.168.0.1", 0).unwrap(),
        ));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                local_eth,
                "4.3.2.1",
                [0; 6],
                "192.168.0.1",
            )),
        )));

        // Try to send datagram2, but we don't know target_eth2 yet, so send ARP request to get it
        test.execute(&SendDatagram::new(
            datagram2.clone(),
            Address::from_ip_port("192.168.0.2", 0).unwrap(),
        ));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                local_eth,
                "4.3.2.1",
                [0; 6],
                "192.168.0.2",
            )),
        )));

        // Receive ARP reply from target_eth2 first; make sure to send datagram2, not datagram1
        test.execute(&ReceiveFrame::new(make_frame(
            target_eth2,
            local_eth,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REPLY,
                target_eth2,
                "192.168.0.2",
                local_eth,
                "4.3.2.1",
            )),
        )));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            target_eth2,
            EthernetHeader::TYPE_IPv4,
            serialize(&datagram2),
        )));
        test.execute(&ExpectNoFrame);

        // Receive ARP reply from target_eth1 next, make sure we send datagram1
        test.execute(&ReceiveFrame::new(make_frame(
            target_eth1,
            local_eth,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REPLY,
                target_eth1,
                "192.168.0.1",
                local_eth,
                "4.3.2.1",
            )),
        )));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            target_eth1,
            EthernetHeader::TYPE_IPv4,
            serialize(&datagram1),
        )));
        test.execute(&ExpectNoFrame);
    }

    // test credit: Matthew Harvill
    {
        let local_eth = random_private_ethernet_address(&mut rd);
        let target_eth = random_private_ethernet_address(&mut rd);

        let mut test = NetworkInterfaceTestHarness::new(
            "multiple pending datagrams sent when ARP reply received",
            local_eth,
            Address::from_ip_port("4.3.2.1", 0).unwrap(),
        );

        let datagram1 = make_datagram("5.6.7.8", "13.12.11.10");
        let datagram2 = make_datagram("5.6.7.8", "13.12.11.11");
        let datagram3 = make_datagram("5.6.7.8", "13.12.11.12");

        // Try to send all datagrams, but we don't know target_eth yet, so should send ARP request to get it
        test.execute(&SendDatagram::new(
            datagram1.clone(),
            Address::from_ip_port("192.168.0.1", 0).unwrap(),
        ));
        test.execute(&SendDatagram::new(
            datagram2.clone(),
            Address::from_ip_port("192.168.0.1", 0).unwrap(),
        ));
        test.execute(&SendDatagram::new(
            datagram3.clone(),
            Address::from_ip_port("192.168.0.1", 0).unwrap(),
        ));

        // Should have sent an ARP request to get target_eth
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                local_eth,
                "4.3.2.1",
                [0; 6],
                "192.168.0.1",
            )),
        )));
        test.execute(&ExpectNoFrame);

        // Receive ARP reply from target_eth next, and make sure we respond by sending all datagrams
        test.execute(&ReceiveFrame::new(make_frame(
            target_eth,
            local_eth,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REPLY,
                target_eth,
                "192.168.0.1",
                local_eth,
                "4.3.2.1",
            )),
        )));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            target_eth,
            EthernetHeader::TYPE_IPv4,
            serialize(&datagram1),
        )));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            target_eth,
            EthernetHeader::TYPE_IPv4,
            serialize(&datagram2),
        )));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            target_eth,
            EthernetHeader::TYPE_IPv4,
            serialize(&datagram3),
        )));
        test.execute(&ExpectNoFrame);
    }

    // test credit: Tanmay Garg
    {
        let local_eth = random_private_ethernet_address(&mut rd);
        let remote_eth = random_private_ethernet_address(&mut rd);
        let datagram1 = make_datagram("5.6.7.8", "13.12.11.10");
        let datagram2 = make_datagram("5.6.7.8", "13.12.11.11");

        let mut test = NetworkInterfaceTestHarness::new(
            "update timestamp for ARP mapping if in map already",
            local_eth,
            Address::from_ip_port("100.5.100.5", 0).unwrap(),
        );

        // receive ARP request
        test.execute(&ReceiveFrame::new(make_frame(
            remote_eth,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                remote_eth,
                "144.144.144.144",
                [0; 6],
                "100.5.100.5",
            )),
        )));

        // send ARP reply which does not reach destination
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            remote_eth,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REPLY,
                local_eth,
                "100.5.100.5",
                remote_eth,
                "144.144.144.144",
            )),
        )));
        test.execute(&ExpectNoFrame);

        // just more than 5 seconds pass
        test.execute(&Tick(5001));

        // receive same ARP request and update mapping timestamp
        test.execute(&ReceiveFrame::new(make_frame(
            remote_eth,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                remote_eth,
                "144.144.144.144",
                [0; 6],
                "100.5.100.5",
            )),
        )));

        // send same arp reply again
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            remote_eth,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REPLY,
                local_eth,
                "100.5.100.5",
                remote_eth,
                "144.144.144.144",
            )),
        )));
        test.execute(&ExpectNoFrame);

        // 25 seconds pass
        test.execute(&Tick(25000));

        // expect mapping to not be expired (25 sec since updated timestamp)
        test.execute(&SendDatagram::new(
            datagram1.clone(),
            Address::from_ip_port("144.144.144.144", 0).unwrap(),
        ));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            remote_eth,
            EthernetHeader::TYPE_IPv4,
            serialize(&datagram1),
        )));
        test.execute(&ExpectNoFrame);

        // just more than 5 seconds pass
        test.execute(&Tick(5001));

        // expect mapping to be expired now (30.001 sec since updated timestamp)
        test.execute(&SendDatagram::new(
            datagram2,
            Address::from_ip_port("144.144.144.144", 0).unwrap(),
        ));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                local_eth,
                "100.5.100.5",
                [0; 6],
                "144.144.144.144",
            )),
        )));
        test.execute(&ExpectNoFrame);
    }

    // test credit: Josselin Somerville Roberts
    {
        let local_eth = random_private_ethernet_address(&mut rd);
        let mut test = NetworkInterfaceTestHarness::new(
            "Two datagrams sent before ARP response",
            local_eth,
            Address::from_ip_port("4.3.2.1", 0).unwrap(),
        );

        // Send first datagram
        let datagram = make_datagram("5.6.7.8", "13.12.11.10");
        test.execute(&SendDatagram::new(
            datagram.clone(),
            Address::from_ip_port("192.168.0.1", 0).unwrap(),
        ));

        // outgoing datagram should result in an ARP request
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                local_eth,
                "4.3.2.1",
                [0; 6],
                "192.168.0.1",
            )),
        )));
        test.execute(&ExpectNoFrame);
        let target_eth = random_private_ethernet_address(&mut rd);

        // Resend a second time a datagram
        // This should not result in an ARP request
        test.execute(&SendDatagram::new(
            datagram.clone(),
            Address::from_ip_port("192.168.0.1", 0).unwrap(),
        ));
        test.execute(&ExpectNoFrame);

        // ARP reply should result in the queued datagram getting sent
        test.execute(&ReceiveFrame::new(make_frame(
            target_eth,
            local_eth,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REPLY,
                target_eth,
                "192.168.0.1",
                local_eth,
                "4.3.2.1",
            )),
        )));

        // Should receive the two queued datagrams
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            target_eth,
            EthernetHeader::TYPE_IPv4,
            serialize(&datagram),
        )));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            target_eth,
            EthernetHeader::TYPE_IPv4,
            serialize(&datagram),
        )));
        test.execute(&ExpectNoFrame);
    }

    // test credit: Josselin Somerville Roberts
    {
        let local_eth = random_private_ethernet_address(&mut rd);
        let mut test = NetworkInterfaceTestHarness::new(
            "Pending datagrams dropped when pending request expires",
            local_eth,
            Address::from_ip_port("4.3.2.1", 0).unwrap(),
        );

        // Send first datagram
        let datagram = make_datagram("5.6.7.8", "13.12.11.10");
        test.execute(&SendDatagram::new(
            datagram.clone(),
            Address::from_ip_port("192.168.0.1", 0).unwrap(),
        ));

        // outgoing datagram should result in an ARP request
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                local_eth,
                "4.3.2.1",
                [0; 6],
                "192.168.0.1",
            )),
        )));
        test.execute(&ExpectNoFrame);
        let target_eth = random_private_ethernet_address(&mut rd);

        // Send another datagram after some delay
        test.execute(&Tick(5100));
        test.execute(&SendDatagram::new(
            datagram.clone(),
            Address::from_ip_port("192.168.0.1", 0).unwrap(),
        ));

        // outgoing datagram should result in a new ARP request
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                local_eth,
                "4.3.2.1",
                [0; 6],
                "192.168.0.1",
            )),
        )));
        test.execute(&ExpectNoFrame);

        // ARP reply should result in the queued datagram getting sent
        test.execute(&ReceiveFrame::new(make_frame(
            target_eth,
            local_eth,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REPLY,
                target_eth,
                "192.168.0.1",
                local_eth,
                "4.3.2.1",
            )),
        )));

        // We should receive only the second queued datagram
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            target_eth,
            EthernetHeader::TYPE_IPv4,
            serialize(&datagram),
        )));
        test.execute(&ExpectNoFrame);
    }

    // Test credit: Shiva Khanna Yamamoto
    {
        let local_eth = random_private_ethernet_address(&mut rd);
        let mut test = NetworkInterfaceTestHarness::new(
            "ARP replies trigger correct Ethernet frame",
            local_eth,
            Address::from_ip_port("5.5.5.5", 0).unwrap(),
        );

        let mut dst_suffix = 1i64;
        let mut dst_suffix_2 = 1i64;
        let mut dst_suffix_3 = 1i64;

        for _ in 0..50 {
            // call send_datagram expecting two ARP requests
            let datagram_1 = make_datagram("5.6.7.8", &format!("14.12.11.{dst_suffix_2}"));
            let datagram_2 = make_datagram("5.6.7.8", &format!("14.12.11.{}", dst_suffix_2 + 1));
            test.execute(&SendDatagram::new(
                datagram_1,
                Address::from_ip_port(&format!("192.168.0.{dst_suffix_3}"), 0).unwrap(),
            ));
            test.execute(&SendDatagram::new(
                datagram_2.clone(),
                Address::from_ip_port(&format!("192.168.0.{}", dst_suffix_3 + 1), 0).unwrap(),
            ));
            test.execute(&ExpectFrame::new(make_frame(
                local_eth,
                ETHERNET_BROADCAST,
                EthernetHeader::TYPE_ARP,
                serialize(&make_arp(
                    ARPMessage::OPCODE_REQUEST,
                    local_eth,
                    "5.5.5.5",
                    [0; 6],
                    &format!("192.168.0.{dst_suffix_3}"),
                )),
            )));
            test.execute(&ExpectFrame::new(make_frame(
                local_eth,
                ETHERNET_BROADCAST,
                EthernetHeader::TYPE_ARP,
                serialize(&make_arp(
                    ARPMessage::OPCODE_REQUEST,
                    local_eth,
                    "5.5.5.5",
                    [0; 6],
                    &format!("192.168.0.{}", dst_suffix_3 + 1),
                )),
            )));

            // call recv_frame once, expecting only one ARP Reply followed by transmission of the
            // correct Ethernet Frame
            let target_eth = random_private_ethernet_address(&mut rd);
            test.execute(&ReceiveFrame::new(make_frame(
                target_eth,
                local_eth,
                EthernetHeader::TYPE_ARP,
                serialize(&make_arp(
                    ARPMessage::OPCODE_REPLY,
                    target_eth,
                    &format!("192.168.0.{}", dst_suffix_3 + 1),
                    local_eth,
                    "5.5.5.5",
                )),
            )));
            test.execute(&ExpectFrame::new(make_frame(
                local_eth,
                target_eth,
                EthernetHeader::TYPE_IPv4,
                serialize(&datagram_2),
            )));
            test.execute(&ExpectNoFrame);

            // change destination addrs
            dst_suffix += 2;
            dst_suffix_2 += 2;
            dst_suffix_3 += 2;
        }
        let _ = dst_suffix;
    }

    // Test credit: Raymond Llata / Aditi Bhaskar
    // The implementation may send the ARP reply before or after flushing the
    // queued datagrams (the C++ test catches the first failure and retries
    // with the alternative order).
    let option_one = catch_unwind(AssertUnwindSafe(|| {
        let local_eth = random_private_ethernet_address(&mut rd);
        let mut test = NetworkInterfaceTestHarness::new(
            "Test OPTION I: learning mapping from an ARP request results in releasing datagram queue \
             (option with ARP reply sent first)",
            local_eth,
            Address::from_ip_port("4.3.2.1", 0).unwrap(),
        );

        let datagram = make_datagram("5.6.7.8", "13.12.11.10");
        test.execute(&SendDatagram::new(
            datagram.clone(),
            Address::from_ip_port("192.168.0.1", 0).unwrap(),
        ));

        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                local_eth,
                "4.3.2.1",
                [0; 6],
                "192.168.0.1",
            )),
        )));
        test.execute(&ExpectNoFrame);
        let target_eth = random_private_ethernet_address(&mut rd);

        test.execute(&SendDatagram::new(
            datagram.clone(),
            Address::from_ip_port("192.168.0.1", 0).unwrap(),
        ));
        test.execute(&ExpectNoFrame);

        test.execute(&ReceiveFrame::new(make_frame(
            target_eth,
            local_eth,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                target_eth,
                "192.168.0.1",
                [0; 6],
                "4.3.2.1",
            )),
        )));

        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            target_eth,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REPLY,
                local_eth,
                "4.3.2.1",
                target_eth,
                "192.168.0.1",
            )),
        )));

        // Should receive the two queued datagrams
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            target_eth,
            EthernetHeader::TYPE_IPv4,
            serialize(&datagram),
        )));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            target_eth,
            EthernetHeader::TYPE_IPv4,
            serialize(&datagram),
        )));

        test.execute(&ExpectNoFrame);
    }));

    if option_one.is_err() {
        // also permit alternative order (flush queued datagrams before ARP reply)
        let local_eth = random_private_ethernet_address(&mut rd);
        let mut test = NetworkInterfaceTestHarness::new(
            "Test OPTION II: learning mapping from an ARP request results in releasing datagram queue \
             (option with datagrams sent first)",
            local_eth,
            Address::from_ip_port("4.3.2.1", 0).unwrap(),
        );

        let datagram = make_datagram("5.6.7.8", "13.12.11.10");
        test.execute(&SendDatagram::new(
            datagram.clone(),
            Address::from_ip_port("192.168.0.1", 0).unwrap(),
        ));

        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                local_eth,
                "4.3.2.1",
                [0; 6],
                "192.168.0.1",
            )),
        )));
        test.execute(&ExpectNoFrame);
        let target_eth = random_private_ethernet_address(&mut rd);

        test.execute(&SendDatagram::new(
            datagram.clone(),
            Address::from_ip_port("192.168.0.1", 0).unwrap(),
        ));
        test.execute(&ExpectNoFrame);

        test.execute(&ReceiveFrame::new(make_frame(
            target_eth,
            local_eth,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                target_eth,
                "192.168.0.1",
                [0; 6],
                "4.3.2.1",
            )),
        )));

        // Should receive the two queued datagrams
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            target_eth,
            EthernetHeader::TYPE_IPv4,
            serialize(&datagram),
        )));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            target_eth,
            EthernetHeader::TYPE_IPv4,
            serialize(&datagram),
        )));

        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            target_eth,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REPLY,
                local_eth,
                "4.3.2.1",
                target_eth,
                "192.168.0.1",
            )),
        )));

        test.execute(&ExpectNoFrame);
    }

    // Test credit: Adam Lambert
    {
        let local_eth = random_private_ethernet_address(&mut rd);
        let mut test = NetworkInterfaceTestHarness::new(
            "Learn from broadcast ARP request not for our IP",
            local_eth,
            Address::from_ip_port("5.5.5.5", 0).unwrap(),
        );

        // Send a datagram to an unmapped address.
        let queued_dgram = make_datagram("5.5.5.5", "111.222.33.44");
        test.execute(&SendDatagram::new(
            queued_dgram.clone(),
            Address::from_ip_port("10.0.1.2", 0).unwrap(),
        ));
        // Expect an ARP request.
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                local_eth,
                "5.5.5.5",
                [0; 6],
                "10.0.1.2",
            )),
        )));
        test.execute(&ExpectNoFrame);

        // Receive an ARP request for an IP that isn't ours that contains a mapping we want to learn.
        let remote_eth = random_private_ethernet_address(&mut rd);
        let request_for_someone_else = make_arp(
            ARPMessage::OPCODE_REQUEST,
            remote_eth,
            "10.0.1.2",
            [0; 6],
            "10.0.1.3",
        );
        test.execute(&ReceiveFrame::new(make_frame(
            remote_eth,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&request_for_someone_else),
        )));

        // We expect the queued datagram to be sent.
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            remote_eth,
            EthernetHeader::TYPE_IPv4,
            serialize(&queued_dgram),
        )));
        test.execute(&ExpectNoFrame);

        // Send a datagram to the IP of the ARP request.
        let dgram = make_datagram("5.5.5.5", "99.99.99.99");
        test.execute(&SendDatagram::new(
            dgram.clone(),
            Address::from_ip_port("10.0.1.2", 0).unwrap(),
        ));

        // Expect that we still have learned the mapping.
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            remote_eth,
            EthernetHeader::TYPE_IPv4,
            serialize(&dgram),
        )));

        test.execute(&ExpectNoFrame);
    }

    // Test credit: Adam Lambert
    {
        let local_eth = random_private_ethernet_address(&mut rd);
        let mut test = NetworkInterfaceTestHarness::new(
            "Learn from broadcast ARP reply",
            local_eth,
            Address::from_ip_port("5.5.5.5", 0).unwrap(),
        );

        // Send a datagram to an unmapped address.
        let queued_dgram = make_datagram("5.5.5.5", "111.222.33.44");
        test.execute(&SendDatagram::new(
            queued_dgram.clone(),
            Address::from_ip_port("10.0.1.2", 0).unwrap(),
        ));
        // Expect an ARP request.
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                local_eth,
                "5.5.5.5",
                [0; 6],
                "10.0.1.2",
            )),
        )));
        test.execute(&ExpectNoFrame);

        // Receive an ARP reply for an IP that isn't ours that contains a mapping we want to learn.
        let remote_eth = random_private_ethernet_address(&mut rd);
        let reply_for_someone_else = make_arp(
            ARPMessage::OPCODE_REPLY,
            remote_eth,
            "10.0.1.2",
            local_eth,
            "10.0.1.3",
        );
        test.execute(&ReceiveFrame::new(make_frame(
            remote_eth,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&reply_for_someone_else),
        )));

        // We expect the queued datagram to be sent.
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            remote_eth,
            EthernetHeader::TYPE_IPv4,
            serialize(&queued_dgram),
        )));
        test.execute(&ExpectNoFrame);

        // Send a datagram to the IP of the ARP reply.
        let dgram = make_datagram("5.5.5.5", "99.99.99.99");
        test.execute(&SendDatagram::new(
            dgram.clone(),
            Address::from_ip_port("10.0.1.2", 0).unwrap(),
        ));

        // Expect that we still have learned the mapping.
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            remote_eth,
            EthernetHeader::TYPE_IPv4,
            serialize(&dgram),
        )));

        test.execute(&ExpectNoFrame);
    }

    // test credit: navgup
    {
        let eth_a = random_private_ethernet_address(&mut rd);
        let mut test = NetworkInterfaceTestHarness::new(
            "IP->Ethernet associations learned from ARP requests and replies both last for 30 seconds",
            eth_a,
            Address::from_ip_port("4.3.2.1", 0).unwrap(),
        );

        // create network interface B: Eth = B, IP = 192.168.0.1
        let eth_b = random_private_ethernet_address(&mut rd);
        let ip_b = Address::from_ip_port("192.168.0.1", 0).unwrap();

        // at t = 0s, A sends ARP request to B's IP
        test.execute(&SendDatagram::new(
            make_datagram("4.3.2.1", "192.168.0.1"),
            ip_b.clone(),
        ));
        test.execute(&ExpectFrame::new(make_frame(
            eth_a,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                eth_a,
                "4.3.2.1",
                [0; 6],
                "192.168.0.1",
            )),
        )));
        test.execute(&ExpectNoFrame);

        // at t = 10s, A receives ARP reply from B
        // B remembers A's mapping with initialization time t = 0s (b/c learned from the ARP request)
        // A remember's B's mapping with initialization time t = 10s (b/c learned from the ARP reply)
        test.execute(&Tick(10000));
        test.execute(&ReceiveFrame::new(make_frame(
            eth_b,
            eth_a,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REPLY,
                eth_b,
                "192.168.0.1",
                eth_a,
                "4.3.2.1",
            )),
        )));
        test.execute(&ExpectNoFrame);

        // at t = 35s, A sends an IPv4 datagram to B
        test.execute(&Tick(25000));
        let datagram = make_datagram("4.3.2.1", "192.168.0.1");
        test.execute(&SendDatagram::new(datagram.clone(), ip_b.clone()));
        // if A remembered B's mapping at the time of reply, this will be pass
        // if A used default value of t = 0 (for example) and didn't update, this would be fail
        test.execute(&ExpectFrame::new(make_frame(
            eth_a,
            eth_b,
            EthernetHeader::TYPE_IPv4,
            serialize(&datagram),
        )));
        test.execute(&ExpectNoFrame);
    }

    {
        // Aditi Bhaskar (aditijb@cs.stanford.edu)
        // Purpose: This case tests what happens when you get an ARP reply that you never requested.
        let local_eth = random_private_ethernet_address(&mut rd);
        let remote_eth = random_private_ethernet_address(&mut rd);
        let mut test = NetworkInterfaceTestHarness::new(
            "unrequested ARP reply",
            local_eth,
            Address::from_ip_port("5.5.5.5", 0).unwrap(),
        );

        // First, 10.0.1.1 replies to our local 5.5.5.5 with its ethernet address
        test.execute(&ReceiveFrame::new(make_frame(
            remote_eth,
            local_eth,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REPLY,
                remote_eth,
                "10.0.1.1",
                local_eth,
                "5.5.5.5",
            )),
        )));

        test.execute(&ExpectNoFrame);

        // A later-sent datagram doesn't crash the NetworkInterface
        let datagram = make_datagram("5.6.7.8", "13.12.11.10");
        test.execute(&SendDatagram::new(
            datagram,
            Address::from_ip_port("10.0.1.1", 0).unwrap(),
        ));
    }

    // test credit: Lara Franciulli
    {
        let local_eth = random_private_ethernet_address(&mut rd);
        let target_eth = random_private_ethernet_address(&mut rd);

        let mut test = NetworkInterfaceTestHarness::new(
            "NetworkInterface sends pending datagrams exactly once",
            local_eth,
            Address::from_ip_port("4.3.2.1", 0).unwrap(),
        );

        let datagram = make_datagram("5.6.7.8", "13.12.11.10");

        // Send a datagram before knowing the EthernetAddress of the next_hop, triggering an ARP request
        test.execute(&SendDatagram::new(
            datagram.clone(),
            Address::from_ip_port("192.168.0.1", 0).unwrap(),
        ));

        // Expect ARP request to be sent
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                local_eth,
                "4.3.2.1",
                [0; 6],
                "192.168.0.1",
            )),
        )));

        // Receive an ARP reply with respective EthernetAddress
        test.execute(&ReceiveFrame::new(make_frame(
            target_eth,
            local_eth,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REPLY,
                target_eth,
                "192.168.0.1",
                local_eth,
                "4.3.2.1",
            )),
        )));

        // The pending datagram should now be sent
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            target_eth,
            EthernetHeader::TYPE_IPv4,
            serialize(&datagram),
        )));

        // Send another ARP reply for the same EthernetAddress
        test.execute(&ReceiveFrame::new(make_frame(
            target_eth,
            local_eth,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REPLY,
                target_eth,
                "192.168.0.1",
                local_eth,
                "4.3.2.1",
            )),
        )));

        // No pending datagrams exist for this EthernetAddress, so no outbound frames
        test.execute(&ExpectNoFrame);
    }

    // test credit: psarthi
    {
        let eth_a = random_private_ethernet_address(&mut rd);
        let mut test = NetworkInterfaceTestHarness::new(
            "IP->Ethernet associations learned from broadcast ARP request and replies both last for 30 seconds",
            eth_a,
            Address::from_ip_port("80.97.114.116", 0).unwrap(),
        );

        // create network interface B: Eth = B, IP = 75.101.105.116
        // (I wonder what the IP addresses decode to?)
        let eth_b = random_private_ethernet_address(&mut rd);
        let ip_b = Address::from_ip_port("75.101.105.116", 0).unwrap();

        // at t = 0s, A sends ARP request to B's IP
        test.execute(&SendDatagram::new(
            make_datagram("80.97.114.116", "75.101.105.116"),
            ip_b.clone(),
        ));
        test.execute(&ExpectFrame::new(make_frame(
            eth_a,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                eth_a,
                "80.97.114.116",
                [0; 6],
                "75.101.105.116",
            )),
        )));
        test.execute(&ExpectNoFrame);

        // at t = 10s, A receives ARP broadcast request intended for some from B
        // A remember's B's mapping with initialization time t = 10s (b/c learned from the ARP reply)
        test.execute(&Tick(10000));
        test.execute(&ReceiveFrame::new(make_frame(
            eth_b,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                eth_b,
                "75.101.105.116",
                [0; 6],
                "87.105.110.115",
            )),
        )));

        test.execute(&ExpectNoFrame);

        // at t = 35s, A sends an IPv4 datagram to B
        test.execute(&Tick(25000));
        let datagram = make_datagram("80.97.114.116", "75.101.105.116");
        test.execute(&SendDatagram::new(datagram.clone(), ip_b.clone()));
        // if A remembered B's mapping at the time of reply, this will be pass
        // if A used default value of t = 0 (for example) and didn't update, this would be fail
        test.execute(&ExpectFrame::new(make_frame(
            eth_a,
            eth_b,
            EthernetHeader::TYPE_IPv4,
            serialize(&datagram),
        )));
        test.execute(&ExpectNoFrame);
    }

    // test credit: Shashwati Shradha
    {
        let local_eth = random_private_ethernet_address(&mut rd);
        let target_eth = random_private_ethernet_address(&mut rd);
        let incoming_eth = random_private_ethernet_address(&mut rd);

        let mut test = NetworkInterfaceTestHarness::new(
            "Handle incoming frame while waiting for response",
            local_eth,
            Address::from_ip_port("5.5.5.5", 0).unwrap(),
        );

        let datagram = make_datagram("4.3.2.1", "9.8.7.6");

        // Send a datagram before knowing the EthernetAddress of the next_hop, triggering an ARP request
        test.execute(&SendDatagram::new(
            datagram.clone(),
            Address::from_ip_port("80.112.1.0", 0).unwrap(),
        ));

        // Expect ARP request to be sent
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                local_eth,
                "5.5.5.5",
                [0; 6],
                "80.112.1.0",
            )),
        )));

        // Receive an ARP request from target which is unsupported (i.e. to our interface or
        // ETHERNET_BROADCAST) even though its from the target_eth that is requesting for our
        // enternet address.
        test.execute(&ReceiveFrame::new(make_frame(
            target_eth,
            incoming_eth,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                target_eth,
                "80.112.1.0",
                [0; 6],
                "5.5.5.5",
            )),
        )));
        test.execute(&ExpectNoFrame);

        // Receive an ARP reply not destined to the interface even though its from the target_eth.
        test.execute(&ReceiveFrame::new(make_frame(
            target_eth,
            incoming_eth,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REPLY,
                target_eth,
                "80.112.1.0",
                incoming_eth,
                "6.6.6.6",
            )),
        )));
        test.execute(&ExpectNoFrame);

        // Receive an ARP request from another ethernet frame for our interface.
        test.execute(&ReceiveFrame::new(make_frame(
            incoming_eth,
            ETHERNET_BROADCAST,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REQUEST,
                incoming_eth,
                "6.6.6.6",
                [0; 6],
                "5.5.5.5",
            )),
        )));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            incoming_eth,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REPLY,
                local_eth,
                "5.5.5.5",
                incoming_eth,
                "6.6.6.6",
            )),
        )));

        // Receive an IPv4 datagram from the target_eth.
        let recv_datagram = make_datagram("80.112.1.0", "5.5.5.5");
        test.execute(&ReceiveFrame::with_expected(
            make_frame(
                target_eth,
                local_eth,
                EthernetHeader::TYPE_IPv4,
                serialize(&recv_datagram),
            ),
            recv_datagram,
        ));
        test.execute(&ExpectNoFrame);

        // Receive an ARP reply destined to the interface from the target_eth.
        test.execute(&ReceiveFrame::new(make_frame(
            target_eth,
            local_eth,
            EthernetHeader::TYPE_ARP,
            serialize(&make_arp(
                ARPMessage::OPCODE_REPLY,
                target_eth,
                "80.112.1.0",
                local_eth,
                "5.5.5.5",
            )),
        )));
        test.execute(&ExpectFrame::new(make_frame(
            local_eth,
            target_eth,
            EthernetHeader::TYPE_IPv4,
            serialize(&datagram),
        )));
    }
}
