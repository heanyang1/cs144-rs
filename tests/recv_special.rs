//! Port of `tests/recv_special.cc`.

mod byte_stream_test_harness;
mod common;
mod reassembler_test_harness;
mod receiver_test_harness;

use byte_stream_test_harness::*;
use imp::util::random::get_random_engine;
use imp::wrapping_integers::Wrap32;
use reassembler_test_harness::*;
use reassembler_test_harness::*;
use receiver_test_harness::*;

#[test]
fn recv_special() {
    let mut rd = get_random_engine();

    /* segment before SYN */
    {
        let isn: u32 = rd.next() as u32;
        let mut test = TCPReceiverTestHarness::new("segment before SYN", 4000);
        test.execute(&HasAckno(false));
        test.execute(
            &SegmentArrives::new()
                .with_seqno(isn.wrapping_add(1))
                .with_data("hello")
                .without_ackno(),
        );
        test.execute(&HasAckno(false));
        test.execute(&BytesPending(0));
        test.execute(&ReadAll::new(""));
        test.execute(&BytesPushed(0));
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        test.execute(&HasAckno(true));
        test.execute(&IsClosed(false));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(1)))));
    }

    /* segment with SYN + data */
    {
        let isn: u32 = rd.next() as u32;
        let mut test = TCPReceiverTestHarness::new("segment with SYN + data", 4000);
        test.execute(&HasAckno(false));
        test.execute(
            &SegmentArrives::new()
                .with_syn()
                .with_seqno(isn)
                .with_data("Hello, CS144!"),
        );
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(14)))));
        test.execute(&BytesPending(0));
        test.execute(&ReadAll::new("Hello, CS144!"));
        test.execute(&IsClosed(false));
    }

    /* empty segment */
    {
        let isn: u32 = rd.next() as u32;
        let mut test = TCPReceiverTestHarness::new("empty segment", 4000);
        test.execute(&HasAckno(false));
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(1)))));
        test.execute(&BytesPending(0));
        test.execute(&SegmentArrives::new().with_seqno(isn.wrapping_add(1)));
        test.execute(&BytesPending(0));
        test.execute(&BytesPushed(0));
        test.execute(&IsClosed(false));
        test.execute(&SegmentArrives::new().with_seqno(isn.wrapping_add(5)));
        test.execute(&BytesPending(0));
        test.execute(&BytesPushed(0));
        test.execute(&IsClosed(false));
    }

    /* segment with null byte */
    {
        let isn: u32 = rd.next() as u32;
        let mut test = TCPReceiverTestHarness::new("segment with null byte", 4000);
        let mut text: Vec<u8> = b"Here's a null byte:".to_vec();
        text.push(0);
        text.extend_from_slice(b"and it's gone.");
        test.execute(&HasAckno(false));
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        test.execute(&BytesPending(0));
        test.execute(&BytesPushed(0));
        test.execute(
            &SegmentArrives::new()
                .with_seqno(isn.wrapping_add(1))
                .with_data(text.clone()),
        );
        test.execute(&ReadAll::new(text));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(35)))));
        test.execute(&IsClosed(false));
    }

    /* segment with data + FIN */
    {
        let isn: u32 = rd.next() as u32;
        let mut test = TCPReceiverTestHarness::new("segment with data + FIN", 4000);
        test.execute(&HasAckno(false));
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        test.execute(
            &SegmentArrives::new()
                .with_fin()
                .with_data("Goodbye, CS144!")
                .with_seqno(isn.wrapping_add(1)),
        );
        test.execute(&IsClosed(true));
        test.execute(&ReadAll::new("Goodbye, CS144!"));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(17)))));
        test.execute(&IsFinished(true));
    }

    /* segment with FIN (but can't be assembled yet) */
    {
        let isn: u32 = rd.next() as u32;
        let mut test =
            TCPReceiverTestHarness::new("segment with FIN (but can't be assembled yet)", 4000);
        test.execute(&HasAckno(false));
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        test.execute(
            &SegmentArrives::new()
                .with_fin()
                .with_data("oodbye, CS144!")
                .with_seqno(isn.wrapping_add(2)),
        );
        test.execute(&ReadAll::new(""));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(1)))));
        test.execute(&IsClosed(false));
        test.execute(
            &SegmentArrives::new()
                .with_data("G")
                .with_seqno(isn.wrapping_add(1)),
        );
        test.execute(&IsClosed(true));
        test.execute(&ReadAll::new("Goodbye, CS144!"));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(17)))));
        test.execute(&IsFinished(true));
    }

    /* segment with SYN + data + FIN */
    {
        let isn: u32 = rd.next() as u32;
        let mut test = TCPReceiverTestHarness::new("segment with SYN + payload + FIN", 4000);
        test.execute(&HasAckno(false));
        test.execute(
            &SegmentArrives::new()
                .with_syn()
                .with_seqno(isn)
                .with_data("Hello and goodbye, CS144!")
                .with_fin(),
        );
        test.execute(&IsClosed(true));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn.wrapping_add(27)))));
        test.execute(&BytesPending(0));
        test.execute(&ReadAll::new("Hello and goodbye, CS144!"));
        test.execute(&IsFinished(true));
    }

    // credit: Mustafa Bayramov
    {
        let cap = 10usize;
        let isn: u32 = 23452;
        let mut test = TCPReceiverTestHarness::new("buffer full, keep pushing", cap);
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn + 1))));
        test.execute(&ExpectWindow(cap as u16));
        test.execute(&SegmentArrives::new().with_seqno(isn + 1).with_data("abcde"));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn + 6))));
        test.execute(&ExpectWindow((cap - 5) as u16));
        test.execute(&BytesPushed(5));
        test.execute(&SegmentArrives::new().with_seqno(isn + 6).with_data("fghij"));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn + 11))));
        test.execute(&ExpectWindow(0));
        test.execute(&BytesPushed(10));
        // buffer we keep pushing
        test.execute(
            &SegmentArrives::new()
                .with_seqno(isn + 11)
                .with_data("klmno"),
        );
        test.execute(&ExpectAckno(Some(Wrap32::new(isn + 11))));
        test.execute(&ExpectWindow(0));
        test.execute(&BytesPushed(10));
        test.execute(
            &SegmentArrives::new()
                .with_seqno(isn + 16)
                .with_data("pqrst"),
        );
        test.execute(&ExpectAckno(Some(Wrap32::new(isn + 11))));
        test.execute(&ExpectWindow(0));
        test.execute(&BytesPushed(10));
        test.execute(&ReadAll::new("abcdefghij"));
    }

    {
        let cap = 10usize;
        let isn: u32 = 12345;
        let mut test = TCPReceiverTestHarness::new("missing first byte in the first segment", cap);
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        test.execute(&SegmentArrives::new().with_seqno(isn + 1).with_data(""));
        test.execute(&SegmentArrives::new().with_seqno(isn + 2).with_data("a"));
        test.execute(&SegmentArrives::new().with_seqno(isn + 4).with_data("b"));
        test.execute(&SegmentArrives::new().with_seqno(isn + 6).with_data("c"));
        test.execute(&SegmentArrives::new().with_seqno(isn + 8).with_data("d"));
        test.execute(&BytesPushed(0));
        test.execute(&ExpectWindow(10));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn + 1))));
    }

    {
        let cap = 10usize;
        let isn: u32 = 123456;
        let mut test =
            TCPReceiverTestHarness::new("pushing bytes in reverse order in initial SYN", cap);
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        let bytes: Vec<u8> = b"jihgfedcba".to_vec();
        for i in (1..cap as i64).rev() {
            test.execute(
                &SegmentArrives::new()
                    .with_seqno(((isn as u64) + (i + 1) as u64) as u32)
                    .with_data([bytes[(cap as i64 - i - 1) as usize]]),
            );
            test.execute(&ExpectAckno(Some(Wrap32::new(isn + 1))));
            test.execute(&BytesPushed(0));
            test.execute(&ExpectWindow(10));
        }
        test.execute(
            &SegmentArrives::new()
                .with_seqno((isn as u64 + 1) as u32)
                .with_data([bytes[(cap - 1) as usize]]),
        );
        test.execute(&BytesPushed(bytes.len() as u64));
        test.execute(&ExpectWindow(0));
        test.execute(&ExpectAckno(Some(Wrap32::new(
            (isn as u64 + bytes.len() as u64 + 1) as u32,
        ))));
        test.execute(&ReadAll::new("abcdefghij"));
    }

    {
        let mut test = TCPReceiverTestHarness::new("Stream error -> RST flag", 10);
        test.execute(&SetError);
        test.execute(&ExpectReset(true));
    }

    {
        let mut test = TCPReceiverTestHarness::new("No stream error -> no RST flag", 10);
        test.execute(&ExpectReset(false));
    }

    {
        // The spec is more restrictive on RST acceptance; we use simpler logic in CS144.
        let mut test = TCPReceiverTestHarness::new("RST flag set -> stream error", 10);
        test.execute(
            &SegmentArrives::new()
                .with_seqno(rd.next() as u32)
                .with_rst()
                .without_ackno(),
        );
        test.execute(&HasError(true));
    }

    {
        // test credit: Majd Nasra
        let mut test = ReassemblerTestHarness::new("segment already seen in full", 3);

        test.execute(&Insert::new("abc", 0));
        test.execute(&ReadAll::new("abc"));
        test.execute(&BytesPushed(3));
        test.execute(&BytesPending(0));
        test.execute(&Insert::new("ab", 0));
        test.execute(&ReadAll::new("")); // tests if the code double-pushes segments already seen in the stream.
        test.execute(&BytesPushed(3));
        test.execute(&BytesPending(0));
    }

    {
        // Credit: Max Jardetzky
        let mut test = ReassemblerTestHarness::new("insert within capacity", 4);

        test.execute(&Insert::new("bc", 1));
        test.execute(&ReadAll::new(""));
        test.execute(&BytesPushed(0));
        test.execute(&BytesPending(2));

        test.execute(&Insert::new("bcd", 1));
        test.execute(&BytesPending(3));
        test.execute(&Insert::new("a", 0));
        test.execute(&ReadAll::new("abcd"));
        test.execute(&BytesPushed(4));
        test.execute(&BytesPending(0));
    }

    // test credit: Tanmay Garg and Agam Mohan Singh Bhatia
    {
        let mut test = ReassemblerTestHarness::new(
            "insert last fully beyond capacity + empty string is last",
            2,
        );

        test.execute(&Insert::new("b", 1));
        test.execute(&BytesPushed(0));
        test.execute(&BytesPending(1));

        test.execute(&Insert::new("a", 0));
        test.execute(&BytesPushed(2));
        test.execute(&BytesPending(0));

        test.execute(&Insert::new("c", 2).is_last());
        test.execute(&IsFinished(false));
        test.execute(&Insert::new("abc", 0).is_last());
        test.execute(&IsFinished(false));
        test.execute(&Insert::new("", 3).is_last());
        test.execute(&IsFinished(false));

        test.execute(&ReadAll::new("ab"));
        test.execute(&Insert::new("c", 2).is_last());
        test.execute(&ReadAll::new("c"));
        test.execute(&IsFinished(true));
    }

    // test credit: Noah Schechter
    // More than 2^16 bytes sent in sets of 1000
    {
        let mut test =
            TCPReceiverTestHarness::new("proper wrapping when sending more than 2^16bytes", 4000);
        let block_size: u64 = 1000;
        let n_rounds: u64 = 67;
        let isn: u32 = 0;
        let mut bytes_sent: u64 = 0;
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        for i in 0..n_rounds {
            let data: Vec<u8> = (0..block_size)
                .map(|j| b'a' + ((i as u64 + j) % 26) as u8)
                .collect();
            test.execute(&ExpectAckno(Some(Wrap32::new(
                ((isn as u64) + bytes_sent + 1) as u32,
            ))));
            test.execute(&BytesPushed(bytes_sent));
            test.execute(
                &SegmentArrives::new()
                    .with_seqno(((isn as u64) + bytes_sent + 1) as u32)
                    .with_data(data.clone()),
            );
            bytes_sent += block_size;
            test.execute(&ReadAll::new(data));
        }
    }

    // credit for test: Danica Xiong
    {
        let cap = 4usize;
        let isn: u32 = 23452;
        let mut test = TCPReceiverTestHarness::new("retransmission of FIN", cap);
        test.execute(&SegmentArrives::new().with_syn().with_seqno(isn));
        test.execute(&SegmentArrives::new().with_seqno(isn + 1).with_data("a"));
        test.execute(&SegmentArrives::new().with_fin().with_seqno(isn + 2));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn + 3))));
        test.execute(&SegmentArrives::new().with_fin().with_seqno(isn + 2));
        test.execute(&ExpectAckno(Some(Wrap32::new(isn + 3))));
    }
}
