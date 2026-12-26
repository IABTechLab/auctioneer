# Rust Fastly packaging helper

Date: 2026-12-22.
Issue: [#284](https://github.com/IABTechLab/auctioneer/issues/284).
Implementation: [#289](https://github.com/IABTechLab/auctioneer/pull/289), stacked on #287.

The user approved replacing the Python packaging helper with a native Rust helper
in the existing CLI package, reusing the existing dependency graph and preserving
Cargo, artifact and safe-copy checks. This supplements Decision A of the
[compatibility amendment](2026-12-21-edgezero101-compatibility-amendment-design.md).
It supersedes only its Python helper and Python-host-prerequisite requirements.

## Outcome and ownership

Fastly's tracked manifest remains adapter-local and uses the vendor Other
frontend. Replace its Python command with:

```sh
cargo run --locked --package auctioneer-cli --no-default-features --bin auctioneer-fastly-build --target host-tuple
```

The selected Cargo's bundled documentation supports host-tuple. Explicit native
selection overrides an ambient Cargo guest build target. The helper then selects
the existing explicit WASIp1 guest build independently.

Add the private build binary under
crates/auctioneer-cli/src/bin/auctioneer-fastly-build/main.rs, with ordinary
owner-local modules for Cargo selection/orchestration and safe installation.
It is a build tool in the existing unpublished package, not another crate or
operator subcommand. Set default-run = "auctioneer-cli" in that package so existing
cargo run invocations keep selecting the operator CLI. The native bootstrap uses
no application feature and must not load embedded configuration or call the
normal Fastly build dispatch recursively.

Reuse workspace dependencies already present in the CLI's resolved closure:
serde/serde_json, rustix and the existing error/file/process choices. If random
temporary names need a direct getrandom binding, inherit the existing workspace
declaration; permit only that already-resolved dependency edge. Introduce no
registry package/version or new pin. Any resulting lock metadata change must
contain only that direct edge, with registry identities and other dependencies
unchanged, and must be recorded.

## Preserved build contract

Read the selected Rust release from .tool-versions. Check active Cargo and the
compiler Cargo actually selects, including configured compiler/wrappers, before
installing output. Preserve the current compiler-query/build ordering.

Cargo metadata binds the canonical workspace, exact Fastly package ID, manifest,
binary target/kind/crate type/source and effective target_directory. Build the
locked explicit package/bin with the release profile and wasm32-wasip1 target.

Require command success, exactly one successful final build-finished event and
exactly one current expected guest artifact. Bind package, manifest, target,
source, profile, filenames and executable to the selected output. Preserve
incremental/fresh success and configured target directories. Missing, ambiguous,
foreign, host, library, stale fallback and wrong-profile outputs refuse.

Preserve diagnostics: unsuccessful Cargo commands emit stderr and only rendered
compiler-message diagnostics from structured stdout, never arbitrary Cargo JSON
or fictional/private payloads. Failures return nonzero with fixed contextual
diagnostics.

## Preserved filesystem contract

Install only regular WASM with the expected magic/version header into the
adapter's bin/main.wasm through a newly created temporary file and atomic
replacement. Preserve descriptor-relative no-follow directory traversal, pinned
ancestor identities and the final source/destination state rechecks. Use the
existing safe Unix filesystem dependency without unsafe code.

Refuse lexical traversal, source/destination/ancestor symlinks, non-regular files,
same-inode source/destination and changes during copying. An existing destination
must retain its bytes on every refusal. Preserve normal two-link Cargo source
promotion: copying a selected regular hardlinked source is valid. Temporary files
use exclusive creation and private permissions, are flushed/synced before the
final replacement, and are cleaned only through the held output descriptor.
Retain the current Unix host scope; unsupported hosts fail explicitly.

No helper action changes manifests, Cargo configuration, operator files or
caches. Vendor cleanup remains vendor-owned. No output-inventory exclusion,
receipt substitution, resource ceiling or guest qualification claim changes.

## Wiring and documentation

Remove the tracked Python helper after its ten test intents and all their
independent mutations have Rust equivalents. Update the Fastly helper test step
and prerequisite in CI, current deployment/development commands and current
source-audit prose. Also migrate providers/preparation.rs minimal-source copies and input mutation
controls, qualification/harness/native/system.rs source fixtures and binding
controls, and application.rs's fictional operator build override. Their source
inventory fixtures must include the CLI manifest and every new helper Rust
module. Preserve mutation/removal/restoration, replacement, symlink and legacy-root
absence controls; assert the custom operator build script is present and retained.

Historical evidence, frozen captures and prior approved
documents retain their recorded bytes; annotate current supersession with this
document instead of rewriting historical executions.

Run helper unit tests inline in their owning modules. Valid JSON fixtures use
serde_json::json!. Preserve independent expected command vectors and before-state
presence assertions. Verify native bootstrap selection with an ambient guest
target, existing default CLI selection, no-default maintenance help and absence
of Python from active Fastly packaging commands. Add failure/race boundary
coverage where needed to preserve the copy contract.

CI remains the owner of actual relocated Fastly vendor build, Viceroy guest
controls, canonical package comparison, upload and unchanged size gate. A local
Cargo-only build is not vendor packaging proof.

## Validation and existing blockers

Use focused helper tests, strict Clippy, formatting, import/fixture controls and
affected CLI/adapter contracts before publishing. Run the complete prescribed CI
matrix at the new final head. Final dependency graph/tag/cutoff checks remain
head-bound; old-head results remain historical.

The v224 verification amendment is still unapproved. The two authorized native/
Linux forced refreshes were spent on the previous publication head. Preserve
their source scopes and original failed archive comparison; authorize no new
IAB refresh, retry or acceptance exception here. Record any final-head
correspondence requirement rather than silently reusing historical evidence as
new-head execution.

No merge, formal approval, thread resolution, deployment, issue closure or
operator-state migration is included in the Rust-helper authorization.

## Completion: CI archive inspection without Python

The inline Python in .github/workflows/scripts/ci-fastly/measure-package.sh is
part of the approved Python removal and must also be replaced. Keep its shell
size measurement, ceiling, GITHUB_OUTPUT and GITHUB_STEP_SUMMARY behavior.

Add a verify-package mode to the existing private Rust helper, behind a private
fastly-package-check feature that enables the CLI's existing optional tar and
flate2 dependencies. Keep normal no-argument building, default CLI selection and
application-feature activation unchanged. Add no package, version, source,
dependency declaration or lockfile edge.

The Rust checker reads the gzip/TAR package without extracting it. Preserve the
canonical archive contract: exactly the manifest and WASM regular files at their
existing auctioneer/ names; only the two existing directory names; no duplicate
member names after trailing-slash normalization, foreign names, aliases, links
or special files. Compare both members with their canonical build files and
independently verify the WASM magic/version. Refuse malformed archive/compression
and ambiguous metadata rather than accepting an alternate interpretation.
Preserve valid vendor archives and record any unsupported format discovered
before changing its contract. Stream payload comparison rather than allocating
complete WASM copies.

CI dispatches the archive-feature helper tests, and the existing measurement
script invokes its verification mode with the explicit native host target.
Preserve every vendor, guest, upload, size and time gate. Extend each existing
source-binding fixture/watch to every new helper input. Keep historical evidence
as originally recorded and append the correction and actual dispatch results.

The user separately accepted the exact recorded v224 difference: both historical
refresh observations removed only vendor 892, with the previously recorded
baseline and observed hashes. The original comparison remains FAIL with an
accepted exception; committed archives remain unchanged. This acceptance grants
no additional refresh. Final-head source/dependency correspondence and current CI
remain independent verification requirements.
