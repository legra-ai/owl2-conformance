//! The concrete syntaxes a test case can be rendered in.

use std::fmt;

/// An OWL 2 concrete syntax covered by the harness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum Syntax {
    Functional,
    OwlXml,
    RdfXml,
    Turtle,
    Manchester,
    OwlJsonLines,
    OwlJsonPretty,
}

impl Syntax {
    /// Every syntax, in report order.
    pub(crate) const ALL: [Self; 7] = [
        Self::Functional,
        Self::OwlXml,
        Self::RdfXml,
        Self::Turtle,
        Self::Manchester,
        Self::OwlJsonLines,
        Self::OwlJsonPretty,
    ];

    /// The syntax named by a manifest property prefix (`fs`, `owlXml`, ...).
    pub(crate) fn from_property_prefix(prefix: &str) -> Option<Self> {
        match prefix {
            "fs" => Some(Self::Functional),
            "owlXml" => Some(Self::OwlXml),
            "rdfXml" => Some(Self::RdfXml),
            "turtle" => Some(Self::Turtle),
            "manchester" => Some(Self::Manchester),
            _ => None,
        }
    }
}

impl fmt::Display for Syntax {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Functional => "Functional",
            Self::OwlXml => "OWL/XML",
            Self::RdfXml => "RDF/XML",
            Self::Turtle => "Turtle",
            Self::Manchester => "Manchester",
            Self::OwlJsonLines => "OWL/JSON (.owjl)",
            Self::OwlJsonPretty => "OWL/JSON (.owj)",
        })
    }
}

/// The role a rendered ontology plays in its test case.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum OntologyRole {
    Premise,
    Conclusion,
    NonConclusion,
    Input,
}

impl OntologyRole {
    /// The role named by a manifest property suffix (`PremiseOntology`, ...).
    pub(crate) fn from_property_suffix(suffix: &str) -> Option<Self> {
        match suffix {
            "PremiseOntology" => Some(Self::Premise),
            "ConclusionOntology" => Some(Self::Conclusion),
            "NonConclusionOntology" => Some(Self::NonConclusion),
            "InputOntology" => Some(Self::Input),
            _ => None,
        }
    }
}

impl fmt::Display for OntologyRole {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Premise => "premise",
            Self::Conclusion => "conclusion",
            Self::NonConclusion => "non-conclusion",
            Self::Input => "input",
        })
    }
}
