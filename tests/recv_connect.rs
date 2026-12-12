//! Port of `tests/recv_connect.cc`.

mod byte_stream_test_harness;
mod common;
mod reassembler_test_harness;
mod receiver_test_harness;

use byte_stream_test_harness::*;
use imp::wrapping_integers::Wrap32;
use reassembler_test_harness::*;
use receiver_test_harness::*;

#[test]
fn recv_connect() {
    {
        let mut test = TCPReceiverTestHarness::new("connect 1", 4000);
        test.execute(&ExpectWindow(4000));
        test.execute(&ExpectAckno::none());
        test.execute(&BytesPending(0));
        test.execute(&BytesPushed(0));
        test.execute(&SegmentArrives::new().with_syn().with_seqno(0u32));
        test.execute(&ExpectAckno(Some(Wrap32::new(1))));
        test.execute(&BytesPending(0));
        test.execute(&BytesPushed(0));
    }

    {
        let mut test = TCPReceiverTestHarness::new("connect 2", 5435);
        test.execute(&ExpectAckno::none());
        test.execute(&BytesPending(0));
        test.execute(&BytesPushed(0));
        test.execute(&SegmentArrives::new().with_syn().with_seqno(89347598u32));
        test.execute(&ExpectAckno(Some(Wrap32::new(89347599))));
        test.execute(&BytesPending(0));
        test.execute(&BytesPushed(0));
    }

    {
        let mut test = TCPReceiverTestHarness::new("connect 3", 5435);
        test.execute(&ExpectAckno::none());
        test.execute(&BytesPending(0));
        test.execute(&BytesPushed(0));
        test.execute(&SegmentArrives::new().with_seqno(893475u32).without_ackno());
        test.execute(&ExpectAckno::none());
        test.execute(&BytesPending(0));
        test.execute(&BytesPushed(0));
    }

    {
        let mut test = TCPReceiverTestHarness::new("connect 4", 5435);
        test.execute(&ExpectAckno::none());
        test.execute(&BytesPending(0));
        test.execute(&BytesPushed(0));
        test.execute(
            &SegmentArrives::new()
                .with_fin()
                .with_seqno(893475u32)
                .without_ackno(),
        );
        test.execute(&ExpectAckno::none());
        test.execute(&BytesPending(0));
        test.execute(&BytesPushed(0));
    }

    {
        let mut test = TCPReceiverTestHarness::new("connect 5", 5435);
        test.execute(&ExpectAckno::none());
        test.execute(&BytesPending(0));
        test.execute(&BytesPushed(0));
        test.execute(
            &SegmentArrives::new()
                .with_fin()
                .with_seqno(893475u32)
                .without_ackno(),
        );
        test.execute(&ExpectAckno::none());
        test.execute(&BytesPending(0));
        test.execute(&BytesPushed(0));
        test.execute(&SegmentArrives::new().with_syn().with_seqno(89347598u32));
        test.execute(&ExpectAckno(Some(Wrap32::new(89347599))));
        test.execute(&BytesPending(0));
        test.execute(&BytesPushed(0));
    }

    {
        let mut test = TCPReceiverTestHarness::new("connect 6", 4000);
        test.execute(&SegmentArrives::new().with_syn().with_seqno(5u32).with_fin());
        test.execute(&IsClosed(true));
        test.execute(&ExpectAckno(Some(Wrap32::new(7))));
        test.execute(&BytesPending(0));
        test.execute(&BytesPushed(0));
    }

    // credits: Jad Bitar
    {
        let isn: u32 = 5000;
        let mut test = TCPReceiverTestHarness::new("Retransmitted SYN", 4000);
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn + 1))));
        test.execute(&BytesPushed(0));
        test.execute(&SegmentArrives::new().with_seqno(isn + 1).with_data("hello"));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn + 6))));
        test.execute(&BytesPushed(5));
        test.execute(&ReadAll::new("hello"));
        // SYN retransmitted
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn + 6))));
        test.execute(&BytesPushed(5)); // 5 not 0!!
        test.execute(&SegmentArrives::new().with_seqno(isn + 6).with_data("world"));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn + 11))));
        test.execute(&BytesPushed(10));
        test.execute(&ReadAll::new("world"));
    }

    {
        let mut test = TCPReceiverTestHarness::new("window size zero", 0);
        test.execute(&ExpectWindow(0));
    }

    {
        let mut test = TCPReceiverTestHarness::new("window size 50", 50);
        test.execute(&ExpectWindow(50));
    }

    {
        let mut test = TCPReceiverTestHarness::new("window size at max", u16::MAX as usize);
        test.execute(&ExpectWindow(u16::MAX));
    }

    {
        let mut test = TCPReceiverTestHarness::new("window size at max+1", u16::MAX as usize + 1);
        test.execute(&ExpectWindow(u16::MAX));
    }

    {
        let mut test = TCPReceiverTestHarness::new("window size at max+5", u16::MAX as usize + 5);
        test.execute(&ExpectWindow(u16::MAX));
    }

    {
        let mut test = TCPReceiverTestHarness::new("window size at 10M", 10_000_000);
        test.execute(&ExpectWindow(u16::MAX));
    }
}
