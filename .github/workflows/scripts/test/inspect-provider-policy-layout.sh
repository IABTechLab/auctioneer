#!/usr/bin/env bash
set -euo pipefail

# Temporary PR #287 compiler witness; it replaces no acceptance command or oracle.
: "${RUNNER_TEMP:?RUNNER_TEMP is required for the layout capture}"
capture="$(mktemp -d "$RUNNER_TEMP/provider-policy-layout.XXXXXX")"
printf 'Independent request-owner native layout capture\n'
git rev-parse HEAD
git rev-parse HEAD^{tree}
rustc -vV
readelf --version | head -n 1
sha256sum Cargo.lock

capture_library() {
  local package="$1" target="$2" names="$3"
  local messages="$capture/$target.jsonl"
  local artifact="$capture/$target-artifact.json"
  local dwarf="$capture/$target-dwarf.txt"
  local errors="$capture/$target-reader-errors.txt"
  cargo rustc --locked --offline -p "$package" --lib \
    --message-format=json-render-diagnostics -- -C debuginfo=2 > "$messages"
  jq -s -e --arg target "$target" '[.[] | select(.reason == "compiler-artifact" and
    .target.name == $target and .target.kind == ["lib"])] |
    if length == 1 then .[0] else error("expected one selected library artifact") end' \
    "$messages" > "$artifact"
  jq '{reason, features, profile, fresh, target: {name: .target.name, kind: .target.kind}}' \
    "$artifact"
  local archive
  archive="$(jq -e -r '[.filenames[] | select(endswith(".rlib"))] |
    if length == 1 then .[0] else error("expected one selected archive") end' "$artifact")"
  printf '%s archive SHA-256: %s\n' "$package" "$(sha256sum "$archive" | awk '{print $1}')"
  readelf --debug-dump=info --wide "$archive" > "$dwarf" 2> "$errors"
  if [[ -s "$errors" ]]; then
    printf 'DWARF reader diagnostics prevent an independent layout witness\n' >&2
    while IFS= read -r line; do
      printf '%s\n' "${line//"$archive"/SELECTED_ARCHIVE}" >&2
    done < "$errors"
    exit 1
  fi
  grep -n -B 5 -A 12 -E "DW_AT_name.*: ($names)\$" "$dwarf"
}

capture_library auctioneer-core auctioneer_core \
  'auction_inner|PreparedState|PreparedModules|FundedFailure|ArcInner<auctioneer_runtime::auction_budget::AuctionBudget>'
capture_library auctioneer-openrtb auctioneer_openrtb 'IpNetwork'
printf 'Layout capture complete; all existing exact layout assertions still apply.\n'
