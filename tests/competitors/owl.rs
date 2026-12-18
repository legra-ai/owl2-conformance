//! Compliance adapters for the OWL family: Functional, OWL/XML, Manchester,
//! the OWL 2 to RDF mapping and the OWL 2 profile checkers, over the pinned
//! W3C OWL 2 test-case corpus of this repository.

mod corpus;
mod generated;
mod guard;
mod horned;
mod ours;
mod profile;
mod syntax_only;

use crate::common::{Fixtures, Report};

/// Runs every implementation over this family's fixtures.
pub async fn run(_fixtures: &Fixtures, report: &mut Report) {
    let corpus = match corpus::Corpus::load() {
        Ok(corpus) => corpus,
        Err(error) => panic!("cannot load the OWL 2 test-case corpus: {error}"),
    };
    eprintln!("owl: {} approved cases", corpus.approved().count());
    ours::push(report);
    let generated = generated::Generated::of(&corpus).await;
    horned::push(report, &corpus, &generated);
    syntax_only::push(report, &corpus, &generated);
    profile::push(report, &corpus);
}
