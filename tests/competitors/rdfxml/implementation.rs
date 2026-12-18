//! What every RDF/XML implementation under test must offer, and graph helpers.

use std::fmt::Display;

use oxrdf::Graph;
use oxrdf::dataset::CanonicalizationAlgorithm;

use super::suite::{Edition, parse_ntriples};

/// Why an implementation did not produce a graph.
pub enum Refusal {
    /// The document was rejected as not well-formed or not valid RDF/XML.
    Syntax(String),
    /// The implementation declined the input for a reason other than a syntax error.
    Unsupported(String),
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Syntax(reason) => write!(formatter, "rejected: {reason}"),
            Self::Unsupported(reason) => write!(formatter, "unsupported: {reason}"),
        }
    }
}

/// A reader and, where it exists, a writer of RDF/XML.
pub trait Implementation: Sync {
    /// The Cargo package name (also the table label).
    fn package(&self) -> &'static str;

    /// Whether this is our own codec.
    fn ours(&self) -> bool {
        false
    }

    /// Why the implementation has no writer (a round-trip column is then `n/a`).
    fn no_writer(&self) -> Option<&'static str> {
        None
    }

    /// Reads a document whose base is `base`.
    fn read(&self, xml: &[u8], base: &str, edition: Edition) -> Result<Graph, Refusal>;

    /// Writes a graph; only called when [`Self::no_writer`] is `None`.
    fn write(&self, _graph: &Graph) -> Result<Vec<u8>, String> {
        Err("no writer".to_owned())
    }
}

/// Collects triples that print as N-Triples (`s p o`) into an `oxrdf` graph.
pub struct Collector {
    text: String,
}

impl Collector {
    /// An empty collection.
    pub fn new() -> Self {
        Self {
            text: String::new(),
        }
    }

    /// Adds one triple through its N-Triples rendering.
    pub fn push(&mut self, triple: &impl Display) {
        let rendered = triple.to_string();
        let line = rendered.trim_end().trim_end_matches('.').trim_end();
        self.text.push_str(line);
        self.text.push_str(" .\n");
    }

    /// The graph; a rendering the N-Triples parser cannot take is a refusal of the triple.
    pub fn finish(self) -> Result<Graph, Refusal> {
        parse_ntriples(self.text.as_bytes())
            .map_err(|error| Refusal::Unsupported(format!("unreadable triple: {error}")))
    }
}

/// Two graphs are equal up to blank-node renaming.
pub fn same_graph(left: &Graph, right: &Graph) -> bool {
    let mut left = left.clone();
    let mut right = right.clone();
    left.canonicalize(CanonicalizationAlgorithm::Unstable);
    right.canonicalize(CanonicalizationAlgorithm::Unstable);
    left == right
}
