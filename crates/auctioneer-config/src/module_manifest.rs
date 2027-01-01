//! Data-only declarations for non-bidder provider owners, never activation grants.

#![expect(
    clippy::same_name_method,
    reason = "Serde remote Self emits inherent field helpers for object-only decoding"
)]

use crate::bidder_manifest::{EndpointSchema, Provenance};
use crate::modules::{DataAccess, GeneralStage, GeneralStageInputs, RecipientRequirements, Role};
use crate::object::{
    ObjectFields, deserialize_fields, deserialize_object, deserialize_optional_object,
};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeMap;

/// Adapter names match the existing CLI; target triples stay build-internal.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Adapter {
    Axum,
    Cloudflare,
    Fastly,
    Spin,
}

/// Immutable disclosure requirements; General must not invent a recipient.
#[derive(Debug, Deserialize, Serialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct Recipient {
    pub vendor_id: u16,
    pub purposes: Vec<u8>,
    #[serde(default)]
    pub legitimate_interests: Vec<u8>,
    #[serde(default)]
    pub special_features: Vec<u8>,
}

impl Recipient {
    /// Borrow the declaration for the shared shape and privacy boundaries.
    #[must_use]
    pub fn requirements(&self) -> RecipientRequirements<'_> {
        RecipientRequirements {
            vendor_id: self.vendor_id,
            purposes: &self.purposes,
            legitimate_interests: &self.legitimate_interests,
            special_features: &self.special_features,
        }
    }
}

/// Module field kinds do not widen the established bidder schema.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SettingKind {
    OptionalString,
    OptionalSecretReference,
    OptionalI64,
    OptionalBool,
    OptionalStringList,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct SettingsSchema {
    pub fields: BTreeMap<String, SettingKind>,
}

impl<'de> ObjectFields<'de> for Recipient {
    fn deserialize_fields<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::deserialize(deserializer)
    }
}

impl<'de> Deserialize<'de> for Recipient {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserialize_fields(deserializer)
    }
}

impl Serialize for Recipient {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Self::serialize(self, serializer)
    }
}

impl<'de> ObjectFields<'de> for SettingsSchema {
    fn deserialize_fields<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::deserialize(deserializer)
    }
}

impl<'de> Deserialize<'de> for SettingsSchema {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserialize_fields(deserializer)
    }
}

impl Serialize for SettingsSchema {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Self::serialize(self, serializer)
    }
}

/// The qualified owner of resource facts is resolved separately, never this record.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub key: String,
    pub role: Role,
    pub factory: bool,
    pub required_feature: Option<String>,
    pub adapters: Vec<Adapter>,
    #[serde(default)]
    pub stages: BTreeMap<GeneralStage, GeneralStageInputs>,
    pub resource_contract: String,
    #[serde(
        default,
        deserialize_with = "deserialize_optional_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub data_access: Option<DataAccess>,
    pub recipient: Option<Recipient>,
    #[serde(
        default,
        deserialize_with = "deserialize_optional_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub endpoint: Option<EndpointSchema>,
    pub settings: Option<SettingsSchema>,
    #[serde(deserialize_with = "deserialize_object")]
    pub provenance: Provenance,
}

#[cfg(test)]
mod tests {
    use super::{Manifest, Role, SettingKind};
    use crate::bidder_manifest::{
        SettingKind as BidderSettingKind, SettingsSchema as BidderSettingsSchema,
    };
    use serde_json::json;

    fn assert_module_secret_reference_refused(role: Role) {
        let mut document = json!({
            "key": "fake_module",
            "role": role,
            "factory": true,
            "adapters": ["axum"],
            "resource_contract": "fake_module_contract",
            "settings": {"fields": {"fake_reference": "optional_string"}},
            "provenance": {"origin": "local"}
        });
        if role != Role::General {
            document["recipient"] = json!({"vendor_id": 42_u16, "purposes": [1_u8]});
        }
        let baseline = serde_json::from_value::<Manifest>(document.clone()).unwrap();
        assert_eq!(baseline.role, role);
        let fields = baseline.settings.unwrap().fields;
        assert_eq!(fields.len(), 1);
        assert!(matches!(
            fields.get("fake_reference"),
            Some(SettingKind::OptionalString)
        ));
        let baseline_toml = toml::to_string(&document).unwrap();
        assert_eq!(
            toml::from_str::<Manifest>(&baseline_toml).unwrap().role,
            role
        );
        document["settings"]["fields"]["fake_reference"] = json!("optional_secret_reference");
        let refused_toml = toml::to_string(&document).unwrap();
        for (format, decoded) in [
            (
                "JSON",
                serde_json::from_value::<Manifest>(document).map_err(|error| error.to_string()),
            ),
            (
                "TOML",
                toml::from_str::<Manifest>(&refused_toml).map_err(|error| error.to_string()),
            ),
        ] {
            let Err(error) = decoded else {
                panic!("{role:?} module manifests must reject secret references in {format}");
            };
            assert!(
                error.contains("unknown variant"),
                "{role:?} {format}: {error}"
            );
            assert!(
                error.contains("optional_secret_reference"),
                "{role:?} {format}: {error}"
            );
        }
    }

    #[test]
    fn enrichment_manifest_refuses_secret_reference_fields() {
        assert_module_secret_reference_refused(Role::Enrichment);
    }

    #[test]
    fn analytics_manifest_refuses_secret_reference_fields() {
        assert_module_secret_reference_refused(Role::Analytics);
    }

    #[test]
    fn general_manifest_refuses_secret_reference_fields() {
        assert_module_secret_reference_refused(Role::General);
    }

    #[test]
    fn bidder_secret_reference_fields_remain_supported() {
        let schema = serde_json::from_value::<BidderSettingsSchema>(json!({
            "fields": {"fake_reference": "optional_secret_reference"}
        }))
        .unwrap();
        assert!(matches!(
            schema.fields.get("fake_reference"),
            Some(BidderSettingKind::OptionalSecretReference)
        ));
        let encoded = toml::to_string(&schema).unwrap();
        let decoded: BidderSettingsSchema = toml::from_str(&encoded).unwrap();
        assert!(matches!(
            decoded.fields.get("fake_reference"),
            Some(BidderSettingKind::OptionalSecretReference)
        ));
    }
}
