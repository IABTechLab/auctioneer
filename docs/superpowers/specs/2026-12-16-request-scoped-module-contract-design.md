# Module lifecycle and isolation contract

Date: 2026-12-16

Issue: [#43](https://github.com/IABTechLab/auctioneer/issues/43), under
[Hooks and Modules #22](https://github.com/IABTechLab/auctioneer/issues/22).

Status: Contract correction and runtime implementation in PR #287. The
maintainer explicitly requested the implementation in this same PR on
2026-12-18. This authorization does not claim module support has shipped or
waive source receipts, funding, target acceptance or review.

Amendment, 2026-12-18: after #282's post-merge review, the maintainer directed
one combined PR for these planning corrections and #43's documentation
implementation. Review the corrected contract, plan and roadmap adoption
together before merging; do not split this correction into a second spec.
The maintainer confirmed isolated test-only fake discovery, a pre-construction
enrichment `tmax` calculation with a reviewed construction/credential allowance
and dispatch fence, and the shared protected bidder window with deadline-first,
fail-closed General outcomes. This approves the planning direction, not numeric
allowances, runtime changes or the future four-seam #268 receipt amendment.
The initial combined-PR exception covered documentation delivery only. The
later maintainer instructions, "we should do implementation here too" and
"can you start implementation in the same PR", expand #287 to include #69's
runtime work. Keep the owner migration as its first isolated, behavior-preserving
code commit rather than a separate PR. This supersedes the separate-PR
sequencing below, not its preservation controls or the four-seam #268 receipt,
numeric funding, host acceptance and current-head review requirements. Do not
close #69 on a rename or staged interface alone.

## Purpose and delivery boundary

Auctioneer needs a consistent way to author and operate bidders, RTD/enrichment,
analytics and General hook modules. The common contract covers discovery,
activation, ordering, typed data access, privacy, resource ownership and
cancellation. Each role keeps an interface suited to its work. The existing
`Bidder` trait and bidder manifests remain the bidder protocol contract.

Issue #43 delivers the lifecycle and isolation specification. Runtime wiring
belongs to [#69](https://github.com/IABTechLab/auctioneer/issues/69), implemented
in the same PR under the later maintainer direction, followed by
representative composed acceptance in
[#85](https://github.com/IABTechLab/auctioneer/issues/85). Each implementation
still ships its own unit, failure, resource and privacy controls; #85 cannot
defer those checks. Analytics integrations and their acceptance remain owned
by [#86](https://github.com/IABTechLab/auctioneer/issues/86) and
[#98](https://github.com/IABTechLab/auctioneer/issues/98).

Host start, completed-result retention and cancellation guarantees are
mandatory acceptance for #69's implementation in this PR, not a separate
planning approval. #69 delivers the shared lifecycle, #85 verifies composed
behavior, and
[#266](https://github.com/IABTechLab/auctioneer/issues/266) owns the selected
Fastly host's shared start/completion/cutoff contract. #85 and #266 may land
separately; #69's applicable shared behavior and implementation acceptance
must pass before this PR merges or enables modules. Do not add a separate planning approval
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
also an executable family, with the PBS-mapped typed stages below;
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
| `auctioneer-provider` (migrated from `auctioneer-bidder` in this PR) | One pure implementation owner for bidders, RTD/enrichment, analytics and General hooks, retaining the bidder protocol contract while moving its crate/import paths together with consumers. Own role traits, discovered implementations and emitted concrete settings; no async/I/O/EdgeZero dependency. |
| `auctioneer-config` | Pure configuration models, declarations, validation and build support; no engine, host SDK or configuration-loader dependency. |
| `auctioneer-config-data` | Compiled neutral product data and existing build ownership; no operator-specific module selection baked into the binary. |
| `auctioneer-privacy` | Own the activity evaluator and explicit recipient vendor/purpose, regulatory and host-ceiling evaluation for `Rtd`/`Analytics`; own General's activity, independent regulatory and role/name host-ceiling evaluation without inventing a vendor. Extend the current bidder-keyed `HostRestrictionSource` composition for these roles in this owner, not in a second exchange policy or bidder-name lookup. Activity allowance is not a regulatory grant. |
| `auctioneer-core` | Supply the accepted module plan and explicit host services; compose funded request and post-response handoffs without a second auction path or policy resolver. |
| `auctioneer-exchange` | Own enrichment-hook invocation between privacy resolution and bidder projection and every supported General stage invocation; export the same request-bound resolved authorization to analytics. Consume privacy-owned decisions rather than adding a second evaluator. Preserve existing error, disclosure and deadline precedence. |
| Runtime and adapters | Resource derivation and host transport, timers, credentials and provider lifecycle bindings; retain their current owners. |

#69 migrates the existing `auctioneer-bidder` crate into one pure
`auctioneer-provider` owner for all four families: bidders, RTD/enrichment,
analytics and General hooks. Rename/move
that existing implementation owner rather than introducing a parallel bidder
framework. Preserve the `Bidder` trait's semantics and its existing bidder
folder/discovery/test contracts; enrichment, analytics and General retain
separate role contracts. The crate import path deliberately changes in the
coordinated runtime migration within #287. This is one existing crate renamed,
not an additional implementation owner or a compatibility facade.

## Provider code structure

The [current bidder implementation rules](https://github.com/IABTechLab/auctioneer/blob/675b8f4b16f685bb557596ee5ca52d466f2c5bd9/crates/auctioneer-bidder/src/bidders/README.md)
are the structural reference. Preserve that guide with the migrated owner and
update active workspace references during #69. The pure, synchronous
`GeneralModule` operations are declared in `auctioneer-provider`;
`EnrichmentProvider` and `AnalyticsProvider` are implemented in that owner.
Like `Bidder`,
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

The migration is the first isolated **rename-only code commit** under #69 in
#287, as directed by the 2026-12-18 runtime-scope amendment. Verify it before
layering module semantics onto that owner. It moves the existing bidder-owned
code, settings exports, budgeted sinks, sealed types, generated wiring, captures
and `test_support::fake_bidder`; it adds no module implementation, behavior,
feature or general refactor. That checkpoint references #69 without closing it.
Preserve all assertions, feature/target membership and discovered bidder/test
populations; a rename cannot retire a bidder or silently skip its tests.

Inventory these consumer classes against that PR's exact main baseline rather
than copying today's occurrence counts:

| Consumer | Required coordinated change / invariant |
| --- | --- |
| Workspace manifests, lock, Rust imports, build/codegen/discovery roots and generated includes | Rename the existing owner and dependency paths atomically; no compatibility facade, second bidder owner or handwritten registry. |
| `.gitattributes` | Move every bidder-root byte/whitespace attribute rule. Compare effective attributes before/after for the complete retained fixture/schema/manifest inventory, not only APS's existing check. |
| `crates/auctioneer-cli/src/maintenance/reference/captures.json` and integrity readers | Relocate current path keys while preserving each captured payload's byte count and SHA-256; do not regenerate or repin captures to hide drift. |
| `scripts/raw-json-fixtures.allow`, `.prettierignore`, `test.yml`, `format.yml`, workflow scripts | Update all owner-path/package selections and counts without dropping exemptions, checks, feature lanes or dispatch. |
| CLI bidder/evidence/conformance, maintenance/reference and qualification preparation | Audit `bidders/{mod.rs,check.rs,evidence/mod.rs,evidence/conformance/runner.rs}`, `maintenance/reference/integrity.rs` and `qualification/harness/providers/preparation.rs`, plus all other discovered current consumers. Update roots, package names and generated/source identity bindings together. |
| Config build support | Update `bidder_discovery.rs` and `schema_staging_build.rs` roots, compiler-probe includes and all additional discovered owner paths without changing the scanner's bidder semantics in this PR. |
| Units, conformance, source-proof and allocation/compiler probes | Preserve independent expectations and exact before/after case/feature/dispatch populations. Refresh current source/path identities as new artifacts; old certification is not qualification of a renamed artifact. |
| Documentation and attribution | Update current guidance/links; retain dated evidence records and external payloads byte-for-byte as history. Do not add legacy path readers or rewrite past evidence to look current. |
| Actual embedding host consumers | Coordinate pin/import/source/feature compatibility receipts against the same immutable renamed source. The Trusted Server owners implement their own consumer changes. |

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
operations. #69 implements these role contracts and compatible bounded
primitives in the pure provider owner. General operations
return stage-specific typed changes or rejection decisions with no transport
plan; their closed write sets and timing follow below.

### Per-provider source ownership

```text
crates/auctioneer-provider/src/
  bidders/<key>/          # complete existing layout follows the linked bidder README
  enrichment/<key>/
    enrichment.toml
    parameters.json       # only when there is an actual parameter schema
    mod.rs                # compact factory, trait wiring, config adapter
    request.rs            # budgeted construction and inline unit tests
    response.rs           # sealed decoding/typed patch and inline unit tests
    config.rs             # optional borrowed semantic validation
    fixtures/             # actual owner-local protocol captures, when needed
    tests/conformance.rs  # provider-owned conformance, not ordinary unit tests
    tests/allocation_conformance.rs  # when construction/retention is budget-relevant
    tests/response_conformance.rs    # when a response decoder exists
    tests/schema/         # actual parameter-schema controls, when applicable
  analytics/<key>/
    analytics.toml
    parameters.json       # only when there is an actual parameter schema
    mod.rs                # compact factory, trait wiring, config adapter
    delivery.rs           # bounded plan construction and inline unit tests
    config.rs             # optional borrowed semantic validation
    fixtures/             # actual owner-local captures, when needed
    tests/conformance.rs  # provider-owned conformance
    tests/allocation_conformance.rs  # budget-relevant plan/handoff storage
    tests/response_conformance.rs    # only for actual acknowledgement decoding
    tests/schema/         # only for an actual parameter schema
  general/<key>/
    general.toml          # role/stages, definition, settings and provenance owner
    mod.rs                # compact factory and GeneralModule stage wiring
    hook.rs               # typed stage actions/changes and inline unit tests
    config.rs             # optional borrowed semantic validation
    parameters.json       # only when an actual schema exists
    fixtures/             # owner-local captures, when needed
    tests/conformance.rs
    tests/allocation_conformance.rs  # budget-relevant views/changes/state
    tests/response_conformance.rs    # typed response-stage behavior, when declared
    tests/schema/         # only for an actual parameter schema
  test_support/
    fake_general/         # one capable fake covering all supported General stages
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
and provenance. I/O-bearing enrichment/analytics manifests also declare the
immutable recipient TCF vendor identity and purposes. Local-only General
declares data access and stages, not an invented recipient vendor. Do not
duplicate recipient identity in operator settings or a
parallel metadata/provenance catalog. A manifest cannot grant privacy, fund
itself or qualify serving on a target.

For module manifests, `[endpoint.fields]` is reserved declaration metadata:
discovery validates its syntax, but this version neither expands it nor uses
it to select a transport destination. Authors must not rely on those fields.
The owner's typed `configured_endpoint` remains the sole destination resolver;
any future placeholder support needs a reviewed implementation of that same
resolver boundary, not an alternate endpoint path.

Configuration/transport coherence correction, 2026-12-29: for every enabled
enrichment or analytics owner, generated semantic admission calls the pure
typed endpoint resolver after owner validation and requires its returned
literal to equal the URL parser's canonical spelling. A safe but noncanonical
literal fails with the fixed role field and `noncanonical_endpoint` reason
before any factory or request construction. No silent normalization occurs.
Inactive supplied settings retain their existing syntax/owner validation;
canonical transport spelling becomes mandatory on activation. The shared
bidder `ConfiguredEndpoint::new` acceptance and returned bytes stay unchanged.
The endpoint resolver is also callable for this pure authoring validation;
runtime resolution retains its authorization/funding prerequisites and neither
use permits secrets, host queries, provider construction or I/O.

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
decode paths. Keep them outside serving discovery and production manifests;
synthetic identities start `fake_`. Under the existing `test-support`/harness
features, #69 extends the current synthetic-root harness pattern to factory
and settings discovery. Test-only role manifests live alongside those same
canonical fake owners under `test_support/`, not in production role roots.
The same scanner/renderers emit an isolated harness catalog available only
through test support. Never union it into serving indexes, even in a build
that enables test support; normal policy acceptance still refuses fake names.
Ordinary builds neither scan nor link that catalog. Prove those exclusions
as well as positive generated factory/settings wiring in existing test owners;
do not add a real provider, duplicate fake or per-provider Cargo target for
this control. Each real provider retains its own
protocol/conformance captures and generated hostile-input controls for every
untrusted decoder. Discovery does not replace those owner-local controls.

Canonical General fixture detail, 2026-12-19: `fake_general` has one test-only
manifest beside its implementation and request-local borrowed callback controls
for the five actual typed hook/action interfaces. It owns no process-global
program or host service; controls cannot introduce raw request/response access.
Its settings-free factory and semantic callback may be generic so the same
canonical implementation instantiates to an isolated catalog's empty generated
settings, without requiring a fake entry in serving settings. This is not a
generic-settings pattern for real settings-bearing providers. No-control noops
are test defaults only, not proof that a real required hook ran. Positive
controls must observe invocation, original view identity and nonempty effects
under valid scopes; independent errors must survive unchanged. The normal
serving catalog and policy must still refuse this identity with test support
enabled. The standalone fixture is not its still-required generated catalog,
engine stage implementation, qualification or funding receipt.

Test-only multi-owner exception, corrected 2026-12-21 Pacific: the isolated
synthetic-root harness may declare three distinct immutable definitions over
the one canonical implementation: `fake_general_reader`,
`fake_general_writer` and `fake_general_receiver_writer`. The reader declares
the protected requirements under test and no blocking writes. Fix its processed
stage to required `user_id` plus optional-exact `device_ipv4`, and its receiver
stage to required-exact `device_ipv4`; the full matrix is inline builder-unit
coverage, not more manifests. The second
declares processed-stage blocking writes plus `bidder_request` with
`may_add_blocking = false`, with no protected requirements; its receiver stage
can keep or return `RejectReceiver`, but never write. That same writer also
declares all three response stages with no facts and `may_add_blocking = false`.
The third declares receiver-stage blocking writes, with no protected
requirements. The leak tests use the first pair; the pre-construction refusal
test uses the reader and the third descriptor. Never mutate a descriptor or
add receiver-write capability to the leak-test writer between invocations.
The descriptors' stage maps and explicit write flags use the reviewed
declaration below; they are test data, not aliases or named serving instances.
The child additionally admits immutable `fake_analytics_recipient` and
`fake_enrichment_recipient` definitions. These distinct keys never duplicate
the canonical `test_support` manifests' `fake_analytics`/`fake_enrichment`
identities. Each child forwarder converts its own concrete generated settings
to the canonical fake's borrowed `FakeAnalyticsSettingsView` or
`FakeEnrichmentSettingsView`, plus its closed owned request-local program,
then calls `create_analytics_with_program` or `create_enrichment_with_program`.
The canonical fake owns those explicit test-only APIs and semantic validators;
do not pass another catalog's generated type, use raw settings maps or add
another implementation. Analytics declares optional `ufpd` and `precise_geo`,
with `transaction_ids = omit`. Enrichment is the contextual,
no-protected-input fake with all data-access classes omitted.
These two recipients exercise the representative ID-ceiling and host-fetch
cases. The full declaration/per-fact matrix uses inline privacy units, not
extra immutable catalogs or mutated descriptors.

Both child recipients declare vendor ID 8, consent purposes `[1]`, no
legitimate-interest purposes and special features `[1]`. Their consent is
the committed `auctioneer-privacy/tests/data/tcf_v2/valid_full_consent.txt`.
The new copied-core module, not the unchanged older settings cases, owns a
matching `GvlStore::for_test`/`Gcl::for_test` fixture following exchange's
`tests/auction_support::consent_authorities`: GVL specification 3, the parsed
consent's vendor-list version, vendor 8 with purposes 1 through 10 and SF1,
and a live matching CMP record. Hold authorization time at
2026-08-29T12:00:00Z and GCL expiry at 2027-01-01T00:00:00Z. Supply those
stores through actual `AuctionServices.gvl_store`/`gcl` and direct-exchange
context arguments; `GvlStore::baked()` cannot stand in for them. Copy only
that data fixture into the new child's test module through the existing
fixture-copy helper. This preparation copy is outside `prepare_workspace`'s
local `SOURCE_LIMIT` counter; do not claim that counter measures it. Preserve
the existing child scratch/output/time guards and all original source-copy
checks. Use ordinary test-support APIs, not Rust
source imports or changes to the original 32 cases/resource oracles.
For the SF1-only pair use privacy's existing test-support `valid_core_spec`,
`encode_core` and `with_minimal_dv`: set purposes 1 through 11, vendor-consent
range 1 through 6000 and SF1 `[1]`, assert byte equality of the encoded
positive with the committed fixture, then clear only `special_feature_optins`
for the negative. Do not mutate a resolved effective grant to model this case.

Set General's representative fixtures explicitly, not through host defaults:
request `regs.gdpr = 1`, `host.gdpr.enabled = true`,
`host.gdpr.tcf2.enabled = true`, account GDPR enabled is Unset with no
purpose/SF1 overrides or basic-enforcement entries. Purpose 2 uses Full with
`enforce_purpose = Disabled` and `enforce_vendors = Disabled`, and SF1 is
Enabled. Use the child's already discovered `fake_wire_base` definition
(`fake_integer_probe` implementation), with its existing generated
`fake_wire_parent`/`fake_wire_leaf` aliases, not the old direct-exchange
helper's hand-registered `fake_fx`. Explicitly enable that base in the new
test policy and provide its existing valid typed settings. It has no
configured GVL ID; it is admitted because
Purpose 2 is unenforced, not because vendor 0 passed a full vendor check.
Set only its SF1 `vendor_exceptions` entry to `fake_wire_base`, so receiver-stage
exact geo is permitted too. That bidder exception must not apply to local
General or either module recipient. Keep all non-tested activities/host
ceilings permissive and user SF1 opted in. The named no-bidder-consent
positive clears only the encoded bidder vendor-consent set while retaining
usable user consent/SF1; assert the resolved bidder ID is 0 and admission
succeeds before checking the local General view. The other recipient/SF1
pairs retain vendor-8 consent and enforce SF1 for that recipient without
exceptions/basic downgrade. These are test policy inputs, not new defaults.

Name the build route, rather than assuming the scanner resolves one key to
another source folder: the existing provider `generated_settings` target uses
`BuildWorkspace::with_prepared_crates` to prepare its
isolated child source root, including the unchanged exchange/privacy source
closure. Generate each synthetic `src/general/<key>/mod.rs` forwarder with
`quote!`, validate it with `syn::parse2`, and write its fixture manifest before
the child's existing build step runs the same scanner/settings/factory
renderers. Each forwarder imports the canonical fake through its ordinary
crate API and exposes normal owner-typed factory/validation signatures.
Generated source wiring is permitted; handwritten `#[path]`, `include!`,
source copies, a manifest implementation-path alias and a handwritten factory
table are not. The canonical fake retains its one adjacent manifest; the
additional manifests exist only in the disposable synthetic child input.
This is a narrow exception to the normal `test_support/`-root rule above:
the child may generate the three General and two recipient fixtures under
its own `src/{general,analytics,enrichment}/` solely to exercise
the normal serving scanner and admission. Refusal outside that child is by
absence from the normal catalog, not a special `fake_` name blacklist. The
same names are deliberately admitted inside the child after the real module
cutover and all normal gates; do not bypass core admission to admit them.
The normal source root, serving indexes and test-support builds never scan
or link those synthetic definitions. Prove all five names fail normal
serving discovery/admission with and without test support, independently of
positive construction in the isolated child.

The child provider uses its normal `crate::module_settings` namespace and
`GeneralRegistration` type, all generated from that child's synthetic input.
Do not ask an unchanged renderer with hard-coded settings paths to emit a
second namespaced map in the ordinary library. Use the existing copied-core-test route below so core, exchange and provider
all compile against that child's exact source/lock/features; outer-workspace
rlibs, another catalog's settings and cross-library type casts cannot substitute.
Keep the existing child source/output/scratch/deadline bounds and offline
lock verification unchanged. The synthetic library is test input, never a
serving publication or an alternate loader.

The instance-control seam is test-only
`test_support::fake_general::create_general_with_program`: a forwarder converts
its own borrowed generated settings into a closed, owned `FakeGeneralProgram`
and calls that canonical constructor through the normal generated factory.
The program contains only bounded typed test actions, including conditional
exclusion of one checked original index or receiver rejection. Closed
predicates are `Always`, `Absent`, `Present` and `PresentWithPrecision` over
one named `GeneralFact`; precision predicates are valid only for geo/IP.
The required-fact denial uses `Always` rejection both for its permitted
positive (receiver rejected) and its denied negative (receiver dispatched,
case-(c) warning). Change only the host geo ceiling between them, so wrongful
invocation with an omitted fact also fails. Hold the processed-stage program
at the same no-op in this receiver-stage pair. Keep a separate
`PresentWithPrecision(Exact)` positive and optional-exact/coarse pair;
those do not substitute for the `Always` positive. Do not infer non-invocation
from an engine warning alone; no alternate invoke-sentinel program is needed.
Response programs use the existing raw/aggregate subset actions, fixed
callback-error/ignored-taint controls and final-observation predicates over
the typed selected-candidate count. Final has no action or veto: a mismatched
expectation returns a fixed callback error, while matching facts return unit.
Independently vary actual facts and the closed expectations so a no-op final
callback cannot satisfy both controls. No protected-derived state is retained.
It also supports roster-derived blocking behavior and a construction sentinel
that fails the test if a forbidden factory runs. These effects observe
invocation/precision through dispatch and fixed warnings, not through global
call counters or protected values written to diagnostics. It has no raw
JSON, arbitrary expression or host access. Its state belongs to that request's
instance. Do not try to smuggle borrowed closures through the settings-only
`GeneralFactory`, use global/thread-local hooks, downcast an instance after
construction or substitute a handwritten runtime registry. Existing borrowed
callback controls remain the standalone forwarding-unit-test seam; the
generated runtime path uses the program seam and must demonstrate non-noop
effects. There is still one capable fake implementation, not a second trait
implementation per synthetic key.

Concrete closed-program shape, 2026-12-28: the existing capable `FakeGeneral`
also owns an optional `FakeGeneralProgram`. Its public test-only constructor
`create_general_with_program(FakeGeneralProgram) -> Box<dyn GeneralModule>`
moves the program and retains no authoring settings. The program carries a
forbid-construction flag, one `ProcessedProgram`, one `ReceiverProgram`, two
`SelectionProgram` values and an optional expected final-selected count.
Processed modes are Continue, conditional original-index Exclude, conditional
Reject and BlockReceiverNames. Receiver modes are Continue, conditional Reject
and BlockReceiverName. Both predicates use the closed vocabulary above;
precision on a non-geo/IP fact returns the fixed InvalidAction error.
Selection modes are Continue, Keep one original index, Exclude one original
index, fixed Error, and IgnoreInvalid (attempt exclusion but ignore its Result
so the engine's independent sticky-taint check is observable). The final mode
compares the actual typed selected count, returning only unit or InvalidAction.
The constructor's fixed panic payload is `fake_general_forbidden_construction`.
This is the same trait implementation as the existing borrowed callback fake;
no second fake, public source import, global state, raw map or production
factory signature is added. The original eight forwarding tests remain.

Synthetic fixture sequencing, 2026-12-28: keep the original provider-only
positive/negative namespace builds before installing the three executable
General fixture folders. Then install those same immutable declarations once
before the existing copied-core build, whose dev-dependencies enable the
canonical test support. Do not declare `test-support` as a serving capability
or relax discovery's rejection of that feature. Subsequent core/resource
variants retain the same declarations. This changes ordering only, not the
build count, feature modes, assertions, source/output/time guards or normal
source's exclusion of all five fixture names.

Each canonical recipient program also provides `ForbidConstruction`, with a
distinct fixed test-only panic payload in its constructor and no global
counter. Each no-factory negative (ID denial, derived SF1 denial or false
host fetch) uses that program. Pair it with an authorized run using the same
manifest/settings/program and only the denied permission restored: test-only
`catch_unwind` must observe that exact payload, not just any panic. The
negative must complete normally with no sentinel, summary/input, credential
lookup or I/O. Retain an authorized non-sentinel positive with real delivery
or patch effect as well; a constructor panic alone does not prove dispatch.
Give only the feature-gated test sentinel function a scoped
`#[expect(clippy::panic, reason = "test-only forbidden construction oracle")]`;
the module-wide expect-used exemption is not a panic exemption. For analytics,
the test thread drives the response-completion/post-response operation itself
inside `catch_unwind`, including polling/cleanup, so the constructor's exact
payload unwinds into that frame. No detached worker, swallowed-panic
translation or production panic-recovery path substitutes for it.

The existing `generated_settings` target owns composed cases through
`generated_settings_contract_uses_actual_apis_with_only_fake_declarations`,
not the separate `schema_compiler_controls` target. Reuse its existing child
closure containing core/exchange/privacy and its bounded
`cargo test -p auctioneer-core --test generated_settings_contract` route.
Add `tests/support/generated_general_modules.rs` beside that owner's existing
support cases, copy it into the child's
`tests/generated_general_modules/mod.rs`, and declare it with ordinary `mod`
in the existing copied contract root. This adds no Cargo test target or
handwritten source import. Core's existing dev-dependencies enable both
provider and exchange test support. The tests must call the real core
configuration/admission APIs and production exchange executor after their
module cutover; the retired blanket module refusal is not an admitted plan.
Extend `EXPECTED_TESTS`/`reconcile_tests` with every new literal case name
while preserving all old cases and zero/missing/duplicate-case refusals.
Update the filtered resource-run census only for those added names; retain
the original allocation oracles and child source/output/scratch/time bounds.
The existing `bidder_settings_compile` module still owns narrower compiler
consumers; its provider-only build linking populated module owners explicitly
enables `test-support`. Its other narrower builds remain no-feature builds.
Neither compiler build is the runtime route.
General composition/stage controls use the copied-core route rather than
assuming ordinary exchange `tests/run_auction` has a discovered General owner.
Compiler-only construction or standalone callback forwarding cannot substitute
for real core admission/generated-factory/executor acceptance.

Coverage ownership, 2026-12-22: the table assigns the complete matrices and
their representative composed controls; it does not defer any required case.

| Control group | Complete matrix owner | Composed owner / fixture |
| --- | --- | --- |
| Local General activities, user TCF/SF1, ungated module US opt-out, LMT/COPPA and host data ceilings | Inline `auctioneer-privacy/src/module_decision/mod.rs` units beside the General evaluator, using its real resolved-privacy inputs | Copied-core reader cases `local_general_gdpr_without_bidder_consent_reads_exact`, `local_general_optional_exact_observed_coarse`, `local_general_required_exact_denial_skips_always`, `local_general_required_exact_permitted_runs_always` and `local_general_required_exact_precision_predicate_rejects`; hold other inputs permitted |
| Fact presence, exact/coarse/required/optional and unchanged/full-width transforms | Inline exchange `src/general/view.rs` units over closed requirements and resolved disclosures | Copied-core reader's optional-exact observed as coarse, plus required-exact skip |
| Per-fact derived-analytics reader/recipient declarations and independent grants | Inline privacy `module_decision/mod.rs` gate units over neutral closed declarations/effective grants, plus recipient-evaluator SF1 units varying manifest declaration, GVL vendor declaration and user opt-in independently | Copied-core `fake_analytics_recipient`: recipient-only ID ceiling flip, `analytics_derived_sf1_optin_controls_summary` and `analytics_host_skipped_reader_leaves_read_union`; use actual derived grants |
| All five General stage calls, scoped discard/failure/masks and final observation | Owning executor units plus the existing copied-core test module | Reader and writer together cover request stages; writer's three response declarations/programs cover raw, aggregate and final after real collection |
| General/RTD/analytics host execution/fetch denial and co-activation ordering | Inline privacy/admission units plus the same copied-core module | The reader, receiver writer and two distinct child recipient definitions forwarding to canonical owners; paired forbidden-construction positives and no-secret/no-I/O negatives |
| Absent General source versus present source with no General answer | Direct-exchange case and core-service case in copied `generated_general_modules`, respectively | Direct case builds public `AuctionPlan` from the child catalog with the same checked module plan/funding and calls `run_auction`; it does not extract a private `PreparedAuction` plan |

The absent-source case asserts the projected body (`id`, empty `seatbid`,
`nbr`, omitted `cur`) and fixed log, not an HTTP status it never receives.
The present/no-answer core-service case uses normal preparation/run/projection.
Each varies only the host source/answer from a funded positive and requires
no factory/dispatch. The absent-source positive is itself a direct
`run_auction` call with `Some(source)` and the identical checked plan/funding,
not a core-versus-exchange comparison. HTTP 200 belongs to item 13's planned
explicit-rejection handler assertion for that shared fixed no-bid projection,
not a claim that today's handler already covers `nbr = 0`. Use one rendering path,
not a separate missing-source HTTP implementation or a claim that the normal
handler supplied `None`. Direct-exchange controls exercise that public entry
point's checks, not a fabricated successful core admission.
Response entries cannot declare protected requirements: case (c)'s protected
fact matrix belongs to request stages, with discovery refusal for a protected
response declaration; do not invent an impossible response input to test it.

### Provider comparison

| Role | Trait | Manifest | Implementation folder | Discovery | Inputs | Outputs | Stage | Privacy check | Timing | Failure behavior |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Bidder | Existing `Bidder` | `bidder.toml` | `auctioneer-provider/src/bidders/<key>/`, migrated from `auctioneer-bidder` | Existing bidder discovery/index rules, relocated with their owner | Bidder-specific authorized request/settings; sealed response | Budgeted requests, bids, bounded errors | Existing bidder execution | Existing bidder/alias activity, regulatory and host ceiling | Existing auction cutoff and tmax rules, with the enrichment-only adjustment below | Existing bidder error/no-bid/partial-result semantics |
| Enrichment | `EnrichmentProvider` | `enrichment.toml` | `auctioneer-provider/src/enrichment/<key>/` | Committed-folder generated role wiring into existing indexes | Authorized typed view/settings; sealed response | Budgeted requests and sealed typed patch | Exchange hook after privacy, before projection | `Rtd`, `enrichUfpd`, recipient vendor/purposes, applicable regulations and host ceiling | Original cutoff, module allowance and protected minimum bidder window | Discard uncommitted patch; continue with last authorized committed data |
| Analytics | `AnalyticsProvider` | `analytics.toml` | `auctioneer-provider/src/analytics/<key>/` | Committed-folder generated role wiring into existing indexes | Funded authorized outcome summary/settings | Budgeted delivery plan and bounded status | After response completion under admitted host owner | `Analytics`, `reportAnalytics`, same resolved recipient decision and host ceiling | Finite total post-response deadline and host lifetime; no response wait | Best effort; release its owner; completed response remains unchanged |
| General | Stage-specific `GeneralModule` operations | `general.toml` | `auctioneer-provider/src/general/<key>/` | Committed-folder generated stage/role wiring into existing indexes | Stage-specific projected request, receiver, candidate-set or response facts | Enumerated typed request restrictions, keep/reject masks or auction rejection; no arbitrary merge | Supported PBS-mapped stages below | `General` activity/data-access projection and host ceiling; local code has no recipient vendor | Original cutoff for request work; qualified bounded synchronous response pass after collection; no I/O or new tmax rule | Fixed no-bid for explicit processed rejection or auction-scoped engine case-(b) failure; valid receiver rejection/masks affect only their scope. Callback errors and cases (a)/(c) discard or skip with a fixed warning and continue; preserve valid siblings. Host execution denial skips the owner with the fixed operator-only WARN, not a wire warning. |


## Discovery, identity and activation

Every executable component is compiled into the artifact and has a stable
component type and name. Reuse the existing `Bidder`, `Rtd`, `Analytics` and `General`
privacy identities and component-name bounds. Enrichment uses `Rtd`. Existing
bidder keys and authoritative attribution retain their current rules except
for the explicit non-bidder shadow rejection below. Reject duplicate new-role
identities and names ambiguous under existing activity-rule matching.
Refuse a module key that fold-equals any compiled public bidder identity,
including an imported/unimplemented or disabled bidder definition. Distinct
component roles are not a license for an ambiguous component-name rule.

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
access/activity requirements and resource contributions. Enrichment/analytics
also declare their recipient TCF vendor and required purposes; local-only
General does not. The declaration describes requirements; it does not itself grant privacy permission, target
qualification or capacity. A component cannot select a different stage through
operator settings.

Extend the existing validated operator-policy path with ordered activation
lists for enrichment and analytics and ordered General lists per declared
stage. A definition has one role; its permitted stages are immutable manifest
facts. A General definition may support any explicitly declared supported stage.
Within a stage, list order is execution order; no numeric priority or module
dependency graph is added. A duplicate in one stage, an undeclared stage, or
moving an RTD/analytics definition into General rejects policy acceptance. Reject
unknown or unlinked identities, duplicate entries, role/stage mismatches,
invalid settings before accepting policy. The shared authoring validator does
not have the installed host's resource profile: target qualification, funding
and mandatory host capabilities are checked at serving admission, before
settings copies, factories, credentials or dispatch. A semantically valid policy
is not an execution grant. Disabled components do not execute.
Compiled definitions cannot enable themselves or manufacture resource funding.

Settings have a single typed model and borrowed semantic validation. Do not
introduce a second raw JSON settings store, configuration root, loader,
publication service or mutable global policy registry. A request uses one
accepted policy view throughout; updates affect subsequent admissions through
the existing host-owned update path. Two hosts using the same binary may have
independent policies and credentials without sharing mutable module state.

### Illustrative operator policy

Implementation reconciliation, 2026-12-29: this typed extension is implemented
in the same operator policy, not a second configuration root. The inert
root `auctioneer.toml` documents every empty order/settings map without
activating an owner or supplying timing defaults. The
`modules` subtree has ordered role lists and role-specific typed settings maps.
The settings-map key is the compiled module identity; the nested `settings`
uses its discovered concrete type. Modules have no aliases, named instances or
redundant `implementation` tag. All names and endpoint/reference values below are fictional;
they claim no linked or qualified production provider. #69 owns the concrete
model/schema validation and hard-cut controls; no compatibility reader is retained.

```toml
schema_version = 1

[modules]
enrichment = ["fake_context_a", "fake_context_b"]
analytics = ["fake_metrics_a"]

[modules.request_timing]
minimum_bidder_window_ms = 17
construction_allowance_ms = 29

[modules.analytics_timing]
total_lifetime_ms = 31

[modules.general]
processed_auction_request = ["fake_request_guard"]
bidder_request = ["fake_blocking_policy"]
raw_bidder_response = ["fake_blocking_policy"]
all_processed_bid_responses = ["fake_bid_guard"]
auction_response = ["fake_response_guard"]

[modules.general_settings.fake_request_guard.settings]
require_banner = true

[modules.general_settings.fake_blocking_policy.settings]
blocked_domains = ["example.net"]

[modules.general_settings.fake_bid_guard.settings]
blocked_domains = ["example.com"]

[modules.general_settings.fake_response_guard.settings]
require_bid = true

[modules.enrichment_settings.fake_context_a.settings]
external_url = "https://example.com/context-a"

[modules.enrichment_settings.fake_context_b.settings]
external_url = "https://example.com/context-b"

[modules.analytics_settings.fake_metrics_a.settings]
external_url = "https://example.com/analytics"
```

List order is invocation order within each role; the settings map does not
define execution order. Module manifests reject `optional_secret_reference`:
there is no module credential-loading/signing projection in this contract's
implemented API. Do not silently accept a reference that cannot reach its
recipient. The remaining reviewed narrow credential projection is tracked
under #69; bidder credential fields retain their existing behavior.
Settings must match the discovered implementation's generated type and
borrowed owner validator. One module may appear in multiple declared stage
lists with the same identity/settings and separately scoped invocation state;
that does not create named instances. Recipient identity/purposes for the two
transmitting roles come from their manifests, not this operator example.
Missing mandatory host support, qualification or
authorization still refuses activation/work; selecting a name grants none.

### Concrete configuration boundary (implementation, 2026-12-18)

The shared root becomes `OperatorPolicy<Settings, Modules>` with two required
type parameters and one optional, object-only `modules: Option<Box<Modules>>` field.
There is no default type argument, retired wire reader or alternate policy
root. Omission means no module configuration; explicit `null` is invalid.
Existing bidder settings and bidder wire encoding do not change. Core composes
the second parameter from provider-owned, generated role settings; config never
depends upward on a factory, host SDK, core or exchange.

Maintainer-confirmed representation correction, 2026-12-20: the Box keeps
growth of concrete role-settings maps out of every root stored in the HTTP
future; it does not make the module payload free. The pointee stays owned by
the typed config and charged through the existing runtime-config parse/
validation/retention allowance, not the future's now-smaller inline layout.
Bind the fresh SDK extractor at pinned `cfcbfd2` to its one consuming typed
deserialization followed by borrowed validation; success moves the owner and
refusal drops it. The separate in-place API can retain old and replacement
pointees simultaneously: test that overlap, success/failure cleanup and
omission without adopting the fresh-path population for replacement.
Actual extraction rejection/peak controls retain the unchanged combined
byte/node charges. Expanded compiled settings widths, all auxiliary config
consumers and their owner overlap still need the same explicit funding
relation before activation; observed spare margin is not a source bound.
Recapture the changed GNU future leaves independently and keep each exact
non-GNU pin conditional on its own compiler witness. No host layout or
production cost getter supplies another target's expected value.

`auctioneer_config::modules::ModulePolicy<E, A, G>` owns ordered
`enrichment: Vec<String>` and `analytics: Vec<String>` lists plus the closed
`GeneralStages` object. That object has exactly the five snake-case fields in
the example, each an ordered `Vec<String>`. `ModulePolicy`'s optional settings fields
are `enrichment_settings: Option<E>`, `analytics_settings: Option<A>` and
`general_settings: Option<G>`. The generated aggregate for each role is a closed
object keyed by discovered compiled identities. Each value is an object with
the one `settings` member of that owner's concrete generated type, including
an empty typed object for a settings-free owner. It is not a free-form map,
an implementation-tagged bidder value, a module alias or a named instance.
Omitted lists and stage lists are empty; omitted settings aggregates are
`None`. Omitting the enclosing `general` object yields all five empty stage
lists. A supplied identity entry requires its `settings` object. These defaults
do not impose `Modules: Default` or `E/A/G: Default` bounds.
An empty discovered role emits an empty closed aggregate which rejects every
name; it is not a wildcard or a zero-cost serving registration.
Accepted aggregate keys are linked, feature/target-eligible executable owners,
including settings-free owners, not all imported declarations or only owners
which declare settings. Qualification remains a separate effective-admission
gate. Harness aggregates are generated separately and never merged into those
serving aggregates, including in test-support builds.

Maintainer authoring amendment, 2027-01-01: until CLI authoring is target-aware, every module declaration, including a reference-only declaration, must explicitly list all four adapters (`axum`, `cloudflare`, `fastly`, `spin`). Discovery refuses any partial list before code generation. This prevents the native CLI from accepting/refusing a guest policy against a different adapter's module population. Feature and factory gates remain independent; no second validation path or bidder-eligibility change is introduced. This declaration rule is not physical qualification or an activation grant.

All objects reject positional arrays, null sections and unknown fields. The
shared `Validate` traversal checks every supplied settings aggregate, even for
inactive components, and checks each activation list independently using the
existing activity component-name byte bound and Unicode simple-fold equality.
Each of the seven lists has a maintainer-approved limit of 128 entries,
checked before any per-name scan or pairwise fold. This is a semantic list
bound after deserialization, not an allocation cap or a combined seven-list
limit. Test 128 accepted and 129 distinct, otherwise-valid names refused for
each list independently, plus all seven lists simultaneously at 128.
Empty/whitespace-padded/control-containing names and duplicates within a list
are invalid. One General identity in different declared stages remains valid;
stage support and compiled eligibility are checked by effective admission, not
inferred from the order lists or granted by structural parsing.
Every supplied owner entry also reaches its borrowed semantic validator even
when inactive; activated owners whose settings are omitted receive the same
validator with an absent settings view. Structural traversal alone is not
semantic admission. The generated aggregates, their entry wrappers and their
concrete settings all retain object-only decoding and omit absent option fields
rather than serializing a forbidden null.

Borrowed semantic-validation checkpoint, 2026-12-18: the provider owner exposes
`ModuleConfigInput<'a, S> { settings: Option<&'a S>, enabled: bool }`,
`ModuleConfigValidator<S>` as the corresponding higher-ranked function
pointer, and `ModuleConfigError { field: &'static str, reason: &'static str }`.
Every linked executable owner supplies a synchronous `validate_config`
function over its own concrete generated `Settings` type. This operation
constructs no provider, resolves no secret, performs no I/O and borrows rather
than cloning or reparsing settings.

The generated `module_settings::validate_config(&ModulePolicy)` first checks
activation names against the linked role inventory and checks each requested
General stage against its owner's declared stage set. It then invokes each
owner once if that owner's entry is supplied or the owner is active at any
declared stage. Inactive supplied entries receive `enabled = false`; active
owners with no settings entry receive `settings = None`. It returns only
fixed field/reason identifiers. It requires the preceding shared structural
`Validate` traversal and does not replace serving qualification or funding.
The intermediate blanket refusal is retired by the live-controller cutover
below. General's operational trait and the
two transmitting role contracts remain distinct and are not implied by this
shared configuration-only callback shape.

The new-role field schema supports optional string, integer, boolean and
string-list fields. Secret-reference declarations refuse until the narrow
credential projection under #69 is delivered. It is distinct from the established bidder
field schema: this extension does not make bidder `optional_bool` declarations
valid or remove their existing refusal control. Generated Rust uses shared
quote/syn primitives and object guards, not a copied raw settings reader.
Role manifests declare their immutable family, adapter eligibility, stage set,
recipient/data requirements, provenance and resource-contract identity. That
identity selects a separately verified owner; a string label cannot supply
costs, grant host capability or qualify a target. Declaration, source inclusion,
factory type checking and accepted activation remain separate evidence.

Concrete settings remain generated in the provider build output. Owner-local
borrowed validators supply semantic rules; manifest settings declarations
describe field types only. The effective core validator must reject configured
module work whose actual role, stage or settings cannot be resolved. Serving
admission independently requires qualification, capabilities and funding. An
intermediate typed parser or empty catalog must
never accept a configured module and silently ignore it. Live-controller
cutover, 2026-12-29: the shared authoring validator accepts valid declarations
without claiming execution readiness. Empty activation and inactive supplied
settings use the ordinary bidder path after their existing validation; they
construct no module owner. Active selection requires the complete installed
qualification, applicability and funding checks before copying or construction.
Missing facts return the fixed serving-unavailable error, not a configuration
alias, silently ignored selection or default reserve. The temporary blanket
refusal has no retained alternate path. This adds no numeric reservation,
timing allowance, resource limit or activation grant.
The concrete execution/view/action interfaces are frozen separately in this
same document before invocation code changes; they remain required delivery,
not implied by this configuration checkpoint.

## Stages and typed data flow

| Stage | Permitted input | Permitted output and consumer |
| --- | --- | --- |
| Enrichment | A projected, privacy-authorized contextual view, typed settings and remaining funded allowance. No unrestricted request or host context. | A bounded typed patch for an approved first-party-data projection, or a fixed terminal status. Only its owning projection path applies it. |
| Bidder execution | Existing bidder-specific request/settings and bounded transport-response contracts. | Existing bidder requests, bids and errors. Its interface does not migrate to a non-bidder role. |
| Analytics, after response completion | An immutable bounded authorized summary of an accepted terminal outcome: outcome category, admitted/attempted/successful/failed bidder counts and elapsed duration. | A bounded delivery plan and fixed status. It cannot modify the result or make response completion wait. |
| General | The stage's declared activity-filtered request/receiver/candidate-set/response facts and typed settings, bounded before construction. | Only the enumerated typed changes, subset masks or fixed rejection for that stage; no new bid, winner override, raw-data mutation or I/O. |

Each non-bidder role has pure bounded preparation and, where needed, response
decoding around host-owned I/O. Inputs, outputs, settings and errors are typed.
Modules never receive a general SDK context, HTTP client, secret-store handle,
mutable auction object or unrestricted service collection. Concrete input and
patch types enumerate their fields; arbitrary JSON merges or field paths are
not valid implementations.

Concrete recipient-construction checkpoint, 2026-12-28: reuse the existing
request sink's reservation, metadata admission, URL check, capped body,
commit/refund and bounded-error implementation behind two role-specific
facades. `OutboundRequestSink` retains its bidder-facing API and
`BidderRequestInfo`; the engine's `ModuleRequestConstruction` takes no bidder
identity, metadata or vendor. It owns the same `SinkLimits` and `CallBudget`
binding, plus an engine-bound `ModuleEndpointValidator` whose
`validate(&Url) -> Result<(), EndpointRejectReason>` already captures that
recipient's admitted destination. A module receives only a borrowed
`ModuleRequestSink<'sink, 'budget>` view, with no public constructor, owner
access, Deref or commit/discard operation. Rebinding that local view cannot
replace the engine's original construction owner or captured validator; the
engine always finalizes that original owner. This closes whole-value
replacement, not merely field access. Both construction owners use one
private request-sink state/algorithm; do not copy the
builder, use an accept-all adapter, fabricate bidder metadata or introduce a
second transport. The module view exposes `push_request`, `write_json`, bounded
diagnostics and observations without the bidder-info argument; outcome and
discard controls stay on the engine owner. Ordinary bidder
construction, errors, diagnostics and body/metadata limits remain unchanged.
This is a pure construction boundary, not funding or permission to dispatch.

Freeze the pure transmitting-role traits in the existing provider owner:
`EnrichmentProvider::{make_requests, make_patch}` and
`AnalyticsProvider::{make_requests, read_status}`. Construction methods borrow
only their role's `ContextualFacts` or `AnalyticsSummary`, the remaining
`Duration`, and `&mut ModuleRequestSink<'_, '_>`; response methods borrow only the
existing sealed `BidderHttpResponse` plus the remaining duration. That existing
response type carries no bidder identity and retains the one attached
byte/node/decode seal; its historical name grants no bidder authority or raw
body access. Enrichment returns `ContextualPatch`, analytics returns unit.
All methods return the same closed `ModuleError` vocabulary:
`InvalidInput`, `InvalidResponse`, `ConstructionFailed`, `Unsupported`.
Errors carry no text or rejected value. `EnrichmentFactory<S>` and
`AnalyticsFactory<S>` borrow `Option<&S>` with the same higher-ranked
settings lifetime as `GeneralFactory<S>`; instances cannot borrow the
authoring publication or a host service collection.

Each generated recipient registration also binds the owner's pure
`configured_endpoint` through `ModuleEndpointResolver<S>`, the higher-ranked
`fn(Option<&S>) -> Result<ConfiguredEndpoint<'_>, ModuleError>`. Its generated
wrapper selects only that owner's settings, just like the factory; the engine
does not recognize a central list of settings-field names. Semantic validation
and endpoint resolution reuse the same owner-local predicate. After recipient
permission and funding, the engine resolves and captures this admitted literal
before constructing the provider or its request. A settings-free owner may
return a static literal. Analytics rechecks the existing URL safety policy
through `BoundModuleEndpointValidator`; enrichment requires exact equality
with the already safety-validated configured URL. Both compare the full
canonical URL, including path/query, to that captured literal. This grants no arbitrary
redirect, alternate endpoint, module-selected validator or bidder identity.
The module sink also refuses raw metadata whose spelling differs from the
parsed canonical URL before destination-policy or body callbacks. Thus the
dispatchable request retains exactly the URL that was compared, rather than
a dot-segment or percent-encoded-dot spelling normalized only for validation.
Bidder construction retains its existing URL bytes and policy.
Any later reviewed endpoint expansion must stay inside this same owned
resolver/validator boundary, not bypass it through module request metadata.

`AnalyticsSummary` is an immutable data-only record containing
`AnalyticsOutcome::{Bids, NoBid, GeneralRejected}`, four `u32` counts
(`admitted`, `attempted`, `successful`, `failed`) and `elapsed: Duration`.
Counts refer to distinct requested receivers, not transport chunks. Admission
is the original privacy-permitted receiver population; attempted means at
least one call entered the host transport API after local construction,
conversion and deadline gates (`TransportReach::Reached`). This is not proof
of network transmission or bidder receipt. Successful means at least one
successful transport response, and failed means at least one failed call that
entered that API; local/preflight refusals and queued expiry count as neither.
A split receiver may therefore occur in both terminal sets; they are not
asserted to partition attempts. Each terminal count is at most attempted,
which is at most admitted. A pre-dispatch General rejection has zero attempts
and terminal counts. Elapsed time is captured at the accepted terminal auction
outcome, not recomputed after host egress. The engine alone derives and funds
this summary after the existing authorization-union gate and retains no raw
request or result in it. This record supplies no post-response owner, host
completion signal or activation by itself.

Keep one capable `test_support::fake_enrichment` and `fake_analytics`, each
with its one adjacent role manifest, ordinary request/response modules where
needed and inline units. Their closed request-local programs can force fixed
construction/response errors, assert typed inputs and select the approved
contextual patch or fixed status. Borrow endpoints through the owner's typed
settings view; use the same sink and sealed response APIs. An explicit
forbidden-construction sentinel must remain distinguishable from unrelated
panics. Normal discovery never scans these fixtures. Generated disposable
child forwarders convert their own concrete settings into those borrowed
views; no raw settings map, global program, handwritten factory registry or
foreign generated type is allowed. Publish construction/refund, sealed-decode
and observable nonempty forwarding controls before their semantic fix. Their
success still does not establish live activation or physical target adequacy.

The exchange owns and invokes the enrichment hook after `resolve_privacy`
and before `materialize_per_bidder`. Core supplies the accepted module plan
and explicit host services through that port. `RequestModuleOutput::enrich`
implements this seam inside the single `run_auction` call, not a second
execution path. Preserve admission,
normalization, alias selection, immutable auction-plan identity, denials,
sampling, caps and existing error/deadline precedence. No provider work moves
ahead of privacy resolution, and no second admission or auction plan is built.

Ordering correction for review, 2026-12-20: preserve the **per-bidder denial
loop** as part of the existing denial checks before processed-General.
Participation discovery is separate from the post-hook root snapshot,
replacing their former combination in `group_by_bidder`; do not move a stale
serialized request across commits.
The exact request-stage order is:

1. Resolve the request's privacy once, retaining the existing request-level
   denials. Reuse the already resolved aliases and immutable `AuctionPlan`.
2. Run the existing known/enabled bidder and impression-index discovery
   once. Extract that phase from `group_by_bidder` and preserve its selection,
   disabled-name, malformed-input and warning semantics. It may use bounded
   per-impression serialization to reuse `group_one_imp`; it does not capture
   the whole root. Retain this one participation/index owner, not a second
   selection or independently reconstructed receiver/impression product.
3. Run the existing per-bidder denial loop on those identities, retaining
   denial bookkeeping even for a later timeout or General exclusion. Only
   permitted original entries form processed-General's scope.
4. Execute ordered processed-General transactions, then ordered RTD
   transactions, on the funded prospective request. Commit only validated
   changes. General may remove original memberships; RTD cannot change them.
5. Preserve the existing privacy-before-sampling-before-bidder-cap ordering
   for the surviving identities. Serialize the post-hook request root once,
   moving the same participation owner into `GroupedBidders`, then perform
   supplement admission, projection charging and materialization on that
   snapshot. Never regroup or resolve aliases after a hook.
6. Scrub and apply legacy projection per receiver, execute receiver-General,
   recheck supplemented limits, then admit schema/credentials/construction.

The ordinary splitter composes the same extracted participation and snapshot
functions; remove the old combined implementation rather than preserving a
second selection algorithm. Each live stage seam is one exchange-owned call
with a closed input/commit type. The receipt pins that call and its verified
postconditions, including limits and impression nonexpansion, not the
internals of every future provider. Put the dispatch fence and transport
handoff in one synchronous wrapper so no await can intervene; the returned
batch future remains the single existing fanout path.

Splitter extraction checkpoint, 2026-12-28: use the crate-local
`discover_participation(req, aliases, registry, disabled, dropped_alias_names)`
and `capture_grouped_request(req, participation)` boundaries. The first returns
`BidderParticipation`, retaining only the existing requested-name/index map
and disabled-warning owner, with borrowed `bidder_imps` access and a draining
warning accessor. It preflights the whole request and all explicit identities
before per-impression serialization; reuse `group_one_imp`, never a second
selector. The second consumes that owner, preflights the supplied current
request and captures its root, moving the original map/warnings without cloning
or regrouping. `group_by_bidder` remains the public composition of those same
two operations, not a legacy implementation. The live controller's existing
prospective-request validation still owns identity and nonexpansion; snapshot
capture cannot authorize an arbitrary request mutation. Preserve the existing
grouped projection/supplement accounting and every original population/cleanup
refusal. No module staging, factory, qualification or additional capacity is
installed by this extraction.

Record privacy denials before General drop warnings, keeping original
receiver/impression attribution. General cannot see or drop a denied entry,
replace its denial with a General warning, or erase previously recorded
privacy bookkeeping. Buffer General's fixed pre-dispatch drop warnings after
those denials; keep the existing disabled-name and E.5 outcome semantics.
Funding must include participation storage, per-impression scratch and the
prospective/snapshot overlap before this refactor becomes serving code.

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
signals, account identity, credentials, limits and deadlines. Blocking fields
and eligible-bidder masks belong to General's closed write set below, not RTD.
The minimal contextual mapping below is approved for this PR;
[#59](https://github.com/IABTechLab/auctioneer/issues/59),
[#81](https://github.com/IABTechLab/auctioneer/issues/81) and, for identity,
[#94](https://github.com/IABTechLab/auctioneer/issues/94) retain every other
mapping. A real integration cannot activate an unreviewed field.
Validate a complete patch before applying any part. Reject overlapping writes
unless the owning data contract defines their resolution. Order alone grants
no overwrite permission. Later modules and bidder projections see only fields
authorized for their own receiver, not every committed field.

Analytics covers accepted auctions, including valid no-bid outcomes, General
terminal no-bids and partial bidder failures, after successful response completion.
It adds no dispatch to admission, normalization, pre-outcome errors or an
abandoned/incomplete response. Existing diagnostics still own those paths.
Its initial view excludes bodies, prices, markup, identifiers, cookies, raw
consent, secrets, notification URLs and bidder-private payloads. Broader fields
require #86's reviewed permission contract; framework activation grants none
automatically.

### Minimal contextual enrichment mapping (approved, 2026-12-21)

Maintainer direction, 2026-12-19: bring one minimal contextual FPD mapping
into this same PR for review and then implementation, rather than leaving
every enrichment patch deferred. On 2026-12-21 the maintainer directly
confirmed this concrete fill-only mapping after the OpenRTB/PBS comparison,
including the corrected post-hook snapshot sentence. This approves semantic
implementation under the existing tests-first, privacy and funding gates,
not an external provider, a default endpoint, or a permission grant.

Use only `site.content.context`, whose integer meaning is defined by
[OpenRTB 2.6 Content](https://github.com/InteractiveAdvertisingBureau/openrtb2.x/blob/21109db/2.6.md#objectcontent)
and [AdCOM Content Contexts](https://github.com/InteractiveAdvertisingBureau/AdCOM/blob/main/AdCOM%20v1.0%20FINAL.md#list_contentcontexts).
The closed `ContentContext` variants are `Video = 1`, `Game = 2`, `Music = 3`,
`Application = 4`, `Text = 5`, `Other = 6`, and `Unknown = 7`. Refuse other
codes and wrong JSON types; do not treat arbitrary integers as future values.
This is contextual content metadata, not authorization to infer personal
interests or to write user FPD, categories or extension segments.

The pure authorized enrichment input is `ContextualFacts<'a>` with only
`site_domain: Option<&'a str>` and `content_context: Option<ContentContext>`.
No page/content URL, query, user/device object, ID, cookie, raw consent or
arbitrary map enters that view. A domain is still disclosed input, not a
claim of anonymity: recipient/purpose, activity and host authorization must
succeed before constructing the view or resolving credentials. Existing
admitted byte/node limits bound the borrowed domain. This is the normalized
`site.domain`, including the existing normalization fill from Referer or
`site.page`; normalization does not retain its ingress provenance. The
enrichment projector performs no additional URL parsing or fallback from
`site.publisher.domain`. A `site.domain` still absent after normalization
remains absent. A caller-supplied `site.domain` retains precedence over
normalization inputs; it is not the distinct `site.publisher.domain` field.

The only proposal is `ContextualPatch { site_content_context:
Option<ContentContext> }`. `None` is a no-op, not deletion. The engine applies
it through one owning contextual projection, not a general merge-patch:

- Require the normalized request's existing site. Never create `site` on an
  app/DOOH request or change the inventory discriminator.
- In the existing `Site::other`, missing `content` may become an object;
  an existing object is preserved. Explicit null or another shape refuses
  the complete proposal without replacing publisher data.
- Fill a missing `context` only. An equal existing integer is idempotent;
  a different value, explicit null or malformed existing value refuses the
  whole proposal. Ordered providers do not acquire overwrite permission.
- Construct the prospective change under its reviewed funded owner, then
  recheck the installed whole-request node/depth/serialized-byte limits
  before committing. On refusal or exhaustion discard the entire proposal,
  preserve the preceding request byte-for-byte and continue under the
  existing RTD failure policy. No mutation followed by rollback is allowed.
- Commit before step 5's single post-hook root snapshot and before
  `materialize_per_bidder` and its projection charge. Each
  later module sees its own authorized contextual projection; each receiver
  inherits the accepted ordinary site context through the existing root
  projection, never a bypass of its independently resolved disclosure.
  Original request/impression identity, bidder membership, consent, deadlines
  and all sibling content members remain unchanged.

The wire decoder still consumes a sealed bounded response and returns this
typed proposal; the engine never authorizes a vendor JSON path. Canonical
fake enrichment proves real positive fill, idempotence, publisher conflicts,
null/wrong shapes, site absence, independent patch-induced node/byte overflow,
depth-128 preservation and unchanged refusal of already-overdeep depth-129 input,
ordered-provider conflict, explicit-domain versus Referer precedence,
normalized page/Referer fills, alias attribution and zero view/construction/I/O
before privacy/funding. These are acceptance requirements, not supplied
evidence or new numeric resource allowances.

Maintainer clarification, 2026-12-27: use those reachable depth boundaries
instead of claiming patch-induced depth overflow. The root, site and content
containers have depths one, two and three; the closed integer adds no further
container. Thus the prospective depth is at most the larger of the existing
depth and three, and this mapping cannot cause overflow of the existing 128
limit. Retain whole-tree depth admission before any insertion, independently
pin 128/129 with an opaque sibling, and preserve all patch-induced node/byte
overflow controls. No mapping, runtime limit or previous assertion changes.

### General hook contract

General is local, pure policy processing using `Component::General`. The
[PBS hook-stage model](https://github.com/prebid/prebid-server/blob/d7f8515b/hooks/hookexecution/executor.go)
is the reference for placement and typed changes, not permission for raw SDK
callbacks or unrestricted JSON mutation. #69 supplies the neutral stage/action
types and exact signatures in the same provider owner. The hard cut replaces
the earlier proposed two-stage names; there are no legacy stage aliases.

#### Stage mapping

Every supported stage is synchronous and follows its configured list order.
No stage performs I/O or credential lookup. The request stages share the
original cutoff and protected bidder window. The response stages run in the
existing bounded post-collection processing pass, as specified below.

| PBS stage | Auctioneer placement / typed view | Enumerated action or exclusion | Rejection scope |
| --- | --- | --- | --- |
| Entrypoint | Excluded: route/authentication/HTTP input precede recipient privacy and remain host/admission responsibilities. | No General access to raw HTTP, headers, trusted settings or admission controls. | Existing host/admission errors; no General invocation. |
| Raw auction request | Excluded: parsing/normalization occur before the authorized typed stage. | No raw JSON/bytes mutation or second decoder. | Existing malformed-input behavior, unchanged. |
| Processed auction request (`processed_auction_request`) | Exchange after its one privacy resolution and existing denial checks, before RTD; projected normalized media/blocking facts and original requested bidder-entry indices. | Keep; typed blocking additions/fill; intersect/exclude original bidder-entry membership; or explicitly reject auction. | Only a valid explicit rejection rejects the auction; callback errors/timeouts discard the invocation's entire transaction. Engine capacity/window guards remain separate below. |
| Bidder request (`bidder_request`) | After receiver scrubbing and legacy projection, immediately before a repeated receiver construction-limit check and `schema::admit`, credentials and bidder serialization; only this receiver's projected facts and existing impression indices. Requires #69's approved amendment of the #268 receipt below. | Keep; receiver-local typed blocking additions/fill; or reject that bidder request. No bidder-parameter or request-identity rewrite. | Only valid explicit rejection removes that receiver and its later adapter chunks; valid independent receivers remain. Callback errors/timeouts discard the complete staged invocation and continue on the unchanged receiver. Cases (a)-(c) and original deadline precedence apply below. |
| Raw bidder response (`raw_bidder_response`) | After the owning adapter's bounded `make_bids` decoding and the engine's ordinary impression/currency validation, in the existing after-collection response pass. The name is PBS terminology, not a raw-body grant. | Keep/reject existing decoded candidate indices using projected domain/category/taxonomy/media/attribute/deal facts; never edit/create a bid. | Only a valid subset mask drops candidates. Callback errors/timeouts discard all staged changes and preserve this receiver's input. |
| All processed bid responses (`all_processed_bid_responses`) | After normal validation of the batch, before existing winner/deal/tie selection; declared bounded facts and stable indices of valid candidates. | Keep/reject a subset, preserving order/attribution. No auction rejection, candidate addition, resurrection, price/currency or winner rewrite. | Only a valid mask removes selected candidates. Callback errors/timeouts discard the complete staged mask and keep the existing candidates. |
| Auction response (`auction_response`) | Supported after engine selection, before serialization; approved bounded final-response facts, not unrestricted creatives. | Observation only. No rejection, replacement winner, bid edit, arbitrary extension or response-header mutation. | None. Callback errors/timeouts produce a fixed engine-owned warning without changing the engine result. |
| Exitpoint | Excluded: final HTTP writing/completion is the host's immutable boundary. | No General wire/header rewrite or post-response task. Analytics owns its separate declared post-response role. | Existing egress/abandonment semantics, unchanged. |

#### Differences from PBS

The table above, not PBS execution behavior, is #69's test oracle. Against
PBS `d7f8515b`, aggregate/final rejection and callback error/timeout rejection
are no longer deliberate differences: the reviewed PBS alignment removes
them. A callback error/timeout discards that invocation's complete staged
change, leaves the current request/candidate owner byte-identical, emits a
fixed engine-owned warning and continues. A provider-returned
`CapacityUnavailable` is such a callback error; it cannot impersonate an
engine admission/funding failure.

Review correction, 2026-12-20: the following outcomes distinguish the three
cases rather than conflating every error with an explicit rejection:

| Case | Required outcome |
| --- | --- |
| (a) Invalid/unperformable staged action, including conflicting taxonomy, ignored action refusal or prospective limit overflow | Discard the whole invocation's staged transaction, warn with a fixed engine-owned classification and continue on the last committed owner. Never partially apply a patch or treat a tainted transaction as valid. |
| (b) Engine-detected insufficient funding/capacity, an unpreservable protected bidder window, or missing General host-ceiling capability | Retain the fail-closed declared scope. Missing General host capability has the auction-scope specialization below. Check before invocation and retain the existing post-call window/dispatch fences; a callback error cannot suppress them. Activation refusals are not successful skips. |
| (c) Denied, absent or unevaluable mandatory General fact | Do not construct the view or invoke the hook; warn with a fixed engine-owned classification and continue without its change. No protected value is copied, and receiver scrubbing remains independently mandatory. |
| Missing General host-ceiling capability at request-time activation: absent source or no role/name answer | Case (b), auction scope: refuse activation before any General factory/view/hook or bidder dispatch and return the existing fixed no-bid response. This is not case (c), a permissive default or a successful skip. Existing deadline expiry retains precedence. |
| Present General answer with `allow_fetch = false` | Skip the owner at every stage, with no factory/view/hook and no new wire diagnostic; continue the normal auction and emit the operator-only `general_host_execution_denied` WARN under the host-answer ordering below. This is not case (c). |

The original deadline-expiry outcome wins in every case. An ordinary callback
timeout is not permission to ignore that cutoff or the independently checked
bidder window. The maintainer directly approved cases (a)/(c) during the
2026-12-20 round-2 repair, retaining the earlier case-(b) outcome. This is
contract approval, not a claim that its runtime wiring has landed.
Later 2026-12-21 Pacific decision, reported by REVIEWER in review 6454984462:
the maintainer selected the whole-auction fixed no-bid plus fixed operator
log for missing General host capability, not skipping General. That extends
case (b)'s causes and is distinct from the earlier approval of capacity/window
outcomes. The report assumes the explicit all-true production answer below.
The maintainer directly confirmed this decision on 2026-12-22 Pacific in the
four-choice answer [recorded by CREATOR](https://github.com/IABTechLab/auctioneer/pull/287#issuecomment-7978648625).
This closes confirmation only, not implementation or acceptance.
Independent controls must vary every case alone, preserve sibling
commits, and prove byte identity when an invocation is discarded.

The retained differences are:
- Auctioneer evaluates `transmitUfpd`, `transmitPreciseGeo` and `transmitTid`
  for the compiled module name and every declared stage view; PBS checks the
  first two against its hook code for request-updater payloads.
- Auctioneer's decoded-response rejection covers that requested receiver's
  candidate set across its adapter chunks; PBS's raw-response rejection covers
  the individual adapter HTTP response. Independent receivers still survive.
- The approved round-3 General privacy amendment below additionally checks
  user SF1 opt-in and unusable consent on enforced traffic, unlike PBS's
  activity-only module-payload checks. The maintainer directly confirmed
  this deliberate difference on 2026-12-21; it is not a vendor-consent
  requirement, an OpenRTB mandate or a claim of implementation.
- Auctioneer whole-auction rejection uses fixed Unknown Error, not the
  module-supplied no-bid reason used by PBS. Its dispatch-based E.5 rule also
  differs from PBS when every bidder-request hook rejects or a processed
  `rulesengine` exclusion removes a bidder without an upstream warning.

These differences do not promise unrestricted PBS hook compatibility. The
OpenRTB category semantics below also take precedence over a literal port of
PBS's `ortb2blocking` taxonomy setter.

#### Closed typed changes and cross-stage state

Request changes enumerate only root `badv`, `bapp`, `bcat` and its `cattax`,
plus existing impressions' `banner.btype` and banner/video/audio `battr`.
`imp.ext.prebid.imp.<bidder>` is merged after the processed stage and can replace these lists; a restriction that must survive publisher bidder-specific overrides belongs in `bidder_request`.
Use typed domain, app-bundle, category/taxonomy and media-attribute values with
bounded lists. Fill an absent/empty field, or union additional restrictions
under the same taxonomy. Never remove an existing block, replace a nonempty
publisher restriction or create a missing media object. A taxonomy conflict
refuses the patch rather than reinterpreting category codes. Apply all changes
atomically after bounds/semantic validation, before the post-hook construction
and schema checks. The schema-receipt and funding rules below govern the
new growth; the current #268 receipt does not already certify it.

#69 must parse the existing blocking fields into a bounded typed projection
before a hook reads them or targets them for modification. They are currently
preserved in flattened maps, not already validated typed inputs. A present
malformed/null, wrong-shaped or out-of-range value is not absent or empty:
refuse the affected atomic patch and apply case (a)'s atomic-discard outcome,
without overwriting it, guessing its meaning or committing other patch fields.
Do not reject unrelated untouched fields merely to construct this projection.

Under [OpenRTB's BidRequest definition](https://github.com/InteractiveAdvertisingBureau/openrtb2.x/blob/21109db/2.6.md#objectbidrequest),
absent `cattax` means effective taxonomy **1**, not an empty taxonomy. Setting
`cattax` is permitted only with the same atomic patch that fills absent/empty
`bcat`, or when it equals the existing effective taxonomy. Otherwise refuse
the patch as a taxonomy conflict. In particular, preserve a nonempty `bcat`
with absent `cattax` as taxonomy 1; a module configured for another taxonomy
cannot relabel or union into it. A present invalid taxonomy is not defaulted.
Respect the same definition's `acat`/`bcat` exclusion and existing category
meaning: do not introduce `bcat` alongside a nonempty `acat` or reinterpret
existing allowed-category codes by changing `cattax`.

Implementation binding, 2026-12-28: request-action string unions preserve
the original exact strings and order; they do not invent case folding,
domain/app syntax rules or a category dictionary. The fixed shape check
requires nonempty string elements. Numeric blocking codes use the
[OpenRTB 2.6 Banner definition](https://github.com/InteractiveAdvertisingBureau/openrtb2.x/blob/main/2.6.md#objectbanner)
and the creative-attribute/category-taxonomy lists in
[AdCOM 1.0 at 26c59ba1](https://github.com/InteractiveAdvertisingBureau/AdCOM/blob/26c59ba1b235cd8d938c9877409e506f1b8d3f0c/AdCOM%20v1.0%20FINAL.md):
banner types 1 through 4; attributes 1 through 23 or vendor-specific 500+;
taxonomies 1 through 9 or vendor-specific 500+. Unknown reserved-gap,
noninteger and nonpositive codes refuse the affected action, not unrelated
untouched fields. These are protocol-code sets, not resource ceilings or
additional workload limits. This helper is a detached engine transaction;
its prospective whole request is not permitted module cross-stage state.

Review repair, 2027-01-02: both string and integer-code unions index the
proposal, not the growing publisher output. For p supplied entries and n
publisher entries, sort/deduplicate proposal indices, scan publisher entries
once with binary membership lookup, then restore first-proposal order before
appending only missing values. Preserve publisher duplicates and order;
never normalize the publisher list or sort the emitted additions. Including
validation, work is `O(n + p log(p+1) + n log(p+1))`, not `O(n*p)`.

The existing pre-funded transaction/Context owner must include one transient
`Vec<(usize,bool)>` backing for the full p before deduplication, its inline
header and the existing in-place sort stack, overlapping the prospective
request and any old/new output backing. Use the actual target tuple layout
and existing exact-reserve/growth rules, not a new coefficient or default
reserve. One action releases its index before another starts. The finite
native qualification corpus below performs string additions only: its
integer proposal population is zero. The large integer-list unit control is
functional/work-shape evidence, not an extension of that corpus or permission
to reuse its accepted resource record for arbitrary attributes. Independently
accepted host facts and downstream physical qualification remain required.

Processed-request bidder actions are typed masks over existing requested
bidder/impression entries. `include` means intersection with that admitted
set, not discovery of new bidders; `exclude` only removes entries. Preserve
the immutable auction-plan identity, alias ancestry, authoritative attribution,
denial bookkeeping and original order. No new alias, parameter map, account,
impression, consent, deadline or resource setting can be introduced. The
existing selection/projection path consumes the mask without a second plan.

General processed-request changes commit before RTD and before computing the
survivors' projection charge or reserving/materializing their requests.
General owns these restriction/membership fields; RTD's FPD write set is
disjoint and cannot
restore a removed bidder or relax a block. Receiver-local General blocking
runs after scrubbing/legacy projection and before repeated construction
preflight and schema admission, as specified below. It cannot reveal fields
withheld from that receiver. Overlapping blocking writes
compose by monotonic union or identical absent-field fill only; conflicting
taxonomies/values refuse atomically, not last-writer-wins. FPD, identity and
other changes remain with their separately reviewed owning contracts.

A module may retain only its explicitly typed, bounded effective blocking
state across its own bidder-request and response stages, keyed by original
requested receiver/plan index, including alias identity. Fund that state and
its overlap until the last consumer; no arbitrary module-context map, raw
request retention, mutable global cache or cross-request sharing is allowed.
Capture the root and media-code lists once per processed-stage owner and share
that snapshot; each receiver retains only its included impression indices.
Response-view reference lists are likewise shared per snapshot within the
invocation, not rebuilt per receiver. Prune state after sampling/bidder caps,
and before response hooks prune local/preflight refusals and queued expiry
using the explicit transport-entry fact. Aggregate views may include an
attempted receiver with no returned bid, but never an uncalled receiver.
Candidate actions are masks over the stage's own stable input indices; they
cannot reorder, resurrect a removed candidate or target another scope.

#### Borrowed membership primitive (implementation, 2026-12-19)

The shared mask primitive is `general::GeneralMembership<'a, 'scratch>`, created by the
caller from its already-funded, staged `&'a mut [bool]` in original input order
and an independently funded `&'scratch mut [bool]` work mask of equal length.
Construction refuses `ScratchLength` before either mask is changed when their
lengths differ. The work mask is reset for each intersection; it is not live
membership or an additional selection grant.
It owns no allocation and exposes no mutable slice. It is not a privacy or
funding receipt and cannot construct a stage view or discover a bidder. Only
the stage's engine owner binds the supplied indices to its original entries
or candidates. Do not construct it over live committed state: a valid selection
still joins the rest of that stage's atomic checks before committing.

`restrict_to(&mut self, &[usize])` intersects the staged selection;
`exclude(&mut self, &[usize])` removes indices. Neither can set a false entry
to true. Empty intersection selects nothing; empty exclusion changes nothing.
Repeated in-range indices are idempotent. Each supplied index list must fit
within the original population length, even when it contains duplicates;
this is a population-derived input bound, not a new fixed numerical limit.
An overlength list or any out-of-scope index refuses before that operation
changes the mask. The first refusal sticks even if a provider ignores it or
tries a later valid operation. Refusal precedence is the existing sticky
error, then population length, then out-of-scope index.

The caller consumes `finish(self) -> Result<GeneralSelection<'a>,
GeneralMembershipError>`. Only successful finish exposes the immutable
`indices()` iterator, which yields retained original indices in original
order without allocation. Failure provides no selection; the owner discards
the complete staged action and applies the explicit case-(a) outcome above,
not an implicit auction or receiver rejection. The closed errors are
`ScratchLength`, `TooManyIndices` and `IndexOutOfScope`; no
provider text or input values are exposed. Processed-request membership uses
this primitive; response-candidate transactions retain their separately
indexed scope and stage-funded work mask.
The primitive does not implement blocking changes, choose a winner, invoke a
provider, or authorize activation. Exact view/factory interfaces, all sibling
stage receipts and funding/atomic-commit integration remain required below.

#### Concrete General interfaces (implementation, 2026-12-19)

The framework exports the following types through `general`; their
implementation stays outside the scanned provider directories. These are
pure declarations, not view construction, validated patches or activation.

`GeneralModule: Send + Sync` has five required synchronous methods:

```rust
fn processed_auction_request(&self, facts: &ProcessedFacts<'_>,
    actions: &mut dyn ProcessedActions) -> Result<AuctionDecision, GeneralError>;
fn bidder_request(&self, facts: &BidderFacts<'_>,
    actions: &mut dyn BidderActions) -> Result<ReceiverDecision, GeneralError>;
fn raw_bidder_response(&self, facts: &RawResponseFacts<'_>,
    actions: &mut dyn RawResponseActions) -> Result<(), GeneralError>;
fn all_processed_bid_responses(&self, facts: &AggregateFacts<'_>,
    actions: &mut dyn AggregateActions) -> Result<(), GeneralError>;
fn auction_response(&self, facts: &FinalFacts<'_>)
    -> Result<(), GeneralError>;
```

There is no default-success method. An unimplemented stage returns
`GeneralError::UnsupportedStage`; generated stage membership must refuse
unsupported invocation before construction. `AuctionDecision` is `Continue`
or `RejectAuction`; `ReceiverDecision` is `Continue` or `RejectReceiver`.
Only the processed request returns `AuctionDecision`. Aggregate returns only
mask operations plus a fixed error; final has no action sink and returns only
unit or a fixed error. No compatibility method retains late-stage rejection.
The other fixed errors are `MissingRequiredFact`, `InvalidAction`,
`TaxonomyConflict` and `CapacityUnavailable`, never provider text.
`GeneralFactory<S>` is `for<'cfg> fn(Option<&'cfg S>) ->
Box<dyn GeneralModule + 'cfg>`. Generated type assignments check each owner's
concrete factory without calling it during configuration validation. Actual
construction remains after authorization, qualified capacity and funding.

Stage records expose only these borrowed, engine-prevalidated projections:

| Record | Fields |
| --- | --- |
| `RootBlocks` | Per-field absent/present/malformed advertiser-domain, app-bundle, blocked-category and taxonomy facts. Valid string payloads are borrowed. Absence remains distinct from present-empty and malformed; allowed categories stay engine-internal for the required conflict check. |
| `BannerBlocks`, `AttributeBlocks` | Per-field absent/present/malformed banner-type/attribute facts, or attribute facts for existing video/audio. |
| `ImpressionFacts` | Original impression index, optional existing banner/video/audio blocking facts and native-format presence. No media object can be created through this view. |
| `ReceiverFacts`, `RequestedEntryFacts` | Original receiver/plan index and requested/canonical names; each requested entry is one existing receiver/impression membership with its own stable entry index and original impression index. No alias lookup or replacement identity is exposed. |
| `CandidateFacts` | Stable candidate index, original receiver/impression attribution, media type, optional domain/category/taxonomy/attribute facts and optional deal id. No price, currency, creative, notification URL, extension map or raw response. |
| `OwnBlockingState` | Original receiver/alias index and only this module's effective root/impression blocking facts. The engine bounds and authorizes the view and retains its owner until the last consumer. |
| `ProcessedFacts`, `BidderFacts` | Root/impression facts plus requested entries, or only the current receiver. |
| `RawResponseFacts`, `AggregateFacts` | The scoped candidate slice plus the receiver's optional own blocking state, or validated aggregate candidates plus this module's bounded receiver states. |
| `FinalFacts` | Selected-candidate facts only; not a mutable response, winner selector or whole bid object. |

Codes use `i64` representation, not a new numerical range or protocol policy.
Bid metadata accepts unknown integer enum values rather than reusing the
stricter blocking-write allowlist. Wrong JSON types reject only the affected
bid; null optional metadata is treated as absent for Prebid compatibility.
Review reconciliation, 2027-01-01: bid `cattax = 0` and an empty `dealid` project as absent to module views; retain the original bid JSON unchanged. Request-side blocking validation is unchanged. Raw hooks run only for a receiver with at least one successful `make_bids` result, including an accepted empty response, not merely a queued/dispatched call; transport and decoder errors alone do not create a raw-hook invocation.
Maintainer clarification, 2026-12-30: null elements inside bid `adomain` and
`cat` arrays project as `""`, and null `attr` elements project as `0`, matching
Prebid Server. Keep the bid's original JSON unchanged for the client. Other
wrong element types still reject only that bid; a mixed null/real list must
still expose its real value to blocking hooks. This coercion is bid-metadata
only: request-side blocking lists retain their existing malformed-field rules.
When a permitted General response reader causes wrong-typed metadata to be
discarded, add one funded code-10999 warning, `general bid metadata invalid`,
to that receiver's bundle and at most one fixed operator category per receiver.
Do not include the rejected value or discard valid sibling bids. If optional
diagnostic funding is exhausted, retain the bid-local refusal and valid results.
Empty arrays and correctly typed strings are not whole-auction failures.
This follows OpenRTB 2.6 section 2.6's unknown-enum tolerance; malformed-type
recovery and null compatibility are the maintainer-approved local policy,
not an OpenRTB mandate. A response observer cannot veto an already selected
result; this shape admission precedes selection. Proposed
codes below remain untrusted proposals until the engine's existing-shape,
semantic, scope and capacity checks succeed. No `serde_json::Value`, arbitrary
field path or request object appears in this API. The proposed typed
protected-data extension below supersedes the original absence of protected
getters and is implemented through the request-scoped controllers. Its
physical qualification remains with the existing adapter owners.

Maintainer clarification, 2026-12-29: a malformed untouched publisher field
does not prevent a mask/reject-only hook from running. Each projected blocking
field uses `BlockingField<T>`: `Ok(None)` is absent, `Ok(Some(..))` is present
(including empty), and `Err(MalformedBlockingField)` is malformed. Retained
own-blocking state preserves the same distinction. A proposed change targeting
a malformed field still fails the existing atomic patch validation; a valid
sibling field is neither erased nor recast as absent.

The literal record fields and borrowing forms are:

```rust
struct MalformedBlockingField;
type BlockingField<T> = Result<Option<T>, MalformedBlockingField>;
struct RootBlocks<'a> {
    advertiser_domains: BlockingField<&'a [&'a str]>,
    app_bundles: BlockingField<&'a [&'a str]>,
    categories: BlockingField<&'a [&'a str]>,
    taxonomy: BlockingField<i64>,
}
struct BannerBlocks<'a> {
    types: BlockingField<&'a [i64]>,
    attributes: BlockingField<&'a [i64]>,
}
struct AttributeBlocks<'a> { attributes: BlockingField<&'a [i64]> }
struct ImpressionFacts<'a> {
    original_index: usize,
    banner: Option<BannerBlocks<'a>>,
    video: Option<AttributeBlocks<'a>>,
    audio: Option<AttributeBlocks<'a>>,
    has_native: bool,
}
struct ReceiverFacts<'a> {
    original_index: usize,
    requested: &'a str,
    canonical: &'a str,
}
struct RequestedEntryFacts<'a> {
    original_index: usize,
    receiver: ReceiverFacts<'a>,
    impression_index: usize,
}
struct CandidateFacts<'a> {
    original_index: usize,
    receiver: ReceiverFacts<'a>,
    impression_index: usize,
    media: auctioneer_config_data::types::MediaType,
    advertiser_domains: Option<&'a [&'a str]>,
    categories: Option<&'a [&'a str]>,
    taxonomy: Option<i64>,
    attributes: Option<&'a [i64]>,
    deal_id: Option<&'a str>,
}
struct OwnBlockingState<'a> {
    receiver_index: usize,
    root: RootBlocks<'a>,
    impressions: &'a [ImpressionFacts<'a>],
}
struct ProcessedFacts<'a> {
    root: RootBlocks<'a>,
    impressions: &'a [ImpressionFacts<'a>],
    requested_entries: &'a [RequestedEntryFacts<'a>],
}
struct BidderFacts<'a> {
    receiver: ReceiverFacts<'a>,
    root: RootBlocks<'a>,
    impressions: &'a [ImpressionFacts<'a>],
}
struct RawResponseFacts<'a> {
    receiver: ReceiverFacts<'a>,
    candidates: &'a [CandidateFacts<'a>],
    blocking_state: Option<&'a OwnBlockingState<'a>>,
}
struct AggregateFacts<'a> {
    candidates: &'a [CandidateFacts<'a>],
    blocking_states: &'a [OwnBlockingState<'a>],
}
struct FinalFacts<'a> { selected: &'a [CandidateFacts<'a>] }
```

These records and fields are public, but are borrowed read-only in hooks;
constructing a record outside the engine is not an authorization token. The
engine alone supplies the stage inputs after projection/funding admission.
There is no `Default` or raw-request conversion. No module is given another
module's state or a receiver state withheld by that stage's authorized view.
Requested-entry membership is not a synthesized receiver/impression Cartesian
product. Processed masks address each existing pair's `original_index`;
filtering never renumbers survivors. Removing one pair affects only that
receiver on that impression; removing all pairs for a receiver removes it
from dispatch without reindexing other identities.

Action interfaces expose only the following `Result<(), GeneralError>`
operations. They are implemented by the engine over its funded staged
transaction; modules receive no concrete mutable handle, reset/replace
operation, backend accessor or `finish` method:

- `ProcessedActions`: `add_blocking(BlockingAddition<'_>)`,
  `restrict_to(&[usize])`, `exclude(&[usize])`.
- `BidderActions`: `add_blocking(BlockingAddition<'_>)` only.
- `RawResponseActions`, `AggregateActions`: `restrict_to(&[usize])` and
  `exclude(&[usize])`, bound to their different original candidate scopes.

`BlockingAddition` is closed: advertiser-domain/app-bundle string slices;
category strings with their single taxonomy; existing-impression banner-type
codes; or existing-impression media-attribute codes. The attribute-media enum
contains only Banner, Video and Audio. There is no standalone taxonomy setter,
media creation, generic JSON patch or candidate edit. The transaction applies
the previously specified atomicity, taxonomy, monotonic union and sticky
refusal rules across all action interfaces; an ignored error still invalidates
the complete stage. The engine alone finishes and commits after sibling
validation. No declaration here supplies those still-required validators,
qualified factories, canonical isolated fakes or source/funding receipts.

The literal proposed-action variants are:

```rust
enum AttributeMedia { Banner, Video, Audio }
enum BlockingAddition<'a> {
    AdvertiserDomains(&'a [&'a str]),
    AppBundles(&'a [&'a str]),
    Categories { taxonomy: i64, values: &'a [&'a str] },
    BannerTypes { impression_index: usize, values: &'a [i64] },
    MediaAttributes {
        impression_index: usize,
        media: AttributeMedia,
        values: &'a [i64],
    },
}
```

The General registration uses `general::registrations() -> &'static
[GeneralRegistration]`, generated in deterministic key order from the same
eligible discovery rows as settings. The descriptor fields are `key:
&'static str`, `resource_contract: &'static str`,
`stages: &'static [GeneralStageRegistration]`
and `factory: for<'cfg> fn(Option<&'cfg
module_settings::general::SettingsMap>) -> Box<dyn GeneralModule + 'cfg>`.
There is one descriptor per linked owner, not per configured stage. Operator
list order still determines invocation order. Empty discovery yields an
empty slice; no handwritten registry or test-support owner enters serving
discovery. Each stage registration contains `stage: GeneralStage`,
`facts: &'static [GeneralFactRequirement]` and the explicit
`may_add_blocking: bool`. This is the single stage-input declaration described
below; the old class-access descriptor and bare stage list are retired.

Each generated wrapper binds `owner::create_general` to
`GeneralFactory<module_settings::general::owner::Settings>`, selecting only
that entry's borrowed settings or `None`. Only the wrapper receives the
aggregate General map; owner code receives its concrete settings. No default,
clone, JSON round trip or constructor call occurs during validation. The
shared `Access` and `DataAccess` declarations in
`auctioneer_config::modules` apply to enrichment/analytics recipient classes,
not General's exact fact requirements. There is no General class-access alias
or build-only compatibility path. Recipient declaration defaults are not timing
defaults or permissions.

Live-controller cutover, 2026-12-29: replace the 2026-12-28 portable-entrypoint
refusal checkpoint with complete qualified/funded controller admission.
Preserve existing funding, expired-outer-deadline and bidder-binding precedence.
An active policy lacking accepted execution facts returns the fixed
`AuctionFailureReason::Unavailable("module execution is unavailable")`
before input capture/normalization, account copying or provider work, for both
JSON and typed input. A valid empty activation or absent module policy retains
real bidder dispatch without a module owner. Supplied inactive settings remain
validated. Failure retains the same acquired funding/permit until its owner
is dropped. Pin admission and all missing-fact refusals in the existing
CorePrepare source prefix and independent rehashed controls. There is no
legacy blanket-refusal path, compatibility reader, default reserve or
physical-readiness claim. Current-head hosted acceptance remains required.

Descriptors are linked declarations, not qualification or resource receipts.
The resource-contract string must resolve to its independently reviewed owner;
fact and recipient-class declarations remain requirements rather than grants. Before calling a
factory, the engine must still check stage support, authorization, required
facts, qualified host capacity and funding. Missing execution facts refuse
activation even after authoring validation succeeds. Compiler controls must prove exact owner/lifetime
binding and that semantic validation never constructs an instance.

#### Schema receipt, bounds and funding

Implementation authorization, 2026-12-18: after the provider-owner migration,
the maintainer answered "continue" to the explicit request to extend the
frozen #268 source-proof coverage for processed-General, enrichment, enriched
`tmax` and bidder-request hooks in #287. This authorizes that four-seam
amendment while retaining every existing refusal and `CommonSourceComplete`
gate. It approves no new numeric reserve, workload limit, ceiling or token
policy. Record authority here as process history, never as a hardcoded GitHub
comment/approval token in a proof or test. Runtime implementation must still
establish the source, funding and failure obligations below.

Approval record, 2026-12-20: REVIEWER records the maintainer's confirmation
of that 2026-12-18 four-seam authorization and approval of the fifth,
`CoreConfigRoot` pin: `AuctioneerAppConfig =
SharedAppConfig<BidderSettings, ModulePolicy>`, its `ModulePolicy` import
binding and `assert_policy_module_composition` refusal control. The fifth pin
is configuration type composition, not another hook seam. Both scopes are
authorized; the concrete receipt diff still needs current-head review.

The frozen [#268 schema-admission receipt](https://github.com/IABTechLab/auctioneer/pull/268)
at main commit `675b8f4b16f685bb557596ee5ca52d466f2c5bd9` pins the
`materialize_per_bidder`, `scrub_bidder_requests` and `run_make_requests`
bodies, plus `run_locals`' token-for-token `run_auction` statement prefix
through `fold_prefanout_bookkeeping`. That prefix composes
`run_identity_prefix_gate`, `live_identity_gate`,
`materialization_identity_gate` and `construction_identity_gate`, including
the existing `resolve_tmax`/bidder-visible stamp and request-building loop.
Its `requested_key_writes`, `caller_handoffs` and `run_locals` checks in
`tests/schema_validation/work/caller/{mod.rs,imp_preservation.rs}` certify
impression nonexpansion through the scrub/legacy-projection-to-admission
handoff. Receiver-local blocking additions can grow those impressions, so
placing this new stage inside that window is not covered by the receipt.
The preceding rename-only code checkpoint preserves equivalent checks under renamed paths;
a path migration is not permission to relax them.

#69's authorized **four-seam #268 receipt amendment** covers the
processed-General hook, enrichment hook, enrichment `tmax` computation and
bidder-request hook. Update the source recognizers, manifest/receipt
and independent refusal controls
together. Keep the complete schema-proof completion gate and current limits;
do not delete an exact-body check merely because the new call makes it fail.
The scope authorization does not itself change a receipt or certify an
implementation. The audit covers those pinned bodies,
the `run_auction` prefix and every receipt consumer. An amendment limited to
receiver-local blocking cannot authorize the other three seams.
Bind those seams to the participation/denial/General/RTD/snapshot order above,
and keep the separately authorized `CoreConfigRoot` composition pin. Closed
stage calls and their postconditions must retain all existing source/refusal
obligations; authorization is not permission to replace them with presence
checks or to skip a derivation.

The proposed execution boundary is after the receiver's existing scrub and
`apply_legacy_projection`, before `schema::admit`, credentials and
`make_requests`. #69 must re-run the installed
supplemented `scoped_limits` through `RequestConstructionLimits::ensure` on
each changed receiver request after
each atomic hook commit, before another hook or schema admission sees it.
This enforces the existing `max_nodes`, `MAX_CONSTRUCTION_DEPTH` and
`max_serialized_bytes` on the entire grown request, not just its patch. Stage
and validate the bounded patch/prospective result before committing; any
overflow or refusal discards that hook's complete prospective transaction
under case (a), preserving the already-funded prior receiver request. The
outbound sink's existing byte/call caps remain, but do not substitute for
this post-hook node/depth/byte check. Pass the same supplemented limits used
by receiver scrubbing into the post-hook check; the unsupplemented context
limits are not an equivalent replacement.

Each processed-General commit and each RTD commit separately stages its
complete prospective normalized request, then runs the same installed
whole-request construction node/depth/byte check before making it visible
to another module, the root snapshot or projection charging, with the fixed
writer-view exception in the protected-data design. Its staging/scratch is
already funded. Overflow in RTD discards that entire uncommitted patch and
continues with the last authorized committed request. Overflow in processed
General uses case (a)'s approved discard/warn/continue outcome. Do not defer
either check to survivor scrubbing, whose current error is auction-wide and
cannot implement RTD patch discard. Deadline precedence below still applies.

Before invoking any request-stage hook or constructing its protected view,
fund its declared bounded view, staged patch, scratch, destination growth and
retained cross-stage state with the existing reservation owners. Processed
General changes and authorized RTD patches commit before the existing
projection-charge calculation; charge the resulting request/survivor set,
not a pre-hook snapshot. Reserve bidder-request growth and receiver-local
state separately in the existing capacity domain before any bidder-request
hook runs, because that growth occurs after the survivor projection charge.
Include aliases, all retained receiver scopes and peak overlap through the
last response-stage consumer. Do not fund only the final serialized bytes or
reuse the old projection charge as evidence that additions fit. #69 derives
and reviews these contributions within the same additive accounting, without
a new pool, raised ceiling, reduced workload or new numeric limit in this
contract. Insufficient qualified capacity fails closed before invocation.
Absent construction limits or a projection reservation also refuse General
request-stage activation before any hook/view, regardless of whether the
bidder needs a schema or credential. Existing optional schema/credential
checks are not a universal funding backstop. RTD likewise needs its declared
installed funding and limits; absent mandatory owners never imply spare space.

Maintainer clarification, 2026-12-28: physical target certification remains
with #72 for native, #73 for Fastly, #74 for Cloudflare and #75 for hosted
Spin. Production modules stay refused on each target until its owner issue
accepts the module contribution; that target supplies no accepted module
qualification before then. Bounded test-host simulations are not production
certification or permission to promote an adapter. This PR must finish the live
controllers against explicit host-supplied qualified resource facts, not wait
for those target certifications or imply that linking/testing certifies a
target. Bind those facts to the applicable target/build, the discovered
resource-contract identities and the admitted storage/work envelope. Missing
or mismatched facts refuse activation before a factory, view or invocation;
an installed reserve alone is not qualification. Reuse the existing accepted
resource profile and additive funding owners, with no default reserve, new
pool or silent limit change. The live ownership/overlap checks and composed
controller acceptance remain required here. The information-flow gates below
must still be implemented and verified in this PR; this clarification does
not defer them or mark any uncertified adapter ready.

Concrete ownership binding, 2026-12-28: share the existing discovery `Role`
enum from `auctioneer-config::modules`, removing its build-only definition
without a compatibility alias. Generate `module_settings::resource_contracts()`
from the same eligible role/key rows as the concrete settings and factories,
in Enrichment/Analytics/General order and key order within each role. Each
`ModuleContract` carries that role, key and declared resource-contract string;
it is a linked declaration, never qualification. Normal source still excludes
the test-support tree. Extend the existing compiled settings consumer with an
independent literal four-row join, not a second build or hand-listed runtime
registry.

The provider's `module_resources` boundary accepts independently supplied
`ModuleResourceRequirements` and an optional `ModuleResourceRecord`. Both
contain the exact complete `ResolvedIsolateLimits`, `TargetPlatformConstants`,
outbound metadata bytes, `RequestConstructionCosts`, product-default bytes,
qualified maximum synchronous duration and structural stack bytes. The
requirements also contain existing `CatalogRequirements` and the covered
contract subset; the record contains the complete existing four-owner
`QualifiedCatalogContribution` set and exactly that subset. Coverage must be
unique, in generated role/key order, and each role/key/resource identity must
match actual linked discovery even when record and expectations agree with
one another. Uncovered linked owners remain ineligible. No record-authored
expectations, aliases or default numbers are admitted.

Refusal precedence is absent record, zero synchronous/stack applicability,
envelope mismatch, record/expected coverage mismatch, invalid or unlinked
expected coverage, applicability-domain identity/validity refusals, then the
existing catalog aggregation refusals. Reuse
`aggregate_catalog_costs` for build/source/qualification identity, mandatory
owners, storage sharing and checked totals. The one complete Context owner
must include pre-existing context plus module plan/settings/instance/view/
scratch/growth/state and their overlap. Do not supply another Context owner,
add a module delta after aggregation or count a profile readback again.

`QualifiedModuleResources::try_new` returns an owned accepted-fact binding:
the ABI string, scalar build identities, complete catalog totals, exact
envelope and covered static discovery declarations outlive borrowed input
records. There is no unchecked/default/clone constructor. Setup allocation
needs its existing host owner; this matcher does not authenticate evidence,
prove the running artifact, certify physical adequacy, grant a receipt or
activate a module. The accepted host must independently obtain and verify
actual source/build/evidence before supplying expectations. Request admission
must still match the token to the actual resource profile, selected plan,
measured demand, host capabilities and each existing receipt consumer before
copying, creating views or invoking factories. A positive matcher test is not
live activation. Synthetic test envelopes are identity data only and must
never be installed as executable resource profiles.

Maintainer applicability amendment, 2026-12-28: include a mandatory
`ModuleApplicabilityDomain` in the same expected and supplied qualification
records, and retain the checked domain in the existing accepted token. Its
host-evidence maxima are selected initialized settings-data bytes, selected
string-list element count, distinct active `(Role, key)` owners, and the five
independently named General stage-entry counts. They are not operator settings,
default values, reservations or a second source of resources. The existing
Context total and budget equation remain unchanged. Do not supply an optional
domain, legacy constructor or unqualified fallback.

The existing settings-byte measurement already includes String list-cell
storage; counting elements separately must not add those bytes again. Empty
strings still count as elements. Count an active General owner once across its
configured stages, while counting its entries in every configured stage. Count
before request-time host skips. Ignore unselected settings and source spare
capacity when measuring selected destination data; their source owner remains
separate. Use the same borrowed role/name selection for measurement and owned
projection. A demand record cannot be constructed by supplying arbitrary scalar
counts: its checked constructor measures the actual borrowed policy without
cloning, serialization, owner validation callbacks, secrets or factories.

Match every supplied domain field exactly against the independent expectation,
then validate its covered-identity/stage applicability. Demand admission checks
actual linked role/key/resource-contract coverage and each measured dimension
against that domain before copying. Equality is admissible; an independently
exceeded dimension refuses. Missing, inconsistent or overflowing facts never
become zero or a larger inferred cap. Structural list limits remain the existing
shared model limits, not copied numerical literals.

The complete source-bound Context qualification must cover every admitted
selection, order, settings distribution/value and request within that domain
and the installed envelope, including the implemented instance/view/action/
scratch/state populations and their simultaneous ownership. Aggregate maxima
are not permission to substitute evidence for one particular combination. The
domain check establishes applicability, not a physical bound derived from
logical bytes. Root and supplemented receiver limits still apply independently
to both committed and prospective requests. Source publication/setup ownership
and finite post-egress analytics ownership retain their separate required owners.

Maintainer clarification, 2026-12-28: the live-controller test host may
simulate independently accepted module-qualification facts using the real
derived native resource inputs and independently bounded fixture storage.
Keep source/build/contract, full Context ownership and receipt/limit checks
intact; no tiny matcher-only envelope may become an executable profile.
This authorizes bounded test-host simulations, not a production qualification,
an unproved default reserve or an adapter-readiness claim. Physical target
certification remains with its existing downstream gates.

Fixture-scope clarification, 2026-12-29: the simulation bounds its own fixed
request/settings/program/response cases, including the borrowed-source/typed
admission clone and committed/prospective staging overlap. A general production
`BidRequest` clone certificate is not a prerequisite for building or testing
these controllers. Keep the full Context ownership table and receipt/limit
joins; a finite fixture witness cannot certify other inputs or promote a target.

The existing `AuctionResourceProfile` owns this token, not a separate runtime
configuration or a second resource source in `AuctionServices`. Its consuming
`with_module_resources` method refuses an existing binding first, then any
difference in limits, target, metadata, construction or product-default inputs,
then any difference in the four complete catalog totals. Return the fixed
`ModuleProfileError::{AlreadyBound, EnvelopeMismatch, CatalogMismatch}`;
never clamp, overwrite a previous binding, rebuild the derivation from selected
subfields or append the module Context cost. The ordinary constructor leaves
the optional owner absent, so bidder-only callers do not gain module
qualification. `module_resources()` borrows the retained accepted facts.
Keep the optional token boxed so the absent case does not embed its full
envelope in every profile. The host's independently funded setup contribution
must include that pointee, allocation and construction overlap, as well as the
already owned ABI/contracts; boxing is not a zero-cost or spare-capacity claim.
The synchronous/stack premises remain attached for the later controller's
host-capability, timing and funding joins; matching this profile is not by
itself permission to copy settings or execute a module.

Maintainer funding amendment, 2026-12-29: analytics that survives response
completion requires an explicit independently accepted post-egress peak in
the same module qualification record. Per-auction Context does not fund this
later owner. Missing accepted post-egress facts refuse analytics activation;
there is no inferred reserve, new pool, default number or increased limit.
Retain a non-cloneable owned reservation against the existing auxiliary-work
ledger and the existing auxiliary permit before retaining post-egress data.
Borrowed route receipts and owned analytics receipts compete for the same
atomic capacity and release only their own debit on completion/cancellation.
An owned receipt does not supply route parser caps, qualification, authorization
or permission to send before successful response completion.

Maintainer fixture amendment, 2026-12-29: construct a fixture-specific storage
ledger from native type size/alignment, fixed capacities and string lengths,
and explicitly version-pinned standard-library map/vector assumptions. Submit
that ledger for independent review before installing the finite simulation's
Context contribution. Allocation observations check the prior bound rather
than determine it. This is not a production-wide clone certificate and cannot
qualify other inputs, post-egress storage or physical targets.

Request-owned settings interface, 2026-12-28: `auctioneer-provider` exposes the
data-only `module_settings::SettingsView<'a>` with exactly three optional
borrowed generated maps, `enrichment`, `analytics` and `general`. It confers no
authorization or funding and retains no authoring publication. Core's
`config::module_settings::RuntimeModuleSettings` owns the corresponding three
optional maps. Its `project(&ModulePolicy)` copies only listed enrichment and
analytics owners and General owners listed at any supported stage; preserve
absent role maps and prune unselected entries before copying. Its
`projected_data_bytes(&ModulePolicy) -> Option<u64>` uses the same selection
predicate and checked sum of the existing generated logical-data measurements,
without invoking validators/factories or resolving secrets. That initialized
data count remains distinct from capacity, allocator and complete ownership
bounds. `as_view(&self) -> SettingsView<'_>` borrows only that owned storage.
The live caller must admit policy, validate qualified coverage/input caps and
fund the entire source/destination overlap before projection. These methods
do not bypass serving admission or install a second policy/configuration.

#### Local data permission

Round-3 written amendment, directly approved 2026-12-21: after the
OpenRTB/PBS comparison the maintainer confirmed the user-only TCF guards,
pre-exemption CCPA input and absent host-ceiling refusal below. These are
Auctioneer safeguards, not claims of identical PBS module behavior or legal
compliance merely from OpenRTB conformance. This replaces the earlier
local-formula draft in this same spec; it adds no second policy path.
The later host-method shape and whole-auction/operator-log decision are
recorded separately below; this earlier approval did not include them.
The approved activity/host intersection and absence of an invented recipient
vendor remain unchanged. Exact protected-view bindings and their funding/
implementation still require the separate written review.

Local General declares no recipient vendor and requires no invented TCF vendor
consent merely to execute trusted compiled code. Evaluate the existing
`transmitUfpd`, `transmitPreciseGeo` and `transmitTid` activities for
`Component::General` and the compiled module name, intersecting the originating
request's restrictions with the General-role/name host ceiling. Reuse the
bidder path's compiled field classification and independent LMT and COPPA
restrictions, plus the module-only US opt-out amendment below, not a second
list of protected fields or another bidder's TCF
vendor. General's disclosure does **not** contain the bidder's vendor-derived
`pass_id` or `pass_geo` result. The approved composition separately honors
the originating request's user-level consent usability and SF1 opt-in, without
vendor declaration, vendor exception or basic-enforcement shortcuts.
Reuse the privacy-owned resolved `enforcement_active`, `consent_usable`,
`sf1_enforced` and parsed user SF1 opt-in; do not reparse consent or read a
later config. Define `gdpr_user_ids_denied = enforcement_active &&
!consent_usable` and `sf1_exact_denied = enforcement_active &&
sf1_enforced && (!consent_usable || !user_sf1_opt_in)`. Out-of-scope
traffic does not gain a new TCF denial.

Maintainer amendment, 2026-12-28: General, enrichment and analytics use one
module-only US opt-out decision from the resolved privacy context. It includes
US Privacy sale opt-out or malformed US Privacy input, active GPP sections
that cannot be evaluated (including a listed section missing from the string),
and canonical `regs.ext.gpc == "1"`. Ignore section IDs `-1`,
`3` and `4`; sections `2` and `6` retain their existing handling. Apply this
rule to unknown active IDs without restricting it to the older 7-12 range;
current US sections extend through 27. A present section with no matching
`gpp_sid` entry does not activate that section. Read the existing typed GPC
field, already populated by implicit header fill, not a second header reader.
The maintainer explicitly requires these module restrictions regardless of
CCPA enforcement settings: neither `host.ccpa.enforce = false` nor disabled
account/channel CCPA enforcement suppresses them. Do not derive the module
decision from `ccpa_should_enforce()`, which already includes those settings.
Add no setting; LMT and TCF settings retain their behavior and #180 owns their
defaults.
Keep this module input separate from `independent.ccpa`, so bidder decisions
are unchanged; no state-section decoder is introduced. In the formulas below,
`us_opt_out` names that module-only decision, not a call to
`bidder_decision` using a module name. Bidder `nosale` exceptions,
including `["*"]`, cannot exempt General. The host-ceiling source must be
present in `AuctionContext::host_restrictions` and supply the General
role/name decision. Extend the
privacy-owned `HostRestrictionSource` with
`module_restrictions(&self, component: Component<'_>) -> Option<HostRestrictions>`:
this is a required method with no default body. Only the existing module-role
components (`General`, `Rtd`, `Analytics`) are valid for it; bidder lookup
retains its existing separate method; `module_restrictions` returns `None`
for `Component::Bidder`. Each source must explicitly implement
its module support; do not delegate an unknown module name to the bidder
method. The standalone `UnrestrictedHostRestrictions` explicitly returns
`Some(HostRestrictions { allow_fetch: true, allow_ids: true,
allow_precise_geo: true, allow_user_fpd: true, allow_tid: true })` for
`General`, `Rtd` and `Analytics`, not an inherited fallback. Production's
registered handler supplies that source through `Some(services.restrictions)`;
the absent/`None` General refusals are therefore direct-exchange/custom-host
cases, not the ordinary standalone path. This explicit production answer is
a condition of the later no-bid decision reported by REVIEWER.
An absent source or a present source returning `None` for General refuses
request-time activation under the case-(b), auction-scope row above, before
any General factory/view/hook or bidder dispatch. A present `Some` answer
with denied data ceilings instead feeds the normal optional minimization and
mandatory-fact case-(c) rules. The missing-capability refusal applies even
when no protected facts are declared; it is not inferred from a value lookup.
On this host-capability refusal emit exactly one engine-owned WARN message,
`general_host_ceiling_unavailable`, with no interpolated module/request name,
protected value, consent, payload or provider text. It distinguishes the
operator failure from explicit General rejection while leaving their fixed
wire shape identical. Item 13 independently asserts the log and wire outcome
for absent source and absent General answer, plus original deadline precedence.
Check original expiry first: if it wins, emit neither this missing-capability
WARN nor the host-skip warning below. An explicit General rejection emits no
missing-capability WARN. Thus exactly one applies only when a live request
actually takes the missing-capability refusal.

2026-12-22 decision reported by REVIEWER in review 6466194990 supersedes the
ignored-flag proposal: a present General answer with `allow_fetch = false`
skips that owner for the request before any factory, view or hook. Continue
the auction with one operator-log WARN `general_host_execution_denied` per
skipped owner, with no `ext.warnings` entry for that skip. The fixed message
is distinct from case (c) and `general_host_ceiling_unavailable`; it includes
only its compiled module key, never a requested bidder name, module-supplied text or protected value.
For RTD/analytics a false answer refuses that recipient's work before input/
summary construction, credentials or dispatch. This is an extension to
implement in the non-bidder evaluator, not an already-existing recipient gate.
The maintainer's later direct four-choice answer on 2026-12-22 Pacific
confirms this rule; it does not establish runtime acceptance.

Review correction, 2026-12-22: enforce the receiver-writer/protected-reader
co-activation gate at policy construction, over operator-active owners'
immutable declarations across all stages, without host input. Refuse through
the existing `ModuleConfigError` contract at `modules.general`, before any
host query or provider construction. Name its single checked boundary:
`auctioneer_provider::general::GeneralPlan::try_new(
stages: &GeneralStages, registrations: &'static [GeneralRegistration])
-> Result<GeneralPlan, ModuleConfigError>`,
owned by provider's `src/general_plan.rs` and re-exported from `general`.
It first applies the existing `GeneralStages::validate` list/identity rules,
mapping structural failure to the fixed `modules.general` / `invalid` pair;
then checks membership/stage support and the immutable capability conflict.
The result owns bounded ordered lists of static linked descriptor references,
not borrows of caller settings/stage vectors. It has private fields with no
unchecked/default construction or mutators. Refuse
that conflict with exact `{ field: "modules.general", reason:
"protected_reader_receiver_writer_conflict" }`, distinct from unknown/stage
refusals. Factor those checks into the same pure, non-installing
`GeneralPlan::validate_activation` used by generated policy validation and
`try_new`, not two capability algorithms. Core adds `PolicyValidationError::Module(ModuleConfigError)`
to preserve the exact static pair through its public validation error.
`AuctionPlan`'s General slot accepts only this checked plan, never raw stage
lists/descriptors; its existing unchecked bidder-only constructor cannot
manufacture an active General plan. No public field, disabled default or
direct-exchange path can bypass the check or resurrect a retired format.
Qualification/funding remain separate prerequisites, not conferred by
`GeneralPlan`. This replaces the earlier
unapproved request-time co-activation proposal, not an additional path.

Ownership implementation detail, 2026-12-28: name the consuming plan builder
`AuctionPlan::with_general_plan(GeneralPlan) -> Self` and its borrowed accessor
`general_plan(&self) -> Option<&GeneralPlan>`. The slot follows the existing
public-field `AuctionPlan` convention, but accepts only the privately checked
`GeneralPlan` type; the ordinary bidder-only constructor leaves it absent. A
field assignment grants no more execution authority than the consuming builder.
Moving a checked plan
must preserve its five original order buffers without cloning them. Neither
method grants execution, qualified storage or host capabilities. During staged
delivery, a direct exchange call with a supplied General plan but no executable
qualified binding must refuse with the existing unavailable internal category
before dispatch, rather than silently using the bidder-only path. This bridge
does not implement the distinct admitted-General missing-host-ceiling no-bid
contract. The live joins and controllers below now implement that distinct
no-bid outcome; physical adapter certification and real-host acceptance remain
separate activation gates.

Core moves the owned checked plan into `PreparedState.plan`. It separately
projects only the active owners' typed settings into request-owned
`RuntimeModuleSettings`, analogous to its existing `RuntimeBidderSettings`;
factories borrow those owned settings only inside the consuming `run` future.
No returned operation borrows the authoring `AuctioneerAppConfig`, and no
self-referential field, unsafe lifetime extension or retained caller reference
is introduced. Fund both the ordered plan buffers and settings projection
before copying; keep that ownership and parse/projection overlap through the
last stage and authorized analytics handoff. Task-7 independent funding review
is mandatory for each applicability domain. The reviewed native fixture does
not certify a physical adapter or authorize a new reservation or allowance.
Pure policy validation constructs neither
runtime plan/settings storage nor providers. Retain funding for its existing
structural-validation error scratch; do not claim zero allocation on all
validation/error paths. Add
`finite_general_live_processed_orders_outlive_authoring_policy` and
`finite_general_live_receiver_writes_remain_scoped` to the copied-core
cases: prepare inside a settings scope, drop that scope, then execute and
observe the original configured effects/cleanup with independently retained
host services. Do not change the public settings-first preparation API.

Resolve request host answers only after that policy/config/resource-capability
admission and the original expiry check, before views/factories/summary work.
Collect/check every General owner's answer before emitting any skip log.
A missing General answer still has the whole-auction outcome above, not a
skip: for A denied and B missing, emit only the one missing-capability WARN,
not A's skip WARN. A timely missing answer retains that single diagnostic
even when a different owner's read exceeds its synchronous bound. If slow
reads alone make General unavailable while the original auction remains
live, emit the distinct fixed `general_host_read_too_slow` WARN instead.
Neither original deadline expiry nor a request too short to begin the host
read is a missing-capability diagnostic. Missing RTD/analytics answers retain their recipient-work/activation
refusal scope; they do not inherit General's whole-auction response.
Remove host-skipped General owners from the request-eligible execution set
for all stages and from the per-request General-read union for derived
analytics, but never from policy-time co-activation validation. Use every declared stage/
optional fact of each remaining eligible owner. A case-(c) skip or absent
optional value does not remove an otherwise eligible owner's declarations.
Config/admission-time qualification, funding and bounds remain mandatory
even for an owner later skipped. Do not acquire per-invocation view/action/
state reservations for an owner that never runs; only already-funded fixed
refusal bookkeeping may precede the gate. The channel/ordering details are
written corrections for review, not extra reported maintainer decisions.
Independently vary only `allow_fetch` with a present, otherwise permissive
answer for each role. General has no construction/view/hook and its fixed
warning; RTD/analytics have no construction/credential/I/O, and analytics no
summary. Include corresponding all-true positives and prove that a host
answer which would skip a reader or writer cannot lift policy-time refusal;
no host query is reached for that invalid combination. Preserve independent valid work and
RTD's no-invocation/no-new-tmax behavior.
Required copied-core cases, added to the existing `EXPECTED_TESTS` census:

- `effective_policy_refuses_linked_reader_writer_conflict_before_unavailable` calls the public
  `GeneralPlan::try_new` with the known child reader and receiver writer,
  asserting the exact field/reason and no factory/host query. Its paired
  `auction_plan_retains_checked_general_order_and_selected_settings_after_policy_drop`
  positive uses the processed
  writer's non-writing receiver stage and must return the checked plan.
  Core's independent policy negative matches `PolicyValidationError::Module`
  carrying that same pair, not merely any rejection such as
  an unrelated module-settings refusal or an unknown name.
  Inline constructor cases also refuse independently duplicated names and
  overlength lists with the exact structural `modules.general` / `invalid`
  pair, each against a valid adjacent positive, so direct callers cannot
  skip the existing shared list rules.
- `general_host_mixed_denied_missing_prefers_unavailable` uses a valid policy
  with the reader denied and processed writer's answer missing: exactly one
  `general_host_ceiling_unavailable` WARN, zero
  `general_host_execution_denied`, fixed no-bid and no factories/dispatch.
  Vary answer order without changing that result.
- `module_host_fetch_controls_same_programs` pairs false/true answers using
  the identical General constructor-sentinel program: false completes
  normally and true catches the exact sentinel. A separate identical
  `Always` processed-rejection program pair proves true rejects while false
  skips and permits real bidder dispatch, with only the fixed operator skip
  WARN and no wire skip warning. This proves construction and invocation
  independently, rather than changing the program with the permission.
- `analytics_host_skipped_reader_leaves_read_union` keeps the same protected
  reader declaration and a recipient whose host denies only IDs but permits
  its other declared domains. With General `allow_fetch = false`, the reader
  is absent from the union and authorized summary/delivery must occur; flip
  only that General flag to true and require no summary/factory/secrets/I/O.
  Retain the same-program constructor oracle pair as well as actual delivery;
  do not disable the reader in policy or silently grant the recipient IDs.

A legacy bidder caller's absent-ceiling behavior is not an alternative
module path. Compose the local disclosure as follows:

- `deny_ids = !transmitUfpd || !host.allow_user_fpd || !host.allow_ids || us_opt_out || lmt || coppa || gdpr_user_ids_denied`.
- `deny_user_fpd = !transmitUfpd || !host.allow_user_fpd || us_opt_out || coppa`.
- `deny_tid = !transmitTid || !host.allow_tid`.
- Geo is `RemoveAll` for COPPA, otherwise `Coarsen` if precise-geo activity
  or the host geo ceiling denies, or `us_opt_out`/LMT or `sf1_exact_denied`
  applies; otherwise `Pass`.

Supply that resolved local disclosure through a distinct typed constructor
to the shared classification/action kernel, not by inventing a vendor,
borrowing bidder consent results, or passing synthetic `pass_*` values to
the bidder constructor. At a bidder stage, additionally intersect with the
already-applied receiver restrictions; that does not make the local General
decision itself vendor-dependent. The concrete domain mapping is:

| Protected disclosure domain | Required permission / projection |
| --- | --- |
| User FPD | `transmitUfpd` plus the existing user-FPD classification, module US opt-out, COPPA restriction and host user-FPD ceiling. |
| Identifiers | The local `deny_ids` formula above, including both host ceilings, module US opt-out/LMT/COPPA restrictions and approved unusable-consent denial; no bidder `pass_id` result or implicit vendor-derived grant. |
| Precise geo and IP | `transmitPreciseGeo` plus the existing geo/IP classification, module US opt-out/LMT/COPPA restrictions, host geo ceiling and approved user-SF1 restriction. Use the same approved coarsening/removal and IP keep-bit rules, never raw values in place of denied precision. |
| Transaction IDs | `transmitTid` plus the existing request/source/impression TID classification and host TID ceiling. |

These are four disclosure domains, not four `DataAccess` fields. For
enrichment/analytics declarations, the existing `ufpd` requirement covers both
user FPD and identifiers; `precise_geo` covers geo/IP and `transaction_ids`
covers TIDs. It is a requirement group, never a joint permission grant:
independent host ID/user-FPD ceilings and domain restrictions still apply.
For recipient `ufpd = "required"`, both effective domain permissions must be
available before construction: ordinary user FPD **and** identifiers, not
either one. This does not invent mandatory presence of every possible field;
the provider's separately declared required input facts still govern presence.
`optional` keeps each permitted domain independently minimized; `omit`
supplies neither. Recipient controls include all four independent permission
combinations, LMT alone denying only IDs, US opt-outs denying both IDs and user
FPD, each host ceiling separately, and
no-construction/no-secret/no-I/O assertions on the required split case.
When SF1 enforcement applies to the recipient without an exception/basic
downgrade, exact-geo permission requires all three: its manifest SF1
declaration, its GVL vendor record's SF1 declaration and the user's opt-in.
A manifest is a requirement, never a substitute for the vendor's GVL entry
or a privacy grant. The real recipient evaluator's inline controls are
`recipient_exact_geo_requires_declared_sf1`,
`recipient_exact_geo_requires_gvl_sf1` and
`recipient_exact_geo_requires_user_sf1_optin`: each starts from a granted
vendor/purpose/GVL/host/activity positive under enforced SF1, changes only
the manifest declaration, vendor 8's GVL `specialFeatures`, or parsed user
opt-in respectively, and asserts the exact grant is withheld. These are
derivation controls, not the gate's injected-effective-grant matrix. Keep
one copied-core `analytics_derived_sf1_optin_controls_summary` pair: hold
General's host geo ceiling denied in both runs (so its optional IP is coarse),
hold IDs and every other permission fixed, vary only user SF1 with recipient
SF1 still declared, and require the derived-analytics gate to suppress the
negative's summary/factory/credentials/I/O against its authorized positive.
No unimplemented `identifiers` key is accepted. General's exact-fact
map below replaces its class-only requirements, not these independent
disclosure decisions.

The stage's immutable manifest partitions its declared input facts into
mandatory and optional access. Each mandatory entry names the exact required
fact and its class; operator settings cannot promote optional access or change
that requirement. None of these four protected domains is mandatory merely
because the role is General: each is optional unless explicitly required by
that stage's definition. Undeclared access is unavailable. For mandatory
precision/identity, a coarsened or removed value does not satisfy the required
fact. Denied, absent or unevaluable mandatory facts produce the stage's
explicit case-(c) non-invocation outcome above; optional facts are omitted or
coarsened exactly as their classification permits and the module runs on the
minimized view. Build the view by selecting permitted fields before copying,
not by copying everything and scrubbing afterward. An absent activity rule
never widens the underlying request or host ceiling. #69 must bind these
views to the same classification source, including any later field additions.

A module cannot change consent, recipient decisions or a receiver's permission
by writing a request restriction. If General later gains I/O/disclosure, that
requires a new reviewed recipient contract with the same vendor/purpose and
host-ceiling rules as enrichment/analytics; this version refuses that capability.
No new activity name or implicit vendor identity is introduced.

Item 13's named copied-core case
`local_general_gdpr_without_bidder_consent_reads_exact` supplies this exact
positive oracle: on GDPR-applies
traffic without any bidder-vendor consent, independently allowed local
processed-General activities and host ceilings expose declared present ID
and exact geo facts when the originating consent is usable and the user's
SF1 opt-in is present under enforced SF1. The full formula matrix below is
owned by the inline privacy evaluator units, not additional composed reader
manifests. Vary missing SF1 opt-in separately
from unusable consent: the former coarsens geo without independently denying
IDs; the latter withholds IDs and coarsens geo when SF1 is enforced.
Independently switch SF1 enforcement off while retaining GDPR enforcement:
with usable consent but no SF1 opt-in, exact geo passes; with unusable
consent, IDs are withheld but exact geo still passes. Keep all other local
activities/ceilings permissive and the exact fact present in both controls,
so dropping `sf1_enforced` cannot satisfy the same expectations.
Keep an out-of-scope control so an unusable string alone does not become a
new denial. Test CCPA with `nosale: ["*"]` and otherwise permissive
activities/host decisions; General still withholds IDs and coarsens geo.
An absent host-ceiling source and a present source returning no General
answer independently refuse activation with the stated case-(b) outcome
before any factory/view/hook or bidder dispatch. Test both independently of
each present-but-denied ceiling and of a present, explicit permissive answer.
Denying the user-FPD ceiling withholds both user FPD
and identifiers, even if the ID ceiling alone allows. Denying only the ID
ceiling withholds IDs without suppressing otherwise permitted user FPD.
Include this split as its own evaluator-owned item-13 control, independently of activity,
CCPA/LMT/COPPA and the bidder vendor result.
The bidder-stage view still withholds anything denied to that receiver.
No bidder `pass_id`/`pass_geo` result decides the local positive control.
Test protected-reader/string-writer composition using the fixed original
writer scope, so a removed entry cannot become a cross-owner string input
or a resurrection oracle. Use the permitted synthetic reader/writer
descriptors over the single canonical fake. The writer must compute its
blocking string from the exact roster it receives, not emit a constant.
Independently vary a reader exclusion while retaining the same original
roster; both configured orders must leave the writer's received roster and
derived string at the original baseline. A separate sensitivity control
supplies the narrowed roster directly and requires a different string.
This proves the writer can detect that leak rather than passing vacuously.
In each composed order also prove that the reader actually committed its
exclusion: use a receiver with exactly one original receiver/impression entry;
that receiver is not dispatched and its fixed General-drop warning is present.
Assert invocation through the conditional program effect and prove the
pre-General baseline included that sole entry. A skipped/tainted/noop reader or
an entry already absent before this invocation is not the positive oracle.

#### Typed protected request facts (design approval reported, 2026-12-21)

Maintainer direction, 2026-12-19: extend General with reviewed typed
protected-data views in this PR rather than deferring positive-access
acceptance. REVIEWER reports the maintainer approved the exact packet at
`df703c7` in two later 2026-12-21 Pacific answers (review 6454984462): typed
per-stage facts and their hard cut, write flags/owner-wide ban, per-fact
analytics binding including exact-capable geo, fixed pre-General writer view,
and shared view construction/precision rules. Record that as reported
approval, not a direct CREATOR-session answer or runtime verification.
The maintainer directly confirmed that exact packet in the 2026-12-22 Pacific
four-choice answer recorded above. Test/harness corrections remain implementation
obligations, not part of an inferred waiver or a second compatibility path.

Add `data: Option<&'a GeneralData<'a>>` to `ProcessedFacts` and `BidderFacts`.
No response stage gains this member. `None` means this stage declares no
protected inputs. With declarations, the engine supplies a minimized record
even when every optional fact is absent. It constructs no denied string or
request copy. The fixed record is:

```rust
struct GeneralData<'a> {
    user_keywords: Option<&'a str>,
    user_id: Option<&'a str>,
    buyer_uid: Option<&'a str>,
    device_advertising_id: Option<&'a str>,
    user_coordinates: Option<Coordinates>,
    device_coordinates: Option<Coordinates>,
    device_ipv4: Option<Ipv4Fact>,
    device_ipv6: Option<Ipv6Fact>,
    source_tid: Option<&'a str>,
    impression_tids: &'a [ImpressionTid<'a>],
}
enum Precision { Exact, Coarse }
struct Coordinates { latitude: f64, longitude: f64, precision: Precision }
struct Ipv4Fact {
    address: std::net::Ipv4Addr,
    keep_bits: u8,
    precision: Precision,
}
struct Ipv6Fact {
    address: std::net::Ipv6Addr,
    keep_bits: u8,
    precision: Precision,
}
struct ImpressionTid<'a> { original_index: usize, value: &'a str }
```

These types expose no raw extensions, EIDs, user-data objects, consent,
credentials or unrestricted `User`, `Device` or `Geo`. Strings borrow only
admitted canonical typed slots; shadow/extension values cannot substitute for
a missing typed value. No UID resolution, cookie fallback, generated TID or
request-ID substitution is introduced. Nonempty required strings must exist
in the current stage's scope. Optional malformed/empty facts are omitted.
Coordinates require a finite, valid pair; half a pair does not satisfy the
fact. Impression TIDs retain original scoped indices: optional access emits
only present permitted entries; required access requires a nonempty scope
and a present permitted TID for every scoped impression.

Bind the closed `GeneralFact` identifiers to these existing owners. This is
an allowed-input inventory, not a second disclosure-classification table:

| Fact | Typed source / shared authorization owner |
| --- | --- |
| `user_keywords` | `User::keywords`, `FieldId::UserKeywords`; the compiled user-FPD delegate and its activity/regulatory/host ceilings. |
| `user_id`, `buyer_uid` | `User::{id,buyeruid}`, `FieldId::{UserId,UserBuyeruid}`; the local `deny_ids` formula in Local data permission, including both host ceilings, never the bidder's `pass_id`. |
| `device_advertising_id` | `Device::ifa`, `FieldId::DeviceIfa`; that same local `deny_ids` formula, intersected with the receiver restriction at bidder stage. |
| `user_coordinates`, `device_coordinates` | The corresponding typed `Geo::{lat,lon}`, their parent field and `GeoLat`/`GeoLon` descriptors, shared `GeoMode` and coordinate transform. |
| `device_ipv4`, `device_ipv6` | `Device::{ip,ipv6}`, `DeviceIp`/`DeviceIpv6` descriptors, shared IP transformation and configured keep bits. |
| `source_tid`, `impression_tids` | The same exact `Source::tid` and `ImpExt::tid` ownership selected by `scrub::fields::tid`, through a shared read/clear field binding; never a duplicated independent TID path list. |

Extract or reuse the existing pure `scrub::decision::action` and transform
operations; do not call the mutating scrub on a whole-request clone. Parent
removal dominates a permitted child. Changes to the compiled descriptor's
shape/class, accessor ownership or TID binding must refuse the affected view
until its binding is reviewed. A future protected model field is not silently
added to this fixed API.

For exact geo/IP requirements, only the authorized, untransformed input to
this stage satisfies the fact. Processed-stage precision follows its General
disclosure. Bidder-stage precision must additionally intersect the original
receiver's disclosure already applied during scrubbing: pass that immutable
disposition alongside the scoped input. Neither surviving values nor equality
before/after a transform proves exactness. Never recover the original value
withheld from a receiver to satisfy its later General hook. If exact access
is optional and the existing rule requires a
transform, expose only a correctly marked coarse fact. A required exact fact
refuses instead. A declared coarse requirement always applies the shared
transform, even when exact access is permitted; it never upgrades to exact.
Parent removal omits the child. Preserve the shared COPPA behavior precisely:
remove coordinate facts with their Geo parent, but mask IP through the
existing IP transform; do not invent a General-only IP-removal policy. If
configured IP keep bits retain the complete
address, do not label it coarse: omit an optional coarse fact or refuse a
required one, without changing the operator's existing keep-bit policy.
The same distinction holds when rounded coordinates happen to equal their
input: precision records the applied authorization/transform, not an inferred
number of significant digits.

Item-13 unchanged-value controls hold disclosure at `Coarsen`: an already-
rounded coordinate pair (for example 51.5/-0.12) and an already-masked IPv4
value (for example 192.0.2.0 with 24 keep bits) each independently refuse
required exact access under case (c), but produce a coarse-tagged fact for
optional exact access. Verify before-state presence and equality of the
transformed numeric/address value; equality must not upgrade its precision.
Separately use full-width IPv4 and IPv6 keep bits: optional coarse access
omits the fact and required coarse access refuses. These are distinct from
malformed/absent data and from receiver-denial controls.
Own the full precision/presence/requiredness matrix as inline unit tests in
the exchange view builder (`src/general/view.rs`), passing closed
`GeneralFactRequirement` values directly to that private builder. These do
not mutate a discovered descriptor or build a child per matrix row. Through
the three fixed descriptors, keep representative real-admission cases for
optional-exact observed as coarse and a mandatory-fact case-(c) non-invocation.
For the coarse observation change only General's host `allow_precise_geo`
to false, retaining `allow_fetch = true`, usable consent, user SF1 opt-in
under enforced SF1 (or explicitly unenforced SF1), allowed IDs and
false CCPA/LMT/COPPA; use IPv4 keep bits below full width (the existing 24-bit
setting suffices). Do not coarsen via a rule that also denies required user_id.
The reader's conditional exclusion/rejection program observes the relevant
present fact/precision via its allowed routing effect; denied mandatory facts
instead leave the receiver dispatched with the fixed case-(c) warning. The
negative receiver program is `Always` rejection, including with missing data;
an absent required fact cannot hide a wrongful callback. The corresponding
permitted-fact run uses that identical program and must reject the receiver.
Hold other predicates/scopes valid and change only `allow_precise_geo`;
retain the separate precision-predicate positive as well.

Round-4 declaration, approval reported for 2026-12-21 Pacific: the explicit write flag
below defines the already-approved co-activation gate without overclassifying
mask-only owners. Its concrete representation is included in the reported
protected-view approval above, not a separate runtime or funding approval.

Replace General's separate `stages: Vec<GeneralStage>` and class-only
`data_access` with one build-time map from `GeneralStage` to
`GeneralStageInputs { facts: Vec<GeneralFactRequirement>, may_add_blocking: bool }`.
A requirement
names one closed fact, `access = "optional" | "required"`, and, for the four
geo/IP facts only, required `precision = "exact" | "coarse"`. Other facts
forbid precision. A stage entry with no facts declares no protected access.
Response-stage entries must have no protected requirements. The write flag
is required explicitly for every declared stage, with no default or legacy
inference. `true` is allowed only for the two request stages; response stages
require `false`. Refuse a descriptor combining any protected requirement
with any `true` write flag, even across different or operator-inactive stages.
Refuse unknown facts, duplicate facts, contradictory precisions, omitted/invalid access,
old General `data_access`, and the old stage-list form. Operator settings
cannot change these immutable requirements. Enrichment/analytics keep their
separate reviewed recipient declarations and class requirements.

The generated `GeneralRegistration` retains key, resource contract and
borrowed factory, but replaces its old stage slice/data-access fields with
one `stages: &'static [GeneralStageRegistration]`, each containing its stage
and exact fact requirements plus the explicit write flag. Derive stage support,
validation and invocation from this same map, through `quote!`/`syn`; no second list or compatibility
reader remains. Configuration still does not construct a provider or grant
access. Reuse the existing synthetic compiler consumers and literal oracles
to prove independent owners/stages/requiredness and the retired forms'
refusal; do not remove their prior borrowing or serving-exclusion assertions.

Prevent the new reads from becoming an unrestricted output channel: an owner
with any protected-fact requirement at any stage may keep/reject and, at the
processed stage, restrict existing membership, but cannot call `add_blocking`
at either request stage. The engine taints and discards that stage's whole
transaction under case (a) on such a call, even if its optional facts happened
to be absent or this particular stage declares none. The restriction is owner-wide so
cross-stage state cannot turn an earlier protected read into a later string
write. Derive this prohibition from every immutable declared stage, even if
an operator did not activate that stage. An owner without protected requirements
can write only at stages declaring `may_add_blocking = true`; an undeclared
`add_blocking` also taints the whole invocation under case (a), even if the
callback ignores the returned error. No observed-call inference can grant a
capability. A stage with `false` may still keep/reject or mask within its
ordinary scope. Thus mask-only receiver owners can coexist with protected
readers, rather than being overclassified as blocking writers.

Cross-owner correction for review, 2026-12-20: preserve configured execution
order, but give every owner whose processed stage declares
`may_add_blocking = true` the **pre-General,
post-privacy participation view**. Its requested entries and impression roster
do not reveal a prior protected reader's membership changes. Prior permitted
blocking additions may remain visible, since protected-reading owners cannot
make them. Scope validation and reserved writer capacity use that same fixed
baseline, not the retained membership mask; actions still intersect the
current mask and can never resurrect an entry. This closes that
processed-stage input channel; it is not a receiver-stage or analytics
noninterference claim.
Do not reorder modules or rerun discovery to obtain this view.

Additional channel gates, directly approved by the maintainer during this
2026-12-20 round-2 repair:

- A receiver-stage blocking writer (an owner whose immutable `bidder_request`
  entry declares `may_add_blocking = true`) must not coexist with an active General
  owner declaring any protected read. Reject that activation combination
  at policy construction with no host input, using immutable capabilities
  across all of each operator-active owner's declared stages, including inactive stages and optional
  facts. Do not condition this gate on observed protected values or presumed
  statelessness. This closes a writer remembering the processed baseline,
  observing survivor-dependent receiver invocations, then encoding another
  receiver's exclusion in strings. No fresh-instance funding exception or
  unenforced ban on interior mutability substitutes for this capability gate.
- Treat analytics' truthful outcome and actual counts as derived disclosure,
  not harmless unprotected bookkeeping. Before constructing any summary,
  require that recipient's declared access and immutable privacy/host
  authorization to permit every protected domain and precision declared by
  the active General owners that can affect routing. Derive this conservative
  requirement from declarations, not observed predicates or whether a secret
  value changed a count. If it cannot be established, do not construct/invoke
  that analytics recipient, resolve credentials or dispatch. Do not substitute
  inaccurate baseline counts or move the data into diagnostics. The bounded
  owned authorization for this gate must be funded and retained across the
  existing post-response handoff; no raw protected payload is retained.

Per-fact recipient binding for this gate, design approval reported for
2026-12-21 Pacific in the same protected-view packet:

| General routing input | Required analytics declaration and effective authorization |
| --- | --- |
| `user_id`, `buyer_uid`, `device_advertising_id` | `ufpd != omit` and effective identifier permission. User-FPD permission alone is insufficient. |
| `user_keywords` | `ufpd != omit` and effective user-FPD permission. |
| `source_tid`, `impression_tids` | `transaction_ids != omit` and effective TID permission. |
| Any coordinate or IP fact, exact or coarse | `precise_geo != omit` and effective exact-geo/IP permission, as expanded below. |

Require the conjunction for every declared routing fact, not a single
class-level allow bit or permission to copy one value. Existing recipient
requiredness rules remain independent: a required `ufpd` declaration still
needs both user-FPD and ID authorization. For this gate, optional and required
access each need the specified effective permission; neither permits a denied
summary. Recipient authorization uses its existing vendor/purpose/SF1 and
host/activity/regulatory composition, never General's vendorless local formula.

Review clarification, 2026-12-28: under active GDPR enforcement, an identifier
grant also requires at least one established purpose in 2 through 10, using the
shared consent/LI legs, their publisher restrictions and forced purpose/vendor
enforcement. A manifest's Purpose-1 work basis alone cannot grant identifiers.
Do not apply bidder exceptions or basic-enforcement downgrades to this recipient
rule. Preserve the separate work, user-FPD, TID and geo grants. Declared non-geo
special features (2 through 12 in the existing accepted vocabulary) require
both the user's opt-in and the recipient's GVL declaration for work under that
enforcement. SF1 retains its existing exact-geo/coarsening rule, including its
independent enforced opt-in and vendor-declaration checks; this does not turn
loss of precise geo into a new whole-work refusal. No recipient requirement
may be silently ignored and no discovery vocabulary is widened or narrowed.

Any declared General coordinate or IP read,
whether exact or coarse, requires the analytics recipient's
`precise_geo != omit` and an effective authorization permitting exact
geo/IP. Coarse-only permission does not satisfy this conservative initial
class gate, even when every reader declares coarse precision. An access
declaration alone never grants that authorization. This uses the existing
recipient key rather than inventing a coarse-only key or inferring precision
from data values. A denied declaration, a denied effective grant and a
coarse-only grant each suppress summary construction independently; an
authorized positive must first prove the other declared routing domains
are permitted too. The reported packet approval, not the earlier abstract
channel-gate approval alone, covers this binding. The implementation is recorded
below; approval alone is not implementation or qualification evidence.
Independently pair an active ID reader with an analytics recipient whose
`ufpd` declaration is optional and whose user FPD is permitted but IDs are
denied only by that recipient's host `allow_ids = false`. Keep General's own
host answer, LMT/CCPA/COPPA, recipient user-FPD/geo/TID permissions and all
other inputs unchanged. Require no summary/factory, credential lookup
or dispatch; change only that recipient ID ceiling for the corresponding
positive. Keep request-wide LMT as a separate policy case, not the independent
recipient-ID oracle.
Also vary TID declaration and effective TID permission independently. A
counts-only recipient of a coarse geo reader still needs the exact-capable
grant, including recipient SF1 declaration and user opt-in when enforced by
its existing evaluator. These conservative consequences belong to the
reported packet decision, not an implied earlier channel-gate approval.

The two channel restrictions and their reviewed write-flag/per-fact bindings
are implemented. Item 13 verifies the receiver-writer combination refusal
before any factory call and independent analytics-recipient permitted/denied
cases before summary construction. Physical adapter qualification and real-host
acceptance remain required; implementation is not a readiness certificate.

The remaining approved information flows are routing outcomes: protected
readers may narrow current membership, later protected readers may see that
narrowed scope, and each surviving receiver sees its own inclusion or
absence; an analytics recipient can observe truthful derived outcomes/counts
only through the separately authorized gate above. These outcomes are not
permission to publish identifiers or derived
identifying strings. Item 13 must test a protected reader followed by a
string writer, including different read permissions, reversed ordering and
already-excluded original indices. Bind the two synthetic immutable owners
to the canonical fake, and use roster-dependent writes plus the independent
sensitivity control above, and verify the reader's committed exclusion in
each composed order. The receiver-writer refusal uses the distinct third
`fake_general_receiver_writer` descriptor, with the explicit immutable
`bidder_request.may_add_blocking = true` capability; the processed writer's
descriptor never changes. Its already-declared receiver stage has that flag
false and supplies the mask-only coexistence positive, including a valid
`RejectReceiver` effect with an independently surviving sibling.
The direct channel-gate approval covers
these restrictions on the explicitly listed routing effects. Exact view
bindings and all implementation/funding still require current-head review.

Approved residual-flow clarification, directly confirmed 2026-12-21 after
the OpenRTB/PBS comparison, not inferred from the earlier gate approval: a protected
processed rejection can suppress later RTD invocation; data-dependent General
execution time can affect the construction instant and outbound millisecond
`tmax`; fixed caller-visible General drop warnings/outcomes reflect the
permitted routing decisions. These are timing and caller/routing residuals,
not permission to publish protected payloads or identifying strings. Compiled
module code is trusted, not sandboxed: `&self` and per-request factories
cannot prevent a provider from violating the ban through a process-global
`static`, equivalent cross-request state or within-request, cross-stage
instance state beyond the explicitly typed, bounded blocking state permitted
under [Closed typed changes and cross-stage state](#closed-typed-changes-and-cross-stage-state).
Provider review/qualification must
reject such state, including non-identifying bits derived from protected
reads that influence a later response mask; interior mutability is not an
exception. This is review-enforced trusted-code policy, not a new allowed
routing residual or a choice to retain protected-derived state. This API
does not claim engine-enforced isolation of hostile compiled code or formal
cross-request noninterference. Retain the
cross-request-state and payload bans and both mandatory channel gates.
Later 2026-12-21 Pacific decision, reported by REVIEWER in review 6454984462:
retain this review-enforced within-request cross-stage restriction rather
than constructing a fresh instance per stage. `OwnBlockingState` remains
engine-held/passed through the typed response facts; the decision does not
permit arbitrary instance state or protected-derived response-mask bits.
The maintainer directly confirmed this state/lifetime decision in the
2026-12-22 Pacific four-choice answer recorded above.
This accepts only these narrow residuals; it is not blanket security-risk
acceptance; the separately reported protected-view design approval is above.
Do not activate those views until their remaining written review, funding
and implementation gates close.

Do not retain protected payloads in
the module instance, `OwnBlockingState`, response facts, diagnostics or
analytics, whether borrowed, copied, transformed or represented by identifying
derived state. The engine may retain only the accepted membership/rejection
outcome and independently bounded non-identifying bookkeeping. Selection can
depend on authorized facts;
this is a closed-output contract, not a claim of formal noninterference.
The channel restrictions above are directly approved contract requirements,
not evidence of an activated or qualified runtime implementation.

Before invocation, require all mandatory facts, privacy and role/name host
ceilings, funded projection/action/state storage and the existing timing
window. Keep the same original recipient decision; no second GDPR parse or
fictitious vendor is permitted. Add independent positive/denial/coarsening,
missing-fact, wrong-stage, old-form and forbidden-output controls to item 13.
Retain the original five-stage acceptance. Response views expose no protected
request facts; across stages the owner may retain only the typed blocking
state allowed under
[Closed typed changes and cross-stage state](#closed-typed-changes-and-cross-stage-state),
not any additional
protected-derived request state. The retention rule is review-enforced as
specified in the trusted-code paragraph, not an engine guarantee inferred
from `&self` or from the absence of a response-view field.

#### Response processing and timing

Keep `BidderFanout::send_all`, batch completion and the single existing decoded
charge. With or without General enabled, responses enter the existing
post-collection decode/validation pass; this contract adds no per-completion
fanout API or second batch path. Raw-bidder-response hooks run at their typed
decode boundary in original plan order, all-processed hooks after validation,
and auction-response hooks after the engine's normal stable selection.

Use qualified synchronous per-call work/input/stack/storage bounds and admitted
capacity for these hooks, not a fresh remaining-deadline check per candidate.
A response already accepted by transport is not dropped solely because the
original network cutoff elapsed while a sibling was pending. Network waits
remain bounded by that cutoff; ordinary bounded response finalization may
follow it, just as today. Hook work cannot reset time, introduce I/O, change
outbound tmax, or survive operation abandonment. Engine-owned capacity/work
admission failure retains case (b)'s declared scope; a callback error/timeout
instead discards its transaction and continues, never impersonating that
engine guard. Missing work qualification still refuses activation.
Request-stage work must preserve the validated bidder window or fail closed.
Only actually invoked enrichment selects the enrichment-only `tmax` rule below.

#### Client outcomes and analytics

Valid explicit processed-request General rejection, or an engine-owned
required-capacity/window failure or missing General host-ceiling capability
in that whole-auction scope, returns HTTP
**200** with the admitted request
`id`, empty `seatbid` and fixed `nbr = 0` (Unknown Error); it contains no
module-supplied message or sensitive reason. Omit `cur`; retain only ordinary
truthful, visibility-authorized response metadata/statuses in `ext`, with no
General-specific error text, invented upstream status or winner-only output.
This is the explicit generic no-bid policy, not a claim that OpenRTB requires
this reason for every guard.
Review reconciliation, 2027-01-02: an engine-owned General refusal emits fixed operator WARN `general_engine_unavailable` once per stage per auction; it adds no sensitive wire reason. A known missing/slow General host answer keeps its existing single host diagnostic instead of an additional engine diagnostic. Callback, required-fact, action and work warnings emit once per reason/stage/compiled-owner combination per auction, while response warnings remain per receiver. A request hook exceeding its synchronous work limit names the compiled owner and stage before applying a protected-window refusal. Request-stage diagnostics stay silent once the original auction deadline wins. Response-stage engine failures remain visible after that deadline because raw/aggregate/final processing still runs; explicit policy rejection stays quiet.
[OpenRTB 2.6 response signaling](https://github.com/InteractiveAdvertisingBureau/openrtb2.x/blob/main/2.6.md#objectbidresponse)
permits a no-bid response with `nbr`; its referenced
[reason list](https://github.com/InteractiveAdvertisingBureau/openrtb/blob/master/OpenRTB%20v3.0%20FINAL.md#list_nobidreasoncodes)
defines 0. Existing malformed/pre-admission failures retain their HTTP/error
precedence and are not converted to this response.

Explicit whole-auction rejection/fail-closed failure is distinct from a valid
mask or receiver-local drop that merely leaves no bidders or bids. Preserve
the existing [Appendix E.5 response rows](2026-05-21-auctioneer-openrtb-server-design.md)
by name; this contract does not amend them:

| Case | Status | `seatbid` | `nbr` | `cur` | `ext` |
| --- | --- | --- | --- | --- | --- |
| Valid explicit processed-request rejection, engine-owned fail-closed whole-auction capacity/window failure, or missing General host-ceiling capability | `200` | `[]` | Unknown Error (`0`) | omitted | Ordinary permitted response metadata and independently truthful prior diagnostics only; no General reason text, fabricated upstream row or winner-only output. Missing host capability additionally emits the fixed operator-only log specified above, never a new wire reason. |
| General masks/receiver drops leave no dispatch: E.5 "No live bidders (all dropped by split / privacy / limits before dispatch)" | `200` | `[]` | `NoBidInvalidRequest` | omitted | `ext.warnings` per dropped bidder, using a fixed bounded engine-owned General-policy rejection classification for General drops; ordinary permitted metadata remains. |
| Valid response masks/drop actions leave no bids after dispatch: E.5 "Live bidders, responded with no bids" | `200` | `[]` | unset | omitted | No General diagnostic row; retain independently truthful prior errors/warnings and ordinary permitted metadata under their existing rules. |
| Wrong-typed optional bid metadata with a permitted General response reader | Existing engine outcome | Valid sibling bids remain eligible | Existing engine reason | Existing engine currency | One funded code-10999 `general bid metadata invalid` warning per offending receiver; no rejected values. No metadata filtering when response readers are absent or host-denied. |
| Engine-owned fail-closed receiver-scope capacity failure leaves no bids after dispatch: same E.5 "Live bidders, responded with no bids" shape | `200` | `[]` | unset | omitted | Fixed bounded engine-owned per-receiver warning plus ordinary truthful permitted metadata/prior diagnostics; no fabricated upstream seatnonbid. |
| Callback error/timeout, or a discarded/uninvoked hook under cases (a)/(c) | Existing engine outcome | Existing engine result | Existing engine reason | Existing engine currency | Fixed bounded warning only; preserve the current input and any earlier committed hook effects. No implicit auction/candidate rejection. |
| Host-denied General owner (`allow_fetch = false`) | Existing engine outcome | Existing engine result | Existing engine reason | Existing engine currency | Unchanged ordinary response metadata/diagnostics; no wire warning for this skip. Emit only the fixed operator-log WARN after confirming all General answers are present, as specified above. |

A rejected bidder request is not dispatched; a dropped candidate is absent
from selection and `seatbid`. Preserve independent valid siblings and normal
engine ordering. General-caused pre-dispatch bidder drops get the existing
engine-owned per-bidder warning, including when a sibling survives; the
warning cannot contain arbitrary module text, predicates or protected values.
#69 specifies its fixed typed classification within the existing bounded
diagnostic contract, not a new unbounded error channel. Do not invent
`seatnonbid` rows claiming an upstream no-bid/error. Existing independently
truthful status rows retain their request-controlled visibility. If every
live bidder actually transport-failed, retain E.5's "Live bidders, all
transport-failed" result and its real errors rather than relabeling it as
General rejection. A no-op hook does not overwrite an unchanged no-bid reason.

Engine-owned capacity failures retain their declared scope and valid siblings.
A valid filter dropping all candidates adds no failure warning. Callback
errors/timeouts discard their staged change, not the receiver or auction.
An invalid aggregate action follows case (a); the final hook exposes no
action or veto. Never relabel a hook error as a funding failure or erase
an earlier valid commit.

For request-stage General work, sample the original cutoff before invocation
and after the bounded synchronous call, before exposing a result. If the
cutoff is already exhausted, the existing tmax-expired short-circuit outcome
wins over General's generic no-bid or drop result. Do not refresh time or
pretend a timer preempts Rust execution. While the cutoff is still live,
failure to preserve the shared protected bidder window below rejects the
stage's declared scope, never skips a required guard. Response-stage hooks
keep their accepted bounded post-collection rules; this adds no per-candidate
network-deadline gate.

These are terminal outcomes of admitted auctions. On successful response
completion, authorized analytics may observe their bounded outcome category
and actual admitted/attempted/successful/failed counts under its existing
post-response contract. A pre-dispatch rejection has zero attempts. No
analytics starts for malformed input or an incomplete/abandoned response.
The final General stage observes the selected result but has no veto over
winner side effects. Those side effects remain under the engine's existing
selection, authorization and egress rules; observation creates no new gate.

#### Reference fit controls

An `ortb2blocking`-equivalent control uses bidder-request typed fills/additions
for `badv`/`bapp`/`bcat`/`cattax`/media blocking fields, retains its effective
receiver-local restrictions, then drops matching decoded candidates at the
raw-bidder-response stage. Preserve nonempty publisher blocks, the effective
taxonomy (including absent `cattax` = 1), malformed-value refusal and valid
siblings. The structural boundary expresses those changes without a JSON
change set, raw body, vendor fiction or transport extension; exact protocol
port rules and any unsupported reference behavior must be recorded by its
future concrete implementation, not claimed shipped by this fake control.

A `rulesengine`-equivalent control evaluates permitted normalized media/facts
at processed-auction-request and produces typed include/exclude masks over
the original requested bidders. The pinned reference's `includeBidders`
change set intersects existing entries rather than creating new bidders.
This supports that routing effect while preserving the plan. Arbitrary
request JSON edits, external model fetching/cross-request caches, unreviewed
protected-field predicates and unrestricted PBS hook parity are excluded.
#69 supplies owner-local controls and #85 composes these shapes using the
single capable `fake_general`, RTD, bidders and post-response analytics.
Neither control changes generic #266 scope or adds a dependency to it.

## Privacy and capability checks

Enrichment uses `Component::Rtd` and `enrichUfpd`; analytics uses
`Component::Analytics` and `reportAnalytics`. Reuse the shared activity
evaluator, but an absent activity rule is not sufficient authorization.
Each definition declares an evaluable recipient TCF vendor identity and
required purposes. `auctioneer-privacy` evaluates that recipient's applicable
vendor/purpose consent, the module-only US opt-out decision above, COPPA and LMT restrictions, together
with category-specific transmission rules and a recipient-specific host ceiling.
The host ceiling addresses the non-bidder role/name/recipient; a bidder-name
lookup or another bidder's permission is not an implementation of that ceiling.
Applicable denials intersect; modules cannot override any of them. This extends
the current bidder-keyed evaluator rather than claiming it already supplies
these checks for non-bidder recipients. #69/#98 own its implementation controls.

Maintainer amendment, 2026-12-28: a module US opt-out restricts data rather than
refusing work. Withhold identifiers and user FPD, coarsen precise geo and IP,
and do not change transaction-ID permission. An unreadable active US section
alone does not refuse enrichment or analytics. A recipient declaring
`ufpd = "required"` still refuses under the existing required-fact rule; a
General stage requiring a withheld fact retains its existing non-invocation
outcome. The same restrictions apply to an existing US Privacy opt-out.
LMT and COPPA handling stay unchanged. No codec or bidder-policy change is
part of this amendment; bidder handling remains with #38 and decoding with
#62-#67.

For both General and the real recipient evaluator, add independent controls
for section 7 present/active versus the same string with an empty SID list;
listed-but-missing section 7; an active section above 12; ignored `-1`, `3`
and `4`; GPC `"1"` versus `"0"` and absent without GPP; and LMT alone retaining
user FPD. Assert IDs/FPD withholding, geo coarsening, unchanged TID permission,
permitted non-required work and required-UFPD refusal. For every new signal,
hold the GDPR inputs fixed and assert identical bidder decisions. Retain
sections 2/6 controls. Independently test each opt-out source, including
malformed USP, with host enforcement false, account enforcement disabled and
channel enforcement disabled. Modules remain restricted and bidders match
their no-new-signal/gated behavior; each pair includes a no-opt-out positive.
Change only the existing recipient CCPA row's user-FPD
expectation from true to false; its work, ID, TID and geo expectations remain.

Other missing or unevaluable recipient identity, purposes, required regulatory
facts or the required host ceiling refuses the work. Embedded hosts that cannot
provide a recipient ceiling refuse the affected activation; they do not fall
back to activity-only permission. On GDPR-enforced traffic, no activity rules
and no vendor consent must deny before construction, credentials or dispatch.
A present recipient answer with `allow_fetch = false` likewise refuses RTD
or analytics before provider/input/summary construction, credentials or I/O.
The non-bidder evaluator must implement this extension, with a true positive
and a false-only negative for each role. Missing recipient answers keep this
recipient-work/activation scope, not General's whole-auction outcome.

Resolve permission before constructing projected input, patch workspace,
analytics summary/payload, looking up credentials or dispatching I/O. Only
already-funded fixed refusal bookkeeping can precede that gate. Do not build
prohibited data and redact it later. Analytics carries the same resolved
request decision into its post-response lifetime, without a second resolution.

Only declared capabilities are bound. Missing mandatory capabilities reject
activation. Transient exhaustion skips only optional RTD or analytics work;
General engine-capacity/window failure instead rejects its declared scope
under case (b). This is distinct from a callback error or the approved
case-(a)/(c) non-commit outcomes; none grants additional data access.
Analytics requires an explicit response-completion signal and bounded host
post-response execution, timing, transport and funding capabilities on each
adapter and embedded host. Compilation or a provider's separate API does not
prove that binding. Existing HTTPS/SSRF, destination and body/response limits
still apply; modules get no raw secrets or arbitrary I/O. Module manifests
reject secret-reference declarations pending the reviewed projection under #69.

## Ordering, deadline and delivery ownership

General processed-request hooks run after privacy and before serial RTD;
their committed changes precede projection-charge reservation/materialization.
Separately pre-funded General bidder-request hooks follow receiver scrubbing
and legacy projection and precede the repeated construction-limit check,
schema admission, credentials and serialization, under #69's approved receipt
amendment. Response hooks run synchronously in the existing
post-collection decode/validation/selection pass at the declared boundaries.
The response completes before analytics starts. Analytics then executes serially
in configured order within the explicit post-response owner described below.
There is no module-parallel scheduler or analytics wait on the response path.

### Enrichment and the bidder window

Implementation decision, 2026-12-19: the maintainer selected required operator
timing settings in the existing runtime publication, with no numerical defaults.
`ModulePolicy` gains optional, object-only `request_timing` and
`analytics_timing` sections. A supplied request-timing object requires both
`minimum_bidder_window_ms: u64` and `construction_allowance_ms: u64`;
an analytics-timing object requires `total_lifetime_ms: u64`. Every supplied
value must be a positive integer. Missing members, explicit null, arrays,
unknown members, fractions, negative values and out-of-representation numbers
refuse; omission of a whole section remains distinct from a zero/default value.
The ordinary structural traversal validates supplied values even when inactive.

Generated semantic admission checks all linked names and stage support first,
then requires request timing for a nonempty enrichment list or either General
request-stage list, and analytics timing for a nonempty analytics list. A
response-only General configuration requires neither timing section. Inactive
supplied settings alone require neither. Timing failure precedes owner callbacks
and returns only fixed field/reason identifiers: `modules.request_timing` or
`modules.analytics_timing`, with `required` or `invalid`. Existing unknown-name
and unsupported-stage precedence and once-per-owner validation are preserved.
The timing gate reuses each timing object's same `Validate` implementation;
it also refuses invalid supplied timing on a programmatically constructed
policy before any owner callback. This is not a second timing parser or a
replacement for the preceding whole-policy structural traversal.

These are requested timing inputs, not a second configuration, host capability
or numerical resource proof. Effective admission still validates feasibility
against the installed policy/host; invocation uses the actual original cutoff,
including any shorter request or outer deadline. Freeze admitted values for
that operation. Never silently reduce its protected window, fit an allowance
to an observation, reset the batch construction allowance per receiver, or
treat a configured number as proof of bounded synchronous work. Analytics'
one completion-anchored lifetime still needs independently qualified host
capacity and overlapping storage. Missing accepted facts refuse that active
selection; valid authoring and empty activation do not grant those facts or
retain the retired blanket refusal.

Enrichment and bidder work retain the original auction cutoff and existing
host capacity domain. Each enrichment allowance is bounded by the remaining
auction time minus a policy-validated positive minimum bidder window. If that
window cannot be preserved, skip enrichment; never restart or extend time.
Recheck before every module dispatch and enforce the earlier stage cutoff.
The same policy-validated positive minimum bidder window applies to General
request stages even when no enrichment runs. General must leave that window
after its qualified work and remaining construction; otherwise reject its
declared scope rather than skip the guard. Before enrichment starts, preserve
that window plus the reviewed remaining construction/credential allowance
below. #69 owns the minimum and allowance values and their validation, not
numbers invented here. Qualified synchronous work remains bounded; a timer
is not a promise to preempt arbitrary Rust execution.

Maintainer timing decision, 2026-12-29: use that same existing allowance `R`
as an additional enrichment timeout-completion guard band. Enrichment and its
host reads stop at `D - M - 2R`, leaving `R` for bounded timeout completion,
`R` for construction, and minimum bidder window `M`. General request stages
retain `D - M - R`. No new setting, default or numerical reservation is added.
If the initial enrichment window is unavailable, or its own host answer is
missing/too slow, skip uninvoked enrichment with a fixed warning, keep the
original tmax, and continue bidders. A recipient read failure cannot erase
another role's accepted answer. Clock regression remains an engine refusal.
Implementation reconciliation, 2027-01-02: contextual enrichment is also skipped without a call when no bidder remains after privacy/processed filtering, or when the request has no `site` to receive the sole supported patch. Keep original bidder tmax in both cases. Slow host answers refuse the whole enrichment stage before any factory, not only the slow owner. After accepted General host answers leave no permitted processed-request or bidder-request owner, processed execution bypasses General input/cutoff checks even if a response-only owner is permitted. Receiver execution bypasses its input/cutoff checks when no receiver-stage owner may run; original auction expiry remains mandatory. If the host could not be queried before General's protected cutoff, the answer remains unavailable and case (b)'s fixed no-bid is retained even if the host would have denied execution: do not spend the protected bidder window to discover that hypothetical answer.
If an invoked stage genuinely loses its construction/bidder window, use a
typed no-dispatch/no-bid path, not Internal and not an unstamped fallback.

Response failure reconciliation, 2027-01-01: raw-response engine failure discards both decoded bids and in-browser auction configurations for that receiver; aggregate engine failure discards both for every receiver. Valid raw-stage siblings survive. Analytics delivery copies the same effective policy limits used by bidder/enrichment work, not the larger installed host limits. General callback/required-fact/action/work refusals emit fixed WARN diagnostics with stage and compiled owner independently of response-warning capacity; normal policy rejection does not. Enrichment owner failure, whole-stage disposition and loss of the protected bidder window are separate diagnoses and may each emit their fixed line; the same terminal window state is not logged twice at entry and dispatch.

If at least one authorized enrichment module was actually invoked, compute
outbound bidder `tmax` once at **construction entry**: after the last RTD
commit/discard, before receiver construction, General bidder-request hooks,
schema admission, credential waits and serialization. At this instant `T`,
derive a positive integer-millisecond value no greater than the original
cutoff minus `T` minus a reviewed remaining construction/credential allowance
`R`, rounded down and never larger than the existing bidder-visible value.
`R` includes every receiver, remaining hook/check, credential wait, body/call
construction and final pre-dispatch bookkeeping. It is a bounded allowance,
not an observation fitted after a run. Refuse if a positive protected bidder
window cannot remain; do not raise limits or extend the original deadline.

Immediately before the existing batch `send_all`, after final bookkeeping,
recheck that the allowance was not exceeded and the advertised value is no
greater than the original window then remaining. No intervening await or
unbounded work is permitted between this fence and the handoff. If no calls
remain after module rejection, skip the construction-allowance fence: there
is no advertised dispatch window, and policy drops must not become upstream
timeouts. Preserve an existing `WindowUnavailable` outcome and the original
auction-expiry check even for an empty batch. If the fence
fails, discard/release the prepared batch without dispatch using the existing
spent-usable-budget/tmax-expired short-circuit result; never rewrite bodies
late, refresh time or add another fanout path. Thus an enriched auction never
advertises more time than remains at its batch handoff. #69's reviewed source
and host timing contract must substantiate the fence/allowance, not assume
credential or construction time costs zero.

Review reconciliation, 2027-01-02: when this construction/advertisement fence fails while the original deadline is still live, exclude explicitly policy-rejected receivers from its timeout errors and status-101 rows, including mixed rejected/slow populations. Use typed original receiver indices and `PreDispatchDrop` records, never diagnostic text. Preserve the earlier genuine-original-expiry exits. Retain the General read union through all five early terminal handoffs and ordinary completion; live rejection and post-construction expiry controls must deliver the correct summary only to a recipient authorized for those reads, after successful response completion and release of auction funding.

Diagnostic state is request-owned: one compact reason/stage bitset in each existing granted-owner entry and one engine-stage bitset in the General driver. `GeneralWarning` carries only whether this occurrence should emit; response attribution and warning retention are unchanged. No growing log, process-global cache or new allocation is introduced. Existing `GeneralDisclosureEntry`, `GeneralWarning` and `GeneralExecution` layout witnesses account for their actual inline/backing sizes before execution; stale or missing physical facts still refuse qualification. The temporary all-adapter declaration rule is not a certification.

Invocation includes a module that
returns failure, times out or supplies an invalid patch: its spent time cannot
be hidden. Merely configuring, denying or skipping a module does not count as
running enrichment. With no enrichment invocation, preserve today's verbatim
request/default bidder `tmax`, including its current host-cap behavior. No
positive window means no dispatch; rounding cannot advertise extra time.
Tests vary enrichment, construction, credential delay and the final fence
independently, and separately prove the unchanged no-enrichment path.

The lowered construction stamp belongs only to outbound bidder copies and
their transport timeout calculation. The original request/default stamp is
retained separately for response `ext.tmaxrequest`; enrichment does not rewrite
that echo.

#### Pure timing arithmetic (implementation, 2026-12-19)

`auctioneer_exchange::module_timing` owns allocation-free arithmetic over
caller-supplied monotonic instants and durations; it reads no clock or settings,
performs no I/O and grants no authorization, funding or host capability. Its
public API is fixed here before dispatch integration:

- `request_stage_cutoff(deadline, now, minimum_bidder_window,
  construction_allowance)` returns the original cutoff minus both positive
  reserves, only when that stage cutoff is strictly later than `now`.
- `EnrichedConstruction::at_entry(deadline, now, minimum_bidder_window,
  construction_allowance, existing_bidder_visible_tmax_ms)` creates one
  immutable batch stamp only for actually invoked enrichment. After reserving
  construction time, the physical window must be at least the positive
  bidder minimum. The advertised integer milliseconds round down and are
  capped by the existing bidder-visible value; a positive existing value
  smaller than the physical minimum is preserved, not raised or rejected.
- `bidder_visible_tmax_ms(&self)` exposes that single stamp; consuming
  `check_dispatch(self, now)` checks the unchanged original deadline, a
  non-regressing clock, elapsed construction no greater than its allowance
  and advertised time no greater than the then-remaining window. Equality
  passes; no receiver can reset the private stamp. It is neither `Copy` nor
  `Clone`. The engine must still enforce the no-await bounded handoff fence.
- `analytics_deadline(completed_at, host_deadline, total_lifetime)` derives
  the one deadline from successful response completion, not the auction
  cutoff. Check host expiry first, then positive lifetime; cap the duration
  by `host_deadline - completed_at` before checked addition, so an extreme
  uncapped duration cannot overflow a valid shorter host lifetime. Providers
  share this deadline rather than deriving it again for each serial module.

Request expiry precedes invalid-duration and unavailable-window refusals.
The closed `ModuleTimingError` variants are `Expired`, `InvalidSettings`,
`WindowUnavailable`, `ClockRegressed`, `ConstructionAllowanceExceeded` and
`AdvertisedWindowExceeded`; they disclose no configuration or provider text.
Duration and floor/cap arithmetic is checked without saturating away a failed
reserve or narrowing before the cap. These helpers are not wired into the
existing no-enrichment path by their introduction. Actual invocation tracking,
configuration feasibility, qualified synchronous work, host progress, all
storage owners and the four-seam source receipt remain mandatory.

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
only when its future returns; there is no public cutoff snapshot API to
assume. `CompletedAuction::finish(CompletionStatus)` already exists as the
response-completion hook; #69 may build the analytics signal on that boundary,
without treating it as a cutoff snapshot. The generic correction stays with
#266. Module-specific instances and
the older launch-at-start wording's enrichment refinement stay with #69/#85,
including #85's embedded run on the Fastly binding. #266 can complete without
waiting for #69 or any module-specific control; no new dependency edge is added.
The #69-owned shared behavior is acceptance for this implementation PR;
#85's composed coverage and #266's generic host delivery remain separately
owned without weakening #69's controls or applicable activation requirements.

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
[OpenRTB 2.6 Bid object](https://github.com/InteractiveAdvertisingBureau/openrtb2.x/blob/main/2.6.md#objectbid)
and [implementation notes](https://github.com/InteractiveAdvertisingBureau/openrtb2.x/blob/main/implementation.md#impressionexpiration).

## Failure, state and resource isolation

All three non-bidder roles are optional to enable. Invalid configuration fails
policy acceptance. General callback errors/timeouts discard that invocation's
complete transaction and continue; the approved case-(a)/(c) outcomes govern
invalid actions and missing facts. Engine-owned capacity/window failures keep
the approved case-(b) scope and original deadline precedence. A provider error
cannot forge either an explicit request rejection or an engine funding fault.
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

Verification implementation, 2026-12-19: the compiler-schema owner at
`2d00f3e` executed 1,174 source cases and 350 compiler controls successfully,
then reached the existing 60-minute job limit during the mandatory 321-case
development source replay. Preserve that replay, every assertion, the timeout,
jobs and test targets. The same log exposes a `replace_box` lint in a test-only
AST mutation; replacing the boxed contents preserves the mutant and refusal.

To reduce repeated parsing inside source controls, the existing Syn parser may
reuse **syntax data only** for complete-byte matches against a finite inventory
of embedded context/caller source bytes. The context inventory comes from the
existing `context_source_data!` declaration; caller setup exposes only the raw
bytes already held by its fixture inventory. Neither supplies a verdict or
replaces an independent source-roster oracle. Store at most one optional parsed
AST per inventory entry; non-pristine inputs, including token-equivalent
whitespace changes, parse fresh and never enlarge that inventory. Return owned
AST clones so mutation of one consumer cannot poison later consumers. Failed
parses are not reusable results. The cache is thread-local because Syn syntax
is not Send/Sync; libtest may replace the thread between cases, so this claims
only within-thread reuse, not a process-wide warm state or any measured speedup.

Every path still uses Syn. Raw-source opening/closing checks, current compiler,
manifest/capture/role/path/digest checks, source recognition, refusal and all
five derivations execute afresh. No receipt, interpreted recipe, completion,
qualification, allocation observation or test result may be cached. Pure toy
controls must not gain filesystem, compiler, registry or artifact reads. Pin
exact-byte reuse, clone isolation, fresh mutation parsing, unchanged inventory,
invalid UTF-8/malformed syntax refusal and independent cache instances before
enabling the optimization. Hosted full-suite results determine whether it
actually removes the timeout; no timeout increase or passing claim is implied.

The contract portion is reviewable when every permitted stage has the
ordering, typed access, configuration, capability, failure and lifetime rules
above, with explicit issue boundaries and passing documentation checks.
The whole PR also delivers #69: it cannot merge on that document review
alone. Complete #69's applicable implementation acceptance and the full
hosted matrix before merge. #85 and #266 retain their independent deliveries;
none of their downstream ownership waives a #69 control or activation gate.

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
   recipient host ceiling, including false `allow_fetch` for both roles.
   Under enforced SF1, the three named recipient-evaluator controls independently
   remove the manifest SF1 declaration, GVL vendor SF1 entry or user opt-in
   from a granted positive;
   assert the derived exact grant is withheld, not just a downstream gate
   supplied a denied grant. Missing identity or required facts deny. Positive
   controls prove authorized, funded construction and dispatch actually occur.
   #69 and #98 carry this requirement for enrichment and analytics. Local
   General instead uses its declared activity/projection/host ceiling without
   a recipient vendor, as required by its separate acceptance below.
4. Permitted ordered enrichment reaches only authorized receiver projections.
   Invalid, overlapping or protected-field writes apply no partial patch;
   existing selection, privacy and attribution remain intact. The exchange
   invokes the hook between its one privacy resolution and bidder projection.
   At each RTD commit point independently exercise existing node/depth/byte
   limits and one beyond each: refuse the entire prospective patch before
   visibility and continue with the last committed authorized request. Prove
   no partial write or delayed auction-wide scrub failure substitutes for it.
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
   Assert the construction-entry stamp, reviewed allowance and final batch
   fence with independently varied credential and construction delays;
   at-fence equality passes, an exceeded allowance/advertised window refuses
   dispatch and releases every prepared owner. Do not serialize a stale
   advertised value and merely hope the final request is timely.
9. Unit tests stay beside their owner; conformance uses capable fake bidders,
   enrichment, analytics and General with independent oracles and nonzero dispatch
   controls. Keep resource measurements isolated by process/allocator and retain
   existing workloads. Real bidders are not shared-infrastructure test support.
10. Standalone and embedded adapters use the same coordinator and privacy
    policy. Execute target-specific runtime, transport and resource controls on
    actual artifacts; report compilation separately. New untrusted decoders
    include generated hostile-input controls. Unsupported post-response hosts
    reject every auction selecting analytics at admission with HTTP 500 before
    any module or bidder runs. Auctions without analytics remain unaffected.
11. Record repeatable baseline/all-disabled and authorized/denied-enrichment
    hot-path measurements. With analytics enabled, prove response latency is
    unchanged by analytics execution or provider delay; measure the bounded
    handoff and post-response processing/storage cost separately. Preserve
    measurement isolation. Observations are not upper bounds or fit proofs.

12. Under #69, discover the existing canonical fake of each new role from
    its feature-gated test-only root/manifest, using the same production
    scanner/renderers against that isolated input. Build discovery
    emits its definition, role factory and typed settings/validation wiring
    without editing a central list or adding a per-provider Cargo test target.
    Verify complete declarations, target/feature membership, unknown identities
    and settings refusal with an independent oracle. Shared controls use the
    feature-gated role fakes and their actual generated settings/factory path.
    Assert fake declarations/factories are absent from serving discovery and
    cannot activate there, with or without test support, and that builds
    without that feature contain no harness catalog. No real provider is
    invented to close #69. The first real provider of each role still proves
    its own folder-only addition and every decoder's generated inputs under
    its separate owner (#86 for analytics, the selected RTD/General owners).
    For the bidder-owner migration, independently compare complete before/after
    bidder identities, captures, generated settings, public trait behavior,
    required-feature test populations and actual dispatch. Update consuming
    workspace/host imports and source receipts together; rename success is not
    evidence that coverage or behavior survived. Verify the owner rename as
    the first isolated behavior-preserving code commit before module code in
    this PR. The consumer inventory must
    include .gitattributes effective fixture attributes, active capture-manifest
    path/digest/byte joins, fixture exemptions/formatter ignores, all CI/package
    selectors and scripts, CLI/config roots and current proof inputs. Preserve
    dated evidence bytes and independently compare every retained fixture's
    bytes/digest and every applicable test/dispatch population across the move.

13. #69 discovers the canonical `fake_general` through that isolated
    test-only folder/manifest and executes every supported stage through its
    generated wiring. Independently test all eight PBS
    mappings and the explicit exclusions, stage order, typed atomic blocking
    writes and bidder subset masks; include the ortb2blocking/rulesengine fit
    controls and General-before-RTD/disjoint-write rules.
    Use this spec's declared differences from PBS as the oracle, not PBS's
    rejection/error/activity/chunk-scope behavior. Test nonempty `bcat` with
    absent `cattax` against module taxonomy other than 1, equal/default and
    empty-list atomic fills, existing `acat` exclusion, and a malformed or
    out-of-range existing value for each blocking field. No rejected patch
    overwrites or partially commits a publisher restriction.
    For processed-General commits, independently test each installed whole-
    request node/depth/byte boundary and one beyond before visibility, with
    case (a)'s complete discard, fixed warning and unchanged-input result;
    retain separate engine-capacity/window refusal controls. RTD overflow
    controls remain in item 4.
    Prove no raw access, unsupported I/O/secrets, alias instances,
    consent/plan changes or legacy
    stage aliases are accepted. Follow the coverage table: the complete
    local-formula matrix varies `transmitUfpd`, `transmitPreciseGeo`,
    `transmitTid`, TCF/SF1, CCPA/LMT/COPPA and each host ceiling in privacy's
    inline units; the view builder owns all classified-field/presence/precision
    variations. The copied-core reader runs the five named representative
    cases in that table: GDPR without bidder consent exposes declared ID/exact
    IP under usable consent and SF1; optional exact becomes observed coarse;
    denied required exact skips the `Always` program; permitted required exact
    invokes that same program and rejects; the fifth separately proves the
    Exact-predicate positive. Do not require the fixed reader to expose undeclared TID or
    user-keywords fields. Keep taxonomy/context-unaffected and coarse-substitute
    controls in their full inline owner matrices, not as dropped requirements.
    Assert exact HTTP/id/seatbid/nbr/cur/ext for explicit whole-auction
    rejection versus E.5's no-live-bidders and live-bidders-no-bids rows;
    exercise processed masks, receiver drops and response masks separately.
    Verify fixed per-bidder warnings for pre-dispatch drops, no invented
    upstream seatnonbid, truthful existing transport failures, analytics only
    after response completion, independent siblings and positive dispatch.
    The four-seam #268 receipt amendment for processed-General, enrichment,
    enrichment `tmax` and bidder-request hooks and the separate CoreConfigRoot
    composition pin are authorized; the concrete receipt diff still needs
    current-head review. Audit `run_locals`'
    full `run_auction` prefix and the other exact-body pins, retaining all
    original obligations. Exercise growth at existing node, depth and byte limits and
    independently one beyond each after a bidder-request hook, before schema
    admission/credentials/dispatch. Prove processed/RTD commits precede the
    projection charge, and unfunded view/patch/growth/state produces zero
    hook invocation. Keep all alias/receiver overlap and cleanup funded.
    Missing reservation/limits must refuse even for a receiver with no schema
    or credentials; after bidder-request growth, use the same supplemented
    `scoped_limits` as its scrub, not the base context tuple. Test General
    capacity failure before/after dispatch, response-scope failure with/without
    a valid sibling, valid all-drop masks without failure warnings, and exact
    deadline expiry versus still-live minimum-window exhaustion both with and
    without RTD. Engine-owned case-(b) guards never become successful skips;
    preserve the distinct callback and case-(a)/(c) non-commit outcomes.
    Original deadline expiry wins.
    **Maintainer amendment, 2026-12-31:** include #286's runtime correction in
    this same PR. Use a named `NoBidInvalidRequest` constant with OpenRTB
    wire value 2, not the older erroneous 7 (Blocked Publisher or Site).
    Preserve every assertion while correcting the five affected no-dispatch
    expectations, including the active GPP-section-2 expected-response fixture.
    Independently assert literal 2 rather than reading the implementation
    constant. Live transport failures, live empty responses and bids removed
    for currency retain an unset `nbr`; explicit General rejection retains 0.
    This is an intentional client-visible correction with no legacy alias,
    compatibility switch, changed resource limit or historical-evidence rewrite.
    With a fast valid bidder and a cutoff-reaching sibling, execute hooks after
    the unchanged batch collection/charge and preserve already-returned bids
    despite the elapsed network cutoff. Independently permute completion order
    and verify plan/deal/tie order, invalid mask refusal, exact-once ownership
    and zero hook invocation/fanout changes when disabled. Use the single
    canonical fake_general implementation with the narrowly permitted
    three immutable synthetic descriptors through the specified generated
    harness/program seam and owner-local resource/response conformance.
    Apply the coverage-ownership table above: local-formula and per-fact
    analytics matrices belong in privacy units, and the precision/presence/
    requiredness matrix in the private view builder. Keep their representative
    composed cases, all response stages and the direct absent-source case;
    no unfinished engine-owned capacity/window guard becomes an allow.
    Discarded callbacks and case-(a)/(c) skips must retain the independently
    scrubbed receiver and earlier valid commits. #85 composes these controls.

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
target and the demand-only selection/order sentences in the roadmap's dated
"2026-10-27 Post-Pilot Bidder Expansion" and active "Demand-Led Waves And
Remaining Closure" sections: dashboard rank is the default, demand/pilot
findings are documented adjustments. Preserve the dated record's bytes by
this express amendment, not a historical rewrite. It does not invent a roster
or reprioritize residual #25 work. The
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
activation. PR #287 delivers the corrected #43 contract and the #69 runtime
implementation together under the maintainer's 2026-12-18 scope amendment.
Pending concrete API, source-receipt and funding decisions hold the affected
runtime tasks; they do not restore a documentation-only merge or permit
closure of #69 on a partial implementation.
