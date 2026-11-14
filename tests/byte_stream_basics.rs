//! Port of `tests/byte_stream_basics.cc`.

mod byte_stream_test_harness;
mod common;

use byte_stream_test_harness::*;

fn all_zeroes(test: &mut ByteStreamTestHarness) {
    test.execute(&BytesBuffered(0));
    test.execute(&AvailableCapacity(15));
    test.execute(&BytesPushed(0));
    test.execute(&BytesPopped(0));
}

#[test]
fn byte_stream_basics() {
    {
        let mut test = ByteStreamTestHarness::new("construction", 15);
        test.execute(&IsClosed(false));
        test.execute(&IsFinished(false));
        test.execute(&HasError(false));
        all_zeroes(&mut test);
    }

    {
        let mut test = ByteStreamTestHarness::new("close", 15);
        test.execute(&Close);
        test.execute(&IsClosed(true));
        test.execute(&IsFinished(true));
        test.execute(&HasError(false));
        all_zeroes(&mut test);
    }

    {
        let mut test = ByteStreamTestHarness::new("set-error", 15);
        test.execute(&SetError);
        test.execute(&IsClosed(false));
        test.execute(&IsFinished(false));
        test.execute(&HasError(true));
        all_zeroes(&mut test);
    }

    {
        let mut test = ByteStreamTestHarness::new("first-peek", 15);
        test.execute(&Peek::new(""));
    }

    {
        let mut test = ByteStreamTestHarness::new("write, close, read", 15);
        test.execute(&Push::new("hello"));
        test.execute(&Close);
        test.execute(&IsClosed(true));
        test.execute(&IsFinished(false));
        test.execute(&Peek::new("hello"));
        test.execute(&Pop(4));
        test.execute(&IsClosed(true));
        test.execute(&IsFinished(false));
        test.execute(&ReadAll::new("o"));
        test.execute(&IsClosed(true));
        test.execute(&IsFinished(true));
        test.execute(&HasError(false));
        test.execute(&BytesBuffered(0));
        test.execute(&AvailableCapacity(15));
        test.execute(&BytesPushed(5));
        test.execute(&BytesPopped(5));
    }

    {
        let mut test = ByteStreamTestHarness::new("okay to call close more than once", 15);
        test.execute(&Push::new("hello"));
        test.execute(&Close);
        test.execute(&Close);
        test.execute(&Close);
        test.execute(&IsClosed(true));
        test.execute(&IsFinished(false));
        test.execute(&Peek::new("hello"));
        test.execute(&Pop(4));
        test.execute(&IsClosed(true));
        test.execute(&IsFinished(false));
        test.execute(&Close);
        test.execute(&ReadAll::new("o"));
        test.execute(&IsClosed(true));
        test.execute(&IsFinished(true));
        test.execute(&HasError(false));
        test.execute(&BytesBuffered(0));
        test.execute(&AvailableCapacity(15));
        test.execute(&BytesPushed(5));
        test.execute(&BytesPopped(5));
    }

    // test credit: Neal LB
    {
        let mut test = ByteStreamTestHarness::new("okay to push an empty string after close I", 15);
        test.execute(&Close);
        test.execute(&IsClosed(true));
        test.execute(&Push::new(""));
        test.execute(&HasError(false));
        test.execute(&IsFinished(true));
        all_zeroes(&mut test);
    }

    {
        let mut test =
            ByteStreamTestHarness::new("okay to push an empty string after close II", 15);
        test.execute(&Push::new("hello world"));
        test.execute(&Close);
        test.execute(&IsClosed(true));
        test.execute(&Push::new(""));
        test.execute(&HasError(false));
        test.execute(&IsClosed(true));
    }
}
