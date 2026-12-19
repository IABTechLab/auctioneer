//! Concrete role settings generated from the same committed provider declarations.
//! Parsing establishes shape only; it does not qualify or activate a module.

include!(concat!(env!("OUT_DIR"), "/module_settings.rs"));

#[cfg(test)]
mod tests {
    use super::ModulePolicy;
    use serde_json::{error::Category, json};
    use validator::Validate as _;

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
}
