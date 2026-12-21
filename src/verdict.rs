//! Profile membership verdicts: one owl-profile-validator `MembershipScan`
//! over an imports closure, streamed one ontology document after another,
//! answers OWL 2 DL and the three profiles together.

use std::convert::Infallible;
use std::fmt::Write as _;

use futures_util::stream::{self, Stream, StreamExt as _};
use owl_profile_validator::{
    CheckBudget, ClosureItem, DocumentId, MembershipReport, MembershipScan, Profile, SinkFlow,
    Target, TargetSet, Verdict as ScanVerdict, Violation, ViolationSink,
};

use crate::error::HarnessError;
use crate::label::Label;
use crate::label_verdicts::LabelVerdicts;
use crate::ontology::ParsedOntology;

/// Work budget per closure-wide check, scaled by closure size.
const WORK_PER_AXIOM: usize = 4096;

/// Whether the ontologies of one role belong to a species or profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Verdict {
    Member,
    /// Excluded; the checks that reported, or why no scan was possible.
    Excluded(String),
    /// No check reported a violation, but at least one could not finish.
    /// Never a member, never excluded.
    Undecided(String),
    /// No rendering of the role could be read, so nothing was scanned.
    Unread,
}

/// The verdict of a whole test case: a case is in a profile when every
/// ontology of it is (OWL 2 Conformance §3.1.1.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CaseVerdict {
    /// Every ontology is a member.
    Member,
    /// At least one ontology is excluded, which settles the case whatever
    /// the others are.
    Excluded,
    /// No ontology is excluded, but at least one is undecided; the first
    /// reason.
    Undecided(String),
    /// A role had no readable rendering.
    Unread,
}

impl CaseVerdict {
    /// Combine the verdicts of the case's ontologies.
    pub(crate) fn of(verdicts: &[Verdict]) -> Self {
        if verdicts.contains(&Verdict::Unread) {
            return Self::Unread;
        }
        if verdicts
            .iter()
            .any(|verdict| matches!(verdict, Verdict::Excluded(_)))
        {
            return Self::Excluded;
        }
        verdicts
            .iter()
            .find_map(|verdict| match verdict {
                Verdict::Undecided(reason) => Some(Self::Undecided(reason.clone())),
                _ => None,
            })
            .unwrap_or(Self::Member)
    }
}

impl Label {
    /// What the validator checks for this label. A profile target includes
    /// every OWL 2 DL restriction.
    const fn target(self) -> Target {
        match self {
            Self::Dl => Target::OwlDl,
            Self::El => Target::Profile(Profile::El),
            Self::Ql => Target::Profile(Profile::Ql),
            Self::Rl => Target::Profile(Profile::Rl),
        }
    }
}

impl ParsedOntology {
    /// This document as closure items: its ontology header, then its
    /// ontology annotations, then its axioms.
    fn closure_items(&self, document: DocumentId) -> impl Iterator<Item = ClosureItem> + '_ {
        let header = std::iter::once(ClosureItem::ontology(document, self.id()));
        let annotations = self
            .annotations()
            .iter()
            .cloned()
            .map(move |annotation| ClosureItem::ontology_annotation(document, annotation));
        let axioms = self
            .axioms()
            .iter()
            .cloned()
            .map(move |axiom| ClosureItem::axiom(document, axiom));
        header.chain(annotations).chain(axioms)
    }

    /// The verdict for every label on this document alone.
    pub(crate) async fn verdicts(&self) -> Result<LabelVerdicts, HarnessError> {
        Membership::of(self.axioms().len())
            .verdicts(std::iter::once(self))
            .await
    }
}

/// The membership questions about one imports closure: every label, asked
/// in one scan.
pub(crate) struct Membership {
    budget: CheckBudget,
}

impl Membership {
    /// The questions about a closure of `axioms` axioms.
    pub(crate) fn of(axioms: usize) -> Self {
        Self {
            budget: CheckBudget::new(WORK_PER_AXIOM.saturating_mul(axioms.max(1))),
        }
    }

    /// The closure as the validator reads it: each document's items in
    /// turn, cloned only when the scan asks for the next one.
    fn items<'a>(
        documents: impl Iterator<Item = &'a ParsedOntology> + Send + 'a,
    ) -> impl Stream<Item = Result<ClosureItem, Infallible>> + Send + 'a {
        stream::iter(
            documents
                .enumerate()
                .flat_map(|(index, ontology)| ontology.closure_items(DocumentId::new(index))),
        )
        .map(Ok)
    }

    /// Scan `documents` once, the root ontology first, then everything it
    /// imports, for all four targets.
    pub(crate) async fn verdicts<'a>(
        &self,
        documents: impl Iterator<Item = &'a ParsedOntology> + Send + 'a,
    ) -> Result<LabelVerdicts, HarnessError> {
        let mut first = FirstViolations::default();
        let scanned = MembershipScan::new(TargetSet::ALL, self.budget)
            .scan(Self::items(documents), &mut first)
            .await
            .map_err(|error| HarnessError::Membership(error.to_string()))?;
        let mut missing = None;
        let verdicts = LabelVerdicts::each(|label| match scanned.verdict(label.target()) {
            Some(ScanVerdict::Member(_)) => Verdict::Member,
            Some(ScanVerdict::NonMember(report)) => {
                Verdict::Excluded(first.excluded(label, report))
            }
            Some(ScanVerdict::Undecided(report)) => Verdict::Undecided(undecided(report)),
            None => {
                missing.get_or_insert(label);
                Verdict::Unread
            }
        });
        match missing {
            Some(label) => Err(HarnessError::Membership(format!(
                "the scan returned no verdict for {label}"
            ))),
            None => Ok(verdicts),
        }
    }
}

/// Keeps where the first violation against each label is; the reports have
/// the counts.
#[derive(Default)]
struct FirstViolations {
    sites: [Option<String>; Label::ALL.len()],
}

impl FirstViolations {
    /// Every check that reported against `label`, with its count, and the
    /// first site.
    fn excluded(&self, label: Label, report: &MembershipReport) -> String {
        let mut text = String::new();
        for (check, count) in report.violated() {
            let separator = if text.is_empty() { "" } else { ", " };
            let _ = write!(text, "{separator}{} x{count}", check.name());
        }
        if let Some(site) = &self.sites[label.index()] {
            let _ = write!(text, "; first at {site}");
        }
        text
    }
}

impl ViolationSink for FirstViolations {
    type Error = Infallible;

    async fn report(&mut self, violation: Violation<'_>) -> Result<SinkFlow, Self::Error> {
        for label in Label::ALL {
            let site = &mut self.sites[label.index()];
            if site.is_none() && violation.targets.contains(label.target()) {
                *site = Some(format!("{} ({})", violation.site, violation.check().name()));
            }
        }
        Ok(SinkFlow::Continue)
    }
}

/// Every check that could not finish, with its reason.
fn undecided(report: &MembershipReport) -> String {
    let mut text = String::new();
    for (check, reason) in report.undecided() {
        let separator = if text.is_empty() { "" } else { "; " };
        let _ = write!(text, "{separator}{} {reason}", check.name());
    }
    text
}

#[cfg(test)]
mod tests {
    use iri_rfc3987::Iri;
    use owl_structural_model::{Axiom, ClassExpression, Entity, ObjectPropertyExpression};

    use super::*;

    fn class(name: &str) -> Iri<String> {
        Iri::parse_owned(format!("http://example.org/{name}")).expect("a valid IRI")
    }

    /// `SubClassOf(:A :B)` with both classes declared: in every profile.
    fn taxonomy() -> ParsedOntology {
        let mut ontology = ParsedOntology::default();
        ontology.add_axiom(Axiom::declaration(Entity::class(class("A"))));
        ontology.add_axiom(Axiom::declaration(Entity::class(class("B"))));
        ontology.add_axiom(Axiom::sub_class_of(
            ClassExpression::named(class("A")),
            ClassExpression::named(class("B")),
        ));
        ontology
    }

    #[tokio::test]
    async fn a_taxonomy_is_a_member_of_every_label() {
        let verdicts = taxonomy().verdicts().await.expect("the scan runs");
        assert_eq!(verdicts, LabelVerdicts::uniform(&Verdict::Member));
    }

    /// `ReflexiveObjectProperty(:p)` is outside RL only (OWL 2 Profiles
    /// §4.2.5): one scan gives each label its own verdict and its own
    /// first site.
    #[tokio::test]
    async fn one_scan_gives_each_label_its_own_verdict() {
        let mut ontology = taxonomy();
        let property = class("p");
        ontology.add_axiom(Axiom::declaration(Entity::object_property(
            property.clone(),
        )));
        ontology.add_axiom(Axiom::reflexive_object_property(
            ObjectPropertyExpression::named(property),
        ));
        let verdicts = ontology.verdicts().await.expect("the scan runs");
        for label in [Label::Dl, Label::El, Label::Ql] {
            assert_eq!(verdicts.of(label), &Verdict::Member, "{label}");
        }
        let Verdict::Excluded(reason) = verdicts.of(Label::Rl) else {
            panic!("expected RL to exclude the ontology, got {verdicts:?}");
        };
        assert!(reason.contains("; first at "), "{reason}");
    }

    #[tokio::test]
    async fn an_exhausted_budget_is_undecided_not_a_member_and_not_excluded() {
        let ontology = taxonomy();
        let membership = Membership {
            budget: CheckBudget::new(1),
        };
        let verdicts = membership
            .verdicts(std::iter::once(&ontology))
            .await
            .expect("the scan runs");
        for label in Label::ALL {
            let Verdict::Undecided(reason) = verdicts.of(label) else {
                panic!("{label}: expected undecided, got {verdicts:?}");
            };
            assert!(reason.contains("gave up after 1 work units"), "{reason}");
        }
    }

    #[test]
    fn one_excluded_ontology_settles_the_case() {
        let verdicts = [
            Verdict::Undecided("budget".to_owned()),
            Verdict::Excluded("check_axiom_form x1".to_owned()),
            Verdict::Member,
        ];
        assert_eq!(CaseVerdict::of(&verdicts), CaseVerdict::Excluded);
    }

    #[test]
    fn an_undecided_ontology_leaves_the_case_undecided() {
        let verdicts = [Verdict::Member, Verdict::Undecided("budget".to_owned())];
        assert_eq!(
            CaseVerdict::of(&verdicts),
            CaseVerdict::Undecided("budget".to_owned())
        );
        assert_eq!(
            CaseVerdict::of(&[Verdict::Member, Verdict::Member]),
            CaseVerdict::Member
        );
    }

    #[test]
    fn an_unread_role_is_not_a_verdict() {
        let verdicts = [Verdict::Excluded("x".to_owned()), Verdict::Unread];
        assert_eq!(CaseVerdict::of(&verdicts), CaseVerdict::Unread);
    }
}
