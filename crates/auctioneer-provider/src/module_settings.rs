//! Concrete role settings generated from the same committed provider declarations.
//! Parsing establishes shape only; it does not qualify or activate a module.

use auctioneer_config::activity::simple_fold_eq;

include!(concat!(env!("OUT_DIR"), "/module_settings.rs"));

/// Borrow only the engine's selected request-owned settings. This data header
/// grants no qualification, invocation permission or capacity.
#[derive(Clone, Copy, Default)]
pub struct SettingsView<'a> {
    pub enrichment: Option<&'a enrichment::SettingsMap>,
    pub analytics: Option<&'a analytics::SettingsMap>,
    pub general: Option<&'a general::SettingsMap>,
}

/// Whether a name belongs to any module declaration, not just linked factories.
/// This is namespace protection, not runtime eligibility or an activation grant.
#[must_use]
pub fn is_reserved_name(name: &str) -> bool {
    identity_reserved(name, identities())
}

fn identity_reserved(name: &str, identities: &[&str]) -> bool {
    identities
        .iter()
        .any(|identity| simple_fold_eq(identity, name))
}

#[cfg(test)]
mod tests {
    use super::ModulePolicy;
    use crate::{ModuleConfigError, general};
    use serde_json::{error::Category, json};
    use validator::Validate as _;

    #[test]
    fn module_namespace_matching_folds_names_without_alias_prefix_matching() {
        for name in ["fake_sibling", "FAKE_SIBLING", "fake_\u{017f}ibling"] {
            assert!(super::identity_reserved(
                name,
                &["fake_other", "fake_sibling"]
            ));
        }
        for name in ["fake_sibling_alias", "fake_sib", "fake_unrelated", ""] {
            assert!(!super::identity_reserved(
                name,
                &["fake_other", "fake_sibling"]
            ));
        }
        assert!(!super::identity_reserved("fake_sibling", &[]));
    }

    #[test]
    fn semantic_admission_rejects_unregistered_activation_in_every_compiled_role() {
        let empty: ModulePolicy = serde_json::from_value(json!({})).unwrap();
        empty.validate().unwrap();
        super::validate_config(&empty).unwrap();
        for (document, field) in [
            (
                json!({"enrichment": ["fake_unregistered"]}),
                "modules.enrichment",
            ),
            (
                json!({"analytics": ["fake_unregistered"]}),
                "modules.analytics",
            ),
            (
                json!({"general": {"bidder_request": ["fake_unregistered"]}}),
                "modules.general",
            ),
        ] {
            let policy: ModulePolicy = serde_json::from_value(document).unwrap();
            policy.validate().unwrap();
            assert_eq!(
                super::validate_config(&policy),
                Err(crate::ModuleConfigError {
                    field,
                    reason: "unknown_module"
                })
            );
        }
    }

    #[test]
    fn compiled_role_maps_are_objects_and_never_accept_unregistered_test_names() {
        let policy: ModulePolicy = serde_json::from_value(json!({})).unwrap();
        policy.validate().unwrap();
        for role in [
            "enrichment_settings",
            "analytics_settings",
            "general_settings",
        ] {
            for value in [
                json!([]),
                json!(null),
                json!({"fake_not_registered": {"settings": {}}}),
            ] {
                let error = serde_json::from_value::<ModulePolicy>(json!({(role): value}))
                    .expect_err(
                        "a compiled role map cannot admit unknown test providers or non-objects",
                    );
                assert_eq!(error.classify(), Category::Data);
            }
        }
    }

    #[test]
    fn isolated_fixture_owners_remain_absent_from_normal_source_with_test_support() {
        for (name, role, field) in [
            ("fake_general_reader", "general", "modules.general"),
            ("fake_general_writer", "general", "modules.general"),
            ("fake_general_receiver_writer", "general", "modules.general"),
            (
                "fake_enrichment_recipient",
                "enrichment",
                "modules.enrichment",
            ),
            ("fake_analytics_recipient", "analytics", "modules.analytics"),
        ] {
            assert!(!super::identities().contains(&name));
            assert!(
                !super::resource_contracts()
                    .iter()
                    .any(|entry| entry.key == name)
            );
            assert!(
                !general::registrations()
                    .iter()
                    .any(|entry| entry.key == name)
            );
            let document = if role == "general" {
                json!({"general": {"bidder_request": [name]}})
            } else {
                json!({(role): [name]})
            };
            let policy: ModulePolicy = serde_json::from_value(document).unwrap();
            policy.validate().unwrap();
            assert_eq!(
                super::validate_config(&policy),
                Err(ModuleConfigError {
                    field,
                    reason: "unknown_module"
                })
            );
        }
    }
}
