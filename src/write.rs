//! Writers for every syntax. A round trip runs the writer and the reader
//! concurrently over a bounded in-memory pipe, so the writer awaits the
//! reader's consumption (real back-pressure, no intermediate document).

use std::num::NonZeroUsize;

use iri_rfc3987::Iri;
use owl_functional_codec::{Event, FunctionalWriter, WriteLimits as FunctionalWriteLimits};
use owl_json_codec::DocumentForm;
use owl_manchester_codec::{DocumentEvent, ManchesterWriter, RenderLimits};
use owl_rdf_mapping::TripleSink;
use owl_xml_codec::{OntologyEvent, OwlXmlWriter, WriteLimits as OwlXmlWriteLimits};
use rdf_turtle_codec::{RdfVersion, TurtleWriter};
use rdf_xml_codec::Writer as RdfXmlWriter;
use tokio::io::{AsyncWrite, AsyncWriteExt, DuplexStream, duplex};

use crate::axiom_text::AxiomText;
use crate::erratum::Erratum;
use crate::graph::Graph;
use crate::imports::ImportedDeclarations;
use crate::mapping::MappingFailure;
use crate::ontology::ParsedOntology;
use crate::owl_json::OwlJson;
use crate::rdf_write::{RdfSink, RecordingSink};
use crate::read::{DocumentScope, Parsed, PropertyRoles, ReadFailure};
use crate::syntax::Syntax;

/// Bytes in flight between a writer and its reader.
const PIPE_BYTES: usize = 8 * 1024;
pub(crate) const EVENT_BYTES: NonZeroUsize = NonZeroUsize::new(1024 * 1024).unwrap();
const PREFIXES: usize = 1024;

/// A writer failure, rendered for the report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WriteFailure {
    message: String,
    /// The documented limit of the target syntax that the input hit.
    limit: Option<Erratum>,
}

impl WriteFailure {
    pub(crate) fn new(message: String) -> Self {
        Self {
            message,
            limit: None,
        }
    }

    /// A failure explained by a documented limit of the target syntax.
    pub(crate) fn at_limit(message: String, limit: Erratum) -> Self {
        Self {
            message,
            limit: Some(limit),
        }
    }

    /// Whether the writer failed only because its reader stopped reading:
    /// the reader's failure is then the cause.
    pub(crate) fn is_closed_pipe(&self) -> bool {
        self.message.contains("BrokenPipe")
    }

    pub(crate) fn message(&self) -> &str {
        &self.message
    }

    pub(crate) const fn limit(&self) -> Option<Erratum> {
        self.limit
    }
}

pub(crate) fn failure(error: impl std::fmt::Debug) -> WriteFailure {
    WriteFailure::new(format!("{error:?}"))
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
    /// The RDF writer's output did not map back to an ontology.
    MappingFailed(MappingFailure),
}

impl Syntax {
    /// Write `ontology` in this syntax and read it back concurrently.
    pub(crate) async fn round_trip(
        self,
        ontology: &ParsedOntology,
        scope: &DocumentScope,
        mapping_scope: &Iri<String>,
        declarations: &ImportedDeclarations,
    ) -> RoundTrip {
        let (sink, source) = duplex(PIPE_BYTES);
        let roles = PropertyRoles::of_closure(ontology, declarations.axioms());
        let write = self.write(ontology, sink, scope.blank_scope(), mapping_scope);
        let read = self.read(source, scope, &roles);
        let (written, read) = tokio::join!(write, read);
        let (expected, actual) = match (written, read) {
            (Err(error), Err(read)) if error.is_closed_pipe() => {
                return RoundTrip::ReadFailed(read);
            }
            (Err(error), _) => return RoundTrip::WriteFailed(error),
            (Ok(_), Err(error)) => return RoundTrip::ReadFailed(error),
            (Ok(expected), Ok(actual)) => (expected, actual),
        };
        let actual = match actual {
            Parsed::Graph(graph) => match graph.to_ontology_with(declarations).await {
                Ok(ontology) => Parsed::Ontology(Box::new(ontology)),
                Err(failure) => return RoundTrip::MappingFailed(failure),
            },
            ontology @ Parsed::Ontology(_) => ontology,
        };
        RoundTrip::Written {
            expected: Box::new(expected),
            actual: Box::new(actual),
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
                let mut recording = RecordingSink::new(writer);
                for triple in graph.triples() {
                    recording.emit(triple.clone()).await?;
                }
                recording.finish().await?;
                recording.into_expected()
            };
            sink.shutdown().await.map_err(failure)?;
            Ok::<_, WriteFailure>(Expected::Graph(expected))
        };
        let roles = PropertyRoles::default();
        let read = self.read(source, scope, &roles);
        let (written, read) = tokio::join!(write, read);
        match (written, read) {
            (Err(error), Err(read)) if error.is_closed_pipe() => RoundTrip::ReadFailed(read),
            (Err(error), _) => RoundTrip::WriteFailed(error),
            (Ok(_), Err(error)) => RoundTrip::ReadFailed(error),
            (Ok(expected), Ok(actual)) => RoundTrip::Written {
                expected: Box::new(expected),
                actual: Box::new(actual),
            },
        }
    }

    /// Write `ontology` in this syntax into `sink`, then close it.
    #[cfg(feature = "bench")]
    pub(crate) async fn write_to(
        self,
        ontology: &ParsedOntology,
        sink: DuplexStream,
        mapping_scope: &Iri<String>,
    ) -> Result<(), WriteFailure> {
        self.write(ontology, sink, mapping_scope, mapping_scope)
            .await
            .map(drop)
    }

    /// `blank_scope` is the scope of the ontology's anonymous individuals.
    async fn write(
        self,
        ontology: &ParsedOntology,
        mut sink: DuplexStream,
        blank_scope: &Iri<String>,
        mapping_scope: &Iri<String>,
    ) -> Result<Expected, WriteFailure> {
        let expected = match self {
            Self::Functional => write_functional(ontology, &mut sink).await,
            Self::OwlXml => write_owl_xml(ontology, &mut sink).await,
            Self::Manchester => write_manchester(ontology, &mut sink, blank_scope).await,
            Self::OwlJsonLines => {
                OwlJson(DocumentForm::Lines)
                    .write(ontology, &mut sink)
                    .await
            }
            Self::OwlJsonPretty => {
                OwlJson(DocumentForm::Pretty)
                    .write(ontology, &mut sink)
                    .await
            }
            Self::RdfXml => {
                let writer = RdfXmlWriter::new(&mut sink, EVENT_BYTES);
                RecordingSink::new(RdfSink::Xml(Box::new(writer)))
                    .write_ontology(ontology, mapping_scope)
                    .await
            }
            Self::Turtle => {
                let writer = TurtleWriter::new(
                    &mut sink,
                    mapping_scope.clone(),
                    RdfVersion::V11,
                    EVENT_BYTES,
                );
                RecordingSink::new(RdfSink::Turtle(Box::new(writer)))
                    .write_ontology(ontology, mapping_scope)
                    .await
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
    blank_scope: &Iri<String>,
) -> Result<Expected, WriteFailure> {
    let limits = RenderLimits {
        output_bytes: EVENT_BYTES,
        iri_bytes: EVENT_BYTES,
        depth: 32,
    };
    let mut writer = ManchesterWriter::new(sink, limits)
        .map_err(failure)?
        .with_blank_scope(blank_scope.clone());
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
    for axiom in ontology.frame_order() {
        let event = DocumentEvent::Axiom(Box::new(axiom.clone()));
        writer.write_event(&event).await.map_err(|error| {
            let message = format!("{error:?} on {}", AxiomText(axiom));
            match Erratum::manchester_limit(&error, axiom, ontology) {
                Some(limit) => WriteFailure::at_limit(message, limit),
                None => WriteFailure::new(message),
            }
        })?;
    }
    writer
        .write_event(&DocumentEvent::End)
        .await
        .map_err(failure)?;
    Ok(Expected::Ontology(Box::new(ontology.clone())))
}
