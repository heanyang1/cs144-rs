//! Port of `tests/byte_stream_one_write.cc`.

mod byte_stream_test_harness;
mod common;

use byte_stream_test_harness::*;

#[test]
fn byte_stream_one_write() {
    {
        let mut test = ByteStreamTestHarness::new("write-end-pop", 15);

        test.execute(&Push::new("cat"));

        test.execute(&IsClosed(false));
        test.execute(&BufferEmpty(false));
        test.execute(&IsFinished(false));
        test.execute(&BytesPopped(0));
        test.execute(&BytesPushed(3));
        test.execute(&AvailableCapacity(12));
        test.execute(&BytesBuffered(3));
        test.execute(&Peek::new("cat"));

        test.execute(&Close);

        test.execute(&IsClosed(true));
        test.execute(&BufferEmpty(false));
        test.execute(&IsFinished(false));
        test.execute(&BytesPopped(0));
        test.execute(&BytesPushed(3));
        test.execute(&AvailableCapacity(12));
        test.execute(&BytesBuffered(3));
        test.execute(&Peek::new("cat"));

        test.execute(&Pop(3));

        test.execute(&IsClosed(true));
        test.execute(&BufferEmpty(true));
        test.execute(&IsFinished(true));
        test.execute(&BytesPopped(3));
        test.execute(&BytesPushed(3));
        test.execute(&AvailableCapacity(15));
        test.execute(&BytesBuffered(0));
    }

    {
        let mut test = ByteStreamTestHarness::new("write-pop-end", 15);

        test.execute(&Push::new("cat"));

        test.execute(&IsClosed(false));
        test.execute(&BufferEmpty(false));
        test.execute(&IsFinished(false));
        test.execute(&BytesPopped(0));
        test.execute(&BytesPushed(3));
        test.execute(&AvailableCapacity(12));
        test.execute(&BytesBuffered(3));
        test.execute(&Peek::new("cat"));

        test.execute(&Pop(3));

        test.execute(&IsClosed(false));
        test.execute(&BufferEmpty(true));
        test.execute(&IsFinished(false));
        test.execute(&BytesPopped(3));
        test.execute(&BytesPushed(3));
        test.execute(&AvailableCapacity(15));
        test.execute(&BytesBuffered(0));

        test.execute(&Close);

        test.execute(&IsClosed(true));
        test.execute(&BufferEmpty(true));
        test.execute(&IsFinished(true));
        test.execute(&BytesPopped(3));
        test.execute(&BytesPushed(3));
        test.execute(&AvailableCapacity(15));
        test.execute(&BytesBuffered(0));
        test.execute(&Peek::new(""));
    }

    {
        let mut test = ByteStreamTestHarness::new("write-pop2-end", 15);

        test.execute(&Push::new("cat"));

        test.execute(&IsClosed(false));
        test.execute(&BufferEmpty(false));
        test.execute(&IsFinished(false));
        test.execute(&BytesPopped(0));
        test.execute(&BytesPushed(3));
        test.execute(&AvailableCapacity(12));
        test.execute(&BytesBuffered(3));
        test.execute(&Peek::new("cat"));

        test.execute(&Pop(1));

        test.execute(&IsClosed(false));
        test.execute(&BufferEmpty(false));
        test.execute(&IsFinished(false));
        test.execute(&BytesPopped(1));
        test.execute(&BytesPushed(3));
        test.execute(&AvailableCapacity(13));
        test.execute(&BytesBuffered(2));
        test.execute(&Peek::new("at"));

        test.execute(&Pop(2));

        test.execute(&IsClosed(false));
        test.execute(&BufferEmpty(true));
        test.execute(&IsFinished(false));
        test.execute(&BytesPopped(3));
        test.execute(&BytesPushed(3));
        test.execute(&AvailableCapacity(15));
        test.execute(&BytesBuffered(0));

        test.execute(&Close);

        test.execute(&IsClosed(true));
        test.execute(&BufferEmpty(true));
        test.execute(&IsFinished(true));
        test.execute(&BytesPopped(3));
        test.execute(&BytesPushed(3));
        test.execute(&AvailableCapacity(15));
        test.execute(&BytesBuffered(0));
    }
}
