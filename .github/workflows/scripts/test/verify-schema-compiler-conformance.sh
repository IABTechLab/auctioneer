#!/usr/bin/env bash
set -euo pipefail

lane="${1:-all}"
if [[ $# -gt 1 ]]; then
  printf 'Usage: %s [all|schema|settings|exports|discovery]\n' "$0" >&2
  exit 2
fi
case "$lane" in
  all)
    targets=(schema_build_controls schema_source_conformance factory_binding_build registry_build generated_settings insecure_bidders_snapshot response_body_is_sealed feature_exports_source_conformance)
    ;;
  schema) targets=(schema_source_conformance) ;;
  settings) targets=(generated_settings) ;;
  exports) targets=(insecure_bidders_snapshot response_body_is_sealed feature_exports_source_conformance) ;;
  discovery) targets=(schema_build_controls schema_source_conformance factory_binding_build registry_build) ;;
  *)
    printf 'Usage: %s [all|schema|settings|exports|discovery]\n' "$0" >&2
    exit 2
    ;;
esac

# Count both reports when a full target forwards its child contract's output.
check_complete() {
  bash "$(dirname -- "${BASH_SOURCE[0]}")/check-libtest-result.sh" "$@"
}

failed=0
record_status() {
  printf '%s exit: %s\n' "$1" "$2"
  if [[ "$2" != 0 ]]; then failed=1; fi
  return 0
}

run_check() {
  local label="$1" result=0
  shift
  "$@" || result=$?
  record_status "$label" "$result"
}

if [[ "$lane" == all || "$lane" == settings ]]; then
  cargo test --locked -p auctioneer-provider --test generated_settings -- \
    --test-threads=1 2>&1 | tee "$RUNNER_TEMP/generated-settings.log"
  check_complete "$RUNNER_TEMP/generated-settings.log" 0 2
fi

if [[ "$lane" == all || "$lane" == exports ]]; then
  cargo test --locked -p auctioneer-provider --test insecure_bidders_snapshot -- \
    --test-threads=1 2>&1 | tee "$RUNNER_TEMP/insecure-bidders-snapshot.log"
  check_complete "$RUNNER_TEMP/insecure-bidders-snapshot.log" 0

  cargo test --locked -p auctioneer-provider --test response_body_is_sealed -- \
    --test-threads=1 2>&1 | tee "$RUNNER_TEMP/response-body-is-sealed.log"
  check_complete "$RUNNER_TEMP/response-body-is-sealed.log" 0

  cargo test --locked -p auctioneer-provider --test feature_exports_source_conformance -- \
    --test-threads=1 2>&1 | tee "$RUNNER_TEMP/feature-exports-source-conformance.log"
  check_complete "$RUNNER_TEMP/feature-exports-source-conformance.log" 0
fi

if [[ "$lane" == all || "$lane" == schema ]]; then
  # Keep the real source replay in this lane. The existing discovery lane
  # owns synthetic compiler controls and default-feature explicit lint.
  output_args=()
  if [[ "${AUCTIONEER__TEST__SCHEMA_DIAGNOSTICS:-}" == true ]]; then
    output_args+=(--show-output)
  fi
  source_status=0
  cargo test --locked -p auctioneer-provider --test schema_source_conformance -- \
    --test-threads=1 "${output_args[@]}" \
    --skip tests::actual_application_artifacts_axum_retain_every_selected_validator_in_both_feature_lanes \
    --skip tests::actual_application_artifacts_cloudflare_retain_every_selected_validator_in_both_feature_lanes \
    --skip tests::actual_application_artifacts_fastly_retain_every_selected_validator_in_both_feature_lanes \
    --skip tests::actual_application_artifacts_spin_retain_every_selected_validator_in_both_feature_lanes \
    --skip tests::compiler_private_layout_facts_cover_native_and_every_guest_abi \
    --skip tests::selected_schema_probe_links_and_executes_the_source_bound_cohort \
    2>&1 | tee "$RUNNER_TEMP/schema-source-compiler.log" || source_status=$?
  record_status schema-source "$source_status"
  run_check schema-source-summary check_complete "$RUNNER_TEMP/schema-source-compiler.log" 6
fi

if [[ "$lane" == all || "$lane" == discovery ]]; then
  controls_status=0
  cargo test --locked -p auctioneer-provider --test schema_build_controls -- \
    --test-threads=1 2>&1 | tee "$RUNNER_TEMP/schema-controls.log" || controls_status=$?
  record_status schema-controls "$controls_status"
  run_check schema-controls-summary check_complete "$RUNNER_TEMP/schema-controls.log" 0
fi

if [[ "$lane" == all || "$lane" == discovery ]]; then
  factory_status=0
  cargo test --locked -p auctioneer-provider --test factory_binding_build -- \
    --test-threads=1 2>&1 | tee "$RUNNER_TEMP/factory-binding-build.log" || factory_status=$?
  record_status factory "$factory_status"
  run_check factory-summary check_complete "$RUNNER_TEMP/factory-binding-build.log" 0

  registry_status=0
  cargo test --locked -p auctioneer-provider --test registry_build -- \
    --test-threads=1 2>&1 | tee "$RUNNER_TEMP/registry-build.log" || registry_status=$?
  record_status registry "$registry_status"
  run_check registry-summary check_complete "$RUNNER_TEMP/registry-build.log" 0
fi

# `test = false` also removes these targets from broad Clippy selection.
# Default-feature source lint has one owner in discovery, independently of
# the long source replay. Development-feature lint stays in its existing owner.
if [[ "$lane" != schema ]]; then
  clippy_targets=()
  for target in "${targets[@]}"; do
    clippy_targets+=(--test "$target")
  done
  run_check conformance-clippy cargo clippy --locked -p auctioneer-provider "${clippy_targets[@]}" -- -D warnings
fi
exit "$failed"
