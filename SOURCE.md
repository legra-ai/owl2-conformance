---
title: Source of the test cases
nav_order: 4
permalink: /source/
---

# Source of the pinned W3C OWL 2 test cases

The harness runs W3C's own archive of the approved OWL 2 test cases. The
file is copied byte for byte: it is never edited, and it is compiled into the
`owl2-conformance` binary as it is.

| Field | Value |
| --- | --- |
| File | `corpus/owl2-testcases-all.rdf` |
| Content | RDF/XML manifest of the approved test cases of the W3C OWL Working Group, in the [OWL 2 test-case format](https://www.w3.org/TR/owl2-conformance/#Test_Case_Format) |
| Original URL | <https://www.w3.org/2009/11/owl-test/approved/all.rdf> |
| Named by | the [OWL 2 Test Case Repository](https://www.w3.org/2009/owl-test-cases) page, which says "An archive of that test suite is available at `http://www.w3.org/2009/11/owl-test/`". [OWL 2 Conformance §3.3](https://www.w3.org/TR/owl2-conformance/#Test_Case_Repositories) names that page as the place of the approved test cases |
| Origin server `Last-Modified` | Wed, 18 Nov 2009 15:49:36 GMT |
| Size | 2 100 744 bytes |
| SHA-256 | `6236dab71c2264903131042808e79e4aa41afab528f7cf6e633d2e3926b89b04` |
| Retrieved | 2026-12-19 |
| Pinned | 2026-12-21 |

The archive holds 355 `test:TestCase` resources, all `test:Approved`, and the
three imported ontologies that some of them need. The harness runs the 355
cases.

Each case carries its normative rendering and, for some cases, a second one:
486 RDF/XML documents and 78 Functional-Style documents across premise,
conclusion, non-conclusion and input roles. The archive carries no OWL/XML,
Turtle or Manchester renderings; those syntaxes are exercised by writing the
parsed ontology with our writer and reading it back (check (c)).

Verify the pin:

```sh
shasum -a 256 corpus/owl2-testcases-all.rdf
curl -s https://www.w3.org/2009/11/owl-test/approved/all.rdf | shasum -a 256
```

## Copyright and licence

The archive is a W3C document. The W3C says that, "unless otherwise stated,
documents on the W3C site are published under the W3C document license"
([Intellectual rights](https://www.w3.org/copyright/intellectual-rights/)),
and the archive states nothing else. The
[W3C Document License](https://www.w3.org/copyright/document-license-2023/)
allows anyone to copy and distribute the document, unchanged, for any purpose,
when every copy carries a link to the original, the copyright notice and the
document's status. It gives no right to change the document.

Copyright © 2009 World Wide Web Consortium.
<https://www.w3.org/copyright/document-license-2023/>

The file `corpus/LICENSE` in the repository and in the crate holds this
notice and the full licence text, and `owl2-conformance --notice` prints it.
The rest of the project is under the Apache License 2.0.

Because the file may not be changed, a test case that is wrong stays as it
is: the harness detects the error from the ontologies and reports it as an
erratum ([Errata](ERRATA.md)).

## Why this copy, and how it differs from the later wiki export

Before version 0.0.1 the harness ran a later copy: the bulk export of the
test-case wiki `owl.semanticweb.org` as of April 2015. That wiki was run by
the University of Karlsruhe, says it is "not officially connected to the
World Wide Web Consortium in any way", and states no licence for its
content, so that copy cannot be redistributed in a crate.

The W3C archive has the same 355 approved cases. 344 are byte-identical in
both copies. The other 11 were edited on the wiki after W3C made its archive:

| Cases | What the W3C archive has | What is correct |
| --- | --- | --- |
| `bnode2somevaluesfrom`, `somevaluesfrom2bnode`, `WebOnt-someValuesFrom-003` | the label EL, which the wiki later removed | Not EL: each has a property assertion about an anonymous individual. Reported as an [erratum](ERRATA.md#profile-labels-that-contradict-the-profiles-grammar). |
| `WebOnt-Nothing-001` | the labels EL and QL, which the wiki later removed | Not EL and not QL: `ClassAssertion(owl:Nothing _:x)`. Reported as an erratum. The label RL is right. |
| `WebOnt-I5.26-010` | the labels DL, EL, QL and RL, which the wiki later removed | The archive is right. The conclusion has a blank `owl:Restriction` that no axiom uses. [Mapping §3.2.4](https://www.w3.org/TR/owl2-mapping-to-rdf/#Parsing_of_Expressions) removes the triples of every matched pattern of Table 13, and no pattern needs another triple to refer to its blank node, so the graph is an OWL 2 DL ontology document: a header and one declaration. owl-rdf-mapping refused it up to 0.0.23 and accepts it from 0.0.24. No erratum. |
| `FS2RDF-different-individuals-3-ar`, `New-Feature-DisjointDataProperties-002`, `New-Feature-DisjointObjectProperties-002` | `owl:AllDifferent` with `owl:members`, which the wiki later changed to `owl:distinctMembers` | The archive is right, and so is the wiki: [Mapping Table 1](https://www.w3.org/TR/owl2-mapping-to-rdf/#Translation_of_Axioms_without_Annotations) writes `owl:members`, and Table 16 reads both. No erratum. |
| `Chain2trans`, `Consistent-but-all-unsat`, `Qualified-cardinality-boolean` | the authors' ontology IRIs (`http://example.org/ontology`, `http://example.org/test`), which the wiki later replaced with its own download addresses | Both are valid ontology IRIs. No erratum. `Chain2trans` has an erratum for another reason, in both copies (see "RDF/XML renderings that rely on declarations made elsewhere" in [Errata](ERRATA.md)). |
