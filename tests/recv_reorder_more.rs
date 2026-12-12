//! Port of `tests/recv_reorder_more.cc`.

mod byte_stream_test_harness;
mod common;
mod reassembler_test_harness;
mod receiver_test_harness;

use byte_stream_test_harness::*;
use imp::util::random::{get_random_engine, Random};
use imp::util::tcp_config::TCPConfig;
use imp::wrapping_integers::Wrap32;
use reassembler_test_harness::*;
use receiver_test_harness::*;

const NREPS: u32 = 64;

fn shuffle<T>(v: &mut [T], rd: &mut Random) {
    for i in (1..v.len()).rev() {
        let j = (rd.next() % (i as u64 + 1)) as usize;
        v.swap(i, j);
    }
}

fn do_test_1(cfg: &TCPConfig, rd: &mut Random) {
    let max_payload_size = TCPConfig::MAX_PAYLOAD_SIZE as u64;
    let recv_capacity = cfg.recv_capacity as u64;
    let rx_isn = Wrap32::new(rd.next() as u32);
    let mut test_1 =
        TCPReceiverTestHarness::new("non-overlapping out-of-order segments", cfg.recv_capacity);
    test_1.execute(&SegmentArrives::new().with_seqno(rx_isn).with_syn());
    let mut seq_size: Vec<(u64, u64)> = Vec::new();
    let mut datalen: u64 = 0;
    while datalen < recv_capacity {
        let size = (1 + rd.modulo(max_payload_size - 1)).min(recv_capacity - datalen);
        seq_size.push((datalen, size));
        datalen += size;
    }
    shuffle(&mut seq_size, rd);

    let d: Vec<u8> = (0..datalen).map(|_| rd.byte()).collect();

    let mut min_expect_ackno: u64 = 1;
    let mut max_expect_ackno: u64 = 1;
    for (off, sz) in &seq_size {
        test_1.execute(
            &SegmentArrives::new()
                .with_seqno(rx_isn + (1 + off) as u32)
                .with_data(&d[*off as usize..(*off + *sz) as usize]),
        );
        if off + 1 == min_expect_ackno {
            min_expect_ackno += sz;
        }
        max_expect_ackno += sz;
        test_1.execute(&ExpectAcknoBetween::new(
            rx_isn,
            *off,
            min_expect_ackno,
            max_expect_ackno,
        ));
    }

    test_1.execute(&BytesPending(0));
    test_1.execute(&ReadAll::new(d.as_slice()));
}

fn do_test_2(cfg: &TCPConfig, rd: &mut Random) {
    let max_payload_size = TCPConfig::MAX_PAYLOAD_SIZE as u64;
    let recv_capacity = cfg.recv_capacity as u64;
    let rx_isn = Wrap32::new(rd.next() as u32);
    let mut test_2 =
        TCPReceiverTestHarness::new("overlapping out-of-order segments", cfg.recv_capacity);
    test_2.execute(&SegmentArrives::new().with_seqno(rx_isn).with_syn());
    let mut seq_size: Vec<(u64, u64)> = Vec::new();
    let mut datalen: u64 = 0;
    while datalen < recv_capacity {
        let size = (1 + rd.modulo(max_payload_size - 1)).min(recv_capacity - datalen);
        let rem = max_payload_size - size;
        let offs: u64 = if rem == 0 {
            0
        } else if rem == 1 {
            1.min(datalen)
        } else {
            [datalen, rem, 1 + rd.modulo(rem - 1)]
                .into_iter()
                .min()
                .unwrap()
        };

        if size + offs > max_payload_size {
            panic!("test 2 internal error: bad payload size");
        }
        seq_size.push((datalen - offs, size + offs));
        datalen += size;
    }
    if datalen > recv_capacity {
        panic!("test 2 internal error: bad offset sequence");
    }
    shuffle(&mut seq_size, rd);

    let d: Vec<u8> = (0..datalen).map(|_| rd.byte()).collect();

    let mut min_expect_ackno: u64 = 1;
    let mut max_expect_ackno: u64 = 1;
    for (off, sz) in &seq_size {
        test_2.execute(
            &SegmentArrives::new()
                .with_seqno(rx_isn + (1 + off) as u32)
                .with_data(&d[*off as usize..(*off + *sz) as usize]),
        );
        if off + 1 <= min_expect_ackno && off + sz + 1 > min_expect_ackno {
            min_expect_ackno = sz + off;
        }
        max_expect_ackno += sz; // really loose because of overlap
        test_2.execute(&ExpectAcknoBetween::new(
            rx_isn,
            *off,
            min_expect_ackno,
            max_expect_ackno,
        ));
    }

    test_2.execute(&BytesPending(0));
    test_2.execute(&ReadAll::new(d.as_slice()));
}

#[test]
fn recv_reorder_more() {
    let mut cfg = TCPConfig::default();
    cfg.recv_capacity = 65000;
    let mut rd = get_random_engine();

    // non-overlapping out-of-order segments
    for _ in 0..NREPS {
        do_test_1(&cfg, &mut rd);
    }

    // overlapping out-of-order segments
    for _ in 0..NREPS {
        do_test_2(&cfg, &mut rd);
    }
}
