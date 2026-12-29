//! Owned analytics handoff, not an SDK post-egress capability or qualification.

use super::audit::CompletionStatus;
use auctioneer_exchange::module_timing::{ModuleTimingError, analytics_deadline};
use auctioneer_exchange::module_transport::ModuleTransport;
use auctioneer_privacy::module_decision::{
    DerivedReadSet, RecipientGrants, derived_analytics_allowed,
};
use auctioneer_provider::analytics::{AnalyticsRegistration, AnalyticsSummary};
use auctioneer_provider::module_settings::analytics::SettingsMap;
use auctioneer_runtime::aux_work::{AuxWorkBudget, AuxWorkError, OwnedAuxWorkReservation};
use auctioneer_runtime::{AuxGate, AuxPermit, Clock, MonotonicInstant, ResolvedIsolateLimits};
use futures::future::LocalBoxFuture;
use std::future::ready;
use std::ptr;
use std::sync::Arc;
use std::time::Duration;

/// Move only owned data to the admitted host lane, then construct its local future.
/// A Send factory does not make the resulting future Send.
pub type PostEgressStart = Box<dyn FnOnce() -> LocalBoxFuture<'static, ()> + Send>;

/// Fixed executor refusals, without provider or host diagnostics.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AnalyticsStartError {
    Unavailable,
    CapacityUnavailable,
}

/// Explicit productive host execution, never an implicit SDK capability.
/// Implementations must accept without waiting or queueing additional work.
/// Accepted factories run on the admitted execution lane; their local futures
/// need not be Send. Rejected factories are dropped before returning.
pub trait PostEgressExecutor: Send + Sync {
    /// Enter the existing bounded post-egress lifetime without awaiting delivery.
    ///
    /// # Errors
    /// Refuses unavailable execution and releases the supplied owned factory.
    fn try_start(&self, start: PostEgressStart) -> Result<(), AnalyticsStartError>;
}

/// Accepted owned host facts, not another resource source or a new ledger.
/// The supplied ledger must be the host's existing accepted Arc-owned ledger.
/// The plain static boot ledger cannot be reconstructed or copied into one.
/// A wave transport alone establishes no productive post-egress SDK lifetime.
pub struct AnalyticsHost {
    transport: Arc<dyn ModuleTransport>,
    clock: Arc<dyn Clock>,
    aux_gate: Arc<AuxGate>,
    aux_work: Arc<AuxWorkBudget>,
    productive_until: MonotonicInstant,
    executor: Arc<dyn PostEgressExecutor>,
}

impl AnalyticsHost {
    /// Retain the host's already-funded owners and explicit finite lifetime.
    /// This moves existing capabilities without creating clients or ledgers.
    /// The productive deadline belongs to the supplied clock's monotonic domain.
    #[must_use]
    pub fn new(
        transport: Arc<dyn ModuleTransport>,
        clock: Arc<dyn Clock>,
        aux_gate: Arc<AuxGate>,
        aux_work: Arc<AuxWorkBudget>,
        productive_until: MonotonicInstant,
        executor: Arc<dyn PostEgressExecutor>,
    ) -> Self {
        Self {
            transport,
            clock,
            aux_gate,
            aux_work,
            productive_until,
            executor,
        }
    }

    /// Match the request's exact host owners, not a role or clock-domain guess.
    pub(super) fn matches_request_owner(
        &self,
        transport: &dyn ModuleTransport,
        clock: &dyn Clock,
    ) -> bool {
        ptr::eq(self.transport.as_ref(), transport) && ptr::eq(self.clock.as_ref(), clock)
    }

    /// Admit existing capacity before any summary/settings handoff is copied.
    /// The auction owner supplies the peak from its profile-bound qualification,
    /// never from an operator setting, observed allocation or spare auction work.
    pub(super) fn try_admit(
        self: &Arc<Self>,
        qualified_peak: u64,
        total_lifetime: Duration,
    ) -> Result<AnalyticsAdmission, AnalyticsAdmissionError> {
        analytics_deadline(
            self.clock.now_monotonic(),
            self.productive_until,
            total_lifetime,
        )
        .map_err(AnalyticsAdmissionError::Timing)?;
        let permit = self
            .aux_gate
            .try_acquire()
            .ok_or(AnalyticsAdmissionError::CapacityUnavailable)?;
        let work = self
            .aux_work
            .reserve_owned(qualified_peak)
            .map_err(AnalyticsAdmissionError::Work)?;
        let admission = AnalyticsAdmission {
            host: Arc::clone(self),
            total_lifetime,
            funding: AnalyticsFunding {
                _permit: permit,
                work,
            },
        };
        // Tests-first refusal: retain no admitted owner or copied payload.
        drop(admission);
        Err(AnalyticsAdmissionError::CapacityUnavailable)
    }
}

/// Fixed admission failures; qualification matching remains the auction's owner.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum AnalyticsAdmissionError {
    Timing(ModuleTimingError),
    CapacityUnavailable,
    Work(AuxWorkError),
}

struct AnalyticsFunding {
    _permit: AuxPermit,
    work: OwnedAuxWorkReservation,
}

/// Retains the same originating grants after the request context is gone.
pub(super) struct AnalyticsRecipient {
    registration: &'static AnalyticsRegistration,
    grants: RecipientGrants,
}

impl AnalyticsRecipient {
    /// Gate derived counts before the caller constructs their summary.
    pub(super) fn admit(
        registration: &'static AnalyticsRegistration,
        grants: RecipientGrants,
        reads: DerivedReadSet,
    ) -> Option<Self> {
        derived_analytics_allowed(reads, &registration.data_access, &grants).then_some(Self {
            registration,
            grants,
        })
    }

    pub(super) const fn registration(&self) -> &'static AnalyticsRegistration {
        self.registration
    }

    pub(super) const fn grants(&self) -> RecipientGrants {
        self.grants
    }
}

/// Only the already-authorized minimal data, never a request or completed result.
pub(super) struct AnalyticsPayload {
    summary: AnalyticsSummary,
    settings: Option<SettingsMap>,
    recipients: Vec<AnalyticsRecipient>,
    limits: ResolvedIsolateLimits,
    maximum_sync_duration: Duration,
}

impl AnalyticsPayload {
    /// The caller must admit recipients before constructing the derived summary.
    /// Limits are copied from the same accepted auction profile, never defaults.
    pub(super) fn new(
        summary: AnalyticsSummary,
        settings: Option<SettingsMap>,
        recipients: Vec<AnalyticsRecipient>,
        limits: ResolvedIsolateLimits,
        maximum_sync_duration: Duration,
    ) -> Self {
        Self {
            summary,
            settings,
            recipients,
            limits,
            maximum_sync_duration,
        }
    }
}

/// Admission precedes copying; both owners remain live until terminal cleanup.
pub(super) struct AnalyticsAdmission {
    host: Arc<AnalyticsHost>,
    total_lifetime: Duration,
    funding: AnalyticsFunding,
}

impl AnalyticsAdmission {
    /// Move the selected snapshot only after its separate reservation exists.
    pub(super) fn bind_owned(self, payload: AnalyticsPayload) -> PendingAnalytics {
        PendingAnalytics {
            payload,
            admission: self,
        }
    }
}

/// Response ownership holds this without running a provider or transport.
pub(super) struct PendingAnalytics {
    payload: AnalyticsPayload,
    admission: AnalyticsAdmission,
}

/// The core-selected driver is constructed on the host lane, not a Send task.
pub(super) type AnalyticsDriver = fn(AnalyticsOperation) -> LocalBoxFuture<'static, ()>;

/// Exact-once start disposition; no result or response can be changed here.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum AnalyticsStart {
    Started,
    ResponseNotCompleted,
    Timing(ModuleTimingError),
    Executor(AnalyticsStartError),
}

impl PendingAnalytics {
    /// Anchor the one successful completion signal in this owned host's clock.
    /// Failed or cancelled responses retain their no-start/drop behavior.
    pub(super) fn finish_now(
        self,
        status: CompletionStatus,
        driver: AnalyticsDriver,
    ) -> AnalyticsStart {
        if !matches!(status, CompletionStatus::Success) {
            return AnalyticsStart::ResponseNotCompleted;
        }
        let completed_at = self.admission.host.clock.now_monotonic();
        self.finish(status, completed_at, driver)
    }

    /// Success must mean the host's actual egress-completion signal, not response
    /// construction. No provider/future is constructed for other terminal events.
    pub(super) fn finish(
        self,
        status: CompletionStatus,
        completed_at: MonotonicInstant,
        driver: AnalyticsDriver,
    ) -> AnalyticsStart {
        if !matches!(status, CompletionStatus::Success) {
            return AnalyticsStart::ResponseNotCompleted;
        }
        let deadline = match analytics_deadline(
            completed_at,
            self.admission.host.productive_until,
            self.admission.total_lifetime,
        ) {
            Ok(deadline) => deadline,
            Err(error) => return AnalyticsStart::Timing(error),
        };
        let now = self.admission.host.clock.now_monotonic();
        if now < completed_at {
            return AnalyticsStart::Timing(ModuleTimingError::ClockRegressed);
        }
        if now >= deadline {
            return AnalyticsStart::Timing(ModuleTimingError::Expired);
        }
        let Self { payload, admission } = self;
        let AnalyticsAdmission {
            host,
            total_lifetime: _,
            funding,
        } = admission;
        let operation = AnalyticsOperation {
            payload,
            transport: Arc::clone(&host.transport),
            clock: Arc::clone(&host.clock),
            deadline,
            funding,
        };
        let start: PostEgressStart = Box::new(move || -> LocalBoxFuture<'static, ()> {
            if operation.clock.now_monotonic() >= operation.deadline {
                return Box::pin(async move {
                    drop(operation);
                });
            }
            driver(operation)
        });
        match host.executor.try_start(start) {
            Ok(()) => AnalyticsStart::Started,
            Err(error) => AnalyticsStart::Executor(error),
        }
    }
}

/// Owns the complete minimal handoff; funding is dropped after retained data.
pub(super) struct AnalyticsOperation {
    payload: AnalyticsPayload,
    transport: Arc<dyn ModuleTransport>,
    clock: Arc<dyn Clock>,
    deadline: MonotonicInstant,
    funding: AnalyticsFunding,
}

pub(super) struct AnalyticsView<'operation> {
    pub summary: &'operation AnalyticsSummary,
    pub settings: Option<&'operation SettingsMap>,
    pub recipients: &'operation [AnalyticsRecipient],
    pub limits: &'operation ResolvedIsolateLimits,
    pub maximum_sync_duration: Duration,
    pub transport: &'operation dyn ModuleTransport,
    pub clock: &'operation dyn Clock,
    pub deadline: MonotonicInstant,
    pub peak_bytes: u64,
}

impl AnalyticsOperation {
    /// Lend only while the owned operation still retains both capacity receipts.
    pub(super) fn as_view(&self) -> AnalyticsView<'_> {
        AnalyticsView {
            summary: &self.payload.summary,
            settings: self.payload.settings.as_ref(),
            recipients: &self.payload.recipients,
            limits: &self.payload.limits,
            maximum_sync_duration: self.payload.maximum_sync_duration,
            transport: self.transport.as_ref(),
            clock: self.clock.as_ref(),
            deadline: self.deadline,
            peak_bytes: self.funding.work.peak_bytes(),
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
struct AnalyticsDelivery {
    callbacks: u32,
    acknowledgements: u32,
}

async fn deliver(operation: &AnalyticsOperation) -> AnalyticsDelivery {
    let _view = operation.as_view();
    // Tests-first: no endpoint, factory, provider callback or transport work.
    ready(AnalyticsDelivery {
        callbacks: 0,
        acknowledgements: 0,
    })
    .await
}

/// Core driver entry; its tests-first body releases without provider or I/O work.
pub(super) fn run(operation: AnalyticsOperation) -> LocalBoxFuture<'static, ()> {
    Box::pin(async move {
        let _ = deliver(&operation).await;
    })
}

#[cfg(test)]
mod tests {
    use super::{
        AnalyticsAdmissionError, AnalyticsDelivery, AnalyticsDriver, AnalyticsFunding,
        AnalyticsHost, AnalyticsOperation, AnalyticsPayload, AnalyticsRecipient, AnalyticsStart,
        AnalyticsStartError, PostEgressExecutor, PostEgressStart, deliver, run,
    };
    use crate::auction::audit::CompletionStatus;
    use crate::conformance::{TestProxyClient, TestProxyClientBuilder};
    use crate::host_primitives::{EdgeZeroFanout, RaceTimersStrategy};
    use crate::test_support::boot_parity_fixture;
    use auctioneer_config_data::modules::{
        Access, DataAccess, GeneralFactRequirement, RecipientRequirements,
    };
    use auctioneer_config_data::types::{AccountConfig, HostConfig};
    use auctioneer_exchange::module_timing::ModuleTimingError;
    use auctioneer_exchange::module_transport::ModuleTransport;
    use auctioneer_openrtb::types::bid_request::BidRequest;
    use auctioneer_privacy::gcl::Gcl;
    use auctioneer_privacy::gvl::GvlStore;
    use auctioneer_privacy::module_decision::DerivedReadSet;
    use auctioneer_privacy::{Component, HostRestrictions, PrivacyContext, ResolveOptions};
    use auctioneer_provider::analytics::{
        AnalyticsFactory, AnalyticsOutcome, AnalyticsProvider, AnalyticsRegistration,
        AnalyticsSummary,
    };
    use auctioneer_provider::module_settings::analytics::SettingsMap;
    use auctioneer_provider::test_support::fake_analytics::{
        AnalyticsRequest, AnalyticsResponse, FakeAnalyticsProgram, FakeAnalyticsSettingsView,
        create_analytics_with_program,
    };
    use auctioneer_provider::{ConfiguredEndpoint, ModuleEndpointResolver, ModuleError};
    use auctioneer_runtime::aux_work::{AuxWorkBudget, AuxWorkError};
    use auctioneer_runtime::{AuxGate, Clock as _, FakeClock, NoopDecodeCooperator, StreamGate};
    use edgezero_core::outbound::HttpClient;
    use futures::executor::block_on;
    use futures::future::LocalBoxFuture;
    use futures::task::noop_waker;
    use serde_json::json;
    use std::cell::Cell;
    use std::future::pending;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::ptr;
    use std::rc::Rc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::task::Context;
    use std::thread::spawn;
    use std::time::Duration;

    const ENDPOINT: &str = "https://recipient.example.test/report";
    const LIFETIME: Duration = Duration::from_millis(17);
    // Accounting controls only, not a fixture-storage witness or target claim.
    const PEAK: u64 = 31;

    fn forbidden_factory(_settings: Option<&SettingsMap>) -> Box<dyn AnalyticsProvider + '_> {
        create_analytics_with_program(
            FakeAnalyticsSettingsView {
                endpoint: Some(ENDPOINT),
                forbid_construction: true,
            },
            FakeAnalyticsProgram::ForbidConstruction,
        )
    }

    fn endpoint(_settings: Option<&SettingsMap>) -> Result<ConfiguredEndpoint<'_>, ModuleError> {
        ConfiguredEndpoint::new(ENDPOINT).map_err(|_error| ModuleError::InvalidInput)
    }

    static OWNER: AnalyticsRegistration = AnalyticsRegistration {
        key: "fake_analytics_recipient",
        resource_contract: "fake_analytics_contract",
        data_access: DataAccess {
            ufpd: Access::Optional,
            precise_geo: Access::Optional,
            transaction_ids: Access::Omit,
        },
        recipient: RecipientRequirements {
            vendor_id: 8,
            purposes: &[1],
            legitimate_interests: &[],
            special_features: &[1],
        },
        endpoint,
        factory: forbidden_factory,
    };

    const SECOND: &str = "https://recipient.example.test/second";
    const THIRD: &str = "https://recipient.example.test/third";

    const fn registration(
        key: &'static str,
        resolve: ModuleEndpointResolver<SettingsMap>,
        factory: AnalyticsFactory<SettingsMap>,
    ) -> AnalyticsRegistration {
        AnalyticsRegistration {
            key,
            resource_contract: "fake_analytics_contract",
            data_access: DataAccess {
                ufpd: Access::Optional,
                precise_geo: Access::Optional,
                transaction_ids: Access::Omit,
            },
            recipient: OWNER.recipient,
            endpoint: resolve,
            factory,
        }
    }

    fn factory_at<'cfg>(
        settings: Option<&'cfg SettingsMap>,
        destination: &'static str,
        request: AnalyticsRequest,
    ) -> Box<dyn AnalyticsProvider + 'cfg> {
        create_analytics_with_program(
            FakeAnalyticsSettingsView {
                endpoint: Some(destination),
                forbid_construction: settings.is_none(),
            },
            FakeAnalyticsProgram::Run {
                request,
                response: AnalyticsResponse::Decode { remaining: None },
            },
        )
    }

    fn send_factory(settings: Option<&SettingsMap>) -> Box<dyn AnalyticsProvider + '_> {
        factory_at(settings, ENDPOINT, AnalyticsRequest::Send)
    }

    fn second_factory(settings: Option<&SettingsMap>) -> Box<dyn AnalyticsProvider + '_> {
        factory_at(settings, SECOND, AnalyticsRequest::Send)
    }

    fn third_factory(settings: Option<&SettingsMap>) -> Box<dyn AnalyticsProvider + '_> {
        factory_at(settings, THIRD, AnalyticsRequest::Send)
    }

    fn failing_factory(settings: Option<&SettingsMap>) -> Box<dyn AnalyticsProvider + '_> {
        factory_at(
            settings,
            ENDPOINT,
            AnalyticsRequest::SendThenFail(ModuleError::ConstructionFailed),
        )
    }

    fn second_endpoint(
        _settings: Option<&SettingsMap>,
    ) -> Result<ConfiguredEndpoint<'_>, ModuleError> {
        ConfiguredEndpoint::new(SECOND).map_err(|_error| ModuleError::InvalidInput)
    }

    fn third_endpoint(
        _settings: Option<&SettingsMap>,
    ) -> Result<ConfiguredEndpoint<'_>, ModuleError> {
        ConfiguredEndpoint::new(THIRD).map_err(|_error| ModuleError::InvalidInput)
    }

    fn invalid_endpoint(
        _settings: Option<&SettingsMap>,
    ) -> Result<ConfiguredEndpoint<'_>, ModuleError> {
        ConfiguredEndpoint::new("not-a-url").map_err(|_error| ModuleError::InvalidInput)
    }

    static FIRST_OWNER: AnalyticsRegistration =
        registration("fake_analytics_recipient", endpoint, send_factory);
    static SECOND_OWNER: AnalyticsRegistration =
        registration("fake_analytics_second", second_endpoint, second_factory);
    static THIRD_OWNER: AnalyticsRegistration =
        registration("fake_analytics_third", third_endpoint, third_factory);
    static INVALID_OWNER: AnalyticsRegistration = registration(
        "fake_analytics_invalid",
        invalid_endpoint,
        forbidden_factory,
    );
    static WRONG_OWNER: AnalyticsRegistration =
        registration("fake_analytics_wrong", second_endpoint, send_factory);
    static FAILURE_OWNER: AnalyticsRegistration =
        registration("fake_analytics_recipient", endpoint, failing_factory);
    static OVER_BUDGET_OWNER: AnalyticsRegistration =
        registration("fake_analytics_third", third_endpoint, forbidden_factory);

    /// Records one admitted execution lane, never a production scheduler/queue.
    struct RecordingExecutor {
        calls: AtomicUsize,
        refuse: bool,
        start: Mutex<Option<PostEgressStart>>,
    }

    impl RecordingExecutor {
        fn new(refuse: bool) -> Self {
            Self {
                calls: AtomicUsize::new(0),
                refuse,
                start: Mutex::new(None),
            }
        }

        fn take_start(&self) -> PostEgressStart {
            self.start
                .lock()
                .unwrap()
                .take()
                .expect("one accepted execution lane")
        }
    }

    impl PostEgressExecutor for RecordingExecutor {
        fn try_start(&self, start: PostEgressStart) -> Result<(), AnalyticsStartError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            if self.refuse {
                return Err(AnalyticsStartError::Unavailable);
            }
            let mut slot = self.start.lock().unwrap();
            if slot.is_some() {
                return Err(AnalyticsStartError::CapacityUnavailable);
            }
            *slot = Some(start);
            Ok(())
        }
    }

    struct Fixture {
        clock: Arc<FakeClock>,
        gate: Arc<AuxGate>,
        work: Arc<AuxWorkBudget>,
        executor: Arc<RecordingExecutor>,
        host: Arc<AnalyticsHost>,
        client: TestProxyClient,
    }

    impl Fixture {
        fn new(refuse: bool) -> Self {
            Self::with_responses(refuse, |builder| builder)
        }

        fn with_responses<F>(refuse: bool, configure: F) -> Self
        where
            F: FnOnce(TestProxyClientBuilder) -> TestProxyClientBuilder,
        {
            let clock = Arc::new(FakeClock::new(time::OffsetDateTime::UNIX_EPOCH));
            let client = configure(TestProxyClient::builder(&clock)).build();
            let limits =
                boot_parity_fixture::profile_for_adapter("unequal_explicit_caps", "axum").limits;
            let transport_clock = Arc::clone(&clock);
            let transport_timer = Arc::clone(&clock);
            let transport: Arc<dyn ModuleTransport> =
                Arc::new(EdgeZeroFanout::with_wave_scheduler(
                    HttpClient::with_client(client.clone()),
                    transport_clock,
                    transport_timer,
                    Arc::new(NoopDecodeCooperator),
                    Arc::new(RaceTimersStrategy),
                    limits,
                    StreamGate::new(limits.max_active_body_streams),
                ));
            let gate = AuxGate::new(1);
            let work = Arc::new(AuxWorkBudget::new(PEAK));
            let executor = Arc::new(RecordingExecutor::new(refuse));
            let productive_until = clock
                .now_monotonic()
                .checked_add(Duration::from_millis(53))
                .unwrap();
            let host_clock = Arc::clone(&clock);
            let host_executor = Arc::clone(&executor);
            let host = Arc::new(AnalyticsHost::new(
                transport,
                host_clock,
                Arc::clone(&gate),
                Arc::clone(&work),
                productive_until,
                host_executor,
            ));
            Self {
                clock,
                gate,
                work,
                executor,
                host,
                client,
            }
        }

        fn assert_released(&self) {
            assert_eq!(self.gate.in_use(), 0);
            assert_eq!(self.work.in_use(), 0);
            assert_eq!(self.client.dispatch_count(), 0);
        }
    }

    fn payload() -> AnalyticsPayload {
        payload_for(&[&OWNER])
    }

    fn payload_for(registrations: &[&'static AnalyticsRegistration]) -> AnalyticsPayload {
        let request: BidRequest = serde_json::from_value(json!({
            "id": "fake_analytics_boundary", "regs": {"gdpr": 0_i64}
        }))
        .unwrap();
        let resolved = PrivacyContext::resolve(
            &request,
            &AccountConfig::default(),
            &HostConfig::default(),
            GvlStore::baked(),
            Gcl::baked(),
            time::OffsetDateTime::UNIX_EPOCH,
            ResolveOptions::default(),
        )
        .unwrap();
        let requirements: &[GeneralFactRequirement] = &[];
        let recipients = registrations
            .iter()
            .map(|registration| {
                let grants = resolved
                    .context
                    .recipient_decision(
                        Component::Analytics(registration.key),
                        &registration.recipient,
                        Some(HostRestrictions {
                            allow_fetch: true,
                            allow_ids: true,
                            allow_user_fpd: true,
                            allow_precise_geo: true,
                            allow_tid: true,
                        }),
                    )
                    .unwrap();
                AnalyticsRecipient::admit(
                    registration,
                    grants,
                    DerivedReadSet::from_requirements(requirements),
                )
                .expect("the originating recipient decision permits this minimal summary")
            })
            .collect();
        AnalyticsPayload::new(
            AnalyticsSummary::new(
                AnalyticsOutcome::NoBid,
                1,
                0,
                0,
                0,
                Duration::from_millis(7),
            )
            .unwrap(),
            Some(serde_json::from_value(json!({})).unwrap()),
            recipients,
            boot_parity_fixture::profile_for_adapter("unequal_explicit_caps", "axum").limits,
            LIFETIME,
        )
    }

    fn suspended_driver(operation: AnalyticsOperation) -> LocalBoxFuture<'static, ()> {
        let local = Rc::new(Cell::new(false));
        Box::pin(async move {
            local.set(true);
            let view = operation.as_view();
            assert_eq!(view.summary.outcome(), AnalyticsOutcome::NoBid);
            assert_eq!(view.summary.admitted(), 1);
            assert!(view.settings.is_some());
            assert_eq!(view.recipients.len(), 1);
            assert_eq!(
                view.recipients[0].registration().key,
                "fake_analytics_recipient"
            );
            assert!(view.recipients[0].grants().allow_work());
            assert_eq!(view.limits.max_outbound_requests, 2);
            assert_eq!(view.maximum_sync_duration, LIFETIME);
            assert!(view.deadline > view.clock.now_monotonic());
            assert_eq!(view.peak_bytes, PEAK);
            assert!(ptr::eq(view.transport, operation.transport.as_ref()));
            pending::<()>().await;
            assert!(local.get());
            drop(operation);
        })
    }

    fn acknowledgement(id: &str) -> Vec<u8> {
        serde_json::to_vec(&json!({"id": id})).unwrap()
    }

    fn healthy_fixture() -> Fixture {
        Fixture::with_responses(false, |builder| {
            builder
                .respond(ENDPOINT, 200, acknowledgement("delivered"))
                .respond(SECOND, 200, acknowledgement("delivered"))
                .respond(THIRD, 200, acknowledgement("delivered"))
        })
    }

    fn driver_operation(
        fixture: &Fixture,
        recipients: &[&'static AnalyticsRegistration],
    ) -> AnalyticsOperation {
        // Private fixture construction bypasses only the RED admission stub.
        // It still acquires both existing owners before constructing the payload.
        let permit = fixture.gate.try_acquire().unwrap();
        let work = fixture.work.reserve_owned(PEAK).unwrap();
        AnalyticsOperation {
            payload: payload_for(recipients),
            transport: Arc::clone(&fixture.host.transport),
            clock: Arc::clone(&fixture.host.clock),
            deadline: fixture.clock.now_monotonic().checked_add(LIFETIME).unwrap(),
            funding: AnalyticsFunding {
                _permit: permit,
                work,
            },
        }
    }

    fn expected_summary_body() -> Vec<u8> {
        serde_json::to_vec(&json!({
            "outcome": "no_bid", "admitted": 1_u32, "attempted": 0_u32,
            "successful": 0_u32, "failed": 0_u32,
            "elapsed": {"secs": 0_u64, "nanos": 7_000_000_u32}
        }))
        .unwrap()
    }

    fn assert_funding_released(fixture: &Fixture) {
        assert_eq!(fixture.gate.in_use(), 0);
        assert_eq!(fixture.work.in_use(), 0);
    }

    fn assert_summary_bodies(fixture: &Fixture, count: usize) {
        let bodies = fixture.client.dispatched_bodies();
        assert_eq!(bodies.len(), count);
        let expected = expected_summary_body();
        let expected_value: serde_json::Value = serde_json::from_slice(&expected).unwrap();
        for body in bodies {
            assert_eq!(body.len(), expected.len());
            let actual: serde_json::Value = serde_json::from_slice(&body).unwrap();
            assert_eq!(actual, expected_value);
        }
    }

    #[test]
    fn analytics_driver_invokes_real_requests_and_reads_the_sealed_acknowledgement() {
        for (id, deny_nodes, expected_acknowledgements) in [
            ("delivered", false, 1),
            ("rejected", false, 0),
            ("delivered", true, 0),
        ] {
            let fixture = Fixture::with_responses(false, |builder| {
                builder.respond(ENDPOINT, 200, acknowledgement(id))
            });
            let mut operation = driver_operation(&fixture, &[&FIRST_OWNER]);
            if deny_nodes {
                operation.payload.limits.max_parsed_nodes = 0;
            }
            assert_eq!(
                block_on(deliver(&operation)),
                AnalyticsDelivery {
                    callbacks: 1,
                    acknowledgements: expected_acknowledgements,
                }
            );
            assert_eq!(fixture.client.dispatched(), [ENDPOINT]);
            assert_summary_bodies(&fixture, 1);
            assert_eq!(fixture.work.in_use(), PEAK);
            drop(operation);
            assert_funding_released(&fixture);
        }
    }

    #[test]
    fn analytics_run_composes_delivery_and_releases_its_owned_operation() {
        let fixture = healthy_fixture();
        let operation = driver_operation(&fixture, &[&FIRST_OWNER]);
        block_on(run(operation));
        assert_eq!(fixture.client.dispatched(), [ENDPOINT]);
        assert_summary_bodies(&fixture, 1);
        assert_funding_released(&fixture);
    }

    #[test]
    fn analytics_failed_construction_refunds_slots_and_preserves_authorized_siblings() {
        for (failed, callbacks) in [(&INVALID_OWNER, 2), (&WRONG_OWNER, 3), (&FAILURE_OWNER, 3)] {
            let fixture = healthy_fixture();
            let operation = driver_operation(&fixture, &[failed, &SECOND_OWNER, &THIRD_OWNER]);
            assert_eq!(
                block_on(deliver(&operation)),
                AnalyticsDelivery {
                    callbacks,
                    acknowledgements: 2,
                }
            );
            assert_eq!(fixture.client.dispatched(), [SECOND, THIRD]);
            assert_summary_bodies(&fixture, 2);
            drop(operation);
            assert_funding_released(&fixture);
        }
    }

    #[test]
    fn analytics_recipients_share_one_existing_call_budget_before_factory_construction() {
        let fixture = healthy_fixture();
        let operation =
            driver_operation(&fixture, &[&FIRST_OWNER, &SECOND_OWNER, &OVER_BUDGET_OWNER]);
        assert_eq!(
            block_on(deliver(&operation)),
            AnalyticsDelivery {
                callbacks: 2,
                acknowledgements: 2,
            }
        );
        assert_eq!(fixture.client.dispatched(), [ENDPOINT, SECOND]);
        drop(operation);
        assert_funding_released(&fixture);
    }

    #[test]
    fn analytics_expired_operation_skips_the_same_factory_that_live_work_reaches() {
        let fixture = healthy_fixture();
        let operation = driver_operation(&fixture, &[&OWNER]);
        fixture.clock.advance(LIFETIME);
        assert_eq!(
            block_on(deliver(&operation)),
            AnalyticsDelivery {
                callbacks: 0,
                acknowledgements: 0,
            }
        );
        assert_eq!(fixture.client.dispatch_count(), 0);
        drop(operation);
        assert_funding_released(&fixture);
        let live = healthy_fixture();
        let live_operation = driver_operation(&live, &[&OWNER]);
        let panic = catch_unwind(AssertUnwindSafe(|| block_on(deliver(&live_operation))))
            .expect_err("live authorized work reaches the canonical forbidden factory");
        let message = panic
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| panic.downcast_ref::<String>().map(String::as_str));
        assert_eq!(message, Some("fake_analytics_forbidden_construction"));
        assert_eq!(live.client.dispatch_count(), 0);
        drop(live_operation);
        assert_funding_released(&live);
    }

    #[test]
    fn analytics_raw_and_encoded_caps_have_independent_equal_and_one_under_controls() {
        let bytes = u64::try_from(expected_summary_body().len()).unwrap();
        for encoded in [false, true] {
            for allowed in [true, false] {
                let fixture = healthy_fixture();
                let mut operation = driver_operation(&fixture, &[&FIRST_OWNER]);
                let capacity = if allowed {
                    bytes
                } else {
                    bytes.checked_sub(1).unwrap()
                };
                if encoded {
                    operation.payload.limits.max_outbound_request_bytes = capacity;
                } else {
                    operation.payload.limits.max_outbound_raw_bytes = capacity;
                }
                assert_eq!(
                    block_on(deliver(&operation)),
                    AnalyticsDelivery {
                        callbacks: 1,
                        acknowledgements: u32::from(allowed),
                    }
                );
                assert_eq!(fixture.client.dispatch_count(), usize::from(allowed));
                drop(operation);
                assert_funding_released(&fixture);
            }
        }
    }

    #[test]
    fn analytics_transport_and_status_failures_do_not_cancel_a_healthy_sibling() {
        for (status, id) in [
            (Some(500), "delivered"),
            (Some(200), "rejected"),
            (None, "delivered"),
        ] {
            let fixture = Fixture::with_responses(false, |builder| {
                let first = match status {
                    Some(value) => builder.respond(ENDPOINT, value, acknowledgement(id)),
                    None => builder.transport_error(ENDPOINT),
                };
                first.respond(SECOND, 200, acknowledgement("delivered"))
            });
            let operation = driver_operation(&fixture, &[&FIRST_OWNER, &SECOND_OWNER]);
            assert_eq!(
                block_on(deliver(&operation)),
                AnalyticsDelivery {
                    callbacks: 2,
                    acknowledgements: 1,
                }
            );
            assert_eq!(fixture.client.dispatched(), [ENDPOINT, SECOND]);
            drop(operation);
            assert_funding_released(&fixture);
        }
    }

    #[test]
    fn analytics_sync_bound_is_explicit_and_zero_refuses_before_the_same_live_stage() {
        let fixture = healthy_fixture();
        let mut operation = driver_operation(&fixture, &[&OWNER]);
        operation.payload.maximum_sync_duration = Duration::ZERO;
        assert_eq!(operation.as_view().maximum_sync_duration, Duration::ZERO);
        assert_eq!(
            block_on(deliver(&operation)),
            AnalyticsDelivery {
                callbacks: 0,
                acknowledgements: 0,
            }
        );
        assert_eq!(fixture.client.dispatch_count(), 0);
        drop(operation);
        assert_funding_released(&fixture);
        let live = healthy_fixture();
        let live_operation = driver_operation(&live, &[&FIRST_OWNER]);
        assert_eq!(live_operation.as_view().maximum_sync_duration, LIFETIME);
        assert_eq!(
            block_on(deliver(&live_operation)),
            AnalyticsDelivery {
                callbacks: 1,
                acknowledgements: 1,
            }
        );
        assert_eq!(live.client.dispatched(), [ENDPOINT]);
        drop(live_operation);
        assert_funding_released(&live);
    }

    #[test]
    fn analytics_host_matches_cloned_arcs_of_the_same_request_owners() {
        let fixture = Fixture::new(false);
        let transport = Arc::clone(&fixture.host.transport);
        let clock = Arc::clone(&fixture.host.clock);
        assert!(
            fixture
                .host
                .matches_request_owner(transport.as_ref(), clock.as_ref())
        );
        fixture.assert_released();
    }

    #[test]
    fn analytics_host_refuses_independently_different_transport_and_clock_owners() {
        let fixture = Fixture::new(false);
        let other = Fixture::new(false);
        fixture.clock.advance_to(other.clock.now_monotonic());
        other.clock.advance_to(fixture.clock.now_monotonic());
        assert_eq!(fixture.clock.now_monotonic(), other.clock.now_monotonic());
        assert!(
            !fixture
                .host
                .matches_request_owner(other.host.transport.as_ref(), fixture.host.clock.as_ref())
        );
        assert!(
            !fixture
                .host
                .matches_request_owner(fixture.host.transport.as_ref(), other.host.clock.as_ref())
        );
        assert!(
            !fixture
                .host
                .matches_request_owner(other.host.transport.as_ref(), other.host.clock.as_ref())
        );
        fixture.assert_released();
        other.assert_released();
    }

    #[test]
    fn analytics_admission_reserves_both_existing_owners_before_payload_construction() {
        let _: AnalyticsDriver = run;
        let fixture = Fixture::new(false);
        let admission = fixture.host.try_admit(PEAK, LIFETIME).unwrap();
        assert_eq!(fixture.gate.in_use(), 1);
        assert_eq!(fixture.work.in_use(), PEAK);
        assert_eq!(fixture.executor.calls.load(Ordering::SeqCst), 0);
        let owned = admission.bind_owned(payload());
        assert_eq!(fixture.work.in_use(), PEAK);
        assert_eq!(fixture.client.dispatch_count(), 0);
        drop(owned);
        fixture.assert_released();
    }

    #[test]
    fn analytics_admission_refuses_expiry_invalid_timing_and_independent_capacity() {
        let fixture = Fixture::new(false);
        assert_eq!(
            fixture.host.try_admit(PEAK, Duration::ZERO).err(),
            Some(AnalyticsAdmissionError::Timing(
                ModuleTimingError::InvalidSettings
            ))
        );
        let held = fixture.gate.try_acquire().unwrap();
        assert_eq!(
            fixture.host.try_admit(PEAK, LIFETIME).err(),
            Some(AnalyticsAdmissionError::CapacityUnavailable)
        );
        assert_eq!(fixture.work.in_use(), 0);
        drop(held);
        let work = fixture.work.reserve_owned(PEAK).unwrap();
        assert_eq!(
            fixture.host.try_admit(PEAK, LIFETIME).err(),
            Some(AnalyticsAdmissionError::Work(AuxWorkError::Exhausted))
        );
        assert_eq!(fixture.gate.in_use(), 0);
        drop(work);
        fixture.clock.advance(Duration::from_millis(53));
        assert_eq!(
            fixture.host.try_admit(PEAK, Duration::ZERO).err(),
            Some(AnalyticsAdmissionError::Timing(ModuleTimingError::Expired))
        );
        fixture.assert_released();
    }

    #[test]
    fn unsuccessful_response_completion_never_enters_the_executor_or_driver() {
        let fixture = Fixture::new(false);
        for status in [CompletionStatus::Error, CompletionStatus::Cancelled] {
            let owned = fixture
                .host
                .try_admit(PEAK, LIFETIME)
                .unwrap()
                .bind_owned(payload());
            assert_eq!(
                owned.finish(status, fixture.clock.now_monotonic(), suspended_driver),
                AnalyticsStart::ResponseNotCompleted
            );
            assert_eq!(fixture.executor.calls.load(Ordering::SeqCst), 0);
            fixture.assert_released();
        }
    }

    #[test]
    fn completed_response_hands_off_owned_data_and_constructs_local_future_on_host_lane() {
        let fixture = Fixture::new(false);
        let owned = fixture
            .host
            .try_admit(PEAK, LIFETIME)
            .unwrap()
            .bind_owned(payload());
        let host = Arc::downgrade(&fixture.host);
        assert_eq!(
            owned.finish_now(CompletionStatus::Success, suspended_driver),
            AnalyticsStart::Started
        );
        assert_eq!(fixture.executor.calls.load(Ordering::SeqCst), 1);
        assert_eq!(fixture.work.in_use(), PEAK);
        assert_eq!(fixture.client.dispatch_count(), 0);
        let start = fixture.executor.take_start();
        let Fixture {
            clock,
            gate,
            work,
            executor,
            host: owner,
            client,
        } = fixture;
        drop(owner);
        assert!(host.upgrade().is_none());
        let lane = spawn(move || {
            let mut future = start();
            let waker = noop_waker();
            let mut context = Context::from_waker(&waker);
            assert!(future.as_mut().poll(&mut context).is_pending());
            drop(future);
        });
        lane.join()
            .expect("the local future is constructed and cancelled on its host lane");
        assert_eq!(gate.in_use(), 0);
        assert_eq!(work.in_use(), 0);
        assert_eq!(executor.calls.load(Ordering::SeqCst), 1);
        assert_eq!(client.dispatch_count(), 0);
        drop(clock);
    }

    #[test]
    fn refused_executor_drops_the_handoff_and_releases_its_funding() {
        let fixture = Fixture::new(true);
        let owned = fixture
            .host
            .try_admit(PEAK, LIFETIME)
            .unwrap()
            .bind_owned(payload());
        assert_eq!(
            owned.finish(
                CompletionStatus::Success,
                fixture.clock.now_monotonic(),
                suspended_driver
            ),
            AnalyticsStart::Executor(AnalyticsStartError::Unavailable)
        );
        assert_eq!(fixture.executor.calls.load(Ordering::SeqCst), 1);
        fixture.assert_released();
    }

    #[test]
    fn expired_handoff_never_enters_executor_after_a_valid_admission() {
        let fixture = Fixture::new(false);
        let owned = fixture
            .host
            .try_admit(PEAK, LIFETIME)
            .unwrap()
            .bind_owned(payload());
        let completed_at = fixture.clock.now_monotonic();
        fixture.clock.advance(LIFETIME);
        assert_eq!(
            owned.finish(CompletionStatus::Success, completed_at, suspended_driver),
            AnalyticsStart::Timing(ModuleTimingError::Expired)
        );
        assert_eq!(fixture.executor.calls.load(Ordering::SeqCst), 0);
        fixture.assert_released();
    }

    #[test]
    fn late_execution_lane_releases_owned_work_without_constructing_the_driver() {
        let fixture = Fixture::new(false);
        let owned = fixture
            .host
            .try_admit(PEAK, LIFETIME)
            .unwrap()
            .bind_owned(payload());
        assert_eq!(
            owned.finish(
                CompletionStatus::Success,
                fixture.clock.now_monotonic(),
                suspended_driver
            ),
            AnalyticsStart::Started
        );
        assert_eq!(fixture.work.in_use(), PEAK);
        fixture.clock.advance(LIFETIME);
        let mut future = fixture.executor.take_start()();
        let waker = noop_waker();
        let mut context = Context::from_waker(&waker);
        assert!(future.as_mut().poll(&mut context).is_ready());
        drop(future);
        assert_eq!(fixture.executor.calls.load(Ordering::SeqCst), 1);
        fixture.assert_released();
    }
}
