//! Selected request-owned module values, never the complete authoring policy.

use auctioneer_config::modules::Role;
use auctioneer_provider::module_settings::{
    ModulePolicy, SettingsView, analytics, enrichment, general,
};

/// Owns only active typed entries; factories borrow these during consuming run.
/// Construction has no authorization/funding side effects. Its caller must
/// admit the policy and fund source/destination and allocator overlap first.
pub struct RuntimeModuleSettings {
    enrichment: Option<enrichment::SettingsMap>,
    analytics: Option<analytics::SettingsMap>,
    general: Option<general::SettingsMap>,
}

impl RuntimeModuleSettings {
    /// Project only selected owners from an already admitted and funded policy.
    /// This does not validate, construct or activate providers or resolve secrets.
    #[must_use]
    pub fn project(policy: &ModulePolicy) -> Self {
        Self {
            enrichment: policy
                .enrichment_settings
                .as_ref()
                .map(|settings| settings.project(|name| selected(policy, Role::Enrichment, name))),
            analytics: policy
                .analytics_settings
                .as_ref()
                .map(|settings| settings.project(|name| selected(policy, Role::Analytics, name))),
            general: policy
                .general_settings
                .as_ref()
                .map(|settings| settings.project(|name| selected(policy, Role::General, name))),
        }
    }

    /// Logical initialized payload, not allocator capacity or a complete bound.
    /// Returns None on overflow; a caller must refuse before copying then.
    #[must_use]
    pub fn projected_data_bytes(policy: &ModulePolicy) -> Option<u64> {
        let enrichment_bytes = policy
            .enrichment_settings
            .as_ref()
            .map_or(Some(0), |settings| {
                settings.projected_data_bytes(|name| selected(policy, Role::Enrichment, name))
            })?;
        let analytics_bytes = policy
            .analytics_settings
            .as_ref()
            .map_or(Some(0), |settings| {
                settings.projected_data_bytes(|name| selected(policy, Role::Analytics, name))
            })?;
        let general_bytes = policy
            .general_settings
            .as_ref()
            .map_or(Some(0), |settings| {
                settings.projected_data_bytes(|name| selected(policy, Role::General, name))
            })?;
        enrichment_bytes
            .checked_add(analytics_bytes)?
            .checked_add(general_bytes)
    }

    /// Borrow only retained entries, independently of the caller's publication.
    #[must_use]
    pub const fn as_view(&self) -> SettingsView<'_> {
        SettingsView {
            enrichment: self.enrichment.as_ref(),
            analytics: self.analytics.as_ref(),
            general: self.general.as_ref(),
        }
    }
}

fn selected(policy: &ModulePolicy, role: Role, name: &str) -> bool {
    match role {
        Role::Enrichment => policy.enrichment.iter().any(|key| key == name),
        Role::Analytics => policy.analytics.iter().any(|key| key == name),
        Role::General => policy
            .general
            .entries()
            .into_iter()
            .any(|(_, names)| names.iter().any(|key| key == name)),
    }
}

#[cfg(test)]
mod tests {
    use super::RuntimeModuleSettings;
    use auctioneer_provider::module_settings::{ModulePolicy, validate_config};
    use serde_json::json;
    use validator::Validate as _;

    #[test]
    fn absent_role_sections_stay_absent_without_retaining_timing_or_policy() {
        let retained = {
            let policy: ModulePolicy = serde_json::from_value(json!({
                "request_timing": {
                    "minimum_bidder_window_ms": 17_u64,
                    "construction_allowance_ms": 29_u64
                }
            }))
            .unwrap();
            policy.validate().unwrap();
            validate_config(&policy).unwrap();
            assert_eq!(
                RuntimeModuleSettings::projected_data_bytes(&policy),
                Some(0)
            );
            RuntimeModuleSettings::project(&policy)
        };
        let view = retained.as_view();
        assert!(view.enrichment.is_none());
        assert!(view.analytics.is_none());
        assert!(view.general.is_none());
    }

    #[test]
    fn supplied_empty_role_sections_remain_present_without_inventing_entries() {
        let policy: ModulePolicy = serde_json::from_value(json!({
            "enrichment_settings": {}, "analytics_settings": {}, "general_settings": {}
        }))
        .unwrap();
        policy.validate().unwrap();
        validate_config(&policy).unwrap();
        assert_eq!(
            RuntimeModuleSettings::projected_data_bytes(&policy),
            Some(0)
        );
        let retained = RuntimeModuleSettings::project(&policy);
        let view = retained.as_view();
        assert_eq!(
            serde_json::to_value(view.enrichment.expect("supplied enrichment section")).unwrap(),
            json!({})
        );
        assert_eq!(
            serde_json::to_value(view.analytics.expect("supplied analytics section")).unwrap(),
            json!({})
        );
        assert_eq!(
            serde_json::to_value(view.general.expect("supplied General section")).unwrap(),
            json!({})
        );
    }
}
