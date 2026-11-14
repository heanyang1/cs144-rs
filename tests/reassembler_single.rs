//! Port of `tests/reassembler_single.cc`.

mod byte_stream_test_harness;
mod common;
mod reassembler_test_harness;

use byte_stream_test_harness::*;
use reassembler_test_harness::*;

#[test]
fn reassembler_single() {
    {
        let mut test = ReassemblerTestHarness::new("construction", 65000);

        test.execute(&BytesPushed(0));
        test.execute(&IsFinished(false));
    }

    {
        let mut test = ReassemblerTestHarness::new("insert a @ 0", 65000);

        test.execute(&Insert::new("a", 0));

        test.execute(&BytesPushed(1));
        test.execute(&ReadAll::new("a"));
        test.execute(&IsFinished(false));
    }

    {
        let mut test = ReassemblerTestHarness::new("insert a @ 0 [last]", 65000);

        test.execute(&Insert::new("a", 0).is_last());

        test.execute(&BytesPushed(1));
        test.execute(&ReadAll::new("a"));
        test.execute(&IsFinished(true));
    }

    {
        let mut test = ReassemblerTestHarness::new("empty stream", 65000);

        test.execute(&Insert::new("", 0).is_last());

        test.execute(&BytesPushed(0));
        test.execute(&IsFinished(true));
    }

    {
        let mut test = ReassemblerTestHarness::new("insert b @ 0 [last]", 65000);

        test.execute(&Insert::new("b", 0).is_last());

        test.execute(&BytesPushed(1));
        test.execute(&ReadAll::new("b"));
        test.execute(&IsFinished(true));
    }

    {
        let mut test = ReassemblerTestHarness::new("insert empty string @ 0", 65000);

        test.execute(&Insert::new("", 0));

        test.execute(&BytesPushed(0));
        test.execute(&IsFinished(false));
    }

    // credit: Joshua Dong
    {
        let mut test = ReassemblerTestHarness::new("insert a after 'first unacceptable'", 1);

        test.execute(&Insert::new("g", 3));

        test.execute(&BytesPushed(0));
        test.execute(&IsFinished(false));
    }

    {
        let mut test = ReassemblerTestHarness::new("insert b before 'first unassembled'", 1);

        test.execute(&Insert::new("b", 0));
        test.execute(&ReadAll::new("b"));
        test.execute(&BytesPushed(1));
        test.execute(&Insert::new("b", 0));
        test.execute(&BytesPushed(1));
        test.execute(&IsFinished(false));
    }

    // credit: iberny
    {
        let mut test = ReassemblerTestHarness::new("stream ends first I", 1000);

        test.execute(&Insert::new("", 4).is_last());
        test.execute(&Insert::new("abc", 0));

        test.execute(&BytesPushed(3));
        test.execute(&ReadAll::new("abc"));
        test.execute(&IsFinished(false));
    }

    {
        let mut test = ReassemblerTestHarness::new("stream ends first II", 1000);

        test.execute(&Insert::new("", 3).is_last());
        test.execute(&Insert::new("abc", 0));

        test.execute(&BytesPushed(3));
        test.execute(&ReadAll::new("abc"));
        test.execute(&IsFinished(true));
    }
}
