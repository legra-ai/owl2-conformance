//! Scores one implementation on one edition's cases, mirroring the codec's own rules.

use super::bounded::Bounded;
use super::implementation::{Implementation, Refusal, same_graph};
use super::suite::{Case, Suite};
use crate::common::Outcomes;

/// Pass counts of one implementation over one edition.
pub struct Scores {
    /// Evaluation tests: the parsed graph is isomorphic to the expected one.
    pub eval: Outcomes,
    /// Negative syntax tests: the document is rejected as a syntax error.
    pub negative: Outcomes,
    /// Evaluation tests again: write the expected graph, read it back, compare.
    pub round_trip: Option<Outcomes>,
}

/// A case verdict: `Err` carries the reason it failed.
type Verdict = Result<(), String>;

impl Scores {
    /// Runs every case of `suite` against `implementation`.
    pub fn of(implementation: &'static dyn Implementation, suite: &Suite) -> Self {
        let mut scores = Self {
            eval: Outcomes::default(),
            negative: Outcomes::default(),
            round_trip: implementation.no_writer().is_none().then(Outcomes::default),
        };
        let package = implementation.package();
        for case in &suite.cases {
            match &case.expected {
                Some(expected) => {
                    let verdict = Self::evaluates(implementation, suite, case, expected);
                    scores.eval.record(
                        &case.name,
                        Self::judge(package, "eval", &case.name, verdict),
                    );
                    if let Some(round_trip) = &mut scores.round_trip {
                        let verdict = Self::round_trips(implementation, suite, case, expected);
                        round_trip.record(
                            &case.name,
                            Self::judge(package, "round trip", &case.name, verdict),
                        );
                    }
                }
                None => {
                    let verdict = Self::rejects(implementation, suite, case);
                    scores.negative.record(
                        &case.name,
                        Self::judge(package, "negative", &case.name, verdict),
                    );
                }
            }
        }
        scores
    }

    /// Whether the case passed; with `COMPETITORS_VERBOSE` set the reason of a failure is printed.
    fn judge(package: &str, suite: &str, case: &str, verdict: Verdict) -> bool {
        match verdict {
            Ok(()) => true,
            Err(reason) => {
                if std::env::var_os("COMPETITORS_VERBOSE").is_some() {
                    eprintln!("{package}\t{suite}\t{case}\t{}", reason.replace('\n', " "));
                }
                false
            }
        }
    }

    fn describe<T>(outcome: &Bounded<Result<T, Refusal>>) -> String {
        match outcome {
            Bounded::Done(Ok(_)) => "parsed".to_owned(),
            Bounded::Done(Err(refusal)) => refusal.to_string(),
            Bounded::Panicked(message) => format!("panic: {message}"),
            Bounded::TimedOut => "timed out".to_owned(),
        }
    }

    fn evaluates(
        implementation: &'static dyn Implementation,
        suite: &Suite,
        case: &Case,
        expected: &oxrdf::Graph,
    ) -> Verdict {
        let (xml, base, edition) = (case.xml.clone(), case.base.clone(), suite.edition);
        let outcome = Bounded::run(move || implementation.read(&xml, &base, edition));
        match &outcome {
            Bounded::Done(Ok(graph)) if same_graph(graph, expected) => Ok(()),
            Bounded::Done(Ok(_)) => Err("graph differs".to_owned()),
            _ => Err(Self::describe(&outcome)),
        }
    }

    fn rejects(implementation: &'static dyn Implementation, suite: &Suite, case: &Case) -> Verdict {
        let (xml, base, edition) = (case.xml.clone(), case.base.clone(), suite.edition);
        let outcome = Bounded::run(move || implementation.read(&xml, &base, edition));
        // A panic, a timeout and an "unsupported" answer are not rejections.
        match &outcome {
            Bounded::Done(Err(Refusal::Syntax(_))) => Ok(()),
            Bounded::Done(Ok(_)) => Err("accepted".to_owned()),
            _ => Err(Self::describe(&outcome)),
        }
    }

    fn round_trips(
        implementation: &'static dyn Implementation,
        suite: &Suite,
        case: &Case,
        expected: &oxrdf::Graph,
    ) -> Verdict {
        let (graph, base, edition) = (expected.clone(), case.base.clone(), suite.edition);
        let outcome = Bounded::run(move || {
            let document = implementation.write(&graph)?;
            implementation
                .read(&document, &base, edition)
                .map_err(|refusal| format!("read back {refusal}"))
        });
        match outcome {
            Bounded::Done(Ok(read_back)) if same_graph(&read_back, expected) => Ok(()),
            Bounded::Done(Ok(_)) => Err("read-back graph differs".to_owned()),
            Bounded::Done(Err(reason)) => Err(reason),
            Bounded::Panicked(message) => Err(format!("panic: {message}")),
            Bounded::TimedOut => Err("timed out".to_owned()),
        }
    }
}
