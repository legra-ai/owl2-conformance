//! Syntax acceptance only: horned-pest (Functional and Manchester readers),
//! tree-sitter-owl-fn and tree-sitter-owl-ms (Functional and Manchester grammars) and snomed-owl (the SNOMED CT OWL
//! subset of Functional syntax; it parses one axiom per call).

use std::io::Cursor;

use horned_owl::io::ParserConfiguration;
use horned_owl::model::{RcAnnotatedComponent, RcStr};
use horned_owl::ontology::component_mapped::ComponentMappedOntology;

use super::corpus::Corpus;
use super::generated::{Generated, Written};
use super::guard::{Verdict, guarded, score};
use super::horned::{Syntax, same};
use crate::common::{Format, Report, Row};

type Ont = ComponentMappedOntology<RcStr, RcAnnotatedComponent>;

fn config() -> ParserConfiguration<RcStr> {
    let mut configuration = ParserConfiguration::default();
    configuration.local_only = true;
    configuration
}

/// Pushes the syntax-only rows.
pub fn push(report: &mut Report, corpus: &Corpus, generated: &Generated) {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let functional: Vec<Written> = corpus
        .subjects()
        .into_iter()
        .filter_map(|s| {
            s.rendering
                .functional
                .clone()
                .map(|text| Written { id: s.id, text })
        })
        .collect();
    let mut add = |format, name: &str, suite: &str, cases: Vec<(String, Verdict)>| {
        let outcomes = score(name, suite, cases);
        report.push(Row::scored(format, name, suite, &outcomes));
    };
    let pest_ofn = run(&functional, |text| {
        let (_, _): (Ont, _) = horned_pest::ofn::read(&mut Cursor::new(text.as_bytes()), config())
            .map_err(|e| format!("{e:?}"))?;
        Ok(())
    });
    add(
        Format::Functional,
        "horned-pest",
        "Functional parse",
        pest_ofn,
    );
    add(
        Format::Functional,
        "horned-pest",
        "Functional = reference",
        pest_agreement(corpus),
    );
    let fn_sitter = run(&functional, |text| {
        tree_sitter_document(text, tree_sitter_owl_fn::LANGUAGE.into())
    });
    add(
        Format::Functional,
        "tree-sitter-owl-fn",
        "Functional parse",
        fn_sitter,
    );
    let snomed = run(&functional, snomed_document);
    add(Format::Functional, "snomed-owl", "Functional parse", snomed);
    let pest_omn = run(&generated.manchester, |text| {
        let (_, _): (Ont, _) = horned_pest::omn::read(Cursor::new(text.as_bytes()), config())
            .map_err(|e| format!("{e:?}"))?;
        Ok(())
    });
    add(
        Format::Manchester,
        "horned-pest",
        "Manchester parse (written documents)",
        pest_omn,
    );
    let sitter = run(&generated.manchester, |text| {
        tree_sitter_document(text, tree_sitter_owl_ms::LANGUAGE.into())
    });
    add(
        Format::Manchester,
        "tree-sitter-owl-ms",
        "Manchester parse (written documents)",
        sitter,
    );
    unsupported(report);
    std::panic::set_hook(hook);
}

/// Rows for suites a syntax-only implementation cannot take.
fn unsupported(report: &mut Report) {
    let no_writer = "no writer";
    let no_model = "parser only; no ontology model to compare";
    for (format, name, suite, reason) in [
        (
            Format::Functional,
            "horned-pest",
            "Functional = reference",
            no_model,
        ),
        (
            Format::Functional,
            "horned-pest",
            "Functional writer round trip",
            no_writer,
        ),
        (
            Format::Functional,
            "tree-sitter-owl-fn",
            "Functional = reference",
            no_model,
        ),
        (
            Format::Functional,
            "tree-sitter-owl-fn",
            "Functional writer round trip",
            no_writer,
        ),
        (
            Format::Functional,
            "snomed-owl",
            "Functional = reference",
            no_model,
        ),
        (
            Format::Functional,
            "snomed-owl",
            "Functional writer round trip",
            no_writer,
        ),
        (
            Format::Manchester,
            "horned-pest",
            "Manchester writer round trip",
            no_writer,
        ),
        (
            Format::Manchester,
            "tree-sitter-owl-ms",
            "Manchester = reference",
            no_model,
        ),
        (
            Format::Manchester,
            "tree-sitter-owl-ms",
            "Manchester writer round trip",
            no_writer,
        ),
    ] {
        report.push(Row::unsupported(format, name, suite, reason));
    }
}

/// Check (b) for the horned-pest Functional reader: its ontology has the
/// components horned-owl reads from the RDF/XML reference.
fn pest_agreement(corpus: &Corpus) -> Vec<(String, Verdict)> {
    let mut cases = Vec::new(); // bounded: the pinned corpus
    for subject in corpus.subjects() {
        let (Some(functional), Some(rdf)) = (
            subject.rendering.functional.clone(),
            subject.rendering.rdf_xml.clone(),
        ) else {
            continue;
        };
        let verdict = guarded(move || {
            let reference = Syntax::RdfXml
                .read(&rdf)
                .map_err(|e| format!("reference: {e}"))?;
            let (ontology, _): (Ont, _) =
                horned_pest::ofn::read(&mut Cursor::new(functional.as_bytes()), config())
                    .map_err(|e| format!("{e:?}"))?;
            same(&reference, &ontology.into_iter().collect())
        });
        cases.push((subject.id, verdict));
    }
    cases
}

fn run(
    documents: &[Written],
    parse: impl Fn(&str) -> Verdict + Copy + Send + 'static,
) -> Vec<(String, Verdict)> {
    documents
        .iter()
        .map(|document| {
            let text = document.text.clone();
            (document.id.clone(), guarded(move || parse(&text)))
        })
        .collect()
}

fn tree_sitter_document(text: &str, language: tree_sitter::Language) -> Verdict {
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&language)
        .map_err(|e| format!("{e:?}"))?;
    let tree = parser
        .parse(text, None)
        .ok_or_else(|| "no tree".to_owned())?;
    if tree.root_node().has_error() {
        Err("syntax error node in the tree".to_owned())
    } else {
        Ok(())
    }
}

/// A Functional document passes when every axiom inside `Ontology(...)` is
/// accepted by snomed-owl.
fn snomed_document(text: &str) -> Verdict {
    let axioms = top_level_items(text)?;
    if axioms.is_empty() {
        return Err("no axiom".to_owned());
    }
    for axiom in axioms {
        snomed_owl::parse(&axiom).map_err(|e| format!("{e}"))?;
    }
    Ok(())
}

/// The axiom texts directly inside `Ontology(` ... `)`.
fn top_level_items(text: &str) -> Result<Vec<String>, String> {
    let start = text
        .find("Ontology(")
        .ok_or_else(|| "no Ontology(".to_owned())?
        + "Ontology(".len();
    let mut items = Vec::new(); // bounded: one test document
    let (mut depth, mut current, mut quoted, mut iri) = (0usize, String::new(), false, false);
    for character in text[start..].chars() {
        match character {
            '"' if !iri => quoted = !quoted,
            '<' if !quoted => iri = true,
            '>' if !quoted => iri = false,
            '(' if !quoted && !iri => depth += 1,
            ')' if !quoted && !iri => {
                if depth == 0 {
                    break;
                }
                depth -= 1;
            }
            _ => {}
        }
        if depth > 0 || !character.is_whitespace() {
            current.push(character);
        } else if !current.is_empty() {
            items.push(std::mem::take(&mut current));
        }
        if depth == 0 && character == ')' && !current.is_empty() {
            items.push(std::mem::take(&mut current));
        }
    }
    Ok(items
        .into_iter()
        .filter(|item| item.contains('('))
        .collect())
}
