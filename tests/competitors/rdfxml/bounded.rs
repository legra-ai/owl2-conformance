//! Runs one implementation call so that no case can abort or hang the harness.

use std::any::Any;
use std::sync::mpsc;
use std::time::Duration;

/// How long one case may run before it counts as a failure.
const CASE_LIMIT: Duration = Duration::from_secs(20);
/// Competitor parsers recurse on nested markup; give them room.
const STACK: usize = 64 * 1024 * 1024;

/// What happened to one bounded call.
pub enum Bounded<T> {
    /// The call returned.
    Done(T),
    /// The call panicked.
    Panicked(String),
    /// The call exceeded [`CASE_LIMIT`]; its thread is left behind.
    TimedOut,
}

impl<T> Bounded<T> {
    /// Runs `call` on its own thread with a time limit.
    pub fn run(call: impl FnOnce() -> T + Send + 'static) -> Self
    where
        T: Send + 'static,
    {
        let (sender, receiver) = mpsc::channel();
        let spawned = std::thread::Builder::new()
            .stack_size(STACK)
            .spawn(move || {
                let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(call));
                // The receiver is gone after a timeout; the result is then unwanted.
                let _ = sender.send(outcome);
            });
        if let Err(error) = spawned {
            return Self::Panicked(format!("cannot spawn a case thread: {error}"));
        }
        match receiver.recv_timeout(CASE_LIMIT) {
            Ok(Ok(value)) => Self::Done(value),
            Ok(Err(payload)) => Self::Panicked(Self::describe(payload.as_ref())),
            Err(_) => Self::TimedOut,
        }
    }

    fn describe(payload: &(dyn Any + Send)) -> String {
        payload
            .downcast_ref::<&str>()
            .map(|text| (*text).to_owned())
            .or_else(|| payload.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "panic".to_owned())
    }
}

type PanicHook = Box<dyn Fn(&std::panic::PanicHookInfo<'_>) + Sync + Send + 'static>;

/// Silences the default panic message while competitor panics are expected.
pub struct QuietPanics {
    previous: Option<PanicHook>,
}

impl QuietPanics {
    /// Installs the silent hook.
    pub fn begin() -> Self {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        Self {
            previous: Some(previous),
        }
    }
}

impl Drop for QuietPanics {
    fn drop(&mut self) {
        if let Some(previous) = self.previous.take() {
            std::panic::set_hook(previous);
        }
    }
}
