//! The RDF writers fed by owl-rdf-mapping's forward mapping, one triple at
//! a time, each awaited before the next is formed.

use std::convert::Infallible;

use iri_rfc3987::Iri;
use owl_rdf_mapping::{
    CancellationToken, HeaderItem, HeaderItems, Limits, OntologyHeader, TripleSink, emit_axiom,
};
use owl_structural_model::{Annotation, BlankNodeId};
use rdf_structural_model::Triple;
use rdf_turtle_codec::TurtleWriter;
use rdf_xml_codec::Writer as RdfXmlWriter;
use tokio::io::AsyncWrite;

use crate::axiom_text::AxiomText;
use crate::graph::Graph;
use crate::ontology::ParsedOntology;
use crate::write::{Expected, WriteFailure, failure};

/// An RDF writer fed one mapped triple at a time.
pub(crate) enum RdfSink<W: AsyncWrite + Unpin + Send> {
    Xml(Box<RdfXmlWriter<W>>),
    Turtle(Box<TurtleWriter<W>>),
    Finished,
}

/// Forwards each mapped triple to the RDF writer and records its shape.
pub(crate) struct RecordingSink<W: AsyncWrite + Unpin + Send> {
    writer: RdfSink<W>,
    expected: Graph,
}

impl<W: AsyncWrite + Unpin + Send> RecordingSink<W> {
    pub(crate) fn new(writer: RdfSink<W>) -> Self {
        Self {
            writer,
            expected: Graph::default(),
        }
    }

    /// The triples written so far.
    pub(crate) fn into_expected(self) -> Graph {
        self.expected
    }

    pub(crate) async fn finish(&mut self) -> Result<(), WriteFailure> {
        let writer = std::mem::replace(&mut self.writer, RdfSink::Finished);
        match writer {
            RdfSink::Xml(writer) => drop((*writer).finish().await.map_err(failure)?),
            RdfSink::Turtle(writer) => drop((*writer).finish().await.map_err(failure)?),
            RdfSink::Finished => {}
        }
        Ok(())
    }

    /// Forward-map `ontology` (Mapping Table 1) into the writer: the header,
    /// then every axiom under its own blank-node scope. The round trip
    /// expects the same structural ontology back.
    pub(crate) async fn write_ontology(
        mut self,
        ontology: &ParsedOntology,
        mapping_scope: &Iri<String>,
    ) -> Result<Expected, WriteFailure> {
        let anonymous = match ontology.id().ontology_iri() {
            Some(_) => None,
            None => Some(
                BlankNodeId::try_new(mapping_scope.clone(), "ontology".to_owned())
                    .map_err(failure)?,
            ),
        };
        let header = OntologyHeader::try_new(&ontology.id(), anonymous).map_err(failure)?;
        let limits = Limits::default();
        let cancel = CancellationToken::default();
        let header_scope =
            Iri::parse_owned(format!("{}/header", mapping_scope.as_str())).map_err(failure)?;
        let mut items = OntologyHeaderItems::of(ontology);
        header
            .emit(&mut items, header_scope, &limits, &cancel, &mut self)
            .await
            .map_err(failure)?;
        for (ordinal, axiom) in ontology.axioms().iter().enumerate() {
            let scope = Iri::parse_owned(format!("{}/axiom/{ordinal}", mapping_scope.as_str()))
                .map_err(failure)?;
            emit_axiom(axiom, scope, &limits, &cancel, &mut self)
                .await
                .map_err(|error| WriteFailure::new(format!("{error:?} on {}", AxiomText(axiom))))?;
        }
        self.finish().await?;
        Ok(Expected::Ontology(Box::new(ontology.clone())))
    }
}

impl<W: AsyncWrite + Unpin + Send> TripleSink for RecordingSink<W> {
    type Error = WriteFailure;

    async fn emit(&mut self, triple: Triple) -> Result<(), Self::Error> {
        match &mut self.writer {
            RdfSink::Xml(writer) => writer.write(&triple).await.map_err(failure)?,
            RdfSink::Turtle(writer) => writer.write_triple(&triple).await.map_err(failure)?,
            RdfSink::Finished => {
                return Err(WriteFailure::new("writer already finished".to_owned()));
            }
        }
        self.expected.insert(triple);
        Ok(())
    }
}

/// The imports, then the annotations, of one ontology header.
struct OntologyHeaderItems<'a> {
    imports: std::slice::Iter<'a, Iri<String>>,
    annotations: std::slice::Iter<'a, Annotation>,
}

impl<'a> OntologyHeaderItems<'a> {
    fn of(ontology: &'a ParsedOntology) -> Self {
        Self {
            imports: ontology.imports().iter(),
            annotations: ontology.annotations().iter(),
        }
    }
}

impl HeaderItems for OntologyHeaderItems<'_> {
    type Error = Infallible;

    async fn next(&mut self) -> Result<Option<HeaderItem>, Self::Error> {
        if let Some(import) = self.imports.next() {
            return Ok(Some(HeaderItem::Import(import.clone())));
        }
        Ok(self
            .annotations
            .next()
            .map(|annotation| HeaderItem::Annotation(annotation.clone())))
    }
}
