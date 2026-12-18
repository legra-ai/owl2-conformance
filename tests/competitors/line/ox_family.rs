//! `oxttl` and its API-compatible clone `oxixml-turtle` share one adapter body.

/// Converts a printed triple position set into the neutral model.
pub fn triple_text(parts: [String; 3]) -> Result<super::model::Quad, String> {
    super::model::Quad::from_text([&parts[0], &parts[1], &parts[2]], None)
}

/// Converts a printed quad (graph last) into the neutral model.
pub fn quad_text(parts: [String; 3], graph: String) -> Result<super::model::Quad, String> {
    let graph = (graph != "DEFAULT").then_some(graph);
    super::model::Quad::from_text([&parts[0], &parts[1], &parts[2]], graph.as_deref())
}

/// Defines an adapter over a crate exposing the `oxttl` API.
macro_rules! ox_family {
    ($adapter:ident, $package:literal, $krate:ident) => {
        use $krate::{
            NQuadsParser, NQuadsSerializer, NTriplesParser, NTriplesSerializer, TriGParser,
            TriGSerializer, TurtleParser, TurtleSerializer,
        };

        use super::adapter::{Doc, Implementation, Lang, Parsed};
        use super::model::Quad;
        use super::ox_family::{quad_text, triple_text};

        #[doc = concat!("The `", $package, "` crate.")]
        pub struct $adapter;

        fn drain<T, E: std::fmt::Display>(
            items: impl Iterator<Item = Result<T, E>>,
            convert: impl Fn(&T) -> Result<Quad, String>,
        ) -> Parsed {
            let mut quads = Vec::new();
            for item in items {
                match item
                    .map_err(|e| e.to_string())
                    .and_then(|one| convert(&one))
                {
                    Ok(one) => quads.push(one),
                    Err(error) => return Parsed::Rejected(error),
                }
            }
            Parsed::Graph(quads)
        }

        fn triple_of<T: std::fmt::Display, P: std::fmt::Display, O: std::fmt::Display>(
            s: &T,
            p: &P,
            o: &O,
        ) -> Result<Quad, String> {
            triple_text([s.to_string(), p.to_string(), o.to_string()])
        }

        fn quad_of<
            T: std::fmt::Display,
            P: std::fmt::Display,
            O: std::fmt::Display,
            G: std::fmt::Display,
        >(
            s: &T,
            p: &P,
            o: &O,
            g: &G,
        ) -> Result<Quad, String> {
            quad_text([s.to_string(), p.to_string(), o.to_string()], g.to_string())
        }

        impl Implementation for $adapter {
            fn package(&self) -> &'static str {
                $package
            }

            fn reads(&self, _lang: Lang) -> bool {
                true
            }

            fn writes(&self, _lang: Lang) -> bool {
                true
            }

            fn parse(&self, doc: &Doc) -> Parsed {
                let bytes = &doc.bytes;
                let base = doc.base.clone();
                match doc.lang {
                    Lang::NTriples => drain(NTriplesParser::new().for_slice(bytes), |t| {
                        triple_of(&t.subject, &t.predicate, &t.object)
                    }),
                    Lang::NQuads => drain(NQuadsParser::new().for_slice(bytes), |q| {
                        quad_of(&q.subject, &q.predicate, &q.object, &q.graph_name)
                    }),
                    Lang::Turtle => match TurtleParser::new().with_base_iri(base) {
                        Ok(parser) => drain(parser.for_slice(bytes), |t| {
                            triple_of(&t.subject, &t.predicate, &t.object)
                        }),
                        Err(error) => Parsed::Failed(error.to_string()),
                    },
                    Lang::TriG => match TriGParser::new().with_base_iri(base) {
                        Ok(parser) => drain(parser.for_slice(bytes), |q| {
                            quad_of(&q.subject, &q.predicate, &q.object, &q.graph_name)
                        }),
                        Err(error) => Parsed::Failed(error.to_string()),
                    },
                }
            }

            fn rewrite(&self, doc: &Doc) -> Result<Vec<u8>, String> {
                let bytes = &doc.bytes;
                let io = |e: std::io::Error| e.to_string();
                let text = |e: &dyn std::fmt::Display| e.to_string();
                match doc.lang {
                    Lang::NTriples => {
                        let mut out = NTriplesSerializer::new().for_writer(Vec::new());
                        for t in NTriplesParser::new().for_slice(bytes) {
                            out.serialize_triple(&t.map_err(|e| text(&e))?)
                                .map_err(io)?;
                        }
                        Ok(out.finish())
                    }
                    Lang::NQuads => {
                        let mut out = NQuadsSerializer::new().for_writer(Vec::new());
                        for q in NQuadsParser::new().for_slice(bytes) {
                            out.serialize_quad(&q.map_err(|e| text(&e))?).map_err(io)?;
                        }
                        Ok(out.finish())
                    }
                    Lang::Turtle => {
                        let parser = TurtleParser::new()
                            .with_base_iri(doc.base.clone())
                            .map_err(|e| text(&e))?;
                        let mut out = TurtleSerializer::new().for_writer(Vec::new());
                        for t in parser.for_slice(bytes) {
                            out.serialize_triple(&t.map_err(|e| text(&e))?)
                                .map_err(io)?;
                        }
                        out.finish().map_err(io)
                    }
                    Lang::TriG => {
                        let parser = TriGParser::new()
                            .with_base_iri(doc.base.clone())
                            .map_err(|e| text(&e))?;
                        let mut out = TriGSerializer::new().for_writer(Vec::new());
                        for q in parser.for_slice(bytes) {
                            out.serialize_quad(&q.map_err(|e| text(&e))?).map_err(io)?;
                        }
                        out.finish().map_err(io)
                    }
                }
            }
        }
    };
}

pub(crate) use ox_family;
