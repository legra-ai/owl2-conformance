//! An RDF graph compared modulo blank-node labels.

use std::collections::HashMap;

use rdf_structural_model::{Subject, Term, Triple};

/// The triples of one document.
///
/// Writers may relabel blank nodes, so two graphs are compared as
/// multisets of shapes in which every blank node is one placeholder. This
/// is weaker than graph isomorphism; it detects lost, added, or altered
/// ground terms and changed triple counts.
#[derive(Debug, Clone, Default)]
pub(crate) struct Graph {
    triples: Vec<Triple>, // bounded: one test document
}

impl Graph {
    pub(crate) fn insert(&mut self, triple: Triple) {
        self.triples.push(triple);
    }

    pub(crate) fn triples(&self) -> &[Triple] {
        &self.triples
    }

    /// The least shape that occurs a different number of times in `other`,
    /// so reports are reproducible.
    pub(crate) fn first_difference(&self, other: &Self) -> Option<String> {
        let (left, right) = (self.shapes(), other.shapes());
        let differs = |shape: &String, count: &usize, other: &HashMap<String, usize>| {
            other.get(shape) != Some(count)
        };
        left.iter()
            .filter(|(shape, count)| differs(shape, count, &right))
            .chain(
                right
                    .iter()
                    .filter(|(shape, count)| differs(shape, count, &left)),
            )
            .map(|(shape, _)| shape)
            .min()
            .cloned()
    }

    fn shapes(&self) -> HashMap<String, usize> {
        let mut shapes = HashMap::new(); // bounded: one test document
        for triple in &self.triples {
            *shapes.entry(shape(triple)).or_default() += 1;
        }
        shapes
    }
}

/// One triple in N-Triples-like notation, for report lines.
pub(crate) struct TripleText<'a>(pub(crate) &'a Triple);

impl std::fmt::Display for TripleText<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let triple = self.0;
        match triple.subject() {
            Subject::Iri(iri) => write!(formatter, "<{}>", iri.as_str())?,
            Subject::BlankNode(blank) => write!(formatter, "_:{}", blank.label())?,
            Subject::Extension(_) => formatter.write_str("?")?,
        }
        write!(formatter, " <{}> ", triple.predicate().as_str())?;
        match triple.object() {
            Term::Iri(iri) => write!(formatter, "<{}>", iri.as_str()),
            Term::BlankNode(blank) => write!(formatter, "_:{}", blank.label()),
            Term::Literal(literal) => write!(formatter, "{:?}", literal.lexical()),
            other => write!(formatter, "{other:?}"),
        }
    }
}

fn shape(triple: &Triple) -> String {
    let subject = match triple.subject() {
        Subject::Iri(iri) => format!("<{}>", iri.as_str()),
        Subject::BlankNode(_) => "_".to_owned(),
        Subject::Extension(_) => "?".to_owned(),
    };
    let object = match triple.object() {
        Term::Iri(iri) => format!("<{}>", iri.as_str()),
        Term::BlankNode(_) => "_".to_owned(),
        Term::Literal(literal) => format!("{literal:?}"),
        other => format!("{other:?}"),
    };
    format!("{subject} <{}> {object}", triple.predicate().as_str())
}
