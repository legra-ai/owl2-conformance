//! A parsed ontology document and its structural comparison.

use std::collections::HashMap;
use std::fmt;

use iri_rfc3987::Iri;
use owl_structural_model::{Annotation, Axiom, OntologyId};

use crate::axiom_text::AxiomText;

/// The structural content of one ontology document.
///
/// Conformance documents are small, fixed W3C test inputs; the harness holds
/// one document's axioms to compare renderings and to drive slice-based
/// validator checks.
#[derive(Debug, Clone, Default)]
pub(crate) struct ParsedOntology {
    id: Option<OntologyId>,
    imports: Vec<Iri<String>>,    // bounded: one test document
    annotations: Vec<Annotation>, // bounded: one test document
    axioms: Vec<Axiom>,           // bounded: one test document
}

impl ParsedOntology {
    pub(crate) fn set_id(&mut self, id: OntologyId) {
        self.id = Some(id);
    }

    pub(crate) fn add_import(&mut self, iri: Iri<String>) {
        self.imports.push(iri);
    }

    pub(crate) fn add_annotation(&mut self, annotation: Annotation) {
        self.annotations.push(annotation);
    }

    pub(crate) fn add_axiom(&mut self, axiom: Axiom) {
        self.axioms.push(axiom);
    }

    pub(crate) fn id(&self) -> OntologyId {
        self.id.clone().unwrap_or_else(OntologyId::anonymous)
    }

    pub(crate) fn imports(&self) -> &[Iri<String>] {
        &self.imports
    }

    pub(crate) fn annotations(&self) -> &[Annotation] {
        &self.annotations
    }

    pub(crate) fn axioms(&self) -> &[Axiom] {
        &self.axioms
    }

    /// Compare as OWL 2 structural ontologies: identity, imports and
    /// annotations, and the axiom set (duplicates collapse, order is free).
    pub(crate) fn structural_difference(&self, other: &Self) -> Option<StructuralDifference> {
        if self.id() != other.id() {
            return Some(StructuralDifference::Identity);
        }
        if !same_set(&self.imports, &other.imports) {
            return Some(StructuralDifference::Imports);
        }
        if !same_set(&self.annotations, &other.annotations) {
            return Some(StructuralDifference::Annotations);
        }
        let missing = first_missing(&self.axioms, &other.axioms);
        let extra = first_missing(&other.axioms, &self.axioms);
        match (missing, extra) {
            (None, None) => None,
            _ if self.axioms_equal_modulo_anonymous(other) => None,

            (missing, extra) => Some(StructuralDifference::Axioms {
                missing: missing.map(|axiom| AxiomText(axiom).to_string()),
                extra: extra.map(|axiom| AxiomText(axiom).to_string()),
            }),
        }
    }
}

impl ParsedOntology {
    /// The axioms of this ontology that `other` lacks.
    pub(crate) fn axioms_absent_from<'a>(&'a self, other: &Self) -> Vec<&'a Axiom> {
        // bounded: one test document
        let present: HashMap<&Axiom, ()> = other.axioms.iter().map(|axiom| (axiom, ())).collect();
        self.axioms
            .iter()
            .filter(|axiom| !present.contains_key(axiom))
            .collect()
    }
}

/// The first structural component in which two ontologies differ.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum StructuralDifference {
    Identity,
    Imports,
    Annotations,
    Axioms {
        missing: Option<String>,
        extra: Option<String>,
    },
}

impl fmt::Display for StructuralDifference {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Identity => formatter.write_str("ontology identity differs"),
            Self::Imports => formatter.write_str("imports differ"),
            Self::Annotations => formatter.write_str("ontology annotations differ"),
            Self::Axioms { missing, extra } => write!(
                formatter,
                "axioms differ: missing {} extra {}",
                missing.as_deref().unwrap_or("-"),
                extra.as_deref().unwrap_or("-")
            ),
        }
    }
}

fn same_set<T: Eq + std::hash::Hash>(left: &[T], right: &[T]) -> bool {
    first_missing(left, right).is_none() && first_missing(right, left).is_none()
}

/// The first item of `left` that does not occur in `right`.
fn first_missing<'a, T: Eq + std::hash::Hash>(left: &'a [T], right: &[T]) -> Option<&'a T> {
    let present: HashMap<&T, ()> = right.iter().map(|item| (item, ())).collect(); // bounded: one test document
    left.iter().find(|item| !present.contains_key(item))
}
