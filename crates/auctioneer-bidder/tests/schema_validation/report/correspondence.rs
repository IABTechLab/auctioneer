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
        coefficient_functions(
            evaluated
                .declarations
                .iter()
                .map(|(key, work)| (key.clone(), work.components())),
            self.policy,
        )
    }
}

fn coefficient_functions(
    declarations: impl IntoIterator<Item = (Declaration, [Option<u64>; 14])>,
    policy: [u64; 3],
) -> Result<EvaluatedShape, Refusal> {
    let mut coefficients = BTreeMap::new();
    let mut declaration_ratios = BTreeMap::new();
    for (key, components) in declarations {
        // Fixed-cap lifting is inside the complete kernel. b=c=0 does not
        // omit byte/node work or select a target layout.
        let rows = fixed_cap_coefficients(components)?;
        let ratios = admission::componentwise_source_ratios(&rows, policy)
            .map_err(|_error| Refusal::Arithmetic)?;
        if coefficients.insert(key.clone(), rows).is_some()
            || declaration_ratios.insert(key, ratios).is_some()
        {
            return Err(Refusal::Source);
        }
    }
    let component_maxima = maximum_ratios(declaration_ratios.values().copied())?;
    Ok(EvaluatedShape {
        coefficients,
        declaration_ratios,
        component_maxima,
    })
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
    use crate::schema_validation::stack::FormatFunction;
    use crate::schema_validation::work::partition::{
        GeneratedBodyWorkInputs, GeneratedWorkRole as Role, PropertyNonJson,
    };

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
        assert_positive_layout_deltas(shape, expression, layouts, origin);
    }

    fn transfer_copies(
        key: &GeneratedLayoutKey,
        declaration: &(String, String),
        body: &GeneratedBodyWorkInputs,
    ) -> u64 {
        let format_calls = |function| {
            body.boundaries
                .iter()
                .filter(|row| {
                    matches!(
                        (function, &row.role),
                        (
                            FormatFunction::Uuid,
                            Role::Format(PropertyNonJson::UuidBytes)
                        ) | (
                            FormatFunction::Hostname,
                            Role::Format(PropertyNonJson::HostnameBytes)
                        )
                    )
                })
                .map(|row| row.invocations_upper)
                .sum::<u64>()
        };
        let (calls, multiplier) = match key {
            GeneratedLayoutKey::Input => (
                body.boundaries
                    .iter()
                    .filter_map(|row| {
                        matches!(row.role, Role::InputNew { .. }).then_some(row.invocations_upper)
                    })
                    .sum::<u64>()
                    .checked_add(format_calls(FormatFunction::Hostname))
                    .unwrap(),
                4,
            ),
            GeneratedLayoutKey::UuidSlice
            | GeneratedLayoutKey::UuidOut
            | GeneratedLayoutKey::UuidResult => (format_calls(FormatFunction::Uuid), 4),
            GeneratedLayoutKey::Environment {
                owner,
                marker,
                site,
            } => {
                if (owner, marker) != (&declaration.0, &declaration.1) {
                    return 0;
                }
                (
                    body.environments
                        .iter()
                        .filter(|environment| &environment.site == site)
                        .map(|environment| environment.creations_upper)
                        .sum::<u64>(),
                    5,
                )
            }
            GeneratedLayoutKey::FormatEnvironment { function, .. } => (format_calls(*function), 5),
            GeneratedLayoutKey::FactoryCache { owner, marker, .. } => {
                if (owner, marker) != (&declaration.0, &declaration.1) {
                    return 0;
                }
                (
                    body.boundaries
                        .iter()
                        .filter_map(|row| {
                            matches!(row.role, Role::FactoryMap { .. })
                                .then_some(row.invocations_upper)
                        })
                        .sum::<u64>(),
                    4,
                )
            }
            GeneratedLayoutKey::MetaCache => {
                panic!("cache backing is not a representation transfer")
            }
        };
        calls.checked_mul(multiplier).unwrap()
    }

    fn assert_positive_layout_deltas(
        shape: &SourceShape,
        expression: &symbolic::Work<'_>,
        layouts: &GeneratedWorkLayouts,
        origin: &CoordinatorSourceWork,
    ) {
        let baseline = shape.evaluate(expression, layouts, origin).unwrap();
        assert!(!layouts.transfers.is_empty());
        for (key, operand) in &layouts.transfers {
            for delta in [7, 19] {
                let mut changed = GeneratedWorkLayouts {
                    cache_inline_bytes: layouts.cache_inline_bytes,
                    transfers: layouts.transfers.clone(),
                };
                changed.transfers.get_mut(key).unwrap().inline_bytes =
                    Some(operand.inline_bytes.unwrap().checked_add(delta).unwrap());
                let evaluated = shape.evaluate(expression, &changed, origin).unwrap();
                let mut expected_max = [0_u64; 14];
                let mut changed_declarations = 0_usize;
                for (declaration, body) in &expression.source.declarations {
                    let copied = transfer_copies(key, declaration, body)
                        .checked_mul(delta)
                        .unwrap();
                    changed_declarations = changed_declarations
                        .checked_add(usize::from(copied > 0))
                        .unwrap();
                    for (unit, maximum) in expected_max.iter_mut().enumerate() {
                        let expected = baseline.coefficients[declaration][unit][0]
                            .unwrap()
                            .checked_add(if unit == 7 { copied } else { 0 })
                            .unwrap();
                        assert_eq!(
                            evaluated.coefficients[declaration][unit],
                            [Some(expected), Some(0), Some(0)],
                            "{key:?}/{declaration:?}/unit {unit}"
                        );
                        let ratio = expected
                            .checked_div(1024)
                            .unwrap()
                            .checked_add(u64::from(expected.checked_rem(1024).unwrap() != 0))
                            .unwrap();
                        assert_eq!(evaluated.declaration_ratios[declaration][unit], ratio);
                        *maximum = (*maximum).max(ratio);
                    }
                }
                assert!(
                    changed_declarations > 0,
                    "every transfer has an actual declaration consumer: {key:?}"
                );
                assert_eq!(evaluated.component_maxima, expected_max);
            }
        }
    }

    #[test]
    fn fake_declaration_coefficients_and_q_have_an_independent_literal_oracle() {
        let first = ("fake_schema".into(), "FakeParameters".into());
        let second = ("fake_other".into(), "OtherParameters".into());
        // Toy declaration: 2 own visits, one scalar, and four 3-byte
        // representation handoffs. No generated-kernel evaluator is the oracle.
        let actual = super::coefficient_functions(
            [
                (
                    first.clone(),
                    [2, 0, 0, 0, 0, 1, 0, 12, 0, 0, 4, 0, 0, 0].map(Some),
                ),
                (
                    second.clone(),
                    [0, 1025, 0, 0, 0, 0, 0, 2049, 0, 0, 0, 0, 0, 0].map(Some),
                ),
            ],
            [1024, 16, 128],
        )
        .unwrap();
        assert_eq!(
            actual.coefficients[&first],
            [2, 0, 0, 0, 0, 1, 0, 12, 0, 0, 4, 0, 0, 0].map(|value| [
                Some(value),
                Some(0),
                Some(0)
            ])
        );
        assert_eq!(
            actual.declaration_ratios[&first],
            [1, 0, 0, 0, 0, 1, 0, 1, 0, 0, 1, 0, 0, 0]
        );
        assert_eq!(
            actual.declaration_ratios[&second],
            [0, 2, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!(
            actual.component_maxima,
            [1, 2, 0, 0, 0, 1, 0, 3, 0, 0, 1, 0, 0, 0]
        );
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
