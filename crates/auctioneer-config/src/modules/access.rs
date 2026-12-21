//! Shared disclosure requirements, never permissions or activation grants.

use serde::{Deserialize, Serialize};

/// Declaring access is a requirement, not a privacy permission.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Access {
    #[default]
    Omit,
    Optional,
    Required,
}

#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DataAccess {
    /// Shared requirement group, not a joint permission grant. Required needs
    /// both user-FPD and identifier authorization; optional minimizes each.
    #[serde(default)]
    pub ufpd: Access,
    #[serde(default)]
    pub precise_geo: Access,
    #[serde(default)]
    pub transaction_ids: Access,
}

#[cfg(test)]
mod tests {
    use super::{Access, DataAccess};
    use serde_json::json;

    #[test]
    fn omitted_declarations_remain_omitted_without_granting_access() {
        for access in [
            DataAccess::default(),
            serde_json::from_value::<DataAccess>(json!({})).unwrap(),
        ] {
            assert_eq!(
                serde_json::to_value(access).unwrap(),
                json!({"ufpd": "omit", "precise_geo": "omit", "transaction_ids": "omit"})
            );
        }
    }

    #[test]
    fn independent_requirements_retain_their_exact_field_and_spelling() {
        let wire = json!({
            "ufpd": "required", "precise_geo": "optional", "transaction_ids": "omit"
        });
        let access: DataAccess = serde_json::from_value(wire.clone()).unwrap();
        assert!(matches!(access.ufpd, Access::Required));
        assert!(matches!(access.precise_geo, Access::Optional));
        assert!(matches!(access.transaction_ids, Access::Omit));
        assert_eq!(serde_json::to_value(access).unwrap(), wire);
        for invalid in [
            json!({"ufpd": null}),
            json!({"ufpd": "Required"}),
            json!({"ufpd": "allow"}),
            json!({"identifiers": "optional"}),
            json!({"unknown": "omit"}),
        ] {
            let error = serde_json::from_value::<DataAccess>(invalid)
                .expect_err("invalid access declarations must refuse");
            assert!(error.is_data());
        }
    }
}
