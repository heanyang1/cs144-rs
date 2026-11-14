//! Port of `tests/send_extra.cc`.

mod common;
mod sender_test_harness;

use imp::util::random::get_random_engine;
use imp::util::tcp_config::TCPConfig;
use imp::util::tcp_messages::TCPReceiverMessage;
use imp::wrapping_integers::Wrap32;
use sender_test_harness::*;

#[test]
fn send_extra() {
    let mut rd = get_random_engine();

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        let rto = rd.range(30, 10000);
        cfg.isn = isn;
        cfg.rt_timeout = rto as u16;

        let mut test = TCPSenderTestHarness::new(
            "If already running, timer stays running when new segment sent",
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
        test.execute(&AckReceived(isn + 1).with_win(1000));
        test.execute(&ExpectSeqno(isn + 1));
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&Push::new("abc"));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(3)
                .with_data("abc")
                .with_seqno(isn + 1),
        );
        test.execute(&Tick::new(rto - 5));
        test.execute(&ExpectNoSegment);
        test.execute(&Push::new("def"));
        test.execute(&ExpectMessage::new().with_payload_size(3).with_data("def"));
        test.execute(&Tick::new(6));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(3)
                .with_data("abc")
                .with_seqno(isn + 1),
        );
        test.execute(&ExpectNoSegment);
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        let rto = rd.range(30, 10000);
        cfg.isn = isn;
        cfg.rt_timeout = rto as u16;

        let mut test = TCPSenderTestHarness::new(
            "Retransmission still happens when expiration time not hit exactly",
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
        test.execute(&AckReceived(isn + 1).with_win(1000));
        test.execute(&ExpectSeqno(isn + 1));
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&Push::new("abc"));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(3)
                .with_data("abc")
                .with_seqno(isn + 1),
        );
        test.execute(&Tick::new(rto - 5));
        test.execute(&ExpectNoSegment);
        test.execute(&Push::new("def"));
        test.execute(&ExpectMessage::new().with_payload_size(3).with_data("def"));
        test.execute(&Tick::new(200));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(3)
                .with_data("abc")
                .with_seqno(isn + 1),
        );
        test.execute(&ExpectNoSegment);
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        let rto = rd.range(30, 10000);
        cfg.isn = isn;
        cfg.rt_timeout = rto as u16;

        let mut test = TCPSenderTestHarness::new("Timer restarts on ACK of new data", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&AckReceived(isn + 1).with_win(1000));
        test.execute(&ExpectSeqno(isn + 1));
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&Push::new("abc"));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(3)
                .with_data("abc")
                .with_seqno(isn + 1),
        );
        test.execute(&Tick::new(rto - 5));
        test.execute(&Push::new("def"));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(3)
                .with_data("def")
                .with_seqno(isn + 4),
        );
        test.execute(&AckReceived(isn + 4).with_win(1000));
        test.execute(&Tick::new(rto - 1));
        test.execute(&ExpectNoSegment);
        test.execute(&Tick::new(2));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(3)
                .with_data("def")
                .with_seqno(isn + 4),
        );
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        let rto = rd.range(30, 10000);
        cfg.isn = isn;
        cfg.rt_timeout = rto as u16;

        let mut test =
            TCPSenderTestHarness::new("Timer doesn't restart without ACK of new data", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&AckReceived(isn + 1).with_win(1000));
        test.execute(&ExpectSeqno(isn + 1));
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&Push::new("abc"));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(3)
                .with_data("abc")
                .with_seqno(isn + 1),
        );
        test.execute(&Tick::new(rto - 5));
        test.execute(&Push::new("def"));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(3)
                .with_data("def")
                .with_seqno(isn + 4),
        );
        test.execute(&AckReceived(isn + 1).with_win(1000));
        test.execute(&Tick::new(6));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(3)
                .with_data("abc")
                .with_seqno(isn + 1),
        );
        test.execute(&ExpectNoSegment);
        test.execute(&Tick::new(2 * rto - 5));
        test.execute(&ExpectNoSegment);
        test.execute(&Tick::new(8));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(3)
                .with_data("abc")
                .with_seqno(isn + 1),
        );
        test.execute(&ExpectNoSegment);
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        let rto = rd.range(30, 10000);
        cfg.isn = isn;
        cfg.rt_timeout = rto as u16;

        let mut test = TCPSenderTestHarness::new("RTO resets on ACK of new data", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&AckReceived(isn + 1).with_win(1000));
        test.execute(&ExpectSeqno(isn + 1));
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&Push::new("abc"));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(3)
                .with_data("abc")
                .with_seqno(isn + 1),
        );
        test.execute(&Tick::new(rto - 5));
        test.execute(&Push::new("def"));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(3)
                .with_data("def")
                .with_seqno(isn + 4),
        );
        test.execute(&Push::new("ghi"));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(3)
                .with_data("ghi")
                .with_seqno(isn + 7),
        );
        test.execute(&AckReceived(isn + 1).with_win(1000));
        test.execute(&Tick::new(6));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(3)
                .with_data("abc")
                .with_seqno(isn + 1),
        );
        test.execute(&ExpectNoSegment);
        test.execute(&Tick::new(2 * rto - 5));
        test.execute(&ExpectNoSegment);
        test.execute(&Tick::new(5));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(3)
                .with_data("abc")
                .with_seqno(isn + 1),
        );
        test.execute(&ExpectNoSegment);
        test.execute(&Tick::new(4 * rto - 5));
        test.execute(&ExpectNoSegment);
        test.execute(&AckReceived(isn + 4).with_win(1000));
        test.execute(&Tick::new(rto - 1));
        test.execute(&ExpectNoSegment);
        test.execute(&Tick::new(2));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(3)
                .with_data("def")
                .with_seqno(isn + 4),
        );
        test.execute(&ExpectNoSegment);
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let nicechars = b"abcdefghijklmnopqrstuvwxyz";
        let mut bigstring = Vec::new();
        for _ in 0..TCPConfig::DEFAULT_CAPACITY {
            bigstring.push(nicechars[(rd.next() as usize) % nicechars.len()]);
        }

        let window_size = rd.range(50000, 63000);

        let mut test = TCPSenderTestHarness::new("fill_window() correctly fills a big window", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&AckReceived(isn + 1).with_win(window_size as u16));
        test.execute(&ExpectSeqno(isn + 1));
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&Push::new(bigstring.clone()));

        let min_len = (bigstring.len() as u64).min(window_size);
        let mut i: u64 = 0;
        while i + TCPConfig::MAX_PAYLOAD_SIZE < min_len {
            let expected_size = TCPConfig::MAX_PAYLOAD_SIZE.min(min_len - i);
            test.execute(
                &ExpectMessage::new()
                    .with_no_flags()
                    .with_payload_size(expected_size)
                    .with_data(&bigstring[i as usize..(i + expected_size) as usize])
                    .with_seqno(isn + 1 + i as u32),
            );
            i += TCPConfig::MAX_PAYLOAD_SIZE;
        }
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        let rto = rd.range(30, 10000);
        cfg.isn = isn;
        cfg.rt_timeout = rto as u16;

        let mut test =
            TCPSenderTestHarness::new("Retransmit a FIN-containing segment same as any other", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&AckReceived(isn + 1).with_win(1000));
        test.execute(&ExpectSeqno(isn + 1));
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&Push::new("abc").with_close());
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(3)
                .with_data("abc")
                .with_seqno(isn + 1)
                .with_fin(true),
        );
        test.execute(&Tick::new(rto - 1));
        test.execute(&ExpectNoSegment);
        test.execute(&Tick::new(2));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(3)
                .with_data("abc")
                .with_seqno(isn + 1)
                .with_fin(true),
        );
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        let rto = rd.range(30, 10000);
        cfg.isn = isn;
        cfg.rt_timeout = rto as u16;

        let mut test =
            TCPSenderTestHarness::new("Retransmit a FIN-only segment same as any other", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&AckReceived(isn + 1).with_win(1000));
        test.execute(&ExpectSeqno(isn + 1));
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&Push::new("abc"));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(3)
                .with_data("abc")
                .with_seqno(isn + 1)
                .with_no_flags(),
        );
        test.execute(&Close);
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(0)
                .with_seqno(isn + 4)
                .with_fin(true),
        );
        test.execute(&Tick::new(rto - 1));
        test.execute(&ExpectNoSegment);
        test.execute(&AckReceived(isn + 4).with_win(1000));
        test.execute(&Tick::new(rto - 1));
        test.execute(&ExpectNoSegment);
        test.execute(&Tick::new(2));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(0)
                .with_seqno(isn + 4)
                .with_fin(true),
        );
        test.execute(&Tick::new(2 * rto - 5));
        test.execute(&ExpectNoSegment);
        test.execute(&Tick::new(10));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(0)
                .with_seqno(isn + 4)
                .with_fin(true),
        );
        test.execute(&ExpectSeqno(isn + 5));
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        let rto = rd.range(30, 10000);
        cfg.isn = isn;
        cfg.rt_timeout = rto as u16;

        let mut test = TCPSenderTestHarness::new(
            "Don't add FIN if this would make the segment exceed the receiver's window",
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
        test.execute(&Push::new("abc").with_close());
        test.execute(&AckReceived(isn + 1).with_win(3));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(3)
                .with_data("abc")
                .with_seqno(isn + 1)
                .with_no_flags(),
        );
        test.execute(&ExpectSeqno(isn + 4));
        test.execute(&ExpectSeqnosInFlight(3));
        test.execute(&AckReceived(isn + 2).with_win(2));
        test.execute(&ExpectNoSegment);
        test.execute(&AckReceived(isn + 3).with_win(1));
        test.execute(&ExpectNoSegment);
        test.execute(&AckReceived(isn + 4).with_win(1));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(0)
                .with_seqno(isn + 4)
                .with_fin(true),
        );
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        let rto = rd.range(30, 10000);
        cfg.isn = isn;
        cfg.rt_timeout = rto as u16;

        let mut test =
            TCPSenderTestHarness::new("Don't send FIN by itself if the window is full", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&Push::new("abc"));
        test.execute(&ExpectNoSegment);
        test.execute(&AckReceived(isn + 1).with_win(3));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(3)
                .with_data("abc")
                .with_seqno(isn + 1)
                .with_no_flags(),
        );
        test.execute(&ExpectSeqno(isn + 4));
        test.execute(&ExpectSeqnosInFlight(3));
        test.execute(&Close);
        test.execute(&ExpectNoSegment);
        test.execute(&AckReceived(isn + 2).with_win(2));
        test.execute(&ExpectNoSegment);
        test.execute(&AckReceived(isn + 3).with_win(1));
        test.execute(&ExpectNoSegment);
        test.execute(&AckReceived(isn + 4).with_win(1));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(0)
                .with_seqno(isn + 4)
                .with_fin(true),
        );
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        let rto = rd.range(30, 10000);
        cfg.isn = isn;
        cfg.rt_timeout = rto as u16;

        let nicechars = b"abcdefghijklmnopqrstuvwxyz";
        let mut bigstring = Vec::new();
        for _ in 0..TCPConfig::MAX_PAYLOAD_SIZE {
            bigstring.push(nicechars[(rd.next() as usize) % nicechars.len()]);
        }

        let mut test = TCPSenderTestHarness::new("MAX_PAYLOAD_SIZE limits payload only", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&Push::new(bigstring.clone()).with_close());
        test.execute(&AckReceived(isn + 1).with_win(40000));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(TCPConfig::MAX_PAYLOAD_SIZE)
                .with_data(bigstring.clone())
                .with_seqno(isn + 1)
                .with_fin(true),
        );
        test.execute(&ExpectSeqno(isn + 2 + TCPConfig::MAX_PAYLOAD_SIZE as u32));
        test.execute(&ExpectSeqnosInFlight(1 + TCPConfig::MAX_PAYLOAD_SIZE));
        test.execute(&AckReceived(isn + 2 + TCPConfig::MAX_PAYLOAD_SIZE as u32));
        test.execute(&ExpectSeqno(isn + 2 + TCPConfig::MAX_PAYLOAD_SIZE as u32));
        test.execute(&ExpectSeqnosInFlight(0));
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        let rto = rd.range(30, 10000);
        cfg.isn = isn;
        cfg.rt_timeout = rto as u16;

        let mut test = TCPSenderTestHarness::new(
            "When filling window, treat a '0' window size as equal to '1' but don't back off RTO",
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
        test.execute(&Push::new("abc"));
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqno(isn + 1));
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&AckReceived(isn + 1).with_win(0));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(1)
                .with_data("a")
                .with_seqno(isn + 1)
                .with_no_flags(),
        );
        test.execute(&ExpectSeqno(isn + 2));
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&Close);
        test.execute(&ExpectNoSegment);

        for _ in 0..5 {
            test.execute(&Tick::new(rto - 1));
            test.execute(&ExpectNoSegment);
            test.execute(&Tick::new(1));
            test.execute(
                &ExpectMessage::new()
                    .with_payload_size(1)
                    .with_data("a")
                    .with_seqno(isn + 1)
                    .with_no_flags(),
            );
        }

        test.execute(&AckReceived(isn + 2).with_win(0));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(1)
                .with_data("b")
                .with_seqno(isn + 2)
                .with_no_flags(),
        );

        for _ in 0..5 {
            test.execute(&Tick::new(rto - 1));
            test.execute(&ExpectNoSegment);
            test.execute(&Tick::new(1));
            test.execute(
                &ExpectMessage::new()
                    .with_payload_size(1)
                    .with_data("b")
                    .with_seqno(isn + 2)
                    .with_no_flags(),
            );
        }

        test.execute(&AckReceived(isn + 3).with_win(0));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(1)
                .with_data("c")
                .with_seqno(isn + 3)
                .with_no_flags(),
        );

        for _ in 0..5 {
            test.execute(&Tick::new(rto - 1));
            test.execute(&ExpectNoSegment);
            test.execute(&Tick::new(1));
            test.execute(
                &ExpectMessage::new()
                    .with_payload_size(1)
                    .with_data("c")
                    .with_seqno(isn + 3)
                    .with_no_flags(),
            );
        }

        test.execute(&AckReceived(isn + 4).with_win(0));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(0)
                .with_data("")
                .with_seqno(isn + 4)
                .with_fin(true),
        );

        for _ in 0..5 {
            test.execute(&Tick::new(rto - 1));
            test.execute(&ExpectNoSegment);
            test.execute(&Tick::new(1));
            test.execute(
                &ExpectMessage::new()
                    .with_payload_size(0)
                    .with_data("")
                    .with_seqno(isn + 4)
                    .with_fin(true),
            );
        }
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        let rto = rd.range(30, 10000);
        cfg.isn = isn;
        cfg.rt_timeout = rto as u16;

        let mut test = TCPSenderTestHarness::new(
            "Unlike a zero-size window, a full window of nonzero size should be respected",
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
        test.execute(&Push::new("abc"));
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqno(isn + 1));
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&AckReceived(isn + 1).with_win(1));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(1)
                .with_data("a")
                .with_seqno(isn + 1)
                .with_no_flags(),
        );
        test.execute(&ExpectSeqno(isn + 2));
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&Tick::new(rto - 1));
        test.execute(&ExpectNoSegment);
        test.execute(&Tick::new(1));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(1)
                .with_data("a")
                .with_seqno(isn + 1)
                .with_no_flags(),
        );

        test.execute(&Close);

        test.execute(&Tick::new(2 * rto - 1));
        test.execute(&ExpectNoSegment);
        test.execute(&Tick::new(1));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(1)
                .with_data("a")
                .with_seqno(isn + 1)
                .with_no_flags(),
        );

        test.execute(&Tick::new(4 * rto - 1));
        test.execute(&ExpectNoSegment);
        test.execute(&Tick::new(1));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(1)
                .with_data("a")
                .with_seqno(isn + 1)
                .with_no_flags(),
        );

        test.execute(&AckReceived(isn + 2).with_win(3));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(2)
                .with_data("bc")
                .with_seqno(isn + 2)
                .with_fin(true),
        );
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        let rto = rd.range(30, 10000);
        cfg.isn = isn;
        cfg.rt_timeout = rto as u16;

        let mut test =
            TCPSenderTestHarness::new("Repeated ACKs and outdated ACKs are harmless", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&AckReceived(isn + 1).with_win(1000));
        test.execute(&ExpectSeqno(isn + 1));
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&Push::new("abcdefg"));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(7)
                .with_data("abcdefg")
                .with_seqno(isn + 1),
        );
        test.execute(&AckReceived(isn + 8).with_win(1000));
        test.execute(&ExpectNoSegment);
        test.execute(&AckReceived(isn + 8).with_win(1000));
        test.execute(&AckReceived(isn + 8).with_win(1000));
        test.execute(&AckReceived(isn + 8).with_win(1000));
        test.execute(&ExpectNoSegment);
        test.execute(&AckReceived(isn + 1).with_win(1000));
        test.execute(&AckReceived(isn + 1).with_win(1000));
        test.execute(&AckReceived(isn + 1).with_win(1000));
        test.execute(&ExpectNoSegment);
        test.execute(&Push::new("ijkl").with_close());
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(4)
                .with_data("ijkl")
                .with_seqno(isn + 8)
                .with_fin(true),
        );
        test.execute(&AckReceived(isn + 1).with_win(1000));
        test.execute(&AckReceived(isn + 1).with_win(1000));
        test.execute(&AckReceived(isn + 1).with_win(1000));
        test.execute(&AckReceived(isn + 8).with_win(1000));
        test.execute(&AckReceived(isn + 8).with_win(1000));
        test.execute(&AckReceived(isn + 8).with_win(1000));
        test.execute(&AckReceived(isn + 12).with_win(1000));
        test.execute(&AckReceived(isn + 12).with_win(1000));
        test.execute(&AckReceived(isn + 12).with_win(1000));
        test.execute(&AckReceived(isn + 1).with_win(1000));
        test.execute(&Tick::new(5 * rto));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(4)
                .with_data("ijkl")
                .with_seqno(isn + 8)
                .with_fin(true),
        );
        test.execute(&ExpectNoSegment);
        test.execute(&AckReceived(Wrap32::new(isn.raw_value().wrapping_add(13))).with_win(1000));
        test.execute(&AckReceived(isn + 1).with_win(1000));
        test.execute(&Tick::new(5 * rto));
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqnosInFlight(0));
    }

    // test credit: DD152
    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;
        let nicechars = b"abcdefghijklmnopqrstuvwxyz";
        let mut bigstring = Vec::new();
        for _ in 0..TCPConfig::DEFAULT_CAPACITY {
            bigstring.push(nicechars[(rd.next() as usize) % nicechars.len()]);
        }
        // max window size
        let window_size: u64 = 65535;
        let mut test = TCPSenderTestHarness::new("Only the last segment has FIN", cfg);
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
        test.execute(&AckReceived(isn + 1).with_win(window_size as u16));
        test.execute(&ExpectSeqno(isn + 1));
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&Push::new(bigstring.clone()).with_close());
        let mut i: u64 = 0;
        while i + TCPConfig::MAX_PAYLOAD_SIZE < bigstring.len() as u64 {
            test.execute(
                &ExpectMessage::new()
                    .with_no_flags()
                    .with_payload_size(TCPConfig::MAX_PAYLOAD_SIZE)
                    .with_data(&bigstring[i as usize..(i + TCPConfig::MAX_PAYLOAD_SIZE) as usize])
                    .with_seqno(isn + 1 + i as u32),
            );
            i += TCPConfig::MAX_PAYLOAD_SIZE;
        }
        test.execute(
            &ExpectMessage::new()
                .with_fin(true)
                .with_payload_size(bigstring.len() as u64 - i)
                .with_data(&bigstring[i as usize..])
                .with_seqno(isn + 1 + i as u32),
        );
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqno(isn + 2 + bigstring.len() as u32));
        test.execute(&ExpectSeqnosInFlight(bigstring.len() as u64 + 1));
        test.execute(&AckReceived(isn + 2 + bigstring.len() as u32));
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&ExpectSeqno(isn + 2 + bigstring.len() as u32));
    }

    // Sender must set RST iff stream has suffered an error
    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;
        let mut test = TCPSenderTestHarness::new("Stream error -> RST flag", cfg);
        test.execute(&Push::new(""));
        test.execute(&ExpectMessage::new().with_no_flags().with_syn(true));
        test.execute(&SetError);
        test.execute(&ExpectReset(true));
    }

    // Sender must set RST iff stream has suffered an error
    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;
        let mut test =
            TCPSenderTestHarness::new("Stream error -> RST flag (non-empty segment)", cfg);
        test.execute(&Push::new(""));
        test.execute(&ExpectMessage::new().with_no_flags().with_syn(true));
        test.execute(&AckReceived(isn + 1).with_win(100));
        test.execute(&SetError);
        test.execute(&Push::new("hello"));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_rst(true)
                .with_seqno(isn + 1),
        );
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test = TCPSenderTestHarness::new("RST flag -> stream error", cfg);
        test.execute(&Receive::new(TCPReceiverMessage {
            ackno: None,
            window_size: 0,
            RST: true,
        }));
        test.execute(&HasError(true));
    }

    // Newly added test: check RTO timer on invalid ackno
    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;
        cfg.rt_timeout = 10;
        let mut test =
            TCPSenderTestHarness::new("invalid ackno -> should not reset RTO timer", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&ExpectNoSegment);
        test.execute(&AckReceived(isn + 1).with_win(4));
        test.execute(&Push::new("abcd"));
        test.execute(&ExpectMessage::new().with_payload_size(4));
        test.execute(&ExpectNoSegment);
        test.execute(&Tick::new(10).with_max_retx_exceeded(false)); // RTO timer should double here
        test.execute(&ExpectMessage::new().with_payload_size(4));
        test.execute(&ExpectNoSegment);
        test.execute(&AckReceived(Wrap32::new(
            isn.raw_value().wrapping_add(1000),
        ))); // invalid ackno received here, should not reset
        test.execute(&Tick::new(10).with_max_retx_exceeded(false)); // RTO timer should still be double
        test.execute(&ExpectNoSegment);
    }

    // test credit: Ava Jih-Schiff
    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test = TCPSenderTestHarness::new("Receiving before transmit I", cfg);
        test.execute(&AckReceived(isn).with_win(3).without_push()); // invalid ack but window is set
        test.execute(&ExpectNoSegment);
        test.execute(&Push::new("abc").with_close());
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(2)
                .with_seqno(isn),
        );
        test.execute(&ExpectSeqno(isn + 3));
        test.execute(&ExpectSeqnosInFlight(3));
        test.execute(&AckReceived(isn + 3).with_win(1));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_payload_size(1)
                .with_seqno(isn + 3),
        );
        test.execute(&AckReceived(isn + 4).with_win(1));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_fin(true)
                .with_payload_size(0)
                .with_seqno(isn + 4),
        );
    }

    // test credit: Majd Nasra
    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        let rto = rd.range(30, 10000);
        cfg.isn = isn;
        cfg.rt_timeout = rto as u16;

        let mut test = TCPSenderTestHarness::new("When queue is empty, timer is stopped", cfg);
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
        test.execute(&AckReceived(isn + 1));
        test.execute(&Tick::new(rto - 1));
        test.execute(&Push::new("abc"));
        test.execute(&ExpectMessage::new().with_data("abc"));
        test.execute(&Tick::new(rto - 1));
        test.execute(&ExpectNoSegment);
        test.execute(&Tick::new(1));
        test.execute(&ExpectMessage::new().with_data("abc"));
    }

    // test credit: Majd Nasra
    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test = TCPSenderTestHarness::new("Receiving before transmit II", cfg);
        test.execute(
            &Receive::new(TCPReceiverMessage {
                ackno: None,
                window_size: 1024,
                RST: false,
            })
            .without_push(),
        );
        test.execute(&Push::new("01234567").with_close());
        test.execute(
            &ExpectMessage::new()
                .with_data("01234567")
                .with_syn(true)
                .with_seqno(isn)
                .with_fin(true),
        );
        test.execute(&ExpectSeqno(isn + 10));
        test.execute(&ExpectSeqnosInFlight(10));
        test.execute(&ExpectNoSegment);
        test.execute(&HasError(false));
    }

    // test credit: Sasha Moore
    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test = TCPSenderTestHarness::new("Receiving before transmit III", cfg);
        // Set window size without having sent an acknowledgment
        test.execute(
            &Receive::new(TCPReceiverMessage {
                ackno: None,
                window_size: 1024,
                RST: false,
            })
            .without_push(),
        );
        test.execute(&ExpectNoSegment);
        test.execute(&Close);
        test.execute(
            &ExpectMessage::new()
                .with_syn(true)
                .with_fin(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&ExpectNoSegment);
    }

    // test credit: Chuyi Zhang
    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;
        let nicechars = b"abcdefghijklmnopqrstuvwxyz";
        let mut bigstring = Vec::new();
        for _ in 0..TCPConfig::DEFAULT_CAPACITY {
            bigstring.push(nicechars[(rd.next() as usize) % nicechars.len()]);
        }
        let window_size: u64 = 63999;
        let mut test = TCPSenderTestHarness::new("Large payload and FIN", cfg);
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
        test.execute(&AckReceived(isn + 1).with_win(window_size as u16));
        test.execute(&ExpectSeqno(isn + 1));
        test.execute(&ExpectSeqnosInFlight(0));
        test.execute(&Push::new(bigstring.clone()).with_close());
        let mut i: u64 = 0;
        while i + TCPConfig::MAX_PAYLOAD_SIZE < window_size {
            test.execute(
                &ExpectMessage::new()
                    .with_no_flags()
                    .with_payload_size(TCPConfig::MAX_PAYLOAD_SIZE)
                    .with_data(&bigstring[i as usize..(i + TCPConfig::MAX_PAYLOAD_SIZE) as usize])
                    .with_seqno(isn + 1 + i as u32),
            );
            i += TCPConfig::MAX_PAYLOAD_SIZE;
        }

        test.execute(
            &ExpectMessage::new()
                .with_payload_size(window_size - i)
                .with_data(&bigstring[i as usize..(i + 999) as usize])
                .with_no_flags(),
        );
        test.execute(&ExpectSeqnosInFlight(window_size));
        test.execute(&AckReceived(isn + window_size as u32 + 1).with_win(window_size as u16));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(1)
                .with_data(&bigstring[bigstring.len() - 1..])
                .with_fin(true),
        );
        test.execute(&ExpectSeqnosInFlight(2));
        test.execute(&AckReceived(isn + bigstring.len() as u32 + 2).with_win(window_size as u16));
        test.execute(&ExpectSeqno(isn + bigstring.len() as u32 + 2));
        test.execute(&ExpectSeqnosInFlight(0));
    }

    // credit: Jad Bitar
    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(u32::MAX - 10);
        cfg.isn = isn;
        let mut test =
            TCPSenderTestHarness::new("Sender's outgoing sequence number wraps around", cfg);
        // syn
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&ExpectSeqno(isn + 1)); // seqno is UINT32_MAX - 9
        test.execute(&ExpectSeqnosInFlight(1));
        // receiver acks SYN with large window
        test.execute(&AckReceived(isn + 1).with_win(100));
        test.execute(&ExpectSeqnosInFlight(0));
        // we send 30 bytes of data in three segments
        test.execute(&Push::new(vec![b'a'; 10]));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_payload_size(10)
                .with_data(vec![b'a'; 10])
                .with_seqno(isn + 1),
        );
        test.execute(&Push::new(vec![b'b'; 10]));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_payload_size(10)
                .with_data(vec![b'b'; 10])
                .with_seqno(isn + 11),
        );
        test.execute(&Push::new(vec![b'c'; 10]));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_payload_size(10)
                .with_data(vec![b'c'; 10])
                .with_seqno(isn + 21),
        );
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqno(isn + 31));
        test.execute(&ExpectSeqnosInFlight(30));
        // ack first segment
        test.execute(&AckReceived(isn + 11).with_win(100));
        test.execute(&ExpectSeqnosInFlight(20));
        test.execute(&AckReceived(isn + 21).with_win(100));
        test.execute(&ExpectSeqnosInFlight(10));
        test.execute(&AckReceived(isn + 31).with_win(100));
        test.execute(&ExpectSeqnosInFlight(0)); // all acked
        test.execute(&ExpectNoSegment);
    }

    // Extra test created by Niklas Vainio (edited by KW)
    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test =
            TCPSenderTestHarness::new("Outstanding bytes occupy space in the window", cfg);
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&Push::new("abcdef"));
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqno(isn + 1));
        test.execute(&AckReceived(isn + 1).with_win(3));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(3)
                .with_data("abc")
                .with_seqno(isn + 1),
        );
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectSeqno(isn + 4));

        test.execute(&Push::new("ghijkl"));
        test.execute(&ExpectNoSegment);
        test.execute(&AckReceived(isn + 1).with_win(5));
        test.execute(
            &ExpectMessage::new()
                .with_payload_size(2)
                .with_data("de")
                .with_seqno(isn + 4),
        );
        test.execute(&ExpectNoSegment);
    }

    // test credit: Michael Nixon
    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;

        let mut test = TCPSenderTestHarness::new("Impossible ACK ignored; valid ACK accepted", cfg);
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
        test.execute(&AckReceived(isn + (u32::MAX - 4)));
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&AckReceived(isn + (u32::MAX - 3)));
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&AckReceived(isn + (u32::MAX - 2)));
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&AckReceived(isn + (u32::MAX - 1)));
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&AckReceived(isn + u32::MAX));
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&AckReceived(isn));
        test.execute(&ExpectSeqnosInFlight(1));
        test.execute(&AckReceived(isn + 1));
        test.execute(&ExpectSeqnosInFlight(0));
    }

    // test credit: Grace Luo
    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;
        cfg.rt_timeout = 1000; // 1 second RTO

        let mut test = TCPSenderTestHarness::new(
            "Duplicate ACK should not reset consecutive retransmissions",
            cfg,
        );

        // Send SYN
        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );
        test.execute(&ExpectNoSegment);
        test.execute(&ExpectConsecutiveRetransmissions(0));

        // Receive ACK for SYN
        test.execute(&AckReceived(isn + 1));
        test.execute(&ExpectConsecutiveRetransmissions(0));

        // Send data
        test.execute(&Push::new("abcd"));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_data("abcd")
                .with_seqno(isn + 1),
        );
        test.execute(&ExpectNoSegment);

        // restransmission
        test.execute(&Tick::new(1000));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_data("abcd")
                .with_seqno(isn + 1),
        );
        test.execute(&ExpectConsecutiveRetransmissions(1));

        // receive a duplicate ACK
        test.execute(&AckReceived(isn + 1).without_push());

        // consecutive_retransmissions should still be 1
        // because the ACK didn't acknowledge any NEW data
        test.execute(&ExpectConsecutiveRetransmissions(1));

        test.execute(&HasError(false));
    }

    {
        let mut cfg = TCPConfig::default();
        let isn = Wrap32::new(rd.next() as u32);
        cfg.isn = isn;
        cfg.rt_timeout = 1000;

        let mut test = TCPSenderTestHarness::new(
            "Old/duplicate ACK should not reset RTO back to initial value",
            cfg,
        );

        test.execute(&Push::new(""));
        test.execute(
            &ExpectMessage::new()
                .with_syn(true)
                .with_payload_size(0)
                .with_seqno(isn),
        );

        // ACK the SYN
        test.execute(&AckReceived(isn + 1));

        // send data
        test.execute(&Push::new("abcd"));
        test.execute(
            &ExpectMessage::new()
                .with_no_flags()
                .with_data("abcd")
                .with_seqno(isn + 1),
        );

        // timeout and retransmit (RTO doubles to 2000ms, consecutive_retx = 1)
        test.execute(&Tick::new(1000));
        test.execute(&ExpectMessage::new().with_no_flags().with_data("abcd"));
        test.execute(&ExpectConsecutiveRetransmissions(1));

        // send duplicate ACK
        test.execute(&AckReceived(isn + 1).without_push());
        test.execute(&ExpectConsecutiveRetransmissions(1));

        // If RTO was incorrectly reset to initial value (1000ms), we'd get a retransmission at 1000ms
        // but since RTO should still be 2000ms, we shouldn't get one yet
        test.execute(&Tick::new(1000));
        test.execute(&ExpectNoSegment);

        // After another 1000ms (total 2000ms), now retransmit
        test.execute(&Tick::new(1000));
        test.execute(&ExpectMessage::new().with_no_flags().with_data("abcd"));
        test.execute(&ExpectConsecutiveRetransmissions(2));

        test.execute(&HasError(false));
    }
}
