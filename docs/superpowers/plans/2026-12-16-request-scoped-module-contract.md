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
| GitHub #86 and #98 under #23 | Preserve analytics integration and privacy acceptance ownership; do not absorb operational metrics #44/#70. |
| GitHub #11 and #113 | Record the goal and reviewed roster/counting/acceptance rule for both delivery paths. |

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
defines shared discovery, ordered activation, typed access, privacy,
resources and cancellation for bidders, enrichment and analytics. The
existing `Bidder` interface remains in place. The initial enrichment and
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
  #11, #108, #113, #115, #116, #117, #91 and #88, including their native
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

[#11](https://github.com/IABTechLab/auctioneer/issues/11) owns expansion;
[#113](https://github.com/IABTechLab/auctioneer/issues/113) freezes the
demand-reviewed roster and smaller waves with exact source identities,
branches, prerequisites and acceptance evidence. Preserve the selected
[#108](https://github.com/IABTechLab/auctioneer/issues/108) pilot gate and
the #115 implementation → #116 both-path acceptance → #117 rollout chain,
including #116's #91 embedded-equivalence prerequisite.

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

**Remote records:** #43, #69, #85, #86, #98, #11 and #113.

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
  #86/#98, and `## 50-bidder milestone alignment` for #11/#113. Include a
  commit-pinned link to the merged planning spec and the reviewed implementation
  head's roadmap in each addendum. Include the implementation PR link so its
  pending adoption is explicit. Use these exact scope additions:

  | Issue | Addendum text |
  | --- | --- |
  | #43 | The reviewed contract specifies ordered compiled roles, single-policy typed activation, privacy before data construction/I/O, qualified shared funding, original deadlines and request-scoped cancellation/drop. Runtime execution remains #69; representative composed acceptance remains #85. |
  | #69 | Implement the reviewed enrichment-before-projection and analytics-after-outcome stages with distinct typed role interfaces while preserving Bidder. Use existing host services/capacity and per-request ownership; gate activities before input/payload/secret work. Ship the contract's unit, failure, privacy and resource controls here. No post-response work or unqualified real enrichment field mapping. |
  | #85 | Exercise permitted and denied ordered enrichment/analytics, two independent hosts and policy updates, partial/invalid patches, optional failures, exact deadlines, cancellation/drop and capacity release on the actual applicable standalone/embedded paths. Use capable test fakes and nonzero dispatch controls. This acceptance supplements #69's own controls. |
  | #86 | Select and review real analytics integrations within the request-scoped best-effort delivery contract. The initial view contains only approved bounded outcome categories/counts/duration; broader data, guaranteed delivery or a separate lifetime requires additional reviewed scope. Preserve privacy and resource qualification before activation. |
  | #98 | Prove reportAnalytics and all applicable privacy gates before protected input/payload construction, credential lookup and dispatch. Include positive delivery and denial/failure/cancellation/recovery controls without altering valid auction results or retaining post-response work. |
  | #11 | Target 50 canonical executable bidders accepted on both standalone and Trusted Server/Fastly through demand-reviewed smaller waves. Record aliases, metadata imports and native-only coverage separately; preserve pilot, both-path acceptance, rollout and common four-adapter publication gates. Existing-contract bidders can progress alongside module work. |
  | #113 | Freeze a demand-reviewed roster toward 50 canonical executable bidders on both delivery paths, recording exact source/branch requirements, current accepted coverage and remaining waves separately. Do not count aliases or metadata as implementations. Preserve the #108 pilot gate, #115/#116/#117 ownership and applicable #91/#88 gates; no invented vendor roster or guessed remaining count. |

  Before appending, check for an equivalent existing addendum. If present,
  update that section only when it differs substantively; never duplicate it.
  Preserve concurrent edits by re-fetching the issue immediately before write
  and applying the addendum to that fetched body. Read back the complete body
  and verify the original acceptance/review sections remain intact.
- [ ] **Step 3: Verify existing native relationships without creating new ones.**
  Confirm #43/#69/#85 remain children of #22, #69 is blocked by #43, #85 by
  #69, #86 by #69 and #98 by #86. Confirm #11's wave children and #113's
  existing pilot dependency still exist. A missing or changed relationship
  is a reported reconciliation decision, not authorization for a guessed edge.
  No blanket #43/#69 blocker is added to bidder waves. Keep #59/#81/#94 and
  #51/#76/#266 ownership explicit without claiming their acceptance is done.
- [ ] **Step 4: Merge under the approved head guard, then record completion.**
  Once reconciliation readbacks and all current-head review/check/user gates
  hold, merge the implementation PR and read back its merge SHA and target.
  Post a `CREATOR: ` comment on #43 naming that SHA, reviewed contract and
  downstream owners. If automatic closure occurred, verify and record it
  without reopening. Otherwise close #43 and verify CLOSED/completed. Do not
  close #22, #69, #85, #86, #98, #11 or #113. Report partial remote failures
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
#86 selects real analytics integrations; an RTD connector needs a reviewed
concrete use case before a new child is created. #113 owns the named bidder
roster toward 50 on both paths. No runtime module, selected provider or bidder
count is delivered by this documentation cycle.
