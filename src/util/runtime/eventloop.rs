//! Waits for events on file descriptors and executes corresponding
//! callbacks. (Port of `util/eventloop.{hh,cc}`.)
//!
//! Provided code -- you should not need to modify anything in this module.
//!
//! Rust notes: rules own `FnMut` callbacks that capture their state through
//! `Arc<Mutex<...>>` handles (the C++ closures capture by reference). The
//! fd rules hold a [`SharedFd`] clone, whose read/write counters drive the
//! busy-wait detection just like the C++ `FileDescriptor` counters do.

use super::fd::SharedFd;
use super::os;
use std::io;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

/// Indicates interest in reading (`In`) or writing (`Out`) a polled fd.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Callback will be triggered when the fd is readable.
    In,
    /// Callback will be triggered when the fd is writable.
    Out,
}

/// Returned by each call to [`EventLoop::wait_next_event`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Result {
    /// At least one rule was triggered.
    Success,
    /// No rules were triggered before timeout.
    Timeout,
    /// All rules have been canceled or were uninterested; make no further
    /// calls to `wait_next_event`.
    Exit,
}

type Callback = Box<dyn FnMut() + Send>;
type Interest = Box<dyn Fn() -> bool + Send>;

struct FdRule {
    category: usize,
    fd: SharedFd,
    direction: Direction,
    callback: Callback,
    interest: Interest,
    cancel: Callback,
    error: Callback,
    cancel_flag: Arc<AtomicBool>,
}

struct NonFdRule {
    category: usize,
    callback: Callback,
    interest: Interest,
    cancel_flag: Arc<AtomicBool>,
}

/// A handle that can cancel the rule it was returned from.
#[derive(Clone)]
pub struct RuleHandle {
    cancel_flag: Arc<AtomicBool>,
}

impl RuleHandle {
    pub fn cancel(&self) {
        self.cancel_flag
            .store(true, std::sync::atomic::Ordering::SeqCst);
    }
}

fn new_handle() -> (RuleHandle, Arc<AtomicBool>) {
    let flag = Arc::new(AtomicBool::new(false));
    (
        RuleHandle {
            cancel_flag: flag.clone(),
        },
        flag,
    )
}

/// Waits for events on file descriptors and executes corresponding callbacks.
#[derive(Default)]
pub struct EventLoop {
    categories: Vec<String>,
    fd_rules: Vec<FdRule>,
    non_fd_rules: Vec<NonFdRule>,
}

impl EventLoop {
    pub fn new() -> EventLoop {
        EventLoop::default()
    }

    /// Register a rule category (used in diagnostics), returning its id.
    pub fn add_category(&mut self, name: &str) -> usize {
        self.categories.push(name.to_string());
        self.categories.len() - 1
    }

    #[allow(dead_code)]
    fn category_name(&self, id: usize) -> &str {
        self.categories
            .get(id)
            .map(|s| s.as_str())
            .unwrap_or("unknown category")
    }

    /// Add a rule tied to a file descriptor.
    #[allow(clippy::too_many_arguments)]
    pub fn add_fd_rule(
        &mut self,
        category: usize,
        fd: SharedFd,
        direction: Direction,
        callback: impl FnMut() + Send + 'static,
        interest: impl Fn() -> bool + Send + 'static,
        cancel: impl FnMut() + Send + 'static,
        error: impl FnMut() + Send + 'static,
    ) -> RuleHandle {
        assert!(category < self.categories.len(), "bad category_id");
        let (handle, flag) = new_handle();
        self.fd_rules.push(FdRule {
            category,
            fd,
            direction,
            callback: Box::new(callback),
            interest: Box::new(interest),
            cancel: Box::new(cancel),
            error: Box::new(error),
            cancel_flag: flag,
        });
        handle
    }

    /// Add a rule that is not tied to a file descriptor (e.g. periodic work).
    pub fn add_non_fd_rule(
        &mut self,
        category: usize,
        callback: impl FnMut() + Send + 'static,
        interest: impl Fn() -> bool + Send + 'static,
    ) -> RuleHandle {
        assert!(category < self.categories.len(), "bad category_id");
        let (handle, flag) = new_handle();
        self.non_fd_rules.push(NonFdRule {
            category,
            callback: Box::new(callback),
            interest: Box::new(interest),
            cancel_flag: flag,
        });
        handle
    }

    /// Calls [`poll(2)`] and then executes the callback for each ready fd.
    ///
    /// [`poll(2)`]: https://man7.org/linux/man-pages/man2/poll.2.html
    pub fn wait_next_event(&mut self, timeout_ms: i32) -> Result {
        // first, handle the non-file-descriptor-related rules
        {
            // remove rules that were cancelled since the last iteration
            self.non_fd_rules
                .retain(|r| !r.cancel_flag.load(std::sync::atomic::Ordering::SeqCst));

            let categories = self.categories.clone();
            let category_name = |id: usize| -> String {
                categories
                    .get(id)
                    .cloned()
                    .unwrap_or_else(|| "unknown category".to_string())
            };
            for rule in &mut self.non_fd_rules {
                let mut rule_fired = false;
                let mut iterations = 0u8;
                while (rule.interest)() {
                    iterations += 1;
                    if iterations > 128 {
                        panic!(
                            "EventLoop: busy wait detected: rule \"{}\" is still interested after \
                             {iterations} iterations",
                            category_name(rule.category)
                        );
                    }
                    rule_fired = true;
                    (rule.callback)();
                }
                if rule_fired {
                    return Result::Success; // only serve one rule on each iteration
                }
            }
        }

        // now the file-descriptor-related rules. poll any "interested" fds
        let mut pollfds: Vec<os::pollfd> = Vec::with_capacity(self.fd_rules.len());
        let mut something_to_poll = false;

        // first pass: drop cancelled / eof / closed rules
        self.fd_rules.retain_mut(|rule| {
            if rule.cancel_flag.load(std::sync::atomic::Ordering::SeqCst) {
                // if the rule was cancelled externally, no need to call its
                // cancellation callback
                return false;
            }
            if rule.direction == Direction::In && rule.fd.eof() {
                // no more reading on this rule, it's reached eof
                (rule.cancel)();
                return false;
            }
            if rule.fd.closed() {
                (rule.cancel)();
                return false;
            }
            true
        });

        for rule in &mut self.fd_rules {
            if (rule.interest)() {
                pollfds.push(os::pollfd {
                    fd: rule.fd.fd_num(),
                    events: if rule.direction == Direction::In {
                        os::POLLIN
                    } else {
                        os::POLLOUT
                    },
                    revents: 0,
                });
                something_to_poll = true;
            } else {
                pollfds.push(os::pollfd {
                    fd: rule.fd.fd_num(),
                    events: 0,
                    revents: 0,
                }); // placeholder --- we still want errors
            }
        }

        // quit if there is nothing left to poll
        if !something_to_poll {
            return Result::Exit;
        }

        // call poll -- wait until one of the fds satisfies one of the rules
        let poll_result =
            unsafe { os::poll(pollfds.as_mut_ptr(), pollfds.len() as u64, timeout_ms) };
        if poll_result < 0 {
            let err = io::Error::last_os_error();
            if err.kind() == io::ErrorKind::Interrupted {
                return Result::Success;
            }
            panic!("EventLoop: poll failed: {err}");
        }
        if poll_result == 0 {
            return Result::Timeout;
        }

        // go through the poll results
        let categories = self.categories.clone();
        let category_name = |id: usize| -> String {
            categories
                .get(id)
                .cloned()
                .unwrap_or_else(|| "unknown category".to_string())
        };
        for (idx, rule) in self.fd_rules.iter_mut().enumerate() {
            let this_pollfd = pollfds[idx];

            let poll_error = this_pollfd.revents & (os::POLLERR | os::POLLNVAL) != 0;
            if poll_error {
                // see if fd is a socket, and print the pending socket error
                let mut socket_error: i32 = 0;
                let mut optlen: os::socklen_t = 4;
                let ret = unsafe {
                    os::getsockopt(
                        rule.fd.fd_num(),
                        os::SOL_SOCKET,
                        os::SO_ERROR,
                        &mut socket_error,
                        &mut optlen,
                    )
                };
                if ret == -1 {
                    eprintln!(
                        "error on polled file descriptor for rule \"{}\"",
                        category_name(rule.category)
                    );
                } else if socket_error != 0 {
                    eprintln!(
                        "error on polled socket for rule \"{}\": {}",
                        category_name(rule.category),
                        io::Error::from_raw_os_error(socket_error)
                    );
                }

                (rule.error)();
                (rule.cancel)();
                rule.cancel_flag
                    .store(true, std::sync::atomic::Ordering::SeqCst);
                continue;
            }

            let poll_ready = this_pollfd.revents & this_pollfd.events != 0;
            let poll_hup = this_pollfd.revents & os::POLLHUP != 0;
            if poll_hup
                && ((this_pollfd.events != 0 && !poll_ready) || rule.direction == Direction::Out)
            {
                // if we asked for the status, and the _only_ condition was a
                // hangup, this fd is defunct: no more will ever be readable /
                // it will not be writable again. additionally, consider fd
                // defunct if the rule will only query for Direction::Out
                (rule.cancel)();
                rule.cancel_flag
                    .store(true, std::sync::atomic::Ordering::SeqCst);
                continue;
            }

            if poll_ready {
                // we only want to call callback if revents includes the event
                // we asked for
                let count_before = match rule.direction {
                    Direction::In => rule.fd.read_count(),
                    Direction::Out => rule.fd.write_count(),
                };
                (rule.callback)();

                let count_after = match rule.direction {
                    Direction::In => rule.fd.read_count(),
                    Direction::Out => rule.fd.write_count(),
                };
                if count_before == count_after && !rule.fd.closed() && (rule.interest)() {
                    panic!(
                        "EventLoop: busy wait detected: rule \"{}\" did not read/write fd and is \
                         still interested",
                        category_name(rule.category)
                    );
                }

                return Result::Success; // only serve one rule on each iteration
            }
        }

        // remove rules cancelled during this pass
        self.fd_rules
            .retain(|r| !r.cancel_flag.load(std::sync::atomic::Ordering::SeqCst));
        Result::Success
    }
}
