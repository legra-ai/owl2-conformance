---
title: Comparison with other tools
nav_order: 3
permalink: /competitors/
---

# Comparison with other RDF and OWL tools

Surveyed 2026-12-18 (supersedes the 2026-12-17 survey). Owner ruling 2026-12-18:
competitors are compared on **features and standards compliance**, not on
throughput and memory alone.

Sources: crates.io API (non-yanked versions; the crate tarballs were downloaded
and the code read for every feature claim), GitHub releases/tags (`gh api`),
Maven Central `maven-metadata.xml`, PyPI, npm, and the W3C EARL / implementation
reports. `?` marks a fact not verified from a primary source, `n.s.` a fact the
project does not state. Feature cells cite docs or source in each Evidence list.

## How to read this document

Each format has, in order:

1. **Rust implementations**: identity (version, last release, licence,
   whether the codec repo's `competitor-watch` benchmarks it) and a feature
   matrix (async, streaming model, bounded memory, read/write and spec
   versions, prefix/base, recovery, typed error positions, `Send` futures,
   `no_std`/WASM). Our codec is the first row.
2. **Compliance, measured**: pass/total of every Rust implementation on the
   **same pinned W3C fixtures our codecs use**, run by
   [`tests/competitors`](../tests/competitors/main.rs). These tables are
   generated; do not edit them (see below). Cases that crash or exceed their
   time limit count as failures. Project claims are never used here.
3. **Non-Rust baselines**: identity, features and, where one is published, the
   W3C EARL / implementation report with its date. These are not run here; the
   reports often tested older releases, which each note says.

### Regenerating the compliance tables

```sh
# one checkout per codec repository, at the commits pinned in .github/workflows/ci.yml
OWL2_FIXTURES=<dir> cargo test --release --test competitors -- --write   # regenerate
OWL2_FIXTURES=<dir> cargo test --release --test competitors              # check (CI)
```

The CI job `competitor-compliance` checks out the five codec repositories at
pinned commits, runs the harness and fails when the committed tables or
[`competitors-failures.tsv`](competitors-failures.tsv) (every failed case id) are
stale. Competitors are development dependencies only. The Version column is the
version in `Cargo.lock`; our own rows run the crate versions pinned in
`Cargo.toml`, which may trail the latest published release (identity tables).
For OWL formats the fixtures are this repository's pinned W3C OWL 2 corpus
([SOURCE.md](../SOURCE.md)); our rows there equal [REPORT.md](../REPORT.md).

## Benchmark watch

Every codec repository (except owl-profile-validator, which has none yet) runs a
weekly `competitor-watch.yml` benchmarking the crate against its Rust competitors.
Rule: a competitor that beats us by more than 10% on **both** median wall time
**and** median peak heap over the runs fails the run and opens an issue. The
benchmark answers speed; the sections below answer features and compliance.

## Our codecs

| Crate | Latest | Released | Versions | Harness runs |
| --- | --- | --- | --- | --- |
| rdf-line-codec | 0.0.15 | 2026-12-17 | 15 | 0.0.15 |
| rdf-turtle-codec | 0.0.9 | 2026-12-17 | 9 | 0.0.9 |
| rdf-xml-codec | 0.0.11 | 2026-12-18 | 11 | 0.0.11 |
| rdf-jsonld-codec | 0.0.3 | 2026-12-18 | 3 | 0.0.3 |
| rdf-rdfa-codec | 0.0.9 | 2026-12-18 | 9 | 0.0.9 |
| owl-functional-codec | 0.0.7 | 2026-12-17 | 7 | 0.0.7 |
| owl-xml-codec | 0.0.7 | 2026-12-17 | 7 | 0.0.7 |
| owl-manchester-codec | 0.0.5 | 2026-12-17 | 5 | 0.0.5 |
| owl-rdf-mapping | 0.0.22 | 2026-12-17 | 22 | 0.0.22 |
| owl-profile-validator | 0.0.14 | 2026-12-18 | 14 | git a0bc793 |

All readers/writers are Tokio-async and stream with back-pressure (see README).

## N-Triples / N-Quads

Our codec: `rdf-line-codec` (first row of every table).

### Rust implementations

#### Identity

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


#### Features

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


### Compliance, measured (`tests/competitors`, same pinned W3C fixtures for every row)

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

#### Evidence

- Ours: `rdf-line-codec-0.0.15/README.md` (async, limits, 1 KiB read-ahead, RDF 1.1/1.2 API, "222 W3C cases"), `src/lib.rs` (RecordReader, `RecordError::TooLong`), `src/syntax.rs:29-35` (`LineError` unit `Syntax`). Send: /tmp/rdfa1/sendcheck/src/main.rs (`fn is_send<T: Send>` over the futures; compiled OK).
- oxttl: `oxttl-0.2.6/README.md` (RDF 1.2 behind `rdf-12`), `src/lib.rs:25-28` (buffer 4096..4096*4096), `src/toolkit/lexer.rs:121-130` (OutOfMemory), `src/toolkit/error.rs:5-60` (TextPosition), `src/line_formats.rs:47,404` + `src/toolkit/parser.rs:101` (recovery), `src/ntriples.rs:59` (`lenient`), `src/ntriples.rs:200,247` (parallel split), Cargo.toml features `async-tokio`, `rdf-12`.
- rio: `rio_turtle-0.8.6/README.md` (unmaintained notice, RDF-star), `src/lib.rs:78` (`MAX_STACK_SIZE=128`), `src/error.rs:56-65` (position), rio_api `src/parser.rs:179-205` (`LineBytePosition`).
- sophia: `sophia_turtle-0.10.0/src/parser/nt.rs` (`version`, `preserve_bn_labels`, `BufRead`), `src/parser/_error.rs:7-40` (line/col), `sophia_api-0.10.0/src/version.rs`, root README ("RDF 1.2").
- nquads-syntax / n-quads: `nquads-syntax-0.21.0/src/lib.rs:15-30`, n-quads README ("Why this fork").
- oxixml-turtle: README "Conformance" and "Replaces" sections; Cargo.toml features.
- purrdf: `purrdf-rdf-5.1.2/src/native_codecs/stream.rs:1-40`, README ("builds cleanly for wasm32-unknown-unknown").
- ntriples-parser: `ntriples-parser-2.0.0/src/lib.rs:1-30` (returns `(Vec<Triple>, Vec<ParseError>)`).
- rdftk_io README format table. rdf-parsers README/Cargo description.
- Compliance numbers are intentionally NOT given here (other agent runs suites); self-reported numbers marked as such.



### Non-Rust baselines (not run here)

#### Identity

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


#### Features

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


#### Published reports: W3C EARL / own suites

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
Reports: RDF 1.1 N-Triples https://w3c.github.io/rdf-tests/rdf/rdf11/rdf-n-triples/reports/ (draft dated 21 Jun 2015; old releases tested); N-Quads https://w3c.github.io/rdf-tests/rdf/rdf11/rdf-n-quads/reports/ (3 Jan 2015); RDF 1.2 https://w3c.github.io/rdf-tests/rdf/rdf12/rdf-n-triples/reports/ and .../rdf-n-quads/reports/ (both dated 17 Dec 2026). pass/total computed by me from the per-test matrix (all non-rdflib cells PASS).


#### Evidence

[1] https://repo1.maven.org/maven2/org/apache/jena/jena-arq/ (6.4.0/ 2026-12-12); licence gh api repos/apache/jena
[2] https://github.com/eclipse-rdf4j/rdf4j/releases (6.1.0 2026-12-11, 5.3.3 same day); https://repo1.maven.org/maven2/org/eclipse/rdf4j/rdf4j-rio-api/
[3] https://github.com/dajobe/raptor README (parsers/serialisers list); tag raptor2_2_0_16 commit 2023-03-01; COPYING, COPYING.LIB, LICENSE-2.0.txt
[4] https://github.com/drobilla/serd README lines 6-30; tag v0.32.10
[5] https://pypi.org/pypi/rdflib/json ; README line 21
[6] https://github.com/rdfjs/N3.js README lines 1,24-25,186,251,362; npm n3 2.13.12 2026-10-10
[7] https://github.com/rubensworks/rdf-parse.js README lines 18-24; npm
[8] https://github.com/dotnetrdf/dotnetrdf README line 11; nuget 3.5.2 2026-06-27
[9] https://rubygems.org/api/v1/gems/rdf.json; https://github.com/ruby-rdf/rdf-turtle README lines 22,39-43
[10] https://jena.apache.org/documentation/io/rdf-input.html (AsyncParser lines ~472-494, errorHandler line 376)
[11] https://github.com/apache/jena/tree/main/jena-arq/testing/rdf-tests-cg ; PR apache/jena#3802 "RDF 1.2 RDF/XML" 2026-03-18, #3583 RDF 1.2 Patch
[12] https://github.com/eclipse-rdf4j/rdf4j/blob/main/site/content/documentation/programming/rdf12.md ; release-notes/6.0.0.md
[13] https://rdf4j.org/documentation/programming/rio/ (parser settings)
Cells marked `?` are from general knowledge and not verified against source in this pass.


## Turtle / TriG

Our codec: `rdf-turtle-codec` (first row of every table).

### Rust implementations

#### Identity

| Crate | Lang | Latest | Released | Licence | MSRV / status | Watch |
| --- | --- | --- | --- | --- | --- | --- |
| **rdf-turtle-codec (ours)** | Rust | 0.0.9 | 2026-12-17 | Apache-2.0 | 1.99.1; active | - |
| oxttl | Rust | 0.2.6 | 2026-12-09 | MIT OR Apache-2.0 | 1.87; active | W |
| rio_turtle (+rio_api) | Rust | 0.8.6 | 2026-04-11 | Apache-2.0 | 1.75; **unmaintained** (crate description) | W |
| sophia_turtle (+sophia_api) | Rust | 0.10.0 | 2026-05-19 | Apache-2.0 / CECILL-B | not stated | W |
| turtle-syntax | Rust | 6.0.0 | 2023-06-06 | MIT/Apache-2.0 | dormant (0 releases 2025-26) | W |
| turtle-syntax-next (luminvent fork) | Rust | 7.0.1 | 2025-07-07 | MIT/Apache-2.0 | 2 releases, last 2025-07 | - |
| oxixml-turtle | Rust | 0.1.3 | 2026-12-08 | Apache-2.0 | 1.85; new | - |
| oxirs-ttl | Rust | 0.4.1 | 2026-07-28 | Apache-2.0 | 1.70; active | - |
| purrdf-rdf | Rust | 5.1.2 | 2026-12-09 | MIT OR Apache-2.0 OR MulanPSL-2.0 | 1.98; active | - |
| rdf-reader-turtle / -trig (rdf.rs) | Rust | 0.5.0 | 2026-10-04 | Unlicense | 1.97; "heavy construction" | - |
| rdf-parsers | Rust | 0.7.1 | 2026-12-17 | MIT | active | - |
| rdftk_io | Rust | 0.3.4 | 2026-06-20 | MIT | Turtle **write only**, TriG not implemented (README table) | - |

Forks of oxttl (same API): pometry-oxttl 0.2.5, oxttl_elevont 0.2.0-beta.1, incroxigraph-oxttl 0.0.3, umf-oxttl 0.2.6. Formatters only (no parser): turtlefmt 0.1.2 (2024-12), prttl 0.4.1, rdfless. Dormant: rdf_dynsyn (2023).


#### Features

| Crate | 1 Async | 2 Streaming | 3 Bounded | 4 R/W; specs | 5 Prefix/base | 6 Recovery | 7 Error pos | 8 Send | 9 no_std/WASM |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **rdf-turtle-codec** | Tokio `AsyncRead`/`AsyncWrite` | real pull, back-pressured (await only to refill 2 KiB window); zero-alloc lending `lend_item` | yes: token limit, prefix-count limit, 32-level nesting cap, 2 KiB read-ahead, 320-token queue (README) | R+W; Turtle+TriG 1.1 and 1.2 (triple terms, dir-lang, version directive, reified triples/annotations) | `with_base`; prefix directives; writer prefix map via iri-namespace (longest match); **no reader-side prefix map accessor** found | fail-fast; error stops reader | `ReadError::Syntax(&'static str)`, **no line/col**; typed limits `TokenLimit/PrefixLimit/NestingLimit` | yes (compile-checked `next_item`) | not stated |
| oxttl | sync `Read`, `AsyncRead` (`async-tokio`), slice; async writer | pull iterator / async `next()` | 16 MiB max buffer per token window; no nesting cap found | R+W; Turtle, TriG (+N3); 1.1; 1.2 behind `rdf-12` (incl. `VERSION`) | `with_base_iri`, `with_prefix`, `prefixes()` accessor on parsers; serializer prefixes | continues after error (`terse.rs:43`); `lenient()` | yes: line/col/offset range | yes (compile-checked) | not stated |
| rio_turtle | sync `BufRead` | callback (`TriplesParser`), iterator wrapper | stack cap 128 (`MAX_STACK_SIZE`) | R+W; Turtle, TriG 1.1 + RDF-star; not RDF 1.2 | `new(reader, base_iri)`, `prefixes()` | fail-fast (? ) | line + byte | n/a | not stated |
| sophia_turtle | sync `BufRead` | callback/`Source` | no cap found | R+W; Turtle, TriG, for RDF 1.2 (`Version`) | `base`, `@version`; pretty serializer | fail-fast | line/col | n/a | not stated |
| turtle-syntax | sync (char iterator lexer) | load-whole AST (`Document`) with code map | unbounded | R only; "RDF 1.1 Turtle" (README); no TriG | AST preserves prefix/base directives; `build` module resolves | fail-fast | byte `Span` per node | n/a | not stated |
| turtle-syntax-next | same as above (fork of 6.0.0) | load-whole AST | unbounded | R only; Turtle 1.1 | same | fail-fast | spans | n/a | not stated |
| oxixml-turtle | sync + `async-tokio` + push API | pull / async `next()` | ? (oxttl-style; not verified) | R+W; Turtle, TriG, N3; 1.1 full, 1.2 Turtle 96/96, TriG 60/60 (self-reported, `rdf-12`) | oxttl API mirrored | oxttl-style (?) | line/col/offset (README) | yes (compile-checked) | "std-only" (README) |
| oxirs-ttl | sync + `async-tokio` | pull / async | not stated | R+W; Turtle 1.1, TriG, N3 (experimental); RDF 1.2 quoted triples + dir-lang | ? | ? | ? | ? | not stated |
| purrdf-rdf | sync | **not streamed** (Turtle/TriG read whole; `stream.rs` docs) | unbounded (dataset resident) | R+W; Turtle/TriG, RDF 1.2 | prefix/base in text codec | internal | line/col | n/a | wasm32 builds (README) |
| rdf-reader-turtle/-trig | async streams over oxttl/sophia_turtle | wrapper | inherits | R only | inherits | inherits | inherits | ? | not stated |
| rdf-parsers | sync | lossless CST, incremental reparse | whole tree | R only (Turtle, TriG, N3, NT) | prefix resolver (`resolve`) | **A\* repair; always yields tree** | errors in tree | n/a | not stated |


### Compliance, measured (`tests/competitors`, same pinned W3C fixtures for every row)

<!-- compliance:turtle -->
| Implementation | Version | Turtle 1.1 syntax | Turtle 1.1 evaluation | Turtle 1.1 round-trip | TriG 1.1 syntax | TriG 1.1 evaluation | TriG 1.1 round-trip | Turtle 1.2 syntax | Turtle 1.2 evaluation | Turtle 1.2 round-trip | TriG 1.2 syntax | TriG 1.2 evaluation | TriG 1.2 round-trip |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **rdf-turtle-codec** (ours) | 0.0.9 | 168 / 168 | 145 / 145 | 145 / 145 | 213 / 213 | 143 / 143 | 143 / 143 | 77 / 77 | 32 / 32 | 32 / 32 | 38 / 38 | 26 / 26 | 26 / 26 |
| oxttl | 0.2.6 | 168 / 168 | 145 / 145 | 145 / 145 | 213 / 213 | 143 / 143 | 143 / 143 | 77 / 77 | 32 / 32 | 32 / 32 | 38 / 38 | 26 / 26 | 26 / 26 |
| rio_turtle | 0.8.6 | 168 / 168 | 145 / 145 | 145 / 145 | 213 / 213 | 143 / 143 | 143 / 143 | 48 / 77 | 0 / 32 | 0 / 32 | 26 / 38 | 0 / 26 | 0 / 26 |
| sophia_turtle | 0.10.0 | 168 / 168 | 145 / 145 | 145 / 145 | 213 / 213 | 143 / 143 | 143 / 143 | 77 / 77 | 32 / 32 | 32 / 32 | 38 / 38 | 26 / 26 | 26 / 26 |
| turtle-syntax | 6.0.0 | 160 / 168 | n/a | n/a | n/a | n/a | n/a | 34 / 77 | n/a | n/a | n/a | n/a | n/a |
| oxixml-turtle | 0.1.3 | 168 / 168 | 145 / 145 | 145 / 145 | 213 / 213 | 143 / 143 | 143 / 143 | 35 / 77 | 0 / 32 | 0 / 32 | 13 / 38 | 0 / 26 | 0 / 26 |
| rdf-reader-turtle | 0.5.0 | 168 / 168 | 145 / 145 | n/a | n/a | n/a | n/a | 77 / 77 | 32 / 32 | n/a | n/a | n/a | n/a |
| rdf-reader-trig | 0.5.0 | n/a | n/a | n/a | 213 / 213 | 143 / 143 | n/a | n/a | n/a | n/a | 38 / 38 | 26 / 26 | n/a |
| rdftk_io | 0.3.4 | n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a |
| purrdf-rdf | 5.1.2 | 162 / 168 | 145 / 145 | 145 / 145 | 197 / 213 | 143 / 143 | 143 / 143 | 77 / 77 | 32 / 32 | 32 / 32 | 38 / 38 | 26 / 26 | 26 / 26 |
| turtle-syntax-next | 7.0.1 | 161 / 168 | 129 / 145 | n/a | n/a | n/a | n/a | 34 / 77 | 0 / 32 | n/a | n/a | n/a | n/a |
<!-- /compliance:turtle -->

#### Evidence

- Ours: `rdf-turtle-codec-0.0.9/README.md` (limits, 2 KiB read-ahead, 32-level nesting, 1.1/1.2 coverage, W3C table 496 syntax + 346 eval, prefix/base via iri-namespace), `src/read.rs:44-60` (`ReadError`), `src/read/pull.rs:22-65` (`new`, `with_base`, `next_item`, `lend_item`). Send: /tmp/rdfa1/sendcheck/src/main.rs.
- oxttl: `oxttl-0.2.6/src/turtle.rs:56-90,159,194,382,882,915` (`lenient`, `with_base_iri`, `with_prefix`, tokio reader/writer, `prefixes()`), `src/lib.rs:25-28`, `src/toolkit/lexer.rs:121-130`, `src/terse.rs:43,87-112` (error recovery, `VERSION`/rdf-12).
- rio: `rio_turtle-0.8.6/src/turtle.rs:54,114`, `src/lib.rs:78`, README (RDF-star, unmaintained).
- sophia: `sophia_turtle-0.10.0/src/parser/*`, root README line "parsers and serializers for the Turtle-family (for RDF 1.2)".
- turtle-syntax: both READMEs ("RDF 1.1 Turtle parser", locspan code mapping), `src/lexing.rs:236-243` (`Lexer<C: Iterator<Item=Result<DecodedChar,E>>>`).
- oxixml-turtle: README sections "Conformance", "Replaces". oxirs-ttl README (feature table). purrdf: `native_codecs/stream.rs:30-40`.
- Compliance suites are out of scope here; self-reported figures flagged.



### Non-Rust baselines (not run here)

#### Identity

| Impl | Lang | Latest | Released | Licence | In competitor-watch | Status |
|---|---|---|---|---|---|---|
| Apache Jena RIOT | Java | 6.4.0 | 2026-12-12 | Apache-2.0 | no | active |
| Eclipse RDF4J Rio | Java | 6.1.0 (GH 2026-12-11; Maven 6.1.0 dir 2026-09-12) | 2026-12-11 | BSD-3-Clause | no | active |
| Raptor 2 | C | 2.0.16 | 2023-03-01 | LGPL-2.1+/GPL-2+/Apache-2.0 | no | maintenance |
| Serd | C | 0.32.10 | 2026-06-08 | ISC | no | active |
| rdflib (turtle/notation3/trig) | Python | 7.6.0 | 2026-02-13 | BSD-3-Clause | no | active |
| N3.js | JS/TS | 2.13.12 | 2026-10-10 | MIT | no | active |
| rdf-parse | JS/TS | 5.0.0 | 2026-01-09 | MIT | no | active |
| dotNetRDF | C# | 3.5.2 | 2026-06-27 | MIT | no | active |
| ruby-rdf rdf-turtle | Ruby | 3.3.1 | 2024-03-17 | Unlicense | no | slow (develop pushed 2025-07-15) |
| Attean (Perl) | Perl | 0.040 | n/a (in W3C 1.2 report) | ? | no | listed in RDF 1.2 report |
| eyemind / rdf12conv | JS / Python | 0.9.40 / unknown | - | ? | no | in RDF 1.2 report |
| Chelona, Green Turtle, Wesin, SWObjects, Turtle Parser, RDF::Trine, EYE | various | - | - | - | no | dormant; only in 2017 report |


#### Features

| Impl | Async API | Streaming model | Bounded memory | R/W; RDF versions | Prefix + base | Error recovery | Typed errors w/ pos | Send | WASM |
|---|---|---|---|---|---|---|---|---|---|
| Jena RIOT | no (`AsyncParser` thread + blocking iterator) | push `StreamRDF` / pull | streaming; writer "pretty" modes buffer | R+W Turtle/TriG 1.1; 1.2 triple terms (rdf-tests-cg in repo) | `.base()`, prefix map in `StreamRDF.prefix`, PrefixMap on write | `ErrorHandler` strict/warn | line:col in messages | n/a | no |
| RDF4J Rio | no | callback `RDFHandler` | streaming; no cap stated | R+W; 1.2 incl. annotation syntax (rdf12.md) | base arg, `NamespaceListener`, namespaces on write | ParserConfig lenient settings | `RDFParseException` line/col (?) | n/a | no |
| Raptor | no | callback | streaming | R: Turtle 2008+2013, TriG; W: Turtle 2013 (no TriG writer listed) | base URI arg, namespace callbacks | warnings | locator | n/a | C portable |
| Serd | no | push sink; streaming abbreviated Turtle writer w/ tiny memory | by design | R+W Turtle, TriG; no 1.2 stated | env (base+prefix), relative-IRI resolve/relativise | `SERD_STRICT` lenient flags (?) | `SerdStatus`+cursor | n/a | libc only |
| rdflib | no | load whole doc (?) | unbounded | R+W Turtle/TriG/N3; no 1.2 stated | `base`/`publicID`, namespace manager | strict | exception text | n/a | pure Python |
| N3.js | Node stream `StreamParser`, callbacks (async, back-pressure through pipe) | real async stream | files > memory ok; triple-term nesting cap 1024 | R+W Turtle/TriG/N3; RDF 1.2 incl. `VERSION`/`@version`, triple terms | `baseIRI`, prefix event/callback, writer prefixes | `format` strict | errors with `context` | n/a | browser yes |
| dotNetRDF | sync (?) | handler callbacks | tokeniser | R+W Turtle/TriG; RDF-star | base uri, namespace map | `TurtleSyntax` modes (?) | `RdfParseException` pos (?) | n/a | .NET |
| ruby-rdf turtle | sync | enumerator | streaming | R+W Turtle; provisional RDF 1.2 triple terms + dirLangString [README 22,39-43] | `base_uri`, `prefixes` | `validate`/`canonicalize` opts (?) | `RDF::ReaderError` lineno | n/a | no |


#### Published reports

| Impl | RDF 1.1 Turtle (291) | RDF 1.1 TriG (335) | RDF 1.2 Turtle syntax (77) | RDF 1.2 Turtle eval (32) | RDF 1.2 TriG syntax (38) | RDF 1.2 TriG eval (26) |
|---|---|---|---|---|---|---|
| Jena RIOT | 291/291 | 335/335 | no published report (in-repo tests) | - | - | - |
| Raptor | 291/291 | - | no published report | - | - | - |
| Serd | 291/291 | - | no published report | - | - | - |
| rdflib | 287/291 | 335/335 | no published report | - | - | - |
| N3.js | 291/291 | 335/335 | 73/77 | no published report | 35/38 | no published report |
| dotNetRDF | 291/291 | - | no published report | - | - | - |
| ruby-rdf (RDF::Turtle / RDF::TriG) | 291/291 | 335/335 | no published report | - | - | - |
| Sophia (Rust ref.) | - | - | 77/77 | 32/32 | 38/38 | 26/26 |
| Attean | - | - | 74/77 | 32/32 | 35/38 | 26/26 |
| eyemind | - | - | 77/77 | 32/32 | 38/38 | 26/26 |
| rdf12conv | - | - | 72/77 | 32/32 | 35/38 | 26/26 |
| RDF4J Rio | no published report | no published report | no published report | | | |
Reports: https://w3c.github.io/rdf-tests/rdf/rdf11/rdf-turtle/reports/ (W3C doc 10 Jan 2017; implementations from 2017, versions not stated); https://w3c.github.io/rdf-tests/rdf/rdf11/rdf-trig/reports/ (21 Jun 2015); https://w3c.github.io/rdf-tests/rdf/rdf12/rdf-turtle/reports/ and .../rdf-trig/reports/ (both 17 Dec 2026). Counts computed by me from the matrices.


#### Evidence

Versions/dates: see line.md [1]-[9]; Raptor/Serd READMEs; N3.js README lines 24-25,186,201-222,251,362-367 (async/streaming, strict `format`, baseIRI, 1024 triple-term cap, `version` writer option); ruby-rdf/rdf-turtle README lines 22,39-43; Jena https://jena.apache.org/documentation/io/rdf-input.html; RDF4J rdf12.md; Serd README lines 6-30.
`?` = from general knowledge, not source-verified.


## RDF/XML

Our codec: `rdf-xml-codec` (first row of every table).

### Rust implementations

#### Identity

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


#### Features

| Crate | 1 Async | 2 Streaming | 3 Bounded | 4 R/W; specs | 5 Prefix/base | 6 Recovery | 7 Error pos | 8 Send | 9 no_std/WASM |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **rdf-xml-codec** | Tokio `AsyncRead` (`next_triple`) / `AsyncWrite` | real pull, back-pressured (4 KiB read-ahead; cancelled pull -> `Error::Interrupted`) | yes: document byte budget (required), XML event 128 KiB, literal 1 MiB, element depth 64, rdf:ID byte budget, entity depth 16 / 1 MiB expansion; writer one open node + bounded fragment | R+W; RDF/XML 1.1 and 1.2 (parseType Triple, annotations, `its:dir`, `rdf:version`); README says "a **subset**": unsupported constructs return `Error::Unsupported` | `xml:base` inherited, base in `Config`, internal DTD entities (external refused); writer uses iri-namespace prefix maps | fail-fast; later calls `Error::Failed` | typed variants, **no line/col** (`Xml(quick_xml::Error)`, `Syntax(&'static str)`) | yes (compile-checked) | not stated |
| oxrdfxml | sync `Read`, `AsyncRead` (`async-tokio`), slice; async writer | pull iterator / async `next()` | `MAX_ENTITY_NESTING` 1024; no doc/depth budget found | R+W; RDF/XML 1.1, 1.2 behind `rdf-12` (version, dir, annotation, parseType Triple present in parser state) | `with_base_iri`, `prefixes()`, `base_iri()`; serializer `with_prefix` | `lenient()` (skips validation); fail-fast | `buffer_position()` byte offset; error type has no structured position | yes (compile-checked) | not stated |
| oxixml-rdfxml | sync + `async-tokio` | pull / async `next()` | ? | R+W; "full RDF/XML 1.1 grammar", 166/166 on 1.1 syntax suite (self-reported); **no 1.2** (feature only `rdf-12-unification-guard`) | oxrdfxml API mirrored | ? | ? | yes (compile-checked) | not stated |
| rio_xml | sync `BufRead` | callback + iterator | no cap found (`in_literal_depth` counter only) | R+W; RDF/XML 1.1; no 1.2 | `new(reader, base_iri)` | fail-fast | line/byte (`ParseError`) | n/a | not stated |
| sophia_xml | sync `BufRead` | triple `Source` over oxrdfxml iterator | inherits oxrdfxml | R+W; "RDF/XML 1.2" (docs) via oxrdfxml `rdf-12` | `base` option only | inherits | inherits | n/a | not stated |
| rdf-reader-rdfxml | async stream over oxrdfxml | wrapper | inherits | R only (writer separate crate) | inherits | inherits | inherits | ? | not stated |
| purrdf-rdf | sync | read whole (tree syntax; `stream.rs` docs) | unbounded | R+W; RDF/XML among native codecs, RDF 1.2 | ? | internal | line/col | n/a | wasm32 builds (README) |


### Compliance, measured (`tests/competitors`, same pinned W3C fixtures for every row)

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

#### Evidence

- Ours: `rdf-xml-codec-0.0.10/README.md` ("subset", limits, entity handling, 1.1/1.2 grammar, `Error::Interrupted`, "197 executed manifest entries"), `src/error.rs:1-40` (Error enum), `src/config.rs:25-45` (`Config::new(scope, base, max_bytes)`). Send: /tmp/rdfa1/sendcheck/src/main.rs.
- oxrdfxml: `oxrdfxml-0.2.6/src/parser.rs:23,70-95,166,318-350,725-760,1096` (MAX_ENTITY_NESTING, `lenient`, tokio reader, `prefixes()`, `buffer_position`, rdf-12 state, parseType Triple), `src/error.rs`, Cargo features `async-tokio`, `rdf-12`.
- oxixml-rdfxml: README ("full RDF/XML 1.1", "166/166", "Replaces"), Cargo features; `src/parser/mod.rs:151,363` (tokio reader).
- rio_xml: `rio_xml-0.8.6/src/parser.rs:64-82`, README unmaintained notice.
- sophia_xml: `sophia_xml-0.10.0/src/parser.rs:1-50`, `Cargo.toml` (oxrdfxml features `rdf-12`), `serializer.rs:1-30`.
- rdf-reader-rdfxml: Cargo.toml (dependency oxrdfxml).
- rdftk_io README table. purrdf `native_codecs/stream.rs:30-40`.
- Compliance numbers deliberately omitted (other agent); self-reported flagged.



### Non-Rust baselines (not run here)

#### Identity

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


#### Features

| Impl | Async | Streaming | Bounded memory | R/W; versions | Prefix/base | Recovery | Typed errors | Send | WASM |
|---|---|---|---|---|---|---|---|---|---|
| rdfxml-streaming-parser | Node Transform stream (async, pipe back-pressure) | real stream, SAX-based | "documents larger than memory" (README; no explicit caps) | **R only**; RDF/XML 1.2 (README line 7; `rdf:version` event) | `baseIRI`, xml:base, prefix handling per spec | fails by default; `strict`/`allowInvalidIris` style options (?) | errors without line/col (?) | n/a | browser works via webpack/browserify (README) |
| Jena | no (sync) | RIOT RDF/XML = SAX streaming in; writers: pretty (buffers) / plain | streaming parse; pretty writer in-memory | R+W RDF/XML 1.1 + 1.2 (PR 3802) | base, PrefixMap | ErrorHandler | line/col | n/a | no |
| RDF4J | no | SAX callbacks | streaming | R+W RDF/XML, RDF 1.2 (?) | base, namespaces | ParserConfig | RDFParseException | n/a | no |
| Raptor | no | libxml2/expat SAX callbacks | streaming | R+W (regular, abbreviated, XMP) | base, namespaces | warnings | locator | n/a | no |
| rdflib | no | whole doc (SAX into Graph) | unbounded | R+W | base, ns manager | strict | exception | n/a | pure Python |
| dotNetRDF | sync | DOM or streaming parser | ? | R+W | base, ns map | ? | yes | n/a | .NET |


#### Published reports

| Impl | RDF 1.1 RDF/XML tests (162) | RDF 1.2 RDF/XML |
|---|---|---|
| rdfxml-streaming-parser | 162/162 (only subject in report) | no published report (no rdf12 RDF/XML report exists on w3c.github.io/rdf-tests index) |
| Jena, RDF4J, Raptor, rdflib, dotNetRDF, ruby-rdf | no published report (RDF/XML report lists only rdfxml-streaming-parser; older 2004 test-suite results not retrievable) | no published report |
Report: https://w3c.github.io/rdf-tests/rdf/rdf11/rdf-xml/reports/ (undated; example assertion dated 2018-10-08; counts mine). Jena runs rdf-tests-cg in-repo: https://github.com/apache/jena/tree/main/jena-arq/testing/rdf-tests-cg


#### Evidence

rdfxml-streaming-parser README lines 7,15-45 (https://github.com/rdfjs/rdfxml-streaming-parser.js); npm registry 3.3.0 2026-08-13; Jena PR https://github.com/apache/jena/pull/3802; RDF4J PR #6069; Raptor README; versions as in line.md.
`?` unverified.


## JSON-LD

Our codec: `rdf-jsonld-codec` (first row of every table).

### Rust implementations

#### Identity

| Implementation | Lang | Latest | Released | Versions (all / 2025-26) | Licence | In our competitor-watch | MSRV / maintenance |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **rdf-jsonld-codec (ours)** | Rust 2024 | 0.0.1 | 2026-12-17 | 1 / 1 | Apache-2.0 | n/a (own bench vs oxjsonld 0.2.8, README "Performance") | 1.99.1; active, first release (survey said "unpublished": wrong) |
| oxjsonld | Rust | 0.2.8 | 2026-12-09 | 13 / 13 | MIT OR Apache-2.0 | yes | 1.87; active (oxigraph repo pushed 2026-12-14) |
| json-ld (T. Haudebourg) | Rust | 0.23.0 | 2026-11-17 | 37 / 4 | MIT/Apache-2.0 | yes | 1.96.0; active (repo pushed 2026-11-17). Older split crates `json-ld-core/-syntax/-expansion/...` stay at 0.21.4 (2026-02-19); `json-ld-next*` 0.22.0 (2026-08-04) are a parallel line |
| sophia_jsonld | Rust 2024 | 0.10.0 | 2026-05-19 | 12 / 1 | Apache-2.0 / CECILL-B | yes | n.s.; depends on **json-ld 0.15.1** (old), not 0.23 |
| jsonld + jsonld-core/-expansion/-compaction/-syntax/... (mskvarc fork of json-ld) | Rust 2024 | 0.30.1 | 2026-12-17 | 20 / 20 | MIT OR Apache-2.0 | no | 1.96; self-declared "experimental", API unstable (README status) |
| oxixml-jsonld (COOLJAPAN OxiXML, "replaces oxjsonld") | Rust 2024 | 0.1.3 | 2026-12-08 | 3 / 3 | Apache-2.0 | no | 1.85; active |
| umf-json-ld (+ -core/-syntax/... companions) | Rust 2021 | 0.21.5 | 2026-11-30 | 2 / 2 | MIT OR Apache-2.0 | no | 1.83; **republished snapshot of json-ld 0.21.4 for the UMF registry** (UMF-SOURCE-PROVENANCE.txt), not an independent implementation |
| rdf-reader-jsonld / rdf-writer-jsonld (RDF.rs) | Rust 2024 | 0.5.0 | 2026-10-04 | 6 / 6 | Unlicense | no | 1.97; "under heavy construction"; thin wrappers over oxjsonld/sophia_jsonld (Cargo deps) |
| rdftk_io (`json-ld` feature) | Rust 2021 | 0.3.4 | 2026-06-20 | 16 / 1 | MIT | no (survey listed it for JSON-LD: it does **not** implement it) | module is an empty stub; README table lists JSON-LD as "TBD" |
| rudof_jsonld | Rust 2024 | 0.3.49 | 2026-12-13 | 2 / 2 | MIT OR Apache-2.0 | no | extracts JSON-LD from HTML `<script>` only (HTML content algorithms); not a document parser |
| ojak-jsonld | Rust | 0.1.1 | 2026-12-05 | n/a | MIT | no | 1.95; `no_std`; expansion/compaction over bundled contexts + URDNA2015 N-Quads; no remote contexts |
| ikigai-jsonld, oxilite-jsonld | Rust | 0.6.0 / 0.10.0 | 2026-12-02 / 2026-11-03 | - | MIT OR Apache-2.0 (both) | no | wrappers over `json-ld` crate (ikigai: expand/compact/flatten ops; oxilite: store verbatim + `json-ld` toRdf) |
| Dormant/not codecs (one line) | | | | | | | `veyrheim-jsonld` 0.0.0 (crates.io tarball unreadable/empty), `swls-lang-jsonld` (LSP tooling over rowan), `cbor-ld` (CBOR-LD), `toon-ld`, `mif-frontmatter`, `ontomark-compile` (emits JSON-LD, no parser) |


#### Features

| Implementation | Async API | Streaming model | Bounded memory | Read/Write; spec versions | Prefix / base | Lenient vs strict | Error positions | `Send` futures | no_std / WASM |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **ours** | Tokio `AsyncRead`/`AsyncWrite` only; no sync twin | back-pressured async pull (`next_quad`); retains one top-level item (or one `@graph` member in `InputForm::Streaming`) | `ReadLimits`: nesting, token size, retained item, active-context terms, remote-context chain, bnode labels; byte cap + max quads; writer per-item byte limit | R: JSON-LD 1.0/1.1 toRdf (Expansion + Deserialize to RDF, `rdfDirection`, `expandContext`, JCS, generalized RDF); W: fromRdf-style expanded-array writer (`@type`/`@list` folding via indexed cursors). **No compaction/flatten.** 1.2 syntax = target only; RDF 1.2 terms refused by writer | base IRI optional; caller bnode scope; writer emits expanded form (no prefix map/`@context` out) | strict only; errors carry spec `JsonLdErrorCode`; read can return quads then fail | JSON byte offset (`invalid JSON at byte N`) + spec error code | n.s. (public traits `DocumentLoader: Send+Sync`, `IndexedCursor: Send`) | no (Tokio) |
| oxjsonld | Tokio via feature `async-tokio` (`for_tokio_async_reader/writer`), plus sync `Read`/`Write`/slice | non-streaming profile **buffers the whole file**; `JsonLdProfile::Streaming` skips buffering "in a few cases" | no hard limits (only `MAX_CONTEXT_RECURSION=8`) | R+W; JSON-LD 1.0/1.1 processing modes (toRdf/fromRdf only; no compact/flatten API); RDF 1.2 under feature `rdf-12` (base direction; JSON literals) | `with_base_iri`; parser exposes `prefixes()`/`base_iri()`; serializer `with_prefix` (writes `@context`) | `.lenient()` opt-in | `TextPosition` range for JSON syntax errors; semantic errors have `JsonLdErrorCode` but no location | n.s. (generic `R`); loader callback is `Send` | n.s. |
| json-ld 0.23 | `async_*` twins of every algorithm (`async fn` in trait); sync wrappers `resolve_sync` | load-whole-document: operates on in-memory `json-syntax` value | none stated; default feature `reqwest` = remote fetch on by default | expand/compact/flatten/toRdf (+ `algorithms`); JSON-LD 1.0 + 1.1 (`JsonLdProcessingMode`); no fromRdf in README; RDF 1.2 n.s. | `RemoteJsonLdDocument` base; no prefix map I/O | warnings + `Lenient<T>` invalid-value tolerance (`core/warning.rs`, `core/lenient.rs`) | `miette` diagnostics via `ext/miette.rs`; positions via json-syntax parse | **not guaranteed**: trait has `#[allow(async_fn_in_trait)]` (processor/mod.rs:274) | n.s. |
| sophia_jsonld | `async_parse_str`; sync path `block_on`s a Tokio runtime (panics with some loaders; parser.rs:41,149) | load-whole-document: result collected into `Vec` (parser.rs:95) | none | R+W; JSON-LD 1.1 API via old json-ld 0.15.1; sophia_api targets RDF 1.2 generic terms, JSON-LD codec n.s. | `JsonLdOptions::with_base/with_no_base`, `with_expand_context`, `with_compact_context` | strict | json-ld errors, no positions? | n.s. | n.s. |
| jsonld (mskvarc) | async algorithms (`.await`), loader trait | load-whole-document | none; `ProcessingCache` never evicts (README Stability) | expand/compact/flatten/toRdf; 1.1 + 1.0 mode; **no fromRdf**, no HTML extraction, no remote-doc negotiation; RDF 1.2 model via `rdfx` (triple terms, dir-lang strings, README:114) | `RemoteDocument` base | strict; negative tests do not yet check error code (README) | context-error location test (`tests/context_error_location.rs`) | **yes, tested** (`tests/send_futures.rs`) | n.s. |
| oxixml-jsonld | `async-tokio` feature mirrors oxjsonld, but async reader does `read_to_end` (parser.rs:306) | load-whole-document | `with_max_nesting_depth` | R+W; full 1.1 API: expand/compact/flatten/toRdf/fromRdf (framing absent); `rdf-12` feature writes `@direction`, triple terms refused | `with_base_iri`; prefixes | `.lenient()` | line/column (0-based) + offset (error.rs:15) | loader `Box<dyn DocumentLoader+Send>`; futures n.s. | n.s. |
| umf-json-ld | `futures`-based async algorithms (json-ld 0.21 line) | load-whole-document | none | 1.0/1.1; same as json-ld 0.21.4 | as json-ld | as json-ld | as json-ld | n.s. | n.s. |
| rdf-reader-jsonld | futures `Stream`, tokio file | delegates to oxjsonld (or sophia) | n.s. | R only | n.s. | n.s. | n.s. | n.s. | `#![no_std]` shell (lib.rs:36) but concrete backends need std |
| rdftk_io | none | none | n/a | **no JSON-LD** (README "TBD") | n/a | n/a | n/a | n/a | n/a |


### Compliance, measured (`tests/competitors`, same pinned W3C fixtures for every row)

<!-- compliance:jsonld -->
| Implementation | Version | toRdf positive evaluation | toRdf positive syntax | toRdf negative evaluation (rejected) | toRdf negative evaluation (exact error code) | fromRdf round trip | fromRdf round trip (indexed writer, list cell types folded) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **rdf-jsonld-codec** (ours) | 0.0.4 | 346 / 346 | 16 / 16 | 106 / 106 | 106 / 106 | 53 / 54 | 54 / 54 |
| oxjsonld | 0.2.8 | 326 / 346 | 16 / 16 | 102 / 106 | 100 / 106 | 47 / 54 | n/a |
| json-ld | 0.23.0 | 334 / 346 | 16 / 16 | 100 / 106 | n/a | 0 / 54 | n/a |
| sophia_jsonld | 0.10.0 | 336 / 346 | 16 / 16 | 100 / 106 | n/a | 49 / 54 | n/a |
| oxixml-jsonld | 0.1.3 | 341 / 346 | 16 / 16 | 102 / 106 | 100 / 106 | 54 / 54 | n/a |
| rdf-reader-jsonld | 0.5.0 | 295 / 346 | 16 / 16 | 97 / 106 | n/a | n/a | n/a |
| jsonld | 0.30.1 | 340 / 346 | 16 / 16 | 106 / 106 | 106 / 106 | n/a | n/a |
<!-- /compliance:jsonld -->

#### Evidence

- ours: `rdf-jsonld-codec-0.0.1/README.md` (streaming form, ReadLimits, JsonLdWriter, offline-context loader, "compaction, flattening ... remain ahead"); `src/json/error.rs:6-10` (byte offsets); `src/context/loader.rs:63` (`DocumentLoader: Send + Sync`); crates.io API (0.0.1, 2026-12-17, Apache-2.0, rust 1.99.1).
- oxjsonld: `oxjsonld-0.2.8/README.md:12-17`; `src/to_rdf.rs:83` (lenient), `:124` (with_profile), `:140` (base), `:227` (tokio reader), `:408` (load_document callback), `:451,:474` (prefixes/base_iri); `src/from_rdf.rs:69` (with_prefix), `:183` (tokio writer); `src/error.rs:62` (location); `src/profile.rs:240` (processing mode); `Cargo.toml:42-48` (features, `rdf-12`); `src/lib.rs:24` (recursion const).
- json-ld: `json-ld-0.23.0/src/processor/mod.rs:232-343` (async_expand/compact/flatten/to_rdf, `resolve_sync`), `:274` (`allow(async_fn_in_trait)`); `Cargo.toml:56-59` (default `reqwest`), `README.md` (in-memory `JsonValue::parse_str` example); `src/core/warning.rs:5`, `src/core/lenient.rs:3`; rust-version 1.96.0.
- sophia_jsonld: `sophia_jsonld-0.10.0/src/parser.rs:41,74,95,101,149`; `Cargo.toml` (`json-ld = 0.15.1`); `src/options.rs:177-323`; `src/serializer.rs`.
- jsonld: `jsonld-0.30.1/README.md` ("Status: experimental", Conformance table 385/244/58/465 run, "Stability", `rdfx` RDF 1.2 row at :114); `tests/send_futures.rs:1-30`.
- oxixml-jsonld: `oxixml-jsonld-0.1.3/README.md` (API coverage, framing absent, rdf-12 text); `src/parser.rs:58-107,148,163,175,306`; `src/error.rs:15-16,274`.
- umf-json-ld: `UMF-SOURCE-PROVENANCE.txt` ("carries json-ld 0.21.4").
- rdf-reader-jsonld: `Cargo.toml` deps (oxjsonld, sophia_jsonld); `src/lib.rs:36`. rdftk_io: `rdftk_io-0.3.4/README.md:25`, `src/json_ld/writer.rs` (26 lines, empty), `src/lib.rs:22`.
- rudof_jsonld / ojak-jsonld / ikigai / oxilite: each README.
- Maintenance: `gh api repos/<owner>/<repo>` pushed_at/archived (none archived): timothee-haudebourg/json-ld 2026-11-17, pchampin/sophia_rs 2026-12-09, mskvarc/jsonld 2026-12-17, cool-japan/oxixml 2026-12-08.


#### Corrections to the 2026-12-17 survey

- rdf-jsonld-codec **is published** (0.0.1, 2026-12-17), not "unpublished".
- Add as real json-ld implementations missing from the survey: `jsonld` 0.30 family (a fork of json-ld, not a rename), `oxixml-jsonld` (full 1.1 API incl. fromRdf; async reader still buffers), `umf-json-ld` (mirror of json-ld 0.21.4, not independent).
- `rdftk_io`: no JSON-LD at all (README "TBD", empty module) despite the survey's "JSON-LD (partial ?)".
- `sophia_jsonld` "JSON-LD in-memory ?": confirmed, results collected into a `Vec` and built on json-ld 0.15.1.
- `oxjsonld` 0.2.8: async feature exists (Tokio, feature `async-tokio`); remote contexts via an opt-in callback, none by default; supports RDF 1.2 only with feature `rdf-12`.
- `json-ld` 0.23 has remote loading (reqwest) **on by default**.


### Non-Rust baselines (not run here)

#### Identity

| Impl | Lang | Latest | Released | Licence | In competitor-watch | Status |
|---|---|---|---|---|---|---|
| jsonld-streaming-parser | JS/TS | 5.0.4 | 2026-12-12 | MIT | no | active |
| jsonld-streaming-serializer | JS/TS | 4.0.0 | 2025-01-08 | MIT | no | slow |
| jsonld.js | JS | 9.0.0 | 2025-11-21 | BSD-3-Clause | no | active (repo pushed 2026-03-04) |
| Titanium JSON-LD | Java | 2.0.0 | 2026-12-01 | Apache-2.0 | no | active |
| jsonld-java | Java | 0.13.6 | 2023-11-06 | BSD-3-Clause | no | dormant (pushed 2024-01-10); JSON-LD 1.0 |
| Jena (uses Titanium for JSON-LD 1.1) | Java | 6.4.0 | 2026-12-12 | Apache-2.0 | no | active (? Titanium dependency) |
| RDF4J Rio JSON-LD | Java | 6.1.0 | 2026-12-11 | BSD-3-Clause | no | active; JSON-LD 1.1 (?) |
| PyLD | Python | 3.3.0 (4.x on main) | 2026-09-02 | BSD-3-Clause | no | active |
| rdflib JSON-LD plugin (built in since 6.0; `rdflib-jsonld` 0.6.2 2021-09-18 obsolete) | Python | 7.6.0 | 2026-02-13 | BSD-3-Clause | no | active; JSON-LD 1.0 only (?) |
| json-gold | Go | v0.9.1 | 2026-10-02 | Apache-2.0 | no | active |
| ruby-rdf json-ld | Ruby | 3.3.2 | 2024-07-29 | Unlicense | no | slow |
| dotNetRDF (JSON-LD 1.0 parser) | C# | 3.5.2 | 2026-06-27 | MIT | no | ? |
| JSON-LD.ex (Elixir), jsonld-cpp (C++ 0.5.0), guile-jsonld, JSONLD (Perl) | - | - | - | - | no | in W3C report |


#### Features

| Impl | Async | Streaming | Bounded memory | Versions | Base/prefix | Recovery | Typed errors | Send | WASM |
|---|---|---|---|---|---|---|---|---|---|
| jsonld-streaming-parser | Node Transform stream, `import()` (async, pipe back-pressure) | real streaming with `streamingProfile` (else buffers) | "documents larger than memory" only with streaming profile; `skipContextValidation` | **R only (toRdf)**; JSON-LD 1.1 (`processingMode` 1.0/1.1), JSON-LD-star, RDF 1.2 base direction (`rdfDirection`) | `baseIRI`, `context`, documentLoader | `strictValues`, `errorOnInvalidIris` | `ERROR_CODES` jsonld error codes (no positions) | n/a | browser (yes, README) |
| jsonld.js | Promise API, `documentLoader` | load whole doc | unbounded | R+W (toRdf/fromRdf, expand/compact/flatten/frame/canonize); 1.0+1.1 | base, `expandContext`, loader | `safe` mode (?) | `JsonLdError` code | n/a | browser yes |
| Titanium | sync | whole doc | configurable "resource limits" (README) | 1.1 expansion/compaction/flatten/toRdf/fromRdf (frame in 0.x); RDF 1.2 dirLangString | base, document loaders (LRU cache) | processing policies (undefined terms, dropped values) | `JsonLdError` codes | n/a | no |
| PyLD | sync; aiohttp loader optional | whole doc | unbounded | 1.1 API + framing + RDFC-1.0 | base, loader | - | `JsonLdError` | n/a | pure Python |
| json-gold | sync | whole doc | unbounded | 1.1 w/ gaps (no `@included` compaction; README) | base, loader | - | error codes | n/a | no |
| ruby-rdf json-ld | sync | whole doc | unbounded | 1.1 all (toRdf, fromRdf, framing, HTML) | base, prefixes | - | `JsonLdError` | n/a | no |
| jsonld-java | sync | whole doc | unbounded | 1.0 | - | - | - | n/a | no |


#### Published reports: W3C JSON-LD 1.1 processor report, dated 10 April 2025; it tested older releases

https://w3c.github.io/json-ld-api/reports/
| Impl (tested release) | Expansion | Compaction | Flatten | Framing | toRdf | fromRdf | Remote doc | HTML |
|---|---|---|---|---|---|---|---|---|
| Titanium (0.7) | 369/376 | 239/244 | 55/55 | 88/91 | 445/456 | 51/52 | 17/18 | - |
| jsonld.js (3.1.0) | 366/376 | 238/244 | 55/55 | 89/91 | 434/456 | 49/52 | 17/18 | - |
| PyLD (2.0.1) | 366/376 | 238/244 | 55/55 | 89/91 | 438/456 | 49/52 | 18/18 | 49/50 |
| JSON::LD ruby (3.1.3) | 366/376 | 238/244 | 55/55 | 89/91 | 440/456 | 51/52 | 18/18 | 49/50 |
| jsonld-streaming-parser (2.0.0) | - | - | - | - | 440/456 | - | - | - |
| jsonld-streaming-serializer (1.1.0) | - | - | - | - | - | 33/52 | - | - |
| rdf-parse (1.3.0) | - | - | - | - | - | - | - | 20/50 |
| json-gold (v0.3.0) | 356/376 | 232/244 | 55/55 | 35/91 | 418/456 | 36/52 | 15/18 | - |
| JSON-LD.ex (1.0.0) | 376/376 | 243/244 | 55/55 | - | 454/456 | 51/52 | 17/18 | - |
| jsonld-cpp (0.5.0) | 376/376 | - | - | - | 455/456 | - | - | - |
| guile-jsonld (1.0.0) | 366/376 | 238/244 | 55/55 | - | 424/456 | 51/52 | 18/18 | 32/50 |
| JSONLD perl (0.004) | 366/376 | - | - | - | 439/456 | - | - | - |
| Sophia (Rust ref., 0.5.0) | - | - | - | - | - | 51/52 | - | - |
Own suite claims: Titanium README "Conformance" table (2.0.0 era): Expansion 380/380, Compaction 245/245, Flattening 55/55, toRdf 455/457, fromRdf 53/53 (https://github.com/filip26/titanium-json-ld). Not in W3C report (no published report): Jena, RDF4J, jsonld-java, rdflib, dotNetRDF, current versions of jsonld.js 9 / PyLD 3.3 / json-gold 0.9 / jsonld-streaming-parser 5 (report lists much older releases). No RDF 1.2 JSON-LD report exists.


#### Evidence

W3C report parsed by me from the HTML (section A Test Subjects). READMEs: jsonld-streaming-parser lines 7-13,196-215; Titanium lines 8-40; json-gold lines 7-46; pyld lines 45-60; jsonld.js lines 41-80. Versions: npm / PyPI / Maven Central / GitHub tags as in line.md; jsonld-java tag v0.13.6 2023-11-06.
`?` unverified.


## RDFa

Our codec: `rdf-rdfa-codec` (first row of every table).

### Rust implementations

#### Identity

| Implementation | Lang | Latest | Released | Versions (all / 2025-26) | Licence | In our competitor-watch | MSRV / maintenance |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **rdf-rdfa-codec (ours)** | Rust 2024 | 0.0.8 | 2026-12-17 | 8 / 8 (survey said 0.0.4, 4: stale) | Apache-2.0 | n/a | 1.99.1; active |
| oxixml-rdfa | Rust 2024 | 0.1.3 | 2026-12-08 | 3 / 3 | Apache-2.0 | yes | 1.85; active (cool-japan/oxixml pushed 2026-12-08) |
| rudof_rdfa | Rust 2024 | 0.3.49 | 2026-12-13 | 2 / 2 | MIT OR Apache-2.0 | yes | n.s.; active (rudof-project/rudof 2026-12-13); part of rudof workspace |
| graph-rdfa-processor | Rust | 0.4.0 | 2026-10-12 | 31 / 23 | MIT | yes | 1.98; README header "(WIP)"; active |
| rdfa-wasm | Rust (wasm-bindgen) | 0.4.0 | 2026-10-12 | 30 / 23 | MIT | yes (survey said "wasm-targeted ?": confirmed, it is the wasm-bindgen wrapper of graph-rdfa-processor, `src/lib.rs:72`) | 1.98; same repo as graph-rdfa-processor |
| Dormant / not RDFa | | | | | | | `rdftk_io` lists RDFa as "TBD" (README:26, no code). `meta_oxide` 0.1.1 (HTML metadata extractor, "13 formats"; not RDFa-conformant, not checked) |


#### Features

| Implementation | Async API | Streaming model | Bounded memory | Read/Write; spec versions | Prefix / base | Lenient vs strict | Error positions | `Send` futures | no_std / WASM |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **ours** | Tokio `AsyncRead` only; no sync twin | back-pressured async pull (`next().await`), reads at most one 8 KiB buffer ahead; `rdfa:copy` patterns held back until end | `Config` `ByteLimit`, element depth limit, list limit (1024 default), pattern byte budget; no spill, no DOM | R only; RDFa Core 1.1 (3rd ed.) via XML+RDFa, HTML+RDFa (html5ever tokenizer, no tree builder), XHTML+RDFa 1.1 (`Xhtml1Reader`); RDFa 1.0 open; vocab entailment rejected; "RDF 1.2 integration tracked". Own claim: html5 170/170, xhtml5 176/177, xhtml1 180/181, xml 126/126 | `xml:base`/`<base href>` (settled before body), prefix/vocab/initial context embedded, caller bnode scope; no prefix map out | strict: "error ends the document", `Unsupported` typed error for out-of-scope constructs | none (typed `Error` variants carry limits, `Syntax(&'static str)`) | n.s. (`unsafe impl Send for Lexer`, `html/tokens.rs:33`, suggests intent) | no (Tokio) |
| oxixml-rdfa | none (sync `Read` -> `read_to_string`, `parser.rs:183`) | load-whole-document: builds `oxixml-dom` tree, then walks it; output deduplicated | `max_depth` (DEFAULT_MAX_DEPTH) only | R only; RDFa 1.1 §7.5 fourteen steps, HTML5/XHTML5/XHTML1/XML host languages, HTML+RDFa extensions (`<time>`, `rdf:HTML`, property copying), `@role`. Own claim: html5 170/170, xhtml1 181/181, xhtml5 177/177, xml 126/126 | `with_base_iri`, `with_host_language`, `xmlns`/`@prefix`, initial contexts | strict (`RdfaSyntaxError`) | message only | n.s. | n.s. |
| rudof_rdfa | none | load-whole-document (`&str` -> scraper DOM -> in-memory graph) | none | R only; RDFa Core 1.1 + HTML+RDFa 1.1, HTML5 host only; own claim: 171 tests of RDFa 1.1 HTML5 run via SPARQL ASK | `RdfaParser::new(base)`; `<base>` overrides; initial_context.rs | strict (`RdfaError::{InvalidBase,Rdf}`) | none | n.s. | n.s. |
| graph-rdfa-processor | none | load-whole-document (scraper DOM, `Result<String,Box<dyn Error>>`) | none | R only; "RDFa Core / Primer coverage" claim, EARL link; output N-Triples text; optional `rdf:HTML` extraction; `well_known_prefix` for skolemised bnodes | base param; prefixes via `prefix`/`vocab` | strict, errors are `&str`/`Box<dyn Error>` | none | n.s. | wasm32 target supported (Cargo.toml:65,72; rdfa-wasm npm package) |


### Compliance, measured (`tests/competitors`, same pinned W3C fixtures for every row)

<!-- compliance:rdfa -->
| Implementation | Version | XML+RDFa 1.1 | HTML5+RDFa 1.1 | XHTML5+RDFa 1.1 | XHTML1+RDFa 1.1 | RDFa inlist (0218-0227, XML wrapper) |
| --- | --- | --- | --- | --- | --- | --- |
| **rdf-rdfa-codec** (ours) | 0.0.9 | 126 / 126 | 170 / 170 | 176 / 177 | 180 / 181 | 10 / 10 |
| oxixml-rdfa | 0.1.3 | 126 / 126 | 170 / 170 | 177 / 177 | 181 / 181 | 10 / 10 |
| rudof_rdfa | 0.3.49 | n/a | 170 / 170 | 174 / 177 | 171 / 181 | n/a |
| graph-rdfa-processor | 0.4.0 | n/a | 46 / 170 | 46 / 177 | 54 / 181 | n/a |
<!-- /compliance:rdfa -->

#### Evidence

- ours: `rdf-rdfa-codec-0.0.8/README.md` (pull reader, ByteLimit, list/pattern limits, HTML/XHTML host rules, qualification counts, "RDFa 1.0 remains open"); `src/error.rs:6-27` (error variants without positions); `src/html/tokens.rs:20-33`; crates.io API (0.0.8, 2026-12-17).
- oxixml-rdfa: `oxixml-rdfa-0.1.3/README.md` (steps, conformance counts), `src/parser.rs:48,51-56,86,96,156,171,183-199`, `src/host.rs:30-42`, `src/error.rs:60-80`.
- rudof_rdfa: `rudof_rdfa-0.3.49/README.md:5-30,95-105`, `src/lib.rs:28-60`, `src/error.rs:5-12`, `Cargo.toml` deps `scraper`, `prefixmap`.
- graph-rdfa-processor: `graph-rdfa-processor-0.4.0/README.md:1-12,95-101`, `src/lib.rs:40-100` (`scraper::Html::parse_document`), `Cargo.toml:65-72`; rdfa-wasm `src/lib.rs:72-109`.
- Search (crates.io queries "rdfa", "rdf a"): no other maintained RDFa extractor found; no crate named `rdfa` (as the survey says).


#### Corrections to the 2026-12-17 survey

- Our rdf-rdfa-codec is at 0.0.8 (8 versions), not 0.0.4.
- `rdfa-wasm` confirmed as the wasm wrapper of `graph-rdfa-processor` (same repo, same release day); not an independent implementation.
- Missing from the survey but present in our own watch list: `oxixml-rdfa` (0.1.3, claims all four RDFa 1.1 suites 170/181/177/126 passing), `rudof_rdfa` (0.3.49), `graph-rdfa-processor` (0.4.0). The survey's "Rust field is essentially empty" is wrong: four Rust RDFa extractors exist, and ours is the only async/streaming one (all three rivals build a DOM).


### Non-Rust baselines (not run here)

#### Identity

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


#### Features

| Impl | Async | Streaming | Bounded memory | Spec coverage | Base/prefix | Recovery | Typed errors | Send | WASM |
|---|---|---|---|---|---|---|---|---|---|
| rdfa-streaming-parser | Node Transform stream (async; pipe back-pressure) | real stream; `htmlParseListener` | "documents larger than memory" (README line 10) | RDFa 1.1 Core; profiles html/xhtml/xml/svg?; Lite? (`features` toggle, `profile`) | `baseIRI`, `language`; `<base>` honoured | processor-graph events (RDFa spec warnings) | errors via 'error' event, no position (?) | n/a | browser (?) |
| pyRdfa3 | sync | whole DOM | unbounded | RDFa 1.0/1.1 from (X)HTML, SVG, XML; vocab expansion, processor graph | base, `rdfa_version` | lenient, warnings in processor graph | Python exception | n/a | pure Python |
| rdf-rdfa | sync | DOM (Nokogiri) | unbounded | RDFa 1.1 + HTML5 microdata fallback (?) | base | `vocab_expansion`, `validate` opts | `RDF::ReaderError` | n/a | no |
| librdfa/Raptor | no | libxml2 SAX callback | streaming | RDFa 1.0 & 1.1 | base | warnings | locator | n/a | C |
| Any23 | no | extractor pipeline | ? | RDFa 1.1 extractor (+ microdata etc.) | base | ? | ? | n/a | no |


#### Published reports

https://rdfa.info/earl-reports/  (passes / tests; subject versions not stated)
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


#### Evidence

https://github.com/rubensworks/rdfa-streaming-parser.js README lines 1-12,40-60,104-118; https://rdfa.info/earl-reports/ (Test Subjects A.1-A.10; counts from section 2.x summary tables, parsed by me); https://github.com/RDFLib/rdflib README line 34; PyPI pyRdfa3 3.6.5 2026-01-17 (home https://prrvchr.github.io/pyrdfa3/); gh api repos/apache/any23 archived=true.
`?` unverified.


## OWL Functional-Style Syntax

Our codec: `owl-functional-codec` (first row of every table).

### Rust implementations

#### Identity

| Implementation | Lang | Latest | Released | Versions (all / 2025-26) | Licence | In our competitor-watch | MSRV / maintenance |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **owl-functional-codec (ours)** | Rust 2024 | 0.0.7 | 2026-12-17 | 7 / 7 (survey: 0.0.2) | Apache-2.0 | n/a | 1.99.1; active; README: "a subset of OWL 2 FSS" |
| horned-owl (`io::ofn`) | Rust 2024 | 7.1.0 | 2026-12-15 | 25 / 12 | LGPL-3.0 | yes | 1.88; active, very fast cadence (7 majors Jul-Dec 2026); nom reader since 6.0.0 |
| horned-pest (`ofn`, `omn`, `obo`) | Rust | 0.2.0 | 2026-12-08 | 2 / 2 | LGPL-3.0 | yes | 1.88; crate description: "deprecated in favour of the nom readers in horned-owl"; kept as differential-test reference |
| snomed-owl | Rust 2021 | 0.62.0 | 2026-12-16 | 65 / 65 | MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0 | yes (with snomed-core) | 1.98; active; **not** a general FSS parser: the SNOMED OWL-Expression refset subset |
| snomed-core | Rust | 0.62.0 | 2026-12-16 | 67 | same | yes | SCTID types/constants only (description "SNOMED core types: SCTID validation/generation"); no OWL parsing, it is snomed-owl's dependency |
| horned-functional | Rust | 0.4.0 | 2022-02-15 | 9 / 0 | MIT | no | dormant (repo fastobo/horned-functional pushed 2024-06-07); targets horned-owl 0.11; superseded by horned-owl `ofn` |
| horned-macro (`ofn!`/`omn!`) | Rust | 7.1.0 | 2026-12-15 | 6 / 6 | LGPL-3.0 | no | compile-time check of literals using the nom readers (releases.md v7); not a runtime codec |
| tree-sitter-owl-fn | Rust + C grammar | 1.5.1 | 2026-12-11 | 2 / 2 | Apache-2.0 | no | editor grammar for owl-ms-language-server; syntax tree only |
| owlish | Rust 2021 | 0.28.0 | 2023-07-05 | 61 / 0 | MIT OR Apache-2.0 | no | model "based on functional style syntax" but **no FSS parser/writer**, only Turtle read/`ttl()` write; dormant since 2023-07-12; uses `static mut` (`parser/mod.rs:30`) |
| athene-owlapi | Rust | 0.0.1 | 2026-07-02 | 1 / 1 | MIT OR Apache-2.0 | no | OWL 2 structural-spec API only (no syntax I/O) |


#### Features

| Implementation | Async API | Streaming model | Bounded memory | Read/Write; spec | Prefix / base | Lenient vs strict | Error positions | `Send` futures | no_std / WASM |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **ours** | Tokio `AsyncRead`/`AsyncWrite` only | real back-pressured async pull; 8 KiB read-ahead; one event per `next`; writer awaits sink per event | limits: tokens, comments, expanded IRIs, prefix count, operands (1024), expression depth 64 / 4096 nodes, annotation depth 64 / 4096 nodes; no spill needed (events) | R+W; OWL 2 FSS 2nd ed.; **subset**: declarations, class/object/data axioms, assertions, annotations, HasKey, DatatypeDefinition, data ranges; SWRL and some axioms not listed | `PrefixMap` from iri-namespace with `NameSyntax::OwlFunctional`; longest-prefix abbreviation on write; caller bnode scope | strict; errors stop reader; `Unsupported` typed error | none (`Syntax(&'static str)`, limit variants) | n.s. | no (Tokio) |
| horned-owl ofn | none (sync `BufRead`/`Write`) | pull iterator (`read_to_stream`, `StreamOntology`) since 6.0.0; whole-ontology `read` too; `write_stream` | nesting cap 128 (`MAX_NESTING`); no byte/size limits; `remote_body_limit` for imports; in-memory ontology | R+W; full OWL 2 + SWRL (README); FSS 2012 grammar (n.s. explicitly) | returns/accepts `PrefixMapping`; predefined prefixes known (v7.0.0); longest-prefix writer (v3.0.0) | `ParserConfiguration.lax` (v7.1.0 widened) vs strict | line, column, excerpt from nom error (`ofn/reader/error.rs`); `Location::{BytePosition,ByteSpan}` in `HornedError` | `Rc`-based `RcStr` default, `ArcStr` alias exists; config holds `Rc<Catalog>` -> n.s. for threads | none (std, `ureq` default feature `remote`) |
| horned-pest | none | load-whole-document (pest) | none | R only (ofn, omn, obo) | PrefixMapping | strict | pest line/col | n.s. | n.s. |
| snomed-owl | none (`parse(&str)`) | single-axiom string parse | nesting cap (parser.rs:10-12 `MaxNestingDepthExceeded`) | R only; SNOMED subset (spec/12-owl.md in repo) | `:` default only | strict | `pos` 0-based char index (error.rs:7-13) | n/a (sync) | `#![forbid(unsafe_code)]`; no_std n.s. |
| tree-sitter-owl-fn | none | incremental syntax-tree parse | n.s. | R (CST) only | n/a | error-tolerant CST | tree nodes | n/a | C-based wasm-capable grammar (n.s.) |
| horned-functional | none | load-whole-document (pest, memmap) | none | R+W (old) | yes | strict | pest | n.s. | n.s. |


### Compliance, measured (`tests/competitors`, same pinned W3C fixtures for every row)

<!-- compliance:functional -->
| Implementation | Version | Functional parse | Functional = reference | Functional writer round trip |
| --- | --- | --- | --- | --- |
| **owl-functional-codec** (ours) | 0.0.9 | 77 / 78 | 51 / 53 | 348 / 348 |
| horned-owl | 7.1.0 | 78 / 78 | 50 / 57 | 470 / 485 |
| horned-pest | 0.2.0 | 78 / 78 | 50 / 57 | n/a |
| tree-sitter-owl-fn | 1.5.1 | 78 / 78 | n/a | n/a |
| snomed-owl | 0.62.0 | 0 / 78 | n/a | n/a |
<!-- /compliance:functional -->

#### Evidence

- ours: `owl-functional-codec-0.0.7/README.md` (limits, events, PrefixMap, "subset" wording); `src/lib.rs:83-95` (`ReadError`); crates.io API.
- horned-owl: `README.md` (syntax list, "Streaming readers and writers for OWL/XML, Functional, Manchester and OBO"); `releases.md` v3.0.0 (longest prefix), v4.0.0 (stream interface), v6.0.0 (nom readers, streaming OFN/OMN/OBO, pest moved out), v7.0.0 (nesting 128, predefined prefixes), v7.1.0 (lax); `src/io/ofn/reader/stream.rs:497`; `src/io/ofn/reader/error.rs:1-40`; `src/io/ofn/writer/mod.rs:25,46`; `src/io/mod.rs:136-170` (ParserConfiguration: lax, remote_body_limit, local_only, `Rc<Catalog>`); `src/model.rs:172`; `src/error.rs:7-60`.
- horned-pest: crate description and `README.md` ("effectively deprecated").
- snomed-owl: `snomed-owl-0.62.0/README.md`, `src/parser.rs:10-16`, `src/error.rs:7-50`, `src/lib.rs:35`; snomed-core `Cargo.toml` description.
- owlish: `README.md:10-26`; `src/parser/mod.rs:30,51`; `src/serializer.rs` (`ToTtl`); `gh api` pushed 2023-07-12.
- horned-functional: `README.md` (horned-owl 0.11 pin), crates.io meta.


#### Corrections to the 2026-12-17 survey

- Our crate is at 0.0.7 (7 versions), not 0.0.2.
- `horned-pest` 0.2.0 is deprecated by its own description; horned-owl 7.1.0 has hand-written `nom` readers (6.0.0+) that stream. The survey's "No ?" for horned-pest streaming is right but the more relevant row is horned-owl, which does stream (iterator) in 6.0.0+.
- `snomed-core` is a SCTID/constants crate, not an OWL parser; only `snomed-owl` parses, and only the SNOMED subset.
- `horned-functional` is dormant (2022) and tied to horned-owl 0.11.
- horned-owl "2/10" in the survey: crates.io metadata shows 25 versions / 12 in 2025-26.


### Non-Rust baselines (not run here)

#### Identity

| Impl | Lang | Latest | Released | Licence | In competitor-watch | Status |
|---|---|---|---|---|---|---|
| OWLAPI 5 | Java | 5.5.1 | 2024-09-07 (tag owlapi-parent-5.5.1; Maven Central) | LGPL-3.0 or Apache-2.0 (LICENSE.html + LICENSE-2.0.txt in repo root) | no | maintained (default branch version5 pushed 2026-11-28); reference implementation |
| py-horned-owl | Python (PyO3 over Rust horned-owl) | 3.0.0 | 2026-12-06 | LGPL-3.0-or-later | no | active (main pushed 2026-12-08) |
| ROBOT | Java (OWLAPI CLI) | 1.9.11 | 2026-10-01 | BSD-3-Clause | no | active |
| ontapi (owlcs) | Java (OWLAPI impl over Jena) | 4.2.2 (Maven; Maven 4.1.1 earlier) | 2026-09-09 | ? | no | active |
| Owlready2 | Python (+ Java HermiT) | 0.51 | 2026-06-22 | LGPL-3.0-or-later | no | active |
| owlapy (dice-group) | Python | 1.7.0 | 2026-11-26 | ? (PyPI none; repo MIT) | no | active |
| funowl | Python | 0.2.3 | 2023-08-08 | CC0-1.0 | no | NOT SUPPORTED: README says migrate to py-horned-owl |


#### Features

| Impl | Async | Streaming | Bounded memory | R/W; OWL 2 coverage | Prefix/base | Recovery | Typed errors | Send | WASM |
|---|---|---|---|---|---|---|---|---|---|
| OWLAPI | no | JavaCC-style/hand parser (`parsers/.../functional`), whole ontology into memory (OWLOntology) | unbounded | R+W OWL 2 DL functional syntax (README line 17) | `Prefix`, `Ontology(<iri>)`; PrefixManager | `OWLParserException` strict; parser config can `MissingImportHandlingStrategy` / loader config (?) | `OWLParserException` line/col (?) | n/a | no |
| py-horned-owl | no | whole ontology | unbounded | R+W `ofn` (README table) | prefix mapping on load/save (?) | strict | Python exception, from Rust (horned-owl positions ?) | n/a | wheels only Linux/macOS/Windows |
| ROBOT | CLI | via OWLAPI | unbounded | R+W via OWLAPI (`--format ofn`) | prefixes via `--prefix` | OWLAPI | OWLAPI | n/a | no |
| funowl | no | whole doc | unbounded | R+W functional (README: goals 2,4); OWL 2 DL (?) | ? | ? | ? | n/a | no (unsupported) |
| Owlready2 | no | - | - | functional: not stated | - | - | - | - | - |


#### Published reports

| Impl | Result |
|---|---|
| all of the above | no published report (OWL 2 test-case results lived on owl.semanticweb.org / OWL WG wiki: wiki is archived read-only, https://www.w3.org/2007/OWL/wiki/Test_cases.html says tests moved to owl.semanticweb.org, which did not answer 2026-12-18; https://www.w3.org/TR/owl2-conformance/ defines the test format only) |
OWLAPI own tests: `contract/` module in https://github.com/owlcs/owlapi (no pass count published).


#### Evidence

OWLAPI README lines 17-19 (formats), `parsers/src/main/java/org/semanticweb/owlapi/functional`; py-horned-owl README "Usage" table; funowl README lines 8-10; Maven Central `net/sourceforge/owlapi/owlapi-distribution/maven-metadata.xml` (latest 5.5.1, 20240907); PyPI py-horned-owl 3.0.0 2026-12-06; GH release ROBOT v1.9.11 2026-10-01; PyPI owlready2 0.51 2026-06-22.
`?` unverified.


## OWL/XML

Our codec: `owl-xml-codec` (first row of every table).

### Rust implementations

#### Identity

| Implementation | Lang | Latest | Released | Versions (all / 2025-26) | Licence | In our competitor-watch | MSRV / maintenance |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **owl-xml-codec (ours)** | Rust 2024 | 0.0.7 | 2026-12-17 | 7 / 7 (survey: 0.0.3) | Apache-2.0 | n/a (README benchmarks vs horned-owl stream and ontology) | 1.99.1; active; "a subset of OWL/XML" |
| horned-owl (`io::owx`) | Rust 2024 | 7.1.0 | 2026-12-15 | 25 / 12 | LGPL-3.0 | yes | 1.88; active; the only complete OWL/XML implementation in Rust found |
| ontocore-owl / ontoindex-owl / strixonomy-owl (`load_owx_text`) | Rust | 0.26.2 / 0.8.0 / 0.28.1 | 2026-07-17 / 2026-06-26 / 2026-08-06 | 25 / 5 / 3 | MIT OR Apache-2.0 (+ LGPL horned-owl) | no | wrappers: OWL/XML read goes through horned-owl (`ontocore-owl/src/load.rs:96`); `ontocore-parser/src/rdf.rs:192` refuses OWL/XML itself |
| horned-oml | Rust | 0.2.0 | 2026-12-08 | 4 / 4 | LGPL-3.0 | no | OML (Ontological Modeling Language) -> OWL reader, not OWL/XML |
| Other | | | | | | | none found (crates.io queries "owl xml", "owx", "owl2"); `owlish`, `athene-owlapi` have no OWL/XML I/O |


#### Features

| Implementation | Async API | Streaming model | Bounded memory | Read/Write; spec | Prefix / base | Lenient vs strict | Error positions | `Send` futures | no_std / WASM |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **ours** | Tokio only | back-pressured async pull; one `OntologyEvent` per `next_event().await`; Interrupted/Failed states | input-byte, XML-event, import-text, class-operand, property-chain limits; writer event limits | R+W; OWL 2 XML Serialization (subset); round-trips pinned W3C Primer example | `xml:base` inheritance; prefix table (`PrefixDeclarationError`); abbreviated IRIs; NCName-safe anon-individual scheme | strict; `Error::Failed` afterwards | quick-xml error only (no own position) | n.s. | no (Tokio) |
| horned-owl owx | none (sync `BufRead`) | iterator `read_to_stream`, `write_stream` (since 4.0.0: "OWL/XML gains both"); whole `read`/`write` too | none stated (quick-xml); in-memory ontology unless streaming | R+W; full OWL 2 + SWRL; optional `encoding` feature for non-UTF-8 | `xml:base` relative IRIs (v7.0.0), CURIEs, prefix elements as `StreamComponent::Prefix` | `lax` consulted (v7.1.0 lax OWL/XML) | byte position / span via `Location` | n.s. (`Rc` default) | none |


### Compliance, measured (`tests/competitors`, same pinned W3C fixtures for every row)

<!-- compliance:owlxml -->
| Implementation | Version | OWL/XML = reference | OWL/XML writer round trip | OWL/XML parse (written documents) |
| --- | --- | --- | --- | --- |
| **owl-xml-codec** (ours) | 0.0.8 | 75 / 77 | 348 / 348 | n/a |
| horned-owl | 7.1.0 | 50 / 57 | 485 / 485 | 77 / 77 |
<!-- /compliance:owlxml -->

#### Evidence

- ours: `owl-xml-codec-0.0.7/README.md` (reader/writer description, limits, scope rules, Primer round trip, benchmark table); `src/lib.rs:105-125` (`Error`).
- horned-owl: `README.md` (features `encoding`, streaming), `releases.md` v4.0.0 (OWL/XML `read_to_stream`/`write_stream`), v7.0.0 (xml:base, CDATA fixes, CURIEs), v7.1.0 (lax OWL/XML); `src/io/owx/reader.rs:236,247`; `src/io/owx/writer.rs:29,56`; `src/error.rs:7-60`.
- wrappers: `ontocore-owl-0.26.2/src/load.rs:91-136`, `ontocore-parser-0.26.2/src/rdf.rs:192`.


#### Corrections to the 2026-12-17 survey

- Our crate 0.0.7 (not 0.0.3). The survey's horned-owl row ("OWL/XML") is right; horned-owl's OWL/XML reader has streamed since 4.0.0.
- No other Rust OWL/XML codec exists; the field is horned-owl only (plus wrappers).


### Non-Rust baselines (not run here)

#### Identity

| Impl | Lang | Latest | Released | Licence | In competitor-watch | Status |
|---|---|---|---|---|---|---|
| OWLAPI 5 | Java | 5.5.1 | 2024-09-07 (tag owlapi-parent-5.5.1; Maven Central) | LGPL-3.0 or Apache-2.0 (LICENSE.html + LICENSE-2.0.txt in repo root) | no | maintained (default branch version5 pushed 2026-11-28); reference implementation |
| py-horned-owl | Python (PyO3 over Rust horned-owl) | 3.0.0 | 2026-12-06 | LGPL-3.0-or-later | no | active (main pushed 2026-12-08) |
| ROBOT | Java (OWLAPI CLI) | 1.9.11 | 2026-10-01 | BSD-3-Clause | no | active |
| ontapi (owlcs) | Java (OWLAPI impl over Jena) | 4.2.2 (Maven; Maven 4.1.1 earlier) | 2026-09-09 | ? | no | active |
| Owlready2 | Python (+ Java HermiT) | 0.51 | 2026-06-22 | LGPL-3.0-or-later | no | active |
| owlapy (dice-group) | Python | 1.7.0 | 2026-11-26 | ? (PyPI none; repo MIT) | no | active |
| funowl | Python | 0.2.3 | 2023-08-08 | CC0-1.0 | no | NOT SUPPORTED: README says migrate to py-horned-owl |


#### Features

| Impl | Async | Streaming | Bounded memory | R/W; coverage | Prefix/base | Recovery | Typed errors | Send | WASM |
|---|---|---|---|---|---|---|---|---|---|
| OWLAPI | no | SAX handlers (`parsers/.../owlxml`) building OWLOntology | unbounded (in-memory ontology) | R+W OWL/XML (README line 17); changelog "OWL/XML should reject XML files that are not valid OWL/XML #657" | xml:base, `Prefix` | strict | SAXParseException/OWLParserException with line/col (?) | n/a | no |
| py-horned-owl | no | whole ontology | unbounded | R+W `owx` | prefix map | strict | Python exception | n/a | no |
| ROBOT | CLI | via OWLAPI | unbounded | R+W `--format owx` | - | OWLAPI | OWLAPI | n/a | no |
| Owlready2 | no | own SAX parser | unbounded | R OWL/XML (?); W RDF/XML, N-Triples only (?) | - | ? | ? | n/a | no |


#### Published reports

no published report for any of the above (see functional.md). OWLAPI changelog records fixes such as #415 "OWL/XML format does not support SWRL variable IRIs" and #303-style `langString` handling (README changelog lines 303,336,415) but gives no pass/total.


#### Evidence

OWLAPI README lines 17-19, 303, 336, 415; dir `parsers/src/main/java/org/semanticweb/owlapi/owlxml`; py-horned-owl README usage table.
`?` unverified.


## OWL Manchester Syntax

Our codec: `owl-manchester-codec` (first row of every table).

### Rust implementations

#### Identity

| Implementation | Lang | Latest | Released | Versions (all / 2025-26) | Licence | In our competitor-watch | MSRV / maintenance |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **owl-manchester-codec (ours)** | Rust 2024 | 0.0.5 | 2026-12-17 | 5 / 5 (survey: 0.0.3) | Apache-2.0 | n/a | 1.99.1; active; class-expression/data-range editor-field parser+renderer plus streaming ontology reader/writer |
| horned-owl (`io::omn`) | Rust 2024 | 7.1.0 | 2026-12-15 | 25 / 12 | LGPL-3.0 | yes | 1.88; active. **Manchester first appeared in 2.0.0 (2026-07-17)** (releases.md "Manchester Syntax is now supported"); pest reader then, hand-written nom reader + streaming reader + streaming writer since 6.0.0 (2026-11-24); not in 1.x (verified: 1.4.0/1.0.0 `src/io` has only ofn/owx/rdf) |
| horned-pest (`omn`) | Rust | 0.2.0 | 2026-12-08 | 2 / 2 | LGPL-3.0 | yes | 1.88; deprecated (crate description), reference implementation for differential tests |
| tree-sitter-owl-ms | Rust binding + C grammar | 1.5.1 | 2026-12-11 | 22 / 20 | Apache-2.0 | yes | active; grammar.js (748 lines) follows the Manchester spec's whitespace rules; syntax tree only |
| owl-ms-language-server | Rust (tower-lsp) | 1.5.1 | 2026-12-11 | 18 / 15 | Apache-2.0 | no | LSP server using the tree-sitter grammar + horned-owl; active (repo pushed 2026-12-14); an editor tool, not a codec |
| ontocore-owl (`manchester.rs`) | Rust | 0.26.2 | 2026-07-17 | 25 / 25 | MIT OR Apache-2.0 (links LGPL horned-owl) | no | parse/render of one class expression or data range (`parse_class_expression`, `parse_data_range`, `class_expression_to_manchester`, `data_range_to_manchester`), with diagnostics `{message, offset, length}`; no frames. Same code in ontoindex-owl 0.8.0, strixonomy-owl 0.28.1 |
| horned-macro (`omn!`) | Rust | 7.1.0 | 2026-12-15 | 6 / 6 | LGPL-3.0 | no | compile-time checked Manchester literals |
| Other | | | | | | | none found; owlish/athene have no Manchester |


#### Features

| Implementation | Async API | Streaming model | Bounded memory | Read/Write; spec | Prefix / base | Lenient vs strict | Error positions | `Send` futures | no_std / WASM |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **ours** | Tokio `AsyncRead` for `ManchesterReader` and `AsyncWrite` for `ManchesterWriter`; field parse/render are sync pure functions | async pull one event per call; frames stream one axiom per clause operand; `DisjointUnionOf`/`EquivalentClasses` lists buffered per axiom | source/IRI byte limits, nesting (64), axiom operand budget, token and prefix storage bounds, render `output_bytes` | R+W; 2012 Manchester NOTE: descriptions, data ranges, frames (class, object/data/annotation property, individual, datatype), facts, annotations, SubPropertyChain, HasKey; "supported subset" | `iri-namespace` prefix map, default prefix for bare names, predefined OWL prefixes protected; resolver confirms entity roles | strict | **byte offset** (`Syntax{expected, offset}`, `document/error.rs`) | resolver closure `+ Send` (`document.rs:60,112`); futures n.s. | no (Tokio) |
| horned-owl omn | none (sync `BufRead`/`Write`) | pull iterator reader (`read_to_stream`, omn/reader/stream.rs:587) since 6.0.0; streaming writer (`write_stream`, `write_stream_chunked`) | nesting limit 128 (v7.0.0); chunked writer; no byte limits; in-memory ontology for `read` | R+W; full ontology document; own harness `tests/manchester_conformance.rs` ("OWL 2 Manchester Syntax §2.5") | `PrefixMapping`, predefined prefixes known (v7.0.0), longest-prefix on write | `lax` consulted since 7.1.0 | line/col/excerpt (nom) | n.s. | none |
| horned-pest omn | none | load-whole-document | none | R only | PrefixMapping | strict | pest line/col | n.s. | n.s. |
| tree-sitter-owl-ms | none | incremental CST parse | n.s. | R (CST), error-tolerant | n/a | error-tolerant by design | ranges | n/a | C parser (n.s. wasm) |


### Compliance, measured (`tests/competitors`, same pinned W3C fixtures for every row)

<!-- compliance:manchester -->
| Implementation | Version | Manchester = reference | Manchester writer round trip | Manchester parse (written documents) |
| --- | --- | --- | --- | --- |
| **owl-manchester-codec** (ours) | 0.0.6 | 74 / 77 | 341 / 348 | n/a |
| horned-owl | 7.1.0 | 6 / 57 | 259 / 485 | 76 / 76 |
| horned-pest | 0.2.0 | - | n/a | 76 / 76 |
| tree-sitter-owl-ms | 1.5.1 | n/a | n/a | 76 / 76 |
<!-- /compliance:manchester -->

#### Evidence

- ours: `owl-manchester-codec-0.0.5/README.md` ("Streaming ontology documents", limits, expression parser), `src/document/error.rs:7-15` (offset), `src/document.rs:60,73,112`, `src/parse_error.rs`, `src/writer/sink.rs:34`.
- horned-owl: `releases.md` v2.0.0 (Manchester added), v4.0.0 (Manchester/OBO: no stream interface yet), v6.0.0 (nom readers; streaming readers; Manchester and OBO streaming writers), v7.0.0, v7.1.0; `src/io/omn/reader/mod.rs:33`, `src/io/omn/reader/stream.rs:587`, `src/io/omn/writer/mod.rs:138-146`; old versions `1.0.0`/`1.4.0` source trees (no `omn`), `2.0.0` (has `omn`); `tests/manchester_conformance.rs:1-3`.
- horned-pest: README. tree-sitter-owl-ms: `grammar.js:1-10`, `tree-sitter.json`; owl-ms-language-server `Cargo.toml:147` (grammar dep), `src/manchester.rs`.
- ontocore-owl: `src/manchester.rs:1-67,434,718`.


#### Corrections to the 2026-12-17 survey

- horned-owl Manchester support: first release **2.0.0** (2026-07-17), streaming reader+writer in **6.0.0**; the survey's "added in 6.x/7.x ?" is wrong on the start (6.0.0 added the hand-written/streaming readers and the Manchester streaming writer).
- Our crate is 0.0.5 (not 0.0.3).
- `tree-sitter-owl-ms` is a syntax-tree grammar for an LSP, it does not build OWL axioms.


### Non-Rust baselines (not run here)

#### Identity

| Impl | Lang | Latest | Released | Licence | In competitor-watch | Status |
|---|---|---|---|---|---|---|
| OWLAPI 5 | Java | 5.5.1 | 2024-09-07 (tag owlapi-parent-5.5.1; Maven Central) | LGPL-3.0 or Apache-2.0 (LICENSE.html + LICENSE-2.0.txt in repo root) | no | maintained (default branch version5 pushed 2026-11-28); reference implementation |
| py-horned-owl | Python (PyO3 over Rust horned-owl) | 3.0.0 | 2026-12-06 | LGPL-3.0-or-later | no | active (main pushed 2026-12-08) |
| ROBOT | Java (OWLAPI CLI) | 1.9.11 | 2026-10-01 | BSD-3-Clause | no | active |
| ontapi (owlcs) | Java (OWLAPI impl over Jena) | 4.2.2 (Maven; Maven 4.1.1 earlier) | 2026-09-09 | ? | no | active |
| Owlready2 | Python (+ Java HermiT) | 0.51 | 2026-06-22 | LGPL-3.0-or-later | no | active |
| owlapy (dice-group) | Python | 1.7.0 | 2026-11-26 | ? (PyPI none; repo MIT) | no | active |
| funowl | Python | 0.2.3 | 2023-08-08 | CC0-1.0 | no | NOT SUPPORTED: README says migrate to py-horned-owl |
| Protege | Java (OWLAPI based) | - | - | BSD-2-Clause (?) | no | editor, uses OWLAPI Manchester parser |


#### Features

| Impl | Async | Streaming | Bounded memory | R/W; coverage | Prefix/base | Recovery | Typed errors | Send | WASM |
|---|---|---|---|---|---|---|---|---|---|
| OWLAPI | no | `ManchesterOWLSyntaxParserImpl` + frames parser (`parsers/.../manchestersyntax/parser`); whole ontology | unbounded | R+W frames/ontology + class expressions (README line 17; changelog line 55 "MS syntax includes all features from OWL2 DL"; bug fixes lines 78,79,213,217,426) | `Prefix:`, `Ontology:` IRI, abbreviated IRI | strict | `ParserException` with line/col + expected tokens (?) | n/a | no |
| py-horned-owl | no | whole ontology | unbounded | R+W `omn` (README table) | prefix map | strict | Python exception | n/a | no |
| ROBOT | CLI | via OWLAPI | unbounded | R+W `--format omn` | - | - | OWLAPI | n/a | no |
| owlapy | no | own Manchester parser/renderer (?) | unbounded | class-expression Manchester parse/render (?) | - | ? | ? | n/a | pure Python |
| ontapi | no | OWLAPI parser | unbounded | via OWLAPI | - | - | - | n/a | no |


#### Published reports

no published report for any of the above (see functional.md). OWL 2 Manchester syntax has no dedicated W3C test-suite report.


#### Evidence

OWLAPI README lines 17,55,78,79,213,217,426; `parsers/src/main/java/org/semanticweb/owlapi/manchestersyntax`; py-horned-owl README table.
`?` unverified.


## OWL 2 <-> RDF mapping

Our codec: `owl-rdf-mapping` (first row of every table).

### Rust implementations

#### Identity

| Implementation | Lang | Latest | Released | Versions (all / 2025-26) | Licence | In our competitor-watch | MSRV / maintenance |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **owl-rdf-mapping (ours)** | Rust 2024 | 0.0.22 | 2026-12-17 | 22 / 22 (survey: 0.0.20) | Apache-2.0 | n/a | 1.99.1; active; README: "a supported mapping slice, not a complete implementation of the Recommendation or an OWL conformance claim" |
| horned-owl (`io::rdf`) | Rust 2024 | 7.1.0 | 2026-12-15 | 25 / 12 | LGPL-3.0 | yes (+ horned-pretty-rdf, oxrdfio dev-deps) | 1.88; active; RDF reader + writer for the full OWL 2 + SWRL model |
| horned-pretty-rdf | Rust | 2.0.4 | 2026-12-15 | 5 / 5 | LGPL-3.0 | yes | RDF/XML pretty formatter used by horned-owl's RDF writer (`io/rdf/writer.rs`: `horned_pretty_rdf::{PrettyRdfXmlFormatter,...}`); supersedes `pretty_rdf` 0.14.0 (2026-07-12, 93k downloads, "superseded") |
| owlish | Rust 2021 | 0.28.0 | 2023-07-05 | 61 / 0 | MIT OR Apache-2.0 | no | dormant since 2023-07-12; Turtle -> OWL via `harriet` (`Ontology::parse(ttl, options)`, `parser/mod.rs:51`) and `ToTtl` writer (`serializer.rs`); `static mut` debug global (`parser/mod.rs:30`); wasm-bindgen API |
| fastobo-owl | Rust | 0.3.3 | 2025-07-02 | 9 / 4 | MIT | no | OBO 1.4 -> OWL mapping (a different mapping, not OWL<->RDF); depends on horned-owl 1.0.0; repo pushed 2026-09-21 |
| horned-oml | Rust | 0.2.0 | 2026-12-08 | 4 / 4 | LGPL-3.0 | no | OML -> OWL reader |
| ontocore-owl / ontoindex-owl / strixonomy-owl | Rust | 0.26.2 / 0.8.0 / 0.28.1 | 2026-07..08 | 25 / 5 / 3 | MIT OR Apache-2.0 | no | glue: Oxigraph quads -> RDF/XML -> horned `read` (`load.rs:53`), horned ontology -> RDF writer -> quads (`load.rs:85`); propagate horned `IncompleteParse` |
| ontaria | Rust | 0.9.2 | 2026-11-23 | 12 / 12 | MIT | no | parses RDFS/OWL as RDF (oxigraph crates) for query/validate/diff; no axiom-level structural mapping |
| Reasoner-side only | | | | | | | `purrdf-entail` (OWL 2 RL/D materialisation over RDF), `reasonable`/`pyreasonable`/`growl` (RL over RDF triples): consume the RDF graph, do not map to the structural model |


#### Features

| Implementation | Async API | Streaming model | Bounded memory / spill | Direction; spec | Prefix / base | Lenient vs strict | Error positions | `Send` futures | no_std / WASM |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **ours** | async traits `TripleSink`, `RdfRead`, `TripleCursor`, `DeclarationLookup`; futures-core/util + Tokio | forward: axiom -> triples pushed into an async sink with back-pressure (`emit_axiom`); header via `HeaderItems` stream; reverse: pull `roots(graph)` stream, one axiom per root, never collects; per-item budgets | `Limits` (triples, nodes, depth, term bytes, cumulative bytes, graph queries); `CancellationToken`; cache/pack/index run files governed by process-wide `sort_governor` (in memory or spilled) | both; OWL 2 Mapping to RDF Graphs 2nd ed. Table 1, 2.2, 2.3.1 "selected slice" (declarations, class expressions incl. cardinalities, data ranges, property axioms/chains, HasKey, class/property assertions, annotations/Axiom reification, disjoint unions, n-ary disjointness); not complete | caller-selected graph; no prefix concerns (triples) | strict: refusals typed (`MappingError`), budget exhaustion returns error, never truncated | typed errors; no source positions (graph input) | **yes, declared**: "Every asynchronous trait ... declares `Send` futures" (README "Send futures") | no (Tokio) |
| horned-owl rdf | none (sync) | reader: whole graph first (`oxrdfio`), then reads axioms; releases.md v4.0.0: RDF reader "needs the whole document before any axiom"; writer `write_stream` exists | none stated; v7.0.0 "takes less memory" | both; OWL 2 + SWRL + OWL 1 constructs (v3.0.0); written to any `oxrdfio::RdfFormat`; reports `IncompleteParse` | `PrefixMapping`; RDF/XML pretty writer | `lax` (default for writer) vs strict reader/writer (writer `RDFWriterConfiguration.lax`, reader `ParserConfiguration.lax`) | RDF-level errors via oxrdfio; `Location` n.s. for graph errors | `Rc` types default; `ArcStr` available | none |
| owlish | none | whole-document (Turtle string) | none | R (Turtle -> OWL) + W (`ttl()`); OWL 2 subset | prefixes from document | `ParserOptions` | `Error` enum, positions n.s. | n.s. | wasm (wasm-bindgen) |


### Compliance, measured (`tests/competitors`, same pinned W3C fixtures for every row)

<!-- compliance:mapping -->
| Implementation | Version | RDF/XML read | RDF/XML writer round trip |
| --- | --- | --- | --- |
| **owl-rdf-mapping** (ours) | 0.0.23 | 486 / 486 | 507 / 507 |
| horned-owl | 7.1.0 | 464 / 486 | 479 / 485 |
<!-- /compliance:mapping -->

#### Evidence

- ours: `owl-rdf-mapping-0.0.22/README.md` ("Supported mapping", "Send futures" :152, "Resource and cancellation contract" :296-330, `sort_governor` :382, "Evidence and boundaries"), `src/bounded.rs:108,118,172` (`TripleCursor: Send`, `RdfRead: Sync`, `TripleSink: Send`).
- horned-owl: `releases.md` v3.0.0 (RDF writer lax/strict; OWL 1 constructs), v4.0.0 (RDF reader needs whole document; `write_stream`), v5.0.0 / v7.0.0 (reader improvements), v7.1.0; `src/io/rdf/writer.rs:1-60,99-143,2190`; `src/io/rdf/reader.rs:4198-4231` (`IncompleteParse`), `:4329` (`read`); `Cargo.toml` (`oxrdfio`, `horned-pretty-rdf`).
- ontocore-owl: `load.rs:53-95`. owlish: `src/parser/mod.rs:30,51`, `src/serializer.rs`, `src/api/wasm.rs:33`. fastobo-owl: `Cargo.toml` (`horned-owl 1.0.0`), README.


#### Corrections to the 2026-12-17 survey

- Our crate is 0.0.22 (survey: 0.0.20).
- The survey lists only horned-owl; horned-owl's RDF reader materialises the whole graph (verified `releases.md` v4.0.0) and its writer sits on `horned-pretty-rdf` + `oxrdfio`. owlish (dormant) is a second Turtle<->OWL mapper that the survey missed; `fastobo-owl` is an OBO mapping, not OWL<->RDF.


### Non-Rust baselines (not run here)

#### Identity

| Impl | Lang | Latest | Released | Licence | In competitor-watch | Status |
|---|---|---|---|---|---|---|
| OWLAPI 5 | Java | 5.5.1 | 2024-09-07 (tag owlapi-parent-5.5.1; Maven Central) | LGPL-3.0 or Apache-2.0 (LICENSE.html + LICENSE-2.0.txt in repo root) | no | maintained (default branch version5 pushed 2026-11-28); reference implementation |
| py-horned-owl | Python (PyO3 over Rust horned-owl) | 3.0.0 | 2026-12-06 | LGPL-3.0-or-later | no | active (main pushed 2026-12-08) |
| ROBOT | Java (OWLAPI CLI) | 1.9.11 | 2026-10-01 | BSD-3-Clause | no | active |
| ontapi (owlcs) | Java (OWLAPI impl over Jena) | 4.2.2 (Maven; Maven 4.1.1 earlier) | 2026-09-09 | ? | no | active |
| Owlready2 | Python (+ Java HermiT) | 0.51 | 2026-06-22 | LGPL-3.0-or-later | no | active |
| owlapy (dice-group) | Python | 1.7.0 | 2026-11-26 | ? (PyPI none; repo MIT) | no | active |
| funowl | Python | 0.2.3 | 2023-08-08 | CC0-1.0 | no | NOT SUPPORTED: README says migrate to py-horned-owl |
| Apache Jena OntModel (OWL language profiles, not a full mapping) | Java | 6.4.0 | 2026-12-12 | Apache-2.0 | no | active; not an OWL 2 structural mapper (?) |
| OWL-RL (owlrl) | Python | 7.6.2 | 2026-07-08 | W3C-20150513 | no | active; reasoner over RDF, not a mapper |


#### Features

| Impl | Async | Streaming | Bounded memory | Mapping coverage | Prefix/base | Recovery | Typed errors | Send | WASM |
|---|---|---|---|---|---|---|---|---|---|
| OWLAPI | no | RDF parse into triple store then `OWLRDFConsumer` translates (`parsers/.../rdf`, `rdfxml`, `turtle`); writer `RDFRendererBase` | unbounded (all triples buffered for translation) | R+W RDF/XML, Turtle (+ via Rio N-Triples, JSON-LD etc.; README lines 17-19); OWL 2 DL incl. punning, annotations on axioms, SWRL; anonymous individuals handled; non-DL RDF reported as profile violations/"unparsed triples" (?) | namespaces on write, base | lenient: strict-parsing config option, collects unparsed triples (?) | `OWLRDFXMLParserException` positions (?) | n/a | no |
| py-horned-owl | no | via horned-owl RDF reader (oxrdfio); whole graph | unbounded | R+W RDF/XML (`rdf`), Turtle/N-Triples by extension (README) | prefix map | strict | Python exception | n/a | no |
| ROBOT | CLI | OWLAPI | unbounded | R+W Turtle, RDF/XML, JSON-LD via OWLAPI/Rio | - | - | OWLAPI | n/a | no |
| Owlready2 | no | own RDF quadstore (SQLite) + loader | quadstore on disk (spills to SQLite) | R RDF/XML, N-Triples; W RDF/XML, N-Triples (?) ; DL profile not checked | - | ? | ? | n/a | no |
| funowl | no | emits RDF via rdflib | unbounded | W RDF (README goal 3) | - | - | - | n/a | no |


#### Published reports

no published report (W3C OWL 2 RDF-mapping test cases ship in the OWL 2 test-case repo; per-implementation results not retrievable, see functional.md).


#### Evidence

OWLAPI README lines 17-19; dirs `parsers/src/main/java/org/semanticweb/owlapi/rdf`, `rdf/rdfxml`, `rdf/turtle`, `RDFRendererBase.java`; py-horned-owl README usage table; funowl README lines 17-19; PyPI owlrl 7.6.2 2026-07-08; Owlready2 PyPI summary ("optimized RDF quadstore").
`?` unverified.


## OWL 2 profile validation

Our codec: `owl-profile-validator` (first row of every table).

### Rust implementations

#### Identity

| Implementation | Lang | Latest | Released | Versions (all / 2025-26) | Licence | Role | MSRV / maintenance |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **owl-profile-validator (ours)** | Rust 2024 | 0.0.14 (audited 0.0.13) | 2026-12-18 | 14 / 14 (survey: 0.0.9) | Apache-2.0 | validator: OWL 2 DL global restrictions + EL/QL/RL | 1.99.1; active |
| horned-profile | Rust 2024 | 7.1.0 | 2026-12-15 | 6 / 6 | LGPL-3.0 | validator for DL, EL, QL, RL over a horned-owl ontology (`check`, `conformant_profiles`); CLI `horned profile` in horned-bin | active, released in lockstep with horned-owl (added 3.0.0, "rejects more ontologies" in 7.0.0); crate docs flag "genuine unverified-recall caveats" for `ql`/`rl` (`src/lib.rs:1-7`) |
| ontologos-profile | Rust 2024 | 1.1.4 | 2026-07-13 | 17 / 17 | MIT OR Apache-2.0 | detector: most specific profile EL/RL/QL/DL from a construct set + diagnostics | 1.88; repo eddiethedean/ontologos last pushed 2026-07-28 |
| ontomark-reason (over whelk-el) | Rust | 0.1.2 | 2026-10-12 | n/a | MIT OR Apache-2.0 | EL-only conservative profile check with named refusals (README); portable/wasm | active (ontomark repo pushed 2026-12-04) |
| whelk-el | Rust | 0.1.1 | 2026-10-11 | n/a | MIT OR Apache-2.0 | EL reasoner "derived from Whelk and whelk-rs" (replaces the survey's `whelk`); README: not a complete EL implementation, use ontomark-reason for the profile check | |
| snomed-classify | Rust | 0.62.0 | 2026-12-16 | n/a | multi | EL classifier for SNOMED axioms; no general validator | |
| rustdl / owl-dl-reasoner / owl-dl-core | Rust 2024 | 0.7.0 | 2026-12-17 | 23-28 | Apache-2.0 OR MIT | SROIQ reasoner on horned-owl; `flag_out_of_profile_uses` (owl-dl-core `nonsimple.rs:1457`) is a reasoner-internal helper, not a profile validator | active |
| howl-reasoner (bindings), growl (bindings), reasonable / pyreasonable | Rust | 0.8.3 / 0.10.2 / 0.5.0-a2 | 2026-12 / 2026-11 / 2026-11 | | Apache-2.0 / Apache-2.0 / BSD-3-Clause | EL++/SRIQ, RL reasoners; no standalone profile conformance reporter found | |
| horned-structural | Rust | 0.1.0 | 2026-12-15 | 1 | LGPL-3.0 | "sound but far from complete" hierarchy reasoner; counts ignored axioms; not a validator | |
| Not Rust (from survey, unchanged; outside this survey's scope) | | | | | | OWLAPI `OWL2*Profile`, ELK, stain/profilechecker | |


#### Features

| Implementation | Async API | Streaming model | Bounded memory | Profiles covered; spec | Diagnostics | Lenient vs strict | Positions | `Send` | no_std / WASM |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **ours** | async check functions + async stream-driven global rules (`ClosureCheck`, `futures-core`) | global checks pull the imports closure one axiom at a time from an async stream; per-name state, not axioms | work budget per global check; state per name, not per axiom | OWL 2 DL syntax restrictions (§§2.4, 3.1, 5.1-5.8, 9.5, 11.1, 11.2) + Profiles §2.2 EL, §3.2 QL, §4.2 RL; known abstention: QL irreflexivity (README) | typed diagnostics borrowing the offending axiom part; owned diagnostic naming axiom stream position for global rules; per-spec-clause test mapping table (README "Specification audit") | n/a (checker) | axiom index in stream, not text offsets | `Send + Sync` bounds on `ClosureCheck` impls (`src/annotation_declarations.rs:65`) | no (async runtime-agnostic: futures-core only) |
| horned-profile | none (sync) | none: needs a complete in-memory `Ontology` | none | DL (declaration/punning, regularity, simple roles, datatypes), EL, QL, RL; 20+ `Violation` variants, some "currently unconstructed" | `ProfileReport { violations }` with offending `AnnotatedComponent` | n/a | axiom values only | n.s. (`Rc` default) | none |
| ontologos-profile | none | none (in-memory `ontologos_core::Ontology`) | n.s. | classifies to **one** of EL/RL/QL/DL from mapped TBox constructs; any `Datatype` construct -> DL (`detect.rs:50-52`); not the spec's grammar-by-position checks | `ProfileDiagnostic{construct, message}` (no axiom id) | n/a | none | n.s. | n.s. |
| ontomark-reason | none | none | none | EL only | refusals name construct + axiom | n/a | n/a | n.s. | wasm32-unknown-unknown (README) |


### Compliance, measured (`tests/competitors`, same pinned W3C fixtures for every row)

<!-- compliance:profile -->
| Implementation | Version | DL verdict | EL verdict | QL verdict | RL verdict |
| --- | --- | --- | --- | --- | --- |
| **owl-profile-validator** (ours) | 0.0.19 | 346 / 355 | 346 / 355 | 349 / 355 | 347 / 355 |
| horned-profile | 7.1.0 | 285 / 355 | 292 / 355 | 299 / 355 | 287 / 355 |
<!-- /compliance:profile -->

#### Evidence

- ours: `owl-profile-validator-0.0.13/README.md` ("In one paragraph", "Specification audit" table, "Known abstention"), `src/scan.rs:81` (`ClosureCheck`), `src/annotation_declarations.rs:65`; crates.io API (0.0.14 published 2026-12-18; sources read at 0.0.13).
- horned-profile: `horned-profile-7.1.0/README.md`, `src/lib.rs:1-67,95-240`; `releases.md` v3.0.0, v7.0.0 ("rejects more ontologies"); horned-bin `Cargo.toml:77` (`horned-profile` bin).
- ontologos-profile: `src/lib.rs:56-95`, `src/detect.rs:15-80`, `src/rules/{el,ql,rl,dl}.rs`.
- ontomark-reason: `README.md:1-30`; whelk-el `README.md:14-30`; rustdl `README.md`; horned-structural `README.md`.
- crates.io queries: "owl profile", "owl 2 el", "owl 2 rl", "owl 2 ql" returned no other validator.


#### Corrections to the 2026-12-17 survey

- `whelk` (0.2.0) is a Unix shell; the real Rust OWL EL reasoner is `whelk-el` 0.1.1 (2026-10-11), derived from Scala Whelk and `whelk-rs`.
- `horned-profile` 7.1.0 is indeed an EL/QL/RL/DL checker (the survey's "(?)" for horned-bin profile tooling resolves to `horned-profile` + `horned profile` CLI).
- New ones: `ontologos-profile` (construct-set detector, coarse), `ontomark-reason` (EL refusal-reporting check). `rustdl`/`owl-dl-*` are reasoners, not validators. `ontocore-*`/`ontoindex-*`/`strixonomy-*` parsers contain no profile logic (they wrap oxigraph + fastobo).
- Our crate is 0.0.13/0.0.14, not 0.0.9.


### Non-Rust baselines (not run here)

#### Identity

| Impl | Lang | Latest | Released | Licence | In competitor-watch | Status |
|---|---|---|---|---|---|---|
| OWLAPI profiles (`org.semanticweb.owlapi.profiles`) | Java | 5.5.1 | 2024-09-07 | LGPL-3.0 or Apache-2.0 | no (our owl-profile-validator has NO competitor-watch workflow) | maintained |
| ROBOT `validate-profile` | Java | 1.9.11 | 2026-10-01 | BSD-3-Clause | no | active |
| ELK reasoner | Java | 0.6.0 | 2024-05-24/25 | Apache-2.0 | no | slow (repo pushed 2026-06-13) |
| HermiT | Java | 1.4.5.519 (Maven org.semanticweb.hermit) | 2020-02-18 | LGPL-3.0+ (source header) | no | Maven dormant; fork ignazio1977/hermit-reasoner pushed 2026-11-01 |
| Openllet (Pellet fork) | Java | 2.6.5 | 2019-09-27 | ? (repo NOASSERTION) | no | dormant (repo pushed 2025-08-04) |
| Pellet (Stardog) | Java | - | - | AGPL / commercial | no | dormant (pushed 2017-01-05) |
| Owlready2 | Python | 0.51 | 2026-06-22 | LGPL-3.0+ | no | active; no profile checker stated |
| horned-profile (Rust) | Rust | 7.1.0 | see Rust survey | ? | no | covered by Rust agents |


#### Features

| Impl | Async | Streaming | Bounded memory | Coverage | Prefix/base | Recovery | Typed errors | Send | WASM |
|---|---|---|---|---|---|---|---|---|---|
| OWLAPI profiles | no | walks whole in-memory ontology (`OWLOntologyProfileWalker`) | unbounded | `OWL2Profile`, `OWL2DLProfile`, `OWL2ELProfile`, `OWL2QLProfile`, `OWL2RLProfile`, `Profiles` enum incl. OWL2_FULL (changelog lines 239,355,446 "Fix OWL 2 Full Profile") | n/a | reports ALL violations (`OWLProfileReport`) not fail-fast | typed `OWLProfileViolation` classes (`profiles/violations/`) with axiom/entity, no source position | n/a | no |
| ROBOT validate-profile | CLI | OWLAPI | unbounded | EL, DL, RL, QL, Full; report file (robot.obolibrary.org/validate-profile) | - | full report | text report | n/a | no |
| ELK | no | EL reasoner; loads axioms via OWLAPI/own loader | unbounded | OWL 2 EL reasoning (README line 6); silently ignores non-EL axioms with warnings (?) - not a validator | - | ignore + warn (?) | - | n/a | no |
| HermiT | no | - | unbounded | "conformant OWL 2 DL reasoner" (README line 1); rejects non-DL input (?) | - | - | - | n/a | no |


#### Published reports

| Impl | Result |
|---|---|
| all | no published report; EL/QL/RL profile test cases are in the OWL 2 test-case repo (https://www.w3.org/TR/owl2-conformance/), per-tool results not retrievable (see functional.md). OWLAPI `contract/` tests exist but publish no pass count. |


#### Evidence

https://github.com/owlcs/owlapi tree `api/src/main/java/org/semanticweb/owlapi/profiles` (OWL2DLProfile, OWL2ELProfile, OWL2QLProfile, OWL2RLProfile, OWL2Profile, Profiles, violations/); http://robot.obolibrary.org/validate-profile ("validate an input ontology against a profile (EL, DL, RL, QL, and Full)"); ELK README lines 1-12; HermiT README line 1 + licence header lines 6-7; Maven metadata: HermiT lastUpdated 20200218, openllet-owlapi lastUpdated 20190927, elk-owlapi 20240524.
`?` unverified.


## Compliance notes (causes seen in the runs)

Per-case ids are in [competitors-failures.tsv](competitors-failures.tsv).

- **N-Triples / N-Quads / Turtle / TriG:** oxttl and sophia_turtle match our
  codecs on RDF 1.1 and 1.2 (oxttl's 1.2 only because other dev-dependencies
  enable `oxttl/rdf-12`; it accepts `ntriples-version-1.nt`). rio_turtle is
  RDF 1.1 + RDF-star only (no directional language tags, no triple terms).
  oxixml-turtle is 1.1-complete but rejects 1.2 constructs with its `rdf-12`
  feature off. nquads-syntax and turtle-syntax are syntax-only (no graph model,
  no RDF 1.2, no TriG). rdf-reader-* wrap oxttl and score the same. rdftk_io
  refuses default-graph N-Quads statements and its Turtle/TriG readers are
  `todo!()` stubs. sophia is run in `Rdf11` mode on the 1.1 suites and `Rdf12` on
  the 1.2 suites; base IRIs are supplied as an `@base` line for crates without a
  base-IRI setting.
- **RDF/XML:** oxrdfxml and sophia_xml (a wrapper) fail only the four
  exclusive-canonical XML literal cases; rio_xml and oxixml-rdfxml have no RDF 1.2;
  rdf-reader-rdfxml has no base-IRI setting (relative IRIs rejected); rdftk_io
  accepts all 40 negatives and panics on 9 cases. Our writer refuses triple terms
  and directional literals (RDF 1.2 round trip 3/29), a known gap.
- **RDFa:** cases are decided by the pinned SPARQL ASK queries. graph-rdfa-processor
  emits unparsable N-Triples (literal subjects, raw newlines), parsed leniently
  line by line; it and rudof_rdfa read HTML text only (XML and inlist columns n/a).
- **JSON-LD fromRdf, our two writers:** the `fromRdf round trip` column is our streaming
  `write_quad` writer, the one comparable with the other rows: 53/54. It fails `t0016`
  because it cannot prove a list cell folds before later quads arrive, so it keeps the
  cell and its `rdf:type rdf:List` statement; the expected document drops them. The
  `indexed writer` column is `write_indexed_dataset` over an exact index with
  `IndexedWriteOptions::fold_list_cell_types`, which folds such cells: 54/54. No
  competitor has a second writer mode, so that column is n/a for them.
- **JSON-LD:** the same document loader (W3C base mapped to the local fixture
  directory, nothing else) is given to every implementation. `json-ld` 0.23
  hangs on about 28 toRdf cases (3 s cap, counted failures); its `fromRdf` path
  (`linked_data::de::from_rdf_quads`, as its CLI calls it) never returns, even on
  the five-quad case `fromRdf/0001` called directly outside the harness: a stack
  sample shows unbounded mutual recursion between `deserialize_object`,
  `deserialize_node_object` and `try_deserialize_list_object`/`is_list_object`
  in `json_ld::algorithms::serialization::object`. The 0/54 is a defect of the
  crate, not of the adapter; no upstream issue exists
  (timothee-haudebourg/json-ld, searched 2026-12-18). `jsonld` 0.30 (the mskvarc
  fork) implements no fromRdf, so its column is n/a. oxjsonld has no `expandContext`, `rdfDirection` or JCS and was run in its
  default (non-streaming) profile only. rdf-reader-jsonld has no base-IRI or
  loader options. The `expand` fixture has no manifest, so no expansion column.
- **OWL syntaxes:** the corpus has Functional (78) and RDF/XML (486) renderings
  only; the OWL/XML and Manchester parse columns therefore use documents our
  writers produce from the Functional ontologies, so our own parse cell there is
  n/a and covered by the writer round trip. horned-owl accepts the 36 Functional
  documents our codec reports as the standard-prefix-redeclaration erratum, so its
  parse is more lenient than the specification; its round trips fail on
  one-operand `ObjectIntersectionOf` collapse and extra `Declaration` axioms; its
  RDF/XML reader rejects the 22 `Rdfbased-sem-eqdis-*` cases with `ValidityError`.
  snomed-owl parses one SNOMED axiom per call and rejects `Declaration`,
  `SameIndividual`, `ClassAssertion` (0/78). horned-profile over-accepts
  (cases labelled outside EL/QL/RL reported inside) and misses several excluded
  features; it is not in any competitor-watch.

## Rust crates we do not benchmark yet: "to add" per codec repo

"Not benchmarked" means absent from that repo's `competitor-watch.yml`. The
compliance harness already runs the marked crates (see the matrices), so a crate
with a measured row can be added to the watch by extending `COMPETITORS` and the
benchmark; crates marked "no adapter" need a harness adapter first.

### rdf-line-codec (N-Triples / N-Quads)

Watched today: oxttl, rio_turtle, sophia_turtle, nquads-syntax (+ oxrdf, rio_api, sophia_api).

| Crate | Why add | Harness |
| --- | --- | --- |
| oxixml-turtle 0.1.3 | positioned as oxttl replacement; async + sync; NT/NQ 1.1 | measured |
| purrdf-rdf 5.1.2 | native NT/NQ 1.2 codec, wasm32 build; sync, whole-dataset | measured |
| rdf-reader-ntriples / rdf-reader-nquads 0.5.0 | async wrappers over oxttl/sophia (little independent signal) | measured |
| rdftk_io 0.3.4 | writer + old reader; low compliance | measured |
| n-quads 0.22.0 | fork of nquads-syntax (already watched) | no adapter |
| ntriples-parser 2.0.0 | lenient parser returning an error list; non-standard licence | no adapter |
| rdf-parsers 0.7.1 | error-repairing, editor-oriented, not a conformant parser | no adapter |
| oxirs-ttl 0.4.1 | OxiRS port of oxttl; dependency `oxirs-core` does not compile against current oxrdf (2026-12-18) | blocked |

### rdf-turtle-codec (Turtle / TriG)

Watched today: oxttl, rio_turtle, sophia_turtle, turtle-syntax (+ oxrdf, rio_api, sophia_api).

| Crate | Why add | Harness |
| --- | --- | --- |
| oxixml-turtle 0.1.3 | oxttl replacement; Turtle/TriG/N3 | measured |
| rdf-reader-turtle / rdf-reader-trig 0.5.0 | async wrappers over oxttl | measured |
| purrdf-rdf 5.1.2 | native Turtle/TriG codec | measured |
| turtle-syntax-next 7.0.1 | maintained fork of the (dormant, 2023) watched turtle-syntax; builds triples (Turtle 1.1 only) | measured |
| rdf-parsers 0.7.1 | error-tolerant parser for editors | no adapter |
| oxirs-ttl 0.4.1 | blocked as above | blocked |
| rdftk_io 0.3.4 | Turtle/TriG readers are `todo!()` stubs: do not add | measured (n/a) |

### rdf-xml-codec

Watched today: oxrdfxml, oxixml-rdfxml, rio_xml, sophia_xml, rdf-reader-rdfxml.

| Crate | Why add | Harness |
| --- | --- | --- |
| purrdf-rdf 5.1.2 | native RDF/XML reader and writer; accepts 38/40 negative cases | measured |
| rdftk_io 0.3.4 | RDF/XML writer; reader scores 57/126 eval and accepts 0/40 negatives: low value | measured |

### rdf-jsonld-codec

Watched today: oxjsonld, json-ld, sophia_jsonld.

| Crate | Why add | Harness |
| --- | --- | --- |
| oxixml-jsonld 0.1.3 | full 1.1 API incl. fromRdf; best measured competitor | measured |
| rdf-reader-jsonld 0.5.0 | async wrapper over oxjsonld | measured |
| jsonld 0.30.1 (+ jsonld-* family, mskvarc fork of json-ld) | experimental fork; toRdf only, no fromRdf | measured |
| ojak-jsonld 0.1.1 | `no_std`, bundled contexts only | no adapter |
| umf-json-ld, ikigai-jsonld, oxilite-jsonld | republished snapshot / wrappers over json-ld: skip | - |

### rdf-rdfa-codec

Watched today: oxixml-rdfa, rudof_rdfa, graph-rdfa-processor. Nothing to add:
`rdfa-wasm` is graph-rdfa-processor's wasm-bindgen wrapper, and no other Rust RDFa
processor exists on crates.io.

### owl-functional-codec

Watched today: horned-owl, horned-pest, snomed-owl, snomed-core.

| Crate | Why add / change | Harness |
| --- | --- | --- |
| tree-sitter-owl-fn 1.5.1 | editor grammar (syntax tree only); accepts all 78 including the standard-prefix-redeclaration erratum | measured (parse only) |
| horned-functional 0.4.0 | dormant since 2022, folded into horned-owl: skip | - |
| (drop) snomed-core | only SCTID types, no parser; snomed-owl accepts the SNOMED subset only and scores 0/78 on the W3C corpus | measured |

### owl-manchester-codec

Watched today: horned-owl, horned-pest, tree-sitter-owl-ms (+ tree-sitter).

| Crate | Why add | Harness |
| --- | --- | --- |
| owl-ms-language-server 1.5.1 | LSP server over the same grammar; not a codec | no adapter |
| horned-macro 7.1.0 | compile-time Manchester/Functional macros | no adapter |

### owl-xml-codec

Watched today: horned-owl. No other Rust OWL/XML codec exists: the ontocore,
ontoindex and strixonomy parsers delegate OWL/XML to horned-owl.

### owl-rdf-mapping

Watched today: horned-owl (dev-dependencies also horned-pretty-rdf, oxrdfio).

| Crate | Why add | Harness |
| --- | --- | --- |
| owlish 0.28.0 | Turtle to OWL and back | skipped: abandoned (last release 2023-07-05, repository last pushed 2023-07-12); it builds, but an unmaintained crate is not a competitor to track |
| horned-pretty-rdf 2.0.4 | RDF/XML pretty writer; already a dev-dependency, not benchmarked | no adapter |

### owl-profile-validator

No `competitor-watch.yml` exists in the repository yet.

| Crate | Why add | Harness |
| --- | --- | --- |
| horned-profile 7.1.0 | the only Rust EL/QL/RL/DL checker; scores DL 285, EL 292, QL 299, RL 287 of 355 vs ours 325/327/327/328 | measured |
| ontologos-profile 1.1.4 | coarse detector (one profile per ontology) | no adapter |
| ontomark-reason 0.1.2 | EL-only check naming each refused construct | no adapter |

## Corrections to the 2026-12-17 survey

- Our own crate versions were stale; `rdf-jsonld-codec` is published.
- `whelk` is a Unix shell, not an OWL reasoner (the EL reasoner is `whelk-el`).
- `horned-profile` is an EL/QL/RL/DL checker, so the Rust profile-validation field is not empty.
- horned-owl Manchester support arrived in 2.0.0, not 6.x/7.x; `horned-pest` is deprecated in favour of horned-owl's readers.
- RDFa: three Rust processors exist (oxixml-rdfa, rudof_rdfa, graph-rdfa-processor); the Rust field is not empty.
- rdftk_io implements no JSON-LD, and its Turtle/TriG readers are stubs.
- sophia is sync only; `sophia_xml` wraps oxrdfxml; `sophia_jsonld` sits on json-ld 0.15.1.
- Maven Central's search index is stale: `maven-metadata.xml` gives Jena 6.4.0 (2026-12-12), Titanium 2.0.0 (2026-12-01), RDF4J 6.1.0.
- Per-format corrections are listed under each Evidence block.
