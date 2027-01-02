//! One request's ordered General driver; resource admission belongs to its caller.

use super::blocking::{
    Commit, ImpressionSlot, RequestOutcome, processed_request, receiver_request,
};
use super::impression::{ImpressionBacking, impression_facts};
use super::instances::{GeneralInstance, GeneralInstances, construct_instances};
use super::root::{RootBacking, root_blocks};
use super::selection::{
    ObservationOutcome, ResponseOutcome, aggregate_response, observe_final, raw_response,
};
use super::view::{ScopedImpression, ViewInput, build_data};
use crate::context::RequestConstructionLimits;
use crate::fanout::AuctionDeadline;
use crate::module_timing::{ModuleTimingError, request_stage_cutoff};
use crate::scrub::decision::Disclosure;
#[cfg(any(test, feature = "test-support"))]
use crate::test_support::general_faults;
use auctioneer_config_data::modules::{GeneralStage, ModuleRequestTiming};
use auctioneer_config_data::types::IpKeepBits;
use auctioneer_openrtb::types::bid_request::BidRequest;
use auctioneer_privacy::module_decision::{DerivedReadSet, GeneralDecision, GeneralDisclosure};
use auctioneer_privacy::{Component, HostRestrictionSource, HostRestrictions, PrivacyContext};
use auctioneer_provider::TypedBid;
use auctioneer_provider::general::{
    AggregateFacts, AttributeBlocks, AuctionDecision, BannerBlocks, BidderFacts, BlockingField,
    CandidateFacts, FinalFacts, GeneralError, GeneralPlan, GeneralRegistration, GeneralSelection,
    GeneralStageRegistration, ImpressionFacts, ImpressionTid, OwnBlockingState, ProcessedFacts,
    RawResponseFacts, ReceiverDecision, ReceiverFacts, RequestedEntryFacts, RootBlocks,
};
use auctioneer_provider::module_resources::QualifiedModuleResources;
use auctioneer_provider::module_settings::general::SettingsMap;
use auctioneer_runtime::{
    ChargeKind, Clock, MonotonicInstant, Reservation, checked_allocation_capacity,
};
use serde_json::{Map, Value};
use std::cell::Cell;
use std::ptr;
use std::sync::Arc;
use std::time::Duration;

/// All references borrow external engine owners, never another field of this input.
/// The caller has matched the complete profile/demand and funded Context overlap.
#[derive(Clone, Copy)]
pub(crate) struct GeneralExecutionInput<'run, 'budget> {
    pub plan: &'run GeneralPlan,
    pub resources: &'run QualifiedModuleResources,
    pub settings: Option<&'run SettingsMap>,
    pub clock: &'run dyn Clock,
    pub deadline: AuctionDeadline,
    pub request_timing: Option<ModuleRequestTiming>,
    pub keep_bits: IpKeepBits,
    pub limits: RequestConstructionLimits,
    pub receiver_limits: RequestConstructionLimits,
    pub projection_receipt: &'run Reservation<'budget>,
}

/// Stable attribution supplied by the engine before any response filtering.
pub(crate) struct ScopedBid<'bid> {
    pub original_index: usize,
    pub receiver: ReceiverFacts<'bid>,
    pub impression_index: usize,
    pub bid: &'bid TypedBid,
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

impl From<GeneralError> for GeneralExecutionError {
    fn from(error: GeneralError) -> Self {
        match error {
            GeneralError::CapacityUnavailable => Self::CapacityUnavailable,
            GeneralError::UnsupportedStage
            | GeneralError::MissingRequiredFact
            | GeneralError::InvalidAction
            | GeneralError::TaxonomyConflict => Self::InvalidInput,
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
    pub owner: &'static str,
    pub stage: GeneralStage,
    pub receiver_index: Option<usize>,
    pub kind: GeneralWarningKind,
    // Retain every wire warning; only the first owner/stage/reason emits a log.
    pub emit_diagnostic: bool,
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) struct ProcessedOutcome {
    pub decision: ProcessedDecision,
    pub keep: Vec<bool>,
    pub warnings: Vec<GeneralWarning>,
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) struct ReceiverOutcome {
    pub decision: ReceiverDecision,
    pub warnings: Vec<GeneralWarning>,
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) struct SelectionOutcome {
    pub keep: Vec<bool>,
    pub warnings: Vec<GeneralWarning>,
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) struct FinalOutcome {
    pub warnings: Vec<GeneralWarning>,
}

/// Only external settings may be borrowed by retained instances. Stage facts,
/// reference slots and prospective requests remain call-local engine owners.
pub(crate) struct GeneralExecution<'run, 'budget> {
    plan: &'run GeneralPlan,
    settings: Option<&'run SettingsMap>,
    clock: &'run dyn Clock,
    deadline: AuctionDeadline,
    request_timing: Option<ModuleRequestTiming>,
    keep_bits: IpKeepBits,
    limits: RequestConstructionLimits,
    receiver_limits: RequestConstructionLimits,
    projection: ProjectionBinding<'run, 'budget>,
    maximum_sync_duration: Duration,
    instances: GeneralInstances<'run>,
    // Five stages times four diagnostic reasons fit in each granted owner's word.
    disclosures: Vec<(&'static GeneralRegistration, GeneralDisclosure, Cell<u32>)>,
    engine_diagnostics: Cell<u8>,
    initialized: bool,
    blocking: Vec<RetainedBlocking>,
    pending_processed: Option<ProcessedOutcome>,
    pending_receiver: Option<ReceiverOutcome>,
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
            plan: input.plan,
            settings: input.settings,
            clock: input.clock,
            deadline: input.deadline,
            request_timing: input.request_timing,
            keep_bits: input.keep_bits,
            limits: input.limits,
            receiver_limits: input.receiver_limits,
            projection: ProjectionBinding::Qualified {
                receipt: input.projection_receipt,
                context_bytes,
            },
            maximum_sync_duration: input.resources.envelope().maximum_sync_duration,
            instances,
            disclosures: Vec::with_capacity(capacity),
            engine_diagnostics: Cell::new(0),
            initialized: false,
            blocking: Vec::new(),
            pending_processed: None,
            pending_receiver: None,
        })
    }

    pub(crate) fn processed(
        &mut self,
        request: &mut BidRequest,
        entries: &[RequestedEntryFacts<'_>],
        privacy: &PrivacyContext,
        host: &dyn HostRestrictionSource,
    ) -> Result<ProcessedOutcome, GeneralExecutionError> {
        self.pending_processed = None;
        if self.clock.now_monotonic() >= self.deadline.deadline_at {
            return Err(GeneralExecutionError::Expired);
        }
        let mut warnings = Vec::new();
        if let Some(owner) = self.initialize(privacy, host, &mut warnings)? {
            add_warning(
                &mut warnings,
                owner,
                GeneralStage::ProcessedAuctionRequest,
                None,
                GeneralWarningKind::HostUnavailable,
            )?;
            return Ok(ProcessedOutcome {
                decision: ProcessedDecision::HostUnavailable,
                keep: identity(entries.len())?,
                warnings,
            });
        }
        if ![
            GeneralStage::ProcessedAuctionRequest,
            GeneralStage::BidderRequest,
        ]
        .iter()
        .any(|stage| {
            self.plan
                .for_stage(*stage)
                .iter()
                .any(|owner| self.grant(owner).is_some())
        }) {
            return Ok(ProcessedOutcome {
                decision: ProcessedDecision::Continue,
                keep: identity(entries.len())?,
                warnings,
            });
        }
        self.request_fence()?;
        #[cfg(any(test, feature = "test-support"))]
        if general_faults::should_refuse(GeneralStage::ProcessedAuctionRequest, None) {
            return Err(GeneralExecutionError::CapacityUnavailable);
        }
        self.check_request(request)?;
        validate_entries(request, entries)?;
        let mut outcome = ProcessedOutcome {
            decision: ProcessedDecision::Continue,
            keep: identity(entries.len())?,
            warnings,
        };
        if let Err(error) = self.processed_stages(request, entries, &mut outcome) {
            self.mark_diagnostics(&mut outcome.warnings);
            self.pending_processed = Some(outcome);
            return Err(error);
        }
        self.mark_diagnostics(&mut outcome.warnings);
        Ok(outcome)
    }

    /// Drain only on an error exit; successful calls return their outcome directly.
    pub(crate) fn take_processed_outcome(&mut self) -> Option<ProcessedOutcome> {
        self.pending_processed.take()
    }

    fn processed_stages(
        &mut self,
        request: &mut BidRequest,
        entries: &[RequestedEntryFacts<'_>],
        outcome: &mut ProcessedOutcome,
    ) -> Result<(), GeneralExecutionError> {
        let plan = self.plan;
        for &owner in plan.for_stage(GeneralStage::ProcessedAuctionRequest) {
            let Some(grant) = self.grant(owner) else {
                continue;
            };
            self.request_fence()?;
            let capability = stage_inputs(owner, GeneralStage::ProcessedAuctionRequest)?;
            let visible = visible_entries(entries, &outcome.keep, capability.may_add_blocking)?;
            let mut staged = copy_mask(&outcome.keep)?;
            let started = self.clock.now_monotonic();
            let invocation = self.invoke_processed(owner, request, &visible, &mut staged, grant);
            let within_work =
                self.request_finished(started, owner, GeneralStage::ProcessedAuctionRequest)?;
            if let Some(commit) = request_commit(
                invocation,
                within_work,
                owner,
                GeneralStage::ProcessedAuctionRequest,
                None,
                &mut outcome.warnings,
            )? {
                self.accept_processed(owner, commit, request, entries, outcome)?;
                if outcome.decision == ProcessedDecision::RejectAuction {
                    break;
                }
            }
        }
        Ok(())
    }

    pub(crate) fn receiver(
        &mut self,
        request: &mut BidRequest,
        receiver: &ReceiverFacts<'_>,
        original_impressions: &[usize],
        disclosure: Disclosure,
    ) -> Result<ReceiverOutcome, GeneralExecutionError> {
        self.pending_receiver = None;
        let now = self.clock.now_monotonic();
        if now >= self.deadline.deadline_at {
            return Err(GeneralExecutionError::Expired);
        }
        self.require_initialized()?;
        if !self
            .plan
            .for_stage(GeneralStage::BidderRequest)
            .iter()
            .any(|owner| self.grant(owner).is_some())
        {
            return Ok(ReceiverOutcome {
                decision: ReceiverDecision::Continue,
                warnings: Vec::new(),
            });
        }
        self.request_fence_at(now)?;
        #[cfg(any(test, feature = "test-support"))]
        if general_faults::should_refuse(GeneralStage::BidderRequest, Some(receiver.original_index))
        {
            return Err(GeneralExecutionError::CapacityUnavailable);
        }
        self.check_context()?;
        self.receiver_limits
            .ensure(request)
            .map_err(|_error| GeneralExecutionError::CapacityUnavailable)?;
        validate_impressions(request, original_impressions)?;
        let mut outcome = ReceiverOutcome {
            decision: ReceiverDecision::Continue,
            warnings: Vec::new(),
        };
        if let Err(error) = self.receiver_stages(
            request,
            receiver,
            original_impressions,
            disclosure,
            &mut outcome,
        ) {
            self.mark_diagnostics(&mut outcome.warnings);
            self.pending_receiver = Some(outcome);
            return Err(error);
        }
        self.mark_diagnostics(&mut outcome.warnings);
        Ok(outcome)
    }

    /// Earlier receiver commits and warnings survive a later engine refusal.
    pub(crate) fn take_receiver_outcome(&mut self) -> Option<ReceiverOutcome> {
        self.pending_receiver.take()
    }

    /// Declarations of eligible owners, including inactive stages and case-(c) skips.
    pub(crate) fn derived_reads(&self) -> DerivedReadSet {
        DerivedReadSet::from_requirements(
            self.disclosures
                .iter()
                .flat_map(|(owner, _, _)| owner.stages.iter())
                .flat_map(|stage| stage.facts.iter()),
        )
    }

    fn receiver_stages(
        &mut self,
        request: &mut BidRequest,
        receiver: &ReceiverFacts<'_>,
        original_impressions: &[usize],
        disclosure: Disclosure,
        outcome: &mut ReceiverOutcome,
    ) -> Result<(), GeneralExecutionError> {
        let plan = self.plan;
        for &owner in plan.for_stage(GeneralStage::BidderRequest) {
            let Some(grant) = self.grant(owner) else {
                continue;
            };
            self.request_fence()?;
            let started = self.clock.now_monotonic();
            let invocation = self.invoke_receiver(
                owner,
                request,
                receiver,
                original_impressions,
                grant,
                disclosure,
            );
            let within_work = self.request_finished(started, owner, GeneralStage::BidderRequest)?;
            if let Some(commit) = request_commit(
                invocation,
                within_work,
                owner,
                GeneralStage::BidderRequest,
                Some(receiver.original_index),
                &mut outcome.warnings,
            )? {
                self.accept_receiver(
                    owner,
                    receiver.original_index,
                    original_impressions,
                    commit,
                    request,
                    outcome,
                )?;
                if outcome.decision == ReceiverDecision::RejectReceiver {
                    break;
                }
            }
        }
        Ok(())
    }

    pub(crate) fn raw(
        &mut self,
        receiver: &ReceiverFacts<'_>,
        bids: &[ScopedBid<'_>],
    ) -> Result<SelectionOutcome, GeneralExecutionError> {
        self.select_responses(GeneralStage::RawBidderResponse, Some(receiver), bids)
    }

    pub(crate) fn aggregate(
        &mut self,
        bids: &[ScopedBid<'_>],
    ) -> Result<SelectionOutcome, GeneralExecutionError> {
        self.select_responses(GeneralStage::AllProcessedBidResponses, None, bids)
    }

    /// Release state as the engine narrows eligible/transport-entered receivers.
    pub(crate) fn retain_receivers(&mut self, mut retained: impl FnMut(usize) -> bool) {
        self.blocking.retain(|state| retained(state.receiver_index));
    }

    pub(crate) fn response_reader_active(&self) -> bool {
        [
            GeneralStage::RawBidderResponse,
            GeneralStage::AllProcessedBidResponses,
            GeneralStage::AuctionResponse,
        ]
        .iter()
        .any(|stage| {
            self.plan
                .for_stage(*stage)
                .iter()
                .any(|owner| self.grant(owner).is_some())
        })
    }

    pub(crate) fn final_response(
        &mut self,
        selected: &[ScopedBid<'_>],
    ) -> Result<FinalOutcome, GeneralExecutionError> {
        #[cfg(any(test, feature = "test-support"))]
        if general_faults::should_refuse(GeneralStage::AuctionResponse, None) {
            return Err(GeneralExecutionError::CapacityUnavailable);
        }
        self.check_context()?;
        self.require_initialized()?;
        if self
            .plan
            .for_stage(GeneralStage::AuctionResponse)
            .iter()
            .all(|owner| self.grant(owner).is_none())
        {
            return Ok(FinalOutcome {
                warnings: Vec::new(),
            });
        }
        let backing = candidate_backing(selected, None, false)?;
        let valid: Vec<_> = backing.iter().map(Option::is_some).collect();
        let selected_facts = candidates(selected, &backing, &valid)?;
        let mut warnings = Vec::new();
        let plan = self.plan;
        for &owner in plan.for_stage(GeneralStage::AuctionResponse) {
            if self.grant(owner).is_none() {
                continue;
            }
            let started = self.clock.now_monotonic();
            let module = self.instances.ensure(plan, owner, self.settings)?;
            let observed = observe_final(
                module,
                &FinalFacts {
                    selected: &selected_facts,
                },
            );
            let failure = if !self.work_finished(started)? {
                Some(GeneralWarningKind::WorkLimitExceeded)
            } else if let ObservationOutcome::Discarded(_) = observed {
                // Final observers have no staged actions to taint.
                Some(GeneralWarningKind::CallbackFailed)
            } else {
                None
            };
            if let Some(kind) = failure {
                add_warning(
                    &mut warnings,
                    owner,
                    GeneralStage::AuctionResponse,
                    None,
                    kind,
                )?;
            }
        }
        self.mark_diagnostics(&mut warnings);
        Ok(FinalOutcome { warnings })
    }

    fn initialize(
        &mut self,
        privacy: &PrivacyContext,
        host: &dyn HostRestrictionSource,
        warnings: &mut Vec<GeneralWarning>,
    ) -> Result<Option<&'static GeneralRegistration>, GeneralExecutionError> {
        if self.initialized {
            return Ok(None);
        }
        let mut answers: Vec<(&'static GeneralRegistration, Option<HostRestrictions>)> =
            slots(general_population(self.plan)?)?;
        for owner in plan_entries(self.plan) {
            if answers.iter().any(|(prior, _)| ptr::eq(*prior, owner)) {
                continue;
            }
            answers.push((
                owner,
                host.module_restrictions(Component::General(owner.key)),
            ));
        }
        if let Some((owner, _)) = answers.iter().find(|(_, answer)| answer.is_none()) {
            return Ok(Some(*owner));
        }
        let mut disclosures = slots(answers.len())?;
        for (owner, answer) in answers {
            match privacy
                .general_decision(owner.key, answer)
                .map_err(|_error| GeneralExecutionError::InvalidInput)?
            {
                GeneralDecision::Run(grant) => disclosures.push((owner, grant, Cell::new(0))),
                GeneralDecision::HostSkipped => {
                    add_warning(
                        warnings,
                        owner,
                        first_stage(self.plan, owner)?,
                        None,
                        GeneralWarningKind::HostExecutionDenied,
                    )?;
                }
            }
        }
        self.disclosures = disclosures;
        self.initialized = true;
        Ok(None)
    }

    fn accept_processed(
        &mut self,
        owner: &'static GeneralRegistration,
        commit: Commit<'_, AuctionDecision>,
        request: &mut BidRequest,
        entries: &[RequestedEntryFacts<'_>],
        outcome: &mut ProcessedOutcome,
    ) -> Result<(), GeneralExecutionError> {
        let accepted = committed_mask(commit.membership, outcome.keep.len())?;
        let retained =
            if commit.decision == AuctionDecision::Continue && self.retains_blocking(owner) {
                retained_processed(owner, &commit.request, entries, &accepted)?
            } else {
                Vec::new()
            };
        let mut warnings = Vec::new();
        record_drops(entries, &outcome.keep, &accepted, owner, &mut warnings)?;
        self.prepare_retention(&retained)?;
        let warning_count = outcome
            .warnings
            .len()
            .checked_add(warnings.len())
            .ok_or(GeneralError::CapacityUnavailable)?;
        reserve_slots(&mut outcome.warnings, warning_count)?;
        self.request_fence()?;
        // No fallible step remains after making the staged transaction visible.
        if commit.decision == AuctionDecision::RejectAuction {
            self.blocking.clear();
        } else {
            self.blocking.retain(|state| {
                let start = entries
                    .partition_point(|entry| entry.receiver.original_index < state.receiver_index);
                entries
                    .iter()
                    .zip(&accepted)
                    .skip(start)
                    .take_while(|(entry, _)| entry.receiver.original_index == state.receiver_index)
                    .any(|(_, keep)| *keep)
            });
        }
        self.commit_retention(retained);
        *request = commit.request;
        outcome.keep = accepted;
        outcome.warnings.extend(warnings);
        if commit.decision == AuctionDecision::RejectAuction {
            outcome.decision = ProcessedDecision::RejectAuction;
        }
        Ok(())
    }

    fn accept_receiver(
        &mut self,
        owner: &'static GeneralRegistration,
        receiver_index: usize,
        originals: &[usize],
        commit: Commit<'_, ReceiverDecision>,
        request: &mut BidRequest,
        outcome: &mut ReceiverOutcome,
    ) -> Result<(), GeneralExecutionError> {
        let retained =
            if commit.decision == ReceiverDecision::Continue && self.retains_blocking(owner) {
                let mut retained = slots(1)?;
                retained.push(RetainedBlocking::capture(
                    owner,
                    receiver_index,
                    OwnedRoot::capture(&commit.request, originals)?,
                    originals,
                )?);
                retained
            } else {
                Vec::new()
            };
        let mut warnings = Vec::new();
        if commit.decision == ReceiverDecision::RejectReceiver {
            add_warning(
                &mut warnings,
                owner,
                GeneralStage::BidderRequest,
                Some(receiver_index),
                GeneralWarningKind::PreDispatchDrop,
            )?;
        }
        self.prepare_retention(&retained)?;
        let warning_count = outcome
            .warnings
            .len()
            .checked_add(warnings.len())
            .ok_or(GeneralError::CapacityUnavailable)?;
        reserve_slots(&mut outcome.warnings, warning_count)?;
        self.request_fence()?;
        if commit.decision == ReceiverDecision::RejectReceiver {
            self.blocking
                .retain(|state| state.receiver_index != receiver_index);
        }
        self.commit_retention(retained);
        *request = commit.request;
        outcome.decision = commit.decision;
        outcome.warnings.extend(warnings);
        Ok(())
    }

    fn retains_blocking(&self, owner: &GeneralRegistration) -> bool {
        [
            GeneralStage::RawBidderResponse,
            GeneralStage::AllProcessedBidResponses,
        ]
        .into_iter()
        .any(|stage| {
            self.plan
                .for_stage(stage)
                .iter()
                .any(|entry| ptr::eq(*entry, owner))
        })
    }

    fn prepare_retention(&mut self, retained: &[RetainedBlocking]) -> Result<(), GeneralError> {
        let additional = retained
            .iter()
            .filter(|state| !self.blocking.iter().any(|prior| prior.same_key(state)))
            .count();
        let required = self
            .blocking
            .len()
            .checked_add(additional)
            .ok_or(GeneralError::CapacityUnavailable)?;
        reserve_slots(&mut self.blocking, required)
    }

    fn commit_retention(&mut self, retained: Vec<RetainedBlocking>) {
        for state in retained {
            if let Some(prior) = self
                .blocking
                .iter_mut()
                .find(|prior| prior.same_key(&state))
            {
                *prior = state;
            } else {
                self.blocking.push(state);
            }
        }
    }

    fn grant(&self, owner: &'static GeneralRegistration) -> Option<GeneralDisclosure> {
        self.disclosures
            .iter()
            .find_map(|(registered, grant, _)| ptr::eq(*registered, owner).then_some(*grant))
    }

    fn require_initialized(&self) -> Result<(), GeneralExecutionError> {
        if !self.initialized {
            return Err(GeneralExecutionError::Unavailable);
        }
        Ok(())
    }

    fn request_fence(&self) -> Result<(), GeneralExecutionError> {
        self.request_fence_at(self.clock.now_monotonic())
    }

    fn request_fence_at(&self, now: MonotonicInstant) -> Result<(), GeneralExecutionError> {
        request_window(
            self.plan,
            self.deadline.deadline_at,
            self.request_timing,
            now,
        )
    }

    pub(crate) fn record_engine_failure(&self, stage: GeneralStage) {
        let bit = 1_u8 << diagnostic_stage(stage);
        if self.engine_diagnostics.get() & bit == 0 {
            self.engine_diagnostics
                .set(self.engine_diagnostics.get() | bit);
            record_engine_failure(self.clock, self.deadline, stage);
        }
    }

    fn first_diagnostic(&self, owner: &str, stage: GeneralStage, kind: GeneralWarningKind) -> bool {
        let reason = match kind {
            GeneralWarningKind::RequiredFactsUnavailable => 0,
            GeneralWarningKind::CallbackFailed => 1,
            GeneralWarningKind::InvalidAction => 2,
            GeneralWarningKind::WorkLimitExceeded => 3,
            GeneralWarningKind::HostUnavailable
            | GeneralWarningKind::HostExecutionDenied
            | GeneralWarningKind::PreDispatchDrop => return false,
        };
        let Some((_, _, emitted)) = self
            .disclosures
            .iter()
            .find(|(entry, _, _)| entry.key == owner)
        else {
            return false;
        };
        let bit = 1_u32 << ((u32::from(diagnostic_stage(stage)) << 2_u32) | reason);
        let first = emitted.get() & bit == 0;
        emitted.set(emitted.get() | bit);
        first
    }

    fn mark_diagnostics(&self, warnings: &mut [GeneralWarning]) {
        let now = self.clock.now_monotonic();
        for warning in warnings {
            warning.emit_diagnostic = (diagnostic_stage(warning.stage) >= 2
                || now < self.deadline.deadline_at)
                && self.first_diagnostic(warning.owner, warning.stage, warning.kind);
        }
    }

    fn request_finished(
        &self,
        started: MonotonicInstant,
        owner: &'static GeneralRegistration,
        stage: GeneralStage,
    ) -> Result<bool, GeneralExecutionError> {
        let now = self.clock.now_monotonic();
        let within_work = self.within_work(started, now);
        let fence = self.request_fence_at(now);
        if now < self.deadline.deadline_at
            && fence.is_err()
            && within_work.as_ref().is_ok_and(|within| !within)
            && self.first_diagnostic(owner.key, stage, GeneralWarningKind::WorkLimitExceeded)
        {
            log::warn!(target: "auctioneer::modules", "general_work_limit_exceeded; stage={stage:?}; owner={}", owner.key);
        }
        // Outcome precedence is unchanged; report an overrun before applying it.
        fence?;
        within_work
    }

    fn work_finished(&self, started: MonotonicInstant) -> Result<bool, GeneralExecutionError> {
        self.within_work(started, self.clock.now_monotonic())
    }

    fn within_work(
        &self,
        started: MonotonicInstant,
        now: MonotonicInstant,
    ) -> Result<bool, GeneralExecutionError> {
        let elapsed = now
            .checked_duration_since(started)
            .ok_or(GeneralExecutionError::ClockRegressed)?;
        Ok(elapsed <= self.maximum_sync_duration)
    }

    fn invoke_processed<'mask>(
        &mut self,
        owner: &'static GeneralRegistration,
        request: &BidRequest,
        entries: &[RequestedEntryFacts<'_>],
        membership: &'mask mut [bool],
        grant: GeneralDisclosure,
    ) -> Result<RequestOutcome<'mask, AuctionDecision>, GeneralError> {
        let originals = original_indices(request.imp.len())?;
        let mut selected = slots(entries.len())?;
        selected.extend(entries.iter().map(|entry| entry.impression_index));
        let mut backing = RequestBacking::new(request, &originals, &selected)?;
        let root = root_blocks(request, &mut backing.root)?;
        let impressions = impression_views(&backing.scoped, &mut backing.media)?;
        let capability = stage_inputs(owner, GeneralStage::ProcessedAuctionRequest)?;
        let data = if capability.facts.is_empty() {
            None
        } else {
            Some(build_data(
                ViewInput {
                    request,
                    impressions: &backing.scoped,
                },
                capability.facts,
                grant,
                None,
                self.keep_bits,
                &mut backing.tids,
            )?)
        };
        let prospective = request.clone();
        let mut membership_scratch = identity(membership.len())?;
        self.request_fence()
            .map_err(|_error| GeneralError::CapacityUnavailable)?;
        let module = self.instances.ensure(self.plan, owner, self.settings)?;
        request_window(
            self.plan,
            self.deadline.deadline_at,
            self.request_timing,
            self.clock.now_monotonic(),
        )
        .map_err(|_error| GeneralError::CapacityUnavailable)?;
        processed_request(
            module,
            &ProcessedFacts {
                root,
                impressions: &impressions,
                requested_entries: entries,
                data: data.as_ref(),
            },
            prospective,
            &backing.slots,
            membership,
            &mut membership_scratch,
            self.limits,
            may_write(owner, capability),
        )
    }

    fn invoke_receiver(
        &mut self,
        owner: &'static GeneralRegistration,
        request: &BidRequest,
        receiver: &ReceiverFacts<'_>,
        originals: &[usize],
        grant: GeneralDisclosure,
        disclosure: Disclosure,
    ) -> Result<RequestOutcome<'static, ReceiverDecision>, GeneralError> {
        let mut backing = RequestBacking::new(request, originals, originals)?;
        let root = root_blocks(request, &mut backing.root)?;
        let impressions = impression_views(&backing.scoped, &mut backing.media)?;
        let capability = stage_inputs(owner, GeneralStage::BidderRequest)?;
        let data = if capability.facts.is_empty() {
            None
        } else {
            Some(build_data(
                ViewInput {
                    request,
                    impressions: &backing.scoped,
                },
                capability.facts,
                grant,
                Some(disclosure),
                self.keep_bits,
                &mut backing.tids,
            )?)
        };
        let prospective = request.clone();
        self.request_fence()
            .map_err(|_error| GeneralError::CapacityUnavailable)?;
        let module = self.instances.ensure(self.plan, owner, self.settings)?;
        request_window(
            self.plan,
            self.deadline.deadline_at,
            self.request_timing,
            self.clock.now_monotonic(),
        )
        .map_err(|_error| GeneralError::CapacityUnavailable)?;
        receiver_request(
            module,
            &BidderFacts {
                receiver: copy_receiver(receiver),
                root,
                impressions: &impressions,
                data: data.as_ref(),
            },
            prospective,
            &backing.slots,
            self.receiver_limits,
            may_write(owner, capability),
        )
    }

    fn select_responses(
        &mut self,
        stage: GeneralStage,
        receiver: Option<&ReceiverFacts<'_>>,
        bids: &[ScopedBid<'_>],
    ) -> Result<SelectionOutcome, GeneralExecutionError> {
        #[cfg(any(test, feature = "test-support"))]
        if general_faults::should_refuse(stage, receiver.map(|header| header.original_index)) {
            return Err(GeneralExecutionError::CapacityUnavailable);
        }
        self.check_context()?;
        self.require_initialized()?;
        if self
            .plan
            .for_stage(stage)
            .iter()
            .all(|owner| self.grant(owner).is_none())
        {
            return Ok(SelectionOutcome {
                keep: identity(bids.len())?,
                warnings: Vec::new(),
            });
        }
        let backing = candidate_backing(bids, receiver, true)?;
        let mut outcome = SelectionOutcome {
            keep: backing.iter().map(Option::is_some).collect(),
            warnings: Vec::new(),
        };
        let plan = self.plan;
        for &owner in plan.for_stage(stage) {
            if self.grant(owner).is_none() {
                continue;
            }
            let facts = candidates(bids, &backing, &outcome.keep)?;
            let mut scope = slots(facts.len())?;
            scope.extend(facts.iter().map(|candidate| candidate.original_index));
            let mut scratch = identity(facts.len())?;
            let state_backing = blocking_backing(
                &self.blocking,
                owner,
                receiver.map(|header| header.original_index),
            )?;
            let states = blocking_views(&state_backing)?;
            let started = self.clock.now_monotonic();
            let module = self.instances.ensure(plan, owner, self.settings)?;
            let result = if let Some(header) = receiver {
                raw_response(
                    module,
                    &RawResponseFacts {
                        receiver: copy_receiver(header),
                        candidates: &facts,
                        blocking_state: states
                            .iter()
                            .find(|state| state.receiver_index == header.original_index),
                    },
                    &scope,
                    &mut scratch,
                )?
            } else {
                aggregate_response(
                    module,
                    &AggregateFacts {
                        candidates: &facts,
                        blocking_states: &states,
                    },
                    &scope,
                    &mut scratch,
                )?
            };
            if !self.work_finished(started)? {
                add_warning(
                    &mut outcome.warnings,
                    owner,
                    stage,
                    receiver.map(|header| header.original_index),
                    GeneralWarningKind::WorkLimitExceeded,
                )?;
                continue;
            }
            match result {
                ResponseOutcome::Committed(mask) => intersect_response(&mut outcome.keep, mask)?,
                ResponseOutcome::Discarded(error) => add_warning(
                    &mut outcome.warnings,
                    owner,
                    stage,
                    receiver.map(|header| header.original_index),
                    callback_warning(error),
                )?,
            }
        }
        self.mark_diagnostics(&mut outcome.warnings);
        Ok(outcome)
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

fn request_window(
    plan: &GeneralPlan,
    deadline: MonotonicInstant,
    timing: Option<ModuleRequestTiming>,
    now: MonotonicInstant,
) -> Result<(), GeneralExecutionError> {
    if deadline
        .checked_duration_since(now)
        .is_none_or(|remaining| remaining.is_zero())
    {
        return Err(GeneralExecutionError::Expired);
    }
    if plan
        .for_stage(GeneralStage::ProcessedAuctionRequest)
        .is_empty()
        && plan.for_stage(GeneralStage::BidderRequest).is_empty()
    {
        return Ok(());
    }
    let configured_timing = timing.ok_or(GeneralExecutionError::InvalidInput)?;
    request_stage_cutoff(
        deadline,
        now,
        Duration::from_millis(configured_timing.minimum_bidder_window_ms),
        Duration::from_millis(configured_timing.construction_allowance_ms),
    )?;
    Ok(())
}

fn slots<T>(count: usize) -> Result<Vec<T>, GeneralError> {
    let bytes = u64::try_from(count)
        .ok()
        .and_then(|population| {
            let width = u64::try_from(size_of::<T>()).ok()?;
            population.checked_mul(width)
        })
        .ok_or(GeneralError::CapacityUnavailable)?;
    checked_allocation_capacity(bytes).map_err(|_error| GeneralError::CapacityUnavailable)?;
    Ok(Vec::with_capacity(count))
}

fn reserve_slots<T>(storage: &mut Vec<T>, required: usize) -> Result<(), GeneralError> {
    let bytes = u64::try_from(required)
        .ok()
        .and_then(|count| {
            let width = u64::try_from(size_of::<T>()).ok()?;
            count.checked_mul(width)
        })
        .ok_or(GeneralError::CapacityUnavailable)?;
    checked_allocation_capacity(bytes).map_err(|_error| GeneralError::CapacityUnavailable)?;
    if required > storage.capacity() {
        storage
            .try_reserve_exact(required.saturating_sub(storage.len()))
            .map_err(|_error| GeneralError::CapacityUnavailable)?;
    }
    Ok(())
}

fn identity(count: usize) -> Result<Vec<bool>, GeneralError> {
    let mut mask = slots(count)?;
    mask.resize(count, true);
    Ok(mask)
}

fn copy_mask(mask: &[bool]) -> Result<Vec<bool>, GeneralError> {
    let mut copy = slots(mask.len())?;
    copy.extend_from_slice(mask);
    Ok(copy)
}

fn original_indices(count: usize) -> Result<Vec<usize>, GeneralError> {
    let mut indices = slots(count)?;
    indices.extend(0..count);
    Ok(indices)
}

fn stage_inputs(
    owner: &GeneralRegistration,
    stage: GeneralStage,
) -> Result<&GeneralStageRegistration, GeneralError> {
    owner
        .stages
        .iter()
        .find(|inputs| inputs.stage == stage)
        .ok_or(GeneralError::UnsupportedStage)
}

fn first_stage(
    plan: &GeneralPlan,
    owner: &GeneralRegistration,
) -> Result<GeneralStage, GeneralError> {
    [
        GeneralStage::ProcessedAuctionRequest,
        GeneralStage::BidderRequest,
        GeneralStage::RawBidderResponse,
        GeneralStage::AllProcessedBidResponses,
        GeneralStage::AuctionResponse,
    ]
    .into_iter()
    .find(|stage| {
        plan.for_stage(*stage)
            .iter()
            .any(|entry| ptr::eq(*entry, owner))
    })
    .ok_or(GeneralError::UnsupportedStage)
}

fn may_write(owner: &GeneralRegistration, inputs: &GeneralStageRegistration) -> bool {
    inputs.may_add_blocking && owner.stages.iter().all(|stage| stage.facts.is_empty())
}

fn callback_warning(error: GeneralError) -> GeneralWarningKind {
    match error {
        GeneralError::InvalidAction | GeneralError::TaxonomyConflict => {
            GeneralWarningKind::InvalidAction
        }
        GeneralError::UnsupportedStage
        | GeneralError::MissingRequiredFact
        | GeneralError::CapacityUnavailable => GeneralWarningKind::CallbackFailed,
    }
}

fn add_warning(
    warnings: &mut Vec<GeneralWarning>,
    owner: &GeneralRegistration,
    stage: GeneralStage,
    receiver_index: Option<usize>,
    kind: GeneralWarningKind,
) -> Result<(), GeneralError> {
    let required = warnings
        .len()
        .checked_add(1)
        .ok_or(GeneralError::CapacityUnavailable)?;
    reserve_slots(warnings, required)?;
    warnings.push(GeneralWarning {
        owner: owner.key,
        stage,
        receiver_index,
        kind,
        emit_diagnostic: true,
    });
    Ok(())
}

fn request_commit<'mask, D>(
    invocation: Result<RequestOutcome<'mask, D>, GeneralError>,
    within_work: bool,
    owner: &GeneralRegistration,
    stage: GeneralStage,
    receiver_index: Option<usize>,
    warnings: &mut Vec<GeneralWarning>,
) -> Result<Option<Commit<'mask, D>>, GeneralExecutionError> {
    let result = match invocation {
        Err(GeneralError::CapacityUnavailable) => {
            return Err(GeneralExecutionError::CapacityUnavailable);
        }
        Err(GeneralError::UnsupportedStage) => return Err(GeneralExecutionError::InvalidInput),
        Err(error) => {
            let kind = if error == GeneralError::MissingRequiredFact {
                GeneralWarningKind::RequiredFactsUnavailable
            } else {
                callback_warning(error)
            };
            add_warning(warnings, owner, stage, receiver_index, kind)?;
            return Ok(None);
        }
        Ok(RequestOutcome(result)) => result,
    };
    if !within_work {
        add_warning(
            warnings,
            owner,
            stage,
            receiver_index,
            GeneralWarningKind::WorkLimitExceeded,
        )?;
        return Ok(None);
    }
    match result {
        Ok(commit) => Ok(Some(commit)),
        Err(error) => {
            add_warning(
                warnings,
                owner,
                stage,
                receiver_index,
                callback_warning(error),
            )?;
            Ok(None)
        }
    }
}

fn committed_mask(
    selection: Option<GeneralSelection<'_>>,
    count: usize,
) -> Result<Vec<bool>, GeneralError> {
    let committed = selection.ok_or(GeneralError::InvalidAction)?;
    let mut mask = identity(count)?;
    mask.fill(false);
    for index in committed.indices() {
        *mask.get_mut(index).ok_or(GeneralError::InvalidAction)? = true;
    }
    Ok(mask)
}

fn copy_receiver<'a>(receiver: &ReceiverFacts<'a>) -> ReceiverFacts<'a> {
    ReceiverFacts {
        original_index: receiver.original_index,
        requested: receiver.requested,
        canonical: receiver.canonical,
    }
}

fn same_receiver(left: &ReceiverFacts<'_>, right: &ReceiverFacts<'_>) -> bool {
    left.original_index == right.original_index
        && left.requested == right.requested
        && left.canonical == right.canonical
}

fn validate_entries(
    request: &BidRequest,
    entries: &[RequestedEntryFacts<'_>],
) -> Result<(), GeneralError> {
    let mut previous: Option<&ReceiverFacts<'_>> = None;
    for (index, entry) in entries.iter().enumerate() {
        if entry.original_index != index
            || entry.impression_index >= request.imp.len()
            || previous.is_some_and(|earlier| {
                earlier.original_index > entry.receiver.original_index
                    || (earlier.original_index == entry.receiver.original_index
                        && !same_receiver(earlier, &entry.receiver))
            })
        {
            return Err(GeneralError::InvalidAction);
        }
        previous = Some(&entry.receiver);
    }
    Ok(())
}

fn validate_impressions(request: &BidRequest, originals: &[usize]) -> Result<(), GeneralError> {
    if originals.len() != request.imp.len()
        || originals
            .iter()
            .enumerate()
            .any(|(index, value)| originals.iter().take(index).any(|prior| prior == value))
    {
        return Err(GeneralError::InvalidAction);
    }
    Ok(())
}

fn visible_entries<'a>(
    entries: &[RequestedEntryFacts<'a>],
    keep: &[bool],
    writer: bool,
) -> Result<Vec<RequestedEntryFacts<'a>>, GeneralError> {
    if entries.len() != keep.len() {
        return Err(GeneralError::InvalidAction);
    }
    let mut visible = slots(entries.len())?;
    for (entry, retained) in entries.iter().zip(keep) {
        if writer || *retained {
            visible.push(RequestedEntryFacts {
                original_index: entry.original_index,
                receiver: copy_receiver(&entry.receiver),
                impression_index: entry.impression_index,
            });
        }
    }
    Ok(visible)
}

fn record_drops(
    entries: &[RequestedEntryFacts<'_>],
    before: &[bool],
    after: &[bool],
    owner: &GeneralRegistration,
    warnings: &mut Vec<GeneralWarning>,
) -> Result<(), GeneralError> {
    if entries.len() != before.len() || before.len() != after.len() {
        return Err(GeneralError::InvalidAction);
    }
    // OriginalModuleScope emits contiguous receiver runs, and validate_entries
    // checks that invariant before any hook. Visit each membership once.
    let mut start = 0;
    while let Some(entry) = entries.get(start) {
        let receiver = entry.receiver.original_index;
        let count = entries
            .get(start..)
            .ok_or(GeneralError::InvalidAction)?
            .iter()
            .take_while(|row| row.receiver.original_index == receiver)
            .count();
        let end = start
            .checked_add(count)
            .ok_or(GeneralError::CapacityUnavailable)?;
        let was_live = before
            .get(start..end)
            .ok_or(GeneralError::InvalidAction)?
            .iter()
            .any(|retained| *retained);
        let remains = after
            .get(start..end)
            .ok_or(GeneralError::InvalidAction)?
            .iter()
            .any(|retained| *retained);
        if was_live && !remains {
            add_warning(
                warnings,
                owner,
                GeneralStage::ProcessedAuctionRequest,
                Some(receiver),
                GeneralWarningKind::PreDispatchDrop,
            )?;
        }
        start = end;
    }
    Ok(())
}

fn array_len(fields: &Map<String, Value>, key: &str) -> usize {
    fields
        .get(key)
        .and_then(Value::as_array)
        .map_or(0, Vec::len)
}

fn request_root_backing(request: &BidRequest) -> Result<RootBacking<'_>, GeneralError> {
    Ok(RootBacking {
        advertiser_domains: slots(array_len(&request.other, "badv"))?,
        app_bundles: slots(array_len(&request.other, "bapp"))?,
        categories: slots(array_len(&request.other, "bcat"))?,
    })
}

struct RequestBacking<'request> {
    root: RootBacking<'request>,
    scoped: Vec<ScopedImpression<'request>>,
    media: Vec<ImpressionBacking>,
    slots: Vec<ImpressionSlot>,
    tids: Vec<ImpressionTid<'request>>,
}

impl<'request> RequestBacking<'request> {
    fn new(
        request: &'request BidRequest,
        originals: &[usize],
        included: &[usize],
    ) -> Result<Self, GeneralError> {
        let mut backing = Self::impressions(request, originals, included)?;
        backing.root = request_root_backing(request)?;
        Ok(backing)
    }

    fn impressions(
        request: &'request BidRequest,
        originals: &[usize],
        included: &[usize],
    ) -> Result<Self, GeneralError> {
        validate_impressions(request, originals)?;
        if included.iter().any(|index| !originals.contains(index)) {
            return Err(GeneralError::InvalidAction);
        }
        let mut scoped = slots(originals.len())?;
        let mut media = slots(originals.len())?;
        let mut bindings = slots(originals.len())?;
        for (request_index, (original_index, impression)) in
            originals.iter().zip(&request.imp).enumerate()
        {
            if !included.contains(original_index) {
                continue;
            }
            scoped.push(ScopedImpression {
                original_index: *original_index,
                impression,
            });
            let banner = impression.banner.as_ref().map(|value| &value.other);
            media.push(ImpressionBacking {
                banner_types: slots(banner.map_or(0, |fields| array_len(fields, "btype")))?,
                banner_attributes: slots(banner.map_or(0, |fields| array_len(fields, "battr")))?,
                video_attributes: slots(
                    impression
                        .video
                        .as_ref()
                        .map_or(0, |value| array_len(&value.other, "battr")),
                )?,
                audio_attributes: slots(
                    impression
                        .audio
                        .as_ref()
                        .map_or(0, |value| array_len(&value.other, "battr")),
                )?,
            });
            bindings.push(ImpressionSlot {
                original_index: *original_index,
                request_index,
            });
        }
        Ok(Self {
            root: RootBacking {
                advertiser_domains: Vec::new(),
                app_bundles: Vec::new(),
                categories: Vec::new(),
            },
            tids: slots(scoped.len())?,
            scoped,
            media,
            slots: bindings,
        })
    }
}

fn impression_views<'a>(
    scoped: &[ScopedImpression<'_>],
    media: &'a mut [ImpressionBacking],
) -> Result<Vec<ImpressionFacts<'a>>, GeneralError> {
    if scoped.len() != media.len() {
        return Err(GeneralError::InvalidAction);
    }
    let mut facts = slots(scoped.len())?;
    for (slot, backing) in scoped.iter().zip(media) {
        facts.push(impression_facts(
            slot.original_index,
            slot.impression,
            backing,
        )?);
    }
    Ok(facts)
}

struct CandidateBacking<'bid> {
    domains: Option<Vec<&'bid str>>,
    categories: Option<Vec<&'bid str>>,
    taxonomy: Option<i64>,
    attributes: Option<Vec<i64>>,
}

fn borrowed_strings<'a>(
    fields: &'a Map<String, Value>,
    key: &str,
) -> Result<Option<Vec<&'a str>>, GeneralError> {
    let Some(values) = candidate_array(fields, key)? else {
        return Ok(None);
    };
    let mut strings = slots(values.len())?;
    for value in values {
        strings.push(if value.is_null() {
            ""
        } else {
            value.as_str().ok_or(GeneralError::InvalidAction)?
        });
    }
    Ok(Some(strings))
}

fn candidate_array<'a>(
    fields: &'a Map<String, Value>,
    key: &str,
) -> Result<Option<&'a Vec<Value>>, GeneralError> {
    match fields.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Array(values)) => Ok(Some(values)),
        Some(_) => Err(GeneralError::InvalidAction),
    }
}

pub(crate) fn candidate_metadata_supported(bid: &TypedBid) -> bool {
    let fields = &bid.bid.other;
    let taxonomy_supported = match fields.get("cattax") {
        None | Some(Value::Null) => true,
        Some(value) => value.as_i64().is_some(),
    };
    ["adomain", "cat"].iter().all(|key| {
        candidate_array(fields, key).is_ok_and(|field| {
            field.is_none_or(|values| {
                values
                    .iter()
                    .all(|value| value.is_null() || value.is_string())
            })
        })
    }) && candidate_array(fields, "attr").is_ok_and(|field| {
        field.is_none_or(|values| {
            values
                .iter()
                .all(|value| value.is_null() || value.as_i64().is_some())
        })
    }) && taxonomy_supported
}

fn candidate_backing<'bid>(
    bids: &[ScopedBid<'bid>],
    receiver: Option<&ReceiverFacts<'_>>,
    ordered: bool,
) -> Result<Vec<Option<CandidateBacking<'bid>>>, GeneralError> {
    let mut backing = slots(bids.len())?;
    for (index, scoped) in bids.iter().enumerate() {
        // Raw/aggregate candidates retain collection order, including receiver
        // runs. Winners instead arrive in bounded impression order.
        let invalid_identity = if ordered {
            match index.checked_sub(1) {
                None => false,
                Some(previous) => bids.get(previous).is_none_or(|earlier| {
                    earlier.original_index >= scoped.original_index
                        || earlier.receiver.original_index > scoped.receiver.original_index
                        || (earlier.receiver.original_index == scoped.receiver.original_index
                            && !same_receiver(&earlier.receiver, &scoped.receiver))
                }),
            }
        } else {
            bids.iter().take(index).any(|earlier| {
                earlier.original_index == scoped.original_index
                    || (earlier.receiver.original_index == scoped.receiver.original_index
                        && !same_receiver(&earlier.receiver, &scoped.receiver))
            })
        };
        if receiver.is_some_and(|header| !same_receiver(header, &scoped.receiver))
            || invalid_identity
        {
            return Err(GeneralError::InvalidAction);
        }
        let fields = &scoped.bid.bid.other;
        if !candidate_metadata_supported(scoped.bid) {
            backing.push(None);
            continue;
        }
        let attributes = candidate_array(fields, "attr")?
            .map(|values| -> Result<Vec<i64>, GeneralError> {
                let mut codes = slots(values.len())?;
                for value in values {
                    codes.push(if value.is_null() {
                        0
                    } else {
                        value.as_i64().ok_or(GeneralError::InvalidAction)?
                    });
                }
                Ok(codes)
            })
            .transpose()?;
        backing.push(Some(CandidateBacking {
            domains: borrowed_strings(fields, "adomain")?,
            categories: borrowed_strings(fields, "cat")?,
            taxonomy: fields
                .get("cattax")
                .and_then(Value::as_i64)
                .filter(|value| *value != 0),
            attributes,
        }));
    }
    Ok(backing)
}

fn candidates<'a>(
    bids: &'a [ScopedBid<'_>],
    backing: &'a [Option<CandidateBacking<'_>>],
    keep: &[bool],
) -> Result<Vec<CandidateFacts<'a>>, GeneralError> {
    if bids.len() != backing.len() || bids.len() != keep.len() {
        return Err(GeneralError::InvalidAction);
    }
    let mut facts = slots(bids.len())?;
    for ((scoped, storage), retained) in bids.iter().zip(backing).zip(keep) {
        if !*retained {
            continue;
        }
        let Some(valid_storage) = storage else {
            return Err(GeneralError::InvalidAction);
        };
        facts.push(CandidateFacts {
            original_index: scoped.original_index,
            receiver: copy_receiver(&scoped.receiver),
            impression_index: scoped.impression_index,
            media: scoped.bid.media_type,
            advertiser_domains: valid_storage.domains.as_deref(),
            categories: valid_storage.categories.as_deref(),
            taxonomy: valid_storage.taxonomy,
            attributes: valid_storage.attributes.as_deref(),
            deal_id: scoped
                .bid
                .bid
                .deal_id
                .as_deref()
                .filter(|value| !value.is_empty()),
        });
    }
    Ok(facts)
}

fn intersect_response(keep: &mut [bool], mask: &[bool]) -> Result<(), GeneralError> {
    if keep.iter().filter(|retained| **retained).count() != mask.len() {
        return Err(GeneralError::InvalidAction);
    }
    let mut selected = mask.iter();
    for retained in keep.iter_mut().filter(|retained| **retained) {
        *retained = *selected.next().ok_or(GeneralError::InvalidAction)?;
    }
    Ok(())
}

struct OwnedRoot {
    domains: BlockingField<Vec<String>>,
    bundles: BlockingField<Vec<String>>,
    categories: BlockingField<Vec<String>>,
    taxonomy: BlockingField<i64>,
    impressions: Vec<OwnedImpression>,
}

impl OwnedRoot {
    fn capture(request: &BidRequest, originals: &[usize]) -> Result<Arc<Self>, GeneralError> {
        let mut backing = request_root_backing(request)?;
        let facts = root_blocks(request, &mut backing)?;
        let mut media = RequestBacking::impressions(request, originals, originals)?;
        let views = impression_views(&media.scoped, &mut media.media)?;
        let mut impressions = slots(views.len())?;
        for view in views {
            impressions.push(OwnedImpression::capture(view)?);
        }
        Ok(Arc::new(Self {
            domains: owned_strings(facts.advertiser_domains)?,
            bundles: owned_strings(facts.app_bundles)?,
            categories: owned_strings(facts.categories)?,
            taxonomy: facts.taxonomy,
            impressions,
        }))
    }
}

struct OwnedBanner {
    types: BlockingField<Vec<i64>>,
    attributes: BlockingField<Vec<i64>>,
}

struct OwnedAttributes {
    attributes: BlockingField<Vec<i64>>,
}

struct OwnedImpression {
    original_index: usize,
    banner: Option<OwnedBanner>,
    video: Option<OwnedAttributes>,
    audio: Option<OwnedAttributes>,
    has_native: bool,
}

// Only closed blocking fields survive a request stage. No request, protected
// fact, arbitrary extension map or reference to call-local storage is retained.
struct RetainedBlocking {
    owner: &'static GeneralRegistration,
    receiver_index: usize,
    root: Arc<OwnedRoot>,
    // Indices into the shared snapshot, not another copy of media code lists.
    impressions: Vec<usize>,
}

fn owned_strings(
    values: BlockingField<&[&str]>,
) -> Result<BlockingField<Vec<String>>, GeneralError> {
    let source = match values {
        Ok(Some(source)) => source,
        Ok(None) => return Ok(Ok(None)),
        Err(malformed) => return Ok(Err(malformed)),
    };
    let mut owned = slots(source.len())?;
    for value in source {
        checked_allocation_capacity(
            u64::try_from(value.len()).map_err(|_error| GeneralError::CapacityUnavailable)?,
        )
        .map_err(|_error| GeneralError::CapacityUnavailable)?;
        owned.push((*value).to_owned());
    }
    Ok(Ok(Some(owned)))
}

fn owned_codes(values: BlockingField<&[i64]>) -> Result<BlockingField<Vec<i64>>, GeneralError> {
    let source = match values {
        Ok(Some(source)) => source,
        Ok(None) => return Ok(Ok(None)),
        Err(malformed) => return Ok(Err(malformed)),
    };
    let mut owned = slots(source.len())?;
    owned.extend_from_slice(source);
    Ok(Ok(Some(owned)))
}

fn field_slice<T>(values: &BlockingField<Vec<T>>) -> BlockingField<&[T]> {
    match values {
        Ok(present) => Ok(present.as_deref()),
        Err(malformed) => Err(*malformed),
    }
}

impl OwnedImpression {
    fn capture(facts: ImpressionFacts<'_>) -> Result<Self, GeneralError> {
        let banner = facts
            .banner
            .map(|banner| -> Result<OwnedBanner, GeneralError> {
                Ok(OwnedBanner {
                    types: owned_codes(banner.types)?,
                    attributes: owned_codes(banner.attributes)?,
                })
            })
            .transpose()?;
        let video = facts
            .video
            .map(|video| -> Result<OwnedAttributes, GeneralError> {
                Ok(OwnedAttributes {
                    attributes: owned_codes(video.attributes)?,
                })
            })
            .transpose()?;
        let audio = facts
            .audio
            .map(|audio| -> Result<OwnedAttributes, GeneralError> {
                Ok(OwnedAttributes {
                    attributes: owned_codes(audio.attributes)?,
                })
            })
            .transpose()?;
        Ok(Self {
            original_index: facts.original_index,
            banner,
            video,
            audio,
            has_native: facts.has_native,
        })
    }

    fn facts(&self) -> ImpressionFacts<'_> {
        ImpressionFacts {
            original_index: self.original_index,
            banner: self.banner.as_ref().map(|media| BannerBlocks {
                types: field_slice(&media.types),
                attributes: field_slice(&media.attributes),
            }),
            video: self.video.as_ref().map(|media| AttributeBlocks {
                attributes: field_slice(&media.attributes),
            }),
            audio: self.audio.as_ref().map(|media| AttributeBlocks {
                attributes: field_slice(&media.attributes),
            }),
            has_native: self.has_native,
        }
    }
}

impl RetainedBlocking {
    fn same_key(&self, other: &Self) -> bool {
        ptr::eq(self.owner, other.owner) && self.receiver_index == other.receiver_index
    }

    fn capture(
        owner: &'static GeneralRegistration,
        receiver_index: usize,
        root: Arc<OwnedRoot>,
        included: &[usize],
    ) -> Result<Self, GeneralError> {
        let mut impressions = slots(included.len())?;
        for original in included {
            let index = root
                .impressions
                .iter()
                .position(|row| row.original_index == *original)
                .ok_or(GeneralError::InvalidAction)?;
            impressions.push(index);
        }
        Ok(Self {
            owner,
            receiver_index,
            root,
            impressions,
        })
    }
}

fn retained_processed(
    owner: &'static GeneralRegistration,
    request: &BidRequest,
    entries: &[RequestedEntryFacts<'_>],
    membership: &[bool],
) -> Result<Vec<RetainedBlocking>, GeneralError> {
    if entries.len() != membership.len() {
        return Err(GeneralError::InvalidAction);
    }
    let mut receiver_count = 0_usize;
    let mut previous = None;
    for (entry, kept) in entries.iter().zip(membership) {
        if *kept && previous != Some(entry.receiver.original_index) {
            receiver_count = receiver_count
                .checked_add(1)
                .ok_or(GeneralError::CapacityUnavailable)?;
            previous = Some(entry.receiver.original_index);
        }
    }
    if receiver_count == 0 {
        return Ok(Vec::new());
    }
    let originals = original_indices(request.imp.len())?;
    let root = OwnedRoot::capture(request, &originals)?;
    let mut retained = slots(receiver_count)?;
    let mut remaining = entries;
    let mut remaining_keep = membership;
    while let Some(entry) = remaining.first() {
        let receiver_index = entry.receiver.original_index;
        let count = remaining
            .iter()
            .take_while(|row| row.receiver.original_index == receiver_index)
            .count();
        let (group, rest) = remaining.split_at(count);
        let (group_keep, rest_keep) = remaining_keep.split_at(count);
        let kept = group_keep.iter().filter(|keep| **keep).count();
        if kept != 0 {
            let mut included = slots(kept)?;
            included.extend(
                group
                    .iter()
                    .zip(group_keep)
                    .filter_map(|(row, keep)| keep.then_some(row.impression_index)),
            );
            retained.push(RetainedBlocking::capture(
                owner,
                receiver_index,
                Arc::clone(&root),
                &included,
            )?);
        }
        remaining = rest;
        remaining_keep = rest_keep;
    }
    Ok(retained)
}

struct BlockingBacking<'state> {
    state: &'state RetainedBlocking,
    root: Option<Arc<RootReferences<'state>>>,
    impressions: Vec<ImpressionFacts<'state>>,
}

struct RootReferences<'state> {
    domains: BlockingField<Vec<&'state str>>,
    bundles: BlockingField<Vec<&'state str>>,
    categories: BlockingField<Vec<&'state str>>,
}

fn string_refs(values: BlockingField<&[String]>) -> Result<BlockingField<Vec<&str>>, GeneralError> {
    let source = match values {
        Ok(Some(source)) => source,
        Ok(None) => return Ok(Ok(None)),
        Err(malformed) => return Ok(Err(malformed)),
    };
    let mut references = slots(source.len())?;
    references.extend(source.iter().map(String::as_str));
    Ok(Ok(Some(references)))
}

fn blocking_backing<'state>(
    states: &'state [RetainedBlocking],
    owner: &GeneralRegistration,
    receiver_index: Option<usize>,
) -> Result<Vec<BlockingBacking<'state>>, GeneralError> {
    let selected = states.iter().filter(|state| {
        ptr::eq(state.owner, owner)
            && receiver_index.is_none_or(|index| state.receiver_index == index)
    });
    let mut backing = slots(selected.clone().count())?;
    for state in selected {
        let mut impressions = slots(state.impressions.len())?;
        for index in &state.impressions {
            let impression = state
                .root
                .impressions
                .get(*index)
                .ok_or(GeneralError::InvalidAction)?;
            impressions.push(impression.facts());
        }
        backing.push(BlockingBacking {
            state,
            impressions,
            root: None,
        });
    }
    share_root_references(&mut backing)?;
    Ok(backing)
}

fn share_root_references<'state>(
    backing: &mut [BlockingBacking<'state>],
) -> Result<(), GeneralError> {
    // Group only by snapshot identity; restore original receiver order before exposure.
    // Sorting the existing rows needs no second receiver-sized lookup structure.
    backing.sort_unstable_by_key(|row| Arc::as_ptr(&row.state.root));
    let mut previous: Option<(&OwnedRoot, Arc<RootReferences<'state>>)> = None;
    for row in backing.iter_mut() {
        let source = row.state.root.as_ref();
        let references = match &previous {
            Some((earlier, references)) if ptr::eq(*earlier, source) => Arc::clone(references),
            _ => Arc::new(RootReferences {
                domains: string_refs(field_slice(&source.domains))?,
                bundles: string_refs(field_slice(&source.bundles))?,
                categories: string_refs(field_slice(&source.categories))?,
            }),
        };
        previous = Some((source, Arc::clone(&references)));
        row.root = Some(references);
    }
    backing.sort_unstable_by_key(|row| row.state.receiver_index);
    Ok(())
}

fn blocking_views<'a>(
    backing: &'a [BlockingBacking<'_>],
) -> Result<Vec<OwnBlockingState<'a>>, GeneralError> {
    let mut states = slots(backing.len())?;
    for row in backing {
        let root = row.root.as_ref().ok_or(GeneralError::InvalidAction)?;
        states.push(OwnBlockingState {
            receiver_index: row.state.receiver_index,
            root: RootBlocks {
                advertiser_domains: field_slice(&root.domains),
                app_bundles: field_slice(&root.bundles),
                categories: field_slice(&root.categories),
                taxonomy: row.state.root.taxonomy,
            },
            impressions: &row.impressions,
        });
    }
    Ok(states)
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

#[cfg(any(test, feature = "test-support"))]
pub(super) const fn layouts() -> [super::LayoutRow; 19] {
    [
        super::layout::<GeneralExecution<'static, 'static>>("GeneralExecution"),
        super::layout::<GeneralExecutionInput<'static, 'static>>("GeneralExecutionInput"),
        super::layout::<ProjectionBinding<'static, 'static>>("ProjectionBinding"),
        super::layout::<ScopedBid<'static>>("ScopedBid"),
        super::layout::<GeneralWarning>("GeneralWarning"),
        super::layout::<ProcessedOutcome>("ProcessedOutcome"),
        super::layout::<ReceiverOutcome>("ReceiverOutcome"),
        super::layout::<SelectionOutcome>("SelectionOutcome"),
        super::layout::<FinalOutcome>("FinalOutcome"),
        super::layout::<RequestBacking<'static>>("RequestBacking"),
        super::layout::<Option<CandidateBacking<'static>>>("CandidateBackingSlot"),
        super::layout::<OwnedRoot>("OwnedRoot"),
        super::layout::<OwnedBanner>("OwnedBanner"),
        super::layout::<OwnedAttributes>("OwnedAttributes"),
        super::layout::<OwnedImpression>("OwnedImpression"),
        super::layout::<RetainedBlocking>("RetainedBlocking"),
        super::layout::<BlockingBacking<'static>>("BlockingBacking"),
        super::layout::<RootReferences<'static>>("RootReferences"),
        super::layout::<(&'static GeneralRegistration, GeneralDisclosure, Cell<u32>)>(
            "GeneralDisclosureEntry",
        ),
    ]
}

pub(crate) fn record_engine_failure(
    clock: &dyn Clock,
    deadline: AuctionDeadline,
    stage: GeneralStage,
) {
    if !matches!(
        stage,
        GeneralStage::ProcessedAuctionRequest | GeneralStage::BidderRequest
    ) || clock.now_monotonic() < deadline.deadline_at
    {
        log::warn!(target: "auctioneer::modules", "general_engine_unavailable; stage={stage:?}");
    }
}

fn diagnostic_stage(stage: GeneralStage) -> u8 {
    match stage {
        GeneralStage::ProcessedAuctionRequest => 0,
        GeneralStage::BidderRequest => 1,
        GeneralStage::RawBidderResponse => 2,
        GeneralStage::AllProcessedBidResponses => 3,
        GeneralStage::AuctionResponse => 4,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        GeneralExecution, GeneralExecutionError, GeneralExecutionInput, GeneralInstances,
        GeneralWarning, GeneralWarningKind, OwnedRoot, ProcessedDecision, ProjectionBinding,
        ScopedBid, construct_instances, general_population, plan_entries, record_drops,
        retained_processed, validate_entries,
    };
    use crate::context::RequestConstructionLimits;
    use crate::fanout::{AuctionDeadline, TmaxSource};
    use crate::scrub::construction_costs;
    use crate::scrub::decision::{Disclosure, GeoMode};
    use auctioneer_config_data::modules::{
        GeneralFact, GeneralFactAccess, GeneralFactRequirement, GeneralPrecision, GeneralStage,
        GeneralStages, ModuleRequestTiming,
    };
    use auctioneer_config_data::types::{IpKeepBits, MediaType};
    use auctioneer_openrtb::types::bid_request::BidRequest;
    use auctioneer_privacy::module_decision::{GeneralDecision, GeneralDisclosure};
    use auctioneer_privacy::{
        Component, HostRestrictionSource, HostRestrictions, PrivacyContext,
        UnrestrictedHostRestrictions,
    };
    use auctioneer_provider::TypedBid;
    use auctioneer_provider::catalog::{
        CatalogBuildIdentity, CatalogOwner, CatalogRequirement, CatalogRequirements,
        CatalogStorage, QualifiedCatalogContribution,
    };
    use auctioneer_provider::general::{
        AggregateActions, AggregateFacts, AuctionDecision, BidderActions, BidderFacts,
        BlockingAddition, CandidateFacts, GeneralError, GeneralModule, GeneralPlan,
        GeneralRegistration, GeneralStageRegistration, MalformedBlockingField, OwnBlockingState,
        Precision, ProcessedActions, ProcessedFacts, RawResponseActions, RawResponseFacts,
        ReceiverDecision, ReceiverFacts, RequestedEntryFacts,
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
    use std::cell::Cell;
    use std::io::{self, Write as _};
    use std::{
        ptr, slice,
        sync::Weak,
        time::{Duration, Instant},
    };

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
        actions.add_blocking(BlockingAddition::AdvertiserDomains(&["fake_valid.example"]))?;
        let _ignored: Result<(), GeneralError> =
            actions.add_blocking(BlockingAddition::BannerTypes {
                impression_index: usize::MAX,
                values: &[1],
            });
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
        let mut disclosures: Vec<(&'static GeneralRegistration, GeneralDisclosure, Cell<u32>)> =
            Vec::new();
        if ready {
            for owner in plan_entries(checked) {
                if disclosures
                    .iter()
                    .any(|(existing, _, _)| ptr::eq(ptr::from_ref(*existing), ptr::from_ref(owner)))
                {
                    continue;
                }
                let GeneralDecision::Run(grant) = privacy
                    .general_decision(owner.key, Some(allowed()))
                    .unwrap()
                else {
                    panic!("permissive component control must allow General");
                };
                disclosures.push((owner, grant, Cell::new(0)));
            }
        }
        let costs = construction_costs();
        let limits = RequestConstructionLimits {
            max_nodes: u64::MAX,
            max_serialized_bytes: u64::MAX,
            reusable_scratch_bytes: costs.reusable_scratch_bytes,
            retained_per_scope_bytes: costs.retained_per_scope_bytes,
        };
        GeneralExecution {
            plan: checked,
            settings: None,
            clock,
            deadline: AuctionDeadline {
                deadline_at: deadline,
                source: TmaxSource::HostDefault,
            },
            request_timing: Some(timing()),
            keep_bits: IpKeepBits { v4: 24, v6: 56 },
            limits,
            receiver_limits: limits,
            projection: ProjectionBinding::ComponentControl,
            maximum_sync_duration: Duration::from_millis(17),
            instances,
            disclosures,
            engine_diagnostics: Cell::new(0),
            initialized: ready,
            blocking: Vec::new(),
            pending_processed: None,
            pending_receiver: None,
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

    #[test]
    fn receiver_run_preparation_handles_the_parse_population_without_prefix_rescans() {
        // One membership per parsed node is a conservative stress upper bound,
        // not a claim this synthetic population fits the wire byte ceiling.
        let count = usize::try_from(
            auctioneer_config_data::product_host_default()
                .resource_limits
                .max_parsed_nodes,
        )
        .unwrap();
        assert_eq!(count, 0x0001_0000);
        let input = request();
        let memberships: Vec<_> = (0..count)
            .map(|original_index| RequestedEntryFacts {
                original_index,
                receiver: ReceiverFacts {
                    original_index,
                    requested: "fake_receiver",
                    canonical: "fake_bidder",
                },
                impression_index: 0,
            })
            .collect();
        let before = vec![true; count];
        let mut after = before.clone();
        *after.last_mut().unwrap() = false;
        let started = Instant::now();
        validate_entries(&input, &memberships).unwrap();
        let mut warnings = Vec::new();
        record_drops(&memberships, &before, &after, &OWNERS[0], &mut warnings).unwrap();
        let retained = retained_processed(&OWNERS[0], &input, &memberships, &before).unwrap();
        let elapsed = started.elapsed();
        assert_eq!(warnings.len(), 1);
        assert_eq!(
            warnings[0].receiver_index,
            Some(count.checked_sub(1).unwrap())
        );
        assert_eq!(retained.len(), count);
        assert_eq!(retained.first().unwrap().receiver_index, 0);
        assert_eq!(
            retained.last().unwrap().receiver_index,
            count.checked_sub(1).unwrap()
        );
        let elapsed_ns = elapsed.as_nanos();
        writeln!(
            io::stdout().lock(),
            "General receiver-run preparation: entries={count}; elapsed_ns={elapsed_ns}"
        )
        .unwrap();
        let mut reversed = entries();
        reversed[0].receiver.original_index = 9;
        assert_eq!(
            validate_entries(&input, &reversed),
            Err(GeneralError::InvalidAction)
        );
        let mut mismatched = entries();
        mismatched[1].receiver.original_index = 3;
        assert_eq!(
            validate_entries(&input, &mismatched),
            Err(GeneralError::InvalidAction)
        );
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
        let context_storage = [CatalogStorage {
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
            (CatalogOwner::Context, &context_storage[..]),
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
            receiver_limits: control.receiver_limits,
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
        let inserted = ptr::from_ref(lazy.ensure(&checked, &OWNERS[0], None).unwrap());
        let reused = ptr::from_ref(lazy.ensure(&checked, &OWNERS[0], None).unwrap());
        assert!(ptr::eq(inserted, reused));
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
    fn later_processed_owner_keeps_global_scratch_after_visible_entries_shrink() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        for exclude_remaining in [false, true] {
            let checked = plan([&[0, 2], &[], &[], &[], &[]]);
            let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
            let calls = AtomicUsize::new(0);
            let later = |facts: &ProcessedFacts<'_>, actions: &mut dyn ProcessedActions| {
                let [entry] = facts.requested_entries else {
                    panic!("only the surviving original entry is visible");
                };
                assert_eq!(entry.original_index, 1);
                assert_eq!(entry.receiver.original_index, 8);
                assert_eq!(entry.impression_index, 0);
                actions.restrict_to(&[entry.original_index])?;
                if exclude_remaining {
                    actions.exclude(&[entry.original_index])?;
                }
                calls.fetch_add(1, Ordering::Relaxed);
                Ok(AuctionDecision::Continue)
            };
            let instances = GeneralInstances::component_controls(vec![
                (&OWNERS[0], mask(None)),
                (
                    &OWNERS[2],
                    Box::new(FakeGeneral {
                        processed: Some(&later),
                        ..FakeGeneral::default()
                    }),
                ),
            ]);
            let mut execution =
                component_driver(&checked, &clock, future(&clock), false, instances);
            let mut input = request();
            let before = serde_json::to_value(&input).unwrap();
            let roster = entries();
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
            assert_eq!(outcome.keep, [false, !exclude_remaining]);
            assert_eq!(calls.load(Ordering::Relaxed), 1);
            assert_eq!(
                outcome.warnings.len(),
                1_usize.checked_add(usize::from(exclude_remaining)).unwrap()
            );
            assert_eq!(outcome.warnings[0].owner, OWNERS[0].key);
            assert_eq!(outcome.warnings[0].receiver_index, Some(3));
            if exclude_remaining {
                assert_eq!(outcome.warnings[1].owner, OWNERS[2].key);
                assert_eq!(outcome.warnings[1].receiver_index, Some(8));
            }
            assert!(
                outcome
                    .warnings
                    .iter()
                    .all(|warning| { warning.kind == GeneralWarningKind::PreDispatchDrop })
            );
            assert_eq!(serde_json::to_value(&input).unwrap(), before);
        }
    }

    #[test]
    fn malformed_untouched_publisher_fields_cannot_skip_rejection_or_masks() {
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        for key in ["badv", "bapp", "bcat", "cattax", "btype", "battr"] {
            for reject in [false, true] {
                let checked = if reject {
                    plan([&[9], &[], &[], &[], &[]])
                } else {
                    plan([&[0], &[], &[], &[], &[]])
                };
                let mut root = request();
                if matches!(key, "btype" | "battr") {
                    root.imp[0]
                        .banner
                        .as_mut()
                        .unwrap()
                        .other
                        .insert(key.into(), json!("fake_malformed"));
                } else {
                    root.other.insert(key.into(), json!("fake_malformed"));
                }
                let before = serde_json::to_value(&root).unwrap();
                let mut execution = driver(&checked, &clock);
                let outcome = execution
                    .processed(
                        &mut root,
                        &entries(),
                        &PrivacyContext::allow_all_no_scrub(),
                        &UnrestrictedHostRestrictions,
                    )
                    .unwrap();
                assert_eq!(
                    outcome.decision,
                    if reject {
                        ProcessedDecision::RejectAuction
                    } else {
                        ProcessedDecision::Continue
                    },
                    "{key}"
                );
                assert_eq!(
                    outcome.keep,
                    if reject { [true, true] } else { [false, true] },
                    "{key}"
                );
                assert_eq!(serde_json::to_value(&root).unwrap(), before, "{key}");
                assert!(
                    outcome
                        .warnings
                        .iter()
                        .all(|warning| warning.kind == GeneralWarningKind::PreDispatchDrop)
                );
            }
        }
    }

    #[test]
    fn driver_receiver_commits_its_closed_blocking_change() {
        let checked = plan([&[], &[7], &[], &[], &[]]);
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let mut execution = ready_driver(&checked, &clock, future(&clock));
        let mut input = request();
        assert!(input.other.get("badv").is_none());
        let outcome = execution
            .receiver(&mut input, &receiver(), &[0], disclosure(GeoMode::Pass))
            .unwrap();
        assert_eq!(outcome.decision, ReceiverDecision::Continue);
        assert_eq!(input.other["badv"], json!(["fake_first"]));
        assert!(outcome.warnings.is_empty());
    }

    #[test]
    fn response_identity_refusal_precedes_even_a_forbidden_factory() {
        let checked = plan([&[], &[], &[3], &[3], &[]]);
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let values = [bid("fake_first_bid"), bid("fake_second_bid")];
        for raw in [false, true] {
            let mut execution = ready_driver(&checked, &clock, future(&clock));
            let bids = [scoped(7, &values[0]), scoped(2, &values[1])];
            let result = if raw {
                execution.raw(&receiver(), &bids)
            } else {
                execution.aggregate(&bids)
            };
            assert_eq!(result, Err(GeneralExecutionError::InvalidInput));
        }
    }

    #[test]
    fn final_winners_may_retain_impression_order_instead_of_candidate_id_order() {
        let checked = plan([&[], &[], &[], &[], &[5]]);
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let mut execution = ready_driver(&checked, &clock, future(&clock));
        let values = [bid("fake_first_winner"), bid("fake_second_winner")];
        let selected = [scoped(11, &values[0]), scoped(7, &values[1])];
        assert_eq!(selected[0].original_index, 11);
        assert_eq!(selected[1].original_index, 7);
        assert!(
            execution
                .final_response(&selected)
                .unwrap()
                .warnings
                .is_empty()
        );
        assert_eq!(selected[0].original_index, 11);
        assert_eq!(selected[1].original_index, 7);
    }

    #[test]
    fn response_candidate_identity_checks_order_receiver_runs_and_final_exemption() {
        let values = [bid("fake_first_bid"), bid("fake_second_bid")];
        drop(
            super::candidate_backing(&[scoped(2, &values[0]), scoped(7, &values[1])], None, true)
                .expect("ordered distinct candidates are admitted"),
        );
        assert_eq!(
            super::candidate_backing(&[scoped(7, &values[0]), scoped(2, &values[1])], None, true)
                .err(),
            Some(GeneralError::InvalidAction)
        );
        assert_eq!(
            super::candidate_backing(&[scoped(2, &values[0]), scoped(2, &values[1])], None, true)
                .err(),
            Some(GeneralError::InvalidAction)
        );
        for foreign in [
            ReceiverFacts {
                original_index: 3,
                requested: "fake_other",
                canonical: "fake_bidder",
            },
            ReceiverFacts {
                original_index: 3,
                requested: "fake_first",
                canonical: "fake_other",
            },
            ReceiverFacts {
                original_index: 2,
                requested: "fake_other",
                canonical: "fake_other",
            },
        ] {
            let mut second = scoped(7, &values[1]);
            second.receiver = foreign;
            assert_eq!(
                super::candidate_backing(&[scoped(2, &values[0]), second], None, true).err(),
                Some(GeneralError::InvalidAction)
            );
        }
        drop(
            super::candidate_backing(&[scoped(7, &values[0]), scoped(2, &values[1])], None, false)
                .expect("final winners retain impression order"),
        );
        assert_eq!(
            super::candidate_backing(&[scoped(2, &values[0]), scoped(2, &values[1])], None, false)
                .err(),
            Some(GeneralError::InvalidAction)
        );
    }

    fn assert_receiver_blocking_state(state: &OwnBlockingState<'_>) {
        match state.receiver_index {
            3 => {
                assert_eq!(state.root.advertiser_domains, Ok(Some(&["fake_first"][..])));
                assert_eq!(state.root.app_bundles, Ok(Some(&[][..])));
                assert_eq!(state.root.categories, Ok(None));
                assert_eq!(state.root.taxonomy, Err(MalformedBlockingField));
            }
            8 => {
                assert_eq!(
                    state.root.advertiser_domains,
                    Ok(Some(&["fake_second"][..]))
                );
                assert_eq!(state.root.app_bundles, Err(MalformedBlockingField));
                assert_eq!(state.root.categories, Ok(Some(&[][..])));
                assert_eq!(state.root.taxonomy, Ok(None));
            }
            _ => panic!("foreign receiver state"),
        }
        assert_eq!(state.impressions.len(), 1);
        assert_eq!(state.impressions[0].original_index, 0);
    }

    fn second_receiver_bid(original_index: usize, value: &TypedBid) -> ScopedBid<'_> {
        let [_, second] = entries();
        ScopedBid {
            receiver: second.receiver,
            ..scoped(original_index, value)
        }
    }

    #[test]
    fn processed_retention_shares_one_root_and_keeps_only_surviving_receivers() {
        use std::sync::Arc;
        let mut input = request();
        input
            .other
            .insert("badv".into(), json!(["publisher.example"]));
        input.other.insert("bapp".into(), json!([]));
        input
            .other
            .insert("cattax".into(), json!("fake_wrong_type"));
        let memberships = entries();
        let shared = retained_processed(&OWNERS[1], &input, &memberships, &[true, true]).unwrap();
        assert_eq!(shared.len(), 2);
        assert!(Arc::ptr_eq(&shared[0].root, &shared[1].root));
        assert_eq!(Arc::strong_count(&shared[0].root), 2);
        assert_eq!(shared[0].root.taxonomy, Err(MalformedBlockingField));
        let old_root = Arc::downgrade(&shared[0].root);
        drop(shared);
        assert!(old_root.upgrade().is_none());
        let retained =
            retained_processed(&OWNERS[1], &input, &memberships, &[false, true]).unwrap();
        assert_eq!(retained.len(), 1);
        assert_eq!(retained[0].receiver_index, 8);
        assert_eq!(Arc::strong_count(&retained[0].root), 1);
        let empty = retained_processed(&OWNERS[1], &input, &memberships, &[false, false]).unwrap();
        assert!(empty.is_empty());
        assert_eq!(empty.capacity(), 0);
        assert!(matches!(
            retained_processed(&OWNERS[1], &input, &memberships, &[true]),
            Err(GeneralError::InvalidAction)
        ));
        assert_large_shared_root_retention();
    }

    fn assert_large_shared_root_retention() {
        use std::sync::Arc;

        // Mechanism stress data, not an admission or physical-fit claim:
        // 48 receivers share 257 long values in each of the three root lists.
        let names: Vec<_> = (0..48_usize)
            .map(|index| format!("fake_receiver_{index}"))
            .collect();
        let domains: Vec<_> = (0..0x0101_usize)
            .map(|index| format!("fake-{index}.{}.example", "d".repeat(63)))
            .collect();
        let bundles: Vec<_> = (0..0x0101_usize)
            .map(|index| format!("com.fake.{index}.{}", "b".repeat(63)))
            .collect();
        let categories: Vec<_> = (0..0x0101_usize)
            .map(|index| format!("fake-{index}-{}", "c".repeat(63)))
            .collect();
        let mut input = request();
        input.other.insert("badv".into(), json!(domains));
        input.other.insert("bapp".into(), json!(bundles));
        input.other.insert("bcat".into(), json!(categories));
        input.other.insert("cattax".into(), json!(1_i64));
        let types = vec![1_i64; 0x0101];
        let attributes = vec![23_i64; 0x0101];
        let banner = input.imp[0].banner.as_mut().unwrap();
        banner.other.insert("btype".into(), json!(types));
        banner.other.insert("battr".into(), json!(attributes));
        let memberships: Vec<_> = names
            .iter()
            .enumerate()
            .map(|(original_index, name)| RequestedEntryFacts {
                original_index,
                receiver: ReceiverFacts {
                    original_index,
                    requested: name,
                    canonical: "fake_bidder",
                },
                impression_index: 0,
            })
            .collect();
        let retained =
            retained_processed(&OWNERS[1], &input, &memberships, &vec![true; names.len()]).unwrap();
        assert_eq!(retained.len(), names.len());
        let root = Arc::clone(&retained.first().unwrap().root);
        assert_eq!(
            Arc::strong_count(&root),
            names.len().checked_add(1).unwrap()
        );
        assert!(retained.iter().all(|row| Arc::ptr_eq(&root, &row.root)));
        assert_eq!(
            root.domains.as_ref().unwrap().as_deref(),
            Some(domains.as_slice())
        );
        assert_eq!(
            root.bundles.as_ref().unwrap().as_deref(),
            Some(bundles.as_slice())
        );
        assert_eq!(
            root.categories.as_ref().unwrap().as_deref(),
            Some(categories.as_slice())
        );
        let last = names.len().checked_sub(1).unwrap();
        let backing = super::blocking_backing(&retained, &OWNERS[1], Some(last)).unwrap();
        assert_eq!(backing.len(), 1);
        assert_eq!(backing.capacity(), 1);
        assert_shared_media_blocking(&retained, &types, &attributes);
        let row = backing.first().unwrap();
        let references = row.root.as_ref().unwrap();
        assert_eq!(row.state.receiver_index, last);
        assert_eq!(
            references.domains.as_ref().unwrap().as_ref().unwrap().len(),
            domains.len()
        );
        assert_eq!(
            references.bundles.as_ref().unwrap().as_ref().unwrap().len(),
            bundles.len()
        );
        assert_eq!(
            references
                .categories
                .as_ref()
                .unwrap()
                .as_ref()
                .unwrap()
                .len(),
            categories.len()
        );
        drop(backing);
        let released = Arc::downgrade(&root);
        drop(root);
        drop(retained);
        assert!(released.upgrade().is_none());
    }

    fn assert_shared_media_blocking(
        retained: &[super::RetainedBlocking],
        types: &[i64],
        attributes: &[i64],
    ) {
        let backing = super::blocking_backing(retained, &OWNERS[1], None).unwrap();
        assert_eq!(backing.len(), 48);
        let states = super::blocking_views(&backing).unwrap();
        let first = states[0].impressions[0].banner.as_ref().unwrap();
        assert_eq!(first.types, Ok(Some(types)));
        assert_eq!(first.attributes, Ok(Some(attributes)));
        for state in &states {
            assert_eq!(state.impressions.len(), 1);
            let banner = state.impressions[0].banner.as_ref().unwrap();
            assert_eq!(banner.types, Ok(Some(types)));
            assert_eq!(banner.attributes, Ok(Some(attributes)));
            assert!(ptr::eq(
                banner.types.unwrap().unwrap().as_ptr(),
                first.types.unwrap().unwrap().as_ptr()
            ));
            assert!(ptr::eq(
                banner.attributes.unwrap().unwrap().as_ptr(),
                first.attributes.unwrap().unwrap().as_ptr()
            ));
        }
    }

    #[test]
    fn shared_root_grouping_restores_interleaved_receiver_order() {
        use std::sync::Arc;
        let first = OwnedRoot::capture(&request(), &[0]).unwrap();
        let second = OwnedRoot::capture(&request(), &[0]).unwrap();
        assert!(!Arc::ptr_eq(&first, &second));
        let states = [
            super::RetainedBlocking {
                owner: &OWNERS[1],
                receiver_index: 0,
                root: Arc::clone(&first),
                impressions: vec![0],
            },
            super::RetainedBlocking {
                owner: &OWNERS[1],
                receiver_index: 1,
                root: second,
                impressions: vec![0],
            },
            super::RetainedBlocking {
                owner: &OWNERS[1],
                receiver_index: 2,
                root: first,
                impressions: vec![0],
            },
        ];
        let backing = super::blocking_backing(&states, &OWNERS[1], None).unwrap();
        assert_eq!(
            backing
                .iter()
                .map(|row| row.state.receiver_index)
                .collect::<Vec<_>>(),
            [0, 1, 2]
        );
        assert!(Arc::ptr_eq(
            backing[0].root.as_ref().unwrap(),
            backing[2].root.as_ref().unwrap()
        ));
        assert!(!Arc::ptr_eq(
            backing[0].root.as_ref().unwrap(),
            backing[1].root.as_ref().unwrap()
        ));
    }

    #[test]
    fn aggregate_backing_reuses_shared_lists_without_changing_receiver_states() {
        let mut input = request();
        let domains: Vec<_> = (0..0x0101_usize)
            .map(|index| format!("fake-{index}.{}.example", "d".repeat(63)))
            .collect();
        input.other.insert("badv".into(), json!(domains));
        let retained = retained_processed(&OWNERS[1], &input, &entries(), &[true, true]).unwrap();
        let backing = super::blocking_backing(&retained, &OWNERS[1], None).unwrap();
        let states = super::blocking_views(&backing).unwrap();
        assert_eq!(states.len(), 2);
        assert_eq!(states[0].receiver_index, 3);
        assert_eq!(states[1].receiver_index, 8);
        let first = states[0].root.advertiser_domains.unwrap().unwrap();
        let second = states[1].root.advertiser_domains.unwrap().unwrap();
        assert_eq!(
            first,
            domains.iter().map(String::as_str).collect::<Vec<_>>()
        );
        assert_eq!(second, first);
        assert!(ptr::eq(first.as_ptr(), second.as_ptr()));
    }

    #[test]
    fn aggregate_only_owner_keeps_surviving_state_and_removes_rejected_receiver() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        let checked = plan([&[1], &[1], &[], &[1], &[]]);
        assert!(
            checked
                .for_stage(GeneralStage::RawBidderResponse)
                .is_empty()
        );
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let calls = AtomicUsize::new(0);
        let processed = |_facts: &ProcessedFacts<'_>, actions: &mut dyn ProcessedActions| {
            actions.add_blocking(BlockingAddition::AdvertiserDomains(&[
                "fake_blocked.example",
            ]))?;
            Ok(AuctionDecision::Continue)
        };
        let bidder = |facts: &BidderFacts<'_>, _actions: &mut dyn BidderActions| {
            assert_eq!(facts.receiver.original_index, 3);
            Ok(ReceiverDecision::RejectReceiver)
        };
        let aggregate = |facts: &AggregateFacts<'_>, _actions: &mut dyn AggregateActions| {
            assert_eq!(facts.blocking_states.len(), 1);
            assert_eq!(facts.blocking_states[0].receiver_index, 8);
            assert_eq!(
                facts.blocking_states[0].root.advertiser_domains,
                Ok(Some(&["fake_blocked.example"][..]))
            );
            calls.fetch_add(1, Ordering::Relaxed);
            Ok(())
        };
        let instances = GeneralInstances::component_control(
            &OWNERS[1],
            Box::new(FakeGeneral {
                processed: Some(&processed),
                bidder: Some(&bidder),
                aggregate: Some(&aggregate),
                ..FakeGeneral::default()
            }),
        );
        let mut execution = component_driver(&checked, &clock, future(&clock), false, instances);
        let mut input = request();
        let outcome = execution
            .processed(
                &mut input,
                &entries(),
                &PrivacyContext::allow_all_no_scrub(),
                &Host::default(),
            )
            .unwrap();
        assert_eq!(outcome.keep, [true, true]);
        assert_eq!(execution.blocking.len(), 2);
        let rejected = execution
            .receiver(&mut input, &receiver(), &[0], disclosure(GeoMode::Pass))
            .unwrap();
        assert_eq!(rejected.decision, ReceiverDecision::RejectReceiver);
        assert_eq!(execution.blocking.len(), 1);
        assert_eq!(execution.blocking[0].receiver_index, 8);
        let value = bid("fake_surviving_bid");
        let selected = execution
            .aggregate(&[second_receiver_bid(11, &value)])
            .unwrap();
        assert_eq!(selected.keep, [true]);
        assert!(selected.warnings.is_empty());
        assert_eq!(calls.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn aggregate_retention_after_bidder_cap_shares_long_lists_for_only_survivors() {
        use crate::limits::apply_max_bidder_names;
        use auctioneer_provider::BidderName;
        use std::sync::Arc;
        use std::sync::atomic::{AtomicUsize, Ordering};

        let names: Vec<_> = (0..48_usize)
            .map(|index| BidderName::new(format!("fake_receiver_{index:02}")))
            .collect();
        let memberships: Vec<_> = names
            .iter()
            .enumerate()
            .map(|(index, name)| RequestedEntryFacts {
                original_index: index,
                receiver: ReceiverFacts {
                    original_index: index,
                    requested: name.as_str(),
                    canonical: "fake_bidder",
                },
                impression_index: 0,
            })
            .collect();
        let checked = plan([&[1], &[], &[], &[1], &[]]);
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let observed = AtomicUsize::new(0);
        let aggregate = |facts: &AggregateFacts<'_>, _actions: &mut dyn AggregateActions| {
            assert_eq!(facts.blocking_states.len(), 2);
            assert_eq!(
                facts
                    .blocking_states
                    .iter()
                    .map(|state| state.receiver_index)
                    .collect::<Vec<_>>(),
                [0, 1]
            );
            let first = facts.blocking_states[0]
                .root
                .advertiser_domains
                .unwrap()
                .unwrap();
            let second = facts.blocking_states[1]
                .root
                .advertiser_domains
                .unwrap()
                .unwrap();
            assert_eq!(first.len(), 0x0101);
            assert_eq!(second, first);
            assert!(ptr::eq(first.as_ptr(), second.as_ptr()));
            observed.fetch_add(1, Ordering::Relaxed);
            Ok(())
        };
        let instances = GeneralInstances::component_control(
            &OWNERS[1],
            Box::new(FakeGeneral {
                aggregate: Some(&aggregate),
                ..FakeGeneral::default()
            }),
        );
        let mut execution = component_driver(&checked, &clock, future(&clock), false, instances);
        let mut input = request();
        let domains: Vec<_> = (0..0x0101_usize)
            .map(|index| format!("fake-{index}.{}.example", "d".repeat(63)))
            .collect();
        input.other.insert("badv".into(), json!(domains));
        let accepted = execution
            .processed(
                &mut input,
                &memberships,
                &PrivacyContext::allow_all_no_scrub(),
                &Host::default(),
            )
            .unwrap();
        assert_eq!(accepted.keep, vec![true; 48]);
        assert_eq!(execution.blocking.len(), 48);
        let snapshot = Arc::downgrade(&execution.blocking[0].root);
        let (survivors, dropped) = apply_max_bidder_names(names.clone(), 2);
        assert_eq!(dropped.len(), 46);
        execution.retain_receivers(|index| survivors.binary_search(&names[index]).is_ok());
        assert_eq!(execution.blocking.len(), 2);
        assert_eq!(snapshot.strong_count(), 2);
        let outcome = execution.aggregate(&[]).unwrap();
        assert!(outcome.keep.is_empty());
        assert!(outcome.warnings.is_empty());
        assert_eq!(observed.load(Ordering::Relaxed), 1);
        drop(execution);
        assert!(snapshot.upgrade().is_none());
    }

    #[test]
    fn processed_retention_drops_an_earlier_owners_removed_receiver() {
        use std::sync::Arc;
        for order in [&[1, 0][..], &[0, 1][..]] {
            let checked = plan([order, &[], &[1], &[], &[]]);
            let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
            let mut execution = driver(&checked, &clock);
            let mut input = request();
            let outcome = execution
                .processed(
                    &mut input,
                    &entries(),
                    &PrivacyContext::allow_all_no_scrub(),
                    &Host::default(),
                )
                .unwrap();
            assert_eq!(outcome.keep, [false, true]);
            assert_eq!(input.other["badv"], json!(["fake_first", "fake_second"]));
            assert_eq!(execution.blocking.len(), 1);
            let state = execution.blocking.first().unwrap();
            assert!(ptr::eq(
                ptr::from_ref(state.owner),
                ptr::from_ref(&OWNERS[1])
            ));
            assert_eq!(state.receiver_index, 8);
            assert_eq!(Arc::strong_count(&state.root), 1);
        }
    }

    #[test]
    fn request_owners_without_their_own_blocking_reader_retain_nothing() {
        for (raw, final_stage) in [(&[][..], &[][..]), (&[2][..], &[1][..])] {
            let checked = plan([&[1], &[7], raw, &[], final_stage]);
            let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
            let mut execution = driver(&checked, &clock);
            let mut input = request();
            let processed = execution
                .processed(
                    &mut input,
                    &entries(),
                    &PrivacyContext::allow_all_no_scrub(),
                    &Host::default(),
                )
                .unwrap();
            assert_eq!(processed.keep, [true, true]);
            assert!(processed.warnings.is_empty());
            assert_eq!(input.other["badv"], json!(["fake_first", "fake_second"]));
            assert!(execution.blocking.is_empty());
            assert_eq!(execution.blocking.capacity(), 0);
            let outcome = execution
                .receiver(&mut input, &receiver(), &[0], disclosure(GeoMode::Pass))
                .unwrap();
            assert_eq!(outcome.decision, ReceiverDecision::Continue);
            assert!(outcome.warnings.is_empty());
            assert!(execution.blocking.is_empty());
            assert_eq!(execution.blocking.capacity(), 0);
        }
    }

    #[test]
    fn response_reader_observes_the_latest_unique_processed_and_receiver_union() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static STAGES: [GeneralStageRegistration; 5] = capabilities(&[], &[], true, true);
        static OWNER: GeneralRegistration = GeneralRegistration {
            key: "fake_driver_replacing",
            resource_contract: "fake_driver",
            stages: &STAGES,
            factory: writer,
        };
        let checked = GeneralPlan::try_new(
            &GeneralStages {
                processed_auction_request: vec![OWNER.key.to_owned()],
                bidder_request: vec![OWNER.key.to_owned()],
                raw_bidder_response: vec![OWNER.key.to_owned()],
                all_processed_bid_responses: vec![OWNER.key.to_owned()],
                ..GeneralStages::default()
            },
            slice::from_ref(&OWNER),
        )
        .unwrap();
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let raw_calls = AtomicUsize::new(0);
        let aggregate_calls = AtomicUsize::new(0);
        let processed = |_facts: &ProcessedFacts<'_>, actions: &mut dyn ProcessedActions| {
            actions.add_blocking(BlockingAddition::AdvertiserDomains(&["processed.example"]))?;
            actions.add_blocking(BlockingAddition::BannerTypes {
                impression_index: 0,
                values: &[1],
            })?;
            Ok(AuctionDecision::Continue)
        };
        let bidder = |_facts: &BidderFacts<'_>, actions: &mut dyn BidderActions| {
            actions.add_blocking(BlockingAddition::AdvertiserDomains(&["receiver.example"]))?;
            actions.add_blocking(BlockingAddition::BannerTypes {
                impression_index: 0,
                values: &[2],
            })?;
            Ok(ReceiverDecision::Continue)
        };
        let raw = |facts: &RawResponseFacts<'_>, _actions: &mut dyn RawResponseActions| {
            let state = facts.blocking_state.expect("latest owner snapshot");
            assert_eq!(state.receiver_index, facts.receiver.original_index);
            assert_latest_owner_union(state);
            raw_calls.fetch_add(1, Ordering::Relaxed);
            Ok(())
        };
        let aggregate = |facts: &AggregateFacts<'_>, _actions: &mut dyn AggregateActions| {
            assert_eq!(facts.blocking_states.len(), 2);
            assert_eq!(facts.blocking_states[0].receiver_index, 3);
            assert_eq!(facts.blocking_states[1].receiver_index, 8);
            for state in facts.blocking_states {
                assert_latest_owner_union(state);
            }
            aggregate_calls.fetch_add(1, Ordering::Relaxed);
            Ok(())
        };
        let instances = GeneralInstances::component_control(
            &OWNER,
            Box::new(FakeGeneral {
                processed: Some(&processed),
                bidder: Some(&bidder),
                raw_response: Some(&raw),
                aggregate: Some(&aggregate),
                ..FakeGeneral::default()
            }),
        );
        let mut execution = component_driver(&checked, &clock, future(&clock), false, instances);
        let mut input = request();
        input
            .other
            .insert("badv".into(), json!(["publisher.example"]));
        input.other.insert("bapp".into(), json!([]));
        input
            .other
            .insert("cattax".into(), json!("fake_wrong_type"));
        let processed_root = assert_latest_request_union(&mut execution, &mut input, &OWNER);
        assert_latest_response_union(&mut execution);
        assert_eq!(raw_calls.load(Ordering::Relaxed), 2);
        assert_eq!(aggregate_calls.load(Ordering::Relaxed), 1);
        drop(execution);
        assert!(processed_root.upgrade().is_none());
    }

    fn assert_latest_owner_union(state: &OwnBlockingState<'_>) {
        let domains: &[&str] = match state.receiver_index {
            3 => &["publisher.example", "processed.example", "receiver.example"],
            8 => &["publisher.example", "processed.example"],
            _ => panic!("foreign receiver state"),
        };
        assert_eq!(state.root.advertiser_domains, Ok(Some(domains)));
        assert_eq!(state.root.app_bundles, Ok(Some(&[][..])));
        assert_eq!(state.root.categories, Ok(None));
        assert_eq!(state.root.taxonomy, Err(MalformedBlockingField));
        assert_eq!(state.impressions.len(), 1);
        assert_eq!(state.impressions[0].original_index, 0);
        let types: &[i64] = if state.receiver_index == 3 {
            &[1, 2]
        } else {
            &[1]
        };
        assert_eq!(
            state.impressions[0].banner.as_ref().unwrap().types,
            Ok(Some(types))
        );
    }

    fn assert_latest_request_union(
        execution: &mut GeneralExecution<'_, '_>,
        input: &mut BidRequest,
        owner: &'static GeneralRegistration,
    ) -> Weak<OwnedRoot> {
        use std::sync::Arc;
        let processed_outcome = execution
            .processed(
                input,
                &entries(),
                &PrivacyContext::allow_all_no_scrub(),
                &Host::default(),
            )
            .unwrap();
        assert_eq!(processed_outcome.keep, [true, true]);
        assert!(processed_outcome.warnings.is_empty());
        assert_eq!(execution.blocking.len(), 2);
        assert!(Arc::ptr_eq(
            &execution.blocking[0].root,
            &execution.blocking[1].root
        ));
        let processed_root = Arc::downgrade(&execution.blocking[0].root);
        for _ in 0..2_usize {
            let previous = Arc::downgrade(&execution.blocking[0].root);
            let receiver_outcome = execution
                .receiver(input, &receiver(), &[0], disclosure(GeoMode::Pass))
                .unwrap();
            assert_eq!(receiver_outcome.decision, ReceiverDecision::Continue);
            assert!(receiver_outcome.warnings.is_empty());
            assert_eq!(execution.blocking.len(), 2);
            assert!(!Arc::ptr_eq(
                &execution.blocking[0].root,
                &execution.blocking[1].root
            ));
            assert_eq!(Arc::strong_count(&execution.blocking[0].root), 1);
            assert_eq!(processed_root.strong_count(), 1);
            if !Weak::ptr_eq(&previous, &processed_root) {
                assert!(previous.upgrade().is_none());
            }
        }
        assert_eq!(
            input.other["badv"],
            json!(["publisher.example", "processed.example", "receiver.example"])
        );
        let raw_backing = super::blocking_backing(&execution.blocking, owner, Some(3)).unwrap();
        assert_eq!(raw_backing.len(), 1);
        assert_eq!(raw_backing.capacity(), 1);
        assert_eq!(raw_backing[0].state.receiver_index, 3);
        assert!(
            super::blocking_backing(&execution.blocking, owner, Some(99))
                .unwrap()
                .is_empty()
        );
        drop(raw_backing);
        processed_root
    }

    fn assert_latest_response_union(execution: &mut GeneralExecution<'_, '_>) {
        let bids = [bid("fake_first_bid"), bid("fake_second_bid")];
        let [_, second] = entries();
        for (recipient, candidate) in [
            (receiver(), scoped(7, &bids[0])),
            (second.receiver, second_receiver_bid(11, &bids[1])),
        ] {
            let raw_outcome = execution.raw(&recipient, &[candidate]).unwrap();
            assert_eq!(raw_outcome.keep, [true]);
            assert!(raw_outcome.warnings.is_empty());
        }
        let aggregate_outcome = execution
            .aggregate(&[scoped(7, &bids[0]), second_receiver_bid(11, &bids[1])])
            .unwrap();
        assert_eq!(aggregate_outcome.keep, [true, true]);
        assert!(aggregate_outcome.warnings.is_empty());
    }

    #[test]
    fn response_stages_read_their_own_receiver_blocks_and_field_states() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let checked = plan([&[], &[7], &[7], &[7], &[]]);
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let raw_calls = AtomicUsize::new(0);
        let aggregate_calls = AtomicUsize::new(0);
        let bidder = |facts: &BidderFacts<'_>, actions: &mut dyn BidderActions| {
            actions.add_blocking(BlockingAddition::AdvertiserDomains(&[facts
                .receiver
                .requested]))?;
            Ok(ReceiverDecision::Continue)
        };
        let raw = |facts: &RawResponseFacts<'_>, _actions: &mut dyn RawResponseActions| {
            let state = facts
                .blocking_state
                .expect("the module retained its request state");
            assert_eq!(state.receiver_index, facts.receiver.original_index);
            assert_receiver_blocking_state(state);
            raw_calls.fetch_add(1, Ordering::Relaxed);
            Ok(())
        };
        let aggregate = |facts: &AggregateFacts<'_>, _actions: &mut dyn AggregateActions| {
            assert_eq!(facts.blocking_states.len(), 2);
            assert_eq!(facts.blocking_states[0].receiver_index, 3);
            assert_eq!(facts.blocking_states[1].receiver_index, 8);
            for state in facts.blocking_states {
                assert_receiver_blocking_state(state);
            }
            aggregate_calls.fetch_add(1, Ordering::Relaxed);
            Ok(())
        };
        let instances = GeneralInstances::component_control(
            &OWNERS[7],
            Box::new(FakeGeneral {
                bidder: Some(&bidder),
                raw_response: Some(&raw),
                aggregate: Some(&aggregate),
                ..FakeGeneral::default()
            }),
        );
        let mut execution = component_driver(&checked, &clock, future(&clock), true, instances);
        let mut first = request();
        first.other.insert("bapp".into(), json!([]));
        first
            .other
            .insert("cattax".into(), json!("fake_wrong_type"));
        let mut second = request();
        second.other.insert("bapp".into(), json!("fake_wrong_type"));
        second.other.insert("bcat".into(), json!([]));
        let [_, second_entry] = entries();
        let second_receiver = second_entry.receiver;
        for (input, recipient) in [(&mut first, receiver()), (&mut second, second_receiver)] {
            let result = execution
                .receiver(input, &recipient, &[0], disclosure(GeoMode::Pass))
                .unwrap();
            assert!(result.warnings.is_empty());
            assert_eq!(result.decision, ReceiverDecision::Continue);
        }
        let bids = [bid("fake_first_bid"), bid("fake_second_bid")];
        let first_scoped = scoped(7, &bids[0]);
        let second_scoped = second_receiver_bid(11, &bids[1]);
        assert!(
            execution
                .raw(&first_scoped.receiver, &[scoped(7, &bids[0])])
                .unwrap()
                .warnings
                .is_empty()
        );
        assert!(
            execution
                .raw(
                    &second_scoped.receiver,
                    &[second_receiver_bid(11, &bids[1])]
                )
                .unwrap()
                .warnings
                .is_empty()
        );
        assert_eq!(
            execution
                .aggregate(&[first_scoped, second_scoped])
                .unwrap()
                .keep,
            [true, true]
        );
        assert_eq!(raw_calls.load(Ordering::Relaxed), 2);
        assert_eq!(aggregate_calls.load(Ordering::Relaxed), 1);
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
        assert!(ptr::eq(
            ptr::from_ref(original.bid),
            ptr::from_ref(&bids[0])
        ));
        let raw = execution
            .raw(
                &receiver(),
                &[scoped(2, &bids[1]), original, scoped(11, &bids[2])],
            )
            .unwrap();
        assert_eq!(raw.keep, [true, false, true]);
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
    fn engine_failure_diagnostics_name_each_stage_and_respect_original_expiry() {
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let deadline = AuctionDeadline {
            deadline_at: clock
                .now_monotonic()
                .checked_add(Duration::from_millis(100))
                .unwrap(),
            source: TmaxSource::Request,
        };
        let stages = [
            GeneralStage::ProcessedAuctionRequest,
            GeneralStage::BidderRequest,
            GeneralStage::RawBidderResponse,
            GeneralStage::AllProcessedBidResponses,
            GeneralStage::AuctionResponse,
        ];
        testing_logger::setup();
        for stage in stages {
            super::record_engine_failure(&clock, deadline, stage);
        }
        testing_logger::validate(|captured| {
            assert_eq!(
                captured
                    .iter()
                    .map(|entry| entry.body.as_str())
                    .collect::<Vec<_>>(),
                [
                    "general_engine_unavailable; stage=ProcessedAuctionRequest",
                    "general_engine_unavailable; stage=BidderRequest",
                    "general_engine_unavailable; stage=RawBidderResponse",
                    "general_engine_unavailable; stage=AllProcessedBidResponses",
                    "general_engine_unavailable; stage=AuctionResponse",
                ]
            );
            assert!(
                captured
                    .iter()
                    .all(|entry| entry.target == "auctioneer::modules"
                        && entry.level == log::Level::Warn)
            );
        });
        testing_logger::setup();
        clock.advance(Duration::from_millis(100));
        for stage in [
            GeneralStage::ProcessedAuctionRequest,
            GeneralStage::BidderRequest,
        ] {
            super::record_engine_failure(&clock, deadline, stage);
        }
        testing_logger::validate(|captured| assert!(captured.is_empty()));
    }

    #[test]
    fn receiver_and_raw_diagnostics_deduplicate_across_invocations_not_auctions() {
        for _auction in 0_u8..2 {
            let checked = plan([&[], &[2, 7], &[2], &[], &[]]);
            let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
            let deadline = clock
                .now_monotonic()
                .checked_add(Duration::from_millis(100))
                .unwrap();
            let receiver_hook = |_facts: &BidderFacts<'_>, _actions: &mut dyn BidderActions| {
                Err(GeneralError::UnsupportedStage)
            };
            let raw_hook = |_facts: &RawResponseFacts<'_>,
                            _actions: &mut dyn RawResponseActions| {
                Err(GeneralError::UnsupportedStage)
            };
            let instances = GeneralInstances::component_controls(vec![
                (
                    &OWNERS[7],
                    Box::new(FakeGeneral {
                        bidder: Some(&receiver_hook),
                        ..FakeGeneral::default()
                    }),
                ),
                (
                    &OWNERS[2],
                    Box::new(FakeGeneral {
                        raw_response: Some(&raw_hook),
                        bidder: Some(&receiver_hook),
                        ..FakeGeneral::default()
                    }),
                ),
            ]);
            let mut execution = component_driver(&checked, &clock, deadline, true, instances);
            let mut input = request();
            for (index, requested) in ["fake_first", "fake_second"].into_iter().enumerate() {
                let receiver = ReceiverFacts {
                    original_index: index,
                    requested,
                    canonical: "fake_bidder",
                };
                let outcome = execution
                    .receiver(&mut input, &receiver, &[0], disclosure(GeoMode::Pass))
                    .unwrap();
                assert_eq!(
                    outcome
                        .warnings
                        .iter()
                        .map(|warning| warning.owner)
                        .collect::<Vec<_>>(),
                    ["fake_driver_response", "fake_driver_receiver"]
                );
                assert!(
                    outcome
                        .warnings
                        .iter()
                        .all(|warning| warning.kind == GeneralWarningKind::CallbackFailed
                            && warning.emit_diagnostic == (index == 0))
                );
                let raw = execution.raw(&receiver, &[]).unwrap();
                assert_eq!(raw.warnings.len(), 1);
                assert_eq!(raw.warnings[0].kind, GeneralWarningKind::CallbackFailed);
                assert_eq!(raw.warnings[0].emit_diagnostic, index == 0);
            }
            assert!(execution.first_diagnostic(
                OWNERS[7].key,
                GeneralStage::BidderRequest,
                GeneralWarningKind::InvalidAction
            ));
            assert!(execution.first_diagnostic(
                OWNERS[2].key,
                GeneralStage::RawBidderResponse,
                GeneralWarningKind::InvalidAction
            ));
            testing_logger::setup();
            for _receiver in 0_u8..2 {
                execution.record_engine_failure(GeneralStage::BidderRequest);
            }
            clock.advance(Duration::from_millis(100));
            for _receiver in 0_u8..2 {
                execution.record_engine_failure(GeneralStage::RawBidderResponse);
            }
            execution.record_engine_failure(GeneralStage::ProcessedAuctionRequest);
            testing_logger::validate(|captured| {
                assert_eq!(
                    captured
                        .iter()
                        .map(|row| row.body.as_str())
                        .collect::<Vec<_>>(),
                    [
                        "general_engine_unavailable; stage=BidderRequest",
                        "general_engine_unavailable; stage=RawBidderResponse"
                    ]
                );
                assert!(captured.iter().all(
                    |row| row.target == "auctioneer::modules" && row.level == log::Level::Warn
                ));
            });
        }
    }

    #[test]
    fn response_engine_failures_remain_visible_after_original_expiry() {
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let deadline = AuctionDeadline {
            deadline_at: clock.now_monotonic(),
            source: TmaxSource::Request,
        };
        testing_logger::setup();
        for stage in [
            GeneralStage::RawBidderResponse,
            GeneralStage::AllProcessedBidResponses,
            GeneralStage::AuctionResponse,
        ] {
            super::record_engine_failure(&clock, deadline, stage);
        }
        testing_logger::validate(|captured| {
            assert_eq!(
                captured
                    .iter()
                    .map(|row| row.body.as_str())
                    .collect::<Vec<_>>(),
                [
                    "general_engine_unavailable; stage=RawBidderResponse",
                    "general_engine_unavailable; stage=AllProcessedBidResponses",
                    "general_engine_unavailable; stage=AuctionResponse",
                ]
            );
            assert!(captured.iter().all(|row| row.target == "auctioneer::modules"
                && row.level == log::Level::Warn));
        });
    }

    #[test]
    fn denied_processed_owner_skips_general_input_and_cutoff_but_not_original_expiry() {
        for response_owner in [false, true] {
            for (deadline_ms, elapsed, oversized) in [
                (100, 0, true),
                (100, 75, false),
                (100, 75, true),
                (100, 100, true),
                (40, 0, false),
                (40, 0, true),
            ] {
                let checked = plan([&[3], &[], if response_owner { &[2] } else { &[] }, &[], &[]]);
                let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
                let deadline = clock
                    .now_monotonic()
                    .checked_add(Duration::from_millis(deadline_ms))
                    .unwrap();
                let instances =
                    construct_instances(&checked, &[], None, Vec::with_capacity(2)).unwrap();
                let mut execution = component_driver(&checked, &clock, deadline, false, instances);
                if oversized {
                    execution.limits.max_serialized_bytes = 0;
                }
                let mut input = request();
                let before = serde_json::to_value(&input).unwrap();
                clock.advance(Duration::from_millis(elapsed));
                let result = execution.processed(
                    &mut input,
                    &entries(),
                    &PrivacyContext::allow_all_no_scrub(),
                    &Host {
                        denied: Some("fake_driver_forbidden"),
                        forbid_query: elapsed >= deadline_ms,
                        ..Host::default()
                    },
                );
                if elapsed >= deadline_ms {
                    assert_eq!(result, Err(GeneralExecutionError::Expired));
                } else {
                    let outcome =
                        result.expect("a denied owner imposes no General input/window checks");
                    assert_eq!(outcome.decision, ProcessedDecision::Continue);
                    assert_eq!(outcome.keep, [true, true]);
                    warning(
                        &outcome.warnings,
                        "fake_driver_forbidden",
                        GeneralStage::ProcessedAuctionRequest,
                        GeneralWarningKind::HostExecutionDenied,
                    );
                }
                assert_eq!(serde_json::to_value(&input).unwrap(), before);
            }
        }
    }

    #[test]
    fn request_overrun_names_its_owner_before_cutoff_refusal_but_not_after_expiry() {
        for processed in [true, false] {
            for elapsed in [55, 100] {
                let checked = if processed {
                    plan([&[1], &[], &[], &[], &[]])
                } else {
                    plan([&[], &[7], &[], &[], &[]])
                };
                let owner = &OWNERS[if processed { 1 } else { 7 }];
                let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
                let deadline = clock
                    .now_monotonic()
                    .checked_add(Duration::from_millis(100))
                    .unwrap();
                let processed_hook =
                    |_facts: &ProcessedFacts<'_>, _actions: &mut dyn ProcessedActions| {
                        clock.advance(Duration::from_millis(elapsed));
                        Ok(AuctionDecision::Continue)
                    };
                let receiver_hook = |_facts: &BidderFacts<'_>, _actions: &mut dyn BidderActions| {
                    clock.advance(Duration::from_millis(elapsed));
                    Ok(ReceiverDecision::Continue)
                };
                let instances = GeneralInstances::component_control(
                    owner,
                    Box::new(FakeGeneral {
                        processed: processed.then_some(&processed_hook),
                        bidder: (!processed).then_some(&receiver_hook),
                        ..FakeGeneral::default()
                    }),
                );
                let mut execution = component_driver(&checked, &clock, deadline, true, instances);
                testing_logger::setup();
                let mut input = request();
                let failure = if processed {
                    execution
                        .processed(
                            &mut input,
                            &entries(),
                            &PrivacyContext::allow_all_no_scrub(),
                            &Host::default(),
                        )
                        .err()
                } else {
                    execution
                        .receiver(&mut input, &receiver(), &[0], disclosure(GeoMode::Pass))
                        .err()
                };
                assert_eq!(
                    failure,
                    Some(if elapsed == 100 {
                        GeneralExecutionError::Expired
                    } else {
                        GeneralExecutionError::WindowUnavailable
                    })
                );
                testing_logger::validate(|captured| {
                    assert_eq!(captured.len(), usize::from(elapsed != 100));
                    if elapsed != 100 {
                        assert_eq!(captured[0].target, "auctioneer::modules");
                        assert_eq!(captured[0].level, log::Level::Warn);
                        assert_eq!(
                            captured[0].body,
                            if processed {
                                "general_work_limit_exceeded; stage=ProcessedAuctionRequest; owner=fake_driver_writer"
                            } else {
                                "general_work_limit_exceeded; stage=BidderRequest; owner=fake_driver_receiver"
                            }
                        );
                    }
                });
            }
        }
    }

    #[test]
    fn response_empty_taxonomy_and_deal_are_absent_only_in_the_module_view() {
        for (taxonomy, deal, expected_taxonomy, expected_deal) in [
            (0_i64, "", None, None),
            (500_i64, "fake_deal", Some(500_i64), Some("fake_deal")),
        ] {
            let mut input = bid("fake_bid");
            input.bid.other.insert("cattax".into(), json!(taxonomy));
            input.bid.deal_id = Some(deal.into());
            let before = serde_json::to_value(&input.bid).unwrap();
            let scoped = [scoped(7, &input)];
            let backing = super::candidate_backing(&scoped, None, true).unwrap();
            let facts = super::candidates(&scoped, &backing, &[true]).unwrap();
            assert_eq!(facts.len(), 1);
            assert_eq!(facts[0].taxonomy, expected_taxonomy);
            assert_eq!(facts[0].deal_id, expected_deal);
            assert_eq!(serde_json::to_value(&input.bid).unwrap(), before);
        }
    }

    #[test]
    fn denied_receiver_owner_skips_general_limits_but_not_original_expiry() {
        let checked = plan([&[], &[7], &[], &[], &[]]);
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let deadline = clock
            .now_monotonic()
            .checked_add(Duration::from_millis(100))
            .unwrap();
        let mut execution = driver(&checked, &clock);
        execution.deadline.deadline_at = deadline;
        let mut input = request();
        let processed = execution
            .processed(
                &mut input,
                &entries(),
                &PrivacyContext::allow_all_no_scrub(),
                &Host {
                    denied: Some("fake_driver_receiver"),
                    ..Host::default()
                },
            )
            .unwrap();
        assert_eq!(processed.decision, ProcessedDecision::Continue);
        assert!(execution.disclosures.is_empty());
        execution.receiver_limits.max_serialized_bytes = 0;
        let before = serde_json::to_value(&input).unwrap();
        clock.advance(Duration::from_millis(75));
        let skipped = execution
            .receiver(&mut input, &receiver(), &[0], disclosure(GeoMode::Pass))
            .unwrap();
        assert_eq!(skipped.decision, ReceiverDecision::Continue);
        assert!(skipped.warnings.is_empty());
        assert_eq!(serde_json::to_value(&input).unwrap(), before);
        clock.advance(Duration::from_millis(25));
        assert_eq!(
            execution.receiver(&mut input, &receiver(), &[0], disclosure(GeoMode::Pass)),
            Err(GeneralExecutionError::Expired)
        );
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
        let outcome = execution.raw(&receiver(), &[scoped(7, &input)]).unwrap();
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
    fn driver_malformed_candidate_metadata_rejects_only_that_bid() {
        let checked = plan([&[], &[], &[2], &[], &[]]);
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let mut execution = ready_driver(&checked, &clock, future(&clock));
        let mut input = bid("fake_invalid_attribute");
        input.bid.other.insert("attr".into(), json!([u64::MAX]));
        assert_eq!(input.bid.other["attr"], json!([u64::MAX]));
        let outcome = execution.raw(&receiver(), &[scoped(7, &input)]).unwrap();
        assert_eq!(outcome.keep, [false]);
        assert_eq!(outcome.warnings.len(), 1);
        assert_eq!(outcome.warnings[0].kind, GeneralWarningKind::InvalidAction);
    }

    fn continue_response(_settings: Option<&SettingsMap>) -> Box<dyn GeneralModule + '_> {
        create_general_with_program(FakeGeneralProgram::default())
    }

    #[test]
    fn response_metadata_null_elements_are_view_only_pbs_values() {
        for mixed in [false, true] {
            let mut candidate = bid("fake_null_metadata");
            candidate.bid.other.extend(
                if mixed {
                    json!({"adomain": [null, "fake_blocked.example"],
                        "cat": [null, "fake_category"], "attr": [null, 9_i64]})
                } else {
                    json!({"adomain": [null], "cat": [null], "attr": [null]})
                }
                .as_object()
                .unwrap()
                .clone(),
            );
            let before = serde_json::to_value(&candidate.bid).unwrap();
            assert!(super::candidate_metadata_supported(&candidate));
            let scope = [scoped(7, &candidate)];
            for ordered in [false, true] {
                let backing = super::candidate_backing(&scope, None, ordered).unwrap();
                let facts = super::candidates(&scope, &backing, &[true]).unwrap();
                assert_eq!(facts.len(), 1);
                let projected = facts.first().unwrap();
                let domains: &[&str] = if mixed {
                    &["", "fake_blocked.example"]
                } else {
                    &[""]
                };
                let categories: &[&str] = if mixed { &["", "fake_category"] } else { &[""] };
                let attributes: &[i64] = if mixed { &[0, 9] } else { &[0] };
                assert_eq!(projected.advertiser_domains, Some(domains));
                assert_eq!(projected.categories, Some(categories));
                assert_eq!(projected.attributes, Some(attributes));
                assert_eq!(serde_json::to_value(&candidate.bid).unwrap(), before);
            }
        }
    }

    fn has_blocked_metadata(candidate: &CandidateFacts<'_>) -> bool {
        candidate
            .advertiser_domains
            .is_some_and(|values| values.contains(&"fake_blocked.example"))
            || candidate
                .categories
                .is_some_and(|values| values.contains(&"fake_category"))
            || candidate
                .attributes
                .is_some_and(|values| values.contains(&9))
    }

    #[test]
    fn response_metadata_mixed_nulls_remain_blockable_and_wrong_types_bid_local() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let checked = plan([&[], &[], &[2], &[2], &[]]);
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        for (key, blocked) in [
            ("adomain", json!("fake_blocked.example")),
            ("cat", json!("fake_category")),
            ("attr", json!(9_i64)),
        ] {
            for null_first in [false, true] {
                let blocked_views = AtomicUsize::new(0);
                let raw = |facts: &RawResponseFacts<'_>, actions: &mut dyn RawResponseActions| {
                    for candidate in facts.candidates {
                        if has_blocked_metadata(candidate) {
                            blocked_views.fetch_add(1, Ordering::Relaxed);
                            actions.exclude(&[candidate.original_index])?;
                        }
                    }
                    Ok(())
                };
                let aggregate = |facts: &AggregateFacts<'_>, actions: &mut dyn AggregateActions| {
                    for candidate in facts.candidates {
                        if has_blocked_metadata(candidate) {
                            blocked_views.fetch_add(1, Ordering::Relaxed);
                            actions.exclude(&[candidate.original_index])?;
                        }
                    }
                    Ok(())
                };
                let instances = GeneralInstances::component_control(
                    &OWNERS[2],
                    Box::new(FakeGeneral {
                        raw_response: Some(&raw),
                        aggregate: Some(&aggregate),
                        ..FakeGeneral::default()
                    }),
                );
                let mut execution =
                    component_driver(&checked, &clock, future(&clock), true, instances);
                let mut mixed = bid("fake_mixed_null");
                mixed.bid.other.insert(
                    key.into(),
                    if null_first {
                        json!([null, blocked])
                    } else {
                        json!([blocked, null])
                    },
                );
                let mut wrong = bid("fake_wrong_element");
                wrong
                    .bid
                    .other
                    .insert(key.into(), json!([null, {"fake_wrong_type": true}]));
                let sibling = bid("fake_valid_sibling");
                let before = [
                    serde_json::to_value(&mixed.bid).unwrap(),
                    serde_json::to_value(&wrong.bid).unwrap(),
                ];
                let scope = [scoped(2, &mixed), scoped(7, &wrong), scoped(11, &sibling)];
                assert_eq!(
                    execution.raw(&receiver(), &scope).unwrap().keep,
                    [false, false, true]
                );
                assert_eq!(
                    execution.aggregate(&scope).unwrap().keep,
                    [false, false, true]
                );
                assert_eq!(blocked_views.load(Ordering::Relaxed), 2, "{key}");
                assert_eq!(serde_json::to_value(&mixed.bid).unwrap(), before[0]);
                assert_eq!(serde_json::to_value(&wrong.bid).unwrap(), before[1]);
            }
        }
    }

    #[test]
    fn response_metadata_preserves_siblings_and_unknown_integer_codes() {
        static REGISTRY: [GeneralRegistration; 1] = [GeneralRegistration {
            key: "fake_response_metadata",
            resource_contract: "fake_driver",
            stages: &PLAIN,
            factory: continue_response,
        }];
        let checked = GeneralPlan::try_new(
            &GeneralStages {
                raw_bidder_response: vec!["fake_response_metadata".into()],
                all_processed_bid_responses: vec!["fake_response_metadata".into()],
                ..GeneralStages::default()
            },
            &REGISTRY,
        )
        .unwrap();
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        for key in ["adomain", "cat", "attr", "cattax"] {
            let mut malformed = bid("fake_malformed_metadata");
            malformed
                .bid
                .other
                .insert(key.into(), json!({"fake_wrong_type": true}));
            let valid = bid("fake_valid_metadata");
            let before = serde_json::to_value(&malformed.bid).unwrap();
            let mut execution = ready_driver(&checked, &clock, future(&clock));
            let raw = execution
                .raw(&receiver(), &[scoped(7, &malformed), scoped(11, &valid)])
                .unwrap();
            assert_eq!(raw.keep, [false, true], "raw {key}");
            let aggregate = execution
                .aggregate(&[scoped(7, &malformed), scoped(11, &valid)])
                .unwrap();
            assert_eq!(aggregate.keep, [false, true], "aggregate {key}");
            assert_eq!(serde_json::to_value(&malformed.bid).unwrap(), before);
            assert!(raw.warnings.is_empty());
            assert!(aggregate.warnings.is_empty());
        }
        for metadata in [
            json!({"adomain": [], "cat": [], "attr": []}),
            json!({"adomain": null, "cat": null, "attr": null, "cattax": null}),
            json!({"adomain": [""], "cat": [""], "attr": [24_i64, 500_i64], "cattax": 500_i64}),
        ] {
            let mut candidate = bid("fake_compatible_metadata");
            candidate
                .bid
                .other
                .extend(metadata.as_object().unwrap().clone());
            let mut execution = ready_driver(&checked, &clock, future(&clock));
            assert_eq!(
                execution
                    .raw(&receiver(), &[scoped(7, &candidate)])
                    .unwrap()
                    .keep,
                [true]
            );
            assert_eq!(
                execution.aggregate(&[scoped(7, &candidate)]).unwrap().keep,
                [true]
            );
        }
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
                .receiver(&mut input, &receiver(), &[0], disclosure(GeoMode::Coarsen))
                .unwrap()
                .decision,
            ReceiverDecision::Continue
        );
        assert_eq!(serde_json::to_value(&input).unwrap(), before);
        assert_eq!(
            execution
                .receiver(&mut input, &receiver(), &[0], disclosure(GeoMode::Pass))
                .unwrap()
                .decision,
            ReceiverDecision::RejectReceiver
        );
        assert_eq!(serde_json::to_value(&input).unwrap(), before);
    }

    #[test]
    fn driver_expiry_preserves_earlier_processed_commits_and_warnings() {
        let checked = plan([&[1, 0, 2], &[], &[], &[], &[]]);
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let deadline = future(&clock);
        let remaining = deadline
            .checked_duration_since(clock.now_monotonic())
            .unwrap();
        let expiring = |_facts: &ProcessedFacts<'_>, actions: &mut dyn ProcessedActions| {
            actions.exclude(&[1])?;
            clock.advance(remaining);
            Ok(AuctionDecision::Continue)
        };
        let instances = GeneralInstances::component_controls(vec![
            (&OWNERS[1], writer(None)),
            (&OWNERS[0], mask(None)),
            (
                &OWNERS[2],
                Box::new(FakeGeneral {
                    processed: Some(&expiring),
                    ..FakeGeneral::default()
                }),
            ),
        ]);
        let mut execution = component_driver(&checked, &clock, deadline, false, instances);
        let mut input = request();
        assert!(input.other.get("badv").is_none());
        assert_eq!(entries().len(), 2);
        assert_eq!(
            execution.processed(
                &mut input,
                &entries(),
                &PrivacyContext::allow_all_no_scrub(),
                &Host::default()
            ),
            Err(GeneralExecutionError::Expired)
        );
        assert_eq!(input.other["badv"], json!(["fake_first", "fake_second"]));
        let committed = execution.take_processed_outcome().unwrap();
        assert_eq!(committed.decision, ProcessedDecision::Continue);
        assert_eq!(committed.keep, [false, true]);
        warning(
            &committed.warnings,
            "fake_driver_mask",
            GeneralStage::ProcessedAuctionRequest,
            GeneralWarningKind::PreDispatchDrop,
        );
        let [prior_warning] = committed.warnings.as_slice() else {
            panic!("one prior warning expected");
        };
        assert_eq!(prior_warning.receiver_index, Some(3));
        assert_eq!(execution.take_processed_outcome(), None);
    }

    #[test]
    fn driver_expiry_preserves_earlier_receiver_commits_and_warnings() {
        let checked = plan([&[], &[7, 5, 2], &[], &[], &[]]);
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let deadline = future(&clock);
        let remaining = deadline
            .checked_duration_since(clock.now_monotonic())
            .unwrap();
        let failing = |_facts: &BidderFacts<'_>, _actions: &mut dyn BidderActions| {
            Err(GeneralError::UnsupportedStage)
        };
        let expiring = |_facts: &BidderFacts<'_>, _actions: &mut dyn BidderActions| {
            clock.advance(remaining);
            Ok(ReceiverDecision::RejectReceiver)
        };
        let instances = GeneralInstances::component_controls(vec![
            (&OWNERS[7], receiver_writer(None)),
            (
                &OWNERS[5],
                Box::new(FakeGeneral {
                    bidder: Some(&failing),
                    ..FakeGeneral::default()
                }),
            ),
            (
                &OWNERS[2],
                Box::new(FakeGeneral {
                    bidder: Some(&expiring),
                    ..FakeGeneral::default()
                }),
            ),
        ]);
        let mut execution = component_driver(&checked, &clock, deadline, true, instances);
        let mut input = request();
        assert!(input.other.get("badv").is_none());
        assert_eq!(
            execution.receiver(&mut input, &receiver(), &[0], disclosure(GeoMode::Pass)),
            Err(GeneralExecutionError::Expired)
        );
        assert_eq!(input.other["badv"], json!(["fake_first"]));
        let committed = execution.take_receiver_outcome().unwrap();
        assert_eq!(committed.decision, ReceiverDecision::Continue);
        warning(
            &committed.warnings,
            "fake_driver_final",
            GeneralStage::BidderRequest,
            GeneralWarningKind::CallbackFailed,
        );
        let [prior_warning] = committed.warnings.as_slice() else {
            panic!("one prior warning expected");
        };
        assert_eq!(prior_warning.receiver_index, Some(3));
        assert_eq!(execution.take_receiver_outcome(), None);
    }

    #[test]
    fn driver_derived_reads_keep_inactive_stages_and_required_fact_skips() {
        let checked = plan([&[6, 4], &[], &[], &[], &[]]);
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        for (denied, expected_geo) in [(None, true), (Some("fake_driver_precise"), false)] {
            let mut execution = driver(&checked, &clock);
            let mut input = request();
            input.user = None;
            assert!(input.user.is_none());
            let outcome = execution
                .processed(
                    &mut input,
                    &entries(),
                    &PrivacyContext::allow_all_no_scrub(),
                    &Host {
                        denied,
                        ..Host::default()
                    },
                )
                .unwrap();
            assert_eq!(outcome.decision, ProcessedDecision::Continue);
            assert_eq!(outcome.keep, [true, true]);
            let reads = execution.derived_reads();
            assert!(reads.ids());
            assert!(!reads.user_fpd());
            assert!(!reads.tids());
            assert_eq!(reads.exact_geo(), expected_geo);
        }
    }

    #[test]
    fn driver_root_and_receiver_limits_remain_independent() {
        let checked = plan([&[1], &[7], &[1], &[], &[]]);
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let mut execution = driver(&checked, &clock);
        execution.receiver_limits.max_serialized_bytes = 0;
        let mut input = request();
        assert!(input.other.get("badv").is_none());
        let processed = execution
            .processed(
                &mut input,
                &entries(),
                &PrivacyContext::allow_all_no_scrub(),
                &Host::default(),
            )
            .unwrap();
        assert_eq!(processed.decision, ProcessedDecision::Continue);
        assert_eq!(processed.keep, [true, true]);
        assert!(processed.warnings.is_empty());
        assert_eq!(input.other["badv"], json!(["fake_first", "fake_second"]));
        assert_eq!(execution.blocking.len(), 2);
        let first_state = execution
            .blocking
            .iter()
            .find(|state| state.receiver_index == 3)
            .unwrap();
        assert!(ptr::eq(
            ptr::from_ref(first_state.owner),
            ptr::from_ref(&OWNERS[1])
        ));
        assert_eq!(
            first_state
                .root
                .domains
                .as_ref()
                .unwrap()
                .as_ref()
                .unwrap()
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["fake_first", "fake_second"]
        );
        assert_eq!(
            execution.receiver(&mut input, &receiver(), &[0], disclosure(GeoMode::Pass)),
            Err(GeneralExecutionError::CapacityUnavailable)
        );
        assert_eq!(input.other["badv"], json!(["fake_first", "fake_second"]));
        let mut receiver_only = ready_driver(&checked, &clock, future(&clock));
        receiver_only.limits.max_serialized_bytes = 0;
        let mut receiver_input = request();
        assert!(receiver_input.other.get("badv").is_none());
        let received = receiver_only
            .receiver(
                &mut receiver_input,
                &receiver(),
                &[0],
                disclosure(GeoMode::Pass),
            )
            .unwrap();
        assert_eq!(received.decision, ReceiverDecision::Continue);
        assert!(received.warnings.is_empty());
        assert_eq!(receiver_input.other["badv"], json!(["fake_first"]));
    }

    #[test]
    fn driver_response_only_initializes_without_request_timing() {
        let checked = plan([&[], &[], &[2, 6], &[2], &[2]]);
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let mut execution = driver(&checked, &clock);
        execution.request_timing = None;
        let mut input = request();
        let before = serde_json::to_value(&input).unwrap();
        assert_eq!(
            execution.instances.get(&OWNERS[2]).err(),
            Some(GeneralError::UnsupportedStage)
        );
        let initialized = execution
            .processed(
                &mut input,
                &entries(),
                &PrivacyContext::allow_all_no_scrub(),
                &Host::default(),
            )
            .unwrap();
        assert_eq!(initialized.decision, ProcessedDecision::Continue);
        assert_eq!(initialized.keep, [true, true]);
        assert!(initialized.warnings.is_empty());
        assert_eq!(serde_json::to_value(&input).unwrap(), before);
        assert_eq!(
            execution.instances.get(&OWNERS[2]).err(),
            Some(GeneralError::UnsupportedStage)
        );
        assert!(execution.derived_reads().exact_geo());
        assert!(!execution.derived_reads().ids());
        clock.advance(
            future(&clock)
                .checked_duration_since(clock.now_monotonic())
                .unwrap(),
        );
        let bids = [bid("fake_seven"), bid("fake_two"), bid("fake_eleven")];
        assert_eq!(bids.len(), 3);
        let raw = execution
            .raw(
                &receiver(),
                &[
                    scoped(2, &bids[1]),
                    scoped(7, &bids[0]),
                    scoped(11, &bids[2]),
                ],
            )
            .unwrap();
        assert_eq!(raw.keep, [true, false, true]);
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
    fn driver_response_only_initialization_needs_live_time_not_request_reserves() {
        let checked = plan([&[], &[], &[6], &[], &[]]);
        let clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
        let mut expired = driver(&checked, &clock);
        expired.request_timing = None;
        expired.deadline.deadline_at = clock.now_monotonic();
        let mut input = request();
        let before = serde_json::to_value(&input).unwrap();
        assert_eq!(
            expired.processed(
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
        let requested = timing();
        let reserves = Duration::from_millis(requested.minimum_bidder_window_ms)
            .checked_add(Duration::from_millis(requested.construction_allowance_ms))
            .unwrap();
        for (request_timing, remaining) in [
            (Some(timing()), Duration::from_nanos(1)),
            (Some(timing()), reserves),
            (None, Duration::from_nanos(1)),
        ] {
            let mut execution = driver(&checked, &clock);
            execution.request_timing = request_timing;
            execution.deadline.deadline_at = clock.now_monotonic().checked_add(remaining).unwrap();
            let initialized = execution
                .processed(
                    &mut input,
                    &entries(),
                    &PrivacyContext::allow_all_no_scrub(),
                    &Host::default(),
                )
                .unwrap();
            assert_eq!(initialized.decision, ProcessedDecision::Continue);
            assert_eq!(initialized.keep, [true, true]);
            assert!(initialized.warnings.is_empty());
            assert!(execution.derived_reads().exact_geo());
            assert_eq!(
                execution.instances.get(&OWNERS[6]).err(),
                Some(GeneralError::UnsupportedStage)
            );
            assert_eq!(serde_json::to_value(&input).unwrap(), before);
        }
    }
}
