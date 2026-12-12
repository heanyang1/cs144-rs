//! Port of `tests/reassembler_seq.cc`.

mod byte_stream_test_harness;
mod common;
mod reassembler_test_harness;

use byte_stream_test_harness::*;
use reassembler_test_harness::*;

#[test]
fn reassembler_seq() {
    {
        let mut test = ReassemblerTestHarness::new("seq 1", 65000);

        test.execute(&Insert::new("abcd", 0));
        test.execute(&BytesPushed(4));
        test.execute(&ReadAll::new("abcd"));
        test.execute(&IsFinished(false));

        test.execute(&Insert::new("efgh", 4));
        test.execute(&BytesPushed(8));
        test.execute(&ReadAll::new("efgh"));
        test.execute(&IsFinished(false));
    }

    {
        let mut test = ReassemblerTestHarness::new("seq 2", 65000);

        test.execute(&Insert::new("abcd", 0));
        test.execute(&BytesPushed(4));
        test.execute(&IsFinished(false));
        test.execute(&Insert::new("efgh", 4));
        test.execute(&BytesPushed(8));

        test.execute(&ReadAll::new("abcdefgh"));
        test.execute(&IsFinished(false));
    }

    {
        let mut test = ReassemblerTestHarness::new("seq 3", 65000);
        let mut ss = Vec::new();

        for i in 0..100u64 {
            test.execute(&BytesPushed(4 * i));
            test.execute(&Insert::new("abcd", (4 * i) as usize));
            test.execute(&IsFinished(false));

            ss.extend_from_slice(b"abcd");
        }

        test.execute(&ReadAll::new(ss));
        test.execute(&IsFinished(false));
    }

    {
        let mut test = ReassemblerTestHarness::new("seq 4", 65000);
        for i in 0..100u64 {
            test.execute(&BytesPushed(4 * i));
            test.execute(&Insert::new("abcd", (4 * i) as usize));
            test.execute(&IsFinished(false));

            test.execute(&ReadAll::new("abcd"));
        }
    }

    {
        let mut test = ReassemblerTestHarness::new("zero-valued byte in substring", 16);

        test.execute(&Insert::new(
            &[0x30, 0x0d, 0x62, 0x00, 0x61, 0x00, 0x00][..],
            9,
        ));
        test.execute(&BytesPushed(0));
        test.execute(&ReadAll::new(""));
        test.execute(&IsFinished(false));

        test.execute(&Insert::new(&[0x0d, 0x0a, 0x63, 0x61, 0x0a, 0x66][..], 0));
        test.execute(&BytesPushed(6));

        test.execute(&Insert::new(
            &[0x0d, 0x0a, 0x63, 0x61, 0x0a, 0x66, 0x65, 0x20, 0x62, 0x30][..],
            0,
        ));
        test.execute(&BytesPushed(16));
        test.execute(&BytesPending(0));
        test.execute(&ReadAll::new(&[
            0x0d, 0x0a, 0x63, 0x61, 0x0a, 0x66, 0x65, 0x20, 0x62, 0x30, 0x0d, 0x62, 0x00, 0x61,
            0x00, 0x00,
        ]));
    }
}
