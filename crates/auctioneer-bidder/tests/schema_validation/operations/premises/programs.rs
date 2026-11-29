//! Same-capture program/certificate correspondence, not premise authority.
//!
//! Finite histories are conditional caller DATA. Their association cannot
//! establish production call budgets, the full dependency tuple or any cost.
//! Certificates must be constructed from descriptor-owned patterns here, not
//! relabelled by callers. Existing outer source/capture checks still apply.

use crate::schema_build::application::CapturedSeed;
use crate::schema_residency::descriptor::ValidationView;
use crate::schema_selected_half_search::{HalfSearchCertificate, HalfSearchError};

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

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Refusal {
    NotDerived,
    Binding,
    Coverage,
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

fn associate<'a, C>(
    _programs: &[Program<'a>],
    _histories: &[History<'_>],
    _derive: impl FnMut(Program<'a>, History<'_>) -> Result<C, HalfSearchError>,
) -> Result<Vec<Association<'a, C>>, Refusal> {
    Err(Refusal::NotDerived)
}

pub(in crate::schema_validation) fn bind_current<'a>(
    seed: &CapturedSeed,
    view: ValidationView<'a>,
    _histories: &[History<'_>],
) -> Result<Vec<Association<'a, HalfSearchCertificate>>, Refusal> {
    let seed_result = crate::schema_validation::handoff::check_seed(seed, view);
    let view_result = view.recheck();
    seed_result.map_err(|_| Refusal::Binding)?;
    view_result.map_err(|_| Refusal::Binding)?;
    Err(Refusal::NotDerived)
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
        assert!(associate(&programs, &histories, witness).is_ok());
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
        assert!(associate(&programs, &histories, witness).is_ok());
        for index in 0..2 {
            for (bytes, calls, reason) in [
                (9, None, HalfSearchError::MissingSearchBudget),
                (9, Some(0), HalfSearchError::InvalidSearchBudget),
                (usize::MAX, Some(1), HalfSearchError::ProgressArithmetic),
                (
                    usize::MAX / 2 + 1,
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
    }
}
