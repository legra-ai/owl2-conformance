//! A comparison dataset: statements of plain keys, equal up to blank-node renaming.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::hash::{DefaultHasher, Hash, Hasher};

use iri_rfc3987::Iri;
use rdf_line_codec::{LineSyntax, RdfVersion};
use rdf_structural_model::{
    GeneralizedGraphName, GeneralizedQuad, GeneralizedTerm, GraphName, Literal, LiteralFacets,
    Quad, Subject, Term,
};

/// Prefix that smuggles a generalized blank predicate through N-Quads.
const GENERALIZED: &str = "urn:x-test-generalized-blank:";

/// One position of a statement.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Key {
    Iri(String),
    Blank(String),
    /// Lexical form, datatype IRI, lower-cased language (and direction).
    Literal(String, String, Option<String>),
    Default,
}

pub type Statement = [Key; 4];

/// A set of statements (subject, predicate, object, graph).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Dataset(pub BTreeSet<Statement>);

impl Key {
    fn from_literal(literal: &Literal) -> Self {
        let language = match literal.metadata().facets() {
            LiteralFacets::Language(tag) => Some(tag.as_str().to_ascii_lowercase()),
            LiteralFacets::Directional {
                language,
                direction,
            } => Some(format!(
                "{}--{direction:?}",
                language.as_str().to_ascii_lowercase()
            )),
            LiteralFacets::None => None,
        };
        Self::Literal(
            literal.lexical().to_owned(),
            literal.metadata().datatype().as_str().to_owned(),
            language,
        )
    }

    fn from_iri(iri: &Iri<String>) -> Self {
        match iri.as_str().strip_prefix(GENERALIZED) {
            Some(label) => Self::Blank(label.to_owned()),
            None => Self::Iri(iri.as_str().to_owned()),
        }
    }

    fn from_generalized(term: &GeneralizedTerm) -> Self {
        match term {
            GeneralizedTerm::Iri(iri) => Self::from_iri(iri),
            GeneralizedTerm::BlankNode(id) => Self::Blank(id.label().to_owned()),
            GeneralizedTerm::Literal(literal) => Self::from_literal(literal),
            GeneralizedTerm::Triple(_) => Self::Iri("urn:unexpected:triple-term".to_owned()),
            GeneralizedTerm::Extension(never) => match *never {},
        }
    }
}

impl Dataset {
    /// Inserts one statement.
    pub fn insert(&mut self, statement: Statement) {
        self.0.insert(statement);
    }

    /// Parses N-Quads with the line codec; a blank predicate is rewritten to a marker IRI.
    pub fn parse_nquads(bytes: &[u8]) -> Result<Self, String> {
        let scope =
            Iri::parse_owned("urn:test:expected".to_owned()).map_err(|(e, _)| e.to_string())?;
        let syntax = LineSyntax::new(scope, RdfVersion::V12, 32);
        let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
        let mut dataset = Self::default();
        for line in text.lines() {
            let line = generalize_predicate(line);
            let quad = syntax
                .parse_nquad(line.as_bytes())
                .map_err(|e| e.to_string())?;
            if let Some(quad) = quad {
                dataset.insert_quad(&quad);
            }
        }
        Ok(dataset)
    }

    /// Inserts a shared-model quad.
    pub fn insert_quad(&mut self, quad: &Quad) {
        let triple = quad.triple();
        let subject = match triple.subject() {
            Subject::Iri(iri) => Key::from_iri(iri),
            Subject::BlankNode(id) => Key::Blank(id.label().to_owned()),
            Subject::Extension(never) => match *never {},
        };
        let object = match triple.object() {
            Term::Iri(iri) => Key::from_iri(iri),
            Term::BlankNode(id) => Key::Blank(id.label().to_owned()),
            Term::Literal(literal) => Key::from_literal(literal),
            Term::Triple(_) => Key::Iri("urn:unexpected:triple-term".to_owned()),
            Term::Extension(never) => match *never {},
        };
        let graph = match quad.graph() {
            GraphName::Default => Key::Default,
            GraphName::Iri(iri) => Key::from_iri(iri),
            GraphName::BlankNode(id) => Key::Blank(id.label().to_owned()),
            GraphName::Extension(never) => match *never {},
        };
        self.insert([subject, Key::from_iri(triple.predicate()), object, graph]);
    }

    /// Inserts a generalized quad (blank predicates and graph terms of any kind).
    pub fn insert_generalized(&mut self, quad: &GeneralizedQuad) {
        let triple = quad.triple();
        let graph = match quad.graph() {
            GeneralizedGraphName::Default => Key::Default,
            GeneralizedGraphName::Term(term) => Key::from_generalized(term),
        };
        self.insert([
            Key::from_generalized(triple.subject()),
            Key::from_generalized(triple.predicate()),
            Key::from_generalized(triple.object()),
            graph,
        ]);
    }

    /// Equality up to a bijective renaming of blank nodes.
    pub fn isomorphic(&self, other: &Self) -> bool {
        if self.0.len() != other.0.len() {
            return false;
        }
        let left = self.colors();
        let right = other.colors();
        let left_classes = classes(&left);
        let right_classes = classes(&right);
        let sizes = |classes: &BTreeMap<u64, Vec<&str>>| {
            classes
                .iter()
                .map(|(color, items)| (*color, items.len()))
                .collect::<Vec<_>>()
        };
        if sizes(&left_classes) != sizes(&right_classes) {
            return false;
        }
        let mut order: Vec<&str> = left.keys().map(String::as_str).collect();
        order.sort_by_key(|blank| left_classes[&left[*blank]].len());
        let mut search = Search {
            left: self,
            right: other,
            colors: &left,
            candidates: &right_classes,
        };
        search.assign(&order, &mut HashMap::new(), &mut BTreeSet::new())
    }

    /// Iterated refinement of blank-node colors by their neighbourhoods.
    fn colors(&self) -> HashMap<String, u64> {
        let mut colors: HashMap<String, u64> = HashMap::new();
        for key in self.0.iter().flatten() {
            if let Key::Blank(label) = key {
                colors.insert(label.clone(), 0);
            }
        }
        let mut count_before = 1;
        for _ in 0..=colors.len() {
            let mut signatures: HashMap<String, Vec<u64>> = HashMap::new();
            for statement in &self.0 {
                for (position, key) in statement.iter().enumerate() {
                    let Key::Blank(label) = key else { continue };
                    let mut hasher = DefaultHasher::new();
                    position.hash(&mut hasher);
                    for other in statement {
                        match other {
                            Key::Blank(neighbour) => colors[neighbour].hash(&mut hasher),
                            plain => plain.hash(&mut hasher),
                        }
                    }
                    signatures
                        .entry(label.clone())
                        .or_default()
                        .push(hasher.finish());
                }
            }
            for (label, mut signature) in signatures {
                signature.sort_unstable();
                let mut hasher = DefaultHasher::new();
                colors[&label].hash(&mut hasher);
                signature.hash(&mut hasher);
                colors.insert(label, hasher.finish());
            }
            let count = colors.values().collect::<BTreeSet<_>>().len();
            if count == count_before {
                break;
            }
            count_before = count;
        }
        colors
    }

    fn maps_onto(&self, other: &Self, mapping: &HashMap<&str, &str>, complete: bool) -> bool {
        self.0.iter().all(|statement| {
            let mut mapped = statement.clone();
            for key in &mut mapped {
                if let Key::Blank(label) = key {
                    match mapping.get(label.as_str()) {
                        Some(target) => *label = (*target).to_owned(),
                        None if complete => return false,
                        None => return true,
                    }
                }
            }
            other.0.contains(&mapped)
        })
    }
}

fn classes(colors: &HashMap<String, u64>) -> BTreeMap<u64, Vec<&str>> {
    let mut classes: BTreeMap<u64, Vec<&str>> = BTreeMap::new();
    for (blank, color) in colors {
        classes.entry(*color).or_default().push(blank);
    }
    classes
}

/// Backtracking bijection search over colour classes.
struct Search<'a> {
    left: &'a Dataset,
    right: &'a Dataset,
    colors: &'a HashMap<String, u64>,
    candidates: &'a BTreeMap<u64, Vec<&'a str>>,
}

impl<'a> Search<'a> {
    fn assign(
        &mut self,
        order: &[&'a str],
        mapping: &mut HashMap<&'a str, &'a str>,
        used: &mut BTreeSet<&'a str>,
    ) -> bool {
        let Some((blank, rest)) = order.split_first() else {
            return self.left.maps_onto(self.right, mapping, true);
        };
        let candidates = self.candidates;
        for candidate in &candidates[&self.colors[*blank]] {
            if used.contains(candidate) {
                continue;
            }
            mapping.insert(blank, candidate);
            used.insert(candidate);
            if self.left.maps_onto(self.right, mapping, false) && self.assign(rest, mapping, used) {
                return true;
            }
            mapping.remove(blank);
            used.remove(candidate);
        }
        false
    }
}

/// Rewrites `_:x _:p ...` so that the blank predicate parses as an IRI.
fn generalize_predicate(line: &str) -> String {
    let mut parts = line.splitn(3, ' ');
    let (Some(subject), Some(predicate), Some(rest)) = (parts.next(), parts.next(), parts.next())
    else {
        return line.to_owned();
    };
    match predicate.strip_prefix("_:") {
        Some(label) => format!("{subject} <{GENERALIZED}{label}> {rest}"),
        None => line.to_owned(),
    }
}
