Approved test cases: 355

Columns: pass / total | fail | erratum | blocked

## (a) Parse, per syntax

| Syntax | Result |
| --- | --- |
| Functional | 42 / 78 | 0 | 36 | 0 |
| RDF/XML | 486 / 486 | 0 | 0 | 0 |

## (b) Renderings agree

| All roles | 39 / 42 | 0 | 3 | 0 |

## (c) Writer round trip, per syntax

| Writer | Result |
| --- | --- |
| Functional | 324 / 324 | 0 | 0 | 0 |
| OWL/XML | 324 / 324 | 0 | 0 | 0 |
| RDF/XML | 486 / 486 | 0 | 0 | 0 |
| Turtle | 486 / 486 | 0 | 0 | 0 |
| Manchester | 193 / 324 | 0 | 131 | 0 |

## (d) Profile verdicts, per label

| Label | Result |
| --- | --- |
| DL | 323 / 355 | 7 | 25 | 0 |
| EL | 327 / 355 | 5 | 23 | 0 |
| QL | 327 / 355 | 2 | 26 | 0 |
| RL | 328 / 355 | 3 | 24 | 0 |

## Errata (see ERRATA.md)

- 116: test document redeclares a standard prefix (forbidden by OWL 2 Syntax 2012 §3.7)
- 125: Manchester entity frames declare their entity (syntax limit)
- 5: Manchester syntax cannot express a general class axiom (syntax limit)
- 1: Manchester syntax cannot frame an annotation about an IRI of unknown kind (syntax limit)
- 1: test labels RL but uses ReflexiveObjectProperty (excluded by OWL 2 Profiles 2012 §4.2.5)
- 1: OWL 2 Profiles 2012 lists QL irreflexivity in §3.1 but its grammar omits it; validator abstains
- 3: test labels QL but asserts an anonymous individual (excluded by OWL 2 Profiles 2012 §3.2.1)
- 2: two renderings of one ontology disagree on its declarations
- 4: test labels DL but an RDF/XML graph has no ontology header (Mapping §3.1.2)
- 3: test labels not DL by OWL 1 typing; OWL 2 Mapping Table 6 types the property
- 6: an RDF/XML rendering needs declarations of its premise or another rendering to be OWL 2 DL
- 1: a rendering has an axiom its normative RDF/XML rendering lacks

## Blocked checks


## Not applicable (not counted)

- 444: single rendering, nothing to compare

## Failures

- `New-2DFeature-2DRational-2D002` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 1 root(s) refused; first <http://example.org/a> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> _:02: malformed or ambiguous RDF mapping: required mapping triple missing"))
- `New-2DFeature-2DRational-2D003` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 1 root(s) refused; first <http://example.org/a> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> _:02: malformed or ambiguous RDF mapping: required mapping triple missing"))
- `Owl2-2Drl-2Danonymous-2Dindividual` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 1 root(s) refused; first _:02 <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <http://www.w3.org/2002/07/owl#NamedIndividual>: malformed or ambiguous RDF mapping: declaration requires named entity"))
- `Owl2-2Drl-2Danonymous-2Dindividual` (d) RL: RL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 1 root(s) refused; first _:02 <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <http://www.w3.org/2002/07/owl#NamedIndividual>: malformed or ambiguous RDF mapping: declaration requires named entity"))
- `Owl2-2Drl-2Dvalid-2Doneof` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 1 root(s) refused; first _:02 <http://www.w3.org/2000/01/rdf-schema#subClassOf> <http://owl2.test/rules#Cb>: malformed or ambiguous RDF mapping: required mapping triple missing"))
- `Owl2-2Drl-2Dvalid-2Doneof` (d) RL: RL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 1 root(s) refused; first _:02 <http://www.w3.org/2000/01/rdf-schema#subClassOf> <http://owl2.test/rules#Cb>: malformed or ambiguous RDF mapping: required mapping triple missing"))
- `TestCase-3AWebOnt-2DI4.6-2D004` (d) EL: EL: expected false, validator says true (Member; Member)
- `TestCase-3AWebOnt-2DI5.26-2D001` (d) EL: EL: expected true, validator says false (Excluded("assertion individual: AssertionIndividualViolation { profile: El, axiom: ClassAssertion { class: Named(Iri { scheme: \"http\", authority: Some(Authority { userinfo: None, host: \"www.w3.org\", host_parsed: RegName(\"www.w3.org\"), port: None }), path: \"/2002/03owlt/I5.26/consistent001\", query: None, fragment: Some(\"B\") }), individual: 
- `TestCase-3AWebOnt-2DI5.26-2D002` (d) EL: EL: expected true, validator says false (Excluded("assertion individual: AssertionIndividualViolation { profile: El, axiom: ClassAssertion { class: Named(Iri { scheme: \"http\", authority: Some(Authority { userinfo: None, host: \"www.w3.org\", host_parsed: RegName(\"www.w3.org\"), port: None }), path: \"/2002/03owlt/I5.26/consistent002\", query: None, fragment: Some(\"B\") }), individual: 
- `TestCase-3AWebOnt-2DI5.26-2D010` (d) DL: DL: expected false, validator says true (Member; Member)
- `TestCase-3AWebOnt-2DI5.26-2D010` (d) EL: EL: expected false, validator says true (Member; Member)
- `TestCase-3AWebOnt-2DI5.26-2D010` (d) QL: QL: expected false, validator says true (Member; Member)
- `TestCase-3AWebOnt-2DI5.26-2D010` (d) RL: RL: expected false, validator says true (Member; Member)
- `TestCase-3AWebOnt-2DbackwardCompatibleWith-2D002` (d) EL: EL: expected true, validator says false (Excluded("annotation individual: AnnotationAnonymousViolation { profile: El, axiom: AnnotationAssertion { property: Iri { scheme: \"http\", authority: Some(Authority { userinfo: None, host: \"www.w3.org\", host_parsed: RegName(\"www.w3.org\"), port: None }), path: \"/2002/07/owl\", query: None, fragment: Some(\"backwardCompatibleWith\") }, subject: 
- `TestCase-3AWebOnt-2DbackwardCompatibleWith-2D002` (d) QL: QL: expected true, validator says false (Excluded("annotation individual: AnnotationAnonymousViolation { profile: Ql, axiom: AnnotationAssertion { property: Iri { scheme: \"http\", authority: Some(Authority { userinfo: None, host: \"www.w3.org\", host_parsed: RegName(\"www.w3.org\"), port: None }), path: \"/2002/07/owl\", query: None, fragment: Some(\"backwardCompatibleWith\") }, subject: 
- `TestCase-3AWebOnt-2Dmiscellaneous-2D001` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 2 root(s) refused; first <http://www.w3.org/2002/03owlt/miscellaneous/consistent001> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <http://www.w3.org/2002/07/owl#Ontology>: malformed or ambiguous RDF mapping: document has more than one ontology"); Excluded("not an OWL 2 DL ontology document: 1 root(s)
- `TestCase-3AWebOnt-2Dmiscellaneous-2D002` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 61 root(s) refused; first <http://www.w3.org/2002/03owlt/miscellaneous/consistent002#FishCourse> <http://www.w3.org/2000/01/rdf-schema#subClassOf> _:0139: object property declaration required or conflicting: http://www.w3.org/2002/03owlt/miscellaneous/consistent001#hasBody"); Excluded("not an OWL 2 DL ont
