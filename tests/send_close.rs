//! Port of `tests/send_close.cc`.

mod common;
mod sender_test_harness;

use imp::util::random::get_random_engine;
use imp::util::tcp_config::TCPConfig;
use imp::util::tcp_messages::TCPReceiverMessage;
use imp::wrapping_integers::Wrap32;
use sender_test_harness::*;

#[test]
fn send_close() {
    let mut rd = get_random_engine();

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test = TCPSenderTestHarness::new("FIN sent test", cfg);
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
        test.execute(&Close);
        test.execute(&ExpectMessage::new().with_fin(true).with_seqno(isn + 1));
        test.execute(&ExpectSeqno(isn + 2));
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&ExpectNoSegment);
        test.execute(&HasError(false));
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test = TCPSenderTestHarness::new("FIN with data", cfg);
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
        test.execute(&Push::new("hello").with_close());
        test.execute(
            &ExpectMessage::new()
                .with_fin(true)
                .with_seqno(isn + 1)
                .with_data("hello"),
        );
        test.execute(&ExpectSeqno(isn + 7));
        test.execute(&ExpectSeqnosInFlight(6));
        test.execute(&ExpectNoSegment);
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test = TCPSenderTestHarness::new("SYN + FIN", cfg);
        test.execute(
            &Receive::new(TCPReceiverMessage {
                ackno: None,
                window_size: 1024,
                RST: false,
            })
            .without_push(),
        );
        test.execute(&Close);
        test.execute(
            &ExpectMessage::new()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn)
                .with_fin(true),
        );
        test.execute(&ExpectSeqno(isn + 2));
        test.execute(&ExpectSeqnosInFlight(2));
        test.execute(&ExpectNoSegment);
        test.execute(&HasError(false));
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test = TCPSenderTestHarness::new("FIN acked test", cfg);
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
        test.execute(&Close);
        test.execute(&ExpectMessage::new().with_fin(true).with_seqno(isn + 1));
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&AckReceived(isn + 2));
        test.execute(&ExpectSeqno(isn + 2));
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&ExpectNoSegment);
        test.execute(&HasError(false));
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test = TCPSenderTestHarness::new("FIN not acked test", cfg);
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
        test.execute(&Close);
        test.execute(&ExpectMessage::new().with_fin(true).with_seqno(isn + 1));
        test.execute(&ExpectSeqno(isn + 2));
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&AckReceived(isn + 1));
        test.execute(&ExpectSeqno(isn + 2));
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&ExpectNoSegment);
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test = TCPSenderTestHarness::new("FIN retx test", cfg);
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
        test.execute(&Close);
        test.execute(&ExpectMessage::new().with_fin(true).with_seqno(isn + 1));
        test.execute(&ExpectSeqno(isn + 2));
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&AckReceived(isn + 1));
        test.execute(&ExpectSeqno(isn + 2));
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&ExpectNoSegment);
        test.execute(&Tick::new(TCPConfig::TIMEOUT_DFLT as u64 - 1));
        test.execute(&ExpectSeqno(isn + 2));
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&ExpectNoSegment);
        test.execute(&Tick::new(1));
        test.execute(&ExpectMessage::new().with_fin(true).with_seqno(isn + 1));
        test.execute(&ExpectSeqno(isn + 2));
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&ExpectNoSegment);
        test.execute(&Tick::new(1));
        test.execute(&ExpectSeqno(isn + 2));
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&ExpectNoSegment);
        test.execute(&AckReceived(isn + 2));
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&ExpectSeqno(isn + 2));
        test.execute(&ExpectNoSegment);
        test.execute(&HasError(false));
    }
}
