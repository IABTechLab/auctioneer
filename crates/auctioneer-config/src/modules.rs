//! Typed, ordered module configuration within the one operator publication.

#![expect(
    clippy::same_name_method,
    reason = "Serde remote Self emits inherent field helpers for object-only decoding"
)]

use std::fmt;

use crate::activity::{MAX_COMPONENT_NAME_BYTES, simple_fold_eq};
use crate::model_validation::structural_validation_result;
use crate::object::{ObjectFields, deserialize_fields, deserialize_optional_object};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use validator::{Validate, ValidationError, ValidationErrors};

/// Supported local policy operations; raw HTTP entry and exit are not stages.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GeneralStage {
    ProcessedAuctionRequest,
    BidderRequest,
    RawBidderResponse,
    AllProcessedBidResponses,
    AuctionResponse,
}

/// Ordered activation in the one runtime policy, generic over discovered settings.
/// Structural validation does not grant activation, privacy or resource admission.
#[derive(Deserialize, Serialize)]
#[serde(
    remote = "Self",
    deny_unknown_fields,
    bound(deserialize = "E: Deserialize<'de>, A: Deserialize<'de>, G: Deserialize<'de>")
)]
pub struct ModulePolicy<E: Validate, A: Validate, G: Validate> {
    #[serde(default)]
    pub enrichment: Vec<String>,
    #[serde(default)]
    pub analytics: Vec<String>,
    #[serde(default)]
    pub general: GeneralStages,
    #[serde(
        default,
        deserialize_with = "deserialize_optional_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub enrichment_settings: Option<E>,
    #[serde(
        default,
        deserialize_with = "deserialize_optional_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub analytics_settings: Option<A>,
    #[serde(
        default,
        deserialize_with = "deserialize_optional_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub general_settings: Option<G>,
}

/// List order is execution order; one identity may participate in distinct stages.
#[derive(Default, Deserialize, Serialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct GeneralStages {
    #[serde(default)]
    pub processed_auction_request: Vec<String>,
    #[serde(default)]
    pub bidder_request: Vec<String>,
    #[serde(default)]
    pub raw_bidder_response: Vec<String>,
    #[serde(default)]
    pub all_processed_bid_responses: Vec<String>,
    #[serde(default)]
    pub auction_response: Vec<String>,
}

impl GeneralStages {
    /// Borrow each ordered list without allocating a second stage inventory.
    #[must_use]
    pub fn entries(&self) -> [(GeneralStage, &[String]); 5] {
        [
            (
                GeneralStage::ProcessedAuctionRequest,
                &self.processed_auction_request,
            ),
            (GeneralStage::BidderRequest, &self.bidder_request),
            (GeneralStage::RawBidderResponse, &self.raw_bidder_response),
            (
                GeneralStage::AllProcessedBidResponses,
                &self.all_processed_bid_responses,
            ),
            (GeneralStage::AuctionResponse, &self.auction_response),
        ]
    }
}

impl<E: Validate, A: Validate, G: Validate> Default for ModulePolicy<E, A, G> {
    fn default() -> Self {
        Self {
            enrichment: Vec::new(),
            analytics: Vec::new(),
            general: GeneralStages::default(),
            enrichment_settings: None,
            analytics_settings: None,
            general_settings: None,
        }
    }
}

impl<'de, E, A, G> ObjectFields<'de> for ModulePolicy<E, A, G>
where
    E: Validate + Deserialize<'de>,
    A: Validate + Deserialize<'de>,
    G: Validate + Deserialize<'de>,
{
    fn deserialize_fields<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::deserialize(deserializer)
    }
}

impl<'de, E, A, G> Deserialize<'de> for ModulePolicy<E, A, G>
where
    E: Validate + Deserialize<'de>,
    A: Validate + Deserialize<'de>,
    G: Validate + Deserialize<'de>,
{
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserialize_fields(deserializer)
    }
}

impl<E, A, G> Serialize for ModulePolicy<E, A, G>
where
    E: Validate + Serialize,
    A: Validate + Serialize,
    G: Validate + Serialize,
{
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Self::serialize(self, serializer)
    }
}

impl<E: Validate, A: Validate, G: Validate> Validate for ModulePolicy<E, A, G> {
    fn validate(&self) -> Result<(), ValidationErrors> {
        let mut errors = ValidationErrors::new();
        for (field, names) in [
            ("enrichment", self.enrichment.as_slice()),
            ("analytics", self.analytics.as_slice()),
        ] {
            if !valid_order(names) {
                errors.add(field, ValidationError::new("module_order_invalid"));
            }
        }
        errors.merge_self("general", self.general.validate());
        if let Some(settings) = &self.enrichment_settings {
            errors.merge_self("enrichment_settings", settings.validate());
        }
        if let Some(settings) = &self.analytics_settings {
            errors.merge_self("analytics_settings", settings.validate());
        }
        if let Some(settings) = &self.general_settings {
            errors.merge_self("general_settings", settings.validate());
        }
        structural_validation_result(errors)
    }
}

impl<E: Validate, A: Validate, G: Validate> fmt::Debug for ModulePolicy<E, A, G> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ModulePolicy(<redacted>)")
    }
}

impl<'de> ObjectFields<'de> for GeneralStages {
    fn deserialize_fields<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::deserialize(deserializer)
    }
}

impl<'de> Deserialize<'de> for GeneralStages {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserialize_fields(deserializer)
    }
}

impl Serialize for GeneralStages {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Self::serialize(self, serializer)
    }
}

impl Validate for GeneralStages {
    fn validate(&self) -> Result<(), ValidationErrors> {
        let mut errors = ValidationErrors::new();
        for (stage, names) in self.entries() {
            if !valid_order(names) {
                let field = match stage {
                    GeneralStage::ProcessedAuctionRequest => "processed_auction_request",
                    GeneralStage::BidderRequest => "bidder_request",
                    GeneralStage::RawBidderResponse => "raw_bidder_response",
                    GeneralStage::AllProcessedBidResponses => "all_processed_bid_responses",
                    GeneralStage::AuctionResponse => "auction_response",
                };
                errors.add(field, ValidationError::new("module_order_invalid"));
            }
        }
        structural_validation_result(errors)
    }
}

fn valid_order(names: &[String]) -> bool {
    names.iter().enumerate().all(|(index, name)| {
        !name.is_empty()
            && name.len() <= MAX_COMPONENT_NAME_BYTES
            && name.trim() == name
            && !name.chars().any(char::is_control)
            && !names
                .iter()
                .take(index)
                .any(|prior| simple_fold_eq(prior, name))
    })
}

#[cfg(test)]
mod tests {
    use super::{GeneralStage, ModulePolicy};
    use serde::{Deserialize, Serialize};
    use serde_json::{Value, json};
    use validator::{Validate, ValidationError, ValidationErrors};

    #[derive(Deserialize, Serialize)]
    #[serde(deny_unknown_fields)]
    struct FakeSettings {
        reject: bool,
    }

    impl Validate for FakeSettings {
        fn validate(&self) -> Result<(), ValidationErrors> {
            if self.reject {
                let mut errors = ValidationErrors::new();
                errors.add("settings", ValidationError::new("fake_invalid_settings"));
                Err(errors)
            } else {
                Ok(())
            }
        }
    }

    type Policy = ModulePolicy<FakeSettings, FakeSettings, FakeSettings>;

    #[test]
    fn defaults_do_not_require_default_settings_or_serialize_null_sections() {
        let policy = Policy::default();
        policy.validate().unwrap();
        let wire = serde_json::to_value(policy).unwrap();
        assert_eq!(wire["enrichment"], json!([]));
        assert_eq!(wire["analytics"], json!([]));
        assert!(wire.get("enrichment_settings").is_none());
        assert!(wire.get("analytics_settings").is_none());
        assert!(wire.get("general_settings").is_none());
        let restored: Policy = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(serde_json::to_value(restored).unwrap(), wire);
    }

    #[test]
    fn every_supplied_settings_aggregate_is_validated_without_activation() {
        for field in [
            "enrichment_settings",
            "analytics_settings",
            "general_settings",
        ] {
            let wire = json!({(field): {"reject": true}});
            let policy: Policy = serde_json::from_value(wire).unwrap();
            assert!(policy.enrichment.is_empty());
            assert!(policy.analytics.is_empty());
            let errors = policy
                .validate()
                .expect_err("inactive settings remain checked");
            assert!(errors.errors().contains_key(field));
            let accepted: Policy =
                serde_json::from_value(json!({(field): {"reject": false}})).unwrap();
            accepted.validate().unwrap();
        }
    }

    #[test]
    fn general_stage_views_preserve_each_literal_stage_and_its_order() {
        let wire = json!({"general": {
            "processed_auction_request": ["fake_b", "fake_a"],
            "bidder_request": ["fake_a"],
            "raw_bidder_response": ["fake_b"],
            "all_processed_bid_responses": [],
            "auction_response": ["fake_c"]
        }});
        let policy: Policy = serde_json::from_value(wire).unwrap();
        let expected = [
            (
                GeneralStage::ProcessedAuctionRequest,
                vec!["fake_b", "fake_a"],
            ),
            (GeneralStage::BidderRequest, vec!["fake_a"]),
            (GeneralStage::RawBidderResponse, vec!["fake_b"]),
            (GeneralStage::AllProcessedBidResponses, Vec::new()),
            (GeneralStage::AuctionResponse, vec!["fake_c"]),
        ];
        let actual = policy.general.entries();
        assert_eq!(actual.len(), 5);
        for ((stage, names), (expected_stage, expected_names)) in actual.into_iter().zip(expected) {
            assert_eq!(stage, expected_stage);
            assert_eq!(names, expected_names);
            let name = serde_json::to_value(stage).unwrap();
            assert!(name.is_string());
            let restored: GeneralStage = serde_json::from_value(name).unwrap();
            assert_eq!(restored, stage);
        }
        serde_json::from_value::<GeneralStage>(Value::String("entrypoint".to_owned()))
            .expect_err("raw HTTP entrypoint is not a supported General stage");
        serde_json::from_value::<GeneralStage>(Value::String("exitpoint".to_owned()))
            .expect_err("wire completion belongs to the host, not General");
    }

    #[test]
    fn module_debug_does_not_reveal_configuration_fields() {
        let policy: Policy = serde_json::from_value(json!({
            "enrichment": ["fake_private_name"],
            "enrichment_settings": {"reject": false}
        }))
        .unwrap();
        let debug = format!("{policy:?}");
        assert_eq!(debug, "ModulePolicy(<redacted>)");
    }
}
