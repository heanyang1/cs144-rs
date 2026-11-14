//! A reference-counted, pollable file descriptor with the semantics of the
//! C++ skeleton's `FileDescriptor`: EOF tracking, read/write counters (used
//! by the event loop to detect busy-waiting), and blocking/non-blocking
//! modes. (Port of `util/file_descriptor.{hh,cc}`, distilled to the parts
//! the checkpoint-7 runtime needs.)

use std::io;
use std::os::unix::io::RawFd;
use std::sync::{Arc, Mutex};

use super::os;

const READ_BUFFER_SIZE: usize = 65536;

#[derive(Default)]
struct Internal {
    eof: bool,
    closed: bool,
    non_blocking: bool,
    read_count: u64,
    write_count: u64,
}

/// A cloneable handle to a file descriptor.
///
/// Clones share the same underlying descriptor and state (like the C++
/// `FileDescriptor`'s reference-counted `FDWrapper`). The descriptor is
/// *not* closed automatically on drop -- call [`SharedFd::close`]
/// explicitly (the demo applications run until process exit anyway).
#[derive(Clone)]
pub struct SharedFd {
    fd: RawFd,
    internal: Arc<Mutex<Internal>>,
}

impl SharedFd {
    /// Adopt an existing (owned) file descriptor number.
    pub fn from_raw_fd(fd: RawFd) -> SharedFd {
        SharedFd {
            fd,
            internal: Arc::new(Mutex::new(Internal::default())),
        }
    }

    /// The underlying descriptor number.
    pub fn fd_num(&self) -> RawFd {
        self.fd
    }

    /// Has this file descriptor reached EOF?
    pub fn eof(&self) -> bool {
        self.internal.lock().unwrap().eof
    }

    /// Has this file descriptor been closed?
    pub fn closed(&self) -> bool {
        self.internal.lock().unwrap().closed
    }

    /// Number of `read`s so far.
    pub fn read_count(&self) -> u64 {
        self.internal.lock().unwrap().read_count
    }

    /// Number of `write`s so far.
    pub fn write_count(&self) -> u64 {
        self.internal.lock().unwrap().write_count
    }

    /// Set blocking (true) or non-blocking (false) status.
    pub fn set_blocking(&self, blocking: bool) -> io::Result<()> {
        let flags = unsafe { os::fcntl(self.fd, os::F_GETFL) };
        if flags < 0 {
            return Err(io::Error::last_os_error());
        }
        let new_flags = if blocking {
            flags & !os::O_NONBLOCK
        } else {
            flags | os::O_NONBLOCK
        };
        if unsafe { os::fcntl(self.fd, os::F_SETFL, new_flags) } < 0 {
            return Err(io::Error::last_os_error());
        }
        self.internal.lock().unwrap().non_blocking = !blocking;
        Ok(())
    }

    /// Read from the file descriptor into `buffer`, overwriting its
    /// contents with whatever was read (if `buffer` is empty, up to 64 KiB
    /// is read). Appends nothing: after the call, `buffer` holds exactly
    /// the bytes returned by one `read(2)`. On a non-blocking descriptor
    /// with nothing available, `buffer` is left empty.
    pub fn read(&self, buffer: &mut Vec<u8>) -> io::Result<()> {
        let orig_len = buffer.len();
        let want = if orig_len == 0 { READ_BUFFER_SIZE } else { orig_len };
        let mut tmp = vec![0u8; want];

        let bytes_read = unsafe { os::read(self.fd, tmp.as_mut_ptr(), want) };
        if bytes_read < 0 {
            let err = io::Error::last_os_error();
            if self.internal.lock().unwrap().non_blocking && os::is_would_block(&err) {
                buffer.clear();
                return Ok(()); // nothing available right now (EAGAIN)
            }
            return Err(err);
        }
        // (C++ registers the read only if the system call didn't throw)
        let bytes_read = bytes_read as usize;
        {
            let mut internal = self.internal.lock().unwrap();
            internal.read_count += 1;
            if bytes_read == 0 {
                internal.eof = true;
            }
        }

        tmp.truncate(bytes_read);
        *buffer = tmp;
        Ok(())
    }

    /// Write *from* a buffer; returns the number of bytes actually written
    /// (0 on a non-blocking descriptor that isn't ready).
    pub fn write(&self, buffer: &[u8]) -> io::Result<usize> {
        let bytes_written =
            unsafe { os::write(self.fd, buffer.as_ptr(), buffer.len()) };
        if bytes_written < 0 {
            let err = io::Error::last_os_error();
            if self.internal.lock().unwrap().non_blocking && os::is_would_block(&err) {
                return Ok(0);
            }
            return Err(err);
        }
        self.internal.lock().unwrap().write_count += 1;
        Ok(bytes_written as usize)
    }

    /// Write a buffer completely (requires a blocking descriptor).
    pub fn write_all(&self, mut buffer: &[u8]) -> io::Result<()> {
        while !buffer.is_empty() {
            let n = self.write(buffer)?;
            if n == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::WriteZero,
                    "write returned 0",
                ));
            }
            buffer = &buffer[n..];
        }
        Ok(())
    }

    /// Shut down part of a full-duplex connection (`SHUT_RD`/`SHUT_WR`/`SHUT_RDWR`).
    pub fn shutdown(&self, how: i32) -> io::Result<()> {
        if unsafe { os::shutdown(self.fd, how) } < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    /// Close the underlying descriptor.
    pub fn close(&self) -> io::Result<()> {
        self.internal.lock().unwrap().closed = true;
        if unsafe { os::close(self.fd) } < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}
