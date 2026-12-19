//! Competitor compliance harness.
//!
//! Runs every Rust competitor in the codec repositories' competitor-watch
//! benchmarks, and our own codec, over the same pinned W3C fixtures, and
//! regenerates the compliance tables of the pages in `docs/competitors/`.
//!
//! ```sh
//! OWL2_FIXTURES=<dir holding one checkout per codec repository> \
//!     cargo test --release --test competitors            # check
//! OWL2_FIXTURES=... cargo test --release --test competitors -- --write
//! ```

mod common;
mod jsonld;
mod line;
mod owl;
mod rdfa;
mod rdfxml;
mod turtle;

use std::process::ExitCode;

use common::{Fixtures, Report};

fn main() -> ExitCode {
    let write = std::env::args().any(|argument| argument == "--write");
    let fixtures = match Fixtures::from_env() {
        Ok(fixtures) => fixtures,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("cannot start the Tokio runtime: {error}");
            return ExitCode::FAILURE;
        }
    };
    let mut report = Report::new();
    runtime.block_on(async {
        line::run(&fixtures, &mut report).await;
        turtle::run(&fixtures, &mut report).await;
        rdfxml::run(&fixtures, &mut report).await;
        jsonld::run(&fixtures, &mut report).await;
        rdfa::run(&fixtures, &mut report).await;
        owl::run(&fixtures, &mut report).await;
    });
    match report.publish(write) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
