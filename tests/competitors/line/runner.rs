//! Case loading and the per-suite scoring loops shared by the line and Turtle families.

use std::path::Path;

use super::adapter::{
    Doc, Impl, Implementation, Lang, Parsed, Rdf, evaluation_passes, negative_passes, parse,
    positive_passes, rewrite, round_trip_passes,
};
use super::guard::{Run, guarded};
use super::model::Quad;
use super::ours::OurLine;
use crate::common::{Format, Outcomes, Report, Row, read};

/// A syntax case: the document and whether it must parse.
pub struct SyntaxCase {
    pub id: String,
    pub doc: Doc,
    pub positive: bool,
}

/// An evaluation case: the document and the graph it must produce.
pub struct EvalCase {
    pub id: String,
    pub doc: Doc,
    pub expected: Vec<Quad>,
}

/// A canonical-output case: the document and the exact bytes a writer must produce.
pub struct CanonicalCase {
    pub id: String,
    pub doc: Doc,
    pub expected: Vec<u8>,
}

/// Reads a `cases.tsv` into its tab-separated rows.
pub fn rows(directory: &Path) -> Vec<Vec<String>> {
    let text = String::from_utf8(read(&directory.join("cases.tsv"))).unwrap_or_default();
    text.lines()
        .map(|line| line.split('\t').map(str::to_owned).collect())
        .collect()
}

/// A document read from a fixture directory.
pub fn doc(directory: &Path, name: &str, lang: Lang, rdf: Rdf, base: &str) -> Doc {
    Doc {
        bytes: read(&directory.join(name)),
        lang,
        rdf,
        base: base.to_owned(),
    }
}

fn row(format: Format, implementation: &Impl, title: &str, outcomes: &Outcomes) -> Row {
    let row = Row::scored(format, implementation.package(), title, outcomes);
    if implementation.ours() {
        row.ours()
    } else {
        row
    }
}

fn skipped(format: Format, implementation: &Impl, title: &str, reason: &str) -> Row {
    let row = Row::unsupported(format, implementation.package(), title, reason);
    if implementation.ours() {
        row.ours()
    } else {
        row
    }
}

/// Scores the syntax cases of one suite for one implementation.
pub fn score_syntax(
    report: &mut Report,
    format: Format,
    implementation: &Impl,
    title: &str,
    cases: &[SyntaxCase],
) {
    let Some(first) = cases.first() else { return };
    if !implementation.reads(first.doc.lang) {
        let reason = implementation.no_reader(first.doc.lang);
        report.push(skipped(format, implementation, title, &reason));
        return;
    }
    let mut outcomes = Outcomes::default();
    for case in cases {
        let verdict = parse(implementation, &case.doc);
        let passed = if case.positive {
            positive_passes(&verdict)
        } else {
            negative_passes(&verdict)
        };
        let mark = if case.positive { "pos" } else { "neg" };
        outcomes.record(&format!("{mark}:{}", case.id), passed);
    }
    report.push(row(format, implementation, title, &outcomes));
}

/// Scores the evaluation cases of one suite for one implementation.
pub fn score_evaluation(
    report: &mut Report,
    format: Format,
    implementation: &Impl,
    title: &str,
    cases: &[EvalCase],
) {
    let Some(first) = cases.first() else { return };
    if !implementation.reads(first.doc.lang) {
        let reason = implementation.no_reader(first.doc.lang);
        report.push(skipped(format, implementation, title, &reason));
        return;
    }
    if !implementation.evaluates() {
        report.push(skipped(
            format,
            implementation,
            title,
            "syntax-only parser: no graph model",
        ));
        return;
    }
    let mut outcomes = Outcomes::default();
    for case in cases {
        let verdict = parse(implementation, &case.doc);
        outcomes.record(&case.id, evaluation_passes(&verdict, &case.expected));
    }
    report.push(row(format, implementation, title, &outcomes));
}

/// Scores write-then-read round trips of one suite for one implementation.
pub fn score_round_trip(
    report: &mut Report,
    format: Format,
    implementation: &Impl,
    title: &str,
    cases: &[EvalCase],
) {
    let Some(first) = cases.first() else { return };
    if !implementation.reads(first.doc.lang) || !implementation.writes(first.doc.lang) {
        let reason = format!("no {} writer", first.doc.lang.name());
        report.push(skipped(format, implementation, title, &reason));
        return;
    }
    let mut outcomes = Outcomes::default();
    for case in cases {
        outcomes.record(
            &case.id,
            round_trip_passes(implementation, &case.doc, &case.expected),
        );
    }
    report.push(row(format, implementation, title, &outcomes));
}

/// Scores exact canonical output of one suite for one implementation.
pub fn score_canonical(
    report: &mut Report,
    format: Format,
    implementation: &Impl,
    title: &str,
    cases: &[CanonicalCase],
) {
    let Some(first) = cases.first() else { return };
    if !implementation.reads(first.doc.lang) || !implementation.writes(first.doc.lang) {
        let reason = format!("no {} writer", first.doc.lang.name());
        report.push(skipped(format, implementation, title, &reason));
        return;
    }
    let mut outcomes = Outcomes::default();
    for case in cases {
        let canonical =
            rewrite(implementation, &case.doc).is_ok_and(|bytes| bytes == case.expected);
        outcomes.record(&case.id, canonical);
    }
    report.push(row(format, implementation, title, &outcomes));
}

/// Parses the expected-result file of an evaluation case with our line codec.
pub fn reference(bytes: &[u8], lang: Lang, rdf: Rdf) -> Result<Vec<Quad>, String> {
    let doc = Doc {
        bytes: bytes.to_vec(),
        lang,
        rdf,
        base: "urn:expected".to_owned(),
    };
    match guarded(move || OurLine.parse(&doc)) {
        Run::Done(Parsed::Graph(quads)) => Ok(quads),
        Run::Done(Parsed::Rejected(error) | Parsed::Failed(error) | Parsed::Accepted(error)) => {
            Err(error)
        }
        Run::Panicked => Err("reference parser panicked".to_owned()),
        Run::TimedOut => Err("reference parser timed out".to_owned()),
    }
}
