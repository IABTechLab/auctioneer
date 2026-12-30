//! Discovery bindings for host-supplied resource facts, never qualification by declaration.

use auctioneer_config::modules::Role;
use auctioneer_runtime::{
    CatalogResourceCosts, RequestConstructionCosts, ResolvedIsolateLimits, TargetPlatformConstants,
    checked_allocation_capacity,
};
use std::{num::NonZeroU64, time::Duration};

use crate::catalog::{
    CatalogBuildIdentity, CatalogCostError, CatalogRequirements, QualifiedCatalogContribution,
    aggregate_catalog_costs,
};
use crate::{ModuleConfigError, general, module_applicability, module_settings};

pub use crate::module_applicability::{
    ExecutionDemand, GeneralStageCounts, ModuleApplicabilityDomain, ModuleDemand,
    ModuleExecutionSelection, ModuleSelection,
};

/// One linked implementation's immutable resource owner. Source/build evidence
/// and the complete qualified Context contribution must be admitted separately.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ModuleContract<'a> {
    pub role: Role,
    pub key: &'a str,
    pub resource_contract: &'a str,
}

/// Exact applicability of a supplied qualification, not configurable defaults.
/// The accepted host owns source/target evidence for the synchronous bound and
/// stack; these fields neither preempt code nor establish physical adequacy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ModuleResourceEnvelope {
    pub limits: ResolvedIsolateLimits,
    pub target: TargetPlatformConstants,
    pub outbound_meta_bytes: u32,
    pub construction_costs: RequestConstructionCosts,
    pub product_default_bytes: u64,
    pub maximum_sync_duration: Duration,
    pub maximum_stack_bytes: u64,
}

/// Expectations supplied independently by the accepted host/build owner.
/// Contract names are checked against linked discovery, never record-supplied
/// expectations. Source/evidence authentication happens before this boundary.
pub struct ModuleResourceRequirements<'a> {
    pub catalog: CatalogRequirements<'a>,
    pub contracts: &'a [ModuleContract<'a>],
    pub envelope: ModuleResourceEnvelope,
    pub domain: ModuleApplicabilityDomain,
    /// Separately qualified analytics lifetime peak, never per-auction Context.
    /// None supplies no post-egress activation capacity.
    pub post_egress_peak_bytes: Option<NonZeroU64>,
}

/// The complete existing catalog contribution set. Its single Context owner
/// includes legacy context storage and disjoint module ownership/overlap;
/// there is no second Context contribution or additive module-only record.
pub struct ModuleResourceRecord<'a> {
    pub catalog: &'a [QualifiedCatalogContribution<'a>],
    pub contracts: &'a [ModuleContract<'a>],
    pub envelope: ModuleResourceEnvelope,
    pub domain: ModuleApplicabilityDomain,
    /// Must match the independent expected post-egress fact exactly.
    pub post_egress_peak_bytes: Option<NonZeroU64>,
}

/// Fixed matching failures without evidence contents or operator values.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ModuleResourceError {
    MissingRecord,
    InvalidEnvelope,
    EnvelopeMismatch,
    ContractCoverage,
    ContractBinding,
    DomainMismatch,
    InvalidDomain,
    DemandOverflow,
    DemandExceeded,
    PostEgressMismatch,
    InvalidPostEgressBound,
    MissingPostEgressBound,
    Config(ModuleConfigError),
    Catalog(CatalogCostError),
}

/// Owned accepted-fact binding, not an evidence authenticator, reservation or
/// activation grant. The host funds this setup owner before construction.
/// Request admission must still join it to the actual profile, plan, demand,
/// receipt consumers and host capabilities before copying or invocation.
#[derive(Debug)]
pub struct QualifiedModuleResources {
    target_abi: Box<str>,
    features_sha256: [u8; 32],
    toolchain_sha256: [u8; 32],
    lock_sha256: [u8; 32],
    envelope: ModuleResourceEnvelope,
    domain: ModuleApplicabilityDomain,
    post_egress_peak_bytes: Option<NonZeroU64>,
    catalog_costs: CatalogResourceCosts,
    contracts: Vec<ModuleContract<'static>>,
}

impl QualifiedModuleResources {
    /// Match independently supplied source/build expectations, complete costs
    /// and envelope to the real compiled role/key/resource-contract join.
    ///
    /// # Errors
    /// Refuses absent, stale, mismatched, duplicate or incomplete records.
    pub fn try_new(
        expected: &ModuleResourceRequirements<'_>,
        record: Option<&ModuleResourceRecord<'_>>,
    ) -> Result<Self, ModuleResourceError> {
        bind(expected, record, module_settings::resource_contracts())
    }

    /// The matched build identity, not an assertion about the executing binary.
    /// The accepted host must supply actual artifact-bound expectations.
    #[must_use]
    pub fn build(&self) -> CatalogBuildIdentity<'_> {
        CatalogBuildIdentity {
            target_abi: &self.target_abi,
            features_sha256: self.features_sha256,
            toolchain_sha256: self.toolchain_sha256,
            lock_sha256: self.lock_sha256,
        }
    }

    /// Full already-composed totals; consumers must not append a module delta.
    #[must_use]
    pub const fn catalog_costs(&self) -> CatalogResourceCosts {
        self.catalog_costs
    }

    #[must_use]
    pub const fn envelope(&self) -> &ModuleResourceEnvelope {
        &self.envelope
    }

    /// Host-qualified input domain, not another allowance or a physical bound.
    #[must_use]
    pub const fn domain(&self) -> &ModuleApplicabilityDomain {
        &self.domain
    }

    /// Explicit analytics lifetime peak for a separately owned Aux reservation.
    /// None must refuse analytics activation, never borrow auction capacity.
    /// This getter neither reserves capacity nor authorizes delivery.
    #[must_use]
    pub const fn analytics_peak_bytes(&self) -> Option<u64> {
        match self.post_egress_peak_bytes {
            Some(bytes) => Some(bytes.get()),
            None => None,
        }
    }

    /// Admit a borrowed measured policy without copying settings or constructing providers.
    /// The complete Context qualification remains the storage upper-bound premise.
    ///
    /// # Errors
    /// Refuses unsupported selections, stale domains or exceeded applicability.
    pub fn admit_demand(&self, demand: &ModuleDemand<'_>) -> Result<(), ModuleResourceError> {
        module_applicability::admit_demand(
            &self.domain,
            &self.contracts,
            demand,
            self.catalog_costs.context_per_auction_bytes,
            general::registrations(),
        )
    }

    /// Recheck actual retained execution owners against the installed domain.
    /// This borrows settings and declarations without constructing providers.
    /// A successful applicability check supplies no qualification or funding.
    ///
    /// # Errors
    /// Refuses foreign/duplicate selections, uncovered owners, exceeded demand
    /// or selected analytics without an explicit post-egress bound.
    pub fn admit_execution(
        &self,
        selection: &ModuleExecutionSelection<'_>,
    ) -> Result<(), ModuleResourceError> {
        module_applicability::admit_execution(
            &self.domain,
            &self.contracts,
            selection,
            self.catalog_costs.context_per_auction_bytes,
        )?;
        if !selection.analytics.is_empty() && self.analytics_peak_bytes().is_none() {
            return Err(ModuleResourceError::MissingPostEgressBound);
        }
        Ok(())
    }

    /// Check only coverage, not execution permission or request admission.
    #[must_use]
    pub fn covers(&self, role: Role, key: &str, resource_contract: &str) -> bool {
        self.contracts.iter().any(|entry| {
            entry.role == role && entry.key == key && entry.resource_contract == resource_contract
        })
    }
}

fn bind(
    expected: &ModuleResourceRequirements<'_>,
    record: Option<&ModuleResourceRecord<'_>>,
    linked: &'static [ModuleContract<'static>],
) -> Result<QualifiedModuleResources, ModuleResourceError> {
    let supplied = record.ok_or(ModuleResourceError::MissingRecord)?;
    if expected.envelope.maximum_sync_duration.is_zero()
        || expected.envelope.maximum_stack_bytes == 0
    {
        return Err(ModuleResourceError::InvalidEnvelope);
    }
    if supplied.envelope != expected.envelope {
        return Err(ModuleResourceError::EnvelopeMismatch);
    }
    if supplied.contracts != expected.contracts {
        return Err(ModuleResourceError::ContractCoverage);
    }
    let mut previous = None;
    for owner in expected.contracts {
        let identity = (owner.role, owner.key);
        if previous.is_some_and(|prior| prior >= identity) || !linked.contains(owner) {
            return Err(ModuleResourceError::ContractBinding);
        }
        previous = Some(identity);
    }
    module_applicability::bind_domain(
        &expected.domain,
        &supplied.domain,
        expected.contracts,
        general::registrations(),
    )?;
    let post_egress_peak_bytes = bind_post_egress(
        expected.post_egress_peak_bytes,
        supplied.post_egress_peak_bytes,
    )?;
    let catalog_costs = aggregate_catalog_costs(&expected.catalog, supplied.catalog)
        .map_err(ModuleResourceError::Catalog)?;
    Ok(QualifiedModuleResources {
        target_abi: expected.catalog.build.target_abi.into(),
        features_sha256: expected.catalog.build.features_sha256,
        toolchain_sha256: expected.catalog.build.toolchain_sha256,
        lock_sha256: expected.catalog.build.lock_sha256,
        envelope: expected.envelope,
        domain: expected.domain,
        post_egress_peak_bytes,
        catalog_costs,
        contracts: linked
            .iter()
            .filter(|entry| expected.contracts.contains(entry))
            .copied()
            .collect(),
    })
}

fn bind_post_egress(
    expected: Option<NonZeroU64>,
    supplied: Option<NonZeroU64>,
) -> Result<Option<NonZeroU64>, ModuleResourceError> {
    if expected != supplied {
        return Err(ModuleResourceError::PostEgressMismatch);
    }
    if let Some(bytes) = expected {
        checked_allocation_capacity(bytes.get())
            .map_err(|_error| ModuleResourceError::InvalidPostEgressBound)?;
    }
    Ok(expected)
}

#[cfg(test)]
mod tests {
    use super::{
        GeneralStageCounts, ModuleApplicabilityDomain, ModuleContract, ModuleDemand,
        ModuleExecutionSelection, ModuleResourceEnvelope, ModuleResourceError,
        ModuleResourceRecord, ModuleResourceRequirements, QualifiedModuleResources, bind,
    };
    use crate::catalog::{
        CatalogBuildIdentity, CatalogCostError, CatalogOwner, CatalogRequirement,
        CatalogRequirements, CatalogStorage, QualifiedCatalogContribution,
    };
    use crate::general::{self, GeneralPlan};
    use crate::module_settings::{self, SettingsView};
    use auctioneer_config::modules::{GeneralStages, Role};
    use auctioneer_runtime::{
        CatalogResourceCosts, RequestConstructionCosts, ResolvedIsolateLimits,
        TargetPlatformConstants,
    };
    use std::{array, num::NonZeroU64, time::Duration};

    const LINKED: [ModuleContract<'static>; 3] = [
        ModuleContract {
            role: Role::Enrichment,
            key: "fake_enrichment",
            resource_contract: "fake_fetch",
        },
        ModuleContract {
            role: Role::Analytics,
            key: "fake_analytics",
            resource_contract: "fake_report",
        },
        ModuleContract {
            role: Role::General,
            key: "fake_general",
            resource_contract: "fake_policy",
        },
    ];
    const CONTRACTS: [ModuleContract<'static>; 2] = [LINKED[0], LINKED[2]];
    const OWNERS: [CatalogOwner; 4] = [
        CatalogOwner::Metadata,
        CatalogOwner::Validators,
        CatalogOwner::Registry,
        CatalogOwner::Context,
    ];
    const STORAGE: [[CatalogStorage; 1]; 4] = [
        [CatalogStorage {
            identity: [1; 32],
            costs: CatalogResourceCosts {
                resident_bytes: 2,
                initialization_bytes: 3,
                schema_validation_per_auction_bytes: 0,
                context_per_auction_bytes: 0,
            },
        }],
        [CatalogStorage {
            identity: [2; 32],
            costs: CatalogResourceCosts {
                resident_bytes: 5,
                initialization_bytes: 7,
                schema_validation_per_auction_bytes: 11,
                context_per_auction_bytes: 0,
            },
        }],
        [CatalogStorage {
            identity: [3; 32],
            costs: CatalogResourceCosts {
                resident_bytes: 0,
                initialization_bytes: 0,
                schema_validation_per_auction_bytes: 0,
                context_per_auction_bytes: 13,
            },
        }],
        [CatalogStorage {
            identity: [4; 32],
            costs: CatalogResourceCosts {
                resident_bytes: 17,
                initialization_bytes: 19,
                schema_validation_per_auction_bytes: 0,
                context_per_auction_bytes: 23,
            },
        }],
    ];

    // Fictional identity-matching inputs, never an installed or executable profile.
    fn envelope() -> ModuleResourceEnvelope {
        ModuleResourceEnvelope {
            limits: ResolvedIsolateLimits {
                isolate_total_bytes: 101,
                baseline_bytes: 2,
                inbound_request_bytes: 3,
                inbound_parse_factor: 4,
                max_outbound_request_bytes: 5,
                max_outbound_raw_bytes: 6,
                max_transport_bytes: 7,
                max_decoded_bytes: 8,
                response_parse_factor: 9,
                response_node_peak_bytes: 10,
                final_response_bytes: 11,
                egress_permits: 12,
                response_write_deadline_ms: 13,
                guest_decoder_bound_bytes: 14,
                aux_route_permits: 15,
                aux_route_peak_bytes: 16,
                max_brotli_wbits: 17,
                max_brotli_layers: 18,
                gvl_cache_entries: 19,
                gvl_parsed_bytes: 20,
                max_bidders_per_auction: 21,
                max_outbound_requests: 22,
                max_concurrent_auctions: 23,
                max_active_body_streams: 24,
                max_runtime_config_bytes: 25,
                max_runtime_config_blob_bytes: 26,
                max_parsed_nodes: 27,
                max_copied_header_bytes: 28,
                max_admitted_header_bytes: 29,
                max_admitted_header_count: 30,
                max_impressions_per_auction: 31,
                max_config_json_nodes: 32,
                terminal_response_permits: 33,
                refusal_body_bytes: 34,
                transmit_state_bytes: 35,
            },
            target: TargetPlatformConstants {
                platform_concurrent_ceiling: 1,
                header_entry_overhead_bytes: 2,
                parser_header_ceiling_bytes: 3,
                parser_header_knob_bytes: 4,
                max_request_target_bytes: 5,
                h1_max_buf_size_bytes: 6,
                h1_max_headers: 7,
                parser_max_header_entries: 8,
                pseudoheader_allowance_bytes: 9,
                parser_transient_bytes: 10,
                egress_handoff_factor: 11,
            },
            maximum_sync_duration: Duration::from_micros(37),
            maximum_stack_bytes: 41,
            outbound_meta_bytes: 43,
            construction_costs: RequestConstructionCosts {
                fixed_per_auction_bytes: 47,
                reusable_scratch_bytes: 53,
                retained_per_scope_bytes: 59,
            },
            product_default_bytes: 61,
        }
    }

    fn expected() -> ModuleResourceRequirements<'static> {
        ModuleResourceRequirements {
            catalog: CatalogRequirements {
                build: CatalogBuildIdentity {
                    target_abi: "fake-test-abi",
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
            },
            contracts: &CONTRACTS,
            envelope: envelope(),
            domain: inactive_domain(),
            post_egress_peak_bytes: None,
        }
    }

    fn records() -> [QualifiedCatalogContribution<'static>; 4] {
        let requirements = expected();
        let owner_requirements = [
            requirements.catalog.metadata,
            requirements.catalog.validators,
            requirements.catalog.registry,
            requirements.catalog.context,
        ];
        array::from_fn(|index| QualifiedCatalogContribution {
            owner: OWNERS[index],
            build: requirements.catalog.build,
            source_sha256: owner_requirements[index].source_sha256,
            qualification_sha256: owner_requirements[index].qualification_sha256,
            storage: &STORAGE[index],
        })
    }

    fn record<'a>(catalog: &'a [QualifiedCatalogContribution<'a>]) -> ModuleResourceRecord<'a> {
        ModuleResourceRecord {
            catalog,
            contracts: &CONTRACTS,
            envelope: envelope(),
            domain: inactive_domain(),
            post_egress_peak_bytes: None,
        }
    }

    #[test]
    fn qualified_binding_composes_the_complete_context_once_without_activating_uncovered_owners() {
        let rows = records();
        let checked = bind(&expected(), Some(&record(&rows)), &LINKED).unwrap();
        assert_eq!(
            checked.catalog_costs(),
            CatalogResourceCosts {
                resident_bytes: 24,
                initialization_bytes: 29,
                schema_validation_per_auction_bytes: 11,
                context_per_auction_bytes: 36,
            }
        );
        assert_eq!(checked.envelope(), &envelope());
        assert_eq!(checked.build().target_abi, "fake-test-abi");
        assert!(checked.covers(Role::Enrichment, "fake_enrichment", "fake_fetch"));
        assert!(checked.covers(Role::General, "fake_general", "fake_policy"));
        for (role, key, contract) in [
            (Role::Analytics, "fake_analytics", "fake_report"),
            (Role::General, "fake_general", "fake_other_contract"),
            (Role::Analytics, "fake_general", "fake_policy"),
            (Role::General, "fake_alias", "fake_policy"),
        ] {
            assert!(!checked.covers(role, key, contract));
        }
    }

    #[test]
    fn a_missing_record_is_not_qualification_even_with_matching_expectations() {
        assert_eq!(
            bind(&expected(), None, &LINKED).err(),
            Some(ModuleResourceError::MissingRecord)
        );
    }

    #[test]
    fn every_catalog_owner_remains_mandatory_and_duplicate_context_never_adds_again() {
        let rows = records();
        for owner in OWNERS {
            let missing: Vec<_> = rows
                .iter()
                .copied()
                .filter(|row| row.owner != owner)
                .collect();
            assert_eq!(
                bind(&expected(), Some(&record(&missing)), &LINKED).err(),
                Some(ModuleResourceError::Catalog(
                    CatalogCostError::MissingOwner(owner)
                ))
            );
        }
        let mut duplicate = rows.to_vec();
        duplicate.push(rows[3]);
        assert_eq!(
            bind(&expected(), Some(&record(&duplicate)), &LINKED).err(),
            Some(ModuleResourceError::Catalog(
                CatalogCostError::DuplicateOwner(CatalogOwner::Context)
            ))
        );
    }

    #[test]
    fn build_source_and_qualified_record_identities_vary_independently() {
        let requirements = expected();
        for field in 0_u8..6 {
            let mut rows = records();
            match field {
                0 => rows[3].build.target_abi = "fake-other-abi",
                1 => rows[3].build.features_sha256 = [91; 32],
                2 => rows[3].build.toolchain_sha256 = [92; 32],
                3 => rows[3].build.lock_sha256 = [93; 32],
                4 => rows[3].source_sha256 = [94; 32],
                _ => rows[3].qualification_sha256 = [95; 32],
            }
            let reason = match field {
                4 => CatalogCostError::SourceMismatch(CatalogOwner::Context),
                5 => CatalogCostError::QualificationMismatch(CatalogOwner::Context),
                _ => CatalogCostError::BuildMismatch(CatalogOwner::Context),
            };
            assert_eq!(
                bind(&requirements, Some(&record(&rows)), &LINKED).err(),
                Some(ModuleResourceError::Catalog(reason))
            );
        }
    }

    #[test]
    fn envelope_identity_covers_limits_target_timing_and_stack_without_clamping() {
        let rows = records();
        for field in 0_u8..7 {
            let mut supplied = record(&rows);
            match field {
                0 => supplied.envelope.limits.max_config_json_nodes += 1,
                1 => supplied.envelope.target.egress_handoff_factor += 1,
                2 => supplied.envelope.maximum_sync_duration += Duration::from_micros(1),
                3 => supplied.envelope.maximum_stack_bytes += 1,
                4 => supplied.envelope.outbound_meta_bytes += 1,
                5 => supplied.envelope.construction_costs.reusable_scratch_bytes += 1,
                _ => supplied.envelope.product_default_bytes += 1,
            }
            assert_eq!(
                bind(&expected(), Some(&supplied), &LINKED).err(),
                Some(ModuleResourceError::EnvelopeMismatch)
            );
        }
        for invalid_time in [false, true] {
            let mut requirements = expected();
            let mut supplied = record(&rows);
            if invalid_time {
                requirements.envelope.maximum_sync_duration = Duration::ZERO;
            } else {
                requirements.envelope.maximum_stack_bytes = 0;
            }
            supplied.envelope = requirements.envelope;
            assert_eq!(
                bind(&requirements, Some(&supplied), &LINKED).err(),
                Some(ModuleResourceError::InvalidEnvelope)
            );
        }
    }

    #[test]
    fn record_contracts_cannot_omit_duplicate_reorder_or_substitute_a_role_or_resource() {
        let rows = records();
        for contracts in [
            vec![CONTRACTS[0]],
            vec![CONTRACTS[0], CONTRACTS[0]],
            vec![CONTRACTS[1], CONTRACTS[0]],
            vec![
                CONTRACTS[0],
                ModuleContract {
                    role: Role::Analytics,
                    ..CONTRACTS[1]
                },
            ],
            vec![
                CONTRACTS[0],
                ModuleContract {
                    resource_contract: "fake_stale",
                    ..CONTRACTS[1]
                },
            ],
        ] {
            let mut supplied = record(&rows);
            supplied.contracts = &contracts;
            assert_eq!(
                bind(&expected(), Some(&supplied), &LINKED).err(),
                Some(ModuleResourceError::ContractCoverage)
            );
        }
    }

    #[test]
    fn even_agreeing_record_and_expectations_cannot_invent_a_linked_contract() {
        let rows = records();
        for changed in [
            ModuleContract {
                key: "fake_unknown",
                ..CONTRACTS[1]
            },
            ModuleContract {
                resource_contract: "fake_stale",
                ..CONTRACTS[1]
            },
        ] {
            let contracts = [CONTRACTS[0], changed];
            let mut requirements = expected();
            requirements.contracts = &contracts;
            let mut supplied = record(&rows);
            supplied.contracts = &contracts;
            assert_eq!(
                bind(&requirements, Some(&supplied), &LINKED).err(),
                Some(ModuleResourceError::ContractBinding)
            );
        }
    }

    #[test]
    fn agreeing_coverage_still_requires_unique_linked_role_and_key_order() {
        let rows = records();
        for contracts in [
            vec![CONTRACTS[0], CONTRACTS[0]],
            vec![CONTRACTS[1], CONTRACTS[0]],
        ] {
            let mut requirements = expected();
            requirements.contracts = &contracts;
            let mut supplied = record(&rows);
            supplied.contracts = &contracts;
            assert_eq!(
                bind(&requirements, Some(&supplied), &LINKED).err(),
                Some(ModuleResourceError::ContractBinding)
            );
        }
    }

    #[test]
    fn accepted_binding_outlives_all_authoring_records_without_borrowing_their_strings() {
        let checked = {
            let abi = "fake-test-abi".to_owned();
            let owner_key = "fake_general".to_owned();
            let owner_contract = "fake_policy".to_owned();
            let contracts = [
                CONTRACTS[0],
                ModuleContract {
                    role: Role::General,
                    key: &owner_key,
                    resource_contract: &owner_contract,
                },
            ];
            let mut requirements = expected();
            requirements.catalog.build.target_abi = &abi;
            requirements.contracts = &contracts;
            let rows = records();
            let supplied = ModuleResourceRecord {
                catalog: &rows,
                contracts: &contracts,
                envelope: envelope(),
                domain: inactive_domain(),
                post_egress_peak_bytes: None,
            };
            bind(&requirements, Some(&supplied), &LINKED).unwrap()
        };
        assert_eq!(checked.build().target_abi, "fake-test-abi");
        assert_eq!(checked.build().features_sha256, [1; 32]);
        assert_eq!(checked.build().toolchain_sha256, [2; 32]);
        assert_eq!(checked.build().lock_sha256, [3; 32]);
        assert!(checked.covers(Role::General, "fake_general", "fake_policy"));
        assert!(checked.covers(Role::Enrichment, "fake_enrichment", "fake_fetch"));
    }

    #[test]
    fn the_public_constructor_uses_normal_discovery_not_test_support_declarations() {
        assert!(module_settings::resource_contracts().is_empty());
        let rows = records();
        assert_eq!(
            QualifiedModuleResources::try_new(&expected(), Some(&record(&rows))).err(),
            Some(ModuleResourceError::ContractBinding)
        );
    }

    fn inactive_domain() -> ModuleApplicabilityDomain {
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

    #[test]
    fn qualified_token_retains_the_explicit_domain_without_changing_catalog_totals() {
        let rows = records();
        let mut requirements = expected();
        let mut supplied = record(&rows);
        requirements.domain.settings_data_bytes = 13;
        supplied.domain.settings_data_bytes = 13;
        let checked = bind(&requirements, Some(&supplied), &LINKED).unwrap();
        assert_eq!(checked.domain().settings_data_bytes, 13);
        assert_eq!(checked.domain().settings_list_cells, 0);
        assert_eq!(checked.domain().active_owners, 0);
        assert_eq!(checked.catalog_costs().context_per_auction_bytes, 36);
    }

    // These are matching-only records, not numerical execution qualification.
    fn post_egress_binding(
        expected_peak: Option<NonZeroU64>,
        supplied_peak: Option<NonZeroU64>,
    ) -> Result<QualifiedModuleResources, ModuleResourceError> {
        let rows = records();
        let mut requirements = expected();
        requirements.contracts = &[];
        requirements.post_egress_peak_bytes = expected_peak;
        let mut supplied = record(&rows);
        supplied.contracts = &[];
        supplied.post_egress_peak_bytes = supplied_peak;
        QualifiedModuleResources::try_new(&requirements, Some(&supplied))
    }

    #[test]
    fn an_absent_post_egress_fact_supplies_no_analytics_activation_bound() {
        let checked = post_egress_binding(None, None).unwrap();
        assert_eq!(checked.analytics_peak_bytes(), None);
        assert_eq!(
            checked
                .analytics_peak_bytes()
                .ok_or(ModuleResourceError::MissingPostEgressBound),
            Err(ModuleResourceError::MissingPostEgressBound)
        );
        assert_eq!(checked.catalog_costs().context_per_auction_bytes, 36);
    }

    #[test]
    fn matching_explicit_post_egress_peak_is_retained_without_changing_auction_context() {
        let peak = NonZeroU64::MIN;
        let checked = post_egress_binding(Some(peak), Some(peak))
            .expect("a matching representable explicit post-egress fact must bind");
        assert_eq!(checked.analytics_peak_bytes(), Some(peak.get()));
        assert_eq!(
            checked
                .analytics_peak_bytes()
                .ok_or(ModuleResourceError::MissingPostEgressBound),
            Ok(peak.get())
        );
        assert_eq!(checked.catalog_costs().context_per_auction_bytes, 36);
        assert_eq!(checked.domain(), &inactive_domain());
        assert_eq!(checked.envelope(), &envelope());
    }

    #[test]
    fn post_egress_option_and_value_identity_are_independently_required() {
        let first = NonZeroU64::MIN;
        let other = NonZeroU64::new(2).unwrap();
        for (expected_peak, supplied_peak) in [
            (None, Some(first)),
            (Some(first), None),
            (Some(first), Some(other)),
        ] {
            assert_eq!(
                post_egress_binding(expected_peak, supplied_peak).err(),
                Some(ModuleResourceError::PostEgressMismatch)
            );
        }
    }

    #[test]
    fn the_largest_representable_explicit_post_egress_peak_remains_admissible() {
        let maximum_bytes = u64::try_from(isize::MAX).unwrap();
        let peak = NonZeroU64::new(maximum_bytes).unwrap();
        let checked = post_egress_binding(Some(peak), Some(peak))
            .expect("post-egress representation equality must be admitted");
        assert_eq!(checked.analytics_peak_bytes(), Some(maximum_bytes));
    }

    #[test]
    fn an_agreeing_post_egress_fact_must_fit_the_existing_allocation_representation() {
        let maximum_bytes = u64::try_from(isize::MAX).unwrap();
        let excessive = NonZeroU64::new(maximum_bytes.checked_add(1).unwrap()).unwrap();
        for peak in [excessive, NonZeroU64::MAX] {
            assert_eq!(
                post_egress_binding(Some(peak), Some(peak)).err(),
                Some(ModuleResourceError::InvalidPostEgressBound)
            );
        }
    }

    #[test]
    fn post_egress_identity_preserves_domain_precedence_and_precedes_catalog_aggregation() {
        let rows = records();
        let mut requirements = expected();
        requirements.contracts = &[];
        let mut supplied = record(&rows[..3]);
        supplied.contracts = &[];
        supplied.post_egress_peak_bytes = Some(NonZeroU64::MIN);
        supplied.domain.settings_data_bytes = 1;
        assert_eq!(
            QualifiedModuleResources::try_new(&requirements, Some(&supplied)).err(),
            Some(ModuleResourceError::DomainMismatch)
        );
        supplied.domain = inactive_domain();
        assert_eq!(
            QualifiedModuleResources::try_new(&requirements, Some(&supplied)).err(),
            Some(ModuleResourceError::PostEgressMismatch)
        );
        supplied.post_egress_peak_bytes = None;
        assert_eq!(
            QualifiedModuleResources::try_new(&requirements, Some(&supplied)).err(),
            Some(ModuleResourceError::Catalog(
                CatalogCostError::MissingOwner(CatalogOwner::Context)
            ))
        );
    }

    #[test]
    fn qualified_token_admits_an_empty_measured_policy_without_a_new_resource_source() {
        let rows = records();
        let mut requirements = expected();
        let mut supplied = record(&rows);
        requirements.contracts = &[];
        supplied.contracts = &[];
        let checked = QualifiedModuleResources::try_new(&requirements, Some(&supplied)).unwrap();
        let policy = serde_json::from_value(serde_json::json!({})).unwrap();
        let demand = ModuleDemand::measure(&policy).expect("an empty policy has finite demand");
        assert_eq!(checked.admit_demand(&demand), Ok(()));
        assert_eq!(checked.catalog_costs().context_per_auction_bytes, 36);
    }

    #[test]
    fn qualified_token_rechecks_empty_retained_execution_without_a_second_resource_source() {
        let rows = records();
        let mut requirements = expected();
        let mut supplied = record(&rows);
        requirements.contracts = &[];
        supplied.contracts = &[];
        let checked = QualifiedModuleResources::try_new(&requirements, Some(&supplied)).unwrap();
        let policy = serde_json::from_value(serde_json::json!({})).unwrap();
        let demand = ModuleDemand::measure(&policy).unwrap();
        assert_eq!(checked.admit_demand(&demand), Ok(()));
        assert_eq!(checked.catalog_costs().context_per_auction_bytes, 36);
        let selection = ModuleExecutionSelection::new(SettingsView::default(), None, &[], &[]);
        assert_eq!(checked.admit_execution(&selection), Ok(()));
        assert_eq!(checked.catalog_costs().context_per_auction_bytes, 36);
    }

    #[test]
    fn qualified_token_treats_a_retained_checked_empty_general_plan_as_zero_execution_demand() {
        let rows = records();
        let mut requirements = expected();
        let mut supplied = record(&rows);
        requirements.contracts = &[];
        supplied.contracts = &[];
        let checked = QualifiedModuleResources::try_new(&requirements, Some(&supplied)).unwrap();
        let plan =
            GeneralPlan::try_new(&GeneralStages::default(), general::registrations()).unwrap();
        let selection =
            ModuleExecutionSelection::new(SettingsView::default(), Some(&plan), &[], &[]);
        assert_eq!(checked.admit_execution(&selection), Ok(()));
        assert_eq!(checked.domain(), &inactive_domain());
        assert_eq!(checked.catalog_costs().context_per_auction_bytes, 36);
    }

    #[test]
    fn the_public_constructor_checks_each_record_domain_dimension_against_unchanged_expectations() {
        let rows = records();
        let mut requirements = expected();
        requirements.contracts = &[];
        let mut baseline = record(&rows);
        baseline.contracts = &[];
        QualifiedModuleResources::try_new(&requirements, Some(&baseline)).unwrap();
        for field in 0_u8..8 {
            let mut supplied = record(&rows);
            supplied.contracts = &[];
            match field {
                0 => supplied.domain.settings_data_bytes = 1,
                1 => supplied.domain.settings_list_cells = 1,
                2 => supplied.domain.active_owners = 1,
                3 => {
                    supplied
                        .domain
                        .general_stage_entries
                        .processed_auction_request = 1;
                }
                4 => supplied.domain.general_stage_entries.bidder_request = 1,
                5 => supplied.domain.general_stage_entries.raw_bidder_response = 1,
                6 => {
                    supplied
                        .domain
                        .general_stage_entries
                        .all_processed_bid_responses = 1;
                }
                _ => supplied.domain.general_stage_entries.auction_response = 1,
            }
            assert_eq!(
                QualifiedModuleResources::try_new(&requirements, Some(&supplied)).err(),
                Some(ModuleResourceError::DomainMismatch),
                "independently changed production domain field {field}",
            );
            assert_eq!(requirements.domain, inactive_domain());
        }
    }

    #[test]
    fn the_public_constructor_refuses_agreeing_domains_beyond_actual_linked_coverage() {
        let rows = records();
        for field in 0_u8..6 {
            let mut requirements = expected();
            requirements.contracts = &[];
            match field {
                0 => requirements.domain.active_owners = 1,
                1 => {
                    requirements
                        .domain
                        .general_stage_entries
                        .processed_auction_request = 1;
                }
                2 => requirements.domain.general_stage_entries.bidder_request = 1,
                3 => {
                    requirements
                        .domain
                        .general_stage_entries
                        .raw_bidder_response = 1;
                }
                4 => {
                    requirements
                        .domain
                        .general_stage_entries
                        .all_processed_bid_responses = 1;
                }
                _ => requirements.domain.general_stage_entries.auction_response = 1,
            }
            let mut supplied = record(&rows);
            supplied.contracts = &[];
            supplied.domain = requirements.domain;
            assert_eq!(
                QualifiedModuleResources::try_new(&requirements, Some(&supplied)).err(),
                Some(ModuleResourceError::InvalidDomain),
                "independently excessive production domain field {field}",
            );
        }
    }

    #[test]
    fn production_domain_mismatch_precedes_catalog_aggregation_without_reordering_old_refusals() {
        let rows = records();
        let mut requirements = expected();
        requirements.contracts = &[];
        let mut supplied = record(&rows[..3]);
        supplied.contracts = &[];
        supplied.domain.settings_data_bytes = 1;
        assert_eq!(
            QualifiedModuleResources::try_new(&requirements, Some(&supplied)).err(),
            Some(ModuleResourceError::DomainMismatch),
        );
        supplied.envelope.maximum_stack_bytes += 1;
        assert_eq!(
            QualifiedModuleResources::try_new(&requirements, Some(&supplied)).err(),
            Some(ModuleResourceError::EnvelopeMismatch),
        );
        assert_eq!(
            QualifiedModuleResources::try_new(&requirements, None).err(),
            Some(ModuleResourceError::MissingRecord),
        );
    }
}
