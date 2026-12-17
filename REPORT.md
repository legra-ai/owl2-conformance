Approved test cases: 355

Columns: pass / total | fail | erratum | blocked

## (a) Parse, per syntax

| Syntax | Result |
| --- | --- |
| Functional | 42 / 78 | 0 | 36 | 0 |
| RDF/XML | 486 / 486 | 0 | 0 | 0 |

## (b) Renderings agree

| All roles | 39 / 42 | 1 | 2 | 0 |

## (c) Writer round trip, per syntax

| Writer | Result |
| --- | --- |
| Functional | 366 / 366 | 0 | 0 | 0 |
| OWL/XML | 366 / 366 | 0 | 0 | 0 |
| RDF/XML | 486 / 486 | 0 | 0 | 0 |
| Turtle | 486 / 486 | 0 | 0 | 0 |
| Manchester | 230 / 366 | 0 | 136 | 0 |

## (d) Profile verdicts, per label

| Label | Result |
| --- | --- |
| DL | 292 / 355 | 43 | 20 | 0 |
| EL | 301 / 355 | 34 | 20 | 0 |
| QL | 308 / 355 | 24 | 23 | 0 |
| RL | 303 / 355 | 31 | 21 | 0 |

## Errata (see ERRATA.md)

- 116: test document redeclares a standard prefix (forbidden by OWL 2 Syntax 2012 §3.7)
- 130: Manchester entity frames declare their entity (syntax limit)
- 5: Manchester syntax cannot express a general class axiom (syntax limit)
- 1: Manchester syntax cannot frame an annotation about an IRI of unknown kind (syntax limit)
- 1: test labels RL but uses ReflexiveObjectProperty (excluded by OWL 2 Profiles 2012 §4.2.5)
- 1: OWL 2 Profiles 2012 lists QL irreflexivity in §3.1 but its grammar omits it; validator abstains
- 2: test labels QL but asserts an anonymous individual (excluded by OWL 2 Profiles 2012 §3.2.1)
- 1: a rendering omits a declaration its normative RDF/XML rendering has
- 1: a rendering has an axiom its normative RDF/XML rendering lacks

## Blocked checks


## Not applicable (not counted)

- 444: single rendering, nothing to compare

## Failures

- `Chain2trans` (d) DL: DL: expected true, validator says false (Member; Excluded("not an OWL 2 DL ontology document: 1 root(s) refused; first <http://example.org/#p> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <http://www.w3.org/2002/07/owl#TransitiveProperty>: object property declaration required or conflicting: http://example.org/#p"))
- `Chain2trans` (d) EL: EL: expected true, validator says false (Member; Excluded("not an OWL 2 DL ontology document: 1 root(s) refused; first <http://example.org/#p> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <http://www.w3.org/2002/07/owl#TransitiveProperty>: object property declaration required or conflicting: http://example.org/#p"))
- `Chain2trans` (d) RL: RL: expected true, validator says false (Member; Excluded("not an OWL 2 DL ontology document: 1 root(s) refused; first <http://example.org/#p> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <http://www.w3.org/2002/07/owl#TransitiveProperty>: object property declaration required or conflicting: http://example.org/#p"))
- `New-2DFeature-2DBottomDataProperty-2D001` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 1 root(s) refused; first <http://example.org/i> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> _:02: object property declaration required or conflicting: http://www.w3.org/2002/07/owl#bottomDataProperty"))
- `New-2DFeature-2DBottomDataProperty-2D001` (d) EL: EL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 1 root(s) refused; first <http://example.org/i> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> _:02: object property declaration required or conflicting: http://www.w3.org/2002/07/owl#bottomDataProperty"))
- `New-2DFeature-2DBottomObjectProperty-2D001` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 1 root(s) refused; first <http://example.org/i> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> _:02: object property declaration required or conflicting: http://www.w3.org/2002/07/owl#bottomObjectProperty"))
- `New-2DFeature-2DBottomObjectProperty-2D001` (d) EL: EL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 1 root(s) refused; first <http://example.org/i> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> _:02: object property declaration required or conflicting: http://www.w3.org/2002/07/owl#bottomObjectProperty"))
- `New-2DFeature-2DObjectPropertyChain-2D001` (b) conclusion: RDF/XML does not map to OWL: 1 root(s) refused; first <http://example.org/Stewie> <http://example.org/hasAunt> <http://example.org/Carol>: object property declaration required or conflicting: http://example.org/hasAunt
- `New-2DFeature-2DObjectPropertyChain-2D001` (d) DL: DL: expected true, validator says false (Member; Excluded("not an OWL 2 DL ontology document: 1 root(s) refused; first <http://example.org/Stewie> <http://example.org/hasAunt> <http://example.org/Carol>: object property declaration required or conflicting: http://example.org/hasAunt"))
- `New-2DFeature-2DObjectPropertyChain-2D001` (d) EL: EL: expected true, validator says false (Member; Excluded("not an OWL 2 DL ontology document: 1 root(s) refused; first <http://example.org/Stewie> <http://example.org/hasAunt> <http://example.org/Carol>: object property declaration required or conflicting: http://example.org/hasAunt"))
- `New-2DFeature-2DObjectPropertyChain-2D001` (d) RL: RL: expected true, validator says false (Member; Excluded("not an OWL 2 DL ontology document: 1 root(s) refused; first <http://example.org/Stewie> <http://example.org/hasAunt> <http://example.org/Carol>: object property declaration required or conflicting: http://example.org/hasAunt"))
- `New-2DFeature-2DObjectPropertyChain-2DBJP-2D003` (d) DL: DL: expected true, validator says false (Member; Excluded("not an OWL 2 DL ontology document: 1 root(s) refused; first <http://example.org/a> <http://example.org/p> <http://example.org/c>: object property declaration required or conflicting: http://example.org/p"))
- `New-2DFeature-2DObjectPropertyChain-2DBJP-2D003` (d) EL: EL: expected true, validator says false (Member; Excluded("not an OWL 2 DL ontology document: 1 root(s) refused; first <http://example.org/a> <http://example.org/p> <http://example.org/c>: object property declaration required or conflicting: http://example.org/p"))
- `New-2DFeature-2DObjectPropertyChain-2DBJP-2D003` (d) RL: RL: expected true, validator says false (Member; Excluded("not an OWL 2 DL ontology document: 1 root(s) refused; first <http://example.org/a> <http://example.org/p> <http://example.org/c>: object property declaration required or conflicting: http://example.org/p"))
- `New-2DFeature-2DRational-2D002` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 1 root(s) refused; first <http://example.org/a> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> _:02: malformed or ambiguous RDF mapping: required mapping triple missing"))
- `New-2DFeature-2DRational-2D003` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 1 root(s) refused; first <http://example.org/a> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> _:02: malformed or ambiguous RDF mapping: required mapping triple missing"))
- `New-2DFeature-2DTopObjectProperty-2D001` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 1 root(s) refused; first <http://example.org/i> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> _:02: object property declaration required or conflicting: http://www.w3.org/2002/07/owl#topObjectProperty"))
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
- `TestCase-3AWebOnt-2DI5.26-2D002` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 1 root(s) refused; first _:03 <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> _:B: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DI5.26-2D002` (d) EL: EL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 1 root(s) refused; first _:03 <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> _:B: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DI5.26-2D002` (d) QL: QL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 1 root(s) refused; first _:03 <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> _:B: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DI5.26-2D002` (d) RL: RL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 1 root(s) refused; first _:03 <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> _:B: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DI5.26-2D004` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 1 root(s) refused; first <http://www.w3.org/2002/03owlt/I5.26/consistent004#notB> <http://www.w3.org/2002/07/owl#complementOf> _:B: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DI5.26-2D005` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 2 root(s) refused; first _:B <http://www.w3.org/2002/07/owl#disjointWith> <http://www.w3.org/2002/03owlt/I5.26/consistent005#C>: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DI5.26-2D005` (d) EL: EL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 2 root(s) refused; first _:B <http://www.w3.org/2002/07/owl#disjointWith> <http://www.w3.org/2002/03owlt/I5.26/consistent005#C>: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DI5.26-2D005` (d) QL: QL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 2 root(s) refused; first _:B <http://www.w3.org/2002/07/owl#disjointWith> <http://www.w3.org/2002/03owlt/I5.26/consistent005#C>: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DI5.26-2D005` (d) RL: RL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 2 root(s) refused; first _:B <http://www.w3.org/2002/07/owl#disjointWith> <http://www.w3.org/2002/03owlt/I5.26/consistent005#C>: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DI5.26-2D010` (d) DL: DL: expected false, validator says true (Member; Member)
- `TestCase-3AWebOnt-2DI5.26-2D010` (d) EL: EL: expected false, validator says true (Member; Member)
- `TestCase-3AWebOnt-2DI5.26-2D010` (d) QL: QL: expected false, validator says true (Member; Member)
- `TestCase-3AWebOnt-2DI5.26-2D010` (d) RL: RL: expected false, validator says true (Member; Member)
- `TestCase-3AWebOnt-2DSymmetricProperty-2D002` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 4 root(s) refused; first <http://www.w3.org/2002/03owlt/SymmetricProperty/premises002#equalityOnA> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <http://www.w3.org/2002/07/owl#InverseFunctionalProperty>: object property declaration required or conflicting: http://www.w3.org/2002/03owlt/SymmetricProper
- `TestCase-3AWebOnt-2DTransitiveProperty-2D002` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 4 root(s) refused; first <http://www.w3.org/2002/03owlt/TransitiveProperty/premises002#symProp> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <http://www.w3.org/2002/07/owl#SymmetricProperty>: object property declaration required or conflicting: http://www.w3.org/2002/03owlt/TransitiveProperty/premise
- `TestCase-3AWebOnt-2DbackwardCompatibleWith-2D002` (d) EL: EL: expected true, validator says false (Excluded("annotation individual: AnnotationAnonymousViolation { profile: El, axiom: AnnotationAssertion { property: Iri { scheme: \"http\", authority: Some(Authority { userinfo: None, host: \"www.w3.org\", host_parsed: RegName(\"www.w3.org\"), port: None }), path: \"/2002/07/owl\", query: None, fragment: Some(\"backwardCompatibleWith\") }, subject: 
- `TestCase-3AWebOnt-2DbackwardCompatibleWith-2D002` (d) QL: QL: expected true, validator says false (Excluded("annotation individual: AnnotationAnonymousViolation { profile: Ql, axiom: AnnotationAssertion { property: Iri { scheme: \"http\", authority: Some(Authority { userinfo: None, host: \"www.w3.org\", host_parsed: RegName(\"www.w3.org\"), port: None }), path: \"/2002/07/owl\", query: None, fragment: Some(\"backwardCompatibleWith\") }, subject: 
- `TestCase-3AWebOnt-2DdisjointWith-2D003` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 12 root(s) refused; first _:A <http://www.w3.org/2002/07/owl#disjointWith> _:B: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DdisjointWith-2D003` (d) EL: EL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 12 root(s) refused; first _:A <http://www.w3.org/2002/07/owl#disjointWith> _:B: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DdisjointWith-2D003` (d) QL: QL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 12 root(s) refused; first _:A <http://www.w3.org/2002/07/owl#disjointWith> _:B: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DdisjointWith-2D003` (d) RL: RL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 12 root(s) refused; first _:A <http://www.w3.org/2002/07/owl#disjointWith> _:B: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DdisjointWith-2D004` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 10 root(s) refused; first _:A <http://www.w3.org/2002/07/owl#disjointWith> _:B: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DdisjointWith-2D004` (d) EL: EL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 10 root(s) refused; first _:A <http://www.w3.org/2002/07/owl#disjointWith> _:B: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DdisjointWith-2D004` (d) QL: QL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 10 root(s) refused; first _:A <http://www.w3.org/2002/07/owl#disjointWith> _:B: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DdisjointWith-2D004` (d) RL: RL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 10 root(s) refused; first _:A <http://www.w3.org/2002/07/owl#disjointWith> _:B: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DdisjointWith-2D005` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 4 root(s) refused; first _:A <http://www.w3.org/2002/07/owl#disjointWith> _:D: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DdisjointWith-2D005` (d) EL: EL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 4 root(s) refused; first _:A <http://www.w3.org/2002/07/owl#disjointWith> _:D: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DdisjointWith-2D005` (d) QL: QL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 4 root(s) refused; first _:A <http://www.w3.org/2002/07/owl#disjointWith> _:D: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DdisjointWith-2D005` (d) RL: RL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 4 root(s) refused; first _:A <http://www.w3.org/2002/07/owl#disjointWith> _:D: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DdisjointWith-2D006` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 7 root(s) refused; first _:A <http://www.w3.org/2002/07/owl#disjointWith> _:D: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DdisjointWith-2D006` (d) EL: EL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 7 root(s) refused; first _:A <http://www.w3.org/2002/07/owl#disjointWith> _:D: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DdisjointWith-2D006` (d) QL: QL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 7 root(s) refused; first _:A <http://www.w3.org/2002/07/owl#disjointWith> _:D: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DdisjointWith-2D006` (d) RL: RL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 7 root(s) refused; first _:A <http://www.w3.org/2002/07/owl#disjointWith> _:D: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DdisjointWith-2D007` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 6 root(s) refused; first <http://www.w3.org/2002/03owlt/disjointWith/consistent007#A> <http://www.w3.org/2002/07/owl#disjointWith> _:D: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DdisjointWith-2D007` (d) EL: EL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 6 root(s) refused; first <http://www.w3.org/2002/03owlt/disjointWith/consistent007#A> <http://www.w3.org/2002/07/owl#disjointWith> _:D: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DdisjointWith-2D007` (d) QL: QL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 6 root(s) refused; first <http://www.w3.org/2002/03owlt/disjointWith/consistent007#A> <http://www.w3.org/2002/07/owl#disjointWith> _:D: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DdisjointWith-2D007` (d) RL: RL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 6 root(s) refused; first <http://www.w3.org/2002/03owlt/disjointWith/consistent007#A> <http://www.w3.org/2002/07/owl#disjointWith> _:D: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DdisjointWith-2D008` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 2 root(s) refused; first <http://www.w3.org/2002/03owlt/disjointWith/consistent008#D> <http://www.w3.org/2002/07/owl#disjointWith> _:B: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DdisjointWith-2D008` (d) EL: EL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 2 root(s) refused; first <http://www.w3.org/2002/03owlt/disjointWith/consistent008#D> <http://www.w3.org/2002/07/owl#disjointWith> _:B: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DdisjointWith-2D008` (d) QL: QL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 2 root(s) refused; first <http://www.w3.org/2002/03owlt/disjointWith/consistent008#D> <http://www.w3.org/2002/07/owl#disjointWith> _:B: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DdisjointWith-2D008` (d) RL: RL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 2 root(s) refused; first <http://www.w3.org/2002/03owlt/disjointWith/consistent008#D> <http://www.w3.org/2002/07/owl#disjointWith> _:B: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DdisjointWith-2D009` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 2 root(s) refused; first <http://www.w3.org/2002/03owlt/disjointWith/consistent009#D> <http://www.w3.org/2002/07/owl#disjointWith> _:B: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DdisjointWith-2D009` (d) EL: EL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 2 root(s) refused; first <http://www.w3.org/2002/03owlt/disjointWith/consistent009#D> <http://www.w3.org/2002/07/owl#disjointWith> _:B: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DdisjointWith-2D009` (d) QL: QL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 2 root(s) refused; first <http://www.w3.org/2002/03owlt/disjointWith/consistent009#D> <http://www.w3.org/2002/07/owl#disjointWith> _:B: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DdisjointWith-2D009` (d) RL: RL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 2 root(s) refused; first <http://www.w3.org/2002/03owlt/disjointWith/consistent009#D> <http://www.w3.org/2002/07/owl#disjointWith> _:B: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2DequivalentClass-2D009` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 3 root(s) refused; first _:a <http://www.w3.org/2002/07/owl#equivalentClass> _:b: unsupported OWL/RDF structure: predicate on structural node"))
- `TestCase-3AWebOnt-2Dmiscellaneous-2D001` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 2 root(s) refused; first <http://www.w3.org/2002/03owlt/miscellaneous/consistent001> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <http://www.w3.org/2002/07/owl#Ontology>: malformed or ambiguous RDF mapping: document has more than one ontology"); Excluded("not an OWL 2 DL ontology document: 1 root(s)
- `TestCase-3AWebOnt-2Dmiscellaneous-2D002` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 61 root(s) refused; first <http://www.w3.org/2002/03owlt/miscellaneous/consistent002#FishCourse> <http://www.w3.org/2000/01/rdf-schema#subClassOf> _:0139: object property declaration required or conflicting: http://www.w3.org/2002/03owlt/miscellaneous/consistent001#hasBody"); Excluded("not an OWL 2 DL ont
- `TestCase-3AWebOnt-2DoneOf-2D004` (d) DL: DL: expected true, validator says false (Excluded("not an OWL 2 DL ontology document: 2 root(s) refused; first <http://www.w3.org/2002/03owlt/oneOf/premises004#p> <http://www.w3.org/2000/01/rdf-schema#range> _:02: malformed or ambiguous RDF mapping: compound range requires rdfs:Datatype"); Member)
