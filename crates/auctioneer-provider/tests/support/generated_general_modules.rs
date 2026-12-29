//! The isolated child uses actual discovery and canonical fake factories.
//! Normal serving source never installs these synthetic declarations.

use auctioneer_provider::general;

pub(crate) fn assert_catalog_membership() {
    let owners = general::registrations();
    assert_eq!(
        owners.iter().map(|owner| owner.key).collect::<Vec<_>>(),
        [
            "fake_general_reader",
            "fake_general_receiver_writer",
            "fake_general_writer"
        ],
    );
    assert!(owners.iter().all(|owner| owner.key != "fake_sibling"));
}

#[cfg(test)]
mod tests {
    use super::assert_catalog_membership;
    use auctioneer_config::modules::{GeneralStage, Role};
    use auctioneer_config_data::types::MediaType;
    use auctioneer_core::config::module_settings::RuntimeModuleSettings;
    use auctioneer_exchange::{AuctionPlan, ResolvedAliases};
    use auctioneer_provider::ModuleConfigError;
    use auctioneer_provider::catalog::{
        CatalogBuildIdentity, CatalogOwner, CatalogRequirement, CatalogRequirements,
        CatalogStorage, QualifiedCatalogContribution,
    };
    use auctioneer_provider::general::{
        self, AggregateActions, AggregateFacts, AuctionDecision, BidderActions, BidderFacts,
        BlockingAddition, CandidateFacts, FinalFacts, GeneralData, GeneralError, GeneralModule,
        GeneralPlan, Ipv4Fact, Precision, ProcessedActions, ProcessedFacts, RawResponseActions,
        RawResponseFacts, ReceiverDecision, ReceiverFacts, RequestedEntryFacts, RootBlocks,
    };
    use auctioneer_provider::module_resources::{
        GeneralStageCounts, ModuleApplicabilityDomain, ModuleContract, ModuleDemand,
        ModuleResourceEnvelope, ModuleResourceError, ModuleResourceRecord,
        ModuleResourceRequirements, QualifiedModuleResources,
    };
    use auctioneer_provider::module_settings::{ModulePolicy, validate_config};
    use auctioneer_runtime::CatalogResourceCosts;
    use serde_json::{Value, json, to_value};
    use std::collections::{BTreeMap, BTreeSet};
    use std::mem::size_of;
    use std::net::Ipv4Addr;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::ptr;
    use std::time::Duration;
    use validator::Validate as _;

    fn policy_document() -> Value {
        json!({
            "request_timing": {"minimum_bidder_window_ms": 17_u64, "construction_allowance_ms": 29_u64},
            "general_settings": {
                "fake_general_reader": {"settings": {
                    "threshold": 7_i64, "label": "reader", "tokens": ["one", "two"],
                    "credential": "fake_owned_reference", "forbid_factory": true
                }},
                "fake_general_writer": {"settings": {
                    "threshold": 13_i64, "label": "writer", "tokens": ["three"],
                    "forbid_factory": true
                }},
                "fake_general_receiver_writer": {"settings": {
                    "threshold": 99_i64, "label": "unused", "tokens": ["discarded"],
                    "forbid_factory": true
                }}
            }
        })
    }

    fn projection_cases() -> [(Value, u64, Value); 3] {
        [
            (
                json!({
                    "processed_auction_request": ["fake_general_writer"],
                    "bidder_request": ["fake_general_reader"]
                }),
                115,
                json!({
                    "fake_general_reader": {"settings": {
                        "threshold": 7_i64, "label": "reader", "tokens": ["one", "two"],
                        "credential": "fake_owned_reference", "forbid_factory": true
                    }},
                    "fake_general_writer": {"settings": {
                        "threshold": 13_i64, "label": "writer", "tokens": ["three"],
                        "forbid_factory": true
                    }}
                }),
            ),
            (
                json!({"bidder_request": ["fake_general_receiver_writer"]}),
                39,
                json!({
                    "fake_general_receiver_writer": {"settings": {
                        "threshold": 99_i64, "label": "unused", "tokens": ["discarded"],
                        "forbid_factory": true
                    }}
                }),
            ),
            (json!({}), 0, json!({})),
        ]
    }

    const ADMISSION_CONTRACTS: [ModuleContract<'static>; 2] = [
        ModuleContract {
            role: Role::General,
            key: "fake_general_reader",
            resource_contract: "fake_general_contract",
        },
        ModuleContract {
            role: Role::General,
            key: "fake_general_writer",
            resource_contract: "fake_general_contract",
        },
    ];

    fn admission_domain() -> ModuleApplicabilityDomain {
        ModuleApplicabilityDomain {
            settings_data_bytes: 115,
            settings_list_cells: 3,
            active_owners: 2,
            general_stage_entries: GeneralStageCounts {
                processed_auction_request: 1,
                bidder_request: 1,
                raw_bidder_response: 0,
                all_processed_bid_responses: 0,
                auction_response: 0,
            },
        }
    }

    // Fictional matcher identities, never installed into an executable profile.
    fn matching_general_qualification(
        domain: ModuleApplicabilityDomain,
        context_bytes: u64,
    ) -> QualifiedModuleResources {
        let catalog = CatalogRequirements {
            build: CatalogBuildIdentity {
                target_abi: "fake-generated-general-matcher",
                features_sha256: [1; 32],
                toolchain_sha256: [2; 32],
                lock_sha256: [3; 32],
            },
            metadata: CatalogRequirement {
                source_sha256: [11; 32],
                qualification_sha256: [12; 32],
            },
            validators: CatalogRequirement {
                source_sha256: [21; 32],
                qualification_sha256: [22; 32],
            },
            registry: CatalogRequirement {
                source_sha256: [31; 32],
                qualification_sha256: [32; 32],
            },
            context: CatalogRequirement {
                source_sha256: [41; 32],
                qualification_sha256: [42; 32],
            },
        };
        let profile = auctioneer_core::test_support::boot_parity_fixture::profile_for_adapter(
            "unequal_explicit_caps",
            "axum",
        );
        let envelope = ModuleResourceEnvelope {
            limits: profile.limits,
            target: profile.target,
            outbound_meta_bytes: profile.outbound_meta_bytes,
            construction_costs: profile.construction_costs,
            product_default_bytes: 271,
            maximum_sync_duration: Duration::from_micros(37),
            maximum_stack_bytes: 41,
        };
        let storage = [CatalogStorage {
            identity: [51; 32],
            costs: CatalogResourceCosts {
                context_per_auction_bytes: context_bytes,
                ..CatalogResourceCosts::UNCHANGED
            },
        }];
        let records = [
            (CatalogOwner::Metadata, catalog.metadata, &[][..]),
            (CatalogOwner::Validators, catalog.validators, &[][..]),
            (CatalogOwner::Registry, catalog.registry, &[][..]),
            (CatalogOwner::Context, catalog.context, &storage[..]),
        ]
        .map(|(owner, required, storage)| QualifiedCatalogContribution {
            owner,
            build: catalog.build,
            source_sha256: required.source_sha256,
            qualification_sha256: required.qualification_sha256,
            storage,
        });
        QualifiedModuleResources::try_new(
            &ModuleResourceRequirements {
                catalog,
                contracts: &ADMISSION_CONTRACTS,
                envelope,
                domain,
            },
            Some(&ModuleResourceRecord {
                catalog: &records,
                contracts: &ADMISSION_CONTRACTS,
                envelope,
                domain,
            }),
        )
        .expect("matching-only records must bind to the generated General contracts")
    }

    fn assert_public_linked_demand_admission() {
        let mut document = policy_document();
        document["general"] = json!({
            "processed_auction_request": ["fake_general_writer"],
            "bidder_request": ["fake_general_reader"]
        });
        let policy: ModulePolicy = serde_json::from_value(document).unwrap();
        policy.validate().unwrap();
        validate_config(&policy).unwrap();
        let before = to_value(&policy).unwrap();
        let demand = ModuleDemand::measure(&policy).unwrap();
        let domain = admission_domain();
        assert_eq!(*demand.measured(), domain);
        let smaller_domain = ModuleApplicabilityDomain {
            settings_data_bytes: 114,
            ..domain
        };
        for (qualified_domain, context_bytes, expected) in [
            (domain, 115, Ok(())),
            (
                smaller_domain,
                115,
                Err(ModuleResourceError::DemandExceeded),
            ),
            (domain, 114, Err(ModuleResourceError::DemandExceeded)),
        ] {
            let qualified = matching_general_qualification(qualified_domain, context_bytes);
            assert_eq!(qualified.domain(), &qualified_domain);
            assert_eq!(
                qualified.catalog_costs().context_per_auction_bytes,
                context_bytes
            );
            for contract in &ADMISSION_CONTRACTS {
                assert!(qualified.covers(contract.role, contract.key, contract.resource_contract));
            }
            assert_eq!(qualified.admit_demand(&demand), expected);
            assert_eq!(to_value(&policy).unwrap(), before);
        }
    }

    #[test]
    fn projected_general_settings_outlive_authoring_policy_and_prune_unselected_owners() {
        assert_catalog_membership();
        assert_eq!(
            size_of::<String>(),
            24,
            "this existing child is a native layout consumer"
        );
        for (selection, bytes, expected) in projection_cases() {
            let owned = {
                let mut document = policy_document();
                document["general"] = selection;
                let policy: ModulePolicy = serde_json::from_value(document).unwrap();
                policy.validate().unwrap();
                validate_config(&policy).unwrap();
                let before = to_value(&policy).unwrap();
                for (name, threshold) in [
                    ("fake_general_reader", 7_i64),
                    ("fake_general_writer", 13),
                    ("fake_general_receiver_writer", 99),
                ] {
                    assert_eq!(
                        before["general_settings"][name]["settings"]["threshold"],
                        json!(threshold)
                    );
                }
                assert_eq!(
                    RuntimeModuleSettings::projected_data_bytes(&policy),
                    Some(bytes)
                );
                let retained = RuntimeModuleSettings::project(&policy);
                assert_eq!(to_value(&policy).unwrap(), before);
                retained
            };
            let view = owned.as_view();
            assert!(view.enrichment.is_none());
            assert!(view.analytics.is_none());
            assert_eq!(
                to_value(view.general.expect("supplied role must be owned")).unwrap(),
                expected,
            );
        }
        assert_public_linked_demand_admission();
    }

    fn assert_checked_plan_order(plan: &GeneralPlan) {
        for (stage, expected) in [
            (
                GeneralStage::ProcessedAuctionRequest,
                &["fake_general_writer", "fake_general_reader"][..],
            ),
            (
                GeneralStage::BidderRequest,
                &["fake_general_reader", "fake_general_writer"][..],
            ),
            (
                GeneralStage::RawBidderResponse,
                &["fake_general_writer"][..],
            ),
            (
                GeneralStage::AllProcessedBidResponses,
                &["fake_general_writer"][..],
            ),
            (GeneralStage::AuctionResponse, &["fake_general_writer"][..]),
        ] {
            assert_eq!(
                plan.for_stage(stage)
                    .iter()
                    .map(|owner| owner.key)
                    .collect::<Vec<_>>(),
                expected,
                "operator order at {stage:?}",
            );
        }
    }

    fn assert_checked_plan_settings(retained: &RuntimeModuleSettings) {
        let view = retained.as_view();
        assert!(view.enrichment.is_none());
        assert!(view.analytics.is_none());
        assert_eq!(
            to_value(
                view.general
                    .expect("selected General settings remain owned")
            )
            .unwrap(),
            json!({
                "fake_general_reader": {"settings": {
                    "threshold": 7_i64, "label": "reader", "tokens": ["one", "two"],
                    "credential": "fake_owned_reference", "forbid_factory": false,
                    "receiver_action": "reject"
                }},
                "fake_general_writer": {"settings": {
                    "threshold": 13_i64, "label": "writer", "tokens": ["three"],
                    "forbid_factory": false, "receiver_action": "block_receiver_name"
                }}
            }),
        );
    }

    fn assert_checked_plan_factories(plan: &GeneralPlan, retained: &RuntimeModuleSettings) {
        for (owner, (expected, blocks)) in plan.for_stage(GeneralStage::BidderRequest).iter().zip([
            (ReceiverDecision::RejectReceiver, &[][..]),
            (ReceiverDecision::Continue, &["fake_wire_leaf"][..]),
        ]) {
            let module = (owner.factory)(retained.as_view().general);
            let mut actions = Proposals::default();
            assert_eq!(
                module.bidder_request(
                    &BidderFacts {
                        receiver: receiver(),
                        root: root(),
                        impressions: &[],
                        data: None,
                    },
                    &mut actions,
                ),
                Ok(expected),
                "selected factory for {}",
                owner.key,
            );
            assert_eq!(
                actions.blocks.as_slice(),
                blocks,
                "selected program for {}",
                owner.key
            );
        }
    }

    #[test]
    fn auction_plan_retains_checked_general_order_and_selected_settings_after_policy_drop() {
        assert_catalog_membership();
        let (plan, retained, stage_storage) = {
            let mut document = policy_document();
            document["general"] = json!({
                "processed_auction_request": ["fake_general_writer", "fake_general_reader"],
                "bidder_request": ["fake_general_reader", "fake_general_writer"],
                "raw_bidder_response": ["fake_general_writer"],
                "all_processed_bid_responses": ["fake_general_writer"],
                "auction_response": ["fake_general_writer"]
            });
            for (name, action) in [
                ("fake_general_reader", "reject"),
                ("fake_general_writer", "block_receiver_name"),
            ] {
                document["general_settings"][name]["settings"]["forbid_factory"] = json!(false);
                document["general_settings"][name]["settings"]["receiver_action"] = json!(action);
            }
            let policy: ModulePolicy = serde_json::from_value(document).unwrap();
            policy.validate().unwrap();
            validate_config(&policy).unwrap();
            let before = to_value(&policy).unwrap();
            assert_eq!(
                before["general_settings"]["fake_general_receiver_writer"]["settings"],
                json!({"threshold": 99_i64, "label": "unused", "tokens": ["discarded"],
                    "forbid_factory": true}),
            );
            let checked = GeneralPlan::try_new(&policy.general, general::registrations()).unwrap();
            assert_checked_plan_order(&checked);
            let stage_storage = [
                GeneralStage::ProcessedAuctionRequest,
                GeneralStage::BidderRequest,
                GeneralStage::RawBidderResponse,
                GeneralStage::AllProcessedBidResponses,
                GeneralStage::AuctionResponse,
            ]
            .map(|stage| (stage, checked.for_stage(stage).as_ptr()));
            let retained = RuntimeModuleSettings::project(&policy);
            let plan = AuctionPlan::new(
                ResolvedAliases::empty(),
                BTreeSet::new(),
                BTreeMap::new(),
                BTreeMap::new(),
            )
            .with_general_plan(checked);
            assert_eq!(to_value(&policy).unwrap(), before);
            (plan, retained, stage_storage)
        };
        assert_checked_plan_settings(&retained);
        let general = plan
            .general_plan()
            .expect("AuctionPlan must retain the moved checked plan");
        assert_checked_plan_order(general);
        for (stage, original_storage) in stage_storage {
            assert!(
                ptr::eq(general.for_stage(stage).as_ptr(), original_storage),
                "move, not clone at {stage:?}"
            );
        }
        assert_checked_plan_factories(general, &retained);
    }

    // These record the generated factory's proposals, not engine admission or
    // commit. Live controller tests must still validate and fund every proposal.
    #[derive(Default)]
    struct Proposals {
        blocks: Vec<String>,
        kept: Vec<usize>,
        removed: Vec<usize>,
    }

    impl Proposals {
        fn blocking(&mut self, change: BlockingAddition<'_>) -> Result<(), GeneralError> {
            let BlockingAddition::AdvertiserDomains(names) = change else {
                return Err(GeneralError::InvalidAction);
            };
            self.blocks
                .extend(names.iter().map(|name| (*name).to_owned()));
            Ok(())
        }
    }

    impl ProcessedActions for Proposals {
        fn add_blocking(&mut self, change: BlockingAddition<'_>) -> Result<(), GeneralError> {
            self.blocking(change)
        }
        fn restrict_to(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
            self.kept.extend_from_slice(indices);
            Ok(())
        }
        fn exclude(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
            self.removed.extend_from_slice(indices);
            Ok(())
        }
    }

    impl BidderActions for Proposals {
        fn add_blocking(&mut self, change: BlockingAddition<'_>) -> Result<(), GeneralError> {
            self.blocking(change)
        }
    }

    impl RawResponseActions for Proposals {
        fn restrict_to(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
            self.kept.extend_from_slice(indices);
            Ok(())
        }
        fn exclude(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
            self.removed.extend_from_slice(indices);
            Ok(())
        }
    }

    impl AggregateActions for Proposals {
        fn restrict_to(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
            self.kept.extend_from_slice(indices);
            Ok(())
        }
        fn exclude(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
            self.removed.extend_from_slice(indices);
            Ok(())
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

    const fn receiver() -> ReceiverFacts<'static> {
        ReceiverFacts {
            original_index: 3,
            requested: "fake_wire_leaf",
            canonical: "fake_wire_base",
        }
    }

    fn candidate(index: usize) -> CandidateFacts<'static> {
        CandidateFacts {
            original_index: index,
            receiver: receiver(),
            impression_index: 5,
            media: MediaType::Banner,
            advertiser_domains: None,
            categories: None,
            taxonomy: None,
            attributes: None,
            deal_id: None,
        }
    }

    fn data(user_id: Option<&str>, precision: Option<Precision>) -> GeneralData<'_> {
        GeneralData {
            user_keywords: None,
            user_id,
            buyer_uid: None,
            device_advertising_id: None,
            user_coordinates: None,
            device_coordinates: None,
            device_ipv4: precision.map(|precision| Ipv4Fact {
                address: Ipv4Addr::new(192, 0, 2, 0),
                keep_bits: if precision == Precision::Exact {
                    32
                } else {
                    24
                },
                precision,
            }),
            device_ipv6: None,
            source_tid: None,
            impression_tids: &[],
        }
    }

    fn program_policy(settings: Value) -> ModulePolicy {
        let policy: ModulePolicy = serde_json::from_value(json!({
            "request_timing": {"minimum_bidder_window_ms": 17_u64, "construction_allowance_ms": 29_u64},
            "general": {"bidder_request": ["fake_general_writer"]},
            "general_settings": {"fake_general_writer": {"settings": settings}},
        })).unwrap();
        policy.validate().unwrap();
        policy
    }

    fn instance(policy: &ModulePolicy) -> Box<dyn GeneralModule + '_> {
        validate_config(policy).unwrap();
        let owner = auctioneer_provider::general::registrations()
            .iter()
            .find(|owner| owner.key == "fake_general_writer")
            .unwrap();
        (owner.factory)(policy.general_settings.as_ref())
    }

    #[test]
    fn generated_general_program_reaches_every_real_trait_stage() {
        let policy = program_policy(json!({
            "processed_action": "reject", "receiver_action": "reject",
            "raw_action": "keep", "raw_index": 7_i64,
            "aggregate_action": "exclude", "aggregate_index": 11_i64,
            "final_selected": 1_i64
        }));
        let module = instance(&policy);
        let mut actions = Proposals::default();
        assert_eq!(
            module.processed_auction_request(
                &ProcessedFacts {
                    root: root(),
                    impressions: &[],
                    requested_entries: &[],
                    data: None,
                },
                &mut actions
            ),
            Ok(AuctionDecision::RejectAuction)
        );
        assert_eq!(
            module.bidder_request(
                &BidderFacts {
                    receiver: receiver(),
                    root: root(),
                    impressions: &[],
                    data: None,
                },
                &mut actions
            ),
            Ok(ReceiverDecision::RejectReceiver)
        );
        let candidates = [candidate(7), candidate(11)];
        module
            .raw_bidder_response(
                &RawResponseFacts {
                    receiver: receiver(),
                    candidates: &candidates,
                    blocking_state: None,
                },
                &mut actions,
            )
            .unwrap();
        assert_eq!(actions.kept, [7]);
        module
            .all_processed_bid_responses(
                &AggregateFacts {
                    candidates: &candidates,
                    blocking_states: &[],
                },
                &mut actions,
            )
            .unwrap();
        assert_eq!(actions.removed, [11]);
        assert_eq!(
            module.auction_response(&FinalFacts {
                selected: &candidates
            }),
            Err(GeneralError::InvalidAction)
        );
        module
            .auction_response(&FinalFacts {
                selected: &candidates[..1],
            })
            .unwrap();
    }

    #[test]
    fn generated_general_predicates_observe_presence_and_supplied_precision() {
        let policy = program_policy(json!({
            "processed_action": "exclude", "processed_when": "present_user_id", "processed_index": 9_i64,
            "receiver_action": "reject", "receiver_when": "present_exact_ipv4"
        }));
        let module = instance(&policy);
        let entries = [RequestedEntryFacts {
            original_index: 9,
            receiver: receiver(),
            impression_index: 5,
        }];
        for (user, precision, removed, result) in [
            (None, None, false, ReceiverDecision::Continue),
            (Some("fake_id"), None, true, ReceiverDecision::Continue),
            (
                None,
                Some(Precision::Exact),
                false,
                ReceiverDecision::RejectReceiver,
            ),
            (
                Some("fake_id"),
                Some(Precision::Coarse),
                true,
                ReceiverDecision::Continue,
            ),
            (
                Some("fake_id"),
                Some(Precision::Exact),
                true,
                ReceiverDecision::RejectReceiver,
            ),
        ] {
            let values = data(user, precision);
            let mut actions = Proposals::default();
            assert_eq!(
                module.processed_auction_request(
                    &ProcessedFacts {
                        root: root(),
                        impressions: &[],
                        requested_entries: &entries,
                        data: Some(&values),
                    },
                    &mut actions
                ),
                Ok(AuctionDecision::Continue)
            );
            assert_eq!(
                actions.removed.as_slice(),
                if removed { &[9][..] } else { &[] }
            );
            assert_eq!(
                module.bidder_request(
                    &BidderFacts {
                        receiver: receiver(),
                        root: root(),
                        impressions: &[],
                        data: Some(&values),
                    },
                    &mut actions
                ),
                Ok(result)
            );
        }
    }

    #[test]
    fn generated_general_factory_uses_selected_request_owned_settings() {
        for name in [
            "fake_general_reader",
            "fake_general_writer",
            "fake_general_receiver_writer",
        ] {
            let retained = {
                let mut document = policy_document();
                document["general"] = json!({"bidder_request": [name]});
                document["general_settings"][name]["settings"] = json!({
                    "receiver_action": "block_receiver_name", "forbid_factory": false
                });
                let policy: ModulePolicy = serde_json::from_value(document).unwrap();
                policy.validate().unwrap();
                validate_config(&policy).unwrap();
                RuntimeModuleSettings::project(&policy)
            };
            let selected = to_value(retained.as_view().general.unwrap()).unwrap();
            assert_eq!(selected.as_object().unwrap().len(), 1);
            assert_eq!(
                selected[name]["settings"]["receiver_action"],
                json!("block_receiver_name")
            );
            let owner = auctioneer_provider::general::registrations()
                .iter()
                .find(|owner| owner.key == name)
                .unwrap();
            let module = (owner.factory)(retained.as_view().general);
            let mut actions = Proposals::default();
            assert_eq!(
                module.bidder_request(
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
            assert_eq!(actions.blocks, ["fake_wire_leaf"]);
        }
    }

    #[test]
    fn generated_general_invalid_settings_refuse_without_constructing_a_module() {
        for active in [false, true] {
            for (settings, field) in [
                (
                    json!({"processed_action": "untrusted-value"}),
                    "processed_action",
                ),
                (json!({"processed_action": "exclude"}), "processed_index"),
                (
                    json!({"receiver_action": "reject", "receiver_when": "untrusted-value"}),
                    "receiver_when",
                ),
                (
                    json!({"raw_action": "keep", "raw_index": -1_i64}),
                    "raw_index",
                ),
                (json!({"aggregate_index": 0_i64}), "aggregate_index"),
                (json!({"final_selected": -1_i64}), "final_selected"),
            ] {
                let mut settings = settings;
                settings["forbid_factory"] = json!(true);
                let mut policy = program_policy(settings);
                if !active {
                    policy.general.bidder_request.clear();
                }
                assert_eq!(
                    validate_config(&policy),
                    Err(ModuleConfigError {
                        field,
                        reason: "invalid_fake_program",
                    })
                );
            }
        }
    }

    #[test]
    fn generated_general_forbidden_constructor_requires_the_exact_sentinel() {
        let policy = program_policy(json!({"forbid_factory": true, "receiver_action": "reject"}));
        validate_config(&policy).unwrap();
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            let _module = instance(&policy);
        }));
        let payload = outcome
            .err()
            .expect("the real canonical constructor must refuse");
        assert_eq!(
            payload.downcast_ref::<&str>().copied(),
            Some("fake_general_forbidden_construction")
        );
        let positive =
            program_policy(json!({"forbid_factory": false, "receiver_action": "reject"}));
        assert_eq!(
            instance(&positive).bidder_request(
                &BidderFacts {
                    receiver: receiver(),
                    root: root(),
                    impressions: &[],
                    data: None,
                },
                &mut Proposals::default()
            ),
            Ok(ReceiverDecision::RejectReceiver)
        );
    }

    #[test]
    fn generated_general_instances_do_not_share_programs_or_call_history() {
        let reject = program_policy(json!({"receiver_action": "reject"}));
        let allow = program_policy(json!({"receiver_action": "continue"}));
        let reject = instance(&reject);
        let allow = instance(&allow);
        for _ in 0_u8..3 {
            for (module, expected) in [
                (&reject, ReceiverDecision::RejectReceiver),
                (&allow, ReceiverDecision::Continue),
            ] {
                assert_eq!(
                    module.bidder_request(
                        &BidderFacts {
                            receiver: receiver(),
                            root: root(),
                            impressions: &[],
                            data: None,
                        },
                        &mut Proposals::default()
                    ),
                    Ok(expected)
                );
            }
        }
    }
}
