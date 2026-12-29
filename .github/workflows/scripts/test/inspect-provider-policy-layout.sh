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

messages="$capture/default.jsonl"
cargo rustc --locked --offline -p auctioneer-core --lib \
  --message-format=json-render-diagnostics -- -C debuginfo=2 > "$messages"
jq -s -e '[.[] | select(.reason == "compiler-artifact" and
  .target.name == "auctioneer_core" and .target.kind == ["lib"])] |
  if length == 1 then .[0] else error("expected one core library artifact") end' \
  "$messages" > "$capture/default-artifact.json"
jq '{reason, features, profile, fresh, target: {name: .target.name, kind: .target.kind}}' \
  "$capture/default-artifact.json"
archive="$(jq -e -r '[.filenames[] | select(endswith(".rlib"))] |
  if length == 1 then .[0] else error("expected one core archive") end' \
  "$capture/default-artifact.json")"
printf 'Core archive SHA-256: %s\n' "$(sha256sum "$archive" | awk '{print $1}')"
readelf --debug-dump=info --wide "$archive" \
  > "$capture/default-dwarf.txt" 2> "$capture/reader-errors.txt"
if [[ -s "$capture/reader-errors.txt" ]]; then
  printf 'DWARF reader diagnostics prevent an independent layout witness\n' >&2
  while IFS= read -r line; do
    printf '%s\n' "${line//"$archive"/CORE_ARCHIVE}" >&2
  done < "$capture/reader-errors.txt"
  exit 1
fi
grep -n -B 5 -A 12 -E \
  'DW_AT_name.*(auction_inner|PreparedState|PreparedModules|FundedFailure|AuctionBudget|OperatorPolicy|ModulePolicy|ModuleRequestTiming|ModuleAnalyticsTiming|SettingsMap)' \
  "$capture/default-dwarf.txt"
printf 'Layout capture complete; all existing exact layout assertions still apply.\n'
