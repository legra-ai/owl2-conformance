//! Our codec, `rdf-jsonld-codec`, driven through its public pull reader and Tokio writer.

use std::num::NonZeroUsize;

use iri_rfc3987::Iri;
use rdf_jsonld_codec::{
    ContextCacheLimits, ContextLimits, ContextResolver, DecodeError, DocumentLoader,
    DocumentRequest, ExpandContext, IndexedWriteOptions, InputForm, JsonLdReader, JsonLdWriter,
    JsonLiteralForm, LoadRefusal, ProcessingMode, RdfDirection, ReadLimits, ReadOptions,
    RemoteDocument, WriteOptions,
};

use super::dataset::Dataset;
use super::documents::Documents;
use super::guard::Failure;
use super::indexed::FixtureIndex;
use super::manifest::{Direction, FromRdfCase, Mode, ToRdfCase};
use super::suite::{Implementation, WriterMode};

const LIMIT: usize = 8 * 1024 * 1024;
const SCOPE: &str = "urn:w3c:fromrdf";

/// The codec under test.
pub struct Ours {
    documents: Documents,
}

impl Ours {
    pub fn new(documents: Documents) -> Self {
        Self { documents }
    }
}

/// Serves the fixture documents; refuses everything else.
struct FixtureLoader {
    documents: Documents,
}

impl DocumentLoader for FixtureLoader {
    type Body = std::io::Cursor<Vec<u8>>;

    async fn load(
        &self,
        request: &DocumentRequest,
    ) -> Result<RemoteDocument<Self::Body>, LoadRefusal> {
        let url = request.url().as_str();
        let bytes = self
            .documents
            .load(url)
            .map_err(|_| LoadRefusal::new("document not served"))?;
        Ok(RemoteDocument::new(
            request.url().clone(),
            std::io::Cursor::new(bytes),
        ))
    }
}

fn runtime() -> Result<tokio::runtime::Runtime, Failure> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(Failure::crashed)
}

fn iri(text: &str) -> Result<Iri<String>, Failure> {
    Iri::parse_owned(text.to_owned()).map_err(|(e, _)| Failure::rejected(e, None))
}

fn mode(mode: Mode) -> ProcessingMode {
    match mode {
        Mode::JsonLd10 => ProcessingMode::JsonLd1_0,
        Mode::JsonLd11 => ProcessingMode::JsonLd1_1,
    }
}

fn direction(direction: Direction) -> RdfDirection {
    match direction {
        Direction::I18nDatatype => RdfDirection::I18nDatatype,
        Direction::CompoundLiteral => RdfDirection::CompoundLiteral,
    }
}

fn failure(error: DecodeError) -> Failure {
    let code = match &error {
        DecodeError::Syntax(syntax) => Some(syntax.code().as_str().to_owned()),
        DecodeError::ContextLoad { .. } | DecodeError::RemoteContext(_) => {
            Some("loading remote context failed".to_owned())
        }
        _ => None,
    };
    Failure::rejected(error, code)
}

impl Ours {
    async fn read_case(&self, case: &ToRdfCase, bytes: &[u8]) -> Result<Dataset, Failure> {
        let size = |value| NonZeroUsize::new(value).ok_or_else(|| Failure::crashed("zero limit"));
        let resolver = ContextResolver::new(
            FixtureLoader {
                documents: self.documents.clone(),
            },
            ContextLimits::new(size(64 * 1024)?, size(64)?),
            ContextCacheLimits::new(size(32)?, size(1024 * 1024)?),
        );
        let expand_context = match &case.expand_context {
            Some(context) => Some(ExpandContext::Iri(iri(context)?)),
            None => None,
        };
        let options = ReadOptions {
            form: InputForm::General,
            processing_mode: mode(case.mode),
            scope: iri("urn:w3c:tordf")?,
            base: Some(iri(&case.base)?),
            max_bytes: LIMIT,
            max_quads: LIMIT,
            json_literals: if case.jcs {
                JsonLiteralForm::Jcs
            } else {
                JsonLiteralForm::Engine
            },
            rdf_direction: case.direction.map(direction),
            expand_context,
            produce_generalized_rdf: case.generalized,
            limits: ReadLimits::default(),
        };
        let mut reader = JsonLdReader::with_resolver(bytes, options, resolver).map_err(failure)?;
        let mut dataset = Dataset::default();
        while let Some(quad) = reader.next_generalized_quad().await.map_err(failure)? {
            dataset.insert_generalized(&quad);
        }
        Ok(dataset)
    }

    async fn read_plain(bytes: &[u8], direction: Option<Direction>) -> Result<Dataset, Failure> {
        let mut options = ReadOptions::new(iri("urn:w3c:fromrdf:read")?);
        options.rdf_direction = direction.map(self::direction);
        let mut reader = JsonLdReader::new(bytes, options).map_err(failure)?;
        let mut dataset = Dataset::default();
        while let Some(quad) = reader.next_quad().await.map_err(failure)? {
            dataset.insert_quad(&quad);
        }
        Ok(dataset)
    }

    fn write_options(case: &FromRdfCase) -> Result<WriteOptions, Failure> {
        Ok(WriteOptions {
            scope: iri(SCOPE)?,
            max_item_bytes: 1 << 20,
            use_rdf_type: case.rdf_type,
            use_native_types: case.native_types,
            rdf_direction: case.direction.map(direction),
        })
    }

    fn quads(nquads: &[u8]) -> Result<Vec<rdf_structural_model::Quad>, Failure> {
        let text = std::str::from_utf8(nquads).map_err(Failure::crashed)?;
        let syntax =
            rdf_line_codec::LineSyntax::new(iri(SCOPE)?, rdf_line_codec::RdfVersion::V12, 32);
        let mut quads = Vec::new();
        for line in text.lines() {
            let parsed = syntax
                .parse_nquad(line.as_bytes())
                .map_err(Failure::crashed)?;
            quads.extend(parsed);
        }
        Ok(quads)
    }

    /// `write_quad` per quad: the streaming writer, which keeps list cells
    /// typed `rdf:List` explicit (W3C FromRDF `t0016`).
    async fn write_streaming(case: &FromRdfCase, nquads: &[u8]) -> Result<Vec<u8>, Failure> {
        let mut writer = JsonLdWriter::new(Vec::new(), Self::write_options(case)?);
        for quad in Self::quads(nquads)? {
            writer
                .write_quad(&quad)
                .await
                .map_err(|e| Failure::rejected(e, None))?;
        }
        writer
            .finish()
            .await
            .map_err(|e| Failure::rejected(e, None))
    }

    /// `write_indexed_dataset` over an exact index with
    /// `IndexedWriteOptions::fold_list_cell_types`, the W3C FromRDF list folding.
    async fn write_indexed(case: &FromRdfCase, nquads: &[u8]) -> Result<Vec<u8>, Failure> {
        let index = FixtureIndex::new(Self::quads(nquads)?);
        let budget = NonZeroUsize::new(1 << 20).ok_or_else(|| Failure::crashed("zero budget"))?;
        JsonLdWriter::new(Vec::new(), Self::write_options(case)?)
            .write_indexed_dataset(
                &index,
                IndexedWriteOptions::new(budget).fold_list_cell_types(),
            )
            .await
            .map_err(|e| Failure::rejected(e, None))
    }
}

impl Implementation for Ours {
    fn package(&self) -> &'static str {
        "rdf-jsonld-codec"
    }

    fn is_ours(&self) -> bool {
        true
    }

    fn reports_error_codes(&self) -> bool {
        true
    }

    fn no_serializer(&self) -> Option<&'static str> {
        None
    }

    fn to_rdf(&self, case: &ToRdfCase, input: &[u8]) -> Result<Dataset, Failure> {
        runtime()?.block_on(self.read_case(case, input))
    }

    fn writer_modes(&self) -> &'static [WriterMode] {
        &[WriterMode::Ordinary, WriterMode::IndexedListFolding]
    }

    fn round_trip_with(
        &self,
        mode: WriterMode,
        case: &FromRdfCase,
        nquads: &[u8],
        expected: &[u8],
    ) -> Result<(Dataset, Dataset), Failure> {
        runtime()?.block_on(async {
            let written = match mode {
                WriterMode::Ordinary => Self::write_streaming(case, nquads).await?,
                WriterMode::IndexedListFolding => Self::write_indexed(case, nquads).await?,
            };
            let actual = Self::read_plain(&written, case.direction).await?;
            let expected = Self::read_plain(expected, case.direction).await?;
            Ok((actual, expected))
        })
    }
}
