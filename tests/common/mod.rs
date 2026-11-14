//! Port of `tests/common.{hh,cc}`: the shared test harness, printer, and
//! per-step timeout used by all the CS144 tests.
//!
//! A test is built out of *steps*: actions (in blue) that operate on the
//! object under test, and expectations (in green) that check it. If a step
//! fails, the harness prints a diagnostic listing every step executed so
//! far (with any `debug!` output each step produced) and then fails the
//! test -- just like the C++ harness.

#![allow(dead_code)]
#![allow(unused_imports)]

use std::any::Any;
use std::collections::HashMap;
use std::io::{stderr, IsTerminal, Write};
use std::panic::{self, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::thread::ThreadId;
use std::time::{Duration, Instant};

pub use imp::util::helpers::pretty_print;
use imp::wrapping_integers::Wrap32;

// ANSI colors (the C++ `Printer` constants).
pub const RED: i32 = 31;
pub const GREEN: i32 = 32;
pub const BLUE: i32 = 34;
pub const DEF: i32 = 39;
pub const FAINT: i32 = 2;
pub const ITALIC: i32 = 3;

// ---------------------------------------------------------------------------
// Failures
// ---------------------------------------------------------------------------

/// The C++ `ExpectationViolation`.
pub struct ExpectationViolation(pub String);

/// The C++ `TestException`.
pub struct TestException(pub String);

/// Why a test step failed. This only affects the label in the diagnostic.
pub enum TestFailure {
    /// An unmet expectation (from `ExpectationViolation`).
    Expectation(String),
    /// Any other failure (from `TestException`).
    Failure(String),
}

impl From<ExpectationViolation> for TestFailure {
    fn from(e: ExpectationViolation) -> TestFailure {
        TestFailure::Expectation(e.0)
    }
}

impl From<TestException> for TestFailure {
    fn from(e: TestException) -> TestFailure {
        TestFailure::Failure(e.0)
    }
}

/// Raise an "unmet expectation" failure.
pub fn expectation(msg: impl Into<String>) -> TestFailure {
    TestFailure::Expectation(msg.into())
}

/// Raise a "test failure".
pub fn test_failure(msg: impl Into<String>) -> TestFailure {
    TestFailure::Failure(msg.into())
}

// ---------------------------------------------------------------------------
// Steps
// ---------------------------------------------------------------------------

/// One step of a test: an action on the object under test, or an expectation
/// about it. (Port of the C++ `TestStep<T>` class hierarchy.)
pub trait TestStep<T> {
    /// Which interface the step concerns, e.g. "Writer", "Reader",
    /// "ByteStream".
    fn obj(&self) -> &'static str;

    /// The full text shown in the diagnostic trace, e.g.
    /// "Writer action: close".
    fn text(&self) -> String;

    fn color(&self) -> i32;

    fn execute(&self, obj: &mut T) -> Result<(), TestFailure>;
}

// ---------------------------------------------------------------------------
// Printer (port of `Printer`)
// ---------------------------------------------------------------------------

/// One step's entry in the diagnostic trace.
pub struct DisplayStep {
    pub text: String,
    pub color: i32,
    pub debug_output: Vec<String>,
}

/// Formats test diagnostics to stderr (with color when attached to a
/// terminal).
pub struct Printer {
    is_terminal: bool,
}

impl Printer {
    pub fn new() -> Printer {
        Printer {
            is_terminal: stderr().is_terminal() || std::env::var_os("MAKE_TERMOUT").is_some(),
        }
    }

    pub fn with_color(&self, color: i32, text: &str) -> String {
        if self.is_terminal {
            format!("\x1b[1;{color}m{text}\x1b[m")
        } else {
            text.to_string()
        }
    }

    fn print_debug_messages(&self, out: &mut impl Write, step: &DisplayStep) {
        let mut debug_id = b'a';
        let mut repeat_count: usize = 1;
        for msg in &step.debug_output {
            if debug_id == b'a' && repeat_count == 1 {
                let _ = write!(
                    out,
                    "{}",
                    self.with_color(
                        ITALIC,
                        &self.with_color(
                            FAINT,
                            &self.with_color(step.color, "    \t  with debug output: ")
                        )
                    )
                );
            } else {
                let _ = write!(out, "    \t                     ");
            }
            let mut line = String::new();
            if step.debug_output.len() > 1 {
                line.push_str(&(debug_id as char).to_string().repeat(repeat_count));
                line.push_str(") ");
            }
            line.push('\u{201C}');
            line.push_str(msg);
            line.push('\u{201D}');
            line.push('\n');
            let _ = write!(
                out,
                "{}",
                self.with_color(ITALIC, &self.with_color(FAINT, &line))
            );
            debug_id += 1;
            if debug_id == b'{' {
                debug_id = b'A';
            } else if debug_id == b'[' {
                debug_id = b'a';
                repeat_count += 1;
            }
        }
    }

    pub fn diagnostic(
        &self,
        test_name: &str,
        steps_executed: &[DisplayStep],
        failing_step: &DisplayStep,
        exception_type: &str,
        exception_message: &str,
    ) {
        let mut out = stderr();
        let _ = writeln!(
            out,
            "\nThe test {} failed after these steps:\n",
            self.with_color(DEF, &format!("\"{test_name}\""))
        );
        for (step_num, step) in steps_executed.iter().enumerate() {
            let _ = writeln!(
                out,
                "  {step_num}.\t{}",
                self.with_color(step.color, &step.text)
            );
            self.print_debug_messages(&mut out, step);
        }
        let _ = writeln!(
            out,
            "{}",
            self.with_color(
                RED,
                &format!("  ***** Unsuccessful {} *****", failing_step.text)
            )
        );
        self.print_debug_messages(&mut out, failing_step);
        let _ = writeln!(out);
        let _ = writeln!(
            out,
            "{}: {}",
            self.with_color(RED, exception_type),
            self.with_color(DEF, exception_message)
        );
    }
}

impl Default for Printer {
    fn default() -> Self {
        Self::new()
    }
}

/// `to_string(const TCPSenderMessage&)` from the C++ tests/common.cc.
pub fn sender_message_to_string(msg: &imp::util::tcp_messages::TCPSenderMessage) -> String {
    let mut out = String::from("(");
    out.push_str(&format!("seqno={}", msg.seqno.raw_value()));
    if msg.SYN {
        out.push_str(" +SYN");
    }
    if !msg.payload.is_empty() {
        out.push_str(&format!(" payload=\"{}\"", pretty_print(&msg.payload)));
    }
    if msg.FIN {
        out.push_str(" +FIN");
    }
    if msg.RST {
        out.push_str(" +RST");
    }
    out.push(')');
    out
}

// ---------------------------------------------------------------------------
// Timeout (port of the C++ `Timeout`: any single step taking more than 2
// seconds is likely an infinite loop in student code, so kill the process).
// ---------------------------------------------------------------------------

struct ActiveStep {
    test_name: String,
    step: String,
    start: Instant,
}

fn active_steps() -> &'static Mutex<HashMap<ThreadId, ActiveStep>> {
    static ACTIVE: OnceLock<Mutex<HashMap<ThreadId, ActiveStep>>> = OnceLock::new();
    ACTIVE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Port of the C++ `Timeout`: kills the test process if any single step
/// takes more than 2 seconds of CPU time (a likely infinite loop).
pub struct Timeout;

impl Timeout {
    pub fn new() -> Timeout {
        static STARTED: AtomicBool = AtomicBool::new(false);
        if !STARTED.swap(true, Ordering::SeqCst) {
            std::thread::spawn(|| loop {
                std::thread::sleep(Duration::from_millis(100));
                let now = Instant::now();
                let stuck = active_steps()
                    .lock()
                    .unwrap()
                    .values()
                    .find(|a| now.duration_since(a.start) > Duration::from_secs(2))
                    .map(|a| (a.test_name.clone(), a.step.clone()));
                if let Some((test_name, step)) = stuck {
                    eprintln!();
                    eprintln!("Timeout: the test step exceeded the 2-second limit (likely an infinite loop):");
                    eprintln!("  test \"{test_name}\" stuck in step \"{step}\"");
                    eprintln!();
                    std::process::exit(101);
                }
            });
        }
        Timeout
    }
}

struct StepGuard {
    thread_id: ThreadId,
}

impl StepGuard {
    fn new(test_name: &str, step: &str) -> StepGuard {
        let thread_id = std::thread::current().id();
        active_steps().lock().unwrap().insert(
            thread_id,
            ActiveStep {
                test_name: test_name.to_string(),
                step: step.to_string(),
                start: Instant::now(),
            },
        );
        StepGuard { thread_id }
    }
}

impl Drop for StepGuard {
    fn drop(&mut self) {
        active_steps().lock().unwrap().remove(&self.thread_id);
    }
}

// ---------------------------------------------------------------------------
// test_should_be (port of tests/test_should_be.hh + conversions.hh)
// ---------------------------------------------------------------------------

/// How to print a value in `test_should_be` diagnostics (port of the C++
/// `to_string` overloads in conversions.hh).
pub trait TestDisplay: PartialEq {
    fn test_display(&self) -> String;

    /// The "Difference:" line (human_compare in C++).
    fn test_difference(&self, _expected: &Self) -> String {
        String::new()
    }
}

impl TestDisplay for bool {
    fn test_display(&self) -> String {
        if *self {
            "true".to_string()
        } else {
            "false".to_string()
        }
    }
}

macro_rules! test_display_for_int {
    ($($t:ty),*) => {$(
        impl TestDisplay for $t {
            fn test_display(&self) -> String { self.to_string() }
        }
    )*};
}
test_display_for_int!(u8, u16, u32, u64, usize);

impl TestDisplay for Wrap32 {
    fn test_display(&self) -> String {
        format!("Wrap32<{}>", self.raw_value())
    }

    fn test_difference(&self, expected: &Wrap32) -> String {
        human_compare_wrap32(self, expected)
    }
}

impl TestDisplay for Option<Wrap32> {
    fn test_display(&self) -> String {
        match self {
            Some(w) => format!("Some({})", w.test_display()),
            None => "None".to_string(),
        }
    }
}

fn human(val: u64) -> String {
    const TWO31: u64 = 1 << 31;
    const TWO32: u64 = 1 << 32;
    const TWO63: u64 = 1 << 63;
    if val >= TWO63 {
        return " (a gigantic value close to 2^64)".to_string();
    }
    let s = match val {
        v if v == TWO31 - 2 => " (= 2^31 - 2)",
        v if v == TWO31 - 1 => " (= 2^31 - 1)",
        v if v == TWO31 => " (= 2^31)",
        v if v == TWO31 + 1 => " (= 2^31 + 1)",
        v if v == TWO31 + 2 => " (= 2^31 + 2)",
        v if v == TWO32 - 2 => " (= 2^32 - 2)",
        v if v == TWO32 - 1 => " (= 2^32 - 1)",
        v if v == TWO32 => " (= 2^32)",
        v if v == TWO32 + 1 => " (= 2^32 + 1)",
        v if v == TWO32 + 2 => " (= 2^32 + 2)",
        _ => "",
    };
    s.to_string()
}

fn human_compare_u64(actual: u64, expected: u64) -> String {
    if actual > expected {
        let diff = actual - expected;
        format!("The actual value was too high by {diff}{}.\n", human(diff))
    } else {
        let diff = expected - actual;
        format!("The actual value was too low by {diff}{}.\n", human(diff))
    }
}

fn human_compare_wrap32(actual: &Wrap32, expected: &Wrap32) -> String {
    let actual_raw = actual.raw_value();
    let expected_raw = expected.raw_value();
    let diff_high = actual_raw.wrapping_sub(expected_raw);
    let diff_low = expected_raw.wrapping_sub(actual_raw);
    if diff_high < diff_low {
        format!(
            "The Wrap32's raw value was too high by {}{}.\n",
            diff_high,
            human(diff_high as u64)
        )
    } else {
        format!(
            "The Wrap32's raw value was too low by {}{}.\n",
            diff_low,
            human(diff_low as u64)
        )
    }
}

/// `test_should_be!(actual, expected)` -- fails the test (with a detailed
/// message) unless the two values compare equal. Port of the C++ macro of
/// the same name in tests/test_should_be.hh.
#[allow(unused_macros)]
macro_rules! test_should_be {
    ($actual:expr, $expected:expr) => {{
        let actual_val = $actual;
        let expected_val = $expected;
        if !(actual_val == expected_val) {
            panic!(
                "\nThe expression `{}` evaluated to {},\nbut was expected to equal `{}` (which evaluates to {}).\n\nDifference: {}\n(at line {})\n",
                stringify!($actual),
                $crate::common::TestDisplay::test_display(&actual_val),
                stringify!($expected),
                $crate::common::TestDisplay::test_display(&expected_val),
                $crate::common::TestDisplay::test_difference(&actual_val, &expected_val),
                line!(),
            );
        }
    }};
}
pub(crate) use test_should_be;

// ---------------------------------------------------------------------------
// TEST_ONLY support
// ---------------------------------------------------------------------------

/// If the environment variable `$TEST_ONLY` is set, every test whose name
/// doesn't match its value is skipped. (Set it like:
/// `TEST_ONLY=close cargo test byte_stream_basics`.)
pub fn test_only() -> Option<String> {
    std::env::var("TEST_ONLY").ok()
}

// ---------------------------------------------------------------------------
// TestHarness (port of `TestHarness<T>`)
// ---------------------------------------------------------------------------

pub struct TestHarness<T> {
    test_name: String,
    steps_executed: Option<Vec<DisplayStep>>,
    printer: Printer,
    _timeout: Timeout,
    obj: T,
}

impl<T> TestHarness<T> {
    pub fn new(test_name: &str, desc: &str, obj: T, obj_name: &'static str) -> TestHarness<T> {
        let mut harness = TestHarness {
            test_name: test_name.to_string(),
            steps_executed: Some(Vec::new()),
            printer: Printer::new(),
            _timeout: Timeout::new(),
            obj,
        };

        let run_only = test_only();
        if let Some(run_only) = run_only {
            if run_only != test_name {
                eprintln!(
                    "{}{test_name}",
                    harness.printer.with_color(RED, "Skipping Test: ")
                );
                harness.steps_executed = None;
                return harness;
            }
        }

        // From now on, `debug!` output is collected per-step (until dropped).
        imp::util::debug::start_collecting();
        harness.finish_step(format!("Initialized {obj_name} with {desc}"), DEF);
        harness
    }

    pub fn object(&self) -> &T {
        &self.obj
    }

    pub fn skipped(&self) -> bool {
        self.steps_executed.is_none()
    }

    fn finish_step(&mut self, text: String, color: i32) {
        let debug_output = imp::util::debug::take_debug_output();
        self.steps_executed
            .as_mut()
            .expect("TestHarness in invalid state")
            .push(DisplayStep {
                text,
                color,
                debug_output,
            });
    }

    /// Execute one test step (an action or an expectation). If it fails,
    /// print the full diagnostic and fail the test.
    pub fn execute(&mut self, step: &dyn TestStep<T>) {
        if self.skipped() {
            return;
        }

        let step_text = step.text();
        let step_obj = step.obj();
        let step_color = step.color();
        let _guard = StepGuard::new(&self.test_name, &step_text);

        let result = panic::catch_unwind(AssertUnwindSafe(|| step.execute(&mut self.obj)));
        let display = DisplayStep {
            text: step_text,
            color: step_color,
            debug_output: imp::util::debug::take_debug_output(),
        };

        match result {
            Ok(Ok(())) => {
                if display.debug_output.len() > 1000 {
                    self.fail(
                        &display,
                        "Failure",
                        "the individual test step wrote more than 1,000 debug messages",
                    );
                    panic!("The test \"{}\" failed.", self.test_name);
                }
                self.steps_executed
                    .as_mut()
                    .expect("TestHarness in invalid state")
                    .push(display);
            }
            Ok(Err(TestFailure::Expectation(msg))) => {
                self.fail(
                    &display,
                    "Unmet Expectation",
                    &format!("The {step_obj} {msg}."),
                );
                panic!(
                    "The test \"{}\" failed because of an unmet expectation.",
                    self.test_name
                );
            }
            Ok(Err(TestFailure::Failure(msg))) => {
                self.fail(&display, "Failure", &msg);
                panic!("The test \"{}\" failed.", self.test_name);
            }
            Err(payload) => {
                self.fail(&display, "Panic", &payload_message(&payload));
                panic::resume_unwind(payload);
            }
        }
    }

    fn fail(&self, display: &DisplayStep, exception_type: &str, exception_message: &str) {
        self.printer.diagnostic(
            &self.test_name,
            self.steps_executed
                .as_ref()
                .expect("TestHarness in invalid state"),
            display,
            exception_type,
            exception_message,
        );
    }
}

impl<T> Drop for TestHarness<T> {
    fn drop(&mut self) {
        imp::util::debug::stop_collecting();
    }
}

fn payload_message(payload: &Box<dyn Any + Send>) -> String {
    if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else {
        "(no panic message)".to_string()
    }
}
