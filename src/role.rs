//! The documents parsed from one role of a test case, and check (b).

use crate::erratum::Erratum;
use crate::graph::Graph;
use crate::imports::ImportedDeclarations;
use crate::mapping::MappingFailure;
use crate::normative::Normative;
use crate::ontology::ParsedOntology;
use crate::outcome::Check;
use crate::syntax::Syntax;

/// The documents parsed from one role of a test case.
#[derive(Default)]
pub(crate) struct RoleDocuments {
    ontologies: Vec<(Syntax, ParsedOntology)>, // bounded: at most five syntaxes
    graphs: Vec<(Syntax, Graph)>,              // bounded: at most five syntaxes
    /// RDF renderings whose graph did not map to an ontology.
    unmapped: Vec<(Syntax, MappingFailure)>, // bounded: at most five syntaxes
    /// Errata that made a rendering unreadable.
    pub(crate) errata: Vec<Erratum>, // bounded: at most five syntaxes
}

impl RoleDocuments {
    pub(crate) fn add_ontology(&mut self, syntax: Syntax, ontology: ParsedOntology) {
        self.ontologies.push((syntax, ontology));
    }

    /// Keep an RDF rendering's graph and map it to OWL.
    pub(crate) async fn add_graph(
        &mut self,
        syntax: Syntax,
        graph: Graph,
        declarations: &ImportedDeclarations,
    ) {
        match graph.to_ontology_with(declarations).await {
            Ok(ontology) => self.ontologies.push((syntax, ontology)),
            Err(failure) => self.unmapped.push((syntax, failure)),
        }
        self.graphs.push((syntax, graph));
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.ontologies.is_empty() && self.graphs.is_empty()
    }

    /// The erratum that made every rendering of this role unreadable.
    pub(crate) fn unreadable_erratum(&self) -> Option<Erratum> {
        self.errata.first().copied()
    }

    /// The first graph read, for a triple-level round trip.
    pub(crate) fn graph(&self) -> Option<&Graph> {
        self.graphs.first().map(|(_, graph)| graph)
    }

    /// The reference ontology: the normative RDF/XML rendering mapped to
    /// OWL, or else the first rendering read.
    pub(crate) fn reference(&self) -> Option<&(Syntax, ParsedOntology)> {
        self.ontologies
            .iter()
            .find(|(syntax, _)| *syntax == Syntax::RdfXml)
            .or_else(|| self.ontologies.first())
    }

    fn rdf_xml_graph(&self) -> Option<&Graph> {
        self.graphs
            .iter()
            .find(|(syntax, _)| *syntax == Syntax::RdfXml)
            .map(|(_, graph)| graph)
    }

    /// The ontology profile verdicts are taken on: the normative RDF/XML
    /// rendering, or the first rendering when the role has no RDF/XML.
    pub(crate) fn into_normative(self) -> Normative {
        if let Some((_, failure)) = self
            .unmapped
            .into_iter()
            .find(|(syntax, _)| *syntax == Syntax::RdfXml)
        {
            return Normative::NotDl(failure);
        }
        let position = self
            .ontologies
            .iter()
            .position(|(syntax, _)| *syntax == Syntax::RdfXml)
            .unwrap_or(0);
        self.ontologies
            .into_iter()
            .nth(position)
            .map_or(Normative::Unread, |(_, ontology)| {
                Normative::Ontology(Box::new(ontology))
            })
    }

    /// (b): every rendering gives the structural ontology of the reference.
    pub(crate) async fn agreement(&self) -> Check {
        if self.ontologies.len() + self.unmapped.len() < 2 {
            return Check::NotApplicable("single rendering, nothing to compare");
        }
        if let Some((syntax, failure)) = self.unmapped.first() {
            return Check::Fail(format!("{syntax} does not map to OWL: {failure}"));
        }
        let Some((reference_syntax, reference)) = self.reference() else {
            return Check::NotApplicable("single rendering, nothing to compare");
        };
        for (syntax, other) in &self.ontologies {
            if syntax == reference_syntax {
                continue;
            }
            let Some(difference) = reference.structural_difference(other) else {
                continue;
            };
            let graph = self
                .rdf_xml_graph()
                .filter(|_| *reference_syntax == Syntax::RdfXml);
            if let Some(erratum) = Erratum::of_rendering(reference, other, graph).await {
                return Check::Erratum(erratum);
            }
            return Check::Fail(format!("{reference_syntax} vs {syntax}: {difference}"));
        }
        Check::Pass
    }
}
