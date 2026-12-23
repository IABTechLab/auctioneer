//! Data-only declarations for non-bidder provider owners, never activation grants.

use crate::bidder_manifest::{EndpointSchema, Provenance};
use crate::modules::{DataAccess, GeneralStage, GeneralStageInputs};
use crate::object::deserialize_optional_object;
use serde::{Deserialize, Serialize};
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
#[serde(deny_unknown_fields)]
pub struct Recipient {
    pub vendor_id: u16,
    pub purposes: Vec<u8>,
    #[serde(default)]
    pub legitimate_interests: Vec<u8>,
    #[serde(default)]
    pub special_features: Vec<u8>,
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
#[serde(deny_unknown_fields)]
pub struct SettingsSchema {
    pub fields: BTreeMap<String, SettingKind>,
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
    pub endpoint: Option<EndpointSchema>,
    pub settings: Option<SettingsSchema>,
    pub provenance: Provenance,
}
