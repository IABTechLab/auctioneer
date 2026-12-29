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

/// Borrowed compiled recipient requirements, not an operator settings object.
/// These declarations cannot grant privacy permission or runtime activation.
#[derive(Clone, Copy, Debug)]
pub struct RecipientRequirements<'a> {
    pub vendor_id: u16,
    pub purposes: &'a [u8],
    pub legitimate_interests: &'a [u8],
    pub special_features: &'a [u8],
}

impl RecipientRequirements<'_> {
    /// Whether the declaration fits the existing module-manifest vocabulary.
    /// Evaluation still requires the resolved regulatory and host facts.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.vendor_id != 0
            && !self.purposes.is_empty()
            && distinct_ids(self.purposes, 10)
            && distinct_ids(self.legitimate_interests, 10)
            && distinct_ids(self.special_features, 12)
    }
}

fn distinct_ids(ids: &[u8], maximum: u8) -> bool {
    if ids.len() > usize::from(maximum) {
        return false;
    }
    let mut seen = 0_u16;
    for id in ids {
        if !(1..=maximum).contains(id) {
            return false;
        }
        let Some(bit) = 1_u16.checked_shl(u32::from(*id)) else {
            return false;
        };
        if seen & bit != 0 {
            return false;
        }
        seen |= bit;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::{Access, DataAccess, RecipientRequirements};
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
    fn recipient_requirements_preserve_existing_manifest_shape_boundaries() {
        let valid = RecipientRequirements {
            vendor_id: 8,
            purposes: &[1, 4],
            legitimate_interests: &[2],
            special_features: &[1],
        };
        assert!(valid.is_valid());
        for invalid in [
            RecipientRequirements {
                vendor_id: 0,
                ..valid
            },
            RecipientRequirements {
                purposes: &[],
                ..valid
            },
            RecipientRequirements {
                purposes: &[1, 1],
                ..valid
            },
            RecipientRequirements {
                purposes: &[0],
                ..valid
            },
            RecipientRequirements {
                purposes: &[11],
                ..valid
            },
            RecipientRequirements {
                legitimate_interests: &[2, 2],
                ..valid
            },
            RecipientRequirements {
                legitimate_interests: &[0],
                ..valid
            },
            RecipientRequirements {
                legitimate_interests: &[11],
                ..valid
            },
            RecipientRequirements {
                special_features: &[1, 1],
                ..valid
            },
            RecipientRequirements {
                special_features: &[0],
                ..valid
            },
            RecipientRequirements {
                special_features: &[13],
                ..valid
            },
        ] {
            assert!(
                !invalid.is_valid(),
                "invalid compiled requirements: {invalid:?}"
            );
        }
    }

    #[test]
    fn recipient_requirements_borrow_the_complete_existing_vocabulary() {
        let purposes = (1_u8..=10).collect::<Vec<_>>();
        let special_features = (1_u8..=12).collect::<Vec<_>>();
        let requirements = RecipientRequirements {
            vendor_id: u16::MAX,
            purposes: &purposes,
            legitimate_interests: &purposes,
            special_features: &special_features,
        };
        assert!(requirements.is_valid());
        assert_eq!(requirements.purposes.as_ptr(), purposes.as_ptr());
        assert_eq!(
            requirements.legitimate_interests.as_ptr(),
            purposes.as_ptr()
        );
        assert_eq!(
            requirements.special_features.as_ptr(),
            special_features.as_ptr()
        );
        assert_eq!(requirements.purposes.len(), 10);
        assert_eq!(requirements.special_features.len(), 12);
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
