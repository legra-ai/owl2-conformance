//! Documented disagreements between the W3C test cases and the 2012 OWL 2
//! Recommendations, or inherent limits of a concrete syntax. Each is
//! detected precisely from the input; see `ERRATA.md`.

use std::fmt;

use owl_structural_model::Axiom;

use crate::label::Label;
use crate::ontology::{ParsedOntology, StructuralDifference};
use crate::test_case::TestCaseId;

/// A known, documented reason a check cannot pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Erratum {
    /// The 2009 test documents redeclare a standard prefix (`xsd:`, `owl:`,
    /// `rdf:`, `rdfs:`), which OWL 2 Structural Specification (2012) §3.7
    /// forbids: "it MUST NOT declare a prefix name listed in Table 2".
    StandardPrefixRedeclared,
    /// Manchester Syntax entity frames declare their entity, so an
    /// ontology that uses an undeclared individual gains its declaration.
    ManchesterFrameDeclares,
    /// Manchester Syntax has no form for a subclass axiom whose subclass is
    /// a class expression (a general class axiom).
    ManchesterGeneralClassAxiom,
    /// Manchester Syntax attaches an annotation assertion to its subject's
    /// frame, and a frame needs an entity kind that no axiom gives the IRI.
    ManchesterUnframedAnnotation,
    /// The test labels its premise OWL 2 RL although it contains
    /// `ReflexiveObjectProperty`, which OWL 2 Profiles (2012) §4.2.5 excludes.
    RlLabelWithReflexiveProperty,
    /// OWL 2 Profiles (2012) §3.1 lists irreflexive properties among QL
    /// features but the normative QL grammar (§3.2.5, §6.2) omits
    /// `IrreflexiveObjectProperty`; owl-profile-validator abstains, the
    /// test follows the grammar.
    QlIrreflexiveSpecConflict,
    /// A rendering lacks declarations that the normative RDF/XML rendering
    /// of the same ontology has (`New-Feature-Keys-007` non-conclusion).
    RenderingOmitsDeclaration,
    /// A rendering has an axiom whose main triple the normative RDF/XML
    /// rendering of the same ontology lacks (`New-Feature-Keys-007` premise).
    RenderingAddsAxiom,
}

/// Label errata of individual test cases: (test case, label, erratum).
const LABEL_ERRATA: [(&str, Label, Erratum); 2] = [
    (
        "New-2DFeature-2DReflexiveProperty-2D001",
        Label::Rl,
        Erratum::RlLabelWithReflexiveProperty,
    ),
    (
        "New-2DFeature-2DIrreflexiveProperty-2D001",
        Label::Ql,
        Erratum::QlIrreflexiveSpecConflict,
    ),
];

impl Erratum {
    /// Whether an OWL 2 Functional-Style document declares a standard prefix.
    pub(crate) fn redeclares_standard_prefix(text: &str) -> Option<Self> {
        const STANDARD: [&str; 4] = ["rdf:", "rdfs:", "owl:", "xsd:"];
        text.match_indices("Prefix(")
            .map(|(start, _)| text[start + "Prefix(".len()..].trim_start())
            .any(|rest| STANDARD.iter().any(|prefix| rest.starts_with(prefix)))
            .then_some(Self::StandardPrefixRedeclared)
    }

    /// Whether a Manchester round trip differs only by declarations of
    /// individuals that the original uses without declaring.
    pub(crate) fn manchester_declarations(
        expected: &ParsedOntology,
        actual: &ParsedOntology,
    ) -> Option<Self> {
        let undeclared_only = actual.axioms().iter().all(|axiom| {
            expected.axioms().contains(axiom) || matches!(axiom, Axiom::Declaration { .. })
        });
        let nothing_lost = expected
            .axioms()
            .iter()
            .all(|axiom| actual.axioms().contains(axiom));
        let same_header = matches!(
            expected.structural_difference(actual),
            Some(StructuralDifference::Axioms { missing: None, .. })
        );
        (undeclared_only && nothing_lost && same_header).then_some(Self::ManchesterFrameDeclares)
    }

    /// The listed label errata of individual test cases.
    pub(crate) fn of_label(id: &TestCaseId, label: Label) -> Option<Self> {
        let id = id.to_string();
        LABEL_ERRATA
            .iter()
            .find(|(case, erratum_label, _)| *case == id && *erratum_label == label)
            .map(|(_, _, erratum)| *erratum)
    }
}

impl fmt::Display for Erratum {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::StandardPrefixRedeclared => {
                "test document redeclares a standard prefix (forbidden by OWL 2 Syntax 2012 §3.7)"
            }
            Self::ManchesterFrameDeclares => {
                "Manchester entity frames declare their entity (syntax limit)"
            }
            Self::ManchesterGeneralClassAxiom => {
                "Manchester syntax cannot express a general class axiom (syntax limit)"
            }
            Self::ManchesterUnframedAnnotation => {
                "Manchester syntax cannot frame an annotation about an IRI of unknown kind (syntax limit)"
            }
            Self::RlLabelWithReflexiveProperty => {
                "test labels RL but uses ReflexiveObjectProperty (excluded by OWL 2 Profiles 2012 §4.2.5)"
            }
            Self::QlIrreflexiveSpecConflict => {
                "OWL 2 Profiles 2012 lists QL irreflexivity in §3.1 but its grammar omits it; validator abstains"
            }
            Self::RenderingOmitsDeclaration => {
                "a rendering omits a declaration its normative RDF/XML rendering has"
            }
            Self::RenderingAddsAxiom => {
                "a rendering has an axiom its normative RDF/XML rendering lacks"
            }
        })
    }
}
