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
| Functional | 380 / 380 | 0 | 0 | 0 |
| OWL/XML | 380 / 380 | 0 | 0 | 0 |
| RDF/XML | 486 / 486 | 0 | 0 | 0 |
| Turtle | 485 / 486 | 1 | 0 | 0 |
| Manchester | 240 / 380 | 0 | 140 | 0 |

## (d) Profile verdicts, per label

| Label | Result |
| --- | --- |
| DL | 306 / 355 | 26 | 23 | 0 |
| EL | 311 / 355 | 21 | 23 | 0 |
| QL | 316 / 355 | 15 | 24 | 0 |
| RL | 312 / 355 | 19 | 24 | 0 |

## Errata (see ERRATA.md)

- 116: test document redeclares a standard prefix (forbidden by OWL 2 Syntax 2012 §3.7)
- 134: Manchester entity frames declare their entity (syntax limit)
- 5: Manchester syntax cannot express a general class axiom (syntax limit)
- 1: Manchester syntax cannot frame an annotation about an IRI of unknown kind (syntax limit)
- 1: test labels RL but uses ReflexiveObjectProperty (excluded by OWL 2 Profiles 2012 §4.2.5)
- 1: OWL 2 Profiles 2012 lists QL irreflexivity in §3.1 but its grammar omits it; validator abstains
- 3: test labels QL but asserts an anonymous individual (excluded by OWL 2 Profiles 2012 §3.2.1)
- 2: two renderings of one ontology disagree on its declarations
- 9: an RDF/XML rendering needs declarations of its premise or another rendering to be OWL 2 DL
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
- `Rdfbased-2Dsem-2Dclass-2Dnothing-2Dext` (d) DL: DL: expected false, validator says true (Member)
- `Rdfbased-2Dsem-2Dclass-2Dnothing-2Dext` (d) EL: EL: expected false, validator says true (Member)
- `Rdfbased-2Dsem-2Dclass-2Dnothing-2Dext` (d) QL: QL: expected false, validator says true (Member)
- `Rdfbased-2Dsem-2Dclass-2Dnothing-2Dext` (d) RL: RL: expected false, validator says true (Member)
- `Rdfbased-2Dsem-2Dclass-2Dnothing-2Dtype` (d) DL: DL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dclass-2Dnothing-2Dtype` (d) EL: EL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dclass-2Dnothing-2Dtype` (d) QL: QL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dclass-2Dnothing-2Dtype` (d) RL: RL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dclass-2Dthing-2Dtype` (d) DL: DL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dclass-2Dthing-2Dtype` (d) EL: EL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dclass-2Dthing-2Dtype` (d) QL: QL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dclass-2Dthing-2Dtype` (d) RL: RL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Deqdis-2Ddifferent-2Dirrflxv` (d) DL: DL: expected false, validator says true (Member)
- `Rdfbased-2Dsem-2Deqdis-2Ddifferent-2Dirrflxv` (d) EL: EL: expected false, validator says true (Member)
- `Rdfbased-2Dsem-2Deqdis-2Ddifferent-2Dirrflxv` (d) QL: QL: expected false, validator says true (Member)
- `Rdfbased-2Dsem-2Deqdis-2Ddifferent-2Dirrflxv` (d) RL: RL: expected false, validator says true (Member)
- `Rdfbased-2Dsem-2Deqdis-2Ddifferent-2Dsameas` (d) DL: DL: expected false, validator says true (Member)
- `Rdfbased-2Dsem-2Deqdis-2Ddifferent-2Dsameas` (d) EL: EL: expected false, validator says true (Member)
- `Rdfbased-2Dsem-2Deqdis-2Ddifferent-2Dsameas` (d) RL: RL: expected false, validator says true (Member)
- `Rdfbased-2Dsem-2Deqdis-2Dsameas-2Dsym` (d) DL: DL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Deqdis-2Dsameas-2Dsym` (d) EL: EL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Deqdis-2Dsameas-2Dsym` (d) RL: RL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Deqdis-2Dsameas-2Dtrans` (d) DL: DL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Deqdis-2Dsameas-2Dtrans` (d) EL: EL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Deqdis-2Dsameas-2Dtrans` (d) RL: RL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Dbackwardcompatiblewith-2Dtype-2Dannot` (d) DL: DL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Dbackwardcompatiblewith-2Dtype-2Dannot` (d) EL: EL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Dbackwardcompatiblewith-2Dtype-2Dannot` (d) QL: QL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Dbackwardcompatiblewith-2Dtype-2Dannot` (d) RL: RL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Dcomment-2Dtype` (d) DL: DL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Dcomment-2Dtype` (d) EL: EL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Dcomment-2Dtype` (d) QL: QL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Dcomment-2Dtype` (d) RL: RL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Ddeprecated-2Dtype` (d) DL: DL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Ddeprecated-2Dtype` (d) EL: EL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Ddeprecated-2Dtype` (d) QL: QL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Ddeprecated-2Dtype` (d) RL: RL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Dincompatiblewith-2Dtype-2Dannot` (d) DL: DL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Dincompatiblewith-2Dtype-2Dannot` (d) EL: EL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Dincompatiblewith-2Dtype-2Dannot` (d) QL: QL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Dincompatiblewith-2Dtype-2Dannot` (d) RL: RL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Disdefinedby-2Dtype` (d) DL: DL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Disdefinedby-2Dtype` (d) EL: EL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Disdefinedby-2Dtype` (d) QL: QL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Disdefinedby-2Dtype` (d) RL: RL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Dlabel-2Dtype` (d) DL: DL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Dlabel-2Dtype` (d) EL: EL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Dlabel-2Dtype` (d) QL: QL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Dlabel-2Dtype` (d) RL: RL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Dpriorversion-2Dtype-2Dannot` (d) DL: DL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Dpriorversion-2Dtype-2Dannot` (d) EL: EL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Dpriorversion-2Dtype-2Dannot` (d) QL: QL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Dpriorversion-2Dtype-2Dannot` (d) RL: RL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Dseealso-2Dtype` (d) DL: DL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Dseealso-2Dtype` (d) EL: EL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Dseealso-2Dtype` (d) QL: QL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Dseealso-2Dtype` (d) RL: RL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Dversioninfo-2Dtype` (d) DL: DL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Dversioninfo-2Dtype` (d) EL: EL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Dversioninfo-2Dtype` (d) QL: QL: expected false, validator says true (Member; Member)
- `Rdfbased-2Dsem-2Dprop-2Dversioninfo-2Dtype` (d) RL: RL: expected false, validator says true (Member; Member)
- `TestCase-3AWebOnt-2DI4.6-2D004` (d) EL: EL: expected false, validator says true (Member; Member)
- `TestCase-3AWebOnt-2DI5.26-2D001` (d) EL: EL: expected true, validator says false (Excluded("assertion individual: AssertionIndividualViolation { profile: El, axiom: ClassAssertion { class: Named(Iri { scheme: \"http\", authority: Some(Authority { userinfo: None, host: \"www.w3.org\", host_parsed: RegName(\"www.w3.org\"), port: None }), path: \"/2002/03owlt/I5.26/consistent001\", query: None, fragment: Some(\"B\") }), individual: 
- `TestCase-3AWebOnt-2DI5.26-2D002` (d) EL: EL: expected true, validator says false (Excluded("assertion individual: AssertionIndividualViolation { profile: El, axiom: ClassAssertion { class: Named(Iri { scheme: \"http\", authority: Some(Authority { userinfo: None, host: \"www.w3.org\", host_parsed: RegName(\"www.w3.org\"), port: None }), path: \"/2002/03owlt/I5.26/consistent002\", query: None, fragment: Some(\"B\") }), individual: 
- `TestCase-3AWebOnt-2DI5.26-2D010` (d) DL: DL: expected false, validator says true (Member; Member)
- `TestCase-3AWebOnt-2DI5.26-2D010` (d) EL: EL: expected false, validator says true (Member; Member)
- `TestCase-3AWebOnt-2DI5.26-2D010` (d) QL: QL: expected false, validator says true (Member; Member)
- `TestCase-3AWebOnt-2DI5.26-2D010` (d) RL: RL: expected false, validator says true (Member; Member)
- `TestCase-3AWebOnt-2DSymmetricProperty-2D002` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 4 root(s) refused; first <http://www.w3.org/2002/03owlt/SymmetricProperty/premises002#equalityOnA> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <http://www.w3.org/2002/07/owl#InverseFunctionalProperty>: object property declaration required or conflicting: http://www.w3.org/2002/03owlt/SymmetricProper
- `TestCase-3AWebOnt-2DTransitiveProperty-2D002` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 4 root(s) refused; first <http://www.w3.org/2002/03owlt/TransitiveProperty/premises002#symProp> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <http://www.w3.org/2002/07/owl#SymmetricProperty>: object property declaration required or conflicting: http://www.w3.org/2002/03owlt/TransitiveProperty/premise
- `TestCase-3AWebOnt-2DbackwardCompatibleWith-2D002` (d) EL: EL: expected true, validator says false (Excluded("annotation individual: AnnotationAnonymousViolation { profile: El, axiom: AnnotationAssertion { property: Iri { scheme: \"http\", authority: Some(Authority { userinfo: None, host: \"www.w3.org\", host_parsed: RegName(\"www.w3.org\"), port: None }), path: \"/2002/07/owl\", query: None, fragment: Some(\"backwardCompatibleWith\") }, subject: 
- `TestCase-3AWebOnt-2DbackwardCompatibleWith-2D002` (d) QL: QL: expected true, validator says false (Excluded("annotation individual: AnnotationAnonymousViolation { profile: Ql, axiom: AnnotationAssertion { property: Iri { scheme: \"http\", authority: Some(Authority { userinfo: None, host: \"www.w3.org\", host_parsed: RegName(\"www.w3.org\"), port: None }), path: \"/2002/07/owl\", query: None, fragment: Some(\"backwardCompatibleWith\") }, subject: 
- `TestCase-3AWebOnt-2DequivalentClass-2D009` (c) Turtle writer premise: re-map: 1 root(s) refused; first _:b75726e3a6f776c322d636f6e666f726d616e63653a54657374436173652d33415765624f6e742d32446571756976616c656e74436c6173732d32443030393a7072656d6973653a7772697474656e2f6178696f6d2f36_6d30 <http://www.w3.org/2002/07/owl#equivalentClass> _:b75726e3a6f776c322d636f6e666f726d616e63653a54657374436173652d33415765624f6e742d32446571756976616c656e74436c61
- `TestCase-3AWebOnt-2Dmiscellaneous-2D001` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 2 root(s) refused; first <http://www.w3.org/2002/03owlt/miscellaneous/consistent001> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <http://www.w3.org/2002/07/owl#Ontology>: malformed or ambiguous RDF mapping: document has more than one ontology"); Excluded("not an OWL 2 DL ontology document: 1 root(s)
- `TestCase-3AWebOnt-2Dmiscellaneous-2D002` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 61 root(s) refused; first <http://www.w3.org/2002/03owlt/miscellaneous/consistent002#FishCourse> <http://www.w3.org/2000/01/rdf-schema#subClassOf> _:0139: object property declaration required or conflicting: http://www.w3.org/2002/03owlt/miscellaneous/consistent001#hasBody"); Excluded("not an OWL 2 DL ont
- `TestCase-3AWebOnt-2DoneOf-2D004` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 2 root(s) refused; first <http://www.w3.org/2002/03owlt/oneOf/premises004#p> <http://www.w3.org/2000/01/rdf-schema#range> _:02: malformed or ambiguous RDF mapping: compound range requires rdfs:Datatype"); Member)
