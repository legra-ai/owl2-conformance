//! A role's ontology together with the ontology documents it imports.

use owl_structural_model::Axiom;

use crate::error::HarnessError;
use crate::label_verdicts::LabelVerdicts;
use crate::ontology::ParsedOntology;
use crate::verdict::Membership;

/// The imports closure of one role (OWL 2 Structural Specification §3.4):
/// the role's own document and each imported document, kept apart because
/// anonymous individuals, ontology IRIs and ontology annotations belong to
/// their document.
#[derive(Debug)]
pub(crate) struct OntologyClosure {
    root: ParsedOntology,
    imported: Vec<ParsedOntology>, // bounded: a handful per case
}

impl OntologyClosure {
    /// The closure of `root` and the documents it imports, directly or
    /// indirectly.
    pub(crate) const fn new(root: ParsedOntology, imported: Vec<ParsedOntology>) -> Self {
        Self { root, imported }
    }

    /// A closure of a document that imports nothing.
    pub(crate) const fn alone(root: ParsedOntology) -> Self {
        Self::new(root, Vec::new())
    }

    /// The role's own document.
    pub(crate) const fn root(&self) -> &ParsedOntology {
        &self.root
    }

    /// The closure with other imported documents.
    pub(crate) fn with_imported(self, imported: Vec<ParsedOntology>) -> Self {
        Self::new(self.root, imported)
    }

    /// Every document, the root first.
    fn documents(&self) -> impl Iterator<Item = &ParsedOntology> + Send + '_ {
        std::iter::once(&self.root).chain(&self.imported)
    }

    /// Every axiom of the closure.
    pub(crate) fn axioms(&self) -> impl Iterator<Item = &Axiom> + '_ {
        self.documents().flat_map(|document| document.axioms())
    }

    /// The verdict for every label on the whole closure, from one scan.
    pub(crate) async fn verdicts(&self) -> Result<LabelVerdicts, HarnessError> {
        Membership::of(self.axioms().count())
            .verdicts(self.documents())
            .await
    }
}
