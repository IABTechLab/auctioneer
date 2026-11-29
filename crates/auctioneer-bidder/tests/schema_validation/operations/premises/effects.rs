//! Checked effect DATA for the approved packet, not source or qualification.
//!
//! Inputs require the real program certificate and own invocation/lifetime
//! proofs at their caller. Unmentioned ledger components remain unproved.
//! No engine/private-standard-library body is interpreted here.

use super::{Binding, PremiseData, Refusal};
use crate::schema_validation::operations::WorkLedger;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct ProgramInputs {
    search_calls: u64,
    searched_bytes: u64,
    nfa_states: u64,
    branch_frames: u64,
    fresh_bytes: u64,
    peak_bytes: u64,
    map_buckets: u64,
    cache_histories: u64,
}

#[derive(Debug, Eq, PartialEq)]
struct ProgramEffects {
    ledger: WorkLedger,
    seed_entries: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct ScalarInputs {
    raw_utf8_bytes: u64,
    strings: u64,
    null_or_bool: u64,
    numbers: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum EffectRefusal {
    NotDerived,
    Premise(Refusal),
    Inputs,
    Overflow,
}

fn program_effects(
    _packet: &PremiseData<'_>,
    _binding: &Binding<'_>,
    _input: ProgramInputs,
) -> Result<ProgramEffects, EffectRefusal> {
    Err(EffectRefusal::NotDerived)
}

fn scalar_effects(
    _packet: &PremiseData<'_>,
    _binding: &Binding<'_>,
    _input: ScalarInputs,
) -> Result<WorkLedger, EffectRefusal> {
    Err(EffectRefusal::NotDerived)
}

fn uuid_effects(
    _packet: &PremiseData<'_>,
    _binding: &Binding<'_>,
    _length: u64,
    _calls: u64,
) -> Result<WorkLedger, EffectRefusal> {
    Err(EffectRefusal::NotDerived)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema_validation::operations::premises::{
        Premise,
        tests::{binding, packet},
        validate,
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

    #[test]
    fn program_effects_keep_units_and_intermediate_owners_disjoint() {
        let packet = packet();
        let binding = binding();
        assert!(validate(&packet, &binding, 1).is_ok());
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
    }

    #[test]
    fn search_steps_and_cache_histories_vary_independently() {
        let packet = packet();
        let binding = binding();
        let base = program_effects(&packet, &binding, input());
        assert_eq!(base.as_ref().map(|_| ()), Ok(()));
        let base = base.unwrap();
        let mut changed = input();
        changed.search_calls = 2;
        let searches = program_effects(&packet, &binding, changed).unwrap();
        assert_eq!(searches.ledger.search_transitions, Some(3_626));
        assert_eq!(searches.ledger.map_visits, Some(637));
        assert_eq!(searches.ledger.scanned_bytes, Some(8_061_544));
        assert_eq!(searches.ledger.relocated_bytes, Some(121));
        assert_eq!(searches.seed_entries, 2);
        let mut changed = input();
        changed.cache_histories = 3;
        let histories = program_effects(&packet, &binding, changed).unwrap();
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
        let mut changed = input();
        changed.nfa_states = 3;
        let states = program_effects(&packet, &binding, changed).unwrap();
        assert_eq!(states.ledger.search_transitions, Some(3_880));
        let mut changed = input();
        changed.branch_frames = 4;
        let branches = program_effects(&packet, &binding, changed).unwrap();
        assert_eq!(branches.ledger.search_transitions, Some(2_605));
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
        let packet = super::super::tests::packet();
        zero.peak_bytes = u64::MAX;
        assert_eq!(
            program_effects(&packet, &binding, zero),
            Err(EffectRefusal::Overflow)
        );
    }

    #[test]
    fn invalid_program_populations_and_each_overflow_refuse() {
        let packet = packet();
        let binding = binding();
        assert!(program_effects(&packet, &binding, input()).is_ok());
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
                searched_bytes: 65_537,
                ..input()
            },
        ] {
            assert_eq!(
                program_effects(&packet, &binding, invalid),
                Err(EffectRefusal::Inputs)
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
        }
    }

    #[test]
    fn scalar_effects_cover_only_reached_prechecked_operands() {
        let packet = packet();
        let binding = binding();
        let input = ScalarInputs {
            raw_utf8_bytes: 5,
            strings: 3,
            null_or_bool: 2,
            numbers: 4,
        };
        let result = scalar_effects(&packet, &binding, input);
        assert_eq!(result.as_ref().map(|_| ()), Ok(()));
        let result = result.unwrap();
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
    fn uuid_length_guard_precedes_dispatch_and_parse_effects() {
        let packet = packet();
        let binding = binding();
        let accepted = uuid_effects(&packet, &binding, 36, 3);
        assert_eq!(accepted.as_ref().map(|_| ()), Ok(()));
        let accepted = accepted.unwrap();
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
