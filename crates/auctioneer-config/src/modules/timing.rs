//! Requested module timing in the one policy, not resource or host admission.

use crate::object::{ObjectFields, deserialize_fields};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use validator::Validate;

/// Explicit bidder window M and whole-batch construction allowance R.
/// General request stages reserve M + R; enrichment reserves M + 2R,
/// including a guard band for timeout completion before construction.
/// Neither value is a default, measured latency or proof of sufficient resources.
#[derive(Clone, Copy, Deserialize, Serialize, Validate)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct ModuleRequestTiming {
    #[validate(range(min = 1_u64))]
    pub minimum_bidder_window_ms: u64,
    #[validate(range(min = 1_u64))]
    pub construction_allowance_ms: u64,
}

/// Requested total analytics lifetime; admitted host capacity may be stricter.
/// Serial deliveries share this completion-anchored lifetime rather than reset it.
#[derive(Clone, Copy, Deserialize, Serialize, Validate)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct ModuleAnalyticsTiming {
    #[validate(range(min = 1_u64))]
    pub total_lifetime_ms: u64,
}

impl<'de> ObjectFields<'de> for ModuleRequestTiming {
    fn deserialize_fields<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::deserialize(deserializer)
    }
}

impl<'de> Deserialize<'de> for ModuleRequestTiming {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserialize_fields(deserializer)
    }
}

impl Serialize for ModuleRequestTiming {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Self::serialize(self, serializer)
    }
}

impl<'de> ObjectFields<'de> for ModuleAnalyticsTiming {
    fn deserialize_fields<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::deserialize(deserializer)
    }
}

impl<'de> Deserialize<'de> for ModuleAnalyticsTiming {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserialize_fields(deserializer)
    }
}

impl Serialize for ModuleAnalyticsTiming {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Self::serialize(self, serializer)
    }
}

#[cfg(test)]
mod tests {
    use super::{ModuleAnalyticsTiming, ModuleRequestTiming};
    use serde::de::DeserializeOwned;
    use serde_json::{Value, error::Category, json};

    fn rejected_object<T: DeserializeOwned>(value: Value) {
        let error = serde_json::from_value::<T>(value)
            .err()
            .expect("standalone timing must reject invalid object input");
        assert_eq!(error.classify(), Category::Data);
    }

    #[test]
    fn request_timing_has_its_own_object_guard_without_the_policy_wrapper() {
        let valid =
            json!({"minimum_bidder_window_ms": 17_u64, "construction_allowance_ms": 29_u64});
        let request: ModuleRequestTiming = serde_json::from_value(valid.clone()).unwrap();
        assert_eq!(serde_json::to_value(request).unwrap(), valid);
        for input in [
            json!([17_u64, 29_u64]),
            json!(null),
            json!({"minimum_bidder_window_ms": 17_u64, "construction_allowance_ms": 29_u64, "unexpected": true}),
        ] {
            rejected_object::<ModuleRequestTiming>(input);
        }
    }

    #[test]
    fn analytics_timing_has_its_own_object_guard_without_the_policy_wrapper() {
        let valid = json!({"total_lifetime_ms": 31_u64});
        let analytics: ModuleAnalyticsTiming = serde_json::from_value(valid.clone()).unwrap();
        assert_eq!(serde_json::to_value(analytics).unwrap(), valid);
        for input in [
            json!([31_u64]),
            json!(null),
            json!({"total_lifetime_ms": 31_u64, "unexpected": true}),
        ] {
            rejected_object::<ModuleAnalyticsTiming>(input);
        }
    }
}
