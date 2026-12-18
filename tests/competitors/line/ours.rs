//! Our codecs, `rdf-line-codec` and `rdf-turtle-codec`, driven exactly as their own
//! W3C tests drive them.

use std::num::NonZeroUsize;

use iri_rfc3987::Iri;
use rdf_line_codec::{LineError, LineSyntax, LineWriter, RdfVersion as LineVersion, RecordReader};
use rdf_structural_model::{
    DatasetItem, GraphName, LiteralFacets, LiteralMetadata, Quad as StructuralQuad, Rdf11Term,
    Rdf11Triple, Subject, Term as StructuralTerm, Triple as StructuralTriple,
};
use rdf_turtle_codec::{
    RdfVersion as TurtleVersion, ReadError, ReadLimits, Syntax, TurtleReader, TurtleWriter,
    WriterLimits,
};

use super::adapter::{Doc, Implementation, Lang, Parsed, Rdf};
use super::model::{Quad, Term};

/// `rdf-line-codec`.
pub struct OurLine;

/// `rdf-turtle-codec`.
pub struct OurTurtle;

const RECORD_LIMIT: usize = 1 << 20;

fn limit(bytes: usize) -> NonZeroUsize {
    NonZeroUsize::new(bytes).expect("a non-zero limit")
}

fn iri(text: &str) -> Iri<String> {
    Iri::parse_owned(text.to_owned()).expect("a constant absolute IRI")
}

fn metadata_term(lexical: &str, metadata: &LiteralMetadata<String>) -> Term {
    let datatype = metadata.datatype().as_str();
    match metadata.facets() {
        LiteralFacets::None => Term::literal(lexical, Some(datatype), None, None),
        LiteralFacets::Language(tag) => Term::literal(lexical, None, Some(tag.as_str()), None),
        LiteralFacets::Directional {
            language,
            direction,
        } => Term::literal(
            lexical,
            None,
            Some(language.as_str()),
            Some(direction.as_str()),
        ),
    }
}

fn subject(subject: &Subject) -> Term {
    match subject {
        Subject::Iri(iri) => Term::Iri(iri.as_str().to_owned()),
        Subject::BlankNode(blank) => Term::Blank(blank.label().to_owned()),
        Subject::Extension(never) => match *never {},
    }
}

fn graph(graph: &GraphName) -> Option<Term> {
    match graph {
        GraphName::Default => None,
        GraphName::Iri(iri) => Some(Term::Iri(iri.as_str().to_owned())),
        GraphName::BlankNode(blank) => Some(Term::Blank(blank.label().to_owned())),
        GraphName::Extension(never) => match *never {},
    }
}

fn term(term: &StructuralTerm) -> Term {
    match term {
        StructuralTerm::Iri(iri) => Term::Iri(iri.as_str().to_owned()),
        StructuralTerm::BlankNode(blank) => Term::Blank(blank.label().to_owned()),
        StructuralTerm::Literal(literal) => metadata_term(literal.lexical(), literal.metadata()),
        StructuralTerm::Triple(inner) => Term::Triple(Box::new(parts(inner))),
        StructuralTerm::Extension(never) => match *never {},
    }
}

fn parts(triple: &StructuralTriple) -> [Term; 3] {
    [
        subject(triple.subject()),
        Term::Iri(triple.predicate().as_str().to_owned()),
        term(triple.object()),
    ]
}

/// Converts an RDF 1.2 structural quad.
pub fn quad(quad: &StructuralQuad) -> Quad {
    let [s, p, o] = parts(quad.triple());
    Quad::new(s, p, o, graph(quad.graph()))
}

fn quad11(triple: &Rdf11Triple, graph_name: Option<Term>) -> Quad {
    let object = match triple.object() {
        Rdf11Term::Iri(iri) => Term::Iri(iri.as_str().to_owned()),
        Rdf11Term::BlankNode(blank) => Term::Blank(blank.label().to_owned()),
        Rdf11Term::Literal(literal) => metadata_term(literal.lexical(), literal.metadata()),
    };
    Quad::new(
        subject(triple.subject()),
        Term::Iri(triple.predicate().as_str().to_owned()),
        object,
        graph_name,
    )
}

fn line_version(rdf: Rdf) -> LineVersion {
    match rdf {
        Rdf::V11 => LineVersion::V11,
        Rdf::V12 => LineVersion::V12,
    }
}

fn turtle_version(rdf: Rdf) -> TurtleVersion {
    match rdf {
        Rdf::V11 => TurtleVersion::V11,
        Rdf::V12 => TurtleVersion::V12,
    }
}

fn runtime() -> Result<tokio::runtime::Runtime, String> {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .map_err(|e| e.to_string())
}

async fn read_lines(doc: &Doc) -> Result<Vec<Quad>, LineError> {
    let syntax = LineSyntax::new(iri("urn:w3c-case"), line_version(doc.rdf), 32);
    let mut reader = RecordReader::new(doc.bytes.as_slice(), limit(RECORD_LIMIT));
    let mut quads = Vec::new();
    match (doc.rdf, doc.lang) {
        (Rdf::V11, Lang::NTriples) => {
            while let Some(t) = syntax.next_rdf11_ntriple(&mut reader).await? {
                quads.push(quad11(&t, None));
            }
        }
        (Rdf::V11, _) => {
            while let Some(q) = syntax.next_rdf11_nquad(&mut reader).await? {
                let (triple, name) = q.into_parts();
                quads.push(quad11(&triple, graph(&name)));
            }
        }
        (Rdf::V12, Lang::NTriples) => {
            while let Some(t) = syntax.next_ntriple(&mut reader).await? {
                let [s, p, o] = parts(&t);
                quads.push(Quad::new(s, p, o, None));
            }
        }
        (Rdf::V12, _) => {
            while let Some(q) = syntax.next_nquad(&mut reader).await? {
                quads.push(quad(&q));
            }
        }
    }
    Ok(quads)
}

async fn write_lines(doc: &Doc) -> Result<Vec<u8>, String> {
    let scope = iri("urn:w3c-native");
    let version = line_version(doc.rdf);
    let depth = if doc.rdf == Rdf::V12 { 64 } else { 0 };
    let syntax = LineSyntax::new(scope.clone(), version, depth);
    let mut reader = RecordReader::new(doc.bytes.as_slice(), limit(RECORD_LIMIT));
    let mut writer = LineWriter::preserving_blank_node_labels(
        Vec::new(),
        version,
        limit(RECORD_LIMIT),
        depth,
        scope,
    );
    let e = |error: &dyn std::fmt::Display| error.to_string();
    match (doc.rdf, doc.lang) {
        (Rdf::V11, Lang::NTriples) => {
            while let Some(t) = syntax
                .next_rdf11_ntriple(&mut reader)
                .await
                .map_err(|x| e(&x))?
            {
                writer.stage_rdf11_ntriple(&t).map_err(|x| e(&x))?;
                writer.flush().await.map_err(|x| e(&x))?;
            }
        }
        (Rdf::V11, _) => {
            while let Some(q) = syntax
                .next_rdf11_nquad(&mut reader)
                .await
                .map_err(|x| e(&x))?
            {
                writer.stage_rdf11_nquad(&q).map_err(|x| e(&x))?;
                writer.flush().await.map_err(|x| e(&x))?;
            }
        }
        (Rdf::V12, Lang::NTriples) => {
            while let Some(t) = syntax.next_ntriple(&mut reader).await.map_err(|x| e(&x))? {
                writer.stage_ntriple(&t).map_err(|x| e(&x))?;
                writer.flush().await.map_err(|x| e(&x))?;
            }
        }
        (Rdf::V12, _) => {
            while let Some(q) = syntax.next_nquad(&mut reader).await.map_err(|x| e(&x))? {
                writer.stage_nquad(&q).map_err(|x| e(&x))?;
                writer.flush().await.map_err(|x| e(&x))?;
            }
        }
    }
    writer.into_inner().map_err(|x| e(&x))
}

impl Implementation for OurLine {
    fn package(&self) -> &'static str {
        "rdf-line-codec"
    }

    fn ours(&self) -> bool {
        true
    }

    fn reads(&self, lang: Lang) -> bool {
        matches!(lang, Lang::NTriples | Lang::NQuads)
    }

    fn writes(&self, lang: Lang) -> bool {
        self.reads(lang)
    }

    fn parse(&self, doc: &Doc) -> Parsed {
        let runtime = match runtime() {
            Ok(runtime) => runtime,
            Err(error) => return Parsed::Failed(error),
        };
        match runtime.block_on(read_lines(doc)) {
            Ok(quads) => Parsed::Graph(quads),
            Err(LineError::Syntax) => Parsed::Rejected("syntax".to_owned()),
            Err(other) => Parsed::Failed(other.to_string()),
        }
    }

    fn rewrite(&self, doc: &Doc) -> Result<Vec<u8>, String> {
        runtime()?.block_on(write_lines(doc))
    }
}

fn reader<'a>(doc: &'a Doc, base: &str) -> Result<TurtleReader<&'a [u8]>, ReadError> {
    let syntax = if doc.lang == Lang::TriG {
        Syntax::TriG
    } else {
        Syntax::Turtle
    };
    TurtleReader::new(
        doc.bytes.as_slice(),
        syntax,
        turtle_version(doc.rdf),
        iri("urn:actual"),
        ReadLimits {
            token_bytes: limit(65_536),
            prefixes: 256,
        },
    )
    .with_base(iri(base))
}

async fn read_turtle(doc: &Doc) -> Result<Vec<Quad>, ReadError> {
    let mut source = reader(doc, &doc.base)?;
    let mut quads = Vec::new();
    while let Some(item) = source.next_item().await? {
        if let DatasetItem::Quad(found) = item {
            quads.push(quad(&found));
        }
    }
    Ok(quads)
}

async fn write_turtle(doc: &Doc) -> Result<Vec<u8>, String> {
    let e = |error: &dyn std::fmt::Display| error.to_string();
    let mut source = reader(doc, &doc.base).map_err(|x| e(&x))?;
    let mut writer = TurtleWriter::with_limits(
        Vec::new(),
        iri("urn:actual"),
        turtle_version(doc.rdf),
        WriterLimits {
            item_bytes: limit(131_072),
            prefixes: 2,
        },
    );
    while let Some(item) = source.next_item().await.map_err(|x| e(&x))? {
        match (&item, doc.lang) {
            (DatasetItem::Quad(found), Lang::Turtle) if found.graph() == &GraphName::Default => {
                writer
                    .write_triple(found.triple())
                    .await
                    .map_err(|x| e(&x))?;
            }
            (_, Lang::TriG) => writer.write_dataset_item(&item).await.map_err(|x| e(&x))?,
            _ => return Err("Turtle source returned a named graph item".to_owned()),
        }
    }
    writer.finish().await.map_err(|x| e(&x))
}

impl Implementation for OurTurtle {
    fn package(&self) -> &'static str {
        "rdf-turtle-codec"
    }

    fn ours(&self) -> bool {
        true
    }

    fn reads(&self, lang: Lang) -> bool {
        matches!(lang, Lang::Turtle | Lang::TriG)
    }

    fn writes(&self, lang: Lang) -> bool {
        self.reads(lang)
    }

    fn parse(&self, doc: &Doc) -> Parsed {
        let runtime = match runtime() {
            Ok(runtime) => runtime,
            Err(error) => return Parsed::Failed(error),
        };
        match runtime.block_on(read_turtle(doc)) {
            Ok(quads) => Parsed::Graph(quads),
            Err(ReadError::Syntax(_) | ReadError::Name(_)) => Parsed::Rejected("syntax".to_owned()),
            Err(other) => Parsed::Failed(other.to_string()),
        }
    }

    fn rewrite(&self, doc: &Doc) -> Result<Vec<u8>, String> {
        runtime()?.block_on(write_turtle(doc))
    }
}
