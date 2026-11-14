//! Port of `tests/reassembler_holes.cc`.

mod byte_stream_test_harness;
mod common;
mod reassembler_test_harness;

use byte_stream_test_harness::*;
use reassembler_test_harness::*;

#[test]
fn reassembler_holes() {
    {
        let mut test = ReassemblerTestHarness::new("holes 1", 65000);

        test.execute(&Insert::new("b", 1));

        test.execute(&BytesPushed(0));
        test.execute(&ReadAll::new(""));
        test.execute(&IsFinished(false));
    }

    {
        let mut test = ReassemblerTestHarness::new("holes 2", 65000);

        test.execute(&Insert::new("b", 1));
        test.execute(&Insert::new("a", 0));

        test.execute(&BytesPushed(2));
        test.execute(&ReadAll::new("ab"));
        test.execute(&IsFinished(false));
    }

    {
        let mut test = ReassemblerTestHarness::new("holes 3", 65000);

        test.execute(&Insert::new("b", 1).is_last());

        test.execute(&BytesPushed(0));
        test.execute(&ReadAll::new(""));
        test.execute(&IsFinished(false));

        test.execute(&Insert::new("a", 0));

        test.execute(&BytesPushed(2));
        test.execute(&ReadAll::new("ab"));
        test.execute(&IsFinished(true));
    }

    {
        let mut test = ReassemblerTestHarness::new("holes 4", 65000);

        test.execute(&Insert::new("b", 1));
        test.execute(&Insert::new("ab", 0));

        test.execute(&BytesPushed(2));
        test.execute(&ReadAll::new("ab"));
        test.execute(&IsFinished(false));
    }

    {
        let mut test = ReassemblerTestHarness::new("holes 5", 65000);

        test.execute(&Insert::new("b", 1));
        test.execute(&BytesPushed(0));
        test.execute(&ReadAll::new(""));
        test.execute(&IsFinished(false));

        test.execute(&Insert::new("d", 3));
        test.execute(&BytesPushed(0));
        test.execute(&ReadAll::new(""));
        test.execute(&IsFinished(false));

        test.execute(&Insert::new("c", 2));
        test.execute(&BytesPushed(0));
        test.execute(&ReadAll::new(""));
        test.execute(&IsFinished(false));

        test.execute(&Insert::new("a", 0));

        test.execute(&BytesPushed(4));
        test.execute(&ReadAll::new("abcd"));
        test.execute(&IsFinished(false));
    }

    {
        let mut test = ReassemblerTestHarness::new("holes 6", 65000);

        test.execute(&Insert::new("b", 1));
        test.execute(&BytesPushed(0));
        test.execute(&ReadAll::new(""));
        test.execute(&IsFinished(false));

        test.execute(&Insert::new("d", 3));
        test.execute(&BytesPushed(0));
        test.execute(&ReadAll::new(""));
        test.execute(&IsFinished(false));

        test.execute(&Insert::new("abc", 0));

        test.execute(&BytesPushed(4));
        test.execute(&ReadAll::new("abcd"));
        test.execute(&IsFinished(false));
    }

    {
        let mut test = ReassemblerTestHarness::new("holes 7", 65000);

        test.execute(&Insert::new("b", 1));
        test.execute(&BytesPushed(0));
        test.execute(&ReadAll::new(""));
        test.execute(&IsFinished(false));

        test.execute(&Insert::new("d", 3));
        test.execute(&BytesPushed(0));
        test.execute(&ReadAll::new(""));
        test.execute(&IsFinished(false));

        test.execute(&Insert::new("a", 0));
        test.execute(&BytesPushed(2));
        test.execute(&ReadAll::new("ab"));
        test.execute(&IsFinished(false));

        test.execute(&Insert::new("c", 2));
        test.execute(&BytesPushed(4));
        test.execute(&ReadAll::new("cd"));
        test.execute(&IsFinished(false));

        test.execute(&Insert::new("", 4).is_last());
        test.execute(&BytesPushed(4));
        test.execute(&ReadAll::new(""));
        test.execute(&IsFinished(true));
    }

    // test credit: Sathvik Nallamalli
    {
        let mut test = ReassemblerTestHarness::new("holes 8", 600);

        test.execute(&Insert::new(
            "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnop",
            0,
        ));
        test.execute(&BytesPushed(68));
        test.execute(&BytesPending(0));

        test.execute(&Insert::new("a".repeat(260), 340));
        test.execute(&BytesPushed(68));
        test.execute(&BytesPending(260));

        test.execute(&Insert::new("a".repeat(532), 68));
        test.execute(&BytesPushed(600));
        test.execute(&BytesPending(0));
    }
}
