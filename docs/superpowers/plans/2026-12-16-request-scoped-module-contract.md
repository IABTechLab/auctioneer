# Request-scoped Module Contract Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Deliver #43's reviewed lifecycle contract into the roadmap and existing GitHub backlog, preserving a parallel path to 50 executable bidders on standalone and Trusted Server/Fastly.

**Architecture:** Keep the existing bidder interface and give enrichment and analytics common lifecycle rules with distinct typed role boundaries. This delivery adopts the reviewed contract and updates existing scope records; executable module integration remains #69, with its own reviewed implementation design and plan. GitHub owns delivery status and dependencies.

**Tech Stack:** Markdown, Git and the existing authenticated GitHub tools; Python standard library for bounded offline documentation checks. No Rust, SDK, dependency, generator, schema, test, CI or provider changes.

---

## Approved input and phase gates

Use the [design](../specs/2026-12-16-request-scoped-module-contract-design.md)
as the single lifecycle specification. The user approved the written design
at planning commit `609c3dec5597b4334bd3c6392ef37b04fd8bbef5` by asking to
continue. That approval permits writing this plan; it is not planning-PR
approval, a merge instruction or runtime implementation authorization.

This plan covers [#43](https://github.com/IABTechLab/auctioneer/issues/43),
under [#22](https://github.com/IABTechLab/auctioneer/issues/22). Its implementable
outcome is a published contract with consistent roadmap and issue scope.
The Rust work in #69, real analytics in #86 and selected RTD connectors are
separate sub-projects. Do not turn the contract plan into their implementation
or claim those capabilities are available.

Host start, completed-result retention and cancellation are requirements of
the downstream implementation, not extra prerequisites for reviewing/merging
this planning PR or adopting the contract. #69 delivers the shared behavior,
#85 verifies composed execution, and #266 covers the selected Fastly host
binding. Those implementations may follow the documentation merge; their
normal acceptance must pass before enabling the new modules. Do not invent a
separate approval checkpoint, capability registry or blanket bidder blocker.

First submit the spec and this plan together as a non-draft planning PR with
`PRfection phase: plan` and `Refs #43`. Complete the advisory document-review
loop, applicable documentation checks and PRfection review/approval gates.
After the user authorizes its merge and the approved planning PR is merged
into the actual default branch, keep #43 open and create a separate Creator
implementation worktree from updated `origin/main`. Execute the tasks below
there, using the canonical `prf_run` ownership wrapper and the required
@superpowers:executing-plans skill unless the user chooses the other header
workflow. Never execute these tasks in the user's checkout or another cycle's
worktree. The implementation PR uses `Closes #43`.

The planning PR changes only the two dated documents. The implementation PR
changes only the roadmap; approved issue-scope updates are separate GitHub
writes before its merge. Preserve historical evidence, other worktrees and all
existing project fields. No new issue, issue type, project status, priority,
size, estimate, milestone, assignment or native dependency change is planned.

## File and remote ownership

| Path or existing record | Action and responsibility |
| --- | --- |
| `docs/superpowers/specs/2026-12-16-request-scoped-module-contract-design.md` | Reviewed input; retain its design and historical proposal status. A roadmap link records adoption without rewriting the review record. |
| `docs/superpowers/plans/2026-12-16-request-scoped-module-contract.md` | This delivery plan and its future expected results. |
| `docs/roadmap.md` | Only implementation file: link the contract, describe the 50-bidder target and preserve current sequencing and qualification gates. |
| GitHub #43, #69 and #85 under #22 | Preserve lifecycle specification, runtime wiring and composed acceptance ownership respectively. |
| GitHub #266, coordinated with #69/#85 | Carry the selected Fastly host's nonblocking start, completed-result cutoff retention and funded cleanup controls as implementation acceptance, not a planning-merge prerequisite. |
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

- [ ] **Step 1: Read the exact merged planning commit and current roadmap.**
  Confirm the implementation base includes the reviewed spec and plan. Read
  `AGENTS.md`, `CONTRIBUTING.md`, `.github/PROJECT.md` and the linked resource,
  configuration and host-boundary specifications. If the reviewed contract
  has changed materially, return to planning review before editing.
- [ ] **Step 2: Add the contract link to the Hooks and Modules capability.**
  Retain the existing scope and stable-stage dependency; append a link to
  `superpowers/specs/2026-12-16-request-scoped-module-contract-design.md`.
  Add `### Request-scoped module contract` inside section 5, using the
  following text:

```markdown
The reviewed [module lifecycle contract](superpowers/specs/2026-12-16-request-scoped-module-contract-design.md)
defines shared discovery, privacy, resources and cancellation for bidders,
enrichment and analytics, with ordered activation and typed access for
the two new stages. The existing `Bidder` interface remains in place.
The initial enrichment and
analytics stages run within the original funded request lifetime;
later OpenRTB event requests have separate host-owned lifetimes.

[#43](https://github.com/IABTechLab/auctioneer/issues/43) owns the contract,
[#69](https://github.com/IABTechLab/auctioneer/issues/69) owns executable
integration and [#85](https://github.com/IABTechLab/auctioneer/issues/85)
owns composed representative acceptance. Each implementation supplies its
own tests and qualification. Analytics integration and `reportAnalytics`
acceptance remain [#86](https://github.com/IABTechLab/auctioneer/issues/86)
and [#98](https://github.com/IABTechLab/auctioneer/issues/98); approved
enrichment mappings remain with the relevant first-party-data owners.
These planned stages are not a claim of shipped runtime support.
Host start, retention of completed bids while analytics is pending, and
cancellation are implementation acceptance requirements under #69/#85 and
the selected Fastly host work [#266](https://github.com/IABTechLab/auctioneer/issues/266).
They need not be implemented before adopting this contract; they must pass
before the new modules are enabled. No separate planning gate is introduced.
```
- [ ] **Step 3: Review the existing isolation requirements beside the addition.**
  Preserve portable shared policy, host-owned services, the single validated
  operator configuration path, privacy-before-work, qualified funding,
  original deadlines, bounded failures and target-specific evidence. Do not
  duplicate the full specification or change historical capability records.
- [ ] **Step 4: Check the draft.** Run the offline documentation command in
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
- [ ] **Step 2: Insert the following subsection.**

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

[#11](https://github.com/IABTechLab/auctioneer/issues/11) owns the aggregate
goal and cumulative accepted roster. [#113](https://github.com/IABTechLab/auctioneer/issues/113)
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
- [ ] **Step 3: Update the roadmap's `Updated:` date to the actual edit date.**
  Retain its scope/status sentence and the existing numbered priorities;
  GitHub remains the source of active priority, status and blockers. Do not
  select bidder names, vendors or new project-field values in this change.
- [ ] **Step 4: Inspect the full diff.** Confirm only the contract reference,
  two future-scope subsections and update date changed. Run Task 3 checks,
  then commit `docs/roadmap.md` with `Adopt the module contract and 50-bidder goal`.
  Use `prf_run` for staging, checks and commit; no generated footer or trailer.

## Task 3: Validate and review the documentation delivery

**Check:** `docs/roadmap.md` and the two dated documents above.

- [ ] **Step 1: Check the complete implementation diff against its actual base.**
  Run `git diff --name-only origin/main...HEAD`, `git diff --check origin/main HEAD`
  and `git status --short`. Expected: only `docs/roadmap.md` in the committed
  implementation diff, no whitespace output and a clean worktree. Before
  committing, use `git diff --check` and inspect staged/unstaged changes as
  well; the committed-diff command alone does not validate pending edits.
- [ ] **Step 2: Run this complete bounded offline check through `prf_run`.**
  It reads the three documents, ignores fenced examples, checks local files
  and explicit heading fragments, and reports what it actually checked.

```sh
python3 - <<'PY'
from pathlib import Path
import re
from urllib.parse import unquote, urlsplit

paths = [
    Path('docs/roadmap.md'),
    Path('docs/superpowers/specs/2026-12-16-request-scoped-module-contract-design.md'),
    Path('docs/superpowers/plans/2026-12-16-request-scoped-module-contract.md'),
]
local_count = 0
anchor_count = 0
for path in paths:
    text = path.read_text()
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
PY
```

  Expected: exit 0 and one `PASS:` result with actual counts. This is an
  offline document check; it does not validate external URLs, Rust APIs,
  provider execution or resource fit. Inspect the rendered diff's tables,
  lists and blockquoted replacement prose manually as well.
- [ ] **Step 3: Record evidence for the actual committed head.** Save the head
  SHA, exact commands, exits and actual result lines in the implementation PR.
  Product/Cargo/Docker/provider suites are **not applicable (docs-only)**.
  Do not run future #69 tests or copy the implementation's acceptance matrix
  into a new CI job. Existing GitHub-required checks remain unchanged; inspect
  their actual results separately and wait for merge requirements to pass.
- [ ] **Step 4: Submit and verify the implementation handoff.** Open the PR
  against the actual default branch as non-draft with `PRfection phase:
  implementation`, `Closes #43`, and links to the approved planning PR/commit,
  spec and plan. Read back OPEN, non-draft, base and exact head. Request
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
  Use heading `## Request-scoped module contract alignment` for #43/#69/#85/
  #86/#98/#266, and `## 50-bidder milestone alignment` for #11/#113. Include a
  commit-pinned link to the merged planning spec and the reviewed implementation
  head's roadmap in each addendum. Include the implementation PR link so its
  pending adoption is explicit. Use these exact scope additions:

  | Issue | Addendum text |
  | --- | --- |
  | #43 | The reviewed contract specifies ordered compiled roles, single-policy typed activation, privacy before data construction/I/O, qualified shared funding, original deadlines and request-scoped cancellation/drop. Runtime execution remains #69; representative composed acceptance remains #85. |
  | #69 | Implement the reviewed enrichment-before-projection and analytics-after-outcome stages with distinct typed role interfaces while preserving Bidder. Use existing host services/capacity and per-request ownership; gate activities before input/payload/secret work. Provide nonblocking request-owned stage execution and seal the funded result before awaiting analytics. Prove completed bids remain collectable when analytics is pending at the original cutoff, without another network wait or repeat auction execution, with exact-once module cleanup and retained result funding through final egress. Ship unit, failure, privacy, resource and generated hostile-input controls here. These are implementation acceptance, not prerequisites for adopting #43. No post-response work or unqualified real enrichment field mapping. |
  | #85 | Exercise permitted and denied ordered enrichment/analytics, two independent hosts and policy updates, partial/invalid patches, optional failures, exact deadlines, cancellation/drop and capacity release on the actual applicable standalone/embedded paths. Prove unrelated host work progresses during suspended module I/O, completed bids survive pending analytics at the outer cutoff without another network wait, and funding releases exactly once at the appropriate module/result terminal boundaries. Record repeatable baseline, all-disabled, authorized/denied enrichment and analytics normal-response latency measurements. Use capable test fakes, independent oracles and nonzero dispatch controls. This acceptance supplements #69's own controls and does not block #43's documentation delivery. |
  | #86 | Select and review real analytics integrations within the request-scoped best-effort delivery contract. The initial view contains only approved bounded outcome categories/counts/duration; broader data, guaranteed delivery or a separate lifetime requires additional reviewed scope. Preserve privacy and resource qualification before activation. |
  | #98 | Prove reportAnalytics and all applicable privacy gates before protected input/payload construction, credential lookup and dispatch. Include positive delivery and denial/failure/cancellation/recovery controls without altering valid auction results or retaining post-response work. |
  | #266 | Extend the existing shared start/collect/abandon contract to request-owned enrichment without blocking unrelated host work. Reconcile the earlier launch-at-start wording explicitly; do not assume an existing snapshot/finalize API or add a second execution path. Include completed bids plus suspended analytics in the original-cutoff control: preserve the same collectable result without another network wait, retain its funding through final egress, and release module/result owners exactly once. Coordinate common behavior with #69 and composed acceptance with #85; this remains runtime work, not a new prerequisite for merging/adopting #43. Preserve existing shared-capacity, timer, host-copy funding and qualification requirements. |
  | #11 | Own the total goal of 50 canonical executable bidders accepted on both standalone and Trusted Server/Fastly, including qualifying existing implementations. Normalize the current selected flows; ttd adds no credit beyond thetradedesk, and canonical aps may count once under the same provenance/acceptance gates. Record aliases, metadata and native-only coverage separately. Later smaller waves need their own reviewed manifests and separately authorized delivery children under this epic; none is created by this contract adoption. Preserve pilot, both-path, rollout and common four-adapter publication gates; residual #25/#118-#121 work and priorities remain unchanged. Existing-contract bidders can progress alongside modules. |
  | #113 | Freeze only the finite initial post-pilot wave, not the full roster needed to reach 50. Record its exact sources/branches, prerequisites and independent canonical baseline/counting evidence. Keep #115/#116/#117's all-frozen-family gates scoped to this initial wave and preserve #108 and applicable #91/#88 gates. #11 owns the aggregate target and later separately reviewed waves. Do not invent a vendor roster, count aliases/metadata as implementations or infer the remaining count from the historical 14 flows. |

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
  Once reconciliation readbacks and all current-head review/check/user gates
  hold, merge the implementation PR and read back its merge SHA and target.
  Post a `CREATOR: ` comment on #43 naming that SHA, reviewed contract and
  downstream owners. If automatic closure occurred, verify and record it
  without reopening. Otherwise close #43 and verify CLOSED/completed. Do not
  close #22, #69, #85, #86, #98, #266, #11 or #113. Report partial remote failures
  with the exact affected issue and next action; never merge while required
  reconciliation is incomplete.

## Completion and next work

The #43 cycle is complete only after the reviewed contract and roadmap changes
are merged into the actual default branch, approved issue amendments are read
back, and #43 closure is verified. Report local documentation evidence and
hosted checks separately. Clean up only this merged cycle's owned worktrees,
branches and temporary files under the Creator ownership checks; retain
anything unmerged, shared, unowned or needed by another cycle.

Next work remains in GitHub: #69 needs its own concrete Rust/API/funding plan;
#85 and #266 verify/implement the composed and selected-host lifecycle
requirements without holding up this documentation cycle;
#86 selects real analytics integrations; an RTD connector needs a reviewed
concrete use case before a new child is created. #113 owns the finite
initial post-pilot wave only; #11 owns the total and subsequent separately
reviewed manifests. No runtime module, selected provider or bidder
count is delivered by this documentation cycle.
