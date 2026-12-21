//! Our own codecs: the rows are the results of this repository's conformance
//! binary (the very run that produces `REPORT.md`), so they match it exactly.

use std::process::Command;

use crate::common::{Format, Outcomes, Report, Row};

/// The conformance binary is built by a nested `cargo run`, not taken from this
/// test target: the target's dev-dependencies unify features across the
/// dependency graph and would change the codecs the binary links.
const BINARY: &str = "cargo run --locked --release --quiet --bin owl2-conformance";
const MANIFEST: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/corpus/owl2-testcases-all.rdf");

/// The package names of our codecs, for the row labels.
const FUNCTIONAL: &str = "owl-functional-codec";
const OWL_XML: &str = "owl-xml-codec";
const MANCHESTER: &str = "owl-manchester-codec";
const OWL_JSON: &str = "owl-json-codec";
const MAPPING: &str = "owl-rdf-mapping";
const PROFILE: &str = "owl-profile-validator";

/// One `| name | pass / total | fail | erratum | undecided | blocked |` line of the report.
struct Tally {
    pass: usize,
    total: usize,
}

/// The report of the conformance binary.
struct Conformance {
    text: String,
}

impl Conformance {
    fn run() -> Result<Self, String> {
        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let output = Command::new(cargo)
            .args([
                "run",
                "--locked",
                "--release",
                "--quiet",
                "--bin",
                "owl2-conformance",
                "--",
            ])
            .arg(MANIFEST)
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .map_err(|e| format!("cannot run {BINARY}: {e}"))?;
        if !output.status.success() {
            return Err(format!(
                "{BINARY} failed: {}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }
        let text = String::from_utf8_lossy(&output.stdout).into_owned();
        Ok(Self { text })
    }

    /// The tally of `name` in the section whose heading starts with `section`.
    fn tally(&self, section: &str, name: &str) -> Result<Tally, String> {
        let mut inside = false;
        for line in self.text.lines() {
            if line.starts_with("## ") {
                inside = line.starts_with(&format!("## {section}"));
                continue;
            }
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            if inside && cells.get(1) == Some(&name) {
                let (pass, total) = cells
                    .get(2)
                    .and_then(|cell| cell.split_once('/'))
                    .ok_or_else(|| format!("{section} {name}: malformed line {line}"))?;
                let number = |text: &str| text.trim().parse::<usize>().map_err(|e| e.to_string());
                return Ok(Tally {
                    pass: number(pass)?,
                    total: number(total)?,
                });
            }
        }
        Err(format!("{section} {name}: not in the report"))
    }

    /// The failed case ids of check `(x) name` (errata are not failures).
    fn failures(&self, check: &str) -> Vec<String> {
        let mut ids = Vec::new();
        let mut inside = false;
        for line in self.text.lines() {
            if line.starts_with("## ") {
                inside = line == "## Failures";
                continue;
            }
            if let Some(rest) = line.strip_prefix("- `").filter(|_| inside)
                && let Some((id, tail)) = rest.split_once("` ")
                && tail.starts_with(check)
            {
                ids.push(id.to_owned());
            }
        }
        ids
    }

    fn outcomes(&self, section: &str, name: &str, check: &str) -> Result<Outcomes, String> {
        let tally = self.tally(section, name)?;
        Ok(Outcomes {
            pass: tally.pass,
            total: tally.total,
            failed: self.failures(check),
        })
    }
}

/// Pushes our rows; a failure to run the binary is a harness failure.
pub fn push(report: &mut Report) {
    let conformance = match Conformance::run() {
        Ok(conformance) => conformance,
        Err(error) => panic!("{error}"),
    };
    let mut add = |format, package: &str, suite: &str, heading: &str, name: &str, check: &str| {
        match conformance.outcomes(heading, name, check) {
            Ok(outcomes) => report.push(Row::scored(format, package, suite, &outcomes).ours()),
            Err(error) => panic!("{error}"),
        }
    };
    let parse = "(a) Parse";
    let agree = "(b) Renderings";
    let trip = "(c) Writer";
    add(
        Format::Functional,
        FUNCTIONAL,
        "Functional parse",
        parse,
        "Functional",
        "(a) Functional",
    );
    add(
        Format::Functional,
        FUNCTIONAL,
        "Functional = reference",
        agree,
        "Functional",
        "(b) Functional",
    );
    add(
        Format::Functional,
        FUNCTIONAL,
        "Functional writer round trip",
        trip,
        "Functional",
        "(c) Functional",
    );
    add(
        Format::OwlXml,
        OWL_XML,
        "OWL/XML = reference",
        agree,
        "OWL/XML",
        "(b) OWL/XML",
    );
    add(
        Format::OwlXml,
        OWL_XML,
        "OWL/XML writer round trip",
        trip,
        "OWL/XML",
        "(c) OWL/XML",
    );
    add(
        Format::Manchester,
        MANCHESTER,
        "Manchester = reference",
        agree,
        "Manchester",
        "(b) Manchester",
    );
    add(
        Format::Manchester,
        MANCHESTER,
        "Manchester writer round trip",
        trip,
        "Manchester",
        "(c) Manchester",
    );
    for (suite, heading, check) in [
        ("= reference", agree, "(b)"),
        ("writer round trip", trip, "(c)"),
    ] {
        for form in ["OWL/JSON (.owjl)", "OWL/JSON (.owj)"] {
            add(
                Format::OwlJson,
                OWL_JSON,
                &format!("{form} {suite}"),
                heading,
                form,
                &format!("{check} {form}"),
            );
        }
    }
    add(
        Format::Mapping,
        MAPPING,
        "RDF/XML read",
        parse,
        "RDF/XML",
        "(a) RDF/XML",
    );
    add(
        Format::Mapping,
        MAPPING,
        "RDF/XML writer round trip",
        trip,
        "RDF/XML",
        "(c) RDF/XML",
    );
    for label in ["DL", "EL", "QL", "RL"] {
        let suite = format!("{label} verdict");
        add(
            Format::Profile,
            PROFILE,
            &suite,
            "(d) Profile",
            label,
            &format!("(d) {label}"),
        );
    }
    for (format, package, suite) in [
        (Format::OwlXml, OWL_XML, "OWL/XML parse (written documents)"),
        (
            Format::Manchester,
            MANCHESTER,
            "Manchester parse (written documents)",
        ),
    ] {
        let reason = "the corpus holds no such rendering; covered by the writer round trip";
        report.push(Row::unsupported(format, package, suite, reason).ours());
    }
}
