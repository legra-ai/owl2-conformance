//! `purrdf-rdf`: PurRDF's native codecs, read into a resident dataset.
//!
//! The dataset is read back through PurRDF's own N-Quads writer; a document the
//! reader accepts but the writer cannot express counts as accepted, not as a graph.

use purrdf_rdf::native_codecs::{NativeRdfFormat, parse_dataset, serialize_dataset_to_format};

use super::adapter::{Doc, Implementation, Lang, Parsed};
use super::model::Quad;

/// The `purrdf-rdf` crate (N-Triples, N-Quads, Turtle, TriG).
pub struct Purrdf;

fn media_type(lang: Lang) -> &'static str {
    match lang {
        Lang::NTriples => "application/n-triples",
        Lang::NQuads => "application/n-quads",
        Lang::Turtle => "text/turtle",
        Lang::TriG => "application/trig",
    }
}

fn format(lang: Lang) -> NativeRdfFormat {
    match lang {
        Lang::NTriples => NativeRdfFormat::NTriples,
        Lang::NQuads => NativeRdfFormat::NQuads,
        Lang::Turtle => NativeRdfFormat::Turtle,
        Lang::TriG => NativeRdfFormat::TriG,
    }
}

/// Reads the document, then writes it in `target`.
fn through(doc: &Doc, target: NativeRdfFormat) -> Result<Result<Vec<u8>, String>, String> {
    let dataset = parse_dataset(&doc.bytes, media_type(doc.lang), Some(&doc.base))
        .map_err(|e| format!("{e:?}"))?;
    Ok(serialize_dataset_to_format(&*dataset, target, None)
        .map(|outcome| outcome.bytes)
        .map_err(|e| format!("{e:?}")))
}

impl Implementation for Purrdf {
    fn package(&self) -> &'static str {
        "purrdf-rdf"
    }

    fn reads(&self, _lang: Lang) -> bool {
        true
    }

    fn writes(&self, _lang: Lang) -> bool {
        true
    }

    fn parse(&self, doc: &Doc) -> Parsed {
        match through(doc, NativeRdfFormat::NQuads) {
            Ok(Ok(bytes)) => match String::from_utf8(bytes)
                .map_err(|e| e.to_string())
                .and_then(|text| Quad::parse_lines(&text, true))
            {
                Ok(all) => Parsed::Graph(all),
                Err(error) => Parsed::Accepted(error),
            },
            Ok(Err(error)) => Parsed::Accepted(error),
            Err(error) => Parsed::Rejected(error),
        }
    }

    fn rewrite(&self, doc: &Doc) -> Result<Vec<u8>, String> {
        through(doc, format(doc.lang))?
    }
}
