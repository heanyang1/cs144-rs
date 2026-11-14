Stanford CS 144 Lab Assignments — Rust
======================================

This is a Rust port of the official CS144 skeleton code
(https://cs144.github.io/, C++), so you can complete the checkpoints in
Rust with the same experience as the original assignments: checkpoints 0
through 6 (webget, ByteStream, Reassembler, wrapping integers, TCP
receiver, TCP sender, network interface, router) are fully ported,
including the original test suites, harnesses, and diagnostics.

These labs are open to the public under the (friendly, but also mandatory)
condition that to preserve their value as a teaching tool, **solutions not
be posted publicly by anybody**.

Where you write your code
-------------------------

Everything is provided *except* your assignments (each file is marked with
★ at the top):

| Checkpoint | C++ file                          | Rust file                        |
|------------|-----------------------------------|----------------------------------|
| 0          | `src/byte_stream.{hh,cc}`         | `src/byte_stream.rs`             |
| 0          | `apps/webget.cc`                  | `src/bin/webget.rs`              |
| 1          | `src/reassembler.{hh,cc}`         | `src/reassembler.rs`             |
| 2          | `src/wrapping_integers.{hh,cc}`   | `src/wrapping_integers.rs`       |
| 2          | `src/tcp_receiver.{hh,cc}`        | `src/tcp_receiver.rs`            |
| 3          | `src/tcp_sender.{hh,cc}`          | `src/tcp_sender.rs`              |
| 5          | `src/network_interface.{hh,cc}`   | `src/network_interface.rs`       |
| 6          | `src/router.{hh,cc}`              | `src/router.rs`                  |

Your writeups go in `writeups/checkN.md` (same questions as the original).

Tests, one program per file, exactly like the C++ `tests/` directory:

| C++ test                              | Rust test                                |
|---------------------------------------|------------------------------------------|
| `byte_stream_*.cc`, `webget_t.sh`, `no_skip.cc` | `tests/byte_stream_*.rs`, `tests/webget.rs`, `tests/no_skip.rs` |
| `reassembler_*.cc`                    | `tests/reassembler_*.rs`                 |
| `wrapping_integers_*.cc`, `recv_*.cc` | `tests/wrapping_integers_*.rs`, `tests/recv_*.rs` |
| `send_*.cc`                           | `tests/send_*.rs`                        |
| `net_interface.cc`                    | `tests/net_interface.rs`                 |
| `router.cc`                           | `tests/router.rs`                        |

Provided infrastructure:

| C++                                    | Rust                                              |
|----------------------------------------|---------------------------------------------------|
| `util/debug.{hh,cc}`                   | `src/util/debug.rs` (`debug!` macro)              |
| `util/helpers.{hh,cc}`                 | `src/util/helpers.rs` (`pretty_print`, `summary`) |
| `util/random.{hh,cc}`                  | `src/util/random.rs`                              |
| `util/address.hh`, `util/socket.hh`, `util/file_descriptor.hh` | `src/util/socket.rs` (`Address`, `TCPSocket`) |
| `util/parser.{hh,cc}`, `util/checksum.hh` | `src/util/parser.rs`, `src/util/checksum.rs`   |
| `util/ethernet_*`, `util/arp_message*`, `util/ipv4_*`, `util/udinfo.hh` | `src/util/ethernet.rs`, `src/util/arp_message.rs`, `src/util/ipv4.rs` |
| `util/tcp_config.hh`, `util/tcp_{sender,receiver}_message.hh` | `src/util/tcp_config.rs`, `src/util/tcp_messages.rs` |
| `src/byte_stream_helpers.cc`           | `src/byte_stream_helpers.rs` (the `read()` helper) |
| `tests/common.{hh,cc}`, `test_should_be.hh`, `conversions.hh` | `tests/common/mod.rs` (harness, printer, timeout, `test_should_be!`) |
| `tests/byte_stream_test_harness.hh`    | `tests/byte_stream_test_harness/mod.rs`           |
| `tests/reassembler_test_harness.hh`    | `tests/reassembler_test_harness/mod.rs`           |
| `tests/receiver_test_harness.hh`       | `tests/receiver_test_harness/mod.rs`              |
| `tests/sender_test_harness.hh`         | `tests/sender_test_harness/mod.rs`                |
| `tests/network_interface_test_harness.hh` | `tests/network_interface_test_harness/mod.rs`  |

How the Rust port differs from C++
----------------------------------

- **`Reader`/`Writer` are traits, not subclasses.** Rust has no inheritance,
  so the C++ `Writer`/`Reader` subclasses of `ByteStream` become traits
  implemented by the single `ByteStream` struct. Add all of your state to
  the struct, where the comments say to.
- **`std::string` → `Vec<u8>`** and **`std::string_view` → `&[u8]`**: the
  stream and packet payloads carry arbitrary bytes.
- **`std::function` transmit callbacks → `&mut dyn FnMut(TCPSenderMessage)`**.
- **`std::shared_ptr` → `Arc`/`Arc<Mutex<…>>`** where the C++ tests share a
  `NetworkInterface` between a router and a network segment.
- **`debug(...)` → `debug!(...)`**, a `format!`-style macro, compiled out of
  release builds (like `NDEBUG`). In tests, its output is attached to the
  current test step and shown in the failure diagnostic; outside tests it
  goes to stderr as `DEBUG: ...`.
- The **2-second per-step timeout** of the C++ harness (`ITIMER_PROF`) is a
  watchdog thread here: a step that takes more than 2 seconds kills the test
  process with a diagnostic (it's almost certainly an infinite loop).
- The C++ test harnesses' `execute(...)` overloading maps to a single
  `execute(&dyn TestStep<_>)` method per harness; steps like
  `Push { "cat" }` / `ExpectMessage {}.with_no_flags()` keep their names and
  builder methods.
- Packet payloads are single `Vec<u8>` buffers rather than the C++
  zero-copy `Ref<std::string>` chains — same wire format, same tests.

Build and test commands (C++ → Rust cheat sheet)
------------------------------------------------

| C++ skeleton                                   | This repository                                   |
|------------------------------------------------|---------------------------------------------------|
| `cmake -S . -B build && cmake --build build`   | `cargo build`                                     |
| `cmake --build build --target check0`          | `cargo test --no-fail-fast byte_stream webget no_skip wrapping recv send reassembler` (or just run everything: `cargo test --no-fail-fast`) |
| `cmake --build build --target check1`          | `cargo test --no-fail-fast byte_stream reassembler no_skip` |
| `cmake --build build --target check2`          | `cargo test --no-fail-fast byte_stream reassembler wrapping recv no_skip` |
| `cmake --build build --target check3`          | `cargo test --no-fail-fast byte_stream reassembler wrapping recv send no_skip` |
| `cmake --build build --target check5`          | `cargo test --no-fail-fast net_interface no_skip` |
| `cmake --build build --target check6`          | `cargo test --no-fail-fast net_interface router no_skip` |
| (run one test program) `./build/tests/send_ack` | `cargo test --test send_ack -- --nocapture`      |
| `TEST_ONLY=close ctest ...`                    | `TEST_ONLY=close cargo test byte_stream_basics -- --nocapture` |
| `cmake --build build --target speed`           | `cargo test --release byte_stream_speed_test reassembler_speed_test -- --ignored` |
| `./build/apps/webget cs144.keithw.org /nph-hasher/xyzzy` | `cargo run --bin webget -- cs144.keithw.org /nph-hasher/xyzzy` |
| `unset TEST_ONLY` (the `no_skip` test reminds you) | same (the `no_skip` test reminds you)         |

Notes:

- The speed tests are `#[ignore]`d by default because they must run
  optimized (like the CMake `speed` target builds with `-O2 -DNDEBUG`).
- `cargo test` stops at the first failing *test binary* (like ctest's
  `--stop-on-failure`); use `--no-fail-fast` to see all failures.
- The `webget` test (`tests/webget.rs`) contacts the real
  cs144.keithw.org server, so it needs Internet access.
- Suggested workflow: implement one checkpoint, run its `checkN`-equivalent
  command above until green, write the `writeups/checkN.md`, then move on.
  When you first start, every test fails exactly like the C++ skeleton's do
  (each method is a stub that logs a `debug!` message and returns a default
  value).

The test harness
----------------

Tests are written in the same style as the C++ harness — a sequence of
*steps*, each an action (blue) or an expectation (green):

```rust
let mut test = ByteStreamTestHarness::new("write, close, read", 15);
test.execute(&Push::new("hello"));
test.execute(&Close);
test.execute(&IsClosed(true));
test.execute(&Peek::new("hello"));
test.execute(&Pop(4));
```

The same pattern extends to every checkpoint's harness, e.g.:

```rust
test.execute(&Insert::new("cat", 3).is_last());          // Reassembler
test.execute(&SegmentArrives::new().with_syn().with_seqno(isn)); // TCPReceiver
test.execute(&ExpectMessage::new().with_syn(true).with_seqno(isn)); // TCPSender
test.execute(&ExpectFrame::new(make_frame(...)));        // NetworkInterface
```

If a step fails, the harness prints every step executed so far — including
any `debug!` output each step produced — highlights the failing step, and
fails the test, e.g.:

```text
The test "construction" failed after these steps:

  0.	Initialized ByteStream with capacity=15
  1.	Writer expectation: is_closed = false
    	  with debug output: “Writer::is_closed() not yet implemented”
  ...
  ***** Unsuccessful Writer expectation: available_capacity = 15 *****

Unmet Expectation: The Writer should have had available_capacity = 15, but instead it was 0.
```

Checkpoint 7 ("putting it all together")
----------------------------------------

Checkpoint 7 of the C++ skeleton adds no new student code — it provides
demo applications (`tcp_native`, `tcp_eth_udp`, `ip_raw`, `fun_router`,
…) that run your completed TCP/IP stack against real servers over a TUN
device. Those apps depend on the C++ `util/` OS runtime (event loop, TUN
adapters, raw sockets), which is not part of this Rust port; running them
requires root and a tun/tap device anyway. To do the checkpoint-7 live
demo, use the original C++ skeleton (your Rust implementations of each
component transfer 1:1 if you also want a Rust demo — the ported modules
here are structured the same way; ask if you'd like the OS runtime ported
too).

Requirements
------------

Any reasonably recent stable Rust toolchain (`rustup` is the easiest way
to install one; Rust 1.70+). No external crates are used — `cargo build`
works offline.
