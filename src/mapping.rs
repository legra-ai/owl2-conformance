//! Reverse mapping of a whole RDF graph to an OWL 2 structural ontology
//! (OWL 2 Mapping to RDF Graphs §3), through owl-rdf-mapping's indexed
//! document reader.

use std::fmt;

use owl_rdf_mapping::index::{IndexedGraph, MemoryQuadIndexWriter, QuadIndexWriter as _};
use owl_rdf_mapping::{
    CancellationToken, DocumentItem, DocumentReader, HeaderItem, Limits, MappingError, ReadError,
};
use rdf_structural_model::{GraphName, Quad, Triple};

use crate::graph::{Graph, TripleText};
use crate::imports::ImportedDeclarations;
use crate::ontology::ParsedOntology;

/// Why a graph did not map to an ontology.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum MappingFailure {
    /// The index or the graph reader failed, or the mapping was cancelled.
    Backend(String),
    /// The graph has no ontology header, which Mapping §3.1.2 requires.
    MissingOntologyHeader,
    /// Main triples the mapping refused: the first refusal and the count.
    Refused {
        root: String,
        error: String,
        count: usize,
    },
}

impl fmt::Display for MappingFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Backend(error) => write!(formatter, "mapping backend: {error}"),
            Self::MissingOntologyHeader => formatter.write_str("no ontology header"),
            Self::Refused { root, error, count } => {
                write!(formatter, "{count} root(s) refused; first {root}: {error}")
            }
        }
    }
}

/// The first refusal and the number of refused roots of one document.
#[derive(Default)]
struct Refusals {
    first: Option<(Triple, MappingError)>,
    count: usize,
}

impl Refusals {
    fn add(&mut self, root: Triple, error: MappingError) {
        self.count += 1;
        if std::env::var_os("OWL2_CONFORMANCE_REFUSALS").is_some() {
            eprintln!("refused {} :: {error}", TripleText(&root));
        }
        if self.first.is_none() {
            self.first = Some((root, error));
        }
    }

    fn into_result(self, ontology: ParsedOntology) -> Result<ParsedOntology, MappingFailure> {
        match self.first {
            None => Ok(ontology),
            Some((root, error)) => Err(MappingFailure::Refused {
                root: TripleText(&root).to_string(),
                error: error.to_string(),
                count: self.count,
            }),
        }
    }
}

impl ParsedOntology {
    fn add_item(&mut self, item: DocumentItem) {
        match item {
            DocumentItem::Ontology(id) => self.set_id(id),
            DocumentItem::Header(HeaderItem::Import(iri)) => self.add_import(iri),
            DocumentItem::Header(HeaderItem::Annotation(annotation)) => {
                self.add_annotation(annotation);
            }
            DocumentItem::Axiom(axiom) => self.add_axiom(*axiom),
        }
    }
}

impl Graph {
    /// Reverse-map this graph; the document is its own declaration context.
    pub(crate) async fn to_ontology(&self) -> Result<ParsedOntology, MappingFailure> {
        self.to_ontology_with(&ImportedDeclarations::default())
            .await
    }

    /// Reverse-map this graph; `declarations` were made in its imports
    /// closure.
    pub(crate) async fn to_ontology_with(
        &self,
        declarations: &ImportedDeclarations,
    ) -> Result<ParsedOntology, MappingFailure> {
        let (ontology, refusals) = self.map_items(declarations).await?;
        refusals.into_result(ontology)
    }

    /// Every item the mapping accepts, even where it refuses other roots.
    pub(crate) async fn accepted_items(
        &self,
        declarations: &ImportedDeclarations,
    ) -> Result<ParsedOntology, MappingFailure> {
        Ok(self.map_items(declarations).await?.0)
    }

    /// Index this document graph and reverse-map it, pulling one document
    /// entry at a time.
    async fn map_items(
        &self,
        declarations: &ImportedDeclarations,
    ) -> Result<(ParsedOntology, Refusals), MappingFailure> {
        let backend = |error: &dyn fmt::Debug| MappingFailure::Backend(format!("{error:?}"));
        // bounded: one W3C test document; the reference index sorts in memory.
        let mut writer = MemoryQuadIndexWriter::default();
        for triple in self.triples() {
            let quad = Quad::new(triple.clone(), GraphName::Default);
            writer.insert(quad).await.map_err(|e| backend(&e))?;
        }
        let index = writer.seal().await.map_err(|e| backend(&e))?;
        let graph = IndexedGraph::new(&index, GraphName::Default);
        let (limits, cancellation) = (Limits::default(), CancellationToken::default());
        let mut reader = DocumentReader::new(&graph, declarations, &limits, &cancellation);
        let mut ontology = ParsedOntology::default();
        let mut refusals = Refusals::default();
        while let Some(entry) = reader.next().await.map_err(|error| match error {
            ReadError::Mapping(MappingError::MissingOntologyHeader) => {
                MappingFailure::MissingOntologyHeader
            }
            error => backend(&error),
        })? {
            match entry.into_parts() {
                (_, Ok(item)) => ontology.add_item(item),
                (root, Err(error)) => refusals.add(root.to_triple(), error),
            }
        }
        Ok((ontology, refusals))
    }
}
