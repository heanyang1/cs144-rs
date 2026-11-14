//! Port of `tests/reassembler_speed_test.cc`.
//!
//! Like the C++ `speed` target, this test builds your code with
//! optimization, so run it in release mode:
//!
//! ```text
//! cargo test --release reassembler_speed_test -- --ignored
//! ```

use std::collections::VecDeque;
use std::io::Write;
use std::time::Instant;

use imp::byte_stream::{ByteStream, Reader};
use imp::reassembler::Reassembler;
use imp::util::random::Random;

fn speed_test(
    debug_output: &mut dyn Write,
    num_chunks: usize,
    chunk_size: usize,
    overlap: usize,
    capacity: u64,
    random_seed: u64,
    scenario: &str,
) -> f64 {
    // Generate the data to be written
    let mut rd = Random::with_seed(random_seed);
    let data: Vec<u8> = (0..num_chunks * chunk_size).map(|_| rd.byte()).collect();

    // Split the data into segments before writing
    let mut split_data: VecDeque<(u64, Vec<u8>, bool)> = VecDeque::new();
    let mut i = 0usize;
    while i < data.len() {
        let mut chunk_begin = (i + capacity as usize - 1).min(data.len() - 1);
        loop {
            split_data.push_back((
                chunk_begin as u64,
                data[chunk_begin..(chunk_begin + chunk_size).min(data.len())].to_vec(),
                chunk_begin + chunk_size >= data.len(),
            ));
            if chunk_begin >= overlap {
                chunk_begin -= overlap;
            } else {
                split_data.push_back((
                    0,
                    data[..chunk_size.min(data.len())].to_vec(),
                    chunk_size >= data.len(),
                ));
                break;
            }
        }
        i += capacity as usize;
    }

    let mut reassembler = Reassembler::new(ByteStream::new(capacity));

    let mut output_data = Vec::with_capacity(data.len());

    let start_time = Instant::now();
    while let Some((first_index, chunk, is_last)) = split_data.pop_front() {
        reassembler.insert(first_index, chunk, is_last);

        while Reader::bytes_buffered(reassembler.reader()) > 0 {
            let peeked_len = Reader::peek(reassembler.reader()).len();
            output_data.extend_from_slice(&Reader::peek(reassembler.reader())[..peeked_len]);
            Reader::pop(reassembler.stream_mut(), peeked_len as u64);
        }
    }

    let test_duration = start_time.elapsed().as_secs_f64();

    if !Reader::is_finished(reassembler.reader()) {
        panic!("Reassembler did not close ByteStream when finished");
    }

    if data != output_data {
        panic!("Mismatch between data written and read");
    }

    let bytes_per_second = (num_chunks * capacity as usize) as f64 / test_duration;
    let bits_per_second = 8.0 * bytes_per_second;
    let gigabits_per_second = bits_per_second / 1e9;

    println!(
        "Reassembler to ByteStream with capacity={capacity} reached {gigabits_per_second:.2} Gbit/s."
    );

    let _ = writeln!(
        debug_output,
        "        Reassembler throughput {scenario}{gigabits_per_second:5.2} Gbit/s"
    );

    if gigabits_per_second < 0.1 {
        panic!("Reassembler did not meet minimum speed of 0.1 Gbit/s.");
    }

    gigabits_per_second
}

#[test]
#[ignore = "speed test -- run in release mode: cargo test --release reassembler_speed_test -- --ignored"]
fn reassembler_speed_test() {
    // Write to /dev/tty if possible (so the results survive output capture,
    // like the C++ test does), otherwise to stderr.
    let mut debug_output: Box<dyn Write> = std::fs::File::options()
        .write(true)
        .open("/dev/tty")
        .map(|f| Box::new(f) as Box<dyn Write>)
        .unwrap_or_else(|_| Box::new(std::io::stderr()));

    speed_test(
        debug_output.as_mut(),
        1000,
        1500,
        1500,
        32768,
        1370,
        "(no overlap):  ",
    );
    speed_test(
        debug_output.as_mut(),
        1000,
        1500,
        150,
        32768,
        6163,
        "(10x overlap): ",
    );
}
