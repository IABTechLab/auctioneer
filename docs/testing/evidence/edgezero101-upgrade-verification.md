# EdgeZero dependency upgrade verification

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
