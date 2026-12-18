//! Graph isomorphism over the neutral model: set semantics and a bijection of blank nodes.

use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, HashSet};
use std::hash::{Hash, Hasher};

use super::model::{Quad, Term};

/// Set semantics (duplicates collapse) plus a bijection of blank nodes.
pub fn isomorphic(left: &[Quad], right: &[Quad]) -> bool {
    let left: Vec<&Quad> = left.iter().collect::<HashSet<_>>().into_iter().collect();
    let right: Vec<&Quad> = right.iter().collect::<HashSet<_>>().into_iter().collect();
    if left.len() != right.len() {
        return false;
    }
    let mut left_colors = Colors::new(&left);
    let mut right_colors = Colors::new(&right);
    search(&left, &right, &mut left_colors, &mut right_colors, 0)
}

/// Colour refinement state of one graph: a hash per blank label.
struct Colors(BTreeMap<String, u64>);

impl Colors {
    fn new(quads: &[&Quad]) -> Self {
        let labels = quads
            .iter()
            .flat_map(|quad| quad.blanks())
            .map(|label| (label.to_owned(), 0));
        Self(labels.collect())
    }

    fn of(&self, label: &str) -> u64 {
        self.0.get(label).copied().unwrap_or(0)
    }

    fn term_hash(&self, term: &Term, hasher: &mut DefaultHasher) {
        match term {
            Term::Blank(label) => (1u8, self.of(label)).hash(hasher),
            Term::Triple(parts) => {
                2u8.hash(hasher);
                parts.iter().for_each(|part| self.term_hash(part, hasher));
            }
            other => other.hash(hasher),
        }
    }

    fn quad_hash(&self, quad: &Quad) -> u64 {
        let mut hasher = DefaultHasher::new();
        quad.parts
            .iter()
            .for_each(|term| self.term_hash(term, &mut hasher));
        match &quad.graph {
            Some(graph) => self.term_hash(graph, &mut hasher),
            None => 0u8.hash(&mut hasher),
        }
        hasher.finish()
    }

    /// One refinement round; returns whether the partition changed.
    fn refine(&mut self, quads: &[&Quad]) -> bool {
        let mut evidence: BTreeMap<&str, Vec<(u64, usize)>> = BTreeMap::new();
        for quad in quads {
            let hash = self.quad_hash(quad);
            for (position, label) in quad.blanks().into_iter().enumerate() {
                evidence.entry(label).or_default().push((hash, position));
            }
        }
        let mut next = BTreeMap::new();
        for (label, mut seen) in evidence {
            seen.sort_unstable();
            let mut hasher = DefaultHasher::new();
            (self.of(label), seen).hash(&mut hasher);
            next.insert(label.to_owned(), hasher.finish());
        }
        let classes =
            |colors: &BTreeMap<String, u64>| colors.values().collect::<HashSet<_>>().len();
        let changed = classes(&next) != classes(&self.0);
        self.0 = next;
        changed
    }

    fn signature(&self, quads: &[&Quad]) -> Vec<u64> {
        let mut hashes: Vec<u64> = quads.iter().map(|quad| self.quad_hash(quad)).collect();
        hashes.sort_unstable();
        hashes
    }

    fn classes(&self) -> BTreeMap<u64, Vec<&String>> {
        let mut classes: BTreeMap<u64, Vec<&String>> = BTreeMap::new();
        self.0
            .iter()
            .for_each(|(label, color)| classes.entry(*color).or_default().push(label));
        classes
    }
}

fn search(left: &[&Quad], right: &[&Quad], lc: &mut Colors, rc: &mut Colors, depth: usize) -> bool {
    while lc.refine(left) | rc.refine(right) {}
    if lc.signature(left) != rc.signature(right) {
        return false;
    }
    let left_classes = lc.classes();
    let right_classes = rc.classes();
    if left_classes.len() != right_classes.len() {
        return false;
    }
    let Some((color, labels)) = left_classes.iter().find(|(_, labels)| labels.len() > 1) else {
        return true;
    };
    let Some(candidates) = right_classes.get(color) else {
        return false;
    };
    if candidates.len() != labels.len() || depth > 64 {
        return false;
    }
    let pick = labels[0].clone();
    let fresh = 0x9e37_79b9_7f4a_7c15u64.wrapping_add(depth as u64);
    candidates.iter().any(|candidate| {
        let mut left_next = Colors(lc.0.clone());
        let mut right_next = Colors(rc.0.clone());
        left_next.0.insert(pick.clone(), fresh);
        right_next.0.insert((*candidate).clone(), fresh);
        search(left, right, &mut left_next, &mut right_next, depth + 1)
    })
}

/// Checks the comparison itself before any implementation is scored with it.
pub fn self_check() {
    let quad =
        |s: &str, o: &str| Quad::from_text([s, "<urn:p>", o], None).expect("a valid test quad");
    let base = [
        quad("_:a", "_:b"),
        quad("_:b", "<<( _:a <urn:q> \"x\"@en--ltr )>>"),
        quad("<urn:s>", "\"1\"^^<urn:t>"),
    ];
    let renamed = [
        quad("_:y", "_:x"),
        quad("_:x", "<<( _:y <urn:q> \"x\"@EN--ltr )>>"),
        quad("<urn:s>", "\"1\"^^<urn:t>"),
    ];
    assert!(
        isomorphic(&base, &renamed),
        "a blank-node renaming must be isomorphic"
    );
    let merged = [
        quad("_:a", "_:a"),
        quad("_:b", "<<( _:a <urn:q> \"x\"@en--ltr )>>"),
        quad("<urn:s>", "\"1\"^^<urn:t>"),
    ];
    assert!(
        !isomorphic(&base, &merged),
        "merging two blank nodes is not isomorphic"
    );
    assert!(
        !isomorphic(&base, &base[..2]),
        "a missing statement is not isomorphic"
    );
    let other = [
        base[0].clone(),
        base[1].clone(),
        quad("<urn:s>", "\"2\"^^<urn:t>"),
    ];
    assert!(
        !isomorphic(&base, &other),
        "a different literal is not isomorphic"
    );
    let twins = [quad("_:a", "<urn:o>"), quad("_:b", "<urn:o>")];
    let other_twins = [quad("_:c", "<urn:o>"), quad("_:d", "<urn:o>")];
    assert!(
        isomorphic(&twins, &other_twins),
        "interchangeable blank nodes must match"
    );
}
