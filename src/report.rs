//! Pass-count tables for checks (a)-(d).

use std::collections::BTreeMap;
use std::fmt::{self, Write as _};

use crate::erratum::Erratum;
use crate::label::Label;
use crate::outcome::{CaseOutcome, Check};
use crate::syntax::Syntax;
use crate::test_case::TestCaseId;

/// Pass, fail, erratum, undecided and blocked counts.
#[derive(Debug, Default, Clone, Copy)]
struct Tally {
    pass: usize,
    fail: usize,
    blocked: usize,
    erratum: usize,
    undecided: usize,
}

impl Tally {
    fn add(&mut self, check: &Check) {
        match check {
            Check::Pass => self.pass += 1,
            Check::Fail(_) => self.fail += 1,
            Check::Blocked(_) => self.blocked += 1,
            Check::Erratum(_) => self.erratum += 1,
            Check::Undecided(_) => self.undecided += 1,
            Check::NotApplicable(_) => {}
        }
    }
}

impl fmt::Display for Tally {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let total = self.pass + self.fail + self.blocked + self.erratum + self.undecided;
        write!(
            formatter,
            "{} / {} | {} | {} | {} | {}",
            self.pass, total, self.fail, self.erratum, self.undecided, self.blocked
        )
    }
}

/// The aggregated report over every approved case.
#[derive(Default)]
pub(crate) struct Report {
    cases: usize,
    parses: BTreeMap<Syntax, Tally>,
    agreements: BTreeMap<Syntax, Tally>,
    round_trips: BTreeMap<Syntax, Tally>,
    verdicts: BTreeMap<Label, Tally>,
    failures: Vec<(TestCaseId, String)>, // bounded: one line per failing check of the fixed corpus
    undecided: Vec<(TestCaseId, String)>, // bounded: one line per undecided check of the fixed corpus
    blocked: BTreeMap<&'static str, usize>,
    not_applicable: BTreeMap<&'static str, usize>,
    errata: BTreeMap<Erratum, usize>,
}

impl Report {
    pub(crate) fn add(&mut self, id: &TestCaseId, outcome: &CaseOutcome) {
        self.cases += 1;
        for (role, syntax, check) in &outcome.parses {
            self.parses.entry(*syntax).or_default().add(check);
            self.record(id, check, || format!("(a) {syntax} {role}"));
        }
        for (role, syntax, check) in &outcome.agreements {
            if !matches!(check, Check::NotApplicable(_)) {
                self.agreements.entry(*syntax).or_default().add(check);
            }
            self.record(id, check, || format!("(b) {syntax} {role}"));
        }
        for (role, syntax, check) in &outcome.round_trips {
            self.round_trips.entry(*syntax).or_default().add(check);
            self.record(id, check, || format!("(c) {syntax} writer {role}"));
        }
        for (label, check) in &outcome.verdicts {
            self.verdicts.entry(*label).or_default().add(check);
            self.record(id, check, || format!("(d) {label}"));
        }
    }

    fn record(&mut self, id: &TestCaseId, check: &Check, subject: impl FnOnce() -> String) {
        match check {
            Check::Fail(reason) => {
                let mut line = format!("{}: {reason}", subject());
                line.truncate(400);
                self.failures.push((id.clone(), line));
            }
            Check::Undecided(reason) => {
                let mut line = format!("{}: {reason}", subject());
                line.truncate(400);
                self.undecided.push((id.clone(), line));
            }
            Check::Blocked(reason) => *self.blocked.entry(reason).or_default() += 1,
            Check::Erratum(erratum) => *self.errata.entry(*erratum).or_default() += 1,
            Check::NotApplicable(reason) => *self.not_applicable.entry(reason).or_default() += 1,
            Check::Pass => {}
        }
    }

    /// Render the report as Markdown.
    pub(crate) fn markdown(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "Approved test cases: {}\n", self.cases);
        let _ = writeln!(
            out,
            "Columns: pass / total | fail | erratum | undecided | blocked\n"
        );
        let _ = writeln!(
            out,
            "## (a) Parse, per syntax\n\n| Syntax | Result |\n| --- | --- |"
        );
        for (syntax, tally) in &self.parses {
            let _ = writeln!(out, "| {syntax} | {tally} |");
        }
        let _ = writeln!(
            out,
            "\n## (b) Renderings agree with the reference, per syntax\n\n| Rendering | Result |\n| --- | --- |"
        );
        for (syntax, tally) in &self.agreements {
            let _ = writeln!(out, "| {syntax} | {tally} |");
        }
        let _ = writeln!(
            out,
            "\n## (c) Writer round trip, per syntax\n\n| Writer | Result |\n| --- | --- |"
        );
        for (syntax, tally) in &self.round_trips {
            let _ = writeln!(out, "| {syntax} | {tally} |");
        }
        let _ = writeln!(
            out,
            "\n## (d) Profile verdicts, per label\n\n| Label | Result |\n| --- | --- |"
        );
        for (label, tally) in &self.verdicts {
            let _ = writeln!(out, "| {label} | {tally} |");
        }
        let _ = writeln!(out, "\n## Errata (see ERRATA.md)\n");
        for (erratum, count) in &self.errata {
            let _ = writeln!(out, "- {count}: {erratum}");
        }
        let _ = writeln!(
            out,
            "\n## Undecided (no violation found, but a check could not finish)\n"
        );
        for (id, line) in &self.undecided {
            let _ = writeln!(out, "- `{id}` {}", line.replace('\n', " "));
        }
        let _ = writeln!(out, "\n## Blocked checks\n");
        for (reason, count) in &self.blocked {
            let _ = writeln!(out, "- {count}: {reason}");
        }
        let _ = writeln!(out, "\n## Not applicable (not counted)\n");
        for (reason, count) in &self.not_applicable {
            let _ = writeln!(out, "- {count}: {reason}");
        }
        let _ = writeln!(out, "\n## Failures\n");
        for (id, line) in &self.failures {
            let _ = writeln!(out, "- `{id}` {}", line.replace('\n', " "));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_undecided_verdict_has_its_own_column_and_section() {
        let id = TestCaseId::new("http://owl.semanticweb.org/id/Some-2Dcase".to_owned());
        let mut outcome = CaseOutcome::default();
        outcome.verdicts.push((
            Label::El,
            Check::Undecided("EL: ElChainRanges gave up after 1 work units".to_owned()),
        ));
        outcome.verdicts.push((Label::Ql, Check::Pass));
        let mut report = Report::default();
        report.add(&id, &outcome);
        let markdown = report.markdown();
        // pass / total | fail | erratum | undecided | blocked
        assert!(
            markdown.contains("| EL | 0 / 1 | 0 | 0 | 1 | 0 |"),
            "{markdown}"
        );
        assert!(
            markdown.contains("| QL | 1 / 1 | 0 | 0 | 0 | 0 |"),
            "{markdown}"
        );
        assert!(
            markdown.contains(
                "## Undecided (no violation found, but a check could not finish)\n\n\
                 - `Some-2Dcase` (d) EL: EL: ElChainRanges gave up after 1 work units\n"
            ),
            "{markdown}"
        );
        assert!(markdown.ends_with("## Failures\n\n"), "{markdown}");
    }
}
