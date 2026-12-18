//! Conditional arithmetic for spec 7.2.5's seven coordinator families.
//! Numeric DATA only: no source, type/Drop, backend, layout or ownership authority.
//! Layout operands are symbolic; test literals qualify no native or guest target.
//! Callback bodies/environments, allocator bodies and original/final owners stay
//! separate. T applies once to disjoint complete representations, not their fields.

use super::{RequiredConstants, WorkLedger};
use crate::schema_heap_layout::{LayoutError, NativeField, private_struct_slot_bound};

// The existing approved T cap, shared by numeric and symbolic consumers.
pub(super) const MAX_TRANSFER_HANDOFFS: u64 = 4;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Refusal {
    Constants,
    MissingLayout,
    Inputs,
    Overflow,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Shell {
    Primitive,
    OptionResult,
    Readiness,
    Input,
    UuidView,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct Transfer {
    pub stride: Option<u64>,
    pub handoffs: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct NodeOperands {
    pub parent: Option<NativeField>,
    pub u16_field: Option<NativeField>,
    pub key: Option<NativeField>,
    pub value: Option<NativeField>,
    pub edge: Option<NativeField>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct NodeBound {
    pub leaf: NativeField,
    pub internal: NativeField,
    pub node_bytes: u64,
    pub new_requested_bytes: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum VectorChange {
    Reserve,
    Shrink,
    Reset,
    Replace,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct VectorInput<'a> {
    pub initial_len: u64,
    pub initial_capacity: u64,
    pub pushes: u64,
    pub stride: Option<u64>,
    pub intervening: &'a [VectorChange],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct VectorBound {
    pub capacity_upper: u64,
    pub growths_upper: u64,
    pub new_requested_bytes: u64,
    pub including_incoming_bytes: u64,
    pub peak_backing_bytes: u64,
    pub relocated_bytes: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Reporting<'a> {
    Clone {
        key_bytes: u64,
        calls: u64,
    },
    Entry {
        key_bytes: u64,
        node_bytes: Option<u64>,
        calls: u64,
    },
    Message {
        bytes: u64,
        calls: u64,
    },
    Push {
        history: VectorInput<'a>,
        transfers: &'a [Transfer],
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct RetainInput {
    pub length: u64,
    pub predicates: u64,
    pub guard: u64,
    pub moved: u64,
    pub unwind: u64,
    pub stride: Option<u64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum RetirementShell {
    Scalar,
    Struct { fields: u64 },
    Tag,
    Vector { elements: u64, allocated: bool },
    String { allocated: bool },
    BoxedStr { allocated: bool },
    Boxed { allocated: bool },
    Map { entries: u64, nodes: u64 },
}

pub(super) fn shell(
    constants: &RequiredConstants,
    kind: Shell,
    calls: u64,
    transfers: &[Transfer],
) -> Result<WorkLedger, Refusal> {
    let base = table_units(constants, kind)?;
    let per_call = match kind {
        Shell::Primitive | Shell::Readiness => {
            if !transfers.is_empty() {
                return Err(Refusal::Inputs);
            }
            base
        }
        Shell::OptionResult | Shell::Input | Shell::UuidView => {
            if transfers.is_empty() {
                return Err(Refusal::MissingLayout);
            }
            add_units(base, transfer_units(transfers)?)?
        }
    };
    Ok(ledger(scale_units(per_call, calls)?, None, None))
}

// Only the frozen H/E base terms. Payload transfers and callback creation,
// body, and retirement remain explicit operands at the source-owned caller.
pub(super) fn coordinator_bases(
    constants: &RequiredConstants,
    h_calls: u64,
    e_calls: u64,
) -> Result<WorkLedger, Refusal> {
    let h = table_units(constants, Shell::Primitive)?;
    let e = table_units(constants, Shell::OptionResult)?;
    Ok(ledger(
        add_units(scale_units(h, h_calls)?, scale_units(e, e_calls)?)?,
        None,
        None,
    ))
}

pub(super) fn uuid_prefix(
    constants: &RequiredConstants,
    bytes: u64,
    successful: u64,
    terminal: u64,
    calls: u64,
) -> Result<WorkLedger, Refusal> {
    let frame = table_units(constants, Shell::Primitive)?;
    let ascii = table_units(constants, Shell::OptionResult)?;
    if successful > bytes || terminal > 1 || (terminal == 1 && successful != bytes) {
        return Err(Refusal::Inputs);
    }
    let advances = add(successful, terminal)?;
    let prefix = add_units(
        scale_units(frame, add(2, advances)?)?,
        scale_units(ascii, successful)?,
    )?;
    let scanned = add_units(prefix, [0, 0, 0, successful, 0, 0, 0])?;
    Ok(ledger(
        scale_units(scanned, calls)?,
        Some(multiply(advances, calls)?),
        None,
    ))
}

pub(super) fn reporting(
    constants: &RequiredConstants,
    operation: Reporting<'_>,
) -> Result<WorkLedger, Refusal> {
    let h = table_units(constants, Shell::Primitive)?;
    let (units, relocated) = match operation {
        Reporting::Clone { key_bytes, calls } => {
            let per_call = scale_units(h, add(1, key_bytes)?)?;
            (scale_units(per_call, calls)?, None)
        }
        Reporting::Entry {
            key_bytes,
            node_bytes,
            calls,
        } => {
            let node = layout_bytes(node_bytes)?;
            let base = scale_units(h, multiply(0x1000, add(1, key_bytes)?)?)?;
            let extra = [
                0,
                0,
                0,
                multiply(2_860, key_bytes)?,
                multiply(0x1000, node)?,
                0,
                0,
            ];
            (scale_units(add_units(base, extra)?, calls)?, None)
        }
        Reporting::Message { bytes, calls } => {
            if !matches!(bytes, 25 | 30 | 42) {
                return Err(Refusal::Inputs);
            }
            let per_call = scale_units(h, add(1, bytes)?)?;
            (scale_units(per_call, calls)?, None)
        }
        Reporting::Push { history, transfers } => {
            let generations = vector_history(history)?;
            if transfers.is_empty() {
                return Err(Refusal::MissingLayout);
            }
            let moved = scale_units(transfer_units(transfers)?, history.pushes)?;
            let driver = scale_units(h, multiply(2, history.pushes)?)?;
            (add_units(driver, moved)?, Some(generations.relocated_bytes))
        }
    };
    Ok(ledger(units, None, relocated))
}

// The same symbolic field-slot composer as the existing layout owner. No
// native size_of/align_of value is manufactured or forwarded to a guest.
pub(super) fn node_bound(operands: NodeOperands) -> Result<NodeBound, Refusal> {
    let parent = required_field(operands.parent)?;
    let u16_field = required_field(operands.u16_field)?;
    let key = required_field(operands.key)?;
    let value = required_field(operands.value)?;
    let edge = required_field(operands.edge)?;
    let leaf = private_struct_slot_bound(&[
        parent,
        u16_field,
        u16_field,
        array_field(key, 11)?,
        array_field(value, 11)?,
    ])
    .map_err(layout_error)?;
    let internal =
        private_struct_slot_bound(&[leaf, array_field(edge, 12)?]).map_err(layout_error)?;
    let node_bytes =
        u64::try_from(leaf.bytes.max(internal.bytes)).map_err(|_error| Refusal::Overflow)?;
    Ok(NodeBound {
        leaf,
        internal,
        node_bytes,
        new_requested_bytes: multiply(66, node_bytes)?,
    })
}

pub(super) fn vector_history(input: VectorInput<'_>) -> Result<VectorBound, Refusal> {
    let stride = layout_bytes(input.stride)?;
    if input.initial_len > input.initial_capacity || !input.intervening.is_empty() {
        return Err(Refusal::Inputs);
    }
    let reached = add(input.initial_len, input.pushes)?;
    let capacity_upper = input.initial_capacity.max(8).max(multiply(2, reached)?);
    let incoming = multiply(input.initial_capacity, stride)?;
    if reached <= input.initial_capacity {
        return Ok(VectorBound {
            capacity_upper,
            growths_upper: 0,
            new_requested_bytes: 0,
            including_incoming_bytes: incoming,
            peak_backing_bytes: incoming,
            relocated_bytes: 0,
        });
    }
    let new_requested_bytes = multiply(multiply(2, capacity_upper)?, stride)?;
    Ok(VectorBound {
        capacity_upper,
        growths_upper: input.pushes.min(65),
        new_requested_bytes,
        including_incoming_bytes: add(incoming, new_requested_bytes)?,
        peak_backing_bytes: new_requested_bytes,
        relocated_bytes: multiply(capacity_upper, stride)?,
    })
}

pub(super) fn retain(
    constants: &RequiredConstants,
    input: RetainInput,
) -> Result<WorkLedger, Refusal> {
    let h = table_units(constants, Shell::Primitive)?;
    let stride = layout_bytes(input.stride)?;
    if input.predicates > input.length
        || input.guard > 1
        || input.moved > input.length
        || input.unwind > input.length
    {
        return Err(Refusal::Inputs);
    }
    let moves = add(input.moved, input.unwind)?;
    let k = add(add(add(2, input.predicates)?, input.guard)?, moves)?;
    let movement = [0, 0, 0, 0, multiply(moves, stride)?, moves, 0];
    Ok(ledger(
        add_units(scale_units(h, k)?, movement)?,
        None,
        Some(0),
    ))
}

// Child effects are supplied by their existing owner/type graph. This is the
// sole additive shell composer, not another source reader or whole-owner price.
pub(super) fn retirement(
    constants: &RequiredConstants,
    kind: RetirementShell,
    children: &[WorkLedger],
) -> Result<WorkLedger, Refusal> {
    let h = table_units(constants, Shell::Primitive)?;
    let k = match kind {
        RetirementShell::Scalar | RetirementShell::Tag => 1,
        RetirementShell::Struct { fields } => add(1, fields)?,
        RetirementShell::Vector {
            elements,
            allocated,
        } => add(add(2, elements)?, u64::from(allocated))?,
        RetirementShell::String { allocated }
        | RetirementShell::BoxedStr { allocated }
        | RetirementShell::Boxed { allocated } => add(1, u64::from(allocated))?,
        RetirementShell::Map { entries, nodes } => {
            add(add(2, multiply(2, entries)?)?, multiply(3, nodes)?)?
        }
    };
    let mut units = scale_units(h, k)?;
    for child in children {
        units = add_units(units, child_units(child)?)?;
    }
    Ok(ledger(units, None, None))
}

fn table_units(constants: &RequiredConstants, kind: Shell) -> Result<[u64; 7], Refusal> {
    super::check_constants(constants).map_err(|_error| Refusal::Constants)?;
    let coefficients = match kind {
        Shell::Primitive | Shell::Readiness | Shell::Input | Shell::UuidView => {
            constants.h_coefficients
        }
        Shell::OptionResult => constants.e_coefficients,
    };
    let mut units = [0; 7];
    for (target, coefficient) in units.iter_mut().zip(coefficients) {
        *target = coefficient.ok_or(Refusal::Constants)?;
    }
    Ok(units)
}

pub(super) fn representation_transfers(transfers: &[Transfer]) -> Result<WorkLedger, Refusal> {
    if transfers.is_empty() {
        return Err(Refusal::MissingLayout);
    }
    transfer_units(transfers).map(|units| ledger(units, None, None))
}

fn transfer_units(transfers: &[Transfer]) -> Result<[u64; 7], Refusal> {
    let mut copied = 0;
    let mut initialized = 0;
    for transfer in transfers {
        let stride = layout_bytes(transfer.stride)?;
        if transfer.handoffs > MAX_TRANSFER_HANDOFFS {
            return Err(Refusal::Inputs);
        }
        copied = add(copied, multiply(stride, transfer.handoffs)?)?;
        initialized = add(initialized, transfer.handoffs)?;
    }
    Ok([0, 0, 0, 0, copied, initialized, 0])
}

fn child_units(child: &WorkLedger) -> Result<[u64; 7], Refusal> {
    let [
        Some(source),
        Some(control),
        None,
        None,
        None,
        Some(scalar),
        Some(scanned),
        Some(copied),
        None,
        None,
        Some(constructed),
        None,
        Some(cleaned),
        None,
    ] = child.components()
    else {
        return Err(Refusal::Inputs);
    };
    Ok([
        source,
        control,
        scalar,
        scanned,
        copied,
        constructed,
        cleaned,
    ])
}

fn ledger(
    units: [u64; 7],
    iterator_visits: Option<u64>,
    relocated_bytes: Option<u64>,
) -> WorkLedger {
    let [
        source,
        control,
        scalar,
        scanned,
        copied,
        constructed,
        cleaned,
    ] = units;
    WorkLedger {
        source_visits: Some(source),
        control_visits: Some(control),
        scalar_comparisons: Some(scalar),
        scanned_bytes: Some(scanned),
        copied_bytes: Some(copied),
        construction_visits: Some(constructed),
        cleanup_visits: Some(cleaned),
        iterator_visits,
        relocated_bytes,
        ..WorkLedger::default()
    }
}

fn add_units(mut left: [u64; 7], right: [u64; 7]) -> Result<[u64; 7], Refusal> {
    for (target, value) in left.iter_mut().zip(right) {
        *target = add(*target, value)?;
    }
    Ok(left)
}

fn scale_units(mut units: [u64; 7], factor: u64) -> Result<[u64; 7], Refusal> {
    for unit in &mut units {
        *unit = multiply(*unit, factor)?;
    }
    Ok(units)
}

fn layout_bytes(bytes: Option<u64>) -> Result<u64, Refusal> {
    let value = bytes.ok_or(Refusal::MissingLayout)?;
    if value == 0 {
        return Err(Refusal::Inputs);
    }
    Ok(value)
}

fn required_field(field: Option<NativeField>) -> Result<NativeField, Refusal> {
    let value = field.ok_or(Refusal::MissingLayout)?;
    value.validate().map_err(layout_error)?;
    Ok(value)
}

fn array_field(field: NativeField, count: usize) -> Result<NativeField, Refusal> {
    Ok(NativeField {
        bytes: field.bytes.checked_mul(count).ok_or(Refusal::Overflow)?,
        alignment: field.alignment,
    })
}

fn layout_error(error: LayoutError) -> Refusal {
    match error {
        LayoutError::Shape => Refusal::Inputs,
        LayoutError::Arithmetic => Refusal::Overflow,
    }
}

fn add(left: u64, right: u64) -> Result<u64, Refusal> {
    left.checked_add(right).ok_or(Refusal::Overflow)
}

fn multiply(left: u64, right: u64) -> Result<u64, Refusal> {
    left.checked_mul(right).ok_or(Refusal::Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::slice::from_ref;

    #[test]
    fn representation_only_transfers_add_no_helper_shell() {
        assert_effect(
            representation_transfers(&[
                Transfer {
                    stride: Some(11),
                    handoffs: 3,
                },
                Transfer {
                    stride: Some(7),
                    handoffs: 1,
                },
            ]),
            [0, 0, 0, 0, 40, 4, 0],
            None,
            None,
        );
        assert_effect(
            representation_transfers(&[Transfer {
                stride: Some(11),
                handoffs: 0,
            }]),
            [0; 7],
            None,
            None,
        );
        assert_eq!(representation_transfers(&[]), Err(Refusal::MissingLayout));
        assert_eq!(
            representation_transfers(&[Transfer {
                stride: None,
                handoffs: 0
            }]),
            Err(Refusal::MissingLayout),
        );
        assert_eq!(
            representation_transfers(&[Transfer {
                stride: Some(0),
                handoffs: 1
            }]),
            Err(Refusal::Inputs),
        );
        assert_eq!(
            representation_transfers(&[Transfer {
                stride: Some(11),
                handoffs: 5
            }]),
            Err(Refusal::Inputs),
        );
        assert_eq!(
            representation_transfers(&[Transfer {
                stride: Some(u64::MAX),
                handoffs: 2
            }]),
            Err(Refusal::Overflow),
        );
    }

    #[test]
    fn coordinator_bases_keep_transfers_and_own_callbacks_separate() {
        let constants = RequiredConstants::reviewed();
        for (h, e, units) in [
            (0, 0, [0; 7]),
            (2, 0, [128, 64, 64, 0, 0x4000, 2_048, 2_048]),
            (0, 3, [48, 6, 6, 0, 6_144, 768, 768]),
            (2, 3, [176, 70, 70, 0, 22_528, 2_816, 2_816]),
        ] {
            assert_effect(coordinator_bases(&constants, h, e), units, None, None);
        }
        for (h, e) in [(u64::MAX, 0), (0, u64::MAX)] {
            assert_eq!(coordinator_bases(&constants, h, e), Err(Refusal::Overflow));
        }
        let mut missing = constants;
        missing.e_coefficients[0] = None;
        assert_eq!(coordinator_bases(&missing, 0, 0), Err(Refusal::Constants));
    }

    fn assert_effect(
        result: Result<WorkLedger, Refusal>,
        units: [u64; 7],
        iterator: Option<u64>,
        relocated: Option<u64>,
    ) {
        let fields = result.map(|work| {
            (
                [
                    work.source_visits,
                    work.control_visits,
                    work.scalar_comparisons,
                    work.scanned_bytes,
                    work.copied_bytes,
                    work.construction_visits,
                    work.cleanup_visits,
                ],
                [
                    work.map_visits,
                    work.property_visits,
                    work.equality_visits,
                    work.uniqueness_visits,
                    work.search_transitions,
                ],
                work.iterator_visits,
                work.relocated_bytes,
            )
        });
        assert_eq!(
            fields,
            Ok((units.map(Some), [None; 5], iterator, relocated))
        );
    }

    fn vector(
        initial_len: u64,
        initial_capacity: u64,
        pushes: u64,
        stride: Option<u64>,
    ) -> VectorInput<'static> {
        VectorInput {
            initial_len,
            initial_capacity,
            pushes,
            stride,
            intervening: &[],
        }
    }

    fn nodes() -> NodeOperands {
        NodeOperands {
            parent: Some(NativeField {
                bytes: 16,
                alignment: 8,
            }),
            u16_field: Some(NativeField {
                bytes: 2,
                alignment: 2,
            }),
            key: Some(NativeField {
                bytes: 16,
                alignment: 8,
            }),
            value: Some(NativeField {
                bytes: 24,
                alignment: 8,
            }),
            edge: Some(NativeField {
                bytes: 8,
                alignment: 8,
            }),
        }
    }

    fn retain_input() -> RetainInput {
        RetainInput {
            length: 3,
            predicates: 2,
            guard: 1,
            moved: 1,
            unwind: 1,
            stride: Some(24),
        }
    }

    #[test]
    fn fixed_option_readiness_and_input_pin_the_frozen_units() {
        let constants = RequiredConstants::reviewed();
        for kind in [Shell::Primitive, Shell::Readiness] {
            assert_effect(
                shell(&constants, kind, 2, &[]),
                [128, 64, 64, 0, 0x4000, 2_048, 2_048],
                None,
                None,
            );
        }
        let option = [Transfer {
            stride: Some(24),
            handoffs: 4,
        }];
        assert_effect(
            shell(&constants, Shell::OptionResult, 1, &option),
            [16, 2, 2, 0, 2_144, 260, 256],
            None,
            None,
        );
        let input = [Transfer {
            stride: Some(96),
            handoffs: 4,
        }];
        for kind in [Shell::Input, Shell::UuidView] {
            assert_effect(
                shell(&constants, kind, 1, &input),
                [64, 32, 32, 0, 8_576, 1_028, 1_024],
                None,
                None,
            );
        }
        assert_effect(
            shell(&constants, Shell::OptionResult, 0, &option),
            [0, 0, 0, 0, 0, 0, 0],
            None,
            None,
        );
    }

    #[test]
    fn constants_layout_and_transfer_checks_precede_zero_populations() {
        let mut missing = RequiredConstants::reviewed();
        missing.h_coefficients[0] = None;
        let mut changed = RequiredConstants::reviewed();
        changed.e_coefficients[6] = Some(257);
        for calls in [0, 2] {
            assert_eq!(
                shell(&missing, Shell::Primitive, calls, &[]),
                Err(Refusal::Constants)
            );
            assert_eq!(
                shell(&changed, Shell::OptionResult, calls, &[]),
                Err(Refusal::Constants)
            );
        }
        let constants = RequiredConstants::reviewed();
        assert_eq!(
            shell(
                &constants,
                Shell::OptionResult,
                0,
                &[Transfer {
                    stride: None,
                    handoffs: 4
                }]
            ),
            Err(Refusal::MissingLayout)
        );
        assert_eq!(
            shell(
                &constants,
                Shell::Input,
                0,
                &[Transfer {
                    stride: Some(24),
                    handoffs: 5
                }]
            ),
            Err(Refusal::Inputs)
        );
        assert_eq!(
            shell(
                &constants,
                Shell::Input,
                0,
                &[Transfer {
                    stride: Some(0),
                    handoffs: 4
                }]
            ),
            Err(Refusal::Inputs)
        );
        assert_eq!(
            shell(&constants, Shell::Primitive, u64::MAX, &[]),
            Err(Refusal::Overflow)
        );
        assert_eq!(
            shell(
                &constants,
                Shell::Input,
                0,
                &[Transfer {
                    stride: Some(u64::MAX),
                    handoffs: 4
                }]
            ),
            Err(Refusal::Overflow)
        );
    }

    #[test]
    fn uuid_prefix_pins_exhaustion_and_early_success_separately() {
        let constants = RequiredConstants::reviewed();
        for (bytes, successful, terminal, advances, units) in [
            (0, 0, 1, 1, [192, 96, 96, 0, 24_576, 3_072, 3_072]),
            (37, 1, 0, 1, [208, 98, 98, 1, 26_624, 3_328, 3_328]),
            (1, 1, 1, 2, [272, 130, 130, 1, 34_816, 4_352, 4_352]),
            (
                37,
                37,
                1,
                38,
                [3_152, 1_354, 1_354, 37, 403_456, 50_432, 50_432],
            ),
        ] {
            assert_effect(
                uuid_prefix(&constants, bytes, successful, terminal, 1),
                units,
                Some(advances),
                None,
            );
        }
        for (bytes, successful, terminal) in [(0, 1, 0), (1, 1, 2), (37, 1, 1)] {
            assert_eq!(
                uuid_prefix(&constants, bytes, successful, terminal, 0),
                Err(Refusal::Inputs)
            );
        }
        assert_eq!(
            uuid_prefix(&constants, u64::MAX, u64::MAX, 1, 0),
            Err(Refusal::Overflow)
        );
    }

    #[test]
    fn reporting_pins_clone_entry_message_and_push_without_copying_relocation() {
        let constants = RequiredConstants::reviewed();
        assert_effect(
            reporting(
                &constants,
                Reporting::Clone {
                    key_bytes: 1,
                    calls: 1,
                },
            ),
            [128, 64, 64, 0, 0x4000, 2_048, 2_048],
            None,
            None,
        );
        assert_effect(
            reporting(
                &constants,
                Reporting::Entry {
                    key_bytes: 1,
                    node_bytes: Some(568),
                    calls: 1,
                },
            ),
            [
                0x0008_0000,
                0x0004_0000,
                0x0004_0000,
                2_860,
                69_435_392,
                0x0080_0000,
                0x0080_0000,
            ],
            None,
            None,
        );
        for (bytes, units) in [
            (25, [1_664, 832, 832, 0, 212_992, 26_624, 26_624]),
            (42, [2_752, 1_376, 1_376, 0, 352_256, 44_032, 44_032]),
            (30, [1_984, 992, 992, 0, 253_952, 31_744, 31_744]),
        ] {
            assert_effect(
                reporting(&constants, Reporting::Message { bytes, calls: 1 }),
                units,
                None,
                None,
            );
        }
        let transfers = [Transfer {
            stride: Some(24),
            handoffs: 4,
        }];
        let pushed = reporting(
            &constants,
            Reporting::Push {
                history: vector(2, 3, 4, Some(24)),
                transfers: &transfers,
            },
        );
        assert_effect(
            pushed,
            [512, 256, 256, 0, 65_920, 8_208, 8_192],
            None,
            Some(288),
        );
        assert_eq!(
            reporting(
                &constants,
                Reporting::Entry {
                    key_bytes: 0,
                    node_bytes: None,
                    calls: 0
                }
            ),
            Err(Refusal::MissingLayout)
        );
        assert_eq!(
            reporting(
                &constants,
                Reporting::Message {
                    bytes: 26,
                    calls: 0
                }
            ),
            Err(Refusal::Inputs)
        );
    }

    #[test]
    fn symbolic_nodes_pin_the_recipe_and_each_layout_operand() {
        let base = nodes();
        for (operands, expected) in [
            (base, (472, 568, 568, 37_488)),
            (
                NodeOperands {
                    parent: Some(NativeField {
                        bytes: 24,
                        alignment: 8,
                    }),
                    ..base
                },
                (480, 576, 576, 38_016),
            ),
            (
                NodeOperands {
                    parent: Some(NativeField {
                        bytes: 16,
                        alignment: 16,
                    }),
                    ..base
                },
                (496, 592, 592, 39_072),
            ),
            (
                NodeOperands {
                    key: Some(NativeField {
                        bytes: 24,
                        alignment: 8,
                    }),
                    ..base
                },
                (560, 656, 656, 43_296),
            ),
            (
                NodeOperands {
                    value: Some(NativeField {
                        bytes: 32,
                        alignment: 8,
                    }),
                    ..base
                },
                (560, 656, 656, 43_296),
            ),
            (
                NodeOperands {
                    edge: Some(NativeField {
                        bytes: 16,
                        alignment: 8,
                    }),
                    ..base
                },
                (472, 664, 664, 43_824),
            ),
        ] {
            assert_eq!(
                node_bound(operands).map(|bound| (
                    bound.leaf.bytes,
                    bound.internal.bytes,
                    bound.node_bytes,
                    bound.new_requested_bytes,
                )),
                Ok(expected)
            );
        }
        assert_missing_node_operands(base);
    }

    fn assert_missing_node_operands(base: NodeOperands) {
        type Edit = fn(&mut NodeOperands);

        let missing: [Edit; 5] = [
            |operand| operand.parent = None,
            |operand| operand.u16_field = None,
            |operand| operand.key = None,
            |operand| operand.value = None,
            |operand| operand.edge = None,
        ];
        for edit in missing {
            let mut absent = base;
            edit(&mut absent);
            assert_eq!(node_bound(absent), Err(Refusal::MissingLayout));
        }
    }

    #[test]
    fn vector_generations_pin_incoming_growth_and_allocated_empty_ownership() {
        for (input, capacity, expected) in [
            (vector(2, 3, 4, Some(24)), 12, (4, 576, 648, 576, 288)),
            (vector(2, 4, 4, Some(24)), 12, (4, 576, 672, 576, 288)),
            (vector(2, 3, 3, Some(24)), 10, (3, 480, 552, 480, 240)),
            (vector(2, 3, 4, Some(48)), 12, (4, 1_152, 1_296, 1_152, 576)),
        ] {
            let result = vector_history(input);
            assert_eq!(
                result.as_ref().map(|bound| bound.capacity_upper),
                Ok(capacity)
            );
            assert_eq!(
                result.map(|bound| (
                    bound.growths_upper,
                    bound.new_requested_bytes,
                    bound.including_incoming_bytes,
                    bound.peak_backing_bytes,
                    bound.relocated_bytes,
                )),
                Ok(expected)
            );
        }
        for input in [vector(2, 9, 4, Some(24)), vector(0, 9, 0, Some(24))] {
            assert_eq!(
                vector_history(input).map(|bound| (
                    bound.growths_upper,
                    bound.new_requested_bytes,
                    bound.including_incoming_bytes,
                    bound.peak_backing_bytes,
                    bound.relocated_bytes,
                )),
                Ok((0, 0, 216, 216, 0))
            );
        }
        assert_invalid_vector_histories();
    }

    fn assert_invalid_vector_histories() {
        for change in [
            VectorChange::Reserve,
            VectorChange::Shrink,
            VectorChange::Reset,
            VectorChange::Replace,
        ] {
            let input = vector(2, 3, 4, Some(24));
            assert_eq!(
                vector_history(VectorInput {
                    intervening: &[change],
                    ..input
                }),
                Err(Refusal::Inputs)
            );
        }
        assert_eq!(
            vector_history(vector(4, 3, 0, Some(24))),
            Err(Refusal::Inputs)
        );
        assert_eq!(
            vector_history(vector(0, 0, 0, None)),
            Err(Refusal::MissingLayout)
        );
        assert_eq!(
            vector_history(vector(2, 3, u64::MAX, Some(24))),
            Err(Refusal::Overflow)
        );
    }

    #[test]
    fn retain_pins_all_independent_axes_without_growth_relocation() {
        let constants = RequiredConstants::reviewed();
        let base = retain_input();
        for (input, units) in [
            (base, [448, 224, 224, 0, 57_392, 7_170, 7_168]),
            (
                RetainInput { length: 4, ..base },
                [448, 224, 224, 0, 57_392, 7_170, 7_168],
            ),
            (
                RetainInput {
                    predicates: 1,
                    ..base
                },
                [384, 192, 192, 0, 49_200, 6_146, 6_144],
            ),
            (
                RetainInput { guard: 0, ..base },
                [384, 192, 192, 0, 49_200, 6_146, 6_144],
            ),
            (
                RetainInput { moved: 0, ..base },
                [384, 192, 192, 0, 49_176, 6_145, 6_144],
            ),
            (
                RetainInput { unwind: 0, ..base },
                [384, 192, 192, 0, 49_176, 6_145, 6_144],
            ),
            (
                RetainInput {
                    stride: Some(48),
                    ..base
                },
                [448, 224, 224, 0, 57_440, 7_170, 7_168],
            ),
        ] {
            assert_effect(retain(&constants, input), units, None, Some(0));
        }
        let empty = RetainInput {
            length: 0,
            predicates: 0,
            guard: 0,
            moved: 0,
            unwind: 0,
            stride: Some(24),
        };
        assert_effect(
            retain(&constants, empty),
            [128, 64, 64, 0, 0x4000, 2_048, 2_048],
            None,
            Some(0),
        );
        assert_invalid_retain_inputs(&constants, base, empty);
    }

    fn assert_invalid_retain_inputs(
        constants: &RequiredConstants,
        base: RetainInput,
        empty: RetainInput,
    ) {
        for input in [
            RetainInput {
                predicates: 4,
                ..base
            },
            RetainInput { guard: 2, ..base },
            RetainInput { moved: 4, ..base },
            RetainInput { unwind: 4, ..base },
        ] {
            assert_eq!(retain(constants, input), Err(Refusal::Inputs));
        }
        assert_eq!(
            retain(
                constants,
                RetainInput {
                    stride: None,
                    ..empty
                }
            ),
            Err(Refusal::MissingLayout)
        );
        assert_eq!(
            retain(
                constants,
                RetainInput {
                    stride: Some(u64::MAX),
                    ..base
                }
            ),
            Err(Refusal::Overflow)
        );
    }

    #[test]
    fn retirement_uses_one_composer_for_shells_and_initialized_children() {
        let constants = RequiredConstants::reviewed();
        assert_effect(
            retirement(
                &constants,
                RetirementShell::Vector {
                    elements: 3,
                    allocated: true,
                },
                &[],
            ),
            [384, 192, 192, 0, 49_152, 6_144, 6_144],
            None,
            None,
        );
        assert_leaf_retirement_shells(&constants);
        assert_effect(
            retirement(
                &constants,
                RetirementShell::Map {
                    entries: 1,
                    nodes: 1,
                },
                &[],
            ),
            [448, 224, 224, 0, 57_344, 7_168, 7_168],
            None,
            None,
        );
        let leaf = retirement(&constants, RetirementShell::Scalar, &[]).unwrap();
        let active = retirement(&constants, RetirementShell::Tag, from_ref(&leaf)).unwrap();
        assert_effect(
            retirement(
                &constants,
                RetirementShell::Struct { fields: 2 },
                &[leaf, active],
            ),
            [384, 192, 192, 0, 49_152, 6_144, 6_144],
            None,
            None,
        );
        assert_eq!(
            retirement(
                &constants,
                RetirementShell::Struct { fields: u64::MAX },
                &[]
            ),
            Err(Refusal::Overflow)
        );
    }

    fn assert_leaf_retirement_shells(constants: &RequiredConstants) {
        for kind in [
            RetirementShell::Scalar,
            RetirementShell::Tag,
            RetirementShell::String { allocated: false },
            RetirementShell::BoxedStr { allocated: false },
        ] {
            assert_effect(
                retirement(constants, kind, &[]),
                [64, 32, 32, 0, 8_192, 1_024, 1_024],
                None,
                None,
            );
        }
        for kind in [
            RetirementShell::String { allocated: true },
            RetirementShell::BoxedStr { allocated: true },
            RetirementShell::Boxed { allocated: true },
        ] {
            assert_effect(
                retirement(constants, kind, &[]),
                [128, 64, 64, 0, 0x4000, 2_048, 2_048],
                None,
                None,
            );
        }
    }
}
