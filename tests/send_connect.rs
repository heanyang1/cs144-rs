//! Port of `tests/send_connect.cc`.

mod common;
mod sender_test_harness;

use imp::util::random::get_random_engine;
use imp::util::tcp_config::TCPConfig;
use imp::util::tcp_messages::TCPReceiverMessage;
use imp::wrapping_integers::Wrap32;
use sender_test_harness::*;

#[test]
fn send_connect() {
    let mut rd = get_random_engine();

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test = TCPSenderTestHarness::new("SYN sent after first push", cfg);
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
        test.execute(&HasError(false));
        test.execute(&ExpectReset(false));
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test = TCPSenderTestHarness::new("SYN acked test", cfg);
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
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&ExpectReset(false));
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test = TCPSenderTestHarness::new("SYN -> wrong ack test", cfg);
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
        test.execute(&AckReceived(isn));
        test.execute(&ExpectSeqno(isn + 1));
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&ExpectReset(false));
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test = TCPSenderTestHarness::new("SYN acked, data", cfg);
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
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&Push::new("abcdefgh"));
        test.execute(&Tick::new(1));
        test.execute(
            &ExpectMessage::new()
                .with_seqno(isn + 1)
                .with_data("abcdefgh"),
        );
        test.execute(&ExpectSeqno(isn + 9));
        test.execute(&ExpectSeqnosInFlight(8));
        test.execute(&AckReceived(isn + 9));
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&ExpectSeqno(isn + 9));
        test.execute(&ExpectReset(false));
    }

    // Test credit: Christy Thompson
    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;
        let initiation = TCPReceiverMessage {
            ackno: None,
            window_size: 20,
            RST: false,
        };

        let mut test = TCPSenderTestHarness::new("Incoming TCPReceiverMessage arrives first", cfg);
        test.execute(&Receive::new(initiation));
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
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectReset(false));
    }

    // Test credit: Aliya Alsafa
    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test =
            TCPSenderTestHarness::new("Incoming TCPReceiverMessage arrives first II", cfg);
        test.execute(
            &Receive::new(TCPReceiverMessage {
                ackno: None,
                window_size: 1024,
                RST: false,
            })
            .without_push(),
        );
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn)
                .with_fin(false),
        );
        test.execute(&ExpectSeqno(isn + 1));
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&ExpectNoSegment);
        test.execute(&HasError(false));
        test.execute(&ExpectReset(false));
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;
        let data = "Hello, world.";

        let mut test = TCPSenderTestHarness::new(
            "Incoming TCPReceiverMessage arrives first, with data to send",
            cfg,
        );
        test.execute(
            &Receive::new(TCPReceiverMessage {
                ackno: None,
                window_size: 1024,
                RST: false,
            })
            .without_push(),
        );
        test.execute(&Push::new(data));
        test.execute(
            &ExpectMessage::new()
                .with_syn(true)
                .with_seqno(isn)
                .with_fin(false)
                .with_data(data),
        );
        test.execute(&ExpectSeqno(isn + 1 + data.len() as u32));
        test.execute(&ExpectSeqnosInFlight(1 + data.len() as u64));
        test.execute(&ExpectNoSegment);
        test.execute(&HasError(false));
        test.execute(&ExpectReset(false));
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;
        let data = "Hello, world.";

        let mut test = TCPSenderTestHarness::new(
            "Incoming TCPReceiverMessage arrives first, with data and closed input",
            cfg,
        );
        test.execute(
            &Receive::new(TCPReceiverMessage {
                ackno: None,
                window_size: 1024,
                RST: false,
            })
            .without_push(),
        );
        test.execute(&Push::new(data).with_close());
        test.execute(
            &ExpectMessage::new()
                .with_syn(true)
                .with_seqno(isn)
                .with_fin(true)
                .with_data(data),
        );
        test.execute(&ExpectSeqno(isn + 1 + data.len() as u32 + 1));
        test.execute(&ExpectSeqnosInFlight(1 + data.len() as u64 + 1));
        test.execute(&ExpectNoSegment);
        test.execute(&HasError(false));
        test.execute(&ExpectReset(false));
    }
}
