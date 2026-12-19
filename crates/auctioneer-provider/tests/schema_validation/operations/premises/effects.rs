//! Checked effect DATA for the approved packet, not source or qualification.
//!
//! Inputs require the real program certificate and own invocation/lifetime
//! proofs at their caller. Unmentioned ledger components remain unproved.
//! No engine/private-standard-library body is interpreted here.

use super::{
    Caps, FixtureBinding, FixturePremiseData, Premise, Refusal, RequiredConstants, programs,
    validate_fixture,
};
use crate::schema_validation::operations::WorkLedger;
use crate::schema_validation::work::partition::{
    AccessorHelper, IteratorCollection, NumericHelper, StringHelper,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct ProgramInputs {
    pub search_calls: u64,
    pub searched_bytes: u64,
    pub nfa_states: u64,
    pub branch_frames: u64,
    pub fresh_bytes: u64,
    pub peak_bytes: u64,
    pub map_buckets: u64,
    pub cache_histories: u64,
}

#[derive(Debug, Eq, PartialEq)]
pub(super) struct ProgramEffects {
    pub ledger: WorkLedger,
    pub seed_entries: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct ScalarInputs {
    raw_utf8_bytes: u64,
    strings: u64,
    null_or_bool: u64,
    numbers: u64,
}

// Per-attempt input ceilings are source-owned. The three scalar categories
// deliberately overlap here: each is bounded by J, so summing them is safe
// without assuming a particular input distribution or successful admission.
pub(super) fn scalar_prefix_effects(
    constants: &RequiredConstants,
    bytes: u64,
    nodes: u64,
    attempts: u64,
) -> Result<WorkLedger, EffectRefusal> {
    super::check_constants(constants).map_err(EffectRefusal::Premise)?;
    let one = approved_scalar_effects(
        constants,
        ScalarInputs {
            raw_utf8_bytes: bytes,
            strings: nodes,
            null_or_bool: nodes,
            numbers: nodes,
        },
    )?;
    let events = one.source_visits.ok_or(EffectRefusal::Inputs)?;
    let total = multiply(events, attempts)?;
    Ok(WorkLedger {
        source_visits: Some(total),
        scanned_bytes: Some(total),
        copied_bytes: Some(total),
        ..WorkLedger::default()
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum EffectRefusal {
    Premise(Refusal),
    Inputs,
    Overflow,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum HelperOperation {
    A1Accessor,
    A1OptionMap,
    R1StrView,
    R1Compare {
        receiver_bytes: u64,
        literal_bytes: u64,
    },
    I1Slice {
        traversals: u64,
        successful_advances: u64,
        terminal_advances: u64,
    },
    I1BTreeMap {
        traversals: u64,
        successful_advances: u64,
        terminal_advances: u64,
    },
    N1NumberCompare,
    N1IntegerClassification,
}

pub(super) fn whole_helper_effect(
    constants: &RequiredConstants,
    operation: HelperOperation,
) -> Result<WorkLedger, EffectRefusal> {
    super::check_helper_constants(&constants.helpers).map_err(EffectRefusal::Premise)?;
    let helpers = &constants.helpers;
    match operation {
        HelperOperation::A1Accessor => Ok(helper_ledger(
            helper_units(&helpers.a1_accessor, Premise::A1)?,
            None,
            None,
        )),
        HelperOperation::A1OptionMap => Ok(helper_ledger(
            helper_units(&helpers.a1_option_map, Premise::A1)?,
            None,
            None,
        )),
        HelperOperation::R1StrView => Ok(helper_ledger(
            helper_units(&helpers.r1_str_view, Premise::R1)?,
            None,
            None,
        )),
        HelperOperation::R1Compare {
            receiver_bytes,
            literal_bytes,
        } => {
            let base = helper_units(&helpers.r1_compare_base, Premise::R1)?;
            let per_byte = helper_units(&helpers.r1_compare_per_byte, Premise::R1)?;
            let units = add_scaled(base, per_byte, receiver_bytes.min(literal_bytes))?;
            Ok(helper_ledger(units, None, None))
        }
        HelperOperation::I1Slice {
            traversals,
            successful_advances,
            terminal_advances,
        } => iterator_effect(
            helpers,
            traversals,
            successful_advances,
            terminal_advances,
            false,
        ),
        HelperOperation::I1BTreeMap {
            traversals,
            successful_advances,
            terminal_advances,
        } => iterator_effect(
            helpers,
            traversals,
            successful_advances,
            terminal_advances,
            true,
        ),
        HelperOperation::N1NumberCompare => Ok(helper_ledger(
            helper_units(&helpers.n1_number_compare, Premise::N1)?,
            None,
            None,
        )),
        HelperOperation::N1IntegerClassification => Ok(helper_ledger(
            helper_units(&helpers.n1_integer_classification, Premise::N1)?,
            None,
            None,
        )),
    }
}

fn helper_units(values: &[Option<u64>; 7], premise: Premise) -> Result<[u64; 7], EffectRefusal> {
    let mut units = [0; 7];
    for (index, value) in values.iter().copied().enumerate() {
        let target = units.get_mut(index).ok_or(EffectRefusal::Inputs)?;
        *target = required(value, premise)?;
    }
    Ok(units)
}

fn add_scaled(
    base_units: [u64; 7],
    rate_units: [u64; 7],
    factor: u64,
) -> Result<[u64; 7], EffectRefusal> {
    let mut result = [0; 7];
    for (index, (base_unit, rate_unit)) in base_units.into_iter().zip(rate_units).enumerate() {
        let target = result.get_mut(index).ok_or(EffectRefusal::Inputs)?;
        *target = add(base_unit, multiply(rate_unit, factor)?)?;
    }
    Ok(result)
}

fn helper_ledger(
    units: [u64; 7],
    iterator_visits: Option<u64>,
    map_visits: Option<u64>,
) -> WorkLedger {
    WorkLedger {
        source_visits: Some(units[0]),
        control_visits: Some(units[1]),
        scalar_comparisons: Some(units[2]),
        scanned_bytes: Some(units[3]),
        copied_bytes: Some(units[4]),
        construction_visits: Some(units[5]),
        cleanup_visits: Some(units[6]),
        iterator_visits,
        map_visits,
        ..WorkLedger::default()
    }
}

fn iterator_effect(
    helpers: &super::HelperConstants,
    traversals: u64,
    successful_advances: u64,
    terminal_advances: u64,
    is_map: bool,
) -> Result<WorkLedger, EffectRefusal> {
    if terminal_advances > traversals || (traversals == 0 && successful_advances != 0) {
        return Err(EffectRefusal::Inputs);
    }
    let advances = add(successful_advances, terminal_advances)?;
    let frame_multiplier = add(multiply(2, traversals)?, advances)?;
    let frame = helper_units(&helpers.i1_frame, Premise::I1)?;
    let per_advance = helper_units(&helpers.i1_per_advance, Premise::I1)?;
    let frame_units = add_scaled([0; 7], frame, frame_multiplier)?;
    let units = add_scaled(frame_units, per_advance, successful_advances)?;
    let map_visits = if is_map {
        let nodes_per_advance = required(helpers.i1_map_nodes_per_advance, Premise::I1)?;
        Some(multiply(nodes_per_advance, successful_advances)?)
    } else {
        Some(0)
    };
    Ok(helper_ledger(units, Some(advances), map_visits))
}

// The approved J1 map-event inequality only; scans and all technical/source
// applicability remain with the existing whole J1 row.
pub(in crate::schema_validation) fn j1_map_visits_upper(
    nodes: u64,
    invocations: u64,
) -> Option<u64> {
    let per_lookup = nodes.checked_mul(2)?.checked_add(2)?;
    per_lookup.checked_mul(invocations)
}

pub(super) fn j1_source_effects(
    constants: &RequiredConstants,
    bytes: u64,
    nodes: u64,
    inputs: &[(u64, u64)],
) -> Result<WorkLedger, EffectRefusal> {
    super::check_helper_constants(&constants.helpers).map_err(EffectRefusal::Premise)?;
    let scan_coefficient = constants.helpers.j1_lookup[2];
    let per_lookup_visits = j1_map_visits_upper(nodes, 1).ok_or(EffectRefusal::Overflow)?;
    let scan_factor = required(scan_coefficient, Premise::J1)?;
    let mut visits = 0;
    let mut scans = 0;
    for (literal_bytes, invocations) in inputs {
        // Lift the byte/node caps before the source occurrence polynomial.
        // Even an invocation ceiling of zero cannot hide per-lookup overflow.
        let operand_bytes = add(bytes, multiply(nodes, *literal_bytes)?)?;
        let per_lookup_scans = multiply(scan_factor, operand_bytes)?;
        visits = add(visits, multiply(per_lookup_visits, *invocations)?)?;
        scans = add(scans, multiply(per_lookup_scans, *invocations)?)?;
    }
    Ok(WorkLedger {
        map_visits: Some(visits),
        scanned_bytes: Some(scans),
        ..WorkLedger::default()
    })
}

pub(super) fn r1_source_effects(
    constants: &RequiredConstants,
    inputs: &[(&[StringHelper], u64)],
) -> Result<WorkLedger, EffectRefusal> {
    super::check_helper_constants(&constants.helpers).map_err(EffectRefusal::Premise)?;
    let mut total = [0_u64; 7];
    for (helpers, invocations) in inputs {
        let mut site_units = [0_u64; 7];
        for helper in *helpers {
            let units = match helper {
                StringHelper::BorrowedView => {
                    helper_units(&constants.helpers.r1_str_view, Premise::R1)?
                }
                StringHelper::LiteralComparison { bytes } => add_scaled(
                    helper_units(&constants.helpers.r1_compare_base, Premise::R1)?,
                    helper_units(&constants.helpers.r1_compare_per_byte, Premise::R1)?,
                    *bytes,
                )?,
            };
            for (accumulated, unit) in site_units.iter_mut().zip(units) {
                *accumulated = add(*accumulated, unit)?;
            }
        }
        for (accumulated, unit) in total.iter_mut().zip(site_units) {
            *accumulated = add(*accumulated, multiply(unit, *invocations)?)?;
        }
    }
    Ok(helper_ledger(total, None, None))
}

// Inputs come from the existing role-qualified A1 source classifier. In
// particular, an owning factory Option::map is not an A1 OptionShell input.
pub(super) fn a1_source_effects(
    constants: &RequiredConstants,
    sites: &[(AccessorHelper, u64)],
) -> Result<WorkLedger, EffectRefusal> {
    super::check_helper_constants(&constants.helpers).map_err(EffectRefusal::Premise)?;
    let mut total = [0_u64; 7];
    for (helper, invocations) in sites {
        let operation = match helper {
            AccessorHelper::Fixed => HelperOperation::A1Accessor,
            AccessorHelper::OptionShell => HelperOperation::A1OptionMap,
        };
        let whole = whole_helper_effect(constants, operation)?;
        let units = [
            whole.source_visits,
            whole.control_visits,
            whole.scalar_comparisons,
            whole.scanned_bytes,
            whole.copied_bytes,
            whole.construction_visits,
            whole.cleanup_visits,
        ];
        for (accumulated, unit) in total.iter_mut().zip(units) {
            let bound = unit.ok_or(EffectRefusal::Inputs)?;
            *accumulated = add(*accumulated, multiply(bound, *invocations)?)?;
        }
    }
    Ok(helper_ledger(total, None, None))
}

pub(super) fn n1_source_effects(
    constants: &RequiredConstants,
    inputs: &[(NumericHelper, u64)],
) -> Result<WorkLedger, EffectRefusal> {
    super::check_helper_constants(&constants.helpers).map_err(EffectRefusal::Premise)?;
    let mut total = [0_u64; 7];
    for (helper, invocations) in inputs {
        let row = match helper {
            NumericHelper::Compare => &constants.helpers.n1_number_compare,
            NumericHelper::Draft4Integer => &constants.helpers.n1_integer_classification,
        };
        let units = helper_units(row, Premise::N1)?;
        for (accumulated, unit) in total.iter_mut().zip(units) {
            *accumulated = add(*accumulated, multiply(unit, *invocations)?)?;
        }
    }
    Ok(helper_ledger(total, None, None))
}

pub(super) fn i1_source_effects(
    constants: &RequiredConstants,
    inputs: &[(IteratorCollection, u64, u64)],
) -> Result<WorkLedger, EffectRefusal> {
    let mut total: Option<WorkLedger> = None;
    for (collection, traversals, successful_advances) in inputs {
        let terminal_advances = *traversals;
        let operation = match collection {
            IteratorCollection::Array => HelperOperation::I1Slice {
                traversals: *traversals,
                successful_advances: *successful_advances,
                terminal_advances,
            },
            IteratorCollection::Map => HelperOperation::I1BTreeMap {
                traversals: *traversals,
                successful_advances: *successful_advances,
                terminal_advances,
            },
        };
        let next = whole_helper_effect(constants, operation)?;
        total = Some(match total {
            Some(prior) => add_helper_ledgers(&prior, &next)?,
            None => next,
        });
    }
    total.ok_or(EffectRefusal::Inputs)
}

fn add_helper_ledgers(left: &WorkLedger, right: &WorkLedger) -> Result<WorkLedger, EffectRefusal> {
    let sum = |left_value: Option<u64>, right_value: Option<u64>| {
        add(
            left_value.ok_or(EffectRefusal::Inputs)?,
            right_value.ok_or(EffectRefusal::Inputs)?,
        )
        .map(Some)
    };
    Ok(WorkLedger {
        source_visits: sum(left.source_visits, right.source_visits)?,
        control_visits: sum(left.control_visits, right.control_visits)?,
        iterator_visits: sum(left.iterator_visits, right.iterator_visits)?,
        map_visits: sum(left.map_visits, right.map_visits)?,
        scalar_comparisons: sum(left.scalar_comparisons, right.scalar_comparisons)?,
        scanned_bytes: sum(left.scanned_bytes, right.scanned_bytes)?,
        copied_bytes: sum(left.copied_bytes, right.copied_bytes)?,
        construction_visits: sum(left.construction_visits, right.construction_visits)?,
        cleanup_visits: sum(left.cleanup_visits, right.cleanup_visits)?,
        ..WorkLedger::default()
    })
}

fn required(value: Option<u64>, premise: Premise) -> Result<u64, EffectRefusal> {
    value.ok_or(EffectRefusal::Premise(Refusal::MissingNumeric(premise)))
}

fn add(left: u64, right: u64) -> Result<u64, EffectRefusal> {
    left.checked_add(right).ok_or(EffectRefusal::Overflow)
}

fn multiply(left: u64, right: u64) -> Result<u64, EffectRefusal> {
    left.checked_mul(right).ok_or(EffectRefusal::Overflow)
}

fn p1_search_terms(
    constants: &RequiredConstants,
    searched_bytes: u64,
    search_calls: u64,
    nfa_states: u64,
    branch_frames: u64,
) -> Result<(u64, u64), EffectRefusal> {
    let steps = add(
        searched_bytes,
        multiply(required(constants.p1_entry_eoi, Premise::P1)?, search_calls)?,
    )?;
    let edges = add(
        multiply(required(constants.p1_byte_edges, Premise::P1)?, nfa_states)?,
        multiply(
            required(constants.p1_branch_edges, Premise::P1)?,
            branch_frames,
        )?,
    )?;
    let per_step = add(
        add(
            required(constants.p1_lookup, Premise::P1)?,
            multiply(required(constants.p1_state, Premise::P1)?, nfa_states)?,
        )?,
        edges,
    )?;
    Ok((steps, per_step))
}

pub(super) fn current_p1_search_upper(
    constants: &RequiredConstants,
    program: &programs::ProgramCorrespondence,
) -> Result<u64, EffectRefusal> {
    let search_calls =
        u64::try_from(program.counters.calls).map_err(|_error| EffectRefusal::Inputs)?;
    let searched_bytes =
        u64::try_from(program.counters.searched_bytes).map_err(|_error| EffectRefusal::Inputs)?;
    let nfa_states = u64::try_from(program.nfa.states).map_err(|_error| EffectRefusal::Inputs)?;
    let branch_frames =
        u64::try_from(program.nfa.branch_frames).map_err(|_error| EffectRefusal::Inputs)?;
    let (steps, per_step) = p1_search_terms(
        constants,
        searched_bytes,
        search_calls,
        nfa_states,
        branch_frames,
    )?;
    multiply(steps, per_step)
}

// The existing component owner supplies the inline Cache layout. This pure
// conversion must check heap-plus-inline addition before population scaling;
// it creates neither a new layout owner nor a target fact.
pub(super) fn complete_cache_envelope(
    heap_peak_bytes: usize,
    cache_inline_bytes: Option<usize>,
) -> Result<u64, EffectRefusal> {
    let inline = cache_inline_bytes.ok_or(EffectRefusal::Inputs)?;
    let complete = heap_peak_bytes
        .checked_add(inline)
        .ok_or(EffectRefusal::Overflow)?;
    u64::try_from(complete).map_err(|_error| EffectRefusal::Overflow)
}

struct HistoryEffects {
    relocated_bytes: u64,
    rehash_probes: u64,
    hashed_bytes: u64,
    construction_visits: u64,
    cleanup_visits: u64,
}

fn history_effects(
    constants: &RequiredConstants,
    caps: &Caps,
    input: ProgramInputs,
) -> Result<HistoryEffects, EffectRefusal> {
    // Prove each complete history before applying a possibly zero population.
    let passes = input
        .peak_bytes
        .checked_div(required(constants.g_capacity_increment, Premise::G)?)
        .ok_or(EffectRefusal::Overflow)?;
    Ok(HistoryEffects {
        relocated_bytes: multiply(passes, input.peak_bytes)?,
        rehash_probes: multiply(passes, multiply(input.map_buckets, input.map_buckets)?)?,
        hashed_bytes: multiply(
            passes,
            add(
                caps.hybrid_bytes,
                multiply(
                    required(constants.g_length_prefix, Premise::G)?,
                    input.map_buckets,
                )?,
            )?,
        )?,
        construction_visits: add(
            multiply(
                required(constants.p2_construct, Premise::P2)?,
                input.fresh_bytes,
            )?,
            passes,
        )?,
        cleanup_visits: add(
            multiply(required(constants.p2_drop, Premise::P2)?, input.peak_bytes)?,
            passes,
        )?,
    })
}

fn search_map_effects(
    constants: &RequiredConstants,
    caps: &Caps,
    steps: u64,
    buckets: u64,
) -> Result<(u64, u64), EffectRefusal> {
    let probes = multiply(
        multiply(
            required(constants.probe_factor, Premise::ProbeFactor)?,
            steps,
        )?,
        buckets,
    )?;
    let hashes = multiply(
        add(
            multiply(required(constants.g_key_hash, Premise::G)?, steps)?,
            multiply(
                multiply(required(constants.g_key_comparison, Premise::G)?, steps)?,
                buckets,
            )?,
        )?,
        caps.hybrid_bytes,
    )?;
    Ok((probes, hashes))
}

// Shared arithmetic over approved constants/caps and caller-proved DATA.
pub(super) fn approved_program_effects(
    constants: &RequiredConstants,
    caps: &Caps,
    input: ProgramInputs,
) -> Result<ProgramEffects, EffectRefusal> {
    super::check_constants(constants).map_err(EffectRefusal::Premise)?;
    super::check_approved_caps(caps).map_err(EffectRefusal::Premise)?;
    let byte_limit = multiply(input.search_calls, caps.bytes)?;
    if input.nfa_states == 0
        || input.map_buckets == 0
        || input.fresh_bytes == 0
        || input.fresh_bytes > input.peak_bytes
        || (input.search_calls != 0 && input.cache_histories == 0)
        || input.searched_bytes > byte_limit
    {
        return Err(EffectRefusal::Inputs);
    }
    let (steps, per_step) = p1_search_terms(
        constants,
        input.searched_bytes,
        input.search_calls,
        input.nfa_states,
        input.branch_frames,
    )?;
    let history = history_effects(constants, caps, input)?;
    let (probes, hashes) = search_map_effects(constants, caps, steps, input.map_buckets)?;
    Ok(ProgramEffects {
        ledger: WorkLedger {
            map_visits: Some(add(
                probes,
                multiply(history.rehash_probes, input.cache_histories)?,
            )?),
            scanned_bytes: Some(add(
                hashes,
                multiply(history.hashed_bytes, input.cache_histories)?,
            )?),
            construction_visits: Some(multiply(
                history.construction_visits,
                input.cache_histories,
            )?),
            relocated_bytes: Some(multiply(history.relocated_bytes, input.cache_histories)?),
            cleanup_visits: Some(multiply(history.cleanup_visits, input.cache_histories)?),
            search_transitions: Some(multiply(steps, per_step)?),
            ..WorkLedger::default()
        },
        seed_entries: multiply(
            required(constants.seed_entries, Premise::SeedMultiplicity)?,
            input.cache_histories,
        )?,
    })
}

fn program_effects(
    packet: &FixturePremiseData<'_>,
    binding: &FixtureBinding<'_>,
    input: ProgramInputs,
) -> Result<ProgramEffects, EffectRefusal> {
    validate_fixture(packet, binding).map_err(EffectRefusal::Premise)?;
    approved_program_effects(&packet.constants, &packet.binding.caps, input)
}

fn scalar_effects(
    packet: &FixturePremiseData<'_>,
    binding: &FixtureBinding<'_>,
    input: ScalarInputs,
) -> Result<WorkLedger, EffectRefusal> {
    validate_fixture(packet, binding).map_err(EffectRefusal::Premise)?;
    approved_scalar_effects(&packet.constants, input)
}

fn approved_scalar_effects(
    c: &RequiredConstants,
    input: ScalarInputs,
) -> Result<WorkLedger, EffectRefusal> {
    let events = add(
        add(
            multiply(required(c.s1_raw, Premise::S1)?, input.raw_utf8_bytes)?,
            multiply(required(c.s1_framing, Premise::S1)?, input.strings)?,
        )?,
        add(
            multiply(required(c.s1_null_bool, Premise::S1)?, input.null_or_bool)?,
            multiply(required(c.s2_number, Premise::S2)?, input.numbers)?,
        )?,
    )?;
    Ok(WorkLedger {
        source_visits: Some(events),
        scanned_bytes: Some(events),
        copied_bytes: Some(events),
        ..WorkLedger::default()
    })
}

fn uuid_effects(
    packet: &FixturePremiseData<'_>,
    binding: &FixtureBinding<'_>,
    length: u64,
    calls: u64,
) -> Result<WorkLedger, EffectRefusal> {
    validate_fixture(packet, binding).map_err(EffectRefusal::Premise)?;
    let c = &packet.constants;
    let length_guards = multiply(required(c.u1_length_guard, Premise::U1)?, calls)?;
    let parsed_calls = if length == required(c.u1_length, Premise::U1)? {
        calls
    } else {
        0
    };
    Ok(WorkLedger {
        scalar_comparisons: Some(length_guards),
        source_visits: Some(multiply(
            required(c.u1_cached_dispatch, Premise::U1)?,
            parsed_calls,
        )?),
        scanned_bytes: Some(multiply(
            required(c.u1_scanned, Premise::U1)?,
            parsed_calls,
        )?),
        copied_bytes: Some(multiply(required(c.u1_copied, Premise::U1)?, parsed_calls)?),
        construction_visits: Some(multiply(
            required(c.u1_cold_initialization, Premise::U1)?,
            parsed_calls,
        )?),
        ..WorkLedger::default()
    })
}

// Conditional per-serialization DATA. The caller must retain the original
// scalar-only source recipe, precheck, Counter protocol and dependency join.
// This is neither a work charge nor a claim about unbounded generic Serialize.
fn counter_serialization_upper(
    packet: &FixturePremiseData<'_>,
    binding: &FixtureBinding<'_>,
    usize_bits: u32,
) -> Result<u64, EffectRefusal> {
    validate_fixture(packet, binding).map_err(EffectRefusal::Premise)?;
    counter_prefix_upper(&packet.constants, packet.binding.caps.bytes, usize_bits)
}

pub(super) fn counter_prefix_upper(
    c: &RequiredConstants,
    bytes: u64,
    usize_bits: u32,
) -> Result<u64, EffectRefusal> {
    if !matches!(usize_bits, 32 | 64) {
        return Err(EffectRefusal::Inputs);
    }
    // The matched precheck precedes every string serializer. Tiny byte caps
    // exclude that call, not scalar calls whose subsequent charge can refuse.
    let string = match bytes.checked_sub(2) {
        Some(raw) => add(
            multiply(required(c.s1_raw, Premise::S1)?, raw)?,
            required(c.s1_framing, Premise::S1)?,
        )?,
        None => 0,
    };
    Ok(string
        .max(required(c.s1_null_bool, Premise::S1)?)
        .max(required(c.s2_number, Premise::S2)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema_validation::operations::premises::{
        Premise, Qualification,
        tests::{binding, packet},
        validate_fixture,
    };

    fn input() -> ProgramInputs {
        ProgramInputs {
            search_calls: 1,
            searched_bytes: 3,
            nfa_states: 2,
            branch_frames: 1,
            fresh_bytes: 9,
            peak_bytes: 11,
            map_buckets: 7,
            cache_histories: 1,
        }
    }

    fn literal_program_effects(units: [u64; 6], seed_entries: u64) -> ProgramEffects {
        ProgramEffects {
            ledger: WorkLedger {
                map_visits: Some(units[0]),
                scanned_bytes: Some(units[1]),
                construction_visits: Some(units[2]),
                relocated_bytes: Some(units[3]),
                cleanup_visits: Some(units[4]),
                search_transitions: Some(units[5]),
                ..WorkLedger::default()
            },
            seed_entries,
        }
    }

    type ProgramEffectCase = (&'static str, ProgramInputs, [u64; 6], u64);
    type ProgramConstantSlot = fn(&mut RequiredConstants) -> &mut Option<u64>;

    fn population_program_effect_cases() -> [ProgramEffectCase; 6] {
        [
            ("base", input(), [609, 5_964_392, 29, 121, 33, 2_590], 2),
            (
                "F only",
                ProgramInputs {
                    cache_histories: 3,
                    ..input()
                },
                [1_687, 7_407_416, 87, 363, 99, 2_590],
                6,
            ),
            (
                "V only",
                ProgramInputs {
                    search_calls: 2,
                    searched_bytes: 6,
                    ..input()
                },
                [679, 11_207_272, 29, 121, 33, 5_180],
                2,
            ),
            (
                "F and V",
                ProgramInputs {
                    cache_histories: 3,
                    search_calls: 2,
                    searched_bytes: 6,
                    ..input()
                },
                [1_757, 12_650_296, 87, 363, 99, 5_180],
                6,
            ),
            (
                "constructed but never searched",
                ProgramInputs {
                    search_calls: 0,
                    searched_bytes: 0,
                    cache_histories: 3,
                    ..input()
                },
                [1_617, 2_164_536, 87, 363, 99, 0],
                6,
            ),
            (
                "hostname calls and bytes before pricing",
                ProgramInputs {
                    search_calls: 3,
                    searched_bytes: 9,
                    cache_histories: 3,
                    ..input()
                },
                [1_827, 17_893_176, 87, 363, 99, 7_770],
                6,
            ),
        ]
    }

    fn dimension_program_effect_cases() -> [ProgramEffectCase; 6] {
        [
            (
                "full fresh envelope only",
                ProgramInputs {
                    fresh_bytes: 10,
                    ..input()
                },
                [609, 5_964_392, 31, 121, 33, 2_590],
                2,
            ),
            (
                "whole-history peak only",
                ProgramInputs {
                    peak_bytes: 13,
                    ..input()
                },
                [707, 6_095_576, 31, 169, 39, 2_590],
                2,
            ),
            (
                "full-fresh byte-envelope lift",
                ProgramInputs {
                    fresh_bytes: 11,
                    ..input()
                },
                [609, 5_964_392, 33, 121, 33, 2_590],
                2,
            ),
            (
                "bucket envelope",
                ProgramInputs {
                    map_buckets: 8,
                    ..input()
                },
                [784, 6_619_840, 29, 121, 33, 2_590],
                2,
            ),
            (
                "NFA states",
                ProgramInputs {
                    nfa_states: 3,
                    ..input()
                },
                [609, 5_964_392, 29, 121, 33, 3_880],
                2,
            ),
            (
                "NFA branches",
                ProgramInputs {
                    branch_frames: 4,
                    ..input()
                },
                [609, 5_964_392, 29, 121, 33, 2_605],
                2,
            ),
        ]
    }

    fn assert_approved_program_axes() {
        let captured = packet();
        // Factory histories and validation calls are independent populations.
        for (name, changed, units, seeds) in population_program_effect_cases()
            .into_iter()
            .chain(dimension_program_effect_cases())
        {
            assert_eq!(
                approved_program_effects(&captured.constants, &captured.binding.caps, changed),
                Ok(literal_program_effects(units, seeds)),
                "{name}",
            );
        }
    }

    fn program_constant_slots() -> [(Premise, ProgramConstantSlot); 13] {
        [
            (Premise::P1, |c| &mut c.p1_entry_eoi),
            (Premise::P1, |c| &mut c.p1_lookup),
            (Premise::P1, |c| &mut c.p1_state),
            (Premise::P1, |c| &mut c.p1_byte_edges),
            (Premise::P1, |c| &mut c.p1_branch_edges),
            (Premise::P2, |c| &mut c.p2_construct),
            (Premise::P2, |c| &mut c.p2_drop),
            (Premise::SeedMultiplicity, |c| &mut c.seed_entries),
            (Premise::ProbeFactor, |c| &mut c.probe_factor),
            (Premise::G, |c| &mut c.g_capacity_increment),
            (Premise::G, |c| &mut c.g_key_hash),
            (Premise::G, |c| &mut c.g_key_comparison),
            (Premise::G, |c| &mut c.g_length_prefix),
        ]
    }

    fn assert_program_constant_controls(
        captured: &FixturePremiseData<'_>,
        workload: ProgramInputs,
    ) {
        for (premise, slot) in program_constant_slots() {
            let mut constants = captured.constants.clone();
            let original = slot(&mut constants).take().unwrap();
            assert_eq!(
                approved_program_effects(&constants, &captured.binding.caps, workload),
                Err(EffectRefusal::Premise(Refusal::MissingNumeric(premise))),
            );
            *slot(&mut constants) = Some(original.checked_add(1).unwrap());
            assert_eq!(
                approved_program_effects(&constants, &captured.binding.caps, workload),
                Err(EffectRefusal::Premise(Refusal::NumericChanged(premise))),
            );
        }
    }

    fn assert_program_cap_controls(captured: &FixturePremiseData<'_>, workload: ProgramInputs) {
        let edits: [fn(&mut Caps); 7] = [
            |c| c.bytes ^= 1,
            |c| c.nodes ^= 1,
            |c| c.depth ^= 1,
            |c| c.hostname_bytes ^= 1,
            |c| c.nfa_bytes ^= 1,
            |c| c.hybrid_bytes ^= 1,
            |c| c.pool ^= 1,
        ];
        for edit in edits {
            let mut caps = captured.binding.caps.clone();
            edit(&mut caps);
            assert_ne!(caps, captured.binding.caps);
            assert_eq!(
                approved_program_effects(&captured.constants, &caps, workload),
                Err(EffectRefusal::Premise(Refusal::Cap)),
            );
        }
    }

    fn assert_approved_program_zero_and_identity() {
        let captured = packet();
        let zero = ProgramInputs {
            search_calls: 0,
            searched_bytes: 0,
            cache_histories: 0,
            ..input()
        };
        assert_eq!(
            approved_program_effects(&captured.constants, &captured.binding.caps, zero),
            Ok(literal_program_effects([0; 6], 0)),
        );
        for workload in [zero, input()] {
            assert_program_constant_controls(&captured, workload);
            assert_program_cap_controls(&captured, workload);
        }
        for dimensions in [
            ProgramInputs {
                peak_bytes: u64::MAX,
                ..zero
            },
            ProgramInputs {
                map_buckets: u64::MAX,
                ..zero
            },
            ProgramInputs {
                nfa_states: u64::MAX,
                ..zero
            },
            ProgramInputs {
                branch_frames: u64::MAX,
                ..zero
            },
        ] {
            assert_eq!(
                approved_program_effects(&captured.constants, &captured.binding.caps, dimensions),
                Err(EffectRefusal::Overflow),
                "per-history and per-step bounds precede a zero population",
            );
        }
    }

    fn assert_inline_program_effects() {
        let captured = packet();
        for (heap, inline, complete, units) in [
            (11, 2, 13, [707, 6_095_576, 39, 169, 39, 2_590]),
            (11, 5, 16, [854, 6_292_352, 48, 256, 48, 2_590]),
            (13, 2, 15, [805, 6_226_760, 45, 225, 45, 2_590]),
        ] {
            let envelope = complete_cache_envelope(heap, Some(inline));
            assert_eq!(envelope, Ok(complete));
            let full = envelope.unwrap();
            let inputs = ProgramInputs {
                fresh_bytes: full,
                peak_bytes: full,
                ..input()
            };
            assert_eq!(
                approved_program_effects(&captured.constants, &captured.binding.caps, inputs),
                Ok(literal_program_effects(units, 2)),
            );
        }
    }

    fn assert_inline_program_refusals() {
        let captured = packet();
        let zero = ProgramInputs {
            search_calls: 0,
            searched_bytes: 0,
            cache_histories: 0,
            ..input()
        };
        assert_eq!(
            complete_cache_envelope(11, None),
            Err(EffectRefusal::Inputs)
        );
        let missing_inline = complete_cache_envelope(11, None).and_then(|full| {
            approved_program_effects(
                &captured.constants,
                &captured.binding.caps,
                ProgramInputs {
                    fresh_bytes: full,
                    peak_bytes: full,
                    ..zero
                },
            )
        });
        assert_eq!(missing_inline, Err(EffectRefusal::Inputs));
        for (heap, inline) in [(usize::MAX, 1), (usize::MAX - 1, 2), (1, usize::MAX)] {
            assert_eq!(
                complete_cache_envelope(heap, Some(inline)),
                Err(EffectRefusal::Overflow),
            );
            let result = complete_cache_envelope(heap, Some(inline)).and_then(|full| {
                approved_program_effects(
                    &captured.constants,
                    &captured.binding.caps,
                    ProgramInputs {
                        fresh_bytes: full,
                        peak_bytes: full,
                        ..zero
                    },
                )
            });
            assert_eq!(result, Err(EffectRefusal::Overflow));
        }
    }

    fn helper_ledger(
        units: [u64; 7],
        iterator_visits: Option<u64>,
        map_visits: Option<u64>,
    ) -> WorkLedger {
        WorkLedger {
            source_visits: Some(units[0]),
            control_visits: Some(units[1]),
            scalar_comparisons: Some(units[2]),
            scanned_bytes: Some(units[3]),
            copied_bytes: Some(units[4]),
            construction_visits: Some(units[5]),
            cleanup_visits: Some(units[6]),
            iterator_visits,
            map_visits,
            ..WorkLedger::default()
        }
    }

    type HelperCase = (HelperOperation, Result<WorkLedger, EffectRefusal>);

    #[test]
    fn string_source_effects_pin_views_and_every_literal_alternative() {
        use StringHelper::{BorrowedView, LiteralComparison};
        let captured = packet();
        for (rows, expected) in [
            (
                vec![(vec![BorrowedView], 3)],
                [48, 0, 0, 0, 6_144, 768, 768],
            ),
            (
                vec![(vec![LiteralComparison { bytes: 0 }], 2)],
                [32, 8, 4, 0, 4_096, 512, 512],
            ),
            (
                vec![(vec![LiteralComparison { bytes: 3 }], 2)],
                [80, 20, 16, 24, 10_240, 1_280, 1_280],
            ),
            (
                vec![
                    (vec![LiteralComparison { bytes: 4 }], 1),
                    (vec![BorrowedView], 1),
                    (
                        vec![
                            LiteralComparison { bytes: 2 },
                            LiteralComparison { bytes: 5 },
                            LiteralComparison { bytes: 0 },
                        ],
                        1,
                    ),
                    (vec![LiteralComparison { bytes: 1 }], 1),
                ],
                [192, 44, 34, 48, 24_576, 3_072, 3_072],
            ),
            (vec![], [0; 7]),
        ] {
            let borrowed = rows
                .iter()
                .map(|(helpers, calls)| (helpers.as_slice(), *calls))
                .collect::<Vec<_>>();
            assert_eq!(
                r1_source_effects(&captured.constants, &borrowed),
                Ok(helper_ledger(expected, None, None))
            );
        }
    }

    #[test]
    fn string_source_effects_refuse_constants_and_overflow_before_zero_population() {
        let captured = packet();
        for calls in [0, 2] {
            let mut missing = packet();
            missing.constants.helpers.r1_compare_base[0] = None;
            assert_eq!(
                r1_source_effects(
                    &missing.constants,
                    &[(&[StringHelper::LiteralComparison { bytes: 3 }], calls)]
                ),
                Err(EffectRefusal::Premise(Refusal::MissingNumeric(Premise::R1)))
            );
            let mut changed = packet();
            changed.constants.helpers.r1_compare_per_byte[3] = Some(5);
            assert_eq!(
                r1_source_effects(
                    &changed.constants,
                    &[(&[StringHelper::LiteralComparison { bytes: 3 }], calls)]
                ),
                Err(EffectRefusal::Premise(Refusal::NumericChanged(Premise::R1)))
            );
        }
        assert_eq!(
            r1_source_effects(
                &captured.constants,
                &[(&[StringHelper::LiteralComparison { bytes: u64::MAX }], 0)]
            ),
            Err(EffectRefusal::Overflow)
        );
        let each = [(&[StringHelper::BorrowedView][..], 5_000_000_000_000_000)];
        assert_eq!(
            r1_source_effects(&captured.constants, &each)
                .unwrap()
                .copied_bytes,
            Some(10_240_000_000_000_000_000)
        );
        assert_eq!(
            r1_source_effects(&captured.constants, &[each[0], each[0]]),
            Err(EffectRefusal::Overflow)
        );
        let alternatives = [StringHelper::LiteralComparison {
            bytes: 10_000_000_000_000_000,
        }; 2];
        assert_eq!(
            r1_source_effects(&captured.constants, &[(&alternatives[..1], 0)]),
            Ok(helper_ledger([0; 7], None, None)),
        );
        assert_eq!(
            r1_source_effects(&captured.constants, &[(&alternatives, 0)]),
            Err(EffectRefusal::Overflow),
            "the complete source-site lift must fit before a zero population is applied",
        );
    }

    #[test]
    fn numeric_source_effects_scale_each_approved_family_and_keep_other_units_unknown() {
        let captured = packet();
        for (rows, expected) in [
            (
                vec![(NumericHelper::Compare, 3)],
                [192, 96, 96, 0, 24_576, 3_072, 3_072],
            ),
            (
                vec![(NumericHelper::Draft4Integer, 2)],
                [2_960, 808, 584, 896, 379_248, 47_616, 47_616],
            ),
            (
                vec![
                    (NumericHelper::Compare, 3),
                    (NumericHelper::Draft4Integer, 2),
                ],
                [3_152, 904, 680, 896, 403_824, 50_688, 50_688],
            ),
            (
                vec![
                    (NumericHelper::Compare, 0),
                    (NumericHelper::Draft4Integer, 0),
                ],
                [0; 7],
            ),
            (vec![], [0; 7]),
        ] {
            assert_eq!(
                n1_source_effects(&captured.constants, &rows),
                Ok(helper_ledger(expected, None, None))
            );
        }
    }

    #[test]
    fn numeric_source_effects_refuse_missing_changed_and_overflowing_inputs() {
        let captured = packet();
        for calls in [0, 2] {
            let mut missing = packet();
            missing.constants.helpers.n1_integer_classification[3] = None;
            assert_eq!(
                n1_source_effects(&missing.constants, &[(NumericHelper::Draft4Integer, calls)]),
                Err(EffectRefusal::Premise(Refusal::MissingNumeric(Premise::N1)))
            );
            let mut changed = packet();
            changed.constants.helpers.n1_number_compare[0] = Some(65);
            assert_eq!(
                n1_source_effects(&changed.constants, &[(NumericHelper::Compare, calls)]),
                Err(EffectRefusal::Premise(Refusal::NumericChanged(Premise::N1)))
            );
        }
        for helper in [NumericHelper::Compare, NumericHelper::Draft4Integer] {
            assert_eq!(
                n1_source_effects(&captured.constants, &[(helper, u64::MAX)]),
                Err(EffectRefusal::Overflow)
            );
        }
        let each = [(NumericHelper::Draft4Integer, 60_000_000_000_000)];
        assert_eq!(
            n1_source_effects(&captured.constants, &each)
                .unwrap()
                .copied_bytes,
            Some(11_377_440_000_000_000_000)
        );
        assert_eq!(
            n1_source_effects(&captured.constants, &[each[0], each[0]]),
            Err(EffectRefusal::Overflow)
        );
    }

    type AccessorConstantsSlot = fn(&mut RequiredConstants) -> &mut [Option<u64>; 7];

    fn assert_accessor_source_literals() {
        let captured = packet();
        for (sites, expected) in [
            (
                vec![(AccessorHelper::Fixed, 3)],
                [48, 6, 6, 0, 6_144, 768, 768],
            ),
            (
                vec![(AccessorHelper::OptionShell, 3)],
                [48, 6, 6, 0, 6_144, 768, 768],
            ),
            (
                vec![(AccessorHelper::Fixed, 1), (AccessorHelper::OptionShell, 2)],
                [48, 6, 6, 0, 6_144, 768, 768],
            ),
            (
                vec![(AccessorHelper::Fixed, 3), (AccessorHelper::OptionShell, 3)],
                [96, 12, 12, 0, 12_288, 1_536, 1_536],
            ),
            (
                vec![(AccessorHelper::Fixed, 0), (AccessorHelper::OptionShell, 0)],
                [0; 7],
            ),
            (vec![], [0; 7]),
        ] {
            assert_eq!(
                a1_source_effects(&captured.constants, &sites),
                Ok(helper_ledger(expected, None, None)),
            );
        }
    }

    fn assert_accessor_source_constants() {
        let captured = packet();
        let families: [(AccessorHelper, AccessorConstantsSlot); 2] = [
            (AccessorHelper::Fixed, |c| &mut c.helpers.a1_accessor),
            (AccessorHelper::OptionShell, |c| {
                &mut c.helpers.a1_option_map
            }),
        ];
        for (helper, slot) in families {
            for index in 0..7 {
                for invocations in [0, 3] {
                    let mut constants = captured.constants.clone();
                    let original = slot(&mut constants)[index].take().unwrap();
                    assert_eq!(
                        a1_source_effects(&constants, &[(helper, invocations)]),
                        Err(EffectRefusal::Premise(Refusal::MissingNumeric(Premise::A1))),
                    );
                    assert_eq!(
                        a1_source_effects(&constants, &[]),
                        Err(EffectRefusal::Premise(Refusal::MissingNumeric(Premise::A1))),
                    );
                    slot(&mut constants)[index] = Some(original.checked_add(1).unwrap());
                    assert_eq!(
                        a1_source_effects(&constants, &[(helper, invocations)]),
                        Err(EffectRefusal::Premise(Refusal::NumericChanged(Premise::A1))),
                    );
                    assert_eq!(
                        a1_source_effects(&constants, &[]),
                        Err(EffectRefusal::Premise(Refusal::NumericChanged(Premise::A1))),
                    );
                }
            }
        }
    }

    fn assert_accessor_source_overflow() {
        let captured = packet();
        for helper in [AccessorHelper::Fixed, AccessorHelper::OptionShell] {
            assert_eq!(
                a1_source_effects(&captured.constants, &[(helper, u64::MAX)]),
                Err(EffectRefusal::Overflow),
            );
            let alone =
                a1_source_effects(&captured.constants, &[(helper, 5_000_000_000_000_000)]).unwrap();
            assert_eq!(alone.copied_bytes, Some(10_240_000_000_000_000_000));
        }
        assert_eq!(
            a1_source_effects(
                &captured.constants,
                &[
                    (AccessorHelper::Fixed, 5_000_000_000_000_000),
                    (AccessorHelper::OptionShell, 5_000_000_000_000_000),
                ],
            ),
            Err(EffectRefusal::Overflow),
            "each whole row fits independently; only the aggregate copied bytes overflow",
        );
    }

    fn helper_row(operation: HelperOperation, units: [u64; 7]) -> HelperCase {
        (operation, Ok(helper_ledger(units, None, None)))
    }

    fn helper_traversal(
        operation: HelperOperation,
        units: [u64; 7],
        advances: u64,
        map_visits: u64,
    ) -> HelperCase {
        (
            operation,
            Ok(helper_ledger(units, Some(advances), Some(map_visits))),
        )
    }

    fn helper_cases() -> Vec<HelperCase> {
        vec![
            helper_row(HelperOperation::A1Accessor, [16, 2, 2, 0, 2_048, 256, 256]),
            helper_row(HelperOperation::A1OptionMap, [16, 2, 2, 0, 2_048, 256, 256]),
            helper_row(HelperOperation::R1StrView, [16, 0, 0, 0, 2_048, 256, 256]),
            helper_row(
                HelperOperation::R1Compare {
                    receiver_bytes: 3,
                    literal_bytes: 5,
                },
                [40, 10, 8, 12, 5_120, 640, 640],
            ),
            helper_row(
                HelperOperation::R1Compare {
                    receiver_bytes: 0,
                    literal_bytes: 0,
                },
                [16, 4, 2, 0, 2_048, 256, 256],
            ),
            helper_traversal(
                HelperOperation::I1Slice {
                    traversals: 1,
                    successful_advances: 0,
                    terminal_advances: 0,
                },
                [128, 64, 64, 0, 0x4000, 2_048, 2_048],
                0,
                0,
            ),
            helper_traversal(
                HelperOperation::I1BTreeMap {
                    traversals: 1,
                    successful_advances: 3,
                    terminal_advances: 1,
                },
                [384, 192, 192, 0, 1_247_232, 15_504, 15_504],
                4,
                585,
            ),
            helper_traversal(
                HelperOperation::I1BTreeMap {
                    traversals: 1,
                    successful_advances: 3,
                    terminal_advances: 0,
                },
                [320, 160, 160, 0, 1_239_040, 14_480, 14_480],
                3,
                585,
            ),
            helper_traversal(
                HelperOperation::I1BTreeMap {
                    traversals: 2,
                    successful_advances: 5,
                    terminal_advances: 2,
                },
                [704, 352, 352, 0, 2_086_912, 26_864, 26_864],
                7,
                975,
            ),
            helper_row(
                HelperOperation::N1NumberCompare,
                [64, 32, 32, 0, 8_192, 1_024, 1_024],
            ),
            helper_row(
                HelperOperation::N1IntegerClassification,
                [1_480, 404, 292, 448, 189_624, 23_808, 23_808],
            ),
            (
                HelperOperation::I1Slice {
                    traversals: 1,
                    successful_advances: u64::MAX,
                    terminal_advances: 1,
                },
                Err(EffectRefusal::Overflow),
            ),
            (
                HelperOperation::R1Compare {
                    receiver_bytes: u64::MAX,
                    literal_bytes: u64::MAX,
                },
                Err(EffectRefusal::Overflow),
            ),
        ]
    }

    #[test]
    fn approved_whole_helper_rows_preserve_each_unit_and_boundary() {
        let packet = packet();
        let binding = binding();
        assert_eq!(
            validate_fixture(&packet, &binding),
            Ok(Qualification::Unqualified)
        );
        let cases = helper_cases();
        let actual = cases
            .iter()
            .map(|(operation, _)| whole_helper_effect(&packet.constants, *operation))
            .collect::<Vec<_>>();
        let expected = cases
            .into_iter()
            .map(|(_, result)| result)
            .collect::<Vec<_>>();
        assert_eq!(actual, expected);
        assert_accessor_source_literals();
        assert_accessor_source_constants();
        assert_accessor_source_overflow();
    }

    fn assert_shared_j1_map_events() {
        for (nodes, invocations, expected) in [
            (0, 0, Some(0)),
            (0, 1, Some(2)),
            (3, 5, Some(40)),
            (7, 2, Some(32)),
            (u64::MAX, 0, None),
            (0, u64::MAX, None),
        ] {
            assert_eq!(j1_map_visits_upper(nodes, invocations), expected);
        }
    }

    #[test]
    fn json_lookup_effects_lift_caps_before_population_and_preserve_unknown_units() {
        assert_shared_j1_map_events();
        let packet = packet();
        for (bytes, nodes, query, calls, visits, scans) in [
            (0, 0, 5, 1, 2, 0),
            (0, 0, 7, 1, 2, 0),
            (3, 1, 2, 1, 4, 10),
            (7, 2, 5, 1, 6, 34),
            (7, 1, 5, 1, 4, 24),
            (8, 2, 5, 1, 6, 36),
            (7, 2, 6, 1, 6, 38),
            (7, 3, 5, 2, 16, 88),
            (11, 3, 5, 2, 16, 104),
            (7, 4, 5, 2, 20, 108),
            (7, 3, 1, 2, 16, 40),
            (7, 3, 5, 0, 0, 0),
        ] {
            let actual =
                j1_source_effects(&packet.constants, bytes, nodes, &[(query, calls)]).unwrap();
            assert_eq!(
                actual.components(),
                [
                    None,
                    None,
                    None,
                    Some(visits),
                    None,
                    None,
                    Some(scans),
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                ]
            );
        }
        let two = j1_source_effects(&packet.constants, 7, 3, &[(5, 2), (1, 3)]).unwrap();
        assert_eq!(two.map_visits, Some(40));
        assert_eq!(two.scanned_bytes, Some(148));
        for calls in [0, 1] {
            assert_eq!(
                j1_source_effects(&packet.constants, u64::MAX, 3, &[(5, calls)]),
                Err(EffectRefusal::Overflow)
            );
            assert_eq!(
                j1_source_effects(&packet.constants, 7, u64::MAX, &[(0, calls)]),
                Err(EffectRefusal::Overflow)
            );
        }
    }

    #[test]
    fn json_lookup_constants_refuse_before_zero_population() {
        let original = packet();
        for calls in [0, 1] {
            for index in 0..3 {
                let mut missing = original.clone();
                assert_eq!(missing.constants.helpers.j1_lookup[index], Some(2));
                missing.constants.helpers.j1_lookup[index] = None;
                assert_eq!(
                    j1_source_effects(&missing.constants, 7, 3, &[(5, calls)]),
                    Err(EffectRefusal::Premise(Refusal::MissingNumeric(Premise::J1)))
                );
                let mut changed = original.clone();
                changed.constants.helpers.j1_lookup[index] = Some(3);
                assert_eq!(
                    j1_source_effects(&changed.constants, 7, 3, &[(5, calls)]),
                    Err(EffectRefusal::Premise(Refusal::NumericChanged(Premise::J1)))
                );
            }
        }
        let empty = j1_source_effects(&original.constants, 7, 3, &[]).unwrap();
        assert_eq!(empty.map_visits, Some(0));
        assert_eq!(empty.scanned_bytes, Some(0));
        assert_eq!(empty.equality_visits, None);
        for inputs in [vec![(0, u64::MAX)], vec![(0, 1), (0, u64::MAX)]] {
            assert_eq!(
                j1_source_effects(&original.constants, 0, 0, &inputs),
                Err(EffectRefusal::Overflow)
            );
        }
    }

    #[test]
    fn source_iterator_rows_aggregate_each_bound_once() {
        use crate::schema_validation::work::partition::IteratorCollection;

        let packet = packet();
        let inputs = [
            (IteratorCollection::Array, 1, 3),
            (IteratorCollection::Map, 2, 5),
        ];
        let actual = match i1_source_effects(&packet.constants, &inputs) {
            Ok(ledger) => ledger,
            Err(error) => panic!("valid source iterator rows must aggregate: {error:?}"),
        };
        assert_eq!(
            actual.components(),
            [
                Some(1_088),
                Some(544),
                Some(11),
                Some(975),
                None,
                Some(544),
                Some(0),
                Some(3_334_144),
                None,
                None,
                Some(42_368),
                None,
                Some(42_368),
                None,
            ]
        );
        assert_eq!(
            i1_source_effects(&packet.constants, &[]),
            Err(EffectRefusal::Inputs)
        );
        assert_eq!(
            whole_helper_effect(
                &packet.constants,
                HelperOperation::I1Slice {
                    traversals: 1,
                    successful_advances: 0,
                    terminal_advances: 2,
                }
            ),
            Err(EffectRefusal::Inputs)
        );
    }

    #[test]
    fn program_effects_keep_units_and_intermediate_owners_disjoint() {
        let packet = packet();
        let binding = binding();
        assert_eq!(
            validate_fixture(&packet, &binding).as_ref().map(|_| ()),
            Ok(())
        );
        let result = program_effects(&packet, &binding, input());
        assert_eq!(result.as_ref().map(|_| ()), Ok(()));
        let effect = result.unwrap();
        assert_eq!(effect.ledger.search_transitions, Some(2_590));
        assert_eq!(effect.ledger.map_visits, Some(609));
        assert_eq!(effect.ledger.scanned_bytes, Some(5_964_392));
        assert_eq!(effect.ledger.construction_visits, Some(29));
        assert_eq!(effect.ledger.cleanup_visits, Some(33));
        assert_eq!(effect.ledger.relocated_bytes, Some(121));
        assert_eq!(effect.seed_entries, 2);
        assert_eq!(effect.ledger.source_visits, None);
        assert_eq!(effect.ledger.copied_bytes, None);
        assert_eq!(
            effect.ledger.components(),
            [
                None,
                None,
                None,
                Some(609),
                None,
                None,
                Some(5_964_392),
                None,
                None,
                None,
                Some(29),
                Some(121),
                Some(33),
                Some(2_590),
            ]
        );
        assert_inline_program_effects();
        assert_eq!(
            approved_program_effects(&packet.constants, &packet.binding.caps, input()),
            Ok(literal_program_effects(
                [609, 5_964_392, 29, 121, 33, 2_590],
                2
            )),
        );
    }

    #[test]
    fn search_steps_and_cache_histories_vary_independently() {
        let packet = packet();
        let binding = binding();
        let base_result = program_effects(&packet, &binding, input());
        assert_eq!(base_result.as_ref().map(|_| ()), Ok(()));
        let base = base_result.unwrap();
        let mut changed_searches = input();
        changed_searches.search_calls = 2;
        let searches = program_effects(&packet, &binding, changed_searches).unwrap();
        assert_eq!(searches.ledger.search_transitions, Some(3_626));
        assert_eq!(searches.ledger.map_visits, Some(637));
        assert_eq!(searches.ledger.scanned_bytes, Some(8_061_544));
        assert_eq!(searches.ledger.relocated_bytes, Some(121));
        assert_eq!(searches.seed_entries, 2);
        let mut changed_histories = input();
        changed_histories.cache_histories = 3;
        let histories = program_effects(&packet, &binding, changed_histories).unwrap();
        assert_eq!(
            histories.ledger.search_transitions,
            base.ledger.search_transitions
        );
        assert_eq!(histories.ledger.map_visits, Some(1_687));
        assert_eq!(histories.ledger.scanned_bytes, Some(7_407_416));
        assert_eq!(histories.ledger.construction_visits, Some(87));
        assert_eq!(histories.ledger.cleanup_visits, Some(99));
        assert_eq!(histories.ledger.relocated_bytes, Some(363));
        assert_eq!(histories.seed_entries, 6);
        let mut changed_states = input();
        changed_states.nfa_states = 3;
        let states = program_effects(&packet, &binding, changed_states).unwrap();
        assert_eq!(states.ledger.search_transitions, Some(3_880));
        let mut changed_branches = input();
        changed_branches.branch_frames = 4;
        let branches = program_effects(&packet, &binding, changed_branches).unwrap();
        assert_eq!(branches.ledger.search_transitions, Some(2_605));
        assert_approved_program_axes();
    }

    #[test]
    fn zero_work_still_requires_the_packet_and_per_history_bounds() {
        let mut packet = packet();
        let binding = binding();
        let mut zero = input();
        zero.search_calls = 0;
        zero.searched_bytes = 0;
        zero.cache_histories = 0;
        let empty = program_effects(&packet, &binding, zero);
        assert_eq!(empty.as_ref().map(|_| ()), Ok(()));
        assert_eq!(empty.unwrap().seed_entries, 0);
        assert_eq!(packet.constants.g_key_hash, Some(2));
        packet.constants.g_key_hash = None;
        assert_eq!(
            program_effects(&packet, &binding, zero),
            Err(EffectRefusal::Premise(Refusal::MissingNumeric(Premise::G)))
        );
        let complete_packet = super::super::tests::packet();
        zero.peak_bytes = u64::MAX;
        assert_eq!(
            program_effects(&complete_packet, &binding, zero),
            Err(EffectRefusal::Overflow)
        );
        assert_inline_program_refusals();
        assert_approved_program_zero_and_identity();
    }

    #[test]
    fn invalid_program_populations_and_each_overflow_refuse() {
        let packet = packet();
        let binding = binding();
        assert_eq!(
            program_effects(&packet, &binding, input())
                .as_ref()
                .map(|_| ()),
            Ok(())
        );
        for invalid in [
            ProgramInputs {
                nfa_states: 0,
                ..input()
            },
            ProgramInputs {
                map_buckets: 0,
                ..input()
            },
            ProgramInputs {
                fresh_bytes: 0,
                ..input()
            },
            ProgramInputs {
                fresh_bytes: 12,
                ..input()
            },
            ProgramInputs {
                cache_histories: 0,
                ..input()
            },
            ProgramInputs {
                searched_bytes: 0x0001_0001,
                ..input()
            },
        ] {
            assert_eq!(
                program_effects(&packet, &binding, invalid),
                Err(EffectRefusal::Inputs)
            );
            assert_eq!(
                approved_program_effects(&packet.constants, &packet.binding.caps, invalid),
                Err(EffectRefusal::Inputs),
            );
        }
        for overflow in [
            ProgramInputs {
                nfa_states: u64::MAX,
                ..input()
            },
            ProgramInputs {
                branch_frames: u64::MAX,
                ..input()
            },
            ProgramInputs {
                map_buckets: u64::MAX,
                ..input()
            },
            ProgramInputs {
                peak_bytes: u64::MAX,
                ..input()
            },
            ProgramInputs {
                cache_histories: u64::MAX,
                ..input()
            },
            ProgramInputs {
                search_calls: u64::MAX,
                ..input()
            },
        ] {
            assert_eq!(
                program_effects(&packet, &binding, overflow),
                Err(EffectRefusal::Overflow)
            );
            assert_eq!(
                approved_program_effects(&packet.constants, &packet.binding.caps, overflow),
                Err(EffectRefusal::Overflow),
            );
        }
    }

    #[test]
    fn scalar_effects_cover_only_reached_prechecked_operands() {
        assert_counter_prefix_bounds();
        let packet = packet();
        let binding = binding();
        let input = ScalarInputs {
            raw_utf8_bytes: 5,
            strings: 3,
            null_or_bool: 2,
            numbers: 4,
        };
        let scalar_result = scalar_effects(&packet, &binding, input);
        assert_eq!(scalar_result.as_ref().map(|_| ()), Ok(()));
        let result = scalar_result.unwrap();
        assert_eq!(result.source_visits, Some(694));
        assert_eq!(result.scanned_bytes, Some(694));
        assert_eq!(result.copied_bytes, Some(694));
        assert_eq!(result.map_visits, None);
        assert_eq!(result.search_transitions, None);
        assert_eq!(
            result.components(),
            [
                Some(694),
                None,
                None,
                None,
                None,
                None,
                Some(694),
                Some(694),
                None,
                None,
                None,
                None,
                None,
                None,
            ]
        );
        for changed in [
            ScalarInputs {
                raw_utf8_bytes: u64::MAX,
                ..input
            },
            ScalarInputs {
                strings: u64::MAX,
                ..input
            },
            ScalarInputs {
                null_or_bool: u64::MAX,
                ..input
            },
            ScalarInputs {
                numbers: u64::MAX,
                ..input
            },
        ] {
            assert_eq!(
                scalar_effects(&packet, &binding, changed),
                Err(EffectRefusal::Overflow)
            );
        }
        let empty = ScalarInputs {
            raw_utf8_bytes: 0,
            strings: 0,
            null_or_bool: 0,
            numbers: 0,
        };
        assert_eq!(
            scalar_effects(&packet, &binding, empty)
                .as_ref()
                .map(|_| ()),
            Ok(())
        );
        assert_eq!(packet.constants.s1_raw, Some(7));
        let mut missing = packet;
        missing.constants.s1_raw = None;
        assert_eq!(
            scalar_effects(&missing, &binding, empty),
            Err(EffectRefusal::Premise(Refusal::MissingNumeric(Premise::S1)))
        );
    }

    #[test]
    fn scalar_prefixes_include_refused_attempts_and_independent_input_axes() {
        let constants = RequiredConstants::reviewed();
        for (bytes, nodes, attempts, expected) in [
            (0, 0, 1, 0),
            (11, 0, 1, 77),
            (0, 3, 1, 504),
            (11, 3, 1, 581),
            (11, 3, 2, 1_162),
            (0x0001_0000, 4_096, 1, 1_146_880),
            (11, 3, 0, 0),
        ] {
            let work = scalar_prefix_effects(&constants, bytes, nodes, attempts).unwrap();
            assert_eq!(work.source_visits, Some(expected));
            assert_eq!(work.scanned_bytes, Some(expected));
            assert_eq!(work.copied_bytes, Some(expected));
            assert_eq!(work.components()[1..6], [None; 5]);
            assert_eq!(work.components()[8..], [None; 6]);
        }
        // A zero execution population cannot erase an invalid per-attempt
        // formula or a missing premise constant.
        for (bytes, nodes, attempts) in [(u64::MAX, 0, 0), (0, u64::MAX, 0), (11, 3, u64::MAX)] {
            assert_eq!(
                scalar_prefix_effects(&constants, bytes, nodes, attempts),
                Err(EffectRefusal::Overflow)
            );
        }
        let mut missing = constants;
        missing.s1_raw = None;
        assert_eq!(
            scalar_prefix_effects(&missing, 0, 0, 0),
            Err(EffectRefusal::Premise(Refusal::MissingNumeric(Premise::S1)))
        );
    }

    fn assert_counter_prefix_bounds() {
        let packet = packet();
        let binding = binding();
        for bits in [32, 64] {
            assert_eq!(
                counter_serialization_upper(&packet, &binding, bits),
                Ok(458_741)
            );
        }
        for (bytes, expected) in [(0, 160), (1, 160), (2, 160), (31, 206)] {
            let mut changed = packet.clone();
            let mut changed_binding = binding.clone();
            changed.binding.caps.bytes = bytes;
            changed_binding.caps.bytes = bytes;
            assert_eq!(
                counter_serialization_upper(&changed, &changed_binding, 64),
                Ok(expected)
            );
        }
        assert_eq!(
            counter_serialization_upper(&packet, &binding, 128),
            Err(EffectRefusal::Inputs)
        );
        let mut missing = packet.clone();
        missing.constants.s2_number = None;
        assert_eq!(
            counter_serialization_upper(&missing, &binding, 64),
            Err(EffectRefusal::Premise(Refusal::MissingNumeric(Premise::S2)))
        );
        let mut changed = packet.clone();
        changed.binding.caps.bytes = u64::MAX;
        let mut changed_binding = binding.clone();
        changed_binding.caps.bytes = u64::MAX;
        assert_eq!(
            counter_serialization_upper(&changed, &changed_binding, 64),
            Err(EffectRefusal::Overflow)
        );
    }

    #[test]
    fn uuid_length_guard_precedes_dispatch_and_parse_effects() {
        let packet = packet();
        let binding = binding();
        let accepted_result = uuid_effects(&packet, &binding, 36, 3);
        assert_eq!(accepted_result.as_ref().map(|_| ()), Ok(()));
        let accepted = accepted_result.unwrap();
        assert_eq!(accepted.scalar_comparisons, Some(3));
        assert_eq!(accepted.scanned_bytes, Some(216));
        assert_eq!(accepted.copied_bytes, Some(48));
        assert_eq!(accepted.source_visits, Some(3));
        assert_eq!(accepted.construction_visits, Some(3));
        assert_eq!(
            accepted.components(),
            [
                Some(3),
                None,
                None,
                None,
                None,
                Some(3),
                Some(216),
                Some(48),
                None,
                None,
                Some(3),
                None,
                None,
                None,
            ]
        );
        for length in [0, 35, 37, u64::MAX] {
            let wrong = uuid_effects(&packet, &binding, length, 3).unwrap();
            assert_eq!(wrong.scalar_comparisons, Some(3));
            assert_eq!(wrong.scanned_bytes, Some(0));
            assert_eq!(wrong.copied_bytes, Some(0));
            assert_eq!(wrong.source_visits, Some(0));
            assert_eq!(wrong.construction_visits, Some(0));
            assert_eq!(
                wrong.components(),
                [
                    Some(0),
                    None,
                    None,
                    None,
                    None,
                    Some(3),
                    Some(0),
                    Some(0),
                    None,
                    None,
                    Some(0),
                    None,
                    None,
                    None,
                ]
            );
        }
        assert_eq!(
            uuid_effects(&packet, &binding, 36, u64::MAX),
            Err(EffectRefusal::Overflow)
        );
        assert_eq!(
            uuid_effects(&packet, &binding, 35, 0).as_ref().map(|_| ()),
            Ok(())
        );
        assert_eq!(packet.constants.u1_scanned, Some(72));
        let mut missing = packet;
        missing.constants.u1_scanned = None;
        assert_eq!(
            uuid_effects(&missing, &binding, 35, 0),
            Err(EffectRefusal::Premise(Refusal::MissingNumeric(Premise::U1)))
        );
    }
}
