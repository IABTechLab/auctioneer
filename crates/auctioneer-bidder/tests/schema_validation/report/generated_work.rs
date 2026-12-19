//! Generated V/factory source expression only. Native/Budget/Input/Counter
//! and S1/S2 remain with their original separate report owners.

use super::{Bodies, Refusal, StorageWorkFacts, collect_generated_helper_inputs, correspondence};
use super::{CoordinatorSourceWork, ReportInspection, admission, work};
use crate::schema_validation::operations::premises::generated::{
    GeneratedLayoutKey, GeneratedTransferOperand, GeneratedWorkLayouts,
};
use crate::schema_validation::operations::premises::generated::{GeneratedWorkSource, symbolic};
use crate::schema_validation::operations::source_syntax::OriginalCall;
use crate::schema_validation::work::source_events::Population;

type SourceProjections = (
    Result<GeneratedWorkSource, Refusal>,
    Result<correspondence::SourceShape, Refusal>,
    Result<super::dispatcher_work::OwnedDispatcherWork, Refusal>,
);

pub(super) fn source_projections(
    bodies: &Bodies<'_>,
    facts: Option<StorageWorkFacts<'_>>,
    policy: &Result<[u64; 3], admission::SourceArithmeticRefusal>,
    coordinator: &Result<CoordinatorSourceWork, Refusal>,
) -> SourceProjections {
    let source = facts.map_or(Err(Refusal::HelperWork), |inputs| {
        source_projection(bodies, inputs)
    });
    let shape = facts.map_or(Err(Refusal::HelperWork), |inputs| {
        shape_projection(&source, policy, coordinator, inputs)
            .inspect_err(|_error| work::source_refusal("shape/projection", None))
    });
    let dispatch = facts.map_or(Err(Refusal::HelperWork), |inputs| {
        let generated = source.as_ref().map_err(|error| *error)?;
        let forwarder = inputs
            .calls
            .validation_forwarding_source
            .as_ref()
            .ok_or(Refusal::HelperWork)?;
        super::dispatcher_work::project(bodies, inputs, forwarder, generated)
            .map_err(|_error| Refusal::HelperWork)
    });
    (source, shape, dispatch)
}

#[cfg(test)]
use crate::schema_validation::operations::WorkLedger;

pub(super) fn source_projection(
    bodies: &Bodies<'_>,
    facts: StorageWorkFacts<'_>,
) -> Result<GeneratedWorkSource, Refusal> {
    // Reuse the existing sealed-body/Recipe/cap/population correspondence.
    collect_generated_helper_inputs(bodies, facts)
        .inspect_err(|_error| work::source_refusal("generated/helper_inputs", None))?;
    let formats = facts
        .format_stack
        .as_ref()
        .map_err(|_error| Refusal::HelperWork)?;
    let source = facts
        .numeric
        .generated()
        .generated_work_source(facts.histories, formats, facts.calls)
        .inspect_err(|_error| work::source_refusal("generated/source_builder", None))
        .map_err(|_error| Refusal::HelperWork)?;
    let expression = symbolic::fold(
        &facts.numeric.generated(),
        &source,
        facts.histories,
        formats,
        facts.calls,
    )
    .inspect_err(|_error| work::source_refusal("generated/symbolic_fold", None))
    .map_err(|_error| Refusal::HelperWork)?;
    symbolic::common_domain(&source, &expression)
        .inspect_err(|_error| work::source_refusal("generated/common_domain", None))
        .map_err(|_error| Refusal::HelperWork)?;
    Ok(source)
}

pub(super) fn shape_projection(
    input: &Result<GeneratedWorkSource, Refusal>,
    policy: &Result<[u64; 3], admission::SourceArithmeticRefusal>,
    coordinator: &Result<CoordinatorSourceWork, Refusal>,
    facts: StorageWorkFacts<'_>,
) -> Result<correspondence::SourceShape, Refusal> {
    let source = input.as_ref().map_err(|error| *error)?;
    let formats = facts
        .format_stack
        .as_ref()
        .map_err(|_error| Refusal::HelperWork)?;
    let expression = symbolic::fold(
        &facts.numeric.generated(),
        source,
        facts.histories,
        formats,
        facts.calls,
    )
    .inspect_err(|_error| work::source_refusal("shape/symbolic_fold", None))
    .map_err(|_error| Refusal::HelperWork)?;
    let origin = coordinator.as_ref().map_err(|error| *error)?;
    correspondence::derive(
        &expression,
        *policy.as_ref().map_err(|_error| Refusal::HelperWork)?,
        generated_admission_gate(origin, facts.calls)
            .inspect_err(|_error| work::source_refusal("shape/admission_gate", None))?,
        origin,
    )
    .inspect_err(|_error| work::source_refusal("shape/derive", None))
    .map_err(|_error| Refusal::HelperWork)
}

#[cfg(test)]
pub(super) fn assert_source_projection_diagnostics(inspection: &ReportInspection) {
    let formats = inspection.format_stack.as_ref().unwrap();
    let source = inspection
        .numeric
        .generated()
        .generated_work_source(&inspection.histories, formats, &inspection.calls)
        .unwrap_or_else(|error| panic!("generated_work_source: {error:?}"));
    let expression = symbolic::fold(
        &inspection.numeric.generated(),
        &source,
        &inspection.histories,
        formats,
        &inspection.calls,
    )
    .unwrap_or_else(|error| panic!("generated source fold: {error:?}"));
    symbolic::common_domain(&source, &expression)
        .unwrap_or_else(|error| panic!("generated source common_domain: {error:?}"));
}

#[cfg(test)]
pub(super) fn assert_numeric_consistency(inspection: &super::ReportInspection) {
    super::preflight_work::assert_inspection(inspection);
    super::dispatcher_work::assert_actual_source_controls(
        inspection
            .derivations
            .work_plans
            .dispatcher
            .as_ref()
            .unwrap(),
        &inspection.numeric,
        inspection
            .derivations
            .work_plans
            .generated
            .as_ref()
            .unwrap(),
    );
    let source = inspection
        .derivations
        .work_plans
        .generated
        .as_ref()
        .unwrap();
    let prior = inspection.derivations.engine_source_work.as_ref().unwrap();
    // Synthetic positive substitution is arithmetic DATA, not a native or
    // guest layout claim. Missing and zero-layout refusals remain unchanged.
    let transfers = source
        .layout_requirements()
        .unwrap()
        .into_iter()
        .filter(|key| *key != GeneratedLayoutKey::MetaCache)
        .map(|key| {
            (
                key,
                GeneratedTransferOperand {
                    inline_bytes: Some(1),
                    handoffs_upper: 4,
                },
            )
        })
        .collect();
    let layouts = GeneratedWorkLayouts {
        cache_inline_bytes: Some(super::component_cache_inline_bytes()),
        transfers,
    };
    super::attempts::assert_inspection(inspection, &layouts);
    let complete = inspection
        .numeric
        .generated()
        .generated_boundary_work(&inspection.histories, &layouts, &source.formats)
        .unwrap();
    let shape = inspection.derivations.work_plans.shape.as_ref().unwrap();
    let formats = &inspection
        .derivations
        .format_stack_source
        .as_ref()
        .unwrap()
        .source;
    let expression = symbolic::fold(
        &inspection.numeric.generated(),
        source,
        &inspection.histories,
        formats,
        &inspection.calls,
    )
    .unwrap();
    let origin = inspection
        .derivations
        .coordinator_source_work
        .as_ref()
        .unwrap();
    let evaluated_shape = shape.evaluate(&expression, &layouts, origin).unwrap();
    correspondence::assert_actual_source_shape(shape, &expression, &layouts, &complete, origin);
    assert_eq!(
        evaluated_shape.coefficients.len(),
        source.declarations.len()
    );
    assert_eq!(
        evaluated_shape.declaration_ratios.len(),
        source.declarations.len()
    );
    for (key, ratios) in &evaluated_shape.declaration_ratios {
        let rows = &evaluated_shape.coefficients[key];
        for (row, ratio) in rows.iter().zip(ratios) {
            assert_eq!((&row[1], &row[2]), (&Some(0), &Some(0)));
            assert!(row[0].unwrap() <= ratio.checked_mul(1024).unwrap());
        }
    }
    assert_prior_generated_parts(&complete.total, prior);
    assert_domain_accumulator_consistency(inspection, source, &layouts, &complete.total);
}

#[cfg(test)]
fn assert_prior_generated_parts(complete: &WorkLedger, prior: &WorkLedger) {
    let actual = complete.components();
    for (unit, (full, old)) in actual.into_iter().zip(prior.components()).enumerate() {
        let owned = full.unwrap_or_else(|| panic!("full numeric unit {unit} is missing"));
        if let Some(lower) = old {
            assert!(
                owned >= lower,
                "full numeric unit {unit} lost prior helper/engine work: {owned} < {lower}"
            );
        }
    }
    assert_eq!(
        actual.get(11),
        prior.components().get(11),
        "metadata adds no relocation"
    );
    assert_eq!(
        actual.get(13),
        prior.components().get(13),
        "P1 remains charged once"
    );
}

#[cfg(test)]
fn assert_domain_accumulator_consistency(
    inspection: &super::ReportInspection,
    source: &GeneratedWorkSource,
    layouts: &GeneratedWorkLayouts,
    expected: &WorkLedger,
) {
    use crate::schema_validation::operations::premises::generated::assert_extra_accumulation;

    assert_extra_accumulation(
        &inspection.numeric.generated(),
        source,
        &inspection.histories,
        layouts,
    );
    let format = &inspection
        .derivations
        .format_stack_source
        .as_ref()
        .unwrap()
        .source;
    let expression = symbolic::fold(
        &inspection.numeric.generated(),
        source,
        &inspection.histories,
        format,
        &inspection.calls,
    )
    .unwrap();
    for ((function, b, c), component) in expression
        .coefficients()
        .into_iter()
        .zip(expected.components())
    {
        assert_eq!((b, c), (0, 0));
        assert_eq!(
            function.evaluate(layouts),
            Ok(component.unwrap()),
            "positive symbolic unit {} matches the exact accumulator",
            function.unit
        );
    }
}

// This is the generated-domain part of the actual source expression, not the
// global CommonWork gate. RequiredJoin remains mandatory in the parent join.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct GeneratedAdmissionGate {
    evaluation: OriginalCall,
    dispatch: OriginalCall,
    region: Population,
    expression: String,
    fallback: OriginalCall,
}

impl GeneratedAdmissionGate {
    // Call only after check_generated_admission_gate for the same source
    // census. Membership alone is not source or work-completion authority.
    pub(super) fn consumes_source_call(&self, original: &OriginalCall) -> bool {
        [&self.evaluation, &self.dispatch, &self.fallback].contains(&original)
    }
}

pub(super) fn generated_admission_gate(
    source: &CoordinatorSourceWork,
    calls: &work::SourceCallCensus,
) -> Result<GeneratedAdmissionGate, Refusal> {
    // source was built by the normal matched native/Budget/Input inspection.
    // Do not infer the debit boundary from a call name or syntax ordinal.
    let native = source
        .source
        .native_closures
        .as_ref()
        .ok_or(Refusal::HelperWork)?;
    if native.fallback.stage != work::CoordinatorStage::Admitted {
        return Err(Refusal::HelperWork);
    }
    let identity = &native.fallback.validation_callback;
    let originals = calls
        .coordinator
        .get(&identity.function)
        .ok_or(Refusal::HelperWork)?;
    let evaluation = originals.get(identity.ordinal).ok_or(Refusal::HelperWork)?;
    if evaluation.function != identity.function
        || evaluation.ordinal != identity.ordinal
        || evaluation.callee != "evaluate"
        || evaluation.receiver.as_deref() != Some("budget")
        || identity.argument != 2
        || evaluation.arguments.get(identity.argument)
            != Some(&native.fallback.validation_expression)
    {
        return Err(Refusal::HelperWork);
    }
    let mut regions = native.own.plan.regions.iter().filter(|region| {
        region.expression == native.fallback.validation_expression
            && matches!(&region.population,
                Population::Callback(site) if site.function == identity.function)
    });
    let region = regions.next().ok_or(Refusal::HelperWork)?;
    if regions.next().is_some() {
        return Err(Refusal::HelperWork);
    }
    let mut bindings = native
        .own
        .populations
        .iter()
        .filter(|binding| binding.population == region.population);
    let binding = bindings.next().ok_or(Refusal::HelperWork)?;
    if bindings.next().is_some() || binding.bound != work::OwnPopulationBound::DebitEvents {
        return Err(Refusal::HelperWork);
    }
    // The original typed callback is the sole source of the staging dispatch.
    // Its retained source recipe has already checked the evaluator's debit-
    // before-callback ordering. Keep both original calls in the projection.
    let mut dispatches = originals.iter().filter(|call: &&OriginalCall| {
        call.callee == "super :: staging :: validate_native"
            && call.receiver.is_none()
            && call.arguments == ["owner", "value"]
    });
    let dispatch = dispatches.next().ok_or(Refusal::HelperWork)?;
    if dispatches.next().is_some()
        || native.fallback.call.receiver.as_ref() != Some(&dispatch.expression)
    {
        return Err(Refusal::HelperWork);
    }
    let gate = GeneratedAdmissionGate {
        evaluation: evaluation.clone(),
        dispatch: dispatch.clone(),
        region: region.population.clone(),
        expression: native.fallback.validation_expression.clone(),
        fallback: native.fallback.call.clone(),
    };
    check_generated_admission_gate(&gate, calls)?;
    Ok(gate)
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct GeneratedAdmissionEvaluation {
    // Source-cap lifts already include independent F/V upper populations.
    // These are ONE admitted call's conservative bounds, not auction counts.
    pub per_admitted_upper: [u64; 14],
    pub ratios: [u64; 14],
    pub actual_admitted: u64,
    pub generated_upper: [u64; 14],
}

// All source/layout/premise validation occurs before actual_admitted can
// suppress a term. A missing premise is not made valid by a zero population.
pub(super) fn evaluate_generated_admissions(
    gate: &GeneratedAdmissionGate,
    expression: &symbolic::Work<'_>,
    layouts: &GeneratedWorkLayouts,
    policy: [u64; 3],
    actual_admitted: u64,
) -> Result<GeneratedAdmissionEvaluation, Refusal> {
    check_generated_admission_gate(gate, expression.calls)?;
    symbolic::common_domain(expression.source, expression).map_err(|_error| Refusal::HelperWork)?;
    let work = expression
        .evaluate(layouts)
        .map_err(|_error| Refusal::HelperWork)?;
    let mut per_admitted_upper = [0; 14];
    for (destination, component) in per_admitted_upper.iter_mut().zip(work.total.components()) {
        *destination = component.ok_or(Refusal::HelperWork)?;
    }
    let coefficients = per_admitted_upper.map(|upper| [Some(upper), Some(0), Some(0)]);
    let ratios = admission::componentwise_source_ratios(&coefficients, policy)
        .map_err(|_error| Refusal::HelperWork)?;
    let generated_upper = quantified_generated_upper(per_admitted_upper, actual_admitted)?;
    Ok(GeneratedAdmissionEvaluation {
        per_admitted_upper,
        ratios,
        actual_admitted,
        generated_upper,
    })
}

pub(super) fn check_generated_admission_gate(
    gate: &GeneratedAdmissionGate,
    calls: &work::SourceCallCensus,
) -> Result<(), Refusal> {
    let function = &gate.evaluation.function;
    let originals = calls.coordinator.get(function).ok_or(Refusal::HelperWork)?;
    if gate.evaluation.callee != "evaluate"
        || gate.evaluation.receiver.as_deref() != Some("budget")
        || gate.evaluation.arguments.get(2) != Some(&gate.expression)
        || gate.dispatch.function != *function
        || gate.dispatch.callee != "super :: staging :: validate_native"
        || gate.dispatch.receiver.is_some()
        || gate.dispatch.arguments != ["owner", "value"]
        || gate.fallback.function != *function
        || gate.fallback.callee != "unwrap_or_else"
        || gate.fallback.receiver.as_ref() != Some(&gate.dispatch.expression)
        || !matches!(&gate.region, Population::Callback(site) if site.function == *function)
    {
        return Err(Refusal::HelperWork);
    }
    for original in [&gate.evaluation, &gate.dispatch, &gate.fallback] {
        if originals.get(original.ordinal) != Some(original) {
            return Err(Refusal::HelperWork);
        }
    }
    Ok(())
}

fn quantified_generated_upper(
    per_admitted_upper: [u64; 14],
    actual_admitted: u64,
) -> Result<[u64; 14], Refusal> {
    let mut total = [0; 14];
    for (destination, per_call) in total.iter_mut().zip(per_admitted_upper) {
        *destination = per_call
            .checked_mul(actual_admitted)
            .ok_or(Refusal::HelperWork)?;
    }
    Ok(total)
}

#[cfg(test)]
pub(super) fn assert_generated_admission_quantification(inspection: &ReportInspection) {
    let coordinator = inspection
        .derivations
        .coordinator_source_work
        .as_ref()
        .unwrap();
    let gate = generated_admission_gate(coordinator, &inspection.calls).unwrap();
    assert_gate_source_consumption(&gate, &inspection.calls);
    let mut changed_stage = gate.clone();
    changed_stage.evaluation.arguments[2] = "fake_other_callback".into();
    assert_eq!(
        check_generated_admission_gate(&changed_stage, &inspection.calls),
        Err(Refusal::HelperWork),
        "a different callback cannot retain this gate"
    );
    let mut changed_origin = gate.clone();
    changed_origin.fallback.receiver = Some("fake_other_factory()".into());
    assert_eq!(
        check_generated_admission_gate(&changed_origin, &inspection.calls),
        Err(Refusal::HelperWork)
    );
    let source = inspection
        .derivations
        .work_plans
        .generated
        .as_ref()
        .unwrap();
    let formats = &inspection
        .derivations
        .format_stack_source
        .as_ref()
        .unwrap()
        .source;
    let expression = symbolic::fold(
        &inspection.numeric.generated(),
        source,
        &inspection.histories,
        formats,
        &inspection.calls,
    )
    .unwrap();
    assert!(!expression.population_caps.is_empty());
    assert!(
        expression
            .population_caps
            .iter()
            .all(|population| population.factories_upper > 0 && population.validations_upper > 0)
    );

    let transfers = source
        .layout_requirements()
        .unwrap()
        .into_iter()
        .filter(|key| *key != GeneratedLayoutKey::MetaCache)
        .map(|key| {
            (
                key,
                GeneratedTransferOperand {
                    inline_bytes: Some(1),
                    handoffs_upper: 4,
                },
            )
        })
        .collect();
    let layouts = GeneratedWorkLayouts {
        cache_inline_bytes: Some(super::component_cache_inline_bytes()),
        transfers,
    };
    let policy = *inspection.derivations.source_policy.as_ref().unwrap();
    let zero = evaluate_generated_admissions(&gate, &expression, &layouts, policy, 0).unwrap();
    assert_eq!(zero.actual_admitted, 0);
    assert_eq!(zero.generated_upper, [0; 14]);
    assert!(zero.per_admitted_upper.iter().any(|upper| *upper > 0));
    let one = evaluate_generated_admissions(&gate, &expression, &layouts, policy, 1).unwrap();
    assert_eq!(one.generated_upper, one.per_admitted_upper);
    let missing = GeneratedWorkLayouts {
        cache_inline_bytes: None,
        transfers: layouts.transfers.clone(),
    };
    assert_eq!(
        evaluate_generated_admissions(&gate, &expression, &missing, policy, 0),
        Err(Refusal::HelperWork),
        "zero admitted work cannot hide a missing layout premise"
    );
    assert_shape_gate_origins(&gate, &expression, policy, coordinator);
    assert_literal_attempt_quantification();
}

#[cfg(test)]
fn assert_gate_source_consumption(gate: &GeneratedAdmissionGate, calls: &work::SourceCallCensus) {
    assert_eq!(check_generated_admission_gate(gate, calls), Ok(()));
    for original in [&gate.evaluation, &gate.dispatch, &gate.fallback] {
        assert!(gate.consumes_source_call(original));
        let mut changed_function = original.clone();
        changed_function.function.push_str("::wrong_owner");
        let mut changed_ordinal = original.clone();
        changed_ordinal.ordinal = usize::MAX;
        let mut changed_expression = original.clone();
        changed_expression.expression.push_str(" wrong_expression");
        let mut changed_callee = original.clone();
        changed_callee.callee.push_str("::wrong_callee");
        let mut changed_receiver = original.clone();
        changed_receiver.receiver = Some("wrong_receiver".to_owned());
        let mut changed_arguments = original.clone();
        changed_arguments
            .arguments
            .push("wrong_argument".to_owned());
        for changed in [
            changed_function,
            changed_ordinal,
            changed_expression,
            changed_callee,
            changed_receiver,
            changed_arguments,
        ] {
            assert_ne!(&changed, original);
            assert!(!gate.consumes_source_call(&changed));
        }
        assert!(gate.consumes_source_call(original));
    }
    assert_eq!(check_generated_admission_gate(gate, calls), Ok(()));
}

#[cfg(test)]
fn assert_shape_gate_origins(
    gate: &GeneratedAdmissionGate,
    expression: &symbolic::Work<'_>,
    policy: [u64; 3],
    origin: &CoordinatorSourceWork,
) {
    assert_eq!(
        correspondence::derive(expression, policy, gate.clone(), origin).map(|_shape| ()),
        Ok(())
    );

    let mut changed_callback = gate.clone();
    changed_callback.evaluation.arguments[2] = "wrong_callback".into();

    let mut changed_dispatch = gate.clone();
    changed_dispatch.dispatch.ordinal = changed_dispatch.dispatch.ordinal.checked_add(1).unwrap();

    let mut redirected_result = gate.clone();
    redirected_result.fallback.receiver = Some("wrong_dispatch()".into());

    let mut changed_region = gate.clone();
    let Population::Callback(site) = &mut changed_region.region else {
        panic!("actual admitted callback before-state");
    };
    site.lexical.push(usize::MAX);

    for changed in [
        changed_callback,
        changed_dispatch,
        redirected_result,
        changed_region,
    ] {
        assert_eq!(
            correspondence::derive(expression, policy, changed, origin),
            Err(correspondence::Refusal::Source)
        );
    }
}

#[cfg(test)]
fn assert_literal_attempt_quantification() {
    // Literal independent arithmetic oracles: generated templates exist even
    // when the actual admitted population is zero. Refused preflight survives.
    let per_call = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14];
    assert_eq!(quantified_generated_upper(per_call, 0), Ok([0; 14]));
    assert_eq!(
        quantified_generated_upper(per_call, 1),
        Ok([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14,])
    );
    assert_eq!(
        quantified_generated_upper([u64::MAX; 14], 2),
        Err(Refusal::HelperWork)
    );
    let ratios = admission::componentwise_source_ratios(
        &per_call.map(|upper| [Some(upper), Some(0), Some(0)]),
        [1024, 16, 128],
    )
    .unwrap();
    let refused =
        admission::componentwise_attempt_envelope(3, [Some(7); 14], &[], &[], ratios).unwrap();
    assert_eq!(refused.preflight_work, [21; 14]);
    assert_eq!(refused.admitted_work, [0; 14]);
    assert_eq!(refused.local_work, [21; 14]);
    assert_eq!(refused.token_comparison, [21; 14]);
    let admitted = admission::componentwise_attempt_envelope(
        3,
        [Some(7); 14],
        &[per_call.map(Some)],
        &[1024],
        ratios,
    )
    .unwrap();
    assert_eq!(
        admitted.local_work,
        [22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35,]
    );
    assert_eq!(admitted.token_comparison, [1045; 14]);
}
