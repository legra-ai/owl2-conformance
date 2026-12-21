---
title: Errata
nav_order: 2
permalink: /errata/
---

# Errata: where a check cannot pass by design

The harness reports these as `erratum`, not `fail`. Each is detected from the
input itself (`src/erratum.rs`), never by suppressing a failure message.

## Test cases that contradict the 2012 Recommendations

### Standard prefixes redeclared (36 Functional-Style documents)

[OWL 2 Structural Specification (Second Edition) §3.7](https://www.w3.org/TR/owl2-syntax/#Functional-Style_Syntax)
says an ontology document "MUST NOT declare a prefix name listed in Table 2"
(`rdf:`, `rdfs:`, `xsd:`, `owl:`). The 2009 test documents still contain, for
example, `Prefix(xsd:=<http://www.w3.org/2001/XMLSchema#>)`. owl-functional-codec
follows the Recommendation and refuses these documents with
`ReadError::PrefixDeclaration`. Detection: the document has a `Prefix(` whose
name is one of the four standard prefixes.

### Profile labels that contradict the Profiles grammar

The grammar of each profile is given in its "Profile Specification" section
and in full in
[OWL 2 Profiles §6](https://www.w3.org/TR/owl2-profiles/#Appendix:_Complete_Grammars_for_Profiles).
A profile label covers every ontology of its case
([Conformance §3.1.1.1](https://www.w3.org/TR/owl2-conformance/#Profile_and_Species_Identification_Tests)).
For the cases below the label and the grammar disagree. owl-profile-validator
follows the grammar; its `docs/standards.md` lists the same cases and its
`tests/w3c_profile_labels.rs` pins each verdict. The reported verdict is the
validator's; the erratum explains the disagreement (`src/label_erratum.rs`).

A label that **claims** a profile is refuted by one construct the profile
excludes. Detection: the case is labelled with the profile, the validator
says it is outside, and an ontology of the case has that construct.

| Case | Label | Construct | Normative text |
| --- | --- | --- | --- |
| `WebOnt-description-logic-104`, `WebOnt-I5.26-001`, `WebOnt-I5.26-002`, `WebOnt-Nothing-001` | QL | an assertion about an anonymous individual, such as `ClassAssertion(:B _:x)`; in `WebOnt-Nothing-001` it is `ClassAssertion(owl:Nothing _:x)` | [§3.2.1](https://www.w3.org/TR/owl2-profiles/#Entities_2): "OWL 2 QL does not support anonymous individuals", `Individual := NamedIndividual` |
| `WebOnt-I5.26-001`, `WebOnt-I5.26-002`, `WebOnt-Nothing-001` | EL | the same assertion | [§2.2.1](https://www.w3.org/TR/owl2-profiles/#Entities): "OWL 2 EL does not support anonymous individuals", `Individual := NamedIndividual` |
| `bnode2somevaluesfrom`, `somevaluesfrom2bnode`, `WebOnt-someValuesFrom-003` | EL | a property assertion whose target is an anonymous individual, `ObjectPropertyAssertion(:p :a _:x)`: in the premise of the first case and in the conclusion of the other two | §2.2.1 as above |
| `WebOnt-backwardCompatibleWith-002` | EL, QL | an annotation assertion whose subject is an anonymous individual: `AnnotationAssertion(owl:backwardCompatibleWith _:x <http://www.example.org/>)` | §2.2.1 and §3.2.1 as above. The complete grammars §6.1 (EL) and §6.2 (QL) keep `AnnotationSubject := IRI \| AnonymousIndividual` but, unlike §6.3 (RL), have no `AnonymousIndividual := nodeID` production, so no anonymous individual can be written |
| `Plus-minus-0-plus-disjointness` | EL | a data property assertion with an `xsd:float` value | §2.2.1: "the following datatypes MUST NOT be used in OWL 2 EL: xsd:double, xsd:float, […]" |
| `New-Feature-ReflexiveProperty-001` | RL | `ReflexiveObjectProperty` | [§4.2.5](https://www.w3.org/TR/owl2-profiles/#Axioms_3): the RL `ObjectPropertyAxiom` production does not contain it |

The EL labels of `bnode2somevaluesfrom`, `somevaluesfrom2bnode` and
`WebOnt-someValuesFrom-003` and the EL and QL labels of `WebOnt-Nothing-001`
were later removed on the test-case wiki, after the cases had been approved;
the [archived page of `bnode2somevaluesfrom`](http://web.archive.org/web/20131123212106/http://owl.semanticweb.org/page/Bnode2somevaluesfrom) says "This test is not in OWL EL since it
has a bnode. An earlier misclassification has been corrected after the test
had already been approved." W3C's archive, which the harness runs
([Source](SOURCE.md)), still has them. The authority for each erratum is the
grammar cited in the table; the wiki edit only shows that the test authors
came to the same reading.

A label that **denies** a profile cannot be refuted by one construct: every
axiom of the case must be derivable. These errata are therefore pinned to
the test case. Detection: the case is the one named, it is labelled outside
the profile, the validator says every ontology of it is inside, and the
construct the citation is about is present.

| Case | Label | Construct | Normative text |
| --- | --- | --- | --- |
| `WebOnt-I4.6-004` | not EL | `SameIndividual(:C1 :C2)` (non-conclusion; the premise is `EquivalentClasses(:C1 :C2)`) | [§2.2.5](https://www.w3.org/TR/owl2-profiles/#Axioms): "The assertions in OWL 2 EL […] are the same as in the structural specification"; §6.1 lists `SameIndividual` |
| `Consistent-integer-filler` | not RL | `ClassAssertion(DataAllValuesFrom(:dp xsd:integer) :a)`, beside `SubClassOf(:A DataHasValue(:dp "18"^^xsd:integer))` | §4.2.5 and §6.3: `ClassAssertion := 'ClassAssertion' '(' axiomAnnotations superClassExpression Individual ')'`; [§4.2.3](https://www.w3.org/TR/owl2-profiles/#Class_Expressions_3): `superClassExpression` lists `DataAllValuesFrom` and `DataHasValue`; [§4.2.1](https://www.w3.org/TR/owl2-profiles/#Entities_3) lists `xsd:integer` |
| `Inconsistent-integer-filler` | not RL | `ClassAssertion(DataHasValue(:hasAge "18"^^xsd:integer) :a)` and `ClassAssertion(ObjectComplementOf(:Eighteen) :a)` | §4.2.3: `DataHasValue` is a `subClassExpression` and a `superClassExpression`; `superObjectComplementOf := 'ObjectComplementOf' '(' subClassExpression ')'`; §4.2.5 as above |
| `Functionality-clash` | not EL | `ClassAssertion(DataHasValue(:hasAge "18"^^xsd:integer) :a)` with `FunctionalDataProperty(:hasAge)` | [§2.2.3](https://www.w3.org/TR/owl2-profiles/#Class_Expressions): `ClassExpression` lists `DataHasValue`; §2.2.5: `DataPropertyAxiom` lists `FunctionalDataProperty`; §2.2.1 lists `xsd:integer` |

`New-Feature-IrreflexiveProperty-001` is not an erratum. It is labelled not
QL, and the QL `ObjectPropertyAxiom` production (§3.2.5, §6.2) has no
`IrreflexiveObjectProperty`, although the feature overview of §3.1 lists it.
The validator follows the grammar, so the verdict matches the label.

### `New-Feature-Keys-007` renderings disagree

The Functional-Style non-conclusion is `ClassAssertion(:Man :Peter)` without
`Declaration(Class(:Man))`. The normative RDF/XML non-conclusion declares
`owl:Class rdf:about="Man"`. Detection: the rendering lacks only
declarations that the mapped RDF/XML rendering has.

The Functional-Style premise has `SubClassOf(:Man :Person)`, which the
normative RDF/XML premise does not state. Detection: every axiom the
rendering adds forward-maps to a ground main triple (`:Man rdfs:subClassOf
:Person`) that the RDF/XML graph does not contain.

Profile verdicts are taken on the normative RDF/XML renderings, so they are
not affected.

### RDF/XML renderings that rely on declarations made elsewhere

The RDF/XML conclusion of `New-Feature-ObjectPropertyChain-001` is
`:Stewie :hasAunt :Carol` without declaring `:hasAunt`, which its
Functional-Style conclusion declares. The RDF/XML conclusions of
`New-Feature-ObjectPropertyChain-BJP-003` and `Chain2trans` use a property
that only their premise declares. OWL 2 Conformance parses each ontology of a
test on its own, and the reverse mapping can only type a property from a
declaration (Mapping §3.1.3), so these graphs alone are not OWL 2 DL although
the cases are labelled DL. Detection: the graph's refused roots all map once
the declarations of the premise and of the role's other renderings are
supplied, the renderings then differ only by those declarations (check b),
and only with them do the verdicts match the labels (check d). The verdict
itself stays "not OWL 2 DL"; the erratum explains the disagreement.

### Malformed RDF/XML graphs labelled DL

Each of these graphs fails a pattern of the reverse mapping, so it is not an
OWL 2 DL ontology document. The reported verdict stays "not OWL 2 DL". The
harness repairs the one malformation in a copy of the graph, only to show that
the case's labels then hold (check d) and that the graph then gives the
ontology of the case's other renderings (check b) (`src/graph_repair.rs`).

- **List ending in an IRI** (`New-Feature-Rational-002`, `-003`). The
  `owl:oneOf` list of the `rdfs:Datatype` ends with `rdf:rest
  rdf:resource="http://www.w3.org/1999/02/22-rdf-syntax-ns#"`, the RDF
  namespace IRI, not `rdf:nil`. Every sequence of
  [Mapping §3, Table 3](https://www.w3.org/TR/owl2-mapping-to-rdf/#Mapping_from_RDF_Graphs_to_the_Structural_Specification)
  ends in `rdf:nil`. The Functional-Style rendering
  (`DataOneOf("0.5"^^xsd:decimal "1/2"^^owl:rational)`) shows that a list of
  two literals was meant. owl-rdf-mapping refuses the graph with
  `MappingError::ListTerminator`. Detection: an `rdf:rest` triple whose object
  is an IRI other than `rdf:nil`. Repair: `rdf:nil`. With the repair the graph
  maps to the Functional-Style ontology, so check (b) records the erratum as
  well as check (d).
- **Blank node typed `owl:NamedIndividual`** (`owl2-rl-anonymous-individual`).
  The premise writes `<owl:NamedIndividual>` without `rdf:about`. Mapping
  §3.1.2 Table 7 maps `*:x rdf:type owl:NamedIndividual` only for an IRI
  `*:x`. An anonymous individual needs no declaration (Structural
  Specification §5.6.2), and no other pattern consumes the triple. Detection:
  a blank subject of `rdf:type owl:NamedIndividual`. Repair: drop that triple;
  the property assertion about the anonymous individual remains, as the case
  intends.
- **Blank `owl:oneOf` without `rdf:type owl:Class`** (`owl2-rl-valid-oneof`).
  The premise writes the enumeration as an untyped `rdf:Description`.
  [Mapping §3.2.4, Table 13](https://www.w3.org/TR/owl2-mapping-to-rdf/#Parsing_of_Expressions)
  maps `_:x rdf:type owl:Class . _:x owl:oneOf T(SEQ *:y1 ... *:yn)`, and the
  type triple is part of the pattern. The OWL 1 DL forms without it (Table 18)
  are for a named class `*:x` with `CE(*:x) ≠ ε`, never a blank node. Table 5
  only removes redundant types and adds none. Detection: a blank subject of
  `owl:oneOf` that has no `rdf:type` triple and whose list's first member is
  not a literal. Repair: add `rdf:type owl:Class`.

## Limits of a concrete syntax

Manchester frame declarations are not an erratum. OWL 2 Manchester Syntax
(2012) [§4.2](https://www.w3.org/TR/owl2-manchester-syntax/#Formal_Description_for_Mapping_to_OWL_2_Functional-Style_Syntax)
produces a declaration for every frame, and by the grammar of
[§2.5](https://www.w3.org/TR/owl2-manchester-syntax/#Frames_and_Miscellaneous) some axioms
exist only inside their subject's frame: `SubClassOf:` and `HasKey:` of a
named class in its `Class:` frame, and class and (negative) property
assertions about a named individual in its `Individual:` frame. Checks (b) and
(c) therefore compare a Manchester rendering with the original ontology plus
the declarations of exactly those frame entities (`src/manchester_frames.rs`).
Any other extra declaration, or any other difference, still fails. The two
Manchester (b) errata are the `New-Feature-Keys-007` errata of its Functional
source, reproduced.

### Manchester Syntax has no general class axioms

[Manchester Syntax §2.5](https://www.w3.org/TR/owl2-manchester-syntax/#Frames_and_Miscellaneous):
`SubClassOf:` occurs only in `classFrame`, whose subject is a class IRI, and
`misc` has no subclass form. A subclass axiom whose subclass is a class expression, such as
`SubClassOf(ObjectAllValuesFrom(:r :c) :d)`, has no Manchester form: every
`SubClassOf:` clause belongs to a named class's frame (owl-manchester-codec
README, "Typed errors report forms that Manchester syntax cannot express").
Detection: the writer refuses an axiom that is a `SubClassOf` with a
non-named subclass.

### Manchester annotations need a framed subject

[Manchester Syntax §2.5](https://www.w3.org/TR/owl2-manchester-syntax/#Frames_and_Miscellaneous):
`Annotations:` about an IRI occurs only in an entity frame, and by §4.2 every
frame declares its entity with the frame's kind. An annotation assertion is written in its subject's frame, and a frame
header names an entity kind. When no axiom of the ontology gives the IRI a
kind (no declaration, no assertion or subclass axiom about it), as for an
individual used only inside `ObjectOneOf`, the assertion cannot be written.
Detection: the writer refuses an annotation assertion whose IRI subject no
axiom of the ontology frames. The harness writes every other annotation
assertion right after the axiom that opens its subject's frame.

### Species labels inherited from OWL 1 DL property typing

`WebOnt-SymmetricProperty-003` and `WebOnt-InverseFunctionalProperty-001`
are labelled not DL (and so in no profile) by explicit negative assertions in
the manifest. Their RDF/XML graphs type a property only as
`owl:SymmetricProperty` or `owl:InverseFunctionalProperty`. OWL 1 DL required
an explicit `owl:ObjectProperty` triple, but OWL 2 adds it for backward
compatibility (Mapping §3.1.2, Table 6), so OWL 2 reads both graphs as DL
ontologies. Detection: a negative label disagrees with the validator, and an
RDF/XML graph with an ontology header types some property with
`owl:InverseFunctionalProperty`, `owl:TransitiveProperty` or
`owl:SymmetricProperty` without `owl:ObjectProperty`. Graphs without a header
are excluded, because they are not OWL 2 DL ontology documents for another
reason.

### DL label on a graph without an ontology header

`WebOnt-I5.5-005` is labelled DL, but neither its premise nor its conclusion
RDF/XML graph has an `owl:Ontology` header, and Mapping §3.1.2 requires
exactly one. The graphs are therefore not OWL 2 DL ontology documents.
Detection: the reverse mapping ends with a missing-header refusal, and once an
anonymous header is added the graph maps and its verdicts match the labels.
The reported verdict stays "not OWL 2 DL".
