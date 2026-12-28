//! The isolated child uses actual discovery and canonical fake factories.
//! Normal serving source never installs these synthetic declarations.

use auctioneer_provider::general;

pub(crate) fn assert_catalog_membership() {
    let owners = general::registrations();
    assert_eq!(
        owners.iter().map(|owner| owner.key).collect::<Vec<_>>(),
        [
            "fake_general_reader",
            "fake_general_receiver_writer",
            "fake_general_writer"
        ],
    );
    assert!(owners.iter().all(|owner| owner.key != "fake_sibling"));
}

#[cfg(test)]
mod tests {
    use super::assert_catalog_membership;
    use auctioneer_core::config::module_settings::RuntimeModuleSettings;
    use auctioneer_provider::module_settings::{ModulePolicy, validate_config};
    use serde_json::{Value, json, to_value};
    use std::mem::size_of;
    use validator::Validate as _;

    fn policy_document() -> Value {
        json!({
            "request_timing": {"minimum_bidder_window_ms": 17_u64, "construction_allowance_ms": 29_u64},
            "general_settings": {
                "fake_general_reader": {"settings": {
                    "threshold": 7_i64, "label": "reader", "tokens": ["one", "two"],
                    "credential": "fake_owned_reference", "forbid_factory": true
                }},
                "fake_general_writer": {"settings": {
                    "threshold": 13_i64, "label": "writer", "tokens": ["three"],
                    "forbid_factory": true
                }},
                "fake_general_receiver_writer": {"settings": {
                    "threshold": 99_i64, "label": "unused", "tokens": ["discarded"],
                    "forbid_factory": true
                }}
            }
        })
    }

    fn projection_cases() -> [(Value, u64, Value); 3] {
        [
            (
                json!({
                    "processed_auction_request": ["fake_general_writer"],
                    "bidder_request": ["fake_general_reader"]
                }),
                115,
                json!({
                    "fake_general_reader": {"settings": {
                        "threshold": 7_i64, "label": "reader", "tokens": ["one", "two"],
                        "credential": "fake_owned_reference", "forbid_factory": true
                    }},
                    "fake_general_writer": {"settings": {
                        "threshold": 13_i64, "label": "writer", "tokens": ["three"],
                        "forbid_factory": true
                    }}
                }),
            ),
            (
                json!({"bidder_request": ["fake_general_receiver_writer"]}),
                39,
                json!({
                    "fake_general_receiver_writer": {"settings": {
                        "threshold": 99_i64, "label": "unused", "tokens": ["discarded"],
                        "forbid_factory": true
                    }}
                }),
            ),
            (json!({}), 0, json!({})),
        ]
    }

    #[test]
    fn projected_general_settings_outlive_authoring_policy_and_prune_unselected_owners() {
        assert_catalog_membership();
        assert_eq!(
            size_of::<String>(),
            24,
            "this existing child is a native layout consumer"
        );
        for (selection, bytes, expected) in projection_cases() {
            let owned = {
                let mut document = policy_document();
                document["general"] = selection;
                let policy: ModulePolicy = serde_json::from_value(document).unwrap();
                policy.validate().unwrap();
                validate_config(&policy).unwrap();
                let before = to_value(&policy).unwrap();
                for (name, threshold) in [
                    ("fake_general_reader", 7_i64),
                    ("fake_general_writer", 13),
                    ("fake_general_receiver_writer", 99),
                ] {
                    assert_eq!(
                        before["general_settings"][name]["settings"]["threshold"],
                        json!(threshold)
                    );
                }
                assert_eq!(
                    RuntimeModuleSettings::projected_data_bytes(&policy),
                    Some(bytes)
                );
                let retained = RuntimeModuleSettings::project(&policy);
                assert_eq!(to_value(&policy).unwrap(), before);
                retained
            };
            let view = owned.as_view();
            assert!(view.enrichment.is_none());
            assert!(view.analytics.is_none());
            assert_eq!(
                to_value(view.general.expect("supplied role must be owned")).unwrap(),
                expected,
            );
        }
    }
}
