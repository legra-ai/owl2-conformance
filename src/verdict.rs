//! A profile membership verdict composed from every owl-profile-validator check.

use std::fmt;

use owl_profile_validator::{
    AnnotationPropertyDeclarationCoverage, ClosureCheck, DatatypeAdmission,
    DatatypeDefinitionOrder, DatatypeDefinitions, DeclarationDisjointness, DefinedDatatypeUses,
    EntityDeclarationCoverage, OntologyDocument, Profile, ReservedDeclarations,
    check_anonymous_individual_graph, check_dl_anonymous_operands,
    check_property_hierarchy_regularity, check_reserved_ontology_iri,
    check_simple_object_properties,
};
use owl_structural_model::Axiom;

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
    pub(crate) fn verdict(&self, label: Label) -> Verdict {
        let dl = self.dl_verdict();
        let profile = match label {
            Label::Dl => return dl,
            Label::El => Profile::El,
            Label::Ql => Profile::Ql,
            Label::Rl => Profile::Rl,
        };
        match dl {
            Verdict::Member => ProfileRules::new(profile).verdict(self),
            other => other,
        }
    }

    fn budget(&self) -> usize {
        WORK_PER_AXIOM.saturating_mul(self.axioms().len().max(1))
    }

    fn dl_verdict(&self) -> Verdict {
        let budget = self.budget();
        let axioms = self.axioms();
        if let Some(position) = check_reserved_ontology_iri(&self.id()) {
            return Verdict::excluded("reserved ontology IRI", position);
        }
        let closure = [
            closure(
                EntityDeclarationCoverage::new(budget),
                axioms,
                "entity declaration coverage",
            ),
            closure(
                AnnotationPropertyDeclarationCoverage::new(budget),
                axioms,
                "annotation property declarations",
            ),
            closure(
                ReservedDeclarations::new(budget),
                axioms,
                "reserved vocabulary declarations",
            ),
            closure(
                DeclarationDisjointness::new(budget),
                axioms,
                "declaration disjointness",
            ),
            closure(DatatypeAdmission::new(budget), axioms, "datatype admission"),
            closure(
                DatatypeDefinitions::new(budget),
                axioms,
                "datatype definitions",
            ),
            closure(
                DatatypeDefinitionOrder::new(budget),
                axioms,
                "datatype definition order",
            ),
            closure(
                DefinedDatatypeUses::new(budget),
                axioms,
                "defined datatype uses",
            ),
        ];
        if let Some(verdict) = closure
            .into_iter()
            .find(|verdict| *verdict != Verdict::Member)
        {
            return verdict;
        }
        match check_simple_object_properties(axioms, budget) {
            Ok(None) => {}
            Ok(Some(violation)) => return Verdict::excluded("simple object properties", violation),
            Err(limit) => return Verdict::undecided("simple object properties", limit),
        }
        match check_property_hierarchy_regularity(axioms, budget) {
            Ok(None) => {}
            Ok(Some(violation)) => {
                return Verdict::excluded("property hierarchy regularity", violation);
            }
            Err(limit) => return Verdict::undecided("property hierarchy regularity", limit),
        }
        let documents = [OntologyDocument::new(axioms)];
        match check_anonymous_individual_graph(&documents, budget) {
            Ok(None) => {}
            Ok(Some(violation)) => {
                return Verdict::excluded("anonymous individual graph", violation);
            }
            Err(limit) => return Verdict::undecided("anonymous individual graph", limit),
        }
        match check_dl_anonymous_operands(&documents, budget) {
            Ok(None) => {}
            Ok(Some(violation)) => return Verdict::excluded("anonymous operands", violation),
            Err(limit) => return Verdict::undecided("anonymous operands", limit),
        }
        ProfileRules::dl().verdict(self)
    }
}

/// Feed the axioms through `check` one at a time.
fn closure<C>(mut check: C, axioms: &[Axiom], rule: &str) -> Verdict
where
    C: ClosureCheck<Axiom>,
    C::Violation: fmt::Debug,
    C::Error: fmt::Debug,
{
    for (ordinal, axiom) in axioms.iter().enumerate() {
        if check.is_decided() {
            break;
        }
        let position = owl_profile_validator::AxiomPosition::new(ordinal as u64);
        if let Err(error) = check.observe(position, axiom) {
            return Verdict::undecided(rule, error);
        }
    }
    match check.finish() {
        Ok(None) => Verdict::Member,
        Ok(Some(violation)) => Verdict::excluded(rule, violation),
        Err(error) => Verdict::undecided(rule, error),
    }
}
