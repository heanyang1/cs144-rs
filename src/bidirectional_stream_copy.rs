//! Copy a socket's input/output to stdin/stdout until finished (port of
//! `apps/bidirectional_stream_copy.{hh,cc}`).
//!
//! Provided code -- you should not need to modify anything in this module.

use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use crate::byte_stream::{ByteStream, Reader as _, Writer as _};
use crate::util::runtime::eventloop::{Direction, EventLoop};
use crate::util::runtime::fd::SharedFd;
use crate::util::runtime::EventLoopResult;

/// Anything that behaves like a connected stream socket for the purposes of
/// the demo applications: kernel TCP sockets and CS144 `TCPImpSocket`s both
/// implement this.
pub trait StreamSocket: Send + 'static {
    /// The file descriptor to poll.
    fn fd(&self) -> SharedFd;
    /// Read into `buffer` (one `read(2)` worth of data).
    fn read(&self, buffer: &mut Vec<u8>) -> io::Result<()>;
    /// Write *from* a buffer; returns bytes actually written.
    fn write(&self, buffer: &[u8]) -> io::Result<usize>;
    /// Has this socket reached EOF?
    fn eof(&self) -> bool;
    /// Shut down writing (SHUT_WR): signals EOF to the peer.
    fn shutdown_write(&self) -> io::Result<()>;
    /// Set blocking (true) or non-blocking (false) status.
    fn set_blocking(&self, blocking: bool) -> io::Result<()>;
}

impl StreamSocket for crate::util::runtime::sockets::TcpSocket {
    fn fd(&self) -> SharedFd {
        self.shared_fd()
    }
    fn read(&self, buffer: &mut Vec<u8>) -> io::Result<()> {
        self.read(buffer)
    }
    fn write(&self, buffer: &[u8]) -> io::Result<usize> {
        self.write(buffer)
    }
    fn eof(&self) -> bool {
        self.eof()
    }
    fn shutdown_write(&self) -> io::Result<()> {
        self.shutdown_write()
    }
    fn set_blocking(&self, blocking: bool) -> io::Result<()> {
        self.set_blocking(blocking)
    }
}

impl<S: StreamSocket> StreamSocket for Arc<Mutex<S>> {
    fn fd(&self) -> SharedFd {
        self.lock().unwrap().fd()
    }
    fn read(&self, buffer: &mut Vec<u8>) -> io::Result<()> {
        self.lock().unwrap().read(buffer)
    }
    fn write(&self, buffer: &[u8]) -> io::Result<usize> {
        self.lock().unwrap().write(buffer)
    }
    fn eof(&self) -> bool {
        self.lock().unwrap().eof()
    }
    fn shutdown_write(&self) -> io::Result<()> {
        self.lock().unwrap().shutdown_write()
    }
    fn set_blocking(&self, blocking: bool) -> io::Result<()> {
        self.lock().unwrap().set_blocking(blocking)
    }
}

impl<A: crate::util::runtime::tcp_imp_socket::DatagramAdapter> StreamSocket
    for crate::util::runtime::tcp_imp_socket::TCPImpSocket<A>
{
    fn fd(&self) -> SharedFd {
        self.shared_fd()
    }
    fn read(&self, buffer: &mut Vec<u8>) -> io::Result<()> {
        self.read(buffer)
    }
    fn write(&self, buffer: &[u8]) -> io::Result<usize> {
        self.write(buffer)
    }
    fn eof(&self) -> bool {
        self.eof()
    }
    fn shutdown_write(&self) -> io::Result<()> {
        self.shutdown_write()
    }
    fn set_blocking(&self, blocking: bool) -> io::Result<()> {
        self.set_blocking(blocking)
    }
}

fn shared_byte_stream(capacity: u64) -> Arc<Mutex<ByteStream>> {
    Arc::new(Mutex::new(ByteStream::new(capacity)))
}

/// Copy socket input/output to stdin/stdout until finished.
pub fn bidirectional_stream_copy<S: StreamSocket>(socket: S, peer_name: &str)
where
    S: Send,
{
    const BUFFER_SIZE: u64 = 1_048_576;

    let mut eventloop = EventLoop::new();
    let category = eventloop.add_category("stream copy");

    let input = SharedFd::from_raw_fd(0); // stdin
    let output = SharedFd::from_raw_fd(1); // stdout
    let socket = Arc::new(Mutex::new(socket));

    let outbound = shared_byte_stream(BUFFER_SIZE);
    let inbound = shared_byte_stream(BUFFER_SIZE);
    let outbound_shutdown = Arc::new(AtomicBool::new(false));
    let inbound_shutdown = Arc::new(AtomicBool::new(false));

    socket.lock().unwrap().set_blocking(false).ok();
    input.set_blocking(false).ok();
    output.set_blocking(false).ok();

    // rule 1: read from stdin into the outbound byte stream
    {
        let input = input.clone();
        let outbound = outbound.clone();
        let inbound = inbound.clone();
        let fd = input.clone();
        let callback = {
            let input = input.clone();
            let outbound = outbound.clone();
            move || {
                let mut data = Vec::new();
                {
                    let out = outbound.lock().unwrap();
                    data.resize(out.available_capacity() as usize, 0);
                }
                input.read(&mut data).ok();
                {
                    let mut out = outbound.lock().unwrap();
                    out.push(data);
                }
                if input.eof() {
                    outbound.lock().unwrap().close();
                }
            }
        };
        let interest = {
            let outbound = outbound.clone();
            let inbound = inbound.clone();
            move || {
                let out = outbound.lock().unwrap();
                let inb = inbound.lock().unwrap();
                !out.has_error()
                    && !inb.has_error()
                    && out.available_capacity() > 0
                    && !out.is_closed()
            }
        };
        let cancel = {
            let outbound = outbound.clone();
            move || {
                outbound.lock().unwrap().close();
            }
        };
        let on_error = {
            let outbound = outbound.clone();
            let inbound = inbound.clone();
            move || {
                eprintln!("DEBUG: Outbound stream had error from source.");
                outbound.lock().unwrap().set_error();
                inbound.lock().unwrap().set_error();
            }
        };
        eventloop.add_fd_rule(
            category,
            fd,
            Direction::In,
            callback,
            interest,
            cancel,
            on_error,
        );
    }

    // rule 2: read from the outbound byte stream into the socket
    {
        let socket = socket.clone();
        let outbound = outbound.clone();
        let inbound = inbound.clone();
        let outbound_shutdown2 = outbound_shutdown.clone();
        let peer_name = peer_name.to_string();
        let fd = socket.lock().unwrap().fd();
        let callback = {
            let socket = socket.clone();
            let outbound = outbound.clone();
            let outbound_shutdown = outbound_shutdown.clone();
            let peer_name = peer_name.clone();
            move || {
                let socket = socket.lock().unwrap();
                {
                    let mut out = outbound.lock().unwrap();
                    if out.bytes_buffered() > 0 {
                        let peeked = out.peek().to_vec();
                        let written = socket.write(&peeked).unwrap_or(0);
                        out.pop(written as u64);
                    }
                    if out.is_finished() {
                        drop(out);
                        socket.shutdown_write().ok();
                        outbound_shutdown.store(true, Ordering::SeqCst);
                        eprintln!("DEBUG: Outbound stream to {peer_name} finished.");
                    }
                }
            }
        };
        let interest = {
            let outbound = outbound.clone();
            let outbound_shutdown = outbound_shutdown2.clone();
            move || {
                let out = outbound.lock().unwrap();
                out.bytes_buffered() > 0
                    || (out.is_finished() && !outbound_shutdown.load(Ordering::SeqCst))
            }
        };
        let cancel = {
            let outbound = outbound.clone();
            move || {
                outbound.lock().unwrap().close();
            }
        };
        let on_error = {
            let outbound = outbound.clone();
            let inbound = inbound.clone();
            move || {
                eprintln!("DEBUG: Outbound stream had error from destination.");
                outbound.lock().unwrap().set_error();
                inbound.lock().unwrap().set_error();
            }
        };
        eventloop.add_fd_rule(
            category,
            fd,
            Direction::Out,
            callback,
            interest,
            cancel,
            on_error,
        );
    }

    // rule 3: read from the socket into the inbound byte stream
    {
        let socket = socket.clone();
        let inbound = inbound.clone();
        let outbound = outbound.clone();
        let fd = socket.lock().unwrap().fd();
        let callback = {
            let socket = socket.clone();
            let inbound = inbound.clone();
            move || {
                let socket = socket.lock().unwrap();
                let mut data = Vec::new();
                {
                    let inb = inbound.lock().unwrap();
                    data.resize(inb.available_capacity() as usize, 0);
                }
                socket.read(&mut data).ok();
                {
                    let mut inb = inbound.lock().unwrap();
                    inb.push(data);
                }
                if socket.eof() {
                    inbound.lock().unwrap().close();
                }
            }
        };
        let interest = {
            let inbound = inbound.clone();
            let outbound = outbound.clone();
            move || {
                let inb = inbound.lock().unwrap();
                let out = outbound.lock().unwrap();
                !inb.has_error()
                    && !out.has_error()
                    && inb.available_capacity() > 0
                    && !inb.is_closed()
            }
        };
        let cancel = {
            let inbound = inbound.clone();
            move || {
                inbound.lock().unwrap().close();
            }
        };
        let on_error = {
            let outbound = outbound.clone();
            let inbound = inbound.clone();
            move || {
                eprintln!("DEBUG: Inbound stream had error from source.");
                outbound.lock().unwrap().set_error();
                inbound.lock().unwrap().set_error();
            }
        };
        eventloop.add_fd_rule(
            category,
            fd,
            Direction::In,
            callback,
            interest,
            cancel,
            on_error,
        );
    }

    // rule 4: read from the inbound byte stream into stdout
    {
        let output = output.clone();
        let inbound = inbound.clone();
        let outbound = outbound.clone();
        let inbound_shutdown = inbound_shutdown.clone();
        let peer_name = peer_name.to_string();
        let fd = output.clone();
        let callback = {
            let output = output.clone();
            let inbound = inbound.clone();
            let inbound_shutdown = inbound_shutdown.clone();
            let peer_name = peer_name.clone();
            move || {
                let mut inb = inbound.lock().unwrap();
                if inb.bytes_buffered() > 0 {
                    let peeked = inb.peek().to_vec();
                    let written = output.write(&peeked).unwrap_or(0);
                    inb.pop(written as u64);
                }
                if inb.is_finished() {
                    let unclean = inb.has_error();
                    drop(inb);
                    output.close().ok();
                    inbound_shutdown.store(true, Ordering::SeqCst);
                    eprintln!(
                        "DEBUG: Inbound stream from {peer_name} finished{}",
                        if unclean { " uncleanly." } else { "." }
                    );
                }
            }
        };
        let interest = {
            let inbound = inbound.clone();
            let inbound_shutdown = inbound_shutdown.clone();
            move || {
                let inb = inbound.lock().unwrap();
                inb.bytes_buffered() > 0
                    || (inb.is_finished() && !inbound_shutdown.load(Ordering::SeqCst))
            }
        };
        let cancel = {
            let inbound = inbound.clone();
            move || {
                inbound.lock().unwrap().close();
            }
        };
        let on_error = {
            let outbound = outbound.clone();
            let inbound = inbound.clone();
            move || {
                eprintln!("DEBUG: Inbound stream had error from destination.");
                outbound.lock().unwrap().set_error();
                inbound.lock().unwrap().set_error();
            }
        };
        eventloop.add_fd_rule(
            category,
            fd,
            Direction::Out,
            callback,
            interest,
            cancel,
            on_error,
        );
    }

    // loop until completion
    loop {
        if eventloop.wait_next_event(-1) == EventLoopResult::Exit {
            return;
        }
    }
}
