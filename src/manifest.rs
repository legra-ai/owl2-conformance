//! Streaming loader for the pinned W3C OWL 2 test-case manifest (RDF/XML).

use std::collections::BTreeMap;
use std::num::NonZeroUsize;

use iri_rfc3987::Iri;
use rdf_structural_model::{Subject, Term, Triple};
use rdf_xml_codec::{Config, RdfXmlReader};
use tokio::fs::File;
use tokio::io::{AsyncBufRead, BufReader};

use crate::corpus::ManifestSource;
use crate::error::HarnessError;
use crate::imports::ImportCatalog;
use crate::label::Label;
use crate::syntax::{OntologyRole, Syntax};
use crate::test_case::{Status, TestCase, TestCaseId};
use crate::vocabulary::{RDF_TYPE, TestTerm};

/// The IRI W3C serves its archive of the approved cases from.
const MANIFEST_BASE: &str = "https://www.w3.org/2009/11/owl-test/approved/all.rdf";
const MANIFEST_SCOPE: &str = "urn:owl2-conformance:manifest";
const MAX_MANIFEST_BYTES: usize = 64 * 1024 * 1024;
const MAX_LITERAL_BYTES: NonZeroUsize = NonZeroUsize::new(4 * 1024 * 1024).unwrap();

/// The test cases of the manifest, keyed by test case IRI.
pub(crate) struct Manifest {
    cases: BTreeMap<TestCaseId, TestCase>, // bounded: one test-case manifest (W3C: 355 cases)
}

impl Manifest {
    /// Stream the manifest from `source`, one triple at a time.
    pub(crate) async fn load(source: &ManifestSource) -> Result<Self, HarnessError> {
        match source {
            ManifestSource::Embedded => Self::read(ManifestSource::embedded()).await,
            ManifestSource::File(path) => {
                let file = File::open(path).await.map_err(HarnessError::io(path))?;
                Self::read(BufReader::new(file)).await
            }
        }
    }

    /// Stream the manifest document `input`, one triple at a time.
    async fn read(input: impl AsyncBufRead + Unpin) -> Result<Self, HarnessError> {
        let config = Config::new(
            Iri::parse_owned(MANIFEST_SCOPE.to_owned())?,
            Iri::parse_owned(MANIFEST_BASE.to_owned())?,
            NonZeroUsize::new(MAX_MANIFEST_BYTES).expect("nonzero"),
        )
        // The manifest embeds whole ontologies as string literals.
        .with_state_limits(MAX_LITERAL_BYTES, MAX_LITERAL_BYTES);
        let mut reader = RdfXmlReader::new(input, config);
        let mut manifest = Self {
            cases: BTreeMap::new(),
        };
        while let Some(triple) = reader.next_triple().await? {
            manifest.observe(&triple);
        }
        Ok(manifest)
    }

    fn observe(&mut self, triple: &Triple) {
        let Subject::Iri(subject) = triple.subject() else {
            return;
        };
        let predicate = triple.predicate().as_str();
        let id = TestCaseId::new(subject.as_str().to_owned());
        let case = || TestCase::new(id.clone());
        match (predicate, triple.object()) {
            (RDF_TYPE, Term::Iri(object)) => {
                if let Some(term) = TestTerm::of(object.as_str()) {
                    self.cases
                        .entry(id.clone())
                        .or_insert_with(case)
                        .add_type(term.local());
                }
            }
            (predicate, object) => {
                let Some(term) = TestTerm::of(predicate) else {
                    return;
                };
                let entry = self.cases.entry(id.clone()).or_insert_with(case);
                entry.observe_property(term.local(), object);
            }
        }
    }

    /// The approved test cases in IRI order.
    pub(crate) fn approved(&self) -> impl Iterator<Item = &TestCase> {
        self.cases
            .values()
            .filter(|case| case.status() == Status::Approved)
    }

    /// The imported ontologies: every entry with an ontology IRI.
    pub(crate) fn catalog(&self) -> ImportCatalog<'_> {
        ImportCatalog::of(self.cases.values())
    }

    /// Every test case.
    pub(crate) fn len(&self) -> usize {
        self.cases.len()
    }
}

impl TestCase {
    fn observe_property(&mut self, property: &str, object: &Term) {
        match (property, object) {
            ("status", Term::Iri(value)) => {
                if let Some(status) = TestTerm::of(value.as_str())
                    .and_then(|term| Status::from_test_term(term.local()))
                {
                    self.set_status(status);
                }
            }
            ("species", Term::Iri(value)) => {
                if let Some(label) = TestTerm::of(value.as_str())
                    .and_then(|term| Label::from_test_term(term.local()))
                {
                    self.add_species(label);
                }
            }
            ("profile", Term::Iri(value)) => {
                if let Some(label) = TestTerm::of(value.as_str())
                    .and_then(|term| Label::from_test_term(term.local()))
                {
                    self.add_profile(label);
                }
            }
            ("importedOntology", Term::Iri(entry)) => {
                self.add_imported(TestCaseId::new(entry.as_str().to_owned()));
            }
            ("importedOntologyIRI", Term::Iri(iri)) => {
                self.set_ontology_iri(iri.as_str().to_owned())
            }
            (property, Term::Literal(literal)) => {
                if let Some((role, syntax)) = rendering_property(property) {
                    self.add_rendering(role, syntax, literal.lexical().to_owned());
                }
            }
            _ => {}
        }
    }
}

/// Split `rdfXmlPremiseOntology` into its syntax and role.
fn rendering_property(property: &str) -> Option<(OntologyRole, Syntax)> {
    let split = property.find(|c: char| c.is_ascii_uppercase())?;
    let (prefix, suffix) = property.split_at(split);
    let (prefix, suffix) = match (prefix, suffix) {
        ("rdf", rest) => ("rdfXml", rest.strip_prefix("Xml")?),
        ("owl", rest) => ("owlXml", rest.strip_prefix("Xml")?),
        other => other,
    };
    Some((
        OntologyRole::from_property_suffix(suffix)?,
        Syntax::from_property_prefix(prefix)?,
    ))
}
