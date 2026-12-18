Approved test cases: 355

Columns: pass / total | fail | erratum | blocked

## (a) Parse, per syntax

| Syntax | Result |
| --- | --- |
| Functional | 77 / 78 | 0 | 1 | 0 |
| RDF/XML | 486 / 486 | 0 | 0 | 0 |

## (b) Renderings agree with the reference, per syntax

| Rendering | Result |
| --- | --- |
| Functional | 51 / 53 | 0 | 2 | 0 |
| OWL/XML | 75 / 77 | 0 | 2 | 0 |
| RDF/XML | 0 / 3 | 2 | 1 | 0 |
| Turtle | 75 / 77 | 0 | 2 | 0 |
| Manchester | 74 / 77 | 0 | 3 | 0 |

## (c) Writer round trip, per syntax

| Writer | Result |
| --- | --- |
| Functional | 348 / 348 | 0 | 0 | 0 |
| OWL/XML | 348 / 348 | 0 | 0 | 0 |
| RDF/XML | 507 / 507 | 0 | 0 | 0 |
| Turtle | 507 / 507 | 0 | 0 | 0 |
| Manchester | 341 / 348 | 0 | 7 | 0 |

## (d) Profile verdicts, per label

| Label | Result |
| --- | --- |
| DL | 346 / 355 | 0 | 9 | 0 |
| EL | 346 / 355 | 6 | 3 | 0 |
| QL | 348 / 355 | 1 | 6 | 0 |
| RL | 347 / 355 | 2 | 6 | 0 |

## Errata (see ERRATA.md)

- 1: test document redeclares a standard prefix (forbidden by OWL 2 Syntax 2012 §3.7)
- 7: Manchester syntax cannot express a general class axiom (syntax limit)
- 1: Manchester syntax cannot frame an annotation about an IRI of unknown kind (syntax limit)
- 1: test labels RL but uses ReflexiveObjectProperty (excluded by OWL 2 Profiles 2012 §4.2.5)
- 1: OWL 2 Profiles 2012 lists QL irreflexivity in §3.1 but its grammar omits it; validator abstains
- 3: test labels QL but asserts an anonymous individual (excluded by OWL 2 Profiles 2012 §3.2.1)
- 5: two renderings of one ontology disagree on its declarations
- 4: test labels DL but an RDF/XML graph has no ontology header (Mapping §3.1.2)
- 3: test labels not DL by OWL 1 typing; OWL 2 Mapping Table 6 types the property
- 6: an RDF/XML rendering needs declarations of its premise or another rendering to be OWL 2 DL
- 4: a rendering has an axiom its normative RDF/XML rendering lacks
- 2: test labels DL but an RDF/XML list ends in an IRI, not rdf:nil (Mapping §3 Table 3)
- 2: test labels DL but types a blank node owl:NamedIndividual (Mapping §3.1.2 Table 7)
- 2: test labels DL but a blank owl:oneOf lacks rdf:type owl:Class (Mapping §3.2.4 Table 13)

## Blocked checks


## Not applicable (not counted)

- 430: single rendering, nothing to compare

## Failures

- `Consistent-2Dinteger-2Dfiller` (d) RL: RL: expected false, validator says true (Member)
- `Functionality-2Dclash` (d) EL: EL: expected false, validator says true (Member)
- `Inconsistent-2Dinteger-2Dfiller` (d) RL: RL: expected false, validator says true (Member)
- `New-2DFeature-2DRational-2D002` (b) RDF/XML premise: RDF/XML does not map to OWL: 1 root(s) refused; first <http://example.org/a> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> _:02: malformed or ambiguous RDF mapping: required mapping triple missing
- `New-2DFeature-2DRational-2D003` (b) RDF/XML premise: RDF/XML does not map to OWL: 1 root(s) refused; first <http://example.org/a> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> _:02: malformed or ambiguous RDF mapping: required mapping triple missing
- `Plus-2Dminus-2D0-2Dplus-2Ddisjointness` (d) EL: EL: expected true, validator says false (Excluded("literal datatype: LiteralDatatypeViolation { profile: El, axiom: DataPropertyAssertion { property: Iri { scheme: \"http\", authority: Some(Authority { userinfo: None, host: \"example.org\", host_parsed: RegName(\"example.org\"), port: None }), path: \"/numberOfChildren\", query: None, fragment: None }, source: Named(Iri { scheme: \"http\",
- `TestCase-3AWebOnt-2DI4.6-2D004` (d) EL: EL: expected false, validator says true (Member; Member)
- `TestCase-3AWebOnt-2DI5.26-2D001` (d) EL: EL: expected true, validator says false (Excluded("assertion individual: AssertionIndividualViolation { profile: El, axiom: ClassAssertion { class: Named(Iri { scheme: \"http\", authority: Some(Authority { userinfo: None, host: \"www.w3.org\", host_parsed: RegName(\"www.w3.org\"), port: None }), path: \"/2002/03owlt/I5.26/consistent001\", query: None, fragment: Some(\"B\") }), individual: 
- `TestCase-3AWebOnt-2DI5.26-2D002` (d) EL: EL: expected true, validator says false (Excluded("assertion individual: AssertionIndividualViolation { profile: El, axiom: ClassAssertion { class: Named(Iri { scheme: \"http\", authority: Some(Authority { userinfo: None, host: \"www.w3.org\", host_parsed: RegName(\"www.w3.org\"), port: None }), path: \"/2002/03owlt/I5.26/consistent002\", query: None, fragment: Some(\"B\") }), individual: 
- `TestCase-3AWebOnt-2DbackwardCompatibleWith-2D002` (d) EL: EL: expected true, validator says false (Excluded("annotation individual: AnnotationAnonymousViolation { profile: El, axiom: AnnotationAssertion { property: Iri { scheme: \"http\", authority: Some(Authority { userinfo: None, host: \"www.w3.org\", host_parsed: RegName(\"www.w3.org\"), port: None }), path: \"/2002/07/owl\", query: None, fragment: Some(\"backwardCompatibleWith\") }, subject: 
- `TestCase-3AWebOnt-2DbackwardCompatibleWith-2D002` (d) QL: QL: expected true, validator says false (Excluded("annotation individual: AnnotationAnonymousViolation { profile: Ql, axiom: AnnotationAssertion { property: Iri { scheme: \"http\", authority: Some(Authority { userinfo: None, host: \"www.w3.org\", host_parsed: RegName(\"www.w3.org\"), port: None }), path: \"/2002/07/owl\", query: None, fragment: Some(\"backwardCompatibleWith\") }, subject: 
