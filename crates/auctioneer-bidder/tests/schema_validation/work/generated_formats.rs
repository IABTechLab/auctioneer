//! Original format event populations and approved-role routing only.
//! Reuses the existing format source owner and executable event walker.

use super::{SourceCallCensus, source_events, source_refusal};
use crate::schema_validation::{
    operations::source_syntax::{Ast, OriginalCall, tokens},
    stack::{
        FormatDependencyProfile, FormatFrame, FormatFunction, FormatSlot, FormatSlotKind,
        FormatStackData,
    },
};
use std::collections::{BTreeMap, BTreeSet};
use syn::{BinOp, Expr, Stmt};

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Refusal {
    Source,
    Census,
    Slots,
    Events(source_events::Refusal),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct FormatSourceWork {
    pub source: Ast<syn::ItemFn>,
    pub calls: Vec<OriginalCall>,
    pub own: source_events::Plan,
    pub populations: BTreeMap<source_events::Population, u64>,
    pub slots: Vec<FormatSlot>,
    pub decoded_elements: Option<u64>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct FormatWorkProjection {
    pub serialized_bytes_cap: u64,
    pub functions: BTreeMap<FormatFunction, FormatSourceWork>,
}

pub(in crate::schema_validation) fn format_work_projection(
    source: &FormatStackData,
    census: &SourceCallCensus,
    bytes_cap: u64,
) -> Result<FormatWorkProjection, Refusal> {
    let mut functions = BTreeMap::new();
    for binding in &source.bindings {
        let function = binding.function;
        let owner = Some((function.source_function(), "format"));
        if census.formats.get(function.source_function()) != Some(&binding.calls) {
            source_refusal("format_work_projection/census", owner);
            return Err(Refusal::Census);
        }
        let profiles =
            event_profiles(source, function, &binding.original_function).inspect_err(|_error| {
                source_refusal("format_work_projection/event_profiles", owner);
            })?;
        let own = source_events::inspect(
            function.source_function(),
            binding.original_function.block.stmts.iter().enumerate(),
            &profiles,
        )
        .map_err(|error| {
            source_refusal("format_work_projection/inspect", owner);
            Refusal::Events(error)
        })?;
        check_own_call_slots(&own, &binding.calls).inspect_err(|_error| {
            source_refusal("format_work_projection/own_call_slots", owner);
        })?;
        let slots = source_slots(source, function).inspect_err(|_error| {
            source_refusal("format_work_projection/source_slots", owner);
        })?;
        check_slot_calls(&slots, &binding.calls).inspect_err(|_error| {
            source_refusal("format_work_projection/slot_calls", owner);
        })?;
        let populations = source_populations(source, function, &own, &slots, bytes_cap)
            .inspect_err(|_error| {
                source_refusal("format_work_projection/populations", owner);
            })?;
        own.own_work(&populations).map_err(|error| {
            source_refusal("format_work_projection/own_work", owner);
            Refusal::Events(error)
        })?;
        let decoded_elements =
            (function == FormatFunction::Uuid).then_some(source.decoded.elements);
        if functions
            .insert(
                function,
                FormatSourceWork {
                    source: binding.original_function.clone(),
                    calls: binding.calls.clone(),
                    own,
                    populations,
                    slots,
                    decoded_elements,
                },
            )
            .is_some()
        {
            return Err(Refusal::Source);
        }
    }
    if functions.keys().copied().collect::<BTreeSet<_>>()
        != BTreeSet::from([FormatFunction::Uuid, FormatFunction::Hostname])
    {
        return Err(Refusal::Source);
    }
    Ok(FormatWorkProjection {
        serialized_bytes_cap: bytes_cap,
        functions,
    })
}

fn event_profiles(
    source: &FormatStackData,
    function: FormatFunction,
    original: &syn::ItemFn,
) -> Result<source_events::Profiles, Refusal> {
    let mut profiles = source_events::Profiles::default();
    match function {
        FormatFunction::Uuid => {
            if source.decoded.name != "decoded"
                || source.decoded.element != "u8"
                || source.decoded.elements != 16
                || source.decoded.escapes
            {
                return Err(Refusal::Source);
            }
            profiles
                .literal_byte_buffers
                .insert(source.decoded.initializer.clone());
        }
        FormatFunction::Hostname => {
            let [Stmt::Expr(Expr::Binary(root), None)] = original.block.stmts.as_slice() else {
                return Err(Refusal::Source);
            };
            let Expr::Binary(length) = root.left.as_ref() else {
                return Err(Refusal::Source);
            };
            if !matches!(root.op, BinOp::And(_)) || !matches!(length.op, BinOp::Lt(_)) {
                return Err(Refusal::Source);
            }
            profiles
                .tests
                .insert(tokens(root), source_events::TestProfile::Boolean);
            profiles
                .tests
                .insert(tokens(length), source_events::TestProfile::Scalar);
        }
    }
    Ok(profiles)
}

fn check_own_call_slots(own: &source_events::Plan, calls: &[OriginalCall]) -> Result<(), Refusal> {
    let mut seen = BTreeSet::new();
    for site in &own.opaque_entries {
        let matches = own
            .events
            .iter()
            .filter(|event| event.site == *site && event.rule == source_events::Rule::Call)
            .collect::<Vec<_>>();
        let [event] = matches.as_slice() else {
            return Err(Refusal::Census);
        };
        let selected = calls
            .iter()
            .filter(|call| call.expression == event.expression)
            .collect::<Vec<_>>();
        let [call] = selected.as_slice() else {
            return Err(Refusal::Census);
        };
        if !seen.insert(call.ordinal) {
            return Err(Refusal::Census);
        }
    }
    if seen.len() != calls.len() {
        return Err(Refusal::Census);
    }
    Ok(())
}

fn source_slots(
    source: &FormatStackData,
    function: FormatFunction,
) -> Result<Vec<FormatSlot>, Refusal> {
    let mut slots: Vec<FormatSlot> = Vec::new();
    for path in source.paths.iter().filter(|path| path.function == function) {
        for frame in &path.active {
            if let FormatFrame::Operation(slot) = frame {
                if slot.function != function {
                    return Err(Refusal::Slots);
                }
                if slots.contains(slot) {
                    continue;
                }
                if slot.kind != FormatSlotKind::BorrowedCleanup
                    && slots.iter().any(|prior| prior.kind == slot.kind)
                {
                    return Err(Refusal::Slots);
                }
                slots.push(slot.clone());
            }
        }
    }
    Ok(slots)
}

fn check_slot_calls(slots: &[FormatSlot], calls: &[OriginalCall]) -> Result<(), Refusal> {
    let mut covered = BTreeMap::new();
    for slot in slots {
        if slot.calls.is_empty()
            && !matches!(
                slot.kind,
                FormatSlotKind::BorrowedCleanup | FormatSlotKind::EngineCacheDrop
            )
        {
            return Err(Refusal::Slots);
        }
        for call in &slot.calls {
            if calls.get(call.ordinal) != Some(call) {
                return Err(Refusal::Census);
            }
            if let Some(prior) = covered.insert(call.ordinal, slot) {
                let same_engine = matches!(
                    (prior.kind, slot.kind),
                    (
                        FormatSlotKind::EngineCacheCreate,
                        FormatSlotKind::EngineCacheDrop
                    ) | (
                        FormatSlotKind::EngineCacheDrop,
                        FormatSlotKind::EngineCacheCreate
                    )
                );
                if prior.kind != slot.kind
                    && !same_engine
                    && !shared_hostname_read(prior, slot, call)
                {
                    return Err(Refusal::Slots);
                }
            }
        }
    }
    if covered.len() != calls.len() {
        return Err(Refusal::Slots);
    }
    Ok(())
}

// One original call has distinct completed-readiness and borrowed-accessor effects.
fn shared_hostname_read(prior: &FormatSlot, slot: &FormatSlot, call: &OriginalCall) -> bool {
    let (readiness, borrow) = match (prior.kind, slot.kind) {
        (FormatSlotKind::HostnameReadiness, FormatSlotKind::HostnameBorrow) => (prior, slot),
        (FormatSlotKind::HostnameBorrow, FormatSlotKind::HostnameReadiness) => (slot, prior),
        _ => return false,
    };
    readiness.function == FormatFunction::Hostname
        && borrow.function == FormatFunction::Hostname
        && readiness.profile == FormatDependencyProfile::CompletedReadH
        && borrow.profile == FormatDependencyProfile::OptionAccessorA1
        && readiness.expression == call.expression
        && borrow.expression == call.expression
        && matches!(readiness.calls.as_slice(), [original] if original == call)
        && matches!(borrow.calls.as_slice(), [original] if original == call)
        && call.function == FormatFunction::Hostname.source_function()
        && call.callee == "as_ref"
        && call.receiver.as_deref() == Some("HOSTNAME_PATTERN")
        && call.arguments.is_empty()
}

fn source_populations(
    source: &FormatStackData,
    function: FormatFunction,
    own: &source_events::Plan,
    slots: &[FormatSlot],
    bytes_cap: u64,
) -> Result<BTreeMap<source_events::Population, u64>, Refusal> {
    let mut populations = BTreeMap::new();
    for region in &own.regions {
        let count = match &region.population {
            source_events::Population::Function(name) => {
                if name != function.source_function() {
                    return Err(Refusal::Source);
                }
                1
            }
            source_events::Population::Callback(_) => {
                callback_population(source, function, &region.expression, slots, bytes_cap)?
            }
            source_events::Population::LoopBody(_) | source_events::Population::LoopTest(_) => {
                return Err(Refusal::Source);
            }
        };
        if populations
            .insert(region.population.clone(), count)
            .is_some()
        {
            return Err(Refusal::Source);
        }
    }
    Ok(populations)
}

fn callback_population(
    source: &FormatStackData,
    function: FormatFunction,
    expression: &str,
    slots: &[FormatSlot],
    bytes_cap: u64,
) -> Result<u64, Refusal> {
    let (kind, count) = match function {
        FormatFunction::Uuid => (FormatSlotKind::UuidPrefix, bytes_cap),
        FormatFunction::Hostname => (FormatSlotKind::HostnameOption, 1),
    };
    let selected = slots
        .iter()
        .filter(|slot| slot.kind == kind)
        .collect::<Vec<_>>();
    let [slot] = selected.as_slice() else {
        return Err(Refusal::Slots);
    };
    let [anchor] = slot.calls.as_slice() else {
        return Err(Refusal::Slots);
    };
    let found = source.paths.iter().flat_map(|path| &path.active).any(|frame| {
        matches!(frame, FormatFrame::Callback { function: owner, expression: body, anchor: call }
            if *owner == function && body == expression && call == anchor)
    });
    if !found {
        return Err(Refusal::Slots);
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::{
        FormatDependencyProfile, FormatFunction, FormatSlot, FormatSlotKind, OriginalCall, Refusal,
        check_own_call_slots, check_slot_calls, source_events, tokens,
    };
    use std::slice;

    fn hostname_pair() -> (OriginalCall, [FormatSlot; 2]) {
        let expression: syn::Expr = syn::parse_quote!(HOSTNAME_PATTERN.as_ref());
        let call = OriginalCall {
            function: "formats::hostname".into(),
            ordinal: 0,
            expression: tokens(&expression),
            callee: "as_ref".into(),
            receiver: Some("HOSTNAME_PATTERN".into()),
            arguments: Vec::new(),
        };
        let slots = [
            (
                FormatSlotKind::HostnameReadiness,
                FormatDependencyProfile::CompletedReadH,
            ),
            (
                FormatSlotKind::HostnameBorrow,
                FormatDependencyProfile::OptionAccessorA1,
            ),
        ]
        .map(|(kind, profile)| FormatSlot {
            function: FormatFunction::Hostname,
            kind,
            profile,
            expression: call.expression.clone(),
            calls: vec![call.clone()],
            target_bytes: None,
            target_binding: None,
            exits: ["normal", "error", "unwind"],
        });
        (call, slots)
    }

    #[test]
    fn hostname_readiness_and_borrow_share_only_the_original_call() {
        let (call, slots) = hostname_pair();
        assert_eq!(
            slots.each_ref().map(|slot| slot.kind),
            [
                FormatSlotKind::HostnameReadiness,
                FormatSlotKind::HostnameBorrow,
            ]
        );
        assert_eq!(
            slots.each_ref().map(|slot| slot.profile),
            [
                FormatDependencyProfile::CompletedReadH,
                FormatDependencyProfile::OptionAccessorA1,
            ]
        );
        assert_eq!(slots[0].calls.as_slice(), slice::from_ref(&call));
        assert_eq!(slots[1].calls.as_slice(), slice::from_ref(&call));
        assert_eq!(check_slot_calls(&slots, slice::from_ref(&call)), Ok(()));
        assert_eq!(
            check_slot_calls(
                &[slots[1].clone(), slots[0].clone()],
                slice::from_ref(&call)
            ),
            Ok(())
        );

        let body: syn::ItemFn = syn::parse_quote!(
            fn hostname() {
                HOSTNAME_PATTERN.as_ref()
            }
        );
        let own = source_events::inspect(
            "formats::hostname",
            body.block.stmts.iter().enumerate(),
            &source_events::Profiles::default(),
        );
        assert_eq!(
            own.map(|plan| (
                plan.events
                    .iter()
                    .filter(|event| event.rule == source_events::Rule::Call)
                    .count(),
                plan.opaque_entries.len(),
                check_own_call_slots(&plan, slice::from_ref(&call)),
            )),
            Ok((1, 1, Ok(())))
        );
    }

    #[test]
    fn hostname_overlap_refuses_other_roles_owners_profiles_and_calls() {
        let (call, slots) = hostname_pair();
        let mut unrelated = slots.clone();
        unrelated[1].kind = FormatSlotKind::HostnameResult;
        assert_ne!(unrelated[1].kind, slots[1].kind);
        assert_eq!(
            check_slot_calls(&unrelated, slice::from_ref(&call)),
            Err(Refusal::Slots)
        );

        let mut foreign_slot = slots.clone();
        foreign_slot[1].function = FormatFunction::Uuid;
        assert_ne!(foreign_slot[1].function, slots[1].function);
        assert_eq!(
            check_slot_calls(&foreign_slot, slice::from_ref(&call)),
            Err(Refusal::Slots)
        );

        let mut wrong_profile = slots.clone();
        wrong_profile[0].profile = FormatDependencyProfile::FixedH;
        assert_ne!(wrong_profile[0].profile, slots[0].profile);
        assert_eq!(
            check_slot_calls(&wrong_profile, slice::from_ref(&call)),
            Err(Refusal::Slots)
        );

        let mut foreign_call = call.clone();
        foreign_call.function = "formats::uuid".into();
        let foreign_calls = slots.clone().map(|mut slot| {
            slot.calls = vec![foreign_call.clone()];
            slot
        });
        assert_ne!(foreign_call.function, call.function);
        assert_eq!(
            check_slot_calls(&foreign_calls, slice::from_ref(&foreign_call)),
            Err(Refusal::Slots)
        );

        let mut different_call = call.clone();
        let different_expression: syn::Expr = syn::parse_quote!(OTHER_PATTERN.as_ref());
        different_call.expression = tokens(&different_expression);
        different_call.receiver = Some("OTHER_PATTERN".into());
        let different_slots = slots.clone().map(|mut slot| {
            slot.expression = different_call.expression.clone();
            slot.calls = vec![different_call.clone()];
            slot
        });
        assert_ne!(different_call.receiver, call.receiver);
        assert_eq!(
            check_slot_calls(&different_slots, slice::from_ref(&different_call)),
            Err(Refusal::Slots)
        );

        let mut mismatched_call = slots.clone();
        mismatched_call[1].calls = vec![different_call];
        assert_ne!(mismatched_call[1].calls, slots[1].calls);
        assert_eq!(
            check_slot_calls(&mismatched_call, slice::from_ref(&call)),
            Err(Refusal::Census)
        );
        assert_eq!(check_slot_calls(&slots, slice::from_ref(&call)), Ok(()));
    }
}
