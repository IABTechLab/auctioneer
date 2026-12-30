//! Shared local-policy fixture. Never discovered or admitted by a serving catalog.
//! Callbacks receive only the real typed views/actions; they grant no funding.

mod program;
mod settings;

pub use program::{
    FakeGeneralProgram, Predicate, ProcessedProgram, ReceiverProgram, SelectionProgram,
};
pub use settings::{FakeGeneralSettingsView, program_from_settings};

use crate::general::{
    AggregateActions, AggregateFacts, AuctionDecision, BidderActions, BidderFacts, FinalFacts,
    GeneralError, GeneralModule, ProcessedActions, ProcessedFacts, RawResponseActions,
    RawResponseFacts, ReceiverDecision,
};
use crate::{ModuleConfigError, ModuleConfigInput};

/// Request-local control over the real processed-request view and action interface.
pub type ProcessedHook<'a> = dyn Fn(&ProcessedFacts<'_>, &mut dyn ProcessedActions) -> Result<AuctionDecision, GeneralError>
    + Send
    + Sync
    + 'a;
/// Receiver-local control with no mutable request or generic field access.
pub type BidderHook<'a> = dyn Fn(&BidderFacts<'_>, &mut dyn BidderActions) -> Result<ReceiverDecision, GeneralError>
    + Send
    + Sync
    + 'a;
/// Decoded-response control, not access to raw response bytes.
pub type RawResponseHook<'a> = dyn Fn(&RawResponseFacts<'_>, &mut dyn RawResponseActions) -> Result<(), GeneralError>
    + Send
    + Sync
    + 'a;
/// Aggregate selection control without a replacement winner or bid mutation.
pub type AggregateHook<'a> = dyn Fn(&AggregateFacts<'_>, &mut dyn AggregateActions) -> Result<(), GeneralError>
    + Send
    + Sync
    + 'a;
/// Final observation control without mutable response access or an auction veto.
pub type FinalHook<'a> = dyn Fn(&FinalFacts<'_>) -> Result<(), GeneralError> + Send + Sync + 'a;

/// One fixture for every supported stage, with request-local borrowed controls.
/// No process-global state, raw JSON hook, private source import or host service.
#[derive(Default)]
pub struct FakeGeneral<'a> {
    pub program: Option<FakeGeneralProgram>,
    pub processed: Option<&'a ProcessedHook<'a>>,
    pub bidder: Option<&'a BidderHook<'a>>,
    pub raw_response: Option<&'a RawResponseHook<'a>>,
    pub aggregate: Option<&'a AggregateHook<'a>>,
    pub final_response: Option<&'a FinalHook<'a>>,
}

/// Default fixture for the existing inline borrowed-callback contract controls.
/// Generated fixture owners use the typed program factory instead; normal
/// test-support builds never acquire a serving settings entry for this fake.
#[must_use]
pub fn create_general<S>(_settings: Option<&S>) -> Box<dyn GeneralModule + '_> {
    Box::<FakeGeneral>::default()
}

/// Own the closed per-request test program through the normal generated factory.
/// This fixture grants neither admission nor funding and retains no settings.
///
/// # Panics
/// Panics with a fixed sentinel if the test forbids construction.
#[must_use]
pub fn create_general_with_program(program: FakeGeneralProgram) -> Box<dyn GeneralModule> {
    assert!(
        !program.forbid_construction,
        "fake_general_forbidden_construction"
    );
    Box::new(FakeGeneral {
        program: Some(program),
        ..FakeGeneral::default()
    })
}

/// Convert the same typed view used by pure validation, then own its program.
///
/// # Panics
/// Panics with a fixed test diagnostic on invalid settings or the canonical
/// forbidden-construction sentinel. Neither diagnostic echoes supplied data.
#[must_use]
pub fn create_general_from_settings(
    settings: FakeGeneralSettingsView<'_>,
) -> Box<dyn GeneralModule> {
    SETTINGS_CONSTRUCTIONS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let program = program_from_settings(settings).expect("fake_general_invalid_settings");
    create_general_with_program(program)
}

static SETTINGS_CONSTRUCTIONS: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

/// Monotonic factory-entry count for isolated, serial generated-catalog tests.
/// It records no settings, protected facts or retained per-request data.
#[must_use]
pub fn settings_constructions() -> usize {
    SETTINGS_CONSTRUCTIONS.load(std::sync::atomic::Ordering::SeqCst)
}

/// The settings-free fake has no additional semantic configuration requirements.
///
/// # Errors
/// Has the common callback signature; it supplies no activation permission.
pub const fn validate_config<S>(_input: ModuleConfigInput<'_, S>) -> Result<(), ModuleConfigError> {
    Ok(())
}

impl GeneralModule for FakeGeneral<'_> {
    fn processed_auction_request(
        &self,
        facts: &ProcessedFacts<'_>,
        actions: &mut dyn ProcessedActions,
    ) -> Result<AuctionDecision, GeneralError> {
        if let Some(program) = &self.program {
            return program.processed(facts, actions);
        }
        self.processed
            .map_or(Ok(AuctionDecision::Continue), |hook| hook(facts, actions))
    }

    fn bidder_request(
        &self,
        facts: &BidderFacts<'_>,
        actions: &mut dyn BidderActions,
    ) -> Result<ReceiverDecision, GeneralError> {
        if let Some(program) = &self.program {
            return program.receiver(facts, actions);
        }
        self.bidder
            .map_or(Ok(ReceiverDecision::Continue), |hook| hook(facts, actions))
    }

    fn raw_bidder_response(
        &self,
        facts: &RawResponseFacts<'_>,
        actions: &mut dyn RawResponseActions,
    ) -> Result<(), GeneralError> {
        if let Some(program) = &self.program {
            return program.raw_response.apply_raw(actions);
        }
        self.raw_response
            .map_or(Ok(()), |hook| hook(facts, actions))
    }

    fn all_processed_bid_responses(
        &self,
        facts: &AggregateFacts<'_>,
        actions: &mut dyn AggregateActions,
    ) -> Result<(), GeneralError> {
        if let Some(program) = &self.program {
            return program.aggregate.apply_aggregate(actions);
        }
        self.aggregate.map_or(Ok(()), |hook| hook(facts, actions))
    }

    fn auction_response(&self, facts: &FinalFacts<'_>) -> Result<(), GeneralError> {
        if let Some(program) = &self.program {
            return program.final_observation(facts);
        }
        self.final_response.map_or(Ok(()), |hook| hook(facts))
    }
}

#[cfg(test)]
mod tests {
    use super::{FakeGeneral, create_general, validate_config};
    use crate::general::{
        AggregateActions, AggregateFacts, AuctionDecision, BannerBlocks, BidderActions,
        BidderFacts, BlockingAddition, CandidateFacts, FinalFacts, GeneralError, GeneralFactory,
        GeneralModule as _, ImpressionFacts, ProcessedActions, ProcessedFacts, RawResponseActions,
        RawResponseFacts, ReceiverDecision, ReceiverFacts, RequestedEntryFacts, RootBlocks,
    };
    use crate::module_settings::ModulePolicy;
    use crate::{ModuleConfigInput, ModuleConfigValidator};
    use crate::{general, module_settings};
    use auctioneer_config_data::types::MediaType;
    use serde_json::json;
    use std::ptr;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use validator::Validate as _;

    #[derive(Default)]
    struct Actions {
        blocks: usize,
        selected: Vec<usize>,
        excluded: Vec<usize>,
    }

    impl Actions {
        fn block(&mut self, change: &BlockingAddition<'_>) {
            let BlockingAddition::AdvertiserDomains(domains) = change else {
                panic!("this independent recorder expects advertiser-domain additions");
            };
            assert_eq!(*domains, ["blocked.example"]);
            self.blocks = self.blocks.checked_add(1).unwrap();
        }
    }

    impl ProcessedActions for Actions {
        fn add_blocking(&mut self, change: BlockingAddition<'_>) -> Result<(), GeneralError> {
            self.block(&change);
            Ok(())
        }
        fn restrict_to(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
            self.selected.extend_from_slice(indices);
            Ok(())
        }
        fn exclude(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
            self.excluded.extend_from_slice(indices);
            Ok(())
        }
    }

    impl BidderActions for Actions {
        fn add_blocking(&mut self, change: BlockingAddition<'_>) -> Result<(), GeneralError> {
            self.block(&change);
            Ok(())
        }
    }

    impl RawResponseActions for Actions {
        fn restrict_to(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
            self.selected.extend_from_slice(indices);
            Ok(())
        }
        fn exclude(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
            self.excluded.extend_from_slice(indices);
            Ok(())
        }
    }

    impl AggregateActions for Actions {
        fn restrict_to(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
            self.selected.extend_from_slice(indices);
            Ok(())
        }
        fn exclude(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
            self.excluded.extend_from_slice(indices);
            Ok(())
        }
    }

    const fn root() -> RootBlocks<'static> {
        RootBlocks {
            advertiser_domains: Ok(Some(&["publisher.example"])),
            app_bundles: Ok(None),
            categories: Ok(None),
            taxonomy: Ok(None),
        }
    }

    const fn receiver() -> ReceiverFacts<'static> {
        ReceiverFacts {
            original_index: 7,
            requested: "fake_alias",
            canonical: "fake_bidder",
        }
    }

    const fn impression(original_index: usize) -> ImpressionFacts<'static> {
        ImpressionFacts {
            original_index,
            banner: Some(BannerBlocks {
                types: Ok(None),
                attributes: Ok(None),
            }),
            video: None,
            audio: None,
            has_native: false,
        }
    }

    const fn requested_entry(index: usize) -> RequestedEntryFacts<'static> {
        RequestedEntryFacts {
            original_index: index,
            receiver: receiver(),
            impression_index: index,
        }
    }

    const fn candidate(original_index: usize) -> CandidateFacts<'static> {
        CandidateFacts {
            original_index,
            receiver: receiver(),
            impression_index: 0,
            media: MediaType::Banner,
            advertiser_domains: None,
            categories: None,
            taxonomy: None,
            attributes: None,
            deal_id: None,
        }
    }

    #[test]
    fn processed_hook_receives_original_facts_and_real_mutable_actions() {
        let impressions = [impression(0), impression(1), impression(2)];
        let entries = [requested_entry(0), requested_entry(1), requested_entry(2)];
        let facts = ProcessedFacts {
            root: root(),
            impressions: &impressions,
            requested_entries: &entries,
            data: None,
        };
        let calls = AtomicUsize::new(0);
        let hook = |received: &ProcessedFacts<'_>, actions: &mut dyn ProcessedActions| {
            assert!(ptr::eq(ptr::from_ref(received), ptr::from_ref(&facts)));
            assert_eq!(
                received.root.advertiser_domains.unwrap().unwrap(),
                ["publisher.example"]
            );
            calls.fetch_add(1, Ordering::SeqCst);
            actions.restrict_to(&[2, 0])?;
            Ok(AuctionDecision::RejectAuction)
        };
        let fake = FakeGeneral {
            processed: Some(&hook),
            ..FakeGeneral::default()
        };
        let mut actions = Actions::default();
        assert_eq!(
            fake.processed_auction_request(&facts, &mut actions),
            Ok(AuctionDecision::RejectAuction)
        );
        assert_eq!(actions.selected, [2, 0]);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(
            facts.root.advertiser_domains.unwrap().unwrap(),
            ["publisher.example"]
        );
    }

    #[test]
    fn bidder_hook_preserves_receiver_identity_blocking_and_rejection() {
        let impressions = [impression(0)];
        let facts = BidderFacts {
            receiver: receiver(),
            root: root(),
            impressions: &impressions,
            data: None,
        };
        let calls = AtomicUsize::new(0);
        let hook = |received: &BidderFacts<'_>, actions: &mut dyn BidderActions| {
            assert!(ptr::eq(ptr::from_ref(received), ptr::from_ref(&facts)));
            assert_eq!(
                (
                    received.receiver.original_index,
                    received.receiver.requested
                ),
                (7, "fake_alias")
            );
            calls.fetch_add(1, Ordering::SeqCst);
            actions.add_blocking(BlockingAddition::AdvertiserDomains(&["blocked.example"]))?;
            Ok(ReceiverDecision::RejectReceiver)
        };
        let fake = FakeGeneral {
            bidder: Some(&hook),
            ..FakeGeneral::default()
        };
        let mut actions = Actions::default();
        assert_eq!(
            fake.bidder_request(&facts, &mut actions),
            Ok(ReceiverDecision::RejectReceiver)
        );
        assert_eq!(actions.blocks, 1);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn raw_response_hook_preserves_actions_and_exact_failure() {
        let candidates = [candidate(0), candidate(1), candidate(2), candidate(3)];
        let facts = RawResponseFacts {
            receiver: receiver(),
            candidates: &candidates,
            blocking_state: None,
        };
        let calls = AtomicUsize::new(0);
        let hook = |received: &RawResponseFacts<'_>, actions: &mut dyn RawResponseActions| {
            assert!(ptr::eq(ptr::from_ref(received), ptr::from_ref(&facts)));
            assert_eq!(received.receiver.canonical, "fake_bidder");
            calls.fetch_add(1, Ordering::SeqCst);
            actions.exclude(&[3])?;
            Err(GeneralError::MissingRequiredFact)
        };
        let fake = FakeGeneral {
            raw_response: Some(&hook),
            ..FakeGeneral::default()
        };
        let mut actions = Actions::default();
        assert_eq!(
            fake.raw_bidder_response(&facts, &mut actions),
            Err(GeneralError::MissingRequiredFact)
        );
        assert_eq!(actions.excluded, [3]);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn aggregate_hook_runs_its_mask_without_an_auction_rejection_result() {
        let candidates = [
            candidate(0),
            candidate(1),
            candidate(2),
            candidate(3),
            candidate(4),
        ];
        let facts = AggregateFacts {
            candidates: &candidates,
            blocking_states: &[],
        };
        let calls = AtomicUsize::new(0);
        let hook = |received: &AggregateFacts<'_>, actions: &mut dyn AggregateActions| {
            assert!(ptr::eq(ptr::from_ref(received), ptr::from_ref(&facts)));
            assert_eq!(received.candidates.len(), 5);
            calls.fetch_add(1, Ordering::SeqCst);
            actions.restrict_to(&[4, 1])?;
            Ok(())
        };
        let fake = FakeGeneral {
            aggregate: Some(&hook),
            ..FakeGeneral::default()
        };
        let mut actions = Actions::default();
        assert_eq!(
            fake.all_processed_bid_responses(&facts, &mut actions),
            Ok(())
        );
        assert_eq!(actions.selected, [4, 1]);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn final_hook_observes_the_engine_result_without_mutable_access_or_veto() {
        let selected = [candidate(0)];
        let facts = FinalFacts {
            selected: &selected,
        };
        let calls = AtomicUsize::new(0);
        let hook = |received: &FinalFacts<'_>| {
            assert!(ptr::eq(ptr::from_ref(received), ptr::from_ref(&facts)));
            assert_eq!(received.selected.len(), 1);
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(())
        };
        let fake = FakeGeneral {
            final_response: Some(&hook),
            ..FakeGeneral::default()
        };
        assert_eq!(fake.auction_response(&facts), Ok(()));
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn late_stage_contracts_have_no_auction_rejection_result() {
        let fake = FakeGeneral::default();
        let mut actions = Actions::default();
        let aggregate: Result<(), GeneralError> = fake.all_processed_bid_responses(
            &AggregateFacts {
                candidates: &[],
                blocking_states: &[],
            },
            &mut actions,
        );
        let final_result: Result<(), GeneralError> =
            fake.auction_response(&FinalFacts { selected: &[] });
        assert_eq!(aggregate, Ok(()));
        assert_eq!(final_result, Ok(()));
        assert_eq!(actions.blocks, 0);
        assert!(actions.selected.is_empty());
        assert!(actions.excluded.is_empty());
    }

    #[test]
    fn each_stage_preserves_its_independent_fixed_error() {
        let processed = |_facts: &ProcessedFacts<'_>, _actions: &mut dyn ProcessedActions| {
            Err(GeneralError::InvalidAction)
        };
        let bidder = |_facts: &BidderFacts<'_>, _actions: &mut dyn BidderActions| {
            Err(GeneralError::MissingRequiredFact)
        };
        let raw = |_facts: &RawResponseFacts<'_>, _actions: &mut dyn RawResponseActions| {
            Err(GeneralError::TaxonomyConflict)
        };
        let aggregate = |_facts: &AggregateFacts<'_>, _actions: &mut dyn AggregateActions| {
            Err(GeneralError::CapacityUnavailable)
        };
        let final_response = |_facts: &FinalFacts<'_>| Err(GeneralError::UnsupportedStage);
        let fake = FakeGeneral {
            program: None,
            processed: Some(&processed),
            bidder: Some(&bidder),
            raw_response: Some(&raw),
            aggregate: Some(&aggregate),
            final_response: Some(&final_response),
        };
        let mut actions = Actions::default();
        assert_eq!(
            fake.processed_auction_request(
                &ProcessedFacts {
                    root: root(),
                    impressions: &[],
                    requested_entries: &[],
                    data: None,
                },
                &mut actions
            ),
            Err(GeneralError::InvalidAction)
        );
        assert_eq!(
            fake.bidder_request(
                &BidderFacts {
                    receiver: receiver(),
                    root: root(),
                    impressions: &[],
                    data: None,
                },
                &mut actions
            ),
            Err(GeneralError::MissingRequiredFact)
        );
        assert_eq!(
            fake.raw_bidder_response(
                &RawResponseFacts {
                    receiver: receiver(),
                    candidates: &[],
                    blocking_state: None,
                },
                &mut actions
            ),
            Err(GeneralError::TaxonomyConflict)
        );
        assert_eq!(
            fake.all_processed_bid_responses(
                &AggregateFacts {
                    candidates: &[],
                    blocking_states: &[],
                },
                &mut actions
            ),
            Err(GeneralError::CapacityUnavailable)
        );
        assert_eq!(
            fake.auction_response(&FinalFacts { selected: &[] }),
            Err(GeneralError::UnsupportedStage)
        );
    }

    #[test]
    fn missing_controls_are_noops_and_factory_does_not_need_or_default_settings() {
        struct NonCloneSettings;
        let factory: GeneralFactory<NonCloneSettings> = create_general;
        let validate: ModuleConfigValidator<NonCloneSettings> = validate_config;
        validate(ModuleConfigInput {
            settings: None,
            enabled: true,
        })
        .unwrap();
        let fake = factory(None);
        let mut actions = Actions::default();
        assert_eq!(
            fake.processed_auction_request(
                &ProcessedFacts {
                    root: root(),
                    impressions: &[],
                    requested_entries: &[],
                    data: None,
                },
                &mut actions
            ),
            Ok(AuctionDecision::Continue)
        );
        assert_eq!(
            fake.bidder_request(
                &BidderFacts {
                    receiver: receiver(),
                    root: root(),
                    impressions: &[],
                    data: None,
                },
                &mut actions
            ),
            Ok(ReceiverDecision::Continue)
        );
        assert_eq!(
            fake.raw_bidder_response(
                &RawResponseFacts {
                    receiver: receiver(),
                    candidates: &[],
                    blocking_state: None,
                },
                &mut actions
            ),
            Ok(())
        );
        assert_eq!(
            fake.all_processed_bid_responses(
                &AggregateFacts {
                    candidates: &[],
                    blocking_states: &[],
                },
                &mut actions
            ),
            Ok(())
        );
        assert_eq!(fake.auction_response(&FinalFacts { selected: &[] }), Ok(()));
        assert_eq!(actions.blocks, 0);
        assert!(actions.selected.is_empty());
        assert!(actions.excluded.is_empty());
    }

    #[test]
    fn canonical_fake_is_never_registered_or_accepted_by_serving_configuration() {
        assert!(
            general::registrations()
                .iter()
                .all(|entry| entry.key != "fake_general")
        );
        let policy: ModulePolicy = serde_json::from_value(json!({
            "general": {"bidder_request": ["fake_general"]}
        }))
        .unwrap();
        policy.validate().unwrap();
        assert_eq!(
            module_settings::validate_config(&policy),
            Err(crate::ModuleConfigError {
                field: "modules.general",
                reason: "unknown_module"
            })
        );
    }
}
