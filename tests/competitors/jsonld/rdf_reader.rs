//! `rdf-reader-jsonld`: a Tokio reader over `oxjsonld`'s parser with no option surface
//! (no base IRI, no document loader, no processing mode).

use futures_util::StreamExt;
use rdf_model::Statement;
use rdf_reader_jsonld::JsonldReader;

use super::dataset::{Dataset, Key};
use super::guard::Failure;
use super::manifest::ToRdfCase;
use super::oxjsonld::term;
use super::suite::Implementation;

/// `rdf-reader-jsonld` through its public stream API.
pub struct RdfReaderJsonld;

impl Implementation for RdfReaderJsonld {
    fn package(&self) -> &'static str {
        "rdf-reader-jsonld"
    }

    fn to_rdf(&self, _case: &ToRdfCase, input: &[u8]) -> Result<Dataset, Failure> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(Failure::crashed)?;
        let input = std::io::Cursor::new(input.to_vec());
        runtime.block_on(async move {
            let stream = JsonldReader::from(input).into_stream();
            futures_util::pin_mut!(stream);
            let mut dataset = Dataset::default();
            while let Some(statement) = stream.next().await {
                let statement = statement.map_err(|e| Failure::rejected(e, None))?;
                let graph = statement
                    .context()
                    .map_or(Key::Default, |graph| term(&graph.clone().into_inner()));
                dataset.insert([
                    term(&statement.subject().clone().into_inner()),
                    term(&statement.predicate().clone().into_inner()),
                    term(&statement.object().clone().into_inner()),
                    graph,
                ]);
            }
            Ok(dataset)
        })
    }
}
