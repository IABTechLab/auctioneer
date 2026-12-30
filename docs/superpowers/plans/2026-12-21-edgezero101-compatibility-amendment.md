# EdgeZero compatibility amendment implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development to execute the bounded tasks with specification review followed by code-quality review. Steps use checkbox syntax for tracking.

**Goal:** Complete the two approved compatibility amendments for #284 without changing the selected dependency tuple, resource ceilings or existing acceptance gates.

**Architecture:** Keep Fastly configuration in its adapter, use the selected vendor's supported custom frontend for packaging, and keep the response source protocol private to its existing owner. Reuse the current typed CLI, counted decoder, authenticated-source verifier, test targets and workflows.

**Tech Stack:** Existing Rust/Cargo, selected EdgeZero/provider tools and Python standard library. Tool/dependency selections remain owned by .tool-versions, workspace declarations and Cargo.lock.

---

## Approved inputs and sequencing

The maintainer explicitly approved both written amendments on 2026-12-21:
[specification](../specs/2026-12-21-edgezero101-compatibility-amendment-design.md)
at `83ee30bb1a0c4570ce4a1a8d912e2436b8c2257c`, SHA-256
`52d140086cd2d657b62f4cc52ed03ce8fd2e3f217be5b940b35770f0ee9f6082`.
This follows independent document review and its bounded clarification readback.

This supplements the already merged [upgrade plan](2026-12-17-edgezero101-dependency-upgrade.md);
it does not create a separate feature or waive its final-head, review, merge,
post-merge refresh/drift or issue-closure requirements. Record/read back the
maintainer decision with the specification identity in #284 when publishing
the reviewed amendment. Do not edit the approved specification or frozen packets
to make a later implementation look approved.

First finish/review the active Cargo output-layout correction. Keep its private
baseline and staged verification receipts distinct from later tuples. Then
execute the following tasks serially. A separate read-only audit may run
concurrently; never overlap worktree mutations, ownership wrappers or heavy Cargo
jobs. Every command that writes, builds, tests, commits or pushes uses Creator's
saved prf_run from the main checkout, in this cycle's owned worktree.

Pubmatic is an existing-semantics correction and may complete before the two
material migrations. Independent Linux typed-layout capture/reviews may run
between source tasks when granted the serialized slot. Neither supplies a
private-protocol proof or final qualification.

All commands below are **planned**, not executed evidence. Use the existing
development guide's actual SDK/source/tool prerequisites and retained incremental
target/cache with two Cargo jobs. Confirm every filtered command dispatches
the intended nonzero roster. Never lower workload sizes or raise limits.

## Task 1: Correct ignored Pubmatic SDK values

**Files:** provider src/bidders/pubmatic/request.rs and its inline tests;
the bidder-owned raw-json-fixtures.allow only for justified lexical controls.
Preserve src/bidders/pubmatic/tests/allocation_conformance.rs and the existing
tests/bidder_request_allocation.rs workload/budget oracles.

- [ ] Run the existing request_collection_growth_does_not_retain_parameter_maps_or_prepared_impression_vectors control in bidder_request_allocation; retain its actual allocation refusal before repair.
- [ ] Add inline selected/ignored SDK controls: escaped recognized keys, duplicate selected fields, prebid-pair versus flat-pair precedence and selected shape behavior. Use json! for valid semantic fixtures; duplicate/escape/malformed syntax controls use the existing narrow fixture gate.
- [ ] In SdkFieldsVisitor, determine source/version/prebid slot from the existing borrowed raw key before reading its value. For a selected slot, call next_value for &RawValue and retain replace/duplicate refusal. For no slot, consume IgnoredAny through the parent decoder. Leave SdkFields::parse, raw_sdk_key, pair and serialization semantics unchanged.
- [ ] Verify ignored malformed syntax still refuses by exercising the visitor directly, rather than constructing an invalid RawValue. Genuine selected RawValue objects keep upstream validation.
- [ ] Run the exact former failure, the full existing allocation target and affected Pubmatic request/protocol controls. Preserve 8192-entry and large-payload controls and independent allocation thresholds.
- [ ] Run provider cfg(test) strict Clippy and existing fixture/format checks. Freeze the scoped diff and receipts; obtain independent SPEC then QUALITY review before committing.

Expected focused commands:

```sh
cargo test --locked -p auctioneer-provider --test bidder_request_allocation request_collection_growth_does_not_retain_parameter_maps_or_prepared_impression_vectors
cargo test --locked -p auctioneer-provider --test bidder_request_allocation
cargo test --locked -p auctioneer-provider --lib bidders::pubmatic::request::tests::
cargo clippy --locked -p auctioneer-provider --lib --tests -- -D warnings
```

Correct a filter to the actual listed owner if necessary; zero dispatched tests
are not acceptance. A passing measured workload supplies no generic parser,
stack, physical-memory or provider-fit proof.

## Task 2: Bind the private response protocol to authenticated source

**Files:** tests/schema_source_conformance.rs and
tests/schema_build/compiler_layout.rs in auctioneer-provider.

- [ ] Expose only the existing source_inputs fact reader within this integration-test crate. Leave full archive/install-tree verification, canonical/source/member/byte/directory bounds and refusal helpers private and unchanged.
- [ ] Add a source correspondence control using existing locked metadata/registry/feature/normal-edge joins. Select the JSON implementation, core trait provider and re-export bridge by independently fixed reviewed identities, not by the current lock alone.
- [ ] Authenticate each complete installed source tree against its cached archive and locked archive checksum through that reader. Then enforce the fixed complete-member oracles in the approved specification, taken from the prior authenticated held package packet.
- [ ] Recheck selection/source inputs before finishing. Bind the production session owner as the consumer, not a marker-literal/comment-only snapshot.
- [ ] Add fictional copied-source/archive controls for missing/duplicate package rows, wrong source/feature/provider edge/checksum, missing/corrupt archives, missing/additional/changed members and coordinated lock/archive/source drift. Fixed reviewed oracles must still refuse that coordinated drift.
- [ ] Preserve existing archive traversal/duplicate/nonregular/symlink and member/byte/directory boundaries. Use disposable fixture copies; never mutate the real Cargo cache.
- [ ] Run the source correspondence test and its owning inline refusal cases with nonzero dispatch. Preserve the old compiler/source controls and all frozen audit files.

No production startup source-file inspection, new registry service, source import,
dependency, unbounded extractor or copied verifier is introduced. The existing
data-only registry projection is not source authentication.

## Task 3: Migrate all four response captures together

**Files:** provider src/response_decode/session.rs; inline tests and existing
response_envelopes, response_envelope_limits, response_node_budget and
response_body_is_sealed integration owners.

- [ ] Record the existing reserved-capture public regression returning the wrong class. Keep its expected code 4/fixed diagnostic unchanged.
- [ ] Extend controls across captured root fields/extensions, captured seat fields and candidates; independently vary plain/escaped reserved keys, later-member position and ordinary marker strings. Preserve typed standard-field and candidate-local extension behavior.
- [ ] Implement one private borrowed-span seed/visitor beside Session. Its construction receives the session's original immutable source and a monotone capture boundary. Do not implement Serialize, export a constructor/accessor or add an arbitrary target/delegate API.
- [ ] The seed requests the exact source-owned raw newtype dispatch. The visitor accepts exactly one expected synthetic map key and one borrowed-string event followed by completion; reject owned strings, missing/extra entries and other protocols.
- [ ] Add inline private-protocol refusal controls with a valid before-state: foreign/empty spans, overlap, repeated/out-of-order captures, owned payload/key fallback, wrong/missing keys or values, incomplete/extra map events and checked range/boundary errors. Vary each independently and assert capture-boundary and spent-ledger/refusal state. Use owner-private synthetic events without exposing a production entry point or forging references.
- [ ] Set structural provenance only on capture/protocol-owned observations. Do not blanket-reclassify the outer raw deserialization error: malformed JSON failing before the private visitor must remain Syntax/code 14. Test that distinction alongside protocol-owned structural/code-4 refusals and unchanged fixed diagnostics.
- [ ] Validate each borrowed string's checked start/end range against the original source and the previous capture boundary. Require nonempty, ordered, disjoint contained spans and advance the boundary once. Do not reconstruct or cast RawValue.
- [ ] Replace all four source capture sites atomically: root extension, other root values, other seat values and candidate array entries. Pass the resulting borrowed text immediately into Session::field/candidate's existing counted functions; no raw span survives the call.
- [ ] Keep lexical source admission, 64-depth guard, end validation, DTO required/duplicate rules, original opaque numeric source syntax and typed numeric/shape rules.
- [ ] Preserve parser-owned sticky structural refusal and one shared spent byte/node ledger. Structural refusal must not become recoverable extension syntax or be inferred from upstream diagnostic text. A whole-source failure retires earlier successes/errors.
- [ ] Keep the exact checked 4B source-length scan reservation and B typed allowance. Audit source/captured UTF-8/typed dispatch correspondence and diagnostic-internal work separately; this is not instruction-count/numeric adequacy. Any new transient state must remain within existing ownership/envelopes without inventing free storage or target qualification.
- [ ] Run existing inline ledger/work/overflow/allocation/rollback tests plus public response/sealing controls. Verify both feature lanes through their normal owners. No new test binary is needed.

Expected public checkpoint:

```sh
cargo test --locked -p auctioneer-provider --test response_envelopes --test response_envelope_limits --test response_node_budget --test response_body_is_sealed --test bidder_response_conformance
cargo test --locked -p auctioneer-provider --lib response_decode::session::tests::
cargo clippy --locked -p auctioneer-provider --lib --tests -- -D warnings
```

List and correct actual module filters before claiming dispatch. Add missing
meaningful cases for syntax, invalid UTF-8 and trailing input separately;
standard failures in both field orders; successful siblings followed by fatal
refusal; shared ledger exhaustion/reattachment/concurrency; and no returned span.
Retain independent literal expectations and existing allocator/process isolation.

Obtain SPEC then QUALITY review over Tasks 2–3 together. A new unsupported
source branch, changed accounting protocol or inability to fit existing bounds
returns to design review; do not repair it with a weaker predicate.

## Task 4: Implement the Fastly Cargo packaging helper

**Files:** create adapter-fastly/scripts/build_package.py with inline unittest
controls; root fastly.toml moved to adapter-fastly/fastly.toml; root edgezero.toml;
.gitignore. The full adapter paths are under crates/auctioneer-adapter-fastly/.

- [ ] Add helper tests with fictional Cargo metadata/artifact JSON and disposable files. Independently test package ID, canonical manifest/source, binary name/kind/crate type, profile, build process/final record success, executable path, missing/ambiguous/foreign/host/library artifacts and target-directory overrides.
- [ ] Include incremental/fresh success, absent explicit artifact with stale conventional artifact present, traversal and source/destination symlinks. Before each refusal assert the destination exists; verify unchanged destination bytes.
- [ ] Implement metadata selection for exactly the current adapter package/bin and effective Cargo target_directory. Read the selected Rust release from the workspace tool file; require active Cargo/compiler selection to match without embedding a release literal.
- [ ] Invoke Cargo with locked explicit package/bin, release profile and wasm32-wasip1 target and JSON output. Honor Cargo configuration/environment target-directory resolution. Require process success plus final successful build-finished.
- [ ] Select one matching guest artifact from this invocation, enforcing package/target/source/profile/path correspondence. Refuse stale path search, ambiguity, wrong target or missing current output. Accept normal incremental success.
- [ ] Copy the selected regular WASM through a safe temporary file and atomic replacement into adapter bin/main.wasm. Preserve target caches and source/configuration/operator files. Reject unsafe path/symlink inputs.
- [ ] Move only the tracked empty baseline, set language to Other and scripts.build to the Python helper, and change the root manifest declaration to the nested canonical path. Keep inherited Cargo metadata and the SDK's shared path guards/typed dispatch.
- [ ] Update direct Fastly commands to use the adapter directory. Add the nested lock-file ignore and retain the legacy lock ignore. Add no root alias, symlink or duplicate compatibility manifest.

The helper is standard-library-only. Python 3 becomes an explicit packaging host
prerequisite. Its tests remain beside its implementation and run without a new
product CLI flag:

```sh
python3 -m unittest discover -s crates/auctioneer-adapter-fastly/scripts -p build_package.py
```

## Task 5: Restore real local Fastly commands safely

**Files:** CLI application.rs config_contract tests; adapter manifest_health_stores
and manifest_usersync_cookie_keys tests; existing provider qualification owners.

- [ ] Change live manifest readers to the nested file. Leave synthetic/historical package-local fastly.toml fixtures intact.
- [ ] Add a disposable project using the real crate/manifest declaration. Exercise actual untyped provision, direct typed provision, typed config push and diff through the existing SDK seam.
- [ ] Cover dry-run/no-write, repeated idempotent provision, envelope payload and independent integrity expectation, equal/changed diff exit codes, required-secret/path failures before writes and custom comments/content preservation.
- [ ] Preserve unrelated config entries, health/keyring environment-backed entries and externally file-backed secrets, including relative-path meaning. Assert before-state presence before removal/refusal.
- [ ] Run cleared child environments without provider credentials; accidental provider CLI/cloud invocation must fail the test. No operator store, deployment or main-checkout operation.
- [ ] Run the actual application config_contract owner and Fastly manifest targets. Check ignored/feature-owned cases belong to their existing guest parent rather than silently counting skips as passes.

Expected focused commands:

```sh
cargo test --locked -p auctioneer-cli --bin auctioneer-cli application::config_contract::
cargo test --locked -p auctioneer-adapter-fastly --test manifest_health_stores --test manifest_usersync_cookie_keys
```

## Task 6: Preserve qualification and immutable release ownership

**Files:** CLI qualification/harness/providers/{preparation,artifacts,sdk,archive}.rs
and qualification/harness/native/system.rs, changing only implicated owners.

- [ ] Update the source-backed release fixture's live manifest read and minimal
source fixture. Keep release archive members named fastly.toml/bin/main.wasm.
- [ ] Keep root fastly.toml as an absence watch in both source inventories.
The nested manifest/helper remain covered by crates; add .tool-versions
explicitly to both source inventories/receipts because the helper reads it.
- [ ] Test accepted tracked inputs, mutation, deletion/restoration,
untracked/ignored replacement, symlink refusal and legacy root reappearance.
Preserve existing excluded/unowned-input refusal behavior.
- [ ] Extend nested release-reference positive/mismatch controls only where
needed; do not relax exact archive membership, receipt/source/digest checks.
- [ ] Preserve the managed precompiled compute pack path and exact receipt WASM
through stage_fastly. Never use the rebuilt/annotated CI package in its place.
- [ ] Keep ignored adapter bin/pkg outputs in strict source inventory.
Run qualification against clean isolated sources, not a tree polluted by vendor
outputs. Add no broad generated-output exclusions.

Run qualification_harness and affected provider/native unit owners with their
real feature prerequisites, then applicable source/import and lint controls.

## Task 7: Update provider CI and operator documentation

**Files:** .github/workflows/ci-fastly.yml; its measure-package.sh;
README.md; docs/testing/development.md and provider-handlers.md;
docs/deployment/usersync-cookie-keys.md; current upgrade audit/verification.

- [ ] Change the real vendor invocation to the adapter directory and update
measurement/upload paths to adapter pkg/auctioneer.tar.gz together.
Retain vendor packaging, exact guest controls, timeouts and original size ceiling.
Keep substantial workflow logic in the existing script owners.
- [ ] Document the Python prerequisite, direct build/serve examples and new
artifact path. Explain that Other replaces the old Rust frontend preflights
with the repository's compiler/target/artifact checks; list optional annotation
differences without inventing equivalent package metadata.
- [ ] Explain manual migration of service IDs, policy, custom content/scripts
and file-backed secrets/relative paths. Do not automatically copy/reset state.
- [ ] Validate local links, examples, formatting and file consistency. Do not
rewrite frozen records or old captures.
- [ ] Run the existing Fastly sequence in CI: exact library-test guest, ignored
logging and health-store controls against real Viceroy, actual vendor build,
actual nested package measurement/upload. Inspect emitted package members and
canonical manifest bytes. No provider deployment or credentials are needed.
- [ ] Any optional local vendor execution first redirects all Fastly state
into task-owned disposable paths. A help invocation can initialize config;
never probe against the user's ordinary Fastly state.

Fastly's SDK direct Cargo build does not prove vendor packaging. Common vendor
BuildToolchain execution/WASM validation/packaging remains; its Rust-specific
frontend constraints and optional dependency annotations do not execute under
Other. Preserve those distinctions in evidence.

Obtain independent SPEC then QUALITY review over Tasks 4–7 before committing.

## Task 8: Complete the existing final acceptance and handoff

- [ ] Freeze all source changes before the full current-head hosted matrix.
Classify the complete diff against its actual stack base as code-bearing.
Use existing workflow owners; inspect actual steps, nonzero rosters and skipped
downstream steps separately. No required checks are disabled or weakened.
- [ ] Complete original Tasks 6–8 resource producer/consumer, all separate
artifact/private-layout/guest probes, four adapter contracts and graph guards.
Prior tuples and source-equivalence observations are not current-head CI.
- [ ] Finish the independent GNU typed-layout capture, fact SPEC/QUALITY reviews
and bounded oracle adoption without fitting constants to failed totals or
claiming guest/physical/stack qualification.
- [ ] On the stable publication head, run the original exact tag, complete
registry/yank/cutoff partition, reqwest/OpenSSL and chrono/time/model/engine graph
guards. Recheck unchanged head and input cleanliness afterward.
- [ ] Reserve the originally authorized exactly two live forced TLS refreshes
for that final head, one native and one Linux in disposable extractions.
Do not retry a failed forced run or fetch early to consume the authorization.
Compare retained immutable archive bytes and record actual hosts/counts.
- [ ] Publish source/evidence revisions and update draft PR #289. Keep tested
source SHA, actual CI synthetic merge/tree and external runner attribution clear.
Hand off non-draft only after applicable verification and accepted limitations;
request independent review without approving or resolving findings.
- [ ] Do not merge on this specification approval. Keep the explicit stack
instruction, current-head approval/merge gates and Refs #284 exception.
Close #284 only after integration and its required post-merge refresh/drift
readbacks satisfy the original acceptance criteria.

Missing prerequisites, jobs that never dispatch, source/premise drift and failed
checks remain blocking, with exact diagnostics and next owners. No passing
functional test, document approval or updated dependency lock supplies a waiver.
