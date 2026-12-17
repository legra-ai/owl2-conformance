//! Writers for every syntax. A round trip runs the writer and the reader
//! concurrently over a bounded in-memory pipe, so the writer awaits the
//! reader's consumption (real back-pressure, no intermediate document).

use std::num::NonZeroUsize;

use iri_rfc3987::Iri;
use owl_functional_codec::{Event, FunctionalWriter, WriteLimits as FunctionalWriteLimits};
use owl_manchester_codec::{DocumentEvent, ManchesterWriter, RenderLimits};
use owl_rdf_mapping::{
    CancellationToken, Limits as MappingLimits, TripleSink, emit_axiom, map_ontology_header,
};
use owl_structural_model::BlankNodeId;
use owl_xml_codec::{OntologyEvent, OwlXmlWriter, WriteLimits as OwlXmlWriteLimits};
use rdf_structural_model::Triple;
use rdf_turtle_codec::{RdfVersion, TurtleWriter};
use rdf_xml_codec::Writer as RdfXmlWriter;
use tokio::io::{AsyncWrite, AsyncWriteExt, DuplexStream, duplex};

use crate::graph::Graph;
use crate::ontology::ParsedOntology;
use crate::read::{DocumentScope, Parsed, PropertyRoles, ReadFailure};
use crate::syntax::Syntax;

/// Bytes in flight between a writer and its reader.
const PIPE_BYTES: usize = 8 * 1024;
const EVENT_BYTES: NonZeroUsize = NonZeroUsize::new(1024 * 1024).unwrap();
const PREFIXES: usize = 1024;

/// A writer failure, rendered for the report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WriteFailure(pub(crate) String);

fn failure(error: impl std::fmt::Debug) -> WriteFailure {
    WriteFailure(format!("{error:?}"))
}

/// What the writer under test was asked to reproduce.
#[derive(Debug)]
pub(crate) enum Expected {
    Ontology(Box<ParsedOntology>),
    Graph(Graph),
}

/// The outcome of writing an ontology and reading it back.
#[derive(Debug)]
pub(crate) enum RoundTrip {
    Written {
        expected: Box<Expected>,
        actual: Box<Parsed>,
    },
    WriteFailed(WriteFailure),
    ReadFailed(ReadFailure),
}

impl Syntax {
    /// Write `ontology` in this syntax and read it back concurrently.
    pub(crate) async fn round_trip(
        self,
        ontology: &ParsedOntology,
        scope: &DocumentScope,
        mapping_scope: &Iri<String>,
    ) -> RoundTrip {
        let (sink, source) = duplex(PIPE_BYTES);
        let roles = PropertyRoles::of(ontology);
        let write = self.write(ontology, sink, mapping_scope);
        let read = self.read(source, scope, &roles);
        let (written, read) = tokio::join!(write, read);
        match (written, read) {
            (Err(error), _) => RoundTrip::WriteFailed(error),
            (Ok(_), Err(error)) => RoundTrip::ReadFailed(error),
            (Ok(expected), Ok(actual)) => RoundTrip::Written {
                expected: Box::new(expected),
                actual: Box::new(actual),
            },
        }
    }

    /// Write the triples of `graph` in this RDF syntax and read them back.
    /// The graph's blank nodes carry the scope its reader allocated.
    pub(crate) async fn graph_round_trip(self, graph: &Graph, scope: &DocumentScope) -> RoundTrip {
        let blank_scope = scope.blank_scope().clone();
        let (mut sink, source) = duplex(PIPE_BYTES);
        // The writer owns its end of the pipe, so a write failure closes it
        // and the reader observes EOF instead of waiting forever.
        let write = async move {
            let expected = {
                let writer = match self {
                    Self::Turtle => RdfSink::Turtle(Box::new(TurtleWriter::new(
                        &mut sink,
                        blank_scope,
                        RdfVersion::V11,
                        EVENT_BYTES,
                    ))),
                    _ => RdfSink::Xml(Box::new(RdfXmlWriter::new(&mut sink, EVENT_BYTES))),
                };
                let mut recording = RecordingSink {
                    writer,
                    expected: Graph::default(),
                };
                for triple in graph.triples() {
                    recording.emit(triple.clone()).await?;
                }
                recording.finish().await?;
                recording.expected
            };
            sink.shutdown().await.map_err(failure)?;
            Ok::<_, WriteFailure>(Expected::Graph(expected))
        };
        let roles = PropertyRoles::default();
        let read = self.read(source, scope, &roles);
        let (written, read) = tokio::join!(write, read);
        match (written, read) {
            (Err(error), _) => RoundTrip::WriteFailed(error),
            (Ok(_), Err(error)) => RoundTrip::ReadFailed(error),
            (Ok(expected), Ok(actual)) => RoundTrip::Written {
                expected: Box::new(expected),
                actual: Box::new(actual),
            },
        }
    }

    /// Write `ontology` in this syntax into `sink`, then close it.
    pub(crate) async fn write_to(
        self,
        ontology: &ParsedOntology,
        sink: DuplexStream,
        mapping_scope: &Iri<String>,
    ) -> Result<(), WriteFailure> {
        self.write(ontology, sink, mapping_scope).await.map(drop)
    }

    async fn write(
        self,
        ontology: &ParsedOntology,
        mut sink: DuplexStream,
        mapping_scope: &Iri<String>,
    ) -> Result<Expected, WriteFailure> {
        let expected = match self {
            Self::Functional => write_functional(ontology, &mut sink).await,
            Self::OwlXml => write_owl_xml(ontology, &mut sink).await,
            Self::Manchester => write_manchester(ontology, &mut sink).await,
            Self::RdfXml => {
                let writer = RdfXmlWriter::new(&mut sink, EVENT_BYTES);
                write_graph(ontology, RdfSink::Xml(Box::new(writer)), mapping_scope).await
            }
            Self::Turtle => {
                let writer = TurtleWriter::new(
                    &mut sink,
                    mapping_scope.clone(),
                    RdfVersion::V11,
                    EVENT_BYTES,
                );
                write_graph(ontology, RdfSink::Turtle(Box::new(writer)), mapping_scope).await
            }
        }?;
        sink.shutdown().await.map_err(failure)?;
        Ok(expected)
    }
}

async fn write_functional<W: AsyncWrite + Unpin>(
    ontology: &ParsedOntology,
    sink: W,
) -> Result<Expected, WriteFailure> {
    let limits = FunctionalWriteLimits {
        event_bytes: EVENT_BYTES,
        prefixes: PREFIXES,
    };
    let mut writer = FunctionalWriter::new(sink, limits);
    writer
        .write_event(&Event::Ontology(ontology.id()))
        .await
        .map_err(failure)?;
    for import in ontology.imports() {
        writer
            .write_event(&Event::Import(import.clone()))
            .await
            .map_err(failure)?;
    }
    for annotation in ontology.annotations() {
        let event = Event::OntologyAnnotation(Box::new(annotation.clone()));
        writer.write_event(&event).await.map_err(failure)?;
    }
    for axiom in ontology.axioms() {
        let event = Event::Axiom(Box::new(axiom.clone()));
        writer.write_event(&event).await.map_err(failure)?;
    }
    writer.write_event(&Event::End).await.map_err(failure)?;
    Ok(Expected::Ontology(Box::new(ontology.clone())))
}

async fn write_owl_xml<W: AsyncWrite + Unpin>(
    ontology: &ParsedOntology,
    sink: W,
) -> Result<Expected, WriteFailure> {
    let limits = OwlXmlWriteLimits {
        event_bytes: EVENT_BYTES,
        prefixes: PREFIXES,
    };
    let mut writer = OwlXmlWriter::new(sink, limits);
    let header = OntologyEvent::Ontology(ontology.id());
    writer.write_event(&header).await.map_err(failure)?;
    for import in ontology.imports() {
        let event = OntologyEvent::Import(import.clone());
        writer.write_event(&event).await.map_err(failure)?;
    }
    for annotation in ontology.annotations() {
        let event = OntologyEvent::OntologyAnnotation(Box::new(annotation.clone()));
        writer.write_event(&event).await.map_err(failure)?;
    }
    for axiom in ontology.axioms() {
        let event = OntologyEvent::Axiom(Box::new(axiom.clone()));
        writer.write_event(&event).await.map_err(failure)?;
    }
    writer.finish().await.map_err(failure)?;
    Ok(Expected::Ontology(Box::new(ontology.clone())))
}

async fn write_manchester<W: AsyncWrite + Unpin>(
    ontology: &ParsedOntology,
    sink: W,
) -> Result<Expected, WriteFailure> {
    let limits = RenderLimits {
        output_bytes: EVENT_BYTES,
        iri_bytes: EVENT_BYTES,
        depth: 32,
    };
    let mut writer = ManchesterWriter::new(sink, limits).map_err(failure)?;
    let header = DocumentEvent::Ontology(ontology.id());
    writer.write_event(&header).await.map_err(failure)?;
    for import in ontology.imports() {
        let event = DocumentEvent::Import(import.clone());
        writer.write_event(&event).await.map_err(failure)?;
    }
    for annotation in ontology.annotations() {
        let event = DocumentEvent::OntologyAnnotation(Box::new(annotation.clone()));
        writer.write_event(&event).await.map_err(failure)?;
    }
    for axiom in ontology.axioms() {
        let event = DocumentEvent::Axiom(Box::new(axiom.clone()));
        writer.write_event(&event).await.map_err(failure)?;
    }
    writer
        .write_event(&DocumentEvent::End)
        .await
        .map_err(failure)?;
    Ok(Expected::Ontology(Box::new(ontology.clone())))
}

/// An RDF writer fed one mapped triple at a time.
enum RdfSink<W: AsyncWrite + Unpin> {
    Xml(Box<RdfXmlWriter<W>>),
    Turtle(Box<TurtleWriter<W>>),
    Finished,
}

/// Forwards each mapped triple to the RDF writer and records its shape.
struct RecordingSink<W: AsyncWrite + Unpin> {
    writer: RdfSink<W>,
    expected: Graph,
}

impl<W: AsyncWrite + Unpin> RecordingSink<W> {
    async fn finish(&mut self) -> Result<(), WriteFailure> {
        let writer = std::mem::replace(&mut self.writer, RdfSink::Finished);
        match writer {
            RdfSink::Xml(writer) => drop((*writer).finish().await.map_err(failure)?),
            RdfSink::Turtle(writer) => drop((*writer).finish().await.map_err(failure)?),
            RdfSink::Finished => {}
        }
        Ok(())
    }
}

impl<W: AsyncWrite + Unpin> TripleSink for RecordingSink<W> {
    type Error = WriteFailure;

    async fn emit(&mut self, triple: Triple) -> Result<(), Self::Error> {
        match &mut self.writer {
            RdfSink::Xml(writer) => writer.write(&triple).await.map_err(failure)?,
            RdfSink::Turtle(writer) => writer.write_triple(&triple).await.map_err(failure)?,
            RdfSink::Finished => return Err(WriteFailure("writer already finished".to_owned())),
        }
        self.expected.insert(triple);
        Ok(())
    }
}

async fn write_graph<W: AsyncWrite + Unpin>(
    ontology: &ParsedOntology,
    writer: RdfSink<W>,
    mapping_scope: &Iri<String>,
) -> Result<Expected, WriteFailure> {
    let mut sink = RecordingSink {
        writer,
        expected: Graph::default(),
    };
    let anonymous =
        BlankNodeId::try_new(mapping_scope.clone(), "ontology".to_owned()).map_err(failure)?;
    let header = map_ontology_header(
        &ontology.id(),
        Some(&anonymous),
        ontology.imports().iter().cloned(),
    )
    .map_err(failure)?;
    for triple in header {
        sink.emit(triple).await?;
    }
    let limits = MappingLimits::default();
    let cancel = CancellationToken::default();
    for (ordinal, axiom) in ontology.axioms().iter().enumerate() {
        let scope = Iri::parse_owned(format!("{}/axiom/{ordinal}", mapping_scope.as_str()))
            .map_err(failure)?;
        emit_axiom(axiom, scope, &limits, &cancel, &mut sink)
            .await
            .map_err(failure)?;
    }
    sink.finish().await?;
    Ok(Expected::Graph(sink.expected))
}
