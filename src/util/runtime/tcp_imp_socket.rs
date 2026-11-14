//! A multithreaded wrapper around [`TCPPeer`] that approximates the Unix
//! sockets API. (Port of `util/tcp_imp_socket.{hh,cc}` /
//! `tcp_imp_socket_impl.hh`.)
//!
//! Provided code -- you should not need to modify anything in this module.
//!
//! Design (mirrors the C++): the owner thread interacts with this object
//! like an ordinary stream socket (read/write/eof/shutdown) over one end of
//! a `socketpair`; a second thread ("the TCP thread") runs an [`EventLoop`]
//! that (1) reads datagrams from the network adapter and feeds them to the
//! `TCPPeer`, (2) reads bytes written by the owner and pushes them into the
//! outbound stream, and (3) writes reassembled inbound bytes back to the
//! owner. `connect`/`listen_and_accept` run the handshake on the owner
//! thread (blocking until the connection is established), then spawn the
//! TCP thread.

use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use crate::byte_stream::{Reader as _, Writer as _};
use crate::util::runtime::fd::SharedFd;
use crate::util::runtime::sockets::socket_pair;
use crate::util::tcp_config::{FdAdapterConfig, TCPConfig};
use crate::util::tcp_peer::TCPPeer;
use crate::util::tcp_segment::TCPMessage;

use super::eventloop::{Direction, EventLoop};
use super::os;
use super::timestamp_ms;

/// Milliseconds between TCP ticks.
const TCP_TICK_MS: u64 = 10;

/// The datagram-adapter concept (C++ `TCPDatagramAdapter`): a source and
/// sink of `TCPMessage`s that the TCP thread can poll.
pub trait DatagramAdapter: Send + 'static {
    /// The file descriptor to poll for incoming datagrams.
    fn fd(&mut self) -> SharedFd;
    /// Try to read one incoming TCP message (None if none available).
    fn read(&mut self) -> Option<TCPMessage>;
    /// Write a TCP message to the wire.
    fn write(&mut self, msg: &TCPMessage);
    /// Set listening mode (accept the first SYN as connection setup).
    fn set_listening(&mut self, l: bool);
    /// Inform the adapter that time has passed.
    fn tick(&mut self, ms: u64);
    /// The current connection configuration.
    fn config(&self) -> &FdAdapterConfig;
    /// The current connection configuration (mutable).
    fn config_mut(&mut self) -> &mut FdAdapterConfig;
}

struct Flags {
    outbound_shutdown: bool,
    inbound_shutdown: bool,
    fully_acked: bool,
}

/// Everything owned by the TCP thread.
struct TcpThreadState<A: DatagramAdapter> {
    tcp: Arc<Mutex<Option<TCPPeer>>>,
    adapter: Arc<Mutex<A>>,
    flags: Arc<Mutex<Flags>>,
    eventloop: EventLoop,
    category: usize,       // eventloop category (for diagnostics)
    thread_data: SharedFd, // the owner-facing end (to shut down when done)
    stream: SharedFd,      // this end of the socketpair
    abort: Arc<AtomicBool>,
}

impl<A: DatagramAdapter> TcpThreadState<A> {
    /// Set up the TCPPeer and the event loop.
    ///
    /// There are three events to handle:
    ///
    /// 1. an incoming datagram (given to `TCPPeer::receive`);
    /// 2. outbound bytes written by the local application (read from the
    ///    stream socket and pushed into the outbound byte stream);
    /// 3. inbound bytes reassembled by the Reassembler (written back to the
    ///    local application over the stream socket).
    fn initialize_tcp(&mut self, config: TCPConfig) {
        *self.tcp.lock().unwrap() = Some(TCPPeer::new(config));

        // There are three events to handle:
        //
        // 1) Incoming datagram received (given to TCPPeer::receive).
        // 2) Outbound bytes received from the local application via a
        //    write() call (read from the stream socket and given to the
        //    TCPPeer).
        // 3) Incoming bytes reassembled by the Reassembler (written back to
        //    the local application over the stream socket).

        // rule 1: read from the filtered packet stream into the TCPPeer
        {
            let tcp = self.tcp.clone();
            let adapter = self.adapter.clone();
            let flags = self.flags.clone();
            let thread_data = self.thread_data.clone();
            let fd = adapter.lock().unwrap().fd();
            let callback = {
                let tcp = tcp.clone();
                let adapter = adapter.clone();
                let flags = flags.clone();
                let thread_data = thread_data.clone();
                move || {
                    if let Some(seg) = adapter.lock().unwrap().read() {
                        let transmit = |x: TCPMessage| adapter.lock().unwrap().write(&x);
                        let mut tcp_guard = tcp.lock().unwrap();
                        if let Some(t) = tcp_guard.as_mut() {
                            t.receive(seg, &transmit);
                        }
                    }

                    // debugging output:
                    let should_report = {
                        let fully_acked = flags.lock().unwrap().fully_acked;
                        thread_data.eof()
                            && matches!(tcp.lock().unwrap().as_ref(),
                                        Some(t) if t.sender().sequence_numbers_in_flight() == 0)
                            && !fully_acked
                    };
                    if should_report {
                        flags.lock().unwrap().fully_acked = true;
                        eprintln!(
                            "DEBUG: imp outbound stream to {} has been fully acknowledged.",
                            adapter.lock().unwrap().config().destination
                        );
                    }
                }
            };
            let interest = {
                let tcp = tcp.clone();
                move || matches!(tcp.lock().unwrap().as_ref(), Some(t) if t.active())
            };
            self.eventloop.add_fd_rule(
                self.category,
                fd,
                Direction::In,
                callback,
                interest,
                || {},
                || {},
            );
        }

        // rule 2: read from the stream socket into the outbound byte stream
        {
            let tcp = self.tcp.clone();
            let adapter = self.adapter.clone();
            let flags = self.flags.clone();
            let thread_data = self.thread_data.clone();
            let fd = thread_data.clone();
            let callback = {
                let tcp = tcp.clone();
                let adapter = adapter.clone();
                let flags = flags.clone();
                let thread_data = thread_data.clone();
                move || {
                    let mut data = Vec::new();
                    let capacity = {
                        let mut tcp_guard = tcp.lock().unwrap();
                        match tcp_guard.as_mut() {
                            Some(t) => t.outbound_writer().available_capacity() as usize,
                            None => 0,
                        }
                    };
                    data.resize(capacity, 0);
                    thread_data.read(&mut data).ok();

                    {
                        let mut tcp_guard = tcp.lock().unwrap();
                        if let Some(t) = tcp_guard.as_mut() {
                            t.outbound_writer().push(data);
                        }
                    }

                    if thread_data.eof() {
                        let mut tcp_guard = tcp.lock().unwrap();
                        let in_flight = match tcp_guard.as_mut() {
                            Some(t) => {
                                t.outbound_writer().close();
                                t.sender().sequence_numbers_in_flight()
                            }
                            None => 0,
                        };
                        flags.lock().unwrap().outbound_shutdown = true;
                        eprintln!(
                            "DEBUG: imp outbound stream to {} finished ({} seqno{} still in flight).",
                            adapter.lock().unwrap().config().destination,
                            in_flight,
                            if in_flight == 1 { "" } else { "s" }
                        );
                    }

                    let transmit = |x: TCPMessage| adapter.lock().unwrap().write(&x);
                    let mut tcp_guard = tcp.lock().unwrap();
                    if let Some(t) = tcp_guard.as_mut() {
                        t.push(&transmit);
                    }
                }
            };
            let interest = {
                let tcp = tcp.clone();
                let flags = flags.clone();
                move || {
                    let f = flags.lock().unwrap();
                    matches!(tcp.lock().unwrap().as_ref(), Some(t) if t.active())
                        && !f.outbound_shutdown
                        && matches!(tcp.lock().unwrap().as_ref(),
                                    Some(t) if t.sender().writer().available_capacity() > 0)
                }
            };
            let cancel = {
                let tcp = tcp.clone();
                let flags = flags.clone();
                move || {
                    if let Some(t) = tcp.lock().unwrap().as_mut() {
                        t.outbound_writer().close();
                    }
                    flags.lock().unwrap().outbound_shutdown = true;
                }
            };
            let on_error = {
                let tcp = tcp.clone();
                move || {
                    eprintln!("DEBUG: imp outbound stream had error.");
                    if let Some(t) = tcp.lock().unwrap().as_mut() {
                        t.outbound_writer().set_error();
                    }
                }
            };
            self.eventloop.add_fd_rule(
                self.category,
                fd,
                Direction::In,
                callback,
                interest,
                cancel,
                on_error,
            );
        }

        // rule 3: write the reassembled inbound bytes back to the application
        {
            let tcp = self.tcp.clone();
            let adapter = self.adapter.clone();
            let flags = self.flags.clone();
            let thread_data = self.thread_data.clone();
            let fd = thread_data.clone();
            let callback = {
                let tcp = tcp.clone();
                let adapter = adapter.clone();
                let flags = flags.clone();
                let thread_data = thread_data.clone();
                move || {
                    let mut tcp_guard = tcp.lock().unwrap();
                    if let Some(t) = tcp_guard.as_mut() {
                        let inbound = t.inbound_reader();
                        // write from the inbound stream to the socket,
                        // handling the possibility of a partial write (only
                        // pop what was actually written)
                        if inbound.bytes_buffered() > 0 {
                            let peeked = inbound.peek().to_vec();
                            let bytes_written = thread_data.write(&peeked).unwrap_or(0);
                            inbound.pop(bytes_written as u64);
                        }

                        let finished = inbound.is_finished() || inbound.has_error();
                        if finished {
                            thread_data.shutdown(os::SHUT_WR).ok();
                            flags.lock().unwrap().inbound_shutdown = true;
                            eprintln!(
                                "DEBUG: imp inbound stream from {} finished{}",
                                adapter.lock().unwrap().config().destination,
                                if inbound.has_error() {
                                    " uncleanly."
                                } else {
                                    " cleanly."
                                }
                            );
                        }
                    }
                }
            };
            let interest = {
                let tcp = tcp.clone();
                let flags = flags.clone();
                move || {
                    let f = flags.lock().unwrap();
                    matches!(tcp.lock().unwrap().as_ref(), Some(t) if {
                        let inbound = t.receiver().reassembler().stream();
                        inbound.bytes_buffered() > 0
                            || ((inbound.is_finished() || inbound.has_error())
                                && !f.inbound_shutdown)
                    })
                }
            };
            let on_error = {
                let tcp = tcp.clone();
                move || {
                    eprintln!("DEBUG: imp inbound stream had error.");
                    if let Some(t) = tcp.lock().unwrap().as_mut() {
                        t.inbound_reader().set_error();
                    }
                }
            };
            self.eventloop.add_fd_rule(
                self.category,
                fd,
                Direction::Out,
                callback,
                interest,
                || {},
                on_error,
            );
        }
    }

    /// Process events while `condition` is true.
    fn tcp_loop(&mut self, mut condition: impl FnMut() -> bool) {
        let mut base_time = timestamp_ms();
        while condition() {
            let ret = self.eventloop.wait_next_event(TCP_TICK_MS as i32);
            if ret == super::eventloop::Result::Exit || self.abort.load(Ordering::SeqCst) {
                break;
            }

            let next_time = timestamp_ms();
            let elapsed = next_time - base_time;
            if elapsed > 0 {
                let transmit = |x: TCPMessage| self.adapter.lock().unwrap().write(&x);
                let mut tcp_guard = self.tcp.lock().unwrap();
                if let Some(t) = tcp_guard.as_mut() {
                    if t.active() {
                        t.tick(elapsed, &transmit);
                    }
                }
                drop(tcp_guard);
                self.adapter.lock().unwrap().tick(elapsed);
                base_time = next_time;
            }
        }
    }

    /// Main loop of the TCP thread.
    fn tcp_main(&mut self) {
        self.tcp_loop(|| true);
        let _ = self.stream.shutdown(os::SHUT_RDWR);
        if let Some(t) = self.tcp.lock().unwrap().as_ref() {
            if !t.active() {
                eprintln!(
                    "DEBUG: imp TCP connection finished{}",
                    if t.receiver().reassembler().stream().has_error() {
                        " uncleanly."
                    } else {
                        " cleanly."
                    }
                );
            }
        }
        *self.tcp.lock().unwrap() = None;
    }
}

/// Multithreaded wrapper around [`TCPPeer`] that approximates the Unix
/// sockets API (port of `TCPImpSocket`).
pub struct TCPImpSocket<A: DatagramAdapter> {
    /// Stream socket for reads and writes between the owner and TCP thread.
    stream: SharedFd,
    /// The other end, for the TCP thread (taken by connect/listen_and_accept).
    thread_data: Option<SharedFd>,
    /// The adapter, consumed by `connect`/`listen_and_accept`.
    adapter: Option<A>,
    /// Address of the peer (from the adapter config).
    peer_address: crate::util::socket::Address,
    /// Handle to the TCP thread; `wait_until_closed` joins it.
    join: Option<JoinHandle<()>>,
    /// Flag used by the owner to force the TCP thread to shut down.
    abort: Arc<AtomicBool>,
}

impl<A: DatagramAdapter> TCPImpSocket<A> {
    /// Construct from the datagram interface that the TCP thread will use.
    pub fn new(datagram_interface: A) -> io::Result<TCPImpSocket<A>> {
        let (owner, thread_data) = socket_pair()?;
        Ok(TCPImpSocket {
            stream: owner.shared_fd(),
            thread_data: Some(thread_data.shared_fd()),
            adapter: Some(datagram_interface),
            peer_address: crate::util::socket::Address::from_ipv4_numeric(0),
            join: None,
            abort: Arc::new(AtomicBool::new(false)),
        })
    }

    /// The address of the peer.
    pub fn peer_address(&self) -> crate::util::socket::Address {
        self.peer_address.clone()
    }

    /// Access the datagram adapter before the connection is established
    /// (after connect/listen_and_accept the adapter belongs to the TCP
    /// thread and this returns None).
    pub fn adapter_mut(&mut self) -> Option<&mut A> {
        self.adapter.as_mut()
    }

    /// Connect using the specified configurations; blocks until the
    /// connection is established or fails.
    pub fn connect(&mut self, c_tcp: TCPConfig, c_ad: FdAdapterConfig) -> io::Result<()> {
        let adapter = self
            .adapter
            .take()
            .ok_or_else(|| io::Error::other("connect() with TCP already initialized"))?;

        self.peer_address = c_ad.destination.clone();
        self.spawn_tcp_thread(adapter, c_tcp, c_ad, false)
    }

    /// Listen and accept using the specified configurations; blocks until a
    /// connection is established or fails.
    pub fn listen_and_accept(&mut self, c_tcp: TCPConfig, c_ad: FdAdapterConfig) -> io::Result<()> {
        let adapter = self
            .adapter
            .take()
            .ok_or_else(|| io::Error::other("listen_and_accept() with TCP already initialized"))?;

        self.peer_address = c_ad.destination.clone();
        self.spawn_tcp_thread(adapter, c_tcp, c_ad, true)
    }

    fn spawn_tcp_thread(
        &mut self,
        adapter: A,
        c_tcp: TCPConfig,
        c_ad: FdAdapterConfig,
        listen: bool,
    ) -> io::Result<()> {
        let thread_data = self
            .thread_data
            .take()
            .ok_or_else(|| io::Error::other("socket already connected"))?;
        let _ = thread_data.set_blocking(false);

        let mut adapter = adapter;
        *adapter.config_mut() = c_ad.clone();

        let tcp = Arc::new(Mutex::new(None::<TCPPeer>));
        let adapter = Arc::new(Mutex::new(adapter));
        let flags = Arc::new(Mutex::new(Flags {
            outbound_shutdown: false,
            inbound_shutdown: false,
            fully_acked: false,
        }));
        let abort = self.abort.clone();
        let stream = self.stream.clone();

        let mut eventloop = EventLoop::new();
        let category = eventloop.add_category("TCP thread");
        let mut state = TcpThreadState {
            tcp: tcp.clone(),
            adapter: adapter.clone(),
            flags: flags.clone(),
            eventloop,
            category,
            thread_data: thread_data.clone(),
            stream,
            abort: abort.clone(),
        };
        state.initialize_tcp(c_tcp);

        let transmit = |x: TCPMessage| adapter.lock().unwrap().write(&x);

        if listen {
            adapter.lock().unwrap().set_listening(true);
            eprintln!("DEBUG: imp listening for incoming connection...");
            state.tcp_loop(|| {
                matches!(tcp.lock().unwrap().as_ref(), Some(t) if !t.has_ackno() || t.sender().sequence_numbers_in_flight() > 0)
            });
            eprintln!(
                "DEBUG: imp new connection from {}.",
                adapter.lock().unwrap().config().destination
            );
        } else {
            eprintln!(
                "DEBUG: imp connecting to {}...",
                adapter.lock().unwrap().config().destination
            );

            // push the SYN
            if let Some(t) = tcp.lock().unwrap().as_mut() {
                t.push(&transmit);
            }

            let in_flight = matches!(tcp.lock().unwrap().as_ref(),
                                     Some(t) if t.sender().sequence_numbers_in_flight() == 1);
            if !in_flight {
                return Err(io::Error::other(
                    "after connect(), expected sequence_numbers_in_flight() == 1",
                ));
            }

            // loop until the SYN is acked
            state.tcp_loop(|| {
                matches!(tcp.lock().unwrap().as_ref(), Some(t) if t.sender().sequence_numbers_in_flight() == 1)
            });

            let had_error = matches!(tcp.lock().unwrap().as_ref(),
                                     Some(t) if t.receiver().reassembler().stream().has_error());
            if had_error {
                eprintln!(
                    "DEBUG: imp error on connecting to {}.",
                    adapter.lock().unwrap().config().destination
                );
            } else {
                eprintln!(
                    "DEBUG: imp successfully connected to {}.",
                    adapter.lock().unwrap().config().destination
                );
            }
        }

        self.join = Some(std::thread::spawn(move || {
            state.tcp_main();
        }));
        Ok(())
    }

    /// Close the socket and wait for the TCP thread to finish.
    ///
    /// Calling this is only advisable if the socket has reached EOF, or it
    /// may wait forever for the remote peer to close the TCP connection.
    pub fn wait_until_closed(&mut self) {
        let _ = self.shutdown(os::SHUT_RDWR);
        if let Some(join) = self.join.take() {
            eprintln!("DEBUG: imp waiting for clean shutdown... ");
            let _ = join.join();
            eprintln!("done.");
        }
    }

    /// Read from the connection into `buffer` (one `read(2)` worth of data).
    pub fn read(&self, buffer: &mut Vec<u8>) -> io::Result<()> {
        self.stream.read(buffer)
    }

    /// Write *from* a buffer; returns bytes actually written.
    pub fn write(&self, buffer: &[u8]) -> io::Result<usize> {
        self.stream.write(buffer)
    }

    /// Write a buffer completely.
    pub fn write_all(&self, buffer: &[u8]) -> io::Result<()> {
        self.stream.write_all(buffer)
    }

    /// Has the connection reached EOF (the peer closed its side)?
    pub fn eof(&self) -> bool {
        self.stream.eof()
    }

    /// Shut down part of the connection (`SHUT_WR`, etc.).
    pub fn shutdown(&self, how: i32) -> io::Result<()> {
        self.stream.shutdown(how)
    }

    /// Shut down writing (SHUT_WR): signals EOF to the peer's TCP stack.
    pub fn shutdown_write(&self) -> io::Result<()> {
        self.shutdown(os::SHUT_WR)
    }

    /// Set blocking (true) or non-blocking (false) status.
    pub fn set_blocking(&self, blocking: bool) -> io::Result<()> {
        self.stream.set_blocking(blocking)
    }

    /// The underlying file descriptor (the application-facing stream).
    pub fn fd_num(&self) -> i32 {
        self.stream.fd_num()
    }

    /// The application-facing stream descriptor (with the shared EOF and
    /// read/write counters the event loop uses).
    pub fn shared_fd(&self) -> SharedFd {
        self.stream.clone()
    }
}

impl<A: DatagramAdapter> Drop for TCPImpSocket<A> {
    fn drop(&mut self) {
        if let Some(join) = self.join.take() {
            eprintln!("Warning: unclean shutdown of TCPImpSocket");
            // force the other side to exit
            self.abort.store(true, Ordering::SeqCst);
            let _ = join.join();
        }
    }
}

/// Helper that makes a TCP-over-IPv4-over-TUN socket behave more like a
/// kernel TCP socket (port of `CS144TCPSocket`): connects over the TUN
/// device "tun144" from address 169.254.144.9.
pub struct CS144TCPSocket {
    inner: TCPImpSocket<TCPOverIPv4OverTunFdAdapter>,
}

use super::tcp_over_ip::TCPOverIPv4OverTunFdAdapter;
use super::tun::TunFd;

impl CS144TCPSocket {
    /// Construct a socket over the TUN device "tun144".
    pub fn new() -> io::Result<CS144TCPSocket> {
        let tun = TunFd::new("tun144", true)?;
        Ok(CS144TCPSocket {
            inner: TCPImpSocket::new(TCPOverIPv4OverTunFdAdapter::new(tun))?,
        })
    }

    /// Connect to the given address (the TUN's peer).
    pub fn connect(&mut self, address: &crate::util::socket::Address) -> io::Result<()> {
        let mut tcp_config = TCPConfig::default();
        tcp_config.rt_timeout = 100;

        let mut multiplexer_config = FdAdapterConfig::default();
        let mut rd = crate::util::random::get_random_engine();
        multiplexer_config.source = crate::util::socket::Address::from_ipv4_numeric(
            crate::util::socket::Address::from_ip_port("169.254.144.9", 0)?.ipv4_numeric(),
        )
        .with_port(rd.next() as u16);
        multiplexer_config.destination = address.clone();

        self.inner.connect(tcp_config, multiplexer_config)
    }
}

impl CS144TCPSocket {
    pub fn wait_until_closed(&mut self) {
        self.inner.wait_until_closed()
    }
    pub fn read(&self, buffer: &mut Vec<u8>) -> io::Result<()> {
        self.inner.read(buffer)
    }
    pub fn write(&self, buffer: &[u8]) -> io::Result<usize> {
        self.inner.write(buffer)
    }
    pub fn write_all(&self, buffer: &[u8]) -> io::Result<()> {
        self.inner.write_all(buffer)
    }
    pub fn eof(&self) -> bool {
        self.inner.eof()
    }
    pub fn shutdown(&self, how: i32) -> io::Result<()> {
        self.inner.shutdown(how)
    }
    pub fn shutdown_write(&self) -> io::Result<()> {
        self.inner.shutdown_write()
    }
    pub fn set_blocking(&self, blocking: bool) -> io::Result<()> {
        self.inner.set_blocking(blocking)
    }
    pub fn fd_num(&self) -> i32 {
        self.inner.fd_num()
    }
    pub fn shared_fd(&self) -> SharedFd {
        self.inner.shared_fd()
    }
    pub fn peer_address(&self) -> crate::util::socket::Address {
        self.inner.peer_address()
    }
}
