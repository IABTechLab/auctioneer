# Module lifecycle and isolation contract

Date: 2026-12-16

Issue: [#43](https://github.com/IABTechLab/auctioneer/issues/43), under
[Hooks and Modules #22](https://github.com/IABTechLab/auctioneer/issues/22).

Status: Proposed contract for user and planning-PR review. This document does
not authorize runtime implementation or claim module support has shipped.

## Purpose and delivery boundary

Auctioneer needs a consistent way to author and operate bidders, RTD/enrichment,
analytics and General hook modules. The common contract covers discovery,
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

Enrichment is request-scoped and runs before bidder-visible projection.
Analytics observes an authorized terminal outcome only after the auction
response completes, under an explicit bounded host-owned post-response
lifetime. It never delays response delivery while waiting for a module or
its transport. Hosts, including an embedded Trusted Server host, that cannot
provide this lifetime refuse analytics activation under the existing
mandatory-capability rule; they can still support bidders and independently
qualified enrichment. This adds neither a durable background queue nor retries,
runtime plugin loading or callbacks at arbitrary processing steps. General is
also an executable family, with the closed typed guard/filter stages below;
it is no longer only a privacy classification.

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
| Current `auctioneer-bidder` → planned `auctioneer-provider` | One pure implementation owner for bidders, RTD/enrichment, analytics and General hooks, retaining the bidder protocol contract while moving its crate/import paths together with consumers. Own role traits, discovered implementations and emitted concrete settings; no async/I/O/EdgeZero dependency. |
| `auctioneer-config` | Pure configuration models, declarations, validation and build support; no engine, host SDK or configuration-loader dependency. |
| `auctioneer-config-data` | Compiled neutral product data and existing build ownership; no operator-specific module selection baked into the binary. |
| `auctioneer-privacy` | Own the activity evaluator and explicit recipient vendor/purpose, regulatory and host-ceiling evaluation for `Rtd`/`Analytics`. Extend the current bidder-keyed composition without impersonating a bidder or treating activity allowance as a regulatory grant. |
| `auctioneer-core` | Supply the accepted module plan and explicit host services; compose funded request and post-response handoffs without a second auction path or policy resolver. |
| `auctioneer-exchange` | Own the enrichment-hook invocation between privacy resolution and bidder projection, and export the same request-bound resolved authorization to the analytics handoff. Preserve existing error, disclosure and deadline precedence. |
| Runtime and adapters | Resource derivation and host transport, timers, credentials and provider lifecycle bindings; retain their current owners. |

#69 migrates the existing `auctioneer-bidder` crate into one pure
`auctioneer-provider` owner for all four families: bidders, RTD/enrichment,
analytics and General hooks. Rename/move
that existing implementation owner rather than introducing a parallel bidder
framework. Preserve the `Bidder` trait's semantics and its existing bidder
folder/discovery/test contracts; enrichment, analytics and General retain
separate role contracts. The crate import path deliberately changes in the coordinated runtime
migration, not in this planning PR. No runtime crate or dependency is created,
renamed or moved here.

## Provider code structure

The [current bidder implementation rules](https://github.com/IABTechLab/auctioneer/blob/216d10c08325cdca33c6364dddeeab54e11a7db5/crates/auctioneer-bidder/src/bidders/README.md)
are the structural reference. Preserve that guide with the migrated owner and
update active workspace references during #69. `EnrichmentProvider`,
`AnalyticsProvider` and stage-specific `GeneralModule` operations are planned
pure, synchronous contracts in `auctioneer-provider`. Like `Bidder`,
they perform no async work, I/O, environment access or secret lookup and expose
no EdgeZero types. Core composes their accepted plan/services; exchange owns
the enrichment invocation, and the host owns all transport/lifetime progress.
There is no universal `Module` trait or copied auction/transport framework.

The provider owner defines neutral projected-input, patch, summary and delivery
plan types. It must not depend on core/exchange or import `AuctionOutcome`,
`AuctionContext` or host contexts; core/exchange translate their owned state
into these bounded views. Privacy consumes neutral config-owned recipient
declarations, not executable factories. Config-data publication, when needed,
reads only manifest data through config build support, never provider code.

The migration moves the existing bidder-owned code, settings exports,
budgeted sinks, sealed response types, generated wiring, captures and
`test_support::fake_bidder` into this same owner without changing their protocol
behavior. Update workspace/package dependencies, Rust imports, build roots,
discovery/codegen paths, conformance entrypoints and applicable host consumers
together. Preserve assertions, feature/target membership and complete discovered
bidder coverage; a crate move cannot retire a bidder or silently skip its tests.
Before the runtime migration is accepted, refresh the actual Trusted Server
consumer pin/imports and affected source/feature/compatibility receipts against
the same immutable source. This is a coordinated #69 implementation obligation,
not permission to change those consumers or add a compatibility facade here.

### Role operations

For I/O-bearing bidder, enrichment and analytics operations, first select a
configured endpoint and credential reference using
pure bounded hooks from validated settings. Permission is resolved before
these provider hooks receive protected data. Selection returns a borrowed
destination/reference, not a secret-store handle or credential value. The
host validates the destination and resolves authorized references through
its existing bounded services; providers cannot perform secret lookup. Preserve
the existing bidder's authorized borrowed credential-bundle contract during
migration. New roles require their own reviewed narrow credential/signing
projection under #69, not a store handle, ambient lookup or a forced redesign
of bidder authentication.

`EnrichmentProvider` then constructs requests from its authorized typed view
into a host-supplied budgeted sink. The sink reserves capacity before writing
payload bytes; returning an unbounded vector and truncating it later is not
equivalent. After host I/O, the provider decodes a sealed bounded response
into a typed patch. The owning projection validates the entire permitted patch
before committing it. `AnalyticsProvider` constructs a bounded delivery plan
from the authorized outcome summary into the same kind of admitted sink after
response completion. If its protocol needs acknowledgement decoding, use the
same sealed-response discipline. The host performs I/O between these pure
operations. #69 freezes exact signatures and compatible bounded primitives;
these are proposed role contracts, not existing exports. General
`evaluate_request` and `filter_response` are pure typed guard/filter operations
with no transport plan in this initial contract; their semantics follow below.

### Per-provider source ownership

```text
crates/auctioneer-provider/src/
  bidders/<key>/          # migrated existing bidder owner/layout, unchanged semantics
    bidder.toml
    parameters.json       # when present in the existing bidder definition
    mod.rs
    request.rs
    response.rs
    config.rs             # optional borrowed semantic validation
    fixtures/
    tests/conformance.rs
  enrichment/<key>/
    enrichment.toml
    parameters.json       # only when there is an actual parameter schema
    mod.rs                # compact factory, trait wiring, config adapter
    request.rs            # budgeted construction and inline unit tests
    response.rs           # sealed decoding/typed patch and inline unit tests
    config.rs             # optional borrowed semantic validation
    fixtures/             # actual owner-local protocol captures, when needed
    tests/conformance.rs  # provider-owned conformance, not ordinary unit tests
  analytics/<key>/
    analytics.toml
    parameters.json       # only when there is an actual parameter schema
    mod.rs                # compact factory, trait wiring, config adapter
    delivery.rs           # bounded plan construction and inline unit tests
    config.rs             # optional borrowed semantic validation
    fixtures/             # actual owner-local captures, when needed
    tests/conformance.rs  # provider-owned conformance
  general/<key>/
    general.toml          # role/stages, definition, settings and provenance owner
    mod.rs                # compact factory and GeneralModule stage wiring
    hook.rs               # typed guards/filters and inline unit tests
    config.rs             # optional borrowed semantic validation
    parameters.json       # only when an actual schema exists
    fixtures/             # owner-local captures, when needed
    tests/conformance.rs
  test_support/
    fake_general/         # one capable fake covering both admitted General stages
    fake_bidder/          # migrate the existing capable fake, do not replace it
    fake_enrichment/      # one capable shared fake for this role
    fake_analytics/       # one capable shared fake for this role
```

Use ordinary child modules. Analytics adds `response.rs` only if it really
decodes protocol acknowledgements. Do not create empty schemas, captures or
helper files merely to satisfy this layout. Inline units stay with their
owning operation; only conformance uses separate `tests/` files. Keep process/
allocator isolation, and do not compile another crate's private source into
tests or add handwritten source-file lists.

The one role manifest is the editable owner of definition/registration,
canonical identity and role/stage, feature/target eligibility, endpoint rules,
settings fields, capability/data-access requirements, resource contributions
and provenance. It also declares the immutable recipient TCF vendor identity
and purposes. Do not duplicate recipient identity in operator settings or a
parallel metadata/provenance catalog. A manifest cannot grant privacy, fund
itself or qualify serving on a target.

### Discovery, typed settings and shared tests

Build-time discovery reads the committed bidder, enrichment, analytics and
General folders and
generates ordinary factory/definition/validation wiring joined into the
existing compiled catalog indexes, with explicit role/target eligibility.
Extend the config-owned build support for those role roots: today's bidder
scanner only scans `src/bidders` and is not already a provider scanner.
No provider requires an edited central source/registration list, handwritten
module-path import or runtime plugin loader. Keep the complete declaration
inventory and qualified serving membership distinct.

`auctioneer-config` continues owning the neutral model and shared settings
generator. As with bidder settings, `auctioneer-provider`'s build step uses that
role-specific config-owned renderer, emits concrete settings to `OUT_DIR`,
and includes them in the owning crate. Core composes those types through generic policy
declarations. Config/config-data must not depend upward on provider factories,
core or host SDKs; generated settings must not create a dependency cycle or a
second raw JSON model. Reuse suitable generator primitives, not the current
bidder-only renderer's hard-coded type/helper names unchanged. A settings-bearing
executable owner exposes an owner-level `validate_config` in `mod.rs`, forwarding a borrowed typed view's
semantic validation without constructing a provider, payload or credentials.

Migrate the existing capable `test_support::fake_bidder` and provide exactly
one capable `fake_enrichment`, `fake_analytics` and `fake_general` through the
same `test_support` API, enabled only through the provider owner's
`test-support` feature. Shared coordinator/privacy/transport tests reuse those
fakes and independent oracles, not real providers or per-test replacement
fakes. They exercise the actual sink, endpoint/credential selection and sealed
decode paths. Keep them outside serving discovery, without production manifests;
synthetic identities start `fake_`. Each real provider retains its own
protocol/conformance captures and generated hostile-input controls for every
untrusted decoder. Discovery does not replace those owner-local controls.

### Provider comparison

| Role | Trait | Manifest | Implementation folder | Discovery | Inputs | Outputs | Stage | Privacy check | Timing | Failure behavior |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Bidder | Existing `Bidder` | `bidder.toml` | `auctioneer-provider/src/bidders/<key>/`, migrated from `auctioneer-bidder` | Existing bidder discovery/index rules, relocated with their owner | Bidder-specific authorized request/settings; sealed response | Budgeted requests, bids, bounded errors | Existing bidder execution | Existing bidder/alias activity, regulatory and host ceiling | Existing auction cutoff and tmax rules, with the enrichment-only adjustment below | Existing bidder error/no-bid/partial-result semantics |
| Enrichment | Planned `EnrichmentProvider` | `enrichment.toml` | `auctioneer-provider/src/enrichment/<key>/` | Committed-folder generated role wiring into existing indexes | Authorized typed view/settings; sealed response | Budgeted requests and sealed typed patch | Exchange hook after privacy, before projection | `Rtd`, `enrichUfpd`, recipient vendor/purposes, applicable regulations and host ceiling | Original cutoff, module allowance and protected minimum bidder window | Discard uncommitted patch; continue with last authorized committed data |
| Analytics | Planned `AnalyticsProvider` | `analytics.toml` | `auctioneer-provider/src/analytics/<key>/` | Committed-folder generated role wiring into existing indexes | Funded authorized outcome summary/settings | Budgeted delivery plan and bounded status | After response completion under admitted host owner | `Analytics`, `reportAnalytics`, same resolved recipient decision and host ceiling | Finite total post-response deadline and host lifetime; no response wait | Best effort; release its owner; completed response remains unchanged |
| General | Planned stage-specific `GeneralModule` operations | `general.toml` | `auctioneer-provider/src/general/<key>/` | Committed-folder generated stage/role wiring into existing indexes | Authorized request facts or validated bid facts, never an unrestricted request | Typed keep/reject action and bounded classification | AuthorizedRequest guard or ValidatedBidderResponse filter, at declared stages only | `General`, declared applicable activity/category checks, regulatory decisions and host ceiling; no grant override | Original auction cutoff, qualified synchronous work and preserved bidder window; no added I/O | Fail closed for the affected request or bid, preserving independent valid siblings |


## Discovery, identity and activation

Every executable component is compiled into the artifact and has a stable
component type and name. Reuse the existing `Bidder`, `Rtd` and `Analytics`
privacy identities and component-name bounds. Enrichment uses `Rtd`. Existing
bidder keys and authoritative attribution retain their current rules except
for the explicit non-bidder shadow rejection below. Reject duplicate new-role
identities and names ambiguous under existing activity-rule matching.

Reject a host alias or request alias whose name Unicode-simple-folds equal to
any compiled non-bidder identity, including a disabled definition. Use the
existing activity evaluator's matching semantics, not a second normalization
scheme. A host collision rejects accepted-policy construction. A colliding
request alias refuses the entire request as `BadInput` at the existing input/
plan validation boundary, before protected module construction, credentials
or I/O; it is not silently dropped or downgraded to a warning. Do not fall back
to a host mapping for that name. Noncolliding aliases retain existing behavior.

A non-bidder definition declares its role, permitted stage set, linked feature and
target support, typed settings validator, required host capabilities, data
access and activity requirements, explicit TCF vendor identity and required
purposes, and resource contributions. The declaration describes requirements; it does not itself grant privacy permission, target
qualification or capacity. A component cannot select a different stage through
operator settings.

Extend the existing validated operator-policy path with ordered activation
lists for enrichment and analytics and ordered General lists per declared
stage. A definition has one role; its permitted stages are immutable manifest
facts. A General definition may support either or both admitted hook stages.
Within a stage, list order is execution order; no numeric priority or module
dependency graph is added. A duplicate in one stage, an undeclared stage, or
moving an RTD/analytics definition into General rejects policy acceptance. Reject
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

### Illustrative operator policy

This is a proposed typed extension of the same operator policy, not a second
configuration root or a format the current runtime already accepts. The
`modules` subtree has ordered role lists and role-specific typed settings maps.
Its `implementation`/`settings` tagging follows the existing generated bidder
settings pattern. All names and endpoint/reference values below are fictional;
they claim no linked or qualified production provider. #69 owns the concrete
model/schema validation and compatibility controls before the extension ships.

```toml
schema_version = 1

[modules]
enrichment = ["fake_context_a", "fake_context_b"]
analytics = ["fake_metrics_a"]

[modules.general]
authorized_request = ["fake_request_guard"]
validated_bidder_response = ["fake_bid_guard"]

[modules.general_settings.fake_request_guard]
implementation = "fake_request_guard"
[modules.general_settings.fake_request_guard.settings]
require_banner = true

[modules.general_settings.fake_bid_guard]
implementation = "fake_bid_guard"
[modules.general_settings.fake_bid_guard.settings]
blocked_domains = ["example.com"]

[modules.enrichment_settings.fake_context_a]
implementation = "fake_context_a"
[modules.enrichment_settings.fake_context_a.settings]
external_url = "https://example.com/context-a"
credentials_secret = "fake_context_a_credentials"

[modules.enrichment_settings.fake_context_b]
implementation = "fake_context_b"
[modules.enrichment_settings.fake_context_b.settings]
external_url = "https://example.com/context-b"

[modules.analytics_settings.fake_metrics_a]
implementation = "fake_metrics_a"
[modules.analytics_settings.fake_metrics_a.settings]
external_url = "https://example.com/analytics"
credentials_secret = "fake_metrics_credentials"
```

List order is invocation order within each role; the settings map does not
define execution order. `credentials_secret` is a bounded host-resolved
reference, never credential content or a new credential-store mechanism.
Settings must match the discovered implementation's generated type and
borrowed owner validator. Recipient identity/purposes come from its manifest,
not this operator example. Missing mandatory host support, qualification or
authorization still refuses activation/work; selecting a name grants none.

## Stages and typed data flow

| Stage | Permitted input | Permitted output and consumer |
| --- | --- | --- |
| Enrichment | A projected, privacy-authorized contextual view, typed settings and remaining funded allowance. No unrestricted request or host context. | A bounded typed patch for an approved first-party-data projection, or a fixed terminal status. Only its owning projection path applies it. |
| Bidder execution | Existing bidder-specific request/settings and bounded transport-response contracts. | Existing bidder requests, bids and errors. Its interface does not migrate to a non-bidder role. |
| Analytics, after response completion | An immutable bounded authorized summary of an accepted terminal outcome: outcome category, admitted/attempted/successful/failed bidder counts and elapsed duration. | A bounded delivery plan and fixed status. It cannot modify the result or make response completion wait. |
| General | A stage-specific authorized request-facts or validated-bid-facts view and typed settings, bounded before construction. | Typed keep/reject for that stage and a fixed bounded classification; no arbitrary mutation, new bid, winner override or I/O. |

Each non-bidder role has pure bounded preparation and, where needed, response
decoding around host-owned I/O. Inputs, outputs, settings and errors are typed.
Modules never receive a general SDK context, HTTP client, secret-store handle,
mutable auction object or unrestricted service collection. Concrete input and
patch types enumerate their fields; arbitrary JSON merges or field paths are
not valid implementations.

The exchange owns and invokes the enrichment hook after `resolve_privacy`
and before `materialize_per_bidder`. Core supplies the accepted module plan
and explicit host services through that port. This is a required extension
to the current single `run_auction` call, not an existing hook or a second
execution path. #69 selects the concrete Rust interface. Preserve admission,
normalization, alias selection, immutable auction-plan identity, denials,
sampling, caps and existing error/deadline precedence. No provider work moves
ahead of privacy resolution, and no second admission or auction plan is built.

The exchange resolves request privacy once. Its immutable, request-bound
recipient decisions, including the accepted host ceiling and policy view,
reach the post-response analytics handoff as a funded owned authorization
projection. It cannot borrow the original request beyond that request's
lifetime. Core does not resolve privacy again, use a later policy update to
widen permission, or pass raw consent to the analytics module. Bidder and
module disclosure remain enforced by their respective resolved decisions.

The enrichment write set contains only fields with an approved owning
projection and receiver-permission contract. It excludes request/impression
identities, bidder/alias selection, auction structure, consent, privacy
signals, account identity, credentials, limits and deadlines.
[#59](https://github.com/IABTechLab/auctioneer/issues/59),
[#81](https://github.com/IABTechLab/auctioneer/issues/81) and, for identity,
[#94](https://github.com/IABTechLab/auctioneer/issues/94) own the actual mapping.
Without that approved mapping, a real integration cannot activate the field.
Validate a complete patch before applying any part. Reject overlapping writes
unless the owning data contract defines their resolution. Order alone grants
no overwrite permission. Later modules and bidder projections see only fields
authorized for their own receiver, not every committed field.

Analytics covers accepted auctions, including valid no-bid outcomes and partial
bidder failures, after successful response completion. It adds no dispatch to
admission, normalization, pre-outcome errors or an abandoned/incomplete response.
Existing diagnostics still own those paths. Its initial view excludes bodies,
prices, markup, identifiers, cookies, raw consent, secrets, notification URLs
and bidder-private payloads. Broader fields require #86's reviewed permission
contract; framework activation grants none automatically.

### General hook contract

General is the fourth component family, distinct from RTD and analytics.
Its initial executable contract uses `Component::General` at two closed stages:

| Stage | Owner and ordering | Typed view | Permitted action |
| --- | --- | --- | --- |
| `AuthorizedRequest` | Exchange invokes after its single privacy resolution and existing denial/admission checks, before RTD enrichment and bidder projection. | A manifest-declared projection of already-normalized, authorized request facts and typed settings; no raw request, secrets or mutable plan. | Keep the request or return a bounded request rejection. No patch or bidder/account/consent/deadline mutation. |
| `ValidatedBidderResponse` | Exchange invokes after the owning bidder's sealed decode and normal bid validation, before winner/deal/tie selection. | Approved validated facts for that candidate and receiver, not another bidder's payload or an unrestricted creative/body. | Keep or reject that candidate with a fixed bounded classification; selection still belongs to the engine. |

Exchange must advance each completed sealed bidder response through its
normal decode/validation and configured General filters while other bidders
remain pending. Do not wait for the entire fanout batch and only then start
filtering at the original cutoff. Today's `BidderFanout::send_all` returns a
batch vector; #69 must extend that same fanout/progress boundary with bounded
per-completion delivery, rather than assuming the current API already provides
it or adding a second execution/transport path. Retain each permitted filtered
candidate under its existing funded owner through final selection/egress.
Preserve original plan/response indices and stable deal/tie ordering; arrival
order cannot become winner order. At cutoff, keep already-permitted candidates
without another network wait; unfinished required filters do not become grants.
This module-specific progress/control belongs to #69/#85 and does not block
generic #266 completion. No extra processing deadline or numerical reserve is
invented here.

`GeneralModule` supplies pure stage-specific `evaluate_request` and/or
`filter_response` operations. Input/action types are provider-owned neutral
types, not an untyped callback context. Exact Rust signatures remain #69's
implementation work. The immutable manifest declares supported stages and
access requirements; policy selects only those stages. Unknown stages or a
mandatory unsupported operation reject activation, without a silent no-op.

The first General contract deliberately covers local guards and candidate
filters. It adds no general network plan, credential lookup, raw-entrypoint
hook or arbitrary request/response rewriting. Such capabilities require an
explicit reviewed stage, privacy, data and timing extension; they cannot be
smuggled into RTD or a generic SDK callback. This is an executable General
contract, not a claim of every Prebid Server hook or external quality service.
For comparison, [Prebid Server modules](https://docs.prebid.org/prebid-server/developers/add-a-module.html)
use explicit stage signatures, including request and bid-response stages.

Resolve General's activity/category requirements, declared identity/purposes,
applicable regulatory checks and its recipient-specific host ceiling once with
the originating request. Refuse before constructing its protected view if
required authorization is absent or unevaluable. `Component::General` is not
an activity grant or a replacement privacy evaluator; a hook cannot widen a
bidder/module decision or manufacture an exemption. Approved data projections
are required even for a local guard. No extra activity name is invented.

General work and view/action storage use the same qualified host accounting
and original auction cutoff. The request guard's bounded synchronous work must
fit while preserving the validated minimum bidder window. If it cannot run
within that allowance, refuse the affected request rather than treating the
guard as passed. The response filter checks remaining deadline/work allowance
before each candidate. Error, invalid action or inability to complete rejects
the affected candidate; independently permitted, validated siblings remain
eligible. Never fabricate a successful check or rerun winner selection through
a separate reducer. Recheck after bounded synchronous work; deadlines cannot
preempt arbitrary Rust. This adds no General I/O or new outbound `tmax` rule:
only actually invoked enrichment selects the adjustment already specified.

Configured General guards/filters fail closed for their declared scope. Module
disablement preserves the original path, but a configured guard's failure is
not equivalent to disablement. Fixed bounded status/action outputs contain no
raw provider values, consent or identifiers. Result/failure ownership remains
funded through its actual terminal boundary. #69 owns these stage invocations
and owner-local controls; #85 exercises them with RTD, bidders and post-response
analytics on standalone and embedded bindings. No General-specific gate or
dependency is added to generic #266.

## Privacy and capability checks

Enrichment uses `Component::Rtd` and `enrichUfpd`; analytics uses
`Component::Analytics` and `reportAnalytics`. Reuse the shared activity
evaluator, but an absent activity rule is not sufficient authorization.
Each definition declares an evaluable recipient TCF vendor identity and
required purposes. `auctioneer-privacy` evaluates that recipient's applicable
vendor/purpose consent, CCPA/USNat opt-outs, COPPA and LMT restrictions, together
with category-specific transmission rules and a recipient-specific host ceiling.
The host ceiling addresses the non-bidder role/name/recipient; a bidder-name
lookup or another bidder's permission is not an implementation of that ceiling.
Applicable denials intersect; modules cannot override any of them. This extends
the current bidder-keyed evaluator rather than claiming it already supplies
these checks for non-bidder recipients. #69/#98 own its implementation controls.

Missing or unevaluable recipient identity, purposes, required regulatory facts
or the required host ceiling refuses the work. Embedded hosts that cannot
provide a recipient ceiling refuse the affected activation; they do not fall
back to activity-only permission. On GDPR-enforced traffic, no activity rules
and no vendor consent must deny before construction, credentials or dispatch.

Resolve permission before constructing projected input, patch workspace,
analytics summary/payload, looking up credentials or dispatching I/O. Only
already-funded fixed refusal bookkeeping can precede that gate. Do not build
prohibited data and redact it later. Analytics carries the same resolved
request decision into its post-response lifetime, without a second resolution.

Only declared capabilities are bound. Missing mandatory capabilities reject
activation; transient exhaustion produces the bounded request-level skip.
Analytics requires an explicit response-completion signal and bounded host
post-response execution, timing, transport and funding capabilities on each
adapter and embedded host. Compilation or a provider's separate API does not
prove that binding. Existing HTTPS/SSRF, destination, secret-reference and
body/response limits still apply; modules get no raw secrets or arbitrary I/O.

## Ordering, deadline and delivery ownership

Declared General request guards execute in per-stage order after privacy
resolution, followed by authorized serial RTD enrichment and existing bidder
execution/projection. Declared General candidate filters run after each
validated bidder response and before engine winner selection. The auction
result is then collected and its response completes before analytics starts. Analytics then executes serially
in configured order within the explicit post-response owner described below.
There is no module-parallel scheduler or analytics wait on the response path.

### Enrichment and the bidder window

Enrichment and bidder work retain the original auction cutoff and existing
host capacity domain. Each enrichment allowance is bounded by the remaining
auction time minus a policy-validated positive minimum bidder window. If that
window cannot be preserved, skip enrichment; never restart or extend time.
Recheck before every module dispatch and enforce the earlier stage cutoff.
#69 owns the reviewed numerical minimum and validation, not a value invented
by this prose change. Qualified synchronous work remains bounded; a timer is
not a promise to preempt arbitrary Rust execution.

If at least one authorized enrichment module was actually invoked, compute
outbound bidder `tmax` from the remaining original window at dispatch, within
the existing request/host/outer cutoff. Invocation includes a module that
returns failure, times out or supplies an invalid patch: its spent time cannot
be hidden. Merely configuring, denying or skipping a module does not count as
running enrichment. With no enrichment invocation, preserve today's verbatim
request/default bidder `tmax`, including its current host-cap behavior. No
positive window means no dispatch; rounding cannot advertise extra time.
Tests pair slow enrichment with a bidder responding inside its advertised
window, and separately prove the unchanged no-enrichment path.

### Host start, progress and generic completed-result handoff

Starting local work returns a pending operation without waiting for enrichment
or a completed auction, so unrelated providers/origin work can progress.
Enrichment I/O is inside that request-owned pending operation. The host must
drive it concurrently with unrelated work, not first poll it at collection:
eligible bidder dispatch follows enrichment completion rather than waiting
for origin work or collection. With no enrichment, preserve existing start
behavior. #69 owns the shared stage behavior and #85 verifies both standalone
and embedded execution, including fast enrichment during slow host work.

The generic host contract under #266 remains nonblocking start and collection
of a completed result at the original cutoff while other local work is
suspended, without another network wait or repeat execution. The result's
funded owner survives collection through final egress and releases exactly
once. The current public `PreparedAuction::run()` returns `CompletedAuction`
only when its future returns; there is no public snapshot/finalize API to
assume. Its generic correction stays with #266. Module-specific instances and
the older launch-at-start wording's enrichment refinement stay with #69/#85,
including #85's embedded run on the Fastly binding. #266 can complete without
waiting for #69 or any module-specific control; no new dependency edge is added.
These are ordinary implementation acceptance, not planning-merge prerequisites.

### Post-response analytics owner

Analytics starts only after the host signals successful auction-response
egress completion. That signal is the host's defined completion boundary,
not a claim about when the remote client receives bytes. This follows the
pinned Prebid Server handler's response-before-analytics ordering. Response
collection and egress never await analytics preparation, provider I/O or its
allowance. If response completion never occurs, do not start analytics.

The host owns a separately funded, bounded post-response operation. Before
the result's storage is released, the response owner hands off only the
already-authorized minimal summary facts and owned authorization projection
into that operation's reserved storage. This bounded bookkeeping invokes no
module or transport and cannot retain the full result, request or borrowed
request SDK context. Analytics callbacks and delivery run only after the
completion signal. The analytics owner funds those facts, payload construction,
decode/transport retention and cleanup until its own terminal boundary; it
does not borrow storage released with the auction result at egress.

Admission and the handoff must use the existing qualified host resource and
capacity accounting, with explicit reservations and overlapping lifetimes.
Do not create another pool, assume spare original-auction funding, add standalone
totals as a fit proof or change a ceiling. If the selected host cannot fund
and bind this owner within the accepted envelope, refuse analytics activation.
Transient lack of available qualified capacity skips analytics without delaying
or changing the response. #69 owns the shared handoff and #85 its composed
acceptance; real delivery and recipient controls remain #86/#98. None of these
module-specific controls is added to #266.

The expired auction deadline does not become analytics' deadline. The host
admits a validated finite total post-response allowance and derives one checked
absolute deadline from response completion, capped by its post-response lifetime.
Per-module allowances can only shorten that deadline; serial modules do not
reset it. Expiry, missing productive timing, host shutdown or abandonment
prevents further construction, secret work and dispatch and releases the owner
exactly once. Mandatory missing capabilities reject activation. Values and
funding derivation are #69's reviewed implementation work; this contract chooses
no new number. Analytics is best effort, with no retry or durable queue, and
its failure cannot change a response already completed.

### Abandonment and protocol events

Abandonment ends guest-side module work and releases its retained buffers,
reservations and transport capacity exactly once. It prevents further dispatch;
it does not promise backend cancellation or that a provider never received an
already-dispatched request. Enrichment cannot survive its auction's abandonment.
Analytics survives response completion only under its admitted host-owned
post-response lifetime and is abandoned at that lifetime's terminal boundary.
Do not retain borrowed request services after their scope ends. Delegate any
role-aware transport port to the same host security and capacity owners, not
fake bidder identities, another client, credential store or execution path.

Win, billing and loss notices remain governed by their separate OpenRTB events.
This analytics lifetime implements no event queue or notification delivery.
A later supported event request has its own admitted host-owned authorization,
funding and lifetime. See the
[OpenRTB 2.6 Bid object](https://github.com/InteractiveAdvertisingBureau/openrtb2.x/blob/main/2.6.md#423---object-bid)
and [implementation notes](https://github.com/InteractiveAdvertisingBureau/openrtb2.x/blob/main/implementation.md#72---impression-expiration).

## Failure, state and resource isolation

All three non-bidder roles are optional to enable. Invalid configuration fails
policy acceptance. A configured General guard/filter fails closed for its
declared request/candidate scope; the rule below for continuing after RTD or
analytics failure does not turn a General failure into an allow.
At runtime, denial, unavailable capacity, timeout, invalid output or a returned
module/transport error records a bounded terminal status and discards that
module's uncommitted output. An enrichment failure continues with the last
committed authorized data. An analytics failure leaves the auction outcome
unchanged. Failure cannot become a fabricated bidder success, another
component's error or permission to bypass policy.

Auction abandonment stops request-scoped RTD and General work and releases
their owners.
Post-response analytics terminates under its own admitted deadline/abandonment
contract. Each terminal path relinquishes guest-side buffers and capacity
exactly once; backend cancellation or nonreceipt is not promised. Synchronous
module work is bounded by its qualified input/work contract; there is no claim that a deadline can preempt arbitrary
Rust execution. Compiled module code remains trusted code. Rust panics retain
the target's actual panic behavior; this design promises neither a sandbox
nor portable panic recovery.

Shared module definitions and accepted settings are immutable and borrowed
where possible. Request-scoped RTD/General and bounded post-response analytics
each have explicit funded owners for views, plans, response/decode scratch, patches, payloads and
statuses. Include the authorization/summary handoff and overlapping owners.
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
   Invalid settings, duplicate ordering and mandatory capability combinations
   fail policy construction. Host aliases colliding under Unicode simple fold
   with any compiled non-bidder name, including a disabled definition, reject
   policy; colliding request aliases return whole-request `BadInput` before
   protected work. Include noncolliding positive controls and mixed-case/fold
   cases. #69/#85 own the identity controls.
2. Two independent hosts and a policy update cannot leak settings, credentials,
   state or output. Analytics retains the originating request's resolved
   decision and accepted policy view through its own lifetime, without resolving
   again or widening permission after an update.
3. Under GDPR enforcement, no activity rules and no recipient vendor consent
   produce no input/summary/payload construction, credential lookup or dispatch.
   Independently vary vendor/purpose permission, US opt-outs, COPPA, LMT and the
   recipient host ceiling. Missing identity or required facts deny. Positive
   controls prove authorized, funded construction and dispatch actually occur.
   #69 and #98 carry this requirement for both new roles.
4. Permitted ordered enrichment reaches only authorized receiver projections.
   Invalid, overlapping or protected-field writes apply no partial patch;
   existing selection, privacy and attribution remain intact. The exchange
   invokes the hook between its one privacy resolution and bidder projection.
5. Analytics invocation and I/O begin strictly after response completion.
   Failure, refusal, exhaustion and missing post-response support do not alter
   valid results or add delivery to excluded failure paths. Prove the minimal
   summary/authorization is funded by its own bounded owner after result storage
   releases at egress; no full result or borrowed request context is retained.
   #69 owns common behavior, #85 composed execution, and #86/#98 real delivery
   and recipient acceptance. There is no analytics-pending auction-cutoff case.
6. Enrichment respects the original deadline. Post-response analytics respects
   its admitted total deadline and host lifetime. Expiry, unavailable productive
   timing and abandonment prevent later dispatch; every owner releases exactly
   once across success, errors and drop. Test response abandonment before
   completion, and analytics timeout/abandonment after completion. Assert guest
   cleanup and no further dispatch, not vendor nonreceipt. Separate result-egress
   and analytics terminal release without adding module cases to #266.
7. The host drives pending enrichment concurrently with unrelated work. With
   slow origin work and fast enrichment, bidder dispatch follows enrichment
   completion before origin completion or collection. A suspended enrichment
   cannot block unrelated work. #69/#85 include the embedded Fastly binding.
8. Slow enrichment leaves the validated minimum bidder window or is skipped.
   A bidder responding within its remaining-time advertised `tmax` is admitted
   when otherwise valid and within the original cutoff. Disabled, denied and
   skipped enrichment retain verbatim `tmax`; an invoked failing module still
   reduces it. #69/#85 independently exercise those branches and expiry edges.
9. Unit tests stay beside their owner; conformance uses capable fake bidders,
   enrichment and analytics with independent oracles and nonzero dispatch
   controls. Keep resource measurements isolated by process/allocator and retain
   existing workloads. Real bidders are not shared-infrastructure test support.
10. Standalone and embedded adapters use the same coordinator and privacy
    policy. Execute target-specific runtime, transport and resource controls on
    actual artifacts; report compilation separately. New untrusted decoders
    include generated hostile-input controls. Unsupported post-response hosts
    reject analytics activation without disabling otherwise eligible bidders.
11. Record repeatable baseline/all-disabled and authorized/denied-enrichment
    hot-path measurements. With analytics enabled, prove response latency is
    unchanged by analytics execution or provider delay; measure the bounded
    handoff and post-response processing/storage cost separately. Preserve
    measurement isolation. Observations are not upper bounds or fit proofs.

12. Under #69, add one provider of each new role using only its committed
    provider folder/manifest and existing common dependencies. Build discovery
    emits its definition, role factory and typed settings/validation wiring
    without editing a central list or adding a per-provider Cargo test target.
    Verify complete declarations, target/feature membership, unknown identities
    and settings refusal with an independent oracle. Shared controls use the
    feature-gated role fakes; provider-local conformance still exercises the
    actual newly discovered implementation and every decoder's generated inputs.
    For the bidder-owner migration, independently compare complete before/after
    bidder identities, captures, generated settings, public trait behavior,
    required-feature test populations and actual dispatch. Update consuming
    workspace/host imports and source receipts together; rename success is not
    evidence that coverage or behavior survived.

13. #69 adds a General provider by its folder/manifest alone and exercises
    every declared stage through generated wiring. With an independent oracle,
    a denied request guard produces no bidder dispatch, a permitted guard has
    a positive dispatch control, and rejecting one present validated candidate
    preserves an independently valid sibling through normal engine selection.
    Cover unauthorized view construction, disabled and unknown stages, invalid
    actions, resource/deadline exhaustion and exact-once cleanup. Prove a General
    definition cannot activate RTD/analytics stages, transport or secret access,
    or widen a privacy decision. Use the single feature-gated `fake_general` for
    shared composition; retain each real General provider's own conformance.
    With a fast valid bidder and a sibling suspended through cutoff, prove
    decode/validation/filtering of the fast candidate completes while the
    sibling is still pending, and that candidate survives normal selection at
    cutoff. Vary completion order independently while preserving plan/tie
    ordering; an unfinished required filter cannot admit an unfiltered bid.

## Roadmap alignment and the 50-bidder goal

GitHub remains the backlog of record. The following are proposed scope updates
for review, not an additional local status tracker or applied GitHub changes.

| Existing owner | Alignment |
| --- | --- |
| #43 → #69 → #85 under #22 | Adopt the four-family provider contract and coordinated bidder-owner migration; implement funded role/stage-specific behavior, then composed representative acceptance. Preserve the native dependency chain. |
| [#266](https://github.com/IABTechLab/auctioneer/issues/266) | Keep the generic nonblocking start, completed-result retention at the original cutoff beside any suspended local work, and funded exact-once egress ownership. Its closure does not wait for #69 or module-specific controls. #69/#85 own the module instances and embedded verification using this binding; no native dependency is added. |
| #86 → #98 under #23, with #86 depending on #69 | Select real analytics integrations and approve their payload/delivery requirements, then enforce and accept `reportAnalytics` behavior. Metrics #44 → #70 can proceed independently. |
| #59 → #81 and applicable identity/privacy issues | Own actual enrichment field semantics and receiver permissions. The framework does not authorize new data merges. |
| A selected RTD integration under #22 | Search again before creating a scoped child for a concrete integration and approved mapping. Existing generic hooks work does not constitute a reviewed real RTD connector. |
| [#11](https://github.com/IABTechLab/auctioneer/issues/11) | Own the total 50-canonical-bidder target, cumulative evidence and later reviewed smaller-wave manifests. Stay open until 50 canonical bidders pass both-path acceptance; finishing #117 alone cannot close it. |
| [#113](https://github.com/IABTechLab/auctioneer/issues/113) → [#115](https://github.com/IABTechLab/auctioneer/issues/115) → [#116](https://github.com/IABTechLab/auctioneer/issues/116) → [#117](https://github.com/IABTechLab/auctioneer/issues/117) | Freeze, implement, accept and roll out the finite initial post-pilot wave only. Do not freeze the whole remaining roster in #113 or expand its downstream all-frozen-family gates into one 50-bidder wave. Preserve #108's pilot and #91's embedded-equivalence prerequisite. |
| Later waves under #11 | Each has its own ranked, demand-reviewed manifest and separately authorized implementation/acceptance/rollout children before execution. #11 retains aggregate ownership; this #43 delivery creates none of those issues or manifests. Initial-wave #115-#117 are not silently reused as later-wave tickets. |
| [#25](https://github.com/IABTechLab/auctioneer/issues/25) / [#118](https://github.com/IABTechLab/auctioneer/issues/118)-[#121](https://github.com/IABTechLab/auctioneer/issues/121) | Residual full-catalog work retains its existing scope, priority and #117-to-#118 dependency. It is not reassigned to deliver the next smaller waves or reprioritized ahead of foundations/video by this contract. |

The default candidate order for the initial #113 wave and every later wave is
the [Prebid Insights Dashboard](https://prebid.org/prebid-insights-dashboard/)
ranking. Each reviewed manifest records a dated rendered/exported snapshot,
including its view, metric, filters/time range and retained snapshot reference;
a plain page fetch is not a ranking. Map each entry to its canonical Prebid
Server adapter in the pinned source catalog and record entries skipped because
they have no such adapter. Publisher demand and pilot findings may add or
reorder candidates only with a recorded reason in that manifest. This expressly
amends the roadmap/#11 prohibition on popularity ranking for this 50-bidder
target; it does not invent a roster or reprioritize residual #25 work. The
initial wave uses this same default order with documented demand/pilot overrides.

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

No concrete vendor roster, provider payload, numerical module reserve, new issue or
project-field value is invented by this design. Those decisions belong to
their named downstream owners and must pass their applicable review before
activation. The immediate deliverable is the #43 contract and its reviewed
delivery plan; runtime changes follow in their own approved implementation
cycle.
