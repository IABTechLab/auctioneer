# EdgeZero upgrade GNU native layout witness

Recorded 2026-12-22 for [#284](https://github.com/IABTechLab/auctioneer/issues/284)
under the [upgrade contract](../../superpowers/specs/2026-12-17-edgezero101-dependency-upgrade-design.md)
and [compatibility amendment](../../superpowers/plans/2026-12-21-edgezero101-compatibility-amendment.md#task-8-complete-the-existing-final-acceptance-and-handoff).
This is one compile-only, default-feature, non-test core-library object-layout
witness for `x86_64-unknown-linux-gnu`. The [macOS capture](edgezero101-native-layout-20261221.md)
and [older provider-policy captures](provider-policy-layout-20261219.md) retain
their original bytes, identities and historical target scopes.

## Captured source and selected graph

Captured clean HEAD: `9a24af053dd363acfb1fdd0218d7f2cdc84fa3d5`; committed tree:
`7576041ab6f4e6b54dcd8270120c98d378d892ea`. All 2,784 tracked export entries matched their
committed Git objects; no Git metadata, ignored files or local operator state
was exported. Export manifest SHA-256:
`71b0657a632039fe528a754de0200310e8e890541f92dd8736a9fdae86e2e7eb`. Before/after source snapshots
agreed, SHA-256 `d6198b94986641aadcfcd071c1f44db7862750b42ad0157aaf7f84c86cf75a71`.
The source identity is the capture's historical identity, not a later
publication head or a claim that the eventual test-only patch was executed.

The actual root `Cargo.lock` SHA-256 was
`950f11a385bf1dda11b94bb6e99ea0f551ed5ff78adb24e37b5b7229bbf6655d`; `.tool-versions` SHA-256 was
`45a0288946a92c8ed10aad34518b680f9ea950879bed2cb792dd4db24b295325`. The SDK was the official
`v1.0.1` at `05dabecf17dcaddb4a2afb1471faf8811b7adbaa`, tree
`4a441ee3647c87c049a9f85f2aae7db320990a6d`: all 990 tracked blobs matched.
Its source tuple was
`git+https://github.com/IABTechLab/edgezero?tag=v1.0.1#05dabecf17dcaddb4a2afb1471faf8811b7adbaa`.
The selected tool/dependency identities came from the committed tool table,
workspace declarations and lock; none was changed for this capture.

Fresh Linux-filtered workspace metadata contained 400 packages/nodes, an
acquisition superset. All 372 registry packages in that superset were
independently authenticated against locked official archives and complete
installed member sets (21,270 members). Actual Cargo artifact messages
selected **195 packages, including 180 registry packages**; these counts are
not interchangeable with the acquisition population or the earlier Mac graph.
The actual selected-package record SHA-256 is
`5b3260b23c5ef6a2b2e0ae86c94ba5efb1155ed8ca8fb8df0c058743e1ffcda0`; registry authentication SHA-256 is
`c63393afdbfd45820e020e09049b42f56405d8646c0bb5737ed857d703c06831`.

## Official image, components and reader

The official `docker.io/library/rust:1.100.1` selection was `linux/amd64`:

| Authenticated image object | Digest |
| --- | --- |
| Multi-platform index | `sha256:d8efef4176c256ac3b3a94cb964ce570e37906df5a818b4e8a0993a886b5932f` |
| Selected platform manifest | `sha256:8bece81029a52ffc1e021b36a8488a00df85aed23332054ac1040d83d6f23e16` |
| Configuration | `sha256:11971d4a005f8d9b9a2a8fe3174dad7bdba942967f39c201e58f41ee5a7d7f8b` |

The complete 604,790,272-byte local OCI export had SHA-256
`d43f4784de797b44c6753fc176ac583e76a6eeafcf409cd518ba5ad8bf188898`. Its original selected
manifest/config and all five compressed layer blobs matched registry digests;
configuration rootfs diff IDs also matched. Docker's returned `Id` was the
platform-manifest digest, although the documented expected meaning was the
configuration digest. This discrepancy was retained as observed; independent
raw-export authentication established the configuration identity.

The official [release channel](https://static.rust-lang.org/dist/channel-rust-1.100.1.toml)
(dated 2026-11-27)
was retained with SHA-256 `5b7037aed7436905b9c8ebc5af92554df9e045408a294a8f08f216ff7687d273`
and checked against its official checksum response. Complete archive
inventories, install manifests, installed bytes, modes and links were reconciled:

| Official component archive | SHA-256 | Archive / payload entries |
| --- | --- | ---: |
| [cargo](https://static.rust-lang.org/dist/2026-11-27/cargo-1.100.1-x86_64-unknown-linux-gnu.tar.xz) | `f0a81f7ea2e3238e85fadb3b9f5bc03111ed368697a04dd350567f6ed836d638` | 68 / 54 |
| [rust-src](https://static.rust-lang.org/dist/2026-11-27/rust-src-1.100.1.tar.xz) | `7fa2b6310c255785f6567c5745b38a7c75070703f777d0c8c53a867019b31128` | 4705 / 4691 |
| [rust-std](https://static.rust-lang.org/dist/2026-11-27/rust-std-1.100.1-x86_64-unknown-linux-gnu.tar.xz) | `27c6ff8ce7d6a968dc98c74e0c214a92a1e7b61d7c2b027189040bc649a4bdc1` | 82 / 67 |
| [rustc](https://static.rust-lang.org/dist/2026-11-27/rustc-1.100.1-x86_64-unknown-linux-gnu.tar.xz) | `e8e8f0a79da23a7526aea34f2da59e96ea8f51e4ef5e5a3831f71f41e63a495e` | 69 / 55 |

The installed compiler/Cargo/std comparison covered 167 payload entries and
seven separately explained Rustup metadata entries. Image history explicitly
applied `chmod -R a+w $RUSTUP_HOME $CARGO_HOME`: installed file/directory modes
therefore equal official modes OR `0222`; symlink identities/targets remain
exact. Final reconciliation SHA-256:
`e776edcd8bea8385d287f059d911f2447664d815670e24cd247dda3932692582`.
Official rust-src has 4,691 payload entries; its canonical read-only mounted
view contained 3,739 regular files, hash-list SHA-256
`ca84552d726eef29484a12668a142ad2761eac6c2c088847582ef2c63b57bf7d`.

Compiler: Rust 1.100.1, commit
`20ddd01716a87c0fcf06ae4752d85a4abc15bcdf`, LLVM 23.1.5.
Cargo: 1.100.1, commit `3acc79c0c841844675bc53a605922dbfc441e750`.
Compiler host/target: `x86_64-unknown-linux-gnu`; image OS: Debian 13 (trixie),
executed under the recorded LinuxKit x86_64 container runtime.
The host reader was Apple LLVM 21.0.0 `dwarfdump`, resolving to
`/Applications/Xcode.app/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/bin/llvm-dwarfdump`,
SHA-256 `95670ea5fa064049b73c8b3f076dcebe20d817517deac4f6fa8a9b862493bbce`. Its signature passed on-disk/designated
requirement verification with Apple Software Signing authority,
identifier `com.apple.llvm-dwarfdump`, team `59GAB85EFG`.
An independently authenticated official GNU std ELF object first exercised
this reader successfully: exit 0, empty stderr, complete 31,514,202-byte
441,085-line output. This prerequisite was distinct from the core archive read.

## Single compile and complete archive read

Exactly **one** actual Cargo compilation ran, in the ordinary development
profile, with two jobs and container network `none`. The read-only source
export was `/workspace`, the fresh authenticated dependency home `/cargo-home`,
and retained ordinary incremental target directory `/target`. The official
rust-src view was mounted read-only at the selected canonical sysroot.
The compiler executable was explicit; Rust wrappers and encoded flags were
empty. `RUSTFLAGS`, `RUSTC_BOOTSTRAP`, build-target/build-Rustflags and all
`CARGO_PROFILE_*` overrides were absent. Only the selected core library
received `-C debuginfo=2`; no dependency-wide override was used.
Sanitized executed command (archive placeholder denotes the retained copy):

```sh
/usr/local/rustup/toolchains/1.100.1-x86_64-unknown-linux-gnu/bin/cargo rustc --locked --offline -p auctioneer-core --lib --message-format=json-render-diagnostics -- -C debuginfo=2
/Applications/Xcode.app/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/bin/dwarfdump --debug-info GNU_CAPTURE/phase05b/selected-core.rlib
```

The compile exited 0. Cargo's selected library had `features: []`, opt-level 0,
debuginfo 2, debug assertions/overflow checks enabled, `test: false`,
`fresh: false` and no executable. Its target's general test capability does
not make this a test build. **Zero tests ran.** The complete raw Cargo stream
had 279 messages and 250 compiler-artifact records. All 453 reported artifact
files, 28 generated OUT_DIR inventories and 251 depfiles were retained and
unchanged before/after the read, as were source, SDK, registry and reader inputs.
The capture's existing compiler diagnostics remain in its full logs; this is
not a strict-lint result.

The unique Cargo-reported `/target/debug/libauctioneer_core.rlib` was
**98,958,134 bytes**, SHA-256 `19f17c260da8b694fa38f35620e007f72057b7e8e2923612147ec73dff78bc08`.
All 260 AR members were inventoried: 258 ELF members and two archive metadata
members, covering 49,138 ELF sections and 256 native compilation units.
Every nonempty debug-info section had its CU coverage. The complete reader
exited 0 with **zero stderr bytes**, producing **366,845,134 bytes / 7,163,062
lines**, SHA-256 `d39eaf49626b4eea7a3fc50732c31fc0a8905f65e379e35682428b07178f2a53`;
lossless gzip SHA-256 `3b12cc92ea8a08d9cec3f576202fa35ea62528929993b8e78ab08745e161d63c`.
All 1,177,116 DIEs were parsed with member, section, CU, numeric reference,
namespace/parent and raw-line identity; matching names alone were insufficient.

## Source associations and independent owners

All 418 distinct declaration/call source paths and 155,287 declaration/call
line associations mapped to authenticated bytes, with no out-of-range lines:

| Recorded path family | Explicit authority mapping |
| --- | --- |
| `/workspace/…` | Corresponding tracked export entry and committed Git blob |
| `/cargo-home/registry/…` | Selected package's locked official archive and exact installed member |
| `/cargo-home/git/checkouts/edgezero-023ffa638e2cc8f0/05dabec/…` | SDK commit/tree and complete tracked-blob inventory |
| `/target/…` | Cargo build-script OUT_DIR and unchanged generated-file inventory |
| `/usr/local/rustup/toolchains/1.100.1-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/…` | Exact official rust-src payload member in the canonical mounted view |
| `/cargo/registry/25cdd57fae9f0462/hashbrown-0.17.1/…` | Eight explicit official-std build-path aliases to `library/vendor/hashbrown-0.17.1/…` in that same rust-src component |

The eight aliases were `src/control/bitmask.rs`, `src/control/group/sse2.rs`,
`src/control/tag.rs`, `src/map.rs`, `src/raw.rs`, `src/rustc_entry.rs`,
`src/scopeguard.rs` and `src/util.rs`. All 49 hashbrown vendor checksum entries
were rehashed and joined to the standard-library lock checksum; no arbitrary
path-prefix substitution was accepted. Source/line association record SHA-256:
`a40f3b3a5b7ad689abf53c7dcb0cb1842ab2b0067ef0ef75bba4ee2b9bc1c374`.

All representative owners below occur in actual member
`auctioneer_core-1f88cf591b5a0da0.014m7y8lc3ypjvri3awojv2iv.1v2pieo.rcgu.o`,
section `.debug_info`, CU `0x0`. Every complete duplicate agrees; declaration-only
records were excluded from the counts. The exact HTTP owner is
`auctioneer_core::handlers::auction::auction_inner::{async_fn_env#0}`, distinct
from the wrapper future. Generic policy parameters are the actual provider
`module_settings::{enrichment,analytics,general}::SettingsMap` types;
`OperatorPolicy` additionally uses `bidder_settings::BidderSettings`.

| Independent owner | Bytes | Alignment | Complete copies | Representative DIE | Raw output line |
| --- | ---: | ---: | ---: | --- | ---: |
| HTTP auction_inner future | 14,288 | 8 | 8 | `0x50864` | 198,922 |
| PreparedState | 4,008 | 8 | 13 | `0x557d8` | 211,490 |
| FundedFailure | 1,040 | 8 | 12 | `0x5598a` | 211,763 |
| `ArcInner<AuctionBudget>` | 32 | 8 | 22 | `0x70775` | 270,443 |
| ModulePolicy pointee | 216 | 8 | 55 | `0x499e6` | 180,231 |
| `Option<Box<ModulePolicy>>` | 8 | 8 | 53 | `0x37330` | 128,937 |
| OperatorPolicy | 1,048 | 8 | 52 | `0x4a023` | 181,249 |
| DisclosureAudit | 792 | 8 | 18 | `0x67c` | 3,084 |
| AuctionDisclosureScope | 800 | 8 | 16 | `0x555f0` | 211,194 |

Owner headers have no `DW_AT_decl_file`; qualified namespaces in the
authenticated compile and these independently authenticated declarations bind
nominal identity. HTTP coroutine child source sites additionally identify
`/workspace/crates/auctioneer-core/src/handlers/auction.rs` for all eight copies.
The paths below are export-relative, or canonical official rust-src-relative:

| Owner | Declaration | Complete source-file SHA-256 |
| --- | --- | --- |
| HTTP auction_inner future | `crates/auctioneer-core/src/handlers/auction.rs:358` | `3498a733ac8ab4f625a1e98e34569f2e95549da1544c7b7544845c80cef6a92a` |
| PreparedState | `crates/auctioneer-core/src/auction/operation.rs:17` | `83b151c140e9fd76b21ff3bad5878915931a2e83b435c6b673f05af5cb1d0c0c` |
| FundedFailure | `crates/auctioneer-core/src/auction/result.rs:86` | `46107c86c3a49341e03d5d5363c20c307a4b3d1ac1e4c59cdf037bcdf5fd9122` |
| `ArcInner<AuctionBudget>` | `lib/rustlib/src/rust/library/alloc/src/sync.rs:400` | `5147d380fc9c575b28b68ac2db80aaff99e4a975ba7dccf160716bbaff02c887` |
| ModulePolicy pointee | `crates/auctioneer-config/src/modules/mod.rs:43` | `c7e115ca4c1dd0828408c24a7cb893601e1258432724afec8c90eee4bdcfefb8` |
| `Option<Box<ModulePolicy>>` | `lib/rustlib/src/rust/library/core/src/option.rs:598` | `2f248fbebf89dad9730d0488f3300c97ae720b5162b88a67f657257954d573d7` |
| OperatorPolicy | `crates/auctioneer-config/src/policy.rs:75` | `b457d454e9dab1ccb528a7499d55a5dcf2c396fef01af01741e4306c59d6b624` |
| DisclosureAudit | `crates/auctioneer-exchange/src/scrub/audit.rs:42` | `c732114efb9c64ec283f461b1a2d005313f7f145b6bc82e671ef87da0c4919b3` |
| AuctionDisclosureScope | `crates/auctioneer-core/src/auction/audit.rs:69` | `f4e9167366bc44d5cfd3d8ca0367f2204589ca9cfd93d3dd847fe1aa3d9039e4` |

All eight qualified HTTP Box references follow actual numeric `DW_AT_type`
edges; the representative chain is `0x904a6 → 0x50864`.
All 53 complete Option definitions traverse their physical variant/member
chain to the qualified Box pointer and concrete ModulePolicy. In the same
member/section/CU, the full representative chain is:

`0x37330` (Option) → `0x37338` (variant part) → `0x37352` (variant) →
`0x37353` (Some member) → `0x37372` (Some structure) → `0x37383` (`__0` member) →
`0x893b3` (qualified Box pointer) → `0x499e6` (ModulePolicy).

All 52 complete OperatorPolicy definitions bind their actual `modules` member
to that Option/Box/pointee chain. The representative prefix is `0x4a023`
(OperatorPolicy) → `0x4a098` (`modules`, offset `0x0408`) → `0x37330`, followed
by the entire chain above. Member, section and CU coordinates qualify every
edge; cross-member offset coincidences supply no identity.

## Separate constants and composition

| Authenticated source constant | Value | Source-file SHA-256 |
| --- | ---: | --- |
| `crates/auctioneer-core/src/host_primitives/error_renderer.rs:81`, refusal body | 256 | `b451ab5886172ef85d158e0d8bc9a4f7e3b964e47f4eb3b62f1957d82577ad24` |
| `crates/auctioneer-core/src/auction/audit.rs:16`, wire-shape reserve | 32 | `f4e9167366bc44d5cfd3d8ca0367f2204589ca9cfd93d3dd847fe1aa3d9039e4` |

These are source constants, not DWARF owner leaves.

| Independent composition | Bytes |
| --- | ---: |
| `14_288 + 4_008 + 1_040 + 256 + 32` (future + prepared + failure + refusal body + one ArcInner budget allocation) | 19,624 |
| `800 + 32 + 19_624` (scope + wire reserve + owners above) | 20,456 |

The 216-byte ModulePolicy pointee remains typed-config parse/retention
storage, not an additional HTTP-owner summand or a measured simultaneous
policy count. Neither production getters, failed totals, older Mac values,
padding attribution nor pointee multiplicity supplied any GNU leaf.

## Fact review, retained failures and adoption boundary

Independent **SPEC-FACT PASS**, then fresh **QUALITY-FACT PASS**, reported no
findings or unresolved gaps on the exact frozen packet below. Both independently
rehashed all 244 census files (about 3.4 GB) and parsed the entire raw DIE stream,
archive/ELF/CU/source/tool/actual-graph facts and numeric owner chains. The fresh
quality review also closed 183,815 reachable DIEs / 124,388 numeric reference
edges without unresolved or cross-CU references.

| Frozen fact authority | SHA-256 |
| --- | --- |
| `phase06c/receipt.json` | `8bc7f5be48112af8e4e9e5474efab8ff36cb1022bcd3910ebfe92dd2ed3e8a9f` |
| `phase06c/owners.json` | `bc58325f09bd81155e8e7647276c2bde475117f20e0600f824be24eed8bbbb97` |
| `phase06c/fact-file-census.json` | `2cff706b7d7cbbf95368bc033f8bf6eba32cee07a47d8e82fb3725f351b58eca` |
| Closed immutable `phase06a/dwarf.sqlite` (no journal/WAL/SHM sidecars) | `e451fca5cfa030992044a75f193f6f7c43141a300be1e9ea964aa27ba544febb` |

The controller-supplied summaries of `/root/gnu_fact_spec_review` and
`/root/gnu_fact_quality_review` were persisted during adoption as private
`upgrade-run/gnu-oracle-adoption/controller-supplied-fact-reviews.json`, SHA-256
`1025ad572ece66e441d81a48105e380d52f7ecc1519733fa1ff68ba8f44837b2`. This is a newly authored retention record of collaboration
reports, not an original runner artifact or formal PR approval. Frozen packet
labels saying review was pending remain unchanged historical generation state.

`phase06c/attempts-and-scope.json` preserves the earlier failures separately:
initial buffered-readback `IndexError`; phase03 image-ID assertion; phase03b
structural install ancestors; phase03c std self-contained directory; phase03d
Rustup manifest metadata; phase06b missing `stat` import in the extraction helper.
These preparatory/mapping/helper failures produced no extra Cargo compile.
The later component reconciliation, authentication, one compile, one complete
core read and extraction each have separate receipts. Neither source/profile
changes nor compile/read retries were used; no GVL/GCL refresh ran. All six
retained task containers were observed stopped with exit 0; none was removed.

Later adoption changes only the two existing GNU independent literal/citation
branches in CLI `bidders_resources::assert_layout_caps_and_features` and Axum
`envelope::tests::independent_native_owner_bytes`, plus current evidence links.
The core audit's exact-layout branch remains macOS-only. Mac/unwitnessed
branches, production source, dependencies/tools, all formulas, workloads,
node limits, margins, ceilings and frozen records remain unchanged.

At captured source `9a24af0`, hosted job `157528437582` actually dispatched
13 CLI resource tests (12 passed / 1 failed). Jobs `157528437282` and
`157528437866` each dispatched all 24 Axum envelope cases (20 / 4) and all
13 CLI resource cases (12 / 1) in default/insecure workspace lanes. Their
synthetic merge `5ff5d762586ece719971e3a746a799b3c34fd7c7` had the exact captured
tree above. These are preceding assertion failures, not owner-size authority.
The evidence-parent job `157528437452` reported `bidder_evidence_operation_failed`;
its exact child cause was unconfirmed, so no GNU-literal diagnosis is assigned.
Full logs and source/merge identities remain under private
`upgrade-run/checkpoint-9a24-evidence/`.

The later test/support graphs still require actual GNU execution through the
existing CI owners (13 CLI resources, 24 Axum envelope cases and evidence
parents) after publication. This capture alone cannot qualify those graphs;
no post-adoption GNU GREEN or final-head CI pass is claimed. Local adoption
verification passed `cargo fmt --all -- --check` and staged/unstaged whitespace
checks (exit 0), checked all six added local links/anchors and confirmed the
unchanged 13/24 source test rosters and exact five-file scope. Zero tests ran;
these checks do not substitute a Mac test pass for GNU. Exact outputs and source
hashes are retained under private `upgrade-run/gnu-oracle-adoption/`.
These compiler object sizes do not establish allocator upper bounds,
machine-stack peaks, physical fit, guest execution/provider readiness,
numeric adequacy, P/N1 admission, module activation, serving permission or
complete resource qualification.
