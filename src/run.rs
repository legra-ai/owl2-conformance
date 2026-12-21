//! Runs checks (a)-(d) on one test case.

use iri_rfc3987::Iri;

use crate::erratum::Erratum;
use crate::error::HarnessError;
use crate::imports::{ImportCatalog, ImportClosure, ImportFailure, ImportedDeclarations};
use crate::label::Label;
use crate::label_verdicts::RoleVerdicts;
use crate::normative::Normative;
use crate::outcome::{CaseOutcome, Check, IMPORTS_UNRESOLVED};
use crate::read::{DocumentScope, Parsed, PropertyRoles};
use crate::role::RoleDocuments;
use crate::syntax::{OntologyRole, Syntax};
use crate::test_case::TestCase;
use crate::verdict::{CaseVerdict, Verdict};
use crate::write::{Expected, RoundTrip};

impl TestCase {
    /// Run every check on this case.
    pub(crate) async fn run(
        &self,
        catalog: &ImportCatalog<'_>,
    ) -> Result<CaseOutcome, HarnessError> {
        let mut outcome = CaseOutcome::default();
        let imports = match self.imported() {
            [] => Ok(ImportClosure::default()),
            _ => catalog.closure(self).await,
        };
        let unresolved = ImportClosure::default();
        let closure = imports.as_ref().unwrap_or(&unresolved);
        // bounded: at most four roles per case
        let mut structural: Vec<Normative> = Vec::new();
        let mut borrowed = closure.declarations().clone();
        let mut owl1_typing = false;
        for role in [
            OntologyRole::Premise,
            OntologyRole::Input,
            OntologyRole::Conclusion,
            OntologyRole::NonConclusion,
        ] {
            let scope = self.scope(role)?;
            let mut documents = self
                .parse_role(role, &scope, closure.declarations(), &mut outcome)
                .await;
            if documents.is_empty() {
                if let Some(erratum) = documents.unreadable_erratum() {
                    structural.push(Normative::Erratum(erratum));
                }
                continue;
            }
            let rendered = Iri::parse_owned(format!(
                "urn:owl2-conformance:{}:{role}:rendered",
                self.id()
            ))?;
            documents
                .add_written(&scope, &rendered, closure.declarations())
                .await;
            for (syntax, check) in documents.agreements().await {
                outcome.agreements.push((role, syntax, check));
            }
            self.round_trip_role(
                role,
                &documents,
                &scope,
                closure.declarations(),
                &mut outcome,
            )
            .await?;
            owl1_typing |= documents.types_properties_by_characteristic_only();
            let normative = documents.into_normative(&borrowed).await;
            if role == OntologyRole::Premise
                && let Some(premise) = normative.ontology()
            {
                borrowed.add(premise);
            }
            structural.push(normative.with_imports(closure));
        }
        if let Err(ImportFailure::Unmapped(failure)) = &imports {
            // The axiom closure includes a graph that is not OWL 2 DL.
            structural.push(Normative::NotDl(failure.clone()));
        }
        // bounded: at most five entries, one scan each
        let mut scanned: Vec<RoleVerdicts> = Vec::with_capacity(structural.len());
        for normative in &structural {
            scanned.push(normative.verdicts().await?);
        }
        for label in Label::ALL {
            outcome.verdicts.push((
                label,
                self.verdict_check(
                    &structural,
                    &scanned,
                    imports.as_ref().err(),
                    owl1_typing,
                    label,
                ),
            ));
        }
        Ok(outcome)
    }

    /// The erratum under which the verdict matches the label, once each
    /// explained RDF/XML graph is repaired.
    ///
    /// An undecided or unread role explains nothing: the repaired verdict
    /// is then unknown.
    fn explained_erratum(
        scanned: &[RoleVerdicts],
        label: Label,
        expected: bool,
    ) -> Option<Erratum> {
        let mut erratum = None;
        let mut all_members = true;
        for role in scanned {
            let verdict = match role.explained(label) {
                Some((verdict, explained)) => {
                    erratum.get_or_insert(explained);
                    verdict
                }
                None => role.own(label),
            };
            match verdict {
                Verdict::Member => {}
                Verdict::Excluded(_) => all_members = false,
                Verdict::Undecided(_) | Verdict::Unread => return None,
            }
        }
        erratum.filter(|_| all_members == expected)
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
        declarations: &ImportedDeclarations,
        outcome: &mut CaseOutcome,
    ) -> RoleDocuments {
        let mut documents = RoleDocuments::default();
        let mut roles = PropertyRoles::default();
        for (syntax, text) in self.renderings_of(role) {
            match syntax.read(text.as_bytes(), scope, &roles).await {
                Ok(Parsed::Ontology(ontology)) => {
                    roles = PropertyRoles::of(&ontology);
                    outcome.parses.push((role, syntax, Check::Pass));
                    documents.add_ontology(syntax, *ontology);
                }
                Ok(Parsed::Graph(graph)) => {
                    outcome.parses.push((role, syntax, Check::Pass));
                    documents.add_graph(syntax, graph, declarations).await;
                }
                Err(failure) => {
                    let check = match (syntax, Erratum::redeclares_standard_prefix(text)) {
                        (Syntax::Functional, Some(erratum)) => Check::Erratum(erratum),
                        _ => Check::Fail(failure.0),
                    };
                    if let Check::Erratum(erratum) = check {
                        documents.errata.push(erratum);
                    }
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
        declarations: &ImportedDeclarations,
        outcome: &mut CaseOutcome,
    ) -> Result<(), HarnessError> {
        let mapping =
            Iri::parse_owned(format!("urn:owl2-conformance:{}:{role}:written", self.id()))?;
        if let Some((_, ontology)) = documents.reference() {
            for syntax in Syntax::ALL {
                let trip = syntax
                    .round_trip(ontology, scope, &mapping, declarations)
                    .await;
                outcome.round_trips.push((role, syntax, trip.check(syntax)));
            }
        } else if let Some(graph) = documents.graph() {
            for syntax in [Syntax::RdfXml, Syntax::Turtle] {
                let trip = syntax.graph_round_trip(graph, scope).await;
                outcome.round_trips.push((role, syntax, trip.check(syntax)));
            }
        }
        Ok(())
    }

    /// A test is in a profile when every ontology of the test is (OWL 2
    /// Conformance §3.1.1.1: premise, conclusion and non-conclusion alike).
    /// One excluded ontology settles the case; without one, an undecided
    /// ontology leaves the case undecided.
    fn verdict_check(
        &self,
        ontologies: &[Normative],
        scanned: &[RoleVerdicts],
        imports: Option<&ImportFailure>,
        owl1_typing: bool,
        label: Label,
    ) -> Check {
        if ontologies.is_empty() {
            return Check::Fail(format!("{label}: the case has no ontology to validate"));
        }
        if imports == Some(&ImportFailure::Missing) {
            return Check::Blocked(IMPORTS_UNRESOLVED);
        }
        let expected = self.expects(label);
        if let Some(erratum) = ontologies.iter().find_map(Normative::erratum) {
            return Check::Erratum(erratum);
        }
        let verdicts: Vec<Verdict> = scanned // bounded: at most four roles
            .iter()
            .map(|role| role.own(label).clone())
            .collect();
        let actual = match CaseVerdict::of(&verdicts) {
            CaseVerdict::Member => true,
            CaseVerdict::Excluded => false,
            CaseVerdict::Undecided(reason) => {
                return Check::Undecided(format!("{label}: {reason}"));
            }
            CaseVerdict::Unread => {
                return Check::Fail(format!("{label}: no rendering of a role could be read"));
            }
        };
        if actual == expected {
            return Check::Pass;
        }
        if let Some(erratum) = Self::explained_erratum(scanned, label, expected) {
            return Check::Erratum(erratum);
        }
        if !expected && owl1_typing {
            return Check::Erratum(Erratum::Owl1SpeciesLabel);
        }
        if let Some(erratum) = Erratum::of_label(self.id(), ontologies, label, expected) {
            return Check::Erratum(erratum);
        }
        let reasons: Vec<String> = verdicts // bounded: at most four roles
            .iter()
            .map(|verdict| match verdict {
                Verdict::Member => "member".to_owned(),
                Verdict::Excluded(reason) => format!("excluded by {reason}"),
                Verdict::Undecided(reason) => format!("undecided: {reason}"),
                Verdict::Unread => "unread".to_owned(),
            })
            .collect();
        Check::Fail(format!(
            "{label}: expected {expected}, validator says {actual} ({})",
            reasons.join("; ")
        ))
    }
}

impl RoundTrip {
    fn check(&self, syntax: Syntax) -> Check {
        match self {
            Self::WriteFailed(failure) => match failure.limit() {
                Some(limit) => Check::Erratum(limit),
                None => Check::Fail(format!("write: {}", failure.message())),
            },
            Self::ReadFailed(failure) => Check::Fail(format!("re-read: {}", failure.0)),
            Self::MappingFailed(failure) => Check::Fail(format!("re-map: {failure}")),
            Self::Written { expected, actual } => match (expected.as_ref(), actual.as_ref()) {
                (Expected::Ontology(expected), Parsed::Ontology(actual)) => {
                    match expected.structural_difference(actual) {
                        None => Check::Pass,
                        Some(_)
                            if syntax == Syntax::Manchester
                                && expected.agrees_in_manchester(actual) =>
                        {
                            Check::Pass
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
