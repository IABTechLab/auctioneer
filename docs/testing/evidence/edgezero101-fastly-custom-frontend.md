# Fastly custom frontend compatibility checkpoint

Date: 2026-12-22. Issue: [#284](https://github.com/IABTechLab/auctioneer/issues/284).
Source base: `6d3e290fb6f6a60abf14db5b4860b961705fe092`.

This implements Tasks 4–7 of the [approved compatibility plan](../../superpowers/plans/2026-12-21-edgezero101-compatibility-amendment.md),
under the [approved amendment](../../superpowers/specs/2026-12-21-edgezero101-compatibility-amendment-design.md)
at `83ee30bb1a0c4570ce4a1a8d912e2436b8c2257c`, specification SHA-256
`52d140086cd2d657b62f4cc52ed03ce8fd2e3f217be5b940b35770f0ee9f6082`.
It records local source and functional verification, not final hosted acceptance.

## Source and frontend contract

The tracked empty baseline moved to
`crates/auctioneer-adapter-fastly/fastly.toml`. Its only content changes are
`language = "other"` and `build = "python3 scripts/build_package.py"`.
`edgezero.toml` selects that canonical manifest and retains the actual adapter
crate. Workspace package/dependency metadata, tool selections and `Cargo.lock`
are unchanged. No root alias or automatic operator migration was added.

The standard-library Python helper binds metadata to the exact package ID,
canonical manifest, bin/source and effective target directory. It checks Cargo
and Cargo's selected compiler against `.tool-versions`, then builds the explicit
locked package/bin in release for WASIp1. Artifact selection requires process
success, a final successful build-finished record, and exactly one matching
current binary with the expected manifest/source/target/profile/executable path.
Fresh incremental artifacts are accepted. No stale-path search or target cleanup
is used. Regular WASM is copied through a temporary file and atomic replacement;
source/destination traversal and symlinked components refuse without replacing
existing destination bytes. Regular two-link Cargo promotions are accepted.

The selected vendor [Other frontend](https://github.com/fastly/cli/blob/v17.2.0/pkg/commands/compute/language_other.go)
retains common script execution, timeout, WASM validation, annotation and packaging.
It replaces the [Rust frontend](https://github.com/fastly/cli/blob/v17.2.0/pkg/commands/compute/language_rust.go)'s
CargoManifest parser, configurable Rust constraint, legacy Cargo config filename
check and configured target check with repository compiler/target/artifact checks.
Optional processed-by language becomes Other; the optional package_info dependency
inventory is empty. Rust compiler provenance remains. No equivalent replacement
annotation inventory is claimed.

Both qualification inventories retain root `fastly.toml` as an absence watch and
add `.tool-versions`. The nested manifest/helper are covered by `crates`.
Absence has the existing no-row representation; reappearance changes inventory.
Ignored adapter bin/pkg outputs remain source drift. Source-backed release setup
reads the nested manifest but keeps historical/synthetic `fastly.toml` and
`bin/main.wasm` archive members. Managed qualification still packs the exact
receipt WASM and retains stage_fastly byte equality; the rebuilt/annotated vendor
package is separate evidence.

Operator service IDs, policy, comments, custom scripts/content and secret sources
require [manual migration](../development.md#fastly-packaging-and-manual-migration).
File-backed secret references must be reviewed relative to the new manifest
directory. No operator stores, provider state, credentials or deployment were used.

## Executed local verification

All checks ran serially through the saved ownership wrapper in the owned worktree,
with two Cargo jobs and retained incremental caches. The private Git directory's
`upgrade-run/fastly-custom-frontend` retains command/controlled-environment,
HEAD/diff/source-file attribution, stdout/stderr, exits and nonzero rosters.
Earlier combined-stream receipts are identified separately from later split streams.
The final frozen handoff binds the staged diff and file hashes; pre-document
receipts retain their own earlier tuples.

| Owner / command | Result |
| --- | --- |
| `python3 -m unittest discover -v -s crates/auctioneer-adapter-fastly/scripts -p build_package.py` | 10 passed; independently varied identity/profile/process/final-record/path controls, fresh/incremental success and destination-preserving refusals |
| Actual helper `build(adapter)` with a transparent subprocess recorder | Cargo version, metadata, Cargo-selected compiler query and locked JSON guest build all exited 0; exact emitted artifact accepted and atomically copied |
| `cargo test --locked -p auctioneer-cli --bin auctioneer-cli application::config_contract::` | 25 passed, 4 ignored child probes; actual parent controls dispatched the intended cleared-environment children |
| `cargo test --locked -p auctioneer-cli --bin auctioneer-cli qualification::harness::providers::` | 120 passed, including actual SDK archive verifier and immutable release/receipt owners |
| `cargo test --locked -p auctioneer-cli --bin auctioneer-cli qualification::harness::native::system::tests::` | 49 passed, including source mutation/deletion/restoration, untracked/ignored replacement, symlink and legacy-root controls |
| `cargo test --locked -p auctioneer-adapter-fastly --test manifest_health_stores --test manifest_usersync_cookie_keys` | 4 host tests passed; 1 real guest case remains ignored for its existing Viceroy CI parent |
| `cargo test --locked -p auctioneer-cli --test qualification_harness` | 8 passed |
| `cargo test --locked -p auctioneer-provider --test test_isolation` | 20 passed |
| `cargo clippy --locked -p auctioneer-cli --bin auctioneer-cli --tests -- -D warnings` | Passed, including cfg(test); no lint suppression added |
| `cargo fmt --all -- --check` | Passed |
| Disposable execution of the actual measure-package.sh | Valid package passed; manifest mismatch, extra/duplicate member and symlink packages refused; package input bytes preserved |
| Current documentation/canonical-input validation | Local links, exact baseline-manifest transformation, unchanged central inputs and coordinated nested CI paths passed |

The SDK controls separately cover untyped and direct typed provision, dry-run
no-write behavior, repeated idempotence, typed push/diff, independently fixed
envelope digest, equal/changed diff exits, required-secret/path refusals, operator
comments/content, health/keyring env arrays and externally managed file tables.
Nonempty synthetic typed-secret metadata exercises the actual secret-merge branch.
Children have cleared environments and sentinel-only PATH; provider shell-outs fail.

The version-only query was first demonstrated with an empty-source disposable
workspace under the worktree-selected tool context. Both ordinary and configured
build.rustc queries observed the final explicit bin/profile/target invocation,
reported the selected release and emitted no WASM. A separate actual adapter query
and build then demonstrated the accepted executable/filenames/profile shape on
the selected compiler. Actual copied WASM SHA-256:
`868b27a128820eafd951252d7501dc53724f05f3bd13bfaf8513c0ea2ee1bb44`.
This is compilation/helper evidence, not a package-size or guest-runtime result.

Development failures remain recorded: the first private-Git disposable fixture
lacked its own workspace boundary; its corrected older-tool-context query is
behavior evidence only. The selected-release repeat is separate. The first
provider run passed 119 and failed one new test's incorrect explicit absence-row
expectation; the existing no-row representation and observable reappearance
refusal are preserved. Initial strict Clippy findings were corrected through
owner-local test helpers/import/result conventions, without changing assertions,
workloads, caps or oracles. Final CLI/native controls and strict Clippy passed again.

## Hosted acceptance remains separate

The existing Fastly workflow now runs the actual vendor command:
`fastly compute build --dir crates/auctioneer-adapter-fastly --package-name auctioneer`.
Measurement and upload both use
`crates/auctioneer-adapter-fastly/pkg/auctioneer.tar.gz`. Measurement also inspects
actual package membership and canonical manifest/output bytes. The original size
ceiling, timeout, exact library-test guest, logging sequence and real Viceroy
health controls are unchanged.

No local Fastly CLI invocation, including help, was made. This checkpoint does not
claim the relocated Other vendor build, annotation output, package measurement,
real guest execution, complete qualification or the current-head hosted matrix
has passed. Those existing CI/current-head owners must execute and be inspected.
No check dismissal, merge, deployment, issue closure or public review is authorized
by this local checkpoint. Frozen packets and prior captures retain their bytes.
