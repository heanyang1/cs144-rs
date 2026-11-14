//! Port of `tests/byte_stream_speed_test.cc`.
//!
//! Like the C++ `speed` target, this test builds your code with
//! optimization, so run it in release mode:
//!
//! ```text
//! cargo test --release byte_stream_speed_test -- --ignored
//! ```
//!
//! (It is `#[ignore]`d by default because, unoptimized, it would take far
//! too long -- just as the CMake speed target builds with `-O2 -DNDEBUG`.)

use std::collections::VecDeque;
use std::io::Write;
use std::time::Instant;

use imp::byte_stream::{ByteStream, Reader, Writer};
use imp::util::random::Random;

fn speed_test(
    debug_output: &mut dyn Write,
    input_len: usize,
    capacity: u64,
    random_seed: u64,
    write_size: usize,
    read_size: usize,
) -> f64 {
    // Generate the data to be written
    let mut rd = Random::with_seed(random_seed);
    let data: Vec<u8> = (0..input_len).map(|_| rd.byte()).collect();

    // Split the data into segments before writing
    let mut split_data: VecDeque<Vec<u8>> = data.chunks(write_size).map(<[u8]>::to_vec).collect();

    let mut bs = ByteStream::new(capacity);
    let mut output_data = Vec::with_capacity(input_len);

    let start_time = Instant::now();
    while !Reader::is_finished(&bs) {
        if split_data.is_empty() {
            if !Writer::is_closed(&bs) {
                Writer::close(&mut bs);
            }
        } else if split_data.front().unwrap().len() <= Writer::available_capacity(&bs) as usize {
            let chunk = split_data.pop_front().unwrap();
            Writer::push(&mut bs, chunk);
        }

        if Reader::bytes_buffered(&bs) > 0 {
            if Reader::peek(&bs).is_empty() {
                panic!("ByteStream::reader().peek() returned empty view");
            }
            let peek_len = Reader::peek(&bs).len().min(read_size);
            output_data.extend_from_slice(&Reader::peek(&bs)[..peek_len]);
            Reader::pop(&mut bs, peek_len as u64);
        }
    }

    let test_duration = start_time.elapsed().as_secs_f64();

    if data != output_data {
        panic!("Mismatch between data written and read");
    }

    let bytes_per_second = input_len as f64 / test_duration;
    let bits_per_second = 8.0 * bytes_per_second;
    let gigabits_per_second = bits_per_second / 1e9;

    println!(
        "ByteStream with capacity={capacity}, write_size={write_size}, read_size={read_size} reached {gigabits_per_second:.2} Gbit/s."
    );

    let read_s = read_size.to_string();
    let fill = " ".repeat(5usize.saturating_sub(read_s.len()));
    let _ = writeln!(
        debug_output,
        "        ByteStream throughput (pop length {read_s}):{fill}{gigabits_per_second:5.2} Gbit/s"
    );

    if gigabits_per_second < 0.1 {
        panic!("ByteStream did not meet minimum speed of 0.1 Gbit/s");
    }

    gigabits_per_second
}

#[test]
#[ignore = "speed test -- run in release mode: cargo test --release byte_stream_speed_test -- --ignored"]
fn byte_stream_speed_test() {
    // Write to /dev/tty if possible (so the results survive output capture,
    // like the C++ test does), otherwise to stderr.
    let mut debug_output: Box<dyn Write> = std::fs::File::options()
        .write(true)
        .open("/dev/tty")
        .map(|f| Box::new(f) as Box<dyn Write>)
        .unwrap_or_else(|_| Box::new(std::io::stderr()));

    speed_test(debug_output.as_mut(), 10_000_000, 32768, 789, 1500, 4096);
    speed_test(debug_output.as_mut(), 10_000_000, 32768, 789, 1500, 128);
    speed_test(debug_output.as_mut(), 10_000_000, 32768, 789, 1500, 32);
}
