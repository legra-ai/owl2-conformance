//! W3C OWL 2 Test Cases conformance harness.
//!
//! Usage: `owl2-conformance [MANIFEST] [REPORT]`.

mod anonymous;
mod axiom_text;
mod bench;
mod closure;
mod erratum;
mod error;
mod frame_order;
mod graph;
mod graph_repair;
mod imports;
mod label;
mod label_erratum;
mod manchester_frames;
mod manchester_limit;
mod manifest;
mod mapping;
mod normative;
mod ontology;
mod outcome;
mod owl1_typing;
mod owl_json;
mod rdf_write;
mod read;
mod rendering_erratum;
mod report;
mod role;
mod run;
mod syntax;
mod test_case;
mod verdict;
mod vocabulary;
mod write;

use std::path::PathBuf;
use std::process::ExitCode;

use crate::bench::{BenchCorpus, Engine};
use crate::error::HarnessError;
use crate::manifest::Manifest;
use crate::report::Report;
use crate::syntax::Syntax;

const DEFAULT_MANIFEST: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/corpus/owl2-testcases-all.rdf");

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("owl2-conformance: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), HarnessError> {
    let args: Vec<String> = std::env::args().skip(1).collect(); // bounded: command line
    if args.first().map(String::as_str) == Some("bench") {
        return bench(&args[1..]).await;
    }
    let mut args = std::env::args_os().skip(1);
    let manifest_path = args
        .next()
        .map_or_else(|| PathBuf::from(DEFAULT_MANIFEST), PathBuf::from);
    let report_path = args.next().map(PathBuf::from);
    let manifest = Manifest::load(&manifest_path).await?;
    eprintln!("manifest: {} test cases", manifest.len());
    let catalog = manifest.catalog();
    let mut report = Report::default();
    let trace = std::env::var_os("OWL2_CONFORMANCE_TRACE").is_some();
    for case in manifest.approved() {
        if trace {
            eprintln!("case {}", case.id());
        }
        let outcome = case.run(&catalog).await?;
        if trace {
            for (label, check) in &outcome.verdicts {
                eprintln!("verdict\t{}\t{label}\t{check:?}", case.id());
            }
        }
        report.add(case.id(), &outcome);
    }
    let markdown = report.markdown();
    match report_path {
        Some(path) => tokio::fs::write(&path, markdown)
            .await
            .map_err(HarnessError::Report)?,
        None => println!("{markdown}"),
    }
    Ok(())
}

/// `bench <baseline|legra|horned-owl> <functional|owl-xml|rdf-xml> <iterations>`
async fn bench(args: &[String]) -> Result<(), HarnessError> {
    let usage = || {
        HarnessError::Usage(
            "bench <baseline|legra|horned-owl> <functional|owl-xml|rdf-xml> <iterations>",
        )
    };
    let engine = args
        .first()
        .and_then(|name| Engine::parse(name))
        .ok_or_else(usage)?;
    let syntax = match args.get(1).map(String::as_str) {
        Some("functional") => Syntax::Functional,
        Some("owl-xml") => Syntax::OwlXml,
        Some("rdf-xml") => Syntax::RdfXml,
        _ => return Err(usage()),
    };
    let iterations = args.get(2).and_then(|n| n.parse().ok()).ok_or_else(usage)?;
    let manifest = Manifest::load(&PathBuf::from(DEFAULT_MANIFEST)).await?;
    let corpus = BenchCorpus::load(&manifest, syntax).await?;
    let measurement = corpus.measure(engine, iterations).await?;
    println!("{engine:?} {syntax} {measurement}");
    Ok(())
}
