---
title: RDFa
parent: Comparison with other tools
nav_order: 5
permalink: /competitors/rdfa/
---

# RDFa

Our codec: `rdf-rdfa-codec` (first row of every table).

## Rust implementations

### Identity

| Implementation | Lang | Latest | Released | Versions (all / 2025-26) | Licence | In our competitor-watch | MSRV / maintenance |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **rdf-rdfa-codec (ours)** | Rust 2024 | 0.0.8 | 2026-12-17 | 8 / 8 (survey said 0.0.4, 4: stale) | Apache-2.0 | n/a | 1.99.1; active |
| oxixml-rdfa | Rust 2024 | 0.1.3 | 2026-12-08 | 3 / 3 | Apache-2.0 | yes | 1.85; active (cool-japan/oxixml pushed 2026-12-08) |
| rudof_rdfa | Rust 2024 | 0.3.49 | 2026-12-13 | 2 / 2 | MIT OR Apache-2.0 | yes | n.s.; active (rudof-project/rudof 2026-12-13); part of rudof workspace |
| graph-rdfa-processor | Rust | 0.4.0 | 2026-10-12 | 31 / 23 | MIT | yes | 1.98; README header "(WIP)"; active |
| rdfa-wasm | Rust (wasm-bindgen) | 0.4.0 | 2026-10-12 | 30 / 23 | MIT | yes (survey said "wasm-targeted ?": confirmed, it is the wasm-bindgen wrapper of graph-rdfa-processor, `src/lib.rs:72`) | 1.98; same repo as graph-rdfa-processor |
| Dormant / not RDFa | | | | | | | `rdftk_io` lists RDFa as "TBD" (README:26, no code). `meta_oxide` 0.1.1 (HTML metadata extractor, "13 formats"; not RDFa-conformant, not checked) |

### Features

| Implementation | Async API | Streaming model | Bounded memory | Read/Write; spec versions | Prefix / base | Lenient vs strict | Error positions | `Send` futures | no_std / WASM |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **ours** | Tokio `AsyncRead` only; no sync twin | back-pressured async pull (`next().await`), reads at most one 8 KiB buffer ahead; `rdfa:copy` patterns held back until end | `Config` `ByteLimit`, element depth limit, list limit (1024 default), pattern byte budget; no spill, no DOM | R only; RDFa Core 1.1 (3rd ed.) via XML+RDFa, HTML+RDFa (html5ever tokenizer, no tree builder), XHTML+RDFa 1.1 (`Xhtml1Reader`); RDFa 1.0 open; vocab entailment rejected; "RDF 1.2 integration tracked". Own claim: html5 170/170, xhtml5 176/177, xhtml1 180/181, xml 126/126 | `xml:base`/`<base href>` (settled before body), prefix/vocab/initial context embedded, caller bnode scope; no prefix map out | strict: "error ends the document", `Unsupported` typed error for out-of-scope constructs | none (typed `Error` variants carry limits, `Syntax(&'static str)`) | n.s. (`unsafe impl Send for Lexer`, `html/tokens.rs:33`, suggests intent) | no (Tokio) |
| oxixml-rdfa | none (sync `Read` -> `read_to_string`, `parser.rs:183`) | load-whole-document: builds `oxixml-dom` tree, then walks it; output deduplicated | `max_depth` (DEFAULT_MAX_DEPTH) only | R only; RDFa 1.1 §7.5 fourteen steps, HTML5/XHTML5/XHTML1/XML host languages, HTML+RDFa extensions (`<time>`, `rdf:HTML`, property copying), `@role`. Own claim: html5 170/170, xhtml1 181/181, xhtml5 177/177, xml 126/126 | `with_base_iri`, `with_host_language`, `xmlns`/`@prefix`, initial contexts | strict (`RdfaSyntaxError`) | message only | n.s. | n.s. |
| rudof_rdfa | none | load-whole-document (`&str` -> scraper DOM -> in-memory graph) | none | R only; RDFa Core 1.1 + HTML+RDFa 1.1, HTML5 host only; own claim: 171 tests of RDFa 1.1 HTML5 run via SPARQL ASK | `RdfaParser::new(base)`; `<base>` overrides; initial_context.rs | strict (`RdfaError::{InvalidBase,Rdf}`) | none | n.s. | n.s. |
| graph-rdfa-processor | none | load-whole-document (scraper DOM, `Result<String,Box<dyn Error>>`) | none | R only; "RDFa Core / Primer coverage" claim, EARL link; output N-Triples text; optional `rdf:HTML` extraction; `well_known_prefix` for skolemised bnodes | base param; prefixes via `prefix`/`vocab` | strict, errors are `&str`/`Box<dyn Error>` | none | n.s. | wasm32 target supported (Cargo.toml:65,72; rdfa-wasm npm package) |

## Compliance, measured

Run by `tests/competitors` on the same pinned W3C fixtures for every row.

<!-- compliance:rdfa -->
| Implementation | Version | XML+RDFa 1.1 | HTML5+RDFa 1.1 | XHTML5+RDFa 1.1 | XHTML1+RDFa 1.1 | RDFa inlist (0218-0227, XML wrapper) |
| --- | --- | --- | --- | --- | --- | --- |
| **rdf-rdfa-codec** (ours) | 0.0.9 | 126 / 126 | 170 / 170 | 176 / 177 | 180 / 181 | 10 / 10 |
| oxixml-rdfa | 0.1.3 | 126 / 126 | 170 / 170 | 177 / 177 | 181 / 181 | 10 / 10 |
| rudof_rdfa | 0.3.49 | n/a | 170 / 170 | 174 / 177 | 171 / 181 | n/a |
| graph-rdfa-processor | 0.4.0 | n/a | 46 / 170 | 46 / 177 | 54 / 181 | n/a |
<!-- /compliance:rdfa -->

### Evidence

- ours: `rdf-rdfa-codec-0.0.8/README.md` (pull reader, ByteLimit, list/pattern limits, HTML/XHTML host rules, qualification counts, "RDFa 1.0 remains open"); `src/error.rs:6-27` (error variants without positions); `src/html/tokens.rs:20-33`; crates.io API (0.0.8, 2026-12-17).
- oxixml-rdfa: `oxixml-rdfa-0.1.3/README.md` (steps, conformance counts), `src/parser.rs:48,51-56,86,96,156,171,183-199`, `src/host.rs:30-42`, `src/error.rs:60-80`.
- rudof_rdfa: `rudof_rdfa-0.3.49/README.md:5-30,95-105`, `src/lib.rs:28-60`, `src/error.rs:5-12`, `Cargo.toml` deps `scraper`, `prefixmap`.
- graph-rdfa-processor: `graph-rdfa-processor-0.4.0/README.md:1-12,95-101`, `src/lib.rs:40-100` (`scraper::Html::parse_document`), `Cargo.toml:65-72`; rdfa-wasm `src/lib.rs:72-109`.
- Search (crates.io queries "rdfa", "rdf a"): no other maintained RDFa extractor found; no crate named `rdfa` (as the survey says).

### Corrections to the 2026-12-17 survey

- Our rdf-rdfa-codec is at 0.0.8 (8 versions), not 0.0.4.
- `rdfa-wasm` confirmed as the wasm wrapper of `graph-rdfa-processor` (same repo, same release day); not an independent implementation.
- Missing from the survey but present in our own watch list: `oxixml-rdfa` (0.1.3, claims all four RDFa 1.1 suites 170/181/177/126 passing), `rudof_rdfa` (0.3.49), `graph-rdfa-processor` (0.4.0). The survey's "Rust field is essentially empty" is wrong: four Rust RDFa extractors exist, and ours is the only async/streaming one (all three rivals build a DOM).

## Non-Rust baselines (not run here)

### Identity

| Impl | Lang | Latest | Released | Licence | In competitor-watch | Status |
|---|---|---|---|---|---|---|
| rdfa-streaming-parser | JS/TS | 3.1.0 | 2026-11-07 | MIT | no | active |
| pyRdfa3 (PyPI fork prrvchr/pyrdfa3) | Python | 3.6.5 | 2026-01-17 | W3C licence | no | fork maintained; upstream RDFLib/pyrdfa3 3.5.2 (2019-04-05), last push 2022-06-21 |
| ruby-rdf rdf-rdfa | Ruby | 3.3.0 | 2023-09-01 | Unlicense | no | slow |
| Raptor 2 (RDFa 1.0/1.1 via librdfa) | C | 2.0.16 | 2023-03-01 | LGPL-2.1+/GPL-2+/Apache-2.0 | no | maintenance |
| Apache Any23 | Java | 2.7 | 2022-02-21 | Apache-2.0 | no | repo ARCHIVED |
| Semargl | Java | - | - | Apache-2.0 | no | dormant (in report) |
| librdfa | C | - | - | - | no | in report |
| Green Turtle (npm green-turtle 0.0.0, 2016-01-29; rdfa-parser 1.0.1 2017) | JS | - | - | - | no | dormant |
| EasyRdf (PHP), clj-rdfa, RDF-RDFa-Parser (Perl), java-rdfa | - | - | - | - | no | in report only |
| rdflib | Python | 7.6.0 | 2026-02-13 | BSD-3-Clause | no | RDFa only via pyrdfa3 extra (README line 34) |
| Jena, RDF4J, dotNetRDF | - | - | - | - | no | no RDFa reader in core (? Jena none; RDF4J has none) |

### Features

| Impl | Async | Streaming | Bounded memory | Spec coverage | Base/prefix | Recovery | Typed errors | Send | WASM |
|---|---|---|---|---|---|---|---|---|---|
| rdfa-streaming-parser | Node Transform stream (async; pipe back-pressure) | real stream; `htmlParseListener` | "documents larger than memory" (README line 10) | RDFa 1.1 Core; profiles html/xhtml/xml/svg?; Lite? (`features` toggle, `profile`) | `baseIRI`, `language`; `<base>` honoured | processor-graph events (RDFa spec warnings) | errors via 'error' event, no position (?) | n/a | browser (?) |
| pyRdfa3 | sync | whole DOM | unbounded | RDFa 1.0/1.1 from (X)HTML, SVG, XML; vocab expansion, processor graph | base, `rdfa_version` | lenient, warnings in processor graph | Python exception | n/a | pure Python |
| rdf-rdfa | sync | DOM (Nokogiri) | unbounded | RDFa 1.1 + HTML5 microdata fallback (?) | base | `vocab_expansion`, `validate` opts | `RDF::ReaderError` | n/a | no |
| librdfa/Raptor | no | libxml2 SAX callback | streaming | RDFa 1.0 & 1.1 | base | warnings | locator | n/a | C |
| Any23 | no | extractor pipeline | ? | RDFa 1.1 extractor (+ microdata etc.) | base | ? | ? | n/a | no |

### Published reports

<https://rdfa.info/earl-reports/>  (passes / tests; subject versions not stated)
| Impl | html4 (169) | html5 (170) | xhtml1 (181) | xhtml5 (177) | xml (126) | proc html5 (4) | role html5 (3) | vocab html5 (6) |
|---|---|---|---|---|---|---|---|---|
| rdfa-streaming-parser | 169/169 | 170/170 | 181/181 | 177/177 | 126/126 | - | 3/3 | - |
| pyRdfa | 168/169 | 167/170 | - | 174/177 | - | 4/4 | - | 6/6 |
| RDF::RDFa (Ruby) | 168/169 | 167/170 | - | 174/177 | - | - | - | 6/6 |
| Semargl | 168/169 | 167/170 | - | 174/177 | - | 4/4 | - | 6/6 |
| Green Turtle | 168/169 | 167/170 | 180/181 | 174/177 | 125/126 | - | - | - |
| clj-rdfa | 167/169 | 158/170 | - | 165/177 | - | - | - | 6/6 |
| EasyRdf | 166/169 | 159/170 | - | 166/177 | - | - | - | - |
| RDF-RDFa-Parser (Perl) | 161/169 | 154/170 | - | 152/177 | - | - | - | - |
| librdfa | 159/169 | 144/170 | - | 149/177 | - | - | - | - |
(java-rdfa lists no per-suite results in the subject section.)
Not in report (no published report): Raptor, Any23, rdflib+pyrdfa3 current, rdf-rdfa 3.3.0, current rdfa-streaming-parser 3.1.0 (report tested an older release).

### Evidence

<https://github.com/rubensworks/rdfa-streaming-parser.js> README lines 1-12,40-60,104-118; <https://rdfa.info/earl-reports/> (Test Subjects A.1-A.10; counts from section 2.x summary tables, parsed by me); <https://github.com/RDFLib/rdflib> README line 34; PyPI pyRdfa3 3.6.5 2026-01-17 (home <https://prrvchr.github.io/pyrdfa3/>); gh api repos/apache/any23 archived=true.
`?` unverified.
