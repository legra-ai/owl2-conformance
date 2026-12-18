//! The implementation interface and the scoring of the `toRdf` and `fromRdf` suites.

use std::path::Path;
use std::sync::Arc;

use super::dataset::Dataset;
use super::guard::{Failure, on_thread};
use super::manifest::{Expectation, FromRdfCase, Manifest, ToRdfCase};
use crate::common::{Format, Outcomes, Report, Row, read};

/// Column titles; the implementation rows share them.
const POSITIVE_EVALUATION: &str = "toRdf positive evaluation";
const POSITIVE_SYNTAX: &str = "toRdf positive syntax";
const NEGATIVE_EVALUATION: &str = "toRdf negative evaluation (rejected)";
const NEGATIVE_CODE: &str = "toRdf negative evaluation (exact error code)";
const FROM_RDF: &str = "fromRdf round trip";
const FROM_RDF_INDEXED: &str = "fromRdf round trip (indexed writer, list cell types folded)";

/// One way of serializing RDF as JSON-LD, scored as its own `fromRdf` column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriterMode {
    /// The implementation's ordinary serializer. For ours, the streaming
    /// `write_quad` writer, which keeps list cells typed `rdf:List` explicit,
    /// so W3C `t0016` reads back with those type statements.
    Ordinary,
    /// Ours only: `write_indexed_dataset` over an exact index with
    /// `IndexedWriteOptions::fold_list_cell_types`, the W3C FromRDF folding.
    IndexedListFolding,
}

impl WriterMode {
    /// Every mode, in column order.
    const ALL: [Self; 2] = [Self::Ordinary, Self::IndexedListFolding];

    /// The column title.
    fn suite(self) -> &'static str {
        match self {
            Self::Ordinary => FROM_RDF,
            Self::IndexedListFolding => FROM_RDF_INDEXED,
        }
    }
}

/// One JSON-LD implementation under test.
pub trait Implementation: Send + Sync + 'static {
    /// The Cargo package name.
    fn package(&self) -> &'static str;

    /// `true` for our own codec.
    fn is_ours(&self) -> bool {
        false
    }

    /// `true` when rejections carry the W3C error code.
    fn reports_error_codes(&self) -> bool {
        false
    }

    /// Why this implementation cannot run `fromRdf`, or `None` when it has a serializer.
    fn no_serializer(&self) -> Option<&'static str> {
        Some("no JSON-LD serializer")
    }

    /// JSON-LD to RDF: the dataset the document denotes.
    fn to_rdf(&self, case: &ToRdfCase, input: &[u8]) -> Result<Dataset, Failure>;

    /// Writes `nquads` as JSON-LD, then reads the output and `expected` (the W3C output
    /// document) back with the same reader, returning (actual, expected).
    fn round_trip(
        &self,
        _case: &FromRdfCase,
        _nquads: &[u8],
        _expected: &[u8],
    ) -> Result<(Dataset, Dataset), Failure> {
        Err(Failure::rejected("no serializer", None))
    }

    /// The writer modes this implementation offers; each is scored separately.
    fn writer_modes(&self) -> &'static [WriterMode] {
        &[WriterMode::Ordinary]
    }

    /// [`Implementation::round_trip`] with the writer of `mode`.
    fn round_trip_with(
        &self,
        mode: WriterMode,
        case: &FromRdfCase,
        nquads: &[u8],
        expected: &[u8],
    ) -> Result<(Dataset, Dataset), Failure> {
        match mode {
            WriterMode::Ordinary => self.round_trip(case, nquads, expected),
            WriterMode::IndexedListFolding => Err(Failure::rejected("no indexed writer", None)),
        }
    }
}

/// A `toRdf` case with its fixture bytes and expected dataset, read once.
pub struct PreparedToRdf {
    pub case: ToRdfCase,
    pub input: Arc<Vec<u8>>,
    pub expected: Option<Dataset>,
}

/// A `fromRdf` case with its fixture bytes, read once.
pub struct PreparedFromRdf {
    pub case: FromRdfCase,
    pub nquads: Arc<Vec<u8>>,
    pub expected: Option<Arc<Vec<u8>>>,
}

impl PreparedToRdf {
    /// Reads every case's fixtures.
    pub fn all(root: &Path, manifest: Manifest<ToRdfCase>) -> Result<Vec<Self>, String> {
        let mut prepared = Vec::new();
        for case in manifest.cases {
            let input = Arc::new(read(&root.join(&case.input)));
            let expected = match &case.expectation {
                Expectation::Dataset(path) => Some(Dataset::parse_nquads(&read(&root.join(path)))?),
                _ => None,
            };
            prepared.push(Self {
                case,
                input,
                expected,
            });
        }
        Ok(prepared)
    }
}

impl PreparedFromRdf {
    /// Reads every case's fixtures.
    pub fn all(root: &Path, manifest: Manifest<FromRdfCase>) -> Vec<Self> {
        manifest
            .cases
            .into_iter()
            .map(|case| Self {
                nquads: Arc::new(read(&root.join(&case.input))),
                expected: case
                    .expect
                    .as_ref()
                    .map(|path| Arc::new(read(&root.join(path)))),
                case,
            })
            .collect()
    }
}

/// Runs the `toRdf` suites for one implementation and pushes its rows.
pub async fn score_to_rdf<I: Implementation>(
    implementation: &Arc<I>,
    cases: &[PreparedToRdf],
    report: &mut Report,
) {
    let mut positive = Outcomes::default();
    let mut syntax = Outcomes::default();
    let mut negative = Outcomes::default();
    let mut coded = Outcomes::default();
    let mut hangs = Hangs::default();
    for prepared in cases {
        let case = prepared.case.clone();
        let input = Arc::clone(&prepared.input);
        let worker = Arc::clone(implementation);
        let result = hangs
            .run(|| on_thread(move || worker.to_rdf(&case, &input)))
            .await;
        let id = prepared.case.id.as_str();
        trace(implementation.as_ref(), id, &result);
        match (&prepared.case.expectation, &prepared.expected, result) {
            (Expectation::Dataset(_), Some(expected), result) => {
                positive.record(id, result.is_ok_and(|actual| actual.isomorphic(expected)));
            }
            (Expectation::Accept, _, result) => syntax.record(id, result.is_ok()),
            (Expectation::Error(code), _, result) => {
                negative.record(id, matches!(&result, Err(failure) if !failure.crashed));
                let exact = matches!(&result, Err(f) if f.code.as_deref() == Some(code));
                coded.record(id, exact);
            }
            (Expectation::Dataset(_), None, _) => positive.record(id, false),
        }
    }
    push(
        report,
        implementation.as_ref(),
        POSITIVE_EVALUATION,
        &positive,
    );
    push(report, implementation.as_ref(), POSITIVE_SYNTAX, &syntax);
    push(
        report,
        implementation.as_ref(),
        NEGATIVE_EVALUATION,
        &negative,
    );
    if implementation.reports_error_codes() {
        push(report, implementation.as_ref(), NEGATIVE_CODE, &coded);
    } else {
        let reason = "rejections carry no W3C error code";
        unsupported(report, implementation.as_ref(), NEGATIVE_CODE, reason);
    }
}

/// Runs the `fromRdf` suite for one implementation, one row per writer mode.
pub async fn score_from_rdf<I: Implementation>(
    implementation: &Arc<I>,
    cases: &[PreparedFromRdf],
    report: &mut Report,
) {
    if let Some(reason) = implementation.no_serializer() {
        for mode in WriterMode::ALL {
            unsupported(report, implementation.as_ref(), mode.suite(), reason);
        }
        return;
    }
    for mode in WriterMode::ALL {
        if !implementation.writer_modes().contains(&mode) {
            let reason = "no indexed writer mode";
            unsupported(report, implementation.as_ref(), mode.suite(), reason);
            continue;
        }
        let outcomes = score_writer_mode(implementation, mode, cases).await;
        push(report, implementation.as_ref(), mode.suite(), &outcomes);
    }
}

async fn score_writer_mode<I: Implementation>(
    implementation: &Arc<I>,
    mode: WriterMode,
    cases: &[PreparedFromRdf],
) -> Outcomes {
    let mut outcomes = Outcomes::default();
    for prepared in cases {
        let case = prepared.case.clone();
        let nquads = Arc::clone(&prepared.nquads);
        let expected = prepared.expected.clone();
        let worker = Arc::clone(implementation);
        let result = on_thread(move || {
            worker.round_trip_with(
                mode,
                &case,
                &nquads,
                expected.as_deref().map_or(&[][..], Vec::as_slice),
            )
        })
        .await;
        trace(implementation.as_ref(), &prepared.case.id, &result);
        let passed = match (&prepared.expected, result) {
            (Some(_), Ok((actual, expected))) => actual.isomorphic(&expected),
            (Some(_), Err(_)) => false,
            (None, result) => matches!(result, Err(failure) if !failure.crashed),
        };
        outcomes.record(&prepared.case.id, passed);
    }
    outcomes
}

fn push<I: Implementation>(report: &mut Report, imp: &I, suite: &str, outcomes: &Outcomes) {
    let row = Row::scored(Format::JsonLd, imp.package(), suite, outcomes);
    report.push(if imp.is_ours() { row.ours() } else { row });
}

fn unsupported<I: Implementation>(report: &mut Report, imp: &I, suite: &str, reason: &str) {
    let row = Row::unsupported(Format::JsonLd, imp.package(), suite, reason);
    report.push(if imp.is_ours() { row.ours() } else { row });
}

/// After this many consecutive hangs the rest of a suite is recorded as hung without running.
const HANG_LIMIT: usize = 3;

/// Counts consecutive hangs of one implementation within one suite.
#[derive(Default)]
struct Hangs(usize);

impl Hangs {
    async fn run<T, F, Fut>(&mut self, case: F) -> Result<T, Failure>
    where
        F: FnOnce() -> Fut,
        Fut: std::future::Future<Output = Result<T, Failure>>,
    {
        if self.0 >= HANG_LIMIT {
            return Err(Failure::crashed("skipped after consecutive timeouts"));
        }
        let result = case().await;
        match &result {
            Err(failure) if failure.message == "timeout" => self.0 += 1,
            _ => self.0 = 0,
        }
        result
    }
}

/// With `JSONLD_TRACE` set, prints every refusal with its message.
fn trace<I: Implementation, T>(imp: &I, id: &str, result: &Result<T, Failure>) {
    if let (Err(failure), Some(_)) = (result, std::env::var_os("JSONLD_TRACE")) {
        let code = failure.code.as_deref().unwrap_or("-");
        eprintln!("{}\t{id}\t[{code}] {}", imp.package(), failure.message);
    }
}
