# EdgeZero dependency source and compatibility audit

This is the Task 1 source/data checkpoint for [#284](https://github.com/IABTechLab/auctioneer/issues/284), governed by the [approved design](../../superpowers/specs/2026-12-17-edgezero101-dependency-upgrade-design.md) and [implementation plan](../../superpowers/plans/2026-12-17-edgezero101-dependency-upgrade.md). Dispositions describe implementation obligations, not passing upgrade verification. No dependency input, runtime source, test, threshold or reviewed premise has changed at this checkpoint.

## Immutable inputs

| Input | Recorded identity |
| --- | --- |
| Merged planning/main commit | `00aba717d9c5ebfce29aad88dcc75ddb39d4302c` |
| Explicit stack parent, PR #287 | `16c5c3c6555fee65964cb0ca4c7a73ca36cc81ef` |
| Initial stacked implementation base | `b98824b3914cd487ca18f6354ae17091265e2388` |
| Old official SDK endpoint | `cfcbfd2f41934176bef8f1c48b5a91a927a42e28` |
| New official SDK endpoint | `05dabecf17dcaddb4a2afb1471faf8811b7adbaa` |
| Frozen registry cutoff | `2026-12-17T22:02:37.332925+00:00` |

The no-clobber initializer saved the initial stacked HEAD in this worktree's private Git `upgrade-run/implementation-base`, before upgrade edits or audit commits. `input-identities.json` also records the main/plan/parent identities from `stack-setup.json`. A separate `git ls-remote --tags` check returned exactly one lightweight `refs/tags/v1.0.1` population at the new endpoint; the plan's parser and equality check exited 0. Fetching the expected SHA was not used as the tag check.

Both endpoint commit/tree/blob closures were fetched, without tags, into this implementation worktree's own private bare `edgezero-audit.git`. Private `upgrade-run/sdk-name-status.tsv`, `sdk-complete.diff` and `sdk-endpoint-diff.txt` retain the exact comparison. It has 283 changed paths. The runtime tree at the initial stacked base is the requested parent tree; the merged planning documents are separate inputs. Current test ownership is `auctioneer-provider`; old `auctioneer-bidder` paths in the frozen plan/inventory remain historical bytes.

## Behavioral SDK audit

All SDK paths and callables below refer to [the immutable new endpoint](https://github.com/IABTechLab/edgezero/tree/05dabecf17dcaddb4a2afb1471faf8811b7adbaa), compared with [the immutable old endpoint](https://github.com/IABTechLab/edgezero/tree/cfcbfd2f41934176bef8f1c48b5a91a927a42e28). `Retained` means keep the described source behavior and acceptance boundary; execution on the upgraded graph remains pending. `Adapted` names a necessary consumer/identity migration. `Blocked` identifies a decision required before implementing that affected path. Reading changed production bodies and their callers supplied these dispositions; file counts alone did not.

Acceptance owners below are the existing files/targets at the immutable Auctioneer implementation base. Their CI ownership comes from [Tests](../../../.github/workflows/test.yml), [Format/Clippy](../../../.github/workflows/format.yml), [Fastly](../../../.github/workflows/ci-fastly.yml), [Cloudflare](../../../.github/workflows/ci-cloudflare.yml) and [Spin](../../../.github/workflows/ci-spin.yml). Naming an owner does not claim it already exercises a new SDK branch.

### Core and decoder owners

| SDK owner/callable | Disposition and behavior | Auctioneer caller and acceptance owner |
| --- | --- | --- |
| `edgezero-core/src/compression.rs::{decode_brotli_stream,decode_brotli_payload,parse_brotli_prefix}` | **Adapted identity; retained strict behavior.** Prefix window/memory checks still precede codec construction. The new codec selects `BrotliState::new_strict`: within-cap large-window extension now fails `Decode(Brotli)`; over-cap prefixes retain `BrotliWindow`/`DecoderMemory` precedence. Trailing bytes/second stream/late source error remain refusals, with source released before yielding terminal error. | `auctioneer-core/src/outbound/{mod,wave}.rs`, `tests/codec_pins.rs`, existing inline decode/wave controls; Tests secure/default/insecure, conformance and adapter transport owners. Add targeted strict-extension positive/negative controls in these existing owners during implementation. |
| `docs/audits/2026-09-27-brotli-decoder-memory-accounting.md`; compression charge/regression | **Adapted source binding.** New Huffman growth-copy and old-ring overlap raise audited payload subtotal from 3,442,530 to 13,610,932 bytes. Fixed policy charge remains 16,777,216 plus separately charged final window; remaining 3,166,284 is reserved headroom, not an exact total-heap certificate. Strict WBITS <=24 is essential to the bound. | `codec_pins`; CLI resource producer/consumer, `auctioneer-adapter-axum/src/resource_profile.rs`, existing `resource_profile` and `resource_boot_parity` tests. Existing incomplete resource proofs stay incomplete; no ceiling/equation change authorized. |
| `docs/audits/2026-09-29-flate-decoder-memory-accounting.md`; `decode_{gzip,deflate}_stream` | **Adapted identity; retained bound.** New exact source tuple keeps Rust miniz backend, 77,824-byte reserved source subtotal and 1 MiB charge. gzip rejects bad magic earlier without allocation. gzip multi-member remains allowed; deflate remains one zlib stream, rejects trailing data. Lock-only `zlib-rs` membership is not a selected backend. | Same codec/resource owners; `auctioneer-config-data/build.rs` archive compression and CLI GVL archive reader are separate build/maintenance users. No allocation measurement was run here. |
| `edgezero-core/src/manifest.rs::{ManifestAdapterDeployed,ManifestAdapterDefinition,configured_option_fields}` | **Retained schema expansion; adapted Spin selection.** Adds deployed namespace/service IDs, explicit `cloud` and `allowed_outbound_hosts`; strict unknown fields remain rejected. Core validates structure, registered adapters own option/deployed-field policy. | Root `edgezero.toml`; `auctioneer-cli/src/application.rs::config_contract`; core config/manifest consumers. Existing CLI lane owns typed validation. |
| `src/after_response.rs::AfterResponseHandle` | **Retained.** `fetch_update` becomes `try_update`; same capped atomic update rejects excess work and preserves drop ownership. | Core App/hooks and adapter after-response run paths; core inline tests, adapter transport/cancellation controls, Tests workspace/artifact lanes. |
| `src/{addr,app,app_config,body,context,error,response,router,response_egress,response_egress_framing}.rs` | **Retained.** Changed hunks remove obsolete Drop lint expectations or add assertion diagnostics. Body/egress ownership and cleanup bodies are unchanged. Malformed test header values now use byte construction so new HTTP admission cannot erase the intended normalization negative. | Core handlers/config/outbound, existing ingress/egress and config lifecycle tests; Axum cancellation/privacy/wave tests and application-artifact lanes. |
| `src/outbound.rs`, `src/outbound/{batch,exchange,head,progress,scope,task}.rs` | **Retained.** Attribute-only changes, including redundant `must_use` and Drop/enum lint expectations; inspected cancellation, pending finalization and retained-owner bodies retain their ordering. | `auctioneer-core/src/outbound/{mod,wave}.rs`; inline independent wave/deadline/lease-release controls, `handler_wave`, Axum `cancellation`/`wave_transport`; Tests workspace and conformance. |
| `src/outbound/{redirect_tests,scope_tests,test_support,tests}.rs`, `test_support/native_body.rs`; `src/test_env.rs`; tests `outbound_prepared_client`, `outbound_time`, `record_api` | **Retained test/support behavior.** Removed lint expectations and improved empty-result diagnostics; documented one process-wide environment mutex. These dependency dev tests are not Auctioneer test execution. Auctioneer's selected test-support API retains SDK source/release witnesses. | Existing CLI qualification native/provider harness and core fake transport owners; CLI socket-isolation lane and workspace lanes. Preserve process/allocator isolation. |

The decoder audit's exact normal dependency anchors are in `edgezero-core/Cargo.toml`, not merely the SDK lockfile. The new Brotli audit binds alloc-no-stdlib 3.0.0, alloc-stdlib 0.3.0, async-compression 0.4.54, brotli 9.1.5, brotli-decompressor 6.4.2, compression-codecs 0.4.49 and compression-core 0.4.34. The flate audit additionally binds flate2 1.1.11, miniz_oxide 0.9.1, adler2 2.0.1, crc32fast 1.5.6 and simd-adler32 0.3.10. Registry responses retain independent checksums; later resolution must establish the selected single tuple and features before migrating any live identity oracle.

### Shared adapter and CLI boundaries

Paths in the next table are under `crates/edgezero-adapter/src/`.

| SDK owner/callable | Disposition and behavior | Auctioneer acceptance owner |
| --- | --- | --- |
| `registry.rs::{Adapter,AdapterExecutionTarget,AdapterExecContext,AdapterPushContext,ProvisionOutcome}` | **Retained.** Adds local/cloud provision outcomes, durable deployed IDs, pinned crate/manifest/cwd and child env; partial outcome IDs are persisted before errors. `cloud_target` is explicit; unsupported pinned-target dispatch refuses rather than rediscovering from cwd. Case-colliding logical store IDs refuse. | `auctioneer-cli/src/application.rs` SDK dispatch; existing config-contract/help targets and CLI lane. No custom Auctioneer adapter trait implementation requires a signature repair. |
| `local.rs::{AdapterLocalContext,AdapterLocalLayout,LocalArtifactKind}` | **Retained.** Pure adapter-owned artifact layout separates env/sensitive TOML/text previews and selects serve env input; no layout discovery or file write in these descriptors. | Existing CLI application command owner; disposable provision/serve controls need extension there. |
| `atomic_file.rs::replace` | **Retained.** Private create-new sibling, complete write/sync, atomic rename and directory sync; errors before rename preserve destination; post-rename durability error explicitly reports installed replacement. Caller owns serialization and path admission. | SDK provision/config reached through application dispatch; CLI lane. Existing Auctioneer tests do not yet exercise the new failure phases. |
| `env_records.rs::{records,redaction_records,decode_value,encode_value}` | **Retained.** Logical multiline quoted records preserve bytes, literal substitutions stay literal, NUL refuses, redaction hides commented/malformed/ambiguous tails. Encoding rejects values that cannot round-trip losslessly. | CLI serve/provision/diff owners; existing secret-metadata and typed config controls, extended with disposable hostile env fixtures in implementation. |
| `env_file.rs::{append_lines_dedup_with_header,preserved_name_conflicts,reject_symlink_components}` | **Retained.** Preserve operator records; deduplicate within a batch; reject newline/NUL injection and symlink writes; atomic content replacement and 0600 repair, with dry-run performing no write/mode change. Upsert API has no production caller. | Same CLI owner; never run against user local files. |
| `cli_support.rs::{declared_or_discovered_manifest,adapter_crate_dir,read_crate_name_at}` | **Retained.** Declared paths/crates are authoritative; no ambient manifest or ancestor-package fallback after an explicit declaration fails. | Actual root adapter declarations; application config-contract and provider build owners. |
| `cli_support.rs::{resolve_cargo_target_dir,config_build_target_dir_at}` | **Retained.** Explicit target-dir/env/config/include precedence suppresses stale conventional artifact fallback. Bounded include depth; child overlay matches the build environment. | CLI build/qualification harness, each provider's actual packaging command; CLI/default/artifact lanes. |
| `cli_support.rs::{validate_spin_outbound_host_contract,canonicalize_spin_http_hosts}` | **Retained.** Selected component's HTTP host set must equal the portable policy; non-HTTP Spin schemes remain outside that HTTP equality. | Root Spin policy and tracked `spin.toml`; application config-contract, Spin manifest/packaging owners. |
| `lib.rs`, `scaffold.rs`, `release.rs` | **Retained.** Exports new CLI helpers; blueprint adds tool/ignore/notes/option ownership for explicit scaffold generation only. Release exact-member verifier changes only a lint attribute. | CLI `new`, qualification immutable release reader; no automatic existing-file cutover. |

Paths in the next table are under `crates/edgezero-cli/` unless stated otherwise.

| SDK owner/callable | Disposition and behavior | Auctioneer caller and acceptance owner |
| --- | --- | --- |
| `src/args.rs`, `src/config.rs::{run_config_push_typed,run_config_diff_typed}`, `src/path_safety.rs` | **Blocked for local Fastly layout**, detailed below. `ProvisionArgs.local` is new/default false; existing public typed-config flags remain available. Traversal/absolute/symlink refusals remain. | Application dispatch at `src/application.rs:58`; help and config-contract tests, CLI lane. |
| `src/config.rs::{resolve_push_paths,run_config_diff_typed,run_config_gc}` | **Adapted.** Spin cloud selection is now only `adapter.cloud.unwrap_or(false)`. Preserve documented hosted selection explicitly; retain local SQLite separation. | Root Spin declaration and current `provider-handlers.md` hosted procedures; CLI and Spin provider owners. |
| `src/config.rs::{run_config_push_typed,recheck_before_write}`, `src/provision_lock.rs` | **Retained.** Shared advisory lock precedes read, releases for consent then reacquires/rechecks before write. Missing manifest refuses before lock-directory creation. Unix final open uses `O_NOFOLLOW`; code does not claim complete directory-race protection. | Existing application config owner; add disposable lock/no-write/error controls in CLI lane. |
| `src/config.rs` option/deployed-field and typed-secret gates | **Retained.** Selected adapter owns explicit options; wrong deployed fields refuse. Typed secrets retain logical labels and selected platform identity. | `application::config_contract` independent model/envelope and secret-metadata tests. |
| `src/{diff,stream}.rs`, config timestamp/diff rendering | **Retained.** UTC whole-second timestamp moves to time and stays outside content digest. Payload stdout errors propagate; narration/prompts remain stderr. | Independent envelope/digest fixtures and CLI/help tests; broken-pipe branch needs owner-local coverage. |
| `src/{lib,adapter,manifest_source,env_file}.rs` build/deploy/serve dispatch | **Retained.** Safe paths/options precede action; declared manifests become absolute before child cwd changes. Parent env outranks env-file then manifest/bind defaults; overlay stays child-only, no substitutions. Required secrets can come from overlay; auth skips runtime-secret prerequisites. Passthrough args stay out of logs. | Application SDK command dispatch; CLI/workspace/provider packaging owners. |
| `src/provision.rs::{run_provision,run_provision_typed,run_local_transaction}` | **Retained**, subject to local Fastly blocker. Local/cloud and live/dry-run modes stage private local previews; typed preflight precedes staging; partial base failure prevents typed follow-up. | Current untyped `Command::Provision`; application/help tests. Existing Auctioneer tests parse this command but do not execute new transactional behavior; extend disposable fixtures in that owner. |
| `src/provision.rs::{merge_deployed_into_manifest,write_baseline_to_disk,run_with_staging,render_dry_run_report}` | **Retained.** Preserve existing files/comments/modes/canonical casing; validate emitted deployed keys and checkpoint durable IDs before failure. Stage declared artifacts/metadata rather than runtime-state trees. Env and sensitive TOML preview redacts raw secret-bearing content. | Same CLI owner; no user manifest/secret/store changes authorized for verification. |
| `src/{generator,scaffold}.rs`, changed `src/templates/**` | **Retained for explicit `new`.** New projects provision local baseline files with adapter-owned tool/ignore/command metadata. Template registration errors propagate. Auctioneer already has declared paths; no application of the scaffold's file-layout cutover. | Exposed `Command::New` and help owner; upstream generated-project tests are separate, unexecuted here. |
| Template CLI typed provision dispatch | **Retained current Auctioneer dispatch.** Generated CLI now uses typed provision, but `application::config_contract::sdk_secret_metadata_stays_root_relative_without_a_source_wrapper` independently proves current Auctioneer typed metadata empty; its untyped provision loses no current entries. | Existing empty-secret-metadata test; changing dispatch is optional parity, not a demonstrated current defect. |
| `src/{shared_test_guards,test_support}.rs`; six changed integration/support test files | **Retained, dependency dev-only.** Shared process guard/fake layout adapters; generated celld proofs snapshot new scaffold metadata without adding local data. Remaining changes are diagnostics/lint cleanup. | Not compiled/executed as Auctioneer dependency tests. CLI socket-isolation owners retain their own guards. |
| `src/main.rs`, `src/bin/check_no_nested_app_config.rs` | **Unreachable bundled binaries.** Provision follow-up guidance and output-error exit handling affect SDK binaries; Auctioneer uses SDK library and its own main. Nested checker feature is not enabled. | No Auctioneer invocation found. |
| `edgezero-macros/src/app.rs::parse_handler_path`; macro derive test | **Retained.** Equivalent `map_or_default` normalization; derive test only improves empty-secret assertion. | `auctioneer-core` app macro, core tests/application artifacts; dependency test itself is unexecuted. |

### Four adapters and optional stores

Paths below are within the named SDK crate's `src/` unless specified.

| SDK owner/callable | Disposition and behavior | Existing Auctioneer acceptance owner and limit |
| --- | --- | --- |
| Axum `config_store.rs::{find_project_root_dir,manifest_root_from_env}`, `dev_server.rs::{anchor_at_project_root,build_kv_registry}` | **Retained.** `EDGEZERO_MANIFEST` parent anchors `.edgezero` config/KV state across cwd changes. Runtime persistent-volume symlinks remain allowed; CLI write guards differ. | Axum bootstrap; `tests/resource_profile.rs::native_store_keeps_startup_snapshot_until_restart`, health/boot tests; Tests workspace/artifact Axum. Disposable state only. |
| Axum `key_value_store.rs::RecordsUpgradeRequired`, `key_value_store_records.rs::initialize`, `dev_server.rs::record_open_failure` | **Retained refusal; unselected records path.** redb 5 recognizes old optional-string record tables as upgrade-required and preserves file; other type mismatches remain unavailable. Range type-argument removal preserves ordering. | Auctioneer declares config/secrets, no KV/record stores. No Auctioneer record-migration acceptance claimed; upstream record-preparation tests own that branch. No deletion/migration of operator DB authorized. |
| Axum `ingress_config.rs::parser_header_map_allocation_bytes` | **Adapted resource/source identity.** Cold header-map node adds `size_of<RandomState>() + 8 words`. Reconcile actual term rather than preserving old output by omission. | `src/{envelope,resource_profile}.rs`; `resource_profile::{offline_export_matches_every_bootstrap_term,declared_qualification_limits_match_the_actual_artifact}` and current-source CLI resource producer/consumer/reconciliation. |
| Axum `diagnostics.rs::next_sequence`; changed `after_response,connection,native_build,outbound/testing,outbound_executor,request,response,service,test_utils` | **Retained.** Sequence uses same checked-add exhaustion with `try_update`; other changed hunks are lint removal/equivalent `map_or_default`/test diagnostics. Retained release/cancel/deadline bodies inspected. | `cancellation`, `privacy_wire`, `usersync_transport`, `wave_transport`, `boot_envelope`; Tests workspace/artifact. |
| Cloudflare `after_response.rs::{reserve_wait_until,Scheduler::schedule,WaitUntilSlot::start}`, `response.rs::{start_prepared,WorkersCommitter}` | **Retained intentional behavior, host execution pending.** Fallible raw waitUntil reservation drops rejected unpolled task; pump registration failure occurs before writing/commit and reports TransportError once. | Auctioneer SDK run path and fanout façade controls do not exercise actual JS registration. SDK wasm rejection tests identify intended branches; Cloudflare CI packaging/build/size is not runtime scheduling proof. |
| Cloudflare `config_store{,/kv}`, `outbound{,/worker_impl/{testing,redirect_tests}}`, `request`, `test_runtime`; package/template changes | **Retained.** Production hunks are lint cleanup; new rejected-Context fixture supports SDK-only tests. SDK scaffold's Wrangler/date changes do not authorize changing Auctioneer compatibility date/flags. | Existing fanout/config owners, tracked `wrangler.toml`; Cloudflare build/upload-size job and cross-target artifacts. Matching worker-build migration remains required. |
| Fastly `logger.rs::install`; `after_response.rs::ArmedQueue::take`; changed `context,lifecycle,outbound,outbound/{progress,scope},response,response_testing` | **Retained.** Logger replaces chrono with time while retaining millisecond UTC `Z`; remaining runtime changes are equivalent defaults/lint/test diagnostics. | Actual guest `boot_logging` and `manifest_health_stores` in Fastly CI, then packaging/size; façade fanout controls remain distinct. SDK runner no longer binds demo manifest; Auctioneer owns its runner manifest. |
| Spin `outbound.rs::{exchange::run_exchange,describes_request_body}` | **Retained intentional attribution fix, guest execution pending.** Body-size/trailer completion errors remain RequestBodyUpload. Other completion errors wait for response to preserve Send failure; real response head keeps upload failure. Futures release before mapping. | Existing fanout/fanout_conformance store cause/lease tests explicitly do not run WASI HTTP. SDK exchange/resource tests describe branches; Spin CI loader/package/size does not execute those HTTP completion paths. |
| Spin changed `after_response,config_store,geo,kv_pagination,outbound/{head,scheduling,spin_impl/test_support,test_support},response,response/tests/handoff,secret_store`; tests/support | **Retained.** Runtime hunks remove lint expectations; support exposes classifier and improves phase assertions. | Existing Spin fanout/secret/manifest controls, Spin provider lane; upstream dependency tests are not Auctioneer executions. |
| All four `cli.rs`, newly split `cli/*`, deleted provider `.hbs` templates | **Retained callback ownership**, with local Fastly blocker and Spin adaptation. Axum validates declared crate/anchors Cargo; CF preserves tracked namespace/preview IDs and checkpoints partial cloud creations; Fastly merges only owned tables, preserves externally file-backed secrets and chunk/root/GC refusals; Spin preserves operator values/inline shapes, handles explicit sole-component rename and refuses non-SQLite local backends. Missing manifests synthesize, existing ones are retained. | Application SDK dispatch, existing config-contract/help targets and CLI lane. New disposable provision/store/redaction/path controls belong there; no cloud/store mutation ran. |
| Fastly `cli/{local_vendor,staging,gc}.rs` | **Retained.** Private vendor manifest isolates rewrites, merges only validated service ID against unchanged source; staging passes child env/token and preserves source/version/package/resource snapshot guards. GC time parser preserves fractional-second ceiling and accepted separator check. | Existing CLI immutable-release/qualification owner; new branch coverage must use fake CLIs/private project roots, not deploy. |
| `edgezero-store-aws/{dynamodb_kv,secrets_manager}.rs` and three test files | **Unreachable service implementations.** Changes move AWS BehaviorVersion with cohort. Axum native-bindings selects package with default-empty features, not AWS service clients. | No `aws-*` service features forwarded by current Auctioneer manifests. Keep them disabled; no AWS execution claim. |
| `edgezero-store-celld/{client,kv,records_tests,test_support}.rs`, `tests/stock_records_interop.rs` | **Unreachable KV/record implementations; retained package interface.** Changed production protocol has no semantic delta; tests/lints adjust. | Native package can appear in lock while `kv`/`records` remain disabled; no service enabled or called. |

### Concrete local Fastly design blocker

At the [target path guard](https://github.com/IABTechLab/edgezero/blob/05dabecf17dcaddb4a2afb1471faf8811b7adbaa/crates/edgezero-cli/src/path_safety.rs#L243), `assert_provision_paths_contained` compares normalized `root.join(manifest)` against `root.join(crate)` and refuses an outside-crate manifest. `config.rs` calls it through the local push helper (lines 543–548/611), directly for local diff (811–816), and `provision.rs` calls it in both untyped (133–138) and typed (416–420) local entry points.

At the immutable Auctioneer base, `edgezero.toml:201–203` declares crate `crates/auctioneer-adapter-fastly` and workspace-root `fastly.toml`. `README.md:278–283` advertises `config push --adapter fastly --local`; application dispatch reaches SDK typed push/diff. `application::config_contract::fastly_local_config_starts_empty_until_push` reads the root manifest but does not execute push. The new source therefore refuses that documented local write path before provider dispatch, plus local diff/provision. There is no public argument to relax this guard; typed provision repeats it, and `runtime_config` is a Spin backend selector.

Build/serve/deploy/config validate and cloud config push use the project-safe guard, which explicitly permits a project-root manifest. Fastly CI directly packages from the workspace root. This finding does not establish a packaging/runtime/cloud-dispatch failure. The approved design forbids automatic scaffold layout cutover: a concrete compatibility decision is required before implementing the affected local path. No layout change, guard bypass or workaround is selected here.

### Tool and unreachable-code closure

The actual archive verifier `.github/actions/release-core/scripts/prepare-release.sh` and its `.github/actions/deploy-core/scripts/common.sh` dependency are unchanged between endpoints. Changed action files are SDK deploy-core test driver, deploy-fastly smoke fixture and versions data; Auctioneer invokes none of them. Its own provider scripts remain authoritative.

The 43 changed `edgezero-test-harness` files (manifest/locks, accepted dependency records, fixtures, runners, startup/check/evidence sources), SDK examples, changed top-level smoke/CI scripts and `scripts/lib/*`, SDK Viceroy patch, SDK workflow, scaffold guides/planning documents, package metadata, release notes and lint instructions are not called by Auctioneer source/workflows. They were separated from reachable production code; upstream test/harness implementation was not read end-to-end or represented as Auctioneer acceptance. Changed dependency-dev adapter/CLI/core tests were inspected for changed contracts, not all unchanged test bodies. Both decoder audit documents and all selected production changes above were read. The private complete endpoint census preserves all 283 paths, including renamed/deleted fixtures, without silently treating upstream checks as executed product evidence.

## Candidate and constraint census

The [complete re-query table](edgezero101-registry-candidates.tsv) is nonexecuted discovery evidence, has no build consumer and declares no dependency selection. It covers the union of 419 frozen inventory names, 412 registry names at the actual implementation base and 368 names in the target SDK's published lock: 455 unique names. SDK lock membership is a discovery superset, not a fabricated resolved Auctioneer graph. Raw API bodies, names, request script, candidate JSON and SHA-256 receipts remain in private `upgrade-run/registry-raw/` and adjacent files. Queries use `https://crates.io/api/v1/crates/{name}`.

Selection drops yanked releases; it tests prerelease only in the SemVer core before `+`, preserving build metadata such as `+spec-1.1.0`. Numeric core precedence selects the newest stable at/before the frozen cutoff. Equal-precedence build variants are retained verbatim; publication time breaks equal-core ties in this discovery table, not Cargo resolution. Later stable publications are listed in their own column and do not move a target. The frozen inventory remains byte-for-byte intact. Registry/publication/yanked status must be rechecked on the final resolved publication head as the plan requires.

| Actual upstream declaration/edge | Source/root classification and required treatment |
| --- | --- |
| Brotli `=9.1.5`, cutoff latest `9.1.6` | Binding normal edge from `edgezero-core` and Cloudflare; all engine/adapter roots select core. Preserve approved SDK tuple; config-data build compression must align. This is the accepted exact-pin exception. |
| Rustls SDK `=0.23.48`, cutoff latest `0.23.49` | Only Axum dependency **dev** section references this workspace pin. Dependency dev edges do not bind Auctioneer's normal/build roots. Auctioneer CLI owns direct rustls and may choose reviewed latest; reqwest normal closure still selects TLS implementation. Future actual feature-tree evidence required. |
| AWS config `=1.14.0`, DynamoDB `=1.143.0`, Secrets Manager `=1.132.0`, smithy-runtime-api `=1.22.3` | Four conditional accepted cohort pins, below cutoff latest `1.15.0`/`1.144.0`/`1.133.0`/`1.23.0`. `edgezero-store-aws` normal service dependencies are optional and non-wasm-only. Current Axum `native-bindings` selects package but none of `secrets-manager`, `dynamodb-kv`, `dynamodb-records`, `appconfig-agent`. No selected service-client constraint is claimed and none may be enabled. |
| `edgezero-cli -> fs4 ^0.13`, feature `sync` | New normal library edge, selected by Auctioneer CLI `application`, cutoff latest fs4 `1.1.1` outside range. Concrete upstream transitive-major constraint; do not loosen SDK requirement. Static root is the native default/application CLI (and workspace builds selecting it), not the maintenance-only CLI or serving guests. Final resolved version and any required retained-version decision remain pending; not a newly approved exact-pin exception. |
| `edgezero-adapter-spin` CLI -> rusqlite `^0.43` with bundled SQLite; Axum -> redb `^5.0.1`; adapter/CLI -> walkdir `^3` | Real normal optional/CLI edges, not dependency-dev tests. Preserve local store refusal/ownership and actual native CLI reachability; target and final selected versions require Task 4 resolution. |
| SDK core decoder/parser exact normal anchors; `edgezero-adapter-axum -> reqwest =0.13.5` | Bind downstream despite upstream lock not being inherited. CLI's reviewed TLS feature migration must unify without native-tls/OpenSSL or extra HTTP2/system-proxy features; SDK transport disables automatic decoding per client. Source audit does not substitute for four-root TLS guard execution. |
| `worker =0.9.0`, `wasm-streams =0.7.1`, `spin-sdk =8.0.0`, Fastly cohort `=0.13.3` | Selected provider feature edges keep ABI/source identity. Worker normal dependency retains chrono for Cloudflare host/wasm builds; remove chrono only from both CLI roots as reviewed, without enabling time large-dates. Provider artifact execution remains separate. |

### Static constraints already established by source

The source census below separates known constraining declarations from the lockfile discovery superset. Published parent manifests were read from authenticated `.crate` archives: each SHA-256 matches that exact version's entry in the cached public registry response. Private `constraint-archives/` retains normalized and original manifests plus archives; `static-constraint-manifests.json` records 99 authenticated parent/helper source tuples. These are source/data reads, not Cargo resolution or execution. SDK source edges refer to the immutable endpoint above; registry paths identify immutable `name-version/Cargo.toml` tables.

Candidate admissibility was checked against the actual owning requirement, not a numeric-major comparison. Bare `1.2.1` means Cargo's caret range below 2; bare `0.13.0` stays below 0.14; exact `=0.8.4` admits only that patch. The listed cutoff candidates are excluded by the shown ranges. `static-constraint-edges.json` retains 113 comparisons for all owning manifest edges in the SDK older-series discovery seed, including dependency kind, target condition and optional flag. The additional base/compiler-source checks below cover comparable constraints absent from that SDK seed.

| Constraining immutable source / actual declaration | Static Auctioneer root, target and disposition |
| --- | --- |
| `fastly-0.13.3/Cargo.toml` `[dependencies.downcast-rs] = "1.2.1"` | **Retained source constraint:** excludes cutoff downcast-rs 2.0.2. `auctioneer-adapter-fastly`'s wasm dependency/`fastly` feature selects SDK Fastly; SDK pins this cohort exactly. Mandatory normal edge for the `wasm32-wasip1` Fastly guest, not a dependency dev edge. |
| Same Fastly manifest `[dependencies.itertools] = "0.13.0"` | **Retained source constraint:** excludes cutoff itertools 0.16.0; mandatory normal edge of that same selected Fastly guest. The pre-1.0 minor band is incompatible even though both numeric majors are zero. |
| `fastly-sys-0.13.3/Cargo.toml` `[dependencies.bitflags] = "^1.3.2"` | **Retained source constraint:** excludes cutoff bitflags 2.13.2. Fastly and SDK adapter normal edges select this exact sys cohort for the guest. No new exact-pin exception or requirement relaxation is assumed. |
| `fastly-0.13.3` normal `sha2 ^0.9.3`; `sha2-0.9.9` normal `digest 0.9`, `block-buffer 0.9`, `opaque-debug 0.3`; digest/block-buffer normal `generic-array 0.14` | **Retained source family:** mandatory Fastly guest path excludes cutoff SHA2/digest 0.11.3, block-buffer 0.12.2, opaque-debug 0.4.0 and generic-array 1.4.5. The compatible final patches remain resolver facts. This separate upstream SHA family does not constrain Auctioneer's direct modern SHA declaration. |
| `fastly-0.13.3` normal `thiserror ^1.0.40`; `thiserror-1.0.69` normal `thiserror-impl =1.0.69` | **Retained source family:** Fastly guest requires the older error major, excluding cutoff 2.0.21. Proc-macro implementation compiles on the build host; it is not a second runtime SDK. |
| `fastly-0.13.3` normal `fastly-macros =0.13.3`; its normal `syn 1.0`. `spin-sdk-8.0.0` normal `spin-macro 8.0.0`; its normal `syn 1.0` | **Retained build-host compiler family:** selected Fastly/Spin feature roots force syn 1 for their proc macros, excluding cutoff syn 3.0.10. Auctioneer's direct syn 3 does not replace these edges. |
| `async-stream-0.3.6` normal `async-stream-impl =0.3.6`; implementation normal `syn 2.0.2`; also thiserror-impl 1's `syn 2.0.87` | **Retained build-host family:** SDK core/adapters select async-stream and Fastly selects old thiserror; syn 2 remains required independently of the syn 1 and direct syn 3 populations. Dependency normal edges to proc macros are not dependency dev tests. |
| `axum-0.8.9` normal `matchit =0.8.4`; `worker-0.9.0` normal `matchit 0.7` | **Retained separate router families:** native Axum root and Cloudflare `cloudflare` feature root respectively exclude cutoff matchit 0.9.2. Worker feature forwarding compiles on host as well as `wasm32-unknown-unknown`; matchit 0.7 is not inferred only from the SDK lock. |
| `edgezero-cli/Cargo.toml -> fs4 0.13`; `edgezero-adapter-spin` native CLI -> `rusqlite 0.43`; `rusqlite-0.43.0` native normal -> `libsqlite3-sys 0.40.0` | **Retained native application-CLI families:** cutoff fs4 1.1.1, rusqlite 0.44.0 and libsqlite3-sys 0.41.0 are not admitted. SDK selects fs4 sync and bundled SQLite explicitly. Spin's `cfg(not(target_arch = "wasm32"))` excludes SQLite from serving guest artifacts; maintenance-only CLI does not select SDK application CLI. |
| `reqwest-0.13.5` non-browser-wasm normal `tower-http 0.6.8`, with `follow-redirect` | **Retained native transport family:** cutoff tower-http 0.7.1 is excluded in the SDK Axum and reviewed maintenance/default CLI transport roots. This normal edge exists without reqwest's default features. Preserve the separate reviewed TLS feature guard. |
| `handlebars-6.4.4` normal `derive_builder 0.20.2` and `num-order 1.2.0`; derive-builder macro/core chain -> normal `darling 0.20.10`; num-order -> normal `num-modular 0.6.1` | **Retained application-CLI source families:** SDK CLI `cli` selects Handlebars; native CLI build includes derive-builder's host proc macros. Cutoff darling/core/macro 0.24.1 and num-modular 0.7.0 are excluded. Darling 0.20's internal core/macro edges are exact `=0.20.11` in the inspected published tuple. SDK adapter dependency-dev Handlebars is not the reason this root selects it. |
| `validator-0.21.0` derive feature -> `validator_derive 0.20`; `validator_derive-0.20.1` normal `darling 0.23` | **Retained build-host family:** workspace and SDK validator derive selections require the other Darling band, excluding 0.24.1. Darling 0.23's internal core/macro edges are exact `=0.23.0` in that source tuple. |
| Handlebars normal `pest 2.2.0`; `pest-2.9.7` std -> `pest_stack_guard 1`; its listed native desktop targets -> `psm 0.1.24` / `stacker 0.1.25`; `psm-0.1.32` build -> `ar_archive_writer 0.5.0`; writer normal -> `object 0.39` | **Retained native build-source constraint:** on the reviewed macOS/Linux aarch64/x86_64 CLI host targets the stack guard selects this path; cutoff object 0.41.1 is excluded by the archive-writer requirement. The writer runs in a build dependency chain. This does not constrain Auctioneer's direct object tooling declaration to the old band. It is not claimed for guests or every OS. |
| `spin-sdk-8.0.0` normal `wasip3 0.10` with `wit-bindgen-macros`; `wasip3-0.10.0+wasi-0.3.2` normal `wit-bindgen 0.63.0` | **Retained Spin source families:** excludes cutoff wasip3 0.12.0+wasi-0.3.2 and wit-bindgen 0.64.1. SDK `spin` selects this unconditional source path for Spin guest/host compilation; it does not prove execution of a WASIp3 host. |
| `wit-bindgen-0.63.0` macros -> normal `wit-bindgen-rust-macro 0.63.0`; its normal core/rust `0.63.0`; Rust helper -> `wit-component`, `wasm-metadata` `0.262.0`; component/core -> `wit-parser 0.262.0`; component/metadata -> encoder/parser `0.262.0` | **Retained Spin build-host WIT family:** macro generation requires the older compatible source bands, excluding cutoff WIT helpers 0.64.1 and wasm tooling 0.264.0. This is independent of Auctioneer's direct artifact-tooling upgrade. Optional encoder-to-parser edges are enabled by the inspected component/metadata helper feature selections. |
| `jsonschema-0.66.1` normal `email_address 0.2.9` and `num-bigint 0.4` | **Retained reviewed compiler-cohort source constraints:** exclude cutoff email_address 0.3.0 and num-bigint 0.5.1. Provider native schema root selects jsonschema with macros; guest inclusion stays confined to existing schema-artifact-staging inspection. These are source facts, not approval of changed N1/runtime premises. |
| `jsonschema-0.66.1` and `jsonschema-macros-core-0.66.1` normal `fancy-regex 0.21.0`; fancy-regex normal `bit-set 0.8`; `bit-set-0.8.0` normal `bit-vec 0.8.0` | **Retained compiler/runtime and build-host families:** excludes cutoff bit-set 0.11.1 and bit-vec 0.10.2 even after the reviewed fancy-regex update. Existing first-party proptest uses a separate test root; it does not erase this compiler-cohort band. |
| `referencing-0.66.1` normal `hashbrown 0.17` with defaults; `hashbrown-0.17.2` default allocator feature -> normal optional `allocator-api2 0.2.9` | **Retained compiler-cohort source constraint:** the selected default feature activates allocator-api2's old band, excluding cutoff 0.4.0. Native provider/runtime and macro build-host referencing roots supply this selection; future resolved-feature receipts must confirm it without altering default forwarding. |
| `referencing-0.66.1` normal `parking_lot 0.12.3`; `parking_lot-0.12.5` normal `lock_api 0.4.14` and `parking_lot_core 0.9.12` | **Retained compiler-cohort synchronization families:** exclude cutoff parking_lot 0.13.0, lock_api 0.5.0 and parking_lot_core 0.10.0. Same native/inspection/build-host roots; no source gate has been migrated. |
| Root `png =0.18.1`; `png-0.18.1` normal `miniz_oxide 0.8` | **Retained first-party test-only constraint:** core's dev dependency, used by `tests/usersync_reference.rs::decode_pixel`, excludes cutoff inflater 0.9.1. The SDK's new 0.9 decoder tuple cannot remove this distinct test inflater. Core test CI owns it; no production SDK decode or resource premise is inferred from it. |

The inspected selected families above retain older compatible releases because their actual source requirements exclude the dated latest candidate. They are named upstream constraints, not newly approved exceptions or permission to loosen a dependency. Task 4 must record the real selected compatible versions, target/feature closure, latest-stable exceptions and any required maintainer decision on the coherent candidate.

The remainder of the SDK/base lock census has narrower dispositions:

| Discovery population and owning edge | Static disposition / applicable target |
| --- | --- |
| Fastly sys normal `wit-bindgen 0.63.0` only at `cfg(not(target_env = "p1"))` | **Target-unselected for Fastly WASIp1.** Do not attribute Spin's selected WIT macro family to a Fastly P1 edge which is disabled there. |
| SHA2 0.9 normal cpufeatures `0.2` only on aarch64/x86/x86_64; AWS optional SHA1 0.10 -> digest 0.10 / crypto-common 0.1 / block-buffer 0.10 | **Target/feature-unselected:** cpufeatures edge is false for Fastly wasm; optional AWS service/SSO graph is not selected. Its crypto-common exact generic-array `=0.14.7` does not force that patch into the Fastly-only generic-array family. |
| `aws-lc-rs-1.19.0` optional normal aws-lc-sys `0.47.0` | **Mutable parent population:** this inspected parent forces its child band when selected, but the reviewed rustls/webpki requirements admit cutoff aws-lc-rs 1.20.0. SDK lock's old sys band is not itself a new retained constraint on the future candidate; resolve and audit the actual provider source at Task 4. |
| `ring-0.17.14` normal getrandom `0.2.10`; reqwest HTTP3 -> quinn -> quinn-udp `0.5` | **Feature-unselected in reviewed roots:** ring provider and reqwest HTTP3 are absent from the selected AWS-LC/TLS features. Do not count their old getrandom/UDP families as selected runtime constraints. |
| Reqwest browser-wasm optional normal wasm-streams `0.5`, activated by `stream` | **Feature/root-unselected:** reviewed CLI/Axum reqwest roots are native and exclude stream; native AWS/celld stream users stay disabled. Cloudflare transport uses its own pinned wasm-streams 0.7.1. |
| JNI normal/build Windows-link `0.2` / walkdir `2`; minicov build walkdir `2.3.2` | **Target/dev-unselected:** rustls-platform-verifier JNI applies to Android (or its unselected docsrs feature); minicov comes from dependency-dev wasm-bindgen-test under unstable coverage cfg. Neither supplies the reviewed desktop CLI/guest graph's ordinary walkdir 3 source. |
| Windows-only sys/link/targets/architecture crates: fs4 `windows-sys 0.59`; ring `0.52`; native utility/verifier `0.61` or bounded `<0.62`/`<=0.61.*`; sys -> windows-targets `0.52`; architecture helpers `0.52.6` | **Target-unselected for the reviewed macOS/Linux and wasm targets.** Their requirements exclude cutoff sys/link 0.101 and targets/helpers 0.53, but are not executed acceptance roots here. Exact per-edge cfg/requirements remain in the private manifest receipt. |
| mio normal wasi `0.11.0` at `cfg(target_os = "wasi")`; getrandom 0.2 normal wasi `0.11` at same OS | **Conditional/unproved population:** native CLI/Axum host network roots do not meet that cfg; ring path is disabled above. Lock membership does not establish a guest mio networking selection. Actual guest/test target roots remain a Task 4 graph check. |
| Base compiler cohort 0.62, decoder/allocator/Brotli old graph, redb 4, rusqlite 0.40/SQLite 0.38, reqwest 0.12, worker 0.8/old macros/sys/strum/streams, direct wasm tools 0.263 | **Reviewed replacements, not retained source constraints.** New cohort/SDK declarations are the source of the rows above. Final removal/duplicate checks still require actual resolution; historical source payloads remain unchanged. |
| Base getrandom 0.3 from old schema/ahash; r-efi 5/6 and wasip2 1 / wit-bindgen 0.57 | **Not statically forced by the new source:** ahash 0.8.17 admits `>=0.3.1, <0.5` and selects getrandom 0.4 on wasm, while cutoff getrandom 0.4.4 uses r-efi 7 only under UEFI cfg. These base-only optional/OS branches are not newly retained targets. |
| Base system-configuration/core-foundation and windows-registry via hyper-util system proxy; Windows core/interface/implement/result/strings via chrono clock | **Feature/OS-unselected in reviewed roots:** maintenance TLS migration drops system-proxy; CLI drops chrono; worker 0.9's retained chrono normal dependency disables defaults and selects wasmbind, not clock. No unrelated OS source retirement or all-target resolution is claimed. |
| Base optional fraction/num/num-rational extra paths to num-bigint; redox_syscall via parking_lot_core | **Feature/OS-disposed:** reviewed macros-only schema features do not select arbitrary-precision fraction; target jsonschema's unconditional num-bigint 0.4 is already captured above. Redox syscall is target_os=redox-only, not a reviewed native/guest target. |

No upgraded lock or Cargo feature graph was generated in Task 1. The known source constraints are recorded now; Task 4 owns actual resolution, feature/root/target receipts and final retained-version decisions. No compiler/std premise or service enablement is approved by this checkpoint.

## Identity-hit classification at the actual base

The plan's exact five-pattern `git grep` produced 455 lines in 117 files at `b98824b3914cd487ca18f6354ae17091265e2388`; discovery counts from the earlier plan are not oracles. The extended private search used every baseline registry version/checksum plus SDK selector/commit and source-citation markers, producing 2,336 lines in 246 files. That superset includes unrelated OpenRTB/protocol/Unicode numbers, URLs and external captures; those are not dependency identities to replace. No raw customer/operator data was added to evidence.

The per-hit grouping below lists immutable-base paths and exact matching line populations, splitting mixed files by class. `Live` is an active source/identity check or its deliberately current positive/negative fixture; `Synthetic` means independent fake input not bound to the live tuple; `Frozen` means historical bytes/provenance; `Citation` means a current source-bound premise requiring a fresh body/line audit. The original lines remain privately reproducible through `git show <implementation-base>:<path>` and the retained grep receipt. A caller/CI key names the existing owner, not an executed check here.

Additional checksum/feature/source owners beyond the five-pattern search are explicit:

| Immutable-base owner | Classification, caller and actual CI owner |
| --- | --- |
| Provider `schema_vendor/mod.rs:12–72` archive, patch, patched/added member and license hashes | **Live**, `schema_vendor::verify`/replay through schema build/compiler controls; Tests compiler-conformance, source probes/application artifacts and secure/development owners. Independent authentic new archive/patch packet precedes migration; retain old archives. |
| Provider `schema_build/schema_regex_vendor/mod.rs:14–53` and `regex_dependencies.rs:16` | **Live**, regex archive/patch hash, 25-feature set and syntax checksum; metadata/source controls in compiler/source owners. Unchanged regex candidate is not permission to alter hash/features or skip Rust/layout correspondence. |
| Provider `schema_build/regex_dependencies.rs:118–146` | **Live**, `helper_runtime_registry` names seven packages/five unconditional normal edges, including jsonschema-value -> num-cmp. Metadata extraction must observe actual graph. The num-cmp removal is an N1 technical premise change requiring fresh review/decision. |
| Provider `schema_validation/operations/premises/mod.rs:1093–1242` | **Live**, `validate_dependencies` and `validate_helper_runtime_dependencies` exact versions/checksums/features/count/lock join, called by current source/resource handoff; Tests metadata-development/source producers. Keep refusal branches and coefficients. |
| Provider `schema_validation/handoff/source/mod.rs:1527–1601` | **Live independent oracle**, `assert_registry_projection` real-source dispatch, seven literal expected package hashes/features; source-opening/closing and producer owners. Do not replace expectations with upgraded lock observations. |
| Provider `schema_validation/operations/premises/mod.rs:3170–3270,3540–3575` | **Synthetic**, fixture premise snapshots including fictional/unqualified archive identities; controls independently mutate identity/features. Distinguish these from live validators above. |
| Runtime `auction_budget.rs:135`, `bidder_credentials.rs:615–636`, `bounded_json.rs:231`, `budget.rs:1186` | **Citation**, std Arc/RawVec/String and Serde/JSON/float-format allocation premises; runtime/exchange/core allocation and funding tests in secure/default/insecure lanes. New bodies, compiler and applicable helper source require audited premise packet before editing citations. |
| Provider `schema_{heap_layout,nfa_heap,onepass_bounds,onepass_construction,pool_heap}` and `schema_nfa_heap/target.rs` source-line comments | **Citation**, std/regex topology, growth and layout models; provider metadata-development, compiler-layout ABI and source probes. Re-read cited bodies/lines; unchanged regex version alone cannot establish new std applicability. |
| Current docs `development.md`, `provider-handlers.md`, `resource-proof-ownership.md`; schema qualification current status at line 42 | **Citation/current contract**, current SDK/decoder/compiler/resource handoff. Current docs migrate with proven source; dated narrative and captured numbers remain frozen. Resource envelope compiler transcript is a recorded capture, not the current compiler oracle. |

Rust/std gate migration remains blocked until Task 2's reviewed packet and explicit maintainer decision. Compiler packet approval is separately required before Task 4 applies prepared readers. N1/runtime source/coverage decision is required before changing helper projection/count/rows: the target jsonschema-value replaces num-cmp with different comparison code. This audit changes none of those gates or independent expectations.

| Base path | Matching lines | Class | Caller / CI owner |
| --- | --- | --- | --- |
| `.github/workflows/scripts/test/locate-pinned-sdk.sh` | 3 | Live | Pinned SDK locator; CI source/artifact/compiler/provider setup callers |
| `crates/auctioneer-adapter-axum/src/resource_profile.rs` | 24 | Live | Current profile producer/identity oracle; Tests resource_profile/resource reconciliation |
| `crates/auctioneer-adapter-axum/tests/resource_profile.rs` | 570,591 | Live | Current profile producer/identity oracle; Tests resource_profile/resource reconciliation |
| `crates/auctioneer-cli/src/bidders/resources/mod.rs` | 905,1177,1179,1211,1271,1275,1280,1294,1311,1356,1393,1399,1411,1421,1437–1438,1446 | Live | Current SDK identity/qualification positive and negative controls; Tests CLI/full-cli |
| `crates/auctioneer-cli/src/bidders/resources/records/mod.rs` | 1520 | Live | `fixture_identity` asserts current included lock source; CLI resource record tests |
| `crates/auctioneer-cli/src/bidders/resources/review.rs` | 859,863 | Live | `audit_identity_is_bound_to_baseline_lock_sdk_and_declared_compiler_independently` asserts current included lock/build tuple in disposable repository; CLI tests |
| `crates/auctioneer-cli/src/bidders/resources/review.rs` | 892–893,913–914 | Synthetic | Baseline identity reader/independently authored revision fixture; CLI resource review tests |
| `crates/auctioneer-cli/src/qualification/harness/commands.rs` | 363 | Live | Current SDK identity/qualification positive and negative controls; Tests CLI/full-cli |
| `crates/auctioneer-cli/src/qualification/harness/providers/mod.rs` | 14,689 | Live | Current SDK identity/qualification positive and negative controls; Tests CLI/full-cli |
| `crates/auctioneer-cli/tests/qualification_harness.rs` | 129 | Live | Current SDK identity/qualification positive and negative controls; Tests CLI/full-cli |
| `crates/auctioneer-core/tests/codec_pins.rs` | 30,43,119,221,231,263 | Live | Independent decoder/SDK lock identity; Tests core secure/default/insecure |
| `crates/auctioneer-core/tests/fixtures/resource_envelopes/audit.toml` | 6,11,43,52,57,1007,1016,1021,1951,1960,1965,2909,2918,2923 | Frozen | Reference/capture reader; provider conformance or core resource baseline/CLI review tests |
| `crates/auctioneer-core/tests/fixtures/resource_envelopes/catalog-baseline-patched-lock.toml` | 6,11,43,52,57,1007,1016,1021,1951,1960,1965,2909,2918,2923 | Frozen | Reference/capture reader; provider conformance or core resource baseline/CLI review tests |
| `crates/auctioneer-core/tests/fixtures/resource_envelopes/catalog-baseline.toml` | 6,11,43,52,57,1007,1016,1021,1951,1960,1965,2909,2918,2923 | Frozen | Reference/capture reader; provider conformance or core resource baseline/CLI review tests |
| `crates/auctioneer-provider/tests/conformance/fixtures/reference/schema-residency/README.md` | 18 | Frozen | Reference/capture reader; provider conformance or core resource baseline/CLI review tests |
| `crates/auctioneer-provider/tests/conformance/fixtures/reference/schema-residency/hosted-growth-081b521.json` | 1822,2163,13864,16572,16628,16632,18413,18754,38161 | Frozen | Reference/capture reader; provider conformance or core resource baseline/CLI review tests |
| `crates/auctioneer-provider/tests/conformance/fixtures/reference/schema-residency/hosted-growth-4a863c6-default.json` | 1822,2173,13901,16619,16675,16679,18466,18817,38225 | Frozen | Reference/capture reader; provider conformance or core resource baseline/CLI review tests |
| `crates/auctioneer-provider/tests/conformance/fixtures/reference/schema-residency/hosted-growth-4a863c6-development.json` | 1822,2175,13903,16621,16679,16683,18470,18823,38231 | Frozen | Reference/capture reader; provider conformance or core resource baseline/CLI review tests |
| `crates/auctioneer-provider/tests/conformance/fixtures/usersync/codec-qualification.md` | 14 | Frozen | Reference/capture reader; provider conformance or core resource baseline/CLI review tests |
| `crates/auctioneer-provider/tests/data/schema-matchers/native-pilot-20261027.json` | 37 | Frozen | Reference/capture reader; provider conformance or core resource baseline/CLI review tests |
| `crates/auctioneer-provider/tests/data/schema-matchers/native-refined-20261027.json` | 38 | Frozen | Reference/capture reader; provider conformance or core resource baseline/CLI review tests |
| `crates/auctioneer-provider/tests/schema_build/compiler_layout.rs` | 2010–2011,2021,2035,2041,2050,2060,2062–2063,2068–2069,2073–2074 | Synthetic | Compiler-pin/DWARF fake fixture; compiler-layout/source probe owner |
| `crates/auctioneer-provider/tests/schema_build/mod.rs` | 467,518 | Live | Provider compiler/source/current-build/handoff controls; Tests metadata-development/compiler/source producers |
| `crates/auctioneer-provider/tests/schema_build/native_dwarf.rs` | 259 | Synthetic | Compiler-pin/DWARF fake fixture; compiler-layout/source probe owner |
| `crates/auctioneer-provider/tests/schema_build/regex_dependencies.rs` | 552–554,586–587,591,630,643,692,699,706,1243–1244,1276–1277,1293,1300,1328 | Synthetic | Fake registry extraction fixtures; provider metadata/compiler controls (live helper method classified above) |
| `crates/auctioneer-provider/tests/schema_build/schema_regex_vendor/mod.rs` | 555 | Synthetic | Independent fake metadata in `metadata`; provider compiler/source controls; unchanged regex owner is the premise |
| `crates/auctioneer-provider/tests/schema_build_cases/mod.rs` | 250 | Synthetic | Current-positive independent compiler metadata fixture; `verify_compiler_metadata` compiler controls |
| `crates/auctioneer-provider/tests/schema_build_cases/mod.rs` | 29,312,322,366,369,428,437,461–462 | Live | Provider compiler/source/current-build/handoff controls; Tests metadata-development/compiler/source producers |
| `crates/auctioneer-provider/tests/schema_compiler_controls.rs` | 408 | Live | Provider compiler/source/current-build/handoff controls; Tests metadata-development/compiler/source producers |
| `crates/auctioneer-provider/tests/schema_heap_layout/mod.rs` | 73 | Citation | Runtime funding or provider layout/construction model; Tests secure/development/compiler/source owners |
| `crates/auctioneer-provider/tests/schema_matchers/mod.rs` | 680 | Live | Provider compiler/source/current-build/handoff controls; Tests metadata-development/compiler/source producers |
| `crates/auctioneer-provider/tests/schema_nfa_heap/mod.rs` | 2 | Citation | Runtime funding or provider layout/construction model; Tests secure/development/compiler/source owners |
| `crates/auctioneer-provider/tests/schema_nfa_heap/target.rs` | 3,281,297,321 | Citation | Runtime funding or provider layout/construction model; Tests secure/development/compiler/source owners |
| `crates/auctioneer-provider/tests/schema_onepass_bounds/mod.rs` | 98 | Citation | Runtime funding or provider layout/construction model; Tests secure/development/compiler/source owners |
| `crates/auctioneer-provider/tests/schema_onepass_construction/mod.rs` | 5 | Citation | Runtime funding or provider layout/construction model; Tests secure/development/compiler/source owners |
| `crates/auctioneer-provider/tests/schema_pool_heap/mod.rs` | 74 | Citation | Runtime funding or provider layout/construction model; Tests secure/development/compiler/source owners |
| `crates/auctioneer-provider/tests/schema_residency/descriptor.rs` | 1158 | Live | Provider compiler/source/current-build/handoff controls; Tests metadata-development/compiler/source producers |
| `crates/auctioneer-provider/tests/schema_residency/program_construction.rs` | 1339,1364,1406,1471,1637,1722,1741,1809,1835,1868,1892,1923 | Live | Current accepted certificate fixture and refusal controls; provider program construction/source owners |
| `crates/auctioneer-provider/tests/schema_residency/program_construction.rs` | 359 | Live | Provider compiler/source/current-build/handoff controls; Tests metadata-development/compiler/source producers |
| `crates/auctioneer-provider/tests/schema_source_conformance.rs` | 2975 | Live | Provider compiler/source/current-build/handoff controls; Tests metadata-development/compiler/source producers |
| `crates/auctioneer-provider/tests/schema_validation/handoff/source/mod.rs` | 1532,1537,1542 | Live | Provider compiler/source/current-build/handoff controls; Tests metadata-development/compiler/source producers |
| `crates/auctioneer-provider/tests/schema_validation/operations/premises/mod.rs` | 1084,1102,1108,1115,1195,1201,3777–3778 | Live | Provider compiler/source/current-build/handoff controls; Tests metadata-development/compiler/source producers |
| `crates/auctioneer-provider/tests/schema_validation/operations/premises/mod.rs` | 3173,3179,3185,3245,3251,3552 | Synthetic | Independent fake/unqualified premise fixtures; provider metadata-development/source owners |
| `crates/auctioneer-provider/tests/schema_validation/report/mod.rs` | 12023–12024 | Live | Provider compiler/source/current-build/handoff controls; Tests metadata-development/compiler/source producers |
| `crates/auctioneer-provider/tests/schema_vendor/mod.rs` | 12,14,18,22,26,332–334,373,377,381,481–483,590 | Live | Provider compiler/source/current-build/handoff controls; Tests metadata-development/compiler/source producers |
| `crates/auctioneer-runtime/src/auction_budget.rs` | 135 | Citation | Runtime funding or provider layout/construction model; Tests secure/development/compiler/source owners |
| `crates/auctioneer-runtime/src/bidder_credentials.rs` | 616 | Citation | Runtime funding or provider layout/construction model; Tests secure/development/compiler/source owners |
| `crates/auctioneer-runtime/src/bounded_json.rs` | 231 | Citation | Runtime funding or provider layout/construction model; Tests secure/development/compiler/source owners |
| `crates/auctioneer-runtime/src/budget.rs` | 1186 | Citation | Runtime funding or provider layout/construction model; Tests secure/development/compiler/source owners |
| `docs/bidders/schema-qualification.md` | 42 | Citation | Current documentation/source owner; docs review |
| `docs/bidders/schema-qualification.md` | 202,293,879,946,1000,1136,1195,1317,1364,1447,1652,1727,1799,1847,2215,2279,2296,2401,3063,3135,3233,3301,3343 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/plans/2026-10-07-diagnostics-and-qualification.md` | 13,21,636 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/plans/2026-10-16-archive-verification-guards.md` | 17,53 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/plans/2026-10-16-bidder-catalog.md` | 48,1279,1550 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/plans/2026-10-16-cli-tool-consolidation.md` | 73 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/plans/2026-10-17-resource-envelope.md` | 27 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/plans/2026-10-22-explicit-schema-search-cache.md` | 400,769,860,935,970,1018,1075,1108,1184,1433 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/plans/2026-10-23-bidder-owned-assets.md` | 167,318 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/plans/2026-10-23-kargo-protocol-candidate.md` | 118 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/plans/2026-10-23-priority-bidder-parallel-execution.md` | 622 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/plans/2026-10-23-triplelift-protocol-candidate.md` | 194 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/plans/2026-10-25-bidder-test-isolation.md` | 106 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/plans/2026-10-25-workspace-test-bidder-isolation.md` | 143,251,350,473,541 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/plans/2026-10-26-priority-bidder-services.md` | 275,324 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/plans/2026-10-27-openrtb-field-metadata-derive.md` | 9,205 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/plans/2026-10-27-schema-matcher-comparison.md` | 11,133 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/plans/2026-10-27-standard-test-modules.md` | 11 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/plans/2026-10-28-bidder-evidence-run-scope.md` | 135 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/plans/2026-10-28-native-cli-control-sharing.md` | 16 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/plans/2026-10-28-regex-resource-layout-api.md` | 16,232 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/plans/2026-10-30-bidder-catalog-review-followups.md` | 15 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/plans/2026-10-30-edgezero-outbound-adoption.md` | 22,209 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/plans/2026-11-06-typed-in-process-host-bridge.md` | 196,220 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/plans/2026-11-23-schema-validation-resources.md` | 157,161,492,627 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/plans/2026-12-12-edgezero-v1-alignment.md` | 88,434 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/plans/2026-12-17-edgezero101-dependency-upgrade.md` | 165,168,171,204,225,276,463,492 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/sdd/2026-10-11-gdpr-scrub-classification.md` | 46 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/specs/2026-10-05-diagnostics-and-qualification-design.md` | 18 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/specs/2026-10-09-gdpr-scrub-classification-design.md` | 429 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/specs/2026-10-17-resource-envelope-design.md` | 40 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/specs/2026-10-28-regex-resource-layout-api-design.md` | 24,44 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/specs/2026-11-11-rust-dependency-upgrade-design.md` | 15,74 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/specs/2026-11-22-schema-validation-resources-design.md` | 39,179,194,229,231,233,306,308,318,320,330–331,337,361,369,373 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/specs/2026-12-12-edgezero-v1-alignment-design.md` | 45,54,68 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/superpowers/specs/2026-12-17-edgezero101-dependency-upgrade-design.md` | 49,149 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/adapter-resource-envelopes.md` | 12,17 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/ci-prerequisite-repairs-20261031.md` | 272,690 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/development.md` | 31,39 | Citation | Current documentation/source owner; docs review |
| `docs/testing/evidence/auxiliary-storage-controls-20261018.md` | 50 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/bidder-catalog-review-followups-20261030.md` | 3 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/call-correlation-controls-20261023.md` | 3 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/catalog-baseline-continuity-20261021.md` | 106 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/catalog-comparison-controls-20261021.md` | 113 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/catalog-cost-aggregation-20261020.md` | 68 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/controlled-native-bidders-20261030.md` | 22 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/diagnostics-qualification-verification-20261015.md` | 9,386,400,410,423,487,581,619,711 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/edgezero-pr275-update-20261030.md` | 14 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/edgezero-pr275-update-20261102.md` | 15 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/edgezero-v1-alignment-20261213.md` | 22,26,40,333 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/edgezero-v1-implementation-20261214.md` | 16–17,20,647 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/factory-binding-controls-20261019.md` | 80 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/local-development-test-ownership-20261030.md` | 24 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/metadata-binding-controls-20261019.md` | 94 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/metadata-storage-census-20261020.md` | 81 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/nonfatal-construction-diagnostics-20261023.md` | 65 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/operator-configuration-baseline-20261102.md` | 15 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/operator-configuration-foundations-20261103.md` | 91 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/operator-policy-validation-20261103.md` | 534,615–616 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/provider-policy-layout-20261219.md` | 17 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/registry-join-controls-20261019.md` | 64,106 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/request-extension-provenance-20261023.md` | 5 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/resource-command-controls-20261018.md` | 96 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/resource-envelope-audit-20261018.md` | 6 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/resource-owner-parity-controls-20261021.md` | 119 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/resource-policy-foundations-20261017.md` | 4 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/rust-dependency-inventory-20261121.tsv` | 3,61,97,117,123,134,140,154,160,188,193,200–204,220–221,229,237,249,251,265,268,277,288–289,291,313,315–317,341,347,390,398,435,469 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/rust-dependency-inventory-20261217.md` | 42–43,62–63,140,344–348,432,457,459–461 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/rust-dependency-upgrade-20261121.md` | 47,71,102,110 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/schema-residency-initialization-20261121.md` | 29,69,190 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/evidence/schema-validation-resources-20261123.md` | 592,1262,1265 | Frozen | Historical design/evidence reader; no live CI identity replacement |
| `docs/testing/provider-handlers.md` | 43–45 | Citation | Current documentation/source owner; docs review |
| `docs/testing/resource-proof-ownership.md` | 9,81,92–93,110 | Citation | Current documentation/source owner; docs review |


### Extended-search hits and exclusions

These are the relevant additional hits from the broad search, beyond the five-pattern line table. Exact lines remain tied to the same immutable base. Compiler/regex identities that remain selected are listed to prevent a global sweep, even where their dependency version is unchanged.

| Base path (under `crates/` unless prefixed `docs/`) | Additional lines | Class and concrete caller / CI owner |
| --- | --- | --- |
| `auctioneer-core/tests/codec_pins.rs` | 32,37–42,44–46,171,211,241 | **Live** SDK tag/decoder-parser tuple and negative source populations; `codec_pins_match_lockfile` and `edgezero_source_issue` tests in core secure/default/insecure. Rebuild each negative from new independently accepted identity with one changed component. Package-version fixture values at 118/123 are synthetic package identity/unrelated data, not SDK release pins. |
| `auctioneer-cli/src/bidders/resources/mod.rs` | 902,1173,1293,1341–1342,1347–1352,1439–1442 | **Live** current selector and accepted/malformed identity controls; `resolved_sdk_revision` callers and CLI resource tests. Do not leave a multi-component legacy negative after migrating current positives. Generic fixture package versions at 1176/1178/1180/1405 are **Synthetic**, independent population data. |
| `auctioneer-cli/src/bidders/resources/review.rs` | 912,925,929,932,938,957,974,987 | **Synthetic** `baseline_sdk_pairs_remain_bound_to_both_frozen_blobs`, deliberately authored revision/selector/compiler tuple. Keep its legacy accepted baseline distinct from the current-lock assertions at 859/863. |
| `auctioneer-cli/src/qualification/harness/native/system.rs` | 943,1260,1262–1263,1289,1322–1323,1420,2117 | **Synthetic** metadata/package-version/overflow/duplicate parser controls and disposable sample manifest; CLI qualification lane. These numbers do not select SDK/dependencies. |
| `auctioneer-cli/tests/resource_boot_parity/child_build.rs` | 663,697 | **Synthetic** fake source/package IDs for provenance mismatch, `duplicate_owner_with_a_different_source_refuses` controls; existing isolated CLI resource-boot-parity owner. Workspace package version remains unrelated to dependency upgrade. |
| `auctioneer-provider/tests/schema_build/compiler_layout.rs` | 1016 | **Live**, retained engine identity in verified layout-source check; actual compiler-layout ABI/source probes. Fake compiler-release inputs at 2010–2074 stay separate. |
| `auctioneer-provider/tests/schema_build/{layout_api.rs,mod.rs}` | layout_api 72,112; mod 474 | **Live**, retained regex identity through actual metadata/layout APIs and patch closure; compiler/source owners. |
| `auctioneer-provider/tests/schema_build/regex_dependencies.rs` | 14,16,118 | **Live** syntax version/checksum and helper runtime entry; `ResolvedRegexDependencies` source projection, provider compiler/source owners. Helpers' names/edges at 118–146 are covered above. |
| Same `regex_dependencies.rs` | 484,486,488,497,499,555–558,588–590,592,713,720,727,734,1240,1245–1247,1274–1275,1278,1307,1314,1321,1335,1360–1361,1365,1421,1434–1435,1492,1507,1515–1516,1541,1563,1579,1597,1626,1692–1693,1750,1759–1760,1777,1794,1805–1806,1835,1847,1858,1872,1885,1896 | **Synthetic** fake-registry constructors, independent expected fixture projections and their refusal controls. Actual graph extraction stays live; fake versions/hashes are not observed upgraded-lock facts. Test bodies must continue exposing each failure branch; provider metadata/compiler controls own execution. |
| `auctioneer-provider/tests/schema_build/schema_regex_vendor/mod.rs` | 14,140,327 | **Live**, authentic retained archive prefix and actual metadata identity; verifier/compiler-source owner. |
| Same `schema_regex_vendor/mod.rs` | 556–557,572,631–632 | **Synthetic**, fake metadata/package IDs and sole-component refusal controls; source verifier tests. Line 555 is likewise fake metadata, as classified in the first table. |
| `auctioneer-provider/tests/schema_build_cases/mod.rs` | 219,522,541 | **Synthetic**, independent regex patch/metadata refusal inputs; compiler controls. Old compiler metadata at 250 is a current-positive synthetic fixture constrained by `verify_compiler_metadata`, not an archive capture. Other old archive/replay paths in this file remain live. |
| `auctioneer-provider/tests/schema_cache_controls.rs` | 164 | **Live**, `engine_features` actual metadata gate; source/compiler controls. |
| Same `schema_cache_controls.rs` | 192,211 | **Synthetic**, independently authored feature/identity negatives; retain before-state/refusals. |
| `auctioneer-provider/tests/schema_hybrid_prefix/mod.rs` | 241 | **Live**, root syntax requirement check in hybrid prefix controls; provider development/compiler/source owners. |
| `auctioneer-provider/tests/schema_matchers/mod.rs` | 648,799 | **Live**, actual and reported retained regex identity; matcher producer/tests in development/evidence lanes. |
| `auctioneer-provider/tests/{schema_metadata_heap/mod.rs,schema_nfa_heap/mod.rs,schema_residency/literal_construction.rs}` | metadata_heap 51; nfa_heap 422; literal_construction 2 | **Citation**, regex property/state/default-construction premises; provider layout/construction/source owners. New Rust applicability still requires review. |
| `auctioneer-provider/tests/schema_residency/program_construction.rs` | 1110 | **Live**, canonical source lookup feeding current construction inputs; provider source producers. The accepted release fixtures listed earlier remain current-positive controls. |
| `auctioneer-provider/tests/schema_source_conformance.rs` | 2977;3689 | **Live** engine identity in `native_layout_identity`; **Citation** observation-only public-layout source comment at 3689. Actual source/ABI and metadata-development CI owners remain distinct. |
| `auctioneer-provider/tests/schema_syntax_construction/mod.rs` | 180,183 | **Live**, canonical syntax-source refusal; construction/source owner. |
| `auctioneer-provider/tests/schema_validation/handoff/source/mod.rs` | 1128,1167,1178,1193,1213,1215,1527–1528,1533,1538,1543,1547–1548,1552–1553,1557–1558,1562–1563,1566,1594,1601 | **Live**, actual source dispatch plus independent literal registry oracle and lock join. Counts/hashes/feature sets must not become derived from the upgraded lock; metadata-development and source producer owners. |
| `auctioneer-provider/tests/schema_validation/operations/premises/mod.rs` | 1103,1109,1116,1121–1122,1127–1128,1133–1134,1139–1140,1196,1202,1207–1208,1213–1214,1219–1220,1861,1884 | **Live**, exact archive/features/lock and helper-edge validation; `check_current_build`/N1 source handoff, metadata-development/source owners. |
| Same `operations/premises/mod.rs` | 3174,3180,3186,3191–3192,3197–3198,3203–3204,3209–3210,3246,3252,3257–3258,3263–3264,3269–3270,3547,3557,3562,3567,3572 | **Synthetic**, independent packet/reference fixtures and unqualified dependency examples; identity/feature mutation controls in metadata-development. They remain distinct from validators above. |
| `auctioneer-provider/tests/schema_validation/report/mod.rs` | 10309,11854 | **Live**, helper-runtime projection in current report and recapture path; source producer/consumer and metadata-development owners. RegistryBinding refusal precedes helper premise validation. |
| `auctioneer-runtime/src/bidder_credentials.rs` | 615 | **Citation**, serde_core source premise adjacent to std/JSON audit; runtime credential-allocation controls. This older citation is audited as a premise rather than swept as a version literal. |
| `auctioneer-runtime/src/debug_budget.rs` | 37,43 | **Citation**, retained mime grammar/allocation premise; runtime inline debug-budget tests/workspace owners. Mime candidate unchanged; no new dependency migration implied. |
| `docs/testing/development.md` | 29,42 (tag-only selectors) | **Citation/current procedure**, SDK locator and its independent source match; documentation/source owner. |

The remaining extended-search hits are excluded for concrete reasons: baseline version strings embedded in GVL vendor privacy-policy URLs, OpenRTB specification/catalogue versions, Unicode source versions, bidder protocol `displaymanagerver`/payload data and IP/URL validation samples do not identify Cargo packages. Those external/fixture bytes retain their source owners. `qualification/harness/native/system.rs`, resource-boot IDs and compiler guest-tool sample pins are synthetic parser inputs, not actual tool selections. Historical specs/plans/evidence and immutable reference/schema/resource capture directories stay **Frozen** even when the broad search adds decoder/regex versions or checksums. Current source comments not naming an upgraded dependency remain retained citations, not automatic edit targets. The exact source paths and receipts allow reviewing every excluded match without copying external payloads into a migration table.



### Root inputs and mixed vendor replay/provenance

The initial search scope was extended at the same immutable base to central input files, root operator documentation and [the vendor replay contract](../../../vendor/README.md). Private `root-identity-hits.txt` contains 1,166 bounded matches; `root-source-hash-hits.txt` adds the eight explicit provenance/replay hash or revision lines. No source-owned archive, expanded source, nested lock or patch content was modified or recaptured.

| Immutable-base owner / exact line population | Classification, caller and existing CI owner |
| --- | --- |
| `vendor/README.md:5,14–15` | **Citation/current provenance binding:** active compiler version, authentic archive checksum and source revision. `schema_vendor::verify`/compiler replay gates independently enforce the archive and expanded members in Tests compiler-conformance, metadata-development, source probes and application-artifact owners. The current document pointer changes only with the reviewed compiler packet; old authentic archive bytes stay frozen. |
| `vendor/README.md:29,53,66` | **Citation/current behavioral premise:** active type-check/memo/constructor compatibility explanations. The earlier 0.61.2 release at 66 is historical context for a still-required constructor refusal contract, not a compiler version to sweep. Owner-local compiler rejection/initialization/cache controls and compiler-conformance CI own applicability. |
| `vendor/README.md:95–97,100–102,119–124` | **Live replay procedure/current hash contract:** active three patch names, replay hashes and ordered `git apply` commands. Maintainer replay is the procedural caller; `schema_vendor::verify`, `schema_build_cases` replay and compiler/source CI are independent executable owners. Update only after authentic new-source/rebased-patch review, preserving replay order and independent expectations. These documentation commands were not executed by this correction. |
| `vendor/README.md:104–106` | **Frozen provenance:** old archives/unversioned and versioned patches, plus unchanged published snapshot provenance. Historical archive/snapshot readers retain their original identities; compiler replay/source CI enforces current versus historical payload separation. Do not recapture snapshots or relabel an old archive as the new compiler. |
| `vendor/README.md:137,140–143,155,160` | **Citation/current retained regex contract:** archive/version/source/patch hashes and semantic source premises. `schema_build::schema_regex_vendor` and metadata/layout/compiler CI own replay and selected-feature correspondence. The engine version remains the reviewed candidate; a new Rust release still requires std/layout premise review. |
| `Cargo.toml:42,46–49,55–56,63–69,73,88,107,110,113,123,125,127,131–132,140,145,154,157,160,168,170,178` | **Live central requirements/feature/source inputs:** workspace dependency inheritance feeds owning crates and every Cargo CI root. Actual reviewed requirement/source deltas migrate with their tests; unchanged admitted requirements and independently governed exact compiler/regex constraints are not blanket replacement targets. Line 33 is the unchanged workspace package identity, not a dependency candidate. |
| `Cargo.lock` all 1,109 bounded matching version/source/checksum lines | **Live selected-input population:** every matched package field retains its exact base line in `root-identity-hits.txt`. Cargo/metadata consumers, codec/source checks and all locked CI roots own the actual selection. Future resolver output is evidence to compare with independent registry/source expectations, never the replacement oracle. This class includes unchanged entries and does not claim all matched entries need upgrades. |
| `.tool-versions:3,7` | **Live central tool inputs:** Rust and matching worker-build selection. Existing setup, Format/Clippy, cross-target and Cloudflare packaging jobs read this file; tool/setup changes remain within the reviewed Rust/Worker compatibility scope. Other provider tools stay unchanged absent a concrete need. |
| `README.md:77–88,278–283` | **Citation/current operator procedure:** central tool setup and documented root Fastly local validate/push/restart path. CLI config/help owners plus Tests CLI and Fastly runtime/packaging jobs are distinct; the local manifest-containment incompatibility is already blocked above. Procedures must migrate with proven supported behavior. |
| `README.md:369` | **Frozen external attribution:** go-gpp fixture reference version, explicitly not a Go runtime dependency. Privacy reference fixture/provenance readers retain it; no Cargo upgrade applies. |
| `edgezero.toml:8` | **Live app metadata, unchanged/nondependency identity:** application version 0.1.0 is not an SDK release pin. Manifest loader and CLI config/artifact owners retain it. Adapter paths and hosted-selection behavior remain separately classified above. |

The root tree has no tracked `.cargo` configuration or Rust toolchain override file. The active central manifest/lock/tool declarations and current root README/vendor procedures therefore supplement, rather than replace, the original crate/script/document census. Historical payloads under vendor directories retain their original version/checksum/source identities.


## Acquisition and checkpoint receipts

Registry queries completed from `2026-12-20T08:19:51.318854+00:00` through `2026-12-20T08:24:18.765154+00:00`: all 455 names returned valid version populations. 8 names have later stable publications, listed separately in the TSV. Current-base yanked selections observed: pin-project-lite 0.2.18, serde 1.0.229, serde_core 1.0.229, serde_derive 1.0.229. This is a fresh base observation, not final candidate/publication verification.

The private query script saves raw bodies before classification, excludes prereleases/yanked releases and hashes each response. `registry-input-names.json`, `registry-candidates.json`, `query-registry.py`, `old-pin-hits.txt`, `all-identity-hits.txt`, `identity-search-patterns.txt` and SDK diffs retain reproducibility inputs. The broad raw grep is discovery only; the table above classifies actual reviewed identity hits and the extended source/checksum/feature owners, without turning unrelated numeric matches into edits.

Executed through the Creator ownership wrapper: Task 1 no-clobber initializer; standalone official-tag block; both exact-endpoint fetch/diff blocks; immutable-base identity search and extended checksum/version census; public registry query/cache/classification. All completed with exit 0. An initial default-sandbox setup attempt refused private Git writes before creating the baseline; the authorized ownership-wrapped retry succeeded. No remote writes occurred.

Checkpoint validation completed through the ownership wrapper: `python3 <private-upgrade-run>/validate-task1.py` exited 0 (12 links, 9 table blocks, all 455 original hits classified exactly once, 455 registry rows/raw hashes, unchanged base/dependency inputs/frozen inventory, no candidate TSV build consumer); `git diff --cached --check` exited 0; `git --git-dir <private-audit-repository> rev-list --objects --missing=error <old-endpoint> <new-endpoint>` exited 0 for both complete object closures. Raw receipt: private `upgrade-run/task1-validation.txt`. An earlier no-index whitespace invocation returned its new-file difference status without whitespace diagnostics; the staged check above is the successful whitespace receipt. Cargo/build/product/provider suites are not applicable to this documentation/data-only diff and were not run. Parent hosted results are parent evidence only. Future compatibility, premise decisions, actual resolved graph, target execution/resource fit and current-head hosted acceptance remain unverified.


### Task 1 correction receipts

The source-only correction closes the omitted static-constraint and root/vendor census scopes. `python3 <private-upgrade-run>/validate-task1-correction.py` exited 0: 13 links, 12 table blocks, all original 455 identity hits still classified exactly once, 455 candidate/raw-response hashes unchanged, 99 authenticated archives and their normalized/original manifests, 113 owning-edge records matched to source, nine additional compiler/base cutoff exclusions, 1,166 bounded root hits and all 28 mixed vendor identity/hash hits classified. Caret, pre-1.0 minor and exact-range adjacent controls were checked before recomputing candidate admissibility. `git diff --check` exited 0. Private receipt: `upgrade-run/task1-correction-validation.txt`; source acquisition script: `static-constraint-archives.py`; base-only discovery receipt: `base-only-old-major-census.json`.

The initial implementation-base record, central dependency/tool inputs, vendor/root procedure bytes, frozen inventory and discovery TSV are unchanged. Only this audit document changes. No Cargo resolution, product/provider execution, live premise migration or newly accepted retained-version exception is claimed.


## Task 3 compiler staging checkpoint (2026-12-20)

The [proposed compiler premise packet](edgezero101-compiler-premise-packet.md) records independent archive authentication, complete inventory/provenance, ordered three-patch source rebase, the separate unapplied reader/regression diffs and changed memo/call/layout applicability. Source/artifact/replay/syntax validation passed; target-source assertions, Cargo/compiler/provider suites and qualification were not run. All 17 reviewed uncommitted Task 2 input files and live compiler/regex identities remain unchanged. Compiler adoption requires independent review and a **new explicit maintainer decision**; the Rust/std packet does not grant it. The new unevaluated-reference memo ownership proposal is not pre-applied, and the existing acceptance/cost/refusal gates are preserved.

## Fastly custom frontend source checkpoint (2026-12-22)

The approved compatibility amendment now implements the adapter-owned canonical
manifest and supported Other frontend helper. The [Fastly checkpoint](edgezero101-fastly-custom-frontend.md)
binds selected-source behavior, compiler-query evidence, actual Cargo artifact
selection, real disposable local SDK controls and unchanged managed receipt-WASM
ownership. This supersedes the earlier local-manifest blocker for this scoped
implementation; historical audit dispositions above retain their original context.
Rust frontend preflights and optional annotation inventory are explicitly replaced,
not claimed equivalent. Manual operator/file-backed secret migration is documented.
Actual relocated vendor packaging, guest execution and final-head hosted acceptance
remain separate pending CI obligations. No dependency/tool pins or frozen captures
changed in this phase.


## GNU native layout source addendum (2026-12-22)

The [GNU compiler witness](edgezero101-native-layout-20261222-gnu.md) binds the
clean `9a24af053dd363acfb1fdd0218d7f2cdc84fa3d5` source/tree, locked public
dependencies, official image/components/rust-src and authenticated reader to
one default non-test core-library compile. Independent specification-fact then
fresh quality-fact review passed on the same frozen packet. All complete GNU
owner copies and numeric Box/Option/operator chains agree; the 14,288-byte
auction_inner future and each adjacent leaf were read independently, with
256/32 source constants kept separate from DWARF facts.

Only the later two existing GNU test oracle branches and current citations
adopt those leaves. The capture did not execute that later test/support graph;
its actual GNU CI execution and final-head qualification remain pending.
Earlier Mac/provider-policy captures and all prior source-audit observations
above retain their original scope and bytes. No production layout/formula,
dependency/tool, workload, limit, margin or serving/guest/physical proof changed.

## 2026-12-22 remaining Cargo artifact readers

A further current-source audit found two remaining live CLI readers of Cargo's
pre-1.100 output layout: native evidence executables and managed provider
config-data libraries. The native reader and retained receipt fixtures now bind
the selected package, explicit target, debug profile and matching unit/filename
hash under `build/<package>/<hash>/out`. Config-data metadata and host libraries
use the corresponding isolated release output; guest libraries may be isolated
or promoted to the release root. Existing source, feature and profile proofs
remain required.

The retained genuine `fastly-custom-frontend/actual-cargo-3.stdout` (SHA-256
`1332734cea592ae8639c021d00808b8f231abdd5f3cb52884d340a4961c48eee`)
records isolated host and WASIp1 config-data pairs. Its empty guest features
supply layout evidence, not the managed override-feature proof. Current retained
Fastly files separately establish that ordinary binary output is
`build/auctioneer-adapter-fastly/<16-hex-unit>/out/auctioneer_adapter_fastly.wasm`,
without a filename hash. Both the promoted file and this output currently have
one link and equal bytes; this is not evidence of a live two-link failure.
The existing two-link transfer branch now checks that exact alias shape through
at most 10,000 package-unit entries, retaining ownership, identity, link-count,
digest, symlink and transfer guards. Inline controls cover that branch using
disposable hard links.

The search found no additional live legacy path reader in the CLI. The
conformance executable reader already uses the isolated layout. This correction
changes CLI consumers and their live fixtures only; core production, dependency,
tool and frozen source/fact records are unchanged.


## 2026-12-22 Rust Fastly packaging supersession

The [approved Rust contract](../../superpowers/specs/2026-12-22-rust-fastly-packaging-design.md)
supersedes earlier Python helper/prerequisite instructions. Reviewed helper commit
`94f9160c0c0af332bfe0ffeb8d8d1f63118ffe1a` supplies unchanged
[main.rs](../../../crates/auctioneer-cli/src/bin/auctioneer-fastly-build/main.rs),
[artifact/mod.rs](../../../crates/auctioneer-cli/src/bin/auctioneer-fastly-build/artifact/mod.rs),
[build/mod.rs](../../../crates/auctioneer-cli/src/bin/auctioneer-fastly-build/build/mod.rs),
[install/mod.rs](../../../crates/auctioneer-cli/src/bin/auctioneer-fastly-build/install/mod.rs)
and the [CLI manifest](../../../crates/auctioneer-cli/Cargo.toml); the lockfile is unchanged.

The [adapter manifest](../../../crates/auctioneer-adapter-fastly/fastly.toml)
now selects the explicit native bootstrap; CI tests it without application
features. Vendor packaging, Viceroy, canonical members, upload and size/time
budgets are unchanged. Source fixtures bind the CLI manifest and every module,
retaining independent mutation/removal/restoration, index-replacement/symlink
refusals and legacy-root absence. Operator controls require the fictional custom
script before provisioning and preserve inline/file-backed secrets afterward.
The removed Python source remains in the Git parent; private
`upgrade-run/rust-fastly-helper/task2/coverage-map.json` retains its ten
methods/subcases mapped to 21 Rust tests. Current instructions use Rust packaging.
See [scoped results](edgezero101-upgrade-verification.md#2026-12-22-rust-fastly-packaging-integration).

## 2026-12-22 CI archive-verification completion

The remaining inline Python in measure-package.sh is replaced by the existing
private helper's verify-package mode. Its fastly-package-check feature enables
only the existing optional tar and flate2 dependencies. No dependency declaration,
lockfile byte, operator default or application feature changes. The shell
measurement/output/summary prefix and all size, time, upload, guest and vendor
gates remain unchanged.

The ordinary [package module](../../../crates/auctioneer-cli/src/bin/auctioneer-fastly-build/package/mod.rs)
streams both canonical files through fixed buffers without extracting members.
It checks raw names, normalized directory duplicates, regular-file types, bytes,
WASM magic/version and the complete gzip/TAR footer. Supported representations
are ordinary/NUL and contiguous regular files with optional bare or slash-suffixed
canonical directories. GNU/PAX extensions, sparse records, links, special types
and lexical aliases refuse explicitly; this is narrower than Python's general
TAR support. The retained genuine vendor archive uses the supported representation
and passes the rebuilt checker from a disposable fixture CWD. That functional
compatibility check is not a new vendor build or guest execution.

Both preparation input loops and all three native source-fixture/watch loops
include the new module. Existing independent mutation, removal, restoration,
index-replacement, symlink and legacy-root controls remain. Historical source
and evidence paragraphs above retain their original scope and bytes.

### Prefix-format correction

The checker requires every raw prefix byte to be zero whenever the locked TAR
parser does not recognize exact USTAR magic/version. Recognized USTAR prefixes
remain validated as part of the canonical path. Independent controls retain both
required payloads while changing each selected header's format/version and prefix;
valid USTAR split names and empty-prefix legacy/GNU headers remain accepted. The
rebuilt checker still accepts the complete retained genuine vendor archive.

## 2026-12-23 release target supersession

The [target amendment](../../superpowers/specs/2026-12-23-edgezero110-target-amendment.md)
selects official [EdgeZero v1.1.0](https://github.com/IABTechLab/edgezero/releases/tag/v1.1.0)
at `bdda74c12e2a17390cf5104536a5643d769d6bf9`. Earlier records retain their
original SDK endpoints and execution scopes.

All six workspace declarations preserve their feature policy and select the new
tag. Locked metadata resolves all ten SDK package entries to that official source.
The lock retains 441 packages and all 413 registry blocks byte-for-byte, including
versions, checksums and dependency edges. Non-source SDK lock changes remove only
Spin's unused serde_json/thiserror edges and core's unused http-body edge. Seven
unrelated Windows edge choices from the selective resolver were restored to the
original blocks, accepted by locked metadata and focused compilation. The dated
registry cutoff is unchanged.

Current acquisition, resource-profile and qualification identities move together.
Historical readers retain exactly bound v1.0.1, v1.0.0 and supported immutable
revision inputs, with independent current-mode and crossed frozen-blob refusals.
Auctioneer implements none of the changed custom CLI Adapter methods, and its
public run_* wrappers retain their signatures and default-based argument behavior.

The root and required-secret control explicitly retain empty validation-diagnostic
metadata. Typed validation exposes no unregistered field path. The direct SDK
extractor control accepts valid configuration, rejects semantic errors with a
generic 503 without paths or chosen values, and preserves Auctioneer's malformed
500. Three adjacent expected diagnostic strings follow that contract, retaining
all deserialization, status, privacy/no-bid, allocation and cleanup assertions.
No event, timing, delivery-compression or outbound destination opt-in is enabled.

The [verification addendum](edgezero101-upgrade-verification.md#2026-12-23-edgezero-release-target-verification)
distinguishes execution from this source audit. Historical captures, layouts and
refreshes retain their original identities; none establishes new-source layout,
provider execution or complete qualification.
