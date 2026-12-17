Approved test cases: 355

Columns: pass / total | fail | erratum | blocked

## (a) Parse, per syntax

| Syntax | Result |
| --- | --- |
| Functional | 42 / 78 | 0 | 36 | 0 |
| RDF/XML | 486 / 486 | 0 | 0 | 0 |

## (b) Renderings agree

| All roles | 0 / 486 | 0 | 0 | 486 |

## (c) Writer round trip, per syntax

| Writer | Result |
| --- | --- |
| Functional | 42 / 42 | 0 | 0 | 0 |
| OWL/XML | 42 / 42 | 0 | 0 | 0 |
| RDF/XML | 470 / 486 | 16 | 0 | 0 |
| Turtle | 456 / 486 | 30 | 0 | 0 |
| Manchester | 10 / 42 | 0 | 32 | 0 |

## (d) Profile verdicts, per label

| Label | Result |
| --- | --- |
| DL | 24 / 355 | 0 | 1 | 330 |
| EL | 24 / 355 | 0 | 1 | 330 |
| QL | 24 / 355 | 0 | 1 | 330 |
| RL | 24 / 355 | 0 | 1 | 330 |

## Errata (see ERRATA.md)

- 36: test document redeclares a standard prefix (forbidden by OWL 2 Syntax 2012 §3.7)
- 32: Manchester entity frames declare their entity (syntax limit)
- 1: test labels RL but uses ReflexiveObjectProperty (excluded by OWL 2 Profiles 2012 §4.2.5)
- 1: OWL 2 Profiles 2012 lists QL irreflexivity in §3.1 but its grammar omits it; validator abstains
- 2: Functional rendering omits a declaration its normative RDF/XML rendering has

## Blocked checks

- 1362: owl-rdf-mapping has no whole-graph RDF-to-OWL translation (only rooted read_axiom)
- 444: single RDF rendering

## Failures

- `DisjointClasses-2D001` (c) Turtle writer conclusion: write: Access(WriteFailure("ForeignBlankScope"))
- `DisjointClasses-2D003` (c) Turtle writer premise: write: Access(WriteFailure("ForeignBlankScope"))
- `DisjointClasses-2D003` (c) Turtle writer conclusion: write: Access(WriteFailure("ForeignBlankScope"))
- `FS2RDF-2Ddifferent-2Dindividuals-2D2-2Dar` (c) RDF/XML writer premise: write: Mapping(Unsupported("axiom outside supported mapping slice"))
- `FS2RDF-2Ddifferent-2Dindividuals-2D2-2Dar` (c) Turtle writer premise: write: Mapping(Unsupported("axiom outside supported mapping slice"))
- `FS2RDF-2Ddifferent-2Dindividuals-2D3-2Dar` (c) RDF/XML writer premise: write: Mapping(Unsupported("axiom outside supported mapping slice"))
- `FS2RDF-2Ddifferent-2Dindividuals-2D3-2Dar` (c) Turtle writer premise: write: Mapping(Unsupported("axiom outside supported mapping slice"))
- `FS2RDF-2Dsame-2Dindividual-2D2-2Dar` (c) RDF/XML writer premise: write: Mapping(Unsupported("axiom outside supported mapping slice"))
- `FS2RDF-2Dsame-2Dindividual-2D2-2Dar` (c) Turtle writer premise: write: Mapping(Unsupported("axiom outside supported mapping slice"))
- `New-2DFeature-2DDisjointDataProperties-2D001` (c) RDF/XML writer premise: write: Mapping(Unsupported("axiom outside supported mapping slice"))
- `New-2DFeature-2DDisjointDataProperties-2D001` (c) Turtle writer premise: write: Mapping(Unsupported("axiom outside supported mapping slice"))
- `New-2DFeature-2DDisjointDataProperties-2D002` (c) RDF/XML writer premise: write: Mapping(Unsupported("axiom outside supported mapping slice"))
- `New-2DFeature-2DDisjointDataProperties-2D002` (c) Turtle writer premise: write: Mapping(Unsupported("axiom outside supported mapping slice"))
- `New-2DFeature-2DDisjointDataProperties-2D002` (c) RDF/XML writer conclusion: write: Mapping(Unsupported("axiom outside supported mapping slice"))
- `New-2DFeature-2DDisjointDataProperties-2D002` (c) Turtle writer conclusion: write: Mapping(Unsupported("axiom outside supported mapping slice"))
- `New-2DFeature-2DDisjointObjectProperties-2D001` (c) RDF/XML writer premise: write: Mapping(Unsupported("axiom outside supported mapping slice"))
- `New-2DFeature-2DDisjointObjectProperties-2D001` (c) Turtle writer premise: write: Mapping(Unsupported("axiom outside supported mapping slice"))
- `New-2DFeature-2DDisjointObjectProperties-2D001` (c) RDF/XML writer conclusion: write: Mapping(Unsupported("axiom outside supported mapping slice"))
- `New-2DFeature-2DDisjointObjectProperties-2D001` (c) Turtle writer conclusion: write: Mapping(Unsupported("axiom outside supported mapping slice"))
- `New-2DFeature-2DDisjointObjectProperties-2D002` (c) RDF/XML writer premise: write: Mapping(Unsupported("axiom outside supported mapping slice"))
- `New-2DFeature-2DDisjointObjectProperties-2D002` (c) Turtle writer premise: write: Mapping(Unsupported("axiom outside supported mapping slice"))
- `New-2DFeature-2DDisjointObjectProperties-2D002` (c) RDF/XML writer conclusion: write: Mapping(Unsupported("axiom outside supported mapping slice"))
- `New-2DFeature-2DDisjointObjectProperties-2D002` (c) Turtle writer conclusion: write: Mapping(Unsupported("axiom outside supported mapping slice"))
- `New-2DFeature-2DDisjointUnion-2D001` (c) Turtle writer premise: write: Access(WriteFailure("ForeignBlankScope"))
- `New-2DFeature-2DKeys-2D001` (c) RDF/XML writer conclusion: write: Mapping(Unsupported("axiom outside supported mapping slice"))
- `New-2DFeature-2DKeys-2D001` (c) Turtle writer conclusion: write: Mapping(Unsupported("axiom outside supported mapping slice"))
- `New-2DFeature-2DKeys-2D003` (c) Turtle writer premise: write: Access(WriteFailure("ForeignBlankScope"))
- `New-2DFeature-2DKeys-2D003` (c) RDF/XML writer conclusion: write: Mapping(Unsupported("axiom outside supported mapping slice"))
- `New-2DFeature-2DKeys-2D003` (c) Turtle writer conclusion: write: Mapping(Unsupported("axiom outside supported mapping slice"))
- `New-2DFeature-2DKeys-2D004` (c) Turtle writer premise: write: Access(WriteFailure("ForeignBlankScope"))
- `New-2DFeature-2DKeys-2D004` (c) RDF/XML writer non-conclusion: write: Mapping(Unsupported("axiom outside supported mapping slice"))
- `New-2DFeature-2DKeys-2D004` (c) Turtle writer non-conclusion: write: Mapping(Unsupported("axiom outside supported mapping slice"))
- `New-2DFeature-2DKeys-2D005` (c) Turtle writer premise: write: Access(WriteFailure("ForeignBlankScope"))
- `New-2DFeature-2DKeys-2D006` (c) Turtle writer premise: write: Access(WriteFailure("ForeignBlankScope"))
- `New-2DFeature-2DKeys-2D007` (c) Turtle writer premise: write: Access(WriteFailure("ForeignBlankScope"))
- `New-2DFeature-2DNegativeObjectPropertyAssertion-2D001` (c) Turtle writer premise: write: Access(WriteFailure("ForeignBlankScope"))
- `New-2DFeature-2DObjectPropertyChain-2D001` (c) Turtle writer premise: write: Access(WriteFailure("ForeignBlankScope"))
- `New-2DFeature-2DObjectQCR-2D001` (c) RDF/XML writer premise: write: Mapping(Unsupported("axiom outside supported mapping slice"))
- `New-2DFeature-2DObjectQCR-2D001` (c) Turtle writer premise: write: Mapping(Unsupported("axiom outside supported mapping slice"))
- `New-2DFeature-2DObjectQCR-2D001` (c) RDF/XML writer conclusion: write: Mapping(Unsupported("class expression outside supported restriction slice"))
- `New-2DFeature-2DObjectQCR-2D001` (c) Turtle writer conclusion: write: Mapping(Unsupported("class expression outside supported restriction slice"))
- `New-2DFeature-2DObjectQCR-2D002` (c) RDF/XML writer premise: write: Mapping(Unsupported("class expression outside supported restriction slice"))
- `New-2DFeature-2DObjectQCR-2D002` (c) Turtle writer premise: write: Mapping(Unsupported("class expression outside supported restriction slice"))
- `New-2DFeature-2DObjectQCR-2D002` (c) Turtle writer conclusion: write: Access(WriteFailure("ForeignBlankScope"))
- `New-2DFeature-2DSelfRestriction-2D001` (c) Turtle writer premise: write: Access(WriteFailure("ForeignBlankScope"))
- `New-2DFeature-2DSelfRestriction-2D002` (c) Turtle writer conclusion: write: Access(WriteFailure("ForeignBlankScope"))
