//! Owned preparation; engine views borrow only inside the consuming future.

use super::analytics::{AnalyticsAdmission, AnalyticsPayload, AnalyticsRecipient};
use super::{
    AuctionFailure, AuctionFailureReason, AuctionFunding, AuctionResourceProfile, AuctionServices,
    CompletedAuction,
};
use crate::config::module_settings::RuntimeModuleSettings;
use crate::config::resolve::limits_for_request;
use crate::config::{bidder_settings::RuntimeBidderSettings, resolve::ResolvedAccountOwned};
use auctioneer_config::currency::FloorCurrencyConfig;
use auctioneer_config::modules::{ModuleAnalyticsTiming, ModuleRequestTiming};
use auctioneer_config_data::types::HostConfig;
use auctioneer_exchange::context::ModuleExecutionInput;
use auctioneer_exchange::{
    AuctionContext, AuctionPlan, ExchangeFeatures, ResolvedAccount, run::AnalyticsProjection,
    run_auction,
};
use auctioneer_openrtb::NormalizedBidRequest;
use auctioneer_provider::module_resources::ModuleExecutionSelection;
use auctioneer_provider::{BidderName, FloorConversion};
use auctioneer_provider::{analytics::AnalyticsRegistration, enrichment::EnrichmentRegistration};
use auctioneer_runtime::{ChargeKind, ResolvedIsolateLimits, bounded_json::JsonFieldShape};
use std::time::Duration;
use std::{collections::BTreeMap, fmt, mem::take};

pub(super) struct PreparedState {
    pub request: NormalizedBidRequest,
    pub host: HostConfig,
    pub account: ResolvedAccountOwned,
    pub plan: AuctionPlan,
    pub settings: RuntimeBidderSettings,
    pub floor_currency: Option<FloorCurrencyConfig>,
    pub timeouts: BTreeMap<BidderName, u32>,
    pub features: ExchangeFeatures,
    pub original_ext: JsonFieldShape,
    pub debug_requested: bool,
    pub modules: Option<Box<PreparedModules>>,
}

/// Selected destination owners only. General order already belongs to the plan.
pub(super) struct PreparedModules {
    pub settings: RuntimeModuleSettings,
    pub enrichment: Vec<&'static EnrichmentRegistration>,
    pub analytics: Vec<&'static AnalyticsRegistration>,
    pub request_timing: Option<ModuleRequestTiming>,
    pub analytics_timing: Option<ModuleAnalyticsTiming>,
}

impl PreparedState {
    fn module_input<'a>(
        &'a self,
        profile: &'a AuctionResourceProfile,
    ) -> Result<Option<ModuleExecutionInput<'a>>, AuctionFailureReason> {
        let Some(modules) = self.modules.as_deref() else {
            return Ok(None);
        };
        let unavailable = || AuctionFailureReason::Unavailable("module execution is unavailable");
        let resources = profile.module_resources().ok_or_else(unavailable)?;
        ModuleExecutionInput::try_new(
            resources,
            ModuleExecutionSelection::new(
                modules.settings.as_view(),
                self.plan.general_plan(),
                &modules.enrichment,
                &modules.analytics,
            ),
            modules.request_timing,
            modules.analytics_timing,
        )
        .map(Some)
        .map_err(|_error| unavailable())
    }

    fn analytics_payload(
        &self,
        projection: AnalyticsProjection,
        limits: ResolvedIsolateLimits,
        maximum_sync_duration: Duration,
    ) -> Option<AnalyticsPayload> {
        let recipients = projection
            .recipients
            .into_iter()
            .filter_map(|(registration, grants)| {
                AnalyticsRecipient::admit(registration, grants, projection.reads)
            })
            .collect::<Vec<_>>();
        if recipients.is_empty() {
            return None;
        }
        let settings = self
            .modules
            .as_deref()
            .and_then(|modules| modules.settings.as_view().analytics)
            .map(|settings| {
                settings.project(|name| {
                    recipients
                        .iter()
                        .any(|recipient| recipient.registration().key == name)
                })
            });
        Some(AnalyticsPayload::new(
            projection.summary,
            settings,
            recipients,
            analytics_limits(&limits, &self.host),
            maximum_sync_duration,
        ))
    }
}

fn analytics_limits(envelope: &ResolvedIsolateLimits, host: &HostConfig) -> ResolvedIsolateLimits {
    let mut limits = limits_for_request(envelope, host);
    limits.max_outbound_requests = u32::try_from(host.resource_limits.max_outbound_requests)
        .unwrap_or(u32::MAX)
        .min(envelope.max_outbound_requests);
    limits
}

fn admit_analytics(
    services: &AuctionServices<'_>,
    input: Option<&ModuleExecutionInput<'_>>,
) -> Option<AnalyticsAdmission> {
    let selected_input =
        input.filter(|module_selection| !module_selection.selection().analytics.is_empty())?;
    let host = services.analytics_host?;
    let peak = selected_input.resources().analytics_peak_bytes()?;
    let timing = selected_input.analytics_timing()?;
    match host.try_admit(peak, Duration::from_millis(timing.total_lifetime_ms)) {
        Ok(admission) => Some(admission),
        Err(_error) => {
            log::warn!(target: "auctioneer::modules", "analytics auxiliary admission unavailable");
            None
        }
    }
}

/// Request-owned policy projection followed by explicit borrowed host services.
pub struct PreparedAuction<'host> {
    state: Box<PreparedState>,
    services: AuctionServices<'host>,
    funding: AuctionFunding,
}

impl<'host> PreparedAuction<'host> {
    pub(super) fn new(
        state: PreparedState,
        services: AuctionServices<'host>,
        funding: AuctionFunding,
    ) -> Self {
        Self {
            state: Box::new(state),
            services,
            funding,
        }
    }

    pub(crate) fn debug_requested(&self) -> bool {
        self.state.debug_requested
    }
    /// Run the one engine path; no request context or config owner is retained.
    ///
    /// # Errors
    /// Returns a funded failure for expired execution, construction or engine refusal.
    pub async fn run(mut self) -> Result<CompletedAuction, AuctionFailure> {
        let services = &self.services;
        if services.deadline_spent() {
            return Err(AuctionFailure::new(
                AuctionFailureReason::Deadline,
                self.funding,
            ));
        }
        let construction = match services.resources.construction_limits() {
            Ok(limits) => limits,
            Err(error) => {
                return Err(AuctionFailure::new(
                    AuctionFailureReason::Resource(error),
                    self.funding,
                ));
            }
        };
        let id = take(&mut self.state.account.id);
        let state = &self.state;
        let module_input = match state.module_input(services.resources) {
            Ok(input) => input,
            Err(reason) => return Err(AuctionFailure::new(reason, self.funding)),
        };
        let analytics_admission = admit_analytics(services, module_input.as_ref());
        let resolved = ResolvedAccount {
            id,
            source: state.account.source,
            config: &state.account.config,
        };
        let result = {
            let (audit, receipts) = self.funding.parts();
            let mut context = AuctionContext::with_request_start_ext(
                services.request_start,
                &state.host,
                &resolved,
                services.bidders,
                services.fanout,
                services.clock,
                services.rng,
                services.gvl_store,
                services.gcl,
                services.now,
                state.debug_requested,
                state.features,
                &state.timeouts,
            );
            context.entry_point = services.entry_point;
            context.outer_deadline = services.outer_deadline;
            context.host_restrictions = Some(services.restrictions);
            context.bidder_bindings = services.bidder_bindings;
            context.original_request_ext_shape = state.original_ext;
            context.bidder_settings = Some(&state.settings);
            context.credential_source = services.credentials;
            context.schema_scratch_bytes = services.resources.schema_scratch_bytes();
            context.floor_currency =
                FloorConversion::new(state.floor_currency.as_ref(), services.now.unix_timestamp());
            context.projection_reservation = receipts
                .iter()
                .find(|held| held.kind() == ChargeKind::Projection);
            context.response_reservation = receipts
                .iter()
                .find(|held| held.kind() == ChargeKind::Response);
            context.construction_limits = Some(construction);
            context.modules = module_input.as_ref();
            context.analytics_admitted = analytics_admission.is_some();
            run_auction(&state.request, &context, &state.plan, audit).await
        };
        drop(resolved);
        match result {
            Ok(mut outcome) => {
                let pending = match (
                    module_input.as_ref(),
                    analytics_admission,
                    outcome.take_analytics(),
                ) {
                    (Some(input), Some(admission), Some(projection)) => state
                        .analytics_payload(
                            projection,
                            services.resources.inputs().limits,
                            input.resources().envelope().maximum_sync_duration,
                        )
                        .map(|payload| admission.bind_owned(payload)),
                    _ => None,
                };
                drop(self.state);
                Ok(CompletedAuction::new(outcome, self.funding).with_analytics(pending))
            }
            Err(error) => Err(AuctionFailure::new(
                AuctionFailureReason::Engine(error),
                self.funding,
            )),
        }
    }
}

impl fmt::Debug for PreparedAuction<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PreparedAuction").finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::analytics_limits;
    use crate::test_support::boot_parity_fixture;

    #[test]
    fn analytics_uses_lower_policy_caps_without_widening_the_installed_envelope() {
        let envelope =
            boot_parity_fixture::profile_for_adapter("unequal_explicit_caps", "axum").limits;
        assert_eq!(envelope.max_outbound_requests, 2);
        assert_eq!(envelope.max_outbound_request_bytes, 0x0004_0000);
        for (requests, bytes, expected_requests, expected_bytes) in [
            (1, u64::MAX, 1, 0x0004_0000),
            (usize::MAX, 1_024, 2, 1_024),
            (usize::MAX, u64::MAX, 2, 0x0004_0000),
        ] {
            let mut host = auctioneer_config_data::product_host_default().clone();
            host.resource_limits.max_outbound_requests = requests;
            host.resource_limits.max_outbound_request_bytes = bytes;
            let limits = analytics_limits(&envelope, &host);
            assert_eq!(limits.max_outbound_requests, expected_requests);
            assert_eq!(limits.max_outbound_request_bytes, expected_bytes);
            assert_eq!(
                limits.max_concurrent_auctions,
                envelope.max_concurrent_auctions
            );
            assert_eq!(limits.aux_route_peak_bytes, envelope.aux_route_peak_bytes);
        }
    }
}
