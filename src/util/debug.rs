//! The `debug!` macro can be called from anywhere and tries to print
//! debugging information in the most convenient place.
//!
//! If running a test, debug outputs are associated with each test step and
//! printed as part of the "unsuccessful test" output. Otherwise, debug
//! outputs go to stderr.
//!
//! Like the C++ original (whose `debug()` is disabled by `NDEBUG`), debug
//! messages are compiled out of optimized (`cargo test --release`) builds.

use std::cell::{Cell, RefCell};

thread_local! {
    static COLLECTING: Cell<bool> = Cell::new(false);
    static BUFFER: RefCell<Vec<String>> = RefCell::new(Vec::new());
}

/// Do not call directly; use the `debug!` macro.
pub fn debug_str(message: &str) {
    if COLLECTING.with(Cell::get) {
        BUFFER.with(|buf| buf.borrow_mut().push(message.to_string()));
    } else {
        eprintln!("DEBUG: {message}");
    }
}

// ---------------------------------------------------------------------------
// The following functions are the port of the C++ `set_debug_handler()` /
// `reset_debug_handler()`; the test harness (`tests/common`) uses them to
// associate debug output with each test step. Application code never calls
// these directly.
// ---------------------------------------------------------------------------

/// Start collecting `debug!` output for the current test step.
pub fn start_collecting() {
    COLLECTING.with(|c| c.set(true));
}

/// Stop collecting `debug!` output; it goes to stderr again.
pub fn stop_collecting() {
    COLLECTING.with(|c| c.set(false));
    BUFFER.with(|buf| buf.borrow_mut().clear());
}

/// Take all `debug!` output collected so far.
pub fn take_debug_output() -> Vec<String> {
    BUFFER.with(|buf| std::mem::take(&mut *buf.borrow_mut()))
}

/// The `debug!` macro: `debug!("... {}", args...)` works like `format!`.
#[macro_export]
macro_rules! debug {
    ($($arg:tt)*) => {{
        #[cfg(debug_assertions)]
        $crate::util::debug::debug_str(&format!($($arg)*));
        #[cfg(not(debug_assertions))]
        {
            // Compiled out in release builds (like NDEBUG in C++), but still
            // type-check the format string so its arguments don't appear unused.
            let _ = || { format!($($arg)*); };
        }
    }};
}
