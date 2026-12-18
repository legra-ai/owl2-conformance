//! The shape every implementation is driven through, and the scoring rules.

use std::sync::Arc;

use super::guard::{Run, guarded};
use super::iso::isomorphic;
use super::model::Quad;

/// The four syntaxes of the Turtle family.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    NTriples,
    NQuads,
    Turtle,
    TriG,
}

impl Lang {
    /// Display name used in failure reasons.
    pub fn name(self) -> &'static str {
        match self {
            Self::NTriples => "N-Triples",
            Self::NQuads => "N-Quads",
            Self::Turtle => "Turtle",
            Self::TriG => "TriG",
        }
    }
}

/// The RDF version a fixture suite targets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rdf {
    V11,
    V12,
}

/// One input document and how to read it.
#[derive(Clone)]
pub struct Doc {
    pub bytes: Vec<u8>,
    pub lang: Lang,
    pub rdf: Rdf,
    pub base: String,
}

/// An implementation's answer for one document.
pub enum Parsed {
    Graph(Vec<Quad>),
    /// The document was accepted but yields no graph (a syntax-only parser).
    Accepted(String),
    /// A syntax error: the document was refused.
    Rejected(String),
    /// Any other error (limits, unsupported features): not a syntax refusal.
    Failed(String),
}

/// One competitor (or our codec) behind the common shape.
pub trait Implementation: Send + Sync {
    /// The Cargo package name.
    fn package(&self) -> &'static str;

    /// Whether this is one of our codecs.
    fn ours(&self) -> bool {
        false
    }

    /// Whether the implementation has a reader for the syntax.
    fn reads(&self, lang: Lang) -> bool;

    /// Why the implementation has no reader for the syntax (shown as `n/a`).
    fn no_reader(&self, lang: Lang) -> String {
        format!("no {} reader", lang.name())
    }

    /// Whether the implementation has a writer for the syntax.
    fn writes(&self, _lang: Lang) -> bool {
        false
    }

    /// Whether the implementation builds a graph, so evaluation suites apply.
    fn evaluates(&self) -> bool {
        true
    }

    /// Parses the document into the neutral model.
    fn parse(&self, doc: &Doc) -> Parsed;

    /// Reads the document with this implementation and writes it back out.
    fn rewrite(&self, _doc: &Doc) -> Result<Vec<u8>, String> {
        Err("no writer".to_owned())
    }
}

/// A shared implementation handle.
pub type Impl = Arc<dyn Implementation>;

/// The guarded outcome of parsing.
pub enum Verdict {
    Graph(Vec<Quad>),
    Accepted,
    Rejected,
    Other,
}

/// Parses on a guarded thread.
pub fn parse(implementation: &Impl, doc: &Doc) -> Verdict {
    let (implementation, doc) = (Arc::clone(implementation), doc.clone());
    match guarded(move || implementation.parse(&doc)) {
        Run::Done(Parsed::Graph(quads)) => Verdict::Graph(quads),
        Run::Done(Parsed::Accepted(_)) => Verdict::Accepted,
        Run::Done(Parsed::Rejected(_)) => Verdict::Rejected,
        Run::Done(Parsed::Failed(_)) => Verdict::Other,
        Run::Panicked => Verdict::Other,
        Run::TimedOut => Verdict::Other,
    }
}

/// Writes the document back out on a guarded thread.
pub fn rewrite(implementation: &Impl, doc: &Doc) -> Result<Vec<u8>, String> {
    let (implementation, doc) = (Arc::clone(implementation), doc.clone());
    match guarded(move || implementation.rewrite(&doc)) {
        Run::Done(result) => result,
        Run::Panicked => Err("panicked".to_owned()),
        Run::TimedOut => Err("timed out".to_owned()),
    }
}

/// A positive syntax case passes when the document parses.
pub fn positive_passes(verdict: &Verdict) -> bool {
    matches!(verdict, Verdict::Graph(_) | Verdict::Accepted)
}

/// A negative syntax case passes only on a syntax refusal.
pub fn negative_passes(verdict: &Verdict) -> bool {
    matches!(verdict, Verdict::Rejected)
}

/// An evaluation case passes when the parsed graph is isomorphic to the expected one.
pub fn evaluation_passes(verdict: &Verdict, expected: &[Quad]) -> bool {
    matches!(verdict, Verdict::Graph(actual) if isomorphic(actual, expected))
}

/// Base IRI for reading back what a writer produced, unrelated to the source location.
const SERIALIZATION_BASE: &str = "https://serialization.invalid/";

/// A round trip passes when write-then-read reproduces the expected graph.
pub fn round_trip_passes(implementation: &Impl, doc: &Doc, expected: &[Quad]) -> bool {
    let Ok(bytes) = rewrite(implementation, doc) else {
        return false;
    };
    let again = Doc {
        bytes,
        base: SERIALIZATION_BASE.to_owned(),
        ..doc.clone()
    };
    evaluation_passes(&parse(implementation, &again), expected)
}

/// Prepends a base directive for Turtle and TriG, for parsers whose base type is not nameable.
///
/// The line syntaxes take no base, and are returned unchanged.
pub fn with_base_directive(doc: &Doc) -> Vec<u8> {
    if !matches!(doc.lang, Lang::Turtle | Lang::TriG) {
        return doc.bytes.clone();
    }
    let mut bytes = format!("@base <{}> .\n", doc.base).into_bytes();
    bytes.extend_from_slice(&doc.bytes);
    bytes
}
