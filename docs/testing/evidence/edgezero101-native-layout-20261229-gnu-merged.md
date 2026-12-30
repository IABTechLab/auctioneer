# EdgeZero upgrade merged-tree GNU native owner layout

Recorded 2026-12-29 for [#284](https://github.com/IABTechLab/auctioneer/issues/284)
on PR #289, after merging its module-contract parent (#287). Neither parent's
GNU leaves describe the merged tree: #289's
[GNU witness](edgezero101-native-layout-20261222-gnu.md) predates #287's
checked-plan fields, and #287's
[checked-plan capture](provider-policy-layout-20261219.md#checked-general-plan-capture-2026-12-29)
used Rust 1.98.1. Both records, and the
[macOS witness](edgezero101-native-layout-20261221.md), keep their original
bytes, identities and target scopes.

## Capture

The temporary capture step in the existing CLI job
[162271967302](https://github.com/IABTechLab/auctioneer/actions/runs/52455604119/job/162271967302)
ran at PR head `efbb4c1fbfd0c1dc196850c5cc7dff99808eb450`. Its synthetic
checkout `4404a2752f0f89a3c685e0eda53962db2b9826e9` has parents
`379ab242a2b76a1bbf8620969de827a34e8eb0a6` and that head, with tree
`b3a8c3032e53def50d0c4d03e53c3b9107e36b7f`. Branch commit
`3843ec772deafbb2573d3631cdd0de6797481971` merges #287 head
`10aa7d3731a9ada42451d6dfb4394e1f6069cc54` and has the same tree, so the
branch carries exactly the measured source.

Compiler Rust 1.100.1, commit `20ddd01716a87c0fcf06ae4752d85a4abc15bcdf`,
host `x86_64-unknown-linux-gnu`, LLVM 23.1.5 and GNU readelf 2.46. Lock
SHA-256 `5eebc5c11f84b0885f83e222956d084930f6c442c532dc1c3545edf00b5634c2`.
Cargo reports empty core features, opt-level 0, profile debuginfo 0, enabled
debug assertions/overflow checks, `test: false` and `fresh: false`. The
capture adds `-C debuginfo=2` to the selected library only. The unique
Cargo-reported core archive SHA-256 is
`3838faa62c90518f27e67a8939586c14a3fefdcea29272ef06d688bb6aa7888d`.

| Compiler owner | Byte size | Alignment |
| --- | ---: | ---: |
| HTTP `handlers::auction::auction_inner::{async_fn_env#0}` | 14,336 | 8 |
| `PreparedState` | 4,128 | 8 |
| `FundedFailure` | 1,040 | 8 |
| `ArcInner<auctioneer_runtime::auction_budget::AuctionBudget>` | 32 | 8 |

The `auction_inner` namespace at `0x4ab75` contains the only
`{async_fn_env#0}` coroutine for that function, DIE `0x4ab7a`, size at
`0x4ab7e` and alignment at `0x4ab80`. The 4,032-byte `__auction_inner`
coroutine is a different function and is not a leaf. Every declaration of the
other three owners agrees: seven `PreparedState`, six `FundedFailure` and ten
budget `ArcInner` structure DIEs.

GitHub's running-job log response was partial (2,115,040 bytes). A later full
read retrieved 2,863,130 bytes, including exactly one capture completion
marker and no reader-diagnostic refusal. The capture step separately reports
success. The later CLI resource test failed on its placeholder expectation,
`left: Number(20624)`, `right: 20456`, with
`test result: FAILED. 12 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 28.04s`.
That failure is not a passing job or the source of any layout leaf above.

## Refreshed GNU leaves

Keep the independent 256-byte refusal-body source bound. The owner sum is
`14_336 + 4_128 + 1_040 + 256 + 32 = 19_792`, and the unchanged audit/scope
and wire-shape terms give `800 + 32 + 19_792 = 20_624`. Refresh only the
GNU/Linux literal leaves in the existing CLI and Axum assertions. Preserve
their equations, every other term, all workload limits and the separate
macOS/other-target oracles.

The macOS literals still carry the
[macOS witness](edgezero101-native-layout-20261221.md), which predates #287's
checked-plan fields. They need their own authorized macOS capture of the
merged tree; GNU values do not establish macOS layouts.

The temporary capture script and step are removed after this record. This
default-library capture certifies neither module execution, physical storage
adequacy nor all adapter/feature graphs.
