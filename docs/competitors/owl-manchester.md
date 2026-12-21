---
title: OWL Manchester Syntax
parent: Comparison with other tools
nav_order: 8
permalink: /competitors/owl-manchester/
---

# OWL Manchester Syntax

Our codec: `owl-manchester-codec` (first row of every table).

## Rust implementations

### Identity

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

### Features

| Implementation | Async API | Streaming model | Bounded memory | Read/Write; spec | Prefix / base | Lenient vs strict | Error positions | `Send` futures | no_std / WASM |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **ours** | Tokio `AsyncRead` for `ManchesterReader` and `AsyncWrite` for `ManchesterWriter`; field parse/render are sync pure functions | async pull one event per call; frames stream one axiom per clause operand; `DisjointUnionOf`/`EquivalentClasses` lists buffered per axiom | source/IRI byte limits, nesting (64), axiom operand budget, token and prefix storage bounds, render `output_bytes` | R+W; 2012 Manchester NOTE: descriptions, data ranges, frames (class, object/data/annotation property, individual, datatype), facts, annotations, SubPropertyChain, HasKey; "supported subset" | `iri-namespace` prefix map, default prefix for bare names, predefined OWL prefixes protected; resolver confirms entity roles | strict | **byte offset** (`Syntax{expected, offset}`, `document/error.rs`) | resolver closure `+ Send` (`document.rs:60,112`); futures n.s. | no (Tokio) |
| horned-owl omn | none (sync `BufRead`/`Write`) | pull iterator reader (`read_to_stream`, omn/reader/stream.rs:587) since 6.0.0; streaming writer (`write_stream`, `write_stream_chunked`) | nesting limit 128 (v7.0.0); chunked writer; no byte limits; in-memory ontology for `read` | R+W; full ontology document; own harness `tests/manchester_conformance.rs` ("OWL 2 Manchester Syntax §2.5") | `PrefixMapping`, predefined prefixes known (v7.0.0), longest-prefix on write | `lax` consulted since 7.1.0 | line/col/excerpt (nom) | n.s. | none |
| horned-pest omn | none | load-whole-document | none | R only | PrefixMapping | strict | pest line/col | n.s. | n.s. |
| tree-sitter-owl-ms | none | incremental CST parse | n.s. | R (CST), error-tolerant | n/a | error-tolerant by design | ranges | n/a | C parser (n.s. wasm) |

## Compliance, measured

Run by `tests/competitors` on the same pinned W3C fixtures for every row.

<!-- compliance:manchester -->
| Implementation | Version | Manchester = reference | Manchester writer round trip | Manchester parse (written documents) |
| --- | --- | --- | --- | --- |
| **owl-manchester-codec** (ours) | 0.0.6 | 74 / 77 | 342 / 349 | n/a |
| horned-owl | 7.1.0 | 6 / 57 | 259 / 485 | 76 / 76 |
| horned-pest | 0.2.0 | - | n/a | 76 / 76 |
| tree-sitter-owl-ms | 1.5.1 | n/a | n/a | 76 / 76 |
<!-- /compliance:manchester -->

### Evidence

- ours: `owl-manchester-codec-0.0.5/README.md` ("Streaming ontology documents", limits, expression parser), `src/document/error.rs:7-15` (offset), `src/document.rs:60,73,112`, `src/parse_error.rs`, `src/writer/sink.rs:34`.
- horned-owl: `releases.md` v2.0.0 (Manchester added), v4.0.0 (Manchester/OBO: no stream interface yet), v6.0.0 (nom readers; streaming readers; Manchester and OBO streaming writers), v7.0.0, v7.1.0; `src/io/omn/reader/mod.rs:33`, `src/io/omn/reader/stream.rs:587`, `src/io/omn/writer/mod.rs:138-146`; old versions `1.0.0`/`1.4.0` source trees (no `omn`), `2.0.0` (has `omn`); `tests/manchester_conformance.rs:1-3`.
- horned-pest: README. tree-sitter-owl-ms: `grammar.js:1-10`, `tree-sitter.json`; owl-ms-language-server `Cargo.toml:147` (grammar dep), `src/manchester.rs`.
- ontocore-owl: `src/manchester.rs:1-67,434,718`.

### Corrections to the 2026-12-17 survey

- horned-owl Manchester support: first release **2.0.0** (2026-07-17), streaming reader+writer in **6.0.0**; the survey's "added in 6.x/7.x ?" is wrong on the start (6.0.0 added the hand-written/streaming readers and the Manchester streaming writer).
- Our crate is 0.0.5 (not 0.0.3).
- `tree-sitter-owl-ms` is a syntax-tree grammar for an LSP, it does not build OWL axioms.

## Non-Rust baselines (not run here)

### Identity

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

### Features

| Impl | Async | Streaming | Bounded memory | R/W; coverage | Prefix/base | Recovery | Typed errors | Send | WASM |
|---|---|---|---|---|---|---|---|---|---|
| OWLAPI | no | `ManchesterOWLSyntaxParserImpl` + frames parser (`parsers/.../manchestersyntax/parser`); whole ontology | unbounded | R+W frames/ontology + class expressions (README line 17; changelog line 55 "MS syntax includes all features from OWL2 DL"; bug fixes lines 78,79,213,217,426) | `Prefix:`, `Ontology:` IRI, abbreviated IRI | strict | `ParserException` with line/col + expected tokens (?) | n/a | no |
| py-horned-owl | no | whole ontology | unbounded | R+W `omn` (README table) | prefix map | strict | Python exception | n/a | no |
| ROBOT | CLI | via OWLAPI | unbounded | R+W `--format omn` | - | - | OWLAPI | n/a | no |
| owlapy | no | own Manchester parser/renderer (?) | unbounded | class-expression Manchester parse/render (?) | - | ? | ? | n/a | pure Python |
| ontapi | no | OWLAPI parser | unbounded | via OWLAPI | - | - | - | n/a | no |

### Published reports

no published report for any of the above (see [OWL Functional-Style Syntax](owl-functional.md)). OWL 2 Manchester syntax has no dedicated W3C test-suite report.

### Evidence

OWLAPI README lines 17,55,78,79,213,217,426; `parsers/src/main/java/org/semanticweb/owlapi/manchestersyntax`; py-horned-owl README table.
`?` unverified.
