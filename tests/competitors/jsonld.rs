//! JSON-LD compliance: the W3C JSON-LD API `toRdf` and `fromRdf` suites pinned by
//! `rdf-jsonld-codec`.
//!
//! Every implementation gets the same document loader: the manifest base IRI maps to the
//! local fixture directory and every other IRI is refused. The codec's own selection and
//! counting are mirrored: all manifest entries count, a positive evaluation passes when
//! the dataset is isomorphic to the expected N-Quads, a positive syntax case passes when
//! the document is accepted, a negative case passes when it is rejected (a second column
//! also requires the exact W3C error code), and a `fromRdf` case passes when writing the
//! N-Quads and reading the output back yields the dataset of the expected document read by
//! the same reader. The pinned `expand` directory holds one input without a manifest, so
//! there is no expansion suite.

mod dataset;
mod documents;
mod guard;
mod indexed;
mod json_ld;
mod manifest;
mod mskvarc;
mod ours;
mod oxixml;
mod oxjsonld;
mod rdf_reader;
mod sophia;
mod suite;

use std::sync::Arc;

use documents::Documents;
use suite::{Implementation, PreparedFromRdf, PreparedToRdf, score_from_rdf, score_to_rdf};

use crate::common::{Fixtures, Report};

/// Runs every implementation over this family's fixtures.
pub async fn run(fixtures: &Fixtures, report: &mut Report) {
    let root = fixtures.path("rdf-jsonld-codec", "tests/w3c");
    let loaded = manifest::to_rdf(&root).and_then(|to_rdf| {
        let documents = Documents::new(&to_rdf.base, &root);
        let from_rdf = manifest::from_rdf(&root)?;
        let to_rdf = PreparedToRdf::all(&root, to_rdf)?;
        Ok((documents, to_rdf, PreparedFromRdf::all(&root, from_rdf)))
    });
    let (documents, to_rdf, from_rdf) = match loaded {
        Ok(loaded) => loaded,
        Err(error) => panic!("JSON-LD manifests: {error}"),
    };
    let quiet = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let ours = Arc::new(ours::Ours::new(documents.clone()));
    score(&ours, &to_rdf, &from_rdf, report).await;
    let oxjsonld = Arc::new(oxjsonld::Oxjsonld::new(documents.clone()));
    score(&oxjsonld, &to_rdf, &from_rdf, report).await;
    let json_ld = Arc::new(json_ld::JsonLd::new(documents.clone()));
    score(&json_ld, &to_rdf, &from_rdf, report).await;
    let sophia = Arc::new(sophia::Sophia::new(documents.clone()));
    score(&sophia, &to_rdf, &from_rdf, report).await;
    let oxixml = Arc::new(oxixml::Oxixml::new(documents.clone()));
    score(&oxixml, &to_rdf, &from_rdf, report).await;
    let reader = Arc::new(rdf_reader::RdfReaderJsonld);
    score(&reader, &to_rdf, &from_rdf, report).await;
    let mskvarc = Arc::new(mskvarc::Mskvarc::new(documents.clone()));
    score(&mskvarc, &to_rdf, &from_rdf, report).await;
    std::panic::set_hook(quiet);
}

async fn score<I: Implementation>(
    implementation: &Arc<I>,
    to_rdf: &[PreparedToRdf],
    from_rdf: &[PreparedFromRdf],
    report: &mut Report,
) {
    // `JSONLD_ONLY=<package>` restricts a development run to one implementation.
    if std::env::var("JSONLD_ONLY").is_ok_and(|only| only != implementation.package()) {
        return;
    }
    let started = std::time::Instant::now();
    score_to_rdf(implementation, to_rdf, report).await;
    let to_rdf_elapsed = started.elapsed();
    score_from_rdf(implementation, from_rdf, report).await;
    if std::env::var_os("JSONLD_TRACE").is_some() {
        let name = implementation.package();
        eprintln!(
            "{name}: toRdf {to_rdf_elapsed:?}, total {:?}",
            started.elapsed()
        );
    }
}
