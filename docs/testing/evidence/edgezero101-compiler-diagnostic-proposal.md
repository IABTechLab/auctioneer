# Version five compiler diagnostic expectations

**FROZEN REVIEWED DESIGN — 2026-12-20; separate explicit user decision pending.** Independent document review APPROVED with no blocking issues. No source/stderr pair or harness is changed. The required user decision precedes migration. This Task 4 Step 5 design remains separate from functional repair controls, final compiler source-tuple acceptance, numeric/resource applicability and dependency/N1.

The retained `upgrade-run/task4-compatibility/macros-all-targets.log` records `env -u TRYBUILD cargo test --locked -p auctioneer-macros --all-targets`: 23 unit tests passed; conformance dispatched three tests, two passed and the UI owner failed with five text mismatches. All five positive fixtures compiled; all 21 negative fixtures rejected. No mismatch is claimed as acceptance.

## Recommendation and alternatives

Add only five source/expected-data pairs under `crates/auctioneer-macros/tests/conformance/rust-1.100.1/fail/`, selected by existing `field_metadata.rs::compiler_accepts_supported_models_and_refuses_unsupported_models`. Preserve all original 26 sources and 21 stderr files. Keep both other conformance tests unchanged.

Retained selected metadata identifies the exact trybuild source. Its `src/lib.rs:317–335` exposes new/pass/compile_fail; `src/run.rs:496` derives adjacent same-stem stderr from the source path. Context7 `/dtolnay/trybuild` agrees; no public alternate expected-path setter exists. Existing trybuild Cargo behavior copies the workspace lock, uses offline Cargo, inherits compiler/environment/configuration, and internally cleans its generated package/disables incremental. This proposal introduces none of those behaviors.

| Alternative | Tradeoff |
| --- | --- |
| Replace original stderr | Violates preservation and loses old capture identities. |
| Accept only substrings or remove compiler context | Weakens complete diagnostic comparison. |
| Redirect stderr through a public setter | Unsupported by selected public API. |
| Runtime temporary Rust/path rewriting or copy all 26 cases | Adds unnecessary machinery or broad duplication. |
| Five versioned pairs | Smallest source-owned route preserving exact rejection programs and diagnostics. Recommended. |

## Proposed pairs and exact data identities

Each proposed source must equal its canonical `tests/conformance/fail/<stem>.rs` byte-for-byte. Proposed stderr is the retained ACTUAL OUTPUT text, including final LF, with **only** that fixture's relative path changed to `tests/conformance/rust-1.100.1/fail/<stem>.rs`. Preserve `$WORKSPACE` paths, error codes/order, spans, line/column numbers, excerpts, help and context. No overwrite mode, diagnostic suppression, truncation or regex acceptance.


### borrowed_field

E0277 still rejects the borrowed static string field for missing FieldMetadata; only parent impl Field context/ellipsis is added to the bound note.

Proposed pair: `tests/conformance/rust-1.100.1/fail/borrowed_field.rs` and adjacent `borrowed_field.stderr`.

- Canonical/proposed source SHA-256: `16241c17e063402044816f807787d2c232aa4176d6869fbd613748b46dab8e12`.
- Preserved original stderr SHA-256: `33a72660474aa6a50715b48e16b2a6c248c12c0f0d7cb04ca998e3df4f513544`.
- Proposed stderr SHA-256: `569e1440d741a3baad7da308cd8a0215f7e5c133b5119455a1e2c3813aca432f`.

Exactly 1 fixture-path substitutions; all other captured text stays unchanged.

### malformed_source

Both original parser errors remain: incomplete Option type before the brace and derive parser end-of-input. New macro definition context/ellipsis replaces the former macro-origin note.

Proposed pair: `tests/conformance/rust-1.100.1/fail/malformed_source.rs` and adjacent `malformed_source.stderr`.

- Canonical/proposed source SHA-256: `ae07664402532ca336da3437c73207e569b2f59a842364211b7a70167e7cf501`.
- Preserved original stderr SHA-256: `fbb54db075a746695daf9573d4fb23b1049b2916472357846398b9d1b3c5bdd2`.
- Proposed stderr SHA-256: `e3e2115070b0af364124712da46e300543a031caef9b9c94a5cee1af119ce9dc`.

Exactly 2 fixture-path substitutions; all other captured text stays unchanged.

### string_map_flatten

E0277 still rejects Map<String, String>, distinguishes supported Map<String, Value>, and points to Field::of; only parent impl context/ellipsis is added.

Proposed pair: `tests/conformance/rust-1.100.1/fail/string_map_flatten.rs` and adjacent `string_map_flatten.stderr`.

- Canonical/proposed source SHA-256: `bde6a6ae7d05c42abb38902a4208143380827dd2b5b24f99c3bc8144fc9dc7c3`.
- Preserved original stderr SHA-256: `8b00022b3570c6de79657fae97a9c3f6749376aa0407c70051157ac909322a12`.
- Proposed stderr SHA-256: `9640df5af7b95d18e3ecd8e385fd3092ab06fc9543b09fed95f71a9cfcd88576`.

Exactly 1 fixture-path substitutions; all other captured text stays unchanged.

### unknown_type

E0277 still rejects Unknown at its field, identifies its declaration and lists supported alternatives; only parent impl context/ellipsis is added to the bound note.

Proposed pair: `tests/conformance/rust-1.100.1/fail/unknown_type.rs` and adjacent `unknown_type.stderr`.

- Canonical/proposed source SHA-256: `ec286a66407a3d1b4f799cb833c0c9b2fcfc0bacd14343b559d9f475c5a7909a`.
- Preserved original stderr SHA-256: `292567b0d02fefab7ed66cb6c2a6e441e96d302d612e8a4a2dd7e350d436f244`.
- Proposed stderr SHA-256: `983160923ac85b9877ed0d345150d5ba5a4ee6266dfcb6c0ef2ea0b38f3dba39`.

Exactly 2 fixture-path substitutions; all other captured text stays unchanged.

### unsupported_sequences

All six E0277 refusals remain for String and Box<RawValue> fixed arrays, slices and borrowed slices, at the same FieldMetadata/Field::of bound; parent impl context/ellipsis is added.

Proposed pair: `tests/conformance/rust-1.100.1/fail/unsupported_sequences.rs` and adjacent `unsupported_sequences.stderr`.

- Canonical/proposed source SHA-256: `b8cf6787625b17144421aaa7d21398f280815b44cd71061e1e2d47dbfb0e8fe5`.
- Preserved original stderr SHA-256: `b723c61817b3ec950be508c9a96cc38c5c3a43c023bb8e90260bdc53e5150bf5`.
- Proposed stderr SHA-256: `3976773ba376d01b1224c2037a214dec8e5c6cab7df73d54d263b38e53fbecff`.

Exactly 6 fixture-path substitutions; all other captured text stays unchanged.

These identities are proposed normalized data from `diagnostic-proposal-identities.json`; no pair is installed. Implementation must verify exact selected-harness preferred output against the proposed bytes. Any difference beyond the stated path replacement returns to review, rather than changing an expected identity silently.

A green trybuild compile_fail result alone is insufficient because it can accept an older normalization variant. Independently prove that **all five preferred normalized outputs** equal the proposed bytes byte-for-byte, including path substitutions and final LF, and retain separate proof receipts. This records the independent review advisory; it does not authorize migration.

## Closed roster and tool selection

Before launching trybuild, verify the canonical directory still has its original 21 source/21 stderr files and the versioned directory exactly its five pairs. Reject missing, extra, duplicate, foreign, symlinked or nonregular cases. Compare all five new sources with their canonical bytes and reviewed identities. Register exactly 16 canonical negatives plus five versioned negatives, exactly once, and the unchanged five canonical positives, exactly once. No source import or environment-supplied fixture path is added.

The 16 canonical negative stems are `alias_cycle`, `boxed_map_flatten`, `cfg_layout_disagreement`, `directional_rename`, `duplicate_catch_all`, `duplicate_field`, `generic`, `json_field_map_flatten`, `raw_value_flatten`, `target_disagreement`, `typed_map`, `typed_struct_flatten`, `undefined_type_macro`, `unknown_option`, `unsupported_shape`, `wrapped_map`. Positive stems stay `aliases`, `cfg_and_renames`, `raw_aliases_and_projection`, `relocated_models`, `shadow_and_projection`.

The reviewed directory is fixed at `rust-1.100.1`. Require the single authoritative `.tool-versions` Rust selection to equal that reviewed owner before registration; missing, duplicate or unmatched selection refuses. Never derive arbitrary directories from detected versions or add a fallback. A future selection requires a reviewed expectation decision.

Actual execution still uses the repository's supported pinned-toolchain prerequisite. Retain its full actual compiler identity and exact command provenance; the phase already records full selected identity through existing bound compiler receipts. Source-pin/owner correspondence is **not** independent hermetic proof of trybuild's inherited compiler/configuration, full sysroot qualification or a runtime version dispatcher. Actual command provenance that disagrees with the supported selection cannot be adopted. No new resolver/framework or qualification API is proposed.

## Validation after review and decision

Run with ordinary prerequisites, the supported toolchain and overwrite variables unset:

```sh
env -u TRYBUILD cargo test --locked -p auctioneer-macros --test conformance field_metadata::compiler_accepts_supported_models_and_refuses_unsupported_models -- --exact --nocapture
env -u TRYBUILD cargo test --locked -p auctioneer-macros --all-targets
```

Require nonzero owner dispatch, all 26 fixtures reached, five positive compilations, 21 exact negative rejections, all 23 unit tests and both other conformance tests. Add owner-local independent missing/extra/duplicate-roster, changed-source and unmatched-tool-selection refusal controls with valid before-state. Recheck all original source/stderr identities, ordinary formatting and source isolation. Preserve original mismatch receipts. No fixture migration is authorized by this proposal; no new dependency, target, source import, helper/Catalog route or final acceptance gate is involved.
