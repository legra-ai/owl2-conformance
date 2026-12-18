//! RDFa compliance: the pinned W3C RDFa 1.1 suites of `rdf-rdfa-codec` over every competitor.

mod host;
mod implementation;
mod suite;

use oxrdf::vocab::rdf;
use oxrdf::{BlankNode, Graph, Literal, NamedNode, Triple};

use crate::common::{Fixtures, Format, Outcomes, Report, Row};
use crate::rdfxml::bounded::{Bounded, QuietPanics};
use crate::rdfxml::implementation::same_graph;
use host::Host;
use implementation::{Codec, Extractor, GraphRdfa, Oxixml, Rudof};
use suite::{Case, Suite, ask};

/// The title of the `inlist` column.
const INLIST: &str = "RDFa inlist (0218-0227, XML wrapper)";

/// Every extractor under test, ours first.
fn extractors() -> Vec<&'static dyn Extractor> {
    vec![&Codec, &Oxixml, &Rudof, &GraphRdfa]
}

/// Runs every implementation over this family's fixtures.
pub async fn run(fixtures: &Fixtures, report: &mut Report) {
    let _quiet = QuietPanics::begin();
    let suite = match Suite::load(fixtures) {
        Ok(suite) => suite,
        Err(error) => {
            eprintln!("RDFa: {error}");
            return;
        }
    };
    for host in Host::MANIFEST {
        match suite.cases(host) {
            Ok(cases) => score(report, host.title(), &cases, host, false),
            Err(error) => eprintln!("RDFa {}: {error}", host.name()),
        }
    }
    match suite.inlist() {
        Ok(cases) => score(report, INLIST, &cases, Host::Xml, true),
        Err(error) => eprintln!("RDFa inlist: {error}"),
    }
}

fn score(report: &mut Report, title: &str, cases: &[Case], host: Host, inlist: bool) {
    for extractor in extractors() {
        let package = extractor.package();
        let row = match extractor.unsupported(host) {
            Some(reason) => Row::unsupported(Format::Rdfa, package, title, reason),
            None => {
                let mut outcomes = Outcomes::default();
                for case in cases {
                    let verdict = judge(extractor, host, case, inlist);
                    outcomes.record(&case.id, verdict_passed(package, title, &case.id, verdict));
                }
                Row::scored(Format::Rdfa, package, title, &outcomes)
            }
        };
        report.push(if extractor.ours() { row.ours() } else { row });
    }
}

fn verdict_passed(package: &str, title: &str, case: &str, verdict: Result<(), String>) -> bool {
    match verdict {
        Ok(()) => true,
        Err(reason) => {
            if std::env::var_os("COMPETITORS_VERBOSE").is_some() {
                eprintln!("{package}\t{title}\t{case}\t{}", reason.replace('\n', " "));
            }
            false
        }
    }
}

/// One case: extract, then the ASK answer must equal the manifest's expectation.
fn judge(
    extractor: &'static dyn Extractor,
    host: Host,
    case: &Case,
    inlist: bool,
) -> Result<(), String> {
    if case.needs_option {
        return Err("needs a processor option (rdfagraph)".to_owned());
    }
    let (document, base) = (case.document.clone(), case.base.clone());
    let graph = match Bounded::run(move || extractor.extract(host, &document, &base)) {
        Bounded::Done(Ok(graph)) => graph,
        Bounded::Done(Err(refusal)) => return Err(refusal.to_string()),
        Bounded::Panicked(message) => return Err(format!("panic: {message}")),
        Bounded::TimedOut => return Err("timed out".to_owned()),
    };
    let answer = ask(&graph, &case.query, &case.base)?;
    if answer != case.expected {
        return Err(format!("ASK answered {answer}, expected {}", case.expected));
    }
    if inlist
        && matches!(case.id.as_str(), "0226" | "0227")
        && !same_graph(&graph, &transition_lists(&case.base)?)
    {
        return Err("the seven-triple list graph differs".to_owned());
    }
    Ok(())
}

/// The exact graph cases 0226 and 0227 must give: two separate singleton lists.
fn transition_lists(base: &str) -> Result<Graph, String> {
    let named = |iri: String| NamedNode::new(iri).map_err(|error| error.to_string());
    let outer = named(base.to_owned())?;
    let inner = named(format!(
        "{}/res",
        base.rsplit_once('/').ok_or("base without a folder")?.0
    ))?;
    let value = named("http://www.w3.org/1999/02/22-rdf-syntax-ns#value".to_owned())?;
    let mut graph = Graph::new();
    graph.insert(&Triple::new(
        outer.clone(),
        named("http://www.example.org/inlist".to_owned())?,
        inner.clone(),
    ));
    for (index, (subject, lexical)) in [(outer, "Foo"), (inner, "Bar")].into_iter().enumerate() {
        let head = BlankNode::new(format!("list{index}")).map_err(|error| error.to_string())?;
        graph.insert(&Triple::new(subject, value.clone(), head.clone()));
        graph.insert(&Triple::new(
            head.clone(),
            rdf::FIRST,
            Literal::new_simple_literal(lexical),
        ));
        graph.insert(&Triple::new(head, rdf::REST, rdf::NIL));
    }
    Ok(graph)
}
