//! Port of `tests/wrapping_integers_wrap.cc`.

mod common;

use common::test_should_be;
use imp::wrapping_integers::Wrap32;

#[test]
fn wrapping_integers_wrap() {
    test_should_be!(
        Wrap32::wrap(3 * (1u64 << 32), Wrap32::new(0)),
        Wrap32::new(0)
    );
    test_should_be!(
        Wrap32::wrap((3 * (1u64 << 32)) + 17, Wrap32::new(15)),
        Wrap32::new(32)
    );
    test_should_be!(
        Wrap32::wrap((7 * (1u64 << 32)) - 2, Wrap32::new(15)),
        Wrap32::new(13)
    );
}
