---
title: Source of the test cases
nav_order: 4
permalink: /source/
---

# Source of the pinned W3C OWL 2 test cases

| Field | Value |
| --- | --- |
| File | `corpus/owl2-testcases-all.rdf` |
| Content | RDF/XML bulk export of the OWL Working Group test-case wiki, query `[[Category:Test Case]]` excluding rejected cases |
| Original URL | `http://owl.semanticweb.org/exports/all.rdf` (the OWL 2 Test Case Repository named by [OWL 2 Conformance](https://www.w3.org/TR/owl2-conformance/); the host no longer serves it) |
| Retrieved from | Internet Archive capture `20160703034201`: `http://web.archive.org/web/20160703034201id_/http://owl.semanticweb.org/exports/all.rdf` |
| Origin server `Last-Modified` | Tue, 21 Apr 2015 19:37:17 GMT |
| Independent copy | byte-identical to `tests/data/all.rdf` in `Harold-Solbrig/funowl` at commit `b918e5211e31f59cda3dcaef3e17f2fc7ab0140c` (2019-09-01) |
| Size | 3 103 548 bytes |
| SHA-256 | `446e9eae0488e7eb58a8bd7db92b5fb358316c63e3cad1749103cd912664bee4` |
| Pinned | 2026-12-16 |

The export holds 493 `test:TestCase` resources: 355 `test:Approved`, 86
`test:Proposed`, 19 `test:Extracredit` and 33 without a status. The harness
runs the 355 approved cases.

Each case carries its normative rendering and, for some cases, a second one:
486 RDF/XML documents and 78 Functional-Style documents across premise,
conclusion, non-conclusion and input roles. The export carries no OWL/XML,
Turtle or Manchester renderings; those syntaxes are exercised by writing the
parsed ontology with our writer and reading it back (check (c)).

Verify the pin:

```sh
shasum -a 256 corpus/owl2-testcases-all.rdf
```
