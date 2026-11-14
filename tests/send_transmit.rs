//! Port of `tests/send_transmit.cc`.

mod common;
mod sender_test_harness;

use imp::util::random::get_random_engine;
use imp::util::tcp_config::TCPConfig;
use imp::wrapping_integers::Wrap32;
use sender_test_harness::*;

#[test]
fn send_transmit() {
    let mut rd = get_random_engine();

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test = TCPSenderTestHarness::new("Three short writes", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&ExpectSeqno(isn + 1));
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&AckReceived(isn + 1));
        test.execute(&ExpectSeqno(isn + 1));
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&Push::new("ab"));
        test.execute(&ExpectMessage::new().with_data("ab").with_seqno(isn + 1));
        test.execute(&Push::new("cd"));
        test.execute(&ExpectMessage::new().with_data("cd").with_seqno(isn + 3));
        test.execute(&Push::new("abcd"));
        test.execute(&ExpectMessage::new().with_data("abcd").with_seqno(isn + 5));
        test.execute(&ExpectSeqno(isn + 9));
        test.execute(&ExpectSeqnosInFlight(8));
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test = TCPSenderTestHarness::new("Many short writes, continuous acks", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&AckReceived(isn + 1));
        test.execute(&ExpectSeqno(isn + 1));
        test.execute(&ExpectSeqnosInFlight(0));
        let max_block_size: u32 = 10;
        let n_rounds: u32 = 10000;
        let mut bytes_sent: u64 = 0;
        for i in 0..n_rounds {
            let block_size = rd.range(1, max_block_size as u64) as u32;
            let data: Vec<u8> = (0..block_size)
                .map(|j| b'a' + ((i + j) % 26) as u8)
                .collect();
            test.execute(&ExpectSeqno(isn + (bytes_sent as u32) + 1));
            test.execute(&Push::new(data.clone()));
            bytes_sent += block_size as u64;
            test.execute(&ExpectSeqnosInFlight(block_size as u64));
            test.execute(
                &ExpectMessage::new()
                    .with_seqno(isn + 1 + (bytes_sent - block_size as u64) as u32)
                    .with_data(data),
            );
            test.execute(&ExpectNoSegment);
            test.execute(&AckReceived(isn + 1 + bytes_sent as u32));
        }
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test = TCPSenderTestHarness::new("Many short writes, ack at end", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&ExpectSeqno(isn + 1));
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&AckReceived(isn + 1).with_win(65000));
        test.execute(&ExpectSeqno(isn + 1));
        test.execute(&ExpectSeqnosInFlight(0));
        let max_block_size: u32 = 10;
        let n_rounds: u32 = 1000;
        let mut bytes_sent: u64 = 0;
        for i in 0..n_rounds {
            let block_size = rd.range(1, max_block_size as u64) as u32;
            let data: Vec<u8> = (0..block_size)
                .map(|j| b'a' + ((i + j) % 26) as u8)
                .collect();
            test.execute(&ExpectSeqno(Wrap32::new(
                isn.raw_value()
                    .wrapping_add(bytes_sent as u32)
                    .wrapping_add(1),
            )));
            test.execute(&Push::new(data.clone()));
            bytes_sent += block_size as u64;
            test.execute(&ExpectSeqnosInFlight(bytes_sent));
            test.execute(
                &ExpectMessage::new()
                    .with_seqno(isn + 1 + (bytes_sent - block_size as u64) as u32)
                    .with_data(data),
            );
            test.execute(&ExpectNoSegment);
        }
        test.execute(&ExpectSeqnosInFlight(bytes_sent));
        test.execute(&AckReceived(isn + 1 + bytes_sent as u32));
        test.execute(&ExpectSeqnosInFlight(0));
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test = TCPSenderTestHarness::new("Window filling", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&ExpectSeqno(isn + 1));
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&AckReceived(isn + 1).with_win(3));
        test.execute(&ExpectSeqno(isn + 1));
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&Push::new("01234567"));
        test.execute(&ExpectSeqnosInFlight(3));
        test.execute(&ExpectMessage::new().with_data("012"));
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqno(Wrap32::new(isn.raw_value().wrapping_add(4))));
        test.execute(&AckReceived(Wrap32::new(isn.raw_value().wrapping_add(4))).with_win(3));
        test.execute(&ExpectSeqnosInFlight(3));
        test.execute(&ExpectMessage::new().with_data("345"));
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqno(Wrap32::new(isn.raw_value().wrapping_add(7))));
        test.execute(&AckReceived(Wrap32::new(isn.raw_value().wrapping_add(7))).with_win(3));
        test.execute(&ExpectSeqnosInFlight(2));
        test.execute(&ExpectMessage::new().with_data("67"));
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqno(Wrap32::new(isn.raw_value().wrapping_add(9))));
        test.execute(&AckReceived(Wrap32::new(isn.raw_value().wrapping_add(9))).with_win(3));
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&ExpectNoSegment);
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test = TCPSenderTestHarness::new("Immediate writes respect the window", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&ExpectSeqno(isn + 1));
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&AckReceived(isn + 1).with_win(3));
        test.execute(&ExpectSeqno(isn + 1));
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&Push::new("01"));
        test.execute(&ExpectSeqnosInFlight(2));
        test.execute(&ExpectMessage::new().with_data("01"));
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqno(Wrap32::new(isn.raw_value().wrapping_add(3))));
        test.execute(&Push::new("23"));
        test.execute(&ExpectSeqnosInFlight(3));
        test.execute(&ExpectMessage::new().with_data("2"));
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqno(Wrap32::new(isn.raw_value().wrapping_add(4))));
    }
}
