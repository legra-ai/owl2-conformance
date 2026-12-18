//! N-Triples and N-Quads: the pinned W3C syntax and canonical suites, run against
//! `rdf-line-codec` and every competitor that parses them.

pub(crate) mod adapter;
pub(crate) mod guard;
pub(crate) mod iso;
pub(crate) mod model;
pub(crate) mod ours;
pub(crate) mod ox_family;
pub(crate) mod oxixml_impl;
pub(crate) mod oxttl_impl;
pub(crate) mod purrdf_impl;
pub(crate) mod rdftk_impl;
pub(crate) mod reader_impl;
pub(crate) mod rio_impl;
pub(crate) mod runner;
pub(crate) mod sophia_impl;
pub(crate) mod syntax_only;
pub(crate) mod turtle_next_impl;

use std::path::Path;
use std::sync::Arc;

use adapter::{Impl, Lang, Rdf};
use runner::{
    CanonicalCase, EvalCase, SyntaxCase, doc, reference, rows, score_canonical, score_round_trip,
    score_syntax,
};

use crate::common::{Fixtures, Format, Report};

/// One partition of the line fixtures.
struct Partition {
    directory: &'static str,
    title: &'static str,
    lang: Lang,
    rdf: Rdf,
}

const PARTITIONS: [Partition; 4] = [
    Partition {
        directory: "rdf11-triples",
        title: "N-Triples 1.1",
        lang: Lang::NTriples,
        rdf: Rdf::V11,
    },
    Partition {
        directory: "rdf11-quads",
        title: "N-Quads 1.1",
        lang: Lang::NQuads,
        rdf: Rdf::V11,
    },
    Partition {
        directory: "rdf12-triples",
        title: "N-Triples 1.2",
        lang: Lang::NTriples,
        rdf: Rdf::V12,
    },
    Partition {
        directory: "rdf12-quads",
        title: "N-Quads 1.2",
        lang: Lang::NQuads,
        rdf: Rdf::V12,
    },
];

fn implementations() -> Vec<Impl> {
    vec![
        Arc::new(ours::OurLine),
        Arc::new(oxttl_impl::Oxttl),
        Arc::new(rio_impl::Rio),
        Arc::new(sophia_impl::Sophia),
        Arc::new(syntax_only::NquadsSyntax),
        Arc::new(oxixml_impl::Oxixml),
        Arc::new(reader_impl::Reader::NTriples),
        Arc::new(reader_impl::Reader::NQuads),
        Arc::new(rdftk_impl::Rdftk),
        Arc::new(purrdf_impl::Purrdf),
    ]
}

const BASE: &str = "http://example.org/base/";

/// Runs every implementation over the line fixtures.
pub async fn run(fixtures: &Fixtures, report: &mut Report) {
    iso::self_check();
    let root = fixtures.path("rdf-line-codec", "tests/fixtures/w3c");
    let all = implementations();
    for partition in &PARTITIONS {
        let directory = root.join(partition.directory);
        let mut syntax = Vec::new();
        let mut round_trip = Vec::new();
        for row in rows(&directory) {
            let [expectation, name] = row.as_slice() else {
                continue;
            };
            let positive = expectation == "Positive";
            let id = format!("{}/{name}", partition.directory);
            let source = doc(&directory, name, partition.lang, partition.rdf, BASE);
            if positive
                && let Ok(expected) = reference(&source.bytes, partition.lang, partition.rdf)
            {
                round_trip.push(EvalCase {
                    id: id.clone(),
                    doc: source.clone(),
                    expected,
                });
            }
            syntax.push(SyntaxCase {
                id,
                doc: source,
                positive,
            });
        }
        for implementation in &all {
            score_syntax(
                report,
                Format::Line,
                implementation,
                &format!("{} syntax", partition.title),
                &syntax,
            );
            score_round_trip(
                report,
                Format::Line,
                implementation,
                &format!("{} round-trip", partition.title),
                &round_trip,
            );
        }
    }
    canonical(&root, &all, report);
}

/// The RDF 1.2 canonical-serialisation suites: exact output bytes.
fn canonical(root: &Path, all: &[Impl], report: &mut Report) {
    for (directory, title, lang) in [
        (
            "rdf12-triples-canonical",
            "N-Triples 1.2 canonical",
            Lang::NTriples,
        ),
        (
            "rdf12-quads-canonical",
            "N-Quads 1.2 canonical",
            Lang::NQuads,
        ),
    ] {
        let directory = root.join(directory);
        let cases: Vec<CanonicalCase> = rows(&directory)
            .iter()
            .filter_map(|row| {
                let [name, input, expected] = row.as_slice() else {
                    return None;
                };
                Some(CanonicalCase {
                    id: name.clone(),
                    doc: doc(&directory, input, lang, Rdf::V12, BASE),
                    expected: crate::common::read(&directory.join(expected)),
                })
            })
            .collect();
        for implementation in all {
            score_canonical(report, Format::Line, implementation, title, &cases);
        }
    }
}
