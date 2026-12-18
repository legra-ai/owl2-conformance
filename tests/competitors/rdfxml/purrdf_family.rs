//! `purrdf-rdf`: PurRDF's first-party RDF/XML reader and writer.

use oxrdf::Graph;
use purrdf_rdf::native_codecs::{NativeRdfFormat, parse_dataset, serialize_dataset_to_format};

use super::implementation::{Implementation, Refusal};
use super::suite::{Edition, parse_ntriples};

/// `purrdf-rdf`, read into its resident dataset and handed over as N-Triples.
pub struct Purrdf;

/// Writes `bytes` of `media_type` in `target`.
fn transcode(
    bytes: &[u8],
    media_type: &str,
    base: Option<&str>,
    target: NativeRdfFormat,
) -> Result<Result<Vec<u8>, String>, String> {
    let dataset = parse_dataset(bytes, media_type, base).map_err(|e| format!("{e:?}"))?;
    Ok(serialize_dataset_to_format(&*dataset, target, None)
        .map(|outcome| outcome.bytes)
        .map_err(|e| format!("{e:?}")))
}

impl Implementation for Purrdf {
    fn package(&self) -> &'static str {
        "purrdf-rdf"
    }

    fn read(&self, xml: &[u8], base: &str, _edition: Edition) -> Result<Graph, Refusal> {
        let ntriples = transcode(
            xml,
            "application/rdf+xml",
            Some(base),
            NativeRdfFormat::NTriples,
        )
        .map_err(Refusal::Syntax)?
        .map_err(Refusal::Unsupported)?;
        parse_ntriples(&ntriples)
            .map_err(|error| Refusal::Unsupported(format!("unreadable triple: {error}")))
    }

    fn write(&self, graph: &Graph) -> Result<Vec<u8>, String> {
        let ntriples = graph.to_string();
        transcode(
            ntriples.as_bytes(),
            "application/n-triples",
            None,
            NativeRdfFormat::RdfXml,
        )?
    }
}
