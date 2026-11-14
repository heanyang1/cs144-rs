//! Port of `tests/recv_reorder.cc`.

mod byte_stream_test_harness;
mod common;
mod reassembler_test_harness;
mod receiver_test_harness;

use byte_stream_test_harness::*;
use imp::util::random::get_random_engine;
use imp::wrapping_integers::Wrap32;
use reassembler_test_harness::*;
use receiver_test_harness::*;

#[test]
fn recv_reorder() {
    let mut rd = get_random_engine();

    {
        let isn: u32 = rd.next() as u32;
        let mut test = TCPReceiverTestHarness::new("in-window, later segment", 2358);
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(1)))));
        test.execute(
            &SegmentArrives::new()
                .with_seqno(isn.wrapping_add(10))
                .with_data("abcd"),
        );
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(1)))));
        test.execute(&ReadAll::new(""));
        test.execute(&BytesPending(4));
        test.execute(&BytesPushed(0));
    }

    {
        let isn: u32 = rd.next() as u32;
        let mut test =
            TCPReceiverTestHarness::new("in-window, later segment, then hole filled", 2358);
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(1)))));
        test.execute(
            &SegmentArrives::new()
                .with_seqno(isn.wrapping_add(5))
                .with_data("efgh"),
        );
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(1)))));
        test.execute(&ReadAll::new(""));
        test.execute(&BytesPending(4));
        test.execute(&BytesPushed(0));
        test.execute(
            &SegmentArrives::new()
                .with_seqno(isn.wrapping_add(1))
                .with_data("abcd"),
        );
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(9)))));
        test.execute(&ReadAll::new("abcdefgh"));
        test.execute(&BytesPending(0));
        test.execute(&BytesPushed(8));
    }

    {
        let isn: u32 = rd.next() as u32;
        let mut test = TCPReceiverTestHarness::new("hole filled bit-by-bit", 2358);
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(1)))));
        test.execute(
            &SegmentArrives::new()
                .with_seqno(isn.wrapping_add(5))
                .with_data("efgh"),
        );
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(1)))));
        test.execute(&ReadAll::new(""));
        test.execute(&BytesPending(4));
        test.execute(&BytesPushed(0));
        test.execute(
            &SegmentArrives::new()
                .with_seqno(isn.wrapping_add(1))
                .with_data("ab"),
        );
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(3)))));
        test.execute(&ReadAll::new("ab"));
        test.execute(&BytesPending(4));
        test.execute(&BytesPushed(2));
        test.execute(
            &SegmentArrives::new()
                .with_seqno(isn.wrapping_add(3))
                .with_data("cd"),
        );
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(9)))));
        test.execute(&ReadAll::new("cdefgh"));
        test.execute(&BytesPending(0));
        test.execute(&BytesPushed(8));
    }

    {
        let isn: u32 = rd.next() as u32;
        let mut test = TCPReceiverTestHarness::new("many gaps, filled bit-by-bit", 2358);
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(1)))));
        test.execute(
            &SegmentArrives::new()
                .with_seqno(isn.wrapping_add(5))
                .with_data("e"),
        );
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(1)))));
        test.execute(&ReadAll::new(""));
        test.execute(&BytesPending(1));
        test.execute(&BytesPushed(0));
        test.execute(
            &SegmentArrives::new()
                .with_seqno(isn.wrapping_add(7))
                .with_data("g"),
        );
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(1)))));
        test.execute(&ReadAll::new(""));
        test.execute(&BytesPending(2));
        test.execute(&BytesPushed(0));
        test.execute(
            &SegmentArrives::new()
                .with_seqno(isn.wrapping_add(3))
                .with_data("c"),
        );
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(1)))));
        test.execute(&ReadAll::new(""));
        test.execute(&BytesPending(3));
        test.execute(&BytesPushed(0));
        test.execute(
            &SegmentArrives::new()
                .with_seqno(isn.wrapping_add(1))
                .with_data("ab"),
        );
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(4)))));
        test.execute(&ReadAll::new("abc"));
        test.execute(&BytesPending(2));
        test.execute(&BytesPushed(3));
        test.execute(
            &SegmentArrives::new()
                .with_seqno(isn.wrapping_add(6))
                .with_data("f"),
        );
        test.execute(&BytesPending(3));
        test.execute(&BytesPushed(3));
        test.execute(&ReadAll::new(""));
        test.execute(
            &SegmentArrives::new()
                .with_seqno(isn.wrapping_add(4))
                .with_data("d"),
        );
        test.execute(&BytesPending(0));
        test.execute(&BytesPushed(7));
        test.execute(&ReadAll::new("defg"));
    }

    {
        let isn: u32 = rd.next() as u32;
        let mut test = TCPReceiverTestHarness::new("many gaps, then subsumed", 2358);
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(1)))));
        test.execute(
            &SegmentArrives::new()
                .with_seqno(isn.wrapping_add(5))
                .with_data("e"),
        );
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(1)))));
        test.execute(&ReadAll::new(""));
        test.execute(&BytesPending(1));
        test.execute(&BytesPushed(0));
        test.execute(
            &SegmentArrives::new()
                .with_seqno(isn.wrapping_add(7))
                .with_data("g"),
        );
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(1)))));
        test.execute(&ReadAll::new(""));
        test.execute(&BytesPending(2));
        test.execute(&BytesPushed(0));
        test.execute(
            &SegmentArrives::new()
                .with_seqno(isn.wrapping_add(3))
                .with_data("c"),
        );
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(1)))));
        test.execute(&ReadAll::new(""));
        test.execute(&BytesPending(3));
        test.execute(&BytesPushed(0));
        test.execute(
            &SegmentArrives::new()
                .with_seqno(isn.wrapping_add(1))
                .with_data("abcdefgh"),
        );
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(9)))));
        test.execute(&ReadAll::new("abcdefgh"));
        test.execute(&BytesPending(0));
        test.execute(&BytesPushed(8));
    }
}
