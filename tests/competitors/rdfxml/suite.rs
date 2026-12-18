//! The pinned W3C RDF/XML test suites, loaded exactly as the codec's own `w3c` test loads them.
//!
//! The current manifests are used: the RDF 1.1 suite, and the RDF 1.2 evaluation
//! manifest, both with the later exclusive-canonical XML literal expectations
//! (the `5a757a5` overlay of the codec checkout).

use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};

use oxrdf::vocab::rdf;
use oxrdf::{Graph, NamedNode, NamedNodeRef, NamedOrBlankNodeRef, TermRef};

use crate::common::{Fixtures, read};

const MF: &str = "http://www.w3.org/2001/sw/DataAccess/tests/test-manifest#";
const RDFT: &str = "http://www.w3.org/ns/rdftest#";
const REPOSITORY: &str = "rdf-xml-codec";

/// Which RDF/XML edition a suite exercises.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edition {
    /// RDF 1.1 XML Syntax.
    Rdf11,
    /// RDF 1.2 XML Syntax (adds triple terms, base direction, ...).
    Rdf12,
}

impl Edition {
    /// Both editions, in column order.
    pub const ALL: [Self; 2] = [Self::Rdf11, Self::Rdf12];

    /// The label used in suite titles.
    pub fn label(self) -> &'static str {
        match self {
            Self::Rdf11 => "RDF/XML 1.1",
            Self::Rdf12 => "RDF/XML 1.2",
        }
    }

    fn directory(self) -> &'static str {
        match self {
            Self::Rdf11 => "rdf11",
            Self::Rdf12 => "rdf12",
        }
    }

    fn manifest_base(self) -> &'static str {
        match self {
            Self::Rdf11 => "https://w3c.github.io/rdf-tests/rdf/rdf11/rdf-xml/manifest.ttl",
            Self::Rdf12 => "https://w3c.github.io/rdf-tests/rdf/rdf12/rdf-xml/eval/manifest.ttl",
        }
    }

    /// The expected-result files the later revision replaces.
    fn overlay_results(self) -> &'static [&'static str] {
        match self {
            Self::Rdf11 => &["xml-canon/test001.nt", "xml-canon/test002.nt"],
            Self::Rdf12 => &["rdf12-xml-an-13.nt", "rdf12-xml-an-14.nt"],
        }
    }
}

/// One manifest entry with its input and (for evaluation tests) expected graph.
pub struct Case {
    /// The manifest name, e.g. `xml-canon-test001`.
    pub name: String,
    /// The document IRI: it supplies the base.
    pub base: String,
    /// The RDF/XML document.
    pub xml: Vec<u8>,
    /// `Some` for evaluation tests, `None` for negative syntax tests.
    pub expected: Option<Graph>,
}

/// One edition's cases.
pub struct Suite {
    /// The edition.
    pub edition: Edition,
    /// Every manifest entry, in manifest order.
    pub cases: Vec<Case>,
}

impl Suite {
    /// Loads and checks one edition from the pinned checkout.
    pub fn load(fixtures: &Fixtures, edition: Edition) -> Result<Self, String> {
        let w3c = fixtures.path(REPOSITORY, "tests/w3c");
        let directory = w3c.join(edition.directory());
        let overlay = w3c.join("5a757a5").join(edition.directory());
        let manifest_directory = match edition {
            Edition::Rdf11 => &directory,
            Edition::Rdf12 => &overlay,
        };
        let manifest = parse_turtle(
            &read(&manifest_directory.join("manifest.ttl")),
            Some(edition.manifest_base()),
        )?;
        let (base, entries) = Entries::of(&manifest)?;
        let mut cases = Vec::new();
        for entry in entries {
            let xml = read(&resolve(&directory, &base, &entry.action)?);
            let expected = match &entry.result {
                None => None,
                Some(result) => {
                    let relative = result.strip_prefix(&base).unwrap_or(result);
                    let home = if edition.overlay_results().contains(&relative) {
                        &overlay
                    } else {
                        &directory
                    };
                    Some(parse_ntriples(&read(&resolve(home, &base, result)?))?)
                }
            };
            cases.push(Case {
                name: entry.name,
                base: entry.action,
                xml,
                expected,
            });
        }
        Ok(Self { edition, cases })
    }
}

struct Entry {
    name: String,
    action: String,
    result: Option<String>,
}

struct Entries;

impl Entries {
    fn of(graph: &Graph) -> Result<(String, Vec<Entry>), String> {
        let manifest_class = NamedNode::new_unchecked(format!("{MF}Manifest"));
        let manifests: Vec<_> = graph
            .subjects_for_predicate_object(rdf::TYPE, manifest_class.as_ref())
            .collect();
        let [manifest] = manifests.as_slice() else {
            return Err("expected exactly one manifest".to_owned());
        };
        let base = iri(unique(
            graph,
            *manifest,
            property("assumedTestBase").as_ref(),
        )?)?;
        let mut cell = unique(graph, *manifest, property("entries").as_ref())?;
        let (name_property, action_property, result_property) =
            (property("name"), property("action"), property("result"));
        let mut seen = HashSet::new();
        let mut entries = Vec::new();
        while cell != TermRef::NamedNode(rdf::NIL) {
            let list = resource(cell)?;
            if !seen.insert(list) {
                return Err("list cycle in the manifest".to_owned());
            }
            let entry = resource(unique(graph, list, rdf::FIRST)?)?;
            let class = iri(unique(graph, entry, rdf::TYPE)?)?;
            let TermRef::Literal(name) = unique(graph, entry, name_property.as_ref())? else {
                return Err("fixture name is not a literal".to_owned());
            };
            let action = iri(unique(graph, entry, action_property.as_ref())?)?;
            let result = match class.strip_prefix(RDFT) {
                Some("TestXMLEval") => Some(iri(unique(graph, entry, result_property.as_ref())?)?),
                Some("TestXMLNegativeSyntax") => None,
                _ => return Err(format!("unrecognized test class {class}")),
            };
            entries.push(Entry {
                name: name.value().to_owned(),
                action,
                result,
            });
            cell = unique(graph, list, rdf::REST)?;
        }
        Ok((base, entries))
    }
}

fn property(name: &str) -> NamedNode {
    NamedNode::new_unchecked(format!("{MF}{name}"))
}

fn unique<'a>(
    graph: &'a Graph,
    subject: NamedOrBlankNodeRef<'a>,
    predicate: NamedNodeRef<'_>,
) -> Result<TermRef<'a>, String> {
    let mut values = graph.objects_for_subject_predicate(subject, predicate);
    let first = values
        .next()
        .ok_or_else(|| format!("missing {subject} {predicate}"))?;
    if values.next().is_some() {
        return Err(format!("duplicate {subject} {predicate}"));
    }
    Ok(first)
}

fn resource(term: TermRef<'_>) -> Result<NamedOrBlankNodeRef<'_>, String> {
    match term {
        TermRef::NamedNode(node) => Ok(node.into()),
        TermRef::BlankNode(node) => Ok(node.into()),
        _ => Err("manifest reference must be a resource".to_owned()),
    }
}

fn iri(term: TermRef<'_>) -> Result<String, String> {
    match term {
        TermRef::NamedNode(node) => Ok(node.as_str().to_owned()),
        _ => Err("expected a manifest IRI".to_owned()),
    }
}

fn resolve(directory: &Path, base: &str, iri: &str) -> Result<PathBuf, String> {
    let relative = Path::new(
        iri.strip_prefix(base)
            .ok_or("fixture outside the manifest base")?,
    );
    if !relative
        .components()
        .all(|part| matches!(part, Component::Normal(_)))
    {
        return Err(format!("unsafe fixture path {iri}"));
    }
    Ok(directory.join(relative))
}

fn parse_turtle(bytes: &[u8], base: Option<&str>) -> Result<Graph, String> {
    let mut parser = oxttl::TurtleParser::new();
    if let Some(base) = base {
        parser = parser
            .with_base_iri(base)
            .map_err(|error| error.to_string())?;
    }
    parser
        .for_slice(bytes)
        .collect::<Result<Graph, _>>()
        .map_err(|error| error.to_string())
}

/// Parses an N-Triples document (RDF 1.2 syntax included).
pub fn parse_ntriples(bytes: &[u8]) -> Result<Graph, String> {
    oxttl::NTriplesParser::new()
        .for_slice(bytes)
        .collect::<Result<Graph, _>>()
        .map_err(|error| error.to_string())
}
