//! Closed request-local test effects, never raw JSON or a global callback table.

use crate::general::Precision;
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

#[cfg(test)]
mod tests {
    use super::{
        FakeGeneralProgram, Predicate, ProcessedProgram, ReceiverProgram, SelectionProgram,
    };
    use crate::general::{
        AggregateActions, AggregateFacts, AuctionDecision, BidderActions, BidderFacts,
        BlockingAddition, CandidateFacts, FinalFacts, GeneralData, GeneralError, Ipv4Fact,
        Precision, ProcessedActions, ProcessedFacts, RawResponseActions, RawResponseFacts,
        ReceiverDecision, ReceiverFacts, RequestedEntryFacts, RootBlocks,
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

        fn exclude(&mut self, values: &[usize]) -> Result<(), GeneralError> {
            if values.contains(&99) {
                self.refused += 1;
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
        fn restrict_to(&mut self, values: &[usize]) -> Result<(), GeneralError> {
            self.kept.extend_from_slice(values);
            Ok(())
        }
        fn exclude(&mut self, values: &[usize]) -> Result<(), GeneralError> {
            self.exclude(values)
        }
    }

    impl BidderActions for Actions {
        fn add_blocking(&mut self, change: BlockingAddition<'_>) -> Result<(), GeneralError> {
            self.block(change)
        }
    }

    impl RawResponseActions for Actions {
        fn restrict_to(&mut self, values: &[usize]) -> Result<(), GeneralError> {
            self.kept.extend_from_slice(values);
            Ok(())
        }
        fn exclude(&mut self, values: &[usize]) -> Result<(), GeneralError> {
            self.exclude(values)
        }
    }

    impl AggregateActions for Actions {
        fn restrict_to(&mut self, values: &[usize]) -> Result<(), GeneralError> {
            self.kept.extend_from_slice(values);
            Ok(())
        }
        fn exclude(&mut self, values: &[usize]) -> Result<(), GeneralError> {
            self.exclude(values)
        }
    }

    const fn root() -> RootBlocks<'static> {
        RootBlocks {
            advertiser_domains: None,
            app_bundles: None,
            categories: None,
            taxonomy: None,
        }
    }

    const fn receiver(index: usize, name: &'static str) -> ReceiverFacts<'static> {
        ReceiverFacts {
            original_index: index,
            requested: name,
            canonical: "fake_base",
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
                        impressions: &[],
                        requested_entries: &[],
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
                        impressions: &[],
                        requested_entries: &[],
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
        let entries = [RequestedEntryFacts {
            original_index: 7,
            receiver: receiver(4, "fake_alias"),
            impression_index: 6,
        }];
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
                    impressions: &[],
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
                    impressions: &[],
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
                        candidates: &[],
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
                        candidates: &[],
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
        for _ in 0..2 {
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
