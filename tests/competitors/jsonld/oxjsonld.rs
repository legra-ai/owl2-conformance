//! `oxjsonld` (and `rdf-reader-jsonld`, which wraps its Tokio reader).

use oxjsonld::{
    JsonLdParser, JsonLdProcessingMode, JsonLdRemoteDocument, JsonLdSerializer, JsonLdSyntaxError,
};
use oxrdf::{GraphName, NamedOrBlankNode, Quad, Term};

use super::dataset::{Dataset, Key};
use super::documents::Documents;
use super::guard::Failure;
use super::manifest::{FromRdfCase, Mode, ToRdfCase};
use super::suite::Implementation;

/// `oxjsonld` in its default (non-streaming) profile.
pub struct Oxjsonld {
    documents: Documents,
}

impl Oxjsonld {
    pub fn new(documents: Documents) -> Self {
        Self { documents }
    }
}

/// A shared-model-free view of an `oxrdf` quad.
pub fn insert(dataset: &mut Dataset, quad: &Quad) {
    let subject = match &quad.subject {
        NamedOrBlankNode::NamedNode(node) => Key::Iri(node.as_str().to_owned()),
        NamedOrBlankNode::BlankNode(node) => Key::Blank(node.as_str().to_owned()),
    };
    let object = term(&quad.object);
    let graph = match &quad.graph_name {
        GraphName::DefaultGraph => Key::Default,
        GraphName::NamedNode(node) => Key::Iri(node.as_str().to_owned()),
        GraphName::BlankNode(node) => Key::Blank(node.as_str().to_owned()),
    };
    dataset.insert([
        subject,
        Key::Iri(quad.predicate.as_str().to_owned()),
        object,
        graph,
    ]);
}

/// The key of an `oxrdf` term (triple terms never occur in JSON-LD output).
pub fn term(term: &Term) -> Key {
    match term {
        Term::NamedNode(node) => Key::Iri(node.as_str().to_owned()),
        Term::BlankNode(node) => Key::Blank(node.as_str().to_owned()),
        Term::Literal(literal) => Key::Literal(
            literal.value().to_owned(),
            literal.datatype().as_str().to_owned(),
            literal.language().map(str::to_ascii_lowercase),
        ),
        #[allow(unreachable_patterns)]
        _ => Key::Iri("urn:unexpected:term".to_owned()),
    }
}

fn parse_error(error: JsonLdSyntaxError) -> Failure {
    let code = error.code().map(|code| code.to_string());
    Failure::rejected(error, code)
}

impl Oxjsonld {
    /// Reads a JSON-LD document into a dataset.
    pub fn read(
        documents: &Documents,
        bytes: &[u8],
        base: Option<&str>,
        mode: Mode,
    ) -> Result<Dataset, Failure> {
        let mut parser = JsonLdParser::new().with_processing_mode(match mode {
            Mode::JsonLd10 => JsonLdProcessingMode::JsonLd1_0,
            Mode::JsonLd11 => JsonLdProcessingMode::JsonLd1_1,
        });
        if let Some(base) = base {
            parser = parser
                .with_base_iri(base)
                .map_err(|e| Failure::rejected(e, None))?;
        }
        let documents = documents.clone();
        let parser = parser
            .for_slice(bytes)
            .with_load_document_callback(move |url, _| {
                let document = documents.load(url)?;
                Ok(JsonLdRemoteDocument {
                    document,
                    document_url: url.to_owned(),
                })
            });
        let mut dataset = Dataset::default();
        for quad in parser {
            insert(&mut dataset, &quad.map_err(parse_error)?);
        }
        Ok(dataset)
    }

    fn write(nquads: &[u8]) -> Result<Vec<u8>, Failure> {
        let mut serializer = JsonLdSerializer::new().for_writer(Vec::new());
        for quad in oxttl::NQuadsParser::new().for_slice(nquads) {
            let quad = quad.map_err(Failure::crashed)?;
            serializer
                .serialize_quad(&quad)
                .map_err(|e| Failure::rejected(e, None))?;
        }
        serializer.finish().map_err(|e| Failure::rejected(e, None))
    }
}

impl Implementation for Oxjsonld {
    fn package(&self) -> &'static str {
        "oxjsonld"
    }

    fn reports_error_codes(&self) -> bool {
        true
    }

    fn no_serializer(&self) -> Option<&'static str> {
        None
    }

    fn to_rdf(&self, case: &ToRdfCase, input: &[u8]) -> Result<Dataset, Failure> {
        Self::read(&self.documents, input, Some(&case.base), case.mode)
    }

    fn round_trip(
        &self,
        case: &FromRdfCase,
        nquads: &[u8],
        expected: &[u8],
    ) -> Result<(Dataset, Dataset), Failure> {
        let _ = case;
        let written = Self::write(nquads)?;
        let actual = Self::read(&self.documents, &written, None, Mode::JsonLd11)?;
        let expected = Self::read(&self.documents, expected, None, Mode::JsonLd11)?;
        Ok((actual, expected))
    }
}
