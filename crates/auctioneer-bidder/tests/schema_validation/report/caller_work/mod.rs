//! Retained caller own-work and cleanup source data, not a completion gate.
//! Pricing consumes a mandatory, source-checked wrapper scope. The original
//! declaration/body/operand drift controls own applicability, not a None fixture.
//! The existing outer source window owns the closing identity check.

use super::{
    CatalogueStorageSource, CoordinatorSourceWork, StorageWorkFacts, operations, type_support, work,
};

pub(super) mod catalogue;
pub(super) mod pricing;
pub(super) mod retirement;
pub(super) mod source;

#[derive(Debug, Eq, PartialEq)]
pub(super) struct Projection {
    // The single checked, owned CommonUpper lives at parts.retirement.
    parts: source::CallerWorkParts,
    catalogue: catalogue::CatalogueSourceWork,
}

impl Projection {
    pub(super) fn catalogue(&self) -> &catalogue::CatalogueSourceWork {
        &self.catalogue
    }

    pub(super) fn parts(&self) -> &source::CallerWorkParts {
        &self.parts
    }

    pub(super) fn into_parts(self) -> source::CallerWorkParts {
        self.parts
    }
}

#[derive(Debug, Eq, PartialEq)]
pub(super) enum Refusal {
    Facts,
    Caller,
    Type,
    Native,
    Source(source::Refusal),
    Cleanup(retirement::Refusal),
    Catalogue(catalogue::Refusal),
    CatalogueSource(super::Refusal),
}

#[derive(Clone, Copy)]
struct Inputs<'a> {
    catalogue: &'a CatalogueStorageSource,
    coordinator: &'a CoordinatorSourceWork,
    numeric: &'a operations::premises::CurrentPremiseObservation,
    caller: &'a work::CallerInspection,
    types: &'a type_support::Inspection,
    sources: &'a work::CoordinatorSources,
    calls: &'a work::SourceCallCensus,
    native: &'a work::closure_env::NativeClosureWork,
}

pub(super) fn for_facts(
    facts: Option<StorageWorkFacts<'_>>,
    coordinator: &Result<CoordinatorSourceWork, super::Refusal>,
) -> Result<Projection, Refusal> {
    let original = facts.ok_or(Refusal::Facts)?;
    let retained = coordinator.as_ref().map_err(|_error| Refusal::Native)?;
    derive(&Inputs {
        catalogue: original
            .catalogue_storage
            .as_ref()
            .map_err(|error| Refusal::CatalogueSource(*error))?,
        coordinator: retained,
        numeric: original.numeric,
        caller: original.caller.as_ref().map_err(|_error| Refusal::Caller)?,
        types: original.own_types,
        sources: original.coordinator_source,
        calls: original.calls,
        native: retained
            .source
            .native_closures
            .as_ref()
            .ok_or(Refusal::Native)?,
    })
}

fn derive(input: &Inputs<'_>) -> Result<Projection, Refusal> {
    let paired = input.types.retirement().map_err(|_error| Refusal::Type)?;
    let parts = source::inspect(
        input.numeric,
        input.caller,
        &paired,
        input.sources,
        input.calls,
        input.native,
    )
    .map_err(Refusal::Source)?;
    // inspect joins derive/common_upper to the exact caller kernels, so this
    // retains one owned cleanup expression rather than recomputing a sibling.
    parts.retirement.check().map_err(Refusal::Cleanup)?;
    let catalogue = catalogue::derive(
        input.catalogue,
        input.sources,
        input.calls,
        input.coordinator,
        &parts,
    )
    .map_err(Refusal::Catalogue)?;
    Ok(Projection { parts, catalogue })
}

#[cfg(test)]
pub(super) fn assert_inspection(inspection: &super::ReportInspection) {
    let retained = inspection
        .derivations
        .work_plans
        .caller
        .as_ref()
        .unwrap_or_else(|error| panic!("actual caller own-work source: {error:?}"));
    let coordinator = inspection
        .derivations
        .coordinator_source_work
        .as_ref()
        .unwrap();
    let input = Inputs {
        catalogue: inspection.catalogue_storage.as_ref().unwrap(),
        coordinator,
        numeric: &inspection.numeric,
        caller: inspection.caller.as_ref().unwrap(),
        types: &inspection.own_types,
        sources: &inspection.coordinator_source,
        calls: &inspection.calls,
        native: coordinator.source.native_closures.as_ref().unwrap(),
    };
    assert_eq!(derive(&input).as_ref(), Ok(retained));
    let paired = input.types.retirement().unwrap();
    let parts = retained.parts();
    source::assert_current_retirement(parts, input.numeric, input.caller, &paired);
    pricing::assert_numeric_controls(parts, input.numeric);
    pricing::assert_actual_source(parts, input.numeric);
    assert_eq!(parts.retirement.check(), Ok(()));
    catalogue::assert_current(retained.catalogue(), input.numeric);
    catalogue::assert_native_lookup(retained.catalogue(), input.numeric, input.calls);
    assert_eq!(
        for_facts(None, &inspection.derivations.coordinator_source_work),
        Err(Refusal::Facts),
    );
    assert_native_identity_refusal(&input);
}

#[cfg(test)]
fn assert_native_identity_refusal(input: &Inputs<'_>) {
    let mut rebuilt = work::native_budget_work(input.sources, input.calls, 1)
        .and_then(|source| source.with_input_counter(input.sources, input.calls, input.numeric, 1))
        .unwrap();
    let changed = rebuilt.native_closures.as_mut().unwrap();
    assert_eq!(changed.expiry_call, input.native.expiry_call);
    changed.expiry_call.function.push_str("::wrong_owner");
    assert_ne!(changed.expiry_call, input.native.expiry_call);
    let changed_input = Inputs {
        native: changed,
        ..*input
    };
    assert_eq!(
        derive(&changed_input),
        Err(Refusal::Source(source::Refusal::NativeEnvironment)),
    );
}
