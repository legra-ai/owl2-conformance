//! `rio_xml`, the RDF/XML parser and formatter of the Rio library.

use oxrdf::Graph;
use oxrdf::vocab::xsd;
use rio_api::formatter::TriplesFormatter as _;
use rio_api::model::{BlankNode, Literal, NamedNode, Subject, Term, Triple};
use rio_api::parser::TriplesParser as _;

use super::implementation::{Collector, Implementation, Refusal};
use super::suite::Edition;

/// `rio_xml`.
pub struct RioXml;

impl RioXml {
    fn view(triple: &oxrdf::Triple) -> Result<Triple<'_>, String> {
        let subject: Subject<'_> = match &triple.subject {
            oxrdf::NamedOrBlankNode::NamedNode(node) => NamedNode { iri: node.as_str() }.into(),
            oxrdf::NamedOrBlankNode::BlankNode(node) => BlankNode { id: node.as_str() }.into(),
        };
        let object: Term<'_> = match &triple.object {
            oxrdf::Term::NamedNode(node) => NamedNode { iri: node.as_str() }.into(),
            oxrdf::Term::BlankNode(node) => BlankNode { id: node.as_str() }.into(),
            oxrdf::Term::Literal(literal) => Self::literal(literal).into(),
            oxrdf::Term::Triple(_) => return Err("rio_api has no triple terms".to_owned()),
        };
        Ok(Triple {
            subject,
            predicate: NamedNode {
                iri: triple.predicate.as_str(),
            },
            object,
        })
    }

    fn literal(literal: &oxrdf::Literal) -> Literal<'_> {
        let value = literal.value();
        if let Some(language) = literal.language() {
            Literal::LanguageTaggedString { value, language }
        } else if literal.datatype() == xsd::STRING {
            Literal::Simple { value }
        } else {
            Literal::Typed {
                value,
                datatype: NamedNode {
                    iri: literal.datatype().as_str(),
                },
            }
        }
    }
}

impl Implementation for RioXml {
    fn package(&self) -> &'static str {
        "rio_xml"
    }

    fn read(&self, xml: &[u8], base: &str, _edition: Edition) -> Result<Graph, Refusal> {
        let base = oxiri02::Iri::parse(base.to_owned())
            .map_err(|e| Refusal::Unsupported(e.to_string()))?;
        let mut parser = rio_xml::RdfXmlParser::new(xml, Some(base));
        let mut collected = Collector::new();
        parser
            .parse_all(&mut |triple| {
                collected.push(&triple);
                Ok::<_, rio_xml::RdfXmlError>(())
            })
            .map_err(|error| Refusal::Syntax(error.to_string()))?;
        collected.finish()
    }

    fn write(&self, graph: &Graph) -> Result<Vec<u8>, String> {
        let mut formatter = rio_xml::RdfXmlFormatter::new(Vec::new()).map_err(|e| e.to_string())?;
        for triple in graph {
            let triple = triple.into_owned();
            formatter
                .format(&Self::view(&triple)?)
                .map_err(|e| e.to_string())?;
        }
        formatter.finish().map_err(|e| e.to_string())
    }
}
