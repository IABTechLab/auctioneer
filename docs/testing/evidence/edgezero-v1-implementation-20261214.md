# EdgeZero 1.0.0 Implementation Checkpoint

Date: 2026-12-14, America/Los_Angeles; execution timestamps below are retained
in UTC on 2026-12-14. Issue: [#265](https://github.com/IABTechLab/auctioneer/issues/265).
The [approved specification](../../superpowers/specs/2026-12-12-edgezero-v1-alignment-design.md)
and [implementation plan](../../superpowers/plans/2026-12-12-edgezero-v1-alignment.md)
remain the contracts. This record describes executed source-bound checkpoints,
including failures. It is not complete qualification or a provider certificate.

## Source And Execution Identity

| Input | Identity |
| --- | --- |
| Implementation PR planning base | `7459a5266efcaabaf60c07466ec16df4b69597d9` (`Plan EdgeZero 1.0.0 alignment`) |
| Earlier planning input frozen in specification section 2 | `37d3c28fafac4fff7c31a4bf267313a0f5b49671` |
| Selected SDK | Official `v1.0.0`, commit `cfcbfd2f41934176bef8f1c48b5a91a927a42e28`, tree `4e41975ec17a61c77c466490a25e59fe30a46b46` |
| Exact current lock source | `git+https://github.com/IABTechLab/edgezero?tag=v1.0.0#cfcbfd2f41934176bef8f1c48b5a91a927a42e28` |
| Current `Cargo.lock` SHA-256 | `a3ac271a22af3c076890db0d22f00d5e76522c937136f085b63043ed15462077` |
| Tool declarations | [`.tool-versions`](../../../.tool-versions) |
| Observed compiler / host | `rustc 1.98.1 (48a229cea 2026-09-01)`, `aarch64-apple-darwin`; compiler LLVM `22.1.8` |

The root coordinator executed commands through one serialized native `prf_run`
session. Implementers edited source and inspected receipts; they did not run
parallel Cargo jobs. The private `implementation-steps.tsv` records each
command, UTC time, pre-command HEAD, tracked working-diff SHA-256, exit code and
log digest. Its prefix through step 129 has SHA-256
`41cba84ad26dffd34611dfcd60dc6223da75d432676e1472f495562ada8586b0`.
Per-step logs remain private under `implementation/step-N.log`; no raw operator
configuration, path-bearing Cargo output or private diagnostics are copied here.

The completed source checkpoints are:

| Checkpoint | Commit containing the change | Executed context |
| --- | --- | --- |
| Complete SDK endpoint audit | `e4b572163e454e8c0b88b869d3bbd9f5e74ea922` | [Immutable audit](edgezero-v1-alignment-20261213.md); its old-SDK baseline results remain historical. |
| Approved strict HTTP client-IP amendment | `632a97f21d7612125e114010688312ae9210c808` | Specification amendment supersedes the audit's earlier pending proposal. |
| SDK dependency and typed-error compatibility | `6872147acb7958041f332c5a63dc0b5042542b11` | Green steps 16–20 ran before this commit, at HEAD `632a97f21d7612125e114010688312ae9210c808` plus tracked diff `9fdc2211c1aca1269f23a4d7c644c46ab7306136f7cbe211e299bfd02b655342`. |
| Strict HTTP trust and Cloudflare compatibility | `d993b2f9bdcc1d9013c3d02e3ead4da523dc2e52` | Green steps 45–55 ran at HEAD `6872147acb7958041f332c5a63dc0b5042542b11` plus tracked diff `733640e11cd2373e3839667e64059db599568323bb8e601da4eec740a82db4b8`. |
| Supervised privacy-wire worker cleanup | `caea28eb70596a3063d80175c48562d9e0a032e6` | Green steps 65–68 ran at HEAD `d993b2f9bdcc1d9013c3d02e3ead4da523dc2e52` plus tracked diff `314564533d3abce228defef691db61e409e164606c6820fc8aaf95836b12818a`. |

Task 5's precommit commands use HEAD
`caea28eb70596a3063d80175c48562d9e0a032e6` with the working diff recorded for
each command. Steps 94–112 use diff
`850dd336bbe96ae4c8182437e893797ec81e58fb1819f5cb50d2725b17763d82`.
The measured-layout assertion refresh and initial document were authored
afterward. Focused steps 115–129 tested that source and draft at tracked diff
`3dfcc2653068fbc46972c230bd4bb7bab8ba53f4d6f9ee95448b1395739bc52e`.
This prose was then refreshed with those actual results. Neither the precommit
receipts nor this record claim that a future commit containing this record has
been tested. Post-freeze results belong to the
implementation PR and private execution ledger without rewriting historical
evidence to name a later head.

The root metadata audit (step 12) found ten unique SDK packages using one release
source. The unfiltered workspace metadata includes the existing Spin `geo-kv`
closure; the AWS/celld store packages have no selected features or service
activation. Its private metadata and normal/build tree SHA-256 values are,
respectively, `fb029d4d063939742a9e9868493fc11ce78f4816b729fa5f50dd6c4383969e1b`
and `d66cd677139a4413de0c03d2ba8b6d6b53480a55d94af7e21d705b54ffc776c9`.
That workspace union is distinct from the actual default CLI artifacts below:
their Auctioneer core and SDK core feature lists are both empty, and the CLI
resource report declares `application`. No new SDK service is enabled here.

The frozen source-audit file still has SHA-256
`9b1a0a330d2cc061e80f45e2d598572ce9f8228f9cdf73dde3428f0e345c67a7`.
Frozen resource profiles, dated evidence, external captures and old-pin negative
controls were not rewritten. The reviewed root compiler/regex patches remain
in [the manifest](../../../Cargo.toml) with [their provenance](../../../vendor/README.md).

## Executed Compatibility Checkpoints

All commands below exited zero. Earlier failing controls, compile/lint retries
and their exact contexts remain in the ledger; they are not counted as passes.

| Steps | Command | Observed dispatched results |
| --- | --- | --- |
| 16 | `cargo test --locked -p auctioneer-core --lib config::runtime::tests` | 26 passed; 658 filtered. |
| 18 | `cargo test --locked -p auctioneer-core --test codec_pins` | 15 passed; none filtered. |
| 46 | `cargo test --locked -p auctioneer-core --lib handlers::auction::` | 26 passed; 662 filtered. |
| 47 | `cargo test --locked -p auctioneer-adapter-cloudflare --lib tests::` | 21 passed; none filtered. |
| 49 | `cargo test --locked -p auctioneer-core --test codec_pins --test edgezero_fanout` | 15 and 2 passed; none filtered. |
| 50 | `cargo test --locked -p auctioneer-core --lib outbound::` | 65 passed; 623 filtered. |
| 51 | `cargo test --locked -p auctioneer-core --test ingress_admission --test probe_pending_reads --test aux_routes_wrapped` | 29, 4 and 3 passed; none filtered. |
| 52 | `cargo test --locked -p auctioneer-core --features conformance-suite --test fanout_conformance --test bidder_handler_conformance --test native_bidder_onboarding` | Bidder handler: 10 passed; fanout: 35 passed; native onboarding: 8 passed, including 300 observed native privacy dispatch cases. |
| 53 | `cargo test --locked -p auctioneer-runtime --lib` | 273 passed; none filtered. |
| 54 | `cargo test --locked -p auctioneer-adapter-axum --test cancellation --test wave_transport` | 3 and 14 passed; none filtered. |
| 65 | `cargo test --locked -p auctioneer-adapter-axum --features insecure-bidders --test privacy_wire` | 1 passed; all 80 normal wire cases plus forced worker-cleanup control retained. |
| 67 | `cargo test --locked -p auctioneer-bidder --test test_isolation` | 16 passed; none filtered. |

Strict Clippy passed the core library/tests (41), Cloudflare library/tests (42)
and Axum insecure library/tests (66). Formatting checks passed at steps 20 and
68. These are checkpoint results, not the later complete feature/target matrix.

## Active Identity And Acquisition Controls

The private resource resolver now validates the manifest and its matching lock
as one pair. Current release selection and historical full-revision selection
both return a lowercase 40-hex commit. Key-presence ambiguity, missing core/SDK
populations, duplicate/missing names or sources, renamed SDK provenance, mixed
sources, unrelated repositories, selector/hash mismatches and malformed suffixes
refuse through `ResourceInput`. Current identity binds both compiled inputs and
the captured lock digest; baseline review loads both frozen Git blobs at the
same commit. Later mutable files cannot repair a frozen mismatch. The resource
record schema is unchanged.

| Step | Command / control | Actual result |
| --- | --- | --- |
| 79 | Real old `locate-pinned-sdk.sh` against the new locked graph | Exit 5; exactly-one pinned CLI/source assertion refused; fresh environment file stayed empty. |
| 82 | `cargo test --locked -p auctioneer-cli --bin auctioneer-cli bidders::resources::` before resolver replacement | Exit 101; 118 passed, 26 failed, 665 filtered; valid-pair and tagged current/baseline assertions failed after successful compilation. |
| 88 | `cargo test --locked -p auctioneer-adapter-axum --test resource_profile` | Exit 0; 15 passed, none filtered; independent manifest/lock/profile source oracle. |
| 94 | `cargo test --locked -p auctioneer-cli --bin auctioneer-cli bidders::resources::` | Exit 0; 144 passed, 0 failed, 0 ignored, 665 filtered. |
| 95 | `cargo clippy --locked -p auctioneer-cli --bin auctioneer-cli --tests -- -D warnings` | Exit 0 after correcting the strict binding-name/integer-suffix failures at step 89. Actual test source was compiled. |
| 96 | `cargo test --locked -p auctioneer-cli --bin auctioneer-cli qualification::harness::providers::` | Exit 0; 97 passed, 0 failed, 0 ignored, 712 filtered; actual complete archive and invalid explicit SDK-root controls executed. |
| 97 | `cargo test --locked -p auctioneer-cli --test qualification_harness` | Exit 0; 8 passed, none filtered. Offline/injected evidence retains hosted acceptance pending. |
| 100 | `cargo test --locked -p auctioneer-cli --test qualification_evidence` | Exit 0; 5 passed, none filtered. |
| 101 | `cargo test --locked -p auctioneer-cli --test resource_boot_parity` | Exit 0; 8 passed, none filtered; 180.19 seconds. |

Steps 83/84 passed ten bounded literal-data environment-import fixtures:
whitespace and inert shell-metacharacter paths, EOF-terminated single record,
missing/duplicate/unexpected records, relative paths, CR, embedded newline and
trailing blank record. The sentinel stayed absent; no record text was sourced
or evaluated. The private control script SHA-256 is
`9a5cd3c1b06d075c8a1bfd4140aa50411194ee312aa17032f4cdbf792a16ed85`.

The updated real locator passed at step 90. Steps 91/92 verified a fresh regular
single-record environment file, imported it with the exact approved literal
loop, checked the selected checkout's HEAD and compared both
`prepare-release.sh` and its `common.sh` against Git with replacement objects
disabled. The SDK-owned `EDGEZERO_SDK_ROOT` interface and verifier/helper byte
checks remain unchanged. This is offline acquisition/verification, not provider
execution or release signing. Final remote tag correspondence still needs its
handoff receipt.

The current provider preparation guide and example now match the typed build
plan: `auctioneer-config-data/test-harness-override`, the config-data build
owner/artifact and `AUCTIONEER__BIDDERS__DIR=WORK/bidders`. The example retains
its null safety gates and is not runnable authorization.

## Independent Native Layout Correspondence

The public resource test at steps 98/112 dispatched 13 cases: 12 passed and one
failed because the current fixed charge was 20,576 while the old independent
expectation was 20,088. Step 99's exact core owner test dispatched one case and
failed with 19,744 versus 19,256. Step 98 stopped before its other two test
binaries; steps 100/101 executed those separately. Step 110 encountered a build
prerequisite failure because a shared-cache build-script binary retained an
absolute path to the removed baseline worktree. Step 111 changed only the
current build script's mtime, preserving its bytes and incremental caches;
step 112 then reached the intended assertion failure.

The coordinator independently inspected compiler-emitted DWARF in archives
selected by Cargo `compiler-artifact` messages, rather than deriving an expected
value from `construction_costs()` or `execution_frame_bytes()`. Steps 108/109
created, verified and removed owned detached reproduction worktrees; they did
not mutate another reviewer's tree. The exact baseline also passed its core
owner test (1 case) and public resource binary (13 cases).

| Owner, bytes | Planning base `7459a526` | Dependency checkpoint `6872147a` | Current precommit source |
| --- | ---: | ---: | ---: |
| HTTP execution future | 13,920 | 14,368 | 14,408 |
| Prepared state | 4,008 | 4,008 | 4,008 |
| Funded failure | 1,040 | 1,040 | 1,040 |
| Shared budget allocation | 32 | 32 | 32 |
| Preserved source refusal-body bound | 256 | 256 | 256 |
| Owned-layout sum | 19,256 | 19,704 | 19,744 |
| Fixed construction sum, including existing 832 bytes | 20,088 | 20,536 | 20,576 |
| SDK request context, observed separately | 552 | 776 | 776 |

The native future grows by 448 bytes at the dependency/compatibility checkpoint
and by 40 bytes after the approved HTTP-handler amendment. Other listed owners
are unchanged. These are whole-future observations, not a claim that the
temporary IP string alone accounts for either delta. All three use the same
compiler and native target, with empty Auctioneer-core and SDK-core feature
lists. Cargo recompiled the baseline and dependency-checkpoint core archives;
the current invocation selected an up-to-date archive (`fresh = true`).

The private DWARF reader binds unique sizes/alignment from multiple emitted
witnesses, Cargo receipt, archive digest, source/lock identity, compiler and
reader version. Its JSON receipt SHA-256 values are:

- Baseline: `2a759bd26c91697dbe24c8f5be258e52593480af95d5779fb3b65469a5a6a49b`.
- Dependency checkpoint: `1161872ec140bafb3929023ae47a985a7c866fb96f02caf9b2016fbcc08698fd`.
- Current: `4b1c7995d1aa34030dc9ce33c902cf06b417b37ab7fcb1154e43d12913279b6b`.

The two active native-layout assertions retain their `19_160 + 96` provenance
and add the independently witnessed `448 + 40`. The production formula already
charges the actual target layout and is unchanged. No reserve, workload,
headroom, ceiling, frozen threshold or historical capture is adjusted. Native
compiler layout is not allocator, machine-stack, guest ABI, provider or combined
host/engine memory qualification.

## Final Focused Precommit Validation

All of these commands exited zero at the step 115–129 context above. Test
results below retain actual filtered counts; none were ignored. They validate
the scoped source change before the final evidence prose refresh and commit.

| Step | Command / control | Observed result |
| --- | --- | --- |
| 115 | `cargo fmt --all -- --check` | Passed. |
| 116 | `cargo test --locked -p auctioneer-core --lib auction::audit::tests` | 20 passed; 0 failed; 0 ignored; 668 filtered. |
| 117 | `cargo test --locked -p auctioneer-cli --test bidders_resources` | 13 passed; 0 failed; 0 ignored; none filtered; 17.12 seconds. |
| 118 | `cargo test --locked -p auctioneer-cli --bin auctioneer-cli bidders::resources::` | 144 passed; 0 failed; 0 ignored; 665 filtered; 13.49 seconds. |
| 119 | `cargo test --locked -p auctioneer-adapter-axum --test resource_profile` | 15 passed; none filtered; 3.49 seconds. |
| 120 | `cargo test --locked -p auctioneer-cli --bin auctioneer-cli qualification::harness::providers::` | 97 passed; 712 filtered; 6.35 seconds. |
| 121 | `cargo test --locked -p auctioneer-cli --test qualification_harness` | 8 passed; none filtered; 3.34 seconds. |
| 122 | `cargo test --locked -p auctioneer-cli --test qualification_evidence --test resource_boot_parity` | Evidence: 5 passed in 0.22 seconds; boot parity: 8 passed in 182.07 seconds; none filtered. |
| 123 | `cargo clippy --locked -p auctioneer-core --lib --tests -- -D warnings` | Passed; 24.27 seconds. |
| 124 | `cargo clippy --locked -p auctioneer-cli --bin auctioneer-cli --tests -- -D warnings` | Passed; 9.01 seconds. |
| 125 | `./scripts/check-raw-json-fixtures.sh` | `203 raw JSON fixture(s) across 56 file(s), all budgeted`. |
| 126 | `bash -n .github/workflows/scripts/test/locate-pinned-sdk.sh` | Passed syntax check. |
| 127 | Private current-document checker | 82 relative links/anchors resolved in six current documents; 35 non-executed example fences passed syntax checks; frozen audit hash preserved. |
| 128 | `python3 -m json.tool docs/testing/fixtures/provider-handlers/preparation.example.json` | Passed JSON syntax check. |
| 129 | `git diff --check` | Passed. |

## Resource And Handoff Limits

Step 102 ran `cargo run --locked -p auctioneer-cli -- bidders resources --check --all-adapters --capture-audit`
with private TOML output and exited 2: the precommit source was dirty, so the
existing clean-source guard refused it. Step 103's `--audit` run on that empty
capture also exited 2. These are refusals, not successful captures or validation.
Fresh clean postcommit capture and validation must be recorded in the PR/private
ledger; do not weaken the guard or claim those future commands ran here.

Step 104 ran `bash .github/workflows/scripts/test/reconcile-resource-fit.sh`
and exited 0. The report still has `required_fit = false` for all four adapters.
It records the release revision, current lock digest and `application` feature
with native layout substitution for guest adapters. Its precommit JSON SHA-256
is `7c3aa012f1a02480ba4fa19bacc3d28ef708ea08f05604858656f395e9df7118`.
Successful reconciliation proves exit/report correspondence, not provider fit.
Missing ingress/population/ceiling facts and Fastly's separate-stack proof stay
explicit blockers. Offline/injected provider reports retain
`deployed_handler_acceptance: pending`, `resource_qualification: not_evaluated`
and `publisher_pilot_ready: false`.

The [current proof index](../resource-proof-ownership.md) records policy
Arc/allowlist and client/request/dispatch fields; body/context/client/geo/JA4
state; default watches/channels/gates/queues with zero tasks; native sessions and
lingering close; Fastly turn/waker/backend/callback overlap; and Cloudflare pump
and Spin scheduler/geo ownership. Their physical correspondence stays with
[#50](https://github.com/IABTechLab/auctioneer/issues/50) and
[#72](https://github.com/IABTechLab/auctioneer/issues/72)–[#75](https://github.com/IABTechLab/auctioneer/issues/75).
Bounded temporary address formatting supplies no allocator certificate.

The full post-freeze feature/compiler/application-artifact matrix, guest
execution, actual Fastly/Viceroy packaging/runtime checks, hosted provider
operation and Trusted Server raw-model/engine consumer receipts are not run by
this record. The actual linked host's root patches/profile and combined fit
remain [#51](https://github.com/IABTechLab/auctioneer/issues/51)/[#76](https://github.com/IABTechLab/auctioneer/issues/76)
acceptance. No overall-ready, deployment or publisher-rollout claim is made.

## Allocation Failure And Compatibility Follow-up

The initial Task 6 candidate was clean commit
`3bd6c2ccd0a36689e1929cba19fd2dfce84688c6`. Step 158 ran
`cargo test --locked -p auctioneer-bidder -p auctioneer-exchange -p auctioneer-core --all-targets`
and exited 101 at `usersync_handler_alloc`'s empty real-App fixture: 7 passed,
1 failed, none ignored or filtered. Step 163 reproduced that failure with
`cargo test --locked -p auctioneer-core --test usersync_handler_alloc`: peak
34,964 bytes, 269 allocation calls and 54,710 cumulative bytes, against the
unchanged 34,396-byte input-aware budget. The fixed fixture allowance remains
20 KiB; the independent keyring term for this fixture is 13,916 bytes.
Step 166 ran the same focused command and environment at the exact planning
base in an owned detached worktree: 8 passed, none failed, ignored or filtered.
The required candidate failure was therefore not classified as pre-existing.

Temporary diagnostics kept the original workload, allocator delegation,
reallocation peak semantics, measurement window and assertions. An
allocation-free fixed TLS event buffer was warmed before the baseline;
disposable typed-future probes and private-file output ran only after the
original peak and cumulative snapshots. Step 182 reproduced all three original
failure counters exactly, again with 7 passed and 1 failed, none ignored or
filtered. It used the initial candidate plus temporary test-only diff
`bb0fa1072b128d7c48c3fa1af75fe974035f3e13a099c971925eb2bfd4fd79b7`;
step 184 applied the same diagnostic patch to the exact base. The typed probes
independently observed:

| Actual boxed future, bytes | Planning base | Initial candidate |
| --- | ---: | ---: |
| Generated `/getuids` handler | 12,856 | 15,992 |
| SDK `AppConfig::from_request` | 464 | 624 |

The candidate's handler box remained live at the failing peak. Its 3,136-byte
growth is an observed heap allocation, rather than an attribution from the
separate `RequestContext` layout measurement. The SDK extraction change also
removes an old 18-byte default-key clone. Step 184 passed all eight cases, none
ignored or filtered, with a warmer shared-cache population: peak 28,898,
247 calls and 48,524 cumulative bytes.
Its aggregate difference from step 182 is not assigned to SDK heap growth.
Filtered tests, `--nocapture`, probes constructed before the window, and
different lazy registry/`OnceLock` populations produced distinct measurements;
they were retained as diagnostics, not interchangeable reproductions.

The filtered `--exact --nocapture` trials at steps 169 and 171 both exited 101
with 0 passed, 1 failed and 7 filtered. Candidate/base peaks were 47,465/43,515,
with 417 calls each and 67,211/63,205 cumulative bytes. Whole-population trials
176 and 179 passed eight cases but constructed probes before the window and
measured 32,848/247/52,530; they did not reproduce the original failure. These
receipts remain diagnostic limitations rather than qualification passes.

The accepted head/base numeric traces remain private, with SHA-256 values
`aacfddd043a3bb63ea4d55e5f8b459f451a72c34b0b4f0be42e464c7351ec3c8`
and `396b6f23bcb555983b2d020945da970d1fca49c46684941dfea142cab147daa4`.
No pointer addresses, local paths or request/configuration contents are copied
here. Steps 185–187 reversed only the temporary diagnostic patch and verified
`usersync_handler_alloc.rs` byte-identical to the frozen candidate. No
diagnostic environment interface or test instrumentation remains in source.

The compatibility correction is confined to
[`handlers/aux_egress.rs`](../../../crates/auctioneer-core/src/handlers/aux_egress.rs).
Both public helpers return the existing inner future directly, removing their
redundant async forwarding frames. Their names, generic bounds and future
result stay the same. The inner async body still owns all deferred body,
grant, handler, error and deadline work; SDK metadata and shared initialization
remain in the real dispatch. No allocation gate, workload, reserve, threshold
or measurement boundary changed. One inline control covers both helpers with
borrowed, non-`Send` handlers: construction and unpolled drop perform no source
poll, handler call or handler-future poll, and release the request source and
captured owner exactly once.

These focused receipts precede this prose append. Steps 190–195 used the
initial candidate plus tracked source diff
`d86ed4d9f859024189da938a9bcb7c7984e6f40bc89df00cefc78089b8a77f25`;
steps 197–203 used the same HEAD plus
`4b81f7659e8c8dafaa6c531dc3a0aedad66d606d4e254c6293d0a3236efcd62a`.
The latter includes the test-import correction after step 193's strict Clippy
failure. The private ledger prefix through step 203 has SHA-256
`2b01cb5fd418e7d2dbe9f6c5b3435b67bfc85a51022c9cacf7c2d195af1e3442`.

| Steps | Command / control | Actual result |
| --- | --- | --- |
| 190, 198 | `cargo test --locked -p auctioneer-core --lib handlers::aux_egress::tests` | Exit 0; 14 passed, 675 filtered, none ignored, including the new lifecycle control. |
| 191 | `cargo test --locked -p auctioneer-core --test usersync_handler_alloc` | Exit 0; unchanged canonical target: 8 passed, none failed, ignored or filtered. |
| 192 | `cargo test --locked -p auctioneer-core --test aux_routes_wrapped --test aux_route_write_deadline --test ingress_admission --test probe_pending_reads --test usersync_config_lifecycle --test usersync_integrity` | Exit 0; 3, 9, 29, 4, 5 and 9 passed respectively; none ignored or filtered. |
| 193 | `cargo clippy --locked -p auctioneer-core --lib --tests -- -D warnings` | Exit 101; the new test's fully qualified `poll_fn` call violated the existing path lint. Corrected with an ordinary import. |
| 197 | `cargo fmt --all -- --check` | Exit 0. |
| 199 | `cargo clippy --locked -p auctioneer-core --lib --tests -- -D warnings` | Exit 0; 12.78 seconds. |
| 203 | `cargo test --locked -p auctioneer-core --test usersync_handler_alloc -- --show-output` | Exit 0; default parallel population and capture retained: 8 passed, none ignored or filtered. Observed empty fixture: peak 31,280, 247 calls, 50,962 cumulative bytes, within 34,396. This is a warmer population, not an executed 33,396-byte result. |

The additional serialized diagnostic used the exact command
`cargo test --locked -p auctioneer-core --test usersync_handler_alloc -- --test-threads=1 --show-output`
in both source contexts. It retained capture and all eight cases but exercised
a colder shared population:

| Step / source | Exit and dispatched results | Empty fixture: peak / calls / cumulative bytes |
| --- | --- | --- |
| 195 / correction before test-import cleanup | 101; 7 passed, 1 failed, none ignored or filtered | 45,897 / 417 / 65,643 |
| 201 / exact planning base, same command and environment | 101; 7 passed, 1 failed, none ignored or filtered | 43,515 / 417 / 63,205 |

Only this secondary serialized failure is demonstrated pre-existing. It does
not reclassify step 158's required canonical failure, and neither failed receipt
is a pass or waiver. The cold-state resource premise remains unresolved with
the existing [resource proof owners](../resource-proof-ownership.md); no limit
was relaxed to accommodate it. All owned baseline worktrees were checked and
removed; diagnostic patches were reversed before removal where installed.
No other reviewer's worktree was modified.

The source correction still requires two advisory reviews and a new frozen
candidate for the full prescribed matrix. These prior checkpoints do not test
a future commit containing this append or establish complete resource, provider
or linked-host qualification.

## Usersync Ingress And Application Precedence Follow-up

The clean candidate `a9055d8a5bb89740b00dc2f9d80d2bc97a591066` failed
step 233's
`cargo test --locked -p auctioneer-bidder -p auctioneer-exchange -p auctioneer-core --all-targets`:
exit 101, with 3,205 passed, 4 failed and 10 ignored across the test binaries
reached. Its four failures were in `usersync_precedence`. The complete focused
command `cargo test --locked -p auctioneer-core --test usersync_precedence`
reproduced 21 passed and 4 failed, none ignored or filtered, at step 236. The
same focused command at the exact planning base
`7459a5266efcaabaf60c07466ec16df4b69597d9` passed all 25 cases at step 239,
none ignored or filtered. The separate step 241 workspace invocation was
cancelled during compilation with exit 130 before any tests ran. These failed
and cancelled receipts remain failures and incomplete execution, respectively.

Source inspection identified normalized-head validation before App admission
in the target SDK; the old managed adapters already performed this validation.
Seven rows supplied a 25,000-byte host UID through the unchanged 16,384-byte
admitted header limit, so they could no longer reach their asserted application
stages through App dispatch. The
[usersync specification](../../superpowers/specs/2026-09-30-usersync-design.md)
sections 9–11 put application precedence after ingress acceptance and require
ingress failures to avoid config I/O and CORS allow headers. The candidate
failure is a cutover compatibility mismatch, not a pre-existing focused failure.

The test-only repair preserves all 14 variants from the four affected tests:
seven admitted variants remain in registered-App coverage, and the seven
oversized application assertions move beside their handlers (three
`cookie_sync`, two `setuid`, two `getuids`). They retain the original status,
body bytes/newlines, content-type presence or absence, no-store, no Set-Cookie
and credentialed CORS/Vary assertions. The valid signed stored UID is checked
present before the `getuids` opt-out pair. The invalid-GDPR cookie_sync row
still omits `account`; the other rows retain their explicit disabled or empty
account values. Existing private helpers, signing keys, capable fake bidder
roles and browser decoration supply the inline boundary.

The integration owner additionally dispatches all seven original oversized
variants through the real App, independently pinning 431, `too many header
bytes` plus newline, text/plain content type, no-store, no Set-Cookie, no CORS
allow headers and zero config/secret reads after every request. A new admitted
`getuids` pair distinguishes host opt-out from invalid UID cookie refusal.
Three benign-padding controls independently account for final CRLF and each
header name, value and separator at 16,383/16,384/16,385 bytes. The admitted
before-states retain CORS and config reads; the refusal adds no config or secret
read. The original 25,000-byte workloads, fixture caps and production code are
unchanged.

Intermediate failures are retained: step 252 exited 101 before tests with a
mixed `String`/`&str` array compile error; step 257's formatting check exited 1;
step 260's strict Clippy exited 101 for three shadowed bindings; step 268's
strict Clippy exited 101 for two decimal-literal spelling violations. The
corrections use a borrowed bidder name, formatted tuples, distinct bindings
and numerically identical independent hexadecimal literals. No lint allowance
or threshold change was introduced.

The complete inline modules at steps 264–266 ran at HEAD
`a9055d8a5bb89740b00dc2f9d80d2bc97a591066` plus tracked diff
`a4f5436f4dbd822369d7f9ff4377fc4d2b1b5c0dfcf9e68745e876b9831ea2e3`.
After the two literal-spelling corrections, steps 270–273 used the same HEAD
plus tracked diff
`6cda5ec61bd1ef1d1cc4ae1380622b3bd1e2aa53975db3a914327d95ddc0ba3c`.
These source contexts precede this evidence append and are recorded in the
private execution ledger.

| Step | Command | Actual result |
| --- | --- | --- |
| 264 | `cargo test --locked -p auctioneer-core --lib handlers::cookie_sync::tests` | Exit 0; 21 passed, 671 filtered; none failed or ignored. |
| 265 | `cargo test --locked -p auctioneer-core --lib handlers::setuid::tests` | Exit 0; 16 passed, 676 filtered; none failed or ignored. |
| 266 | `cargo test --locked -p auctioneer-core --lib handlers::getuids::tests` | Exit 0; 3 passed, 689 filtered; none failed or ignored. |
| 270 | `cargo fmt --all -- --check` | Exit 0. |
| 271 | `cargo test --locked -p auctioneer-core --test usersync_precedence` | Exit 0; 26 passed; none failed, ignored or filtered. |
| 272 | `cargo clippy --locked -p auctioneer-core --lib --tests -- -D warnings` | Exit 0; actual library and test source checked. |
| 273 | `cargo test --locked -p auctioneer-bidder --test test_isolation` | Exit 0; 16 passed; none failed, ignored or filtered. |

This append preserves the December 13 audit and the unresolved cold-state
allocation limitation above. These focused receipts do not complete the
prescribed full matrix or establish allocation, guest, provider or linked-host
consumer qualification. A new frozen candidate still requires that matrix.

## Request Context Capture Head Limits Follow-up

The clean candidate `74f1fa963eda0ced2b03968a3968e6a2577f1070` failed step
314's `cargo test --locked -p auctioneer-bidder -p auctioneer-exchange -p auctioneer-core --all-targets`:
exit 101, with 3,254 passed, one failed and ten ignored across the 114 test
summaries reached. The complete focused `usersync_routes` command reproduced
21 passed and one failed at step 315, none ignored or filtered. Step 316 added
`--no-fail-fast` to the same three-package command and completed all 154 test
summaries: 3,989 passed, one failed and 11 ignored, with none filtered. Its sole
failing target was `usersync_routes`; this diagnostic is not a passing required
matrix receipt. The exact focused command at planning base
`7459a5266efcaabaf60c07466ec16df4b69597d9` passed all 22 cases at step 318,
none ignored or filtered. The owned baseline worktree was checked clean and
removed. The candidate failure is a cutover compatibility mismatch, not a
pre-existing focused failure.

The target SDK validates normalized heads at the start of `App::dispatch_ingress`,
before admission; the old SDK endpoint did not perform this check at that App
entry point. Managed adapters already owned head validation. The extraction-only
test-support helper configured a temporary App but copied only its extraction
limits into the capture App. Capture therefore retained the SDK's 8,192-byte
request-target default instead of the existing fixture's 33 KiB target limit.
The original 32,769-byte query made a 32,778-byte `/getuids` target, which is
within that fixture limit but was refused by preliminary capture with 414
before the real configured App received it.

The correction copies the complete configured `IngressHeadLimits` tuple through
the SDK's existing getter/setter into the extraction-only capture App. It keeps
real SDK dispatch and deliberately omits Auctioneer admission on that App.
Extraction limits, injected clock, route parameters, extensions, unread body and
the distinction between unfunded capture and admitted auction capture remain
under their existing controls. No production cap, workload, public API or SDK
context/receipt construction changed.

The tests first retain an independent normalized-head acceptance check, then
send the accepted 32 KiB query through extraction-only capture and actual App
dispatch. The deliberately over-cap target retains its independent validator
refusal and additionally receives an actual App 414, literal `uri too long`
plus newline and `Cache-Control: no-store`, without passing through capture.
The route owner adds separate accepted before-states for a 32 KiB query and 32
parameters. The original 32,769-byte query and 33-parameter application refusal
assertions remain unchanged, including their original response bodies. No
expected capture, ceiling, threshold, workload or lint rule was weakened.

At step 321, only the test changes were installed: `usersync_resources` ran one
passing and one failing case; `usersync_routes` ran 21 passing and one failing
case. Both failures observed 414 where capture required 200, with no ignored or
filtered cases. The helper correction followed this executed red checkpoint.
Step 328's strict Clippy failure is retained: the new test borrowed a response
under a shadowed binding. The correction uses a distinct binding without an
allowance. Step 330's formatting check also failed and remains a failed receipt;
step 334 formatted the assertion, and steps 335–336 subsequently passed.

The private execution ledger records candidate HEAD
`74f1fa963eda0ced2b03968a3968e6a2577f1070` and the following pre-command tracked
diff SHA-256 values. These are source contexts recorded by the controller,
not hashes inferred from the private patch files:

| Steps | Tracked diff SHA-256 |
| --- | --- |
| 314–316 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` (clean candidate) |
| 321 | `a17adf48f3e94b18c40c926df691b0608bced001f8fad0ec6efeafe89ac7d576` |
| 325–328 | `5a5d994fa03e6d8f76fdf143483e7144578aa4ef6d6ca389a1a26797c0de7c3e` |
| 330–333 | `34a2a0ae22b4b77767e323c45d222b97b70c7de905e950c790ee4a7c556e150d` |
| 335–336 | `c36468089be13cd3ef1a1f68a2eec3a931e482da59c209691ebb9d0839d1f373` |

The exact-base command inside step 318 ran in its separate immutable planning-base
worktree. The focused receipts below precede this prose append. Steps 331–333
include the distinct response binding; step 334 subsequently changed only the
assertion's line wrapping.

| Steps | Command | Actual result |
| --- | --- | --- |
| 315, 318 | `cargo test --locked -p auctioneer-core --test usersync_routes` | Candidate: exit 101, 21 passed and one failed. Exact planning base: exit 0, 22 passed. None ignored or filtered. |
| 321 | `cargo test --locked -p auctioneer-core --test usersync_resources --test usersync_routes --no-fail-fast` | Exit 101; resources: one passed, one failed; routes: 21 passed, one failed. None ignored or filtered. |
| 325, 331 | `cargo test --locked -p auctioneer-core --test usersync_resources --test usersync_routes --no-fail-fast` | Each exited 0; resources: two passed; routes: 22 passed. None failed, ignored or filtered. |
| 326 | `cargo test --locked -p auctioneer-core --test config_deadline --test admission_holds_through_auction` | Exit 0; `admission_holds_through_auction`: 21 passed; `config_deadline`: ten passed. None failed, ignored or filtered. |
| 327 | `cargo test --locked -p auctioneer-core --lib test_support::config_store::tests` | Exit 0; three passed, 689 filtered; none failed or ignored. |
| 328 | `cargo clippy --locked -p auctioneer-core --lib --tests -- -D warnings` | Exit 101; the new response binding violated `shadow_reuse`. |
| 330 | `cargo fmt --all -- --check` | Exit 1; assertion line wrapping required formatting. |
| 332 | `cargo clippy --locked -p auctioneer-core --lib --tests -- -D warnings` | Exit 0; actual library and test source checked. |
| 333 | `cargo test --locked -p auctioneer-bidder --test test_isolation` | Exit 0; 16 passed; none failed, ignored or filtered. |
| 335 | `cargo fmt --all -- --check` | Exit 0. |
| 336 | `git diff --check` | Exit 0. |

This append preserves the December 13 audit and the unresolved cold-state
allocation limitation above. The failing broad run, its diagnostic continuation
and the later focused passes are distinct receipts. They do not complete the
prescribed matrix, test a future commit containing this append, establish an
allocation bound or supply guest, provider or linked-host consumer qualification.
A new frozen candidate still requires the prescribed acceptance matrix; no
target is newly declared ready.

## Active Native Envelope Correspondence Follow-up

On clean candidate `e509af826345ab547040e16a63a2e425a890c1e4`, step 386
completed the required workspace-default command with exit 101: 6,715 passed,
four failed, 19 ignored and the two prescribed producer cases filtered across
245 result summaries; four summaries had no cases. Axum's library reported
`20 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out`. Its only failures
were the four existing envelope controls reproduced below.

The broad command was:

```sh
cargo test --workspace --all-targets --no-fail-fast -- \
  --skip tests::selected_schema_source_producer_records_exact_real_dispatch_without_qualification \
  --skip tests::controlled_native_acceptance_requires_all_producers_but_never_completes_the_full_catalog
```

Step 387 independently read compiler-emitted DWARF from the core archive
already linked into that Axum test binary. It invoked no Cargo build. The
fingerprint chain selected Axum features `[]`, core features
`["insecure-bidders", "test-support"]`, and SDK-core features `["geo-kv"]`.
All ten inspected file hashes, HEAD and tracked-diff identity were stable
before/after reading. The helper SHA-256 was
`4ecaa1a2b237079aacfa3907c0293c0f4f83dd2257c7f48495b0c75742e98860`;
its JSON receipt SHA-256 was
`b3665d636f62950fe165b20d17ce52ac796fb71a46ecb75f6b548cfadfa4cc35`.

The workspace archive independently corroborated the 14,408-byte HTTP future,
4,008-byte prepared state, 1,040-byte funded failure and 32-byte shared budget
allocation, all aligned to eight bytes. With the preserved 256-byte source
refusal-body contract these sum to 19,744 owned bytes; the existing additional
832 bytes produce a 20,576-byte fixed construction charge. The SDK context
was observed separately at 776 bytes and is not another summand. The core
archive SHA-256 was
`47eacefd583b046dc5f4085706dbba693b4ec04a17497260553cd3cd31113aa4`;
the linked SDK-core archive SHA-256 was
`fcc03f5b35122fecedb1e6b0cefbc19e017e79c20e80d2e1b3b74a4afe4b0150`.
This workspace receipt is distinct from the earlier CLI/core feature-empty
receipts; their recorded source and feature identities remain unchanged.

The four tests' ten active expected-cost expressions still contained the prior
`19_160 + 96` owner term. The correction appends the independently witnessed
`448 + 40` SDK/HTTP growth inside that term, preserving every prior base
literal. Production already charges actual target layouts once to privacy
per auction, then multiplies by two admitted auctions: the total increases
by 976 bytes and the remaining margin decreases by 976 bytes. The sixteen
outbound calls do not multiply this fixed owner. The 512-node comparison
still uses current construction costs on both sides; its node cap and node
deltas remain independent. The 4 GiB row, 256 MiB headroom condition,
workloads, frozen thresholds and historical captures are unchanged.

Step 388 read the actual test binary's help, which documents multiple filters
and exact matching. Step 390 then reproduced all four failures in that same
workspace binary before applying the correction, exit 101:

```sh
target/debug/deps/auctioneer_adapter_axum-d5775fd519f79087 --exact \
  envelope::tests::selected_native_candidate_funds_the_full_baked_aux_floor \
  envelope::tests::node_growth_keeps_the_512_node_accounting_reference \
  envelope::tests::shipped_baked_budget_leaves_256_mib_headroom \
  envelope::tests::the_selected_row_names_every_funded_term
```

Its actual summary was
`FAILED. 0 passed; 4 failed; 0 ignored; 0 measured; 20 filtered out`.

Step 395's strict Axum Clippy check also failed and remains a failed receipt:
the existing SDK identity test had 104 lines against the unchanged 100-line
limit. Step 396 moves its 32-line SDK identity block verbatim into the private
`assert_sdk_identity(&Value)` test helper, called with the same profile
snapshot. All eight identity assertion sites, all 107 assertion sites in the
resource-profile file and all 15 test names remain unchanged. The envelope
file likewise retains all 148 assertion sites and 24 test names. No lint
allowance or production API was added.

The controller's pre-command source contexts all retain HEAD
`e509af826345ab547040e16a63a2e425a890c1e4`:

| Steps | Tracked diff SHA-256 |
| --- | --- |
| 386–391 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` (clean candidate; 391 applies the oracle patch) |
| 392 | `ff082ffc3327abdc0f51410c45d280afe9fb55be2a5c43b419769d8b702859fb` (before formatting) |
| 393–396 | `d519ef3bd3137a4135f3df3945e1423cdeb7233e9b8ba7d6bc8de1c2b85459f4` (formatted oracle correction; 396 applies the identity-test extraction) |
| 397–401 | `176c3c57c8b5ec34dde059a20677cfd9000047d2580cc51d976c2f7523621392` (both test-file changes) |

The focused receipts precede this evidence append:

| Steps | Command | Actual result |
| --- | --- | --- |
| 393, 398 | `cargo fmt --all -- --check` | Each exited 0. |
| 394 | `cargo test --workspace --all-targets --no-fail-fast -- envelope::tests` | Exit 0; 69 passed, none failed or ignored, 6,671 filtered across 245 summaries. Axum: 24 passed/0 filtered; Cloudflare: 15/6; Fastly: 14/1; Spin: 16/5. The other 241 harnesses executed no selected cases and supply no additional test coverage. |
| 395, 400 | `cargo clippy --locked -p auctioneer-adapter-axum --lib --tests -- -D warnings` | Before extraction: exit 101, `too_many_lines (104/100)`. After extraction: exit 0, completed the `dev` profile. |
| 399 | `cargo test --locked -p auctioneer-adapter-axum --test resource_profile` | Exit 0; `test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`. |
| 401 | `cargo clippy --workspace --all-targets -- -D warnings` | Exit 0, completed the `dev` profile. |

Step 394 preserves the workspace Cargo roots and therefore their feature
unification; it precedes the identity-test extraction. Steps 399–401 cover
the combined two-file follow-up. These precommit receipts preserve the
December 13 audit and the unresolved cold-state allocation limitation above.
They do not replace the prescribed complete matrix on a newly frozen
committed candidate or establish allocator, machine-stack, guest, provider
or linked-host consumer qualification. No target is newly declared ready.

## Fastly Guest Runtime Compatibility Follow-up

The prescribed Cargo guest controls passed at HEAD
`e581e04f84c4dd0a109a23f4ea72bc7f0722915c` plus tracked diff SHA-256
`f7e0287cb22b15d0658f31710b43ba5564cc4af6e0e53f09b9fd673d6fcb8f5c`.
That diff changes two lines: the root Viceroy declaration and its Linux CI
installer checksum. These are prior checkpoints; they do not test a future
commit containing the tool correction and this append.

The selected SDK's [immutable tool declaration](https://github.com/IABTechLab/edgezero/blob/cfcbfd2f41934176bef8f1c48b5a91a927a42e28/.tool-versions)
declares Viceroy `0.22.0`. The official release's
[changelog](https://github.com/fastly/Viceroy/blob/cbc9c97813769f44a7e12fff7745fbb33287adcf/CHANGELOG.md#L1-L5),
[hostcall implementation](https://github.com/fastly/Viceroy/blob/cbc9c97813769f44a7e12fff7745fbb33287adcf/src/wiggle_abi/compute_runtime.rs#L19-L29)
and [linker registration](https://github.com/fastly/Viceroy/blob/cbc9c97813769f44a7e12fff7745fbb33287adcf/src/linking.rs#L350)
provide the missing `fastly_compute_runtime::has_domain_inspector` import.
The [official release API](https://api.github.com/repos/fastly/Viceroy/releases/tags/v0.22.0)
reports Linux asset `viceroy_v0.22.0_linux-amd64.tar.gz`, 14,548,443 bytes,
SHA-256 `03f66f27275e8adc0c1857c4f571bd6f5ae997e38cc43760b19c6840a92b298d`.
Step 492 independently downloaded that archive and matched its size/digest to
both release metadata and the installer literal; no Linux binary was executed
or installed, and this is not a Linux CI result. Other tool declarations,
installer structure, guest fixtures, assertions, workloads and caps are unchanged.

Step 471 ran `bash .github/workflows/scripts/ci-fastly/build-test-guest.sh`
on the clean candidate and exited zero. It built the actual `wasm32-wasip1`
Fastly library-test artifact with `default` features and the unoptimized test
profile, selecting exactly one artifact through the script's Cargo receipt.
Steps 472, 476 and 496 recorded the same guest SHA-256:
`4c631bad875ef320c3777ef53486c8a31f9a78fd0f39f23e8d21225fa8fa23b4`.
Both successful controls below used that same guest. The native macOS arm64
release archive passed its official SHA-256 check at step 478, and step 487
verified the selected runtime as `viceroy 0.22.0` alongside the same declared
Cargo/compiler toolchain. Provider credentials and shell startup overrides were
removed for both Cargo commands. Local toolchain homes and paths stay in the
private ledger.

| Step | Prescribed command | Actual host result |
| --- | --- | --- |
| 488 | `cargo test -p auctioneer-adapter-fastly --test boot_logging -- --ignored` | Exit 0; 2 passed, 0 failed, 0 ignored, 1 filtered; 41.58 seconds. |
| 489 | `cargo test -p auctioneer-adapter-fastly --test manifest_health_stores -- --ignored` | Exit 0; 1 passed, 0 failed, 0 ignored, 3 filtered; 35.81 seconds. |

The unchanged [logging driver](../../../crates/auctioneer-adapter-fastly/tests/boot_logging.rs) selects 14 distinct `logging_tests::` cases:
the two explicit baked/legacy cases and
`{endpoint_boot,endpoint_dispatch,stderr_dispatch,rejected_endpoint_dispatch}_{error,off,debug}`.
The [health driver](../../../crates/auctioneer-adapter-fastly/tests/manifest_health_stores.rs) selects five distinct `health_setup_tests::` cases
across 11 fixtures: token, wrong/absent bearer, renamed entry, anonymous, omitted/malformed
policy, missing config/secret store and empty/oversized secret. Listing-only step 495
reported 34 tests/0 benchmarks and retained the exact compiled names; it executed no cases.
Thus controls 488–489 exercised 19 of 34 distinct compiled cases in 25 fresh VMs
(14 logging, 11 health). Each invocation asserts successful child exit and `1 passed`.
The other 15 compiled cases and filtered ordinary host controls get no credit from these commands.

Failures remain recorded: step 473 dispatched 0 passed/2 failed/1 filtered;
step 475 dispatched 0 passed/1 failed/3 filtered; step 481 repeated
0 passed/2 failed/1 filtered. All exited 101 with the undefined import above,
with none ignored. Malformed step 474 exited 1 before executing tests and
receives no execution credit. Direct-binary diagnostic 483 passed two host cases
with one filtered; it does not replace the prescribed Cargo commands.

Step 485 showed that `asdf env cargo` placed the Rust installation's binary
directory ahead of the private runtime and selected `viceroy 0.21.0`, explaining
why step 481 still failed after the new archive was acquired. Steps 486–487
selected the actual same toolchain binaries directly, preserved the recorded
Cargo/Rustup homes and kept the private runtime first. No test workaround or
additional runtime upgrade was needed. The passing log SHA-256 values are:

- Step 488: `0fed8b8ed330c22e7c9642c748dce005dfa7577f89c321f499041d7d297b4493`.
- Step 489: `c2be09808e0dc2404e420211fd0145bc145c3b0685e82a92f326c343940f4c4b`.

Before the tool change, clean `e581e04f` completed 17 focused/source/resource
commands (414–430), all 23 secure entrypoints (432–454), and seven workspace
commands (455, 456, 463–467), each with exit zero and verified private log hashes.
The secure three-package run (447) reported 3,990 passed/11 ignored across
154 summaries. Workspace-default (455) reported 6,719 passed/19 ignored across
245 summaries; workspace-insecure (463) reported 6,510 passed/19 ignored across
232 summaries. None failed. Each workspace run retained the two prescribed
producer-case filters; its separate schema-selection control (456/464) executed
34 passing cases with 812 filtered. Step 457 was cancelled for disk pressure
(exit 130) and is incomplete; step 459 was compilation-only, not test execution.

As of step 492, the remaining [Task 6 matrix](../../superpowers/plans/2026-12-12-edgezero-v1-alignment.md#task-6-execute-the-full-prescribed-implementation-matrix)
CLI, evidence-producer, compiler/application-artifact/schema-probe, conformance,
format/lint and cross-target selections had not run at this candidate. Remaining
vendor packaging, managed-release and consumer receipts were also unexecuted.
The resource report still has `required_fit = false` for every adapter. The
December 13 audit, historical captures and unresolved cold-state allocation
limitation above remain unchanged. A new committed tool/evidence candidate
requires fresh complete final-head validation. These local guest checks supply
no hosted acceptance, resource-fit certificate or readiness claim.

## Provider Capture Target-Identity Follow-up

The following focused green receipts ran at HEAD
`dc6bc9518502c6d466b2e20cf4a75a5647730a70` plus the uncommitted two-file
correction with tracked diff SHA-256
`2de2567b779ffce7fa6d56bb9a30eb101193b5b18cfbdf563d3a0b5952c49623`.
The evidence append follows those receipts and was not part of their input.

On clean `dc6bc951`, managed attempt 672 built the real CLI through the exact
selected SDK script (container stage 39, exit 0; Cargo reported 9m48s), prepared
the isolated fixture (42, exit 0), and completed the prescribed Fastly build
(43, exit 0; Cargo reported 3m24s). With the preparation's private target/fixture
settings, the build command was:

```sh
cargo build --offline --locked --no-default-features --message-format=json \
  --target wasm32-wasip1 --profile release \
  -p auctioneer-adapter-fastly -p auctioneer-config-data \
  --features auctioneer-config-data/test-harness-override \
  --features auctioneer-adapter-fastly/fastly
```

The real CLI's `qualify providers capture-build` then exited 2 at stage 44 with
`build_feature_missing`; managed attempt 672 exited 1 with cleanup passed.
Step 673 independently reproduced exit 2 using the same retained Linux CLI,
capture request and Cargo JSON mounted read-only in a fresh selected image.
The stage-44 error and step-673 log share SHA-256
`cc2804ee6ec385dd00d4aeee563329fe4e2eeeb4877d677ae9e8df07844b902b`.
The actual build JSON has SHA-256
`12dbfc56e4425b7215baf3c0e5af446cdb409f5fd25b6e80129d441527c453d0`.

Cargo emitted two `auctioneer_config_data` library units: the guest release unit
under `wasm32-wasip1/release` had exactly `test-harness-override`; the native
build-dependency unit under `release/deps` had no features. The selector wrongly
required the guest feature on both. Earlier private harness failures 654, 656,
658 and 670 remain separate failed receipts. Authentic image Cargo-home/cache
preflight 671 passed; no SDK script or source profile was changed for that fix.

Red step 679 ran `cargo test --locked -p auctioneer-cli --bin auctioneer-cli config_library_`
and exited 101: `FAILED. 1 passed; 2 failed; 0 ignored; 0 measured; 809 filtered out`.
Its log SHA-256 is
`e75b2fb322243c21ce0b15d59f1ba1d2bf6ddadeddaad693711ea7408a655627`.
The positive mixed-unit input was refused, while host-override-only input was
accepted without guest proof. Step 678's earlier `--lib` selection executed
zero tests with 37 filtered and supplies no regression coverage.

The correction borrows the frozen preparation, binds typed library/source
identity and every emitted library/metadata path to its guest or host roots,
and requires an actual guest unit with exactly the override feature. A proven
host unit permits only no features or exactly the override and never supplies
guest proof. Unknown, mixed, relative, traversal, wrong-target/profile paths
and extra host features refuse. The original 13 negative controls, Cargo input
caps, adapter feature/profile/freshness checks, duplicate-WASM refusal and final
path/digest checks remain intact. The existing temporary-preparation capture owner
now covers mixed units and host-only/unsafe-host refusals.

| Step | Actual command | Result |
| --- | --- | --- |
| 681 | `cargo test --locked -p auctioneer-cli --bin auctioneer-cli config_library_` | Exit 0; `ok. 7 passed; 0 failed; 0 ignored; 0 measured; 809 filtered out; finished in 0.45s`. |
| 682 | `cargo test --locked -p auctioneer-cli --bin auctioneer-cli qualification::harness::providers::` | Exit 0; `ok. 104 passed; 0 failed; 0 ignored; 0 measured; 712 filtered out; finished in 6.05s`. |
| 683 | `cargo clippy --locked -p auctioneer-cli --all-targets -- -D warnings` | Exit 0; completed the `dev` profile in 1m15s. |
| 684, 685 | `cargo fmt --all -- --check`; `git diff --check` | Each exited 0 with an empty log. |

Log SHA-256 values are 681:
`a99a54030bd5b4e4c895ef3895d91c3a2fe650ae59bd037fd382ffa76e73fa57`;
682: `f604ce27f4401dd7f28aec92c01d1033c552f7b66a1fd7dd63caece73b4a3ed8`;
683: `922b85626cbbb05a46aa6a1c676d3f9654559b831535f7b2494c13dca42cab31`.
The empty logs for 684 and 685 each hash to
`e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.

The earlier 75 Task 6 commands, local guest/vendor and dependency-graph controls,
and 25 hosted CI jobs belong only to clean `dc6bc951`; they do not validate this
correction. A new code commit requires the
complete applicable final-head matrix, vendor/managed and dependency-graph
receipts, hosted CI inspection and the actual A7 consumer receipt; those have
not run for a new candidate. The old consumer candidate is
[held](https://github.com/IABTechLab/trusted-server/pull/1651#issuecomment-7712921792).
No actual A7 or completed managed-release qualification is claimed. All four
adapters retain `required_fit = false`, with [#51](https://github.com/IABTechLab/auctioneer/issues/51)
and [#76](https://github.com/IABTechLab/auctioneer/issues/76) unresolved. The December 13
audit and earlier evidence remain unchanged.

## Cargo Promotion Ownership Follow-up

Clean candidate `115e11611c5c677f7175a4095e993b7db9810628`, tree
`29df6ab01d136ee94d66b3263412724809302bb1`, passed its 17 supplemental focused
commands (690–693, 695, 697–708): 211 test executions, 16 nonempty summaries,
zero failed/ignored and 4,069 filtered. Refused reused-output locator attempt
694 remains exit 1 and excluded; 696 separately checked the fresh literal SDK
root file. Privacy-wire's one host case requires 80 total socket requests
(16 legacy plus 64 managed) and the forced-watchdog cleanup control.

All 25 hosted jobs passed across [Tests](https://github.com/IABTechLab/auctioneer/actions/runs/49393208222),
[Format](https://github.com/IABTechLab/auctioneer/actions/runs/49393208044),
[Fastly](https://github.com/IABTechLab/auctioneer/actions/runs/49393208368),
[Cloudflare](https://github.com/IABTechLab/auctioneer/actions/runs/49393208003) and
[Spin](https://github.com/IABTechLab/auctioneer/actions/runs/49393208006).
All job pages, applicable steps, logs and routed ignored owners were inspected.
Actual Linux checkout was PR merge `e8ce9700e7ae2962e5e0d61d5ab809030d361237`,
with parents `7459a5266efcaabaf60c07466ec16df4b69597d9` and `115e11611c5c677f7175a4095e993b7db9810628`
and the same tree as the candidate. These are externally executed hosted results;
no complete local 75-command, local vendor or disposable-graph qualification is
claimed for `115e116`. They do not qualify the uncommitted correction below.

Actual Linux managed attempt 714 at clean `115e116` used the unchanged selected
SDK CLI-build script: stage 39 exited 0 (Cargo 9m26s); publish/download stages
40/41 and preparation 42 exited 0. Stage 43 exited 0 (Cargo 3m32s) using:

```sh
cargo build --offline --locked --no-default-features --message-format=json \
  --target wasm32-wasip1 --profile release \
  -p auctioneer-adapter-fastly -p auctioneer-config-data \
  --features auctioneer-config-data/test-harness-override \
  --features auctioneer-adapter-fastly/fastly
```

Stage 44's real CLI `qualify providers capture-build` exited 2 with
`artifact_identity`; attempt 714 exited 1 and its owned-container cleanup passed.
Its Cargo JSON is bound to the successful build stdout, SHA-256
`89f4d3556242e197904174f583492dd24a4a9cf35bf901f6dc9bec78c5c3ca41`.
The correctly featured release bin's primary WASM and sole internal `deps` alias
were the same inode with two links: 59,111,285 bytes, SHA-256
`5986b40fbc43a3c99d24f7713061b0095c9116f4ca0afb6188ad8483b42391b6`.
Its observed mtime was 1,797,283,542,973,452,168 ns, after the recorded build
start 1,797,283,330,340 ms; strict shared artifact I/O refused the two-link file.

Diagnostic 715 made an independent one-link copy with identical bytes and that
observed mtime, without changing the original. Fresh-image read-only reproduction
716 retained exit 2; its log and stage-44 stderr share SHA-256
`34eb705fd0a6d8ffe4803471b7c2f8a814157104d5ef051bce43c15a19f242a8`.
Read-only copy-overlay diagnostic 717 exited 0, log SHA-256
`f5eb83e90b228f598f9e54a30830eeb3c062f364516eb59549bb714c4f69f194`.
It is one-variable diagnostic evidence, not an authentic managed-release pass.
718 only read back 715's receipt. Linux ownership checks 724/725 are prerequisites,
not build, package, staging or offline-verification acceptance.

Red step 720 ran `cargo test --locked -p auctioneer-cli --bin auctioneer-cli capture_cargo_bin_promotion`
at red-only diff SHA-256
`e62fedde7d218dcda5d47a9531ef0aa00f518c754d9fe7b9606d3a0d3b54bca5`
and exited 101: `test result: FAILED. 2 passed; 2 failed; 0 ignored; 0 measured; 816 filtered out; finished in 1.31s`.
The valid pair was refused and the stale-original control got `artifact_identity`
instead of `artifact_stale`. Log SHA-256:
`a0c6bcc57f2aff1d0cb4c3795308b0dddcd7b57413aca7af57e13464946ecd64`.

The narrow Unix/Fastly correction validates completed-Cargo bin/source proof,
the exact private target/profile, sole same-inode hashed alias, ownership, header,
size and original mtime before an 8 KiB bounded copy. It synchronizes a fresh
single-link file, preserves the observed mtime, replaces only the emitted primary
path and retains the `deps` alias. The caller must close writers and own an
exclusive producer window; metadata rechecks cannot revoke open handles or turn
replacement into inode compare-and-swap. Frozen inputs, shared strict I/O,
final single-link/path/digest/freshness guards, caps and the original 13 selector
controls remain intact. Cloudflare/Spin gain no hardlink allowance.
Seven promotion controls include the four red cases plus content/replacement,
malformed-alias and header/size/start boundaries. The ctime control has a bounded
two-second wait that fails if its observable precondition is unavailable; no
actual Linux flake is claimed. Fixture `0x0800_0001_u64` is exactly 134,217,729
(128 MiB plus one), preserving the over-cap boundary without changing a ceiling.

All following precommit commands ran at HEAD `115e116` plus uncommitted source.
The evidence append was not an input. Steps 733–736 bind two-file diff SHA-256
`55280169807f3de648cb9d243cf75b26897546e27af21b862398fde3b45673cd`:

| Step | Actual command | Exit and verbatim summary |
| --- | --- | --- |
| 733 | `cargo test --locked -p auctioneer-cli --bin auctioneer-cli capture_cargo_bin_promotion` | 0; `test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 816 filtered out; finished in 1.80s` |
| 734 | `cargo test --locked -p auctioneer-cli --bin auctioneer-cli qualification::harness::providers::` | 0; `test result: ok. 111 passed; 0 failed; 0 ignored; 0 measured; 712 filtered out; finished in 6.20s` |
| 735 | `cargo test --locked -p auctioneer-cli --lib native_control::io::` | 0; `test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 19 filtered out; finished in 0.04s` |
| 736 | `cargo test --locked -p auctioneer-bidder --test test_isolation` | 0; `test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.07s` |

The earlier v2 runtime receipts 727–730 remain separate. Strict Clippy 731
exited 101 with nine policy violations; after 732's import/binding/test fixes,
737 exited 101 on one decimal-literal policy violation. Their following planned
format/diff commands did not execute. No lint allowance was added. Step 738
made only the numerically identical hexadecimal fixture correction.
Failed-log SHA-256: 731 `f4b9caf37c94e8e40225abf7c313ef60364c271e2eecdf61895b72a65534d5b8`;
737 `f104a81d028ac20ebcea6c47ecf7aa097aaac2d845917d16675e565638b4495c`.

Steps 739–742 bind final two-file diff SHA-256
`69842438f5e3d4bdd5da374d1031079e6d7339ba5e4e2d51a91d09c202924967`
and `artifacts.rs` SHA-256 `440ee439de01938ed3a22fbda95c4b9ed8d225c0d4a79b02a714f236270eea37`:

| Step | Actual command | Exit and result |
| --- | --- | --- |
| 739 | `cargo test --locked -p auctioneer-cli --bin auctioneer-cli capture_cargo_bin_promotion` | 0; `test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 816 filtered out; finished in 1.57s` |
| 740 | `cargo clippy --locked -p auctioneer-cli --all-targets -- -D warnings` | 0; completed the dev profile in 16.02s. |
| 741, 742 | `cargo fmt --all -- --check`; `git diff --check` | Each exit 0, empty log/SHA-256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Log SHA-256: 733 `b0ba88f7e4ca69206069c39a282c89ecc72e4e6933ec6d2e80a6f94822946be6`;
734 `5b240102b2b3d97a6cb0627a8229951ec756aa7489d3b0f22965bab22ac3bbf7`;
735 `f040b6a5b2f2125b46797112bbb7ec68980df400a22a898366ef8227b51aeb1f`;
736 `72e4033509436ecfea75dedb01e8755bc4ad1bd5850da2ec49f03fac7af105a7`;
739 `471e2c258a2098505580cc44e3cac5c6a4c67fe32c5f96e6aca94bb28ce37a57`;
740 `69443dcb326fdbc80362e32a1cafbebdd5deade804b89c394023fcf8110451c0`.
Overlapping focused/provider counts are executions, not unique cases.

A genuine new code commit requires fresh 17-focused and full 75-command local
validation, vendor/managed and dependency-graph receipts, hosted CI inspection
and the actual A7 consumer receipt. Those are not run for a new candidate.
The [old consumer handoff remains held](https://github.com/IABTechLab/trusted-server/pull/1651#issuecomment-7712921792).
All four `required_fit` verdicts remain false; linked-host execution and combined
fit remain with [#51](https://github.com/IABTechLab/auctioneer/issues/51) and
[#76](https://github.com/IABTechLab/auctioneer/issues/76). No completed managed
release, physical-fit certificate, approval, merge or finding resolution is claimed.

## Fastly alias identity and filesystem precision follow-up

Clean candidate `073873be29e3807e1a840a9b404a36f67e9a170e`, tree
`6ce112b37d6b99b2d53cc4f2286170553e64a7ff`, passed all 25 hosted jobs:

| Hosted workflow | Actual run | Successful jobs |
| --- | --- | --- |
| Tests | [49406481013](https://github.com/IABTechLab/auctioneer/actions/runs/49406481013) | 20 |
| Format | [49406480937](https://github.com/IABTechLab/auctioneer/actions/runs/49406480937) | 2 |
| Fastly | [49406481046](https://github.com/IABTechLab/auctioneer/actions/runs/49406481046) | 1 |
| Cloudflare | [49406481408](https://github.com/IABTechLab/auctioneer/actions/runs/49406481408) | 1 |
| Spin | [49406480986](https://github.com/IABTechLab/auctioneer/actions/runs/49406480986) | 1 |

All five were attempt-1 `pull_request` runs. Every job page and applicable step
and nonempty log was inspected; each second jobs page was empty. Actual Linux
checkout was PR merge `64111c65ddd6d474af346aa1e6c5b938582e35ff`, with parents
`7459a5266efcaabaf60c07466ec16df4b69597d9` and `073873be29e3807e1a840a9b404a36f67e9a170e`
and the candidate's exact tree. CLI execution included all seven promotion and
seven config-library regressions plus the original 13-control selector owner;
ignored cases and prescribed producer/compiler filters had their real owners.
These external results do not override the managed failure below or establish
local 17-focused, 75-command, vendor or disposable-graph acceptance at `073873be`.

Actual Linux managed attempt 754 at clean `073873be` used the selected SDK's
unchanged `build-app-cli.sh`: stage 39 exited 0 (Cargo 12m17s); publish/download
40/41 and preparation 42 exited 0. Stage 43 exited 0 (Cargo 8m45s) using:

```sh
cargo build --offline --locked --no-default-features --message-format=json \
  --target wasm32-wasip1 --profile release \
  -p auctioneer-adapter-fastly -p auctioneer-config-data \
  --features auctioneer-config-data/test-harness-override \
  --features auctioneer-adapter-fastly/fastly
```

Stage 44's actual CLI `qualify providers capture-build` exited 2 with
`artifact_identity`; outer 754 exited 1 and owned-container cleanup passed.
The completed build's Cargo JSON stdout SHA-256 is
`1873edad2693a357b65136b9443e7f90adc609d9a375dfcd6e208009667aa2b7`.
Fresh-image read-only product reproduction 755 used the retained CLI and input,
repeated exit 2, and shared stage-44 stderr SHA-256
`34eb705fd0a6d8ffe4803471b7c2f8a814157104d5ef051bce43c15a19f242a8`.
Outer 754 log SHA-256: `b8fce2a21601ef894ea9ce39cfea9c43aeb81d9722b3927e20273199a0544f64`.

Read-only standard-library diagnostic 757 exited 0, log SHA-256
`8256cda51ce72a537ffcb93673314cf6e337929b23c029ab4e8742b2b4e969d9`;
its source SHA-256 is `e12a1afbff81fa79ae9612aa30893fff217b76bdafb92c00de6ea8d8e9717325`.
Across 425 entries it found one valid hashed alias and zero directory-entry inode
hint matches. The alias's `d_ino` was 762,885,310, whereas both paths and held
file descriptors reported device 50/inode 54,559, UID 0, mode 0700, two links,
59,111,285 bytes, valid WASM header and equal stable states. Original mtime
(1,797,287,973 s, 167,181,314 ns) followed recorded build start
1,797,287,445,761 ms; ctime was (1,797,287,973 s, 368,835,980 ns).
At `073873be`, `DirEntry::ino()` therefore excluded the real alias before a
promotion could reach copying or persistence. This diagnoses inconsistent
inode namespaces on the shared mount; it is not a successful SDK/app receipt.

Correction 759 changes only candidate identity selection to no-follow
`symlink_metadata` device/inode comparison and retains the existing no-follow
open plus held-descriptor state proof. Exact-name, sole-alias, source/bin/profile/
feature, owner, mode, link, freshness, header, size, bounded-copy, digest and final
strict-I/O guards remain intact, as do the seven earlier promotion controls and
13 selector controls. The new positive control leaves an unrelated valid alias
name on a different inode unchanged while capturing the intended pair.

The following precommit checks ran at HEAD `073873be` plus one dirty source file,
before this evidence append, with diff SHA-256
`15ee0c7cdd9f8be1493cc0a552bee9f137b94bab8cd6e60b2ddf5458c6090452`
and `artifacts.rs` SHA-256 `ef16389b86225cf7463ae3aa36e89fd355351a7bafc33805d638591e60ed7fe9`:

| Step | Actual command | Exit and result |
| --- | --- | --- |
| 760 | `cargo test --locked -p auctioneer-cli --bin auctioneer-cli capture_cargo_bin_promotion` | 0; `test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 816 filtered out; finished in 1.69s` |
| 761 | `cargo test --locked -p auctioneer-cli --bin auctioneer-cli qualification::harness::providers::` | 0; `test result: ok. 112 passed; 0 failed; 0 ignored; 0 measured; 712 filtered out; finished in 6.54s` |
| 762 | `cargo clippy --locked -p auctioneer-cli --all-targets -- -D warnings` | 0; completed the dev profile in 1m19s. |
| 763, 764 | `cargo fmt --all -- --check`; `git diff --check` | Each exit 0, empty log. |

Log SHA-256: 760 `fa903e0bc54bcc261bd74aa738e4eb15fcd3019e7f4c14f0d0e6790cd95f2088`;
761 `d209e6595ede069bc8f388f67e97a724d85bec176fd8de0387a86950b3efa6a7`;
762 `14a75eeb3baf74dca09ecc3c7ff2709a32090f3ccce0185960b9ff8a857abbb7`;
763/764 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.
Overlapping focused/provider executions are not unique cases or clean-head passes.

Standard-library filesystem probes 766/767 used the same source, SHA-256
`88ff3e5495d7b7af429d02e4ed7d12d1a3cc47c52f61f7a5da26202d7ab00c2c`,
and only a new eight-byte fixture; the real failed artifact stayed mounted
read-only. Shared-host-bind probe 766 exited 1 before replacement: setting the
retained timestamp requested (1,797,287,973 s, 167,181,314 ns) but observed
(1,797,287,973 s, 0 ns), with `retained timestamp loses precision`.
Its log SHA-256 is `9bfc074dfb7fd9f54a79339208f0385a6fbe3ebfc1d6bf071e679dcd48483664`.
Container-native-storage probe 767 exited 0 and preserved that exact timestamp
and the fixture's own mtime. On device 65 its fresh 0600 single-link snapshot
had a new inode; atomic primary replacement retained one link on each file,
matching path/held-FD state, exact bytes/mtime and unchanged real failed primary.
Its log SHA-256 is `3175a7935422cabc2e99100fc0cb97113c707efcde09738d220b36f9df339492`.
These are filesystem diagnostics, not compiled-application or managed passes.
They ground capable native Linux storage for a fresh managed attempt without
weakening exact mtime guards; that native-storage harness has not run here.

A new genuine correction commit requires fresh 17-focused and full 75-command
local validation, local vendors, native-storage managed execution, dependency
graphs, hosted CI inspection and the actual A7 consumer receipt. Those new-head
gates remain pending; no completed managed release or provider readiness is claimed.
The [old consumer handoff remains held](https://github.com/IABTechLab/trusted-server/pull/1651#issuecomment-7712921792).
All four `required_fit` verdicts remain false; linked-host execution and combined
fit remain with [#51](https://github.com/IABTechLab/auctioneer/issues/51) and
[#76](https://github.com/IABTechLab/auctioneer/issues/76). No physical-fit certificate,
formal approval, merge or finding resolution is claimed. Earlier evidence and the
December 13 audit retain their original bytes.


## Fastly package directory spelling follow-up

Frozen candidate `8af3a240d65ff945adbd2314e67d839042d2ac97`, tree
`e6313b303362d5a42e6c7adef5f325b1a126a605`, passed the 17 focused commands
(779–795), 23 secure-stage commands (798–820), and seven workspace-stage
commands (824–830). The default workspace reported 6,734 passes, zero failures,
19 ignores and the two separately owned producer filters; the development
workspace reported 6,525 passes with the same ignored/filtered counts. Both
explicit schema selections ran 34 cases; config-data ran 184, transports 17,
and privacy wire one. Overlapping invocations are not unique cases. The other
45 prescribed commands and fresh local vendor/graph controls did not run at
this head before the managed failure. This is an incomplete local matrix.

Private root-verified receipt SHA-256: focused
`076af41abbd5dfba18dfd03b88ec63ca2a9bb5971ae6a634b99e317a7550d467`;
secure `f63927f90c318bc11fbb9148bde04c86fc39f77304d87d34f3f11331e3f878f3`;
workspace `97dab981b3d125cd2afe8f256e5ac043e7a1a07fadac1dd81bef5cca92bce2fc`.
A failed private preflight 796 used the wrong expected SDK environment label;
797 corrected it to the existing literal `EDGEZERO_SDK_ROOT` interface before
any of the 75 commands started. No product guard or environment alias changed.

All 25 externally executed GitHub jobs at this head passed and were inspected,
including actual steps/nonempty logs, pagination, producer/ignored owners and
artifact metadata. The actual synthetic merge checkout
`f053d00f383100675502624bc75623bb9fa7f3ff` has parents
`7459a5266efcaabaf60c07466ec16df4b69597d9` and `8af3a240d65ff945adbd2314e67d839042d2ac97`
and the same tree. These results remain separate from local execution:

| Workflow | Actual run | Successful jobs |
| --- | --- | --- |
| Tests | [49419571151](https://github.com/IABTechLab/auctioneer/actions/runs/49419571151) | 20 |
| Format | [49419571174](https://github.com/IABTechLab/auctioneer/actions/runs/49419571174) | 2 |
| Fastly | [49419571176](https://github.com/IABTechLab/auctioneer/actions/runs/49419571176) | 1 |
| Cloudflare | [49419571148](https://github.com/IABTechLab/auctioneer/actions/runs/49419571148) | 1 |
| Spin | [49419572008](https://github.com/IABTechLab/auctioneer/actions/runs/49419572008) | 1 |

The first authentic native-storage attempt 822 passed SDK CLI build,
publish/download, preparation, Fastly WASM build, capture and vendor packaging,
then failed a private global archive-cardinality assertion. Pinned Fastly
legitimately emits a manifest-named final package and a separate manifest-only
`package.tar.gz`. No SDK release, staging or final offline verification ran.
The 7,335-member failed partial export was independently content-verified;
producer quiescence and owned-container cleanup passed. Its retained archive
SHA-256 is `ea9d74cc587ac7d8560a8ad5301bec280eb03b29d1bca27023316cafeccd46f6`;
manifest `fb2d22f4ef89937d622f7477ebd9e4875a12f739345c6533392bf905e2d534b5`.

A reviewed private correction selects the exact final filename from the copied
manifest and derives the retained original-package pointer from the single
successful SDK release ledger row. It preserves intermediates, SDK bytes,
commands, profiles, caps, strict I/O, freshness and body/digest attestations.
Fourteen retained-body, 26 fictional pointer-boundary and 13 export-protocol
controls passed; these are controls, not actual SDK acceptance receipts.

Fresh authentic attempt 832 used that correction and the same exact source/SDK.
The real SDK CLI release build passed (Cargo reported 12m10s); stages 40–42
published/downloaded/prepared successfully. Actual Fastly build 43, capture 44,
vendor packaging 46 and SDK release packaging 47 each exited 0. Stage 48
`qualify providers stage-fastly` exited 2 with `release_invalid`; final offline
verification did not run. Outer 832 exited 1, log SHA-256
`65e887283fed8c6abc29dac44b468a3712f03265e60014d2e7ed5816fb5cb725`.
The complete failed partial evidence export has 7,369 members, archive SHA-256
`784e573eda6b3b27fb5a4cc2bb4c028787fc705b4c1e2c4648cc42ee075665e9`
and manifest `78cde7430f1d927db88d4de27f62be275b03335464bff0fef651fd75f081ae75`.
Independent host verification passed every exact name/type/body digest; native
PID-1 quiescence reported no remaining producers. Cleanup removed only the
owned stopped container and passed. Failure remains failure.

The actual final package is 11,258,953 bytes, SHA-256
`b38836dd38e61f7d05f811462e7fe2a655b762cd7de9cc2d05339c650076c284`.
Its TAR headers contain two directories named `auctioneer-adapter-fastly` and
`auctioneer-adapter-fastly/bin`, without trailing slashes, followed by the regular
WASM and manifest. The captured 59,111,285-byte WASM SHA-256 is
`5986b40fbc43a3c99d24f7713061b0095c9116f4ca0afb6188ad8483b42391b6`;
its manifest SHA-256 is
`c40313579b7b8984c6487d663f39976fb21ee73bfffc91805a5b45d9424b165a`.
The five SDK release body files and every metadata digest agree with the frozen
inputs; this is not a package-pointer or SDK metadata mismatch.

Read-only exact-image GNU tar probes 834/835 exited 0 and reproduced the two bare
directory names paired with `d`-prefixed verbose records; host BSD tar probes
838/839 did the same. The product verifier inferred regular type solely from a
name lacking `/`, so it refused those real directory entries. Existing complete
bundle fixtures listed only the two regular files and did not exercise this
provider representation. This identifies a product compatibility defect; no
claim that it is pre-existing follows without an exact-base reproduction.
Diagnostic log SHA-256: 834
`d335c6b1bf8cb72b74382927be2ba0adb06d0bce373ee929fda915c3670ee400`;
835 `c8520eacd0ff3e2340f97a9fce8223271e449f5d25e48f7edaefe980372dceb5`.
The private root-verified failed-run receipt SHA-256 is
`2e00c1a94c3b5a8aba9364368c11b3bca2b86846b03e1aaf311bf0b16ee615dc`.

The reviewed correction recognizes explicit directory and regular types while
requiring both selected data members to be regular and every slash-suffixed name
to be a directory. All other types, listing-count mismatches, unsafe/duplicate/
ambiguous paths, process controls, bounded reads and independent digests remain
required. It adds no public API, dependency, profile, format or cap.

The test-only RED source was HEAD `8af3a240d65ff945adbd2314e67d839042d2ac97`
plus the inline fixture/regressions: `artifacts.rs` SHA-256
`b6e2729dda75d516ed3707cbc2c2cd11e1e809475a867054c03602848929b3f2`,
diff `cfe406562433aeea9e545c7629e79a122fc728c0e30de1908a7f7f39ec935548`.
Step 842 compiled and executed all three selected tests; the bare-directory
positive failed with `release_invalid`, while slash-directory acceptance and
selected-directory/subtree refusals passed. Exit 101:

```text
test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 824 filtered out; finished in 0.04s
```

The production fix plus its 36-case type-boundary table passed all four selected
controls (845) and all 116 provider owners (846). Strict Clippy 847 then exited
101 for `clippy::byte_char_slices` in the new test fixture. Correction 848 changed
only `[b'd', b'-', b'-']` to the equivalent `*b"d--"`; no lint allowance or
production logic changed. The original failed lint log remains retained.

The final pre-append source is `artifacts.rs` SHA-256
`e57fb9d0ee52f8e2223dd0b2e69afa338540d0cde7d41ab5d5f0d5bb31aa6847`,
HEAD `8af3a240d65ff945adbd2314e67d839042d2ac97` plus diff
`e630b9c3a31177f2ad70b993816c0bdeb3b821f3050e25556e0983bce0f24524`.
These checks ran before this append, against that exact dirty source:

| Step | Actual command | Exit and result |
| --- | --- | --- |
| 849 | `cargo test --locked -p auctioneer-cli --bin auctioneer-cli fastly_package_` | 0; `test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 824 filtered out; finished in 0.03s` |
| 850 | `cargo test --locked -p auctioneer-cli --bin auctioneer-cli qualification::harness::providers::` | 0; `test result: ok. 116 passed; 0 failed; 0 ignored; 0 measured; 712 filtered out; finished in 6.47s` |
| 851 | `cargo clippy --locked -p auctioneer-cli --all-targets -- -D warnings` | 0; completed the dev profile in 22.63s. |
| 852, 853 | `cargo fmt --all -- --check`; `git diff --check` | Each exit 0, empty log. |

Log SHA-256:
842 `c061dfe440b0768903a58b8ac37cdd7f11c4526755f750809f8b281f2ee998f5`;
845 `a34069f84c9c6b87b850e902a7bbef0123634cde3d76c8ff554f18dccb5c4cdb`;
846 `54ce99ef3450072bad43d578426407c0c4c51916b6f91226330ab6f2710fecec`;
847 `3bc5c4c21db61bd80c302303bdfc4942729545b9fd7c8c356c5c3e4a0e5dd04e`;
849 `27bcaf2c63edbf337bc8e53ea9922795006077f9652025a62999cc20d691d704`;
850 `3e35d4311c8e8c26d2d05d30cf6abe1b99a0d03957b05856b8ef8dd8ec7a498b`;
851 `009ea8d14889a28adb05a844f3bb92075e009b0be68fec784f27df98c4ee58a6`;
852 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`;
853 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`;
overlapping executions are not unique cases or clean-head qualification.


A resulting new source head requires fresh focused and complete local matrix,
actual managed release/staging/offline verification, vendor/graph controls,
hosted inspection and actual A7 consumer evidence. No earlier-head receipt
qualifies it. The old consumer handoff remains held; no replacement request is
published before complete authentic managed success. All four `required_fit`
verdicts remain false; #51/#76 own linked-host execution and combined fit. No
readiness, formal approval, merge, finding resolution or physical-fit claim is
made. The preceding 71,804 bytes and December 13 audit remain unchanged.

## Review Correction: Consumer Verification Order

The approved Task 8 order remains in force: the actual Trusted Server consumer
rerun must name the final supplied Auctioneer head before implementation
acceptance/readiness or merge. The PR body and earlier CREATOR conversation
comments incorrectly claimed that the user reversed that order. Those claims
are withdrawn, not amendments to the approved plan.

The statement above that no replacement request was published is historical,
not current status. The [December 15 request](https://github.com/IABTechLab/trusted-server/pull/1651#issuecomment-7724156507)
supplied `71df1b65d647c8f029946d6ff6d03e7829bd8883`; the subsequent
[consumer adoption receipt](https://github.com/IABTechLab/trusted-server/pull/1651#issuecomment-7759087416)
names that Auctioneer source and Trusted Server
`66d02afef8b6954d53ad2cfcc2c572a1396e2799`. Its results apply only to those
recorded identities. Review repairs change the supplied source and therefore
require a replacement handoff and affected consumer rerun. A disposable graph
does not replace the actual consumer receipt.

The [correction on Trusted Server](https://github.com/IABTechLab/trusted-server/pull/1651#issuecomment-7759258729)
withdraws the inaccurate delivery-order comment. Issue #265 stays open while
the findings, fresh hosted matrix and final-head consumer receipt are pending.
Earlier evidence bytes and comments remain unchanged. This append claims no
new test result, approval, thread acceptance, physical fit or merge.

## Review Repair: Hosted Regression Checkpoint

The maintainer directly confirmed the five-source IP rule on December 16
("yes on 1"). The existing specification and plan now state the five accepted
SDK classes and preserve direct-peer, peer-fallback and raw-header refusal.
Historical captures are unchanged. Only the existing `target/` build-artifact
tree is excluded from this no-local-build repair's ownership inventory; it is
untouched and receives no cleanup eligibility from that exception.

Checkpoint `7c5402ccc561089e7569f8770ac3c834cc8e2e07` added the regression
controls before correcting the guards. GitHub Actions, not a local Cargo run,
executed the [CLI owner](https://github.com/IABTechLab/auctioneer/actions/runs/49720386428/job/153162271366)
with the unchanged command below and exited 101:

```text
$ bash .github/workflows/scripts/test/verify-cli-socket-isolation.sh full-cli
test result: ok. 37 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.01s
test result: FAILED. 826 passed; 4 failed; 3 ignored; 0 measured; 0 filtered out; finished in 36.85s
```

The four failures were the intended current-mode historical-revision refusal,
selected-regular-member descendant listing refusal, directory descendants
with intact payload digests, and split regular payloads with matching combined
digests. Current identity incorrectly returned the original revision instead
of `Err(ResourceInput)`; listing validation returned `Ok(())` instead of
`release_invalid`. Both constructed archives produced successful receipts
where refusal was expected. This confirms the extraction defect in the Linux
CI environment as well as the reviewer's separately reported BSD-tar probe.
The historical SDK positive and four consistent malformed manifest/lock pairs
passed at this checkpoint. These are RED observations, not qualification.

The correction limits Current mode to the existing exact release URL/tag,
retains original full-revision support only in Historical mode, and rejects
every listed descendant of either selected package payload before extraction,
regardless of entry type. A further literal control distinguishes `rev=` from
`tag=` even at the same release commit, so a hash-only check is insufficient.
It does not change the SDK selector, pins, limits, response formats, workload,
reservations, compiler/engine patches or CI owners. GREEN execution and the
actual final-head consumer rerun remain pending; this append makes no new
passing-suite, review-acceptance or merge claim.

The same checkpoint's hosted `cargo clippy --workspace --all-targets -- -D
warnings` separately exited 101 for `case_sensitive_file_extension_comparisons`
in the new test's `selected.ends_with(".wasm")` oracle selector. This was not
an intended RED control. The correction states each unchanged expected digest
literally in its fixture row instead of selecting it with a filename heuristic.
Every assertion and the strict lint command remain unchanged; no allowance or
case-insensitive package-name policy is introduced.

The [secure owner](https://github.com/IABTechLab/auctioneer/actions/runs/49720386428/job/153162271178)
then executed the client-IP control at the same checkpoint and exited 101:

```text
$ cargo test --locked -p auctioneer-bidder -p auctioneer-exchange -p auctioneer-core --all-targets
test handlers::auction::tests::http_client_ip::direct_peer_and_fallback_sources_never_supply_an_implicit_address ... ok
test handlers::auction::tests::http_client_ip::verified_edge_and_proxy_sources_accept_both_address_families ... FAILED
test result: FAILED. 691 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.78s
```

The assertion identified `Fastly`, with `left: None` and `right:
Some(8.8.4.123)`. This is an executed failure under the old two-source predicate,
not compilation-only or a predicted mutation result. The correction adds the
three approved variants to that synchronous positive match. It changes no
function signature, captured type, retained field, temporary type, await point,
allocation call or layout oracle; the bounded `Option<IpAddr>` and formatting
path already exist. The previous native `+40` frame witnesses remain unchanged;
no new Mac measurement or physical-fit result is claimed. The complete hosted
GREEN matrix and final-head consumer receipt must still be checked.
