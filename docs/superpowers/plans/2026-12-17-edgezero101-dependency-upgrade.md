# EdgeZero and Rust Dependency Upgrade Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Upgrade Auctioneer to the reviewed EdgeZero release, Rust 1.100.1 and the dated stable Cargo candidates, with explicit SDK constraints and passing existing compatibility gates.

**Architecture:** Keep dependency ownership in the workspace, the single SDK source and the existing adapter/service boundaries. Rebase the required compiler patches, resolve the complete graph, then adapt consumers and active identity/resource controls. Reuse existing tests and workflows; preserve historical evidence and all workload, resource and publication gates.

**Tech Stack:** Rust/Cargo, the existing schema compiler and regex patches, four EdgeZero adapters, existing CLI/build/proof tooling and GitHub Actions. No new configuration framework, SDK fork, service or deployment.

---

## Approved scope and phase boundary

Inputs are the [specification](../specs/2026-12-17-edgezero101-dependency-upgrade-design.md)
and [frozen inventory](../../testing/evidence/rust-dependency-inventory-20261217.md)
at `eb30b4b7e890b31473dab205a1fdf0277760dd6d`, for
[#284](https://github.com/IABTechLab/auctioneer/issues/284) under #12.
After their written-spec handoff, the user said **continue**. This approves
writing the plan and the named SDK pin exceptions: Brotli/rustls, plus the
four AWS cohort pins only where selected. It does not approve arbitrary new
exceptions, implementation, a planning merge or deployment. Review later showed
that the rustls pin does not constrain Auctioneer's graph, so only the Brotli
and conditional AWS exceptions remain. Revisions after `eb30b4b` are CREATOR
proposals awaiting the user's confirmation; the spec's status lists them. On
2026-12-18 the user decided to use the latest rustls and to remove `chrono`.

The planning PR contains only the spec, inventory and this plan, with
`PRfection phase: plan` and `Refs #284`. Run document checks and the required
advisory plan review, then submit it non-draft for independent PRfection review.
Only after current-head approval and the user's planning-merge decision may
CREATOR merge it. Keep #284 open. Create a separate implementation worktree
from updated `origin/main`; never append runtime code to the planning branch.
The implementation PR uses `PRfection phase: implementation`, `Closes #284`
and the actual merged planning commit.

Use @superpowers:executing-plans unless the user selects the other header
workflow. Follow the installed Creator ownership wrapper for every mutating,
setup or validation command. Preserve the user checkout and the other active
cycles. Re-read their merge states before any eligible cleanup; never mutate
their worktrees or silently incorporate their unmerged proof changes.

All commands below describe **future implementation**, and their result text
is **expected**, not executed evidence. Planning runs no Cargo/Docker/provider
product suite. Full implementation validation uses the existing CI matrix;
focused local checks diagnose changes without duplicating its heavy jobs.

## File and verification ownership

| Owner | Files and intended change |
| --- | --- |
| Selection | `Cargo.toml`, `Cargo.lock`, `.tool-versions`: reviewed requirement/SDK/tool changes and complete resolution; `crates/auctioneer-cli/Cargo.toml`: remove `chrono`. Preserve feature forwarding and local workspace metadata. |
| Compiler patch | `vendor/jsonschema-macros-core/`, new authentic `vendor/jsonschema-macros-core-0.66.1.crate`, three versioned patches under `vendor/patches/`, `vendor/README.md`: current source and replay contract. Retain historical archives/patches. |
| Compiler controls | `crates/auctioneer-bidder/tests/schema_vendor/mod.rs`, `schema_build/mod.rs`, `schema_build/schema_regex_vendor/mod.rs`, `schema_build_cases/mod.rs`, `schema_compiler_controls.rs`, `schema_matchers/mod.rs`, `schema_residency/descriptor.rs`: only source/version/API adaptations actually needed by the new compiler. |
| SDK/decoder identity | `crates/auctioneer-core/tests/codec_pins.rs`, `.github/workflows/scripts/test/locate-pinned-sdk.sh`: new canonical source and independently audited decoder/parser tuple. |
| Core/runtime compatibility | `crates/auctioneer-core/src/{config,handlers,outbound,auction}/`, `crates/auctioneer-runtime/src/`, and existing owner-local tests: change only code implicated by the endpoint audit or actual diagnostics. Preserve portable logic, funding and privacy. |
| CLI/archive compatibility | `crates/auctioneer-cli/src/{application.rs,maintenance/gvl/mod.rs,qualification/harness/commands.rs,qualification/harness/providers/mod.rs,bidders/resources/mod.rs,bidders/resources/review.rs,bidders/resources/records/mod.rs}`, `crates/auctioneer-config-data/build.rs`: actual API/source/codec consumers. |
| Adapter contracts | Four existing adapter `src/` and test owners, particularly Axum `src/resource_profile.rs` and `tests/resource_profile.rs`; Cloudflare `wrangler.toml` and central worker-build pin; existing Fastly/Spin manifest and guest controls. No automatic scaffold file-layout cutover. |
| Current identity/docs | `docs/testing/development.md`, `docs/testing/provider-handlers.md`, `docs/testing/resource-proof-ownership.md`, affected current deployment guides and source-bound evidence consumers. Historical records keep their original bytes. |
| New evidence | `docs/testing/evidence/edgezero101-source-audit.md`, `docs/testing/evidence/edgezero101-upgrade-verification.md`: exact source classifications, final version/constraint delta and actual receipts. Do not mark expected commands executed. |

Read `AGENTS.md`, `crates/AGENTS.md`, contribution/project policy, the spec and
the actual current workflows before edits. If the implementation base materially
changes a listed boundary, return the changed design to review.

## Task 1: Acquire exact source and close the SDK audit

- [ ] **Step 1: Freeze the implementation inputs.** Record the merged plan
  commit, implementation base and inventory cutoff. Independently verify the
  official tag still resolves to the spec's commit; disagreement blocks work.
  Preserve the approved below-latest pins and do not enable optional AWS stores.
- [ ] **Step 2: Fetch the two complete endpoint object closures into an owned
  audit repository in the implementation worktree's private Git directory.**
  Run through `prf_run`:

```sh
audit_git="$(git rev-parse --path-format=absolute --git-path edgezero-audit.git)"
test -d "$audit_git" || git init --bare "$audit_git"
git --git-dir "$audit_git" fetch --no-tags --depth=1 https://github.com/IABTechLab/edgezero \
  cfcbfd2f41934176bef8f1c48b5a91a927a42e28 \
  05dabecf17dcaddb4a2afb1471faf8811b7adbaa
git --git-dir "$audit_git" diff --name-status \
  cfcbfd2f41934176bef8f1c48b5a91a927a42e28 \
  05dabecf17dcaddb4a2afb1471faf8811b7adbaa
git --git-dir "$audit_git" diff \
  cfcbfd2f41934176bef8f1c48b5a91a927a42e28 \
  05dabecf17dcaddb4a2afb1471faf8811b7adbaa -- crates/edgezero-core crates/edgezero-adapter crates/edgezero-cli
```

- [ ] **Step 3: Read the remaining changed reachable adapter/store/tool owners.**
  Use the same endpoint diff for all four `crates/edgezero-adapter-*` directories,
  selected stores, dependency manifests, decoder audits and scripts executed by
  Auctioneer's archive/provider verification. Classify every changed reachable
  owner in `edgezero101-source-audit.md` as retained, adapted or blocked, with
  an exact source and existing acceptance owner. Record unreachable optional
  code as such; a file census or release-note summary is not behavioral audit.
- [ ] **Step 4: Freeze the implementation candidate/constraint table.** Re-query
  the names in the dated inventory and new SDK graph. Keep build metadata
  separate from prereleases; exclude yanked releases. Record later publications
  separately instead of silently changing reviewed targets. For each retained
  old transitive major, identify the real parent edge and selected root/target.
  The binding SDK exceptions, Brotli and the AWS cohort where selected, are
  accepted scope, not an all-latest claim; confirm that the rustls pin stays
  unselected. Additional unresolved exceptions need a concrete maintainer
  decision.
- [ ] **Step 5: Commit the source-audit record.** Use `Record the dependency source and compatibility audit`.

## Task 2: Move the toolchain and make the source controls fail first

- [ ] **Step 1: Change only the Rust entry in `.tool-versions` to 1.100.1.**
  Acquire that toolchain and required components/targets using the existing
  project setup; verify actual selection rather than merely editing the file:

```sh
rust_toolchain="$(awk '$1 == "rust" { print $2 }' .tool-versions)"
rustup toolchain install "$rust_toolchain" --profile minimal --component rust-src --component rustfmt --component clippy
rustup target add --toolchain "$rust_toolchain" wasm32-unknown-unknown wasm32-wasip1 wasm32-wasip2
rustc --version
cargo --version
```

  Expected: the active Rust/compiler matches the central selection. A host
  override or missing tool is a setup blocker, not a passing migration.
- [ ] **Step 2: Update the expected release identity in `codec_pins.rs` first.**
  The independent expected source is the spec's repository/tag/commit, not
  whatever the lock currently contains. Keep positive-before-negative controls
  for missing, duplicate, mixed, renamed and malformed populations. Update
  independently authored synthetic fixtures; preserve legacy-baseline tests.
- [ ] **Step 3: Set the independent expected tuple from the pinned SDK's
  manifest and actual decoder audits.** At minimum migrate these current rows;
  add any newly load-bearing codec providers the audits require:

```text
async-compression 0.4.54       brotli 9.1.5
brotli-decompressor 6.4.2      compression-codecs 0.4.49
compression-core 0.4.34        flate2 1.1.11
serde_json 1.0.157            hyper 1.13.1
http 1.6.0                    bytes 1.12.2
```

- [ ] **Step 4: Run `cargo test --locked -p auctioneer-core --test codec_pins`.**
  Expected red: actual-source and actual-tuple controls reject the old lock,
  while relevant synthetic controls execute. Record real counts and errors.
  Compilation/setup failure is not this red result; make only necessary
  compiler compatibility fixes to reach the intended assertions.
- [ ] **Step 5: Classify new compiler/Clippy diagnostics.** Use the inherited
  policy. Fix behavior-relevant problems and narrowly scoped compatibility
  errors. A new stylistic restriction that conflicts with the project's
  established conventions may get a specifically named, justified policy
  decision; never allow all warnings or rewrite unrelated code wholesale.
- [ ] **Step 6: Pin the HTTP-date contract before removing `chrono`.** Add
  owner-local tests for `http_date_epoch_secs` to the `tests` module of
  `crates/auctioneer-cli/src/maintenance/gvl/mod.rs`, named with an
  `http_date_` prefix. Their expected instants come from independent
  arithmetic, not from either parser:

  | Input | Expected |
  | --- | --- |
  | `Thu, 27 Aug 2026 16:20:00 GMT` (IMF-fixdate) | `1787847600` |
  | `thu, 27 aug 2026 16:20:00 gmt` | `1787847600` |
  | `27 Aug 2026 16:20:00 GMT` (no day name) | `1787847600` |
  | `Thu, 27 Aug 2026 11:20:00 -0500` | `1787847600` |
  | `Thu, 31 Dec 2026 23:59:60 GMT` (leap second) | `1798761599` |
  | `Fri, 27 Aug 2026 16:20:00 GMT` (day name contradicts the date) | refused |
  | `Thu, 27 Aug 2026 16:20:00 GMT ` (trailing space) | refused |
  | `Thu, 27 Aug 2026 16:20:00 UTC` | refused |
  | `Thursday, 27-Aug-26 16:20:00 GMT` (RFC 850) | refused |
  | `Thu Aug 27 16:20:00 2026` (asctime) | refused |
  | empty input | refused |

  Run them on the current `chrono` parser; every case passes:

```sh
cargo test --locked -p auctioneer-cli --no-default-features --bin auctioneer-cli maintenance::gvl::tests::http_date_
```

  Expected: nonzero executed tests, all passing. These are the unchanged
  oracle for the Task 4 Step 4 migration.

## Task 3: Rebase the schema compiler without losing its contracts

- [ ] **Step 1: Acquire the authentic published compiler archive.** Verify its
  registry checksum against independently queried package metadata, inventory
  the complete archive and source provenance, and retain its license. Preserve
  old archives and patches; never edit source-owned lockfiles in old captures.
- [ ] **Step 2: Replay or port each patch in its established order.** Use the
  type-check, regex-initialization and explicit-cache contracts in
  `vendor/README.md`. Keep ordinary structured `quote`/`syn` generation,
  boolean-only explicit-cache ABI, no retry after cached constructor failure,
  original-pattern construction/limits and context-owned reference/memo state.
  Write the three `jsonschema-macros-core-0.66.1-*.patch` files with the existing
  suffixes. Do not drop a patch unless unpatched upstream passes the owning
  semantic/lifecycle controls and equivalent ownership is established.
- [ ] **Step 3: Update only active compiler version/archive/member/patch readers.**
  The exact owner files are in the ownership table. Retain tests rejecting
  unknown members, deletions, symlinks, partial replay and altered patches.
  Use the real new archive inventory and source-derived facts; do not replace
  independent semantics with hashes of whatever edited tree happens to exist.
- [ ] **Step 4: Preserve the existing regex patch and its exact source.** The
  frozen candidate already matches its upstream version. Any change to that
  target needs its separate authentic archive, patch replay and reviewed
  layout/feature controls; do not remove it to simplify resolution.
- [ ] **Step 5: Prepare the owning controls for the coupled dependency switch.**
  Keep existing compiler rejection, constructor/cache initialization,
  explicit-ABI refusal and replay cases. Add a focused regression first for
  any newly discovered upstream incompatibility; observe its intended failure
  before repair. The whole compiler scripts in Task 6 are the green gate.

## Task 4: Switch declarations, resolve the graph and adapt direct consumers

- [ ] **Step 1: Make the following coordinated root requirement changes.**
  Preserve surrounding metadata, default-feature choices and explicit features.
  Leave already-suitable broad ranges unchanged; they update in the lockfile.

| Dependency | New requirement |
| --- | --- |
| all six direct `edgezero-*` Git declarations | official repository, `tag = "v1.0.1"`, existing `default-features = false` |
| bytes / cookie | `=1.12.2` / `=0.18.4` |
| jsonschema / jsonschema-macros-core | `=0.66.1` / `=0.66.1` |
| brotli | `=9.1.5`, the accepted SDK constraint |
| gimli / object | `=0.34.1` / `=0.41.1` |
| reqwest | `0.13.5`, `default-features = false`, exactly `rustls`, `blocking`, `json` and `gzip` |
| trybuild | `=1.0.128` |
| wasmparser / wasm-encoder | `=0.264.0` / `=0.264.0` |
| worker | `=0.9.0`, retaining explicit HTTP features |
| chrono | removed from the workspace and `auctioneer-cli`; Step 4 migrates its only use to `time` |

  Use the latest rustls, as the user directed: leave the workspace's
  `rustls = "0.23"` requirement unchanged, and the lock selects 0.23.49, the
  latest stable release at the cutoff. The SDK uses its rustls pin only in
  `edgezero-adapter-axum`'s dev-dependencies and its own test harness, neither
  of which enters Auctioneer's graph. Keep Fastly, Spin SDK and validator
  aligned with the reviewed SDK tuple.
- [ ] **Step 2: Resolve and fetch the complete graph.** This broad update is
  explicitly authorized by #284; the narrow #265 prohibition on unrelated
  updates does not define this cycle's scope. A bare update selects the newest
  compatible releases at execution time; Step 3 holds them to the cutoff.

```sh
cargo update
cargo fetch --locked
cargo fetch --locked --target wasm32-unknown-unknown --target wasm32-wasip1 --target wasm32-wasip2
```

- [ ] **Step 3: Inspect every lock delta before proceeding.** Verify one SDK
  source, compatible provider type identity, exact audited tuple, the two
  intended path patches, replacement of yanked selections and the full retained
  constraint table. Capture normal/build trees for each real adapter and the
  CLI feature modes; metadata's package population alone is not reachability.
  Expected: no unreviewed fork, duplicate SDK/provider ABI or silent fallback.

  Hold the registry cutoff mechanically; `--publish-time` is unstable in Cargo
  1.100.1. `implementation_base` is the base recorded in Task 1 Step 1. Run
  through `prf_run`:

```sh
upgrade_tmp="$(git rev-parse --path-format=absolute --git-path upgrade-run)"
mkdir -p "$upgrade_tmp"
cutoff='2026-12-17T22:02:37.332925+00:00'
git show "$implementation_base:Cargo.lock" > "$upgrade_tmp/baseline.lock"
python3 -I - "$upgrade_tmp/baseline.lock" Cargo.lock "$cutoff" <<'PY'
import json, sys, time, tomllib, urllib.request
from datetime import datetime
baseline, current, cutoff = sys.argv[1], sys.argv[2], datetime.fromisoformat(sys.argv[3])
def registry_entries(path):
    with open(path, 'rb') as lock:
        return {(p['name'], p['version']) for p in tomllib.load(lock)['package']
                if p.get('source', '').startswith('registry+')}
changed = sorted(registry_entries(current) - registry_entries(baseline))
late = []
for name, version in changed:
    request = urllib.request.Request(f'https://crates.io/api/v1/crates/{name}/{version}',
                                     headers={'User-Agent': 'auctioneer-cutoff-check'})
    with urllib.request.urlopen(request, timeout=30) as response:
        meta = json.load(response)['version']
    if datetime.fromisoformat(meta['created_at']) > cutoff or meta['yanked']:
        late.append(f"{name} {version}: published {meta['created_at']}, yanked={meta['yanked']}")
    time.sleep(1)
print(f'{len(changed)} changed registry entries checked')
print('\n'.join(late) if late else 'none published after the cutoff or yanked')
sys.exit(1 if late else 0)
PY
```

  Expected: `none published after the cutoff or yanked` and exit 0. For each
  listed entry, run `cargo update -p <name>@<version> --precise <release>` with
  the newest earlier non-yanked release, then repeat the check. List every
  held release in the verification record. Adopting one, or moving the cutoff,
  returns to review.

  Confirm the maintenance `reqwest` selection in every build root that unifies
  with the SDK transport. The SDK transport selects no backend, so this check
  is its only guard:

```sh
upgrade_tmp="$(git rev-parse --path-format=absolute --git-path upgrade-run)"
mkdir -p "$upgrade_tmp"
tls_status=0
check_reqwest_root() {
  cargo tree --locked "$@" -e features -i reqwest > "$upgrade_tmp/reqwest-features.txt" || tls_status=1
  printf '%s: ' "$*"
  grep -o 'reqwest feature "[^"]*"' "$upgrade_tmp/reqwest-features.txt" | sort -u | tr '\n' ' '
  echo
  grep -q 'reqwest feature "rustls"' "$upgrade_tmp/reqwest-features.txt" || tls_status=1
  if grep -qE 'reqwest feature "(native-tls|default|http2|system-proxy|charset)"' "$upgrade_tmp/reqwest-features.txt"; then tls_status=1; fi
}
check_reqwest_root -p auctioneer-cli --no-default-features
check_reqwest_root -p auctioneer-cli
check_reqwest_root -p auctioneer-adapter-axum
check_reqwest_root --workspace
if grep -E '^name = "(native-tls|openssl|openssl-sys|hyper-tls|tokio-native-tls)"$' Cargo.lock; then tls_status=1; fi
test "$tls_status" -eq 0
```

  Expected: exit 0. Both CLI roots and the workspace root list exactly
  `blocking`, `gzip`, `json` and `rustls`, plus reqwest's internal `__rustls`,
  `__rustls-aws-lc-rs` and `__tls`. The Axum root lists the SDK's `blocking`,
  `json` and `rustls`. A `native-tls`, `default`, `http2`, `system-proxy` or
  `charset` feature in any root, or an OpenSSL-stack package in the lock,
  makes the block exit 1.
- [ ] **Step 4: Adapt actual direct API consumers.** Maintenance reqwest
  selects rustls explicitly with `ClientBuilder::tls_backend_rustls()`, so a
  later feature union cannot move it, and keeps TLS verification, redirects,
  timeouts and bounded reads.

  Replace `http_date_epoch_secs`'s `chrono::DateTime::parse_from_rfc2822` with
  `time::OffsetDateTime::parse(raw, &Rfc2822)` and its `unix_timestamp()`.
  Then run the Task 2 Step 6 tests unchanged. The contradicting day name and
  the trailing-space cases must fail first, because `time` 0.3.55 accepts both.
  Then refuse a day name that differs from the parsed date's weekday and any
  trailing whitespace, and rerun until every case passes. Delete the `chrono`
  import and declarations, and confirm that `chrono` left the CLI's builds
  while `worker` still holds it:

```sh
upgrade_tmp="$(git rev-parse --path-format=absolute --git-path upgrade-run)"
mkdir -p "$upgrade_tmp"
cargo tree --locked -p auctioneer-cli -e normal,build --prefix none > "$upgrade_tmp/cli-tree.txt"
cargo tree --locked -p auctioneer-cli --no-default-features -e normal,build --prefix none >> "$upgrade_tmp/cli-tree.txt"
cargo tree --locked --workspace --target all -e normal,build -i chrono --depth 1
! grep '^chrono ' "$upgrade_tmp/cli-tree.txt"
```

  Expected: every `cargo tree` exits 0; the inverted tree lists only
  `worker v0.9.0` above `chrono`; and the final command prints nothing and
  exits 0.

  Brotli preserves the archive's decoded-byte/growth gates. Object/gimli/wasm
  tools continue reading actual artifacts and target facts.
  Serde/TOML/cookie/crypto updates preserve independent
  wire/error/permission/MAC expectations. Keep tests beside existing owners;
  use existing synthetic infrastructure.
- [ ] **Step 5: Handle compiler diagnostic fixtures as reviewed contracts.**
  Do not bulk-run snapshot overwrite modes. Preserve original upstream and
  frozen captures. If a current compiler diagnostic control needs a versioned
  expectation, prove its original refusal/semantic invariant remains, propose
  the exact versioned owner and obtain the required design review before
  changing that contract. Do not recapture old evidence to get green.
- [ ] **Step 6: Run the source green checkpoint.**

```sh
cargo test --locked -p auctioneer-core --test codec_pins
cargo clippy --locked -p auctioneer-core --test codec_pins -- -D warnings
cargo test --locked -p auctioneer-config --features build-support --lib --test root_shape
cargo test --locked -p auctioneer-gvl-schema --all-targets
```

  Expected: nonzero owning test counts, correct tuple/source and no weakened
  assertions. Commit the coupled source/manifest/lock/compiler changes only
  after they form a coherent candidate; do not publish a partial tuple as
  ready. Use `Upgrade the SDK and resolve the reviewed Rust dependency graph`.

## Task 5: Adapt CLI/providers and active source identities

- [ ] **Step 1: Update the actual active readers named in the ownership map.**
  Change the Axum resource-profile SDK identity, CLI resource/qualification
  source readers, current synthetic fixtures and the SDK locator. Preserve
  acceptance of correctly bound historical baselines; do not change old
  captures to make them look current. Extend parser tests first when the
  locator, release helpers or provider tuple introduces a new shape.
- [ ] **Step 2: Keep the single typed CLI/configuration path.** Adapt
  `application.rs` dispatch to the inspected SDK command arguments. Add
  owner-local positive/refusal cases for any changed local-provision/config
  behavior, including declared paths, missing secrets, preservation of custom
  content and safe errors. Use disposable fictional project/store state.
  Never run provision/config push against the user's checkout, live stores
  or a deployment. Keep tracked manifest ownership unless a separately
  reviewed requirement actually changes it.
- [ ] **Step 3: Make the required Cloudflare tool transition.** Move the
  central worker-build pin to the matching 0.9 release. Check current Wrangler
  supports worker 0.9's runtime imports, with the existing compatibility date
  and flags retained. Do not copy the SDK's entire tool table. Record any
  additional required provider-tool change and its exact compatibility evidence
  before changing it; unrelated Actions/Node/provider versions stay untouched.
- [ ] **Step 4: Cover changed protocol boundaries through existing owners.**
  If the source audit changes Auctioneer-observable behavior, first add a
  failing control for strict/over-limit Brotli, native framing, non-ASCII
  header construction, Spin error attribution or Cloudflare scheduling refusal
  at that owner's existing seam. Preserve target distinctions: a transport
  which removes a raw header cannot prove a raw-header rejection case. Use
  byte construction only where the protocol permits opaque header bytes.
  Preserve exact call/bidder attribution, absolute cutoffs, revocation and
  funded completion/egress ownership. No new HTTP stack or raw-header authority.
- [ ] **Step 5: Run the focused compatibility checkpoint.** First acquire the
  ordinary locked prerequisites in `docs/testing/development.md`. Then run:

```sh
cargo test --locked -p auctioneer-core --test codec_pins --test edgezero_fanout
cargo test --locked -p auctioneer-core --test resolve_runtime_config --test runtime_config_failclosed
cargo test --locked -p auctioneer-core --test usersync_reference --test usersync_resources
cargo test --locked -p auctioneer-core --lib handlers::auction::
cargo test --locked -p auctioneer-adapter-axum --test cancellation --test wave_transport
cargo test --locked -p auctioneer-adapter-axum --features insecure-bidders --test privacy_wire
cargo test --locked -p auctioneer-adapter-axum --test resource_profile
cargo test --locked -p auctioneer-cli --bin auctioneer-cli maintenance::gvl::
cargo test --locked -p auctioneer-cli --test qualification_harness --test qualification_evidence --test bidders_resources
cargo test --locked -p auctioneer-cli --no-default-features --all-targets
cargo clippy --locked -p auctioneer-cli --bin auctioneer-cli --tests -- -D warnings
```

  Expected: actual nonzero dispatch for each filtered owner and no silent
  `required-features` omission. Test filters may be corrected to actual current
  names after listing them; a zero-test exit is not passing evidence. Existing
  test isolation and legitimate ignores keep their distinct required owners.
- [ ] **Step 6: Update current setup/identity documentation, then commit.**
  Keep historical notes frozen. Document the Axum local store-format boundary
  and any necessary operator migration without deleting or rewriting state.
  Use `Adapt SDK consumers and active source identity controls`.

## Task 6: Verify compiler, resource and privacy contracts

- [ ] **Step 1: Prepare owned verification output and exact SDK location.**
  For local script runs, use a private output directory and the locator's
  existing safe single-record import procedure from
  [development/test ownership](../../testing/development.md#fresh-checkout).
  Never source an environment-file record as executable shell.

```sh
upgrade_tmp="$(git rev-parse --path-format=absolute --git-path upgrade-run)"
mkdir -p "$upgrade_tmp"
export RUNNER_TEMP="$upgrade_tmp"
GITHUB_ENV="$(mktemp "$upgrade_tmp/sdk-env.XXXXXX")"
export GITHUB_ENV
bash .github/workflows/scripts/test/locate-pinned-sdk.sh
```

  Validate/import the resulting literal SDK-root record exactly as documented.
  Acquire the guide's source/reference checkouts and tools before their
  consumers. A missing prerequisite is not permission to skip a control.
- [ ] **Step 2: Run the existing complete compiler controls.** These are heavy
  serial owners and may execute in CI instead of duplicating them locally.
  Record which runner executed each command and retrieve its actual results.

```sh
bash .github/workflows/scripts/test/verify-schema-compiler-conformance.sh all
bash .github/workflows/scripts/test/verify-config-build-failures.sh
bash .github/workflows/scripts/test/execute-catalog-publication.sh
bash .github/workflows/scripts/test/verify-schema-core-secure.sh
bash .github/workflows/scripts/test/verify-schema-metadata-secure.sh
bash .github/workflows/scripts/test/verify-schema-core-development.sh
bash .github/workflows/scripts/test/verify-schema-metadata-development.sh
cargo test --locked -p auctioneer-bidder --test test_isolation
```

  Preserve the schema script's six explicitly separate source probes: four
  actual application artifacts, compiler private-layout ABI facts and selected
  guest execution. All six must execute in their existing CI owners; the
  script's filtered pass alone is incomplete. Retain independent replay,
  rejection, workload, source/operand and allocator/process controls.
- [ ] **Step 3: Reconcile resource claims on the actual changed sources.**
  Review the SDK decoder audits, compiler/regex source and compiler-layout
  facts against the existing installed budget and proof ownership. Run the
  existing current-source producer/consumer chain with its normal environment:

```sh
cargo run --locked -p auctioneer-cli -- bidders resources --check --all-adapters --capture-audit > "$RUNNER_TEMP/resource-audit.toml"
cargo run --locked -p auctioneer-cli -- bidders resources --check --all-adapters --audit "$RUNNER_TEMP/resource-audit.toml" > "$RUNNER_TEMP/resource-audit.md"
bash .github/workflows/scripts/test/reconcile-resource-fit.sh
cargo test --locked -p auctioneer-cli --test resource_boot_parity
```

  Preserve exact source matching and the current proof/resource categories.
  An updated identity is not itself a new numerical premise. Record newly
  invalidated evidence or blocked fit; never raise bounds, lower workloads,
  replace the shared equation or mark an open target proof complete. Changes
  owned by unmerged #47 work require explicit coordination, not silent copying.
- [ ] **Step 4: Exercise the changed parser/wire/permission contracts in the
  existing secure and development owners.** Include generated hostile inputs
  where a decoder changed, independently varied config/privacy inputs,
  before-state removal controls and signed-cookie reference compatibility.
  The full CI lanes own the broad regression set; focused tests do not replace
  their ordinary isolation, source provenance or feature coverage.
- [ ] **Step 5: Record only executed observations.** Start
  `edgezero101-upgrade-verification.md` with the complete version delta,
  root/target constraints, source-audit dispositions and actual commands/results.
  Label not-run/blocked controls accurately. Commit source/evidence corrections
  before freezing the publication head; do not create a new commit merely to
  append a receipt for the preceding head.

## Task 7: Run the complete hosted and provider matrix

- [ ] **Step 1: Inspect the actual implementation-base workflows.** The
  authoritative owners are
  [Tests](../../../.github/workflows/test.yml),
  [Format/Clippy](../../../.github/workflows/format.yml),
  [Fastly](../../../.github/workflows/ci-fastly.yml),
  [Cloudflare](../../../.github/workflows/ci-cloudflare.yml) and
  [Spin](../../../.github/workflows/ci-spin.yml). Retain every lane, setup
  input, test-summary gate and size ceiling. Do not copy their shell bodies
  into a new workflow or weaken skips/thresholds to accept changed dependencies.
  Two scheduled-only workflows also build the upgraded CLI; Step 4 owns them.
- [ ] **Step 2: Publish the implementation PR and trigger the unchanged matrix.**
  Use the cycle's branch/upstream and verified one-account authentication.
  The non-draft PR body identifies the merged plan, actual full implementation
  scope, preflight results, pending CI and known constraints. Do not claim
  full acceptance while jobs remain pending. Review actual current-head checks:

```sh
gh pr view "$pr_number" --repo IABTechLab/auctioneer --json state,isDraft,headRefOid,baseRefName,url
gh pr checks "$pr_number" --repo IABTechLab/auctioneer --watch
gh run view "$run_id" --repo IABTechLab/auctioneer --log
```

  Obtain `pr_number` from PR creation/readback and each `run_id` from that
  head's actual workflow runs. Keep long-running monitoring responsive; do
  not block conversation on a single lengthy watch. Expected: every applicable
  current-head job finishes successfully with its required dispatch, including
  secure/default/insecure, CLI, evidence producers, compiler/source, six separate
  source probes, conformance, native artifact and guest checks. The old plan's
  or old head's CI does not count.
- [ ] **Step 3: Verify provider execution/packaging separately from Cargo.**
  Existing provider jobs own these exact paths; their outputs and setup belong
  to the run that actually executed them:

  | Provider | Required verification owner |
  | --- | --- |
  | Fastly | `build-test-guest.sh`, then the ignored `boot_logging` and `manifest_health_stores` controls with that exact guest and actual runtime; workspace-root `fastly compute build --package-name auctioneer`; `measure-package.sh`. |
  | Cloudflare | Matching worker-build, adapter-directory `npx --yes wrangler@4 deploy --dry-run --outdir out/cf`, then `measure-upload.sh`; preserve compatibility date/flags and reported gzip/raw size gates. |
  | Spin | Existing ignored `manifest_usersync_cookie_keys` control, adapter-directory `spin build`, then `measure-component.sh`; preserve actual runtime/component and hosted-contract distinctions. |

  Use each workflow's exact setup, output/log paths and literal environment
  import procedure. No deployment, authenticated store mutation or guessed
  binary path is authorized. Compilation/packaging cannot establish a provider
  runtime or memory fact that the existing job does not exercise.
- [ ] **Step 4: Cover the scheduled-only workflows before merge.**
  [Refresh GVL](../../../.github/workflows/refresh-gvl.yml) and
  [OpenRTB drift](../../../.github/workflows/check-openrtb-drift.yml) build
  `auctioneer-cli --no-default-features` with the upgraded Rust and lock but
  never run on a pull request. The drift command already runs in the Tests
  secure-lane step "Check the independently sourced OpenRTB field catalogue",
  against the pinned local source. Its current-head result is the drift owner.
  The scheduled drift job has failed since 2026-11-23 with
  `source digest does not match manifest sha256`, an upstream change this
  upgrade neither causes nor fixes.

  The refresh is the only live user of the migrated TLS client. Run it from a
  disposable extraction of the implementation head, outside the working tree:

```sh
refresh_tmp="$(git rev-parse --path-format=absolute --git-path refresh-run)"
mkdir -p "$refresh_tmp"
git archive HEAD | tar -x -C "$refresh_tmp"
cd "$refresh_tmp"
rm crates/auctioneer-config-data/data/gvl_archive/manifest.json
cargo run --locked -p auctioneer-cli --no-default-features -- gvl refresh
```

  Without a live manifest the tool disables reuse and fetches everything.
  Expected: exit 0, and the log has `fetching` lines for
  `https://vendor-list.consensu.org/v3/vendor-list.json`, the `/v2/` list, the
  `/v3/archives/` versions and `https://cmplist.consensu.org/v2/cmp-list.json`.
  Archived version files that existed before the run must be byte-identical
  afterwards; a changed immutable archive means the new client decoded
  differently. Record the host OS. The scheduled job runs on `ubuntu-latest`,
  which verifies through `rustls-native-certs`, not macOS Security.framework,
  so repeat the forced fetch on Linux in a disposable container:

```sh
rm crates/auctioneer-config-data/data/gvl_archive/manifest.json
rust_toolchain="$(awk '$1 == "rust" { print $2 }' .tool-versions)"
docker run --rm -v "$refresh_tmp:/src" -w /src -e CARGO_TARGET_DIR=/tmp/target \
  "rust:$rust_toolchain" \
  cargo run --locked -p auctioneer-cli --no-default-features -- gvl refresh
```

  Expected: exit 0, with `fetching` lines for both hosts. Without Docker,
  record the Linux path for both hosts as not run before merge. Never commit
  archive data from these runs; delete `$refresh_tmp` afterwards.

  Optionally, and only with the user's approval, dispatch
  `refresh-gvl.yml` on the implementation branch while the branch's GCL expiry
  (`gcl.fetched_at` plus `gcl.cache_max_age_secs`) is more than a day away.
  That run reuses the fresh GCL, reports `advanced=false` and writes nothing. A
  run that advanced the expiry would push a `refresh-gvl/<expiry>` branch
  carrying the implementation commits and open a pull request against main.
  It runs the exact workflow, but it can fetch only from
  `vendor-list.consensu.org`. Read back success and record which hosts its log
  shows it fetched from; a run without a `fetching` line exercised no TLS.
- [ ] **Step 5: Resolve author failures and rerun the changed head.** Any new
  commit requires appropriate preflight and full current-head CI/review again.
  External service/tool/base blockers get exact errors and the responsible next
  actor; do not manufacture unrelated code changes or call them pre-existing
  without matching base/head reproduction. User dismissal and merge gates
  remain separate; this plan grants neither.

## Task 8: Verify graph boundaries and finish the review handoff

- [ ] **Step 1: Capture source/feature graphs for the immutable candidate.**
  Keep the raw-model feature-off boundary distinct from the engine/adapter
  graph; workspace-wide lock membership does not establish runtime reachability.
  At minimum retain:

```sh
cargo tree --locked -p auctioneer-openrtb --edges normal,build --target wasm32-wasip1
cargo tree --locked -p auctioneer-core --edges normal,build --target wasm32-wasip1
cargo tree --locked -p auctioneer-adapter-fastly --edges normal,build --target wasm32-wasip1
cargo metadata --locked --offline --format-version 1 --filter-platform wasm32-wasip1
```

  Compare actual selected roots/features and provider identities, not merely
  package-name sets. Expected: the model boundary adds no SDK runtime; engine
  and adapter selections use the reviewed single SDK and approved patch/source
  closure. Preserve any existing model/engine graph controls and their oracles.
- [ ] **Step 2: Re-query cutoff drift and finalize constraints.** Keep the six
  below-latest SDK declarations explicit, showing that Brotli binds, rustls is
  unselected and the AWS cohort's actual reachability. List every release held
  back at the cutoff in Task 4 Step 3. Any additional retained latest-stable
  exception needs a named upstream edge, impact and maintainer decision; it is
  not covered by the written-spec approval. No strict date-free all-latest
  claim. Record fresh yanked status and source/tag identity without silently
  changing the reviewed artifact.
- [ ] **Step 3: Submit the verified implementation for independent review.**
  The final body links the plan, source audit, inventory and verification record;
  names the tested head, source/tool/feature tuple, exact results and remaining
  target limitations; and records the accepted retained-version scope. Verify
  OPEN/non-draft/intended head/default base before the `CREATOR: ` handoff.
  Do not approve or resolve findings. Address each finding in its original
  thread and request re-review after any correction.
- [ ] **Step 4: Deliver the Trusted Server coordination facts.** Provide the
  immutable Auctioneer revision, SDK/provider tuple, raw-model and engine graph
  facts, patch provenance and exact remaining requirements. An older Trusted
  Server SDK graph must explicitly reconcile before linking. Do not mutate its
  repository, run its integration rollout or close #51/#76/#266 from this task.
- [ ] **Step 5: Merge/close/clean only under the Creator gates.** After accepted
  findings, passing applicable current-head checks and the user's required
  merge decision, merge with the head guard and read back the default-branch
  merge SHA. Verify #284's delivered accepted scope and closure; never close
  epic #12 merely because this child completes. Then read back the first
  `refresh-gvl` run on main, either the next scheduled run or a dispatch on
  main with the user's approval: it succeeds, and record which hosts its log
  shows it fetched from. Record the merged archive's GCL expiry and read back
  the first run at or after it, which must fetch `cmplist.consensu.org` and
  succeed. Also read back the first scheduled drift run, which may fail only
  on the known source-digest message, never on build or timeout. Post the
  results on #284. The cycle is not complete until the refresh runs pass. Report a failure to the user at once as a regression and reopen #284,
  because the build gate turns red at that expiry. Clean only this phase's
  merged, owned worktree/branches/resources, using `prf_unowned` and
  non-forcing removal. Retain shared caches, unowned files, unmerged work and
  other cycles.

## Planning validation and execution handoff

For this prose-only planning PR, run `git diff --check` for the complete diff,
check local document links/anchors, inspect the rendered tables/fences, and
syntax-check the changed shell examples with `bash -n` without executing
their commands. The inventory retains its baseline counts; never compare it
to the future upgraded lock and call that historical difference a test failure.
Product suites are **not applicable (docs-only)** during planning. Existing
hosted required checks still apply to the actual planning head.

Complete the advisory plan-document review before publishing the non-draft
planning PR. Independent PRfection review and the user's planning-merge decision
follow. This plan is not an instruction to begin runtime implementation while
those gates remain pending.
