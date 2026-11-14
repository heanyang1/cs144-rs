//! ★★ THIS IS THE PROGRAM YOU IMPLEMENT FOR CHECKPOINT 0 ★★
//!
//! The Rust port of `apps/webget.cc`: fetch a Web page over TCP/HTTP using
//! the OS's TCP support, and print the response to stdout.
//!
//! Build and run it with:
//!     cargo run --bin webget -- cs144.keithw.org /nph-hasher/xyzzy

use std::env;
use std::io::Write;
use std::process::ExitCode;

use imp::debug;
use imp::util::socket::{Address, TCPSocket};

/// Fetch the given URL and print the response. (★ implement this!)
#[allow(non_snake_case)] // keep the C++ skeleton's function name
fn get_URL(host: &str, path: &str) -> std::io::Result<()> {
    debug!("Function called: get_URL( \"{host}\", \"{path}\" )");
    debug!("get_URL() function not yet implemented");

    // ★ Your code here (in this function):
    //
    //   1. Open a TCP connection to `host` on the HTTP port (see `TCPSocket`
    //      and `Address` in `imp::util::socket`).
    //
    //   2. Send a minimal HTTP/1.1 GET request for `path` on `host`, asking
    //      the server to close the connection when it finishes the response.
    //      (The Connection: close header is how an HTTP/1.1 client says
    //      "please close the connection when you're done".)
    //
    //   3. Read the full response (headers and body) until the server closes
    //      the connection (EOF), and print it to stdout.
    //
    //   Don't hardcode the expected output; actually perform the request and
    //   print whatever the server sends.
    //
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let program = args
        .first()
        .cloned()
        .unwrap_or_else(|| "webget".to_string());

    // The program takes two command-line arguments: the hostname and "path"
    // part of the URL. Print the usage message unless there are these two
    // arguments (plus the program name itself, so arg count = 3 in total).
    if args.len() != 3 {
        eprintln!("Usage: {program} HOST PATH");
        eprintln!("\tExample: {program} stanford.edu /class/cs144");
        return ExitCode::from(1);
    }

    // Get the command-line arguments.
    let host = args[1].clone();
    let path = args[2].clone();

    // Call the student-written function.
    match get_URL(&host, &path) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(1)
        }
    }
}
