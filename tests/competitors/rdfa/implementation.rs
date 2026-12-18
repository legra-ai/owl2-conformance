//! The RDFa extractors under test.

use std::num::NonZeroUsize;

use iri_rfc3987::Iri;
use oxixml_rdfa::{HostLanguage, RdfaParser};
use oxrdf::Graph;
use rdf_rdfa_codec::{ByteLimit, Config, Error, HtmlReader, Xhtml1Reader, XhtmlReader, XmlReader};
use rudof_rdf::rdf_core::{BuildRDF as _, RDFFormat};

use super::host::Host;
use crate::rdfxml::implementation::{Collector, Refusal};
use crate::rdfxml::ours::Ours;
use crate::rdfxml::suite::parse_ntriples;

/// One RDFa extractor.
pub trait Extractor: Sync {
    /// The Cargo package name.
    fn package(&self) -> &'static str;

    /// Whether this is our own codec.
    fn ours(&self) -> bool {
        false
    }

    /// Why a host language cannot be taken at all (the column is then `n/a`).
    fn unsupported(&self, _host: Host) -> Option<&'static str> {
        None
    }

    /// Extracts the RDF of a document whose base is `base`.
    fn extract(&self, host: Host, document: &str, base: &str) -> Result<Graph, Refusal>;
}

/// `rdf-rdfa-codec`, driven as its own `w3c_html` and `w3c_xml` tests drive it.
pub struct Codec;

impl Codec {
    const BYTES: usize = 1024 * 1024;
    const SCOPES: usize = 128;

    fn config(base: &str) -> Result<Config, Refusal> {
        let iri = |text: &str| {
            Iri::parse_owned(text.to_owned())
                .map_err(|(error, _)| Refusal::Unsupported(error.to_string()))
        };
        let bytes = NonZeroUsize::new(Self::BYTES).unwrap_or(NonZeroUsize::MIN);
        let scopes = NonZeroUsize::new(Self::SCOPES).unwrap_or(NonZeroUsize::MIN);
        Ok(
            Config::new(iri(base)?, ByteLimit::new(bytes), scopes)
                .with_blank_node_scope(iri(base)?),
        )
    }

    fn refusal(error: Error) -> Refusal {
        match error {
            Error::Unsupported(reason) => Refusal::Unsupported(format!("{reason:?}")),
            Error::Syntax(reason) => Refusal::Syntax(format!("{reason:?}")),
            Error::Xml(error) => Refusal::Syntax(error.to_string()),
            other => Refusal::Unsupported(other.to_string()),
        }
    }
}

macro_rules! drain {
    ($reader:expr) => {{
        let mut reader = $reader;
        let mut graph = Graph::new();
        loop {
            match reader.next().await {
                Ok(Some(triple)) => graph.insert(&Ours::to_oxrdf(&triple)?),
                Ok(None) => break Ok(graph),
                Err(error) => break Err(Codec::refusal(error)),
            };
        }
    }};
}

impl Extractor for Codec {
    fn package(&self) -> &'static str {
        "rdf-rdfa-codec"
    }

    fn ours(&self) -> bool {
        true
    }

    fn extract(&self, host: Host, document: &str, base: &str) -> Result<Graph, Refusal> {
        let config = Self::config(base)?;
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .map_err(|error| Refusal::Unsupported(error.to_string()))?;
        let bytes = document.as_bytes();
        runtime.block_on(async {
            match host {
                Host::Xml => drain!(XmlReader::new(bytes, &config)),
                Host::Html5 => drain!(HtmlReader::new(bytes, &config)),
                Host::Xhtml5 => drain!(XhtmlReader::new(bytes, &config)),
                Host::Xhtml1 => drain!(Xhtml1Reader::new(bytes, &config)),
            }
        })
    }
}

/// `oxixml-rdfa`, which takes the host language as a parameter.
pub struct Oxixml;

impl Extractor for Oxixml {
    fn package(&self) -> &'static str {
        "oxixml-rdfa"
    }

    fn extract(&self, host: Host, document: &str, base: &str) -> Result<Graph, Refusal> {
        let language = match host {
            Host::Xml => HostLanguage::Xml,
            Host::Html5 => HostLanguage::Html5,
            Host::Xhtml5 => HostLanguage::Xhtml5,
            Host::Xhtml1 => HostLanguage::Xhtml1,
        };
        let parser = RdfaParser::new()
            .with_base_iri(base)
            .map_err(|error| Refusal::Unsupported(error.to_string()))?
            .with_host_language(language);
        let mut collected = Collector::new();
        for triple in parser.for_slice(document) {
            match triple {
                Ok(triple) => collected.push(&triple),
                Err(error) => return Err(Refusal::Syntax(error.to_string())),
            }
        }
        collected.finish()
    }
}

/// The reason an HTML-only extractor cannot read generic XML.
const HTML_ONLY: &str = "reads HTML text only (an HTML5 parser has no generic-XML mode)";

/// `rudof_rdfa`, an HTML extractor on the `scraper` HTML5 parser.
pub struct Rudof;

impl Extractor for Rudof {
    fn package(&self) -> &'static str {
        "rudof_rdfa"
    }

    fn unsupported(&self, host: Host) -> Option<&'static str> {
        (host == Host::Xml).then_some(HTML_ONLY)
    }

    fn extract(&self, _host: Host, document: &str, base: &str) -> Result<Graph, Refusal> {
        let parser = rudof_rdfa::RdfaParser::new(base)
            .map_err(|error| Refusal::Unsupported(error.to_string()))?;
        let graph = parser
            .parse(document)
            .map_err(|error| Refusal::Syntax(error.to_string()))?;
        let mut text = Vec::new();
        graph
            .serialize(&RDFFormat::NTriples, &mut text)
            .map_err(|error| Refusal::Unsupported(error.to_string()))?;
        parse_ntriples(&text)
            .map_err(|error| Refusal::Unsupported(format!("unreadable N-Triples: {error}")))
    }
}

/// `graph-rdfa-processor` (the code behind `rdfa-wasm`), an HTML extractor returning N-Triples text.
pub struct GraphRdfa;

impl Extractor for GraphRdfa {
    fn package(&self) -> &'static str {
        "graph-rdfa-processor"
    }

    fn unsupported(&self, host: Host) -> Option<&'static str> {
        (host == Host::Xml).then_some(HTML_ONLY)
    }

    fn extract(&self, _host: Host, document: &str, base: &str) -> Result<Graph, Refusal> {
        let text = graph_rdfa_processor::RdfaGraph::parse_str(document, base, None, None)
            .map_err(|error| Refusal::Syntax(error.to_string()))?;
        // The crate prints N-Triples that are sometimes invalid (literal subjects, raw line
        // breaks in literals); keep every line a strict parser accepts rather than lose the case.
        if let Ok(graph) = parse_ntriples(text.as_bytes()) {
            return Ok(graph);
        }
        let mut graph = Graph::new();
        for line in text.lines() {
            if let Ok(single) = parse_ntriples(line.as_bytes()) {
                for triple in &single {
                    graph.insert(triple);
                }
            }
        }
        Ok(graph)
    }
}
