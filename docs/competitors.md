# Competitor survey: OWLAPI2 lane crates

Surveyed 2026-12-17. Sources: crates.io API (`/api/v1/crates/<name>/versions`,
non-yanked versions), GitHub (`gh api` releases/tags), Maven Central search,
PyPI. "Releases 2025/2026" counts crates.io versions published in that year.
"Streams" means the parser/writer emits/consumes statements incrementally
instead of materialising the whole document; `?` marks a fact not verified
from a primary source in this survey.

## Benchmark watch

Every crate repository runs a weekly `competitor-watch.yml` workflow that
benchmarks the crate against its Rust competitors below. Rule: a competitor
that beats us by more than 10% on **both** median wall time **and** median
peak heap, over 5 runs, fails the run and opens an issue in that repository.

## Our crates (baseline)

| Crate | Latest | Released | Versions |
| --- | --- | --- | --- |
| rdf-line-codec | 0.0.12 | 2026-12-16 | 12 |
| rdf-turtle-codec | 0.0.2 | 2026-12-16 | 2 |
| rdf-xml-codec | 0.0.7 | 2026-12-17 | 7 |
| rdf-jsonld-codec | unpublished (repo exists) | — | 0 |
| rdf-rdfa-codec | 0.0.4 | 2026-12-16 | 4 |
| owl-functional-codec | 0.0.2 | 2026-12-16 | 2 |
| owl-manchester-codec | 0.0.3 | 2026-12-16 | 3 |
| owl-xml-codec | 0.0.3 | 2026-12-16 | 3 |
| owl-rdf-mapping | 0.0.20 | 2026-12-16 | 20 |
| iri-namespace | 0.2.27 | 2026-12-16 | 37 |
| owl-profile-validator | 0.0.9 | 2026-12-17 | 9 |

All readers/writers are Tokio-async and stream with back-pressure (see README).

## Rust competitors (crates.io)

| Crate | Latest | Released | Rel. 2025/2026 | Covers | Streams |
| --- | --- | --- | --- | --- | --- |
| horned-owl | 7.1.0 | 2026-12-15 | 2/10 | OWL 2 model; OWL/XML, RDF/XML(+mapping), Functional, Manchester | No (in-memory ontology) |
| horned-bin | 7.1.0 | 2026-12-15 | 2/9 | horned-owl CLI (parse, dump, profile/validate tools) | No |
| horned-pest | 0.2.0 | 2026-12-08 | 0/2 | pest grammars for OWL syntaxes (horned family) | No ? |
| horned-functional | 0.4.0 | 2022-02-15 | 0/0 | OWL Functional (dormant; folded into horned-owl) | No |
| oxttl | 0.2.6 | 2026-12-09 | 10/5 | N-Triples, N-Quads, Turtle, TriG, N3 | Yes (sync + Tokio) |
| oxrdfxml | 0.2.6 | 2026-12-09 | 8/5 | RDF/XML | Yes (sync + Tokio) |
| oxjsonld | 0.2.8 | 2026-12-09 | 6/7 | JSON-LD 1.0/1.1 (streaming subset; no remote context fetch by default ?) | Yes |
| oxrdfio | 0.2.8 | 2026-12-09 | 10/7 | Facade over oxttl/oxrdfxml/oxjsonld | Yes |
| oxrdf | 0.3.6 | 2026-12-09 | 6/5 | RDF terms/graph model | n/a |
| oxiri | 0.3.1 | 2026-07-25 | 2/2 | RFC 3987 IRI parse/resolve | n/a |
| oxigraph / pyoxigraph | 0.5.14 | 2026-12-09 | 15/11 | Store + all ox* formats | Yes |
| sophia (+_turtle,_xml,_jsonld,_api,_iri) | 0.10.0 | 2026-05-19 | 0/1 | NT, Turtle, TriG, NQ, RDF/XML, JSON-LD; IRI types | Yes (triple sources), JSON-LD in-memory ? |
| rio_turtle / rio_xml / rio_api | 0.8.6 | 2026-04-11 | 0/1 | NT, NQ, Turtle, TriG, RDF/XML (superseded by ox*) | Yes (sync only) |
| json-ld | 0.23.0 | 2026-11-17 | 0/4 | Full JSON-LD 1.1 (expand/compact/flatten/toRdf) | No (in-memory) |
| iref | 5.0.0 | 2026-10-20 | 0/7 | IRI / IRI-ref types | n/a |
| rdf-types | 1.0.0 | 2026-07-07 | 1/1 | RDF term types/vocabularies (json-ld deps) | n/a |
| prefixmap | 0.3.49 | 2026-12-13 | 18/60 | Prefix map, IRI qualify/resolve (rudof project) | n/a |
| curie | 0.1.4 | 2025-05-25 | 1/0 | CURIE expand/shrink, prefix mapping | n/a |
| rdftk_io | 0.3.4 | 2026-06-20 | 0/1 | NT, NQ, Turtle, TriG, RDF/XML, JSON-LD (partial ?) | ? |
| rdfa-wasm | 0.4.0 | 2026-10-12 | 12/11 | RDFa extraction (wasm-targeted) ? | ? |
| whelk | 0.2.0 | 2026-08-24 | 0/1 | OWL EL reasoner (Rust port of Whelk ?) | n/a |

No crate named `rdfa` exists on crates.io; no Rust OWL 2 QL/RL profile
validator crate was found besides horned-owl/horned-bin profile tooling (?).

## Non-Rust references

| Project | Latest | Released | Activity | Covers | Streams |
| --- | --- | --- | --- | --- | --- |
| OWLAPI 5 (Maven `owlapi-distribution`) | 5.5.1 | 2024-09-07 | repo pushed 2026-11-28; releases slow | All OWL syntaxes, OWL2<->RDF mapping, profile checkers (EL/QL/RL/DL) | No (in-memory) |
| Apache Jena / RIOT (`jena-arq`) | 6.1.0 | 2026-05-03 | ~quarterly | NT, NQ, Turtle, TriG, RDF/XML, JSON-LD, RDF/JSON, Thrift/Protobuf; no RDFa | Yes (`StreamRDF`) |
| Eclipse RDF4J (Rio) | 6.1.0 / 5.3.3 | 2026-12-11 | frequent | All RDF syntaxes incl. JSON-LD, RDFa (? via extension), N3 | Yes (`RDFHandler`) |
| Raptor 2 | 2.0.16 | 2023-03-01 | repo pushed 2026-12-16; releases rare | NT, NQ, Turtle, TriG, RDF/XML, RDFa, JSON | Yes |
| Serd | 0.32.10 | 2026-06-08 | steady | NT, NQ, Turtle, TriG | Yes |
| rdflib (Python) | 7.6.0 | 2026-02-13 | ~3/yr | All RDF syntaxes incl. JSON-LD, (RDFa removed ?) | Partial |
| pyoxigraph | 0.5.14 | 2026-12-09 | frequent | as oxigraph | Yes |
| jsonld.js | 9.0.0 | 2025-11-21 | low | JSON-LD 1.1 reference impl | No |
| ELK (`elk-owlapi`) | 0.6.0 (GitHub) / 0.4.3 (Maven) | 2024-05-25 / 2016-01-11 | low | OWL EL reasoner (EL profile) | n/a |
| profilechecker (stain) | 1.1.0 | 2017-05-04 | dormant | OWLAPI-based OWL 2 profile CLI | n/a |

## Per lane crate

- **rdf-line-codec** (N-Triples/N-Quads): oxttl, oxrdfio, rio_turtle, sophia_turtle, rdftk_io; Jena RIOT, RDF4J, Raptor, Serd, rdflib.
- **rdf-turtle-codec** (Turtle/TriG): oxttl, rio_turtle, sophia_turtle, rdftk_io; Jena RIOT, RDF4J, Raptor, Serd, rdflib.
- **rdf-xml-codec**: oxrdfxml, rio_xml, sophia_xml, horned-owl (RDF/XML reader), rdftk_io; Jena RIOT, RDF4J, Raptor, rdflib, OWLAPI.
- **rdf-jsonld-codec**: oxjsonld, json-ld, sophia_jsonld, rdftk_io; jsonld.js, Jena (titanium), RDF4J, rdflib.
- **rdf-rdfa-codec**: rdfa-wasm (?); Raptor, RDF4J (?), rdflib (?). Rust field is essentially empty.
- **owl-functional-codec**: horned-owl, horned-pest, horned-functional; OWLAPI 5.
- **owl-manchester-codec**: horned-owl (Manchester support added in 6.x/7.x ?), horned-pest; OWLAPI 5.
- **owl-xml-codec**: horned-owl; OWLAPI 5.
- **owl-rdf-mapping**: horned-owl (RDF reader/writer implements the mapping); OWLAPI 5.
- **iri-namespace**: prefixmap, curie, oxiri, iref, sophia_iri, rdf-types; Jena PrefixMap, RDF4J Namespaces, rdflib NamespaceManager.
- **owl-profile-validator** (survey only): horned-bin/horned-owl profile tooling (?), whelk (EL reasoning, not validation); OWLAPI 5 `OWL2ELProfile`/`OWL2QLProfile`/`OWL2RLProfile`/`OWL2DLProfile`, stain/profilechecker, ELK.

# Compliance matrices (generated)

## line

<!-- compliance:line -->
| Implementation | Version | N-Triples 1.1 syntax | N-Triples 1.1 round-trip | N-Quads 1.1 syntax | N-Quads 1.1 round-trip | N-Triples 1.2 syntax | N-Triples 1.2 round-trip | N-Quads 1.2 syntax | N-Quads 1.2 round-trip | N-Triples 1.2 canonical | N-Quads 1.2 canonical |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **rdf-line-codec** (ours) | 0.0.13 | 70 / 70 | 41 / 41 | 87 / 87 | 53 / 53 | 34 / 34 | 8 / 8 | 31 / 31 | 7 / 7 | 41 / 41 | 41 / 41 |
| oxttl | 0.2.6 | 70 / 70 | 41 / 41 | 87 / 87 | 53 / 53 | 33 / 34 | 7 / 8 | 31 / 31 | 7 / 7 | 41 / 41 | 41 / 41 |
| rio_turtle | 0.8.6 | 70 / 70 | 41 / 41 | 87 / 87 | 53 / 53 | 20 / 34 | 0 / 8 | 18 / 31 | 0 / 7 | 25 / 41 | 27 / 41 |
| sophia_turtle | 0.10.0 | 70 / 70 | 41 / 41 | 87 / 87 | 53 / 53 | 34 / 34 | 8 / 8 | 31 / 31 | 7 / 7 | 41 / 41 | 41 / 41 |
| nquads-syntax | 0.21.0 | n/a | n/a | 83 / 87 | n/a | n/a | n/a | 22 / 31 | n/a | n/a | n/a |
| oxixml-turtle | 0.1.3 | 70 / 70 | 41 / 41 | 87 / 87 | 53 / 53 | 25 / 34 | 0 / 8 | 23 / 31 | 0 / 7 | 36 / 41 | 36 / 41 |
| rdf-reader-ntriples | 0.5.0 | 70 / 70 | n/a | n/a | n/a | 33 / 34 | n/a | n/a | n/a | n/a | n/a |
| rdf-reader-nquads | 0.5.0 | n/a | n/a | 87 / 87 | n/a | n/a | n/a | 31 / 31 | n/a | n/a | n/a |
| rdftk_io | 0.3.4 | 70 / 70 | 22 / 41 | 49 / 87 | 15 / 53 | 24 / 34 | 0 / 8 | 22 / 31 | 0 / 7 | 14 / 41 | 14 / 41 |
<!-- /compliance:line -->

## turtle

<!-- compliance:turtle -->
| Implementation | Version | Turtle 1.1 syntax | Turtle 1.1 evaluation | Turtle 1.1 round-trip | TriG 1.1 syntax | TriG 1.1 evaluation | TriG 1.1 round-trip | Turtle 1.2 syntax | Turtle 1.2 evaluation | Turtle 1.2 round-trip | TriG 1.2 syntax | TriG 1.2 evaluation | TriG 1.2 round-trip |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **rdf-turtle-codec** (ours) | 0.0.5 | 168 / 168 | 145 / 145 | 145 / 145 | 213 / 213 | 143 / 143 | 143 / 143 | 77 / 77 | 32 / 32 | 32 / 32 | 38 / 38 | 26 / 26 | 26 / 26 |
| oxttl | 0.2.6 | 168 / 168 | 145 / 145 | 145 / 145 | 213 / 213 | 143 / 143 | 143 / 143 | 77 / 77 | 32 / 32 | 32 / 32 | 38 / 38 | 26 / 26 | 26 / 26 |
| rio_turtle | 0.8.6 | 168 / 168 | 145 / 145 | 145 / 145 | 213 / 213 | 143 / 143 | 143 / 143 | 48 / 77 | 0 / 32 | 0 / 32 | 26 / 38 | 0 / 26 | 0 / 26 |
| sophia_turtle | 0.10.0 | 168 / 168 | 145 / 145 | 145 / 145 | 213 / 213 | 143 / 143 | 143 / 143 | 77 / 77 | 32 / 32 | 32 / 32 | 38 / 38 | 26 / 26 | 26 / 26 |
| turtle-syntax | 6.0.0 | 160 / 168 | n/a | n/a | n/a | n/a | n/a | 34 / 77 | n/a | n/a | n/a | n/a | n/a |
| oxixml-turtle | 0.1.3 | 168 / 168 | 145 / 145 | 145 / 145 | 213 / 213 | 143 / 143 | 143 / 143 | 35 / 77 | 0 / 32 | 0 / 32 | 13 / 38 | 0 / 26 | 0 / 26 |
| rdf-reader-turtle | 0.5.0 | 168 / 168 | 145 / 145 | n/a | n/a | n/a | n/a | 77 / 77 | 32 / 32 | n/a | n/a | n/a | n/a |
| rdf-reader-trig | 0.5.0 | n/a | n/a | n/a | 213 / 213 | 143 / 143 | n/a | n/a | n/a | n/a | 38 / 38 | 26 / 26 | n/a |
| rdftk_io | 0.3.4 | n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a |
<!-- /compliance:turtle -->

## rdfxml

<!-- compliance:rdfxml -->
| Implementation | Version | RDF/XML 1.1 eval | RDF/XML 1.1 negative syntax | RDF/XML 1.1 round trip | RDF/XML 1.2 eval | RDF/XML 1.2 negative syntax | RDF/XML 1.2 round trip |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **rdf-xml-codec** (ours) | 0.0.9 | 126 / 126 | 40 / 40 | 126 / 126 | 29 / 29 | 2 / 2 | 3 / 29 |
| oxrdfxml | 0.2.6 | 124 / 126 | 40 / 40 | 126 / 126 | 27 / 29 | 2 / 2 | 29 / 29 |
| rio_xml | 0.8.6 | 126 / 126 | 40 / 40 | 126 / 126 | 3 / 29 | 0 / 2 | 3 / 29 |
| sophia_xml | 0.10.0 | 124 / 126 | 40 / 40 | 126 / 126 | 27 / 29 | 2 / 2 | 29 / 29 |
| oxixml-rdfxml | 0.1.3 | 124 / 126 | 40 / 40 | 126 / 126 | 2 / 29 | 0 / 2 | 3 / 29 |
| rdf-reader-rdfxml | 0.5.0 | 105 / 126 | 40 / 40 | n/a | 27 / 29 | 2 / 2 | n/a |
| rdftk_io | 0.3.4 | 57 / 126 | 0 / 40 | n/a | 1 / 29 | 0 / 2 | n/a |
<!-- /compliance:rdfxml -->

## jsonld

<!-- compliance:jsonld -->
| Implementation | Version | toRdf positive evaluation | toRdf positive syntax | toRdf negative evaluation (rejected) | toRdf negative evaluation (exact error code) | fromRdf round trip |
| --- | --- | --- | --- | --- | --- | --- |
| **rdf-jsonld-codec** (ours) | 0.0.1 | 346 / 346 | 16 / 16 | 106 / 106 | 106 / 106 | 52 / 54 |
| oxjsonld | 0.2.8 | 326 / 346 | 16 / 16 | 102 / 106 | 100 / 106 | 47 / 54 |
| json-ld | 0.15.1, 0.23.0 | 334 / 346 | 16 / 16 | 100 / 106 | n/a | 0 / 54 |
| sophia_jsonld | 0.10.0 | 336 / 346 | 16 / 16 | 100 / 106 | n/a | 49 / 54 |
| oxixml-jsonld | 0.1.3 | 341 / 346 | 16 / 16 | 102 / 106 | 100 / 106 | 54 / 54 |
| rdf-reader-jsonld | 0.5.0 | 295 / 346 | 16 / 16 | 97 / 106 | n/a | n/a |
<!-- /compliance:jsonld -->

## rdfa

<!-- compliance:rdfa -->
| Implementation | Version | XML+RDFa 1.1 | HTML5+RDFa 1.1 | XHTML5+RDFa 1.1 | XHTML1+RDFa 1.1 | RDFa inlist (0218-0227, XML wrapper) |
| --- | --- | --- | --- | --- | --- | --- |
| **rdf-rdfa-codec** (ours) | 0.0.8 | 126 / 126 | 170 / 170 | 176 / 177 | 180 / 181 | 10 / 10 |
| oxixml-rdfa | 0.1.3 | 126 / 126 | 170 / 170 | 177 / 177 | 181 / 181 | 10 / 10 |
| rudof_rdfa | 0.3.49 | n/a | 170 / 170 | 174 / 177 | 171 / 181 | n/a |
| graph-rdfa-processor | 0.4.0 | n/a | 46 / 170 | 46 / 177 | 54 / 181 | n/a |
<!-- /compliance:rdfa -->

## functional

<!-- compliance:functional -->
| Implementation | Version | Functional parse | Functional = reference | Functional writer round trip |
| --- | --- | --- | --- | --- |
| **owl-functional-codec** (ours) | 0.0.3 | 42 / 78 | 39 / 41 | 326 / 326 |
| horned-owl | 7.1.0 | 78 / 78 | 50 / 57 | 470 / 485 |
| horned-pest | 0.2.0 | 78 / 78 | 50 / 57 | n/a |
| snomed-owl | 0.62.0 | 0 / 78 | n/a | n/a |
<!-- /compliance:functional -->

## owlxml

<!-- compliance:owlxml -->
| Implementation | Version | OWL/XML = reference | OWL/XML writer round trip | OWL/XML parse (written documents) |
| --- | --- | --- | --- | --- |
| **owl-xml-codec** (ours) | 0.0.6 | 40 / 42 | 326 / 326 | n/a |
| horned-owl | 7.1.0 | 50 / 57 | 485 / 485 | 42 / 42 |
<!-- /compliance:owlxml -->

## manchester

<!-- compliance:manchester -->
| Implementation | Version | Manchester = reference | Manchester writer round trip | Manchester parse (written documents) |
| --- | --- | --- | --- | --- |
| **owl-manchester-codec** (ours) | 0.0.4 | 10 / 42 | 193 / 326 | n/a |
| horned-owl | 7.1.0 | 6 / 57 | 259 / 485 | 42 / 42 |
| horned-pest | 0.2.0 | - | n/a | 42 / 42 |
| tree-sitter-owl-ms | 1.5.1 | n/a | n/a | 42 / 42 |
<!-- /compliance:manchester -->

## mapping

<!-- compliance:mapping -->
| Implementation | Version | RDF/XML read | RDF/XML writer round trip |
| --- | --- | --- | --- |
| **owl-rdf-mapping** (ours) | 0.0.22 | 486 / 486 | 486 / 486 |
| horned-owl | 7.1.0 | 464 / 486 | 479 / 485 |
<!-- /compliance:mapping -->

## profile

<!-- compliance:profile -->
| Implementation | Version | DL verdict | EL verdict | QL verdict | RL verdict |
| --- | --- | --- | --- | --- | --- |
| **owl-profile-validator** (ours) | 0.0.3 | 325 / 355 | 327 / 355 | 327 / 355 | 328 / 355 |
| horned-profile | 7.1.0 | 285 / 355 | 292 / 355 | 299 / 355 | 287 / 355 |
<!-- /compliance:profile -->
