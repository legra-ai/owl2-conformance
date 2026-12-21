//! The command line of the harness.

use std::ffi::OsString;
use std::path::PathBuf;

use crate::corpus::ManifestSource;
use crate::error::HarnessError;

/// What `--help` prints.
pub(crate) const HELP: &str = "\
owl2-conformance: run the approved W3C OWL 2 test cases against the Legra OWL
and RDF crates and write the results as a Markdown report.

Usage:
  owl2-conformance [--output <FILE>] [--corpus <FILE>]
  owl2-conformance bench <baseline|legra|horned-owl> <functional|owl-xml|rdf-xml> <ITERATIONS>
  owl2-conformance --notice | --help | --version

Options:
  -o, --output <FILE>  Write the report to this file. Without it the report
                       is printed on standard output.
  --corpus <FILE>      Run the test cases of this manifest (RDF/XML, in the
                       OWL 2 test-case format) and not the built-in ones.
  --notice             Print the source, copyright and licence of the
                       built-in test cases.
  -h, --help           Print this help.
  -V, --version        Print the version.

The built-in test cases are W3C's archive of the approved OWL 2 test cases,
https://www.w3.org/2009/11/owl-test/approved/all.rdf, compiled in unmodified.

The report counts, for each check, how many test cases pass, fail, are a
documented erratum of the test case, are undecided or are blocked. Results,
errata and the checks are explained at https://legra-ai.github.io/owl2-conformance/

`bench` compares parsing speed with horned-owl. It is compiled only with the
Cargo feature `bench`: cargo install owl2-conformance --features bench

Set OWL2_CONFORMANCE_TRACE to print each case and verdict on standard error.";

/// The engine a `bench` run measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BenchEngine {
    /// Load the corpus only: the memory baseline of every run.
    Baseline,
    Legra,
    HornedOwl,
}

/// The syntax a `bench` run parses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BenchSyntax {
    Functional,
    OwlXml,
    RdfXml,
}

/// One `bench` run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct BenchRun {
    pub(crate) engine: BenchEngine,
    pub(crate) syntax: BenchSyntax,
    pub(crate) iterations: usize,
}

impl BenchRun {
    const USAGE: &'static str =
        "bench <baseline|legra|horned-owl> <functional|owl-xml|rdf-xml> <iterations>";

    fn parse(mut arguments: impl Iterator<Item = OsString>) -> Result<Self, HarnessError> {
        let mut next = || {
            arguments
                .next()
                .and_then(|argument| argument.into_string().ok())
        };
        let engine = match next().as_deref() {
            Some("baseline") => BenchEngine::Baseline,
            Some("legra") => BenchEngine::Legra,
            Some("horned-owl") => BenchEngine::HornedOwl,
            _ => return Err(HarnessError::Usage(Self::USAGE)),
        };
        let syntax = match next().as_deref() {
            Some("functional") => BenchSyntax::Functional,
            Some("owl-xml") => BenchSyntax::OwlXml,
            Some("rdf-xml") => BenchSyntax::RdfXml,
            _ => return Err(HarnessError::Usage(Self::USAGE)),
        };
        let iterations = next()
            .and_then(|count| count.parse().ok())
            .ok_or(HarnessError::Usage(Self::USAGE))?;
        Ok(Self {
            engine,
            syntax,
            iterations,
        })
    }
}

/// What one invocation asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Command {
    /// Run the test cases and write the report.
    Run {
        source: ManifestSource,
        /// The report file; standard output when absent.
        report: Option<PathBuf>,
    },
    Bench(BenchRun),
    Help,
    Version,
    Notice,
}

impl Command {
    const USAGE: &'static str = "[--output <FILE>] [--corpus <FILE>]   (see --help)";

    /// Parse the arguments after the program name.
    pub(crate) fn parse(
        mut arguments: impl Iterator<Item = OsString>,
    ) -> Result<Self, HarnessError> {
        let mut source = ManifestSource::Embedded;
        let mut report = None;
        let mut first = true;
        while let Some(argument) = arguments.next() {
            match argument.to_str() {
                Some("bench") if first => return BenchRun::parse(arguments).map(Self::Bench),
                Some("-h" | "--help") => return Ok(Self::Help),
                Some("-V" | "--version") => return Ok(Self::Version),
                Some("--notice") => return Ok(Self::Notice),
                Some("--corpus") => {
                    let file = arguments.next().ok_or(HarnessError::Usage(Self::USAGE))?;
                    source = ManifestSource::File(PathBuf::from(file));
                }
                Some("-o" | "--output") => {
                    let file = arguments.next().ok_or(HarnessError::Usage(Self::USAGE))?;
                    report = Some(PathBuf::from(file));
                }
                Some(option) if option.starts_with('-') => {
                    return Err(HarnessError::UnknownOption(option.to_owned()));
                }
                // A bare file name is refused: it could be taken for either file.
                _ => return Err(HarnessError::Usage(Self::USAGE)),
            }
            first = false;
        }
        Ok(Self::Run { source, report })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(arguments: &[&str]) -> Result<Command, HarnessError> {
        Command::parse(arguments.iter().map(OsString::from))
    }

    #[test]
    fn no_argument_runs_the_built_in_cases_to_standard_output() {
        assert_eq!(
            parse(&[]).expect("parses"),
            Command::Run {
                source: ManifestSource::Embedded,
                report: None
            }
        );
    }

    #[test]
    fn output_names_the_report_file() {
        for option in ["-o", "--output"] {
            assert_eq!(
                parse(&[option, "REPORT.md"]).expect("parses"),
                Command::Run {
                    source: ManifestSource::Embedded,
                    report: Some(PathBuf::from("REPORT.md"))
                }
            );
        }
        assert!(matches!(parse(&["--output"]), Err(HarnessError::Usage(_))));
    }

    #[test]
    fn corpus_names_another_manifest() {
        assert_eq!(
            parse(&["--corpus", "cases.rdf", "-o", "out.md"]).expect("parses"),
            Command::Run {
                source: ManifestSource::File(PathBuf::from("cases.rdf")),
                report: Some(PathBuf::from("out.md"))
            }
        );
        assert!(matches!(parse(&["--corpus"]), Err(HarnessError::Usage(_))));
    }

    #[test]
    fn a_bare_file_name_and_an_unknown_option_are_refused() {
        // A bare name must never be written to: it may be a manifest.
        assert!(matches!(
            parse(&["corpus/owl2-testcases-all.rdf"]),
            Err(HarnessError::Usage(_))
        ));
        assert!(matches!(
            parse(&["--corpsu", "x"]),
            Err(HarnessError::UnknownOption(option)) if option == "--corpsu"
        ));
    }

    #[test]
    fn bench_takes_engine_syntax_and_iterations() {
        assert_eq!(
            parse(&["bench", "horned-owl", "rdf-xml", "100"]).expect("parses"),
            Command::Bench(BenchRun {
                engine: BenchEngine::HornedOwl,
                syntax: BenchSyntax::RdfXml,
                iterations: 100
            })
        );
        assert!(matches!(
            parse(&["bench", "legra", "turtle", "1"]),
            Err(HarnessError::Usage(_))
        ));
    }

    #[test]
    fn help_version_and_notice_are_commands() {
        assert_eq!(parse(&["--help"]).expect("parses"), Command::Help);
        assert_eq!(parse(&["-V"]).expect("parses"), Command::Version);
        assert_eq!(parse(&["--notice"]).expect("parses"), Command::Notice);
    }
}
