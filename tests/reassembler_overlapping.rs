//! Port of `tests/reassembler_overlapping.cc`.

mod byte_stream_test_harness;
mod common;
mod reassembler_test_harness;

use byte_stream_test_harness::*;
use reassembler_test_harness::*;

#[test]
fn reassembler_overlapping() {
    {
        // Overlapping assembled (unread) section
        let cap = 1000;
        let mut test = ReassemblerTestHarness::new("overlapping assembled/unread section", cap);

        test.execute(&Insert::new("a", 0));
        test.execute(&Insert::new("ab", 0));

        test.execute(&BytesPushed(2));
        test.execute(&ReadAll::new("ab"));
    }

    {
        // Overlapping assembled (read) section
        let cap = 1000;
        let mut test = ReassemblerTestHarness::new("overlapping assembled/read section", cap);

        test.execute(&Insert::new("a", 0));
        test.execute(&ReadAll::new("a"));

        test.execute(&Insert::new("ab", 0));
        test.execute(&ReadAll::new("b"));
        test.execute(&BytesPushed(2));
    }

    {
        // Overlapping unassembled section, resulting in assembly
        let cap = 1000;
        let mut test =
            ReassemblerTestHarness::new("overlapping unassembled section to fill hole", cap);

        test.execute(&Insert::new("b", 1));
        test.execute(&ReadAll::new(""));

        test.execute(&Insert::new("ab", 0));
        test.execute(&ReadAll::new("ab"));
        test.execute(&BytesPending(0));
        test.execute(&BytesPushed(2));
    }

    {
        // Overlapping unassembled section, not resulting in assembly
        let cap = 1000;
        let mut test = ReassemblerTestHarness::new("overlapping unassembled section", cap);

        test.execute(&Insert::new("b", 1));
        test.execute(&ReadAll::new(""));

        test.execute(&Insert::new("bc", 1));
        test.execute(&ReadAll::new(""));
        test.execute(&BytesPending(2));
        test.execute(&BytesPushed(0));
    }

    {
        // Overlapping unassembled section, not resulting in assembly
        let cap = 1000;
        let mut test = ReassemblerTestHarness::new("overlapping unassembled section 2", cap);

        test.execute(&Insert::new("c", 2));
        test.execute(&ReadAll::new(""));

        test.execute(&Insert::new("bcd", 1));
        test.execute(&ReadAll::new(""));
        test.execute(&BytesPending(3));
        test.execute(&BytesPushed(0));
    }

    {
        // Overlapping multiple unassembled sections
        let cap = 1000;
        let mut test =
            ReassemblerTestHarness::new("overlapping multiple unassembled sections", cap);

        test.execute(&Insert::new("b", 1));
        test.execute(&Insert::new("d", 3));
        test.execute(&ReadAll::new(""));

        test.execute(&Insert::new("bcde", 1));
        test.execute(&ReadAll::new(""));
        test.execute(&BytesPushed(0));
        test.execute(&BytesPending(4));
    }

    {
        // Submission over existing
        let cap = 1000;
        let mut test = ReassemblerTestHarness::new("insert over existing section", cap);

        test.execute(&Insert::new("c", 2));
        test.execute(&Insert::new("bcd", 1));

        test.execute(&ReadAll::new(""));
        test.execute(&BytesPushed(0));
        test.execute(&BytesPending(3));

        test.execute(&Insert::new("a", 0));
        test.execute(&ReadAll::new("abcd"));
        test.execute(&BytesPushed(4));
        test.execute(&BytesPending(0));
    }

    {
        // Submission within existing
        let cap = 1000;
        let mut test = ReassemblerTestHarness::new("insert within existing section", cap);

        test.execute(&Insert::new("bcd", 1));
        test.execute(&Insert::new("c", 2));

        test.execute(&ReadAll::new(""));
        test.execute(&BytesPushed(0));
        test.execute(&BytesPending(3));

        test.execute(&Insert::new("a", 0));
        test.execute(&ReadAll::new("abcd"));
        test.execute(&BytesPushed(4));
        test.execute(&BytesPending(0));
    }

    {
        // Hole filled progressively and with overlap. Credit: Sarah McCarthy
        let mut test = ReassemblerTestHarness::new("hole filled with overlap", 20);

        test.execute(&Insert::new("fgh", 5));
        test.execute(&BytesPushed(0));
        test.execute(&ReadAll::new(""));
        test.execute(&IsFinished(false));

        test.execute(&Insert::new("abc", 0));
        test.execute(&BytesPushed(3));

        test.execute(&Insert::new("abcdef", 0));
        test.execute(&BytesPushed(8));
        test.execute(&BytesPending(0));
        test.execute(&ReadAll::new("abcdefgh"));
    }

    {
        // Multiple overlap. Credit: Sebastian Ingino
        let mut test = ReassemblerTestHarness::new("multiple overlaps", 1000);

        test.execute(&Insert::new("c", 2));
        test.execute(&Insert::new("e", 4));
        test.execute(&ReadAll::new(""));
        test.execute(&BytesPushed(0));
        test.execute(&BytesPending(2));

        test.execute(&Insert::new("bcdef", 1));
        test.execute(&ReadAll::new(""));
        test.execute(&BytesPushed(0));
        test.execute(&BytesPending(5));

        test.execute(&Insert::new("a", 0));
        test.execute(&ReadAll::new("abcdef"));
        test.execute(&BytesPushed(6));
        test.execute(&BytesPending(0));
    }

    {
        // Overlap between two pending. Credit: Sebastian Ingino.
        let mut test = ReassemblerTestHarness::new("overlap between two pending", 1000);

        test.execute(&Insert::new("bc", 1));
        test.execute(&Insert::new("ef", 4));
        test.execute(&ReadAll::new(""));
        test.execute(&BytesPushed(0));
        test.execute(&BytesPending(4));

        test.execute(&Insert::new("cde", 2));
        test.execute(&ReadAll::new(""));
        test.execute(&BytesPushed(0));
        test.execute(&BytesPending(5));

        test.execute(&Insert::new("a", 0));
        test.execute(&ReadAll::new("abcdef"));
        test.execute(&BytesPushed(6));
        test.execute(&BytesPending(0));
    }

    {
        // Add exact copy. Credit: Sebastian Ingino.
        let mut test = ReassemblerTestHarness::new("exact copy", 1000);

        test.execute(&Insert::new("b", 1));
        test.execute(&ReadAll::new(""));
        test.execute(&BytesPushed(0));
        test.execute(&BytesPending(1));

        test.execute(&Insert::new("b", 1));
        test.execute(&ReadAll::new(""));
        test.execute(&BytesPushed(0));
        test.execute(&BytesPending(1));

        test.execute(&Insert::new("a", 0));
        test.execute(&ReadAll::new("ab"));
        test.execute(&BytesPushed(2));
        test.execute(&BytesPending(0));
    }

    {
        // Credit: Anonymous (2023)
        let mut test = ReassemblerTestHarness::new("yet another overlap test", 150);

        test.execute(&Insert::new("efgh", 4));
        test.execute(&BytesPushed(0));
        test.execute(&BytesPending(4));

        test.execute(&Insert::new("op", 14));
        test.execute(&BytesPushed(0));
        test.execute(&BytesPending(6));

        test.execute(&Insert::new("s", 18));
        test.execute(&BytesPushed(0));
        test.execute(&BytesPending(7));

        test.execute(&Insert::new("a", 0));
        test.execute(&BytesPushed(1));
        test.execute(&BytesPending(7));

        test.execute(&Insert::new("abcde", 0));
        test.execute(&BytesPushed(8));
        test.execute(&BytesPending(3));

        test.execute(&Insert::new("opqrst", 14));
        test.execute(&BytesPushed(8));
        test.execute(&BytesPending(6));

        test.execute(&Insert::new("op", 14));
        test.execute(&BytesPushed(8));
        test.execute(&BytesPending(6));

        test.execute(&Insert::new("ijklmn", 8));
        test.execute(&BytesPushed(20));
        test.execute(&BytesPending(0));
    }

    {
        // Credit: Eli Wald
        let mut test = ReassemblerTestHarness::new("small capacity with overlapping insert", 2);
        test.execute(&Insert::new("bc", 1));
        test.execute(&ReadAll::new(""));
        test.execute(&BytesPushed(0));
        test.execute(&BytesPending(1));

        test.execute(&Insert::new("a", 0));
        test.execute(&ReadAll::new("ab"));
        test.execute(&BytesPushed(2));
        test.execute(&BytesPending(0));
    }

    {
        // Credit: Chenhao Li
        let cap = 1000;
        let mut test =
            ReassemblerTestHarness::new("overlapping multiple unassembled sections 2", cap);

        test.execute(&Insert::new("bcd", 1));
        test.execute(&Insert::new("cde", 2));
        test.execute(&ReadAll::new(""));
        test.execute(&BytesPushed(0));
        test.execute(&BytesPending(4));

        test.execute(&Insert::new("a", 0));
        test.execute(&ReadAll::new("abcde"));
        test.execute(&BytesPushed(5));
        test.execute(&BytesPending(0));
    }

    {
        // Credit: Tanmay Garg
        let mut test =
            ReassemblerTestHarness::new("overlapping multiple unassembled sections 3", 30);

        test.execute(&Insert::new("hello", 15));
        test.execute(&Insert::new("world!", 21));
        test.execute(&Insert::new("I am sentient", 0));
        test.execute(&Insert::new("sentient, hello world", 5));

        test.execute(&BytesPending(0));
        test.execute(&BytesPushed(27));
        test.execute(&ReadAll::new("I am sentient, hello world!"));
    }

    {
        // Credit: Allen Weng
        let mut test = ReassemblerTestHarness::new("another insert with overlap", 13);

        test.execute(&Insert::new("defg", 3));
        test.execute(&Insert::new("fg", 10));
        test.execute(&BytesPending(6));
        test.execute(&BytesPushed(0));
        test.execute(&Insert::new("fghi", 5));
        test.execute(&BytesPending(8));
        test.execute(&Insert::new("abc", 0));
        test.execute(&ReadAll::new("abcdefghi"));
    }
}
