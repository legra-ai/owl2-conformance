//! Streaming readers for every syntax, each pulling one event at a time
//! from a Tokio `AsyncRead`.

use std::collections::HashSet;
use std::num::NonZeroUsize;
use std::sync::Arc;

use iri_rfc3987::Iri;
use owl_functional_codec::{Event, FunctionalReader, Limits as FunctionalLimits};
use owl_json_codec::DocumentForm;
use owl_manchester_codec::{
    DocumentEvent, DocumentLimits, Limits as ManchesterLimits, ManchesterReader, NameRole,
};
use owl_structural_model::{Axiom, BuiltInEntity, EntityKind};
use owl_xml_codec::{Config as OwlXmlConfig, OntologyEvent, OwlXmlReader};
use rdf_structural_model::{DatasetItem, Triple};
use rdf_turtle_codec::{RdfVersion, ReadLimits, Syntax as TurtleSyntax, TurtleReader};
use rdf_xml_codec::{Config as RdfXmlConfig, RdfXmlReader};
use tokio::io::AsyncRead;

use crate::graph::Graph;
use crate::ontology::ParsedOntology;
use crate::owl_json::OwlJson;
use crate::syntax::Syntax;

const MAX_DOCUMENT_BYTES: NonZeroUsize = NonZeroUsize::new(64 * 1024 * 1024).unwrap();
const TOKEN_BYTES: NonZeroUsize = NonZeroUsize::new(1024 * 1024).unwrap();
const PREFIXES: usize = 1024;

/// Identity of one parsed document: its blank-node scope and base IRI.
#[derive(Debug, Clone)]
pub(crate) struct DocumentScope {
    scope: Iri<String>,
    base: Iri<String>,
}

impl DocumentScope {
    pub(crate) fn new(scope: Iri<String>, base: Iri<String>) -> Self {
        Self { scope, base }
    }

    /// The scope of blank nodes the readers allocate for this document.
    pub(crate) const fn blank_scope(&self) -> &Iri<String> {
        &self.scope
    }
}

/// What a reader produced from one rendering.
#[derive(Debug)]
pub(crate) enum Parsed {
    /// An OWL 2 structural ontology.
    Ontology(Box<ParsedOntology>),
    /// An RDF graph, before mapping to OWL.
    Graph(Graph),
}

/// A reader failure, rendered for the report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ReadFailure(pub(crate) String);

/// Declared roles that the Manchester reader needs to disambiguate properties.
#[derive(Debug, Clone, Default)]
pub(crate) struct PropertyRoles(Arc<HashSet<(String, EntityKind)>>); // bounded: one test document

impl PropertyRoles {
    /// The declared entities of `ontology`, plus the built-in entities,
    /// which every OWL 2 ontology declares implicitly (Structural
    /// Specification §5.8, Table 5).
    pub(crate) fn of(ontology: &ParsedOntology) -> Self {
        Self::of_closure(ontology, &[])
    }

    /// The declared entities of `ontology` and the `imported` declarations
    /// of its imports closure (Structural Specification §3.4), plus the
    /// built-in entities.
    pub(crate) fn of_closure(ontology: &ParsedOntology, imported: &[Axiom]) -> Self {
        let declared = ontology
            .axioms()
            .iter()
            .chain(imported)
            .filter_map(|axiom| match axiom {
                Axiom::Declaration { entity, .. } => Some(entity.clone()),
                _ => None,
            });
        let built_in = BuiltInEntity::ALL.into_iter().map(BuiltInEntity::entity);
        let roles = declared
            .chain(built_in)
            .map(|entity| (entity.iri().as_str().to_owned(), entity.kind()))
            .collect();
        Self(Arc::new(roles))
    }

    fn resolves(&self, iri: &Iri<String>, role: NameRole) -> bool {
        let kind = match role {
            NameRole::Class => EntityKind::Class,
            NameRole::ObjectProperty => EntityKind::ObjectProperty,
            NameRole::DataProperty => EntityKind::DataProperty,
            NameRole::NamedIndividual => EntityKind::NamedIndividual,
            NameRole::Datatype => EntityKind::Datatype,
        };
        self.0.contains(&(iri.as_str().to_owned(), kind))
    }
}

impl Syntax {
    /// Read one complete document of this syntax from `source`.
    pub(crate) async fn read<R: AsyncRead + Unpin>(
        self,
        source: R,
        scope: &DocumentScope,
        roles: &PropertyRoles,
    ) -> Result<Parsed, ReadFailure> {
        match self {
            Self::Functional => read_functional(source, scope)
                .await
                .map(|ontology| Parsed::Ontology(Box::new(ontology))),
            Self::OwlXml => read_owl_xml(source, scope)
                .await
                .map(|ontology| Parsed::Ontology(Box::new(ontology))),
            Self::Manchester => read_manchester(source, scope, roles.clone())
                .await
                .map(|ontology| Parsed::Ontology(Box::new(ontology))),
            Self::OwlJsonLines => OwlJson(DocumentForm::Lines)
                .read(source, &scope.scope)
                .await
                .map(|ontology| Parsed::Ontology(Box::new(ontology))),
            Self::OwlJsonPretty => OwlJson(DocumentForm::Pretty)
                .read(source, &scope.scope)
                .await
                .map(|ontology| Parsed::Ontology(Box::new(ontology))),
            Self::RdfXml => read_rdf_xml(source, scope).await.map(Parsed::Graph),
            Self::Turtle => read_turtle(source, scope).await.map(Parsed::Graph),
        }
    }
}

pub(crate) fn failure(error: impl std::fmt::Debug) -> ReadFailure {
    ReadFailure(format!("{error:?}"))
}

async fn read_functional<R: AsyncRead + Unpin>(
    source: R,
    scope: &DocumentScope,
) -> Result<ParsedOntology, ReadFailure> {
    let limits = FunctionalLimits {
        token_bytes: TOKEN_BYTES,
        prefixes: PREFIXES,
    };
    let mut reader =
        FunctionalReader::new(source, limits).with_blank_node_scope(scope.scope.clone());
    let mut ontology = ParsedOntology::default();
    loop {
        match reader.next_event().await.map_err(failure)? {
            Some(Event::Prefix { .. }) => {}
            Some(Event::Ontology(id)) => ontology.set_id(id),
            Some(Event::Import(iri)) => ontology.add_import(iri),
            Some(Event::OntologyAnnotation(annotation)) => ontology.add_annotation(*annotation),
            Some(Event::Axiom(axiom)) => ontology.add_axiom(*axiom),
            Some(Event::End) => return Ok(ontology),
            None => return Err(ReadFailure("input ended before End".to_owned())),
        }
    }
}

async fn read_owl_xml<R: AsyncRead + Unpin>(
    source: R,
    scope: &DocumentScope,
) -> Result<ParsedOntology, ReadFailure> {
    let config = OwlXmlConfig::new(scope.base.clone(), MAX_DOCUMENT_BYTES)
        .with_blank_node_scope(scope.scope.clone());
    let mut reader = OwlXmlReader::new(source, config);
    let mut ontology = ParsedOntology::default();
    while let Some(event) = reader.next_event().await.map_err(failure)? {
        match event {
            OntologyEvent::Prefix { .. } => {}
            OntologyEvent::Ontology(id) => ontology.set_id(id),
            OntologyEvent::Import(iri) => ontology.add_import(iri),
            OntologyEvent::OntologyAnnotation(annotation) => ontology.add_annotation(*annotation),
            OntologyEvent::Axiom(axiom) => ontology.add_axiom(*axiom),
        }
    }
    Ok(ontology)
}

async fn read_manchester<R: AsyncRead + Unpin>(
    source: R,
    scope: &DocumentScope,
    roles: PropertyRoles,
) -> Result<ParsedOntology, ReadFailure> {
    let limits = DocumentLimits {
        token_bytes: TOKEN_BYTES,
        prefixes: PREFIXES,
    };
    let expressions = ManchesterLimits {
        input_bytes: TOKEN_BYTES,
        iri_bytes: TOKEN_BYTES,
        depth: 32,
    };
    let mut reader = ManchesterReader::new(source, limits).with_class_expressions(
        expressions,
        Some(scope.scope.clone()),
        move |iri, role| roles.resolves(iri, role),
    );
    let mut ontology = ParsedOntology::default();
    loop {
        match reader.next_event().await.map_err(failure)? {
            Some(DocumentEvent::Prefix { .. }) => {}
            Some(DocumentEvent::Ontology(id)) => ontology.set_id(id),
            Some(DocumentEvent::Import(iri)) => ontology.add_import(iri),
            Some(DocumentEvent::OntologyAnnotation(annotation)) => {
                ontology.add_annotation(*annotation)
            }
            Some(DocumentEvent::Axiom(axiom)) => ontology.add_axiom(*axiom),
            Some(DocumentEvent::End) => return Ok(ontology),
            None => return Err(ReadFailure("input ended before End".to_owned())),
        }
    }
}

async fn read_rdf_xml<R: AsyncRead + Unpin>(
    source: R,
    scope: &DocumentScope,
) -> Result<Graph, ReadFailure> {
    let config = RdfXmlConfig::new(scope.scope.clone(), scope.base.clone(), MAX_DOCUMENT_BYTES);
    let mut reader = RdfXmlReader::new(source, config);
    let mut graph = Graph::default();
    while let Some(triple) = reader.next_triple().await.map_err(failure)? {
        graph.insert(triple);
    }
    Ok(graph)
}

async fn read_turtle<R: AsyncRead + Unpin>(
    source: R,
    scope: &DocumentScope,
) -> Result<Graph, ReadFailure> {
    let limits = ReadLimits {
        token_bytes: TOKEN_BYTES,
        prefixes: PREFIXES,
    };
    let mut reader = TurtleReader::new(
        source,
        TurtleSyntax::Turtle,
        RdfVersion::V12,
        scope.scope.clone(),
        limits,
    )
    .with_base(scope.base.clone())
    .map_err(failure)?;
    let mut graph = Graph::default();
    while let Some(item) = reader.next_item().await.map_err(failure)? {
        if let DatasetItem::Quad(quad) = item {
            let (triple, _graph): (Triple, _) = quad.into_parts();
            graph.insert(triple);
        }
    }
    Ok(graph)
}
