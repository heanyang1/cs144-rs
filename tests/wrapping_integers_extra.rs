//! Port of `tests/wrapping_integers_extra.cc`.

mod common;

use common::test_should_be;
use imp::wrapping_integers::Wrap32;

#[test]
fn wrapping_integers_extra() {
    for checkpoint in 0u64..100000 {
        test_should_be!(
            Wrap32::wrap(0u64, Wrap32::new(19)).unwrap(Wrap32::new(19), checkpoint),
            0u64
        );
    }

    for checkpoint in 0u64..100000 {
        test_should_be!(
            Wrap32::wrap(1u64, Wrap32::new(19)).unwrap(Wrap32::new(19), checkpoint),
            1u64
        );
    }

    for checkpoint in (u32::MAX as u64 - 100000)..(u32::MAX as u64 + 100000) {
        test_should_be!(
            Wrap32::wrap(u32::MAX as u64 - 1, Wrap32::new(19)).unwrap(Wrap32::new(19), checkpoint),
            u32::MAX as u64 - 1
        );
    }

    for checkpoint in (u32::MAX as u64 - 100000)..(u32::MAX as u64 + 100000) {
        test_should_be!(
            Wrap32::wrap(u32::MAX as u64, Wrap32::new(19)).unwrap(Wrap32::new(19), checkpoint),
            u32::MAX as u64
        );
    }

    for checkpoint in (u32::MAX as u64 - 100000)..(u32::MAX as u64 + 100000) {
        test_should_be!(
            Wrap32::wrap(u32::MAX as u64 + 1, Wrap32::new(19)).unwrap(Wrap32::new(19), checkpoint),
            u32::MAX as u64 + 1
        );
    }

    for checkpoint in (u32::MAX as u64 - 100000)..(u32::MAX as u64 + 100000) {
        test_should_be!(
            Wrap32::wrap(u32::MAX as u64 + 2, Wrap32::new(19)).unwrap(Wrap32::new(19), checkpoint),
            u32::MAX as u64 + 2
        );
    }

    for checkpoint in ((2 * u32::MAX as u64) - 100000)..((2 * u32::MAX as u64) + 100000) {
        test_should_be!(
            Wrap32::wrap((2 * u32::MAX as u64) - 1, Wrap32::new(19))
                .unwrap(Wrap32::new(19), checkpoint),
            (2 * u32::MAX as u64) - 1
        );
    }

    for checkpoint in ((2 * u32::MAX as u64) - 100000)..((2 * u32::MAX as u64) + 100000) {
        test_should_be!(
            Wrap32::wrap(2 * u32::MAX as u64, Wrap32::new(19)).unwrap(Wrap32::new(19), checkpoint),
            2 * u32::MAX as u64
        );
    }

    for checkpoint in ((2 * u32::MAX as u64) - 100000)..((2 * u32::MAX as u64) + 100000) {
        test_should_be!(
            Wrap32::wrap((2 * u32::MAX as u64) + 1, Wrap32::new(19))
                .unwrap(Wrap32::new(19), checkpoint),
            (2 * u32::MAX as u64) + 1
        );
    }

    for checkpoint in ((2 * u32::MAX as u64) - 100000)..((2 * u32::MAX as u64) + 100000) {
        test_should_be!(
            Wrap32::wrap((2 * u32::MAX as u64) + 2, Wrap32::new(19))
                .unwrap(Wrap32::new(19), checkpoint),
            (2 * u32::MAX as u64) + 2
        );
    }

    for i in -100000i64..100000 {
        let n = (u32::MAX as i64 + i) as u64;
        test_should_be!(
            Wrap32::wrap(n, Wrap32::new(19)).unwrap(Wrap32::new(19), u32::MAX as u64),
            n
        );
    }

    for i in -100000i64..100000 {
        let n = (2 * u32::MAX as i64 + i) as u64;
        test_should_be!(
            Wrap32::wrap(n, Wrap32::new(19)).unwrap(Wrap32::new(19), 2 * u32::MAX as u64),
            n
        );
    }
}
