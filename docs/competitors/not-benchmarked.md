---
title: Crates not benchmarked yet
parent: Comparison with other tools
nav_order: 13
permalink: /competitors/not-benchmarked/
---

# Crates not benchmarked yet

"Not benchmarked" means absent from that repo's `competitor-watch.yml`. The
compliance harness already runs the marked crates (see the matrices), so a crate
with a measured row can be added to the watch by extending `COMPETITORS` and the
benchmark; crates marked "no adapter" need a harness adapter first.

## rdf-line-codec (N-Triples / N-Quads)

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

## rdf-turtle-codec (Turtle / TriG)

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

## rdf-xml-codec

Watched today: oxrdfxml, oxixml-rdfxml, rio_xml, sophia_xml, rdf-reader-rdfxml.

| Crate | Why add | Harness |
| --- | --- | --- |
| purrdf-rdf 5.1.2 | native RDF/XML reader and writer; accepts 38/40 negative cases | measured |
| rdftk_io 0.3.4 | RDF/XML writer; reader scores 57/126 eval and accepts 0/40 negatives: low value | measured |

## rdf-jsonld-codec

Watched today: oxjsonld, json-ld, sophia_jsonld.

| Crate | Why add | Harness |
| --- | --- | --- |
| oxixml-jsonld 0.1.3 | full 1.1 API incl. fromRdf; best measured competitor | measured |
| rdf-reader-jsonld 0.5.0 | async wrapper over oxjsonld | measured |
| jsonld 0.30.1 (+ jsonld-* family, mskvarc fork of json-ld) | experimental fork; toRdf only, no fromRdf | measured |
| ojak-jsonld 0.1.1 | `no_std`, bundled contexts only | no adapter |
| umf-json-ld, ikigai-jsonld, oxilite-jsonld | republished snapshot / wrappers over json-ld: skip | - |

## rdf-rdfa-codec

Watched today: oxixml-rdfa, rudof_rdfa, graph-rdfa-processor. Nothing to add:
`rdfa-wasm` is graph-rdfa-processor's wasm-bindgen wrapper, and no other Rust RDFa
processor exists on crates.io.

## owl-functional-codec

Watched today: horned-owl, horned-pest, snomed-owl, snomed-core.

| Crate | Why add / change | Harness |
| --- | --- | --- |
| tree-sitter-owl-fn 1.5.1 | editor grammar (syntax tree only); accepts all 78 including the standard-prefix-redeclaration erratum | measured (parse only) |
| horned-functional 0.4.0 | dormant since 2022, folded into horned-owl: skip | - |
| (drop) snomed-core | only SCTID types, no parser; snomed-owl accepts the SNOMED subset only and scores 0/78 on the W3C corpus | measured |

## owl-manchester-codec

Watched today: horned-owl, horned-pest, tree-sitter-owl-ms (+ tree-sitter).

| Crate | Why add | Harness |
| --- | --- | --- |
| owl-ms-language-server 1.5.1 | LSP server over the same grammar; not a codec | no adapter |
| horned-macro 7.1.0 | compile-time Manchester/Functional macros | no adapter |

## owl-xml-codec

Watched today: horned-owl. No other Rust OWL/XML codec exists: the ontocore,
ontoindex and strixonomy parsers delegate OWL/XML to horned-owl.

## owl-rdf-mapping

Watched today: horned-owl (dev-dependencies also horned-pretty-rdf, oxrdfio).

| Crate | Why add | Harness |
| --- | --- | --- |
| owlish 0.28.0 | Turtle to OWL and back | skipped: abandoned (last release 2023-07-05, repository last pushed 2023-07-12); it builds, but an unmaintained crate is not a competitor to track |
| horned-pretty-rdf 2.0.4 | RDF/XML pretty writer; already a dev-dependency, not benchmarked | no adapter |

## owl-profile-validator

No `competitor-watch.yml` exists in the repository yet.

| Crate | Why add | Harness |
| --- | --- | --- |
| horned-profile 7.1.0 | the only Rust EL/QL/RL/DL checker; scores DL 285, EL 292, QL 299, RL 287 of 355 vs ours 325/327/327/328 | measured |
| ontologos-profile 1.1.4 | coarse detector (one profile per ontology) | no adapter |
| ontomark-reason 0.1.2 | EL-only check naming each refused construct | no adapter |
