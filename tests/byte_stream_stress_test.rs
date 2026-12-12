//! Port of `tests/byte_stream_stress_test.cc`.

mod byte_stream_test_harness;
mod common;

use byte_stream_test_harness::*;
use imp::util::random::Random;

fn stress_test(input_len: u64, capacity: usize, random_seed: u64) {
    let mut rd = Random::with_seed(random_seed);

    let data: Vec<u8> = (0..input_len).map(|_| rd.byte()).collect();

    let mut bs = ByteStreamTestHarness::new(
        &format!("stress test input={input_len}, capacity={capacity}"),
        capacity,
    );
    if bs.skipped() {
        return;
    }

    let mut expected_bytes_pushed: u64 = 0;
    let mut expected_bytes_popped: u64 = 0;
    let mut expected_available_capacity: usize = capacity;
    while expected_bytes_pushed < data.len() as u64 || expected_bytes_popped < data.len() as u64 {
        bs.execute(&BytesPushed(expected_bytes_pushed));
        bs.execute(&BytesPopped(expected_bytes_popped));
        bs.execute(&AvailableCapacity(expected_available_capacity));
        bs.execute(&BytesBuffered(
            (expected_bytes_pushed - expected_bytes_popped) as usize,
        ));

        // write something
        let amount_to_push = rd.range(0, data.len() as u64 - expected_bytes_pushed);
        bs.execute(&Push::new(
            &data
                [expected_bytes_pushed as usize..(expected_bytes_pushed + amount_to_push) as usize],
        ));
        let written = amount_to_push.min(expected_available_capacity as u64);
        expected_bytes_pushed += written;
        expected_available_capacity -= written as usize;

        bs.execute(&BytesPushed(expected_bytes_pushed));
        bs.execute(&AvailableCapacity(expected_available_capacity));

        if expected_bytes_pushed == data.len() as u64 {
            bs.execute(&Close);
        }

        // read something
        let peek_size = bs.peek_size();
        if (expected_bytes_pushed != expected_bytes_popped) && peek_size == 0 {
            panic!("ByteStream::reader().peek() returned empty view");
        }
        if expected_bytes_popped + peek_size as u64 > expected_bytes_pushed {
            panic!("ByteStream::reader().peek() returned too-large view");
        }

        bs.execute(&PeekOnce::new(
            &data[expected_bytes_popped as usize..(expected_bytes_popped as usize + peek_size)],
        ));

        let amount_to_pop = rd.range(0, peek_size as u64);

        bs.execute(&Pop(amount_to_pop as usize));
        expected_bytes_popped += amount_to_pop;
        expected_available_capacity += amount_to_pop as usize;
        bs.execute(&BytesPopped(expected_bytes_popped));
    }

    bs.execute(&IsClosed(true));
    bs.execute(&IsFinished(true));
}

#[test]
fn byte_stream_stress_test() {
    stress_test(19, 3, 10110);
    stress_test(18, 17, 12345);
    stress_test(1111, 17, 98765);
    stress_test(4097, 4096, 11101);
}
