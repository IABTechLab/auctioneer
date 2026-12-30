# Proposed Rust/std premise packet for the dependency upgrade

Date: 2026-12-20. **PROPOSED — unapproved; stop before gate repair.**

This is the concrete planning re-review packet required by [Task 2 and its
prerequisite](../../superpowers/plans/2026-12-17-edgezero101-dependency-upgrade.md#reviewed-premise-migration-prerequisite).
It supplements the [source audit](edgezero101-source-audit.md) and
[executed pre-gate receipts](edgezero101-upgrade-verification.md).
The [merged resource contract](../../superpowers/specs/2026-11-22-schema-validation-resources-design.md#722-maintainer-approval-packet)
requires a new maintainer decision for changed technical bindings. Selecting
the toolchain and approving the upgrade plan did not approve this packet.
No live Rust/std gate, admitted fixture or current premise citation has moved.
Historical numeric approvals remain authority only for their original tuples.

## Independently bound release and actual inputs

The [official release](https://github.com/rust-lang/rust/releases/tag/1.100.1)
and official tag were checked independently of the installed toolchain.
Tag object cb66036c61403d002f3e093b9952d660eab7892c peels to
20ddd01716a87c0fcf06ae4752d85a4abc15bcdf. The active compiler reports that
full commit, release 1.100.1, commit date 2026-11-25, host
aarch64-apple-darwin and LLVM 23.1.5. Active Cargo is 1.100.1, commit
3acc79c0c841844675bc53a605922dbfc441e750, dated 2026-11-05.
Both ordinary active-version guards passed after changing only the central
Rust entry. No per-command toolchain override supplied that result.

The [official channel manifest](https://static.rust-lang.org/dist/channel-rust-1.100.1.toml),
dated 2026-11-27, has SHA-256
5b7037aed7436905b9c8ebc5af92554df9e045408a294a8f08f216ff7687d273,
matching the separately fetched official checksum. Its rustc version agrees
with the installed channel manifest. Its
[rust-src archive](https://static.rust-lang.org/dist/2026-11-27/rust-src-1.100.1.tar.xz)
has SHA-256
7fa2b6310c255785f6567c5745b38a7c75070703f777d0c8c53a867019b31128;
the downloaded archive matched before comparing source.

Private upgrade-run/rust-std-source receipts retain tag/channel/checksum,
archive, old/target source files and full hashes. All 40 distinct Rust links
in the resource contract were inventoried: their 26 source files plus eight
supplemental files were fetched at the official compiler commit. Every
applicable installed library file matched that raw source and the authenticated
rust-src archive. A supplementary receipt authenticates another 32 installed
library/backend files against the archive and obtains compiler Default source
at the official commit: 67 distinct source/metadata files overall.
Compiler builtin Clone/Default are compiler sources, not the runtime
compiler-builtins crate.

The selected sysroot is the existing asdf installation's
toolchains/1.100.1-aarch64-apple-darwin. Supplementary receipts hash actual
rustc/Cargo binaries and installed std/core/alloc rlibs for aarch64-apple-darwin,
wasm32-unknown-unknown, wasm32-wasip1 and wasm32-wasip2: 14 actual input files.
Hashes bind selected inputs; they do not prove artifact ABI, effective-check/
panic profile, layouts, frames, guest execution or memory fit. Default
rustc --print cfg --target receipts are default compiler data, not an
artifact-profile witness.

Std's bundled hashbrown is distinct from Auctioneer's dependency graph.
Authenticated library/std/Cargo.toml:23–25 and library/Cargo.lock:134–138
select hashbrown 0.17.1, archive checksum
ed5909b6e89a2db4456e54cd5f673791d7eca6732202bbf2a9cc504fe2f9b84a.
The separately downloaded registry archive matches that checksum and the
inspected vendored source bodies. This does not migrate project dependencies.

## Manual source/profile audit

Paths below are relative to target library/ except compiler builtin rows.
The immutable official [target tree](https://github.com/rust-lang/rust/tree/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf)
and authenticated private source roster provide the complete files. Ranges
name actual bodies rather than mechanically shifted citations. These are
manual applicability observations for unchanged whole-operation assumptions;
no private cost interpreter or per-statement pricing was introduced.

| Current family | Actual target source and review disposition |
| --- | --- |
| A1 metadata and at-most-one callback | core/src/option.rs:633–635,659–664,743–748,1160–1168; alloc/src/string.rs:1906–1928, vec/mod.rs:3054–3079; BTree map.rs:2833–2858. Const signatures changed; exact tag/length/borrow/callback scope remains compatible for review. Actual type/result/callback bindings and owned-payload effects stay required. |
| Additional Option/Result shells/residuals | Option:1061–1069,1335–1369,1539–1547; Result:594–596,709–718,832–840,961–969,1485–1493,1613–1621,2165–2192. Keep eager/lazy evaluation, active-payload transfer/destruction, owning-error exclusions, E/H and representation T; no generic free adapter. |
| R1 String/UTF-8 views | String:1077–1081; str/converts.rs:178–182; Vec:1768–1788; str/mod.rs:513. Metadata/unchecked conversion does not traverse or validate payload. Box-str coercion remains a separate bridge. |
| R1 equality/prefix and concrete str ordering | str/traits.rs:19–32, pattern.rs:973–985; slice/mod.rs:2632–2638, cmp.rs:147–159,327–344. Bounded byte-prefix comparison/length ordering retains a compatible basis; compare_bytes remains opaque backend work. Keep literal/source provenance, alternatives and unchanged scans; ordering is J1/reporting, not a new R1 row. |
| J1 BTree lookup | BTree map.rs:33–39,718–728,980–986; search.rs:49–66,225–242. Rootless/allocated-empty roots and single-path per-key comparison persist. Unchanged visits/scans remain manual assumptions with exact type/backend/ownership joins; no blanket allocation-free API inference. |
| I1 traversal prefix | BTree map.rs:1733–1744; iterator traits/iterator.rs:2482–2493,2826–2841; slice/iter/macros.rs:304–315. Length check and short-circuit semantics retain prefix ownership; no final None after abandonment/false/unwind or tail draining. Keep 195*s and separate callbacks/payloads. |
| UUID prefix/byte view | str/iter.rs:284–329; iterator any:2883–2896, adapters/copied.rs:68–75; u8 num/mod.rs:862–864; str/mod.rs:513. Exact borrowed Bytes/Copied/any/slice/ASCII chain remains compatible. Keep X=s once, wrong-length earlier scanning, source callbacks and separate U1/outref registry owners. |
| Arithmetic/conversion/default | num/uint_macros.rs:960–974,1116–1128,1359–1362; convert/num.rs:331–345,532–539,557–564; cmp.rs:2308–2317; default.rs:149–163. Keep checked Option results and supported 32/64-bit usize conversions. No generic trait/default allowance. |
| Counter builtin Default | compiler/rustc_builtin_macros/src/deriving/default.rs:60–110 selects one child default and tuple construction for runtime json_size.rs:6–7's Counter(u64). Primitive u64 default supplies zero; runtime still creates a fresh counter. Functionality alone does not prove H. |
| N1 old-graph String formatting temporary | String:2967–2994,3420–3423; RawVec:168–176,524–555; pattern.rs:645–649,684–706; existing serde_json Number Display number.rs:350–359. Empty String/direct Display/single append retains old finite-float temporary shape, one request, no relocation. Old exact dependency/features remain necessary; new comparison code/removed num-cmp edge are outside this packet. |
| Counter write_all exclusion | std/src/io/mod.rs:311–315 reexports through alloc/src/io/mod.rs:198–202 to actual core/src/io/write.rs:214–226. Body advances on positive writes, errors on Ok(0), retries Interrupted. Counter's complete-chunk return and finite prefix proof retain conditional exclusion; successful Result adapters/owning-error representation still count. The cross-crate move alone is not incompatibility. |
| Once/Lazy readiness | OnceLock:184–191,546–548; Once:217–228,273–275; LazyLock:241–262,346–349,416–418. New get_unchecked forwarding adds a debug asserted completed-state check. Existing H needs renewed review for the complete selected effective protocol. Successful C/I ordering remains required; cold initialization/waits/poison are outside this row. |
| Once backend dispatch | std/src/sys/sync/once/mod.rs:10–41; futex:84–88, queue:130–136, no_threads:51–53. Linux/atomics-wasm=futex, Unix including Darwin=queue, supported wasm without atomics=no_threads. Bind actual std artifact/backend/profile, including generated probes that can enter cold factories. |
| RandomState/seeds/hash | std/src/hash/random.rs:35–85,146–151; HashMap map.rs:269–271,1488–1497; Arc Hash alloc/src/sync.rs:4031–4035; slice Hash core/src/hash/mod.rs:483–485,818–826,932–938. Whole service retains thread-local initialization/per-call key update. Preserve two seed entries per certified cache, process/thread retained populations and whole E service; no warm-state zero or race retry bound. |
| Std hashbrown/state-table G | vendor/hashbrown-0.17.1/src/raw.rs:104–169,196–233,1120–1145,2739–2793,2885–2960; group selector src/control/group/mod.rs:7–49. Small-item/group minima changed. Concrete State/ID tuple and group layout remain required; not every item is the smallest branch. Reserve-before-duplicate persists; resize relocates live representations/releases old backing without retiring moved children. No-clear/no-deletion joins still exclude tombstone-only rehash. Bucket/G envelopes require renewed manual applicability review. |
| Reporting BTree insert/storage/drop | Node:43–67,102–111,136,1093–1125; Entry:363–368,447–479; map:1502–1531,1912–1950; navigate:472–491. B=6/11 keys/12 edges, split/new-root/empty-root shape remains compatible with 65/66/715/4096 assumptions. Preserve symbolic node layout, eager clone, duplicate-key retirement, per-entry driver/child dispatch and unwind continuation. |
| Builtin BidderName Clone | compiler/rustc_builtin_macros/src/deriving/clone.rs:33–54,165–206. Exact nongeneric non-Copy single-Box-str tuple selects one child clone/tuple construction; new trivial-Copy branch does not apply. Keep child-return/whole-wrapper T separately and child's clone once. No generated body was passed to the source walker. |
| Box-str clone/deref/typed retirement | alloc/src/boxed.rs:860–866,888–917,2058–2077,2230–2235,2369–2374; core/src/clone.rs:657–674, clone/uninit.rs:55–81. Clone now forwards through clone_from_ref_in/CloneToUninit. Exact u8 specialization retains one n-byte request, none at zero, payload copy and unwind allocation guard. New forwarding/debug length check must fit unchanged (1+n)*H by review. Borrowed Deref, child destruction and backing release preserve distinct owners. |
| RawVec/Vec requests/growth/shrink/drop | RawVec:168–176,439–444,466–503,524–555,859–897; Vec:962–964,994–1009,1514–1521,1643–1652,4317–4329; Global alloc.rs:330–355,409–450. Exact-request allocation, max(2c,required,minimum), zero-size and successful requested-size shrink remain compatible. Push now forwards via push_mut. Keep every generation/overlap/relocation/backing owner; allocator bodies remain outside request events. |
| Retain scalar protocol/Imp cleanup | Actual exchange/src/run/schema.rs:51–71 calls request.imp.retain; openrtb/src/types/bid_request.rs:22–25,73–94 supplies Vec<Imp>/children. Target Vec:2407–2412,2433–2541 replaces scalar prefix/guard loop. Empty/all-kept prefix preserves initialized ownership; rejection advances before child drop, survivors move once, PanicGuard restores untouched suffix/length on unwind. Populations p<=N, g in {0,1}, m<=N, u<=N retain compatible K=2+p+g+m+u<=3+3N and T_move<=2N*I_Imp. H remains a renewed whole-protocol assumption. |
| Retain SVE alternative | Vec:2444–2457, vec/sve_retain.rs:12–17,74–158: aarch64+sve, width 1/2/4/8 and thresholds 32/32/64/64 select it. No can_use_chunked_retain symbol exists. No actual Imp incompatibility is established. Scalar applicability requires existing source/type/profile witnesses; default host cfg or inferred numeric Imp size cannot exclude this path for all artifacts. |

## Current citation owners and proposed migration scope

These current scopes remain unchanged pending review and decision:

| Owner | Proposed target basis/boundary |
| --- | --- |
| runtime/src/auction_budget.rs:135 | alloc/src/sync.rs:394–425,444–454 and atomic declaration core/src/sync/atomic.rs:382–386: C/align(2), two counters/aligned payload. Keep target allocation/header-layout controls and once-only shared ledger ownership. |
| runtime/src/bidder_credentials.rs:615–636 | Rust-only: alloc/src/str.rs:248–255, String boxing:2229–2233, Debug core/src/fmt/mod.rs:2916–2960, char/methods.rs:479–508, escape.rs:137–159, RawVec above. Six-per-source-byte output envelope/growth overlap remain candidates; serde/JSON/float identities wait for the dependency packet. |
| provider/tests/schema_heap_layout/mod.rs:73; schema_nfa_heap/target.rs:3,281,297,321 | Arc basis above, core/src/alloc/layout.rs:59–97 and RawVec minimum/exact growth. Keep symbolic operands, isize/rounding/overflow checks and actual target layout requirements. |
| provider/tests/schema_nfa_heap/mod.rs:2, schema_onepass_bounds/mod.rs:98, schema_onepass_construction/mod.rs:5, schema_pool_heap/mod.rs:74 | Target RawVec allocation/growth/shrink/Global/Vec rows replace current Rust applicability citations only. No regex identity, requested-byte formula, independent heap oracle, constructor cap or allocator-scope change. |
| Resource contract's 40 Rust anchors/current protocol bases | Add a dated reviewed target-tuple supplement with this matrix's exact bodies; retain original numerical approval/source history. I/O moved crates; retain/Box/Lazy changed protocol; std hashbrown changed population. A global version/URL substitution is not proposed. |
| runtime bounded_json.rs:231 and budget.rs:1186 | JSON/raw-value/numeric citations belong to the separate dependency packet. No Rust-only version migration. schema_pool_heap's sort_unstable is a field-order test, not a runtime helper-cost row. |

## Exact gate and admitted-fixture changes proposed after approval

1. Move provider/tests/schema_source_conformance.rs::native_layout_identity,
   line 2975, from the old stable release to this audited target. Keep actual
   compiler/target/layout-source joins and independent layout controls.
2. Move schema_residency/program_construction.rs::require_selection at 359
   and its 12 admitted fixtures at 1339,1364,1406,1471,1637,1722,1741,1809,
   1835,1868,1892,1923. Retain unqualified negatives at 1844/1912 and every
   bad-source/pattern/feature/config control. Add independent old/neighbour/
   nightly refusal coverage; never bulk-replace positives and negatives.
3. Repeat the report caller to observe the newly unmasked
   operations/premises/mod.rs::check_reviewed_rust_release at 1083–1089
   before repair. Move its gate and coupled accepted literal at 3777.
   Keep negatives and explicitly reject 1.98.1, 1.100.0, 1.100.2 and
   1.100.1-nightly.
4. In schema_validation/report/mod.rs:12023–12028, move the recapture
   accepted before-state to this target; retain the distinct unreviewed
   after-state including existing 1.99.0, and changed retained binding.
5. Update only current Rust citation/applicability scopes listed above,
   after their target body/profile review. Fake compiler-layout/DWARF inputs,
   old captures/archives, old approval history and implementation-base keep
   their bytes. No compiler archive, registry/source/feature, SDK locator/
   profile, provider layout or parent-feature migration is included.

Stage B current-build and Stage C registry/helper-runtime refusals have not
executed: both source-handoff/report callers stop in with_current_descriptor.
No bypass was used. Their later staged observation/repair still follows the
approved plan after this new decision.

## Decision requested and remaining limits

Request: rebind the existing **conditional** Rust/std whole-operation
premises to this exact target tuple and audited scope, retaining coefficients,
caps/input dimensions, coverage, ownership, failure/unwind rules and supported
effective profile P. This is a new technical-tuple decision. Unchanged labels,
source hashes or functional behavior do not prove the old numeric bounds.
Review must explicitly consider changed scalar retain/PanicGuard, Box clone
forwarding/guard/debug checks, LazyLock completed check and bundled hashbrown
minimum/group scope.

No inspected body demonstrated a need to raise bounds or alter ownership.
That is a review proposal, not numeric proof or permission to admit an
unsupported implementation. If any complete row cannot be justified under
unchanged ceilings, retain its refusal and return a separately reviewed
proposal. Existing toolchain selection does not approve that row.

SVE is an applicability question, not an observed Imp/provider failure.
This packet adopts no new profile exclusion or executable cfg gate.
Actual source/type/layout/backend witnesses must establish the applicable
reviewed path; no guessed native size or default cfg supplies that for guests/
symbolic profiles. Uncovered paths remain incomplete.

Retain all eight original premises, J1/A1/R1/I1/N1 and coordinator/helper
rows, H/E/T partitions, five CommonSourceComplete gates, unconditional
zero-population identity checks, checked arithmetic, source/type/features/
caps/call-mode joins and no-clear/no-deletion/initialized-owner requirements.
Numeric approval cannot replace those joins or source-selected acceptance.

Actual ABI, allocator, effective-check/panic profile, layouts and frames remain
unavailable target facts. Preserve ArtifactAbiPanicLayoutAndFrames=Unavailable,
TargetIncomplete, false qualification/fit/serving flags, not_evaluated and
not_established. No new approval flag, signing scheme, executable review pin,
source resolver or proof interpreter is proposed. Compiler and resolved
dependency packets remain separate future decisions.

Observed atomic deprecations and maintenance-bin per-target dependency
warnings are retained in the linked executed evidence; this packet does not
claim Clippy compatibility or authorize broad fixes/suppression.

**PRE-GATE READY FOR PACKET REVIEW; Task 2 and the upgrade remain incomplete.**
