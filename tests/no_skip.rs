//! Port of `tests/no_skip.cc`: fails if the TEST_ONLY environment variable
//! is set, to remind you to unset it.

mod common;

use common::test_only;

#[test]
fn no_skip() {
    if let Some(run_only) = test_only() {
        eprintln!();
        eprintln!();
        eprintln!("Tests skipped except \"{run_only}\"");
        eprintln!("Run: `unset TEST_ONLY` to clear this.");
        panic!("some tests skipped");
    }
}
