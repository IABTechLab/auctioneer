//! Actual source-owned P/V composition, conditional on named cap/layout DATA.
//! No input accepts a cost vector. Missing source owners remain explicit terms;
//! this partial partition cannot establish `WorkComplete`.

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
    source_syntax::OriginalCall,
};
use std::collections::BTreeMap;
use std::ptr;

#[derive(Debug, Eq, PartialEq)]
pub(super) enum Refusal {
    Source,
    SingleAttempt,
    Population,
    UnapprovedCatalogueInputJoin {
        caller_views: Vec<OriginalCall>,
        native_inputs: Vec<catalogue::Layout>,
    },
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

// Only a reviewed source-owned covered-by join may construct this receipt.
// Its fields bind both immutable owners; a supplied pair of totals is not a
// disjointness witness. No constructor succeeds while coalescing is pending.
struct DisjointReceipt<'a> {
    caller: &'a source::CallerWorkParts,
    catalogue: &'a catalogue::CatalogueSourceWork,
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

#[derive(Debug, Eq, PartialEq)]
pub(super) struct ConditionalPartition {
    // Still conditional on target operands and the pending covered-by receipt.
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
    .map_err(|_error| Refusal::Source)?;
    symbolic::common_domain(generated_source, &generated).map_err(|_error| Refusal::Source)?;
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
    let shape = retained.shape.as_ref().map_err(|_error| Refusal::Source)?;
    let dispatcher = retained
        .dispatcher
        .as_ref()
        .map_err(|_error| Refusal::Source)?;
    dispatcher
        .check_structure(generated_source)
        .map_err(Refusal::Dispatcher)?;
    check_owned_plans(input, preflight, caller)?;
    attempts
        .check(&attempts::Inputs {
            facts,
            coordinator: input.coordinator,
            caller: caller.parts(),
            generated: &generated,
        })
        .map_err(Refusal::Attempts)?;
    let fresh_shape = correspondence::derive(
        &generated,
        attempts.policy,
        attempts.gate.clone(),
        coordinator,
    )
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

impl SourceWork<'_> {
    // These gaps are source applicability refusals, not tunable work numbers.
    // Both remain visible even though pricing's first failing kernel returns
    // only the first refusal.
    fn applicability_refusals(&self) -> Vec<pricing::Refusal> {
        self.caller
            .parts()
            .kernels
            .iter()
            .filter_map(|application| match &application.kernel {
                source::Kernel::CloneKey { .. } => Some(pricing::Refusal::UnretainedCloneBody),
                source::Kernel::BorrowedView { .. } => Some(pricing::Refusal::UnapprovedBoxBorrow),
                source::Kernel::FixedTransfers { .. }
                | source::Kernel::Primitive { .. }
                | source::Kernel::OptionResult { .. }
                | source::Kernel::VacantEntry { .. }
                | source::Kernel::Message { .. }
                | source::Kernel::Push { .. }
                | source::Kernel::Retain { .. }
                | source::Kernel::TemporaryErrorDrop { .. }
                | source::Kernel::ErrorOwnTransfers { .. }
                | source::Kernel::JsonFieldView { .. }
                | source::Kernel::Environment { .. } => None,
            })
            .collect()
    }

    pub(super) fn evaluate(
        &self,
        operands: &impl Operands,
        admitted: &[(DeclarationKey, u64)],
    ) -> Result<ConditionalPartition, Refusal> {
        let generated_layouts = operands.generated();
        let caps = self.bind_caps(operands)?;
        let counts = self
            .attempts
            .counts(&|expression| caps.value(expression))
            .map_err(Refusal::Attempts)?;
        let caller = self.price_caller(operands, &caps, counts)?;
        let catalogue = helper_units(
            &self
                .caller
                .catalogue()
                .upper(self.input.facts.numeric, counts.scopes, &|request| {
                    operands.catalogue_layout(request)
                })
                .map_err(Refusal::Catalogue)?,
        )?;
        let receipt = self.caller_catalogue_receipt()?;
        let joined_outer = self.join_disjoint_outer(&receipt, caller, catalogue)?;
        // This kernel is already weighted by A. Add it to the cap-level P
        // term once; do not also put it in native_pref or generated V.
        let native_catalogue = helper_units(
            &self
                .native_catalogue_lookup
                .upper(self.input.facts.numeric, counts.attempts, &|request| {
                    operands.catalogue_layout(request)
                })
                .map_err(Refusal::Catalogue)?,
        )?;
        let outer = add(joined_outer, native_catalogue)?;
        let preflight = self.price_preflight(operands)?;
        let dispatcher = self
            .dispatcher
            .evaluate(
                self.input.facts.numeric,
                self.generated.source,
                &|request| match &request.generated {
                    Some(key) => generated_layouts.transfers.get(key)?.inline_bytes,
                    None => operands.dispatcher_layout(request),
                },
            )
            .map_err(Refusal::Dispatcher)?;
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

    fn caller_catalogue_receipt(&self) -> Result<DisjointReceipt<'_>, Refusal> {
        let caller_views = self
            .caller
            .parts()
            .delegates
            .iter()
            .filter(|row| row.owner == source::DelegatedOwner::NameView)
            .map(|row| row.source.clone())
            .collect::<Vec<_>>();
        let native_inputs = self
            .caller
            .catalogue()
            .layouts()
            .iter()
            .filter(|layout| {
                layout.port == "input"
                    && matches!(
                        layout.function.as_str(),
                        "Native::native_schema_required" | "Native::native_schema_available"
                    )
            })
            .cloned()
            .collect::<Vec<_>>();
        if caller_views.is_empty() || native_inputs.is_empty() {
            return Err(Refusal::Source);
        }
        // Audit identified a shared accessor-result/immediate-argument move.
        // Do not decide which T owner covers it without the reviewed join.
        Err(Refusal::UnapprovedCatalogueInputJoin {
            caller_views,
            native_inputs,
        })
    }

    fn join_disjoint_outer(
        &self,
        receipt: &DisjointReceipt<'_>,
        caller: [u64; 14],
        catalogue: [u64; 14],
    ) -> Result<[u64; 14], Refusal> {
        if !ptr::eq(receipt.caller, self.caller.parts())
            || !ptr::eq(receipt.catalogue, self.caller.catalogue())
        {
            return Err(Refusal::Source);
        }
        add(caller, catalogue)
    }

    fn price_caller(
        &self,
        operands: &impl Operands,
        resolved: &ResolvedCaps<'_>,
        counts: attempts::Counts,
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
        };
        // This kernel validates named layouts before zero populations and
        // retains both currently unapproved wrapper refusals.
        let priced = pricing::evaluate(
            self.caller.parts(),
            self.input.facts.numeric,
            caps,
            &|request| operands.caller_layout(request),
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

    fn price_preflight(&self, operands: &impl Operands) -> Result<[u64; 14], Refusal> {
        let layouts = self
            .preflight
            .layouts()
            .iter()
            .map(|(key, request)| {
                let bytes = operands.preflight_layout(request).ok_or(Refusal::Layout)?;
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
        projection.applicability_refusals(),
        vec![
            pricing::Refusal::UnretainedCloneBody,
            pricing::Refusal::UnapprovedBoxBorrow
        ],
    );
    assert_eq!(
        projection.native_catalogue_lookup.entry(),
        &native_catalogue_lookup(&inspection.calls).unwrap(),
    );
    assert!(matches!(
        projection.caller_catalogue_receipt(),
        Err(Refusal::UnapprovedCatalogueInputJoin { .. }),
    ));
    for cap in [0, 2] {
        let operands = tests::LiteralData::new(cap);
        assert_eq!(
            projection.evaluate(&operands, &[]),
            Err(Refusal::Caller(pricing::Refusal::UnretainedCloneBody)),
        );
        assert_eq!(operands.generated_reads(), 1);
    }
    // No global derivation-status assertion is changed here.
}

#[cfg(test)]
mod tests {
    use super::{
        Operands, Refusal, add, catalogue, dispatcher_work, preflight_work, single_attempt, source,
        work,
    };
    use crate::schema_heap_layout::NativeField;
    use crate::schema_validation::operations::premises::{
        NodeOperands, generated::GeneratedWorkLayouts,
    };
    use std::cell::Cell;
    use std::collections::BTreeMap;

    // Conditional toy DATA only; never a target size/alignment witness.
    pub(super) struct LiteralData {
        cap: u64,
        generated: GeneratedWorkLayouts,
        generated_reads: Cell<usize>,
    }

    impl LiteralData {
        pub(super) fn generated_reads(&self) -> usize {
            self.generated_reads.get()
        }

        pub(super) fn new(cap: u64) -> Self {
            Self {
                cap,
                generated: GeneratedWorkLayouts {
                    cache_inline_bytes: Some(8),
                    transfers: BTreeMap::new(),
                },
                generated_reads: Cell::new(0),
            }
        }
    }

    impl Operands for LiteralData {
        fn cap(&self, _expression: &work::CapExpression) -> Option<u64> {
            Some(self.cap)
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
        fn caller_layout(&self, _request: &source::LayoutOperand) -> Option<u64> {
            Some(7)
        }
        fn preflight_layout(&self, _request: &preflight_work::LayoutRequest) -> Option<u64> {
            Some(7)
        }
        fn dispatcher_layout(&self, _request: &dispatcher_work::LayoutRequest) -> Option<u64> {
            Some(7)
        }
        fn catalogue_layout(&self, _request: &catalogue::Layout) -> Option<u64> {
            Some(7)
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
    fn prefix_must_be_one_attempt_before_outer_population_scaling() {
        assert_eq!(single_attempt(1), Ok(()));
        assert_eq!(single_attempt(0), Err(Refusal::SingleAttempt));
        assert_eq!(single_attempt(2), Err(Refusal::SingleAttempt));
    }
}
