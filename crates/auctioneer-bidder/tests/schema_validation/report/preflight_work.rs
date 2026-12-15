//! Native/Budget/Input/Counter and S1/S2 expression, not a completion gate.
//! Generated validation, caller/reporting/retirement and external service bodies
//! retain their existing owners. Named `I_t` requests are not target layouts.

use super::{CoordinatorSourceWork, operations, work};
use operations::premises::{CurrentPremiseObservation, ScalarPrefixWork, Transfer};
use operations::source_syntax::OriginalCall;
use std::collections::BTreeMap;
use std::slice;

#[derive(Clone, Copy)]
pub(super) struct Inputs<'a> {
    pub coordinator: &'a CoordinatorSourceWork,
    pub scalar: &'a ScalarPrefixWork,
    pub sources: &'a work::CoordinatorSources,
    pub calls: &'a work::SourceCallCensus,
    pub numeric: &'a CurrentPremiseObservation,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum LayoutKey {
    Native {
        function: String,
        ordinal: usize,
        port: work::TransferPort,
    },
    Preflight {
        function: String,
        ordinal: usize,
        port: &'static str,
    },
    Extra {
        function: String,
        ordinal: usize,
        argument: usize,
        role: &'static str,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct LayoutRequest {
    source: OriginalCall,
    rust_type: &'static str,
    inline_operand: String,
    population_upper: u64,
}

impl LayoutRequest {
    pub(super) fn source(&self) -> &OriginalCall {
        &self.source
    }
    pub(super) fn rust_type(&self) -> &'static str {
        self.rust_type
    }
    pub(super) fn inline_operand(&self) -> &str {
        &self.inline_operand
    }
    pub(super) const fn population_upper(&self) -> u64 {
        self.population_upper
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum TransferUnit {
    CopiedBytes,
    ConstructionVisits,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum Component {
    Fixed(u64),
    // The selected unit of the existing representation_transfers kernel,
    // multiplied by each request's actual source population, exactly once.
    WithTransfers {
        fixed: u64,
        unit: TransferUnit,
        requests: Vec<LayoutKey>,
    },
}

#[derive(Debug, Eq, PartialEq)]
pub(super) struct Projection {
    source: work::CoordinatorWork,
    scalar: ScalarPrefixWork,
    helpers_and_own: operations::WorkLedger,
    fixed: [u64; 14],
    layouts: BTreeMap<LayoutKey, LayoutRequest>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Refusal {
    Source,
    Scalar,
    Ledger,
    Coverage,
    Layout,
    Overflow,
}

pub(super) fn for_facts(
    facts: Option<super::StorageWorkFacts<'_>>,
    coordinator: &Result<CoordinatorSourceWork, super::Refusal>,
    scalar: &Result<ScalarPrefixWork, super::Refusal>,
) -> Result<Projection, Refusal> {
    let source = facts.ok_or(Refusal::Source)?;
    derive(&Inputs {
        coordinator: coordinator.as_ref().map_err(|_error| Refusal::Source)?,
        scalar: scalar.as_ref().map_err(|_error| Refusal::Scalar)?,
        sources: source.coordinator_source,
        calls: source.calls,
        numeric: source.numeric,
    })
}

#[cfg(test)]
pub(super) fn assert_inspection(inspection: &super::ReportInspection) {
    let input = Inputs {
        coordinator: inspection
            .derivations
            .coordinator_source_work
            .as_ref()
            .unwrap(),
        scalar: inspection.derivations.scalar_prefix_work.as_ref().unwrap(),
        sources: &inspection.coordinator_source,
        calls: &inspection.calls,
        numeric: &inspection.numeric,
    };
    assert_controls(&input);
    assert_eq!(
        derive(&input).as_ref(),
        inspection.derivations.work_plans.preflight.as_ref()
    );
}

pub(super) fn derive(input: &Inputs<'_>) -> Result<Projection, Refusal> {
    let scalar = input
        .numeric
        .scalar_prefix_work(input.scalar.attempts)
        .map_err(|_error| Refusal::Scalar)?;
    if &scalar != input.scalar {
        return Err(Refusal::Scalar);
    }
    let source = work::native_budget_work(input.sources, input.calls, scalar.attempts)
        .and_then(|partial| {
            partial.with_input_counter(input.sources, input.calls, input.numeric, scalar.attempts)
        })
        .map_err(|_error| Refusal::Source)?;
    // Projection alone does not consume deferred roots. The owned formula's
    // mandatory residual-consumer join closes them against actual owners.
    if source != input.coordinator.source
        || source.preflight.as_ref().map(|preflight| &preflight.scalar) != Some(&scalar)
    {
        return Err(Refusal::Source);
    }
    let helpers_and_own = source
        .helper_base_effects(input.numeric)
        .map_err(|_error| Refusal::Ledger)?;
    if helpers_and_own != input.coordinator.preflight_helpers_and_own {
        return Err(Refusal::Ledger);
    }
    let fixed = fixed_units(helpers_and_own.components(), scalar.total.components())?;
    let mut layouts = BTreeMap::new();
    native_layouts(&source, input.calls, &mut layouts)?;
    preflight_layouts(&source, input.calls, &mut layouts)?;
    extra_layouts(&source, input.calls, &mut layouts)?;
    if layouts.is_empty() {
        return Err(Refusal::Coverage);
    }
    Ok(Projection {
        source,
        scalar,
        helpers_and_own,
        fixed,
        layouts,
    })
}

// This finite shape is valid only after the exact source rejoin above. The
// matched scope has no property/equality/uniqueness/relocation/search owner;
// their zero is source absence here, not None.unwrap_or(0) or a global claim.
fn fixed_units(helper: [Option<u64>; 14], scalar: [Option<u64>; 14]) -> Result<[u64; 14], Refusal> {
    let [
        Some(source),
        Some(control),
        Some(iterator),
        Some(map),
        None,
        Some(tests),
        Some(scanned),
        Some(copied),
        None,
        None,
        Some(constructed),
        None,
        Some(cleaned),
        None,
    ] = helper
    else {
        return Err(Refusal::Ledger);
    };
    let [
        Some(scalar_source),
        None,
        None,
        None,
        None,
        None,
        Some(scalar_scanned),
        Some(scalar_copied),
        None,
        None,
        None,
        None,
        None,
        None,
    ] = scalar
    else {
        return Err(Refusal::Ledger);
    };
    Ok([
        source.checked_add(scalar_source).ok_or(Refusal::Overflow)?,
        control,
        iterator,
        map,
        0,
        tests,
        scanned
            .checked_add(scalar_scanned)
            .ok_or(Refusal::Overflow)?,
        copied.checked_add(scalar_copied).ok_or(Refusal::Overflow)?,
        0,
        0,
        constructed,
        0,
        cleaned,
        0,
    ])
}

fn request(
    calls: &work::SourceCallCensus,
    function: &str,
    ordinal: usize,
    rust_type: &'static str,
    inline_operand: &str,
    population_upper: u64,
) -> Result<LayoutRequest, Refusal> {
    let mut matches = calls
        .coordinator
        .get(function)
        .ok_or(Refusal::Coverage)?
        .iter()
        .filter(|call| call.function == function && call.ordinal == ordinal);
    let source = matches.next().ok_or(Refusal::Coverage)?;
    if matches.next().is_some() || rust_type.is_empty() || inline_operand.is_empty() {
        return Err(Refusal::Coverage);
    }
    Ok(LayoutRequest {
        source: source.clone(),
        rust_type,
        inline_operand: inline_operand.to_owned(),
        population_upper,
    })
}

fn insert(
    layouts: &mut BTreeMap<LayoutKey, LayoutRequest>,
    key: LayoutKey,
    value: LayoutRequest,
    scope: work::TransferScope,
) -> Result<(), Refusal> {
    match scope {
        work::TransferScope::ApprovedFixedProtocol => {}
        work::TransferScope::CallbackEnvironmentUnresolved => return Err(Refusal::Coverage),
    }
    if layouts.insert(key, value).is_some() {
        return Err(Refusal::Coverage);
    }
    Ok(())
}

fn native_layouts(
    source: &work::CoordinatorWork,
    calls: &work::SourceCallCensus,
    layouts: &mut BTreeMap<LayoutKey, LayoutRequest>,
) -> Result<(), Refusal> {
    let native = source.native_closures.as_ref().ok_or(Refusal::Source)?;
    // These are the refined transfers, not the original unresolved environment
    // rows in source.transfers. Shared helper roles own one representation.
    for transfer in &native.transfers {
        let populations = source
            .effects
            .iter()
            .filter(|effect| transfer.covered_by.contains(&effect.owner))
            .map(|effect| effect.population_upper)
            .collect::<Vec<_>>();
        if populations.len() != transfer.covered_by.len() {
            return Err(Refusal::Coverage);
        }
        let upper = populations.into_iter().max().ok_or(Refusal::Coverage)?;
        let value = request(
            calls,
            &transfer.function,
            transfer.ordinal,
            transfer.representation.rust_type,
            &transfer.representation.inline_operand,
            upper,
        )?;
        insert(
            layouts,
            LayoutKey::Native {
                function: transfer.function.clone(),
                ordinal: transfer.ordinal,
                port: transfer.port.clone(),
            },
            value,
            transfer.scope,
        )?;
    }
    Ok(())
}

fn preflight_layouts(
    source: &work::CoordinatorWork,
    calls: &work::SourceCallCensus,
    layouts: &mut BTreeMap<LayoutKey, LayoutRequest>,
) -> Result<(), Refusal> {
    let preflight = source.preflight.as_ref().ok_or(Refusal::Source)?;
    for transfer in &preflight.transfers {
        let populations = preflight
            .sites
            .iter()
            .filter(|site| transfer.covered_by.contains(&site.effect.owner))
            .map(|site| site.effect.population_upper)
            .collect::<Vec<_>>();
        if populations.len() != transfer.covered_by.len()
            || populations.into_iter().max() != Some(transfer.population_upper)
        {
            return Err(Refusal::Coverage);
        }
        let value = request(
            calls,
            &transfer.function,
            transfer.ordinal,
            transfer.representation.rust_type,
            &transfer.representation.inline_operand,
            transfer.population_upper,
        )?;
        insert(
            layouts,
            LayoutKey::Preflight {
                function: transfer.function.clone(),
                ordinal: transfer.ordinal,
                port: transfer.port,
            },
            value,
            transfer.scope,
        )?;
    }
    Ok(())
}

fn extra_layouts(
    source: &work::CoordinatorWork,
    calls: &work::SourceCallCensus,
    layouts: &mut BTreeMap<LayoutKey, LayoutRequest>,
) -> Result<(), Refusal> {
    let native = source.native_closures.as_ref().ok_or(Refusal::Source)?;
    for transfer in &native.extra_transfers {
        let value = request(
            calls,
            &transfer.identity.function,
            transfer.identity.ordinal,
            transfer.representation.rust_type,
            &transfer.representation.inline_operand,
            transfer.population_upper,
        )?;
        insert(
            layouts,
            LayoutKey::Extra {
                function: transfer.identity.function.clone(),
                ordinal: transfer.identity.ordinal,
                argument: transfer.identity.argument,
                role: transfer.role,
            },
            value,
            transfer.scope,
        )?;
    }
    Ok(())
}

impl Projection {
    pub(super) fn source(&self) -> &work::CoordinatorWork {
        &self.source
    }
    pub(super) fn scalar(&self) -> &ScalarPrefixWork {
        &self.scalar
    }
    pub(super) fn helpers_and_own(&self) -> &operations::WorkLedger {
        &self.helpers_and_own
    }
    pub(super) fn layouts(&self) -> &BTreeMap<LayoutKey, LayoutRequest> {
        &self.layouts
    }
    pub(super) fn components(&self) -> [Component; 14] {
        let mut components = self.fixed.map(Component::Fixed);
        for (index, (component, fixed)) in components.iter_mut().zip(self.fixed).enumerate() {
            let transfer_unit = match index {
                7 => TransferUnit::CopiedBytes,
                10 => TransferUnit::ConstructionVisits,
                _ => continue,
            };
            *component = Component::WithTransfers {
                fixed,
                unit: transfer_unit,
                requests: self.layouts.keys().cloned().collect(),
            };
        }
        components
    }

    // Literal target substitution only; this API produces no Complete result.
    pub(super) fn evaluate(
        &self,
        numeric: &CurrentPremiseObservation,
        values: &BTreeMap<LayoutKey, Transfer>,
    ) -> Result<[u64; 14], Refusal> {
        if !self.layouts.keys().eq(values.keys()) {
            return Err(Refusal::Coverage);
        }
        let mut representations = BTreeMap::new();
        let mut total = self.fixed;
        for (key, layout) in values {
            let selected = self.layouts.get(key).ok_or(Refusal::Coverage)?;
            if layout.handoffs == 0 {
                return Err(Refusal::Layout);
            }
            match representations.insert(selected.inline_operand.clone(), layout.stride) {
                Some(prior) if prior != layout.stride => return Err(Refusal::Layout),
                Some(_) | None => {}
            }
            let price = numeric
                .caller()
                .representation_transfers(slice::from_ref(layout))
                .map_err(|_error| Refusal::Layout)?;
            let [
                Some(0),
                Some(0),
                None,
                None,
                None,
                Some(0),
                Some(0),
                Some(copied),
                None,
                None,
                Some(constructed),
                None,
                Some(0),
                None,
            ] = price.components()
            else {
                return Err(Refusal::Ledger);
            };
            for (index, amount) in [(7, copied), (10, constructed)] {
                let component = total.get_mut(index).ok_or(Refusal::Ledger)?;
                *component = component
                    .checked_add(
                        amount
                            .checked_mul(selected.population_upper)
                            .ok_or(Refusal::Overflow)?,
                    )
                    .ok_or(Refusal::Overflow)?;
            }
        }
        Ok(total)
    }
}

// Parent calls this with the normal same-capture objects while closing its
// existing tuple. Toy layouts below are DATA, never native/guest facts.
#[cfg(test)]
pub(super) fn assert_controls(input: &Inputs<'_>) {
    let projection = derive(input).unwrap();
    let values = projection
        .layouts()
        .keys()
        .cloned()
        .map(|key| {
            (
                key,
                Transfer {
                    stride: Some(1),
                    handoffs: 1,
                },
            )
        })
        .collect::<BTreeMap<_, _>>();
    let actual = projection.evaluate(input.numeric, &values).unwrap();
    let population = projection
        .layouts()
        .values()
        .try_fold(0_u64, |sum, request| {
            sum.checked_add(request.population_upper())
        })
        .unwrap();
    let mut expected = projection.fixed;
    for (index, component) in expected.iter_mut().enumerate() {
        if matches!(index, 7 | 10) {
            *component = component.checked_add(population).unwrap();
        }
    }
    assert_eq!(actual, expected);
    assert_eq!(projection.source(), &input.coordinator.source);
    assert_eq!(projection.scalar(), input.scalar);
    assert_eq!(
        projection.helpers_and_own(),
        &input.coordinator.preflight_helpers_and_own
    );
    for request in projection.layouts().values() {
        assert!(!request.rust_type().is_empty());
        assert!(!request.inline_operand().is_empty());
        assert_eq!(
            Some(request.source().ordinal),
            input
                .calls
                .coordinator
                .get(&request.source().function)
                .and_then(|calls| calls.get(request.source().ordinal))
                .map(|call| call.ordinal)
        );
    }
    assert_component_owners(&projection);
    assert_layout_refusals(&projection, input.numeric, &values);
    assert_source_refusals(input);
}

#[cfg(test)]
fn assert_component_owners(projection: &Projection) {
    for (index, (formula, expected_fixed)) in projection
        .components()
        .iter()
        .zip(projection.fixed)
        .enumerate()
    {
        let expected_unit = match index {
            7 => Some(TransferUnit::CopiedBytes),
            10 => Some(TransferUnit::ConstructionVisits),
            _ => None,
        };
        match (formula, expected_unit) {
            (Component::Fixed(value), None) => assert_eq!(*value, expected_fixed),
            (
                Component::WithTransfers {
                    fixed,
                    unit,
                    requests,
                },
                Some(expected_kind),
            ) => {
                assert_eq!(*fixed, expected_fixed);
                assert_eq!(*unit, expected_kind);
                assert_eq!(
                    requests,
                    &projection.layouts().keys().cloned().collect::<Vec<_>>()
                );
            }
            (Component::Fixed(_), Some(_)) | (Component::WithTransfers { .. }, None) => {
                panic!("each unit keeps its exact fixed or representation-transfer owner");
            }
        }
    }
}

#[cfg(test)]
fn assert_layout_refusals(
    projection: &Projection,
    numeric: &CurrentPremiseObservation,
    values: &BTreeMap<LayoutKey, Transfer>,
) {
    let first = projection.layouts().keys().next().unwrap().clone();
    let mut missing = values.clone();
    assert!(missing.remove(&first).is_some());
    assert_eq!(
        projection.evaluate(numeric, &missing),
        Err(Refusal::Coverage)
    );
    let mut extra = values.clone();
    extra.insert(
        LayoutKey::Extra {
            function: "unlisted".into(),
            ordinal: 0,
            argument: 0,
            role: "unlisted",
        },
        Transfer {
            stride: Some(1),
            handoffs: 1,
        },
    );
    assert_eq!(projection.evaluate(numeric, &extra), Err(Refusal::Coverage));
    for bad in [
        Transfer {
            stride: None,
            handoffs: 1,
        },
        Transfer {
            stride: Some(0),
            handoffs: 1,
        },
        Transfer {
            stride: Some(1),
            handoffs: 0,
        },
        Transfer {
            stride: Some(1),
            handoffs: u64::MAX,
        },
    ] {
        let mut changed = values.clone();
        changed.insert(first.clone(), bad);
        assert_eq!(projection.evaluate(numeric, &changed), Err(Refusal::Layout));
    }
    let mut seen = BTreeMap::new();
    let duplicate = projection
        .layouts()
        .iter()
        .find_map(|(key, request)| {
            seen.insert(request.inline_operand(), key)
                .map(|_prior| key.clone())
        })
        .expect("actual source repeats an inline representation at disjoint ports");
    let mut inconsistent = values.clone();
    inconsistent.insert(
        duplicate,
        Transfer {
            stride: Some(2),
            handoffs: 1,
        },
    );
    assert_eq!(
        projection.evaluate(numeric, &inconsistent),
        Err(Refusal::Layout)
    );
}

#[cfg(test)]
fn assert_source_refusals(input: &Inputs<'_>) {
    enum Change {
        Missing,
        Duplicate,
        Unresolved,
    }
    for change in [Change::Missing, Change::Duplicate, Change::Unresolved] {
        let mut source = derive(input).unwrap().source;
        let native = source.native_closures.as_mut().unwrap();
        match change {
            Change::Missing => assert!(native.transfers.pop().is_some()),
            Change::Duplicate => native
                .transfers
                .push(native.transfers.first().unwrap().clone()),
            Change::Unresolved => {
                native.transfers.first_mut().unwrap().scope =
                    work::TransferScope::CallbackEnvironmentUnresolved;
            }
        }
        let changed = CoordinatorSourceWork {
            source,
            base_effects: input.coordinator.base_effects.clone(),
            preflight_helpers_and_own: input.coordinator.preflight_helpers_and_own.clone(),
            input_counter_own: input.coordinator.input_counter_own.clone(),
        };
        let changed_input = Inputs {
            coordinator: &changed,
            ..*input
        };
        assert_eq!(derive(&changed_input).map(|_| ()), Err(Refusal::Source));
    }
    let mut scalar = input
        .numeric
        .scalar_prefix_work(input.scalar.attempts)
        .unwrap();
    scalar.total = operations::WorkLedger::default();
    assert_eq!(
        derive(&Inputs {
            scalar: &scalar,
            ..*input
        })
        .map(|_| ()),
        Err(Refusal::Scalar)
    );
}

#[cfg(test)]
mod tests {
    use super::{Refusal, fixed_units};

    fn changed_unit(
        mut units: [Option<u64>; 14],
        index: usize,
        value: Option<u64>,
    ) -> [Option<u64>; 14] {
        let Some(unit) = units.get_mut(index) else {
            panic!("literal ledger unit exists");
        };
        *unit = value;
        units
    }

    #[test]
    fn fixed_rows_close_only_the_selected_disjoint_owners() {
        let helper = [
            Some(2),
            Some(3),
            Some(5),
            Some(7),
            None,
            Some(11),
            Some(13),
            Some(17),
            None,
            None,
            Some(19),
            None,
            Some(23),
            None,
        ];
        let scalar = [
            Some(29),
            None,
            None,
            None,
            None,
            None,
            Some(31),
            Some(37),
            None,
            None,
            None,
            None,
            None,
            None,
        ];
        assert_eq!(
            fixed_units(helper, scalar),
            Ok([31, 3, 5, 7, 0, 11, 44, 54, 0, 0, 19, 0, 23, 0])
        );
        assert_eq!(
            fixed_units(changed_unit(helper, 2, None), scalar),
            Err(Refusal::Ledger)
        );
        assert_eq!(
            fixed_units(changed_unit(helper, 4, Some(0)), scalar),
            Err(Refusal::Ledger)
        );
        assert_eq!(
            fixed_units(helper, changed_unit(scalar, 12, Some(0))),
            Err(Refusal::Ledger)
        );
        assert_eq!(
            fixed_units(changed_unit(helper, 0, Some(u64::MAX)), scalar),
            Err(Refusal::Overflow)
        );
    }
}
