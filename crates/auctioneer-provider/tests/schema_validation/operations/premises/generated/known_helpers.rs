//! The real generated helper accumulation boundary. Conditional arithmetic
//! only; callers still retain source, dependency and population applicability.

use super::super::{Refusal, RequiredConstants, check_constants, effects};
use super::{GeneratedWorkRefusal, HELPER, ITERATOR, LOOKUP, add_work};
use crate::schema_validation::work::partition::GeneratedWorkRole;

pub(super) fn accumulate(
    constants: &RequiredConstants,
    limits: [u64; 2],
    role: &GeneratedWorkRole,
    calls: u64,
    total: &mut [u64; 14],
) -> Result<bool, GeneratedWorkRefusal> {
    check_constants(constants)?;
    let [bytes, nodes] = limits;
    let (effect, axes): (_, &[usize]) = match role {
        GeneratedWorkRole::A1(helper) => (
            effects::a1_source_effects(constants, &[(*helper, calls)]),
            HELPER,
        ),
        GeneratedWorkRole::R1(chain) => (
            effects::r1_source_effects(constants, &[(chain.as_slice(), calls)]),
            HELPER,
        ),
        GeneratedWorkRole::N1(helper) => (
            effects::n1_source_effects(constants, &[(*helper, calls)]),
            HELPER,
        ),
        GeneratedWorkRole::J1 { query_bytes } => (
            effects::j1_source_effects(constants, bytes, nodes, &[(*query_bytes, calls)]),
            LOOKUP,
        ),
        GeneratedWorkRole::I1 {
            collection,
            traversals,
            successful_advances,
            is_driver: true,
            ..
        } => (
            effects::i1_source_effects(
                constants,
                &[(*collection, *traversals, *successful_advances)],
            ),
            ITERATOR,
        ),
        GeneratedWorkRole::I1 {
            is_driver: false, ..
        } => return Ok(true),
        GeneratedWorkRole::Readiness
        | GeneratedWorkRole::InputNew { .. }
        | GeneratedWorkRole::InputEarliest { .. }
        | GeneratedWorkRole::EngineSearch { .. }
        | GeneratedWorkRole::EngineConstruction
        | GeneratedWorkRole::FactoryMap { .. }
        | GeneratedWorkRole::Format(_) => return Ok(false),
    };
    let work = effect.map_err(|_error| GeneratedWorkRefusal::Premise(Refusal::HelperWork))?;
    add_work(total, &work, axes, 1)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::{GeneratedWorkRefusal, RequiredConstants, accumulate};
    use crate::schema_validation::{
        operations::{
            model::Site,
            premises::{Premise, Refusal},
        },
        work::partition::{
            AccessorHelper, GeneratedWorkRole, IteratorCollection, NumericHelper, StringHelper,
        },
    };

    #[test]
    fn a1_additions_reach_the_real_full_numeric_accumulator() {
        let constants = RequiredConstants::reviewed();
        // Synthetic prior-helper/engine DATA, never a target or source witness.
        let mut total = [11, 13, 17, 19, 0, 23, 29, 31, 0, 0, 37, 41, 43, 47];
        assert_eq!(
            accumulate(
                &constants,
                [0x0001_0000, 4_096],
                &GeneratedWorkRole::A1(AccessorHelper::Fixed),
                3,
                &mut total
            ),
            Ok(true)
        );
        assert_eq!(
            total,
            [59, 19, 17, 19, 0, 29, 29, 6_175, 0, 0, 805, 41, 811, 47]
        );
        assert_eq!(
            accumulate(
                &constants,
                [0x0001_0000, 4_096],
                &GeneratedWorkRole::A1(AccessorHelper::OptionShell),
                2,
                &mut total
            ),
            Ok(true)
        );
        assert_eq!(
            total,
            [
                91, 23, 17, 19, 0, 33, 29, 10_271, 0, 0, 1_317, 41, 1_323, 47
            ]
        );
    }

    #[test]
    fn r1_n1_j1_rows_reach_the_real_numeric_accumulator() {
        // R1=(view + base + 3*byte)*2; N1 rows *3/*2;
        // J1=(2*7+2)*5 visits, 2*(101+7*3)*5 scanned bytes.
        assert_row(
            &GeneratedWorkRole::R1(vec![
                StringHelper::BorrowedView,
                StringHelper::LiteralComparison { bytes: 3 },
            ]),
            [101, 7],
            2,
            [
                123, 33, 17, 19, 0, 39, 53, 14_367, 0, 0, 1_829, 41, 1_835, 47,
            ],
        );
        assert_row(
            &GeneratedWorkRole::N1(NumericHelper::Compare),
            [101, 7],
            3,
            [
                203, 109, 17, 19, 0, 119, 29, 24_607, 0, 0, 3_109, 41, 3_115, 47,
            ],
        );
        assert_row(
            &GeneratedWorkRole::N1(NumericHelper::Draft4Integer),
            [101, 7],
            2,
            [
                2_971, 821, 17, 19, 0, 607, 925, 379_279, 0, 0, 47_653, 41, 47_659, 47,
            ],
        );
        assert_row(
            &GeneratedWorkRole::J1 { query_bytes: 3 },
            [101, 7],
            5,
            [11, 13, 17, 99, 0, 23, 1_249, 31, 0, 0, 37, 41, 43, 47],
        );
    }

    #[test]
    fn i1_driver_rows_add_once_and_setup_alias_adds_nothing() {
        let site = Site {
            function: 7,
            lexical: vec![0, 2],
        };
        // Map: a=5+2=7, frame=2*2+7=11, map=195*5.
        assert_row(
            &GeneratedWorkRole::I1 {
                driver: site.clone(),
                collection: IteratorCollection::Map,
                traversals: 2,
                successful_advances: 5,
                is_driver: true,
            },
            [101, 7],
            2,
            [
                715, 365, 24, 994, 0, 375, 29, 2_086_943, 0, 0, 26_901, 41, 26_907, 47,
            ],
        );
        // Slice: a=4+3=7, frame=2*3+7=13; no map traversal.
        assert_row(
            &GeneratedWorkRole::I1 {
                driver: site.clone(),
                collection: IteratorCollection::Array,
                traversals: 3,
                successful_advances: 4,
                is_driver: true,
            },
            [101, 7],
            3,
            [
                843, 429, 24, 19, 0, 439, 29, 1_703_967, 0, 0, 25_829, 41, 25_835, 47,
            ],
        );
        assert_row(
            &GeneratedWorkRole::I1 {
                driver: site,
                collection: IteratorCollection::Map,
                traversals: 2,
                successful_advances: 5,
                is_driver: false,
            },
            [101, 7],
            2,
            [11, 13, 17, 19, 0, 23, 29, 31, 0, 0, 37, 41, 43, 47],
        );
    }

    fn assert_row(role: &GeneratedWorkRole, limits: [u64; 2], calls: u64, expected: [u64; 14]) {
        let constants = RequiredConstants::reviewed();
        let mut total = [11, 13, 17, 19, 0, 23, 29, 31, 0, 0, 37, 41, 43, 47];
        assert_eq!(
            accumulate(&constants, limits, role, calls, &mut total),
            Ok(true)
        );
        assert_eq!(total, expected);
    }

    #[test]
    fn helper_refusals_precede_zero_and_accumulation_overflow_refuses() {
        let mut missing = RequiredConstants::reviewed();
        missing.helpers.a1_accessor[0] = None;
        let role = GeneratedWorkRole::A1(AccessorHelper::Fixed);
        assert_eq!(
            accumulate(&missing, [0x0001_0000, 4_096], &role, 0, &mut [0; 14]),
            Err(GeneratedWorkRefusal::Premise(Refusal::MissingNumeric(
                Premise::A1
            )))
        );
        let mut total = [0; 14];
        *total.first_mut().unwrap() = u64::MAX;
        assert_eq!(
            accumulate(
                &RequiredConstants::reviewed(),
                [0x0001_0000, 4_096],
                &role,
                1,
                &mut total
            ),
            Err(GeneratedWorkRefusal::Overflow)
        );
    }
}
