//! `sophia_turtle`, the Sophia parsers and serializers (RDF 1.2 capable).

use sophia_api::parser::{QuadParser, TripleParser};
use sophia_api::quad::Spog;
use sophia_api::serializer::{QuadSerializer, Stringifier, TripleSerializer};
use sophia_api::source::{QuadSource, TripleSource};
use sophia_api::term::SimpleTerm;
use sophia_api::version::Version;
use sophia_turtle::parser::nq::NQuadsParser;
use sophia_turtle::parser::nt::NTriplesParser;
use sophia_turtle::parser::trig::TriGParser;
use sophia_turtle::parser::turtle::TurtleParser;
use sophia_turtle::serializer::nq::{NQuadsConfig, NQuadsSerializer};
use sophia_turtle::serializer::nt::{NTriplesConfig, NTriplesSerializer};
use sophia_turtle::serializer::trig::TriGSerializer;
use sophia_turtle::serializer::turtle::TurtleSerializer;

use super::adapter::{Doc, Implementation, Lang, Parsed, Rdf, with_base_directive};
use super::model::{Quad, Term};

/// The `sophia_turtle` crate.
pub struct Sophia;

fn term(source: &SimpleTerm<'_>) -> Result<Term, String> {
    match source {
        SimpleTerm::Iri(iri) => Ok(Term::Iri(iri.to_string())),
        SimpleTerm::BlankNode(id) => Ok(Term::Blank(id.as_str().to_owned())),
        SimpleTerm::LiteralDatatype(lexical, datatype) => {
            Ok(Term::literal(lexical, Some(datatype.as_str()), None, None))
        }
        SimpleTerm::LiteralLanguage(lexical, tag, direction) => {
            let direction = direction.map(|d| format!("{d:?}"));
            Ok(Term::literal(
                lexical,
                None,
                Some(tag.as_str()),
                direction.as_deref(),
            ))
        }
        SimpleTerm::Triple(parts) => Ok(Term::Triple(Box::new([
            term(&parts[0])?,
            term(&parts[1])?,
            term(&parts[2])?,
        ]))),
        SimpleTerm::Variable(_) => Err("variable in data".to_owned()),
    }
}

fn quad(spo: &[SimpleTerm<'_>; 3], graph: Option<&SimpleTerm<'_>>) -> Result<Quad, String> {
    let graph = graph.map(term).transpose()?;
    Ok(Quad::new(
        term(&spo[0])?,
        term(&spo[1])?,
        term(&spo[2])?,
        graph,
    ))
}

fn version(doc: &Doc) -> Version {
    match doc.rdf {
        Rdf::V11 => Version::Rdf11,
        Rdf::V12 => Version::Rdf12,
    }
}

fn triples(doc: &Doc) -> Result<Vec<[SimpleTerm<'static>; 3]>, String> {
    let input = with_base_directive(doc);
    let bytes = input.as_slice();
    let collected = match doc.lang {
        Lang::NTriples => NTriplesParser::new()
            .with_version(version(doc))
            .with_preserve_bn_labels(true)
            .parse(bytes)
            .collect_triples(),
        Lang::Turtle => TurtleParser::new()
            .with_version(version(doc))
            .parse(bytes)
            .collect_triples(),
        _ => return Err("not a triple syntax".to_owned()),
    };
    collected.map_err(|e: sophia_api::source::StreamError<_, _>| e.to_string())
}

fn quads(doc: &Doc) -> Result<Vec<Spog<SimpleTerm<'static>>>, String> {
    let input = with_base_directive(doc);
    let bytes = input.as_slice();
    let collected = match doc.lang {
        Lang::NQuads => NQuadsParser::new()
            .with_version(version(doc))
            .with_preserve_bn_labels(true)
            .parse(bytes)
            .collect_quads(),
        Lang::TriG => TriGParser::new()
            .with_version(version(doc))
            .parse(bytes)
            .collect_quads(),
        _ => return Err("not a quad syntax".to_owned()),
    };
    collected.map_err(|e: sophia_api::source::StreamError<_, _>| e.to_string())
}

impl Implementation for Sophia {
    fn package(&self) -> &'static str {
        "sophia_turtle"
    }

    fn reads(&self, _lang: Lang) -> bool {
        true
    }

    fn writes(&self, _lang: Lang) -> bool {
        true
    }

    fn parse(&self, doc: &Doc) -> Parsed {
        let converted = match doc.lang {
            Lang::NTriples | Lang::Turtle => triples(doc).and_then(|all| {
                all.iter()
                    .map(|spo| quad(spo, None))
                    .collect::<Result<Vec<_>, _>>()
            }),
            Lang::NQuads | Lang::TriG => quads(doc).and_then(|all| {
                all.iter()
                    .map(|(spo, graph)| quad(spo, graph.as_ref()))
                    .collect::<Result<Vec<_>, _>>()
            }),
        };
        match converted {
            Ok(all) => Parsed::Graph(all),
            Err(error) => Parsed::Rejected(error),
        }
    }

    fn rewrite(&self, doc: &Doc) -> Result<Vec<u8>, String> {
        let text = |e: &dyn std::fmt::Display| e.to_string();
        match doc.lang {
            Lang::NTriples => {
                let graph = triples(doc)?;
                let mut out = NTriplesSerializer::new_stringifier_with_config(
                    NTriplesConfig::new().with_canonical(true),
                );
                out.serialize_graph(&graph).map_err(|e| text(&e))?;
                Ok(out.to_string().into_bytes())
            }
            Lang::Turtle => {
                let graph = triples(doc)?;
                let mut out = TurtleSerializer::new_stringifier();
                out.serialize_graph(&graph).map_err(|e| text(&e))?;
                Ok(out.to_string().into_bytes())
            }
            Lang::NQuads => {
                let dataset = quads(doc)?;
                let mut out = NQuadsSerializer::new_stringifier_with_config(
                    NQuadsConfig::new().with_canonical(true),
                );
                out.serialize_dataset(&dataset).map_err(|e| text(&e))?;
                Ok(out.to_string().into_bytes())
            }
            Lang::TriG => {
                let dataset = quads(doc)?;
                let mut out = TriGSerializer::new_stringifier();
                out.serialize_dataset(&dataset).map_err(|e| text(&e))?;
                Ok(out.to_string().into_bytes())
            }
        }
    }
}
