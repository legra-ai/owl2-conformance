//! The declarations that OWL 2 Manchester Syntax frames necessarily add.
//!
//! OWL 2 Manchester Syntax (2012) §4.2: "for each frame in the ontology,
//! produce the appropriate declaration" — `Class: C` gives
//! `Declaration(Class(C))`, `Individual: a` gives
//! `Declaration(NamedIndividual(a))`. Some axioms have no Manchester form
//! outside their subject's frame (§2.5): `SubClassOf:` and `HasKey:` clauses
//! only exist in the frame of a named class, and `Types:` and `Facts:` only in the frame of
//! an individual. A Manchester rendering of an ontology with such an axiom
//! therefore declares the frame's entity, whether or not the ontology did.
//!
//! The rule is exact: a Manchester rendering agrees with an ontology when it
//! equals that ontology plus the declarations of exactly these frame
//! entities. Any other extra declaration, or any other difference, is still
//! a disagreement.

use owl_structural_model::{Axiom, ClassExpression, Entity, Individual};

use crate::ontology::ParsedOntology;

impl ParsedOntology {
    /// Whether `written`, read from a Manchester rendering of this
    /// ontology, agrees with it once the frame declarations of §4.2 are
    /// taken into account.
    pub(crate) fn agrees_in_manchester(&self, written: &Self) -> bool {
        self.with_manchester_frame_declarations()
            .structural_difference(written)
            .is_none()
    }

    /// This ontology plus the declaration of every entity whose frame a
    /// Manchester rendering must open.
    fn with_manchester_frame_declarations(&self) -> Self {
        let mut framed = self.clone();
        for axiom in self.axioms() {
            if let Some(entity) = necessary_frame(axiom) {
                let declaration = Axiom::declaration(entity);
                if !framed.axioms().contains(&declaration) {
                    framed.add_axiom(declaration);
                }
            }
        }
        framed
    }
}

/// The entity whose frame is the only Manchester form of `axiom`.
fn necessary_frame(axiom: &Axiom) -> Option<Entity> {
    match axiom {
        Axiom::SubClassOf {
            sub_class: ClassExpression::Named(class),
            ..
        }
        | Axiom::HasKey {
            class: ClassExpression::Named(class),
            ..
        } => Some(Entity::class(class.clone())),
        Axiom::ClassAssertion {
            individual: Individual::Named(individual),
            ..
        }
        | Axiom::ObjectPropertyAssertion {
            source: Individual::Named(individual),
            ..
        }
        | Axiom::NegativeObjectPropertyAssertion {
            source: Individual::Named(individual),
            ..
        }
        | Axiom::DataPropertyAssertion {
            source: Individual::Named(individual),
            ..
        }
        | Axiom::NegativeDataPropertyAssertion {
            source: Individual::Named(individual),
            ..
        } => Some(Entity::named_individual(individual.clone())),
        _ => None,
    }
}
