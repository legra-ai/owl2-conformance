//! Profile labels that contradict the OWL 2 Profiles Recommendation,
//! detected from the axioms of the case's ontologies.
//!
//! A label that claims a profile is refuted by one construct the profile
//! excludes, so its erratum is detected from that construct alone. A label
//! that denies a profile cannot be refuted by one construct: the erratum is
//! pinned to the test case, and still requires the construct its citation
//! is about. Every erratum cites the normative text (`ERRATA.md`).

use owl_structural_model::{
    AnnotationSubject, AnnotationValue, Axiom, ClassExpression, Individual, OwlLiteral,
};

use crate::erratum::Erratum;
use crate::label::Label;
use crate::normative::Normative;
use crate::test_case::TestCaseId;

/// A label that denies a profile although the grammar derives every axiom
/// of the case.
struct DeniedLabel {
    /// The local name of the test case IRI.
    case: &'static str,
    label: Label,
    /// The construct the citation is about, present in the case.
    witness: fn(&Axiom) -> bool,
    erratum: Erratum,
}

/// The cases whose "not in the profile" label is wrong.
const DENIED: [DeniedLabel; 4] = [
    DeniedLabel {
        case: "TestCase-3AWebOnt-2DI4.6-2D004",
        label: Label::El,
        witness: equates_named_individuals,
        erratum: Erratum::ElLabelDeniesSameIndividual,
    },
    DeniedLabel {
        case: "Consistent-2Dinteger-2Dfiller",
        label: Label::Rl,
        witness: asserts_rl_superclass_expression,
        erratum: Erratum::RlLabelDeniesSuperClassAssertion,
    },
    DeniedLabel {
        case: "Inconsistent-2Dinteger-2Dfiller",
        label: Label::Rl,
        witness: asserts_rl_superclass_expression,
        erratum: Erratum::RlLabelDeniesSuperClassAssertion,
    },
    DeniedLabel {
        case: "Functionality-2Dclash",
        label: Label::El,
        witness: asserts_data_has_value,
        erratum: Erratum::ElLabelDeniesDataHasValue,
    },
];

/// The datatypes OWL 2 Profiles §2.2.1 says "MUST NOT be used in OWL 2 EL".
const EL_FORBIDDEN_DATATYPES: [&str; 15] = [
    "double",
    "float",
    "nonPositiveInteger",
    "positiveInteger",
    "negativeInteger",
    "long",
    "int",
    "short",
    "byte",
    "unsignedLong",
    "unsignedInt",
    "unsignedShort",
    "unsignedByte",
    "language",
    "boolean",
];

const XSD: &str = "http://www.w3.org/2001/XMLSchema#";

impl Erratum {
    /// The erratum explaining why the verdict for `label` disagrees with
    /// the `expected` label of `case`, when the ontologies show it.
    pub(crate) fn of_label(
        case: &TestCaseId,
        ontologies: &[Normative],
        label: Label,
        expected: bool,
    ) -> Option<Self> {
        let any = |test: fn(&Axiom) -> bool| {
            ontologies
                .iter()
                .filter_map(Normative::closure)
                .any(|closure| closure.axioms().any(test))
        };
        if !expected {
            return DENIED
                .iter()
                .find(|denied| {
                    denied.case == case.local() && denied.label == label && any(denied.witness)
                })
                .map(|denied| denied.erratum);
        }
        match label {
            Label::Rl if any(|axiom| matches!(axiom, Axiom::ReflexiveObjectProperty { .. })) => {
                Some(Self::RlLabelWithReflexiveProperty)
            }
            Label::El if any(asserts_anonymous_individual) => {
                Some(Self::ElLabelWithAnonymousIndividual)
            }
            Label::Ql if any(asserts_anonymous_individual) => {
                Some(Self::QlLabelWithAnonymousIndividual)
            }
            Label::El if any(annotates_anonymous_individual) => {
                Some(Self::ElLabelWithAnonymousAnnotation)
            }
            Label::Ql if any(annotates_anonymous_individual) => {
                Some(Self::QlLabelWithAnonymousAnnotation)
            }
            Label::El if any(asserts_el_forbidden_datatype) => {
                Some(Self::ElLabelWithForbiddenDatatype)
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

/// Whether an annotation assertion is about, or has as its value, an
/// anonymous individual, which the EL and QL grammars cannot write.
fn annotates_anonymous_individual(axiom: &Axiom) -> bool {
    match axiom {
        Axiom::AnnotationAssertion { subject, value, .. } => {
            matches!(subject, AnnotationSubject::AnonymousIndividual(_))
                || matches!(value, AnnotationValue::AnonymousIndividual(_))
        }
        _ => false,
    }
}

/// Whether a data property assertion has a value of a datatype that must
/// not be used in OWL 2 EL.
fn asserts_el_forbidden_datatype(axiom: &Axiom) -> bool {
    let forbidden = |value: &OwlLiteral| {
        value
            .metadata()
            .datatype()
            .as_str()
            .strip_prefix(XSD)
            .is_some_and(|local| EL_FORBIDDEN_DATATYPES.contains(&local))
    };
    match axiom {
        Axiom::DataPropertyAssertion { value, .. }
        | Axiom::NegativeDataPropertyAssertion { value, .. } => forbidden(value),
        _ => false,
    }
}

/// Whether the axiom is `SameIndividual` over named individuals only.
fn equates_named_individuals(axiom: &Axiom) -> bool {
    match axiom {
        Axiom::SameIndividual { individuals, .. } => individuals
            .iter()
            .all(|individual| matches!(individual, Individual::Named(_))),
        _ => false,
    }
}

/// Whether a class assertion uses `DataHasValue`.
fn asserts_data_has_value(axiom: &Axiom) -> bool {
    matches!(
        axiom,
        Axiom::ClassAssertion {
            class: ClassExpression::DataHasValue { .. },
            ..
        }
    )
}

/// Whether a class assertion uses one of the `superClassExpression` forms
/// of OWL 2 RL that the two integer-filler cases assert: a data
/// restriction, or the complement of a named class.
fn asserts_rl_superclass_expression(axiom: &Axiom) -> bool {
    let Axiom::ClassAssertion { class, .. } = axiom else {
        return false;
    };
    match class {
        ClassExpression::DataAllValuesFrom { .. } | ClassExpression::DataHasValue { .. } => true,
        ClassExpression::ObjectComplementOf(operand) => {
            matches!(**operand, ClassExpression::Named(_))
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use iri_rfc3987::Iri;

    use super::*;
    use crate::closure::OntologyClosure;
    use crate::ontology::ParsedOntology;

    fn iri(text: &str) -> Iri<String> {
        Iri::parse_owned(text.to_owned()).expect("a valid IRI")
    }

    fn case(local: &str) -> TestCaseId {
        TestCaseId::new(format!("http://owl.semanticweb.org/id/{local}"))
    }

    fn role(axiom: Axiom) -> [Normative; 1] {
        let mut ontology = ParsedOntology::default();
        ontology.add_axiom(axiom);
        [Normative::Ontology(Box::new(OntologyClosure::alone(
            ontology,
        )))]
    }

    fn same_individual() -> Axiom {
        Axiom::same_individual(vec![
            Individual::named(iri("http://example.org/C1")),
            Individual::named(iri("http://example.org/C2")),
        ])
        .expect("two individuals")
    }

    fn valued(datatype: &str) -> Axiom {
        Axiom::data_property_assertion(
            iri("http://example.org/p"),
            Individual::named(iri("http://example.org/a")),
            OwlLiteral::typed("0", iri(&format!("{XSD}{datatype}"))).expect("a typed literal"),
        )
    }

    #[test]
    fn a_denied_label_is_an_erratum_only_for_its_pinned_case() {
        let roles = role(same_individual());
        assert_eq!(
            Erratum::of_label(
                &case("TestCase-3AWebOnt-2DI4.6-2D004"),
                &roles,
                Label::El,
                false
            ),
            Some(Erratum::ElLabelDeniesSameIndividual)
        );
        assert_eq!(
            Erratum::of_label(&case("Another-2Dcase"), &roles, Label::El, false),
            None
        );
        // The pin is for the EL label only.
        assert_eq!(
            Erratum::of_label(
                &case("TestCase-3AWebOnt-2DI4.6-2D004"),
                &roles,
                Label::Rl,
                false
            ),
            None
        );
    }

    #[test]
    fn a_denied_label_needs_the_construct_its_citation_is_about() {
        let roles = role(valued("integer"));
        assert_eq!(
            Erratum::of_label(
                &case("TestCase-3AWebOnt-2DI4.6-2D004"),
                &roles,
                Label::El,
                false
            ),
            None
        );
    }

    #[test]
    fn an_el_label_with_a_forbidden_datatype_is_an_erratum() {
        let any = case("Any-2Dcase");
        assert_eq!(
            Erratum::of_label(&any, &role(valued("float")), Label::El, true),
            Some(Erratum::ElLabelWithForbiddenDatatype)
        );
        assert_eq!(
            Erratum::of_label(&any, &role(valued("integer")), Label::El, true),
            None
        );
        // xsd:float is an RL datatype (Profiles §4.2.1).
        assert_eq!(
            Erratum::of_label(&any, &role(valued("float")), Label::Rl, true),
            None
        );
    }
}
