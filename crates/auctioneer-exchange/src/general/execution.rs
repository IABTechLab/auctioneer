//! One request's ordered General driver; resource admission belongs to its caller.

use super::instances::{GeneralInstance, GeneralInstances, construct_instances};
use crate::context::RequestConstructionLimits;
use crate::fanout::AuctionDeadline;
use crate::module_timing::ModuleTimingError;
use crate::scrub::decision::Disclosure;
use auctioneer_config_data::modules::{GeneralStage, ModuleRequestTiming};
use auctioneer_config_data::types::IpKeepBits;
use auctioneer_openrtb::types::bid_request::BidRequest;
use auctioneer_privacy::module_decision::GeneralDisclosure;
use auctioneer_privacy::{HostRestrictionSource, PrivacyContext};
use auctioneer_provider::TypedBid;
use auctioneer_provider::general::{
    GeneralPlan, GeneralRegistration, ReceiverDecision, ReceiverFacts, RequestedEntryFacts,
};
use auctioneer_provider::module_resources::QualifiedModuleResources;
use auctioneer_provider::module_settings::general::SettingsMap;
use auctioneer_runtime::{ChargeKind, Clock, Reservation, checked_allocation_capacity};
use std::ptr;
use std::time::Duration;

/// All references borrow external engine owners, never another field of this input.
/// The caller has matched the complete profile/demand and funded Context overlap.
pub(crate) struct GeneralExecutionInput<'run, 'budget> {
    pub(crate) plan: &'run GeneralPlan,
    pub(crate) resources: &'run QualifiedModuleResources,
    pub(crate) settings: Option<&'run SettingsMap>,
    pub(crate) clock: &'run dyn Clock,
    pub(crate) deadline: AuctionDeadline,
    pub(crate) request_timing: Option<ModuleRequestTiming>,
    pub(crate) keep_bits: IpKeepBits,
    pub(crate) limits: RequestConstructionLimits,
    pub(crate) projection_receipt: &'run Reservation<'budget>,
}

/// Stable attribution supplied by the engine before any response filtering.
pub(crate) struct ScopedBid<'bid> {
    pub(crate) original_index: usize,
    pub(crate) receiver: ReceiverFacts<'bid>,
    pub(crate) impression_index: usize,
    pub(crate) bid: &'bid TypedBid,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GeneralExecutionError {
    Unavailable,
    CapacityUnavailable,
    InvalidInput,
    Expired,
    WindowUnavailable,
    ClockRegressed,
}

impl From<ModuleTimingError> for GeneralExecutionError {
    fn from(error: ModuleTimingError) -> Self {
        match error {
            ModuleTimingError::Expired => Self::Expired,
            ModuleTimingError::InvalidSettings => Self::InvalidInput,
            ModuleTimingError::WindowUnavailable => Self::WindowUnavailable,
            ModuleTimingError::ClockRegressed => Self::ClockRegressed,
            ModuleTimingError::ConstructionAllowanceExceeded
            | ModuleTimingError::AdvertisedWindowExceeded => Self::CapacityUnavailable,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ProcessedDecision {
    Continue,
    RejectAuction,
    HostUnavailable,
}

/// Categories only. The run owner supplies fixed operator/wire messages.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GeneralWarningKind {
    HostUnavailable,
    HostExecutionDenied,
    RequiredFactsUnavailable,
    CallbackFailed,
    InvalidAction,
    WorkLimitExceeded,
    PreDispatchDrop,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct GeneralWarning {
    pub(crate) owner: &'static str,
    pub(crate) stage: GeneralStage,
    pub(crate) receiver_index: Option<usize>,
    pub(crate) kind: GeneralWarningKind,
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) struct ProcessedOutcome {
    pub(crate) decision: ProcessedDecision,
    pub(crate) keep: Vec<bool>,
    pub(crate) warnings: Vec<GeneralWarning>,
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) struct ReceiverOutcome {
    pub(crate) decision: ReceiverDecision,
    pub(crate) warnings: Vec<GeneralWarning>,
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) struct SelectionOutcome {
    pub(crate) keep: Vec<bool>,
    pub(crate) warnings: Vec<GeneralWarning>,
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) struct FinalOutcome {
    pub(crate) warnings: Vec<GeneralWarning>,
}

/// Only external settings may be borrowed by retained instances. Stage facts,
/// reference slots and prospective requests remain call-local engine owners.
pub(crate) struct GeneralExecution<'run, 'budget> {
    _plan: &'run GeneralPlan,
    _settings: Option<&'run SettingsMap>,
    _clock: &'run dyn Clock,
    _deadline: AuctionDeadline,
    _request_timing: Option<ModuleRequestTiming>,
    _keep_bits: IpKeepBits,
    limits: RequestConstructionLimits,
    projection: ProjectionBinding<'run, 'budget>,
    _maximum_sync_duration: Duration,
    _instances: GeneralInstances<'run>,
    _disclosures: Vec<(&'static GeneralRegistration, GeneralDisclosure)>,
    _initialized: bool,
}

enum ProjectionBinding<'run, 'budget> {
    Qualified {
        receipt: &'run Reservation<'budget>,
        context_bytes: u64,
    },
    // Component controls mint no qualification and never install a resource profile.
    #[cfg(test)]
    ComponentControl,
}

impl<'run, 'budget> GeneralExecution<'run, 'budget> {
    pub(crate) fn new(
        input: GeneralExecutionInput<'run, 'budget>,
    ) -> Result<Self, GeneralExecutionError> {
        let context_bytes = input.resources.catalog_costs().context_per_auction_bytes;
        input
            .projection_receipt
            .ensure_capacity(ChargeKind::Projection, context_bytes)
            .map_err(|_error| GeneralExecutionError::CapacityUnavailable)?;
        let population = general_population(input.plan)?;
        let count = u64::try_from(population)
            .map_err(|_error| GeneralExecutionError::CapacityUnavailable)?;
        if count > input.resources.domain().active_owners {
            return Err(GeneralExecutionError::CapacityUnavailable);
        }
        let bytes = count
            .checked_mul(
                u64::try_from(size_of::<GeneralInstance<'run>>())
                    .map_err(|_error| GeneralExecutionError::CapacityUnavailable)?,
            )
            .ok_or(GeneralExecutionError::CapacityUnavailable)?;
        checked_allocation_capacity(bytes)
            .map_err(|_error| GeneralExecutionError::CapacityUnavailable)?;
        let capacity =
            usize::try_from(count).map_err(|_error| GeneralExecutionError::CapacityUnavailable)?;
        let instances = construct_instances(
            input.plan,
            &[],
            input.settings,
            Vec::with_capacity(capacity),
        )
        .map_err(|_error| GeneralExecutionError::CapacityUnavailable)?;
        Ok(Self {
            _plan: input.plan,
            _settings: input.settings,
            _clock: input.clock,
            _deadline: input.deadline,
            _request_timing: input.request_timing,
            _keep_bits: input.keep_bits,
            limits: input.limits,
            projection: ProjectionBinding::Qualified {
                receipt: input.projection_receipt,
                context_bytes,
            },
            _maximum_sync_duration: input.resources.envelope().maximum_sync_duration,
            _instances: instances,
            _disclosures: Vec::new(),
            _initialized: false,
        })
    }

    pub(crate) fn processed(
        &mut self,
        request: &mut BidRequest,
        _entries: &[RequestedEntryFacts<'_>],
        _privacy: &PrivacyContext,
        _host: &dyn HostRestrictionSource,
    ) -> Result<ProcessedOutcome, GeneralExecutionError> {
        self.check_request(request)?;
        // Tests-first refusal: no host query, factory, callback or committed change.
        Err(GeneralExecutionError::Unavailable)
    }

    pub(crate) fn receiver(
        &mut self,
        request: &mut BidRequest,
        _receiver: ReceiverFacts<'_>,
        _original_impressions: &[usize],
        _disclosure: Disclosure,
    ) -> Result<ReceiverOutcome, GeneralExecutionError> {
        self.check_request(request)?;
        Err(GeneralExecutionError::Unavailable)
    }

    pub(crate) fn raw(
        &mut self,
        _receiver: ReceiverFacts<'_>,
        _bids: &[ScopedBid<'_>],
    ) -> Result<SelectionOutcome, GeneralExecutionError> {
        self.check_context()?;
        Err(GeneralExecutionError::Unavailable)
    }

    pub(crate) fn aggregate(
        &mut self,
        _bids: &[ScopedBid<'_>],
    ) -> Result<SelectionOutcome, GeneralExecutionError> {
        self.check_context()?;
        Err(GeneralExecutionError::Unavailable)
    }

    pub(crate) fn final_response(
        &mut self,
        _selected: &[ScopedBid<'_>],
    ) -> Result<FinalOutcome, GeneralExecutionError> {
        self.check_context()?;
        Err(GeneralExecutionError::Unavailable)
    }

    fn check_request(&self, request: &BidRequest) -> Result<(), GeneralExecutionError> {
        self.check_context()?;
        self.limits
            .ensure(request)
            .map_err(|_error| GeneralExecutionError::CapacityUnavailable)
    }

    fn check_context(&self) -> Result<(), GeneralExecutionError> {
        match &self.projection {
            ProjectionBinding::Qualified {
                receipt,
                context_bytes,
            } => receipt
                .ensure_capacity(ChargeKind::Projection, *context_bytes)
                .map_err(|_error| GeneralExecutionError::CapacityUnavailable),
            #[cfg(test)]
            ProjectionBinding::ComponentControl => Ok(()),
        }
    }
}

fn plan_entries(plan: &GeneralPlan) -> impl Iterator<Item = &'static GeneralRegistration> + '_ {
    [
        GeneralStage::ProcessedAuctionRequest,
        GeneralStage::BidderRequest,
        GeneralStage::RawBidderResponse,
        GeneralStage::AllProcessedBidResponses,
        GeneralStage::AuctionResponse,
    ]
    .into_iter()
    .flat_map(move |stage| plan.for_stage(stage).iter().copied())
}

fn general_population(plan: &GeneralPlan) -> Result<usize, GeneralExecutionError> {
    plan_entries(plan)
        .enumerate()
        .try_fold(0_usize, |count, (index, owner)| {
            if plan_entries(plan)
                .take(index)
                .any(|earlier| ptr::eq(earlier, owner))
            {
                Ok(count)
            } else {
                count
                    .checked_add(1)
                    .ok_or(GeneralExecutionError::CapacityUnavailable)
            }
        })
}

#[cfg(test)]
mod tests {
    use super::{
        GeneralExecution, GeneralExecutionError, GeneralExecutionInput, GeneralInstances,
        GeneralWarning, GeneralWarningKind, ProcessedDecision, ProjectionBinding, ScopedBid,
        construct_instances, general_population, plan_entries,
    };
    use crate::context::RequestConstructionLimits;
    use crate::fanout::{AuctionDeadline, TmaxSource};
    use crate::scrub::decision::{Disclosure, GeoMode};
    use auctioneer_config_data::modules::{
        GeneralFact, GeneralFactAccess, GeneralFactRequirement, GeneralPrecision, GeneralStage,
        GeneralStages, ModuleRequestTiming,
    };
    use auctioneer_config_data::types::{IpKeepBits, MediaType};
    use auctioneer_openrtb::types::bid_request::BidRequest;
    use auctioneer_privacy::module_decision::{GeneralDecision, GeneralDisclosure};
    use auctioneer_privacy::{Component, HostRestrictionSource, HostRestrictions, PrivacyContext};
    use auctioneer_provider::TypedBid;
    use auctioneer_provider::catalog::{
        CatalogBuildIdentity, CatalogOwner, CatalogRequirement, CatalogRequirements,
        CatalogStorage, QualifiedCatalogContribution,
    };
    use auctioneer_provider::general::{
        AuctionDecision, GeneralError, GeneralModule, GeneralPlan, GeneralRegistration,
        GeneralStageRegistration, Precision, ProcessedActions, ProcessedFacts, RawResponseActions,
        RawResponseFacts, ReceiverDecision, ReceiverFacts, RequestedEntryFacts,
    };
    use auctioneer_provider::module_resources::{
        GeneralStageCounts, ModuleApplicabilityDomain, ModuleResourceEnvelope,
        ModuleResourceRecord, ModuleResourceRequirements, QualifiedModuleResources,
    };
    use auctioneer_provider::module_settings::general::SettingsMap;
    use auctioneer_provider::test_support::fake_general::{
        FakeGeneral, FakeGeneralProgram, Predicate, ProcessedProgram, ReceiverProgram,
        SelectionProgram, create_general_with_program,
    };
    use auctioneer_runtime::{
        AuctionBudget, CatalogResourceCosts, ChargeKind, Clock as _, FakeClock, MonotonicInstant,
        RequestConstructionCosts, ResolvedIsolateLimits, TargetPlatformConstants,
    };
    use serde_json::json;
    use std::time::Duration;

    const fn capabilities(
        processed: &'static [GeneralFactRequirement],
        receiver: &'static [GeneralFactRequirement],
        processed_write: bool,
        receiver_write: bool,
    ) -> [GeneralStageRegistration; 5] {
        [
            GeneralStageRegistration {
                stage: GeneralStage::ProcessedAuctionRequest,
                facts: processed,
                may_add_blocking: processed_write,
            },
            GeneralStageRegistration {
                stage: GeneralStage::BidderRequest,
                facts: receiver,
                may_add_blocking: receiver_write,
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
        ]
    }

    static PLAIN: [GeneralStageRegistration; 5] = capabilities(&[], &[], false, false);
    static MASK: [GeneralStageRegistration; 5] = capabilities(
        &[GeneralFactRequirement {
            fact: GeneralFact::UserId,
            access: GeneralFactAccess::Optional,
            precision: None,
        }],
        &[],
        false,
        false,
    );
    static WRITER: [GeneralStageRegistration; 5] = capabilities(&[], &[], true, false);
    static RECEIVER_WRITER: [GeneralStageRegistration; 5] = capabilities(&[], &[], false, true);
    static REQUIRED: [GeneralStageRegistration; 5] = capabilities(
        &[GeneralFactRequirement {
            fact: GeneralFact::UserId,
            access: GeneralFactAccess::Required,
            precision: None,
        }],
        &[],
        false,
        false,
    );
    static PRECISE: [GeneralStageRegistration; 5] = capabilities(
        &[],
        &[GeneralFactRequirement {
            fact: GeneralFact::DeviceIpv4,
            access: GeneralFactAccess::Optional,
            precision: Some(GeneralPrecision::Exact),
        }],
        false,
        false,
    );

    fn mask(_settings: Option<&SettingsMap>) -> Box<dyn GeneralModule + '_> {
        create_general_with_program(FakeGeneralProgram {
            processed: ProcessedProgram::Exclude {
                when: Predicate::Always,
                original_index: 0,
            },
            ..FakeGeneralProgram::default()
        })
    }

    fn writer(_settings: Option<&SettingsMap>) -> Box<dyn GeneralModule + '_> {
        create_general_with_program(FakeGeneralProgram {
            processed: ProcessedProgram::BlockReceiverNames,
            ..FakeGeneralProgram::default()
        })
    }

    fn receiver_writer(_settings: Option<&SettingsMap>) -> Box<dyn GeneralModule + '_> {
        create_general_with_program(FakeGeneralProgram {
            receiver: ReceiverProgram::BlockReceiverName,
            ..FakeGeneralProgram::default()
        })
    }

    fn response(_settings: Option<&SettingsMap>) -> Box<dyn GeneralModule + '_> {
        create_general_with_program(FakeGeneralProgram {
            raw_response: SelectionProgram::Exclude(7),
            aggregate: SelectionProgram::Keep(11),
            final_selected: Some(1),
            ..FakeGeneralProgram::default()
        })
    }

    fn forbidden(_settings: Option<&SettingsMap>) -> Box<dyn GeneralModule + '_> {
        create_general_with_program(FakeGeneralProgram {
            forbid_construction: true,
            ..FakeGeneralProgram::default()
        })
    }

    fn final_failure(_settings: Option<&SettingsMap>) -> Box<dyn GeneralModule + '_> {
        create_general_with_program(FakeGeneralProgram {
            final_selected: Some(2),
            ..FakeGeneralProgram::default()
        })
    }

    fn precise(_settings: Option<&SettingsMap>) -> Box<dyn GeneralModule + '_> {
        create_general_with_program(FakeGeneralProgram {
            receiver: ReceiverProgram::Reject {
                when: Predicate::PresentWithPrecision(GeneralFact::DeviceIpv4, Precision::Exact),
            },
            ..FakeGeneralProgram::default()
        })
    }

    fn reject(_settings: Option<&SettingsMap>) -> Box<dyn GeneralModule + '_> {
        create_general_with_program(FakeGeneralProgram {
            processed: ProcessedProgram::Reject {
                when: Predicate::Always,
            },
            ..FakeGeneralProgram::default()
        })
    }

    fn ignored_invalid(
        _facts: &ProcessedFacts<'_>,
        actions: &mut dyn ProcessedActions,
    ) -> Result<AuctionDecision, GeneralError> {
        actions.add_blocking(
            auctioneer_provider::general::BlockingAddition::AdvertiserDomains(&[
                "fake_valid.example",
            ]),
        )?;
        let _ignored: Result<(), GeneralError> = actions.add_blocking(
            auctioneer_provider::general::BlockingAddition::BannerTypes {
                impression_index: usize::MAX,
                values: &[1],
            },
        );
        Ok(AuctionDecision::Continue)
    }

    fn tainted(_settings: Option<&SettingsMap>) -> Box<dyn GeneralModule + '_> {
        Box::new(FakeGeneral {
            processed: Some(&ignored_invalid),
            ..FakeGeneral::default()
        })
    }

    static OWNERS: [GeneralRegistration; 10] = [
        GeneralRegistration {
            key: "fake_driver_mask",
            resource_contract: "fake_driver",
            stages: &MASK,
            factory: mask,
        },
        GeneralRegistration {
            key: "fake_driver_writer",
            resource_contract: "fake_driver",
            stages: &WRITER,
            factory: writer,
        },
        GeneralRegistration {
            key: "fake_driver_response",
            resource_contract: "fake_driver",
            stages: &PLAIN,
            factory: response,
        },
        GeneralRegistration {
            key: "fake_driver_forbidden",
            resource_contract: "fake_driver",
            stages: &PLAIN,
            factory: forbidden,
        },
        GeneralRegistration {
            key: "fake_driver_required",
            resource_contract: "fake_driver",
            stages: &REQUIRED,
            factory: forbidden,
        },
        GeneralRegistration {
            key: "fake_driver_final",
            resource_contract: "fake_driver",
            stages: &PLAIN,
            factory: final_failure,
        },
        GeneralRegistration {
            key: "fake_driver_precise",
            resource_contract: "fake_driver",
            stages: &PRECISE,
            factory: precise,
        },
        GeneralRegistration {
            key: "fake_driver_receiver",
            resource_contract: "fake_driver",
            stages: &RECEIVER_WRITER,
            factory: receiver_writer,
        },
        GeneralRegistration {
            key: "fake_driver_tainted",
            resource_contract: "fake_driver",
            stages: &WRITER,
            factory: tainted,
        },
        GeneralRegistration {
            key: "fake_driver_reject",
            resource_contract: "fake_driver",
            stages: &PLAIN,
            factory: reject,
        },
    ];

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

    fn timing() -> ModuleRequestTiming {
        ModuleRequestTiming {
            minimum_bidder_window_ms: 17,
            construction_allowance_ms: 29,
        }
    }

    fn future(clock: &FakeClock) -> MonotonicInstant {
        clock
            .now_monotonic()
            .checked_add(Duration::from_millis(
                u64::try_from(
                    auctioneer_config_data::product_host_default()
                        .resource_limits
                        .default_tmax_ms,
                )
                .expect("fixture default tmax must be nonnegative"),
            ))
            .unwrap()
    }

    fn driver<'run>(
        checked: &'run GeneralPlan,
        clock: &'run FakeClock,
    ) -> GeneralExecution<'run, 'static> {
        component_driver(
            checked,
            clock,
            future(clock),
            false,
            construct_instances(
                checked,
                &[],
                None,
                Vec::with_capacity(general_population(checked).unwrap()),
            )
            .unwrap(),
        )
    }

    fn ready_driver<'run>(
        checked: &'run GeneralPlan,
        clock: &'run FakeClock,
        deadline: MonotonicInstant,
    ) -> GeneralExecution<'run, 'static> {
        component_driver(
            checked,
            clock,
            deadline,
            true,
            construct_instances(
                checked,
                &[],
                None,
                Vec::with_capacity(general_population(checked).unwrap()),
            )
            .unwrap(),
        )
    }

    // These are stage-component hypotheses, not a token, profile or storage qualification.
    fn component_driver<'run>(
        checked: &'run GeneralPlan,
        clock: &'run FakeClock,
        deadline: MonotonicInstant,
        ready: bool,
        instances: GeneralInstances<'run>,
    ) -> GeneralExecution<'run, 'static> {
        let privacy = PrivacyContext::allow_all_no_scrub();
        let mut disclosures: Vec<(&'static GeneralRegistration, GeneralDisclosure)> = Vec::new();
        if ready {
            for owner in plan_entries(checked) {
                if disclosures.iter().any(|(existing, _)| {
                    std::ptr::eq(std::ptr::from_ref(*existing), std::ptr::from_ref(owner))
                }) {
                    continue;
                }
                let GeneralDecision::Run(grant) = privacy
                    .general_decision(owner.key, Some(allowed()))
                    .unwrap()
                else {
                    panic!("permissive component control must allow General");
                };
                disclosures.push((owner, grant));
            }
        }
        let costs = crate::scrub::construction_costs();
        GeneralExecution {
            _plan: checked,
            _settings: None,
            _clock: clock,
            _deadline: AuctionDeadline {
                deadline_at: deadline,
                source: TmaxSource::HostDefault,
            },
            _request_timing: Some(timing()),
            _keep_bits: IpKeepBits { v4: 24, v6: 56 },
            limits: RequestConstructionLimits {
                max_nodes: u64::MAX,
                max_serialized_bytes: u64::MAX,
                reusable_scratch_bytes: costs.reusable_scratch_bytes,
                retained_per_scope_bytes: costs.retained_per_scope_bytes,
            },
            projection: ProjectionBinding::ComponentControl,
            _maximum_sync_duration: Duration::from_millis(17),
            _instances: instances,
            _disclosures: disclosures,
            _initialized: ready,
        }
    }

    fn request() -> BidRequest {
        serde_json::from_value(json!({
            "id": "fake_driver_request", "user": {"id": "fake_user"},
            "device": {"ip": "203.0.113.77"},
            "imp": [{"id": "fake_imp", "banner": {"w": 300_i32, "h": 250_i32}}]
        }))
        .unwrap()
    }

    fn receiver() -> ReceiverFacts<'static> {
        ReceiverFacts {
            original_index: 3,
            requested: "fake_first",
            canonical: "fake_bidder",
        }
    }

    fn entries() -> [RequestedEntryFacts<'static>; 2] {
        [
            RequestedEntryFacts {
                original_index: 0,
                receiver: receiver(),
                impression_index: 0,
            },
            RequestedEntryFacts {
                original_index: 1,
                receiver: ReceiverFacts {
                    original_index: 8,
                    requested: "fake_second",
                    canonical: "fake_bidder",
                },
                impression_index: 0,
            },
        ]
    }

    fn bid(id: &str) -> TypedBid {
        TypedBid {
            bid: serde_json::from_value(json!({
                "id": id, "impid": "fake_imp", "price": 1.5_f64,
                "adomain": ["advertiser.example"], "cat": ["IAB1"],
                "cattax": 1_i64, "attr": [1_i64]
            }))
            .unwrap(),
            media_type: MediaType::Banner,
            source_seat: None,
        }
    }

    fn scoped(original_index: usize, input: &TypedBid) -> ScopedBid<'_> {
        ScopedBid {
            original_index,
            receiver: receiver(),
            impression_index: 0,
            bid: input,
        }
    }

    fn disclosure(geo: GeoMode) -> Disclosure {
        Disclosure {
            deny_ids: false,
            geo,
            deny_user_fpd: false,
            deny_tid: false,
            ip_keep_bits: IpKeepBits { v4: 24, v6: 56 },
        }
    }

    fn allowed() -> HostRestrictions {
        HostRestrictions {
            allow_fetch: true,
            allow_ids: true,
            allow_precise_geo: true,
            allow_user_fpd: true,
            allow_tid: true,
        }
    }

    #[derive(Default)]
    struct Host {
        denied: Option<&'static str>,
        missing: Option<&'static str>,
        forbid_query: bool,
    }

    impl HostRestrictionSource for Host {
        fn restrictions(&self, _requested: &str, _canonical: &str) -> HostRestrictions {
            allowed()
        }
        fn module_restrictions(&self, component: Component<'_>) -> Option<HostRestrictions> {
            assert!(!self.forbid_query, "fake_driver_forbidden_host_query");
            let Component::General(name) = component else {
                return None;
            };
            if self.missing == Some(name) {
                return None;
            }
            let mut answer = allowed();
            answer.allow_fetch = self.denied != Some(name);
            Some(answer)
        }
    }

    fn warning(
        warnings: &[GeneralWarning],
        owner: &str,
        stage: GeneralStage,
        kind: GeneralWarningKind,
    ) {
        let [actual] = warnings else {
            panic!("exactly one fixed driver warning expected");
        };
        assert_eq!(actual.owner, owner);
        assert_eq!(actual.stage, stage);
        assert_eq!(actual.kind, kind);
    }

    // Deliberately inert matcher inputs: never validated or installed as a profile.
    fn refusal_envelope() -> ModuleResourceEnvelope {
        ModuleResourceEnvelope {
            limits: ResolvedIsolateLimits {
                isolate_total_bytes: 0,
                baseline_bytes: 0,
                inbound_request_bytes: 0,
                inbound_parse_factor: 0,
                max_outbound_request_bytes: 0,
                max_outbound_raw_bytes: 0,
                max_transport_bytes: 0,
                max_decoded_bytes: 0,
                response_parse_factor: 0,
                response_node_peak_bytes: 0,
                final_response_bytes: 0,
                egress_permits: 0,
                response_write_deadline_ms: 0,
                guest_decoder_bound_bytes: 0,
                aux_route_permits: 0,
                aux_route_peak_bytes: 0,
                max_brotli_wbits: 0,
                max_brotli_layers: 0,
                gvl_cache_entries: 0,
                gvl_parsed_bytes: 0,
                max_bidders_per_auction: 0,
                max_outbound_requests: 0,
                max_concurrent_auctions: 0,
                max_active_body_streams: 0,
                max_runtime_config_bytes: 0,
                max_runtime_config_blob_bytes: 0,
                max_parsed_nodes: 0,
                max_copied_header_bytes: 0,
                max_admitted_header_bytes: 0,
                max_admitted_header_count: 0,
                max_impressions_per_auction: 0,
                max_config_json_nodes: 0,
                terminal_response_permits: 0,
                refusal_body_bytes: 0,
                transmit_state_bytes: 0,
            },
            target: TargetPlatformConstants {
                platform_concurrent_ceiling: 0,
                header_entry_overhead_bytes: 0,
                parser_header_ceiling_bytes: 0,
                parser_header_knob_bytes: 0,
                max_request_target_bytes: 0,
                h1_max_buf_size_bytes: 0,
                h1_max_headers: 0,
                parser_max_header_entries: 0,
                pseudoheader_allowance_bytes: 0,
                parser_transient_bytes: 0,
                egress_handoff_factor: 0,
            },
            outbound_meta_bytes: 0,
            construction_costs: RequestConstructionCosts::default(),
            product_default_bytes: 0,
            maximum_sync_duration: Duration::from_micros(37),
            maximum_stack_bytes: 41,
        }
    }

    // A one-byte matching record is only a refusal oracle, never a storage bound.
    fn constructor_refusal_resources() -> QualifiedModuleResources {
        let requirement = CatalogRequirement {
            source_sha256: [1; 32],
            qualification_sha256: [2; 32],
        };
        let catalog = CatalogRequirements {
            build: CatalogBuildIdentity {
                target_abi: "fake-driver-refusal-matcher",
                features_sha256: [3; 32],
                toolchain_sha256: [4; 32],
                lock_sha256: [5; 32],
            },
            metadata: requirement,
            validators: requirement,
            registry: requirement,
            context: requirement,
        };
        let storage = [CatalogStorage {
            identity: [6; 32],
            costs: CatalogResourceCosts {
                context_per_auction_bytes: 1,
                ..CatalogResourceCosts::UNCHANGED
            },
        }];
        let records = [
            (CatalogOwner::Metadata, &[][..]),
            (CatalogOwner::Validators, &[][..]),
            (CatalogOwner::Registry, &[][..]),
            (CatalogOwner::Context, &storage[..]),
        ]
        .map(|(owner, storage)| QualifiedCatalogContribution {
            owner,
            build: catalog.build,
            source_sha256: requirement.source_sha256,
            qualification_sha256: requirement.qualification_sha256,
            storage,
        });
        let domain = ModuleApplicabilityDomain {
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
        };
        let envelope = refusal_envelope();
        QualifiedModuleResources::try_new(
            &ModuleResourceRequirements {
                catalog,
                contracts: &[],
                envelope,
                domain,
                post_egress_peak_bytes: None,
            },
            Some(&ModuleResourceRecord {
                catalog: &records,
                contracts: &[],
                envelope,
                domain,
                post_egress_peak_bytes: None,
            }),
        )
        .unwrap()
    }

    #[test]
    fn driver_constructor_refuses_insufficient_projection_receipt() {
        let checked = plan([&[], &[], &[], &[], &[]]);
        let resources = constructor_refusal_resources();
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let control = driver(&checked, &clock);
        let budget = AuctionBudget::new(0);
        let receipt = budget.try_reserve(ChargeKind::Projection, 0).unwrap();
        assert_eq!(resources.catalog_costs().context_per_auction_bytes, 1);
        assert_eq!(receipt.kind(), ChargeKind::Projection);
        assert_eq!(budget.in_use(), 0);
        let result = GeneralExecution::new(GeneralExecutionInput {
            plan: &checked,
            resources: &resources,
            settings: None,
            clock: &clock,
            deadline: AuctionDeadline {
                deadline_at: future(&clock),
                source: TmaxSource::HostDefault,
            },
            request_timing: Some(timing()),
            keep_bits: IpKeepBits { v4: 24, v6: 56 },
            limits: control.limits,
            projection_receipt: &receipt,
        });
        assert_eq!(
            result.err(),
            Some(GeneralExecutionError::CapacityUnavailable)
        );
        assert_eq!(budget.in_use(), 0);
    }

    #[test]
    fn driver_processed_composes_order_and_fixed_writer_roster() {
        let checked = plan([&[0, 1], &[], &[], &[], &[]]);
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let mut lazy = construct_instances(&checked, &[], None, Vec::with_capacity(1)).unwrap();
        let inserted = std::ptr::from_ref(lazy.ensure(&checked, &OWNERS[0], None).unwrap());
        let reused = std::ptr::from_ref(lazy.ensure(&checked, &OWNERS[0], None).unwrap());
        assert!(std::ptr::eq(inserted, reused));
        let mut execution = driver(&checked, &clock);
        let mut input = request();
        let roster = entries();
        assert!(input.other.get("badv").is_none());
        assert_eq!(roster.len(), 2);
        let outcome = execution
            .processed(
                &mut input,
                &roster,
                &PrivacyContext::allow_all_no_scrub(),
                &Host::default(),
            )
            .unwrap();
        assert_eq!(outcome.decision, ProcessedDecision::Continue);
        assert_eq!(outcome.keep, [false, true]);
        warning(
            &outcome.warnings,
            "fake_driver_mask",
            GeneralStage::ProcessedAuctionRequest,
            GeneralWarningKind::PreDispatchDrop,
        );
        let [drop_warning] = outcome.warnings.as_slice() else {
            panic!("one dropped receiver expected");
        };
        assert_eq!(drop_warning.receiver_index, Some(3));
        assert_eq!(input.other["badv"], json!(["fake_first", "fake_second"]));
        assert_eq!(input.imp.len(), 1);
        assert_eq!(input.imp[0].id, "fake_imp");
        let rejecting_plan = plan([&[9], &[], &[], &[], &[]]);
        let mut rejecting_driver = driver(&rejecting_plan, &clock);
        let rejected = rejecting_driver
            .processed(
                &mut input,
                &roster,
                &PrivacyContext::allow_all_no_scrub(),
                &Host::default(),
            )
            .unwrap();
        assert_eq!(rejected.decision, ProcessedDecision::RejectAuction);
    }

    #[test]
    fn driver_receiver_commits_its_closed_blocking_change() {
        let checked = plan([&[], &[7], &[], &[], &[]]);
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let mut execution = ready_driver(&checked, &clock, future(&clock));
        let mut input = request();
        assert!(input.other.get("badv").is_none());
        let outcome = execution
            .receiver(&mut input, receiver(), &[0], disclosure(GeoMode::Pass))
            .unwrap();
        assert_eq!(outcome.decision, ReceiverDecision::Continue);
        assert_eq!(input.other["badv"], json!(["fake_first"]));
        assert!(outcome.warnings.is_empty());
    }

    #[test]
    fn driver_response_stages_keep_original_indices_after_network_cutoff() {
        let checked = plan([&[], &[], &[2], &[2], &[2]]);
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let mut execution = ready_driver(&checked, &clock, clock.now_monotonic());
        let bids = [bid("fake_seven"), bid("fake_two"), bid("fake_eleven")];
        assert_eq!(bids.len(), 3);
        let original = scoped(7, &bids[0]);
        assert_eq!(original.original_index, 7);
        assert_eq!(original.receiver.original_index, 3);
        assert_eq!(original.impression_index, 0);
        assert!(std::ptr::eq(original.bid, &bids[0]));
        let raw = execution
            .raw(
                receiver(),
                &[original, scoped(2, &bids[1]), scoped(11, &bids[2])],
            )
            .unwrap();
        assert_eq!(raw.keep, [false, true, true]);
        assert!(raw.warnings.is_empty());
        let aggregate = execution
            .aggregate(&[scoped(2, &bids[1]), scoped(11, &bids[2])])
            .unwrap();
        assert_eq!(aggregate.keep, [false, true]);
        assert!(aggregate.warnings.is_empty());
        let final_outcome = execution.final_response(&[scoped(11, &bids[2])]).unwrap();
        assert!(final_outcome.warnings.is_empty());
    }

    #[test]
    fn driver_final_observer_failure_cannot_veto_or_change_the_result() {
        let checked = plan([&[], &[], &[], &[], &[5]]);
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let mut execution = ready_driver(&checked, &clock, clock.now_monotonic());
        let selected = bid("fake_selected");
        let before = serde_json::to_value(&selected.bid).unwrap();
        let outcome = execution.final_response(&[scoped(11, &selected)]).unwrap();
        warning(
            &outcome.warnings,
            "fake_driver_final",
            GeneralStage::AuctionResponse,
            GeneralWarningKind::CallbackFailed,
        );
        assert_eq!(serde_json::to_value(&selected.bid).unwrap(), before);
    }

    #[test]
    fn driver_missing_host_answer_precedes_denied_skip_and_factory() {
        let checked = plan([&[3, 4], &[], &[], &[], &[]]);
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let mut execution = driver(&checked, &clock);
        let mut input = request();
        let before = serde_json::to_value(&input).unwrap();
        let host = Host {
            denied: Some("fake_driver_forbidden"),
            missing: Some("fake_driver_required"),
            ..Host::default()
        };
        let outcome = execution
            .processed(
                &mut input,
                &entries(),
                &PrivacyContext::allow_all_no_scrub(),
                &host,
            )
            .unwrap();
        assert_eq!(outcome.decision, ProcessedDecision::HostUnavailable);
        warning(
            &outcome.warnings,
            "fake_driver_required",
            GeneralStage::ProcessedAuctionRequest,
            GeneralWarningKind::HostUnavailable,
        );
        assert_eq!(serde_json::to_value(&input).unwrap(), before);
        let denied_plan = plan([&[3], &[], &[], &[], &[]]);
        let mut denied_driver = driver(&denied_plan, &clock);
        let skipped = denied_driver
            .processed(
                &mut input,
                &entries(),
                &PrivacyContext::allow_all_no_scrub(),
                &Host {
                    denied: Some("fake_driver_forbidden"),
                    ..Host::default()
                },
            )
            .unwrap();
        assert_eq!(skipped.decision, ProcessedDecision::Continue);
        assert_eq!(skipped.keep, [true, true]);
        warning(
            &skipped.warnings,
            "fake_driver_forbidden",
            GeneralStage::ProcessedAuctionRequest,
            GeneralWarningKind::HostExecutionDenied,
        );
        assert_eq!(serde_json::to_value(&input).unwrap(), before);
    }

    #[test]
    fn driver_required_fact_skip_is_factory_free() {
        let checked = plan([&[4], &[], &[], &[], &[]]);
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let mut execution = driver(&checked, &clock);
        let mut input = request();
        input.user = None;
        assert!(input.user.is_none());
        let outcome = execution
            .processed(
                &mut input,
                &entries(),
                &PrivacyContext::allow_all_no_scrub(),
                &Host::default(),
            )
            .unwrap();
        assert_eq!(outcome.decision, ProcessedDecision::Continue);
        assert_eq!(outcome.keep, [true, true]);
        warning(
            &outcome.warnings,
            "fake_driver_required",
            GeneralStage::ProcessedAuctionRequest,
            GeneralWarningKind::RequiredFactsUnavailable,
        );
    }

    #[test]
    fn driver_original_expiry_precedes_host_queries_and_factories() {
        let checked = plan([&[3], &[], &[], &[], &[]]);
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let instances = construct_instances(&checked, &[], None, Vec::with_capacity(1)).unwrap();
        let mut execution =
            component_driver(&checked, &clock, clock.now_monotonic(), false, instances);
        let mut input = request();
        let before = serde_json::to_value(&input).unwrap();
        assert_eq!(
            execution.processed(
                &mut input,
                &entries(),
                &PrivacyContext::allow_all_no_scrub(),
                &Host {
                    forbid_query: true,
                    ..Host::default()
                }
            ),
            Err(GeneralExecutionError::Expired)
        );
        assert_eq!(serde_json::to_value(&input).unwrap(), before);
    }

    #[test]
    fn driver_request_window_refuses_before_factory() {
        let checked = plan([&[3], &[], &[], &[], &[]]);
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let requested = timing();
        let reserves = Duration::from_millis(requested.minimum_bidder_window_ms)
            .checked_add(Duration::from_millis(requested.construction_allowance_ms))
            .unwrap();
        let deadline = clock.now_monotonic().checked_add(reserves).unwrap();
        let instances = construct_instances(&checked, &[], None, Vec::with_capacity(1)).unwrap();
        let mut execution = component_driver(&checked, &clock, deadline, false, instances);
        let mut input = request();
        assert_eq!(
            execution.processed(
                &mut input,
                &entries(),
                &PrivacyContext::allow_all_no_scrub(),
                &Host::default()
            ),
            Err(GeneralExecutionError::WindowUnavailable)
        );
    }

    #[test]
    fn driver_post_callback_work_limit_discards_the_staged_mask() {
        let checked = plan([&[], &[], &[2], &[], &[]]);
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let hook = |_facts: &RawResponseFacts<'_>, actions: &mut dyn RawResponseActions| {
            actions.exclude(&[7])?;
            clock.advance(Duration::from_millis(29));
            Ok(())
        };
        let instances = GeneralInstances::component_control(
            &OWNERS[2],
            Box::new(FakeGeneral {
                raw_response: Some(&hook),
                ..FakeGeneral::default()
            }),
        );
        let mut execution =
            component_driver(&checked, &clock, clock.now_monotonic(), true, instances);
        let input = bid("fake_retained");
        let outcome = execution.raw(receiver(), &[scoped(7, &input)]).unwrap();
        assert_eq!(outcome.keep, [true]);
        warning(
            &outcome.warnings,
            "fake_driver_response",
            GeneralStage::RawBidderResponse,
            GeneralWarningKind::WorkLimitExceeded,
        );
    }

    #[test]
    fn driver_ignored_invalid_action_discards_an_earlier_valid_change() {
        let checked = plan([&[8], &[], &[], &[], &[]]);
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let mut execution = driver(&checked, &clock);
        let mut input = request();
        let before = serde_json::to_value(&input).unwrap();
        assert!(input.other.get("badv").is_none());
        let outcome = execution
            .processed(
                &mut input,
                &entries(),
                &PrivacyContext::allow_all_no_scrub(),
                &Host::default(),
            )
            .unwrap();
        assert_eq!(outcome.keep, [true, true]);
        warning(
            &outcome.warnings,
            "fake_driver_tainted",
            GeneralStage::ProcessedAuctionRequest,
            GeneralWarningKind::InvalidAction,
        );
        assert_eq!(serde_json::to_value(&input).unwrap(), before);
    }

    #[test]
    fn driver_malformed_candidate_metadata_is_an_outer_setup_failure() {
        let checked = plan([&[], &[], &[2], &[], &[]]);
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let mut execution = ready_driver(&checked, &clock, future(&clock));
        let mut input = bid("fake_invalid_attribute");
        input.bid.other.insert("attr".into(), json!([u64::MAX]));
        assert_eq!(input.bid.other["attr"], json!([u64::MAX]));
        assert_eq!(
            execution.raw(receiver(), &[scoped(7, &input)]),
            Err(GeneralExecutionError::InvalidInput)
        );
    }

    #[test]
    fn driver_receiver_cannot_widen_supplied_protected_precision() {
        let checked = plan([&[], &[6], &[], &[], &[]]);
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let mut execution = ready_driver(&checked, &clock, future(&clock));
        let mut input = request();
        let before = serde_json::to_value(&input).unwrap();
        assert_eq!(
            execution
                .receiver(&mut input, receiver(), &[0], disclosure(GeoMode::Coarsen))
                .unwrap()
                .decision,
            ReceiverDecision::Continue
        );
        assert_eq!(serde_json::to_value(&input).unwrap(), before);
        assert_eq!(
            execution
                .receiver(&mut input, receiver(), &[0], disclosure(GeoMode::Pass))
                .unwrap()
                .decision,
            ReceiverDecision::RejectReceiver
        );
        assert_eq!(serde_json::to_value(&input).unwrap(), before);
    }
}
