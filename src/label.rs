//! Species and profile labels carried by a test case.

use std::fmt;

/// A syntactic species or profile a test case is labelled with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum Label {
    Dl,
    El,
    Ql,
    Rl,
}

impl Label {
    /// Every label, in report order.
    pub(crate) const ALL: [Self; 4] = [Self::Dl, Self::El, Self::Ql, Self::Rl];

    /// The label named by a `test:species` or `test:profile` value.
    pub(crate) fn from_test_term(local: &str) -> Option<Self> {
        match local {
            "DL" => Some(Self::Dl),
            "EL" => Some(Self::El),
            "QL" => Some(Self::Ql),
            "RL" => Some(Self::Rl),
            _ => None,
        }
    }

    /// This label's position in [`Self::ALL`].
    pub(crate) const fn index(self) -> usize {
        self as usize
    }

    const fn bit(self) -> u8 {
        1 << self as u8
    }
}

impl fmt::Display for Label {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Dl => "DL",
            Self::El => "EL",
            Self::Ql => "QL",
            Self::Rl => "RL",
        })
    }
}

/// A set of labels.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct LabelSet(u8);

impl LabelSet {
    /// Add `label`.
    pub(crate) fn insert(&mut self, label: Label) {
        self.0 |= label.bit();
    }

    /// Whether `label` is present.
    pub(crate) const fn contains(self, label: Label) -> bool {
        self.0 & label.bit() != 0
    }
}

impl fmt::Display for LabelSet {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names: Vec<String> = Label::ALL // bounded: four labels
            .into_iter()
            .filter(|label| self.contains(*label))
            .map(|label| label.to_string())
            .collect();
        write!(formatter, "{{{}}}", names.join(","))
    }
}
