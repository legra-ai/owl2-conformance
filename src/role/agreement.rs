//! Check (b): every rendering of a role gives the structural ontology of
//! its reference. Besides the corpus renderings, the role's Functional
//! ontology is written in OWL/XML, Manchester, Turtle and both forms of
//! OWL/JSON and read back, so every syntax is compared with the normative RDF/XML mapping.

use iri_rfc3987::Iri;

use super::RoleDocuments;
use crate::erratum::Erratum;
use crate::imports::ImportedDeclarations;
use crate::ontology::ParsedOntology;
use crate::outcome::Check;
use crate::read::{DocumentScope, Parsed};
use crate::syntax::Syntax;
use crate::write::RoundTrip;

const SINGLE: Check = Check::NotApplicable("single rendering, nothing to compare");

impl RoleDocuments {
    /// The syntaxes written from the Functional rendering; the corpus
    /// gives Functional and RDF/XML.
    const WRITTEN: [Syntax; 5] = [
        Syntax::OwlXml,
        Syntax::Manchester,
        Syntax::Turtle,
        Syntax::OwlJsonLines,
        Syntax::OwlJsonPretty,
    ];

    /// Write the role's Functional ontology in every syntax the corpus does
    /// not render it in, and read each back (a Turtle graph is
    /// reverse-mapped under `declarations`).
    pub(crate) async fn add_written(
        &mut self,
        scope: &DocumentScope,
        mapping: &Iri<String>,
        declarations: &ImportedDeclarations,
    ) {
        let Some(source) = self.functional().cloned() else {
            return;
        };
        for syntax in Self::WRITTEN {
            let trip = syntax
                .round_trip(&source, scope, mapping, declarations)
                .await;
            match trip {
                RoundTrip::Written { actual, .. } => match *actual {
                    Parsed::Ontology(ontology) => self.written.push((syntax, *ontology)),
                    Parsed::Graph(_) => self.unwritten.push((
                        syntax,
                        Check::Fail("read back an unmapped graph".to_owned()),
                    )),
                },
                RoundTrip::WriteFailed(failure) => self.unwritten.push((
                    syntax,
                    failure.limit().map_or_else(
                        || Check::Fail(format!("write: {}", failure.message())),
                        Check::Erratum,
                    ),
                )),
                RoundTrip::ReadFailed(failure) => self
                    .unwritten
                    .push((syntax, Check::Fail(format!("re-read: {}", failure.0)))),
                RoundTrip::MappingFailed(failure) => {
                    self.unmapped_written.push((syntax, failure));
                }
            }
        }
    }

    fn functional(&self) -> Option<&ParsedOntology> {
        self.ontologies
            .iter()
            .find(|(syntax, _)| *syntax == Syntax::Functional)
            .map(|(_, ontology)| ontology)
    }

    /// (b): one check per rendering other than the reference.
    pub(crate) async fn agreements(&self) -> Vec<(Syntax, Check)> {
        // bounded: at most seven syntaxes per role
        let mut checks: Vec<(Syntax, Check)> = Vec::new();
        let corpus = self.ontologies.len() + self.unmapped.len();
        let renderings =
            corpus + self.written.len() + self.unwritten.len() + self.unmapped_written.len();
        if renderings < 2 {
            return vec![(Syntax::RdfXml, SINGLE)];
        }
        for (syntax, failure) in &self.unmapped {
            let check = if corpus < 2 {
                SINGLE
            } else if self.omits_declarations(*syntax).await {
                Check::Erratum(Erratum::RenderingOmitsDeclaration)
            } else if let Some(erratum) = self.repairs_to_agreement(*syntax).await {
                Check::Erratum(erratum)
            } else {
                Check::Fail(format!("{syntax} does not map to OWL: {failure}"))
            };
            checks.push((*syntax, check));
        }
        checks.extend(self.unwritten.iter().cloned());
        let Some((reference_syntax, reference)) = self.reference() else {
            return checks;
        };
        let mut source_erratum = None;
        for (syntax, other) in &self.ontologies {
            if syntax == reference_syntax {
                continue;
            }
            let check = self
                .compare(*reference_syntax, reference, *syntax, other)
                .await;
            if let (Syntax::Functional, Check::Erratum(erratum)) = (syntax, &check) {
                source_erratum = Some(*erratum);
            }
            checks.push((*syntax, check));
        }
        for (syntax, failure) in &self.unmapped_written {
            let check = match source_erratum {
                // A graph of an ontology that omits a declaration does not
                // map (Mapping §3.1.3): the source's erratum, reproduced.
                Some(erratum @ Erratum::RenderingOmitsDeclaration) => Check::Erratum(erratum),
                _ => Check::Fail(format!("re-map: {failure}")),
            };
            checks.push((*syntax, check));
        }
        for (syntax, other) in &self.written {
            let mut check = self
                .compare(*reference_syntax, reference, *syntax, other)
                .await;
            if let (Check::Fail(_), Some(erratum), Some(source)) =
                (&check, source_erratum, self.functional())
                && Self::reproduces(*syntax, source, other)
            {
                check = Check::Erratum(erratum);
            }
            checks.push((*syntax, check));
        }
        checks
    }

    /// The erratum of the unmapped `syntax` rendering when its graph has a
    /// documented malformation (`ERRATA.md`, malformed RDF/XML graphs) and,
    /// once repaired, gives the ontology of every mapped rendering. The
    /// refusal itself stands; the erratum explains it.
    async fn repairs_to_agreement(&self, syntax: Syntax) -> Option<Erratum> {
        let (repaired, erratum) = self.repaired(syntax).await?;
        self.ontologies
            .iter()
            .all(|(_, other)| repaired.structural_difference(other).is_none())
            .then_some(erratum)
    }

    /// Whether `written` is the Functional `source` read back, up to the
    /// documented limits of `syntax`: it then differs from the reference
    /// exactly as its source does.
    fn reproduces(syntax: Syntax, source: &ParsedOntology, written: &ParsedOntology) -> bool {
        source.structural_difference(written).is_none()
            || (syntax == Syntax::Manchester && source.agrees_in_manchester(written))
    }

    async fn compare(
        &self,
        reference_syntax: Syntax,
        reference: &ParsedOntology,
        syntax: Syntax,
        other: &ParsedOntology,
    ) -> Check {
        let Some(difference) = reference.structural_difference(other) else {
            return Check::Pass;
        };
        if syntax == Syntax::Manchester && reference.agrees_in_manchester(other) {
            return Check::Pass;
        }
        let graph = self
            .rdf_xml_graph()
            .filter(|_| reference_syntax == Syntax::RdfXml);
        match Erratum::of_rendering(reference, other, graph).await {
            Some(erratum) => Check::Erratum(erratum),
            None => Check::Fail(format!("{reference_syntax} vs {syntax}: {difference}")),
        }
    }
}
