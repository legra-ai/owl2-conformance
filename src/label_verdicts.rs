//! The verdicts of one ontology for every label, from a single scan.

use crate::erratum::Erratum;
use crate::label::Label;
use crate::verdict::Verdict;

/// One verdict per label, in [`Label::ALL`] order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LabelVerdicts([Verdict; Label::ALL.len()]);

impl LabelVerdicts {
    /// The verdicts `verdict` gives for each label.
    pub(crate) fn each(mut verdict: impl FnMut(Label) -> Verdict) -> Self {
        Self(Label::ALL.map(&mut verdict))
    }

    /// The same verdict for every label.
    pub(crate) fn uniform(verdict: &Verdict) -> Self {
        Self::each(|_| verdict.clone())
    }

    /// The verdict for `label`.
    pub(crate) const fn of(&self, label: Label) -> &Verdict {
        &self.0[label.index()]
    }
}

/// What the scans of one role's ontology said.
#[derive(Debug)]
pub(crate) struct RoleVerdicts {
    /// The verdicts on the role's own ontology.
    own: LabelVerdicts,
    /// The verdicts once a documented erratum of the RDF/XML graph is
    /// repaired, with that erratum; `None` when nothing needed repair.
    explained: Option<(LabelVerdicts, Erratum)>,
}

impl RoleVerdicts {
    /// The verdicts of a role and of its repaired ontology.
    pub(crate) const fn new(
        own: LabelVerdicts,
        explained: Option<(LabelVerdicts, Erratum)>,
    ) -> Self {
        Self { own, explained }
    }

    /// The verdict for `label` on the role's own ontology.
    pub(crate) const fn own(&self, label: Label) -> &Verdict {
        self.own.of(label)
    }

    /// The verdict for `label` on the repaired ontology and the erratum
    /// repaired; `None` when nothing needed repair.
    pub(crate) fn explained(&self, label: Label) -> Option<(&Verdict, Erratum)> {
        self.explained
            .as_ref()
            .map(|(verdicts, erratum)| (verdicts.of(label), *erratum))
    }
}
