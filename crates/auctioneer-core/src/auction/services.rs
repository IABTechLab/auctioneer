//! Explicit accepted resource facts and owned prepaid auction funding.

use super::analytics::AnalyticsHost;
use super::audit::{AuctionDisclosureScope, CompletionStatus};
use auctioneer_config_data::types::{AccountConfig, BidderImplementationBinding, HostConfig};
use auctioneer_exchange::BidderFanout;
use auctioneer_exchange::context::RequestConstructionLimits;
use auctioneer_exchange::scrub::DisclosureAudit;
use auctioneer_privacy::{HostRestrictionSource, gcl::Gcl, gvl::GvlStore};
use auctioneer_provider::module_resources::QualifiedModuleResources;
use auctioneer_provider::{BidderRegistry, EntryPoint};
use auctioneer_runtime::budget::{
    NORMALIZATION_IMPLICIT_NODES, derive_isolate_budget_with_baked_config,
    normalization_wire_allowance,
};
use auctioneer_runtime::{
    AdmissionPermit, AuctionBudget, BudgetError, CatalogResourceCosts, ChargeKind, Derived,
    RequestConstructionCosts, Reservation, ResolvedIsolateLimits, ResourceError,
    TargetPlatformConstants,
};
use auctioneer_runtime::{
    Clock, MonotonicInstant, Rng, bidder_credentials::BidderCredentialSource,
};
use std::{fmt, sync::Arc};
use time::OffsetDateTime;

/// Borrowed, accepted host services. There are no global-service fallbacks.
pub struct AuctionServices<'host> {
    pub resources: &'host AuctionResourceProfile,
    pub product_host: &'host HostConfig,
    pub product_account: &'host AccountConfig,
    pub bidders: &'host BidderRegistry,
    pub bidder_bindings: &'host [BidderImplementationBinding],
    pub fanout: &'host dyn BidderFanout,
    pub clock: &'host dyn Clock,
    pub rng: &'host dyn Rng,
    pub gvl_store: &'host GvlStore,
    pub gcl: &'host Gcl,
    pub restrictions: &'host dyn HostRestrictionSource,
    pub credentials: Option<&'host dyn BidderCredentialSource>,
    /// Productive completion lifetime backed by the host's existing Aux ledger.
    /// A transport alone is not this capability. None refuses selected analytics.
    pub analytics_host: Option<&'host Arc<AnalyticsHost>>,
    pub request_start: MonotonicInstant,
    pub outer_deadline: Option<MonotonicInstant>,
    pub now: OffsetDateTime,
    pub debug_requested: bool,
    pub entry_point: EntryPoint,
}

impl AuctionServices<'_> {
    pub(super) fn deadline_spent(&self) -> bool {
        self.outer_deadline
            .is_some_and(|deadline| self.clock.now_monotonic() >= deadline)
    }

    pub(super) fn bindings_match(&self) -> bool {
        self.bidder_bindings
            .iter()
            .zip(self.bidder_bindings.iter().skip(1))
            .all(|(left, right)| left.bidder < right.bidder)
            && self
                .bidder_bindings
                .iter()
                .all(|row| !row.bidder.is_empty() && !row.implementation.is_empty())
            && self.bidders.infos().all(|info| {
                self.bidder_bindings
                    .binary_search_by_key(&info.name.as_str(), |row| row.bidder)
                    .ok()
                    .and_then(|index| self.bidder_bindings.get(index))
                    .is_some_and(|binding| {
                        self.bidders.implementation(info.name.as_str())
                            == Some(binding.implementation)
                    })
            })
    }
}

/// The existing complete derivation tuple, supplied by its accepted host owner.
#[derive(Clone, Copy, Debug)]
pub struct AuctionResourceInputs {
    pub limits: ResolvedIsolateLimits,
    pub target: TargetPlatformConstants,
    pub outbound_meta_bytes: u32,
    pub construction_costs: RequestConstructionCosts,
    pub product_default_bytes: u64,
    pub catalog_costs: CatalogResourceCosts,
}

/// Qualification is an explicit host fact, not inferred from nonzero costs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SchemaAllowance {
    Disabled,
    Qualified(u64),
}

/// An accepted module record does not apply to this complete installed profile.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum ModuleProfileError {
    #[error("module qualification is already bound to resource profile")]
    AlreadyBound,
    #[error("module qualification envelope does not match resource profile")]
    EnvelopeMismatch,
    #[error("module qualification catalog does not match resource profile")]
    CatalogMismatch,
}

/// Canonically derived capacity. This does not certify the combined host's fit.
pub struct AuctionResourceProfile {
    inputs: AuctionResourceInputs,
    derived: Derived,
    schema_scratch_bytes: u64,
    modules: Option<Box<QualifiedModuleResources>>,
}

impl AuctionResourceProfile {
    /// Derive from every existing owner input; never accept a fabricated `Derived`.
    ///
    /// # Errors
    /// Returns the existing budget error for invalid facts or an unfunded schema allowance.
    pub fn new(
        inputs: AuctionResourceInputs,
        schema: SchemaAllowance,
    ) -> Result<Self, BudgetError> {
        let derived = derive_isolate_budget_with_baked_config(
            &inputs.limits,
            &inputs.target,
            inputs.outbound_meta_bytes,
            inputs.construction_costs,
            inputs.product_default_bytes,
            inputs.catalog_costs,
        )?;
        let schema_scratch_bytes = match schema {
            SchemaAllowance::Disabled => 0,
            SchemaAllowance::Qualified(bytes)
                if bytes != 0
                    && bytes == inputs.catalog_costs.schema_validation_per_auction_bytes
                    && bytes <= derived.auction_charges.projection =>
            {
                bytes
            }
            SchemaAllowance::Qualified(_) => return Err(BudgetError::UnqualifiedSchemaArtifact),
        };
        Ok(Self {
            inputs,
            derived,
            schema_scratch_bytes,
            modules: None,
        })
    }

    /// Retain independently accepted module facts in this one existing profile.
    /// Its complete catalog totals must already be installed; this never adds
    /// another charge, reserves spare capacity or activates an owner. The host
    /// must fund the boxed setup owner and its construction overlap first.
    ///
    /// # Errors
    /// Refuses rebinding, a different envelope or a different complete catalog total.
    pub fn with_module_resources(
        mut self,
        resources: QualifiedModuleResources,
    ) -> Result<Self, ModuleProfileError> {
        if self.modules.is_some() {
            return Err(ModuleProfileError::AlreadyBound);
        }
        let envelope = resources.envelope();
        if envelope.limits != self.inputs.limits
            || envelope.target != self.inputs.target
            || envelope.outbound_meta_bytes != self.inputs.outbound_meta_bytes
            || envelope.construction_costs != self.inputs.construction_costs
            || envelope.product_default_bytes != self.inputs.product_default_bytes
        {
            return Err(ModuleProfileError::EnvelopeMismatch);
        }
        if resources.catalog_costs() != self.inputs.catalog_costs {
            return Err(ModuleProfileError::CatalogMismatch);
        }
        self.modules = Some(Box::new(resources));
        Ok(self)
    }

    /// Accepted applicability facts, not request admission or an execution grant.
    #[must_use]
    pub fn module_resources(&self) -> Option<&QualifiedModuleResources> {
        self.modules.as_deref()
    }

    #[must_use]
    pub fn inputs(&self) -> &AuctionResourceInputs {
        &self.inputs
    }

    #[must_use]
    pub fn derived(&self) -> &Derived {
        &self.derived
    }

    #[must_use]
    pub fn schema_scratch_bytes(&self) -> u64 {
        self.schema_scratch_bytes
    }

    fn ensure_owner_costs(&self) -> Result<(), ResourceError> {
        const REQUIRED: RequestConstructionCosts = super::audit::construction_costs();
        let supplied = self.inputs.construction_costs;
        if supplied.fixed_per_auction_bytes < REQUIRED.fixed_per_auction_bytes {
            return Err(ResourceError::Exhausted {
                kind: ChargeKind::Privacy,
            });
        }
        if supplied.reusable_scratch_bytes < REQUIRED.reusable_scratch_bytes
            || supplied.retained_per_scope_bytes < REQUIRED.retained_per_scope_bytes
        {
            return Err(ResourceError::Exhausted {
                kind: ChargeKind::Projection,
            });
        }
        Ok(())
    }

    pub(crate) fn construction_limits(&self) -> Result<RequestConstructionLimits, ResourceError> {
        let limits = &self.inputs.limits;
        normalized_construction_limits(
            u64::from(limits.max_parsed_nodes),
            limits.inbound_request_bytes,
            u64::from(limits.max_copied_header_bytes),
            self.inputs.construction_costs,
        )
    }
}

fn normalized_construction_limits(
    input_nodes: u64,
    inbound_bytes: u64,
    copied_header_bytes: u64,
    costs: RequestConstructionCosts,
) -> Result<RequestConstructionLimits, ResourceError> {
    let max_nodes = input_nodes
        .checked_add(NORMALIZATION_IMPLICIT_NODES)
        .ok_or(ResourceError::CapacityOverflow)?;
    let max_serialized_bytes =
        normalization_wire_allowance(inbound_bytes, copied_header_bytes, input_nodes)
            .map_err(|_error| ResourceError::CapacityOverflow)?;
    Ok(RequestConstructionLimits {
        max_nodes,
        max_serialized_bytes,
        reusable_scratch_bytes: costs.reusable_scratch_bytes,
        retained_per_scope_bytes: costs.retained_per_scope_bytes,
    })
}

/// The existing acquired capacity slot and prepaid phases, never a second pool.
/// Audit observes before the permit and receipts are destroyed.
pub struct AuctionFunding {
    audit: AuctionDisclosureScope,
    _permit: AdmissionPermit,
    receipts: [Reservation<'static>; 6],
}

impl AuctionFunding {
    /// Prepay before configuration/input projection, moving an already-acquired slot.
    ///
    /// # Errors
    /// Fixed, allocation-free refusal; partial prepayment and the supplied permit roll back.
    pub fn prepay(
        profile: &AuctionResourceProfile,
        budget: &Arc<AuctionBudget>,
        permit: AdmissionPermit,
    ) -> Result<Self, ResourceError> {
        profile.ensure_owner_costs()?;
        let receipts = profile.derived.auction_charges.prepay_owned(budget)?;
        Ok(Self {
            audit: AuctionDisclosureScope::new(),
            _permit: permit,
            receipts,
        })
    }

    pub(crate) fn ensure(&self, profile: &AuctionResourceProfile) -> Result<(), ResourceError> {
        profile.ensure_owner_costs()?;
        let costs = profile.derived.auction_charges;
        for (kind, bytes) in [
            (ChargeKind::RuntimeConfig, costs.config),
            (ChargeKind::Ingress, costs.ingress),
            (ChargeKind::Privacy, costs.privacy),
            (ChargeKind::Projection, costs.projection),
            (ChargeKind::Outbound, costs.outbound),
            (ChargeKind::Response, costs.response),
        ] {
            let receipt = self
                .receipts
                .iter()
                .find(|receipt| receipt.kind() == kind)
                .ok_or(ResourceError::Exhausted { kind })?;
            receipt.ensure_capacity(kind, bytes)?;
        }
        Ok(())
    }

    pub(crate) fn parts(&mut self) -> (&mut DisclosureAudit, &[Reservation<'static>; 6]) {
        (self.audit.audit_mut(), &self.receipts)
    }

    pub(crate) fn finish(&mut self, status: CompletionStatus) {
        self.audit.finish(status);
    }
}

impl fmt::Debug for AuctionFunding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AuctionFunding").finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::{
        AuctionFunding, AuctionResourceInputs, AuctionResourceProfile, ModuleProfileError,
        SchemaAllowance,
    };
    use crate::test_support::boot_parity_fixture::profile_for_adapter;
    use auctioneer_provider::catalog::{
        CatalogBuildIdentity, CatalogOwner, CatalogRequirement, CatalogRequirements,
        CatalogStorage, QualifiedCatalogContribution,
    };
    use auctioneer_provider::module_resources::{
        GeneralStageCounts, ModuleApplicabilityDomain, ModuleResourceEnvelope,
        ModuleResourceRecord, ModuleResourceRequirements, QualifiedModuleResources,
    };
    use auctioneer_runtime::budget::derive_isolate_budget_with_baked_config;
    use auctioneer_runtime::{
        AdmissionGate, AuctionBudget, BudgetError, CatalogResourceCosts, ChargeKind, ResourceError,
    };
    use std::{sync::Arc, time::Duration};

    #[test]
    fn normalized_construction_limits_include_funded_header_and_node_additions() {
        let costs = super::super::audit::construction_costs();
        let limits = super::normalized_construction_limits(512, 1024, 4096, costs)
            .expect("funded additions fit");
        assert_eq!(limits.max_nodes, 542);
        assert_eq!(
            limits.max_serialized_bytes,
            1024_u64
                .checked_mul(3)
                .unwrap()
                .checked_add(4096_u64.checked_mul(8).unwrap())
                .unwrap()
                .checked_add(189)
                .unwrap()
                .checked_add(512_u64.checked_mul(23).unwrap())
                .unwrap()
        );
        assert_eq!(limits.reusable_scratch_bytes, costs.reusable_scratch_bytes);
        assert_eq!(
            limits.retained_per_scope_bytes,
            costs.retained_per_scope_bytes
        );
    }

    #[test]
    fn normalized_construction_overflow_is_a_static_resource_refusal() {
        for (nodes, inbound, headers) in [
            (u64::MAX, 0, 0),
            (0, u64::MAX, 0),
            (0, 0, u64::MAX),
            (u64::MAX.checked_div(23).unwrap() + 1, 0, 0),
            (u64::MAX.checked_div(23).unwrap(), 0, 0),
        ] {
            let error = super::normalized_construction_limits(
                nodes,
                inbound,
                headers,
                super::super::audit::construction_costs(),
            )
            .expect_err("overflow refuses rather than widening the allowance");
            assert!(matches!(error, ResourceError::CapacityOverflow));
        }
    }

    fn inputs() -> AuctionResourceInputs {
        let row = profile_for_adapter("unequal_explicit_caps", "axum");
        AuctionResourceInputs {
            limits: row.limits,
            target: row.target,
            outbound_meta_bytes: row.outbound_meta_bytes,
            construction_costs: row.construction_costs,
            product_default_bytes: 271,
            catalog_costs: row.catalog_costs,
        }
    }

    // Matching-only records for these tests; no executable module is qualified.
    fn module_envelope(facts: &AuctionResourceInputs) -> ModuleResourceEnvelope {
        ModuleResourceEnvelope {
            limits: facts.limits,
            target: facts.target,
            outbound_meta_bytes: facts.outbound_meta_bytes,
            construction_costs: facts.construction_costs,
            product_default_bytes: facts.product_default_bytes,
            maximum_sync_duration: Duration::from_micros(37),
            maximum_stack_bytes: 41,
        }
    }

    fn module_record(
        envelope: &ModuleResourceEnvelope,
        costs: CatalogResourceCosts,
    ) -> QualifiedModuleResources {
        let catalog = CatalogRequirements {
            build: CatalogBuildIdentity {
                target_abi: "fake-profile-abi",
                features_sha256: [91; 32],
                toolchain_sha256: [92; 32],
                lock_sha256: [93; 32],
            },
            metadata: CatalogRequirement {
                source_sha256: [1; 32],
                qualification_sha256: [2; 32],
            },
            validators: CatalogRequirement {
                source_sha256: [3; 32],
                qualification_sha256: [4; 32],
            },
            registry: CatalogRequirement {
                source_sha256: [5; 32],
                qualification_sha256: [6; 32],
            },
            context: CatalogRequirement {
                source_sha256: [7; 32],
                qualification_sha256: [8; 32],
            },
        };
        let storage = [
            CatalogStorage {
                identity: [1; 32],
                costs: CatalogResourceCosts {
                    resident_bytes: costs.resident_bytes,
                    initialization_bytes: costs.initialization_bytes,
                    ..CatalogResourceCosts::UNCHANGED
                },
            },
            CatalogStorage {
                identity: [2; 32],
                costs: CatalogResourceCosts {
                    schema_validation_per_auction_bytes: costs.schema_validation_per_auction_bytes,
                    ..CatalogResourceCosts::UNCHANGED
                },
            },
            CatalogStorage {
                identity: [3; 32],
                costs: CatalogResourceCosts {
                    context_per_auction_bytes: costs.context_per_auction_bytes,
                    ..CatalogResourceCosts::UNCHANGED
                },
            },
        ];
        let records = [
            (CatalogOwner::Metadata, catalog.metadata, &storage[0..1]),
            (CatalogOwner::Validators, catalog.validators, &storage[1..2]),
            (CatalogOwner::Registry, catalog.registry, &[][..]),
            (CatalogOwner::Context, catalog.context, &storage[2..3]),
        ]
        .map(|(owner, requirement, rows)| QualifiedCatalogContribution {
            owner,
            build: catalog.build,
            source_sha256: requirement.source_sha256,
            qualification_sha256: requirement.qualification_sha256,
            storage: rows,
        });
        QualifiedModuleResources::try_new(
            &ModuleResourceRequirements {
                catalog,
                contracts: &[],
                envelope: *envelope,
                post_egress_peak_bytes: None,
                domain: ModuleApplicabilityDomain {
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
                },
            },
            Some(&ModuleResourceRecord {
                catalog: &records,
                contracts: &[],
                envelope: *envelope,
                post_egress_peak_bytes: None,
                domain: ModuleApplicabilityDomain {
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
                },
            }),
        )
        .unwrap()
    }

    #[test]
    fn matching_module_records_live_in_the_same_profile_without_adding_context_again() {
        let facts = inputs();
        let profile = AuctionResourceProfile::new(facts, SchemaAllowance::Qualified(3011)).unwrap();
        let derived = *profile.derived();
        assert!(profile.module_resources().is_none());
        assert_eq!(derived.catalog_context_term, 4001);
        let accepted = module_record(&module_envelope(&facts), facts.catalog_costs);
        let installed = profile
            .with_module_resources(accepted)
            .expect("matching profile must retain the accepted record");
        let retained = installed.module_resources().unwrap();
        assert_eq!(retained.build().target_abi, "fake-profile-abi");
        assert_eq!(retained.envelope(), &module_envelope(&facts));
        assert_eq!(retained.catalog_costs(), facts.catalog_costs);
        assert_eq!(*installed.derived(), derived);
        assert_eq!(installed.schema_scratch_bytes(), 3011);
        assert_eq!(installed.derived().catalog_context_term, 4001);
    }

    #[test]
    fn an_accepted_record_still_refuses_each_foreign_profile_dimension() {
        for field in 0_u8..9 {
            let facts = inputs();
            let profile = AuctionResourceProfile::new(facts, SchemaAllowance::Disabled).unwrap();
            let mut envelope = module_envelope(&facts);
            let mut costs = facts.catalog_costs;
            match field {
                0 => envelope.limits.max_config_json_nodes += 1,
                1 => envelope.target.egress_handoff_factor += 1,
                2 => costs.resident_bytes += 1,
                3 => costs.initialization_bytes += 1,
                4 => costs.schema_validation_per_auction_bytes += 1,
                5 => costs.context_per_auction_bytes += 1,
                6 => envelope.outbound_meta_bytes += 1,
                7 => envelope.construction_costs.retained_per_scope_bytes += 1,
                _ => envelope.product_default_bytes += 1,
            }
            let accepted = module_record(&envelope, costs);
            assert_eq!(
                profile.with_module_resources(accepted).err(),
                Some(if (2..6).contains(&field) {
                    ModuleProfileError::CatalogMismatch
                } else {
                    ModuleProfileError::EnvelopeMismatch
                }),
            );
        }
    }

    #[test]
    fn an_existing_module_binding_cannot_be_silently_replaced() {
        let facts = inputs();
        let profile = AuctionResourceProfile::new(facts, SchemaAllowance::Disabled).unwrap();
        let bound = profile
            .with_module_resources(module_record(&module_envelope(&facts), facts.catalog_costs))
            .expect("matching profile must retain the accepted record");
        assert_eq!(
            bound
                .with_module_resources(module_record(&module_envelope(&facts), facts.catalog_costs))
                .err(),
            Some(ModuleProfileError::AlreadyBound),
        );
    }

    #[test]
    fn an_existing_binding_refuses_before_a_second_envelope_or_catalog_mismatch() {
        for change_envelope in [false, true] {
            let facts = inputs();
            let profile = AuctionResourceProfile::new(facts, SchemaAllowance::Disabled).unwrap();
            let bound = profile
                .with_module_resources(module_record(&module_envelope(&facts), facts.catalog_costs))
                .unwrap();
            let mut envelope = module_envelope(&facts);
            let mut costs = facts.catalog_costs;
            if change_envelope {
                envelope.product_default_bytes += 1;
                assert_ne!(envelope, module_envelope(&facts));
            } else {
                costs.context_per_auction_bytes += 1;
                assert_ne!(costs, facts.catalog_costs);
            }
            assert_eq!(
                bound
                    .with_module_resources(module_record(&envelope, costs))
                    .err(),
                Some(ModuleProfileError::AlreadyBound),
            );
        }
    }

    #[test]
    fn profile_uses_the_complete_existing_derivation_tuple() {
        let facts = inputs();
        let expected = derive_isolate_budget_with_baked_config(
            &facts.limits,
            &facts.target,
            facts.outbound_meta_bytes,
            facts.construction_costs,
            facts.product_default_bytes,
            facts.catalog_costs,
        )
        .unwrap();
        let profile = AuctionResourceProfile::new(facts, SchemaAllowance::Disabled).unwrap();
        assert_eq!(*profile.derived(), expected);
        assert_eq!(profile.schema_scratch_bytes(), 0);
        assert_eq!(profile.inputs().product_default_bytes, 271);
    }

    #[test]
    fn schema_allowance_requires_explicit_qualification_and_exact_funding() {
        for allowance in [0, 3010, 3012] {
            assert!(matches!(
                AuctionResourceProfile::new(inputs(), SchemaAllowance::Qualified(allowance)),
                Err(BudgetError::UnqualifiedSchemaArtifact)
            ));
        }
        let profile =
            AuctionResourceProfile::new(inputs(), SchemaAllowance::Qualified(3011)).unwrap();
        assert_eq!(profile.schema_scratch_bytes(), 3011);
    }

    #[test]
    fn funding_keeps_the_original_ledger_and_acquired_population_slot_alive() {
        let profile = AuctionResourceProfile::new(inputs(), SchemaAllowance::Disabled).unwrap();
        let total = profile.derived().auction_charges.total().unwrap();
        let budget = Arc::new(AuctionBudget::new(total));
        let weak = Arc::downgrade(&budget);
        let gate = AdmissionGate::new(1);
        let funding =
            AuctionFunding::prepay(&profile, &budget, gate.try_acquire().unwrap()).unwrap();
        assert_eq!(budget.in_use(), total);
        assert_eq!(gate.in_use(), 1);
        assert!(gate.try_acquire().is_none());
        drop(budget);
        assert_eq!(weak.upgrade().unwrap().in_use(), total);
        drop(funding);
        assert!(weak.upgrade().is_none());
        assert_eq!(gate.in_use(), 0);
        assert!(gate.try_acquire().is_some());
    }

    #[test]
    fn prepayment_rejects_each_underdeclared_construction_owner_before_work() {
        let required = super::super::audit::construction_costs();
        for field in 0_u8..3 {
            for offset in [-1_i8, 0, 1] {
                let mut facts = inputs();
                let declared = match field {
                    0 => &mut facts.construction_costs.fixed_per_auction_bytes,
                    1 => &mut facts.construction_costs.reusable_scratch_bytes,
                    _ => &mut facts.construction_costs.retained_per_scope_bytes,
                };
                let minimum = match field {
                    0 => required.fixed_per_auction_bytes,
                    1 => required.reusable_scratch_bytes,
                    _ => required.retained_per_scope_bytes,
                };
                assert!(minimum > 0);
                *declared = minimum.checked_add_signed(i64::from(offset)).unwrap();
                let profile =
                    AuctionResourceProfile::new(facts, SchemaAllowance::Disabled).unwrap();
                let budget = Arc::new(AuctionBudget::new(profile.derived().per_auction_peak));
                let gate = AdmissionGate::new(1);
                let result = AuctionFunding::prepay(&profile, &budget, gate.try_acquire().unwrap());
                if offset < 0 {
                    let kind = if field == 0 {
                        ChargeKind::Privacy
                    } else {
                        ChargeKind::Projection
                    };
                    assert!(
                        matches!(result, Err(ResourceError::Exhausted { kind: actual }) if actual == kind)
                    );
                    assert_eq!(budget.in_use(), 0);
                    assert_eq!(gate.in_use(), 0);
                } else {
                    let funded = result.unwrap();
                    funded.ensure(&profile).unwrap();
                    assert_eq!(budget.in_use(), profile.derived().per_auction_peak);
                    assert_eq!(gate.in_use(), 1);
                    drop(funded);
                    assert_eq!(budget.in_use(), 0);
                    assert_eq!(gate.in_use(), 0);
                }
            }
        }
    }

    #[test]
    fn insufficient_prepayment_releases_every_phase_and_the_supplied_permit() {
        let profile = AuctionResourceProfile::new(inputs(), SchemaAllowance::Disabled).unwrap();
        let total = profile.derived().auction_charges.total().unwrap();
        let budget = Arc::new(AuctionBudget::new(total - 1));
        let gate = AdmissionGate::new(1);
        assert_eq!(
            AuctionFunding::prepay(&profile, &budget, gate.try_acquire().unwrap()).unwrap_err(),
            ResourceError::Exhausted {
                kind: ChargeKind::Response
            }
        );
        assert_eq!(budget.in_use(), 0);
        assert_eq!(gate.in_use(), 0);
    }
}
