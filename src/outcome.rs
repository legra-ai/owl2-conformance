//! Outcomes of the four checks for one test case.

use crate::erratum::Erratum;
use crate::label::Label;
use crate::syntax::{OntologyRole, Syntax};

/// The result of one check on one subject.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Check {
    Pass,
    Fail(String),
    /// Not executable with the current crates; the reason names the gap.
    Blocked(&'static str),
    /// Fails for a documented test-case or syntax erratum.
    Erratum(Erratum),
}

/// Why RDF renderings cannot be compared or validated as OWL.
pub(crate) const NO_GRAPH_REVERSE_MAPPING: &str =
    "owl-rdf-mapping has no whole-graph RDF-to-OWL translation (only rooted read_axiom)";

/// Why a case with imported ontologies is not validated alone.
pub(crate) const IMPORTS_UNRESOLVED: &str =
    "imports closure needs the case's imported RDF/XML ontologies";

/// All outcomes for one test case.
#[derive(Debug, Default)]
pub(crate) struct CaseOutcome {
    /// (a) every provided rendering parses.
    pub(crate) parses: Vec<(OntologyRole, Syntax, Check)>,
    /// (b) all renderings of one role give the same structural ontology.
    pub(crate) agreements: Vec<(OntologyRole, Check)>,
    /// (c) each writer round-trips the ontology or graph.
    pub(crate) round_trips: Vec<(OntologyRole, Syntax, Check)>,
    /// (d) the validator verdict matches the label.
    pub(crate) verdicts: Vec<(Label, Check)>,
}
