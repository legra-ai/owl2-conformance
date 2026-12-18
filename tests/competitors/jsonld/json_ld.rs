//! The `json-ld` crate (0.23): synchronous processor over its file-system loader.

use json_ld::rdf_syntax::generator::BlankIdGenerator;
use json_ld::rdf_syntax::{GroundTerm, LiteralType, Term};
use json_ld::{
    IriBuf, JsonLdDocument, JsonLdExpandedDocument, JsonLdFsLoader, JsonLdLoader, JsonLdOptions,
    JsonLdProcessingMode, JsonLdProcessor, RemoteJsonLdDocument,
};

use super::dataset::{Dataset, Key};
use super::documents::Documents;
use super::guard::Failure;
use super::manifest::{FromRdfCase, Mode, ToRdfCase};
use super::suite::Implementation;

const RDF_LANG_STRING: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#langString";

/// `json-ld` with the manifest base mounted on the fixture directory.
pub struct JsonLd {
    documents: Documents,
}

impl JsonLd {
    pub fn new(documents: Documents) -> Self {
        Self { documents }
    }

    fn loader(&self) -> Result<JsonLdFsLoader, Failure> {
        let base = IriBuf::new(self.documents.base().to_owned())
            .map_err(|e| Failure::crashed(format!("{e:?}")))?;
        let mut loader = JsonLdFsLoader::new();
        loader.mount(base, self.documents.root());
        Ok(loader)
    }

    fn options(case: &ToRdfCase) -> Result<JsonLdOptions, Failure> {
        let expand_context = match &case.expand_context {
            Some(context) => Some(RemoteJsonLdDocument::iri(iri(context)?)),
            None => None,
        };
        let options = JsonLdOptions {
            base: Some(iri(&case.base)?),
            processing_mode: match case.mode {
                Mode::JsonLd10 => JsonLdProcessingMode::JsonLd1_0,
                Mode::JsonLd11 => JsonLdProcessingMode::JsonLd1_1,
            },
            expand_context,
            produce_generalized_rdf: case.generalized,
            ..JsonLdOptions::default()
        };
        Ok(options)
    }
}

fn iri(text: &str) -> Result<IriBuf, Failure> {
    IriBuf::new(text.to_owned()).map_err(|e| Failure::rejected(format!("{e:?}"), None))
}

fn key(term: &Term) -> Key {
    match term {
        Term::BlankId(id) => Key::Blank(id.as_str().to_owned()),
        Term::Ground(GroundTerm::Iri(iri)) => Key::Iri(iri.as_str().to_owned()),
        Term::Ground(GroundTerm::Literal(literal)) => match &literal.r#type {
            LiteralType::Any(datatype) => {
                Key::Literal(literal.value.clone(), datatype.as_str().to_owned(), None)
            }
            LiteralType::LangString(tag) => Key::Literal(
                literal.value.clone(),
                RDF_LANG_STRING.to_owned(),
                Some(tag.as_str().to_ascii_lowercase()),
            ),
        },
    }
}

fn dataset(quads: Vec<json_ld::rdf_syntax::GrdfQuad>) -> Dataset {
    let mut dataset = Dataset::default();
    for quad in &quads {
        dataset.insert([
            key(&quad.0),
            key(&quad.1),
            key(&quad.2),
            quad.3.as_ref().map_or(Key::Default, key),
        ]);
    }
    dataset
}

fn blanks() -> BlankIdGenerator {
    BlankIdGenerator::new_with_prefix("b".to_owned())
}

impl Implementation for JsonLd {
    fn package(&self) -> &'static str {
        "json-ld"
    }

    fn no_serializer(&self) -> Option<&'static str> {
        None
    }

    fn to_rdf(&self, case: &ToRdfCase, _input: &[u8]) -> Result<Dataset, Failure> {
        let loader = self.loader()?;
        let url = iri(&format!("{}{}", self.documents.base(), case.input))?;
        let document = loader.load(&url).map_err(|e| Failure::rejected(e, None))?;
        let options = Self::options(case)?;
        let quads = document
            .to_rdf_with(&loader, blanks(), options)
            .map_err(|e| Failure::rejected(e, None))?;
        Ok(dataset(quads))
    }

    fn round_trip(
        &self,
        _case: &FromRdfCase,
        nquads: &[u8],
        expected: &[u8],
    ) -> Result<(Dataset, Dataset), Failure> {
        let loader = self.loader()?;
        let text = std::str::from_utf8(nquads).map_err(Failure::crashed)?;
        let (quads, _) = nquads_syntax::grdf_document_from_str(text).map_err(Failure::crashed)?;
        let expanded =
            json_ld::linked_data::de::from_rdf_quads::<JsonLdExpandedDocument>(quads, [])
                .map_err(|e| Failure::rejected(e, None))?;
        let written = JsonLdDocument::new(None, None, expanded.to_json());
        let actual = written
            .to_rdf_with(&loader, blanks(), JsonLdOptions::default())
            .map_err(|e| Failure::rejected(e, None))?;
        let expected = parse(expected)?;
        let expected = expected
            .to_rdf_with(&loader, blanks(), JsonLdOptions::default())
            .map_err(|e| Failure::rejected(e, None))?;
        Ok((dataset(actual), dataset(expected)))
    }
}

fn parse(bytes: &[u8]) -> Result<JsonLdDocument, Failure> {
    use json_ld::json_syntax::JsonParse;
    let text = std::str::from_utf8(bytes).map_err(Failure::crashed)?;
    let (value, _) = json_ld::json_syntax::JsonValue::parse_str(text).map_err(Failure::crashed)?;
    Ok(JsonLdDocument::new(None, None, value))
}
