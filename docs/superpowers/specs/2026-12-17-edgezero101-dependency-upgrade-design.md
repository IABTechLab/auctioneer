# EdgeZero 1.0.1 and Rust dependency upgrade

Date: 2026-12-17.

Issue: [#284](https://github.com/IABTechLab/auctioneer/issues/284), under
[maintenance epic #12](https://github.com/IABTechLab/auctioneer/issues/12).

Status: The maintainer approved the complete Rust/Cargo upgrade design and
Task creation, then explicitly selected Rust 1.100.1. This written specification
is proposed for review. It grants no implementation, merge or deployment
approval. Specification/plan and implementation use separate PRs. On
2026-12-18 the user approved the revisions made after `eb30b4b` in response to
review: the maintenance `reqwest` backend and features, the registry cutoff
hold and the scheduled-workflow owners. The user also decided to use the
latest rustls release instead of the SDK's unused 0.23.48 pin, and to remove
`chrono`. On 2026-12-19 the user approved using `Refs #284` instead of
Creator's usual implementation-PR closing keyword, keeping the issue open
through the required post-merge checks and closing it manually only after
they meet acceptance. No implementation or merge approval is implied.

## Outcome and scope

Upgrade to official EdgeZero 1.0.1 and Rust 1.100.1, update project-owned Rust
dependency requirements across major versions where necessary, refresh the
complete dependency graph and implement the required compatibility migrations.
Include normal, build, dev and target-specific dependencies and the reviewed
vendored compiler/regex patches. Keep requirements that already admit the
selected release unless a new minimum is needed; the lockfile records the
selected version.

The maintainer selected Rust/Cargo packages rather than a general toolchain,
provider-CLI or GitHub Actions refresh. Rust 1.100.1 is the explicit exception.
Other tool changes require a concrete compatibility need, centralized ownership
and affected verification. Existing Actions versions and unrelated deployment
automation retain their owners.

Preserve shared portable logic, one validated operator configuration, routes,
OpenRTB semantics, privacy/authorization, cookie/MAC integrity, HTTPS/SSRF/TLS
enforcement, absolute deadlines, bounded parsing/decoding and completion/drop
ownership. This upgrade adds no service, database, module framework or operator
configuration system. Workloads, resource ceilings, artifact budgets and
qualification gates remain unchanged.

## Frozen inputs and dated inventory

| Input | Identity |
| --- | --- |
| Planning base | `104b30a1cc0a03a6677a5f8c873e4b6dafd5ba0b` |
| Existing SDK | official `v1.0.0`, commit `cfcbfd2f41934176bef8f1c48b5a91a927a42e28` |
| Requested SDK | official `v1.0.1`, commit `05dabecf17dcaddb4a2afb1471faf8811b7adbaa` |
| Requested Rust | `1.100.1`, owned by `.tool-versions` |
| Candidate registry cutoff | 2026-12-17; exact completion time in the inventory |

The [complete baseline inventory](../../testing/evidence/rust-dependency-inventory-20261217.md)
records 73 project-owned registry declarations, 471 locked package entries,
414 baseline registry lookups and five additional SDK-pin lookups. It identifies
29 declaration candidates and 183 registry package entries with newer stable
releases. These are discovery counts, not a resolver result or successful
upgrade count. All corrected lookups completed; SemVer build metadata is kept
separate from prerelease classification.

`Cargo.toml`, workspace inheritance and `Cargo.lock` remain the active sources
of truth. The dated inventory is a frozen record, not a second pin registry or
status tracker. Source-owned files and lockfiles inside retained upstream
archives remain provenance; do not sweep them with application dependency edits.

At implementation handoff, re-query availability and report any releases after
the cutoff. Do not silently move a reviewed candidate or claim a date-free
"everything is latest" result. Material target changes return to review.

Hold the resolver at the cutoff as well. A bare `cargo update` selects the
newest compatible release at execution time, and Cargo 1.100.1 offers a
publish-time limit only as an unstable option. Every registry entry that the
upgrade adds or changes in `Cargo.lock` must have been published no later than
the inventory's completion time and must not be yanked. Classify a delta
entry already carried by the latest main commit merged into HEAD separately,
matching its name/version/source/checksum against that commit's lock. Record
main's inherited post-cutoff choices and immutable main SHA in the verification
record; do not downgrade them under this upgrade's cutoff. They still require
the existing non-yanked, source/type/feature and resource gates. The check
freezes an unambiguous common main ancestor after fetching main; unmerged
main-tip entries are not inherited.

Hold an upgrade-owned later release back with `cargo update --precise` and
list it in the verification record. Adopting such a held release or moving the
cutoff is a material target change.

## SDK identity and unavoidable upstream constraints

All six direct `edgezero-*` declarations use the official repository and
`tag = "v1.0.1"`, preserving explicit feature forwarding and
`default-features = false`. Every selected transitive SDK package must resolve
to the same Git source:

```text
git+https://github.com/IABTechLab/edgezero?tag=v1.0.1#05dabecf17dcaddb4a2afb1471faf8811b7adbaa
```

SDK crate package versions remain distinct from the Git release name. Verify
the official tag independently at acquisition and final handoff; missing or
moved source blocks acceptance. Reject duplicate/mixed SDK sources, another
repository or selector, and an unexpected resolved commit. Do not use casts,
a local SDK fork or a second provider major to conceal incompatible types.

The selected SDK's [manifest](https://github.com/IABTechLab/edgezero/blob/05dabecf17dcaddb4a2afb1471faf8811b7adbaa/Cargo.toml)
contains exact pins below available stable releases:

| Dependency | SDK pin | Available at cutoff | Scope |
| --- | --- | --- | --- |
| Brotli | 9.1.5 | 9.1.6 | Audited decoder tuple and Auctioneer archive tooling |
| rustls | 0.23.48 | 0.23.49 | Not selected: SDK dev-dependency and test-harness use only |
| aws-config | 1.14.0 | 1.15.0 | Only if an approved graph selects the optional AWS store cohort |
| aws-sdk-dynamodb | 1.143.0 | 1.144.0 | Same conditional cohort |
| aws-sdk-secretsmanager | 1.132.0 | 1.133.0 | Same conditional cohort |
| aws-smithy-runtime-api | 1.22.3 | 1.23.0 | Same conditional cohort |

Preserve those exact SDK requirements where they bind. Brotli binds through
`edgezero-core`'s normal dependencies. The SDK uses its rustls pin only in
`edgezero-adapter-axum`'s `[dev-dependencies]`, which Cargo never resolves for
a dependency, and in its own test harness, which Auctioneer does not depend
on. The pin therefore does not constrain Auctioneer. As the user directed,
use the latest rustls: keep the workspace's existing `0.23` requirement, which
resolves 0.23.49, the latest stable release at the cutoff.
Optional AWS declarations do not prove reachability and do not authorize
enabling AWS services. Determine actual selected normal/build graphs
separately from lockfile membership.

The requested SDK and strict all-latest selection cannot both be claimed for
these cohorts. A compatible upgrade may be submitted with explicit retained
versions and upstream owners. Closing the complete upgrade requires either
the maintainer's explicit acceptance of the named retained-version scope or
a separately reviewed source change that resolves it; the current request
does not authorize a different SDK release. No constraint is silently waived.
Classify additional transitive major constraints from the actual refreshed
graph with their owning edges, not by adding direct dependencies solely to
force the resolver.

## Dependency selection and compatibility work

Select non-yanked stable releases at the agreed cutoff. Retain prereleases
only when an upstream contract requires them and identify that constraint.
Resolve the whole workspace and its supported feature/target lanes, then audit
the resulting lockfile rather than updating only names in the root manifest.
The baseline's yanked Serde cohort and pin-project-lite selections require
replacement or an explicit verified upstream blocker.

The initial direct changes include the following substantive migrations:

- `jsonschema` and its macro compiler: 0.62.0 to candidate 0.66.1, with all
  existing compiler patch obligations retained or independently replaced.
- Archive Brotli: 8.0.4 to the SDK-compatible 9.1.5 tuple; 9.1.6 remains the
  explicitly constrained stable candidate above.
- Maintenance `reqwest`: 0.12 to 0.13.5 with `default-features = false` and
  the features `rustls`, `blocking`, `json` and `gzip`. After the upgrade the
  CLI and the SDK's Axum outbound transport share one `reqwest` package, so
  Cargo unifies their features in every build that selects both, such as the
  default CLI build and workspace-wide builds. The SDK transport selects no TLS
  backend, and reqwest 0.13.5 picks native-tls whenever both backends are
  compiled in. Keeping native-tls in the CLI would therefore move the SDK's
  bidder transport to OpenSSL in those builds, and keeping reqwest's default
  features would add `http2`, `system-proxy` and `charset` to it. With this
  set, the shared package gains only `gzip`, which the SDK transport disables
  per client, and native-tls and OpenSSL leave the lock.

  The maintenance client therefore moves from native-tls to rustls with the
  aws-lc-rs provider and `rustls-platform-verifier`, selected explicitly in its
  builder. Root certificates still come from the operating system: macOS
  Security.framework, or on Linux the system CA bundle loaded through
  `rustls-native-certs`, which fails closed when no root loads. Certificate
  verification stays on. Redirect, timeout and bounded-read behavior are
  unchanged. HTTP/2 and the macOS/Windows system-proxy lookup are dropped;
  proxy environment variables still apply.
- Cloudflare `worker`: 0.8.5 to the SDK's exact 0.9.0, with matching JS/WASM
  dependencies and worker-build support. Preserve provider type identity.
- Artifact tooling: move the paired wasmparser/wasm-encoder declarations
  together to 0.264.0 and update object/gimli consumers where their APIs need
  adaptation. Keep actual target/layout inspection and independent controls.
- Refresh other compatible candidates, including Serde, JSON, HTTP, Tokio,
  cookie, SHA, TOML and test tooling, according to the complete inventory.
  An old transitive major is not necessarily the project-owned direct version.
- Remove `chrono`, as the user decided. RUSTSEC-2026-0543 marks it
  unmaintained (informational, with no patched release), and the SDK release
  dropped it. Its only first-party use is the GVL refresher's RFC 2822 parser
  for upstream `Date` and `Expires` headers, governing freshness for both
  the spec-3 GVL and the GCL. A malformed present Date aborts the refresh even
  when Cache-Control supplies a lifetime; this can stop the refresh before
  the GCL step, not only alter the stale-GCL/build-gate path. Parse with
  `time`'s `Rfc2822`, which the CLI already depends on with `parsing`, and
  delete the workspace and `auctioneer-cli` declarations. The plan's HTTP-date
  table is the enumerated compatibility contract, not a claim that the parsers
  have identical RFC 2822 grammars. Keep refusing a wrong local weekday,
  trailing whitespace (including tabs and whitespace after a comment),
  whitespace after the seconds colon, offsets of 24 hours or more and comments
  between date tokens. Weekdays refer to the local calendar date before UTC conversion,
  including the late-evening `-0500` pair. Preserve the table's legacy positive
  cases through owner-local compatibility handling: three-digit-year
  interpretation, pre-1900 dates, second 60 with the old Unix-second result,
  and military zones followed by a comment (`A` as well as `UT`/`Z`), plus
  years of five or more digits, including leading-zero forms. Preserve the
  old chrono-supported range using checked 400-year Gregorian mapping in the
  existing helper: validate the calendar at `2000 + Y.rem_euclid(400)` and add
  signed whole-cycle seconds to the mapped UTC i64 result. Explicitly check
  the supplied local weekday and sub-24-hour numeric offset; time's parser
  alone does not enforce them. Bind the original local date and reconstructed
  UTC instant to chrono's `MIN_YEAR = -262143` through `MAX_YEAR = 262142`,
  not only the mapped/local year. A local last-day input whose offset crosses
  into UTC year 262143 refuses; the enumerated year-0000 input that crosses
  into year -1 still accepts. Preserve four-digit year 0126 as year 126 and
  second-60 handling with numeric offsets. Keep leap-day validation and
  refuse arithmetic overflow. Do not enable `time/large-dates` or widen
  any time value, catalogue date contract or freshness overflow boundary.
  The plan enumerates comment refusals at every date/time token boundary.
  Preserve chrono's trailing-comment grammar for every accepted zone,
  including UT/military, GMT, US names and numeric offsets. Retain nesting
  at depths 31, 32, 33 and above with a single-pass iterative suffix scanner
  in the existing GVL owner, using checked depth and escaped-next-byte state,
  constant auxiliary storage and no recursion. Escapes apply only inside
  comments; outside, only '(' immediately or after space/tab is admitted.
  Validate the full suffix, then pass the normalized date/zone prefix without
  comments to time, preserving
  existing header-value ASCII admission. This keeps acceptance beyond
  time's recursive-comment limit without changing the library's parser.
  Optional seconds and admitted colon spacing remain supported; two-digit
  years pivot at 49/50 before the local-weekday check. J/j, malformed suffixes
  and trailing whitespace still refuse. Normalize only a recognized zero-offset
  UT/military zone token. Retain an
  end-to-end freshness control: an Expires-only lifetime extending to year
  12026 is still refused by the existing normal-range checked-add guard,
  even though the header parser returns its old wide epoch value.
  Characterize every row against the original parser first; the new parser must pass those independent expectations.
  No listed divergence is accepted; additional discovered divergences require
  a concrete compatibility decision and review.
  `chrono` leaves the CLI's builds; the lock keeps it only through the SDK's
  exact `worker` 0.9.0, which the Cloudflare adapter's default `cloudflare`
  feature compiles on host and wasm targets alike.

Use existing errors and helpers. Fix relevant compiler/API diagnostics without
unrelated refactors, broad lint suppression or weakened tests. Rust 1.100's new
restriction lints must be classified against the existing workspace policy;
any narrowly named stylistic exception needs an explicit reason and review.
Do not replace independent expectations with implementation constants.

## Vendored source and resource correspondence

Follow [the patch contract](../../../vendor/README.md). Acquire and checksum
the authentic new published compiler archive, preserve its complete member
inventory/license/provenance, then replay or rebase the type-check,
regex-initialization and explicit-cache patches in order. A maintained upstream
replacement can retire a patch only after its unchanged rejection/lifecycle
controls and ownership requirements are proven. Do not treat an upstream
version bump as proof that a local correctness repair is unnecessary.

Preserve the regex resource-layout patch. Its current upstream version is
already the observed stable candidate; rebase it only if the reviewed target
changes. Keep schema/engine feature closure, constructor limits, explicit
cache ownership, boolean-only ABI and refusal semantics intact.

Re-run the owning source/replay/compiler/lifecycle/layout and compatibility
controls on the new compiler, toolchain and selected graph. Bind fresh current
claims to actual source, features, compiler, allocator/layout and target facts.
Historical captures, proof records and old compiler snapshots retain their
original bytes. Use existing fresh producers and appropriate current records;
do not recapture a frozen oracle or raise a cost/size threshold to make it pass.

The SDK's new decoder stack requires review of its new bounded-memory audits
and Auctioneer's actual retained owners. Preserve the existing admission
equation and installed limits. Observed allocations, unchanged nominal caps or
a successful compile do not requalify a changed dependency premise. Existing
incomplete resource proofs remain incomplete; report any newly invalidated
claim or inability to fit rather than inventing replacement premises.

The implementation starts after merged #268/#47 at
`675b8f4b16f685bb557596ee5ca52d466f2c5bd9`. Its common completeness is
conditional on exact reviewed dependency/std premises. Inventory every changed
identity's live gate, synthetic fixture, frozen capture and current source
citation at the implementation base. The plan names compiler-layout,
program-construction, registry, current-build, handoff and recapture owners.
Before changing a reviewed version/checksum/feature/release, audit each new
source body and cited line and obtain the explicit maintainer decision required
by [#47's premise contract](2026-11-22-schema-validation-resources-design.md).
Old numeric approvals do not approve a new source-bound premise packet.
The Rust/std packet specifically requires planning re-review and a new
maintainer decision before changing its live release/source gates: the
selected toolchain target changes the bound compiler/std tuple and its
cited bodies, and selecting that release does not approve the audited
premise packet. The compiler and resolved dependency packets have the same
review-before-migration requirement.

The selected `jsonschema-value` 0.66.1 archive (SHA-256
`2a339befdd8d68a7f4c4d0a68cd31daf31808a292395a9a48d193c7cd02fa066`)
drops the `num-cmp` dependency and introduces different in-crate comparison
code at `src/num_cmp.rs`. #47's N1 basis binds the old `num-cmp` archive and
path; this changes its technical premise and coverage, even if the numerical
ceilings remain unchanged. Require planning re-review and a new explicit
maintainer decision on the audited N1/runtime packet before migrating the
live helper projection's package list/edges or the validator's seven-package
count and rows. The current plan does not grant that future decision.
Stage the report's `RegistryBinding` projection refusal before observing
`validate_helper_runtime_dependencies`; do not bypass or conflate them.
If the new source cannot satisfy the unchanged ceilings, stop for review.
Independent registry/archive/compiler sources supply new expectations; copying
the upgraded lock/observed output into an oracle is insufficient. Preserve all
refusal, coefficient, final completeness and historical-evidence gates.

## SDK CLI and provider behavior

Use the official [release notes](https://github.com/IABTechLab/edgezero/releases/tag/v1.0.1)
and [migration guide](https://github.com/IABTechLab/edgezero/blob/05dabecf17dcaddb4a2afb1471faf8811b7adbaa/docs/guide/dependency-majors-migration.md)
to audit all changed reachable owners. The endpoint comparison reports 283
changed files and an ahead-only history. This file inventory and initial
manifest inspection are not a completed behavioral source audit; implementation
must compare the exact endpoint trees and classify every reachable change.

Review CLI argument/dispatch changes, adapter provisioning, declared paths,
manifest validation, lock/atomic-write behavior and secret redaction. The
tracked `edgezero.toml` already declares adapter crate/manifest paths. Preserve
one operator payload and existing typed validate/diff/push behavior. Adapt
required fields and command shapes within their current owners; do not import
the SDK scaffold's general local-file cutover as an unrelated product change.

No task may delete local KV databases, rewrite a user's adapter manifests,
generate live secrets or run a deployment. The Axum store-format change must
be documented where applicable and tested only with disposable fictional
data. Existing live/operator state stays untouched. Required provision controls
use isolated temporary project roots, not the user's checkout.

Audit outbound completion/cancellation and retained response owners on all four
adapters. The release changes strict Brotli decoding, native HTTP framing and
header construction, Spin completion-error classification and Cloudflare
after-response behavior. Preserve Auctioneer's accepted safety and attribution
contracts; document intentional upstream wire/decoder behavior changes with
targeted positive/negative controls. Do not weaken privacy, body/header/node
caps, deadline enforcement or cache bypass to recover compatibility.

The Cloudflare worker-build major must match worker 0.9. Verify Wrangler's
runtime support and the existing compatibility-date/flag policy; do not silently
advance the date or remove flags merely because new scaffolds differ. Other
provider tools change only when their actual supported path requires it.

## Active identities, evidence and Trusted Server

Update active SDK/codec-source controls, the Axum resource profile, CLI
qualification/resource identities, `qualification_harness.rs::offline_input`,
current fixture parsers and the CI SDK locator with the new source and audited
tuple. SDK-source negatives must each retain an accepted before-state and
change exactly one of repository, selector, tag or resolved commit from the
new canonical identity; old literals differing in multiple components are
not independent controls. Search implementation, scripts
and current documentation, including the old SDK commit and compiler version.
Classify `docs/bidders/schema-qualification.md`'s current compiler status
separately from its dated checkpoint narrative. Preserve historical source
snapshots and baseline validation. Readers must continue rejecting missing, duplicate, mixed and
malformed source populations. Do not create another pin registry.

Keep the raw-model feature-off boundary and the optional engine graph intact.
Trusted Server must explicitly adopt the same SDK/provider source tuple before
linking the upgraded engine; its present integration cannot be assumed to
accept this new source. Provide the immutable Auctioneer revision, selected
features, both graph identities, patch provenance and remaining constraints.
Actual host execution remains #51/#76/#266 and the Trusted Server-owned work;
this upgrade does not close those issues or enable new bidder publication.

## Scheduled maintenance workflows

`refresh-gvl.yml` (daily) and `check-openrtb-drift.yml` (weekly) build
`auctioneer-cli --no-default-features` with the selected Rust and lock, but
they never run on a pull request. The drift job's `openrtb catalogue check`
command already runs on every pull request in `test.yml`, against the pinned
local source. The scheduled job differs in fetching upstream with `curl` and in
its 10-minute limit, and the upgrade adds the `aws-lc-sys` C build to that CLI
graph. It has failed since 2026-11-23 on an upstream source-digest mismatch
that this upgrade neither causes nor fixes. The refresh job is the only live
user of the maintenance TLS client. Recent scheduled runs each fetched five
unretained archive versions from `vendor-list.consensu.org`, but the job
contacts `cmplist.consensu.org` only once the recorded GCL lifetime, currently
about seven days, has expired. If that fetch fails, the archive stays
expired: the build gate is red and enforced traffic takes the stale-GCL
fail-closed path. The plan's manifest removal is a deliberate one-off
verification exception to the documented IAB GVL/GCL cache-period reuse rules,
limited to the two specified native/Linux runs. It is not the normal refresh
procedure; additional forced retries need a further decision.
Exercise both hosts before merge, and read back the first
post-merge runs before the cycle is complete.

## Acceptance and verification

The planning phase changes prose specification/inventory/plan documents only.
Run whitespace, document/link/anchor and bounded example checks. Product,
Docker and provider suites are not applicable to the planning diff.

The implementation must establish all of the following:

1. The actual refreshed graph uses the official single SDK source and Rust
   1.100.1, replaces yanked selections where resolvable, holds every added or
   changed upgrade-owned registry selection at the cutoff, records inherited
   main post-cutoff selections separately and records every retained
   older/prerelease source with its owner and required decision. Rerun the
   full current-registry yanked check, upgrade-owned-delta cutoff partition,
   full TLS guards, chrono/time guards and
   official-tag check at the immutable publication head after the final main
   merge. Assert tracked/staged/untracked dependency inputs match HEAD
   before and after the checks; any subsequent head or input change
   invalidates those receipts. Unchanged entries yanked after the base are
   included and require resolution or a named, explicitly reviewed blocker.
2. New compiler archives/patches, generated ABI, rejection cases, constructor
   and cache lifetime controls, source/feature identity and all affected
   current resource premises pass their owning controls without weakened gates.
3. Operator configuration, cookie/MAC/wire compatibility, privacy and verified
   client-IP authority, endpoint/TLS rules, bounded ingress/outbound decoding,
   absolute cutoff and exact-once retained resource release remain correct.
4. CLI maintenance and typed configuration paths handle the selected SDK and
   dependency APIs. Disposable provision/store controls prove refusal,
   preservation and error behavior; no user state is changed to run a check.
   The maintenance client's `reqwest` features and backend match the selection
   above in every CLI and workspace build. `chrono` is absent from the CLI's
   builds, and its HTTP-date parser satisfies the plan's enumerated original
   acceptances, refusals and adjacent malformed controls, including local-day
   offset handling and legacy positives. No blanket grammar-equivalence claim
   or silently accepted divergence replaces those controls. Before merge, a forced refresh reaches both upstream hosts with the
   migrated client on the local OS and on Linux; any host and OS pair that did
   not run is recorded as not run. The first post-merge refresh runs are read
   back.
5. Native default/insecure/secure, CLI, source/compiler/producer, conformance
   and all four actual adapter artifact lanes execute with the existing
   feature gates, isolation and nonzero-dispatch checks. Provider packaging
   and size gates run through their actual tools. Missing, partial, ignored
   and externally blocked checks are reported precisely.
6. Record exact commands, head/source/feature identities, exits and real result
   counts. Focused local preflight supplements the existing full hosted matrix;
   GitHub execution is attributed to GitHub and is not relabeled local proof.
   Compilation, runtime acceptance, memory fit and publisher readiness remain
   distinct. No required job is disabled or dismissed by this upgrade.
7. Independent review accepts the current head, the maintainer makes the
   applicable merge/retained-version decisions, and the delivered issue scope
   is verified before closure. Under the user's approved exception, the
   implementation PR uses `Refs #284`; keep #284 open through the required
   post-merge readbacks, then close it manually with the merge SHA/results
   and verify its closed state. Until then, #284 remains open.

The delivery plan must name exact files and complete commands from
[development/test ownership](../../testing/development.md) and the actual
workflows. Reuse existing test owners and CI scripts; do not invent a parallel
suite or run the future implementation matrix merely to validate this spec.
