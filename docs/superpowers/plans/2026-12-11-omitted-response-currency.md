# Omitted Response Currency Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Let shared raw responses omit unspecified currency while retaining
explicit engine USD and existing currency admission policy.

**Architecture:** Keep `BidResponse.cur: String` and suppress exactly empty
strings using the existing Serde field convention. Keep exchange construction
and admission unchanged; test serialized output through the model, exchange and
bounded final-response owners.

**Tech Stack:** Rust, Serde and serde_json using workspace declarations and
`Cargo.lock`; Cargo and the existing GitHub Actions workflows.

---

Issue: [#270](https://github.com/IABTechLab/auctioneer/issues/270).
Approved specification: [Omitted Response Currency](../specs/2026-12-11-omitted-response-currency-design.md),
approved in conversation on 2026-12-11 after advisory review of `eb86538`.
Source inspected: `5a16fe000659096c5576240d36c9816f7ebe4b7c`.
All commands and output below are future implementation instructions and
**expected results**, not evidence that they ran during planning.

## Execution Boundary And File Map

Do not execute this plan until the separate planning PR has passed its review
gates and merged into the actual default branch with the user's approval.
Then use @superpowers:using-git-worktrees under PRfection's settings to create
`prfection/270-omitted-response-currency` from fetched `origin/main`, in
`.worktrees/prfection/270-omitted-response-currency`. Record the merged plan
commit in the implementation PR. Re-read current source and instructions; a
material contract change returns to planning review.

Run mutations, setup and checks through that worktree's `prf_run` ownership
wrapper. The commands below run from its root. Keep heavy Cargo jobs sequential
and retain incremental caches. Use the toolchain in `.tool-versions`, without
copying its version or dependency pins into this plan.

| File | Responsibility |
| --- | --- |
| `crates/auctioneer-openrtb/src/types/bid_response.rs` | One field attribute, field documentation and inline raw-model regression tests |
| `crates/auctioneer-exchange/src/response.rs` | Extend existing builder tests with wire assertions; no production builder changes |
| `crates/auctioneer-exchange/tests/run_auction/main.rs` | Assert explicit USD on the existing fake-bidder auction output |
| `crates/auctioneer-exchange/tests/run_auction/tests/provider_conformance.rs` | Extend existing currency admission/refusal controls with output assertions |
| `crates/auctioneer-core/tests/response_serialization.rs` | Exact-cap/refusal coverage in the existing isolated allocator target |
| `crates/auctioneer-core/tests/fixtures/gdpr_applies_section2_expected.json` | Deliberate live handler contract migration: remove only empty `cur`; preserve all privacy expectations |
| `crates/auctioneer-core/tests/response_gdpr_applies.rs` | Existing seven-case handler owner to execute unchanged before and after that fixture migration |
| `docs/superpowers/specs/2026-05-21-auctioneer-openrtb-server-design.md` | Correct E.5's wire description while keeping the empty-string in-memory rule |
| `docs/superpowers/specs/2026-11-18-shared-auction-foundations-design.md` | Clarify no-bid currency as empty in memory and omitted on the wire |
| `docs/superpowers/plans/2026-11-18-shared-auction-foundations.md` | Apply the same clarification to the future currency builder task |
| `target/issue-270-consumer/Cargo.toml`, `src/lib.rs`, `Cargo.lock` | Temporary independent canonical-Git compatibility probe; do not commit build artifacts |

No new crate, integration binary, public helper, dependency, serializer branch,
workload limit, ceiling or historical capture is needed.
The named GDPR JSON file is a live checked handler expectation, not a frozen
capture. Its reviewed one-member migration is specified in Task 5; no other
fixture or privacy assertion may be rewritten to obtain green.

## Task 1: Establish Raw-Model Regression Coverage

**Modify and test:** `crates/auctioneer-openrtb/src/types/bid_response.rs`.

- [ ] **Step 1: Add the following helpers and five tests inside its existing
  inline test module.** Retain both existing tests. The JSON oracle is
  independently constructed rather than obtained by serializing the subject.

```rust
use serde_json::{Value, json};

fn currency_response(populated: bool) -> BidResponse {
    let seatbid = if populated {
        vec![SeatBid {
            seat: "fictional-seat".into(),
            bid: vec![Bid {
                id: "fictional-bid".into(),
                impid: "fictional-slot".into(),
                price: 1.5,
                ..Default::default()
            }],
            ..Default::default()
        }]
    } else {
        Vec::new()
    };
    BidResponse {
        id: "fictional-auction".into(),
        seatbid,
        ..Default::default()
    }
}

fn expected_currency_response(populated: bool) -> Value {
    if populated {
        json!({"id":"fictional-auction","seatbid":[{
            "seat":"fictional-seat","bid":[{
                "id":"fictional-bid","impid":"fictional-slot","price":1.5_f64
            }]
        }]})
    } else {
        json!({"id":"fictional-auction"})
    }
}

#[test]
fn default_response_currency_is_omitted() {
    for populated in [false, true] {
        let response = currency_response(populated);
        assert!(response.cur.is_empty());
        assert_eq!(
            serde_json::to_value(response).expect("serialize response"),
            expected_currency_response(populated)
        );
    }
}

#[test]
fn missing_and_empty_response_currency_normalize_to_omission() {
    for populated in [false, true] {
        for currency in [None, Some("")] {
            let expected = expected_currency_response(populated);
            let mut input = expected.clone();
            if let Some(value) = currency {
                input["cur"] = json!(value);
            }
            let response: BidResponse =
                serde_json::from_value(input).expect("decode response");
            assert!(response.cur.is_empty());
            assert_eq!(
                serde_json::to_value(response).expect("serialize response"),
                expected
            );
        }
    }
}

#[test]
fn nonempty_response_currency_preserves_exact_bytes() {
    for populated in [false, true] {
        for currency in ["USD", "EUR", "usd", " ", " USD "] {
            let mut expected = expected_currency_response(populated);
            expected["cur"] = json!(currency);
            let response: BidResponse =
                serde_json::from_value(expected.clone()).expect("decode currency");
            assert_eq!(response.cur, currency);
            assert_eq!(
                serde_json::to_value(response).expect("serialize response"),
                expected
            );
        }
    }
}

#[test]
fn nonstring_response_currency_stays_invalid() {
    for populated in [false, true] {
        for currency in [json!(null), json!(17_i32), json!(true), json!([]), json!({})] {
            let mut input = expected_currency_response(populated);
            input["cur"] = currency;
            serde_json::from_value::<BidResponse>(input)
                .expect_err("non-string currency must not decode");
        }
    }
}

#[test]
fn clearing_explicit_response_currency_removes_the_wire_field() {
    for populated in [false, true] {
        let mut response = currency_response(populated);
        response.cur = "USD".into();
        let before = serde_json::to_value(&response).expect("serialize explicit USD");
        assert_eq!(before.get("cur"), Some(&json!("USD")));
        response.cur.clear();
        assert_eq!(
            serde_json::to_value(response).expect("serialize cleared currency"),
            expected_currency_response(populated)
        );
    }
}
```

- [ ] **Step 2: Enumerate and run the module before changing the attribute.**

```sh
cargo test --locked -p auctioneer-openrtb --lib types::bid_response::tests:: -- --list
cargo test --locked -p auctioneer-openrtb --lib types::bid_response::tests::
```

Expected at the inspected source: seven module tests dispatch; the default,
missing/empty and clearing cases fail because `cur` is still emitted. The two
existing tests and nonempty/non-string controls pass. Record actual names,
counts and output; a compile failure or zero-test result is not the intended red.

## Task 2: Apply The Minimal Shared Correction

**Modify:** `crates/auctioneer-openrtb/src/types/bid_response.rs`.

- [ ] **Step 1: Replace only the currency field's attribute and add its contract
  documentation.** Follow [Serde's field attributes](https://serde.rs/field-attrs.html).

```diff
-    #[serde(default)]
+    /// Unspecified when empty; omitted from serialized responses in that case.
+    #[serde(default, skip_serializing_if = "String::is_empty")]
     pub cur: String,
```

- [ ] **Step 2: Re-run the module command from Task 1 and then the package.**

```sh
cargo test --locked -p auctioneer-openrtb --lib types::bid_response::tests::
cargo test --locked -p auctioneer-openrtb --all-targets
cargo clippy --locked -p auctioneer-openrtb --lib --tests -- -D warnings
```

Expected: all seven module cases pass at the inspected baseline; the package
retains its request/extension, preparation and parse-factor controls. Preserve
their allocator isolation and thresholds. External fixture prerequisites come
from [development ownership](../../testing/development.md), not a silently
reduced fixture corpus.

- [ ] **Step 3: Commit the field correction and its tests** with title
  `Omit unspecified raw response currency`. Review the staged diff first.

## Task 3: Cover Engine Output Without Changing Admission

**Modify and test:** the three exchange files in the file map.

- [ ] **Step 1: Extend `empty_seatbid_returns_cur_empty_string`** in
  `src/response.rs`: keep its `resp.cur == ""` assertion, serialize the response
  by reference, assert `cur` is absent, and compare the remaining full output to
  `json!({"id":"", "ext":{"prebid":{"auctiontimestamp":1_700_000_000_000_u64},
  "tmaxrequest":750_u32}})`. Confirm this independent expected object against
  current `assemble_ext` before editing; preserve every existing field.

- [ ] **Step 2: Extend the browser-only builder control**
  `browser_only_results_move_payloads_with_authoritative_alias_and_adapter_names`
  before it moves `response.ext`: serialize by reference and assert `cur` is
  absent and `prebid.fledge.auctionconfigs` still contains both records. Retain
  its existing payload-pointer, ordering, attribution and in-memory assertions.

- [ ] **Step 3: Extend the existing fake auction test**
  `run_auction_returns_bid_response_with_responsetime_and_currency` in
  `tests/run_auction/main.rs`: retain its in-memory assertions, then assert
  `serde_json::to_value(&resp).expect("serialize auction")["cur"] == "USD"`.

- [ ] **Step 4: Extend existing provider currency controls.** In
  `default_or_usd_currency_keeps_bids_without_response_diagnostics`, assert
  serialized USD for every existing missing/empty/USD input. In
  `unsupported_currency_warnings_do_not_echo_payloads`, assert empty in-memory
  `cur` and absent serialized `cur`, while preserving the exact fixed warning,
  dropped-bid and no-payload-echo assertions. Do not replace these real-owner
  controls with a real bidder acting as a generic infrastructure fake; the
  existing fake-based auction test separately covers shared infrastructure.

- [ ] **Step 5: Execute the owners and inspect actual dispatch.**

```sh
cargo test --locked -p auctioneer-exchange --lib response::tests:: -- --list
cargo test --locked -p auctioneer-exchange --lib response::tests::
cargo test --locked -p auctioneer-exchange --test run_auction -- --list
cargo test --locked -p auctioneer-exchange --test run_auction
cargo test --locked -p auctioneer-exchange --test config_overlay
cargo clippy --locked -p auctioneer-exchange --lib --tests -- -D warnings
```

Expected: original builder, auction and currency policy controls still pass;
the new wire assertions execute. The provider module is native-only; do not
claim its execution on a guest. Preserve `config_overlay`'s foreign-currency
refusal and unrelated policy checks.

- [ ] **Step 6: Commit the exchange assertions** with title
  `Cover engine currency serialization`.

## Task 4: Guard Final-Response Byte Boundaries

**Modify and test:** `crates/auctioneer-core/tests/response_serialization.rs`.

- [ ] **Step 1: Add this test inside the existing `tests` module**, using its
  existing imports. Expected bytes come from independently authored JSON;
  deriving them from `BidResponse` serialization would hide the regression.

```rust
#[test]
fn response_currency_omission_preserves_exact_byte_caps() {
    for populated in [false, true] {
        for currency in [None, Some("USD")] {
            let mut expected = json!({"id":"fictional-auction"});
            if populated {
                expected["seatbid"] = json!([{"seat":"fictional-seat","bid":[{
                    "id":"fictional-bid","impid":"fictional-slot","price":1.5_f64
                }]}]);
            }
            if let Some(value) = currency {
                expected["cur"] = json!(value);
            }
            let response: BidResponse =
                serde_json::from_value(expected.clone()).expect("decode fixture");
            let bytes = serde_json::to_vec(&expected).expect("encode independent oracle");
            let exact = bytes.len();
            let actual = serialize_response_within(&response, exact).expect("exact fit");
            // Value's map order can differ from the struct's declared field order.
            assert_eq!(actual.len(), exact);
            assert_eq!(serde_json::from_slice::<serde_json::Value>(&actual).unwrap(), expected);
            let cap = exact.checked_sub(1).expect("fixture is nonempty");
            assert!(matches!(
                serialize_response_within(&response, cap),
                Err(SerializeError::OverCap { cap: actual_cap }) if actual_cap == cap
            ));
        }
    }
}
```

- [ ] **Step 2: Enumerate and run the complete isolated owner.**

```sh
cargo test --locked -p auctioneer-core --test response_serialization -- --list
cargo test --locked -p auctioneer-core --test response_serialization
cargo clippy --locked -p auctioneer-core --test response_serialization -- -D warnings
```

Expected: the new test exercises all four independent shape/currency pairs;
each succeeds at the expected byte count and returns `OverCap` one byte below.
All existing allocation-failure, no-prefix, oversize and debug/browser controls
continue to pass. Do not move or merge this allocator/process owner, install a
boot envelope in the new test, or change any ceiling.

- [ ] **Step 3: Commit the core coverage** with title
  `Guard currency output at response byte caps`.

## Task 5: Reconcile The Contract And Validate The Final Tree

**Modify:** E.5 of
`docs/superpowers/specs/2026-05-21-auctioneer-openrtb-server-design.md`, the active
foundations specification/plan and the live GDPR expected JSON named in the
file map. **Test without changing its assertions:**
`crates/auctioneer-core/tests/response_gdpr_applies.rs`.

- [ ] **Step 1: Separate in-memory and wire currency descriptions.** Keep the
  builder rule USD iff `seatbid` is nonempty, empty string otherwise. State that
  serialization omits an empty currency, and change the table's empty-response
  currency cells to `omitted`. Leave their status, `nbr`, warning/error and
  seat-bid requirements intact. Add a link to the approved #270 specification;
  do not rewrite historical evidence or captures.
  In the foundations specification's currency section and its plan's builder
  task, clarify that no-bid currency is empty in memory and omitted on the
  wire, with a link to the #270 specification. This is a representation
  clarification for #36/#54, not their currency-conversion implementation.

- [ ] **Step 2: Expose the live GDPR expectation mismatch before editing it.**
  With Task 2's attribute present and the existing expected JSON unchanged:

```sh
cargo test --locked -p auctioneer-core --test response_gdpr_applies -- --list
cargo test --locked -p auctioneer-core --test response_gdpr_applies
```

Expected at the inspected source: seven tests enumerate and execute. The
`empty_active_gpp_section_two_never_retries_granting_legacy_consent` and
`invalid_active_gpp_section_two_never_retries_granting_legacy_consent` cases fail
only because the live expectation still contains `"cur":""`; the other five
pass. Record actual output. Any different failure needs investigation rather
than a fixture recapture or weaker comparison.

- [ ] **Step 3: Migrate that one live expected member and verify the owner.**
  First assert that `gdpr_applies_section2_expected.json` contains an empty
  `cur`, ID `auc-gdpr-section2`, `nbr: 7`, no `seatbid`, and its existing warning
  and seat-nonbid trees. Remove only its `cur` member using an editor. Check the
  parsed before/after objects differ only by that removal; do not change
  `response_gdpr_applies.rs` or its comparisons. Re-run:

```sh
cargo test --locked -p auctioneer-core --test response_gdpr_applies
```

Expected: all seven cases pass, including both denied-consent cases, with no
ignored or filtered tests. This is the authorized live wire-contract update;
historical evidence and external captures retain their original bytes.

- [ ] **Step 4: Run focused final-tree and public/adapter controls.** Install
  `.tool-versions` and use the source prerequisites from development ownership.
  At minimum, missing external sources are blockers, not permission to skip.

```sh
rustup component add rust-src
rustup target add wasm32-unknown-unknown wasm32-wasip1 wasm32-wasip2
cargo fetch --locked
cargo fetch --locked --target wasm32-unknown-unknown --target wasm32-wasip1 --target wasm32-wasip2
cargo fmt --all -- --check
cargo test --locked -p auctioneer-openrtb --all-targets
cargo test --locked -p auctioneer-exchange --all-targets
cargo test --locked -p auctioneer-core --test response_serialization --test response_gdpr_applies
cargo test --locked -p auctioneer-core --features conformance-suite --test fanout_conformance --test bidder_handler_conformance --test native_bidder_onboarding
cargo test --locked -p auctioneer-adapter-axum --all-targets
cargo test --locked -p auctioneer-adapter-cloudflare -p auctioneer-adapter-fastly -p auctioneer-adapter-spin --features conformance-suite --test fanout_conformance
cargo clippy --locked -p auctioneer-openrtb -p auctioneer-exchange -p auctioneer-core --all-targets --features conformance-suite -- -D warnings
git diff --check
```

Expected: successful executed tests with nonzero required dispatch and no
weakened assertions. These focused commands do not replace the full hosted
matrix below. Native adapter tests do not establish guest/provider readiness.

- [ ] **Step 5: Commit the active contracts and live fixture update** with title
  `Align no-bid currency contracts`. Freeze the candidate head, record
  `git rev-parse HEAD`, and re-run any affected final-tree check after a content
  change. Check the complete implementation diff against its actual base;
  it remains a runtime change even if the latest commit contains only prose.

## Task 6: Verify The Canonical Git Consumer And Hand Off

**Temporary files:** `target/issue-270-consumer/{Cargo.toml,src/lib.rs,Cargo.lock}`.

- [ ] **Step 1: Verify account identity and push the implementation branch**
  through PRfection's ownership wrapper, using its required first
  `git push -u origin prfection/270-omitted-response-currency` operation.
  This occurs only after the planning merge. Use the same account for all
  GitHub writes and do not force-push.

- [ ] **Step 2: Create the standalone consumer using an editor.** Copy the
  complete `Cargo.toml` and seven-test `src/lib.rs` from #270's recorded probe.
  Replace only the dependency's `rev` with the actual full SHA from
  `git rev-parse HEAD`. Retain its explicit `[workspace]`, canonical
  `https://github.com/IABTechLab/auctioneer` Git URL and original assertions.
  Do not generate Rust through strings, patch the root workspace, add a local
  path dependency, or substitute another response type.

- [ ] **Step 3: Acquire and freeze the consumer lockfile, then execute.**
  The handoff revision is the final approved implementation PR head, never an
  untested generated merge SHA. After every head change, repeat Step 2 with the
  new full SHA and rerun this entire step, including lock generation, metadata
  source validation and all seven tests. Record the final head's actual result
  in the PR; a receipt from any earlier head does not cover a revised head.

```sh
compatible_rev="$(git rev-parse HEAD)"
consumer_manifest=target/issue-270-consumer/Cargo.toml
cargo generate-lockfile --manifest-path "$consumer_manifest"
cargo metadata --locked --format-version 1 --manifest-path "$consumer_manifest" > target/issue-270-consumer/metadata.json
jq -e --arg rev "$compatible_rev" '[.packages[] | select(.name == "auctioneer-openrtb")] | length == 1 and .[0].source == ("git+https://github.com/IABTechLab/auctioneer?rev=" + $rev + "#" + $rev)' target/issue-270-consumer/metadata.json
cargo test --locked --manifest-path "$consumer_manifest"
shasum -a 256 target/issue-270-consumer/Cargo.lock
```

Expected: source identity check returns true; **7 passed, 0 failed, 0 ignored,
0 filtered out** for the consumer unit tests. This retains the two omission
cases, explicit USD, typed extensions and three host-owned raw-map controls.
Record actual stdout, exit codes, full compatible SHA and lockfile hash in the
implementation PR. Do not claim the host's full migration/privacy/signing,
identity, sibling-admission or cross-adapter suite ran upstream.

- [ ] **Step 4: Open a separate non-draft implementation PR targeting `main`.**
  Its first line is `PRfection phase: implementation`; use `Closes #270`, link
  the merged planning PR/spec/plan and approved plan commit, and record focused
  evidence and the canonical consumer result. Read back OPEN, non-draft and
  exact head before the independent REVIEWER handoff. PR creation triggers the
  complete prescribed suite through the unchanged workflows below.

### Required Hosted Matrix

The implementation must run all jobs in these existing workflows at its current
head. GitHub Actions provides the prescribed environment and executes the full
suite; local focused tests are supplemental. Re-read these owners at execution
time instead of copying or narrowing their scripts, feature scopes or skips.

| Workflow owner | Required execution |
| --- | --- |
| [test.yml](../../../.github/workflows/test.yml) | Secure package graph; default/insecure workspaces; full and maintenance CLI; both fresh evidence producers; all four compiler lanes; config rejection; all four application-artifact lanes; both source probes; enabled core/provider conformance; all three cross-target checks and lints |
| [format.yml](../../../.github/workflows/format.yml) | Workspace formatting, discovered Rust formatting, default/insecure Clippy and explicitly enabled conformance Clippy |
| [ci-fastly.yml](../../../.github/workflows/ci-fastly.yml) | Real local logging/health-store guests, vendor package build and unchanged package-size gate |
| [ci-cloudflare.yml](../../../.github/workflows/ci-cloudflare.yml) | Vendor dry-run worker packaging and unchanged upload-size gates |
| [ci-spin.yml](../../../.github/workflows/ci-spin.yml) | Vendor manifest controls, component build and unchanged component-size gate |

- [ ] **Step 5: Inspect the actual current-head runs and every job/step.** Set
  `implementation_pr` to the returned PR number. Discover run IDs from the
  first command; set `run_id` to each returned run in turn for the last two.
  These variables refer to observed IDs, not guessed constants.

```sh
tested_head="$(git rev-parse HEAD)"
gh run list --repo IABTechLab/auctioneer --commit "$tested_head" --event pull_request --limit 100 --json databaseId,headSha,workflowName,status,conclusion,url
gh pr checks "$implementation_pr" --repo IABTechLab/auctioneer
gh pr view "$implementation_pr" --repo IABTechLab/auctioneer --json state,isDraft,headRefOid,baseRefName,statusCheckRollup
gh run view "$run_id" --repo IABTechLab/auctioneer --json headSha,status,conclusion,jobs,url
gh run view "$run_id" --repo IABTechLab/auctioneer --log
```

Expected: every required job and applicable step ran and succeeded for the
current head. Inspect actual checkout/test-merge identities and attribute logs
to GitHub's runners. A green subset, native-only result, absent run or skipped
required step is not full acceptance. Record exact commands, exit codes and
verbatim result lines. Retain guest-execution versus packaging versus physical
fit distinctions; no deployment is authorized by these commands.

If a run is pending, hand off its actual state and stop waiting. If a check
fails without an identified author correction, record the exact failure as
blocked and route the environment/service decision to the user. Call it
pre-existing only after same-command reproduction at the exact base and head,
using a separate owned detached base worktree. Do not weaken tests, resource
thresholds, CI or acceptance criteria.

- [ ] **Step 6: Complete PRfection's review handoff and await REVIEWER.** Every
  GitHub comment begins `CREATOR: `. Preserve REVIEWER's thread ownership and
  current-head approval requirements. Before merging, read back the PR head and
  final approval and compare both with the successful Step 3 receipt's
  `compatible_rev`. Retain/read that revision from the receipt; do not reset it
  to HEAD without rerunning the consumer. A mismatch requires repinning,
  re-execution and re-review. Only then may `Closes #270` take effect on the
  accepted default-branch merge. After integration, read back that the merged
  PR head equals that approved/tested head, record the distinct merge SHA and
  verify/repair issue closure. Do not relabel the merge SHA as the consumer's
  tested revision. Perform guarded non-forcing cleanup of this phase's
  resources. The applicable validation, accepted findings and user's merge
  decision remain required throughout.

## Planning-Only Validation

This PR contains only this plan and the approved specification. Validate their
formatting/whitespace, relative links and anchors, internal consistency and
bounded offline syntax of the non-executed examples. Do not run the future
product, provider or allocation suite for the planning diff. Product checks are
**not applicable (docs-only)** locally; retain and inspect actual required
GitHub CI independently. Advisory document review does not approve a GitHub PR
or authorize merging or implementation.
