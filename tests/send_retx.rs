//! Port of `tests/send_retx.cc`.

mod common;
mod sender_test_harness;

use imp::util::random::get_random_engine;
use imp::util::tcp_config::TCPConfig;
use imp::wrapping_integers::Wrap32;
use sender_test_harness::*;

#[test]
fn send_retx() {
    let mut rd = get_random_engine();

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        let retx_timeout = rd.range(10, 10000) as u16;
        cfg.isn = isn;
        cfg.rt_timeout = retx_timeout;

        let mut test =
            TCPSenderTestHarness::new("Retx SYN twice at the right times, then ack", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqno(isn + 1));
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&Tick::new(retx_timeout as u64 - 1));
        test.execute(&ExpectNoSegment);
        test.execute(&Tick::new(1));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&ExpectSeqno(isn + 1));
        test.execute(&ExpectSeqnosInFlight(1));
        // Wait twice as long b/c exponential back-off
        test.execute(&Tick::new(2 * retx_timeout as u64 - 1));
        test.execute(&ExpectNoSegment);
        test.execute(&Tick::new(1));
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
        test.execute(&HasError(false));
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        let retx_timeout = rd.range(10, 10000) as u16;
        cfg.isn = isn;
        cfg.rt_timeout = retx_timeout;

        let mut test = TCPSenderTestHarness::new("Retx SYN until too many retransmissions", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqno(isn + 1));
        test.execute(&ExpectSeqnosInFlight(1));
        for attempt_no in 0..TCPConfig::MAX_RETX_ATTEMPTS as u32 {
            test.execute(
                &Tick::new(((retx_timeout as u64) << attempt_no) - 1).with_max_retx_exceeded(false),
            );
            test.execute(&ExpectNoSegment);
            test.execute(&Tick::new(1).with_max_retx_exceeded(false));
            test.execute(
                &ExpectMessage::new()
                    .with_no_flags()
                    .with_syn(true)
                    .with_payload_size(0)
                    .with_seqno(isn),
            );
            test.execute(&ExpectSeqno(isn + 1));
            test.execute(&ExpectSeqnosInFlight(1));
        }
        test.execute(
            &Tick::new(((retx_timeout as u64) << TCPConfig::MAX_RETX_ATTEMPTS) - 1)
                .with_max_retx_exceeded(false),
        );
        test.execute(&Tick::new(1).with_max_retx_exceeded(true));
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        let retx_timeout = rd.range(10, 10000) as u16;
        cfg.isn = isn;
        cfg.rt_timeout = retx_timeout;

        let mut test = TCPSenderTestHarness::new(
            "Send some data, the retx and succeed, then retx till limit",
            cfg,
        );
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
        test.execute(&Push::new("abcd"));
        test.execute(&ExpectMessage::new().with_payload_size(4));
        test.execute(&ExpectNoSegment);
        test.execute(&AckReceived(isn + 5));
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&Push::new("efgh"));
        test.execute(&ExpectMessage::new().with_payload_size(4));
        test.execute(&ExpectNoSegment);
        test.execute(&Tick::new(retx_timeout as u64).with_max_retx_exceeded(false));
        test.execute(&ExpectMessage::new().with_payload_size(4));
        test.execute(&ExpectNoSegment);
        test.execute(&AckReceived(isn + 9));
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&Push::new("ijkl"));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(4)
                .with_seqno(isn + 9),
        );
        for attempt_no in 0..TCPConfig::MAX_RETX_ATTEMPTS as u32 {
            test.execute(
                &Tick::new(((retx_timeout as u64) << attempt_no) - 1).with_max_retx_exceeded(false),
            );
            test.execute(&ExpectNoSegment);
            test.execute(&Tick::new(1).with_max_retx_exceeded(false));
            test.execute(
                &ExpectMessage::new()
                    .with_payload_size(4)
                    .with_seqno(isn + 9),
            );
            test.execute(&ExpectSeqnosInFlight(4));
        }
        test.execute(
            &Tick::new(((retx_timeout as u64) << TCPConfig::MAX_RETX_ATTEMPTS) - 1)
                .with_max_retx_exceeded(false),
        );
        test.execute(&Tick::new(1).with_max_retx_exceeded(true));
    }

    // test credit: Cooper de Nicola
    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        let retx_timeout = rd.range(10, 10000) as u16;
        cfg.isn = isn;
        cfg.rt_timeout = retx_timeout;

        // test that lowest seqno is sent on consecutive resends
        let mut test =
            TCPSenderTestHarness::new("Retx after multiple sends, retx earliest packet", cfg);
        // syn + syn/ack to increase window size
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&AckReceived(isn + 1));
        test.execute(&ExpectSeqnosInFlight(0));

        // segment A. Send
        test.execute(&Push::new("A"));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(1)
                .with_seqno(isn + 1),
        );
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqnosInFlight(1));

        // segment B. Queue.
        test.execute(&Push::new("BB"));
        test.execute(&ExpectSeqnosInFlight(3));

        // timeout to queue A. Should send packet A and B, order does not matter
        test.execute(&Tick::new(retx_timeout as u64).with_max_retx_exceeded(false));
        test.execute(&ExpectMessage::new()); // either A or B
        test.execute(&ExpectMessage::new()); // either A or B
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqnosInFlight(3));
        test.execute(&ExpectConsecutiveRetransmissions(1));

        // timeout. Should send segment A
        test.execute(&Tick::new((retx_timeout as u64) << 1).with_max_retx_exceeded(false));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(1)
                .with_seqno(isn + 1),
        );
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqnosInFlight(3));
        test.execute(&ExpectConsecutiveRetransmissions(2));

        // continue communications as expected
        test.execute(&AckReceived(isn + 1 + 1)); // ack A
        test.execute(&ExpectSeqnosInFlight(2));
        test.execute(&ExpectConsecutiveRetransmissions(0)); // B is still outstanding
        test.execute(&Tick::new(retx_timeout as u64).with_max_retx_exceeded(false));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(2)
                .with_seqno(isn + 1 + 1),
        ); // packet B
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectConsecutiveRetransmissions(1));
        test.execute(&AckReceived(isn + 1 + 1 + 2)); // ack B
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&ExpectNoSegment);
    }

    // test credit: Kosthi
    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        let retx_timeout = rd.range(10, 10000) as u16;
        cfg.isn = isn;
        cfg.rt_timeout = retx_timeout;

        let mut test = TCPSenderTestHarness::new("timer correctness", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&AckReceived(isn + 1));
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&Tick::new(retx_timeout as u64));
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&Push::new("a"));
        test.execute(&ExpectMessage::new().with_no_flags().with_data("a"));
        test.execute(&Tick::new(1)); // no timeout, no msg send
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&Tick::new(retx_timeout as u64 - 1));
        test.execute(&ExpectMessage::new().with_no_flags().with_data("a"));
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&AckReceived(isn + 2));
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&HasError(false));
    }
}
