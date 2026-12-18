//! RDF/XML compliance: the pinned W3C suites of `rdf-xml-codec` over every competitor.

pub(crate) mod bounded;
pub(crate) mod implementation;
pub(crate) mod ours;
mod oxigraph_family;
mod purrdf_family;
mod rdftk_family;
mod rio_family;
mod scoring;
pub(crate) mod suite;

use crate::common::{Fixtures, Format, Report, Row};
use bounded::QuietPanics;
use implementation::Implementation;
use scoring::Scores;
use suite::{Edition, Suite};

/// Every implementation under test, ours first.
fn implementations() -> Vec<&'static dyn Implementation> {
    vec![
        &ours::Ours,
        &oxigraph_family::OxRdfXml,
        &rio_family::RioXml,
        &oxigraph_family::SophiaXml,
        &oxigraph_family::OxixmlRdfXml,
        &oxigraph_family::RdfReaderRdfXml,
        &rdftk_family::RdftkIo,
        &purrdf_family::Purrdf,
    ]
}

/// Runs every implementation over this family's fixtures.
pub async fn run(fixtures: &Fixtures, report: &mut Report) {
    let _quiet = QuietPanics::begin();
    for edition in Edition::ALL {
        let suite = match Suite::load(fixtures, edition) {
            Ok(suite) => suite,
            Err(error) => {
                eprintln!("RDF/XML {}: {error}", edition.label());
                return;
            }
        };
        for implementation in implementations() {
            let scores = Scores::of(implementation, &suite);
            let label = edition.label();
            let push = |report: &mut Report, row: Row| {
                report.push(if implementation.ours() {
                    row.ours()
                } else {
                    row
                });
            };
            let package = implementation.package();
            push(
                report,
                Row::scored(
                    Format::RdfXml,
                    package,
                    &format!("{label} eval"),
                    &scores.eval,
                ),
            );
            push(
                report,
                Row::scored(
                    Format::RdfXml,
                    package,
                    &format!("{label} negative syntax"),
                    &scores.negative,
                ),
            );
            let title = format!("{label} round trip");
            let row = match (&scores.round_trip, implementation.no_writer()) {
                (Some(outcomes), _) => Row::scored(Format::RdfXml, package, &title, outcomes),
                (None, reason) => Row::unsupported(
                    Format::RdfXml,
                    package,
                    &title,
                    reason.unwrap_or("no writer"),
                ),
            };
            push(report, row);
        }
    }
}
