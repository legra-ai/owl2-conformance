//! Forms OWL 2 Manchester Syntax cannot express, detected from the input
//! axiom that the writer refused.

use owl_manchester_codec::WriteError;
use owl_structural_model::{Axiom, ClassExpression};

use crate::erratum::Erratum;
use crate::frame_order::annotated_iri;
use crate::ontology::ParsedOntology;

impl Erratum {
    /// The syntax limit behind the writer's refusal of `axiom`, when the
    /// axiom really has that form.
    pub(crate) fn manchester_limit(
        error: &WriteError,
        axiom: &Axiom,
        ontology: &ParsedOntology,
    ) -> Option<Self> {
        match (error, axiom) {
            (WriteError::Unsupported { .. }, Axiom::SubClassOf { sub_class, .. })
                if !matches!(sub_class, ClassExpression::Named(_)) =>
            {
                Some(Self::ManchesterGeneralClassAxiom)
            }
            (WriteError::UnframedAnnotation, _) => annotated_iri(axiom)
                .filter(|iri| !ontology.frames(iri))
                .map(|_| Self::ManchesterUnframedAnnotation),
            _ => None,
        }
    }
}
