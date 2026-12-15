//! Closed generated-domain coefficient functions, conditional on named layouts.
//! Coordination and external services retain their separate owners. Numeric
//! substitution is DATA and cannot supply an ABI witness or certify policy.

use super::generated_work::{
    GeneratedAdmissionGate, check_generated_admission_gate, generated_admission_gate,
};
use super::{CoordinatorSourceWork, admission, operations};
use operations::premises::generated::{GeneratedLayoutKey, GeneratedWorkLayouts, symbolic};
use std::array;
use std::collections::{BTreeMap, BTreeSet};

type Declaration = (String, String);

#[cfg(test)]
pub(super) use tests::assert_actual_source_shape;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Refusal {
    Source,
    Policy,
    MissingUnit(usize),
    Arithmetic,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ConstantFunction {
    // Evaluate the existing complete generated kernel at its retained B/J
    // caps, then project this declaration/component. I_t remains an operand.
    GeneratedDeclarationKernel,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Coefficients {
    unit: usize,
    constant: ConstantFunction,
    bytes: u64,
    nodes: u64,
}

#[derive(Debug, Eq, PartialEq)]
pub(super) struct SourceShape {
    admission: GeneratedAdmissionGate,
    policy: [u64; 3],
    caps: symbolic::SourceCapLift,
    declarations: BTreeMap<Declaration, [Coefficients; 14]>,
    layouts: BTreeSet<GeneratedLayoutKey>,
}

#[derive(Debug, Eq, PartialEq)]
pub(super) struct EvaluatedShape {
    pub coefficients: BTreeMap<Declaration, [[Option<u64>; 3]; 14]>,
    pub declaration_ratios: BTreeMap<Declaration, [u64; 14]>,
    pub component_maxima: [u64; 14],
}

pub(super) fn derive(
    expression: &symbolic::Work<'_>,
    policy: [u64; 3],
    admission: GeneratedAdmissionGate,
    origin: &CoordinatorSourceWork,
) -> Result<SourceShape, Refusal> {
    symbolic::common_domain(expression.source, expression).map_err(|_error| Refusal::Source)?;
    check_generated_admission_gate(&admission, expression.calls)
        .map_err(|_error| Refusal::Source)?;
    if generated_admission_gate(origin, expression.calls).map_err(|_error| Refusal::Source)?
        != admission
    {
        return Err(Refusal::Source);
    }
    if policy != [1024, 16, 128] {
        return Err(Refusal::Policy);
    }
    // These are per-fresh-dispatch template populations, not the number of
    // successful observations or actual auctions. A zero template cannot
    // establish the upper bound for one admitted invocation.
    if expression.population_caps.len() != expression.source.declarations.len()
        || expression
            .population_caps
            .iter()
            .any(|population| population.factories_upper == 0 || population.validations_upper == 0)
    {
        return Err(Refusal::Source);
    }
    let declarations = expression
        .source
        .declarations
        .keys()
        .map(|key| {
            (
                key.clone(),
                array::from_fn(|unit| Coefficients {
                    unit,
                    constant: ConstantFunction::GeneratedDeclarationKernel,
                    bytes: 0,
                    nodes: 0,
                }),
            )
        })
        .collect();
    Ok(SourceShape {
        admission,
        policy,
        caps: expression.cap_lift,
        declarations,
        layouts: expression.layouts.clone(),
    })
}

impl SourceShape {
    pub(super) fn evaluate(
        &self,
        expression: &symbolic::Work<'_>,
        layouts: &GeneratedWorkLayouts,
        origin: &CoordinatorSourceWork,
    ) -> Result<EvaluatedShape, Refusal> {
        if self != &derive(expression, self.policy, self.admission.clone(), origin)? {
            return Err(Refusal::Source);
        }
        let evaluated = expression
            .evaluate(layouts)
            .map_err(|_error| Refusal::Source)?;
        if !self.declarations.keys().eq(evaluated.declarations.keys()) {
            return Err(Refusal::Source);
        }
        let mut coefficients = BTreeMap::new();
        let mut declaration_ratios = BTreeMap::new();
        for (key, work) in &evaluated.declarations {
            // The complete kernel supplies a_k(I_t), not a guessed or fitted
            // K/A/D value. Fixed-cap lifting is inside that kernel before any
            // occurrence multiplication; b=c=0 does not omit byte/node work.
            let rows = fixed_cap_coefficients(work.components())?;
            let ratios = admission::componentwise_source_ratios(&rows, self.policy)
                .map_err(|_error| Refusal::Arithmetic)?;
            coefficients.insert(key.clone(), rows);
            declaration_ratios.insert(key.clone(), ratios);
        }
        let component_maxima = maximum_ratios(declaration_ratios.values().copied())?;
        Ok(EvaluatedShape {
            coefficients,
            declaration_ratios,
            component_maxima,
        })
    }
}

fn fixed_cap_coefficients(
    components: [Option<u64>; 14],
) -> Result<[[Option<u64>; 3]; 14], Refusal> {
    let mut coefficients = [[None; 3]; 14];
    for (unit, (row, bound)) in coefficients.iter_mut().zip(components).enumerate() {
        *row = [
            Some(bound.ok_or(Refusal::MissingUnit(unit))?),
            Some(0),
            Some(0),
        ];
    }
    Ok(coefficients)
}

fn maximum_ratios(input: impl IntoIterator<Item = [u64; 14]>) -> Result<[u64; 14], Refusal> {
    let mut rows = input.into_iter();
    let mut maximum = rows.next().ok_or(Refusal::Source)?;
    for row in rows {
        for (value, next) in maximum.iter_mut().zip(row) {
            *value = (*value).max(next);
        }
    }
    Ok(maximum)
}

#[cfg(test)]
mod tests {
    use super::{
        CoordinatorSourceWork, GeneratedLayoutKey, GeneratedWorkLayouts, Refusal, SourceShape,
        admission, derive, fixed_cap_coefficients, maximum_ratios, symbolic,
    };
    use crate::schema_validation::operations::premises::generated::GeneratedBoundaryWork;

    pub(in crate::schema_validation::report) fn assert_actual_source_shape(
        shape: &SourceShape,
        expression: &symbolic::Work<'_>,
        layouts: &GeneratedWorkLayouts,
        original: &GeneratedBoundaryWork,
        origin: &CoordinatorSourceWork,
    ) {
        assert_eq!(shape, &fresh_shape(shape, expression, origin));
        assert_eq!(shape.policy, [1024, 16, 128]);
        assert_actual_q_oracle(shape, expression, layouts, original, origin);
        assert_shape_policy_caps(shape, expression, layouts, origin);
        assert_shape_declarations(shape, expression, layouts, origin);
        assert_shape_coefficients(shape, expression, layouts, origin);
        assert_shape_layouts(shape, expression, layouts, origin);
    }

    fn fresh_shape(
        shape: &SourceShape,
        expression: &symbolic::Work<'_>,
        origin: &CoordinatorSourceWork,
    ) -> SourceShape {
        derive(expression, shape.policy, shape.admission.clone(), origin).unwrap()
    }

    fn assert_actual_q_oracle(
        shape: &SourceShape,
        expression: &symbolic::Work<'_>,
        layouts: &GeneratedWorkLayouts,
        original: &GeneratedBoundaryWork,
        origin: &CoordinatorSourceWork,
    ) {
        let actual = shape.evaluate(expression, layouts, origin).unwrap();
        assert!(!original.declarations.is_empty());
        assert_eq!(
            actual.coefficients.keys().collect::<Vec<_>>(),
            original.declarations.keys().collect::<Vec<_>>()
        );
        assert_eq!(
            actual.declaration_ratios.keys().collect::<Vec<_>>(),
            original.declarations.keys().collect::<Vec<_>>()
        );
        let mut maxima = [0_u64; 14];
        let mut declaration_total = [0_u64; 14];
        for (key, work) in &original.declarations {
            let coefficients = &actual.coefficients[key];
            let ratios = &actual.declaration_ratios[key];
            for (unit, ((row, ratio), component)) in coefficients
                .iter()
                .zip(ratios)
                .zip(work.components())
                .enumerate()
            {
                let constant = component.unwrap();
                declaration_total[unit] = declaration_total[unit].checked_add(constant).unwrap();
                assert_eq!(*row, [Some(constant), Some(0), Some(0)]);
                // Independent Q oracle: floor/remainder at the literal policy
                // base, not componentwise_source_ratios or its ceil helper.
                let quotient = constant.checked_div(1024).unwrap();
                let remainder = constant.checked_rem(1024).unwrap();
                let expected = quotient.checked_add(u64::from(remainder != 0)).unwrap();
                assert_eq!(*ratio, expected, "actual Q: {key:?}, unit {unit}");
                maxima[unit] = maxima[unit].max(expected);
            }
        }
        assert_eq!(actual.component_maxima, maxima);
        assert_eq!(
            original.total.components(),
            declaration_total.map(Some),
            "no generated format/helper work may sit outside the declaration coefficients"
        );
    }

    fn assert_shape_policy_caps(
        shape: &SourceShape,
        expression: &symbolic::Work<'_>,
        layouts: &GeneratedWorkLayouts,
        origin: &CoordinatorSourceWork,
    ) {
        for unit in 0_usize..3 {
            let mut changed = fresh_shape(shape, expression, origin);
            changed.policy[unit] = changed.policy[unit].checked_add(1).unwrap();
            assert_eq!(
                changed.evaluate(expression, layouts, origin),
                Err(Refusal::Policy)
            );
        }
        let caps = shape.caps;
        for drift in [
            symbolic::SourceCapLift {
                serialized_bytes: caps.serialized_bytes.checked_add(1).unwrap(),
                ..caps
            },
            symbolic::SourceCapLift {
                input_tree_nodes: caps.input_tree_nodes.checked_add(1).unwrap(),
                ..caps
            },
            symbolic::SourceCapLift {
                representation_handoffs: caps.representation_handoffs.checked_add(1).unwrap(),
                ..caps
            },
        ] {
            let mut changed = fresh_shape(shape, expression, origin);
            changed.caps = drift;
            assert_eq!(
                changed.evaluate(expression, layouts, origin),
                Err(Refusal::Source)
            );
        }
    }

    fn assert_shape_declarations(
        shape: &SourceShape,
        expression: &symbolic::Work<'_>,
        layouts: &GeneratedWorkLayouts,
        origin: &CoordinatorSourceWork,
    ) {
        let mut missing = fresh_shape(shape, expression, origin);
        assert!(missing.declarations.pop_first().is_some());
        assert_eq!(
            missing.evaluate(expression, layouts, origin),
            Err(Refusal::Source)
        );

        let mut extra = fresh_shape(shape, expression, origin);
        let rows = *extra.declarations.values().next().unwrap();
        assert_eq!(
            extra
                .declarations
                .insert(("wrong".into(), "Wrong".into()), rows),
            None
        );
        assert_eq!(
            extra.evaluate(expression, layouts, origin),
            Err(Refusal::Source)
        );
    }

    fn assert_shape_coefficients(
        shape: &SourceShape,
        expression: &symbolic::Work<'_>,
        layouts: &GeneratedWorkLayouts,
        origin: &CoordinatorSourceWork,
    ) {
        for unit in 0_usize..14 {
            let mut wrong_unit = fresh_shape(shape, expression, origin);
            wrong_unit.declarations.values_mut().next().unwrap()[unit].unit = 14;
            assert_eq!(
                wrong_unit.evaluate(expression, layouts, origin),
                Err(Refusal::Source)
            );

            let mut wrong_bytes = fresh_shape(shape, expression, origin);
            wrong_bytes.declarations.values_mut().next().unwrap()[unit].bytes = 1;
            assert_eq!(
                wrong_bytes.evaluate(expression, layouts, origin),
                Err(Refusal::Source)
            );

            let mut wrong_nodes = fresh_shape(shape, expression, origin);
            wrong_nodes.declarations.values_mut().next().unwrap()[unit].nodes = 1;
            assert_eq!(
                wrong_nodes.evaluate(expression, layouts, origin),
                Err(Refusal::Source)
            );
        }
    }

    fn assert_shape_layouts(
        shape: &SourceShape,
        expression: &symbolic::Work<'_>,
        layouts: &GeneratedWorkLayouts,
        origin: &CoordinatorSourceWork,
    ) {
        let mut wrong_frontier = fresh_shape(shape, expression, origin);
        assert!(
            wrong_frontier
                .layouts
                .remove(&GeneratedLayoutKey::MetaCache)
        );
        assert_eq!(
            wrong_frontier.evaluate(expression, layouts, origin),
            Err(Refusal::Source)
        );

        let missing_cache = GeneratedWorkLayouts {
            cache_inline_bytes: None,
            transfers: layouts.transfers.clone(),
        };
        assert_eq!(
            shape.evaluate(expression, &missing_cache, origin),
            Err(Refusal::Source)
        );

        let key = layouts.transfers.keys().next().unwrap().clone();
        let mut missing_transfer = GeneratedWorkLayouts {
            cache_inline_bytes: layouts.cache_inline_bytes,
            transfers: layouts.transfers.clone(),
        };
        assert!(missing_transfer.transfers.remove(&key).is_some());
        assert_eq!(
            shape.evaluate(expression, &missing_transfer, origin),
            Err(Refusal::Source)
        );

        let mut zero_transfer = GeneratedWorkLayouts {
            cache_inline_bytes: layouts.cache_inline_bytes,
            transfers: layouts.transfers.clone(),
        };
        assert!(
            zero_transfer
                .transfers
                .contains_key(&GeneratedLayoutKey::Input)
        );
        for (transfer_key, operand) in &mut zero_transfer.transfers {
            if *transfer_key == GeneratedLayoutKey::Input {
                operand.inline_bytes = Some(0);
            }
        }
        assert_eq!(
            shape.evaluate(expression, &zero_transfer, origin),
            Err(Refusal::Source)
        );
    }

    #[test]
    fn fixed_cap_functions_keep_all_components_and_declaration_maximum() {
        let first = fixed_cap_coefficients([
            Some(0),
            Some(1),
            Some(1024),
            Some(1025),
            Some(2048),
            Some(2049),
            Some(3),
            Some(4),
            Some(5),
            Some(6),
            Some(7),
            Some(8),
            Some(9),
            Some(10),
        ])
        .unwrap();
        let ratios = admission::componentwise_source_ratios(&first, [1024, 16, 128]).unwrap();
        assert_eq!(ratios, [0, 1, 1, 2, 2, 3, 1, 1, 1, 1, 1, 1, 1, 1]);
        assert_eq!(
            maximum_ratios([ratios, [2; 14]]),
            Ok([2, 2, 2, 2, 2, 3, 2, 2, 2, 2, 2, 2, 2, 2])
        );
        assert_eq!(maximum_ratios([]), Err(Refusal::Source));
    }

    #[test]
    fn a_missing_component_refuses_even_at_an_otherwise_zero_bound() {
        for unit in 0..14 {
            let mut missing = [Some(0); 14];
            *missing.get_mut(unit).unwrap() = None;
            assert_eq!(
                fixed_cap_coefficients(missing),
                Err(Refusal::MissingUnit(unit))
            );
        }
    }
}
