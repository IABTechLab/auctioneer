//! Same-capture program/certificate correspondence, not premise authority.
//!
//! Finite histories are conditional caller DATA. Their association cannot
//! establish production call budgets, the full dependency tuple or any cost.
//! Certificates must be constructed from descriptor-owned patterns here, not
//! relabelled by callers. Existing outer source/capture checks still apply.

use crate::schema_build::application::CapturedSeed;
use crate::schema_residency::descriptor::ValidationView;
use crate::schema_selected_half_search::{CounterBound, HalfSearchCertificate, HalfSearchError};
use crate::schema_validation::{
    handoff::{SourceInputs, check_seed},
    work,
};
use regex_automata::meta::Config;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Program<'a> {
    identity: &'a str,
    pattern: &'a str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct History<'a> {
    pub identity: &'a str,
    pub pattern: &'a str,
    pub input_bytes: usize,
    pub calls: Option<usize>,
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct Association<'a, C> {
    pub identity: &'a str,
    pub pattern: &'a str,
    pub certificate: C,
}

// Original, conditional input DATA. Native certificate byte/layout values
// remain native-only; this structure neither prices work nor certifies guests.
pub(in crate::schema_validation) struct CurrentPrograms<'a> {
    pub histories: work::SourceHistories,
    pub certificates: Vec<Association<'a, HalfSearchCertificate>>,
    pub configurations: Vec<(&'a str, &'a Config)>,
}

pub(in crate::schema_validation) struct CurrentProgramInspection<'a> {
    pub calls: work::SourceCallCensus,
    pub programs: Result<CurrentPrograms<'a>, Refusal>,
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Refusal {
    Binding,
    Coverage,
    SourceHistory(work::HistoryRefusal),
    HistoryWidth,
    Pattern(String),
    History {
        program: String,
        reason: HalfSearchError,
    },
    Certificate {
        program: String,
        reason: HalfSearchError,
    },
}

pub(in crate::schema_validation) fn current_programs<'a>(
    inputs: &SourceInputs<'_>,
    seed: &CapturedSeed,
    view: ValidationView<'a>,
) -> Result<CurrentPrograms<'a>, Refusal> {
    inspect_current_programs(inputs, seed, view)?.programs
}

pub(in crate::schema_validation) fn inspect_current_programs<'a>(
    inputs: &SourceInputs<'_>,
    seed: &CapturedSeed,
    view: ValidationView<'a>,
) -> Result<CurrentProgramInspection<'a>, Refusal> {
    let inspection =
        work::inspect_source_histories(inputs, seed, view).map_err(Refusal::SourceHistory)?;
    Ok(CurrentProgramInspection {
        calls: inspection.calls,
        programs: bind_inspected_programs(seed, view, inspection.histories),
    })
}

fn bind_inspected_programs<'a>(
    seed: &CapturedSeed,
    view: ValidationView<'a>,
    source_histories: Result<work::SourceHistories, work::HistoryRefusal>,
) -> Result<CurrentPrograms<'a>, Refusal> {
    let histories = source_histories.map_err(Refusal::SourceHistory)?;
    let supplied = histories
        .searches
        .iter()
        .map(|row| {
            Ok(History {
                identity: &row.identity,
                pattern: &row.pattern,
                input_bytes: usize::try_from(row.input_bytes)
                    .map_err(|_error| Refusal::HistoryWidth)?,
                calls: Some(usize::try_from(row.calls).map_err(|_error| Refusal::HistoryWidth)?),
            })
        })
        .collect::<Result<Vec<_>, Refusal>>()?;
    let certificates = bind_current(seed, view, &supplied)?;
    if certificates.iter().any(|row| {
        row.certificate.work_dimensions.nfa.states == 0
            || row.certificate.work_dimensions.map_buckets == 0
    }) {
        return Err(Refusal::Coverage);
    }
    Ok(CurrentPrograms {
        histories,
        certificates,
        configurations: view.program_configurations().collect(),
    })
}

fn associate<'a, C>(
    programs: &[Program<'a>],
    histories: &[History<'_>],
    mut derive: impl FnMut(Program<'a>, History<'_>) -> Result<C, HalfSearchError>,
) -> Result<Vec<Association<'a, C>>, Refusal> {
    if programs.is_empty() || programs.len() != histories.len() {
        return Err(Refusal::Coverage);
    }
    let mut expected = BTreeSet::new();
    for program in programs {
        if program.identity.is_empty()
            || program.pattern.is_empty()
            || !expected.insert(program.identity)
        {
            return Err(Refusal::Coverage);
        }
    }
    let mut supplied = BTreeMap::new();
    for history in histories {
        if !expected.contains(history.identity)
            || supplied.insert(history.identity, *history).is_some()
        {
            return Err(Refusal::Coverage);
        }
    }
    // Complete correspondence and history checks precede every constructor.
    let mut checked = Vec::with_capacity(programs.len());
    for program in programs {
        let history = supplied
            .get(program.identity)
            .copied()
            .ok_or(Refusal::Coverage)?;
        if history.pattern != program.pattern {
            return Err(Refusal::Pattern(program.identity.to_owned()));
        }
        CounterBound::new(history.input_bytes, history.calls, usize::MAX).map_err(|reason| {
            Refusal::History {
                program: program.identity.to_owned(),
                reason,
            }
        })?;
        checked.push((*program, history));
    }
    checked
        .into_iter()
        .map(|(program, history)| {
            let certificate = derive(program, history).map_err(|reason| Refusal::Certificate {
                program: program.identity.to_owned(),
                reason,
            })?;
            Ok(Association {
                identity: program.identity,
                pattern: program.pattern,
                certificate,
            })
        })
        .collect()
}

fn associate_checked<'a, C>(
    programs: &[Program<'a>],
    histories: &[History<'_>],
    mut recheck: impl FnMut() -> Result<(), Refusal>,
    derive: impl FnMut(Program<'a>, History<'_>) -> Result<C, HalfSearchError>,
) -> Result<Vec<Association<'a, C>>, Refusal> {
    recheck()?;
    let provisional = associate(programs, histories, derive);
    recheck()?;
    provisional
}

pub(in crate::schema_validation) fn bind_current<'a>(
    seed: &CapturedSeed,
    view: ValidationView<'a>,
    histories: &[History<'_>],
) -> Result<Vec<Association<'a, HalfSearchCertificate>>, Refusal> {
    let programs = view
        .programs()
        .map(|(identity, pattern, _)| Program { identity, pattern })
        .collect::<Vec<_>>();
    associate_checked(
        &programs,
        histories,
        || {
            let seed_result = check_seed(seed, view);
            let view_result = view.recheck();
            seed_result.map_err(|_error| Refusal::Binding)?;
            view_result.map_err(|_error| Refusal::Binding)
        },
        |program, history| {
            HalfSearchCertificate::from_pattern(program.pattern, history.input_bytes, history.calls)
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn programs() -> [Program<'static>; 2] {
        [
            Program {
                identity: "fake_generated",
                pattern: "^a+$",
            },
            Program {
                identity: "fake_hostname",
                pattern: "^b+$",
            },
        ]
    }

    fn histories() -> [History<'static>; 2] {
        [
            History {
                identity: "fake_generated",
                pattern: "^a+$",
                input_bytes: 17,
                calls: Some(2),
            },
            History {
                identity: "fake_hostname",
                pattern: "^b+$",
                input_bytes: 5,
                calls: Some(3),
            },
        ]
    }

    fn witness(
        program: Program<'_>,
        history: History<'_>,
    ) -> Result<(usize, Option<usize>), HalfSearchError> {
        if program.identity != history.identity || program.pattern != history.pattern {
            return Err(HalfSearchError::Configuration);
        }
        Ok((history.input_bytes, history.calls))
    }

    #[test]
    fn descriptor_order_and_exact_patterns_drive_certificate_construction() {
        let programs = programs();
        let histories = histories();
        let mut calls = Vec::new();
        let result = associate(
            &programs,
            &[histories[1], histories[0]],
            |program, history| {
                calls.push((program, history.input_bytes, history.calls));
                witness(program, history)
            },
        );
        assert_eq!(
            result,
            Ok(vec![
                Association {
                    identity: "fake_generated",
                    pattern: "^a+$",
                    certificate: (17, Some(2))
                },
                Association {
                    identity: "fake_hostname",
                    pattern: "^b+$",
                    certificate: (5, Some(3))
                },
            ])
        );
        assert_eq!(
            calls,
            [(programs[0], 17, Some(2)), (programs[1], 5, Some(3))]
        );
        for index in 0..2 {
            let mut changed = histories;
            assert_eq!(changed[index].pattern, programs[index].pattern);
            changed[index].pattern = "^changed+$";
            let refused = associate(&programs, &changed, |_, _| -> Result<(), HalfSearchError> {
                panic!("pattern drift must precede every certificate call")
            });
            assert_eq!(
                refused,
                Err(Refusal::Pattern(programs[index].identity.into()))
            );
        }
    }

    #[test]
    fn every_program_requires_one_history_before_any_certificate_call() {
        let programs = programs();
        let histories = histories();
        assert_eq!(
            associate(&programs, &histories, witness)
                .as_ref()
                .map(|_| ()),
            Ok(())
        );
        let mut variants = vec![Vec::new()];
        for index in 0..2 {
            let mut missing = histories.to_vec();
            assert_eq!(missing.remove(index), histories[index]);
            variants.push(missing);
            let mut duplicate = histories.to_vec();
            duplicate.push(histories[index]);
            variants.push(duplicate);
            let mut substituted = histories.to_vec();
            assert_eq!(substituted[index].identity, programs[index].identity);
            substituted[index].identity = "fake_unowned";
            variants.push(substituted);
        }
        let mut extra = histories.to_vec();
        extra.push(History {
            identity: "fake_extra",
            ..histories[0]
        });
        variants.push(extra);
        let equal_count_duplicate = vec![histories[0], histories[0]];
        assert_eq!(equal_count_duplicate.len(), histories.len());
        variants.push(equal_count_duplicate);
        for changed in variants {
            assert_ne!(changed.as_slice(), histories.as_slice());
            assert_eq!(
                associate(&programs, &changed, |_, _| -> Result<(), HalfSearchError> {
                    panic!("coverage refusal must precede every certificate call")
                }),
                Err(Refusal::Coverage)
            );
        }
        for expected in [vec![], vec![programs[0], programs[0]]] {
            assert_eq!(
                associate(&expected, &histories, witness),
                Err(Refusal::Coverage)
            );
        }
    }

    #[test]
    fn finite_histories_refuse_missing_zero_and_overflow_before_derivation() {
        let programs = programs();
        let histories = histories();
        assert_eq!(
            associate(&programs, &histories, witness)
                .as_ref()
                .map(|_| ()),
            Ok(())
        );
        for index in 0..2 {
            for (bytes, calls, reason) in [
                (9, None, HalfSearchError::MissingSearchBudget),
                (9, Some(0), HalfSearchError::InvalidSearchBudget),
                (usize::MAX, Some(1), HalfSearchError::ProgressArithmetic),
                (
                    usize::MAX.checked_div(2).unwrap().checked_add(1).unwrap(),
                    Some(2),
                    HalfSearchError::ProgressArithmetic,
                ),
            ] {
                let mut changed = histories;
                changed[index].input_bytes = bytes;
                changed[index].calls = calls;
                assert_ne!(changed[index], histories[index]);
                assert_eq!(
                    associate(&programs, &changed, |_, _| -> Result<(), HalfSearchError> {
                        panic!("all history bounds must be checked before derivation")
                    }),
                    Err(Refusal::History {
                        program: programs[index].identity.into(),
                        reason
                    })
                );
            }
        }
        let errors: [fn() -> HalfSearchError; 3] = [
            || HalfSearchError::Strategy,
            || HalfSearchError::EmptyMatches,
            || HalfSearchError::Configuration,
        ];
        for reason in errors {
            let refused = associate(&programs, &histories, |program, _| {
                if program.identity == "fake_hostname" {
                    Err(reason())
                } else {
                    Ok(())
                }
            });
            assert_eq!(
                refused,
                Err(Refusal::Certificate {
                    program: "fake_hostname".into(),
                    reason: reason()
                })
            );
        }
    }

    #[test]
    fn identical_patterns_do_not_merge_distinct_program_histories() {
        let programs = [
            Program {
                identity: "fake_first",
                pattern: "^shared+$",
            },
            Program {
                identity: "fake_second",
                pattern: "^shared+$",
            },
        ];
        let histories = [
            History {
                identity: "fake_first",
                pattern: "^shared+$",
                input_bytes: 3,
                calls: Some(2),
            },
            History {
                identity: "fake_second",
                pattern: "^shared+$",
                input_bytes: 11,
                calls: Some(7),
            },
        ];
        assert_eq!(
            associate(&programs, &histories, witness),
            Ok(vec![
                Association {
                    identity: "fake_first",
                    pattern: "^shared+$",
                    certificate: (3, Some(2))
                },
                Association {
                    identity: "fake_second",
                    pattern: "^shared+$",
                    certificate: (11, Some(7))
                },
            ])
        );
        assert_binding_and_nonempty_controls(programs, histories);
    }

    fn assert_binding_and_nonempty_controls(
        programs: [Program<'_>; 2],
        histories: [History<'_>; 2],
    ) {
        // A returned constructor error still closes the same binding window.
        for closing_failure in [false, true] {
            let mut checks = Vec::new();
            let mut constructors = Vec::new();
            let result = associate_checked(
                &programs,
                &histories,
                || {
                    checks.push(());
                    if closing_failure && checks.len() == 2 {
                        Err(Refusal::Binding)
                    } else {
                        Ok(())
                    }
                },
                |program, _| -> Result<(), HalfSearchError> {
                    constructors.push(program.identity);
                    Err(HalfSearchError::Strategy)
                },
            );
            assert_eq!(checks.len(), 2);
            assert_eq!(constructors, ["fake_first"]);
            assert_eq!(
                result,
                Err(if closing_failure {
                    Refusal::Binding
                } else {
                    Refusal::Certificate {
                        program: "fake_first".into(),
                        reason: HalfSearchError::Strategy,
                    }
                })
            );
        }
        let mut checks = Vec::new();
        assert_eq!(
            associate_checked(
                &programs,
                &histories,
                || {
                    checks.push(());
                    Err(Refusal::Binding)
                },
                |_, _| -> Result<(), HalfSearchError> {
                    panic!("opening refusal must precede construction")
                }
            ),
            Err(Refusal::Binding)
        );
        assert_eq!(checks.len(), 1);
        assert_eq!(
            associate(&[], &[], |_, _| -> Result<(), HalfSearchError> {
                panic!("an empty roster is not a vacuous association")
            }),
            Err(Refusal::Coverage)
        );
        for empty_identity in [false, true] {
            let mut invalid_programs = programs;
            let mut invalid_histories = histories;
            if empty_identity {
                assert!(!invalid_programs[0].identity.is_empty());
                invalid_programs[0].identity = "";
                invalid_histories[0].identity = "";
            } else {
                assert!(!invalid_programs[0].pattern.is_empty());
                invalid_programs[0].pattern = "";
                invalid_histories[0].pattern = "";
            }
            assert_eq!(
                associate(
                    &invalid_programs,
                    &invalid_histories,
                    |_, _| -> Result<(), HalfSearchError> {
                        panic!("empty labels refuse even when both inputs agree")
                    }
                ),
                Err(Refusal::Coverage)
            );
        }
    }
}
