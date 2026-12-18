//! A profile membership verdict composed from every owl-profile-validator check.

use std::fmt;

use owl_profile_validator::{
    AnnotationPropertyDeclarationCoverage, AnonymousIndividualGraph, AnonymousOperands,
    AxiomPosition, ClosureCheck, DatatypeAdmission, DatatypeDefinitionOrder, DatatypeDefinitions,
    DeclarationDisjointness, DefinedDatatypeUses, DocumentId, EntityDeclarationCoverage, Profile,
    PropertyHierarchyRegularity, ReservedDeclarations, ScopedAxiom, SimpleObjectProperties,
    check_reserved_ontology_iri,
};

use crate::label::Label;
use crate::ontology::ParsedOntology;
use crate::profile_rules::ProfileRules;

/// Work budget per global check, scaled by document size.
const WORK_PER_AXIOM: usize = 4096;

/// Whether an ontology belongs to a species or profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Verdict {
    Member,
    /// Excluded; the first rule that fired.
    Excluded(String),
    /// A check ran out of budget or could not decide a literal.
    Undecided(String),
}

impl Verdict {
    fn excluded(rule: &str, evidence: impl fmt::Debug) -> Self {
        Self::Excluded(format!("{rule}: {evidence:?}"))
    }

    fn undecided(rule: &str, evidence: impl fmt::Debug) -> Self {
        Self::Undecided(format!("{rule}: {evidence:?}"))
    }
}

impl ParsedOntology {
    /// The verdict for `label`. Profiles are restrictions of OWL 2 DL.
    pub(crate) async fn verdict(&self, label: Label) -> Verdict {
        let dl = self.dl_verdict().await;
        let profile = match label {
            Label::Dl => return dl,
            Label::El => Profile::El,
            Label::Ql => Profile::Ql,
            Label::Rl => Profile::Rl,
        };
        match dl {
            Verdict::Member => ProfileRules::new(profile).verdict(self).await,
            other => other,
        }
    }

    fn budget(&self) -> usize {
        WORK_PER_AXIOM.saturating_mul(self.axioms().len().max(1))
    }

    async fn dl_verdict(&self) -> Verdict {
        let budget = self.budget();
        let axioms = self.axioms();
        if let Some(position) = check_reserved_ontology_iri(&self.id()).await {
            return Verdict::excluded("reserved ontology IRI", position);
        }
        let checks = [
            closure(
                EntityDeclarationCoverage::new(budget),
                axioms,
                "entity declaration coverage",
            )
            .await,
            closure(
                AnnotationPropertyDeclarationCoverage::new(budget),
                axioms,
                "annotation property declarations",
            )
            .await,
            closure(
                ReservedDeclarations::new(budget),
                axioms,
                "reserved vocabulary declarations",
            )
            .await,
            closure(
                DeclarationDisjointness::new(budget),
                axioms,
                "declaration disjointness",
            )
            .await,
            closure(DatatypeAdmission::new(budget), axioms, "datatype admission").await,
            closure(
                DatatypeDefinitions::new(budget),
                axioms,
                "datatype definitions",
            )
            .await,
            closure(
                DatatypeDefinitionOrder::new(budget),
                axioms,
                "datatype definition order",
            )
            .await,
            closure(
                DefinedDatatypeUses::new(budget),
                axioms,
                "defined datatype uses",
            )
            .await,
            closure(
                SimpleObjectProperties::new(budget),
                axioms,
                "simple object properties",
            )
            .await,
            closure(
                PropertyHierarchyRegularity::new(budget),
                axioms,
                "property hierarchy regularity",
            )
            .await,
        ];
        if let Some(verdict) = checks
            .into_iter()
            .find(|verdict| *verdict != Verdict::Member)
        {
            return verdict;
        }
        // One document: the anonymous individuals of this ontology share a scope.
        let scoped: Vec<ScopedAxiom> = axioms
            .iter()
            .map(|axiom| ScopedAxiom::new(DocumentId::new(0), axiom.clone()))
            .collect();
        let documents = [
            closure(
                AnonymousIndividualGraph::new(budget),
                &scoped,
                "anonymous individual graph",
            )
            .await,
            closure(
                AnonymousOperands::new(budget),
                &scoped,
                "anonymous operands",
            )
            .await,
        ];
        if let Some(verdict) = documents
            .into_iter()
            .find(|verdict| *verdict != Verdict::Member)
        {
            return verdict;
        }
        ProfileRules::dl().verdict(self).await
    }
}

/// Feed the items through `check` one at a time.
pub(crate) async fn closure<C, I>(mut check: C, items: &[I], rule: &str) -> Verdict
where
    C: ClosureCheck<I>,
    C::Violation: fmt::Debug,
    C::Error: fmt::Debug,
{
    for (ordinal, item) in (0u64..).zip(items) {
        if check.is_decided() {
            break;
        }
        if let Err(error) = check.observe(AxiomPosition::new(ordinal), item).await {
            return Verdict::undecided(rule, error);
        }
    }
    match check.finish().await {
        Ok(None) => Verdict::Member,
        Ok(Some(violation)) => Verdict::excluded(rule, violation),
        Err(error) => Verdict::undecided(rule, error),
    }
}
