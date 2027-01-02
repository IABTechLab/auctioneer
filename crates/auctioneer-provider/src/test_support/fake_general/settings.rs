//! A finite typed fixture configuration, never a raw JSON execution program.

use super::{FakeGeneralProgram, Predicate, ProcessedProgram, ReceiverProgram, SelectionProgram};
use crate::ModuleConfigError;
use crate::general::Precision;
use auctioneer_config::modules::GeneralFact;

/// Borrowed concrete fields shared by pure validation and the test factory.
/// The resulting program owns only closed effects and integer indices.
#[derive(Clone, Copy, Default)]
pub struct FakeGeneralSettingsView<'a> {
    pub forbid_construction: bool,
    pub processed_action: Option<&'a str>,
    pub processed_when: Option<&'a str>,
    pub processed_index: Option<i64>,
    pub receiver_action: Option<&'a str>,
    pub receiver_when: Option<&'a str>,
    pub raw_action: Option<&'a str>,
    pub raw_index: Option<i64>,
    pub aggregate_action: Option<&'a str>,
    pub aggregate_index: Option<i64>,
    pub final_selected: Option<i64>,
}

/// Convert only the declared finite test effects, without constructing a module.
///
/// # Errors
/// Refuses unknown effects, unused operands and missing/negative indices with
/// fixed field/reason identifiers, never rejected text or credential references.
pub fn program_from_settings(
    settings: FakeGeneralSettingsView<'_>,
) -> Result<FakeGeneralProgram, ModuleConfigError> {
    let processed = match settings.processed_action.unwrap_or("continue") {
        "continue" | "block_receiver_names" => {
            absent(settings.processed_when, "processed_when")?;
            absent(settings.processed_index, "processed_index")?;
            if settings.processed_action == Some("block_receiver_names") {
                ProcessedProgram::BlockReceiverNames
            } else {
                ProcessedProgram::Continue
            }
        }
        "reject" => {
            absent(settings.processed_index, "processed_index")?;
            ProcessedProgram::Reject {
                when: predicate(settings.processed_when, "processed_when")?,
            }
        }
        "exclude" => ProcessedProgram::Exclude {
            when: predicate(settings.processed_when, "processed_when")?,
            original_index: index(settings.processed_index, "processed_index")?,
        },
        _ => return Err(invalid("processed_action")),
    };
    let receiver = match settings.receiver_action.unwrap_or("continue") {
        "continue" | "block_receiver_name" => {
            absent(settings.receiver_when, "receiver_when")?;
            if settings.receiver_action == Some("block_receiver_name") {
                ReceiverProgram::BlockReceiverName
            } else {
                ReceiverProgram::Continue
            }
        }
        "reject" if settings.receiver_when == Some("first_original_receiver") => {
            ReceiverProgram::RejectOriginalReceiver(0)
        }
        "reject" => ReceiverProgram::Reject {
            when: predicate(settings.receiver_when, "receiver_when")?,
        },
        _ => return Err(invalid("receiver_action")),
    };
    Ok(FakeGeneralProgram {
        forbid_construction: settings.forbid_construction,
        processed,
        receiver,
        raw_response: selection(
            settings.raw_action,
            settings.raw_index,
            "raw_action",
            "raw_index",
        )?,
        aggregate: selection(
            settings.aggregate_action,
            settings.aggregate_index,
            "aggregate_action",
            "aggregate_index",
        )?,
        final_selected: settings
            .final_selected
            .map(|value| index(Some(value), "final_selected"))
            .transpose()?,
    })
}

const fn invalid(field: &'static str) -> ModuleConfigError {
    ModuleConfigError {
        field,
        reason: "invalid_fake_program",
    }
}

fn absent<T: Copy>(value: Option<T>, field: &'static str) -> Result<(), ModuleConfigError> {
    if value.is_some() {
        Err(invalid(field))
    } else {
        Ok(())
    }
}

fn index(value: Option<i64>, field: &'static str) -> Result<usize, ModuleConfigError> {
    value
        .and_then(|number| usize::try_from(number).ok())
        .ok_or_else(|| invalid(field))
}

fn predicate(value: Option<&str>, field: &'static str) -> Result<Predicate, ModuleConfigError> {
    match value.unwrap_or("always") {
        "always" => Ok(Predicate::Always),
        "absent_user_id" => Ok(Predicate::Absent(GeneralFact::UserId)),
        "present_user_id" => Ok(Predicate::Present(GeneralFact::UserId)),
        "absent_ipv4" => Ok(Predicate::Absent(GeneralFact::DeviceIpv4)),
        "present_ipv4" => Ok(Predicate::Present(GeneralFact::DeviceIpv4)),
        "present_exact_ipv4" => Ok(Predicate::PresentWithPrecision(
            GeneralFact::DeviceIpv4,
            Precision::Exact,
        )),
        "present_coarse_ipv4" => Ok(Predicate::PresentWithPrecision(
            GeneralFact::DeviceIpv4,
            Precision::Coarse,
        )),
        _ => Err(invalid(field)),
    }
}

fn selection(
    action: Option<&str>,
    value: Option<i64>,
    action_field: &'static str,
    index_field: &'static str,
) -> Result<SelectionProgram, ModuleConfigError> {
    match action.unwrap_or("continue") {
        "continue" => {
            absent(value, index_field)?;
            Ok(SelectionProgram::Continue)
        }
        "error" => {
            absent(value, index_field)?;
            Ok(SelectionProgram::Error)
        }
        "keep" => Ok(SelectionProgram::Keep(index(value, index_field)?)),
        "exclude" => Ok(SelectionProgram::Exclude(index(value, index_field)?)),
        "ignore_invalid" => Ok(SelectionProgram::IgnoreInvalid(index(value, index_field)?)),
        "states" if action_field == "aggregate_action" => Ok(
            SelectionProgram::VerifyBlockingReceivers(index(value, index_field)?),
        ),
        _ => Err(invalid(action_field)),
    }
}

#[cfg(test)]
mod tests {
    use super::{FakeGeneralSettingsView, program_from_settings};
    use crate::ModuleConfigError;
    use crate::general::Precision;
    use crate::test_support::fake_general::{
        FakeGeneralProgram, Predicate, ProcessedProgram, ReceiverProgram, SelectionProgram,
    };
    use auctioneer_config::modules::GeneralFact;

    #[test]
    fn typed_settings_convert_every_stage_without_retaining_authoring_strings() {
        let program = {
            let processed = String::from("exclude");
            let receiver = String::from("reject");
            program_from_settings(FakeGeneralSettingsView {
                forbid_construction: true,
                processed_action: Some(&processed),
                processed_when: Some("present_user_id"),
                processed_index: Some(7),
                receiver_action: Some(&receiver),
                receiver_when: Some("present_exact_ipv4"),
                raw_action: Some("keep"),
                raw_index: Some(11),
                aggregate_action: Some("exclude"),
                aggregate_index: Some(13),
                final_selected: Some(17),
            })
            .unwrap()
        };
        assert_eq!(
            program,
            FakeGeneralProgram {
                forbid_construction: true,
                processed: ProcessedProgram::Exclude {
                    when: Predicate::Present(GeneralFact::UserId),
                    original_index: 7,
                },
                receiver: ReceiverProgram::Reject {
                    when: Predicate::PresentWithPrecision(
                        GeneralFact::DeviceIpv4,
                        Precision::Exact
                    ),
                },
                raw_response: SelectionProgram::Keep(11),
                aggregate: SelectionProgram::Exclude(13),
                final_selected: Some(17),
            }
        );
    }

    #[test]
    fn typed_settings_pin_each_closed_predicate_at_both_request_stages() {
        for (text, expected) in [
            ("always", Predicate::Always),
            ("absent_user_id", Predicate::Absent(GeneralFact::UserId)),
            ("present_user_id", Predicate::Present(GeneralFact::UserId)),
            ("absent_ipv4", Predicate::Absent(GeneralFact::DeviceIpv4)),
            ("present_ipv4", Predicate::Present(GeneralFact::DeviceIpv4)),
            (
                "present_exact_ipv4",
                Predicate::PresentWithPrecision(GeneralFact::DeviceIpv4, Precision::Exact),
            ),
            (
                "present_coarse_ipv4",
                Predicate::PresentWithPrecision(GeneralFact::DeviceIpv4, Precision::Coarse),
            ),
        ] {
            let program = program_from_settings(FakeGeneralSettingsView {
                processed_action: Some("reject"),
                processed_when: Some(text),
                receiver_action: Some("reject"),
                receiver_when: Some(text),
                ..FakeGeneralSettingsView::default()
            })
            .unwrap();
            assert_eq!(
                program.processed,
                ProcessedProgram::Reject { when: expected }
            );
            assert_eq!(program.receiver, ReceiverProgram::Reject { when: expected });
        }
    }

    #[test]
    fn typed_settings_cover_blocking_error_and_ignored_action_modes() {
        let program = program_from_settings(FakeGeneralSettingsView {
            processed_action: Some("block_receiver_names"),
            receiver_action: Some("block_receiver_name"),
            raw_action: Some("error"),
            aggregate_action: Some("ignore_invalid"),
            aggregate_index: Some(99),
            final_selected: Some(0),
            ..FakeGeneralSettingsView::default()
        })
        .unwrap();
        assert_eq!(program.processed, ProcessedProgram::BlockReceiverNames);
        assert_eq!(program.receiver, ReceiverProgram::BlockReceiverName);
        assert_eq!(program.raw_response, SelectionProgram::Error);
        assert_eq!(program.aggregate, SelectionProgram::IgnoreInvalid(99));
        assert_eq!(program.final_selected, Some(0));
        assert_eq!(
            program_from_settings(FakeGeneralSettingsView::default()).unwrap(),
            FakeGeneralProgram::default()
        );
    }

    #[test]
    fn typed_settings_convert_first_original_receiver_without_new_operands() {
        let program = program_from_settings(FakeGeneralSettingsView {
            receiver_action: Some("reject"),
            receiver_when: Some("first_original_receiver"),
            ..FakeGeneralSettingsView::default()
        })
        .unwrap();
        assert_eq!(
            program,
            FakeGeneralProgram {
                receiver: ReceiverProgram::RejectOriginalReceiver(0),
                ..FakeGeneralProgram::default()
            }
        );
    }

    #[test]
    fn typed_settings_refuse_receiver_identity_predicate_outside_its_closed_form() {
        for text in [
            "first_original_receiver ",
            "first_original_receiver:1",
            "first_original_receivers",
        ] {
            invalid(
                FakeGeneralSettingsView {
                    receiver_action: Some("reject"),
                    receiver_when: Some(text),
                    ..FakeGeneralSettingsView::default()
                },
                "receiver_when",
            );
        }
        invalid(
            FakeGeneralSettingsView {
                processed_action: Some("reject"),
                processed_when: Some("first_original_receiver"),
                ..FakeGeneralSettingsView::default()
            },
            "processed_when",
        );
        for action in [None, Some("continue"), Some("block_receiver_name")] {
            invalid(
                FakeGeneralSettingsView {
                    receiver_action: action,
                    receiver_when: Some("first_original_receiver"),
                    ..FakeGeneralSettingsView::default()
                },
                "receiver_when",
            );
        }
    }

    fn invalid(view: FakeGeneralSettingsView<'_>, field: &'static str) {
        let error = program_from_settings(view).unwrap_err();
        assert_eq!(
            error,
            ModuleConfigError {
                field,
                reason: "invalid_fake_program"
            }
        );
        assert_eq!(
            error.to_string(),
            format!("module configuration invalid: {field} (invalid_fake_program)")
        );
    }

    #[test]
    fn typed_settings_refuse_unknown_words_without_echoing_them() {
        for text in ["untrusted-secret-value", "Reject", "", "user.id"] {
            invalid(
                FakeGeneralSettingsView {
                    processed_action: Some(text),
                    ..Default::default()
                },
                "processed_action",
            );
            invalid(
                FakeGeneralSettingsView {
                    receiver_action: Some(text),
                    ..Default::default()
                },
                "receiver_action",
            );
            invalid(
                FakeGeneralSettingsView {
                    raw_action: Some(text),
                    ..Default::default()
                },
                "raw_action",
            );
            invalid(
                FakeGeneralSettingsView {
                    aggregate_action: Some(text),
                    ..Default::default()
                },
                "aggregate_action",
            );
            invalid(
                FakeGeneralSettingsView {
                    processed_action: Some("reject"),
                    processed_when: Some(text),
                    ..Default::default()
                },
                "processed_when",
            );
            invalid(
                FakeGeneralSettingsView {
                    receiver_action: Some("reject"),
                    receiver_when: Some(text),
                    ..Default::default()
                },
                "receiver_when",
            );
        }
    }

    #[test]
    fn typed_settings_refuse_missing_negative_and_unused_indices() {
        for index in [None, Some(-1), Some(i64::MIN)] {
            invalid(
                FakeGeneralSettingsView {
                    processed_action: Some("exclude"),
                    processed_index: index,
                    ..Default::default()
                },
                "processed_index",
            );
            for action in ["keep", "exclude", "ignore_invalid"] {
                invalid(
                    FakeGeneralSettingsView {
                        raw_action: Some(action),
                        raw_index: index,
                        ..Default::default()
                    },
                    "raw_index",
                );
                invalid(
                    FakeGeneralSettingsView {
                        aggregate_action: Some(action),
                        aggregate_index: index,
                        ..Default::default()
                    },
                    "aggregate_index",
                );
            }
        }
        invalid(
            FakeGeneralSettingsView {
                final_selected: Some(-1),
                ..Default::default()
            },
            "final_selected",
        );
        invalid(
            FakeGeneralSettingsView {
                processed_index: Some(0),
                ..Default::default()
            },
            "processed_index",
        );
        invalid(
            FakeGeneralSettingsView {
                processed_action: Some("reject"),
                processed_index: Some(0),
                ..Default::default()
            },
            "processed_index",
        );
        for action in [None, Some("continue"), Some("error")] {
            invalid(
                FakeGeneralSettingsView {
                    raw_action: action,
                    raw_index: Some(0),
                    ..Default::default()
                },
                "raw_index",
            );
            invalid(
                FakeGeneralSettingsView {
                    aggregate_action: action,
                    aggregate_index: Some(0),
                    ..Default::default()
                },
                "aggregate_index",
            );
        }
    }

    #[test]
    fn typed_settings_refuse_unused_predicates_instead_of_silently_ignoring_them() {
        for action in [None, Some("continue"), Some("block_receiver_names")] {
            invalid(
                FakeGeneralSettingsView {
                    processed_action: action,
                    processed_when: Some("always"),
                    ..Default::default()
                },
                "processed_when",
            );
        }
        for action in [None, Some("continue"), Some("block_receiver_name")] {
            invalid(
                FakeGeneralSettingsView {
                    receiver_action: action,
                    receiver_when: Some("always"),
                    ..Default::default()
                },
                "receiver_when",
            );
        }
    }
}
