#!/usr/bin/env bash
set -euo pipefail

# Temporary PR #287 investigation. This only captures compiler metadata:
# it neither supplies expected test values nor replaces any acceptance command.
: "${RUNNER_TEMP:?RUNNER_TEMP is required for the layout capture}"
capture="$(mktemp -d "$RUNNER_TEMP/provider-policy-layout.XXXXXX")"
printf 'Independent native layout capture: %s\n' "$capture"
git rev-parse HEAD
rustc -vV
readelf --version | head -n 1
sha256sum Cargo.lock

for mode in default test-support; do
  args=()
  if [[ "$mode" == test-support ]]; then
    args=(--features test-support)
  fi
  messages="$capture/$mode.jsonl"
  cargo rustc --locked --offline -p auctioneer-core --lib "${args[@]}" \
    --message-format=json-render-diagnostics -- -C debuginfo=2 > "$messages"
  jq -s -e '[.[] | select(.reason == "compiler-artifact" and
    .target.name == "auctioneer_core" and .target.kind == ["lib"])] |
    if length == 1 then .[0] else error("expected one core library artifact") end' \
    "$messages" > "$capture/$mode-artifact.json"
  cat "$capture/$mode-artifact.json"
  archive="$(jq -e -r '[.filenames[] | select(endswith(".rlib"))] |
    if length == 1 then .[0] else error("expected one core archive") end' \
    "$capture/$mode-artifact.json")"
  sha256sum "$archive"
  readelf --debug-dump=info --wide "$archive" > "$capture/$mode-dwarf.txt"
  # Keep exact compiler attributes and nearby scopes, not a computed layout sum.
  grep -n -B 5 -A 12 -E \
    'DW_AT_name.*(auction_inner|PreparedState|FundedFailure|AuctionBudget|OperatorPolicy|ModulePolicy|SettingsMap)' \
    "$capture/$mode-dwarf.txt"
done
printf 'Layout capture complete; existing exact layout assertions still apply.\n'
