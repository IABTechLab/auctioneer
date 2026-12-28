//! Checked, owned General activation order; qualification and funding are separate.

use crate::ModuleConfigError;
use crate::general_contract::GeneralRegistration;
use auctioneer_config::modules::{GeneralStage, GeneralStages};
use std::fmt;
use validator::Validate as _;

/// Owns ordered linked declarations without borrowing the authoring policy.
/// Construction does not construct a module, qualify an owner, or fund storage.
/// The caller must fund these bounded buffers before retaining a runtime plan.
/// Cloning preserves admission but allocates another set of buffers to fund.
#[derive(Clone)]
pub struct GeneralPlan {
    processed_auction_request: Vec<&'static GeneralRegistration>,
    bidder_request: Vec<&'static GeneralRegistration>,
    raw_bidder_response: Vec<&'static GeneralRegistration>,
    all_processed_bid_responses: Vec<&'static GeneralRegistration>,
    auction_response: Vec<&'static GeneralRegistration>,
}

impl GeneralPlan {
    /// Resolve operator order into owned references to linked declarations.
    ///
    /// # Errors
    /// Refuses malformed lists, unknown or unsupported owners, and conflicting
    /// protected-reader/receiver-writer capabilities before any factory runs.
    pub fn try_new(
        stages: &GeneralStages,
        registrations: &'static [GeneralRegistration],
    ) -> Result<Self, ModuleConfigError> {
        Self::validate_activation(stages, registrations)?;
        let resolve =
            |names: &[String]| -> Result<Vec<&'static GeneralRegistration>, ModuleConfigError> {
                let mut ordered = Vec::with_capacity(names.len());
                for name in names {
                    ordered.push(linked_registration(name, registrations)?);
                }
                Ok(ordered)
            };
        Ok(Self {
            processed_auction_request: resolve(&stages.processed_auction_request)?,
            bidder_request: resolve(&stages.bidder_request)?,
            raw_bidder_response: resolve(&stages.raw_bidder_response)?,
            all_processed_bid_responses: resolve(&stages.all_processed_bid_responses)?,
            auction_response: resolve(&stages.auction_response)?,
        })
    }

    /// Check the same admission rules without constructing runtime plan buffers.
    /// Structural-validation error scratch retains its existing funding owner.
    ///
    /// # Errors
    /// Returns the same fixed field/reason pair as checked construction.
    pub fn validate_activation(
        stages: &GeneralStages,
        registrations: &'static [GeneralRegistration],
    ) -> Result<(), ModuleConfigError> {
        stages.validate().map_err(|_error| ModuleConfigError {
            field: "modules.general",
            reason: "invalid",
        })?;
        let mut protected_reader = false;
        let mut receiver_writer = false;
        for (stage, names) in stages.entries() {
            for name in names {
                let owner = linked_registration(name, registrations)?;
                if !owner.stages.iter().any(|entry| entry.stage == stage) {
                    return Err(ModuleConfigError {
                        field: "modules.general",
                        reason: "unsupported_stage",
                    });
                }
                // Instance capabilities apply across all stages of each active
                // owner, even when only another stage is configured to run.
                for capability in owner.stages {
                    protected_reader |= !capability.facts.is_empty();
                    receiver_writer |= capability.stage == GeneralStage::BidderRequest
                        && capability.may_add_blocking;
                }
            }
        }
        if protected_reader && receiver_writer {
            return Err(ModuleConfigError {
                field: "modules.general",
                reason: "protected_reader_receiver_writer_conflict",
            });
        }
        Ok(())
    }

    /// Borrow checked declarations in operator order, never registration order.
    #[must_use]
    pub fn for_stage(&self, stage: GeneralStage) -> &[&'static GeneralRegistration] {
        match stage {
            GeneralStage::ProcessedAuctionRequest => &self.processed_auction_request,
            GeneralStage::BidderRequest => &self.bidder_request,
            GeneralStage::RawBidderResponse => &self.raw_bidder_response,
            GeneralStage::AllProcessedBidResponses => &self.all_processed_bid_responses,
            GeneralStage::AuctionResponse => &self.auction_response,
        }
    }
}

fn linked_registration(
    name: &str,
    registrations: &'static [GeneralRegistration],
) -> Result<&'static GeneralRegistration, ModuleConfigError> {
    registrations
        .iter()
        .find(|owner| owner.key == name)
        .ok_or(ModuleConfigError {
            field: "modules.general",
            reason: "unknown_module",
        })
}

impl fmt::Debug for GeneralPlan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GeneralPlan")
            .field(
                "stage_entries",
                &[
                    self.processed_auction_request.len(),
                    self.bidder_request.len(),
                    self.raw_bidder_response.len(),
                    self.all_processed_bid_responses.len(),
                    self.auction_response.len(),
                ],
            )
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::GeneralPlan;
    use crate::ModuleConfigError;
    use crate::general::{GeneralModule, GeneralRegistration, GeneralStageRegistration};
    use crate::module_settings::general::SettingsMap;
    use auctioneer_config::modules::{
        GeneralFact, GeneralFactAccess, GeneralFactRequirement, GeneralStage, GeneralStages,
    };
    use std::ptr;

    const STAGES: [GeneralStage; 5] = [
        GeneralStage::ProcessedAuctionRequest,
        GeneralStage::BidderRequest,
        GeneralStage::RawBidderResponse,
        GeneralStage::AllProcessedBidResponses,
        GeneralStage::AuctionResponse,
    ];

    static PLAIN: [GeneralStageRegistration; 5] = [
        GeneralStageRegistration {
            stage: GeneralStage::ProcessedAuctionRequest,
            facts: &[],
            may_add_blocking: false,
        },
        GeneralStageRegistration {
            stage: GeneralStage::BidderRequest,
            facts: &[],
            may_add_blocking: false,
        },
        GeneralStageRegistration {
            stage: GeneralStage::RawBidderResponse,
            facts: &[],
            may_add_blocking: false,
        },
        GeneralStageRegistration {
            stage: GeneralStage::AllProcessedBidResponses,
            facts: &[],
            may_add_blocking: false,
        },
        GeneralStageRegistration {
            stage: GeneralStage::AuctionResponse,
            facts: &[],
            may_add_blocking: false,
        },
    ];

    static READER: [GeneralStageRegistration; 2] = [
        GeneralStageRegistration {
            stage: GeneralStage::ProcessedAuctionRequest,
            facts: &[GeneralFactRequirement {
                fact: GeneralFact::UserId,
                access: GeneralFactAccess::Optional,
                precision: None,
            }],
            may_add_blocking: false,
        },
        GeneralStageRegistration {
            stage: GeneralStage::RawBidderResponse,
            facts: &[],
            may_add_blocking: false,
        },
    ];

    static RECEIVER_WRITER: [GeneralStageRegistration; 2] = [
        GeneralStageRegistration {
            stage: GeneralStage::BidderRequest,
            facts: &[],
            may_add_blocking: true,
        },
        GeneralStageRegistration {
            stage: GeneralStage::RawBidderResponse,
            facts: &[],
            may_add_blocking: false,
        },
    ];

    static MASK_ONLY_RECEIVER: [GeneralStageRegistration; 2] = [
        GeneralStageRegistration {
            stage: GeneralStage::ProcessedAuctionRequest,
            facts: &[],
            may_add_blocking: true,
        },
        GeneralStageRegistration {
            stage: GeneralStage::BidderRequest,
            facts: &[],
            may_add_blocking: false,
        },
    ];

    fn forbid_construction<'cfg>(
        _settings: Option<&'cfg SettingsMap>,
    ) -> Box<dyn GeneralModule + 'cfg> {
        panic!("fake_general_plan_constructed_provider");
    }

    fn registration(
        key: &'static str,
        stages: &'static [GeneralStageRegistration],
    ) -> GeneralRegistration {
        GeneralRegistration {
            key,
            resource_contract: "fake_resource_contract",
            stages,
            factory: forbid_construction,
        }
    }

    static COMPILED: [GeneralRegistration; 5] = [
        GeneralRegistration {
            key: "fake_alpha",
            resource_contract: "fake_resource_contract",
            stages: &PLAIN,
            factory: forbid_construction,
        },
        GeneralRegistration {
            key: "fake_beta",
            resource_contract: "fake_resource_contract",
            stages: &PLAIN,
            factory: forbid_construction,
        },
        GeneralRegistration {
            key: "fake_reader",
            resource_contract: "fake_resource_contract",
            stages: &READER,
            factory: forbid_construction,
        },
        GeneralRegistration {
            key: "fake_receiver_writer",
            resource_contract: "fake_resource_contract",
            stages: &RECEIVER_WRITER,
            factory: forbid_construction,
        },
        GeneralRegistration {
            key: "fake_mask_writer",
            resource_contract: "fake_resource_contract",
            stages: &MASK_ONLY_RECEIVER,
            factory: forbid_construction,
        },
    ];

    fn policy(stage: GeneralStage, names: &[&str]) -> GeneralStages {
        let selected = names.iter().map(|name| (*name).to_owned()).collect();
        let mut stages = GeneralStages::default();
        match stage {
            GeneralStage::ProcessedAuctionRequest => stages.processed_auction_request = selected,
            GeneralStage::BidderRequest => stages.bidder_request = selected,
            GeneralStage::RawBidderResponse => stages.raw_bidder_response = selected,
            GeneralStage::AllProcessedBidResponses => stages.all_processed_bid_responses = selected,
            GeneralStage::AuctionResponse => stages.auction_response = selected,
        }
        stages
    }

    fn assert_refused(
        stages: &GeneralStages,
        compiled: &'static [GeneralRegistration],
        reason: &'static str,
    ) {
        let expected = ModuleConfigError {
            field: "modules.general",
            reason,
        };
        assert_eq!(
            GeneralPlan::validate_activation(stages, compiled),
            Err(expected)
        );
        assert_eq!(
            GeneralPlan::try_new(stages, compiled).unwrap_err(),
            expected
        );
    }

    #[test]
    fn empty_general_plan_is_checked_without_a_factory_or_default_constructor() {
        let stages = GeneralStages::default();
        GeneralPlan::validate_activation(&stages, &[]).unwrap();
        let plan = GeneralPlan::try_new(&stages, &[]).unwrap();
        for stage in STAGES {
            assert!(plan.for_stage(stage).is_empty());
        }
    }

    #[test]
    fn each_general_stage_retains_exact_operator_order_and_static_owner_identity() {
        for stage in STAGES {
            let stages = policy(stage, &["fake_beta", "fake_alpha"]);
            GeneralPlan::validate_activation(&stages, &COMPILED).unwrap();
            let plan = GeneralPlan::try_new(&stages, &COMPILED).unwrap();
            let actual = plan.for_stage(stage);
            assert_eq!(actual.len(), 2);
            assert!(ptr::eq(
                ptr::from_ref(actual[0]),
                ptr::from_ref(&COMPILED[1])
            ));
            assert!(ptr::eq(
                ptr::from_ref(actual[1]),
                ptr::from_ref(&COMPILED[0])
            ));
            for other in STAGES.into_iter().filter(|other| *other != stage) {
                assert!(plan.for_stage(other).is_empty());
            }
        }
    }

    #[test]
    fn checked_general_plan_outlives_the_authoring_stage_lists() {
        let plan = {
            let stages = policy(GeneralStage::BidderRequest, &["fake_beta", "fake_alpha"]);
            GeneralPlan::try_new(&stages, &COMPILED).unwrap()
        };
        let actual = plan.for_stage(GeneralStage::BidderRequest);
        assert_eq!(actual.len(), 2);
        assert_eq!(actual[0].key, "fake_beta");
        assert_eq!(actual[1].key, "fake_alpha");
    }

    #[test]
    fn unknown_general_owner_has_a_distinct_error_at_every_stage() {
        for stage in STAGES {
            let valid = policy(stage, &["fake_alpha"]);
            GeneralPlan::try_new(&valid, &COMPILED).unwrap();
            assert_refused(
                &policy(stage, &["fake_unknown"]),
                &COMPILED,
                "unknown_module",
            );
        }
    }

    #[test]
    fn stage_support_refusal_is_distinct_from_unknown_membership() {
        let valid = policy(GeneralStage::ProcessedAuctionRequest, &["fake_reader"]);
        GeneralPlan::try_new(&valid, &COMPILED).unwrap();
        for stage in [
            GeneralStage::BidderRequest,
            GeneralStage::AllProcessedBidResponses,
            GeneralStage::AuctionResponse,
        ] {
            assert_refused(
                &policy(stage, &["fake_reader"]),
                &COMPILED,
                "unsupported_stage",
            );
        }
    }

    #[test]
    fn duplicate_and_fold_equal_lists_refuse_before_membership_resolution() {
        for stage in STAGES {
            GeneralPlan::try_new(&policy(stage, &["fake_alpha"]), &COMPILED).unwrap();
            for names in [
                ["fake_alpha", "fake_alpha"],
                ["fake_alpha", "FAKE_ALPHA"],
                ["fake_K", "fake_\u{212a}"],
            ] {
                assert_refused(&policy(stage, &names), &COMPILED, "invalid");
            }
        }
    }

    #[test]
    fn list_count_accepts_128_and_refuses_129_registered_owners() {
        let compiled = (0_u16..129)
            .map(|index| {
                let key = Box::leak(format!("fake_owner_{index}").into_boxed_str());
                registration(key, &PLAIN)
            })
            .collect::<Vec<_>>();
        let linked: &'static [GeneralRegistration] = Box::leak(compiled.into_boxed_slice());
        let names = linked.iter().map(|owner| owner.key).collect::<Vec<_>>();
        for stage in STAGES {
            let valid = policy(stage, &names[..128]);
            GeneralPlan::validate_activation(&valid, linked).unwrap();
            let plan = GeneralPlan::try_new(&valid, linked).unwrap();
            assert_eq!(plan.for_stage(stage).len(), 128);
            assert_refused(&policy(stage, &names), linked, "invalid");
        }
    }

    #[test]
    fn general_plan_order_vectors_retain_only_the_requested_capacity() {
        let owners = (0_u16..128)
            .map(|index| {
                let key = Box::leak(format!("fake_capacity_{index}").into_boxed_str());
                registration(key, &PLAIN)
            })
            .collect::<Vec<_>>();
        let linked: &'static [GeneralRegistration] = Box::leak(owners.into_boxed_slice());
        let names = linked.iter().map(|owner| owner.key).collect::<Vec<_>>();
        for count in [0, 1, 65, 128] {
            for stage in STAGES {
                let plan = GeneralPlan::try_new(&policy(stage, &names[..count]), linked).unwrap();
                let order = match stage {
                    GeneralStage::ProcessedAuctionRequest => &plan.processed_auction_request,
                    GeneralStage::BidderRequest => &plan.bidder_request,
                    GeneralStage::RawBidderResponse => &plan.raw_bidder_response,
                    GeneralStage::AllProcessedBidResponses => &plan.all_processed_bid_responses,
                    GeneralStage::AuctionResponse => &plan.auction_response,
                };
                assert_eq!(order.len(), count);
                assert_eq!(order.capacity(), count);
                for other in STAGES.into_iter().filter(|other| *other != stage) {
                    assert!(plan.for_stage(other).is_empty());
                }
            }
        }
    }

    #[test]
    fn membership_and_stage_refusals_precede_an_already_detectable_conflict() {
        let conflict = policy(
            GeneralStage::RawBidderResponse,
            &["fake_reader", "fake_receiver_writer"],
        );
        assert_refused(
            &conflict,
            &COMPILED,
            "protected_reader_receiver_writer_conflict",
        );
        for (last, reason) in [
            ("fake_unknown", "unknown_module"),
            ("fake_mask_writer", "unsupported_stage"),
        ] {
            assert_refused(
                &policy(
                    GeneralStage::RawBidderResponse,
                    &["fake_reader", "fake_receiver_writer", last],
                ),
                &COMPILED,
                reason,
            );
        }
    }

    #[test]
    fn active_reader_and_receiver_writer_refuse_in_both_operator_orders() {
        GeneralPlan::try_new(
            &policy(GeneralStage::ProcessedAuctionRequest, &["fake_reader"]),
            &COMPILED,
        )
        .unwrap();
        GeneralPlan::try_new(
            &policy(GeneralStage::BidderRequest, &["fake_receiver_writer"]),
            &COMPILED,
        )
        .unwrap();
        for names in [
            ["fake_reader", "fake_receiver_writer"],
            ["fake_receiver_writer", "fake_reader"],
        ] {
            assert_refused(
                &policy(GeneralStage::RawBidderResponse, &names),
                &COMPILED,
                "protected_reader_receiver_writer_conflict",
            );
        }
    }

    #[test]
    fn inactive_owner_does_not_create_a_conflict_but_inactive_stage_facts_do() {
        for name in ["fake_reader", "fake_receiver_writer"] {
            GeneralPlan::try_new(&policy(GeneralStage::RawBidderResponse, &[name]), &COMPILED)
                .unwrap();
        }
        assert_refused(
            &policy(
                GeneralStage::RawBidderResponse,
                &["fake_reader", "fake_receiver_writer"],
            ),
            &COMPILED,
            "protected_reader_receiver_writer_conflict",
        );
    }

    #[test]
    fn protected_reader_can_coexist_with_processed_and_mask_only_receiver_writes() {
        let stages = GeneralStages {
            processed_auction_request: vec![
                "fake_reader".to_owned(),
                "fake_mask_writer".to_owned(),
            ],
            bidder_request: vec!["fake_mask_writer".to_owned()],
            ..GeneralStages::default()
        };
        GeneralPlan::validate_activation(&stages, &COMPILED).unwrap();
        let plan = GeneralPlan::try_new(&stages, &COMPILED).unwrap();
        assert_eq!(
            plan.for_stage(GeneralStage::ProcessedAuctionRequest).len(),
            2
        );
        let receiver = plan.for_stage(GeneralStage::BidderRequest);
        assert_eq!(receiver.len(), 1);
        assert_eq!(receiver[0].key, "fake_mask_writer");
    }

    #[test]
    fn owner_may_participate_in_multiple_stages_without_duplicating_a_stage_entry() {
        let stages = GeneralStages {
            processed_auction_request: vec!["fake_alpha".to_owned()],
            bidder_request: vec!["fake_alpha".to_owned()],
            auction_response: vec!["fake_alpha".to_owned()],
            ..GeneralStages::default()
        };
        let plan = GeneralPlan::try_new(&stages, &COMPILED).unwrap();
        for stage in [
            GeneralStage::ProcessedAuctionRequest,
            GeneralStage::BidderRequest,
            GeneralStage::AuctionResponse,
        ] {
            assert_eq!(plan.for_stage(stage).len(), 1);
            assert!(ptr::eq(
                ptr::from_ref(plan.for_stage(stage)[0]),
                ptr::from_ref(&COMPILED[0])
            ));
        }
        assert!(plan.for_stage(GeneralStage::RawBidderResponse).is_empty());
        assert!(
            plan.for_stage(GeneralStage::AllProcessedBidResponses)
                .is_empty()
        );
    }

    #[test]
    fn independent_stage_orders_are_not_replaced_by_one_owner_order() {
        let stages = GeneralStages {
            processed_auction_request: vec!["fake_beta".to_owned(), "fake_alpha".to_owned()],
            bidder_request: vec!["fake_alpha".to_owned(), "fake_beta".to_owned()],
            ..GeneralStages::default()
        };
        let plan = GeneralPlan::try_new(&stages, &COMPILED).unwrap();
        let processed = plan.for_stage(GeneralStage::ProcessedAuctionRequest);
        let bidder = plan.for_stage(GeneralStage::BidderRequest);
        assert_eq!(processed.len(), 2);
        assert_eq!(bidder.len(), 2);
        assert!(ptr::eq(
            ptr::from_ref(processed[0]),
            ptr::from_ref(&COMPILED[1])
        ));
        assert!(ptr::eq(
            ptr::from_ref(processed[1]),
            ptr::from_ref(&COMPILED[0])
        ));
        assert!(ptr::eq(
            ptr::from_ref(bidder[0]),
            ptr::from_ref(&COMPILED[0])
        ));
        assert!(ptr::eq(
            ptr::from_ref(bidder[1]),
            ptr::from_ref(&COMPILED[1])
        ));
    }

    #[test]
    fn reader_and_receiver_writer_conflict_across_separate_activation_lists() {
        GeneralPlan::try_new(
            &policy(GeneralStage::ProcessedAuctionRequest, &["fake_reader"]),
            &COMPILED,
        )
        .unwrap();
        GeneralPlan::try_new(
            &policy(GeneralStage::BidderRequest, &["fake_receiver_writer"]),
            &COMPILED,
        )
        .unwrap();
        let stages = GeneralStages {
            processed_auction_request: vec!["fake_reader".to_owned()],
            bidder_request: vec!["fake_receiver_writer".to_owned()],
            ..GeneralStages::default()
        };
        assert_refused(
            &stages,
            &COMPILED,
            "protected_reader_receiver_writer_conflict",
        );
    }

    #[test]
    fn a_later_structural_error_precedes_earlier_membership_and_support_errors() {
        let valid = GeneralStages {
            processed_auction_request: vec!["fake_alpha".to_owned()],
            bidder_request: vec!["fake_alpha".to_owned()],
            auction_response: vec!["fake_alpha".to_owned()],
            ..GeneralStages::default()
        };
        GeneralPlan::try_new(&valid, &COMPILED).unwrap();
        for stages in [
            GeneralStages {
                processed_auction_request: vec!["fake_unknown".to_owned()],
                auction_response: vec!["fake_alpha".to_owned(), "fake_alpha".to_owned()],
                ..GeneralStages::default()
            },
            GeneralStages {
                bidder_request: vec!["fake_reader".to_owned()],
                auction_response: vec!["fake_alpha".to_owned(), "fake_alpha".to_owned()],
                ..GeneralStages::default()
            },
        ] {
            assert_refused(&stages, &COMPILED, "invalid");
        }
    }
}
