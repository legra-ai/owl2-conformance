//! Turtle and TriG: the pinned W3C syntax and evaluation suites, run against
//! `rdf-turtle-codec` and every competitor that parses them.

use std::sync::Arc;

use crate::common::{Fixtures, Format, Report};
use crate::line::adapter::{Impl, Lang, Rdf};
use crate::line::runner::{
    EvalCase, SyntaxCase, doc, reference, rows, score_evaluation, score_round_trip, score_syntax,
};
use crate::line::{
    ours::OurTurtle, oxixml_impl::Oxixml, oxttl_impl::Oxttl, purrdf_impl::Purrdf,
    rdftk_impl::Rdftk, reader_impl::Reader, rio_impl::Rio, sophia_impl::Sophia,
    syntax_only::TurtleSyntax, turtle_next_impl::TurtleSyntaxNext,
};

/// One suite of the Turtle fixtures.
struct Suite {
    directory: &'static str,
    title: &'static str,
    lang: Lang,
    rdf: Rdf,
}

const SUITES: [Suite; 4] = [
    Suite {
        directory: "turtle11",
        title: "Turtle 1.1",
        lang: Lang::Turtle,
        rdf: Rdf::V11,
    },
    Suite {
        directory: "trig11",
        title: "TriG 1.1",
        lang: Lang::TriG,
        rdf: Rdf::V11,
    },
    Suite {
        directory: "turtle12",
        title: "Turtle 1.2",
        lang: Lang::Turtle,
        rdf: Rdf::V12,
    },
    Suite {
        directory: "trig12",
        title: "TriG 1.2",
        lang: Lang::TriG,
        rdf: Rdf::V12,
    },
];

fn implementations() -> Vec<Impl> {
    vec![
        Arc::new(OurTurtle),
        Arc::new(Oxttl),
        Arc::new(Rio),
        Arc::new(Sophia),
        Arc::new(TurtleSyntax),
        Arc::new(Oxixml),
        Arc::new(Reader::Turtle),
        Arc::new(Reader::TriG),
        Arc::new(Rdftk),
        Arc::new(Purrdf),
        Arc::new(TurtleSyntaxNext),
    ]
}

/// Runs every implementation over the Turtle and TriG fixtures.
pub async fn run(fixtures: &Fixtures, report: &mut Report) {
    let root = fixtures.path("rdf-turtle-codec", "tests/w3c");
    let all = implementations();
    for suite in &SUITES {
        let directory = root.join(suite.directory);
        let syntax: Vec<SyntaxCase> = rows(&directory)
            .iter()
            .filter_map(|row| {
                let [expectation, name, base] = row.as_slice() else {
                    return None;
                };
                Some(SyntaxCase {
                    id: format!("{}/{name}", suite.directory),
                    doc: doc(&directory, name, suite.lang, suite.rdf, base),
                    positive: expectation == "positive",
                })
            })
            .collect();
        let eval_directory = root.join("eval").join(suite.directory);
        let expected_lang = if suite.lang == Lang::Turtle {
            Lang::NTriples
        } else {
            Lang::NQuads
        };
        let evaluation: Vec<EvalCase> = rows(&eval_directory)
            .iter()
            .filter_map(|row| {
                let [action, result, base] = row.as_slice() else {
                    return None;
                };
                let expected = reference(
                    &crate::common::read(&eval_directory.join(result)),
                    expected_lang,
                    suite.rdf,
                )
                .ok()?;
                Some(EvalCase {
                    id: format!("{}/{action}", suite.directory),
                    doc: doc(&eval_directory, action, suite.lang, suite.rdf, base),
                    expected,
                })
            })
            .collect();
        for implementation in &all {
            score_syntax(
                report,
                Format::Turtle,
                implementation,
                &format!("{} syntax", suite.title),
                &syntax,
            );
            score_evaluation(
                report,
                Format::Turtle,
                implementation,
                &format!("{} evaluation", suite.title),
                &evaluation,
            );
            score_round_trip(
                report,
                Format::Turtle,
                implementation,
                &format!("{} round-trip", suite.title),
                &evaluation,
            );
        }
    }
}
