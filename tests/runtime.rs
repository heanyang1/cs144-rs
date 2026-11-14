//! Integration tests for the checkpoint-7 runtime: the EventLoop, the
//! socketpair plumbing, and the `tcp_native` application over kernel TCP.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use imp::util::runtime::eventloop::{Direction, EventLoop};
use imp::util::runtime::sockets::socket_pair;
use imp::util::runtime::EventLoopResult;

/// One end of a socketpair should see what the other end writes, delivered
/// through the EventLoop.
#[test]
fn eventloop_socketpair_roundtrip() {
    let (a, b) = socket_pair().expect("socketpair");
    let fd_a = a.shared_fd();
    let fd_b = b.shared_fd();

    // write from b (via the write end, without the event loop)
    fd_b.write_all(b"hello eventloop").expect("write");

    // run the event loop until the read on a produces data
    let (tx, rx) = mpsc::channel();
    let mut eventloop = EventLoop::new();
    let category = eventloop.add_category("roundtrip");
    eventloop.add_fd_rule(
        category,
        fd_a.clone(),
        Direction::In,
        move || {
            let mut data = Vec::new();
            fd_a.read(&mut data).ok();
            let _ = tx.send(String::from_utf8_lossy(&data).to_string());
        },
        || true,
        || {},
        || {},
    );

    let deadline = Instant::now() + Duration::from_secs(5);
    let mut received = String::new();
    loop {
        if Instant::now() > deadline {
            panic!("eventloop test timed out");
        }
        match eventloop.wait_next_event(100) {
            EventLoopResult::Success => {
                if let Ok(msg) = rx.try_recv() {
                    received.push_str(&msg);
                }
                if received.contains("hello eventloop") {
                    break;
                }
            }
            EventLoopResult::Timeout => {}
            EventLoopResult::Exit => panic!("eventloop exited prematurely"),
        }
    }
    assert_eq!(received, "hello eventloop");
}

/// `tcp_native` (kernel TCP) end-to-end: connect to a local echo server and
/// check that what we write on stdin comes back on stdout.
#[test]
#[ignore = "requires checkpoint 0 (ByteStream) to be implemented; run with --ignored"]
fn tcp_native_loopback() {
    // pick a free port
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();

    // echo server: accept one connection, echo until EOF
    let (tx, rx) = mpsc::channel::<()>();
    thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut buf = [0u8; 4096];
        loop {
            match stream.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    stream.write_all(&buf[..n]).ok();
                }
            }
        }
        let _ = tx.send(());
    });

    // run tcp_native with stdin from a pipe
    let bin = env!("CARGO_BIN_EXE_tcp_native");
    let mut child = Command::new(bin)
        .args(["127.0.0.1", &port.to_string()])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn tcp_native");

    let mut stdin = child.stdin.take().unwrap();
    stdin
        .write_all(b"ping through kernel tcp\n")
        .expect("write stdin");
    stdin.flush().ok();
    // dropping stdin signals EOF (SHUT_WR)
    drop(stdin);

    // read stdout until EOF or timeout
    let mut stdout = child.stdout.take().unwrap();
    let (tx2, rx2) = mpsc::channel();
    thread::spawn(move || {
        let mut out = Vec::new();
        let _ = stdout.read_to_end(&mut out);
        let _ = tx2.send(out);
    });

    let deadline = Instant::now() + Duration::from_secs(10);
    let out = loop {
        if let Ok(out) = rx2.try_recv() {
            break out;
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            panic!("tcp_native test timed out");
        }
        thread::sleep(Duration::from_millis(20));
    };

    assert_eq!(String::from_utf8_lossy(&out), "ping through kernel tcp\n");
    let _ = child.wait();
    // server thread finishes after the client closes
    let _ = rx.recv_timeout(Duration::from_secs(2));
}
