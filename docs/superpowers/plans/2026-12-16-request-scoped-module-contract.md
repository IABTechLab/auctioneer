# Module Contract Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Deliver #43's corrected lifecycle contract and #69's runtime implementation together in PR #287, preserving a parallel path to 50 executable bidders on standalone and Trusted Server/Fastly.

**Architecture:** Adopt one pure auctioneer-provider owner for Bidder, RTD/enrichment, Analytics and General, preserving Bidder semantics through an isolated rename-only code checkpoint in this PR. General uses PBS-mapped typed request/response stages and the existing post-collection response pass; enrichment and post-response analytics retain their distinct approved lifetimes. Follow Tasks 5 onward for runtime implementation. The four-seam and CoreConfigRoot receipt scopes are authorized; their concrete diff still needs current-head review, and numeric funding remains a separate gate. GitHub owns status and dependencies.

**Tech Stack:** Existing Rust workspace, serde/validator, quote/syn generators, source-proof recognizers and GitHub CI; Markdown and Python standard library for bounded offline document checks. No new dependency, engine, SDK extension, workload limit, reservation or CI target is authorized.

---

## Current Review Repairs

2026-12-29: the controllers and authoring/serving admission split are
implemented. The historical checkpoint narratives below retain their original
test names, counts and results; their old temporary blanket-refusal instructions
are not the current activation contract. The current copied-core contract has
65 named cases before this repair batch. Real adapter certification and #85's
real-host acceptance are still separate gates; this does not declare a shipped
adapter ready for modules.

This same-PR repair retains all prior refusal/completion controls and the full
hosted matrix. The maintainer approved bid-local optional-metadata recovery
(unknown integer codes and empty arrays accepted; null optional values absent;
wrong types reject only that bid), explicit malformed publisher-field states
without skipping unrelated mask/reject hooks, and existing `R` as an additional
enrichment timeout-completion guard band. General's reserve stays `M+R`;
enrichment's earlier cutoff reserves `M+2R`. No new knob or default is added.

2026-12-30 maintainer decision: bid-metadata null elements project as `""` for
`adomain`/`cat` and `0` for `attr`, without changing the client bid. Add `[null]`,
mixed-list blocking, wrong-element bid-local rejection, original-bid identity
and unchanged malformed request-list controls. This does not extend coercion
to request-side blocking lists.

Complete the role-local host-read and optional-enrichment controls, atomic
finalization/refund controls, original response-tmax echo, non-vetoing response
diagnostics, account-debug warning/funding parity, terminal analytics statuses,
whole-entrypoint absent-host control and linear receiver-run preparation.
Carry their exact changed source through the existing caller recognizers and
retain final CommonSourceComplete. Bind `general/selection.rs` with the other
module model sources; preserve every original roster member.
The complete timing control goes through `derive_caller_sources`; the
impression-preservation control goes through the complete
`CallerInspection::storage_coverage_inputs` receipt, where that join is owned.
Both refresh mutated source digests and retain healthy zero/nonzero-attempt
positives. Do not add a duplicate enforcement call that masks deletion of the
original storage join.

The finite ledger's third-party review depends on `url`, `http`, `bytes`,
`idna`, `percent-encoding`, `ipnetwork`, `futures-executor`, `hashbrown`, `lru`,
`once_cell` and `serde_json` identities, not every unrelated package in Cargo.lock.
Verify each reviewed version/checksum/source, refuse
missing/duplicate/drifted entries with that package's name, and retain the full
actual lock as build identity. Historical whole-lock captures remain unchanged.
Atomic finalization additionally retains each ready call's original reservation
until the entire batch succeeds; compose its compiler-derived tuple slots into
the existing finite ledger, without a fitted reserve. General's allocation
observation must fit the independently derived Context contribution itself,
not merely the much larger full auction total. Keep the original total checks.

The current backing row is `CandidateBackingSlot = Option<CandidateBacking>`,
not the historical untagged row in the dated formulas below. Atomic module
finalization's `(BidderCall, CallReservation)` buffer overlaps its accepted
and ready buffers and is charged for both recipient roles. The native script's
actual layout includes fixed scalar timeout controls and a borrowed static
tmax assertion fragment; it does not retain request bodies or a growing log.
The additional live controls select subsets of the processed corpus, keep
the original endpoint/settings strings, and vary only inline tmax and host
answers. Wrong-type/null candidate controls add no nested candidate backing;
their finite raw reply owner uses the larger literal below. Broader decoded
storage remains charged against the unchanged installed byte/node caps.

The old scaffold names `supplied_module_policy_never_silently_falls_back_in_either_input_representation`
and `effective_policy_refuses_linked_module_activation_until_executor_is_installed`
in dated RED records below are retired. Their current owners are
`active_module_policy_never_silently_falls_back_in_either_input_representation`,
`empty_module_selection_keeps_normal_funded_execution_and_the_supplied_policy`,
and `effective_policy_accepts_linked_authoring_but_runtime_still_requires_qualification`.
No historical result line is renamed into an execution claim for a new test.

## Approved input and phase gates

Runtime scope amendment, 2026-12-18: the maintainer subsequently clarified
that #287 must include the actual implementation from #282, not merely its
documentation adoption: **"we should do implementation here too"**. This
supersedes the earlier documentation-only scope and separate rename-only PR
sequence. Retain the same worktree, branch, specification and PR; start with
the behavior-preserving owner migration in Task 5. Tasks 1-4 still govern the
contract/roadmap/backlog portion. Existing receipt/funding approvals and full
runtime acceptance are not waived. In particular, do not implement new
numeric allowances or relax #268's recognizers under a package rename.
The complete PR is now code-bearing; the earlier docs-only validation is
historical evidence only. No local Cargo/test/Clippy/proof runs are authorized:
use hosted RED/GREEN and the unchanged full GitHub matrix. Publication of
implementation checkpoints requires the maintainer's publication approval.
The later 2026-12-21 decision below permits exactly one compile-only macOS
layout capture; it does not permit local tests, Clippy or proof execution.

Amendment, 2026-12-18: #282 merged the original planning documents as
`5ef23969aa82c5d66d987a64e0b72ec7a30661b1`. Its post-merge review withdrew
the earlier approval and raised ten additional findings. The maintainer then
directed: **"use one PR for planning corrections and implementation"**. For
this #43 documentation delivery only, review the existing spec/plan corrections
and roadmap adoption together in one non-draft PR with `PRfection phase:
implementation`. This expressly replaces the separate-amendment/merge-before-
adoption sequence; do not apply the exception to runtime work or another issue.
The former same-author merge exception and hosted checks apply only to #282's
original head, not this PR. Use `Closes #43` subject to Task 4's authorization
and complete issue-reconciliation readbacks before merge. Add no second spec.

Use the [design](../specs/2026-12-16-request-scoped-module-contract-design.md)
as the single lifecycle specification. The user approved the written design
at planning commit `609c3dec5597b4334bd3c6392ef37b04fd8bbef5` by asking to
continue. That approval permits writing this plan; it is not planning-PR
approval, a merge instruction or runtime implementation authorization.

Later decisions amend that initial approval rather than pretending commit
609c3de contains the present contract:

| Decision date / record | Approved direction and scope |
| --- | --- |
| 2026-12-17; [review 6404401356](https://github.com/IABTechLab/auctioneer/pull/282#pullrequestreview-6404401356), recorded 2026-12-18 UTC | Host guarantees are implementation acceptance; #266 stays generic. Analytics follows response completion; 50 is a total with dated dashboard ranking, demand/pilot overrides and canonical/APS/alias counting. Enrichment/analytics have fail-closed recipient privacy, a protected bidder window and invocation-only remaining tmax; the exchange owns the stage seam, reuses privacy once, and rejects colliding aliases. |
| 2026-12-18 UTC; [reviews 6404609760](https://github.com/IABTechLab/auctioneer/pull/282#pullrequestreview-6404609760) and [6405442358](https://github.com/IABTechLab/auctioneer/pull/282#pullrequestreview-6405442358) | Provider structure covers all four families; the existing bidder owner moves into auctioneer-provider. General models PBS stages with typed request changes, not only the superseded two keep/reject stages. |
| 2026-12-18 UTC; direct maintainer confirmation during this repair | Use typed local General stages, activity-filtered views without a fictitious recipient vendor, fixed no-bid request rejection and bounded synchronous response hooks after collection, preserving fanout. |
| 2026-12-18 UTC; planning clarification for the three remaining review findings | Name the existing General field/activity mapping; retain Appendix E.5 for empty masks/drops rather than extending explicit General rejection to those cases. Assign #69 the specific caller-receipt amendment, post-hook limit checks and pre-invocation funding below. This is a proposed obligation, not approval to change the frozen #268 receipt. |
| 2026-12-18; direct maintainer confirmation of this planning amendment's concrete choices | Use isolated test-only discovery of the canonical fake providers, never serving discovery; compute enriched tmax at construction entry with a reviewed remaining construction/credential allowance and final dispatch fence; give General request stages the same protected bidder window, with existing deadline-expiry precedence and fail-closed capacity outcomes. No numeric allowance, runtime change or four-seam #268 receipt amendment is approved by this direction. |
| 2026-12-18; direct maintainer instruction to use one PR for planning corrections and implementation | Combine the existing spec/plan corrections with #43's documentation/roadmap adoption for review. This is a scoped exception to separate PRs and prior amendment merge, not permission to implement runtime hooks, choose numbers, amend #268's receipt, waive current-head review/CI or close #43 before reconciliation. |
| 2026-12-18; later direct maintainer clarification requiring actual runtime implementation in the same PR | Expand #287 to include #69, starting with an isolated behavior-preserving crate migration. This supersedes the earlier documentation-only/separate-PR sequencing. Concrete API, numeric funding, frozen receipt changes, host acceptance, CI, review and merge retain their explicit gates. |
| 2026-12-18 direct maintainer "continue", confirmed in REVIEWER's 2026-12-20 record | Authorize the four-seam #268 receipt amendment for processed-General, enrichment, enriched tmax and receiver-General. Scope is authorized; the concrete receipt diff still requires current-head review and every original completion/refusal obligation. |
| 2026-12-20; maintainer decision relayed by REVIEWER | Approve the separate CoreConfigRoot pin `AuctioneerAppConfig = SharedAppConfig<BidderSettings, ModulePolicy>`, its ModulePolicy binding and refusal control. This is not a fifth hook seam or approval of numeric funding. |
| 2026-12-20; direct maintainer confirmation during round-2 CREATOR repairs | Cap each of the seven module order lists at 128 entries, before per-name/Unicode-duplicate validation. Store the one policy field as `Option<Box<Modules>>` while accounting for its pointee and concurrent parse/replacement owners. This does not approve a local Cargo run or new resource reservation. |
| 2026-12-20; subsequent direct maintainer confirmation during this repair | Approve invalid-action discard/warn/continue and denied/absent/unevaluable mandatory-fact non-invocation/warn/continue. Keep engine funding/capacity/window failures fail-closed, including post-call fences and original deadline precedence. |
| 2026-12-20; subsequent direct maintainer confirmation of both channel protections | Refuse protected-reader/receiver-stage blocking-writer co-activation. Permit truthful derived analytics counts/outcomes only when that recipient is authorized for every declared protected routing domain/precision; otherwise construct no summary and perform no credential lookup or dispatch. This does not approve new numeric funding, local Cargo or merge. |
| 2026-12-21; direct maintainer `ok` following the four-choice OpenRTB/PBS comparison | Permit one compile-only macOS layout capture, no local tests/Clippy/proofs. Confirm user-only TCF guards, pre-exemption CCPA and absent-host-ceiling refusal; approve fill-only `site.content.context` with the corrected post-hook snapshot order; accept only the documented bounded routing/timing and trusted-code residuals while retaining payload/cross-request-state bans. This does not approve new funding, the whole GeneralData/analytics precision packet, current-head PR acceptance or merge. |
| Later 2026-12-21 Pacific; maintainer decisions reported by REVIEWER in [review 6454984462](https://github.com/IABTechLab/auctioneer/pull/287#pullrequestreview-6454984462) | Reported approval of the exact `df703c7` protected-view design: per-stage typed facts/hard cut, explicit write flags and owner-wide ban, per-fact analytics binding including exact-capable geo, fixed pre-General writer view, and shared construction/precision rules. Also report whole-auction fixed no-bid plus fixed operator log for missing General host capability, conditioned on the standalone all-true module answer; and review-enforced cross-stage state rather than per-stage fresh instances. This is attributed to REVIEWER, not fabricated as a direct answer here. CREATOR has requested direct confirmation before semantic implementation; test/harness corrections and numeric funding are not waived. |
| 2026-12-22 Pacific; maintainer decision reported by REVIEWER in [review 6466194990](https://github.com/IABTechLab/auctioneer/pull/287#pullrequestreview-6466194990) | A present General answer with `allow_fetch = false` skips that owner before factory/view/hook, warns and continues. RTD/analytics false refuses their work before construction/credentials/I/O. This supersedes the ignored-flag proposal; record it as reported pending direct confirmation. The written correction below enforces co-activation at policy construction, not the earlier unapproved request-time proposal; only the analytics read union excludes host-skipped owners. |
| 2026-12-22 Pacific; direct maintainer `ok` to CREATOR's explicit four-choice question, [record](https://github.com/IABTechLab/auctioneer/pull/287#issuecomment-7978648625) | Confirm the exact df703c7 protected-view packet, missing-General-host fixed no-bid/operator log, false host-fetch General skip/recipient refusal, and shared request-scoped instances under the reviewed cross-stage restrictions. This closes the direct-confirmation prerequisite below, not numeric funding, activation, full acceptance or merge. |
| 2026-12-27; direct maintainer answer to the contextual depth-criterion question | Use depth-128 preservation and unchanged refusal of already-overdeep depth-129 input, retaining independent patch-induced node/byte overflow. A flat site.content.context integer cannot create depth above three; the mapping, existing limit and previous assertions remain unchanged. |

The linked reviews record decisions relayed from the maintainer, not formal
approval of this revised head. The later runtime-scope amendment authorizes
implementation in #287, but not new numeric limits or merging without
current-head review/user gates.

Round-3 confirmations, 2026-12-21: the maintainer directly confirmed these
four choices after the source comparison. The former approval-record,
TCF-input, residual-scope and capture-permission questions are closed.
At that checkpoint the exact GeneralData bindings and conservative analytics
mapping still awaited approval. The later reported decision above covers
their design. The later direct four-choice confirmation above closes that
prerequisite. No view is activated and earlier direct decisions stay intact.

Round-4 packet corrections, 2026-12-21 Pacific: amend these same documents,
not the runtime; that checkpoint still described the concrete packet as proposed.
Specify an explicit per-stage `may_add_blocking` flag rather than deriving
writer status from absence of reads; mask-only receiver owners are not
writers. Specify the generated isolated-root forwarders, one canonical
settings-driven fake program seam and three immutable descriptors. Add the
independent unchanged-transform, SF1-unenforced, missing-role-answer and
ID-denied analytics controls below. The role-aware host method has no default
grant; missing General support is a case-(b), auction-scope activation
refusal. Cross-stage state remains subject to the existing review-enforced
typed-state ban, not a newly allowed routing flow. At that checkpoint these
were written packet repairs for REVIEWER challenge and the maintainer's
concrete packet decision, not approval of the declaration/view cutover or
numeric funding. The later direct confirmation in the decision table above
supersedes that pending decision; the approved outcome/channel rules remain
unchanged.

Round-5 corrections, 2026-12-21 Pacific: use the actual `generated_settings`
copied-core-test route, not a provider-only `execute_consumer` extension.
Keep the full view matrix inline in the private exchange builder and only
representative admitted cases in one immutable catalog. The conditional fake
program observes fact presence/precision by its allowed routing effects;
the selected receiver has one entry. The processed writer also declares a
non-writing receiver stage for the coexistence positive. Vary recipient-only
`allow_ids` for the ID oracle, not request-wide LMT. Record the later reported
host/state/design decisions without upgrading them to direct confirmation.
That checkpoint's ignored-`allow_fetch` proposal is superseded by the later
reported skip decision above. At that checkpoint direct confirmation was still
requested. The maintainer's later `ok`, recorded in the decision table, closes
that prerequisite and authorizes the declaration hard cut, now implemented.
Attribution alone was not approval; numeric funding and live acceptance remain
separate gates and are not granted by that confirmation.

Round-6 coverage correction, 2026-12-22: use the specification's one coverage
table. Privacy owns the local-formula and per-fact analytics matrices; exchange
owns the view matrix; copied-core cases cover representative composition,
all five stages and role fetch refusals. Add the two distinct child recipient
definitions forwarding to canonical fakes to the same child-only exception,
not extra per-matrix catalogs or duplicate canonical identities.
The public-exchange absent-source case belongs to that same copied module
but asserts projected body/log, not an HTTP status or a private core plan.

This plan covers [#43](https://github.com/IABTechLab/auctioneer/issues/43),
under [#22](https://github.com/IABTechLab/auctioneer/issues/22). Its implementable
outcome includes a published contract with consistent roadmap and issue scope.
The Rust work remains tracked by #69 but is delivered in this same PR.
Real analytics integrations in #86 and selected RTD connectors remain separate
sub-projects. Do not invent them or claim their capabilities are available.

Host start, completed-result retention and cancellation are acceptance for
#69's implementation in this PR, not another planning gate. #69 delivers the shared behavior,
#85 verifies composed module execution, and #266 keeps the generic Fastly
start/cutoff/result-ownership contract. #266 may complete before #69; module
instances and post-response analytics controls do not become its prerequisites.
#85 and #266 may land separately, but #69's applicable shared behavior and
acceptance must pass before this PR merges or enables modules. Do not invent a
separate approval checkpoint, capability registry or blanket bidder blocker.

Execute the documentation tasks in the owned combined #43 worktree from
updated `origin/main`, using `prf_run` and @superpowers:executing-plans. Submit
the corrected spec, this plan and roadmap as one non-draft implementation PR,
linking #282's original merge and explaining the direct combined-PR exception.
Complete advisory whole-document review, applicable documentation checks and
current-head PRfection review/approval gates on that full scope. Never execute
the tasks in the user's checkout or another cycle's worktree. The later
runtime-scope amendment adds Tasks 5 onward to this same PR; concrete API,
receipt and funding choices still require their applicable reviews.

The documentation portion changes the two dated documents and the roadmap;
approved issue-scope updates remain separate GitHub writes before its merge.
Preserve historical evidence, other worktrees and all
existing project fields. No new issue, issue type, project status, priority,
size, estimate, milestone, assignment or native dependency change is planned.

## File and remote ownership

| Path or existing record | Action and responsibility |
| --- | --- |
| `docs/superpowers/specs/2026-12-16-request-scoped-module-contract-design.md` | Correct the same existing contract in place and review its adoption in this combined PR; preserve dated decisions and do not add a parallel spec or rewrite historical evidence. |
| `docs/superpowers/plans/2026-12-16-request-scoped-module-contract.md` | This delivery plan and its future expected results. |
| `docs/roadmap.md` | Link the contract, describe the 50-bidder target and preserve current sequencing and qualification gates. Runtime owners are listed in Tasks 5 onward. |
| GitHub #43, #69 and #85 under #22 | Preserve lifecycle specification, runtime wiring and composed acceptance ownership respectively. |
| GitHub #266 | Preserve generic nonblocking start, completed-result cutoff retention beside any suspended local work and funded cleanup. No module-specific controls or #69 dependency; module instances and embedded verification stay #69/#85. |
| GitHub #86 and #98 under #23 | Preserve analytics integration and privacy acceptance ownership; do not absorb operational metrics #44/#70. |
| GitHub #11 and #113 | #11 owns the total goal and later reviewed waves; #113 owns only the finite initial wave. Record canonical counting and both-path acceptance without reassigning residual #25/#118-#121 work. |

Before any remote write, use the authenticated connector to re-read the acting
login and relevant records. This cycle uses one-account mode, `aram356`.
If connector writes are unavailable, use an explicitly matching authenticated
CLI account; never silently switch accounts. Use structured payloads or body
files, preserve unrelated issue content and read back each write. Follow the
Creator role labels and the repository's shared project policy. A `CREATOR:`
comment is not an independent review approval.

## Task 1: Publish the reviewed module contract in the roadmap

**Modify:** `docs/roadmap.md`, capability table and section 5.

- [x] **Step 1: Read the original merged planning commit and current roadmap.**
  Confirm the base includes #282 at 5ef2396 and review this PR's in-place
  corrections together with their adoption under the scoped exception. Read
  `AGENTS.md`, `CONTRIBUTING.md`, `.github/PROJECT.md` and the linked resource,
  configuration and host-boundary specifications. If contract changes outside
  this authorized documentation correction are needed, return
  to the applicable design/approval gate before widening the work.
- [x] **Step 2: Add the contract link to the Hooks and Modules capability.**
  Retain the existing scope and stable-stage dependency; append a link to
  `superpowers/specs/2026-12-16-request-scoped-module-contract-design.md`.
  Add `### Request-scoped module contract` inside section 5, using the
  following text:

```markdown
The reviewed [module lifecycle contract](superpowers/specs/2026-12-16-request-scoped-module-contract-design.md)
defines shared discovery, privacy, resources and cancellation for all four
families: bidders, RTD/enrichment, analytics and General hooks. Enrichment and
analytics have role-specific ordered activation; General has PBS-mapped
typed processed-request, bidder-request, decoded-response, all-processed
response and final-response stages with per-stage order and closed changes.
Raw HTTP/JSON entry and exit rewriting remain excluded. The existing `Bidder`
interface remains in place. The chosen pure provider
owner is `auctioneer-provider`, migrating the existing bidder crate into the same
owner. Preserve Bidder behavior and update its crate imports/dependencies,
discovery roots and consuming host evidence in the isolated, behavior-preserving
rename-only first code checkpoint under #69 in #287, before module semantics.
Preserve all
fixture attributes/bytes/digests, current CLI/config/CI/formatter/fixture-gate
path consumers and before/after test/feature/dispatch populations; dated
evidence stays byte-identical history. Use distinct
enrichment/analytics/General contracts, committed
per-provider role manifests/folders and generated discovery/settings. Core
and exchange retain orchestration and host I/O stays outside pure providers.
Discovery controls reuse the canonical fake providers with test-only role
manifests under test_support and the same scanner/renderers, producing an
isolated feature-gated harness catalog that never joins serving discovery.
Normal policy activation refuses fake names even with test support enabled.
This needs no invented real integration, duplicate fake or new test target.
Enrichment runs within the original funded auction lifetime. Analytics starts
only after response completion under an explicitly funded, bounded host-owned
post-response lifetime, carrying the same resolved recipient decision. Missing
mandatory post-response capability refuses analytics activation on that host;
an auction selecting analytics then refuses at admission with HTTP 500 before
any module or bidder runs. Auctions without analytics remain unaffected.
Later OpenRTB event requests
retain their separate host-owned lifetimes.

[#43](https://github.com/IABTechLab/auctioneer/issues/43) owns the contract,
[#69](https://github.com/IABTechLab/auctioneer/issues/69) owns executable
integration and [#85](https://github.com/IABTechLab/auctioneer/issues/85)
owns composed representative acceptance. Each implementation supplies its
own tests and qualification. Analytics integration and `reportAnalytics`
acceptance remain [#86](https://github.com/IABTechLab/auctioneer/issues/86)
and [#98](https://github.com/IABTechLab/auctioneer/issues/98); approved
enrichment mappings remain with the relevant first-party-data owners.
These planned stages are not a claim of shipped runtime support.
Local General has no recipient vendor: existing transmitUfpd,
transmitPreciseGeo and transmitTid activities for its compiled name, the
shared field classification, independent CCPA/LMT/COPPA restrictions and
host ceilings minimize its views before construction. Mandatory exact facts
are declared per stage; protected access is otherwise optional. Processed
blocking/membership changes commit before RTD and projection-charge
reservation. Separately funded receiver-local blocking runs after scrub/
legacy projection and before repeated node/depth/byte checks and schema
admission. The four-seam #268 receipt amendment for processed-General,
enrichment, enrichment tmax and bidder-request hooks is authorized, as is
the separate CoreConfigRoot ModulePolicy composition pin. The concrete
receipt diff still needs current-head review, including run_locals' pinned
run_auction prefix and the other exact-body pins; preserve all obligations.
Discover participation once, preserve per-bidder privacy denials before
processed-General, then run General/RTD, sampling and bidder cap, the single
post-hook root snapshot, supplement admission, projection charging and
materialization, in that order. Do not rebuild aliases or derive a second
receiver/impression selection. General and RTD stage/check the whole
prospective request before visibility. RTD overflow discards its patch;
the approved General invalid-action rule discards that invocation's transaction,
warns and continues on the last committed request. Receiver checks use the
same supplemented limits as scrubbing; absent limits/reservations refuse
module activation rather than relying on optional schema/credential checks.
Response hooks stay on the bounded synchronous pass after batch collection,
not per-completion fanout or per-candidate wall-clock expiry. Whole-auction
General rejection yields HTTP 200 with the request id, empty seatbid and
fixed nbr 0, omitted cur and ordinary truthful permitted metadata only.
Valid masks/drops leaving no bidders or bids retain Appendix E.5's named
no-live-bidders or live-bidders-no-bids rows, including fixed engine-owned
per-bidder warnings before dispatch and no invented upstream seatnonbid.
Hook errors/timeouts discard the complete staged invocation and continue,
with fixed engine-owned warnings and unchanged request/candidate inputs.
Aggregate hooks return masks only; the supported final stage is observation-
only, with no auction veto. Invalid staged actions discard/warn/continue;
missing mandatory facts prevent invocation with a fixed warning. These
case-(a)/(c) outcomes are maintainer-approved, not live wiring. Engine-detected
capacity/window failures retain their approved fail-closed scope; a callback
error is not such a guard failure. Valid masks add no failure warning.
The original request deadline wins on expiry; while still live, failure to
preserve the shared minimum bidder window rejects the declared General scope.
Only invoked enrichment changes outbound tmax, computed at construction
entry after RTD, less a reviewed remaining construction/credential allowance,
with a final fence immediately before send_all. An exceeded allowance or
over-advertised remaining window refuses dispatch; no late body rewrite or
second fanout path is added. Non-invoked enrichment preserves current tmax.
Scoped drops preserve valid siblings. Successful response completion permits
authorized analytics to observe that no-bid outcome. Unsupported General
I/O/raw rewriting cannot activate.
The engine still selects winners.
Module-specific progress, privacy, timing, post-response handoff and cleanup
are ordinary implementation acceptance under #69/#85, not a prerequisite for
adopting this contract. The selected Fastly host work
[#266](https://github.com/IABTechLab/auctioneer/issues/266) stays generic:
nonblocking start, completed results retained at the original cutoff beside
any suspended local work, and exact-once ownership through egress. It can
complete before #69. #85 runs module-specific embedded controls on that binding;
no dependency or separate planning checkpoint is added.
```
- [x] **Step 3: Review the existing isolation requirements beside the addition.**
  Preserve portable shared policy, host-owned services, the single validated
  operator configuration path, privacy-before-work, qualified funding,
  original deadlines, bounded failures and target-specific evidence. Do not
  duplicate the full specification or change historical capability records.
- [x] **Step 4: Check the draft.** Run the offline documentation command in
  Task 3 against the working tree and `git diff --check`. Expected: no missing
  local destinations/anchors, no whitespace errors. These are documentation
  checks; there is no meaningful product red/green test for this prose change.

## Task 2: State the 50-bidder milestone without narrowing existing gates

**Modify:** `docs/roadmap.md`, section 3 before
`### Demand-Led Waves And Remaining Closure`, and its `Updated:` date.

- [ ] **Step 1: Read the current wave, pilot and target gates.** Re-read GitHub
  #11, #108, #113, #115, #116, #117, #91, #88, #25 and #118-#121, including their native
  dependency links. Distinguish canonical executable bidder identities from
  aliases, metadata imports, selected flows and native-only implementations.
  Do not invent a fixed remaining count from those different denominators.
- [x] **Step 2: Insert the following subsection.**

```markdown
### 50-Bidder Milestone

The next bidder-coverage goal is 50 canonical executable bidders accepted
on both standalone and Trusted Server/Fastly. Aliases, imported metadata
and native-only implementations are recorded separately and do not
establish completion on both paths. This is a delivery target, not a
statement that 50 bidders are already available or provider-qualified.
This is a total that includes existing canonical bidders once both-path
acceptance passes, not 50 new bidders. Normalize the existing selected
flows before counting them: `ttd` is not another `thetradedesk`, while a
canonical `aps` implementation can count once under the same provenance
and acceptance gates. Do not assume the historical 14 flows provide 14
credits or infer a remaining count from them.

Fill open slots in the default rank order of the
[Prebid Insights Dashboard](https://prebid.org/prebid-insights-dashboard/),
starting with the initial #113 wave and continuing through later waves.
Each reviewed manifest records a dated rendered/exported snapshot, its view,
metric, filters/time range and retained reference. Map ranked entries to
canonical Prebid Server adapters in the pinned catalog; record skips when no
adapter exists. Publisher demand and pilot findings may add/reorder candidates
with a recorded reason. For this target, expressly amend the roadmap's
"No roster or popularity ranking is invented" and #11's equivalent prohibition
to permit this named ranking source. Also expressly supersede the demand-only
sentences in "2026-10-27 Post-Pilot Bidder Expansion" ("freeze a finite,
nonempty initial wave queue from demonstrated publisher demand and the
pilot's findings") and "Demand-Led Waves And Remaining Closure" ("Select
exact membership and order from demonstrated publisher requests/adoption").
For the initial #113 and later 50-target waves, dashboard rank is the default;
publisher demand/pilot findings are documented adjustments, not a competing
default order. This amendment by reference leaves the dated record unedited
and does not reprioritize residual #25 work. Preserve all acceptance and
priority gates; no ranking entries or actual roster are invented here.

[#11](https://github.com/IABTechLab/auctioneer/issues/11) owns the aggregate
goal and cumulative accepted roster. It stays open until 50 canonical bidders
pass both-path acceptance; #117's completion alone cannot close the epic.
[#113](https://github.com/IABTechLab/auctioneer/issues/113)
freezes only the finite initial post-pilot wave, with exact source identities,
branches, prerequisites and acceptance evidence. Further waves have their
own reviewed manifests and separately authorized delivery children under #11;
this adoption creates none and does not enlarge the first wave's all-family
acceptance gate. Preserve the selected
[#108](https://github.com/IABTechLab/auctioneer/issues/108) pilot gate and
the #115 implementation → #116 both-path acceptance → #117 rollout chain,
including #116's #91 embedded-equivalence prerequisite.
Residual [#25](https://github.com/IABTechLab/auctioneer/issues/25) work and
[#118](https://github.com/IABTechLab/auctioneer/issues/118)-[#121](https://github.com/IABTechLab/auctioneer/issues/121)
keep their existing scope, ordering and #117-to-#118 dependency; they are
not silently reprioritized or made owners of these next smaller waves.

Bidders supported by the current bidder interface can progress alongside
module work; only a protocol that requires enrichment acquires that
specific reviewed prerequisite. Native/Fastly prioritization does not
narrow [#88](https://github.com/IABTechLab/auctioneer/issues/88)'s common
publication gate: retiring common `native_only` restrictions still needs
positive all-implemented and alias acceptance on all four adapters,
complete catalog accounting and verified unimplemented skips. Existing
schema/resource requirements, workload limits and ceilings remain in force.
```
- [x] **Step 3: Update the roadmap's `Updated:` date to the actual edit date.**
  Retain its scope/status sentence and the existing numbered priorities;
  GitHub remains the source of active priority, status and blockers. Do not
  select bidder names, vendors or new project-field values in this change.
- [ ] **Step 4: Inspect the full diff.** In the roadmap portion, confirm only the contract reference,
  two future-scope subsections and update date changed. Confirm the new
  subsection expressly supersedes both named demand-only
  sentences as well as the ranking prohibition; do not rewrite the dated
  historical record or leave two competing initial-wave default orders.
  Run Task 3 checks, then commit `docs/roadmap.md` with
  `Adopt the module contract and 50-bidder goal`.
  Use `prf_run` for staging, checks and commit; no generated footer or trailer.

## Task 3: Validate and review the documentation delivery

**Check:** `docs/roadmap.md` and the two dated documents above.

- [ ] **Step 1: Check the complete implementation diff against its actual base.**
  Run `git diff --name-only origin/main...HEAD`, `git diff --check origin/main HEAD`
  and `git status --short`. In the documentation subset, expect exactly
  `docs/roadmap.md` and the two existing dated spec/plan files. The complete
  code-bearing diff also contains Tasks 5-10's runtime/test/consumer changes;
  inspect those separately and require the unchanged full hosted matrix.
  Expect no whitespace output and a clean worktree after commit. Before
  committing, use `git diff --check` and inspect staged/unstaged changes as
  well; the committed-diff command alone does not validate pending edits.
- [ ] **Step 2: Run this complete bounded offline check through `prf_run`.**
  It reads the three documents, ignores fenced examples, checks local files
  and explicit heading fragments, parses illustrative TOML syntax (without
  claiming runtime configuration acceptance), and reports what it checked.

```sh
python3 - <<'PY'
from pathlib import Path
import re
import tomllib
from urllib.parse import unquote, urlsplit

paths = [
    Path('docs/roadmap.md'),
    Path('docs/superpowers/specs/2026-12-16-request-scoped-module-contract-design.md'),
    Path('docs/superpowers/plans/2026-12-16-request-scoped-module-contract.md'),
]
local_count = 0
anchor_count = 0
toml_count = 0
for path in paths:
    text = path.read_text()
    for example in re.findall(r'^```toml\n(.*?)^```', text, re.M | re.S):
        tomllib.loads(example)
        toml_count += 1
    fences = re.findall(r'^```[^\n]*$', text, re.M)
    assert len(fences) % 2 == 0, f'{path}: unclosed code fence'
    prose = re.sub(r'^```.*?^```[^\n]*$', '', text, flags=re.M | re.S)
    for destination in re.findall(r'\[[^\]]+\]\(([^)]+)\)', prose):
        link = urlsplit(destination.strip('<>'))
        if link.scheme or link.netloc:
            continue
        target = path.parent / unquote(link.path) if link.path else path
        assert target.is_file(), f'{path}: missing {destination}'
        local_count += 1
        if link.fragment:
            headings = re.findall(r'^#{1,6}\s+(.+?)\s*#*$', target.read_text(), re.M)
            slugs = set()
            for heading in headings:
                slug = re.sub(r'[^\w\- ]', '', heading.lower()).replace(' ', '-')
                candidate = slug
                suffix = 0
                while candidate in slugs:
                    suffix += 1
                    candidate = f'{slug}-{suffix}'
                slugs.add(candidate)
            assert unquote(link.fragment) in slugs, f'{path}: missing anchor {destination}'
            anchor_count += 1
print(f'PASS: {len(paths)} documents; {local_count} local links; {anchor_count} anchors')
print(f'PASS TOML syntax: {toml_count} illustrative policy block; runtime acceptance not asserted')
PY
```

  Expected: exit 0 and both `PASS` lines with actual counts. This is an
  offline document check; it does not validate external URLs, Rust APIs,
  provider execution or resource fit. Inspect the rendered diff's tables,
  lists and blockquoted replacement prose manually as well.
  Dry-run both fenced roadmap additions and the capability link in a
  disposable document copy as well as checking the actual adopted roadmap.
  Run the same checker against that copy and verify the ranking subsection
  names both superseded demand-only sentences. Preserve the original dated
  record bytes. Check the upstream explicit `objectbid` and
  `impressionexpiration` anchors separately; the local-link checker does not
  validate external fragments. Treat those as documentation evidence only.
- [ ] **Step 3: Record evidence for the actual committed head.** Save the head
  SHA, exact commands, exits and actual result lines in the implementation PR.
  These document checks validate only Tasks 1-4. The complete PR now also
  contains code under the runtime-scope amendment: execute the unchanged
  hosted full matrix for each implementation head. Do not add a new CI job or
  claim the earlier docs-only check as product verification. Preserve the
  maintainer's prohibition on local Cargo/test/proof/Clippy execution.
- [ ] **Step 4: Submit and verify the implementation handoff.** Open the PR
  against the actual default branch as non-draft with `PRfection phase:
  implementation`, `Closes #43`, and links to #282's original merge, the
  corrected spec/plan and the combined-PR instruction. Read back OPEN,
  non-draft, base and exact head. Request
  independent PRfection review with a `CREATOR: ` conversation comment. Do
  not approve or resolve review threads. Complete Task 4's authorized scope
  reconciliation before merging under the Creator skill's current-head
  approval and user-decision gates.

## Task 4: Align existing issue scope and complete delivery

**Remote records:** #43, #69, #85, #86, #98, #266, #11 and #113.

- [ ] **Step 1: Confirm authorization and reviewed bytes before remote edits.**
  After implementation review, verify that existing user authorization covers
  the exact amendments below. If it does not, include them in the concrete
  implementation-merge approval request and wait for that answer before
  writing. Do not ask again when existing approval already covers them.
  Complete the readbacks before merging the PR that automatically closes #43.
  Permission to change project fields or add issues is outside this plan.
  Re-read each live issue and acting login immediately before its write.
- [ ] **Step 2: Append a single clearly identified contract addendum to each
  existing issue body, preserving all original acceptance and review gates.**
  Use heading `## Module contract alignment` for #43/#69/#85/
  #86/#98/#266, and `## 50-bidder milestone alignment` for #11/#113. Include a
  commit-pinned links to the corrected spec, plan and roadmap at the same
  reviewed combined-PR head in each addendum. During pre-merge reconciliation,
  #282's older spec is historical provenance, not the amended contract. Include
  the combined PR link so pending adoption is explicit. Use these exact scope additions:

  | Issue | Addendum text |
  | --- | --- |
  | #43 | Specify the four-family pure auctioneer-provider structure, PBS-mapped typed General stages/closed changes, local data permission, exact rejection responses, manifests/discovery/settings, all four shared fakes and the no-instance operator example. Preserve single-policy recipient privacy for enrichment/analytics, exchange-owned enrichment and bidder time, bounded post-response analytics and exact ownership. #287 includes #69's implementation, beginning with an isolated rename-only code checkpoint; #85 owns composed acceptance and generic #266 stays independent. |
  | #69 | First verify an isolated rename-only bidder-to-provider code checkpoint in #287, without module code or closing #69. Inventory/update manifests/imports, .gitattributes effective fixture attributes, captures.json active path/length/digest joins, raw-json fixture allowances, formatter ignores, CI package selectors/scripts, CLI bidder/evidence/integrity/qualification paths, config discovery/staging roots, current proof identities and actual host consumer pin/import/compatibility receipts. Preserve every payload byte/digest, historical evidence bytes, assertion and feature/dispatch population; no compatibility facade. After that checkpoint, implement pure Bidder/EnrichmentProvider/AnalyticsProvider/GeneralModule role boundaries, folder-only generated discovery, config-owned renderers/provider-owned concrete settings, borrowed validate_config, owner-local conformance/allocation/response/schema coverage and single feature-gated fake_bidder/fake_enrichment/fake_analytics/fake_general. Module keys are compiled identities, with no implementation tag or named instances. Implement the General table's five supported PBS-mapped stages and three exclusions: processed blocking/bidder masks before RTD and projection reservation, separately funded receiver-local blocking after scrub/legacy projection, decoded candidate/aggregate masks and final-response observation only, with no aggregate/final auction veto. Apply the authorized four-seam #268 amendment and separate CoreConfigRoot ModulePolicy composition pin; the concrete receipt diff still needs current-head review. Audit materialize_per_bidder, scrub_bidder_requests, run_make_requests, run_auction's processed/RTD call sites and every receipt consumer. Preserve equivalent source/refusal/completion obligations under renamed paths. Before any hook/view, fund bounded view/patch/scratch/growth/state and overlap through the last consumer in existing owners. Re-run installed RequestConstructionLimits::ensure after each committed receiver hook, enforcing existing max_nodes/MAX_CONSTRUCTION_DEPTH/max_serialized_bytes before another hook/schema/credentials/dispatch. Preserve normal engine selection and original plan/alias attribution; no raw mutation, I/O or vendor fiction. General uses transmitUfpd/transmitPreciseGeo/transmitTid for Component::General and its compiled name, shared field classifications, independent CCPA/LMT/COPPA restrictions and role/name host ceilings before construction. The manifest partitions exact mandatory/optional facts; case (c) requires non-invocation with fixed warning for missing/denied/unevaluable required General facts; denied optional facts are omitted/coarsened without copy-then-scrub. Use the existing send_all batch and single decoded charge, with qualified synchronous response hooks after collection and no per-candidate remaining-deadline gate. Callback errors/timeouts discard all of that invocation's staged changes and continue with fixed engine warnings; case (a) requires the same for invalid actions. Preserve separate engine-owned capacity/window refusal and original deadline precedence. Explicit whole-auction General rejection returns HTTP 200/id/empty seatbid/nbr 0, omitted cur and ordinary truthful permitted ext only. Empty masks/drops retain E.5's named no-live-bidders/live-bidders-no-bids rows; pre-dispatch General drops get bounded fixed engine-owned per-bidder warnings, never module text or fabricated upstream seatnonbid. Accepted terminal no-bids become analytics-eligible only after successful response completion. Implement the exchange-owned enrichment seam with one resolved authorization, co-driven pending work, protected bidder window and remaining tmax only after actual enrichment invocation. Enrichment/analytics require declared vendor/purposes/regulatory/recipient ceilings before construction/secrets/I/O. Retain fold-equal alias refusal and separately funded bounded post-response analytics with no borrowed request context, second pool, retry or queue. Supply all owner-local failure/resource/privacy/generated-input controls; no new prerequisite for #266 or #43 adoption. |
  | #85 | Use the four single feature-gated shared fakes and independent oracles. Exercise all five General stages/three excluded mappings, typed blocking atomicity/taxonomy conflict, include/exclude masks, ortb2blocking/rulesengine fit, stage ordering and disjoint RTD writes. Follow the spec's coverage table: privacy units own the complete local activity/TCF/regulatory/host and analytics-grant matrices; view-builder units own classified-field/presence/precision coverage. Compose the five named reader cases: local_general_gdpr_without_bidder_consent_reads_exact, local_general_optional_exact_observed_coarse, local_general_required_exact_denial_skips_always, local_general_required_exact_permitted_runs_always and local_general_required_exact_precision_predicate_rejects; do not give the fixed reader undeclared TID/user-keywords facts or recreate those full matrices as child catalogs. Verify post-hook node/depth/byte boundaries independently, processed/RTD commits before projection charging, zero invocation without funded view/patch/growth/state and retained receiver/alias overlap. Assert exact HTTP/id/seatbid/nbr/cur/ext for explicit whole-auction rejection and each named E.5 empty-result row, fixed engine-owned pre-dispatch warnings and no invented upstream seatnonbid; preserve truthful existing transport failures and independently valid siblings. Exercise request, receiver, candidate and aggregate failure scopes and analytics only after response completion. Preserve stable plan/deal/tie order and original batch/funding behavior with hooks disabled. With a fast valid response and cutoff-reaching sibling, run bounded hooks after normal collection and retain the fast candidate despite elapsed network time; vary completion order independently. Retain actual provider conformance/generated decoder/resource controls, isolated hosts/policy updates, slow-origin/fast-enrichment progress, protected bidder time and invocation-only tmax, alias collision/noncollision controls, and exact-once result/analytics ownership. Analytics carries the single original decision and its own bounded owner after egress; abandonment promises guest cleanup/no further dispatch, not vendor nonreceipt. Measure baseline/all-disabled/enrichment hot paths and bounded handoff/separate analytics cost, proving delayed analytics never holds response completion. Module-specific Fastly tests use generic #266 without holding its closure open. |
  | #86 | Select real analytics integrations within the bounded best-effort post-response contract. The host funds the minimal approved outcome categories/counts/duration and immutable authorization separately from released result storage, with a validated total deadline and existing shared capacity. Missing mandatory host execution/timing/funding support refuses activation. Broader fields or delivery guarantees need reviewed scope; no new queue, retry, private config store or unqualified target activation. |
  | #98 | Prove recipient vendor/purpose consent, US opt-outs, COPPA, LMT, reportAnalytics and the recipient host ceiling before construction, credentials or I/O. A GDPR-enforced request with absent activity rules and no vendor consent performs none of that work; add an independently authorized positive control and missing-identity denial. Carry the same resolved request decision into analytics after response completion without another resolution or policy-update widening. Test denied/failed delivery, response abandonment before completion, bounded post-response timeout/abandonment and exact-once recovery. Assert released guest ownership and no further dispatch, never that an already-dispatched request was not received. |
  | #266 | Preserve the generic shared start/collect/abandon contract: starting local work does not wait for it to complete; a completed result survives any suspended local work at the original cutoff and remains collectable without another network wait or repeat execution. Preserve its funded ownership through final egress and exact-once cleanup, original capacities, host-copy funding, timers and qualification. Do not assume an existing cutoff snapshot API; CompletedAuction::finish(CompletionStatus) is the existing response-completion hook, not a cutoff snapshot. This addendum is generic only; module-specific enrichment/analytics controls belong to #69/#85 and do not hold #266 open or add a native dependency. |
  | #11 | Own 50 total canonical executable bidders accepted on standalone and Trusted Server/Fastly, including qualifying existing bidders and APS once. Deduplicate ttd/thetradedesk and all aliases; imports and native-only coverage are separate. Fill open slots from dated rendered/exported Prebid Insights dashboard ranking snapshots recording view/metric/filters/time range, canonical pinned Prebid Server adapter mapping, no-adapter skips and reasons for demand/pilot additions or reorders. Apply that default to the initial and later waves, expressly amending the no-popularity-ranking prohibition for this target. Keep this epic open until 50 canonical bidders pass both-path acceptance, not merely until #117 or the initial children complete. Later reviewed smaller-wave manifests need separately authorized children. Preserve residual #25/#118-#121 scope, priorities and native edges, pilot/rollout and common four-adapter gates. |
  | #113 | Freeze only the finite initial post-pilot wave. Use the same dated dashboard rank snapshot and canonical adapter mapping, recording no-adapter skips and reasoned publisher-demand/pilot additions or reorders; this explicitly amends its demand-only selection wording. Record exact source/branches, prerequisites and independent accepted canonical baseline/remaining counts. Keep #115/#116/#117 all-family gates scoped to that initial wave and preserve #108/#91/#88 requirements. #11 owns later reviewed waves and remains open until 50 both-path accepted canonical bidders; do not count aliases/imports or subtract the historical 14 flows. |

  The following clauses are mandatory parts of those same #69/#85 addenda,
  not optional links or separate issue sections. Merge them with the table's
  text before the write:

  - #69's **four-seam #268 receipt amendment** for processed-General,
    enrichment, enrichment `tmax` computation and bidder-request hooks is
    authorized, as is the separate CoreConfigRoot ModulePolicy composition
    pin. The concrete receipt diff still needs current-head review. Update `run_locals`' complete
    `run_auction` prefix, `requested_key_writes`, `caller_handoffs` and every
    consumer without weakening the existing completion/refusal obligations.
    A receiver-window-only amendment cannot authorize the other seams.
  - Privacy owns General's activity, independent regulatory and role/name
    host-ceiling evaluation in the same owner as recipient evaluation;
    exchange owns every General stage invocation. Do not use a bidder-name
    lookup or a second evaluator for local modules.
  - #69 parses existing blocking fields into bounded typed facts before use.
    Absent `cattax` means taxonomy 1; nonempty category codes cannot be
    reinterpreted. Malformed/out-of-range fields refuse the entire affected
    patch under case (a), not partial overwrites or implicit scope rejection. Preserve OpenRTB
    `acat`/`bcat` exclusion. The spec's explicit PBS differences are the oracle.
  - Stage/check every processed-General and RTD prospective request under the
    same installed whole-request node/depth/byte limits before visibility;
    General's approved case-(a) outcome discards/warns/continues atomically, and RTD
    discards its patch and continues. Keep engine capacity/window guards separate.
    Receiver growth uses the supplemented `scoped_limits`, not the base tuple.
    Missing mandatory limits/reservations refuse modules even for bidders
    without schema or credentials. Fund all views/patches/growth/state first.
  - Add test-only role manifests beside the canonical fake owners and reuse
    scanners/renderers to emit an isolated test-support catalog. Fake names
    never enter or activate in serving discovery, even with that feature;
    ordinary builds exclude the harness. No duplicate fake, invented real
    integration or new test target closes #69. Real-provider conformance
    remains with each first selected provider's existing/future owner.
  - Apply the same validated protected bidder window to General request stages
    with or without RTD. Original deadline-expiry behavior wins; still-live
    window/capacity failure rejects the declared General scope, never skips.
    Callback errors/timeouts discard their whole transaction and continue
    with fixed warnings, not receiver/auction rejection. Aggregate returns
    only mask actions and final remains observation-only. Preserve independent
    controls for engine-owned capacity/window refusal and approved cases (a)/(c).
    Valid filters add no failure warning or invented upstream status.
  - For invoked enrichment, compute `tmax` at construction entry after RTD,
    minus reviewed remaining construction/credential allowance `R`, rounded
    down and never increased. Fence immediately before existing `send_all`;
    if `R` or the remaining-window invariant is exceeded, refuse/release the
    prepared batch through the spent-usable-budget short circuit. Never
    rewrite serialized bodies late or change non-invoked enrichment `tmax`.
    #69 reviews the values and timing proof, not this documentation adoption.
  - #85 composes the generated fake factories/settings through that isolated
    harness and proves serving exclusion. Independently vary malformed values
    for every blocking field, effective/default/conflicting taxonomy, empty
    atomic fills, `acat` exclusion, all whole-request/supplemented node/depth/
    byte edges and one beyond, role-specific all-or-nothing outcomes, missing
    owners and zero invocation when unfunded. Independently vary RTD time,
    construction, credential waits and the final fence; prove no over-advertised
    batch window and exact-once refusal cleanup. Cover General capacity,
    deadline and still-live minimum-window failures before/after dispatch,
    with/without RTD/siblings, fixed failure warnings versus filter silence,
    and exact E.5 HTTP/id/seatbid/nbr/cur/ext. Retain every original privacy,
    alias, host, post-collection timing and ownership control.
  - **Maintainer amendment, 2026-12-31:** include #286 in this same PR. Change
    the common response builder to a named constant for OpenRTB Invalid Request
    (2), with independently literal expectations in construction-deadline,
    expired-tmax, outbound-construction, sampling and GPP-section-2 response
    controls. Correct only the defective active expected JSON field; preserve
    every assertion and historical/external capture byte. Check live failures,
    empty responses and currency-filtered bids still omit `nbr`, and explicit
    General rejection remains 0. Record the client-visible correction without
    a compatibility path. Obtain hosted RED before publishing the fixing batch.

  Before appending, check for an equivalent existing addendum. If present,
  update that section only when it differs substantively; never duplicate it.
  Preserve concurrent edits by re-fetching the issue immediately before write
  and applying the addendum to that fetched body. Read back the complete body
  and verify the original acceptance/review sections remain intact.
- [ ] **Step 3: Verify existing native relationships without creating new ones.**
  Confirm #43/#69/#85 remain children of #22, #69 is blocked by #43, #85 by
  #69, #86 by #69 and #98 by #86. Confirm #11's wave children and #113's
  existing pilot dependency still exist. Check that residual #118 remains
  under #25 with its #117 prerequisite; later #11 manifests are not
  authorization to repoint that edge or move priorities. A missing or changed
  relationship is a reported reconciliation decision, not authorization for
  a guessed edge.
  No blanket #43/#69 blocker is added to bidder waves. Keep #59/#81/#94 and
  #51/#76/#266 ownership explicit without claiming their acceptance is done.
- [ ] **Step 4: Merge under the approved head guard, then record completion.**
  This is a final action after Task 10, not permission to merge before
  Tasks 5-10's runtime delivery. Once those tasks, reconciliation readbacks
  and all current-head review/check/user gates hold, merge the complete
  implementation PR and read back its merge SHA and target.
  Post a `CREATOR: ` comment on #43 naming that SHA, reviewed contract and
  downstream owners. If automatic closure occurred, verify and record it
  without reopening. Otherwise close #43 and verify CLOSED/completed. Do not
  close #22, #85, #86, #98, #266, #11 or #113. Close #69 only after verifying
  its delivered acceptance against the merged head; never on a partial
  checkpoint. Report partial remote failures
  with the exact affected issue and next action; never merge while required
  reconciliation is incomplete.

## Completion and next work

The combined cycle is complete only after Tasks 5-10's runtime delivery,
current-head acceptance and the reviewed contract/roadmap changes are merged
into the actual default branch, approved issue amendments are read back, and
delivered issue closure is verified. Pending API/funding approval keeps this
same PR open; it does not authorize a docs-only merge. Report local
documentation evidence and hosted checks separately. Only after final merge,
clean up this cycle's owned worktrees,
branches and temporary files under the Creator ownership checks; retain
anything unmerged, shared, unowned or needed by another cycle.

Runtime delivery now continues in the same PR through Tasks 5-10 below.
A rename, inactive interface or test harness alone does not close #69.
#85 verifies composed module behavior, including the selected Fastly binding;
#266 independently supplies only the generic host lifecycle/cutoff contract,
without waiting for #69 or holding up #266's separate generic delivery;
#86 selects real analytics integrations; an RTD connector needs a reviewed
concrete use case before a new child is created. #113 owns the finite
initial post-pilot wave only; #11 owns the total and subsequent separately
reviewed manifests. No selected real provider or new bidder count is delivered
by this runtime contract implementation.

## Task 5: Migrate the existing implementation owner

**Move:** `crates/auctioneer-bidder/` to `crates/auctioneer-provider/`.
**Update:** workspace/package manifests and lock, imports, current generated
source roots, CLI/reference indices, workflow selectors, attributes, fixture
allowlists, formatter exclusions and current documentation.

- [x] Inventory current consumers and the pinned historical catalog reader.
  Keep the reference commit/tree and every original capture byte unchanged.
- [x] Add a tests-first control to the existing config-data `bidder_bindings`
  target requiring exactly one provider package, no old facade and no host or
  exchange dependency in the pure implementation owner.
- [x] Publish the tests-only checkpoint after publication authorization and
  obtain hosted RED from the exact new assertion, not a compiler/setup error.
  Executed at `75035a5`, hosted job `155640781153`: `running 4 tests`;
  `test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out`.
  Only the new provider-owner assertion failed (`left: 0`, `right: 1`), exit 101.
- [x] Move the existing crate atomically; replace its package/import/current
  path references without renaming the Bidder protocol or `bidder.toml`.
  Preserve all features, targets, test bodies, assertions and fixture bytes.
  Do not create a second crate or an alias dependency for the old package.
- [x] Keep the historical Git-object reader's frozen paths unchanged. Pass its
  explicit source owner into the current data reconstruction; current builds
  have only the new owner. Compare metadata by bidder-relative path plus
  byte/digest identity, checking the complete original witness before that
  path-only comparison. Unequal bytes, missing/extra rows and conflicting
  owners must still refuse. This is historical data inspection, never a
  compatibility import, serving fallback or changed reference pin.
  Hosted source conformance at `7d9f184` executed both new controls:
  `metadata_manifest_keys_remove_only_the_explicit_source_owner_prefix ... ok`
  and `historical_format_witness_requires_its_explicit_provenance_slot ... ok`.
  That job's source/compiler test steps passed; its separate strict-Clippy
  failure and the subsequent repair remain distinct verification records.
- [x] Independently compare moved fixture bytes/effective Git attributes and
  complete source test/feature/target populations against the parent commit.
  Update only active capture index paths; preserve byte lengths/digests.
  Static relocation audit passes for all 1,236 files and effective attributes,
  902 retained payloads, active capture byte/digest joins, 17 Cargo manifests
  and all 471 lock entries. Source test attributes retain the original
  population plus two path-provenance controls. These inspections are not
  executed test/dispatch or source-proof acceptance. REVIEWER subsequently
  compared actual rename-run dispatch against base `5ef2396`: no removed
  cases, one provider-owner case added to each workspace lane, and two
  residency controls added to each ordinary/development schema replay.
- [x] Obtain hosted GREEN for `cargo test --locked -p auctioneer-config-data
  --test bidder_bindings`, the existing provider source/compiler controls and
  the unchanged full workflow matrix. Record exact outputs and head. Keep
  this behavior-preserving migration in its own commit before module changes.
  Trusted Server owners separately update their actual consumer/imports; a
  green Auctioneer build does not establish that host handoff.
  Run `50451357184`, attempt 2, completed successfully at `4d08d0e`
  (checkout `4addb23` into `5ef2396`); all six formerly cancelled jobs
  and the four original companion workflows passed. REVIEWER independently
  verified the raw logs and before/after dispatched names in
  [the original thread](https://github.com/IABTechLab/auctioneer/pull/287#discussion_r4998298970).
  Supplied schema summaries were 1,174 ordinary, 350 compiler and 321
  development cases, all with zero failures; config build failures passed
  104 cases. This closes the isolated historical gate, not runtime modules.

## Task 6: Add role-specific pure contracts and discovery

Recipient-construction implementation batch, frozen 2026-12-28: use the
same spec's exact `ModuleEndpointValidator`, `ModuleRequestSink`, transmitting
role traits/factories and minimal summary. First add pure sink controls for
no-budget/no-callback, URL refusal before body allocation, exact body cap,
commit/discard refund, sibling retention and bounded error accounting. Reuse
the original bidder tests unchanged and exercise both facades against the
same private state, rather than a second construction algorithm. Add the
canonical enrichment/analytics fakes and inline nonempty typed-input and
sealed-response controls, then generate recipient registrations/factories
from the existing discovery rows with the normal settings lifetime.
Keep the existing test targets, child build count and original resource
variants. A scaffold may expose the frozen signatures for tests-first RED,
but no module policy may activate or silently fall back while these owners,
qualified facts and live controllers remain unwired. No new number, reserve,
dependency, matcher, raw-body accessor or host I/O framework is authorized.

Construction-owner hard cut, 2026-12-28: the engine owns
`ModuleRequestConstruction`; providers receive only its borrowed
`ModuleRequestSink<'sink, 'budget>` view. Do not expose an owned, publicly
constructible sink by mutable reference to the module: whole-value replacement
could otherwise replace the captured validator or call-budget binding despite
private fields. Keep commit/discard on the original engine owner, with explicit
view delegation and no Deref/owner accessor. Add a two-owner substitution control
with different validators/budgets and verify that rebinds affect only the local
view, never the original accepted requests or budget. Reuse the confirmed
construction RED and preserve every seeded outcome; this adjacent control adds
no allocation, new capacity pool or changed numeric bound.

Generator RED, 2026-12-28: tests-first head
`a4631864736b0c54327e7e5532ece393d71808ee`, hosted secure job `162006199758`
in run `52376574931`, executed all six new `recipient_source_*` controls.
Each reached the absent registration assertion, `one COMPILED_ENRICHMENT
slice is required`, left 0 versus right 1. Actual result:
`test result: FAILED. 478 passed; 6 failed; 0 ignored; 0 measured;
0 filtered out; finished in 7.95s`, exit 101. This authorizes the real
discovery-derived registration emission, not weakening any expected entry,
field, eligibility, factory lifetime, data-access or recipient assertion.
The still-running workspace's sink/fake outcomes are not yet available;
their positive/refusal implementations remain unapplied until actual RED.
The separately observed guest/strict-lint failures are not functional RED.
Repair source layout with an ordinary sibling module, use imports and
exhaustive result branches, and retain exact sentinel payloads without a
warning allowance. Real generated-recipient forwarding and applicability
measurements still require their own actual consumer and full fixing CI.

Construction/response RED followed at that same head in workspace-default
job `162006199550`. The destination case observed `Err(AuthorityMismatch)`
instead of `Ok(())`; the exchange library reported `test result: FAILED.
418 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.71s`.
All six module-sink cases failed at their intended budget/refusal/refund
boundaries. The canonical recipient positives and independent fixed-error
cases observed `Err(Unsupported)` instead of nonempty requests, approved
patches or status. Provider reported `test result: FAILED. 1318 passed;
29 failed; 9 ignored; 0 measured; 0 filtered out; finished in 3.09s`.
The nine environmental ignores are unchanged. The whole workspace command
exited 101; no failing or unexecuted job is credited as GREEN.
Apply the original sink algorithm once in `RequestSinkState`, delegate both
facades to it, replace the two canonical fakes' Unsupported stubs with their
typed closed programs, and make the engine validator accept only the captured
canonical URL. Preserve every seeded assertion, slot/error cap, body/node/
decode seal and bidder API. No raw-response accessor or fake bidder identity
is introduced. The later real-consumer and applicability RED/GREEN gates stay
open independently of this component's confirmed failures.

**Owners:** provider `src/{enrichment,analytics,general}/`, existing config
manifest/code-generation modules, and the single runtime configuration model.

Implementation status reconciled 2026-12-29: the checked pure-contract,
declaration/discovery, generated-factory and canonical-fake items below are
delivered in `module_manifest.rs`, `module_discovery.rs`,
`module_settings_codegen.rs` and provider's role/test-support owners. The
recorded component RED/GREEN sequences remain their evidence; current
settings job `162840867662` at `3dd95f2a` additionally executes all 55 child
cases, including typed recipient wire/decode/sentinel controls and the four
finite live compositions, with zero failures. Historical "pending" passages
below describe their dated checkpoints, not the current implementation state.
The unchecked same-program protected-fact, TCF/SF1 and host-denial composition
items are not closed by that finite corpus. Final current-head lint, source
completion, full CI and independent review remain separate requirements.

Review-repair checkpoint, 2026-12-20: merged current main `00aba71` through
`d556708`, including its active dependency-upgrade plan. Tests-first commit
`c644406` strengthens all twelve declaration-refusal rows to exact errors,
declares the reserved test feature in the fixture, uses a valid symlink target,
adds independent executable/reference, recipient and transport refusals,
matches the compiled-policy module error exactly, and pins sticky first-error
precedence after an overlength call. No production guard changed there.

The same checkpoint adds null to the actual module-settings consumer. Hosted
job `156482854730`, command
`bash .github/workflows/scripts/test/verify-schema-compiler-conformance.sh settings`,
failed at that consumer with `known module entries and fields retain strict
object/type/ref bounds: ModulePolicy(<redacted>)` and `test result: FAILED.
24 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 515.01s`,
exit 101. The subsequent fix uses a non-null decoder with the same secret-
reference validator and fixed diagnostic; the existing nullable bidder decoder
and all consumer assertions remain unchanged. Hosted GREEN is still required.
The separate Clippy diagnostic on a long test type path is repaired with an
ordinary import, not an allowance.

The initial checkpoint used allocation-free exclusion and quadratic
intersection. Review repair, 2026-12-31: replace that intersection with an
equally sized caller-funded work mask; no legacy single-mask constructor is
retained. Response selection validates sparse ascending scopes by binary
search and uses a separately charged population-sized work mask. The finite
ledger includes both workspaces, not an assumption of spare reserve. This is
not physical adapter certification.

Review acceptance repairs, 2026-12-31: keep the existing fake-only settings
consumer and its exact original dispatch roster. Add authoring timing
boundaries, live wire outcomes and production HTTP-egress rendering of those
completed outcomes. Refusal-only test-support controls may select an engine
stage/receiver for one future poll, restoring prior state on return, unwind
and cancellation. They add no operator setting, Context field, qualification
bypass or normal-build fault path, and a callback-returned capacity error
must remain distinct. Post-dispatch refusal controls retain the correct
receiver/auction scope and compare every fixed warning/body field; ordinary
valid all-drop masks remain warning-free controls. Hosted execution, not
these implementation notes, is still required before acceptance is checked.

The PBS failure-rule subcases, module-list count constraint and out-of-line
policy/layout review now has direct maintainer approval of a 128-entry
per-list cap and an out-of-line Box field, with pointee accounting. Do not
invent other numbers, claim a non-GNU witness or run local Cargo without
the separate narrow capture exception. The isolated rename checkpoint's
historical run completed successfully in attempt 2 at its exact head, as
recorded in Task 5. Its verification obligation is closed; no final-head
substitute or scope amendment was used.

Maintainer scope extension, 2026-12-19; concrete proposal dated 2026-12-20 UTC:
finish one minimal contextual enrichment mapping and typed protected-data
General request views in this same PR. Amend/review the existing spec rather
than introducing a second contract. The contextual mapping now has direct
approval dated 2026-12-21. The
protected GeneralData design had only the separately reported approval at
that checkpoint. The maintainer's later direct confirmation in the decision
table above closed that prerequisite; all implementation/funding gates remain
explicit and unchanged.

Advisory document review, 2026-12-20 UTC: mapping, privacy/binding and
internal-consistency re-reviews found no remaining concrete blocker after
clarifying normalized-domain provenance, commit-before-grouping, shared
COPPA Geo/IP behavior and receiver-bound precision. The proposed blocking-
string restriction is owner-wide, including inactive stages. These were
read-only advisory reviews, not maintainer approval or executed product
evidence. Bounded document checks passed for 3 documents, 37 local links,
11 anchors and 13 tables; the authoring check passed for 4 guides and 8
documented Cargo commands without executing those commands.

- [x] Obtain direct approval of the existing spec's `site.content.context`
  fill-only mapping, including the corrected post-hook snapshot sentence.
  Confirmed 2026-12-21 after the OpenRTB/PBS comparison; implementation,
  tests-first controls, privacy/funding and full CI remain required.
- [x] Record REVIEWER's report of written-contract review and maintainer
  approval of the exact `df703c7` `GeneralData` design, with its scope and
  attribution in the decision table above. This records the report, not
  direct confirmation, runtime implementation or whole-PR approval.
- [x] Obtain direct confirmation of the approval and later host-skip reports
  before the semantic cutover. Confirmed by the maintainer's `ok`, recorded
  above on 2026-12-22 Pacific; this is not runtime or full-PR acceptance.
- [x] Review policy-time co-activation and the
  separate host-skip analytics-union rules below. Do not retain the
  now-superseded ignored-flag or request-time co-activation proposals.
  Resolve the owner-wide prohibition on every `add_blocking` call for an
  owner with any declared protected requirement, including numeric additions
  and inactive stages. Review fixed pre-General writer views and the explicit
  residual routing effects before semantic implementation. Do not silently defer
  either extension or weaken the original acceptance requirements.
  The directly approved round-2 gates reject protected-reader/receiver-stage
  blocking-writer co-activation and requires analytics authorization for all
  declared protected routing inputs before summary construction. Review both
  gates' implementation explicitly; do not assume statelessness, omit truthful counts or
  treat derived counts as unprotected. Include no-factory/no-summary/no-secret/
  no-I/O denial controls and an independently authorized analytics positive.
- [x] Hard-cut General manifests to the one stage-to-exact-facts map after
  approval. Own the closed fact/precision/requiredness models in
  `auctioneer-config/src/modules/`, the role-specific declaration in
  `module_manifest.rs`, and binding/refusal in `module_discovery.rs` and
  `module_settings_codegen.rs`. Reuse the actual current module names where
  code is colocated. No second registry, raw field-path language, aliases for
  old stages/data-access, or new test target.
- [x] Use hosted tests-first controls in existing config units/compiler
  consumers for old General forms, unknown/duplicate facts, wrong precision,
  response-stage protected facts, independent stage/owner requirements and
  no constructor during validation. Keep literal stage/factory/borrowing and
  serving-exclusion oracles; migrate representations, not assertions away.
- [x] Extend `provider/src/general_contract.rs`, its re-exports and the single
  `test_support/fake_general` to the approved borrowed typed views. Response
  records remain request-data-free. Test forwarding through the real generated
  isolated factory path, not a second hand-listed fake catalog.

General stage-input hard-cut checkpoint, 2026-12-22 Pacific: hosted secure
job `158287520810` at tests-first head `4d96b826` ran
`cargo test --locked -p auctioneer-config --lib --test root_shape --features build-support`.
All six new declaration controls executed and failed at their intended
assertions: the old reader rejected valid stage maps and accepted the retired
stage list. Actual result: `test result: FAILED. 453 passed; 6 failed;
0 ignored; 0 measured; 0 filtered out; finished in 4.37s`, exit 101.
This is functional RED, not the separate strict-Clippy helper failure.
The implementation replaces the General list/class reader, preserves the
recipient class model, and derives exact fact/requiredness/precision/write
registrations and stage support from the same map. The existing compiler
consumer retains both owners, semantic callbacks, settings borrowing and
no-construction controls with literal new-format expectations. The six RED
assertions are unchanged; two older list-refusal diagnostics move to the
strict decoder's `invalid module manifest` category because lists no longer
reach semantic validation. Additional adjacent controls cover the empty map,
unknown/incomplete entries and unchanged recipient classes. Hosted GREEN,
live protected views, admission/funding and executor acceptance remain open;
the checkpoint does not complete Task 6 or authorize module activation.

The first implementation head `b372f911` exposed an author-owned feature-scope
failure in Spin's existing secret-declaration test and all three guest checks:
the two discovery-only methods were unused without `build-support`, and the
unchanged warning policy refused the build. Keep the shared types data-only
and the same validation predicate in the already gated discovery module;
do not add public runtime helpers or lint allowances to hide that failure.
The repair changes no assertion, feature declaration or validation outcome.
Current-head hosted verification remains required.

Declaration review repair, 2026-12-23: retain one object-only wire form for
General stage inputs and fact requirements, recipient declarations and module
settings schemas. The sibling module endpoint field must use the same
existing object guard without changing bidder-owned endpoint parsing. First
publish the positional-TOML controls on the unmodified decoder; each checks
an adjacent valid table, an exact positional array and an array with trailing
elements. Hosted RED is confirmed at `5a9084cd`, secure job `158830796226`:
`cargo test --locked -p auctioneer-config --lib --test root_shape --features build-support`
exited 101 with `test result: FAILED. 464 passed; 5 failed; 0 ignored;
0 measured; 0 filtered out; finished in 4.52s`. All five new families reached
`unwrap_err()` on an accepted positional declaration, not a compile/setup
failure; their trailing-element rows remain required in GREEN. Both new
codegen cases and the strengthened discovery controls passed in that run.
The subsequent repair uses `ObjectFields`/`deserialize_fields` with Serde's
remote-Self field decoder for the four new DTOs, and
`deserialize_optional_object` on only the module endpoint field. Field defaults
and bidder-owned endpoint behavior remain unchanged. An absent module endpoint
serializes by omission, like the adjacent optional object, so its JSON round-trip
does not emit a null that the strict guard rejects. Add the adjacent three-role
absence round-trip control identified during advisory source review; no existing
assertion changes. Hosted GREEN remains required. Add literal `syn` expression
oracles for all facts, both requiredness/precision modes, true/false write
flags and all stage tokens. Keep the compiled consumer's two owners and
all factory/lifetime assertions. Independently pin reverse cross-stage
read/write refusal, unknown requirement keys, exact refusal reasons and
duplicate TOML tables. Existing legacy-list refusal controls remain; they do
not provide a compatibility reader. No new target, job, dependency, limit,
reservation, runtime activation or fixture-capture rewrite is authorized.

Residual declaration review, 2026-12-23: guard the module provenance field's
outer object using the existing decoder seam, with valid-first exact/trailing
positional-TOML controls across all three roles. The bidder-owned `Provenance`,
`Source`, `SourceTree` and `Artifact` types retain their current shared decoder;
this does not claim recursive object-only provenance or change bidder parsing.
Add a single-declaration codegen oracle for each of the five stages, comparing
the sole emitted stage expression directly against a literal expectation.
Unlike set membership with identical response payloads, that oracle detects a
swapped response-stage mapping. Preserve all earlier writer/reader assertions
and the compiled consumer's two owners. Publish the outer-provenance RED before
the field guard, then require full current-head hosted GREEN. These controls
and wording fixes do not deliver the still-open live executor/protected gates.

Hosted residual RED at `11fc5b8c`, secure job `158925954558`, is confirmed:
`cargo test --locked -p auctioneer-config --lib --test root_shape --features build-support`
exited 101 with `test result: FAILED. 471 passed; 1 failed; 0 ignored;
0 measured; 0 filtered out; finished in 12.62s`. The sole failure reached
`unwrap_err()` on accepted outer `provenance = ["local"]`; it was not a
compiler/setup failure. The trailing row and later roles were not reached in
RED and remain required in GREEN. The new single-stage correspondence case
passed in that same run. The subsequent module-field-only repair uses
`deserialize_object`, with no default, shared-type change or assertion change.
Full repair-head hosted GREEN and independent acceptance remain required.

Configuration/discovery checkpoint, 2026-12-18: the required two-parameter
root, neutral ordered module model, strict production-root declarations and
quote/syn settings/source generation are implemented. The existing settings
compiler case gains a consumer of nonempty generated role types without a
second child build. This does not complete Task 6: exact runtime interfaces,
factory type checks and canonical isolated role fakes
are still required. The common effective validator explicitly refuses every
supplied module section until execution and funding are wired.

Hosted tests-first at `1f4ff47`, secure job `155673828153`, reached only the
new root-shape assertion: `module_order_is_part_of_the_same_json_and_toml_runtime_policy ... FAILED`;
the unknown-field refusal for `modules`; `test result: FAILED. 5 passed; 1 failed; 0 ignored;
0 measured; 0 filtered out`. Default/insecure workspace owners reproduced the
same sole test failure. Additional controls and this implementation still need
hosted GREEN; formatting and document inspections are not that evidence.

Borrowed semantic-validation checkpoint, 2026-12-19 UTC: the existing secure
configuration owner at `6c3bc14`, job `155695233815`, executed the intended
generator-presence RED: `437 passed; 1 failed; 0 ignored; 0 measured; 0 filtered
out`. The only failing case required one generated borrowed `validate_config`
entrypoint and observed zero. Its failure was an assertion, not a compiler or
prerequisite error. The same specification now freezes that callback's concrete
input/error/function-pointer types.

The implementation adds generated linked-name/stage admission and one borrowed
callback per supplied or active owner; it still does not grant execution.
The existing settings compiler owner now supplies nonempty synthetic semantic
callbacks for all three roles through its same child build, exercising
inactive supplied settings, absent active settings, enablement, unknown names
and unsupported stages. Those synthetic callbacks are not canonical runtime
fakes, operational factories or qualification. At `f9f2904`, hosted secure
job `155702056090` passed `438` configuration units and `9` root-shape cases;
the generated-settings job `155702056137` executed all `24` parent cases
successfully, including the three-role semantic consumer. That job then
failed strict linting because the expanded consumer generator exceeded the
existing function-length limit. Its generation is split into membership and
callback fragments in the same executable, preserving statement order and
every assertion; no build, invocation or target is added. Final current-head
CI remains required. The effective runtime validator retains
`ModulesUnavailable`.

- [x] Freeze exact Rust signatures and typed borrowed views, actions, state and
  delivery plans in this existing specification before semantic code changes.
  Use distinct role interfaces, not a universal module callback. Preserve the
  existing Bidder trait and sinks. No async, I/O, secret store or engine/SDK
  types enter the provider owner.
  Concrete General declaration checkpoint, 2026-12-19: freeze the five
  required methods, exact borrowed record fields, closed proposed-action
  variants and lifetime-bound factory in this same specification. Keep action
  transactions engine-owned and `acat` checks internal. Declarations are not
  view construction, validators, factories, qualification or activation; those
  remain open with the sibling role APIs and canonical isolated harness.
  - [x] Implement the specified borrowed General membership primitive with
    hosted tests-first controls for intersection, exclusion, stable order,
    no resurrection, empty/duplicate inputs, population bounds, atomic refusal
    and ignored-error taint. It is caller-funded staging, not an activation or
    privacy grant; every stage still needs its full owner-specific commit.
    Hosted RED at `77a39a7`, secure job `155722409806`, executed all eleven
    new cases: the borrowed-storage identity control passed and the ten
    missing-operation/refusal cases failed. The provider summary was
    `1238 passed; 10 failed; 9 ignored; 0 measured; 0 filtered out`, exit 101.
    Those nine existing environmental ignores are unchanged. Hosted GREEN at
    `bb2ddf2`, default-workspace job `155728201979`, executed all eleven cases
    successfully: `1248 passed; 0 failed; 9 ignored; 0 measured; 0 filtered out`.
    That overall run still failed the separate timing tests-first controls;
    it is not whole-feature acceptance or a claim that General hooks are wired.
- [x] Extend existing folder/manifest scanning and quote/syn generation for
  the three roles; keep concrete settings and borrowed `validate_config` with
  each provider. Validate activation/order in the one runtime publication.
  General registration checkpoint, 2026-12-19: use the specification's exact
  `GeneralRegistration` descriptor and `general::registrations()` over one
  generated `COMPILED_GENERAL` slice. Derive it from the same linked rows as
  settings, in key order, including an empty slice. Move existing `Access` and
  `DataAccess` verbatim to the shared config model; retire the build-only paths.
  Bind `create_general` through its concrete `GeneralFactory<Settings>` and
  borrow only the matching entry, never a default or cloned aggregate. Extend
  the existing synthetic settings child/consumer, not the serving catalog or
  a new build/test target. First obtain hosted RED for a missing descriptor
  and a nonempty settings-borrowing factory. Preserve all existing semantic
  controls; assert validation cannot construct, independently varied access
  declarations, exact stages and settings-presence behavior. Then generate
  the descriptors and require hosted GREEN. These are compile/lifetime
  controls, not canonical runtime fakes, funding or activation; the common
  effective validator still refuses modules.
  Hosted RED at `09df2c7`, secure job `155940808286`, executed the intended
  missing-registration assertion: `test result: FAILED. 445 passed; 1 failed;
  0 ignored; 0 measured; 0 filtered out; finished in 2.13s`, exit 101. The
  new control observed zero generated slices rather than one. Both common
  data-access move controls passed. This is functional generator RED, not
  a compiler/lint or prerequisite failure; the separate factory consumer's
  result and full current-head GREEN remain required.
  The same head's existing settings job `155940808299` compiled and executed
  the actual consumer, which observed zero registrations rather than the
  two distinct owners: `test result: FAILED. 24 passed; 1 failed; 0 ignored;
  0 measured; 0 filtered out; finished in 411.93s`, exit 101. This was the
  sole failing parent case. After both functional REDs, implement the one
  quote/syn-generated slice and its concrete owner wrappers, and connect the
  getter without changing those consumer assertions. Extend the existing
  feature/adapter source test to assert the same ordered registration keys,
  retaining its exact owner-module count and every literal path assertion.
  Preserve constructor/activation separation; hosted GREEN remains pending.
  - [x] Verify General descriptor/factory linkage independently of activation.
    At `280d1dc`, hosted settings job `155944967889` ran the existing consumer:
    `test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;
    finished in 540.72s`; `conformance-clippy exit: 0`. It exercised both
    actual settings borrowers and all unchanged semantic controls. The secure
    configuration owner also passed. This does not complete sibling role
    factories, the canonical harness catalog or live execution.
- [x] Give the canonical feature-gated fake of each role its one test-only
  manifest and generated isolated harness catalog. Test serving exclusion both
  with and without test support; add no production fake or hand-listed factory.
  Use existing conformance targets and inline unit tests, not new test targets.
  For the copied-core composition controls only, permit synthetic
  `fake_general_reader`, `fake_general_writer` and the distinct
  `fake_general_receiver_writer` definitions bound through generated wrappers
  to the same canonical implementation. Their immutable declarations and
  request-local typed programs differ; none is an alias,
  named serving instance, replacement fake or second implementation.
  Also permit distinct `fake_analytics_recipient` and
  `fake_enrichment_recipient` child definitions. All five must remain excluded
  from ordinary serving discovery, including with test support. Their
  distinct keys avoid duplicating any canonical fake's adjacent manifest
  identity. This is the same explicit child-input exception for all three
  role roots, not a second canonical manifest beside a fake.
  Canonical General checkpoint, 2026-12-19: add exactly one settings-free
  `test_support::fake_general` owner and adjacent test-only `general.toml`.
  Its request-local borrowed controls use only the five real typed hook/action
  interfaces, with no global state or arbitrary JSON/host access. Empty-settings
  factory/callback generics instantiate through the existing exact typed aliases;
  real settings-bearing owners still use their concrete generated type.
  Eight inline cases cover five positive forwarding paths, independently varied
  fixed errors, absent-control noops and serving exclusion. Positive scopes are
  nonempty and valid, and assert original borrowed view identity and exact action
  proposals. Obtain hosted RED before enabling forwarding; then preserve all
  assertions. This scaffold is not a generated harness catalog, funded stage
  executor or permission grant. Enrichment/analytics fakes remain outstanding.
  Hosted RED at `53e5f37`, secure job `156098738200`, executed all eight new
  cases: exactly the six forwarding/error controls failed, and the noop and
  serving-exclusion controls passed. The provider result was `test result:
  FAILED. 1250 passed; 6 failed; 9 ignored; 0 measured; 0 filtered out; finished
  in 1.75s`, exit 101. Existing environmental ignores are unchanged. Forward
  the same borrowed views and action objects directly and preserve each exact
  result; add no allocation, global state or error translation. Repair the
  separate strict-lint findings through an anonymous trait import, a borrowed
  recorder argument and explicit safe pointer conversions, keeping every
  assertion's meaning. Hosted GREEN remains required.
  The separate schema/compiler job `156098738186` completed successfully at
  the same head: ordinary source conformance was `1180 passed; 0 failed`,
  development source conformance was `327 passed; 0 failed`, compiler controls
  were `350 passed; 0 failed`, and both strict compiler lint passes exited 0.
  These results close the syntax-reuse checkpoint, not the fake-forwarding
  checkpoint or the complete feature matrix.
- [x] Use hosted tests-first refusal controls for unknown/duplicate identities,
  invalid settings/stages/order and any attempt to activate a harness factory.
- [x] With the reported design approval now directly confirmed, replace General's old
  stage list/class-only access with the one stage-input map and explicit
  required `may_add_blocking` flag. Emit that same flag in each generated
  `GeneralStageRegistration`; no operator override or inferred legacy value.
  Write independent compiler/discovery controls for omitted flags, true at
  a response stage, protected-read/write co-declaration even on inactive
  stages, old forms and duplicate facts. Preserve all borrowing, identity,
  serving-exclusion and semantic-callback assertions. Obtain hosted RED,
  implement the single hard cut, then require hosted GREEN.
- [x] Use the existing provider `generated_settings` target and its
  `generated_settings_contract_uses_actual_apis_with_only_fake_declarations`
  child fixture, whose existing closure includes core/exchange/privacy.
  Before its existing build step, create
  each synthetic folder's manifest and `quote!`/`syn::parse2`-checked forwarder,
  then let the same scanner/settings/factory renderers process that child.
  Each generated owner uses
  ordinary API imports of `test_support::{fake_general, fake_analytics,
  fake_enrichment}` for the corresponding role, not a handwritten path import,
  copied implementation, manifest source alias or factory table.
  Keep the synthetic input out of ordinary serving indexes, including
  test-support builds of the normal source. In the child, all factories,
  validators and registration types use its one normal `module_settings`
  map, not a second namespace that the current renderer cannot target.
  This explicitly permits synthetic `src/{general,analytics,enrichment}/`
  fixture inputs only in the disposable child, overriding the ordinary
  test-support-root rule there for all five distinct definitions.
  Normal-source refusal is by catalog absence, not a `fake_` blacklist; that
  same synthetic name must pass normal child admission after the real cutover.
  Reuse the child's existing core integration test: add support source
  `tests/support/generated_general_modules.rs`, copy it into child core
  `tests/generated_general_modules/mod.rs`, and add ordinary
  `mod generated_general_modules;` to the existing copied contract root.
  Run the already-owned `cargo test -p auctioneer-core --test generated_settings_contract`
  through `BuildWorkspace::cargo_package`; core's existing dev-dependencies
  activate both provider and exchange test support. Reach the actual core
  configuration/admission and exchange executor; do not manufacture an
  admitted plan while `ModulesUnavailable` remains. No standalone rustc
  consumer extension, outer rlib or normal dependency cycle is needed.
  The separate `bidder_settings_compile` consumers remain compiler-only.
  Preserve all source/lock/output/scratch/deadline controls and normal-source
  serving-exclusion controls with and without test support.
- [x] Complete the same-program protected-fact composition controls for
  generated instances supplied through the canonical fake's test-only
  `create_general_with_program` seam. Its forwarder converts its own typed
  settings into a closed, owned, request-local `FakeGeneralProgram`: conditional
  checked-index exclusion or receiver rejection with closed `Always`,
  `Absent`, `Present` or `PresentWithPrecision` predicates. The case-(c)
  negative and permitted positive use the identical `Always` rejection
  program, including when a denied fact would be omitted: the negative must
  dispatch with the case-(c) warning, the positive must reject. Flip only
  General's host geo ceiling and keep the processed-stage program at the
  identical no-op for this receiver-stage pair. Retain separate present-with-Exact and
  optional-exact/coarse predicate controls. Include roster-derived blocking
  and a forbidden-construction sentinel. Dispatch
  and fixed warnings observe the reader's condition, not a `static` counter.
  No global/thread-local callbacks,
  raw JSON program, post-construction downcast or changed production factory
  signature. Retain the existing borrowed callback forwarding-unit controls
  separately; the no-control default cannot satisfy runtime acceptance.
- [x] Fix the three immutable synthetic descriptors: reader with protected
  requirements/no writes, processed writer with no protected inputs and an
  additional `bidder_request` stage with `may_add_blocking = false`,
  all three response stages with no facts/false write flags, and a distinct
  receiver-stage writer. The leak controls use the first pair;
  the co-activation refusal uses reader plus receiver writer. Never mutate a
  descriptor between runs. The `generated_settings` copied-core-test owner
  supplies all generated-catalog composition controls through real core
  admission and the actual child exchange executor. Assert nonzero
  case/dispatch markers, non-noop configured behavior
  and policy-construction co-activation refusal before any host query or
  factory. Ordinary serving policy still refuses
  every fake name. General's composed stage/failure cases use this copied
  route, not an undeclared General seam in ordinary exchange `tests/run_auction`.
  Standalone callback/compiler type checks cannot replace it. No new target/job/helper crate or
  private-source include is introduced.
  Pin the reader's processed facts to required `user_id` plus optional-exact
  `device_ipv4`, and its receiver facts to required-exact `device_ipv4`.
  Use that same map for all composed runs; other requirement/precision
  combinations belong to the inline view-builder matrix.
- [x] Add response modes to that same canonical fake program: valid raw and
  aggregate subset masks, callback-error/ignored-invalid-action controls,
  and a final typed selected-count expectation with a fixed error on mismatch
  and unit success on match. Final has no action/veto. Vary actual facts as
  well as expectations so a no-op cannot satisfy both outcomes. Run these
  response declarations after real batch collection with valid candidates,
  both with/without independent siblings; preserve normal selection and
  the single decoded charge.
- [x] Complete the specified TCF/SF1 composition matrix for the existing
  child-only generated
  `fake_analytics_recipient` and `fake_enrichment_recipient`
  manifests/forwarders to their canonical owners.
  First implement the two canonical test-support fakes' borrowed
  `FakeAnalyticsSettingsView` / `FakeEnrichmentSettingsView`, pure semantic
  validators and closed owned programs, exposing `create_analytics_with_program`
  / `create_enrichment_with_program`. Keep inline units beside those APIs;
  then generate the child forwarders against those exact borrowed views.
  Analytics declares optional ufpd/precise_geo and omits transaction_ids;
  enrichment is the contextual fake with all protected classes omitted.
  Each generated forwarder converts its concrete settings to its canonical
  fake's explicit borrowed `FakeAnalyticsSettingsView` or
  `FakeEnrichmentSettingsView`, plus a closed owned program, through
  `create_analytics_with_program` or `create_enrichment_with_program`.
  Semantic validation uses the same typed view without constructing a fake;
  no generic raw map, foreign generated type or replacement implementation.
  Both recipients declare vendor 8, purposes `[1]`, no legitimate-interest
  purposes and SF1 `[1]`. Use the exact committed privacy fixture
  `tests/data/tcf_v2/valid_full_consent.txt`, copied as data into the new
  child module through the existing fixture-copy helper. This preparation
  copy is outside `prepare_workspace`'s local `SOURCE_LIMIT` counter; do not
  assert that the counter covers it. Preserve the existing source-copy checks
  and child scratch/output/time guards without widening them. The new module
  builds matching `GvlStore::for_test`/`Gcl::for_test` authorities following
  exchange's `tests/auction_support::consent_authorities`: specification 3,
  parsed vendor-list version, vendor 8 with purposes 1 through 10 and SF1,
  live parsed CMP and 2027-01-01T00:00:00Z expiry. Separately fix the new
  test's authorization time to 2026-08-29T12:00:00Z; the existing authority
  helper itself does not choose a time. Pass them through actual
  `AuctionServices.gvl_store`/`gcl` and direct-exchange context arguments,
  not the old helper's baked stores. Leave all original 32 cases unchanged.
  For the SF1 pair encode privacy's existing `valid_core_spec` with purposes
  1 through 11, vendor-consent range 1 through 6000 and SF1 `[1]`, using
  `encode_core`/`with_minimal_dv`; assert the positive equals the committed
  fixture byte-for-byte, then change only `special_feature_optins` to empty.
  For General's representative runs, set request regs.gdpr to 1 and both
  host GDPR/TCF2 enabled; account GDPR enabled is Unset with no purpose/SF1
  overrides or basic-enforcement entries. Use Purpose 2 Full with
  purpose/vendor enforcement Disabled, SF1 Enabled and
  only `fake_wire_base` in its SF1 vendor exceptions. Use that already
  discovered child definition with fake_integer_probe and its existing valid
  typed settings, explicitly enabled in the new test policy; its aliases
  are fake_wire_parent/fake_wire_leaf. Do not reuse the old hand-registered
  fake_fx helper as a compiled-catalog admission oracle. These definitions
  have no configured GVL ID (resolve to 0); assert admission rather than
  silently relying on host defaults. The
  exception permits receiver-stage exact geo without granting General or
  the recipients an SF1 exception. For the no-bidder-consent case, clear only
  encoded bidder vendor consent while preserving usable user consent/SF1.
  Other recipient cases retain consent for vendor 8 and no recipient exception
  or basic-enforcement downgrade. Hold unrelated ceilings/activities allowed.
  Keep analytics' exact geo/other grants permitted for the representative ID
  ceiling flip. Their full declaration matrix is inline privacy coverage,
  not more manifests. Prove normal-source exclusion for all five fixture
  identities; the copied-core child admits them through its normal scanner
  and the implemented core gates. Add no target/job or replacement fake.
- [x] Complete the per-permission composed pairs for both canonical
  recipients' existing closed `ForbidConstruction` programs,
  with distinct fixed constructor panic payloads and no global counter.
  For every no-factory negative (ID ceiling, derived SF1 or host fetch),
  hold manifest/settings/program fixed and restore only that permission in
  an authorized sentinel positive. Test-only `catch_unwind` must match the
  exact expected payload; the negative must complete normally without
  construction/summary/input/secrets/I/O. Retain authorized non-sentinel
  delivery/patch positives too. A missing factory or arbitrary panic cannot
  satisfy those paired controls.
  Scope `#[expect(clippy::panic, reason = "test-only forbidden construction oracle")]`
  to each feature-gated sentinel function; expect-used is not a panic waiver.
  Drive analytics' host-owned post-response operation on the test thread
  inside `catch_unwind`, including polling/cleanup, so the constructor's
  original exact payload reaches that frame. No detached executor or
  production panic recovery/translation is introduced.
- [x] Extend the child `EXPECTED_TESTS`/`reconcile_tests` oracle with every
  new literal composed case name, preserving all 32 existing cases and the
  zero/missing/duplicate-report refusal controls. Pin the new literal total
  before its first execution, from the specified added cases, not observed
  successes. Update only the resource variant's corresponding filtered-case
  census; retain every numeric allocation oracle and bound. Do not build a
  fresh child per precision matrix row.

## Task 7: Bind privacy, funding and the caller receipt

**Owners:** `auctioneer-privacy`, runtime budget/resource owners, core policy
resolution and exchange context/run/scrub modules; existing provider schema
source-proof manifest, recognizers and completion/refusal controls.
The private minimized view builder belongs in exchange `src/general/view.rs`
under its ordinary `general` module; its full fact/requiredness/precision
matrix is inline unit coverage, not another conformance target.
Privacy's `src/module_decision/mod.rs` owns the General local evaluator and
derived-analytics gate; inline units there vary real resolved TCF/regulatory/
activity/host inputs and neutral closed reader/recipient declarations/grants.
The view builder consumes resolved disclosure and does not re-evaluate TCF.

Implementation status reconciled 2026-12-29: provider `general_plan.rs`,
core `config/module_settings`, `auction/prepare.rs` and `auction/operation.rs`
now retain only selected typed settings and the checked General order. Demand
admission precedes selected copying; the retained selection is rechecked by
`ModuleExecutionInput` and exchange `run/modules.rs` against the actual plan,
profile and receipts. Job `162840867662` at `3dd95f2a` passes all 55 child
cases, including authoring-owner destruction, both General orders, receiver
scoping and the real E/A completion/Aux paths. The earlier privacy and view
matrix GREEN remains recorded below. Storage review is conditional on the
accepted complete Context fact and the finite native corpus, not a general
typed-clone certificate or physical-target qualification. The specific
unchecked privacy/host composition matrix and `CommonSourceComplete` gate
remain open; implemented joins alone do not close them.

Maintainer amendment, 2026-12-28: implement the module-only US opt-out decision
in this existing privacy owner, not the bidder's `independent.ccpa` input.
Unknown active GPP section IDs, including a listed section missing from the
string, and canonical typed `regs.ext.gpc == "1"` restrict module data. Ignore
`-1`, `3` and `4`; preserve current section 2/6 handling. Do not restrict the
unknown-section rule to 7-12. Existing US Privacy opt-outs have the same module
effect: withhold IDs and user FPD, coarsen geo/IP, preserve TIDs. Do not refuse
otherwise-authorized enrichment/analytics work; required-UFPD recipients and
mandatory General facts retain their existing refusal/non-invocation rules.
LMT alone still permits user FPD. No codec, bidder change or new input reader.
The maintainer explicitly requires the module restrictions regardless of host,
account or channel CCPA settings, including ordinary/malformed USP. Do not
derive this input from `ccpa_should_enforce()`, whose result is already gated.
No new setting; LMT/TCF settings and #180's defaults ownership stay unchanged.

- [x] Publish tests-first controls in both General and the actual recipient
  evaluator for present/active 7 versus the same string with empty SIDs,
  missing 7, a section above 12, ignored -1/3/4, and GPC 1/0/absent. Assert
  all four disclosure domains and unchanged bidder decisions with fixed GDPR
  inputs; preserve existing section 2/6 controls. For each signal, including
  malformed USP, add independent host-off, account-disabled and
  channel-disabled pairs with a no-opt-out positive; module data stays
  restricted and bidder gated behavior stays unchanged.
- [x] After hosted behavioral RED, implement the one module-only resolved
  decision and wire both evaluators to it. Keep allowed work independent from
  opt-out data restrictions and prove required-UFPD refusal against an
  optional positive. The existing CCPA tuple's user-FPD expectation alone
  changes true to false by explicit maintainer approval.
- [x] Obtain full hosted GREEN and reply to the original privacy thread with
  exact executed case names/result lines. Do not call a dependent build test
  execution or claim bidder-section decoding shipped.

Verified at `afe3167cb73ec3edc07c86c85d1071c44cc033a6`: all 25 hosted checks
passed. Workspace-default job `162086780165`, run `52400264228`, executed the
host/account/channel-disabled controls and all fourteen new privacy cases:
`test result: ok. 353 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.55s`.
The schema owner `162086779882` separately completed 1,180 source cases,
350 compiler controls and both strict conformance Clippy passes with exit 0.
The original privacy thread has the scoped verified reply; it remains open
for REVIEWER. Live controllers and whole-feature acceptance are not closed
by this component verification.

The privacy tests-first checkpoint has fourteen new inline controls, each
checking the General disclosure and both real recipient roles. The GPP
fixture encoder moves unchanged into the existing ordinary `test_support`
tree; all original GPP cases remain. Exactly two old CCPA expectations change
under this direct policy amendment: General's denied-user-FPD bit becomes
true, and the recipient's allowed-user-FPD bit becomes false. No old TCF,
LMT, COPPA or bidder expectation changes. At tests-first head `305be39c`,
the normalized module-only scalar initially remained false. Hosted execution
is recorded below.

Hosted generated-consumer RED at `ea61b0fb`, settings job `162035073301`,
executed all three new caught consumer checks before asserting their outcomes:
list cells returned `Some(0)` against `Some(1)`; recipient registration counts
were `(0, 0)` against `(1, 1)`; actual selected-policy demand returned
`DemandUnavailable`. The preceding child suite reported
`test result: ok. 45 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s`.
The parent reported
`test result: FAILED. 24 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 600.06s`.
The same head's secure config owner independently executed the list-measurement
AST control and reported
`test result: FAILED. 485 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.64s`.
Implement the checked generated walk and direct recipient slices without
changing those assertions. Domain-constructor refusals and privacy execution
are separate evidence, not inferred from this consumer failure.

The same head's workspace-insecure job `162035073675` then executed the
domain/public-constructor controls. Provider units reported
`test result: FAILED. 1350 passed; 21 failed; 9 ignored; 0 measured; 0 filtered out; finished in 2.17s`.
The public constructor accepted a changed domain (`None` versus
`Some(DomainMismatch)`) and an agreeing unsupported population (`None` versus
`Some(InvalidDomain)`). Its precedence control reached the stale catalog owner
instead of `DomainMismatch`; the measurement/admission scaffolds returned
`DemandUnavailable`. This is behavioral RED for the real binder, not merely
its private helper. Implement the exact domain join and checked demand; remove
the unavailable variant/scaffolds, retaining all original refusals, catalog
totals, dimensions and assertions. No module activation follows from that join.

Hosted module-privacy RED at `305be39c`, workspace-default job `162045520008`,
ran all fourteen new controls: eleven failed, and the known-section, ignored-ID
and LMT/COPPA preservation controls passed. The two deliberately changed CCPA
expectations also failed. Actual privacy result:
`test result: FAILED. 340 passed; 13 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.83s`.
All three host/account/channel-disabled cases reached the missing module flag;
the required-UFPD control reached an incorrectly retained user-FPD grant.
Later loop rows after an early assertion are not credited as executed RED.
The semantic repair computes the signal from selected USP, unreadable active
SIDs and typed GPC without consulting CCPA enablement, then applies it only
to the General and recipient data grants. Work/TID grants and bidder CCPA
resolution stay unchanged. Preserve the entire seeded test population.

The same head's secure job `162045520010` passed the shared construction and
all domain/public-constructor controls, with exact library results:
`test result: ok. 704 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.53s`,
`test result: ok. 419 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.98s`,
and `test result: ok. 1371 passed; 0 failed; 9 ignored; 0 measured; 0 filtered out; finished in 2.84s`.
The real settings consumer also passed all three added checks and every old
case: child 45/45, parent 25/25 in job `162045520122`; the parent result was
`test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 586.15s`.
That job then failed strict lint on the 101-line fixture writer and one JSON
integer. Guest/format owners independently found eight test integer suffixes.
Repair those without allowances or assertion changes; this is not yet a
whole-matrix GREEN or verification of the privacy semantic repair.

Runtime delivery checkpoint, 2026-12-24: begin the still-open T01/T05 work,
not another declaration-only repair. The first hosted tests-first batch adds
14 inline checked-plan controls, 18 local-disclosure/derived-read controls,
and one explicit standalone module-host support control. Counts are from the
written case roster before execution, not observed successes. The checked
plan has private owned order buffers, a shared non-installing admission API,
and no provider construction or caller-settings lifetime. Its initial bodies
remain explicitly fail-closed until hosted RED; this is not an active plan.
The privacy boundary reuses resolved PrivacyContext/TCF/independent policies;
its initial disclosure and analytics bodies also refuse pending RED. The
declaration union contains no protected values and uses the single existing
configuration types re-exported through config-data, not a new dependency or
another configuration model. The host method is required, with no inherited
bidder fallback; its initial standalone module answer is explicitly absent
until the all-role positive is observed RED and implemented. Existing bidder
ceiling behavior and all old assertions remain unchanged.

Resource audit for that checkpoint confirms these separate live owners must
be derived and reviewed before activation: plan buffers and active settings;
one qualified instance per owner; pre-cap participation and fixed writer
views; prospective request/action/scratch overlap; alias-scoped retained
blocking state; response candidate/mask overlap; and post-response analytics
handoff/lifetime. Use existing additive construction/catalog/context inputs,
not a new pool or a guessed reserve. Inline layout funding does not cover
buffer contents or factory pointees. String/list settings need their own
source/destination bound; existing config factors cannot silently stand in
for that derivation. Charge capacity, not merely length, where the owner can
retain spare elements. The analytics owner must survive actual successful
host egress and reserve destination while source storage is live; the
handler's successful response construction is not that completion signal.
This audit does not close the funding gate or authorize a numeric premise.

Hosted checked-plan RED at `c77b368f7c94b040ec299080fab2456acf323218`,
secure job `159075077205`, ran the unchanged command
`cargo test --locked -p auctioneer-provider -p auctioneer-exchange -p auctioneer-core --all-targets`.
All 14 new checked-plan cases reached the intended fail-closed scaffold:
`test result: FAILED. 1258 passed; 14 failed; 9 ignored; 0 measured; 0 filtered out; finished in 1.32s`.
Each failed its valid adjacent construction/admission positive with the fixed
`modules.general` / `invalid` error; there was no factory panic or compiler
failure in this owner. Implement the checked plan without changing those tests.
Privacy/host execution is a separate observation, recorded below. The hosted
Clippy/guest owners also exposed three scaffold lint errors (two untyped
discard bindings and an `impl Trait` parameter); correct them under unchanged
warning policy, never count them as behavioral RED or waive them.
The completed settings/exports/discovery compiler owners later exposed one
additional provider lint: GeneralPlan's Debug formatter parameter differed
from its trait declaration. Restore the trait's `f` name without a waiver;
the settings owner executed its unchanged 32/25 tests successfully before
that strict-lint failure, not a whole-owner pass.
The subsequent implementation at `a87b3446` exposed `shadow_reuse` in the
local evaluator: name the resolved answer `ceilings`, distinct from the
optional `host` argument. This is a binding-only correction, not a changed
privacy formula or a lint waiver. The next core controls still require their
own hosted observations before semantic cutover.

Hosted privacy/host RED at that same head, workspace-insecure job
`159075076949`, ran the unchanged full workspace command from test.yml,
including `--no-fail-fast`. All 18 new privacy and one host cases executed:
15 disclosure/gate cases failed at their intended authorized-positive
assertions and the explicit host case failed on `None` versus the required
module answer. Missing-host refusal, the complete read-domain mapping and
closed-grant getters passed. Actual privacy result:
`test result: FAILED. 299 passed; 16 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.22s`.
These are executed assertions, not the separate Clippy failures. Preserve all
19 tests while implementing the exact approved local formulas and the derived
gate. This does not implement the ordinary recipient evaluator or live views.

The next core tests-first roster has two inline cases:
`module_membership_refusal_preserves_exact_owner_error_before_unavailable`
and `module_structure_refusal_precedes_membership_and_unavailable`. They cover
all four existing public/compiled validation paths, exact module field/reason
errors and structural precedence without activating modules. Introduce only
the required error variant for typed expectations; the dispatcher remains
unchanged until actual hosted RED. The original unavailable-path assertions
remain intact at this checkpoint.

The next single inline generator control is
`generated_general_admission_delegates_once_before_timing_and_owner_callbacks`.
It inspects the parsed checked-call path/arguments with empty and populated
discovery and requires one shared GeneralPlan admission before timing and
semantic callbacks. Freeze this one-case roster before its first hosted run.
The generator still contains its old membership/stage algorithm until that
control observes RED; its retirement is a hard cut, not a second validator.
Its recursive census uses the existing proc_macro2 token-tree API and syn
call parsing; no new visitor feature, dependency or manifest change is needed.
Controls count nested duplicate shared calls and early callbacks in either
membership block, while excluding method calls, other namespaces and literals.
The checked top-level call's position, arguments and immediately following
timing checks remain independently asserted. Publish that control against the
old generator first; publish its prepared shared-admission cutover only after
the actual hosted failure is confirmed.

Hosted observations at `3a195d21`, run `51480215075`, now close the first
33-control primitive RED/GREEN sequence, not live execution or full acceptance.
All 14 checked-plan, 18 disclosure/gate and one explicit-host controls executed
and passed. The relevant workspace-insecure binary summaries are:
`test result: ok. 315 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.81s`
and
`test result: ok. 1272 passed; 0 failed; 9 ignored; 0 measured; 0 filtered out; finished in 2.74s`.
The same job `159090834738` confirmed the next exact core membership RED:
`test result: FAILED. 694 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.50s`.
Its first unknown-enrichment row returned `ModulesUnavailable` instead of the
literal `modules.enrichment/unknown_module` expectation. Structural precedence
already passed. The prepared fix calls the existing generated semantic
validator after structure and preserves `ModulesUnavailable` for admitted
modules; it does not activate them. Preserve all six original refusal rows,
all four validation APIs, fixed diagnostic literals and no-callback assertions.
The full matrix is not GREEN: native/guest strict lint also found three
test-only integer suffix omissions. Correct only their suffixes, retaining
the same values, tests, policy and warning settings. No local Cargo execution.

The single generator control's hosted RED is confirmed at `46bda71f`, run
`51490057234`, workspace-default job `159123386999`:
`test result: FAILED. 472 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.23s`.
Its synthetic recursive-census controls passed before the actual generated
empty-catalog call sequence failed: `["timing", "timing"]` versus the literal
`["general", "timing", "timing"]`. This is the required missing-shared-call
failure, not setup or compilation failure. Retire the duplicate generator
algorithm now and share checked GeneralPlan admission; preserve the control.
The same run repeats the already-recorded core exact-error RED. Strict native
and guest lint now reach nine provider-test diagnostics: seven implicit raw
pointer borrows and two fallback literals in one range. Use the existing
`ptr::from_ref` idiom and an explicit range type; preserve pointer identity,
the 128/129 boundary, every test and the unchanged lint policy. Passing hosted
execution remains required for the cutover, and modules stay unavailable.

The cutover at `12ee6abe` exposed the strict `absolute_paths` lint in the
generated call. Import the shared `GeneralPlan` and registration function,
then pin that exact import plus the short checked call in the existing source
control. Keep its original fully-qualified nested-call census in addition to
the imported spelling; no alternate validator or weaker identity check is
introduced. Core likewise imports its existing module-settings owner. All
timing/callback order, checked arguments and behavioral expectations remain.

Protected-view tests-first checkpoint, frozen before its first hosted run:
the exact approved six public fact types and ten-slot `GeneralData` add
`data` only to processed/request-receiver facts. Existing fake/compiler
constructors explicitly supply `None`; response facts are unchanged. One
initial provider struct-readback unit was superseded during review by the
production-producer control
`general::view::tests::declared_canonical_strings_are_borrowed_without_rewriting_input`,
including original-index and borrowed impression-TID assertions. Constructing
and reading a public facts struct alone is not behavioral coverage.
The private exchange `general/view.rs` implementation is initially staged
through the existing library's `cfg(test)` module, with a fail-closed
`MissingRequiredFact` scaffold. This is not live hook execution, a second
view implementation, authorization, funded activation or a new test target.
Remove that staging gate only when the same implementation has its real
funded production caller. The caller supplies prepaid TID workspace; keep
request-data and temporary view borrows distinct, with no self-reference.
Freeze these seventeen inline cases:

- `declared_canonical_strings_are_borrowed_without_rewriting_input`
- `declarations_select_exactly_one_of_ten_present_canonical_facts`
- `required_strings_refuse_missing_empty_and_denied_slots_not_shadow_values`
- `denied_optional_strings_are_omitted_without_suppressing_permitted_siblings`
- `coordinate_presence_finiteness_and_ranges_gate_only_the_affected_fact`
- `receiver_disclosure_intersects_local_grants_without_value_based_upgrades`
- `unchanged_coarsened_coordinates_and_ip_never_satisfy_required_exact`
- `receiver_coarsening_is_retained_even_when_local_permission_is_exact`
- `coarse_declarations_force_the_shared_transform_under_exact_permission`
- `malformed_missing_and_empty_ip_values_reject_required_and_omit_optional`
- `coordinate_range_endpoints_remain_valid_exact_pairs`
- `receiver_geo_intersection_preserves_parent_removal_and_ip_masking`
- `full_width_ip_prefixes_are_never_mislabeled_as_coarse`
- `coppa_removes_coordinate_parents_but_uses_the_existing_ip_mask`
- `impression_tids_keep_original_scoped_indices_and_require_every_member`
- `impression_tid_workspace_refuses_growth_beyond_its_prepaid_capacity`
- `exact_ip_facts_retain_full_width_not_the_configured_coarsening_width`

The source-review corrections retain all controls: independently deny the
local disclosure against a permissive receiver as well as the reverse;
test all nine geo intersections with literal expectations; inspect the
workspace's unchanged pointer/capacity after both refusal and success.
This roster does not substitute for compiled-field binding drift, allocation,
real recipient evaluation, copied-core stage effects, or their later funded
handler acceptance. All original Task-7 requirements remain open where the
checkpoint does not deliver them. Actual hosted RED precedes semantic view
implementation; preserve these cases for GREEN. No new premise or reserve.

The initial `9ef02087` view checkpoint did not reach its behavioral RED:
secure job `159237861831` failed compilation on the nonexistent
`auctioneer_openrtb::types::imp` import. Use the existing `bid_request::Imp`
owner, as the shared scrub accessor does. Strict lint also rejected long `std::net` field paths in the approved
public record; import those same types. These are import-only repairs,
not altered types, tests or valid RED evidence. All seventeen controls must
execute against the unchanged scaffold before its semantic implementation.

Hosted protected-view RED is now confirmed at `1c9ad30c`, run
`51527418062`, secure job `159245537754`. All seventeen frozen view cases
executed and failed against the unchanged `MissingRequiredFact` scaffold:
`test result: FAILED. 331 passed; 17 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.04s`.
The prepaid-capacity control expected `CapacityUnavailable` and received the
scaffold's `MissingRequiredFact`; the other cases reached their authorized
positive-view assertions. This is behavioral RED, not a compiler failure.
The same job confirms shared generator admission and exact core error GREEN:
`test result: ok. 473 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.25s`
and
`test result: ok. 695 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.68s`.
These are named binary results, not a full-matrix pass. The matrix also
reported four exhaustive-match and one block-semicolon test lints. Preserve
their behavior and assertions while correcting only the syntax.

The semantic view checkpoint follows that executed RED. It selects canonical
borrowed strings, intersects independent local/receiver dispositions, checks
compiled descriptor shape/class bindings, and uses the existing action kernel
and coordinate/IP transforms. TID reading and clearing share the typed Source
and Imp owner binding; the source-preservation recognizer must follow those
exact methods without retaining the old body as an alternate accepted path.
The caller supplies the TID vector; selection never reserves or grows it and
clears temporary entries on refusal. Keep this one private view test-staged
until its funded live caller is implemented. Real recipient evaluation,
allocation/overlap funding, action execution and post-egress analytics remain
open. No Task-7 completion or whole-finding fix follows from this checkpoint.

Accessor-binding repair, 2026-12-26: a descriptor's wire name alone cannot
prove which Rust slot was borrowed when two same-shaped fields have swapped
Serde renames. Extend the existing compiler-produced `Field` record with its
actual `rust_name`, supplied by the same derive that resolves the wire name.
The `Field::of` constructor takes both names; update all direct callers with
no legacy overload or alternate metadata path. Preserve every existing wire,
shape and graph assertion; the duplicate-wire control uses distinct Rust
names so the new independent Rust-name guard cannot mask it. This changes
static metadata layout, not the wire format, and supplies no free-storage or
target-fit claim. All funded integration/overlap requirements remain open.

Freeze `compiled_accessor_rejects_swapped_rust_to_wire_associations` before
its first hosted run. Its two synthetic compiler records are present with
literal associations `(id, buyeruid)` and `(buyeruid, id)`; each lookup must
refuse as `InvalidAction`, not optional absence. Publish this control against
the existing wire-only lookup, then apply the Rust/wire association check
only after its intended hosted RED. Retain all seventeen original view cases
for GREEN. Additional inline controls independently vary compiled owner,
field, child declaration and disposition components, and verify a later
fact refusal clears selected TIDs without reallocation.

The same-owner TID extraction adds two exact mutation owners to the source
receipt: `Source::clear_canonical_tid` and `Imp::clear_canonical_tid`. Its
source census grows from eight to ten, retaining all original eight and all
three removal rules. Pin the exact trait and both complete typed impls,
including the read getters, before using either clear body. Refuse missing
delegation or impression growth inside the new clear owner. No old-body
fallback, missing-source exemption, weakened completion assertion or new
source file is authorized by this mechanical expansion. Hosted source-proof
GREEN is still required. Delegated final review was unavailable at the agent
quota; direct source inspection is not independent approval or execution.

The first binding-checkpoint run at `659ab1a3` did not reach the intended
swapped-association RED. Secure job `160783381292` stopped at two stale
macro-output assertions (`22 passed; 2 failed`); selected-schema job
`160783380990` also reported seventeen old two-argument `Field::of` calls in
the existing metadata proof fixtures. Guest/native lint reported Copy-input
conventions, shadow bindings, trait-import/Option-return style, the scoped
workspace assertion's semicolon form, and one missing before-index length
assertion. Correct these in one batch without changing the wire-only lookup
or regression expectations. Preserve the two macro controls by pinning both
Rust and wire names, add the independent length assertion, and keep the exact
TID getter source pin synchronized with its equivalent `?` spelling. Setup,
compilation and lint failures are not behavioral RED or full acceptance.

At `28935ef0`, strict default Clippy job `160786003988`, all three WASM
check jobs, and all four application-artifact jobs passed. Secure job
`160786125403` then executed the macro units successfully but stopped in
compiler conformance: four stderr snapshots retained the old single-line
`Field::of` signature excerpt. All four still produced the required refusal
diagnostics; update only those nine observed source-excerpt lines, preserving
the exact error messages, help, spans and remaining expected output. Batch
that repair with the frozen atomic-selection seed below, leaving the
wire-only accessor lookup unchanged for its required RED. Do not interpret
the interrupted previous matrix or these component passes as whole-feature
acceptance.

At `e8a2b9d1`, secure job `160790702404` reached the intended behavioral
RED. All seventeen original view cases and the three owner/disposition/
cleanup controls passed. The swapped-association control failed with
`left: Ok(())` versus `right: Err(InvalidAction)`. All eight atomic-mask
cases failed against the constructor scaffold. The existing command
`cargo test --locked -p auctioneer-provider -p auctioneer-exchange -p auctioneer-core --all-targets`
reported:
`test result: FAILED. 354 passed; 9 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.02s`.
The field-metadata compiler conformance and immutable inventory steps passed.
Native lint independently rejected one new `assert!(Result::is_ok())`;
retain its positive check with `expect`, without weakening the lint policy.

Following that executed RED, require the metadata record's actual Rust name
and wire name to match the borrowed slot. Check coordinate bindings before
omission but copy coordinate values only after disclosure permits them.
Implement the one caller-prepaid selection transaction for both response
sinks: validate scope/workspace, validate every operation before mutation,
intersect restrictions without resurrection, taint after any invalid
operation, and clear/discard on callback failure. Retain all frozen tests.
These remain private test-staged components, not funded live integration;
the next pushed head needs hosted GREEN and the unchanged complete matrix.

Freeze the next typed-settings projection controls inside the existing
`bidder_settings_compile` consumer, not a new child build or test target.
The same generated role maps expose `project` with a selected-owner
predicate. Before semantic implementation, publish its empty-map scaffold
against literal primary-only, sibling-only, none and all selections, with
both General entries present. Retain and compare the authoring policy, then
drop its scope before reading projected General/enrichment/analytics values.
Verify false/zero-capable typed fields, list contents, optional-string
ownership, redacted Debug, and selected-but-absent settings. Module secret-reference
declarations now refuse pending #69; earlier checkpoint evidence below records
the superseded field support, not an available credential projection. Keep all existing
consumer controls. Actual assertion failure, not missing-method compilation,
is required RED. The eventual implementation copies only selected entries;
it does not grant funding, construct a module or relax `ModulesUnavailable`.
Batch the observed `c03d4392` native/guest field-pattern lint repair with
this seed. Return the prepaid mask directly through the consumed transaction
instead of destructuring an unused field; no allowance or assertion changes.

At `554f2048`, settings job `160799358836` executed the new consumer and
confirmed its intended RED: `left: Object {}` versus the literal selected
`fake_general_settings` object with threshold 7, two domains and its fake
credential reference. The existing target reported
`test result: FAILED. 24 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 568.17s`.
The previous 32-case copied-core settings contract and all remaining
compiler-consumer cases passed. This is assertion RED, not the separate
generated scaffold's no-effect-binding Clippy failure. Following that RED,
replace the scaffold with generated selected-entry copies, deriving Clone
only on each concrete Settings/Entry. Empty compiled maps remain empty;
nonempty maps test the selector before cloning. Remove the temporary
binding rather than adding a lint allowance. Retain every consumer assertion
and require hosted GREEN at the fixing head; no core/runtime activation,
funding, footprint or whole-feature acceptance follows from this projection.

At `bd104db6`, secure job `160804334398` completed successfully. Every
named view/mask control passed; the exchange binary reported
`test result: ok. 363 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.99s`.
Native strict lint, all three guest checks and all four application-artifact
jobs also passed. These are component results, not complete feature delivery.
Settings job `160804334342` executed all projection assertions and reached
the original consumer success marker, but its strict stdout oracle correctly
refused the additional progress line introduced by the new control. It
reported `24 passed; 1 failed` at the exact-output comparison. Delete only
that new progress print; retain the original exact-output assertion, success
marker, exit-status check and every old/new behavioral assertion unchanged.
Require current-head hosted GREEN, not an inferred pass from reaching the
marker. Batch this repair with a normal merge of main's two archive refreshes
through `898320ad`; preserve their artifact bytes and the additive history.

At fixing head `f7261720`, settings job `160809369887` completed successfully:
`test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s`
and `test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 370.76s`.
Secure job `160809369995` passed, including the unchanged 363-case exchange
binary (4.76s), all 21 view controls and all eight mask controls. Twenty-four
of the 25 checks passed, including both independent schema source-proof jobs,
every native feature lane, evidence producers, all guest checks and every
application-artifact/packaging owner. The remaining schema compiler job
`160809370068` failed strict Clippy, not a waived full-matrix pass: the
canonical-TID negative-control match used a wildcard Stmt fallback.
Its diagnostic names `work/caller/mod.rs:9703` and
`clippy::wildcard_enum_match_arm`. Commit `ae20bbfe` replaces that fallback
with all four explicit existing statement variants, preserving the guarded
branches, panic, original assertions and lint policy. Hosted re-verification
is required; no local Cargo or lint execution occurred.
Batch the namespace tests-first seed below in the same normal push rather
than cancelling this completed run or claiming its matrix was GREEN.

- [x] Add provider-owned `src/general_plan.rs`, re-exporting
  `general::GeneralPlan::try_new` with the existing `ModuleConfigError`.
  Borrow `GeneralStages` only during construction; return an owned plan of
  bounded ordered static linked-descriptor references, with private fields
  and no unchecked/default constructor or mutators. Apply the existing `GeneralStages::validate` rules
  first, returning the fixed modules.general/invalid pair on structural
  failure. Share pure non-installing `GeneralPlan::validate_activation`
  across construction and generated policy admission, not a second conflict
  algorithm. Pin the
  conflict to `{ field: "modules.general", reason:
  "protected_reader_receiver_writer_conflict" }`. Add core's
  `PolicyValidationError::Module(ModuleConfigError)` to retain this exact
  pair at the public policy API. Exchange's General plan slot accepts only
  the checked value; existing bidder-only `AuctionPlan::new` cannot bypass
  module admission. Qualification/funding stay separate. Add inline
  boundary tests plus the two named direct-exchange cases below; no factory
  is constructed by validation and no new test target is added.
  Inline direct-boundary tests independently reject duplicate names and
  overlength lists with the exact structural pair and adjacent valid positives.
  Move the owned plan into `PreparedState.plan`; add request-owned typed
  `RuntimeModuleSettings` projection beside existing `RuntimeBidderSettings`.
  Factories borrow that state only inside `run`, never the caller's config.
  Charge plan buffers/settings and their overlap before copying under this
  task's unchanged independent-funding gate; no new numeric reserve is
  authorized. Pure policy validation constructs none of that runtime storage;
  retain its existing structural-validation error scratch funding, not a
  zero-allocation claim for every error path.
  In the existing copied-core owner, the retained-lifetime oracle is delivered
  by `finite_general_live_processed_orders_outlive_authoring_policy` and
  `finite_general_live_receiver_writes_remain_scoped`: prepare inside a config
  scope, drop it, then run and verify the original effects and cleanup with
  host services retained separately. Their literal census names replace the
  proposed `prepared_general_modules_outlive_authoring_settings` label; no
  additional child is implied. Keep
  the settings-first preparation API and avoid self-referential/unsafe lifetimes.
  Component progress was first recorded 2026-12-26; the dated reconciliation
  above supplies the later installation/live evidence:
  - [x] Implement the owned checked plan and shared non-installing activation
    validator, including core's exact module error and generated callback order.
  - [x] Verify all 21 private canonical view controls and eight prepaid mask
    controls at `f7261720` (secure exchange: 363 passed, zero failed).
  - [x] Verify selected typed settings survive the authoring scope for all
    three roles through the actual compiler consumer at `f7261720` (25 passed,
    zero failed), preserving strict decoding and the original stdout oracle.
  - [x] Install the checked plan/settings in funded PreparedState and consume
    them through actual factories/live stages. Complete the independent
    storage/overlap review before activation; no free reserve is implied.
- [x] Complete representative copied-core authorization/required-fact pairs
  through the existing recipient evaluator and host restrictions for all
  roles, using General's local activity mapping without a fictional vendor.
  Resolve authorization once; construct only permitted fields, never a raw
  copy followed by scrubbing. Test each independent regulatory/activity/host
  denial and mandatory versus optional facts before construction/secrets/I/O.
  Under the reviewed protected-data extension, bind General's finite supported
  facts to existing compiled `FieldId` descriptors and shared TID ownership;
  reuse `scrub::decision::action`, parent removal and the existing coordinate/
  IP transform, never clone-and-scrub or another classification table. Keep
  exact/coarse requirements distinct, preserve original impression indices,
  and do not reinterpret full-width IP keep bits as coarsening. Test each
  receiver's already-applied disclosure independently from General's grants;
  do not recover withheld originals or infer precision from value equality.
  Preserve COPPA Geo-parent removal and existing masked-IP behavior. Test each
  positive read and each independent denial/absence, no shadow substitution,
  required exact versus optional coarse, and the approved owner-wide output
  restriction, including inactive stages and optional-absent requirements.
  Under `Coarsen`, independently use an already-rounded coordinate pair and
  an already-masked IP: required exact takes case (c), optional exact returns
  a coarse-tagged value even though the transform leaves its value unchanged.
  Assert before-state presence and equality so removal/malformed inputs cannot
  satisfy the controls. Independently use full-width IPv4 and IPv6 keep bits:
  optional coarse omits and required coarse refuses, never mislabeled coarse.
  Run the full matrix as inline private view-builder units taking closed
  `GeneralFactRequirement` values directly; do not mutate a discovered
  descriptor or build a child per combination. Keep representative
  admitted optional-exact observed as coarse and required-exact case-(c) paths in the fixed
  catalog. The conditional fake program's routing effect proves the fact and
  precision observed; the required skip has a fixed warning and no effect,
  with its same-`Always` invoked positive under the same declaration.
  Coarsen the representative reader only through General's host
  `allow_precise_geo = false`, with `allow_fetch = true`, usable consent,
  user SF1 opt-in under enforced SF1 (or explicitly unenforced SF1), IDs
  allowed and false CCPA/LMT/COPPA. Use IPv4 keep bits below 32 (the
  existing 24-bit setting). The required user_id must remain available.
  For the required-exact negative, configure unconditional on-invoke rejection
  so a wrong call with no fact is as observable as one with a coarse fact.
  The local General composition must have no bidder vendor terms: pin the
  explicit activity/regulatory/host formula in the specification. On GDPR-
  applies traffic without any bidder-vendor consent, the positive
  fixes usable consent and user SF1 opt-in alongside independently allowed
  local activities/host ceilings. Under the directly approved local-privacy
  amendment, vary missing SF1, unusable consent, out-of-scope traffic,
  pre-exemption CCPA with `nosale: ["*"]` and absence of the host-ceiling
  source independently. A denied recipient still cannot receive those facts
  at its receiver stage. These use the one resolved privacy decision, not
  synthetic `pass_id`/`pass_geo` grants or a new consent parse.
  Also hold GDPR enforced but switch SF1 enforcement off: usable consent
  without the opt-in permits exact geo; unusable consent withholds IDs but
  permits exact geo. Vary no other ceiling/activity in those two cases.
  The full local-formula matrix is inline beside the privacy evaluator, not
  in the view builder. Keep these literal admitted copied-core cases,
  matching item 13 and the coverage table:
  `local_general_gdpr_without_bidder_consent_reads_exact`,
  `local_general_optional_exact_observed_coarse`,
  `local_general_required_exact_denial_skips_always`,
  `local_general_required_exact_permitted_runs_always` and
  `local_general_required_exact_precision_predicate_rejects`. They use the fixed
  reader and specified independent input flips, not undeclared TID or
  user-keywords facts. Retain the separate Exact-predicate positive and
  every full inline matrix control; pin all actual added literal names in
  `EXPECTED_TESTS` before the first run, not from observed passes.
  Ordinary-recipient batch, frozen 2026-12-26 before hosted execution:
  add borrowed `modules::RecipientRequirements` in config and the closed
  privacy-owned `PrivacyContext::recipient_decision` result for Rtd/Analytics.
  These are compiled declarations and resolved grants, not another operator
  configuration, consent decoder or activation path. Seed only deny/refusal
  behavior so the real authorization positives fail at assertions first.
  After confirmed hosted RED, reuse the existing full consent/LI legs and
  publisher-restriction lookup without bidder-only exceptions or basic
  downgrades. Intersect the original context's independent policies and actual
  role/name activity/host ceilings; missing authority stays a fixed refusal.
  Shape validation must have one allocation-free owner shared with discovery:
  preserve its current nonzero vendor, nonempty consent-purpose list, distinct
  IDs and existing purpose 1-10/special-feature 1-12 vocabulary. Delete the
  discovery copy rather than retaining parallel predicates. No bound is added.
  Move only the identical encoded-fixture resolution and enforcing-host setup
  into privacy's existing testkit; retain every General input, assertion and
  independent expected grant. Freeze these two config inline controls:
  `recipient_requirements_preserve_existing_manifest_shape_boundaries` and
  `recipient_requirements_borrow_the_complete_existing_vocabulary`.
  Freeze these 17 inline privacy controls in the ordinary recipient owner:
  `recipient_work_requires_real_vendor_consent_even_without_activity_rules`,
  `recipient_host_fetch_is_an_independent_work_gate_for_both_roles`,
  `recipient_data_ceilings_do_not_cross_authorize_domains`,
  `recipient_exact_geo_requires_declared_sf1`,
  `recipient_exact_geo_requires_user_sf1_optin`,
  `recipient_exact_geo_requires_gvl_sf1`,
  `recipient_work_requires_every_declared_purpose_and_gvl_basis`,
  `recipient_legitimate_interest_requires_its_own_user_and_vendor_bits`,
  `recipient_publisher_restrictions_cannot_be_bypassed_by_declared_basis`,
  `recipient_activity_rules_match_the_actual_non_bidder_role`,
  `recipient_work_cannot_use_bidder_only_consent_bypasses`,
  `recipient_unavailable_identity_and_unsupported_role_never_mint_grants`,
  `recipient_deleted_vendor_is_unevaluable_even_with_real_user_consent`,
  `recipient_transmission_activities_withhold_only_their_own_domains`,
  `recipient_independent_policies_survive_bidder_no_sale_exemptions`,
  `recipient_sf1_permission_uses_the_resolved_enforcement_scope` and
  `recipient_unusable_consent_cannot_inherit_out_of_scope_permissions`.
  Use encoded consent and actual GVL/GCL resolution with a real authorized
  positive, flipping each independent input rather than manufacturing grants.
  Full default/insecure hosted workspace lanes execute privacy's inline units;
  secure's dependent privacy build alone is not execution of these controls.
  Preserve all existing targets, jobs, assertions, workload limits and funding.
  This component cannot close the live recipient/caller/funding requirement.
  Hosted seed `83903ae3` passed formatting, then strict Clippy required the
  existing General owner to move from `module_decision.rs` to
  `module_decision/mod.rs` when the ordinary-recipient child was added.
  Apply that conventional move without a path attribute, lint allowance or
  assertion change. No semantic RED is credited from the lint failure.
  Actual declaration RED at `83903ae3`: secure job `160852729522`,
  `cargo test --locked -p auctioneer-config --lib --test root_shape --features build-support`,
  exited 101 after
  `test result: FAILED. 477 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.59s`.
  The new shape control reached its empty-purpose assertion; the complete-
  vocabulary positive and all existing discovery controls passed. Later
  invalid rows in that first failing loop were not yet executed. Replace
  the scaffold with a bounded, allocation-free distinct-ID check using the
  existing vocabulary and make manifest discovery borrow that same owner.
  Preserve the fixed discovery error and every existing assertion. Privacy
  authorization RED/GREEN and final full-matrix verification remain required.
  Actual recipient RED at the same seed: default workspace job
  `160852729528` ran the unchanged no-fail-fast workspace command (exit 101).
  The privacy binary reported
  `test result: FAILED. 316 passed; 16 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.81s`.
  Insecure workspace job `160852729705` independently reported the same
  316/16 split (2.62s). All 17 new cases executed: the deleted-authority
  refusal passed; the other 16 reached the intended deny/refusal scaffold,
  after their real resolver/setup preconditions, rather than a build error.
  All original 315 privacy cases passed. Later rows after an early assertion
  still need GREEN execution and are not claimed covered by the RED result.
  Implement consent/LI requirements through the unchanged shared basis legs
  and publisher restriction lookup, with both enforcement flags true and no
  bidder-only bypass. Keep work, independent transmission domains and SF1
  separate; retain the original resolved context and explicit host answer.
  Do not introduce another consent parse, permissive constructor or fallback.
  This API does not activate modules or fund their callers. Full hosted GREEN
  and independently reviewed live ownership remain undelivered requirements.
  The fixing head `32955732` passed fanout strict Clippy. Guest strict Clippy
  reached five existing new-unit integer literals in typed COPPA/LMT/GDPR
  fields and required their inferred `i32` suffixes. Add only those suffixes;
  preserve all values and assertions, without an allowance. Keep native
  behavioral execution distinct from whole-matrix GREEN and rerun the full
  unchanged matrix on the lexical fixing head.
  Source review of the existing resolver found that its out-of-scope
  `permissive` shape deliberately retains no GVL. Honor the already-frozen
  out-of-scope positive: require the original GVL/vendor only under active
  GDPR enforcement, while declaration shape, host and independent activity/
  CCPA/LMT/COPPA gates still apply on both paths. Do not fetch another list,
  reparse consent, alter the resolver or weaken that assertion. The enforced
  path retains missing/deleted/unevaluable-authority refusal and the same
  shared full-basis checks. Remove the now-unreachable permissive branch from
  the enforcement-only basis helper rather than keeping another fallback.

  Recipient component GREEN, 2026-12-27, at `ad75c558`: all 25 unchanged
  hosted checks completed successfully. Default workspace job `161289490420`
  and insecure workspace job `161289490409` both executed all 17 frozen
  recipient controls with the original resolver and assertions. Their config
  and privacy binaries respectively reported:

  ```text
  test result: ok. 478 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.58s
  test result: ok. 332 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.81s
  test result: ok. 478 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.65s
  test result: ok. 332 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.54s
  ```

  Full run `52159658723` also completed schema job `161289490537` with
  1,180 ordinary source cases, 350 compiler controls and 327 development
  source cases, all with zero failures. Native and guest lint/build/packaging
  owners passed. This is component verification, not live module execution,
  target qualification or whole-feature acceptance. The next contextual
  wire-type seed still requires its own actual assertion RED and full GREEN;
  the remaining live ownership and funding requirements below stay open.

  - [x] Execute the frozen declaration and 17 real-resolver recipient controls
    RED at `83903ae3`, with all original privacy cases retained.
  - [x] Implement the one shared shape validator and ordinary recipient basis,
    activity, host, independent-policy and SF1 evaluator after that RED.
  - [x] Execute all 17 recipient cases and the unchanged full matrix GREEN
    at `ad75c558`, including both native workspace lanes.
  - [x] Bind those decisions to discovered runtime recipients, independently
    funded views/settings/instances, live invocation and analytics completion.

  Extend privacy-owned `HostRestrictionSource` with the required, no-default
  `module_restrictions(Component<'_>) -> Option<HostRestrictions>` method.
  Every source, including the standalone unrestricted source, explicitly
  implements module-role support. Test an absent source and a present source
  with no General answer independently, each refusing request-time activation
  under the case-(b), auction-scope row before factory/view/hook/dispatch.
  Test a present explicit permissive answer and independently denied ceilings;
  do not turn missing capability into a mandatory-fact skip or bidder fallback.
  The unrestricted source must explicitly return `Some` with all five ceilings
  true for General/Rtd/Analytics; a Bidder component passed to the module
  method returns `None`. The absent/no-General-answer tests are direct-exchange
  or custom-host cases, not the normal handler's explicit source. Assert fixed
  no-bid wire fields plus exactly one operator WARN
  `general_host_ceiling_unavailable`, without module/request/consent/payload
  text. The absent source is a named direct-public-exchange case in the copied
  General support module, building `AuctionPlan` from the child catalog via
  checked module-plan/funding APIs, not extracting private PreparedAuction
  state. It checks projected body fields/log and no factory/dispatch, not
  HTTP status. Its permissive positive is also direct `run_auction`, with
  `Some(source)` and the identical checked plan/funding. The present/no-answer
  case uses normal core services. Item 13's planned explicit-rejection
  handler assertion owns HTTP 200 through the same no-bid projection;
  today's handler does not already cover `nbr = 0` for missing support.
  Original expiry is checked first and emits no host-capability/host-skip
  diagnostic when it wins; explicit rejection has no missing-capability WARN.
- [x] Complete composed acceptance of the directly confirmed `allow_fetch` rule.
  With a present false General answer, skip that owner for the whole request
  before factory/view/hook; continue with one operator-log WARN
  `general_host_execution_denied` per skipped owner, naming only its compiled module key, never a requested bidder name or protected data, and no new wire `ext.warnings` entry. Keep it distinct
  from case (c) and the missing-source WARN. RTD/analytics false refuses
  work before provider/input/summary/credentials/I/O;
  do not describe this as an existing non-bidder gate. Use immutable original
  decisions rather than a later host/config read.
  Enforce co-activation during policy construction through the existing
  `ModuleConfigError` at `modules.general`, across all immutable stages of
  operator-active owners with no host input; enforce it in the public
  provider `GeneralPlan::try_new` boundary too. Retire the unapproved request-time
  proposal. A false host answer cannot make a forbidden policy valid, and such a
  policy reaches neither host queries nor factories. After valid policy/
  resource-capability admission and original expiry, collect/check all
  General host answers before skip logs. A denied A plus missing B emits
  only the one `general_host_ceiling_unavailable` WARN and fixed no-bid.
  Original expiry emits neither; explicit rejection emits no missing-source
  WARN. Remove host-skipped owners only from execution and the per-request
  analytics read union; case-(c)/optional absence do not remove declarations.
  Missing General host answers still fail the auction; missing RTD/analytics
  answers retain their recipient-work/activation refusal scope. Admission-time
  qualification/funding/bounds still apply, but a skipped hook acquires no
  per-invocation view/action/state reservations. Independently flip only the
  host fetch flag for all three roles, with true positives and forbidden
  factory/view/secret/I/O negatives; analytics also forbids summary creation.
  Pair each recipient construction sentinel with its authorized same-program
  positive. Test that an answer which would skip reader or writer cannot
  lift policy-time co-activation refusal; test valid siblings, unchanged wire
  outcome for host skip, and RTD's unchanged tmax when not invoked. These
  written channel/ordering corrections still require review; no extra
  maintainer decision or live gate is implied.
- [x] Add the specification's named cases to the same copied-core owner and
  exact `EXPECTED_TESTS` census before execution:
  The planned `direct_general_plan_refuses_reader_receiver_writer` assertion
  is consolidated into the existing
  `effective_policy_refuses_linked_reader_writer_conflict_before_unavailable`
  case: known child descriptors pass through public `GeneralPlan::try_new`
  and match the exact conflict error with no factory/host query.
  The planned `direct_general_plan_allows_reader_mask_only_writer` positive
  remains in the existing
  `auction_plan_retains_checked_general_order_and_selected_settings_after_policy_drop`
  consumer, which permits that pair through the same public API.
  Consolidation preserves all existing cases and the literal child census;
  proposed labels do not require duplicate tests.
  Core's independent negative must expose that exact pair in
  `PolicyValidationError::Module`, not pass on any `ModulesUnavailable` or
  unknown-name error.
  `general_host_mixed_denied_missing_prefers_unavailable` uses a valid reader/
  processed-writer policy, A denied and B missing, in both answer orders:
  exactly one missing-capability WARN, no skip WARN, fixed no-bid and no
  factory/dispatch. `module_host_fetch_controls_same_programs` keeps the
  identical General constructor sentinel for false/true, expecting normal
  completion versus the exact caught payload. Its separate identical
  Always processed-rejection pair expects true to reject and false to skip
  with real bidder dispatch, operator-only skip log and no wire skip warning.
  `analytics_host_skipped_reader_leaves_read_union` holds recipient ID denial
  and all other grants/declarations fixed; only General allow_fetch changes:
  false must allow real summary/delivery, true must suppress
  summary/factory/secrets/I/O. Retain the paired constructor oracle as well;
  do not deactivate the reader in policy or grant the recipient IDs.
- [x] Refuse fold-equal host and request aliases against every compiled module
  identity, including inactive, target-excluded and reference-only definitions.
  Refuse module/public-bidder identity collisions at discovery. Reuse one
  generated all-definition identity table, not eligible factory registrations,
  a handwritten list or a bidder vendor identity. Test exact and Unicode-
  folding collisions, independent disabled states, both alias paths and
  noncolliding positive controls before removing `ModulesUnavailable`.
  Next tests-first namespace batch, frozen before hosted execution:
  `bidder_collisions_reserve_every_module_even_when_it_cannot_link`,
  `bidder_module_collisions_use_the_shared_unicode_folding_rule`, and
  `emitted_module_identity_table_includes_every_unlinked_definition`.
  Use the existing discovery fixtures and config unit owner, with exact/
  Unicode-folded names, a middle-of-list public bidder collision, unrelated
  adjacent positives and every role. Independently vary feature exclusion,
  partial-adapter refusal and reference-only disposition. The generated identity
  table must use all discovered definitions, not linked factories; this table
  is data only and grants no serving eligibility. First publish the pure
  discovery guard scaffold and the source-output control; keep the build,
  host-alias and request-alias callers unwired until intended hosted RED.
  Reuse the existing copied-core settings workspace for a real build control:
  after executing the copied-core contract, add a reference-only, all-adapter
  noncolliding General declaration and require a successful library build.
  Maintainer amendment, 2027-01-01: partial adapter declarations now refuse discovery until CLI authoring is target-aware. Replace the former off-adapter linked-membership positive with refusal controls independently omitting each of the four adapters; retain all feature/factory/namespace controls. All valid fixture declarations, including reference-only owners, name all four adapters. No target-aware compatibility path is retained.
  Replace only that owned fixture with a reference-only `fake_wire_base`
  declaration, first asserting the public bidder definition is present, and
  require the fixed namespace refusal from the real provider build. Remove
  only the two owned fixture files/directories before the unchanged resource
  variants. Preserve all original 32 cases, allocation assertions,
  source/scratch/time/output caps and the same workspace; add no test target
  or new child workspace. This prevents a unit-only guard from passing while
  its build integration remains absent.
  The existing typed module consumer additionally calls the actual public
  `is_reserved_name` entrypoint for all four discovered role owners without
  activation, uppercase/Unicode fold equivalents, and independent unrelated
  suffix/prefix names. Its initial empty-table binding must execute RED, not
  a missing-symbol compiler error. Inline provider predicate cases retain
  separate literal present/absent table inputs. After RED, bind the public
  predicate to the one generated unfiltered table; keep no empty-table
  fallback. Add no output marker or weaken the consumer's exact stdout check.
  Batch the actual alias callers into that same hosted RED checkpoint. Install
  one local, reference-only, all-adapter fake_sibling declaration in the
  existing copied-core workspace, without an executable file or active policy.
  Freeze these four additional cases before execution:
  config_callbacks::module_namespace_host_alias_refusal_precedes_callbacks_even_for_inactive_owners,
  config_callbacks::effective_policy_rejects_module_aliases_from_operator_and_product_defaults,
  generated_exchange_settings::tests::module_namespace_refuses_request_aliases_before_disabled_unknown_and_host_fallback,
  and generated_exchange_settings::tests::module_namespace_refuses_host_aliases_without_warning_or_silent_drop.
  Increase only the exact complete dispatch census from 32 to 36, keeping every
  original case and the zero/renamed/duplicate/failed-child refusal controls.
  Resource-only filtered counts become 36 (37 for its zero-test refusal input);
  neither allocation expectations nor resource populations/limits change.
  Remove the owned reference fixture after the full caller run, before the
  existing build-collision and resource variants. Cover exact, uppercase and
  Unicode-folded collisions, disabled name/base, unknown base, request-over-host
  precedence, both product/operator policy origins, no callbacks/construction,
  and independent noncolliding positives. Keep runtime callers unchanged in
  the seed; require intended executed RED before wiring the shared predicate.
  Run the copied-core contract to completion and retain its complete output,
  then execute the build-collision control before asserting the retained child
  exit/census. This batches independent failing branches into one hosted run;
  every original status/census assertion still executes on GREEN. On RED,
  label later resource variants not run rather than calling them passing.
  Hosted RED at `8c5bb6ed`, 2026-12-26: secure job `160829440513`
  executed the three source controls above with
  `test result: FAILED. 473 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.64s`.
  The two guards refused adjacent noncolliding inputs and the generated
  unfiltered table was absent (0 versus 1 expected function), as intended.
  Settings job `160829440519` compiled and ran the complete copied-core child:
  `test result: FAILED. 32 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s`.
  All original 32 cases passed. Both policy cases accepted the collision and
  both alias paths returned an admitted alias instead of BadInput. The real
  subsequent noncolliding library build succeeded; the colliding reference
  build also succeeded and failed the independent refusal assertion. The
  ordinary generated consumer separately failed on its first reserved-role
  identity. Outer target: `23 passed; 2 failed` (381.03s). These are executed
  assertion failures, not missing symbols or failed setup. Later allocation
  variants did not run at RED and are not credited as passing.
  Implement one unfiltered identity table and bind its predicate directly,
  without the empty-table scaffold. The provider build checks the full
  unfiltered config-data public declarations before adapter/feature selection.
  Core checks effective host aliases at its shared namespace boundary;
  exchange checks both alias paths before unknown/disabled/fallback handling.
  Reserved bounded names also refuse before an oversized base can trigger
  host-row dropping; add that adjacent 65-byte synthetic base row to both
  existing caller tests, retaining all previous rows/assertions and census.
  Preserve existing name byte checks and noncolliding precedence/drop rules.
  Update the bidder-authoring rules to explain reservation versus eligibility.
  The same batch corrects the four exact strict-lint errors at the seed head:
  a shadowed feature binding and three missing unit-closure semicolons. No
  warning allowance, source-proof waiver, resource or runtime activation change.
  - [x] Freeze and execute discovery/table/public-predicate/build/caller RED.
  - [x] Implement their single-table hard cut after the recorded failures.
  - [x] Verify all 36 actual copied-core cases, both consumer/build controls,
    and the unchanged allocation variants at `ae703eb2`, as recorded below.
  - [x] Verify the complete hosted matrix on the final lint-fixing head.
    Keep the enclosing namespace/Task-7 acceptance unchecked until then.
  At `ae703eb2`, strict hosted Clippy identified two needless raw-string
  literals in the generated identity function's documentation. Quoted `///`
  tokens were serialized as raw doc attributes. Emit the same two strings
  through explicit plain `#[doc = "..."]` attributes, consistent with the
  neighboring generator. Preserve the emitted function, table, predicates,
  every assertion and the warning policy; no lint allowance is introduced.
  Actual semantic GREEN at that head: secure job `160834521597` passed,
  including all three named discovery/table controls and
  `test result: ok. 476 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.65s`.
  Its exchange binary retained all 363 cases with zero failures (2.78s), and
  provider ran 1,274 cases with zero failures and the unchanged nine
  environmental ignores (2.09s). Settings job `160834521572` executed
  `test result: ok. 36 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s`
  and `test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 542.95s`.
  That completed the actual reference-only alias controls, public predicate,
  positive/negative real builds and unchanged 1/256/512-definition allocation
  variants, with their original charge/peak/retained oracles. The same job's
  later strict Clippy failed only on the two generated doc literals above;
  do not describe that whole job or matrix as passing. Retain these executed
  component results while rerunning unchanged full CI for the lexical repair.
  The next strict pass at `b710be9c` confirmed the generated-doc correction,
  then identified two alias-owner diagnostics in native and guest lanes:
  missing backticks around BadInput in a doc line, and a 102-line resolver
  against the existing 100-line lint. Correct the doc and extract the host
  identifier admission into one small private helper: bound the alias name,
  refuse its reserved-module collision, then bound the base. Preserve the
  existing caller warning/drop and every namespace assertion; introduce no
  allowance, new threshold or altered namespace/deadline semantics. Require
  the same full hosted matrix on the fixing head.
  At `1c28dc7f`, all 25 hosted checks completed successfully. Settings job
  `160841149818` passed the existing settings script (exit 0), including
  `test result: ok. 36 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s`
  and `test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 399.12s`.
  Native feature lanes, both schema source owners, all compiler/artifact
  owners and guest/packaging checks passed. This closes the namespace
  component, not the enclosing live Task-7/recipient/funding requirement or
  the later recipient tests-first checkpoint's own RED/GREEN obligations.
- [x] Draft the exact four-seam #268 caller-receipt amendment in this same
  contract and obtain maintainer approval before changing those source windows.
  Cover processed-General, RTD, its tmax calculation and receiver General,
  including the complete `run_auction` prefix and every receipt consumer.
  The maintainer's explicit `continue` authorized this scope on 2026-12-18;
  the specification records that decision. No receipt implementation, numeric
  reserve, timing value or completed proof is implied by this approval.
- [x] Derive and review view/patch/scratch/growth/state ownership and overlap
  before invocation. Freeze the positive bidder window and construction/
  credential allowance before observations; do not invent a number to unblock
  hooks or treat existing reservations as free funding. Unfunded activation
  refuses without provider construction or invocation.
  Read-only owner audit, 2026-12-27; evidence inventory, not approved numbers:

  | Existing owner / entry point | Remaining derivation before installation |
  | --- | --- |
  | Core `AuctionResourceProfile::new` and `AuctionFunding::prepay/ensure` | Reuse the existing six receipts and additive input path. Checking a receipt's capacity does not reserve extra bytes or prove unused capacity exists. |
  | Core `auction::audit::construction_costs` and `PreparedState` | The compiled inline state/failure/frame/ledger layouts are already charged. New inline handles are not evidence for the heap behind them; account for pointees and overlap separately. |
  | Provider `GeneralPlan` | Price all five order-vector capacities, partial construction and retained original/clone overlap before copying. Static descriptor references are not copied descriptor payloads. |
  | Generated role `SettingsMap::project` and the planned core `RuntimeModuleSettings` | The selected copies are implemented, but the core aggregate/install is not. Bound string/list allocations, every list's elements and source/destination overlap; scalar/optional fields stay inline. |
  | General factories, private view and selection owners | Bound boxed implementation state, TID/scope/fact backing storage, prospective request/actions, scratch, growth and last-consumer receiver state. Existing borrowed/prepaid helper APIs do not acquire their backing storage's funding. |
  | Completed response and analytics handoff | Retain the originating decision and separately funded minimal summary/instance/payload/transport through admitted post-egress completion/abandonment. Do not borrow the caller config or presume auction receipts cover a later owner. |

  Preserve `prepare_auction`'s settings-first, authoring-lifetime-independent
  signature. Its existing `prepare_state` projection point and consuming
  `run` future are the installation/borrow boundaries. The next owner-local
  evidence belongs in existing General-plan units and the existing isolated
  generated-settings allocation/compiler owner; no new pool, config, target,
  job or whole-auction proof. This audit grants no bound, reserve, numerical
  adequacy, runtime installation or activation; those remain unchecked.

  Follow-up read-only review narrows the first funding package without
  authorizing it. Keep inline plan/settings headers in the actual
  `PreparedState` construction charge. Identify their additional heap peak
  separately inside the existing catalog Context input; do not add an
  equation term or infer spare space from a total receipt. For move-owned
  plan construction followed by selected settings projection, the candidate
  requested-storage expression is `max(P_peak, P_ret + S)`: `P_ret` covers
  all five order-vector capacities, `P_peak` includes earlier vectors and
  old/new backing overlap during growth, and `S` covers selected present
  string lengths plus string-list backing and element
  copies. An owner appearing in multiple stages is selected once for settings.
  A retained original plus a plan clone is a different, additional population;
  moving the accepted plan avoids that unbounded-clone shortcut.

  This is an unapproved lifecycle expression, not a numerical reserve or a
  physical allocator bound. Before using it, independent review must bind
  the exact Result-collect, Vec growth and String/list clone paths, partial
  failure/cleanup, toolchain and target allocation applicability. Retain source
  config capacity and source/destination overlap under its own existing owner;
  selected destination lengths cannot replace source capacities or fund
  unrelated retained settings. Module string/list fields have no universal
  per-field size ceiling, so the installed accepted envelope and borrowed
  demand check remain explicit missing prerequisites. Allocator rounding,
  metadata, fragmentation, internal scratch and allocation success are not
  discharged by this requested-byte expression. Keep view/action/instance
  and post-egress ownership as their separate still-required derivations.

  Pre-copy data-demand batch, frozen 2026-12-27 before hosted execution:
  generate `SettingsMap::projected_data_bytes(selected) -> Option<u64>` in
  the existing role renderer. It measures selected initialized string bytes
  and string-list cells using the compiled String layout, without cloning
  settings, looking up secrets or constructing providers. Empty/scalar-only
  data contributes zero; checked overflow must refuse. It explicitly does
  not measure source spare capacity, inline map/record headers, allocation
  rounding/metadata, physical heap or a complete funding bound. No cost scalar
  is installed and no new numeric premise is approved by adding this helper.
  The existing S lifecycle expression still requires its separate review.

  Maintainer applicability amendment, 2026-12-28: qualify the admitted domain
  explicitly in the same existing resource record/token. Add selected settings
  data bytes, string-list elements, distinct active owners and five named stage
  counts as mandatory host-evidence maxima, not operator knobs or new reserves.
  The existing Context fact supplies the complete physical/storage/overlap
  premise for every policy in that domain. Logical bytes remain applicability
  data, not a derivation of allocator overhead or physical sufficiency.
  The earlier unapproved S/P candidate is not used as that upper-bound authority
  and is not a prerequisite for controllers admitted by the complete qualified
  fact under the maintainer's clarification. The source-bound domain/lifetime,
  actual profile and receipt joins remain mandatory. Also reject actual selected
  initialized settings larger than the complete Context total: this is only a
  necessary consistency floor, never a substitute for its qualification.
  - [x] Add a pure checked selected list-cell measurement through the same
    generated SettingsMap owner, preserving the existing byte query and its
    list-cell storage contribution. Empty strings contribute cells; unselected
    fields and source spare capacity contribute nothing to selected demand.
  - [x] Publish domain-identity and demand-boundary controls in the existing
    provider/core units and actual settings compiler consumer. Vary every
    independent dimension, cover equality/one-over/overflow, count one owner
    across multiple stages once, and retain every original matcher/profile
    assertion and resource variant.
  - [x] Implement exact expected/record domain matching and borrowed-policy
    demand construction after hosted RED. Reuse one role/name selector for
    measurement and projection; no caller-authored count record may authorize
    itself, and no constructor, secret lookup or clone runs during measurement.
  - [x] Join that accepted domain to the installed complete profile and existing
    receipt consumers before any selected copying or live invocation. Root and
    supplemented receiver limits remain independently checked; no missing fact
    becomes zero, a fallback or an assumed spare reservation.

  Reviewer-confirmed simulation scope, 2026-12-29: use a finite fixture case
  inventory, not a new general production clone proof. Name typed-admission
  cloning and committed/prospective staging overlap explicitly; bound the fixed
  request, policy, program, action and response shapes and refuse fixture drift.
  Reuse the existing copied-child allocation tracker to check that independent
  inventory, never to select a reserve equal to an observed peak. Bind the real
  native input tuple and the complete Context contribution through the existing
  aggregation/profile/prepayment path. Keep setup, auction and post-egress
  owners distinct, and all target-certification gates unchanged.

  Native input bridge, 2026-12-29: extract `resource_inputs(catalog_costs)` from
  the existing `config_funding_support::install` owner without changing its
  target literals, workload adjustments, SDK caps or installation assertions.
  Resolve actual compiled construction/metadata/default inputs with the
  existing core APIs. The unchanged installer consumes that same tuple; the
  copied-core plan/settings case additionally checks the three SDK caps,
  literal product-default bytes and forwarding of compiled owners. Keep all
  48 child cases, 25 parent controls and resource variants unchanged. This is
  test-input plumbing, not the missing finite module-storage witness, a
  physically accepted Context cost or executable module qualification.

  **Finite native live-controller review packet, 2026-12-29.** This is the
  initial closed corpus and a requested-storage inventory for review, not an
  installed bound. Use `core::test_support::bidder_fixture::registry()` and its
  canonical provider `FakeBidder`; do not install generated integer-probe or
  `fake_wire_*` metadata as a bidder implementation. Add only the existing
  config alias `fake_alias -> fake_aaa`. Other registry identities are not
  requested. Preserve the registry's ordinary capabilities and endpoint.

  The proposed literal request is below; implement valid JSON fixtures with
  `serde_json::json!`. Banner dimensions reuse the existing canonical core
  fixture. Bidder declarations are the only impression extensions. Omitted
  fields remain absent/empty, not arbitrary optional input to this witness.

  ```json
  {
    "id": "fake_module_auction",
    "imp": [{
      "id": "fake_imp", "banner": {"w": 300, "h": 250},
      "ext": {"prebid": {"bidder": {"fake_aaa": {}, "fake_alias": {}}}}
    }],
    "site": {"domain": "publisher.example", "publisher": {"id": "fake_account"}},
    "user": {"id": "fake_user"},
    "device": {"ip": "198.51.100.42"},
    "regs": {"gdpr": 0}
  }
  ```

  Use empty `RequestHeaders`, explicit `UnrestrictedHostRestrictions` and one
  `FakeClock` at `OffsetDateTime::UNIX_EPOCH`, without advances in these initial
  rows. Resolve the ordinary auction deadline from the existing native tuple;
  do not invent a fixture work/stack limit or replace product timing defaults.
  No URL, header copy, extra media, transaction ID, supplement, FPD, currency
  list, arbitrary RawValue or protected-data field beyond those above belongs
  to this initial request. Assert the normalized before-state, including any
  inline fill/IP transformation, rather than assuming the input IP is public
  or that a missing optional fact was disclosed. This GDPR-zero corpus does
  not replace the independent TCF/opt-out evaluator controls. Add the same
  independently authorized TCF corpus later if a composed TCF row is needed.

  Let R/W/B name the existing immutable declarations
  `fake_general_reader`, `fake_general_writer`, and
  `fake_general_receiver_writer`, respectively. Each selected owner has
  `forbid_factory = false`; every General setting not listed here is absent.

  | Corpus row | Checked stage lists and exact closed settings |
  | --- | --- |
  | A, both orders | Processed `[R,W]` and `[W,R]`; bidder-request `[]`; raw, aggregate and final `[W]`. R: `processed_action="exclude"`, `processed_when="present_user_id"`, `processed_index=0`. W: `processed_action="block_receiver_names"`, with the response settings below. |
  | A response product | Independently choose `raw_action` and `aggregate_action` from `"continue"`, `"error"`, `"exclude"`. Supply the corresponding index `0` only for `"exclude"`; omit it for the other actions. Independently choose `final_selected` from `1` and `2`. These are the complete parameter rows, not new test targets or a replacement census. |
  | B | Processed `[]`, bidder-request `[B]`, all response lists `[]`. B: `receiver_action="block_receiver_name"`. No reader coactivation and no capability change to W's bidder-request declaration. |

  The original immutable roster is `fake_aaa` then `fake_alias` in the
  participation B-tree's order: two receiver identities, each containing
  original impression index `0`, with requested-entry indices `0` and `1`.
  Both canonical names resolve to `fake_aaa`. R's exclusion removes original
  entry `0`; it must not compact or rebuild that roster before W observes it.
  W receives both original names in either order and can add at most those
  two distinct `badv` strings. B adds only its own requested name per receiver.
  No `bapp`, category, taxonomy or media-code addition is in these programs.

  Compose recipient rows from the existing `recipient_document(false, false)`:
  enrichment key `fake_enrichment_recipient`, endpoint
  `https://recipient.example.test/patch?role=enrichment`; analytics key
  `fake_analytics_recipient`, endpoint
  `https://recipient.example.test/report?role=analytics`. Preserve its request
  timing `17/29` and analytics lifetime `31` milliseconds as fixture inputs,
  not synchronous-work/stack evidence. Keep the existing canonical
  `Run { request: Send, response: Decode { remaining: None } }` adapters,
  immutable access/recipient declarations and exact endpoint validation.
  The initial successful module response bodies are `{"id":"1"}` for
  enrichment and `{"id":"delivered"}` for analytics, status 200 and no
  response headers. Context patching and the live analytics summary must
  reflect actual engine outcomes; do not copy the separate factory unit's
  synthetic summary counts into a live auction.

  Reuse the canonical core bidder response shape, once per surviving receiver:
  `id="fake_response"`, `cur="USD"`, one seat `"fake_upstream"`, one banner
  bid with `id="fake_bid"`, `impid="fake_imp"`, `price=1.5`,
  `adm="fake_creative"`, `crid="fake_creative_id"`, `w=300`, `h=250`,
  `mtype=1`; all other bid fields absent. Status is 200 with no headers.
  These are finite payload values, not new resource ceilings. In A there is
  at most one decoded candidate when the reader's processed exclusion commits;
  a privacy-denied reader can leave both receivers active. Price at most two
  candidates in either A or B. Stable candidate IDs are assigned over the actual bundles
  before masking, never assumed equal to receiver/requested-entry indices.
  A raw/aggregate error discards that invocation's mask; exclusion can only
  remove an existing candidate; a failed final observation cannot restore one.

  Requested-storage notation below is checked arithmetic, evaluated from the
  pinned source and native layout, not a fitted coefficient:

  - `V(T,n) = n * size_of::<T>()` for `slots(n)`/fresh exact-capacity buffers;
    zero capacity requests no backing. Inline Vec/Option headers are charged
    by their actual parent, not as a second heap allocation.
  - `L(s) = s.len()` for a fresh cloned/to-owned string or boxed name. Source
    storage uses its separately enumerated retained capacities, not `L(s)`.
    The pinned `Vec::clone`/slice `to_vec_in` allocates initialized length;
    `String::clone` follows its byte Vec. Partial clones overlap their source.
  - `G(T,c,n)` follows the pinned RawVec amortized-growth branch, including its
    `min_non_zero_cap(size_of::<T>())`; `reserve_slots` instead follows
    `try_reserve_exact`. Charge old and new allocations together during
    realloc. `F(T,n)` follows the actual fallible/filtering collect path and
    its size hints, not a claim that capacity equals output length. The source
    leaves are `library/alloc/src/{vec,slice,string,raw_vec}` in the pinned
    toolchain. For the actual Result-collect sites, core's GenericShunt has
    size-hint lower bound zero: alloc's `spec_from_iter_nested` starts a
    nonempty destination at `min_non_zero_cap(size_of::<T>())`, then follows G
    if more entries need growth. Zero entries allocate nothing. This fixes F's
    algorithm, rather than leaving a fitted collector multiplier. The range
    collect in candidate_ids uses its TrustedLen upper bound instead.
  - `M(K,V,k)` prices the pinned B-tree node layout plus recursively owned
    keys/values. For the enumerated small maps, verify k fits one leaf using
    `library/alloc/src/collections/btree/node.rs`'s own capacity, then bound
    its parent pointer/index, length, key and value arrays with their actual
    alignment/padding. Empty maps allocate no node. No empirical map factor
    or general typed-request multiplier is substituted.

  Source keys in the inventory are filenames plus item names; bind the final
  reviewed source/build identities before installing any record. Each row
  names requested heap storage; separately retain the existing native frame/
  construction layout owner for inline state and partial-construction cleanup.

  | Source owner / operation | Finite requested-storage expression and lifetime |
  | --- | --- |
  | Core `test_support/bidder_fixture.rs::registry` | Existing three canonical registry/info/FakeBidder owners are setup storage. Record the OnceLock/Box-backed baseline and its retained payloads even if initialized before allocation tracking; do not charge a duplicate registry to each auction. The config alias map adds its actual node and cloned name payloads under its existing owner. |
  | Core `auction/prepare.rs::admit_input`, typed branch | For the initial typed request q0, clone heap `H(q0) = V(Imp,1) + sum L(s)` over request id, impression id, site domain, publisher id, user id, IP and the two bidder keys, plus the single nonempty `BTreeMap<String,Value>` leaf of `ExtImpPrebid::bidder`. Its two empty parameter objects add no map nodes. Other typed records are inline and other collections empty. Charge the caller's source capacities separately while q0's clone/normalization is live. Enumerate newly initialized normalization/patch/hoisting fields before using H for a later request shape. |
  | Provider `general_plan.rs::GeneralPlan::try_new` and core `config/module_settings.rs::RuntimeModuleSettings::project` | Plan buffers are `sum_s V(&GeneralRegistration,n_s)`: A stage populations `(2,0,1,1,1)`, B `(0,1,0,0,0)`. The approved live-cutover representation additionally owns `B(GeneralPlan)`; it moves the checked plan without cloning those buffers. The runtime Box change awaits its own hosted assertion RED; charging the pointee before that change is conservative overcount, not evidence it is already applied. Independently sum the listed selected setting-string lengths; absent lists/scalars add no heap. E/A add their selected endpoint lengths. Count authoring/partial-projection overlap and the recipient-reference collect buffers; do not use the demand byte helper as its own physical oracle. |
  | `exchange/run/modules.rs::OriginalModuleScope::{capture,requested}` | `V(BidderName,2) + V((usize,usize),2) + L("fake_aaa") + L("fake_alias")`, plus `F(RequestedEntryFacts,2)` for the Result-collect returned by `requested`. The original vectors and boxed name bytes survive membership filtering through their last receiver/response attribution consumer. Borrowed requested/canonical string views add no new payload. |
  | `exchange/run/modules.rs::ModuleHostSnapshot::{capture,insert}` | One Vec of `(Component<'static>,Option<HostRestrictions>)`, reserved with `Vec::with_capacity(sum_s stage_entries + enrichment.len() + analytics.len())`. A reserves seven cells but initializes four unique role/key answers; B reserves and initializes three. Charge `V((Component<'static>,Option<HostRestrictions>),7)` for A or the corresponding three-cell buffer for B, never only A's deduplicated length. Components borrow static declaration keys; there is no String clone or separate payload. Capture queries each exact role/key once, retaining None as unavailable, and every controller reads the same immutable answers. Keep the backing through the last grant/decision consumer; post-egress keeps issued grants, not a later host-policy lookup. The snapshot's header is inline in its actual caller/frame unless that caller explicitly boxes it. |
  | `general/execution.rs::GeneralExecution::{new,initialize}` and `general/instances.rs` | A has two unique General owners, B one. Charge the `GeneralInstance` slot capacity and actual canonical FakeGeneral Box layouts once per constructed owner; lazy initialization may retain an instance across stages. Include the initial disclosures buffer, temporary host-answer buffer, replacement disclosures buffer and their overlap during initialize. E/A boxes use their actual view/program layout, not another implementation or authoring settings clone. |
  | `execution.rs::RequestBacking::new`, `impression_views` | With one original impression, `RB(q) = V(ScopedImpression,1) + V(ImpressionBacking,1) + V(ImpressionSlot,1) + V(ImpressionTid,1) + V(&str,d)`, where d is the current `badv` length (A at most two, B at most one per receiver). `bapp/bcat` and all four media-code backing lengths are zero. Add `V(ImpressionFacts,1)` from `impression_views`. TID capacity is still one even though no TID is populated. Protected GeneralData is borrowed/inline, not a retained string copy. |
  | `execution.rs::{processed_stages,invoke_processed,accept_processed}` | In addition to RB/facts and `H(q)` for the prospective clone, include `V(usize,1)` original indices, `V(usize,e)` selected indices, `V(RequestedEntryFacts,2)` visible capacity, and separate outcome/staged/accepted masks plus `V(bool,2)` membership workspace when live (e is visible-entry population). The workspace covers the original mask, not a potentially smaller visible-entry list. The committed request, prospective request, prior retained snapshots and newly captured snapshots overlap until commit/discard; the original caller request also remains live. Partial builds and refusal use the same prefixes, not zero storage. |
  | `general/blocking.rs::{stage,union_strings}`, canonical closed programs | Starting with absent `badv`, A performs at most two distinct inserts and B one per receiver. Price the `"badv"` map key/node, copied requested-name strings and the Value-array push path G, including old/new backing. The sorted proposal-index buffer owns `V((usize,bool),p)`, where these closed calls each propose one name; charge both call prefixes conservatively and the inline iterator/header in the existing frame owner. Two checked counters track old/new affected-subtree nodes and bytes. The final full-request check remains independent. Include growth before immediate admission, even if later discarded. No other blocking-field growth is authorized by this corpus. |
  | `execution.rs::{retained_processed,RetainedBlocking::capture,prepare_retention,commit_retention}` | Only an owner selected for a raw/aggregate reader retains blocking state. Capture one `Arc<OwnedRoot>` and its string arrays/payload per processed owner, shared by that owner's surviving receivers. Each receiver owns `V(OwnedImpression,1)` with no media-code payload. Temporary impression backing/facts, original-index and included-entry buffers remain additional rows. In A only the writer retains, up to two receiver cells and two domains in one shared root; removed receivers retain nothing. Price the Arc allocation through the pinned `arc_bound`, staging `V(RetainedBlocking,2)` and retained table, including prior/new overlap. Replacing the same owner/receiver key releases its older capture; there is no append-only history. |
  | `execution.rs::{invoke_receiver,accept_receiver}` | B has two sequential receiver invocations, each with original-index slice length one, RB/facts and prospective H(q). Its owner has no later raw/aggregate reader, so it allocates no retained blocking snapshot or table. Owners with such a reader retain only the continuing receiver and replace its prior key. Per-bidder requests and their ordinary source/projection owners remain independently live. |
  | `run/modules.rs::{CandidateIds,candidate_ids,scoped_bids,selected_bids}` | Map keys are the actual bundle identities (at most the two original receivers, including an empty bundle if retained for warnings). Charge `M(BidderName,Vec<usize>,k)`, every cloned key byte, and each range-collect `V(usize,b_r)`; sum b_r is at most two in either profile, including the privacy-denied-reader case. Masking retains allocated capacities. Add F for each returned ScopedBid vector; one impression allows at most one final selected winner. IDs are stable after removals, not renumbered or inferred from vector position. |
  | `execution.rs::{candidate_backing,candidates,select_responses}` | For n supplied candidates, charge `V(CandidateBacking,n)`, `V(CandidateFacts,n)`, outcome `V(bool,n)`, per-invocation scope `V(usize,f)`, transactional mask `V(bool,f)` and selection workspace `V(bool,f)` (f is the current visible count). Candidate `adomain/cat/attr` fields are absent, so their nested buffers are zero. The backing, retained states and ordinary decoded bundles overlap through raw/aggregate processing. |
  | `execution.rs::{blocking_backing,blocking_views,final_response}` | For a response owner with r retained receiver states, include `V(BlockingBacking,r) + V(OwnBlockingState,r)` and, per state, `V(&str,d) + V(ImpressionFacts,1)`. Raw response materializes only its current receiver; aggregate materializes that owner's retained receiver set. No owned strings are copied by these views. Final observation additionally builds its own candidate backing/facts and temporary identity mask for the selected population, while retained states still live. |
  | `execution.rs::{add_warning,record_drops}` and `run/modules.rs::append_warnings` | Use each closed row's actual fixed warning count, exact-reserve steps and source-owned fixed text lengths. Temporary and destination warning vectors overlap during transfer. A masks one original receiver; error/final mismatch rows add their fixed warnings without dropping earlier bookkeeping. Warning bundle keys/payloads belong to their ordinary response owner and must not be counted as free or counted twice. |
  | Core `auction/analytics.rs::{AnalyticsPayload,PendingAnalytics,AnalyticsOperation}` | Separate post-egress rows retain only the owned summary, selected analytics SettingsMap/endpoint, recipient/grant vector, operation/start/future boxes, constructed request and transport/completion state. Keep `AnalyticsFunding`'s existing AuxPermit and OwnedAuxWorkReservation through cleanup. Price payload, host Arc references and any overlapping original auction snapshot explicitly; no request, original scope or completed response may be retained as a shortcut. |

  **Prepared/caller ownership closure for independent challenge.** Extend only
  this same finite corpus in the existing copied-core
  `generated_general_modules` consumer with canonical `bidder_fixture`; no
  dynamic target is involved. Applicability is enforced by the test host:
  canonically serialize the borrowed input and module policy and require exact
  byte equality with the same single frozen literal case BEFORE constructing
  or installing qualification, calling prepare_auction, projecting settings,
  cloning a typed request or constructing any provider. A request from one row
  and policy from another is not a match. Unknown bytes refuse as unsupported
  corpus without a qualification token or fallback to the broad profile.

  Each reviewed finite privacy variant must have its own literal request/
  policy row and explicit matching authority, host ceilings, clock, advisory
  headers and transport program; no consent, opt-out or authority wildcard is
  implied by the GDPR-zero base row. A reviewed variant not yet entered in the
  literal table remains unsupported by this fixture installation, not exempt
  from the separately mandatory evaluator/integration controls. Include the
  table's complete finite variant set in the requested-storage maximum before
  installing the witness. Source fixture construction/spare capacity retains
  its separately inventoried setup owner; byte equality does not turn source
  capacities into initialized lengths or certify physical allocator overhead.

  The accepted native profile and its original workload/resource caps remain
  unchanged. A one-impression literal witness does not cover arbitrary inputs
  admitted by the broader profile, including its 100-cap populations. The
  logical applicability box alone is not that certificate; the fixture cannot
  reuse its accepted fact for another in-domain request. Keep this closed-case
  simulation private to the existing child rather than expose it as serving
  qualification. Positive config validation remains separate from the actual
  portable missing-qualification refusal and every runtime admission join.

  Use `B(T) = size_of::<T>()` for a fresh Box's requested pointee allocation,
  retaining its target alignment as a separate layout leaf. Use `AR(T)` for
  the pinned std Arc allocation layout: its actual strong/weak atomic fields,
  then T, including repr/alignment padding. Arc clones only add handles in
  their parent; charge each shared allocation once. These are compiler/source
  layout expressions, not allocator rounding or new reserve coefficients.

  | Exact current type / construction | Allocation and overlap rule |
  | --- | --- |
  | Core `auction/operation.rs::PreparedState.modules: Option<Box<PreparedModules>>` | New requested heap `B(PreparedModules)`. PreparedModules owns `RuntimeModuleSettings`, enrichment/analytics declaration Vecs and optional request/analytics timings. The map headers and timings are inline in that Box; selected string/list allocations and the two declaration buffers are separate rows. |
  | Core `auction/prepare.rs::prepare_state` | Actual declaration buffers use `.map(resolve_ROLE).collect::<Result<Vec<_>, _>>()`; charge F for one enrichment and one analytics reference, including nonzero minimum capacity, not V of their initialized length. All five General buffers are moved into AuctionPlan. RuntimeModuleSettings projection is performed while the authoring policy still exists. |
  | Exchange `plan.rs::AuctionPlan::with_general_plan`, approved Box cutover | Charge the actual native `GeneralPlan` pointee once in A and B, in addition to all five source-owned order buffers above. The pointer belongs to AuctionPlan's inline owner. Ordinary construction has no plan or Box. No plan clone is reached by this corpus; an additional clone would require a separate buffer history. The one-pointer field-size control is tests-first; do not infer runtime cutover from this formula. |
  | Exchange `context.rs::ModuleExecutionInput` | Contains one borrowed qualified-resource reference, data-only ModuleExecutionSelection and two optional timing values. Its constructor only admits/borrows; it allocates nothing and owns no settings, plan or declaration buffers. The local Option and AuctionContext reference live in the actual consuming-run frame. Public type layouts can be obtained directly without a getter. |
  | Exchange `run/mod.rs::run_auction` | The actual caller boxes GeneralExecution, boxes `underlying.clone()` as module_root, and later boxes OriginalModuleScope. Add `B(GeneralExecution)`, `B(BidRequest) + H(normalized request)` and `B(OriginalModuleScope)` respectively, beyond their heap children already listed. The original prepared normalized request remains live while the mutable root and any prospective clone exist. An inline Box pointer in the frame does not pay for its pointee. |
  | Exchange `general/execution.rs::GeneralExecution` | Inline plan/settings/clock references, deadline, both root/receiver construction limits, ProjectionBinding, maximum synchronous duration, GeneralInstances, disclosures, initialized flag, blocking table and optional pending processed/receiver outcomes all belong to `B(GeneralExecution)`. Its Vec backing, fake Boxes, owned blocking strings/media and pending outcome masks/warnings do not. |
  | Core `auction/analytics.rs::AnalyticsAdmission` | Inline `Arc<AnalyticsHost>`, total lifetime and AnalyticsFunding; no Box or new ledger is constructed by try_admit. AnalyticsFunding owns one AuxPermit and one OwnedAuxWorkReservation. Their Arc clones retain the existing gate/work allocations rather than duplicate them. Missing admission releases prior partial owners. |
  | Core `auction/analytics.rs::AnalyticsPayload` | Inline AnalyticsSummary, Option<analytics SettingsMap>, recipients Vec header and copied ResolvedIsolateLimits. Its heap is exactly the selected analytics setting payload plus the actual recipient vector backing. AnalyticsRecipient contains a static registration reference and originating RecipientGrants, with no owned strings. The payload constructor consumes/moves its arguments. |
  | Core `auction/analytics.rs::{PendingAnalytics,AnalyticsOperation}` | bind_owned moves admission/payload into PendingAnalytics. Completion moves payload/funding into AnalyticsOperation and clones only existing host transport/clock Arcs. The PostEgressStart Box and later LocalBoxFuture are distinct allocations; count their actual compiler layouts during the handoff overlap, not B of a trait-object pointer. No request/General snapshot belongs in either owner. |
  | Core `auction/result.rs::{CompletedAuction,CompletedResponse}` | Each holds pending analytics inline, not in another Box. into_wire_response moves the same pending owner; finish takes it exactly once. Response projection/funding remains its existing owner. Pending analytics and its heap survive until actual completion/error/cancellation, not merely until response construction. |
  | Core `auction/analytics.rs::AnalyticsHost` and runtime `aux_gate.rs`, `aux_work.rs` | Setup retains `AR(AnalyticsHost)` and its existing transport/clock/executor/gate/work shared allocations. AuxGate itself has inline counter/capacity; AuxWorkBudget has inline limit/in-use counter. Acquiring a permit or reserve_owned adds no new ledger allocation. Record setup owners outside a reset allocation baseline; do not silently omit them. |

  Instantiate the retained General heap explicitly, rather than an unspecified
  "receiver state" reserve. A's largest writer-first state is
  `B(GeneralExecution) + V(GeneralInstance,2) + 2*B(FakeGeneral)
  + V((registration,GeneralDisclosure),2) + V(RetainedBlocking,4)
  + 4*V(OwnedImpression,1) + 4*V(String,2)
  + 4*(L("fake_aaa") + L("fake_alias"))`.
  The four snapshots are two processed owners times two original receivers;
  the four separate string buffers each contain both domain names. B's state
  is `B(GeneralExecution) + V(GeneralInstance,1) + B(FakeGeneral)
  + V((registration,GeneralDisclosure),1) + V(RetainedBlocking,2)
  + 2*V(OwnedImpression,1) + 2*V(String,1)
  + L("fake_aaa") + L("fake_alias")`.
  Nested media-code buffers are zero for this corpus. These retained terms
  exclude call-local capture/staging buffers, old/new table realloc overlap,
  initial/replacement disclosure overlap and pending outcome mask/warning
  buffers: add the separately listed source rows when they coexist. Do not
  multiply owned payload merely because its pointer table is reallocating.

  **Cumulative requested-allocation formula, 2026-12-29.** Use the approved
  conservative alternative to a tight phase maximum: add every fresh allocation
  request in every bounded success/refusal branch. Mutually exclusive branches
  may both be charged. Reallocation contributes each new backing request,
  including the initial one; summing those requests already covers old/new
  overlap, so do not add the old backing a second time at each growth step.
  Cumulative requested bytes bound live requested bytes, not allocator metadata,
  rounding, stack use or RSS. All arithmetic is checked; overflow refuses.

  For the following equations, `V`, `B`, `L` and M_layout have the meanings
  above, with map-node layout excluding separately priced key/value pointees.
  `P(T,n)` sums every capacity requested by n pushes starting from an empty
  Vec, following pinned RawVec's minimum nonzero capacity and growth recurrence.
  `F(T,n)` sums the corresponding actual Result/filter-collect allocation
  requests, not just its final buffer. In-place collection is safely covered
  by charging its source backing and a hypothetical fresh destination F;
  these are alternatives being conservatively added, not proof of two actual
  allocations. Exact-reserve buffers use their source's capacity sequence.

  Define H(q) recursively on each finite typed-request body selector: sum the
  initialized-length Vec/Box/String clone requests, every nonempty small-map
  node, and recursively owned Value keys/arrays/strings. Optional inline typed
  records contribute no separate header allocation. For q0 this is the typed
  admission row above. Later selectors are the exact normalized qN, contextual
  qE, processed qP with badv absent or the two original names, and per-receiver
  qB with at most its own name. Enumerate finite privacy field omissions/fills
  and bidder-map pruning in these selectors. H never includes arbitrary
  normalized input or source spare capacity. Price new Value construction
  separately: `J(v)` follows the literal tree's constructors, map insertion,
  array push/reserve and owned string paths. H clones initialized arrays; J
  charges their actual growth. No generic typed-request multiplier applies.

  The per-case coefficients are fixed by source loops, not free demand inputs:
  one impression I, two original receivers R, one E and one A; in profile A,
  `(g,p,r,s,f)=(2,2,0,3,1)`, in B `(1,0,2,0,1)`. Here g is unique General
  owners, p processed owner invocations, r receiver invocations, s raw plus
  aggregate invocations (two raw plus one aggregate), and f final-response
  visits. Privacy/failures may reduce these counts but cannot increase them.
  The final visit's backing is included even when B's final owner list is
  empty. Use two candidates for either profile; one winner for final views.

  Let `SV(d)=V(ScopedImpression,1)+V(ImpressionBacking,1)
  +V(ImpressionSlot,1)+V(ImpressionTid,1)+V(&str,d)
  +V(ImpressionFacts,1)`, with all other root/media arrays empty here.
  Let `Capture(d)=SV(d)+V(OwnedImpression,1)+V(String,d)
  +sum_domain L(domain)`. A uses d=2 and B d=1 as conservative ceilings.
  Empty domain arrays and partial snapshots are prefixes of these terms.

  | Cumulative auction summand | Explicit source-derived selector/body |
  | --- | --- |
  | Admission/preparation | `H(q0)+B(PreparedModules)+B(GeneralPlan)+F(&EnrichmentRegistration,1)+F(&AnalyticsRegistration,1)+sum_stage V(&GeneralRegistration,stage_len)+S_G+S_E+S_A`. `S_G` is exactly the selected action/predicate string lengths in the corpus table; `S_E/S_A` are the two literal endpoint lengths. Lists are absent; scalar values add no allocation. The authoring source remains separately owned during this projection. The plan-pointee term conservatively includes the approved, still tests-first Box cutover. |
  | Caller root/scope/host | `B(BidRequest)+H(qN)+B(OriginalModuleScope)+V(BidderName,2)+V((usize,usize),2)+L("fake_aaa")+L("fake_alias")+F(RequestedEntryFacts,2)+V((Component,Option<HostRestrictions>),h)`, where h is seven for A and three for B. The host snapshot header is inline, not boxed. |
  | General initialization | `B(GeneralExecution)+V(GeneralInstance,g)+g*B(FakeGeneral)+2*V(GeneralDisclosureEntry,g)+V((&GeneralRegistration,Option<HostRestrictions>),g)`. Two disclosure allocations are initial and replacement; include the temporary host answers. No clone of protected facts is hidden here. |
  | Processed view/transaction, each of p visits | `V(RequestedEntryFacts,2)+2*V(bool,2)+V(usize,1)+V(usize,2)+SV(2)+H(qP)`. Add the single outer processed identity `V(bool,2)` once, also in B. The two per-visit masks are staged/accepted; include both even on discard. |
  | Processed retained capture, each of p visits | `V(usize,1)+V(RetainedBlocking,2)+2*(V(usize,2)+Capture(2))`. Add retained-table exact-reserve allocations `V(RetainedBlocking,2)+V(RetainedBlocking,4)` for A. Prior owned pointees remain live but are not cloned merely because the table reallocates. |
  | Receiver transaction, each of r visits | `V(usize,1)+SV(1)+H(qB)+V(RetainedBlocking,1)+Capture(1)`. Add B's retained-table allocations `V(RetainedBlocking,1)+V(RetainedBlocking,2)`. The already existing per-bidder request and original root are not replaced until commit. |
  | Closed blocking growth | Once for A, charge the new badv map node if absent, two owned `"badv"` entry-key conversions, `P(Value,2)` and both copied receiver-name strings. For B charge one node/key/one-name array per receiver. `serde_json::Map::entry` converts its Into<String> key before checking occupancy, so A's second key conversion is not free. Existing cloned badv payload belongs to H; new union insertions belong to this row. Charge both before any post-apply refusal. |
  | Stable IDs and caller response views | One small `BTreeMap<BidderName,Vec<usize>>` leaf, both cloned name payloads and two `V(usize,1)` range collections. Add two raw `F(ScopedBid,1)`, aggregate `V(ScopedBid,2)+2*F(ScopedBid,1)`, and final `F(ScopedBid,1)`. Dropping/masking elements does not return the retained capacities. |
  | Raw/aggregate driver views | For a visit with n candidates, use `V(CandidateBacking,n)+V(CandidateFacts,n)+2*V(bool,n)+V(usize,n)+V(BlockingBacking,2)+V(OwnBlockingState,2)+2*(V(&str,2)+V(ImpressionFacts,1))`. Charge twice with n=1 and once with n=2 in A; none in B. These are separate invocation allocations while retained snapshots remain owned. Candidate adomain/cat/attr arrays are absent. |
  | Final visit | `V(CandidateBacking,1)+V(CandidateFacts,1)+V(bool,1)` in both profiles. No final callback can resurrect a removed candidate; failed selection/observation only adds its bounded warning branch. |
  | Fixed warning/diagnostic construction | Enumerate each `initialize`, `request_commit`, `record_drops`, response invocation and caller fallback site with its enclosing finite loop above; sum its exact-reserve/push requests and J of its fixed warning/error entry. A callback site can add its fixed failure warning or at most R drop warnings; include both branches cumulatively. Transfer to the engine diagnostic owner adds its fresh entry/map/string requests without subtracting the temporary General/RTD warning buffer. No warning text contains raw callback errors. |
  | RTD | The exact request/decode `Wire_E` row below (including its canonical fake Box once), `H(qP)` prospective clone and J of the approved contextual insertion. The current successful body adds only the approved contextual video mapping from `{"id":"1"}`; charge new keys/maps/strings even if the prospective clone is later discarded. Earlier General/root/retained source allocations remain included. |
  | Terminal analytics collection/transfer | `V((BidderName,bool,bool,bool),2)+L("fake_aaa")+L("fake_alias")+V(AnalyticsReceiverFacts,2)+B(AnalyticsProjection)+Q(c)+F(AnalyticsRecipient,1)+S_A`. Q is the source recipient buffer's constructor request, not its initialized length. Destination collection may reuse Q's backing; adding the fresh F still bounds both alternatives. The extra S_A is a real selected-settings copy while the PreparedModules source is still live. |

  **One-call common wire reuse, not a new URI model.** Use the existing full
  [per-call summands in runtime budget.rs](../../../crates/auctioneer-runtime/src/budget.rs)
  (outbound_bodies through response), provider
  [outbound_meta_bytes](../../../crates/auctioneer-provider/src/meta.rs),
  and the same
  [bounded-fetch stream owner](../../../crates/auctioneer-runtime/src/budget.rs).
  With every limit taken unchanged from the actual native resource_inputs:

  ```text
  CommonCall = max_outbound_raw_bytes + max_outbound_request_bytes
             + outbound_meta_bytes + OUTBOUND_HEADER_MAP_CHARGE
             + max_decoded_bytes + HEADER_MAP_CHARGE
             + max_decoded_bytes*response_parse_factor
             + max_parsed_nodes*response_node_peak_bytes
             + max_decoded_bytes*(RESPONSE_ASSEMBLY_FACTOR+ASSEMBLY_FACTOR)
             + OUTBOUND_FINALIZE_FIXED_BYTES
  CommonWire = CommonCall + derived.per_stream_peak
  WireOwn(role) = B(canonical FakeRole)
                +V(OutboundBuildError,MAX_RETAINED_SINK_ERRORS)
                +P(AcceptedRequest,1)+F(BidderHttpRequest,1)
                +V(BidderCall,1)+V(BidderCallResult,1)
                +sum_actual_boxed_module_transport_future_layouts
  Wire_ROLE = CommonWire + WireOwn(role)
  ```

  `CommonCall` is the complete existing one-call expression, with the existing
  sequential finalizer allowance charged again for this invocation; it is not
  a new per-byte coefficient. `derived.per_stream_peak` includes transport and
  decoded staging, the existing max-rule decoder and header-stream charge.
  Source joins are provider
  [ModuleRequestConstruction](../../../crates/auctioneer-provider/src/module_sink.rs)
  forwarding to RequestSinkState, unchanged
  [finalize_for_transport](../../../crates/auctioneer-provider/src/finalize.rs),
  and core
  [ModuleTransportAdapter::send_all -> drive_modules -> drive_until](../../../crates/auctioneer-core/src/outbound/module_transport.rs) with the
  same BoundedFetch/StreamGate/limits. Sealed response parsing retains the same
  transport-byte/decoded-byte/node gates. Literal header-empty, uncompressed
  replies and disabled outgoing GPC/compression permit conservative unused
  assembly/compression/header charges. They do not waive any cap or gate.
  Request/response/metadata children covered by CommonWire are not rederived
  as URL internals or added again as their own literal body/DTO heap. The exact
  new sink error/collection cells, fake Box and boxed facade futures remain
  explicit native leaves. Unboxed delivery/run subfutures embedded in an
  already funded frame or Box are not additional allocations.

  **Endpoint cumulative terms, independently reviewed conditionally.**
  Independent advisory source review accepted the cumulative expression for
  only the two literal endpoints
  above: each has n=52 bytes and the exact ASCII host has h=22 bytes. Bind
  Cargo.lock's url 2.5.9, http 1.4.2, bytes 1.12.1, idna 1.1.0 and
  percent-encoding 2.3.2, their reviewed constructors and the native tuple.
  This is not a bound for another URI spelling, IDNA conversion or arbitrary
  in-domain endpoint. Here U(n)=n and D(h)=h; the frozen canonical ASCII
  spellings do not grow. The bytes Shared pointee has
  `BShared=3*size_of::<usize>()`, with its actual target alignment, not a
  three-byte literal or a guessed mirrored struct.

  The source joins are
  [ConfiguredEndpoint::new](../../../crates/auctioneer-provider/src/endpoint_validator.rs),
  config's [validate_configured_bidder_endpoint](../../../crates/auctioneer-config/src/url_safety.rs),
  the generated concrete owner validator/resolver and the shared enforcing
  [module sink](../../../crates/auctioneer-provider/src/module_sink.rs).
  Keep all reviewed terms, even when they conservatively duplicate CommonWire:

  ```text
  Configured(n,h) = 4*U(n)+4*D(h)+(n+BShared)
                  = 5*n+4*h+BShared
  Authoring(n,h)  = 2*Configured(n,h)+U(n)
                  = 11*n+8*h+2*BShared
  Runtime(n,h)    = 5*n+4*h+BShared
  ModuleSink(n,h) = 4*n+h
  PerRecipient   = 20*n+13*h+3*BShared
  AuctionEndpoint = Authoring_E+Runtime_E+ModuleSink_E+Authoring_A
                  = 31*52+21*22+5*BShared
  PostEndpoint    = Runtime_A+ModuleSink_A = 9*52+5*22+BShared
  SetupEndpoint   = Authoring_E+Authoring_A = 22*52+16*22+4*BShared
  ```

  Authoring includes validator, resolver and canonical parse; it is not just
  one Configured callback. AuctionEndpoint includes preparation's authoring
  validation, enrichment's runtime resolver and sink. Analytics authoring is
  in the auction; its runtime resolver and sink belong to the separate post
  owner. SetupEndpoint prices one additional fixture setup-validation pass
  over both roles, outside the per-operation Context/post reservation. Any
  further setup pass adds its full corresponding authoring term. Retained
  source input/policy capacities, canonical-guard JSON/serialization scratch,
  registry/config/profile/qualification owners and shared host Arcs remain
  separately owned setup allocations even if created before tracker reset.
  Projected endpoint strings and the later authorized analytics string copy
  are additional selected-settings allocations, not absorbed by these URL
  terms. Independent review closes this endpoint arithmetic only under these
  source/corpus/native bindings; it does not install qualification.

  The auction candidate is
  `CompleteContext = construction_diagnostic_costs(...).context_per_auction_bytes
  + max_literal_case CumulativeAuction(case)`.
  Existing diagnostic Context is included exactly once; sum the module rows
  conservatively without subtracting unproved ordinary live growth. Existing
  construction_costs separately owns PreparedState/failure, actual handler
  execution frame and shared auction ledger. Do not add those inline/frame
  layouts again. A future embedded in that frame is not a new heap Box.

  Q is source-bound by the published
  [run/analytics.rs::authorized_recipients](../../../crates/auctioneer-exchange/src/run/analytics.rs):
  it allocates Vec::with_capacity(input.selected.len())
  and pushes at most once for each selected owner. This corpus selects one A,
  so `Q(c)=V((&AnalyticsRegistration,RecipientGrants),1)` in both A and B.
  A denied recipient still reaches that one-cell allocation before the empty
  result is dropped. validate_storage's qualified recipient-capacity check
  allocates nothing: that domain cap is not Q's requested capacity. record and
  terminal_summary update inline booleans/counters/Duration; they allocate no
  collection or request clone. Source closure in this actual controller does
  not by itself establish live-fixture behavioral qualification.

  At actual analytics handoff retain the moved source backing or a fresh
  F(AnalyticsRecipient,1) destination. Conservatively charge `2*Q+F` for source,
  any one in-place conversion/shrink request no larger than source, and the
  fresh-collector alternative, even though those branches are exclusive.
  The distinct post candidate is `max_case [S_A + 2*Q(c) + F(AnalyticsRecipient,1)
  +layout(analytics_start_closure_boxed)+layout(analytics_run_future_boxed)
  +layout(analytics_expired_future_boxed)+Wire_A+9*52+5*22+BShared]`. The layout operands here
  are the getter's actual requested pointee sizes. Charging expiry and delivery
  is deliberate branch overcount. AnalyticsPayload/Admission/Pending headers
  are inline; the operation is captured by the start/future layouts, not an
  additional invented Box. `analytics_deliver_future_embedded` belongs inside
  the run future, not another allocation. Acquire the same Aux permit and
  owned work reservation before recipients/settings capture; retain them
  through cancellation/cleanup. An auction Context receipt cannot replace it.

  Main's zero-active cutover is a separate ordinary path. It validates inactive
  settings but has no selected E/A rows or General stage entries, constructs no
  PreparedModules Box and needs no module qualification, Context or post owner.
  It does not evaluate this active-corpus formula or silently enable an owner.
  Unknown/nonempty selections still refuse before factories without admission.

  Core `test_support::module_layouts::{core,analytics_futures}` and exchange
  `test_support::general_layouts` are compiler-only layout gateways, not bounds
  or constructors. Use their exact labels for PreparedModules, driver/backing/
  retained structs and concrete unboxed closure/future layouts. Public types
  can use size_of/align_of directly. The actual delivery helper and paired
  four-layout gateway are present in core auction/analytics.rs. They expose the
  concrete deliver, run_inner, start_factory and drop_expired output types
  before boxing, with completed_at included in the start closure's actual
  capture. The source is no longer a no-delivery scaffold. Raw numeric output
  is not a prerequisite to writing these symbolic expressions; do not measure
  an erased future pointer or charge the embedded deliver future a second time.

  Source closure and remaining witness bindings are explicit:

  1. Terminal construction is closed by published run/analytics.rs: Q is
     exactly one source cell, independently of the qualified capacity argument.
     record and terminal_summary own only their inline counters/flags.
  2. Delivery construction is closed by published
     [core auction/analytics.rs](../../../crates/auctioneer-core/src/auction/analytics.rs). One
     recipient borrows its retained settings/summary, preflights the same serial
     CallBudget, constructs one canonical Send, finalizes without compression/
     GPC, then seals and reads one response. The sole CallBudget is inline;
     no new pool or per-recipient reset is constructed. The one-request call
     Vec uses try_reserve_exact; its actual Box/future layouts are the native
     leaves above. Early exits drop the constructed prefix without retries.
  3. `AP_HOST`: freeze the existing-dependency finite transport script and its
     actual future layout. A move-only bounded host may consume a request and
     return the literal body without payload recording/cloning; if the chosen
     real fanout does more, include its accepted owner/allocations instead.
     Reuse CommonWire only through those identical shared paths/caps and add
     the independently reviewed endpoint terms above without substitution.
  4. Freeze the concrete qN/qE/qP/qB trees, warning-entry trees and privacy
     variants with their constructor paths/capacities; supply the compiler
     layouts (including actual private fake Boxes). These are finite source
     receipts/ABI operands, not a production typed-clone premise. Independently
     accept the finite synchronous/stack facts and native allocator applicability;
     timing inputs/async-frame extent are not those facts.

  **Closed General A/B reuse expression.** This closes the General increment
  first; recipient additions below do not postpone it. Reuse the same literal
  one-impression input, A's two orders/closed response-program product and B's
  receiver writer. No additional privacy/TCF/input rows are admitted by this
  expression. A separately reviewed literal variant must still pass its own
  guard and finite inventory. All terms below remain symbolic native layouts.

  This subsection is the single packet; preceding phase rows are its ownership
  inventory and the temporary note is only an index. Its first whitelist is
  exactly the A/B literal table, empty advisory headers, fixed unrestricted
  host answers, the unchanged native resource_inputs tuple, fixed FakeClock
  without advances and ready status-200/header-empty canonical reply scripts.
  No timeout/pending/error-injection mode or extra privacy/TCF input is admitted
  by this packet. Match the same actual request/policy row and this host mode
  BEFORE q construction/profile installation/preparation/projection/clone/
  factory. The private wrapper owns the closed constructors, presence states
  and source-capacity witness; arbitrary equal-serialization objects or trait
  implementations do not inherit it. Keep q/profile scoped to that matched
  operation. Expected/supplied identity equality is not the storage calculation:
  the value must come from these source expressions and the actual native
  leaves, never a fitted or copied arbitrary number. Unsupported rows refuse;
  the broader native caps and separate component/evaluator controls remain.

  Reusable std/layout evidence is the pinned algorithm and ownership basis in
  [the accepted node/vector packet](../specs/2026-11-22-schema-validation-resources-design.md),
  especially its Node storage, Vector history and 2026-12-08 joint decision,
  and the existing
  [private_struct_slot_bound](../../../crates/auctioneer-provider/tests/schema_heap_layout/mod.rs),
  `fresh_resize_vector` and `append_vector` implementation. Their requested
  allocation/layout rules can be reused with the same compiler/std/backend
  conditions; this is not reuse of an empirical protocol-fixture peak, an
  unrelated work coefficient, or approval of a new population. The protocol
  fixtures' own observations do not prove this typed request's clone count.

  Write `N(K,V)` for one leaf's private-slot bound with fields
  `(parent,MaybeUninit<u16>,u16,[MaybeUninit<K>;11],[MaybeUninit<V>;11])`.
  Eleven is pinned std's leaf capacity, not a new allowance. In the exact
  typed clone trees, `imp.ext.prebid.bidder` has two entries, top-level other
  has at most the one badv entry, and every other typed flat map is empty in
  the General-only case. CandidateIds and warning bundle maps have at most
  the two original names. New insertion and clone therefore need at most one
  leaf for each such map. Empty-but-allocated roots can be conservatively
  charged the same leaf. The optional contextual addition has one content
  member and one context member in two distinct one-entry maps. No claim that
  every serialized response object or arbitrary map fits one leaf is needed.

  Bind presence tags as well as JSON values: the literal impression has
  `prebid=JsonField::Value(ExtImpPrebid)` and `bidder=JsonField::Missing`;
  materialization leaves an empty prebid value and hoists the selected empty
  object into `bidder=JsonField::Value(Value::Object(empty))`. Unlisted optional
  strings/lists/media and RawValue fields stay absent/empty, not arbitrary
  null/object variants. General R is `ProcessedProgram::Exclude` with
  `Predicate::Present(UserId)` and original index zero; W is
  `ProcessedProgram::BlockReceiverNames`; B is `ReceiverProgram::BlockReceiverName`.
  Response controls range only over `SelectionProgram::{Continue,Exclude(0),Error}`,
  and final_selected is Some(1) or Some(2). No custom hook/captured program heap
  is admitted. These exact enum payloads justify the bounded source loops;
  the enclosing native enum/Option sizes remain compiler leaves.

  Let `Names=L("fake_aaa")+L("fake_alias")` and let S be the sum of the five
  initialized typed strings `fake_module_auction`, `fake_imp`,
  `publisher.example`, `fake_account`, `fake_user`. Then
  `H0=V(Imp,1)+S+L("198.51.100.42")+Names+N(String,Value)`.
  This is the exact initialized clone heap before normalization; source spare
  capacity remains setup-owned. `prepare::implicit_fill` removes this
  documentation IP, adds inline site.ext.amp=0 and at=1, copies no empty
  advisory headers, adds no app channel and adds no GPC. Hence
  `HN=V(Imp,1)+S+Names+N(String,Value)` is the normalized clone heap.
  Cold normalization can also initialize `V4_BLOCK` and `V6_BLOCK`: their
  pinned literal arrays contain eight and eleven IpNetwork values and use
  TrustedLen map/collect, so `ColdIP=V(IpNetwork,8)+V(IpNetwork,11)` bounds both
  requests. The CIDR parse is inline IpNetwork construction, not a string copy.
  Keep these process-retained owners in setup inventory even if created before
  the tracker baseline; conservatively include ColdIP in the fixture expression
  as well, rather than require an unverified warm-thread/setup precondition.
  The receiver body hoists empty bidder params to imp.ext.bidder, removes the
  competitor map, may lose protected strings and adds scalar tmax. Its typed
  heap is no larger than the following shared General clone expression:
  `H*=H0+N(String,Value)+L("badv")+V(Value,2)+Names`.
  The H0 IP and competitor-name/node terms deliberately overcover the pruned
  receiver; no unspecified fill or custom Clone is allowed.

  The reached typed Clone sites are admission once (`prepare::admit_input`),
  module-root once (`run_auction`), plus two `invoke_processed` sites in A
  or two `invoke_receiver` sites in B. Thus `HC=H0+3*H*` bounds their cumulative
  requested allocations in either case. These are four clone invocations,
  not four simultaneous temporaries. At most one General prospective request
  exists at a time; A's second invocation borrows the first committed root.
  B can retain both materialized bidder requests while staging one receiver.
  The ordinary typed roundtrip constructs up to two requests rather than
  calling Clone: keep that existing Projection owner and its JSON temporary/
  request overlap distinct. H is not a certificate for serde's constructor
  internals or permission to subtract that ordinary funded owner.

  Define the following fixed constructor expressions from the table above:

  ```text
  Init(g) = B(GeneralExecution)+V(GeneralInstance,g)+g*B(FakeGeneral)
          +2*V(GeneralDisclosureEntry,g)
          +V((&GeneralRegistration,Option<HostRestrictions>),g)
  Scope   = B(BidRequest)+B(OriginalModuleScope)+V(BidderName,2)
          +V((usize,usize),2)+Names+F(RequestedEntryFacts,2)
  Proc    = V(RequestedEntryFacts,2)+2*V(bool,2)+2*V(usize,1)
          +V(usize,2)+SV(2)+V(RetainedBlocking,2)
          +2*(V(usize,2)+Capture(2))
  Recv    = F(usize,1)+SV(1)+V(RetainedBlocking,1)+Capture(1)
  Resp(n) = V(CandidateBacking,n)+V(CandidateFacts,n)+2*V(bool,n)
          +V(usize,n)+V(BlockingBacking,2)+V(OwnBlockingState,2)
          +2*(V(&str,2)+V(ImpressionFacts,1))
  Final   = V(CandidateBacking,1)+V(CandidateFacts,1)+V(bool,1)
  IdsChildren = N(BidderName,Vec<usize>)+Names+2*V(usize,1)
  IdsA    = B(BTreeMap<BidderName,Vec<usize>>)+IdsChildren
  CallsA  = 4*F(ScopedBid,1)+V(ScopedBid,2)+F(ScopedBid,1)
  CallsB  = F(ScopedBid,1)
  GrowA   = N(String,Value)+2*L("badv")+P(Value,2)+Names
  GrowB   = 2*N(String,Value)+2*L("badv")+2*P(Value,1)+Names
  ```

  Proc includes original-index allocation for both invocation and retention;
  its H clone is already in HC. Recv's original-index Vec is the actual
  ReceiverStage::apply Result-collect, including its minimum nonzero capacity,
  not a borrowed slice or an exact one-cell allocation. For these equations,
  Capture(1)'s string payload is bounded by NameMax and Capture(2)'s by Names.
  The only nonempty F/P lengths here are one or two: with native stride s and
  pinned minimum mu, F(T,1)=P(T,1)=mu*s; F(T,2)=P(T,2)=(mu+if(mu<2,2,0))*s.
  These are fresh lower-size-hint-zero collectors/pushes; cloned Vecs instead
  retain their separately listed initialized-length allocation path. SV includes TID
  capacity one even when zero entries are populated. CallsA counts two raw
  and two per-receiver aggregate collections plus one final collection;
  CallsB has no raw/aggregate stage. IdsA and its child backing are retained
  even as masks shrink. B never takes the response-stage map Box branch;
  retaining IdsChildren in GB is conservative overcount, not a second Box.

  Close warning capacities without a guessed reserve. For n emitted elements,
  `T(Ty,n)=sum_{j=1..n} V(Ty,j)` bounds every exact-reserve history across all
  partitioned temporary/outcome Vecs (partitioned triangular sums cannot exceed
  the combined triangular sum). `A(Ty,0)=0`; for positive n,
  `A(Ty,n)=2*max(mu(Ty),2*n)*size_of(Ty)` bounds cumulative amortized backing
  requests, including bulk extend, from an empty Vec. Each successful RawVec
  growth at least doubles the prior capacity; its final capacity is at most
  max(mu,2*n). No reserve/shrink/reset history is silently inserted here.

  The direct General-warning count is bounded by
  `w(g,p,r,s,f)=g+1+p*(1+R)+2*r+s+f`, with R=2. The terms are initialization
  owner/host branches; one callback failure plus up to R accepted drop records
  per processed visit; callback/drop branches per receiver; one per selection
  visit and one final failure. Adding exclusive branches is intentional.
  Thus wA=13 and wB=7 are derived event populations, not budget allowances.
  Caller engine-warning sites contribute `e=R+R+1+1`: receiver construction
  drops, raw failure per receiver, aggregate failure and final failure.
  Let `Msg` be the maximum byte length of the finite fixed strings in
  `warning_message`, `engine_warning` callers and the receiver-drop literal,
  and `NameMax=max(L("fake_aaa"),L("fake_alias"))`. A shared warning bound is

  ```text
  Warn(w) = 2*T(GeneralWarning,w)+A(GeneralWarning,w)
          +(R+2)*A(ErrorEntry,w+e)+(w+e)*Msg
          +N(BidderName,BidderResultBundle)+(w+e)*NameMax
          +A(BidderName,R)+R*NameMax
  ```

  The two exact-reserve histories cover original temporary/outcome emission
  and transfer into the stage outcome; the amortized GeneralWarning buffer
  covers make_requests output aggregation. No payload is cloned by a move,
  but a destination buffer can allocate while its source still exists.
  ErrorEntry buffers cover both early module/prebid sinks and both receiver
  bundles, each pessimistically given the whole warning population. Eager
  bundle-entry name clones and module-drop name storage are included. Message
  strings are fixed categories, never raw callback errors. Existing ordinary
  diagnostic/response serialization owners remain present, not free capacity.

  The General selected strings are
  `SGA=L("exclude")+L("present_user_id")+L("block_receiver_names")
  +2*max(L("continue"),L("error"),L("exclude"))` and
  `SGB=L("block_receiver_name")`; all indices/final counts are inline and
  all list fields absent. Define `VH=V((Component,Option<HostRestrictions>),1)`.
  The two General increments, with recipient lists empty, are now closed:

  ```text
  GA = ColdIP+B(PreparedModules)+B(GeneralPlan)+5*V(&GeneralRegistration,1)+SGA
     +HC+Scope+5*VH+Init(2)+V(bool,2)+2*Proc
     +V(RetainedBlocking,2)+V(RetainedBlocking,4)+GrowA
     +IdsA+CallsA
     +2*Resp(1)+Resp(2)+Final+Warn(13)
  GB = ColdIP+B(PreparedModules)+B(GeneralPlan)+V(&GeneralRegistration,1)+SGB
     +HC+Scope+VH+Init(1)+V(bool,2)+2*Recv
     +V(RetainedBlocking,1)+V(RetainedBlocking,2)+GrowB
     +IdsChildren+CallsB+Final+Warn(7)
  GeneralReuse = max(GA,GB)
  FixtureContext = existing diagnostic Context once + GeneralReuse
                 + DeltaEnrichment + DeltaAnalyticsAuction
  ```

  A's five General cells are `(2,0,1,1,1)` in separate stage allocations;
  multiplication above sums their requested bytes, not one combined Vec.
  The host snapshot capacities are five/one before recipient additions;
  E/A together add exactly two reference-cell capacities, not duplicate
  snapshots. Keeping B(PreparedModules) in both cases does not charge an empty
  policy: both General cases are active. The empty-selection path is unchanged.
  Each case also charges one GeneralPlan pointee. Its five order-vector headers
  are inline in that pointee, while the five/one reference-cell charges are
  their separate initialized backing. This covers source-owned preparation
  and its moved retained state without cloning or charging those buffers twice.
  Runtime now retains `Option<Box<GeneralPlan>>`; the pointer-sized field's
  intended hosted RED preceded this representation change. The pointee and
  each initialized order backing remain separately charged above.

  Independent advisory source review identified one missing pointee allocation:
  run_auction boxes CandidateIds when A has response-stage owners. GA now adds
  `B(BTreeMap<BidderName,Vec<usize>>)` using that native map-header size/alignment
  leaf, beyond IdsChildren's leaf/key/index backing. Its Box handle is already in the
  caller frame. B has no response-stage owner and does not take this Box branch,
  so GB has no corresponding term. Independent advisory source re-review found
  no remaining General arithmetic finding after this correction, including
  the GeneralPlan pointee and all five order buffers. The approved GeneralPlan Box
  is additionally priced above; it does not remove the native/corpus bindings
  or authorize q use before the composed witness is complete.
  Main's HostReadWindow is borrowed inline state with no new heap term; the
  actual caller-frame owner remains separately funded.

  The source-state closure is finite: lazy instance absent/present; privacy
  `Run`/`HostSkipped` or missing host; request `RequestOutcome(Ok(Commit))` or
  `RequestOutcome(Err(GeneralError))` versus outer engine Err with pending
  outcome; response `Committed`/`Discarded` and outer setup Err; final
  `Observed`/`Discarded`. Sticky transaction refusal cannot expose scratch or
  resurrect a mask. Each failure allocates a prefix of the same transaction/
  capture construction and its warning branch; it introduces no retry loop.
  FakeGeneralProgram contains inline closed enum/index controls only, not
  strings, nested heap programs or retained protected data. Root/scope/retained
  tables survive their last consumer; cumulative HC/Proc/Recv/Resp include
  their staging overlap without pretending all four clone calls coexist.

  GeneralReuse has explicit clone-count, small-map-population, warning and
  vector-capacity coefficients. For one E, the additive terms are its selected
  endpoint/ref/host-answer/warning storage, Wire_E, `20*52+13*22+3*BShared`,
  one prospective H* clone and contextual insertion/suffix payload. The latter
  is `Jcontext=2*N(String,Value)+L("content")+L("context")`: add Jcontext for
  insertion and at most two further Jcontext clone payloads for B's receiver stages. Ordinary bidder
  materialization/JSON suffix work keeps its existing Projection owner.
  For one A, add its selected endpoint/ref, original receiver ledger/facts,
  projection Box, 2*Q source/conversion buffer charge, destination recipient collect and second
  selected endpoint copy to auction storage, plus `11*52+8*22+2*BShared`.
  Post storage retains the selected copy/recipient backing, actual start/run/
  expiry Box layouts, Wire_A and `9*52+5*22+BShared`. Shared Arc/ledger
  handles allocate no new pool. CommonWire is added separately to each owner;
  ordinary-call receipts are not borrowed as spare module/Aux capacity.

  Q and analytics delivery no longer leave a source-constructor operand open.
  The endpoint addition is now the explicit conditionally accepted expression,
  not an unresolved EndpointOwner placeholder or a substitute CommonWire call.
  Native Box/future leaves come from the actual owner layout getters, not
  guessed mirrors. IpNetwork binds the independently captured GNU DWARF
  size/alignment 18/1 and its recorded owning-library archive/source identity;
  no new public gateway is introduced. Other native tuples refuse as
  unsupported. The finite fixture's actual
  source/build/mode binding and ordinary receipt joins still precede use.
  Intended hosted RTD RED at e9b4ffef now authorizes its semantic implementation;
  all nineteen component cases and field-visibility repairs remain unchanged.
  This is not hosted GREEN or native fixture qualification. No new URL model
  or production typed-clone certificate is required. Keep
  the ordinary Projection/Response and original setup-owner joins explicit
  when composing the final complete record; no numeric bound is installed.

  Independent advisory source review conditionally accepted this source-keyed
  cumulative recipe under the frozen corpus, native leaves and named host
  simulation facts. The tests-first native constructor still refuses before
  any token is installed; this is not composed execution acceptance.
  Keep literal/authority/source/build identities and all four catalog totals
  joined through `resource_inputs`, profile binding and existing prepayment.
  Setup retains original input/policy spare capacities, canonical guard
  serialization, registry/config/native-profile/shared Arc owners separately;
  include their actual constructor requests even if created before a tracker
  reset. The tracker checks the reviewed source-derived sum, never determines
  its value. No module qualification or numerical bound is installed here.

  Keep execution refused until the composed controls reach their intended
  hosted RED, then use the existing allocation tracker as an independent
  verification of the source-derived row sum, never its numerical authority.
  No general production BidRequest clone certificate, new reserve, default,
  pool, target, job, test-count substitution or activation shortcut is added.

  Finite native composed tests-first checkpoint, 2026-12-29: the existing
  `tests/support/generated_general_modules.rs` now contains the literal corpus
  guard, checked complete auction/post/setup formulas and actual native host
  consumers. Setup includes both bidder response constructors and the
  two-result backing, all guard/oracle JSON construction, the canonical
  registry, shared host/Aux owners and one explicitly priced same-thread
  futures-executor ThreadNotify Arc. Concrete module/bidder future layouts
  and the maximum of the two closed transport owner layouts replace draft
  Ready-only leaves. The original diagnostic Context is included once.

  `generated_settings.rs` binds the materialized source/lock/manifests and
  requires exactly one `.tool-versions` Rust entry, `rust 1.98.1`. Its existing
  bounded child runner checks actual `rustc -vV` release 1.98.1 and commit
  `48a229ceaefd4985c50990b14116b6d856af0985` with the same environment whitelist
  and workspace cwd as the Cargo child, then hashes actual compiler stdout.
  A changed pin/compiler refuses rather than silently obtaining a new identity.
  The 1-second sync and 64-KiB stack facts are explicit SIMULATED native host
  assumptions, not timing estimates, heap charges or physical certification.

  Freeze these four literal additions in the same existing child:

  - `generated_general_modules::tests::finite_general_live_processed_orders_outlive_authoring_policy`
  - `generated_general_modules::tests::finite_general_live_receiver_writes_remain_scoped`
  - `generated_general_modules::tests::finite_recipients_live_enrichment_and_analytics_complete_once`
  - `generated_general_modules::tests::finite_recipients_live_cancellation_and_aux_refusal_do_not_dispatch_analytics`

  All 51 prior children, including the original 48 plus three arithmetic/corpus
  controls, remain: literal total 55; resource-only runs filter 55 and the
  zero-dispatch negative filters 56. The composed cases use real core
  prepay/prepare/run/finish, destroy authoring policy/request before run, and
  retain fixed dispatch, scope, selection, Aux cleanup and exactly-once oracles.
  Error/cancelled completion cannot resurrect analytics; Aux exhaustion keeps
  ordinary E/bidder execution while refusing analytics capture. Qualification
  intentionally supplies `None` to the real binder and maps MissingRecord to
  `QualificationUnavailable`, so the new positives must reach behavioral RED
  before the prepared record is supplied. The existing synthetic-row negative
  now targets this real constructor; no permanent ReviewPending bypass remains.
  No local compiler, test, lint or proof command was executed for this checkpoint.

  - [x] Complete the selected logical-data measurement and its real consumer.
    At `3a7d4bfb`, hosted settings job `161567687260`, run `52246505556`,
    executed the actual consumer and strict compiler checks:
    `test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 420.64s`;
    `conformance-clippy exit: 0`. This includes all three role-demand
    functions, source-capacity/unselected-owner independence, authoring-policy
    destruction and the callback counter's explicit positive control.
    This closes only this logical-data helper, not physical bounds, the
    remaining Task-7 owner review or live controller admission.

  Extend only the existing real generated-settings consumer, retaining its
  stdout marker, original controls, child-build population and allocation
  variants. Freeze the executed child functions
  `check_selected_general_data_before_copy` and
  `check_projection_data_for_every_role`. Use independent literal payload
  oracles for ordinary strings, UTF-8, list cell storage, scalar-only
  and empty/absent inputs, each/none/all selection and all three roles.
  Modules cannot declare secret-reference fields; retire their unused non-null decoder and its obsolete test. The existing bidder credential decoder and all its boundary tests remain.
  Pin the native consumer's String layout independently to 24 bytes; this is
  an ABI witness for that existing native child, not a guest/allocator proof
  or new runtime reserve. Increase source capacities without changing lengths
  and independently enlarge an unselected owner, then verify unchanged
  selected demand and survival after the authoring policy is destroyed.
  Publish a zero-only generator scaffold for actual hosted assertion RED
  before implementing the checked walk. Keep code generation in quote!/Syn;
  no new target, job, dependency or local Cargo/proof execution.
  Before the fixing batch, add the same consumer's
  `check_data_measurement_does_not_run_owner_callbacks`: query the existing
  per-process fake validation counter before/after measurement of a recording
  setting, then explicitly validate that same setting as the positive control
  proving the counter moves. Retain its original earlier one-call oracle and
  every old control; run this new check only after those original assertions.
  This supplies no new child process, reset control or logging side effect.

  Actual demand RED at `89510f72`, hosted settings job `161474061682`
  (run `52217067043`): the unchanged compiler/settings script exited 101.
  The real linked consumer reached
  `check_selected_general_data_before_copy`, after the native ABI and empty-
  selection checks, and reported `Some(0)` versus literal `Some(95)`.
  Target result:
  `test result: FAILED. 24 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 581.21s`.
  This is an executed assertion failure, not a build/setup error. Later
  demand rows, callbacks, old post-consumer checks and allocation variants
  are not credited as executed at RED; all remain required on the fix.
  Replace the scaffold with one role/field-kind-driven checked walk using
  the existing discovery metadata, with no settings clone/serialization,
  module validation, provider factory or secret lookup. Scalar-only owners
  add no data and need no selector evaluation. The counter is not an
  activation gate or physical heap bound; the remaining funding review stays.

  The maintainer selected required, no-default runtime timing inputs on
  2026-12-19. Implement the specified strict request/analytics timing objects
  and role-dependent semantic requiredness before owner callbacks; preserve
  name/stage precedence. This decides the input contract, not numerical
  adequacy, host capacity, storage funding or serving activation.
  Hosted tests-first at `bb2ddf2` confirmed both boundaries. Secure job
  `155728201824` reported `438 passed; 3 failed; 0 ignored`: only the three
  new positive timing controls failed on absent fields. Settings compiler job
  `155728201885` reported `23 passed; 1 failed; 0 ignored`; its actual consumer
  reached `active roles must not acquire default timing: ()`. Neither failure
  was a compiler/setup error. The implementation reuses the shared object
  guard and `Validate`, and adds generated requiredness before callbacks.
  Existing semantic controls receive explicit valid timing where needed;
  their assertions and invocation/build populations remain unchanged.
  The added inline policy fields change compiler-owned layout. Reuse the
  temporary independent GNU capture in the existing CLI owner before changing
  exact size expectations; remove that diagnostic after recording the witness.
  No expected value is inferred from a failing assertion or fitted to its
  difference, and no macOS, musl or guest witness is implied.
  - [x] Verify strict no-default timing models and direct object guards.
    At `ee7cc68`, hosted secure job `155742204765` ran
    `cargo test --locked -p auctioneer-config --lib --test root_shape --features build-support`:
    `443 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`, plus
    `9 passed; 0 failed` root-shape controls. All five named timing controls
    passed. This is structural-model GREEN, not semantic or runtime acceptance.
  - [x] Complete the generated semantic consumer's GREEN. At that same head,
    job `155742204881` refused its initial synthetic library build on the
    existing `child Cargo output limit`: `23 passed; 1 failed; 0 ignored`.
    The underlying child result is unconfirmed because the runner discarded
    its captured output. Preserve the original cap and failure, emit only
    bounded prefixes after kill/reap, and diagnose the next hosted run.
    The unchanged bounded diagnostics exposed an `unused_braces` error in
    generated settings validation, not an output-volume allowance problem.
    Replacing adjacent generated blocks with one shared borrowed helper at
    `2d00f3e` passed hosted job `155750109144`: `test result: ok. 25 passed;
    0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 364.30s`,
    followed by successful strict linting. No cap or old assertion changed.
- [x] Preserve the source proofs and `CommonSourceComplete`; add hosted RED/
  GREEN controls for each new seam and all missing-owner/limits refusals.
  Recheck prospective whole-request commits and supplemented receiver limits
  before another stage, schema, credentials or dispatch.

## Task 8: Implement ordered request stages and enrichment

**Owners:** exchange `run`, `split`, `scrub`, limits and existing outbound
handoff; provider role contracts/fakes; core's accepted policy/services.

Implementation status reconciled 2026-12-29: `split/mod.rs` owns the single
participation discovery and later snapshot; `general/execution.rs`,
`enrichment/contextual.rs`, `enrichment/execution.rs` and `run/modules.rs`
implement the ordered live seams, atomic commits and invocation-only timing.
The contextual component's recorded `1cab6969` GREEN and transaction-component
`e8a04bd9` GREEN precede the live fixes. Settings job `162840867662` at
`3dd95f2a` passes the 55-case child, including both writer/reader orders,
receiver-local changes, response action/error variants and real E/A wire
handoff after authoring destruction. The remaining checkbox matrices still
require their exact composed denial/sensitivity/handler oracles; finite
positive execution is not a substitute. Source-body matcher RED and the
unchanged final source/CI gates remain separately recorded and required.

Instance-owner batch, 2026-12-29, frozen before hosted execution: add one
private exchange `GeneralInstances` owner over the checked plan and the
host-filtered eligible descriptor slice. Before any factory, require empty,
already-funded slot storage with capacity for the complete eligible set;
reject duplicate, foreign (including same-key impostor) or unselected
descriptors before constructing any owner. Construct one box per eligible
owner without growing slot backing. Every stage keeps the checked plan's
operator order and retrieves that same retained instance. Factories borrow
only the retained settings; no global counters, alternate implementation,
catalog, permission or physical qualification is added.

Add five inline cases in the existing exchange library owner:
`instance_owner_reuses_distinct_boxes_across_all_five_operator_orders`,
`instance_capacity_refuses_before_factory_and_equality_reaches_its_sentinel`,
`instance_eligibility_refuses_duplicates_foreign_descriptors_and_nonempty_storage`,
`instance_owner_never_constructs_ineligible_owners_or_substitutes_same_key_descriptors`
and `instance_factories_preserve_settings_presence_without_mutating_the_map`.
Use only the canonical fake's closed program constructor and an independent
same-program construction sentinel. Pointer reuse proves retained identity,
not an observed factory-call count. The single same-key impostor is tested
against its selected canonical descriptor, and lookup uses that same key
against a retained canonical instance; neither can pass by a key-only check.
The standalone empty-map fixture pins settings presence and immutability,
not concrete generated field identity/content. That independent value/lifetime
oracle remains in the copied-core consumer. Preserve all previous 449 exchange cases;
publish a refusing constructor first and require actual assertion RED before
implementing the constructor. Live gates, full Context ownership, generated
consumer acceptance, funding and all final completion requirements stay open.

Actual instance-owner RED is confirmed at `89968dea`, run `52473982334`,
secure job `162332283164`: `test result: FAILED. 449 passed; 5 failed;
0 ignored; 0 measured; 0 filtered out; finished in 3.99s`, exit 101.
All five new cases reached their intended assertions: the positive owners
returned `CapacityUnavailable`, the eligibility control expected
`InvalidAction`, and the equality boundary did not reach its canonical
construction sentinel. Later unreached rows are not credited as RED; all
449 previous cases passed. Source review of the prepared constructor found
no new blocker; only after this actual RED may its implementation be pushed.
It checks the whole eligible set by canonical descriptor identity before any
factory, reuses the supplied empty storage, and constructs exactly one retained
box per eligible owner without growth. Full fixing-head GREEN remains required.

The first fixing head `2ba023e8` reached strict workspace lint, which requires
`#[must_use]` on the extracted public fixture-input helper. Add that attribute
without changing inputs, assertions or lint policy. This lint result is not
instance-owner GREEN; every case and the full corrected-head matrix still run.

Source self-review also found that multi-stage owners alone cannot reject a
membership scan that drops one stage. Strengthen the same first case with
five independent stage-only selections, each with a valid canonical instance
and an unselected forbidden-owner refusal. Keep all five case names, every
earlier assertion and all 449 prior cases. These added rows have no separate
hosted RED claim and do not change the constructor or any resource value.

Endpoint coherence review repair, 2026-12-29: retain the shared bidder URL
constructor and module sink's strict raw/canonical check. Extend only the
existing copied-core recipient-validation case, after all its earlier
assertions, with independent enrichment/analytics rows for no trailing slash,
explicit default port and uppercase scheme/host. Vary them independently
(the default-port row already has its slash; scheme-only and
host-only uppercase rows accompany the combined case). Prove bidder construction
still accepts and preserves each literal, inactive settings remain valid,
active settings fail at generated validation with the exact role field and
`noncanonical_endpoint`, and the paired canonical spelling emits the exact
URL/header/nonempty body through the canonical factory and enforcing sink.
Both forbidden factory settings stay true during rejection checks; no factory
may run during validation. Preserve all 48 child case names, the 25 parent
controls and every allocation variant; add no child process/job/target.
Require hosted assertion RED before wiring the centralized generated check.
Extend the existing AST call census to endpoint resolver calls, including
nested/duplicate controls and method/namespace/literal exclusions. Preserve
the original general/timing/owner subsequence and statement-position checks,
then additionally require the complete populated order
`general, timing, timing, owner, endpoint, owner, endpoint, owner`.
General registrations and their factory/resolver lifetime oracles stay intact.

Actual hosted endpoint RED is confirmed at `7bcef798`, run `52470222821`.
Secure job `162319970697` reached the generated call-order assertion:
`test result: FAILED. 485 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out;
finished in 8.24s`; the observed sequence lacked both endpoint calls.
Settings job `162319970354` reached the existing recipient-validation case:
`Ok(())` versus `Err(ModuleConfigError { field: "modules.enrichment", reason:
"noncanonical_endpoint" })`. The child result was `47 passed; 1 failed`,
0.06s; the parent was `24 passed; 1 failed`, 500.23s. Later unreached rows
are not credited as RED. No setup/compiler error substitutes for this evidence.
After that RED, wire the generated enabled-only recipient check after owner
semantics, using one shared raw/canonical predicate with the enforcing sink.
Preserve constructor behavior, inactive syntax checks, General callbacks and
all existing assertions; require the fixing head's complete hosted matrix.

Fixing head `06c615fb` reached native/guest strict lint, which rejected only
the new sink helper's qualified call under `clippy::absolute_paths`. Import
the same function and retain the unchanged call/condition; add no allowance.
This diagnostic is not behavioral RED or GREEN, and the full corrected-head
matrix remains required.

Endpoint consumer GREEN at `89968dea`, settings job `162332282801`, run
`52473982334`: both named recipient cases passed, with
`test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;
finished in 0.04s` for the child and `test result: ok. 25 passed; 0 failed;
0 ignored; 0 measured; 0 filtered out; finished in 424.77s` for the parent,
followed by `conformance-clippy exit: 0`. The unchanged original case includes
all independently varied canonicality positives/refusals for both roles.
This is endpoint-component GREEN; the same head intentionally failed the
five new instance-owner cases and is not full-matrix GREEN.

Canonical blocking-fact batch, 2026-12-29, frozen before hosted execution: implement
the existing `RootBlocks` view using only canonical root blocking fields and
caller-supplied reference buffers. Do not serialize or clone the request,
copy string payloads, reserve/grow backing, inspect protected fields or expose
allowed categories. Preserve absent versus present-empty and optional taxonomy;
reuse the request transaction's existing string/taxonomy validation rules.
This is private staged controller support, not execution qualification or a
new physical/storage bound. Live admission remains refused.

In the existing exchange library target, add exactly these five inline cases:
`root_facts_preserve_absence_empty_order_and_canonical_payload_borrows`,
`root_facts_mark_each_malformed_string_field_with_same_field_positives`,
`root_facts_validate_taxonomy_without_inventing_an_absent_value`,
`root_facts_require_each_independent_backing_capacity_without_growing_buffers`
and `root_facts_clear_stale_slots_on_refusal_and_reuse_the_same_backing`.
Publish a refusal-only builder first and require actual hosted assertion RED
before implementing it. Keep every previous case/assertion, all existing
feature lanes, jobs, targets and completion gates. The new reference slots
still require the live owner's complete qualified Context fact before use.

Include the adjacent existing `ImpressionFacts`, `BannerBlocks` and
`AttributeBlocks` projections in this same batch. Preserve the supplied
original index, actual banner/video/audio/native presence, absent versus empty
blocking arrays and code order/duplicates. Validate only canonical media
fields with the same existing banner/attribute code rules; no extension
fallback, media creation or new protocol policy. Caller-provided numeric
buffers must clear on all outcomes and never grow during view construction.
Add five inline cases in the same exchange library owner:
`impression_facts_preserve_original_indices_media_presence_and_empty_fields`,
`impression_facts_refuse_malformed_codes_in_each_canonical_media_field`,
`impression_facts_keep_banner_and_attribute_code_boundaries_independent`,
`impression_facts_refuse_each_insufficient_backing_without_growing_siblings`
and `impression_facts_clear_stale_slots_and_replace_successful_views_atomically`.
The combined batch has ten new cases and two refusal-only builders at RED.
Keep the supplied index's ancestry proof and backing funding with the live
caller; this projection neither resolves identities nor grants capacity.

Hosted RED is confirmed at `967dc6d8`, secure job `162299353129`, run
`52463931335`. The unchanged core/provider/exchange command reached every new
case; the exchange result was `test result: FAILED. 439 passed; 10 failed;
0 ignored; 0 measured; 0 filtered out; finished in 3.89s`, exit 101. Valid
view cases failed on `InvalidAction`; the two independent capacity cases
reported `Some(InvalidAction)` versus `Some(CapacityUnavailable)`. Later
unreached table rows are not credited as RED. All 439 previous exchange cases
passed. This is actual runtime assertion evidence, not compilation or lint.

That checkpoint's strict native/guest Clippy also rejected 19 new fixture
sites: two reused object bindings, four unwraps in the Option-returning
observation helper, two unreachable macros, one complex root case and ten
block-semicolon sites. Rename the bindings, preserve media-presence failure
with explicit matches, use fixed test panics, extract the same literal root
assertions and follow the exact punctuation diagnostics. Do not replace
mandatory media presence with an Option fallback or weaken any expected value.

After this RED, implement both projections with all semantic/capacity checks
before filling slots. Extract the transaction's existing code-list and
optional-taxonomy checks so writes and views share the same rules and error
order; retain all old transaction controls. Reuse preallocated reference/code
buffers with no payload clone, reserve or growth. The complete fixing-head
hosted matrix, every new row and the original completion/source gates still
require GREEN. No live execution or physical bound is implied by this step.

The first fixing head `9f7f20a1` compiled the new builders, but native/guest
strict lint rejected ten diagnostics on the five remaining bare test scopes:
moving the semicolon outside then triggered the opposing inside-block and
missing-semicolon lints. Remove those scopes through ordinary narrow assertion
helpers with the same literal expectations and call order. Retain all ten case
names, paired positives and buffer/input checks; add no lint allowance.
This failure is not GREEN or another runtime RED. The new fixing head must
complete the whole unchanged hosted matrix.

At `65a5fdd2`, secure job `162308716870`, run `52466773768`, executed
`test result: ok. 449 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;
finished in 4.81s`, including all ten new projection cases. Core passed 704
and provider passed 1380 with nine unchanged environmental ignores. Native
strict lint and all three guest checks also passed. The later endpoint
tests-first checkpoint superseded this run before its full matrix completed;
this is executed projection GREEN, not a 25-check or live-controller claim.

Move-owned plan batch, 2026-12-28, frozen before hosted execution: add the
checked General slot through `AuctionPlan::with_general_plan` and
`general_plan`. Publish a safe empty builder/accessor scaffold first. The
existing copied-core consumer gains exactly
`auction_plan_retains_checked_general_order_and_selected_settings_after_policy_drop`:
check all five stage orders, repeated-stage owner reuse, exact selected values,
unselected-owner pruning and canonical factory behavior after destroying the
authoring policy. Compare every moved order-buffer pointer independently to
the original, proving a move rather than allocating a plan clone. Retain all
45 previous child cases and all 25 parent controls; the child census becomes
46, the resource-only filtered count 46 and its zero-test negative 47.
Bidder-only plan construction remains an independent absent-slot positive.

The existing direct exchange target also gains
`direct_general_plan_refuses_missing_execution_qualification_before_dispatch`.
With identical request/registry/host input, ordinary construction must still
dispatch to the real fake endpoint; supplying the checked plan without an
executable qualified binding must refuse before dispatch, preserving the
caller request. This avoids exposing a silently ignored public slot while
controllers remain staged. After actual assertion RED, install the private
move-owned field and fail-closed bridge, retaining the exact source prefix
and its refusal/completion controls. No activation, new resource number or
physical qualification follows from this ownership component; full prepared
execution after authoring destruction remains a separate required case.

Hosted ownership RED is confirmed at `34b4cd29`, settings job `162180655656`
in run `52428134817`. Every prior child case passed and the new case reached
`AuctionPlan must retain the moved checked plan` after validating the source
orders and owned settings: `test result: FAILED. 45 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s`.
The parent reported `test result: FAILED. 24 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 476.82s`.
Later pointer/factory rows are not credited at RED. The full default workspace
job `162180655659` also reached the direct unqualified-plan assertion, after
its ordinary dispatch positive: `test result: FAILED. 16 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s`.
Implement the move-owned slot and explicit refusal, retaining every assertion.
Hosted strict lint at `b1a4056e` rejected mixed public/private plan fields
(`clippy::partial_pub_fields`). Keep the slot public consistently with the
existing plan while retaining the private checked `GeneralPlan` representation,
builder/accessor and direct-exchange refusal. Neither field assignment nor the
builder grants execution or funding; do not suppress the lint or weaken the
checked-type boundary.
Extend the exact caller prefix with independently rehashed deletion, inversion,
wrong-field and cfg-disabled controls at attempts zero and one; keep the 37
source owners and `CommonSourceComplete` unchanged.

The added inline plan owner changes compiled layouts. Temporarily restore the
same independent DWARF capture in the existing CLI job before refreshing GNU
leaf expectations. Add no job or test target and replace no acceptance command.
Record compiler/tree/lock/archive identity and complete reader output, then
remove the temporary script/step. Failed totals and inferred deltas are not
layout witnesses. The separate macOS leaves require their own authorized
capture after the final owners stabilize; do not copy GNU values or weaken
either target's exact assertions. Physical qualification remains downstream.

The hosted GNU capture at `b1a4056e` completed independently in existing CLI
job `162193206428`. The complete retrieved log and compiler-owned DIEs give
HTTP frame/PreparedState/failure/budget-owner leaves 14,480/4,128/1,040/32,
all aligned to 8. Record them in the existing append-only layout evidence,
refresh only the two GNU `PreparedState` literal leaves, and remove the
temporary diagnostic. No failed total, inferred delta, production cost
getter, new reserve or other-target witness supplies these expectations.

Request-action transaction batch, 2026-12-28: add the private
`general/blocking.rs` owner with inline unit controls through the existing
exchange unit binary. It consumes an already funded detached request and
borrows a separately staged membership mask; it must not clone the full
request, infer spare receipt capacity or install serving activation.
`ImpressionSlot` binds original impression indices to the destination's
possibly compacted positions; duplicate/out-of-range bindings refuse.
Use both existing action traits over the same sticky-refusal transaction and
the existing `GeneralMembership`, preserving its duplicate-idempotent mask
semantics. The complete prospective request and selection become available
only at successful finish; an invalid action overrides a later explicit
rejection and every other proposed change is discarded with it.

Freeze the inline controls before the hosted RED: absent/empty fills and
stable monotonic unions; exact-string preservation rather than implicit
normalization; all existing media scopes; foreign/original-index confusion;
malformed/null/out-of-range targeted fields; unrelated malformed-field
preservation; absent-taxonomy default 1; atomic category/taxonomy fill and
`acat` exclusion; sticky cross-interface taint; callback failure; mask
intersection/no-resurrection; undeclared writers; independently varied
whole-request node/byte limits; and original-scope binding refusal. Preserve
the source and live committed request: no partially successful transaction
is a substitute for case (a)'s whole-invocation discard. A tests-first
refusal scaffold must reach real assertion RED before implementing additions.
These private controls do not certify physical allocation or wire controllers.

Request invocation composition, 2026-12-28: wire the actual canonical
General callbacks to the existing detached transaction in the same owner.
The engine supplies an already funded, move-owned prospective request; the
adapter must not clone a whole typed request. Setup/capacity errors are outer
refusals before invocation, not callback skips. After invocation, only an
explicit validated commit exposes the owned request, membership and decision.
Callback failure or sticky action taint exposes none of those outputs; a later
rejection cannot rescue an invalid action. Temporary membership scratch may
have changed, but it is not the committed live selection. The original caller
request and live membership remain unchanged. Reuse the same finite fake
programs or request-local callbacks, not a second fake or bidder identity.
Freeze seven new inline cases before hosted execution, retaining every prior
transaction assertion:

- `processed_invocation_commits_real_program_blocks_and_entry_masks`
- `request_invocations_preserve_valid_explicit_rejections`
- `request_invocations_discard_callback_errors_after_valid_actions`
- `processed_invocation_sticky_taint_overrides_later_rejection`
- `receiver_invocation_commits_only_its_scope_and_discards_foreign_actions`
- `request_invocation_capacity_refuses_before_callback`
- `request_invocation_scope_refuses_before_callback`

The initial no-callback adapters may reuse the already proved setup kernel,
but return no commit. Require actual hosted callback/effect assertion RED
before implementing invocation. Same-program valid setups accompany refusal
controls. These are private composition checks, not live driver integration,
physical heap bounds, permission to construct before authorization or a waiver
of the source/receipt/host requirements below.

Hosted invocation RED is confirmed at `34b4cd29`, secure job `162180655970`
in run `52428134817`, using the unchanged core/exchange/provider command.
Core reported `test result: ok. 704 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s`.
Exchange dispatched every new request/response case: all seven request and
eleven response invocation cases failed on the missing callback, commit or
setup-disposition boundary. Its result was
`test result: FAILED. 420 passed; 18 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.92s`.
The 419 pre-existing exchange units and new bidder-only absent-slot positive
passed. Some setup guards already reuse the tested kernel; those cases reach
RED at their valid same-callback positive, not at the pre-existing rejection.
Unreached later table rows are not credited. Implement the five real callback
adapters now, keeping explicit commit/discard separation and every assertion.

The same checkpoint's native and guest strict lint owners reported nine
diagnostics: one large private outcome enum, three implicit pointer borrows,
two missing length assertions, two unnecessary semicolons and one complex
new test. Preserve requested storage by replacing the private outcome enum
with a single-field wrapper of the same `Result`, not a new allocation. Use
safe explicit reference-to-pointer conversion only for identity comparisons,
add the literal length assertions, remove the empty semicolons and extract
unchanged candidate assertions. No allowance, expected-value change, callback
skip or control removal is authorized. These are lint failures, not the
functional RED evidence. Full fixing-head GREEN remains mandatory.

Actual transaction RED at `6afc5223`, hosted secure job `161583590194`,
run `52251453243`: the existing command
`cargo test --locked -p auctioneer-provider -p auctioneer-exchange -p auctioneer-core --all-targets`
reached all 17 new exchange cases. Seven new boundary/no-action controls and
all 377 original exchange units passed; the ten addition-dependent cases
failed on the deliberate `InvalidAction` scaffold:
`test result: FAILED. 384 passed; 10 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.70s`,
exit 101. Later package/target cases are not credited as executed.
The separate strict-Clippy/native/guest failures exposed fixture integer
annotations, one shadowed binding, a needless source-root clone and the
scaffold discard annotation. Correct those without allowances or changed
assertion values; they are not the functional RED evidence.

Replace only that scaffold with the checked targeted-field unions, original
scope lookup, existing media validation, taxonomy/acat checks and prospective
whole-request admission. Keep detached ownership and shared sticky refusal.
Following advisory source review, add nine further inline boundary controls
for independent committed-mask isolation, positive explicit decisions,
overlength/empty membership, reordered destinations, malformed attributes
on all three media, independently varied acat/taxonomy, protocol-code edges/
reserved gaps and initial node/byte/depth refusal. Retain all 17 original
controls. The added cases have no separate RED claim; every one requires
actual fixing-head GREEN, along with all existing full-matrix owners.

The caller must separately fund request staging and destination growth:
borrowed count/byte prechecks and the complete prospective node/depth/byte
check are not physical allocator proofs. No full-request clone, unchecked
commit, module-state retention, new job/target or runtime activation is added
by this component. Live controller construction and receipt binding remain
the owning unchecked Tasks 7-10, not an implied completion from unit GREEN.

The `1edff86d` strict format/Clippy owner `161588682106` found seven lint
errors in the new code: one by-value proposal, five shadowed bindings and
one Option mapping style. Keep borrowed `BlockingAddition` proposals Copy
(they carry no commit/funding authority), use distinct local names and the
equivalent `map_or`. No assertion value, branch, limit or lint setting changes.
The fixing head still requires actual functional and full-matrix GREEN.

That fixing head `e8a04bd9` now has all 25 hosted checks passing. The unchanged
secure command above ran all 26 request-transaction controls, including the
nine advisory additions: `test result: ok. 403 passed; 0 failed; 0 ignored;
0 measured; 0 filtered out; finished in 4.88s`. The provider result in the
same job `161591567663`, run `52253919345`, was `test result: ok. 1277 passed;
0 failed; 9 ignored; 0 measured; 0 filtered out; finished in 5.15s`.
The nine environmental ignores remain unchanged. This closes the private
transaction component's GREEN obligation, not the live controllers below.

The maintainer's 2026-12-28 clarification keeps physical target certification
with its existing downstream owners. Finish live controllers against explicit
host-supplied qualified resource facts; missing facts refuse activation. Do
not manufacture a default reserve, equate logical payload measurements with
physical qualification, or claim uncertified adapters ready. This clarifies
ownership, not a numeric allowance or waiver of the controller acceptance
and source/receipt gates below.

Resource-binding batch, 2026-12-28, before its first hosted execution:

- [x] Move the existing `Role` enum unchanged to the shared config models;
  remove the build-only definition and update all readers without an alias.
- [x] Extend the existing settings compiler consumer with the literal four
  linked role/key/resource rows. Introduce an empty generated getter as the
  fail-closed tests-first scaffold, then replace it with actual same-discovery
  rows only after hosted assertion RED. Do not construct a provider or add a
  child build, test target or serving fake.
- [x] Add the spec's exact `ModuleResourceRequirements`, `ModuleResourceRecord`
  and `QualifiedModuleResources` boundary. The first implementation refuses
  every supplied record. Its nine inline controls exercise the complete
  four-owner sum (independent 24/29/11/36 oracle), absent/duplicate owners,
  independently varied build/source/qualification identities, each envelope
  dimension, zero time/stack applicability, missing/reordered/substituted
  record coverage, agreeing but unlinked/duplicate/unordered expectations and
  the public constructor's actual normal-source discovery. Fixture numbers
  are fictional matching data, not executable budgets or new reservations.
- [x] After actual hosted functional RED, reuse `aggregate_catalog_costs`,
  check exact canonical linked coverage and own the accepted build/envelope/
  costs plus static declaration references. Preserve every assertion and
  request capacity/target gate. Bind the full existing Context contribution
  once, never a second owner or appended module delta. Host authentication,
  physical qualification and setup-allocation ownership remain explicit
  prerequisites; the matcher itself grants no execution or receipt.
- [x] Join this accepted token to the actual profile and selected owned plan,
  exact demand, host capabilities and existing consumers before settings
  copies, factories or views. Missing or mismatched nonempty activation still
  refuses; a validated zero-active-owner policy uses the ordinary no-module
  path without installing module state or requiring module qualification.

The profile part is the next tests-first ownership seam, not a new config:
retain the accepted token in `AuctionResourceProfile`, add its consuming
`with_module_resources` method and borrowed `module_resources` getter. The
method first refuses every token; keep the original constructor and all
existing derivation/prepayment cases unchanged. The three new inline cases
must cover successful owned retention without adding Context again, independent
mismatches in all nine profile dimensions (limits, target, metadata,
construction, product defaults and four catalog fields), and refusal of
rebinding an already accepted token. Their fixtures use the public provider
matcher and empty actual linked coverage; they cannot activate a module.
Publish this scaffold only alongside the preceding provider fix, after its
functional RED, then require its own actual profile-boundary RED before
pushing the consuming implementation. No new target/job or local suite is
authorized. After GREEN, the later selected-plan/demand/receipt and live
controller controls are still required; do not mark the parent item complete.

Source review also adds three adjacent controls in the preceding provider
fix: the complete metadata/construction/default envelope match, canonical
generated contract coverage under existing adapter/feature exclusions, and
owned ABI/contracts surviving destruction of all authoring records. The
last two are additional GREEN obligations, not separately claimed hosted RED.
The full Context sum and every original refusal assertion remain unchanged.

Hosted resource-binding RED is confirmed at `4132a0e9`, run `52265828216`.
The unchanged secure command in job `161630491588` executed all nine new
provider cases: the missing-record refusal passed and the other eight failed
on the intended blanket `MissingRecord` scaffold. Its result was
`test result: FAILED. 1278 passed; 8 failed; 9 ignored; 0 measured; 0 filtered
out; finished in 2.72s`, exit 101. The settings consumer in job `161630491504`
observed `left: []` against the independent four-row role/key/contract oracle:
`test result: FAILED. 24 passed; 1 failed; 0 ignored; 0 measured; 0 filtered
out; finished in 516.62s`, exit 101. These are functional assertion failures,
not the separate unchanged strict-lint failures. Later unexecuted package
cases are not credited. The prepared fix generates real linked rows and
reuses checked catalog aggregation, with no changed original assertion.

The same hosted checkpoint exposed three library lint errors: the absolute
path to the getter, its generated return type, and the untyped unused scaffold
binding. Use ordinary imports and retire that binding with the real algorithm;
add no allowance. Before pushing this fix, extend applicability to all existing
derivation inputs (including metadata, construction and product-default bytes),
retaining all original envelope rows and adding independent mismatches. The
same push includes the profile's three new tests against its deliberately
refusing method. Require actual profile-boundary RED before implementing that
method, and actual full current-head GREEN before crediting either owner.

Hosted profile-boundary RED is confirmed at `89367ea4`, secure job
`161636865594`, run `52267709394`, using the same unchanged secure command.
All three new profile cases executed and failed against the deliberate
`EnvelopeMismatch` body: the two adjacent valid retention/rebinding setups
failed on that refusal, and the independent mismatch loop reached its first
catalog field and observed EnvelopeMismatch rather than CatalogMismatch.
Actual result: `test result: FAILED. 695 passed; 3 failed; 0 ignored;
0 measured; 0 filtered out; finished in 0.65s`, exit 101. The configuration
owner in that job passed 478 units and 9 root-shape cases. Later unexecuted
provider/target cases are not credited as GREEN. Implement the ordered
rebinding/envelope/catalog checks now, move the accepted token into the one
profile and return it without re-deriving or adding costs. Preserve all
three controls and every existing assertion. The separate hosted strict
lint found two large-by-value fixture arguments and a manual range expression;
borrow the fixture inputs and use the equivalent range predicate without
changing any value, scope, limit or lint setting. Full fixing-head hosted
GREEN and the remaining live caller/receipt work remain mandatory.

Final source review keeps the optional accepted token boxed inside the profile,
so inactive callers do not embed the entire applicability envelope. The
independent setup owner must fund its pointee/allocation and construction
overlap before binding; no cost is silently added to or borrowed from another
phase. The public borrowed getter and all exact profile/refusal/derivation
assertions remain unchanged. At `2749ae25` the hosted strict-lint owner found
only the negated mismatch-test predicate; reverse its two equivalent branches
to satisfy `if_not_else`, preserving the same field/error mapping. Neither
that style repair nor boxing changes runtime limits or qualification numbers.

Resource binding and profile retention reached full hosted GREEN at
`76fc2fa3`: all 25 checks passed, including both strict lint lanes, every
guest/packaging owner and the existing source/qualification gates. Secure job
`161645763232`, run `52270371072`, ran the unchanged secure command and all ten
provider resource controls plus all three profile controls passed. Actual
binary summaries were `test result: ok. 698 passed; 0 failed; 0 ignored;
0 measured; 0 filtered out; finished in 0.45s`, `test result: ok. 403 passed;
0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.64s`, and
`test result: ok. 1287 passed; 0 failed; 9 ignored; 0 measured; 0 filtered
out; finished in 2.01s`. Settings job `161645762958` executed the original
36-case copied-core contract and the actual 25-case compiler consumer:
`test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;
finished in 563.10s`; `conformance-clippy exit: 0`. The nine environmental
ignores are unchanged. These results close only the checked matching/owned
profile component; the selected plan/demand/receipt/live-controller parent
item stays open, and no physical target qualification is inferred.

The next ownership/fixture batch uses the exact shared `SettingsView` and
core `RuntimeModuleSettings` interface frozen in the same specification.
Use one role/name selection helper for measurement and projection, preserve
absent sections and own only active entries. The initial projection body is
an empty fail-closed test scaffold; a nonempty copied-core consumer must
observe its missing retained values before implementation is pushed. Empty
normal-source units establish shape only, not that nonempty copying works.
The two inline cases pin absent sections and supplied empty sections
separately; the empty-section positive must fail on the initial all-None
projection. Neither can substitute for the nonempty real-consumer RED.
The maintainer directly approved replacing the copied-core fixture's two
empty-General-registry assertions with exact synthetic membership plus
explicit reference-only exclusion. Keep every alias-refusal and no-construction
assertion. The isolated macOS type-layout capture is also directly authorized
only for changed owning layouts: no local tests/Clippy/proofs/workspace sweep
or new macOS GitHub job, and no expected literal inferred from a failed test.

Freeze the first ownership-consumer roster at 37 cases: every original 36
name remains, plus
`generated_general_modules::tests::projected_general_settings_outlive_authoring_policy_and_prune_unselected_owners`.
Move neither old tests nor independent oracles. Update the exact success
summary and resource variant filtered counts to 37, and the existing zero-test
negative-control filtered count to 38, before execution; this is a real added
case, not a reduced population. The new support source is copied through the
same existing preparation route into a normal child module. Like the older
support-source copies, it is not counted by the unrelated source-closure
`SOURCE_LIMIT`; retain all scratch/output/time checks and claim no wider cap.

Initially install the three immutable General descriptors only, through
quote/syn-checked wrappers of the canonical fake's existing factory and
validator. The reader/writer/receiver-writer stage/fact declarations match
the frozen contract; factories are not invoked by these ownership tests.
Run the unchanged provider-only collision-control builds before installing
these executable synthetic rows. The core integration child's existing dev
dependencies activate test support; do not declare it as a serving capability
or relax the production discovery guard. These child-only rows never enter normal
source, even when normal source enables test support. A new ordinary inline
provider case checks absence and exact unknown-module refusal for all five
planned fixture keys. Enrichment/analytics fakes and non-noop General programs
remain explicit later parts of the same batch/feature, not credited here.

The new actual-core consumer requires the native String stride 24 and the
independent initialized-data totals 115, 39 and 0. It selects the first two
owners across different stages, then selects only the previously omitted
third owner, then none. Each row asserts before-state presence for all three
source entries, drops the authoring scope and compares exact retained values
and absent unselected entries. Preserve source JSON and all old alias/callback/
no-construction assertions.
The empty projection scaffold must reach that retained-value assertion for
hosted RED; compiler/setup/census failures are not that evidence. This proves
selected ownership only, not PreparedAuction execution or complete funding.
All three supplied synthetic entries set the explicit `forbid_factory` control;
the normal typed forwarder rejects construction with that control. This adds
an observable constructor fence to the ownership/validation consumer without
any global callback/program state or change to the old constructor counters.

The first hosted checkpoint at `ebf69da5` confirms the shape-only RED:
secure job `161666469671`, run `52276655662`, reached the new supplied-empty
role assertion (`supplied enrichment section`) and reported `test result:
FAILED. 699 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished
in 0.49s`. Settings job `161666469448` stopped at the provider-only positive
build because the fixture incorrectly declared test-support as a serving
capability. Its `24 passed; 1 failed` summary is infrastructure failure,
not the required nonempty projection RED. Correct only fixture ordering and
the invalid declaration, retaining every old build/assertion. Keep the empty
projection scaffold in the next pushed checkpoint until the real consumer
reaches its retained-value assertion. The local selected projection is
prepared but must not be pushed on the strength of that setup failure.

In that same next tests-first batch, add the specified closed General program
to the existing capable fake. Freeze nine inline controls: all four presence/
precision predicates, receiver absence/precision and unconditional rejection,
invalid precision/fact refusal, processed rejection and original action error,
roster-derived blocking, both response selection interfaces and ignored error,
independently varied final counts, request-local lifetime/history isolation,
and the fixed forbidden-construction sentinel. Initially retain the existing
noop dispatch so the new effects must fail in hosted assertions; implement
only after actual RED. Preserve all eight borrowed callback tests and normal
source exclusion. These fake controls do not replace live-controller tests.

Actual nonempty ownership RED is confirmed at `e4b8bcf3`, settings job
`161672350026`, run `52278366858`. Both unchanged provider-only namespace
build controls completed before the same copied-core build. All 37 child
cases executed: the original 36 passed and the new retained-settings case
failed at `supplied role must be owned`, after its original-presence and
literal-demand assertions. Child summary: `test result: FAILED. 36 passed;
1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s`.
The parent reported `test result: FAILED. 24 passed; 1 failed; 0 ignored;
0 measured; 0 filtered out; finished in 500.78s`, exit 101. This is the
required executed projection assertion, not the earlier invalid-feature
setup failure. Later rows and resource variants remain required on the fix.
Replace the core projection scaffold with the same role/name predicate used
for measurement and the existing generated selective projectors. Preserve
None versus Some(empty), every original case and all literal value oracles.

The same head's full workspace-insecure owner `161672350304` executed all
nine new closed-program controls and each failed on the intended noop
dispatcher or absent constructor sentinel: `test result: FAILED. 1288
passed; 9 failed; 9 ignored; 0 measured; 0 filtered out; finished in 1.95s`.
The unchanged command was `cargo test --workspace --all-targets --features
insecure-bidders --exclude auctioneer-config-data --no-fail-fast -- --skip
tests::selected_schema_source_producer_records_exact_real_dispatch_without_qualification
--skip tests::controlled_native_acceptance_requires_all_producers_but_never_completes_the_full_catalog`.
The two existing skipped heavy producer cases retain their mandatory separate
owner; no dispatch policy changes here. The same lane separately reproduced
the empty-section core failure. These are assertion REDs, not the strict-lint
failures in native and guest jobs.

Implement program dispatch in the same FakeGeneral trait implementation;
retain borrowed callback forwarding when no program is supplied. The owned
constructor must enforce the fixed sentinel before allocation. Invalid
precision/fact pairs refuse even when data is absent; no-data Always rejection
still rejects, while presence and precision predicates inspect only typed
permitted facts. Propagate real action errors except the explicit ignored-error
control, which must still invoke the action so engine taint remains observable.
Final compares actual selected count without a veto. Strengthen only the new
positive input populations to nonempty, valid original-index scopes/candidates;
every seeded outcome and all original eight callback assertions remain.
Fix the twelve actual fixture-lint diagnostics with checked recorder arithmetic,
trait-matching parameter names, a distinct recorder method and an explicit
integer type; add no allowance or changed assertion value. Full hosted GREEN,
actual generated program forwarders, live controllers and their funding joins
remain required before marking the enclosing tasks complete.

The fixing head `e6b5e671` exposed one remaining implementation style error
in strict hosted Clippy (`161679397617`): the unit-valued receiver blocking
arm lacked its terminating semicolon. Add only that semicolon, with no change
to the proposed action, propagated error, result or any assertion. This lint
failure supplies no functional GREEN; all current-head hosted owners remain
mandatory after the repair.

Verified component status at `b826d02e`, all 25 hosted checks successful:

- [x] Selected core settings ownership, None/present-empty distinction and
  authoring-lifetime/115/39/0 nonempty consumer; secure library results
  700/403/1297 passed with zero failures and the nine unchanged provider ignores.
- [x] Exact three-owner synthetic membership/reference exclusion, every old
  alias/no-construction case and the new ownership case: the actual settings
  child passed 37, its parent passed 25 and conformance Clippy exited 0
  (`161681060021`, run `52280960967`). All 1/256/512 variants reconciled.
- [x] All nine canonical closed-program controls, preserving the eight original
  borrowed-callback controls; no generated/live execution claimed by this row.
- [x] The one authorized compile-only macOS capture independently retained
  the existing 14,432/4,008/1,040/32 layout leaves. No literal, local-test policy
  or physical-qualification claim changed.
- [x] Actual typed generated-program forwarding reached full hosted GREEN at
  `3c71ad25`, all 25 checks successful. The actual child passed 43 cases,
  parent 25 and conformance Clippy exited 0 (`161718053890`). The secure
  owner passed 700 core/403 exchange/1303 provider cases with zero failures
  and the nine unchanged provider ignores (`161718053612`). Both source/
  compiler and fresh producer owners completed, not merely early steps.
- [x] Complete required source-receipt verification and remaining composed
  acceptance for the delivered live plan/settings/receipt ownership, ordered
  controllers and successful-egress analytics. These enclosing feature gates
  and both original review threads remain open.

Generated General forwarder batch, frozen 2026-12-28 before hosted execution:
use the existing canonical fake's borrowed `FakeGeneralSettingsView` for pure
validation and construction. The isolated generated Settings record declares
optional action/predicate strings and signed indices; its quote/syn forwarder
borrows those fields, never raw JSON or a foreign generated record. A finite
conversion produces the existing owned program; it does not retain authoring
strings, credentials or protected facts. Unknown values, negative/missing
indices and unused operands refuse with fixed field/reason identifiers, even
when that supplied owner is inactive. The constructor uses the existing exact
`fake_general_forbidden_construction` sentinel. No second fake implementation,
new target/job, runtime configuration, resource allowance or admission is added.

Freeze six inline conversion cases and six actual generated-factory consumers
before their first run. The latter cover all five trait stages, independent
presence/precision changes, selected settings after authoring destruction,
invalid supplied settings without a factory, exact sentinel payload with an
authorized positive, and distinct instances without shared history. Preserve
all 37 prior child names and add these six literal names to the existing roster
(43 total); update only its matching filtered/zero-report census to 43/44.
Preserve every resource threshold, alias refusal, source-exclusion control,
feature/build population and original borrowed-callback assertion. Positive
factory effects are not live-controller admission, privacy authorization,
action commitment, receipt funding or physical qualification.

The initial converter is a default-only scaffold. Obtain hosted assertion RED
from the actual generated consumers and inline cases before pushing its finite
conversion implementation. The full hosted matrix remains required afterward;
no local tests, Clippy, proofs, mutations or second layout capture are allowed.

Advisory source review of the forwarder batch found one correlated-input gap:
user ID and IP presence changed together. Retain every seeded case and add
user-present/IP-absent and user-absent/IP-exact rows, so selecting the wrong
fact cannot satisfy the processed predicate oracle. Restrict the internal
unused-operand helper to Copy operands and give the three-iteration fixture
loop an explicit integer type. These are source-review/lint precautions, not
executed GREEN or independent PR approval. The local converter implementation
remains unpushed until actual hosted assertion RED is observed.
The retained-settings factory case also visits all three immutable owner keys
independently, leaving unselected entries' constructor sentinels enabled. It
asserts one retained entry and the configured real action after destroying
the authoring scope, so a wrong-owner settings lookup cannot silently use a
default program. This is still a factory-forwarding control, not permission
to commit a descriptor-forbidden action or to expose undeclared facts.

Actual forwarding RED at `dc4a7670`, run `52289627177`: secure owner
`161709683951` ran the unchanged all-target provider/exchange/core command and
all six new inline conversion cases failed on the default-only scaffold:
`test result: FAILED. 1297 passed; 6 failed; 9 ignored; 0 measured; 0 filtered
out; finished in 2.14s`. The existing ignored cases/owners remain unchanged.
Settings owner `161709684062` ran
`bash .github/workflows/scripts/test/verify-schema-compiler-conformance.sh 'settings'`
and its real copied-core child executed all 43 cases: every original 37
passed, while the six new factory controls failed on absent effects, accepted
invalid settings or the absent exact constructor sentinel. Child result:
`test result: FAILED. 37 passed; 6 failed; 0 ignored; 0 measured; 0 filtered
out; finished in 0.06s`. Parent result: `test result: FAILED. 24 passed;
1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 505.94s`, exit
101. These are actual assertions, not compile/setup failures; later loop rows
and resource variants still require full GREEN on the fixing head.

Replace only the scaffold with the finite conversion and fixed refusal
paths; preserve every seeded expected outcome and add the independently
varied fact/per-owner controls above. No default-on-error fallback is allowed.
Keep the complete feature and both review threads open until the remaining
live controllers, source/funding joins and post-egress acceptance are delivered.

The fixing head `67567d5f` reached strict hosted Clippy's `shadow_reuse`
diagnostic at the optional-index conversion (`161716429822` and
`161716430435`, run `52291655839`). Rename only the closure's inner binding
from value to number; preserve the same checked conversion/refusal and every
assertion. No lint allowance is introduced. That failed matrix supplies no
complete GREEN; require all unchanged current-head owners after this repair.

Portable-admission safety batch, frozen 2026-12-28 before hosted execution:
while live module installation remains incomplete, the real settings-first
portable entrypoint must match the effective-policy refusal rather than ignore
a supplied policy. Add exactly three inline CorePrepare cases, preserving
every previous case and the existing owning target:
`supplied_module_policy_never_silently_falls_back_in_either_input_representation`,
`absent_module_policy_still_dispatches_real_work_in_either_input_representation`,
and `module_unavailability_preserves_funding_deadline_and_binding_precedence`.
Use the existing real derived native fixture, never the tiny identity-only
module envelopes, with its existing fake bidder and actual fanout trace. Check
before-state policy/input presence and unchanged values; retain failure-owned
funding until drop and release it afterward. Run valid typed and JSON inputs
with supplied-empty, active-unknown and supplied-empty-role-map policies.
Independently prove absent modules dispatch one actual valid bid in both
representations. Preserve funding failure, spent outer deadline and invalid
binding precedence over the module refusal, and module refusal over input work.

Publish these tests before implementing the guard. Actual hosted assertion
RED on successful preparation of a supplied module object is required; a
compiler/setup/census failure is not RED. Then add the fixed unavailable
guard after the original funding/deadline/binding gates and before input
capture. Extend the existing exact CorePrepare prefix and rehashed in-memory
source refusal family for deletion, inversion, a wrong policy field and cfg
disabling; preserve all existing source owners/counts/controls and the final
CommonSourceComplete assertion. No numeric limit, reserve, equation, additional
file binding, local verification command, new job or target is authorized.
This fixes a real unqualified-entrypoint fallback but does not satisfy the
parent live-controller/funding installation or permit activation from a
matcher token alone. Continue that same-PR implementation afterward.

Actual portable-admission RED at `8f6cdab1`, run `52352575033`, secure job
`161923738252`: the unchanged
`cargo test --locked -p auctioneer-provider -p auctioneer-exchange -p auctioneer-core --all-targets`
reached the intended assertion, not a compiler/setup failure:
`unavailable modules must not be ignored by the portable API: PreparedAuction { .. }`.
Core reported `test result: FAILED. 702 passed; 1 failed; 0 ignored;
0 measured; 0 filtered out; finished in 0.49s`. The absent-policy dispatch and
funding/deadline/binding precedence controls passed. Implement the fixed
guard and exact-prefix controls without changing any of those expectations.
The complete unchanged hosted matrix on the fixing head remains required;
this RED run supplies no full-suite GREEN or live-module acceptance.

The guard's fixing head `3a7dbb4e` reached four strict hosted lint diagnostics
in the new inline tests (`52356015438`): two field-reassign-with-default
initializations and two semicolon-outside-block forms. Use complete struct
initializers and the existing block-expression semicolon convention, retaining
every assertion and scoped fixture lifetime. These are test-only lint repairs,
not behavioral RED, completed GREEN or a warning-policy exception.

Actual late-snapshot RED at `6983c090`, run `52356881847`, secure job
`161938743309`, reached both intended assertions under the unchanged all-target
provider/exchange/core command. Fresh projection returned context `1` rather
than `2`; the changed overdeep root was accepted. Exchange reported
`test result: FAILED. 405 passed; 2 failed; 0 ignored; 0 measured; 0 filtered
out; finished in 3.67s`. Original index-owner and warning-order cases passed.
Core's three portable-admission controls passed with `test result: ok. 703
passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.64s`.
Settings owner `161938743202` passed the existing 43-child/25-parent cases
(0.07s/577.47s), followed by `conformance-clippy exit: 0`.
Strict Clippy still rejected the two standalone scope blocks in the admission
test under its opposing semicolon rules, and the test-only snapshot scaffold's
unnecessary Result. Preserve the fixture scopes/assertions using three small
inline test helpers; retire the scaffold after this observed RED. Do not add
lint allowances or claim that these component results complete the matrix.

REVIEWER repair batch, frozen 2026-12-28 before hosted execution: preserve all
prior tests and existing targets. Publish the following behavioral controls
before their corresponding semantic fixes; actual assertion RED is required
for identifier/SF2 grants, repeated response indices, malformed precision and
the plan-capacity boundary. Correctly implemented adjacent controls may pass.

| Existing owner | New literal case names |
| --- | --- |
| Privacy recipient units | `recipient_purpose_one_only_preserves_other_grants_but_withholds_ids`; `recipient_ids_require_matching_user_and_gvl_purpose_two_through_ten`; `recipient_ids_require_matching_legitimate_interest_user_and_vendor_basis`; `recipient_ids_cannot_use_bidder_only_purpose_bypasses`; `recipient_work_requires_user_optin_for_declared_sf2`; `recipient_work_requires_gvl_declaration_for_declared_sf2`; `recipient_sf1_vendor_exceptions_cannot_restore_exact_geo_under_enforcement` |
| General view units | `coppa_required_facts_refuse_withheld_slots_but_keep_transaction_ids`; `coarse_declarations_distinguish_local_coarsening_from_coppa_parent_removal`; `optional_exact_local_coarsening_omits_full_width_ips_independently`; `required_receiver_denials_refuse_ids_user_fpd_and_tids_independently`; `receiver_keep_bits_select_narrower_ipv4_and_ipv6_in_both_directions`; `impression_tid_precision_declarations_are_invalid_even_without_values`; `geo_ip_declarations_without_precision_are_invalid_even_without_values` |
| General blocking units | `proposal_node_count_refuses_before_copying_duplicate_codes`; `proposal_string_bytes_refuse_before_copying_duplicate_strings` |
| General selection units | `repeated_in_range_indices_are_idempotent_in_both_response_sinks`; `overlength_repeated_indices_taint_without_changing_the_original_scope` |
| Provider plan units | `general_plan_order_vectors_retain_only_the_requested_capacity`; `membership_and_stage_refusals_precede_an_already_detectable_conflict` |
| Core profile units | `an_existing_binding_refuses_before_a_second_envelope_or_catalog_mismatch` |
| Existing copied-core child | `config_callbacks::effective_policy_accepts_linked_authoring_but_runtime_still_requires_qualification`; `config_callbacks::effective_policy_refuses_linked_reader_writer_conflict_before_unavailable` |

Retain all 43 prior child names and add those two, with literal census 45,
resource-only filtered count 45 and zero-run filtered count 46. Do not alter
its 1/256/512 allocation variants, thresholds, refusal oracles or zero/duplicate
report controls. Expand the existing alias-origin case with all three reserved
spellings and separate operator/product noncolliding positives. Add the missing
`reject`-with-unused-index row in the existing canonical fake case and the
nonempty-site/no-content row in the existing exact-byte contextual case.
Make unusable-consent's empty-GVL invariant explicit. None constructs a module,
installs a reserve or certifies physical fit. The same initial linked-activation
refusal gate remains until the full qualified executor replaces it.

The pre-copy controls use duplicate proposals whose deduplicated result fits
the same limit; unchanged-input and admitted-neighbour assertions therefore
distinguish early refusal from post-apply capacity enforcement without a new
allocator or allocation-measurement claim. Response duplicate indices within
population length must become idempotent as the existing specification states.
Retain the old foreign-index taint controls; replace only their contradictory
duplicate-refusal inputs with independently overlength repeated lists, preserving
all refusal/cleanup assertions and adding the valid-duplicate positives above.
No length bound or original-scope uniqueness requirement is relaxed.

For the splitter fix, retain the original 33 caller members and add the four
actual extraction declarations, asserting the complete literal 37-member set
and the 15-member retained population lineage. Preserve type rosters, storage
and work equations, all prior requested-key controls and `CommonSourceComplete`.
Add nine independently rehashed stale-root, regroup, replacement-map and
cfg-disabled controls below the byte gate; identity equality alone is not a
semantic proof. There are still no active hooks in this extraction, no new
numeric premise or physical funding claim. The enclosing module feature,
both original live-feature threads and downstream target gates remain open.

Actual review RED at `a30a8a0f`, run `52362650388`: secure owner
`161958411449` passed core (`704 passed`, 0.48s) and all four late-snapshot
controls, then exchange reported `test result: FAILED. 415 passed; 3 failed;
0 ignored; 0 measured; 0 filtered out; finished in 2.80s`. These are exactly
the repeated-index and two invalid-precision controls, each at its intended
assertion. The five new valid view/intersection cases and both pre-copy
controls show `... ok`; this does not credit the later rows inside a failing
case before GREEN. Settings owner `161958411801` passed every literal child
case (45, 0.05s) and all parent cases (25, 467.42s), then conformance Clippy
exited 0, including both linked-module admission/conflict controls and the
expanded alias-origin case.

The complete default-workspace command in `161958411716` independently
reached all six intended recipient assertions: unauthorized identifier grants
were still true and absent SF2 prerequisites still allowed work. Privacy
reported `test result: FAILED. 333 passed; 6 failed; 0 ignored; 0 measured;
0 filtered out; finished in 1.77s`. The plan-capacity control observed capacity
4 versus the requested 1; provider reported `test result: FAILED. 1304 passed;
1 failed; 9 ignored; 0 measured; 0 filtered out; finished in 2.02s`.
The existing fake unused-index case passed with its added reject row. Preserve
all those expected outcomes when publishing the prepared fixes. A separate
test-only `get_unwrap` diagnostic is not behavioral RED: use the existing
test indexing policy for that map lookup without a lint allowance.

That default run also exposed independent unexpected layout-oracle failures:
the native report's fixed construction owner grew 48 bytes and Axum's
two-auction totals grew 96 bytes. Do not derive replacement literals from
those failed assertions. Temporarily reuse the prior same-PR
`inspect-provider-policy-layout.sh` in the existing Linux CLI job before its
ordinary suite. It compiles only the existing core library with debug info,
selects exactly one Cargo-reported archive and reads compiler-emitted DWARF,
refusing reader diagnostics. Record the source/tree/compiler/lock/archive
identities and complete marker, then remove the temporary diagnostic after
capturing the independent leaves. Preserve all existing test commands,
timeouts, jobs, targets and numeric assertions until that witness exists.
GNU facts cannot refresh a macOS oracle; a repeat of the isolated macOS
compile-only capture needs its own narrow authorization. No local build,
physical-qualification claim, extra reserve or numeric limit is implied.

The first fixing head `350a6300` completed the independent GNU capture step,
but its complete output still needs inspection before any oracle refresh.
Strict native and guest Clippy reported `shadow_reuse` in the identifier
helper (`vendor` destructuring, job `161969560349` and guest
`161969723287`). Rename only that resolved binding to `authority`, keeping
both shared legal-basis calls and every condition/assertion unchanged. This
failed matrix is not GREEN. The maintainer separately approved bounded native
host simulations for live-controller tests: use real derived inputs and
independently bounded fixture owners, not the existing tiny identity-only
envelopes. Production physical certification remains deferred and explicit.

- [x] Factor the existing grouping implementation into one participation/index
  discovery and a later root snapshot, retaining the same selection logic for
  ordinary splitter callers. Keep per-bidder privacy denials before processed-
  General, then ordered General and RTD, then sampling/cap, snapshot, projection
  charging and materialization. Never reconstruct the alias plan or a second
  receiver/impression product. Pin root freshness, unchanged grouping/error
  semantics and privacy-before-General warning order in existing tests.
  Tests-first extraction roster, frozen 2026-12-28 before hosted execution:
  `late_snapshot_projects_current_root_without_rediscovering_membership`,
  `late_snapshot_moves_the_existing_index_owner_without_cloning_it`,
  `participation_retains_alias_and_disabled_warning_order`, and
  `late_snapshot_refuses_an_overdeep_root_before_serialization` are inline in
  the existing split owner. Use only existing capable fake bidders. Preserve
  every old case. The initial test-only adapter deliberately delegates to the
  current combined implementation; require actual stale-root and overdeep-root
  assertion failures, not compiler/setup failures. The fixing implementation
  retires that adapter and the combined body, keeping one selection algorithm.
  Pin current-root blocking/context projection, immutable before-state,
  no membership rediscovery, original vector allocation/capacity after a move,
  independent literal alias/dropped-collision/disabled-warning order, and an
  unchanged valid-root positive beside the overdeep refusal. Update the same
  source-proof lineage and refusal controls without dropping original owners,
  relaxing completion or replacing physical funding with a test identity.
- [x] Complete the fixed-baseline composition/sensitivity controls for owners
  whose processed stage declares `may_add_blocking = true`, demonstrating the
  fixed post-privacy/pre-General
  participation view and original scope/capacity checks. Earlier protected
  readers' masks still intersect monotonically but are not observable by a
  later string writer. Use the synthetic reader/writer descriptors over the
  one canonical implementation, with independently permitted declarations,
  reversed order and an already-excluded original index. Derive the writer's
  blocking string from its received roster, independently vary the reader's
  exclusion, and assert the same baseline roster/string in both orders.
  Assert before-state presence and reader invocation, plus the reader's
  committed exclusion in each composed order: the selected receiver has exactly
  one original receiver/impression entry, is not dispatched and has its fixed
  General-drop warning. Keep the
  already-excluded case separate; it cannot substitute for this positive.
  A separate narrowed-input sensitivity control must change that string;
  a constant-output writer is not an acceptable oracle. The conditional fake
  program must observe the declared present fact/precision before excluding
  that sole entry; a no-control noop is not invocation evidence.
- [x] Complete composed checks binding processed writer baselines and
  receiver-writer co-activation to
  the explicit immutable per-stage flag, including operator-inactive stages,
  not observed calls or absence of reads. Use the third immutable receiver
  writer for pre-factory refusal; independently show a mask-only receiver
  owner with its flag false can coexist with a protected reader. A fourth
  descriptor is not needed: the existing processed writer declares
  `bidder_request` with that flag false and returns `RejectReceiver` in this
  positive, preserving a separate sibling. An undeclared
  or protected-owner `add_blocking` must taint the entire invocation under
  case (a), even if the callback ignores the error. Provider review must
  reject within-request cross-stage state beyond the permitted typed blocking
  state, including a protected-derived bit used for later masks; `&self`
  cannot enforce this trusted-code obligation.

- [x] Implement the approved mapping with the closed `ContentContext`,
  `ContextualFacts` and `ContextualPatch` to the provider's enrichment contract.
  Typed-code batch, frozen 2026-12-27 before hosted execution: use private
  provider `src/contextual.rs`, re-exporting the approved three records and
  fixed conversion error only through `enrichment`. Keep ordinary module
  wiring, existing dependencies and inline units. The borrowed facts expose
  exactly normalized domain/context; the proposal contains only the optional
  closed context. Neither can construct a request or authorize a commit.
  Delegate integer decoding/serialization to the locked Serde derive's
  checked `i64` conversion, with no new parser, dependency or generic map.
  Context7's container-attribute documentation was checked against the actual
  locked `serde_derive` 1.0.229 conversion paths before writing this batch.
  Freeze the three inline controls
  `contextual_codes_decode_every_literal_without_relabeling`,
  `contextual_codes_serialize_as_the_exact_protocol_integers` and
  `contextual_codes_refuse_non_table_values_and_wrong_json_types`.
  Their expected table is the seven protocol literals, not generated from
  the implementation; wrong numeric/type boundaries use `json!`.
  Seed the conversion bodies as refusal/zero-only scaffolds for actual
  hosted assertion RED before implementing the mapping. Do not credit the
  record declarations as a projector/applier, real enrichment I/O or funding.
  Native and all three guest strict-lint owners at `d8ebcd7a` identified
  `assertions_on_result_states` on the two new negative-code loops. Use
  `unwrap_err` there, retaining the same refusal assertion for every value,
  without a lint allowance or changing the conversion scaffolds. This lint
  failure is not behavioral RED.

  Actual conversion RED at `d8ebcd7a`, run `52165126783`, secure job
  `161306903585`: the unchanged provider/exchange/core all-target command
  exited 101 with
  `test result: FAILED. 1275 passed; 2 failed; 9 ignored; 0 measured; 0 filtered out; finished in 2.71s`.
  The decode assertion saw `Err(ContentContextError)` instead of `Ok(Video)`;
  the serialization assertion saw zero instead of one. The negative numeric/
  type control and all original cases passed. Later rows in the two early-
  failing loops were not yet executed. Replace only the two scaffold bodies
  with the seven exhaustive literal mappings, retaining all seeded assertions
  and refusal cases; require their actual full GREEN on the fixing head.

  Atomic contextual batch, frozen 2026-12-27 before hosted execution: use
  private exchange `enrichment/contextual.rs`, under the same test-staged
  boundary as General until the live caller has independently funded owners.
  Freeze these twelve inline controls:
  `contextual_projection_borrows_only_normalized_domain_and_closed_context`,
  `contextual_projection_does_not_invent_domain_from_page_or_publisher`,
  `contextual_projection_uses_existing_normalization_precedence`,
  `contextual_projection_refuses_null_or_malformed_publisher_content`,
  `contextual_fill_creates_only_missing_context_and_preserves_identity`,
  `contextual_fill_preserves_content_siblings_and_is_idempotent`,
  `contextual_fill_refuses_publisher_conflicts_without_any_mutation`,
  `contextual_none_is_an_exact_noop_even_for_opaque_inventory`,
  `contextual_fill_never_creates_site_on_app_or_dooh`,
  `contextual_fill_checks_node_boundary_before_commit`,
  `contextual_fill_checks_exact_serialized_byte_boundary_before_commit`, and
  `contextual_provider_order_never_overwrites_an_earlier_fill`.
  Refusal/zero-only scaffolds obtain intended assertion RED before the real
  projector/transaction. The node oracle uses independent literal eight/nine
  boundaries for the minimal request; the byte oracle serializes the literal
  expected whole request, independently of the allocation-free sizing helper.
  Every refusal compares complete before/after bytes. The normalized-domain
  controls use the existing `prepare`, not a new URL parser or source fallback.
  Synthetic unbounded test caps do not install runtime allowances or prove
  funding. At that seed the depth-criterion clarification was still pending;
  the maintainer subsequently selected the reachable controls below. This
  batch does not claim an unreachable patch-induced overflow or
  replace the required live fake/alias/receiver, authorization and funding cases.
  Strict hosted Clippy at `1ff1746a` found three fixture-only diagnostics:
  the site constructor's `json!` borrowed its by-value argument, and the
  no-fallback case reused two unrelated binding names. Move the site value
  directly into the synthetic wire object and name the app/DOOH result
  distinctly. Keep every assertion, input, case and lint setting unchanged;
  these diagnostics do not substitute for the intended assertion RED.

  Actual contextual transaction RED at `1ff1746a`, run `52166352052`,
  secure job `161310976907`: the unchanged provider/exchange/core all-target
  command exited 101. All twelve frozen cases executed, with the two
  malformed/conflict refusals passing and the other ten failing on the
  deliberate refusal scaffold. All original 363 exchange cases passed:
  `test result: FAILED. 365 passed; 10 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.74s`.
  Node/byte cases reached `Err(Malformed)` versus `Err(Construction)`, not a
  baseline-admission failure. Site-absence reached `Err(Malformed)` versus
  `Err(NoSite)`; positive/no-op/normalized cases reached the intended refusal.
  Later rows after each early assertion still require actual GREEN. That
  secure command stopped at exchange and did not execute provider units, so
  this run is not credited as conversion GREEN or a whole-suite pass.
  Replace the two contextual scaffolds with the same private borrowed
  projector and prospective whole-request transaction. Inspect content shape
  without collapsing null into absence, count the original tree and exact
  serialized growth without an output tree, then perform only the one admitted
  insertion. The flat integer creates no container deeper than root/site/content;
  retain the existing whole-tree depth preflight and node/byte caps. The
  subsequent depth clarification is recorded below. Preserve every seeded assertion. Independent
  live funding/authorization, real fake/receiver/alias acceptance and the full
  fixing-head matrix remain required; this is not serving activation.
  At `4a40ff57`, native and guest strict Clippy identified only the local
  content/context name similarity and the two-arm optional-object match.
  Use a distinct fields binding and `if let`, preserving both branches,
  structural deltas, sizing and all assertions. No lint allowance is added.

  At lint-fixing head `1cab6969`, secure job `161320762531` completed
  successfully (exit 0). All twelve contextual transaction controls and all
  three code-conversion controls executed `... ok`. The unchanged all-target
  command reported:

  ```text
  test result: ok. 375 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.64s
  test result: ok. 1277 passed; 0 failed; 9 ignored; 0 measured; 0 filtered out; finished in 2.72s
  ```

  Native and all three guest strict-lint owners passed too. At the depth
  clarification checkpoint, that full matrix was 21/25 with zero failures;
  four owners were still running. Do not call it a full-matrix pass or use
  these results as execution of the following two newly approved controls.

  Maintainer-confirmed depth coverage, 2026-12-27: add
  `contextual_fill_preserves_an_independent_depth_128_sibling` and
  `contextual_fill_refuses_an_already_overdeep_129_input_unchanged` to the
  same inline owner. These two cases pin the existing preflight, not a new
  runtime behavior. Construct the opaque sibling by moving nested array
  values, classify its depth independently with literal 128/129, preserve
  all twelve original transaction controls and the node/byte overflow cases,
  and compare unchanged sibling/request bytes on success/refusal respectively.
  The first must create the missing context while preserving depth 128; the
  second must refuse before mutation despite unlimited synthetic node/byte
  caps. No artificial implementation fault, new limit, target or job is added
  merely to manufacture RED for already-implemented depth admission. Their
  actual hosted execution and the unchanged full matrix remain mandatory.

  Implement its one engine-owned applier in the exchange's enrichment owner;
  retain `Site::other` as the current representation rather than expanding
  every OpenRTB inventory model merely for this field. Select only admitted
  normalized `site.domain`/context, including existing normalization fills,
  without additional URL parsing or publisher-domain fallback. No raw map, arbitrary
  patch language, user-data write or new external provider is introduced.
- [x] Complete the remaining alias/receiver and authorization/funding
  composition controls, retaining recorded RED/GREEN for all seven literal code mappings and
  invalid types/codes, actual fill and idempotence, null/malformed publisher
  content/context, publisher conflict, no site on app/DOOH, and unchanged
  siblings/identity. Add explicit-domain/Referer precedence and normalized
  page/Referer-fill controls. Add ordered-provider and alias/receiver controls using
  the canonical enrichment fake. Test node/byte growth limits independently,
  plus depth-128 preservation and already-overdeep depth-129 refusal,
  before atomic commit, exact no-op behavior, and zero work before funding/
  recipient authorization. This uses existing targets and original limits.

Pure arithmetic checkpoint, 2026-12-19: add the specification's explicit
`module_timing` API in the existing exchange unit owner. Hosted tests-first
controls independently vary both reserves, original cutoff, sub-millisecond
rounding, existing advertised time, construction elapsed and completion/host
lifetime. Preserve expiry precedence, exact fence equality and the distinction
between physical reserved time and a smaller existing advertisement. Keep the
stamp private and non-cloneable; cap analytics lifetime before adding. This
does not invoke modules, alter the current `tmax` path or satisfy timing,
funding/source/host acceptance. No test target, job, default or reserve is added.
At tests-first head `ee7cc68`, hosted secure job `155742204765` executed
`cargo test --locked -p auctioneer-provider -p auctioneer-exchange -p auctioneer-core --all-targets`.
Its exchange summary was `318 passed; 13 failed; 0 ignored; 0 measured;
0 filtered out`, exit 101. Exactly thirteen new behavior controls failed;
the positive-submillisecond refusal control already passed. There was no
compile/setup failure in this owner. Implement checked arithmetic without
changing those fourteen tests, then require full current-head hosted GREEN.

- [x] Implement processed-General, ordered RTD patch commit/discard and
  receiver-General at the specified seams, with atomic bounded blocking
  projections, masks, taxonomy checks and immutable identity/alias attribution.
- [x] Preserve original deadline precedence. Compute invocation-only enriched
  tmax at construction entry using the reviewed allowance; apply the final
  no-await dispatch fence. Keep the existing batch `send_all` path unchanged.
- [ ] Through existing fake-based exchange/handler conformance, prove disabled
  equivalence, all scopes/failure shapes, independently varied timing, sibling
  progress, no over-advertised time and exact-once release on every refusal.

Reopened in the 2026-12-31 review: the earlier evidence did not exercise every
required body/HTTP and engine-capacity outcome. The expanded controls and
refusal-only test-support scope need hosted RED/GREEN before this item is
complete. The no-live-bidders oracle remains code 2; the maintainer approved
including #286's correction here under the dated amendment above. Expired-GCL
build failure is not intended behavioral RED and supplies no passing result
for these controls.

The refreshed tests-first checkpoint `06a06ec3` normally merges `main` after
archive refresh #293. In run `53071648189`, settings job `164340304097`
confirms the independent once_cell-roster RED (actual ten packages versus
eleven required): `test result: FAILED. 25 passed; 2 failed; 0 ignored;
0 measured; 0 filtered out; finished in 379.77s`, exit 101. Its other failure
is a new timing-fixture setup error: the enrichment endpoint was absent,
so the child refused settings before timing. Add that fixed endpoint without
changing the one-field maximum-tmax variation or its exact boundaries; do not
credit this setup error as timing RED. Secure job `164340303974` confirms the
GPP no-bid RED at the same head: actual `nbr: 7` versus expected `nbr: 2`,
`test result: FAILED. 5 passed; 2 failed; 0 ignored; 0 measured;
0 filtered out; finished in 0.08s`, exit 101. These are hosted failures, not
GREEN or closure of this item.

## Task 9: Implement response stages and post-response analytics

**Owners:** exchange post-collection validation/selection/response passes,
core completion handoff, existing host resource/lifetime owners and provider
General/Analytics contracts and isolated harness.

Implementation status reconciled 2026-12-29: the response controllers in
`general/selection.rs` and `general/execution.rs` are consumed by the live
caller. Exchange `run/analytics.rs` builds the authorized minimal projection;
core `auction/operation.rs` and `auction/analytics.rs` transfer selected owned
settings/recipients under the same admitted Aux owners. Job `162840867662`
at `3dd95f2a` executes all 55 children successfully, including the raw/
aggregate/final combinations and actual success/error/cancelled/contended
analytics completion with strong terminal wire-count oracles. These complete
the implementation and finite native paths, not every named TCF/SF1/ID-ceiling
composition below or production host/embedded acceptance. Those compound
acceptance items, final CI/source completion and independent review stay open.

Atomic selection tests-first checkpoint, 2026-12-26: stage the one private
`general/selection.rs` implementation through the same existing test-only
module boundary as the protected view. It will back both response-mask sink
traits, not add another registry, test target or copied auction framework.
The caller supplies an exact-length prepaid boolean workspace and the
immutable original-index scope. The component may only intersect/remove
membership and may return a validated mask only after all actions and the
callback succeed; ignored action errors taint the whole transaction. A
failure clears its temporary mask, never commits a partial result. This
component supplies no host timing, memory permit, work qualification,
provider construction or actual response-stage activation. Those remain
the unchanged live-caller obligations below. Freeze these inline controls
before their first hosted run:

- `unmodified_selection_preserves_original_scope_and_prepaid_storage`
- `selection_requires_exact_workspace_and_unique_original_indices`
- `repeated_restrictions_intersect_without_reordering_or_resurrection`
- `ignored_invalid_restriction_taints_the_whole_transaction`
- `ignored_invalid_exclusion_taints_even_after_a_valid_restriction`
- `callback_failure_discards_a_valid_staged_mask`
- `empty_restriction_is_a_valid_empty_mask_not_an_auction_rejection`
- `raw_and_aggregate_sinks_share_the_same_original_index_mask`

Publish against a fail-closed scaffold and require actual intended hosted
RED before its semantic implementation. Preserve these controls for GREEN;
they do not replace the copied-core three-stage execution, callback/fence,
funding or no-I/O acceptance. No Task-9 completion follows from this seed.

Response invocation batch, 2026-12-28, frozen before hosted execution: compose
the same selection transaction with the canonical fake's real raw/aggregate
callbacks and final observer, without cloning a typed request or allocating
another candidate tree. Keep setup/capacity refusal outside the callback's
discard-and-continue outcome. Only a successful explicit commit exposes a
mask; cleared scratch after an error is never a committed all-drop selection.
Require exact original candidate scope and raw receiver binding before any
callback. Final observation has no result-replacement or veto channel.
All ten current selection units remain, with eleven new inline controls:

- `raw_controller_commits_original_candidate_mask`
- `aggregate_controller_commits_original_candidate_mask`
- `response_controllers_discard_callback_error_after_valid_action`
- `response_controllers_discard_ignored_invalid_action`
- `response_controllers_do_not_resurrect_or_renumber_candidates`
- `response_controllers_commit_a_valid_empty_selection`
- `raw_controller_refuses_foreign_receiver_before_callback`
- `response_controllers_refuse_workspace_length_before_callback`
- `response_controllers_refuse_duplicate_or_mismatched_scope_before_callback`
- `final_controller_observes_selected_facts_without_mutation`
- `final_controller_discards_callback_error_without_veto`

Publish the no-callback/no-commit scaffolds alongside these cases and require
actual hosted assertion RED before their semantic replacement. Private
composition does not grant serving activation or replace the ordered live
driver, qualified work/funding fences, canonical fact construction, completed
decoded-response ownership or copied-core acceptance below. Do not add a
per-candidate deadline gate or change any prior selection assertion.

- [x] Run bounded synchronous General hooks after collection at all three
  response stages, retaining the single decoded charge and normal selection.
  A cutoff-reaching sibling cannot erase an already completed valid response.
  Aggregate returns masks only and final is supported observation only;
  neither hook can reject the auction. Callback errors/timeouts discard the
  entire staged transaction and retain the existing input with a fixed warning.
  Independently test (a) invalid/ignored-taint actions, (b) engine capacity
  failures, and the existing post-collection timing rules. Case-(c) protected
  requirements apply to request stages only; response declarations must refuse
  such requirements at discovery, not invent an impossible response fact.
  Preserve the request-stage mandatory-fact matrix, original expiry precedence,
  E.5 distinctions and earlier valid commits. The writer's actual response
  entries/programs in the copied-core fixture exercise all three stages.
- [x] Complete copied-core protected-input acceptance for the implemented
  authorized minimal analytics summary with its immutable request decision.
  Transfer a separately funded bounded owner after successful
  response completion, never a borrowed request/result or delayed response.
  Under the protected-view design whose approval is reported above, authorize derived routing counts/outcome
  against every declared protected input before summary construction; test
  independent recipient allow/deny, no-secret/no-I/O denial and truthful counts.
  Run the complete per-fact/declaration matrix inline beside privacy's gate,
  passing neutral closed reader/recipient declarations and effective grants
  directly. Separately, actual recipient-evaluator inline tests
  `recipient_exact_geo_requires_declared_sf1` and
  `recipient_exact_geo_requires_user_sf1_optin`, plus
  `recipient_exact_geo_requires_gvl_sf1`, run under enforced SF1 with
  real resolved TCF/GVL, not injected grants. From a granted positive change
  only the manifest's SF1 declaration, only the user's opt-in, or only vendor
  8's GVL specialFeatures respectively; assert exact authorization withheld
  in each negative. All three inputs are conjunctive when SF1
  applies without an exception/basic downgrade; the manifest cannot substitute
  for the GVL entry. Keep all other vendor/purpose,
  host/activity/regulatory inputs fixed. Include user_keywords, TIDs,
  coarse-declared geo and absent class
  declarations there; the pinned reader/one recipient cannot instantiate every
  combination. Keep the copied-core fake_analytics_recipient ID-ceiling flip as actual
  generated core-admission/completion/gate acceptance, with its precise_geo
  declaration/exact grant and all other permissions independently valid.
  Add `analytics_derived_sf1_optin_controls_summary` in that same copied module:
  General's host geo ceiling is false in both runs, so its optional IP is
  coarse; IDs and all other grants stay fixed/permitted. Flip only encoded
  user SF1 with recipient SF1 still declared. The real derived exact grant
  must suppress the negative's summary/factory/secrets/I/O, with the same
  constructor-sentinel positive and a normal authorized-delivery positive.
  This bridges the evaluator to the gate; a forged denied grant is not enough.
  The reported-approved precision binding requires the recipient's existing
  `precise_geo` declaration and effective exact-geo/IP permission for any
  declared geo/IP read, including a coarse read. Test a missing declaration,
  denied grant and coarse-only grant independently, plus a fully authorized
  positive. Bind ID facts to `ufpd != omit` plus effective ID permission,
  `user_keywords` to that declaration plus effective user-FPD permission,
  and TIDs to `transaction_ids != omit` plus effective TID permission.
  Test a reader of IDs with optional recipient `ufpd`, user FPD allowed and
  IDs denied only by that recipient's host `allow_ids = false`: no
  summary/factory/credential/I/O. Hold General's own ceilings, LMT/CCPA/COPPA
  and recipient user-FPD/geo/TID authorization fixed. Flip only the recipient
  ID ceiling for the positive; keep request-wide LMT as a separate case.
  Independently vary TID declaration and
  effective permission. Required `ufpd` keeps its independent both-domain
  rule. For derived-count admission optional and required declarations both
  need the specified effective authorization. A coarse-only geo reader still
  requires an exact-capable recipient, including its existing vendor SF1
  declaration/user opt-in when enforced. Record the separate reported design
  approval; do not attribute it to the earlier abstract channel-gate decision
  or claim that the unimplemented gate has passed acceptance.
- [x] Complete bounded native host/embedded acceptance for completion failure, abandonment,
  expiry, denied/missing host
  capabilities and exact-once cleanup. Refuse unsupported analytics activation;
  do not introduce retries, queues, a new pool or a second configuration path.
  This is the maintainer-approved native host simulation, not physical
  certification or real-host support. Production host/adapter acceptance
  remains with #85 and #72–#75 before claiming support there.

## Task 10: Review and verify the complete runtime delivery

Common-proof join repair, 2026-12-28: application artifact owner
`161976544103` at `b0c78692` reached the unchanged final assertion with
shape complete and storage/work/stack/attempts incomplete. Existing diagnostics
identify `plans/caller`, `plans/attempts`, then `formula/project`. Source review
found that the exact-token CorePrepare recipe omitted the production guard's
trailing argument comma. Match that one statement exactly in the recipe, its
original-statement control and all three predicate/cfg substitutions; keep
deletion and every refusal expectation. The handoff census must also retain
the same original 33 declarations plus four extraction members: require 37
and independently assert each new key, leaving both original membership
assertions intact. No source matcher is widened, no owner or equation is
removed, and `CommonSourceComplete` remains the final required result. This
source diagnosis is not executed fixing-head proof evidence; full hosted
source/compiler and artifact verification remain mandatory.

Test-lint batch, 2026-12-28: hosted native job `161976362401` at
`b0c78692` and the guest lint owners report 17 new exchange-test diagnostics:
two shadowed expected bindings, the existing integer-division restrictions,
one overly complex matrix and untyped numeric JSON/range fixtures. Preserve
every test name, row, value and assertion. Give JSON integers/ranges explicit
types, use checked division for the same duplicate count, distinguish wire
from typed expected values, and extract only the matrix's unchanged literal
value assertions to an inline helper. Add no lint allowance, production change
or test target. Hosted verification remains required; these are lint failures,
not behavioral RED or full-matrix GREEN.

Hosted verification repair, 2026-12-28: fixing head `cb85397f` exposed
`E0382` in the new independently rehashed participation-refusal helper: one
non-Copy error value was used in multiple expected results. Construct an
identical fresh error for each expectation without changing any selector,
mutation, refusal or assertion. This is a compile repair, not functional RED.
The completed GNU capture in CLI job `161969723131` independently reports
the HTTP future at 14,480 bytes, with the other three native owner leaves
unchanged. Record its full identities, DIEs and completion marker in the
existing layout evidence, refresh only the two GNU/Linux leaf oracles, and
remove the temporary capture script/step. No production getter supplies an
expected value; no equation, reservation or limit changes. The separate
macOS oracle remains pending its own witness. Full fixing-head hosted
verification and the live controller tasks remain open.

Round-3 repair GREEN, `2e35b4a`: all 25 existing hosted checks completed
successfully. REVIEWER independently read their raw logs and found identical
dispatched test names/pass populations relative to `e566050`. CREATOR also
retrieved the exact secure/default/insecure allocation-owner logs: each ran
`production_resolution_funds_supplied_module_refusal_and_cleanup ... ok`,
with the respective result lines:

```text
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.15s
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.18s
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.82s
```

These are supplied GitHub executions from run `50846768310` jobs
`156933180146`, `156933179991` and `156933180169`, all checking out synthetic
merge `4b85107` of `2e35b4a` into `00aba71`. The allocation fixture repair is
verified there, not by a local test. The subsequent round-4 written packet
corrections require their own unchanged full hosted matrix because the
complete PR remains code-bearing. Neither historical GREEN nor the bounded
document checks complete live modules, confirm the later reported packet approval or
authorize merging.

Round-2 repair checkpoint, 2026-12-20 Pacific: REVIEWER independently read
all 25 successful hosted checks at `e3c55df` (synthetic merge `a44aa5b` into
main `00aba71`) and verified no test was removed. It accepted 11 of the 18
original findings. Its raw schema results were 1,180 ordinary source cases,
350 compiler controls and 327 development cases, all with zero failures;
config units passed 450 and provider units passed 1,257 with the unchanged
nine environmental ignores. These are supplied hosted results for that
head, not acceptance of later commits or the still-unfinished runtime work.

At the tests-only checkpoint, direct maintainer confirmation authorized the
128-entry-per-list and out-of-line Box choices, with pointee funding. Tests-
first commits `6b16ff9` and `bc2c628` add independent seven-list boundaries,
all-lists-at-cap acceptance, exact reserved/undeclared feature refusals,
root-layout independence, late-stage unit-result typing, retained pointee/
replacement cleanup and production extraction/refusal funding controls.
Their intended hosted failures had not yet been observed at that checkpoint.
The subsequent run and dependent cutover are recorded below.

The six cancelled jobs at isolated rename head `4d08d0e` were rerun through
existing run `50451357184`, attempt 2, after `e3c55df` finished. Do not push
a new head while that would cancel the historical run's shared PR-ref
concurrency group. Record actual completion/failure before releasing the new
tests-first batch. No new job, target, mutation PR or acceptance waiver is
part of this sequencing. At that checkpoint the one compile-only macOS
witness still required direct confirmation; the 2026-12-21 decision above
subsequently granted that narrow exception. It does not permit local tests,
Clippy or proofs.

Subsequent hosted verification at `26104e8`: strict Clippy job
`156571596060` produced precisely the two intended late-result `E0308`
controls: expected `Result<(), GeneralError>`, found
`Result<AuctionDecision, GeneralError>`, exit 101. Secure job `156571597635`
then executed config units and reported `test result: FAILED. 451 passed;
2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.40s`.
The failures were the independent root-size comparison (1,304 versus 1,256)
and acceptance of a 129-entry otherwise-valid list. The new reserved/undeclared
feature control passed by name. These are intentional hosted RED results,
not setup failures, GREEN or evidence that the API itself was already cut over.

The six historical rename reruns also completed successfully at `4d08d0e`,
checkout `4addb23` into `5ef2396`, before the new push. Schema reported
1,174 ordinary, 350 compiler and 321 development cases with zero failures;
all original five workflows now have success conclusions. The original
isolated-run requirement is satisfied without a static-only amendment.

- [x] Obtain independent cap/layout assertion RED and exact late-result API RED.
- [x] Verify the subsequent early count guard, Box field and unit-result
  trait/fake/compiler-consumer hard cut with the unchanged assertions.
  At `e566050`, all 25 hosted checks completed successfully. The secure
  configuration owner passed 453 units; the provider owner passed 1,258
  units with the unchanged nine environmental ignores. REVIEWER verified
  both named boundary controls and late-stage typing in all three native
  lanes and found no lost cases except the two explicitly renamed fake
  tests. This verifies those foundations, not a live executor or macOS.
- [x] Capture changed GNU owner leaves independently in the existing CLI job,
  refresh only witnessed exact pins and remove the temporary diagnostic.
  Job `156580503901` at `b6719fa` records a 14,432-byte HTTP future,
  4,008-byte PreparedState, 1,040-byte FundedFailure and 32-byte Arc owner.
  The source-bounded 256-byte refusal body is unchanged. The independent
  owner sum is 19,768, before the unchanged 800/32 audit/wire terms.
  The concrete optional Box is 8 bytes and its pointee is 216; heap ownership
  stays in config parse/retention funding. The evidence document preserves
  the exact tree/archive identity and live-log snapshot limitations.
- [x] Obtain complete current-head GREEN for the cap/Box/API changes and
  GNU exact-layout correspondence at `e566050`. No new job or test target
  was added. Later document/code heads still require their own full matrix;
  this completed checkpoint does not waive future verification.
- [x] Obtain the separate direct compile-only macOS exception before that
  witness; no local tests, Clippy or source proofs are authorized.
  Directly confirmed 2026-12-21 after the four-choice source comparison.
- [x] Perform that one authorized capture against clean head `e99327d`.
  The default-feature core library compiled successfully for
  `aarch64-apple-darwin` with Rust 1.98.1. Independent DWARF leaves are
  14,432 / 4,008 / 1,040 / 32 bytes, plus the unchanged 256-byte refusal-body
  source bound: 19,768 total owner bytes. Record the full witness and give
  macOS its own exact pin; unwitnessed targets retain their prior branch.
  No local test, Clippy or proof execution occurred. The updated tests still
  need their applicable hosted checks; compilation is not runtime acceptance.

The subsequent `e99327d` secure job `156918486895` failed the allocation
fixture's expected malformed-config assertion after SDK `DeadlineExceeded`:
`21 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in
4.61s`, exit 101. The first two module-refusal rows had already reached
their expected validation failures. This is not called pre-existing or
waived. The allocation-only probe now installs the existing SDK monotonic
clock hook with a fixed per-probe instant, asserting that same instant
through both App and admitted RequestContext before measurement.
Keep the original extraction timeout/caps and every refusal/peak assertion;
do not increase a deadline, serialize the suite, retry a failed assertion or
accept DeadlineExceeded as the expected validation category. Allocation
observations do not establish latency adequacy. The pinned SDK's bounded
read uses this injected clock before/after readiness and during extraction;
real deadline enforcement is unchanged. Hosted verification of this
test-fixture repair remains required; no extra local Cargo run is authorized.
- [x] Complete the remaining composed discard/skip/fence and protected-channel
  acceptance under Tasks 7-9 before claiming whole-feature acceptance.

Production cutover `b6719fa` adds the early per-list count guard, changes
the single policy field to an optional Box, and makes aggregate/final
General results unit-valued throughout trait, canonical fake and compiler
consumer. The directly confirmed discard/skip outcomes and both channel
protections remain required in the unfinished live stage executor.
Both strict-Clippy jobs at that head refused a shadowed binding in the new
allocator test; the follow-up uses a distinct module-value name without
changing assertions, lint policy or production behavior. The subsequent
strict workspace lint also found the same issue in the combined-list test;
its wire value likewise receives a distinct name. Full hosted verification
was pending at those fixing checkpoints; `e566050` subsequently passed
all 25 checks as recorded above. Later heads still need their own matrix;
a successful layout capture alone is not full acceptance.

Compiler-source verification repair, 2026-12-19: retain the complete ordinary
and development dispatch. The existing job at `2d00f3e` passed 1,174 ordinary
source cases and 350 compiler controls but timed out during the required
development replay; its development lint also identified a redundant Box
replacement in a mutation fixture. Correct that mutation without changing its
generated syntax or assertions. In the existing parser helper, introduce only
the specification's finite, exact-byte, owned-clone syntax-data reuse and inline
controls. Keep all authority checks and derivations fresh, preserve every job,
target, timeout and required development case, and obtain hosted RED/GREEN and
whole-matrix timing evidence. No local suite or cached result is authorized.

At `280d1dc`, hosted schema job `155944967846` confirmed the three intended
syntax-reuse RED cases, not a setup error: `test result: FAILED. 1177 passed;
3 failed; 0 ignored; 0 measured; 6 filtered out; finished in 1232.95s`. The
same job passed all 350 compiler controls and strict compiler Clippy, then
reproduced precisely those three failures in development: `test result: FAILED.
324 passed; 3 failed; 0 ignored; 0 measured; 859 filtered out; finished in
379.62s`. Implement finite thread-local exact-byte AST reuse with owned clones,
fresh parsing for every non-inventory input and no cached failure/result/receipt.
Keep all six assertions and every authority check. Separately correct the two
actual config-unit lint errors with a typed data-error assertion and a distinct
syntax binding name. At that RED checkpoint, GREEN and duration improvement
were unverified. Later `e566050` passed the complete retained source/compiler
population and full matrix; no measured duration improvement is claimed.

- [x] Update operator examples and role-authoring guidance to
  describe only implemented behavior. Remove superseded runtime paths at
  cutover rather than keeping compatibility readers or duplicate execution.
  Remote issue alignment retains Task 4's independent review/authorization gate.
- [ ] Run every existing feature lane, source/compiler proof, allocation suite,
  adapter build/test and applicable real host acceptance through their current
  mandatory owners. No new job, weakened assertion or local suite is allowed.
  Record before/after dispatch populations and exact result lines on the
  current immutable head, with unsupported physical targets stated explicitly.
- [ ] Complete independent whole-diff review, original thread dispositions and
  current-head CI. Keep #69 open until all its acceptance is delivered; #85,
  real integrations and host-owned prerequisites are not closed by implication.
  Merge only under the Creator skill's separate current-head user/approval gates.

### Batched Review Controls, 2026-12-29

Preserve the existing same-PR contract and full hosted matrix. New review
controls stay in their current inline/source/compiler owners; no extra target,
job, dependency, runtime setting, limit, reservation or workload is introduced.
Publish the real module-sink URL controls before enforcing the canonical
spelling rule, and require their hosted assertion RED before that fix.
Correct logic receiving additional coverage is not deliberately broken merely
to manufacture RED, and no unexecuted mutation is claimed as killed.

- Exercise literal and percent-encoded dot segments through the actual module
  sink. An accepted canonical sibling retains the exact compared URL and body;
  the differing raw spelling must refund its slot and invoke no destination or
  body callback. Independently prove bidder requests retain both original
  spellings. Keep the one shared reserve/build/validate/body/commit algorithm.
- Check Analytics and General contract coverage independently with both linked
  owners and all numeric dimensions fitting. Selecting covered A is accepted;
  selecting unqualified B refuses. Measure five distinct nonzero General stage
  populations, with literal counts 1/2/3/4/5. A private catalogue-injection
  helper shares the unchanged production measurement algorithm; actual compiled
  consumers still exercise the public discovery-bound entrypoint.
- Exercise `QualifiedModuleResources::admit_demand` in the linked copied-core
  consumer: equality, exceeded domain with unchanged Context, and exceeded
  Context floor with an otherwise fitting domain. The synthetic records remain
  matching-only; they are never installed as executable qualification.
- Give one generated settings owner two optional string-list fields of
  different lengths. Assert selected/none/all/sibling counts and initialized
  bytes before and after projection and authoring-owner destruction, retaining
  every existing consumer, assertion and allocation variant.
- Check missing dimension values and arithmetic overflow separately from the
  `isize` allocation ceiling, including a product that fits in `u64` but not
  allocation capacity. Exercise diagnostics through both the module owner and
  borrowed sink, including commit/discard without spending a call slot.
- Put a foreign receiver only in a later raw candidate, independently for its
  index, requested key and canonical key. Keep the matching first candidate,
  unchanged scratch/non-invocation assertions and adjacent valid invocation.
- Run unmutated re-rendered `run` and `split` syntax through the exact same
  rehashed semantic chain used by the participation-refusal controls, at zero
  and one attempts. Compare mutated bytes/digests to an equally re-rendered
  baseline, not formatted original text. Preserve every semantic refusal,
  source owner and `CommonSourceComplete` gate. A failed positive must be
  repaired, never recast as evidence that mutations were rejected.
- Review the extension-only participation-serialization cleanup against the
  existing grouping and caller controls; do not copy media payload just to
  inspect impression extensions or relax any source/work bound. The current
  typed/public boundary does not yet establish equivalence: flattened
  `Imp.other` can shadow serialized `id`/`ext`, and a non-extension RawValue
  can fail conversion before grouping. Do not replace those inputs or move
  that error boundary silently. Retain the current conversion in this repair
  batch pending reviewed canonical-input semantics; no speedup is claimed.
- Keep the checked optional General plan's boxing improvement with the later
  live-owner change, before final macOS capture. Do not redo a compiler capture
  solely for that nit or infer its heap funding from the smaller inline slot.

The same spec now names physical target owners #72 (native), #73 (Fastly),
#74 (Cloudflare) and #75 (hosted Spin), and preserves their production-activation
gates. It also distinguishes the populated `test-support` compiler consumer,
records domain checks in refusal precedence, documents reserved module endpoint
fields, and corrects the bidder/module shared-sink descriptions. These doc
repairs do not close live controller, funding or post-egress acceptance.

At tests-first `c229f35e`, strict native and guest lint reported two diagnostics
for the same test-only integer-division expression. Use checked division with
the identical operands and retain all adjacent/excessive product assertions;
add no allowance and do not count this lint failure as URL assertion RED.

The secure hosted job `162219017579` on that checkpoint executed both URL
controls and failed at their intended endpoint-refusal assertions:
`1378 passed; 2 failed; 9 ignored`. Plain and percent-encoded dot segments each
returned `Ok(())` instead of `EndpointRejected(AuthorityMismatch)`. The fixing
batch passes raw and parsed URL views through the same private transaction
callback, refuses noncanonical spellings only for modules before destination
validation/body construction, and leaves bidder transport bytes unchanged.
The full hosted fixing matrix, not the lint repair or source inspection,
remains the acceptance evidence for these controls.

Next approved fixture seam, frozen 2026-12-29 before hosted execution: complete
the already-declared copied-core `fake_enrichment_recipient` and
`fake_analytics_recipient` routes without waiting for the separately missing
execution Context bound. Add two cases to the existing child roster:
`generated_recipient_factories_preserve_typed_settings_and_nonempty_wire_outputs`
and `generated_recipient_validation_and_forbidden_factories_remain_role_local`.
Retain all 46 prior names and update the exact census to 48, with its matching
filtered and zero-run controls; keep all 1/256/512 resource variants unchanged.
The tests use current public registration/settings/factory contracts so absent
recipient declarations reach assertion or typed-input RED, not missing-type
compiler failure. Pin immutable recipient/data-access declarations, selected
owned settings after authoring destruction, distinct exact endpoints, nonempty
wire payloads, sealed decode/status behavior, inactive validation and exact
role-local forbidden-construction sentinels with authorized positives.

Only after that actual hosted RED, install the two existing-spec declarations
in the same disposable source root and generate quote/syn-checked forwarders
to each canonical borrowed settings view and closed program factory. Preserve
the ordinary discovery exclusion, reference-only namespace probes, original
General membership and every existing assertion. This completes a generated
input route, not live admission, storage qualification or analytics egress.
No matcher-only record or the pre-existing parity fixture's Context value
becomes executable funding. Finish the preceding fixing-head matrix before
publishing this next tests-first checkpoint, so the source-proof positives
are not repeatedly cancelled by superseding pushes.

That complete `01678abd` matrix finished with 24 successful checks and one
failed source/compiler owner, not full GREEN. Its new unmutated semantic case
passed in both source executions, and the source/compiler test assertions
passed. The actual failure is the same strict `shadow_unrelated` diagnostic
at `work/caller/mod.rs:9764`, repeated by the development conformance lint:
the inner `outcomes` binding shadows the outer result array. Rename only that
inner binding to `case_outcomes`, preserving both attempts, semantic positives,
all mutant refusals and every completion assertion. Batch this lint-only
repair with the next recipient tests-first checkpoint; do not claim a prior
full GREEN or waive the final complete fixing-head matrix. The unrelated new
recipient-sentinel helper likewise uses a distinct local name before its first
hosted execution, without changing its exact payload oracle.

Recipient registration RED is confirmed at `10aa7d37`, settings job
`162269898827`, run `52454988935`. The same existing command reached both new
cases and each observed `(false, false)` instead of `(true, true)` for the two
linked role bindings. Every old child case passed:
`test result: FAILED. 46 passed; 2 failed; 0 ignored; 0 measured; 0 filtered
out; finished in 0.05s`. The parent reported `24 passed; 1 failed` in 380.79s.
These are actual registration assertions, not compiler/setup/lint failures.
Downstream rows stopped at that assertion and are not credited as RED.

The fixing batch copies each canonical fake manifest as structured TOML into
the existing isolated role root, changing only its child key. Independently
literal declaration assertions stay in the consumer. Generate each typed
forwarder with quote/syn, borrowing the child's concrete endpoint/flag into the
canonical fake view and delegating to its existing closed program factory,
semantic validator and endpoint resolver. General's exact membership and the
normal-source exclusion are unchanged. The two canonical test-only endpoint
signatures return the endpoint string's inner lifetime rather than requiring
the temporary view's borrow to last equally long; their bodies, production
resolver alias and every existing function-pointer assertion remain unchanged.

Source review additionally pins the generated `enabled` forwarding: for each
recipient, remove an independently asserted present endpoint, require the
active policy to report `endpoint/required`, then deactivate only that role
and require acceptance. These extra rows retain the same two case names and
48-case census and have no separate RED claim. Every original assertion,
resource variant and full hosted gate remains mandatory. No fixture is
installed as executable qualification and no production module is activated.

The first fixing head `2529e45f` exposed an actual compatibility error, not
functional GREEN. Native strict owner `162273925535` and the guest checks
rejected both existing resolver function-pointer tests with E0597: the changed
inner-lifetime signature forced their non-static literal borrows to static.
Restore the canonical resolver signatures exactly; do not alter those alias
types, local literals or assertions. The earlier signature-generalization
claim above is superseded by this executed evidence.

The generated owner adapter instead extracts the endpoint reference from its
temporary borrowed view and calls the one existing `ConfiguredEndpoint::new`
policy constructor, mapping the same fixed missing/invalid failure. This is
the established recipient compiler-fixture pattern, not another parser,
unchecked constructor, legacy callback or double-validation path. Canonical
factory programs and semantic validation remain delegated unchanged. Retain
all original function-pointer controls and require the full fixing matrix.

## Live-controller completion batch, 2026-12-29

The maintainer approved an explicit post-egress peak on the existing module
qualification record and an owned reservation against the existing auxiliary
ledger. No new pool, capacity limit or default reserve is authorized. Expected
and supplied peaks must match; absence refuses analytics activation. Borrowed
route work and owned post-egress work compete for the same atomic ledger.
Hold the existing auxiliary permit independently through the later operation.

The maintainer also approved constructing a finite native fixture ledger from
type sizes/alignment, fixed capacities/string lengths and version-pinned map/
vector rules, for independent review before use. It must cover the source clone,
selected settings/plan, prospective state, views and scratch overlap. Never fit
the bound to observations or reuse an identity-only matcher envelope.

- [x] Publish the combined hosted tests-first controls for retained execution
  demand, ordered General stages, role-aware shared transport, exact terminal
  rejection wire shape and owned auxiliary-ledger contention/cancellation.
  Refusing scaffolds may produce RED but must not report successful execution.
- [x] Confirm intended assertion failures in each controller owner before pushing
  its semantic fix; compiler/setup/lint failures do not establish RED. Continue
  implementation locally while those hosted controls run.
- [x] Join selected request-owned values, checked order, complete installed
  profile and actual receipt consumers before live invocation. Move General
  order rather than cloning authoring policy or retaining its owner.
- [x] Complete every General stage and enrichment dispatch using the existing
  bounded transport, then wire analytics only from successful host response
  completion under the accepted auxiliary owner and one finite host lifetime.
- [x] Review the finite fixture ledger and execute the live composed controls
  while retaining every original assertion. The exact hosted results follow.
- [ ] Complete the unchanged full hosted matrix and source-completion gate;
  component or composed-case GREEN does not replace either acceptance owner.

Baseline for this batch is `15bf18d8409205c1d9d33c00e7757e05c4e3e7a5`,
whose 25 hosted checks passed. That baseline validates preceding components,
not the new unexecuted batch or whole-feature completion.

Executed controller RED, 2026-12-29, at
`e9b4ffefcaa594bab1cc5982808ae1c1b2e9aad7`: secure job `162755535120`
ran `cargo test --locked -p auctioneer-provider -p auctioneer-exchange
-p auctioneer-core --all-targets` and reported
`test result: FAILED. 718 passed; 16 failed; 0 ignored; 0 measured;
0 filtered out; finished in 0.52s`. Fourteen failures cover analytics
ownership/delivery/completion; two cover empty activation in authoring and
portable execution. Existing same-owner identity and refusal controls passed.

The existing insecure-feature workspace lane, job `162755535506` in the
same run `52597737603`, continued through exchange and reported
`test result: FAILED. 479 passed; 34 failed; 0 ignored; 0 measured;
0 filtered out; finished in 2.99s`. Seventeen failures cover the RTD refusing
controller, fourteen cover terminal analytics/transport attribution, and two
cover response-only General's inappropriate request-timing requirement. The
remaining failure is an existing final-observer classification regression:
`InvalidAction` versus the required `CallbackFailed`; retain its assertion and
repair the callback classification. These are executed assertions, not the
earlier compiler/lint setup failures. They authorize the corresponding
controller fixes, not source-proof migration, full GREEN or qualification.

The same implementation batch joins the accepted selection/profile/receipts,
holds only selected request-owned settings, captures host answers once under
the original timing fences, and transfers analytics to its independently
owned auxiliary lifetime. Its new four-seam source controls still require
their own hosted RED and matcher/identity migration. The finite native
fixture ledger is a separate reviewed prerequisite; its identity-only test
rows remain ineligible for live invocation. No physical adapter certification
or complete-feature acceptance is claimed by publishing these changes.

Hosted source/identity checkpoint, 2026-12-29: at `979b8da1`, secure job
`162801982430` executes both plan-identity positive controls and refuses them
at their intended assertions: `test result: FAILED. 525 passed; 2 failed;
0 ignored; 0 measured; 0 filtered out; finished in 4.13s`. The two mismatch
controls pass. The fixing batch uses the same exact-plan comparison before
selected execution admission or request cloning, rather than relying only
on the later driver check.

Schema job `162801982230` executes all six new four-seam positive controls
against the refusing matcher. Each fails on its required actual-source
`Ok(())` assertion. Its complete source summary is `test result: FAILED.
1139 passed; 47 failed; 0 ignored; 0 measured; 6 filtered out; finished in
659.13s`, followed by `schema-source exit: 101`. The other failures remain
blocking frozen-receipt consumers; they are not waived or removed. The same
job executes all 350 compiler controls successfully. Development replay
retains its full population and the same source refusals. Matcher migration
must restore the complete report, including `CommonSourceComplete`, not only
make the six new controls pass.

Settings job `162801982523` executes the finite arithmetic/corpus checkpoint:
`test result: ok. 51 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;
finished in 0.09s`, then the parent `test result: ok. 25 passed; 0 failed;
0 ignored; 0 measured; 0 filtered out; finished in 587.32s`, and
`conformance-clippy exit: 0`. All original 48 child cases remain. These
three additions verify checked formulas and corpus refusal, not installed
qualification or composed controller execution.

The independent GNU and separately authorized compile-only macOS witnesses
are recorded in the existing
[layout evidence](../../testing/evidence/provider-policy-layout-20261219.md#live-owner-capture-2026-12-29).
Refresh only their five existing native owner-leaf assertions and remove the
temporary hosted capture. Keep every other term, target branch, equation,
limit and headroom requirement. The GNU owning-library capture additionally
provides `IpNetwork` size/alignment 18/1 for that native fixture; it is not
copied into another target's qualification. No local suite was executed.
The current fixing head still requires complete hosted GREEN and independent
review before whole-feature readiness.

The concrete receipt migration additionally binds the existing exchange
`plan.rs` and provider `general_plan.rs`: their Box/getter and checked stage
construction are required to establish that the admitted selection is the
plan later consumed. Keep all original 45 source members and the first 19
module seam members independently enumerated; add these two plan owners as
a separate exact roster. The complete join is 66 unique sources, not a
replacement for the old source/window checks. Mutated plan storage, order
and borrowed identity must refuse through the same recognizer.

Composed fixture RED is confirmed at `2c796fed15a42ea1ea0d2958d5fdc55ef960d69e`,
settings job `162832667704` in run `52620254694`. All four newly enumerated
cases reach `QualificationUnavailable` from the real binder's deliberately
missing record. The child reports `test result: FAILED. 51 passed; 4 failed;
0 ignored; 0 measured; 0 filtered out; finished in 0.08s`; the parent reports
`test result: FAILED. 24 passed; 1 failed; 0 ignored; 0 measured; 0 filtered
out; finished in 451.32s`. Every original child case passes. Supply the same
four computed catalog-owner records, exact contracts/envelope/domain and
separate post-egress peak through the existing binder; change no assertion
or bound. Allocation-free wire-fragment controls additionally pin the actual
analytics outcome/counts and zero elapsed time under the fixed fake clock,
with independently asserted bidder populations. They add no oracle DOM or
retained heap owner.

This checkpoint does not establish the enrichment mutable-body control's RED:
source compilation stopped at Syn 3's non-PartialEq Visibility and required
File frontmatter field. Repair those API uses while retaining its refusing
gate. The strict core/guest lanes also exposed eight lint errors previously
hidden behind the exchange errors. Use distinct local bindings, the exact
fully qualified method pointer and an ordinary async cleanup function; keep
the corresponding exact source recipes synchronized. These are setup repairs,
not passing source proof, runtime behavior changes or waived failures. Obtain
the new source assertion RED before its accepting matcher is published.

The fixing fixture at `3dd95f2a92e1d4708e975e990696d809228464fc` reaches real
execution. Settings job `162840867662`, run `52622612346`, reports
`test result: ok. 55 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;
finished in 0.31s` and parent `test result: ok. 25 passed; 0 failed; 0 ignored;
0 measured; 0 filtered out; finished in 602.88s`. All four composed cases
pass, including both General orders, receiver-local writes, enrichment and
successful/cancelled/error/contended post-egress analytics. Later parent
Clippy reports `conformance-clippy exit: 101`: explicit little-endian digest
framing and the large identity-emission function require setup-only repairs.
Keep all passing case assertions and the existing lint policy. This job is
not recorded as full GREEN. The separate absolute-path lint likewise requires
a normal imported type, with its exact source binding checked rather than a
lint allowance. The enrichment accepting matcher is prepared locally after
advisory inspection; publication still waits for its own direct source RED.

Direct enrichment source-body RED is confirmed, 2026-12-29, at
`3dd95f2a92e1d4708e975e990696d809228464fc`, schema job `162840867764`.
`module_request_commits_preserve_whole_request_capacity_before_visibility`
fails at the required actual-source positive: left
`Err(SourceShape(ExchangeEnrichmentExecution))`, right `Ok(())`.
The ordinary source execution reports 1146 passed, 40 failed, 6 filtered,
1021.64s; compiler controls report 350 passed in 199.64s; development source
execution reports 295 passed, 38 failed in 113.87s. This is the direct
assertion RED prerequisite for the enrichment body recognizer, not a passing
source proof or full matrix. Preserve every source control/refusal and the
unchanged `CommonSourceComplete` requirement.

At fixing head `eb9b1365`, schema job `162867287345` executes every new
module-seam control successfully. The full source summary is `1164 passed;
22 failed; 6 filtered` in 909.75s; all 350 compiler controls pass in 142.39s,
and strict conformance Clippy exits 0. Development replay reports `311 passed;
22 failed` in 200.84s. The remaining canonical refusal is
`Context(SourceShape(ExchangeRun))`: the old scrub recipe still inlines
decisions that production now obtains from `receiver_scrub_decisions`.
Match the call and the complete helper body, preserve original source anchors,
and explicitly add the four already-checked admission/construction anchors.
Do not replace the final completion assertion with an incomplete result.

The same head repeats all 55 child and 25 parent case successes (0.16s and
409.68s respectively); its parent Clippy exposes a remaining identifier-shadow
lint, not a behavioral failure. The next batch preserves these cases and
predeclares ten additional same-program protected-fact/TCF/SF1/host-permission
compositions, bringing the literal child census to 65. Their finite native
authority/input/transport ownership extension requires advisory review before
its qualification record is installed. Existing feature lanes, resource
oracles, limits and physical-certification ownership remain unchanged.

The finite 65-case ledger received advisory source closure on 2026-12-29,
before its real record was installed. It retains the original 55-case ledger
and adds only the closed one-banner `fake_wire_base` corpus, exact full/SF1-off
consent strings, vendor-8/CMP authorities and fixed host-permission rows. The
complete auction increment pays five maximum-length consent strings, both
capture backings, the existing worst warning population at the longer bidder
name, its integer-only selected settings map and any positive ready-future
size difference. Setup cumulatively charges six encoder histories, three config
constructions, three setup parses, one production parse and the GDPR oracle
parse, plus retained authorities, their constructors and the concrete transport.
Finished denied observations are dropped before the next simulation.

Authority accounting uses the existing native layout, alignment, Vec/B-tree/
String/Arc and cold-parser rules. The locked `lru 0.19.1` checksum and source
were independently checked: capacity four selects eight hashbrown buckets,
two sentinel boxes and one inserted entry; every actual entry field is charged.
Zero-sized unit payloads add no value array, while all eleven B-tree key slots
and node headers remain charged; generic layout validation is not relaxed.
This is one finite constructor bound, not a new general library coefficient.
No consent, request or authority enters post-egress analytics. Its existing
complete post row changes only by a nonnegative concrete-future excess.
This fixture review supplies no physical certificate, timing adequacy claim or
whole-PR approval; all 65 cases and final hosted gates still require execution.

At `ffcfeacc`, settings job `162897452825` executes the complete literal
65-case corpus: `55 passed; 10 failed` in 0.26s; the parent reports
`24 passed; 1 failed` in 342.65s. Every original case still passes. These
failures expose fixture assumptions, not permission to weaken assertions:
the completed response must be dropped before checking release of its retained
auction funding, and normalization removes the inherited TEST-NET address
before General can read it. The new corpus reuses that longer String backing
for the existing normalization-positive public-IP control; the old 55 inputs,
storage formulas and workload limits remain unchanged. Preserve every zero,
precision, dispatch, sentinel and log assertion.

Publish those fixture corrections with the semicolon-scope lint repair, then
require the fixed operator-warning assertions to execute on GitHub before
publishing their runtime implementation. The cleanup failure previously masked
those checks and is not credited as their RED. Runtime/source-recipe work may
continue locally meanwhile. No local test, Clippy or proof execution is used.

Warning RED is confirmed at `c55bc2c8`, settings job `162906995495`:
`63 passed; 2 failed` in 0.57s, with parent `24 passed; 1 failed` in
547.18s. Both `module_host_fetch_controls_same_programs` and
`general_host_mixed_denied_missing_prefers_unavailable` now reach their
operator-log assertions and observe 0 instead of the required 1. The prior
cleanup and public-IP controls pass, including the General precision and
analytics ID/SF1 cases. Earlier masked assertions are not counted as RED.

Publish the reviewed static-warning fix after this evidence: collect every
host answer and pass the final window sample first; any missing General
answer emits exactly one unavailable category and suppresses denial messages;
otherwise emit one denied category per distinct denied General owner. Add no
names or protected text, wire warnings, host queries, allocations or new owner.
Remove the obsolete generic capture-error warning so original expiry does not
become a host-capability diagnostic. Keep failure flags and source recipes
identical in behavior apart from the specified operator messages. The complete
65-case and full current-head hosted matrix remain mandatory.

### Closeout coverage reconciliation, 2026-12-29

The installed warning repair at `0f9e6904` has executed composed GREEN in
settings job `162914011297`, run `52644391888`:

```text
cargo test --locked -p auctioneer-provider --test generated_settings -- --test-threads=1
test result: ok. 65 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.36s
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 395.71s
conformance-clippy exit: 0
```

The same head passes all four application-artifact owners and 24 of 25
checks overall. Its remaining schema job is a real failure: ordinary source
1182 passed/4 failed in 1097.48s, development 329 passed/4 failed in 345.74s;
all 350 compiler controls pass in 151.43s and both strict conformance lint
passes exit zero. Preserve that failure. The repairs retain the original
37-function and 32-source subsets while independently adding the four module
helpers and 21 already-bound seam/plan sources (41 and 53 respectively).
The original `entry` call remains required in its extracted bookkeeping
owner, with an independently required call from `run_auction`.

The 65-case result closes the protected-fact, TCF/SF1, recipient-construction
and host-answer composition items marked above, together with their existing
inline privacy/view matrices. The one-entry canonical writer control plus
the two-name live output rejects a constant-output writer. The existing
driver/mask controls separately retain original indices, attributed drops and
non-resurrection. Add explicit live non-dispatch/drop-warning assertions and
the direct public-plan negative to those same cases rather than duplicating
the planned labels.

The final coverage batch retains all 65 names and every original input row.
It adds sequential subcases to the existing receiver and completion cases:
reader plus non-writing receiver-stage writer, original-receiver rejection
with a surviving alias, committed enrichment on both receiver wire bodies,
and delayed construction with invoked versus host-skipped enrichment.
The finite mixed-stage row must check `P + G >= 2R` using the same fresh native
leaves before binding; overflow or insufficient applicability refuses with
no larger charge. It admits only its exact General-only literal. The timing
row prices its additional registry, exact key copies and actual decorator
pointees in the existing setup owner, sharing the original clock and ledger.
Each advance stays within the installed synchronous bound and both together
stay before the original deadline. Analytics lifetime remains unchanged.
Advisory finite-ledger review found no missing owner under these conditions;
it does not qualify a physical adapter.

Publish the new original-receiver fake's refusing parser/callback and exact
inline expectations first. Require their actual hosted assertion RED before
implementing that closed fixture mode. Likewise keep the final dispatch fence's
existing Internal outcome until the delayed-construction control reaches the
specified spent-budget no-bid assertion on GitHub. Then repair that outcome
and its exact source recipe in the same PR. Do not accept a compilation or
qualification/setup failure as that semantic RED. Final current-head GREEN,
independent whole-diff review and original-thread acceptance remain open.

The closeout checkpoint `cb2d1167702202f92ed06acf50e8912967b79653`
now has actual hosted behavioral RED. Secure job `162935962340` reports
`test result: FAILED. 1396 passed; 4 failed; 9 ignored; 0 measured;
0 filtered out; finished in 2.84s`: all three original-index callback
controls observe `Err(UnsupportedStage)` instead of `Ok(RejectReceiver)`,
and the settings positive observes the exact `invalid_fake_program` refusal.
The unchanged adjacent-invalid controls pass.

Settings job `162935962115` reports child `63 passed; 2 failed` in 0.38s,
then parent `24 passed; 1 failed` in 353.26s. The mixed receiver subcase
reaches the expected refusing parser. The construction pair first completes
all non-invoked positive oracles, then invoked enrichment reaches a redacted
`AuctionFailure { category: "engine", .. }` at the required successful-run
assertion. The log does not disclose the inner error string. Bounded source
review ties this paired failure to the published final-stamp Internal mapping:
the same canonical delegates and ordinary invoked-enrichment row pass, while
two advances total 92 ms, remain before the original deadline, and exceed
the unchanged 29-ms construction allowance. This is execution failure, not
compiler, setup or qualification RED.

The fixing batch compares the original receiver index, accepts only the
closed fixture spelling, and converts final-stamp refusal through the existing
spent-budget no-bid builder at the same last pre-dispatch fence. Calls and
slots drop before response construction; the existing terminal privacy,
analytics and completion owner is retained. The exact source recipe and
its removal control are migrated, with an additional refusal of the old
Internal branch. No runtime limit, reservation, assertion or target changes.
Full current-head hosted GREEN remains required after publication.

Fixing-head verification at `21417152`, run `52652718821`, closes the live
and source acceptance items marked above. Settings job `162941776518` reports
all 65 child cases passed in 0.43s, all 25 parent cases passed in 485.13s,
and `conformance-clippy exit: 0`. Secure job `162941776406` reports core
734 passed in 0.82s, exchange 528 passed in 4.91s, and provider 1400 passed
in 5.39s with the same nine environmental ignores. All formerly refusing
original-receiver controls and the inactive configuration reference pass.

Source job `162941776409` executes all 1186 ordinary source cases in
1570.29s with zero failures and the same six separately owned filters;
all 350 compiler controls pass in 198.84s. The four application-artifact
owners pass on this head, retaining final `CommonSourceComplete` in both
feature lanes. The job still fails strict Clippy on `fenced` versus `fences`
in the test-only dispatch-refusal helper. Rename those bindings distinctly;
change no assertion, parser, recipe, lint policy or production behavior.
The unchanged full matrix must rerun on that cleanup head before final
readiness. Independent whole-diff review, original-thread acceptance,
remote issue reconciliation and merge remain external gates, not checked
off by the executed runtime/source cases. Historical documentation-phase
steps in Tasks 1–4 are not additional unfinished controller code.

### Review repair, 2027-01-01

Retain the existing suite, fixture domains, workload and resource limits.
This batch addresses the carried README finding and the eight findings from
the review of `31749a33`:

- Read accepted General host answers before processed input/cutoff guards;
  known denial continues, while original expiry still wins. If no host answer
  can be obtained inside the protected window, retain case (b)'s no-bid.
- Emit fixed WARN engine-failure diagnostics at all five stages, preserving
  missing/slow-host diagnostic ownership and silence after original expiry.
  Log a callback's work overrun and compiled key before a cutoff refusal.
- Skip the construction-allowance fence for an empty dispatch batch without
  hiding an existing `WindowUnavailable` result or original expiry.
- Invoke raw-response hooks only after a successful `make_bids` result,
  including an accepted empty response; keep unreached/error-only receivers out.
- Expose zero taxonomy and empty deal IDs as absent only in module views.
- Pin the four requested existing log lines with exact-output controls and
  add live stage-specific engine-log assertions.
- Restore canonical dependency ordering only; retain the complete parsed lock
  graph, versions, sources and checksums. No local Cargo rewrite is claimed.
- Repair the README table/log migration and the four stale descriptions.

Tests-first `e0ab6acb` reached semantic RED in hosted secure job
`164855395957`: `test result: FAILED. 583 passed; 3 failed; 0 ignored; 0
measured; 0 filtered out; finished in 4.98s`, exit 101. The failures observe
the denied-owner capacity refusal, missing overrun log and `Some(0)` taxonomy.
Tests-first `906b6870` adds the live response/empty-batch and exact-log controls.
Require its hosted result before publishing the fixing batch. Current-head
full hosted GREEN and independent re-review remain required; no thread is
resolved or approval inferred from these checkpoints.

### Source-lint and integer-union review repair, 2027-01-02

The hosted run at `7613bc7c` executes all 1,190 ordinary source cases and
337 development cases successfully, but both explicit conformance lint
owners fail because `module_seam_bindings` is 102 lines against the unchanged
100-line policy. Move the existing GeneralStage import check into
`module_request_imports`, which the seam still requires; remove no binding,
deletion control, target selection or assertion. This is a test-helper
ownership correction, not a source-proof or lint-policy exemption.

For `general/blocking.rs::union_codes`, replace repeated scans of growing
publisher output with the same proposal-index algorithm as `union_strings`.
Keep validation/refusal order, publisher duplicates, original append order
and sticky atomic discard. Synchronize the exact code-union source recipe.
Extend the existing original-roster handoff control with a semantically
equivalent linear membership lookup: changed source/digests must still
refuse the mandatory source gate, independently of output equality.

The transient requested-storage term is `V((usize,bool),p)` for the entire
proposal before deduplication, plus its existing frame/header/sort owner and
overlap with the staged request and output growth. Actual ABI layout and
the same exact-reserve rule apply; do not introduce a fitted byte allowance.
The closed native corpus's integer p remains zero and its existing
`blocking_index` string charges stay unchanged. Any host admitting a nonzero
integer proposal must qualify that additional transient under the same
complete Context owner; these unit controls do not qualify a new domain.

Add a functional control for each of banner/video/audio with 50,000 existing
copies of vendor code 500 and a reverse-ordered 1,000-code proposal including
duplicates and an already-present value. Check input/proposal/result against
the existing 65,536-node and 262,144-byte test envelope, exact whole-request
output and unchanged caller input. Retain all small malformed/empty/code-set,
proposal-capacity and atomic-discard controls. Do not add elapsed-time limits,
dependencies, jobs, test targets, reservations or workload changes. Hosted
GREEN and independent review remain required for the complete revised head.

### Seven-finding review repair, 2027-01-02

The prior complete GREEN is `de40383b`; it is not current-head acceptance.
Keep the same spec, plan, workloads, limits and full hosted matrix. Address the
seven open review threads together, without local Cargo execution:

- [x] Publish tests-first `1479ff63` for response-only permission beside denied
  request owners, response engine diagnostics after original expiry, and repeated
  receiver warning delivery. Hosted secure owner at run `53266113493`, job
  `164955855110`, reaches the intended three failures: `588 passed; 3 failed`,
  exit 101. This is behavioral RED, not a setup failure.
- [x] Publish tests-first `5a1b14d6` for a rejected receiver beside a slow receiver
  and two early-analytics handoffs. Settings owner at run `53267255360`, job
  `164959551338`, reaches `a rejected receiver is not its sibling's timeout`,
  child `65 passed; 1 failed`, parent `26 passed; 1 failed`, exit 101. The two
  later analytics rows have not run on that RED checkpoint.
- [x] Implement request-stage grant selection independently of response-only
  grants; preserve original auction expiry and the unqueried-host refusal.
- [x] Keep response-stage engine diagnostics after expiry and deduplicate engine
  diagnostics by stage and owner diagnostics by reason/stage/compiled owner
  within each auction. Retain all per-receiver wire warnings and immediate
  work-overrun diagnostics. Use inline words in the existing driver/disclosure
  entries and actual layout witnesses, not a growing cache or fitted reserve.
- [x] On the final construction fence only, use typed original receiver indices
  and `PreDispatchDrop` records to exclude policy-rejected receivers from
  synthetic timeout errors/status 101. Do not change genuine expiry exits.
- [x] Retain the two new live rows: General reads IDs and rejects, or reaches
  post-construction original expiry; both have an allowed analytics recipient
  and an ID-denied recipient whose factory must not run. Require one allowed
  dispatch only after successful completion and release of auction funding,
  the correct outcome, and exact owned auxiliary-reservation release.
  Compose the fixture's existing complete storage formulas for the actual two
  analytics populations; this changes no production reserve or qualified
  physical adapter domain.
- [x] Extend existing source controls to all five early terminal handoffs plus
  normal completion, and reject missing read unions, removed policy filtering
  and diagnostic-state drift. Preserve all previous roster/refusal controls.
- [x] Hoist scoped-bid receiver resolution out of the bid loop. Extend the
  existing formatting step to the three other discovered provider roots;
  add no job or test target.
- [ ] Execute the complete fixing-head hosted matrix, including the two new
  early analytics rows and ordinary/development source/lint owners. Record
  actual output and any failures; no earlier GREEN substitutes for this head.
- [ ] Publish result-backed dispositions in each original thread and obtain
  current-head independent re-review. Leave thread resolution to REVIEWER.

No approval, resolved thread, physical qualification or merge is inferred from
these implementation checkboxes. The final CI and review gates remain open.

The first fixing head `61b71b1c` exposes strict-lint errors for diagnostic-bit
arithmetic, prefix slicing and a shadowed index, plus a source-check compile
error because this workspace enables syn's mutable visitor but not its immutable
visitor. Use disjoint bit fields, iterator `take`, a distinct position name and
the existing mutable visitor over an owned syntax-tree clone. Keep source
recipes synchronized. Add no feature, lint allowance or fallback recognizer.
The follow-up hosted strict lint at `41255b6f` requires an explicit integer
suffix on the bit-position shift; supply that type in both implementation and
recipe. The mask, assertions and resource sizes are unchanged.
Static comparison also requires the processed-stage recipe to retain the actual
block-bodied stage-selection closure, rather than an expression-bodied variant;
keep the exact recognizer and its refusal assertions unchanged.

At `8bdee781`, discovery's functional owners pass, but its explicit conformance
Clippy finds ten visitor-helper diagnostics: qualified paths, trait parameter
names and unchecked mutation/traversal increments. Reuse the file's existing
`visit_mut`/`VisitMut` imports and method syntax, retain the trait's `i` parameter,
and use checked increments with test-only failure messages. Keep all six
terminal-removal controls and exact `(6, 1)` assertions. The live-controller
owner passes 66 child and 27 harness tests, plus strict settings Clippy, at this
head; that is not full-matrix acceptance of the next lint-repair head.
