//! Runs one case of a competitor so that a panic or a hang is a failure of
//! that case and never aborts the harness.

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

/// Per-case time limit.
const LIMIT: Duration = Duration::from_secs(20);
/// Competitor parsers recurse; give them room so they fail by error, not by overflow.
const STACK_BYTES: usize = 256 * 1024 * 1024;

/// The result of one guarded case.
pub type Verdict = Result<(), String>;

/// Runs `case` on its own thread; a panic or a timeout is an `Err`.
pub fn guarded<F>(case: F) -> Verdict
where
    F: FnOnce() -> Verdict + Send + 'static,
{
    let (sender, receiver) = mpsc::channel();
    let spawned = thread::Builder::new()
        .stack_size(STACK_BYTES)
        .spawn(move || {
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(case));
            let verdict = match outcome {
                Ok(verdict) => verdict,
                Err(_) => Err("panicked".to_owned()),
            };
            // The receiver is gone after a timeout; nothing to report then.
            let _ = sender.send(verdict);
        });
    if let Err(error) = spawned {
        return Err(format!("cannot spawn: {error}"));
    }
    match receiver.recv_timeout(LIMIT) {
        Ok(verdict) => verdict,
        Err(_) => Err("timed out".to_owned()),
    }
}

/// Scores the guarded cases of one implementation on one suite, and prints the
/// distinct causes of its failures (first line, truncated) to stderr.
pub fn score(
    implementation: &str,
    suite: &str,
    cases: Vec<(String, Verdict)>,
) -> crate::common::Outcomes {
    let mut outcomes = crate::common::Outcomes::default();
    let mut causes: std::collections::BTreeMap<String, (usize, String)> = Default::default(); // bounded: distinct failure messages of one suite
    for (id, verdict) in cases {
        outcomes.record(&id, verdict.is_ok());
        if let Err(message) = verdict {
            if let Ok(needle) = std::env::var("OWL2_OWL_DETAIL")
                && id.contains(&needle)
            {
                eprintln!("-- {implementation} / {suite} / {id}: {message}");
            }
            let line: String = message
                .lines()
                .next()
                .unwrap_or_default()
                .chars()
                .take(110)
                .collect();
            let entry = causes.entry(line).or_insert((0, id));
            entry.0 += 1;
        }
    }
    eprintln!(
        "== {implementation} / {suite}: {} / {}",
        outcomes.pass, outcomes.total
    );
    let mut ranked: Vec<_> = causes.into_iter().collect(); // bounded: as above
    ranked.sort_by_key(|(_, (count, _))| std::cmp::Reverse(*count));
    for (line, (count, example)) in ranked.into_iter().take(6) {
        eprintln!("   {count:4} x {line}   [e.g. {example}]");
    }
    outcomes
}
