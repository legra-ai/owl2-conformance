//! Reading and writing OWL/JSON, in the line form and the pretty form.

use iri_rfc3987::Iri;
use owl_json_codec::{
    DocumentForm, Header, ImportEntry, OwlJsonReader, OwlJsonWriter, ReadOptions,
};
use tokio::io::{AsyncRead, AsyncWrite};

use crate::ontology::ParsedOntology;
use crate::read::{ReadFailure, failure as read_failure};
use crate::write::{Expected, WriteFailure, failure as write_failure};

/// One form of OWL/JSON under test.
///
/// The reader accepts only that form, so a writer that emits the other form
/// fails the check.
#[derive(Debug, Clone, Copy)]
pub(crate) struct OwlJson(pub(crate) DocumentForm);

impl OwlJson {
    /// Read one document. `scope` names its anonymous individuals.
    pub(crate) async fn read<R: AsyncRead + Unpin>(
        self,
        source: R,
        scope: &Iri<String>,
    ) -> Result<ParsedOntology, ReadFailure> {
        let options = ReadOptions::default().with_form(self.0);
        let mut reader = OwlJsonReader::new(source, scope.clone(), options);
        let mut ontology = ParsedOntology::default();
        let header = reader.header().await.map_err(read_failure)?;
        ontology.set_id(header.ontology_id().clone());
        for import in header.imports() {
            ontology.add_import(import.iri().clone());
        }
        for annotation in header.annotations() {
            ontology.add_annotation(annotation.clone());
        }
        while let Some(entry) = reader.next_axiom().await.map_err(read_failure)? {
            ontology.add_axiom(entry.into_axiom());
        }
        Ok(ontology)
    }

    /// Write `ontology`, one axiom at a time.
    pub(crate) async fn write<W: AsyncWrite + Unpin>(
        self,
        ontology: &ParsedOntology,
        sink: W,
    ) -> Result<Expected, WriteFailure> {
        let mut header = Header::new(ontology.id());
        for import in ontology.imports() {
            header = header.with_import(ImportEntry::new(import.clone()));
        }
        for annotation in ontology.annotations() {
            header = header.with_annotation(annotation.clone());
        }
        let mut writer = OwlJsonWriter::new(sink, self.0);
        writer.write_header(&header).await.map_err(write_failure)?;
        for axiom in ontology.axioms() {
            writer.write_axiom(axiom).await.map_err(write_failure)?;
        }
        writer.finish().await.map_err(write_failure)?;
        Ok(Expected::Ontology(Box::new(ontology.clone())))
    }
}
