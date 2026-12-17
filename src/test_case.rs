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
}

impl fmt::Display for TestCaseId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let local = self.0.rsplit('/').next().unwrap_or(&self.0);
        formatter.write_str(local)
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
    imports_ontologies: bool,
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
            imports_ontologies: false,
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

    pub(crate) fn mark_imports(&mut self) {
        self.imports_ontologies = true;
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

    /// Whether the case depends on separately supplied imported ontologies.
    pub(crate) const fn imports_ontologies(&self) -> bool {
        self.imports_ontologies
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
