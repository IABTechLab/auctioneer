//! Source-bound population/service plan and conditional arithmetic DATA only.
//! `CallerCapsCost` still needs its parent's full source-work coefficient join.
use super::{
    CoordinatorSourceWork, StorageWorkFacts, admission, caller_work, correspondence,
    generated_work, operations, work,
};
use caller_work::source;
use operations::{
    premises::generated::{DeclarationKey, GeneratedLayoutKey, GeneratedWorkLayouts, symbolic},
    source_syntax::{Ast, OriginalCall},
};
use std::ptr;
use work::closure_env::{EnvironmentBound, EnvironmentLifetime, NativeFallback};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Refusal {
    Source,
    Caller,
    Population,
    Cost,
    Budget,
    Generated,
    Overflow,
}

#[derive(Clone, Copy)]
pub(super) struct Inputs<'a, 'source> {
    pub facts: StorageWorkFacts<'source>,
    pub coordinator: &'a Result<CoordinatorSourceWork, super::Refusal>,
    pub caller: &'a source::CallerWorkParts,
    pub generated: &'a symbolic::Work<'source>,
}

#[derive(Debug, Eq, PartialEq)]
pub(super) struct OwnedPlan {
    // Own bodies, helper applications AND their population expressions survive.
    // coverage retains the original lineage and the Imp-only preservation proof.
    pub caller: source::CallerWorkParts,
    // Constructor origin and symbolic initial allowance, not a setup price.
    pub budget_setup: work::BudgetSetupSource,
    pub budget_constructor: OriginalCall,
    pub gate: generated_work::GeneratedAdmissionGate,
    pub native: Ast<syn::ItemFn>,
    pub boolean_context: NativeFallback,
    pub expiry: EnvironmentLifetime,
    pub clock_sites: Vec<OriginalCall>,
    pub policy: [u64; 3],
    pub seeds_per_generated: u64,
    // Named whole bodies, never a zero-cost omission. No new engine/entropy
    // formula is manufactured by this population projection.
    pub engine_requirements: Vec<(String, GeneratedLayoutKey, [symbolic::EngineFunction; 4])>,
}

pub(super) fn for_facts(
    facts: Option<StorageWorkFacts<'_>>,
    coordinator: &Result<CoordinatorSourceWork, super::Refusal>,
    caller_source: &Result<caller_work::Projection, caller_work::Refusal>,
    generated_source: &Result<operations::premises::generated::GeneratedWorkSource, super::Refusal>,
) -> Result<OwnedPlan, Refusal> {
    let original = facts.ok_or(Refusal::Source)?;
    let projection = generated_source
        .as_ref()
        .map_err(|_error| Refusal::Generated)?;
    let format_data = original
        .format_stack
        .as_ref()
        .map_err(|_error| Refusal::Source)?;
    let expression = symbolic::fold(
        &original.numeric.generated(),
        projection,
        original.histories,
        format_data,
        original.calls,
    )
    .map_err(|_error| Refusal::Generated)?;
    let caller_parts = caller_source
        .as_ref()
        .map_err(|_error| Refusal::Caller)?
        .parts();
    derive(&Inputs {
        facts: original,
        coordinator,
        caller: caller_parts,
        generated: &expression,
    })
}

fn check_generated_input(input: &Inputs<'_, '_>) -> Result<(), Refusal> {
    if !ptr::eq(input.generated.owner, input.facts.numeric)
        || !ptr::eq(input.generated.calls, input.facts.calls)
        || !ptr::eq(input.generated.histories, input.facts.histories)
    {
        return Err(Refusal::Source);
    }
    symbolic::common_domain(input.generated.source, input.generated)
        .map_err(|_error| Refusal::Generated)?;
    let formats = input
        .facts
        .format_stack
        .as_ref()
        .map_err(|_error| Refusal::Source)?;
    symbolic::fold(
        &input.facts.numeric.generated(),
        input.generated.source,
        input.facts.histories,
        formats,
        input.facts.calls,
    )
    .map(|_expression| ())
    .map_err(|_error| Refusal::Generated)
}

fn check_caller_lineage(
    caller: &source::CallerWorkParts,
    original: &work::CallerInspection,
) -> Result<(), Refusal> {
    let coverage = original
        .storage_coverage_inputs()
        .map_err(|_error| Refusal::Caller)?;
    let lineage = caller.coverage.populations();
    let preservation = caller.coverage.imp_preservation();
    if lineage != coverage.lineage()
        || preservation != coverage.imp_preservation()
        || preservation.impressions_upper() != lineage.impressions()
        || preservation.imp_nodes_upper() != lineage.scoped_nodes()
        || preservation.matches_admission(&caller.admission).is_err()
    {
        return Err(Refusal::Population);
    }
    Ok(())
}

fn native_clock_projection<'a>(
    native: &'a work::closure_env::NativeClosureWork,
    calls: &work::SourceCallCensus,
) -> Result<(&'a EnvironmentLifetime, Vec<OriginalCall>), Refusal> {
    if native.fallback.signature.receiver.rust_type != "Option<bool>"
        || native.fallback.signature.result.rust_type != "bool"
    {
        return Err(Refusal::Source);
    }
    let mut expiry = native
        .environments
        .iter()
        .filter(|environment| environment.environment == native.expiry_environment);
    let selected = expiry.next().ok_or(Refusal::Source)?;
    if expiry.next().is_some() {
        return Err(Refusal::Source);
    }
    let mut clock_sites = Vec::new();
    for (function, callee) in [
        ("Native::validate_native_parameters", "expired"),
        ("Budget::SchemaWorkBudget::evaluate", "is_expired"),
    ] {
        clock_sites.extend(
            calls
                .coordinator
                .get(function)
                .ok_or(Refusal::Source)?
                .iter()
                .filter(|call| {
                    call.callee == callee && call.receiver.is_none() && call.arguments.is_empty()
                })
                .cloned(),
        );
    }
    let EnvironmentBound::ExpiryEntries {
        native_calls,
        budget_calls,
    } = &selected.body_bound
    else {
        return Err(Refusal::Source);
    };
    if native_calls.checked_add(*budget_calls) != Some(selected.body_upper)
        || u64::try_from(clock_sites.len()).map_err(|_error| Refusal::Overflow)?
            != selected.body_upper
    {
        return Err(Refusal::Source);
    }
    Ok((selected, clock_sites))
}

pub(super) fn derive(input: &Inputs<'_, '_>) -> Result<OwnedPlan, Refusal> {
    check_generated_input(input)?;
    let fresh =
        super::derive_coordinator_source_work(input.facts).map_err(|_error| Refusal::Source)?;
    if input.coordinator.as_ref() != Ok(&fresh) {
        return Err(Refusal::Source);
    }
    let caller = caller_work::for_facts(Some(input.facts), input.coordinator)
        .map_err(|_error| Refusal::Caller)?
        .into_parts();
    if &caller != input.caller {
        return Err(Refusal::Caller);
    }
    let original = input
        .facts
        .caller
        .as_ref()
        .map_err(|_error| Refusal::Caller)?;
    check_caller_lineage(&caller, original)?;
    let budget_setup = input
        .facts
        .coordinator_source
        .budget_setup_source()
        .map_err(|_error| Refusal::Source)?;
    let budget_constructor = original
        .shared_schema_budget_source()
        .map_err(|_error| Refusal::Source)?;
    if budget_setup.factory.sig.ident != budget_constructor.callee {
        return Err(Refusal::Source);
    }
    let native = fresh
        .source
        .native_closures
        .as_ref()
        .ok_or(Refusal::Source)?;
    let (selected, clock_sites) = native_clock_projection(native, input.facts.calls)?;
    Ok(OwnedPlan {
        gate: generated_work::generated_admission_gate(&fresh, input.facts.calls)
            .map_err(|_error| Refusal::Source)?,
        native: input
            .facts
            .coordinator_source
            .native_policy()
            .map_err(|_error| Refusal::Source)?
            .function
            .clone()
            .into(),
        boolean_context: native.fallback.clone(),
        expiry: selected.clone(),
        clock_sites,
        policy: admission::native_source_policy(input.facts.coordinator_source)
            .map_err(|_error| Refusal::Source)?,
        seeds_per_generated: input.generated.external_seed_entries_upper,
        engine_requirements: input
            .generated
            .engine
            .iter()
            .map(|engine| {
                (
                    engine.program.to_owned(),
                    engine.heap_plus_inline.clone(),
                    engine.functions,
                )
            })
            .collect(),
        caller,
        budget_setup,
        budget_constructor,
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Counts {
    pub scopes: u64,
    pub impressions: u64,
    pub predicates: u64,
    pub attempts: u64,
    pub clock_upper: u64,
    pub seed_upper: u64,
}

impl OwnedPlan {
    pub(super) fn service_sources(&self) -> Result<ServiceSources, Refusal> {
        let mut clocks = self
            .caller
            .delegates
            .iter()
            .filter(|row| row.owner == source::DelegatedOwner::ClockCaller);
        let clock = clocks.next().ok_or(Refusal::Source)?;
        if clocks.next().is_some()
            || clock.population != source::Count::PopulationAxis(source::PopulationAxis::Clock)
        {
            return Err(Refusal::Source);
        }
        Ok(ServiceSources {
            clock: clock.source.clone(),
            invocations: self.clock_sites.clone(),
            entropy: self
                .engine_requirements
                .iter()
                .map(|(program, layout, _)| (program.clone(), layout.clone()))
                .collect(),
        })
    }

    pub(super) fn counts(
        &self,
        caps: &impl Fn(&work::CapExpression) -> Option<u64>,
    ) -> Result<Counts, Refusal> {
        let lineage = self.caller.coverage.populations();
        let scopes = caps(lineage.bidders()).ok_or(Refusal::Population)?;
        let impressions = caps(lineage.impressions()).ok_or(Refusal::Population)?;
        counts(
            scopes,
            impressions,
            self.expiry.body_upper,
            self.seeds_per_generated,
        )
    }

    pub(super) fn check(&self, input: &Inputs<'_, '_>) -> Result<(), Refusal> {
        if self != &derive(input)? {
            return Err(Refusal::Source);
        }
        Ok(())
    }

    fn allowance_units(&self, input: &Allowance<'_>) -> Result<u64, Refusal> {
        if input.setup != &self.budget_setup || input.constructor != &self.budget_constructor {
            return Err(Refusal::Source);
        }
        input.units.ok_or(Refusal::Budget)
    }

    pub(super) fn evaluate(
        &self,
        input: &Evaluation<'_, '_>,
        caps: &impl Fn(&work::CapExpression) -> Option<u64>,
    ) -> Result<FormalBound, Refusal> {
        self.check(&input.source)?;
        let coordinator = input
            .source
            .coordinator
            .as_ref()
            .map_err(|_error| Refusal::Source)?;
        let shape = correspondence::derive(
            input.source.generated,
            self.policy,
            self.gate.clone(),
            coordinator,
        )
        .map_err(|_error| Refusal::Generated)?;
        if input.shape != &shape {
            return Err(Refusal::Source);
        }
        let ratios = shape
            .evaluate(input.source.generated, input.layouts, coordinator)
            .map_err(|_error| Refusal::Generated)?
            .component_maxima;
        let generated = input
            .source
            .generated
            .evaluate(input.layouts)
            .map_err(|_error| Refusal::Generated)?;
        let mut admitted = Vec::new();
        let mut debits = Vec::new();
        for (declaration, debit) in input.admitted {
            admitted.push(
                generated
                    .declarations
                    .get(declaration)
                    .ok_or(Refusal::Generated)?
                    .components(),
            );
            debits.push(*debit);
        }
        let population = self.counts(caps)?;
        let allowance = self.allowance_units(&input.allowance)?;
        let paid_debit = paid_debits(&debits, self.policy[0], allowance)?;
        let work = formal_work(
            population.attempts,
            &input.costs,
            &admitted,
            &debits,
            ratios,
        )?;
        let auction_upper = quantify(&work, ratios, allowance)?;
        Ok(FormalBound {
            counts: population,
            work,
            allowance,
            paid_debit,
            auction_upper,
            clock_body_upper: population.clock_upper,
            entropy_body_upper: population.seed_upper,
            engine_bodies: self
                .engine_requirements
                .iter()
                .map(|(program, _, _)| program.clone())
                .collect(),
            services: self.service_sources()?,
        })
    }
}

fn counts(scopes: u64, impressions: u64, clocks: u64, seeds: u64) -> Result<Counts, Refusal> {
    let predicates = scopes.checked_mul(impressions).ok_or(Refusal::Overflow)?;
    let attempts = scopes
        .checked_mul(impressions.max(1))
        .ok_or(Refusal::Overflow)?;
    Ok(Counts {
        scopes,
        impressions,
        predicates,
        attempts,
        clock_upper: attempts.checked_mul(clocks).ok_or(Refusal::Overflow)?,
        seed_upper: attempts.checked_mul(seeds).ok_or(Refusal::Overflow)?,
    })
}

// Formal source-coefficient operands, NOT independent proof of CallerCapsCost,
// NativePref or Dispatcher. None remains missing even when its population is 0.
pub(super) struct Costs {
    pub caller_caps: [Option<u64>; 14],
    pub native_pref: [Option<u64>; 14],
    pub dispatcher: [Option<u64>; 14],
}

pub(super) struct Evaluation<'a, 'source> {
    pub source: Inputs<'a, 'source>,
    pub shape: &'a correspondence::SourceShape,
    pub layouts: &'a GeneratedWorkLayouts,
    pub allowance: Allowance<'a>,
    pub costs: Costs,
    // Each occurrence is independent, including repeated requested-name aliases.
    // Include every paid callback, even false results or a subsequent deadline.
    // These are conditional DATA, not an observed execution receipt.
    pub admitted: &'a [(DeclarationKey, u64)],
}

pub(super) struct Allowance<'a> {
    pub setup: &'a work::BudgetSetupSource,
    pub constructor: &'a OriginalCall,
    pub units: Option<u64>,
}

#[derive(Debug, Eq, PartialEq)]
pub(super) struct FormalBound {
    pub counts: Counts,
    pub work: admission::SourceAttemptEnvelope,
    pub allowance: u64,
    pub paid_debit: u64,
    // P includes all refusing prefixes; Q uses the same generated source/shape.
    pub auction_upper: [u64; 14],
    // Still-unpriced whole service bodies remain obligations at these counts.
    pub clock_body_upper: u64,
    pub entropy_body_upper: u64,
    pub engine_bodies: Vec<String>,
    pub services: ServiceSources,
}

// Whole host bodies remain target facts. Their keys bind the original clock
// call/invocations and the generated program/cache owners, not a supplied cost
// for our own code. P1/P2/G engine effects are already in generated work.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct ServiceSources {
    clock: OriginalCall,
    invocations: Vec<OriginalCall>,
    entropy: Vec<(String, GeneratedLayoutKey)>,
}

pub(super) struct ServiceFacts<'a> {
    pub sources: &'a ServiceSources,
    pub clock: &'a [Option<u64>; 14],
    pub entropy: &'a [Option<u64>; 14],
}

impl ServiceSources {
    pub(super) fn consumes_clock(&self, row: &source::DelegatedCall) -> bool {
        row.owner == source::DelegatedOwner::ClockCaller
            && row.source == self.clock
            && row.population == source::Count::PopulationAxis(source::PopulationAxis::Clock)
    }
}

impl FormalBound {
    pub(super) fn including_services(
        &self,
        facts: &ServiceFacts<'_>,
    ) -> Result<[u64; 14], Refusal> {
        if facts.sources != &self.services
            || self.clock_body_upper != self.counts.clock_upper
            || self.entropy_body_upper != self.counts.seed_upper
        {
            return Err(Refusal::Source);
        }
        service_work(
            self.auction_upper,
            self.clock_body_upper,
            self.entropy_body_upper,
            facts.clock,
            facts.entropy,
        )
    }
}

fn service_work(
    local: [u64; 14],
    clocks: u64,
    seeds: u64,
    clock: &[Option<u64>; 14],
    entropy: &[Option<u64>; 14],
) -> Result<[u64; 14], Refusal> {
    let mut result = [0_u64; 14];
    for ((target, prefix), (clock_unit, entropy_unit)) in
        result.iter_mut().zip(local).zip(clock.iter().zip(entropy))
    {
        // Resolve both facts even when their population is zero. These are
        // whole host bodies, distinct from our already-priced call wrappers.
        let clock_body = clock_unit.ok_or(Refusal::Cost)?;
        let entropy_body = entropy_unit.ok_or(Refusal::Cost)?;
        *target = prefix
            .checked_add(clocks.checked_mul(clock_body).ok_or(Refusal::Overflow)?)
            .and_then(|sum| sum.checked_add(seeds.checked_mul(entropy_body)?))
            .ok_or(Refusal::Overflow)?;
    }
    Ok(result)
}

fn paid_debits(debits: &[u64], minimum: u64, allowance: u64) -> Result<u64, Refusal> {
    if minimum == 0 {
        return Err(Refusal::Budget);
    }
    let mut total = 0_u64;
    for debit in debits {
        if *debit < minimum {
            return Err(Refusal::Budget);
        }
        total = total.checked_add(*debit).ok_or(Refusal::Overflow)?;
    }
    if total > allowance {
        return Err(Refusal::Budget);
    }
    Ok(total)
}

fn quantify(
    work: &admission::SourceAttemptEnvelope,
    ratios: [u64; 14],
    allowance: u64,
) -> Result<[u64; 14], Refusal> {
    let mut upper = [0_u64; 14];
    for (((target, prefix), ratio), comparison) in upper
        .iter_mut()
        .zip(work.preflight_work)
        .zip(ratios)
        .zip(work.token_comparison)
    {
        *target = prefix
            .checked_add(ratio.checked_mul(allowance).ok_or(Refusal::Overflow)?)
            .ok_or(Refusal::Overflow)?;
        if comparison > *target {
            return Err(Refusal::Budget);
        }
    }
    Ok(upper)
}

fn formal_work(
    attempts: u64,
    costs: &Costs,
    admitted: &[[Option<u64>; 14]],
    debits: &[u64],
    ratios: [u64; 14],
) -> Result<admission::SourceAttemptEnvelope, Refusal> {
    let mut per_attempt = [Some(0); 14];
    let mut caller = [0; 14];
    for (((destination, outer), native), dispatcher) in per_attempt
        .iter_mut()
        .zip(caller.iter_mut().zip(costs.caller_caps))
        .zip(costs.native_pref)
        .zip(costs.dispatcher)
    {
        let (target, cap) = outer;
        *target = cap.ok_or(Refusal::Cost)?;
        *destination = Some(
            native
                .ok_or(Refusal::Cost)?
                .checked_add(dispatcher.ok_or(Refusal::Cost)?)
                .ok_or(Refusal::Overflow)?,
        );
    }
    let mut bound =
        admission::componentwise_attempt_envelope(attempts, per_attempt, admitted, debits, ratios)
            .map_err(|error| match error {
                admission::SourceArithmeticRefusal::Overflow => Refusal::Overflow,
                admission::SourceArithmeticRefusal::Policy
                | admission::SourceArithmeticRefusal::SourcePolicy
                | admission::SourceArithmeticRefusal::MissingComponent
                | admission::SourceArithmeticRefusal::EmptyDeclarations
                | admission::SourceArithmeticRefusal::Population
                | admission::SourceArithmeticRefusal::Shape => Refusal::Generated,
            })?;
    for (index, outer) in caller.into_iter().enumerate() {
        for row in [
            &mut bound.preflight_work,
            &mut bound.local_work,
            &mut bound.token_comparison,
        ] {
            let component = row.get_mut(index).ok_or(Refusal::Cost)?;
            *component = component.checked_add(outer).ok_or(Refusal::Overflow)?;
        }
    }
    Ok(bound)
}

#[cfg(test)]
pub(super) fn assert_inspection(
    inspection: &super::ReportInspection,
    layouts: &GeneratedWorkLayouts,
) {
    let original = inspection.facts();
    let projection = inspection
        .derivations
        .work_plans
        .generated
        .as_ref()
        .unwrap();
    let format_data = inspection.format_stack.as_ref().unwrap();
    let expression = symbolic::fold(
        &inspection.numeric.generated(),
        projection,
        &inspection.histories,
        format_data,
        &inspection.calls,
    )
    .unwrap();
    let caller_parts = inspection
        .derivations
        .work_plans
        .caller
        .as_ref()
        .unwrap()
        .parts();
    let input = Inputs {
        facts: original,
        coordinator: &inspection.derivations.coordinator_source_work,
        caller: caller_parts,
        generated: &expression,
    };
    let retained = inspection.derivations.work_plans.attempts.as_ref().unwrap();
    assert_eq!(derive(&input).as_ref(), Ok(retained));
    assert_eq!(
        for_facts(
            Some(original),
            &inspection.derivations.coordinator_source_work,
            &inspection.derivations.work_plans.caller,
            &inspection.derivations.work_plans.generated
        )
        .as_ref(),
        Ok(retained)
    );
    assert_eq!(
        for_facts(
            None,
            &inspection.derivations.coordinator_source_work,
            &inspection.derivations.work_plans.caller,
            &inspection.derivations.work_plans.generated
        ),
        Err(Refusal::Source)
    );
    assert_source_controls(&input, layouts);
}

#[cfg(test)]
pub(super) fn assert_source_controls(input: &Inputs<'_, '_>, layouts: &GeneratedWorkLayouts) {
    let plan = derive(input).unwrap();
    assert_eq!(plan.check(input), Ok(()));
    assert_budget_setup_binding(input);
    assert_history_identity_refusal(input);
    assert_eq!(
        plan.expiry.body_bound,
        EnvironmentBound::ExpiryEntries {
            native_calls: 2,
            budget_calls: 1
        }
    );
    assert_eq!(plan.expiry.body_upper, 3);
    assert_eq!(plan.clock_sites.len(), 3);
    assert_eq!(plan.boolean_context.signature.result.rust_type, "bool");
    // Literal costs and cap substitutions exercise the formal API only.
    let coordinator = input.coordinator.as_ref().unwrap();
    let shape =
        correspondence::derive(input.generated, plan.policy, plan.gate.clone(), coordinator)
            .unwrap();
    let mut evaluation = Evaluation {
        source: *input,
        shape: &shape,
        layouts,
        allowance: Allowance {
            setup: &plan.budget_setup,
            constructor: &plan.budget_constructor,
            units: Some(4096),
        },
        costs: Costs {
            caller_caps: [Some(1); 14],
            native_pref: [Some(1); 14],
            dispatcher: [Some(1); 14],
        },
        admitted: &[],
    };
    let result = plan.evaluate(&evaluation, &|_cap| Some(1)).unwrap();
    assert_eq!(result.work.local_work, [3; 14]);
    assert_eq!(result.clock_body_upper, 3);
    assert_eq!(result.paid_debit, 0);
    assert_eq!(result.allowance, 4096);
    assert_eq!(result.services, plan.service_sources().unwrap());
    assert_eq!(result.services.clock.callee, "now_monotonic");
    assert_eq!(result.services.invocations.len(), 3);
    assert_eq!(
        result.services.entropy.len(),
        plan.engine_requirements.len()
    );
    assert_service_source_controls(&result);
    evaluation.allowance.units = None;
    assert_eq!(
        plan.evaluate(&evaluation, &|_cap| Some(0)),
        Err(Refusal::Budget)
    );
    evaluation.allowance.units = Some(4096);
    let restored = plan.evaluate(&evaluation, &|_cap| Some(0)).unwrap();
    assert_eq!(restored.work.local_work, [1; 14]);
    assert_eq!(plan.counts(&|_cap| None), Err(Refusal::Population));
    let mut body = derive(input).unwrap();
    body.native.block.stmts.clear();
    assert_eq!(body.check(input), Err(Refusal::Source));
    let mut boolean = derive(input).unwrap();
    boolean.boolean_context.signature.result.rust_type = "u64";
    assert_eq!(boolean.check(input), Err(Refusal::Source));
    let mut changed = derive(input).unwrap();
    changed
        .boolean_context
        .validation_expression
        .push_str(" false");
    assert_ne!(changed.boolean_context, plan.boolean_context);
    assert_eq!(changed.check(input), Err(Refusal::Source));
    let mut population = derive(input).unwrap();
    population.expiry.body_upper = 4;
    assert_eq!(population.check(input), Err(Refusal::Source));
    let mut seed = derive(input).unwrap();
    seed.seeds_per_generated = seed.seeds_per_generated.checked_add(1).unwrap();
    assert_eq!(seed.check(input), Err(Refusal::Source));
    let mut own = derive(input).unwrap();
    own.caller.own.clear();
    assert_eq!(own.check(input), Err(Refusal::Source));
    let mut kernel = derive(input).unwrap();
    kernel.caller.kernels.clear();
    assert_eq!(kernel.check(input), Err(Refusal::Source));
}

#[cfg(test)]
fn assert_history_identity_refusal(input: &Inputs<'_, '_>) {
    let foreign = work::SourceHistories {
        input_limits: input.facts.histories.input_limits,
        hostname_source: input.facts.histories.hostname_source.clone(),
        searches: Vec::new(),
        declarations: Vec::new(),
        profiles: Vec::new(),
    };
    assert_ne!(input.facts.histories, &foreign);
    let facts = StorageWorkFacts {
        histories: &foreign,
        ..input.facts
    };
    let changed = Inputs { facts, ..*input };
    assert_eq!(derive(&changed), Err(Refusal::Source));
}

#[cfg(test)]
fn assert_budget_setup_binding(input: &Inputs<'_, '_>) {
    let actual = derive(input).unwrap();
    let amount = Allowance {
        setup: &actual.budget_setup,
        constructor: &actual.budget_constructor,
        units: Some(4096),
    };
    assert_eq!(actual.allowance_units(&amount), Ok(4096));
    let mut foreign_setup = actual.budget_setup.clone();
    let foreign_allowance: syn::Expr = syn::parse_quote!(limits.single_evaluation_work_units);
    foreign_setup.allowance = foreign_allowance.into();
    assert_ne!(foreign_setup, actual.budget_setup);
    assert_eq!(
        actual.allowance_units(&Allowance {
            setup: &foreign_setup,
            constructor: amount.constructor,
            units: amount.units
        }),
        Err(Refusal::Source)
    );
    let mut foreign_constructor = actual.budget_constructor.clone();
    foreign_constructor.arguments.push("fake_budget".to_owned());
    assert_ne!(foreign_constructor, actual.budget_constructor);
    assert_eq!(
        actual.allowance_units(&Allowance {
            setup: amount.setup,
            constructor: &foreign_constructor,
            units: amount.units
        }),
        Err(Refusal::Source)
    );
    assert_eq!(
        actual.budget_constructor.callee,
        actual.budget_setup.factory.sig.ident.to_string()
    );

    let mut changed_factory = derive(input).unwrap();
    changed_factory.budget_setup.factory.sig.ident =
        syn::Ident::new("wrong_budget", proc_macro2::Span::call_site());
    assert_eq!(changed_factory.check(input), Err(Refusal::Source));

    let mut changed_allowance = derive(input).unwrap();
    let wrong: syn::Expr = syn::parse_quote!(limits.single_evaluation_work_units);
    changed_allowance.budget_setup.allowance = wrong.into();
    assert_eq!(changed_allowance.check(input), Err(Refusal::Source));

    let mut changed_call = derive(input).unwrap();
    changed_call.budget_constructor.callee = "wrong_budget".into();
    assert_eq!(changed_call.check(input), Err(Refusal::Source));
}

#[cfg(test)]
fn assert_service_source_controls(bound: &FormalBound) {
    let clock = [Some(2); 14];
    let entropy = [Some(5); 14];
    let original = ServiceFacts {
        sources: &bound.services,
        clock: &clock,
        entropy: &entropy,
    };
    let expected = bound.auction_upper.map(|local| {
        local
            .checked_add(bound.clock_body_upper.checked_mul(2).unwrap())
            .unwrap()
            .checked_add(bound.entropy_body_upper.checked_mul(5).unwrap())
            .unwrap()
    });
    assert_eq!(bound.including_services(&original), Ok(expected));
    for changed in [
        {
            let mut sources = bound.services.clone();
            sources.clock.function.push_str("::foreign");
            sources
        },
        {
            let mut sources = bound.services.clone();
            sources.invocations.pop().unwrap();
            sources
        },
        {
            let mut sources = bound.services.clone();
            sources.entropy.first_mut().unwrap().0.push_str("::foreign");
            sources
        },
    ] {
        assert_ne!(changed, bound.services);
        assert_eq!(
            bound.including_services(&ServiceFacts {
                sources: &changed,
                ..original
            }),
            Err(Refusal::Source)
        );
    }
    assert_eq!(bound.including_services(&original), Ok(expected));
}

#[cfg(test)]
mod tests {
    use super::admission::SourceAttemptEnvelope;
    use super::{Costs, Counts, Refusal, counts, formal_work, paid_debits, quantify, service_work};

    #[test]
    fn whole_service_work_is_added_once_outside_the_paid_allowance() {
        assert_eq!(
            service_work([7; 14], 3, 2, &[Some(5); 14], &[Some(11); 14]),
            Ok([44; 14]),
        );
        assert_eq!(
            service_work([7; 14], 0, 0, &[Some(5); 14], &[Some(11); 14]),
            Ok([7; 14]),
        );
        let mut clock = [Some(0); 14];
        let mut entropy = [Some(0); 14];
        for component in 0..14 {
            clock[component] = Some(2);
            entropy[component] = Some(3);
            let mut expected = [7; 14];
            expected[component] = 26;
            assert_eq!(service_work([7; 14], 5, 3, &clock, &entropy), Ok(expected));
            clock[component] = Some(0);
            entropy[component] = Some(0);
        }
    }

    #[test]
    fn missing_service_units_refuse_even_with_no_service_entries() {
        for component in 0..14 {
            for (clocks, seeds) in [(0, 0), (3, 2)] {
                let mut missing = [Some(0); 14];
                missing[component] = None;
                assert_eq!(
                    service_work([0; 14], clocks, seeds, &missing, &[Some(0); 14]),
                    Err(Refusal::Cost),
                );
                assert_eq!(
                    service_work([0; 14], clocks, seeds, &[Some(0); 14], &missing),
                    Err(Refusal::Cost),
                );
            }
        }
    }

    #[test]
    fn service_products_and_both_addition_boundaries_are_checked() {
        for component in 0..14 {
            let mut high = [Some(0); 14];
            high[component] = Some(u64::MAX);
            assert_eq!(
                service_work([0; 14], 2, 0, &high, &[Some(0); 14]),
                Err(Refusal::Overflow),
            );
            assert_eq!(
                service_work([0; 14], 0, 2, &[Some(0); 14], &high),
                Err(Refusal::Overflow),
            );
            let mut local = [0; 14];
            local[component] = 1;
            assert_eq!(
                service_work(local, 1, 0, &high, &[Some(0); 14]),
                Err(Refusal::Overflow),
            );
            assert_eq!(
                service_work(local, 0, 1, &[Some(0); 14], &high),
                Err(Refusal::Overflow),
            );
            assert_eq!(
                service_work([0; 14], 1, 1, &high, &[Some(1); 14]),
                Err(Refusal::Overflow),
            );
        }
    }

    #[test]
    fn paid_callback_prefixes_respect_source_allowance_and_policy_floor() {
        assert_eq!(paid_debits(&[], 1024, 0), Ok(0));
        assert_eq!(paid_debits(&[1024, 1536], 1024, 2560), Ok(2560));
        assert_eq!(paid_debits(&[1024, 1536], 1024, 2559), Err(Refusal::Budget));
        assert_eq!(paid_debits(&[1023], 1024, 4096), Err(Refusal::Budget));
        assert_eq!(paid_debits(&[], 0, 0), Err(Refusal::Budget));
        assert_eq!(
            paid_debits(&[u64::MAX, 1], 1, u64::MAX),
            Err(Refusal::Overflow)
        );
    }

    #[test]
    fn allowance_envelope_keeps_all_attempts_and_paid_callback_occurrences() {
        let costs = Costs {
            caller_caps: [Some(7); 14],
            native_pref: [Some(2); 14],
            dispatcher: [Some(3); 14],
        };
        let paid = formal_work(2, &costs, &[[Some(4); 14]; 2], &[1024, 1024], [3; 14]).unwrap();
        assert_eq!(paid.preflight_work, [17; 14]);
        assert_eq!(paid.admitted_work, [8; 14]);
        assert_eq!(paid.token_comparison, [6161; 14]);
        assert_eq!(quantify(&paid, [3; 14], 4096), Ok([12305; 14]));
        let refused = formal_work(2, &costs, &[], &[], [3; 14]).unwrap();
        assert_eq!(quantify(&refused, [3; 14], 0), Ok([17; 14]));
        for component in 0..14 {
            let mut overflow = [0_u64; 14];
            overflow[component] = u64::MAX;
            assert_eq!(quantify(&refused, overflow, 2), Err(Refusal::Overflow));
        }
        assert_eq!(quantify(&paid, [3; 14], 2047), Err(Refusal::Budget));
        let overflowing_prefix = SourceAttemptEnvelope {
            preflight_work: [u64::MAX; 14],
            admitted_work: [0; 14],
            local_work: [u64::MAX; 14],
            token_comparison: [u64::MAX; 14],
        };
        assert_eq!(
            quantify(&overflowing_prefix, [1; 14], 1),
            Err(Refusal::Overflow)
        );
    }

    #[test]
    fn independent_populations_and_literal_attempt_service_bounds() {
        assert_eq!(
            counts(0, 9, 3, 2),
            Ok(Counts {
                scopes: 0,
                impressions: 9,
                predicates: 0,
                attempts: 0,
                clock_upper: 0,
                seed_upper: 0
            })
        );
        assert_eq!(
            counts(1, 0, 3, 2),
            Ok(Counts {
                scopes: 1,
                impressions: 0,
                predicates: 0,
                attempts: 1,
                clock_upper: 3,
                seed_upper: 2
            })
        );
        assert_eq!(
            counts(2, 3, 3, 2),
            Ok(Counts {
                scopes: 2,
                impressions: 3,
                predicates: 6,
                attempts: 6,
                clock_upper: 18,
                seed_upper: 12
            })
        );
        assert_eq!(counts(u64::MAX, 2, 3, 2), Err(Refusal::Overflow));
        assert_eq!(counts(u64::MAX, 0, 3, 2), Err(Refusal::Overflow));
    }

    #[test]
    fn refused_attempts_keep_p_and_unknowns_do_not_become_zero() {
        let costs = Costs {
            caller_caps: [Some(7); 14],
            native_pref: [Some(2); 14],
            dispatcher: [Some(3); 14],
        };
        let zero = formal_work(0, &costs, &[], &[], [1; 14]).unwrap();
        assert_eq!(zero.local_work, [7; 14]);
        let refused = formal_work(1, &costs, &[], &[], [1; 14]).unwrap();
        assert_eq!(refused.preflight_work, [12; 14]);
        assert_eq!(refused.admitted_work, [0; 14]);
        assert_eq!(refused.token_comparison, [12; 14]);
        let admitted = formal_work(1, &costs, &[[Some(4); 14]], &[2], [2; 14]).unwrap();
        assert_eq!(admitted.local_work, [16; 14]);
        let repeated = formal_work(2, &costs, &[[Some(4); 14]; 2], &[2, 2], [2; 14]).unwrap();
        assert_eq!(repeated.local_work, [25; 14]);
        assert_eq!(repeated.token_comparison, [25; 14]);
        assert_eq!(
            formal_work(1, &costs, &[[Some(4); 14]; 2], &[2, 2], [2; 14]),
            Err(Refusal::Generated)
        );
        let missing = Costs {
            native_pref: [None; 14],
            ..costs
        };
        assert_eq!(
            formal_work(0, &missing, &[], &[], [0; 14]),
            Err(Refusal::Cost)
        );
        let overflow = Costs {
            caller_caps: [Some(u64::MAX); 14],
            native_pref: [Some(1); 14],
            dispatcher: [Some(0); 14],
        };
        assert_eq!(
            formal_work(1, &overflow, &[], &[], [0; 14]),
            Err(Refusal::Overflow)
        );
        let per_attempt = Costs {
            caller_caps: [Some(0); 14],
            native_pref: [Some(u64::MAX); 14],
            dispatcher: [Some(1); 14],
        };
        assert_eq!(
            formal_work(0, &per_attempt, &[], &[], [0; 14]),
            Err(Refusal::Overflow)
        );
    }
}
