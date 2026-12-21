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
project does not state. Feature cells cite docs or source in the Evidence list of each format page.

## Formats

| Format | Our crate |
| --- | --- |
| [N-Triples and N-Quads](n-triples-n-quads.md) | `rdf-line-codec` |
| [Turtle and TriG](turtle-trig.md) | `rdf-turtle-codec` |
| [RDF/XML](rdf-xml.md) | `rdf-xml-codec` |
| [JSON-LD](json-ld.md) | `rdf-jsonld-codec` |
| [RDFa](rdfa.md) | `rdf-rdfa-codec` |
| [OWL Functional-Style Syntax](owl-functional.md) | `owl-functional-codec` |
| [OWL/XML](owl-xml.md) | `owl-xml-codec` |
| [OWL Manchester Syntax](owl-manchester.md) | `owl-manchester-codec` |
| [OWL/JSON](owl-json.md) | `owl-json-codec`, no other implementation |
| [OWL 2 to RDF mapping](owl-rdf-mapping.md) | `owl-rdf-mapping` |
| [OWL 2 profile validation](owl-profiles.md) | `owl-profile-validator` |

See also the [compliance notes](compliance-notes.md), the causes seen in the
runs, and the [crates not benchmarked yet](not-benchmarked.md).

## How to read the format pages

Each format page has, in order:

1. **Rust implementations**: identity (version, last release, licence,
   whether the codec repo's `competitor-watch` benchmarks it) and a feature
   matrix (async, streaming model, bounded memory, read/write and spec
   versions, prefix/base, recovery, typed error positions, `Send` futures,
   `no_std`/WASM). Our codec is the first row.
2. **Compliance, measured**: pass/total of every Rust implementation on the
   **same pinned W3C fixtures our codecs use**, run by
   the `tests/competitors` harness. These tables are
   generated; do not edit them (see
   [Regenerating the compliance tables](#regenerating-the-compliance-tables)). Cases that crash or exceed their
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
[`competitors-failures.tsv`](https://legra-ai.github.io/owl2-conformance/data/datasets/docs/competitors-failures.tsv/) (every failed case id) are
stale, in whichever format page they are. Competitors are development dependencies only. The Version column is the
version in `Cargo.lock`; our own rows run the crate versions pinned in
`Cargo.toml`, which may trail the latest published release (identity tables).
For OWL formats the fixtures are this repository's pinned W3C OWL 2 corpus
([SOURCE.md](../../SOURCE.md)); our rows there equal [REPORT.md](../../REPORT.md).

## Benchmark watch

Every codec repository (except owl-profile-validator, which has none yet, and
owl-json-codec, whose format has no other implementation) runs a
weekly `competitor-watch.yml` benchmarking the crate against its Rust competitors.
Rule: a competitor that beats us by more than 10% on **both** median wall time
**and** median peak heap over the runs fails the run and opens an issue. The
benchmark answers speed; the format pages answer features and compliance.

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
| owl-json-codec | 0.0.1 | 2026-12-20 | 1 | 0.0.1 |
| owl-rdf-mapping | 0.0.22 | 2026-12-17 | 22 | 0.0.22 |
| owl-profile-validator | 0.0.14 | 2026-12-18 | 14 | git a0bc793 |

All readers/writers are Tokio-async and stream with back-pressure (see the [overview](../../README.md)).

## Corrections to the 2026-12-17 survey

- Our own crate versions were stale; `rdf-jsonld-codec` is published.
- `whelk` is a Unix shell, not an OWL reasoner (the EL reasoner is `whelk-el`).
- `horned-profile` is an EL/QL/RL/DL checker, so the Rust profile-validation field is not empty.
- horned-owl Manchester support arrived in 2.0.0, not 6.x/7.x; `horned-pest` is deprecated in favour of horned-owl's readers.
- RDFa: three Rust processors exist (oxixml-rdfa, rudof_rdfa, graph-rdfa-processor); the Rust field is not empty.
- rdftk_io implements no JSON-LD, and its Turtle/TriG readers are stubs.
- sophia is sync only; `sophia_xml` wraps oxrdfxml; `sophia_jsonld` sits on json-ld 0.15.1.
- Maven Central's search index is stale: `maven-metadata.xml` gives Jena 6.4.0 (2026-12-12), Titanium 2.0.0 (2026-12-01), RDF4J 6.1.0.
- Per-format corrections are listed on each format page.
