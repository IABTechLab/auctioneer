# Provider Policy Native Layout Capture

Recorded 2026-12-19 UTC for [PR #287](https://github.com/IABTechLab/auctioneer/pull/287).
This is a compiler-layout witness, not runtime module activation, complete
resource qualification, or evidence of guest or macOS fit.

## Review Repair macOS Capture, 2026-12-31

The maintainer explicitly approved one new isolated compile-only macOS
capture after the review repairs. Exactly one default core-library Cargo
compilation and its DWARF read ran at clean head
`79150f2975146a858b3557a2fca724a7fbbde376`, tree
`993cb7b1ddf7e6ee0cd5ed481af16e2a995720d3`. It reused the existing target
directory. No local tests, Clippy, source proofs or mutations ran.

Rust 1.98.1, compiler commit
`48a229ceaefd4985c50990b14116b6d856af0985`, LLVM 22.1.8 and Apple
dwarfdump 21.0.0 match the earlier approved procedure. Host and target are
`aarch64-apple-darwin`; lock SHA-256 is
`0c3f47de68079af9ed621dc3f27003586f797b93eff07dc85f79917bc7c14fad`.
The sanitized commands are the approved `cargo rustc --locked --offline
-p auctioneer-core --lib --message-format=json-render-diagnostics --
-C debuginfo=2` and `xcrun dwarfdump --debug-info
CARGO_REPORTED_CORE_ARCHIVE`, with the inherited flag/target overrides
cleared and dependency dev debuginfo 0 as documented below.

Cargo reported one unique selected core-library artifact with empty
features, opt-level 0, profile debuginfo 0, debug assertions and overflow
checks enabled, `test: false` and `fresh: false`. Only that selected library
received `-C debuginfo=2`. The Cargo-reported archive SHA-256 is
`efd183a5b547c3a4ecbadbf4004bd51cb1b90cb9fb256b67add095ebb2ad9edb`.
Compilation and the reader both exited 0; reader stderr was empty. The
ordinary GVL deleted-vendor warnings are not warning-free lint evidence.

```text
Compile-only Cargo exit: 0
DWARF records retained for independent type/owner inspection.
MacOS layout capture complete; no tests, Clippy or proofs executed.
```

| Independent compiler owner | Byte size | Alignment | DIE |
| --- | ---: | ---: | --- |
| HTTP `auction_inner::{async_fn_env#0}` | 15,632 | 8 | `0x0001493f` |
| `PreparedState` | 4,024 | 8 | `0x000156ea` |
| `FundedFailure` | 1,040 | 8 | `0x000159db` |
| `ArcInner<AuctionBudget>` | 32 | 8 | `0x000204e8` |

The fully qualified boxed HTTP coroutine pointer at `0x00022a36` refers
to DIE `0x0001493f`, distinguishing this owner from the separate wrapper
or a closure environment. The recorded hexadecimal sizes are `0x3d10`,
`0x0fb8`, `0x0410` and `0x20`, respectively. No failed assertion or
production cost getter supplies these leaves, and agreement with GNU is
not their source.

Together with the unchanged 256-byte refusal-body bound, the exact owner
sum is `15_632 + 4_024 + 1_040 + 32 + 256 = 20_984`. The unchanged
audit/scope and wire terms give `800 + 32 + 20_984 = 21_816`. Only the
three macOS literal future leaves are refreshed. Other terms, equations,
unwitnessed-target branches, workload, limits and reservations remain
unchanged. This default-feature witness does not execute the macOS test
assertions or prove physical fit, module qualification or other feature
graphs. Current-head hosted verification and independent review remain
required.

## Review Repair Capture, 2026-12-30

The temporary compiler-only step in the existing CLI job
[163092260229](https://github.com/IABTechLab/auctioneer/actions/runs/52698560698/job/163092260229)
completed at head `d6a34d72dcd9d39c4afc997b95a92e429f4ffdd5`.
Its synthetic checkout `a32a92cadeba2447baf6639c245a71f75a8d6f45`
and that head share tree `bd66332c204ecee95e37e8d4273c7a1df3ca068a`.
The compiler is Rust 1.98.1, commit
`48a229ceaefd4985c50990b14116b6d856af0985`, LLVM 22.1.8,
on `x86_64-unknown-linux-gnu`; the reader is GNU readelf 2.46.
Lock SHA-256 remains
`0c3f47de68079af9ed621dc3f27003586f797b93eff07dc85f79917bc7c14fad`.
Both selected libraries report empty features, opt-level 0, profile
debuginfo 0, enabled debug assertions and overflow checks, `test: false`
and `fresh: false`. Only the selected library receives `-C debuginfo=2`.

The unique Cargo-reported core archive SHA-256 is
`d48a528d57fbf3dba9ae93d2e75e006be8266922542d97445391476d6ed22f9e`.
The HTTP `auction_inner` namespace at `0x4097c` contains coroutine
DIE `0x40981`, whose size at `0x40986` is 15,632 bytes and alignment
at `0x40988` is 8. Other qualified coroutine records agree; the separate
wrapper and closure environments are not this owner. `PreparedState`
at `0x264a` reports 4,024/8; `FundedFailure` at `0x25a9` reports
1,040/8; budget `ArcInner` at `0x79a3c` reports 32/8; and
`PreparedModules` at `0x2605` reports 96/8.

The separate openrtb archive SHA-256 is
`127e995ce77ecf46d9e6c7239efc233c93ac03f2bc1231e23d002084cff7606e`.
Its `IpNetwork` DIE `0x11952` reports 18 bytes/alignment 1, repeated at
`0x150`. Both readers emitted no diagnostics. The complete log contains
the final marker:

```text
Layout capture complete; all existing exact layout assertions still apply.
```

The unchanged 256-byte refusal-body term gives
`15_632 + 4_024 + 1_040 + 32 + 256 = 20_984`; unchanged audit/scope
and wire terms yield `800 + 32 + 20_984 = 21_816`. Refresh only the GNU
literal leaf in the existing CLI/Axum oracles. Preserve the independent
macOS and other-target branches pending their own witness; this capture
does not establish their layout, any feature graph's fit, or module
qualification. No production demand getter or failed assertion supplies a
leaf. Workload, ceilings, reservations and every equation remain unchanged.

The later CLI test failure is not a passing job. The temporary step/script
are removed after recording these compiler facts; all exact assertions and
the unchanged full hosted matrix must pass on the fixing head. Later
test/recipe/documentation repairs do not change the captured production
implementation, but are not claimed to reproduce its archive bytes.

## Live Owner Capture, 2026-12-29

The existing hosted CLI job
[162801982660](https://github.com/IABTechLab/auctioneer/actions/runs/52611263125/job/162801982660)
completed its temporary independent capture at head
`979b8da1`. Its synthetic checkout
`fb23a07f5f190cb55f1f9497208fb65a43b24129` and that head share tree
`64605fe852296f7443b8208e25e536d922aeb869`.
Rust 1.98.1, compiler commit
`48a229ceaefd4985c50990b14116b6d856af0985`, LLVM 22.1.8,
GNU readelf 2.46 and lock SHA-256
`0c3f47de68079af9ed621dc3f27003586f797b93eff07dc85f79917bc7c14fad`
are unchanged. Both selected default-feature libraries report opt-level 0,
profile debuginfo 0, debug assertions/overflow checks enabled, `test: false`
and `fresh: false`; each selected library alone receives `-C debuginfo=2`.

The unique Cargo-reported core archive SHA-256 is
`f6b2bab590a8d859aab75c639311d58935908732e84cbf999a66d15bea12e29a`.
Its HTTP `auction_inner` coroutine DIE `0x5a067` reports 15,600 bytes at
`0x5a06c`, alignment 8 at `0x5a06e`. `PreparedState` at `0x264b`
reports 4,024 bytes/alignment 8, `PreparedModules` at `0x2606` reports
96/8, `FundedFailure` at `0x25aa` reports 1,040/8, and
`ArcInner<AuctionBudget>` at `0x788d8` reports 32/8. Repeated owner records
agree. The separate wrapper or a closure environment is not the HTTP future.

The same temporary step compiles the actual owning `auctioneer-openrtb`
library with the same metadata override. Its archive SHA-256 is
`289bb7ff13dd10460bfe67b27bd888ed3b4b36da3f8f4793d449c56a708d32c5`.
`ipnetwork` 0.21.1's `IpNetwork` reports **18 bytes, alignment 1**, at
DIE `0x11952` (name `0x11953`, size `0x11957`, alignment `0x11959`),
independently repeated at `0x150` (name `0x151`). This supplies the GNU fixture's previously missing private-type
operand, not an inferred mirror or a qualification for another target.
Both readers emitted no diagnostics and the output includes the final
`Layout capture complete; all existing exact layout assertions still apply.`
marker. The later CLI assertion failure is not the source of these leaves or
a passing job.

Under the maintainer's separate compile-only exception, one local invocation
captured clean head `f8405f83305bc0f44d9bd85e4f9fbd1a44e8675a`, tree
`b15d295e6eee0e4271a237587811bc07913c60c1`, on
`aarch64-apple-darwin`. It used the existing target directory, the same
compiler/lock/profile metadata, and the earlier documented sanitized command;
no local test, Clippy, source proof or mutation ran. Apple dwarfdump 21.0.0
read the unique core archive
`12aef98cea5554e694d7e8f666788e3b5525a33f257421fa88e1fe3447e3088d`.
Compilation and reading exited 0, reader stderr was empty, and the capture
completion marker was printed. The ordinary GVL deleted-vendor build warnings
do not make this a warning-free lint result.

The macOS HTTP coroutine at `0x00014818` reports `0x3cf0` bytes/alignment 8;
the fully qualified boxed HTTP pointer at `0x0002286f` points to that DIE.
`PreparedState` at `0x000155c3` reports `0x0fb8`, `PreparedModules` at
`0x0001565b` reports `0x60`, `FundedFailure` at `0x000158b4` reports
`0x0410`, and the budget `ArcInner` at `0x00020321` reports `0x20`, all
aligned to 8. These independently agree with the GNU owner leaves, not by
copying a failed assertion or a production cost getter.

| Owner | GNU Bytes/Alignment | macOS Bytes/Alignment |
| --- | ---: | ---: |
| HTTP future | 15,600 / 8 | 15,600 / 8 |
| Prepared state | 4,024 / 8 | 4,024 / 8 |
| Funded failure | 1,040 / 8 | 1,040 / 8 |
| Shared auction ledger | 32 / 8 | 32 / 8 |
| Module-state pointee (separate Context owner) | 96 / 8 | 96 / 8 |

The unchanged independent 256-byte refusal-body term gives the exact owner
sum `15_600 + 4_024 + 1_040 + 32 + 256 = 20_952`. The unchanged 800-byte
audit/scope and 32-byte wire terms yield **21,784 bytes**. Refresh only the
GNU/macOS owner leaves in existing exact assertions; preserve every other
term, the two-auction equations, workload caps, headroom and separate
unwitnessed-target branches. `PreparedModules` and the new General-plan
heap pointee belong to the complete module Context qualification, not an
extra unqualified frame allowance. Default-feature native layouts do not
establish physical fit, fixture storage completeness, other feature graphs
or guest readiness. Current-head hosted assertions, complete fixture/source
acceptance and downstream qualification gates remain mandatory. Remove the
temporary hosted capture after recording the witness.

## Checked General Plan Capture, 2026-12-29

The temporary capture in the existing CLI job
[162193206428](https://github.com/IABTechLab/auctioneer/actions/runs/52431853192/job/162193206428)
completed at PR head `b1a4056ef5ee04d3427e01491bd2ddd290ef5688`.
Its synthetic checkout `968143aec7f70a0f5f8134de7fc155a00ea3b25b`
has parents main `898320adf12acb6efd6da4e41196749dbedaf295` and that
head. Both checkout and head have tree
`54a160c3737d5fd014ef188f77e0983667c051bf`.

Compiler Rust 1.98.1, commit
`48a229ceaefd4985c50990b14116b6d856af0985`, host
`x86_64-unknown-linux-gnu`, LLVM 22.1.8, GNU readelf 2.46 and lock
SHA-256 `0c3f47de68079af9ed621dc3f27003586f797b93eff07dc85f79917bc7c14fad`
match the preceding capture. Cargo reports empty core features, opt-level 0,
profile debuginfo 0, enabled debug assertions/overflow checks, `test: false`
and `fresh: false`. The selected library again has the explicit
`-C debuginfo=2` override; dependency and serving profiles are unchanged.
The unique Cargo-reported core archive SHA-256 is
`0a147e7d4a0f10714864cde20b65925bc11ea8424191037455596d032f8583c6`.

| Compiler owner | Byte size | Alignment |
| --- | ---: | ---: |
| HTTP `handlers::auction::auction_inner::{async_fn_env#0}` | 14,480 | 8 |
| `auction::operation::PreparedState` | 4,128 | 8 |
| `auction::result::FundedFailure` | 1,040 | 8 |
| `ArcInner<auctioneer_runtime::auction_budget::AuctionBudget>` | 32 | 8 |

The HTTP namespace at `0x5de0e` contains coroutine DIE `0x5de13`, size
`0x5de18` and alignment `0x5de1a`. `PreparedState` is at `0x2aea`, size
`0x2aef` and alignment `0x2af2`; its repeated declaration at `0x6352f`
agrees. `FundedFailure` is at `0x63200`, size `0x63205` and alignment
`0x63208`. The budget `ArcInner` is at `0x74e20`, size `0x74e25` and
alignment `0x74e27`.

GitHub's default running-job log response was partial. An explicit full-range
read retrieved all 2,876,013 bytes, including exactly one capture completion
marker and no reader-diagnostic refusal. The capture step separately reports
success. The later CLI resource test failed on its old owner expectation:
`test result: FAILED. 12 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 39.02s`.
That failure is not a passing job or the source of any layout leaf above.

Keep the independent 256-byte refusal-body source bound: the owner sum is
`14_480 + 4_128 + 1_040 + 32 + 256 = 19_936`, and the unchanged audit/scope
and wire-shape terms give `800 + 32 + 19_936 = 20_768`. Refresh only the
GNU/Linux literal leaves in the existing CLI and Axum assertions. Preserve
their equations, every other term, all workload limits and the separate
macOS/other-target oracles. Those targets require their own authorized
witnesses; GNU values do not establish their layouts.

The temporary capture script/step is removed after this record. The fixing
head still requires all existing exact assertions and the full hosted matrix;
this default-library capture certifies neither module execution, physical
storage adequacy nor all adapter/feature graphs.

## Late Snapshot Capture, 2026-12-28

The existing CLI job
[161969723131](https://github.com/IABTechLab/auctioneer/actions/runs/52365958731/job/161969723131)
completed the temporary independent capture at head
`350a630038d54cde01ef8860a54b3586ace75899`. Its synthetic checkout
`efc524dcf22b0b0fcf44517ccd5e47844bb34f00` has parents main
`898320adf12acb6efd6da4e41196749dbedaf295` and that PR head; checkout and
head share tree `5a24c863b53646c7d1fac0d5c54f1a9c5c8c0152`.

The compiler is Rust 1.98.1, commit
`48a229ceaefd4985c50990b14116b6d856af0985`, host
`x86_64-unknown-linux-gnu`, LLVM 22.1.8; the reader is GNU readelf 2.46.
The lock SHA-256 remains
`0c3f47de68079af9ed621dc3f27003586f797b93eff07dc85f79917bc7c14fad`.
Cargo reports empty core features, opt-level 0, profile debuginfo 0,
debug assertions and overflow checks enabled, `test: false`, and
`fresh: false`. The command explicitly overrides the selected library with
`-C debuginfo=2`; it does not change the dependency profile or serving build.
The unique Cargo-reported core archive SHA-256 is
`cef85bbbb6d3152ece9e52f95bf7ec715d8dbc6cc2f022b06469bca2fa0d4074`.

| Compiler owner | Byte size | Alignment |
| --- | ---: | ---: |
| HTTP `handlers::auction::auction_inner::{async_fn_env#0}` | 14,480 | 8 |
| `auction::operation::PreparedState` | 4,008 | 8 |
| `auction::result::FundedFailure` | 1,040 | 8 |
| `ArcInner<auctioneer_runtime::auction_budget::AuctionBudget>` | 32 | 8 |

The HTTP `auction_inner` namespace at `0x5664f` contains coroutine DIE
`0x56654`, with size at `0x56659` and alignment at `0x5665b`. This is not
the separate `__auction_inner` wrapper, whose coroutine is 4,176 bytes.
`PreparedState` is at `0x2aea` (size `0x2aef`, alignment `0x2af2`),
`FundedFailure` at `0x5a61b` (size `0x5a620`, alignment `0x5a623`), and
the budget `ArcInner` at `0x74a52` (size `0x74a57`, alignment `0x74a59`).
The complete retrieved output includes the capture completion marker, and
the script rejects reader diagnostics before emitting any record. The later
CLI test step was cancelled by the fixing push; this is a completed compiler
witness, not a passing whole job or suite.

Keep the independent 256-byte refusal-body source bound, so the owner sum is
`14_480 + 4_008 + 1_040 + 32 + 256 = 19_816`; the unchanged audit/scope and
wire-shape terms yield `800 + 32 + 19_816 = 20_648`. Only the GNU/Linux
leaf oracles use this capture. The separate macOS expectations are unchanged
pending their own authorized witness. No production cost getter, failed
assertion's total or inferred delta supplies these expectations. The existing
two-auction Axum equations and every other term remain unchanged.

The temporary capture script and step are removed after this record. All
existing exact assertions, feature lanes and source/adapter checks must still
run at the fixing head. This default-library layout witness does not qualify
module funding, physical adequacy, guest readiness or all feature graphs.

## Identity

The temporary capture ran in the existing CLI job
[155693155492](https://github.com/IABTechLab/auctioneer/actions/runs/50458709353/job/155693155492).
Its checkout was the synthetic merge
`2dbffb5b92852606c0535f99c4378ec54257c2d1`, whose tree
`b1e7932d20a6e64a9260a791b2e4f6d9dd4d9886` is identical to PR head
`d255208fca8b1f4281fde6ea950e175b5b222316`. The merge parents were main
`5ef23969aa82c5d66d987a64e0b72ec7a30661b1` and that PR head.

- Compiler: Rust 1.98.1, commit `48a229ceaefd4985c50990b14116b6d856af0985`.
- Host: `x86_64-unknown-linux-gnu`; LLVM 22.1.8.
- Reader: GNU readelf, Ubuntu Binutils 2.46.
- Lock SHA-256: `0c3f47de68079af9ed621dc3f27003586f797b93eff07dc85f79917bc7c14fad`.
- Default core features: empty. Cargo reported a fresh compilation
  (`fresh: false`), unoptimized dev profile, debug assertions and overflow
  checks enabled, and a non-test library. Cargo's profile reports debuginfo 0;
  the selected-library override below is recorded separately.
- Explicit selected-library compiler argument: `-C debuginfo=2`. Dependencies
  retain the workflow's existing profile. This metadata capture does not
  change the source, production charge function, serving build or test oracle.

The archive came from the unique core-library `compiler-artifact` message,
not a glob. Its SHA-256 was
`7407c45d9b31c67f2c7dcd3c0192b83d9b68f90f394ce95fed671705545988d4`.

## Independent Owner Records

The reader inspected compiler-emitted DWARF directly, without calling
`construction_costs()`, `execution_frame_bytes()` or their test helpers.

| Compiler owner | Byte size | Alignment |
| --- | ---: | ---: |
| `auctioneer_core::handlers::auction::auction_inner::{async_fn_env#0}` | 14,936 | 8 |
| `auctioneer_core::auction::operation::PreparedState` | 4,008 | 8 |
| `auctioneer_core::auction::result::FundedFailure` | 1,040 | 8 |
| `ArcInner<auctioneer_runtime::auction_budget::AuctionBudget>` | 32 | 8 |
| Concrete `Option<ModulePolicy<SettingsMap, SettingsMap, SettingsMap>>` | 176 | 8 |

For example, the default archive reports the `auction_inner` namespace at
DIE `0x4281a`, its child coroutine structure at `0x4281f`, byte size
14,936 at `0x42824`, and alignment 8 at `0x42826`. This is not the separate
`__auction_inner` wrapper, whose emitted size is 4,168. The fully qualified
`Box<auctioneer_core::handlers::auction::auction_inner::{async_fn_env#0}, ...>`
record points to that same `0x4281f` coroutine DIE.

The preserved refusal-body bound is 256 bytes; it is a source bound, not a
DWARF observation. The exact independent owner sum is therefore
`14_936 + 4_008 + 1_040 + 32 + 256 = 20_272`. Adding the existing, unchanged
800-byte audit/scope term and 32-byte wire-shape term gives **21,104 bytes**.
The production CLI had independently reported 21,104 while the old oracle
expected 20,576; that observation alone was not used to choose the new value.

The [earlier owner record](edgezero-v1-implementation-20261214.md#independent-native-layout-correspondence)
reported a 14,408-byte future. The difference is 528 bytes in the whole
coroutine. This record does not infer three simultaneously resident policy
copies, attribute every padding byte, or rewrite the historical record.

The Axum row admits two concurrent auctions. Its independent budget tests use
the same compiler owner leaves once in each per-auction privacy/frame charge
and twice in the isolate total; margin subtracts that two-auction contribution.
The 512-node reference uses the same owners, so the selected-minus-reference
node-growth assertions are unchanged. No production cost getter supplies an
expected owner size, and no workload cap, ceiling or reservation changes.
The fresh native evidence producer also runs the exact Axum headroom test;
its successful rerun remains required in addition to these unit assertions.
The witness's empty core feature set is not the complete Axum/CLI test feature
graph: those graphs also enable test-support, and Axum enables insecure-bidders.
The literal leaf expectations are independent controls, not a claim that this
capture alone qualifies every feature graph. Current-head exact assertions and
all existing feature/proof owners remain mandatory.

## Reproduction And Limits

The executed commands selected only the core library and its archive:

```sh
cargo rustc --locked --offline -p auctioneer-core --lib \
  --message-format=json-render-diagnostics -- -C debuginfo=2
readelf --debug-dump=info --wide CARGO_REPORTED_CORE_ARCHIVE
```

A second capture enabled `test-support`; its archive SHA-256 was
`724e9eea72db3b9ec56f2885dfaf498f2931cbf15464484b2845eeb06cf69852`.
Readelf reported an unsupported relocation type 17 in that second archive.
It is not used as a clean independent witness or as a substitute for the
warning-free default archive's owner records.

The GNU Linux witness does not establish a musl, macOS or guest coroutine
layout. The test oracle's refreshed branch requires x86_64, Linux and GNU;
other branches retain their earlier expectations pending their own witnesses.
Guest CLI rows remain explicitly labeled native substitutions.
The existing macOS-only exact owner assertion still requires its own updated
compiler witness; no assertion is removed or relaxed here. All existing
runtime, feature, strict-fit and resource tests remain mandatory hosted checks.
The temporary diagnostic adds no permanent CI job or test target.

## Required Timing Fields Capture

The no-default timing objects add inline policy storage. A second independent
capture ran in the existing CLI owner
[155733672528](https://github.com/IABTechLab/auctioneer/actions/runs/50471558238/job/155733672528)
at PR head `343807515fc207ee491aadbc2e6a48ec794cadba`. Its synthetic checkout
`8bbf7169498ded4742303f73381502131660ff00` has parents main
`5ef23969aa82c5d66d987a64e0b72ec7a30661b1` and that head. Checkout and PR head
share tree `d4701061380c22ea8a4442de8ed465066de1f807`.

Compiler, host, reader, lock hash and selected-library `-C debuginfo=2` argument
are unchanged from the first capture. Cargo again reports empty core features,
opt-level 0, debug assertions and overflow checks enabled, a non-test library,
profile debuginfo 0, and `fresh: false`. The single Cargo-reported core archive
has SHA-256
`e4c8dfd80ad82a5d3567d3f3857f2f738a891f6b45643d13e3242afa1762c12e`.

The retrieved log snapshot ends during DWARF output, without the script's
completion marker; the job API separately reports the capture step successful.
The following records are visible and independently cross-checked. This is not
a complete-output warning audit, unified-feature witness or adapter fit proof.

| Compiler owner | Byte size | Alignment |
| --- | ---: | ---: |
| Qualified HTTP `auction_inner::{async_fn_env#0}` | 15,056 | 8 |
| `PreparedState` | 4,008 | 8 |
| `FundedFailure` | 1,040 | 8 |
| `ArcInner<AuctionBudget>` | 32 | 8 |
| Concrete `ModulePolicy` and `Option<ModulePolicy>` | 216 | 8 |
| `ModuleRequestTiming` | 16 | 8 |
| `ModuleAnalyticsTiming` | 8 | 8 |
| `Option<ModuleRequestTiming>` | 24 | 8 |
| `Option<ModuleAnalyticsTiming>` | 16 | 8 |

For example, `handlers::auction::auction_inner` contains coroutine DIE
`0x4c840`, with size 15,056 at `0x4c845` and alignment 8 at `0x4c847`.
Another qualified coroutine at `0x8e6e` reports the same size/alignment;
the fully qualified boxed HTTP future points to that DIE. This is not the
separate 4,168-byte `__auction_inner` wrapper. Five visible coroutine records
agree; the other visible owner records also agree across compilation units.

Keeping the independent 256-byte refusal-body source bound, the owner sum is
`15_056 + 4_008 + 1_040 + 32 + 256 = 20_392`; the unchanged audit/scope and
wire-shape terms give `800 + 32 + 20_392 = 21_224`. The GNU test oracles use
those leaves, not a failing total's difference or a production cost getter.
Concurrency and every other equation term remain unchanged.

After this capture, `modules.rs` moves byte-identically to `modules/mod.rs`,
and the three positive validator bounds acquire explicit `u64` suffixes.
These preserve public paths, model fields and bound values; this record still
identifies the captured tree, not the later tree's emitted artifact. Exact
post-repair hosted assertions remain required to check correspondence. The
temporary diagnostic is removed; all earlier target/feature limitations and
the pending macOS witness remain explicit.

## Out-Of-Line Module Policy Capture

Recorded 2026-12-21 UTC after the approved `Option<Box<Modules>>` cutover.
The temporary capture ran in the existing CLI job
[156580503901](https://github.com/IABTechLab/auctioneer/actions/runs/50742386564/job/156580503901).
PR head `b6719fa9526d401ad46096864fd7a9f04996b457` and synthetic checkout
`7698bd6e937113bebd96475e2524039fe428925c` share tree
`ac4817fce6b58e718072612fe3a9d8720c7f3d4a`. Compiler, GNU host, reader,
lock hash and selected-library override are unchanged from the captures above.
Cargo again reports empty core features, opt-level 0, profile debuginfo 0,
debug assertions and overflow checks enabled, a non-test library and
`fresh: false`.

The unique Cargo-reported archive has SHA-256
`af1bfa3bb945786d1b226db2e735a071ef262da1f17506ebdadf16510cc806ed`.
The job API reports the capture step successful. The retrieved live log
snapshot ends during DWARF output, without the completion marker; it is not
a complete-output audit. The capture refuses reader diagnostics before
printing any records. These visible records provide the independent leaves:

| Compiler owner | Byte size | Alignment |
| --- | ---: | ---: |
| Qualified HTTP `auction_inner::{async_fn_env#0}` | 14,432 | 8 |
| `PreparedState` | 4,008 | 8 |
| `FundedFailure` | 1,040 | 8 |
| `ArcInner<AuctionBudget>` | 32 | 8 |
| Concrete `OperatorPolicy` | 1,048 | 8 |
| Concrete module-policy pointee | 216 | 8 |
| Concrete `Option<Box<ModulePolicy>>` | 8 | 8 |

For example, the `handlers::auction::auction_inner` linkage record at
DIE `0x10950` refers to coroutine DIE `0xe803`; its name is at
`0xe804`, byte size 14,432 at `0xe808`, and alignment 8 at `0xe80a`.
Five visible coroutine structure records agree. This is not the unrelated
`__auction_inner` wrapper or a result inferred from a failed budget test.
The module-policy pointee at DIE `0x67c72` reports 216 bytes at
`0x67c77`; the optional Box at `0x53c4b` reports 8 bytes at
`0x53c50`. Both retain alignment 8.

With the unchanged independent 256-byte refusal-body bound, the exact
owner sum is `14_432 + 4_008 + 1_040 + 32 + 256 = 19_768`.
The unchanged audit/scope and wire-shape terms give
`800 + 32 + 19_768 = 20_600`. Only the two GNU/Linux owner-leaf
oracles are refreshed from those records. This does not attribute the
coroutine's padding or infer a count of simultaneously resident policies.

The 216-byte pointee remains typed-config parse/retention storage; moving
the Box does not transfer that charge into an unaccounted owner. Existing
allocator controls exercise omission, pointee retention/drop, successful
replacement overlap, preserved ownership on failed replacement and combined
production extraction/refusal funding. Those observations do not establish
a complete source upper bound, expanded-settings funding or activation.
No workload cap, ceiling, reservation or accounting equation changes.

The temporary diagnostic is removed after this capture. Actual current-head
tests must still verify correspondence in each existing feature graph.
The earlier GNU-only and incomplete-output limitations remain, and the
separate macOS witness is still pending explicit permission. No other target
inherits this GNU observation, and no existing exact assertion is removed.

Final-log follow-up, 2026-12-21: the completed log for the same
`156580503901` capture was retrieved again. It confirms the recorded
checkout/tree, compiler, lock and archive identities and includes:

```text
Layout capture complete; all existing exact layout assertions still apply.
```

The earlier incomplete-output caveat describes the initial live snapshot,
not this later complete capture. The final marker follows the script's
reader-diagnostic refusal. This closes the log-completeness question for
that GNU witness only; it does not expand its feature/target coverage,
qualify module activation or replace the pending macOS witness.

## Approved Compile-Only macOS Capture

Recorded 2026-12-21 after direct maintainer confirmation of the narrow
local-Cargo exception. Exactly one Cargo invocation compiled the default
core library; no local tests, Clippy, source proofs or mutations ran.
This closes the previously pending macOS layout witness, not adapter fit,
module activation or a macOS test-suite result.

The captured clean head is
`e99327d5d49e8e0d221407acea7508ff11f7a271`, tree
`4e4d782ad2dbc1dcf94f1b62a720334470302238`. The selected archive came
from the unique core-library Cargo `compiler-artifact` message, not a glob.

- Compiler: Rust 1.98.1, commit
  `48a229ceaefd4985c50990b14116b6d856af0985`; LLVM 22.1.8.
- Host/target: `aarch64-apple-darwin`.
- Reader: Apple `dwarfdump`, Apple LLVM 21.0.0.
- Lock SHA-256:
  `0c3f47de68079af9ed621dc3f27003586f797b93eff07dc85f79917bc7c14fad`.
- Core archive SHA-256:
  `a03ef7fe3b71b95277e4e22d97c2688d3a6c0b53c874ff5e2bea8c3b452dcf0f`.
- Empty core features; opt-level 0; profile debuginfo 0; debug assertions and
  overflow checks enabled; non-test library; `fresh: false`.
- Dependencies used `CARGO_PROFILE_DEV_DEBUG=0`; the selected library alone
  received `-C debuginfo=2`. Inherited compiler flag/target overrides were
  cleared. The new target directory belongs to this capture's worktree.

Sanitized executed commands (worktree-relative output and Cargo-reported
archive placeholders replace private absolute paths):

```sh
env -u RUSTFLAGS -u CARGO_ENCODED_RUSTFLAGS -u CARGO_BUILD_RUSTFLAGS \
  -u CARGO_BUILD_TARGET CARGO_PROFILE_DEV_DEBUG=0 CARGO_TARGET_DIR=target \
  rustup run 1.98.1 cargo rustc --locked --offline -p auctioneer-core --lib \
  --message-format=json-render-diagnostics -- -C debuginfo=2
xcrun dwarfdump --debug-info CARGO_REPORTED_CORE_ARCHIVE
```

The compilation and reader both exited 0; reader stderr was empty. Actual
completion output follows. The build emitted its GVL deleted-vendor data
warnings; this capture is not warning-free lint verification.

```text
Compile-only Cargo exit: 0
DWARF records retained for independent type/owner inspection.
MacOS layout capture complete; no tests, Clippy or proofs executed.
```

| Independent compiler owner | Byte size | Alignment |
| --- | ---: | ---: |
| Qualified HTTP `auction_inner::{async_fn_env#0}` | 14,432 | 8 |
| `PreparedState` | 4,008 | 8 |
| `FundedFailure` | 1,040 | 8 |
| `ArcInner<AuctionBudget>` | 32 | 8 |
| Concrete module-policy pointee | 216 | 8 |
| Concrete `Option<Box<ModulePolicy>>` | 8 | 8 |

The coroutine structure at DIE `0x0001360b` reports `0x3860`
bytes and alignment 8. The fully qualified boxed HTTP coroutine at
`0x0001f56a` points to that DIE, distinguishing it from another
`auction_inner` or wrapper. `PreparedState` at `0x0001439d`
reports `0x0fa8`, `FundedFailure` at `0x0001454f` reports
`0x0410`, and `ArcInner<AuctionBudget>` at `0x0001d27f`
reports `0x20`. All have alignment 8. The module pointee at
`0x0000aca0` reports `0xd8`, and its optional Box at
`0x000061b1` reports `0x08`, both aligned to 8.

With the unchanged independent 256-byte refusal-body source bound, the
owner sum is `14_432 + 4_008 + 1_040 + 32 + 256 = 19_768`.
The unchanged 800/32 audit/wire terms give 20,600. The macOS values happen
to agree with the GNU capture, but are independently witnessed, not copied
from that target, inferred from three pointers or fitted to a failed total.
The three macOS exact expectations now use these leaves. GNU and macOS
have separate target branches; aarch64 Linux, musl and other unwitnessed
targets retain their prior explicitly unwitnessed branch.

No production cost getter supplied an expected value. This default-feature
capture does not prove other feature graphs, physical fit, allocation upper
bounds or execution of the cfg(test) assertions. Those assertions were not
run locally. All applicable hosted checks and the remaining independent
review/qualification gates remain required.

## Accepted Resource Owner Capture

Recorded 2026-12-28 under the maintainer's second narrowly scoped permission
for the existing isolated compile-only macOS capture. Exactly one default
core-library compilation and its DWARF read ran; no local tests, Clippy,
source proofs or mutations ran. This checks the layouts after adding the
boxed optional accepted resource owner to `AuctionResourceProfile`, not
physical qualification or runtime activation.

The clean captured head is
`ebf69da56a1fce330de8afffd5975d1bb2803333`, tree
`091dbd80b4db69f2d28852c7b35897eea0c57da6`.
Compiler, host/target, reader, lock digest and flags are unchanged from the
approved macOS procedure above. It reused the existing worktree's target
directory. Cargo reported empty core features, opt-level 0, profile debuginfo
0, debug assertions and overflow checks enabled, a non-test library and
`fresh: false`. Only the selected core library received `-C debuginfo=2`.
The unique Cargo-reported archive has SHA-256
`e23ca57882614756c81268c6becfeafa3ef41a1c91246f54a0e005d68ce34956`.

Compilation and reader both exited 0; reader stderr was empty:

```text
Compile-only Cargo exit: 0
DWARF records retained for independent type/owner inspection.
MacOS layout capture complete; no tests, Clippy or proofs executed.
```

The HTTP coroutine structure at DIE `0x0001369c` reports `0x3860`
bytes with alignment 8. The fully qualified HTTP boxed-coroutine pointer
at `0x0001f77e` points to that exact DIE, rather than the separate wrapper.
`PreparedState` at `0x0001443b` reports `0x0fa8`, `FundedFailure` at
`0x000145ed` reports `0x0410`, and `ArcInner<AuctionBudget>` at
`0x0001d479` reports `0x20`, all with alignment 8. Thus the independent
owner leaves remain 14,432/4,008/1,040/32 bytes. With the unchanged 256-byte
refusal-body bound, the exact owner sum remains 19,768 bytes. No expected
literal is changed or inferred from an assertion failure.

The new optional resource token's heap remains the separately funded setup
owner documented at its binding API; these unchanged inline owner leaves do
not make that heap free. This default-feature native witness does not prove
other feature graphs, guest layouts, allocation upper bounds or physical fit.
Current hosted assertions and all downstream qualification gates still apply.
