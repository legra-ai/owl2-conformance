//! W3C OWL 2 Test Cases conformance harness.
//!
//! Usage: `owl2-conformance [--output <FILE>] [--corpus <FILE>]`; see `cli::HELP`.

mod anonymous;
mod axiom_text;
#[cfg(feature = "bench")]
mod bench;
mod cli;
mod closure;
mod corpus;
mod erratum;
mod error;
mod frame_order;
mod graph;
mod graph_repair;
mod imports;
mod label;
mod label_erratum;
mod label_verdicts;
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

use std::process::ExitCode;

use crate::cli::Command;
use crate::corpus::ManifestSource;
use crate::error::HarnessError;
use crate::manifest::Manifest;
use crate::report::Report;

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
    match Command::parse(std::env::args_os().skip(1))? {
        Command::Help => println!("{}", cli::HELP),
        Command::Version => println!("owl2-conformance {}", env!("CARGO_PKG_VERSION")),
        Command::Notice => print!("{}", ManifestSource::notice()),
        Command::Run { source, report } => conformance(&source, report.as_deref()).await?,
        Command::Bench(run) => run.measure().await?,
    }
    Ok(())
}

/// Run every approved case of `source` and write the report.
async fn conformance(
    source: &ManifestSource,
    report_path: Option<&std::path::Path>,
) -> Result<(), HarnessError> {
    let manifest = Manifest::load(source).await?;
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
        Some(path) => tokio::fs::write(path, markdown)
            .await
            .map_err(HarnessError::Report)?,
        None => println!("{markdown}"),
    }
    Ok(())
}

#[cfg(not(feature = "bench"))]
impl cli::BenchRun {
    /// `bench` links horned-owl, which only the `bench` feature compiles.
    async fn measure(self) -> Result<(), HarnessError> {
        Err(HarnessError::BenchNotBuilt)
    }
}
