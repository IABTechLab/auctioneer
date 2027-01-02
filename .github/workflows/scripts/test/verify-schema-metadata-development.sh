#!/usr/bin/env bash
set -euo pipefail

# Reuse this lane's normal insecure binary, but prove the prefix runs every
# listed ownership case exactly once instead of accepting a zero-test filter.
cargo_args=(--locked -p auctioneer-provider --features insecure-bidders --test schema_source_conformance)
env -u AUCTIONEER__TEST__EXPECT_SCHEMA_ARTIFACT cargo test "${cargo_args[@]}" -- --list --format terse > "$RUNNER_TEMP/schema-residency-all.list"
sed -n 's/: test$//p' "$RUNNER_TEMP/schema-residency-all.list" | LC_ALL=C sort > "$RUNNER_TEMP/schema-residency-all.names"
total=$(wc -l < "$RUNNER_TEMP/schema-residency-all.names" | tr -d ' ')
test "$(LC_ALL=C sort -u "$RUNNER_TEMP/schema-residency-all.names" | wc -l | tr -d ' ')" -eq "$total"
validation_required=(
  schema_validation::handoff::tests::same_capture_is_required
  schema_validation::handoff::tests::every_child_requires_exactly_one_owner
  schema_validation::handoff::tests::caller_context_is_not_a_regex_child
  schema_validation::handoff::tests::zero_regex_declarations_still_require_work_and_stack
  schema_validation::handoff::tests::actual_bodies_require_the_descriptor_capture
  schema_validation::handoff::tests::body_receipts_reject_changed_owner_and_expansion
  schema_validation::handoff::tests::seed_and_options_drift_cannot_reuse_body_authority
  schema_validation::handoff::tests::unrelated_nonempty_syntax_cannot_replace_pristine_body
  schema_validation::handoff::source::tests::actual_sources_are_consumed_inside_the_bound_window
  schema_validation::handoff::source::tests::replay_reuses_immutable_source_storage_without_caching_observations
  schema_validation::handoff::source::tests::source_data_copy_on_write_detaches_only_the_changed_file
  schema_validation::type_support::tests::normalized_parent_binding_refuses_each_semantic_drift
  schema_validation::type_support::manifest::tests::model_manifest_requires_exact_paths_kind_and_checked_source_digests
  schema_validation::type_support::graph::tests::own_type_closure_retains_wrappers_payloads_and_nominal_identity
  schema_validation::type_support::graph::tests::own_type_closure_refuses_unknown_shadowed_conditional_and_recursive_inputs
  schema_validation::type_support::graph::tests::lexical_expansions_and_shadowed_derive_prefixes_refuse
  schema_validation::type_support::witness::tests::field_move_requires_an_unconditional_exact_field_extraction
  schema_validation::type_support::witness::tests::empty_drop_requires_an_unconditional_negative_needs_drop_assertion
  schema_validation::type_support::witness::tests::generic_payload_requires_an_unconstrained_exhaustive_move_and_reference
  schema_validation::type_support::witness::resolved::tests::idiomatic_witnesses_require_resolved_types_and_exact_scoped_primitives
  schema_validation::type_support::metadata::tests::compiled_metadata_retains_owned_agreement_without_collapsing_ownership
  schema_validation::type_support::metadata::tests::compiled_metadata_refuses_field_signature_drift
  schema_validation::type_support::metadata::tests::compiled_metadata_refuses_child_and_declaration_drift
  schema_validation::type_support::metadata::tests::compiled_metadata_checks_source_wire_attributes
  schema_validation::type_support::metadata::tests::compiled_metadata_checks_forwarding_without_erasing_nominals
  schema_validation::handoff::source::tests::compiler_identity_must_match_the_sealed_seed
  schema_validation::handoff::source::tests::source_roster_and_consumed_bytes_refuse_drift
  schema_validation::handoff::source::tests::interpretation_errors_still_close_the_source_window
  schema_validation::operations::tests::unclassified_call_refuses_completion
  schema_validation::operations::tests::changed_branch_multiplicity_changes_the_recipe
  schema_validation::operations::tests::deep_boolean_source_preserves_every_occurrence
  schema_validation::operations::tests::non_regex_declaration_has_a_nonempty_closure
  schema_validation::operations::model::tests::option_try_retains_each_tag_decision
  schema_validation::operations::tests::changed_primitive_semantics_is_not_approved_by_rehashing
  schema_validation::operations::tests::expiry_binding_is_explicit
  schema_validation::operations::tests::unknown_callback_is_not_a_free_source_edge
  schema_validation::operations::tests::new_nested_literal_owner_requires_a_supported_proof
  schema_validation::operations::tests::cold_entropy_has_exact_identity_lifetime_and_nonfree_obligations
  schema_validation::operations::premises::tests::complete_synthetic_packet_is_accepted_but_unqualified
  schema_validation::operations::premises::tests::captured_engine_identity_and_features_require_the_frozen_dependency_profile
  schema_validation::operations::premises::tests::scalar_serializer_providers_are_frozen_before_population_arithmetic
  schema_validation::operations::premises::tests::packet_and_bound_identity_drift_refuse_without_workload_input
  schema_validation::operations::premises::tests::dependency_versions_and_checksums_refuse_independently
  schema_validation::operations::premises::tests::regex_and_compiler_patch_drift_refuse_independently
  schema_validation::operations::premises::tests::dependency_features_require_exact_sets_without_workload_input
  schema_validation::operations::premises::tests::each_cap_drift_refuses_without_workload_input
  schema_validation::operations::premises::tests::search_mode_dimensions_refuse_independently
  schema_validation::operations::premises::tests::missing_numeric_constants_refuse_without_workload_input
  schema_validation::operations::premises::tests::changed_numeric_constants_require_rereview
  schema_validation::operations::premises::programs::tests::descriptor_order_and_exact_patterns_drive_certificate_construction
  schema_validation::operations::premises::programs::tests::every_program_requires_one_history_before_any_certificate_call
  schema_validation::operations::premises::programs::tests::finite_histories_refuse_missing_zero_and_overflow_before_derivation
  schema_validation::operations::premises::programs::tests::identical_patterns_do_not_merge_distinct_program_histories
  schema_validation::operations::premises::effects::tests::program_effects_keep_units_and_intermediate_owners_disjoint
  schema_validation::operations::premises::effects::tests::search_steps_and_cache_histories_vary_independently
  schema_validation::operations::premises::effects::tests::zero_work_still_requires_the_packet_and_per_history_bounds
  schema_validation::operations::premises::effects::tests::invalid_program_populations_and_each_overflow_refuse
  schema_validation::operations::premises::effects::tests::scalar_effects_cover_only_reached_prechecked_operands
  schema_validation::operations::premises::effects::tests::uuid_length_guard_precedes_dispatch_and_parse_effects
  schema_validation::tests::current_body_shapes_have_declared_operation_obligations
  schema_validation::report::tests::current_source_covers_every_discovered_owner
  schema_validation::report::tests::canonical_report_rejects_retired_and_hybrid_fields
  schema_validation::report::tests::retired_assembly_has_no_active_callers
  schema_validation::report::tests::unqualified_source_never_grants_serving_permission
  schema_validation::observations::tests::fake_cache_phase_accounts_for_prior_storage_and_transient_growth_independently
  schema_validation::observations::tests::fake_cache_population_covers_every_owner_input_verdict_and_release
  schema_validation::public_names::tests::every_public_name_has_exact_schema_disposition
  schema_validation::work::tests::dimensions_vary_independently
  schema_validation::work::tests::expiry_prefixes_bound_real_call_sites
  schema_validation::work::tests::attempts_before_admission_are_charged
  schema_validation::work::tests::branches_and_callbacks_have_source_derived_multiplicity
  schema_validation::work::tests::late_failure_includes_cleanup
  schema_validation::work::tests::overflow_refuses
  schema_validation::work::caller::tests::original_impressions_follow_both_core_admission_representations
  schema_validation::work::caller::tests::bidder_cap_records_clamp_then_nonzero_effective_cap
  schema_validation::work::caller::tests::scope_gates_do_not_discharge_retention_or_cleanup
  schema_validation::work::caller::tests::schema_receiver_chain_keeps_option_callback_and_json_field_frames
  schema_validation::work::caller::tests::schema_receiver_coverage_reaches_count_path_and_callback_refusals
  schema_validation::stack::source::tests::explicit_stack_call_census_requires_each_named_owner_and_dependency
  schema_validation::report::tests::dispatcher_literal_match_has_an_independent_whole_operation_row
  schema_validation::report::tests::current_work_completion_refuses_a_missing_premise_without_target_layout_data
  schema_validation::report::tests::current_storage_refuses_a_missing_real_primitive_effect_and_draft4_work_owner
  schema_validation::report::correspondence::tests::fake_declaration_coefficients_and_q_have_an_independent_literal_oracle
  schema_validation::work::caller::tests::missing_and_rehashed_caller_sources_refuse_at_zero_attempts
  schema_validation::work::partition::tests::disjoint_children_across_helpers_have_linear_coefficients
  schema_validation::work::partition::tests::ancestor_rescans_require_source_bound_cap_lifting
  schema_validation::work::partition::tests::changed_iteration_and_call_bindings_are_refused
  schema_validation::work::partition::tests::parameterized_calls_preserve_instance_and_cache_bindings
  schema_validation::work::partition::tests::object_entry_values_partition_across_parameterized_helpers
  schema_validation::work::partition::tests::object_ancestor_rescans_require_key_funded_cap_lifting
  schema_validation::work::partition::tests::cache_and_object_binder_drift_are_independently_refused
  schema_validation::work::partition::coupled_tests::coupled_factories_keep_constant_work_separate_from_input_traversals
  schema_validation::work::partition::coupled_tests::factory_readiness_prefixes_and_source_duties_survive_zero_entries
  schema_validation::work::partition::coupled_tests::coupled_factory_bindings_and_overflow_refuse_independently
  schema_validation::work::partition::coupled_tests::input_tests::coupled_input_keeps_factory_and_validation_populations_separate
  schema_validation::work::partition::coupled_tests::input_tests::object_pass_locals_require_exact_source_bindings
  schema_validation::work::partition::coupled_tests::input_tests::coupled_input_source_checks_and_overflow_survive_zero_validations
  schema_validation::work::partition::coupled_tests::input_tests::emitted_protocols_keep_scalar_and_optional_callback_coefficients
  schema_validation::work::partition::coupled_tests::input_tests::emitted_protocol_bindings_refuse_at_zero_validations
  schema_validation::work::partition::coupled_tests::input_tests::erased_wrappers_change_only_expression_addresses
  schema_validation::work::partition::coupled_tests::input_tests::search_tests::search_sites_bind_programs_and_independent_populations
  schema_validation::work::partition::coupled_tests::input_tests::search_tests::repeated_helpers_and_distinct_sites_preserve_search_multiplicity
  schema_validation::work::partition::coupled_tests::input_tests::search_tests::search_refusals_and_overflow_survive_zero_workload
  schema_validation::work::prefix::tests::rejected_preflight_prefixes_remain_charged
  schema_validation::work::prefix::tests::keys_and_string_prechecks_bound_partial_prefixes
  schema_validation::work::prefix::tests::iterator_population_and_recursion_axes_remain_distinct
  schema_validation::work::prefix::tests::counter_protocol_source_drift_and_overflow_refuse
  schema_validation::work::prefix::tests::scalar_input_links_are_required_at_zero_and_one_preflights
  schema_validation::work::prefix::tests::scalar_source_refusals_survive_zero_preflights
  schema_validation::work::prefix::tests::scalar_prefix_failures_preserve_counts_transactionally
  schema_validation::work::prefix::scalar::tests::string_framing_bounds_rejected_prefixes
  schema_validation::work::prefix::scalar::tests::concrete_counter_protocol_requires_scalar_dispatch
  schema_validation::work::prefix::scalar::tests::missing_and_rehashed_scalar_sources_refuse_at_zero_attempts
  schema_validation::work::entropy::tests::constructor_default_and_std_identity_are_required
  schema_validation::work::entropy::tests::ordered_seed_prefixes_include_eager_inactive_siblings
  schema_validation::work::entropy::tests::hostname_seed_work_accumulates_and_overflow_refuses
  schema_validation::storage::source::tests::actual_cache_lifetimes_cover_discovered_owners
  schema_validation::storage::source::tests::initializer_order_preserves_complete_sibling_prefixes
  schema_validation::storage::source::tests::cache_escape_reset_clone_and_rebind_are_refused
  schema_validation::storage::source::tests::zero_cache_owner_still_requires_wrapper_and_callback_obligations
  schema_validation::storage::tests::fallback_is_covered_once
  schema_validation::storage::tests::heap_terms_and_inline_wrapper_vary_independently
  schema_validation::storage::tests::an_added_live_owner_overlaps_siblings_and_inline_wrapper
  schema_validation::storage::tests::disjoint_phase_peaks_and_intermediate_release_are_enforced
  schema_validation::storage::tests::exact_release_rejects_missing_early_late_and_duplicate_events
  schema_validation::storage::tests::serial_calls_do_not_multiply_peak
  schema_validation::storage::tests::overlap_change_invalidates_serial_composition
  schema_validation::storage::tests::duplicate_ownership_is_not_a_disjoint_live_child
  schema_validation::storage::tests::checked_sums_reject_heap_and_combined_overflow
  schema_validation::storage::tests::lifetimes_require_ordered_in_trace_release_states
  schema_validation::storage::tests::missing_and_invalid_states_are_not_zero_storage_proofs
  schema_validation::storage::tests::structural_and_release_refusals_precede_arithmetic
  schema_validation::storage::tests::coverage_requires_exact_obligations_and_live_heap_parents
  schema_validation::storage::tests::owner_names_are_unique_and_allocation_aliases_must_not_overlap
  schema_validation::storage::tests::combined_peak_uses_same_state_not_independent_maxima
  schema_validation::stack::tests::nested_calls_sum_and_alternatives_take_max
  schema_validation::stack::tests::instance_and_schema_depth_are_independent
  schema_validation::stack::tests::heap_stack_records_are_not_frames
  schema_validation::stack::tests::missing_common_edge_differs_from_missing_target_fact
  schema_validation::stack::tests::each_frame_owner_and_target_slot_is_independently_required
  schema_validation::stack::tests::abi_and_panic_mode_must_match
  schema_validation::stack::tests::expiry_callback_facts_are_nonzero_and_identity_bound
  schema_validation::stack::tests::expiry_work_storage_and_frame_dimensions_vary_independently
  schema_validation::stack::tests::checked_overflow_refuses_instead_of_wrapping
  schema_validation::stack::source::tests::actual_stack_roots_and_call_sites_match_the_capture
  schema_validation::stack::source::tests::stack_paths_separate_calls_arguments_and_alternatives
  schema_validation::stack::source::tests::callbacks_and_opaque_stack_duties_are_not_inline_loops
  schema_validation::stack::source::tests::source_cycles_and_missing_callees_are_not_target_frame_gaps
  schema_validation::admission::tests::missing_common_proof_cannot_complete
  schema_validation::admission::tests::hypothetical_facts_cannot_qualify
  schema_validation::admission::tests::component_ratios_are_not_cpu_weights
  schema_validation::admission::tests::coefficient_boundaries_vary_independently
  schema_validation::admission::tests::uncharged_attempts_survive_zero_debit
  schema_validation::admission::tests::shape_complete_cannot_qualify_policy
  schema_validation::admission::tests::missing_target_facts_cannot_be_zero
  schema_validation::admission::tests::retired_candidate_cannot_supply_costs
  schema_validation::admission::tests::existing_policy_tuple_is_checked_independently
  schema_validation::admission::tests::declaration_maxima_preserve_components
  schema_validation::admission::tests::checked_arithmetic_refuses_overflow
)
printf '%s\n' "${validation_required[@]}" > "$RUNNER_TEMP/schema-validation-required.names"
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

verify_owner() {
  local owner="$1" names log selected frames required result=0 label
  local output_args=()
  label="${owner#schema_}"
  names="$RUNNER_TEMP/$owner-selected.names"
  log="$RUNNER_TEMP/$owner-development.log"
  if ! {
    grep "^$owner::" "$RUNNER_TEMP/schema-residency-all.names" > "$names" &&
      selected=$(wc -l < "$names" | tr -d ' ') &&
      test "$selected" -gt 0 &&
      test "$total" -ge "$selected" &&
      test "$(LC_ALL=C sort -u "$names" | wc -l | tr -d ' ')" -eq "$selected"
  }; then
    record_status "$label-selection" 1
    return 0
  fi
  if [[ "$owner" == schema_residency ]]; then
    frames=1
    required="$names"
  else
    frames=0
    required="$RUNNER_TEMP/schema-validation-required.names"
    if [[ "${AUCTIONEER__TEST__SCHEMA_DIAGNOSTICS:-}" == true ]]; then
      output_args+=(--show-output)
    fi
  fi
  env -u AUCTIONEER__TEST__EXPECT_SCHEMA_ARTIFACT cargo test "${cargo_args[@]}" "$owner::" -- --test-threads=1 "${output_args[@]}" 2>&1 | tee "$log" || result=$?
  record_status "$label-test" "$result"
  run_check "$label-summary" bash .github/workflows/scripts/test/check-libtest-result.sh "$log" "$((total - selected))" 1 "$selected"
  run_check "$label-dispatch" bash .github/workflows/scripts/test/check-schema-residency-dispatch.sh "$log" "$names" "$frames" "$required"
}

check_staged_summary() {
  test "$(grep -Ec '^running [0-9]+ tests?$' "$1")" -eq 1 &&
    grep -Fxq 'running 2 tests' "$1" &&
    test "$(grep -c '^test result:' "$1")" -eq 1 &&
    grep -Eq '^test result: ok\. 2 passed; 0 failed; 0 ignored; 0 measured; [0-9]+ filtered out; finished in [0-9]+(\.[0-9]+)?s$' "$1"
}

verify_staged() {
  local mode="$1" log result=0
  log="$RUNNER_TEMP/schema-metadata-development-$mode.log"
  if [[ "$mode" == normal ]]; then
    env -u AUCTIONEER__TEST__EXPECT_SCHEMA_ARTIFACT cargo test --locked -p auctioneer-provider --features insecure-bidders --test schema_source_conformance tests::staged_ -- --test-threads=1 2>&1 | tee "$log" || result=$?
  else
    env AUCTIONEER__TEST__EXPECT_SCHEMA_ARTIFACT=unqualified cargo test --locked -p auctioneer-provider --features insecure-bidders,auctioneer-provider/schema-artifact-staging --test schema_source_conformance tests::staged_ -- --test-threads=1 2>&1 | tee "$log" || result=$?
  fi
  record_status "$mode-test" "$result"
  run_check "$mode-summary" check_staged_summary "$log"
}

verify_owner schema_residency
verify_staged normal
verify_staged staged
run_check conformance-clippy env -u AUCTIONEER__TEST__EXPECT_SCHEMA_ARTIFACT cargo clippy "${cargo_args[@]}" -- -D warnings
verify_owner schema_validation
exit "$failed"
