---
title: Results
nav_order: 1
permalink: /report/
---

# Results on the W3C OWL 2 test cases

This page is written by the harness. CI runs the harness again and fails when
the page differs, so do not edit it by hand. The checks (a) to (d) are
described on the [home page](README.md#checks).

Approved test cases: 355

Every table counts checks. **Pass / total** is the number that passed out of
those that ran. **Fail** is a defect in the crates under test. **Erratum** is a
check that cannot pass by design, for a documented reason
([Errata](ERRATA.md)). **Undecided** is a profile verdict the validator could
not finish. **Blocked** is a check the crates cannot run yet.

## (a) Parse, per syntax

| Syntax | Pass / total | Fail | Erratum | Undecided | Blocked |
| --- | --- | --- | --- | --- | --- |
| Functional | 77 / 78 | 0 | 1 | 0 | 0 |
| RDF/XML | 486 / 486 | 0 | 0 | 0 | 0 |

## (b) Renderings agree with the reference, per syntax

| Rendering | Pass / total | Fail | Erratum | Undecided | Blocked |
| --- | --- | --- | --- | --- | --- |
| Functional | 51 / 53 | 0 | 2 | 0 | 0 |
| OWL/XML | 75 / 77 | 0 | 2 | 0 | 0 |
| RDF/XML | 0 / 3 | 0 | 3 | 0 | 0 |
| Turtle | 75 / 77 | 0 | 2 | 0 | 0 |
| Manchester | 74 / 77 | 0 | 3 | 0 | 0 |
| OWL/JSON (.owjl) | 75 / 77 | 0 | 2 | 0 | 0 |
| OWL/JSON (.owj) | 75 / 77 | 0 | 2 | 0 | 0 |

## (c) Writer round trip, per syntax

| Writer | Pass / total | Fail | Erratum | Undecided | Blocked |
| --- | --- | --- | --- | --- | --- |
| Functional | 349 / 349 | 0 | 0 | 0 | 0 |
| OWL/XML | 349 / 349 | 0 | 0 | 0 | 0 |
| RDF/XML | 507 / 507 | 0 | 0 | 0 | 0 |
| Turtle | 507 / 507 | 0 | 0 | 0 | 0 |
| Manchester | 342 / 349 | 0 | 7 | 0 | 0 |
| OWL/JSON (.owjl) | 349 / 349 | 0 | 0 | 0 | 0 |
| OWL/JSON (.owj) | 349 / 349 | 0 | 0 | 0 | 0 |

## (d) Profile verdicts, per label

| Label | Pass / total | Fail | Erratum | Undecided | Blocked |
| --- | --- | --- | --- | --- | --- |
| DL | 346 / 355 | 0 | 9 | 0 | 0 |
| EL | 342 / 355 | 0 | 13 | 0 | 0 |
| QL | 348 / 355 | 0 | 7 | 0 | 0 |
| RL | 347 / 355 | 0 | 8 | 0 | 0 |

## Errata

Each line is explained in [Errata](ERRATA.md).

- 1: test document redeclares a standard prefix (forbidden by OWL 2 Syntax 2012 §3.7)
- 7: Manchester syntax cannot express a general class axiom (syntax limit)
- 1: Manchester syntax cannot frame an annotation about an IRI of unknown kind (syntax limit)
- 1: test labels RL but uses ReflexiveObjectProperty (excluded by OWL 2 Profiles 2012 §4.2.5)
- 6: test labels EL but asserts an anonymous individual (excluded by OWL 2 Profiles 2012 §2.2.1)
- 4: test labels QL but asserts an anonymous individual (excluded by OWL 2 Profiles 2012 §3.2.1)
- 1: test labels EL but annotates an anonymous individual (excluded by OWL 2 Profiles 2012 §2.2.1, §6.1)
- 1: test labels QL but annotates an anonymous individual (excluded by OWL 2 Profiles 2012 §3.2.1, §6.2)
- 1: test labels EL but asserts a value of a datatype that MUST NOT be used in EL (OWL 2 Profiles 2012 §2.2.1)
- 1: test labels not EL but EL has SameIndividual (OWL 2 Profiles 2012 §2.2.5, §6.1)
- 2: test labels not RL but RL class assertions take DataAllValuesFrom, DataHasValue and ObjectComplementOf (OWL 2 Profiles 2012 §4.2.3, §4.2.5)
- 1: test labels not EL but EL has DataHasValue and FunctionalDataProperty (OWL 2 Profiles 2012 §2.2.3, §2.2.5)
- 7: two renderings of one ontology disagree on its declarations
- 4: test labels DL but an RDF/XML graph has no ontology header (Mapping §3.1.2)
- 3: test labels not DL by OWL 1 typing; OWL 2 Mapping Table 6 types the property
- 6: an RDF/XML rendering needs declarations of its premise or another rendering to be OWL 2 DL
- 6: a rendering has an axiom its normative RDF/XML rendering lacks
- 4: test labels DL but an RDF/XML list ends in an IRI, not rdf:nil (Mapping §3 Table 3)
- 2: test labels DL but types a blank node owl:NamedIndividual (Mapping §3.1.2 Table 7)
- 2: test labels DL but a blank owl:oneOf lacks rdf:type owl:Class (Mapping §3.2.4 Table 13)

## Undecided (no violation found, but a check could not finish)


## Blocked checks


## Not applicable (not counted)

- 430: single rendering, nothing to compare

## Failures

