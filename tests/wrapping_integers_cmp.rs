//! Port of `tests/wrapping_integers_cmp.cc`.

mod common;

use common::test_should_be;
use imp::util::random::get_random_engine;
use imp::wrapping_integers::Wrap32;

#[test]
fn wrapping_integers_cmp() {
    // Comparing low-number adjacent seqnos
    test_should_be!(Wrap32::new(3) != Wrap32::new(1), true);
    test_should_be!(Wrap32::new(3) == Wrap32::new(1), false);

    const N_REPS: usize = 32768;

    let mut rd = get_random_engine();

    for _ in 0..N_REPS {
        let n = rd.next() as u32;
        let diff = rd.next() as u8;
        let m = n.wrapping_add(diff as u32);
        test_should_be!(Wrap32::new(n) == Wrap32::new(m), n == m);
        test_should_be!(Wrap32::new(n) != Wrap32::new(m), n != m);
    }
}
