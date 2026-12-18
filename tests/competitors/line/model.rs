//! A neutral RDF term and quad model that every adapter converts into, plus the
//! parser for the textual term forms several libraries print.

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

    pub(super) fn blanks<'a>(&'a self, into: &mut Vec<&'a str>) {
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

    pub(super) fn blanks(&self) -> Vec<&str> {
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
