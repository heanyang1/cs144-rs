# Using the official CS144 assignment instructions with this Rust port

The official checkpoint instructions live on the course website
(<https://cs144.github.io/>) as PDFs (`assignments/check0.pdf` …
`check7.pdf`). They are written for the C++ skeleton, but **almost all of
their content — the protocol specifications, testing philosophy, writeup
requirements, and the honor code — applies verbatim to this Rust port.**
The only parts that differ are the *course infrastructure* sections
(build commands, starter-code merges, C++ style rules, and the official
grading pipeline).

This document maps each official checkpoint to this repository so you can
read the official PDF as your primary specification and work in Rust.

> **Academic integrity.** The collaboration policy in every checkpoint
> applies here too: the assignments must be your own work, don't look at
> anyone else's (or any AI's) code for the assignments, cite anything you
> base code on, keep your repository private, and don't post solutions
> publicly. The `solution` branch of this repository exists only as a
> self-study reference — if you are taking the course for credit, follow
> your instructor's rules about whether consulting it is permitted, and
> keep it out of any repository you submit.

---

## 0. What is the same vs. what is different

### Applies exactly as written in the official PDFs

- **Specifications.** Every protocol requirement (ByteStream capacity
  semantics, Reassembler discard/queue rules, Wrap32 arithmetic, TCP
  receiver/sender behavior including RTO backoff and zero-window probing,
  ARP timeouts, longest-prefix-match routing) is implemented identically in
  this port — the test suites here are ports of the official ones, so if
  the tests pass, you meet the official spec.
- **The "networking by hand" exercises** (checkpoint 0, §4: `telnet`,
  `netcat`, sending yourself an email over SMTP) — nothing to do with C++.
  Do them as written.
- **The writeups.** `writeups/checkN.md` has the same questions as the
  official template. Fill one out per checkpoint.
- **Small, semantic commits.** The PDFs devote a full section to this and
  the graders read commit messages. It applies double here: work on the
  `main` branch, commit early and often, and write messages that say what
  changed and why.
- **The speed requirement.** ≥ 0.1 Gbit/s for the ByteStream and
  Reassembler benchmarks. The speed tests here enforce the same threshold,
  but they are `#[ignore]`d and only meaningful when optimized, so run
  them in release mode, selecting just the target you want:

  ```bash
  cargo test --release --test byte_stream_speed_test  -- --ignored  # checkpoint 0
  cargo test --release --test reassembler_speed_test -- --ignored  # checkpoint 1
  ```

  `--test <name>` builds and runs only that integration target; the plain
  `cargo test --release byte_stream_speed_test -- --ignored` form (no
  `--test`) also works but compiles every test binary first. The
  checkpoint-0 benchmark is self-contained, so you can run it as soon as
  `ByteStream` is done — it never touches the `Reassembler`. Each run prints
  Gbit/s for several read/pop sizes and fails below the 0.1 Gbit/s floor.
  Only run a checkpoint's benchmark after implementing that checkpoint's
  file; the others still contain stubs.
- **Checkpoint 4** ("measuring the real world") — a measurement/writing
  assignment with **no code at all**. Follow the official PDF verbatim
  (ping/mtr for an hour on two interesting paths, then analyze the data in
  your writeup). There is no checkpoint-4 code and no `check4` starter
  branch in the C++ skeleton either — that's why this repository's
  checkpoints go 0, 1, 2, 3, 5, 6, 7.

### Different in this port (use this instead of the PDF's instructions)

| Official (C++) | This repository (Rust) |
|---|---|
| GNU/Linux VM (VirtualBox/UTM/Ubuntu 26.04, g++ 15.2) | Any OS with a Rust toolchain ≥ 1.70 (`rustup`); no VM required |
| `sudo apt install git cmake gdb build-essential clang clang-tidy ...` | Nothing beyond Rust itself; zero external crates, works offline |
| `git clone https://github.com/cs144/imp` | This repository (already contains the ported skeleton) |
| Starter code arrives per checkpoint: `git merge origin/checkN-startercode` | **All starter code is present from the start.** Each assignment file is stubbed (methods log `debug!` and return defaults) and clearly marked `★★ CHECKPOINT N: THIS IS THE FILE YOU IMPLEMENT ★★`. No merges needed. |
| `cmake -S . -B build && cmake --build build` | `cargo build` |
| `cmake --build build --target checkN` | `cargo test --no-fail-fast <filters>` — see the table in `README.md` |
| `cmake --build build --target format` | `cargo fmt` |
| `cmake --build build --target tidy` | `cargo clippy` |
| `./build/apps/webget ...` | `cargo run --bin webget -- ...` |
| C++ style rules (RAII, no `malloc`/`new`, avoid raw pointers/templates/threads, `const` everywhere) | Rust-idiomatic equivalents: no `unsafe`, avoid `.unwrap()` on anything that can realistically fail (the provided runtime uses them only where the C++ would throw), prefer `&[u8]`/`Option`/`Result`, run `cargo clippy` and address the lints. Everything the PDFs say about *avoiding global mutable state and keeping scopes small* still applies. |
| Submit via private GitHub repo + `cs144-grader` collaborator + `git push github` | **Not applicable to this unofficial port** — the official Gradescope/grader pipeline compiles C++ with cmake and cannot grade Rust code. If you are taking CS144 for credit, you must submit the official C++ skeleton; use this Rust port only for self-study (with your instructor's blessing). Self-study users: keep your fork private anyway and use `git push` to your own remote for backup. |
| "Only make changes to webget.cc and src/byte_stream.{hh,cc}" | Rust equivalent, per checkpoint — see the table below. Don't modify `tests/`, `src/util/`, or the harnesses. |

### Per-checkpoint "what to modify and how to test"

| Checkpoint | Official doc | You edit (★-marked) | Test until green | Writeup |
|---|---|---|---|---|
| 0 | `check0.pdf` §5 (webget), §6 (ByteStream) | `src/bin/webget.rs`, `src/byte_stream.rs` | `cargo test --no-fail-fast webget byte_stream no_skip`, then `cargo test --release --test byte_stream_speed_test -- --ignored` | `writeups/check0.md` |
| 1 | `check1.pdf` (Reassembler) | `src/reassembler.rs` | `cargo test --no-fail-fast byte_stream reassembler no_skip`, then `cargo test --release --test reassembler_speed_test -- --ignored` | `writeups/check1.md` |
| 2 | `check2.pdf` (Wrap32 + TCPReceiver) | `src/wrapping_integers.rs`, `src/tcp_receiver.rs` | `cargo test --no-fail-fast byte_stream reassembler wrapping recv no_skip` | `writeups/check2.md` |
| 3 | `check3.pdf` (TCPSender) | `src/tcp_sender.rs` | `cargo test --no-fail-fast byte_stream reassembler wrapping recv send no_skip` | `writeups/check3.md` |
| 4 | `check4.pdf` (measure real networks) | — (no code; ping/mtr + writeup) | — | write it into `writeups/check3.md` or a new file |
| 5 | `check5.pdf` (NetworkInterface/ARP) | `src/network_interface.rs` | `cargo test --no-fail-fast net_interface no_skip` | `writeups/check5.md` |
| 6 | `check6.pdf` (Router) | `src/router.rs` | `cargo test --no-fail-fast net_interface router no_skip` | `writeups/check6.md` |
| 7 | `check7.pdf` (capstone demo) | — (demo apps provided) | see README §Checkpoint 7 | no writeup template in C++ either |

Checkpoint 7 needs the work from *all* prior checkpoints, which is why the
tests only fully pass on the `solution` branch or once you've finished 0–6.

---

## 1. Checkpoint-by-checkpoint notes for the Rust version

### Checkpoint 0 (`check0.pdf`)

- §1–3 (VM + packages): skip; install Rust via <https://rustup.rs> instead.
- §4 (networking by hand): do as written — telnet/netcat/mail are
  language-neutral.
- §5.1–5.2 (repo + GitHub setup): clone/fork *this* repository instead of
  `cs144/imp`; see the submission note in §0 above.
- §5.4 (read the support code): the Rust equivalents of `util/socket.hh`
  and `util/file_descriptor.hh` are `src/util/socket.rs` (`Address`,
  `TCPSocket`) — the `TCPSocket` API there (`connect`, `write`, `write_all`,
  `read`, `eof`, `wait_until_closed`) mirrors the C++ semantics.
- §5.5 (webget): implement `get_URL` in `src/bin/webget.rs`. The PDF's hints
  all apply: lines end with `\r\n`, include `Connection: close`, and keep
  reading until EOF. ~8 lines of code in either language. Test with
  `cargo test --test webget` (hits the real `cs144.keithw.org`), or run it
  by hand: `cargo run --bin webget -- cs144.keithw.org /hello`.
- §6 (ByteStream): implement `src/byte_stream.rs`. The interface is
  identical to the PDF's listing (`push`/`close`/`is_closed`/
  `available_capacity`/`bytes_pushed` on the `Writer` trait;
  `peek`/`pop`/`is_finished`/`bytes_buffered`/`bytes_popped`/`has_error` on
  `Reader`/`ByteStream`), with two Rust conventions: payloads are
  `Vec<u8>`/`&[u8]` (arbitrary bytes), and `peek` returns a borrowed slice
  instead of a `string_view`. The capacity rule from the PDF — *capacity
  limits bytes held in memory, not total stream length* — is enforced by
  the `many_writes` and `stress_test` tests.
- §7 (submit): `cargo fmt`, then the checkpoint's tests, then commit/push.
  Note the PDF's reminder that the graders run webget with a *different*
  host/path than the test — true here too.

### Checkpoint 1 (`check1.pdf`)

- The Reassembler spec (three bullet rules: write what's next; queue what
  fits within capacity; discard what lies beyond capacity; close the stream
  after the last byte) is exactly what `src/reassembler.rs` implements and
  what `tests/reassembler_*.rs` verify — including the "capacity is an
  upper bound on unread bytes *plus* pending bytes" subtlety the PDF
  highlights.
- Speed benchmark: same 0.1 Gbit/s threshold. Once `src/reassembler.rs`
  is implemented, run
  `cargo test --release --test reassembler_speed_test -- --ignored`
  (the checkpoint-0 `byte_stream_speed_test` is a separate target and can
  be run independently — see the speed bullet in §0).

### Checkpoint 2 (`check2.pdf`)

- §1 (Wrapping32): `src/wrapping_integers.rs` — `wrap`/`unwrap` with a
  checkpoint, exactly as specified. `tests/wrapping_integers_*.rs` are
  ports of the official roundtrip and edge-case tests.
- §2 (TCPReceiver): `src/tcp_receiver.rs` — translate seqno → stream index,
  handle SYN/FIN/RST, report `ackno` and window size. The ported
  `recv_*` tests are the official ones.

### Checkpoint 3 (`check3.pdf`)

- `src/tcp_sender.rs`. Every documented behavior is exercised by the ported
  `send_*` tests: initial RTO in `initial_rto_ms`, timer restart rules,
  exponential backoff, the zero-window special case (*pretend the window is
  1 byte, but don't actually remember a window of 1, and don't back off the
  RTO for these probes* — the PDF's §"What should I do if the window size is
  zero" applies verbatim), "a full window is not the same as a zero-size
  window," and `MAX_PAYLOAD_SIZE` limiting only the payload.

### Checkpoint 4 (`check4.pdf`)

No code. Follow the PDF verbatim: pick two interesting paths (one with
RTT > 100 ms, one to a classmate on the CS144 network if you have one),
`ping -D -n -i 0.2 host | tee data.txt` for at least an hour each,
`mtr`/`traceroute`, then analyze (graphs, retransmission inference) and
write it up. Independent of language and of this repository.

### Checkpoint 5 (`check5.pdf`)

- `src/network_interface.rs`. The PDF's rules map 1:1: parse IPv4/ARP
  frames off the wire, pass IPv4 datagrams up, learn sender mappings from
  ARP requests *and* replies, reply to requests for our IP, queue datagrams
  awaiting an ARP reply, **rate-limit ARP requests** (don't re-request an
  IP you've asked about in the last 5 seconds), expire mappings after 30
  seconds, and drop queued datagrams if the request expires. All are
  enforced by `tests/net_interface.rs` (the official test, ported).
- The PDF's FAQ-style questions (numeric IP conversion, timeouts) are
  answered by `Address::ipv4_numeric()`/`from_ipv4_numeric()` and the
  constants at the top of `src/network_interface.rs`'s reference solution.

### Checkpoint 6 (`check6.pdf`)

- `src/router.rs`: add interfaces, add routes
  (prefix/length/next-hop/interface), route with longest-prefix-match,
  decrement TTL and recompute the checksum, drop expired/unroutable
  datagrams. `tests/router.rs` is the official network simulation.

### Checkpoint 7 (`check7.pdf`)

- §1–3 (reading the starter apps, physical-vs-virtual addressing): applies;
  read `src/bin/tcp_eth_udp.rs` and `src/bin/fun_router.rs`.
- §4+ (the multi-machine demo with the CS144 VPN): works the same way once
  the runtime is built — see `README.md` §Checkpoint 7 for the exact
  commands (`fun_router`/`tcp_eth_udp` take the same arguments as their C++
  counterparts). The TUN-based demos need root + a persistent TUN device,
  same as C++.

---

## 2. Suggested workflow (Rust)

1. Read the official `checkN.pdf` end to end (the PDFs themselves say:
   read the whole document before diving in).
2. `git checkout main` (already checked out) and open the ★-marked file(s)
   from the table above.
3. Implement, running the checkpoint's tests as you go. Use `debug!("...")`
   freely — in tests its output is attached to the failing step in the
   harness diagnostic, just like C++.
4. `cargo fmt`, then `cargo clippy --workspace` and address anything real.
5. Commit small and often, with messages that say what changed and why.
6. When the checkpoint's test suite is green (including the release-mode
   speed test for 0/1:
   `cargo test --release --test byte_stream_speed_test -- --ignored` and
   `cargo test --release --test reassembler_speed_test -- --ignored`), fill
   in `writeups/checkN.md` and move on.

---

## 3. If you are enrolled in CS144

This port is **not** the official submission vehicle: the graders compile
and run the C++ skeleton (cmake + g++ on Ubuntu 26.04). If you're taking
the class, do the assignments in the official C++ skeleton for submission,
and use this Rust port as an additional learning aid only if your
instructor permits it. Everything you learn here transfers directly — the
module boundaries, method names, and tests are the same.
