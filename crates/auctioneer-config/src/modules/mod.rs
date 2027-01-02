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

mod access;
mod general;
mod timing;

pub use access::{Access, DataAccess, RecipientRequirements};
pub use general::{
    GeneralFact, GeneralFactAccess, GeneralFactRequirement, GeneralPrecision, GeneralStageInputs,
};
pub use timing::{ModuleAnalyticsTiming, ModuleRequestTiming};

/// Existing structural ceiling for each module-order list, shared with admission.
pub const MAX_ORDERED_MODULES: usize = 128;

/// One implementation family, shared by discovery and runtime admission.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Enrichment,
    Analytics,
    General,
}

impl Role {
    /// Stable directory and policy namespace, not a privacy or resource grant.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Enrichment => "enrichment",
            Self::Analytics => "analytics",
            Self::General => "general",
        }
    }
}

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
    /// Explicit operator requests, never host capability or latency guarantees.
    #[serde(
        default,
        deserialize_with = "deserialize_optional_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub request_timing: Option<ModuleRequestTiming>,
    /// One requested lifetime anchored at successful response completion.
    #[serde(
        default,
        deserialize_with = "deserialize_optional_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub analytics_timing: Option<ModuleAnalyticsTiming>,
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
            request_timing: None,
            analytics_timing: None,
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
        if let Some(timing) = &self.request_timing {
            errors.merge_self("request_timing", timing.validate());
        }
        if let Some(timing) = &self.analytics_timing {
            errors.merge_self("analytics_timing", timing.validate());
        }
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

impl<E: Validate, A: Validate, G: Validate> ModulePolicy<E, A, G> {
    /// Whether an active request stage has any time at the effective maximum.
    /// This checks timing feasibility only, not host or resource admission.
    #[must_use]
    pub fn request_window_fits(&self, max_tmax_ms: u64) -> bool {
        let enrichment = !self.enrichment.is_empty();
        let general = !self.general.processed_auction_request.is_empty()
            || !self.general.bidder_request.is_empty();
        if !enrichment && !general {
            return true;
        }
        let Some(timing) = self.request_timing else {
            return false;
        };
        timing
            .construction_allowance_ms
            .checked_mul(if enrichment { 2 } else { 1 })
            .and_then(|allowance| allowance.checked_add(timing.minimum_bidder_window_ms))
            .is_some_and(|reserved| reserved < max_tmax_ms)
    }
}

impl<E: Validate, A: Validate, G: Validate> fmt::Debug for ModulePolicy<E, A, G> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModulePolicy(<redacted>)")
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

/// Check the same bounded, nonempty, fold-unique names used by model validation.
/// This predicate neither allocates validation errors nor invokes owner callbacks.
#[must_use]
pub fn valid_order(names: &[String]) -> bool {
    if names.len() > MAX_ORDERED_MODULES {
        return false;
    }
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
    use serde_json::{Value, error::Category, json};
    use validator::{Validate, ValidationError, ValidationErrors, ValidationErrorsKind};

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
    fn request_stage_reserves_must_leave_time_below_the_effective_maximum() {
        for (role, multiplier) in [
            ("processed_auction_request", 1_u64),
            ("bidder_request", 1),
            ("enrichment", 2),
        ] {
            for (minimum, allowance) in [(17_u64, 29_u64), (31, 7)] {
                let reserve = minimum + multiplier * allowance;
                let mut document = json!({"request_timing": {
                    "minimum_bidder_window_ms": minimum,
                    "construction_allowance_ms": allowance,
                }});
                if role == "enrichment" {
                    document[role] = json!(["fake_enrichment"]);
                } else {
                    document["general"] = json!({});
                    document["general"][role] = json!(["fake_general"]);
                }
                let policy: Policy = serde_json::from_value(document).unwrap();
                policy
                    .validate()
                    .expect("the timing fixture is structurally valid");
                assert!(
                    policy.request_window_fits(reserve + 1),
                    "{role}: one millisecond remains"
                );
                assert!(
                    !policy.request_window_fits(reserve),
                    "{role}: no stage time remains"
                );
                assert!(
                    !policy.request_window_fits(reserve - 1),
                    "{role}: reserve already exceeds maximum"
                );
            }
        }
        // Response-only owners do not reserve request-stage time.
        let response_only: Policy = serde_json::from_value(json!({
            "general": {"auction_response": ["fake_general"]},
            "request_timing": {"minimum_bidder_window_ms": 5000_u64, "construction_allowance_ms": 100_u64},
        })).unwrap();
        assert!(response_only.request_window_fits(2000));
        let overflow: Policy = serde_json::from_value(json!({
            "enrichment": ["fake_enrichment"],
            "request_timing": {"minimum_bidder_window_ms": u64::MAX, "construction_allowance_ms": 1_u64},
        })).unwrap();
        assert!(!overflow.request_window_fits(u64::MAX));
    }

    #[test]
    fn every_module_order_list_accepts_128_and_refuses_129_independently() {
        let lists = [
            (false, "enrichment"),
            (false, "analytics"),
            (true, "processed_auction_request"),
            (true, "bidder_request"),
            (true, "raw_bidder_response"),
            (true, "all_processed_bid_responses"),
            (true, "auction_response"),
        ];
        assert_eq!(lists.len(), 7);
        let names: Vec<_> = (0_usize..129)
            .map(|index| format!("fake_module_{index}"))
            .collect();
        for (general, field) in lists {
            for length in [128, 129] {
                let value = json!(&names[..length]);
                let wire = if general {
                    json!({"general": {(field): value}})
                } else {
                    json!({(field): value})
                };
                let policy: Policy = serde_json::from_value(wire).unwrap();
                let result = policy.validate();
                if length == 128 {
                    result.expect("128 otherwise-valid distinct names are accepted");
                } else {
                    let errors = result.expect_err("the list count alone must refuse 129 names");
                    let fields = if general {
                        let Some(ValidationErrorsKind::Struct(stages)) =
                            errors.errors().get("general")
                        else {
                            panic!("the independent General list must be the refusal owner");
                        };
                        stages.field_errors()
                    } else {
                        errors.field_errors()
                    };
                    assert_eq!(fields.len(), 1);
                    assert_eq!(fields[field].len(), 1);
                    assert_eq!(fields[field][0].code, "module_order_invalid");
                }
            }
        }
        let mut combined_wire = json!({"general": {}});
        for (general, field) in lists {
            if general {
                combined_wire["general"][field] = json!(&names[..128]);
            } else {
                combined_wire[field] = json!(&names[..128]);
            }
        }
        let combined: Policy = serde_json::from_value(combined_wire).unwrap();
        combined
            .validate()
            .expect("the cap is per list, never an aggregate module count");
    }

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

    #[test]
    fn explicit_module_timing_round_trips_without_becoming_a_default() {
        let input = json!({
            "request_timing": {
                "minimum_bidder_window_ms": 17_u64,
                "construction_allowance_ms": 29_u64
            },
            "analytics_timing": {"total_lifetime_ms": 31_u64}
        });
        let policy: Policy = serde_json::from_value(input.clone())
            .expect("module timing belongs to the one runtime policy");
        policy.validate().unwrap();
        let wire = serde_json::to_value(policy).unwrap();
        assert_eq!(wire["request_timing"], input["request_timing"]);
        assert_eq!(wire["analytics_timing"], input["analytics_timing"]);
        let authoring = toml::to_string(&input).unwrap();
        let restored: Policy = toml::from_str(&authoring).unwrap();
        restored.validate().unwrap();
        assert_eq!(serde_json::to_value(restored).unwrap(), wire);
        let empty = serde_json::to_value(Policy::default()).unwrap();
        assert!(empty.get("request_timing").is_none());
        assert!(empty.get("analytics_timing").is_none());
    }

    #[test]
    fn timing_objects_reject_null_wrong_shapes_and_missing_or_unknown_members() {
        for (field, complete, positional, required) in [
            (
                "request_timing",
                json!({"minimum_bidder_window_ms": 17_u64, "construction_allowance_ms": 29_u64}),
                json!([17_u64, 29_u64]),
                &["minimum_bidder_window_ms", "construction_allowance_ms"][..],
            ),
            (
                "analytics_timing",
                json!({"total_lifetime_ms": 31_u64}),
                json!([31_u64]),
                &["total_lifetime_ms"][..],
            ),
        ] {
            let accepted: Policy = serde_json::from_value(json!({(field): complete.clone()}))
                .expect("the complete timing control must first be accepted");
            accepted.validate().unwrap();
            let mut unknown = complete.clone();
            unknown["unexpected"] = json!(true);
            let mut invalid = vec![json!(null), json!([]), json!({}), positional, unknown];
            for member in required {
                let mut missing = complete.clone();
                assert!(missing.as_object_mut().unwrap().remove(*member).is_some());
                invalid.push(missing);
            }
            for value in invalid {
                let error = serde_json::from_value::<Policy>(json!({(field): value}))
                    .expect_err("timing sections are strict complete objects");
                assert_eq!(error.classify(), Category::Data);
            }
        }
    }

    #[test]
    fn every_supplied_timing_value_is_positive_even_without_activation() {
        for (section, field) in [
            ("request_timing", "minimum_bidder_window_ms"),
            ("request_timing", "construction_allowance_ms"),
            ("analytics_timing", "total_lifetime_ms"),
        ] {
            let mut input = json!({
                "request_timing": {
                    "minimum_bidder_window_ms": 17_u64,
                    "construction_allowance_ms": 29_u64
                },
                "analytics_timing": {"total_lifetime_ms": 31_u64}
            });
            let accepted: Policy = serde_json::from_value(input.clone())
                .expect("the positive timing control must first be accepted");
            accepted.validate().unwrap();
            input[section][field] = json!(0_u64);
            let zero: Policy = serde_json::from_value(input.clone()).unwrap();
            assert!(zero.enrichment.is_empty());
            assert!(zero.analytics.is_empty());
            let validation_error = zero
                .validate()
                .expect_err("inactive zero timing is invalid");
            assert!(validation_error.errors().contains_key(section));
            for malformed in [
                json!(null),
                json!(-1_i64),
                json!(1.5_f64),
                json!(1.0e30_f64),
                json!(true),
                json!("17"),
            ] {
                input[section][field] = malformed;
                let decode_error = serde_json::from_value::<Policy>(input.clone())
                    .expect_err("timing is a positive integral millisecond request");
                assert_eq!(decode_error.classify(), Category::Data);
            }
        }
    }
}
