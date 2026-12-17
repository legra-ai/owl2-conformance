//! Runs checks (a)-(d) on one test case.

use iri_rfc3987::Iri;

use crate::erratum::Erratum;
use crate::error::HarnessError;
use crate::graph::Graph;
use crate::label::Label;
use crate::ontology::ParsedOntology;
use crate::outcome::{CaseOutcome, Check, IMPORTS_UNRESOLVED, NO_GRAPH_REVERSE_MAPPING};
use crate::read::{DocumentScope, Parsed, PropertyRoles};
use crate::syntax::{OntologyRole, Syntax};
use crate::test_case::TestCase;
use crate::verdict::Verdict;
use crate::write::{Expected, RoundTrip};

/// The documents parsed from one role of a test case.
#[derive(Default)]
struct RoleDocuments {
    ontologies: Vec<(Syntax, ParsedOntology)>, // bounded: at most five syntaxes
    graphs: Vec<(Syntax, Graph)>,              // bounded: at most five syntaxes
}

impl TestCase {
    /// Run every check on this case.
    pub(crate) async fn run(&self) -> Result<CaseOutcome, HarnessError> {
        let mut outcome = CaseOutcome::default();
        // bounded: at most four roles per case
        let mut structural: Vec<Option<ParsedOntology>> = Vec::new();
        for role in [
            OntologyRole::Premise,
            OntologyRole::Input,
            OntologyRole::Conclusion,
            OntologyRole::NonConclusion,
        ] {
            let scope = self.scope(role)?;
            let documents = self.parse_role(role, &scope, &mut outcome).await;
            if documents.ontologies.is_empty() && documents.graphs.is_empty() {
                continue;
            }
            outcome.agreements.push((role, documents.agreement()));
            self.round_trip_role(role, &documents, &scope, &mut outcome)
                .await?;
            structural.push(
                documents
                    .ontologies
                    .into_iter()
                    .next()
                    .map(|(_, ontology)| ontology),
            );
        }
        for label in Label::ALL {
            outcome
                .verdicts
                .push((label, self.verdict_check(&structural, label)));
        }
        Ok(outcome)
    }

    fn scope(&self, role: OntologyRole) -> Result<DocumentScope, HarnessError> {
        let base = format!("{}/{role}", self.id().as_str());
        Ok(DocumentScope::new(
            Iri::parse_owned(format!("urn:owl2-conformance:{}:{role}", self.id()))?,
            Iri::parse_owned(base)?,
        ))
    }

    async fn parse_role(
        &self,
        role: OntologyRole,
        scope: &DocumentScope,
        outcome: &mut CaseOutcome,
    ) -> RoleDocuments {
        let mut documents = RoleDocuments::default();
        let mut roles = PropertyRoles::default();
        for (syntax, text) in self.renderings_of(role) {
            match syntax.read(text.as_bytes(), scope, &roles).await {
                Ok(Parsed::Ontology(ontology)) => {
                    roles = PropertyRoles::of(&ontology);
                    outcome.parses.push((role, syntax, Check::Pass));
                    documents.ontologies.push((syntax, *ontology));
                }
                Ok(Parsed::Graph(graph)) => {
                    outcome.parses.push((role, syntax, Check::Pass));
                    documents.graphs.push((syntax, graph));
                }
                Err(failure) => {
                    let check = match (syntax, Erratum::redeclares_standard_prefix(text)) {
                        (Syntax::Functional, Some(erratum)) => Check::Erratum(erratum),
                        _ => Check::Fail(failure.0),
                    };
                    outcome.parses.push((role, syntax, check));
                }
            }
        }
        documents
    }

    async fn round_trip_role(
        &self,
        role: OntologyRole,
        documents: &RoleDocuments,
        scope: &DocumentScope,
        outcome: &mut CaseOutcome,
    ) -> Result<(), HarnessError> {
        let mapping =
            Iri::parse_owned(format!("urn:owl2-conformance:{}:{role}:written", self.id()))?;
        if let Some((_, ontology)) = documents.ontologies.first() {
            for syntax in Syntax::ALL {
                let trip = syntax.round_trip(ontology, scope, &mapping).await;
                outcome.round_trips.push((role, syntax, trip.check(syntax)));
            }
        } else if let Some((_, graph)) = documents.graphs.first() {
            for syntax in [Syntax::RdfXml, Syntax::Turtle] {
                let trip = syntax.graph_round_trip(graph, scope).await;
                outcome.round_trips.push((role, syntax, trip.check(syntax)));
            }
        }
        Ok(())
    }

    /// A test is in a profile when every ontology of the test is (OWL 2
    /// Conformance §2.2: premise, conclusion and non-conclusion alike).
    fn verdict_check(&self, ontologies: &[Option<ParsedOntology>], label: Label) -> Check {
        if ontologies.is_empty() || ontologies.iter().any(Option::is_none) {
            return Check::Blocked(NO_GRAPH_REVERSE_MAPPING);
        }
        if self.imports_ontologies() {
            return Check::Blocked(IMPORTS_UNRESOLVED);
        }
        let expected = self.expects(label);
        let mut actual = true;
        for ontology in ontologies.iter().flatten() {
            match ontology.verdict(label) {
                Verdict::Member => {}
                Verdict::Excluded(_) => actual = false,
                Verdict::Undecided(reason) => {
                    return Check::Fail(format!("{label}: undecided ({reason})"));
                }
            }
        }
        if actual == expected {
            return Check::Pass;
        }
        if let Some(erratum) = Erratum::of_label(self.id(), label) {
            return Check::Erratum(erratum);
        }
        let reasons: Vec<String> = ontologies // bounded: at most four roles
            .iter()
            .flatten()
            .map(|ontology| format!("{:?}", ontology.verdict(label)))
            .collect();
        Check::Fail(format!(
            "{label}: expected {expected}, validator says {actual} ({})",
            reasons.join("; ")
        ))
    }
}

impl RoleDocuments {
    fn agreement(&self) -> Check {
        if !self.graphs.is_empty() && self.ontologies.len() + self.graphs.len() > 1 {
            return Check::Blocked(NO_GRAPH_REVERSE_MAPPING);
        }
        let Some(((first_syntax, first), rest)) = self.ontologies.split_first() else {
            return Check::Blocked("single RDF rendering");
        };
        if rest.is_empty() {
            return Check::Blocked("single rendering");
        }
        for (syntax, other) in rest {
            if let Some(difference) = first.structural_difference(other) {
                return Check::Fail(format!("{first_syntax} vs {syntax}: {difference}"));
            }
        }
        Check::Pass
    }
}

impl RoundTrip {
    fn check(&self, syntax: Syntax) -> Check {
        match self {
            Self::WriteFailed(failure) => Check::Fail(format!("write: {}", failure.0)),
            Self::ReadFailed(failure) => Check::Fail(format!("re-read: {}", failure.0)),
            Self::Written { expected, actual } => match (expected.as_ref(), actual.as_ref()) {
                (Expected::Ontology(expected), Parsed::Ontology(actual)) => {
                    match expected.structural_difference(actual) {
                        None => Check::Pass,
                        Some(_)
                            if syntax == Syntax::Manchester
                                && let Some(erratum) =
                                    Erratum::manchester_declarations(expected, actual) =>
                        {
                            Check::Erratum(erratum)
                        }
                        Some(difference) => Check::Fail(difference.to_string()),
                    }
                }
                (Expected::Graph(expected), Parsed::Graph(actual)) => {
                    match expected.first_difference(actual) {
                        None => Check::Pass,
                        Some(shape) => Check::Fail(format!("graph differs at {shape}")),
                    }
                }
                _ => Check::Fail("reader produced a different document kind".to_owned()),
            },
        }
    }
}
