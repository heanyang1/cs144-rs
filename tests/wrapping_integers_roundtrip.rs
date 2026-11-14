//! Port of `tests/wrapping_integers_roundtrip.cc`.

use imp::util::random::get_random_engine;
use imp::wrapping_integers::Wrap32;

fn check_roundtrip(isn: Wrap32, value: u64, checkpoint: u64) {
    if Wrap32::wrap(value, isn).unwrap(isn, checkpoint) != value {
        panic!(
            "Expected unwrap(wrap()) to recover same value, and it didn't!\n  \
             unwrap(wrap(value, isn), isn, checkpoint) did not equal value\n  \
             where value = {value}, isn = Wrap32<{}>, and checkpoint = {checkpoint}\n  \
             (Difference between value and checkpoint is {}.)\n",
            isn.raw_value(),
            value.wrapping_sub(checkpoint),
        );
    }
}

#[test]
fn wrapping_integers_roundtrip() {
    let mut rd = get_random_engine();
    let big_offset: u64 = (1u64 << 31) - 1;

    for _ in 0..250000u32 {
        let isn = Wrap32::new(rd.next() as u32);
        let val = rd.range(big_offset, 1u64 << 63);
        let offset = rd.range(0, (1u64 << 31) - 1) as u64;

        check_roundtrip(isn, val, val);
        check_roundtrip(isn, val + 1, val);
        check_roundtrip(isn, val - 1, val);
        check_roundtrip(isn, val + offset, val);
        check_roundtrip(isn, val - offset, val);
        check_roundtrip(isn, val + big_offset, val);
        check_roundtrip(isn, val - big_offset, val);
    }
}
