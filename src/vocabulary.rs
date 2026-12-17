//! IRIs of the W3C OWL 2 test ontology (`http://www.w3.org/2007/OWL/testOntology#`).

/// The test ontology namespace.
pub(crate) const TEST: &str = "http://www.w3.org/2007/OWL/testOntology#";
/// `rdf:type`.
pub(crate) const RDF_TYPE: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";

/// A local name in the test ontology namespace, as found in the manifest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TestTerm<'a>(&'a str);

impl<'a> TestTerm<'a> {
    /// The local name of `iri` when it lies in the test namespace.
    pub(crate) fn of(iri: &'a str) -> Option<Self> {
        iri.strip_prefix(TEST).map(Self)
    }

    /// The local name.
    pub(crate) const fn local(self) -> &'a str {
        self.0
    }
}
