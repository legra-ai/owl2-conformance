# owl2-conformance

End-to-end verification of the Legra OWL 2 crates against the approved
[W3C OWL 2 Test Cases](https://www.w3.org/TR/owl2-conformance/): owl-functional-codec,
owl-xml-codec, owl-manchester-codec, owl-rdf-mapping, rdf-xml-codec,
rdf-turtle-codec and owl-profile-validator. Test-only; not published.

The pinned corpus and its provenance are in [SOURCE.md](SOURCE.md); documented
test-case and specification errata in [ERRATA.md](ERRATA.md); the current
results in [REPORT.md](REPORT.md). CI regenerates the report and fails when it
changes, so every improvement or regression is an explicit diff.

## Checks

For every approved case and every ontology role (premise, conclusion,
non-conclusion, input):

- **(a)** every provided rendering parses with our reader for its syntax;
- **(b)** all renderings of a role give the same structural ontology;
- **(c)** each writer round-trips: Functional, OWL/XML and Manchester write the
  parsed ontology and must read back the same axioms; RDF/XML and Turtle write
  the owl-rdf-mapping forward mapping (or the parsed graph) and must read back
  the same triples modulo blank-node labels;
- **(d)** owl-profile-validator's DL, EL, QL and RL verdicts, taken over all
  ontologies of the case, match the case's `test:species` / `test:profile`.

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
Functional documents. Legra's RDF/XML figure is triple parsing only
(rdf-xml-codec), because owl-rdf-mapping has no whole-graph reverse mapping;
horned-owl also maps the triples to OWL.
