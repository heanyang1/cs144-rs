//! Port of `tests/send_window.cc`.

mod common;
mod sender_test_harness;

use imp::util::random::get_random_engine;
use imp::util::tcp_config::TCPConfig;
use imp::wrapping_integers::Wrap32;
use sender_test_harness::*;

#[test]
fn send_window() {
    let mut rd = get_random_engine();

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test =
            TCPSenderTestHarness::new("Initial receiver advertised window is respected", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&AckReceived(isn + 1).with_win(4));
        test.execute(&ExpectNoSegment);
        test.execute(&Push::new("abcdefg"));
        test.execute(&ExpectMessage::new().with_no_flags().with_data("abcd"));
        test.execute(&ExpectNoSegment);
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test = TCPSenderTestHarness::new("Immediate window is respected", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&AckReceived(isn + 1).with_win(6));
        test.execute(&ExpectNoSegment);
        test.execute(&Push::new("abcdefg"));
        test.execute(&ExpectMessage::new().with_no_flags().with_data("abcdef"));
        test.execute(&ExpectNoSegment);
    }

    {
        const MIN_WIN: u64 = 5;
        const MAX_WIN: u64 = 100;
        const N_REPS: u64 = 1000;
        for i in 0..N_REPS {
            let len = MIN_WIN + rd.modulo(MAX_WIN - MIN_WIN);
            let mut cfg = TCPConfig::default();
            let isn = Wrap32::new(rd.next() as u32);
            cfg.isn = isn;

            let mut test = TCPSenderTestHarness::new(&format!("Window {i}"), cfg);
            test.execute(&Push::new(""));
            test.execute(
                &ExpectMessage::new()
                    .with_no_flags()
                    .with_syn(true)
                    .with_payload_size(0)
                    .with_seqno(isn),
            );
            test.execute(&AckReceived(isn + 1).with_win(len as u16));
            test.execute(&ExpectNoSegment);
            test.execute(&Push::new(vec![b'a'; (2 * N_REPS) as usize]));
            test.execute(
                &ExpectMessage::new()
                    .with_no_flags()
                    .with_payload_size(len as usize),
            );
            test.execute(&ExpectNoSegment);
        }
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test = TCPSenderTestHarness::new("Window growth is exploited", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&AckReceived(isn + 1).with_win(4));
        test.execute(&ExpectNoSegment);
        test.execute(&Push::new("0123456789"));
        test.execute(&ExpectMessage::new().with_no_flags().with_data("0123"));
        test.execute(&AckReceived(isn + 5).with_win(5));
        test.execute(&ExpectMessage::new().with_no_flags().with_data("45678"));
        test.execute(&ExpectNoSegment);
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test = TCPSenderTestHarness::new("FIN flag occupies space in window", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&AckReceived(isn + 1).with_win(7));
        test.execute(&ExpectNoSegment);
        test.execute(&Push::new("1234567"));
        test.execute(&Close);
        test.execute(&ExpectMessage::new().with_no_flags().with_data("1234567"));
        test.execute(&ExpectNoSegment); // window is full
        test.execute(&AckReceived(isn + 8).with_win(1));
        test.execute(&ExpectMessage::new().with_fin(true).with_data(""));
        test.execute(&ExpectNoSegment);
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test =
            TCPSenderTestHarness::new("FIN flag occupies space in window (part II)", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&AckReceived(isn + 1).with_win(7));
        test.execute(&ExpectNoSegment);
        test.execute(&Push::new("1234567"));
        test.execute(&Close);
        test.execute(&ExpectMessage::new().with_no_flags().with_data("1234567"));
        test.execute(&ExpectNoSegment); // window is full
        test.execute(&AckReceived(isn + 1).with_win(8));
        test.execute(&ExpectMessage::new().with_fin(true).with_data(""));
        test.execute(&ExpectNoSegment);
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test =
            TCPSenderTestHarness::new("Piggyback FIN in segment when space is available", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&AckReceived(isn + 1).with_win(3));
        test.execute(&ExpectNoSegment);
        test.execute(&Push::new("1234567"));
        test.execute(&Close);
        test.execute(&ExpectMessage::new().with_no_flags().with_data("123"));
        test.execute(&ExpectNoSegment); // window is full
        test.execute(&AckReceived(isn + 1).with_win(8));
        test.execute(&ExpectMessage::new().with_fin(true).with_data("4567"));
        test.execute(&ExpectNoSegment);
    }

    // credit: Jad Bitar
    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;
        let mut test =
            TCPSenderTestHarness::new("Queued data is sent when window opens from zero", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&AckReceived(isn + 1).with_win(0));
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&Push::new(vec![b'x'; 30]));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_payload_size(1)
                .with_data("x")
                .with_seqno(isn + 1),
        );
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&AckReceived(isn + 2).with_win(0));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_payload_size(1)
                .with_seqno(isn + 2),
        );
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&AckReceived(isn + 3).with_win(20));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_payload_size(20)
                .with_seqno(isn + 3),
        );
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqnosInFlight(20));
        test.execute(&AckReceived(isn + 23).with_win(20));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_payload_size(8)
                .with_seqno(isn + 23),
        );
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqnosInFlight(8));
        test.execute(&AckReceived(isn + 31).with_win(100));
        test.execute(&ExpectSeqnosInFlight(0));
    }
}
