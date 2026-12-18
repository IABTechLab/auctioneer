# Request-scoped module lifecycle and isolation contract

Date: 2026-12-16

Issue: [#43](https://github.com/IABTechLab/auctioneer/issues/43), under
[Hooks and Modules #22](https://github.com/IABTechLab/auctioneer/issues/22).

Status: Proposed contract for user and planning-PR review. This document does
not authorize runtime implementation or claim module support has shipped.

## Purpose and delivery boundary

Auctioneer needs a consistent way to author and operate bidders, enrichment
modules and analytics integrations. The common contract covers discovery,
activation, ordering, typed data access, privacy, resource ownership and
cancellation. Each role keeps an interface suited to its work. The existing
`Bidder` trait and bidder manifests remain the bidder protocol contract.

This issue delivers the lifecycle and isolation specification. Runtime wiring
belongs to [#69](https://github.com/IABTechLab/auctioneer/issues/69), followed by
representative composed acceptance in
[#85](https://github.com/IABTechLab/auctioneer/issues/85). Each implementation
still ships its own unit, failure, resource and privacy controls; #85 cannot
defer those checks. Analytics integrations and their acceptance remain owned
by [#86](https://github.com/IABTechLab/auctioneer/issues/86) and
[#98](https://github.com/IABTechLab/auctioneer/issues/98).

Host start, completed-result retention and cancellation guarantees are
mandatory implementation acceptance criteria, not prerequisites for reviewing
or merging this specification or adopting it in the roadmap. #69 delivers the
shared lifecycle, #85 verifies composed behavior, and
[#266](https://github.com/IABTechLab/auctioneer/issues/266) owns the selected
Fastly host's shared start/completion/cutoff contract. They may be implemented
after this planning PR. Enable the new modules only when the applicable
implementation acceptance passes; do not add a separate planning approval
checkpoint or treat this work as a blanket blocker for existing bidders.

The first lifecycle is request-scoped. It has two new permitted stages:
authorized enrichment before bidder-visible projection, and authorized
analytics observation of a completed auction outcome. It does not introduce
general callbacks at every processing step, runtime plugin loading, downloaded
executables, background queues or post-response tasks. `General` remains an
existing privacy component classification without a new executable role.

## Existing contracts and ownership

The design builds on the
[operator configuration contract](2026-11-02-operator-runtime-configuration-design.md),
[configuration ownership](2026-11-03-configuration-model-ownership-design.md),
[shared resource ownership](2026-11-09-shared-resource-ownership-design.md),
[Trusted Server/Fastly boundary](2026-11-05-trusted-server-fastly-local-provider-design.md)
and [roadmap](../../roadmap.md).

Current source establishes the following boundaries:

| Owner | Existing responsibility and required extension boundary |
| --- | --- |
| `auctioneer-bidder` | Pure bounded bidder request planning and response decoding; preserve its existing public contract and discovery conventions. |
| `auctioneer-config` | Pure configuration models, declarations, validation and build support; no engine, host SDK or configuration-loader dependency. |
| `auctioneer-config-data` | Compiled neutral product data and existing build ownership; no operator-specific module selection baked into the binary. |
| `auctioneer-privacy` | Activity evaluation and regulatory/disclosure decisions; the current vendor and host-ceiling composition is bidder-keyed, so non-bidder authorization needs an explicit reviewed extension, not a bidder-name lookup or an activity-only grant. |
| `auctioneer-core` | Accepted operator policy, preparation, explicit host services and the funded operation lifetime; compose non-bidder lifecycle contracts here. |
| `auctioneer-exchange` | Privacy resolution, bidder selection, projection and auction execution; retain existing error, disclosure and deadline precedence. |
| Runtime and adapters | Resource derivation and host transport, timers, credentials and provider lifecycle bindings; retain their current owners. |

No new workspace crate or universal replacement `Module` trait is required by
this contract. Non-bidder contracts may be organized within their existing
owners. New compile-time wiring must follow existing generated-module and typed
settings practices rather than adding a manually maintained registry.

## Discovery, identity and activation

Every executable component is compiled into the artifact and has a stable
component type and name. Reuse the existing `Bidder`, `Rtd` and `Analytics`
privacy identities and component-name bounds. Enrichment uses `Rtd`. Existing
bidder keys, aliases and authoritative attribution retain their current rules.
For new roles, reject duplicate identities and names whose configured matching
would be ambiguous under the existing activity-rule matching semantics.

A non-bidder definition declares its role, permitted stage, linked feature and
target support, typed settings validator, required host capabilities, data
access and activity requirements, and resource contributions. The declaration
describes requirements; it does not itself grant privacy permission, target
qualification or capacity. A component cannot select a different stage through
operator settings.

Extend the existing validated operator-policy path with ordered activation
lists for enrichment and analytics. Within each stage, list order is execution
order; there is no priority-number tie breaker or dependency graph. Reject
unknown or unlinked identities, duplicate entries, role/stage mismatches,
invalid settings, unqualified target activation and unavailable mandatory host
capabilities before accepting policy. Disabled components do not execute.
Compiled definitions cannot enable themselves or manufacture resource funding.

Settings have a single typed model and borrowed semantic validation. Do not
introduce a second raw JSON settings store, configuration root, loader,
publication service or mutable global policy registry. A request uses one
accepted policy view throughout; updates affect subsequent admissions through
the existing host-owned update path. Two hosts using the same binary may have
independent policies and credentials without sharing mutable module state.

## Stages and typed data flow

| Stage | Permitted input | Permitted output and consumer |
| --- | --- | --- |
| Enrichment | An explicitly projected, privacy-authorized contextual view, typed module settings and remaining funded work allowance. No unrestricted normalized request or host context. | A bounded typed patch for an approved first-party-data projection, or a fixed terminal status. Only the owning projection path may apply it. |
| Bidder execution | Existing bidder-specific request/settings and bounded transport response contracts. | Existing bidder requests, bids and errors. No migration to an enrichment or analytics interface. |
| Analytics | An immutable bounded summary of an accepted auction's terminal outcome: outcome category, admitted/attempted/successful/failed bidder counts and elapsed duration, subject to policy. | A bounded delivery plan and fixed delivery status. It cannot modify auction results. |

Each non-bidder role has pure bounded preparation and, where needed, response
decoding operations around host-owned I/O. Inputs, outputs, settings and errors
are typed. Modules never receive a general SDK context, HTTP client, secret
store handle, mutable auction object or unrestricted service collection.
Per-module concrete input and patch types must enumerate allowed fields; an
untyped JSON merge or arbitrary field path is not a valid implementation.

Enrichment runs after admission, normalization and privacy resolution, before
bidder-visible data is projected. Existing alias selection, auction-plan
identity, denial bookkeeping, sampling, bidder caps and deadline/error
precedence remain authoritative. In particular, adding this stage must not
move provider work ahead of privacy resolution or lose denials when the
deadline has expired. Where current preparation and exchange responsibilities
meet, the coordinator passes an authorized view; it does not re-run admission
or create a second auction plan.

The allowed enrichment write set contains only data fields with an approved
owning projection and permission contract. It excludes request and impression
identities, bidder/alias selection, auction structure, consent, privacy
signals, account identity, credentials, resource limits and deadlines.
[#59](https://github.com/IABTechLab/auctioneer/issues/59),
[#81](https://github.com/IABTechLab/auctioneer/issues/81) and, for identity data,
[#94](https://github.com/IABTechLab/auctioneer/issues/94) own their respective
merge and receiver-permission rules. A field without that approved mapping
cannot be activated for a real integration.

Validate a complete patch before applying any part of it. A refused patch has
no effects. Across modules, reject overlapping writes unless the owning data
contract explicitly defines their resolution; execution order alone does not
authorize overwriting. Later modules see only committed fields authorized for
their own view. Bidder-specific privacy and permission filtering still applies
when enriched data is projected to each receiver.

Analytics runs after the auction has produced a terminal outcome and before
the funded operation releases the services and state needed for delivery.
The first contract covers accepted auctions, including valid no-bid outcomes
and partial bidder failures. It does not add analytics execution to admission,
normalization or other pre-outcome error paths. Existing diagnostics still
record those paths under their own contract.

The initial analytics view excludes request/response bodies, bid prices and
markup, user/device identifiers, cookies, raw consent, secrets, notification
URLs and bidder-private payloads. Enabling additional fields requires the
owning integration's reviewed data and permission contract under #86; the
module framework does not grant them automatically.

## Privacy and capability checks

Reuse the shared activity evaluator and component identity. Enrichment requires
`enrichUfpd`; analytics requires `reportAnalytics`. Those decisions are necessary
but do not replace other applicable privacy, receiver/vendor, purpose or
data-category checks. A transmission must satisfy the applicable existing
activity and privacy rules for each category it carries. If the required
authorization cannot be evaluated, refuse the work.

Evaluate permission before constructing the module's projected input, patch
workspace or analytics payload, looking up credentials, or dispatching I/O.
The coordinator may retain already-funded fixed bookkeeping needed to decide
and record refusal. It must not construct prohibited module data first and
redact it later. Decisions can only narrow the accepted policy and host
restrictions. Modules cannot override a denial or use another component's
identity to acquire permission.

Only declared capabilities are bound. Missing mandatory capabilities reject
activation; transient exhaustion of an available capability produces the
request-level skip described below. Outbound destinations, HTTPS/SSRF rules,
secret references and response/body limits use the existing host enforcement
and validation boundaries. A declaration cannot authorize arbitrary provider
I/O or expose raw credentials to module code.

## Ordering, deadline and delivery ownership

Enrichment modules execute serially in their configured order, then existing
bidder execution runs, then analytics modules execute serially in their
configured order. The first version adds no module-parallel scheduler.

All stages share the original operation cutoff and the host's existing
capacity domain. Each module's work is additionally capped by its accepted
allowance. A local deadline is at most the remaining original deadline; no
module extends, resets or replaces the auction deadline. Recheck permission,
available funding and deadline before each dispatch. Exhaustion, expiration
or cancellation prevents subsequent dispatch and unnecessary payload work.
The host transport must support the operation's required cutoff/cancellation
semantics; a missing timer cannot become an unbounded wait.

Enrichment time consumes the existing auction allowance. Analytics is optional
best-effort work within any remaining allowance; it may consume that time
before the response completes. There is no delivery guarantee or retry loop.
An exhausted auction may therefore produce no analytics dispatch. A mandatory
delivery SLA, reserved analytics time slice or separate delivery lifetime
requires a new reviewed contract.

### Host start and completed-result handoff

Starting a local operation must not synchronously wait for enrichment,
analytics or a completed auction before unrelated host providers/origin work
can progress. Enrichment I/O belongs to the request-owned pending operation;
eligible bidder dispatch follows its authorized, bounded enrichment stage.
With no enrichment, preserve the existing bidder-start behavior. This is a
deliberate refinement of the linked Trusted Server/Fastly contract's section 7
launch-at-start wording for operations that require enrichment, not a claim
that the present public API already implements it. #69 and #266 must reconcile
that wording with the shared start/collect/abandon implementation; neither a
blocking executor nor a second auction execution path is permitted.

Before awaiting optional analytics, seal the valid terminal auction result
under its funded completion owner. Analytics receives only its authorized
summary; it neither owns nor mutates that result. The pending-operation and
collection boundary must preserve access to the completed result if analytics
is still suspended at the original cutoff. At cutoff, abandon unfinished
analytics and collect the retained result without another network wait or a
second auction execution. A result completed before cutoff cannot become an
empty result or disappear because optional analytics did not finish.

The current `PreparedAuction::run()` returns `CompletedAuction` only when its
future returns; it exposes no separate completed-snapshot/finalize API. This
paragraph specifies the required behavior, not an existing interface. #69
owns the shared funded result handoff and #266 owns its selected Fastly host
binding. Their concrete API and ownership design must implement this contract
as part of their normal delivery, without making those runtime changes a
prerequisite for merging #43's documentation.

Cancellation relinquishes module buffers and transport capacity exactly once.
The completed result retains its existing funding through collection and final
egress; cancelling analytics must not release storage still held by that result.
Final result disposal releases the remaining owners exactly once. No module
task or payload continues after response completion or operation abandonment.

Awaiting analytics within the remaining request allowance can add latency on
the normal response path. This request-scoped ordering is intentional rather
than an assumption of post-response execution. It differs from the pinned
Prebid Server handler's response-encoding-before-deferred-analytics call order;
that call order alone does not establish when a client receives its bytes.
#85 must measure the normal-path latency tradeoff as well as testing cutoff
retention. This contract promises no mandatory analytics delivery SLA.

Add a narrow role-aware host transport port where existing bidder transport
types cannot express non-bidder work. Delegate to the same host-owned transport,
security checks and capacity accounting. Do not represent modules as fake
bidders or create another client, permit pool, credential store or deadline
domain. No module task, queue, payload or borrowed SDK/request context survives
completion or drop of the original operation.

OpenRTB notification semantics remain separate. Win, billing and loss notices
follow their protocol events; the specification does not prescribe an
in-process background queue. A later supported event/callback request is a
separately admitted host-owned operation with its own authorization, funding
and lifetime. This module contract does not implement those paths or claim
that request-scoped analytics replaces them. See the
[OpenRTB 2.6 Bid object](https://github.com/InteractiveAdvertisingBureau/openrtb2.x/blob/main/2.6.md#423---object-bid)
and [implementation notes](https://github.com/InteractiveAdvertisingBureau/openrtb2.x/blob/main/implementation.md#72---impression-expiration).

## Failure, state and resource isolation

Both new roles are optional. Invalid configuration fails policy acceptance.
At runtime, denial, unavailable capacity, timeout, invalid output or a returned
module/transport error records a bounded terminal status and discards that
module's uncommitted output. An enrichment failure continues with the last
committed authorized data. An analytics failure leaves the auction outcome
unchanged. Failure cannot become a fabricated bidder success, another
component's error or permission to bypass policy.

Operation cancellation stops further module work and releases request-owned
state through the existing operation/transport cancellation contract. In-flight
transport must relinquish all retained buffers and capacity on its terminal
or cancellation path. Synchronous module work is bounded by its qualified
input/work contract; there is no claim that a deadline can preempt arbitrary
Rust execution. Compiled module code remains trusted code. Rust panics retain
the target's actual panic behavior; this design promises neither a sandbox
nor portable panic recovery.

Shared module definitions and accepted settings are immutable and borrowed
where possible. Per-operation views, plans, response/decode scratch, patches,
payloads and statuses have explicit funded owners and bounded lifetimes.
Include registry/settings residency, all retained I/O and each buffer's peak
overlap in the existing resource derivation and target qualification. A module
cannot declare a cost and thereby fund itself. No second budget equation,
observed-allocation upper bound, raised deployment ceiling or reduced workload
is authorized.

If a target cannot qualify the declared work within the existing contract, its
activation remains unavailable. Native compilation, guest compilation,
executed provider behavior and memory/stack qualification are separate facts.
Logs and status labels use bounded classifications and existing diagnostics;
they do not include rejected settings, identifiers, consent, secrets, payloads
or arbitrary error text. Full metric/cardinality work remains owned by
[#44](https://github.com/IABTechLab/auctioneer/issues/44) and
[#70](https://github.com/IABTechLab/auctioneer/issues/70).

## Acceptance contract

The #43 delivery is reviewable when every permitted stage has the ordering,
typed access, configuration, capability, failure and lifetime rules above, and
the downstream issue boundaries below are explicit. It requires documentation
consistency and local-link checks, not future product test execution or
completed #69/#85/#266 implementations. Passing those implementations' ordinary
acceptance is required to enable the new modules, not to merge the contract.

The #69 implementation must prove all applicable controls below before its
own delivery. #85 adds composed representative coverage without replacing
those controls.

1. Disabled modules have zero invocation and preserve existing auction behavior.
   Invalid identity, settings, duplicate ordering and capability combinations
   fail accepted-policy construction.
2. Two independent hosts and an accepted-policy update cannot leak settings,
   credentials, state or output across operations or hosts.
3. Denied activities perform no protected input/payload construction, credential
   lookup or dispatch. Positive controls prove those operations actually occur
   for an authorized, funded module.
4. Ordered permitted enrichment reaches only authorized receiver projections.
   Invalid, overlapping or protected-field writes apply no partial patch;
   existing bidder selection, privacy and attribution remain intact.
5. Permitted analytics sees exactly its approved bounded outcome view. Failure,
   refusal and exhaustion do not change valid auction results or introduce
   delivery on excluded pre-outcome failure paths. Include completed bids plus
   pending analytics at the outer cutoff: the same completed result remains
   collectable without another network wait or repeat bidder dispatch, and its
   funding survives through final egress. #69 owns the common control, #85 its
   composed standalone/embedded execution, and #266 the Fastly host binding.
6. Deadline expiry, missing mandatory timing capability, cancellation and drop
   prevent later dispatch. Every reservation and retained buffer is released
   exactly once across success, error, timeout and cancellation; no work
   survives the response. Prove unrelated host work progresses while enrichment
   or analytics is suspended, completed results survive analytics cancellation,
   and module owners and retained result owners release at their respective
   terminal boundaries. Cover abandonment before and after result completion.
7. Unit tests stay beside their owner; conformance uses capable fake bidder,
   enrichment and analytics implementations with independent oracles. A real
   bidder is not a substitute for shared-infrastructure test support. Resource
   measurements preserve existing process/allocator isolation and workload
   limits. Tests prove nonzero dispatch where dispatch is required.
8. Standalone and embedded adapters exercise the same shared coordinator and
   privacy policy. Target-specific runtime, transport and resource controls
   execute on the actual applicable artifacts; compilation is reported
   separately. New untrusted decoders include generated hostile-input controls.
9. Record repeatable measurements of the changed auction hot path, including
   the baseline, every module disabled, authorized/denied enrichment, and
   analytics normal-path response latency. Preserve measurement isolation;
   observed work or allocations are not upper-bound or target-fit proofs.

## Roadmap alignment and the 50-bidder goal

GitHub remains the backlog of record. The following are proposed scope updates
for review, not an additional local status tracker or applied GitHub changes.

| Existing owner | Alignment |
| --- | --- |
| #43 → #69 → #85 under #22 | Adopt this lifecycle contract, implement funded ordered role-specific stages, then exercise composed representative modules. Preserve the native dependency chain. |
| [#266](https://github.com/IABTechLab/auctioneer/issues/266), coordinated with #69/#85 | Implement and verify the selected Fastly host's nonblocking start, original-cutoff collection of completed bids with analytics suspended, and exact-once funded release through egress. These are runtime acceptance criteria, not a prerequisite for #43 planning/adoption. |
| #86 → #98 under #23, with #86 depending on #69 | Select real analytics integrations and approve their payload/delivery requirements, then enforce and accept `reportAnalytics` behavior. Metrics #44 → #70 can proceed independently. |
| #59 → #81 and applicable identity/privacy issues | Own actual enrichment field semantics and receiver permissions. The framework does not authorize new data merges. |
| A selected RTD integration under #22 | Search again before creating a scoped child for a concrete integration and approved mapping. Existing generic hooks work does not constitute a reviewed real RTD connector. |
| [#11](https://github.com/IABTechLab/auctioneer/issues/11) | Own the total 50-canonical-bidder target, cumulative roster/evidence accounting and separately reviewed smaller-wave manifests. The target is not 50 additional bidders. |
| [#113](https://github.com/IABTechLab/auctioneer/issues/113) → [#115](https://github.com/IABTechLab/auctioneer/issues/115) → [#116](https://github.com/IABTechLab/auctioneer/issues/116) → [#117](https://github.com/IABTechLab/auctioneer/issues/117) | Freeze, implement, accept and roll out the finite initial post-pilot wave only. Do not freeze the whole remaining roster in #113 or expand its downstream all-frozen-family gates into one 50-bidder wave. Preserve #108's pilot and #91's embedded-equivalence prerequisite. |
| Later waves under #11 | Each has its own demand-reviewed manifest and separately authorized implementation/acceptance/rollout children before execution. #11 retains aggregate ownership; this #43 delivery creates none of those issues or manifests. Initial-wave #115-#117 are not silently reused as later-wave tickets. |
| [#25](https://github.com/IABTechLab/auctioneer/issues/25) / [#118](https://github.com/IABTechLab/auctioneer/issues/118)-[#121](https://github.com/IABTechLab/auctioneer/issues/121) | Residual full-catalog work retains its existing scope, priority and #117-to-#118 dependency. It is not reassigned to deliver the next smaller waves or reprioritized ahead of foundations/video by this contract. |

Count a canonical bidder once only after its required executable branches pass
both standalone and Trusted Server/Fastly acceptance. Existing implementations
are eligible for this same total; the existing 14 selected flows are not 14
automatic credits. Normalize their discovered canonical identities and deduplicate
aliases/flows first. `ttd` adds no separate credit to `thetradedesk`; a canonical
`aps` implementation may count once after the same provenance and both-path
acceptance gates, even though it is outside the pinned source catalog. Metadata
imports, aliases and native-only coverage remain separate. Freeze the actual
accepted baseline and remaining count in each reviewed manifest, not by
subtracting a historical flow count from 50.

The module contract does not become a universal prerequisite for adding bidders
supported by today's `Bidder` contract. Bidder roster review and implementation
can progress alongside it subject to their existing gates. A particular bidder
depends on enrichment only when its reviewed protocol needs that capability.

Trusted Server host work, including #51, #76 and focused #266 contracts, remains
explicit host-integration work. The native/Fastly product goal does not narrow
[#88](https://github.com/IABTechLab/auctioneer/issues/88)'s common publication
gate: retiring common `native_only` restrictions still requires positive
all-implemented/alias acceptance across all four supported adapters, complete
catalog accounting and verified unimplemented skips. Frozen resource and
schema qualification requirements remain in force.

No vendor roster, provider payload, numerical module reserve, new issue or
project-field value is invented by this design. Those decisions belong to
their named downstream owners and must pass their applicable review before
activation. The immediate deliverable is the #43 contract and its reviewed
delivery plan; runtime changes follow in their own approved implementation
cycle.
