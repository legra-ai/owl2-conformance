//! Shared harness types: fixture lookup, result rows and the report writer.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Where the generated tables live.
const DOCUMENT: &str = "docs/competitors.md";
/// Where every failed case id is listed (diff-able, not prose).
const FAILURES: &str = "docs/competitors-failures.tsv";

/// The format whose matrix a row belongs to; the marker name in the document.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Format {
    /// N-Triples and N-Quads.
    Line,
    /// Turtle and TriG.
    Turtle,
    /// RDF/XML.
    RdfXml,
    /// JSON-LD.
    JsonLd,
    /// RDFa.
    Rdfa,
    /// OWL Functional-Style Syntax.
    Functional,
    /// OWL/XML.
    OwlXml,
    /// OWL Manchester Syntax.
    Manchester,
    /// The OWL 2 to RDF mapping.
    Mapping,
    /// OWL 2 profile validation.
    Profile,
}

impl Format {
    /// The marker name used in `docs/competitors.md`.
    pub fn marker(self) -> &'static str {
        match self {
            Self::Line => "line",
            Self::Turtle => "turtle",
            Self::RdfXml => "rdfxml",
            Self::JsonLd => "jsonld",
            Self::Rdfa => "rdfa",
            Self::Functional => "functional",
            Self::OwlXml => "owlxml",
            Self::Manchester => "manchester",
            Self::Mapping => "mapping",
            Self::Profile => "profile",
        }
    }
}

/// One implementation's result on one suite.
pub struct Row {
    pub format: Format,
    /// Implementation name, e.g. `oxttl`; our codec rows are marked `ours`.
    pub implementation: String,
    /// Locked version from `Cargo.lock` (see [`locked_version`]).
    pub version: String,
    /// Column title: the suite, e.g. `Turtle 1.1 syntax`.
    pub suite: String,
    pub pass: usize,
    pub total: usize,
    /// Ids of the failed cases, for `docs/competitors-failures.tsv`.
    pub failed: Vec<String>,
    /// `Some(reason)` when the implementation cannot take part in this suite
    /// (renders as `n/a`); `pass`/`total` are then ignored.
    pub not_applicable: Option<String>,
    /// Marks our own codec; its row is listed first.
    pub ours: bool,
}

impl Row {
    /// A scored row.
    pub fn scored(format: Format, implementation: &str, suite: &str, outcomes: &Outcomes) -> Self {
        Self {
            format,
            implementation: implementation.to_owned(),
            version: locked_version(implementation),
            suite: suite.to_owned(),
            pass: outcomes.pass,
            total: outcomes.total,
            failed: outcomes.failed.clone(),
            not_applicable: None,
            ours: false,
        }
    }

    /// A row for an implementation that cannot run this suite.
    pub fn unsupported(format: Format, implementation: &str, suite: &str, reason: &str) -> Self {
        Self {
            format,
            implementation: implementation.to_owned(),
            version: locked_version(implementation),
            suite: suite.to_owned(),
            pass: 0,
            total: 0,
            failed: Vec::new(),
            not_applicable: Some(reason.to_owned()),
            ours: false,
        }
    }

    /// Marks the row as our own codec.
    pub fn ours(mut self) -> Self {
        self.ours = true;
        self
    }
}

/// Accumulates pass/total and failed ids for one implementation on one suite.
#[derive(Default)]
pub struct Outcomes {
    pub pass: usize,
    pub total: usize,
    pub failed: Vec<String>,
}

impl Outcomes {
    /// Records one case.
    pub fn record(&mut self, id: &str, passed: bool) {
        self.total += 1;
        if passed {
            self.pass += 1;
        } else {
            self.failed.push(id.to_owned());
        }
    }
}

/// The locked version of a package in this harness's `Cargo.lock`.
///
/// When several versions are locked (a transitive dependency of another
/// competitor), the highest is the one the harness depends on directly.
/// An unknown package yields `?`, which shows up in the diff.
pub fn locked_version(package: &str) -> String {
    let lock = include_str!("../../Cargo.lock");
    let header = format!("name = \"{package}\"");
    let mut versions: Vec<(Vec<u64>, String)> = Vec::new();
    let mut lines = lock.lines();
    while let Some(line) = lines.next() {
        if line != header {
            continue;
        }
        if let Some(version) = lines.next().and_then(|l| l.strip_prefix("version = \"")) {
            let version = version.trim_end_matches('"').to_owned();
            let key = version
                .split(['.', '-', '+'])
                .map(|part| part.parse().unwrap_or(0))
                .collect();
            versions.push((key, version));
        }
    }
    versions.sort();
    versions
        .pop()
        .map_or_else(|| "?".to_owned(), |(_, version)| version)
}

/// The directory holding one checkout per codec repository.
pub struct Fixtures {
    root: PathBuf,
}

impl Fixtures {
    /// Reads `OWL2_FIXTURES`; defaults to the sibling checkouts under `~/Work`.
    pub fn from_env() -> Result<Self, String> {
        let root = std::env::var_os("OWL2_FIXTURES")
            .map(PathBuf::from)
            .ok_or_else(|| "set OWL2_FIXTURES to the directory of codec checkouts".to_owned())?;
        if root.is_dir() {
            Ok(Self { root })
        } else {
            Err(format!("{} is not a directory", root.display()))
        }
    }

    /// A path inside a codec repository checkout, e.g. `("rdf-line-codec", "tests/fixtures/w3c")`.
    pub fn path(&self, repository: &str, inside: &str) -> PathBuf {
        self.root.join(repository).join(inside)
    }
}

/// Every result of one run.
pub struct Report {
    rows: Vec<Row>,
}

impl Report {
    pub fn new() -> Self {
        Self { rows: Vec::new() }
    }

    pub fn push(&mut self, row: Row) {
        self.rows.push(row);
    }

    /// Renders one format's table: our rows first, suites as columns.
    fn table(&self, format: Format) -> String {
        let rows: Vec<&Row> = self
            .rows
            .iter()
            .filter(|row| row.format == format)
            .collect();
        let mut suites: Vec<&str> = Vec::new();
        let mut implementations: Vec<(&str, &str, bool)> = Vec::new();
        for row in &rows {
            if !suites.contains(&row.suite.as_str()) {
                suites.push(&row.suite);
            }
            if !implementations
                .iter()
                .any(|(name, ..)| *name == row.implementation)
            {
                implementations.push((&row.implementation, &row.version, row.ours));
            }
        }
        implementations.sort_by_key(|(_, _, ours)| !*ours);
        let mut out = String::from("| Implementation | Version |");
        let mut rule = String::from("| --- | --- |");
        for suite in &suites {
            let _ = write!(out, " {suite} |");
            rule.push_str(" --- |");
        }
        out.push('\n');
        out.push_str(&rule);
        out.push('\n');
        for (name, version, ours) in implementations {
            let label = if ours {
                format!("**{name}** (ours)")
            } else {
                name.to_owned()
            };
            let _ = write!(out, "| {label} | {version} |");
            for suite in &suites {
                let cell = rows
                    .iter()
                    .find(|r| r.implementation == name && r.suite == *suite);
                let text = match cell {
                    None => "-".to_owned(),
                    Some(row) if row.not_applicable.is_some() => "n/a".to_owned(),
                    Some(row) => format!("{} / {}", row.pass, row.total),
                };
                let _ = write!(out, " {text} |");
            }
            out.push('\n');
        }
        out
    }

    /// Replaces every `<!-- compliance:NAME -->` region and writes the failure list,
    /// or, without `write`, fails when either differs from what is committed.
    pub fn publish(&self, write: bool) -> Result<(), String> {
        let mut document =
            std::fs::read_to_string(DOCUMENT).map_err(|e| format!("{DOCUMENT}: {e}"))?;
        let mut formats: Vec<Format> = self.rows.iter().map(|row| row.format).collect();
        formats.sort();
        formats.dedup();
        for format in formats {
            document = replace_region(&document, format.marker(), &self.table(format))?;
        }
        let mut failures = String::from("format\timplementation\tsuite\tcase\n");
        for row in &self.rows {
            for case in &row.failed {
                let _ = writeln!(
                    failures,
                    "{}\t{}\t{}\t{case}",
                    row.format.marker(),
                    row.implementation,
                    row.suite
                );
            }
        }
        if write {
            std::fs::write(DOCUMENT, document).map_err(|e| e.to_string())?;
            std::fs::write(FAILURES, failures).map_err(|e| e.to_string())?;
            return Ok(());
        }
        let committed_document = std::fs::read_to_string(DOCUMENT).map_err(|e| e.to_string())?;
        let committed_failures = std::fs::read_to_string(FAILURES).unwrap_or_default();
        if committed_document != document || committed_failures != failures {
            report_difference(DOCUMENT, &committed_document, &document);
            report_difference(FAILURES, &committed_failures, &failures);
            return Err("compliance tables are stale: rerun with -- --write and commit".to_owned());
        }
        Ok(())
    }
}

fn replace_region(document: &str, name: &str, table: &str) -> Result<String, String> {
    let begin = format!("<!-- compliance:{name} -->");
    let end = format!("<!-- /compliance:{name} -->");
    let start = document
        .find(&begin)
        .ok_or_else(|| format!("missing marker {begin}"))?
        + begin.len();
    let stop = document
        .find(&end)
        .ok_or_else(|| format!("missing marker {end}"))?;
    Ok(format!(
        "{}\n{}{}",
        &document[..start],
        table,
        &document[stop..]
    ))
}

/// Reads a file as bytes, panicking with the path on failure (fixtures are pinned).
pub fn read(path: &Path) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Prints the first differing lines of a committed file and its regeneration.
fn report_difference(name: &str, committed: &str, generated: &str) {
    let committed: Vec<&str> = committed.lines().collect();
    let generated: Vec<&str> = generated.lines().collect();
    let mut shown = 0;
    for index in 0..committed.len().max(generated.len()) {
        let old = committed.get(index).copied().unwrap_or("<missing>");
        let new = generated.get(index).copied().unwrap_or("<missing>");
        if old != new && shown < 20 {
            eprintln!(
                "{name}:{}\n  committed: {old}\n  generated: {new}",
                index + 1
            );
            shown += 1;
        }
    }
}
