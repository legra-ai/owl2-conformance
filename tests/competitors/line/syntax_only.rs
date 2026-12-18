//! `nquads-syntax` and `turtle-syntax`: syntax-only parsers.

use nquads_syntax::rdf_syntax::{RdfDisplay, RdfQuad};

use super::adapter::{Doc, Implementation, Lang, Parsed};
use super::model::Quad;

/// The `nquads-syntax` crate (N-Quads, RDF 1.1).
pub struct NquadsSyntax;

/// The `turtle-syntax` crate (Turtle; an AST without a graph model).
pub struct TurtleSyntax;

fn convert(quad: &RdfQuad) -> Result<Quad, String> {
    let (s, p, o) = (
        quad.0.rdf_display().to_string(),
        quad.1.rdf_display().to_string(),
        quad.2.rdf_display().to_string(),
    );
    let graph = quad.3.as_ref().map(|g| g.rdf_display().to_string());
    Quad::from_text([&s, &p, &o], graph.as_deref())
}

impl Implementation for NquadsSyntax {
    fn package(&self) -> &'static str {
        "nquads-syntax"
    }

    fn reads(&self, lang: Lang) -> bool {
        lang == Lang::NQuads
    }

    fn parse(&self, doc: &Doc) -> Parsed {
        let Ok(text) = std::str::from_utf8(&doc.bytes) else {
            return Parsed::Rejected("not UTF-8".to_owned());
        };
        match nquads_syntax::document_from_str(text) {
            Ok((quads, _)) => match quads.iter().map(convert).collect::<Result<Vec<_>, _>>() {
                Ok(all) => Parsed::Graph(all),
                Err(error) => Parsed::Failed(error),
            },
            Err(error) => Parsed::Rejected(error.to_string()),
        }
    }
}

impl Implementation for TurtleSyntax {
    fn package(&self) -> &'static str {
        "turtle-syntax"
    }

    fn reads(&self, lang: Lang) -> bool {
        lang == Lang::Turtle
    }

    fn evaluates(&self) -> bool {
        false
    }

    fn parse(&self, doc: &Doc) -> Parsed {
        use turtle_syntax::{Document, parsing::Parse};
        let Ok(text) = std::str::from_utf8(&doc.bytes) else {
            return Parsed::Rejected("not UTF-8".to_owned());
        };
        match Document::parse_str(text, |span| span) {
            Ok(_) => Parsed::Accepted("syntax only: no graph model".to_owned()),
            Err(error) => Parsed::Rejected(format!("{:?}", error.0)),
        }
    }
}
