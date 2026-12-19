---
title: JSON-LD
parent: Comparison with other tools
nav_order: 4
permalink: /competitors/json-ld/
---

# JSON-LD

Our codec: `rdf-jsonld-codec` (first row of every table).

## Rust implementations

### Identity

| Implementation | Lang | Latest | Released | Versions (all / 2025-26) | Licence | In our competitor-watch | MSRV / maintenance |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **rdf-jsonld-codec (ours)** | Rust 2024 | 0.0.1 | 2026-12-17 | 1 / 1 | Apache-2.0 | n/a (own bench vs oxjsonld 0.2.8, README "Performance") | 1.99.1; active, first release (survey said "unpublished": wrong) |
| oxjsonld | Rust | 0.2.8 | 2026-12-09 | 13 / 13 | MIT OR Apache-2.0 | yes | 1.87; active (oxigraph repo pushed 2026-12-14) |
| json-ld (T. Haudebourg) | Rust | 0.23.0 | 2026-11-17 | 37 / 4 | MIT/Apache-2.0 | yes | 1.96.0; active (repo pushed 2026-11-17). Older split crates `json-ld-core/-syntax/-expansion/...` stay at 0.21.4 (2026-02-19); `json-ld-next*` 0.22.0 (2026-08-04) are a parallel line |
| sophia_jsonld | Rust 2024 | 0.10.0 | 2026-05-19 | 12 / 1 | Apache-2.0 / CECILL-B | yes | n.s.; depends on **json-ld 0.15.1** (old), not 0.23 |
| jsonld + jsonld-core/-expansion/-compaction/-syntax/... (mskvarc fork of json-ld) | Rust 2024 | 0.30.1 | 2026-12-17 | 20 / 20 | MIT OR Apache-2.0 | no | 1.96; self-declared "experimental", API unstable (README status) |
| oxixml-jsonld (COOLJAPAN OxiXML, "replaces oxjsonld") | Rust 2024 | 0.1.3 | 2026-12-08 | 3 / 3 | Apache-2.0 | no | 1.85; active |
| umf-json-ld (+ -core/-syntax/... companions) | Rust 2021 | 0.21.5 | 2026-11-30 | 2 / 2 | MIT OR Apache-2.0 | no | 1.83; **republished snapshot of json-ld 0.21.4 for the UMF registry** (UMF-SOURCE-PROVENANCE.txt), not an independent implementation |
| rdf-reader-jsonld / rdf-writer-jsonld (RDF.rs) | Rust 2024 | 0.5.0 | 2026-10-04 | 6 / 6 | Unlicense | no | 1.97; "under heavy construction"; thin wrappers over oxjsonld/sophia_jsonld (Cargo deps) |
| rdftk_io (`json-ld` feature) | Rust 2021 | 0.3.4 | 2026-06-20 | 16 / 1 | MIT | no (survey listed it for JSON-LD: it does **not** implement it) | module is an empty stub; README table lists JSON-LD as "TBD" |
| rudof_jsonld | Rust 2024 | 0.3.49 | 2026-12-13 | 2 / 2 | MIT OR Apache-2.0 | no | extracts JSON-LD from HTML `<script>` only (HTML content algorithms); not a document parser |
| ojak-jsonld | Rust | 0.1.1 | 2026-12-05 | n/a | MIT | no | 1.95; `no_std`; expansion/compaction over bundled contexts + URDNA2015 N-Quads; no remote contexts |
| ikigai-jsonld, oxilite-jsonld | Rust | 0.6.0 / 0.10.0 | 2026-12-02 / 2026-11-03 | - | MIT OR Apache-2.0 (both) | no | wrappers over `json-ld` crate (ikigai: expand/compact/flatten ops; oxilite: store verbatim + `json-ld` toRdf) |
| Dormant/not codecs (one line) | | | | | | | `veyrheim-jsonld` 0.0.0 (crates.io tarball unreadable/empty), `swls-lang-jsonld` (LSP tooling over rowan), `cbor-ld` (CBOR-LD), `toon-ld`, `mif-frontmatter`, `ontomark-compile` (emits JSON-LD, no parser) |

### Features

| Implementation | Async API | Streaming model | Bounded memory | Read/Write; spec versions | Prefix / base | Lenient vs strict | Error positions | `Send` futures | no_std / WASM |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **ours** | Tokio `AsyncRead`/`AsyncWrite` only; no sync twin | back-pressured async pull (`next_quad`); retains one top-level item (or one `@graph` member in `InputForm::Streaming`) | `ReadLimits`: nesting, token size, retained item, active-context terms, remote-context chain, bnode labels; byte cap + max quads; writer per-item byte limit | R: JSON-LD 1.0/1.1 toRdf (Expansion + Deserialize to RDF, `rdfDirection`, `expandContext`, JCS, generalized RDF); W: fromRdf-style expanded-array writer (`@type`/`@list` folding via indexed cursors). **No compaction/flatten.** 1.2 syntax = target only; RDF 1.2 terms refused by writer | base IRI optional; caller bnode scope; writer emits expanded form (no prefix map/`@context` out) | strict only; errors carry spec `JsonLdErrorCode`; read can return quads then fail | JSON byte offset (`invalid JSON at byte N`) + spec error code | n.s. (public traits `DocumentLoader: Send+Sync`, `IndexedCursor: Send`) | no (Tokio) |
| oxjsonld | Tokio via feature `async-tokio` (`for_tokio_async_reader/writer`), plus sync `Read`/`Write`/slice | non-streaming profile **buffers the whole file**; `JsonLdProfile::Streaming` skips buffering "in a few cases" | no hard limits (only `MAX_CONTEXT_RECURSION=8`) | R+W; JSON-LD 1.0/1.1 processing modes (toRdf/fromRdf only; no compact/flatten API); RDF 1.2 under feature `rdf-12` (base direction; JSON literals) | `with_base_iri`; parser exposes `prefixes()`/`base_iri()`; serializer `with_prefix` (writes `@context`) | `.lenient()` opt-in | `TextPosition` range for JSON syntax errors; semantic errors have `JsonLdErrorCode` but no location | n.s. (generic `R`); loader callback is `Send` | n.s. |
| json-ld 0.23 | `async_*` twins of every algorithm (`async fn` in trait); sync wrappers `resolve_sync` | load-whole-document: operates on in-memory `json-syntax` value | none stated; default feature `reqwest` = remote fetch on by default | expand/compact/flatten/toRdf (+ `algorithms`); JSON-LD 1.0 + 1.1 (`JsonLdProcessingMode`); no fromRdf in README; RDF 1.2 n.s. | `RemoteJsonLdDocument` base; no prefix map I/O | warnings + `Lenient<T>` invalid-value tolerance (`core/warning.rs`, `core/lenient.rs`) | `miette` diagnostics via `ext/miette.rs`; positions via json-syntax parse | **not guaranteed**: trait has `#[allow(async_fn_in_trait)]` (processor/mod.rs:274) | n.s. |
| sophia_jsonld | `async_parse_str`; sync path `block_on`s a Tokio runtime (panics with some loaders; parser.rs:41,149) | load-whole-document: result collected into `Vec` (parser.rs:95) | none | R+W; JSON-LD 1.1 API via old json-ld 0.15.1; sophia_api targets RDF 1.2 generic terms, JSON-LD codec n.s. | `JsonLdOptions::with_base/with_no_base`, `with_expand_context`, `with_compact_context` | strict | json-ld errors, no positions? | n.s. | n.s. |
| jsonld (mskvarc) | async algorithms (`.await`), loader trait | load-whole-document | none; `ProcessingCache` never evicts (README Stability) | expand/compact/flatten/toRdf; 1.1 + 1.0 mode; **no fromRdf**, no HTML extraction, no remote-doc negotiation; RDF 1.2 model via `rdfx` (triple terms, dir-lang strings, README:114) | `RemoteDocument` base | strict; negative tests do not yet check error code (README) | context-error location test (`tests/context_error_location.rs`) | **yes, tested** (`tests/send_futures.rs`) | n.s. |
| oxixml-jsonld | `async-tokio` feature mirrors oxjsonld, but async reader does `read_to_end` (parser.rs:306) | load-whole-document | `with_max_nesting_depth` | R+W; full 1.1 API: expand/compact/flatten/toRdf/fromRdf (framing absent); `rdf-12` feature writes `@direction`, triple terms refused | `with_base_iri`; prefixes | `.lenient()` | line/column (0-based) + offset (error.rs:15) | loader `Box<dyn DocumentLoader+Send>`; futures n.s. | n.s. |
| umf-json-ld | `futures`-based async algorithms (json-ld 0.21 line) | load-whole-document | none | 1.0/1.1; same as json-ld 0.21.4 | as json-ld | as json-ld | as json-ld | n.s. | n.s. |
| rdf-reader-jsonld | futures `Stream`, tokio file | delegates to oxjsonld (or sophia) | n.s. | R only | n.s. | n.s. | n.s. | n.s. | `#![no_std]` shell (lib.rs:36) but concrete backends need std |
| rdftk_io | none | none | n/a | **no JSON-LD** (README "TBD") | n/a | n/a | n/a | n/a | n/a |

## Compliance, measured

Run by `tests/competitors` on the same pinned W3C fixtures for every row.

<!-- compliance:jsonld -->
| Implementation | Version | toRdf positive evaluation | toRdf positive syntax | toRdf negative evaluation (rejected) | toRdf negative evaluation (exact error code) | fromRdf round trip | fromRdf round trip (indexed writer, list cell types folded) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **rdf-jsonld-codec** (ours) | 0.0.4 | 346 / 346 | 16 / 16 | 106 / 106 | 106 / 106 | 53 / 54 | 54 / 54 |
| oxjsonld | 0.2.8 | 326 / 346 | 16 / 16 | 102 / 106 | 100 / 106 | 47 / 54 | n/a |
| json-ld | 0.23.0 | 334 / 346 | 16 / 16 | 100 / 106 | n/a | 0 / 54 | n/a |
| sophia_jsonld | 0.10.0 | 336 / 346 | 16 / 16 | 100 / 106 | n/a | 49 / 54 | n/a |
| oxixml-jsonld | 0.1.3 | 341 / 346 | 16 / 16 | 102 / 106 | 100 / 106 | 54 / 54 | n/a |
| rdf-reader-jsonld | 0.5.0 | 295 / 346 | 16 / 16 | 97 / 106 | n/a | n/a | n/a |
| jsonld | 0.30.1 | 340 / 346 | 16 / 16 | 106 / 106 | 106 / 106 | n/a | n/a |
<!-- /compliance:jsonld -->

### Evidence

- ours: `rdf-jsonld-codec-0.0.1/README.md` (streaming form, ReadLimits, JsonLdWriter, offline-context loader, "compaction, flattening ... remain ahead"); `src/json/error.rs:6-10` (byte offsets); `src/context/loader.rs:63` (`DocumentLoader: Send + Sync`); crates.io API (0.0.1, 2026-12-17, Apache-2.0, rust 1.99.1).
- oxjsonld: `oxjsonld-0.2.8/README.md:12-17`; `src/to_rdf.rs:83` (lenient), `:124` (with_profile), `:140` (base), `:227` (tokio reader), `:408` (load_document callback), `:451,:474` (prefixes/base_iri); `src/from_rdf.rs:69` (with_prefix), `:183` (tokio writer); `src/error.rs:62` (location); `src/profile.rs:240` (processing mode); `Cargo.toml:42-48` (features, `rdf-12`); `src/lib.rs:24` (recursion const).
- json-ld: `json-ld-0.23.0/src/processor/mod.rs:232-343` (async_expand/compact/flatten/to_rdf, `resolve_sync`), `:274` (`allow(async_fn_in_trait)`); `Cargo.toml:56-59` (default `reqwest`), `README.md` (in-memory `JsonValue::parse_str` example); `src/core/warning.rs:5`, `src/core/lenient.rs:3`; rust-version 1.96.0.
- sophia_jsonld: `sophia_jsonld-0.10.0/src/parser.rs:41,74,95,101,149`; `Cargo.toml` (`json-ld = 0.15.1`); `src/options.rs:177-323`; `src/serializer.rs`.
- jsonld: `jsonld-0.30.1/README.md` ("Status: experimental", Conformance table 385/244/58/465 run, "Stability", `rdfx` RDF 1.2 row at :114); `tests/send_futures.rs:1-30`.
- oxixml-jsonld: `oxixml-jsonld-0.1.3/README.md` (API coverage, framing absent, rdf-12 text); `src/parser.rs:58-107,148,163,175,306`; `src/error.rs:15-16,274`.
- umf-json-ld: `UMF-SOURCE-PROVENANCE.txt` ("carries json-ld 0.21.4").
- rdf-reader-jsonld: `Cargo.toml` deps (oxjsonld, sophia_jsonld); `src/lib.rs:36`. rdftk_io: `rdftk_io-0.3.4/README.md:25`, `src/json_ld/writer.rs` (26 lines, empty), `src/lib.rs:22`.
- rudof_jsonld / ojak-jsonld / ikigai / oxilite: each README.
- Maintenance: `gh api repos/<owner>/<repo>` pushed_at/archived (none archived): timothee-haudebourg/json-ld 2026-11-17, pchampin/sophia_rs 2026-12-09, mskvarc/jsonld 2026-12-17, cool-japan/oxixml 2026-12-08.

### Corrections to the 2026-12-17 survey

- rdf-jsonld-codec **is published** (0.0.1, 2026-12-17), not "unpublished".
- Add as real json-ld implementations missing from the survey: `jsonld` 0.30 family (a fork of json-ld, not a rename), `oxixml-jsonld` (full 1.1 API incl. fromRdf; async reader still buffers), `umf-json-ld` (mirror of json-ld 0.21.4, not independent).
- `rdftk_io`: no JSON-LD at all (README "TBD", empty module) despite the survey's "JSON-LD (partial ?)".
- `sophia_jsonld` "JSON-LD in-memory ?": confirmed, results collected into a `Vec` and built on json-ld 0.15.1.
- `oxjsonld` 0.2.8: async feature exists (Tokio, feature `async-tokio`); remote contexts via an opt-in callback, none by default; supports RDF 1.2 only with feature `rdf-12`.
- `json-ld` 0.23 has remote loading (reqwest) **on by default**.

## Non-Rust baselines (not run here)

### Identity

| Impl | Lang | Latest | Released | Licence | In competitor-watch | Status |
|---|---|---|---|---|---|---|
| jsonld-streaming-parser | JS/TS | 5.0.4 | 2026-12-12 | MIT | no | active |
| jsonld-streaming-serializer | JS/TS | 4.0.0 | 2025-01-08 | MIT | no | slow |
| jsonld.js | JS | 9.0.0 | 2025-11-21 | BSD-3-Clause | no | active (repo pushed 2026-03-04) |
| Titanium JSON-LD | Java | 2.0.0 | 2026-12-01 | Apache-2.0 | no | active |
| jsonld-java | Java | 0.13.6 | 2023-11-06 | BSD-3-Clause | no | dormant (pushed 2024-01-10); JSON-LD 1.0 |
| Jena (uses Titanium for JSON-LD 1.1) | Java | 6.4.0 | 2026-12-12 | Apache-2.0 | no | active (? Titanium dependency) |
| RDF4J Rio JSON-LD | Java | 6.1.0 | 2026-12-11 | BSD-3-Clause | no | active; JSON-LD 1.1 (?) |
| PyLD | Python | 3.3.0 (4.x on main) | 2026-09-02 | BSD-3-Clause | no | active |
| rdflib JSON-LD plugin (built in since 6.0; `rdflib-jsonld` 0.6.2 2021-09-18 obsolete) | Python | 7.6.0 | 2026-02-13 | BSD-3-Clause | no | active; JSON-LD 1.0 only (?) |
| json-gold | Go | v0.9.1 | 2026-10-02 | Apache-2.0 | no | active |
| ruby-rdf json-ld | Ruby | 3.3.2 | 2024-07-29 | Unlicense | no | slow |
| dotNetRDF (JSON-LD 1.0 parser) | C# | 3.5.2 | 2026-06-27 | MIT | no | ? |
| JSON-LD.ex (Elixir), jsonld-cpp (C++ 0.5.0), guile-jsonld, JSONLD (Perl) | - | - | - | - | no | in W3C report |

### Features

| Impl | Async | Streaming | Bounded memory | Versions | Base/prefix | Recovery | Typed errors | Send | WASM |
|---|---|---|---|---|---|---|---|---|---|
| jsonld-streaming-parser | Node Transform stream, `import()` (async, pipe back-pressure) | real streaming with `streamingProfile` (else buffers) | "documents larger than memory" only with streaming profile; `skipContextValidation` | **R only (toRdf)**; JSON-LD 1.1 (`processingMode` 1.0/1.1), JSON-LD-star, RDF 1.2 base direction (`rdfDirection`) | `baseIRI`, `context`, documentLoader | `strictValues`, `errorOnInvalidIris` | `ERROR_CODES` jsonld error codes (no positions) | n/a | browser (yes, README) |
| jsonld.js | Promise API, `documentLoader` | load whole doc | unbounded | R+W (toRdf/fromRdf, expand/compact/flatten/frame/canonize); 1.0+1.1 | base, `expandContext`, loader | `safe` mode (?) | `JsonLdError` code | n/a | browser yes |
| Titanium | sync | whole doc | configurable "resource limits" (README) | 1.1 expansion/compaction/flatten/toRdf/fromRdf (frame in 0.x); RDF 1.2 dirLangString | base, document loaders (LRU cache) | processing policies (undefined terms, dropped values) | `JsonLdError` codes | n/a | no |
| PyLD | sync; aiohttp loader optional | whole doc | unbounded | 1.1 API + framing + RDFC-1.0 | base, loader | - | `JsonLdError` | n/a | pure Python |
| json-gold | sync | whole doc | unbounded | 1.1 w/ gaps (no `@included` compaction; README) | base, loader | - | error codes | n/a | no |
| ruby-rdf json-ld | sync | whole doc | unbounded | 1.1 all (toRdf, fromRdf, framing, HTML) | base, prefixes | - | `JsonLdError` | n/a | no |
| jsonld-java | sync | whole doc | unbounded | 1.0 | - | - | - | n/a | no |

### Published reports: W3C JSON-LD 1.1 processor report, dated 10 April 2025; it tested older releases

<https://w3c.github.io/json-ld-api/reports/>
| Impl (tested release) | Expansion | Compaction | Flatten | Framing | toRdf | fromRdf | Remote doc | HTML |
|---|---|---|---|---|---|---|---|---|
| Titanium (0.7) | 369/376 | 239/244 | 55/55 | 88/91 | 445/456 | 51/52 | 17/18 | - |
| jsonld.js (3.1.0) | 366/376 | 238/244 | 55/55 | 89/91 | 434/456 | 49/52 | 17/18 | - |
| PyLD (2.0.1) | 366/376 | 238/244 | 55/55 | 89/91 | 438/456 | 49/52 | 18/18 | 49/50 |
| JSON::LD ruby (3.1.3) | 366/376 | 238/244 | 55/55 | 89/91 | 440/456 | 51/52 | 18/18 | 49/50 |
| jsonld-streaming-parser (2.0.0) | - | - | - | - | 440/456 | - | - | - |
| jsonld-streaming-serializer (1.1.0) | - | - | - | - | - | 33/52 | - | - |
| rdf-parse (1.3.0) | - | - | - | - | - | - | - | 20/50 |
| json-gold (v0.3.0) | 356/376 | 232/244 | 55/55 | 35/91 | 418/456 | 36/52 | 15/18 | - |
| JSON-LD.ex (1.0.0) | 376/376 | 243/244 | 55/55 | - | 454/456 | 51/52 | 17/18 | - |
| jsonld-cpp (0.5.0) | 376/376 | - | - | - | 455/456 | - | - | - |
| guile-jsonld (1.0.0) | 366/376 | 238/244 | 55/55 | - | 424/456 | 51/52 | 18/18 | 32/50 |
| JSONLD perl (0.004) | 366/376 | - | - | - | 439/456 | - | - | - |
| Sophia (Rust ref., 0.5.0) | - | - | - | - | - | 51/52 | - | - |
Own suite claims: Titanium README "Conformance" table (2.0.0 era): Expansion 380/380, Compaction 245/245, Flattening 55/55, toRdf 455/457, fromRdf 53/53 (<https://github.com/filip26/titanium-json-ld>). Not in W3C report (no published report): Jena, RDF4J, jsonld-java, rdflib, dotNetRDF, current versions of jsonld.js 9 / PyLD 3.3 / json-gold 0.9 / jsonld-streaming-parser 5 (report lists much older releases). No RDF 1.2 JSON-LD report exists.

### Evidence

W3C report parsed by me from the HTML (section A Test Subjects). READMEs: jsonld-streaming-parser lines 7-13,196-215; Titanium lines 8-40; json-gold lines 7-46; pyld lines 45-60; jsonld.js lines 41-80. Versions: npm / PyPI / Maven Central / GitHub tags as in the [N-Triples and N-Quads](n-triples-n-quads.md) page; jsonld-java tag v0.13.6 2023-11-06.
`?` unverified.
