# EdgeZero upgrade compatibility amendment

Date: 2026-12-21.

Issue: [#284](https://github.com/IABTechLab/auctioneer/issues/284).
Implementation: [draft #289](https://github.com/IABTechLab/auctioneer/pull/289).

Status: Proposed for independent document review and explicit maintainer approval.
This supplements the [approved upgrade design](2026-12-17-edgezero101-dependency-upgrade-design.md)
and [plan](../plans/2026-12-17-edgezero101-dependency-upgrade.md).
It grants no implementation, merge, deployment, failed-check dismissal or issue-closure permission.
The existing package selection, inventory cutoff, resource ceilings and post-merge obligations remain.
The two material decisions below require approval before their production changes.

## Evidence and purpose

The first hosted matrix found two reserved compatibility boundaries that require
a concrete design: local Fastly manifest ownership, and bounded response source
capture after the JSON library's raw-value validation changes.

Tests ran synthetic merge `ea8ceebb303d630034a7abfa7515231d0fa7ecfd`,
with parents `2e35b4ae233484233bf8197009fe0491f86ac468` and
`95a08bb777506eb02b8db2af4886fc88566af655`.
Its tree `2c425492c9b698ca1c0b967de8377a471531c5c1` equals that source head's tree.
Both workspace lanes observed Pubmatic cumulative allocation of 69,590 bytes
against the unchanged 6,152-byte control, and the response reserved-marker
control returned code 14 where structural refusal requires code 4.
These are failures, not acceptance of the proposals.

The separate Fastly workflow successfully executed its logging and health-store
guest controls and produced an 11,416,793-byte package below the unchanged
100,000,000-byte ceiling. That used the old root manifest and establishes no
relocated-layout result. Cargo output-path repairs and independent Linux layout
recapture retain their separate owners under the existing plan.

## Decision A: Fastly canonical manifest and custom build frontend

### Alternatives and recommendation

1. Move the manifest but retain the vendor Rust frontend. This fails before
   custom build execution: the selected CLI reads the adjacent Cargo manifest
   and decodes inherited package.version as a string.
2. Move the canonical manifest and use the vendor-supported Other frontend
   with one adapter-owned Cargo helper. Recommend this bounded compatibility
   path, with the frontend and metadata differences explicitly accepted below.
3. Wait for upstream support. A general provider upgrade does not currently
   solve it: read-only inspection found the same Rust frontend blob in the
   latest official release returned on 2026-12-21, [v18.0.0](https://github.com/fastly/cli/releases/tag/v18.0.0). No provider version change is proposed.

The selected tool remains owned by .tool-versions. The inspected Rust frontend
blob is `7d9e4128890c3c580edd61d4c56fb5c5ff322be5`; its unconditional
modifyCargoPackageName/CargoManifest path and string CargoPackage.Version
are the blocker. The [selected Rust frontend](https://github.com/fastly/cli/blob/v17.2.0/pkg/commands/compute/language_rust.go) and [Other frontend](https://github.com/fastly/cli/blob/v17.2.0/pkg/commands/compute/language_other.go) were read directly. Other runs the common BuildToolchain.

### Ownership and dispatch

Move the tracked empty baseline from root fastly.toml to
crates/auctioneer-adapter-fastly/fastly.toml. Point edgezero.toml's Fastly
manifest declaration there, retaining the actual adapter crate declaration.
Keep the SDK's shared containment/path guards and typed CLI dispatch.
Do not introduce a root alias, symlink, generated compatibility manifest or
second configuration copy.

Set the vendor manifest's language to Other and its build command to
`python3 scripts/build_package.py`. Add that standard-library-only helper at
crates/auctioneer-adapter-fastly/scripts/build_package.py. Document Python 3
as a Fastly packaging host prerequisite. Inherited Cargo package/dependency
metadata stays in the workspace.

The helper uses Cargo metadata JSON to bind the expected package ID,
canonical manifest, binary target/source and effective target_directory.
It runs the existing locked, explicit package/bin, release-profile,
wasm32-wasip1 build with Cargo JSON output. It reads the selected Rust release
from .tool-versions and requires the active Cargo/compiler selection to match;
it never copies a release literal into the helper.

Require process success and a successful final build-finished record. Select
exactly one expected binary artifact by package ID, name/kind/crate type,
source, profile and guest location within Cargo's reported target directory.
Reject missing, ambiguous, host, library, foreign or wrong-profile artifacts.
Honor Cargo environment/configuration target-directory resolution. An absent
selected artifact must not fall back to a stale conventional path.
Normal incremental success remains valid; no forced cold build or target cleanup.

Copy only that selected regular WASM to adapter-local bin/main.wasm using a
temporary file and atomic replacement. Refuse traversal and unsafe/symlinked
source or destination paths. The helper must preserve an existing destination
on its own refusal, and must not modify manifests, Cargo configuration,
operator files or caches. Vendor build cleanup remains vendor-owned.

### Explicit frontend and metadata differences

Other retains common vendor script execution, timeout, WASM output/magic
validation, annotation and packaging. It does not run Rust's CargoManifest
frontend, configurable Rust toolchain constraint, legacy .cargo/config filename
check or configured Rust-target check. Repository-selected compiler and exact
target/artifact checks replace that frontend policy. User-specific Fastly Rust
configuration does not control this custom frontend.

Vendor processed-by language becomes Other and its optional package_info
dependency inventory is empty. Rust compiler-produced provenance remains.
Do not invent replacement annotation metadata or claim every former Rust
frontend check still executes.

The actual vendor build command is:

```sh
fastly compute build --dir crates/auctioneer-adapter-fastly --package-name auctioneer
```

Its package is crates/auctioneer-adapter-fastly/pkg/auctioneer.tar.gz.
Update measurement and upload paths together; retain the same size ceiling,
test guest and actual Viceroy controls. Package members still use vendor
fastly.toml and bin/main.wasm names. Repository relocation does not rename
release archive members.

Managed qualification continues packing the exact receipt WASM using its
existing precompiled vendor path. Never substitute a rebuilt/annotated CI
package, rewrite receipts or weaken stage_fastly byte equality.
The SDK's direct Cargo build dispatch is not vendor packaging evidence.

### Source identity and operator migration

Update the live application and adapter manifest readers and the source-backed
provider release fixture. Preserve synthetic/historical archive layouts.
Keep root fastly.toml in both qualification SOURCE_ROOTS as a legacy-absence
watch; a leftover root file remains source drift. The nested manifest/helper
are covered by crates; add .tool-versions explicitly because the helper reads it.
Retain source mutation/removal/restoration, untracked/ignored replacement and
symlink refusals. Add the nested manifest lock ignore while preserving the
legacy root lock ignore through manual migration.

Generated adapter bin/pkg files remain subject to the existing strict source
inventory even if Git ignores them. Qualification uses clean isolated sources;
do not add broad output exclusions.

Migration is manual. Operators retain service IDs, local policy, comments,
custom content and externally file-backed secret references, reviewing relative
paths against the new manifest directory. No automatic copying/resetting of
operator manifests, databases or secrets. Never mutate the user's main checkout.

## Decision B: closed, source-bound response spans

### Alternatives and recommendation

A supported direct-streaming redesign would change candidate recovery and
source/typed accounting. Waiting for a public upstream span API leaves the
current refusal unresolved. The selected source exposes no supported nested
borrowed-span accessor, and its public error categories cannot identify the
new nested-marker refusal precisely. Do not match diagnostic strings or map
every data error to structural refusal.

Recommend a provider-private borrowed source-span protocol, confined to the
existing source parser and authenticated selected dependency implementation.
This is a material private-protocol dependency. It is not generic RawValue
equivalence and does not inherit the prior numeric-premise approval.

### Construction and consumption

Keep the production implementation in response_decode/session.rs. The private
seed can be created only with the session's original immutable source after
existing lexical node/depth admission. It accepts the exact parser-emitted
synthetic marker-map/borrowed-string event, including one expected key/value
and completion. Refuse owned-string fallback, extra members and independent
arbitrary target/delegate entry points.

Require checked address containment within the original source, lifetime
binding and disjoint ordered captures. Consume each span immediately through
the existing counted typed decoder. No span escapes in bids, errors,
diagnostics, storage or a public accessor. Add no unsafe cast, dependency,
public decoder API or Serialize implementation.

Migrate all four capture positions together: root extension, retained other
root fields, retained other seat fields and candidates. Standard DTO fields,
required/duplicate rules and opaque valid numeric source syntax retain their
owners. Typed numeric ranges, shapes and finite-number behavior remain unchanged.

The audited selected JSON chain is de.rs raw-newtype dispatch and
deserialize_raw_value, read.rs slice completion/UTF-8 validation, and raw.rs's
synthetic one-key map and borrowed-string delivery. The upstream ReferenceVisitor
then constructs RawValue and invokes its new validation. The proposed span
consumes the parser-produced representation without constructing RawValue.
Actual RawValue construction elsewhere retains upstream validation, which
addresses real security defects. No validation guarantee transfers to this
different representation: its source, syntax and counted-use obligations
must be established independently.

### Unchanged work, storage and refusal contract

Keep the original checked reservation: lexical B + source traversal B +
captured UTF-8 R + aggregate typed decoding R, with disjoint R <= B.
Keep 4B as the existing source-length scan reservation and the shared typed
byte allowance as B. This is not an instruction-count or numeric-adequacy
proof. Disposition diagnostic-internal work separately: both old and selected
JSON readers scan prefixes to compute error positions. That retained behavior
grants no new qualification or free storage/work claim.
No hidden validation pass, source replay, repeated capture consumption,
workload reduction or coefficient/ceiling increase is admitted.

Preserve all allocator isolation, peak/cumulative/largest allocation controls,
response charges, retained DTOs and compact failure storage. Any new transient
state must fit the existing ownership/envelopes once; passing allocation tests
does not establish stack, physical-memory or guest qualification.

Syntax, UTF-8 and trailing-data errors remain whole-source failures. Existing
node admission and 64-container depth refusal precede candidate allocation.
A late whole-source refusal discards earlier successful candidates and errors.
Reserved marker keys reach the counted decoder and retain parser-owned sticky
structural provenance/code 4 and the existing fixed diagnostic. Ordinary
marker text remains data. Standard typed failures remain envelope-fatal;
qualified extension failures remain candidate-local.

The response's one claim and spent node/byte ledgers remain nonrenewable across
success/failure, reattachment, concurrent borrowers and tree destruction.
Do not identify provenance using upstream error text.

### Independent selected-source binding

The [frozen resolved packet](../../testing/evidence/edgezero101-resolved-dependency-premise-packet.md)
explicitly withholds generic raw parser/resource equivalence. The new supplement
must bind this separate protocol. Upstream full-member oracles come from that
phase's authenticated package-auth.json held entries, SHA-256
`81e6910be4b38023caca5c2e801a10b81c2afb45936bab067667bc24e964e1ed`;
its source-bindings.json instead binds workspace inputs.

Reuse schema_build/compiler_layout.rs::source_inputs through narrowly widened
integration-test-only visibility. Keep its existing full locked-archive and
installed-tree verifier private and unchanged: 512 members, 64 MiB and
128 directories, source/canonical-path/symlink/member/duplicate refusals intact.
The selected JSON/core archives have 91/27 members and 769709/389503 member
bytes; these read-only populations fit those existing limits. No Rust verifier
or proposed-protocol test has yet executed.

Use existing locked metadata/registry projection for selection and independently
fixed reviewed package/checksum/features/normal-edge expectations. Projection
data alone is not source authentication. Verify selected JSON, core trait
provider and the public re-export bridge via authentic archives and full installed
trees, then compare complete relevant member hashes with these prior oracles:

| Package/member | SHA-256 |
| --- | --- |
| serde_json/src/de.rs | 5e40d198a365b523633a22a33f48d188a4416b263fd1194b41447c9c965b398f |
| serde_json/src/read.rs | 562cc8a8ba0560d589512002e8f4f5746765d327994731e8a99c3a7b07f8cc2f |
| serde_json/src/raw.rs | 9b39963118a8150bb2911abb307582451f677cd2b6958a668cf245a3c9a0e496 |
| serde_core/src/de/value.rs | fb6fef6d23d95d516c6e1d6b5cefd8b98ba3881214a82a8a7e0a8ffbb0a12083 |
| serde_core/src/de/mod.rs | d5c18faaa78e1f0feab1ed43ca4a0fc8fcdc6c28ea4fd4b18fb0f89d165281f6 |
| serde_core/src/crate_root.rs | 252df0d41f3bbd00cfd53aac85281575c15870a0d93a1154a116301e32ed8b84 |
| serde_core/src/lib.rs | b32a75a30578fb12b9ad0120626710d2237035c2493f3d63f833e89e6c216e65 |
| serde/src/lib.rs | 12a449f196d1b0b07b904de65676a6665498357f2de56b2202311ff698b3fda3 |
| serde/src/core/crate_root.rs | 252df0d41f3bbd00cfd53aac85281575c15870a0d93a1154a116301e32ed8b84 |

Re-read selection/source facts before completion. Missing or changed source,
wrong package/feature/edge, corrupt/missing archive, coordinated lock/archive/
source drift, traversal, duplicates, symlinks and input changes must refuse
through independent fixture controls, without mutating the actual Cargo cache.
This supplies protocol correspondence, not resource qualification.

## Bounded Pubmatic correction

The ignored-value correction preserves existing semantics independently of
Decision B: choose the field from the existing borrowed raw key before consuming
its value. Keep genuine RawValue capture/validation for source/version/prebid;
consume unselected values with existing IgnoredAny and reusable parent scratch.
Preserve escaped-key recognition, duplicate refusal, prebid/flat pair precedence
and selected-field shape/numeric behavior. Audit the fixed selected captures'
scratch; the unchanged allocation controls determine acceptance.

## Implementation and verification ownership

Implementation follows an amendment to the existing plan only after the two
material decisions are reviewed and approved. Keep source/target/authentication,
parser semantics and provider packaging as separate evidence categories.

| Owner | Required change or acceptance |
| --- | --- |
| root edgezero.toml; Fastly manifest/helper; .gitignore | Canonical declaration, supported custom frontend, safe exact artifact selection and lock-file ignores |
| CLI application config_contract | Real disposable nested Fastly provision/typed push/diff; dry-run, idempotence, envelope/integrity, required-secret and path refusals, custom/file-backed secret preservation; cleared child environment and no provider credentials |
| CLI qualification providers preparation/artifacts; native system | Live readers and full source/absence watches; keep immutable release/package member and exact receipt-WASM contracts |
| Fastly manifest tests and existing CI scripts/workflow | Updated live reader; actual guest controls, vendor packaging, actual nested artifact and unchanged size measurement/upload |
| provider response_decode/session.rs | Private bounded source protocol at all four captures, inline invariants and allocation controls |
| provider Pubmatic request and existing allocation owner | Ignored-value correction and independently varied selected/ignored branches with unchanged limits |
| provider response_envelopes/limits/node_budget/body_is_sealed | Codes/fixed diagnostics, rollback, one claim, shared spent budgets, exact boundaries and no exported span/delegate |
| provider schema_source_conformance/compiler_layout | Existing authenticated-source reader reuse and independent protocol drift/refusal controls |
| README.md raw Fastly serve/build examples; current deployment/development/provider-handler guides and evidence | Update direct command examples and package paths; manual operator migration, Python prerequisite, changed frontend metadata, source decisions and actual results |

Extend existing marker controls across root, seat and candidate positions:
plain/escaped keys independently, later-member position, and ordinary marker
strings. Independently test malformed syntax, UTF-8, trailing data, standard
failures in both field orders, valid siblings followed by refusal, qualified
extension-only recovery and multiple disjoint spans sharing spent ledgers.
Use fictional owner-local fixtures and existing JSON/lexical fixture rules.
Do not reproduce third-party advisory attack payloads or replace independent
expectations with implementation getters.

Helper tests use fictional Cargo JSON and disposable files. Vary package,
manifest/source, name/kind/profile, build status, executable/path, ambiguity,
effective target-directory override, stale fallback, traversal and symlinks
independently; include fresh and incremental success and destination-preserving
refusal. Keep tests inline beside the helper.

Focused expected commands include Python helper discovery, affected application
config/qualification targets, Fastly manifest targets, provider library/response/
allocation/sealing controls and the source correspondence test. Confirm actual
nonzero dispatch and required features. Then use the unchanged full hosted
matrix and actual existing provider/guest/size owners; do not duplicate heavy
CI locally. No listed proposed check is executed evidence.

Retain all frozen packets and historical captures. Record decisions, exact
source/head/features, commands/exits/dispatch and limitations in a new supplement
and the current upgrade audit/verification records. Existing final-head registry,
tag/graph/TLS, review/merge and post-merge closure gates remain unchanged.
