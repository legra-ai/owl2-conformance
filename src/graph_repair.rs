//! Malformed RDF/XML test graphs: each malformation is detected from the
//! graph itself, documented in `ERRATA.md`, and repaired only to show that
//! the case's labels hold once it is fixed. The unrepaired graph keeps its
//! "not an OWL 2 DL ontology document" verdict.

use iri_rfc3987::Iri;
use rdf_structural_model::{Subject, Term, Triple};

use crate::erratum::Erratum;
use crate::graph::Graph;
use crate::vocabulary::RDF_TYPE;

const RDF_REST: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#rest";
const RDF_NIL: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#nil";
const OWL_ONE_OF: &str = "http://www.w3.org/2002/07/owl#oneOf";
const OWL_CLASS: &str = "http://www.w3.org/2002/07/owl#Class";
const OWL_NAMED_INDIVIDUAL: &str = "http://www.w3.org/2002/07/owl#NamedIndividual";

/// One malformation of a test graph that the reverse mapping refuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GraphRepair {
    /// A list cell's `rdf:rest` is an IRI other than `rdf:nil`, so the
    /// sequence never ends (Mapping §3, Table 3).
    ListEndsInIri,
    /// A blank node is typed `owl:NamedIndividual`; the declaration pattern
    /// matches only an IRI (Mapping §3.1.2, Table 7).
    BlankNamedIndividual,
    /// A blank `owl:oneOf` node over individuals has no `rdf:type
    /// owl:Class`, which Mapping §3.2.4 Table 13 requires.
    UntypedBlankOneOf,
}

impl GraphRepair {
    const ALL: [Self; 3] = [
        Self::ListEndsInIri,
        Self::BlankNamedIndividual,
        Self::UntypedBlankOneOf,
    ];

    /// The first malformation `graph` has.
    pub(crate) fn of(graph: &Graph) -> Option<Self> {
        Self::ALL.into_iter().find(|repair| {
            graph
                .triples()
                .iter()
                .any(|triple| repair.matches(graph, triple))
        })
    }

    /// The erratum documenting this malformation.
    pub(crate) const fn erratum(self) -> Erratum {
        match self {
            Self::ListEndsInIri => Erratum::ListEndsInIri,
            Self::BlankNamedIndividual => Erratum::BlankNamedIndividual,
            Self::UntypedBlankOneOf => Erratum::UntypedBlankOneOf,
        }
    }

    /// `graph` with every occurrence of this malformation fixed.
    pub(crate) fn repaired(self, graph: &Graph) -> Graph {
        let mut repaired = Graph::default();
        for triple in graph.triples() {
            if !self.matches(graph, triple) {
                repaired.insert(triple.clone());
                continue;
            }
            match self {
                Self::ListEndsInIri => repaired.insert(Triple::new(
                    triple.subject().clone(),
                    triple.predicate().clone(),
                    Term::Iri(iri(RDF_NIL)),
                )),
                Self::BlankNamedIndividual => {}
                Self::UntypedBlankOneOf => {
                    repaired.insert(triple.clone());
                    repaired.insert(Triple::new(
                        triple.subject().clone(),
                        iri(RDF_TYPE),
                        Term::Iri(iri(OWL_CLASS)),
                    ));
                }
            }
        }
        repaired
    }

    fn matches(self, graph: &Graph, triple: &Triple) -> bool {
        let predicate = triple.predicate().as_str();
        match self {
            Self::ListEndsInIri => {
                predicate == RDF_REST
                    && matches!(triple.object(), Term::Iri(end) if end.as_str() != RDF_NIL)
            }
            Self::BlankNamedIndividual => {
                matches!(triple.subject(), Subject::BlankNode(_))
                    && predicate == RDF_TYPE
                    && matches!(triple.object(), Term::Iri(kind)
                        if kind.as_str() == OWL_NAMED_INDIVIDUAL)
            }
            Self::UntypedBlankOneOf => {
                matches!(triple.subject(), Subject::BlankNode(_))
                    && predicate == OWL_ONE_OF
                    && !graph.has_outgoing(triple.subject(), RDF_TYPE)
                    && graph
                        .first_member(triple.object())
                        .is_some_and(|member| !matches!(member, Term::Literal(_)))
            }
        }
    }
}

fn iri(value: &str) -> Iri<String> {
    Iri::parse_owned(value.to_owned()).expect("valid vocabulary IRI")
}
