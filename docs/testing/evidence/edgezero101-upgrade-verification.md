# EdgeZero dependency upgrade verification

Current status: **Task 2 Rust-only checkpoint complete; upgrade incomplete.**
See the [decision and completion receipts](#ruststd-decision-and-task-2-completion).
Code/tool/test/citation changes remain uncommitted pending the coherent Task 4
checkpoint. The pre-gate narrative below is historical evidence frozen in X;
the later approved Rust-only migration is recorded separately at the end.

## Historical pre-gate receipt set

Date: 2026-12-20. **PRE-GATE BLOCKED / READY FOR PACKET REVIEW.**
Task 2 is incomplete; no coherent-upgrade GREEN or coherent code commit is claimed.

This checkpoint implements only the independently authorized pre-gate portion
of [Task 2](../../superpowers/plans/2026-12-17-edgezero101-dependency-upgrade.md#task-2-move-the-toolchain-and-make-the-source-controls-fail-first).
The [proposed Rust/std premise packet](edgezero101-rust-std-premise-packet.md)
needs planning re-review and a new explicit maintainer decision before any
gate/citation repair. The [SDK source audit](edgezero101-source-audit.md) and
[candidate census](edgezero101-registry-candidates.tsv) remain separate inputs.

## Executed source and ownership boundary

The tests below executed at historical HEAD
22fd07597e464256fa0108d31a92a13d2c40dcba plus the uncommitted tool/test
inputs recorded in upgrade-run/task2-tested-inputs.json. Those three reviewed
inputs remain unchanged and uncommitted; a later documentation-only freeze
does not make its commit a tested code head. The immutable implementation base remains
b98824b3914cd487ca18f6354ae17091265e2388. Merged plan is
00aba717d9c5ebfce29aad88dcc75ddb39d4302c; the recorded stack-parent head and
initial-main records were not rewritten.

Every setup/mutation/validation command ran through the serialized Creator
prf_run wrapper, from the main root into the owned dependency-upgrade
worktree. Cargo jobs used the owned private upgrade-run/task2-target directory
with normal incremental caching. No other worktree or user configuration was
edited. During the execution checkpoint, no commit, remote write, PR/review
submission, deployment, live store mutation or real upstream forced refresh ran.

The proposed premise packet and this evidence are the documentary review
unit. A separate local documentation-only commit freezes exactly these two
Markdown files; its full commit SHA and packet path identify the proposed
immutable documentary X in the review handoff. That freeze supplies neither
maintainer approval nor a coherent code commit, tested artifact or publication
head. No approval identity is added to executable data.

Only .tool-versions' Rust entry, codec_pins.rs, inline GVL characterization
tests and these two evidence documents changed. Root/crate manifests,
Cargo.lock, production chrono parser/freshness/state logic, vendor source,
live Rust/std gates/current source citations and SDK locator/profile remain
unchanged. The later Fastly layout blocker is retained, not repaired.

## Exact focused receipts

Private logs reside in this worktree's Git directory under upgrade-run.
Each task2-run.sh receipt prints the actual command, output and final exit.
These observations belong to the uncommitted source checkpoint, not parent
hosted CI or a publication head.

| Actual command or exact named block | Exit / actual dispatch and result | Private receipt |
| --- | --- | --- |
| Existing-installation inspection: asdf current rust; command -v rustc; rustc --version; cargo --version; rustup toolchain list | 0; existing reviewed installation was selected after the central Rust edit | Tool output; subsequent complete identity receipt below |
| rustup component list --installed; rustup target list --installed; rustup component add --toolchain "$rust_toolchain" rust-src rustfmt clippy; rustup target add --toolchain "$rust_toolchain" wasm32-unknown-unknown wasm32-wasip1 wasm32-wasip2; plan's active rustc/cargo version loop; rustc -vV; cargo -vV; rustc --print sysroot | 0; rust-src acquired, rustfmt/clippy and three guest targets already installed; both active guards selected central stable target | task2-toolchain.log |
| cargo test --locked -p auctioneer-core --test codec_pins | 101, intended assertion RED: initial 17 dispatched, 14 passed, 3 failed | task2-codec-red.log |
| cargo test --locked -p auctioneer-cli --no-default-features --bin auctioneer-cli maintenance::gvl::tests::http_date_ | 0; 3 passed, 0 failed, 173 filtered; 67 fixed rows + 5 generated-depth rows = all 72 plan rows, plus 16 adjacent malformed rows | task2-http-date.log |
| cargo test --locked -p auctioneer-cli --no-default-features --bin auctioneer-cli maintenance::gvl::tests::freshness_ | 0; 4 passed, 0 failed, 172 filtered; four consumer cases | task2-freshness.log |
| cargo test --locked -p auctioneer-provider --test schema_source_conformance native_layout_candidates_bind_the_helper_census_without_allocating_queries (first attempt) | 101; 1 failed because offline child lacked foreign-types 0.3.2. This was a setup blocker, not intended release RED | task2-stage-a-layout.log |
| cargo fetch --locked | 0; acquired unchanged locked development prerequisites | task2-fetch.log |
| cargo test --locked -p auctioneer-provider --test schema_source_conformance native_layout_candidates_bind_the_helper_census_without_allocating_queries (same caller after prerequisites) | 101; 1 failed, 1185 filtered; actual native_layout_identity assertion at schema_source_conformance.rs:2975 rejects target release | task2-stage-a-layout-prerequisites.log |
| cargo test --locked -p auctioneer-provider --features insecure-bidders --test schema_source_conformance actual_sources_are_consumed_inside_the_bound_window | 101; 1 failed, 1185 filtered; descriptor first refusal, reported at schema_validation/handoff/source/mod.rs:1185 | task2-stage-a-handoff.log |
| cargo test --locked -p auctioneer-provider --features insecure-bidders --test schema_source_conformance current_source_covers_every_discovered_owner | 101; 1 failed, 1185 filtered; descriptor first refusal, reported at schema_validation/report/mod.rs:11252 | task2-stage-a-report.log |
| python3 <private-upgrade-run>/audit-rust-std.py | Initial exit 1 for a guessed moved I/O path, corrected to actual installed paths; complete retry exit 0, 40 citations/34 source files independently bound | task2-rust-source.log; task2-rust-source-complete.log |
| python3 <private-upgrade-run>/supplement-rust-std.py | 0; another 33 source/metadata files, 14 actual selected compiler/std input hashes, authenticated std-bundled hashbrown archive/source | task2-rust-source-supplement.log |
| cargo test --locked -p auctioneer-core --test codec_pins (final test source with separate legacy-revision control) | 101; final 18 dispatched, 15 passed, 3 intended assertion failures, 0 ignored/filtered | task2-codec-red-final.log |

The final codec RED rejects the old allocator/decoder tuple, old SDK source
and old selected miniz inflater edge. All SDK synthetic controls pass,
including accepted before-states, single-component source negatives,
missing/duplicate/mixed/renamed/malformed populations and the separately
retained older rejected revision. New normal decoder anchors come from the
audited SDK manifest and decoder source, not the old/current project lock.
PNG's distinct test-only inflater is retained: existing unique-tuple checks
are unchanged, while the new selected flate2-to-miniz edge is checked
separately rather than requiring all-lock inflater uniqueness.

Both descriptor callers fail with current source descriptor refused:
Construction("schema::staging::formats::HOSTNAME_PATTERN",
Source("Rust collection paths")). This originates in
schema_residency/program_construction.rs::require_selection at 359–360.
Neither failure demonstrates a later check_reviewed_rust_release,
RegistryBinding, helper dependency/checksum or check_current_build refusal.
No descriptor bypass or gate repair ran.

The unchanged original chrono parser accepted every required positive and
refused every required negative. Expected instants are independent fixed
numbers; none came from either parser. Generated rows use each literal prefix
with repeated opening/closing parentheses. The freshness cases prove ordinary
Expires=3600, exact normal-range checked-add overflow for wide Expires with
Date present and absent, and malformed present Date refusal despite max-age.
Parser-wide i64 acceptance remains separate from consumer overflow refusal.
Existing archive stage/swap guards and tests retain their bytes.

## Diagnostics retained, not waived

Compilation succeeded with warnings. This is not Clippy or complete compiler/
diagnostic compatibility acceptance.

Rust's atomic fetch_update deprecation appeared at six runtime sites:
admission.rs:66, auction_budget.rs:234, aux_gate.rs:55, aux_work.rs:274,
egress.rs:78 and static_egress.rs:80. The same deprecation appears in CLI
bidders/source.rs:258. These are explicit API-compatibility work for the
coherent source-GREEN phase, subject to actual source/recipe owners; no
blanket allow, cargo fix or unrelated refactoring was applied. No new API
was introduced just to reach the intended tests.

The maintenance-only bin lane also reports Cargo per-target unused-dependency
warnings for dev dependencies hex, serde, serde_json and sha2 at CLI
Cargo.toml:99–102. Those dependencies serve other test owners; they were not
removed to silence one target. Existing archive deleted-vendor build
diagnostics remain ordinary fixture-data warnings, not new assertion failures.
No Clippy restriction-policy exception or full workspace lint result is
claimed.

## Next decision and deferred checks

Planning re-review and a new explicit maintainer decision on the linked
source-bound Rust/std packet are mandatory before moving release gates,
admitted fixture literals or current citations. The packet audits changed
scalar retain, conditional SVE dispatch, Box clone, LazyLock, I/O and std
hashbrown alongside the remaining source/profile families. It preserves
unchanged numeric premises/ownership and conditional target incompleteness;
no inspected source result qualifies an artifact or proves a numeric premise.

Stage B/C, compiler rebase, dependency/lock switch, chrono migration, active
SDK profile/locator changes, new resource captures, provider packaging/runtime/
memory qualification, full Clippy/CI and upstream forced refreshes are not run
at this checkpoint. Parent hosted successes do not satisfy these owners.
The three tool/test implementation changes remain unstaged and uncommitted
until the plan's coherent coupled code GREEN/commit checkpoint. The separate
documentation-only freeze of the proposed packet/evidence does not satisfy
that deferred code checkpoint or approve the packet.


## Checkpoint validation receipts

Executed after the final test edits through the ownership wrapper:

- python3 <private-upgrade-run>/validate-task2-pre-gate.py: exit 0.
  Independent plan-table data matches all 72 fixed/generated date rows;
  original codec controls and single-component negatives are retained.
  Central manifests/lock, production chrono/freshness prefix and all four
  Rust gate owners match source HEAD; immutable base and local links pass.
  Actual changed-source/central-input hashes are saved in
  upgrade-run/task2-tested-inputs.json. Receipts: task2-pre-gate-validation.log and task2-pre-gate-validation-final2.log.
- rustfmt --edition 2024 --check crates/auctioneer-core/tests/codec_pins.rs
  crates/auctioneer-cli/src/maintenance/gvl/mod.rs: exit 0.
  Receipt: task2-format.log.
- git diff --check: exit 0. Receipts: task2-whitespace.log and task2-whitespace-final.log.

These focused checks do not run the later full source/compiler/provider/CI
acceptance matrix and do not turn intended REDs into a completed migration.

A supplementary receipt-parser check first failed on its overescaped result-line matcher (task2-pre-gate-validation-final.log); the matcher was corrected to the actual libtest format and rerun without changing product tests or expectations.

Final evidence-document whitespace/newline/local-link/anchor and exact five-file scope check passed (exit 0; task2-document-scope.log). The ownership-wrapped prf_unowned check also exited 0 with no unowned paths. No source input changed after the final focused test receipts.


## Rust/std decision and Task 2 completion

Date: 2026-12-20. The user explicitly approved the conditional Rust/std packet
X = 9566d698ea5b5dad1e5519b4ad6309153b454455 plus
docs/testing/evidence/edgezero101-rust-std-premise-packet.md, recorded in the
[maintainer decision](https://github.com/IABTechLab/auctioneer/issues/284#issuecomment-7893536278).
The frozen packet bytes/commit remain unchanged. This current evidence file
adds later execution receipts; its mutable later contents do not redefine X.
The [resource-contract supplement](../../superpowers/specs/2026-11-22-schema-validation-resources-design.md)
records that documentary (X, decision) pair and the approved scope.

Only the stop before reviewed Rust/std gate/citation repair was lifted.
Compiler and resolved-dependency/N1 decisions remain separate and unapproved;
no coefficient, cap, coverage, ownership or effective-profile relaxation was
made. Source/type/layout/backend gaps remain incomplete, actual artifact
facts remain Unavailable/TargetIncomplete, and qualification/fit/serving
remain false. No executable approval flag, review pin or source interpreter
was added. No push, PR/review submission, merge, deployment or issue closure
ran in this resumed work.

Execution HEAD remains X, with uncommitted source changes. Before editing,
all five saved tested-input hashes, the empty index and original implementation-
base/main/parent records were verified unchanged. The three earlier tool/test
files still match their reviewed/tested checkpoint bytes. The new changes
are limited to the approved native/descriptor/current-build Rust gates,
12 admitted descriptor fixtures, independent release-boundary controls,
distinct accepted-before/unreviewed-after recapture pair, eight current Rust
citation owners and the dated documentary supplement. Fake compiler/DWARF
fixtures, old dependency identities, vendor source, historical captures and
numeric approval history were retained.

All commands below used the same serialized ownership wrapper and private
incremental target as the historical receipts. Each log contains the exact
command, executed result and exit.

| Actual command | Exit / actual result | Private receipt |
| --- | --- | --- |
| cargo test --locked -p auctioneer-provider --test schema_source_conformance reviewed_rust_release_boundaries_refuse_before_source_io | 101; 1 failed, 1186 filtered; new canonical acceptance refused before descriptor gate repair | task2-descriptor-release-boundary-red.log |
| cargo test --locked -p auctioneer-provider --features insecure-bidders --test schema_source_conformance current_source_covers_every_discovered_owner, after native/descriptor repair and before current-build repair | 101; 1 failed, 1186 filtered; newly reachable current-build release refusal at report/mod.rs:11723, Err(DependencyProfile(Identity)) | task2-stage-b-current-build-release-red.log |
| cargo test --locked -p auctioneer-provider --features insecure-bidders --test schema_source_conformance reviewed_std_premises_reject_a_different_compiler_release, before current-build gate repair | 101; 1 failed, 1186 filtered; direct predicate confirmation at premises/mod.rs:3777, Err(Identity) for the reviewed target | task2-stage-b-predicate-release-red.log |
| cargo test --locked -p auctioneer-provider --features insecure-bidders --test schema_source_conformance reviewed_std_premises_reject_a_different_compiler_release, after repair | 0; 1 passed, 1186 filtered | task2-stage-b-release-green.log |
| cargo test --locked -p auctioneer-provider --test schema_source_conformance native_layout_candidates_bind_the_helper_census_without_allocating_queries | 0; 1 passed, 1186 filtered | task2-layout-rust-green.log |
| cargo test --locked -p auctioneer-provider --features insecure-bidders --test schema_source_conformance actual_sources_are_consumed_inside_the_bound_window | 0; 1 passed, 1186 filtered | task2-handoff-rust-green.log |
| cargo test --locked -p auctioneer-provider --features insecure-bidders --test schema_source_conformance current_source_covers_every_discovered_owner | 0; 1 passed, 1186 filtered; unchanged full assertion/refusal body completed in 89.76s | task2-report-rust-green.log |
| cargo test --locked -p auctioneer-provider --test schema_source_conformance schema_residency::program_construction:: | 0; 18 passed, 1169 filtered | task2-program-construction-normal.log |
| cargo test --locked -p auctioneer-provider --features insecure-bidders --test schema_source_conformance schema_residency::program_construction:: | 0; 18 passed, 1169 filtered | task2-program-construction-insecure.log |
| cargo test --locked -p auctioneer-provider --test schema_source_conformance schema_validation::operations::premises:: | 0; 62 passed, 1125 filtered | task2-operations-premises-normal.log |
| cargo test --locked -p auctioneer-provider --features insecure-bidders --test schema_source_conformance schema_validation::operations::premises:: | 0; 62 passed, 1125 filtered | task2-operations-premises-insecure.log |

Every listed GREEN run had zero failures, ignored or measured tests.
The two complete module filters ran in both lanes, including all retained
wrong-source/feature/config/layout controls and the new release boundaries.
Descriptor selection independently rejects the old stable, both target
neighbours and target nightly; the current-build predicate also retains
its existing negatives. Recapture still asserts the target before-state
and changes it to the distinct existing 1.99.0 after-state.

The report's Stage B RED was reached through the ordinary descriptor path.
Its call at premises/mod.rs:1052 reached check_reviewed_rust_release:1083–1089;
the direct predicate RED and subsequent single-gate repair/GREEN confirm that
distinct refusal. No earlier descriptor failure was relabeled as Stage B,
and no descriptor bypass was used. Stage C waits for the later dependency
switch and its separate decision.

All new Rust runs compiled/executed with the six previously classified runtime
atomic deprecations and ordinary archive-data warnings retained. The CLI
deprecation and maintenance-bin per-target dev-dependency warnings remain
recorded in their historical owner receipts. No blanket cargo fix, suppression
or valid integration-test dependency removal was applied, and no full Clippy
acceptance is claimed.

The earlier codec RED and original-parser/freshness characterizations retain
their original receipts and unchanged test-source bytes; they are not
reported as newly rerun here. The complete affected Rust module controls must
rerun on Task 4's materially changed compiler/dependency graph. Coherent code
commit, compiler rebase, dependency/lock switch, parser migration, active SDK
identity/profile changes, provider execution/resource qualification and hosted
acceptance remain deferred to their unchanged owners.


Final resumed-checkpoint verification completed through the ownership wrapper:

- python3 <private-upgrade-run>/validate-task2-rust-green.py: exit 0;
  task2-rust-green-integrity-final2.log verifies all 11 new exact RED/GREEN
  receipts, nonzero module dispatch, exactly 12 admitted fixtures, independent
  release boundaries and approved-only gate/recapture edits. Eight citation
  owners have comment-only changes. Frozen X, earlier tested tool/test inputs,
  original base/main/parent records, all manifests/lock/vendor and historical
  numeric-contract bytes are preserved; the expected scope is 17 files.
  Current checkpoint hashes are in task2-rust-green-inputs.json.
- rustfmt --edition 2024 --check over all 14 changed Rust owners: exit 0;
  task2-rust-green-format.log retains the complete file arguments.
- git diff --check: exit 0; task2-rust-green-whitespace.log.

The private integrity check initially rejected its handling of the new
self-anchor, then its corrected link matcher had an escaping error; these
receipt-checker errors are retained in task2-rust-green-integrity.log and
task2-rust-green-integrity-final.log. The final checker passed without changing
product code, tests, expectations or the already executed GREEN results.


## Task 4 staged switch, held graph and compiler RED (2026-12-20)

This checkpoint implements only Task 4 Steps 1–3 and the first observed assertion RED in Step 3a at HEAD `ca6e5f1d5b50aa42960d597f8a366f566b5f3e76`. It is not the repaired compiler tuple, a source GREEN checkpoint, a dependency/N1 premise migration, provider execution, memory fit or complete qualification. No commit, push, PR, public review, deployment, store mutation or issue closure occurred.
The user’s new staged-switch decision is recorded at [#284, issuecomment-7899129887](https://github.com/IABTechLab/auctioneer/issues/284#issuecomment-7899129887), with CREATOR label and acting login `aram356`. The earlier Task 3 vendor-copy rejection was not retried under that private-only scope. The new explicit Task 4 authorization was presented to normal approval review, which accepted and executed this staged switch. The frozen compiler packet retains its historical original bytes; the decision approves only its staged pre-repair tuple. The final repaired provenance/semantic/lifecycle/ownership packet still requires independent reviews and a new maintainer decision before final identity/source gates or applicability move. The Rust/std and resolved dependency/N1 gates remain separate.

Every mutation/setup/validation/build ran serially through the CREATOR-owned worktree’s `prf_run`. Output paths below are relative to private `upgrade-run/task4-resolution/`; the existing `upgrade-run/task2-target` incremental cache was reused with `CARGO_BUILD_JOBS=2` for the compiler owner. No Cargo clean or incremental disabling occurred.

The exact root requirement table was applied, including all six official SDK tags, coordinated compiler/package requirements, paired Wasm tools, reviewed maintenance reqwest defaults/features and CLI/workspace chrono declaration removal. Suitable broad ranges, remaining metadata/features, provider forwarding and the regex source/patch stayed unchanged. Parser compatibility, provider tooling and final active SDK/resource gates remain with their later approved steps.

The active compiler is byte-identical to all 300 files of the reviewed private pre-repair candidate. The authentic new archive and all three versioned patches were installed at their final paths; the eight prepared readers and separate prepared regression match their saved prepared hashes. Before the evidence append, all other sixteen Task 2 file hashes matched their current-byte staging receipt. The evidence append preserves its prior bytes as a prefix, leaving fifteen other Task 2 inputs unchanged and source conformance changed only by its prepared regression. All old archives/patches, source-owned nested lock/snapshots and regex bytes are preserved; new upstream snapshots are authenticated archive bytes, never recaptures. `switch-receipt.json`, `vendor-before-sha256.json`, `pre-regression-inputs.json` and `pre-regression-integrity.log` retain the exact bindings.

### Held resolution and source/feature receipts

`cargo update`, `cargo fetch --locked`, and `cargo fetch --locked --target wasm32-unknown-unknown --target wasm32-wasip1 --target wasm32-wasip2` each exited **0** (`update.log`, `fetch.log`, `fetch-guests.log`). Both locked fetch commands were repeated after all holds and exited **0** (`fetch-held.log`, `fetch-guests-held.log`).

The independent exact official-tag block exited **0** (`tag-check.log`, `sdk-tag.tsv`). All ten locked SDK packages resolve to one source, `git+https://github.com/IABTechLab/edgezero?tag=v1.0.1#05dabecf17dcaddb4a2afb1471faf8811b7adbaa`. Locked metadata and actual tree receipts select the intended compiler and regex path patches. Worker, Fastly, Spin SDK, validator, reqwest and rustls each have the single reviewed identity; no optional AWS service client is selected. The normal/build trees, rather than metadata population alone, establish the inspected source/feature selections.

The frozen implementation base remains `b98824b3914cd487ca18f6354ae17091265e2388`. After fetching actual main, the unique latest common main ancestor already in HEAD is `00aba717d9c5ebfce29aad88dcc75ddb39d4302c`. Original base/main/parent/tag records were not overwritten; Task 4 outputs are separate. Complete identity matching found **zero inherited delta entries**, including zero inherited post-cutoff entries.

The complete initial registry pass queried **413 current entries** and found no yanked entry, but refused six upgrade-owned post-cutoff selections (exit **1**, `cutoff-initial.log`, `registry-status-initial.json`, `registry-raw/`). The cutoff remained `2026-12-17T22:02:37.332925+00:00`. Fresh full-population queries selected each newest pre-cutoff non-yanked stable release; every `cargo update -p <name>@<selected> --precise <held>` command exited **0**. `holds.json`, `holds-owners.json`, `hold-registry-raw/` and `hold-*.log` retain checksums, publication facts, exact commands, owning requirements and actual incoming root edges.

| Package | Refused late selection | Held selection | Actual incoming owners in inspected roots |
| --- | --- | --- | --- |
| `block-buffer` | `0.12.3` | `0.12.2` | `digest 0.11.3` |
| `cc` | `1.15.0` | `1.14.0` | `aws-lc-sys 0.48.0`, `cmake 0.1.58`, `libsqlite3-sys 0.40.0`, `psm 0.1.32`, `stacker 0.1.25` |
| `libc` | `0.2.192` | `0.2.191` | `cc 1.14.0`, `core-foundation 0.10.1`, `cpufeatures 0.3.2`, `edgezero-adapter-axum 0.1.0`, `edgezero-cli 0.1.0`, `errno 0.3.15`, `filetime 0.2.30`, `fs2 0.4.3`, `getrandom 0.4.4`, `hyper-util 0.1.22`, `jobserver 0.1.36`, `mio 1.2.6`, `num_threads 0.1.8`, `parking_lot_core 0.9.12`, `redb 5.0.1`, `rustix 1.1.6`, `security-framework 3.7.0`, `security-framework-sys 2.17.0`, `signal-hook-registry 1.4.9`, `socket2 0.6.7`, `stacker 0.1.25`, `tar 0.4.47`, `time 0.3.55`, `tokio 1.54.2`, `walkdir 3.1.1` |
| `psl` | `2.1.282` | `2.1.280` | `auctioneer-openrtb 0.1.0` |
| `smallvec` | `1.16.7` | `1.16.6` | `fastly 0.13.3`, `hyper 1.13.1`, `icu_normalizer 2.4.0`, `idna 1.1.0`, `parking_lot_core 0.9.12`, `rusqlite 0.43.0` |
| `tokio` | `1.55.0` | `1.54.2` | `async-compression 0.4.54`, `auctioneer-adapter-axum 0.1.0`, `auctioneer-cli 0.1.0`, `axum 0.8.9`, `edgezero-adapter-axum 0.1.0`, `hyper 1.13.1`, `hyper-rustls 0.27.11`, `hyper-util 0.1.22`, `reqwest 0.13.5`, `tokio-rustls 0.26.6`, `tokio-util 0.7.20`, `tower 0.5.3`, `tower-http 0.6.11`, `worker 0.9.0` |

The full held check then fetched main again and freshly queried every current registry version: **111 upgrade-owned entries**, **0 inherited entries**, **413 current entries checked for yanked status**, and `no upgrade-owned post-cutoff entries or yanked current registry entries`, exit **0** (`cutoff-held.log`, `registry-status.json`, `registry-status-bound.json`, `main-inherited.json`, `registry-raw-held/`). Raw checksums match the complete locked identities. The original yanked Serde/Serde-core/derive and pin-project-lite selections are replaced; unchanged entries were checked too. No new below-latest exception or cutoff movement was adopted.

All graph commands in `graph-commands.json` exited **0**. Adapter guest roots use their actual targets; Fastly explicitly enables its `fastly` feature. The provider regression graph additionally includes dev edges. Counts below are unique name/version packages in each captured tree, not compile/test or guest execution counts.

| Captured root (`cargo tree --locked --offline`) | Edges | Packages |
| --- | --- | --- |
| `axum` | `normal,build` | 246 |
| `cli-application` | `normal,build` | 310 |
| `cli-maintenance` | `normal,build` | 192 |
| `cloudflare-guest` | `normal,build` | 180 |
| `cloudflare-host` | `normal,build` | 217 |
| `fastly-guest` | `normal,build` | 178 |
| `fastly-host` | `normal,build` | 198 |
| `provider-regression` | `normal,build,dev` | 182 |
| `spin-guest` | `normal,build` | 177 |
| `spin-host` | `normal,build` | 216 |
| `workspace` | `normal,build` | 345 |

The plan’s exact four-root TLS block exited **0** (`tls-check.sh`, `tls-check.log`, separately retained `reqwest-features-*.txt`). Maintenance/default CLI and workspace select exactly `__rustls __rustls-aws-lc-rs __tls blocking gzip json rustls`; Axum selects exactly `__rustls __rustls-aws-lc-rs __tls blocking json rustls`. The lock contains none of `native-tls`, `openssl`, `openssl-sys`, `hyper-tls` or `tokio-native-tls`. No extra query/cookies/stream/backend feature was accepted.

### Complete version and retained-constraint census

`lock-delta.json` retains every added/removed full name/version/source/checksum identity, including Git and path identities. The table below covers every changed registry version population; unchanged version populations are omitted. All ten SDK package source changes are covered by the single canonical Git tuple above, and `jsonschema-macros-core` separately changes the intended local path package from 0.62.0 to 0.66.1.

| Registry package | Implementation base version(s) | Held version(s) |
| --- | --- | --- |
| `ahash` | `0.8.12` | `0.8.17` |
| `alloc-no-stdlib` | `2.0.4` | `3.0.0` |
| `alloc-stdlib` | `0.2.4` | `0.3.0` |
| `allocator-api2` | `0.2.21` | `0.2.22` |
| `android_system_properties` | `0.1.6` | `0.1.7` |
| `anstream` | `1.0.0` | `1.0.1` |
| `anstyle` | `1.0.14` | `1.0.15` |
| `anstyle-parse` | `1.0.0` | `1.0.1` |
| `anstyle-query` | `1.1.5` | `1.1.6` |
| `anstyle-wincon` | `3.0.11` | `3.0.12` |
| `anyhow` | `1.0.104` | `1.0.105` |
| `async-compression` | `0.4.43` | `0.4.54` |
| `autocfg` | `1.5.1` | `1.5.2` |
| `aws-lc-rs` | `1.19.0` | `1.20.0` |
| `aws-lc-sys` | `0.47.0` | `0.48.0` |
| `base64` | `0.22.1`, `0.23.1` | `0.23.1` |
| `block-buffer` | `0.12.1`, `0.9.0` | `0.12.2`, `0.9.0` |
| `borsh` | `1.8.1` | `1.9.0` |
| `borsh-derive` | `1.8.1` | `1.9.0` |
| `brotli` | `8.0.4` | `9.1.5` |
| `brotli-decompressor` | `5.0.1` | `6.4.2` |
| `bytes` | `1.12.1` | `1.12.2` |
| `cc` | `1.11.3` | `1.14.0` |
| `chrono` | `0.4.45` | `0.4.46` |
| `colorchoice` | `1.0.5` | `1.0.6` |
| `combine` | `4.6.9` | absent |
| `compression-codecs` | `0.4.38` | `0.4.49` |
| `compression-core` | `0.4.32` | `0.4.34` |
| `cookie` | `0.18.2` | `0.18.4` |
| `core-foundation` | `0.10.1`, `0.9.4` | `0.10.1` |
| `cpufeatures` | `0.2.17`, `0.3.1` | `0.2.17`, `0.3.2` |
| `crc32fast` | `1.5.0` | `1.5.6` |
| `ctor` | `1.0.14` | `1.0.15` |
| `ctutils` | `0.4.8` | `0.4.9` |
| `encoding_rs` | `0.8.44` | absent |
| `fancy-regex` | `0.20.2` | `0.21.0` |
| `find-msvc-tools` | `0.1.15` | `0.1.18` |
| `flate2` | `1.1.9` | `1.1.11` |
| `foreign-types` | `0.3.2` | absent |
| `foreign-types-shared` | `0.1.1` | absent |
| `fraction` | `0.17.0` | absent |
| `fs4` | absent | `0.13.1` |
| `fs_extra` | `1.3.0` | absent |
| `getrandom` | `0.2.17`, `0.3.4`, `0.4.3` | `0.2.17`, `0.4.4` |
| `gimli` | `0.34.0` | `0.34.1` |
| `h2` | `0.4.20` | absent |
| `hashbrown` | `0.17.1` | `0.17.2` |
| `hashlink` | `0.12.2` | `0.12.3` |
| `http` | `1.4.2` | `1.6.0` |
| `httpdate` | `1.0.3` | `1.0.4` |
| `hybrid-array` | `0.4.15` | `0.4.16` |
| `hyper` | `1.12.0` | `1.13.1` |
| `hyper-rustls` | `0.27.10` | `0.27.11` |
| `hyper-tls` | `0.6.0` | absent |
| `hyper-util` | `0.1.21` | `0.1.22` |
| `iana-time-zone` | `0.1.65` | absent |
| `iana-time-zone-haiku` | `0.1.2` | absent |
| `indexmap` | `2.14.2` | `2.15.0` |
| `ipnet` | `2.12.2` | `2.12.3` |
| `jni` | `0.22.4` | `0.22.5` |
| `jni-macros` | `0.22.4` | `0.22.5` |
| `jobserver` | `0.1.35` | `0.1.36` |
| `jsonschema` | `0.62.0` | `0.66.1` |
| `jsonschema-graph` | absent | `0.66.1` |
| `jsonschema-macros` | `0.62.0` | `0.66.1` |
| `jsonschema-regex` | `0.62.0` | `0.66.1` |
| `jsonschema-value` | `0.62.0` | `0.66.1` |
| `libsqlite3-sys` | `0.38.2` | `0.40.0` |
| `link-section` | `0.19.4` | `0.19.5` |
| `lru` | `0.19.1` | `0.19.2` |
| `memchr` | `2.8.3` | `2.8.4` |
| `miniz_oxide` | `0.8.9` | `0.8.9`, `0.9.1` |
| `mio` | `1.2.5` | `1.2.6` |
| `multiversion_no_op` | `1.0.0` | absent |
| `native-tls` | `0.2.18` | absent |
| `num` | `0.4.3` | absent |
| `num-cmp` | `0.1.0` | absent |
| `num-complex` | `0.4.6` | absent |
| `num-iter` | `0.1.46` | absent |
| `num-rational` | `0.4.2` | absent |
| `object` | `0.39.1`, `0.41.0` | `0.39.1`, `0.41.1` |
| `openssl` | `0.10.82` | absent |
| `openssl-macros` | `0.1.1` | absent |
| `openssl-sys` | `0.9.118` | absent |
| `pest` | `2.9.6` | `2.9.7` |
| `pest_derive` | `2.9.6` | `2.9.7` |
| `pest_generator` | `2.9.6` | `2.9.7` |
| `pest_meta` | `2.9.6` | `2.9.7` |
| `pin-project-lite` | `0.2.18` | `0.2.19` |
| `psl` | `2.1.260` | `2.1.280` |
| `r-efi` | `5.3.0`, `6.0.0` | `7.2.0` |
| `rand` | `0.10.4` | `0.10.5` |
| `redb` | `4.6.0` | `5.0.1` |
| `referencing` | `0.62.0` | `0.66.1` |
| `reqwest` | `0.12.28`, `0.13.4` | `0.13.5` |
| `rusqlite` | `0.40.2` | `0.43.0` |
| `rustc-hash` | `2.1.3` | `2.1.5` |
| `rustls` | `0.23.46` | `0.23.49` |
| `schannel` | `0.1.30` | `0.1.31` |
| `serde` | `1.0.229` | `1.0.230` |
| `serde_core` | `1.0.229` | `1.0.230` |
| `serde_derive` | `1.0.229` | `1.0.230` |
| `serde_json` | `1.0.150` | `1.0.157` |
| `sha2` | `0.11.1`, `0.9.9` | `0.11.3`, `0.9.9` |
| `signal-hook-registry` | `1.4.8` | `1.4.9` |
| `simd-adler32` | `0.3.9` | `0.3.10` |
| `simd_cesu8` | `1.2.0` | `1.2.1` |
| `similar` | `3.2.1` | `3.3.0` |
| `socket2` | `0.6.5` | `0.6.7` |
| `strum` | `0.27.2`, `0.28.0` | `0.28.0` |
| `strum_macros` | `0.27.2`, `0.28.0` | `0.28.0` |
| `sync_wrapper` | `1.0.2` | `1.0.3` |
| `system-configuration` | `0.7.0` | absent |
| `system-configuration-sys` | `0.6.0` | absent |
| `tar` | `0.4.46` | `0.4.47` |
| `tokio` | `1.54.1` | `1.54.2` |
| `tokio-native-tls` | `0.3.1` | absent |
| `toml` | `1.2.2+spec-1.1.0` | `1.2.3+spec-1.1.0` |
| `toml_edit` | `0.25.20+spec-1.1.0` | `0.25.22+spec-1.1.0` |
| `toml_parser` | `1.1.6+spec-1.1.0` | `1.1.7+spec-1.1.0` |
| `tracing` | `0.1.44` | `0.1.45` |
| `tracing-attributes` | `0.1.31` | `0.1.32` |
| `tracing-core` | `0.1.36` | `0.1.37` |
| `trybuild` | `1.0.125` | `1.0.128` |
| `walkdir` | `2.5.1` | `3.1.1` |
| `wasip2` | `1.0.4+wasi-0.2.12`, `2.0.2+wasi-0.2.12` | `2.0.2+wasi-0.2.12` |
| `wasm-encoder` | `0.262.0`, `0.263.0` | `0.262.0`, `0.264.0` |
| `wasm-streams` | `0.6.0` | `0.7.1` |
| `wasmparser` | `0.262.0`, `0.263.0` | `0.262.0`, `0.264.0` |
| `windows-core` | `0.62.2` | absent |
| `windows-implement` | `0.60.2` | absent |
| `windows-interface` | `0.59.3` | absent |
| `windows-link` | `0.2.1` | `0.100.0`, `0.101.0`, `0.2.1` |
| `windows-registry` | `0.6.1` | absent |
| `windows-result` | `0.4.1` | absent |
| `windows-strings` | `0.5.1` | absent |
| `windows-sys` | `0.52.0`, `0.61.2` | `0.101.0`, `0.52.0`, `0.59.0`, `0.61.2` |
| `wit-bindgen` | `0.57.1`, `0.63.0`, `0.64.1` | `0.63.0`, `0.64.1` |
| `worker` | `0.8.5` | `0.9.0` |
| `worker-macros` | `0.8.7` | `0.9.0` |
| `worker-sys` | `0.8.7` | `0.9.0` |
| `zerocopy` | `0.8.64` | `0.8.66` |
| `zerocopy-derive` | `0.8.64` | `0.8.66` |
| `zlib-rs` | absent | `0.6.10` |

The complete retained table contains **65 older stable entries and zero prereleases**. Every entry has an actual owning requirement that admits the retained version and excludes the independently queried cutoff latest (`retained-constraints.json`, `pre-regression-integrity.log`). All are named in the previously reviewed source audit; this checkpoint makes no new retained-version decision. Final acceptance of the coherent retained-version scope remains a later maintainer obligation. The full JSON retains exact requirement/kind/cfg/optional/default-feature/explicit-feature declarations and observed incoming edges per root. “Unselected” below means absent from these inspected normal/build and provider-owner graphs, not absent from every possible feature/test/OS graph: in particular, PNG’s old inflater remains the separately owned core test dependency.

| Package | Retained | Cutoff latest | Actual source owners | Inspected selection |
| --- | --- | --- | --- | --- |
| `allocator-api2` | `0.2.22` | `0.4.0` | `hashbrown 0.17.2` | Selected |
| `bit-set` | `0.8.0` | `0.11.1` | `fancy-regex 0.21.0` | Selected |
| `bit-vec` | `0.8.0` | `0.10.2` | `bit-set 0.8.0` | Selected |
| `bitflags` | `1.3.2` | `2.13.2` | `fastly-sys 0.13.3` | Selected |
| `block-buffer` | `0.9.0` | `0.12.2` | `sha2 0.9.9` | Selected |
| `brotli` | `9.1.5` | `9.1.6` | `auctioneer-config-data 0.1.0`, `compression-codecs 0.4.49`, `edgezero-adapter-cloudflare 0.1.0`, `edgezero-adapter-fastly 0.1.0`, `edgezero-core 0.1.0` | Selected |
| `cpufeatures` | `0.2.17` | `0.3.2` | `sha2 0.9.9` | Unselected |
| `darling` | `0.20.11` | `0.24.1` | `derive_builder_core 0.20.2` | Selected |
| `darling` | `0.23.0` | `0.24.1` | `validator_derive 0.20.1` | Selected |
| `darling_core` | `0.20.11` | `0.24.1` | `darling 0.20.11`, `darling_macro 0.20.11` | Selected |
| `darling_core` | `0.23.0` | `0.24.1` | `darling 0.23.0`, `darling_macro 0.23.0` | Selected |
| `darling_macro` | `0.20.11` | `0.24.1` | `darling 0.20.11` | Selected |
| `darling_macro` | `0.23.0` | `0.24.1` | `darling 0.23.0` | Selected |
| `digest` | `0.9.0` | `0.11.3` | `sha2 0.9.9` | Selected |
| `downcast-rs` | `1.2.1` | `2.0.2` | `fastly 0.13.3` | Selected |
| `email_address` | `0.2.10` | `0.3.0` | `jsonschema 0.66.1` | Selected |
| `fs4` | `0.13.1` | `1.1.1` | `edgezero-cli 0.1.0` | Selected |
| `generic-array` | `0.14.9` | `1.4.5` | `block-buffer 0.9.0`, `digest 0.9.0` | Selected |
| `getrandom` | `0.2.17` | `0.4.4` | `ring 0.17.14` | Unselected |
| `itertools` | `0.13.0` | `0.16.0` | `fastly 0.13.3` | Selected |
| `libsqlite3-sys` | `0.40.0` | `0.41.0` | `rusqlite 0.43.0` | Selected |
| `lock_api` | `0.4.14` | `0.5.0` | `parking_lot 0.12.5` | Selected |
| `matchit` | `0.7.3` | `0.9.2` | `worker 0.9.0` | Selected |
| `matchit` | `0.8.4` | `0.9.2` | `axum 0.8.9` | Selected |
| `miniz_oxide` | `0.8.9` | `0.9.1` | `png 0.18.1` | Unselected |
| `num-bigint` | `0.4.8` | `0.5.1` | `jsonschema 0.66.1` | Selected |
| `num-modular` | `0.6.5` | `0.7.0` | `num-order 1.2.0` | Selected |
| `object` | `0.39.1` | `0.41.1` | `ar_archive_writer 0.5.5` | Selected |
| `opaque-debug` | `0.3.1` | `0.4.0` | `sha2 0.9.9` | Selected |
| `parking_lot` | `0.12.5` | `0.13.0` | `referencing 0.66.1` | Selected |
| `parking_lot_core` | `0.9.12` | `0.10.0` | `parking_lot 0.12.5` | Selected |
| `quinn-udp` | `0.5.16` | `0.6.3` | `quinn 0.11.12` | Unselected |
| `redox_syscall` | `0.5.18` | `0.10.0` | `parking_lot_core 0.9.12` | Unselected |
| `rusqlite` | `0.43.0` | `0.44.0` | `edgezero-adapter-spin 0.1.0` | Selected |
| `sha2` | `0.9.9` | `0.11.3` | `fastly 0.13.3` | Selected |
| `syn` | `1.0.109` | `3.0.10` | `fastly-macros 0.13.3`, `spin-macro 8.0.0` | Selected |
| `syn` | `2.0.119` | `3.0.10` | `async-stream-impl 0.3.6`, `darling_core 0.20.11`, `darling_core 0.23.0`, `darling_macro 0.20.11`, `darling_macro 0.23.0`, `derive_builder_core 0.20.2`, `derive_builder_macro 0.20.2`, `jni-sys-macros 0.4.1`, `strum_macros 0.28.0`, `thiserror-impl 1.0.69`, `validator_derive 0.20.1`, `zerocopy-derive 0.8.66` | Selected |
| `thiserror` | `1.0.69` | `2.0.21` | `fastly 0.13.3` | Selected |
| `thiserror-impl` | `1.0.69` | `2.0.21` | `thiserror 1.0.69` | Selected |
| `tower-http` | `0.6.11` | `0.7.1` | `reqwest 0.13.5` | Selected |
| `wasi` | `0.11.1+wasi-snapshot-preview1` | `0.14.7+wasi-0.2.4` | `getrandom 0.2.17`, `mio 1.2.6` | Unselected |
| `wasip3` | `0.10.0+wasi-0.3.2` | `0.12.0+wasi-0.3.2` | `spin-sdk 8.0.0` | Selected |
| `wasm-encoder` | `0.262.0` | `0.264.0` | `wasm-metadata 0.262.0`, `wit-component 0.262.0` | Selected |
| `wasm-metadata` | `0.262.0` | `0.264.0` | `wit-bindgen-rust 0.63.0`, `wit-component 0.262.0` | Selected |
| `wasmparser` | `0.262.0` | `0.264.0` | `wasm-encoder 0.262.0`, `wasm-metadata 0.262.0`, `wit-component 0.262.0`, `wit-parser 0.262.0` | Selected |
| `windows-link` | `0.2.1` | `0.101.0` | `parking_lot_core 0.9.12`, `windows-sys 0.61.2` | Unselected |
| `windows-link` | `0.100.0` | `0.101.0` | `jni 0.22.5` | Unselected |
| `windows-sys` | `0.52.0` | `0.101.0` | `colored 3.1.1`, `errno 0.3.15`, `quinn-udp 0.5.16`, `ring 0.17.14`, `rustix 1.1.6`, `rustls-platform-verifier 0.7.1`, `tempfile 3.27.0`, `winapi-util 0.1.11` | Unselected |
| `windows-sys` | `0.59.0` | `0.101.0` | `fs4 0.13.1` | Unselected |
| `windows-sys` | `0.61.2` | `0.101.0` | `mio 1.2.6`, `simple_logger 5.2.0`, `socket2 0.6.7`, `stacker 0.1.25`, `tokio 1.54.2` | Unselected |
| `windows-targets` | `0.52.6` | `0.53.5` | `windows-sys 0.52.0`, `windows-sys 0.59.0` | Unselected |
| `windows_aarch64_gnullvm` | `0.52.6` | `0.53.1` | `windows-targets 0.52.6` | Unselected |
| `windows_aarch64_msvc` | `0.52.6` | `0.53.1` | `windows-targets 0.52.6` | Unselected |
| `windows_i686_gnu` | `0.52.6` | `0.53.1` | `windows-targets 0.52.6` | Unselected |
| `windows_i686_gnullvm` | `0.52.6` | `0.53.1` | `windows-targets 0.52.6` | Unselected |
| `windows_i686_msvc` | `0.52.6` | `0.53.1` | `windows-targets 0.52.6` | Unselected |
| `windows_x86_64_gnu` | `0.52.6` | `0.53.1` | `windows-targets 0.52.6` | Unselected |
| `windows_x86_64_gnullvm` | `0.52.6` | `0.53.1` | `windows-targets 0.52.6` | Unselected |
| `windows_x86_64_msvc` | `0.52.6` | `0.53.1` | `windows-targets 0.52.6` | Unselected |
| `wit-bindgen` | `0.63.0` | `0.64.1` | `fastly-sys 0.13.3`, `wasip3 0.10.0+wasi-0.3.2` | Selected |
| `wit-bindgen-core` | `0.63.0` | `0.64.1` | `wit-bindgen-rust 0.63.0`, `wit-bindgen-rust-macro 0.63.0` | Selected |
| `wit-bindgen-rust` | `0.63.0` | `0.64.1` | `wit-bindgen-rust-macro 0.63.0` | Selected |
| `wit-bindgen-rust-macro` | `0.63.0` | `0.64.1` | `wit-bindgen 0.63.0` | Selected |
| `wit-component` | `0.262.0` | `0.264.0` | `wit-bindgen-rust 0.63.0` | Selected |
| `wit-parser` | `0.262.0` | `0.264.0` | `wit-bindgen-core 0.63.0`, `wit-component 0.262.0` | Selected |

### Actual prepared compiler assertion RED

Executed unchanged after all holds and graph/source/feature checks:

```sh
cargo test --locked -p auctioneer-provider --test schema_source_conformance tests::explicit_unevaluated_reference_memo_stays_in_search_context -- --exact --nocapture
```

Compilation succeeded in **1m 32s**, selecting active `vendor/jsonschema-macros-core` 0.66.1. Exactly **1 test** dispatched. At `crates/auctioneer-provider/tests/schema_source_conformance.rs:2975:13`, the successful-expansion assertion failed with:

```text
boolean-only unevaluated reference expansion must remain supported: :: core :: compile_error ! { "explicit cache lowering: unknown reference memo operation" }
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1187 filtered out
EXIT: 101
```

Complete receipt: `compiler-regression-red.log`. The non-explicit object expansion and actual `key_evaluated` AST-call positive necessarily passed before this first explicit-expansion failure; the array control and later ambient-absence assertions were not reached. This is the intended dispatched assertion RED, not an unused-patch, resolution or compilation failure. No ownership compatibility repair was applied. A subsequent compiler-closure change invalidates this result and requires the RED/repair/GREEN sequence again.

The owner retained the six previously classified runtime atomic deprecation warnings and ordinary archive-data warnings. No unrelated API prerequisite blocked this owner. The first private script-preparation attempt failed on sandbox access to the owned `.git` evidence path; its dependent invocation found the missing script (exit 127). Honest escalation corrected that setup. The initial graph census checker also stopped on the newly introduced `jsonschema-graph` discovery name; a fresh independent complete-population query established cutoff latest 0.66.1, and the completed range/owner check passed. These setup/checker failures are distinct from the target assertion RED.

At this checkpoint, compatibility repair/GREEN, final compiler packet/identity acceptance, resolved dependency/N1 packet and migration, parser/API/provider migrations, complete compiler/source/resource controls, guest execution, artifact packaging, hosted CI, scheduled TLS exercises and publication remain **NOT RUN** here. Current incomplete resource premises remain incomplete. No thresholds, workloads, frozen captures, final completeness gates or dependency/N1 premises were changed.

Final checkpoint self-review used the ownership wrapper. `git diff --check` and `rustfmt --edition 2024 --check --config skip_children=true crates/auctioneer-provider/tests/schema_source_conformance.rs` exited **0** (`whitespace.log`, `regression-format.log`). The unfrozen [concrete repair proposal](edgezero101-compiler-repair-packet.md) records source-derived conditional fields/helpers, scalar representation/lifecycle, operation arities, evaluation maps/cuts/borrows, reset/Drop behavior and independent owner controls for planning/specification and quality review. It changes no repair code or final premise identity. An initial Markdown structure check caught a predicate’s pipe characters inside a table; the prose spelling was corrected without source/test changes.

Proposal self-review corrected an inaccurate “existing counted probe” label: existing cache controls compile macro fixtures and expose callback/verdict seams, while `Catalog::check_generated_source` is compile-only. The proposal now names those actual owners, gives a concrete optional new test-only private-support probe mechanism, and records canonical vendor-gate/execution ordering as a planning concern rather than bypassing an unaccepted repaired identity. No such new harness or test was implemented.

## Task 4 reviewed ownership repair checkpoint (2026-12-20)

The reviewed within-scope compiler repair and bounded functional controls are implemented without final identity-reader or N1 migration. The [unfrozen actual repair packet](edgezero101-compiler-repair-packet.md#actual-implementation-checkpoint) binds the exact third patch/member hashes, full ordered 300-file replay, source/call/ownership correspondence, actual commands/counts and limits. Original prepared assertion RED is retained; the unchanged owner now passes. Final bound results: prepared regression 1 passed; cache owner 19 passed (17 retained + 2 new); five native children returned 25 exact lifecycle/semantic control groups; functional refusals 5 passed; metadata/lock negatives 1 + 3 passed; runner cleanup/tail controls 2 + 1 + 1 passed; source isolation 16 passed; focused formatting/whitespace passed.

Canonical source qualification intentionally still refuses the new working third-patch hash. Full prescribed and additional owner-only strict Clippy are blocked by upgrade compiler/lint compatibility in workspace libraries; no suppression or unrelated fix was applied. No complete source/resource/provider qualification, final tuple acceptance, commit or remote action is claimed. All frozen packets, old artifacts/snapshots/nested locks, unchanged first two patches/regex and fifteen other Task 2 inputs retain their bytes. A new final-tuple review/maintainer decision is still required before its active bindings move; resolved dependency/N1 remains separate.


### Compiled-schema callback correction (2026-12-20)

Actual implementation specification review found missing complementary real-schema callback controls. The existing cache owner now adds three tests and two ordinary fake-bidder cache JSON data fixtures: object/properties and array/prefixItems top-reference schemas with unevaluated members/items refused. Explicit-cache, non-explicit and independently constructed runtime validators assert literal allow/refuse verdicts and independently source-justified zero/one callback counts across format/type errors, extras, empties, in-place mutations/removals, new calls and interleaved contexts. Count guards reset per thread through genuine callback panics; count/payload checks outside the catch plus two independent negatives prevent vacuous panic success. The [actual unfrozen packet](edgezero101-compiler-repair-packet.md#complementary-compiled-schema-coverage-correction-2026-12-20) binds fixture/test hashes and source-order justification.

`cache-correction-complete-green.log`: exit 0, **22 passed / 0 failed/ignored/filtered** (17 retained + 2 AST + 3 compiled-schema cases). `cache-correction-isolation.log`: **16 passed**; `cache-correction-fixture-gate.log`: **203 raw fixtures / 56 files, all budgeted** with no allowance change; final rustfmt check exited 0. The original 19-case source lines are retained. Initial post-repair count failures and the missed formatted-row edit are retained as test correction receipts, never as the upstream compiler RED. Compiler/lowerer/third patch, held graph, prepared regression, five native children/25 direct groups, canonical refusal and final bindings remain unchanged. No prepared owner rerun was needed for this test/data-only correction; actual implementation review and new final tuple acceptance remain pending. Rust/API preparation is paused and no parent-stack integration, commit or remote action occurred.


### Actual quality-review verification corrections (2026-12-20)

The [unfrozen actual packet](edgezero101-compiler-repair-packet.md#actual-quality-review-corrections-2026-12-20) binds fixes for two Important verification findings: one selected absolute Rust compiler/full identity consistently drives functional metadata/build/reporting, and the scoped panic-clear child proves retained scoped before-state on the same context before removal. Canonical compiler-layout bodies remain unchanged apart from three internal visibility declarations. Bounded root reads and independent root-file symlink/oversize refusals close the related input guard omission with existing caps.

Final affected results: lifecycle **1 passed / 358 filtered**, five native children completed **25 groups**; functional/compiler/input refusals **8 passed / 351 filtered**; canonical command and pin controls **1 passed each**; source isolation **16 passed**; targeted formatting passed. Canonical standalone controls dispatched four: two declaration negatives passed and two positives still refused the unaccepted third-patch SHA (exit101). The packet references exact commands, actual compiler provenance and final source/receipt hashes; no full sysroot/resource qualification is inferred. Lowerer/third patch, graph/lock/features, prepared regression, 22-case cache owner/fixtures, frozen inputs and final readers/N1 are unchanged. No commit, parent integration or remote action occurred; specification and same quality re-review remain pending.


### Remaining functional bounded-read correction (2026-12-20)

Specification re-review passed compiler identity and scoped lifecycle fixes, then identified unbounded root manifest/lock and child-lock rereads inside the functional helper. The [actual unfrozen packet](edgezero101-compiler-repair-packet.md#remaining-bounded-read-correction-2026-12-20) records that finding and its narrow correction: root parsing/seeding uses captured borrowed bounded bytes; child-lock capture/final correspondence uses the existing bounded regular reader and source cap. Every other Rust owner/canonical reader remains unchanged. Final focused refusals passed **8 / 0** (351 filtered), lifecycle passed **1 / 0** (358 filtered), and five real native children returned all **25 groups**; formatting passed. Current source/command/compiler/child receipts are bound separately from earlier historical receipts. Compiler/third patch, graph/lock/features, prepared regression, cache22 source/fixtures, frozen inputs and final reader/N1 gates remain unchanged. Specification and quality re-review remain pending; no unrelated suite, Rust/API mutation, stack integration, commit or remote action occurred.

## Task 4 Rust/API and HTTP-date compatibility checkpoint (2026-12-20)

This phase follows the compiler-repair checkpoint's passed specification/quality re-reviews. It uses a fresh `upgrade-run/task4-compatibility/phase-input-sha256.json` baseline; the old statement that fifteen other Task 2 inputs were unchanged does not apply across these newly authorized Rust edits. Current phase scope is 59 source files plus the two unfrozen evidence updates and one design-only diagnostic proposal. Frozen packets/inventory/base/parent records, complete vendor/compiler/regex/archive/patch/snapshot/nested-lock bytes, root lock, tool selection, dependencies/features and all independent numerical/oracle gates remain unchanged.

Rust correspondence is narrow: eight `fetch_update` aliases become `try_update` with identical closures, success/failure ordering and result handling, as verified in selected sysroot source and Context7. Sixty-two obsolete Drop-only `missing_trait_methods` expectations across 43 files are removed syntactically; final census proves 122 original minus 62 = 60 retained expectations, with no replacement trait expectations. Five redundant iterator must_use attributes plus two subsequently reached source-iterator attributes are removed; Iterator's own must_use contract remains. Seven clearly typed Option map/default expressions use the same closure/default through map_or_default: GVL archive filename, config-data endpoint fields, privacy aliases, two exchange restriction/granularity maps, CLI live-version map and provider captured bidder rows. Two single-field patterns remove only redundant rest syntax. No Result/custom map or unrelated integration rewrite is adopted.

Root Clippy policy adds only `definition_in_module_root` and `rest_pattern_accessible_field` beside existing cosmetic exceptions, preserving established module ownership and explicit ignored fields. The separately named `assert_is_empty` policy preserves boolean emptiness assertions and avoids adding collection-wide Debug/PartialEq/failure output for large, sensitive or AST values. It is newly reached here, not claimed introduced by this upgrade or reproduced at base. These are specific policies, never blanket warning/cap-lints. Legitimate new-owner diagnostics use imports, canonical visitor parameter names, checked counters, typed JSON numbers and bounded helper factoring. Narrow expectations retain required regular-file-only input refusal, exclusive owned directory creation, intentional structured test provenance output and decimal Gregorian year readability.

The CLI first used naive `OffsetDateTime::parse(raw, &Rfc2822).unix_timestamp()` under the existing error context. `http-date-naive-red.log` dispatched 3/0passed/3failed (exit101): the fixed collector reached all 67 rows and retained its aggregate mismatches; the depth loop passed depth31 then failed at32, so later rows were unreached; the adjacent loop first failed at numeric -2400, with later rows unreached. `freshness-naive-red.log` dispatched4, 2passed/2failed: both wide-Expires cases failed prematurely at parse rather than the independent lifetime guard. These are actual pre-compatibility divergences, not rewritten oracles.

The owner-local lexical/year helper now preserves the approved grammar: local weekday agreement; original year windows/extended years/leading zeroes; checked 400-year mapped calendar reconstruction; second60 mapped59; validated sub-24-hour numeric offsets; UT/military-zero zones exceptJ; and an iterative one-pass checked-depth escaped-byte comment suffix with constant auxiliary storage. Original local/UTC bounds, including upper epoch8210266876799 and year0000 crossing intoUTCyear-1, remain. Trailing whitespace, comments between date tokens, spacing after the seconds colon and malformed suffixes refuse. No large-dates/parser dependency/range/freshness-consumer widening is added. All seven original date/freshness test bodies are byte-identical; every fixed/depth/adjacent row now reaches success. Maintenance ClientBuilder selects tls_backend_rustls explicitly and retains certificate/hostname checks, redirect behavior, timeout and bounded decoding/growth.

### Actual affected execution

Exact commands/results/rosters are retained in `commands.json` and named logs below. Commands inherit the private retained target and two build jobs. Source prerequisite values in published command descriptions are represented by `<verified private checkout>`; `prerequisites.json` binds their actual path, official repository, both documented commit objects and all five independently pinned catalog tree/blob roots. No external source script runs.

| Exact command or owning selection | Result / retained log |
| --- | --- |
| `cargo test --locked -p auctioneer-runtime --lib` | `runtime-lib.log`: 273 passed. |
| `cargo test --locked -p auctioneer-provider --lib registry::` | `provider-registry-lib.log`: 30 passed, 1235 filtered. |
| `cargo test --locked -p auctioneer-gvl-schema --all-targets` | `gvl-schema-all-targets.log`: empty lib0 plus integration66 passed. Final change afterward is one rustfmt-only line wrap, checked below. |
| `cargo test --locked -p auctioneer-config --features build-support --lib build_catalog::` | `config-catalog-lib.log`: 48 passed, 398 filtered. |
| `cargo test --locked -p auctioneer-privacy --lib resolve::tests::` | `privacy-resolve-lib.log`: 36 passed, 260 filtered. |
| `cargo test --locked -p auctioneer-exchange --lib run::tests::` | `exchange-run-lib.log`: 15 passed, 316 filtered. |
| `cargo test --locked -p auctioneer-exchange --test targeting_prefix` | `exchange-targeting-prefix.log`: 28 passed, no filtered/ignored. |
| `cargo test --locked -p auctioneer-cli --no-default-features --bin auctioneer-cli http_date_` | `http-date-final.log`: 3 passed, 173 filtered; all67+5+16 rows reached. |
| Same CLI lane, `freshness_` | `freshness-final.log`: 4 passed, 172 filtered. |
| `cargo test --locked -p auctioneer-cli --bin auctioneer-cli maintenance::gvl::` | `gvl-default-final.log`: 30 passed, 811 filtered. |
| Same GVL owner with `--no-default-features` | `gvl-no-default-final.log`: 30 passed, 146 filtered. |
| No-default CLI `bidders::source::tests::bounded_reads_` | `cli-bounded-reads.log`: 2 passed, 174 filtered. |
| `env AUCTIONEER__BIDDER__SOURCE_DIR=<verified private checkout> cargo test --locked -p auctioneer-cli --no-default-features --bin auctioneer-cli` | `cli-no-default-prerequisite-final.log`: 176 passed, 0 failed/ignored/filtered. |
| Same complete CLI bin with defaults | `cli-default-prerequisite-final.log`: 783 passed, 55 failed, 3 ignored, no filtered; exit101. Remaining failures are later active SDK/resource reader/synthetic-fixture preconditions, not their deeper negative assertions. |
| `cargo clippy --locked -p auctioneer-cli --bin auctioneer-cli --tests -- -D warnings` | `cli-strict-clippy-final.log`: exit0. |
| Strict provider cache/build/source test-owner Clippy | `provider-strict-clippy-final.log`: exit0; exact command in refreshed repair packet. |
| `env -u TRYBUILD cargo test --locked -p auctioneer-macros --all-targets` | `macros-all-targets.log`: unit23pass; conformance2pass/1fail, five diagnostic mismatches among26; all5positives compile/all21negatives reject. |

Default CLI failures retain their exact shared prerequisites: `bidders/resources/records/mod.rs:1517` expects the reviewed old SDK source while metadata selects the new official SDK source; resource report/current-source fixtures refuse `ResourceInput`; SDK archive/script owners refuse `sdk_identity`. The missing source-checkout variable was a separate setup failure in both initial full lanes (no-default175/1; default782/56/3ignored). Supplying the verified immutable prerequisite removes exactly that failure. No fixture, reader, capture, threshold or final premise is migrated to conceal the remaining55. No pre-existing/external correctness claim is made.

The exact approved chrono/time guard block passes (`chrono-time-guards.log`): neither CLI normal/build feature lane contains chrono; the all-target inverse tree has worker as its only direct parent; no root enables time/large-dates. `cli-tree.txt` and `time-features.txt` retain full outputs. Existing TLS root/lock receipts remain unchanged with the graph. Raw JSON gate stays203fixtures/56files, all budgeted, no allowance change. Final focused rustfmt checks all58Rust phase files and `git diff --check` passes. Initial check found only one GVL line-wrap formatting correction; its failed receipt stays historical.

### Refreshed repair source evidence and limits

The [unfrozen repair packet](edgezero101-compiler-repair-packet.md#task-4-compatibility-receipt-refresh-2026-12-20) binds current helper/cache/source hashes: cache22pass, exact original regression1pass/1196filtered, five native children25groups, functional/compiler/input refusals8pass/351filtered, source isolation16pass. Canonical standalone controls still dispatch4: two negatives pass, two positives refuse the unaccepted third-patch SHA. Original preparedRED and frozen artifacts stay unchanged; current visitor spelling is explicitly cosmetic. The bare-name exact-filter attempt dispatched0 and is setup-only despite its original filename.

The new [five-pair diagnostic proposal](edgezero101-compiler-diagnostic-proposal.md) records exact sources/error invariants, proposed expected-data hashes/path-only normalization, closed rosters, tool-selection ownership, alternatives and validation. It installs no pair/harness and needs independent document review plus the required explicit user decision before migration.

`compatibility-scope-final.json`, `functional-receipts-final.json`, `rust-adaptations.json` and final integrity/ownership receipts bind this phase separately from historical checkpoints. Newly reached lint/compile setup failures are retained, not called intended RED. No full workspace/provider/hosted matrix or full source/resource qualification is claimed. Final compiler tuple decision/binding, dependency/N1, later active readers, provider tooling/guest execution, parent-stack refresh and complete CI remain separate. No commit, integration, remote write or publication occurred.

## Final source and diagnostic documentary freeze (2026-12-20)

Actual Rust/API specification review PASSED with no findings; actual code quality review PASSED with no Critical/Important/Minor findings. Independent diagnostic document review APPROVED with no blocking issues and verified all15hashes, exact substitutions/finalLF, original26sources/21stderr, unchanged error headings, closed26roster and selected trybuild path feasibility. Its advisory is retained explicitly: all five preferred normalized outputs must independently equal proposed bytes; trybuild GREEN alone is insufficient.

The [final repaired source packet](edgezero101-compiler-repair-packet.md#final-frozen-decision-scope-and-bindings) and separate [diagnostic design](edgezero101-compiler-diagnostic-proposal.md) are frozen documentary candidates awaiting explicit decisions. The compiler request permits only the exact repaired tuple and corresponding source/hash-reader adoption; it expressly excludes new numeric/resource applicability, coefficient approval, N1 and complete qualification. Conditional source/schema applicability and common-incompleteness readers retain their semantic gates. The diagnostic request is a separate five-pair design approval before implementation, with protected originals and exact preferred-output proof.

Only these two packets and this dated verification append change in the freeze. Private `upgrade-run/task4-final-packet-freeze/` receipts record fresh before/final/staged/committed document hashes, execution HEAD, exact three-document index/commit scope, current source matrix, all other working-input preservation and protected original/base/parent records. The docs-only commit is identified in its external committed receipt; no coherent source commit, parent merge, remote action or publication is authorized here.

Earlier source/receipt hashes remain historical rather than being restamped as current. Both older frozen Rust/std and staged compiler packets remain byte-identical, including their historical proposed/pending language. Actual code/graph/lock/features/compiler/patches/fixtures/readers/N1 and all numerical/oracle gates are unchanged. No product command is rerun for this docs-only freeze; current failures and incomplete resource/qualification scope remain exactly as recorded above. Fresh document consistency/links/anchors/fences/tables/newline, source/protected-input, staged/committed scope and ownership checks supply the documentary verification.

## Task 4 final source and diagnostic adoption checkpoint (2026-12-20)

The literal reply `ccontinue` approved both X3 packets, recorded/read back by acting login aram356 in the [explicit decision](https://github.com/IABTechLab/auctioneer/issues/284#issuecomment-7903514577). The active compiler identity readers and positive replay fixture now adopt the [exact frozen repaired tuple](edgezero101-compiler-repair-packet.md#final-frozen-decision-scope-and-bindings); the [five-pair diagnostic design](edgezero101-compiler-diagnostic-proposal.md) is installed. Source/hash adoption grants no numerical/resource applicability, coefficients, N1 or complete qualification.

Private `upgrade-run/task4-final-adoption/` contains `before.json`, exact `before/` source preimages, `phase.diff`, `commands.json`, `final.json` and current input/source/fixture hashes. This phase changes seven existing files (including this append) and adds ten approved diagnostic files. The large existing HEAD diff includes earlier work and is not this phase's delta. Actual compiler identity/binary and command sanitization still match retained `compiler-provenance.json`; no full sysroot/resource claim follows.

| Executed owner / final receipt | Actual result |
| --- | --- |
| Canonical `schema_vendor::`, `standalone_harness_` and complete ordered replay | `canonical-vendor-green.log`:17passed/342filtered; `canonical-standalone-green.log`:4passed/355filtered; `canonical-replay-green.log`:1passed/358filtered,300files. Existing independent mutants remain. |
| Exact UI owner with TRYBUILD unset | `ui-exact-owned-paths.log`:1passed/6filtered, all26fixture roots (5positive/21negative). |
| Macros `--all-targets`, TRYBUILD unset | `macros-all-targets-owned-paths.log`:23units+7conformance passed; all26fixtures. |
| Complete source isolation | `source-isolation-owned-literal-final.log`:19passed/0failed/0filtered (16retained+3new). |
| Focused strict provider test-owner and macro all-targets Clippy | `provider-strict-clippy-owned-literal-final.log` and `macros-strict-clippy-owned-paths.log`:exit0. |
| Complete focused caller module | `caller-controls-bound-final.log`:21passed/1177filtered, including six new independent restriction-tail controls. |
| Raw fixture, targeted rustfmt check and whitespace gates | `raw-fixture-gate-bound-final.log`:203fixtures/56files, all budgeted; final format/whitespace checks exit0. |

Preferred diagnostic output is independently proved: before expected installation, WIP destination/marker/five output paths were absent. Ordinary default-WIP mode with TRYBUILD unset deliberately exited101 (0passed/1failed/2filtered) and produced five actual preferred normalized outputs. `preferred-output-proof.json` binds all five to preapproved X3 bytes/hashes/final LF, independently of trybuild's accepted alternative normalizations. Only preapproved stderr bytes were installed; task-owned WIP outputs remain retained. Four permanent UI controls exercise closed rosters, source correspondence, supported tool selection and regular-file refusals. All26original sources,21historical stderr and3relocation support files remain at the immutable base; the exact two-directory/three-file relocation context is not another fixture root.

Initial isolation passed15/16 because a bare fixture name collided with a provider identity. The reviewed correction uses ordinary full canonical .rs paths and passes actual scanned crate ownership into the Rust literal classifier. Only complete canonical pass/fail paths to existing regular files, without aliases/symlink ancestors, avoid filename-derived identity classification. Every fixture's source remains scanned. Three adjacent controls preserve bare/import/constructor/embedded-data, include/module and external Cargo-target refusals while varying malformed/missing/foreign/absolute/nonregular/symlink paths and malicious fixture contents independently. Initial preflight, iterator setup and local lint failures remain retained; they are not intended dependency REDs.

C1 initially dispatched1 and failed at `SourceShape(ExchangeRun)`. The only mismatch was the already approved Option map(closure).unwrap_or_default() to map_or_default(same borrowed closure) adaptation. Bounded specification assessment authorized only that exact closed quote update; literal caps, independent CallerContract/resource fields, ordering, unresolved None/cleanup duties and all old strict mutants remain. Six real-AST controls independently change filter, requested-key operand, default, duplicate call, operand order and owned capture from accepted before-states.

After that correction, C1 (`actual_sources_are_consumed_inside_the_bound_window`, provider/insecure-bidders/source-conformance) reaches the independent first scalar registry version oracle: `c1-after-caller-compatibility.log`,0passed/1failed/1197filtered,exit101. Its validator result is captured earlier, but the later registry_acceptance assertion is unreached. C2 (`current_source_covers_every_discovered_owner`) remains `c2-actual-helper-refusal.log`,0passed/1failed/1196filtered,exit101 at scalar `validate_dependencies`: `DependencyProfile(Identity)`. This earlier receipt predates the extra caller test. Actual setup/call-chain inspection confirms that helper_runtime_registry and PremiseData are called later, not before this panic. No helper-runtime/N1 RED is claimed and none of these dependency gates/oracles/projections is migrated.

All other baseline inputs, the lowerer/archive/three patches/300-file tree, root lock/features/tool, four frozen packets, original prepared regression, prior cache22/25direct-group sources and eighteen protected base/parent/evidence records retain their bytes. The previous full default CLI783/55/3ignored result is historical pre-adoption execution; Task5 SDK/resource readers remain unmigrated. No source commit, parent integration, remote write, unrelated suite expansion or whole Task4/PR readiness claim occurs. This chunk awaits specification then quality review; a separately audited resolved dependency/N1 packet and explicit decision are still required.


### Actual specification guard corrections (2026-12-20)

Specification review found two Important gaps in the adoption guards: the owned-filename early return also skipped query/embedded processing, and the diagnostic preflight omitted its shared `tests`/`tests/conformance` ancestor checks. Both are corrected narrowly. Filename identity/stem heuristics alone are conditional; query, JSON/TOML, direct identity and nested-token checks remain unconditional. The diagnostic owner checks both fixed ancestors with its existing regular-directory helper before descendant access.

Each added control produced an actual assertion RED before its fix. A regular owned .rs filename containing query metadata returned an empty set instead of the independent synthetic identity: `overlap-control-red.log`,0passed/1failed/19filtered,exit101. The ancestor control independently aliased each fixed directory, restored accepted state between cases, and observed both incorrectly accepted: `ancestor-controls-red.log`,0passed/1failed/7filtered,exit101. Their focused GREEN commands then passed one each. Final formatted source hashes bind the subsequent full-owner checks; no byte-identical RED/GREEN source claim is made.

| Final affected check | Result / post-review receipt |
| --- | --- |
| Complete source isolation | `isolation-full-green.log`:20passed,0failed/filtered (19retained+1overlap control). |
| Exact diagnostic UI, TRYBUILD unset | `ui-exact-green.log`:1passed/7filtered; all26roots,5positive/21negative. |
| Macros all-targets, TRYBUILD unset | `macros-all-targets-green.log`:23units+8conformance passed (7retained+1ancestor control); all26fixtures. |
| Strict affected provider test-owner and macro all-targets Clippy | `provider-strict-clippy.log`/`macro-strict-clippy-final.log`:exit0. One new test-local shadowing failure remains historical. |
| Targeted formatting, whitespace, source/protected-input and document checks | Final correction receipts exit0. |

Private `upgrade-run/task4-final-adoption/post-review-guards/` retains the fresh baseline, three captured correction preimages, `correction.diff`, `combined-phase.diff`, `commands.json`, current source/input hashes and `final.json`. Every pre-review artifact/log and all seven original adoption preimages remain byte-identical. Only the two guard owners and this append change since review; the other2775inputs remain unchanged. All2761protected original-phase inputs,300compiler members,50original diagnostic/support files,15approved diagnostic identities/preferred bytes,4frozen packets,18protected records and the admitted compiler/graph/tool tuple are preserved.

C1/C2/caller/compiler checks are not rerun; their prior actual boundaries remain as recorded. No new applicability, N1, coefficient, source commit, parent integration or remote action occurs. Same specification re-review and subsequent quality review remain pending.


### Unfrozen resolved dependency/N1 proposal (2026-12-21)

The adoption checkpoint passed same specification re-review and fresh quality review with no remaining findings. A separate [resolved dependency/N1 proposal](edgezero101-resolved-dependency-premise-packet.md) now binds current manifest/lock/tool/retained metadata, fourteen authenticated old/held archive families, exact scalar7/helper6 features and nine required normal edges. Historical Task1 whole-version registry receipts authenticate base archives; historical Task4 per-version receipts authenticate held archives. No new registry query, resolution or Cargo/product command runs here.

Private `upgrade-run/task4-dependency-premise/` retains the fresh2778-input baseline, archive/member/source/std correspondence, complete65-constraint census (45selected/20lock-only), six unchanged cutoff holds and whole-operation manual comparison/Draft4 source audit. The new in-crate NumCmp audit includes signed widening's four debug checks and literal0/1 float reversal. Changed ValueDisplay buffering, RawValue validation, unknown helpers/new multipleOf and other profiles gain no N1/S2 coverage. Existing coefficients, limits, P/layout/allocator obligations, numeric adequacy and common incompleteness remain unchanged.

Current C1 still fails its independent scalar oracle before the captured validator assertion; C2 still fails earlier scalar validate_dependencies Identity before helper projection. The proposal requires separately observing each subsequent refusal before its staged migration. No oracle, projection, validator, citation or source gate is changed. Source/protected-input preservation, local Markdown links/anchors/fences/tables/newline/hash correspondence and git whitespace checks are documentary verification only; fresh independent specification/planning review and explicit maintainer decision remain pending. Four frozen packets and historical receipts stay byte-identical; no freeze, commit, parent integration or remote action occurs.


### Reviewed dependency/N1 packet freeze (2026-12-21)

Fresh independent specification and planning reviews each approved the exact unfrozen dependency/N1 draft SHA-256 `e90b3db49d895e9bfc1c8ca55d0583da376ece1438b4e2450fa8ddfd1c11c5b9` with no issues. The [conditional packet](edgezero101-resolved-dependency-premise-packet.md) is now frozen for explicit maintainer decision; these advisory approvals do not authorize adoption or qualification. Only its current review/freeze status changes. The audited execution HEAD remains X3; private `upgrade-run/task4-dependency-premise/freeze/` retains fresh before/staged/committed document hashes and unchanged source/protected/audit identities.

This local two-document freeze preserves all normative source tuples, features, edges,65constraints/sixholds, unchanged coefficients, conditional N1/Draft4 basis, exclusions, proposed controls and separately observed oracle→validator→helper-projection→helper-validator migration order. All earlier verification text and four prior frozen packets remain byte-identical. Explicit maintainer decision, staged premise execution and later Task4 acceptance remain pending. No source, citation, oracle, projection, validator, graph, parent or remote change and no product command occurs.


### Approved resolved dependency/N1 adoption checkpoint (2026-12-21)

The [explicit X4 maintainer decision](https://github.com/IABTechLab/auctioneer/issues/284#issuecomment-7921071005) authorizes the [frozen conditional packet](edgezero101-resolved-dependency-premise-packet.md). Its staged migration retained three distinct, genuinely dispatched refusals: C1 reached the registry_acceptance assertion with Some(Err(Identity)) after only the independent oracle changed (0passed/1failed/1197filtered); C2 then reached live projection Interpretation(RegistryBinding) after scalar acceptance (0/1/1197); only after projection migration did C2 reach canonical helper-validator DependencyProfile(RegistryCoverage) (0/1/1198). Each exited101. Their later GREENs do not relabel the earlier scalar Identity or independent-oracle failures as helper refusals.

Scalar coverage remains7; helper coverage is the approved6/four required edges, with shared-lock/shared-package equality and all source/checksum/feature/opaque-ID/missing/extra/exact-edge controls retained. Missing old num-cmp is replaced by an explicit extra-old-comparator refusal; an independent projection control shows unrelated global population cannot widen the scoped helper list. All7 existing feature-removal controls remain. No coefficient, ceiling, cap, common incompleteness, callee/literal/type guard or frozen capture changes.

| Final executed owner | Result |
| --- | --- |
| Complete projection; premise modules in default/insecure lanes | 18passed;70passed in each lane. |
| Complete program-construction and handoff/source modules in both lanes | 18passed and4passed per lane. |
| Exact final native-layout/C1/C2 | 1passed each,1206filtered;all exit0. |
| Step7 codec/config/GVL | codec18passed plus strict Clippy0;config446lib+9root_shape;GVL66integration (lib0). |
| Strict affected provider Clippy; isolation; raw-fixture/format gates | exit0;20passed;exit0. |

Seven new inline real-helper controls use json! inputs,25 ordinary Number comparison cases (all five operators with explicit0u64/1u64) and14 Draft4 fixed text/verdict before-states. Final premise-module runs execute them in both lanes. Runtime verdict/input-reuse tests do not measure String allocation/drop; authenticated body/source composition remains the retirement basis. Current source citations change only three runtime comments; a dated contract supplement preserves all prior tables and records. Eighteen new-test lint diagnostics were corrected only with explicit f64 types, equal hexadecimal input spelling and an ordinary helper import; independent bool/string-oracle hashes remain equal, and strict lint then passed without allowances. Initial default-sandbox ownership refresh, an updater assertion before its write and a private zero-dispatch parser bug remain setup-only receipts; no product RED is inferred from them.

Private `upgrade-run/task4-dependency-adoption/` retains the fresh baseline, captured source preimages, phase-only diff, exact commands/logs/rosters, current hashes and protected-input/ownership checks. All other2771inputs,300compiler members/archive/three patches, root manifest/lock/tool/features,5frozen packets,18protected records and prior audit/adoption receipts remain unchanged. The index stays empty at X4; no source commit, parent integration, remote action or whole CI/provider/physical qualification claim occurs. Actual-code specification and quality review remain pending; later Task5/6 and full CI owners are separate.

The full-document local-link check failed on11 unchanged captured-preimage references under the former auctioneer-bidder path, including historical line anchors; they do not resolve in the current renamed tree. The failed receipt and exact preimage correspondence are retained. New supplement/verification links are checked separately. This is neither a passing whole-document check nor an executed exact-base reproduction or CI/document waiver; historical references remain preserved for independent review.


## Task 5 common consumer checkpoint (2026-12-21)

This working-tree checkpoint follows committed SDK/source checkpoint
`20e8bec8f2644dab2900eeb0261e71614bf4ce8b` and the reviewed local stack
refresh `b17b4b98f9964a961ed641026f21b2d9ddecae19`. The latter's ordered
parents are that SDK checkpoint and PR #287 parent
`2e35b4ae233484233bf8197009fe0491f86ac468`. Its 26 inherited paths were
read back exactly, including both disjoint overlap unions. The original
implementation-base record, sealed Task 4 packets/receipts and historical
archives remain unchanged. This is not a publication-head receipt or approval.

Active Axum resource output, CLI resource/qualification readers/current
fixtures, SDK locator and current acquisition guides now bind the independently
authenticated official SDK release. Historical mode retains both reviewed
release pairs and the existing correctly bound full-revision baselines.
Current mode accepts only the new canonical tag/source pair. Independent
repository, selector, tag, commit, missing, duplicate, mixed and malformed
population controls remain; old captures were not repinned.

The application still dispatches typed validate/diff/push through
`SdkAuctioneerAppConfig`, and untyped provision remains appropriate while its
independently checked secret metadata is empty. Disposable cleared-child Axum
controls exercise declared paths, exact custom before-state preservation after
the documented provision header, dry-run byte preservation, idempotence,
independent envelope digest, explicit diff exit-code behavior and no-write
readback. A synthetic required-secret model tests missing-store refusal and
redacted diagnostics without adding a production secret. Missing manifest,
absolute/traversal and symlink controls refuse without changing their targets.
The Axum startup-snapshot fixture now supplies valid declared temporary adapter
package/manifest metadata; every original before/update/restart/isolation
assertion remains. Its earlier missing-manifest strict-local refusal was
captured with actual child diagnostics before that repair.

The required worker-build transition uses the existing workspace tool table.
The exact worker-build archive SHA-256, authenticated against crates.io, is
`bdcd75703783317d833b09c6724d5e4f642ad23804d8d14e3ac362e990c7cab7`.
Its shim imports `WorkerEntrypoint` from `cloudflare:workers`, and its bundler
preserves `cloudflare:*` runtime imports. Existing Wrangler major 4 resolved
4.160.1 for an isolated, credential-free probe. Both
`npx --yes wrangler@4 deploy --dry-run` and
`npx --yes wrangler@4 dev --local --ip 127.0.0.1 --port PORT`
accepted the existing 2023-05-01 compatibility date and unchanged
`enable_weak_ref`, `enable_request_signal`, `cache_option_enabled` flags;
the local runtime returned HTTP 200 / `module-import-ok`. Probe configuration
and output directories were private, with no deployment/store write, and the
task-owned runtime process was gracefully stopped and awaited.
This is import/configuration/local-runtime support, not Auctioneer Worker
packaging, scheduling-refusal execution or Cloudflare qualification.
[Worker-build source](https://crates.io/crates/worker-build/0.9.0) and
[Workers compatibility policy](https://developers.cloudflare.com/workers/configuration/compatibility-dates/)
remain the upstream owners. No other provider/Node/Actions tool changed.

Spin now explicitly selects its documented hosted configuration target with
`adapter.cloud = true`; `--local` retains SQLite separation. Current guides
record that boundary and the applicable Axum JSON/env versus optional redb
record-store boundary, without deleting or converting operator state.

Generated strict Brotli controls first passed on the selected SDK: a standard
stream is accepted, an otherwise-within-cap large-window extension refuses as
`Decode(Brotli)`, and independently over-window/decoder-memory cases retain
their typed precedence. The encoder uses one test-only inherited workspace
dependency; the lock changes only the core workspace-package dev edge.
All 441 resolved feature vectors are identical, with only that dev edge
different in the core node. Ten preserved-root normal/build/default/guest
graph rosters match exactly; two standalone core graphs were also recorded.
No new package, source, version, backend or runtime/guest edge is admitted.

Header controls distinguish strict string-constructor refusal from the SDK's
intentional explicit-byte preservation, then prove invalid LF survives the
bounded metadata sink and refuses at HTTP preflight. Existing opaque/debug
header controls remain. Native truncated-body framing refuses only its
original call slot with the SDK's typed Transport/Initial category, preserves
the healthy sibling and recovers the stream gate. This raw TCP owner proves
body framing/slot cleanup, not a raw-header rejection hidden by a transport.
Spin completion and Cloudflare rejected-waitUntil branches remain source-audited
provider behavior requiring actual guest/host execution; façade or import-probe
success does not execute those branches.

The [new native compiler witness](edgezero101-native-layout-20261221.md)
supplies independent current macOS leaves. Only three witnessed macOS
assertion/citation branches adopt them; GNU/unwitnessed branches and the old
provider-layout record remain unchanged. Object layout is not stack,
allocator, physical, guest, numeric-adequacy or permission evidence.

Strict owner lint additionally found actual new-Rust map/default diagnostics
in existing tests and opt-in conformance helpers. Eleven observed chains now
use the equivalent helper with original closure bodies/default types intact.
Each closure is noncapturing (or a function item); empty Vec/String defaults
are allocation-free/inert, with no owned Drop capture or side-effectful Default
whose ordering changes. No policy allowance, cap, oracle or assertion changed.

Actual runs retained their first outcomes: baseline default CLI was
783 passed / 55 failed / 3 ignored, rooted in old current-source preconditions;
core audit was 19/1 at the old macOS literal. New disposable tests initially
had incorrect header-prefix/diff-flag assumptions. New header/framing tests
initially expected unsupported categories, and new test imports/lint details
needed correction. These were fixture/compiler corrections, not fabricated
upstream REDs or production-error-map changes. Private auditor/editor matcher
refusals and all logs remain distinguishable from product results.

| Executed command or owning selection | Executed result |
| --- | --- |
| `cargo fetch --locked`; migrated SDK locator with literal single-record import; `bash -n` locator | exit 0 each |
| `cargo test --locked -p auctioneer-config --features build-support --lib` | 453 passed |
| Core `--test config_parse_factor`; provider `--lib bidder_settings::` and `--lib general` | 22 / 5 / 26 passed |
| Core `--lib config::validation::`; `--lib auction::audit::`; `--lib outbound::` | 28 / 20 / 67 passed |
| Core `--test codec_pins --test edgezero_fanout` | 18 + 2 passed |
| Core `--test resolve_runtime_config --test runtime_config_failclosed` | 7 + 19 passed |
| Core `--test usersync_reference --test usersync_resources` | 18 + 2 passed |
| Core `--lib handlers::auction::` | 26 passed |
| Axum `--lib envelope::tests::`; `--test cancellation`; `--test wave_transport` | 24 / 3 / 15 passed |
| Axum `--features insecure-bidders --test privacy_wire`; `--test resource_profile` | 1 / 15 passed |
| CLI `--bin auctioneer-cli maintenance::gvl::` | 30 passed |
| CLI default bin | 842 passed / 4 parent-driven probe ignores |
| CLI `--test qualification_harness --test qualification_evidence --test bidders_resources` | 8 + 5 + 13 passed |
| CLI `--no-default-features --all-targets` | 266 passed across 9 owners; 0 ignored |
| CLI live-resource unit owner; its three local SDK parent controls | 148 / 3 passed |
| Core node-budget owner; seven other changed integration owners | 5 / 43 passed |
| Core `--features conformance-suite --test fanout_conformance` | 35 passed |
| Strict CLI `--bin auctioneer-cli --tests`; core `--lib --tests`; Axum `--lib --test wave_transport --test resource_profile` | `cargo clippy --locked ... -- -D warnings`: exit 0 each |

Every filtered/test owner had a nonzero actual roster; the opt-in conformance
target explicitly enabled its required feature. The fourth CLI ignore is
`application::config_contract::disposable_local_sdk_probe`, driven by
`local_provision_preserves_declared_paths_custom_content_and_dry_run`,
`local_typed_config_preserves_envelopes_and_required_secret_refusals` and
`local_commands_refuse_unsafe_paths_without_changing_targets`.
Each successful parent invokes that exact ignored selector in a cleared child
environment and asserts successful status plus `1 passed`; all three parents
executed. The original three environment-probe owners remain unchanged.
The ignored item is not counted as direct default-bin dispatch.

Private `upgrade-run/task5-consumers/` retains separate post-stack baseline,
preimages, exact commands/logs/rosters, source hashes, capture and graph records,
and protected-input comparisons. No consumer commit, push, PR, provider
deployment, store write or cleanup occurs at this checkpoint. Full hosted
source/provider/guest/resource/TLS/final-publication-head verification remains
separate. Fastly local provision/push/diff is still blocked on the unanswered
layout/design decision: its root layout, shared guards and original acceptance
remain intact. Common consumer progress is not Task 5 or whole-upgrade completion.

## Fastly custom frontend local checkpoint (2026-12-22)

Tasks 4–7 are recorded in the [Fastly compatibility checkpoint](edgezero101-fastly-custom-frontend.md).
Focused results are helper10, CLI config25 (with actual cleared child dispatch),
provider120, native/system49, Fastly manifest host4, qualification_harness8 and
source/import20, all passed. Strict CLI cfg(test) Clippy, formatting and disposable
package inspection/local links also passed. Earlier setup/test/lint failures remain
in the separate private receipts; none is relabeled passing or intended RED.

The selected compiler query and actual adapter Cargo build/copy executed, with
exact emitted artifact identity recorded. This supplies no relocated vendor package
or Viceroy guest acceptance. CI now owns the actual Other vendor build, nested
package measurement/upload and canonical member inspection while retaining its
original guest sequence, timeout and size ceiling. The complete current-head matrix,
review/merge and all other existing final gates remain required. Frozen records,
receipt-WASM byte equality, workloads and thresholds are unchanged.


## GNU capture and bounded oracle adoption (2026-12-22)

The [standalone GNU witness](edgezero101-native-layout-20261222-gnu.md) records
one default-feature, non-test core-library compile/read on clean source
`9a24af053dd363acfb1fdd0218d7f2cdc84fa3d5`, tree
`7576041ab6f4e6b54dcd8270120c98d378d892ea`: compile/read exit 0, zero tests.
It binds the official image/tool/component/source authentication, actual
195-package graph, complete archive/raw reader stream and all nine independent
owner leaves. Separate SPEC-FACT then fresh QUALITY-FACT reviews passed on
that exact packet without findings/gaps. Historical pending labels and failed
preparatory/mapping/helper generations are preserved in their original receipts.

The later change adopts the verified 14,288-byte GNU auction_inner future in
only the existing CLI and Axum independent test branches; other verified terms
and independent arithmetic remain intact. The prior Mac checkpoint above stays
historical: its GNU-unchanged statement describes that earlier phase. Mac and
unwitnessed branches, the core macOS-only exact audit branch, all production
code, workloads, node limits, margins, ceilings and frozen evidence are unchanged.

Before adoption, source `9a24af0` CI used synthetic merge
`5ff5d762586ece719971e3a746a799b3c34fd7c7` with that exact tree. CLI job
`157528437582` ran 13 resource cases (12 passed / 1 failed); default/insecure
workspace jobs `157528437282` / `157528437866` each ran 24 Axum envelope cases
(20 passed / 4 failed) and 13 CLI resource cases (12 / 1). Those assertion
failures triggered independent GNU measurement and supplied no owner leaf.
Evidence-parent job `157528437452` failed with
`bidder_evidence_operation_failed`; the precise child cause is unconfirmed.
These historical CI receipts are retained separately from the GNU fact packet.

Adoption verification passed `cargo fmt --all -- --check`, staged/unstaged
whitespace (exit 0), all six added local links/anchors and exact source-scope
checks. Source test rosters remain 13 CLI / 24 Axum; zero tests ran. Exact
commands, outputs, rosters and source hashes are retained under private
`upgrade-run/gnu-oracle-adoption/`. No broad Cargo test repeat or Mac test result
is claimed as GNU acceptance. Actual post-adoption
GNU test/support execution, evidence parents and complete final-head CI remain
pending through the existing owners; this object-layout witness alone does
not qualify allocator/stack/physical/guest/N1/serving or complete resources.

## 2026-12-22 remaining Cargo reader correction

This local checkpoint is based on
`d584c11581c875d8aae58462abaf47147c37058b` plus the retained
`upgrade-run/remaining-cargo-readers` patches and receipts. It corrects native
executable and config-data library selection for Cargo 1.100's isolated output,
and the ordinary-bin alias used by the guarded Fastly transfer. No tool,
dependency, workload, ceiling or qualification policy changed.

| Executed owner/check | Exit and actual result |
| --- | --- |
| Three initial current-layout inline regressions | 101; 0 passed, 3 failed, 849 filtered |
| Native/config correction before alias correction | 101; 2 passed, 1 independently isolated alias failure, 849 filtered |
| Authentic ordinary-bin alias regression | 101; 0 passed, 1 failed, 854 filtered |
| CLI binary native evidence and provider artifact inline owners | 0; 54 passed, 801 filtered |
| CLI `bidders_evidence`, with the two existing real-producer skips | 0; 17 passed, 2 filtered |
| CLI `qualification_evidence` and `qualification_harness` | 0; respectively 5 and 8 passed, none filtered |
| Strict CLI `--bin auctioneer-cli --tests` Clippy with `-D warnings` | 0 |
| Provider `test_isolation`, including independent rejection controls | 0; 20 passed, none filtered |
| Raw JSON fixture budget and rejection scripts | 0 each; unchanged 215 fixtures across 57 files; all rejection cases behaved |

The exact existing
`tests::controlled_native_acceptance_requires_all_producers_but_never_completes_the_full_catalog`
also ran once from a fresh private no-hardlinks clone with the candidate overlay,
selected macOS toolchain, retained SDK/Prebid prerequisites, offline Cargo and
two build jobs. It passed: 1 test, 18 filtered, 842.67 seconds of test execution
(906.49 seconds including compilation). Its assertions require all four exact
native dispatch receipts and the existing refusal/replay/current-input controls.
The two native Rust owners remain byte-identical to that executed snapshot.
The subsequent provider-only ordinary-bin correction has its own final inline,
public-contract and lint receipts; the native producer result does not cover
that later provider change. The local clone transport copied a Git-object
superset; tracked candidate bytes were independently matched, and clone Git
object data is excluded from publication artifacts.

The earlier hashed-bin-alias fixtures and successful checks are retained as
superseded attempts. The failed d584 GNU CI native producer exposed only a
generic operation failure; these independent reader reproductions do not identify
its failed child. New-head GNU CI remains pending. The historical 9a24 GNU core
facts and their reviewed adoption are unchanged; this consumer-only correction
does not recapture or requalify them. No guest, hosted, physical-memory or complete
catalog qualification is claimed. Both forced live TLS runs remain unspent;
no live GVL refresh was run.


## 2026-12-22 Rust Fastly packaging integration

Local source: `94f9160c0c0af332bfe0ffeb8d8d1f63118ffe1a` plus the Task 2
integration patch, with the [reviewed helper unchanged](edgezero101-source-audit.md#2026-12-22-rust-fastly-packaging-supersession).
Private `upgrade-run/rust-fastly-helper/task2/` retains exact argv,
controlled environment, source hashes, stdout/stderr, exit statuses and rosters.
Cargo used `--locked`, two jobs and the retained incremental target.

| Executed command/check | Exit and actual result |
| --- | --- |
| Three migration RED selectors | 101; three parents failed at intended input/custom-script presence assertions |
| `cargo test --locked -p auctioneer-cli --bin auctioneer-cli -- --list` | 0; 855 cases |
| `cargo test --locked -p auctioneer-cli --bin auctioneer-cli -- application:: qualification::harness::providers::preparation:: qualification::harness::native::system:: --test-threads=1` | 0; 105 passed, 4 ignored, 746 filtered |
| `cargo test --locked -p auctioneer-cli --test qualification_cli --test qualification_harness --test qualification_evidence` | 0; respectively 15, 8 and 5 passed; none filtered |
| `CARGO_BUILD_TARGET=wasm32-wasip1 cargo test --locked --package auctioneer-cli --no-default-features --bin auctioneer-fastly-build --target host-tuple` | 0; 21 passed; none filtered |
| `cargo test --locked -p auctioneer-provider --test test_isolation` | 0; 20 passed; none filtered |
| `cargo clippy --locked -p auctioneer-cli --bin auctioneer-cli --tests -- -D warnings` | 0 |
| `cargo clippy --locked -p auctioneer-cli --no-default-features --bin auctioneer-fastly-build --tests -- -D warnings` | 0 |
| `cargo run --locked -p auctioneer-cli --no-default-features -- --help`; `cargo metadata --locked --no-deps --format-version 1` | 0 each; operator default retained |
| `bash scripts/check-raw-json-fixtures.sh`; `bash scripts/check-raw-json-fixtures-fixtures.sh` | 0 each; unchanged 215 fixtures/57 files; rejection controls passed |
| `cargo fmt --all -- --check` | 0 |

The 105 cases comprise 25 application, 49 native-system and 31 preparation cases.
Five existing local SDK parents enforce cleared-environment child success; two
own Fastly controls, including both secret fixture modes. The four ignored outer
probes are not additional direct passes. Case names and all three RED parent
selectors are retained; the nested RED child is not a fourth parent failure.

Real Fastly packaging, Viceroy, measurement and the full new-head hosted matrix
were not run locally. The green 25-job matrix at
`d7b5e9c882ab0872ee36a7d8dc2f8de53a239717` remains historical for that head.
No provider, container, deployment or refresh command ran here. Earlier entries
retain their original bytes/scope, including then-unspent refresh statements.
Both authorized forced runs were subsequently spent at the previous publication
head. The original v224 archive comparison remains FAIL and its exception remains
unapproved; old TLS evidence is not new-head execution. Final-head correspondence,
dependency guards and full CI remain pending with their publication owners.

## 2026-12-22 CI archive-verification completion

The inline measurement-script Python is now covered by the Rust removal. Source
is 5ee13ec340a5deda2c2123c1f3e81d27c2165536 plus this scoped patch; private
upgrade-run/fastly-package-check/implementation/ retains exact argv, environment,
exit statuses, actual rosters, RED output, coverage mapping and source/patch hashes.
Cargo used --locked, two jobs and the retained incremental target.

| Executed command/check | Exit and actual result |
| --- | --- |
| Archive-verifier RED, package::tests:: | 101; 1 valid case passed and 6 refusal cases failed; 21 filtered |
| Host helper tests with fastly-package-check, ambient WASIp1 target | 0; 30 passed, none filtered |
| Host helper tests without archive feature, ambient WASIp1 target | 0; 22 passed, none filtered |
| Preparation and native-system owner selectors | 0; 80 passed (31 + 49), 775 filtered, none ignored |
| qualification_cli, qualification_evidence, qualification_harness | 0; respectively 15, 5 and 8 passed, none filtered |
| Provider test_isolation | 0; 20 passed, none filtered |
| Strict helper Clippy in both feature states; operator CLI with tests | 0 each |
| Rebuilt checker against retained genuine vendor gzip/TAR | 0; both canonical members verified from disposable fixture files |
| No-default operator help; metadata/default-run; archive feature tree | 0 each; application disabled, operator default retained |
| Raw JSON fixture gate and rejection controls; formatting; script/workflow shell syntax; active Fastly Python scan | 0 each |

Both helper graphs retain the original 21 executed cases. Enabled coverage adds
eight archive cases and typed verification routing; disabled coverage adds one
routing-refusal case. The coverage map records independent member, type, path,
canonical-byte, WASM and compression/footer mutations, including extension records
with both required payloads intact. Initial strict-lint findings were fixed before
the final passing runs without lint allowances. Cargo.lock is byte-identical,
preserving every package identity. Current application fixtures, the normal guest
build/install modules and the narrow source ignore exception are unchanged.

This is local functional archive compatibility, not new vendor packaging,
Viceroy execution, hosted checks or complete qualification. Full final-head CI,
dependency guards and historical refresh/source correspondence remain separately
owned. No provider SDK, container, deployment or additional IAB refresh ran here.
The user subsequently accepted the exact historical v224 exception in the
[recorded decision](https://github.com/IABTechLab/auctioneer/pull/289#issuecomment-7982079602).
The original archive comparison remains FAIL with an accepted exception. Committed
archives and both spent refresh observations remain unchanged.

### Prefix-format correction

Private implementation/quality-prefix-fix records the QUALITY correction without
changing the initial handoff, patch or receipts. The exact refusal regression
first failed (1 case, 31 filtered), then passed after fallback prefixes were
required to be empty. Final feature-enabled helper tests passed all 32 cases,
retaining the initial 30 and adding independent prefix refusal/acceptance controls.
Strict helper Clippy, rebuilt genuine-vendor archive verification and formatting
passed; the two exact source-binding parents passed (853 filtered, none ignored).

The no-feature code, import wiring and raw JSON fixtures are unchanged; their
earlier 22-case, 20-case and fixture-gate results retain their recorded scope and
were not rerun. Wider owner/public suites were not repeated for this private
parser correction. The new handoff records final hashes and the correction diff.

## 2026-12-23 EdgeZero release target verification

The [target amendment](../../superpowers/specs/2026-12-23-edgezero110-target-amendment.md)
selects v1.1.0 at `bdda74c12e2a17390cf5104536a5643d769d6bf9`. This local,
uncommitted checkpoint starts at `23e5d8147c69be8f09b19b82652a20e9de6874ba`.
It does not claim hosted execution at a new publication commit.

CREATOR's implementer executed these serialized checks using --locked, the
retained incremental target and selected toolchain. The actual new SDK checkout
was derived from locked metadata and its Git HEAD verified. Private
upgrade-run/edgezero110/implementation records commands, environments, per-run
tracked-diff SHA-256, raw log digests, exits and dispatched rosters.

| Check | Executed command | Actual result |
| --- | --- | --- |
| identity-final | `cargo test --locked -p auctioneer-cli --bin auctioneer-cli sdk_identity` | test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 848 filtered out; finished in 0.01s |
| codec-pins | `cargo test --locked -p auctioneer-core --test codec_pins` | test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s |
| config-sdk | `cargo test --locked -p auctioneer-core --lib config::sdk::tests::` | test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 686 filtered out; finished in 0.01s |
| runtime-contracts-green | `cargo test --locked -p auctioneer-core --test edgezero_fanout --test resolve_runtime_config --test runtime_config_failclosed --test config_degradation_warning` | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s; test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s; test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s; test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s |
| config-parse-diagnostics | `cargo test --locked -p auctioneer-core --test config_parse_factor production_resolution_` | test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 10 filtered out; finished in 2.24s |
| resource-profile | `cargo test --locked -p auctioneer-adapter-axum --test resource_profile` | test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.28s |
| qualification-public | `cargo test --locked -p auctioneer-cli --test qualification_harness --test qualification_cli --test qualification_evidence` | test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.80s; test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.21s; test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.04s |
| fastly-helper | `cargo test --locked -p auctioneer-cli --no-default-features --features fastly-package-check --bin auctioneer-fastly-build --target aarch64-apple-darwin` | test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s |
| historical-bindings | `cargo test --locked -p auctioneer-cli --bin auctioneer-cli -- bidders::resources::review::tests::baseline_sdk_pairs_remain_bound_to_both_frozen_blobs bidders::resources::review::tests::audit_identity_is_bound_to_baseline_lock_sdk_and_declared_compiler_independently bidders::resources::tests::compiled_source_identity_ --test-threads=1` | test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 851 filtered out; finished in 5.96s |
| typed-validation-final | `cargo test --locked -p auctioneer-core --test runtime_config_failclosed typed_sdk_validation_redacts_paths_and_values_before_runtime_refusal` | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 19 filtered out; finished in 0.01s |
| clippy-core-tests-final | `cargo clippy --locked -p auctioneer-core --lib --tests -- -D warnings` | exit 0 |
| clippy-cli-tests-final | `cargo clippy --locked -p auctioneer-cli --bin auctioneer-cli --tests -- -D warnings` | exit 0 |
| clippy-axum-tests | `cargo clippy --locked -p auctioneer-adapter-axum --lib --tests -- -D warnings` | exit 0 |
| format-check | `cargo fmt --all -- --check` | exit 0 |
| locator-syntax | `bash -n .github/workflows/scripts/test/locate-pinned-sdk.sh` | exit 0 |

The primary focused rosters total 157 cases; final identity eight and typed
validation one are repeats. Required cases were not ignored. Clippy compiles
tests; it does not execute their full suites.

Before production migration, RED identity checks executed eight cases (two pass,
six fail; 848 filtered). The independent previous-release current rejection also
failed (one fail; 855 filtered), observing the old reader's v1.0.1 acceptance.
The first runtime batch retained the expected diagnostic incompatibility:
`config store extraction failed: Validation` replaces the old string ending
` at runtime`. Only that expectation/comment and two matching reason literals
in config_parse_factor changed; resource/cleanup/workload and status/no-bid
assertions remain intact.

Initial identity/codec/SDK checks used tracked patch
`ee614519a8f45d959bf2fd58a83d4a9dda56b49dd6d790431945ebc800142067`.
The succeeding runtime, allocation, profile, qualification, helper and historical
binding checks used `eb508306406d09f49c349b5e6e92c8fd095d3a9da6e2ee910a8d1de82ff0c8ea`.
Later edits only imported the diagnostic type, simplified test error extraction
and made the synthetic lock-version integer explicit. Core strict Clippy passed
at `5b99c5153f2105bda8ce89f19799ec167ecef7d5055476aa1b60437e26256d27`.
Final CLI/Axum Clippy, formatting, identity and typed-validation checks passed
at `5a713433727892e168728b612c6a3ba97260e2299c22a8c014a9729b3f2499f5`.
These are full-index tracked-diff hashes over the starting commit. Subsequent
documentation does not promote earlier checks to execution at a later head.

Locked metadata has 441 package entries and 413 registry entries; every registry
block is byte-identical to the starting lock. All ten SDK entries resolve to one
official v1.1.0 source. Workspace metadata population and selected feature sets
agree, after exact SDK-source normalization, with retained earlier full metadata.
This is an advisory comparison of an historical acquisition superset, not
binary/source equivalence or final nine-root normal/build graph acceptance.

Full current-publication CI, final dependency guards and maintenance TLS source
correspondence remain pending. Earlier 25-job matrices, compiler/layout witnesses
and the two spent live refreshes retain their original scopes. No new provider,
vendor, guest, container, deployment or IAB request ran. The accepted historical
v224 exception and original failed byte comparison remain unchanged.
