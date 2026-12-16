# EdgeZero 1.0.0 Alignment Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Align Auctioneer with the official EdgeZero 1.0.0 source used by the Trusted Server cutover, preserving its contracts and supplying an immutable, verified consumer handoff for #265.

**Architecture:** Keep the existing bounded engine, SDK adapters, configuration flow and verification owners. Change the SDK source and required compatibility wiring together, then reconcile active identities, resource premises and the consumer dependency graph. Preserve historical evidence and keep actual linked-host acceptance with #51/#76.

**Tech Stack:** The existing Rust/Cargo workspace, EdgeZero's Git release, current provider tooling, Rust owner-local controls and GitHub Actions. Read versions from `.tool-versions`, dependency requirements from root `Cargo.toml`, and resolved sources from `Cargo.lock`.

---

Issue: [#265](https://github.com/IABTechLab/auctioneer/issues/265).
Approved [specification](../specs/2026-12-12-edgezero-v1-alignment-design.md).
Coordination: [#51](https://github.com/IABTechLab/auctioneer/issues/51),
[#76](https://github.com/IABTechLab/auctioneer/issues/76), and
[Trusted Server #1651](https://github.com/IABTechLab/trusted-server/pull/1651).

This is a planning artifact. Every command/result below is **planned/expected**,
not executed implementation evidence. The planning PR changes only this plan
and the specification. Do not run its future product suite for that docs-only
PR. Implementation starts only after the planning PR merges into the actual
default branch under PRfection's review and user merge gates.

## File Ownership

| Owner | Files and responsibility |
| --- | --- |
| SDK/dependency selection | `Cargo.toml`, `Cargo.lock`; six direct SDK selectors, coherent Fastly requirement, narrowly justified lock changes. |
| Lock/source oracle | `crates/auctioneer-core/tests/codec_pins.rs`; canonical source, nonempty membership, duplicate/mismatch refusals and unchanged codec/parser tuple. |
| Current native identity | `crates/auctioneer-adapter-axum/src/resource_profile.rs`; current SDK revision only, without recertifying physical limits. |
| CLI current/baseline SDK identity | `crates/auctioneer-cli/src/bidders/resources/mod.rs` (`source_identity_with_build`) and `crates/auctioneer-cli/src/bidders/resources/review.rs` (`check_baseline_identity`); private manifest/lock parser, resolved 40-hex revision and legacy baseline support. |
| SDK identity test readers | The identity test in `crates/auctioneer-cli/src/bidders/resources/review.rs`, `crates/auctioneer-cli/src/bidders/resources/records/mod.rs` (`fixture_identity`), and `crates/auctioneer-adapter-axum/tests/resource_profile.rs`; replace all three manifest-`rev` test lookups with independent lock-bound oracles. |
| Provider identity and archive consumers | `crates/auctioneer-cli/src/qualification/harness/providers/mod.rs`, `providers/sdk.rs`, `qualification/harness/commands.rs`, `crates/auctioneer-cli/tests/qualification_harness.rs`; expected SDK identity, independently authored fixtures and exact-source archive execution. |
| CI acquisition | `.github/workflows/scripts/test/locate-pinned-sdk.sh`; locked metadata selection and exact checkout verification. |
| Compatibility, only where audit requires it | `crates/auctioneer-core/src/outbound/`, `crates/auctioneer-core/src/host_primitives/edgezero_proxy.rs`, `crates/auctioneer-core/src/lib.rs`, `crates/auctioneer-core/src/config/sdk.rs`, `crates/auctioneer-runtime/src/`, the four `crates/auctioneer-adapter-*/src/` owners and their existing inline/integration tests; preserve existing boundaries. |
| Verified HTTP client-IP input | `crates/auctioneer-core/src/handlers/auction.rs` inline controls and `crates/auctioneer-adapter-axum/tests/privacy_wire.rs`; consume the five SDK-verified edge/proxy source classes in the December 16 maintainer amendment, reject peers/fallbacks/raw IP-header authorities, preserve payload/privacy behavior. |
| Audited provider/error compatibility | `crates/auctioneer-adapter-cloudflare/wrangler.toml`, its existing `src/lib.rs` manifest controls, and `crates/auctioneer-core/src/config/runtime.rs`; cancellation/cache compatibility flags and explicit malformed secret-key classification. |
| Provider tools, only if required | `.tool-versions`, `.github/workflows/scripts/ci-fastly/install-fastly.sh`, `install-viceroy.sh`, `build-test-guest.sh`; preserve workspace package metadata and actual vendor packaging. |
| Current documentation | `docs/testing/development.md`, `provider-handlers.md`, `resource-proof-ownership.md`; acquisition, verifier and source-bound proof status. |
| New upgrade evidence | `docs/testing/evidence/edgezero-v1-alignment-20261212.md`; audit dispositions, prior checkpoint results and the final receipt's publication boundary. Post-freeze current-head results and the sanitized consumer receipt live in the implementation PR handoff/private hashed ledger, not another source commit. If implementation occurs on another date, use that actual date consistently. |

Paths in a shortened table cell continue beneath the last fully named owner.
No bidder protocol work, new runtime service, new public bridge API, new crate,
parallel pin registry or workflow redesign is planned. Existing historical
records are read-only inputs. Keep private logs, full Cargo metadata, host
settings and source inventories outside public evidence; publish only bounded,
sanitized source/feature/result facts.

## Task 1: Establish The Implementation Worktree And Audit Inputs

**Files:** read the merged spec/plan, `AGENTS.md`, `crates/AGENTS.md`,
`CONTRIBUTING.md`, `.github/PROJECT.md`, `.tool-versions`, `Cargo.toml`,
`Cargo.lock`, `docs/testing/development.md`, and the workflow owners below.
Create the new evidence record only in the implementation worktree.

- [ ] Verify the planning PR is merged into the actual default branch and record its merge SHA. Use the PRfection worktree workflow to create `prfection/265-edgezero-cutover` from freshly fetched `origin/<default>`, with ownership records and `prf_run`; never reuse the planning worktree or modify the user's checkout.
- [ ] Classify the full implementation diff as behavior-affecting. Install/acquire only the prerequisites in the development guide: the workspace toolchain/components/targets, pinned source/reference checkouts and provider tools. Set `RUNNER_TEMP` to a fresh owned temporary directory. Preserve incremental caches and serialize heavy Cargo work.
- [ ] Read the issue/cutover again. Verify official `refs/tags/v1.0.0` resolves to the spec's immutable target, and record the current Trusted Server commit, selectors, lock, features, patches and root release profile. Stop for reviewed amendment if the target changed; do not silently advance it.
- [ ] Acquire a separate owned SDK source repository for review, outside the user's checkouts and outside Cargo's mutable dependency checkouts. Fetch the old and target objects from the official repository. Verify both commit identities, then run `git --no-replace-objects diff --stat "$old_sdk" "$new_sdk"` and `git --no-replace-objects diff "$old_sdk" "$new_sdk" -- crates Cargo.toml .tool-versions .github/actions`. Variables must be read from the reviewed spec, not guessed branch tips. Retain the complete endpoint-tree file inventory and private diff.
- [ ] Run the affected baseline commands in Task 3 against the unchanged implementation base with its original SDK locator, plus the source/resource owners affected by the audited delta. Record actual command status and nonempty dispatch. A baseline failure requires reporting and the user's decision before continuing; a cause is not called pre-existing without the exact-base reproduction required by PRfection.

**Expected:** one owned implementation worktree, verified immutable inputs and
honest baseline results. Missing sources, stale baked data, unavailable tools
or permission failures are blockers, not passing tests. Do not change freshness
guards or archives merely to make SDK validation run.

## Task 2: Complete The SDK Contract Audit Before Accepting The Switch

**Files:** new evidence record; read all changed reachable SDK owners named in
specification section 3 and the corresponding Auctioneer consumers.

- [ ] Partition the complete endpoint-tree delta by core/ingress/config, outbound/time/ownership, adapter/provider, CLI/release and dependency/resource owners. Include changed files outside the sample paths in Task 1's diff command by consulting the complete file inventory.
- [ ] For each reachable change, write a source-bound disposition: unchanged contract, required adaptation with owning file/control, or explicit unresolved qualification premise. Inspect optional-feature reachability separately; an off-by-default service can still add fields or retained owners on the default path.
- [ ] Audit client-identity policy retention, request/body/context layout and lifetime changes, trusted Axum ingress/error behavior, optional provider defaults, and Fastly response/progress ownership. Trace Auctioneer's actual batch polling against the new no-op-waker documentation. Preserve original deadlines, ready results, cache bypass, attribution, privacy and exact-once release.
- [ ] Compare SDK archive verifier/common helper and managed Fastly release scripts at both endpoints. Check declared formats, CLI protocol and confinement/refusal behavior against `providers/sdk.rs` and `providers/artifacts.rs`; do not bless a different release format by changing expected captures.
- [ ] Confirm which dependency/tool adjustments are necessary. The known Fastly exact requirement must align with the target. Record any further unavoidable resolution changes and their consumers. If the audit requires a material behavior/API redesign, return to design review before implementing it; do not fill that gap with a compatibility facade or weaker acceptance criteria.
- [ ] Commit the completed source audit using `prf_run ... git commit -m 'Record the EdgeZero 1.0.0 contract audit'`. State explicitly which runtime/resource claims have not yet been executed or qualified.

**Expected:** a complete audit disposition, not a claim inferred from the
diverged history's short target-side commit list.

## Task 3: Make The Source Switch Fail First, Then Resolve One SDK Graph

**Files:** `Cargo.toml`, `Cargo.lock`,
`crates/auctioneer-core/tests/codec_pins.rs`.

- [ ] Update only the existing test oracle to the selected repository, tag and resolved revision. Its expected source must become `git+https://github.com/IABTechLab/edgezero?tag=v1.0.0#cfcbfd2f41934176bef8f1c48b5a91a927a42e28`. Retain the independently pinned codec/parser `ASSERTED` values supported by the target.
- [ ] Run `cargo test --locked -p auctioneer-core --test codec_pins`. **Expected red:** the source test rejects the old lockfile while the unaffected codec tuple still passes. Record both actual results; a build failure before test dispatch is not this red evidence.
- [ ] Strengthen that owning source control to validate parsed package records and reject duplicate SDK package names. Use the existing `toml` dev dependency and test-local helpers. Preserve checking by both SDK package name and source provenance, so renamed dependencies cannot make the assertion vacuous. The complete intended helper is below; the existing real-lock assertion calls it and requires `Ok(())`.

```rust
use std::collections::BTreeSet;

fn edgezero_source_issue(text: &str) -> Result<(), &'static str> {
    let lock: toml::Value = toml::from_str(text).map_err(|_error| "invalid lock")?;
    let packages = lock
        .get("package")
        .and_then(toml::Value::as_array)
        .ok_or("missing packages")?;
    let expected = format!(
        "git+{EDGEZERO_REPOSITORY}?tag={EDGEZERO_TAG}#{EDGEZERO_REV}"
    );
    let mut seen = BTreeSet::new();
    for package in packages {
        let name = package.get("name").and_then(toml::Value::as_str);
        let source = package.get("source").and_then(toml::Value::as_str);
        let sdk_name = name.is_some_and(|value| value.starts_with("edgezero-"));
        let sdk_source = source.is_some_and(|value| value.contains("/edgezero"));
        if !sdk_name && !sdk_source {
            continue;
        }
        let sdk_package = name.ok_or("missing SDK name")?;
        if !seen.insert(sdk_package) {
            return Err("duplicate SDK package");
        }
        if source != Some(expected.as_str()) {
            return Err("wrong SDK source");
        }
    }
    if seen.is_empty() {
        return Err("missing SDK packages");
    }
    Ok(())
}
```

- [ ] Add inline controls beside the helper for a valid source, no SDK packages, missing source, old revision, different tag, same commit selected by `rev`, different resolved commit and a duplicated SDK package. Serialize valid fixture data with `toml::to_string(&serde_json::json!({"package": [...] }))`; use separate fixture mutations for separate inputs. Hardcode the valid source from the external release identity in the fixture instead of constructing its expected value from the helper's constants. Include one differently named package with SDK source provenance. Assert exact error categories and the valid before-state for each mutation.
- [ ] Run `cargo test --locked -p auctioneer-core --test codec_pins` before changing production dependencies. **Expected:** the synthetic positive/negative controls execute, and the actual-lock source test still fails for the old source. Do not count a zero-test filter or a compilation error as rejection evidence.
- [ ] Replace the six direct declarations with the following source selectors, retaining existing package names and default-feature policy. Change the root's exact Fastly requirement to the exact requirement read from the selected SDK, and only other dependency/tool changes justified in Task 2.

```toml
edgezero-adapter-axum = { git = "https://github.com/IABTechLab/edgezero", package = "edgezero-adapter-axum", tag = "v1.0.0", default-features = false }
edgezero-adapter-cloudflare = { git = "https://github.com/IABTechLab/edgezero", package = "edgezero-adapter-cloudflare", tag = "v1.0.0", default-features = false }
edgezero-adapter-fastly = { git = "https://github.com/IABTechLab/edgezero", package = "edgezero-adapter-fastly", tag = "v1.0.0", default-features = false }
edgezero-adapter-spin = { git = "https://github.com/IABTechLab/edgezero", package = "edgezero-adapter-spin", tag = "v1.0.0", default-features = false }
edgezero-cli = { git = "https://github.com/IABTechLab/edgezero", package = "edgezero-cli", tag = "v1.0.0", default-features = false }
edgezero-core = { git = "https://github.com/IABTechLab/edgezero", package = "edgezero-core", tag = "v1.0.0", default-features = false }
```

- [ ] Run `cargo check -p auctioneer-core --lib` to resolve the changed manifest, then `cargo fetch --locked` and the development guide's locked three-target fetch. Inspect every lockfile change against the audit. Do not run an unconstrained `cargo update`; stop on an unreviewed codec/parser/source change. If compilation needs Task 4 adaptations, retain that failed result and complete those adaptations before claiming this checkpoint green.
- [ ] Run `cargo test --locked -p auctioneer-core --test codec_pins` and `cargo metadata --locked --offline --format-version 1 > "$RUNNER_TEMP/sdk-metadata.json"`. Inspect SDK package sources, duplicates and selected features in the metadata and actual root dependency trees. **Expected green:** real lock and all negative controls pass; every selected SDK package has the single recorded tag/commit source. Package versions need not say `1.0.0`: this is a Git release.
- [ ] Run `cargo clippy --locked -p auctioneer-core --test codec_pins -- -D warnings`. **Expected:** the real test target, including the helper and its controls, passes the inherited workspace lint policy. The planning PR's bounded example check is separate from this future implementation command.
- [ ] Commit the coherent source/dependency/oracle change with `prf_run ... git commit -m 'Align SDK dependencies with EdgeZero 1.0.0'`. If Task 4 is necessary to make the coherent change compile, include its required adaptations in this checkpoint rather than claiming a broken pin-only commit is verified.

## Task 4: Apply Required Compatibility Corrections At Their Owners

**Files:** only the Auctioneer runtime/test owners identified by Task 2; start
with `crates/auctioneer-core/src/outbound/`, `host_primitives/edgezero_proxy.rs`,
the existing application/configuration owners and affected adapter `src/`.
Refresh the source-owner map if the implementation base has moved modules.

**Maintainer amendment, 2026-12-16:** apply the five-source rule confirmed directly by the user. Peer/fallback refusal, raw-header isolation, existing Axum wire controls and every workload/resource limit remain unchanged.

- [ ] Implement the amended client-IP contract in specification section 3. First add inline controls in `handlers/auction.rs` for all five accepted source variants and IPv4/IPv6, conflicting raw IP headers, missing/unavailable metadata, and every nonaccepted source class. Assert valid accepted before-states and vary source/address/header inputs independently. Run `cargo test --locked -p auctioneer-core --lib handlers::auction::` and observe the failing behavior before replacing the HTTP source predicate; compilation alone is not the negative control.
- [ ] Capture only a verified `Option<IpAddr>` from `ctx.client_info()` before `read_auction_body` consumes the context. Accept `Fastly`, `Cloudflare`, `AuthenticatedHeader`, `TrustedForwarded` and `TrustedXForwardedFor` with a positive source match; format the accepted address locally, populate only the existing borrowed XFF IP slot and leave `true_client_ip`, raw XFF and `x_real_ip` authorities absent. Do not call the broader `effective_client_ip()` helper, decode provider headers again, or add a direct-peer/fallback authority. Keep the explicit raw-model caller API and bid-request IP/privacy handling unchanged.
- [ ] Preserve the existing Axum privacy-wire owner with actual managed ingress and configured trusted/untrusted peer controls, including spoofed/conflicting headers and absent/invalid forwarding assertions. Run `cargo test --locked -p auctioneer-core --lib handlers::auction::`, `cargo test --locked -p auctioneer-adapter-axum --features insecure-bidders --test privacy_wire`, and focused test-source Clippy. **Expected:** only the five SDK-verified edge/proxy sources reach implicit fill; raw headers, direct peers and peer fallbacks do not; privacy restrictions still remove disallowed identifiers. Axum remains chain-only because it does not produce the three added source variants.
- [ ] Add failing inline manifest controls for `enable_request_signal` and `cache_option_enabled` beside the existing Cloudflare weak-ref control, then add both flags without changing the compatibility date. Run `cargo test --locked -p auctioneer-adapter-cloudflare --lib tests::` red and green, retaining the weak-ref assertion. Explicitly classify `StoreExtractionReason::InvalidSecretKey` with the existing malformed-config family in `config/runtime.rs`, first extending its inline taxonomy/adjacent-refusal controls and observing the failing expectation. Run that owning module's tests and strict test-source Clippy. No error text, privacy guard, deadline or cap is weakened.
- [ ] For each required correction, first add an inline failing control or extend the existing public target that owns the exact contract. Assert the failing branch and adjacent boundary, independently varying deadlines, limits, policies and ownership. Keep real bidder protocols with their bidder; use the capable fake for shared behavior. If an API change is compile-only, record the actual old call's compiler diagnostic and preserve its existing behavioral controls.
- [ ] Implement the smallest typed change demanded by the audited API. Do not restore retired constructors, forge immutable SDK contexts/receipts, convert duplicated SDK types, add a second transport/configuration system, or activate optional geo/mTLS/stores. Trace new retained owners through completion, error and drop; reconcile their source-bound resource correspondence.
- [ ] Run the focused existing checkpoints below, plus each changed owner's complete inline module/public target and test-source lint. **Expected:** actual nonempty passing populations, preserved privacy/cache/deadline/cleanup behavior and unchanged frozen limits. Record any source-based reason a named target is affected differently after the planning base advances.

```sh
cargo test --locked -p auctioneer-core --test codec_pins --test edgezero_fanout
cargo test --locked -p auctioneer-core --lib outbound::
cargo test --locked -p auctioneer-core --test ingress_admission --test probe_pending_reads --test aux_routes_wrapped
cargo test --locked -p auctioneer-core --features conformance-suite --test fanout_conformance --test bidder_handler_conformance --test native_bidder_onboarding
cargo test --locked -p auctioneer-runtime --lib
cargo test --locked -p auctioneer-adapter-axum --test cancellation --test wave_transport
cargo test --locked -p auctioneer-adapter-axum --features insecure-bidders --test privacy_wire
cargo test --locked -p auctioneer-bidder --test test_isolation
```

- [ ] Run affected-package Clippy with `--lib --tests -- -D warnings`, preserving required features. Keep process/allocator/cold-state tests in their existing binaries. If no compatibility edit is needed, record that source-audited conclusion and the same executed compatibility checkpoint; do not manufacture a refactor.
- [ ] Commit any further verified corrections separately using concise imperative titles, and update the audit's dispositions to the actual head under review.

## Task 5: Update Active Identities, Acquisition And Current Proof Claims

**Files:** the active identity, provider, CI and current documentation owners
in the ownership table; the new dated evidence record.

- [ ] Advance the active `EDGEZERO_PIN`/`SDK_PIN` values and independently authored current provider fixtures to the resolved release commit. Update `commands.rs`, `qualification_harness.rs` and other active callers discovered by `rg -n 'ea2549fb|9d02d7b|edgezero.*rev|\["rev"\]|get\("rev"\)' Cargo.toml Cargo.lock crates .github docs scripts`. Classify every hit as active or historical before editing; a repository-wide text replacement is forbidden.
- [ ] Add failing inline controls for the private SDK identity parser specified in specification section 4. Independently authored TOML fixtures must cover valid release-tag and historical full-`rev` pairs, missing/malformed/ambiguous selectors, no SDK/core package, duplicate names, missing/mixed sources, wrong repository/selector/hash and a malformed resolved suffix. Serialize valid fixtures with `toml::to_string(&serde_json::json!(...))`; retain only justified malformed lexical controls. Assert each valid before-state and exact `Error::ResourceInput` refusal after changing one input. Run `cargo test --locked -p auctioneer-cli --bin auctioneer-cli bidders::resources::` and record actual failing dispatch before replacement.
- [ ] In `resources/mod.rs`, implement a private manifest/lock parser returning the resolved 40-hex revision with the exact algorithm in specification section 4 and an explicit Current/Historical mode. Wire `source_identity_with_build` to Current mode and the compiled manifest/lock, preserving live/build snapshot equality and the captured lock digest. Current mode accepts only the exact release URL/tag, refusing even a matching full `rev` at the release commit. In `resources/review.rs`, use Historical mode and manifest **and lock blobs from the same baseline commit**, retaining lock/compiler checks and original full-`rev` support. Add consistent manifest/lock controls for repository, selector, length and case so a mismatch elsewhere cannot mask the guard. Do not add a public API, pin registry, network resolution or tag-as-revision fallback.
- [ ] Replace the manifest-`rev` reads in the `review.rs` identity test, `records/mod.rs::fixture_identity`, and Axum's `tests/resource_profile.rs`. Independently parse lock data or use separately authored fixture expectations; never assert a helper against itself. Update `resources/mod.rs::source_fixture` to provide a valid matching manifest/lock fixture and captured digest while preserving its independent snapshot oracle. Extend baseline tests to valid legacy and tagged commits, frozen manifest/lock mismatches and later working-tree changes that cannot repair them. Run `cargo test --locked -p auctioneer-cli --bin auctioneer-cli bidders::resources::`, `cargo test --locked -p auctioneer-adapter-axum --test resource_profile`, and `cargo clippy --locked -p auctioneer-cli --bin auctioneer-cli --tests -- -D warnings`. **Expected green:** nonempty controls, unchanged record schema and 40-hex SDK revisions for current/tagged and legacy baseline identities.
- [ ] In `locate-pinned-sdk.sh`, retain structured metadata selection, exactly-one CLI checks, absolute/newline-checked paths and replacement-disabled Git verification. Its exact expected source becomes the tag/commit source in Task 3; keep `pin` as the immutable resolved commit. Update the development/provider setup examples to the same selector and checkout check. Do not weaken SDK verifier/helper byte comparison.
- [ ] Run the real locator with `RUNNER_TEMP` and a fresh private regular `GITHUB_ENV` file. Import its one expected record **as data** with the block below, exporting the literal path. Never source/evaluate the CI environment-file format. Verify the root's HEAD and offline verifier/helper bytes against the target. Bound the import separately with whitespace and inert shell-metacharacter paths, plus missing/duplicate/unexpected records, relative paths and CR/newline rejection; no path text may execute. Deliberately supplying an invalid SDK root must still refuse through the existing SDK tests.

```sh
set -euo pipefail
sdk_records=0
sdk_cr=$(printf '\r')
while IFS= read -r sdk_record || [ -n "$sdk_record" ]; do
    sdk_records=$((sdk_records + 1))
    [ "$sdk_records" -eq 1 ] || exit 2
    case "$sdk_record" in EDGEZERO_SDK_ROOT=/*) ;; *) exit 2 ;; esac
    EDGEZERO_SDK_ROOT=${sdk_record#EDGEZERO_SDK_ROOT=}
    case "$EDGEZERO_SDK_ROOT" in *"$sdk_cr"*) exit 2 ;; esac
done < "$GITHUB_ENV"
[ "$sdk_records" -eq 1 ] || exit 2
export EDGEZERO_SDK_ROOT
```

The locator writes a newline-free absolute path followed by one record
terminator. An embedded newline creates another record and is refused. Keep
`EDGEZERO_SDK_ROOT` unchanged because it is an SDK-owned interface.

- [ ] Run these owner controls. **Expected:** source-bound provider, archive and public harness controls pass, with exact dispatch observed; their injected/offline evidence continues to report hosted acceptance pending.

```sh
cargo test --locked -p auctioneer-adapter-axum --test resource_profile
cargo test --locked -p auctioneer-cli --bin auctioneer-cli qualification::harness::providers::
cargo test --locked -p auctioneer-cli --test qualification_harness
cargo test --locked -p auctioneer-cli --test qualification_evidence --test bidders_resources --test resource_boot_parity
cargo run --locked -p auctioneer-cli -- bidders resources --check --all-adapters --capture-audit > "$RUNNER_TEMP/resource-audit.toml"
cargo run --locked -p auctioneer-cli -- bidders resources --check --all-adapters --audit "$RUNNER_TEMP/resource-audit.toml" > "$RUNNER_TEMP/resource-audit.md"
bash .github/workflows/scripts/test/reconcile-resource-fit.sh
```

- [ ] Refresh only current source/proof claims supported by the new audit/results. State unresolved new default-path storage/retention and existing opaque provider/allocator limits explicitly under their existing issue owners. Preserve original receipts, historical profiles and captured bytes. Commit with `prf_run ... git commit -m 'Refresh active SDK identity and ownership evidence'`.

## Task 6: Execute The Full Prescribed Implementation Matrix

**Files:** read the current workflows and their colocated scripts. Commit
audit/prior-checkpoint documentation before freezing the source for this
matrix; publish subsequent current-head results in the implementation PR
handoff and a private hashed execution ledger. Do not commit a receipt naming
its own candidate head, which would change that head. Do not edit CI to obtain
green.

- [ ] Commit any remaining tracked audit/prior-checkpoint documentation, freeze the candidate SHA, reclassify the complete diff against its actual base and refresh the validation inventory from `.github/workflows/test.yml`, `format.yml`, `ci-fastly.yml`, `ci-cloudflare.yml`, `ci-spin.yml` and `docs/testing/development.md`. Record every actual job/feature/target and its prerequisite. The command groups below are entrypoints, not a replacement for any additional authoritative workflow step. From this point, recording results must not create another source commit.
- [ ] Run the focused checkpoint before the broad suite. Then execute all current secure, workspace-default, workspace-insecure, CLI and evidence-producer lanes, including their secure fixtures/source inventory, feature predicates, browser-process controls and exact producer dispatch checks. Preserve the two broad-run producer skips because their separate owners below execute those exact cases; add no new skip.
- [ ] Run every explicit compiler/config/application-artifact/schema-probe owner, all adapter/conformance lanes, the three real deployment-target build/lint selections, and both workspace Clippy graphs. Preserve actual dispatch counts and the workflow's nonempty checks. Keep local heavy jobs sequential.
- [ ] Run actual Fastly guest and vendor controls as specified in Task 7, plus the existing Cloudflare dry-run and Spin runtime/manifest/package workflows. Read the actual hosted job/step outcomes for the final head separately from local results. A queued job or another head's result is not passing evidence.
- [ ] Record per-command tested SHA, exit, actual summary/result lines, ignored/filtered populations and actor. Required failures or missing executions block a ready claim. Reproduce the exact base in an owned detached reproduction worktree before describing a cause as pre-existing; otherwise call it unconfirmed. Route external blockers to the user/owner, keeping all acceptance assertions and thresholds intact.

### Complete Owner Commands And Prerequisites

Run these from the implementation worktree through `prf_run`, with the
development guide's real source checkouts, `rust-src`, targets, Wasmtime,
provider tools, loopback/process access and temporary outputs prepared.
`PREBID_SERVER_DIR` and `AUCTIONEER__BIDDER__SOURCE_DIR` have distinct roles;
schema/catalog-growth controls additionally need
`AUCTIONEER__TEST__CATALOG_REFERENCE_DIR`. Do not guess pins or manufacture
reference data. Follow the current workflow's setup values and scripts.

The secure lane's current owner commands are below. These include the explicit
config-data targets that workspace feature unification cannot replace:

```sh
./scripts/check-raw-json-fixtures.sh
./scripts/check-raw-json-fixtures-fixtures.sh
bash .github/workflows/scripts/test/check-libtest-result-fixtures.sh
bash .github/workflows/scripts/test/check-evidence-producer-selection-fixtures.sh
cargo test --locked -p auctioneer-macros --all-targets
cargo test --locked -p auctioneer-bidder --test registry_join --test catalog_alloc --test registry_source_conformance
cargo test --locked -p auctioneer-cli --test bidders_source --test bidders_import --test bidders_wave
cargo run --locked -p auctioneer-cli --no-default-features -- openrtb catalogue check --manifest crates/auctioneer-config-data/data/openrtb-2.6-source.toml --source crates/auctioneer-config-data/data/openrtb-2.6-source.md --catalogue crates/auctioneer-config-data/data/openrtb-2.6-catalogue.toml
cargo test --locked -p auctioneer-exchange --test source_preflight --test disclosure_policy_diff --test projection_scrub_bound --test privacy_policy_composition
cargo test --locked -p auctioneer-core --lib auction::audit::tests
./scripts/check-batch-rebase.sh
./scripts/check-roster.sh
./scripts/check-roster-fixtures.sh
cargo test --locked -p auctioneer-config-data --lib --test codegen --test disclosure_codegen --test gvl_archive --test smoke --test url_safety --test activity --test product_defaults_snapshot --test simple_fold --test usersync_config --test usersync_callback_validation --test bidder_bindings --test bidder_storage
cargo test --locked -p auctioneer-config --lib --test root_shape --features build-support
cargo test --locked -p auctioneer-bidder -p auctioneer-exchange -p auctioneer-core --all-targets
cargo test --locked -p auctioneer-bidder --lib source_objects_ -- --ignored
bash .github/workflows/scripts/test/verify-supplemental-source.sh
./scripts/check-secure-usersync.sh
AUCTIONEER__TEST__EXPECT_CONFORMANCE_SUITE=disabled cargo test --locked -p auctioneer-core --lib build_feature_tests
AUCTIONEER__TEST__EXPECT_CONFORMANCE_SUITE=enabled cargo test --locked -p auctioneer-core --lib build_feature_tests --features conformance-suite
cargo test --locked -p auctioneer-adapter-axum --test resource_profile --features auctioneer-core/conformance-suite
AUCTIONEER__TEST__EXPECT_CONFIG_OVERRIDE=enabled cargo test --locked -p auctioneer-adapter-axum --test resource_profile --features auctioneer-config-data/test-harness-override
```

Task 5 supplies the secure lane's capture/validate/reconcile resource commands
and SDK locator. The distinct broad and closed owners follow:

```sh
cargo test --workspace --all-targets --no-fail-fast -- --skip tests::selected_schema_source_producer_records_exact_real_dispatch_without_qualification --skip tests::controlled_native_acceptance_requires_all_producers_but_never_completes_the_full_catalog
cargo test --workspace --all-targets --features insecure-bidders --exclude auctioneer-config-data --no-fail-fast -- --skip tests::selected_schema_source_producer_records_exact_real_dispatch_without_qualification --skip tests::controlled_native_acceptance_requires_all_producers_but_never_completes_the_full_catalog
cargo test -p auctioneer-config-data --features 'insecure-bidders test-harness-override' --lib --test codegen --test gvl_archive --test smoke --test url_safety --test bidder_bindings --test bidder_storage
bash .github/workflows/scripts/test/verify-schema-source.sh 34 schema_selection --locked -p auctioneer-bidder -p auctioneer-exchange -p auctioneer-core
bash .github/workflows/scripts/test/verify-schema-source.sh 34 schema_selection --workspace
bash .github/workflows/scripts/test/verify-schema-source.sh 34 schema_selection --workspace --features insecure-bidders --exclude auctioneer-config-data
bash .github/workflows/scripts/test/check-cli-socket-isolation-fixtures.sh
bash .github/workflows/scripts/test/verify-cli-socket-isolation.sh full-cli
cargo test --locked -p auctioneer-cli --test resource_boot_parity
cargo clippy --locked -p auctioneer-cli --test resource_boot_parity -- -D warnings
cargo test --locked -p auctioneer-cli --no-default-features --all-targets
cargo clippy --locked -p auctioneer-cli --no-default-features --all-targets -- -D warnings
cargo build --locked -p auctioneer-adapter-axum --bin auctioneer-adapter-axum --example usersync_browser_config --features insecure-bidders
node --test scripts/tests/usersync-browser-shutdown.test.mjs
bash .github/workflows/scripts/test/verify-evidence-producers.sh schema-source
bash .github/workflows/scripts/test/verify-evidence-producers.sh controlled-native
bash .github/workflows/scripts/test/verify-schema-compiler-conformance.sh all
bash .github/workflows/scripts/test/verify-config-build-failures.sh
bash .github/workflows/scripts/test/execute-catalog-publication.sh
bash .github/workflows/scripts/test/verify-schema-core-secure.sh
bash .github/workflows/scripts/test/verify-schema-metadata-secure.sh
bash .github/workflows/scripts/test/verify-schema-core-development.sh
bash .github/workflows/scripts/test/verify-schema-metadata-development.sh
bash .github/workflows/scripts/test/verify-schema-source.sh 1 tests::compiler_private_layout_facts_cover_native_and_every_guest_abi --locked -p auctioneer-bidder
bash .github/workflows/scripts/test/verify-schema-source.sh 1 tests::selected_schema_probe_links_and_executes_the_source_bound_cohort --locked -p auctioneer-bidder
for adapter in axum cloudflare fastly spin; do
  bash .github/workflows/scripts/test/verify-schema-source.sh 1 "tests::actual_application_artifacts_${adapter}_retain_every_selected_validator_in_both_feature_lanes" --locked -p auctioneer-bidder
done
cargo test -p auctioneer-core -p auctioneer-adapter-cloudflare -p auctioneer-adapter-fastly -p auctioneer-adapter-spin --features conformance-suite --test fanout_conformance
cargo test --locked -p auctioneer-core --features conformance-suite --test bidder_handler_conformance
cargo test --locked -p auctioneer-core --features conformance-suite --test native_bidder_onboarding
cargo test --locked -p auctioneer-core --features conformance-suite,insecure-bidders --test native_bidder_onboarding
cargo fmt --all -- --check
find crates/auctioneer-bidder/src/bidders -type f -name '*.rs' -exec rustfmt --edition 2024 --check {} +
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --workspace --all-targets --features insecure-bidders -- -D warnings
cargo clippy -p auctioneer-core -p auctioneer-adapter-cloudflare -p auctioneer-adapter-fastly -p auctioneer-adapter-spin --all-targets --features conformance-suite -- -D warnings
```

For each row below, set `adapter` and `target` from that row and execute every
command following the table. These are compilation/lint checks, distinct from
guest execution and vendor packaging.

| adapter | target |
| --- | --- |
| cloudflare | wasm32-unknown-unknown |
| fastly | wasm32-wasip1 |
| spin | wasm32-wasip2 |

```sh
cargo check -p auctioneer-runtime -p auctioneer-openrtb -p auctioneer-config-data -p "auctioneer-adapter-$adapter" --target "$target"
cargo clippy --locked -p "auctioneer-adapter-$adapter" -p auctioneer-exchange -p auctioneer-privacy --all-targets --features conformance-suite --target "$target" -- -D warnings
cargo clippy --locked -p auctioneer-bidder --all-targets --target "$target" -- -D warnings
cargo test --no-run -p "auctioneer-adapter-$adapter" --features conformance-suite --test fanout_conformance --target "$target"
```

**Expected:** all applicable authoritative jobs and commands succeed at the
current head with their actual dispatch/gates, or the PR remains blocked with
exact evidence. No product checks in this section run for the planning PR.

## Task 7: Qualify The Selected Fastly Compatibility Controls

**Files:** existing Fastly adapter/CLI owner tests, provider scripts and current
evidence; tool declarations only where the audit justifies a change.

- [ ] Use the Fastly/Viceroy declarations in the reviewed root. Install with the existing `ci-fastly` scripts where compatible, and record any supported-host prerequisite. Create a private regular `GITHUB_OUTPUT` file, run `bash .github/workflows/scripts/ci-fastly/build-test-guest.sh`, read its sole validated `wasm` assignment and export it as `AUCTIONEER__TEST__FASTLY_LOGGING_WASM`. Do not substitute a stale guest binary or synthetic path.
- [ ] Run `cargo test -p auctioneer-adapter-fastly --test boot_logging -- --ignored` and `cargo test -p auctioneer-adapter-fastly --test manifest_health_stores -- --ignored`. Record actual host/guest counts and identities; require the same selected guest and matching real runtime. These are local guest controls, not hosted acceptance.
- [ ] Run `fastly compute build --package-name auctioneer` from the workspace root and `bash .github/workflows/scripts/ci-fastly/measure-package.sh` with its required temporary/output files. Record actual package/manifest/WASM digests and unchanged size gate. A direct Cargo build is not a vendor-packager substitute.
- [ ] Run the Task 5 provider archive/preparation controls using the exact 1.0.0 SDK scripts. For an actual managed-release compatibility receipt, follow the provider preparation guide's isolated build, receipt, bundle and offline verification procedure with the SDK-owned packaging script. Keep synthetic archive unit controls distinct from a built CLI/package bundle; no deployment, signing or store write is authorized.
- [ ] Execute the Cloudflare and Spin vendor workflow counterparts as well: Cloudflare's exact `npx --yes wrangler@4 deploy --dry-run --outdir out/cf` pipeline in its adapter directory plus the upload measurement script; Spin's ignored `manifest_usersync_cookie_keys` control, `spin build` in its adapter directory and the component measurement script. Use their workflow setup and exact log/output paths; preserve existing vendor limits. Hosted execution remains unqualified.
- [ ] Reconcile changed SDK default-path retained storage and the selected Fastly bookkeeping/response owners with current source-bound resource gates. Record unsupported/unknown provider facts and #51/#76 limitations rather than inserting a new numeric reserve. Record these post-freeze results in the PR handoff/private ledger. A genuine correction requires a new commit followed by the applicable complete current-head validation; do not commit merely to append a receipt for the old head.

## Task 8: Freeze The Consumer Receipt And Submit The Implementation

**Files:** new evidence record and implementation PR handoff. Trusted Server
changes/tests remain with its owner in a separate authorized worktree.

- [ ] Publish the coherent implementation branch through PRfection and verify its candidate head is the exact SHA validated by Tasks 6–7; a changed head requires a refreshed complete applicable matrix. Supply that candidate consistently for every selected Auctioneer dependency and applicable root patch, explicitly pending approval. Open the separate implementation PR against the actual default branch with the merged planning commit and `Closes #265`; merge is still gated by the consumer receipt and independent review. Final accepted handoff requires approval of that same head and receipts that still cover it; consumer verification must not wait for an approval that itself requires those results.
- [ ] Have the Trusted Server owner repin its actual consumer worktree, record its exact commit/lock/patches, and execute its affected raw-model controls. The current snapshot's relevant core model/policy owner commands are below; refresh additional response/protobuf/generated controls from that consumer's actual adopted code. `trusted-server-openrtb` alone does not test Auctioneer adoption because its manifest has no Auctioneer dependency.

```sh
cargo test --locked -p trusted-server-core --lib
cargo test --locked -p trusted-server-core --lib --features auctioneer
cargo test --locked -p trusted-server-cli --all-targets
cargo test --locked -p trusted-server-cli --all-targets --features auctioneer
cargo test --locked --manifest-path crates/trusted-server-integration-tests/Cargo.toml --test documentation_snippets
cargo check --locked -p trusted-server-adapter-fastly --features auctioneer --target wasm32-wasip1
```

- [ ] Capture the actual feature-off and feature-on consumer graphs using `cargo metadata --locked --offline --format-version 1 --filter-platform wasm32-wasip1` and the same command with `--features auctioneer`, plus `cargo tree --locked -p trusted-server-core --edges normal,build --target wasm32-wasip1` in each feature selection. Inspect the resolve graph reachable from the actual selected root, rather than equating every package in workspace-wide metadata with a runtime dependency. Preserve the feature-off model-only boundary and unchanged patch provenance.
- [ ] The present host feature stages config/bidder policy and has no engine dependency. Do not relabel it an engine graph. In a disposable owned external consumer, resolve the supplied `auctioneer-openrtb`, optional `auctioneer-core` and the host's selected EdgeZero adapter from their reviewed sources, using the same effective root compiler/regex patches. Obtain both model-only and engine-enabled metadata/tree receipts and verify one source/commit per shared SDK package and one Auctioneer revision. Record this as an external dependency-graph control, not an actual linked Trusted Server artifact or execution result. If #51 has supplied the real host engine graph by then, inspect that actual graph as well.

Use this complete disposable graph recipe after setting `auctioneer_head` to
the immutable candidate supplied for consumer verification. Accept its receipt
for final handoff only if that same head subsequently receives approval.
It creates no Rust source
implementation; the empty library is only a Cargo dependency root. The
compiler/regex patches are the applicable patches from the reviewed host root;
record any additional applicable host override rather than silently omitting
it. Generated lock/metadata/tree files stay private.

```sh
set -euo pipefail
test "${#auctioneer_head}" -eq 40 || exit 2
case "$auctioneer_head" in *[!0-9a-f]*) exit 2 ;; esac
graph_root=$(mktemp -d "$RUNNER_TEMP/sdk-consumer.XXXXXX")
mkdir "$graph_root/src"
: > "$graph_root/src/lib.rs"
cat > "$graph_root/Cargo.toml" <<EOF
[package]
name = "auctioneer-sdk-source-control"
version = "0.0.0"
edition = "2024"
publish = false

[features]
default = []
engine = ["dep:auctioneer-core", "dep:host-sdk"]

[dependencies]
auctioneer-openrtb = { git = "https://github.com/IABTechLab/auctioneer", rev = "$auctioneer_head" }
auctioneer-core = { git = "https://github.com/IABTechLab/auctioneer", rev = "$auctioneer_head", optional = true, default-features = false }
host-sdk = { package = "edgezero-adapter-fastly", git = "https://github.com/IABTechLab/edgezero", tag = "v1.0.0", optional = true, default-features = false, features = ["fastly"] }

[patch.crates-io]
jsonschema-macros-core = { git = "https://github.com/IABTechLab/auctioneer", rev = "$auctioneer_head" }
regex-automata = { git = "https://github.com/IABTechLab/auctioneer", rev = "$auctioneer_head" }
EOF
cargo generate-lockfile --manifest-path "$graph_root/Cargo.toml"
cargo fetch --manifest-path "$graph_root/Cargo.toml" --locked
cargo metadata --manifest-path "$graph_root/Cargo.toml" --locked --offline --format-version 1 --filter-platform wasm32-wasip1 > "$graph_root/model-metadata.json"
cargo tree --manifest-path "$graph_root/Cargo.toml" --locked --offline --edges normal,build --target wasm32-wasip1 > "$graph_root/model-tree.txt"
cargo metadata --manifest-path "$graph_root/Cargo.toml" --locked --offline --format-version 1 --filter-platform wasm32-wasip1 --features engine > "$graph_root/engine-metadata.json"
cargo tree --manifest-path "$graph_root/Cargo.toml" --locked --offline --edges normal,build --target wasm32-wasip1 --features engine > "$graph_root/engine-tree.txt"
```

Inspect both resolved graphs and their patch selections, not merely the exit
codes. Require the model-only normal/build closure to exclude the optional
engine/host SDK and the enabled graph to include both actual packages with one
source per SDK name; a successful metadata command without those populations
does not establish either boundary.

Before running the graph recipe, bound its exact prefix with empty, short,
long and nonhex heads and a valid 40-hex head. Invalid values must exit before
`mktemp` or any Cargo action; only the valid control may reach setup.

- [ ] Record the actual host release build command/profile and safe effective settings from its root manifest, Cargo configuration and compiler invocation; do not dump environment/configuration values. State explicitly which linked-artifact facts remain unbuilt/uninspected under #76. Neither standalone Auctioneer profiles nor the disposable graph prove the real host's effective artifact settings or memory fit.
- [ ] Require the consumer receipt to name the exact supplied Auctioneer head, actual Trusted Server commit, source/patch/feature graph, commands, nonempty results and executing actor. Any changed supplied head invalidates the receipt and requires rerunning affected consumer controls, validation and review. A post-merge squash SHA is a different supplied source identity and needs explicit reconciliation before adoption.
- [ ] Immediately before final accepted handoff, reverify the official release tag against the frozen SDK commit using the fresh remote check below. Retain the response with the current-head receipt. Missing access or a changed target blocks acceptance; cached lock/metadata output does not replace this check. Store the post-freeze consumer/tag receipt in the PR handoff/private hashed ledger, without changing the source head.

```sh
set -euo pipefail
tag_refs=$(git ls-remote --exit-code --tags https://github.com/IABTechLab/edgezero refs/tags/v1.0.0 'refs/tags/v1.0.0^{}')
resolved_tag=$(printf '%s\n' "$tag_refs" | awk '$2 == "refs/tags/v1.0.0" {direct=$1} $2 == "refs/tags/v1.0.0^{}" {peeled=$1} END {print (peeled != "" ? peeled : direct)}')
test "$resolved_tag" = cfcbfd2f41934176bef8f1c48b5a91a927a42e28
```

Bound this gate with lightweight and annotated/peeled tag rows using the
platform's `awk`, and confirm that no rows, a different commit and a failed
remote command all refuse. Shell syntax checking alone does not parse awk.

- [ ] Before requesting implementation approval or merging, re-read the PR head, reviews, all thread pages and checks; compare the head against validation and consumer receipts. Missing consumer evidence keeps #265 open and blocks merge/readiness, including automatic issue closure. Do not mark ready until its actionable work and required checks are complete; at handoff the PR must be open, non-draft and at the intended head. REVIEWER owns finding acceptance; the user owns the merge decision.
- [ ] After a permitted merge into the default branch, record/read back the merge SHA, verify A1–A7 and issue closure, and perform only PRfection's non-forcing owned-resource cleanup. Keep committed spec/plan/evidence and all GitHub review history. Do not close #51/#76 or claim linked-host acceptance.

**Expected:** one immutable source handoff with current-head implementation
validation and an attributed Trusted Server rerun. Unavailable consumer access,
freshness failures or missing actual host facts remain explicitly assigned
blockers/limitations; they receive no pass credit from this plan.
