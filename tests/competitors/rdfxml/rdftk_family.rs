//! `rdftk_io`, the RDF toolkit's RDF/XML reader.

use objio::ObjectReader as _;
use oxrdf::{BlankNode, Graph, Literal, NamedNode, NamedOrBlankNode, Term, Triple};
use rdftk_io::xml::XmlReader;

use super::implementation::{Implementation, Refusal};
use super::suite::Edition;

/// `rdftk_io` (reader only: its reader has no base-IRI setting).
pub struct RdftkIo;

impl RdftkIo {
    fn refuse(reason: impl std::fmt::Display) -> Refusal {
        Refusal::Unsupported(reason.to_string())
    }
}

impl Implementation for RdftkIo {
    fn package(&self) -> &'static str {
        "rdftk_io"
    }

    fn no_writer(&self) -> Option<&'static str> {
        Some("not run: the writer takes the toolkit's own graph model, which is not built here")
    }

    fn read(&self, xml: &[u8], _base: &str, _edition: Edition) -> Result<Graph, Refusal> {
        let mut input = xml;
        let read = XmlReader::default()
            .read(&mut input)
            .map_err(|error| Refusal::Syntax(error.to_string()))?;
        let mut graph = Graph::new();
        for statement in read.statements() {
            let subject = if let Some(blank) = statement.subject().as_blank() {
                NamedOrBlankNode::BlankNode(
                    BlankNode::new(blank.to_string()).map_err(Self::refuse)?,
                )
            } else if let Some(iri) = statement.subject().as_resource() {
                NamedOrBlankNode::NamedNode(NamedNode::new(iri.to_string()).map_err(Self::refuse)?)
            } else {
                return Err(Self::refuse("statement subject"));
            };
            let predicate =
                NamedNode::new(statement.predicate().to_string()).map_err(Self::refuse)?;
            let object = statement.object();
            let object = if let Some(blank) = object.as_blank() {
                Term::BlankNode(BlankNode::new(blank.to_string()).map_err(Self::refuse)?)
            } else if let Some(iri) = object.as_resource() {
                Term::NamedNode(NamedNode::new(iri.to_string()).map_err(Self::refuse)?)
            } else if let Some(literal) = object.as_literal() {
                let lexical = literal.lexical_form();
                Term::Literal(match (literal.data_type(), literal.language()) {
                    (_, Some(language)) => {
                        Literal::new_language_tagged_literal(lexical, language.to_string())
                            .map_err(Self::refuse)?
                    }
                    (Some(datatype), None) => Literal::new_typed_literal(
                        lexical,
                        NamedNode::new(datatype.as_iri().to_string()).map_err(Self::refuse)?,
                    ),
                    (None, None) => Literal::new_simple_literal(lexical),
                })
            } else {
                return Err(Self::refuse("collection or statement object"));
            };
            graph.insert(&Triple::new(subject, predicate, object));
        }
        Ok(graph)
    }
}
