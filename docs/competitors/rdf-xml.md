---
title: RDF/XML
parent: Comparison with other tools
nav_order: 3
permalink: /competitors/rdf-xml/
---

# RDF/XML

Our codec: `rdf-xml-codec` (first row of every table).

## Rust implementations

### Identity

| Crate | Lang | Latest | Released | Licence | MSRV / status | Watch |
| --- | --- | --- | --- | --- | --- | --- |
| **rdf-xml-codec (ours)** | Rust | 0.0.10 | 2026-12-17 | Apache-2.0 | 1.99.1; active | - |
| oxrdfxml | Rust | 0.2.6 | 2026-12-09 | MIT OR Apache-2.0 | 1.87; active (Oxigraph) | W |
| oxixml-rdfxml (cool-japan, "replaces oxrdfxml") | Rust | 0.1.3 | 2026-12-08 | Apache-2.0 | 1.85; new (3 releases) | W |
| rio_xml | Rust | 0.8.6 | 2026-04-11 | Apache-2.0 | 1.75; **unmaintained** ("use oxrdfxml") | W |
| sophia_xml | Rust | 0.10.0 | 2026-05-19 | Apache-2.0 / CECILL-B | not stated; **thin wrapper over oxrdfxml (feature rdf-12)** | W |
| rdf-reader-rdfxml (rdf.rs) | Rust | 0.5.0 | 2026-10-04 | Unlicense | 1.97; wrapper over oxrdfxml; "heavy construction" | W |
| purrdf-rdf | Rust | 5.1.2 | 2026-12-09 | MIT OR Apache-2.0 OR MulanPSL-2.0 | 1.98; native RDF/XML codec | - |
| rdftk_io `xml` | Rust | 0.3.4 | 2026-06-20 | MIT | **write only** (README table) | - |
| cimoxide-decoder | Rust | 0.3.3 | 2026-12-13 | ? | CGMES-specific streaming RDF/XML decoder, not general | - |

Forks of oxrdfxml (same API): pometry-oxrdfxml 0.2.5 (2026-11-04), incroxigraph-oxrdfxml 0.0.3 (2026-12-14). Also horned-owl has an RDF/XML reader (OWL-oriented; out of scope here).

### Features

| Crate | 1 Async | 2 Streaming | 3 Bounded | 4 R/W; specs | 5 Prefix/base | 6 Recovery | 7 Error pos | 8 Send | 9 no_std/WASM |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **rdf-xml-codec** | Tokio `AsyncRead` (`next_triple`) / `AsyncWrite` | real pull, back-pressured (4 KiB read-ahead; cancelled pull -> `Error::Interrupted`) | yes: document byte budget (required), XML event 128 KiB, literal 1 MiB, element depth 64, rdf:ID byte budget, entity depth 16 / 1 MiB expansion; writer one open node + bounded fragment | R+W; RDF/XML 1.1 and 1.2 (parseType Triple, annotations, `its:dir`, `rdf:version`); README says "a **subset**": unsupported constructs return `Error::Unsupported` | `xml:base` inherited, base in `Config`, internal DTD entities (external refused); writer uses iri-namespace prefix maps | fail-fast; later calls `Error::Failed` | typed variants, **no line/col** (`Xml(quick_xml::Error)`, `Syntax(&'static str)`) | yes (compile-checked) | not stated |
| oxrdfxml | sync `Read`, `AsyncRead` (`async-tokio`), slice; async writer | pull iterator / async `next()` | `MAX_ENTITY_NESTING` 1024; no doc/depth budget found | R+W; RDF/XML 1.1, 1.2 behind `rdf-12` (version, dir, annotation, parseType Triple present in parser state) | `with_base_iri`, `prefixes()`, `base_iri()`; serializer `with_prefix` | `lenient()` (skips validation); fail-fast | `buffer_position()` byte offset; error type has no structured position | yes (compile-checked) | not stated |
| oxixml-rdfxml | sync + `async-tokio` | pull / async `next()` | ? | R+W; "full RDF/XML 1.1 grammar", 166/166 on 1.1 syntax suite (self-reported); **no 1.2** (feature only `rdf-12-unification-guard`) | oxrdfxml API mirrored | ? | ? | yes (compile-checked) | not stated |
| rio_xml | sync `BufRead` | callback + iterator | no cap found (`in_literal_depth` counter only) | R+W; RDF/XML 1.1; no 1.2 | `new(reader, base_iri)` | fail-fast | line/byte (`ParseError`) | n/a | not stated |
| sophia_xml | sync `BufRead` | triple `Source` over oxrdfxml iterator | inherits oxrdfxml | R+W; "RDF/XML 1.2" (docs) via oxrdfxml `rdf-12` | `base` option only | inherits | inherits | n/a | not stated |
| rdf-reader-rdfxml | async stream over oxrdfxml | wrapper | inherits | R only (writer separate crate) | inherits | inherits | inherits | ? | not stated |
| purrdf-rdf | sync | read whole (tree syntax; `stream.rs` docs) | unbounded | R+W; RDF/XML among native codecs, RDF 1.2 | ? | internal | line/col | n/a | wasm32 builds (README) |

## Compliance, measured

Run by `tests/competitors` on the same pinned W3C fixtures for every row.

<!-- compliance:rdfxml -->
| Implementation | Version | RDF/XML 1.1 eval | RDF/XML 1.1 negative syntax | RDF/XML 1.1 round trip | RDF/XML 1.2 eval | RDF/XML 1.2 negative syntax | RDF/XML 1.2 round trip |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **rdf-xml-codec** (ours) | 0.0.11 | 126 / 126 | 40 / 40 | 126 / 126 | 29 / 29 | 2 / 2 | 3 / 29 |
| oxrdfxml | 0.2.6 | 124 / 126 | 40 / 40 | 126 / 126 | 27 / 29 | 2 / 2 | 29 / 29 |
| rio_xml | 0.8.6 | 126 / 126 | 40 / 40 | 126 / 126 | 3 / 29 | 0 / 2 | 3 / 29 |
| sophia_xml | 0.10.0 | 124 / 126 | 40 / 40 | 126 / 126 | 27 / 29 | 2 / 2 | 29 / 29 |
| oxixml-rdfxml | 0.1.3 | 124 / 126 | 40 / 40 | 126 / 126 | 2 / 29 | 0 / 2 | 3 / 29 |
| rdf-reader-rdfxml | 0.5.0 | 105 / 126 | 40 / 40 | n/a | 27 / 29 | 2 / 2 | n/a |
| rdftk_io | 0.3.4 | 57 / 126 | 0 / 40 | n/a | 1 / 29 | 0 / 2 | n/a |
| purrdf-rdf | 5.1.2 | 123 / 126 | 2 / 40 | 126 / 126 | 27 / 29 | 2 / 2 | 12 / 29 |
<!-- /compliance:rdfxml -->

### Evidence

- Ours: `rdf-xml-codec-0.0.10/README.md` ("subset", limits, entity handling, 1.1/1.2 grammar, `Error::Interrupted`, "197 executed manifest entries"), `src/error.rs:1-40` (Error enum), `src/config.rs:25-45` (`Config::new(scope, base, max_bytes)`). Send: /tmp/rdfa1/sendcheck/src/main.rs.
- oxrdfxml: `oxrdfxml-0.2.6/src/parser.rs:23,70-95,166,318-350,725-760,1096` (MAX_ENTITY_NESTING, `lenient`, tokio reader, `prefixes()`, `buffer_position`, rdf-12 state, parseType Triple), `src/error.rs`, Cargo features `async-tokio`, `rdf-12`.
- oxixml-rdfxml: README ("full RDF/XML 1.1", "166/166", "Replaces"), Cargo features; `src/parser/mod.rs:151,363` (tokio reader).
- rio_xml: `rio_xml-0.8.6/src/parser.rs:64-82`, README unmaintained notice.
- sophia_xml: `sophia_xml-0.10.0/src/parser.rs:1-50`, `Cargo.toml` (oxrdfxml features `rdf-12`), `serializer.rs:1-30`.
- rdf-reader-rdfxml: Cargo.toml (dependency oxrdfxml).
- rdftk_io README table. purrdf `native_codecs/stream.rs:30-40`.

## Non-Rust baselines (not run here)

### Identity

| Impl | Lang | Latest | Released | Licence | In competitor-watch | Status |
|---|---|---|---|---|---|---|
| rdfxml-streaming-parser | JS/TS | 3.3.0 | 2026-08-13 | MIT | no | active (repo pushed 2026-08-25) |
| Jena RIOT RDF/XML (+ ARP legacy) | Java | 6.4.0 | 2026-12-12 | Apache-2.0 | no | active; RDF 1.2 RDF/XML PR #3802 merged 2026-03-18 |
| RDF4J Rio RDF/XML | Java | 6.1.0 | 2026-12-11 | BSD-3-Clause | no | active; "namespace handling in RDF/XML XML literals" fix #6069 2026-10-28 |
| Raptor 2 | C | 2.0.16 | 2023-03-01 | LGPL-2.1+/GPL-2+/Apache-2.0 | no | maintenance |
| rdflib rdfxml.py | Python | 7.6.0 | 2026-02-13 | BSD-3-Clause | no | active |
| OWLAPI RDF/XML (OWL-flavoured) | Java | 5.5.1 | 2024-09-07 | LGPL-3.0/Apache-2.0 | no | see owlxml/mapping |
| dotNetRDF | C# | 3.5.2 | 2026-06-27 | MIT | no | active |
| ruby-rdf rdf-rdfxml | Ruby | 3.3.0 | 2023-09-01 | Unlicense | no | slow |
| rdf-parse | JS | 5.0.0 | 2026-01-09 | MIT | no | wraps rdfxml-streaming-parser; lists "RDF/XML 1.2" |
| Semargl, Any23 (2.7, 2022-02-21, repo archived) | Java | - | - | Apache-2.0 | no | dormant |

### Features

| Impl | Async | Streaming | Bounded memory | R/W; versions | Prefix/base | Recovery | Typed errors | Send | WASM |
|---|---|---|---|---|---|---|---|---|---|
| rdfxml-streaming-parser | Node Transform stream (async, pipe back-pressure) | real stream, SAX-based | "documents larger than memory" (README; no explicit caps) | **R only**; RDF/XML 1.2 (README line 7; `rdf:version` event) | `baseIRI`, xml:base, prefix handling per spec | fails by default; `strict`/`allowInvalidIris` style options (?) | errors without line/col (?) | n/a | browser works via webpack/browserify (README) |
| Jena | no (sync) | RIOT RDF/XML = SAX streaming in; writers: pretty (buffers) / plain | streaming parse; pretty writer in-memory | R+W RDF/XML 1.1 + 1.2 (PR 3802) | base, PrefixMap | ErrorHandler | line/col | n/a | no |
| RDF4J | no | SAX callbacks | streaming | R+W RDF/XML, RDF 1.2 (?) | base, namespaces | ParserConfig | RDFParseException | n/a | no |
| Raptor | no | libxml2/expat SAX callbacks | streaming | R+W (regular, abbreviated, XMP) | base, namespaces | warnings | locator | n/a | no |
| rdflib | no | whole doc (SAX into Graph) | unbounded | R+W | base, ns manager | strict | exception | n/a | pure Python |
| dotNetRDF | sync | DOM or streaming parser | ? | R+W | base, ns map | ? | yes | n/a | .NET |

### Published reports

| Impl | RDF 1.1 RDF/XML tests (162) | RDF 1.2 RDF/XML |
|---|---|---|
| rdfxml-streaming-parser | 162/162 (only subject in report) | no published report (no rdf12 RDF/XML report exists on w3c.github.io/rdf-tests index) |
| Jena, RDF4J, Raptor, rdflib, dotNetRDF, ruby-rdf | no published report (RDF/XML report lists only rdfxml-streaming-parser; older 2004 test-suite results not retrievable) | no published report |
Report: <https://w3c.github.io/rdf-tests/rdf/rdf11/rdf-xml/reports/> (undated; example assertion dated 2018-10-08; counts mine). Jena runs rdf-tests-cg in-repo: <https://github.com/apache/jena/tree/main/jena-arq/testing/rdf-tests-cg>

### Evidence

rdfxml-streaming-parser README lines 7,15-45 (<https://github.com/rdfjs/rdfxml-streaming-parser.js>); npm registry 3.3.0 2026-08-13; Jena PR <https://github.com/apache/jena/pull/3802>; RDF4J PR #6069; Raptor README; versions as in the [N-Triples and N-Quads](n-triples-n-quads.md) page.
`?` unverified.
