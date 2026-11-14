//! Port of `tests/recv_close.cc`.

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
fn recv_close() {
    let mut rd = get_random_engine();

    {
        let isn: u32 = rd.next() as u32;
        let mut test = TCPReceiverTestHarness::new("close 1", 4000);
        test.execute(&HasAckno(false));
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        test.execute(&IsClosed(false));
        test.execute(
            &SegmentArrives::new()
                .with_fin()
                .with_seqno(isn.wrapping_add(1)),
        );
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(2)))));
        test.execute(&BytesPending(0));
        test.execute(&Peek::new(""));
        test.execute(&BytesPushed(0));
        test.execute(&IsClosed(true));
    }

    {
        let isn: u32 = rd.next() as u32;
        let mut test = TCPReceiverTestHarness::new("close 2", 4000);
        test.execute(&HasAckno(false));
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        test.execute(&IsClosed(false));
        test.execute(
            &SegmentArrives::new()
                .with_fin()
                .with_seqno(isn.wrapping_add(1))
                .with_data("a"),
        );
        test.execute(&IsClosed(true));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(3)))));
        test.execute(&BytesPending(0));
        test.execute(&ReadAll::new("a"));
        test.execute(&BytesPushed(1));
        test.execute(&IsClosed(true));
        test.execute(&IsFinished(true));
    }

    // test credit: Derek Askaryar
    {
        let isn: u32 = rd.next() as u32;
        let mut test = TCPReceiverTestHarness::new("close 3", 2358);
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(1)))));
        test.execute(
            &SegmentArrives::new()
                .with_seqno(isn.wrapping_add(1))
                .with_data("abc"),
        );
        test.execute(&ReadAll::new("abc"));
        test.execute(&BytesPushed(3));
        test.execute(
            &SegmentArrives::new()
                .with_seqno(isn.wrapping_add(4))
                .with_fin(),
        );
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(5)))));
        test.execute(&BytesPending(0));
        test.execute(&IsClosed(true));
        test.execute(&IsFinished(true));
    }
}
