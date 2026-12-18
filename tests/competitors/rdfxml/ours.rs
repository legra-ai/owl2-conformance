//! Our codec: `rdf-xml-codec`, driven exactly as its own `w3c` test drives it.

use std::num::NonZeroUsize;

use iri_rfc3987::Iri;
use oxrdf::vocab::xsd;
use oxrdf::{
    BaseDirection as OxDirection, BlankNode, Graph, Literal, NamedNode, NamedOrBlankNode, Term,
    Triple,
};
use rdf_structural_model as model;
use rdf_xml_codec::{Config, Error, RdfXmlReader, Syntax, Writer, XmlLiteralMode};

use super::implementation::{Implementation, Refusal};
use super::suite::Edition;

/// The scope that names blank nodes; the codec test uses the same.
const SCOPE: &str = "urn:w3c:scope";
/// The reader's and writer's buffer bound.
const BOUND: usize = 8 * 1024 * 1024;

/// `rdf-xml-codec`.
pub struct Ours;

impl Ours {
    fn iri(text: &str) -> Result<Iri<String>, Refusal> {
        Iri::parse_owned(text.to_owned())
            .map_err(|(error, _)| Refusal::Unsupported(format!("IRI {text}: {error}")))
    }

    fn bound() -> NonZeroUsize {
        NonZeroUsize::new(BOUND).unwrap_or(NonZeroUsize::MIN)
    }

    fn runtime() -> Result<tokio::runtime::Runtime, String> {
        tokio::runtime::Builder::new_current_thread()
            .build()
            .map_err(|error| error.to_string())
    }

    fn config(base: &str, edition: Edition) -> Result<Config, Refusal> {
        let syntax = match edition {
            Edition::Rdf11 => Syntax::Rdf11,
            Edition::Rdf12 => Syntax::Rdf12,
        };
        Ok(
            Config::new(Self::iri(SCOPE)?, Self::iri(base)?, Self::bound())
                .with_syntax(syntax)
                .with_xml_literals(XmlLiteralMode::ExclusiveCanonical),
        )
    }

    async fn collect(xml: &[u8], config: Config) -> Result<Graph, Refusal> {
        let mut graph = Graph::new();
        let mut reader = RdfXmlReader::new(xml, config);
        loop {
            match reader.next_triple().await {
                Ok(Some(triple)) => graph.insert(&Self::to_oxrdf(&triple)?),
                Ok(None) => return Ok(graph),
                Err(Error::Syntax(error)) => return Err(Refusal::Syntax(format!("{error:?}"))),
                Err(Error::Xml(error)) => return Err(Refusal::Syntax(format!("{error:?}"))),
                Err(Error::Unsupported(reason)) => {
                    return Err(Refusal::Unsupported(format!("{reason:?}")));
                }
                Err(other) => return Err(Refusal::Unsupported(format!("{other:?}"))),
            };
        }
    }

    /// A blank node named like the model's label, hex-encoded when the label is not a valid name.
    fn blank(label: &str) -> Result<BlankNode, Refusal> {
        BlankNode::new(label).or_else(|_| {
            let hex: String = label.bytes().map(|byte| format!("{byte:02x}")).collect();
            BlankNode::new(format!("b{hex}"))
                .map_err(|error| Refusal::Unsupported(error.to_string()))
        })
    }

    pub(crate) fn to_oxrdf(triple: &model::Triple) -> Result<Triple, Refusal> {
        let bad = |error: &dyn std::fmt::Display| Refusal::Unsupported(error.to_string());
        let subject = match triple.subject() {
            model::Subject::Iri(iri) => {
                NamedOrBlankNode::NamedNode(NamedNode::new(iri.as_str()).map_err(|e| bad(&e))?)
            }
            model::Subject::BlankNode(id) => NamedOrBlankNode::BlankNode(Self::blank(id.label())?),
            model::Subject::Extension(never) => match *never {},
        };
        let predicate = NamedNode::new(triple.predicate().as_str()).map_err(|e| bad(&e))?;
        let object = match triple.object() {
            model::Term::Iri(iri) => {
                Term::NamedNode(NamedNode::new(iri.as_str()).map_err(|e| bad(&e))?)
            }
            model::Term::BlankNode(id) => Term::BlankNode(Self::blank(id.label())?),
            model::Term::Literal(literal) => Term::Literal(Self::literal(literal)?),
            model::Term::Triple(inner) => Term::Triple(Box::new(Self::to_oxrdf(inner)?)),
            model::Term::Extension(never) => match *never {},
        };
        Ok(Triple::new(subject, predicate, object))
    }

    fn literal(literal: &model::Literal) -> Result<Literal, Refusal> {
        let bad = |error: &dyn std::fmt::Display| Refusal::Unsupported(error.to_string());
        Ok(match literal.metadata().facets() {
            model::LiteralFacets::None => Literal::new_typed_literal(
                literal.lexical(),
                NamedNode::new(literal.metadata().datatype().as_str()).map_err(|e| bad(&e))?,
            ),
            model::LiteralFacets::Language(language) => {
                Literal::new_language_tagged_literal(literal.lexical(), language.as_str())
                    .map_err(|e| bad(&e))?
            }
            model::LiteralFacets::Directional {
                language,
                direction,
            } => {
                let direction = match direction {
                    model::BaseDirection::Ltr => OxDirection::Ltr,
                    model::BaseDirection::Rtl => OxDirection::Rtl,
                };
                Literal::new_directional_language_tagged_literal(
                    literal.lexical(),
                    language.as_str(),
                    direction,
                )
                .map_err(|e| bad(&e))?
            }
        })
    }

    fn to_model(triple: &Triple) -> Result<model::Triple, String> {
        let scope = Self::iri(SCOPE).map_err(|_| "scope".to_owned())?;
        let iri =
            |text: &str| Iri::parse_owned(text.to_owned()).map_err(|(error, _)| error.to_string());
        let subject = match &triple.subject {
            NamedOrBlankNode::NamedNode(node) => model::Subject::Iri(iri(node.as_str())?),
            NamedOrBlankNode::BlankNode(node) => model::Subject::BlankNode(
                model::BlankNodeId::try_new(scope.clone(), node.as_str().to_owned())
                    .map_err(|e| e.to_string())?,
            ),
        };
        let object = match &triple.object {
            Term::NamedNode(node) => model::Term::Iri(iri(node.as_str())?),
            Term::BlankNode(node) => model::Term::BlankNode(
                model::BlankNodeId::try_new(scope, node.as_str().to_owned())
                    .map_err(|e| e.to_string())?,
            ),
            Term::Literal(literal) => model::Term::Literal(Self::model_literal(literal, &iri)?),
            Term::Triple(inner) => model::Term::triple(Self::to_model(inner)?),
        };
        Ok(model::Triple::new(
            subject,
            iri(triple.predicate.as_str())?,
            object,
        ))
    }

    fn model_literal(
        literal: &Literal,
        iri: &dyn Fn(&str) -> Result<Iri<String>, String>,
    ) -> Result<model::Literal, String> {
        let tag =
            |text: &str| model::LanguageTag::try_new(text.to_owned()).map_err(|e| e.to_string());
        match (literal.language(), literal.direction()) {
            (Some(language), Some(direction)) => {
                let direction = match direction {
                    OxDirection::Ltr => model::BaseDirection::Ltr,
                    OxDirection::Rtl => model::BaseDirection::Rtl,
                };
                Ok(model::Literal::directional(
                    literal.value(),
                    tag(language)?,
                    direction,
                ))
            }
            (Some(language), None) => Ok(model::Literal::language_tagged(
                literal.value(),
                tag(language)?,
            )),
            (None, _) if literal.datatype() == xsd::STRING => {
                Ok(model::Literal::string(literal.value()))
            }
            (None, _) => model::Literal::typed(literal.value(), iri(literal.datatype().as_str())?)
                .map_err(|e| e.to_string()),
        }
    }
}

impl Implementation for Ours {
    fn package(&self) -> &'static str {
        "rdf-xml-codec"
    }

    fn ours(&self) -> bool {
        true
    }

    fn read(&self, xml: &[u8], base: &str, edition: Edition) -> Result<Graph, Refusal> {
        let config = Self::config(base, edition)?;
        let runtime = Self::runtime().map_err(Refusal::Unsupported)?;
        runtime.block_on(Self::collect(xml, config))
    }

    fn write(&self, graph: &Graph) -> Result<Vec<u8>, String> {
        let triples = graph
            .iter()
            .map(|triple| Self::to_model(&triple.into_owned()))
            .collect::<Result<Vec<_>, _>>()?;
        Self::runtime()?.block_on(async {
            let mut writer = Writer::new(Vec::new(), Self::bound());
            for triple in &triples {
                writer
                    .write(triple)
                    .await
                    .map_err(|error| format!("{error:?}"))?;
            }
            writer.finish().await.map_err(|error| format!("{error:?}"))
        })
    }
}
