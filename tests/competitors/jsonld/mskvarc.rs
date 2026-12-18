//! `jsonld` 0.30: the mskvarc fork of `json-ld` (toRdf only; it has no fromRdf).

use jsonld::rdf::RdfDirection;
use jsonld::rdf::Value;
use jsonld::rdfx::RdfDisplay;
use jsonld::rdfx::generator::Blank;
use jsonld::{
    FsLoader, IriBuf, JsonLdProcessor, Options, ProcessingMode, RemoteContextReference,
    RemoteDocumentReference, ToRdfError, ValidId,
};

use super::dataset::Dataset;
use super::documents::Documents;
use super::guard::Failure;
use super::manifest::{Direction, FromRdfCase, Mode, ToRdfCase};
use super::suite::Implementation;

/// `jsonld` with the manifest base mounted on the fixture directory.
pub struct Mskvarc {
    documents: Documents,
}

impl Mskvarc {
    pub fn new(documents: Documents) -> Self {
        Self { documents }
    }

    fn loader(&self) -> Result<FsLoader, Failure> {
        let mut loader = FsLoader::new();
        loader.mount(iri(self.documents.base())?, self.documents.root());
        Ok(loader)
    }

    fn options(case: &ToRdfCase) -> Result<Options, Failure> {
        let expand_context = match &case.expand_context {
            Some(context) => Some(RemoteContextReference::iri(iri(context)?)),
            None => None,
        };
        Ok(Options {
            base: Some(iri(&case.base)?),
            processing_mode: match case.mode {
                Mode::JsonLd10 => ProcessingMode::JsonLd1_0,
                Mode::JsonLd11 => ProcessingMode::JsonLd1_1,
            },
            rdf_direction: case.direction.map(|direction| match direction {
                Direction::I18nDatatype => RdfDirection::I18nDatatype,
                Direction::CompoundLiteral => RdfDirection::CompoundLiteral,
            }),
            expand_context,
            produce_generalized_rdf: case.generalized,
            ..Options::default()
        })
    }

    async fn quads(&self, case: &ToRdfCase) -> Result<String, Failure> {
        let loader = self.loader()?;
        let input =
            RemoteDocumentReference::iri(iri(&format!("{}{}", self.documents.base(), case.input))?);
        let generator = Blank::new_with_prefix("b").map_err(Failure::crashed)?;
        let mut rdf = input
            .to_rdf_using(generator, &loader, Self::options(case)?)
            .await
            .map_err(|error: ToRdfError<_>| {
                let code = error.code().to_string();
                Failure::rejected(error, Some(code))
            })?;
        let mut text = String::new();
        for quad in rdf.cloned_quads() {
            let graph = quad
                .3
                .as_ref()
                .map(|g| format!(" {}", id(g)))
                .unwrap_or_default();
            let object = match &quad.2 {
                Value::Id(object) => id(object),
                Value::Literal(literal) => literal.rdf_display().to_string(),
            };
            text.push_str(&format!(
                "{} {} {object}{graph} .\n",
                id(&quad.0),
                id(&quad.1)
            ));
        }
        Ok(text)
    }
}

fn id(id: &ValidId) -> String {
    match id {
        ValidId::Iri(iri) => iri.rdf_display().to_string(),
        ValidId::Blank(blank) => blank.rdf_display().to_string(),
    }
}

fn iri(text: &str) -> Result<IriBuf, Failure> {
    IriBuf::new(text.to_owned()).map_err(|e| Failure::rejected(format!("{e:?}"), None))
}

impl Implementation for Mskvarc {
    fn package(&self) -> &'static str {
        "jsonld"
    }

    fn reports_error_codes(&self) -> bool {
        true
    }

    fn no_serializer(&self) -> Option<&'static str> {
        Some("no fromRdf (toRdf only)")
    }

    fn to_rdf(&self, case: &ToRdfCase, _input: &[u8]) -> Result<Dataset, Failure> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .map_err(Failure::crashed)?;
        let text = runtime.block_on(self.quads(case))?;
        Dataset::parse_nquads(text.as_bytes()).map_err(Failure::crashed)
    }

    fn round_trip(
        &self,
        _case: &FromRdfCase,
        _nquads: &[u8],
        _expected: &[u8],
    ) -> Result<(Dataset, Dataset), Failure> {
        Err(Failure::rejected("no fromRdf (toRdf only)", None))
    }
}
