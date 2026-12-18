//! `oxixml-jsonld`: the JSON-LD 1.1 API functions `to_rdf` and `from_rdf`.

use oxixml_jsonld::{
    DocumentLoader, JsonLdErrorCode, JsonLdOptions, JsonLdProcessingMode, JsonLdSyntaxError,
    JsonValue, LoadDocumentError, LoadDocumentOptions, RdfDirection, RemoteDocument, from_rdf,
    to_rdf,
};

use super::dataset::Dataset;
use super::documents::Documents;
use super::guard::Failure;
use super::manifest::{Direction, FromRdfCase, Mode, ToRdfCase};
use super::suite::Implementation;

/// `oxixml-jsonld` with the manifest base mapped to the fixture directory.
pub struct Oxixml {
    documents: Documents,
}

impl Oxixml {
    pub fn new(documents: Documents) -> Self {
        Self { documents }
    }
}

/// The shared loader behaviour.
struct Loader<'a>(&'a Documents);

impl DocumentLoader for Loader<'_> {
    fn load(
        &self,
        url: &str,
        _options: &LoadDocumentOptions,
    ) -> Result<RemoteDocument, LoadDocumentError> {
        match self.0.load(url) {
            Ok(bytes) => Ok(RemoteDocument::new(bytes, url)),
            Err(message) => Err(LoadDocumentError::new(
                message,
                JsonLdErrorCode::LoadingRemoteContextFailed,
            )),
        }
    }
}

fn failure(error: JsonLdSyntaxError) -> Failure {
    let code = error.code().map(|code| code.to_string());
    Failure::rejected(error, code)
}

fn parse(bytes: &[u8]) -> Result<JsonValue, Failure> {
    JsonValue::from_slice(bytes).map_err(|e| Failure::rejected(e, None))
}

fn direction(direction: Option<Direction>) -> RdfDirection {
    match direction {
        None => RdfDirection::None,
        Some(Direction::I18nDatatype) => RdfDirection::I18nDatatype,
        Some(Direction::CompoundLiteral) => RdfDirection::CompoundLiteral,
    }
}

fn dataset(quads: &[impl std::fmt::Display]) -> Result<Dataset, Failure> {
    let mut text = String::new();
    for quad in quads {
        text.push_str(&format!("{quad} .\n"));
    }
    Dataset::parse_nquads(text.as_bytes()).map_err(Failure::crashed)
}

impl Implementation for Oxixml {
    fn package(&self) -> &'static str {
        "oxixml-jsonld"
    }

    fn reports_error_codes(&self) -> bool {
        true
    }

    fn no_serializer(&self) -> Option<&'static str> {
        None
    }

    fn to_rdf(&self, case: &ToRdfCase, input: &[u8]) -> Result<Dataset, Failure> {
        let loader = Loader(&self.documents);
        let mut options = JsonLdOptions::new()
            .with_base(case.base.clone())
            .with_loader(&loader);
        options.processing_mode = match case.mode {
            Mode::JsonLd10 => JsonLdProcessingMode::JsonLd1_0,
            Mode::JsonLd11 => JsonLdProcessingMode::JsonLd1_1,
        };
        options.rdf_direction = direction(case.direction);
        options.produce_generalized_rdf = case.generalized;
        options.expand_context = case.expand_context.clone().map(JsonValue::String);
        let quads = to_rdf(parse(input)?, &options).map_err(failure)?;
        dataset(&quads)
    }

    fn round_trip(
        &self,
        case: &FromRdfCase,
        nquads: &[u8],
        expected: &[u8],
    ) -> Result<(Dataset, Dataset), Failure> {
        let loader = Loader(&self.documents);
        let mut options = JsonLdOptions::new().with_loader(&loader);
        options.rdf_direction = direction(case.direction);
        options.use_native_types = case.native_types;
        options.use_rdf_type = case.rdf_type;
        let mut quads = Vec::new();
        for quad in oxixml_turtle::NQuadsParser::new().for_slice(nquads) {
            quads.push(quad.map_err(Failure::crashed)?);
        }
        let written = from_rdf(&quads, &options).map_err(failure)?;
        let read = JsonLdOptions::new().with_loader(&loader);
        let actual = to_rdf(written, &read).map_err(failure)?;
        let expected = to_rdf(parse(expected)?, &read).map_err(failure)?;
        Ok((dataset(&actual)?, dataset(&expected)?))
    }
}
