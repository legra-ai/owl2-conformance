---
title: OWL/XML
parent: Comparison with other tools
nav_order: 7
permalink: /competitors/owl-xml/
---

# OWL/XML

Our codec: `owl-xml-codec` (first row of every table).

## Rust implementations

### Identity

| Implementation | Lang | Latest | Released | Versions (all / 2025-26) | Licence | In our competitor-watch | MSRV / maintenance |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **owl-xml-codec (ours)** | Rust 2024 | 0.0.7 | 2026-12-17 | 7 / 7 (survey: 0.0.3) | Apache-2.0 | n/a (README benchmarks vs horned-owl stream and ontology) | 1.99.1; active; "a subset of OWL/XML" |
| horned-owl (`io::owx`) | Rust 2024 | 7.1.0 | 2026-12-15 | 25 / 12 | LGPL-3.0 | yes | 1.88; active; the only complete OWL/XML implementation in Rust found |
| ontocore-owl / ontoindex-owl / strixonomy-owl (`load_owx_text`) | Rust | 0.26.2 / 0.8.0 / 0.28.1 | 2026-07-17 / 2026-06-26 / 2026-08-06 | 25 / 5 / 3 | MIT OR Apache-2.0 (+ LGPL horned-owl) | no | wrappers: OWL/XML read goes through horned-owl (`ontocore-owl/src/load.rs:96`); `ontocore-parser/src/rdf.rs:192` refuses OWL/XML itself |
| horned-oml | Rust | 0.2.0 | 2026-12-08 | 4 / 4 | LGPL-3.0 | no | OML (Ontological Modeling Language) -> OWL reader, not OWL/XML |
| Other | | | | | | | none found (crates.io queries "owl xml", "owx", "owl2"); `owlish`, `athene-owlapi` have no OWL/XML I/O |

### Features

| Implementation | Async API | Streaming model | Bounded memory | Read/Write; spec | Prefix / base | Lenient vs strict | Error positions | `Send` futures | no_std / WASM |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **ours** | Tokio only | back-pressured async pull; one `OntologyEvent` per `next_event().await`; Interrupted/Failed states | input-byte, XML-event, import-text, class-operand, property-chain limits; writer event limits | R+W; OWL 2 XML Serialization (subset); round-trips pinned W3C Primer example | `xml:base` inheritance; prefix table (`PrefixDeclarationError`); abbreviated IRIs; NCName-safe anon-individual scheme | strict; `Error::Failed` afterwards | quick-xml error only (no own position) | n.s. | no (Tokio) |
| horned-owl owx | none (sync `BufRead`) | iterator `read_to_stream`, `write_stream` (since 4.0.0: "OWL/XML gains both"); whole `read`/`write` too | none stated (quick-xml); in-memory ontology unless streaming | R+W; full OWL 2 + SWRL; optional `encoding` feature for non-UTF-8 | `xml:base` relative IRIs (v7.0.0), CURIEs, prefix elements as `StreamComponent::Prefix` | `lax` consulted (v7.1.0 lax OWL/XML) | byte position / span via `Location` | n.s. (`Rc` default) | none |

## Compliance, measured

Run by `tests/competitors` on the same pinned W3C fixtures for every row.

<!-- compliance:owlxml -->
| Implementation | Version | OWL/XML = reference | OWL/XML writer round trip | OWL/XML parse (written documents) |
| --- | --- | --- | --- | --- |
| **owl-xml-codec** (ours) | 0.0.8 | 75 / 77 | 348 / 348 | n/a |
| horned-owl | 7.1.0 | 50 / 57 | 485 / 485 | 77 / 77 |
<!-- /compliance:owlxml -->

### Evidence

- ours: `owl-xml-codec-0.0.7/README.md` (reader/writer description, limits, scope rules, Primer round trip, benchmark table); `src/lib.rs:105-125` (`Error`).
- horned-owl: `README.md` (features `encoding`, streaming), `releases.md` v4.0.0 (OWL/XML `read_to_stream`/`write_stream`), v7.0.0 (xml:base, CDATA fixes, CURIEs), v7.1.0 (lax OWL/XML); `src/io/owx/reader.rs:236,247`; `src/io/owx/writer.rs:29,56`; `src/error.rs:7-60`.
- wrappers: `ontocore-owl-0.26.2/src/load.rs:91-136`, `ontocore-parser-0.26.2/src/rdf.rs:192`.

### Corrections to the 2026-12-17 survey

- Our crate 0.0.7 (not 0.0.3). The survey's horned-owl row ("OWL/XML") is right; horned-owl's OWL/XML reader has streamed since 4.0.0.
- No other Rust OWL/XML codec exists; the field is horned-owl only (plus wrappers).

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

| Impl | Async | Streaming | Bounded memory | R/W; coverage | Prefix/base | Recovery | Typed errors | Send | WASM |
|---|---|---|---|---|---|---|---|---|---|
| OWLAPI | no | SAX handlers (`parsers/.../owlxml`) building OWLOntology | unbounded (in-memory ontology) | R+W OWL/XML (README line 17); changelog "OWL/XML should reject XML files that are not valid OWL/XML #657" | xml:base, `Prefix` | strict | SAXParseException/OWLParserException with line/col (?) | n/a | no |
| py-horned-owl | no | whole ontology | unbounded | R+W `owx` | prefix map | strict | Python exception | n/a | no |
| ROBOT | CLI | via OWLAPI | unbounded | R+W `--format owx` | - | OWLAPI | OWLAPI | n/a | no |
| Owlready2 | no | own SAX parser | unbounded | R OWL/XML (?); W RDF/XML, N-Triples only (?) | - | ? | ? | n/a | no |

### Published reports

no published report for any of the above (see [OWL Functional-Style Syntax](owl-functional.md)). OWLAPI changelog records fixes such as #415 "OWL/XML format does not support SWRL variable IRIs" and #303-style `langString` handling (README changelog lines 303,336,415) but gives no pass/total.

### Evidence

OWLAPI README lines 17-19, 303, 336, 415; dir `parsers/src/main/java/org/semanticweb/owlapi/owlxml`; py-horned-owl README usage table.
`?` unverified.
