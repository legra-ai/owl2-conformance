//! One W3C OWL 2 test case as described by the manifest.

use std::collections::BTreeMap;
use std::fmt;

use crate::label::{Label, LabelSet};
use crate::syntax::{OntologyRole, Syntax};

/// The test case IRI, e.g. `http://owl.semanticweb.org/id/Bnode2somevaluesfrom`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct TestCaseId(String);

impl TestCaseId {
    pub(crate) const fn new(iri: String) -> Self {
        Self(iri)
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }

    /// The last path segment of the IRI, e.g. `Bnode2somevaluesfrom`.
    pub(crate) fn local(&self) -> &str {
        self.0.rsplit('/').next().unwrap_or(&self.0)
    }
}

impl fmt::Display for TestCaseId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.local())
    }
}

/// The review status of a test case.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Status {
    Approved,
    Proposed,
    Extracredit,
    Rejected,
    Unstated,
}

impl Status {
    pub(crate) fn from_test_term(local: &str) -> Option<Self> {
        match local {
            "Approved" => Some(Self::Approved),
            "Proposed" => Some(Self::Proposed),
            "Extracredit" => Some(Self::Extracredit),
            "Rejected" => Some(Self::Rejected),
            _ => None,
        }
    }
}

/// A test case and every rendering it carries.
#[derive(Debug)]
pub(crate) struct TestCase {
    id: TestCaseId,
    status: Status,
    species: LabelSet,
    profiles: LabelSet,
    types: Vec<String>, // bounded: a handful of rdf:type values per case
    /// The manifest entries of the ontologies this case imports.
    imported: Vec<TestCaseId>, // bounded: a handful per case
    /// The ontology IRI of an imported-ontology entry.
    ontology_iri: Option<String>,
    renderings: BTreeMap<(OntologyRole, Syntax), String>, // bounded: at most 4 roles x 5 syntaxes
}

impl TestCase {
    pub(crate) fn new(id: TestCaseId) -> Self {
        Self {
            id,
            status: Status::Unstated,
            species: LabelSet::default(),
            profiles: LabelSet::default(),
            types: Vec::new(),
            imported: Vec::new(),
            ontology_iri: None,
            renderings: BTreeMap::new(),
        }
    }

    pub(crate) const fn id(&self) -> &TestCaseId {
        &self.id
    }

    pub(crate) const fn status(&self) -> Status {
        self.status
    }

    pub(crate) fn set_status(&mut self, status: Status) {
        self.status = status;
    }

    pub(crate) fn add_species(&mut self, label: Label) {
        self.species.insert(label);
    }

    pub(crate) fn add_profile(&mut self, label: Label) {
        self.profiles.insert(label);
    }

    pub(crate) fn add_type(&mut self, local: &str) {
        self.types.push(local.to_owned());
    }

    pub(crate) fn add_imported(&mut self, entry: TestCaseId) {
        self.imported.push(entry);
    }

    pub(crate) fn set_ontology_iri(&mut self, iri: String) {
        self.ontology_iri = Some(iri);
    }

    /// The ontology IRI under which an imported-ontology entry is imported.
    pub(crate) fn ontology_iri(&self) -> Option<&str> {
        self.ontology_iri.as_deref()
    }

    pub(crate) fn add_rendering(&mut self, role: OntologyRole, syntax: Syntax, text: String) {
        self.renderings.insert((role, syntax), text);
    }

    /// Whether the test case expects `label` for its premise or input ontology.
    ///
    /// The DL species is `test:species test:DL`; the profiles are
    /// `test:profile`. A DL label is implied by any profile label.
    pub(crate) fn expects(&self, label: Label) -> bool {
        match label {
            Label::Dl => self.species.contains(Label::Dl),
            profile => self.profiles.contains(profile),
        }
    }

    /// The manifest entries of the ontologies this case imports.
    pub(crate) fn imported(&self) -> &[TestCaseId] {
        &self.imported
    }

    /// The renderings, ordered by role then syntax.
    pub(crate) fn renderings(&self) -> impl Iterator<Item = (OntologyRole, Syntax, &str)> {
        self.renderings
            .iter()
            .map(|((role, syntax), text)| (*role, *syntax, text.as_str()))
    }

    /// The renderings of one role.
    pub(crate) fn renderings_of(&self, role: OntologyRole) -> impl Iterator<Item = (Syntax, &str)> {
        self.renderings()
            .filter(move |(candidate, _, _)| *candidate == role)
            .map(|(_, syntax, text)| (syntax, text))
    }
}
