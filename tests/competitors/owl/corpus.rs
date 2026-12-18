//! The pinned W3C OWL 2 test-case manifest (`corpus/owl2-testcases-all.rdf`).

use std::collections::BTreeMap;
use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;

use oxrdf::Term;
use oxrdfxml::RdfXmlParser;

const MANIFEST: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/corpus/owl2-testcases-all.rdf");
const TEST: &str = "http://www.w3.org/2007/OWL/testOntology#";
const RDF_TYPE: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";

/// The role an ontology plays in a test case.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Role {
    Premise,
    Conclusion,
    NonConclusion,
    Input,
}

impl Role {
    fn of_suffix(suffix: &str) -> Option<Self> {
        match suffix {
            "PremiseOntology" => Some(Self::Premise),
            "ConclusionOntology" => Some(Self::Conclusion),
            "NonConclusionOntology" => Some(Self::NonConclusion),
            "InputOntology" => Some(Self::Input),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Premise => "premise",
            Self::Conclusion => "conclusion",
            Self::NonConclusion => "non-conclusion",
            Self::Input => "input",
        }
    }
}

/// A profile or species label of the test ontology.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Label {
    Dl,
    El,
    Ql,
    Rl,
}

impl Label {
    pub const ALL: [Self; 4] = [Self::Dl, Self::El, Self::Ql, Self::Rl];

    fn of(local: &str) -> Option<Self> {
        match local {
            "DL" => Some(Self::Dl),
            "EL" => Some(Self::El),
            "QL" => Some(Self::Ql),
            "RL" => Some(Self::Rl),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Dl => "DL",
            Self::El => "EL",
            Self::Ql => "QL",
            Self::Rl => "RL",
        }
    }
}

/// The renderings of one ontology role.
#[derive(Default, Clone, Debug)]
pub struct Rendering {
    pub functional: Option<String>,
    pub rdf_xml: Option<String>,
}

/// One manifest entry.
#[derive(Default, Debug)]
pub struct Case {
    pub id: String,
    approved: bool,
    species_dl: bool,
    profiles: Vec<Label>,
    pub roles: BTreeMap<Role, Rendering>,
    pub imported: Vec<String>,
    pub ontology_iri: Option<String>,
}

impl Case {
    /// Whether the case is labelled with `label`.
    pub fn expects(&self, label: Label) -> bool {
        match label {
            Label::Dl => self.species_dl,
            other => self.profiles.contains(&other),
        }
    }
}

/// One ontology role of one approved case, with its renderings.
pub struct Subject<'a> {
    /// `<case>/<role>`, the id used in the failure list.
    pub id: String,
    pub rendering: &'a Rendering,
}

impl Case {
    /// The local name of the case IRI.
    pub fn local(&self) -> &str {
        self.id.rsplit('/').next().unwrap_or(&self.id)
    }
}

/// Every manifest entry, keyed by IRI.
pub struct Corpus {
    cases: BTreeMap<String, Case>,
}

impl Corpus {
    pub fn load() -> Result<Self, String> {
        let path = PathBuf::from(MANIFEST);
        let file = File::open(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut cases: BTreeMap<String, Case> = BTreeMap::new();
        for triple in RdfXmlParser::new().for_reader(BufReader::new(file)) {
            let triple = triple.map_err(|e| format!("manifest: {e}"))?;
            let oxrdf::NamedOrBlankNode::NamedNode(subject) = &triple.subject else {
                continue;
            };
            let entry = cases
                .entry(subject.as_str().to_owned())
                .or_insert_with(|| Case {
                    id: subject.as_str().to_owned(),
                    ..Case::default()
                });
            entry.observe(triple.predicate.as_str(), &triple.object);
        }
        Ok(Self { cases })
    }

    /// The approved cases, in IRI order.
    pub fn approved(&self) -> impl Iterator<Item = &Case> {
        self.cases.values().filter(|case| case.approved)
    }

    /// Every ontology role of every approved case.
    pub fn subjects(&self) -> Vec<Subject<'_>> {
        // bounded: the pinned W3C corpus (a few hundred roles)
        let mut subjects = Vec::new();
        for case in self.approved() {
            for (role, rendering) in &case.roles {
                subjects.push(Subject {
                    id: format!("{}/{}", case.local(), role.name()),
                    rendering,
                });
            }
        }
        subjects
    }

    pub fn entry(&self, iri: &str) -> Option<&Case> {
        self.cases.get(iri)
    }
}

impl Case {
    fn observe(&mut self, predicate: &str, object: &Term) {
        if predicate == RDF_TYPE {
            return;
        }
        let Some(property) = predicate.strip_prefix(TEST) else {
            return;
        };
        match (property, object) {
            ("status", Term::NamedNode(value)) => {
                self.approved = value.as_str() == format!("{TEST}Approved");
            }
            ("species", Term::NamedNode(value)) => {
                let local = value.as_str().strip_prefix(TEST).unwrap_or_default();
                self.species_dl |= Label::of(local) == Some(Label::Dl);
            }
            ("profile", Term::NamedNode(value)) => {
                let local = value.as_str().strip_prefix(TEST).unwrap_or_default();
                if let Some(label) = Label::of(local) {
                    self.profiles.push(label);
                }
            }
            ("importedOntology", Term::NamedNode(value)) => {
                self.imported.push(value.as_str().to_owned());
            }
            ("importedOntologyIRI", Term::NamedNode(value)) => {
                self.ontology_iri = Some(value.as_str().to_owned());
            }
            (property, Term::Literal(literal)) => self.rendering(property, literal.value()),
            _ => {}
        }
    }

    fn rendering(&mut self, property: &str, text: &str) {
        let (functional, suffix) = match property.strip_prefix("fs") {
            Some(suffix) => (true, suffix),
            None => match property.strip_prefix("rdfXml") {
                Some(suffix) => (false, suffix),
                None => return,
            },
        };
        let Some(role) = Role::of_suffix(suffix) else {
            return;
        };
        let slot = self.roles.entry(role).or_default();
        if functional {
            slot.functional = Some(text.to_owned());
        } else {
            slot.rdf_xml = Some(text.to_owned());
        }
    }
}
