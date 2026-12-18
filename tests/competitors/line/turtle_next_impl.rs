//! `turtle-syntax-next`: the maintained fork of `turtle-syntax`, which also builds triples.

use iref3::IriBuf;
use rdf_types_022::generator::Blank;
use turtle_syntax_next::{Document, Parse};

use super::adapter::{Doc, Implementation, Lang, Parsed};
use super::model::Quad;

/// The `turtle-syntax-next` crate (Turtle 1.1).
pub struct TurtleSyntaxNext;

impl Implementation for TurtleSyntaxNext {
    fn package(&self) -> &'static str {
        "turtle-syntax-next"
    }

    fn reads(&self, lang: Lang) -> bool {
        lang == Lang::Turtle
    }

    fn parse(&self, doc: &Doc) -> Parsed {
        let Ok(text) = std::str::from_utf8(&doc.bytes) else {
            return Parsed::Rejected("not UTF-8".to_owned());
        };
        let document = match Document::parse_str(text, |span| span) {
            Ok((document, _)) => document,
            Err(error) => return Parsed::Rejected(format!("{:?}", error.0)),
        };
        let base = match IriBuf::new(doc.base.clone()) {
            Ok(base) => base,
            Err(error) => return Parsed::Failed(format!("{error:?}")),
        };
        let triples = match document.build_lexical_triples(Some(base), Blank::new()) {
            Ok(triples) => triples,
            Err(error) => return Parsed::Rejected(format!("{:?}", error.0)),
        };
        let text: String = triples.iter().map(|t| format!("{t} .\n")).collect();
        match Quad::parse_lines(&text, false) {
            Ok(all) => Parsed::Graph(all),
            Err(error) => Parsed::Failed(error),
        }
    }
}
