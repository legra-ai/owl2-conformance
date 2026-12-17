//! Structural comparison modulo a renaming of anonymous individuals.
//!
//! Anonymous individuals are local to their ontology (OWL 2 Structural
//! Specification §5.6.2), and writers may relabel them: the RDF/XML writer
//! encodes each blank node's scope into its label. Two axiom sets are equal
//! when a bijection between their anonymous individuals makes them equal.

use std::collections::{BTreeMap, BTreeSet};

use crate::axiom_text::AxiomText;
use crate::ontology::ParsedOntology;

/// Candidate bijections tried at most; anonymous individuals that no
/// axiom distinguishes are permuted only up to this bound.
const MAX_CANDIDATES: usize = 40_320;

/// An ontology's axioms as Functional-Style text.
struct AxiomTexts {
    texts: BTreeSet<String>, // bounded: one test document
}

impl AxiomTexts {
    fn of(ontology: &ParsedOntology) -> Self {
        let texts = ontology
            .axioms()
            .iter()
            .map(|axiom| AxiomText(axiom).to_string())
            .collect();
        Self { texts }
    }

    /// Every anonymous-individual label (`_:...`) in the texts.
    fn labels(&self) -> BTreeSet<String> {
        let mut labels = BTreeSet::new();
        for text in &self.texts {
            rewrite(text, |label| {
                labels.insert(label.to_owned());
                label.to_owned()
            });
        }
        labels
    }

    /// The axioms mentioning `label`, with it marked and every other label
    /// blanked: equal signatures are candidates for the bijection.
    fn signature(&self, label: &str) -> Vec<String> {
        self.texts
            .iter()
            .filter(|text| mentions(text, label))
            .map(|text| {
                rewrite(text, |other| {
                    if other == label { "@" } else { "?" }.to_owned()
                })
            })
            .collect()
    }

    fn renamed(&self, renaming: &BTreeMap<String, String>) -> BTreeSet<String> {
        self.texts
            .iter()
            .map(|text| rewrite(text, |label| renaming[label].clone()))
            .collect()
    }
}

/// Whether `text` has the token `_:label`.
fn mentions(text: &str, label: &str) -> bool {
    let mut found = false;
    rewrite(text, |token| {
        found |= token == label;
        String::new()
    });
    found
}

/// Replace every `_:label` token of `text` with `_:` and `rename(label)`.
fn rewrite(text: &str, mut rename: impl FnMut(&str) -> String) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("_:") {
        out.push_str(&rest[..start + 2]);
        let tail = &rest[start + 2..];
        let end = tail
            .find(|c: char| c.is_whitespace() || c == ')' || c == '(')
            .unwrap_or(tail.len());
        out.push_str(&rename(&tail[..end]));
        rest = &tail[end..];
    }
    out.push_str(rest);
    out
}

impl ParsedOntology {
    /// Whether the axiom sets are equal under some bijective renaming of
    /// anonymous individuals.
    pub(crate) fn axioms_equal_modulo_anonymous(&self, other: &Self) -> bool {
        let (left, right) = (AxiomTexts::of(self), AxiomTexts::of(other));
        let (left_labels, right_labels) = (left.labels(), right.labels());
        if left.texts.len() != right.texts.len() || left_labels.len() != right_labels.len() {
            return false;
        }
        // bounded: one test document's anonymous individuals
        let mut groups: BTreeMap<Vec<String>, (Vec<String>, Vec<String>)> = BTreeMap::new();
        for label in &left_labels {
            groups
                .entry(left.signature(label))
                .or_default()
                .0
                .push(label.clone());
        }
        for label in &right_labels {
            groups
                .entry(right.signature(label))
                .or_default()
                .1
                .push(label.clone());
        }
        let groups: Vec<_> = groups.into_values().collect(); // bounded: as above
        if groups.iter().any(|(l, r)| l.len() != r.len()) {
            return false;
        }
        Matcher {
            left: &left,
            right: &right,
            groups: &groups,
            renaming: BTreeMap::new(),
            budget: MAX_CANDIDATES,
        }
        .extend(0)
    }
}

/// Backtracking search for a bijection, group by group.
struct Matcher<'a> {
    left: &'a AxiomTexts,
    right: &'a AxiomTexts,
    groups: &'a [(Vec<String>, Vec<String>)],
    /// Right label to left label.
    renaming: BTreeMap<String, String>, // bounded: one document's anonymous individuals
    budget: usize,
}

impl Matcher<'_> {
    fn extend(&mut self, group: usize) -> bool {
        let Some((lefts, _)) = self.groups.get(group) else {
            self.budget = self.budget.saturating_sub(1);
            return self.right.renamed(&self.renaming) == self.left.texts;
        };
        self.assign(group, 0, &mut vec![false; lefts.len()])
    }

    /// Map the right label at `position` of `group` to an unused left label.
    fn assign(&mut self, group: usize, position: usize, used: &mut [bool]) -> bool {
        let (lefts, rights) = &self.groups[group];
        if position == rights.len() {
            return self.extend(group + 1);
        }
        for index in 0..lefts.len() {
            if used[index] || self.budget == 0 {
                continue;
            }
            used[index] = true;
            self.renaming
                .insert(rights[position].clone(), lefts[index].clone());
            if self.assign(group, position + 1, used) {
                return true;
            }
            used[index] = false;
        }
        false
    }
}
