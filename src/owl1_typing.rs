//! OWL 1 DL property typing in RDF graphs.
//!
//! OWL 1 DL required every object property to be typed `owl:ObjectProperty`
//! explicitly. OWL 2 relaxes this for backward compatibility: Mapping §3.1.2
//! Table 6 adds `owl:ObjectProperty` to every property typed
//! `owl:InverseFunctionalProperty`, `owl:TransitiveProperty` or
//! `owl:SymmetricProperty`. Species labels carried over from the OWL 1
//! WebOnt suite can therefore call a graph "not DL" that OWL 2 types fully.

use std::collections::HashSet;

use rdf_structural_model::{Subject, Term};

use crate::graph::Graph;
use crate::vocabulary::RDF_TYPE;

const OWL: &str = "http://www.w3.org/2002/07/owl#";

/// The `rdf:type` objects that Table 6 turns into an object property.
const TABLE_6_TYPES: [&str; 3] = [
    "InverseFunctionalProperty",
    "TransitiveProperty",
    "SymmetricProperty",
];

impl Graph {
    /// Whether some property is an object property only through Mapping
    /// Table 6: typed with an OWL 1 characteristic but never
    /// `owl:ObjectProperty`. Only a graph with an ontology header counts: one
    /// without is not an OWL 2 DL ontology document anyway (Mapping §3.1.2).
    pub(crate) fn types_properties_by_characteristic_only(&self) -> bool {
        // bounded: one test document
        let mut characteristic: HashSet<&str> = HashSet::new();
        // bounded: one test document
        let mut explicit: HashSet<&str> = HashSet::new();
        let mut header = false;
        for triple in self.triples() {
            if triple.predicate().as_str() != RDF_TYPE {
                continue;
            }
            let Term::Iri(class) = triple.object() else {
                continue;
            };
            let local = class.as_str().strip_prefix(OWL);
            header |= local == Some("Ontology");
            let Subject::Iri(subject) = triple.subject() else {
                continue;
            };
            match local {
                Some("ObjectProperty") => {
                    explicit.insert(subject.as_str());
                }
                Some(local) if TABLE_6_TYPES.contains(&local) => {
                    characteristic.insert(subject.as_str());
                }
                _ => {}
            }
        }
        header
            && characteristic
                .iter()
                .any(|property| !explicit.contains(property))
    }
}
