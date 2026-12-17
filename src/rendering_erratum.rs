//! Errata detected by comparing one rendering with the normative RDF/XML
//! rendering of the same ontology.

use std::convert::Infallible;

use iri_rfc3987::Iri;
use owl_rdf_mapping::{CancellationToken, Limits, TripleSink, emit_axiom};
use owl_structural_model::Axiom;
use rdf_structural_model::{Subject, Term, Triple};

use crate::erratum::Erratum;
use crate::graph::Graph;
use crate::ontology::ParsedOntology;

/// Scope of the blank nodes of probe mappings; never compared.
const PROBE_SCOPE: &str = "urn:owl2-conformance:probe";

/// Discards the triples of a probe mapping; only the root is kept.
struct Discard;

impl TripleSink for Discard {
    type Error = Infallible;

    async fn emit(&mut self, _triple: Triple) -> Result<(), Self::Error> {
        Ok(())
    }
}

impl Erratum {
    /// The erratum explaining why `rendering` differs from `normative`, the
    /// ontology mapped from the RDF/XML `graph`: the rendering only lacks
    /// declarations, or only adds axioms whose ground main triple the graph
    /// does not contain.
    pub(crate) async fn of_rendering(
        normative: &ParsedOntology,
        rendering: &ParsedOntology,
        graph: Option<&Graph>,
    ) -> Option<Self> {
        let graph = graph?;
        if normative.id() != rendering.id() {
            return None;
        }
        let missing = normative.axioms_absent_from(rendering);
        let extra = rendering.axioms_absent_from(normative);
        match (missing.is_empty(), extra.is_empty()) {
            (false, true) => missing
                .iter()
                .all(|axiom| matches!(axiom, Axiom::Declaration { .. }))
                .then_some(Self::RenderingOmitsDeclaration),
            (true, false) => {
                for axiom in extra {
                    if graph.has_ground_root_of(axiom).await != Some(false) {
                        return None;
                    }
                }
                Some(Self::RenderingAddsAxiom)
            }
            _ => None,
        }
    }
}

impl Graph {
    /// Whether this graph contains the main triple of `axiom`; `None` when
    /// the axiom has no forward mapping or its main triple has a blank node.
    async fn has_ground_root_of(&self, axiom: &Axiom) -> Option<bool> {
        let scope = Iri::parse_owned(PROBE_SCOPE.to_owned()).ok()?;
        let root = emit_axiom(
            axiom,
            scope,
            &Limits::default(),
            &CancellationToken::default(),
            &mut Discard,
        )
        .await
        .ok()?;
        let ground = matches!(root.subject(), Subject::Iri(_))
            && !matches!(root.object(), Term::BlankNode(_));
        ground.then(|| self.triples().contains(&root))
    }
}
