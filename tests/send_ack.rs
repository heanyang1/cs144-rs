//! Port of `tests/send_ack.cc`.

mod common;
mod sender_test_harness;

use imp::util::random::get_random_engine;
use imp::util::tcp_config::TCPConfig;
use imp::wrapping_integers::Wrap32;
use sender_test_harness::*;

#[test]
fn send_ack() {
    let mut rd = get_random_engine();

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test = TCPSenderTestHarness::new("Repeat ACK is ignored", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&ExpectNoSegment);
        test.execute(&AckReceived(isn + 1));
        test.execute(&Push::new("a"));
        test.execute(&ExpectMessage::new().with_no_flags().with_data("a"));
        test.execute(&ExpectNoSegment);
        test.execute(&AckReceived(isn + 1));
        test.execute(&ExpectNoSegment);
        test.execute(&HasError(false));
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test = TCPSenderTestHarness::new("Old ACK is ignored", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&ExpectNoSegment);
        test.execute(&AckReceived(isn + 1));
        test.execute(&Push::new("a"));
        test.execute(&ExpectMessage::new().with_no_flags().with_data("a"));
        test.execute(&ExpectNoSegment);
        test.execute(&AckReceived(isn + 2));
        test.execute(&ExpectNoSegment);
        test.execute(&Push::new("b"));
        test.execute(&ExpectMessage::new().with_no_flags().with_data("b"));
        test.execute(&ExpectNoSegment);
        test.execute(&AckReceived(isn + 1));
        test.execute(&ExpectNoSegment);
        test.execute(&HasError(false));
    }

    // credit for test: Jared Wasserman (2020)
    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test =
            TCPSenderTestHarness::new("Impossible ackno (beyond next seqno) is ignored", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&AckReceived(isn + 2).with_win(1000));
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&HasError(false));
    }

    // credit: Jad Bitar
    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;
        let mut test =
            TCPSenderTestHarness::new("Cumulative ACK removes all acknowledged segments", cfg);
        // establish connection
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&AckReceived(isn + 1).with_win(10000));
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&Push::new(vec![b'x'; 5000]));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(1000)
                .with_seqno(isn + 1),
        );
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(1000)
                .with_seqno(isn + 1001),
        );
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(1000)
                .with_seqno(isn + 2001),
        );
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(1000)
                .with_seqno(isn + 3001),
        );
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(1000)
                .with_seqno(isn + 4001),
        );
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqnosInFlight(5000));
        test.execute(&AckReceived(isn + 3001).with_win(10000));
        test.execute(&ExpectSeqnosInFlight(2000));
        test.execute(&AckReceived(isn + 5001).with_win(10000));
        test.execute(&ExpectSeqnosInFlight(0));
    }
}
