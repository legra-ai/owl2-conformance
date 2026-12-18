//! The `rdf-reader-*` crates: async RDF.rs readers that wrap `oxttl` and expose no
//! base IRI option, so Turtle and TriG documents get a leading base directive.

use std::io::Cursor;
use std::pin::pin;

use futures_util::{Stream, StreamExt};
use rdf_model::Statement;
use rdf_model::interop::OxrdfStatement;
use rdf_reader_nquads::NquadsReader;
use rdf_reader_ntriples::NtriplesReader;
use rdf_reader_trig::TrigReader;
use rdf_reader_turtle::TurtleReader;

use super::adapter::{Doc, Implementation, Lang, Parsed, with_base_directive};
use super::model::Quad;

/// Which `rdf-reader-*` crate.
pub enum Reader {
    NTriples,
    NQuads,
    Turtle,
    TriG,
}

fn convert(statement: &OxrdfStatement) -> Result<Quad, String> {
    let print = |term: &<OxrdfStatement as Statement>::Term| term.clone().into_inner().to_string();
    let graph = statement.context().map(print);
    Quad::from_text(
        [
            &print(statement.subject()),
            &print(statement.predicate()),
            &print(statement.object()),
        ],
        graph.as_deref(),
    )
}

async fn drain<E: std::fmt::Display>(
    stream: impl Stream<Item = Result<OxrdfStatement, E>>,
) -> Parsed {
    let mut stream = pin!(stream);
    let mut quads = Vec::new();
    while let Some(item) = stream.next().await {
        match item
            .map_err(|e| e.to_string())
            .and_then(|one| convert(&one))
        {
            Ok(one) => quads.push(one),
            Err(error) => return Parsed::Rejected(error),
        }
    }
    Parsed::Graph(quads)
}

impl Implementation for Reader {
    fn package(&self) -> &'static str {
        match self {
            Self::NTriples => "rdf-reader-ntriples",
            Self::NQuads => "rdf-reader-nquads",
            Self::Turtle => "rdf-reader-turtle",
            Self::TriG => "rdf-reader-trig",
        }
    }

    fn reads(&self, lang: Lang) -> bool {
        matches!(
            (self, lang),
            (Self::NTriples, Lang::NTriples)
                | (Self::NQuads, Lang::NQuads)
                | (Self::Turtle, Lang::Turtle)
                | (Self::TriG, Lang::TriG)
        )
    }

    fn parse(&self, doc: &Doc) -> Parsed {
        let input = Cursor::new(with_base_directive(doc));
        let runtime = match tokio::runtime::Builder::new_current_thread().build() {
            Ok(runtime) => runtime,
            Err(error) => return Parsed::Failed(error.to_string()),
        };
        runtime.block_on(async {
            match self {
                Self::NTriples => drain(NtriplesReader::from(input).into_stream()).await,
                Self::NQuads => drain(NquadsReader::from(input).into_stream()).await,
                Self::Turtle => drain(TurtleReader::from(input).into_stream()).await,
                Self::TriG => drain(TrigReader::from(input).into_stream()).await,
            }
        })
    }
}
