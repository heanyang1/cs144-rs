//! Port of `tests/recv_transmit.cc`.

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
fn recv_transmit() {
    let mut rd = get_random_engine();

    {
        let mut test = TCPReceiverTestHarness::new("transmit 1", 4000);
        test.execute(&SegmentArrives::new().with_syn().with_seqno(0u32));
        test.execute(&SegmentArrives::new().with_seqno(1u32).with_data("abcd"));
        test.execute(&ExpectAckno(Some(Wrap32::new(5))));
        test.execute(&ReadAll::new("abcd"));
        test.execute(&BytesPending(0));
        test.execute(&BytesPushed(4));
    }

    {
        let isn: u32 = 384678;
        let mut test = TCPReceiverTestHarness::new("transmit 2", 4000);
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        test.execute(&SegmentArrives::new().with_seqno(isn + 1).with_data("abcd"));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn + 5))));
        test.execute(&BytesPending(0));
        test.execute(&BytesPushed(4));
        test.execute(&ReadAll::new("abcd"));
        test.execute(&SegmentArrives::new().with_seqno(isn + 5).with_data("efgh"));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn + 9))));
        test.execute(&BytesPending(0));
        test.execute(&BytesPushed(8));
        test.execute(&ReadAll::new("efgh"));
    }

    {
        let isn: u32 = 5;
        let mut test = TCPReceiverTestHarness::new("transmit 3", 4000);
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        test.execute(&SegmentArrives::new().with_seqno(isn + 1).with_data("abcd"));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn + 5))));
        test.execute(&BytesPending(0));
        test.execute(&BytesPushed(4));
        test.execute(&SegmentArrives::new().with_seqno(isn + 5).with_data("efgh"));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn + 9))));
        test.execute(&BytesPending(0));
        test.execute(&BytesPushed(8));
        test.execute(&ReadAll::new("abcdefgh"));
    }

    // Many (arrive/read)s
    {
        let mut test = TCPReceiverTestHarness::new("transmit 4", 4000);
        let max_block_size: u32 = 10;
        let n_rounds: u32 = 10000;
        let isn: u32 = 893472;
        let mut bytes_sent: u64 = 0;
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        for i in 0..n_rounds {
            let block_size = rd.range(1, max_block_size as u64) as u32;
            let data: Vec<u8> = (0..block_size)
                .map(|j| b'a' + ((i + j) % 26) as u8)
                .collect();
            test.execute(&ExpectAckno(Some(Wrap32::new(
                ((isn as u64) + bytes_sent + 1) as u32,
            ))));
            test.execute(&BytesPushed(bytes_sent));
            test.execute(
                &SegmentArrives::new()
                    .with_seqno(((isn as u64) + bytes_sent + 1) as u32)
                    .with_data(data.clone()),
            );
            bytes_sent += block_size as u64;
            test.execute(&ReadAll::new(data));
        }
    }

    // Many arrives, one read
    {
        let max_block_size: u64 = 10;
        let n_rounds: u64 = 100;
        let mut test =
            TCPReceiverTestHarness::new("transmit 5", (max_block_size * n_rounds) as usize);
        let isn: u32 = 238;
        let mut bytes_sent: u64 = 0;
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        let mut all_data = Vec::new();
        for i in 0..n_rounds {
            let block_size = rd.range(1, max_block_size) as u32;
            let mut data = Vec::new();
            for j in 0..block_size {
                let c = b'a' + ((i as u32 + j) % 26) as u8;
                data.push(c);
                all_data.push(c);
            }
            test.execute(&ExpectAckno(Some(Wrap32::new(
                ((isn as u64) + bytes_sent + 1) as u32,
            ))));
            test.execute(&BytesPushed(bytes_sent));
            test.execute(
                &SegmentArrives::new()
                    .with_seqno(((isn as u64) + bytes_sent + 1) as u32)
                    .with_data(data),
            );
            bytes_sent += block_size as u64;
        }
        test.execute(&ReadAll::new(all_data));
    }
}
