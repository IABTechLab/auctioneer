# Omitted Response Currency

Status: maintainer-approved for implementation planning on 2026-12-11, after
advisory document review approved commit `eb86538b5d785878b35440dca9361434fc00c4a4`
without findings. Planning review, the user's planning-PR merge decision and
default-branch integration remain required before implementation.

Review corrections retain that runtime design and clarify live handler
expectations, example lint compliance and final-head compatibility evidence.
The revised documents await PR re-review.

Implementation plan: [Omitted Response Currency](../plans/2026-12-11-omitted-response-currency.md).

Issue: [#270](https://github.com/IABTechLab/auctioneer/issues/270).
Coordination: [#51](https://github.com/IABTechLab/auctioneer/issues/51).
Planning source: Auctioneer `5a16fe000659096c5576240d36c9816f7ebe4b7c`.

## 1. Objective And Scope

Let consumers of the shared raw OpenRTB response omit unspecified currency in
both populated and empty responses. Keep the public `BidResponse.cur: String`
field, its default and deserialization behavior, the engine's explicit USD
output for populated responses, and existing currency admission policy.

This is one serialization correction in `auctioneer-openrtb`, with regression
coverage of its exchange and final-response consumers. No currency conversion,
new validation policy, dependency, public wrapper, parallel response model or
host serializer workaround is included. Request/extension representation and
host per-bid admission remain outside this change.

## 2. Current Behavior

The [raw response model](../../../crates/auctioneer-openrtb/src/types/bid_response.rs)
uses `#[serde(default)]` on `cur`. Omission decodes to an empty string, but
serialization emits that string as `"cur":""`. Its flattened `other` map does
not suppress the declared field.

The [exchange builder](../../../crates/auctioneer-exchange/src/response.rs)
already sets `cur` to `"USD"` when `seatbid` is nonempty and to an empty string
otherwise. Thus suppressing empty currency also changes the standalone engine's
empty-response wire output. Its in-memory currency and populated output remain
unchanged. The existing [response-shape contract](2026-05-21-auctioneer-openrtb-server-design.md#e5-bidresponse-shape--emptyfailed-cases-review-finding-10)
must distinguish those in-memory values from serialized omission when the
implementation lands.

The [auction admission path](../../../crates/auctioneer-exchange/src/run/mod.rs)
accepts empty or USD bidder currency and drops bids with other currency values,
using the existing fixed warning. Its
[provider controls](../../../crates/auctioneer-exchange/tests/run_auction/tests/provider_conformance.rs)
cover missing/empty/USD admission and unsupported-currency rejection without
echoing the rejected value. A permissive raw model does not grant engine
admission.

These are source observations at the planning source above. Issue #270's
executed reproduction belongs to its recorded earlier revision; no runtime
reproduction at this planning source is claimed.

## 3. Serialization Contract

Add the existing Serde `skip_serializing_if = "String::is_empty"` convention to
`BidResponse.cur`, retaining `default`. Document empty currency as unspecified
for serialization. The predicate borrows the existing field and requires no
conversion or additional owner.

| Raw input or construction | Stored `cur` | Serialized currency |
| --- | --- | --- |
| Missing field or default construction | Empty string | Omitted |
| Explicit empty string | Empty string | Omitted |
| Explicit `"USD"` | `"USD"` | `"cur":"USD"` |
| Any other nonempty string | Original bytes | Original value |
| Explicit null, number, boolean, array or object during decoding | Decode error | No response value |

Only an exactly empty string is suppressed. Do not trim, case-fold, validate or
default a currency code during serialization. Missing and explicitly empty
currency intentionally converge to omitted output; preserving the distinction
between those inputs is not required. Unknown fields and extension behavior
retain their existing contracts, including the existing flattened-map rules.

For a default response whose ID is set, expected output is:

```json
{"id":"fictional-auction"}
```

A populated raw response can likewise omit currency. For example:

```json
{"id":"fictional-auction","seatbid":[{"seat":"fictional-seat","bid":[{"id":"fictional-bid","impid":"fictional-slot","price":1.5}]}]}
```

An engine response with bids continues to emit explicit USD. An engine response
with no seat bids keeps an empty in-memory `cur` and omits it on the wire,
including no-live-bidder, all-failed, no-bid, currency-dropped and browser-only
results. Existing `nbr`, extension and bid-selection behavior remains unchanged.

## 4. Ownership, Errors And Resources

No field type, layout, lifetime or ownership boundary changes. Do not add an
`Option<String>`, clone, normalization buffer, custom serializer or adapter
branch. An `Option` would preserve absent versus explicit empty values but
introduce an unnecessary public source and representation change.

Deserialization errors and the engine's existing currency refusal behavior are
unchanged. Do not weaken admission, privacy, warning redaction or the final
response byte limit to accommodate raw-model compatibility.

Serialization omits an existing member rather than adding output or temporary
storage. Preserve the existing bounded writer, allocation-failure and exact-cap
controls in
[response serialization](../../../crates/auctioneer-core/tests/response_serialization.rs).
Exercise the new omitted-currency output through that owner as well as explicit
USD. Native controls are not guest execution, physical memory-fit or hosted
provider qualification. No resource threshold or historical capture is updated.

The [GDPR section-two expected response](../../../crates/auctioneer-core/tests/fixtures/gdpr_applies_section2_expected.json)
is a live handler contract, consumed by
[response_gdpr_applies](../../../crates/auctioneer-core/tests/response_gdpr_applies.rs),
not historical evidence. During implementation, remove only its explicit empty
`cur` member to reflect the reviewed wire change. Keep its ID, no-bid reason,
privacy warnings, seat-nonbid rows and every handler assertion unchanged. This
specific contract migration does not authorize recapturing other expectations.

## 5. Acceptance Criteria

1. Default-constructed populated and empty raw responses omit `cur` through the
   shared serializer, with independent expected JSON values.
2. Decoded missing and explicit-empty currency serialize without `cur` for both
   response shapes. Explicit nonempty strings retain their exact values;
   explicit USD is tested in both populated and empty responses independently
   of seat-bid presence. Null and other non-string values remain decode errors.
3. Exchange-produced populated responses serialize with USD. Empty responses
   omit currency while preserving their other fields. Existing missing/empty/USD
   admission, foreign-currency rejection and fixed-warning controls still pass.
4. The bounded final-response serializer covers omitted and explicit currency,
   succeeds at the independently expected exact byte cap and refuses one byte
   below it. Existing allocation and failure controls remain intact.
5. Public Rust field types and construction remain compatible. The change adds
   no dependency or storage owner and does not alter engine validation policy,
   request/extension contracts, limits or adapter-specific behavior.
6. The compatible canonical Git revision handed to Trusted Server is the final
   approved implementation PR head, not the generated default-branch merge
   commit. After every head change, repin and rerun the standalone consumer;
   prior-head receipts cannot qualify the new head. Before merging, require
   the final approval, PR head and successful consumer receipt to identify the
   same full SHA. The consumer uses that exact source without local path
   overrides or workspace patches; record its lockfile/source identity and
   executed counts. Record the later merge SHA separately. Its seven controls
   retain the issue's populated/empty omission cases, explicit USD, typed
   extensions and three host-owned raw-extension construction cases. This is
   an upstream compatibility handoff, not a claim that Trusted Server's full
   migration or cross-adapter acceptance passed.
7. Update the active response-shape specification and clarify the shared
   foundations specification/plan to describe serialized omission while
   retaining their in-memory empty-string rule. Migrate only the live GDPR
   section-two expected response identified above, with a failing-before and
   passing-after handler check. Keep historical evidence and external captures
   unchanged.

## 6. Validation Strategy

This planning phase changes prose only. Validate document whitespace,
formatting, relative links/anchors, JSON example syntax and consistency with
the inspected source. Product/regression suites, Cargo builds, provider tools
and allocation measurements are not applicable to this documentation-only
phase. Expected examples and future validation are not executed evidence.

Implementation validation starts with inline response-model tests in
`auctioneer-openrtb`, then exchange response-builder and auction admission
controls, and core's isolated final-response serialization target. Keep pure
unit tests beside their owners and preserve allocator/process isolation. Use
`serde_json::json!` fixtures and independent expected outputs; assert that
explicit currency exists before testing its removal. Check actual dispatched
test names/counts, including feature-gated targets.

The implementation plan must provide complete commands and prerequisites for
these focused controls, the standalone canonical-Git consumer, and the full
prescribed matrix discovered from [development and test ownership](../../testing/development.md)
and the authoritative [workflows](../../../.github/workflows/). Retain all
current required CI checks for the planning PR as well. Attribute hosted
execution separately, bind evidence to the tested head and report failed,
blocked and not-run checks accurately.

## 7. Dependencies And Delivery

At selection, #270 is open, has no native blocked-by issues, and is in Backlog.
The user selected it directly; this specification does not assign priority,
change project status or add new issue relationships. Coordinate under #51.
This correction enables
[Trusted Server #1652](https://github.com/IABTechLab/trusted-server/issues/1652)
and its later host binding; their completion is not a prerequisite for this
raw-model change. SDK alignment (#265), host ownership/cutoff APIs (#266),
response-extension ambiguity (#149) and the shared auction/currency work in
[#36](https://github.com/IABTechLab/auctioneer/issues/36) /
[#54](https://github.com/IABTechLab/auctioneer/issues/54) remain separate scopes.
Clarify the no-bid convention in the active
[foundations specification](2026-11-18-shared-auction-foundations-design.md)
and [plan](../plans/2026-11-18-shared-auction-foundations.md) during implementation:
currency is empty in memory and omitted on the wire. Do not implement their
conversion, policy or activation work in #270.

Follow PRfection's separate planning and implementation PRs. The planning PR
contains this specification and its implementation plan, references #270 and
targets the actual default branch. Written-specification approval precedes
plan creation; reviewed planning merge precedes implementation. Independent
review and the user's merge decision remain separate gates. Keep #270 open
until accepted implementation reaches the default branch and its acceptance
criteria are verified.
