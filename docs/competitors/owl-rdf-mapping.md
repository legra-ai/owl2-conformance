---
title: OWL 2 to RDF mapping
parent: Comparison with other tools
nav_order: 10
permalink: /competitors/owl-rdf-mapping/
---

# OWL 2 to RDF mapping

Our codec: `owl-rdf-mapping` (first row of every table).

## Rust implementations

### Identity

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

### Features

| Implementation | Async API | Streaming model | Bounded memory / spill | Direction; spec | Prefix / base | Lenient vs strict | Error positions | `Send` futures | no_std / WASM |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **ours** | async traits `TripleSink`, `RdfRead`, `TripleCursor`, `DeclarationLookup`; futures-core/util + Tokio | forward: axiom -> triples pushed into an async sink with back-pressure (`emit_axiom`); header via `HeaderItems` stream; reverse: pull `roots(graph)` stream, one axiom per root, never collects; per-item budgets | `Limits` (triples, nodes, depth, term bytes, cumulative bytes, graph queries); `CancellationToken`; cache/pack/index run files governed by process-wide `sort_governor` (in memory or spilled) | both; OWL 2 Mapping to RDF Graphs 2nd ed. Table 1, 2.2, 2.3.1 "selected slice" (declarations, class expressions incl. cardinalities, data ranges, property axioms/chains, HasKey, class/property assertions, annotations/Axiom reification, disjoint unions, n-ary disjointness); not complete | caller-selected graph; no prefix concerns (triples) | strict: refusals typed (`MappingError`), budget exhaustion returns error, never truncated | typed errors; no source positions (graph input) | **yes, declared**: "Every asynchronous trait ... declares `Send` futures" (README "Send futures") | no (Tokio) |
| horned-owl rdf | none (sync) | reader: whole graph first (`oxrdfio`), then reads axioms; releases.md v4.0.0: RDF reader "needs the whole document before any axiom"; writer `write_stream` exists | none stated; v7.0.0 "takes less memory" | both; OWL 2 + SWRL + OWL 1 constructs (v3.0.0); written to any `oxrdfio::RdfFormat`; reports `IncompleteParse` | `PrefixMapping`; RDF/XML pretty writer | `lax` (default for writer) vs strict reader/writer (writer `RDFWriterConfiguration.lax`, reader `ParserConfiguration.lax`) | RDF-level errors via oxrdfio; `Location` n.s. for graph errors | `Rc` types default; `ArcStr` available | none |
| owlish | none | whole-document (Turtle string) | none | R (Turtle -> OWL) + W (`ttl()`); OWL 2 subset | prefixes from document | `ParserOptions` | `Error` enum, positions n.s. | n.s. | wasm (wasm-bindgen) |

## Compliance, measured

Run by `tests/competitors` on the same pinned W3C fixtures for every row.

<!-- compliance:mapping -->
| Implementation | Version | RDF/XML read | RDF/XML writer round trip |
| --- | --- | --- | --- |
| **owl-rdf-mapping** (ours) | 0.0.26 | 486 / 486 | 507 / 507 |
| horned-owl | 7.1.0 | 464 / 486 | 479 / 485 |
<!-- /compliance:mapping -->

### Evidence

- ours: `owl-rdf-mapping-0.0.22/README.md` ("Supported mapping", "Send futures" :152, "Resource and cancellation contract" :296-330, `sort_governor` :382, "Evidence and boundaries"), `src/bounded.rs:108,118,172` (`TripleCursor: Send`, `RdfRead: Sync`, `TripleSink: Send`).
- horned-owl: `releases.md` v3.0.0 (RDF writer lax/strict; OWL 1 constructs), v4.0.0 (RDF reader needs whole document; `write_stream`), v5.0.0 / v7.0.0 (reader improvements), v7.1.0; `src/io/rdf/writer.rs:1-60,99-143,2190`; `src/io/rdf/reader.rs:4198-4231` (`IncompleteParse`), `:4329` (`read`); `Cargo.toml` (`oxrdfio`, `horned-pretty-rdf`).
- ontocore-owl: `load.rs:53-95`. owlish: `src/parser/mod.rs:30,51`, `src/serializer.rs`, `src/api/wasm.rs:33`. fastobo-owl: `Cargo.toml` (`horned-owl 1.0.0`), README.

### Corrections to the 2026-12-17 survey

- Our crate is 0.0.22 (survey: 0.0.20).
- The survey lists only horned-owl; horned-owl's RDF reader materialises the whole graph (verified `releases.md` v4.0.0) and its writer sits on `horned-pretty-rdf` + `oxrdfio`. owlish (dormant) is a second Turtle<->OWL mapper that the survey missed; `fastobo-owl` is an OBO mapping, not OWL<->RDF.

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
| Apache Jena OntModel (OWL language profiles, not a full mapping) | Java | 6.4.0 | 2026-12-12 | Apache-2.0 | no | active; not an OWL 2 structural mapper (?) |
| OWL-RL (owlrl) | Python | 7.6.2 | 2026-07-08 | W3C-20150513 | no | active; reasoner over RDF, not a mapper |

### Features

| Impl | Async | Streaming | Bounded memory | Mapping coverage | Prefix/base | Recovery | Typed errors | Send | WASM |
|---|---|---|---|---|---|---|---|---|---|
| OWLAPI | no | RDF parse into triple store then `OWLRDFConsumer` translates (`parsers/.../rdf`, `rdfxml`, `turtle`); writer `RDFRendererBase` | unbounded (all triples buffered for translation) | R+W RDF/XML, Turtle (+ via Rio N-Triples, JSON-LD etc.; README lines 17-19); OWL 2 DL incl. punning, annotations on axioms, SWRL; anonymous individuals handled; non-DL RDF reported as profile violations/"unparsed triples" (?) | namespaces on write, base | lenient: strict-parsing config option, collects unparsed triples (?) | `OWLRDFXMLParserException` positions (?) | n/a | no |
| py-horned-owl | no | via horned-owl RDF reader (oxrdfio); whole graph | unbounded | R+W RDF/XML (`rdf`), Turtle/N-Triples by extension (README) | prefix map | strict | Python exception | n/a | no |
| ROBOT | CLI | OWLAPI | unbounded | R+W Turtle, RDF/XML, JSON-LD via OWLAPI/Rio | - | - | OWLAPI | n/a | no |
| Owlready2 | no | own RDF quadstore (SQLite) + loader | quadstore on disk (spills to SQLite) | R RDF/XML, N-Triples; W RDF/XML, N-Triples (?) ; DL profile not checked | - | ? | ? | n/a | no |
| funowl | no | emits RDF via rdflib | unbounded | W RDF (README goal 3) | - | - | - | n/a | no |

### Published reports

no published report (W3C OWL 2 RDF-mapping test cases ship in the OWL 2 test-case repo; per-implementation results not retrievable, see functional.md).

### Evidence

OWLAPI README lines 17-19; dirs `parsers/src/main/java/org/semanticweb/owlapi/rdf`, `rdf/rdfxml`, `rdf/turtle`, `RDFRendererBase.java`; py-horned-owl README usage table; funowl README lines 17-19; PyPI owlrl 7.6.2 2026-07-08; Owlready2 PyPI summary ("optimized RDF quadstore").
`?` unverified.
