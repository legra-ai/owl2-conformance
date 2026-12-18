//! Documented disagreements between the W3C test cases and the 2012 OWL 2
//! Recommendations, or inherent limits of a concrete syntax. Each is
//! detected precisely from the input; see `ERRATA.md`.

use std::fmt;

/// A known, documented reason a check cannot pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Erratum {
    /// The 2009 test documents redeclare a standard prefix (`xsd:`, `owl:`,
    /// `rdf:`, `rdfs:`), which OWL 2 Structural Specification (2012) §3.7
    /// forbids: "it MUST NOT declare a prefix name listed in Table 2".
    StandardPrefixRedeclared,
    /// Manchester Syntax has no form for a subclass axiom whose subclass is
    /// a class expression (a general class axiom).
    ManchesterGeneralClassAxiom,
    /// Manchester Syntax attaches an annotation assertion to its subject's
    /// frame, and a frame needs an entity kind that no axiom gives the IRI.
    ManchesterUnframedAnnotation,
    /// The test labels its premise OWL 2 RL although it contains
    /// `ReflexiveObjectProperty`, which OWL 2 Profiles (2012) §4.2.5 excludes.
    RlLabelWithReflexiveProperty,
    /// The test labels an ontology OWL 2 EL although an assertion has an
    /// anonymous individual, which OWL 2 Profiles (2012) §2.2.1 excludes
    /// ("OWL 2 EL does not support anonymous individuals";
    /// `Individual := NamedIndividual`).
    ElLabelWithAnonymousIndividual,
    /// The test labels an ontology OWL 2 QL although an assertion has an
    /// anonymous individual, which OWL 2 Profiles (2012) §3.2.1 excludes
    /// ("OWL 2 QL does not support anonymous individuals").
    QlLabelWithAnonymousIndividual,
    /// The test labels an ontology OWL 2 EL although an annotation
    /// assertion has an anonymous individual as subject or value. §2.2.1
    /// excludes anonymous individuals and the complete EL grammar (§6.1)
    /// has no `AnonymousIndividual := nodeID` production.
    ElLabelWithAnonymousAnnotation,
    /// The same for OWL 2 QL (§3.2.1; complete grammar §6.2).
    QlLabelWithAnonymousAnnotation,
    /// The test labels an ontology OWL 2 EL although a data property
    /// assertion has a value of a datatype that §2.2.1 says "MUST NOT be
    /// used in OWL 2 EL" (`xsd:float` in `Plus-minus-0-plus-disjointness`).
    ElLabelWithForbiddenDatatype,
    /// `WebOnt-I4.6-004` is labelled not OWL 2 EL, but its ontologies are
    /// `EquivalentClasses` of two classes and `SameIndividual` of two named
    /// individuals; §2.2.5 keeps the assertions of the structural
    /// specification and the complete EL grammar (§6.1) lists
    /// `SameIndividual`.
    ElLabelDeniesSameIndividual,
    /// `Consistent-integer-filler` and `Inconsistent-integer-filler` are
    /// labelled not OWL 2 RL, but §4.2.5 takes a `superClassExpression` in
    /// `ClassAssertion`, and §4.2.3 lists `DataAllValuesFrom`,
    /// `DataHasValue` and `ObjectComplementOf` of a `subClassExpression`
    /// among them.
    RlLabelDeniesSuperClassAssertion,
    /// `Functionality-clash` is labelled not OWL 2 EL, but §2.2.3 lists
    /// `DataHasValue` among the EL class expressions, §2.2.5 lists
    /// `FunctionalDataProperty`, and §2.2.1 lists `xsd:integer`.
    ElLabelDeniesDataHasValue,
    /// Two renderings of one ontology disagree on declarations: one lacks
    /// declarations the other has (`New-Feature-Keys-007` non-conclusion,
    /// `New-Feature-ObjectPropertyChain-001` conclusion).
    RenderingOmitsDeclaration,
    /// The case is labelled OWL 2 DL, but an RDF/XML graph has no
    /// `owl:Ontology` header, so it is not an OWL 2 DL ontology document
    /// (Mapping §3.1.2); with a header the labels hold.
    DlLabelWithoutOntologyHeader,
    /// The case is labelled not OWL 2 DL as in OWL 1 DL, which required
    /// explicit `owl:ObjectProperty` typing; OWL 2 types the property from
    /// its characteristic (Mapping §3.1.2, Table 6).
    Owl1SpeciesLabel,
    /// The labels hold only when the RDF/XML rendering is typed with
    /// declarations of the premise or of another rendering: on its own the
    /// graph is not OWL 2 DL (Mapping §3.1.3).
    RdfRenderingBorrowsDeclarations,
    /// A rendering has an axiom whose main triple the normative RDF/XML
    /// rendering of the same ontology lacks (`New-Feature-Keys-007` premise).
    RenderingAddsAxiom,
    /// The case is labelled OWL 2 DL, but a list in its RDF/XML graph ends
    /// in an IRI other than `rdf:nil` (Mapping §3, Table 3).
    ListEndsInIri,
    /// The case is labelled OWL 2 DL, but its RDF/XML graph types a blank
    /// node `owl:NamedIndividual`, a declaration only an IRI can have
    /// (Mapping §3.1.2, Table 7).
    BlankNamedIndividual,
    /// The case is labelled OWL 2 DL, but a blank `owl:oneOf` class in its
    /// RDF/XML graph lacks `rdf:type owl:Class` (Mapping §3.2.4, Table 13).
    UntypedBlankOneOf,
}

impl Erratum {
    /// Whether an OWL 2 Functional-Style document declares a standard prefix.
    pub(crate) fn redeclares_standard_prefix(text: &str) -> Option<Self> {
        const STANDARD: [&str; 4] = ["rdf:", "rdfs:", "owl:", "xsd:"];
        text.match_indices("Prefix(")
            .map(|(start, _)| text[start + "Prefix(".len()..].trim_start())
            .any(|rest| STANDARD.iter().any(|prefix| rest.starts_with(prefix)))
            .then_some(Self::StandardPrefixRedeclared)
    }
}

impl fmt::Display for Erratum {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::StandardPrefixRedeclared => {
                "test document redeclares a standard prefix (forbidden by OWL 2 Syntax 2012 §3.7)"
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
            Self::ElLabelWithAnonymousIndividual => {
                "test labels EL but asserts an anonymous individual (excluded by OWL 2 Profiles 2012 §2.2.1)"
            }
            Self::QlLabelWithAnonymousIndividual => {
                "test labels QL but asserts an anonymous individual (excluded by OWL 2 Profiles 2012 §3.2.1)"
            }
            Self::ElLabelWithAnonymousAnnotation => {
                "test labels EL but annotates an anonymous individual (excluded by OWL 2 Profiles 2012 §2.2.1, §6.1)"
            }
            Self::QlLabelWithAnonymousAnnotation => {
                "test labels QL but annotates an anonymous individual (excluded by OWL 2 Profiles 2012 §3.2.1, §6.2)"
            }
            Self::ElLabelWithForbiddenDatatype => {
                "test labels EL but asserts a value of a datatype that MUST NOT be used in EL (OWL 2 Profiles 2012 §2.2.1)"
            }
            Self::ElLabelDeniesSameIndividual => {
                "test labels not EL but EL has SameIndividual (OWL 2 Profiles 2012 §2.2.5, §6.1)"
            }
            Self::RlLabelDeniesSuperClassAssertion => {
                "test labels not RL but RL class assertions take DataAllValuesFrom, DataHasValue and ObjectComplementOf (OWL 2 Profiles 2012 §4.2.3, §4.2.5)"
            }
            Self::ElLabelDeniesDataHasValue => {
                "test labels not EL but EL has DataHasValue and FunctionalDataProperty (OWL 2 Profiles 2012 §2.2.3, §2.2.5)"
            }
            Self::RenderingOmitsDeclaration => {
                "two renderings of one ontology disagree on its declarations"
            }
            Self::DlLabelWithoutOntologyHeader => {
                "test labels DL but an RDF/XML graph has no ontology header (Mapping §3.1.2)"
            }
            Self::Owl1SpeciesLabel => {
                "test labels not DL by OWL 1 typing; OWL 2 Mapping Table 6 types the property"
            }
            Self::RdfRenderingBorrowsDeclarations => {
                "an RDF/XML rendering needs declarations of its premise or another rendering to be OWL 2 DL"
            }
            Self::RenderingAddsAxiom => {
                "a rendering has an axiom its normative RDF/XML rendering lacks"
            }
            Self::ListEndsInIri => {
                "test labels DL but an RDF/XML list ends in an IRI, not rdf:nil (Mapping §3 Table 3)"
            }
            Self::BlankNamedIndividual => {
                "test labels DL but types a blank node owl:NamedIndividual (Mapping §3.1.2 Table 7)"
            }
            Self::UntypedBlankOneOf => {
                "test labels DL but a blank owl:oneOf lacks rdf:type owl:Class (Mapping §3.2.4 Table 13)"
            }
        })
    }
}
