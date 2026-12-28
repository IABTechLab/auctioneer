//! Explicit qualification domains and borrowed demand; no storage grant by measurement.

use crate::general::GeneralRegistration;
use crate::module_resources::{ModuleContract, ModuleResourceError};
use crate::module_settings::ModulePolicy;
use auctioneer_config::modules::Role;

/// Ordered-entry populations for the five existing General stages.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GeneralStageCounts {
    pub processed_auction_request: u64,
    pub bidder_request: u64,
    pub raw_bidder_response: u64,
    pub all_processed_bid_responses: u64,
    pub auction_response: u64,
}

/// Mandatory host/evidence applicability, never operator knobs or new reserves.
/// The complete Context qualification covers every admitted value distribution,
/// owner combination and implemented overlap inside this domain and envelope.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ModuleApplicabilityDomain {
    /// Selected initialized payload, including string-list cell storage.
    pub settings_data_bytes: u64,
    /// Selected string-list elements, including empty strings; not extra bytes.
    pub settings_list_cells: u64,
    /// Distinct selected role/key identities before request-time host skips.
    pub active_owners: u64,
    pub general_stage_entries: GeneralStageCounts,
}

/// One shared selection predicate borrowing the existing authoring policy.
/// This data-only view validates nothing and grants no activation or funding.
#[derive(Clone, Copy)]
pub struct ModuleSelection<'policy> {
    policy: &'policy ModulePolicy,
}

impl<'policy> ModuleSelection<'policy> {
    #[must_use]
    pub const fn from_policy(policy: &'policy ModulePolicy) -> Self {
        Self { policy }
    }

    /// Whether the exact role/key is listed in any of its existing order lists.
    #[must_use]
    pub fn selected(&self, role: Role, name: &str) -> bool {
        match role {
            Role::Enrichment => self.policy.enrichment.iter().any(|key| key == name),
            Role::Analytics => self.policy.analytics.iter().any(|key| key == name),
            Role::General => self
                .policy
                .general
                .entries()
                .into_iter()
                .any(|(_, names)| names.iter().any(|key| key == name)),
        }
    }
}

/// Privately measured applicability, not caller-authored numeric assertions.
/// Its selection borrows the policy; no settings or provider instance is owned.
pub struct ModuleDemand<'policy> {
    selection: ModuleSelection<'policy>,
    measured: ModuleApplicabilityDomain,
}

impl<'policy> ModuleDemand<'policy> {
    /// Measure selected initialized data and populations without cloning,
    /// serialization, owner callbacks, secret lookup or provider construction.
    ///
    /// # Errors
    /// Refuses while the tests-first measurement boundary is not implemented.
    pub fn measure(policy: &'policy ModulePolicy) -> Result<Self, ModuleResourceError> {
        let _: &ModulePolicy = policy;
        Err(ModuleResourceError::DemandUnavailable)
    }

    /// Borrow logical demand dimensions; these are not physical storage bounds.
    #[must_use]
    pub const fn measured(&self) -> &ModuleApplicabilityDomain {
        &self.measured
    }
}

pub(crate) fn bind_domain(
    expected: &ModuleApplicabilityDomain,
    supplied: &ModuleApplicabilityDomain,
    contracts: &[ModuleContract<'_>],
    registrations: &[GeneralRegistration],
) -> Result<(), ModuleResourceError> {
    let _: &ModuleApplicabilityDomain = expected;
    let _: &ModuleApplicabilityDomain = supplied;
    let _: &[ModuleContract<'_>] = contracts;
    let _: &[GeneralRegistration] = registrations;
    Err(ModuleResourceError::DemandUnavailable)
}

pub(crate) fn admit_demand(
    domain: &ModuleApplicabilityDomain,
    contracts: &[ModuleContract<'_>],
    demand: &ModuleDemand<'_>,
    catalog_context_bytes: u64,
    registrations: &[GeneralRegistration],
) -> Result<(), ModuleResourceError> {
    bind_domain(domain, domain, contracts, registrations)?;
    let _: &ModulePolicy = demand.selection.policy;
    let _: &ModuleApplicabilityDomain = &demand.measured;
    let _: u64 = catalog_context_bytes;
    Err(ModuleResourceError::DemandUnavailable)
}

#[cfg(test)]
mod tests {
    use super::{
        GeneralStageCounts, ModuleApplicabilityDomain, ModuleDemand, ModuleSelection, admit_demand,
        bind_domain,
    };
    use crate::ModuleConfigError;
    use crate::general::{GeneralModule, GeneralRegistration, GeneralStageRegistration};
    use crate::module_resources::{ModuleContract, ModuleResourceError};
    use crate::module_settings::{ModulePolicy, general::SettingsMap};
    use auctioneer_config::modules::{GeneralStage, Role};
    use serde_json::json;
    use std::ptr;

    const DOMAIN: ModuleApplicabilityDomain = ModuleApplicabilityDomain {
        settings_data_bytes: 95,
        settings_list_cells: 3,
        active_owners: 2,
        general_stage_entries: GeneralStageCounts {
            processed_auction_request: 1,
            bidder_request: 1,
            raw_bidder_response: 1,
            all_processed_bid_responses: 1,
            auction_response: 1,
        },
    };

    const CONTRACTS: [ModuleContract<'static>; 2] = [
        ModuleContract {
            role: Role::Enrichment,
            key: "fake_enrichment",
            resource_contract: "fake_fetch",
        },
        ModuleContract {
            role: Role::General,
            key: "fake_general",
            resource_contract: "fake_policy",
        },
    ];

    static STAGES: [GeneralStageRegistration; 5] = [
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

    fn forbid_construction<'cfg>(
        _settings: Option<&'cfg SettingsMap>,
    ) -> Box<dyn GeneralModule + 'cfg> {
        panic!("fake_applicability_constructed_provider");
    }

    static REGISTRATIONS: [GeneralRegistration; 1] = [GeneralRegistration {
        key: "fake_general",
        resource_contract: "fake_policy",
        stages: &STAGES,
        factory: forbid_construction,
    }];

    fn policy() -> ModulePolicy {
        serde_json::from_value(json!({
            "enrichment": ["fake_enrichment"],
            "general": {
                "processed_auction_request": ["fake_general"],
                "bidder_request": ["fake_general"],
                "raw_bidder_response": ["fake_general"],
                "all_processed_bid_responses": ["fake_general"],
                "auction_response": ["fake_general"]
            },
            "request_timing": {
                "minimum_bidder_window_ms": 17_u64,
                "construction_allowance_ms": 29_u64
            }
        }))
        .unwrap()
    }

    fn empty_domain() -> ModuleApplicabilityDomain {
        ModuleApplicabilityDomain {
            settings_data_bytes: 0,
            settings_list_cells: 0,
            active_owners: 0,
            general_stage_entries: GeneralStageCounts {
                processed_auction_request: 0,
                bidder_request: 0,
                raw_bidder_response: 0,
                all_processed_bid_responses: 0,
                auction_response: 0,
            },
        }
    }

    fn dimension(domain: &mut ModuleApplicabilityDomain, field: u8) -> &mut u64 {
        match field {
            0 => &mut domain.settings_data_bytes,
            1 => &mut domain.settings_list_cells,
            2 => &mut domain.active_owners,
            3 => &mut domain.general_stage_entries.processed_auction_request,
            4 => &mut domain.general_stage_entries.bidder_request,
            5 => &mut domain.general_stage_entries.raw_bidder_response,
            6 => &mut domain.general_stage_entries.all_processed_bid_responses,
            _ => &mut domain.general_stage_entries.auction_response,
        }
    }

    #[test]
    fn applicability_domain_identity_varies_each_dimension_against_unchanged_expectations() {
        for field in 0_u8..8 {
            let mut supplied = DOMAIN;
            *dimension(&mut supplied, field) += 1;
            assert_eq!(
                bind_domain(&DOMAIN, &supplied, &CONTRACTS, &REGISTRATIONS),
                Err(ModuleResourceError::DomainMismatch),
                "independently changed field {field}",
            );
            assert_eq!(DOMAIN.settings_data_bytes, 95);
            assert_eq!(DOMAIN.settings_list_cells, 3);
            assert_eq!(DOMAIN.active_owners, 2);
            assert_eq!(DOMAIN.general_stage_entries.auction_response, 1);
        }
    }

    #[test]
    fn agreeing_domains_cannot_exceed_the_covered_owner_population() {
        let mut excessive = DOMAIN;
        excessive.active_owners = 3;
        assert_eq!(
            bind_domain(&excessive, &excessive, &CONTRACTS, &REGISTRATIONS),
            Err(ModuleResourceError::InvalidDomain),
        );
    }

    #[test]
    fn agreeing_domains_cannot_exceed_each_covered_general_stage_population() {
        for field in 3_u8..8 {
            let mut excessive = DOMAIN;
            *dimension(&mut excessive, field) = 2;
            assert_eq!(
                bind_domain(&excessive, &excessive, &CONTRACTS, &REGISTRATIONS),
                Err(ModuleResourceError::InvalidDomain),
                "independently excessive stage field {field}",
            );
        }
    }

    #[test]
    fn agreeing_domains_cannot_exceed_the_existing_order_limit_with_sufficient_linked_support() {
        let mut contracts = Vec::new();
        let mut registrations = Vec::new();
        for index in 0_u16..129 {
            let key: &'static str = Box::leak(format!("fake_domain_{index}").into_boxed_str());
            contracts.push(ModuleContract {
                role: Role::General,
                key,
                resource_contract: "fake_policy",
            });
            registrations.push(GeneralRegistration {
                key,
                resource_contract: "fake_policy",
                stages: &STAGES,
                factory: forbid_construction,
            });
        }
        for (count, expected) in [
            (128_u64, Ok(())),
            (129, Err(ModuleResourceError::InvalidDomain)),
        ] {
            let mut bounded = empty_domain();
            bounded.active_owners = 129;
            bounded.general_stage_entries.bidder_request = count;
            assert_eq!(
                bind_domain(&bounded, &bounded, &contracts, &registrations),
                expected,
            );
        }
    }

    #[test]
    fn agreeing_domains_refuse_unrepresentable_list_cell_backing() {
        let mut excessive = DOMAIN;
        excessive.settings_list_cells = u64::MAX;
        assert_eq!(
            bind_domain(&excessive, &excessive, &CONTRACTS, &REGISTRATIONS),
            Err(ModuleResourceError::InvalidDomain),
        );
    }

    #[test]
    fn agreeing_domains_refuse_unrepresentable_settings_backing() {
        let mut excessive = DOMAIN;
        excessive.settings_data_bytes = u64::MAX;
        assert_eq!(
            bind_domain(&excessive, &excessive, &CONTRACTS, &REGISTRATIONS),
            Err(ModuleResourceError::InvalidDomain),
        );
    }

    #[test]
    fn equal_qualified_domain_and_measured_demand_are_admitted_without_construction() {
        let authoring = policy();
        let demand = ModuleDemand {
            selection: ModuleSelection::from_policy(&authoring),
            measured: DOMAIN,
        };
        assert_eq!(
            admit_demand(&DOMAIN, &CONTRACTS, &demand, 96, &REGISTRATIONS),
            Ok(())
        );
    }

    #[test]
    fn each_independent_one_over_demand_refuses_the_qualified_domain() {
        let authoring = policy();
        for field in 0_u8..8 {
            let mut measured = DOMAIN;
            *dimension(&mut measured, field) += 1;
            let demand = ModuleDemand {
                selection: ModuleSelection::from_policy(&authoring),
                measured,
            };
            assert_eq!(
                admit_demand(&DOMAIN, &CONTRACTS, &demand, 96, &REGISTRATIONS),
                Err(ModuleResourceError::DemandExceeded),
                "independently excessive demand field {field}",
            );
        }
    }

    #[test]
    fn empty_and_non_data_owner_demands_need_no_initialized_settings_data() {
        let empty: ModulePolicy = serde_json::from_value(json!({})).unwrap();
        let zero = empty_domain();
        let demand = ModuleDemand {
            selection: ModuleSelection::from_policy(&empty),
            measured: zero,
        };
        assert_eq!(admit_demand(&zero, &[], &demand, 96, &[]), Ok(()));
        let authoring = policy();
        let mut scalar_only = DOMAIN;
        scalar_only.settings_data_bytes = 0;
        scalar_only.settings_list_cells = 0;
        let demand = ModuleDemand {
            selection: ModuleSelection::from_policy(&authoring),
            measured: scalar_only,
        };
        assert_eq!(
            admit_demand(&scalar_only, &CONTRACTS, &demand, 96, &REGISTRATIONS),
            Ok(()),
        );
    }

    #[test]
    fn empty_policy_measurement_borrows_the_authoring_policy_without_inventing_demand() {
        let authoring: ModulePolicy = serde_json::from_value(json!({})).unwrap();
        let demand = ModuleDemand::measure(&authoring).expect("empty demand must be measurable");
        assert!(ptr::eq(demand.selection.policy, &authoring));
        assert_eq!(demand.measured, empty_domain());
    }

    #[test]
    fn selected_names_must_be_covered_before_numeric_demand_is_admitted() {
        let authoring = policy();
        let demand = ModuleDemand {
            selection: ModuleSelection::from_policy(&authoring),
            measured: DOMAIN,
        };
        let uncovered = [
            ModuleContract {
                key: "fake_other_enrichment",
                ..CONTRACTS[0]
            },
            CONTRACTS[1],
        ];
        assert_eq!(
            admit_demand(&DOMAIN, &uncovered, &demand, 96, &REGISTRATIONS),
            Err(ModuleResourceError::ContractCoverage),
        );
    }

    #[test]
    fn selected_general_stages_reuse_the_checked_activation_error_before_demand_bounds() {
        static PROCESSED_ONLY: [GeneralRegistration; 1] = [GeneralRegistration {
            key: "fake_general",
            resource_contract: "fake_policy",
            stages: &[GeneralStageRegistration {
                stage: GeneralStage::ProcessedAuctionRequest,
                facts: &[],
                may_add_blocking: false,
            }],
            factory: forbid_construction,
        }];
        let mut bounded = empty_domain();
        bounded.active_owners = 2;
        bounded.general_stage_entries.processed_auction_request = 1;
        let authoring = policy();
        let demand = ModuleDemand {
            selection: ModuleSelection::from_policy(&authoring),
            measured: DOMAIN,
        };
        assert_eq!(
            admit_demand(&bounded, &CONTRACTS, &demand, 96, &PROCESSED_ONLY),
            Err(ModuleResourceError::Config(ModuleConfigError {
                field: "modules.general",
                reason: "unsupported_stage",
            })),
        );
    }

    #[test]
    fn borrowed_selection_reuses_exact_role_and_any_general_stage_membership() {
        let authoring = policy();
        let selection = ModuleSelection::from_policy(&authoring);
        assert!(selection.selected(Role::Enrichment, "fake_enrichment"));
        assert!(!selection.selected(Role::Analytics, "fake_enrichment"));
        assert!(selection.selected(Role::General, "fake_general"));
        assert!(!selection.selected(Role::General, "FAKE_GENERAL"));
        assert!(!selection.selected(Role::General, "fake_general_alias"));
        let final_only: ModulePolicy = serde_json::from_value(json!({
            "general": {"auction_response": ["fake_final"]}
        }))
        .unwrap();
        assert!(ModuleSelection::from_policy(&final_only).selected(Role::General, "fake_final"));
    }

    #[test]
    fn direct_demand_boundaries_refuse_malformed_recipient_orders_before_coverage() {
        let malformed = [
            vec!["fake_recipient".to_owned(), "fake_recipient".to_owned()],
            vec!["fake_recipient".to_owned(), "FAKE_RECIPIENT".to_owned()],
            vec![String::new()],
            vec!["fake_\nrecipient".to_owned()],
            (0_u16..129)
                .map(|index| format!("fake_order_{index}"))
                .collect(),
        ];
        for (role, field) in [
            ("enrichment", "modules.enrichment"),
            ("analytics", "modules.analytics"),
        ] {
            for names in &malformed {
                let authoring: ModulePolicy =
                    serde_json::from_value(json!({(role): names})).unwrap();
                let expected = ModuleResourceError::Config(ModuleConfigError {
                    field,
                    reason: "invalid",
                });
                assert_eq!(ModuleDemand::measure(&authoring).err(), Some(expected));
                let zero = empty_domain();
                let demand = ModuleDemand {
                    selection: ModuleSelection::from_policy(&authoring),
                    measured: zero,
                };
                assert_eq!(admit_demand(&zero, &[], &demand, 96, &[]), Err(expected));
            }
        }
    }

    #[test]
    fn direct_demand_boundaries_refuse_general_structure_before_compiled_membership() {
        let authoring: ModulePolicy = serde_json::from_value(json!({
            "general": {"bidder_request": ["fake_unlinked", "fake_unlinked"]}
        }))
        .unwrap();
        let expected = ModuleResourceError::Config(ModuleConfigError {
            field: "modules.general",
            reason: "invalid",
        });
        assert_eq!(ModuleDemand::measure(&authoring).err(), Some(expected));
        let zero = empty_domain();
        let demand = ModuleDemand {
            selection: ModuleSelection::from_policy(&authoring),
            measured: zero,
        };
        assert_eq!(admit_demand(&zero, &[], &demand, 96, &[]), Err(expected));
    }

    // These only check a necessary initialized-data floor. An admitted floor
    // does not prove the complete Context's physical storage or overlap bound.
    #[test]
    fn initialized_settings_floor_accepts_equality_with_the_installed_context() {
        let authoring = policy();
        let demand = ModuleDemand {
            selection: ModuleSelection::from_policy(&authoring),
            measured: DOMAIN,
        };
        assert_eq!(demand.measured.settings_data_bytes, 95);
        assert_eq!(
            admit_demand(&DOMAIN, &CONTRACTS, &demand, 95, &REGISTRATIONS),
            Ok(()),
        );
    }

    #[test]
    fn initialized_settings_floor_refuses_a_smaller_installed_context_despite_domain_permission() {
        let authoring = policy();
        let demand = ModuleDemand {
            selection: ModuleSelection::from_policy(&authoring),
            measured: DOMAIN,
        };
        assert_eq!(demand.measured.settings_data_bytes, 95);
        assert_eq!(
            admit_demand(&DOMAIN, &CONTRACTS, &demand, 94, &REGISTRATIONS),
            Err(ModuleResourceError::DemandExceeded),
        );
    }

    #[test]
    fn initialized_settings_floor_accepts_a_larger_installed_context_without_rewriting_demand() {
        let authoring = policy();
        let demand = ModuleDemand {
            selection: ModuleSelection::from_policy(&authoring),
            measured: DOMAIN,
        };
        assert_eq!(demand.measured.settings_data_bytes, 95);
        assert_eq!(
            admit_demand(&DOMAIN, &CONTRACTS, &demand, 96, &REGISTRATIONS),
            Ok(()),
        );
        assert_eq!(demand.measured.settings_data_bytes, 95);
    }
}
