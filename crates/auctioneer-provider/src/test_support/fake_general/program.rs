//! Closed request-local test effects, never raw JSON or a global callback table.

use crate::general::{
    AggregateActions, AggregateFacts, AuctionDecision, BidderActions, BidderFacts,
    BlockingAddition, FinalFacts, GeneralData, GeneralError, Precision, ProcessedActions,
    ProcessedFacts, RawResponseActions, ReceiverDecision,
};
use auctioneer_config::modules::GeneralFact;

/// One permitted typed fact, not a query language or a retained protected value.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Predicate {
    #[default]
    Always,
    Absent(GeneralFact),
    Present(GeneralFact),
    PresentWithPrecision(GeneralFact, Precision),
}

/// Processed-stage actions use original entry indices, never compacted positions.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ProcessedProgram {
    #[default]
    Continue,
    Exclude {
        when: Predicate,
        original_index: usize,
    },
    Reject {
        when: Predicate,
    },
    BlockReceiverNames,
}

/// Receiver rejection cannot add a capability to its immutable descriptor.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ReceiverProgram {
    #[default]
    Continue,
    Reject {
        when: Predicate,
    },
    RejectOriginalReceiver(usize),
    BlockReceiverName,
}

/// Single-index subset controls are enough to observe the real selection channel.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SelectionProgram {
    #[default]
    Continue,
    Keep(usize),
    Exclude(usize),
    Error,
    IgnoreInvalid(usize),
    VerifyBlockingReceivers(usize),
}

/// Owned finite controls, converted from the isolated owner's typed settings.
/// No stage stores a protected value or observes another instance's history.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FakeGeneralProgram {
    pub forbid_construction: bool,
    pub processed: ProcessedProgram,
    pub receiver: ReceiverProgram,
    pub raw_response: SelectionProgram,
    pub aggregate: SelectionProgram,
    pub final_selected: Option<usize>,
}

impl Predicate {
    fn matches(self, data: Option<&GeneralData<'_>>) -> Result<bool, GeneralError> {
        let (fact, required) = match self {
            Self::Always => return Ok(true),
            Self::Absent(fact) | Self::Present(fact) => (fact, None),
            Self::PresentWithPrecision(fact, precision) => {
                if !matches!(
                    fact,
                    GeneralFact::UserCoordinates
                        | GeneralFact::DeviceCoordinates
                        | GeneralFact::DeviceIpv4
                        | GeneralFact::DeviceIpv6
                ) {
                    return Err(GeneralError::InvalidAction);
                }
                (fact, Some(precision))
            }
        };
        let (present, precision) = data.map_or((false, None), |values| match fact {
            GeneralFact::UserKeywords => (values.user_keywords.is_some(), None),
            GeneralFact::UserId => (values.user_id.is_some(), None),
            GeneralFact::BuyerUid => (values.buyer_uid.is_some(), None),
            GeneralFact::DeviceAdvertisingId => (values.device_advertising_id.is_some(), None),
            GeneralFact::SourceTid => (values.source_tid.is_some(), None),
            GeneralFact::ImpressionTids => (!values.impression_tids.is_empty(), None),
            GeneralFact::UserCoordinates => (
                values.user_coordinates.is_some(),
                values
                    .user_coordinates
                    .as_ref()
                    .map(|value| value.precision),
            ),
            GeneralFact::DeviceCoordinates => (
                values.device_coordinates.is_some(),
                values
                    .device_coordinates
                    .as_ref()
                    .map(|value| value.precision),
            ),
            GeneralFact::DeviceIpv4 => (
                values.device_ipv4.is_some(),
                values.device_ipv4.as_ref().map(|value| value.precision),
            ),
            GeneralFact::DeviceIpv6 => (
                values.device_ipv6.is_some(),
                values.device_ipv6.as_ref().map(|value| value.precision),
            ),
        });
        Ok(match self {
            Self::Always => true,
            Self::Absent(_) => !present,
            Self::Present(_) => present,
            Self::PresentWithPrecision(_, _) => present && precision == required,
        })
    }
}

impl FakeGeneralProgram {
    pub(super) fn processed(
        &self,
        facts: &ProcessedFacts<'_>,
        actions: &mut dyn ProcessedActions,
    ) -> Result<AuctionDecision, GeneralError> {
        match self.processed {
            ProcessedProgram::Continue => {}
            ProcessedProgram::Exclude {
                when,
                original_index,
            } => {
                if when.matches(facts.data)? {
                    actions.exclude(&[original_index])?;
                }
            }
            ProcessedProgram::Reject { when } => {
                if when.matches(facts.data)? {
                    return Ok(AuctionDecision::RejectAuction);
                }
            }
            ProcessedProgram::BlockReceiverNames => {
                for entry in facts.requested_entries {
                    actions.add_blocking(BlockingAddition::AdvertiserDomains(&[entry
                        .receiver
                        .requested]))?;
                }
            }
        }
        Ok(AuctionDecision::Continue)
    }

    pub(super) fn receiver(
        &self,
        facts: &BidderFacts<'_>,
        actions: &mut dyn BidderActions,
    ) -> Result<ReceiverDecision, GeneralError> {
        match self.receiver {
            ReceiverProgram::Continue => {}
            ReceiverProgram::Reject { when } => {
                if when.matches(facts.data)? {
                    return Ok(ReceiverDecision::RejectReceiver);
                }
            }
            ReceiverProgram::RejectOriginalReceiver(original_index) => {
                if facts.receiver.original_index == original_index {
                    return Ok(ReceiverDecision::RejectReceiver);
                }
            }
            ReceiverProgram::BlockReceiverName => {
                actions.add_blocking(BlockingAddition::AdvertiserDomains(&[facts
                    .receiver
                    .requested]))?;
            }
        }
        Ok(ReceiverDecision::Continue)
    }

    pub(super) fn final_observation(&self, facts: &FinalFacts<'_>) -> Result<(), GeneralError> {
        if self
            .final_selected
            .is_some_and(|count| count != facts.selected.len())
        {
            Err(GeneralError::InvalidAction)
        } else {
            Ok(())
        }
    }
}

impl SelectionProgram {
    pub(super) fn apply_raw(
        self,
        actions: &mut dyn RawResponseActions,
    ) -> Result<(), GeneralError> {
        match self {
            Self::Continue => Ok(()),
            Self::Keep(index) => actions.restrict_to(&[index]),
            Self::Exclude(index) => actions.exclude(&[index]),
            Self::Error => Err(GeneralError::InvalidAction),
            Self::VerifyBlockingReceivers(_) => Err(GeneralError::InvalidAction),
            Self::IgnoreInvalid(index) => {
                let _ignored = actions.exclude(&[index]);
                Ok(())
            }
        }
    }

    pub(super) fn apply_aggregate(
        self,
        facts: &AggregateFacts<'_>,
        actions: &mut dyn AggregateActions,
    ) -> Result<(), GeneralError> {
        match self {
            Self::Continue => Ok(()),
            Self::Keep(index) => actions.restrict_to(&[index]),
            Self::Exclude(index) => actions.exclude(&[index]),
            Self::Error => Err(GeneralError::InvalidAction),
            Self::VerifyBlockingReceivers(expected) => {
                let mut actual = 0_usize;
                for state in facts.blocking_states {
                    let shift = u32::try_from(state.receiver_index)
                        .map_err(|_error| GeneralError::InvalidAction)?;
                    let bit = 1_usize
                        .checked_shl(shift)
                        .ok_or(GeneralError::InvalidAction)?;
                    if actual & bit != 0 {
                        return Err(GeneralError::InvalidAction);
                    }
                    actual |= bit;
                }
                if actual != expected {
                    return Err(GeneralError::InvalidAction);
                }
                let first = facts
                    .candidates
                    .first()
                    .ok_or(GeneralError::InvalidAction)?;
                actions.exclude(&[first.original_index])
            }
            Self::IgnoreInvalid(index) => {
                let _ignored = actions.exclude(&[index]);
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        FakeGeneralProgram, Predicate, ProcessedProgram, ReceiverProgram, SelectionProgram,
    };
    use crate::general::{
        AggregateActions, AggregateFacts, AuctionDecision, BidderActions, BidderFacts,
        BlockingAddition, CandidateFacts, FinalFacts, GeneralData, GeneralError, ImpressionFacts,
        Ipv4Fact, Precision, ProcessedActions, ProcessedFacts, RawResponseActions,
        RawResponseFacts, ReceiverDecision, ReceiverFacts, RequestedEntryFacts, RootBlocks,
    };
    use crate::test_support::fake_general::create_general_with_program;
    use auctioneer_config::modules::GeneralFact;
    use auctioneer_config_data::types::MediaType;
    use std::net::Ipv4Addr;

    #[derive(Default)]
    struct Actions {
        names: Vec<String>,
        kept: Vec<usize>,
        removed: Vec<usize>,
        refused: usize,
    }

    impl Actions {
        fn block(&mut self, change: BlockingAddition<'_>) -> Result<(), GeneralError> {
            let BlockingAddition::AdvertiserDomains(values) = change else {
                return Err(GeneralError::InvalidAction);
            };
            self.names
                .extend(values.iter().map(|value| (*value).to_owned()));
            Ok(())
        }

        fn record_exclusion(&mut self, values: &[usize]) -> Result<(), GeneralError> {
            if values.contains(&99) {
                self.refused = self.refused.checked_add(1).unwrap();
                return Err(GeneralError::InvalidAction);
            }
            self.removed.extend_from_slice(values);
            Ok(())
        }
    }

    impl ProcessedActions for Actions {
        fn add_blocking(&mut self, change: BlockingAddition<'_>) -> Result<(), GeneralError> {
            self.block(change)
        }
        fn restrict_to(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
            self.kept.extend_from_slice(indices);
            Ok(())
        }
        fn exclude(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
            self.record_exclusion(indices)
        }
    }

    impl BidderActions for Actions {
        fn add_blocking(&mut self, change: BlockingAddition<'_>) -> Result<(), GeneralError> {
            self.block(change)
        }
    }

    impl RawResponseActions for Actions {
        fn restrict_to(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
            self.kept.extend_from_slice(indices);
            Ok(())
        }
        fn exclude(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
            self.record_exclusion(indices)
        }
    }

    impl AggregateActions for Actions {
        fn restrict_to(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
            self.kept.extend_from_slice(indices);
            Ok(())
        }
        fn exclude(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
            self.record_exclusion(indices)
        }
    }

    const fn root() -> RootBlocks<'static> {
        RootBlocks {
            advertiser_domains: Ok(None),
            app_bundles: Ok(None),
            categories: Ok(None),
            taxonomy: Ok(None),
        }
    }

    const fn receiver(index: usize, name: &'static str) -> ReceiverFacts<'static> {
        ReceiverFacts {
            original_index: index,
            requested: name,
            canonical: "fake_base",
        }
    }

    const fn impression() -> ImpressionFacts<'static> {
        ImpressionFacts {
            original_index: 6,
            banner: None,
            video: None,
            audio: None,
            has_native: true,
        }
    }

    const fn entry() -> RequestedEntryFacts<'static> {
        RequestedEntryFacts {
            original_index: 7,
            receiver: receiver(4, "fake_alias"),
            impression_index: 6,
        }
    }

    const fn candidate(index: usize) -> CandidateFacts<'static> {
        CandidateFacts {
            original_index: index,
            receiver: receiver(0, "fake_receiver"),
            impression_index: 6,
            media: MediaType::Native,
            advertiser_domains: None,
            categories: None,
            taxonomy: None,
            attributes: None,
            deal_id: None,
        }
    }

    fn data(precision: Option<Precision>) -> GeneralData<'static> {
        GeneralData {
            user_keywords: None,
            user_id: Some("fake_user"),
            buyer_uid: None,
            device_advertising_id: None,
            user_coordinates: None,
            device_coordinates: None,
            device_ipv4: precision.map(|value| Ipv4Fact {
                address: Ipv4Addr::new(192, 0, 2, 0),
                keep_bits: 24,
                precision: value,
            }),
            device_ipv6: None,
            source_tid: None,
            impression_tids: &[],
        }
    }

    #[test]
    fn processed_program_uses_original_index_and_all_closed_presence_predicates() {
        let present = data(Some(Precision::Exact));
        let impressions = [impression()];
        let entries = [entry()];
        for (when, expected) in [
            (Predicate::Always, true),
            (Predicate::Present(GeneralFact::UserId), true),
            (Predicate::Absent(GeneralFact::UserId), false),
            (Predicate::Absent(GeneralFact::BuyerUid), true),
            (Predicate::Present(GeneralFact::BuyerUid), false),
            (
                Predicate::PresentWithPrecision(GeneralFact::DeviceIpv4, Precision::Exact),
                true,
            ),
            (
                Predicate::PresentWithPrecision(GeneralFact::DeviceIpv4, Precision::Coarse),
                false,
            ),
        ] {
            let instance = create_general_with_program(FakeGeneralProgram {
                processed: ProcessedProgram::Exclude {
                    when,
                    original_index: 7,
                },
                ..FakeGeneralProgram::default()
            });
            let mut actions = Actions::default();
            assert_eq!(
                instance.processed_auction_request(
                    &ProcessedFacts {
                        root: root(),
                        impressions: &impressions,
                        requested_entries: &entries,
                        data: Some(&present),
                    },
                    &mut actions
                ),
                Ok(AuctionDecision::Continue)
            );
            assert_eq!(actions.removed, if expected { vec![7] } else { vec![] });
        }
    }

    #[test]
    fn receiver_program_observes_presence_precision_and_always_even_without_data() {
        for (when, precision, expected) in [
            (Predicate::Always, None, ReceiverDecision::RejectReceiver),
            (
                Predicate::Present(GeneralFact::DeviceIpv4),
                None,
                ReceiverDecision::Continue,
            ),
            (
                Predicate::Absent(GeneralFact::DeviceIpv4),
                None,
                ReceiverDecision::RejectReceiver,
            ),
            (
                Predicate::PresentWithPrecision(GeneralFact::DeviceIpv4, Precision::Exact),
                Some(Precision::Exact),
                ReceiverDecision::RejectReceiver,
            ),
            (
                Predicate::PresentWithPrecision(GeneralFact::DeviceIpv4, Precision::Exact),
                Some(Precision::Coarse),
                ReceiverDecision::Continue,
            ),
        ] {
            let input = data(precision);
            let instance = create_general_with_program(FakeGeneralProgram {
                receiver: ReceiverProgram::Reject { when },
                ..FakeGeneralProgram::default()
            });
            assert_eq!(
                instance.bidder_request(
                    &BidderFacts {
                        receiver: receiver(3, "fake_receiver"),
                        root: root(),
                        impressions: &[],
                        data: precision.map(|_| &input),
                    },
                    &mut Actions::default()
                ),
                Ok(expected)
            );
        }
    }

    fn assert_receiver_identity(original_index: usize, decisions: [(usize, ReceiverDecision); 3]) {
        let instance = create_general_with_program(FakeGeneralProgram {
            receiver: ReceiverProgram::RejectOriginalReceiver(original_index),
            ..FakeGeneralProgram::default()
        });
        for (receiver_index, expected) in decisions {
            let mut actions = Actions::default();
            assert_eq!(
                instance.bidder_request(
                    &BidderFacts {
                        receiver: receiver(receiver_index, "fake_receiver"),
                        root: root(),
                        impressions: &[],
                        data: None,
                    },
                    &mut actions
                ),
                Ok(expected)
            );
            assert!(actions.names.is_empty());
            assert!(actions.kept.is_empty());
            assert!(actions.removed.is_empty());
            assert_eq!(actions.refused, 0);
        }
    }

    #[test]
    fn receiver_identity_program_rejects_original_zero_only() {
        assert_receiver_identity(
            0,
            [
                (0, ReceiverDecision::RejectReceiver),
                (1, ReceiverDecision::Continue),
                (9, ReceiverDecision::Continue),
            ],
        );
    }

    #[test]
    fn receiver_identity_program_rejects_original_one_only() {
        assert_receiver_identity(
            1,
            [
                (1, ReceiverDecision::RejectReceiver),
                (0, ReceiverDecision::Continue),
                (9, ReceiverDecision::Continue),
            ],
        );
    }

    #[test]
    fn receiver_identity_program_rejects_independent_original_nine_only() {
        assert_receiver_identity(
            9,
            [
                (9, ReceiverDecision::RejectReceiver),
                (1, ReceiverDecision::Continue),
                (0, ReceiverDecision::Continue),
            ],
        );
    }

    #[test]
    fn invalid_precision_predicate_refuses_instead_of_becoming_absence_or_a_match() {
        let instance = create_general_with_program(FakeGeneralProgram {
            receiver: ReceiverProgram::Reject {
                when: Predicate::PresentWithPrecision(GeneralFact::UserId, Precision::Exact),
            },
            ..FakeGeneralProgram::default()
        });
        assert_eq!(
            instance.bidder_request(
                &BidderFacts {
                    receiver: receiver(0, "fake_receiver"),
                    root: root(),
                    impressions: &[],
                    data: None,
                },
                &mut Actions::default()
            ),
            Err(GeneralError::InvalidAction)
        );
    }

    #[test]
    fn request_programs_preserve_rejection_and_original_action_failure() {
        let impressions = [impression()];
        let entries = [entry()];
        for (program, expected) in [
            (
                ProcessedProgram::Reject {
                    when: Predicate::Always,
                },
                Ok(AuctionDecision::RejectAuction),
            ),
            (
                ProcessedProgram::Exclude {
                    when: Predicate::Always,
                    original_index: 99,
                },
                Err(GeneralError::InvalidAction),
            ),
        ] {
            let instance = create_general_with_program(FakeGeneralProgram {
                processed: program,
                ..FakeGeneralProgram::default()
            });
            assert_eq!(
                instance.processed_auction_request(
                    &ProcessedFacts {
                        root: root(),
                        impressions: &impressions,
                        requested_entries: &entries,
                        data: None,
                    },
                    &mut Actions::default()
                ),
                expected
            );
        }
    }

    #[test]
    fn blocking_program_reads_only_the_supplied_roster_and_receiver() {
        let entries = [entry()];
        let impressions = [impression()];
        let instance = create_general_with_program(FakeGeneralProgram {
            processed: ProcessedProgram::BlockReceiverNames,
            receiver: ReceiverProgram::BlockReceiverName,
            ..FakeGeneralProgram::default()
        });
        let mut actions = Actions::default();
        assert_eq!(
            instance.processed_auction_request(
                &ProcessedFacts {
                    root: root(),
                    impressions: &impressions,
                    requested_entries: &entries,
                    data: None,
                },
                &mut actions
            ),
            Ok(AuctionDecision::Continue)
        );
        assert_eq!(actions.names, ["fake_alias"]);
        assert_eq!(
            instance.bidder_request(
                &BidderFacts {
                    receiver: receiver(9, "fake_other_alias"),
                    root: root(),
                    impressions: &impressions,
                    data: None,
                },
                &mut actions
            ),
            Ok(ReceiverDecision::Continue)
        );
        assert_eq!(actions.names, ["fake_alias", "fake_other_alias"]);
    }

    #[test]
    fn raw_and_aggregate_programs_make_nonempty_actions_and_preserve_failures() {
        let candidates = [candidate(3), candidate(7)];
        for (mode, expected, kept, removed, refused) in [
            (SelectionProgram::Keep(7), Ok(()), vec![7], vec![], 0),
            (SelectionProgram::Exclude(3), Ok(()), vec![], vec![3], 0),
            (
                SelectionProgram::Error,
                Err(GeneralError::InvalidAction),
                vec![],
                vec![],
                0,
            ),
            (
                SelectionProgram::Exclude(99),
                Err(GeneralError::InvalidAction),
                vec![],
                vec![],
                1,
            ),
            (
                SelectionProgram::IgnoreInvalid(99),
                Ok(()),
                vec![],
                vec![],
                1,
            ),
        ] {
            let instance = create_general_with_program(FakeGeneralProgram {
                raw_response: mode,
                aggregate: mode,
                ..FakeGeneralProgram::default()
            });
            let mut raw = Actions::default();
            assert_eq!(
                instance.raw_bidder_response(
                    &RawResponseFacts {
                        receiver: receiver(0, "fake_receiver"),
                        candidates: &candidates,
                        blocking_state: None,
                    },
                    &mut raw
                ),
                expected
            );
            assert_eq!(
                (&raw.kept, &raw.removed, raw.refused),
                (&kept, &removed, refused)
            );
            let mut aggregate = Actions::default();
            assert_eq!(
                instance.all_processed_bid_responses(
                    &AggregateFacts {
                        candidates: &candidates,
                        blocking_states: &[],
                    },
                    &mut aggregate
                ),
                expected
            );
            assert_eq!(
                (&aggregate.kept, &aggregate.removed, aggregate.refused),
                (&kept, &removed, refused)
            );
        }
    }

    #[test]
    fn final_program_compares_actual_selected_count_with_independent_expectations() {
        let selected = [CandidateFacts {
            original_index: 7,
            receiver: receiver(2, "fake_receiver"),
            impression_index: 3,
            media: MediaType::Banner,
            advertiser_domains: None,
            categories: None,
            taxonomy: None,
            attributes: None,
            deal_id: None,
        }];
        for (expected, values, outcome) in [
            (1, selected.as_slice(), Ok(())),
            (0, selected.as_slice(), Err(GeneralError::InvalidAction)),
            (1, &[][..], Err(GeneralError::InvalidAction)),
            (0, &[][..], Ok(())),
        ] {
            let instance = create_general_with_program(FakeGeneralProgram {
                final_selected: Some(expected),
                ..FakeGeneralProgram::default()
            });
            assert_eq!(
                instance.auction_response(&FinalFacts { selected: values }),
                outcome
            );
        }
    }

    #[test]
    fn owned_program_instances_do_not_share_history_or_borrow_authoring_settings() {
        let reject = {
            let input = FakeGeneralProgram {
                receiver: ReceiverProgram::Reject {
                    when: Predicate::Always,
                },
                ..FakeGeneralProgram::default()
            };
            create_general_with_program(input)
        };
        let noop = create_general_with_program(FakeGeneralProgram::default());
        let facts = BidderFacts {
            receiver: receiver(0, "fake_receiver"),
            root: root(),
            impressions: &[],
            data: None,
        };
        for _ in 0_usize..2 {
            assert_eq!(
                noop.bidder_request(&facts, &mut Actions::default()),
                Ok(ReceiverDecision::Continue)
            );
            assert_eq!(
                reject.bidder_request(&facts, &mut Actions::default()),
                Ok(ReceiverDecision::RejectReceiver)
            );
        }
    }

    #[test]
    #[should_panic(expected = "fake_general_forbidden_construction")]
    fn forbidden_program_construction_is_observable_without_global_state() {
        let _instance = create_general_with_program(FakeGeneralProgram {
            forbid_construction: true,
            ..FakeGeneralProgram::default()
        });
    }
}
