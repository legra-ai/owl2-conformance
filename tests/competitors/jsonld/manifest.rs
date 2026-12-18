//! The pinned W3C JSON-LD API manifests (`toRdf` and `fromRdf`), as typed cases.

use serde_json::Value;

use crate::common::read;

/// A JSON-LD processing mode.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    JsonLd10,
    JsonLd11,
}

/// How a base direction is carried through RDF.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Direction {
    I18nDatatype,
    CompoundLiteral,
}

/// What a `toRdf` case expects.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Expectation {
    /// Positive evaluation: the dataset in this N-Quads file.
    Dataset(String),
    /// Negative evaluation: rejection with this error code.
    Error(String),
    /// Positive syntax: acceptance.
    Accept,
}

/// One `toRdf` case with its options resolved against the manifest base.
#[derive(Clone, Debug)]
pub struct ToRdfCase {
    pub id: String,
    /// Input path relative to the fixture root.
    pub input: String,
    /// The base IRI the input is processed with.
    pub base: String,
    pub expectation: Expectation,
    pub mode: Mode,
    pub direction: Option<Direction>,
    /// The full IRI of the `expandContext` option.
    pub expand_context: Option<String>,
    pub generalized: bool,
    pub jcs: bool,
}

/// One `fromRdf` case.
#[derive(Clone, Debug)]
pub struct FromRdfCase {
    pub id: String,
    pub input: String,
    /// Expected JSON-LD document; `None` for a negative case.
    pub expect: Option<String>,
    pub native_types: bool,
    pub rdf_type: bool,
    pub direction: Option<Direction>,
}

/// A manifest: its document base and its cases.
pub struct Manifest<C> {
    pub base: String,
    pub cases: Vec<C>,
}

fn text(value: &Value, key: &str) -> Result<String, String> {
    value[key]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("manifest member {key} missing"))
}

fn direction(value: &Value) -> Result<Direction, String> {
    match value.as_str() {
        Some("i18n-datatype") => Ok(Direction::I18nDatatype),
        Some("compound-literal") => Ok(Direction::CompoundLiteral),
        other => Err(format!("unknown rdfDirection {other:?}")),
    }
}

fn mode(value: &Value) -> Result<Mode, String> {
    match value.as_str() {
        Some("json-ld-1.0") => Ok(Mode::JsonLd10),
        Some("json-ld-1.1") => Ok(Mode::JsonLd11),
        other => Err(format!("unknown processing mode {other:?}")),
    }
}

impl ToRdfCase {
    fn parse(entry: &Value, manifest_base: &str) -> Result<Self, String> {
        let id = text(entry, "@id")?;
        let input = text(entry, "input")?;
        let types: Vec<&str> = entry["@type"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        let expectation = if types.contains(&"jld:PositiveEvaluationTest") {
            Expectation::Dataset(text(entry, "expect")?)
        } else if types.contains(&"jld:NegativeEvaluationTest") {
            Expectation::Error(text(entry, "expectErrorCode")?)
        } else if types.contains(&"jld:PositiveSyntaxTest") {
            Expectation::Accept
        } else {
            return Err(format!("{id}: unclassified case type {types:?}"));
        };
        let mut case = Self {
            base: format!("{manifest_base}{input}"),
            id,
            input,
            expectation,
            mode: Mode::JsonLd11,
            direction: None,
            expand_context: None,
            generalized: false,
            jcs: false,
        };
        let Some(options) = entry.get("option").and_then(Value::as_object) else {
            return Ok(case);
        };
        let mut processing = None;
        let mut spec = None;
        for (name, value) in options {
            match name.as_str() {
                "base" => case.base = value.as_str().ok_or("base is not a string")?.to_owned(),
                "processingMode" => processing = Some(mode(value)?),
                "specVersion" => spec = Some(mode(value)?),
                "useJCS" => case.jcs = value.as_bool().unwrap_or(false),
                "produceGeneralizedRdf" => case.generalized = value.as_bool().unwrap_or(false),
                "rdfDirection" => case.direction = Some(direction(value)?),
                "expandContext" => {
                    let path = value.as_str().ok_or("expandContext is not a string")?;
                    case.expand_context = Some(format!("{manifest_base}{path}"));
                }
                "normative" => {}
                other => return Err(format!("unclassified manifest option {other}")),
            }
        }
        case.mode = processing.or(spec).unwrap_or(Mode::JsonLd11);
        Ok(case)
    }
}

impl FromRdfCase {
    fn parse(entry: &Value) -> Result<Self, String> {
        let mut case = Self {
            id: text(entry, "@id")?,
            input: text(entry, "input")?,
            expect: entry
                .get("expect")
                .and_then(Value::as_str)
                .map(str::to_owned),
            native_types: false,
            rdf_type: false,
            direction: None,
        };
        let Some(options) = entry.get("option").and_then(Value::as_object) else {
            return Ok(case);
        };
        for (name, value) in options {
            match name.as_str() {
                "useNativeTypes" => case.native_types = value.as_bool().unwrap_or(false),
                "useRdfType" => case.rdf_type = value.as_bool().unwrap_or(false),
                "rdfDirection" => case.direction = Some(direction(value)?),
                "specVersion" | "normative" => {}
                other => return Err(format!("unclassified manifest option {other}")),
            }
        }
        Ok(case)
    }
}

/// Reads one manifest from the fixture directory.
pub fn load<C>(
    root: &std::path::Path,
    name: &str,
    parse: impl Fn(&Value, &str) -> Result<C, String>,
) -> Result<Manifest<C>, String> {
    let bytes = read(&root.join(name));
    let manifest: Value = serde_json::from_slice(&bytes).map_err(|e| format!("{name}: {e}"))?;
    let base = text(&manifest, "baseIri")?;
    let entries = manifest["sequence"]
        .as_array()
        .ok_or("manifest has no sequence")?;
    let cases = entries
        .iter()
        .map(|entry| parse(entry, &base))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Manifest { base, cases })
}

/// The `toRdf` manifest.
pub fn to_rdf(root: &std::path::Path) -> Result<Manifest<ToRdfCase>, String> {
    load(root, "toRdf-manifest.jsonld", ToRdfCase::parse)
}

/// The `fromRdf` manifest.
pub fn from_rdf(root: &std::path::Path) -> Result<Manifest<FromRdfCase>, String> {
    load(root, "fromRdf-manifest.jsonld", |entry, _| {
        FromRdfCase::parse(entry)
    })
}
