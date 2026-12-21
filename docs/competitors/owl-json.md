---
title: OWL/JSON
parent: Comparison with other tools
nav_order: 9
permalink: /competitors/owl-json/
---

# OWL/JSON

Our codec: `owl-json-codec`. It is the only implementation: OWL/JSON is a new
format, defined by the
[OWL/JSON specification](https://legra-ai.github.io/owl-json-codec/spec/owl-json/)
(an Editor's Draft, not a W3C Recommendation), and the crate is its reference
implementation. There is no competitor to compare with yet.

## Rust implementations

### Identity

| Implementation | Lang | Latest | Released | Versions (all / 2025-26) | Licence | In our competitor-watch | MSRV / maintenance |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **owl-json-codec (ours)** | Rust 2024 | 0.0.1 | 2026-12-20 | 1 / 1 | Apache-2.0 | n/a (no competitor) | 1.99.1; active |
| Other | | | | | | | none found on 2026-12-21 (crates.io queries "owl json", "owljson"; npm "owl json ontology"; GitHub repositories "owl json ontology") |

### Features

| Implementation | Async API | Streaming model | Bounded memory | Read/Write; spec | Prefix / base | Lenient vs strict | Error positions | `Send` futures | no_std / WASM |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **ours** | Tokio only | back-pressured async pull; the header, then one axiom per `next_axiom().await`; the writer takes one axiom at a time | one line or one axiom object, up to `Limits::line_bytes`; the canonical writer sorts on disk | R+W; both forms (`.owjl` lines, `.owj` pretty) and the canonical form | prefix table in the header; no base IRI, relative IRIs are errors | strict; every rejection has a code of the specification | line, column, byte offset and JSON path | n.s. | no (Tokio) |

## Compliance, measured

Run by `tests/competitors` on the pinned W3C corpus. The corpus holds no
OWL/JSON documents, so the harness writes them: each Functional ontology is
written in both forms, read back and compared with the normative RDF/XML
rendering, and every reference ontology of the corpus is round-tripped in both
forms.

The two checks per form that do not pass are errata of the test suite, not
failures: the Functional source itself differs there from its RDF/XML
rendering ([Errata](../../ERRATA.md)). OWL/XML and Turtle have the same two.

<!-- compliance:owljson -->
| Implementation | Version | OWL/JSON (.owjl) = reference | OWL/JSON (.owj) = reference | OWL/JSON (.owjl) writer round trip | OWL/JSON (.owj) writer round trip |
| --- | --- | --- | --- | --- | --- |
| **owl-json-codec** (ours) | 0.0.1 | 75 / 77 | 75 / 77 | 348 / 348 | 348 / 348 |
<!-- /compliance:owljson -->

### Evidence

- ours: `owl-json-codec-0.0.1/README.md`; `src/reader/pull.rs` (pull reader, one line or axiom buffered), `src/writer/stream.rs`, `src/canonical/writer.rs` (external sort), `src/error/read.rs` and `src/position.rs` (codes and positions).

## Other JSON notations for OWL

These write OWL as JSON too, but none reads or writes OWL/JSON, so none can
run these checks. The specification
[compares the notations](https://legra-ai.github.io/owl-json-codec/spec/owl-json/).

| Notation | What it holds | Difference from OWL/JSON |
| --- | --- | --- |
| [JSON-LD](json-ld.md) of the RDF mapping | the RDF graph of the ontology | complete, but axioms must be rebuilt from triples by the [reverse mapping](owl-rdf-mapping.md) over the whole graph |
| [obographs](https://github.com/geneontology/obographs) | nodes and edges with logical definitions | a subset of OWL 2 |
| OFN S-expressions of [wiring.rs](https://github.com/ontodev/wiring.rs) | Functional-Style Syntax as nested JSON arrays | its README says it supports only class expression axioms, without data types; no specification and no media type |

## Non-Rust baselines (not run here)

None found. No tool on the other OWL pages of this comparison names OWL/JSON
among the formats recorded there.
