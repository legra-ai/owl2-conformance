//! Throughput comparison with horned-owl on the same W3C corpus.
//!
//! Each run measures one engine on one syntax in its own process, so the
//! caller can take the peak resident set size per engine with
//! `/usr/bin/time -l` (macOS) or `/usr/bin/time -v` (Linux).

use std::fmt;
use std::io::Cursor;
use std::time::{Duration, Instant};

use horned_owl::io::{ParserConfiguration, RDFParserConfiguration};
use horned_owl::model::{RcAnnotatedComponent, RcStr};
use horned_owl::ontology::set::SetOntology;
use iri_rfc3987::Iri;
use tokio::io::duplex;

use crate::cli::{BenchEngine, BenchRun, BenchSyntax};
use crate::corpus::ManifestSource;
use crate::error::HarnessError;
use crate::manifest::Manifest;
use crate::read::{DocumentScope, Parsed, PropertyRoles};
use crate::syntax::Syntax;

impl BenchRun {
    /// Measure this run over the built-in test cases and print the result.
    pub(crate) async fn measure(self) -> Result<(), HarnessError> {
        let syntax = match self.syntax {
            BenchSyntax::Functional => Syntax::Functional,
            BenchSyntax::OwlXml => Syntax::OwlXml,
            BenchSyntax::RdfXml => Syntax::RdfXml,
        };
        let manifest = Manifest::load(&ManifestSource::Embedded).await?;
        let corpus = BenchCorpus::load(&manifest, syntax).await?;
        let measurement = corpus.measure(self.engine, self.iterations).await?;
        println!("{:?} {syntax} {measurement}", self.engine);
        Ok(())
    }
}

/// The documents of one syntax, as read from the manifest or derived from it.
struct BenchCorpus {
    syntax: Syntax,
    documents: Vec<String>, // bounded: the fixed W3C corpus
}

impl BenchCorpus {
    /// Functional and RDF/XML documents come from the manifest. OWL/XML
    /// documents are written by owl-xml-codec from the parsed Functional ones.
    async fn load(manifest: &Manifest, syntax: Syntax) -> Result<Self, HarnessError> {
        let source = match syntax {
            Syntax::OwlXml => Syntax::Functional,
            other => other,
        };
        let mut documents = Vec::new();
        for case in manifest.approved() {
            for (_, rendering, text) in case.renderings() {
                if rendering != source {
                    continue;
                }
                if syntax == source {
                    documents.push(text.to_owned());
                } else if let Some(xml) = owl_xml_of(text).await? {
                    documents.push(xml);
                }
            }
        }
        let mut corpus = Self { syntax, documents };
        corpus.retain_common().await?;
        Ok(corpus)
    }

    /// Keep the documents that both engines accept, so neither is timed on
    /// cheap early rejections.
    async fn retain_common(&mut self) -> Result<(), HarnessError> {
        let scope = bench_scope()?;
        let roles = PropertyRoles::default();
        let mut kept = Vec::with_capacity(self.documents.len());
        for text in std::mem::take(&mut self.documents) {
            let ours = self.legra(&text, &scope, &roles).await;
            if ours && self.horned(&text) {
                kept.push(text);
            }
        }
        self.documents = kept;
        Ok(())
    }

    fn bytes(&self) -> usize {
        self.documents.iter().map(String::len).sum()
    }

    /// Parse every document `iterations` times; count accepted documents.
    async fn measure(
        &self,
        engine: BenchEngine,
        iterations: usize,
    ) -> Result<Measurement, HarnessError> {
        let scope = bench_scope()?;
        let roles = PropertyRoles::default();
        let start = Instant::now();
        let mut accepted = 0usize;
        for _ in 0..iterations {
            for text in &self.documents {
                let ok = match engine {
                    BenchEngine::Baseline => true,
                    BenchEngine::Legra => self.legra(text, &scope, &roles).await,
                    BenchEngine::HornedOwl => self.horned(text),
                };
                accepted += usize::from(ok);
            }
        }
        Ok(Measurement {
            documents: self.documents.len(),
            accepted: accepted / iterations.max(1),
            bytes: self.bytes().saturating_mul(iterations),
            elapsed: start.elapsed(),
        })
    }

    /// Read one document to OWL; an RDF graph is reverse-mapped as a whole.
    async fn legra(&self, text: &str, scope: &DocumentScope, roles: &PropertyRoles) -> bool {
        match self.syntax.read(text.as_bytes(), scope, roles).await {
            Ok(Parsed::Graph(graph)) => graph.to_ontology().await.is_ok(),
            Ok(Parsed::Ontology(_)) => true,
            Err(_) => false,
        }
    }

    fn horned(&self, text: &str) -> bool {
        let mut input = Cursor::new(text.as_bytes());
        match self.syntax {
            Syntax::Functional => {
                horned_owl::io::ofn::reader::read::<RcStr, _, SetOntology<RcStr>, _>(
                    &mut input,
                    ParserConfiguration::default(),
                )
                .is_ok()
            }
            Syntax::OwlXml => horned_owl::io::owx::reader::read::<RcStr, _, SetOntology<RcStr>, _>(
                &mut input,
                ParserConfiguration::default(),
            )
            .is_ok(),
            Syntax::RdfXml => {
                horned_owl::io::rdf::reader::read::<RcStr, RcAnnotatedComponent, _, _>(
                    &mut input,
                    RDFParserConfiguration::default(),
                )
                .is_ok()
            }
            Syntax::Turtle | Syntax::Manchester | Syntax::OwlJsonLines | Syntax::OwlJsonPretty => {
                false
            }
        }
    }
}

fn bench_scope() -> Result<DocumentScope, HarnessError> {
    Ok(DocumentScope::new(
        Iri::parse_owned("urn:owl2-conformance:bench".to_owned())?,
        Iri::parse_owned("http://example.org/bench".to_owned())?,
    ))
}

/// Write the ontology of one Functional document as OWL/XML, if it parses.
async fn owl_xml_of(text: &str) -> Result<Option<String>, HarnessError> {
    let scope = DocumentScope::new(
        Iri::parse_owned("urn:owl2-conformance:bench-source".to_owned())?,
        Iri::parse_owned("http://example.org/bench".to_owned())?,
    );
    let Ok(crate::read::Parsed::Ontology(ontology)) = Syntax::Functional
        .read(text.as_bytes(), &scope, &PropertyRoles::default())
        .await
    else {
        return Ok(None);
    };
    let (sink, mut source) = duplex(64 * 1024);
    let mapping = Iri::parse_owned("urn:owl2-conformance:bench-mapping".to_owned())?;
    let collect = async {
        let mut bytes = Vec::new();
        tokio::io::AsyncReadExt::read_to_end(&mut source, &mut bytes)
            .await
            .map(|_| bytes)
    };
    let (written, bytes) =
        tokio::join!(Syntax::OwlXml.write_to(&ontology, sink, &mapping), collect);
    match (written, bytes) {
        (Ok(()), Ok(bytes)) => Ok(String::from_utf8(bytes).ok()),
        _ => Ok(None),
    }
}

/// The outcome of one measured run.
struct Measurement {
    documents: usize,
    accepted: usize,
    bytes: usize,
    elapsed: Duration,
}

impl fmt::Display for Measurement {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let seconds = self.elapsed.as_secs_f64();
        write!(
            formatter,
            "documents {} accepted {} bytes {} seconds {:.3} MiB/s {:.2}",
            self.documents,
            self.accepted,
            self.bytes,
            seconds,
            self.bytes as f64 / (1024.0 * 1024.0) / seconds.max(f64::EPSILON)
        )
    }
}
