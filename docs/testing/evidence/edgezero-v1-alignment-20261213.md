# EdgeZero 1.0.0 Source Contract Audit

Date: 2026-12-13. Issue: [#265](https://github.com/IABTechLab/auctioneer/issues/265).
Contract: [approved design](../../superpowers/specs/2026-12-12-edgezero-v1-alignment-design.md)
and [implementation plan](../../superpowers/plans/2026-12-12-edgezero-v1-alignment.md).

This records the complete endpoint-tree inventory, the reachable source-owner
audit and an unchanged-base baseline. It does not record an implemented SDK
migration, current migration qualification, provider readiness or memory fit.
The client-IP proposal below is pending a maintainer decision; it is neither
approved nor implemented. Existing historical records and frozen captures retain
their original bytes.

## Frozen Inputs And Inventory

The SDK identities come from the design's frozen-input table, not a moving
branch or a merge-base history comparison.

| Input | Commit | Tree |
| --- | --- | --- |
| Existing SDK | `ea2549fb13728debf5afc34da2e70593061aa05f` | `816d6eb0df91a21b8f42a29b12b271f7d4854428` |
| Official `v1.0.0` selection | `cfcbfd2f41934176bef8f1c48b5a91a927a42e28` | `4e41975ec17a61c77c466490a25e59fe30a46b46` |
| Auctioneer unchanged baseline | `7459a5266efcaabaf60c07466ec16df4b69597d9` | Not used as an SDK endpoint. |

The selected SDK checkout's HEAD was the recorded target commit. Source paths
below refer to [that immutable tree](https://github.com/IABTechLab/edgezero/tree/cfcbfd2f41934176bef8f1c48b5a91a927a42e28). The endpoint
comparison has 368 changed paths with rename detection, or 369 with renames
disabled. The difference is the Viceroy readiness patch rename from
`0.21.0-body-readiness.patch` to `0.22.0-body-readiness.patch`. The rename-aware
stat is 98,182 insertions and 2,827 deletions. A short target-side commit list
would not account for this complete delta.

The exact UTF-8 output, including final newline, of the following source
inventory has SHA-256
`65b06adf998ac8a917e800022a3c7687db45c32b4360786da286070181f4a63c`:

```sh
git diff --name-status --no-renames \
  ea2549fb13728debf5afc34da2e70593061aa05f \
  cfcbfd2f41934176bef8f1c48b5a91a927a42e28
```

The complete raw inventory and binary-capable endpoint diff are retained as
private audit artifacts, not committed source listings. The exact output of
`git diff --binary --no-renames` with the same two endpoints has SHA-256
`9cec2c0b6d6a0b9fd6461f24e8733b682226cae08fe8e4c99e9619fb61a6a9ff`.

| Disjoint partition | Paths | Coverage and disposition |
| --- | ---: | --- |
| Core, ingress and configuration | 32 | Core and macro owners below, including their changed public tests and fixtures. |
| Outbound, timing and ownership | 42 | Core/adapter outbound, after-response and response owners, plus changed owner tests and fixture support. |
| Adapters and providers | 90 | Managed ingress/hosting, stores, provider settings, runtime and contract fixtures; optional implementation exclusion is justified below. |
| CLI and release | 23 | Adapter CLI implementations/templates, CLI dispatch/configuration/generation/source discovery, and their tests. |
| Dependencies and resources | 27 | Every changed Cargo manifest/lock, root tools, Fastly version declaration and both names of the Viceroy patch. |
| Supporting SDK evidence and tooling | 155 | Remaining SDK harness, docs, examples, workflow and script owners; none is silently equated with executed Auctioneer qualification. |
| Total | 369 | Every changed no-rename path has exactly one disposition. |

Partition precedence was: Cargo manifests/locks, root tool declaration, patches
and the Fastly version JSON; then outbound/after-response/response paths; then
core/macros; then remaining adapter/provider/service paths except CLI/templates;
then CLI/templates/action paths; then supporting files. The supporting cohort
includes all remaining test-harness runners/acceptance records, documentation
and specifications, app/geo examples, workflow files, agent notes, changelog,
native-store/geo scripts and tool tests. Provider TLS fixtures and the celld
service belong to the adapter/provider partition. Their optional runtime
implementations are not asserted to have undergone independent full behavioral
qualification here.

| Selected SDK root input | Git blob | SHA-256 |
| --- | --- | --- |
| `Cargo.toml` | `53b35ea396bd12f5083819192ebfad6bfa3d551d` | `4314dbfd9aed50118a002d8c3d478fca28c5f44b77b5a826f23e32cba04d21dd` |
| `Cargo.lock` | `26d269bc77b7fbdaf1afce00412790759de16e2d` | `85614374d6d8ff33339940d2b13a1948bb76ebb3d059d107efa71df21562baa5` |

The SDK lockfile is source evidence, not Auctioneer's selected resolution or an
instruction to import its other upgrades.

## Core, Ingress And Configuration

SDK paths in this section are relative to `crates/edgezero-core/src/`, unless
another owner is named. They refer to the frozen target tree.

| Changed owners | Retained contract, adaptation or explicit premise | Auctioneer owner/control |
| --- | --- | --- |
| `app.rs`, `router.rs`, `lib.rs`; `edgezero-macros/src/app.rs` | Existing application configuration hooks and custom error rendering remain selected. Dispatch adds fixed-detail/error classification and a received-head preparation hook. Macro manifest deserialization retains source locations. No compatibility facade or SDK-type conversion is needed. | `auctioneer-core/src/{lib,configure}.rs`; ingress, auxiliary-route and error-renderer controls. |
| `body.rs`, `context.rs`, `pre_dispatch.rs`, `extractor.rs` | Private body transfers retain JSON buffering policy and cache provenance. Raw input is not recharged after a cache/transform. Drain errors remain sticky; a tighter caller cap on an intact cache does not poison it. Managed Axum introduces a finite JSON buffering policy; manual body collection retains its explicit limits. | `handlers/auction.rs::read_auction_body`; body/ingress/config controls. Keep existing body limits. |
| `ingress.rs`, `ingress/fidelity.rs`, `client_info.rs`, `ja4.rs` | Client/geographic/JA4 snapshots become retained request facts. Managed client facts cannot be replaced by public request extensions. Original normalized-head summary is distinct from raw-wire accounting. Representation and retained lifetimes change even without application consumption. | `auctioneer-core/src/ingress.rs`; `handlers/auction.rs`; adapter ingress/health controls. Pending client-IP policy is below. |
| `env_config.rs`, `manifest.rs` | Malformed environment key paths are retained for validation. Optional identity, geo/client-info and record declarations are added. Existing namespace/store declarations remain valid; Auctioneer declares no new service. | `edgezero.toml`; adapter settings/envelope and CLI manifest/config controls. |
| `error.rs`, `error_detail.rs`, `extractor.rs` | Adds `ClientIdentity` and `InvalidSecretKey`. Secret-key validation is separated from config-key validation. Handler-built outbound option/method/stream errors become `Internal`; payload overflow keeps its typed category. Managed parse/validation errors omit rejected values. | Name `InvalidSecretKey` explicitly in `config/runtime.rs`'s malformed family and cover the branch; inspect affected conformance expectations. Existing error renderer and `classify_edge` fail closed without upstream text. |
| `secret_store.rs`, `store_registry.rs`, `key_value_store.rs`, `record_store.rs` | Bounded secret completion is factored without removing deadline/byte checks. Record operations/layout requirements are added. No Auctioneer record requirement is declared; ordinary KV stays selected. Unsupported record providers refuse. | Config/secret deadline and size controls; usersync storage controls. No record API adoption. |
| `geo.rs`, `geo/country_codes.rs`, `geo/kv.rs`, `probe.rs` | Portable facts/probe types become reachable. Spin's existing feature compiles geo-KV support, but absent selection does not execute its lookups. Compiled code and selected services are different populations. | Locked adapter feature graphs and resource correspondence. |
| `test_net.rs`, changed core/macros tests and fixtures | Test-only helpers/public SDK controls are owner evidence, not production startup or downstream execution receipts. | Auctioneer's prescribed owner suites remain required. |

The active identity controls, resource-record manifest/lock readers, provider
SDK pin, CI locator and current correspondence documents still require the
coherent source update prescribed by the design. Historical pins are data.

## Outbound, Time And Terminal Ownership

| Changed SDK owners | Retained contract, adaptation or explicit premise | Auctioneer owner/control |
| --- | --- | --- |
| Core `outbound.rs`, `outbound/{dispatch,client_identity}.rs` | Client handles gain an optional policy Arc; requests/dispatch values gain identity fields. App always builds a policy. An empty identity map can still retain a populated outbound allowlist; `is_empty()` only describes identities. Identity selection refuses unsupported, undeclared and non-HTTPS requests before I/O. | `outbound/mod.rs::to_outbound`; resource correspondence must include default-path policy retention. |
| Core cache policy, `outbound/{redirect,image_optimizer}.rs` | Cache policy becomes non-Copy and adds surrogate-key metadata. Redirect replay retains identity/policy and checks each hop. Auctioneer selects none of these new operations. | Every bidder call retains explicit `Bypass`, one precomposed absolute deadline, independent request/encoded/decoded/header/decoder/chunk caps and bidder attribution. |
| Core `outbound/{batch,progress}.rs` | Documentation warns that no-op-waker observation can overwrite a waiting future's waker. `poll_ready` retains the caller's waker and collection uses it. | `outbound/wave.rs::next_step` polls decoders then `batch.next()` with the caller's waker; it does not subsequently call `check()`/`is_ready()`. No production polling-order correction is indicated. |
| Core `response_egress{,_framing}.rs` | Completion can receive the original terminal observation time. Joined callbacks have independent panic boundaries; cleanup precedes completion. Classification survives rendering. Fault reporting does not retry through a failed logger. | Exact-once egress/ingress/auxiliary abandonment and receipt-release controls remain required. |
| Axum, Cloudflare and Spin `outbound.rs` | Unsupported identities reject before I/O; optimizer programming errors become `Internal`. Cloudflare refuses surrogate keys and keeps bypass as no-store. Spin scheduling is factored into owner helpers with eager launch and cutoff handling retained. | Four-adapter fanout/conformance and negative preflight controls. No default cache/deadline relaxation. |
| Fastly `outbound.rs`, `outbound/client_identity.rs` | Optional identity binding is callback-scope cached; backend names become `ez_b31v2_` and identity provenance includes certificate-chain bytes. Identity requests force bypass. Unidentified requests retain their cache selection and absolute deadline budget. | Selected Fastly provider/guest controls; no identity capability is enabled in Auctioneer. |
| Fastly `outbound/scope.rs` | Adds finite cooperative idle-turn budgeting, 64 after bootstrap, while bootstrap visits the finite slot population. Completion driving is extracted; positional attribution remains. A remaining cooperative turn wakes the caller. | Fastly launch/readiness/cutoff/cancellation controls. Bookkeeping/waker physical costs remain unqualified. |
| Fastly `outbound/progress.rs` | Changed code is in the test module; production implementation before that module is unchanged. Larger-body/yield/failure tests are not downstream execution evidence. | Execute downstream owner controls. |
| Core and adapter `after_response.rs`; adapter response owners | Auctioneer registers no tasks, but default managed schedulers/releases still retain storage. Axum installs release watches; Cloudflare retains a gate/release through terminal delivery; Fastly arms a generation-bound queue and drains after the response attempt inside its callback; Spin installs a rejecting scheduler. | Existing terminal controls plus SDK task/channel/scope correspondence; unused tasks do not imply zero retained storage. |

New common preflight also rejects a forwarded declared upload length above its
cap before forwarding the declaration. It does not remove consumed-byte or
other independent limits. Unsupported optimizer/cache options are unused by
Auctioneer's bounded bidder path.

The following source owners are byte-identical across the two frozen endpoints.
Identical bytes do not establish runtime equivalence or physical fit.

| SDK owner | Identical Git blob |
| --- | --- |
| Core `time.rs` | `84e5bf50fac13439db95ecd981cc19b713bdb364` |
| Core `outbound/head.rs` | `fa38e3a380104ec9dbd54e3d33a513229a46c55f` |
| Core `config_store.rs` | `6241860af38f6abe870fffbb0f7614101db5d027` |
| Core `outbound/scope.rs` | `b9b690082ff099b999907c5d78ed4d919b3a912f` |
| Core `outbound/task.rs` | `40d58a127c68b9dc3ba81133c945f6db99d29860` |
| Core `outbound/upload.rs` | `f837c31501f848874fb82a26ac8a1f52b87d21e3` |
| Core `compression.rs` | `db4c11ce39e4cf9e1486ffd2f54c27340b3b3c4b` |
| Fastly `lifecycle.rs` | `ed133c22f9a82f7e3dc7cc59ef2fc7e8b38a0859` |
| Fastly `response.rs` | `a5ff23ce7ba23451b9525b03178700c871cc15ea` |

## Adapter And Provider Boundaries

Axum's changed owners include connection/service/dev-server/request/response,
header deadlines, diagnostics, run options, trust/peer networks, JA4/geo,
native bindings/build/stores and local stores. Managed ingress checks the
original normalized head, obtains peers from its socket, removes replaceable
peer/JA4 extensions, captures original accounting, normalizes the selected
proxy policy and strips `forwarded` and every `x-forwarded-*` header. It leaves
`true-client-ip` and `x-real-ip`. Trust defaults to none. Managed framework
parse/routing errors use category-only detail; Auctioneer's custom renderer is
retained. The existing development entrypoint remains selected; the SDK's new
production hosting entrypoints are not silently adopted.

This changes an existing Auctioneer input: `handlers/auction.rs` derives
implicit device IP from raw headers and sets `remote_addr` to `None`. XFF-only
filling disappears on the managed path. Using all of `effective_client_ip()`
would additionally fill from a direct peer and alter precedence; that is a
policy choice, not a required signature repair.

The exact narrow proposal is **pending, not approved or implemented**:

- Accept only `ClientIpSource::TrustedXForwardedFor` from the immutable
  `RequestContext::client_info()` snapshot.
- Preserve `True-Client-IP > trusted XFF > X-Real-IP`, with no remote-address
  fallback and no `DirectPeer`, `PeerFallback` or `TrustedForwarded` adoption.
- Capture only `Option<IpAddr>` before `read_auction_body` consumes the context,
  then format an accepted IP locally for the borrowed `RequestHeaders` input.
  No new public API, dependency or retained TLS-string clone is needed.
- Document that untrusted XFF no longer fills device IP. Do not restore it via
  `received_head_preparer`, which requires application-authenticated facts.

Axum also adds lingering close outside the plan's sample files: after a response
closes an active upload, the connection can drain a known declared body no
larger than core's default 8 MiB, for at most two seconds with a 250 ms idle
cutoff. Its 8 KiB stack scratch, boxed timer, upload counter, last-read state
and response connection ownership can outlive rejection/egress handoff. This
does not admit extra Auctioneer body work; it changes connection resource and
lifetime premises.

Cloudflare's checked-in deployment uses compatibility date `2023-05-01` and
only `enable_weak_ref`. The target SDK guide/template requires the existing
incoming cancellation flag `enable_request_signal` and adds
`cache_option_enabled`. The latter is required for `Bypass` to send
`cache: "no-store"` before `2024-11-11`; the documented failure without it is
an internal error before outbound I/O. Add both flags and extend the existing
adapter manifest test without changing the date. This source correction still
needs actual runtime/provider verification. Direct-ingress trust defaults
false; a selected-but-untrusted geographic outcome is not application geo
opt-in.

Fastly's default managed path captures runtime IP/TLS/JA4 and calls
`geo_lookup` before application preparation. These SDK default facts are
reachable even though Auctioneer declares no geo service. Config-store helper
visibility supports optional identity binding; secret reads retain deadline
checks and both byte caps. Record layout requirements remain empty. Unchanged
Fastly response/lifecycle source still needs real guest execution with the new
tuple; the after-response wrapper is a new callback-lifetime owner.

Spin's existing feature now enables core `geo-kv`, but absent manifest/settings
selection resolves its client source to `Off`; direct-ingress defaults false.
Its rejecting scheduler still has per-request storage. Egress re-arms an early
timer wake against the original deadline. Ordinary stores and authorization
do not need to become permissive.

Axum's existing `axum` feature necessarily enables `native-bindings`, bringing
`edgezero-store-aws` and `edgezero-store-celld` settings/error modules into the
native graph. Their service features remain default-off. AWS client/DynamoDB
implementations and the celld runtime client/service are excluded by those
features; their emulator scripts, TLS fixtures and tests supply no executed
Auctioneer proof. Record APIs are available in core, but Auctioneer declares
no record requirements and enables no new provider service. Verify actual
locked feature closures rather than treating optional packages as absent.

## CLI And Offline Release

Changed CLI owners cover native Cargo feature/argument normalization, capability
checks, native bindings-only validation, refusal of unsupported AWS-bound
publication, manifest discovery and generated templates. Auctioneer's existing
argument construction uses `Default`; new fields do not justify compatibility
shims. Typed configuration paths remain selected when bindings controls are
absent. Spin excludes explicit non-HTTP protocols from its HTTP allowlist
comparison, while wildcard/templated/unverifiable HTTP entries still refuse.

The following release owners have identical endpoint bytes:

| SDK owner under `.github/actions/` | Identical Git blob |
| --- | --- |
| `release-core/scripts/prepare-release.sh` | `525b02a8a2ebc890dd88f6fca62e882fd73ef695` |
| `deploy-core/scripts/common.sh` | `c5e0115894affb51d87bc9efd67943dcbcb1ce7a` |
| `release-core/scripts/package-release.sh` | `8322d96d3d33cfbfde73622b1a222d449de266a3` |
| `package-application-release-fastly/scripts/package-release.sh` | `9ba138f61293e6d3a2f235d53ad4502aaf90ee94` |
| `package-application-release-fastly/lifecycle-protocol.json` | `9f2d7d3e2cfe491ce7a7afc9a85698c4be231a8a` |
| `fastly-common/scripts/common.sh` | `fb5174ed1abbd4944eb8f2153d29046551902df1` |

Comparison with Auctioneer's
`qualification/harness/providers/{sdk,artifacts}.rs` requires no archive format
or lifecycle protocol change. Preserve exact schemas/members, digest/source
identity, path normalization/confinement, regular-file/symlink/duplicate/PAX
refusals, bounded metadata, isolated destination, pinned script bytes,
post-execution revalidation and staged-bundle verification. The SDK constant
must move coherently. Exact new-source offline execution and a built managed
release receipt remain separate requirements; identical scripts and synthetic
archive unit controls do not satisfy them.

## Dependencies, Tools And Resource Premises

The exact Fastly SDK/shared/sys/logging tuple must move coherently from 0.13.1
to 0.13.3, including its macro population. The SDK's exact URL requirement moves
from 2.5.8 to 2.5.9; Auctioneer's existing declared range permits it. The audited
codec/parser exact requirements remain supported. Retain the root
compiler/regex patches and their [provenance](../../../vendor/README.md).

The SDK tool declarations change Fastly CLI 16.0.0 to 17.2.0 and Viceroy 0.21.0
to 0.22.0. Its Viceroy patch/scripts include readiness, timeout and conditional-KV
regression owners. Review consumer tooling against actual guest/package checks;
changing a tool declaration without its matching installer digest is invalid.
Auctioneer's `.tool-versions` remains its source of truth. No other toolchain or
unconstrained dependency refresh is authorized by this audit. The SDK lockfile's
other updates are not automatically required consumer updates.

No source-only finding proves that an existing frozen numeric threshold must
change. The following changed representations/lifetimes do prevent reusing old
layout observations as current proof:

| Retained owner | Existing proof ownership and unresolved premise |
| --- | --- |
| App policy Arc/allowlist; client/request/dispatch identity fields; larger cache enum; Body policy; context/client/geo/JA4 state | SDK correspondence, #50 and #72-#75: target layouts, backing populations and overlap are not physically certified. |
| Default scheduler/release channels, watches, gates and queue guards, with zero registered tasks | SDK task/channel/scope correspondence, #50 and adapter owners: API non-use does not eliminate bookkeeping. |
| Axum native session/counters, entropy/sequence identity, lifecycle/diagnostic guards, status state and lingering close | #50/#72: connection-level owners can outlive application egress; stack/heap/host costs remain unqualified. |
| Fastly turn-budget cell, wake flags/registrations, backend identity/cache and callback/response overlap | #50/#73: callback cleanup is not backend-cache eviction or a physical waker/container bound. |
| Cloudflare release-gate/response-pump overlap and Spin compiled geo/rejecting scheduler | #50/#74/#75: guest/provider lifetime and physical costs remain separate from native measurements. |

The [current proof index](../resource-proof-ownership.md) must be reconciled
with these owners. Keep privacy/authorization decisions, HTTPS/SSRF protection,
cache bypass, absolute deadlines, independent limits, attribution, exact-once
cleanup, workload limits, ceilings and frozen thresholds intact. Current-head
checks must expose failures honestly; no new reserve is inferred from maximum
observed allocation or bounded wire length.

## Unchanged-Base Executed Baseline

The parent CREATOR controller executed these controls at clean immutable
Auctioneer base `7459a5266efcaabaf60c07466ec16df4b69597d9`, before any SDK/source
migration. The audit implementer inspected the retained baseline script/log;
the separate codec result is attributed to the parent's tool output. These are
291 passing baseline tests, not current-head migration qualification.

Baseline manifest SHA-256:
`220058e9675093f5c018b2fdda70b274ba25b91934328fd4974d00ae0fef457a`.
Baseline lockfile SHA-256:
`c3636143b7791c4b23d3d80c8531f1a2ffe663202b03c266013de37dd109ae7b`.
All commands retained the existing incremental target; heavy Cargo work was
serialized with `CARGO_BUILD_JOBS=2`. The existing SDK locator first ran as
`bash .github/workflows/scripts/test/locate-pinned-sdk.sh`, using a private
regular output file; exactly one absolute `EDGEZERO_SDK_ROOT` assignment was
validated and exported without shell evaluation.

| Exact command | Exit | Actual target results |
| --- | ---: | --- |
| `env CARGO_BUILD_JOBS=2 cargo test --locked -p auctioneer-core --test codec_pins` | 0 | 2 passed; no failures/ignored/measured/filtered. Separate parent tool output. |
| `cargo test --locked -p auctioneer-core --test edgezero_fanout --test ingress_admission --test probe_pending_reads --test aux_routes_wrapped` | 0 | `aux_routes_wrapped`: 3; `edgezero_fanout`: 2; `ingress_admission`: 29; `probe_pending_reads`: 4. |
| `cargo test --locked -p auctioneer-adapter-axum --test resource_profile` | 0 | 15 passed. |
| `cargo test --locked -p auctioneer-cli --bin auctioneer-cli qualification::harness::providers::` | 0 | 97 passed; 707 filtered. |
| `cargo test --locked -p auctioneer-cli --bin auctioneer-cli bidders::resources::` | 0 | 139 passed; 665 filtered. |

Verbatim libtest result lines, in the table's target order:

```text
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.61s
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.30s
test result: ok. 97 passed; 0 failed; 0 ignored; 0 measured; 707 filtered out; finished in 6.37s
test result: ok. 139 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 10.84s
```

No ignored guest control, allocation measurement, vendor package check or hosted
test is counted in this baseline. Successful provider unit controls do not
establish new-SDK release compatibility or actual provider operation.

## Trusted Server Source And Profile Boundary

Read-only GitHub file reads corroborated the design's frozen Trusted Server
snapshot `3eae56e8967fb837d031d5af785ac6fd75e9c4ea`; no consumer checkout was
mutated or built. These are frozen source facts, not a statement that a moving
PR head still matches or an affected consumer receipt has executed.

| File at the frozen snapshot | Git blob |
| --- | --- |
| [Root manifest](https://github.com/IABTechLab/trusted-server/blob/3eae56e8967fb837d031d5af785ac6fd75e9c4ea/Cargo.toml) | `ebbd7c81920d5cafdd5190e940839a7e5596e50f` |
| [Lockfile](https://github.com/IABTechLab/trusted-server/blob/3eae56e8967fb837d031d5af785ac6fd75e9c4ea/Cargo.lock) | `734a24311ac2aacef5e71211534def36b48145a9` |
| [Cargo configuration](https://github.com/IABTechLab/trusted-server/blob/3eae56e8967fb837d031d5af785ac6fd75e9c4ea/.cargo/config.toml) | `0c81704c8b940844751c11ee54b58976e5b3ba38` |
| [Core manifest](https://github.com/IABTechLab/trusted-server/blob/3eae56e8967fb837d031d5af785ac6fd75e9c4ea/crates/trusted-server-core/Cargo.toml) | `422a81c38f95c59454d4e5dc7b425fa0a2944642` |
| [Fastly manifest](https://github.com/IABTechLab/trusted-server/blob/3eae56e8967fb837d031d5af785ac6fd75e9c4ea/crates/trusted-server-adapter-fastly/Cargo.toml) | `a6fd9775fa4de7981fa9d890a979704c86c7b969` |
| [Fastly build declaration](https://github.com/IABTechLab/trusted-server/blob/3eae56e8967fb837d031d5af785ac6fd75e9c4ea/fastly.toml) | `37d0c0f29392d96d84f17ff702652e4ac4740da1` |

The root declares Auctioneer model/config/bidder dependencies and the
`jsonschema-macros-core`/`regex-automata` patches at one revision,
`7f0ee8a97dab947cf9c75024a47a980fb8411262`. The separate `esi` patch retains
its own upstream provenance. Ten locked SDK packages share exactly
`git+https://github.com/IABTechLab/edgezero?tag=v1.0.0#cfcbfd2f41934176bef8f1c48b5a91a927a42e28`.
The core's default graph includes the raw model; its optional `auctioneer`
feature adds configuration/bidder policy authoring, not `auctioneer-core`
engine execution. Lockfile population is not a proof of root-reachable
feature-off/on closures; the plan's actual metadata/tree controls remain due.

The root release profile explicitly declares `debug = 1`. The frozen provider
manifest's build command is:

```sh
cargo build --bin trusted-server-adapter-fastly --release --target wasm32-wasip1 --color always
```

That source command does not pass the optional `auctioneer` or reusable-sandbox
features. Cargo configuration supplies adapter aliases and a Viceroy runner,
without a global build target. Actual build invocation, compiler flags,
environment/CLI overrides, effective optimization/LTO/codegen settings and a
linked host artifact were not inspected or executed. Auctioneer's standalone
release profile cannot supply those facts. The final immutable source/patch
handoff, consumer repin/rerun, actual artifact execution and combined memory fit
retain their independent #265/#51/#76 acceptance.

## Qualification Still Required

Source inventory/blob comparisons and source/manifest inspection completed.
The baseline above completed at the old SDK. The target migration, identity
reader changes, Cloudflare flags and explicit taxonomy correction are not
implemented by this evidence commit; the narrow trusted-XFF proposal remains
pending. The approved current-head suite, all four deployment targets and guest
contracts, selected Fastly controls, vendor packaging/measurements, exact SDK
offline archive/preparation and managed-release receipt, and affected resource
gates have not been credited as target qualification here.

Tool acquisition alone is not an installation or runtime receipt. Unavailable
provider/consumer prerequisites remain unrun, not passing. A fresh official tag
check at final handoff, the attributed Trusted Server consumer rerun and the
actual linked-host profile/artifact facts remain required. No credentialed
provider write, hosted deployment, signing or rollout was performed by this
audit.
