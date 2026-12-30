# Rust Fastly packaging implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development
> to implement this focused change with SPEC then fresh QUALITY review.

**Goal:** Remove the added Python prerequisite from Fastly packaging while
preserving the selected Cargo/compiler, guest artifact and atomic-copy contracts.

**Architecture:** A native helper binary in auctioneer-cli bootstraps without
application features, performs the existing explicit Cargo guest build and
installs its selected WASM. Fastly's Other frontend invokes the helper through
Cargo with the explicit native host target.

**Tech Stack:** Existing workspace Rust/Cargo, serde_json, rustix and existing
native/error utilities. Tool and dependency declarations remain sources of truth.

---

## Task 1: Port the helper and its contracts

**Files**
- Modify: .gitignore (a narrow CLI src/bin source exception to the compiled-output rule).
- Create: crates/auctioneer-cli/src/bin/auctioneer-fastly-build/main.rs.
- Create: ordinary modules beneath that directory for build, artifact and install ownership.
- Modify: crates/auctioneer-cli/Cargo.toml (explicit binary/default-run; only if necessary,
  a direct existing-workspace getrandom binding).
- Modify: Cargo.lock only if required for that existing direct dependency edge;
  no registry identity or version changes.

- [ ] Read the entire Python helper and map its ten test methods and every
  mutation/subtest to Rust owner tests before deleting it.
- [ ] Add inline independent fixtures/oracles and a minimal helper surface.
  Establish meaningful RED for valid-selection/copy behavior and the affected
  refusal branch rather than counting a missing target or zero dispatch.
- [ ] Implement selected-release checks and canonical Cargo metadata selection.
- [ ] Preserve exact compiler-query/build argument vectors and failure diagnostics.
- [ ] Implement current-artifact/final-event parsing and all retained refusal cases.
- [ ] Implement descriptor-relative atomic installation with stable-source and
  stable-destination checks, private exclusive temporary files and cleanup.
  Reuse the existing Unix dependency; do not weaken the two-link source case.
- [ ] Add adjacent mutation controls for lexical aliases, unsafe file types,
  changed directories/source/destination, malformed JSON and diagnostic privacy.
- [ ] Run cargo test --locked -p auctioneer-cli --no-default-features
  --bin auctioneer-fastly-build; record actual case names/counts and RED/GREEN.
- [ ] Run strict Clippy for the helper and operator CLI's affected targets.
  Use the repository's existing lint policy without adding blanket allowances.
- [ ] Compare registry lock identities before/after and explain any permitted
  single direct edge; run subsequent validation with --locked.

## Task 2: Switch packaging and current instructions

**Files**
- Modify: crates/auctioneer-adapter-fastly/fastly.toml.
- Delete: crates/auctioneer-adapter-fastly/scripts/build_package.py.
- Modify: .github/workflows/ci-fastly.yml.
- Modify: crates/auctioneer-cli/src/qualification/harness/providers/preparation.rs.
- Modify: crates/auctioneer-cli/src/qualification/harness/native/system.rs.
- Modify: crates/auctioneer-cli/src/application.rs (fixture command and preservation assertions).
- Modify: docs/testing/development.md and other current Python packaging references.
- Append: docs/testing/evidence/edgezero101-source-audit.md and
  docs/testing/evidence/edgezero101-upgrade-verification.md as needed for scoped results.

- [ ] Set the manifest build command to the spec's explicit native Cargo helper.
- [ ] Replace Python prerequisite/unit dispatch with locked native Rust helper tests.
- [ ] Keep every Viceroy build/test, real vendor packaging, canonical-member,
  upload path, time budget and resource gate intact.
- [ ] Migrate minimal_source's actual-file copies to the CLI manifest and all
  new helper modules before deleting Python. Migrate native source_tree fixtures
  and each source-mutation/removal/restoration/replacement/symlink control to
  those inputs. Preserve legacy root-manifest absence watches and all counts.
- [ ] Update application.rs's exact build-command replacement and explicitly
  assert the fictional operator custom script exists before provisioning and
  is preserved afterward; keep file-backed/inline state cases independent.
- [ ] Remove the Python helper after recording the coverage mapping.
- [ ] Update current instructions; retain immutable historical records.
- [ ] Check default-run with Cargo metadata and run the operator CLI's
  no-default-feature help without invoking gvl refresh.
- [ ] Verify the helper bootstrap resolves to host-tuple when a guest target is
  configured. Use a fake Cargo-command boundary or isolated process control for
  refusal tests; do not start Fastly with operator state.
- [ ] Run affected CLI controls, source-import/fixture gates and formatting.
  Keep caches and serialize heavy jobs.
- [ ] Run docs link/consistency checks for the new spec/plan and changed instructions.

## Task 3: Review, publish and verify

- [ ] Freeze the exact patch/files/check receipts. Dispatch SPEC review, then fresh
  QUALITY. Resolve concrete findings without changing unrelated upgrade scope.
- [ ] Commit through the guarded ownership helper with normal hooks; verify source
  blobs/tree and concise imperative message.
- [ ] Verify the same acting GitHub login/author and expected old remote head, then
  push normally to the existing PR branch; never force-push.
- [ ] Update PR evidence to distinguish the new head from the historical green
  matrix and the original archive-preservation blocker. Keep the existing stack.
- [ ] Let the full prescribed CI matrix execute. Inspect actual helper dispatch,
  vendor packaging/guest tests/artifacts and all applicable source/resource lanes.
- [ ] Refresh final dependency graph/tag/cutoff guards on the final candidate.
  Do not rerun either spent forced IAB refresh without a direct user decision.
- [ ] Retain caches/evidence and preserve the original main state. No merge,
  approval, thread resolution or issue closure.

## Task 4: Complete the CI archive-check port

This corrects the remaining inline Python identified by the user. It completes
the existing Python-removal scope and preserves the archive contract.

**Files**
- Modify: crates/auctioneer-cli/Cargo.toml (private optional archive-check feature).
- Modify: crates/auctioneer-cli/src/bin/auctioneer-fastly-build/main.rs.
- Create: an ordinary archive-check module beneath that binary.
- Modify: .github/workflows/scripts/ci-fastly/measure-package.sh.
- Modify: .github/workflows/ci-fastly.yml (feature-specific helper test dispatch).
- Modify: the two existing source-binding fixtures in providers/preparation.rs
  and qualification/harness/native/system.rs for the new module.
- Append: the existing source-audit and verification records, and update current
  development instructions for the new checker command.

- [ ] Port every canonical-member, type, duplicate, byte-comparison and WASM
  assertion from the full current Python block; retain shell measurement exactly.
- [ ] Establish meaningful RED at verification behavior, then pass independent
  positive and refusal tests, including missing/extra/duplicate members, unsafe
  paths/types, altered canonical bytes, invalid WASM and malformed gzip/TAR.
- [ ] Preserve no-feature helper tests/default CLI behavior; run feature-enabled
  helper tests and strict Clippy with --locked and explicit host target.
- [ ] Run affected source-binding controls, the source-import gate, fixture gate,
  formatting and shell syntax checks; verify actual dispatch counts.
- [ ] Confirm no Python remains in active Fastly scripts/workflow/helper code,
  no registry identity or Cargo.lock change, and no application activation.
- [ ] Freeze the exact diff and receipts; obtain SPEC then fresh QUALITY review.
  Commit normally, push to the existing rebased PR and reply in the original
  No python thread without resolving it.
- [ ] Record the user's exact archive exception and independently check final-head
  correspondence. Run final-head dependency guards and rely on CI for the full
  prescribed matrix; make no further forced IAB refresh.
