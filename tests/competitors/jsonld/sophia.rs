//! `sophia_jsonld` (json-ld 0.15 underneath): async parser, in-memory serializer.

use std::sync::Arc;

use sophia_api::quad::{Quad as _, Spog};
use sophia_api::serializer::QuadSerializer;
use sophia_api::source::QuadSource;
use sophia_api::term::{SimpleTerm, Term, TermKind};
use sophia_jsonld::json_ld::ProcessingMode;
use sophia_jsonld::json_ld::rdf::RdfDirection;
use sophia_jsonld::loader::FsLoader;
use sophia_jsonld::vocabulary::ArcIri;
use sophia_jsonld::{JsonLdOptions, JsonLdParser, JsonLdSerializer};
use sophia_turtle::parser::nq;

use super::dataset::{Dataset, Key};
use super::documents::Documents;
use super::guard::Failure;
use super::manifest::{Direction, FromRdfCase, Mode, ToRdfCase};
use super::suite::Implementation;

/// `sophia_jsonld` with the manifest base mounted on the fixture directory.
pub struct Sophia {
    documents: Documents,
}

impl Sophia {
    pub fn new(documents: Documents) -> Self {
        Self { documents }
    }

    fn read(&self, bytes: &[u8], case: Option<&ToRdfCase>) -> Result<Dataset, Failure> {
        let text = std::str::from_utf8(bytes).map_err(Failure::crashed)?;
        let base = self.documents.base().to_owned();
        let root = self.documents.root().to_owned();
        let mut options = JsonLdOptions::new().with_document_loader_closure(move || {
            let mut loader = FsLoader::default();
            loader.mount(ArcIri::new_unchecked(Arc::from(base.as_str())), &root);
            loader
        });
        if let Some(case) = case {
            options = options.with_base(arc_iri(&case.base)?);
            options = options.with_processing_mode(match case.mode {
                Mode::JsonLd10 => ProcessingMode::JsonLd1_0,
                Mode::JsonLd11 => ProcessingMode::JsonLd1_1,
            });
            options = options.with_produce_generalized_rdf(case.generalized);
            if let Some(direction) = case.direction {
                options = options.with_rdf_direction(match direction {
                    Direction::I18nDatatype => RdfDirection::I18nDatatype,
                    Direction::CompoundLiteral => RdfDirection::CompoundLiteral,
                });
            }
            if let Some(context) = &case.expand_context {
                options = options.with_expand_context(arc_iri(context)?);
            }
        }
        let parser = JsonLdParser::new_with_options(options);
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(Failure::crashed)?;
        let mut dataset = Dataset::default();
        runtime
            .block_on(parser.async_parse_str(text))
            .for_each_quad(|quad| {
                let ([s, p, o], g) = quad.spog();
                dataset.insert([key(s), key(p), key(o), g.map_or(Key::Default, key)]);
            })
            .map_err(|e| Failure::rejected(format!("{e:?}"), None))?;
        Ok(dataset)
    }
}

fn arc_iri(text: &str) -> Result<sophia_jsonld::vocabulary::ArcIri, Failure> {
    sophia_api::prelude::Iri::new(text)
        .map(|iri| iri.map_unchecked(Arc::from))
        .map_err(|e| Failure::rejected(e, None))
}

fn key<T: Term>(term: T) -> Key {
    match term.kind() {
        TermKind::Iri => Key::Iri(term.iri().map_or_else(String::new, |iri| iri.to_string())),
        TermKind::BlankNode => Key::Blank(
            term.bnode_id()
                .map_or_else(String::new, |id| id.to_string()),
        ),
        TermKind::Literal => Key::Literal(
            term.lexical_form()
                .map_or_else(String::new, |lexical| lexical.to_string()),
            term.datatype()
                .map_or_else(String::new, |datatype| datatype.to_string()),
            term.language_tag()
                .map(|tag| tag.as_str().to_ascii_lowercase()),
        ),
        _ => Key::Iri("urn:unexpected:term".to_owned()),
    }
}

impl Implementation for Sophia {
    fn package(&self) -> &'static str {
        "sophia_jsonld"
    }

    fn no_serializer(&self) -> Option<&'static str> {
        None
    }

    fn to_rdf(&self, case: &ToRdfCase, input: &[u8]) -> Result<Dataset, Failure> {
        self.read(input, Some(case))
    }

    fn round_trip(
        &self,
        _case: &FromRdfCase,
        nquads: &[u8],
        expected: &[u8],
    ) -> Result<(Dataset, Dataset), Failure> {
        let text = std::str::from_utf8(nquads).map_err(Failure::crashed)?;
        let quads: Vec<Spog<SimpleTerm<'static>>> = nq::parse_str(text)
            .collect_quads()
            .map_err(Failure::crashed)?;
        let mut sink = Vec::new();
        JsonLdSerializer::new(&mut sink)
            .serialize_dataset(&quads)
            .map_err(|e| Failure::rejected(format!("{e:?}"), None))?;
        Ok((self.read(&sink, None)?, self.read(expected, None)?))
    }
}
