//! Port of `tests/wrapping_integers_unwrap.cc`.

mod common;

use common::test_should_be;
use imp::wrapping_integers::Wrap32;

#[test]
fn wrapping_integers_unwrap() {
    // Unwrap the first byte after ISN
    test_should_be!(Wrap32::new(1).unwrap(Wrap32::new(0), 0), 1u64);
    // Unwrap the first byte after the first wrap
    test_should_be!(
        Wrap32::new(1).unwrap(Wrap32::new(0), u32::MAX as u64),
        (1u64 << 32) + 1
    );
    // Unwrap the last byte before the third wrap
    test_should_be!(
        Wrap32::new(u32::MAX - 1).unwrap(Wrap32::new(0), 3 * (1u64 << 32)),
        (3 * (1u64 << 32)) - 2
    );
    // Unwrap the 10th from last byte before the third wrap
    test_should_be!(
        Wrap32::new(u32::MAX - 10).unwrap(Wrap32::new(0), 3 * (1u64 << 32)),
        (3 * (1u64 << 32)) - 11
    );
    // Non-zero ISN
    test_should_be!(
        Wrap32::new(u32::MAX).unwrap(Wrap32::new(10), 3 * (1u64 << 32)),
        (3 * (1u64 << 32)) - 11
    );
    // Big unwrap
    test_should_be!(
        Wrap32::new(u32::MAX).unwrap(Wrap32::new(0), 0),
        u32::MAX as u64
    );
    // Unwrap a non-zero ISN
    test_should_be!(Wrap32::new(16).unwrap(Wrap32::new(16), 0), 0u64);

    // Big unwrap with non-zero ISN
    test_should_be!(Wrap32::new(15).unwrap(Wrap32::new(16), 0), u32::MAX as u64);
    // Big unwrap with non-zero ISN
    test_should_be!(
        Wrap32::new(0).unwrap(Wrap32::new(i32::MAX as u32), 0),
        (i32::MAX as u64) + 2
    );
    // Barely big unwrap with non-zero ISN
    test_should_be!(
        Wrap32::new(u32::MAX).unwrap(Wrap32::new(i32::MAX as u32), 0),
        1u64 << 31
    );
    // Nearly big unwrap with non-zero ISN
    test_should_be!(
        Wrap32::new(u32::MAX).unwrap(Wrap32::new(1u32 << 31), 0),
        (u32::MAX as u64) >> 1
    );
    // Big unwrap with non-zero ISN and low non-zero checkpoint
    // test credit: Thanawan Atchariyachanvanit
    test_should_be!(Wrap32::new(0).unwrap(Wrap32::new(1), 1), u32::MAX as u64);
}
