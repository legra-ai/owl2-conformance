//! The documents parsed from one role of a test case, and check (b).

use owl_structural_model::Axiom;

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

    /// Whether the normative RDF/XML graph types a property as an object
    /// property only through Mapping Table 6.
    pub(crate) fn types_properties_by_characteristic_only(&self) -> bool {
        self.graphs.iter().any(|(syntax, graph)| {
            *syntax == Syntax::RdfXml && graph.types_properties_by_characteristic_only()
        })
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
    /// rendering, or the first rendering when the role has no RDF/XML. An
    /// RDF/XML graph that maps only with `borrowed` declarations (from the
    /// premise or this role's other renderings) is marked as borrowing.
    pub(crate) async fn into_normative(self, borrowed: &ImportedDeclarations) -> Normative {
        if let Some((_, failure)) = self
            .unmapped
            .iter()
            .find(|(syntax, _)| *syntax == Syntax::RdfXml)
        {
            let repaired = match failure {
                MappingFailure::MissingOntologyHeader => self
                    .headed(Syntax::RdfXml)
                    .await
                    .map(|ontology| (ontology, Erratum::DlLabelWithoutOntologyHeader)),
                _ => self
                    .remapped(Syntax::RdfXml, borrowed)
                    .await
                    .map(|ontology| (ontology, Erratum::RdfRenderingBorrowsDeclarations)),
            };
            return match repaired {
                Some((ontology, erratum)) => Normative::Explained {
                    failure: failure.clone(),
                    ontology: Box::new(ontology),
                    erratum,
                },
                None => Normative::NotDl(failure.clone()),
            };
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

    /// The graph of `syntax` mapped with `borrowed` declarations and those
    /// of this role's other renderings.
    async fn remapped(
        &self,
        syntax: Syntax,
        borrowed: &ImportedDeclarations,
    ) -> Option<ParsedOntology> {
        let (_, graph) = self
            .graphs
            .iter()
            .find(|(candidate, _)| *candidate == syntax)?;
        let mut declarations = borrowed.clone();
        for (_, ontology) in &self.ontologies {
            declarations.add(ontology);
        }
        let mut ontology = graph.to_ontology_with(&declarations).await.ok()?;
        for declaration in declarations.axioms() {
            ontology.add_axiom(declaration.clone());
        }
        Some(ontology)
    }

    /// The graph of `syntax` mapped once an anonymous ontology header is
    /// added to it.
    async fn headed(&self, syntax: Syntax) -> Option<ParsedOntology> {
        let (_, graph) = self
            .graphs
            .iter()
            .find(|(candidate, _)| *candidate == syntax)?;
        graph.with_ontology_header().to_ontology().await.ok()
    }

    /// Whether the unmapped `syntax` rendering maps with the declarations of
    /// the other renderings and then lacks nothing else.
    async fn omits_declarations(&self, syntax: Syntax) -> bool {
        let Some(remapped) = self
            .remapped(syntax, &ImportedDeclarations::default())
            .await
        else {
            return false;
        };
        self.ontologies.iter().all(|(_, other)| {
            remapped.axioms_absent_from(other).is_empty()
                && other
                    .axioms_absent_from(&remapped)
                    .iter()
                    .all(|axiom| matches!(axiom, Axiom::Declaration { .. }))
        })
    }

    /// (b): every rendering gives the structural ontology of the reference.
    pub(crate) async fn agreement(&self) -> Check {
        if self.ontologies.len() + self.unmapped.len() < 2 {
            return Check::NotApplicable("single rendering, nothing to compare");
        }
        if let Some((syntax, failure)) = self.unmapped.first() {
            if self.omits_declarations(*syntax).await {
                return Check::Erratum(Erratum::RenderingOmitsDeclaration);
            }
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
