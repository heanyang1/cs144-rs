//! Port of `tests/webget_t.sh`: run the `webget` application against
//! cs144.keithw.org and check that it printed the expected hash.
//!
//! (This test needs Internet access, just like the original.)

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[test]
fn webget() {
    let bin = env!("CARGO_BIN_EXE_webget");
    let mut child = Command::new(bin)
        .args(["cs144.keithw.org", "/nph-hasher/xyzzy"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to start webget");

    let mut stdout_pipe = child.stdout.take().unwrap();
    let mut stderr_pipe = child.stderr.take().unwrap();

    // Give webget at most 15 seconds, like the CMake test configuration.
    let deadline = Instant::now() + Duration::from_secs(15);
    let status = loop {
        match child.try_wait().expect("failed to poll webget") {
            Some(status) => break status,
            None if Instant::now() >= deadline => {
                let _ = child.kill();
                panic!("webget timed out after 15 seconds");
            }
            None => std::thread::sleep(Duration::from_millis(50)),
        }
    };

    let mut stdout_buf = Vec::new();
    let mut stderr_buf = Vec::new();
    let _ = stdout_pipe.read_to_end(&mut stdout_buf);
    let _ = stderr_pipe.read_to_end(&mut stderr_buf);

    // (Like the shell script's `tee /dev/stderr`.)
    eprint!("{}", String::from_utf8_lossy(&stderr_buf));

    let stdout = String::from_utf8_lossy(&stdout_buf);
    let web_hash = stdout.lines().last().unwrap_or("");
    let correct_hash = "7SmXqWkrLKzVBCEalbSPqBcvs11Pw263K7x4Wv3JckI";

    assert_eq!(
        web_hash, correct_hash,
        "ERROR: webget returned output that did not match the test's expectations\n\
         webget exit status: {status}\n\
         stdout was:\n{stdout}"
    );
    assert!(status.success(), "webget exited with {status}");
}
