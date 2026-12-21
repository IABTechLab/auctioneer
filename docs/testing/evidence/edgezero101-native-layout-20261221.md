# EdgeZero upgrade native layout witness

Recorded 2026-12-21 for [#284](https://github.com/IABTechLab/auctioneer/issues/284)
under the [approved upgrade contract](../../superpowers/specs/2026-12-17-edgezero101-dependency-upgrade-design.md).
This is a compile-only, default-feature, non-test core-library object-layout
witness for macOS/aarch64. The [earlier provider-policy captures](provider-policy-layout-20261219.md)
retain their original compiler, source and target scope unchanged.

## Captured inputs and execution

The source HEAD was `b17b4b98f9964a961ed641026f21b2d9ddecae19`, committed tree
`807dda59f3965ad831c01fe1cc017c721fcec8a6`, with fourteen tracked Task 5 edits and an empty index.
The complete dirty source snapshot SHA-256 was
`b7f72a5fb388c3aac046fffcad2302730b8500f0d60f6709f37ad88af507faeb`; the exact binary diff SHA-256 was
`6404678a42beea44f2780f1f55df604b6ea04a47f3ff589e3a2a3916d5fac56a`. Before/after/final source snapshots agreed,
and all 217 protected historical inputs remained intact. The dirty paths were
the SDK locator/tool table, Axum resource-profile source/test, CLI application
test controls and resource/qualification readers/fixtures, current development
and provider-handler guides, and the explicit Spin cloud selector in
`edgezero.toml`. No core Rust source, Cargo manifest, lockfile, compiler or
selected feature changed from the preceding layout refusal.

The lock SHA-256 was `b7ee3aecedfb098baceee7640b8f50ea75f4834db13456c2a4017082a475b9b3`.
The SDK was the approved official `v1.0.1` release at
`05dabecf17dcaddb4a2afb1471faf8811b7adbaa`. All SDK tracked blobs matched
that tree; 215 selected registry source packages were authenticated against
their Cargo checksums. Cargo-reported extern artifacts were retained and
unchanged through reader completion.

Compiler: Rust 1.100.1, commit
`20ddd01716a87c0fcf06ae4752d85a4abc15bcdf`, LLVM 23.1.5.
Cargo: 1.100.1, commit `3acc79c0c841844675bc53a605922dbfc441e750`.
Host/target: `aarch64-apple-darwin`, macOS 27.2.1.
Reader: Apple `dwarfdump`, Apple LLVM 21.0.0.

The ordinary incremental target/cache was retained, with two Cargo jobs,
the selected compiler explicit, wrappers/encoded Rust flags empty, and
`RUSTFLAGS`/`RUSTC_BOOTSTRAP` absent. The existing asdf Cargo/Rustup
cache homes were mirrored into the capture environment. Sanitized commands:

```sh
cargo rustc --locked --offline -p auctioneer-core --lib   --message-format=json-render-diagnostics -- -C debuginfo=2
xcrun dwarfdump --debug-info CARGO_REPORTED_CORE_ARCHIVE
```

Only the selected library received the explicit `-C debuginfo=2` override;
no dependency-wide profile override was added. Cargo reported empty core
features, opt-level 0, debuginfo 2, debug assertions/overflow checks enabled,
`test: false`, and `fresh: false`. The target's general test capability
does not turn this artifact into a test build.

The initial offline attempt failed because absolute Cargo did not inherit
the asdf cache-home environment; it produced zero compiler artifacts.
Inspection and explicit mirroring of those existing homes corrected setup.
The successful compile exited 0 after 38.277 seconds. Its 22 deleted-vendor
GVL data warnings remain in the full stderr; this is not lint verification.
Earlier precompile cache-format guard corrections and both attempt receipts
are retained privately; no source/profile change or extra compile was hidden.

## Archive and independent owner records

The unique Cargo-reported core archive was 71,022,216 bytes, SHA-256
`c5ffa341ee42d4717949cd32cca7a9356e8411768c5d82e3997da8acab0a254c`. The complete reader exited 0 with empty stderr:
369,074,302 uncompressed bytes, 7,133,008 lines, SHA-256
`8183d59d6bdfc4d8cc0a17c675d8497494de63038c103ccf4d0930f1bb959727`. Its losslessly preserved gzip SHA-256 is
`b9b6b15b796ad58550680228c4e54517d2fe680e90d6a679b05f2655d4857203`.

The full archive has 259 members including `__.SYMDEF`: 258 non-symbol-table
members and 256 authenticated native compilation
units. Every owner below is resolved within its archive member, `.debug_info`
section and compilation unit `0x00000000`, then by qualified namespace and
DIE. These are representative records; every complete duplicate agrees.
The HTTP owner is
`auctioneer_core::handlers::auction::auction_inner::{async_fn_env#0}`,
distinct from the unrelated wrapper. Eight qualified HTTP Box pointer DIEs
resolve to those same concrete future definitions.

| Independent owner | Bytes | Alignment | Complete definitions | Representative member / DIE |
| --- | ---: | ---: | ---: | --- |
| http execution future | 14,288 | 8 | 8 | `auctioneer_core-64999d622e47c8de.0m2gdkf53solwr6qkb42ailtg.0yn61zu.rcgu.o` / `0x00001593` |
| prepared state | 4,008 | 8 | 13 | `auctioneer_core-64999d622e47c8de.0m2gdkf53solwr6qkb42ailtg.0yn61zu.rcgu.o` / `0x0000257b` |
| funded failure | 1,040 | 8 | 12 | `auctioneer_core-64999d622e47c8de.0m2gdkf53solwr6qkb42ailtg.0yn61zu.rcgu.o` / `0x0000235d` |
| shared budget allocation | 32 | 8 | 22 | `auctioneer_core-64999d622e47c8de.0m2gdkf53solwr6qkb42ailtg.0yn61zu.rcgu.o` / `0x0001581e` |
| module policy pointee | 216 | 8 | 55 | `auctioneer_core-64999d622e47c8de.00cx47mwj5uvtobabeoxfkwmh.0yn61zu.rcgu.o` / `0x00014610` |
| optional boxed module policy | 8 | 8 | 53 | `auctioneer_core-64999d622e47c8de.00cx47mwj5uvtobabeoxfkwmh.0yn61zu.rcgu.o` / `0x00003040` |
| operator policy | 1,048 | 8 | 52 | `auctioneer_core-64999d622e47c8de.00cx47mwj5uvtobabeoxfkwmh.0yn61zu.rcgu.o` / `0x00014c4d` |
| disclosure audit | 792 | 8 | 18 | `auctioneer_core-64999d622e47c8de.0m2gdkf53solwr6qkb42ailtg.0yn61zu.rcgu.o` / `0x00011cde` |
| auction disclosure scope | 800 | 8 | 16 | `auctioneer_core-64999d622e47c8de.0m2gdkf53solwr6qkb42ailtg.0yn61zu.rcgu.o` / `0x00002522` |

For example, the first HTTP Box pointer `0x0001c2e8` in the
`0m2gdkf53solwr6qkb42ailtg` member resolves to future DIE
`0x00001593`. Operator-policy module-field, optional-Box and pointee links
were resolved independently. The 216-byte pointee remains typed-config
parse/retention storage; it is not an extra HTTP owner or a measured count of
simultaneously resident policies.

The separately authenticated source bounds remain 256 refusal-body bytes
and 32 wire-shape bytes. The independent composition is
`14_288 + 4_008 + 1_040 + 32 + 256 = 19_624`, followed by the
measured 800-byte scope and unchanged 32-byte wire reserve:
`800 + 32 + 19_624 = 20_456`.
No production cost getter or failed assertion total supplied any leaf.
No padding attribution or pointee multiplicity is inferred.

Independent specification-fact and quality-fact reviews parsed and rehashed
the full raw reader output, archive/CU/member identities, duplicates and
reference chains with no findings. The private fact-review receipt SHA-256 is
`a650f86f4174a32f41d996f039c921750fd5fe53b884a0d542a1ed257bfed471`;
its file census SHA-256 is
`7c2effe09b7a55d5b6dfaa7362b42b0cc51b07a1b7bd2e90784d02a327ed2733`.

## Regression scope and limits

The preceding core audit run executed 20 cases: 19 passed and the old macOS
literal failed (observed 19,624, expected 19,768). That failure triggered
independent measurement; it was not used to infer an owner size. Only the
three current macOS literal/citation branches adopt these new leaves.
GNU and unwitnessed target branches retain their existing independent scope.
All equations, workloads, reservations, margins, ceilings and qualification
guards remain unchanged. Actual affected assertions must still execute on
their test/support graphs after adoption; the default non-test capture alone
does not qualify those graphs.

These are compiler object sizes, not machine-stack peaks, allocator upper
bounds, physical fit, guest execution, provider readiness, numeric adequacy,
P/N1 admission, module activation or complete resource qualification.


## Later consumer candidate correspondence

After this exact capture, the candidate added only a core dev-dependency edge
to the already selected workspace Brotli encoder, with one corresponding
workspace-package lock edge. The captured lock/source snapshot above remains
unchanged historical evidence. All 441 resolved feature vectors and the 440
noncore resolved nodes remain identical; actual normal/build/default/guest
graph rows match the preserved upgrade selections. No runtime/guest edge,
package version, backend or source changed.

Subsequent core source edits are test-only assertions/protocol controls and
ordinary opt-in conformance helpers; production fields, signatures and
accounting formulas are unchanged. The conformance module is excluded from the
default non-test witness. Current test execution separately checked the
20 core audit, 24 Axum envelope and 13 CLI resource assertions, including the
unchanged workload, margin, two-auction and node-boundary comparisons.
These regressions do not expand the capture's feature/target qualification.
