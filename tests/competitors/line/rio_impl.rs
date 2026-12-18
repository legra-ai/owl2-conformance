//! `rio_turtle`, the Rio parsers (RDF 1.1 and RDF-star only).

use rio_api::formatter::{QuadsFormatter, TriplesFormatter};
use rio_api::model::{Quad as RioQuad, Triple as RioTriple};
use rio_api::parser::{QuadsParser, TriplesParser};
use rio_turtle::{
    NQuadsFormatter, NQuadsParser, NTriplesFormatter, NTriplesParser, TriGFormatter, TriGParser,
    TurtleError, TurtleFormatter, TurtleParser,
};

use super::adapter::{Doc, Implementation, Lang, Parsed, with_base_directive};
use super::model::Quad;

/// The `rio_turtle` crate.
pub struct Rio;

fn triple(triple: &RioTriple<'_>) -> Result<Quad, String> {
    let (s, p, o) = (
        triple.subject.to_string(),
        triple.predicate.to_string(),
        triple.object.to_string(),
    );
    Quad::from_text([&s, &p, &o], None)
}

fn quad(quad: &RioQuad<'_>) -> Result<Quad, String> {
    let (s, p, o) = (
        quad.subject.to_string(),
        quad.predicate.to_string(),
        quad.object.to_string(),
    );
    let graph = quad.graph_name.map(|graph| graph.to_string());
    Quad::from_text([&s, &p, &o], graph.as_deref())
}

/// Drives a triples parser into the neutral model.
fn drain_triples(mut parser: impl TriplesParser<Error = TurtleError>) -> Parsed {
    let mut quads = Vec::new();
    let mut each = |t: RioTriple<'_>| -> Result<(), TurtleError> {
        quads.push(triple(&t).map_err(|_| TurtleError::from(std::io::Error::other("term")))?);
        Ok(())
    };
    match parser.parse_all(&mut each) {
        Ok(()) => Parsed::Graph(quads),
        Err(error) => Parsed::Rejected(error.to_string()),
    }
}

/// Drives a quads parser into the neutral model.
fn drain_quads(mut parser: impl QuadsParser<Error = TurtleError>) -> Parsed {
    let mut quads = Vec::new();
    let mut each = |q: RioQuad<'_>| -> Result<(), TurtleError> {
        quads.push(quad(&q).map_err(|_| TurtleError::from(std::io::Error::other("term")))?);
        Ok(())
    };
    match parser.parse_all(&mut each) {
        Ok(()) => Parsed::Graph(quads),
        Err(error) => Parsed::Rejected(error.to_string()),
    }
}

fn io(error: impl std::fmt::Display) -> String {
    error.to_string()
}

impl Implementation for Rio {
    fn package(&self) -> &'static str {
        "rio_turtle"
    }

    fn reads(&self, _lang: Lang) -> bool {
        true
    }

    fn writes(&self, _lang: Lang) -> bool {
        true
    }

    fn parse(&self, doc: &Doc) -> Parsed {
        match doc.lang {
            Lang::NTriples => drain_triples(NTriplesParser::new(doc.bytes.as_slice())),
            Lang::NQuads => drain_quads(NQuadsParser::new(doc.bytes.as_slice())),
            Lang::Turtle => {
                drain_triples(TurtleParser::new(with_base_directive(doc).as_slice(), None))
            }
            Lang::TriG => drain_quads(TriGParser::new(with_base_directive(doc).as_slice(), None)),
        }
    }

    fn rewrite(&self, doc: &Doc) -> Result<Vec<u8>, String> {
        let input = if matches!(doc.lang, Lang::Turtle | Lang::TriG) {
            with_base_directive(doc)
        } else {
            doc.bytes.clone()
        };
        let input = input.as_slice();
        match doc.lang {
            Lang::NTriples => {
                let mut out = NTriplesFormatter::new(Vec::new());
                NTriplesParser::new(input)
                    .parse_all(&mut |t| out.format(&t))
                    .map_err(io)?;
                out.finish().map_err(io)
            }
            Lang::NQuads => {
                let mut out = NQuadsFormatter::new(Vec::new());
                NQuadsParser::new(input)
                    .parse_all(&mut |q| out.format(&q))
                    .map_err(io)?;
                out.finish().map_err(io)
            }
            Lang::Turtle => {
                let mut out = TurtleFormatter::new(Vec::new());
                TurtleParser::new(input, None)
                    .parse_all(&mut |t| out.format(&t))
                    .map_err(io)?;
                out.finish().map_err(io)
            }
            Lang::TriG => {
                let mut out = TriGFormatter::new(Vec::new());
                TriGParser::new(input, None)
                    .parse_all(&mut |q| out.format(&q))
                    .map_err(io)?;
                out.finish().map_err(io)
            }
        }
    }
}
