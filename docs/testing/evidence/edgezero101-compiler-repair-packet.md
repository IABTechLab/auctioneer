# Final repaired compiler source tuple

**Status: FROZEN FINAL SOURCE-TUPLE PACKET, 2026-12-20 — explicit maintainer decision pending.** Actual Rust/API specification and code quality reviews passed; the independent diagnostic-design review approved its separate proposal. This packet binds the exact repaired compiler source and corresponding source/hash-reader adoption request. It does **not** request or establish new numeric/resource applicability, coefficient approval, N1 or complete qualification. Conditional source/schema applicability and common-incompleteness semantic gates remain obligations. The [approved staged packet](edgezero101-compiler-premise-packet.md) and its [earlier decision](https://github.com/IABTechLab/auctioneer/issues/284#issuecomment-7899129887) remain historical and do not approve this repaired tuple. The docs-only freeze commit is identified externally by its SHA; it is not a coherent source commit or publication. No remote action occurred.

The defect is observed, rather than inferred: the exact prepared owner compiled the held graph and dispatched one test, which failed at the successful explicit-expansion assertion with `explicit cache lowering: unknown reference memo operation` (exit 101; 0 passed, 1 failed, 1187 filtered). The preceding non-explicit object expansion and actual `key_evaluated` call assertion passed; the array and ambient-absence assertions were not reached. Do not claim those later controls executed.

The design and checkpoint sections below preserve their status at those earlier points. Future-tense, “no implementation yet,” “reviews pending,” and source-preservation statements are historical checkpoint evidence. Both design reviews preceded implementation. The [final frozen decision scope and bindings](#final-frozen-decision-scope-and-bindings) below give the current review status and exact candidate; no earlier numeric approval transfers to it.

## Source basis and proposed boundary

The authentic runtime `jsonschema` archive checksum is `4c61a58bdc092eb91bc2b8753f82109b0a317b892cc74da6e56141375da9326b`. Its independently authenticated original `src/lib.rs` and `src/validator.rs` match the selected metadata source byte-for-byte. Private `upgrade-run/task4-resolution/repair-source-read-receipt.json` binds both member hashes. Upstream runtime source, not the old lowerer's output or its layout constants, supplies the semantic expectations:

| Authenticated source owner | Relevant contract |
| --- | --- |
| `jsonschema-0.66.1/src/validator.rs:111–158` | `MemoKey::{Container(NodeIdentity), Scalar(u64)}` and `ScalarScopes::{open, opened}`, start/end/unwind cleanup. |
| `jsonschema-0.66.1/src/lib.rs:3655–3950` | Ambient reference/evaluated memo ownership, clears, scalar acquisition, visit/cut accounting, scoped keys and callback order. |
| `vendor/jsonschema-macros-core/src/context.rs:348–360` | Exact predicates `uses_ref_memo()` and `keeps_ref_results()`; the former also includes `kept_evaluation_calls > 0`. |
| `vendor/jsonschema-macros-core/src/codegen/emit_root.rs:203–211,415–438` | Per-run clear calls, `__evaluation_scope`, dynamic-scope emission. |
| `vendor/jsonschema-macros-core/src/codegen/keywords/unevaluated.rs:24–37,432–448` | Re-entry `cut`, retained key/item call shapes and evaluation counter. |
| `vendor/jsonschema-macros-core/src/codegen/explicit_cache.rs` | Existing closed AST lowering, context ownership, pointer/dispatch ABI checks, constructor forcing and reset owner. |

The proposed implementation stays in the third explicit-cache patch/lowerer and its owner-local controls. Rebase the patch against the same authentic archive and unchanged first/second patch results. Preserve original-pattern regex construction, constructor/initializer behavior, public boolean-only cache ABI, method/backend refusals and all unknown-state/unknown-operation/arity refusals. Do not add a runtime dependency, use ambient memo functions, import private runtime source, introduce unsafe code, generate Rust strings, or recapture upstream snapshots. Generated support must continue using `quote!` and structured `syn`.

## Conditional state and helper emission

Use explicit source-derived compile-time groups:

- `refs = ctx.keeps_ref_results()`.
- `evaluated = ctx.kept_evaluation_calls > 0`.
- `memo = ctx.uses_ref_memo()`; assert its correspondence to `refs || evaluated` in owner controls.
- `evaluated_dynamic = evaluated && !ctx.looked_up_stacks.is_empty()`.

Generate the private `__RefMemo` context field, initializer and support only for `memo`, and remove the exact ambient memo import whenever `memo` is true. A schema without either kind of memo retains no memo field or helper. Preserve the existing reference cohort's `results`, `scoped_results` and dynamic-scope storage rather than opportunistically shrinking its established structure during this fix. The proposed new fields/types have these exact predicates:

| Field/type/helper group | Emission predicate | Proposed content |
| --- | --- | --- |
| `__RefMemo`, context field/initializer, shared `visits: u32` | `memo` | Caller-owned, private, no public `Default` or `Clone`. |
| Ordinary/scoped result maps | `refs` | Existing optional maps with the instance component replaced by the local `__MemoKey` below. |
| Local `__MemoKey`, scalar scopes and scalar start/end/clear helpers | `refs` | Source-derived container/scalar representation and open-scope lifecycle. |
| Existing `__RefScopes`, optional scope storage and `__ref_memo_scope` | `refs OR evaluated_dynamic` | Preserve the existing ref cohort; support evaluation-only dynamic scopes without generating it for evaluation-only constant scope. |
| Optional key and item result maps, `cuts: u32`, evaluated clear/cut/key/item helpers | `evaluated` | Generate both evaluation map kinds as one source-derived group, matching upstream `clear_evaluated`; no speculative per-keyword compiler counter is added. |
| Ordinary/scoped clear and is-valid helpers | `refs` | Reset only the relevant result map and scalar open stack, then preserve the original per-operation ordering. |

`__evaluation_scope` is a `usize` helper, not a boolean validator. Add its exact generated name to the already closed helper-threading recognition beside `__dynamic_scope`, so both constant and dynamic variants receive the context, and the dynamic call forwards it. Keep the existing noncapturing key/item function-pointer lowering at arities three/four and its lexical binding rules. Do not broadly admit arbitrary integer-returning helpers or rewrite external/shadowed callable names.

## Exact scalar key and lifecycle proposal

Define a private generated enum with the upstream semantic alternatives:

```text
__MemoKey = Container(jsonschema::json::NodeIdentity) | Scalar(u64)
__ScalarScopes = { open: Vec<(NodeIdentity, u64)>, opened: u64 }
```

The results/scoped-results keys become `(target_address, __MemoKey)` and `(target_address, dynamic_scope_id, __MemoKey)`. This is an explicit new representation requiring planning review and fresh layout/source evidence. No byte count, allocator bound or old layout approval is transferred to it.

Acquire a container key directly from `container_identity()`. Otherwise obtain `identity()`; if absent, call the target without memo retention. For a scalar identity, reuse only the **last open** matching identity and return `opened = false`. Otherwise increment `opened` using the authenticated upstream arithmetic semantics, push `(identity, opened)` and return the fresh scalar activation with `opened = true`. Do not search all older stack entries, equate a scalar key to its address alone, or keep a scalar activation after its outermost normal return. Temporary property-name scalar addresses may be reused for different values, making those alternatives incorrect.

After the memoized callback normally returns, pop exactly once when this call opened the activation. Nested reuse does not pop. A hit follows the same start/end discipline. Keep the monotonically assigned activation counter across run clears, matching source; clearing the open stack does not reset `opened`. No novel overflow fallback, saturating counter, memo cap or new public failure return is proposed: any departure from the authenticated arithmetic/semantics must return to design review.

A callback unwind may leave an open activation and generated reference marks. Preserve the existing recovery model: the next public entry resets generated stacks and executes the appropriate root clear; ordinary/scoped clear drops its result map and clears scalar open scopes. Old open activations must not survive into a new validation. Do not invent an unwind guard, unsafe restoration or ambient Drop hook. The cache's ordinary owned-field Drop releases maps, boxed keys, vectors and scope storage; no state escapes into a thread local or global owner. Add explicit tests for next-call recovery and independent contexts. If cleanup at the moment of unwind rather than next entry is required, that is a new lifecycle decision, not implied here.

## Closed operation/ABI table

These are source-call arities **before** the lowerer appends `&mut __SearchCache`. Validate each exact arity and required emission group, retain rejection of every other memo operation, and remove backend/generic path arguments only when replacing the known operation with its concrete serde helper. The generated helper must not accidentally retain a `Json` type parameter from the ambient generic ABI.

| Ambient operation | Input arguments | Required group |
| --- | --- | --- |
| `clear` | 0 | `refs` |
| `clear_in_scope` | 0 | `refs` |
| `scope` | 1 | `refs OR evaluated_dynamic` |
| `is_valid` | 2 | `refs` |
| `is_valid_in_scope` | 3 | `refs` |
| `clear_evaluated` | 0 | `evaluated` |
| `cut` | 0 | `evaluated` |
| `key_evaluated` | 5: target, instance, object, key, scope identity | `evaluated` |
| `item_evaluated` | 6: target, instance, array, index, item, scope identity | `evaluated` |

All lowered callbacks receive the caller's same mutable context. Copy any map hit into a local bool and end the lookup borrow before invoking another helper/callback. Compute a dynamic scope identity before constructing a map key; no scope/map borrow may cross a callback that can recursively mutate the context. Evaluate callback arguments once, in the original order. Exercise the generated dynamic variant in a real compiled probe to catch nested mutable-borrow or function-pointer signature mistakes; AST expansion alone cannot establish this.

## Evaluation maps, cuts and call order

Key evaluation uses optional `HashMap<(target_address, scope_id, NodeIdentity), HashMap<Box<str>, bool>>`; item evaluation uses optional `HashMap<(target_address, scope_id, NodeIdentity, index), bool>`, following the already established explicit-cache use of standard `HashMap` rather than importing upstream's hasher. Only container identities participate; noncontainers call the evaluator without evaluation memoization. Key ownership copies a name into `Box<str>` only when inserting a retained result.

On a miss: snapshot `visits`, increment it with wrapping `u32` arithmetic, snapshot `cuts`, invoke the evaluator with the full mutable context, then retain its bool only if the wrapping visit difference meets the independently sourced sixteen-visit threshold **and** the cut counter still equals its snapshot. `cut()` increments `cuts` with wrapping arithmetic. Do not retain a result computed through a cut re-entry. On a hit, return the copied bool without callback execution. Keep visits shared with ordinary/scoped reference results; do not substitute a per-key count or use the new helper's observed output as its expected threshold.

`clear_evaluated` drops both evaluation maps before each applicable run. Preserve upstream's long-lived visit/cut counters and dynamic-scope identity cache rather than resetting them gratuitously. Ordinary/scoped ref retention keeps its existing sixteen-visit behavior; the cut condition applies to the evaluated-result retention path. Every lookup/insert borrow is short and is released before recursive target/scope evaluation. No `RefCell` map guard or mutable field reference crosses a callback.

## Independent controls and execution owners

Keep all existing fixtures, assertions, process/allocator isolation, required features and limits. Add the following within existing owners using `serde_json::json!`, `quote!`, `syn` and the established compiled-fixture/probe machinery. This is a proposed test design, not executed evidence.

| Existing owner | Proposed independent controls |
| --- | --- |
| `schema_source_conformance` prepared regression | Preserve its source exactly for first repair/GREEN. Require both object/key and array/item positives, successful explicit expansion, and zero ambient calls; retain the observed pre-repair RED. |
| Lowerer inline tests and `schema_cache_controls` AST controls | Exact operation arities, wrong-arity and unknown-operation refusals; absent/present memo state for neither/ref-only/evaluation-only/mixed groups; constant/dynamic `__evaluation_scope` signatures and context forwarding; preserved shadowing/pointer rules; no ambient memo calls or thread locals. |
| `schema_cache_controls` compiled semantic controls | Object and array unevaluated-reference allow/refuse pairs against literal independent verdicts and the independent runtime/non-explicit validator; repeated acyclic references and recursive/dynamic scopes; distinct keys/indices, different scoped targets and branch re-entry. Check mutations in place, new calls and interleaved independent contexts. |
| Existing fake-bidder cache fixtures and the selected new bounded control below | A property-name/scalar fixture with sufficient repeated reference visits to exercise retention, distinct property-name values whose temporary address can be reused, nested same-scalar reuse and a nested different scalar. Require literal allow/refuse verdicts before/after mutation, not only equality between two generated implementations. Prove the retention/cut branches execute through deterministic owner-local callback counts or direct generated-support probes without changing the serving ABI. |
| New bounded `schema_build::execute_generated_control`, called from existing `schema_build_cases`; complementary callback controls in `schema_cache_controls.rs` | Execute the real generated private support for exact 15/16/17 visits, cut suppression, scalar identity reuse and reset/Drop cases. Keep schema-fixture callback/verdict controls for actual generated-call correspondence. The helper is proposed new test-only code, not an existing runtime-probe capability. |
| Existing constructor/cache and ABI refusal owners | Concurrent/repeated initialization, cached construction-error/no retry, original-pattern oversize refusals, caller-cache ownership, method/backend refusals and isolated process behavior unchanged. |
| Existing source/layout/producer/handoff/report owners | Fresh emitted source/call joins, actual context/element layouts and allocation ownership; preserve all resource refusals, coefficients, final completeness gates and frozen expected captures. Missing work coverage remains a common incompleteness/refusal, not a target-layout excuse. |

### Selected pre-decision bounded functional execution route

**Selected design:** add one new test-only `pub(super) execute_generated_control` helper within existing `schema_build/mod.rs`, with its cases called from existing `schema_build_cases/mod.rs`. No trybuild dependency, new integration target, production API, Catalog execution API, alternate source resolver or approval flag is added. This is the selected execution route, not a fallback. It is proposed implementation work; no helper or repair has been implemented at this checkpoint.

`schema_cache_controls.rs` already compiles real macro fixtures, including `PanicReference`, `Revisited` and `ScopedRevisited`, with crate-level `test_panic`/`target` callbacks. Preserve `caught_callback_panics_cannot_leave_permission_granting_reference_marks`, `revisited_reference_results_do_not_survive_a_new_validation_or_cross_contexts` and `independently_owned_caches_interleave_without_cross_request_state`. Add independent per-test/thread callback counters there as complementary generated-schema semantic controls, with explicit reset guards across parallel cases and caught panics. These existing fixtures do not already provide direct private-state/count probes. `Catalog::check_generated_source` at `schema_build/mod.rs:1511` is compile-only and is not used or relabeled as the new runtime route.

#### Narrow factoring and canonical guards

The current `manifest(root_manifest)` at `schema_build/mod.rs:318` first validates the root's exact two patch declarations, then calls `schema_vendor::verify(&root())` and `schema_regex_vendor::verify(&root())`, then assembles TOML with five dependencies, workspace edition/resolver, two absolute patch paths and root profiles. Factor only the pure declaration/path/TOML assembly into a **private** common builder if needed. Keep the current patch-shape validation and its error/refusal order; canonical `manifest()` must still invoke its exact compiler and regex source verifiers before calling that builder with their verified roots. Do not move a compiler/source hash check into an optional branch or change the canonical signature to accept a permission/source-selection mode.

`prepare_workspace`, `verify_probe_workspace`, Catalog construction and every canonical source/layout/producer consumer retain their existing guards. The existing `standalone_harness_rejects_missing_or_changed_patch_declarations`, `standalone_harness_refuses_each_unreviewed_engine_declaration`, compiler metadata/lock negatives, complete vendor replay and source-identity controls remain acceptance requirements. Canonical source verification must continue refusing an unaccepted edited compiler. An edited source's successful functional execution cannot construct a `VerifiedSource`, `SourceDescriptor`, `Catalog`, `LinkReport`, resource-applicability approval or readiness claim.

The functional helper calls the private pure builder using only the fixed current workspace declarations and the active `root()/vendor/jsonschema-macros-core` and `root()/vendor/regex-automata` paths. Validate their normal canonical path identities and reject symlinks/mixed paths; no caller supplies a source directory, Git revision, package override, external manifest, approval token or arbitrary dependency locator. The unchanged regex still passes its canonical `schema_regex_vendor::verify` check. The compiler under test is the actually selected edited compiler, just as ordinary direct macro fixtures exercise it; this helper deliberately makes no assertion that its edited bytes already satisfy the final reviewed-premise hash. Fresh source/archive/replay/member receipts remain documentary inputs for review, never self-hash approval flags.

#### Expansion, source and manifest ownership

The existing test owner creates its schema with `serde_json::json!`, calls the **actual selected** `jsonschema_macros_core::expand` using `quote!` attributes/declaration, and parses the expansion as `syn::File`. Reject expansion errors first. The helper receives this expansion and an owner-authored structured probe AST plus the independently named expected case roster. It does not accept another implementation of the support being tested. Find exactly one expected generated private module; inject a quoted descendant probe into that real module and a quoted `main` which invokes it. Descendant privacy permits access to the actual generated fields/helpers without production getters or copied support code. All added source uses `quote!`/`syn`; no handwritten source imports, string-built Rust implementations, repository-source compilation, or `include!` workaround is permitted.

Serialize the complete generated file and enforce the existing `MAX_SOURCE_BYTES = 512 << 10` before writing it to a fresh owned normal `TempDir/src/main.rs`. Apply that same existing byte ceiling to the small generated manifest; create only the fixed required files, refusing a symlink, duplicate destination or traversal. The private builder preserves the existing five dependency declarations (`jsonschema`, `regex`, `regex-automata`, `serde_json`, `uuid-simd`), exact two path patches, workspace resolver/edition, package name/version and existing root profile tables. No new features/dependencies, alternate profile, build script, provider/SDK root, source-import support files or resource-model modules are needed for this functional child.

#### Held source, lock and feature checks before execution

Hold the existing target-dir lease throughout preparation, materialization, verification, build and execution. Seed the standalone child with the current held root lock, then explicitly materialize its own valid closure with bounded `cargo metadata --offline --format-version 1` (the existing setup pattern, with its 60-second limit). This setup may update the child lock to add the standalone package. Record that materialization separately: copying a lock is not sufficient proof and materializing a child is not premise approval. The root manifest/lock/source inputs must be captured before and compared afterward; no root lock rewrite is permitted.

Before building, collect actual locked/offline child metadata and compare every package/resolve row against the captured held root inputs:

- Call existing `verify_compiler_metadata(actual_child_metadata, fixed_active_compiler_path)` to require exactly one matching version/source/path compiler identity; call unchanged regex metadata verification with its canonically verified active path. Preserve its literal complete feature-closure check and exact package-ID join.
- Call existing `verify_lock(child_lock, held_root_lock)` for full name/version/source/checksum identities, duplicate refusal, exactly one standalone own package and the two intended path packages. Its present contract rejects every Git package and every other path package: the fixed five-dependency child has no expected SDK/Git edge, so any Git population refuses rather than extending this validator. All child registry tuples must occur in the held root. No broad registry-only/version-only comparison substitutes for those full identities.
- Join every child metadata package to those verified lock identities. Record all dependency edges and feature rows. Require the standalone root's direct declarations/edges to be exactly the fixed five selected inputs and the exact two patch paths, with no unknown/duplicate source population. All non-root edges must correspond to the actual held root package's declared normal/build source requirements and target conditions.
- Compare every child's selected feature set against the corresponding held root package's selected feature population, refusing additions outside it; the child is a smaller standalone root, so root-only unified features need not be added to it. Require the compiler's actual selected feature set to match the held compiler closure, the regex feature set to match the independent existing regex closure, and each direct dependency's required explicit/default features to remain admitted exactly as the current declaration owns them. Record any narrower transitive projection rather than claiming identical root populations. A new/missing required compiler/regex feature or unexplained edge/feature discrepancy blocks this control and returns to review.

Use the actual selected metadata for the parent expansion and child build; a matching path string alone does not prove that a different compiler generated the tested tokens. Retain actual source/feature/lock receipts for the functional test under review. Any later hold/resolution/compiler-closure or relevant feature change requires the prepared RED/repair/GREEN sequence again. No final source gate, reader hash, N1 projection or reviewed applicability changes during this functional setup.

#### Exact bounds, target, artifact and lifetime contract

Reuse existing `cargo`, `run` and `successful` within this owning module. `cargo()` clears inherited build target, Rust flags/wrappers and profile/target overrides as it does today. Use the existing explicit target directory/cache and `acquire_lease` (same shared `target/schema-compiler-probe.lock`, bounded 20-minute lease wait), keeping the lease alive until every child/reader has completed and temporary workspace cleanup has finished. Serialize through that existing lease, preserve incremental/dependency caches, and perform no `cargo clean` or incremental disabling.

Build the single native child using the existing package name and native release profile, with `cargo build --locked --offline -j 2 --release --bin <fixed PACKAGE> --target-dir <existing explicit target directory>`. Use `successful(..., BUILD_TIMEOUT)` with the unchanged `BUILD_TIMEOUT = 300 seconds`. No guest target, provider packager, runner override or qualified application artifact is selected. Bind the native host/compiler receipt to this invocation and reject any unexpected target/profile or artifact path.

Select only the exact regular native executable for that fixed package/profile under the held target directory, tied to the successful Cargo build receipt. Reject a symlink, wrong path/target/profile, non-executable/nonregular file, empty artifact or size above the unchanged `MAX_ARTIFACT_BYTES = 64 << 20` **before** reading/executing it; retain its actual digest/host facts as functional evidence. Reuse or narrowly factor the existing bounded artifact-read checks, without manufacturing Catalog membership or returning `LinkReport`. Do not execute a stale similarly named file or guessed fallback path. Parse/check the native host format/architecture using the existing artifact-inspection dependency where needed; unsupported host facts refuse.

Execute that exact executable with existing `successful`/`run` and the existing native operation limit of **10 seconds**. The runner places children in a process group, drains stdout/stderr with the existing **4 << 20 bytes per stream** limit, kills the group on timeout/output refusal and reaps the child. These controls apply to materialization, verification, build and execution; missing or failed prerequisites are setup failures, never dispatched control evidence. Keep the existing 4096-byte deadline diagnostic tail. Do not substitute an unbounded `Command::output`, enlarge any cap or use only an aggregate CI timeout.

Require exit success and a bounded structured result with the exact independently supplied ordered roster, exact positive case count and a result for every control, with no ignored/filtered/duplicate/missing case. Each case runs its assertions before producing its result entry. Empty output, zero dispatch, malformed data, an expected panic escaping the catch, a timeout, output-limit failure or incorrect roster refuses. The parent owning libtest case also needs actual nonzero dispatch; successful compilation alone is not execution proof. Return only functional result data (for example parsed JSON), not a canonical qualification object. Temporary generated source/manifest/lock artifacts belong to the helper's `TempDir`; close all processes/readers before removing it, release the lease last, and retain the existing incremental target cache. Receipt retention is bounded and records exact commands/exits/counts without copying private logs or credentials into source.

#### Independent direct controls executed by that helper

The probes operate on actual generated private support, with no copied memo implementation:

1. **15/16/17 visits:** set an independent known starting visit counter and use callbacks with the actual lowered signature and same mutable context which contribute fixed 14/15/16 additional visits. Including the real helper's increment gives totals 15/16/17. Literal expected retention is false/true/true from the independently sourced sixteen threshold. Assert actual map absence/presence and the subsequent callback invocation/reuse. Repeat across ordinary/scoped and key/item paths where supported. This isolates the real retention branch; complementary schema fixtures still own generated-call correspondence.
2. **Cut suppression:** first show the paired no-cut before-state is present/retained. In the otherwise identical callback, call the actual generated cut helper; assert the result is not inserted and the next call recomputes. Keep all visit inputs unchanged. Independently vary target, dynamic scope, container identity, member name and item index; assert no cross-key reuse.
3. **Scalar activation/address reuse:** use one local `serde_json::Value` location containing scalar/name A, finish its activation, then mutate the same location to distinct scalar B. Independently assert equal backend `Node::identity()` for that location while the values and literal expected verdicts differ. Require a fresh scalar activation and correct independent verdict. Check last-open same-identity reuse without pop, nested different identity push/pop, an older-but-not-last matching identity receiving a new activation, and no reuse after an outermost normal return. No raw address casts or unsafe mutation are needed.
4. **Run and panic reset:** assert before-state map/open-scope presence, catch the deliberately injected callback panic, then enter through the real public/entry reset on the same cache and require correct allow/refuse verdicts, cleared old open activations and continued monotonically assigned scalar IDs. Check separate/interleaved contexts independently. Exercise root ordinary/scoped/evaluated clear paths without resetting upstream's persistent visit/cut/scope-identity counters gratuitously.
5. **Owned Drop and dispatch:** ensure the private context owns the tested maps, name keys and scalar/scope vectors; dropping it leaves no global/thread-local retained owner, and a newly constructed independent cache has no results/open activations. Use an owner-local test-only drop witness where needed, with no new serving API or shared global counting allocator. Require every quoted probe case to execute exactly once before its result row; include a known assertion-failure control for the functional harness itself rather than accepting any successful empty binary.

The new helper must have adjacent owner-local refusal controls for oversized source/manifest/artifact, missing/wrong/duplicate compiler or regex identities/features, foreign child registry/Git/path tuples, root-input changes, unexpected native artifact, zero/malformed/mismatched dispatch, child nonzero exit, deadline and output-limit cleanup. Preserve the existing canonical gate negatives as a separate requirement: the functional helper can pass on the edited compiler while canonical `manifest`/vendor/source consumers still reject its unaccepted hash. That distinction is deliberate test ownership, not an optional canonical guard or an acceptance waiver.

This selected bounded route supplies pre-decision semantic/lifecycle evidence without waiting for or migrating final repaired identity readers. Planning/specification and quality review must accept the narrow factoring and functional ownership separation before implementation. Final canonical identity/resource acceptance still requires the concrete repaired packet and new maintainer decision described below.

After implementation is separately authorized, run the exact prepared regression first and verify real nonzero GREEN dispatch for both loop cases. Then execute the new focused bounded functional cases and existing cache semantic owners with their required features/isolation and actual nonzero counts. Record the expected separate canonical refusal while repaired identities remain unaccepted; do not claim a complete canonical owner GREEN until its final packet decision and authorized reader migration. Actual full-owner command names remain owned by the approved plan/development guide. Ordinary runtime verdict agreement cannot establish retention, reset, cut suppression or resource correspondence, hence the separate direct lifecycle/branch controls above. Provider/guest execution and memory fit remain separate later gates.

## Decisions and final-bound-tuple gate

This proposal selects a concrete local enum/stack/counter representation and next-entry unwind recovery to match authenticated upstream semantics. That scalar representation/lifecycle and expanded generated memo support must pass planning/specification review before adoption. If reviewers require a different scalar activation scheme, immediate unwind cleanup, different allocation/retention policy or expanded common coverage, obtain a concrete new design decision rather than silently widening this proposal. The unchanged public boolean-only API needs no new public error type; a discovered need for one is a scope change.

No repaired code, new third-patch hash, emitted layout, source-reader expectation or final applicability claim exists yet. Keep the active readers bound to the staged pre-repair tuple until an actual repair has fresh archive/ordered-replay, changed-member/patch, semantic/lifecycle, feature/source and ownership evidence. Independently review that concrete final packet and obtain a new explicit maintainer decision **before** final identity/source gates or resource applicability migrate. Do not make a broken post-repair hash test GREEN by copying observed hashes before that gate. Functional tests alone cannot discharge it.

The separate resolved dependency/N1 packet and its registry/helper projection remain untouched. Current catalog eligibility facts do not prove unchanged helper costs or complete common coverage. Do not invent new work premises, lower workloads, raise ceilings or recapture frozen oracles. Re-run the observed RED sequence if a subsequent resolution/hold changes the compiler dependency closure. Keep the existing issue open and perform no commit/publication/remote action at this checkpoint.

## Actual implementation checkpoint

The repair implements the reviewed context-owned extension without a dependency/feature change, new serving API, alternate source resolver, approval flag, source import, unsafe repair, or final reader/N1 migration. The active compiler changes only `src/codegen/explicit_cache.rs` relative to the approved staged 300-file tree. The third working patch now represents that actual repair; every active compiler/source reader retains its staged pre-repair identity literals and rejects this unaccepted tuple. No commit or remote action occurred.

### Bound provenance and source correspondence

| Actual working input | SHA-256 |
| --- | --- |
| `vendor/jsonschema-macros-core/src/codegen/explicit_cache.rs` | `452ca2d90baf255d76ca4f47c0ff10608894afcfeb733ae5565560655d3fa36e` |
| `vendor/patches/jsonschema-macros-core-0.66.1-explicit-cache-all-modes.patch` | `f1e6a556a917a41c08b792ec44df56b30db394f34b11734a0c86379b1aa3b000` |
| `crates/auctioneer-provider/tests/schema_build/mod.rs` | `fb4e8a86206e7e891ed462700b93dfc0373e08e06de9347509e20d45989a94d1` |
| `crates/auctioneer-provider/tests/schema_build_cases/mod.rs` | `59cf1239360caabe4086bf56e17b01e756c86c199fae118ad87f9b5b3e78d3a0` |
| `crates/auctioneer-provider/tests/schema_build/compiler_layout.rs` | `240d48b6ab71e37b57a0009925ba7021b6c4684a28deeadfb44cbeb841b49caa` |
| `crates/auctioneer-provider/tests/schema_cache_controls.rs` | `e5335d377edafda14425e385a428cb64e6245db019f9f3a4a300f339570d494d` |
| `crates/auctioneer-provider/tests/support/fake_bidder/schemas/cache/counted-unevaluated-object.json` | `a4297837015394394c7ed8f428506cecfa0156129f2f65fb8300debea4ffde15` |
| `crates/auctioneer-provider/tests/support/fake_bidder/schemas/cache/counted-unevaluated-array.json` | `7859b9bd803895e4982c053b982d6935b60d55d76fd0a824dda1fd4f04b8b261` |

The authentic archive remains `294c4e3f8facc9cfdfb8782e7f63eb2748be44098fd41fa4e6642f01d1954517`. The first two patches remain byte-identical to the staged artifacts: `66ff2840a027d5a1b311ff68b66eeb0fd7a9220febb0e58a62109b54257632c5` and `3e3e0a2265efab8f09526546279cda9e080fefbc53270ee3c7fa804cf570eef0`. `repaired-tuple-provenance.json` retains all eight third-patch member correspondences (seven modified members plus the added lowerer), the unchanged nested lock/license identities and the single-member repair delta. Fresh ordered `git apply --check` / `git apply` of all three patches against authenticated archive bytes plus its separately authenticated license matched **all 300 active files**. Complete private replay: `upgrade-run/task4-repair/final-replay/`; command receipts: `ordered-replay-commands.json`. Source-owned upstream snapshots and lockfiles were not recaptured or edited.

Actual conditional fields and helper populations are tested for neither/ref-only/evaluation-only/mixed dynamic cases. The emitted local scalar key has the two source-derived enum alternatives, with last-open identity reuse, fresh monotonic activation serials, hit/return pop and next-entry unwind recovery. Ordinary/scoped result tables and key/item tables use short lookup/insert borrows around callbacks; evaluated retention shares the visit counter and suppresses insertion when the wrapping cut counter changes. Both constant and dynamic `__evaluation_scope` variants compile and run with the same context. No helper, field or source hash is substituted into an independent resource oracle.

Clearing a result table assigns `None`, dropping that table and its owned keys/entries. Clearing scalar open scopes calls `Vec::clear()`: its capacity and the activation serial remain retained. Dynamic-scope intern tables/bindings and visit/cut counters also persist according to source policy. Generated reference stacks retain their existing clear/capacity behavior. Context Drop releases its owned fields; the Rc/Weak witness confirms the context owner disappears and a new independent context is empty. This is functional/ownership evidence, **not an allocation measurement or physical-memory release claim**. No new layout/cost number was guessed.

### Executed commands and real dispatch

All commands were serialized through `prf_run`, using the existing private `task2-target` and probe incremental caches. Paths here are relative to `upgrade-run/task4-repair/`. Exact argument arrays/exits are in `bound-final-commands.json`, `focused-commands.json`, `focused-followup-commands.json` and each command log.

| Owner / receipt | Actual result |
| --- | --- |
| Original prepared regression, `prepared-regression-final.log` | Exit 0; **1 passed**, 0 failed/ignored, 1193 filtered. Both original object/key and array/item loop cases completed. Its source remains byte-identical to the prepared regression. |
| Complete cache semantic owner, `cache-correction-complete-green.log` | Exit 0; **22 passed**, 0 failed/ignored/filtered: **17 retained cases, 2 new AST cases and 3 complementary compiled-schema cases**. The earlier `cache-semantic-bound-final.log` retains its 19-case pre-correction result; `executed-rosters.json` records both rosters. |
| Bounded lifecycle owner, `bounded-read-lifecycle-final.log` | Exit 0; **1 parent test passed**, 358 filtered; **5 actual native children**, each exact 5-case roster, **25 executed control groups**, including corrected retained scoped before-state and selected Rust binding. |
| Functional refusals, `bounded-read-refusals-final.log` | Exit 0; **8 passed**, 351 filtered, including compiler identity/command/change, root-file symlink/oversize and retained graph/artifact/roster/real child-panic refusals. |
| Compiler metadata negatives, `compiler-metadata-negatives.log` | Exit 0; **1 passed**, 354 filtered. |
| Child-lock negatives, `child-lock-negatives.log` | Exit 0; **3 passed**, 352 filtered; foreign/missing/duplicate/mixed registry/compiler/engine identities remain refused. |
| Existing runner deadline/output/tail controls | Exits 0; **2 + 1 + 1 passed** in `runner-deadline-cleanup.log`, `runner-output-cleanup.log`, `runner-diagnostic-bound.log`. Existing process-group kill/reap and 4-MiB stream / deadline diagnostic controls remain intact. |
| Source imports/isolation, `source-isolation-final.log` | Exit 0; **16 passed**, none failed/ignored/filtered. |
| Focused rustfmt and whitespace | `repair-format-final.log` and `repair-whitespace-final.log`: exit 0. |
| Canonical source owner, `canonical-unaccepted-patch-refusal.log` | Expected current refusal: **1 dispatched / 1 failed**, exit 101, `compiler patch SHA-256 differs from approved patch: jsonschema-macros-core-0.66.1-explicit-cache-all-modes.patch`. No reader was repaired to conceal it. |
| Full prescribed strict Clippy, `repair-clippy.log` | Exit 101; blocked in workspace dependency libraries by upgrade compiler/lint compatibility (module-root definitions, atomic API deprecations, rest-pattern restrictions, obsolete expectations). No full lint GREEN. |
| Additional owner-only Clippy, `repair-owner-clippy.log` | Exit 101; the same upgrade compatibility categories block `auctioneer-provider` library before the selected test-owner lint pass. This does not replace or waive the full command. |

The original held-graph RED remains in `../task4-resolution/compiler-regression-red.log`: 1 dispatched, 0 passed/1 failed, 1187 filtered, exit 101 at the successful-expansion assertion (`unknown reference memo operation`). A new conditional-state test first dispatched and failed for the missing scalar-owned field before repair (`conditional-state-red.log`). The first minimal-repair GREEN had 1187 filtered; the final 1193 count reflects six newly added shared owner tests, not a changed original regression.

### Independent branch, semantic and lifecycle witnesses

The five native children are ordinary references, scoped references, constant-scope object evaluation, array evaluation, and dynamic object evaluation. `bounded-read-functional-receipts.json` retains the current ordered rosters, artifact digests, actual host/full bound Rust identity, complete tuple/feature/edge populations and source-input digests; `bound-functional-receipts.json` preserves the earlier pre-correction receipts. The final dynamic object is the fifth receipt (the earlier console label shares `array=false` with the constant object); its test independently requires both scope helpers and nested dynamic allow/refuse verdicts. Each child is built from actual selected expansion with a descendant probe in its real private module, then the exact native artifact is executed. It does not use Catalog or a copied support implementation.

Independent literals exercise total visits **15, 16 and 17**, at normal and wrapping counter starts, with expected retention false/true/true and callback-count hit/recompute checks. Both ordinary/scoped and key/item retention paths execute. Cut controls establish retained no-cut before-state, then demonstrate cut suppression (including cut-counter wrap) and recomputation. Target, member name, scope, container and item index are varied independently; false cached results are preserved. Scalar controls independently confirm the same backend identity after changing values in the same storage, then fresh serials/correct literal verdicts; they also check nested last-open reuse, older-but-not-last identities, normal and seeded hit pops, a caught callback panic, actual next-entry reset and independent context/Drop ownership. Public generated-schema allow/refuse, mutation and interleaving checks supplement the private support probes.

The held cache-owner lowerer test uses a real ordinary `crate::target` format call as before-state and asserts its actual AST call plus memo presence. Only the callback path then changes to parser-supported absolute reserved paths: exact unknown-operation and eight wrong-arity diagnostics execute in ref/evaluation groups. A correct-arity scope operation on the memo-free positive reaches the missing-group refusal. The initial relative spelling was rejected by configuration parsing; that was test construction setup, not lowerer RED. Existing lexical shadowing/pointer, constructor/no-retry, ABI option and ambient-state controls remain present.

The standalone vendored inline unit attempts are **setup blocked / not executed**: direct manifest discovery found the ancestor workspace, and root package selection reports that the dependency requires dev-dependencies but is not a workspace member (`closed-operations-red.log`, `inline-owner-workspace.log`). No workspace membership, lock, API or upstream dev/backend tooling was changed to reach those units. The held-owner callback seam executes the real private lowerer alternatives without source imports or a new test API.

### Functional boundary, setup failures and remaining acceptance

The functional helper validates current fixed active compiler metadata, the unchanged regex canonical source/features before and after execution, full held lock identities and all actual root declarations/resolve edges. It admits only the fixed five direct dependencies and the two patches; the existing standalone no-Git/no-other-path policy is unchanged. It preserves legitimate narrower transitive feature projections. Root manifest/lock/compiler bytes are compared before/after; no source digest grants reviewed applicability. Native source/manifest (512 KiB), artifact (64 MiB), each stream (4 MiB), metadata (60 s), build (300 s), runtime (10 s), deadline-tail (4096 bytes), and shared lease-wait (20 min) limits were retained. Owned temporary directories are normalized before creation on macOS, while exact source/executable/profile binding remains strict. Temporary children are cleaned and the shared lease is released only after processes/readers finish; incremental caches remain retained.

New-helper setup failures were retained separately: a missing mutable Command borrow, borrowed-node trait call spelling, typed feature-set comparison, and the macOS `/var` versus `/private/var` source path mismatch. The initial JSON Cargo build diagnostics were not rendered from stdout, so the helper was corrected to preserve bounded rendered diagnostics using the existing runner. An artifact-bound fixture also needed a canonical temporary directory to isolate its intended size refusal. None of these was relabeled as an intended compiler assertion RED.

One tool call returned an unfinished ownership-wrapper session before its dependent test was launched. Both completed; the subsequent serial `prf_unowned` audit found **zero unowned paths** and no unfinished `.new` record (`ownership-ledger-audit.log`). No ownership restoration, unknown-file claim, cache clean or reset occurred. Later wrapper calls were fully awaited.

Canonical manifest patch-shape negatives passed while canonical positives refused the unaccepted source: before patch rewrite the exact error was `added SHA-256 differs from approved addition: src/codegen/explicit_cache.rs`; after ordered replay/working-patch installation the approved patch-hash gate refuses as recorded above. These are expected interim refusals, not permanent tests requiring the active tuple to remain unaccepted. Existing independent mutant controls remain permanent.

The repaired source/patch packet still requires independent actual-implementation reviews and a new explicit maintainer decision before any final reader/source/applicability identity migration. Current complete canonical/source/resource GREEN is **not established**. The new enum/field layouts, retained-map costs and guest behavior remain unqualified; common work/resource incompleteness is preserved rather than inferred away from current catalog keyword absence. No coefficient, ceiling, frozen capture or final completeness gate moved. Resolved dependency/N1, CLI/parser/provider migrations, full compatibility/producer/layout suites, hosted acceptance and guest/provider execution remain separate later owners. Strict full and owner lint failures require the later approved Rust/API work; no lint policy or suppression was introduced here.


### Complementary compiled-schema coverage correction (2026-12-20)

Actual implementation specification review identified missing complementary counted compiled-schema controls promised by the historical design. The correction adds three tests to the existing `schema_cache_controls` owner and two ordinary JSON data fixtures under its existing fake-bidder cache directory. It changes no compiler/helper/patch, dependency/feature, source resolver, acceptance reader, N1 premise, target, resource limit, or public API. The 19 prior cache cases retain every existing source line; the original prepared regression and all five direct-probe children/25 groups remain unchanged. New cases were added after repair; **no pre-repair RED is claimed for them**.

`CountedObject`/`DefaultCountedObject` and `CountedArray`/`DefaultCountedArray` compile the exact same fixture for explicit and non-explicit caching, with the registered `crate::counted_format` callback. The two fixture hashes are included above; each test independently asserts its loaded JSON equals a `json!` source before interpretation. Structured `quote!`/`syn` expansion requires one actual registered callback call site and the actual key/item memo operation in both modes. Runtime validators use the same fixture, explicit draft and format assertion, and `with_format("counted", crate::counted_format)`. Context7 documentation and the selected runtime's `src/options.rs:364–374,457–460` confirm those APIs and callback bounds. This is ordinary functional fixture ownership; no Catalog, source-premise or qualification gate is involved.

All three real validation paths assert literal independent verdicts and literal callback counts for allowed strings, denied formats, wrong types, empty containers, an extra unevaluated member/index, in-place replacement/removal, new calls and interleaved independently owned explicit caches. Removal controls assert the prior member/item value. Admitted allowed/denied strings dispatch exactly one format callback; wrong-type/empty cases dispatch none. Extra member/index inputs retain false verdicts and assert zero callbacks: compiler `codegen/object_schema.rs:295–314` runs typed/unevaluated checks before untyped `$ref`; key/item evaluation checks coverage without calling the string formatter. Runtime `keywords/mod.rs:264–270` places unevaluated checks before references and `node.rs:793` sorts by those priorities; `Marking::Verdict` avoids reference revalidation. These source facts independently justify the short-circuit count, rather than using observed counts as the oracle.

A new per-thread `Cell<Option<usize>>` plus an explicitly scoped reset guard prevents cross-test contamination. Every measured validation starts at zero and guard Drop restores `None`; all counters are test-only and no counting allocator is shared. Six genuine callback panics (two schemas × three paths) assert one observed call, unwind through that guard, and are followed by denied/allowed validations on the same explicit caches. Count, exact callback marker and cleared TLS are checked **outside** the outer catch. Independent negatives show that the marker without callback dispatch and one callback followed by an unrelated assertion panic both refuse; an assertion inside the catch cannot satisfy the positive control.

Final commands/receipts in `upgrade-run/task4-repair/`:

| Exact command | Receipt and result |
| --- | --- |
| `cargo test --locked -p auctioneer-provider --test schema_cache_controls -- --nocapture` | `cache-correction-complete-green.log`: exit 0, **22 passed**, 0 failed/ignored/filtered, normal parallel libtest dispatch. |
| `cargo test --locked -p auctioneer-provider --test test_isolation` | `cache-correction-isolation.log`: exit 0, **16 passed**, 0 failed/ignored/filtered. |
| `bash scripts/check-raw-json-fixtures.sh` | `cache-correction-fixture-gate.log`: exit 0, **203 raw fixtures / 56 files, all budgeted**; allowances unchanged. Ordinary JSON data files require no raw-Rust allowance. |
| `rustfmt --edition 2024 --check --config skip_children=true crates/auctioneer-provider/tests/schema_cache_controls.rs` | `cache-correction-format-check.log`: exit 0, final tested bytes unchanged. |

Retained correction failures are honest post-repair test construction/oracle errors: `cache-correction-complete.log` dispatched 22 (20 passed/2 failed) and `cache-correction-count-diagnostics.log` dispatched 2 (0 passed/2 failed) because extra-member/index rows incorrectly expected one callback before source-order inspection. `cache-correction-complete-final.log` dispatched 22 (21 passed/1 failed) because the formatted array row escaped the mechanical zero-count edit; the later exact edit corrected that missed row. A direct invocation of the private runner first returned setup exit 126 because it is not executable; subsequent invocations used `bash` without changing its mode. No such failure is labeled the original compiler RED or a new semantic defect. The repaired compiler/third-patch identities and complete replay remain exactly those bound earlier. No unaffected suites were repeated, no full lint pass is claimed, and final implementation review/maintainer tuple acceptance remain pending.


### Actual quality-review corrections (2026-12-20)

Actual quality review found two Important verification gaps, without a lowerer defect: functional builds inherited compiler selection but reported only the PATH compiler's host, and the scoped panic-clear control lacked retained scoped before-state. Both corrections are implemented and checked; specification and same-reviewer quality re-review remain pending. Only existing functional helper/cases and three internal visibility declarations in `schema_build/compiler_layout.rs` change. Canonical helper bodies and command semantics remain unchanged. Lowerer/third patch, full 300-file replay, held graph/features, prepared regression, 22-case compiled callback owner/fixtures, frozen packets and final readers/N1 remain unchanged.

Existing `selected::probe_compiler()` now resolves one canonical absolute Rust executable and full verbose identity. Functional commands share `compiler_layout`'s existing repository-pin, unique-host and sanitizer policy through three `pub(super)` declarations. `.tool-versions` is captured with root inputs and its Rust selection must match both first-line and release identity. Every parent/child metadata/materialization/build command receives the same absolute `RUSTC` and `CARGO_BUILD_RUSTC`. Explicit empty wrapper variables and their Cargo aliases override configured wrappers; empty encoded flags override target/build Rust flags and bootstrap is removed. Context7 Cargo documentation and the selected Cargo reference confirm those precedence rules. No process-global environment mutation or alternate compiler resolver is added.

The regular compiler executable's hash and full verbose identity are rechecked before build and after execution. All five current private receipts retain actual executable, full verbose output, binary hash and repository pin. This is **functional provenance, not full sysroot, producer/layout, resource or serving qualification**. Jsonschema compiler-package metadata/source guards remain separate. Three new refusal cases independently vary same-host wrong release, inconsistent header/release, missing/duplicate host, missing/duplicate/wrong pin, ten compiler/command environment fields, relative compiler path, binary digest and full verbose commit identity. A real selected-compiler snapshot passes before the independent hash/verbose mismatches refuse.

Root `Cargo.toml`, `Cargo.lock` and `.tool-versions` now use the existing bounded reader with regular-file/symlink refusal before open. The existing 512-KiB source, 16-KiB pin and 4-MiB aggregate inventory limits are retained; compiler/artifact reads keep the existing 64-MiB bound and process deadlines stay unchanged. The existing input test starts from an unchanged snapshot, independently substitutes a symlink or extends each root file one byte over its own cap, requires refusal, restores the owned fixture and re-establishes the positive. No directory hermeticity framework or new locator is introduced.

The scoped child now retains a genuine scoped container result on the **same cache**, asserts a nonempty scoped table and a real hit with exactly one callback, then invokes the scoped helper with the deliberate panic target. The exact genuine marker, retained table and open scalar activation are checked outside the catch before actual entry reset. After that entry, scoped results/open activations are absent while activation serial and scope identity remain retained. The ordinary child likewise establishes genuine ordinary retained before-state. Existing scalar address/last-open/hit-pop controls, counter policies and all 25 group names remain intact. The earlier scoped absence assertion alone was vacuous; the current receipt supplies the promised removal witness.

| Receipt | Final actual result |
| --- | --- |
| `quality-lifecycle-final.log` | Exit 0; **1 passed**, 358 filtered; **5 native children / 25 groups**. |
| `quality-functional-refusals-final.log` | Exit 0; **8 passed**, 351 filtered, including real child-main panic propagation. |
| `quality-canonical-command.log`, `quality-canonical-pin.log` | Exit 0 each; **1 passed**, 358 filtered each; existing canonical command/pin controls retained. |
| `quality-canonical-refusal.log` | Expected exit 101; **4 dispatched**, 2 declaration negatives passed, 2 canonical positives failed at unchanged approved third-patch SHA gate; 355 filtered. |
| `quality-isolation-final.log` | Exit 0; **16 passed**, none failed/ignored/filtered. |
| `quality-format-check.log` | Exit 0; three changed Rust owners formatted, with no later source changes. |

`quality-correction-commands.json` retains exact command displays/exits/result lines/log hashes; `quality-correction-receipt.json` binds final owner/evidence identities; `quality-bound-functional-receipts.json` retains current child/compiler facts. Earlier `quality-compiler-refusals.log` passed three cases before the root-input correction; final eight-case execution supersedes it. The first binding checker mistakenly treated rustfmt's signature trailing comma as a body change and stopped before writes (`quality-correction-binding.log`); corrected comparison strips only the three changed signatures and confirms every body unchanged. No product setup failure or new pre-repair RED is claimed. Original prepared RED/GREEN and unchanged 22-case cache owner remain retained. Full Clippy, Rust/API work and stack integration were not repeated or resumed. Final tuple acceptance is still pending.


### Remaining bounded-read correction (2026-12-20)

Specification re-review passed the Rust identity and scoped lifecycle corrections but found one Important remaining bounded-read gap: after `control_inputs` captured bounded root bytes, the functional helper reread the root manifest/lock with unbounded `fs::read_to_string`, and child-lock capture/final correspondence used that same unbounded API. Earlier functional passes did not discharge this read-path requirement. The correction below changes **only `execute_generated_control`**; canonical readers and every other Rust owner remain byte-identical to the preceding reviewed checkpoint. Specification and quality re-review are pending.

Root manifest parsing and held-lock seeding now borrow UTF-8 directly from the already captured bounded `inputs` bytes. They do not reopen those root files for parsing or seeding. Existing bounded pre/post snapshots still detect root changes. The standalone child lock is captured through `read_control_file` under the existing 512-KiB source cap, parsed from borrowed UTF-8 and checked against that captured held lock. Its final regular-file bounded byte reread must match the captured child bytes exactly. No clone, new dependency, source resolver, cap change or alternate qualification path is introduced.

The helper's complete direct file-access path was audited: captured root inputs and active compiler members use bounded regular reads; child-lock reads now do too; compiler executable/artifact reads retain their 64-MiB bounds; generated source/manifest are checked against 512 KiB before exclusive owned writes; the seeded lock comes from bounded captured bytes. Metadata/build/execution outputs remain under existing process/deadline/stream limits. Directory/lease operations and delegated unchanged canonical regex verification keep their existing ownership. No direct `fs::read` or `fs::read_to_string` remains inside this helper; existing unrelated canonical readers were not changed.

On final formatted bytes, `cargo test --locked -p auctioneer-provider --test schema_build_controls functional_ -- --nocapture --test-threads=1` passed **8 tests**, 351 filtered (`bounded-read-refusals-final.log`, exit0). The exact `schema_build_cases::tests::generated_memo_lifecycle_controls_execute_on_held_graph` owner passed **1 test**, 358 filtered (`bounded-read-lifecycle-final.log`, exit0), and five actual native children returned all **25 unchanged groups**, retaining full bound compiler identities and meaningful scoped before-state/reset evidence. Targeted rustfmt check passed (`bounded-read-format-check.log`). No unrelated/full Clippy or unaffected product owner was rerun.

`bounded-read-correction-commands.json`, `bounded-read-functional-receipts.json` and `bounded-read-correction-receipt.json` bind exact commands/results, current child/compiler facts and final source/evidence hashes. Prior quality receipts remain historical. The original prepared RED/GREEN, cache22 source/fixtures, compiler/lowerer/third patch, graph/lock/features, frozen packets/base and final readers/N1 remain unchanged. No full sysroot/resource/serving qualification, final tuple acceptance, Rust/API work, parent integration, commit or remote action is claimed.

### Task 4 compatibility receipt refresh (2026-12-20)

The preceding repaired-compiler checkpoint passed specification and same-reviewer quality re-review before this phase. Authorized Rust compatibility and narrow test-owner factoring now have fresh receipts and await focused review. Final tuple acceptance and reader/source/applicability migration remain pending.

Compiler/lowerer/third patch and ordered replay remain byte-identical. The working-input table above is refreshed documentary provenance, not an approval mechanism; historical receipts/frozen packets stay unchanged. `compiler_layout.rs` has no phase delta. Functional helper stages are private source rendering, exclusive workspace setup, actual graph/lock checks and bounded build functions, preserving calls/guards/borrows/caps/compiler identity/lease/cleanup/canonical refusal order. Cache controls factor literal expected sets/AST traversal, use checked counters and typed JSON numbers, and keep their guard alive through validation/unwind. Lifecycle quote fragments preserve lexical scope and every assertion/group. The prepared regression changes only visitor trait imports/parameter spelling; its frozen prepared artifacts and original RED remain unchanged.

| Final command / owner | Actual receipt |
| --- | --- |
| `cargo test --locked -p auctioneer-provider --test schema_cache_controls` | `cache-final-green.log`: 22 passed, 0 failed/ignored/filtered. |
| `cargo test --locked -p auctioneer-provider --test schema_source_conformance tests::explicit_unevaluated_reference_memo_stays_in_search_context -- --exact --nocapture` | `original-regression-final-exact-green.log`: 1 passed, 1196 filtered; both schema loop cases reached. |
| `cargo test --locked -p auctioneer-provider --test schema_build_controls schema_build_cases::tests::generated_memo_lifecycle_controls_execute_on_held_graph -- --exact --nocapture` | `bounded-lifecycle-final-green.log`: 1 passed, 358 filtered; five native children/25 exact groups. |
| `cargo test --locked -p auctioneer-provider --test schema_build_controls functional_ -- --nocapture --test-threads=1` | `functional-refusals-final.log`: 8 passed, 351 filtered. |
| `cargo test --locked -p auctioneer-provider --test schema_build_controls standalone_harness_ -- --nocapture --test-threads=1` | `canonical-unaccepted-refusal-final.log`: expected exit101, 2 passed/2 failed, 355 filtered; canonical positives refuse the unaccepted patch SHA. |
| `cargo test --locked -p auctioneer-provider --test test_isolation` | `source-isolation-final.log`: 16 passed, no filtered/ignored. |
| `cargo clippy --locked -p auctioneer-provider --test schema_cache_controls --test schema_build_controls --test schema_source_conformance -- -D warnings` | `provider-strict-clippy-final.log`: exit0. |
| `bash scripts/check-raw-json-fixtures.sh` | `raw-fixture-gate-final.log`: 203 raw fixtures/56 files, all budgeted; allowances unchanged. |

`functional-receipts-final.json` retains all five actual compiler/host/artifact/lock/feature/input reports; final checking confirms every captured root/compiler source hash matches current bytes, including current Cargo lint policies. `commands.json`, `compatibility-scope-final.json` and `rust-adaptations.json` bind commands/rosters/narrow deltas. All seven date/freshness test bodies and their independent oracles are byte-identical.

The first regression refresh used a bare name with `--exact`: 0 dispatched/1197 filtered, exit0 (`original-regression-final-green.log`). Despite its filename it is setup-only, never GREEN evidence. The fully qualified receipt supplies actual dispatch. Mechanical edit/import errors and a single-wrap initial formatting failure remain setup receipts. The genuine original RED remains 1 dispatched/0passed/1failed/1187filtered, exit101; no new RED is claimed for cosmetic edits.

The current compiler-patch gate remains stale/refusing by design. Final tuple decision, dependency/N1, later active-reader migration, resource/provider/guest/hosted qualification and parent refresh are separate. The [five-pair diagnostic proposal](edgezero101-compiler-diagnostic-proposal.md) remains design-only.

## Final frozen decision scope and bindings

This documentary freeze follows completed actual-code review and changes no source, compiler artifact, fixture, dependency, feature, source/hash reader or N1 premise. Earlier receipts remain verbatim. The exact source bytes below are fresh-checked against the authoritative final matrix and complete working-input snapshot before freezing, not taken from historical document hashes.

| Review | Final outcome |
| --- | --- |
| Actual Rust/API specification review | PASS; no findings. |
| Actual code quality review | PASS; no Critical, Important or Minor findings. |
| Independent diagnostic document review | APPROVED; no blocking issues. Its separate preferred-output proof advisory is explicit in the frozen proposal. |

### Source tuple submitted for decision

| Exact working input | SHA-256 |
| --- | --- |
| `vendor/jsonschema-macros-core-0.66.1.crate` | `294c4e3f8facc9cfdfb8782e7f63eb2748be44098fd41fa4e6642f01d1954517` |
| `vendor/patches/jsonschema-macros-core-0.66.1-type-check.patch` | `66ff2840a027d5a1b311ff68b66eeb0fd7a9220febb0e58a62109b54257632c5` |
| `vendor/patches/jsonschema-macros-core-0.66.1-regex-initialization.patch` | `3e3e0a2265efab8f09526546279cda9e080fefbc53270ee3c7fa804cf570eef0` |
| `vendor/patches/jsonschema-macros-core-0.66.1-explicit-cache-all-modes.patch` | `f1e6a556a917a41c08b792ec44df56b30db394f34b11734a0c86379b1aa3b000` |
| `vendor/jsonschema-macros-core/src/codegen/explicit_cache.rs` | `452ca2d90baf255d76ca4f47c0ff10608894afcfeb733ae5565560655d3fa36e` |
| `Cargo.toml` | `485045f8e79f40b25b4ab52289d47fb91796ab4cb420dc5170d5492304253b8b` |
| `Cargo.lock` | `b7ee3aecedfb098baceee7640b8f50ea75f4834db13456c2a4017082a475b9b3` |
| `.tool-versions` | `ce05dd0fbc7f636315bef5752cc2f3e4d041417e9c2bc7ad5060e071d26454df` |
| `crates/auctioneer-provider/tests/schema_build/mod.rs` | `fb4e8a86206e7e891ed462700b93dfc0373e08e06de9347509e20d45989a94d1` |
| `crates/auctioneer-provider/tests/schema_build_cases/mod.rs` | `59cf1239360caabe4086bf56e17b01e756c86c199fae118ad87f9b5b3e78d3a0` |
| `crates/auctioneer-provider/tests/schema_build/compiler_layout.rs` | `240d48b6ab71e37b57a0009925ba7021b6c4684a28deeadfb44cbeb841b49caa` |
| `crates/auctioneer-provider/tests/schema_cache_controls.rs` | `e5335d377edafda14425e385a428cb64e6245db019f9f3a4a300f339570d494d` |
| `crates/auctioneer-provider/tests/schema_source_conformance.rs` | `e7abf0d74fe60d578125d98aabd1bea1ebe448891985f384e1f5736af0a286ea` |
| `crates/auctioneer-provider/tests/support/fake_bidder/schemas/cache/counted-unevaluated-object.json` | `a4297837015394394c7ed8f428506cecfa0156129f2f65fb8300debea4ffde15` |
| `crates/auctioneer-provider/tests/support/fake_bidder/schemas/cache/counted-unevaluated-array.json` | `7859b9bd803895e4982c053b982d6935b60d55d76fd0a824dda1fd4f04b8b261` |
| `crates/auctioneer-cli/src/maintenance/gvl/mod.rs` | `61ce5bdd0ce235e6d0b5c79f4b9bd391aade588d523e10450d61f230a47b3250` |

The authentic archive, unchanged first two patches and complete ordered replay bind all 300 active compiler files. The third patch/member and source/call/conditional-emission/lifecycle correspondence remain those independently reviewed above. Source-owned snapshots/nested locks, regex, historical artifacts, the implementation base and parent records remain unchanged. The private freeze receipts bind the full current source matrix and protected records; hashes document a concrete candidate and do not grant approval themselves.

The retained actual functional results are cache22, exact prepared regression1 (both schema loop cases), five native children/25 groups, functional refusals8 and source isolation16; current strict provider and CLI owner Clippy passed. These are the executed historical receipts already identified above, not product commands rerun for this docs-only freeze. Canonical source positives still refuse the unaccepted patch hash; default CLI still has55 later identity preconditions and diagnostic conformance has five text mismatches. The candidate is not complete Task4/source/CI GREEN.

### Two pending decisions and preserved boundaries

**Compiler decision:** accept only this exact repaired source tuple and adoption of its corresponding source/hash readers. After an explicit decision, ordinary coupled reader/source/replay checks and independent refusals still have to run. Source hash acceptance grants no coefficient approval or new numeric/resource applicability. Conditional source/schema applicability and common-incompleteness readers retain their semantic gates; new scalar/evaluated state costs, full common coverage, layout/producer/resource proofs and downstream audited packets remain independent requirements.

**Diagnostic decision:** separately approve implementing the frozen five-pair [diagnostic design](edgezero101-compiler-diagnostic-proposal.md), with all original captures preserved and all five preferred normalized outputs independently equal to the proposed bytes. Its advisory approval is document review, not the required user decision or an implemented migration.

Neither decision approves dependency/N1, changes limits/thresholds/completeness predicates, qualifies memory fit/serving/provider/guest behavior, accepts later SDK/resource identities or authorizes publication. Parent-stack refresh and complete CI remain separate. The [dated verification record](edgezero101-upgrade-verification.md#final-source-and-diagnostic-documentary-freeze-2026-12-20) records the local freeze boundary.
