//! Isolation of one case: a panic or a hang is a failure of that case, never of the harness.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc;
use std::time::Duration;

/// How long one case may run (3 s; `JSONLD_CASE_TIMEOUT_SECS` overrides it).
pub fn case_timeout() -> Duration {
    let seconds = std::env::var("JSONLD_CASE_TIMEOUT_SECS")
        .ok()
        .and_then(|v| v.parse().ok());
    Duration::from_secs(seconds.unwrap_or(3))
}

/// Stack for the case thread: deeply nested documents must not overflow the harness.
const STACK: usize = 256 * 1024 * 1024;

/// Why a case failed to produce a result.
#[derive(Debug, Clone)]
pub struct Failure {
    pub message: String,
    /// The JSON-LD error code the implementation reported, if it reports one.
    pub code: Option<String>,
    /// `true` for a panic or a hang, which never counts as a rejection.
    pub crashed: bool,
}

impl Failure {
    /// The implementation rejected the input.
    pub fn rejected(message: impl ToString, code: Option<String>) -> Self {
        Self {
            message: message.to_string(),
            code,
            crashed: false,
        }
    }

    /// The implementation panicked or hung.
    pub fn crashed(message: impl ToString) -> Self {
        Self {
            message: message.to_string(),
            code: None,
            crashed: true,
        }
    }
}

/// Runs `work` on its own big-stack thread with [`case_timeout`]; a hung thread is abandoned.
pub async fn on_thread<T, F>(work: F) -> Result<T, Failure>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, Failure> + Send + 'static,
{
    let (sender, receiver) = mpsc::channel();
    let spawned = std::thread::Builder::new()
        .stack_size(STACK)
        .spawn(move || {
            let outcome = catch_unwind(AssertUnwindSafe(work));
            let _ = sender.send(outcome);
        });
    if let Err(error) = spawned {
        return Err(Failure::crashed(format!(
            "cannot spawn the case thread: {error}"
        )));
    }
    let waited = tokio::task::spawn_blocking(move || receiver.recv_timeout(case_timeout())).await;
    match waited {
        Ok(Ok(Ok(result))) => result,
        Ok(Ok(Err(_))) => Err(Failure::crashed("panic")),
        Ok(Err(_)) => Err(Failure::crashed("timeout")),
        Err(error) => Err(Failure::crashed(format!("join: {error}"))),
    }
}
