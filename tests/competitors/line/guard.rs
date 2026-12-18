//! Runs one case on its own thread so a panic or a hang is a recorded failure.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Once;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

const CASE_TIMEOUT: Duration = Duration::from_secs(20);
const CASE_STACK: usize = 256 * 1024 * 1024;

/// What happened to one guarded case.
pub enum Run<T> {
    Done(T),
    Panicked,
    TimedOut,
}

static QUIET: Once = Once::new();

/// Runs `work` with a timeout; a hung thread is abandoned, never joined.
pub fn guarded<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Run<T> {
    QUIET.call_once(|| std::panic::set_hook(Box::new(|_| {})));
    let (sender, receiver) = mpsc::channel();
    let spawned = thread::Builder::new()
        .stack_size(CASE_STACK)
        .spawn(move || {
            let outcome = catch_unwind(AssertUnwindSafe(work));
            let _ = sender.send(outcome);
        });
    if spawned.is_err() {
        return Run::Panicked;
    }
    match receiver.recv_timeout(CASE_TIMEOUT) {
        Ok(Ok(value)) => Run::Done(value),
        Ok(Err(_)) => Run::Panicked,
        Err(_) => Run::TimedOut,
    }
}
