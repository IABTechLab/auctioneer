//! Original attribution and bounded General handoffs inside the one auction driver.

use super::{PreparedSlot, analytics::AnalyticsReceivers, receiver_scrub_decisions};
use crate::alias::AliasMap;
use crate::bookkeeping::BookkeepingBudget;
use crate::context::AuctionContext;
use crate::debug::{DebugPermission, account_denied_warning};
use crate::enrichment::execution::{
    EnrichmentExecutionError, EnrichmentExecutionInput, EnrichmentOutcome,
    execute as execute_enrichment,
};
use crate::fanout::TransportReach;
use crate::general::execution::{
    FinalOutcome, GeneralExecution, GeneralExecutionError, GeneralExecutionInput, GeneralWarning,
    GeneralWarningKind, ProcessedDecision, ReceiverOutcome, ScopedBid,
    candidate_metadata_supported, record_engine_failure,
};
use crate::module_timing::{EnrichedConstruction, ModuleTimingError, request_stage_cutoff};
use crate::response::{BidderResultBundle, ErrorEntry};
use crate::scrub::decision::Disclosure;
use crate::split::BidderParticipation;
use crate::targeting::Winner;
use crate::tmax::{TmaxResolution, resolve_tmax};
use crate::{AuctionDeadline, AuctionError, AuctionPlan, BidderCallResult};
use auctioneer_config_data::modules::{GeneralStage, ModuleRequestTiming};
use auctioneer_config_data::types::IpKeepBits;
use auctioneer_openrtb::types::bid_request::BidRequest;
use auctioneer_privacy::module_decision::DerivedReadSet;
use auctioneer_privacy::{
    BidderDecision, Component, HostRestrictionSource, HostRestrictions, PrivacyContext,
};
use auctioneer_provider::general::GeneralPlan;
use auctioneer_provider::general::{ReceiverFacts, RequestedEntryFacts};
use auctioneer_provider::module_resources::ModuleExecutionSelection;
use auctioneer_provider::{BidderName, CallBudget};
use auctioneer_runtime::{
    ChargeKind, Clock, MonotonicInstant, ResourceError, checked_allocation_capacity,
};
use std::collections::BTreeMap;
use std::ptr;
use std::time::Duration;

fn plans_match(actual: Option<&GeneralPlan>, selected: Option<&GeneralPlan>) -> bool {
    match (actual, selected) {
        (None, None) => true,
        (Some(actual_plan), Some(selected_plan)) => ptr::eq(actual_plan, selected_plan),
        _ => false,
    }
}

pub(super) fn admit_execution(
    ctx: &AuctionContext<'_>,
    plan: &AuctionPlan,
) -> Result<(), AuctionError> {
    if !plans_match(
        plan.general_plan(),
        ctx.modules.and_then(|input| input.selection().general),
    ) {
        return Err(unavailable());
    }
    if let Some(input) = ctx.modules {
        input
            .resources()
            .admit_execution(input.selection())
            .map_err(|_error| unavailable())?;
        let receipt = ctx.projection_reservation.ok_or_else(unavailable)?;
        if ctx.construction_limits.is_none() || ctx.response_reservation.is_none() {
            return Err(unavailable());
        }
        if ((!input.selection().enrichment.is_empty() || !input.selection().analytics.is_empty())
            && ctx.host_restrictions.is_none()
            && input.selection().general.is_none_or(|general| {
                [
                    GeneralStage::ProcessedAuctionRequest,
                    GeneralStage::BidderRequest,
                    GeneralStage::RawBidderResponse,
                    GeneralStage::AllProcessedBidResponses,
                    GeneralStage::AuctionResponse,
                ]
                .iter()
                .all(|stage| general.for_stage(*stage).is_empty())
            }))
            || (!input.selection().enrichment.is_empty()
                && (ctx.fanout.module_transport().is_none() || input.request_timing().is_none()))
        {
            return Err(unavailable());
        }
        receipt.ensure_capacity(
            ChargeKind::Projection,
            input.resources().catalog_costs().context_per_auction_bytes,
        )?;
    }
    Ok(())
}

pub(super) fn capture_host(
    ctx: &AuctionContext<'_>,
    request: &BidRequest,
) -> (Option<ModuleHostSnapshot>, bool) {
    let result = ctx
        .modules
        .map(|input| {
            let deadline = resolve_tmax(
                request.tmax.and_then(|value| u64::try_from(value).ok()),
                ctx.host,
                ctx.request_start,
            )?
            .with_outer_deadline(ctx.outer_deadline)
            .deadline;
            let selection = input.selection();
            let window = HostReadWindow::new(
                ctx.clock,
                deadline,
                None,
                input.resources().envelope().maximum_sync_duration,
            )?;
            ModuleHostSnapshot::capture(
                selection,
                ctx.host_restrictions,
                window,
                input.request_timing(),
            )
        })
        .transpose();
    match result {
        Ok(snapshot) => (snapshot, false),
        Err(_error) => (None, true),
    }
}

pub(super) fn capture_analytics(
    ctx: &AuctionContext<'_>,
    live: &[BidderName],
) -> Result<Option<AnalyticsReceivers>, AuctionError> {
    if !ctx.analytics_admitted {
        return Ok(None);
    }
    let limits = ctx.construction_limits.ok_or_else(unavailable)?;
    AnalyticsReceivers::capture(
        live,
        usize::try_from(limits.max_nodes).map_err(|_error| ResourceError::CapacityOverflow)?,
    )
    .map(Some)
    .map_err(|_error| AuctionError::Internal("module outcome attribution unavailable".into()))
}

pub(super) fn record_analytics(
    receivers: Option<&mut AnalyticsReceivers>,
    slots: &[PreparedSlot],
    results: &[BidderCallResult],
) -> Result<(), AuctionError> {
    if let Some(attribution) = receivers {
        for slot in slots {
            if let Some(index) = slot.call_index {
                let result = results.get(index).ok_or_else(|| {
                    AuctionError::Internal("module outcome attribution unavailable".into())
                })?;
                if result.transport_reach != TransportReach::Reached {
                    continue;
                }
                attribution
                    .record(&slot.bidder, result.result.is_ok())
                    .map_err(|_error| {
                        AuctionError::Internal("module outcome attribution unavailable".into())
                    })?;
            }
        }
    }
    Ok(())
}

pub(super) struct RequestModuleInput<'view, 'run, 'budget> {
    pub ctx: &'run AuctionContext<'budget>,
    pub plan: &'run AuctionPlan,
    pub request: &'view BidRequest,
    pub privacy: &'view PrivacyContext,
    pub host: Option<&'view dyn HostRestrictionSource>,
    pub host_failed: bool,
}

pub(super) struct RequestModuleState<'view> {
    pub root: &'view mut Option<Box<BidRequest>>,
    pub participation: &'view mut BidderParticipation,
    pub live: &'view mut Vec<BidderName>,
    pub bookkeeping: &'view mut BookkeepingBudget,
    pub bundles: &'view mut BTreeMap<BidderName, BidderResultBundle>,
}

/// Existing owned stage results only; nothing borrows the caller's request root.
pub(super) struct RequestModuleOutput<'run, 'budget> {
    pub construction: EnrichmentConstruction,
    pub warnings: Vec<ErrorEntry>,
    pub tmax: Option<TmaxResolution>,
    pub general: Option<Box<GeneralExecution<'run, 'budget>>>,
    pub scope: Option<Box<OriginalModuleScope>>,
    pub reads: DerivedReadSet,
    pub reject_general: bool,
}

/// A skipped optional stage is not a failed construction window. In particular,
/// the latter cannot silently return to the unstamped bidder dispatch path.
pub(super) enum EnrichmentConstruction {
    Skipped,
    Ready(EnrichedConstruction),
    WindowUnavailable,
}

impl EnrichmentConstruction {
    pub(super) fn permits_construction(&self) -> bool {
        !matches!(self, Self::WindowUnavailable)
    }

    pub(super) fn for_bidders(&self, original: &TmaxResolution) -> TmaxResolution {
        TmaxResolution {
            bidder_visible_tmax_ms: match self {
                Self::Ready(stamp) => stamp.bidder_visible_tmax_ms(),
                Self::Skipped | Self::WindowUnavailable => original.bidder_visible_tmax_ms,
            },
            deadline: original.deadline,
        }
    }

    pub(super) fn check_dispatch(
        self,
        now: MonotonicInstant,
        has_calls: bool,
    ) -> Result<(), ModuleTimingError> {
        match self {
            Self::Ready(stamp) if has_calls => stamp.check_dispatch(now).map(|_tmax| ()),
            Self::Skipped | Self::Ready(_) => Ok(()),
            Self::WindowUnavailable => Err(ModuleTimingError::WindowUnavailable),
        }
    }
}

fn general_host_answer_missing(input: &RequestModuleInput<'_, '_, '_>) -> bool {
    let Some(host) = input.host else {
        return false;
    };
    input.plan.general_plan().is_some_and(|plan| {
        [
            GeneralStage::ProcessedAuctionRequest,
            GeneralStage::BidderRequest,
            GeneralStage::RawBidderResponse,
            GeneralStage::AllProcessedBidResponses,
            GeneralStage::AuctionResponse,
        ]
        .iter()
        .flat_map(|stage| plan.for_stage(*stage))
        .any(|owner| {
            host.module_restrictions(Component::General(owner.key))
                .is_none()
        })
    })
}

impl<'run, 'budget: 'run> RequestModuleOutput<'run, 'budget> {
    pub(super) fn new() -> Self {
        Self {
            construction: EnrichmentConstruction::Skipped,
            warnings: Vec::new(),
            tmax: None,
            general: None,
            scope: None,
            reads: DerivedReadSet::from_requirements([]),
            reject_general: false,
        }
    }

    pub(super) fn run_general(
        &mut self,
        input: &RequestModuleInput<'_, 'run, 'budget>,
        state: &mut RequestModuleState<'_>,
    ) -> Result<(), AuctionError> {
        let active = input.plan.general_plan().is_some()
            || input
                .ctx
                .modules
                .is_some_and(|module| !module.selection().enrichment.is_empty());
        if !active {
            return Ok(());
        }
        let resolved = resolve_tmax(
            input
                .request
                .tmax
                .and_then(|value| u64::try_from(value).ok()),
            input.ctx.host,
            input.ctx.request_start,
        )?
        .with_outer_deadline(input.ctx.outer_deadline);
        self.reject_general = input.host_failed && input.plan.general_plan().is_some();
        match general_driver(input.ctx, input.plan, resolved.deadline) {
            Ok(driver) => self.general = driver.map(Box::new),
            Err(_error) => {
                self.reject_general = true;
                if !general_host_answer_missing(input) {
                    record_engine_failure(
                        input.ctx.clock,
                        resolved.deadline,
                        GeneralStage::ProcessedAuctionRequest,
                    );
                }
            }
        }
        let underlying = input.request;
        *state.root = Some(Box::new(underlying.clone()));
        self.processed(input, state)?;
        self.tmax = Some(resolved);
        Ok(())
    }

    fn processed(
        &mut self,
        input: &RequestModuleInput<'_, 'run, 'budget>,
        state: &mut RequestModuleState<'_>,
    ) -> Result<(), AuctionError> {
        let Some(driver) = self.general.as_mut() else {
            return Ok(());
        };
        state.participation.retain_receivers(state.live);
        let scope = OriginalModuleScope::capture(state.participation)?;
        let entries = scope.requested(&input.plan.aliases.map)?;
        let processed = if let Some(restrictions) = input.host {
            driver.processed(
                state.root.as_deref_mut().ok_or_else(unavailable)?,
                &entries,
                input.privacy,
                restrictions,
            )
        } else {
            Err(GeneralExecutionError::Unavailable)
        };
        drop(entries);
        let (processed_outcome, failure) = match processed {
            Ok(outcome) => (Some(outcome), None),
            Err(error) => (driver.take_processed_outcome(), Some(error)),
        };
        if let Some(outcome) = processed_outcome {
            self.reject_general |= !matches!(outcome.decision, ProcessedDecision::Continue);
            if matches!(outcome.decision, ProcessedDecision::Continue) {
                state.participation.retain_entries(&outcome.keep)?;
                state
                    .live
                    .retain(|name| state.participation.bidder_imps().contains_key(name));
            }
            if !matches!(outcome.decision, ProcessedDecision::HostUnavailable) {
                append_warnings(
                    &outcome.warnings,
                    &scope,
                    state.bookkeeping,
                    state.bundles,
                    &mut self.warnings,
                )?;
            }
        }
        self.reject_general |= failure.is_some_and(|error| error != GeneralExecutionError::Expired);
        if failure.is_some_and(|error| error != GeneralExecutionError::Expired)
            && !general_host_answer_missing(input)
        {
            driver.record_engine_failure(GeneralStage::ProcessedAuctionRequest);
        }
        self.reads = driver.derived_reads();
        self.scope = Some(Box::new(scope));
        Ok(())
    }

    pub(super) fn rejection(&self, clock: &dyn Clock) -> Option<TmaxResolution> {
        let resolved = self.tmax.as_ref()?;
        if self.reject_general && clock.now_monotonic() < resolved.deadline.deadline_at {
            // Copy timing scalars without borrowing the independently moved warnings.
            return Some(TmaxResolution {
                bidder_visible_tmax_ms: resolved.bidder_visible_tmax_ms,
                deadline: resolved.deadline,
            });
        }
        None
    }

    pub(super) async fn enrich(
        &mut self,
        input: &RequestModuleInput<'_, 'run, 'budget>,
        call_budget: &CallBudget,
        root: &mut Option<Box<BidRequest>>,
        bookkeeping: &mut BookkeepingBudget,
    ) -> Result<(), AuctionError> {
        let ctx = input.ctx;
        let Some(module) = ctx
            .modules
            .filter(|module| !module.selection().enrichment.is_empty())
        else {
            return Ok(());
        };
        let resolved = self.tmax.as_ref().ok_or_else(unavailable)?;
        if ctx.clock.now_monotonic() >= resolved.deadline.deadline_at {
            return Ok(());
        }
        let timing = module.request_timing().ok_or_else(unavailable)?;
        let limits = ctx.construction_limits.ok_or_else(unavailable)?;
        let request = root.as_deref_mut().ok_or_else(unavailable)?;
        let outcome = match execute_enrichment(
            request,
            EnrichmentExecutionInput {
                owners: module.selection().enrichment,
                settings: module.selection().settings.enrichment,
                privacy: input.privacy,
                restrictions: input.host.ok_or_else(unavailable)?,
                transport: ctx.fanout.module_transport().ok_or_else(unavailable)?,
                clock: ctx.clock,
                deadline: resolved.deadline,
                timing,
                limits,
                call_budget,
                maximum_sync_duration: module.resources().envelope().maximum_sync_duration,
                max_transport_bytes: ctx.host.resource_limits.max_transport_bytes,
                max_decoded_bytes: ctx.host.resource_limits.max_decoded_bytes,
                max_outbound_raw_bytes: usize::try_from(
                    ctx.host.resource_limits.max_outbound_raw_bytes,
                )
                .map_err(|_error| ResourceError::CapacityOverflow)?,
                max_impressions: u16::try_from(input.request.imp.len())
                    .map_err(|_error| ResourceError::CapacityOverflow)?,
                max_outbound_request_bytes: ctx.host.resource_limits.max_outbound_request_bytes,
                max_parsed_nodes: ctx.host.resource_limits.max_parsed_nodes,
            },
        )
        .await
        {
            Ok(outcome) => outcome,
            Err(
                error @ (EnrichmentExecutionError::Unavailable
                | EnrichmentExecutionError::CapacityUnavailable
                | EnrichmentExecutionError::WindowUnavailable
                | EnrichmentExecutionError::Expired),
            ) => EnrichmentOutcome {
                failure: Some(error),
                ..EnrichmentOutcome::default()
            },
            Err(
                EnrichmentExecutionError::InvalidInput | EnrichmentExecutionError::ClockRegressed,
            ) => return Err(unavailable()),
        };
        self.construction = finish_enrichment(
            ctx,
            timing,
            resolved,
            outcome,
            bookkeeping,
            &mut self.warnings,
        )?;
        Ok(())
    }
}

fn finish_enrichment(
    ctx: &AuctionContext<'_>,
    timing: ModuleRequestTiming,
    resolved: &TmaxResolution,
    outcome: EnrichmentOutcome,
    bookkeeping: &mut BookkeepingBudget,
    warnings: &mut Vec<ErrorEntry>,
) -> Result<EnrichmentConstruction, AuctionError> {
    for warning in outcome.warnings {
        log::warn!(target: "auctioneer::modules", "enrichment_contribution_discarded: {:?}; owner={}", warning.kind, warning.owner);
        let message = "enrichment module contribution discarded";
        bookkeeping.warning(message)?;
        warnings.push(ErrorEntry {
            code: 10999,
            message: message.into(),
        });
    }
    if outcome.failure == Some(EnrichmentExecutionError::ClockRegressed) {
        return Err(unavailable());
    }
    if outcome.failure.is_some() && ctx.clock.now_monotonic() < resolved.deadline.deadline_at {
        log::warn!(target: "auctioneer::modules", "enrichment_stage_unavailable");
        let message = "enrichment stage unavailable";
        bookkeeping.warning(message)?;
        warnings.push(ErrorEntry {
            code: 10999,
            message: message.into(),
        });
    }
    if outcome.invoked && ctx.clock.now_monotonic() < resolved.deadline.deadline_at {
        let stamp = match EnrichedConstruction::at_entry(
            resolved.deadline.deadline_at,
            ctx.clock.now_monotonic(),
            Duration::from_millis(timing.minimum_bidder_window_ms),
            Duration::from_millis(timing.construction_allowance_ms),
            resolved.bidder_visible_tmax_ms,
        ) {
            Ok(stamp) => stamp,
            Err(ModuleTimingError::WindowUnavailable) => {
                log::warn!(target: "auctioneer::modules", "enrichment_bidder_window_unavailable");
                let message = "enrichment bidder window unavailable";
                bookkeeping.warning(message)?;
                warnings.push(ErrorEntry {
                    code: 10999,
                    message: message.into(),
                });
                return Ok(EnrichmentConstruction::WindowUnavailable);
            }
            Err(ModuleTimingError::Expired) => return Ok(EnrichmentConstruction::Skipped),
            Err(_) => return Err(unavailable()),
        };
        return Ok(EnrichmentConstruction::Ready(stamp));
    }
    Ok(EnrichmentConstruction::Skipped)
}

/// Real host queries consume the same stage window as the later callbacks.
/// Reading a frozen answer must not hide the cost of obtaining that answer.
pub(super) struct HostReadWindow<'a> {
    clock: &'a dyn Clock,
    cutoff: MonotonicInstant,
    last: MonotonicInstant,
    maximum_sync_duration: Duration,
}

#[derive(Debug)]
enum HostReadFailure {
    WindowUnavailable,
    ClockRegressed,
    SyncDurationExceeded,
}

enum HostCapture {
    Available,
    Missing,
    Slow,
    WindowUnavailable,
}

impl<'a> HostReadWindow<'a> {
    pub(super) fn new(
        clock: &'a dyn Clock,
        deadline: AuctionDeadline,
        request_timing: Option<ModuleRequestTiming>,
        maximum_sync_duration: Duration,
    ) -> Result<Self, AuctionError> {
        let now = clock.now_monotonic();
        if maximum_sync_duration.is_zero() || now >= deadline.deadline_at {
            return Err(unavailable());
        }
        let cutoff = match request_timing {
            Some(timing) => request_stage_cutoff(
                deadline.deadline_at,
                now,
                Duration::from_millis(timing.minimum_bidder_window_ms),
                Duration::from_millis(timing.construction_allowance_ms),
            )
            .map_err(|_error| unavailable())?,
            None => deadline.deadline_at,
        };
        Ok(Self {
            clock,
            cutoff,
            last: now,
            maximum_sync_duration,
        })
    }

    fn sample(&mut self) -> Result<MonotonicInstant, HostReadFailure> {
        let now = self.clock.now_monotonic();
        if now < self.last {
            return Err(HostReadFailure::ClockRegressed);
        }
        if now >= self.cutoff {
            return Err(HostReadFailure::WindowUnavailable);
        }
        self.last = now;
        Ok(now)
    }

    fn read(
        &mut self,
        component: Component<'static>,
        source: Option<&dyn HostRestrictionSource>,
    ) -> Result<Option<HostRestrictions>, HostReadFailure> {
        let started = self.sample()?;
        let answer = source.and_then(|host| host.module_restrictions(component));
        let finished = self.clock.now_monotonic();
        if finished < self.last {
            return Err(HostReadFailure::ClockRegressed);
        }
        let elapsed = finished
            .checked_duration_since(started)
            .ok_or(HostReadFailure::ClockRegressed)?;
        if elapsed > self.maximum_sync_duration {
            return Err(HostReadFailure::SyncDurationExceeded);
        }
        if finished >= self.cutoff {
            return Err(HostReadFailure::WindowUnavailable);
        }
        self.last = finished;
        Ok(answer)
    }
}

/// One immutable host answer per selected role/key for this request. No module
/// can query a later policy or turn an absent answer into an unrestricted one.
pub(super) struct ModuleHostSnapshot {
    entries: Vec<(Component<'static>, Option<HostRestrictions>)>,
}

impl ModuleHostSnapshot {
    pub(super) fn capture(
        selection: &ModuleExecutionSelection<'_>,
        source: Option<&dyn HostRestrictionSource>,
        mut window: HostReadWindow<'_>,
        request_timing: Option<ModuleRequestTiming>,
    ) -> Result<Self, AuctionError> {
        let stages = [
            GeneralStage::ProcessedAuctionRequest,
            GeneralStage::BidderRequest,
            GeneralStage::RawBidderResponse,
            GeneralStage::AllProcessedBidResponses,
            GeneralStage::AuctionResponse,
        ];
        let general = stages.iter().try_fold(0_usize, |sum, stage| {
            sum.checked_add(
                selection
                    .general
                    .map_or(0, |plan| plan.for_stage(*stage).len()),
            )
            .ok_or(ResourceError::CapacityOverflow)
        })?;
        let count = general
            .checked_add(selection.enrichment.len())
            .and_then(|sum| sum.checked_add(selection.analytics.len()))
            .ok_or(ResourceError::CapacityOverflow)?;
        ensure_slots::<(Component<'static>, Option<HostRestrictions>)>(count)?;
        let mut snapshot = Self {
            entries: Vec::with_capacity(count),
        };
        let original_deadline = window.cutoff;
        let mut general_missing = false;
        let mut general_slow = false;
        if let Some(plan) = selection.general {
            for stage in stages {
                for owner in plan.for_stage(stage) {
                    let request_stage = [
                        GeneralStage::ProcessedAuctionRequest,
                        GeneralStage::BidderRequest,
                    ]
                    .iter()
                    .any(|request_stage_kind| {
                        plan.for_stage(*request_stage_kind)
                            .iter()
                            .any(|candidate| candidate.key == owner.key)
                    });
                    let cutoff = if request_stage {
                        host_request_cutoff(&window, original_deadline, request_timing, false)
                    } else {
                        Some(original_deadline)
                    };
                    let captured = snapshot.capture_entry(
                        Component::General(owner.key),
                        source,
                        &mut window,
                        cutoff,
                    )?;
                    general_missing |= matches!(captured, HostCapture::Missing);
                    general_slow |= matches!(captured, HostCapture::Slow);
                }
            }
        }
        for owner in selection.enrichment {
            let cutoff = host_request_cutoff(&window, original_deadline, request_timing, true);
            let captured =
                snapshot.capture_entry(Component::Rtd(owner.key), source, &mut window, cutoff)?;
            if matches!(captured, HostCapture::Slow)
                && window.clock.now_monotonic() < original_deadline
            {
                log::warn!(target: "auctioneer::modules", "enrichment_host_read_too_slow; owner={}", owner.key);
            }
        }
        for owner in selection.analytics {
            snapshot.capture_entry(
                Component::Analytics(owner.key),
                source,
                &mut window,
                Some(original_deadline),
            )?;
        }
        // Missing-capability diagnostics apply only to actual timely host
        // refusals. Original expiry takes precedence, including later roles.
        window.cutoff = original_deadline;
        match window.sample() {
            Ok(_) => snapshot.log_general_host_answers(general_missing, general_slow),
            Err(HostReadFailure::ClockRegressed) => return Err(unavailable()),
            Err(HostReadFailure::WindowUnavailable | HostReadFailure::SyncDurationExceeded) => {}
        }
        Ok(snapshot)
    }

    fn capture_entry(
        &mut self,
        component: Component<'static>,
        source: Option<&dyn HostRestrictionSource>,
        window: &mut HostReadWindow<'_>,
        cutoff: Option<MonotonicInstant>,
    ) -> Result<HostCapture, AuctionError> {
        if self
            .entries
            .iter()
            .any(|(earlier, _)| *earlier == component)
        {
            // Its first read already contributed the diagnostic disposition.
            return Ok(HostCapture::Available);
        }
        // A failed or slow role-local read is an unavailable answer for this
        // owner, never a permissive ceiling or a loss of other roles' answers.
        let mut captured = HostCapture::WindowUnavailable;
        if let Some(active_cutoff) = cutoff {
            window.cutoff = active_cutoff;
            match self.insert(component, source, window) {
                Ok(()) => {
                    return Ok(
                        if self
                            .entries
                            .last()
                            .is_some_and(|(_, answer)| answer.is_none())
                        {
                            HostCapture::Missing
                        } else {
                            HostCapture::Available
                        },
                    );
                }
                Err(HostReadFailure::ClockRegressed) => return Err(unavailable()),
                Err(HostReadFailure::SyncDurationExceeded) => captured = HostCapture::Slow,
                Err(HostReadFailure::WindowUnavailable) => {}
            }
        }
        self.entries.push((component, None));
        Ok(captured)
    }

    fn log_general_host_answers(&self, missing: bool, slow: bool) {
        if missing {
            log::warn!(target: "auctioneer::modules", "general_host_ceiling_unavailable");
            return;
        }
        if slow {
            log::warn!(target: "auctioneer::modules", "general_host_read_too_slow");
            return;
        }
        if self.entries.iter().any(|(component, answer)| {
            matches!(component, Component::General(_)) && answer.is_none()
        }) {
            log::warn!(target: "auctioneer::modules", "general_engine_unavailable; stage=ProcessedAuctionRequest");
            return;
        }
        for (component, answer) in &self.entries {
            if let Component::General(key) = component
                && answer.is_some_and(|ceilings| !ceilings.allow_fetch)
            {
                log::warn!(target: "auctioneer::modules", "general_host_execution_denied; owner={key}");
            }
        }
    }

    fn insert(
        &mut self,
        component: Component<'static>,
        source: Option<&dyn HostRestrictionSource>,
        window: &mut HostReadWindow<'_>,
    ) -> Result<(), HostReadFailure> {
        if self
            .entries
            .iter()
            .any(|(earlier, _)| *earlier == component)
        {
            return Ok(());
        }
        let answer = window.read(component, source)?;
        self.entries.push((component, answer));
        Ok(())
    }
}

fn host_request_cutoff(
    window: &HostReadWindow<'_>,
    deadline: MonotonicInstant,
    request_timing: Option<ModuleRequestTiming>,
    enrichment: bool,
) -> Option<MonotonicInstant> {
    let timing = request_timing?;
    let allowance = Duration::from_millis(timing.construction_allowance_ms);
    let reserved = if enrichment {
        allowance.checked_mul(2)?
    } else {
        allowance
    };
    request_stage_cutoff(
        deadline,
        window.last,
        Duration::from_millis(timing.minimum_bidder_window_ms),
        reserved,
    )
    .ok()
}

impl HostRestrictionSource for ModuleHostSnapshot {
    fn restrictions(&self, _requested: &str, _canonical: &str) -> HostRestrictions {
        HostRestrictions::default()
    }

    fn module_restrictions(&self, component: Component<'_>) -> Option<HostRestrictions> {
        self.entries
            .iter()
            .find(|(original, _)| *original == component)
            .and_then(|(_, answer)| *answer)
    }
}

/// Immutable ancestry captured before a processed mask removes any membership.
/// All strings and vectors belong to the qualified Context contribution.
pub(super) struct OriginalModuleScope {
    receivers: Vec<BidderName>,
    entries: Vec<(usize, usize)>,
}

impl OriginalModuleScope {
    pub(super) fn capture(participation: &BidderParticipation) -> Result<Self, AuctionError> {
        let count = participation
            .bidder_imps()
            .values()
            .try_fold(0_usize, |sum, indices| {
                sum.checked_add(indices.len())
                    .ok_or(ResourceError::CapacityOverflow)
            })?;
        ensure_slots::<BidderName>(participation.bidder_imps().len())?;
        ensure_slots::<(usize, usize)>(count)?;
        let mut receivers = Vec::with_capacity(participation.bidder_imps().len());
        let mut entries = Vec::with_capacity(count);
        for (receiver_index, (name, impressions)) in participation.bidder_imps().iter().enumerate()
        {
            receivers.push(name.clone());
            entries.extend(impressions.iter().map(|index| (receiver_index, *index)));
        }
        Ok(Self { receivers, entries })
    }

    pub(super) fn requested<'a>(
        &'a self,
        aliases: &'a AliasMap,
    ) -> Result<Vec<RequestedEntryFacts<'a>>, AuctionError> {
        ensure_slots::<RequestedEntryFacts<'_>>(self.entries.len())?;
        self.entries
            .iter()
            .enumerate()
            .map(|(original_index, (receiver_index, impression_index))| {
                let name = self
                    .receivers
                    .get(*receiver_index)
                    .ok_or_else(invalid_scope)?;
                Ok(RequestedEntryFacts {
                    original_index,
                    receiver: receiver_facts(*receiver_index, name, aliases),
                    impression_index: *impression_index,
                })
            })
            .collect()
    }

    pub(super) fn receiver<'a>(
        &'a self,
        name: &BidderName,
        aliases: &'a AliasMap,
    ) -> Result<ReceiverFacts<'a>, AuctionError> {
        let (index, original) = self
            .receivers
            .iter()
            .enumerate()
            .find(|(_, candidate)| *candidate == name)
            .ok_or_else(invalid_scope)?;
        Ok(receiver_facts(index, original, aliases))
    }
}

fn receiver_facts<'a>(
    index: usize,
    name: &'a BidderName,
    aliases: &'a AliasMap,
) -> ReceiverFacts<'a> {
    ReceiverFacts {
        original_index: index,
        requested: name.as_str(),
        canonical: aliases.bases.get(name).unwrap_or(name).as_str(),
    }
}

pub(super) fn retain_general_receivers(
    general: Option<&mut GeneralExecution<'_, '_>>,
    original: Option<&OriginalModuleScope>,
    survivors: &[BidderName],
) -> Result<(), AuctionError> {
    let Some(driver) = general else {
        return Ok(());
    };
    let scope = original.ok_or_else(invalid_scope)?;
    driver.retain_receivers(|index| {
        scope
            .receivers
            .get(index)
            .is_some_and(|name| survivors.binary_search(name).is_ok())
    });
    Ok(())
}

pub(super) fn log_dispatch_refusal(
    reason: ModuleTimingError,
    clock: &dyn Clock,
    deadline: AuctionDeadline,
) {
    if clock.now_monotonic() >= deadline.deadline_at {
        return;
    }
    let diagnostic = match reason {
        ModuleTimingError::ConstructionAllowanceExceeded => {
            "enrichment_construction_allowance_exceeded"
        }
        // Entry already recorded this terminal state; it cannot come from a
        // successfully stamped construction's dispatch check.
        ModuleTimingError::WindowUnavailable => return,
        ModuleTimingError::Expired
        | ModuleTimingError::InvalidSettings
        | ModuleTimingError::ClockRegressed
        | ModuleTimingError::AdvertisedWindowExceeded => "enrichment_dispatch_window_unavailable",
    };
    log::warn!(target: "auctioneer::modules", "{diagnostic}");
}

pub(super) fn retain_transport_receivers(
    general: Option<&mut GeneralExecution<'_, '_>>,
    original: Option<&OriginalModuleScope>,
    slots: &[PreparedSlot],
    results: &[BidderCallResult],
) -> Result<(), AuctionError> {
    let Some(driver) = general else {
        return Ok(());
    };
    let scope = original.ok_or_else(invalid_scope)?;
    if slots
        .iter()
        .any(|slot| slot.call_index.is_some_and(|index| index >= results.len()))
    {
        return Err(invalid_scope());
    }
    driver.retain_receivers(|index| {
        scope.receivers.get(index).is_some_and(|name| {
            slots
                .iter()
                .filter(|slot| &slot.bidder == name)
                .any(|slot| {
                    slot.call_index
                        .and_then(|call| results.get(call))
                        .is_some_and(|result| result.transport_reach == TransportReach::Reached)
                })
        })
    });
    Ok(())
}

pub(super) fn receiver_stage<'call, 'run, 'budget>(
    general: Option<&'call mut GeneralExecution<'run, 'budget>>,
    original: Option<&'call OriginalModuleScope>,
    plan: &'call AuctionPlan,
    source: &'call BidRequest,
    bidder: &BidderName,
    decisions: &BTreeMap<BidderName, BidderDecision>,
    keep_bits: IpKeepBits,
) -> Result<Option<ReceiverStage<'call, 'run, 'budget>>, AuctionError> {
    match (general, original) {
        (Some(driver), Some(scope))
            if plan.general_plan().is_some_and(|checked| {
                !checked.for_stage(GeneralStage::BidderRequest).is_empty()
            }) =>
        {
            let decision = decisions.get(bidder).ok_or_else(|| {
                AuctionError::Internal("missing survivor privacy decision".into())
            })?;
            Ok(Some(ReceiverStage {
                driver,
                original: scope,
                aliases: &plan.aliases.map,
                source,
                disclosure: Disclosure::resolve(receiver_scrub_decisions(decision), keep_bits),
            }))
        }
        _ => Ok(None),
    }
}

pub(super) fn receiver_warnings(
    scope: Option<&OriginalModuleScope>,
    warnings: &[GeneralWarning],
    drops: Vec<BidderName>,
    bookkeeping: &mut BookkeepingBudget,
    bundles: &mut BTreeMap<BidderName, BidderResultBundle>,
    prebid: &mut Vec<ErrorEntry>,
) -> Result<(), AuctionError> {
    if let Some(original) = scope {
        append_warnings(warnings, original, bookkeeping, bundles, prebid)?;
    }
    for bidder in drops {
        engine_warning(
            "General receiver stage unavailable",
            Some(&bidder),
            bookkeeping,
            bundles,
            prebid,
        )?;
    }
    Ok(())
}

pub(super) fn policy_rejected(
    scope: Option<&OriginalModuleScope>,
    warnings: &[GeneralWarning],
    bidder: &BidderName,
) -> bool {
    scope.is_some_and(|original| {
        warnings.iter().any(|warning| {
            warning.kind == GeneralWarningKind::PreDispatchDrop
                && warning
                    .receiver_index
                    .and_then(|index| original.receivers.get(index))
                    == Some(bidder)
        })
    })
}

pub(super) struct ReceiverStage<'call, 'run, 'budget> {
    pub driver: &'call mut GeneralExecution<'run, 'budget>,
    pub original: &'call OriginalModuleScope,
    pub aliases: &'call AliasMap,
    pub source: &'call BidRequest,
    pub disclosure: Disclosure,
}

impl ReceiverStage<'_, '_, '_> {
    pub(super) fn apply(
        &mut self,
        name: &BidderName,
        request: &mut BidRequest,
    ) -> Result<ReceiverOutcome, GeneralExecutionError> {
        let receiver = self
            .original
            .receiver(name, self.aliases)
            .map_err(|_error| GeneralExecutionError::InvalidInput)?;
        ensure_slots::<usize>(request.imp.len())
            .map_err(|_error| GeneralExecutionError::CapacityUnavailable)?;
        let indices = request
            .imp
            .iter()
            .map(|imp| {
                self.source
                    .imp
                    .iter()
                    .position(|original| original.id == imp.id)
                    .ok_or(GeneralExecutionError::InvalidInput)
            })
            .collect::<Result<Vec<_>, _>>()?;
        self.driver
            .receiver(request, &receiver, &indices, self.disclosure)
    }
}

pub(super) fn general_driver<'run, 'budget>(
    ctx: &'run AuctionContext<'budget>,
    plan: &'run AuctionPlan,
    deadline: AuctionDeadline,
) -> Result<Option<GeneralExecution<'run, 'budget>>, AuctionError>
where
    'budget: 'run,
{
    let Some(input) = ctx.modules else {
        return if plan.general_plan().is_some() {
            Err(unavailable())
        } else {
            Ok(None)
        };
    };
    input
        .resources()
        .admit_execution(input.selection())
        .map_err(|_error| unavailable())?;
    if !plans_match(plan.general_plan(), input.selection().general) {
        return Err(unavailable());
    }
    let Some(general) = plan.general_plan() else {
        return Ok(None);
    };
    let receipt = ctx.projection_reservation.ok_or_else(unavailable)?;
    receipt.ensure_capacity(
        ChargeKind::Projection,
        input.resources().catalog_costs().context_per_auction_bytes,
    )?;
    let limits = ctx.construction_limits.ok_or_else(unavailable)?;
    let driver = GeneralExecution::new(GeneralExecutionInput {
        plan: general,
        resources: input.resources(),
        settings: input.selection().settings.general,
        clock: ctx.clock,
        deadline,
        request_timing: input.request_timing(),
        keep_bits: ctx.account.config.ip_keep_bits(),
        limits,
        receiver_limits: limits.with_supplement(
            ctx.host.resource_limits.max_parsed_nodes,
            ctx.host.resource_limits.max_outbound_raw_bytes,
        )?,
        projection_receipt: receipt,
    })
    .map_err(general_error)?;
    Ok(Some(driver))
}

/// Each ID is assigned once before raw-stage masking and follows its bid through
/// aggregate masking and normal winner selection. Filtering never renumbers it.
pub(super) type CandidateIds = BTreeMap<BidderName, Vec<usize>>;

pub(super) fn candidate_ids(
    bundles: &BTreeMap<BidderName, BidderResultBundle>,
) -> Result<CandidateIds, AuctionError> {
    let mut next = 0_usize;
    let mut ids = BTreeMap::new();
    for (name, bundle) in bundles {
        ensure_slots::<usize>(bundle.bids.len())?;
        let end = next
            .checked_add(bundle.bids.len())
            .ok_or(ResourceError::CapacityOverflow)?;
        ids.insert(name.clone(), (next..end).collect());
        next = end;
    }
    Ok(ids)
}

pub(super) fn scoped_bids<'a>(
    scope: &'a OriginalModuleScope,
    aliases: &'a AliasMap,
    request: &BidRequest,
    name: &BidderName,
    bundle: &'a BidderResultBundle,
    ids: &[usize],
) -> Result<Vec<ScopedBid<'a>>, AuctionError> {
    if bundle.bids.len() != ids.len() {
        return Err(invalid_scope());
    }
    ensure_slots::<ScopedBid<'_>>(ids.len())?;
    let receiver = scope.receiver(name, aliases)?;
    bundle
        .bids
        .iter()
        .zip(ids)
        .map(|(bid, original_index)| {
            let impression_index = request
                .imp
                .iter()
                .position(|imp| imp.id == bid.bid.impid)
                .ok_or_else(invalid_scope)?;
            Ok(ScopedBid {
                original_index: *original_index,
                receiver: ReceiverFacts {
                    original_index: receiver.original_index,
                    requested: receiver.requested,
                    canonical: receiver.canonical,
                },
                impression_index,
                bid,
            })
        })
        .collect()
}

pub(super) fn retain_candidates(
    bundle: &mut BidderResultBundle,
    ids: &mut Vec<usize>,
    keep: &[bool],
) -> Result<(), AuctionError> {
    if ids.len() != bundle.bids.len() || keep.len() != ids.len() {
        return Err(invalid_scope());
    }
    let mut bid_mask = keep.iter();
    bundle
        .bids
        .retain(|_| bid_mask.next().copied().unwrap_or(false));
    let mut identity_mask = keep.iter();
    ids.retain(|_| identity_mask.next().copied().unwrap_or(false));
    Ok(())
}

pub(super) fn selected_bids<'a>(
    scope: &'a OriginalModuleScope,
    aliases: &'a AliasMap,
    request: &BidRequest,
    bundles: &'a BTreeMap<BidderName, BidderResultBundle>,
    ids: &CandidateIds,
    winners: &[Option<Winner>],
) -> Result<Vec<ScopedBid<'a>>, AuctionError> {
    ensure_slots::<ScopedBid<'_>>(winners.len())?;
    winners
        .iter()
        .enumerate()
        .filter_map(|(impression_index, selected)| {
            selected.as_ref().map(|winner| {
                let bundle = bundles.get(&winner.bidder).ok_or_else(invalid_scope)?;
                let bid = bundle
                    .bids
                    .get(winner.bid_index)
                    .ok_or_else(invalid_scope)?;
                if request
                    .imp
                    .get(impression_index)
                    .is_none_or(|imp| imp.id != bid.bid.impid)
                {
                    return Err(invalid_scope());
                }
                Ok(ScopedBid {
                    original_index: *ids
                        .get(&winner.bidder)
                        .and_then(|rows| rows.get(winner.bid_index))
                        .ok_or_else(invalid_scope)?,
                    receiver: scope.receiver(&winner.bidder, aliases)?,
                    impression_index,
                    bid,
                })
            })
        })
        .collect()
}

fn warning_message(warning: &GeneralWarning) -> Option<&'static str> {
    Some(match warning.kind {
        GeneralWarningKind::HostExecutionDenied => return None,
        GeneralWarningKind::HostUnavailable => "general host capability unavailable",
        GeneralWarningKind::RequiredFactsUnavailable => "general required facts unavailable",
        GeneralWarningKind::CallbackFailed => "general callback failed",
        GeneralWarningKind::InvalidAction => "general action discarded",
        GeneralWarningKind::WorkLimitExceeded => "general work limit exceeded",
        GeneralWarningKind::PreDispatchDrop => "general policy rejected receiver",
    })
}

fn record_general_warning(warning: &GeneralWarning) {
    if !warning.emit_diagnostic {
        return;
    }
    let diagnostic = match warning.kind {
        GeneralWarningKind::RequiredFactsUnavailable => Some("general_required_facts_unavailable"),
        GeneralWarningKind::CallbackFailed => Some("general_callback_failed"),
        GeneralWarningKind::InvalidAction => Some("general_action_discarded"),
        GeneralWarningKind::WorkLimitExceeded => Some("general_work_limit_exceeded"),
        GeneralWarningKind::HostExecutionDenied
        | GeneralWarningKind::HostUnavailable
        | GeneralWarningKind::PreDispatchDrop => None,
    };
    if let Some(reason) = diagnostic {
        log::warn!(target: "auctioneer::modules", "{reason}; stage={:?}; owner={}", warning.stage, warning.owner);
    }
}

pub(super) fn append_warnings(
    warnings: &[GeneralWarning],
    scope: &OriginalModuleScope,
    bookkeeping: &mut BookkeepingBudget,
    bundles: &mut BTreeMap<BidderName, BidderResultBundle>,
    prebid: &mut Vec<ErrorEntry>,
) -> Result<(), AuctionError> {
    for (position, warning) in warnings.iter().enumerate() {
        if warning.emit_diagnostic
            && !warnings.iter().take(position).any(|prior| {
                prior.emit_diagnostic
                    && prior.owner == warning.owner
                    && prior.stage == warning.stage
                    && prior.kind == warning.kind
            })
        {
            record_general_warning(warning);
        }
        let Some(message) = warning_message(warning) else {
            continue;
        };
        let receiver = warning
            .receiver_index
            .map(|index| scope.receivers.get(index).ok_or_else(invalid_scope))
            .transpose()?;
        if let Err(error) = bookkeeping.warning(message) {
            if matches!(
                warning.stage,
                GeneralStage::RawBidderResponse
                    | GeneralStage::AllProcessedBidResponses
                    | GeneralStage::AuctionResponse
            ) {
                log::warn!(target: "auctioneer::modules", "general_response_diagnostic_omitted");
                continue;
            }
            return Err(error);
        }
        let entry = ErrorEntry {
            code: 10999,
            message: message.into(),
        };
        if let Some(name) = receiver {
            bundles
                .entry(name.clone())
                .or_default()
                .warnings
                .push(entry);
        } else {
            prebid.push(entry);
        }
    }
    Ok(())
}

pub(super) fn engine_warning(
    message: &'static str,
    receiver: Option<&BidderName>,
    bookkeeping: &mut BookkeepingBudget,
    bundles: &mut BTreeMap<BidderName, BidderResultBundle>,
    prebid: &mut Vec<ErrorEntry>,
) -> Result<(), AuctionError> {
    bookkeeping.warning(message)?;
    let entry = ErrorEntry {
        code: 10999,
        message: message.into(),
    };
    if let Some(name) = receiver {
        bundles
            .entry(name.clone())
            .or_default()
            .warnings
            .push(entry);
    } else {
        prebid.push(entry);
    }
    Ok(())
}

fn response_engine_warning(
    message: &'static str,
    receiver: Option<&BidderName>,
    bookkeeping: &mut BookkeepingBudget,
    bundles: &mut BTreeMap<BidderName, BidderResultBundle>,
    prebid: &mut Vec<ErrorEntry>,
) {
    if engine_warning(message, receiver, bookkeeping, bundles, prebid).is_err() {
        log::warn!(target: "auctioneer::modules", "general_response_diagnostic_omitted");
    }
}

pub(super) fn account_debug_warning(
    permission: DebugPermission,
    bookkeeping: &mut BookkeepingBudget,
    warnings: &mut Vec<ErrorEntry>,
) -> Result<(), AuctionError> {
    if permission == DebugPermission::AccountDenied {
        bookkeeping.warning("debug disabled for account")?;
        warnings.push(account_denied_warning());
    }
    Ok(())
}

pub(super) struct ResponseStageInput<'a> {
    pub original: Option<&'a OriginalModuleScope>,
    pub plan: &'a AuctionPlan,
    pub request: &'a BidRequest,
}

pub(super) struct ResponseDiagnostics<'a> {
    pub bookkeeping: &'a mut BookkeepingBudget,
    pub warnings: &'a mut Vec<ErrorEntry>,
}

pub(super) fn run_response_stages(
    general: Option<&mut GeneralExecution<'_, '_>>,
    input: &ResponseStageInput<'_>,
    bundles: &mut BTreeMap<BidderName, BidderResultBundle>,
    diagnostics: &mut ResponseDiagnostics<'_>,
    bookkeeping_charge: &mut u64,
) -> Result<Option<Box<CandidateIds>>, AuctionError> {
    if let (Some(driver), Some(scope), Some(checked_plan)) =
        (general, input.original, input.plan.general_plan())
        && [
            GeneralStage::RawBidderResponse,
            GeneralStage::AllProcessedBidResponses,
            GeneralStage::AuctionResponse,
        ]
        .iter()
        .any(|stage| !checked_plan.for_stage(*stage).is_empty())
    {
        let response_scope = ResponseScope {
            original: scope,
            plan: input.plan,
            aliases: &input.plan.aliases.map,
            request: input.request,
        };
        let identities = Some(Box::new(response_stages(
            driver,
            &response_scope,
            bundles,
            diagnostics.bookkeeping,
            diagnostics.warnings,
        )?));
        *bookkeeping_charge = diagnostics.bookkeeping.retained_peak()?;
        return Ok(identities);
    }
    Ok(None)
}

pub(super) fn observe_response(
    general: Option<&mut GeneralExecution<'_, '_>>,
    input: &ResponseStageInput<'_>,
    bundles: &BTreeMap<BidderName, BidderResultBundle>,
    ids: Option<&CandidateIds>,
    winners: &[Option<Winner>],
    diagnostics: &mut ResponseDiagnostics<'_>,
    fund_diagnostics: impl FnOnce(u64) -> Result<(), AuctionError>,
) {
    if let (Some(driver), Some(scope), Some(identities), Some(checked_plan)) =
        (general, input.original, ids, input.plan.general_plan())
        && !checked_plan
            .for_stage(GeneralStage::AuctionResponse)
            .is_empty()
    {
        let response_scope = ResponseScope {
            original: scope,
            plan: input.plan,
            aliases: &input.plan.aliases.map,
            request: input.request,
        };
        observe_selected(
            driver,
            &response_scope,
            bundles,
            SelectedScope {
                ids: identities,
                winners,
            },
            diagnostics.bookkeeping,
            diagnostics.warnings,
            fund_diagnostics,
        );
    }
}

pub(super) struct ResponseScope<'a> {
    pub original: &'a OriginalModuleScope,
    pub plan: &'a AuctionPlan,
    pub aliases: &'a AliasMap,
    pub request: &'a BidRequest,
}

fn discard_unsupported_metadata(
    driver: &GeneralExecution<'_, '_>,
    aliases: &AliasMap,
    bundles: &mut BTreeMap<BidderName, BidderResultBundle>,
    bookkeeping: &mut BookkeepingBudget,
) {
    if !driver.response_reader_active() {
        return;
    }
    for (name, bundle) in bundles.iter_mut() {
        let original = bundle.bids.len();
        bundle.bids.retain(candidate_metadata_supported);
        if bundle.bids.len() != original {
            record_metadata_warning(name, aliases, bundle, bookkeeping);
        }
    }
}

fn record_metadata_warning(
    requested: &BidderName,
    aliases: &AliasMap,
    bundle: &mut BidderResultBundle,
    bookkeeping: &mut BookkeepingBudget,
) {
    let canonical = aliases.bases.get(requested).unwrap_or(requested);
    log::warn!(target: "auctioneer::modules", "general_bid_metadata_invalid; bidder={canonical}");
    let message = "general bid metadata invalid";
    if bookkeeping.warning(message).is_ok() {
        bundle.warnings.push(ErrorEntry {
            code: 10999,
            message: message.into(),
        });
    }
}

pub(super) fn response_stages(
    driver: &mut GeneralExecution<'_, '_>,
    input: &ResponseScope<'_>,
    bundles: &mut BTreeMap<BidderName, BidderResultBundle>,
    bookkeeping: &mut BookkeepingBudget,
    prebid: &mut Vec<ErrorEntry>,
) -> Result<CandidateIds, AuctionError> {
    let scope = input.original;
    let plan = input.plan;
    let aliases = input.aliases;
    let request = input.request;
    discard_unsupported_metadata(driver, aliases, bundles, bookkeeping);
    let mut identities = candidate_ids(bundles)?;
    let Some(general) = plan.general_plan() else {
        return Err(unavailable());
    };
    if !general
        .for_stage(GeneralStage::RawBidderResponse)
        .is_empty()
    {
        raw_response_stages(driver, input, bundles, bookkeeping, prebid, &mut identities)?;
    }
    if !general
        .for_stage(GeneralStage::AllProcessedBidResponses)
        .is_empty()
    {
        let count = bundles.values().try_fold(0_usize, |total, bundle| {
            total
                .checked_add(bundle.bids.len())
                .ok_or(ResourceError::CapacityOverflow)
        })?;
        ensure_slots::<ScopedBid<'_>>(count)?;
        let mut all = Vec::with_capacity(count);
        for (name, bundle) in bundles.iter().filter(|(_, bundle)| !bundle.bids.is_empty()) {
            let ids = identities.get(name).ok_or_else(invalid_scope)?;
            all.extend(scoped_bids(scope, aliases, request, name, bundle, ids)?);
        }
        let result = driver.aggregate(&all);
        drop(all);
        match result {
            Ok(outcome) => {
                if outcome.keep.len() != count {
                    return Err(invalid_scope());
                }
                append_warnings(&outcome.warnings, scope, bookkeeping, bundles, prebid)?;
                let mut offset = 0_usize;
                for (name, bundle) in bundles.iter_mut() {
                    let end = offset
                        .checked_add(bundle.bids.len())
                        .ok_or(ResourceError::CapacityOverflow)?;
                    let keep = outcome.keep.get(offset..end).ok_or_else(invalid_scope)?;
                    let ids = identities.get_mut(name).ok_or_else(invalid_scope)?;
                    retain_candidates(bundle, ids, keep)?;
                    offset = end;
                }
            }
            Err(_error) => {
                driver.record_engine_failure(GeneralStage::AllProcessedBidResponses);
                for bundle in bundles.values_mut() {
                    bundle.bids.clear();
                    bundle.browser_auctions = None;
                }
                for ids in identities.values_mut() {
                    ids.clear();
                }
                response_engine_warning(
                    "general aggregate processing unavailable",
                    None,
                    bookkeeping,
                    bundles,
                    prebid,
                );
            }
        }
    }
    Ok(identities)
}

fn raw_response_stages(
    driver: &mut GeneralExecution<'_, '_>,
    input: &ResponseScope<'_>,
    bundles: &mut BTreeMap<BidderName, BidderResultBundle>,
    bookkeeping: &mut BookkeepingBudget,
    prebid: &mut Vec<ErrorEntry>,
    identities: &mut CandidateIds,
) -> Result<(), AuctionError> {
    let scope = input.original;
    for name in &scope.receivers {
        let Some(bundle) = bundles.get(name).filter(|bundle| bundle.decoded_response) else {
            continue;
        };
        let ids = identities.get(name).ok_or_else(invalid_scope)?;
        let result =
            scoped_bids(scope, input.aliases, input.request, name, bundle, ids).and_then(|facts| {
                driver
                    .raw(&scope.receiver(name, input.aliases)?, &facts)
                    .map_err(general_error)
            });
        match result {
            Ok(outcome) => {
                append_warnings(&outcome.warnings, scope, bookkeeping, bundles, prebid)?;
                let retained_bundle = bundles.get_mut(name).ok_or_else(invalid_scope)?;
                let retained_ids = identities.get_mut(name).ok_or_else(invalid_scope)?;
                retain_candidates(retained_bundle, retained_ids, &outcome.keep)?;
            }
            Err(_error) => {
                driver.record_engine_failure(GeneralStage::RawBidderResponse);
                let discarded = bundles.get_mut(name).ok_or_else(invalid_scope)?;
                discarded.bids.clear();
                discarded.browser_auctions = None;
                identities.get_mut(name).ok_or_else(invalid_scope)?.clear();
                response_engine_warning(
                    "general receiver processing unavailable",
                    Some(name),
                    bookkeeping,
                    bundles,
                    prebid,
                );
            }
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
pub(super) struct SelectedScope<'a> {
    pub ids: &'a CandidateIds,
    pub winners: &'a [Option<Winner>],
}

pub(super) fn observe_selected(
    driver: &mut GeneralExecution<'_, '_>,
    input: &ResponseScope<'_>,
    bundles: &BTreeMap<BidderName, BidderResultBundle>,
    selected: SelectedScope<'_>,
    bookkeeping: &mut BookkeepingBudget,
    prebid: &mut Vec<ErrorEntry>,
    fund_diagnostics: impl FnOnce(u64) -> Result<(), AuctionError>,
) {
    let result = selected_bids(
        input.original,
        input.aliases,
        input.request,
        bundles,
        selected.ids,
        selected.winners,
    )
    .map_err(|_error| GeneralExecutionError::InvalidInput)
    .and_then(|facts| driver.final_response(&facts));
    if result.is_err() {
        driver.record_engine_failure(GeneralStage::AuctionResponse);
    }
    let diagnostic = append_final_diagnostics(&result, bookkeeping, prebid, fund_diagnostics);
    if diagnostic.is_err() {
        log::warn!(target: "auctioneer::modules", "general final diagnostic omitted: response metadata capacity unavailable");
    }
}

fn final_messages(
    result: &Result<FinalOutcome, GeneralExecutionError>,
) -> impl Iterator<Item = &'static str> + '_ {
    result
        .as_ref()
        .ok()
        .into_iter()
        .flat_map(|outcome| outcome.warnings.iter().filter_map(warning_message))
        .chain(
            result
                .is_err()
                .then_some("general final observation unavailable"),
        )
}

/// Final hooks cannot veto selected bids. Admit their optional diagnostics
/// transactionally before copying strings; an unfunded diagnostic changes nothing.
fn append_final_diagnostics(
    result: &Result<FinalOutcome, GeneralExecutionError>,
    bookkeeping: &mut BookkeepingBudget,
    prebid: &mut Vec<ErrorEntry>,
    fund: impl FnOnce(u64) -> Result<(), AuctionError>,
) -> Result<(), AuctionError> {
    if let Ok(outcome) = result {
        for warning in &outcome.warnings {
            record_general_warning(warning);
        }
    }
    if result.as_ref().is_ok_and(|outcome| {
        outcome
            .warnings
            .iter()
            .any(|warning| warning.receiver_index.is_some())
    }) {
        return Err(invalid_scope());
    }
    if final_messages(result).next().is_none() {
        return Ok(());
    }
    let mut prospective = *bookkeeping;
    for message in final_messages(result) {
        prospective.warning(message)?;
    }
    fund(prospective.retained_peak()?)?;
    for message in final_messages(result) {
        prebid.push(ErrorEntry {
            code: 10999,
            message: message.into(),
        });
    }
    *bookkeeping = prospective;
    Ok(())
}

fn ensure_slots<T>(count: usize) -> Result<(), AuctionError> {
    let bytes = count
        .checked_mul(size_of::<T>())
        .ok_or(ResourceError::CapacityOverflow)?;
    checked_allocation_capacity(
        u64::try_from(bytes).map_err(|_error| ResourceError::CapacityOverflow)?,
    )?;
    Ok(())
}

pub(super) fn general_error(error: GeneralExecutionError) -> AuctionError {
    match error {
        GeneralExecutionError::Unavailable => unavailable(),
        GeneralExecutionError::CapacityUnavailable => ResourceError::Exhausted {
            kind: ChargeKind::Projection,
        }
        .into(),
        GeneralExecutionError::InvalidInput => invalid_scope(),
        GeneralExecutionError::Expired
        | GeneralExecutionError::ClockRegressed
        | GeneralExecutionError::WindowUnavailable => {
            AuctionError::Internal("module request window unavailable".into())
        }
    }
}

fn invalid_scope() -> AuctionError {
    AuctionError::Internal("invalid module scope".into())
}

fn unavailable() -> AuctionError {
    AuctionError::Internal("module execution is unavailable".into())
}

#[cfg(test)]
mod tests {
    use super::{
        AnalyticsReceivers, EnrichmentConstruction, HostReadWindow, ModuleHostSnapshot,
        OriginalModuleScope, PreparedSlot, append_final_diagnostics, append_warnings, plans_match,
        record_analytics, response_engine_warning,
    };
    use crate::bookkeeping::BookkeepingBudget;
    use crate::fanout::{
        FanoutError, OversizeRequestStage, TimeoutCause, TmaxSource, TransportReach,
    };
    use crate::general::execution::{
        FinalOutcome, GeneralExecutionError, GeneralWarning, GeneralWarningKind,
    };
    use crate::module_timing::{EnrichedConstruction, ModuleTimingError};
    use crate::response::ErrorEntry;
    use crate::tmax::TmaxResolution;
    use crate::{AuctionDeadline, AuctionError, BidderCallResult};
    use auctioneer_config_data::modules::{GeneralStage, GeneralStages, ModuleRequestTiming};
    use auctioneer_privacy::{Component, HostRestrictionSource, HostRestrictions};
    use auctioneer_provider::analytics::AnalyticsRegistration;
    use auctioneer_provider::general::{GeneralPlan, GeneralRegistration};
    use auctioneer_provider::module_resources::ModuleExecutionSelection;
    use auctioneer_provider::module_settings::SettingsView;
    use auctioneer_provider::{BidderHttpResponse, BidderName, DebugBodySchema, TransportFinalize};
    use auctioneer_runtime::{Clock as _, FakeClock};
    use std::cell::Cell;
    use std::collections::BTreeMap;
    use std::ptr;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::time::Duration;
    use time::OffsetDateTime;

    fn analytics_prepared_slot(
        bidder: &BidderName,
        call_index: usize,
        max_encoded_bytes: u64,
    ) -> PreparedSlot {
        use crate::validate_endpoint::ExchangeEndpointValidator;
        use auctioneer_config_data::types::BidderInfo;
        use auctioneer_provider::{
            BidderRequestInfo, CallBudget, EntryPoint, OutboundRequestSink, SinkLimits,
        };

        let endpoint = "https://bidder.example/auction";
        let info = BidderRequestInfo::new(
            bidder.clone(),
            BidderName::new("fake_shared_implementation"),
            "fake_account",
            None,
            endpoint,
            &[],
            None,
            None,
            EntryPoint::Auction,
            &[],
        );
        let bidder_info = BidderInfo {
            endpoint: Some(endpoint.into()),
            ..BidderInfo::default()
        };
        let budget = CallBudget::new(1);
        let validator = ExchangeEndpointValidator::new(&bidder_info);
        let mut sink = OutboundRequestSink::new(SinkLimits::new(4096, 1), &budget, &validator);
        let body =
            serde_json::to_vec(&serde_json::json!({"id": "fake_analytics_request"})).unwrap();
        sink.push_request(
            &info,
            |meta| {
                meta.set_method("POST")?;
                meta.set_url(endpoint)?;
                meta.header("Content-Type", "application/json")
            },
            |writer| writer.write_all(&body),
        )
        .unwrap();
        let outbound = sink.into_outcome().accepted.pop().unwrap();
        let (slot, finalized) = PreparedSlot::finalize(
            bidder.clone(),
            outbound,
            &TransportFinalize {
                gpc: None,
                compression: None,
                max_encoded_bytes,
            },
            call_index,
            DebugBodySchema::OpenRtb,
        );
        assert_eq!(finalized.is_some(), slot.call_index.is_some());
        slot
    }

    fn analytics_result(
        transport_reach: TransportReach,
        result: Result<BidderHttpResponse, FanoutError>,
        elapsed: Duration,
    ) -> BidderCallResult {
        BidderCallResult {
            result,
            elapsed,
            transport_reach,
        }
    }

    fn analytics_counts(receivers: &AnalyticsReceivers) -> (usize, usize, usize, usize) {
        let facts = receivers.facts().unwrap();
        (
            facts.len(),
            facts.iter().filter(|row| row.attempted).count(),
            facts.iter().filter(|row| row.successful).count(),
            facts.iter().filter(|row| row.failed).count(),
        )
    }

    #[test]
    fn record_analytics_skips_finalized_oversize_without_a_call_index() {
        let names = [BidderName::new("fake_private_finalization_alias")];
        let mut receivers = AnalyticsReceivers::capture(&names, 1).unwrap();
        let slot = analytics_prepared_slot(&names[0], 0, 0);
        assert_eq!(slot.call_index, None);
        let rejection = slot.rejected.as_ref().unwrap();
        assert_eq!(rejection.transport_reach, TransportReach::NotReached);
        assert!(matches!(
            rejection.result,
            Err(FanoutError::OversizeRequest {
                stage: OversizeRequestStage::Encoded,
            })
        ));
        assert_eq!(analytics_counts(&receivers), (1, 0, 0, 0));

        testing_logger::setup();
        record_analytics(Some(&mut receivers), &[slot], &[]).unwrap();
        assert_eq!(analytics_counts(&receivers), (1, 0, 0, 0));
        assert_eq!(receivers.facts().unwrap()[0].requested, &names[0]);
        testing_logger::validate(|captured| assert!(captured.is_empty()));
    }

    #[test]
    fn record_analytics_counts_transport_reach_not_errors_or_elapsed() {
        let names = [
            "fake_private_preflight_alias",
            "fake_private_oversize_alias",
            "fake_private_queued_alias",
            "fake_private_timeout_alias",
            "fake_private_success_alias",
        ]
        .map(BidderName::new);
        let mut captured_names = names.clone();
        captured_names.sort();
        let mut receivers = AnalyticsReceivers::capture(&captured_names, 5).unwrap();
        let slots: Vec<_> = names
            .iter()
            .enumerate()
            .map(|(index, name)| {
                let slot = analytics_prepared_slot(name, index, 4096);
                assert_eq!(slot.call_index, Some(index));
                assert!(slot.rejected.is_none());
                slot
            })
            .collect();
        let results = [
            analytics_result(
                TransportReach::NotReached,
                Err(FanoutError::Preflight),
                Duration::ZERO,
            ),
            analytics_result(
                TransportReach::NotReached,
                Err(FanoutError::OversizeRequest {
                    stage: OversizeRequestStage::Encoded,
                }),
                Duration::ZERO,
            ),
            analytics_result(
                TransportReach::NotReached,
                Err(FanoutError::Timeout(TimeoutCause::AuctionDeadline)),
                Duration::from_millis(80),
            ),
            analytics_result(
                TransportReach::Reached,
                Err(FanoutError::Timeout(TimeoutCause::AuctionDeadline)),
                Duration::from_millis(80),
            ),
            analytics_result(
                TransportReach::Reached,
                Ok(BidderHttpResponse::new(204, Vec::new(), Vec::new())),
                Duration::ZERO,
            ),
        ];
        assert_eq!(analytics_counts(&receivers), (5, 0, 0, 0));

        testing_logger::setup();
        record_analytics(Some(&mut receivers), &slots, &results).unwrap();
        let facts = receivers.facts().unwrap();
        assert_eq!(
            facts
                .iter()
                .map(|row| (
                    row.requested.as_str(),
                    row.attempted,
                    row.successful,
                    row.failed
                ))
                .collect::<Vec<_>>(),
            [
                ("fake_private_oversize_alias", false, false, false),
                ("fake_private_preflight_alias", false, false, false),
                ("fake_private_queued_alias", false, false, false),
                ("fake_private_success_alias", true, true, false),
                ("fake_private_timeout_alias", true, false, true),
            ],
        );
        assert_eq!(analytics_counts(&receivers), (5, 2, 1, 1));
        testing_logger::validate(|captured| assert!(captured.is_empty()));
    }

    #[test]
    fn record_analytics_preserves_split_terminals_and_requested_sibling_aliases() {
        let names = [
            "fake_private_split_alias",
            "fake_private_sibling_alias",
            "fake_private_unsent_alias",
        ]
        .map(BidderName::new);
        let mut captured_names = names.clone();
        captured_names.sort();
        let mut receivers = AnalyticsReceivers::capture(&captured_names, 3).unwrap();
        let slots = [0, 1, 0, 0, 0, 2]
            .into_iter()
            .enumerate()
            .map(|(index, receiver)| {
                let slot = analytics_prepared_slot(&names[receiver], index, 4096);
                assert_eq!(slot.call_index, Some(index));
                slot
            })
            .collect::<Vec<_>>();
        let results = [
            analytics_result(
                TransportReach::Reached,
                Ok(BidderHttpResponse::new(204, Vec::new(), Vec::new())),
                Duration::ZERO,
            ),
            analytics_result(
                TransportReach::Reached,
                Ok(BidderHttpResponse::new(204, Vec::new(), Vec::new())),
                Duration::ZERO,
            ),
            analytics_result(
                TransportReach::Reached,
                Err(FanoutError::Timeout(TimeoutCause::AuctionDeadline)),
                Duration::from_millis(80),
            ),
            analytics_result(
                TransportReach::NotReached,
                Err(FanoutError::OversizeRequest {
                    stage: OversizeRequestStage::Encoded,
                }),
                Duration::ZERO,
            ),
            analytics_result(
                TransportReach::Reached,
                Ok(BidderHttpResponse::new(204, Vec::new(), Vec::new())),
                Duration::ZERO,
            ),
            analytics_result(
                TransportReach::NotReached,
                Err(FanoutError::Preflight),
                Duration::ZERO,
            ),
        ];
        assert_eq!(analytics_counts(&receivers), (3, 0, 0, 0));

        testing_logger::setup();
        record_analytics(Some(&mut receivers), &slots, &results).unwrap();
        assert_eq!(
            receivers
                .facts()
                .unwrap()
                .iter()
                .map(|row| (
                    row.requested.as_str(),
                    row.attempted,
                    row.successful,
                    row.failed
                ))
                .collect::<Vec<_>>(),
            [
                ("fake_private_sibling_alias", true, true, false),
                ("fake_private_split_alias", true, true, true),
                ("fake_private_unsent_alias", false, false, false),
            ],
        );
        assert_eq!(analytics_counts(&receivers), (3, 2, 2, 1));
        testing_logger::validate(|captured| assert!(captured.is_empty()));
    }

    #[test]
    fn record_analytics_refuses_a_missing_indexed_result_without_alias_logging() {
        let names = [BidderName::new("fake_private_missing_result_alias")];
        let mut receivers = AnalyticsReceivers::capture(&names, 1).unwrap();
        let slot = analytics_prepared_slot(&names[0], 0, 4096);
        assert_eq!(slot.call_index, Some(0));

        testing_logger::setup();
        let result = record_analytics(Some(&mut receivers), &[slot], &[]);
        assert!(
            matches!(result, Err(AuctionError::Internal(message)) if message == "module outcome attribution unavailable")
        );
        assert_eq!(analytics_counts(&receivers), (1, 0, 0, 0));
        testing_logger::validate(|captured| assert!(captured.is_empty()));
    }

    fn empty_general_plan() -> GeneralPlan {
        GeneralPlan::try_new(&GeneralStages::default(), &[]).unwrap()
    }

    #[test]
    fn metadata_warning_logs_only_canonical_identity_and_retains_requested_attribution() {
        let requested = BidderName::new("fake_alias\ninjected_metadata");
        let canonical = BidderName::new("fake_bidder");
        let mut aliases = crate::AliasMap::default();
        aliases.bases.insert(requested.clone(), canonical.clone());
        for nodes in [7, 8] {
            let mut bundles =
                BTreeMap::from([(requested.clone(), crate::BidderResultBundle::default())]);
            // Independent exact fixed-message byte/node boundary; no qualification record.
            let mut budget = BookkeepingBudget::new(60, nodes).unwrap();
            testing_logger::setup();
            super::record_metadata_warning(
                &requested,
                &aliases,
                bundles.get_mut(&requested).unwrap(),
                &mut budget,
            );
            testing_logger::validate(|logs| {
                assert_eq!(logs.len(), 1);
                assert_eq!(logs[0].target, "auctioneer::modules");
                assert_eq!(
                    logs[0].body,
                    "general_bid_metadata_invalid; bidder=fake_bidder"
                );
                assert!(!logs[0].body.contains('\n'));
                assert!(!logs[0].body.contains("injected_metadata"));
            });
            assert_eq!(bundles.keys().collect::<Vec<_>>(), [&requested]);
            assert_eq!(aliases.bases.get(&requested), Some(&canonical));
            let warnings = &bundles[&requested].warnings;
            if nodes == 8 {
                assert_eq!(
                    warnings,
                    &[ErrorEntry {
                        code: 10999,
                        message: "general bid metadata invalid".into()
                    }]
                );
            } else {
                assert!(warnings.is_empty());
            }
        }
    }

    #[test]
    fn plan_identity_accepts_both_absent() {
        assert!(plans_match(None, None));
    }

    #[test]
    fn enrichment_stamp_adjusts_only_bidder_copies_not_the_response_echo() {
        let clock = FakeClock::new(OffsetDateTime::UNIX_EPOCH);
        let now = clock.now_monotonic();
        let deadline = now.checked_add(Duration::from_millis(100)).unwrap();
        let original = TmaxResolution {
            bidder_visible_tmax_ms: 100,
            deadline: AuctionDeadline {
                deadline_at: deadline,
                source: TmaxSource::Request,
            },
        };
        let stamp = EnrichedConstruction::at_entry(
            deadline,
            now.checked_add(Duration::from_millis(25)).unwrap(),
            Duration::from_millis(17),
            Duration::from_millis(29),
            100,
        )
        .unwrap();
        let ready = EnrichmentConstruction::Ready(stamp);
        let outbound = ready.for_bidders(&original);
        assert_eq!(outbound.bidder_visible_tmax_ms, 46);
        assert_eq!(original.bidder_visible_tmax_ms, 100);
        assert_eq!(outbound.deadline.deadline_at, original.deadline.deadline_at);
        assert!(!EnrichmentConstruction::WindowUnavailable.permits_construction());
        assert_eq!(
            EnrichmentConstruction::WindowUnavailable.check_dispatch(now, true),
            Err(ModuleTimingError::WindowUnavailable)
        );
        assert!(EnrichmentConstruction::Skipped.permits_construction());
        assert_eq!(
            EnrichmentConstruction::Skipped
                .for_bidders(&original)
                .bidder_visible_tmax_ms,
            100
        );
        assert_eq!(
            EnrichmentConstruction::Skipped.check_dispatch(now, true),
            Ok(())
        );
        assert_eq!(
            EnrichmentConstruction::Skipped.check_dispatch(now, false),
            Ok(())
        );
        assert_eq!(
            EnrichmentConstruction::WindowUnavailable.check_dispatch(now, false),
            Err(ModuleTimingError::WindowUnavailable)
        );
    }

    #[test]
    fn empty_ready_batch_does_not_consume_a_dispatch_window() {
        let clock = FakeClock::new(OffsetDateTime::UNIX_EPOCH);
        let start = clock.now_monotonic();
        let deadline = start.checked_add(Duration::from_millis(100)).unwrap();
        let finished = start.checked_add(Duration::from_millis(55)).unwrap();
        for has_calls in [true, false] {
            let stamp = EnrichedConstruction::at_entry(
                deadline,
                start.checked_add(Duration::from_millis(25)).unwrap(),
                Duration::from_millis(17),
                Duration::from_millis(29),
                100,
            )
            .unwrap();
            assert!(finished < deadline);
            assert_eq!(
                EnrichmentConstruction::Ready(stamp).check_dispatch(finished, has_calls),
                if has_calls {
                    Err(ModuleTimingError::ConstructionAllowanceExceeded)
                } else {
                    Ok(())
                }
            );
        }
    }

    #[test]
    fn dispatch_refusal_does_not_repeat_entry_warning_or_log_after_original_expiry() {
        let clock = FakeClock::new(OffsetDateTime::UNIX_EPOCH);
        let deadline = AuctionDeadline {
            deadline_at: clock
                .now_monotonic()
                .checked_add(Duration::from_millis(100))
                .unwrap(),
            source: TmaxSource::Request,
        };
        testing_logger::setup();
        super::log_dispatch_refusal(ModuleTimingError::WindowUnavailable, &clock, deadline);
        testing_logger::validate(|captured| assert!(captured.is_empty()));
        super::log_dispatch_refusal(
            ModuleTimingError::ConstructionAllowanceExceeded,
            &clock,
            deadline,
        );
        testing_logger::validate(|captured| {
            assert_eq!(captured.len(), 1);
            assert_eq!(
                captured[0].body,
                "enrichment_construction_allowance_exceeded"
            );
            assert_eq!(captured[0].level, log::Level::Warn);
        });
        testing_logger::setup();
        clock.advance(Duration::from_millis(100));
        super::log_dispatch_refusal(ModuleTimingError::Expired, &clock, deadline);
        super::log_dispatch_refusal(
            ModuleTimingError::ConstructionAllowanceExceeded,
            &clock,
            deadline,
        );
        testing_logger::validate(|captured| assert!(captured.is_empty()));
    }

    #[test]
    fn general_failures_log_even_without_response_warning_capacity() {
        let scope = OriginalModuleScope {
            receivers: Vec::new(),
            entries: Vec::new(),
        };
        for (kind, expected) in [
            (
                GeneralWarningKind::RequiredFactsUnavailable,
                "general_required_facts_unavailable; stage=AllProcessedBidResponses; owner=fake_general",
            ),
            (
                GeneralWarningKind::CallbackFailed,
                "general_callback_failed; stage=AllProcessedBidResponses; owner=fake_general",
            ),
            (
                GeneralWarningKind::InvalidAction,
                "general_action_discarded; stage=AllProcessedBidResponses; owner=fake_general",
            ),
            (
                GeneralWarningKind::WorkLimitExceeded,
                "general_work_limit_exceeded; stage=AllProcessedBidResponses; owner=fake_general",
            ),
        ] {
            for nodes in [7, 8] {
                testing_logger::setup();
                let mut budget = BookkeepingBudget::new(1024, nodes).unwrap();
                let mut bundles = BTreeMap::new();
                let mut warnings = Vec::new();
                append_warnings(
                    &[GeneralWarning {
                        owner: "fake_general",
                        stage: GeneralStage::AllProcessedBidResponses,
                        receiver_index: None,
                        kind,
                        emit_diagnostic: true,
                    }],
                    &scope,
                    &mut budget,
                    &mut bundles,
                    &mut warnings,
                )
                .unwrap();
                assert_eq!(warnings.len(), usize::from(nodes == 8));
                testing_logger::validate(|captured| {
                    let failures: Vec<_> = captured
                        .iter()
                        .filter(|row| row.body != "general_response_diagnostic_omitted")
                        .collect();
                    assert_eq!(failures.len(), 1);
                    assert_eq!(failures[0].target, "auctioneer::modules");
                    assert_eq!(failures[0].level, log::Level::Warn);
                    assert_eq!(failures[0].body, expected);
                });
            }
        }
        testing_logger::setup();
        let mut budget = BookkeepingBudget::new(1024, 8).unwrap();
        append_warnings(
            &[GeneralWarning {
                owner: "fake_general",
                stage: GeneralStage::BidderRequest,
                receiver_index: None,
                kind: GeneralWarningKind::PreDispatchDrop,
                emit_diagnostic: true,
            }],
            &scope,
            &mut budget,
            &mut BTreeMap::new(),
            &mut Vec::new(),
        )
        .unwrap();
        testing_logger::validate(|captured| assert!(captured.is_empty()));
    }

    #[test]
    fn repeated_receiver_warnings_log_once_but_retain_each_response_warning() {
        let scope = OriginalModuleScope {
            receivers: vec![
                BidderName::new("fake_first"),
                BidderName::new("fake_second"),
            ],
            entries: Vec::new(),
        };
        let warnings = [0, 1].map(|receiver_index| GeneralWarning {
            owner: "fake_general",
            stage: GeneralStage::BidderRequest,
            receiver_index: Some(receiver_index),
            kind: GeneralWarningKind::RequiredFactsUnavailable,
            emit_diagnostic: true,
        });
        let mut budget = BookkeepingBudget::new(0x1000, 0x0100).unwrap();
        let mut bundles = BTreeMap::new();
        testing_logger::setup();
        append_warnings(
            &warnings,
            &scope,
            &mut budget,
            &mut bundles,
            &mut Vec::new(),
        )
        .unwrap();
        for name in &scope.receivers {
            assert_eq!(bundles[name].warnings.len(), 1);
            assert_eq!(
                bundles[name].warnings[0].message,
                "general required facts unavailable"
            );
        }
        testing_logger::validate(|captured| {
            assert_eq!(captured.len(), 1);
            assert_eq!(captured[0].target, "auctioneer::modules");
            assert_eq!(captured[0].level, log::Level::Warn);
            assert_eq!(
                captured[0].body,
                "general_required_facts_unavailable; stage=BidderRequest; owner=fake_general"
            );
        });
    }

    #[test]
    fn response_warning_quota_cannot_veto_a_collected_result() {
        let scope = OriginalModuleScope {
            receivers: Vec::new(),
            entries: Vec::new(),
        };
        for stage in [
            GeneralStage::RawBidderResponse,
            GeneralStage::AllProcessedBidResponses,
        ] {
            for nodes in [7, 8] {
                let mut budget = BookkeepingBudget::new(1024, nodes).unwrap();
                let before = budget.retained_peak().unwrap();
                let warning = GeneralWarning {
                    owner: "fake_general",
                    stage,
                    receiver_index: None,
                    kind: GeneralWarningKind::CallbackFailed,
                    emit_diagnostic: true,
                };
                let mut bundles = BTreeMap::new();
                let mut warnings = Vec::new();
                append_warnings(&[warning], &scope, &mut budget, &mut bundles, &mut warnings)
                    .unwrap();
                assert_eq!(warnings.len(), usize::from(nodes == 8));
                assert!(bundles.is_empty());
                if nodes == 7 {
                    assert_eq!(budget.retained_peak().unwrap(), before);
                }
            }
        }
        for nodes in [7, 8] {
            let mut budget = BookkeepingBudget::new(1024, nodes).unwrap();
            let before = budget.retained_peak().unwrap();
            let mut bundles = BTreeMap::new();
            let mut warnings = Vec::new();
            response_engine_warning(
                "general aggregate processing unavailable",
                None,
                &mut budget,
                &mut bundles,
                &mut warnings,
            );
            assert_eq!(warnings.len(), usize::from(nodes == 8));
            assert!(bundles.is_empty());
            if nodes == 7 {
                assert_eq!(budget.retained_peak().unwrap(), before);
            }
        }
    }

    #[test]
    fn plan_identity_accepts_the_same_plan() {
        let actual = empty_general_plan();
        assert!(plans_match(Some(&actual), Some(&actual)));
    }

    #[test]
    fn plan_identity_refuses_each_one_sided_absence() {
        let actual = empty_general_plan();
        assert!(!plans_match(Some(&actual), None));
        assert!(!plans_match(None, Some(&actual)));
    }

    #[test]
    fn plan_identity_refuses_distinct_plans_with_equal_stage_contents() {
        let actual = empty_general_plan();
        let equivalent = empty_general_plan();
        assert!(!ptr::eq(ptr::from_ref(&actual), ptr::from_ref(&equivalent),));
        for (stage, _) in GeneralStages::default().entries() {
            assert!(actual.for_stage(stage).is_empty());
            assert!(equivalent.for_stage(stage).is_empty());
        }
        assert!(!plans_match(Some(&actual), Some(&equivalent)));
        assert!(!plans_match(Some(&equivalent), Some(&actual)));
    }

    fn host_window(clock: &FakeClock) -> HostReadWindow<'_> {
        HostReadWindow::new(
            clock,
            AuctionDeadline {
                deadline_at: clock
                    .now_monotonic()
                    .checked_add(Duration::from_millis(17))
                    .unwrap(),
                source: TmaxSource::Request,
            },
            None,
            Duration::from_millis(3),
        )
        .unwrap()
    }

    fn next_host_call(count: usize) -> usize {
        count.checked_add(1).expect("bounded test calls")
    }

    fn next_timed_host_call(count: u32) -> u32 {
        count.checked_add(1).expect("bounded test calls")
    }

    struct ChangingSource {
        calls: Cell<usize>,
    }

    impl HostRestrictionSource for ChangingSource {
        fn restrictions(&self, _requested: &str, _canonical: &str) -> HostRestrictions {
            panic!("module snapshot must not query bidder permissions");
        }

        fn module_restrictions(&self, _component: Component<'_>) -> Option<HostRestrictions> {
            let ordinal = self.calls.get();
            self.calls.set(next_host_call(ordinal));
            Some(HostRestrictions {
                allow_fetch: ordinal == 0,
                allow_ids: ordinal == 0,
                ..HostRestrictions::default()
            })
        }
    }

    #[test]
    fn host_snapshot_queries_each_role_key_once_and_retains_the_original_answer() {
        let clock = FakeClock::new(OffsetDateTime::UNIX_EPOCH);
        let mut window = host_window(&clock);
        let source = ChangingSource {
            calls: Cell::new(0),
        };
        let mut snapshot = ModuleHostSnapshot {
            entries: Vec::with_capacity(3),
        };
        snapshot
            .insert(
                Component::General("fake_shared"),
                Some(&source),
                &mut window,
            )
            .unwrap();
        snapshot
            .insert(
                Component::General("fake_shared"),
                Some(&source),
                &mut window,
            )
            .unwrap();
        snapshot
            .insert(Component::Rtd("fake_shared"), Some(&source), &mut window)
            .unwrap();
        snapshot
            .insert(
                Component::Analytics("fake_shared"),
                Some(&source),
                &mut window,
            )
            .unwrap();
        assert_eq!(source.calls.get(), 3);
        assert_eq!(snapshot.entries.len(), 3);
        for _ in 0_usize..2_usize {
            let general = snapshot
                .module_restrictions(Component::General("fake_shared"))
                .unwrap();
            assert!(general.allow_fetch);
            assert!(general.allow_ids);
            assert!(
                !snapshot
                    .module_restrictions(Component::Rtd("fake_shared"))
                    .unwrap()
                    .allow_fetch
            );
            assert!(
                !snapshot
                    .module_restrictions(Component::Analytics("fake_shared"))
                    .unwrap()
                    .allow_ids
            );
        }
        assert_eq!(source.calls.get(), 3);
        assert!(
            snapshot
                .module_restrictions(Component::Bidder("fake_shared"))
                .is_none()
        );
        assert!(
            snapshot
                .module_restrictions(Component::General("fake_missing"))
                .is_none()
        );
        assert_eq!(
            snapshot.restrictions("fake_shared", "fake_protocol"),
            HostRestrictions::default()
        );
    }

    #[test]
    fn host_snapshot_retains_absence_without_borrowing_a_permissive_sibling() {
        let clock = FakeClock::new(OffsetDateTime::UNIX_EPOCH);
        let mut window = host_window(&clock);
        let source = ChangingSource {
            calls: Cell::new(0),
        };
        let mut snapshot = ModuleHostSnapshot {
            entries: Vec::with_capacity(2),
        };
        snapshot
            .insert(Component::General("fake_absent"), None, &mut window)
            .unwrap();
        snapshot
            .insert(
                Component::General("fake_present"),
                Some(&source),
                &mut window,
            )
            .unwrap();
        assert!(
            snapshot
                .module_restrictions(Component::General("fake_absent"))
                .is_none()
        );
        assert!(
            snapshot
                .module_restrictions(Component::General("fake_present"))
                .unwrap()
                .allow_fetch
        );
        snapshot
            .insert(
                Component::General("fake_absent"),
                Some(&source),
                &mut window,
            )
            .unwrap();
        assert_eq!(source.calls.get(), 1);
        assert!(
            snapshot
                .module_restrictions(Component::General("fake_absent"))
                .is_none()
        );
    }

    #[test]
    fn host_snapshot_empty_actual_selection_performs_no_host_query() {
        let clock = FakeClock::new(OffsetDateTime::UNIX_EPOCH);
        let source = ChangingSource {
            calls: Cell::new(0),
        };
        let selection = ModuleExecutionSelection::new(
            SettingsView {
                enrichment: None,
                analytics: None,
                general: None,
            },
            None,
            &[],
            &[],
        );
        let snapshot =
            ModuleHostSnapshot::capture(&selection, Some(&source), host_window(&clock), None)
                .unwrap();
        assert!(snapshot.entries.is_empty());
        assert_eq!(snapshot.entries.capacity(), 0);
        assert_eq!(source.calls.get(), 0);
    }

    struct TimedSource<'a> {
        clock: &'a FakeClock,
        elapsed: Duration,
        calls: Cell<u32>,
    }

    fn host_log_registrations() -> (
        &'static [GeneralRegistration],
        &'static AnalyticsRegistration,
        &'static AtomicU32,
    ) {
        use auctioneer_config_data::modules::{Access, DataAccess, RecipientRequirements};
        use auctioneer_provider::analytics::AnalyticsProvider;
        use auctioneer_provider::general::GeneralStageRegistration;
        use auctioneer_provider::module_settings::analytics::SettingsMap;
        use auctioneer_provider::test_support::fake_general::create_general;
        use auctioneer_provider::{ConfiguredEndpoint, ModuleError};

        static ENDPOINT_CALLS: AtomicU32 = AtomicU32::new(0);

        fn forbidden_factory(_settings: Option<&SettingsMap>) -> Box<dyn AnalyticsProvider + '_> {
            panic!("host lookup must not construct analytics");
        }
        fn forbidden_endpoint(
            _settings: Option<&SettingsMap>,
        ) -> Result<ConfiguredEndpoint<'_>, ModuleError> {
            ENDPOINT_CALLS.fetch_add(1, Ordering::Relaxed);
            Err(ModuleError::Unsupported)
        }
        static GENERAL: [GeneralRegistration; 2] = [
            GeneralRegistration {
                key: "fake_host_general",
                resource_contract: "fake_host_contract",
                stages: &[GeneralStageRegistration {
                    stage: GeneralStage::BidderRequest,
                    facts: &[],
                    may_add_blocking: false,
                }],
                factory: create_general,
            },
            GeneralRegistration {
                key: "fake_host_general_later",
                resource_contract: "fake_host_contract",
                stages: &[GeneralStageRegistration {
                    stage: GeneralStage::BidderRequest,
                    facts: &[],
                    may_add_blocking: false,
                }],
                factory: create_general,
            },
        ];
        static ANALYTICS: AnalyticsRegistration = AnalyticsRegistration {
            key: "fake_host_analytics",
            resource_contract: "fake_host_contract",
            data_access: DataAccess {
                ufpd: Access::Omit,
                precise_geo: Access::Omit,
                transaction_ids: Access::Omit,
            },
            recipient: RecipientRequirements {
                vendor_id: 8,
                purposes: &[1],
                legitimate_interests: &[],
                special_features: &[],
            },
            endpoint: forbidden_endpoint,
            factory: forbidden_factory,
        };
        (&GENERAL, &ANALYTICS, &ENDPOINT_CALLS)
    }

    struct WindowedHostSource<'a> {
        clock: &'a FakeClock,
        case: u8,
        calls: Cell<u32>,
    }
    impl HostRestrictionSource for WindowedHostSource<'_> {
        fn restrictions(&self, _requested: &str, _canonical: &str) -> HostRestrictions {
            panic!("module host reads must remain role-specific");
        }
        fn module_restrictions(&self, component: Component<'_>) -> Option<HostRestrictions> {
            self.calls.set(next_timed_host_call(self.calls.get()));
            if self.case == 1 || self.case == 2 && matches!(component, Component::Analytics(_)) {
                self.clock.advance(Duration::from_millis(100));
            }
            if self.case == 7
                || self.case == 6 && component == Component::General("fake_host_general_later")
            {
                self.clock.advance(Duration::from_millis(4));
            }
            if self.case == 8 {
                self.clock.advance(Duration::from_millis(15));
            }
            if self.case == 9 {
                self.clock.advance(Duration::from_millis(2));
            }
            if self.case == 3
                || self.case == 6 && component == Component::General("fake_host_general")
            {
                None
            } else {
                Some(HostRestrictions {
                    allow_fetch: !matches!(self.case, 2 | 4),
                    ..HostRestrictions::default()
                })
            }
        }
    }
    #[test]
    fn host_capability_logs_distinguish_missing_answers_from_exhausted_windows() {
        let (general, analytics_owner, endpoint_calls) = host_log_registrations();
        endpoint_calls.store(0, Ordering::Relaxed);
        for case in 0_u8..10 {
            testing_logger::setup();
            let clock = FakeClock::new(OffsetDateTime::UNIX_EPOCH);
            let source = WindowedHostSource {
                clock: &clock,
                case,
                calls: Cell::new(0),
            };
            let plan = GeneralPlan::try_new(
                &GeneralStages {
                    bidder_request: if case == 6 {
                        vec!["fake_host_general".into(), "fake_host_general_later".into()]
                    } else {
                        vec!["fake_host_general".into()]
                    },
                    ..GeneralStages::default()
                },
                general,
            )
            .unwrap();
            let analytics_owners = [analytics_owner];
            let analytics = if case == 2 {
                &analytics_owners[..]
            } else {
                &[][..]
            };
            let selection = ModuleExecutionSelection::new(
                SettingsView {
                    enrichment: None,
                    analytics: None,
                    general: None,
                },
                Some(&plan),
                &[],
                analytics,
            );
            let deadline = AuctionDeadline {
                deadline_at: clock
                    .now_monotonic()
                    .checked_add(Duration::from_millis(match case {
                        0 => 40,
                        6 | 7 => 1_000,
                        8 => 60,
                        9 => 47,
                        _ => 100,
                    }))
                    .unwrap(),
                source: TmaxSource::Request,
            };
            let window = HostReadWindow::new(
                &clock,
                deadline,
                None,
                Duration::from_millis(if case >= 6 { 3 } else { 200 }),
            )
            .unwrap();
            ModuleHostSnapshot::capture(
                &selection,
                Some(&source),
                window,
                Some(ModuleRequestTiming {
                    minimum_bidder_window_ms: 17,
                    construction_allowance_ms: 29,
                }),
            )
            .unwrap();
            assert_eq!(endpoint_calls.load(Ordering::Relaxed), 0);
            assert_eq!(
                source.calls.get(),
                if case == 0 {
                    0
                } else if case == 2 || case == 6 {
                    2
                } else {
                    1
                }
            );
            testing_logger::validate(|captured| {
                let diagnostics: Vec<_> = captured
                    .iter()
                    .filter(|entry| entry.target == "auctioneer::modules")
                    .map(|entry| entry.body.as_str())
                    .collect();
                let expected: &[&str] = match case {
                    0 | 9 => &["general_engine_unavailable; stage=ProcessedAuctionRequest"],
                    3 | 6 => &["general_host_ceiling_unavailable"],
                    4 => &["general_host_execution_denied; owner=fake_host_general"],
                    7 | 8 => &["general_host_read_too_slow"],
                    _ => &[],
                };
                assert_eq!(diagnostics, expected, "host case {case}");
            });
        }
    }

    impl HostRestrictionSource for TimedSource<'_> {
        fn restrictions(&self, _requested: &str, _canonical: &str) -> HostRestrictions {
            panic!("module time fence cannot query bidder permissions");
        }

        fn module_restrictions(&self, _component: Component<'_>) -> Option<HostRestrictions> {
            self.calls.set(next_timed_host_call(self.calls.get()));
            self.clock.advance(self.elapsed);
            Some(HostRestrictions {
                allow_fetch: true,
                ..HostRestrictions::default()
            })
        }
    }

    #[test]
    fn host_query_sync_bound_uses_actual_source_time_with_adjacent_positive() {
        for elapsed_ms in [2_u64, 3, 4] {
            let clock = FakeClock::new(OffsetDateTime::UNIX_EPOCH);
            let mut window = host_window(&clock);
            let source = TimedSource {
                clock: &clock,
                elapsed: Duration::from_millis(elapsed_ms),
                calls: Cell::new(0),
            };
            let result = window.read(Component::General("fake_owner"), Some(&source));
            assert_eq!(source.calls.get(), 1);
            if elapsed_ms <= 3 {
                assert!(
                    result
                        .expect("within the existing synchronous bound")
                        .unwrap()
                        .allow_fetch
                );
            } else {
                result.expect_err("slow real host lookup must not authorize callbacks");
            }
        }
    }

    #[test]
    fn host_query_original_expiry_prevents_the_query() {
        let clock = FakeClock::new(OffsetDateTime::UNIX_EPOCH);
        let mut expired = host_window(&clock);
        let source = TimedSource {
            clock: &clock,
            elapsed: Duration::ZERO,
            calls: Cell::new(0),
        };
        clock.advance(Duration::from_millis(17));
        expired
            .read(Component::Rtd("fake_owner"), Some(&source))
            .expect_err("an expired original auction cannot query host permissions");
        assert_eq!(source.calls.get(), 0);
    }

    #[test]
    fn host_query_post_call_cutoff_rejects_the_answer() {
        let clock = FakeClock::new(OffsetDateTime::UNIX_EPOCH);
        let deadline = AuctionDeadline {
            deadline_at: clock
                .now_monotonic()
                .checked_add(Duration::from_millis(17))
                .unwrap(),
            source: TmaxSource::Request,
        };
        let mut protected = HostReadWindow::new(
            &clock,
            deadline,
            Some(ModuleRequestTiming {
                minimum_bidder_window_ms: 5,
                construction_allowance_ms: 3,
            }),
            Duration::from_millis(3),
        )
        .unwrap();
        let source = TimedSource {
            clock: &clock,
            elapsed: Duration::from_millis(1),
            calls: Cell::new(0),
        };
        clock.advance(Duration::from_millis(8));
        protected
            .read(Component::Analytics("fake_owner"), Some(&source))
            .expect_err("an answer at the protected cutoff cannot authorize later work");
        assert_eq!(source.calls.get(), 1);
    }

    #[test]
    fn final_stage_warning_logs_even_when_diagnostic_funding_is_refused() {
        for funded in [true, false] {
            testing_logger::setup();
            let mut budget = BookkeepingBudget::new(1024, 64).unwrap();
            let before = budget.retained_peak().unwrap();
            let mut warnings = Vec::new();
            let result = append_final_diagnostics(
                &Ok(FinalOutcome {
                    warnings: vec![GeneralWarning {
                        owner: "fake_final_observer",
                        stage: GeneralStage::AuctionResponse,
                        receiver_index: None,
                        kind: GeneralWarningKind::CallbackFailed,
                        emit_diagnostic: true,
                    }],
                }),
                &mut budget,
                &mut warnings,
                |_peak| {
                    if funded {
                        Ok(())
                    } else {
                        Err(AuctionError::Internal("fake funding refusal".into()))
                    }
                },
            );
            assert_eq!(result.is_ok(), funded);
            assert_eq!(warnings.len(), usize::from(funded));
            assert_eq!(budget.retained_peak().unwrap() == before, !funded);
            testing_logger::validate(|captured| {
                assert_eq!(captured.len(), 1);
                assert_eq!(captured[0].target, "auctioneer::modules");
                assert_eq!(captured[0].level, log::Level::Warn);
                assert_eq!(
                    captured[0].body,
                    "general_callback_failed; stage=AuctionResponse; owner=fake_final_observer"
                );
            });
        }
    }

    #[test]
    fn final_diagnostic_admission_failure_preserves_metadata_and_counter_state() {
        let mut budget = BookkeepingBudget::new(1024, 64).unwrap();
        budget.response("fake_result").unwrap();
        let before = budget.retained_peak().unwrap();
        let mut warnings = vec![ErrorEntry {
            code: 6,
            message: "fake existing warning".into(),
        }];
        let calls = Cell::new(0_u32);
        let result = append_final_diagnostics(
            &Err(GeneralExecutionError::InvalidInput),
            &mut budget,
            &mut warnings,
            |peak| {
                assert!(peak > before);
                calls.set(1);
                Err(AuctionError::Internal("fake funding refusal".into()))
            },
        );
        result.expect_err("unfunded final diagnostics must be discarded transactionally");
        assert_eq!(calls.get(), 1);
        assert_eq!(budget.retained_peak().unwrap(), before);
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].message, "fake existing warning");
    }

    #[test]
    fn final_diagnostics_admit_before_copying_and_skip_funding_when_nothing_changed() {
        let mut budget = BookkeepingBudget::new(1024, 64).unwrap();
        budget.response("fake_result").unwrap();
        let before = budget.retained_peak().unwrap();
        let mut warnings = Vec::new();
        append_final_diagnostics(
            &Ok(FinalOutcome {
                warnings: Vec::new(),
            }),
            &mut budget,
            &mut warnings,
            |_peak| panic!("no diagnostic needs no new funding"),
        )
        .unwrap();
        assert!(warnings.is_empty());
        assert_eq!(budget.retained_peak().unwrap(), before);
        append_final_diagnostics(
            &Err(GeneralExecutionError::InvalidInput),
            &mut budget,
            &mut warnings,
            |peak| {
                assert!(peak > before);
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].code, 10999);
        assert_eq!(warnings[0].message, "general final observation unavailable");
        assert!(budget.retained_peak().unwrap() > before);
    }

    #[test]
    fn final_diagnostic_quota_failure_cannot_consume_budget_or_reach_receipt_funding() {
        for (bytes, nodes) in [(1_u64, 64_u32), (1024, 7)] {
            let mut budget = BookkeepingBudget::new(bytes, nodes).unwrap();
            let before = budget.retained_peak().unwrap();
            let mut warnings = Vec::new();
            append_final_diagnostics(
                &Err(GeneralExecutionError::InvalidInput),
                &mut budget,
                &mut warnings,
                |_peak| panic!("quota refusal precedes receipt funding"),
            )
            .expect_err("diagnostic quota refusal must precede receipt funding");
            assert_eq!(budget.retained_peak().unwrap(), before);
            assert!(warnings.is_empty());
        }
    }
}
