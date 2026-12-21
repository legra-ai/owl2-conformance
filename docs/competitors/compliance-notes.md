---
title: Compliance notes
parent: Comparison with other tools
nav_order: 12
permalink: /competitors/compliance-notes/
---

# Compliance notes

Per-case ids are in [competitors-failures.tsv](https://legra-ai.github.io/owl2-conformance/data/datasets/docs/competitors-failures.tsv/).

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
