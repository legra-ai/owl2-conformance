//! The ontology a role's profile verdicts are taken on.

use crate::closure::OntologyClosure;
use crate::erratum::Erratum;
use crate::error::HarnessError;
use crate::imports::ImportClosure;
use crate::label_verdicts::{LabelVerdicts, RoleVerdicts};
use crate::mapping::MappingFailure;
use crate::ontology::ParsedOntology;
use crate::verdict::Verdict;

/// What the normative rendering of one role gave.
#[derive(Debug)]
pub(crate) enum Normative {
    /// The structural ontology, mapped from RDF/XML or read from the only
    /// rendering available, with the documents it imports.
    Ontology(Box<OntologyClosure>),
    /// The RDF/XML graph does not map on its own (so it is not OWL 2 DL),
    /// but maps once the documented `erratum` is repaired: declarations
    /// borrowed from elsewhere, or a missing ontology header.
    Explained {
        failure: MappingFailure,
        ontology: Box<ParsedOntology>,
        erratum: Erratum,
    },
    /// The RDF graph does not map to an OWL 2 DL ontology (Mapping §3), so
    /// the document is in OWL 2 Full only.
    NotDl(MappingFailure),
    /// No rendering of the role could be read.
    Unread,
    /// No rendering could be read, for a documented erratum.
    Erratum(Erratum),
}

impl Normative {
    /// The verdict for every label, and for the repaired ontology when an
    /// erratum was repaired: one scan per ontology. A graph outside the
    /// reverse mapping is in no OWL 2 DL profile (OWL 2 Conformance §2.2).
    pub(crate) async fn verdicts(&self) -> Result<RoleVerdicts, HarnessError> {
        let own = match self {
            Self::Ontology(closure) => closure.verdicts().await?,
            Self::NotDl(failure) | Self::Explained { failure, .. } => LabelVerdicts::uniform(
                &Verdict::Excluded(format!("not an OWL 2 DL ontology document: {failure}")),
            ),
            Self::Unread | Self::Erratum(_) => LabelVerdicts::uniform(&Verdict::Unread),
        };
        let explained = match self {
            Self::Explained {
                ontology, erratum, ..
            } => Some((ontology.verdicts().await?, *erratum)),
            _ => None,
        };
        Ok(RoleVerdicts::new(own, explained))
    }

    /// This role's ontology with every document it imports.
    pub(crate) fn with_imports(self, imports: &ImportClosure) -> Self {
        match self {
            Self::Ontology(closure) if !closure.root().imports().is_empty() => {
                Self::Ontology(Box::new(imports.closure_of(*closure)))
            }
            other => other,
        }
    }

    /// The role's own structural ontology, when it has one.
    pub(crate) fn ontology(&self) -> Option<&ParsedOntology> {
        self.closure().map(OntologyClosure::root)
    }

    /// The role's imports closure, when it has an ontology.
    pub(crate) fn closure(&self) -> Option<&OntologyClosure> {
        match self {
            Self::Ontology(closure) => Some(closure),
            _ => None,
        }
    }

    /// The erratum that left this role without a readable rendering.
    pub(crate) const fn erratum(&self) -> Option<Erratum> {
        match self {
            Self::Erratum(erratum) => Some(*erratum),
            _ => None,
        }
    }
}
