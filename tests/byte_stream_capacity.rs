//! Port of `tests/byte_stream_capacity.cc`.

mod byte_stream_test_harness;
mod common;

use byte_stream_test_harness::*;

#[test]
fn byte_stream_capacity() {
    {
        let mut test = ByteStreamTestHarness::new("overwrite", 2);

        test.execute(&Push::new("cat"));
        test.execute(&IsClosed(false));
        test.execute(&BufferEmpty(false));
        test.execute(&IsFinished(false));
        test.execute(&BytesPopped(0));
        test.execute(&BytesPushed(2));
        test.execute(&AvailableCapacity(0));
        test.execute(&BytesBuffered(2));
        test.execute(&Peek::new("ca"));

        test.execute(&Push::new("t"));

        test.execute(&IsClosed(false));
        test.execute(&BufferEmpty(false));
        test.execute(&IsFinished(false));
        test.execute(&BytesPopped(0));
        test.execute(&BytesPushed(2));
        test.execute(&AvailableCapacity(0));
        test.execute(&BytesBuffered(2));
        test.execute(&Peek::new("ca"));
    }

    {
        let mut test = ByteStreamTestHarness::new("overwrite-clear-overwrite", 2);

        test.execute(&Push::new("cat"));
        test.execute(&BytesPushed(2));
        test.execute(&Pop(2));
        test.execute(&Push::new("tac"));

        test.execute(&IsClosed(false));
        test.execute(&BufferEmpty(false));
        test.execute(&IsFinished(false));
        test.execute(&BytesPopped(2));
        test.execute(&BytesPushed(4));
        test.execute(&AvailableCapacity(0));
        test.execute(&BytesBuffered(2));
        test.execute(&Peek::new("ta"));
    }

    {
        let mut test = ByteStreamTestHarness::new("overwrite-pop-overwrite", 2);

        test.execute(&Push::new("cat"));
        test.execute(&BytesPushed(2));
        test.execute(&Pop(1));
        test.execute(&Push::new("tac"));

        test.execute(&IsClosed(false));
        test.execute(&BufferEmpty(false));
        test.execute(&IsFinished(false));
        test.execute(&BytesPopped(1));
        test.execute(&BytesPushed(3));
        test.execute(&AvailableCapacity(0));
        test.execute(&BytesBuffered(2));
        test.execute(&Peek::new("at"));
    }

    {
        let mut test = ByteStreamTestHarness::new("peeks", 2);
        test.execute(&Push::new(""));
        test.execute(&Push::new(""));
        test.execute(&Push::new(""));
        test.execute(&Push::new(""));
        test.execute(&Push::new(""));
        test.execute(&Push::new("cat"));
        test.execute(&Push::new(""));
        test.execute(&Push::new(""));
        test.execute(&Push::new(""));
        test.execute(&Peek::new("ca"));
        test.execute(&Peek::new("ca"));
        test.execute(&BytesBuffered(2));
        test.execute(&Peek::new("ca"));
        test.execute(&Peek::new("ca"));
        test.execute(&Pop(1));
        test.execute(&Push::new(""));
        test.execute(&Push::new(""));
        test.execute(&Push::new(""));
        test.execute(&Peek::new("a"));
        test.execute(&Peek::new("a"));
        test.execute(&BytesBuffered(1));
    }
}
