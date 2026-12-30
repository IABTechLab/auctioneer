# EdgeZero upgrade merged-tree native owner layout, 2026-12-30

Recorded 2026-12-30 UTC for [#284](https://github.com/IABTechLab/auctioneer/issues/284)
on PR #289, after merging its module-contract parent (#287) at
`8bd118c87b41fac4f7ab0f267ad65349ff7355ec` in branch commit
`da5529ed19d21cb8d26a42c06b9c72771e9c9476`. Neither earlier record describes
the merged tree. #287's
[live owner capture](provider-policy-layout-20261219.md#live-owner-capture-2026-12-29)
used Rust 1.98.1, and #289's
[previous merged-tree record](edgezero101-native-layout-20261229-gnu-merged.md)
predates #287's new owners. Both records, the
[GNU witness](edgezero101-native-layout-20261222-gnu.md) and the
[macOS witness](edgezero101-native-layout-20261221.md) keep their original
bytes, identities and target scopes.

## Hosted GNU capture

The temporary capture step in the existing CLI job
[163045838307](https://github.com/IABTechLab/auctioneer/actions/runs/52684363291/job/163045838307)
ran at PR head `fbd7a199228dc32cf3f162c94e1f8609b49897a2`. Its synthetic
checkout `e7fb7a653c850cf086670c834827e27d3abb7d39` has parents
`394ab40a8c9476bae0fda56852ab0435867b9b30` and that head. The first parent is
#287's own synthetic merge, whose tree
`ac761e48629379a4b60c9e4769d3cd525fc73df2` equals the tree of #287 head
`8bd118c8`. The checkout tree
`5470585deb7c5dfe9b5a062d8e07ad632e10e787` equals the PR head's tree, so the
branch carries exactly the measured source.

Compiler Rust 1.100.1, commit `20ddd01716a87c0fcf06ae4752d85a4abc15bcdf`,
host `x86_64-unknown-linux-gnu`, LLVM 23.1.5 and GNU readelf 2.46. Lock
SHA-256 `5eebc5c11f84b0885f83e222956d084930f6c442c532dc1c3545edf00b5634c2`.
For both selected libraries Cargo reports empty features, opt-level 0, profile
debuginfo 0, enabled debug assertions/overflow checks, `test: false` and
`fresh: false`. The capture adds `-C debuginfo=2` to each selected library
only. The unique Cargo-reported archive SHA-256 values are
`aa607458eded754ea9fa3470a42b5387da3f24d309148b3fdf9c0b733cd2596e` for
`auctioneer-core` and
`d43667fd561b124dc9ec6ae8f4a295e57720db909eaa09ecc0a3e53eeb45e9b2` for
`auctioneer-openrtb`.

| Compiler owner | Byte size | Alignment |
| --- | ---: | ---: |
| HTTP `handlers::auction::auction_inner::{async_fn_env#0}` | 15,392 | 8 |
| `PreparedState` | 4,024 | 8 |
| `PreparedModules` (separate Context owner) | 96 | 8 |
| `FundedFailure` | 1,040 | 8 |
| `ArcInner<auctioneer_runtime::auction_budget::AuctionBudget>` | 32 | 8 |
| `ipnetwork` 0.21.1 `IpNetwork` | 18 | 1 |

The first `auction_inner` namespace with a coroutine is at `0x3de17`; its
`{async_fn_env#0}` DIE `0x3de1c` reports the size at `0x3de21` and the
alignment at `0x3de23`. All six such coroutine records agree, and the
`auction_inner` subprogram whose linkage name names
`auctioneer_core::handlers::auction::auction_inner` returns an
`{async_fn_env#0}` type. Closure environments inside the namespace are not the
HTTP future. Every structure
record of the other core owners agrees: ten `PreparedState` (first `0x19ad`),
ten `PreparedModules` (first `0x1968`), ten `FundedFailure` (first `0x190c`)
and twelve budget `ArcInner` (first `0x78452`). `IpNetwork` is DIE `0x1260f`
(name `0x12610`, size `0x12614`, alignment `0x12616`), independently repeated
at `0xfc4d`.

GitHub returned no job log while the job ran. The read after completion
retrieved 349,210 bytes, including exactly one capture completion marker. The
script refuses on any reader diagnostic, and the step reports success. The
later CLI resource test failed on #287's Rust 1.98.1 expectation,
`left: Number(21576)`, `right: 21784`, with
`test result: FAILED. 12 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 20.54s`.
That failure is not a passing job or the source of any layout leaf above.

## Local macOS capture

The user approved one local compile-only capture. It ran on
`aarch64-apple-darwin` at the same head and tree, with no uncommitted or
untracked entries, in a new target directory. Rust 1.100.1 has the same commit
and LLVM 23.1.5; the reader is Apple LLVM `dwarfdump` 21.0.0; the lock SHA-256
is the same. The command was
`cargo +1.100.1 rustc --locked --offline -p auctioneer-core --lib --message-format=json-render-diagnostics -- -C debuginfo=2`.
Cargo reports empty features, opt-level 0, profile debuginfo 2 (the local
development profile; the hosted job reports 0), enabled debug
assertions/overflow checks, `test: false` and `fresh: false`. The unique core
archive SHA-256 is
`e6306e09ceb6e6e0f394d2fa8b8a8015df85bfbf9c32e813a01efbbc8f913c45`.
`dwarfdump --debug-info` exited 0 with empty stderr, and the capture printed
its completion marker. No test, Clippy or mutation ran as part of the capture.

In the first codegen unit the `auction_inner` namespace at `0x000015d6`
contains `{async_fn_env#0}` at `0x000015db`, size `0x3c20` (15,392) and
alignment 8; all eight coroutine records agree. Thirteen `PreparedState`
records report `0x0fb8` (4,024), fourteen `PreparedModules` records `0x60`
(96), thirteen `FundedFailure` records `0x0410` (1,040) and twenty-two budget
`ArcInner` records `0x20` (32), all aligned to 8. These agree with the GNU
owner leaves independently, not by copying the GNU values or a failed
assertion.

## Refreshed leaves

Keep the independent 256-byte refusal-body source bound. On both witnessed
targets the owner sum is `15_392 + 4_024 + 1_040 + 256 + 32 = 20_744`, and the
unchanged audit/scope and wire-shape terms give `800 + 32 + 20_744 = 21_576`.
Refresh only the GNU/Linux and macOS literal leaves in the existing CLI, Axum
and core assertions. Preserve their equations, every other term, all workload
limits and the separate unwitnessed-target oracles. `PreparedModules` stays
with the complete module Context qualification, not an extra frame allowance.

The GNU fixture binding keeps the 18-byte, alignment-1 `IpNetwork` leaf and
now names this capture's openrtb archive and tree. Its reviewed root lock is
the capture lock above, and the generated-settings compiler identity is the
Rust 1.100.1 release and commit above.

The temporary capture script and step are removed after this record. These
default-library captures certify neither module execution, physical storage
adequacy, other feature graphs nor guest readiness.
