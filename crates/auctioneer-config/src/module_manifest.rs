//! Data-only declarations for non-bidder provider owners, never activation grants.

#![expect(
    clippy::same_name_method,
    reason = "Serde remote Self emits inherent field helpers for object-only decoding"
)]

use crate::bidder_manifest::{EndpointSchema, Provenance};
use crate::modules::{DataAccess, GeneralStage, GeneralStageInputs, RecipientRequirements};
use crate::object::{
    ObjectFields, deserialize_fields, deserialize_object, deserialize_optional_object,
};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeMap;

/// The declared family fixes discovery and privacy identity.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Enrichment,
    Analytics,
    General,
}

impl Role {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Enrichment => "enrichment",
            Self::Analytics => "analytics",
            Self::General => "general",
        }
    }
}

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
