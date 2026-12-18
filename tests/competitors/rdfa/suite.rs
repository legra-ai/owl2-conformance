//! The pinned RDFa 1.1 manifest and fixtures, and the SPARQL ASK verdict.

use std::collections::BTreeMap;

use oxigraph::io::{RdfFormat, RdfParser};
use oxigraph::model::{GraphNameRef, QuadRef, Term};
use oxigraph::sparql::{QueryResults, SparqlEvaluator};
use oxigraph::store::Store;
use serde_json::Value;

use super::host::Host;
use crate::common::{Fixtures, read};

const REPOSITORY: &str = "rdf-rdfa-codec";

/// One selected manifest case, rendered for its host language.
pub struct Case {
    /// The four-digit suite id.
    pub id: String,
    /// The expected result of the ASK query.
    pub expected: bool,
    /// Whether the case needs a processor option nobody here supports (`rdfagraph=processor`).
    pub needs_option: bool,
    /// The rendered document.
    pub document: String,
    /// The ASK query text, paths substituted.
    pub query: String,
    /// The document IRI: input base, query base and blank-node scope.
    pub base: String,
}

/// The pinned manifest and the fixture strings.
pub struct Suite {
    manifest: Store,
    html: BTreeMap<String, Value>,
    xml: BTreeMap<String, Value>,
    inlist: Vec<Value>,
}

impl Suite {
    /// Reads the manifest and fixtures from the pinned checkout.
    pub fn load(fixtures: &Fixtures) -> Result<Self, String> {
        let w3c = fixtures.path(REPOSITORY, "tests/w3c");
        let manifest = Store::new().map_err(|error| error.to_string())?;
        manifest
            .load_from_reader(
                RdfParser::from_format(RdfFormat::Turtle),
                read(&w3c.join("manifest.ttl")).as_slice(),
            )
            .map_err(|error| error.to_string())?;
        let rows = |name: &str| -> Result<Vec<Value>, String> {
            let text =
                String::from_utf8(read(&w3c.join(name))).map_err(|error| error.to_string())?;
            text.lines()
                .map(|line| serde_json::from_str(line).map_err(|error| error.to_string()))
                .collect()
        };
        let by_id = |rows: Vec<Value>| -> Result<BTreeMap<String, Value>, String> {
            rows.into_iter()
                .map(|row| {
                    Ok((
                        row["id"].as_str().ok_or("fixture without id")?.to_owned(),
                        row,
                    ))
                })
                .collect()
        };
        Ok(Self {
            manifest,
            html: by_id(rows("html-fixtures.jsonl")?)?,
            xml: by_id(rows("xml-fixtures.jsonl")?)?,
            inlist: rows("inlist-fixtures.jsonl")?,
        })
    }

    /// Every RDFa 1.1 manifest case of `host`, in manifest order.
    pub fn cases(&self, host: Host) -> Result<Vec<Case>, String> {
        let query = format!(
            r#"PREFIX test: <http://www.w3.org/2006/03/test-description#>
            PREFIX rdfatest: <http://rdfa.info/vocabs/rdfa-test#>
            SELECT ?case ?expected ?option WHERE {{
                ?case a test:TestCase; rdfatest:rdfaVersion "rdfa1.1"; rdfatest:hostLanguage "{}".
                OPTIONAL {{ ?case test:expectedResults ?expected }}
                OPTIONAL {{ ?case rdfatest:queryParam ?option }}
            }} ORDER BY ?case"#,
            host.name()
        );
        let results = SparqlEvaluator::new()
            .with_base_iri(host.path())
            .map_err(|error| error.to_string())?
            .parse_query(&query)
            .map_err(|error| error.to_string())?
            .on_store(&self.manifest)
            .execute()
            .map_err(|error| error.to_string())?;
        let QueryResults::Solutions(rows) = results else {
            return Err("the manifest query must return solutions".to_owned());
        };
        let fixtures = if host == Host::Xml {
            &self.xml
        } else {
            &self.html
        };
        let mut cases = Vec::new();
        for row in rows {
            let row = row.map_err(|error| error.to_string())?;
            let Some(Term::NamedNode(case)) = row.get("case") else {
                return Err("manifest case must be a named node".to_owned());
            };
            let id = case
                .as_str()
                .rsplit('/')
                .next()
                .unwrap_or_default()
                .to_owned();
            let expected = match row.get("expected") {
                Some(Term::Literal(value)) => value
                    .value()
                    .parse::<bool>()
                    .map_err(|error| error.to_string())?,
                None => true,
                _ => return Err(format!("invalid expected ASK for {id}")),
            };
            let fixture = fixtures
                .get(&id)
                .ok_or_else(|| format!("missing fixture {id}"))?;
            cases.push(Self::case(
                host,
                id,
                expected,
                row.get("option").is_some(),
                fixture,
            )?);
        }
        Ok(cases)
    }

    /// The ten `inlist` cases (0218-0227), run through the XML wrapper as the codec's own test does.
    pub fn inlist(&self) -> Result<Vec<Case>, String> {
        self.inlist
            .iter()
            .map(|row| {
                let id = row["id"].as_str().ok_or("fixture without id")?.to_owned();
                Self::case(Host::Xml, id, true, false, row)
            })
            .collect()
    }

    fn case(
        host: Host,
        id: String,
        expected: bool,
        needs_option: bool,
        fixture: &Value,
    ) -> Result<Case, String> {
        let document = host.render(fixture["markup"].as_str().ok_or("fixture without markup")?)?;
        let query = host.render_paths(fixture["query"].as_str().ok_or("fixture without query")?);
        let base = host.case_base(&id);
        Ok(Case {
            id,
            expected,
            needs_option,
            document,
            query,
            base,
        })
    }
}

/// Runs an ASK query over the extracted graph.
pub fn ask(graph: &oxrdf::Graph, query: &str, base: &str) -> Result<bool, String> {
    let store = Store::new().map_err(|error| error.to_string())?;
    for triple in graph {
        let quad = QuadRef::new(
            triple.subject,
            triple.predicate,
            triple.object,
            GraphNameRef::DefaultGraph,
        );
        store.insert(quad).map_err(|error| error.to_string())?;
    }
    let results = SparqlEvaluator::new()
        .with_base_iri(base)
        .map_err(|error| error.to_string())?
        .parse_query(query)
        .map_err(|error| format!("query for {base}: {error}"))?
        .on_store(&store)
        .execute()
        .map_err(|error| error.to_string())?;
    match results {
        QueryResults::Boolean(answer) => Ok(answer),
        _ => Err("the query is not an ASK".to_owned()),
    }
}
