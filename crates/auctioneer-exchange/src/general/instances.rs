//! Request-owned instances over checked declarations, never another catalog.

use auctioneer_config_data::modules::GeneralStage;
use auctioneer_provider::general::{GeneralError, GeneralModule, GeneralPlan, GeneralRegistration};
use auctioneer_provider::module_settings::general::SettingsMap;
use std::ptr;

pub(super) struct GeneralInstance<'cfg> {
    registration: &'static GeneralRegistration,
    module: Box<dyn GeneralModule + 'cfg>,
}

pub(super) struct GeneralInstances<'cfg> {
    storage: Vec<GeneralInstance<'cfg>>,
}

/// Eligibility follows the host gates; storage and all boxes need prior funding.
/// This owner grants no permission and must not grow the supplied slot buffer.
pub(super) fn construct_instances<'cfg>(
    plan: &GeneralPlan,
    eligible: &[&'static GeneralRegistration],
    settings: Option<&'cfg SettingsMap>,
    storage: Vec<GeneralInstance<'cfg>>,
) -> Result<GeneralInstances<'cfg>, GeneralError> {
    if !storage.is_empty() {
        return Err(GeneralError::InvalidAction);
    }
    for (index, owner) in eligible.iter().copied().enumerate() {
        let duplicate = eligible
            .iter()
            .take(index)
            .any(|earlier| ptr::eq(*earlier, owner));
        if duplicate || !plan_contains(plan, owner) {
            return Err(GeneralError::InvalidAction);
        }
    }
    if storage.capacity() < eligible.len() {
        return Err(GeneralError::CapacityUnavailable);
    }
    // Validate the whole selection before the first factory can run.
    let mut instances = GeneralInstances { storage };
    for registration in eligible {
        instances.insert(registration, settings)?;
    }
    Ok(instances)
}

fn plan_contains(plan: &GeneralPlan, owner: &'static GeneralRegistration) -> bool {
    [
        GeneralStage::ProcessedAuctionRequest,
        GeneralStage::BidderRequest,
        GeneralStage::RawBidderResponse,
        GeneralStage::AllProcessedBidResponses,
        GeneralStage::AuctionResponse,
    ]
    .into_iter()
    .any(|stage| {
        plan.for_stage(stage)
            .iter()
            .any(|selected| ptr::eq(*selected, owner))
    })
}

impl<'cfg> GeneralInstances<'cfg> {
    /// A canonical callback control for inline driver units, never live admission.
    #[cfg(test)]
    pub(super) fn component_control(
        owner: &'static GeneralRegistration,
        module: Box<dyn GeneralModule + 'cfg>,
    ) -> Self {
        Self {
            storage: vec![GeneralInstance {
                registration: owner,
                module,
            }],
        }
    }

    /// Borrowed canonical controls for a composed inline driver unit only.
    #[cfg(test)]
    pub(super) fn component_controls(
        modules: Vec<(&'static GeneralRegistration, Box<dyn GeneralModule + 'cfg>)>,
    ) -> Self {
        Self {
            storage: modules
                .into_iter()
                .map(|(registration, module)| GeneralInstance {
                    registration,
                    module,
                })
                .collect(),
        }
    }

    /// The caller checks required facts before requesting this lazy insertion.
    pub(super) fn ensure(
        &mut self,
        plan: &GeneralPlan,
        owner: &'static GeneralRegistration,
        settings: Option<&'cfg SettingsMap>,
    ) -> Result<&(dyn GeneralModule + 'cfg), GeneralError> {
        if !plan_contains(plan, owner) {
            return Err(GeneralError::InvalidAction);
        }
        if !self
            .storage
            .iter()
            .any(|entry| ptr::eq(entry.registration, owner))
        {
            self.insert(owner, settings)?;
        }
        self.get(owner)
    }

    fn insert(
        &mut self,
        owner: &'static GeneralRegistration,
        settings: Option<&'cfg SettingsMap>,
    ) -> Result<(), GeneralError> {
        if self.storage.len() == self.storage.capacity() {
            return Err(GeneralError::CapacityUnavailable);
        }
        self.storage.push(GeneralInstance {
            registration: owner,
            module: (owner.factory)(settings),
        });
        Ok(())
    }

    pub(super) fn get(
        &self,
        owner: &'static GeneralRegistration,
    ) -> Result<&(dyn GeneralModule + 'cfg), GeneralError> {
        self.storage
            .iter()
            .find(|entry| ptr::eq(entry.registration, owner))
            .map(|entry| entry.module.as_ref())
            .ok_or(GeneralError::UnsupportedStage)
    }
}

#[cfg(any(test, feature = "test-support"))]
pub(super) const fn layouts() -> [super::LayoutRow; 2] {
    [
        super::layout::<GeneralInstance<'static>>("GeneralInstance"),
        super::layout::<GeneralInstances<'static>>("GeneralInstances"),
    ]
}

#[cfg(test)]
mod tests {
    use super::{GeneralInstance, construct_instances};
    use auctioneer_config_data::modules::{GeneralStage, GeneralStages};
    use auctioneer_provider::general::{
        FinalFacts, GeneralError, GeneralModule, GeneralPlan, GeneralRegistration,
        GeneralStageRegistration,
    };
    use auctioneer_provider::module_settings::general::SettingsMap;
    use auctioneer_provider::test_support::fake_general::{
        FakeGeneralProgram, create_general_with_program,
    };
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::ptr;

    const STAGES: [GeneralStage; 5] = [
        GeneralStage::ProcessedAuctionRequest,
        GeneralStage::BidderRequest,
        GeneralStage::RawBidderResponse,
        GeneralStage::AllProcessedBidResponses,
        GeneralStage::AuctionResponse,
    ];

    static CAPABILITIES: [GeneralStageRegistration; 5] = [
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

    fn first(settings: Option<&SettingsMap>) -> Box<dyn GeneralModule + '_> {
        create_general_with_program(FakeGeneralProgram {
            final_selected: Some(usize::from(settings.is_some())),
            ..FakeGeneralProgram::default()
        })
    }

    fn second(_settings: Option<&SettingsMap>) -> Box<dyn GeneralModule + '_> {
        create_general_with_program(FakeGeneralProgram {
            final_selected: Some(2),
            ..FakeGeneralProgram::default()
        })
    }

    fn forbidden(_settings: Option<&SettingsMap>) -> Box<dyn GeneralModule + '_> {
        create_general_with_program(FakeGeneralProgram {
            forbid_construction: true,
            ..FakeGeneralProgram::default()
        })
    }

    static OWNERS: [GeneralRegistration; 3] = [
        GeneralRegistration {
            key: "fake_instance_first",
            resource_contract: "fake_instance_contract",
            stages: &CAPABILITIES,
            factory: first,
        },
        GeneralRegistration {
            key: "fake_instance_second",
            resource_contract: "fake_instance_contract",
            stages: &CAPABILITIES,
            factory: second,
        },
        GeneralRegistration {
            key: "fake_instance_forbidden",
            resource_contract: "fake_instance_contract",
            stages: &CAPABILITIES,
            factory: forbidden,
        },
    ];

    static IMPOSTOR: GeneralRegistration = GeneralRegistration {
        key: "fake_instance_first",
        resource_contract: "fake_instance_contract",
        stages: &CAPABILITIES,
        factory: forbidden,
    };

    fn plan(rows: [&[usize]; 5]) -> GeneralPlan {
        let names = |indices: &[usize]| {
            indices
                .iter()
                .map(|index| OWNERS[*index].key.to_owned())
                .collect()
        };
        GeneralPlan::try_new(
            &GeneralStages {
                processed_auction_request: names(rows[0]),
                bidder_request: names(rows[1]),
                raw_bidder_response: names(rows[2]),
                all_processed_bid_responses: names(rows[3]),
                auction_response: names(rows[4]),
            },
            &OWNERS,
        )
        .unwrap()
    }

    #[test]
    fn instance_owner_reuses_distinct_boxes_across_all_five_operator_orders() {
        let checked = plan([&[1, 0], &[0, 1], &[1], &[0], &[1, 0]]);
        let storage = Vec::with_capacity(2);
        let original_slots = storage.as_ptr();
        let original_capacity = storage.capacity();
        let instances =
            construct_instances(&checked, &[&OWNERS[0], &OWNERS[1]], None, storage).unwrap();
        assert_eq!(instances.storage.len(), 2);
        assert_eq!(instances.storage.capacity(), original_capacity);
        assert_eq!(instances.storage.as_ptr(), original_slots);
        let first_instance = instances.get(&OWNERS[0]).unwrap();
        let second_instance = instances.get(&OWNERS[1]).unwrap();
        assert!(!ptr::eq(first_instance, second_instance));
        for (stage, expected) in STAGES.into_iter().zip([
            ["fake_instance_second", "fake_instance_first"].as_slice(),
            ["fake_instance_first", "fake_instance_second"].as_slice(),
            ["fake_instance_second"].as_slice(),
            ["fake_instance_first"].as_slice(),
            ["fake_instance_second", "fake_instance_first"].as_slice(),
        ]) {
            let ordered = checked.for_stage(stage);
            assert_eq!(ordered.len(), expected.len());
            for (owner, expected_key) in ordered.iter().zip(expected) {
                assert_eq!(owner.key, *expected_key);
                let module = instances.get(owner).unwrap();
                let retained = if *expected_key == "fake_instance_first" {
                    first_instance
                } else {
                    second_instance
                };
                assert!(ptr::eq(module, retained));
            }
        }
        assert_eq!(
            first_instance.auction_response(&FinalFacts { selected: &[] }),
            Ok(())
        );
        assert_eq!(
            second_instance.auction_response(&FinalFacts { selected: &[] }),
            Err(GeneralError::InvalidAction)
        );
        drop(checked);
        assert_eq!(instances.storage.len(), 2);
        for (index, stage) in STAGES.into_iter().enumerate() {
            let indices = [0_usize];
            let mut rows: [&[usize]; 5] = [&[]; 5];
            rows[index] = &indices;
            let stage_plan = plan(rows);
            assert_eq!(stage_plan.for_stage(stage).len(), 1);
            let selected =
                construct_instances(&stage_plan, &[&OWNERS[0]], None, Vec::with_capacity(1))
                    .unwrap();
            assert_eq!(selected.storage.len(), 1);
            assert_eq!(
                selected
                    .get(&OWNERS[0])
                    .unwrap()
                    .auction_response(&FinalFacts { selected: &[] }),
                Ok(())
            );
            assert_eq!(
                construct_instances(&stage_plan, &[&OWNERS[2]], None, Vec::with_capacity(1)).err(),
                Some(GeneralError::InvalidAction)
            );
        }
    }

    #[test]
    fn instance_capacity_refuses_before_factory_and_equality_reaches_its_sentinel() {
        let checked = plan([&[2], &[], &[], &[], &[]]);
        assert_eq!(
            construct_instances(&checked, &[&OWNERS[2]], None, Vec::new()).err(),
            Some(GeneralError::CapacityUnavailable)
        );
        let equality = catch_unwind(AssertUnwindSafe(|| {
            construct_instances(&checked, &[&OWNERS[2]], None, Vec::with_capacity(1))
                .map(|_instances| ())
        }));
        let Err(payload) = equality else {
            panic!("sufficient slots must reach the canonical forbidden factory");
        };
        assert_eq!(
            payload.downcast_ref::<&str>().copied(),
            Some("fake_general_forbidden_construction")
        );
    }

    #[test]
    fn instance_eligibility_refuses_duplicates_foreign_descriptors_and_nonempty_storage() {
        let checked = plan([&[2], &[], &[], &[], &[]]);
        for eligible in [
            [&OWNERS[2], &OWNERS[2]],
            [&OWNERS[2], &IMPOSTOR],
            [&OWNERS[2], &OWNERS[0]],
        ] {
            assert_eq!(
                construct_instances(&checked, &eligible, None, Vec::with_capacity(2)).err(),
                Some(GeneralError::InvalidAction)
            );
        }
        let matching_key = plan([&[0], &[], &[], &[], &[]]);
        assert_eq!(
            construct_instances(&matching_key, &[&IMPOSTOR], None, Vec::with_capacity(1)).err(),
            Some(GeneralError::InvalidAction)
        );
        let mut occupied = Vec::with_capacity(2);
        occupied.push(GeneralInstance {
            registration: &OWNERS[0],
            module: first(None),
        });
        assert_eq!(
            construct_instances(&checked, &[&OWNERS[2]], None, occupied).err(),
            Some(GeneralError::InvalidAction)
        );
    }

    #[test]
    fn instance_owner_never_constructs_ineligible_owners_or_substitutes_same_key_descriptors() {
        let checked = plan([&[2, 0], &[0, 2], &[], &[], &[2]]);
        let instances =
            construct_instances(&checked, &[&OWNERS[0]], None, Vec::with_capacity(1)).unwrap();
        assert_eq!(instances.storage.len(), 1);
        assert_eq!(
            instances.get(&OWNERS[2]).err(),
            Some(GeneralError::UnsupportedStage)
        );
        assert_eq!(
            instances.get(&IMPOSTOR).err(),
            Some(GeneralError::UnsupportedStage)
        );
        assert_eq!(
            instances
                .get(&OWNERS[0])
                .unwrap()
                .auction_response(&FinalFacts { selected: &[] }),
            Ok(())
        );
        let empty = construct_instances(&checked, &[], None, Vec::new()).unwrap();
        assert!(empty.storage.is_empty());
        assert_eq!(empty.storage.capacity(), 0);
    }

    #[test]
    fn instance_factories_preserve_settings_presence_without_mutating_the_map() {
        let checked = plan([&[0], &[], &[], &[], &[0]]);
        let settings: SettingsMap = serde_json::from_value(serde_json::json!({})).unwrap();
        let before = serde_json::to_value(&settings).unwrap();
        for (supplied, expected) in [
            (None, Ok(())),
            (Some(&settings), Err(GeneralError::InvalidAction)),
        ] {
            let instances =
                construct_instances(&checked, &[&OWNERS[0]], supplied, Vec::with_capacity(1))
                    .unwrap();
            assert_eq!(
                instances
                    .get(&OWNERS[0])
                    .unwrap()
                    .auction_response(&FinalFacts { selected: &[] }),
                expected
            );
            assert_eq!(serde_json::to_value(&settings).unwrap(), before);
        }
    }
}
