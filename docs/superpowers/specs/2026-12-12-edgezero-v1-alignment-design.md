# EdgeZero 1.0.0 Alignment

Date: 2026-12-12.

Issue: [Auctioneer #265](https://github.com/IABTechLab/auctioneer/issues/265).
Coordination: [#51](https://github.com/IABTechLab/auctioneer/issues/51),
[#76](https://github.com/IABTechLab/auctioneer/issues/76), and
[Trusted Server #1651](https://github.com/IABTechLab/trusted-server/pull/1651).

Status: The maintainer approved the proposed design, explicitly selected
EdgeZero 1.0.0 and subsequently approved this written specification. Advisory
specification review approved it without findings. Planning and implementation
have separate PRs; this document grants no implementation, merge or deployment
approval. The [implementation plan](../plans/2026-12-12-edgezero-v1-alignment.md)
defines the next reviewed delivery steps.

## 1. Outcome And Scope

Upgrade Auctioneer to the official EdgeZero `v1.0.0` release selected by the
current Trusted Server cutover. All shared `edgezero-*` packages must have one
source identity in the consumer graph, with the resolved commit verified
independently of the tag name. Supply one immutable Auctioneer revision for
Trusted Server's raw-model and optional engine dependencies and its applicable
compiler/regex patches.

This issue owns the SDK source audit, required compatibility adjustments,
active source-identity controls, affected verification and handoff. It does not
implement the typed host bridge, start a second configuration system, enable
new SDK services, or qualify an actual linked Trusted Server artifact. Those
outcomes retain their existing owners in #51/#76 and the applicable adapter
qualification issues.

Preserve privacy and authorization decisions, HTTPS/SSRF protections, bidder
attribution, explicit cache bypass, original absolute deadlines, independent
payload/header/decoder limits, completion/cancellation ownership, and current
workload limits and resource ceilings. A compatibility failure is not permission
to relax any of these contracts.

## 2. Frozen Inputs And Source Selection

| Input | Reviewed identity |
| --- | --- |
| Auctioneer planning base | `37d3c28fafac4fff7c31a4bf267313a0f5b49671` |
| Existing Auctioneer SDK | `ea2549fb13728debf5afc34da2e70593061aa05f` |
| Selected SDK release | official tag `v1.0.0`, resolved commit `cfcbfd2f41934176bef8f1c48b5a91a927a42e28` |
| Trusted Server cutover snapshot | `3eae56e8967fb837d031d5af785ac6fd75e9c4ea` in PR #1651 |
| Auctioneer source used by that cutover snapshot | `7f0ee8a97dab947cf9c75024a47a980fb8411262` |

Primary source records are Auctioneer's [workspace manifest](../../../Cargo.toml)
and [lockfile](../../../Cargo.lock), plus the cutover's immutable
[manifest](https://github.com/IABTechLab/trusted-server/blob/3eae56e8967fb837d031d5af785ac6fd75e9c4ea/Cargo.toml)
and [lockfile](https://github.com/IABTechLab/trusted-server/blob/3eae56e8967fb837d031d5af785ac6fd75e9c4ea/Cargo.lock).
The target SDK's
[workspace manifest](https://github.com/IABTechLab/edgezero/blob/cfcbfd2f41934176bef8f1c48b5a91a927a42e28/Cargo.toml)
defines its dependency requirements. Its package versions remain `0.1.0`;
`v1.0.0` identifies the Git release, not a published crates.io package version.

#265 originally proposed the earlier cutover revision
`9d02d7b3185b49e81d9ac972ca3feef932ed848a`. The maintainer's explicit selection of
1.0.0 replaces that proposed target for this cycle. Preserve the original issue
and historical evidence as their recorded baselines; cite this reviewed
replacement in the planning PR and implementation handoff.

Use `git = "https://github.com/IABTechLab/edgezero"` and `tag = "v1.0.0"` for
all six direct SDK workspace dependencies, matching the cutover selector.
Retain existing `default-features = false` declarations and explicit adapter
feature forwarding. The expected lock source is exactly
`git+https://github.com/IABTechLab/edgezero?tag=v1.0.0#cfcbfd2f41934176bef8f1c48b5a91a927a42e28`.
Every resolved SDK package, including transitive adapter/macros/store packages
when selected, must use that one source. Reject missing, duplicate, old-revision,
different-selector and different-resolved-commit populations. The official tag
must still resolve to the recorded commit at acquisition and final handoff;
tag movement blocks acceptance instead of silently choosing new bytes.

Do not restore PR #159's historical SDK pin, mix tag/revision selectors, add a
second SDK version, or convert between incompatible SDK types to disguise a
source mismatch. Recheck the consumer snapshot before handoff. A different SDK
target requires an explicit reviewed amendment on both sides before linking.

## 3. Source Audit And Compatibility Design

Compare the exact endpoint trees, not just the commits after their merge base.
The GitHub history comparison reports diverged ancestry; its short target-side
commit list does not enumerate the complete source delta. Review all changed
SDK code reachable through Auctioneer's selected feature graphs and record
which changes are retained, require adaptation, or remain unverified.

The audit must cover these owners:

- Core application assembly, request contexts, extractors, errors, ingress body
  handling, trusted metadata, configuration and secret-store ownership.
- Outbound preparation, dispatch, headers, decoding, batches, progress, timing,
  scope revocation and response/egress lifetimes on all four adapters.
- Adapter entrypoints, capabilities, provider bindings and native/guest feature
  boundaries, including newly available optional services and their defaults.
- CLI configuration/publication and offline release/archive verification,
  including the SDK scripts/helpers that Auctioneer verifies before execution.
- Dependency, feature, allocation/lifetime and provider-tool changes affecting
  current resource premises or the artifacts produced by the prescribed suite.

Initial read-only endpoint comparisons establish a limited checkpoint:

| Inspected SDK owner | Observation at the frozen endpoints |
| --- | --- |
| `edgezero-core/src/time.rs` | Identical bytes. |
| `edgezero-core/src/outbound/head.rs` | Identical bytes. |
| `edgezero-core/src/config_store.rs` | Identical bytes. |
| `edgezero-adapter-fastly/src/lifecycle.rs` | Identical bytes. |
| `edgezero-core/src/outbound/dispatch.rs` | Adds client-identity policy/metadata retention and dispatch checks; review default-path storage and lifetime effects even when identities are unused. |
| `edgezero-core/src/outbound/batch.rs` | Adds guidance about no-op-waker readiness checks; verify Auctioneer's polling order against the actual API contract. |
| SDK root dependencies | Requires a newer exact Fastly SDK tuple; adds optional store/provider dependencies. |

These source observations are not a complete SDK audit, executed compatibility
tests or resource qualification. The implementation must finish the complete
audit before claiming the upgrade verified.

Keep Auctioneer's existing bounded facade and portable engine structure. Make
only the API, trait implementation, test-client and adapter wiring adjustments
that the source audit and executed controls require. Handle changed errors
through existing typed errors and fixed diagnostics without logging rejected
configuration, identifiers, consent or credentials. New SDK geo, mTLS, record
store and native provider capabilities are not enabled by this issue.

### Approved Client-IP Amendment

During implementation, the endpoint audit established that managed Axum strips
raw forwarding headers before Auctioneer's handler. **Maintainer amendment,
2026-12-16:** the user directly confirmed accepting all five SDK-verified edge
and proxy source classes while rejecting direct peers, peer fallbacks and raw
IP-header authorities. This replaces the earlier chain-only rule and the
unattributed December 13 approval claim. It also supersedes the earlier
compatibility proposal recorded as pending in the immutable
[source-audit checkpoint](../../testing/evidence/edgezero-v1-alignment-20261213.md).

At the HTTP handler boundary, accept only `ClientIpSource::Fastly`,
`Cloudflare`, `AuthenticatedHeader`, `TrustedForwarded` and
`TrustedXForwardedFor` from `RequestContext::client_info()`. Use a positive
source allowlist so future non-exhaustive variants remain rejected. Ignore raw
`True-Client-IP`, `X-Real-IP` and `X-Forwarded-For` as independent authorities,
even when they contain a valid public address. Reject `DirectPeer`, every
`PeerFallback` and all unsupported source classes. With absent or unavailable
metadata, leave the implicit device IP unset.

Fastly supplies the runtime visitor address. Cloudflare supplies its verified
`CF-Connecting-IP` fact only when the SDK's `direct_ingress` requirement is met.
Spin may supply an SDK-admitted authenticated header, never its direct peer.
Axum continues to accept only its configured trusted proxy-chain facts; it
does not produce the three added edge/authenticated source classes. Auctioneer
does not implement another provider-header decoder or authentication path.

Capture only the accepted `Option<IpAddr>` before body reading consumes the
context; format that bounded address locally for the existing borrowed
`RequestHeaders` input. Its existing XFF slot carries the one verified address,
with the raw IP-header slots absent. Do not add a public field, clone retained
client/TLS metadata, reparse a forwarding chain in Auctioneer or restore stripped
headers. The raw-model `RequestHeaders` API remains available to its explicit
callers; this amendment governs signals obtained from an HTTP request. Preserve
existing bid-request IP validation, privacy restrictions and explicit payload
IP handling.

Controls must independently vary accepted/rejected source class and IPv4/IPv6
address, show that conflicting raw headers cannot override the verified fact,
and prove that absent/unavailable metadata never supplies a fallback. Exercise
the real managed Axum path with configured trusted and untrusted peers in
addition to inline handler controls. Keep the privacy-wire boundary and all
workload/resource limits unchanged. Resource correspondence includes the
bounded temporary address and the SDK's retained context fields.

The root's exact `fastly` requirement conflicts with the target SDK's newer
exact requirement and must move coherently with the selected SDK. Review the
resolved `fastly`, `fastly-shared`, `fastly-sys` and logging tuple. Preserve the
existing decoder/parser pins when the target supports them; any required
change to an audited tuple needs its own explicit delta and affected controls.
Do not use an unconstrained dependency update to absorb unrelated upgrades.

Use [the workspace tool declaration](../../../.tool-versions) as Auctioneer's
tool source of truth. Compare it with the selected SDK and provider tooling;
review necessary Fastly/Viceroy changes together with their scripts. Report
tool incompatibility rather than copying every SDK tool declaration, weakening
package metadata inheritance, or claiming Cargo success proves packaging.

## 4. Active Identity And Evidence Consumers

Update the root SDK declarations and lockfile together with every active
reader/caller of the old SDK identity. Known owners include:

- Core's `codec_pins` lockfile/source controls.
- Axum's active resource profile identity.
- CLI resource identity at `crates/auctioneer-cli/src/bidders/resources/mod.rs`
  (`source_identity_with_build`) and historical baseline validation at
  `crates/auctioneer-cli/src/bidders/resources/review.rs`
  (`check_baseline_identity`).
- The manifest-`rev` test readers in that `review.rs` identity test,
  `crates/auctioneer-cli/src/bidders/resources/records/mod.rs`
  (`fixture_identity`), and
  `crates/auctioneer-adapter-axum/tests/resource_profile.rs` (the two SDK
  declarations checked against `edgezero_pin`).
- CLI provider identity validation, current fixtures and SDK archive verification.
- CI's `locate-pinned-sdk.sh` and the fresh-checkout/provider preparation guides.
- The current resource proof ownership index and current source-linked claims
  affected by new SDK layouts, allocations or lifetimes.

Search the full implementation, scripts and current documentation to close the
inventory; the list above is not permission to miss another active owner.
Use the existing controls rather than adding a second pin registry or testing
workflow YAML through Rust source snapshots. Extend an owning source-identity
control only where a concrete failing branch is not already covered.

Resource records continue to carry a resolved, lowercase 40-hex commit in
`sdk_revision`; the tag string is never a substitute. Add one private parsing
helper in the existing CLI resource module, reused by its current and baseline
readers. It accepts a manifest and its matching lockfile as data, returns the
resolved revision, and uses the existing `Error::ResourceInput` on refusal:

1. Read the declared `edgezero-core` Git URL and exactly one selector. Current
   input must select the release URL/tag in section 2. Historical input may
   instead declare its original full 40-hex `rev`, including the historical
   official `.git` URL spelling. Do not accept ambiguous `rev`/`tag`/`branch`
   combinations, missing selectors, unrelated repositories or malformed values.
2. Require a nonempty locked SDK population containing `edgezero-core`, selected
   by SDK package name or source provenance. Reject duplicate names, missing
   sources and mixed sources. Each source must match the manifest's repository
   and selector exactly and end with a lowercase 40-hex resolved commit. A
   historical full `rev` must equal that suffix; the release tag must resolve to
   the frozen commit in section 2. Do not resolve a tag over the network here.
3. For current identity, parse the compiled manifest and lock together, retain
   the live/build snapshot equality check, and verify the compiled lock digest
   agrees with the captured lock digest. For baseline identity, load **both**
   blobs with `git.blob(base, ...)` at the exact baseline commit and retain its
   lock digest and compiler checks. Never combine a historical manifest with
   the live lockfile or force old baselines to use the current SDK revision.

The Axum test independently parses its lockfile and checks the core/adapter
sources and revision against the separately authored active profile expectation;
it does not import the CLI helper. Update the two CLI test readers and their
fixtures without making a helper its own expected-value oracle. Cover a valid
tag pair, a valid legacy `rev` pair, absent/malformed/ambiguous selectors,
absent/core-missing/duplicate/mixed SDK packages, a different repository,
selector or hash, and a non-40-hex suffix. Assert a valid before-state and vary
each input independently. Baseline controls must prove that later working-tree
manifest/lock edits cannot repair a frozen mismatch. Keep the current resource
record schema and all historical evidence bytes unchanged.

Preserve historical captures, frozen profiles and dated execution records byte
for byte. Their old pins are data. Create a new dated upgrade evidence record
that binds source/lock/features, tested commit, commands, exit codes, actual
result lines, external runner attribution and remaining limitations. Refresh
current claims only where new evidence supports them; never replace an old pin
inside a historical report to make that report appear current.

Retain the reviewed `jsonschema-macros-core` and `regex-automata` patches in
[the root patch table](../../../Cargo.toml) and their provenance in
[vendor guidance](../../../vendor/README.md). Cargo consumers own their root
patch table: the Trusted Server handoff must identify the effective patches at
the same immutable Auctioneer revision as its model/engine dependencies.
Compilation against an unpatched or mixed graph is not acceptance.

## 5. Verification And Resource Boundaries

The planning PR is documentation-only. Validate prose consistency, relative
links/anchors, whitespace and syntax of any non-executed examples. Product,
browser, provider and workspace build/test suites are not applicable to that
PR. No future expected result is executed evidence.

The implementation changes dependencies and potentially runtime behavior.
Follow [development/test ownership](../../testing/development.md),
[crate rules](../../../crates/AGENTS.md), and the complete current
[workflow matrix](../../../.github/workflows/). The implementation plan must
name the exact commands and prerequisites from those owners. It must include:

1. Source/lock/feature and audited codec/parser controls; affected core, runtime,
   configuration, privacy, outbound and public conformance controls, including
   negative branches and adjacent boundaries for each required adaptation.
2. Secure/default/development and standalone CLI graphs, all prescribed
   compiler/evidence/source/application-artifact owners and strict lint/format
   checks. Observe required features and actual nonempty dispatch counts.
3. All four adapter contracts, actual deployment targets and their prescribed
   guest/runtime and vendor packaging checks. Native compilation does not
   substitute for guest execution or packaging.
4. Selected Fastly controls: real logging/health/store guest execution through
   the existing Viceroy owner; vendor build and package measurement; CLI
   provider preparation/archive/refusal controls against the exact new SDK;
   and affected source-bound resource/release handoff controls.
5. Current SDK ownership correspondence and applicable unchanged resource
   gates. Review new retained fields, queues, task/container ownership and
   overlapping lifetimes; finite observed allocations alone do not establish
   complete allocator/host-copy bounds.

Serialize heavy Cargo jobs and retain incremental caches. Missing prerequisites,
zero dispatch, ignored tests, cancelled jobs and failing checks retain their
actual status. No workload reduction, raised ceiling, changed frozen threshold,
removed watch or weakened assertion is permitted to obtain green results.
Any source/behavior correction changes the head and requires fresh applicable
validation and review.

No credentialed provider write, hosted deployment, corruption experiment or
publisher rollout is authorized here. Offline archive verification is distinct
from release provenance/signing, actual provider operation and resource fit.
The current [resource proof boundaries](../../testing/resource-proof-ownership.md)
and [provider preparation boundary](../../testing/provider-handlers.md) remain.

## 6. Trusted Server Handoff And Dependencies

The handoff names the final approved immutable implementation PR head. Use it
consistently for the raw model, optional engine/configuration dependencies and
applicable root patches; never publish different Auctioneer versions for those
paths. Reconcile a squash merge's resulting default-branch revision explicitly
before a consumer selects it. Any later change to the supplied source requires
a new receipt and affected consumer rerun.

Record the exact Trusted Server consumer commit, Auctioneer revision, SDK
release/resolved source, lockfile, effective root patches, package/features and
target graph. Inspect locked Cargo metadata/tree for the feature-off raw-model
graph and optional feature-on graph, proving one SDK source per shared package
and no parallel Auctioneer model/engine versions. Keep model-only consumers
free of an accidental engine/runtime dependency.

The actual linked host's root controls its release profile; Auctioneer's
library profile is not inherited by a consumer workspace. Record the selected
host's real build command/profile, configuration overrides and effective
optimization/debug/LTO/codegen settings, identifying any unbuilt or uninspected
facts explicitly. Do not substitute Auctioneer's standalone release settings
for those of the linked artifact. Actual linked-artifact execution and combined
host/engine memory fit remain #76 acceptance.

The Trusted Server integration maintainer must repin and rerun the affected
raw-model compatibility controls against the supplied Auctioneer revision,
including the currently adopted request/policy paths and response contract
where selected. Record their exact commands, nonempty results and consumer
commit, attributed to the actor who ran them. Compilation or an old consumer
receipt cannot satisfy that rerun. #265 remains open until its required consumer
receipt is recorded; route unavailable consumer access or unrelated upstream
failures to that owner without changing freshness, privacy or resource guards.

#51/#76 consume the reviewed source/patch/profile handoff; they are not
prerequisites for writing this alignment design. A minimal consumer graph or
successful model check does not claim the bridge exists, starts work, preserves
host deadlines or fits a real Fastly host artifact. Preserve their independent
acceptance criteria and native dependency relationships.

## 7. Acceptance Criteria

- **A1 — Release and graph:** all six direct SDK declarations select official
  `v1.0.0`; every selected SDK package resolves exactly once to the frozen
  source/commit, and tag/source mismatch controls fail closed.
- **A2 — Reviewed delta:** the full old/new endpoint-tree audit covers reachable
  API, security, resource and provider changes, with required adaptations and
  unresolved proof limits explicitly recorded. No incompatible-type conversion
  hides parallel SDK identities.
- **A3 — Coherent consumers:** all active identity controls, fixtures, CI SDK
  discovery and current documentation agree with the new source. Historical
  records and frozen captures retain their original bytes; legacy `rev` and
  release-tag baselines remain readable through their matching frozen locks,
  with recorded SDK revisions remaining resolved 40-hex commits.
- **A4 — Compatibility and validation:** prescribed current-head implementation
  suites and selected Fastly controls execute successfully with required
  features and observed populations; failures and unrun gates are not passes.
- **A5 — Resource integrity:** changes to SDK storage/lifetimes are reconciled
  with their existing proof owners and current gates, without altering limits,
  ceilings or frozen thresholds. Unknown physical/provider facts remain unknown.
- **A6 — Immutable handoff:** a single approved Auctioneer revision and its
  effective patches, source graphs, features and actual host release-profile
  facts/limitations are supplied for #51/#76 and the Trusted Server cutover.
- **A7 — Consumer rerun:** Trusted Server records the affected raw-model
  compatibility rerun against that supplied revision. The issue is not complete
  without this receipt; actual linked-host qualification remains separately open.

## 8. Delivery And Alternatives

Use one implementation PR for this focused SDK outcome after the reviewed
specification/plan PR has merged into the actual default branch. Start that
implementation in its own worktree from the updated default branch and refresh
the source snapshot if either side has advanced. No implementation begins in
the planning branch.

The selected approach keeps the source switch, necessary compatibility work,
identity consumers and evidence reviewable together. An extra compatibility
preparation PR would add a review/integration cycle while leaving the source
mismatch in place until the final switch. A pin-only change would omit the
required source/security/resource audit and consumer acceptance. Expanding
this issue into host orchestration would cross #51/#76 ownership and does not
help establish the SDK alignment itself.
