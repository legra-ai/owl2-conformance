---
title: Turtle and TriG
parent: Comparison with other tools
nav_order: 2
permalink: /competitors/turtle-trig/
---

# Turtle and TriG

Our codec: `rdf-turtle-codec` (first row of every table).

## Rust implementations

### Identity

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

### Features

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

## Compliance, measured

Run by `tests/competitors` on the same pinned W3C fixtures for every row.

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

### Evidence

- Ours: `rdf-turtle-codec-0.0.9/README.md` (limits, 2 KiB read-ahead, 32-level nesting, 1.1/1.2 coverage, W3C table 496 syntax + 346 eval, prefix/base via iri-namespace), `src/read.rs:44-60` (`ReadError`), `src/read/pull.rs:22-65` (`new`, `with_base`, `next_item`, `lend_item`). Send: /tmp/rdfa1/sendcheck/src/main.rs.
- oxttl: `oxttl-0.2.6/src/turtle.rs:56-90,159,194,382,882,915` (`lenient`, `with_base_iri`, `with_prefix`, tokio reader/writer, `prefixes()`), `src/lib.rs:25-28`, `src/toolkit/lexer.rs:121-130`, `src/terse.rs:43,87-112` (error recovery, `VERSION`/rdf-12).
- rio: `rio_turtle-0.8.6/src/turtle.rs:54,114`, `src/lib.rs:78`, README (RDF-star, unmaintained).
- sophia: `sophia_turtle-0.10.0/src/parser/*`, root README line "parsers and serializers for the Turtle-family (for RDF 1.2)".
- turtle-syntax: both READMEs ("RDF 1.1 Turtle parser", locspan code mapping), `src/lexing.rs:236-243` (`Lexer<C: Iterator<Item=Result<DecodedChar,E>>>`).
- oxixml-turtle: README sections "Conformance", "Replaces". oxirs-ttl README (feature table). purrdf: `native_codecs/stream.rs:30-40`.
- Compliance suites are out of scope here; self-reported figures flagged.

## Non-Rust baselines (not run here)

### Identity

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

### Features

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

### Published reports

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
Reports: <https://w3c.github.io/rdf-tests/rdf/rdf11/rdf-turtle/reports/> (W3C doc 10 Jan 2017; implementations from 2017, versions not stated); <https://w3c.github.io/rdf-tests/rdf/rdf11/rdf-trig/reports/> (21 Jun 2015); <https://w3c.github.io/rdf-tests/rdf/rdf12/rdf-turtle/reports/> and .../rdf-trig/reports/ (both 17 Dec 2026). Counts computed by me from the matrices.

### Evidence

Versions/dates: see the [N-Triples and N-Quads](n-triples-n-quads.md) page [1]-[9]; Raptor/Serd READMEs; N3.js README lines 24-25,186,201-222,251,362-367 (async/streaming, strict `format`, baseIRI, 1024 triple-term cap, `version` writer option); ruby-rdf/rdf-turtle README lines 22,39-43; Jena <https://jena.apache.org/documentation/io/rdf-input.html>; RDF4J rdf12.md; Serd README lines 6-30.
`?` = from general knowledge, not source-verified.
