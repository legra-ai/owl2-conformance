//! A neutral RDF term and quad model that every adapter converts into, plus the
//! parser for the textual term forms several libraries print.

use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, HashSet};
use std::hash::{Hash, Hasher};

const XSD_STRING: &str = "http://www.w3.org/2001/XMLSchema#string";
const RDF_LANG_STRING: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#langString";
const RDF_DIR_LANG_STRING: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#dirLangString";

/// A literal with every facet explicit.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Lit {
    lexical: String,
    datatype: String,
    language: Option<String>,
    direction: Option<String>,
}

/// An RDF term, with RDF 1.2 triple terms.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Term {
    Iri(String),
    Blank(String),
    Literal(Lit),
    Triple(Box<[Term; 3]>),
}

impl Term {
    /// A literal; the datatype follows from the language and direction.
    pub fn literal(
        lexical: &str,
        datatype: Option<&str>,
        language: Option<&str>,
        direction: Option<&str>,
    ) -> Self {
        let datatype = match (language, direction) {
            (Some(_), Some(_)) => RDF_DIR_LANG_STRING,
            (Some(_), None) => RDF_LANG_STRING,
            _ => datatype.unwrap_or(XSD_STRING),
        };
        Self::Literal(Lit {
            lexical: lexical.to_owned(),
            datatype: datatype.to_owned(),
            language: language.map(str::to_ascii_lowercase),
            direction: direction.map(str::to_ascii_lowercase),
        })
    }

    /// Parses one N-Triples style term (also `<<( s p o )>>` and `<< s p o >>`).
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut cursor = Cursor { rest: text.trim() };
        let term = cursor.term()?;
        if cursor.rest.is_empty() {
            Ok(term)
        } else {
            Err(format!("trailing text in term {text:?}"))
        }
    }

    fn blanks<'a>(&'a self, into: &mut Vec<&'a str>) {
        match self {
            Self::Blank(label) => into.push(label),
            Self::Triple(parts) => parts.iter().for_each(|part| part.blanks(into)),
            Self::Iri(_) | Self::Literal(_) => {}
        }
    }
}

/// One statement; `graph` is `None` for the default graph.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Quad {
    pub parts: [Term; 3],
    pub graph: Option<Term>,
}

impl Quad {
    pub fn new(subject: Term, predicate: Term, object: Term, graph: Option<Term>) -> Self {
        Self {
            parts: [subject, predicate, object],
            graph,
        }
    }

    /// Builds a quad from printed terms.
    pub fn from_text(parts: [&str; 3], graph: Option<&str>) -> Result<Self, String> {
        let graph = graph.map(Term::parse).transpose()?;
        Ok(Self::new(
            Term::parse(parts[0])?,
            Term::parse(parts[1])?,
            Term::parse(parts[2])?,
            graph,
        ))
    }

    /// Parses the statements of an N-Triples or N-Quads document, one per line.
    pub fn parse_lines(text: &str, quads: bool) -> Result<Vec<Self>, String> {
        let mut out = Vec::new();
        for line in text
            .lines()
            .filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with('#'))
        {
            let mut cursor = Cursor { rest: line };
            let (s, p, o) = (cursor.term()?, cursor.term()?, cursor.term()?);
            cursor.skip_space();
            let graph = if quads && !cursor.rest.starts_with('.') {
                Some(cursor.term()?)
            } else {
                None
            };
            cursor.skip_space();
            if cursor.rest != "." {
                return Err(format!("bad statement end in {line:?}"));
            }
            out.push(Self::new(s, p, o, graph));
        }
        Ok(out)
    }

    fn blanks(&self) -> Vec<&str> {
        let mut found = Vec::new();
        self.parts
            .iter()
            .chain(self.graph.iter())
            .for_each(|term| term.blanks(&mut found));
        found
    }
}

struct Cursor<'a> {
    rest: &'a str,
}

impl Cursor<'_> {
    fn skip_space(&mut self) {
        self.rest = self.rest.trim_start();
    }

    fn take(&mut self, expected: &str) -> bool {
        match self.rest.strip_prefix(expected) {
            Some(rest) => {
                self.rest = rest;
                true
            }
            None => false,
        }
    }

    fn term(&mut self) -> Result<Term, String> {
        self.skip_space();
        if self.take("<<") {
            let parenthesised = self.take("(");
            let mut parts = Vec::new();
            for _ in 0..3 {
                parts.push(self.term()?);
            }
            self.skip_space();
            let closed = if parenthesised {
                self.take(")>>")
            } else {
                self.take(">>")
            };
            let parts: [Term; 3] = parts
                .try_into()
                .map_err(|_| "triple term arity".to_owned())?;
            return if closed {
                Ok(Term::Triple(Box::new(parts)))
            } else {
                Err("unclosed triple term".to_owned())
            };
        }
        if self.take("<") {
            return Ok(Term::Iri(self.until('>')?));
        }
        if self.take("_:") {
            let end = self
                .rest
                .find(|c: char| c.is_whitespace())
                .unwrap_or(self.rest.len());
            let (label, rest) = self.rest.split_at(end);
            self.rest = rest;
            return Ok(Term::Blank(label.to_owned()));
        }
        if self.take("\"") {
            return self.literal();
        }
        Err(format!(
            "unrecognised term at {:?}",
            self.rest.chars().take(20).collect::<String>()
        ))
    }

    fn literal(&mut self) -> Result<Term, String> {
        let lexical = self.until('"')?;
        if self.take("^^<") {
            let datatype = self.until('>')?;
            return Ok(Term::literal(&lexical, Some(&datatype), None, None));
        }
        if self.take("@") {
            let end = self
                .rest
                .find(|c: char| c.is_whitespace() || c == ')')
                .unwrap_or(self.rest.len());
            let (tag, rest) = self.rest.split_at(end);
            self.rest = rest;
            return Ok(match tag.split_once("--") {
                Some((language, direction)) => {
                    Term::literal(&lexical, None, Some(language), Some(direction))
                }
                None => Term::literal(&lexical, None, Some(tag), None),
            });
        }
        Ok(Term::literal(&lexical, None, None, None))
    }

    /// Reads up to the closing delimiter, resolving `\` escapes.
    fn until(&mut self, close: char) -> Result<String, String> {
        let mut out = String::new();
        let mut chars = self.rest.char_indices();
        while let Some((index, c)) = chars.next() {
            if c == close {
                self.rest = &self.rest[index + c.len_utf8()..];
                return Ok(out);
            }
            if c != '\\' {
                out.push(c);
                continue;
            }
            let (_, escape) = chars.next().ok_or("dangling escape")?;
            let digits = match escape {
                'u' => 4,
                'U' => 8,
                other => {
                    out.push(match other {
                        't' => '\t',
                        'b' => '\u{8}',
                        'n' => '\n',
                        'r' => '\r',
                        'f' => '\u{c}',
                        plain => plain,
                    });
                    continue;
                }
            };
            let hex: String = chars
                .by_ref()
                .take(digits)
                .map(|(_, digit)| digit)
                .collect();
            let scalar = u32::from_str_radix(&hex, 16).map_err(|e| e.to_string())?;
            out.push(char::from_u32(scalar).ok_or("invalid scalar escape")?);
        }
        Err(format!("missing closing {close}"))
    }
}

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
