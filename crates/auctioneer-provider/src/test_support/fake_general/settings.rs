//! A finite typed fixture configuration, never a raw JSON execution program.

use super::FakeGeneralProgram;
use crate::ModuleConfigError;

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
pub const fn program_from_settings(
    _settings: FakeGeneralSettingsView<'_>,
) -> Result<FakeGeneralProgram, ModuleConfigError> {
    Ok(FakeGeneralProgram {
        forbid_construction: false,
        processed: super::ProcessedProgram::Continue,
        receiver: super::ReceiverProgram::Continue,
        raw_response: super::SelectionProgram::Continue,
        aggregate: super::SelectionProgram::Continue,
        final_selected: None,
    })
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
