//! Port of `tests/reassembler_cap.cc`.

mod byte_stream_test_harness;
mod common;
mod reassembler_test_harness;

use byte_stream_test_harness::*;
use reassembler_test_harness::*;

#[test]
fn reassembler_cap() {
    {
        let mut test = ReassemblerTestHarness::new("all within capacity", 2);

        test.execute(&Insert::new("ab", 0));
        test.execute(&BytesPushed(2));
        test.execute(&BytesPending(0));
        test.execute(&ReadAll::new("ab"));

        test.execute(&Insert::new("cd", 2));
        test.execute(&BytesPushed(4));
        test.execute(&BytesPending(0));
        test.execute(&ReadAll::new("cd"));

        test.execute(&Insert::new("ef", 4));
        test.execute(&BytesPushed(6));
        test.execute(&BytesPending(0));
        test.execute(&ReadAll::new("ef"));
    }

    {
        let mut test = ReassemblerTestHarness::new("insert beyond capacity", 2);

        test.execute(&Insert::new("ab", 0));
        test.execute(&BytesPushed(2));
        test.execute(&BytesPending(0));

        test.execute(&Insert::new("cd", 2));
        test.execute(&BytesPushed(2));
        test.execute(&BytesPending(0));

        test.execute(&ReadAll::new("ab"));
        test.execute(&BytesPushed(2));
        test.execute(&BytesPending(0));

        test.execute(&Insert::new("cd", 2));
        test.execute(&BytesPushed(4));
        test.execute(&BytesPending(0));

        test.execute(&ReadAll::new("cd"));
    }

    {
        let mut test = ReassemblerTestHarness::new("overlapping inserts", 1);

        test.execute(&Insert::new("ab", 0));
        test.execute(&BytesPushed(1));
        test.execute(&BytesPending(0));

        test.execute(&Insert::new("ab", 0));
        test.execute(&BytesPushed(1));
        test.execute(&BytesPending(0));

        test.execute(&ReadAll::new("a"));
        test.execute(&BytesPushed(1));
        test.execute(&BytesPending(0));

        test.execute(&Insert::new("abc", 0));
        test.execute(&BytesPushed(2));
        test.execute(&BytesPending(0));

        test.execute(&ReadAll::new("b"));
        test.execute(&BytesPushed(2));
        test.execute(&BytesPending(0));
    }

    {
        let mut test =
            ReassemblerTestHarness::new("insert beyond capacity repeated with different data", 2);

        test.execute(&Insert::new("b", 1));
        test.execute(&BytesPushed(0));
        test.execute(&BytesPending(1));

        test.execute(&Insert::new("bX", 2));
        test.execute(&BytesPushed(0));
        test.execute(&BytesPending(1));

        test.execute(&Insert::new("a", 0));

        test.execute(&BytesPushed(2));
        test.execute(&BytesPending(0));
        test.execute(&ReadAll::new("ab"));

        test.execute(&Insert::new("bc", 1));
        test.execute(&BytesPushed(3));
        test.execute(&BytesPending(0));

        test.execute(&ReadAll::new("c"));
    }

    // test credit: Cooper de Nicola
    {
        let mut test = ReassemblerTestHarness::new("insert last beyond capacity", 2);

        test.execute(&Insert::new("bc", 1).is_last());
        test.execute(&BytesPushed(0));
        test.execute(&BytesPending(1));

        test.execute(&Insert::new("a", 0));
        test.execute(&BytesPushed(2));
        test.execute(&BytesPending(0));
        test.execute(&ReadAll::new("ab"));

        test.execute(&IsFinished(false));

        test.execute(&Insert::new("bc", 1).is_last());
        test.execute(&BytesPushed(3));
        test.execute(&BytesPending(0));

        test.execute(&ReadAll::new("c"));

        test.execute(&IsFinished(true));
    }

    // test credit: Tanmay Garg and Agam Mohan Singh Bhatia
    {
        let mut test = ReassemblerTestHarness::new(
            "insert last fully beyond capacity + empty string is last",
            2,
        );

        test.execute(&Insert::new("b", 1));
        test.execute(&BytesPushed(0));
        test.execute(&BytesPending(1));

        test.execute(&Insert::new("a", 0));
        test.execute(&BytesPushed(2));
        test.execute(&BytesPending(0));

        test.execute(&Insert::new("c", 2).is_last());
        test.execute(&IsFinished(false));
        test.execute(&Insert::new("abc", 0).is_last());
        test.execute(&IsFinished(false));
        test.execute(&Insert::new("", 3).is_last());
        test.execute(&IsFinished(false));

        test.execute(&ReadAll::new("ab"));
        test.execute(&Insert::new("c", 2).is_last());
        test.execute(&ReadAll::new("c"));
        test.execute(&IsFinished(true));
    }

    // test credit: Parth Sarthi
    {
        let mut test = ReassemblerTestHarness::new("last index exactly fills capacity", 2);

        test.execute(&Insert::new("a", 0));
        test.execute(&Insert::new("b", 1));
        test.execute(&ReadAll::new("ab"));

        test.execute(&Insert::new("c", 2));
        test.execute(&ReadAll::new("c"));

        test.execute(&Insert::new("de", 3).is_last());
        test.execute(&ReadAll::new("de"));

        test.execute(&IsFinished(true));
    }

    // test credit: Parth Sarthi
    {
        let mut test = ReassemblerTestHarness::new("last index is unacceptable", 2);

        test.execute(&Insert::new("a", 0));
        test.execute(&Insert::new("b", 1));
        test.execute(&ReadAll::new("ab"));

        test.execute(&Insert::new("c", 2));
        test.execute(&ReadAll::new("c"));

        test.execute(&Insert::new("def", 3).is_last());
        test.execute(&ReadAll::new("de"));

        test.execute(&IsFinished(false));
    }

    // test credit: Andy Wang
    {
        let mut test =
            ReassemblerTestHarness::new("insert beyond capacity at colossally gigantic index I", 3);

        test.execute(&Insert::new("b", 1).is_last());
        test.execute(&BytesPushed(0));
        test.execute(&BytesPending(1));

        test.execute(&Insert::new("z", usize::MAX));
        test.execute(&BytesPushed(0));
        test.execute(&BytesPending(1));

        test.execute(&Insert::new("xyz", usize::MAX - 1));
        test.execute(&BytesPushed(0));
        test.execute(&BytesPending(1));

        test.execute(&Insert::new("a", 0));
        test.execute(&BytesPushed(2));
        test.execute(&BytesPending(0));
        test.execute(&ReadAll::new("ab"));
        test.execute(&IsFinished(true));
    }

    // test credit: Riya Ranjan
    {
        let mut test = ReassemblerTestHarness::new(
            "insert beyond capacity at colossally gigantic index II",
            4,
        );
        test.execute(&Insert::new("", 0));
        test.execute(&Insert::new("a", usize::MAX - 1));
        test.execute(&BytesPushed(0));
        test.execute(&BytesPending(0));
    }

    // test credit: Andy Wang with Jasraj Yogesh Kripalani
    {
        let mut test = ReassemblerTestHarness::new("Use full reassembler storage", 10);

        test.execute(&Insert::new("bcde", 1));
        test.execute(&BytesPushed(0));
        test.execute(&BytesPending(4));

        test.execute(&Insert::new("a", 0));
        test.execute(&BytesPushed(5));
        test.execute(&BytesPending(0));
        test.execute(&ReadAll::new("abcde"));

        test.execute(&Insert::new("ghijklmno", 6));
        test.execute(&BytesPushed(5));
        test.execute(&BytesPending(9));

        test.execute(&Insert::new("f", 5));
        test.execute(&BytesPushed(15));
        test.execute(&BytesPending(0));
        test.execute(&ReadAll::new("fghijklmno"));

        test.execute(&Insert::new("rstuvwxy", 17).is_last());
        test.execute(&BytesPushed(15));
        test.execute(&BytesPending(8));

        test.execute(&Insert::new("pq", 15));
        test.execute(&BytesPushed(25));
        test.execute(&BytesPending(0));
        test.execute(&ReadAll::new("pqrstuvwxy"));

        test.execute(&IsFinished(true));
    }
}
