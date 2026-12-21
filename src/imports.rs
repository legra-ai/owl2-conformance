//! The imports closure of a test case (OWL 2 Structural Specification
//! §3.4), from the imported ontologies the manifest embeds.

use std::collections::{BTreeMap, HashMap};
use std::convert::Infallible;

use iri_rfc3987::Iri;
use owl_rdf_mapping::{DeclarationLookup, DeclaredKinds};
use owl_structural_model::Axiom;

use crate::closure::OntologyClosure;
use crate::graph::Graph;
use crate::mapping::MappingFailure;
use crate::ontology::ParsedOntology;
use crate::read::{DocumentScope, Parsed, PropertyRoles};
use crate::syntax::{OntologyRole, Syntax};
use crate::test_case::{TestCase, TestCaseId};

/// The imported ontologies of the manifest, keyed by entry and by IRI.
pub(crate) struct ImportCatalog<'a> {
    by_entry: BTreeMap<&'a TestCaseId, &'a TestCase>, // bounded: the pinned corpus
    by_iri: BTreeMap<&'a str, &'a TestCase>,          // bounded: the pinned corpus
}

impl<'a> ImportCatalog<'a> {
    pub(crate) fn of(cases: impl Iterator<Item = &'a TestCase>) -> Self {
        let mut catalog = Self {
            by_entry: BTreeMap::new(),
            by_iri: BTreeMap::new(),
        };
        for case in cases {
            if let Some(iri) = case.ontology_iri() {
                catalog.by_entry.insert(case.id(), case);
                catalog.by_iri.insert(iri, case);
            }
        }
        catalog
    }

    /// Read and map every ontology `case` imports, directly or through
    /// another import. Imports may be circular and each document may need
    /// the others' declarations, so the declarations of every document in
    /// the closure are gathered first, then each document is mapped under
    /// all of them.
    pub(crate) async fn closure(&self, case: &TestCase) -> Result<ImportClosure, ImportFailure> {
        let mut pending: Vec<&TestCase> = Vec::new(); // bounded: a handful per case
        for entry in case.imported() {
            pending.push(self.by_entry.get(entry).ok_or(ImportFailure::Missing)?);
        }
        let mut graphs: Vec<(&TestCase, Graph)> = Vec::new(); // bounded: a handful per case
        let mut closure = ImportClosure::default();
        while let Some(imported) = pending.pop() {
            if graphs.iter().any(|(seen, _)| seen.id() == imported.id()) {
                continue;
            }
            let graph = ImportClosure::read(imported)
                .await
                .ok_or(ImportFailure::Missing)?;
            let accepted = graph
                .accepted_items(&ImportedDeclarations::default())
                .await
                .map_err(ImportFailure::Unmapped)?;
            closure.declarations.add(&accepted);
            for iri in accepted.imports() {
                pending.push(
                    self.by_iri
                        .get(iri.as_str())
                        .ok_or(ImportFailure::Missing)?,
                );
            }
            graphs.push((imported, graph));
        }
        for (imported, graph) in &graphs {
            let ontology = graph
                .to_ontology_with(&closure.declarations)
                .await
                .map_err(ImportFailure::Unmapped)?;
            closure.add(imported, ontology);
        }
        Ok(closure)
    }
}

/// Why a case's imports closure could not be built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ImportFailure {
    /// An imported ontology is not in the manifest, or not in RDF/XML.
    Missing,
    /// An imported RDF/XML ontology does not map to OWL.
    Unmapped(MappingFailure),
}

/// The mapped imported ontologies of one case, keyed by ontology IRI.
#[derive(Default)]
pub(crate) struct ImportClosure {
    ontologies: BTreeMap<String, ParsedOntology>, // bounded: a handful per case
    declarations: ImportedDeclarations,
}

impl ImportClosure {
    /// Read one imported RDF/XML document.
    async fn read(case: &TestCase) -> Option<Graph> {
        let (_, text) = case
            .renderings_of(OntologyRole::Input)
            .find(|(syntax, _)| *syntax == Syntax::RdfXml)?;
        let iri = case.ontology_iri()?;
        let scope = DocumentScope::new(
            Iri::parse_owned(format!("urn:owl2-conformance:import:{iri}")).ok()?,
            Iri::parse_owned(iri.to_owned()).ok()?,
        );
        let parsed = Syntax::RdfXml
            .read(text.as_bytes(), &scope, &PropertyRoles::default())
            .await
            .ok()?;
        match parsed {
            Parsed::Graph(graph) => Some(graph),
            Parsed::Ontology(_) => None,
        }
    }

    fn add(&mut self, case: &TestCase, ontology: ParsedOntology) {
        if let Some(iri) = case.ontology_iri() {
            self.ontologies.insert(iri.to_owned(), ontology);
        }
    }

    /// The declarations of every imported ontology.
    pub(crate) const fn declarations(&self) -> &ImportedDeclarations {
        &self.declarations
    }

    /// `ontology` with every ontology document it imports, directly or
    /// indirectly, each once: the imports closure verdicts are taken on.
    pub(crate) fn closure_of(&self, ontology: OntologyClosure) -> OntologyClosure {
        let mut pending: Vec<&str> = ontology.root().imports().iter().map(Iri::as_str).collect();
        let mut seen: Vec<&str> = Vec::new(); // bounded: a handful per case
        let mut imported: Vec<ParsedOntology> = Vec::new(); // bounded: a handful per case
        while let Some(iri) = pending.pop() {
            if seen.contains(&iri) {
                continue;
            }
            seen.push(iri);
            if let Some(document) = self.ontologies.get(iri) {
                pending.extend(document.imports().iter().map(Iri::as_str));
                imported.push(document.clone());
            }
        }
        ontology.with_imported(imported)
    }
}

/// Declarations made in imported ontologies, served to the reverse mapping
/// of an importing document (Mapping §3.1.3).
#[derive(Debug, Clone, Default)]
pub(crate) struct ImportedDeclarations {
    kinds: HashMap<String, DeclaredKinds>, // bounded: a handful of small documents
    axioms: Vec<Axiom>,                    // bounded: a handful of small documents
}

impl ImportedDeclarations {
    /// Add every declaration of `ontology`.
    pub(crate) fn add(&mut self, ontology: &ParsedOntology) {
        for axiom in ontology.axioms() {
            if let Axiom::Declaration { entity, .. } = axiom {
                let kinds = self
                    .kinds
                    .entry(entity.iri().as_str().to_owned())
                    .or_default();
                *kinds = kinds.with(entity.kind());
                self.axioms.push(axiom.clone());
            }
        }
    }
}

impl ImportedDeclarations {
    /// The declaration axioms served.
    pub(crate) fn axioms(&self) -> &[Axiom] {
        &self.axioms
    }
}

impl DeclarationLookup for ImportedDeclarations {
    type Error = Infallible;

    async fn declared_kinds(&self, entity: &Iri<String>) -> Result<DeclaredKinds, Infallible> {
        Ok(self
            .kinds
            .get(entity.as_str())
            .copied()
            .unwrap_or_else(DeclaredKinds::empty))
    }
}
