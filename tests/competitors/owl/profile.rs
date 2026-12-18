//! horned-profile 7.1.0: OWL 2 DL, EL, QL and RL verdicts over the corpus.
//!
//! As in `REPORT.md` check (d), a case's verdict is taken over every ontology of
//! the case (premise, conclusion, non-conclusion, input) together with the
//! ontologies it imports, read from the normative RDF/XML rendering (the
//! Functional one when a role has no RDF/XML), and matches when it equals the
//! case's `test:species` / `test:profile` label. horned-profile is not in the
//! codec repositories' competitor-watch benches; it is recorded as an extra.

use horned_owl::model::{RcAnnotatedComponent, RcStr};
use horned_owl::ontology::component_mapped::ComponentMappedOntology;
use horned_profile::Profile;

use super::corpus::{Case, Corpus, Label};
use super::guard::{Verdict, guarded, score};
use super::horned::{Components, Syntax};
use crate::common::{Format, Report, Row};

const NAME: &str = "horned-profile";

/// The documents of one case, as owned text.
struct Documents {
    /// `(is_rdf_xml, text)` per role.
    roles: Vec<(bool, String)>,
    /// RDF/XML text of every ontology the case imports, transitively.
    imports: Vec<String>,
}

impl Documents {
    fn of(case: &Case, corpus: &Corpus) -> Self {
        let mut roles = Vec::new(); // bounded: at most four roles
        for rendering in case.roles.values() {
            match (&rendering.rdf_xml, &rendering.functional) {
                (Some(text), _) => roles.push((true, text.clone())),
                (None, Some(text)) => roles.push((false, text.clone())),
                (None, None) => {}
            }
        }
        let mut imports = Vec::new(); // bounded: a handful of imports per case
        let mut pending: Vec<&str> = case.imported.iter().map(String::as_str).collect();
        let mut seen: Vec<&str> = Vec::new(); // bounded: as above
        while let Some(iri) = pending.pop() {
            if seen.contains(&iri) {
                continue;
            }
            seen.push(iri);
            let Some(entry) = corpus.entry(iri) else {
                continue;
            };
            pending.extend(entry.imported.iter().map(String::as_str));
            for rendering in entry.roles.values() {
                if let Some(text) = &rendering.rdf_xml {
                    imports.push(text.clone());
                }
            }
        }
        Self { roles, imports }
    }

    /// The union of every ontology of the case and its imports.
    fn union(&self) -> Result<Components, String> {
        let mut union = Components::new(); // bounded: one test case
        for (is_rdf, text) in &self.roles {
            let syntax = if *is_rdf {
                Syntax::RdfXml
            } else {
                Syntax::Functional
            };
            union.extend(syntax.read(text)?);
        }
        for text in &self.imports {
            union.extend(Syntax::RdfXml.read(text)?);
        }
        if union.is_empty() && self.roles.is_empty() {
            return Err("the case has no ontology".to_owned());
        }
        Ok(union)
    }
}

fn profile_of(label: Label) -> Profile {
    match label {
        Label::Dl => Profile::OWL2DL,
        Label::El => Profile::EL,
        Label::Ql => Profile::QL,
        Label::Rl => Profile::RL,
    }
}

/// Pushes the horned-profile rows.
pub fn push(report: &mut Report, corpus: &Corpus) {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    for label in Label::ALL {
        let mut cases = Vec::new(); // bounded: the pinned corpus
        for case in corpus.approved() {
            let documents = Documents::of(case, corpus);
            let expected = case.expects(label);
            let verdict: Verdict = guarded(move || {
                let ontology: ComponentMappedOntology<RcStr, RcAnnotatedComponent> =
                    documents.union()?.into_iter().collect();
                let actual = horned_profile::check(&ontology, profile_of(label)).is_conformant();
                if actual == expected {
                    Ok(())
                } else {
                    Err(format!(
                        "{}: expected {expected}, horned-profile says {actual}",
                        label.name()
                    ))
                }
            });
            cases.push((case.local().to_owned(), verdict));
        }
        let suite = format!("{} verdict", label.name());
        let outcomes = score(NAME, &suite, cases);
        report.push(Row::scored(Format::Profile, NAME, &suite, &outcomes));
    }
    std::panic::set_hook(hook);
}
