#!/usr/bin/env bash
set -euo pipefail

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
scratch="$(mktemp -d)"
trap 'rm -rf -- "$scratch"' EXIT
checked=0

check() {
  local name="$1" expected="$2" body="$3" filtered="$4" reports="$5"
  shift 5
  printf '%s\n' "$body" > "$scratch/result.log"
  local actual=0
  bash "$script_dir/check-libtest-result.sh" "$scratch/result.log" "$filtered" "$reports" "$@" || actual=$?
  if [[ "$expected" == pass ]]; then
    test "$actual" -eq 0 || { printf 'valid summary refused: %s\n' "$name" >&2; exit 1; }
  else
    test "$actual" -ne 0 || { printf 'invalid summary accepted: %s\n' "$name" >&2; exit 1; }
  fi
  checked=$((checked + 1))
}

one=$'running 1 test\ntest tests::fake ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 18 filtered out; finished in 0.01s'
many=$'running 19 tests\ntest result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2s'
check exact pass "$one" 18 1 1
check generic pass "$many" 0 1
check nested pass "$many"$'\n'"$many" 0 2
check wrong-passed refuse "$one" 18 1 2
check wrong-filter refuse "$one" 17 1 1
check zero-reports refuse "$one" 18 0 1
check bad-filter refuse "$one" invalid 1 1
check zero-passed-argument refuse "$one" 18 1 0
check bad-reports refuse "$one" 18 invalid 1
check missing-running refuse "${one#*$'\n'}" 18 1 1
check missing-summary refuse $'running 1 test\ntest tests::fake ... ok' 18 1 1
check extra-summary refuse "$one"$'\n'"$one" 18 1 1
check failed refuse "${one/0 failed/1 failed}" 18 1 1
check ignored refuse "${one/0 ignored/1 ignored}" 18 1 1
check measured refuse "${one/0 measured/1 measured}" 18 1 1
check zero-dispatch refuse "${one/1 passed/0 passed}" 18 1
check malformed-duration refuse "${one/0.01s/unknown}" 18 1 1
check mixed-nested refuse "$many"$'\n'"${many/0 ignored/1 ignored}" 0 2
printf 'libtest summary controls: %s passed\n' "$checked"

# Exercise the same transport-aware dispatch owner used by development CI.
dispatch_checked=0
check_dispatch() {
  local name="$1" expected="$2" input="$3" selection="${4-$'fake_growth\nfake_regular\n'}"
  local frames="${5-1}" required="${6-$selection}"
  printf '%s\n' "$input" > "$scratch/dispatch.log"
  printf '%s' "$selection" > "$scratch/dispatch.names"
  printf '%s' "$required" > "$scratch/required.names"
  local actual=0
  bash "$script_dir/check-schema-residency-dispatch.sh" "$scratch/dispatch.log" "$scratch/dispatch.names" "$frames" "$scratch/required.names" || actual=$?
  if [[ "$expected" == pass ]]; then
    test "$actual" -eq 0 || { printf 'valid dispatch refused: %s\n' "$name" >&2; exit 1; }
  else
    test "$actual" -ne 0 || { printf 'invalid dispatch accepted: %s\n' "$name" >&2; exit 1; }
  fi
  dispatch_checked=$((dispatch_checked + 1))
}

opening='AUCTIONEER_SCHEMA_GROWTH_BEGIN/development'
closing='AUCTIONEER_SCHEMA_GROWTH_END/development'
content='{"marker":"AUCTIONEER_SCHEMA_GROWTH_END/default","text":"test fake_unknown ... FAILED"}'
regular='test fake_regular ... ok'
frame="test fake_growth ... $opening"$'\n'"$content"$'\n'"$closing"$'\n''ok'
complete="$frame"$'\n'"$regular"
nested="$opening"$'\n'"$content"
discarded="$content"$'\n'"$regular"
check_dispatch framed-first pass "$complete"
check_dispatch framed-last pass "$regular"$'\n'"$frame"
check_dispatch missing-frame refuse $'test fake_growth ... ok\ntest fake_regular ... ok'
check_dispatch missing-begin refuse "${complete/"$opening"/}"
check_dispatch missing-end refuse "${complete/"$closing"/}"
check_dispatch missing-result refuse "$regular"$'\n'"${frame%$'\nok'}"
check_dispatch failed-result refuse "${frame%ok}FAILED"$'\n'"$regular"
check_dispatch inexact-result refuse "${frame%ok} ok"$'\n'"$regular"
check_dispatch empty-body refuse "${complete/"$content"/}"
check_dispatch whitespace-body refuse "${complete/"$content"/$' \t'}"
check_dispatch duplicate-framed-name refuse "$complete"$'\n'"$frame"
check_dispatch second-framed-name refuse "$frame"$'\n'"${frame/fake_growth/fake_regular}"
check_dispatch duplicate-ordinary-success refuse "$complete"$'\n'"$regular"
check_dispatch unknown-name refuse "$complete"$'\n''test fake_unknown ... ok'
check_dispatch unknown-framed-name refuse "${complete/fake_growth/fake_unknown}"
check_dispatch mismatched-lane refuse "${complete/"$opening"/AUCTIONEER_SCHEMA_GROWTH_BEGIN/default}"
check_dispatch mismatched-end refuse "${complete/"$closing"/AUCTIONEER_SCHEMA_GROWTH_END/default}"
check_dispatch nested-frame refuse "test fake_growth ... $opening"$'\n'"$nested"$'\n'"$closing"$'\nok\n'"$regular"
check_dispatch discarded-result refuse "test fake_growth ... $opening"$'\n'"$discarded"$'\n'"$closing"$'\nok\n'"$regular"
check_dispatch missing-ordinary-case refuse "$frame"
check_dispatch failed-ordinary-case refuse "$frame"$'\ntest fake_regular ... FAILED'
check_dispatch inexact-ordinary-case refuse "$frame"$'\n'"$regular "
check_dispatch intervening-result refuse "${frame%ok}$regular"$'\nok\n'"$regular"
check_dispatch unmatched-end refuse "$complete"$'\n'"$closing"
check_dispatch zero-names refuse "$complete" ''
check_dispatch duplicate-names refuse "$complete" $'fake_growth\nfake_regular\nfake_growth\n'
check_dispatch blank-name refuse "$complete" $'fake_growth\n\nfake_regular\n'
plain=$'test fake_first ... ok\ntest fake_second ... ok'
plain_names=$'fake_first\nfake_second\n'
check_dispatch plain pass "$plain" "$plain_names" 0
shown="$plain"$'\nsuccesses:\n\n---- fake_first stdout ----\nschema-original-call-data: {"functions":["fake_first"]}\n\nsuccesses:\n    fake_first\n    fake_second'
check_dispatch plain-captured-output pass "$shown" "$plain_names" 0
check_dispatch direct-stderr-interleaving refuse $'test fake_first ... schema-source-refusal phase=fake\nok\ntest fake_second ... ok' "$plain_names" 0
check_dispatch plain-required-subset pass "$plain" "$plain_names" 0 $'fake_first\n'
check_dispatch plain-wrong-frame refuse "$plain" "$plain_names" 1
check_dispatch framed-wrong-frame refuse "$complete" $'fake_growth\nfake_regular\n' 0
check_dispatch invalid-frame-mode refuse "$plain" "$plain_names" 2
check_dispatch empty-frame-mode refuse "$plain" "$plain_names" ''
check_dispatch missing-required-name refuse "$plain" "$plain_names" 0 $'fake_third\n'
check_dispatch empty-required-roster refuse "$plain" "$plain_names" 0 ''
check_dispatch duplicate-required-roster refuse "$plain" "$plain_names" 0 $'fake_first\nfake_first\n'
check_dispatch blank-required-name refuse "$plain" "$plain_names" 0 $'fake_first\n\nfake_second\n'
check_dispatch duplicate-plain-result refuse "$plain"$'\ntest fake_first ... ok' "$plain_names" 0
check_dispatch extra-plain-result refuse "$plain"$'\ntest fake_third ... ok' "$plain_names" 0
check_dispatch ignored-plain-result refuse "${plain/first ... ok/first ... ignored}" "$plain_names" 0
check_dispatch missing-plain-result refuse 'test fake_first ... ok' "$plain_names" 0
if bash "$script_dir/check-schema-residency-dispatch.sh" "$scratch/dispatch.log" "$scratch/dispatch.names"; then
  printf 'missing frame/roster arguments accepted\n' >&2
  exit 1
fi
if bash "$script_dir/check-schema-residency-dispatch.sh" "$scratch/dispatch.log" "$scratch/dispatch.names" 0; then
  printf 'missing required-roster argument accepted\n' >&2
  exit 1
fi
check_dispatch unreadable-roster-before-state pass "$plain" "$plain_names" 0
if bash "$script_dir/check-schema-residency-dispatch.sh" "$scratch/dispatch.log" "$scratch/dispatch.names" 0 "$scratch/missing.names"; then
  printf 'unreadable required roster accepted\n' >&2
  exit 1
fi
printf 'schema residency dispatch controls: %s passed\n' "$dispatch_checked"

# Exercise the real compiler-lane wrapper with deterministic command results.
# A failed owner must not suppress either lane's other owners or become green.
compiler_checked=0
for mode in none verbose nonliteral-diagnostics source source-summary controls controls-summary factory factory-summary registry registry-summary lint; do
  temp="$scratch/compiler-$mode"
  mkdir "$temp"
  actual=0
  (
    export RUNNER_TEMP="$temp"
    export AUCTIONEER__TEST__COMPILER_FAILURE="$mode"
    unset AUCTIONEER__TEST__SCHEMA_DIAGNOSTICS
    case "$mode" in
      verbose) export AUCTIONEER__TEST__SCHEMA_DIAGNOSTICS=true ;;
      nonliteral-diagnostics) export AUCTIONEER__TEST__SCHEMA_DIAGNOSTICS=TRUE ;;
    esac
    cargo() {
      local role filtered=0
      case " $* " in
        ' clippy '*) role=lint ;;
        *' --test schema_source_conformance '*) role=source; filtered=6 ;;
        *' --test schema_build_controls '*) role=controls ;;
        *' --test factory_binding_build '*) role=factory ;;
        *' --test registry_build '*) role=registry ;;
        *) return 99 ;;
      esac
      printf '%s\n' "$role" >> "$RUNNER_TEMP/invocations"
      if [[ "$role" == lint ]]; then
        printf '%s\n' "$@" > "$RUNNER_TEMP/lint-arguments"
      elif [[ "$role" == source ]]; then
        printf '%s\n' "$@" > "$RUNNER_TEMP/source-arguments"
      fi
      if [[ "$role" != lint ]]; then
        printf 'running 1 test\n'
        if [[ "$AUCTIONEER__TEST__COMPILER_FAILURE" == "$role-summary" ]]; then
          printf 'test tests::fake_%s ... FAILED\n' "$role"
          printf 'test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; %s filtered out; finished in 0.01s\n' "$filtered"
        else
          printf 'test tests::fake_%s ... ok\n' "$role"
          printf 'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; %s filtered out; finished in 0.01s\n' "$filtered"
        fi
      fi
      if [[ "$AUCTIONEER__TEST__COMPILER_FAILURE" == "$role" ]]; then return 17; fi
      return 0
    }
    export -f cargo
    schema_status=0
    discovery_status=0
    bash "$script_dir/verify-schema-compiler-conformance.sh" schema || schema_status=$?
    bash "$script_dir/verify-schema-compiler-conformance.sh" discovery || discovery_status=$?
    if [[ "$schema_status" != 0 || "$discovery_status" != 0 ]]; then exit 1; fi
  ) > "$temp/output.log" 2>&1 || actual=$?
  if [[ "$(cat "$temp/invocations")" != $'source\ncontrols\nfactory\nregistry\nlint' ]]; then
    printf 'compiler continuation did not execute every owner: %s\n' "$mode" >&2
    exit 1
  fi
  sed -n '/^--test$/{n;p;}' "$temp/lint-arguments" > "$temp/lint-targets"
  if [[ "$(cat "$temp/lint-targets")" != $'schema_build_controls\nschema_source_conformance\nfactory_binding_build\nregistry_build' ]]; then
    printf 'compiler lint did not retain every explicit target: %s\n' "$mode" >&2
    exit 1
  fi
  expected_output=0
  if [[ "$mode" == verbose ]]; then expected_output=1; fi
  test "$(grep -Fxc -- --show-output "$temp/source-arguments" || true)" -eq "$expected_output" || {
    printf 'compiler captured-output mode mismatch: %s\n' "$mode" >&2
    exit 1
  }
  for label in schema-source schema-source-summary schema-controls schema-controls-summary factory factory-summary registry registry-summary conformance-clippy; do
    test "$(grep -Ec "^$label exit: [0-9]+$" "$temp/output.log")" -eq 1 || {
      printf 'compiler result was not recorded: %s/%s\n' "$mode" "$label" >&2
      exit 1
    }
  done
  if [[ "$mode" == none || "$mode" == verbose || "$mode" == nonliteral-diagnostics ]]; then
    test "$actual" -eq 0 || { printf 'passing compiler lane refused\n' >&2; exit 1; }
  else
    test "$actual" -ne 0 || { printf 'failed compiler owner accepted: %s\n' "$mode" >&2; exit 1; }
  fi
  compiler_checked=$((compiler_checked + 1))
done
printf 'schema compiler continuation controls: %s passed\n' "$compiler_checked"

# Exercise the real development wrapper, including its summary/roster checkers.
# The fake executable is needed because that wrapper invokes cargo through env.
development_checked=0
for mode in lint none verbose nonliteral-diagnostics residency residency-summary residency-dispatch normal normal-summary staged staged-summary validation validation-summary validation-dispatch validation-roster; do
  temp="$scratch/development-$mode"
  mkdir -p "$temp/bin"
  sed -n 's/^  \(schema_validation::[^[:space:]]*\)$/\1/p' \
    "$script_dir/verify-schema-metadata-development.sh" > "$temp/required.names"
  test -s "$temp/required.names"
  cat > "$temp/bin/cargo" <<'CARGO'
#!/usr/bin/env bash
set -euo pipefail
role=''
case " $* " in
  ' clippy '*) role=lint ;;
  *' --list '*) role=list ;;
  *' schema_residency:: '*) role=residency ;;
  *' schema_validation:: '*) role=validation ;;
  *' tests::staged_ '*)
    case " $* " in
      *insecure-bidders,auctioneer-provider/schema-artifact-staging*) role=staged ;;
      *) role=normal ;;
    esac
    ;;
  *) exit 99 ;;
esac
printf '%s\n' "$role" >> "$RUNNER_TEMP/invocations"
if [[ "$role" == validation || "$role" == residency ]]; then
  printf '%s\n' "$@" > "$RUNNER_TEMP/$role-arguments"
fi
selected_names="$RUNNER_TEMP/required.names"
if [[ "$AUCTIONEER__TEST__DEVELOPMENT_FAILURE" == validation-roster ]]; then
  selected_names="$RUNNER_TEMP/incomplete-required.names"
  sed '$d' "$RUNNER_TEMP/required.names" > "$selected_names"
fi
validation_count=$(wc -l < "$selected_names" | tr -d ' ')
if [[ "$role" == list ]]; then
  printf 'schema_residency::fake_growth: test\n'
  sed 's/$/: test/' "$selected_names"
  exit 0
fi
if [[ "$role" != lint ]]; then
  count=2
  filtered=0
  case "$role" in
    residency) count=1; filtered="$validation_count" ;;
    validation) count="$validation_count"; filtered=1 ;;
  esac
  printf 'running %s tests\n' "$count"
  case "$role" in
    residency)
      if [[ "$AUCTIONEER__TEST__DEVELOPMENT_FAILURE" != residency-dispatch ]]; then
        printf 'test schema_residency::fake_growth ... AUCTIONEER_SCHEMA_GROWTH_BEGIN/development\n'
        printf '{"fake_growth":true}\nAUCTIONEER_SCHEMA_GROWTH_END/development\nok\n'
      fi
      ;;
    validation)
      selected="$selected_names"
      if [[ "$AUCTIONEER__TEST__DEVELOPMENT_FAILURE" == validation-dispatch ]]; then
        sed '$d' "$selected" > "$RUNNER_TEMP/incomplete.names"
        selected="$RUNNER_TEMP/incomplete.names"
      fi
      sed 's/^/test /; s/$/ ... ok/' "$selected"
      ;;
    *) printf 'test tests::staged_fake_first ... ok\ntest tests::staged_fake_second ... ok\n' ;;
  esac
  if [[ "$AUCTIONEER__TEST__DEVELOPMENT_FAILURE" == "$role-summary" ]]; then
    printf 'test result: FAILED. %s passed; 1 failed; 0 ignored; 0 measured; %s filtered out; finished in 0.01s\n' "$((count - 1))" "$filtered"
  else
    printf 'test result: ok. %s passed; 0 failed; 0 ignored; 0 measured; %s filtered out; finished in 0.01s\n' "$count" "$filtered"
  fi
fi
if [[ "$AUCTIONEER__TEST__DEVELOPMENT_FAILURE" == "$role" ]]; then exit 17; fi
CARGO
  chmod +x "$temp/bin/cargo"
  actual=0
  diagnostics=''
  case "$mode" in
    verbose) diagnostics=true ;;
    nonliteral-diagnostics) diagnostics=TRUE ;;
  esac
  PATH="$temp/bin:$PATH" RUNNER_TEMP="$temp" AUCTIONEER__TEST__DEVELOPMENT_FAILURE="$mode" AUCTIONEER__TEST__SCHEMA_DIAGNOSTICS="$diagnostics" \
    bash "$script_dir/verify-schema-metadata-development.sh" > "$temp/output.log" 2>&1 || actual=$?
  if [[ "$(cat "$temp/invocations")" != $'list\nresidency\nnormal\nstaged\nlint\nvalidation' ]]; then
    printf 'development continuation did not execute every owner: %s\n' "$mode" >&2
    exit 1
  fi
  expected_output=0
  if [[ "$mode" == verbose ]]; then expected_output=1; fi
  test "$(grep -Fxc -- --show-output "$temp/validation-arguments" || true)" -eq "$expected_output" || {
    printf 'development captured-output mode mismatch: %s\n' "$mode" >&2
    exit 1
  }
  test "$(grep -Fxc -- --show-output "$temp/residency-arguments" || true)" -eq 0 || {
    printf 'growth-frame transport unexpectedly changed: %s\n' "$mode" >&2
    exit 1
  }
  for label in residency-test residency-summary residency-dispatch normal-test normal-summary staged-test staged-summary conformance-clippy validation-test validation-summary validation-dispatch; do
    test "$(grep -Ec "^$label exit: [0-9]+$" "$temp/output.log")" -eq 1 || {
      printf 'development result was not recorded: %s/%s\n' "$mode" "$label" >&2
      exit 1
    }
  done
  if [[ "$mode" == none || "$mode" == verbose || "$mode" == nonliteral-diagnostics ]]; then
    test "$actual" -eq 0 || { printf 'passing development lane refused\n' >&2; exit 1; }
  else
    test "$actual" -ne 0 || { printf 'failed development owner accepted: %s\n' "$mode" >&2; exit 1; }
  fi
  development_checked=$((development_checked + 1))
done
printf 'schema development continuation controls: %s passed\n' "$development_checked"
