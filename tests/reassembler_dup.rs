//! Port of `tests/reassembler_dup.cc`.

mod byte_stream_test_harness;
mod common;
mod reassembler_test_harness;

use byte_stream_test_harness::*;
use imp::util::random::get_random_engine;
use reassembler_test_harness::*;

#[test]
fn reassembler_dup() {
    let mut rd = get_random_engine();

    {
        let mut test = ReassemblerTestHarness::new("dup 1", 65000);

        test.execute(&Insert::new("abcd", 0));
        test.execute(&BytesPushed(4));
        test.execute(&ReadAll::new("abcd"));
        test.execute(&IsFinished(false));

        test.execute(&Insert::new("abcd", 0));
        test.execute(&BytesPushed(4));
        test.execute(&ReadAll::new(""));
        test.execute(&IsFinished(false));
    }

    {
        let mut test = ReassemblerTestHarness::new("dup 2", 65000);

        test.execute(&Insert::new("abcd", 0));
        test.execute(&BytesPushed(4));
        test.execute(&ReadAll::new("abcd"));
        test.execute(&IsFinished(false));

        test.execute(&Insert::new("abcd", 4));
        test.execute(&BytesPushed(8));
        test.execute(&ReadAll::new("abcd"));
        test.execute(&IsFinished(false));

        test.execute(&Insert::new("abcd", 0));
        test.execute(&BytesPushed(8));
        test.execute(&ReadAll::new(""));
        test.execute(&IsFinished(false));

        test.execute(&Insert::new("abcd", 4));
        test.execute(&BytesPushed(8));
        test.execute(&ReadAll::new(""));
        test.execute(&IsFinished(false));
    }

    {
        let mut test = ReassemblerTestHarness::new("dup 3", 65000);

        test.execute(&Insert::new("abcdefgh", 0));
        test.execute(&BytesPushed(8));
        test.execute(&ReadAll::new("abcdefgh"));
        test.execute(&IsFinished(false));
        let data = b"abcdefgh";

        for _ in 0..1000 {
            let start_i = rd.range(0, 8);
            let end_i = rd.range(start_i, 8);

            test.execute(&Insert::new(
                &data[start_i as usize..end_i as usize],
                start_i as usize,
            ));
            test.execute(&BytesPushed(8));
            test.execute(&ReadAll::new(""));
            test.execute(&IsFinished(false));
        }
    }

    {
        let mut test = ReassemblerTestHarness::new("dup 4", 65000);

        test.execute(&Insert::new("abcd", 0));
        test.execute(&BytesPushed(4));
        test.execute(&ReadAll::new("abcd"));
        test.execute(&IsFinished(false));

        test.execute(&Insert::new("abcdef", 0));
        test.execute(&BytesPushed(6));
        test.execute(&ReadAll::new("ef"));
        test.execute(&IsFinished(false));
    }
}
