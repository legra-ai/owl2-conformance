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
    /// The validator found no violation but a check could not finish, so
    /// the case is neither in nor outside the label; the reason names the
    /// checks. Never counted as a pass or as a failure.
    Undecided(String),
    /// The check has no subject here; not counted in the totals.
    NotApplicable(&'static str),
}

/// Why a case with imported ontologies is not validated alone.
pub(crate) const IMPORTS_UNRESOLVED: &str =
    "an imported ontology is not embedded in the manifest as RDF/XML";

/// All outcomes for one test case.
#[derive(Debug, Default)]
pub(crate) struct CaseOutcome {
    /// (a) every provided rendering parses.
    pub(crate) parses: Vec<(OntologyRole, Syntax, Check)>,
    /// (b) each rendering of one role gives the structural ontology of the
    /// role's reference rendering.
    pub(crate) agreements: Vec<(OntologyRole, Syntax, Check)>,
    /// (c) each writer round-trips the ontology or graph.
    pub(crate) round_trips: Vec<(OntologyRole, Syntax, Check)>,
    /// (d) the validator verdict matches the label.
    pub(crate) verdicts: Vec<(Label, Check)>,
}
