---
title: OWL Functional-Style Syntax
parent: Comparison with other tools
nav_order: 6
permalink: /competitors/owl-functional/
---

# OWL Functional-Style Syntax

Our codec: `owl-functional-codec` (first row of every table).

## Rust implementations

### Identity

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

### Features

| Implementation | Async API | Streaming model | Bounded memory | Read/Write; spec | Prefix / base | Lenient vs strict | Error positions | `Send` futures | no_std / WASM |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **ours** | Tokio `AsyncRead`/`AsyncWrite` only | real back-pressured async pull; 8 KiB read-ahead; one event per `next`; writer awaits sink per event | limits: tokens, comments, expanded IRIs, prefix count, operands (1024), expression depth 64 / 4096 nodes, annotation depth 64 / 4096 nodes; no spill needed (events) | R+W; OWL 2 FSS 2nd ed.; **subset**: declarations, class/object/data axioms, assertions, annotations, HasKey, DatatypeDefinition, data ranges; SWRL and some axioms not listed | `PrefixMap` from iri-namespace with `NameSyntax::OwlFunctional`; longest-prefix abbreviation on write; caller bnode scope | strict; errors stop reader; `Unsupported` typed error | none (`Syntax(&'static str)`, limit variants) | n.s. | no (Tokio) |
| horned-owl ofn | none (sync `BufRead`/`Write`) | pull iterator (`read_to_stream`, `StreamOntology`) since 6.0.0; whole-ontology `read` too; `write_stream` | nesting cap 128 (`MAX_NESTING`); no byte/size limits; `remote_body_limit` for imports; in-memory ontology | R+W; full OWL 2 + SWRL (README); FSS 2012 grammar (n.s. explicitly) | returns/accepts `PrefixMapping`; predefined prefixes known (v7.0.0); longest-prefix writer (v3.0.0) | `ParserConfiguration.lax` (v7.1.0 widened) vs strict | line, column, excerpt from nom error (`ofn/reader/error.rs`); `Location::{BytePosition,ByteSpan}` in `HornedError` | `Rc`-based `RcStr` default, `ArcStr` alias exists; config holds `Rc<Catalog>` -> n.s. for threads | none (std, `ureq` default feature `remote`) |
| horned-pest | none | load-whole-document (pest) | none | R only (ofn, omn, obo) | PrefixMapping | strict | pest line/col | n.s. | n.s. |
| snomed-owl | none (`parse(&str)`) | single-axiom string parse | nesting cap (parser.rs:10-12 `MaxNestingDepthExceeded`) | R only; SNOMED subset (spec/12-owl.md in repo) | `:` default only | strict | `pos` 0-based char index (error.rs:7-13) | n/a (sync) | `#![forbid(unsafe_code)]`; no_std n.s. |
| tree-sitter-owl-fn | none | incremental syntax-tree parse | n.s. | R (CST) only | n/a | error-tolerant CST | tree nodes | n/a | C-based wasm-capable grammar (n.s.) |
| horned-functional | none | load-whole-document (pest, memmap) | none | R+W (old) | yes | strict | pest | n.s. | n.s. |

## Compliance, measured

Run by `tests/competitors` on the same pinned W3C fixtures for every row.

<!-- compliance:functional -->
| Implementation | Version | Functional parse | Functional = reference | Functional writer round trip |
| --- | --- | --- | --- | --- |
| **owl-functional-codec** (ours) | 0.0.9 | 77 / 78 | 51 / 53 | 348 / 348 |
| horned-owl | 7.1.0 | 78 / 78 | 50 / 57 | 470 / 485 |
| horned-pest | 0.2.0 | 78 / 78 | 50 / 57 | n/a |
| tree-sitter-owl-fn | 1.5.1 | 78 / 78 | n/a | n/a |
| snomed-owl | 0.62.0 | 0 / 78 | n/a | n/a |
<!-- /compliance:functional -->

### Evidence

- ours: `owl-functional-codec-0.0.7/README.md` (limits, events, PrefixMap, "subset" wording); `src/lib.rs:83-95` (`ReadError`); crates.io API.
- horned-owl: `README.md` (syntax list, "Streaming readers and writers for OWL/XML, Functional, Manchester and OBO"); `releases.md` v3.0.0 (longest prefix), v4.0.0 (stream interface), v6.0.0 (nom readers, streaming OFN/OMN/OBO, pest moved out), v7.0.0 (nesting 128, predefined prefixes), v7.1.0 (lax); `src/io/ofn/reader/stream.rs:497`; `src/io/ofn/reader/error.rs:1-40`; `src/io/ofn/writer/mod.rs:25,46`; `src/io/mod.rs:136-170` (ParserConfiguration: lax, remote_body_limit, local_only, `Rc<Catalog>`); `src/model.rs:172`; `src/error.rs:7-60`.
- horned-pest: crate description and `README.md` ("effectively deprecated").
- snomed-owl: `snomed-owl-0.62.0/README.md`, `src/parser.rs:10-16`, `src/error.rs:7-50`, `src/lib.rs:35`; snomed-core `Cargo.toml` description.
- owlish: `README.md:10-26`; `src/parser/mod.rs:30,51`; `src/serializer.rs` (`ToTtl`); `gh api` pushed 2023-07-12.
- horned-functional: `README.md` (horned-owl 0.11 pin), crates.io meta.

### Corrections to the 2026-12-17 survey

- Our crate is at 0.0.7 (7 versions), not 0.0.2.
- `horned-pest` 0.2.0 is deprecated by its own description; horned-owl 7.1.0 has hand-written `nom` readers (6.0.0+) that stream. The survey's "No ?" for horned-pest streaming is right but the more relevant row is horned-owl, which does stream (iterator) in 6.0.0+.
- `snomed-core` is a SCTID/constants crate, not an OWL parser; only `snomed-owl` parses, and only the SNOMED subset.
- `horned-functional` is dormant (2022) and tied to horned-owl 0.11.
- horned-owl "2/10" in the survey: crates.io metadata shows 25 versions / 12 in 2025-26.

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

### Features

| Impl | Async | Streaming | Bounded memory | R/W; OWL 2 coverage | Prefix/base | Recovery | Typed errors | Send | WASM |
|---|---|---|---|---|---|---|---|---|---|
| OWLAPI | no | JavaCC-style/hand parser (`parsers/.../functional`), whole ontology into memory (OWLOntology) | unbounded | R+W OWL 2 DL functional syntax (README line 17) | `Prefix`, `Ontology(<iri>)`; PrefixManager | `OWLParserException` strict; parser config can `MissingImportHandlingStrategy` / loader config (?) | `OWLParserException` line/col (?) | n/a | no |
| py-horned-owl | no | whole ontology | unbounded | R+W `ofn` (README table) | prefix mapping on load/save (?) | strict | Python exception, from Rust (horned-owl positions ?) | n/a | wheels only Linux/macOS/Windows |
| ROBOT | CLI | via OWLAPI | unbounded | R+W via OWLAPI (`--format ofn`) | prefixes via `--prefix` | OWLAPI | OWLAPI | n/a | no |
| funowl | no | whole doc | unbounded | R+W functional (README: goals 2,4); OWL 2 DL (?) | ? | ? | ? | n/a | no (unsupported) |
| Owlready2 | no | - | - | functional: not stated | - | - | - | - | - |

### Published reports

| Impl | Result |
|---|---|
| all of the above | no published report (OWL 2 test-case results lived on owl.semanticweb.org / OWL WG wiki: wiki is archived read-only, <https://www.w3.org/2007/OWL/wiki/Test_cases.html> says tests moved to owl.semanticweb.org, which did not answer 2026-12-18; <https://www.w3.org/TR/owl2-conformance/> defines the test format only) |
OWLAPI own tests: `contract/` module in <https://github.com/owlcs/owlapi> (no pass count published).

### Evidence

OWLAPI README lines 17-19 (formats), `parsers/src/main/java/org/semanticweb/owlapi/functional`; py-horned-owl README "Usage" table; funowl README lines 8-10; Maven Central `net/sourceforge/owlapi/owlapi-distribution/maven-metadata.xml` (latest 5.5.1, 20240907); PyPI py-horned-owl 3.0.0 2026-12-06; GH release ROBOT v1.9.11 2026-10-01; PyPI owlready2 0.51 2026-06-22.
`?` unverified.
