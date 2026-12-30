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
and conditional AWS exceptions remain. On 2026-12-18 the user approved the
revisions made after `eb30b4b`, which the spec's status lists, and decided to
use the latest rustls and to remove `chrono`.

The planning PR contains only the spec, inventory and this plan, with
`PRfection phase: plan` and `Refs #284`. Run document checks and the required
advisory plan review, then submit it non-draft for independent PRfection review.
Only after current-head approval and the user's planning-merge decision may
CREATOR merge it. Keep #284 open. Create a separate implementation worktree
from updated `origin/main`; never append runtime code to the planning branch.
The implementation PR uses `PRfection phase: implementation`, `Refs #284`
and the actual merged planning commit. On 2026-12-19 the user explicitly
approved this narrow exception to Creator's usual `Closes #N` requirement:
keep #284 open through the required post-merge readbacks, then close it
manually only after they meet the acceptance criteria. This exception grants
no merge, failed-check dismissal or deployment approval.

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
| Selection | `Cargo.toml`, `Cargo.lock`, `.tool-versions`: reviewed requirement/SDK/tool changes and complete resolution; `crates/auctioneer-cli/Cargo.toml`: remove `chrono` while preserving the existing time feature/range boundary; do not enable `large-dates`. Preserve feature forwarding and local workspace metadata. |
| Compiler patch | `vendor/jsonschema-macros-core/`, new authentic `vendor/jsonschema-macros-core-0.66.1.crate`, three versioned patches under `vendor/patches/`, `vendor/README.md`: current source and replay contract. Retain historical archives/patches. |
| Compiler controls | `crates/auctioneer-provider/tests/schema_vendor/mod.rs`, `schema_build/mod.rs`, `schema_build/schema_regex_vendor/mod.rs`, `schema_build_cases/mod.rs`, `schema_compiler_controls.rs`, `schema_matchers/mod.rs`, `schema_residency/descriptor.rs`, `schema_source_conformance.rs`, `schema_build/compiler_layout.rs` and `schema_residency/program_construction.rs`: active compiler/layout/release gates and synthetic controls; adapt only after the source-premise audit. |
| Reviewed resource premises | `crates/auctioneer-provider/tests/schema_validation/{operations/premises/mod.rs,handoff/source/mod.rs,report/mod.rs}`: merged #47's registry, helper-runtime, feature/checksum and Rust-release bindings, including the handoff's independent `assert_registry_projection` literal oracle; and `crates/auctioneer-provider/tests/schema_build/regex_dependencies.rs::helper_runtime_registry`: live N1/U1 package and edge projection. Retain independent refusal controls. The target N1 implementation/coverage change requires planning re-review and a new maintainer decision. |
| Synthetic registry fixtures | `crates/auctioneer-provider/tests/schema_build/regex_dependencies.rs`: classify its fake old-version/checksum fixtures separately from the live reviewed `helper_runtime_registry` package list/edge contract above. Metadata extraction must observe the actual graph. |
| Compiler diagnostics | `crates/auctioneer-macros/tests/conformance/fail/*.stderr`: Task 4 Step 5's reviewed, versioned diagnostic-expectation contract; preserve historical captures and rejection semantics. |
| Current source citations | `crates/auctioneer-runtime/src/{auction_budget,bidder_credentials,bounded_json,budget}.rs`; `crates/auctioneer-provider/tests/schema_{heap_layout,nfa_heap,onepass_bounds,onepass_construction,pool_heap}/` and `schema_nfa_heap/target.rs`: re-read cited dependency/std bodies and update current citations only when the new source supports the premise. |
| SDK/decoder identity | `crates/auctioneer-core/tests/codec_pins.rs`, `crates/auctioneer-cli/tests/qualification_harness.rs`, `.github/workflows/scripts/test/locate-pinned-sdk.sh`: new canonical source and independently audited decoder/parser tuple. |
| Core/runtime compatibility | `crates/auctioneer-core/src/{config,handlers,outbound,auction}/`, `crates/auctioneer-runtime/src/`, and existing owner-local tests: change only code implicated by the endpoint audit or actual diagnostics. Preserve portable logic, funding and privacy. |
| CLI/archive compatibility | `crates/auctioneer-cli/src/{application.rs,maintenance/gvl/mod.rs,qualification/harness/commands.rs,qualification/harness/providers/mod.rs,bidders/resources/mod.rs,bidders/resources/review.rs,bidders/resources/records/mod.rs}`, `crates/auctioneer-config-data/build.rs`: actual API/source/codec consumers. |
| Adapter contracts | Four existing adapter `src/` and test owners, particularly Axum `src/resource_profile.rs` and `tests/resource_profile.rs`; Cloudflare `wrangler.toml` and central worker-build pin; existing Fastly/Spin manifest and guest controls. No automatic scaffold file-layout cutover. |
| Current identity/docs | `docs/testing/development.md`, `docs/testing/provider-handlers.md`, `docs/testing/resource-proof-ownership.md`, `docs/bidders/schema-qualification.md`'s current compiler status (dated checkpoint sections remain historical), affected current deployment guides and source-bound evidence consumers. Historical records keep their original bytes. |
| New evidence | `docs/testing/evidence/edgezero101-source-audit.md`, `docs/testing/evidence/edgezero101-upgrade-verification.md`: exact source classifications, final version/constraint delta and actual receipts. Do not mark expected commands executed. |

Read `AGENTS.md`, `crates/AGENTS.md`, contribution/project policy, the spec and
the actual current workflows before edits. If the implementation base materially
changes a listed boundary, return the changed design to review.

## Reviewed-premise migration prerequisite

Before changing a reviewed version, checksum, feature set, release or source
citation, audit the new dependency/std bodies and cited lines and obtain the
explicit maintainer decision required by merged #47's
[reviewed premise contract](../specs/2026-11-22-schema-validation-resources-design.md).
Old numeric approval and this dependency plan do not grant that decision.
Use independent registry metadata, authenticated archives/compiler releases and
reviewed feature owners for expectations; never copy the upgraded lock or
observed output into an oracle. Preserve coefficients, limits, required joins,
refusals and final completeness gates. If a premise fails, stop with that
incompatibility for review rather than weakening its predicate. Frozen evidence
keeps its bytes; current source citations change only after re-establishing the
premise, and fake/negative controls stay distinct.

This prerequisite is applied separately to the Rust/std packet before the
staged repairs in Task 2 Step 7; to the compiler patch/options/source packet
review in Task 3 Step 3 before applying its prepared readers in Task 4 Step 1; and to the actual
resolved dependency packet in Task 4 Step 6 before GREEN and commit in Step 7.
The Rust/std packet requires planning re-review and a new explicit maintainer
decision **before Task 2 Step 7 repairs its gates**. Moving the confirmed
toolchain target changes the bound compiler/std tuple and cited source
bodies; choosing Rust 1.100.1 does not review that audited premise packet.
The compiler packet likewise requires planning re-review and a new explicit
maintainer decision under #47's contract, before applying Task 3's prepared
reader changes in Task 4 Step 1, not retrospective approval after resolution.
The resolved dependency packet also requires planning re-review and a new
maintainer decision **before Task 4 Step 6 migrates N1**. Published
`jsonschema-value` 0.66.1 removes the `num-cmp` dependency and replaces that
crate's cast-based macros with different in-crate `src/num_cmp.rs` comparison
code, including i128 and exact-f64 conversion paths. This is a technical N1
premise/coverage change, not an identity-only substitution. Audit the new
runtime basis, helper projection package list and edges, validator count
(currently seven) and rows, source multiplicities and each required join.
The new packet must establish applicability of the unchanged numerical
ceilings; if it cannot, stop for a separately reviewed proposal. This plan
does not approve that future packet or transfer #47's old approval to it.
The later resource reconciliation is not the first audit or approval point.

## Task 1: Acquire exact source and close the SDK audit

- [ ] **Step 1: Freeze the implementation inputs.** Record the merged plan
  commit, implementation base and inventory cutoff. Independently verify the
  official tag still resolves to the spec's commit; disagreement blocks work.
  Preserve the approved below-latest pins and do not enable optional AWS stores.
  Persist the immutable starting commit once, before implementation edits or
  commits, so independent shell calls cannot lose the baseline:

```sh
set -euo pipefail
upgrade_tmp="$(git rev-parse --path-format=absolute --git-path upgrade-run)"
mkdir -p "$upgrade_tmp"
(set -C; git rev-parse --verify 'HEAD^{commit}' > "$upgrade_tmp/implementation-base")
```

  Existing baseline files make initialization refuse rather than overwrite.
  On resume, verify that recorded full SHA against the implementation's initial
  base and evidence record; never replace it with the new HEAD, index or a
  moving ref.
  Verify the actual tag as a separate self-contained block, both now and at
  final handoff. Fetching the expected SHA in Step 2 does not check a tag.
  Accept a peeled annotated-tag commit, or the direct SHA for a lightweight
  tag; refuse missing, duplicate, malformed or moved populations:

```sh
set -euo pipefail
upgrade_tmp="$(git rev-parse --path-format=absolute --git-path upgrade-run)"
mkdir -p "$upgrade_tmp"
sdk_tag='v1.0.1'
git ls-remote --tags https://github.com/IABTechLab/edgezero \
  "refs/tags/$sdk_tag" "refs/tags/$sdk_tag^{}" > "$upgrade_tmp/sdk-tag.tsv"
sdk_resolved="$(awk -v tag="refs/tags/$sdk_tag" '
  NF != 2 || length($1) != 40 || $1 ~ /[^0-9a-f]/ { bad=1; next }
  $2 == tag { direct=$1; directs++; next }
  $2 == tag "^{}" { peeled=$1; peels++; next }
  { bad=1 }
  END {
    if (bad || directs != 1 || peels > 1) exit 1
    print (peels == 1 ? peeled : direct)
  }' "$upgrade_tmp/sdk-tag.tsv")"
test "$sdk_resolved" = '05dabecf17dcaddb4a2afb1471faf8811b7adbaa'
```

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
- [ ] **Step 5: Inventory all upgraded identities at the implementation base.**
  #268/#47 merged at `675b8f4b16f685bb557596ee5ca52d466f2c5bd9`.
  The initial four-version search there has 185 hits in 37 files; those are
  discovery counts, not acceptance oracles. Start with:

```sh
set -euo pipefail
upgrade_tmp="$(git rev-parse --path-format=absolute --git-path upgrade-run)"
implementation_base="$(cat "$upgrade_tmp/implementation-base")"
printf '%s\n' "$implementation_base" | grep -Eq '^[0-9a-f]{40}$'
[ "${#implementation_base}" -eq 40 ]
git rev-parse --verify "$implementation_base^{commit}" >/dev/null
git grep -n -e '1\.98\.1' -e '0\.62\.0' -e '1\.0\.229' -e '1\.0\.150' \
  -e 'cfcbfd2f41934176bef8f1c48b5a91a927a42e28' \
  "$implementation_base" -- crates .github scripts docs > "$upgrade_tmp/old-pin-hits.txt"
```

  Extend the search with every old identity changed by the manifest/lock,
  toolchain, SDK and decoder audit, including checksum/feature premises and
  source-line citations. Classify each hit in the source-audit record as a live
  check, synthetic fixture, frozen capture or current source-citing comment.
  Name its caller and executed CI owner; mixed files need per-hit classification.

  Live owners include `schema_source_conformance.rs::native_layout_identity`;
  `schema_residency/program_construction.rs::require_selection`;
  `schema_validation/operations/premises/mod.rs::{check_reviewed_rust_release,
  validate_dependencies,validate_helper_runtime_dependencies}`;
  `schema_validation/handoff/source/mod.rs`'s real-source dispatch;
  `schema_validation/report/mod.rs`'s current-build and recapture controls.
  In `schema_build/regex_dependencies.rs` classify synthetic literals
  separately from `helper_runtime_registry`'s live reviewed package list and
  edge contract. `crates/auctioneer-cli/tests/qualification_harness.rs::offline_input`
  is a live SDK-pin fixture: migrate its positive identity independently from
  the spec, retaining the offline-success/no-deployed-readiness assertions.
  `docs/bidders/schema-qualification.md`'s current 0.62.0 status is current
  documentation; its dated checkpoint narrative and evidence remain frozen.
  The ownership table names these files. `schema_build/compiler_layout.rs` and
  `schema_build/native_dwarf.rs` also contain deliberately fake compiler data:
  update only independently justified fixtures, never sweep every old version.

  Frozen examples include `tests/conformance/fixtures/reference/schema-residency/`,
  `tests/data/schema-matchers/` and core `tests/fixtures/resource_envelopes/`;
  their original bytes and provenance stay intact. Current source-citing
  comments in the table require an audit, not a version substitution.
- [ ] **Step 6: Commit the source-audit record.** Use `Record the dependency source and compatibility audit`.

## Task 2: Move the toolchain and make the source controls fail first

- [ ] **Step 1: Change only the Rust entry in `.tool-versions` to 1.100.1.**
  Acquire that toolchain and required components/targets using the existing
  project setup; verify actual selection rather than merely editing the file:

```sh
set -euo pipefail
rust_toolchain="$(awk '$1 == "rust" { print $2 }' .tool-versions)"
: "${rust_toolchain:?missing central Rust selection}"
rustup toolchain install "$rust_toolchain" --profile minimal --component rust-src --component rustfmt --component clippy
rustup target add --toolchain "$rust_toolchain" wasm32-unknown-unknown wasm32-wasip1 wasm32-wasip2
for tool in rustc cargo; do
  actual="$("$tool" --version)"
  case "$actual" in
    "$tool $rust_toolchain "*) printf '%s\n' "$actual" ;;
    *) printf '%s selects %s, not %s\n' "$tool" "$actual" "$rust_toolchain" >&2; exit 1 ;;
  esac
done
```

  Expected: exit 0 only when both active rustc and cargo exactly match the
  central stable release; a different release, patch or nightly suffix refuses. A host
  override or missing tool is a setup blocker, not a passing migration.
- [ ] **Step 2: Update the expected release identity in `codec_pins.rs` first.**
  The independent expected source is the spec's repository/tag/commit, not
  whatever the lock currently contains. Keep positive-before-negative controls
  for missing, duplicate, mixed, renamed and malformed populations. Update
  independently authored synthetic fixtures; preserve legacy-baseline tests.
  Rebuild each SDK-source negative from an independently authored accepted
  `tag=v1.0.1#05dabecf17dcaddb4a2afb1471faf8811b7adbaa` identity, changing
  exactly one component. Assert the accepted before-state in each case:

  | Negative | Sole changed component |
  | --- | --- |
  | Different tag | `tag=v1.0.0#05dabecf17dcaddb4a2afb1471faf8811b7adbaa` |
  | Revision selector | `rev=05dabecf17dcaddb4a2afb1471faf8811b7adbaa#05dabecf17dcaddb4a2afb1471faf8811b7adbaa` |
  | Different repository | `edgezero.git?tag=v1.0.1#05dabecf17dcaddb4a2afb1471faf8811b7adbaa`; keep the original scheme/owner |
  | Different commit, including renamed-package provenance case | `tag=v1.0.1#0123456789abcdef0123456789abcdef01234567` |
  | Old resolved revision | `tag=v1.0.1#cfcbfd2f41934176bef8f1c48b5a91a927a42e28` |

  Keep expected strings independent of the implementation under test. Apply
  the same single-component rule to the other SDK identity readers, including
  locator/provider/resource controls; do not leave an old tag plus old commit
  in a test that claims to isolate only one of them.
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
  | `Thu, 27 Aug 2026 22:20:00 -0500` (UTC is Friday) | `1787887200` |
  | `Fri, 27 Aug 2026 22:20:00 -0500` (wrong local weekday) | refused |
  | `Thu, 27 Aug 2026 16:20:00 +2400` | refused |
  | `Thu, 27 Aug 2026 16:20:00 +2500` | refused |
  | `(c) Thu, 27 Aug 2026 16:20:00 GMT` (before weekday) | refused |
  | `Thu, (c) 27 Aug 2026 16:20:00 GMT` (after comma) | refused |
  | `Thu, 27 (c) Aug 2026 16:20:00 GMT` (after day) | refused |
  | `Thu, 27 Aug (c) 2026 16:20:00 GMT` (after month) | refused |
  | `Thu, 27 Aug 2026 (c) 16:20:00 GMT` (after year) | refused |
  | `Thu, 27 Aug 26 (c) 16:20:00 GMT` (two-digit year boundary) | refused |
  | `Thu, 27 Aug 2026 16(c):20:00 GMT` (before first colon) | refused |
  | `Thu, 27 Aug 2026 16:(c)20:00 GMT` (after first colon) | refused |
  | `Thu, 27 Aug 2026 16:20(c):00 GMT` (before second colon) | refused |
  | `Thu, 27 Aug 2026 16:20:(c)00 GMT` (after second colon) | refused |
  | `Thu, 27 Aug 2026 16:20:00 (c) GMT` (before zone) | refused |
  | `Thu, 27 Aug 126 16:20:00 GMT` (legacy three-digit year) | `1787847600` |
  | `27 Aug 1899 16:20:00 GMT` | `-2219902800` |
  | `Thu, 27 Aug 2026 16:20:60 GMT` | `1787847659` |
  | `Thu, 27 Aug 2026 16:20:00 UT (c)` | `1787847600` |
  | `Thu, 27 Aug 2026 16:20:00 Z (c)` | `1787847600` |
  | `Thu, 27 Aug 2026 16:20:00 A (c)` (military-zone comment) | `1787847600` |
  | `Thu, 27 Aug 2026 16:20:00 a (c)` | `1787847600` |
  | `Thu, 27 Aug 2026 16:20:00 ut (c)` | `1787847600` |
  | `Thu, 27 Aug 2026 16:20:00 Y (c)` | `1787847600` |
  | `Thu, 27 Aug 2026 16:20:00 Z(c)` (no separator) | `1787847600` |
  | `Thu, 27 Aug 2026 16:20:00 Z  (c)` (two spaces) | `1787847600` |
  | `Thu, 27 Aug 2026 16:20:00 Z (c) (d)` (sequence) | `1787847600` |
  | `Thu, 27 Aug 2026 16:20:00 Z (c(d))` (nested comment) | `1787847600` |
  | `Thu, 27 Aug 2026 16:20:00 J (c)` | refused |
  | `27 Aug 12026 16:20:00 GMT` (extended year) | `317357367600` |
  | `Thu, 27 Aug 12026 16:20:00 GMT` | `317357367600` |
  | `Fri, 27 Aug 12026 16:20:00 GMT` (wrong weekday) | refused |
  | `Tue, 29 Feb 12000 00:00:00 GMT` (400-year leap boundary) | `316521302400` |
  | `29 Feb 12100 00:00:00 GMT` (non-leap century) | refused |
  | `27 Aug 02026 16:20:00 GMT` (leading-zero extended year) | `1787847600` |
  | `Thu, 31 Dec 2026 23:59:60 GMT` (leap second) | `1798761599` |
  | `Fri, 27 Aug 2026 16:20:00 GMT` (day name contradicts the date) | refused |
  | `Thu, 27 Aug 2026 16:20:00 GMT ` (trailing space) | refused |
  | `Thu, 27 Aug 2026 16:20:00 UTC` | refused |
  | `Thursday, 27-Aug-26 16:20:00 GMT` (RFC 850) | refused |
  | `Thu Aug 27 16:20:00 2026` (asctime) | refused |
  | `Thu, 27 Aug 2026 16:20: 00 GMT` (space after seconds colon) | refused |
  | `Thu, 27 Aug 2026 16:20:00 GMT` + tab | refused |
  | `Thu, 27 Aug 2026 16:20:00 GMT (c) ` (space after comment) | refused |
  | `27 Aug 0126 16:20:00 GMT` (four-digit year, no three-digit offset) | `-58170382800` |
  | `Thu, 27 Aug 2026 23:59:60 -0500` (offset leap second) | `1787893199` |
  | `31 Dec 262142 23:59:59 GMT` (last supported UTC second) | `8210266876799` |
  | `31 Dec 262142 23:30:00 +0100` | `8210266871400` |
  | `31 Dec 262142 23:30:00 -0100` (UTC crosses upper year limit) | refused |
  | `01 Jan 262143 00:00:00 GMT` | refused |
  | `01 Jan 0000 00:30:00 +0100` (UTC crosses into year -1) | `-62167221000` |
  | `Fri, 27 Aug 49 16:20:00 GMT` (2049 pivot side) | `2513694000` |
  | `Sun, 27 Aug 50 16:20:00 GMT` (1950 pivot side) | `-610530000` |
  | `Sat, 27 Aug 50 16:20:00 GMT` (weekday for 2050, not 1950) | refused |
  | `Thu, 27 Aug 2026 16 : 20 :60 GMT` (spaced colons and second 60) | `1787847659` |
  | `Thu, 27 Aug 2026 16:20 UT (c)` (no seconds) | `1787847600` |
  | `Thu, 27 Aug 2026 16:20:00 GMT ` + 31 nested parenthesis pairs | `1787847600` |
  | the same prefix + 32 nested parenthesis pairs | `1787847600` |
  | the same prefix + 33 nested parenthesis pairs | `1787847600` |
  | `Thu, 27 Aug 2026 16:20:00 GMT \ (c)` (escape outside a comment) | refused |
  | `Thu, 27 Aug 2026 16:20:00 GMT (c))` (extra closing parenthesis) | refused |
  | `Thu, 27 Aug 2026 16:20:00 GMT (a\)b)` (escaped close inside a comment) | `1787847600` |
  | `Thu, 27 Aug 2026 16:20:00 GMT (c\` (dangling escape) | refused |
  | `Thu, 27 Aug 2026 16:20:00 GMT (c` (unclosed comment) | refused |
  | `Thu, 27 Aug 2026 11:20:00 -0500 ` + 32 nested parenthesis pairs | `1787847600` |
  | `Thu, 27 Aug 2026 12:20:00 EST ` + 32 nested parenthesis pairs | `1787851200` |
  | `Thu, 27 Aug 2026 16:20 (c) UT` (comment before zone without seconds) | refused |
  | empty input | refused |

  Generate the depth rows from each row's literal prefix plus `"(".repeat(depth)`
  and `")".repeat(depth)`, keeping their independent fixed epoch. The 31/32
  pair straddles time's recursive-comment limit; 33 checks the next accepted
  depth. Also retain escaped-parenthesis, multi-comment, unclosed-comment,
  dangling-escape and trailing-whitespace controls for the suffix scanner.
  Run them on the current `chrono` parser; every case passes:

```sh
cargo test --locked -p auctioneer-cli --no-default-features --bin auctioneer-cli maintenance::gvl::tests::http_date_
```

  Expected: nonzero executed tests, all passing. These are the unchanged
  oracle for the Task 4 Step 4 migration. Weekday validation uses the
  parsed local calendar date before conversion to UTC: the late-evening
  `-0500` pair deliberately crosses a UTC day boundary. Legacy positive
  rows are retained acceptances, not newly approved divergences. Characterize
  malformed adjacent year/offset/comment/second cases independently as well.
  Bind year limits to chrono's original `MIN_YEAR = -262143` and
  `MAX_YEAR = (i32::MAX >> 13) - 1 = 262142` and test the adjacent rejected
  UTC crossing above. Preserve allowed whitespace around the other colons
  while refusing whitespace after the seconds colon; do not generalize that
  refusal to all time-token spacing.

  In the same owner, characterize the complete lifetime calculation with
  `freshness_` tests: received_at `2026-08-27T16:20:00Z`, no Age, zero
  response delay and no Cache-Control freshness directive. With a matching
  valid Date header, Expires `Thu, 27 Aug 2026 17:20:00 GMT` returns 3600;
  Expires `27 Aug 12026 16:20:00 GMT` still fails specifically at the existing
  `fetched_at + cache lifetime overflows the timestamp range` guard. Repeat
  the extended-year case with Date absent, using received_at as before.
  Keep the parser's wide i64 result separate from the consumer's refusal.
  A malformed present Date must fail even when Cache-Control supplies max-age.
  No failed refresh may swap an invalid archive into live state.

```sh
cargo test --locked -p auctioneer-cli --no-default-features --bin auctioneer-cli maintenance::gvl::tests::freshness_
```

  Expected: nonzero original-parser characterization cases pass. Retain these
  same expectations after migration; do not enable a feature to turn the
  overflow refusal into a long-lived successful cache entry.
- [ ] **Step 7: Stage the Rust/std gate migration without masking later REDs.**
  Use the old lock/compiler graph while moving Rust. Run each command
  separately so an expected failure does not prevent the others:

```sh
cargo test --locked -p auctioneer-provider --test schema_source_conformance native_layout_candidates_bind_the_helper_census_without_allocating_queries
cargo test --locked -p auctioneer-provider --features insecure-bidders --test schema_source_conformance actual_sources_are_consumed_inside_the_bound_window
cargo test --locked -p auctioneer-provider --features insecure-bidders --test schema_source_conformance current_source_covers_every_discovered_owner
```

  **Stage A, first Rust refusals:** record the native-layout assertion in
  `schema_source_conformance.rs::native_layout_identity` and the descriptor's
  `schema_residency/program_construction.rs::require_selection` refusal.
  The handoff and report paths both enter `with_current_descriptor`, so
  `require_selection` masks their later premise checks. A failure there is
  not evidence of a dependency/checksum or `check_current_build` refusal.

  Before changing either gate, complete the Rust/std premise audit,
  planning re-review and new explicit maintainer decision described in the
  prerequisite section. Keep the old tuple frozen until that decision; the
  user's toolchain target alone does not approve new std applicability. Repair only the
  audited release gates and their source citations, observing each distinct
  refusal before its repair; do not bypass the descriptor to manufacture RED.
  The twelve admitted-release inputs in `program_construction.rs`'s own tests
  must move under that same audited Rust packet, preserving each distinct
  bad-source refusal and its independent expected value. Classify admitted
  fixtures separately from deliberately wrong-release controls; never bulk
  replace both. The module checks in Task 4 Step 7 must pass before commit.

  **Stage B, reviewed release/recapture:** once the descriptor gate admits the
  reviewed compiler, repeat `current_source_covers_every_discovered_owner`
  with `--features insecure-bidders` as above, matching the metadata-development
  owner. Record the next refusal in
  `schema_validation/operations/premises/mod.rs::check_reviewed_rust_release`.
  Repair it under the same audited Rust packet, and update its coupled
  `reviewed_std_premises_reject_a_different_compiler_release` positive literal
  (currently line 3777). Keep the existing negatives and also refuse old
  `1.98.1`, neighbours `1.100.0`/`1.100.2` and `1.100.1-nightly`; changing
  only the admitted literal leaves the new boundary untested. In `schema_validation/report/mod.rs` keep the recapture
  before-state assertion on the newly reviewed release and change it to a
  distinct unreviewed release; existing 1.99.0 remains distinct. Never replace
  the whole old/new pair with the same value. Run:

```sh
cargo test --locked -p auctioneer-provider --features insecure-bidders --test schema_source_conformance reviewed_std_premises_reject_a_different_compiler_release
cargo test --locked -p auctioneer-provider --features insecure-bidders --test schema_source_conformance current_source_covers_every_discovered_owner
```

  Expected: nonzero dispatched cases, an observed current-build release RED
  before repair, then GREEN for the audited Rust packet on the old dependency
  graph. Setup/compile failure is not the intended RED. Keep every unrelated
  source/checksum refusal intact.

  **Stage C is deferred to Task 4 Step 6:** only after the lock changes and
  these Rust gates no longer mask execution can the dependency/checksum REDs
  be observed and repaired under their own audited/approved packet.

## Task 3: Rebase the schema compiler without losing its contracts

- [ ] **Step 1: Acquire the authentic published compiler archive.** Verify its
  registry checksum against independently queried package metadata, inventory
  the complete archive and source provenance, and retain its license. Preserve
  old archives and patches; never edit source-owned lockfiles in old captures.
- [ ] **Step 2: Replay or port each patch in its established order in a staging tree.**
  Create it under the implementation worktree's private Git output, outside
  `vendor/jsonschema-macros-core/` and every active Cargo path patch. Do not
  replace that active 0.62.0 tree or change its package version in Task 3.
  Use the
  type-check, regex-initialization and explicit-cache contracts in
  `vendor/README.md`. Keep ordinary structured `quote`/`syn` generation,
  boolean-only explicit-cache ABI, no retry after cached constructor failure,
  original-pattern construction/limits and context-owned reference/memo state.
  Write the three `jsonschema-macros-core-0.66.1-*.patch` files with the existing
  suffixes. Do not drop a patch unless unpatched upstream passes the owning
  semantic/lifecycle controls and equivalent ownership is established.
- [ ] **Step 3: Obtain the compiler-packet decision and prepare reader changes.**
  Review the authenticated new source, rebased patch/options and affected
  premise/call/layout correspondence from Steps 1–2. Complete the prerequisite
  protocol, planning re-review and explicit maintainer decision **before**
  changing live compiler identity or qualifying that candidate. A prepared
  patch rebase is not an approved new premise. If Step 2 would change a
  technical compiler/patch/options contract, return that proposal to planning
  before adopting it. Prepare the reader/fixture changes as a separate
  staged diff; leave their live identities unchanged until the coupled switch
  in Task 4 Step 1. The exact owner files are in the ownership table. Retain tests rejecting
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
  any newly discovered upstream incompatibility as a staged test change.
  Task 3 prepares artifacts and changes only; do not claim a target-source
  RED or GREEN here. Task 4 Step 1 atomically switches the rebased tree,
  requirements and approved readers, Step 2 resolves the graph, Step 3
  completes cutoff holds and inspection, and Step 3a first observes the new
  regression against that reviewed target before its
  compatibility repair. A Cargo unused-patch/locked-resolution error is setup
  failure, never an intended assertion RED. The whole compiler scripts in
  Task 6 remain the green gate.

## Task 4: Switch declarations, resolve the graph and adapt direct consumers

- [ ] **Step 1: Make the following coordinated root requirement changes.**
  Preserve surrounding metadata, default-feature choices and explicit features.
  Leave already-suitable broad ranges unchanged; they update in the lockfile.
  In this same uncommitted switch, replace the active
  `vendor/jsonschema-macros-core/` tree with Task 3's reviewed staged 0.66.1
  tree and apply its approved active reader/fixture changes. Keep the authentic
  archive and three rebased patches in their versioned final paths. The path
  patch package version and `=0.66.1` requirement move together; do not run
  `--locked` checks between the tree switch and Step 2's resolution.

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
  1.100.1. Use Python 3.11 or later (`tomllib` is required). Load the
  immutable base saved in Task 1 Step 1 in this same block; refuse missing,
  malformed or non-commit identities and an empty delta. Run through `prf_run`:

```sh
set -euo pipefail
workspace_root="$(git rev-parse --show-toplevel)"
upgrade_tmp="$(git rev-parse --path-format=absolute --git-path upgrade-run)"
mkdir -p "$upgrade_tmp"
implementation_base="$(cat "$upgrade_tmp/implementation-base")"
: "${implementation_base:?missing frozen implementation base}"
printf '%s\n' "$implementation_base" | grep -Eq '^[0-9a-f]{40}$'
[ "${#implementation_base}" -eq 40 ]
implementation_base="$(git rev-parse --verify "$implementation_base^{commit}")"
git merge-base --is-ancestor "$implementation_base" HEAD
git fetch --no-tags origin main
merged_main="$(git merge-base --all HEAD origin/main)"
printf '%s\n' "$merged_main" | grep -Eq '^[0-9a-f]{40}$'
[ "${#merged_main}" -eq 40 ]
git merge-base --is-ancestor "$merged_main" HEAD
cutoff='2026-12-17T22:02:37.332925+00:00'
git show "$implementation_base:Cargo.lock" > "$upgrade_tmp/baseline.lock"
git show "$merged_main:Cargo.lock" > "$upgrade_tmp/merged-main.lock"
python3 -I - "$upgrade_tmp/baseline.lock" "$workspace_root/Cargo.lock" "$cutoff" \
  "$upgrade_tmp/merged-main.lock" "$merged_main" "$upgrade_tmp/main-inherited.json" \
  "$upgrade_tmp/registry-status.json" <<'PY'
import json, sys, time, tomllib, urllib.request
from datetime import datetime
baseline, current, cutoff, main_lock, main_sha, receipt, registry_receipt = sys.argv[1:]
cutoff = datetime.fromisoformat(cutoff)
def registry_entries(path):
    with open(path, 'rb') as lock:
        return {(p['name'], p['version'], p['source'], p.get('checksum', ''))
                for p in tomllib.load(lock)['package']
                if p.get('source', '').startswith('registry+')}
current_entries = registry_entries(current)
delta = current_entries - registry_entries(baseline)
if not delta:
    sys.exit('refusing empty registry delta against the frozen implementation base')
inherited = delta & registry_entries(main_lock)
owned = delta - inherited
if not owned:
    sys.exit('refusing a delta with no upgrade-owned registry entries')
errors, main_rows, registry_rows = [], [], []
for entry in sorted(current_entries):
    name, version, source, checksum = entry
    if source != 'registry+https://github.com/rust-lang/crates.io-index':
        sys.exit(f'unsupported registry source for {name} {version}')
    request = urllib.request.Request(f'https://crates.io/api/v1/crates/{name}/{version}',
                                     headers={'User-Agent': 'auctioneer-cutoff-check'})
    with urllib.request.urlopen(request, timeout=30) as response:
        meta = json.load(response)['version']
    after_cutoff = datetime.fromisoformat(meta['created_at']) > cutoff
    registry_rows.append(dict(name=name, version=version, source=source,
                              checksum=checksum, created_at=meta['created_at'],
                              yanked=meta['yanked'], in_delta=entry in delta,
                              main_inherited=entry in inherited))
    if entry in inherited:
        main_rows.append(dict(name=name, version=version, source=source,
                              checksum=checksum, created_at=meta['created_at'],
                              after_cutoff=after_cutoff, yanked=meta['yanked']))
        if after_cutoff:
            print(f'main-inherited post-cutoff: {name} {version} ({main_sha})')
    if meta['yanked'] or (entry in owned and after_cutoff):
        errors.append(f'{name} {version}: main_inherited={entry in inherited}, '
                      f'published={meta["created_at"]}, yanked={meta["yanked"]}, '
                      f'in_delta={entry in delta}')
    time.sleep(1)
with open(receipt, 'w') as output:
    json.dump(dict(merged_main=main_sha, inherited=main_rows), output, indent=2)
with open(registry_receipt, 'w') as output:
    json.dump(dict(merged_main=main_sha, registry=registry_rows), output, indent=2)
print(f'{len(owned)} upgrade-owned registry entries checked; {len(inherited)} main-inherited entries recorded')
print(f'{len(current_entries)} current registry entries checked for yanked status')
print('\n'.join(errors) if errors else 'no upgrade-owned post-cutoff entries or yanked current registry entries')
sys.exit(1 if errors else 0)
PY
```
  Expected: `no upgrade-owned post-cutoff entries or yanked current registry entries`
  and exit 0. Query every registry entry in the current lock for yanked
  status, including unchanged entries; apply the publication cutoff only to
  the upgrade-owned delta. `registry-status.json` records all current entries
  and whether each belongs to the delta/inherited subset. A formerly safe
  unchanged entry that is now yanked refuses too. Record its owning upstream
  edge and exact blocker; resolve it or obtain the required explicit reviewed
  decision rather than silently exempting unchanged entries.
  The fetched main reference must have enough history for one unambiguous
  merge base; missing objects or multiple merge bases block the check.
  `merged_main` is the latest common main ancestor already in HEAD, not an
  unmerged moving tip. Match complete name/version/source/checksum identities.
  Record inherited entries and their main SHA/publication/yanked status from
  `main-inherited.json` in the verification record, including post-cutoff ones.
  They are inherited reviewed main choices, not upgrade-owned late selections;
  do not downgrade them to satisfy this cutoff. This particular upgrade must
  own registry changes, so an all-inherited delta refuses with
  `refusing a delta with no upgrade-owned registry entries`. It indicates a
  check before resolution or against an incorrect base, not successful upgrade
  verification. The length guard explicitly refuses multiple merge-base lines
  before invoking ancestry checks.

  For an upgrade-owned post-cutoff entry, use
  `cargo update -p <name>@<version> --precise <release>` with the newest earlier
  non-yanked release and repeat. List held releases. Yanked entries, including
  inherited ones, remain blockers needing their separate safe disposition;
  main inheritance waives neither source, type, feature nor resource gates.
  Adopting a held upgrade-owned release or moving the cutoff returns to review.

  Confirm the maintenance `reqwest` selection in every build root that unifies
  with the SDK transport. The SDK transport selects no backend, so this check
  is its only guard:

```sh
upgrade_tmp="$(git rev-parse --path-format=absolute --git-path upgrade-run)"
mkdir -p "$upgrade_tmp"
set -euo pipefail
workspace_root="$(git rev-parse --show-toplevel)"
tls_status=0
check_reqwest_root() {
  local expected actual
  expected="$(printf '%s' "$1" | tr ' ' '\n' | LC_ALL=C sort -u)"
  shift
  cargo tree --locked "$@" -e features -i reqwest > "$upgrade_tmp/reqwest-features.txt" || tls_status=1
  actual="$(sed -n 's/.*reqwest feature "\([^"]*\)".*/\1/p' "$upgrade_tmp/reqwest-features.txt" | LC_ALL=C sort -u)"
  printf '%s: %s\n' "$*" "$actual"
  if [ "$actual" != "$expected" ]; then tls_status=1; fi
}
reqwest_cli_features='__rustls __rustls-aws-lc-rs __tls blocking gzip json rustls'
reqwest_axum_features='__rustls __rustls-aws-lc-rs __tls blocking json rustls'
check_reqwest_root "$reqwest_cli_features" -p auctioneer-cli --no-default-features
check_reqwest_root "$reqwest_cli_features" -p auctioneer-cli
check_reqwest_root "$reqwest_axum_features" -p auctioneer-adapter-axum
check_reqwest_root "$reqwest_cli_features" --workspace
if grep -E '^name = "(native-tls|openssl|openssl-sys|hyper-tls|tokio-native-tls)"$' "$workspace_root/Cargo.lock"; then
  tls_status=1
else
  tls_lock_status=$?
  if [ "$tls_lock_status" -ne 1 ]; then tls_status=1; fi
fi
test "$tls_status" -eq 0
```

  Expected: exit 0. Both CLI roots and the workspace root list exactly
  `blocking`, `gzip`, `json` and `rustls`, plus reqwest's internal `__rustls`,
  `__rustls-aws-lc-rs` and `__tls`. The Axum root lists the SDK's `blocking`,
  `json` and `rustls` plus the same three internal features. Any extra or
  missing feature (including `query`, `cookies` or `stream`), or an
  OpenSSL-stack package in the lock, makes the block exit 1.
- [ ] **Step 3a: Observe the prepared compiler regression on the target graph.**
  After Step 3 has completed all --precise cutoff holds and graph inspection,
  run any new owner-local regression prepared in Task 3 Step 5, using its
  discovered test command with `--locked`. Record a nonzero dispatched test
  count and the intended assertion failure, then make the minimal reviewed
  compatibility repair and rerun it GREEN. Confirm the path patch is used;
  setup/compilation/unused-patch failures do not count as the intended RED.
  If a later hold or resolution changes that compiler dependency closure,
  repeat this regression's observed RED/repair/GREEN on the held target;
  an earlier graph's result does not qualify the new one.
  Do not pre-apply that regression's repair in the staged diff. Existing
  patch replay and compiler/source contracts remain Task 6's complete gate.

- [ ] **Step 4: Adapt actual direct API consumers.** Maintenance reqwest
  selects rustls explicitly with `ClientBuilder::tls_backend_rustls()`, so a
  later feature union cannot move it, and keeps TLS verification, redirects,
  timeouts and bounded reads.

  Replace `http_date_epoch_secs`'s `chrono::DateTime::parse_from_rfc2822` with
  `time::OffsetDateTime::parse(raw, &Rfc2822)` and its `unix_timestamp()`.
  Then run the Task 2 Step 6 tests unchanged and observe every differing
  case fail before adding compatibility handling. Refuse a contradicting
  local weekday, trailing whitespace (including a tab or a space after a
  comment), whitespace after the seconds colon, numeric offsets of 24 hours
  or more, and comments between date tokens; never compare the weekday after UTC
  conversion. Preserve the enumerated old acceptances that `Rfc2822` alone
  rejects: RFC-2822 three-digit-year interpretation, pre-1900 dates,
  second 60 mapped to the existing Unix second 59, UT/military zones with
  their trailing comment grammar, and years of five or more
  digits including a leading-zero year. Preserve those i64 results without
  enabling `time/large-dates` anywhere.

  Preserve chrono's zero-or-more trailing-comment grammar after **every
  accepted zone**, including GMT, US names, numeric offsets, case-insensitive
  UT and single ASCII letters A–I/K–Z. time's recursive comment parser
  rejects depth 32; retain the original acceptance at depths 31, 32, 33
  and above with an iterative owner-local suffix scan before time parsing.
  Scan once with a checked depth counter and an escaped-next-byte state:
  unescaped '(' increments depth, ')' closes a positive depth, and a
  backslash quotes exactly the following byte without changing depth,
  **only inside a comment**. Outside a comment, '(' is admitted immediately
  or after space/tab; a backslash, ')' or any other non-comment byte refuses.
  Between complete comments, allow leading space/tab only when another
  comment follows. Empty or adjacent comments, nesting and escapes retain
  their old meaning; unclosed comments, dangling escapes, extra closing
  parentheses and trailing whitespace refuse. Keep constant auxiliary
  storage and avoid recursion or a new nesting ceiling.

  Identify the trailing zone/comment boundary from the parsed time tokens,
  allowing optional seconds and the already admitted colon spacing. Validate
  the whole suffix before passing the date/zone prefix, normalized as below,
  through time; time receives no trailing comments and supplies no depth restriction.
  Preserve existing header-value ASCII admission. Normalize only recognized
  zero-offset UT/military zone tokens to GMT; J/j and comments between date
  tokens still refuse. Task 2's representative rows supplement this grammar
  rule and pass unchanged on the original parser.

  Normalize the original RFC year form first: two digits 00–49 select
  2000–2049 and 50–99 select 1950–1999, before local-weekday validation.
  Preserve the original three-digit interpretation; four-digit
  `0126` means year 126. Then map full year Y to
  `mapped = 2000 + Y.rem_euclid(400)`. Validate the mapped calendar date with
  time, but **explicitly** compare any supplied weekday with that local date
  and check the parsed numeric offset is strictly below 24 hours before
  conversion. time's Rfc2822 alone discards the weekday and accepts `+2400`/
  `+2500`, so it is not those checks' oracle. Normalize the retained second-60
  acceptances to second 59 before parsing, including numeric-offset cases.
  Add `((Y - mapped) / 400) * 146097 * 86400` seconds to the mapped UTC
  result using checked integer operations; 400 Gregorian years contain
  146097 days, a multiple of seven. Bind both the original local-date range
  and the final reconstructed UTC instant to chrono's supported interval
  (`MIN_YEAR = -262143` through `MAX_YEAR = 262142`). In particular the
  largest UTC epoch is `8210266876799`: the local `31 Dec 262142 23:30:00 -0100`
  maps to a representable time year but its reconstructed UTC result exceeds
  that bound and must refuse. Do not limit the UTC year to nonnegative values:
  the enumerated year-0000/+0100 input crosses into year -1 and still accepts.
  Reject invalid dates, weekday mismatch, range and arithmetic overflow;
  never normalize an invalid February 29 into March. The helper returns i64,
  so it needs no extended-range time value.

  Keep the existing time features, Date range, catalogue parsing and timestamp
  overflow boundaries unchanged across all roots. The Task 2 extended-year/
  leap/weekday and freshness controls are mandatory. A wide Expires parse
  remains refused by the normal-range lifetime calculation; do not clamp or
  widen that consumer to obtain success. Keep the lexical compatibility helper
  in the existing GVL
  owner, backed by the original parser's characterized results; do not add a
  parser dependency or relax refusal cases. Rerun until every row and adjacent
  malformed control passes. This is an enumerated compatibility contract, not
  an assertion that the RFC parsers have identical grammars. Any additional
  discovered divergence needs a concrete compatibility decision and review
  before implementation acceptance. Delete the `chrono`
  import and declarations, and confirm that `chrono` left the CLI's builds
  while `worker` still holds it:

```sh
upgrade_tmp="$(git rev-parse --path-format=absolute --git-path upgrade-run)"
mkdir -p "$upgrade_tmp"
set -euo pipefail
cargo tree --locked -p auctioneer-cli -e normal,build --prefix none > "$upgrade_tmp/cli-tree.txt"
cargo tree --locked -p auctioneer-cli --no-default-features -e normal,build --prefix none >> "$upgrade_tmp/cli-tree.txt"
cargo tree --locked --workspace --target all -e normal,build -i chrono --depth 1
if grep '^chrono ' "$upgrade_tmp/cli-tree.txt"; then
  exit 1
else
  chrono_status=$?
  test "$chrono_status" -eq 1
fi
cargo tree --locked --workspace --target all -e features -i time > "$upgrade_tmp/time-features.txt"
if grep -Fq 'time feature "large-dates"' "$upgrade_tmp/time-features.txt"; then
  exit 1
else
  time_feature_status=$?
  test "$time_feature_status" -eq 1
fi
```

  Expected: every `cargo tree` exits 0. Manually inspect and record the
  inverted tree: only `worker v0.9.0` may be a direct parent of `chrono`;
  the block prints that tree but does not automatically compare it.
  Both absence guards exit 0, and no selected
  root enables `time/large-dates`. A feature-tree failure or grep read error
  refuses rather than claiming a clean absence.

  Brotli preserves the archive's decoded-byte/growth gates. Object/gimli/wasm
  tools continue reading actual artifacts and target facts.
  Serde/TOML/cookie/crypto updates preserve independent
  wire/error/permission/MAC expectations. Keep tests beside existing owners;
  use existing synthetic infrastructure.
- [ ] **Step 5: Handle compiler diagnostic fixtures as reviewed contracts.**
  The owning UI fixtures are `crates/auctioneer-macros/tests/conformance/fail/*.stderr`
  (21 files at the recorded base); the existing CI owner runs
  `cargo test --locked -p auctioneer-macros --all-targets`. Do not bulk-run
  snapshot overwrite modes. Preserve original upstream and frozen captures. If a current compiler diagnostic control needs a versioned
  expectation, prove its original refusal/semantic invariant remains, propose
  the exact versioned owner and obtain the required design review before
  changing that contract. Do not recapture old evidence to get green.
- [ ] **Step 6: Expose and migrate resolved dependency premises.**
  With the Task 2 Rust/std gates already migrated, run:

```sh
cargo test --locked -p auctioneer-provider --features insecure-bidders --test schema_source_conformance actual_sources_are_consumed_inside_the_bound_window
cargo test --locked -p auctioneer-provider --features insecure-bidders --test schema_source_conformance current_source_covers_every_discovered_owner
```

  **Stage C1, independent handoff oracle:** after earlier descriptor/source
  gates are admitted under their decisions, the handoff test first fails in
  `handoff/source/mod.rs::assert_registry_projection`. That separate
  reviewed-literal oracle checks versions/checksums before the assertion on
  `registry_acceptance`, although the validator's result has already been
  captured. Its panic is not an observed `validate_dependencies` refusal.

  Audit the actual resolved dependency packet and obtain its explicit
  maintainer decision before changing either oracle or validator. The packet
  includes the N1 technical change and prerequisite planning re-review
  described above; #47's old approval is insufficient. Re-establish
  `assert_registry_projection` first with independently sourced expected
  identities/checksums/features; keep its coverage, source and lock-witness
  assertions. Leave `validate_dependencies`'s old reviewed values in place,
  rerun the handoff test, and observe the now-reachable captured dependency
  refusal at the `registry_acceptance` assertion. Then migrate that validator
  under the same approved packet, retaining its independent mutants.

  **Stage C2, live helper projection before helper validator:** the target
  `jsonschema-value` 0.66.1 has no `num-cmp` dependency. Regardless of whether
  another root retains that package in the lock, the old required edge
  `jsonschema-value → num-cmp` is gone. The report calls
  `regex_dependencies.rs::helper_runtime_registry` first and maps its refusal
  to `RegistryBinding`, before constructing `PremiseData`. Run the named
  `current_source_covers_every_discovered_owner` test and record this
  projection RED; it is not a helper-validator RED.

  Under the dependency packet's **planning re-review and new maintainer
  decision**, migrate only the live projection's independently reviewed
  package list and exact edges first, leaving the helper validator's old
  seven-package expectation untouched. Audit each retained/new identity and
  the new in-crate comparison implementation; do not mechanically subtract a
  package or treat changed code as the old N1 basis. Rerun the same report
  test. Only after the projection and `validate_dependencies` accept can
  `premises::validate` reach `validate_helper_runtime_dependencies` and expose
  its separate refusal. Record that second RED, then migrate its count and
  rows under the same reviewed packet, preserving independently varied
  missing/extra/edge/identity/checksum/feature controls. Do not claim the
  projection failure as the validator's refusal.
  If another changed identity masks a target, audit/decide/repair only that
  earlier gate before repeating; never bypass it to manufacture reachability.
  Compiler identity changes must already have passed Task 3's compiler gate.

  Keep independent expectations, numerical/completeness gates, all source/
  checksum/feature mutants, and frozen captures. The dependency packet and
  each changed oracle are approved before the GREEN checkpoint and commit;
  Task 6 is reconciliation, not retrospective approval.
- [ ] **Step 7: Run the source green checkpoint.**

```sh
cargo test --locked -p auctioneer-core --test codec_pins
cargo clippy --locked -p auctioneer-core --test codec_pins -- -D warnings
cargo test --locked -p auctioneer-config --features build-support --lib --test root_shape
cargo test --locked -p auctioneer-gvl-schema --all-targets
```

  Expected: nonzero owning test counts, correct tuple/source and no weakened
  assertions. Repeat all three staged owning checks:

```sh
cargo test --locked -p auctioneer-provider --test schema_source_conformance native_layout_candidates_bind_the_helper_census_without_allocating_queries
cargo test --locked -p auctioneer-provider --features insecure-bidders --test schema_source_conformance actual_sources_are_consumed_inside_the_bound_window
cargo test --locked -p auctioneer-provider --features insecure-bidders --test schema_source_conformance current_source_covers_every_discovered_owner
```

  Expected: nonzero owning cases pass after their specific observed refusals
  and reviewed repairs, with every original identity/checksum/feature mutant
  still refusing. The recapture release must remain distinct. Before the
  commit also run the whole affected modules in both feature lanes, including
  their admitted-release fixtures, not just three selected callers:

```sh
cargo test --locked -p auctioneer-provider --test schema_source_conformance schema_residency::program_construction::
cargo test --locked -p auctioneer-provider --features insecure-bidders --test schema_source_conformance schema_residency::program_construction::
cargo test --locked -p auctioneer-provider --test schema_source_conformance schema_validation::operations::premises::
cargo test --locked -p auctioneer-provider --features insecure-bidders --test schema_source_conformance schema_validation::operations::premises::
```

  Expected: every filter dispatches nonzero module cases and passes; the
  program-construction bad-source cases still reach their own refusal, and
  premises tests retain the new release neighbours and old-release negative.
  These focused owners precede the commit; the later full CI matrix remains
  mandatory and does not supply a missing pre-commit module result.
  Commit the coupled source/manifest/lock/compiler changes only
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
set -euo pipefail
export RUNNER_TEMP="$(git rev-parse --path-format=absolute --git-path upgrade-run/compiler-checks)"
mkdir -p "$RUNNER_TEMP"
bash .github/workflows/scripts/test/verify-schema-compiler-conformance.sh all
bash .github/workflows/scripts/test/verify-config-build-failures.sh
bash .github/workflows/scripts/test/execute-catalog-publication.sh
bash .github/workflows/scripts/test/verify-schema-core-secure.sh
bash .github/workflows/scripts/test/verify-schema-metadata-secure.sh
bash .github/workflows/scripts/test/verify-schema-core-development.sh
bash .github/workflows/scripts/test/verify-schema-metadata-development.sh
cargo test --locked -p auctioneer-provider --test test_isolation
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
set -euo pipefail
export RUNNER_TEMP="$(git rev-parse --path-format=absolute --git-path upgrade-run/resource-checks)"
mkdir -p "$RUNNER_TEMP"
cargo run --locked -p auctioneer-cli -- bidders resources --check --all-adapters --capture-audit > "$RUNNER_TEMP/resource-audit.toml"
cargo run --locked -p auctioneer-cli -- bidders resources --check --all-adapters --audit "$RUNNER_TEMP/resource-audit.toml" > "$RUNNER_TEMP/resource-audit.md"
bash .github/workflows/scripts/test/reconcile-resource-fit.sh
cargo test --locked -p auctioneer-cli --test resource_boot_parity
```

  Preserve exact source matching and the current proof/resource categories.
  The `jsonschema-value` comparison rewrite and removed `num-cmp` edge are
  a technical N1 premise/coverage change; their fresh planning review and
  maintainer decision precede Task 4 Step 6. Unchanged coefficients do not
  make the new source applicable without that packet. Record newly
  invalidated evidence or blocked fit; never raise bounds, lower workloads,
  replace the shared equation or mark an open target proof complete. Changes
  are governed by merged #268/#47's [reviewed premise contract](../specs/2026-11-22-schema-validation-resources-design.md).
  The prerequisite audits/decisions were completed at their staged gates in
  Task 2 Step 7 (Rust/std) and Task 4 Step 6 (resolved dependencies), before
  the Task 4 Step 7 GREEN/commit. Reconciliation does not retroactively approve
  those migrations. Run the complete metadata-development/compiler owners on
  the coherent candidate; preserve all final completeness and refusal gates.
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
  disposable extraction of the implementation head, outside the working tree.
  This deliberately bypasses the documented IAB reuse/cache-period rules for
  the current GVL and GCL as a **one-off verification exception**, limited to
  exactly these two runs (one native, one Linux). It is not a normal refresh
  procedure or authorization for repeated forced fetches. If either run fails,
  record it and obtain a further decision before any additional forced retry:

```sh
set -euo pipefail
refresh_parent="$(git rev-parse --path-format=absolute --git-path refresh-runs)"
refresh_head="$(git rev-parse --verify 'HEAD^{commit}')"
mkdir -p "$refresh_parent"
rust_toolchain="$(awk '$1 == "rust" { print $2 }' .tool-versions)"
git ls-tree -r --name-only "$refresh_head" -- \
  crates/auctioneer-config-data/data/gvl_archive/spec2 \
  crates/auctioneer-config-data/data/gvl_archive/spec3 > "$refresh_parent/archive-paths.txt"
for refresh_host in native linux; do
  if [ "$refresh_host" = linux ] && ! command -v docker >/dev/null; then
    echo 'Linux forced refresh: not run (Docker unavailable)'
    continue
  fi
  refresh_tmp="$(mktemp -d "$refresh_parent/$refresh_host.XXXXXX")"
  git archive "$refresh_head" | tar -x -C "$refresh_tmp"
  rm -- "$refresh_tmp/crates/auctioneer-config-data/data/gvl_archive/manifest.json"
  if [ "$refresh_host" = native ]; then
    (cd "$refresh_tmp" && CARGO_TARGET_DIR="$refresh_parent/native-target" \
      cargo run --locked -p auctioneer-cli --no-default-features -- gvl refresh)
  else
    docker run --rm -v "$refresh_tmp:/src" -w /src -e CARGO_TARGET_DIR=/tmp/target \
      "rust:$rust_toolchain" \
      cargo run --locked -p auctioneer-cli --no-default-features -- gvl refresh
  fi
  retained=0
  dropped=0
  while IFS= read -r archive_path; do
    if [ -f "$refresh_tmp/$archive_path" ]; then
      git show "$refresh_head:$archive_path" > "$refresh_parent/baseline-archive.json"
      cmp "$refresh_parent/baseline-archive.json" "$refresh_tmp/$archive_path"
      retained=$((retained + 1))
    else
      printf 'Dropped from retention (%s): %s\n' "$refresh_host" "$archive_path"
      dropped=$((dropped + 1))
    fi
  done < "$refresh_parent/archive-paths.txt"
  printf '%s: %s retained archives compared; %s dropped\n' "$refresh_host" "$retained" "$dropped"
done
```

  This is one self-contained block: both OS paths start from fresh extractions
  of the same captured head, and every removal targets an absolute path inside
  its own extraction. No earlier shell's variables or `cd` are required.
  Without a live manifest the tool disables reuse and fetches everything.
  Expected for each executed path: exit 0, and `fetching` lines for
  `https://vendor-list.consensu.org/v3/vendor-list.json`, the `/v2/` list, the
  `/v3/archives/` versions and `https://cmplist.consensu.org/v2/cmp-list.json`.
  Record the host OS. Linux uses the system CA bundle through
  `rustls-native-certs` rather than macOS Security.framework.

  Every versioned archive retained after refresh is compared by `cmp` with
  `git show <captured-head>:<path>`; a changed retained archive fails the block.
  Dropped versions are reported separately because they may leave the retention
  window; they are not byte-comparison evidence. Record both counts; zero
  overlap proves no immutable-byte comparison. GCL and the manifest are live
  outputs and are excluded from that immutable-version comparison.
  Without Docker, record the Linux host pair as not run, which remains an
  unmet implementation verification requirement. Never commit extracted data.
  Keep owned outputs long enough to record results, then clean only those
  task-owned extractions under ownership rules; retain incremental caches.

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
  back at the cutoff in Task 4 Step 3 separately from inherited main selections.
  Freeze the immutable publication commit after the final main merge and
  all adaptations. Before generating head-bound receipts, run this
  self-contained input guard from the implementation worktree:

```sh
set -euo pipefail
workspace_root="$(git rev-parse --show-toplevel)"
cd "$workspace_root"
upgrade_tmp="$(git rev-parse --path-format=absolute --git-path upgrade-run)"
mkdir -p "$upgrade_tmp"
publication_head="$(git rev-parse --verify 'HEAD^{commit}')"
input_status="$(git status --porcelain --untracked-files=all -- \
  Cargo.lock .tool-versions ':(glob)**/Cargo.toml' .cargo)"
test -z "$input_status"
printf '%s\n' "$publication_head" > "$upgrade_tmp/publication-head"
printf 'publication inputs match HEAD %s\n' "$publication_head"
```

  Expected: exit 0 and the exact full publication head. Staged, unstaged or
  untracked matching manifests, lock/tool selection and Cargo configuration
  refuse; unrelated output files do not change this input guard's scope.
  A git-status failure refuses before the emptiness test. On that exact head
  rerun, in order, the complete Task 4
  Step 3 cutoff block and TLS block, Task 4 Step 4 chrono/time guard block,
  and Task 1 Step 1's self-contained tag block (not the no-clobber initializer).
  Keep the original implementation-base record unchanged. This reruns the
  live yanked status for **every current registry entry**, the
  upgrade-owned-delta cutoff partition, all four reqwest roots and OpenSSL lock
  exclusion, both CLI chrono absences and the time feature exclusion. Manually
  inspect the freshly printed inverted chrono parent tree as required there.
  Record these fresh commands/exits/results and the cutoff block's newly
  captured `merged_main`, `main-inherited.json` and full
  `registry-status.json` receipts for this head; Task 4's earlier receipts
  are not final evidence. After all four blocks, independently recheck the
  saved head and input cleanliness before publishing those receipts:

```sh
set -euo pipefail
workspace_root="$(git rev-parse --show-toplevel)"
cd "$workspace_root"
upgrade_tmp="$(git rev-parse --path-format=absolute --git-path upgrade-run)"
publication_head="$(cat "$upgrade_tmp/publication-head")"
test "$(git rev-parse --verify 'HEAD^{commit}')" = "$publication_head"
input_status="$(git status --porcelain --untracked-files=all -- \
  Cargo.lock .tool-versions ':(glob)**/Cargo.toml' .cargo)"
test -z "$input_status"
printf 'publication head and inputs unchanged: %s\n' "$publication_head"
```

  Expected: exit 0 with that same full head. Any intervening head or input
  change invalidates the receipt set. Store the head-bound receipt
  in the PR/CI evidence rather than creating a commit solely to record its
  own SHA. Any subsequent commit or main merge invalidates this checkpoint:
  rerun all four blocks, the applicable CI and review at the changed head.
  Include the final immutable merged-main SHA and inherited post-cutoff
  receipt in the verification record. Any additional retained latest-stable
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
  merge SHA. Under the user's approved `Refs #284` exception, keep #284
  open while reading back the required post-merge results; merge alone does
  not close or complete the issue. Never close epic #12 merely because this
  child completes. Read back the first
  `refresh-gvl` run on main, either the next scheduled run or a dispatch on
  main with the user's approval: it succeeds, and record which hosts its log
  shows it fetched from. Record the merged archive's GCL expiry and read back
  the first run at or after it, which must fetch `cmplist.consensu.org` and
  succeed. Also read back the first scheduled drift run, which may fail only
  on the known source-digest message, never on build or timeout. Post the
  results on #284. Only after the refresh readbacks pass, the drift
  readback meets its existing criterion and the remaining acceptance scope
  is verified, post a `CREATOR: ` closure record naming the default-branch
  merge SHA and those results, close #284 as completed, and read back its
  closed state. Use a structured body/file for the closure record. The
  cycle is incomplete until those requirements are met.

  Report a failure to the user at once as a regression and keep #284 open,
  because the build gate turns red at that expiry. If another actor already
  closed it, reopening still requires the user's explicit approval and a
  stated rationale under `.github/PROJECT.md`; do not silently move its state
  backward. Clean only this phase's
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
