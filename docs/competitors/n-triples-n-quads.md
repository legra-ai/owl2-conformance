---
title: N-Triples and N-Quads
parent: Comparison with other tools
nav_order: 1
permalink: /competitors/n-triples-n-quads/
---

# N-Triples and N-Quads

Our codec: `rdf-line-codec` (first row of every table).

## Rust implementations

### Identity

| Crate | Lang | Latest | Released | Licence | MSRV / status | Watch |
| --- | --- | --- | --- | --- | --- | --- |
| **rdf-line-codec (ours)** | Rust | 0.0.15 | 2026-12-17 | Apache-2.0 | 1.99.1; active (many 0.0.x releases) | - |
| oxttl | Rust | 0.2.6 | 2026-12-09 | MIT OR Apache-2.0 | 1.87; active (Oxigraph) | W |
| rio_turtle (+rio_api) | Rust | 0.8.6 | 2026-04-11 | Apache-2.0 | 1.75; **unmaintained** ("Unmaintained crate, use oxttl") | W |
| sophia_turtle (+sophia_api) | Rust | 0.10.0 | 2026-05-19 | Apache-2.0 / CECILL-B | not stated; active-ish (1 release 2025-26) | W |
| nquads-syntax | Rust | 0.21.0 | 2026-10-20 | MIT/Apache-2.0 | 1.96.0; active | W (N-Quads only) |
| n-quads (fork of nquads-syntax) | Rust | 0.22.0 | 2026-11-06 | MIT OR Apache-2.0 | 1.96.0; new fork, 119 dl | - |
| oxixml-turtle (cool-japan, "replaces oxttl") | Rust | 0.1.3 | 2026-12-08 | Apache-2.0 | 1.85; new (3 releases) | - |
| oxirs-ttl (OxiRS, "ported from oxttl") | Rust | 0.4.1 | 2026-07-28 | Apache-2.0 | 1.70; active | - |
| purrdf-rdf (PurRDF native codecs) | Rust | 5.1.2 | 2026-12-09 | MIT OR Apache-2.0 OR MulanPSL-2.0 | 1.98; active | - |
| rdf-reader-ntriples / -nquads (rdf.rs) | Rust | 0.5.0 | 2026-10-04 | Unlicense | 1.97; "heavy construction" | - |
| ntriples-parser | Rust | 2.0.0 | 2026-02-19 | non-standard (LICENSE file) | edition 2024; small | - |
| rdftk_io | Rust | 0.3.4 | 2026-06-20 | MIT | not stated; 1 release 2025-26 | - |
| rdf-parsers (error-tolerant, editor-oriented) | Rust | 0.7.1 | 2026-12-17 | MIT | not stated; active | - |
| rdf-winnow (ours, lexical primitives used by rdf-line-codec) | Rust | 0.1.6 | 2026-12-17 | MIT OR Apache-2.0 | 1.99.1 | - |

Forks/mirrors of oxttl (same API; not separately assessed): pometry-oxttl 0.2.5 (2026-11-04), oxttl_elevont 0.2.0-beta.1 (2025-07-20), incroxigraph-oxttl 0.0.3 (2026-12-14), umf-oxttl 0.2.6 (2026-11-30). Dormant/other: rdf_dynsyn 0.3.1 (2023, sophia wrapper), rdfless (pretty printer), datastreamdb-chunker (N-Quads chunker, internal).

### Features

| Crate | 1 Async | 2 Streaming | 3 Bounded | 4 R/W; specs | 5 Prefix/base | 6 Recovery | 7 Error pos | 8 Send | 9 no_std/WASM |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **rdf-line-codec** | Tokio `AsyncRead`/`AsyncWrite` (`RecordReader`, `LineSyntax::next_*`, `LineWriter::flush`) | real pull + back-pressure (await per record; cancel-safe) | yes: caller byte limit per record, 1 KiB read-ahead, caller nesting budget for triple terms, writer one bounded record | R+W; NT/NQ 1.1 and 1.2 (triple terms, dir-lang, version announcement), native RDF 1.1 value API | n/a (no prefixes); document blank-node scope; no relative IRIs in grammar | fail-fast; an error stops the reader | `LineError::Syntax` unit variant, **no line/col**; limits typed | yes (compile-checked: `next_ntriple` future is `Send`) | not stated |
| oxttl (NTriples/NQuads) | sync `Read`, `AsyncRead` (feature `async-tokio`), slice; `for_tokio_async_writer` | pull iterator / async `next()`; also parallel split of slices/files | hard max buffer 16 MiB (`MAX_BUFFER_SIZE`), errors OutOfMemory beyond; no nesting cap found | R+W; NT/NQ 1.1; 1.2 triple terms+dir-lang behind `rdf-12` | n/a for NT/NQ | continues after a bad line (`error_recovery_state`); `lenient()` skips validation | yes: `TurtleSyntaxError.location()` line/col/byte offset | yes (compile-checked) | not stated |
| rio_turtle | sync `BufRead` only | callback (`TriplesParser::parse_all/step`) + iterator wrapper | stack cap 128 nested constructs (`MAX_STACK_SIZE`); no buffer cap stated | R+W; NT/NQ 1.1 + RDF-star (not RDF 1.2 dir-lang) | n/a | fail-fast (? iterator ends) | `ParseError::textual_position()` line + byte | n/a (sync) | not stated |
| sophia_turtle | sync `BufRead` only | callback/`Source` (pull-ish, sync) | no cap found (? heap state stack) | R+W; NT/NQ for RDF 1.2 (`Version` 1.1/1.2-basic/1.2) | `preserve_bn_labels`; n/a | fail-fast | yes: `Error::position()` line,col | n/a (sync) | not stated |
| nquads-syntax | sync, `&str` | load-whole-document (`document_from_str` -> `Vec`) + locspan code map | unbounded | R only; N-Quads 1.1 (+gRDF) | n/a | fail-fast | byte spans (locspan) | n/a | not stated |
| n-quads | sync, `&str` | load-whole-document | unbounded | R only; N-Quads 1.1 + gRDF | n/a | fail-fast | byte spans | n/a | not stated |
| oxixml-turtle | sync + `async-tokio` feature + push API | pull iterator / async `next()` (oxttl port) | oxttl-style buffer (? not verified) | R+W; NT/NQ 1.1 full; 1.2 NT 70/70, NQ 68/68 (self-reported) behind `rdf-12` | n/a | oxttl-style (? ) | line/column/offset (README) | yes (compile-checked, Turtle async) | "std-only" (README) |
| oxirs-ttl | sync + `async-tokio` (async-trait) | pull/async | not stated | R+W; NT/NQ 1.1, RDF 1.2 quoted triples + dir-lang (default feature `rdf-12`) | n/a | not stated | ? | ? (not compile-checked) | not stated |
| purrdf-rdf | sync `Read` (`parse_dataset_from_reader`) | line-by-line fold into resident `RdfDataset` (not constant memory, per source docs) | dataset proportional to input; 1 MiB parallel chunks | R+W; NT/NQ 1.2 (+ HexTuples, TriX, ...) | n/a | statement recovery internal (text_parse.rs:705; ?) | line + column in diagnostics | n/a | builds for wasm32-unknown-unknown (README) |
| rdf-reader-ntriples/-nquads | `futures`/Tokio streams wrapping oxttl or sophia_turtle (selectable) | async-stream wrapper | inherits | R only (writers are separate crates) | n/a | inherits | inherits | ? | not stated |
| ntriples-parser | sync `&[u8]` | load-whole (returns `Vec<Triple>` of slices) | unbounded | R only; N-Triples (no stated spec version) | n/a | **error list returned alongside triples** (lenient) | byte `span` + message | n/a | not stated |
| rdftk_io `nt` | sync | graph-builder | unbounded | NT R+W; NQ **write only** (README table) | n/a | fail-fast | ? | n/a | not stated |
| rdf-parsers | sync | lossless rowan CST, incremental | whole doc tree | R only; N-Triples (Turtle/TriG/N3/SPARQL/JSON-LD too) | n/a | **A\* error repair, always yields a tree** | errors in tree | n/a | not stated |

## Compliance, measured

Run by `tests/competitors` on the same pinned W3C fixtures for every row.

<!-- compliance:line -->
| Implementation | Version | N-Triples 1.1 syntax | N-Triples 1.1 round-trip | N-Quads 1.1 syntax | N-Quads 1.1 round-trip | N-Triples 1.2 syntax | N-Triples 1.2 round-trip | N-Quads 1.2 syntax | N-Quads 1.2 round-trip | N-Triples 1.2 canonical | N-Quads 1.2 canonical |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **rdf-line-codec** (ours) | 0.0.15 | 70 / 70 | 41 / 41 | 87 / 87 | 53 / 53 | 34 / 34 | 8 / 8 | 31 / 31 | 7 / 7 | 41 / 41 | 41 / 41 |
| oxttl | 0.2.6 | 70 / 70 | 41 / 41 | 87 / 87 | 53 / 53 | 33 / 34 | 7 / 8 | 31 / 31 | 7 / 7 | 41 / 41 | 41 / 41 |
| rio_turtle | 0.8.6 | 70 / 70 | 41 / 41 | 87 / 87 | 53 / 53 | 20 / 34 | 0 / 8 | 18 / 31 | 0 / 7 | 25 / 41 | 27 / 41 |
| sophia_turtle | 0.10.0 | 70 / 70 | 41 / 41 | 87 / 87 | 53 / 53 | 34 / 34 | 8 / 8 | 31 / 31 | 7 / 7 | 41 / 41 | 41 / 41 |
| nquads-syntax | 0.21.0 | n/a | n/a | 83 / 87 | n/a | n/a | n/a | 22 / 31 | n/a | n/a | n/a |
| oxixml-turtle | 0.1.3 | 70 / 70 | 41 / 41 | 87 / 87 | 53 / 53 | 25 / 34 | 0 / 8 | 23 / 31 | 0 / 7 | 36 / 41 | 36 / 41 |
| rdf-reader-ntriples | 0.5.0 | 70 / 70 | n/a | n/a | n/a | 33 / 34 | n/a | n/a | n/a | n/a | n/a |
| rdf-reader-nquads | 0.5.0 | n/a | n/a | 87 / 87 | n/a | n/a | n/a | 31 / 31 | n/a | n/a | n/a |
| rdftk_io | 0.3.4 | 70 / 70 | 22 / 41 | 49 / 87 | 15 / 53 | 24 / 34 | 0 / 8 | 22 / 31 | 0 / 7 | 14 / 41 | 14 / 41 |
| purrdf-rdf | 5.1.2 | 68 / 70 | 41 / 41 | 85 / 87 | 53 / 53 | 33 / 34 | 7 / 8 | 31 / 31 | 7 / 7 | 38 / 41 | 40 / 41 |
<!-- /compliance:line -->

### Evidence

- Ours: `rdf-line-codec-0.0.15/README.md` (async, limits, 1 KiB read-ahead, RDF 1.1/1.2 API, "222 W3C cases"), `src/lib.rs` (RecordReader, `RecordError::TooLong`), `src/syntax.rs:29-35` (`LineError` unit `Syntax`). `Send`: checked with `fn is_send<T: Send>` over the futures, which compiles.
- oxttl: `oxttl-0.2.6/README.md` (RDF 1.2 behind `rdf-12`), `src/lib.rs:25-28` (buffer 4096..4096*4096), `src/toolkit/lexer.rs:121-130` (OutOfMemory), `src/toolkit/error.rs:5-60` (TextPosition), `src/line_formats.rs:47,404` + `src/toolkit/parser.rs:101` (recovery), `src/ntriples.rs:59` (`lenient`), `src/ntriples.rs:200,247` (parallel split), Cargo.toml features `async-tokio`, `rdf-12`.
- rio: `rio_turtle-0.8.6/README.md` (unmaintained notice, RDF-star), `src/lib.rs:78` (`MAX_STACK_SIZE=128`), `src/error.rs:56-65` (position), rio_api `src/parser.rs:179-205` (`LineBytePosition`).
- sophia: `sophia_turtle-0.10.0/src/parser/nt.rs` (`version`, `preserve_bn_labels`, `BufRead`), `src/parser/_error.rs:7-40` (line/col), `sophia_api-0.10.0/src/version.rs`, root README ("RDF 1.2").
- nquads-syntax / n-quads: `nquads-syntax-0.21.0/src/lib.rs:15-30`, n-quads README ("Why this fork").
- oxixml-turtle: README "Conformance" and "Replaces" sections; Cargo.toml features.
- purrdf: `purrdf-rdf-5.1.2/src/native_codecs/stream.rs:1-40`, README ("builds cleanly for wasm32-unknown-unknown").
- ntriples-parser: `ntriples-parser-2.0.0/src/lib.rs:1-30` (returns `(Vec<Triple>, Vec<ParseError>)`).
- rdftk_io README format table. rdf-parsers README/Cargo description.

## Non-Rust baselines (not run here)

### Identity

| Impl | Lang | Latest | Released | Licence | In our competitor-watch | Status |
|---|---|---|---|---|---|---|
| Apache Jena RIOT (jena-arq) | Java | 6.4.0 | 2026-12-12 | Apache-2.0 | no | active [1] |
| Eclipse RDF4J Rio | Java | 6.1.0 (GH release; Maven dir 6.1.0 = 2026-09-12, 6.2.0-M4 milestone 2026-11-26) | 2026-12-11 (GH) | BSD-3-Clause | no | active [2] |
| Raptor 2 / rapper | C | 2.0.16 | 2023-03-01 | LGPL-2.1+ / GPL-2+ / Apache-2.0 | no | maintenance only, repo pushed 2026-12-17 [3] |
| Serd | C | 0.32.10 | 2026-06-08 | ISC | no | active [4] |
| rdflib (ntriples.py, nquads.py) | Python | 7.6.0 | 2026-02-13 | BSD-3-Clause | no | active [5] |
| N3.js | JS/TS | 2.13.12 | 2026-10-10 | MIT | no | active [6] |
| rdf-parse (wraps N3.js) | JS/TS | 5.0.0 | 2026-01-09 | MIT | no | active [7] |
| dotNetRDF | C# | 3.5.2 | 2026-06-27 (NuGet) | MIT | no | active [8] |
| ruby-rdf `rdf` (RDF::NTriples/NQuads) | Ruby | 3.3.4 | 2025-07-13 | Unlicense | no | slow [9] |
| OWLAPI (not an RDF-line tool) | Java | 5.5.1 | 2024-09-07 | LGPL-3.0 or Apache-2.0 | no | - |

### Features

| Impl | Async API | Streaming model | Bounded memory | RDF versions / specs | Prefix/base | Error recovery | Typed errors w/ positions | Send | WASM/no_std |
|---|---|---|---|---|---|---|---|---|---|
| Jena RIOT | no (sync; `AsyncParser` = background thread + blocking iterator/Stream, not async/await) [10] | push (`StreamRDF`) + pull iterator | streaming; no caps stated | R+W NT/NQ 1.1; RDF 1.2 (triple terms, base dir) via rdf-tests-cg in repo [11] | n/a (N-Triples has none); `.base()` irrelevant | `ErrorHandler` strict/warn [10] | RiotException with line:col (?) | n/a | no (JVM) |
| RDF4J Rio | no | callback (`RDFHandler`) | streaming; limits not stated | R+W NT/NQ 1.1; 1.2 per rdf12.md [12] | n/a | `ParserConfig` settings, lenient toggles [13] | `RDFParseException` line/col (?) | n/a | no |
| Raptor | no | callback (statement handler) | streaming | R: N-Triples 1.0/1.1, N-Quads; W: N-Triples 1.1, N-Quads [3] | n/a | warnings via handler (?) | locator line/col (?) | n/a | C, portable |
| Serd | no | push sink (reader -> sink), tiny memory | designed for tiny memory [4] | R+W NTriples/NQuads; no RDF 1.2 stated | n/a | lenient flag in serdi (?) | `SerdStatus` + line/col (?) | n/a | libc only [4] |
| rdflib | no | load-whole-document into Graph (?) | unbounded | R+W NT/NQ 1.1; no 1.2 stated | n/a | strict only (?) | exception text with line (?) | n/a | pure Python (Pyodide ok ?) |
| N3.js | callback/event + Node `StreamParser` (async, back-pressure via Node stream pipe) [6] | real async stream | "parse files larger than memory"; triple-term nesting cap 1024 [6] | R+W NT/NQ; RDF 1.2 (version directive `VERSION "1.2"`, triple terms) [6]; W3C 1.2 reports below | n/a | `format` strict modes [6] | error with context line (?) | n/a | browser yes (RDF.js) |
| rdf-parse | Node streams | async stream | as N3.js | NT 1.2 / NQ 1.2 listed [7] | n/a | n/a | wraps N3.js | n/a | browser yes (?) |
| dotNetRDF | sync (async variants ?) | `IRdfHandler` callback | tokeniser streams | R+W NT/NQ; RDF-star (README) [8] | n/a | `TokenQueueMode` / parser opts (?) | `RdfParseException` line/pos (?) | n/a | .NET Standard |
| ruby-rdf rdf | sync, `each_statement` enumerator | pull iterator | streaming | R+W NT/NQ 1.1; provisional 1.2 on develop for Turtle only [9] | n/a | `validate:`/lenient option (?) | exception w/ lineno (?) | n/a | no |

### Published reports: W3C EARL / own suites

| Impl | RDF 1.1 N-Triples | RDF 1.1 N-Quads | RDF 1.2 N-Triples syntax | RDF 1.2 N-Quads syntax |
|---|---|---|---|---|
| Jena | 68/68 | 85/85 | no published W3C report; runs rdf-tests-cg in-repo [11] | same |
| Raptor | 68/68 | 85/85 | no published report | no published report |
| rdflib | 48/68 (20 UNTESTED) | 85/85 | no published report | no published report |
| N3.js | 68/68 | 85/85 | 29/34 | 27/31 |
| ruby-rdf RDF.rb | 68/68 | 85/85 | no published report | no published report |
| Chelona | 68/68 | - | - | - |
| Sophia (Rust, for reference) | - | - | 34/34 (+41/41 c14n) | 31/31 (+41/41) |
| Attean (Perl) / eyemind (JS) / rdf12conv (Py) | - | - | 34/34 / 34/34 / 29/34 | 27/31 / 31/31 / 27/31 |
| RDF4J, Serd, dotNetRDF, OWLAPI | no published report | no published report | no published report | no published report |
Reports: RDF 1.1 N-Triples <https://w3c.github.io/rdf-tests/rdf/rdf11/rdf-n-triples/reports/> (draft dated 21 Jun 2015; old releases tested); N-Quads <https://w3c.github.io/rdf-tests/rdf/rdf11/rdf-n-quads/reports/> (3 Jan 2015); RDF 1.2 <https://w3c.github.io/rdf-tests/rdf/rdf12/rdf-n-triples/reports/> and .../rdf-n-quads/reports/ (both dated 17 Dec 2026). pass/total computed by me from the per-test matrix (all non-rdflib cells PASS).

### Evidence

- [1] <https://repo1.maven.org/maven2/org/apache/jena/jena-arq/> (6.4.0/ 2026-12-12); licence gh api repos/apache/jena
- [2] <https://github.com/eclipse-rdf4j/rdf4j/releases> (6.1.0 2026-12-11, 5.3.3 same day); <https://repo1.maven.org/maven2/org/eclipse/rdf4j/rdf4j-rio-api/>
- [3] <https://github.com/dajobe/raptor> README (parsers/serialisers list); tag raptor2_2_0_16 commit 2023-03-01; COPYING, COPYING.LIB, LICENSE-2.0.txt
- [4] <https://github.com/drobilla/serd> README lines 6-30; tag v0.32.10
- [5] <https://pypi.org/pypi/rdflib/json> ; README line 21
- [6] <https://github.com/rdfjs/N3.js> README lines 1,24-25,186,251,362; npm n3 2.13.12 2026-10-10
- [7] <https://github.com/rubensworks/rdf-parse.js> README lines 18-24; npm
- [8] <https://github.com/dotnetrdf/dotnetrdf> README line 11; nuget 3.5.2 2026-06-27
- [9] <https://rubygems.org/api/v1/gems/rdf.json>; <https://github.com/ruby-rdf/rdf-turtle> README lines 22,39-43
- [10] <https://jena.apache.org/documentation/io/rdf-input.html> (AsyncParser lines ~472-494, errorHandler line 376)
- [11] <https://github.com/apache/jena/tree/main/jena-arq/testing/rdf-tests-cg> ; PR apache/jena#3802 "RDF 1.2 RDF/XML" 2026-03-18, #3583 RDF 1.2 Patch
- [12] <https://github.com/eclipse-rdf4j/rdf4j/blob/main/site/content/documentation/programming/rdf12.md> ; release-notes/6.0.0.md
- [13] <https://rdf4j.org/documentation/programming/rio/> (parser settings)

Cells marked `?` are from general knowledge and not verified against a source.
