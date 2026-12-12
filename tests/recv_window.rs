//! Port of `tests/recv_window.cc`.

mod byte_stream_test_harness;
mod common;
mod reassembler_test_harness;
mod receiver_test_harness;

use byte_stream_test_harness::*;
use imp::wrapping_integers::Wrap32;
use reassembler_test_harness::*;
use receiver_test_harness::*;

#[test]
fn recv_window() {
    {
        let cap = 4000usize;
        let isn: u32 = 23452;
        let mut test = TCPReceiverTestHarness::new("window size decreases appropriately", cap);
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn + 1))));
        test.execute(&ExpectWindow(cap as u16));
        test.execute(&SegmentArrives::new().with_seqno(isn + 1).with_data("abcd"));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn + 5))));
        test.execute(&ExpectWindow((cap - 4) as u16));
        test.execute(&SegmentArrives::new().with_seqno(isn + 9).with_data("ijkl"));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn + 5))));
        test.execute(&ExpectWindow((cap - 4) as u16));
        test.execute(&SegmentArrives::new().with_seqno(isn + 5).with_data("efgh"));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn + 13))));
        test.execute(&ExpectWindow((cap - 12) as u16));
    }

    {
        let cap = 4000usize;
        let isn: u32 = 23452;
        let mut test = TCPReceiverTestHarness::new("window size expands after pop", cap);
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn + 1))));
        test.execute(&ExpectWindow(cap as u16));
        test.execute(&SegmentArrives::new().with_seqno(isn + 1).with_data("abcd"));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn + 5))));
        test.execute(&ExpectWindow((cap - 4) as u16));
        test.execute(&ReadAll::new("abcd"));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn + 5))));
        test.execute(&ExpectWindow(cap as u16));
    }

    {
        let cap = 2usize;
        let isn: u32 = 23452;
        let mut test = TCPReceiverTestHarness::new("arriving segment with high seqno", cap);
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        test.execute(&SegmentArrives::new().with_seqno(isn + 2).with_data("bc"));
        test.execute(&BytesPushed(0));
        test.execute(&SegmentArrives::new().with_seqno(isn + 1).with_data("a"));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn + 3))));
        test.execute(&ExpectWindow(0));
        test.execute(&BytesPushed(2));
        test.execute(&ReadAll::new("ab"));
        test.execute(&ExpectWindow(2));
    }

    {
        let cap = 4usize;
        let isn: u32 = 294058;
        let mut test = TCPReceiverTestHarness::new("arriving segment with low seqno", cap);
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        test.execute(&SegmentArrives::new().with_data("ab").with_seqno(isn + 1));
        test.execute(&BytesPushed(2));
        test.execute(&ExpectWindow((cap - 2) as u16));
        test.execute(&SegmentArrives::new().with_data("abc").with_seqno(isn + 1));
        test.execute(&BytesPushed(3));
        test.execute(&ExpectWindow((cap - 3) as u16));
        test.execute(&ReadAll::new("abc"));
    }

    {
        let cap = 4usize;
        let isn: u32 = 23452;
        let mut test = TCPReceiverTestHarness::new("segment overflowing window on left side", cap);
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        test.execute(&SegmentArrives::new().with_seqno(isn + 1).with_data("ab"));
        test.execute(&SegmentArrives::new().with_seqno(isn + 3).with_data("cdef"));
        test.execute(&ReadAll::new("abcd"));
    }

    {
        let cap = 4usize;
        let isn: u32 = 23452;
        let mut test = TCPReceiverTestHarness::new("segment matching window", cap);
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        test.execute(&SegmentArrives::new().with_seqno(isn + 1).with_data("ab"));
        test.execute(&SegmentArrives::new().with_seqno(isn + 3).with_data("cd"));
        test.execute(&ReadAll::new("abcd"));
    }

    // credit for test: Jared Wasserman + Anonymous
    {
        let cap = 4usize;
        let isn: u32 = 23452;
        let mut test =
            TCPReceiverTestHarness::new("byte with invalid stream index should be ignored", cap);
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        test.execute(&SegmentArrives::new().with_seqno(isn).with_data("a"));
        test.execute(&BytesPushed(0));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn + 1))));
        test.execute(&BytesPending(0));
    }
}
