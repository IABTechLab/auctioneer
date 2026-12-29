//! Explicit qualification domains and borrowed demand; no storage grant by measurement.

use crate::ModuleConfigError;
use crate::analytics::{self, AnalyticsRegistration};
use crate::enrichment::{self, EnrichmentRegistration};
use crate::general::{self, GeneralPlan, GeneralRegistration};
use crate::module_resources::{ModuleContract, ModuleResourceError};
use crate::module_settings::{self, ModulePolicy, SettingsView};
use auctioneer_config::modules::{GeneralStage, MAX_ORDERED_MODULES, Role, valid_order};
use auctioneer_runtime::checked_allocation_capacity;
use std::ptr;

const GENERAL_STAGES: [GeneralStage; 5] = [
    GeneralStage::ProcessedAuctionRequest,
    GeneralStage::BidderRequest,
    GeneralStage::RawBidderResponse,
    GeneralStage::AllProcessedBidResponses,
    GeneralStage::AuctionResponse,
];

/// Ordered-entry populations for the five existing General stages.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GeneralStageCounts {
    pub processed_auction_request: u64,
    pub bidder_request: u64,
    pub raw_bidder_response: u64,
    pub all_processed_bid_responses: u64,
    pub auction_response: u64,
}

impl GeneralStageCounts {
    fn entries(self) -> [(GeneralStage, u64); 5] {
        [
            (
                GeneralStage::ProcessedAuctionRequest,
                self.processed_auction_request,
            ),
            (GeneralStage::BidderRequest, self.bidder_request),
            (GeneralStage::RawBidderResponse, self.raw_bidder_response),
            (
                GeneralStage::AllProcessedBidResponses,
                self.all_processed_bid_responses,
            ),
            (GeneralStage::AuctionResponse, self.auction_response),
        ]
    }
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

    fn settings(&self) -> SettingsView<'policy> {
        SettingsView {
            enrichment: self.policy.enrichment_settings.as_ref(),
            analytics: self.policy.analytics_settings.as_ref(),
            general: self.policy.general_settings.as_ref(),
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
    /// Refuses invalid lists, unsupported General activation, uncovered names or
    /// checked measurement overflow. Owner-semantic settings validation is separate.
    pub fn measure(policy: &'policy ModulePolicy) -> Result<Self, ModuleResourceError> {
        Self::measure_with_catalog(
            policy,
            general::registrations(),
            module_settings::resource_contracts(),
        )
    }

    fn measure_with_catalog(
        policy: &'policy ModulePolicy,
        registrations: &'static [GeneralRegistration],
        contracts: &[ModuleContract<'_>],
    ) -> Result<Self, ModuleResourceError> {
        let selection = ModuleSelection::from_policy(policy);
        GeneralPlan::validate_activation(&policy.general, registrations)
            .map_err(ModuleResourceError::Config)?;
        selected_coverage(selection, contracts)?;
        let settings_data_bytes = measure_settings_data(selection)?;
        let settings_list_cells = measure_list_cells(selection)?;
        let active_owners = u64::try_from(
            contracts
                .iter()
                .filter(|owner| selection.selected(owner.role, owner.key))
                .count(),
        )
        .map_err(|_error| ModuleResourceError::DemandOverflow)?;
        let mut general_stage_entries = GeneralStageCounts {
            processed_auction_request: 0,
            bidder_request: 0,
            raw_bidder_response: 0,
            all_processed_bid_responses: 0,
            auction_response: 0,
        };
        for (stage, names) in policy.general.entries() {
            let count =
                u64::try_from(names.len()).map_err(|_error| ModuleResourceError::DemandOverflow)?;
            match stage {
                GeneralStage::ProcessedAuctionRequest => {
                    general_stage_entries.processed_auction_request = count;
                }
                GeneralStage::BidderRequest => general_stage_entries.bidder_request = count,
                GeneralStage::RawBidderResponse => {
                    general_stage_entries.raw_bidder_response = count;
                }
                GeneralStage::AllProcessedBidResponses => {
                    general_stage_entries.all_processed_bid_responses = count;
                }
                GeneralStage::AuctionResponse => general_stage_entries.auction_response = count,
            }
        }
        Ok(Self {
            selection,
            measured: ModuleApplicabilityDomain {
                settings_data_bytes,
                settings_list_cells,
                active_owners,
                general_stage_entries,
            },
        })
    }

    /// Borrow logical demand dimensions; these are not physical storage bounds.
    #[must_use]
    pub const fn measured(&self) -> &ModuleApplicabilityDomain {
        &self.measured
    }
}

/// Candidate retained execution owners, not caller-authored demand counts.
/// Borrowing these inputs grants no qualification, funding or invocation permission.
#[derive(Clone, Copy)]
pub struct ModuleExecutionSelection<'a> {
    pub settings: SettingsView<'a>,
    pub general: Option<&'a GeneralPlan>,
    pub enrichment: &'a [&'static EnrichmentRegistration],
    pub analytics: &'a [&'static AnalyticsRegistration],
}

impl<'a> ModuleExecutionSelection<'a> {
    /// Borrow the actual retained maps, checked General order and recipient references.
    /// Identity and applicability are checked by execution-demand measurement/admission.
    #[must_use]
    pub const fn new(
        settings: SettingsView<'a>,
        general: Option<&'a GeneralPlan>,
        enrichment: &'a [&'static EnrichmentRegistration],
        analytics: &'a [&'static AnalyticsRegistration],
    ) -> Self {
        Self {
            settings,
            general,
            enrichment,
            analytics,
        }
    }

    fn selected(&self, role: Role, name: &str) -> bool {
        match role {
            Role::Enrichment => self.enrichment.iter().any(|owner| owner.key == name),
            Role::Analytics => self.analytics.iter().any(|owner| owner.key == name),
            Role::General => self.general.is_some_and(|plan| {
                GENERAL_STAGES
                    .into_iter()
                    .any(|stage| plan.for_stage(stage).iter().any(|owner| owner.key == name))
            }),
        }
    }
}

/// Opaque logical measurements of retained execution inputs, never a resource grant.
/// No public constructor accepts scalar populations or initialized-data totals.
pub struct ExecutionDemand {
    measured: ModuleApplicabilityDomain,
}

impl ExecutionDemand {
    /// Measure retained selections without allocating, cloning or invoking owners.
    ///
    /// # Errors
    /// Refuses foreign/duplicate declarations or checked measurement overflow.
    pub fn measure(selection: &ModuleExecutionSelection<'_>) -> Result<Self, ModuleResourceError> {
        linked_references(selection.enrichment, enrichment::registrations())?;
        linked_references(selection.analytics, analytics::registrations())?;
        if let Some(plan) = selection.general {
            for stage in GENERAL_STAGES {
                linked_references(plan.for_stage(stage), general::registrations())?;
            }
        }
        let general_stage_entries = execution_stage_counts(selection.general)?;
        let general_owners = general::registrations()
            .iter()
            .filter(|owner| selection.selected(Role::General, owner.key))
            .count();
        let active_owners = sum_dimensions([
            Some(
                u64::try_from(selection.enrichment.len())
                    .map_err(|_error| ModuleResourceError::DemandOverflow)?,
            ),
            Some(
                u64::try_from(selection.analytics.len())
                    .map_err(|_error| ModuleResourceError::DemandOverflow)?,
            ),
            Some(
                u64::try_from(general_owners)
                    .map_err(|_error| ModuleResourceError::DemandOverflow)?,
            ),
        ])?;
        Ok(Self {
            measured: ModuleApplicabilityDomain {
                settings_data_bytes: measure_map_data(selection.settings, |role, name| {
                    selection.selected(role, name)
                })?,
                settings_list_cells: measure_map_list_cells(selection.settings, |role, name| {
                    selection.selected(role, name)
                })?,
                active_owners,
                general_stage_entries,
            },
        })
    }

    /// Borrow measured dimensions, not physical storage or execution permission.
    #[must_use]
    pub const fn measured(&self) -> &ModuleApplicabilityDomain {
        &self.measured
    }
}

fn linked_references<T>(selected: &[&T], linked: &[T]) -> Result<(), ModuleResourceError> {
    for (index, owner) in selected.iter().copied().enumerate() {
        if !linked.iter().any(|candidate| ptr::eq(owner, candidate))
            || selected
                .iter()
                .take(index)
                .any(|earlier| ptr::eq(*earlier, owner))
        {
            return Err(ModuleResourceError::ContractBinding);
        }
    }
    Ok(())
}

fn execution_stage_counts(
    plan: Option<&GeneralPlan>,
) -> Result<GeneralStageCounts, ModuleResourceError> {
    let count = |stage| {
        u64::try_from(plan.map_or(0, |checked| checked.for_stage(stage).len()))
            .map_err(|_error| ModuleResourceError::DemandOverflow)
    };
    Ok(GeneralStageCounts {
        processed_auction_request: count(GeneralStage::ProcessedAuctionRequest)?,
        bidder_request: count(GeneralStage::BidderRequest)?,
        raw_bidder_response: count(GeneralStage::RawBidderResponse)?,
        all_processed_bid_responses: count(GeneralStage::AllProcessedBidResponses)?,
        auction_response: count(GeneralStage::AuctionResponse)?,
    })
}

pub(crate) fn bind_domain(
    expected: &ModuleApplicabilityDomain,
    supplied: &ModuleApplicabilityDomain,
    contracts: &[ModuleContract<'_>],
    registrations: &[GeneralRegistration],
) -> Result<(), ModuleResourceError> {
    if expected != supplied {
        return Err(ModuleResourceError::DomainMismatch);
    }
    let owner_count =
        u64::try_from(contracts.len()).map_err(|_error| ModuleResourceError::InvalidDomain)?;
    if expected.active_owners > owner_count {
        return Err(ModuleResourceError::InvalidDomain);
    }
    checked_allocation_capacity(expected.settings_data_bytes)
        .map_err(|_error| ModuleResourceError::InvalidDomain)?;
    backing_capacity(expected.settings_list_cells, size_of::<String>())?;
    let structural_cap =
        u64::try_from(MAX_ORDERED_MODULES).map_err(|_error| ModuleResourceError::InvalidDomain)?;
    for (stage, count) in expected.general_stage_entries.entries() {
        let supporting_owners = registrations
            .iter()
            .filter(|owner| {
                contracts.iter().any(|contract| {
                    contract.role == Role::General
                        && contract.key == owner.key
                        && contract.resource_contract == owner.resource_contract
                }) && owner.stages.iter().any(|entry| entry.stage == stage)
            })
            .count();
        let support_count = u64::try_from(supporting_owners)
            .map_err(|_error| ModuleResourceError::InvalidDomain)?;
        if count > support_count || count > structural_cap {
            return Err(ModuleResourceError::InvalidDomain);
        }
        backing_capacity(count, size_of::<&GeneralRegistration>())?;
    }
    Ok(())
}

fn backing_capacity(count: u64, width: usize) -> Result<(), ModuleResourceError> {
    let byte_width = u64::try_from(width).map_err(|_error| ModuleResourceError::InvalidDomain)?;
    let bytes = count
        .checked_mul(byte_width)
        .ok_or(ModuleResourceError::InvalidDomain)?;
    checked_allocation_capacity(bytes).map_err(|_error| ModuleResourceError::InvalidDomain)?;
    Ok(())
}

fn sum_dimensions(values: [Option<u64>; 3]) -> Result<u64, ModuleResourceError> {
    values
        .into_iter()
        .try_fold(0_u64, |sum, value| sum.checked_add(value?))
        .ok_or(ModuleResourceError::DemandOverflow)
}

fn measure_settings_data(selection: ModuleSelection<'_>) -> Result<u64, ModuleResourceError> {
    measure_map_data(selection.settings(), |role, name| {
        selection.selected(role, name)
    })
}

fn measure_map_data<F>(view: SettingsView<'_>, selected: F) -> Result<u64, ModuleResourceError>
where
    F: Fn(Role, &str) -> bool,
{
    sum_dimensions([
        view.enrichment.map_or(Some(0), |settings| {
            settings.projected_data_bytes(|name| selected(Role::Enrichment, name))
        }),
        view.analytics.map_or(Some(0), |settings| {
            settings.projected_data_bytes(|name| selected(Role::Analytics, name))
        }),
        view.general.map_or(Some(0), |settings| {
            settings.projected_data_bytes(|name| selected(Role::General, name))
        }),
    ])
}

fn measure_list_cells(selection: ModuleSelection<'_>) -> Result<u64, ModuleResourceError> {
    measure_map_list_cells(selection.settings(), |role, name| {
        selection.selected(role, name)
    })
}

fn measure_map_list_cells<F>(
    view: SettingsView<'_>,
    selected: F,
) -> Result<u64, ModuleResourceError>
where
    F: Fn(Role, &str) -> bool,
{
    sum_dimensions([
        view.enrichment.map_or(Some(0), |settings| {
            settings.projected_list_cells(|name| selected(Role::Enrichment, name))
        }),
        view.analytics.map_or(Some(0), |settings| {
            settings.projected_list_cells(|name| selected(Role::Analytics, name))
        }),
        view.general.map_or(Some(0), |settings| {
            settings.projected_list_cells(|name| selected(Role::General, name))
        }),
    ])
}

fn selected_coverage(
    selection: ModuleSelection<'_>,
    contracts: &[ModuleContract<'_>],
) -> Result<(), ModuleResourceError> {
    for (field, names) in [
        ("modules.enrichment", selection.policy.enrichment.as_slice()),
        ("modules.analytics", selection.policy.analytics.as_slice()),
    ] {
        if !valid_order(names) {
            return Err(ModuleResourceError::Config(ModuleConfigError {
                field,
                reason: "invalid",
            }));
        }
    }
    for (role, names) in [
        (Role::Enrichment, selection.policy.enrichment.as_slice()),
        (Role::Analytics, selection.policy.analytics.as_slice()),
    ] {
        if names.iter().any(|name| {
            !contracts
                .iter()
                .any(|owner| owner.role == role && owner.key == name)
        }) {
            return Err(ModuleResourceError::ContractCoverage);
        }
    }
    for (_, names) in selection.policy.general.entries() {
        if names.iter().any(|name| {
            !contracts
                .iter()
                .any(|owner| owner.role == Role::General && owner.key == name)
        }) {
            return Err(ModuleResourceError::ContractCoverage);
        }
    }
    Ok(())
}

pub(crate) fn admit_demand(
    domain: &ModuleApplicabilityDomain,
    contracts: &[ModuleContract<'_>],
    demand: &ModuleDemand<'_>,
    catalog_context_bytes: u64,
    registrations: &'static [GeneralRegistration],
) -> Result<(), ModuleResourceError> {
    bind_domain(domain, domain, contracts, registrations)?;
    GeneralPlan::validate_activation(&demand.selection.policy.general, registrations)
        .map_err(ModuleResourceError::Config)?;
    selected_coverage(demand.selection, contracts)?;
    admit_dimensions(domain, demand.measured(), catalog_context_bytes)
}

pub(crate) fn admit_execution(
    domain: &ModuleApplicabilityDomain,
    contracts: &[ModuleContract<'_>],
    selection: &ModuleExecutionSelection<'_>,
    catalog_context_bytes: u64,
) -> Result<(), ModuleResourceError> {
    bind_domain(domain, domain, contracts, general::registrations())?;
    let demand = ExecutionDemand::measure(selection)?;
    execution_coverage(selection, contracts)?;
    admit_dimensions(domain, demand.measured(), catalog_context_bytes)
}

fn execution_coverage(
    selection: &ModuleExecutionSelection<'_>,
    contracts: &[ModuleContract<'_>],
) -> Result<(), ModuleResourceError> {
    let covered = |role, key, resource_contract| {
        contracts.iter().any(|owner| {
            owner.role == role && owner.key == key && owner.resource_contract == resource_contract
        })
    };
    if selection
        .enrichment
        .iter()
        .any(|owner| !covered(Role::Enrichment, owner.key, owner.resource_contract))
        || selection
            .analytics
            .iter()
            .any(|owner| !covered(Role::Analytics, owner.key, owner.resource_contract))
        || general::registrations().iter().any(|owner| {
            selection.selected(Role::General, owner.key)
                && !covered(Role::General, owner.key, owner.resource_contract)
        })
    {
        return Err(ModuleResourceError::ContractCoverage);
    }
    Ok(())
}

fn admit_dimensions(
    domain: &ModuleApplicabilityDomain,
    measured: &ModuleApplicabilityDomain,
    catalog_context_bytes: u64,
) -> Result<(), ModuleResourceError> {
    if measured.settings_data_bytes > domain.settings_data_bytes
        || measured.settings_list_cells > domain.settings_list_cells
        || measured.active_owners > domain.active_owners
        || measured
            .general_stage_entries
            .entries()
            .into_iter()
            .zip(domain.general_stage_entries.entries())
            .any(|((_, actual), (_, qualified))| actual > qualified)
    {
        return Err(ModuleResourceError::DemandExceeded);
    }
    // A necessary initialized-data floor, not the complete physical Context bound.
    if measured.settings_data_bytes > catalog_context_bytes {
        return Err(ModuleResourceError::DemandExceeded);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        ExecutionDemand, GeneralStageCounts, ModuleApplicabilityDomain, ModuleDemand,
        ModuleExecutionSelection, ModuleSelection, admit_demand, admit_dimensions,
        backing_capacity, bind_domain, sum_dimensions,
    };
    use crate::analytics::{self, AnalyticsProvider, AnalyticsRegistration};
    use crate::enrichment::{self, EnrichmentProvider, EnrichmentRegistration};
    use crate::general::{
        self, GeneralModule, GeneralPlan, GeneralRegistration, GeneralStageRegistration,
    };
    use crate::module_resources::{ModuleContract, ModuleResourceError};
    use crate::module_settings::{
        ModulePolicy, SettingsView, analytics::SettingsMap as AnalyticsSettingsMap,
        enrichment::SettingsMap as EnrichmentSettingsMap, general::SettingsMap,
    };
    use crate::{ConfiguredEndpoint, ModuleConfigError, ModuleError};
    use auctioneer_config::modules::{
        Access, DataAccess, GeneralStage, GeneralStages, RecipientRequirements, Role,
    };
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

    static MEASUREMENT_CONTRACTS: [ModuleContract<'static>; 5] = [
        ModuleContract {
            role: Role::General,
            key: "fake_general_a",
            resource_contract: "fake_policy",
        },
        ModuleContract {
            role: Role::General,
            key: "fake_general_b",
            resource_contract: "fake_policy",
        },
        ModuleContract {
            role: Role::General,
            key: "fake_general_c",
            resource_contract: "fake_policy",
        },
        ModuleContract {
            role: Role::General,
            key: "fake_general_d",
            resource_contract: "fake_policy",
        },
        ModuleContract {
            role: Role::General,
            key: "fake_general_e",
            resource_contract: "fake_policy",
        },
    ];

    static MEASUREMENT_REGISTRATIONS: [GeneralRegistration; 5] = [
        GeneralRegistration {
            key: "fake_general_a",
            resource_contract: "fake_policy",
            stages: &STAGES,
            factory: forbid_construction,
        },
        GeneralRegistration {
            key: "fake_general_b",
            resource_contract: "fake_policy",
            stages: &STAGES,
            factory: forbid_construction,
        },
        GeneralRegistration {
            key: "fake_general_c",
            resource_contract: "fake_policy",
            stages: &STAGES,
            factory: forbid_construction,
        },
        GeneralRegistration {
            key: "fake_general_d",
            resource_contract: "fake_policy",
            stages: &STAGES,
            factory: forbid_construction,
        },
        GeneralRegistration {
            key: "fake_general_e",
            resource_contract: "fake_policy",
            stages: &STAGES,
            factory: forbid_construction,
        },
    ];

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

    fn empty_execution(general: Option<&GeneralPlan>) -> ModuleExecutionSelection<'_> {
        ModuleExecutionSelection::new(SettingsView::default(), general, &[], &[])
    }

    fn forbid_endpoint<S>(_settings: Option<&S>) -> Result<ConfiguredEndpoint<'_>, ModuleError> {
        forbid_endpoint_call()
    }

    fn forbid_endpoint_call() -> ! {
        panic!("execution measurement must not resolve endpoints");
    }

    fn forbid_enrichment(
        _settings: Option<&EnrichmentSettingsMap>,
    ) -> Box<dyn EnrichmentProvider + '_> {
        panic!("execution measurement must not construct enrichment");
    }

    fn forbid_analytics(
        _settings: Option<&AnalyticsSettingsMap>,
    ) -> Box<dyn AnalyticsProvider + '_> {
        panic!("execution measurement must not construct analytics");
    }

    const fn foreign_access() -> DataAccess {
        DataAccess {
            ufpd: Access::Omit,
            precise_geo: Access::Omit,
            transaction_ids: Access::Omit,
        }
    }

    const FOREIGN_RECIPIENT: RecipientRequirements<'static> = RecipientRequirements {
        vendor_id: 8,
        purposes: &[1],
        legitimate_interests: &[],
        special_features: &[1],
    };

    static FOREIGN_ENRICHMENT: EnrichmentRegistration = EnrichmentRegistration {
        key: "fake_foreign_enrichment",
        resource_contract: "fake_foreign_contract",
        data_access: foreign_access(),
        recipient: FOREIGN_RECIPIENT,
        endpoint: forbid_endpoint,
        factory: forbid_enrichment,
    };

    static FOREIGN_ANALYTICS: AnalyticsRegistration = AnalyticsRegistration {
        key: "fake_foreign_analytics",
        resource_contract: "fake_foreign_contract",
        data_access: foreign_access(),
        recipient: FOREIGN_RECIPIENT,
        endpoint: forbid_endpoint,
        factory: forbid_analytics,
    };

    #[test]
    fn empty_execution_measurement_has_zero_dimensions_without_a_general_plan() {
        let demand = ExecutionDemand::measure(&empty_execution(None))
            .expect("an empty retained selection must be measurable");
        assert_eq!(demand.measured(), &empty_domain());
    }

    #[test]
    fn a_checked_empty_general_plan_does_not_invent_an_execution_owner() {
        let plan = GeneralPlan::try_new(&GeneralStages::default(), general::registrations())
            .expect("an empty General order is checked without a registry substitute");
        for (stage, _) in empty_domain().general_stage_entries.entries() {
            assert!(plan.for_stage(stage).is_empty());
        }
        let demand = ExecutionDemand::measure(&empty_execution(Some(&plan)))
            .expect("a retained empty General plan must remain zero demand");
        assert_eq!(demand.measured(), &empty_domain());
    }

    #[test]
    fn execution_selection_borrows_the_actual_maps_and_checked_order() {
        let enrichment_settings = EnrichmentSettingsMap::default();
        let analytics_settings = AnalyticsSettingsMap::default();
        let general_settings = SettingsMap::default();
        let plan =
            GeneralPlan::try_new(&GeneralStages::default(), general::registrations()).unwrap();
        let selection = ModuleExecutionSelection::new(
            SettingsView {
                enrichment: Some(&enrichment_settings),
                analytics: Some(&analytics_settings),
                general: Some(&general_settings),
            },
            Some(&plan),
            &[],
            &[],
        );
        assert!(ptr::eq(
            ptr::from_ref(selection.settings.enrichment.unwrap()),
            ptr::from_ref(&enrichment_settings)
        ));
        assert!(ptr::eq(
            ptr::from_ref(selection.settings.analytics.unwrap()),
            ptr::from_ref(&analytics_settings)
        ));
        assert!(ptr::eq(
            ptr::from_ref(selection.settings.general.unwrap()),
            ptr::from_ref(&general_settings)
        ));
        assert!(ptr::eq(
            ptr::from_ref(selection.general.unwrap()),
            ptr::from_ref(&plan)
        ));
        let demand = ExecutionDemand::measure(&selection)
            .expect("supplied empty retained maps must not create selected owners");
        assert_eq!(demand.measured(), &empty_domain());
    }

    #[test]
    fn execution_measurement_refuses_a_general_plan_checked_against_foreign_declarations() {
        assert!(general::registrations().is_empty());
        let authoring = policy();
        let plan = GeneralPlan::try_new(&authoring.general, &REGISTRATIONS).unwrap();
        assert!(ptr::eq(
            ptr::from_ref(plan.for_stage(GeneralStage::BidderRequest)[0]),
            ptr::from_ref(&REGISTRATIONS[0])
        ));
        assert_eq!(
            ExecutionDemand::measure(&empty_execution(Some(&plan))).err(),
            Some(ModuleResourceError::ContractBinding)
        );
    }

    #[test]
    fn execution_measurement_refuses_foreign_recipient_references_in_each_role() {
        assert!(enrichment::registrations().is_empty());
        assert!(analytics::registrations().is_empty());
        let enrichment_owners = [&FOREIGN_ENRICHMENT];
        let analytics_owners = [&FOREIGN_ANALYTICS];
        for (enrichment_refs, analytics_refs) in [
            (enrichment_owners.as_slice(), &[][..]),
            (&[][..], analytics_owners.as_slice()),
            (enrichment_owners.as_slice(), analytics_owners.as_slice()),
        ] {
            let selection = ModuleExecutionSelection::new(
                SettingsView::default(),
                None,
                enrichment_refs,
                analytics_refs,
            );
            assert_eq!(
                ExecutionDemand::measure(&selection).err(),
                Some(ModuleResourceError::ContractBinding)
            );
        }
    }

    #[test]
    fn execution_measurement_refuses_duplicate_recipient_references_without_callbacks() {
        let enrichment_owners = [&FOREIGN_ENRICHMENT, &FOREIGN_ENRICHMENT];
        let analytics_owners = [&FOREIGN_ANALYTICS, &FOREIGN_ANALYTICS];
        assert!(ptr::eq(enrichment_owners[0], enrichment_owners[1]));
        assert!(ptr::eq(analytics_owners[0], analytics_owners[1]));
        for (enrichment_refs, analytics_refs) in [
            (enrichment_owners.as_slice(), &[][..]),
            (&[][..], analytics_owners.as_slice()),
        ] {
            let selection = ModuleExecutionSelection::new(
                SettingsView::default(),
                None,
                enrichment_refs,
                analytics_refs,
            );
            assert_eq!(
                ExecutionDemand::measure(&selection).err(),
                Some(ModuleResourceError::ContractBinding)
            );
        }
    }

    #[test]
    fn shared_demand_dimensions_preserve_each_limit_and_the_complete_context_floor() {
        assert_eq!(admit_dimensions(&DOMAIN, &DOMAIN, 95), Ok(()));
        assert_eq!(
            admit_dimensions(&DOMAIN, &DOMAIN, 94),
            Err(ModuleResourceError::DemandExceeded)
        );
        for field in 0_u8..8 {
            let mut measured = DOMAIN;
            let value = dimension(&mut measured, field);
            *value = value.checked_add(1).unwrap();
            assert_eq!(
                admit_dimensions(&DOMAIN, &measured, 96),
                Err(ModuleResourceError::DemandExceeded),
                "independently excessive measured dimension {field}",
            );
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
    fn dimension_sums_refuse_missing_values_and_overflow_with_adjacent_accepted_totals() {
        assert_eq!(sum_dimensions([Some(1), Some(2), Some(3)]), Ok(6));
        assert_eq!(
            sum_dimensions([Some(u64::MAX - 1), Some(1), Some(0)]),
            Ok(u64::MAX),
        );
        for values in [
            [None, Some(2), Some(3)],
            [Some(1), None, Some(3)],
            [Some(1), Some(2), None],
            [Some(u64::MAX), Some(1), Some(0)],
            [Some(u64::MAX - 1), Some(1), Some(1)],
        ] {
            assert_eq!(
                sum_dimensions(values),
                Err(ModuleResourceError::DemandOverflow)
            );
        }
    }

    #[test]
    fn backing_capacity_refuses_isize_overflow_even_when_the_u64_product_fits() {
        let maximum_bytes = u64::try_from(isize::MAX).unwrap();
        let accepted_count = maximum_bytes.checked_div(2).unwrap();
        assert_eq!(accepted_count.checked_mul(2), Some(maximum_bytes - 1));
        assert_eq!(backing_capacity(accepted_count, 2), Ok(()));
        let excessive_count = accepted_count + 1;
        assert_eq!(excessive_count.checked_mul(2), Some(maximum_bytes + 1));
        assert_eq!(
            backing_capacity(excessive_count, 2),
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
        let empty_demand = ModuleDemand {
            selection: ModuleSelection::from_policy(&empty),
            measured: zero,
        };
        assert_eq!(admit_demand(&zero, &[], &empty_demand, 96, &[]), Ok(()));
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
        assert!(ptr::eq(demand.selection.policy, &raw const authoring));
        assert_eq!(demand.measured, empty_domain());
    }

    #[test]
    fn measurement_preserves_five_independent_nonzero_stage_counts() {
        let authoring: ModulePolicy = serde_json::from_value(json!({
            "general": {
                "processed_auction_request": ["fake_general_a"],
                "bidder_request": ["fake_general_a", "fake_general_b"],
                "raw_bidder_response": ["fake_general_a", "fake_general_b", "fake_general_c"],
                "all_processed_bid_responses": [
                    "fake_general_a", "fake_general_b", "fake_general_c", "fake_general_d"
                ],
                "auction_response": [
                    "fake_general_a", "fake_general_b", "fake_general_c", "fake_general_d", "fake_general_e"
                ]
            }
        }))
        .unwrap();
        let demand = ModuleDemand::measure_with_catalog(
            &authoring,
            &MEASUREMENT_REGISTRATIONS,
            &MEASUREMENT_CONTRACTS,
        )
        .expect("linked stage populations must be measurable without construction");
        assert_eq!(
            demand.measured(),
            &ModuleApplicabilityDomain {
                settings_data_bytes: 0,
                settings_list_cells: 0,
                active_owners: 5,
                general_stage_entries: GeneralStageCounts {
                    processed_auction_request: 1,
                    bidder_request: 2,
                    raw_bidder_response: 3,
                    all_processed_bid_responses: 4,
                    auction_response: 5,
                },
            },
        );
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
    fn selected_analytics_owner_requires_coverage_even_when_all_counts_fit() {
        static LINKED: [ModuleContract<'static>; 2] = [
            ModuleContract {
                role: Role::Analytics,
                key: "fake_analytics_a",
                resource_contract: "fake_report",
            },
            ModuleContract {
                role: Role::Analytics,
                key: "fake_analytics_b",
                resource_contract: "fake_report",
            },
        ];
        let mut bounded = empty_domain();
        bounded.active_owners = 1;
        for (name, expected) in [
            ("fake_analytics_a", Ok(())),
            (
                "fake_analytics_b",
                Err(ModuleResourceError::ContractCoverage),
            ),
        ] {
            let authoring: ModulePolicy =
                serde_json::from_value(json!({"analytics": [name]})).unwrap();
            let demand = ModuleDemand::measure_with_catalog(&authoring, &[], &LINKED)
                .expect("both analytics owners are linked before qualified coverage is checked");
            assert_eq!(demand.measured(), &bounded);
            assert_eq!(
                admit_demand(&bounded, &LINKED[..1], &demand, 96, &[]),
                expected
            );
        }
    }

    #[test]
    fn selected_general_owner_requires_coverage_even_when_all_counts_fit() {
        let mut bounded = empty_domain();
        bounded.active_owners = 1;
        bounded.general_stage_entries.bidder_request = 1;
        for (name, expected) in [
            ("fake_general_a", Ok(())),
            ("fake_general_b", Err(ModuleResourceError::ContractCoverage)),
        ] {
            let authoring: ModulePolicy = serde_json::from_value(json!({
                "general": {"bidder_request": [name]}
            }))
            .unwrap();
            let demand = ModuleDemand::measure_with_catalog(
                &authoring,
                &MEASUREMENT_REGISTRATIONS[..2],
                &MEASUREMENT_CONTRACTS[..2],
            )
            .expect("both General owners support the selected stage before coverage is checked");
            assert_eq!(demand.measured(), &bounded);
            assert_eq!(
                admit_demand(
                    &bounded,
                    &MEASUREMENT_CONTRACTS[..1],
                    &demand,
                    96,
                    &MEASUREMENT_REGISTRATIONS[..2],
                ),
                expected,
            );
        }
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
