//! Port of `tests/byte_stream_many_writes.cc`.

mod byte_stream_test_harness;
mod common;

use byte_stream_test_harness::*;
use imp::util::random::get_random_engine;

#[test]
fn byte_stream_many_writes() {
    let mut rd = get_random_engine();
    const NREPS: usize = 1000;
    const MIN_WRITE: usize = 10;
    const MAX_WRITE: usize = 200;
    const CAPACITY: usize = MAX_WRITE * NREPS;

    {
        let mut test = ByteStreamTestHarness::new("many writes", CAPACITY);

        let mut acc: usize = 0;
        for _ in 0..NREPS {
            let size = MIN_WRITE + rd.modulo((MAX_WRITE - MIN_WRITE) as u64) as usize;
            let d: Vec<u8> = (0..size).map(|_| b'a' + rd.modulo(26) as u8).collect();

            test.execute(&Push::new(d));
            acc += size;

            test.execute(&IsClosed(false));
            test.execute(&BufferEmpty(false));
            test.execute(&IsFinished(false));
            test.execute(&BytesPopped(0));
            test.execute(&BytesPushed(acc as u64));
            test.execute(&AvailableCapacity(CAPACITY - acc));
            test.execute(&BytesBuffered(acc));
        }
    }
}
