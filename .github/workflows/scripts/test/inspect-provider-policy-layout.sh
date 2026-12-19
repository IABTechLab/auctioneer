#!/usr/bin/env bash
set -euo pipefail

# Temporary PR #287 compiler-metadata capture for the new policy fields.
# No expected test value or acceptance command is replaced by this diagnostic.
: "${RUNNER_TEMP:?RUNNER_TEMP is required for the layout capture}"
capture="$(mktemp -d "$RUNNER_TEMP/provider-policy-layout.XXXXXX")"
printf 'Independent native layout capture: %s\n' "$capture"
git rev-parse HEAD
git rev-parse HEAD^{tree}
rustc -vV
readelf --version | head -n 1
sha256sum Cargo.lock

# The clean default graph is an independent regression oracle, not a witness
# of every unified test graph or physical adapter qualification.
messages="$capture/default.jsonl"
cargo rustc --locked --offline -p auctioneer-core --lib \
  --message-format=json-render-diagnostics -- -C debuginfo=2 > "$messages"
jq -s -e '[.[] | select(.reason == "compiler-artifact" and
  .target.name == "auctioneer_core" and .target.kind == ["lib"])] |
  if length == 1 then .[0] else error("expected one core library artifact") end' \
  "$messages" > "$capture/default-artifact.json"
cat "$capture/default-artifact.json"
archive="$(jq -e -r '[.filenames[] | select(endswith(".rlib"))] |
  if length == 1 then .[0] else error("expected one core archive") end' \
  "$capture/default-artifact.json")"
sha256sum "$archive"
readelf --debug-dump=info --wide "$archive" > "$capture/default-dwarf.txt"
grep -n -B 5 -A 12 -E \
  'DW_AT_name.*(auction_inner|PreparedState|FundedFailure|AuctionBudget|OperatorPolicy|ModulePolicy|ModuleRequestTiming|ModuleAnalyticsTiming|SettingsMap)' \
  "$capture/default-dwarf.txt"
printf 'Layout capture complete; existing exact layout assertions still apply.\n'
