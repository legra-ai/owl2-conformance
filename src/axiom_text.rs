//! One axiom in OWL 2 Functional-Style Syntax, for report lines.

use std::fmt;
use std::num::NonZeroUsize;

use futures_util::FutureExt as _;
use owl_functional_codec::{Event, FunctionalWriter, WriteLimits};
use owl_structural_model::{Axiom, OntologyId};

const AXIOM_BYTES: NonZeroUsize = NonZeroUsize::new(64 * 1024).unwrap();

/// Renders an axiom with owl-functional-codec's writer into memory.
pub(crate) struct AxiomText<'a>(pub(crate) &'a Axiom);

impl AxiomText<'_> {
    /// The writer's output for the axiom alone; writing into a `Vec` never
    /// waits, so the future completes on its first poll.
    fn render(&self) -> Option<String> {
        let limits = || WriteLimits {
            event_bytes: AXIOM_BYTES,
            prefixes: 0,
        };
        let header = Event::Ontology(OntologyId::anonymous());
        let mut writer = FunctionalWriter::new(Vec::new(), limits());
        writer.write_event(&header).now_or_never()?.ok()?;
        let header = writer.into_inner().len();
        let mut writer = FunctionalWriter::new(Vec::new(), limits());
        writer
            .write_event(&Event::Ontology(OntologyId::anonymous()))
            .now_or_never()?
            .ok()?;
        writer
            .write_event(&Event::Axiom(Box::new(self.0.clone())))
            .now_or_never()?
            .ok()?;
        let bytes = writer.into_inner();
        Some(String::from_utf8_lossy(&bytes[header..]).trim().to_owned())
    }
}

impl fmt::Display for AxiomText<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.render() {
            Some(text) => formatter.write_str(&text),
            None => write!(formatter, "{:?}", self.0),
        }
    }
}
