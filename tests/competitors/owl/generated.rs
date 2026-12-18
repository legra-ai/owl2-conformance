//! OWL/XML and Manchester documents for the syntaxes the corpus does not
//! render: every Functional document our codec reads is written back out by
//! our OWL/XML and Manchester writers, giving the competitors' readers
//! third-party text to parse.

use std::num::NonZeroUsize;

use iri_rfc3987::Iri;
use owl_functional_codec::{Event, FunctionalReader, Limits as ReadLimits};
use owl_manchester_codec::{DocumentEvent, ManchesterWriter, RenderLimits};
use owl_structural_model::{
    Annotation, AnnotationSubject, Axiom, ClassExpression, Individual, OntologyId,
};
use owl_xml_codec::{OntologyEvent, OwlXmlWriter, WriteLimits};

use super::corpus::Corpus;

const BYTES: NonZeroUsize = NonZeroUsize::new(1024 * 1024).unwrap();
const PREFIXES: usize = 1024;

/// A document written by one of our writers.
pub struct Written {
    /// `<case>/<role>` of the Functional rendering it came from.
    pub id: String,
    pub text: String,
}

/// The generated documents.
#[derive(Default)]
pub struct Generated {
    pub owl_xml: Vec<Written>,
    pub manchester: Vec<Written>,
}

/// One Functional document read by our codec.
struct Document {
    id: OntologyId,
    imports: Vec<Iri<String>>,
    annotations: Vec<Annotation>,
    axioms: Vec<Axiom>,
}

impl Generated {
    pub async fn of(corpus: &Corpus) -> Self {
        let mut generated = Self::default();
        for subject in corpus.subjects() {
            let Some(text) = &subject.rendering.functional else {
                continue;
            };
            let Ok(scope) =
                Iri::parse_owned(format!("urn:owl2-conformance:competitors:{}", subject.id))
            else {
                continue;
            };
            let Ok(document) = Document::read(text, &scope).await else {
                continue;
            };
            if let Ok(text) = document.owl_xml().await {
                generated.owl_xml.push(Written {
                    id: subject.id.clone(),
                    text,
                });
            }
            if let Ok(text) = document.manchester(&scope).await {
                generated.manchester.push(Written {
                    id: subject.id.clone(),
                    text,
                });
            }
        }
        generated
    }
}

impl Document {
    async fn read(text: &str, scope: &Iri<String>) -> Result<Self, String> {
        let limits = ReadLimits {
            token_bytes: BYTES,
            prefixes: PREFIXES,
        };
        let mut reader =
            FunctionalReader::new(text.as_bytes(), limits).with_blank_node_scope(scope.clone());
        let mut document = Self {
            id: OntologyId::anonymous(),
            imports: Vec::new(),
            annotations: Vec::new(),
            axioms: Vec::new(),
        };
        loop {
            match reader.next_event().await.map_err(|e| format!("{e:?}"))? {
                Some(Event::Prefix { .. }) => {}
                Some(Event::Ontology(id)) => document.id = id,
                Some(Event::Import(iri)) => document.imports.push(iri),
                Some(Event::OntologyAnnotation(annotation)) => {
                    document.annotations.push(*annotation)
                }
                Some(Event::Axiom(axiom)) => document.axioms.push(*axiom),
                Some(Event::End) => return Ok(document),
                None => return Err("input ended before End".to_owned()),
            }
        }
    }

    async fn owl_xml(&self) -> Result<String, String> {
        let mut bytes: Vec<u8> = Vec::new();
        let failure = |e: &dyn std::fmt::Debug| format!("{e:?}");
        {
            let mut writer = OwlXmlWriter::new(
                &mut bytes,
                WriteLimits {
                    event_bytes: BYTES,
                    prefixes: PREFIXES,
                },
            );
            writer
                .write_event(&OntologyEvent::Ontology(self.id.clone()))
                .await
                .map_err(|e| failure(&e))?;
            for import in &self.imports {
                writer
                    .write_event(&OntologyEvent::Import(import.clone()))
                    .await
                    .map_err(|e| failure(&e))?;
            }
            for annotation in &self.annotations {
                let event = OntologyEvent::OntologyAnnotation(Box::new(annotation.clone()));
                writer.write_event(&event).await.map_err(|e| failure(&e))?;
            }
            for axiom in &self.axioms {
                let event = OntologyEvent::Axiom(Box::new(axiom.clone()));
                writer.write_event(&event).await.map_err(|e| failure(&e))?;
            }
            writer.finish().await.map_err(|e| failure(&e))?;
        }
        String::from_utf8(bytes).map_err(|e| e.to_string())
    }

    async fn manchester(&self, scope: &Iri<String>) -> Result<String, String> {
        let mut bytes: Vec<u8> = Vec::new();
        let failure = |e: &dyn std::fmt::Debug| format!("{e:?}");
        {
            let limits = RenderLimits {
                output_bytes: BYTES,
                iri_bytes: BYTES,
                depth: 32,
            };
            let mut writer = ManchesterWriter::new(&mut bytes, limits)
                .map_err(|e| failure(&e))?
                .with_blank_scope(scope.clone());
            writer
                .write_event(&DocumentEvent::Ontology(self.id.clone()))
                .await
                .map_err(|e| failure(&e))?;
            for import in &self.imports {
                writer
                    .write_event(&DocumentEvent::Import(import.clone()))
                    .await
                    .map_err(|e| failure(&e))?;
            }
            for annotation in &self.annotations {
                let event = DocumentEvent::OntologyAnnotation(Box::new(annotation.clone()));
                writer.write_event(&event).await.map_err(|e| failure(&e))?;
            }
            for axiom in self.frame_order() {
                let event = DocumentEvent::Axiom(Box::new(axiom.clone()));
                writer.write_event(&event).await.map_err(|e| failure(&e))?;
            }
            writer
                .write_event(&DocumentEvent::End)
                .await
                .map_err(|e| failure(&e))?;
        }
        String::from_utf8(bytes).map_err(|e| e.to_string())
    }

    /// The axioms in an order a frame-based writer accepts: each annotation
    /// assertion about an IRI follows the first axiom that opens that IRI's frame.
    fn frame_order(&self) -> Vec<&Axiom> {
        let framed: std::collections::BTreeSet<&str> =
            self.axioms.iter().filter_map(framed_iri).collect(); // bounded: one test document
        let mut attached: std::collections::HashMap<&str, Vec<&Axiom>> = Default::default(); // bounded: one test document
        for axiom in &self.axioms {
            if let Some(subject) = annotated_iri(axiom).filter(|iri| framed.contains(iri)) {
                attached.entry(subject).or_default().push(axiom);
            }
        }
        let mut ordered = Vec::with_capacity(self.axioms.len());
        for axiom in &self.axioms {
            if annotated_iri(axiom).is_some_and(|iri| framed.contains(iri)) {
                continue;
            }
            ordered.push(axiom);
            if let Some(iri) = framed_iri(axiom)
                && let Some(annotations) = attached.remove(iri)
            {
                ordered.extend(annotations);
            }
        }
        ordered
    }
}

/// The IRI whose frame `axiom` opens in Manchester Syntax.
fn framed_iri(axiom: &Axiom) -> Option<&str> {
    match axiom {
        Axiom::Declaration { entity, .. } => Some(entity.iri().as_str()),
        Axiom::SubClassOf {
            sub_class: ClassExpression::Named(class),
            ..
        } => Some(class.as_str()),
        Axiom::ClassAssertion {
            individual: Individual::Named(individual),
            ..
        }
        | Axiom::ObjectPropertyAssertion {
            source: Individual::Named(individual),
            ..
        }
        | Axiom::DataPropertyAssertion {
            source: Individual::Named(individual),
            ..
        } => Some(individual.as_str()),
        _ => None,
    }
}

fn annotated_iri(axiom: &Axiom) -> Option<&str> {
    match axiom {
        Axiom::AnnotationAssertion {
            subject: AnnotationSubject::Iri(iri),
            ..
        } => Some(iri.as_str()),
        _ => None,
    }
}
