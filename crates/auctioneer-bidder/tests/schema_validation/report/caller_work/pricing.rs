//! Checked pricing of `source::inspect`'s schema-only caller projection.
//! All local own regions, including Clock callbacks, belong to P. Service
//! bodies and common retirement remain separate named owners.

use super::source::{CallerWorkParts, Count, Kernel, LayoutOperand, OwnBody, PopulationAxis};
use crate::schema_validation::{
    operations::{
        WorkLedger,
        premises::{
            CurrentPremiseObservation, NodeOperands, Reporting, RetainInput, Shell, Transfer,
            VectorInput,
        },
    },
    type_support::Id,
    work::{
        SourceAnchor,
        source_events::{Plan, Population},
    },
};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation::report) enum Refusal {
    Source,
    Population,
    Overflow,
    Layout(LayoutOperand),
    NodeLayout,
    Numeric,
    UnapprovedBoxBorrow,
    UnretainedCloneBody,
    RetirementDelegated,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation::report) struct SourceCaps {
    pub scopes: u64,
    pub impressions: u64,
    // Bound to the original full-root key-byte lineage, not schema B.
    pub key_bytes: u64,
}

impl SourceCaps {
    fn axis(self, axis: PopulationAxis) -> Result<u64, Refusal> {
        let native = || {
            self.scopes
                .checked_mul(self.impressions.max(1))
                .ok_or(Refusal::Overflow)
        };
        match axis {
            PopulationAxis::Scopes => Ok(self.scopes),
            PopulationAxis::Impressions => Ok(self.impressions),
            PopulationAxis::Predicates => self
                .scopes
                .checked_mul(self.impressions)
                .ok_or(Refusal::Overflow),
            PopulationAxis::Native | PopulationAxis::Errors => native(),
            PopulationAxis::Clock => native()?.checked_mul(3).ok_or(Refusal::Overflow),
            // source::inspect resolves the actual source view occurrences.
            PopulationAxis::Views => Err(Refusal::Population),
        }
    }
}

pub(super) fn count(expression: &Count, caps: SourceCaps) -> Result<u64, Refusal> {
    match expression {
        Count::Literal(literal) => Ok(*literal),
        Count::PopulationAxis(axis) => caps.axis(*axis),
        Count::Add(children) | Count::Multiply(children) | Count::Maximum(children) => {
            // Resolve every operand before zero can suppress arithmetic.
            let terms = children
                .iter()
                .map(|child| count(child, caps))
                .collect::<Result<Vec<_>, _>>()?;
            match expression {
                Count::Add(_) => terms.into_iter().try_fold(0_u64, |sum, term| {
                    sum.checked_add(term).ok_or(Refusal::Overflow)
                }),
                Count::Multiply(_) => terms.into_iter().try_fold(1_u64, |product, term| {
                    product.checked_mul(term).ok_or(Refusal::Overflow)
                }),
                Count::Maximum(_) => terms.into_iter().max().ok_or(Refusal::Population),
                Count::Literal(_) | Count::PopulationAxis(_) => Err(Refusal::Source),
            }
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation::report) struct DeferredRetirement {
    pub owner: Id,
    pub calls: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation::report) struct PricedCaller {
    pub units: [u64; 14],
    // Parent joins the existing common retirement composer once.
    pub temporary_retirements: Vec<DeferredRetirement>,
    pub caps: SourceCaps,
}

struct Context<'a, L> {
    numeric: &'a CurrentPremiseObservation,
    caps: SourceCaps,
    layouts: &'a L,
    node_bytes: u64,
}

const OWN: &[usize] = &[0, 1, 5];
const HELPER: &[usize] = &[0, 1, 5, 6, 7, 10, 12];
const PUSH: &[usize] = &[0, 1, 5, 6, 7, 10, 11, 12];

fn row(ledger: &WorkLedger, selected: &[usize]) -> Result<[u64; 14], Refusal> {
    let mut result = [0; 14];
    for (unit, (target, value)) in result.iter_mut().zip(ledger.components()).enumerate() {
        match (selected.contains(&unit), value) {
            (true, Some(component)) => *target = component,
            (false, None) => {}
            (true, None) | (false, Some(_)) => return Err(Refusal::Numeric),
        }
    }
    Ok(result)
}

fn add(total: &mut [u64; 14], contribution: [u64; 14]) -> Result<(), Refusal> {
    for (target, value) in total.iter_mut().zip(contribution) {
        *target = target.checked_add(value).ok_or(Refusal::Overflow)?;
    }
    Ok(())
}

fn scale(mut units: [u64; 14], calls: u64) -> Result<[u64; 14], Refusal> {
    for value in &mut units {
        *value = value.checked_mul(calls).ok_or(Refusal::Overflow)?;
    }
    Ok(units)
}

fn unapproved(kernel: &Kernel) -> Result<(), Refusal> {
    if matches!(kernel, Kernel::BorrowedView { .. }) {
        Err(Refusal::UnapprovedBoxBorrow)
    } else if matches!(kernel, Kernel::CloneKey { .. }) {
        Err(Refusal::UnretainedCloneBody)
    } else {
        Ok(())
    }
}

impl<L: Fn(&LayoutOperand) -> Option<u64>> Context<'_, L> {
    fn bytes(&self, operand: &LayoutOperand) -> Result<u64, Refusal> {
        if *operand == LayoutOperand::ReportingNode {
            return Ok(self.node_bytes);
        }
        (self.layouts)(operand).ok_or_else(|| Refusal::Layout(operand.clone()))
    }

    fn transfer(&self, operand: &LayoutOperand, handoffs: u64) -> Result<Transfer, Refusal> {
        Ok(Transfer {
            stride: Some(self.bytes(operand)?),
            handoffs,
        })
    }

    fn transfers(&self, operands: &[LayoutOperand], calls: u64) -> Result<[u64; 14], Refusal> {
        let moved = operands
            .iter()
            .map(|operand| self.transfer(operand, 4))
            .collect::<Result<Vec<_>, _>>()?;
        let ledger = self
            .numeric
            .caller()
            .representation_transfers(&moved)
            .map_err(|_error| Refusal::Numeric)?;
        scale(row(&ledger, HELPER)?, calls)
    }

    fn own(&self, body: &OwnBody) -> Result<[u64; 14], Refusal> {
        let populations = body
            .populations
            .iter()
            .map(|(region, population)| Ok((region.clone(), count(population, self.caps)?)))
            .collect::<Result<BTreeMap<_, _>, Refusal>>()?;
        let ledger = body
            .plan
            .own_work(&populations)
            .map_err(|_error| Refusal::Source)?;
        row(&ledger, OWN)
    }

    fn kernel(&self, kernel: &Kernel) -> Result<[u64; 14], Refusal> {
        unapproved(kernel)?;
        match kernel {
            Kernel::Primitive { calls } => row(
                &self
                    .numeric
                    .caller()
                    .shell(Shell::Primitive, count(calls, self.caps)?, &[])
                    .map_err(|_error| Refusal::Numeric)?,
                HELPER,
            ),
            Kernel::FixedTransfers {
                calls,
                representations,
            } => self.transfers(representations, count(calls, self.caps)?),
            Kernel::OptionResult {
                calls,
                representations,
            } => {
                let moved = representations
                    .iter()
                    .map(|operand| self.transfer(operand, 4))
                    .collect::<Result<Vec<_>, _>>()?;
                row(
                    &self
                        .numeric
                        .caller()
                        .shell(Shell::OptionResult, count(calls, self.caps)?, &moved)
                        .map_err(|_error| Refusal::Numeric)?,
                    HELPER,
                )
            }
            Kernel::VacantEntry { calls } => row(
                &self
                    .numeric
                    .caller()
                    .reporting(Reporting::Entry {
                        key_bytes: self.caps.key_bytes,
                        node_bytes: Some(self.node_bytes),
                        calls: count(calls, self.caps)?,
                    })
                    .map_err(|_error| Refusal::Numeric)?,
                HELPER,
            ),
            Kernel::Message { bytes, calls } => row(
                &self
                    .numeric
                    .caller()
                    .reporting(Reporting::Message {
                        bytes: *bytes,
                        calls: count(calls, self.caps)?,
                    })
                    .map_err(|_error| Refusal::Numeric)?,
                HELPER,
            ),
            Kernel::Push {
                per_scope,
                scopes,
                entry,
            } => self.push(per_scope, scopes, entry),
            Kernel::Retain { calls, impression } => self.retain(calls, impression),
            Kernel::ErrorOwnTransfers {
                owner,
                source,
                calls,
            } => self.error_transfers(owner, *source, calls),
            Kernel::Environment {
                fields_upper,
                calls,
                source,
                lexical,
                internal_handoffs,
            } => self.environment(
                *fields_upper,
                calls,
                &LayoutOperand::Environment {
                    source: *source,
                    lexical: lexical.clone(),
                },
                *internal_handoffs,
            ),
            Kernel::JsonFieldView {
                calls,
                plan,
                return_covered_by,
                ..
            } => self.json_field(calls, plan, return_covered_by),
            Kernel::TemporaryErrorDrop { .. } => Err(Refusal::RetirementDelegated),
            Kernel::BorrowedView { .. } => Err(Refusal::UnapprovedBoxBorrow),
            Kernel::CloneKey { .. } => Err(Refusal::UnretainedCloneBody),
        }
    }

    fn error_transfers(
        &self,
        owner: &Id,
        source: SourceAnchor,
        calls: &Count,
    ) -> Result<[u64; 14], Refusal> {
        let moved = [
            self.transfer(&LayoutOperand::ErrorChoicePair(owner.clone()), 2)?,
            self.transfer(&LayoutOperand::NativeErrorArgument { source }, 1)?,
        ];
        let ledger = self
            .numeric
            .caller()
            .representation_transfers(&moved)
            .map_err(|_error| Refusal::Numeric)?;
        scale(row(&ledger, HELPER)?, count(calls, self.caps)?)
    }

    fn push(&self, per_scope: &Count, scopes: &Count, entry: &Id) -> Result<[u64; 14], Refusal> {
        let pushes = count(per_scope, self.caps)?;
        let calls = count(scopes, self.caps)?;
        let bytes = self.bytes(&LayoutOperand::ErrorEntry(entry.clone()))?;
        let moved = [
            Transfer {
                stride: Some(bytes),
                handoffs: 1,
            },
            Transfer {
                stride: Some(bytes),
                handoffs: 1,
            },
            Transfer {
                stride: Some(bytes),
                handoffs: 4,
            },
        ];
        let ledger = self
            .numeric
            .caller()
            .reporting(Reporting::Push {
                history: VectorInput {
                    initial_len: 0,
                    initial_capacity: 0,
                    pushes,
                    stride: Some(bytes),
                    intervening: &[],
                },
                transfers: &moved,
            })
            .map_err(|_error| Refusal::Numeric)?;
        scale(row(&ledger, PUSH)?, calls)
    }

    fn retain(&self, calls: &Count, impression: &Id) -> Result<[u64; 14], Refusal> {
        let n = self.caps.impressions;
        let stride = self.bytes(&LayoutOperand::Impression(impression.clone()))?;
        let ledger = self
            .numeric
            .caller()
            .retain(RetainInput {
                length: n,
                predicates: n,
                guard: 1,
                moved: n,
                unwind: n,
                stride: Some(stride),
            })
            .map_err(|_error| Refusal::Numeric)?;
        scale(row(&ledger, HELPER)?, count(calls, self.caps)?)
    }

    fn environment(
        &self,
        fields: u64,
        calls: &Count,
        operand: &LayoutOperand,
        internal: u64,
    ) -> Result<[u64; 14], Refusal> {
        if internal != 4 {
            return Err(Refusal::Source);
        }
        let shells = fields
            .checked_mul(2)
            .and_then(|value| value.checked_add(1))
            .ok_or(Refusal::Overflow)?;
        let own = self
            .numeric
            .caller()
            .shell(Shell::Primitive, shells, &[])
            .map_err(|_error| Refusal::Numeric)?;
        let moved = [
            self.transfer(operand, 1)?,
            self.transfer(operand, internal)?,
        ];
        let transfers = self
            .numeric
            .caller()
            .representation_transfers(&moved)
            .map_err(|_error| Refusal::Numeric)?;
        let mut units = row(&own, HELPER)?;
        add(&mut units, row(&transfers, HELPER)?)?;
        scale(units, count(calls, self.caps)?)
    }

    fn json_field(
        &self,
        calls: &Count,
        plan: &Plan,
        covered: &LayoutOperand,
    ) -> Result<[u64; 14], Refusal> {
        self.bytes(covered)?;
        let entries = count(calls, self.caps)?;
        let mut populations = BTreeMap::new();
        for region in &plan.regions {
            if !matches!(region.population, Population::Function(_)) {
                return Err(Refusal::Source);
            }
            populations.insert(region.population.clone(), entries);
        }
        let own = plan
            .own_work(&populations)
            .map_err(|_error| Refusal::Source)?;
        let mut units = row(&own, OWN)?;
        // The returned representation is already charged by its exact adapter.
        let shell = self
            .numeric
            .coordinator_base_effects(0, entries)
            .map_err(|_error| Refusal::Numeric)?;
        add(&mut units, row(&shell, HELPER)?)?;
        Ok(units)
    }
}

fn kernel_operands(kernel: &Kernel) -> Vec<LayoutOperand> {
    match kernel {
        Kernel::FixedTransfers {
            representations, ..
        }
        | Kernel::OptionResult {
            representations, ..
        } => representations.clone(),
        Kernel::VacantEntry { .. } => vec![LayoutOperand::ReportingNode],
        Kernel::Push { entry, .. } => vec![LayoutOperand::ErrorEntry(entry.clone())],
        Kernel::Retain { impression, .. } => vec![LayoutOperand::Impression(impression.clone())],
        Kernel::ErrorOwnTransfers { owner, source, .. } => vec![
            LayoutOperand::ErrorChoicePair(owner.clone()),
            LayoutOperand::NativeErrorArgument { source: *source },
        ],
        Kernel::Environment {
            source, lexical, ..
        } => vec![LayoutOperand::Environment {
            source: *source,
            lexical: lexical.clone(),
        }],
        Kernel::JsonFieldView {
            return_covered_by, ..
        } => vec![return_covered_by.clone()],
        Kernel::Primitive { .. }
        | Kernel::BorrowedView { .. }
        | Kernel::CloneKey { .. }
        | Kernel::Message { .. }
        | Kernel::TemporaryErrorDrop { .. } => Vec::new(),
    }
}

pub(in crate::schema_validation::report) fn evaluate(
    source: &CallerWorkParts,
    numeric: &CurrentPremiseObservation,
    caps: SourceCaps,
    layouts: &impl Fn(&LayoutOperand) -> Option<u64>,
    nodes: NodeOperands,
) -> Result<PricedCaller, Refusal> {
    let node = numeric
        .caller()
        .node_bound(nodes)
        .map_err(|_error| Refusal::NodeLayout)?;
    let context = Context {
        numeric,
        caps,
        layouts,
        node_bytes: node.node_bytes,
    };
    numeric
        .caller()
        .shell(Shell::Primitive, 0, &[])
        .map_err(|_error| Refusal::Numeric)?;
    for binding in &source.representations {
        context.bytes(&binding.operand)?;
    }
    for application in &source.kernels {
        for operand in kernel_operands(&application.kernel) {
            context.bytes(&operand)?;
        }
    }
    let mut result = PricedCaller {
        units: [0; 14],
        temporary_retirements: Vec::new(),
        caps,
    };
    for body in &source.own {
        add(&mut result.units, context.own(body)?)?;
    }
    for application in &source.kernels {
        if let Kernel::TemporaryErrorDrop { owner, calls } = &application.kernel {
            result.temporary_retirements.push(DeferredRetirement {
                owner: owner.clone(),
                calls: count(calls, caps)?,
            });
        } else {
            add(&mut result.units, context.kernel(&application.kernel)?)?;
        }
    }
    Ok(result)
}

#[cfg(test)]
pub(super) fn assert_numeric_controls(numeric: &CurrentPremiseObservation) {
    let caps = SourceCaps {
        scopes: 2,
        impressions: 3,
        key_bytes: 17,
    };
    let layouts = |_operand: &LayoutOperand| Some(7);
    let context = Context {
        numeric,
        caps,
        layouts: &layouts,
        node_bytes: 37,
    };
    assert_message_and_push(&context);
    assert_retain_and_refusals(&context);
}

#[cfg(test)]
pub(super) fn assert_actual_source(source: &CallerWorkParts, numeric: &CurrentPremiseObservation) {
    use crate::schema_heap_layout::NativeField;

    // Positive arithmetic DATA only; no host/guest layout witness is supplied.
    let field = NativeField {
        bytes: 2,
        alignment: 2,
    };
    let nodes = NodeOperands {
        parent: Some(field),
        u16_field: Some(field),
        key: Some(field),
        value: Some(field),
        edge: Some(field),
    };
    for scopes in [0, 2] {
        let caps = SourceCaps {
            scopes,
            impressions: 3,
            key_bytes: 17,
        };
        assert_eq!(
            evaluate(source, numeric, caps, &|_operand| Some(7), nodes),
            Err(Refusal::UnretainedCloneBody)
        );
        let operand = &source.representations.first().unwrap().operand;
        assert_eq!(
            evaluate(
                source,
                numeric,
                caps,
                &|candidate| if candidate == operand { None } else { Some(7) },
                nodes
            ),
            Err(Refusal::Layout(operand.clone()))
        );
    }
}

#[cfg(test)]
fn assert_message_and_push<L: Fn(&LayoutOperand) -> Option<u64>>(context: &Context<'_, L>) {
    assert_eq!(
        context.kernel(&Kernel::Message {
            bytes: 25,
            calls: Count::Literal(3)
        }),
        Ok([
            4992, 2496, 0, 0, 0, 2496, 0, 638_976, 0, 0, 79_872, 0, 79_872, 0,
        ])
    );
    let entry = Id {
        module: "fake_pricing".into(),
        name: "fake_entry".into(),
        arguments: Vec::new(),
    };
    assert_eq!(
        context.kernel(&Kernel::Push {
            per_scope: Count::Literal(1),
            scopes: Count::Literal(2),
            entry,
        }),
        Ok([256, 128, 0, 0, 0, 128, 0, 32_852, 0, 0, 4108, 112, 4096, 0,])
    );
}

#[cfg(test)]
fn assert_retain_and_refusals<L: Fn(&LayoutOperand) -> Option<u64>>(context: &Context<'_, L>) {
    let imp = Id {
        module: "fake_pricing".into(),
        name: "fake_imp".into(),
        arguments: Vec::new(),
    };
    assert_eq!(
        context.kernel(&Kernel::Retain {
            calls: Count::Literal(2),
            impression: imp.clone()
        }),
        Ok([
            1536, 768, 0, 0, 0, 768, 0, 196_692, 0, 0, 24_588, 0, 24_576, 0,
        ])
    );
    let missing = |_operand: &LayoutOperand| None;
    let absent = Context {
        numeric: context.numeric,
        caps: context.caps,
        layouts: &missing,
        node_bytes: context.node_bytes,
    };
    assert_eq!(
        absent.kernel(&Kernel::Retain {
            calls: Count::Literal(0),
            impression: imp.clone(),
        }),
        Err(Refusal::Layout(LayoutOperand::Impression(imp.clone())))
    );
    let huge = |_operand: &LayoutOperand| Some(u64::MAX);
    let overflow = Context {
        numeric: context.numeric,
        caps: context.caps,
        layouts: &huge,
        node_bytes: context.node_bytes,
    };
    assert_eq!(
        overflow.kernel(&Kernel::FixedTransfers {
            calls: Count::Literal(0),
            representations: vec![LayoutOperand::Impression(imp)],
        }),
        Err(Refusal::Numeric)
    );
}

#[cfg(test)]
mod tests {
    use super::{Count, Kernel, PopulationAxis, Refusal, SourceCaps, count, scale, unapproved};

    #[test]
    fn literal_axes_keep_zero_impressions_and_clock_populations_distinct() {
        let caps = SourceCaps {
            scopes: 2,
            impressions: 3,
            key_bytes: 17,
        };
        for (axis, expected) in [
            (PopulationAxis::Scopes, 2),
            (PopulationAxis::Impressions, 3),
            (PopulationAxis::Predicates, 6),
            (PopulationAxis::Native, 6),
            (PopulationAxis::Clock, 18),
            (PopulationAxis::Errors, 6),
        ] {
            assert_eq!(count(&Count::PopulationAxis(axis), caps), Ok(expected));
        }
        let empty = SourceCaps {
            impressions: 0,
            ..caps
        };
        assert_eq!(
            count(&Count::PopulationAxis(PopulationAxis::Predicates), empty),
            Ok(0)
        );
        assert_eq!(
            count(&Count::PopulationAxis(PopulationAxis::Native), empty),
            Ok(2)
        );
        assert_eq!(
            count(&Count::PopulationAxis(PopulationAxis::Clock), empty),
            Ok(6)
        );
        assert_eq!(
            count(&Count::PopulationAxis(PopulationAxis::Errors), empty),
            Ok(2)
        );
        assert_eq!(
            count(&Count::PopulationAxis(PopulationAxis::Views), empty),
            Err(Refusal::Population)
        );
    }

    #[test]
    fn unknown_and_overflowing_operands_cannot_hide_behind_zero() {
        let caps = SourceCaps {
            scopes: u64::MAX,
            impressions: 2,
            key_bytes: 0,
        };
        assert_eq!(
            count(&Count::PopulationAxis(PopulationAxis::Predicates), caps),
            Err(Refusal::Overflow)
        );
        assert_eq!(
            count(
                &Count::Multiply(vec![
                    Count::Literal(0),
                    Count::PopulationAxis(PopulationAxis::Views)
                ]),
                caps
            ),
            Err(Refusal::Population)
        );
        assert_eq!(scale([u64::MAX; 14], 2), Err(Refusal::Overflow));
        assert_eq!(
            count(&Count::Maximum(Vec::new()), caps),
            Err(Refusal::Population)
        );
    }

    #[test]
    fn unapproved_implicit_operations_refuse_even_at_zero() {
        assert_eq!(
            unapproved(&Kernel::BorrowedView {
                calls: Count::Literal(0)
            }),
            Err(Refusal::UnapprovedBoxBorrow)
        );
        assert_eq!(
            unapproved(&Kernel::CloneKey {
                calls: Count::Literal(0)
            }),
            Err(Refusal::UnretainedCloneBody)
        );
    }
}
