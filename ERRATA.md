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

### `New-Feature-Keys-007` Functional rendering omits a declaration

The Functional-Style non-conclusion is `ClassAssertion(:Man :Peter)` without
`Declaration(Class(:Man))`. The normative RDF/XML non-conclusion declares
`owl:Class rdf:about="Man"`. The undeclared class is outside OWL 2 DL
(§5.8.1), so the DL and EL verdicts on the Functional rendering disagree with
the labels, which were computed from the RDF/XML.

## A conflict inside the Recommendation

### OWL 2 QL and irreflexive properties (`New-Feature-IrreflexiveProperty-001`)

[OWL 2 Profiles §3.1](https://www.w3.org/TR/owl2-profiles/#Feature_Overview_2)
lists "irreflexive properties (IrreflexiveObjectProperty)" among the OWL 2 QL
features, but the normative QL grammar (§3.2.5 and §6.2) omits
`IrreflexiveObjectProperty`. owl-profile-validator deliberately abstains on
this form for QL (see its README); the approved test follows the grammar and
labels the case not-QL.

## A limit of a concrete syntax

### Manchester entity frames declare their entity (32 round trips)

In Manchester Syntax every assertion about an individual is written in an
`Individual:` frame, and a frame declares its entity. An ontology that asserts
facts about an individual without declaring it therefore gains a
`Declaration(NamedIndividual(..))` after a Manchester round trip. Detection:
the re-read ontology contains every original axiom, and every extra axiom is a
declaration.
