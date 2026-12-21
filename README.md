# owl2-conformance

**Runs the official W3C test cases for OWL 2 against the Legra OWL and RDF
crates, and publishes the result: what passes, what fails, and where a test
case itself is wrong.**

OWL 2 is the W3C language for writing down knowledge as an *ontology*. One
ontology can be written in several file formats (*syntaxes*): Functional-Style,
OWL/XML, Manchester, RDF/XML and Turtle, and the newer
[OWL/JSON](https://legra-ai.github.io/owl-json-codec/spec/owl-json/). The W3C published a set of
[approved test cases](https://www.w3.org/TR/owl2-conformance/) so that every
tool reads these formats the same way and agrees on which simpler subset of
OWL (a *profile*: EL, QL or RL) an ontology fits.

This repository is the test harness that runs those 355 approved cases. It is
a test program, not a library: it is not published on crates.io. For each
case it checks that our crates

- read every file of the case,
- get the same ontology from every format,
- write the ontology and read it back unchanged, and
- give the profile verdict the test case states.

The crates under test are
[owl-functional-codec](https://legra-ai.github.io/owl-functional-codec/),
[owl-xml-codec](https://legra-ai.github.io/owl-xml-codec/),
[owl-manchester-codec](https://legra-ai.github.io/owl-manchester-codec/),
[owl-json-codec](https://legra-ai.github.io/owl-json-codec/),
[owl-rdf-mapping](https://legra-ai.github.io/owl-rdf-mapping/),
[rdf-xml-codec](https://legra-ai.github.io/rdf-xml-codec/),
[rdf-turtle-codec](https://legra-ai.github.io/rdf-turtle-codec/) and
[owl-profile-validator](https://legra-ai.github.io/owl-profile-validator/).

## Where to start

| If you want to… | Read |
| --- | --- |
| See the current pass counts | [Results](REPORT.md) |
| Know why some checks are counted as an erratum, not a pass | [Errata](ERRATA.md) |
| Compare features and W3C compliance with other RDF and OWL tools | [Comparison with other tools](docs/competitors/index.md) |
| Know where the test cases come from and how the copy is verified | [Source of the test cases](SOURCE.md) |
| Understand exactly what each check does | [Checks](#checks), below |

CI runs the harness on every change and fails when the
[results](REPORT.md) differ from the committed page, so every improvement or
regression is an explicit diff.

## Checks

For every approved case and every ontology role (premise, conclusion,
non-conclusion, input):

- **(a)** every provided rendering parses with our reader for its syntax;
- **(b)** all renderings of a role give the same structural ontology,
  reported per syntax. Every RDF rendering is reverse-mapped as a whole graph
  (OWL 2 Mapping §3) by owl-rdf-mapping's indexed `DocumentReader`, and the
  other renderings are compared with the normative RDF/XML one. The corpus
  renders ontologies only in Functional-Style and RDF/XML, so each Functional
  ontology is also written in OWL/XML, Manchester, Turtle and both forms of
  OWL/JSON (`.owjl` lines and `.owj` pretty) and read back (the Turtle graph
  reverse-mapped): every syntax is compared with the
  normative mapping. A written rendering that reproduces its Functional
  source inherits that source's documented erratum. Anonymous individuals
  are local to their document, so axiom sets are compared modulo a bijective
  renaming of them. A Manchester rendering also agrees when it adds only the
  declarations its frames must add (Manchester Syntax §4.2; see
  [ERRATA.md](ERRATA.md)). A role with a single rendering has nothing to compare and
  is listed as not applicable;
- **(c)** each writer round-trips the role's reference ontology (the mapped
  RDF/XML rendering, or else the first rendering read): Functional, OWL/XML,
  Manchester and both forms of OWL/JSON write it and must read back the same axioms; RDF/XML and
  Turtle write the owl-rdf-mapping forward mapping, and the triples read back
  are reverse-mapped and must give the same axioms. A role whose RDF graph
  does not map to OWL round-trips its triples instead, compared modulo
  blank-node labels;
- **(d)** owl-profile-validator's DL, EL, QL and RL verdicts, taken over all
  ontologies of the case, match the case's `test:species` / `test:profile`.
  Each verdict is one `MembershipScan` of the validator: the harness asks
  "is this closure in OWL 2 DL / EL / QL / RL" and the validator runs every
  check of that target, the OWL 2 DL restrictions included for a profile.
  The harness assembles no verdict from single checks. Verdicts are taken on
  the normative RDF/XML rendering. An RDF graph that the reverse mapping
  refuses is not an OWL 2 DL ontology document, so it is outside every
  profile. Imported ontologies come from the manifest's
  `test:importedOntology` entries: their declarations type the importing
  document's reverse mapping, and the scan reads the imports closure as a
  stream, one ontology document after another: its ontology header (ontology
  and version IRI), its ontology annotations, then its axioms. Imports may
  be circular, so the declarations of the whole closure are gathered before
  any document is mapped.

  A scan answers member, not a member, or **undecided** (no violation found,
  but a check ran out of its work budget or met a literal beyond its
  limits). One ontology that is not a member settles the case. Otherwise an
  undecided ontology leaves the case undecided: it is counted in its own
  column and listed under "Undecided", never as a pass and never as a
  failure. A label that contradicts the Profiles grammar is reported as an
  erratum with its normative citation ([ERRATA.md](ERRATA.md)).

Every reader and writer is Tokio-async; each round trip runs writer and reader
concurrently over an 8 KiB `tokio::io::duplex` pipe, so the writer is
back-pressured by the reader and no intermediate document exists.

```sh
cargo run --release -- corpus/owl2-testcases-all.rdf REPORT.md
```

## Benchmark against horned-owl

```sh
cargo build --release
for engine in baseline legra horned-owl; do
  /usr/bin/time -l target/release/owl2-conformance bench $engine functional 3000
done   # also: owl-xml 3000, rdf-xml 100
```

Each run is one process, so `/usr/bin/time` gives that engine's peak RSS;
`baseline` only loads the corpus. Only documents both engines accept are
timed. OWL/XML documents are written by owl-xml-codec from the parsed
Functional documents. For RDF/XML both engines parse the triples and map the
whole graph to OWL (rdf-xml-codec and owl-rdf-mapping for Legra).

## Related projects

The harness tests the crates listed above. They build on
[owl-structural-model](https://legra-ai.github.io/owl-structural-model/), the
OWL 2 value types; its
[ecosystem map](https://legra-ai.github.io/owl-structural-model/ECOSYSTEM/)
lists the whole family.

## License

Apache-2.0.
