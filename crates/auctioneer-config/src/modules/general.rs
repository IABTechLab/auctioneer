//! Immutable, exact input requirements for local General stages.

use crate::object::{ObjectFields, deserialize_fields};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The closed protected-fact vocabulary; declarations never grant access.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GeneralFact {
    UserKeywords,
    UserId,
    BuyerUid,
    DeviceAdvertisingId,
    UserCoordinates,
    DeviceCoordinates,
    DeviceIpv4,
    DeviceIpv6,
    SourceTid,
    ImpressionTids,
}

/// Required facts gate invocation; optional facts may remain absent.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GeneralFactAccess {
    Optional,
    Required,
}

/// Precision describes the authorized view, not the observed value.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GeneralPrecision {
    Exact,
    Coarse,
}

/// One fact at one stage; precision is present exactly for the four geo/IP facts.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct GeneralFactRequirement {
    pub fact: GeneralFact,
    pub access: GeneralFactAccess,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub precision: Option<GeneralPrecision>,
}

/// A stage's immutable reads and explicit blocking-write capability.
#[derive(Debug, Deserialize, Serialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct GeneralStageInputs {
    pub facts: Vec<GeneralFactRequirement>,
    pub may_add_blocking: bool,
}

impl<'de> ObjectFields<'de> for GeneralFactRequirement {
    fn deserialize_fields<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::deserialize(deserializer)
    }
}

impl<'de> Deserialize<'de> for GeneralFactRequirement {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserialize_fields(deserializer)
    }
}

impl Serialize for GeneralFactRequirement {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Self::serialize(self, serializer)
    }
}

impl<'de> ObjectFields<'de> for GeneralStageInputs {
    fn deserialize_fields<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::deserialize(deserializer)
    }
}

impl<'de> Deserialize<'de> for GeneralStageInputs {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserialize_fields(deserializer)
    }
}

impl Serialize for GeneralStageInputs {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Self::serialize(self, serializer)
    }
}
