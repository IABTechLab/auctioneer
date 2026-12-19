//! Actual source-owned P/V composition, conditional on named cap/layout DATA.
//! No input accepts a cost vector. Missing source owners remain explicit terms;
//! Completion requires the checked, source-bound formula below, not projection alone.

use super::{
    CoordinatorSourceWork, CurrentSourceWorkPlans, ReportInspection, StorageWorkFacts, attempts,
    caller_work, correspondence, dispatcher_work, operations, preflight_work, work,
};
use caller_work::{catalogue, pricing, retirement, source};
use operations::{
    WorkLedger,
    premises::{
        NodeOperands, Transfer,
        generated::{DeclarationKey, GeneratedWorkLayouts, symbolic},
    },
    source_syntax::{OriginalCall, original_calls, tokens},
};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::mem;
use work::source_events::{Plan, Population, Rule as EventRule};

#[derive(Debug, Eq, PartialEq)]
pub(super) enum Refusal {
    Source,
    SingleAttempt,
    Population,
    Layout,
    Ledger,
    Overflow,
    Caller(pricing::Refusal),
    Cleanup(retirement::Refusal),
    Catalogue(catalogue::Refusal),
    Preflight(preflight_work::Refusal),
    Dispatcher(dispatcher_work::Refusal),
    Attempts(attempts::Refusal),
}

// Numeric operands are conditional target DATA tied to original source keys.
// Neither this interface nor its implementations can provide work coefficients.
pub(super) trait Operands {
    fn cap(&self, expression: &work::CapExpression) -> Option<u64>;
    fn root_key_bytes(&self, source: &work::CallerKeyBytes) -> Option<u64>;
    fn allowance(&self, setup: &work::BudgetSetupSource, constructor: &OriginalCall)
    -> Option<u64>;
    fn generated(&self) -> &GeneratedWorkLayouts;
    fn node(&self) -> NodeOperands;
    fn caller_layout(&self, request: &source::LayoutOperand) -> Option<u64>;
    fn preflight_layout(&self, request: &preflight_work::LayoutRequest) -> Option<u64>;
    fn dispatcher_layout(&self, request: &dispatcher_work::LayoutRequest) -> Option<u64>;
    fn catalogue_layout(&self, request: &catalogue::Layout) -> Option<u64>;
}

// Borrow the owned plans while the source window is still open. Composition
// must not depend on a report which can only be rendered after it completes.
#[derive(Clone, Copy)]
pub(super) struct Inputs<'a> {
    pub facts: StorageWorkFacts<'a>,
    pub plans: &'a CurrentSourceWorkPlans,
    pub coordinator: &'a Result<CoordinatorSourceWork, super::Refusal>,
    pub scalar: &'a Result<operations::premises::ScalarPrefixWork, super::Refusal>,
}

pub(super) struct SourceWork<'a> {
    input: Inputs<'a>,
    generated: symbolic::Work<'a>,
    preflight: &'a preflight_work::Projection,
    caller: &'a caller_work::Projection,
    dispatcher: &'a dispatcher_work::OwnedDispatcherWork,
    attempts: &'a attempts::OwnedPlan,
    shape: &'a correspondence::SourceShape,
    // Two source bodies only, entered once per attempted validation.
    // Scope availability and Native wrapper inputs keep their separate owners.
    native_catalogue_lookup: catalogue::NativeOwnerLookup<'a>,
}

// One substitution of each actual cap symbol is reused by caller retirement,
// attempt multiplication and the final formula; a stateful DATA callback may
// not silently supply different populations to sibling kernels.
struct ResolvedCaps<'a> {
    entries: Vec<(&'a work::CapExpression, u64)>,
}

impl ResolvedCaps<'_> {
    fn value(&self, expression: &work::CapExpression) -> Option<u64> {
        self.entries
            .iter()
            .find_map(|(original, value)| (*original == expression).then_some(*value))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
enum Outer {
    CallerAndRetirement,
    CatalogueScopes,
    NativeOwnerAttempts,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
enum Attempt {
    PreflightOne,
    DispatcherOne,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum KernelFunction {
    FixedTransfers,
    Primitive,
    OptionResult,
    BorrowedView,
    CloneKey,
    VacantEntry,
    Message(u64),
    Push,
    Retain,
    TemporaryErrorDrop,
    ErrorOwnTransfers,
    JsonFieldView,
    Environment { fields: u64, internal: u64 },
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Application {
    function: KernelFunction,
    calls: Vec<OriginalCall>,
    body: Option<work::SourceAnchor>,
    counts: Vec<source::Count>,
    operands: Vec<source::LayoutOperand>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CoveredCall {
    binding: source::CallBinding,
    kernels: Vec<usize>,
    delegates: Vec<source::DelegatedCall>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CoverageReceipt {
    calls: Vec<CoveredCall>,
    own: Vec<(work::SourceAnchor, BTreeMap<Population, source::Count>)>,
    error_owner: super::type_support::Id,
    consumption: source::ConsumptionReceipt,
}

#[cfg_attr(test, derive(Clone))]
#[derive(Debug, Eq, PartialEq)]
struct CheckedScopeReceipt {
    operands: Vec<source::LayoutOperand>,
    // Original producer and immediate consumer of the same borrowed view.
    catalogue_inputs: Vec<(OriginalCall, OriginalCall)>,
}

#[cfg_attr(test, derive(Clone))]
#[derive(Debug, Eq, PartialEq)]
struct SourcePlans {
    applications: Vec<Application>,
    representations: Vec<source::RepresentationBinding>,
    caps: [work::CapExpression; 3],
    root_key_bytes: work::CallerKeyBytes,
    catalogue: Vec<catalogue::Layout>,
    preflight: Vec<(preflight_work::LayoutKey, preflight_work::LayoutRequest)>,
    dispatcher: Vec<dispatcher_work::LayoutRequest>,
    generated: BTreeSet<operations::premises::generated::GeneratedLayoutKey>,
    declarations: Vec<DeclarationKey>,
    allowance: OriginalCall,
    services: attempts::ServiceSources,
}

// One assignment per canonical operand is shared across all stages. The
// two Native parameter aliases consume the caller's existing NameView value.
struct OperandValues {
    caller: Vec<(source::LayoutOperand, u64)>,
    catalogue: BTreeMap<catalogue::Layout, u64>,
    preflight: Vec<(preflight_work::LayoutRequest, u64)>,
    dispatcher: Vec<(dispatcher_work::LayoutRequest, u64)>,
}

impl OperandValues {
    fn caller(&self, request: &source::LayoutOperand) -> Option<u64> {
        self.caller
            .iter()
            .find(|(original, _)| original == request)
            .map(|(_, bytes)| *bytes)
    }
}

impl SourcePlans {
    fn assign(
        &self,
        operands: &impl Operands,
        generated: &GeneratedWorkLayouts,
        catalogue: &catalogue::CatalogueSourceWork,
        scope: &catalogue::ScopeReceipt<'_>,
    ) -> Result<OperandValues, Refusal> {
        if self.catalogue.as_slice() != catalogue.layouts() {
            return Err(Refusal::Source);
        }
        let mut caller = Vec::new();
        for request in self
            .representations
            .iter()
            .map(|row| &row.operand)
            .chain(self.applications.iter().flat_map(|row| &row.operands))
        {
            if *request != source::LayoutOperand::ReportingNode
                && !caller.iter().any(|(original, _)| original == request)
            {
                caller.push((
                    request.clone(),
                    operands.caller_layout(request).ok_or(Refusal::Layout)?,
                ));
            }
        }
        let mut result = OperandValues {
            caller,
            catalogue: BTreeMap::new(),
            preflight: Vec::new(),
            dispatcher: Vec::new(),
        };
        let view = self
            .applications
            .iter()
            .find(|row| row.function == KernelFunction::BorrowedView)
            .and_then(|row| row.operands.first())
            .ok_or(Refusal::Source)?;
        // covers_input deliberately uses owner identity. Iterate the original
        // checked catalogue, never the cloned immutable interface keys above.
        for request in catalogue.layouts() {
            let alias = scope.covers_input(request);
            let bytes = if alias {
                result.caller(view).ok_or(Refusal::Layout)?
            } else {
                operands.catalogue_layout(request).ok_or(Refusal::Layout)?
            };
            if result.catalogue.insert(request.clone(), bytes).is_some() {
                return Err(Refusal::Source);
            }
        }
        for (_, request) in &self.preflight {
            if !result
                .preflight
                .iter()
                .any(|(original, _)| original == request)
            {
                result.preflight.push((
                    request.clone(),
                    operands.preflight_layout(request).ok_or(Refusal::Layout)?,
                ));
            }
        }
        for request in &self.dispatcher {
            if request
                .generated
                .as_ref()
                .is_some_and(|key| !generated.transfers.contains_key(key))
            {
                return Err(Refusal::Layout);
            }
            if request.generated.is_none()
                && !result
                    .dispatcher
                    .iter()
                    .any(|(original, _)| original == request)
            {
                result.dispatcher.push((
                    request.clone(),
                    operands.dispatcher_layout(request).ok_or(Refusal::Layout)?,
                ));
            }
        }
        Ok(result)
    }
}

// CurrentSourceWorkPlans remains the owner of function bodies and event plans.
// This stores small cloned type-binding ASTs and OriginalCall records for the
// immutable application/coverage interfaces, not cloned executable plans.
#[cfg_attr(test, derive(Clone))]
#[derive(Debug, Eq, PartialEq)]
pub(super) struct OwnedFormula {
    source_binding: Value,
    outer: [Outer; 3],
    attempt: [Attempt; 2],
    coverage: CoverageReceipt,
    scopes: CheckedScopeReceipt,
    plans: SourcePlans,
}

#[derive(Debug, Eq, PartialEq)]
pub(super) struct WholePartition {
    pub local: ConditionalPartition,
    pub with_services: [u64; 14],
}

pub(super) fn compile(input: Inputs<'_>) -> Result<OwnedFormula, Refusal> {
    project(input)
        .inspect_err(|_error| work::source_refusal("formula/project", None))?
        .compile()
        .inspect_err(|_error| work::source_refusal("formula/compile", None))
}

impl OwnedFormula {
    pub(super) fn evaluate(
        &self,
        input: Inputs<'_>,
        operands: &impl Operands,
        admitted: &[(DeclarationKey, u64)],
        services: &attempts::ServiceFacts<'_>,
    ) -> Result<WholePartition, Refusal> {
        let original = self.bind(input)?;
        let local =
            original.evaluate_stages(self.outer, self.attempt, &self.plans, operands, admitted)?;
        let with_services = local
            .priced
            .including_services(services)
            .map_err(Refusal::Attempts)?;
        Ok(WholePartition {
            local,
            with_services,
        })
    }

    fn bind<'a>(&self, input: Inputs<'a>) -> Result<SourceWork<'a>, Refusal> {
        let original = project(input)?;
        if input.facts.numeric.source_binding() != &self.source_binding
            || self != &original.compile()?
        {
            return Err(Refusal::Source);
        }
        Ok(original)
    }
}
#[derive(Debug, Eq, PartialEq)]
pub(super) struct ConditionalPartition {
    // Conditional on named target operands; source scopes are checked at compile.
    pub priced: attempts::FormalBound,
    pub native_catalogue_attempts: [u64; 14],
    pub caller_and_retirement: [u64; 14],
    pub catalogue_per_scope: [u64; 14],
    pub preflight_per_attempt: [u64; 14],
    pub dispatcher_per_attempt: [u64; 14],
}

pub(super) fn project(input: Inputs<'_>) -> Result<SourceWork<'_>, Refusal> {
    let facts = input.facts;
    let retained = input.plans;
    let generated_source = retained
        .generated
        .as_ref()
        .map_err(|_error| Refusal::Source)?;
    let formats = facts
        .format_stack
        .as_ref()
        .map_err(|_error| Refusal::Source)?;
    let generated = symbolic::fold(
        &facts.numeric.generated(),
        generated_source,
        facts.histories,
        formats,
        facts.calls,
    )
    .inspect_err(|_error| work::source_refusal("formula/symbolic_fold", None))
    .map_err(|_error| Refusal::Source)?;
    symbolic::common_domain(generated_source, &generated)
        .inspect_err(|_error| work::source_refusal("formula/common_domain", None))
        .map_err(|_error| Refusal::Source)?;
    let preflight = retained
        .preflight
        .as_ref()
        .map_err(|_error| Refusal::Source)?;
    let caller = retained.caller.as_ref().map_err(|_error| Refusal::Source)?;
    let attempts = retained
        .attempts
        .as_ref()
        .map_err(|_error| Refusal::Source)?;
    let coordinator = input
        .coordinator
        .as_ref()
        .map_err(|_error| Refusal::Source)?;
    let shape = retained
        .shape
        .as_ref()
        .inspect_err(|_error| work::source_refusal("formula/shape_input", None))
        .map_err(|_error| Refusal::Source)?;
    let dispatcher = retained
        .dispatcher
        .as_ref()
        .map_err(|_error| Refusal::Source)?;
    dispatcher
        .check_expression(&generated)
        .map_err(Refusal::Dispatcher)?;
    check_owned_plans(input, preflight, caller)
        .inspect_err(|_error| work::source_refusal("formula/owned_plans", None))?;
    attempts
        .check(&attempts::Inputs {
            facts,
            coordinator: input.coordinator,
            caller: caller.parts(),
            generated: &generated,
        })
        .inspect_err(|_error| work::source_refusal("formula/attempts_join", None))
        .map_err(Refusal::Attempts)?;
    let fresh_shape = correspondence::derive(
        &generated,
        attempts.policy,
        attempts.gate.clone(),
        coordinator,
    )
    .inspect_err(|_error| work::source_refusal("formula/shape_join", None))
    .map_err(|_error| Refusal::Source)?;
    if shape != &fresh_shape {
        return Err(Refusal::Source);
    }
    Ok(SourceWork {
        input,
        generated,
        preflight,
        caller,
        attempts,
        shape,
        dispatcher,
        native_catalogue_lookup: caller
            .catalogue()
            .native_owner_lookup(&native_catalogue_lookup(facts.calls)?, facts.calls)
            .map_err(Refusal::Catalogue)?,
    })
}

fn check_owned_plans(
    input: Inputs<'_>,
    preflight: &preflight_work::Projection,
    caller: &caller_work::Projection,
) -> Result<(), Refusal> {
    let rebuilt_preflight =
        preflight_work::for_facts(Some(input.facts), input.coordinator, input.scalar)
            .map_err(Refusal::Preflight)?;
    if preflight != &rebuilt_preflight {
        return Err(Refusal::Source);
    }
    // P is already a complete one-attempt prefix; multiplying a population-
    // weighted prefix again would double-charge the attempt population.
    single_attempt(preflight.scalar().attempts)?;
    let rebuilt_caller = caller_work::for_facts(Some(input.facts), input.coordinator)
        .map_err(|_error| Refusal::Source)?;
    if caller != &rebuilt_caller {
        return Err(Refusal::Source);
    }
    Ok(())
}

fn single_attempt(attempts: u64) -> Result<(), Refusal> {
    if attempts != 1 {
        return Err(Refusal::SingleAttempt);
    }
    Ok(())
}

fn native_catalogue_lookup(calls: &work::SourceCallCensus) -> Result<OriginalCall, Refusal> {
    let mut selected = calls
        .coordinator
        .get("Native::validate_native_parameters")
        .ok_or(Refusal::Source)?
        .iter()
        .filter(|call| call.callee == "super :: staging :: native_owner");
    let original = selected.next().ok_or(Refusal::Source)?;
    if selected.next().is_some()
        || original.receiver.is_some()
        || original.arguments.as_slice() != ["name"]
    {
        return Err(Refusal::Source);
    }
    Ok(original.clone())
}

fn closed_count(expression: &source::Count) -> Result<(), Refusal> {
    use source::{Count, PopulationAxis};
    match expression {
        Count::PopulationAxis(PopulationAxis::Views) => Err(Refusal::Population),
        Count::Literal(_)
        | Count::PopulationAxis(
            PopulationAxis::Scopes
            | PopulationAxis::Impressions
            | PopulationAxis::Predicates
            | PopulationAxis::Native
            | PopulationAxis::Clock
            | PopulationAxis::Errors,
        ) => Ok(()),
        Count::Add(children) | Count::Multiply(children) | Count::Maximum(children) => {
            if children.is_empty() {
                return Err(Refusal::Population);
            }
            for child in children {
                closed_count(child)?;
            }
            Ok(())
        }
    }
}

fn application(
    parts: &source::CallerWorkParts,
    original: &source::KernelApplication,
) -> Result<Application, Refusal> {
    use source::{Kernel, LayoutOperand, WrapperPort};
    let (function, counts, operands) = match &original.kernel {
        Kernel::FixedTransfers {
            calls,
            representations,
        } => (
            KernelFunction::FixedTransfers,
            vec![calls.clone()],
            representations.clone(),
        ),
        Kernel::Primitive { calls } => (KernelFunction::Primitive, vec![calls.clone()], Vec::new()),
        Kernel::OptionResult {
            calls,
            representations,
        } => (
            KernelFunction::OptionResult,
            vec![calls.clone()],
            representations.clone(),
        ),
        Kernel::BorrowedView { calls } => (
            KernelFunction::BorrowedView,
            vec![calls.clone()],
            vec![parts.wrappers.layout(WrapperPort::NameView)],
        ),
        Kernel::CloneKey { calls } => (
            KernelFunction::CloneKey,
            vec![calls.clone()],
            vec![
                parts.wrappers.layout(WrapperPort::BoxChild),
                parts.wrappers.layout(WrapperPort::KeyReturn),
            ],
        ),
        Kernel::VacantEntry { calls } => (
            KernelFunction::VacantEntry,
            vec![calls.clone()],
            vec![LayoutOperand::ReportingNode],
        ),
        Kernel::Message { bytes, calls } => (
            KernelFunction::Message(*bytes),
            vec![calls.clone()],
            Vec::new(),
        ),
        Kernel::Push {
            per_scope,
            scopes,
            entry,
        } => (
            KernelFunction::Push,
            vec![per_scope.clone(), scopes.clone()],
            vec![LayoutOperand::ErrorEntry(entry.clone())],
        ),
        Kernel::Retain { calls, impression } => (
            KernelFunction::Retain,
            vec![calls.clone()],
            vec![LayoutOperand::Impression(impression.clone())],
        ),
        Kernel::TemporaryErrorDrop { owner, calls } => (
            KernelFunction::TemporaryErrorDrop,
            vec![calls.clone()],
            vec![LayoutOperand::ErrorEntry(owner.clone())],
        ),
        Kernel::ErrorOwnTransfers {
            owner,
            source,
            calls,
        } => (
            KernelFunction::ErrorOwnTransfers,
            vec![calls.clone()],
            vec![
                LayoutOperand::ErrorChoicePair(owner.clone()),
                LayoutOperand::NativeErrorArgument { source: *source },
            ],
        ),
        Kernel::JsonFieldView {
            calls,
            return_covered_by,
            ..
        } => (
            KernelFunction::JsonFieldView,
            vec![calls.clone()],
            vec![return_covered_by.clone()],
        ),
        Kernel::Environment {
            fields_upper,
            calls,
            source,
            lexical,
            internal_handoffs,
        } => (
            environment_function(*fields_upper, *internal_handoffs)?,
            vec![calls.clone()],
            vec![LayoutOperand::Environment {
                source: *source,
                lexical: lexical.clone(),
            }],
        ),
    };
    finish_application(parts, original, function, counts, operands)
}

fn environment_function(fields: u64, internal: u64) -> Result<KernelFunction, Refusal> {
    if internal != 4 {
        return Err(Refusal::Source);
    }
    Ok(KernelFunction::Environment { fields, internal })
}

fn finish_application(
    parts: &source::CallerWorkParts,
    original: &source::KernelApplication,
    function: KernelFunction,
    counts: Vec<source::Count>,
    operands: Vec<source::LayoutOperand>,
) -> Result<Application, Refusal> {
    for count in &counts {
        closed_count(count)?;
    }
    if original.sources.is_empty() && original.body.is_none() {
        return Err(Refusal::Source);
    }
    if let Some((owner, body)) = &original.body
        && parts
            .own
            .iter()
            .filter(|row| row.source == *owner && &row.body == body)
            .count()
            != 1
    {
        return Err(Refusal::Source);
    }
    Ok(Application {
        function,
        calls: original.sources.clone(),
        body: original.body.as_ref().map(|(owner, _)| *owner),
        counts,
        operands,
    })
}

fn event_count_is_bound(
    parts: &source::CallerWorkParts,
    binding: &source::CallBinding,
    expected: &source::Count,
) -> bool {
    if &binding.population == expected {
        return true;
    }
    // The existing error owner conservatively sums the two source sites,
    // while its call binding retains the branch-sensitive Errors axis.
    // Retain both; neither is a guessed equality of runtime populations.
    let incoming = parts
        .delegates
        .iter()
        .filter(|row| row.owner == source::DelegatedOwner::ErrorConstructor)
        .map(|row| row.population.clone())
        .collect::<Vec<_>>();
    binding.population == source::Count::PopulationAxis(source::PopulationAxis::Errors)
        && !incoming.is_empty()
        && *expected == source::Count::Add(incoming)
        && parts.ownership.iter().any(|rule| {
            matches!(rule, work::SourceLifeRule::ErrorTransfer { message, .. }
                if message.source() == binding.source)
        })
}

fn cover_plan(
    parts: &source::CallerWorkParts,
    consumption: &source::ConsumptionReceipt,
    owner: work::SourceAnchor,
    plan: &Plan,
    populations: &BTreeMap<Population, source::Count>,
    covered: &mut Vec<CoveredCall>,
) -> Result<(), Refusal> {
    if populations.len() != plan.regions.len()
        || plan
            .regions
            .iter()
            .any(|region| !populations.contains_key(&region.population))
    {
        return Err(Refusal::Population);
    }
    for count in populations.values() {
        closed_count(count)?;
    }
    let events = plan
        .events
        .iter()
        .filter(|event| event.rule == EventRule::Call)
        .collect::<Vec<_>>();
    if events.len() != plan.opaque_entries.len() {
        return Err(Refusal::Source);
    }
    for (ordinal, event) in events.into_iter().enumerate() {
        if plan
            .opaque_entries
            .iter()
            .filter(|site| **site == event.site)
            .count()
            != 1
        {
            return Err(Refusal::Source);
        }
        let mut selected = parts
            .bindings
            .iter()
            .filter(|binding| binding.source == owner && binding.event == event.site);
        let binding = selected.next().ok_or(Refusal::Source)?;
        if selected.next().is_some()
            || binding.call.function != event.site.function
            || binding.call.ordinal != ordinal
            || binding.call.expression != event.expression
            || !event_count_is_bound(
                parts,
                binding,
                populations
                    .get(&event.population)
                    .ok_or(Refusal::Population)?,
            )
            || covered
                .iter()
                .any(|row| row.binding.source == owner && row.binding.event == event.site)
        {
            return Err(Refusal::Source);
        }
        let kernels = parts
            .kernels
            .iter()
            .enumerate()
            .filter_map(|(index, kernel)| kernel.sources.contains(&binding.call).then_some(index))
            .collect::<Vec<_>>();
        let delegates = parts
            .delegates
            .iter()
            .filter(|row| row.source == binding.call)
            .map(|row| {
                closed_count(&row.population)?;
                if row.population != binding.population {
                    return Err(Refusal::Source);
                }
                if consumption.contains(row) {
                    Ok(row.clone())
                } else {
                    Err(Refusal::Source)
                }
            })
            .collect::<Result<Vec<_>, _>>()?;
        if kernels.is_empty() && delegates.is_empty() {
            return Err(Refusal::Source);
        }
        covered.push(CoveredCall {
            binding: binding.clone(),
            kernels,
            delegates,
        });
    }
    Ok(())
}

fn coverage(
    parts: &source::CallerWorkParts,
    consumption: source::ConsumptionReceipt,
) -> Result<CoverageReceipt, Refusal> {
    let mut calls = Vec::new();
    let mut own = Vec::new();
    for body in &parts.own {
        if own.iter().any(|(owner, _)| *owner == body.source) {
            return Err(Refusal::Source);
        }
        cover_plan(
            parts,
            &consumption,
            body.source,
            &body.plan,
            &body.populations,
            &mut calls,
        )
        .inspect_err(|_error| {
            work::source_refusal(
                "formula/own_call_coverage",
                Some((&body.source.function_identity(), "-")),
            );
        })?;
        own.push((body.source, body.populations.clone()));
    }
    for kernel in &parts.kernels {
        if let source::Kernel::JsonFieldView {
            plan,
            calls: entries,
            ..
        } = &kernel.kernel
        {
            let mut populations = BTreeMap::new();
            for region in &plan.regions {
                if !matches!(region.population, Population::Function(_))
                    || populations
                        .insert(region.population.clone(), entries.clone())
                        .is_some()
                {
                    return Err(Refusal::Population);
                }
            }
            cover_plan(
                parts,
                &consumption,
                work::SourceAnchor::json_field_view(),
                plan,
                &populations,
                &mut calls,
            )
            .inspect_err(|_error| work::source_refusal("formula/json_call_coverage", None))?;
        }
    }
    if calls.is_empty() || calls.len() != parts.bindings.len() {
        return Err(Refusal::Source);
    }
    for call in parts
        .kernels
        .iter()
        .flat_map(|kernel| &kernel.sources)
        .chain(parts.delegates.iter().map(|delegate| &delegate.source))
    {
        if calls.iter().filter(|row| row.binding.call == *call).count() != 1 {
            return Err(Refusal::Source);
        }
    }
    parts.retirement.check().map_err(Refusal::Cleanup)?;
    let mut errors = parts
        .retirement
        .applications()
        .iter()
        .filter(|row| row.root == retirement::Root::ErrorTemporary);
    let error = errors.next().ok_or(Refusal::Source)?;
    let mut drops = parts.kernels.iter().filter_map(|row| {
        if let source::Kernel::TemporaryErrorDrop { owner, .. } = &row.kernel {
            Some(owner)
        } else {
            None
        }
    });
    if errors.next().is_some() || drops.next() != Some(&error.owner) || drops.next().is_some() {
        return Err(Refusal::Source);
    }
    Ok(CoverageReceipt {
        calls,
        own,
        error_owner: error.owner.clone(),
        consumption,
    })
}

// Exact matched Rust syntax, not a dependency-body price or callee allowlist.
fn residual_own_constructor(call: &OriginalCall, plan: &Plan) -> bool {
    let arguments = call
        .arguments
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>();
    let shape = matches!(
        (
            call.function.as_str(),
            call.callee.as_str(),
            arguments.as_slice()
        ),
        ("Native::validate_native_parameters", "Some", ["& true"])
            | ("Native::validate_native_parameters", "Ok", ["()"])
            | (
                "Native::validate_native_parameters",
                "Err",
                ["NativeSchemaError :: Deadline"
                    | "NativeSchemaError :: Unavailable"
                    | "NativeSchemaError :: InvalidParameters"]
            )
            | ("Budget::SchemaWorkBudget::evaluate", "Ok", ["validate ()"])
            | (
                "Budget::SchemaWorkBudget::evaluate",
                "Err",
                ["SchemaEvaluationError :: Deadline"
                    | "SchemaEvaluationError :: ZeroWork"
                    | "SchemaEvaluationError :: SingleWork"
                    | "SchemaEvaluationError :: Scratch"]
            )
    );
    shape
        && call.receiver.is_none()
        && plan
            .events
            .iter()
            .filter(|event| event.rule == EventRule::Call && event.site.function == call.function)
            .nth(call.ordinal)
            .is_some_and(|event| event.expression == call.expression)
}

fn residual_guest_exclusion(
    native: &syn::ItemFn,
    census: &[OriginalCall],
) -> Result<OriginalCall, Refusal> {
    let Some(syn::Stmt::Expr(syn::Expr::Block(guest), None)) = native.block.stmts.last() else {
        return Err(Refusal::Source);
    };
    let [attribute] = guest.attrs.as_slice() else {
        return Err(Refusal::Source);
    };
    let expected_attribute: syn::Attribute = syn::parse_quote!(#[cfg(target_arch = "wasm32")]);
    let expected_body: syn::Block = syn::parse_quote!({
        let _: (&str, &Value, &mut SchemaWorkBudget) = (name, value, budget);
        Err(NativeSchemaError::Unavailable)
    });
    if tokens(attribute) != tokens(&expected_attribute)
        || tokens(&guest.block) != tokens(&expected_body)
        || original_calls("Native::validate_native_parameters", &native.block) != census
    {
        return Err(Refusal::Source);
    }
    let actual = census.last().ok_or(Refusal::Source)?;
    let Some(syn::Stmt::Expr(tail, None)) = guest.block.stmts.last() else {
        return Err(Refusal::Source);
    };
    if actual.ordinal.checked_add(1) != Some(census.len())
        || actual.expression != tokens(tail)
        || actual.callee != "Err"
        || actual.receiver.is_some()
        || actual.arguments.as_slice() != ["NativeSchemaError :: Unavailable"]
    {
        return Err(Refusal::Source);
    }
    Ok(actual.clone())
}

impl SourceWork<'_> {
    // Metadata counts only: own constructors, guest exclusion, catalogue
    // roots and opaque core delegates. They do not supply work coefficients.
    fn check_coordinator_residual_consumers(
        &self,
        residuals: &[OriginalCall],
    ) -> Result<[usize; 4], Refusal> {
        let source = self.preflight.source();
        if residuals != source.projection.unresolved_calls.as_slice() {
            return Err(Refusal::Source);
        }
        self.classify_coordinator_residuals(residuals, &|call| self.core_residual_delegate(call))
    }

    fn classify_coordinator_residuals(
        &self,
        residuals: &[OriginalCall],
        delegate: &impl Fn(&OriginalCall) -> Result<bool, Refusal>,
    ) -> Result<[usize; 4], Refusal> {
        let source = self.preflight.source();
        super::generated_work::check_generated_admission_gate(
            &self.attempts.gate,
            self.input.facts.calls,
        )
        .map_err(|_gate_error| Refusal::Source)?;
        let native = source.native_closures.as_ref().ok_or(Refusal::Source)?;
        let native_calls = self
            .input
            .facts
            .calls
            .coordinator
            .get("Native::validate_native_parameters")
            .ok_or(Refusal::Source)?;
        let guest = residual_guest_exclusion(&self.attempts.native, native_calls)?;
        let mut seen = BTreeSet::new();
        let mut receipt = [0_usize; 4];
        for call in residuals {
            let originals = self
                .input
                .facts
                .calls
                .coordinator
                .get(&call.function)
                .ok_or(Refusal::Source)?;
            if originals.get(call.ordinal) != Some(call)
                || !seen.insert((&call.function, call.ordinal))
            {
                return Err(Refusal::Source);
            }
            let bucket = if call == &guest {
                1
            } else if self.caller.catalogue().consumes_native_call(call) {
                2
            } else if residual_own_constructor(call, &native.own.plan) {
                0
            } else {
                if !matches!(
                    call.function.as_str(),
                    "Native::validate_native_parameters" | "Budget::SchemaWorkBudget::evaluate"
                ) {
                    return Err(Refusal::Source);
                }
                let event = native
                    .own
                    .plan
                    .events
                    .iter()
                    .filter(|event| {
                        event.rule == EventRule::Call && event.site.function == call.function
                    })
                    .nth(call.ordinal)
                    .ok_or(Refusal::Source)?;
                if event.expression != call.expression || !delegate(call)? {
                    work::source_refusal(
                        "formula/residual_delegate",
                        Some((&call.function, &call.expression)),
                    );
                    return Err(Refusal::Source);
                }
                3
            };
            let count = receipt.get_mut(bucket).ok_or(Refusal::Source)?;
            *count = count.checked_add(1).ok_or(Refusal::Overflow)?;
        }
        Ok(receipt)
    }

    fn core_residual_delegate(&self, call: &OriginalCall) -> Result<bool, Refusal> {
        let source = self.preflight.source();
        let native = source.native_closures.as_ref().ok_or(Refusal::Source)?;
        if self
            .attempts
            .clock_sites
            .iter()
            .filter(|entry| *entry == call)
            .count()
            == 1
            || call == self.native_catalogue_lookup.entry()
            || call == &native.fallback.call
            || self.attempts.gate.consumes_source_call(call)
        {
            return Ok(true);
        }
        let budget_call = native
            .budget_validation_call(self.input.facts.calls)
            .map_err(|_budget_error| Refusal::Source)?;
        if call == budget_call {
            return Ok(true);
        }
        let input = source.preflight.as_ref().ok_or(Refusal::Source)?;
        Ok(input
            .own
            .regions
            .iter()
            .filter(|region| {
                region.population == Population::Function("Input::measure_schema_input".to_owned())
            })
            .count()
            == 1
            && source.projection.sites.iter().any(|site| {
                site.call.function == call.function
                    && site.helper == work::CoordinatorHelper::FixedShell
                    && site.signature.receiver.rust_type
                        == "Result<SchemaInputStats,SchemaInputError>"
                    && site.call.receiver.as_ref() == Some(&call.expression)
            }))
    }

    fn checked_coverage(
        &self,
        parts: &source::CallerWorkParts,
    ) -> Result<CoverageReceipt, Refusal> {
        let caller = self
            .input
            .facts
            .caller
            .as_ref()
            .map_err(|_caller_error| Refusal::Source)?;
        let native = self
            .preflight
            .source()
            .native_closures
            .as_ref()
            .ok_or(Refusal::Source)?;
        let receipt = source::check_consumption(parts, caller, native)
            .inspect_err(|_error| work::source_refusal("formula/caller_consumption", None))
            .map_err(|_consumption_error| Refusal::Source)?;
        let scopes = self
            .scope_bindings(&self.caller_catalogue_receipt()?)
            .inspect_err(|_error| work::source_refusal("formula/consumption_scopes", None))?;
        let services = self.attempts.service_sources().map_err(Refusal::Attempts)?;
        for row in &receipt.external {
            match row.owner {
                source::DelegatedOwner::CatalogueRequired
                | source::DelegatedOwner::CatalogueAvailable => {
                    if row.population
                        != source::Count::PopulationAxis(source::PopulationAxis::Scopes)
                        || scopes
                            .catalogue_inputs
                            .iter()
                            .filter(|(_, call)| call == &row.source)
                            .count()
                            != 1
                    {
                        work::source_refusal(
                            "formula/catalogue_consumer",
                            Some((&row.source.function, &row.source.expression)),
                        );
                        return Err(Refusal::Source);
                    }
                }
                source::DelegatedOwner::NativeValidation
                | source::DelegatedOwner::NativeExpiryEnvironment => {
                    self.check_native_consumer(parts, row, native)
                        .inspect_err(|_error| {
                            work::source_refusal(
                                "formula/native_consumer",
                                Some((&row.source.function, &row.source.expression)),
                            );
                        })?;
                }
                source::DelegatedOwner::ClockCaller if services.consumes_clock(row) => {}
                source::DelegatedOwner::ClockCaller
                | source::DelegatedOwner::JsonFieldView
                | source::DelegatedOwner::ErrorConstructor
                | source::DelegatedOwner::NameView
                | source::DelegatedOwner::RetainBody
                | source::DelegatedOwner::FixedConstructor
                | source::DelegatedOwner::EntryDefault => return Err(Refusal::Source),
            }
        }
        coverage(parts, receipt)
            .inspect_err(|_error| work::source_refusal("formula/call_coverage", None))
    }

    fn check_native_consumer(
        &self,
        parts: &source::CallerWorkParts,
        row: &source::DelegatedCall,
        native: &work::closure_env::NativeClosureWork,
    ) -> Result<(), Refusal> {
        let identity = format!("Native::{}", self.attempts.native.sig.ident);
        if row.population != source::Count::PopulationAxis(source::PopulationAxis::Native)
            || self.attempts.native.sig.ident != row.source.callee
            || native
                .own
                .plan
                .regions
                .iter()
                .filter(|region| region.population == Population::Function(identity.clone()))
                .count()
                != 1
        {
            return Err(Refusal::Source);
        }
        if row.owner == source::DelegatedOwner::NativeExpiryEnvironment
            && (native
                .environments
                .iter()
                .filter(|environment| *environment == &self.attempts.expiry)
                .count()
                != 1
                || parts
                    .callbacks
                    .iter()
                    .filter(|callback| {
                        callback.source == row.source
                            && callback.argument == 3
                            && callback.environment_owned_by_native
                            && row.source.arguments.get(callback.argument)
                                == Some(&callback.expression)
                    })
                    .count()
                    != 1)
        {
            return Err(Refusal::Source);
        }
        Ok(())
    }

    fn compile(&self) -> Result<OwnedFormula, Refusal> {
        let parts = self.caller.parts();
        parts
            .wrappers
            .check(parts, self.input.facts.numeric)
            .inspect_err(|_error| work::source_refusal("formula/wrapper_scope", None))
            .map_err(|_error| Refusal::Source)?;
        self.dispatcher
            .check_expression(&self.generated)
            .map_err(Refusal::Dispatcher)?;
        self.check_coordinator_residual_consumers(
            &self.preflight.source().projection.unresolved_calls,
        )
        .inspect_err(|_error| work::source_refusal("formula/residual_consumers", None))?;
        let coverage = self
            .checked_coverage(parts)
            .inspect_err(|_error| work::source_refusal("formula/consumption", None))?;
        let receipt = self
            .caller_catalogue_receipt()
            .inspect_err(|_error| work::source_refusal("formula/catalogue_receipt", None))?;
        let scopes = self
            .scope_bindings(&receipt)
            .inspect_err(|_error| work::source_refusal("formula/scope_bindings", None))?;
        let lineage = parts.coverage.populations();
        let plans = SourcePlans {
            applications: parts
                .kernels
                .iter()
                .map(|kernel| application(parts, kernel))
                .collect::<Result<Vec<_>, _>>()?,
            representations: parts.representations.clone(),
            caps: [
                lineage.bidders().clone(),
                lineage.impressions().clone(),
                parts.coverage.imp_preservation().imp_nodes_upper().clone(),
            ],
            root_key_bytes: parts.coverage.borrowed_storage().key_bytes().clone(),
            catalogue: self.caller.catalogue().layouts().to_vec(),
            preflight: self
                .preflight
                .layouts()
                .iter()
                .map(|(key, request)| (key.clone(), request.clone()))
                .collect(),
            dispatcher: self.dispatcher.layouts.clone(),
            generated: self.generated.layouts.clone(),
            declarations: self.generated.source.declarations.keys().cloned().collect(),
            allowance: self.attempts.budget_constructor.clone(),
            services: self.attempts.service_sources().map_err(Refusal::Attempts)?,
        };
        Ok(OwnedFormula {
            source_binding: self.input.facts.numeric.source_binding().clone(),
            outer: [
                Outer::CallerAndRetirement,
                Outer::CatalogueScopes,
                Outer::NativeOwnerAttempts,
            ],
            attempt: [Attempt::PreflightOne, Attempt::DispatcherOne],
            coverage,
            scopes,
            plans,
        })
    }

    pub(super) fn evaluate(
        &self,
        operands: &impl Operands,
        admitted: &[(DeclarationKey, u64)],
    ) -> Result<ConditionalPartition, Refusal> {
        let formula = self.compile()?;
        self.evaluate_stages(
            formula.outer,
            formula.attempt,
            &formula.plans,
            operands,
            admitted,
        )
    }

    fn evaluate_stages(
        &self,
        outer_stages: [Outer; 3],
        attempt_stages: [Attempt; 2],
        plans: &SourcePlans,
        operands: &impl Operands,
        admitted: &[(DeclarationKey, u64)],
    ) -> Result<ConditionalPartition, Refusal> {
        let generated_layouts = operands.generated();
        let receipt = self.caller_catalogue_receipt()?;
        let assigned = plans.assign(
            operands,
            generated_layouts,
            self.caller.catalogue(),
            &receipt,
        )?;
        let caps = self.bind_caps(operands)?;
        let counts = self
            .attempts
            .counts(&|expression| caps.value(expression))
            .map_err(Refusal::Attempts)?;
        let outer_values = self.evaluate_outer(outer_stages, operands, &caps, counts, &assigned)?;
        let outer = outer_values
            .values()
            .try_fold([0; 14], |sum, row| add(sum, *row))?;
        let attempt_values =
            self.evaluate_attempts(attempt_stages, &assigned, generated_layouts)?;
        let caller = *outer_values
            .get(&Outer::CallerAndRetirement)
            .ok_or(Refusal::Source)?;
        let catalogue = *outer_values
            .get(&Outer::CatalogueScopes)
            .ok_or(Refusal::Source)?;
        let native_catalogue = *outer_values
            .get(&Outer::NativeOwnerAttempts)
            .ok_or(Refusal::Source)?;
        let preflight = *attempt_values
            .get(&Attempt::PreflightOne)
            .ok_or(Refusal::Source)?;
        let dispatcher = *attempt_values
            .get(&Attempt::DispatcherOne)
            .ok_or(Refusal::Source)?;
        // These three vectors are constructed HERE from the actual source
        // kernels. They are not parameters, fixtures, or independent authority.
        let evaluation = attempts::Evaluation {
            source: attempts::Inputs {
                facts: self.input.facts,
                coordinator: self.input.coordinator,
                caller: self.caller.parts(),
                generated: &self.generated,
            },
            shape: self.shape,
            layouts: generated_layouts,
            allowance: attempts::Allowance {
                setup: &self.attempts.budget_setup,
                constructor: &self.attempts.budget_constructor,
                units: operands.allowance(
                    &self.attempts.budget_setup,
                    &self.attempts.budget_constructor,
                ),
            },
            costs: attempts::Costs {
                caller_caps: outer.map(Some),
                native_pref: preflight.map(Some),
                dispatcher: dispatcher.map(Some),
            },
            admitted,
        };
        let priced = self
            .attempts
            .evaluate(&evaluation, &|expression| caps.value(expression))
            .map_err(Refusal::Attempts)?;
        Ok(ConditionalPartition {
            priced,
            caller_and_retirement: caller,
            catalogue_per_scope: catalogue,
            preflight_per_attempt: preflight,
            dispatcher_per_attempt: dispatcher,
            native_catalogue_attempts: native_catalogue,
        })
    }

    fn bind_caps(&self, operands: &impl Operands) -> Result<ResolvedCaps<'_>, Refusal> {
        let coverage = &self.caller.parts().coverage;
        let lineage = coverage.populations();
        let mut entries: Vec<(&work::CapExpression, u64)> = Vec::new();
        for expression in [
            lineage.bidders(),
            lineage.impressions(),
            coverage.imp_preservation().imp_nodes_upper(),
        ] {
            if !entries.iter().any(|(prior, _)| *prior == expression) {
                entries.push((
                    expression,
                    operands.cap(expression).ok_or(Refusal::Population)?,
                ));
            }
        }
        Ok(ResolvedCaps { entries })
    }

    fn evaluate_outer(
        &self,
        stages: [Outer; 3],
        operands: &impl Operands,
        caps: &ResolvedCaps<'_>,
        counts: attempts::Counts,
        assigned: &OperandValues,
    ) -> Result<BTreeMap<Outer, [u64; 14]>, Refusal> {
        let receipt = self.caller_catalogue_receipt()?;
        let mut rows = BTreeMap::new();
        for stage in stages {
            let row = match stage {
                Outer::CallerAndRetirement => {
                    self.price_caller(operands, caps, counts, &|request| assigned.caller(request))?
                }
                Outer::CatalogueScopes => helper_units(
                    &self
                        .caller
                        .catalogue()
                        .upper_joined(
                            self.input.facts.numeric,
                            counts.scopes,
                            &|request| assigned.catalogue.get(request).copied(),
                            &receipt,
                        )
                        .map_err(Refusal::Catalogue)?,
                )?,
                // This owner is already weighted by A. It stays in outer P,
                // never another per-attempt or generated contribution.
                Outer::NativeOwnerAttempts => helper_units(
                    &self
                        .native_catalogue_lookup
                        .upper(self.input.facts.numeric, counts.attempts, &|request| {
                            assigned.catalogue.get(request).copied()
                        })
                        .map_err(Refusal::Catalogue)?,
                )?,
            };
            if rows.insert(stage, row).is_some() {
                return Err(Refusal::Source);
            }
        }
        Ok(rows)
    }

    fn evaluate_attempts(
        &self,
        stages: [Attempt; 2],
        assigned: &OperandValues,
        generated: &GeneratedWorkLayouts,
    ) -> Result<BTreeMap<Attempt, [u64; 14]>, Refusal> {
        let mut rows = BTreeMap::new();
        for stage in stages {
            let row = match stage {
                Attempt::PreflightOne => self.price_preflight(&|request| {
                    assigned
                        .preflight
                        .iter()
                        .find(|(original, _)| original == request)
                        .map(|(_, bytes)| *bytes)
                })?,
                Attempt::DispatcherOne => self
                    .dispatcher
                    .evaluate(
                        self.input.facts.numeric,
                        self.generated.source,
                        &|request| match &request.generated {
                            Some(key) => generated.transfers.get(key)?.inline_bytes,
                            None => assigned
                                .dispatcher
                                .iter()
                                .find(|(original, _)| original == request)
                                .map(|(_, bytes)| *bytes),
                        },
                    )
                    .map_err(Refusal::Dispatcher)?,
            };
            if rows.insert(stage, row).is_some() {
                return Err(Refusal::Source);
            }
        }
        Ok(rows)
    }

    fn caller_catalogue_receipt(&self) -> Result<catalogue::ScopeReceipt<'_>, Refusal> {
        let parts = self.caller.parts();
        parts
            .wrappers
            .check(parts, self.input.facts.numeric)
            .map_err(|_error| Refusal::Source)?;
        let receipt = self
            .caller
            .catalogue()
            .scope_receipt(parts)
            .map_err(Refusal::Catalogue)?;
        if !receipt.matches(parts, self.caller.catalogue()) {
            return Err(Refusal::Source);
        }
        Ok(receipt)
    }

    fn scope_bindings(
        &self,
        receipt: &catalogue::ScopeReceipt<'_>,
    ) -> Result<CheckedScopeReceipt, Refusal> {
        let parts = self.caller.parts();
        if !receipt.matches(parts, self.caller.catalogue()) {
            return Err(Refusal::Source);
        }
        let mut catalogue_inputs = Vec::new();
        for owner in [
            source::DelegatedOwner::CatalogueRequired,
            source::DelegatedOwner::CatalogueAvailable,
        ] {
            let mut consumers = parts.delegates.iter().filter(|row| row.owner == owner);
            let consumer = consumers.next().ok_or(Refusal::Source)?;
            if consumers.next().is_some() {
                return Err(Refusal::Source);
            }
            let mut views = parts.delegates.iter().filter(|row| {
                row.owner == source::DelegatedOwner::NameView
                    // The checked single-argument call places this exact
                    // occurrence next in the retained preorder census.
                    && row.source.function == consumer.source.function
                    && consumer.source.ordinal.checked_add(1) == Some(row.source.ordinal)
                    && consumer.source.arguments.first() == Some(&row.source.expression)
            });
            let view = views.next().ok_or(Refusal::Source)?;
            if views.next().is_some() {
                return Err(Refusal::Source);
            }
            catalogue_inputs.push((view.source.clone(), consumer.source.clone()));
        }
        Ok(CheckedScopeReceipt {
            operands: [
                source::WrapperPort::BoxChild,
                source::WrapperPort::KeyReturn,
                source::WrapperPort::NameView,
            ]
            .into_iter()
            .map(|port| parts.wrappers.layout(port))
            .collect(),
            catalogue_inputs,
        })
    }

    fn price_caller(
        &self,
        operands: &impl Operands,
        resolved: &ResolvedCaps<'_>,
        counts: attempts::Counts,
        layouts: &impl Fn(&source::LayoutOperand) -> Option<u64>,
    ) -> Result<[u64; 14], Refusal> {
        let original = self
            .input
            .facts
            .caller
            .as_ref()
            .map_err(|_error| Refusal::Source)?;
        let storage = original
            .storage_source()
            .map_err(|_error| Refusal::Source)?;
        let key_bytes = operands
            .root_key_bytes(storage.key_bytes())
            .ok_or(Refusal::Population)?;
        let caps = pricing::SourceCaps {
            scopes: counts.scopes,
            impressions: counts.impressions,
            key_bytes,
            clock_upper: counts.clock_upper,
        };
        // Validate named layouts and the source-owned wrapper scope even for
        // zero populations. Target DATA never supplies applicability.
        let priced = pricing::evaluate(
            self.caller.parts(),
            self.input.facts.numeric,
            caps,
            layouts,
            operands.node(),
        )
        .map_err(Refusal::Caller)?;
        self.join_retirement(resolved, &priced)
    }

    fn join_retirement(
        &self,
        resolved: &ResolvedCaps<'_>,
        priced: &pricing::PricedCaller,
    ) -> Result<[u64; 14], Refusal> {
        let common = &self.caller.parts().retirement;
        common.check().map_err(Refusal::Cleanup)?;
        let mut errors = common
            .applications()
            .iter()
            .filter(|application| application.root == retirement::Root::ErrorTemporary);
        let owner = errors.next().ok_or(Refusal::Source)?;
        if errors.next().is_some()
            || priced.temporary_retirements.len() != 1
            || priced
                .temporary_retirements
                .iter()
                .any(|item| item.owner != owner.owner)
        {
            return Err(Refusal::Source);
        }
        // Source::inspect already joins each child to the actual owning kernel
        // and source life rules. The deferred error root is consumed here once,
        // not added as a fourth independent retirement application.
        // The syntactic error-site sum is not the lifecycle maximum; its
        // mutually exclusive branch bound belongs to this checked common owner.
        // Caller kernel counts sum the two syntactic error sites; the common
        // retirement owner independently proves their branch-sensitive cap.
        // Do not require that syntactic sum to equal the Native attempt cap.
        let rows = common
            .evaluate(self.input.facts.numeric, &|symbol| {
                if let retirement::Operand::Cap(expression) = symbol {
                    resolved.value(expression)
                } else {
                    None
                }
            })
            .map_err(Refusal::Cleanup)?;
        rows.iter()
            .try_fold(priced.units, |sum, row| add(sum, helper_units(row)?))
    }

    fn price_preflight(
        &self,
        values: &impl Fn(&preflight_work::LayoutRequest) -> Option<u64>,
    ) -> Result<[u64; 14], Refusal> {
        let layouts = self
            .preflight
            .layouts()
            .iter()
            .map(|(key, request)| {
                let bytes = values(request).ok_or(Refusal::Layout)?;
                if bytes == 0 {
                    return Err(Refusal::Layout);
                }
                // The existing transfer premise's conservative source boundary
                // upper is selected here, not supplied by the target DATA caller.
                Ok((
                    key.clone(),
                    Transfer {
                        stride: Some(bytes),
                        handoffs: 4,
                    },
                ))
            })
            .collect::<Result<BTreeMap<_, _>, Refusal>>()?;
        self.preflight
            .evaluate(self.input.facts.numeric, &layouts)
            .map_err(Refusal::Preflight)
    }
}

// Scoped helper rows have exactly these seven units. None is not generally 0:
// any missing selected unit or unexpected extra unit refuses this projection.
fn helper_units(ledger: &WorkLedger) -> Result<[u64; 14], Refusal> {
    let [
        Some(source),
        Some(control),
        None,
        None,
        None,
        Some(comparisons),
        Some(scanned),
        Some(copied),
        None,
        None,
        Some(construction),
        None,
        Some(cleanup),
        None,
    ] = ledger.components()
    else {
        return Err(Refusal::Ledger);
    };
    Ok([
        source,
        control,
        0,
        0,
        0,
        comparisons,
        scanned,
        copied,
        0,
        0,
        construction,
        0,
        cleanup,
        0,
    ])
}

fn add(left: [u64; 14], right: [u64; 14]) -> Result<[u64; 14], Refusal> {
    let mut result = left;
    for (component, next) in result.iter_mut().zip(right) {
        *component = component.checked_add(next).ok_or(Refusal::Overflow)?;
    }
    Ok(result)
}

#[cfg(test)]
pub(super) fn assert_actual_source(inspection: &ReportInspection) {
    let input = Inputs {
        facts: inspection.facts(),
        plans: &inspection.derivations.work_plans,
        coordinator: &inspection.derivations.coordinator_source_work,
        scalar: &inspection.derivations.scalar_prefix_work,
    };
    let projection = project(input).unwrap();
    assert_selector_occurrences(&projection);
    let missing_coordinator = Err(super::Refusal::HelperWork);
    assert_eq!(
        project(Inputs {
            coordinator: &missing_coordinator,
            ..input
        })
        .map(|_| ()),
        Err(Refusal::Source),
    );
    assert_eq!(project(input).map(|_| ()), Ok(()));
    let missing_scalar = Err(super::Refusal::HelperWork);
    assert_eq!(
        project(Inputs {
            scalar: &missing_scalar,
            ..input
        })
        .map(|_| ()),
        Err(Refusal::Preflight(preflight_work::Refusal::Scalar)),
    );
    assert_eq!(project(input).map(|_| ()), Ok(()));
    assert_eq!(
        projection
            .caller
            .parts()
            .wrappers
            .check(projection.caller.parts(), input.facts.numeric),
        Ok(()),
    );
    let formula = compile(input).unwrap();
    assert_eq!(
        &formula.source_binding,
        input.facts.numeric.source_binding()
    );
    assert_eq!(formula.bind(input).map(|_| ()), Ok(()));
    assert_formula_controls(input, &formula);
    assert_coverage_controls(input);
    assert_coordinator_residual_controls(input);
    assert_alias_assignment(&projection, &formula);
    assert_eq!(
        projection.native_catalogue_lookup.entry(),
        &native_catalogue_lookup(&inspection.calls).unwrap(),
    );
    assert_eq!(
        projection.caller_catalogue_receipt().map(|receipt| {
            receipt.matches(projection.caller.parts(), projection.caller.catalogue())
        }),
        Ok(true),
    );
    let mut caller = caller_work::for_facts(Some(input.facts), input.coordinator)
        .unwrap()
        .into_parts();
    catalogue::assert_scope_controls(
        projection.caller.catalogue(),
        &mut caller,
        input.facts.numeric,
    );
    for caps in [[0, 0, 0], [2, 3, 5]] {
        assert_numeric_case(input, &projection, &formula, caps);
    }
    assert_eq!(inspection.derivations.work_formula.as_ref(), Ok(&formula));
}

#[cfg(test)]
fn assert_numeric_case(
    input: Inputs<'_>,
    projection: &SourceWork<'_>,
    formula: &OwnedFormula,
    caps: [u64; 3],
) {
    let scope = projection.caller_catalogue_receipt().unwrap();
    let aliases = projection
        .caller
        .catalogue()
        .layouts()
        .iter()
        .filter(|request| scope.covers_input(request))
        .cloned()
        .collect::<Vec<_>>();
    let operands = tests::LiteralData::new(0)
        .with_caps(&formula.plans.caps, caps)
        .with_generated(&projection.generated.layouts)
        .reject_catalogue_inputs(&aliases);
    let admitted = if caps[0] == 0 {
        Vec::new()
    } else {
        let declaration = formula.plans.declarations.first().unwrap();
        vec![(declaration.clone(), 1024), (declaration.clone(), 2048)]
    };
    let result = projection.evaluate(&operands, &admitted).unwrap();
    assert_eq!(result.priced.counts.scopes, caps[0]);
    assert_eq!(result.priced.counts.impressions, caps[1]);
    if caps[0] == 0 {
        assert_eq!(result.priced.work.local_work, [0; 14]);
        assert_eq!(result.priced.work.preflight_work, [0; 14]);
        assert_eq!(result.priced.work.admitted_work, [0; 14]);
        assert_eq!(result.priced.paid_debit, 0);
    } else {
        assert!(result.priced.work.local_work.iter().any(|unit| *unit > 0));
        assert!(
            result
                .priced
                .work
                .preflight_work
                .iter()
                .any(|unit| *unit > 0)
        );
        assert_eq!(result.priced.counts.predicates, 6);
        assert_eq!(result.priced.counts.attempts, 6);
        assert_eq!(result.priced.clock_body_upper, 18);
        assert_paid_partition(
            input,
            projection,
            operands.oracle_generated(),
            &admitted,
            &result,
        );
    }
    assert_eq!(operands.generated_reads(), 1);
    assert!(
        !operands
            .catalogue_reads()
            .iter()
            .any(|request| aliases.contains(request))
    );
    let view = projection
        .caller
        .parts()
        .wrappers
        .layout(source::WrapperPort::NameView);
    assert_eq!(
        operands
            .caller_reads()
            .iter()
            .filter(|request| **request == view)
            .count(),
        1
    );
    let whole_data = tests::LiteralData::new(0)
        .with_caps(&formula.plans.caps, caps)
        .with_generated(&projection.generated.layouts)
        .reject_catalogue_inputs(&aliases);
    let clock = [Some(2); 14];
    let entropy = [Some(5); 14];
    let services = attempts::ServiceFacts {
        sources: &formula.plans.services,
        clock: &clock,
        entropy: &entropy,
    };
    let whole = formula
        .evaluate(input, &whole_data, &admitted, &services)
        .unwrap();
    assert_eq!(whole.local, result);
    assert_eq!(
        whole.with_services,
        result.priced.including_services(&services).unwrap()
    );
    assert_eq!(whole_data.generated_reads(), 1);
}

#[cfg(test)]
fn assert_selector_occurrences(projection: &SourceWork<'_>) {
    let parts = projection.caller.parts();
    let views = parts
        .delegates
        .iter()
        .filter(|row| row.owner == source::DelegatedOwner::NameView)
        .map(|row| &row.source)
        .collect::<Vec<_>>();
    assert_eq!(views.len(), 3);
    assert_eq!(
        views.iter().map(|call| call.ordinal).collect::<Vec<_>>(),
        [1, 3, 12]
    );
    assert!(
        views
            .iter()
            .all(|call| call.expression == views[0].expression)
    );
    let receipt = projection.caller_catalogue_receipt().unwrap();
    let bindings = projection.scope_bindings(&receipt).unwrap();
    assert_eq!(
        bindings
            .catalogue_inputs
            .iter()
            .map(|(view, consumer)| (view.ordinal, consumer.ordinal))
            .collect::<Vec<_>>(),
        [(1, 0), (3, 2)]
    );
    for (view, consumer) in bindings.catalogue_inputs {
        assert_eq!(view.function, consumer.function);
        assert_eq!(consumer.arguments.first(), Some(&view.expression));
        assert_eq!(parts.admission.calls.get(view.ordinal), Some(&view));
        assert_eq!(parts.admission.calls.get(consumer.ordinal), Some(&consumer));
    }
}

#[cfg(test)]
fn assert_paid_partition(
    input: Inputs<'_>,
    projection: &SourceWork<'_>,
    layouts: &GeneratedWorkLayouts,
    admitted: &[(DeclarationKey, u64)],
    result: &ConditionalPartition,
) {
    assert_eq!(result.priced.paid_debit, 3072);
    let generated = projection.generated.evaluate(layouts).unwrap();
    let declaration = &admitted[0].0;
    let expected_admitted = generated.declarations[declaration]
        .components()
        .map(|value| value.unwrap().checked_mul(2).unwrap());
    assert_eq!(result.priced.work.admitted_work, expected_admitted);
    let ratios = projection
        .shape
        .evaluate(
            &projection.generated,
            layouts,
            input.coordinator.as_ref().unwrap(),
        )
        .unwrap()
        .component_maxima;
    for unit in 0..14 {
        let prefix = result.preflight_per_attempt[unit]
            .checked_add(result.dispatcher_per_attempt[unit])
            .unwrap()
            .checked_mul(6)
            .unwrap();
        let expected_p = [
            result.caller_and_retirement[unit],
            result.catalogue_per_scope[unit],
            result.native_catalogue_attempts[unit],
            prefix,
        ]
        .into_iter()
        .try_fold(0_u64, u64::checked_add)
        .unwrap();
        assert_eq!(result.priced.work.preflight_work[unit], expected_p);
        assert_eq!(
            result.priced.work.local_work[unit],
            expected_p.checked_add(expected_admitted[unit]).unwrap()
        );
        assert_eq!(
            result.priced.work.token_comparison[unit],
            expected_p
                .checked_add(3072_u64.checked_mul(ratios[unit]).unwrap())
                .unwrap()
        );
        assert_eq!(
            result.priced.auction_upper[unit],
            expected_p
                .checked_add(4096_u64.checked_mul(ratios[unit]).unwrap())
                .unwrap()
        );
    }
}

#[cfg(test)]
fn assert_alias_assignment(projection: &SourceWork<'_>, formula: &OwnedFormula) {
    let catalogue = projection.caller.catalogue();
    let scope = projection.caller_catalogue_receipt().unwrap();
    let aliases = catalogue
        .layouts()
        .iter()
        .filter(|request| scope.covers_input(request))
        .cloned()
        .collect::<Vec<_>>();
    assert_eq!(aliases.len(), formula.scopes.catalogue_inputs.len());
    assert!(!aliases.is_empty());
    // Equal cloned keys do not acquire the original owner's pointer receipt.
    assert!(aliases.iter().all(|request| !scope.covers_input(request)));
    let data = tests::LiteralData::new(2)
        .with_generated(&projection.generated.layouts)
        .reject_catalogue_inputs(&aliases);
    let assigned = formula
        .plans
        .assign(&data, data.generated(), catalogue, &scope)
        .unwrap();
    let view = projection
        .caller
        .parts()
        .wrappers
        .layout(source::WrapperPort::NameView);
    let width = assigned.caller(&view).unwrap();
    assert_eq!(width, 7);
    for alias in &aliases {
        assert_eq!(assigned.catalogue.get(alias), Some(&width));
        assert!(!data.catalogue_reads().contains(alias));
        assert_eq!(data.catalogue_layout(alias), None);
    }
    assert_eq!(
        data.caller_reads()
            .iter()
            .filter(|request| **request == view)
            .count(),
        1
    );
    assert_eq!(data.generated_reads(), 1);
}

#[cfg(test)]
fn assert_coordinator_residual_controls(input: Inputs<'_>) {
    let projection = project(input).unwrap();
    let residuals = &projection.preflight.source().projection.unresolved_calls;
    assert_eq!(residuals.len(), 25);
    assert_eq!(
        projection.check_coordinator_residual_consumers(residuals),
        Ok([12, 1, 3, 9])
    );
    for index in 0..residuals.len() {
        let mut missing = residuals.clone();
        missing.remove(index);
        assert_eq!(
            projection.check_coordinator_residual_consumers(&missing),
            Err(Refusal::Source)
        );
        let mut duplicated = residuals.clone();
        duplicated.push(residuals[index].clone());
        assert_eq!(
            projection.check_coordinator_residual_consumers(&duplicated),
            Err(Refusal::Source)
        );
        assert_eq!(
            projection.classify_coordinator_residuals(&duplicated, &|call| projection
                .core_residual_delegate(call)),
            Err(Refusal::Source),
            "duplicate reaches the bucket's occurrence guard, not the input-list guard"
        );
        let mut foreign = residuals.clone();
        foreign[index].function.push_str("::fake_unmatched_root");
        assert_eq!(
            projection.check_coordinator_residual_consumers(&foreign),
            Err(Refusal::Source)
        );
        assert_eq!(
            projection.classify_coordinator_residuals(&foreign, &|call| projection
                .core_residual_delegate(call)),
            Err(Refusal::Source)
        );
        let mut ordinal = residuals.clone();
        ordinal[index].ordinal = usize::MAX;
        assert_eq!(
            projection.classify_coordinator_residuals(&ordinal, &|call| projection
                .core_residual_delegate(call)),
            Err(Refusal::Source)
        );
    }
    let delegates = residuals
        .iter()
        .filter(|call| projection.core_residual_delegate(call).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(delegates.len(), 9);
    for missing in delegates {
        assert_eq!(
            projection.classify_coordinator_residuals(residuals, &|call| if call == missing {
                Ok(false)
            } else {
                projection.core_residual_delegate(call)
            }),
            Err(Refusal::Source),
            "missing actual delegate {missing:?}"
        );
    }
    let native = &input.facts.calls.coordinator["Native::validate_native_parameters"];
    let guest = residual_guest_exclusion(&projection.attempts.native, native).unwrap();
    let active = native
        .iter()
        .find(|call| call.ordinal != guest.ordinal && call.expression == guest.expression)
        .unwrap();
    assert_ne!(active, &guest);
    assert!(residual_own_constructor(
        active,
        &projection
            .preflight
            .source()
            .native_closures
            .as_ref()
            .unwrap()
            .own
            .plan
    ));
    assert!(!residual_own_constructor(
        &guest,
        &projection
            .preflight
            .source()
            .native_closures
            .as_ref()
            .unwrap()
            .own
            .plan
    ));
    assert_missing_clock_consumers(input, residuals);
    assert_eq!(
        projection.check_coordinator_residual_consumers(residuals),
        Ok([12, 1, 3, 9])
    );
}

#[cfg(test)]
fn assert_missing_clock_consumers(input: Inputs<'_>, residuals: &[OriginalCall]) {
    let baseline = project(input).unwrap();
    for index in 0..baseline.attempts.clock_sites.len() {
        let mut missing = attempts::for_facts(
            Some(input.facts),
            input.coordinator,
            &input.plans.caller,
            &input.plans.generated,
        )
        .unwrap();
        missing.clock_sites.remove(index);
        let candidate = SourceWork {
            attempts: &missing,
            ..project(input).unwrap()
        };
        assert_eq!(
            candidate.check_coordinator_residual_consumers(residuals),
            Err(Refusal::Source)
        );
        assert_eq!(candidate.compile().map(|_| ()), Err(Refusal::Source));
        let mut duplicated = attempts::for_facts(
            Some(input.facts),
            input.coordinator,
            &input.plans.caller,
            &input.plans.generated,
        )
        .unwrap();
        duplicated
            .clock_sites
            .push(duplicated.clock_sites[index].clone());
        let duplicate = SourceWork {
            attempts: &duplicated,
            ..project(input).unwrap()
        };
        assert_eq!(
            duplicate.check_coordinator_residual_consumers(residuals),
            Err(Refusal::Source)
        );
        assert_eq!(duplicate.compile().map(|_| ()), Err(Refusal::Source));
        let mut substituted = attempts::for_facts(
            Some(input.facts),
            input.coordinator,
            &input.plans.caller,
            &input.plans.generated,
        )
        .unwrap();
        substituted.clock_sites[index]
            .expression
            .push_str("_fake_unmatched_call");
        let substitution = SourceWork {
            attempts: &substituted,
            ..project(input).unwrap()
        };
        assert_eq!(
            substitution.check_coordinator_residual_consumers(residuals),
            Err(Refusal::Source)
        );
        assert_eq!(substitution.compile().map(|_| ()), Err(Refusal::Source));
    }
}

#[cfg(test)]
fn assert_coverage_controls(input: Inputs<'_>) {
    let mut parts = caller_work::for_facts(Some(input.facts), input.coordinator)
        .unwrap()
        .into_parts();
    let projection = project(input).unwrap();
    let check = |candidate: &source::CallerWorkParts| projection.checked_coverage(candidate);
    let caller = input.facts.caller.as_ref().unwrap();
    let native = projection
        .preflight
        .source()
        .native_closures
        .as_ref()
        .unwrap();
    source::assert_consumption_controls(&mut parts, caller, native);
    let original = check(&parts).unwrap();
    let last = parts.bindings.pop().unwrap();
    assert_eq!(check(&parts), Err(Refusal::Source));
    parts.bindings.push(last);
    assert_eq!(check(&parts), Ok(original.clone()));
    let before = parts.bindings.first().unwrap().clone();
    parts
        .bindings
        .first_mut()
        .unwrap()
        .event
        .lexical
        .push(usize::MAX);
    assert_eq!(check(&parts), Err(Refusal::Source));
    *parts.bindings.first_mut().unwrap() = before;
    assert_eq!(check(&parts), Ok(original.clone()));
    let json = parts
        .kernels
        .iter()
        .position(|row| matches!(row.kernel, source::Kernel::JsonFieldView { .. }))
        .unwrap();
    let method = parts.kernels.remove(json);
    assert_eq!(check(&parts), Err(Refusal::Source));
    parts.kernels.insert(json, method);
    assert_eq!(check(&parts), Ok(original.clone()));
    let opaque = parts
        .own
        .iter()
        .find(|body| !body.plan.opaque_entries.is_empty())
        .unwrap()
        .plan
        .opaque_entries
        .first()
        .unwrap()
        .clone();
    parts
        .own
        .iter_mut()
        .find(|body| !body.plan.opaque_entries.is_empty())
        .unwrap()
        .plan
        .opaque_entries
        .push(opaque.clone());
    assert_eq!(check(&parts), Err(Refusal::Source));
    assert_eq!(
        parts
            .own
            .iter_mut()
            .find(|body| !body.plan.opaque_entries.is_empty())
            .unwrap()
            .plan
            .opaque_entries
            .pop(),
        Some(opaque)
    );
    assert_eq!(check(&parts), Ok(original.clone()));
    let population = parts.delegates.first().unwrap().population.clone();
    parts.delegates.first_mut().unwrap().population = source::Count::Literal(u64::MAX);
    assert_eq!(check(&parts), Err(Refusal::Source));
    parts.delegates.first_mut().unwrap().population = population;
    assert_eq!(check(&parts), Ok(original.clone()));
    let kernels = mem::take(&mut parts.kernels);
    let delegates = mem::take(&mut parts.delegates);
    assert_eq!(check(&parts), Err(Refusal::Source));
    parts.kernels = kernels;
    parts.delegates = delegates;
    assert_eq!(check(&parts), Ok(original));
}

#[cfg(test)]
fn assert_formula_controls(input: Inputs<'_>, original: &OwnedFormula) {
    let mut binding = original.clone();
    binding.source_binding = serde_json::json!({"foreign_formula_source": true});
    assert_ne!(&binding, original);
    assert_eq!(binding.bind(input).map(|_| ()), Err(Refusal::Source));
    let mut outer = original.clone();
    outer.outer[0] = Outer::CatalogueScopes;
    assert_eq!(outer.bind(input).map(|_| ()), Err(Refusal::Source));
    let mut attempt = original.clone();
    attempt.attempt[0] = Attempt::DispatcherOne;
    assert_eq!(attempt.bind(input).map(|_| ()), Err(Refusal::Source));
    let mut missing = original.clone();
    assert!(missing.coverage.calls.pop().is_some());
    assert_eq!(missing.bind(input).map(|_| ()), Err(Refusal::Source));
    let mut event = original.clone();
    event
        .coverage
        .calls
        .first_mut()
        .unwrap()
        .binding
        .event
        .lexical
        .push(usize::MAX);
    assert_eq!(event.bind(input).map(|_| ()), Err(Refusal::Source));
    let mut count = original.clone();
    count
        .plans
        .applications
        .first_mut()
        .unwrap()
        .counts
        .push(source::Count::Literal(0));
    assert_eq!(count.bind(input).map(|_| ()), Err(Refusal::Source));
    let missing_coordinator = Err(super::Refusal::HelperWork);
    assert_eq!(
        compile(Inputs {
            coordinator: &missing_coordinator,
            ..input
        }),
        Err(Refusal::Source)
    );
}

#[cfg(test)]
mod tests {
    use super::{
        Operands, Refusal, add, catalogue, dispatcher_work, preflight_work, single_attempt, source,
        work,
    };
    use crate::schema_heap_layout::NativeField;
    use crate::schema_validation::operations::premises::{
        NodeOperands,
        generated::{GeneratedLayoutKey, GeneratedTransferOperand, GeneratedWorkLayouts},
    };
    use std::cell::{Cell, RefCell};
    use std::collections::{BTreeMap, BTreeSet};

    // Conditional toy DATA only; never a target size/alignment witness.
    pub(super) struct LiteralData {
        cap: u64,
        cap_values: Vec<(work::CapExpression, u64)>,
        generated: GeneratedWorkLayouts,
        generated_reads: Cell<usize>,
        rejected_catalogue: Vec<catalogue::Layout>,
        catalogue_reads: RefCell<Vec<catalogue::Layout>>,
        caller_reads: RefCell<Vec<source::LayoutOperand>>,
    }

    impl LiteralData {
        pub(super) fn oracle_generated(&self) -> &GeneratedWorkLayouts {
            &self.generated
        }

        pub(super) fn with_caps(
            mut self,
            keys: &[work::CapExpression; 3],
            values: [u64; 3],
        ) -> Self {
            self.cap_values = keys.iter().cloned().zip(values).collect();
            self
        }

        pub(super) fn with_generated(mut self, keys: &BTreeSet<GeneratedLayoutKey>) -> Self {
            for key in keys {
                if *key == GeneratedLayoutKey::MetaCache {
                    continue;
                }
                self.generated.transfers.insert(
                    key.clone(),
                    GeneratedTransferOperand {
                        inline_bytes: Some(7),
                        handoffs_upper: 4,
                    },
                );
            }
            self
        }

        pub(super) fn reject_catalogue_inputs(mut self, aliases: &[catalogue::Layout]) -> Self {
            self.rejected_catalogue = aliases.to_vec();
            self
        }

        pub(super) fn catalogue_reads(&self) -> Vec<catalogue::Layout> {
            self.catalogue_reads.borrow().clone()
        }

        pub(super) fn caller_reads(&self) -> Vec<source::LayoutOperand> {
            self.caller_reads.borrow().clone()
        }

        pub(super) fn generated_reads(&self) -> usize {
            self.generated_reads.get()
        }

        pub(super) fn new(cap: u64) -> Self {
            Self {
                cap,
                cap_values: Vec::new(),
                generated: GeneratedWorkLayouts {
                    cache_inline_bytes: Some(8),
                    transfers: BTreeMap::new(),
                },
                generated_reads: Cell::new(0),
                rejected_catalogue: Vec::new(),
                catalogue_reads: RefCell::new(Vec::new()),
                caller_reads: RefCell::new(Vec::new()),
            }
        }
    }

    impl Operands for LiteralData {
        fn cap(&self, expression: &work::CapExpression) -> Option<u64> {
            Some(
                self.cap_values
                    .iter()
                    .find_map(|(key, value)| (key == expression).then_some(*value))
                    .unwrap_or(self.cap),
            )
        }
        fn root_key_bytes(&self, _source: &work::CallerKeyBytes) -> Option<u64> {
            Some(17)
        }
        fn allowance(
            &self,
            _setup: &work::BudgetSetupSource,
            _constructor: &super::OriginalCall,
        ) -> Option<u64> {
            Some(4096)
        }
        fn generated(&self) -> &GeneratedWorkLayouts {
            self.generated_reads
                .set(self.generated_reads.get().checked_add(1).unwrap());
            &self.generated
        }
        fn node(&self) -> NodeOperands {
            let field = NativeField {
                bytes: 2,
                alignment: 2,
            };
            NodeOperands {
                parent: Some(field),
                u16_field: Some(field),
                key: Some(field),
                value: Some(field),
                edge: Some(field),
            }
        }
        fn caller_layout(&self, request: &source::LayoutOperand) -> Option<u64> {
            self.caller_reads.borrow_mut().push(request.clone());
            Some(7)
        }
        fn preflight_layout(&self, _request: &preflight_work::LayoutRequest) -> Option<u64> {
            Some(7)
        }
        fn dispatcher_layout(&self, _request: &dispatcher_work::LayoutRequest) -> Option<u64> {
            Some(7)
        }
        fn catalogue_layout(&self, request: &catalogue::Layout) -> Option<u64> {
            self.catalogue_reads.borrow_mut().push(request.clone());
            if self.rejected_catalogue.contains(request) {
                None
            } else {
                Some(7)
            }
        }
    }

    #[test]
    fn all_fourteen_composition_units_refuse_overflow_independently() {
        assert_eq!(add([2; 14], [3; 14]), Ok([5; 14]));
        for component in 0..14 {
            let mut left = [0; 14];
            let mut right = [0; 14];
            left[component] = u64::MAX;
            right[component] = 1;
            assert_eq!(add(left, right), Err(Refusal::Overflow));
        }
    }

    #[test]
    fn generated_fixture_keeps_cache_storage_separate_from_transfers() {
        let keys = BTreeSet::from([
            GeneratedLayoutKey::MetaCache,
            GeneratedLayoutKey::Input,
            GeneratedLayoutKey::UuidSlice,
        ]);
        let data = LiteralData::new(2).with_generated(&keys);
        assert_eq!(data.generated.cache_inline_bytes, Some(8));
        assert_eq!(
            data.generated.transfers.keys().cloned().collect::<Vec<_>>(),
            [GeneratedLayoutKey::Input, GeneratedLayoutKey::UuidSlice]
        );
        let empty =
            LiteralData::new(0).with_generated(&BTreeSet::from([GeneratedLayoutKey::MetaCache]));
        assert_eq!(empty.generated.cache_inline_bytes, Some(8));
        assert!(empty.generated.transfers.is_empty());
    }

    #[test]
    fn prefix_must_be_one_attempt_before_outer_population_scaling() {
        assert_eq!(single_attempt(1), Ok(()));
        assert_eq!(single_attempt(0), Err(Refusal::SingleAttempt));
        assert_eq!(single_attempt(2), Err(Refusal::SingleAttempt));
    }
}
