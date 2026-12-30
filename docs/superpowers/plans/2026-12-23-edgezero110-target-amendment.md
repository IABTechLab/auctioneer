# EdgeZero release target implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development to implement this plan task-by-task. Steps use checkbox syntax for tracking.

**Goal:** Apply the user's latest-release request to the existing maintenance PR.

**Architecture:** Follow the [target amendment](../specs/2026-12-23-edgezero110-target-amendment.md). Keep the approved application, provider, configuration and packaging boundaries. Historical evidence retains its original bindings.

**Tech Stack:** Existing workspace Rust/Cargo, official EdgeZero, current CI owners. Read .tool-versions, workspace manifests and Cargo.lock for active tool/dependency selections.

The original upgrade and compatibility plans remain the full acceptance contract.
This is the ordered SDK migration subset, not a replacement validation matrix.
Expected outcomes below are not executed evidence.

## Task 1: Migrate the selected SDK and its consumers

**Files:**

- Modify Cargo.toml and Cargo.lock.
- Modify crates/auctioneer-cli/src/bidders/resources/mod.rs and its inline tests.
- Modify crates/auctioneer-core/tests/codec_pins.rs.
- Modify crates/auctioneer-adapter-axum/src/resource_profile.rs and tests/resource_profile.rs.
- Modify current identity fixtures in crates/auctioneer-cli/src/bidders/resources/{records/mod.rs,review.rs}, src/qualification/harness/{commands.rs,providers/mod.rs}, and tests/qualification_harness.rs.
- Modify crates/auctioneer-core/src/config/sdk.rs and tests/runtime_config_failclosed.rs only as required by the new SDK boundary/default trait method.
- Modify .github/workflows/scripts/test/locate-pinned-sdk.sh, docs/testing/{development.md,provider-handlers.md}.
- Append current audit/results to docs/testing/evidence/edgezero101-{source-audit,upgrade-verification}.md.

- [ ] **Step 1: Freeze the starting source and baseline.** Verify the owned branch,
clean tracked inputs apart from these new planning docs, current remote head and
original no-clobber implementation-base file. Retain before-state source/lock
digests privately. Do not initialize or overwrite the original baseline.
- [ ] **Step 2: Add meaningful identity controls before production migration.**
Make the synthetic current pair use the target amendment's official source.
Keep an independent previous-release pair. Assert target-current acceptance,
previous-release current rejection, previous-release historical acceptance and
historical manifest/lock mismatch refusal. Preserve all original revision and
earlier-release controls and malformed/duplicate/mixed/provenance mutations.
Run the selected CLI inline identity controls and retain actual failing cases.
Use serde_json::json! for valid fixtures; do not bulk-replace historical sources.
- [ ] **Step 3: Change all six workspace SDK declarations and update the lock.**
Use the release identity from the amendment. Selectively refresh the SDK source
with cargo update -p edgezero-core (offline when cached), retaining other locked
registry selections wherever compatible. If the official tag is not cached,
acquire it online using the project's established Cargo setup. Permit only
required SDK source/edge changes. Inspect every registry selection against the old lock and original
cutoff before accepting it. No blanket registry update or provider tool change.
- [ ] **Step 4: Migrate the current identity path.** In resolved_sdk_revision,
recognize the new official tag in Current and Historical mode. Move the exact
previous-release branch behind Historical together with the existing earlier
release branch. Current rejects both. All packages must match the exact source;
do not relax repository, selector, full-revision, unique population or provenance
checks. Update codec/current resource profile/qualification independent fixtures
and SDK acquisition script. Preserve negative cases as independent mutations.
- [ ] **Step 5: Adapt only actual compatibility changes.** The new SDK default
AppConfigMeta::validation_diagnostics method may require explicit empty
implementations under existing strict Clippy. Return &[] in the existing real
root and required-secret control where required; preserve no diagnostic registry.
Update the stale extractor field-path comment. Add an adjacent empty-metadata
assertion and a typed-validation redaction/refusal control if needed by the
actual runtime boundary. Do not enable application-event/compression/timing or
outbound destination opt-ins.
- [ ] **Step 6: Run the focused contracts, serializing heavy Cargo.** Reuse the
owned incremental target and actual controlled tool environment. Resolve the
new EDGEZERO_SDK_ROOT from locked metadata; never retain the prior checkout
environment for SDK-dependent tests.

```sh
cargo test --locked -p auctioneer-cli --bin auctioneer-cli sdk_identity
cargo test --locked -p auctioneer-core --test codec_pins
cargo test --locked -p auctioneer-core --lib config::sdk::tests::
cargo test --locked -p auctioneer-core --test edgezero_fanout --test resolve_runtime_config --test runtime_config_failclosed --test config_degradation_warning
cargo test --locked -p auctioneer-adapter-axum --test resource_profile
cargo test --locked -p auctioneer-cli --test qualification_harness --test qualification_cli --test qualification_evidence
cargo test --locked -p auctioneer-cli --no-default-features --features fastly-package-check --bin auctioneer-fastly-build --target host-tuple
cargo clippy --locked -p auctioneer-core --lib --tests -- -D warnings
cargo clippy --locked -p auctioneer-cli --bin auctioneer-cli --tests -- -D warnings
cargo clippy --locked -p auctioneer-adapter-axum --lib --tests -- -D warnings
cargo fmt --all -- --check
bash -n .github/workflows/scripts/test/locate-pinned-sdk.sh
```

Expected: nonzero relevant dispatch, no failed/ignored required cases and strict
checks exit zero. Missing prerequisites remain blocked, not skipped or passing.
CI owns broad compiler/native/resource/guest/provider jobs; do not repeat local
vendor CLI, heavy evidence producers or live refreshes for this routine update.
- [ ] **Step 7: Update current docs and record evidence.** Acquisition docs use
the target source and link the new amendment. Historical records stay intact;
append current observations and limits. Verify active Fastly packaging paths
contain no Python. Compare immutable resource/workload/watch files and confirm
no ceilings or expected captures changed. Record exact selected source and lock
delta; distinguish actual execution from source audit.
- [ ] **Step 8: Review the frozen patch.** SPEC review against amendment and
original gates, then fresh QUALITY review. Fix and re-review findings. Commit
only reviewed source/docs with normal hooks and a sentence-case title. Root
controls staging/commit/publication; implementer does not commit or push.

## Task 2: Final acceptance and publication handoff

- [ ] Recheck the official latest stable release and tag at final handoff. A
moved tag or newer official stable release requires reporting/reconciliation,
not silently changing the fixed candidate after tests.
- [ ] Run the original final guards at the stable candidate with the new exact
SDK source, existing cutoff partition, full current-yanked queries, TLS/optional
store/chrono/time/decoder/type/feature constraints and all graph views. Adapt only
the requested SDK identity and authorized exact rebase mapping. Preserve original
baseline extraction, original ancestry FAIL and accepted historical v224 result.
Record raw receipts and exact provenance. No new IAB request.
- [ ] Audit final-source and selected-feature correspondence to historical
maintenance TLS execution. Do not claim binary/source equivalence for changed
SDK code; explain whether that code is selected/called by the maintenance path.
A missing proof remains blocked. Preserve all old receipt scopes.
- [ ] Publish normally to the existing PR after source/remote/identity readback.
Use the current-head CI matrix; all previous-head runs are historical. Inspect
the actual job steps, nonzero dispatched rosters, required probes and provider
artifacts with their digest/source/compiler bindings.
- [ ] If checks fail, correct the cause and refresh exact-head reviews/evidence.
Do not weaken resource expectations or remove a step to obtain green. Any
structural compatibility redesign returns to planning review.
- [ ] Update PR body and existing thread dispositions without resolving them.
When all required acceptance supports handoff, mark non-draft, read back OPEN/
non-draft/exact head, and request independent review. Otherwise report the exact
remaining blocker and next actor. Do not merge, approve or close #284.
