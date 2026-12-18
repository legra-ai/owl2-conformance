//! The ontology a role's profile verdicts are taken on.

use crate::closure::OntologyClosure;
use crate::erratum::Erratum;
use crate::error::HarnessError;
use crate::imports::ImportClosure;
use crate::label::Label;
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
    /// The verdict for `label`. A graph outside the reverse mapping is in
    /// no OWL 2 DL profile (OWL 2 Conformance §2.2).
    pub(crate) async fn verdict(&self, label: Label) -> Result<Verdict, HarnessError> {
        Ok(match self {
            Self::Ontology(closure) => closure.verdict(label).await?,
            Self::NotDl(failure) | Self::Explained { failure, .. } => {
                Verdict::Excluded(format!("not an OWL 2 DL ontology document: {failure}"))
            }
            Self::Unread | Self::Erratum(_) => Verdict::Unread,
        })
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

    /// The verdict and erratum once the erratum is repaired; `None` when
    /// nothing needed repair.
    pub(crate) async fn explained_verdict(
        &self,
        label: Label,
    ) -> Result<Option<(Verdict, Erratum)>, HarnessError> {
        Ok(match self {
            Self::Explained {
                ontology, erratum, ..
            } => Some((ontology.verdict(label).await?, *erratum)),
            _ => None,
        })
    }

    /// The erratum that left this role without a readable rendering.
    pub(crate) const fn erratum(&self) -> Option<Erratum> {
        match self {
            Self::Erratum(erratum) => Some(*erratum),
            _ => None,
        }
    }
}
