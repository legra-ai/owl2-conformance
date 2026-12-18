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

### `New-Feature-ReflexiveProperty-001` labelled OWL 2 RL

The case is labelled `test:profile test:RL` but its premise contains
`ReflexiveObjectProperty`, which the OWL 2 RL grammar
([Profiles §4.2.5](https://www.w3.org/TR/owl2-profiles/#Axioms_3)) does not contain.
owl-profile-validator reports `ExcludedKind(ReflexiveObjectProperty)`.
Detection: an RL-labelled case whose ontology has a `ReflexiveObjectProperty`
axiom.

### `TestCase:WebOnt-description-logic-104` labelled OWL 2 QL

The premise asserts `ClassAssertion(:Unsatisfiable _:x)` about an anonymous
individual. [Profiles §3.2.1](https://www.w3.org/TR/owl2-profiles/#Entities_2):
"OWL 2 QL does not support anonymous individuals" (`Individual :=
NamedIndividual`). Detection: a QL-labelled case whose ontology has an
assertion with an anonymous individual operand.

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

## A conflict inside the Recommendation

### OWL 2 QL and irreflexive properties (`New-Feature-IrreflexiveProperty-001`)

[OWL 2 Profiles §3.1](https://www.w3.org/TR/owl2-profiles/#Feature_Overview_2)
lists "irreflexive properties (IrreflexiveObjectProperty)" among the OWL 2 QL
features, but the normative QL grammar (§3.2.5 and §6.2) omits
`IrreflexiveObjectProperty`. owl-profile-validator deliberately abstains on
this form for QL (see its README); the approved test follows the grammar and
labels the case not-QL. Detection: a case labelled not-QL whose ontology has
an `IrreflexiveObjectProperty` axiom.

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
