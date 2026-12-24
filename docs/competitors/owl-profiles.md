---
title: OWL 2 profile validation
parent: Comparison with other tools
nav_order: 11
permalink: /competitors/owl-profiles/
---

# OWL 2 profile validation

Our codec: `owl-profile-validator` (first row of every table).

## Rust implementations

### Identity

| Implementation | Lang | Latest | Released | Versions (all / 2025-26) | Licence | Role | MSRV / maintenance |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **owl-profile-validator (ours)** | Rust 2024 | 0.0.14 (audited 0.0.13) | 2026-12-18 | 14 / 14 (survey: 0.0.9) | Apache-2.0 | validator: OWL 2 DL global restrictions + EL/QL/RL | 1.99.1; active |
| horned-profile | Rust 2024 | 7.1.0 | 2026-12-15 | 6 / 6 | LGPL-3.0 | validator for DL, EL, QL, RL over a horned-owl ontology (`check`, `conformant_profiles`); CLI `horned profile` in horned-bin | active, released in lockstep with horned-owl (added 3.0.0, "rejects more ontologies" in 7.0.0); crate docs flag "genuine unverified-recall caveats" for `ql`/`rl` (`src/lib.rs:1-7`) |
| ontologos-profile | Rust 2024 | 1.1.4 | 2026-07-13 | 17 / 17 | MIT OR Apache-2.0 | detector: most specific profile EL/RL/QL/DL from a construct set + diagnostics | 1.88; repo eddiethedean/ontologos last pushed 2026-07-28 |
| ontomark-reason (over whelk-el) | Rust | 0.1.2 | 2026-10-12 | n/a | MIT OR Apache-2.0 | EL-only conservative profile check with named refusals (README); portable/wasm | active (ontomark repo pushed 2026-12-04) |
| whelk-el | Rust | 0.1.1 | 2026-10-11 | n/a | MIT OR Apache-2.0 | EL reasoner "derived from Whelk and whelk-rs" (replaces the survey's `whelk`); README: not a complete EL implementation, use ontomark-reason for the profile check | |
| snomed-classify | Rust | 0.62.0 | 2026-12-16 | n/a | multi | EL classifier for SNOMED axioms; no general validator | |
| rustdl / owl-dl-reasoner / owl-dl-core | Rust 2024 | 0.7.0 | 2026-12-17 | 23-28 | Apache-2.0 OR MIT | SROIQ reasoner on horned-owl; `flag_out_of_profile_uses` (owl-dl-core `nonsimple.rs:1457`) is a reasoner-internal helper, not a profile validator | active |
| howl-reasoner (bindings), growl (bindings), reasonable / pyreasonable | Rust | 0.8.3 / 0.10.2 / 0.5.0-a2 | 2026-12 / 2026-11 / 2026-11 | | Apache-2.0 / Apache-2.0 / BSD-3-Clause | EL++/SRIQ, RL reasoners; no standalone profile conformance reporter found | |
| horned-structural | Rust | 0.1.0 | 2026-12-15 | 1 | LGPL-3.0 | "sound but far from complete" hierarchy reasoner; counts ignored axioms; not a validator | |
| Not Rust (from survey, unchanged; outside this survey's scope) | | | | | | OWLAPI `OWL2*Profile`, ELK, stain/profilechecker | |

### Features

| Implementation | Async API | Streaming model | Bounded memory | Profiles covered; spec | Diagnostics | Lenient vs strict | Positions | `Send` | no_std / WASM |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **ours** | async check functions + async stream-driven global rules (`ClosureCheck`, `futures-core`) | global checks pull the imports closure one axiom at a time from an async stream; per-name state, not axioms | work budget per global check; state per name, not per axiom | OWL 2 DL syntax restrictions (§§2.4, 3.1, 5.1-5.8, 9.5, 11.1, 11.2) + Profiles §2.2 EL, §3.2 QL, §4.2 RL; known abstention: QL irreflexivity (README) | typed diagnostics borrowing the offending axiom part; owned diagnostic naming axiom stream position for global rules; per-spec-clause test mapping table (README "Specification audit") | n/a (checker) | axiom index in stream, not text offsets | `Send + Sync` bounds on `ClosureCheck` impls (`src/annotation_declarations.rs:65`) | no (async runtime-agnostic: futures-core only) |
| horned-profile | none (sync) | none: needs a complete in-memory `Ontology` | none | DL (declaration/punning, regularity, simple roles, datatypes), EL, QL, RL; 20+ `Violation` variants, some "currently unconstructed" | `ProfileReport { violations }` with offending `AnnotatedComponent` | n/a | axiom values only | n.s. (`Rc` default) | none |
| ontologos-profile | none | none (in-memory `ontologos_core::Ontology`) | n.s. | classifies to **one** of EL/RL/QL/DL from mapped TBox constructs; any `Datatype` construct -> DL (`detect.rs:50-52`); not the spec's grammar-by-position checks | `ProfileDiagnostic{construct, message}` (no axiom id) | n/a | none | n.s. | n.s. |
| ontomark-reason | none | none | none | EL only | refusals name construct + axiom | n/a | n/a | n.s. | wasm32-unknown-unknown (README) |

## Compliance, measured

Run by `tests/competitors` on the same pinned W3C fixtures for every row.

<!-- compliance:profile -->
| Implementation | Version | DL verdict | EL verdict | QL verdict | RL verdict |
| --- | --- | --- | --- | --- | --- |
| **owl-profile-validator** (ours) | 0.0.32 | 346 / 355 | 342 / 355 | 348 / 355 | 347 / 355 |
| horned-profile | 7.1.0 | 286 / 355 | 289 / 355 | 299 / 355 | 288 / 355 |
<!-- /compliance:profile -->

### Where the two validators disagree

The table counts how often each validator agrees with the test case's label.
This section compares the two validators with each other, owl-profile-validator
0.0.32 and horned-profile 7.1.0, and checks every difference against the W3C
text. Each of the 355 cases asks four questions (DL, EL, QL, RL), 1,420 in all.
The two answer 1,163 of them the same way and differ on 185, in 61 cases.
For 72 questions (18 cases) there is no answer to compare, because
horned-owl's RDF/XML reader stops with an error before horned-profile runs.

In all 185 differences the W3C text supports our answer. Most come from how
the file is turned into an ontology, not from the profile rules themselves:

| Questions | Our answer | horned-profile | W3C text |
| ---: | --- | --- | --- |
| 126 (35 cases) | outside: the file does not say which ontology it is (it has no *ontology header*) | inside | [Mapping §3.1.2](https://www.w3.org/TR/owl2-mapping-to-rdf/#Parsing_of_the_Ontology_Header_and_Declarations), on the header patterns: "It MUST be possible to match exactly one such pattern to G in exactly one way." horned-profile judges the axioms and does not report a missing header |
| 41 (15 cases) | inside | outside: "too few operands" | An `owl:intersectionOf` or `owl:unionOf` list with one member, as OWL 1 files may have. [Mapping §3.2.4, Table 15](https://www.w3.org/TR/owl2-mapping-to-rdf/#Parsing_of_Expressions) reads it as that one member, `CE(y)`, so no intersection with one operand is left |
| 12 (6 cases) | outside: some statements cannot be read as OWL 2 DL | inside | Mapping §3.2.5: "At the end of this process, the graph G MUST be empty." Each case is explained in [Errata](../../ERRATA.md): `New-Feature-ObjectPropertyChain-001` and `-BJP-003`, `New-Feature-Rational-002` and `-003`, `owl2-rl-anonymous-individual`, `owl2-rl-valid-oneof` |
| 2 (`WebOnt-backwardCompatibleWith-002`: EL, QL) | outside | inside | An annotation on an individual without a name. [Profiles §2.2.1](https://www.w3.org/TR/owl2-profiles/#Entities) and [§3.2.1](https://www.w3.org/TR/owl2-profiles/#Entities_2): EL and QL do "not support anonymous individuals" |
| 1 (`New-Feature-IrreflexiveProperty-001`: QL) | outside | inside | The QL grammar ([Profiles §3.2.5](https://www.w3.org/TR/owl2-profiles/#Axioms_2)) has no `IrreflexiveObjectProperty`. The overview in §3.1 does list it; the grammar and the test label decide |
| 1 (`New-Feature-TopObjectProperty-001`: RL) | outside | inside | [Profiles §4.2.1](https://www.w3.org/TR/owl2-profiles/#Entities_3): "OWL 2 RL does not support the predefined object and data properties owl:topObjectProperty, […]" |
| 1 (`owl2-rl-invalid-owlreal`: RL) | outside | inside | Profiles §4.2.1: "The owl:real and owl:rational datatypes MUST NOT be used in OWL 2 RL." |
| 1 (`WebOnt-I5.8-008`: RL) | inside | outside: "not a legal RL data range" | Profiles §4.2.1 lists `xsd:unsignedInt` among the RL datatypes |

### Evidence

- ours: `owl-profile-validator-0.0.13/README.md` ("In one paragraph", "Specification audit" table, "Known abstention"), `src/scan.rs:81` (`ClosureCheck`), `src/annotation_declarations.rs:65`; crates.io API (0.0.14 published 2026-12-18; sources read at 0.0.13).
- horned-profile: `horned-profile-7.1.0/README.md`, `src/lib.rs:1-67,95-240`; `releases.md` v3.0.0, v7.0.0 ("rejects more ontologies"); horned-bin `Cargo.toml:77` (`horned-profile` bin).
- ontologos-profile: `src/lib.rs:56-95`, `src/detect.rs:15-80`, `src/rules/{el,ql,rl,dl}.rs`.
- ontomark-reason: `README.md:1-30`; whelk-el `README.md:14-30`; rustdl `README.md`; horned-structural `README.md`.
- crates.io queries: "owl profile", "owl 2 el", "owl 2 rl", "owl 2 ql" returned no other validator.

### Corrections to the 2026-12-17 survey

- `whelk` (0.2.0) is a Unix shell; the real Rust OWL EL reasoner is `whelk-el` 0.1.1 (2026-10-11), derived from Scala Whelk and `whelk-rs`.
- `horned-profile` 7.1.0 is indeed an EL/QL/RL/DL checker (the survey's "(?)" for horned-bin profile tooling resolves to `horned-profile` + `horned profile` CLI).
- New ones: `ontologos-profile` (construct-set detector, coarse), `ontomark-reason` (EL refusal-reporting check). `rustdl`/`owl-dl-*` are reasoners, not validators. `ontocore-*`/`ontoindex-*`/`strixonomy-*` parsers contain no profile logic (they wrap oxigraph + fastobo).
- Our crate is 0.0.13/0.0.14, not 0.0.9.

## Non-Rust baselines (not run here)

### Identity

| Impl | Lang | Latest | Released | Licence | In competitor-watch | Status |
|---|---|---|---|---|---|---|
| OWLAPI profiles (`org.semanticweb.owlapi.profiles`) | Java | 5.5.1 | 2024-09-07 | LGPL-3.0 or Apache-2.0 | no (our owl-profile-validator has NO competitor-watch workflow) | maintained |
| ROBOT `validate-profile` | Java | 1.9.11 | 2026-10-01 | BSD-3-Clause | no | active |
| ELK reasoner | Java | 0.6.0 | 2024-05-24/25 | Apache-2.0 | no | slow (repo pushed 2026-06-13) |
| HermiT | Java | 1.4.5.519 (Maven org.semanticweb.hermit) | 2020-02-18 | LGPL-3.0+ (source header) | no | Maven dormant; fork ignazio1977/hermit-reasoner pushed 2026-11-01 |
| Openllet (Pellet fork) | Java | 2.6.5 | 2019-09-27 | ? (repo NOASSERTION) | no | dormant (repo pushed 2025-08-04) |
| Pellet (Stardog) | Java | - | - | AGPL / commercial | no | dormant (pushed 2017-01-05) |
| Owlready2 | Python | 0.51 | 2026-06-22 | LGPL-3.0+ | no | active; no profile checker stated |
| horned-profile (Rust) | Rust | 7.1.0 | see Rust implementations | ? | no | measured above |

### Features

| Impl | Async | Streaming | Bounded memory | Coverage | Prefix/base | Recovery | Typed errors | Send | WASM |
|---|---|---|---|---|---|---|---|---|---|
| OWLAPI profiles | no | walks whole in-memory ontology (`OWLOntologyProfileWalker`) | unbounded | `OWL2Profile`, `OWL2DLProfile`, `OWL2ELProfile`, `OWL2QLProfile`, `OWL2RLProfile`, `Profiles` enum incl. OWL2_FULL (changelog lines 239,355,446 "Fix OWL 2 Full Profile") | n/a | reports ALL violations (`OWLProfileReport`) not fail-fast | typed `OWLProfileViolation` classes (`profiles/violations/`) with axiom/entity, no source position | n/a | no |
| ROBOT validate-profile | CLI | OWLAPI | unbounded | EL, DL, RL, QL, Full; report file (robot.obolibrary.org/validate-profile) | - | full report | text report | n/a | no |
| ELK | no | EL reasoner; loads axioms via OWLAPI/own loader | unbounded | OWL 2 EL reasoning (README line 6); silently ignores non-EL axioms with warnings (?) - not a validator | - | ignore + warn (?) | - | n/a | no |
| HermiT | no | - | unbounded | "conformant OWL 2 DL reasoner" (README line 1); rejects non-DL input (?) | - | - | - | n/a | no |

### Published reports

| Impl | Result |
|---|---|
| all | no published report; EL/QL/RL profile test cases are in the OWL 2 test-case repo (<https://www.w3.org/TR/owl2-conformance/>), per-tool results not retrievable (see [OWL Functional-Style Syntax](owl-functional.md)). OWLAPI `contract/` tests exist but publish no pass count. |

### Evidence

<https://github.com/owlcs/owlapi> tree `api/src/main/java/org/semanticweb/owlapi/profiles` (OWL2DLProfile, OWL2ELProfile, OWL2QLProfile, OWL2RLProfile, OWL2Profile, Profiles, violations/); <http://robot.obolibrary.org/validate-profile> ("validate an input ontology against a profile (EL, DL, RL, QL, and Full)"); ELK README lines 1-12; HermiT README line 1 + licence header lines 6-7; Maven metadata: HermiT lastUpdated 20200218, openllet-owlapi lastUpdated 20190927, elk-owlapi 20240524.
`?` unverified.
