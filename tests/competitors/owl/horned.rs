//! horned-owl 7.1.0 (and horned-pest 0.2.0): readers and writers for
//! Functional, OWL/XML, Manchester and RDF/XML over the corpus.

use std::io::Cursor;

use horned_owl::io::{ParserConfiguration, RDFParserConfiguration};
use horned_owl::model::{
    AnnotatedComponent, AnonymousIndividual, Build, ComponentKind, Kinded, RcAnnotatedComponent,
    RcStr,
};
use horned_owl::normalize::normalize;
use horned_owl::ontology::component_mapped::ComponentMappedOntology;
use horned_owl::visitor::mutable::{VisitMut, WalkMut};

use super::corpus::{Corpus, Subject};
use super::generated::Generated;
use super::guard::{Verdict, guarded, score};
use crate::common::{Format, Report, Row};

type Ont = ComponentMappedOntology<RcStr, RcAnnotatedComponent>;
pub type Components = Vec<AnnotatedComponent<RcStr>>;

/// A concrete syntax horned-owl reads and writes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Syntax {
    Functional,
    OwlXml,
    Manchester,
    RdfXml,
}

fn config() -> ParserConfiguration<RcStr> {
    let mut configuration = ParserConfiguration::default();
    configuration.local_only = true;
    configuration
}

fn error(error: impl std::fmt::Debug) -> String {
    format!("{error:?}")
}

fn components(ontology: Ont) -> Components {
    ontology.into_iter().collect()
}

impl Syntax {
    /// Reads a document with horned-owl's own reader.
    pub fn read(self, text: &str) -> Result<Components, String> {
        let mut input = Cursor::new(text.as_bytes());
        match self {
            Self::Functional => {
                let (ontology, _): (Ont, _) =
                    horned_owl::io::ofn::reader::read(&mut input, config()).map_err(error)?;
                Ok(components(ontology))
            }
            Self::OwlXml => {
                let (ontology, _): (Ont, _) =
                    horned_owl::io::owx::reader::read(&mut input, config()).map_err(error)?;
                Ok(components(ontology))
            }
            Self::Manchester => {
                let (ontology, _): (Ont, _) =
                    horned_owl::io::omn::reader::read(&mut input, config()).map_err(error)?;
                Ok(components(ontology))
            }
            Self::RdfXml => {
                let configuration = RDFParserConfiguration::from(config());
                let (ontology, _incomplete): (
                    horned_owl::io::rdf::reader::ConcreteRDFOntology<RcStr, RcAnnotatedComponent>,
                    _,
                ) = horned_owl::io::rdf::reader::read(&mut input, configuration).map_err(error)?;
                Ok(ontology.into_iter().collect())
            }
        }
    }

    /// Writes components with horned-owl's own writer.
    pub fn write(self, content: &Components) -> Result<String, String> {
        let ontology: Ont = content.iter().cloned().collect();
        let bytes: Vec<u8> = Vec::new();
        let bytes = match self {
            Self::Functional => horned_owl::io::ofn::writer::write(bytes, &ontology, None),
            Self::OwlXml => horned_owl::io::owx::writer::write(bytes, &ontology, None),
            Self::Manchester => horned_owl::io::omn::writer::write(bytes, &ontology, None),
            Self::RdfXml => horned_owl::io::rdf::writer::write(bytes, &ontology, None),
        }
        .map_err(error)?;
        String::from_utf8(bytes).map_err(error)
    }
}

/// Whether two ontologies carry the same components, modulo anonymous
/// individual labels (horned-owl's own normalisation); the ontology header is
/// not compared.
pub fn same(left: &Components, right: &Components) -> Result<(), String> {
    let strip = |content: &Components| -> Components {
        content
            .iter()
            .filter(|c| !matches!(c.kind(), ComponentKind::OntologyID | ComponentKind::DocIRI))
            .cloned()
            .collect()
    };
    let (left, right) = (strip(left), strip(right));
    // horned-owl's normalisation numbers anonymous individuals in an order that
    // depends on hash iteration, so a tie can fail an equal pair: an equal pair
    // modulo one shared anonymous label counts as equal, which keeps the result
    // deterministic.
    if normalize(left.clone()) == normalize(right.clone())
        || masked(left.clone()) == masked(right.clone())
    {
        return Ok(());
    }
    let missing = left.iter().find(|c| !right.contains(c));
    let extra = right.iter().find(|c| !left.contains(c));
    Err(format!(
        "components differ: missing {missing:?} extra {extra:?}"
    ))
}

/// The components with every anonymous individual replaced by one label, sorted.
fn masked(mut content: Components) -> Components {
    let build = Build::new();
    let mut walk: WalkMut<RcStr, _> = WalkMut::new(Mask(build.anon("")));
    walk.ontology_vec(&mut content);
    content.sort();
    content
}

struct Mask(AnonymousIndividual<RcStr>);

impl VisitMut<RcStr> for Mask {
    fn visit_anonymous_individual(&mut self, individual: &mut AnonymousIndividual<RcStr>) {
        *individual = self.0.clone();
    }
}

/// The scored rows of horned-owl.
pub fn push(report: &mut Report, corpus: &Corpus, generated: &Generated) {
    let subjects = corpus.subjects();
    let name = "horned-owl";
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut add = |format, suite: &str, cases: Vec<(String, Verdict)>| {
        let outcomes = score(name, suite, cases);
        report.push(Row::scored(format, name, suite, &outcomes));
    };
    add(
        Format::Functional,
        "Functional parse",
        parse_cases(&subjects, Syntax::Functional),
    );
    add(
        Format::Functional,
        "Functional = reference",
        agree_cases(&subjects, Syntax::Functional),
    );
    add(
        Format::Functional,
        "Functional writer round trip",
        trip_cases(&subjects, Syntax::Functional),
    );
    add(
        Format::OwlXml,
        "OWL/XML parse (written documents)",
        written_cases(&generated.owl_xml, Syntax::OwlXml),
    );
    add(
        Format::OwlXml,
        "OWL/XML = reference",
        agree_cases(&subjects, Syntax::OwlXml),
    );
    add(
        Format::OwlXml,
        "OWL/XML writer round trip",
        trip_cases(&subjects, Syntax::OwlXml),
    );
    add(
        Format::Manchester,
        "Manchester parse (written documents)",
        written_cases(&generated.manchester, Syntax::Manchester),
    );
    add(
        Format::Manchester,
        "Manchester = reference",
        agree_cases(&subjects, Syntax::Manchester),
    );
    add(
        Format::Manchester,
        "Manchester writer round trip",
        trip_cases(&subjects, Syntax::Manchester),
    );
    add(
        Format::Mapping,
        "RDF/XML read",
        parse_cases(&subjects, Syntax::RdfXml),
    );
    add(
        Format::Mapping,
        "RDF/XML writer round trip",
        trip_cases(&subjects, Syntax::RdfXml),
    );
    std::panic::set_hook(hook);
}

/// Check (a): every corpus rendering in `syntax` parses.
fn parse_cases(subjects: &[Subject<'_>], syntax: Syntax) -> Vec<(String, Verdict)> {
    let mut cases = Vec::new(); // bounded: the pinned corpus
    for subject in subjects {
        let text = match syntax {
            Syntax::Functional => &subject.rendering.functional,
            _ => &subject.rendering.rdf_xml,
        };
        if let Some(text) = text.clone() {
            cases.push((
                subject.id.clone(),
                guarded(move || syntax.read(&text).map(drop)),
            ));
        }
    }
    cases
}

/// Parse of documents our writers produced.
fn written_cases(
    documents: &[super::generated::Written],
    syntax: Syntax,
) -> Vec<(String, Verdict)> {
    documents
        .iter()
        .map(|document| {
            let text = document.text.clone();
            (
                document.id.clone(),
                guarded(move || syntax.read(&text).map(drop)),
            )
        })
        .collect()
}

/// Check (b): the Functional rendering, read (and, for the other syntaxes,
/// written and read back), has the components of the RDF/XML reference.
fn agree_cases(subjects: &[Subject<'_>], syntax: Syntax) -> Vec<(String, Verdict)> {
    let mut cases = Vec::new(); // bounded: the pinned corpus
    for subject in subjects {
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
            let mut content = Syntax::Functional.read(&functional)?;
            if syntax != Syntax::Functional {
                let text = syntax.write(&content).map_err(|e| format!("write: {e}"))?;
                content = syntax.read(&text).map_err(|e| format!("re-read: {e}"))?;
            }
            same(&reference, &content)
        });
        cases.push((subject.id.clone(), verdict));
    }
    cases
}

/// Check (c): the reference is written and read back unchanged. Roles whose
/// reference horned-owl cannot read are not counted (check (a) holds them).
fn trip_cases(subjects: &[Subject<'_>], syntax: Syntax) -> Vec<(String, Verdict)> {
    let mut cases = Vec::new(); // bounded: the pinned corpus
    for subject in subjects {
        let (rdf, functional) = (
            subject.rendering.rdf_xml.clone(),
            subject.rendering.functional.clone(),
        );
        let readable = guarded(move || match (rdf, functional) {
            (Some(text), _) => Syntax::RdfXml.read(&text).map(drop),
            (None, Some(text)) => Syntax::Functional.read(&text).map(drop),
            (None, None) => Err("no rendering".to_owned()),
        });
        if readable.is_err() {
            continue;
        }
        let (rdf, functional) = (
            subject.rendering.rdf_xml.clone(),
            subject.rendering.functional.clone(),
        );
        let verdict = guarded(move || {
            let reference = match (rdf, functional) {
                (Some(text), _) => Syntax::RdfXml.read(&text)?,
                (None, Some(text)) => Syntax::Functional.read(&text)?,
                (None, None) => return Err("no rendering".to_owned()),
            };
            let text = syntax
                .write(&reference)
                .map_err(|e| format!("write: {e}"))?;
            let back = syntax.read(&text).map_err(|e| format!("re-read: {e}"))?;
            same(&reference, &back)
        });
        cases.push((subject.id.clone(), verdict));
    }
    cases
}
