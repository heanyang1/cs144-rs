//! CHECKPOINT 7 demo app: `tcp_native` (port of `apps/tcp_native.cc`).
//!
//! Uses the operating system's own TCP implementation and the CS144
//! bidirectional stream-copy application: connect to (or listen on)
//! HOST:PORT and pipe stdin/stdout over the connection, e.g.
//!
//! ```text
//! tcp_native -l 127.0.0.1 8080        # server mode
//! tcp_native 127.0.0.1 8080           # client mode
//! ```

use std::process::ExitCode;
use std::sync::{Arc, Mutex};

use imp::bidirectional_stream_copy::bidirectional_stream_copy;
use imp::util::runtime::sockets::TcpSocket;
use imp::util::socket::Address;

fn show_usage(program: &str) {
    eprintln!("Usage: {program} [-l] <host> <port>\n");
    eprintln!("  -l specifies listen mode; <host>:<port> is the listening address.");
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let program = args
        .first()
        .cloned()
        .unwrap_or_else(|| "tcp_native".to_string());

    if args.len() < 3 || (args[1] == "-l" && args.len() < 4) {
        show_usage(&program);
        return ExitCode::from(1);
    }

    let server_mode = args[1] == "-l";

    let socket_result = (|| -> std::io::Result<TcpSocket> {
        if server_mode {
            let listening_socket = TcpSocket::new()?;
            listening_socket.set_reuseaddr()?;
            listening_socket.bind(&Address::new(&args[2], &args[3])?)?; // bind to specified address
            listening_socket.listen(16)?; // mark the socket as listening
            eprintln!("DEBUG: Listening for incoming connection...");
            let connected_socket = listening_socket.accept()?;
            eprintln!(
                "DEBUG: New connection from {}.",
                connected_socket.peer_address()?
            );
            Ok(connected_socket)
        } else {
            let connecting_socket = TcpSocket::new()?;
            let peer = Address::new(&args[1], &args[2])?;
            eprintln!("DEBUG: Connecting to {}... ", peer);
            connecting_socket.connect(&peer)?;
            eprintln!(
                "DEBUG: Successfully connected to {}.",
                connecting_socket.peer_address()?
            );
            Ok(connecting_socket)
        }
    })();

    let socket = match socket_result {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Exception: {e}");
            return ExitCode::from(1);
        }
    };

    let peer_name = socket
        .peer_address()
        .map(|a| a.to_string())
        .unwrap_or_default();
    let socket = Arc::new(Mutex::new(socket));
    bidirectional_stream_copy(socket, &peer_name);

    ExitCode::SUCCESS
}
