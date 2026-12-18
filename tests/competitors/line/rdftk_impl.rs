//! `rdftk_io`: RDF 1.1 readers and writers over the `rdftk_core` graph model.
//!
//! Its Turtle and TriG readers are `todo!()` stubs in the published crate, so only
//! the N-Triples and N-Quads readers can take part. The graph is read back out
//! through the crate's own N-Triples / N-Quads writer.

use objio::{ObjectReader, ObjectWriter};
use rdftk_io::nq::{NQuadReader, NQuadWriter};
use rdftk_io::nt::{NTripleReader, NTripleWriter};

use super::adapter::{Doc, Implementation, Lang, Parsed, with_base_directive};
use super::model::Quad;

/// The `rdftk_io` crate.
pub struct Rdftk;

fn read_text(doc: &Doc) -> Result<String, String> {
    String::from_utf8(with_base_directive(doc)).map_err(|e| e.to_string())
}

/// Which half of the read-then-write pipeline failed.
enum Stage {
    Read(String),
    Write(String),
}

/// Reads and writes back with the format's own reader and writer.
fn through(doc: &Doc) -> Result<String, Stage> {
    let text = read_text(doc).map_err(Stage::Read)?;
    let read = |e: &dyn std::fmt::Display| Stage::Read(e.to_string());
    let write = |e: &dyn std::fmt::Display| Stage::Write(e.to_string());
    match doc.lang {
        Lang::NTriples => {
            let graph = NTripleReader::default()
                .read_from_string(text)
                .map_err(|x| read(&x))?;
            NTripleWriter::default()
                .write_to_string(&graph)
                .map_err(|x| write(&x))
        }
        Lang::NQuads => {
            let set = NQuadReader::default()
                .read_from_string(text)
                .map_err(|x| read(&x))?;
            NQuadWriter::default()
                .write_to_string(&set)
                .map_err(|x| write(&x))
        }
        Lang::Turtle | Lang::TriG => Err(Stage::Read(
            "Turtle and TriG readers are todo!() stubs".to_owned(),
        )),
    }
}

impl Implementation for Rdftk {
    fn package(&self) -> &'static str {
        "rdftk_io"
    }

    fn reads(&self, lang: Lang) -> bool {
        matches!(lang, Lang::NTriples | Lang::NQuads)
    }

    fn writes(&self, lang: Lang) -> bool {
        self.reads(lang)
    }

    fn no_reader(&self, lang: Lang) -> String {
        format!(
            "{} reader is a todo!() stub in the published crate",
            lang.name()
        )
    }

    fn parse(&self, doc: &Doc) -> Parsed {
        let quads = matches!(doc.lang, Lang::NQuads | Lang::TriG);
        match through(doc) {
            Ok(text) => match Quad::parse_lines(&text, quads) {
                Ok(all) => Parsed::Graph(all),
                Err(error) => Parsed::Accepted(error),
            },
            Err(Stage::Read(error)) => Parsed::Rejected(error),
            Err(Stage::Write(error)) => Parsed::Accepted(error),
        }
    }

    fn rewrite(&self, doc: &Doc) -> Result<Vec<u8>, String> {
        through(doc)
            .map(String::into_bytes)
            .map_err(|stage| match stage {
                Stage::Read(error) | Stage::Write(error) => error,
            })
    }
}
