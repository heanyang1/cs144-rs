//! Port of `tests/reassembler_win.cc`.

mod byte_stream_test_harness;
mod common;
mod reassembler_test_harness;

use byte_stream_test_harness::*;
use imp::util::random::{get_random_engine, Random};
use reassembler_test_harness::*;

const NREPS: u64 = 32;
const NSEGS: u64 = 128;
const MAX_SEG_LEN: u64 = 2048;

fn shuffle<T>(v: &mut [T], rd: &mut Random) {
    for i in (1..v.len()).rev() {
        let j = (rd.next() % (i as u64 + 1)) as usize;
        v.swap(i, j);
    }
}

#[test]
fn reassembler_win() {
    let mut rd = get_random_engine();

    // overlapping segments
    for rep_no in 0..NREPS {
        let mut sr = ReassemblerTestHarness::new(
            &format!("win test {rep_no}"),
            (NSEGS * MAX_SEG_LEN) as usize,
        );

        let mut seq_size: Vec<(u64, u64)> = Vec::new();
        let mut offset: u64 = 0;
        for _ in 0..NSEGS {
            let size = 1 + rd.modulo(MAX_SEG_LEN - 1);
            let offs = offset.min(1 + rd.modulo(1023));
            seq_size.push((offset - offs, size + offs));
            offset += size;
        }
        shuffle(&mut seq_size, &mut rd);

        let d: Vec<u8> = (0..offset).map(|_| rd.byte()).collect();

        for (off, sz) in seq_size {
            sr.execute(
                &Insert::new(&d[off as usize..(off + sz) as usize], off as usize)
                    .is_last_status(off + sz == offset),
            );
        }

        sr.execute(&ReadAll::new(d.as_slice()));
    }
}
