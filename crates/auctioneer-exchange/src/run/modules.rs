//! Original attribution and bounded General handoffs inside the one auction driver.

use crate::alias::AliasMap;
use crate::bookkeeping::BookkeepingBudget;
use crate::context::AuctionContext;
use crate::general::execution::{
    FinalOutcome, GeneralExecution, GeneralExecutionError, GeneralExecutionInput, GeneralWarning,
    GeneralWarningKind, ReceiverOutcome, ScopedBid,
};
use crate::module_timing::request_stage_cutoff;
use crate::response::{BidderResultBundle, ErrorEntry};
use crate::scrub::decision::Disclosure;
use crate::split::BidderParticipation;
use crate::targeting::Winner;
use crate::{AuctionDeadline, AuctionError, AuctionPlan};
use auctioneer_config_data::modules::{GeneralStage, ModuleRequestTiming};
use auctioneer_openrtb::types::bid_request::BidRequest;
use auctioneer_privacy::{Component, HostRestrictionSource, HostRestrictions};
use auctioneer_provider::BidderName;
use auctioneer_provider::general::{ReceiverFacts, RequestedEntryFacts};
use auctioneer_provider::module_resources::ModuleExecutionSelection;
use auctioneer_runtime::{
    ChargeKind, Clock, MonotonicInstant, ResourceError, checked_allocation_capacity,
};
use std::collections::BTreeMap;
use std::ptr;
use std::time::Duration;

/// Real host queries consume the same stage window as the later callbacks.
/// Reading a frozen answer must not hide the cost of obtaining that answer.
pub(super) struct HostReadWindow<'a> {
    clock: &'a dyn Clock,
    cutoff: MonotonicInstant,
    last: MonotonicInstant,
    maximum_sync_duration: Duration,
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

    fn sample(&mut self) -> Result<MonotonicInstant, AuctionError> {
        let now = self.clock.now_monotonic();
        if now < self.last || now >= self.cutoff {
            return Err(unavailable());
        }
        self.last = now;
        Ok(now)
    }

    fn read(
        &mut self,
        component: Component<'static>,
        source: Option<&dyn HostRestrictionSource>,
    ) -> Result<Option<HostRestrictions>, AuctionError> {
        let started = self.sample()?;
        let answer = source.and_then(|source| source.module_restrictions(component));
        let finished = self.sample()?;
        let elapsed = finished
            .checked_duration_since(started)
            .ok_or_else(unavailable)?;
        if elapsed > self.maximum_sync_duration {
            return Err(unavailable());
        }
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
        if let Some(plan) = selection.general {
            for stage in stages {
                for owner in plan.for_stage(stage) {
                    snapshot.insert(Component::General(owner.key), source, &mut window)?;
                }
            }
        }
        for owner in selection.enrichment {
            snapshot.insert(Component::Rtd(owner.key), source, &mut window)?;
        }
        for owner in selection.analytics {
            snapshot.insert(Component::Analytics(owner.key), source, &mut window)?;
        }
        window.sample()?;
        Ok(snapshot)
    }

    fn insert(
        &mut self,
        component: Component<'static>,
        source: Option<&dyn HostRestrictionSource>,
        window: &mut HostReadWindow<'_>,
    ) -> Result<(), AuctionError> {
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
    match (plan.general_plan(), input.selection().general) {
        (Some(actual), Some(selected)) if ptr::eq(actual, selected) => {}
        (None, None) => return Ok(None),
        _ => return Err(unavailable()),
    }
    let general = plan.general_plan().ok_or_else(unavailable)?;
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
                receiver: scope.receiver(name, aliases)?,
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
        .filter_map(|(impression_index, winner)| {
            winner.as_ref().map(|winner| {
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

pub(super) fn append_warnings(
    warnings: &[GeneralWarning],
    scope: &OriginalModuleScope,
    bookkeeping: &mut BookkeepingBudget,
    bundles: &mut BTreeMap<BidderName, BidderResultBundle>,
    prebid: &mut Vec<ErrorEntry>,
) -> Result<(), AuctionError> {
    for warning in warnings {
        let Some(message) = warning_message(warning) else {
            continue;
        };
        let receiver = warning
            .receiver_index
            .map(|index| scope.receivers.get(index).ok_or_else(invalid_scope))
            .transpose()?;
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

pub(super) struct ResponseScope<'a> {
    pub original: &'a OriginalModuleScope,
    pub plan: &'a AuctionPlan,
    pub aliases: &'a AliasMap,
    pub request: &'a BidRequest,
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
    let mut identities = candidate_ids(bundles)?;
    let Some(general) = plan.general_plan() else {
        return Err(unavailable());
    };
    if !general
        .for_stage(GeneralStage::RawBidderResponse)
        .is_empty()
    {
        for name in &scope.receivers {
            let Some(bundle) = bundles.get(name).filter(|bundle| bundle.dispatched) else {
                continue;
            };
            let ids = identities.get(name).ok_or_else(invalid_scope)?;
            let result =
                scoped_bids(scope, aliases, request, name, bundle, ids).and_then(|facts| {
                    driver
                        .raw(&scope.receiver(name, aliases)?, &facts)
                        .map_err(general_error)
                });
            match result {
                Ok(outcome) => {
                    append_warnings(&outcome.warnings, scope, bookkeeping, bundles, prebid)?;
                    let bundle = bundles.get_mut(name).ok_or_else(invalid_scope)?;
                    let ids = identities.get_mut(name).ok_or_else(invalid_scope)?;
                    retain_candidates(bundle, ids, &outcome.keep)?;
                }
                Err(_error) => {
                    bundles
                        .get_mut(name)
                        .ok_or_else(invalid_scope)?
                        .bids
                        .clear();
                    identities.get_mut(name).ok_or_else(invalid_scope)?.clear();
                    engine_warning(
                        "general receiver processing unavailable",
                        Some(name),
                        bookkeeping,
                        bundles,
                        prebid,
                    )?;
                }
            }
        }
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
                for bundle in bundles.values_mut() {
                    bundle.bids.clear();
                }
                for ids in identities.values_mut() {
                    ids.clear();
                }
                engine_warning(
                    "general aggregate processing unavailable",
                    None,
                    bookkeeping,
                    bundles,
                    prebid,
                )?;
            }
        }
    }
    Ok(identities)
}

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
    let diagnostic = append_final_diagnostics(&result, bookkeeping, prebid, fund_diagnostics);
    if diagnostic.is_err() {
        log::warn!("general final diagnostic omitted: response metadata capacity unavailable");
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
    use super::{HostReadWindow, ModuleHostSnapshot, append_final_diagnostics};
    use crate::bookkeeping::BookkeepingBudget;
    use crate::fanout::TmaxSource;
    use crate::general::execution::{FinalOutcome, GeneralExecutionError};
    use crate::response::ErrorEntry;
    use crate::{AuctionDeadline, AuctionError};
    use auctioneer_config_data::modules::ModuleRequestTiming;
    use auctioneer_privacy::{Component, HostRestrictionSource, HostRestrictions};
    use auctioneer_provider::module_resources::ModuleExecutionSelection;
    use auctioneer_provider::module_settings::SettingsView;
    use auctioneer_runtime::{Clock as _, FakeClock};
    use std::cell::Cell;
    use std::time::Duration;
    use time::OffsetDateTime;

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

    struct ChangingSource {
        calls: Cell<usize>,
    }

    impl HostRestrictionSource for ChangingSource {
        fn restrictions(&self, _requested: &str, _canonical: &str) -> HostRestrictions {
            panic!("module snapshot must not query bidder permissions");
        }

        fn module_restrictions(&self, _component: Component<'_>) -> Option<HostRestrictions> {
            let ordinal = self.calls.get();
            self.calls
                .set(ordinal.checked_add(1).expect("bounded test calls"));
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
        for _ in 0..2 {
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
            ModuleHostSnapshot::capture(&selection, Some(&source), host_window(&clock)).unwrap();
        assert!(snapshot.entries.is_empty());
        assert_eq!(snapshot.entries.capacity(), 0);
        assert_eq!(source.calls.get(), 0);
    }

    struct TimedSource<'a> {
        clock: &'a FakeClock,
        elapsed: Duration,
        calls: Cell<u32>,
    }

    impl HostRestrictionSource for TimedSource<'_> {
        fn restrictions(&self, _requested: &str, _canonical: &str) -> HostRestrictions {
            panic!("module time fence cannot query bidder permissions");
        }

        fn module_restrictions(&self, _component: Component<'_>) -> Option<HostRestrictions> {
            self.calls
                .set(self.calls.get().checked_add(1).expect("bounded test calls"));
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
