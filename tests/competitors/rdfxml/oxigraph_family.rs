//! The `oxrdfxml` code line: `oxrdfxml` itself, its `sophia_xml` wrapper,
//! its `rdf-reader-rdfxml` wrapper and the `oxixml-rdfxml` rewrite.

use std::convert::Infallible;
use std::io::Cursor;
use std::pin::pin;
use std::str::FromStr;

use futures_util::StreamExt as _;
use oxrdf::Graph;
use sophia_api::parser::TripleParser as _;
use sophia_api::prelude::Stringifier as _;
use sophia_api::serializer::TripleSerializer as _;
use sophia_api::source::TripleSource as _;

use super::implementation::{Collector, Implementation, Refusal};
use super::suite::Edition;

fn io_refusal(error: &impl std::fmt::Display) -> Refusal {
    Refusal::Unsupported(error.to_string())
}

/// `oxrdfxml`, the parser Oxigraph uses.
pub struct OxRdfXml;

impl Implementation for OxRdfXml {
    fn package(&self) -> &'static str {
        "oxrdfxml"
    }

    fn read(&self, xml: &[u8], base: &str, _edition: Edition) -> Result<Graph, Refusal> {
        let parser = oxrdfxml::RdfXmlParser::new()
            .with_base_iri(base)
            .map_err(|e| io_refusal(&e))?;
        let mut graph = Graph::new();
        for triple in parser.for_slice(xml) {
            match triple {
                Ok(triple) => {
                    graph.insert(&triple);
                }
                Err(error) => return Err(Refusal::Syntax(error.to_string())),
            }
        }
        Ok(graph)
    }

    fn write(&self, graph: &Graph) -> Result<Vec<u8>, String> {
        let mut writer = oxrdfxml::RdfXmlSerializer::new().for_writer(Vec::new());
        for triple in graph {
            writer.serialize_triple(triple).map_err(|e| e.to_string())?;
        }
        writer.finish().map_err(|e| e.to_string())
    }
}

/// `sophia_xml`: a Sophia adapter around `oxrdfxml`.
pub struct SophiaXml;

impl Implementation for SophiaXml {
    fn package(&self) -> &'static str {
        "sophia_xml"
    }

    fn read(&self, xml: &[u8], base: &str, _edition: Edition) -> Result<Graph, Refusal> {
        let base = sophia_iri::Iri::new(base.to_owned()).map_err(|e| io_refusal(&e))?;
        let parser = sophia_xml::parser::RdfXmlParser { base: Some(base) };
        let mut graph = Graph::new();
        parser
            .parse(xml)
            .for_each_triple(|triple| {
                graph.insert(&**triple);
            })
            .map_err(|error| match error {
                oxrdfxml::RdfXmlParseError::Syntax(syntax) => Refusal::Syntax(syntax.to_string()),
                other => Refusal::Unsupported(other.to_string()),
            })?;
        Ok(graph)
    }

    fn write(&self, graph: &Graph) -> Result<Vec<u8>, String> {
        let triples: Vec<oxrdf::Triple> = graph.iter().map(|triple| triple.into_owned()).collect();
        let mut serializer = sophia_xml::serializer::RdfXmlSerializer::new_stringifier();
        serializer
            .serialize_triples(
                triples
                    .iter()
                    .map(|t| Ok::<_, Infallible>(sophia_xml::model::Trusted(t))),
            )
            .map_err(|e| e.to_string())?;
        Ok(serializer.as_utf8().to_vec())
    }
}

/// `rdf-reader-rdfxml`: a stream wrapper around `oxrdfxml` that offers no base IRI.
pub struct RdfReaderRdfXml;

impl RdfReaderRdfXml {
    fn triple(statement: &rdf_reader_rdfxml::RdfxmlTriple) -> Result<oxrdf::Triple, Refusal> {
        use rdf_model::Statement as _;
        let subject = match statement.subject().clone().into_inner() {
            oxrdf::Term::NamedNode(node) => oxrdf::NamedOrBlankNode::NamedNode(node),
            oxrdf::Term::BlankNode(node) => oxrdf::NamedOrBlankNode::BlankNode(node),
            _ => return Err(Refusal::Unsupported("subject is not a resource".to_owned())),
        };
        let oxrdf::Term::NamedNode(predicate) = statement.predicate().clone().into_inner() else {
            return Err(Refusal::Unsupported("predicate is not an IRI".to_owned()));
        };
        Ok(oxrdf::Triple::new(
            subject,
            predicate,
            statement.object().clone().into_inner(),
        ))
    }
}

impl Implementation for RdfReaderRdfXml {
    fn package(&self) -> &'static str {
        "rdf-reader-rdfxml"
    }

    fn no_writer(&self) -> Option<&'static str> {
        Some("the crate only reads (its writer sibling re-exports oxrdfxml)")
    }

    fn read(&self, xml: &[u8], _base: &str, _edition: Edition) -> Result<Graph, Refusal> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .map_err(|e| io_refusal(&e))?;
        let owned = xml.to_vec();
        runtime.block_on(async move {
            let mut stream =
                pin!(rdf_reader_rdfxml::RdfxmlReader::from(Cursor::new(owned)).into_stream());
            let mut graph = Graph::new();
            while let Some(item) = stream.next().await {
                match item {
                    Ok(statement) => graph.insert(&Self::triple(&statement)?),
                    Err(oxrdfxml::RdfXmlParseError::Syntax(error)) => {
                        return Err(Refusal::Syntax(error.to_string()));
                    }
                    Err(error) => return Err(io_refusal(&error)),
                };
            }
            Ok(graph)
        })
    }
}

/// `oxixml-rdfxml`, the Oxigraph parser rewritten on the `oxixml` XML stack.
pub struct OxixmlRdfXml;

impl OxixmlRdfXml {
    fn model_triple(triple: &oxrdf::Triple) -> Result<oxixml_model::Triple, String> {
        let subject =
            oxixml_model::Term::from_str(&triple.subject.to_string()).map_err(|e| e.to_string())?;
        let subject =
            oxixml_model::NamedOrBlankNode::try_from(subject).map_err(|_| "subject".to_owned())?;
        let predicate = oxixml_model::NamedNode::from_str(&triple.predicate.to_string())
            .map_err(|e| e.to_string())?;
        let object =
            oxixml_model::Term::from_str(&triple.object.to_string()).map_err(|e| e.to_string())?;
        Ok(oxixml_model::Triple::new(subject, predicate, object))
    }
}

impl Implementation for OxixmlRdfXml {
    fn package(&self) -> &'static str {
        "oxixml-rdfxml"
    }

    fn read(&self, xml: &[u8], base: &str, _edition: Edition) -> Result<Graph, Refusal> {
        let parser = oxixml_rdfxml::RdfXmlParser::new()
            .with_base_iri(base)
            .map_err(|e| io_refusal(&e))?;
        let mut collected = Collector::new();
        for triple in parser.for_slice(xml) {
            match triple {
                Ok(triple) => collected.push(&triple),
                Err(error) => return Err(Refusal::Syntax(error.to_string())),
            }
        }
        collected.finish()
    }

    fn write(&self, graph: &Graph) -> Result<Vec<u8>, String> {
        let mut writer = oxixml_rdfxml::RdfXmlSerializer::new().for_writer(Vec::new());
        for triple in graph {
            let triple = Self::model_triple(&triple.into_owned())?;
            writer
                .serialize_triple(&triple)
                .map_err(|e| e.to_string())?;
        }
        writer.finish().map_err(|e| e.to_string())
    }
}
