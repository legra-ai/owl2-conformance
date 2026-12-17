//! Axiom order for a frame-based writer.
//!
//! Manchester Syntax attaches an annotation assertion about an IRI to that
//! entity's frame, and the streaming writer can only attach it while the
//! frame is open. So each annotation assertion about an IRI is written
//! right after the first axiom that opens a frame for that IRI (its
//! declaration, or an assertion or subclass axiom about it); every other
//! axiom keeps its position.

use std::collections::{BTreeSet, HashMap};

use iri_rfc3987::Iri;
use owl_structural_model::{AnnotationSubject, Axiom, ClassExpression, Individual};

use crate::ontology::ParsedOntology;

impl ParsedOntology {
    /// The axioms in an order a frame-based writer accepts; a permutation
    /// of `axioms()`.
    pub(crate) fn frame_order(&self) -> Vec<&Axiom> {
        let framed: BTreeSet<&str> = self
            .axioms()
            .iter()
            .filter_map(framed_iri)
            .map(Iri::as_str)
            .collect(); // bounded: one test document
        // bounded: one test document
        let mut attached: HashMap<&str, Vec<&Axiom>> = HashMap::new();
        for axiom in self.axioms() {
            if let Some(subject) = annotated_iri(axiom).filter(|iri| framed.contains(iri)) {
                attached.entry(subject).or_default().push(axiom);
            }
        }
        let mut ordered = Vec::with_capacity(self.axioms().len());
        for axiom in self.axioms() {
            if annotated_iri(axiom).is_some_and(|iri| framed.contains(iri)) {
                continue;
            }
            ordered.push(axiom);
            if let Some(iri) = framed_iri(axiom)
                && let Some(annotations) = attached.remove(iri.as_str())
            {
                ordered.extend(annotations);
            }
        }
        ordered
    }
}

/// The IRI whose frame `axiom` opens in Manchester Syntax.
fn framed_iri(axiom: &Axiom) -> Option<&Iri<String>> {
    match axiom {
        Axiom::Declaration { entity, .. } => Some(entity.iri()),
        Axiom::SubClassOf {
            sub_class: ClassExpression::Named(class),
            ..
        } => Some(class),
        Axiom::ClassAssertion {
            individual: Individual::Named(individual),
            ..
        }
        | Axiom::ObjectPropertyAssertion {
            source: Individual::Named(individual),
            ..
        }
        | Axiom::DataPropertyAssertion {
            source: Individual::Named(individual),
            ..
        } => Some(individual),
        _ => None,
    }
}

pub(crate) fn annotated_iri(axiom: &Axiom) -> Option<&str> {
    match axiom {
        Axiom::AnnotationAssertion {
            subject: AnnotationSubject::Iri(iri),
            ..
        } => Some(iri.as_str()),
        _ => None,
    }
}

impl ParsedOntology {
    /// Whether some axiom opens a Manchester frame for `iri`.
    pub(crate) fn frames(&self, iri: &str) -> bool {
        self.axioms()
            .iter()
            .filter_map(framed_iri)
            .any(|framed| framed.as_str() == iri)
    }
}
