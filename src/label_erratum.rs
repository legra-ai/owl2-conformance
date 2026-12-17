//! Profile labels that contradict the OWL 2 Profiles Recommendation,
//! detected from the axioms of the case's normative ontologies.

use owl_structural_model::{Axiom, Individual};

use crate::erratum::Erratum;
use crate::label::Label;
use crate::normative::Normative;

impl Erratum {
    /// The erratum explaining why the verdict for `label` disagrees with
    /// the case's `expected` label, when the ontologies show it.
    pub(crate) fn of_label(ontologies: &[Normative], label: Label, expected: bool) -> Option<Self> {
        let any = |test: fn(&Axiom) -> bool| {
            ontologies
                .iter()
                .filter_map(Normative::ontology)
                .any(|ontology| ontology.axioms().iter().any(test))
        };
        match (label, expected) {
            (Label::Rl, true)
                if any(|axiom| matches!(axiom, Axiom::ReflexiveObjectProperty { .. })) =>
            {
                Some(Self::RlLabelWithReflexiveProperty)
            }
            (Label::Ql, false)
                if any(|axiom| matches!(axiom, Axiom::IrreflexiveObjectProperty { .. })) =>
            {
                Some(Self::QlIrreflexiveSpecConflict)
            }
            (Label::Ql, true) if any(asserts_anonymous_individual) => {
                Some(Self::QlLabelWithAnonymousIndividual)
            }
            _ => None,
        }
    }
}

/// Whether an assertion has an anonymous individual operand, which OWL 2
/// QL and EL exclude (`Individual := NamedIndividual`).
fn asserts_anonymous_individual(axiom: &Axiom) -> bool {
    let anonymous = |individual: &Individual| matches!(individual, Individual::Anonymous(_));
    match axiom {
        Axiom::ClassAssertion { individual, .. } => anonymous(individual),
        Axiom::ObjectPropertyAssertion { source, target, .. }
        | Axiom::NegativeObjectPropertyAssertion { source, target, .. } => {
            anonymous(source) || anonymous(target)
        }
        Axiom::DataPropertyAssertion { source, .. }
        | Axiom::NegativeDataPropertyAssertion { source, .. } => anonymous(source),
        Axiom::SameIndividual { individuals, .. }
        | Axiom::DifferentIndividuals { individuals, .. } => individuals.iter().any(anonymous),
        _ => false,
    }
}
