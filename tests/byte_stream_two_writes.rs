//! Port of `tests/byte_stream_two_writes.cc`.

mod byte_stream_test_harness;
mod common;

use byte_stream_test_harness::*;

#[test]
fn byte_stream_two_writes() {
    {
        let mut test = ByteStreamTestHarness::new("write-write-end-pop-pop", 15);

        test.execute(&Push::new("cat"));

        test.execute(&IsClosed(false));
        test.execute(&BufferEmpty(false));
        test.execute(&IsFinished(false));
        test.execute(&BytesPopped(0));
        test.execute(&BytesPushed(3));
        test.execute(&AvailableCapacity(12));
        test.execute(&BytesBuffered(3));
        test.execute(&Peek::new("cat"));

        test.execute(&Push::new("tac"));

        test.execute(&IsClosed(false));
        test.execute(&BufferEmpty(false));
        test.execute(&IsFinished(false));
        test.execute(&BytesPopped(0));
        test.execute(&BytesPushed(6));
        test.execute(&AvailableCapacity(9));
        test.execute(&BytesBuffered(6));
        test.execute(&Peek::new("cattac"));

        test.execute(&Close);

        test.execute(&IsClosed(true));
        test.execute(&BufferEmpty(false));
        test.execute(&IsFinished(false));
        test.execute(&BytesPopped(0));
        test.execute(&BytesPushed(6));
        test.execute(&AvailableCapacity(9));
        test.execute(&BytesBuffered(6));
        test.execute(&Peek::new("cattac"));

        test.execute(&Pop(2));

        test.execute(&IsClosed(true));
        test.execute(&BufferEmpty(false));
        test.execute(&IsFinished(false));
        test.execute(&BytesPopped(2));
        test.execute(&BytesPushed(6));
        test.execute(&AvailableCapacity(11));
        test.execute(&BytesBuffered(4));
        test.execute(&Peek::new("ttac"));

        test.execute(&Pop(4));

        test.execute(&IsClosed(true));
        test.execute(&BufferEmpty(true));
        test.execute(&IsFinished(true));
        test.execute(&BytesPopped(6));
        test.execute(&BytesPushed(6));
        test.execute(&AvailableCapacity(15));
        test.execute(&BytesBuffered(0));
    }

    {
        let mut test = ByteStreamTestHarness::new("write-pop-write-end-pop", 15);

        test.execute(&Push::new("cat"));

        test.execute(&IsClosed(false));
        test.execute(&BufferEmpty(false));
        test.execute(&IsFinished(false));
        test.execute(&BytesPopped(0));
        test.execute(&BytesPushed(3));
        test.execute(&AvailableCapacity(12));
        test.execute(&BytesBuffered(3));
        test.execute(&Peek::new("cat"));

        test.execute(&Pop(2));

        test.execute(&IsClosed(false));
        test.execute(&BufferEmpty(false));
        test.execute(&IsFinished(false));
        test.execute(&BytesPopped(2));
        test.execute(&BytesPushed(3));
        test.execute(&AvailableCapacity(14));
        test.execute(&BytesBuffered(1));
        test.execute(&Peek::new("t"));

        test.execute(&Push::new("tac"));

        test.execute(&IsClosed(false));
        test.execute(&BufferEmpty(false));
        test.execute(&IsFinished(false));
        test.execute(&BytesPopped(2));
        test.execute(&BytesPushed(6));
        test.execute(&AvailableCapacity(11));
        test.execute(&BytesBuffered(4));
        test.execute(&Peek::new("ttac"));

        test.execute(&Close);

        test.execute(&IsClosed(true));
        test.execute(&BufferEmpty(false));
        test.execute(&IsFinished(false));
        test.execute(&BytesPopped(2));
        test.execute(&BytesPushed(6));
        test.execute(&AvailableCapacity(11));
        test.execute(&BytesBuffered(4));
        test.execute(&Peek::new("ttac"));

        test.execute(&Pop(4));

        test.execute(&IsClosed(true));
        test.execute(&BufferEmpty(true));
        test.execute(&IsFinished(true));
        test.execute(&BytesPopped(6));
        test.execute(&BytesPushed(6));
        test.execute(&AvailableCapacity(15));
        test.execute(&BytesBuffered(0));
    }
}
