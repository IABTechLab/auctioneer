//! One funded contextual stage; admission and storage qualification belong to its caller.

use crate::context::RequestConstructionLimits;
use crate::fanout::AuctionDeadline;
use crate::module_timing::{ModuleTimingError, request_stage_cutoff};
use crate::module_transport::ModuleTransport;
use auctioneer_config_data::modules::ModuleRequestTiming;
use auctioneer_openrtb::types::bid_request::BidRequest;
use auctioneer_privacy::{HostRestrictionSource, PrivacyContext};
use auctioneer_provider::CallBudget;
use auctioneer_provider::enrichment::EnrichmentRegistration;
use auctioneer_provider::module_settings::enrichment::SettingsMap;
use auctioneer_runtime::Clock;
use std::future;
use std::time::Duration;

/// Borrow the actual retained selection and the existing shared host owners.
/// The caller has already joined its complete Context, profile and receipts.
pub(crate) struct EnrichmentExecutionInput<'a> {
    pub(crate) owners: &'a [&'static EnrichmentRegistration],
    pub(crate) settings: Option<&'a SettingsMap>,
    pub(crate) privacy: &'a PrivacyContext,
    pub(crate) restrictions: &'a dyn HostRestrictionSource,
    pub(crate) transport: &'a dyn ModuleTransport,
    pub(crate) clock: &'a dyn Clock,
    pub(crate) deadline: AuctionDeadline,
    pub(crate) timing: ModuleRequestTiming,
    pub(crate) limits: RequestConstructionLimits,
    pub(crate) call_budget: &'a CallBudget,
    pub(crate) maximum_sync_duration: Duration,
    pub(crate) max_transport_bytes: u64,
    pub(crate) max_decoded_bytes: u64,
    pub(crate) max_outbound_raw_bytes: usize,
    pub(crate) max_impressions: u16,
    pub(crate) max_outbound_request_bytes: u64,
    pub(crate) max_parsed_nodes: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum EnrichmentWarningKind {
    HostExecutionDenied,
    RecipientUnavailable,
    RequiredAccessDenied,
    InvalidEndpoint,
    InvalidFacts,
    CallbackFailed,
    ConstructionFailed,
    TransportFailed,
    InvalidPatch,
    WorkLimitExceeded,
    StageWindowUnavailable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct EnrichmentWarning {
    pub(crate) owner: &'static str,
    pub(crate) kind: EnrichmentWarningKind,
}

#[derive(Debug, Default, Eq, PartialEq)]
pub(crate) struct EnrichmentOutcome {
    /// True only after entering make_requests, including a failed callback.
    pub(crate) invoked: bool,
    pub(crate) warnings: Vec<EnrichmentWarning>,
    /// Post-invocation fences preserve the invocation flag and earlier commits.
    pub(crate) failure: Option<EnrichmentExecutionError>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum EnrichmentExecutionError {
    Unavailable,
    InvalidInput,
    CapacityUnavailable,
    Expired,
    WindowUnavailable,
    ClockRegressed,
}

impl From<ModuleTimingError> for EnrichmentExecutionError {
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

/// Run sequential providers under one absolute protected stage cutoff.
/// No input to this component supplies qualification or a new reservation.
/// An Err is pre-invocation only; later fences return an outcome with failure.
pub(crate) async fn execute(
    request: &mut BidRequest,
    input: EnrichmentExecutionInput<'_>,
) -> Result<EnrichmentOutcome, EnrichmentExecutionError> {
    request_stage_cutoff(
        input.deadline.deadline_at,
        input.clock.now_monotonic(),
        Duration::from_millis(input.timing.minimum_bidder_window_ms),
        Duration::from_millis(input.timing.construction_allowance_ms),
    )?;
    let _ = (
        request,
        input.owners,
        input.settings,
        input.privacy,
        input.restrictions,
        input.transport,
        input.limits,
        input.call_budget,
        input.maximum_sync_duration,
        input.max_transport_bytes,
        input.max_decoded_bytes,
        input.max_outbound_raw_bytes,
        input.max_impressions,
        input.max_outbound_request_bytes,
        input.max_parsed_nodes,
    );
    // Tests-first: no endpoint, factory, payload or dispatch before behavioral RED.
    future::ready(Err(EnrichmentExecutionError::Unavailable)).await
}

#[cfg(test)]
mod tests {
    use super::{
        EnrichmentExecutionError, EnrichmentExecutionInput, EnrichmentOutcome, EnrichmentWarning,
        EnrichmentWarningKind, execute,
    };
    use crate::context::RequestConstructionLimits;
    use crate::fanout::{
        AuctionDeadline, BidderCall, BidderCallResult, FanoutError, FanoutInternalError,
        TimeoutCause, TmaxSource,
    };
    use crate::module_transport::ModuleTransport;
    use async_trait::async_trait;
    use auctioneer_config_data::modules::{
        Access, DataAccess, ModuleRequestTiming, RecipientRequirements, Role,
    };
    use auctioneer_openrtb::types::bid_request::BidRequest;
    use auctioneer_privacy::{
        Component, HostRestrictionSource, HostRestrictions, PrivacyContext,
        UnrestrictedHostRestrictions,
    };
    use auctioneer_provider::enrichment::{
        ContextualFacts, ContextualPatch, EnrichmentProvider, EnrichmentRegistration,
    };
    use auctioneer_provider::module_settings::enrichment::SettingsMap;
    use auctioneer_provider::test_support::fake_enrichment::{
        EnrichmentRequest, EnrichmentResponse, FakeEnrichmentProgram, FakeEnrichmentSettingsView,
        create_enrichment_with_program,
    };
    use auctioneer_provider::{
        BidderHttpResponse, CallBudget, ConfiguredEndpoint, FinalizeError, ModuleError,
        ModuleRequestSink, TransportFinalize, finalize_for_transport,
    };
    use auctioneer_runtime::{Clock, MonotonicInstant, serialized_json_bytes};
    use futures::executor::block_on;
    use serde_json::{Value, json, to_value};
    use std::collections::VecDeque;
    use std::future::poll_fn;
    use std::sync::{Arc, Mutex};
    use std::task::Poll;
    use std::time::Duration;
    use time::OffsetDateTime;

    const ENDPOINT: &str = "https://recipient.example.test/patch?role=enrichment";
    const SELECTED_ENDPOINT: &str = "https://selected.example.test/patch";

    struct TestClock {
        origin: MonotonicInstant,
        current: Mutex<MonotonicInstant>,
    }

    impl TestClock {
        fn new() -> Self {
            let origin = MonotonicInstant::now();
            Self {
                origin,
                current: Mutex::new(origin),
            }
        }

        fn advance(&self, duration: Duration) {
            let mut current = self.current.lock().unwrap();
            *current = current.checked_add(duration).unwrap();
        }
    }

    impl Clock for TestClock {
        fn now(&self) -> OffsetDateTime {
            OffsetDateTime::UNIX_EPOCH
        }

        fn now_monotonic(&self) -> MonotonicInstant {
            *self.current.lock().unwrap()
        }
    }

    enum Reply {
        Documents(Vec<Value>),
        CallFailure,
        TransportFailure,
        AtCutoff,
        Regress,
        SuspendedTimeout { expire_auction: bool },
    }

    struct WireCall {
        url: String,
        method: String,
        headers: Vec<(String, String)>,
        body: Value,
        timeout: Duration,
        transport_cap: u64,
        decoded_cap: u64,
    }

    struct Sent {
        role: Role,
        key: &'static str,
        cutoff: MonotonicInstant,
        calls: Vec<WireCall>,
    }

    // A bounded component host, not native execution qualification or a profile.
    struct Host {
        clock: Arc<TestClock>,
        replies: Mutex<VecDeque<Reply>>,
        sent: Mutex<Vec<Sent>>,
        suspended: Mutex<bool>,
    }

    impl Host {
        async fn suspended_timeout(
            &self,
            cutoff: MonotonicInstant,
            expire_auction: bool,
        ) -> Vec<BidderCallResult> {
            let mut yielded = false;
            poll_fn(|context| {
                if !yielded {
                    yielded = true;
                    *self.suspended.lock().unwrap() = true;
                    context.waker().wake_by_ref();
                    return Poll::Pending;
                }
                *self.clock.current.lock().unwrap() = if expire_auction {
                    self.clock
                        .origin
                        .checked_add(Duration::from_secs(1))
                        .unwrap()
                } else {
                    cutoff
                };
                Poll::Ready(vec![BidderCallResult {
                    result: Err(FanoutError::Timeout(TimeoutCause::AuctionDeadline)),
                    elapsed: Duration::ZERO,
                }])
            })
            .await
        }
    }

    fn wire_call(call: BidderCall) -> WireCall {
        let wire = WireCall {
            url: call.request.url().into(),
            method: call.request.method().into(),
            headers: call
                .request
                .headers()
                .map(|(name, value)| (name.into(), value.into()))
                .collect(),
            body: serde_json::from_slice(call.request.body()).unwrap(),
            timeout: call.timeout,
            transport_cap: call.max_transport_bytes,
            decoded_cap: call.max_decoded_bytes,
        };
        assert!(call.request.covered_imp_ids().next().is_none());
        let (_, duplicate) = finalize_for_transport(
            call.request,
            &TransportFinalize {
                gpc: None,
                compression: None,
                max_encoded_bytes: 1024,
            },
        );
        assert_eq!(duplicate.err(), Some(FinalizeError::ReserveOverflow));
        wire
    }

    fn response(document: &Value) -> BidderCallResult {
        BidderCallResult {
            result: Ok(BidderHttpResponse::new(
                200,
                Vec::new(),
                serde_json::to_vec(document).unwrap(),
            )),
            elapsed: Duration::ZERO,
        }
    }

    #[async_trait(?Send)]
    impl ModuleTransport for Host {
        async fn send_all(
            &self,
            role: Role,
            key: &'static str,
            calls: Vec<BidderCall>,
            cutoff: MonotonicInstant,
        ) -> Result<Vec<BidderCallResult>, FanoutInternalError> {
            self.sent.lock().unwrap().push(Sent {
                role,
                key,
                cutoff,
                calls: calls.into_iter().map(wire_call).collect(),
            });
            let reply = self.replies.lock().unwrap().pop_front().unwrap();
            match reply {
                Reply::Documents(documents) => Ok(documents.iter().map(response).collect()),
                Reply::CallFailure => Ok(vec![BidderCallResult {
                    result: Err(FanoutError::BadServerResponse),
                    elapsed: Duration::ZERO,
                }]),
                Reply::TransportFailure => {
                    Err(FanoutInternalError::Internal("private_canary".into()))
                }
                Reply::AtCutoff => {
                    *self.clock.current.lock().unwrap() = cutoff;
                    Ok(vec![response(&json!({"id": "1"}))])
                }
                Reply::Regress => {
                    *self.clock.current.lock().unwrap() = self
                        .clock
                        .origin
                        .checked_sub(Duration::from_nanos(1))
                        .unwrap();
                    Ok(vec![response(&json!({"id": "1"}))])
                }
                Reply::SuspendedTimeout { expire_auction } => {
                    Ok(self.suspended_timeout(cutoff, expire_auction).await)
                }
            }
        }
    }

    struct Fixture {
        clock: Arc<TestClock>,
        host: Host,
        privacy: PrivacyContext,
        budget: CallBudget,
    }

    impl Fixture {
        fn new(replies: Vec<Reply>, calls: u32) -> Self {
            let clock = Arc::new(TestClock::new());
            Self {
                host: Host {
                    clock: Arc::clone(&clock),
                    replies: Mutex::new(replies.into()),
                    sent: Mutex::new(Vec::new()),
                    suspended: Mutex::new(false),
                },
                clock,
                privacy: PrivacyContext::allow_all_no_scrub(),
                budget: CallBudget::new(calls),
            }
        }

        fn input<'a>(
            &'a self,
            owners: &'a [&'static EnrichmentRegistration],
        ) -> EnrichmentExecutionInput<'a> {
            EnrichmentExecutionInput {
                owners,
                settings: None,
                privacy: &self.privacy,
                restrictions: &UnrestrictedHostRestrictions,
                transport: &self.host,
                clock: self.clock.as_ref(),
                deadline: AuctionDeadline {
                    deadline_at: self
                        .clock
                        .origin
                        .checked_add(Duration::from_secs(1))
                        .unwrap(),
                    source: TmaxSource::Request,
                },
                timing: ModuleRequestTiming {
                    minimum_bidder_window_ms: 17,
                    construction_allowance_ms: 29,
                },
                limits: RequestConstructionLimits {
                    max_nodes: 16,
                    max_serialized_bytes: 1024,
                    reusable_scratch_bytes: 0,
                    retained_per_scope_bytes: 0,
                },
                call_budget: &self.budget,
                maximum_sync_duration: Duration::from_millis(17),
                max_transport_bytes: 1024,
                max_decoded_bytes: 1024,
                max_outbound_raw_bytes: 1024,
                max_impressions: 1,
                max_outbound_request_bytes: 1024,
                max_parsed_nodes: 16,
            }
        }
    }

    fn request() -> BidRequest {
        serde_json::from_value(json!({
            "id": "fake_module_auction", "site": {"domain": "publisher.example"}
        }))
        .unwrap()
    }

    fn documents(codes: &[&str]) -> Reply {
        Reply::Documents(codes.iter().map(|code| json!({"id": code})).collect())
    }

    fn endpoint(settings: Option<&SettingsMap>) -> Result<ConfiguredEndpoint<'_>, ModuleError> {
        ConfiguredEndpoint::new(if settings.is_some() {
            SELECTED_ENDPOINT
        } else {
            ENDPOINT
        })
        .map_err(|_error| ModuleError::InvalidInput)
    }

    fn forbidden_endpoint(
        _settings: Option<&SettingsMap>,
    ) -> Result<ConfiguredEndpoint<'_>, ModuleError> {
        endpoint_called_before_admission()
    }

    fn endpoint_called_before_admission() -> ! {
        panic!("enrichment endpoint must not run before admission");
    }

    fn program(
        settings: Option<&SettingsMap>,
        request_program: EnrichmentRequest,
    ) -> Box<dyn EnrichmentProvider + '_> {
        create_enrichment_with_program(
            FakeEnrichmentSettingsView {
                endpoint: Some(if settings.is_some() {
                    SELECTED_ENDPOINT
                } else {
                    ENDPOINT
                }),
                forbid_construction: false,
            },
            FakeEnrichmentProgram::Run {
                request: request_program,
                response: EnrichmentResponse::Decode { remaining: None },
            },
        )
    }

    fn canonical(settings: Option<&SettingsMap>) -> Box<dyn EnrichmentProvider + '_> {
        program(settings, EnrichmentRequest::Send)
    }

    fn send_then_fail(settings: Option<&SettingsMap>) -> Box<dyn EnrichmentProvider + '_> {
        program(
            settings,
            EnrichmentRequest::SendThenFail(ModuleError::InvalidInput),
        )
    }

    fn forbidden(_settings: Option<&SettingsMap>) -> Box<dyn EnrichmentProvider + '_> {
        create_enrichment_with_program(
            FakeEnrichmentSettingsView::default(),
            FakeEnrichmentProgram::ForbidConstruction,
        )
    }

    struct Twice<'a>(Box<dyn EnrichmentProvider + 'a>);

    impl EnrichmentProvider for Twice<'_> {
        fn make_requests(
            &self,
            facts: &ContextualFacts<'_>,
            remaining: Duration,
            sink: &mut ModuleRequestSink<'_, '_>,
        ) -> Result<(), ModuleError> {
            self.0.make_requests(facts, remaining, sink)?;
            self.0.make_requests(facts, remaining, sink)
        }

        fn make_patch(
            &self,
            answer: &BidderHttpResponse,
            remaining: Duration,
        ) -> Result<ContextualPatch, ModuleError> {
            self.0.make_patch(answer, remaining)
        }
    }

    fn twice(settings: Option<&SettingsMap>) -> Box<dyn EnrichmentProvider + '_> {
        Box::new(Twice(canonical(settings)))
    }

    fn mismatched(_settings: Option<&SettingsMap>) -> Box<dyn EnrichmentProvider + '_> {
        create_enrichment_with_program(
            FakeEnrichmentSettingsView {
                endpoint: Some(SELECTED_ENDPOINT),
                forbid_construction: false,
            },
            FakeEnrichmentProgram::Run {
                request: EnrichmentRequest::Send,
                response: EnrichmentResponse::Decode { remaining: None },
            },
        )
    }

    struct IgnoreFailure<'a>(Box<dyn EnrichmentProvider + 'a>);

    impl EnrichmentProvider for IgnoreFailure<'_> {
        fn make_requests(
            &self,
            facts: &ContextualFacts<'_>,
            remaining: Duration,
            sink: &mut ModuleRequestSink<'_, '_>,
        ) -> Result<(), ModuleError> {
            let _ignored = self.0.make_requests(facts, remaining, sink);
            Ok(())
        }

        fn make_patch(
            &self,
            answer: &BidderHttpResponse,
            remaining: Duration,
        ) -> Result<ContextualPatch, ModuleError> {
            self.0.make_patch(answer, remaining)
        }
    }

    fn ignored_failure(settings: Option<&SettingsMap>) -> Box<dyn EnrichmentProvider + '_> {
        Box::new(IgnoreFailure(mismatched(settings)))
    }

    const fn declaration(
        key: &'static str,
        factory: for<'cfg> fn(Option<&'cfg SettingsMap>) -> Box<dyn EnrichmentProvider + 'cfg>,
    ) -> EnrichmentRegistration {
        EnrichmentRegistration {
            key,
            resource_contract: "fake_enrichment_contract",
            data_access: DataAccess {
                ufpd: Access::Omit,
                precise_geo: Access::Omit,
                transaction_ids: Access::Omit,
            },
            recipient: RecipientRequirements {
                vendor_id: 8,
                purposes: &[1],
                legitimate_interests: &[],
                special_features: &[1],
            },
            endpoint,
            factory,
        }
    }

    static NORMAL: EnrichmentRegistration = declaration("fake_enrichment", canonical);
    static SECOND: EnrichmentRegistration = declaration("fake_second", canonical);
    static FAILING: EnrichmentRegistration = declaration("fake_failing", send_then_fail);
    static DOUBLE: EnrichmentRegistration = declaration("fake_double", twice);
    static MISMATCHED: EnrichmentRegistration = declaration("fake_mismatched", mismatched);
    static IGNORED: EnrichmentRegistration = declaration("fake_ignored", ignored_failure);
    static FORBIDDEN: EnrichmentRegistration = declaration("fake_forbidden", forbidden);
    static HOST_GATED: EnrichmentRegistration = EnrichmentRegistration {
        endpoint: forbidden_endpoint,
        ..declaration("fake_forbidden", forbidden)
    };
    static BAD_ENDPOINT: EnrichmentRegistration = EnrichmentRegistration {
        endpoint: |_settings| Err(ModuleError::InvalidInput),
        ..declaration("fake_bad_endpoint", forbidden)
    };
    static INVALID_RECIPIENT: EnrichmentRegistration = EnrichmentRegistration {
        endpoint: forbidden_endpoint,
        recipient: RecipientRequirements {
            vendor_id: 0,
            purposes: &[1],
            legitimate_interests: &[],
            special_features: &[],
        },
        ..declaration("fake_invalid_recipient", forbidden)
    };
    static REQUIRED: EnrichmentRegistration = EnrichmentRegistration {
        endpoint: forbidden_endpoint,
        data_access: DataAccess {
            ufpd: Access::Required,
            precise_geo: Access::Omit,
            transaction_ids: Access::Omit,
        },
        ..declaration("fake_required", forbidden)
    };
    static REQUIRED_ALLOWED: EnrichmentRegistration = EnrichmentRegistration {
        data_access: DataAccess {
            ufpd: Access::Required,
            precise_geo: Access::Omit,
            transaction_ids: Access::Omit,
        },
        ..declaration("fake_required", canonical)
    };

    struct Restrictions<'a> {
        missing: Option<&'static str>,
        ceilings: HostRestrictions,
        lag: Option<&'a TestClock>,
    }

    impl HostRestrictionSource for Restrictions<'_> {
        fn restrictions(&self, _: &str, _: &str) -> HostRestrictions {
            self.ceilings
        }

        fn module_restrictions(&self, component: Component<'_>) -> Option<HostRestrictions> {
            if let Some(clock) = self.lag {
                clock.advance(Duration::from_millis(29));
            }
            match component {
                Component::Rtd(key) if self.missing != Some(key) => Some(self.ceilings),
                Component::Rtd(_)
                | Component::Analytics(_)
                | Component::General(_)
                | Component::Bidder(_) => None,
            }
        }
    }

    fn allowed() -> HostRestrictions {
        UnrestrictedHostRestrictions
            .module_restrictions(Component::Rtd("fake_enrichment"))
            .unwrap()
    }

    fn warning(owner: &'static str, kind: EnrichmentWarningKind) -> EnrichmentWarning {
        EnrichmentWarning { owner, kind }
    }

    fn context(request: &BidRequest) -> Option<i64> {
        to_value(request)
            .unwrap()
            .pointer("/site/content/context")
            .and_then(Value::as_i64)
    }

    #[test]
    fn empty_selection_does_not_invent_an_enrichment_invocation() {
        let fixture = Fixture::new(Vec::new(), 1);
        let no_owners = [];
        let mut input_request = request();
        let before = to_value(&input_request).unwrap();
        assert_eq!(
            block_on(execute(&mut input_request, fixture.input(&no_owners))),
            Ok(EnrichmentOutcome::default())
        );
        assert_eq!(to_value(&input_request).unwrap(), before);
        assert!(fixture.host.sent.lock().unwrap().is_empty());
        assert_eq!(fixture.budget.remaining(), 1);
    }

    #[test]
    fn canonical_factory_uses_selected_settings_context_and_finalized_role_transport() {
        let fixture = Fixture::new(vec![documents(&["1"])], 1);
        let settings = SettingsMap::default();
        let selected_owners = [&NORMAL];
        let mut input = fixture.input(&selected_owners);
        input.settings = Some(&settings);
        let mut input_request = request();
        let outcome = block_on(execute(&mut input_request, input)).unwrap();
        assert!(outcome.invoked);
        assert!(outcome.warnings.is_empty());
        assert_eq!(outcome.failure, None);
        assert_eq!(context(&input_request), Some(1));
        assert_eq!(fixture.budget.remaining(), 0);
        let sent = fixture.host.sent.lock().unwrap();
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0].role, Role::Enrichment);
        assert_eq!(sent[0].key, "fake_enrichment");
        assert_eq!(
            sent[0].cutoff,
            fixture
                .clock
                .origin
                .checked_add(Duration::from_millis(954))
                .unwrap()
        );
        assert_eq!(sent[0].calls.len(), 1);
        let call = &sent[0].calls[0];
        assert_eq!(call.url, SELECTED_ENDPOINT);
        assert_eq!(call.method, "POST");
        assert_eq!(
            call.headers,
            [(
                String::from("Content-Type"),
                String::from("application/json")
            )]
        );
        assert_eq!(
            call.body,
            json!({"site_domain": "publisher.example", "content_context": null})
        );
        assert_eq!(call.timeout, Duration::from_millis(954));
        assert_eq!((call.transport_cap, call.decoded_cap), (1024, 1024));
    }

    #[test]
    fn missing_later_host_support_refuses_before_any_factory() {
        let fixture = Fixture::new(Vec::new(), 2);
        let restrictions = Restrictions {
            missing: Some("fake_second"),
            ceilings: allowed(),
            lag: None,
        };
        let selected_owners = [&HOST_GATED, &SECOND];
        let mut input = fixture.input(&selected_owners);
        input.restrictions = &restrictions;
        let mut input_request = request();
        let before = to_value(&input_request).unwrap();
        assert_eq!(
            block_on(execute(&mut input_request, input)),
            Err(EnrichmentExecutionError::Unavailable)
        );
        assert_eq!(to_value(&input_request).unwrap(), before);
        assert!(fixture.host.sent.lock().unwrap().is_empty());
        assert_eq!(fixture.budget.remaining(), 2);
    }

    #[test]
    fn recipient_work_required_access_and_invalid_declaration_are_independent_gates() {
        let mut fetch_denied = allowed();
        fetch_denied.allow_fetch = false;
        let mut ids_denied = allowed();
        ids_denied.allow_ids = false;
        for (owner, ceilings, expected) in [
            (
                &HOST_GATED,
                fetch_denied,
                EnrichmentWarningKind::HostExecutionDenied,
            ),
            (
                &REQUIRED,
                ids_denied,
                EnrichmentWarningKind::RequiredAccessDenied,
            ),
            (
                &INVALID_RECIPIENT,
                allowed(),
                EnrichmentWarningKind::RecipientUnavailable,
            ),
        ] {
            let fixture = Fixture::new(Vec::new(), 1);
            let restrictions = Restrictions {
                missing: None,
                ceilings,
                lag: None,
            };
            let owners = [owner];
            let mut input = fixture.input(&owners);
            input.restrictions = &restrictions;
            let mut input_request = request();
            let before = to_value(&input_request).unwrap();
            let outcome = block_on(execute(&mut input_request, input)).unwrap();
            assert!(!outcome.invoked);
            assert_eq!(outcome.warnings, [warning(owner.key, expected)]);
            assert_eq!(to_value(&input_request).unwrap(), before);
            assert!(fixture.host.sent.lock().unwrap().is_empty());
            assert_eq!(fixture.budget.remaining(), 1);
        }
        let allowed_fixture = Fixture::new(vec![documents(&["1"])], 1);
        let mut allowed_request = request();
        let allowed_owners = [&REQUIRED_ALLOWED];
        let allowed_outcome = block_on(execute(
            &mut allowed_request,
            allowed_fixture.input(&allowed_owners),
        ))
        .unwrap();
        assert!(allowed_outcome.invoked);
        assert!(allowed_outcome.warnings.is_empty());
        assert_eq!(context(&allowed_request), Some(1));
        assert_eq!(allowed_fixture.host.sent.lock().unwrap().len(), 1);
    }

    #[test]
    fn failed_make_requests_still_counts_as_invoked_and_refunds_staged_calls() {
        let fixture = Fixture::new(Vec::new(), 1);
        let selected_owners = [&FAILING];
        let mut input_request = request();
        let before = to_value(&input_request).unwrap();
        let outcome =
            block_on(execute(&mut input_request, fixture.input(&selected_owners))).unwrap();
        assert!(outcome.invoked);
        assert_eq!(outcome.failure, None);
        assert_eq!(
            outcome.warnings,
            [warning(
                "fake_failing",
                EnrichmentWarningKind::CallbackFailed
            )]
        );
        assert_eq!(fixture.budget.remaining(), 1);
        assert!(fixture.host.sent.lock().unwrap().is_empty());
        assert_eq!(to_value(&input_request).unwrap(), before);
    }

    #[test]
    fn endpoint_resolution_and_exact_sink_destination_fail_before_dispatch() {
        for (owner, invoked, expected) in [
            (&BAD_ENDPOINT, false, EnrichmentWarningKind::InvalidEndpoint),
            (&MISMATCHED, true, EnrichmentWarningKind::CallbackFailed),
        ] {
            let fixture = Fixture::new(Vec::new(), 1);
            let owners = [owner];
            let mut input_request = request();
            let before = to_value(&input_request).unwrap();
            let outcome = block_on(execute(&mut input_request, fixture.input(&owners))).unwrap();
            assert_eq!(outcome.invoked, invoked);
            assert_eq!(outcome.warnings, [warning(owner.key, expected)]);
            assert_eq!(fixture.budget.remaining(), 1);
            assert!(fixture.host.sent.lock().unwrap().is_empty());
            assert_eq!(to_value(&input_request).unwrap(), before);
        }
        let encoded = Fixture::new(Vec::new(), 1);
        let mut input_request = request();
        let before = to_value(&input_request).unwrap();
        let encoded_owners = [&NORMAL];
        let mut input = encoded.input(&encoded_owners);
        input.max_outbound_request_bytes = 1;
        assert_eq!(input.max_outbound_raw_bytes, 1024);
        assert_eq!(
            (input.max_transport_bytes, input.max_decoded_bytes),
            (1024, 1024)
        );
        let outcome = block_on(execute(&mut input_request, input)).unwrap();
        assert!(outcome.invoked);
        assert_eq!(
            outcome.warnings,
            [warning(
                "fake_enrichment",
                EnrichmentWarningKind::ConstructionFailed
            )]
        );
        assert!(encoded.host.sent.lock().unwrap().is_empty());
        assert_eq!(to_value(&input_request).unwrap(), before);
    }

    #[test]
    fn an_ignored_sink_failure_cannot_be_reported_as_successful_construction() {
        let fixture = Fixture::new(Vec::new(), 1);
        let selected_owners = [&IGNORED];
        let mut input_request = request();
        let before = to_value(&input_request).unwrap();
        let outcome =
            block_on(execute(&mut input_request, fixture.input(&selected_owners))).unwrap();
        assert!(outcome.invoked);
        assert_eq!(
            outcome.warnings,
            [warning(
                "fake_ignored",
                EnrichmentWarningKind::ConstructionFailed
            )]
        );
        assert_eq!(fixture.budget.remaining(), 1);
        assert!(fixture.host.sent.lock().unwrap().is_empty());
        assert_eq!(to_value(&input_request).unwrap(), before);
    }

    #[test]
    fn every_valid_response_is_required_for_one_atomic_provider_commit() {
        for (codes, expected, warnings) in [
            (
                ["1", "0"],
                None,
                vec![warning(
                    "fake_double",
                    EnrichmentWarningKind::CallbackFailed,
                )],
            ),
            (
                ["1", "5"],
                None,
                vec![warning("fake_double", EnrichmentWarningKind::InvalidPatch)],
            ),
            (["1", "1"], Some(1), Vec::new()),
        ] {
            let fixture = Fixture::new(vec![documents(&codes)], 2);
            let selected_owners = [&DOUBLE];
            let mut input_request = request();
            assert_eq!(context(&input_request), None);
            let outcome =
                block_on(execute(&mut input_request, fixture.input(&selected_owners))).unwrap();
            assert!(outcome.invoked);
            assert_eq!(outcome.warnings, warnings);
            assert_eq!(context(&input_request), expected);
            let sent = fixture.host.sent.lock().unwrap();
            assert_eq!(sent.len(), 1);
            assert_eq!(sent[0].calls.len(), 2);
            assert_eq!(fixture.budget.remaining(), 0);
        }
    }

    #[test]
    fn an_earlier_provider_commit_survives_a_later_invalid_response() {
        let fixture = Fixture::new(vec![documents(&["1"]), documents(&["0"])], 2);
        let selected_owners = [&NORMAL, &SECOND];
        let mut input_request = request();
        assert_eq!(context(&input_request), None);
        let outcome =
            block_on(execute(&mut input_request, fixture.input(&selected_owners))).unwrap();
        assert!(outcome.invoked);
        assert_eq!(context(&input_request), Some(1));
        assert_eq!(
            outcome.warnings,
            [warning(
                "fake_second",
                EnrichmentWarningKind::CallbackFailed
            )]
        );
        let sent = fixture.host.sent.lock().unwrap();
        assert_eq!(sent.len(), 2);
        assert_eq!(sent[0].calls[0].body["content_context"], Value::Null);
        assert_eq!(sent[1].calls[0].body["content_context"], json!(1_i64));
        assert_eq!(sent[0].cutoff, sent[1].cutoff);
    }

    #[test]
    fn call_batch_and_host_failures_discard_the_entire_provider_patch() {
        for reply in [
            Reply::CallFailure,
            Reply::TransportFailure,
            documents(&[]),
            documents(&["1", "1"]),
        ] {
            let fixture = Fixture::new(vec![reply], 1);
            let selected_owners = [&NORMAL];
            let mut input_request = request();
            let before = to_value(&input_request).unwrap();
            let outcome =
                block_on(execute(&mut input_request, fixture.input(&selected_owners))).unwrap();
            assert!(outcome.invoked);
            assert_eq!(
                outcome.warnings,
                [warning(
                    "fake_enrichment",
                    EnrichmentWarningKind::TransportFailed
                )]
            );
            assert_eq!(to_value(&input_request).unwrap(), before);
            assert_eq!(fixture.budget.remaining(), 0);
        }
    }

    #[test]
    fn enrichment_uses_the_original_shared_call_budget_without_a_provider_reset() {
        let fixture = Fixture::new(vec![documents(&["1"])], 2);
        let selected_owners = [&NORMAL, &SECOND];
        let earlier_owner = fixture.budget.try_reserve().unwrap();
        assert_eq!(fixture.budget.remaining(), 1);
        let mut input_request = request();
        let outcome =
            block_on(execute(&mut input_request, fixture.input(&selected_owners))).unwrap();
        assert!(outcome.invoked);
        assert_eq!(context(&input_request), Some(1));
        assert_eq!(
            outcome.warnings,
            [warning(
                "fake_second",
                EnrichmentWarningKind::CallbackFailed
            )]
        );
        assert_eq!(fixture.host.sent.lock().unwrap().len(), 1);
        assert_eq!(fixture.budget.remaining(), 0);
        drop(earlier_owner);
        assert_eq!(fixture.budget.remaining(), 1);
    }

    #[test]
    fn reaching_the_original_stage_cutoff_stops_decode_and_every_later_factory() {
        let fixture = Fixture::new(vec![Reply::AtCutoff], 2);
        let selected_owners = [&NORMAL, &HOST_GATED];
        let mut input_request = request();
        let before = to_value(&input_request).unwrap();
        let outcome =
            block_on(execute(&mut input_request, fixture.input(&selected_owners))).unwrap();
        assert!(outcome.invoked);
        assert_eq!(
            outcome.failure,
            Some(EnrichmentExecutionError::WindowUnavailable)
        );
        assert_eq!(
            outcome.warnings,
            [warning(
                "fake_enrichment",
                EnrichmentWarningKind::StageWindowUnavailable
            )]
        );
        assert_eq!(to_value(&input_request).unwrap(), before);
        assert_eq!(fixture.host.sent.lock().unwrap().len(), 1);
        assert_eq!(fixture.budget.remaining(), 1);
    }

    #[test]
    fn original_expiry_precedes_invalid_timing_and_prevents_all_construction() {
        let fixture = Fixture::new(Vec::new(), 1);
        let expired_owners = [&FORBIDDEN];
        let mut input = fixture.input(&expired_owners);
        *fixture.clock.current.lock().unwrap() = input.deadline.deadline_at;
        input.timing.minimum_bidder_window_ms = 0;
        let mut input_request = request();
        assert_eq!(
            block_on(execute(&mut input_request, input)),
            Err(EnrichmentExecutionError::Expired)
        );
        assert!(fixture.host.sent.lock().unwrap().is_empty());
        assert_eq!(fixture.budget.remaining(), 1);
        let fresh = Fixture::new(Vec::new(), 1);
        let fresh_owners = [&FORBIDDEN];
        let mut fresh_input = fresh.input(&fresh_owners);
        fresh_input.timing.minimum_bidder_window_ms = 0;
        assert_eq!(
            block_on(execute(&mut input_request, fresh_input)),
            Err(EnrichmentExecutionError::InvalidInput)
        );
    }

    #[test]
    fn clock_regression_after_transport_refuses_without_a_patch() {
        let fixture = Fixture::new(vec![Reply::Regress], 1);
        let selected_owners = [&NORMAL];
        let mut input_request = request();
        let before = to_value(&input_request).unwrap();
        let outcome =
            block_on(execute(&mut input_request, fixture.input(&selected_owners))).unwrap();
        assert!(outcome.invoked);
        assert_eq!(
            outcome.failure,
            Some(EnrichmentExecutionError::ClockRegressed)
        );
        assert_eq!(to_value(&input_request).unwrap(), before);
        assert_eq!(fixture.host.sent.lock().unwrap().len(), 1);
    }

    #[test]
    fn suspended_transport_timeout_preserves_invocation_commits_and_earlier_warnings() {
        for expire_auction in [false, true] {
            let fixture = Fixture::new(
                vec![
                    documents(&["1"]),
                    Reply::SuspendedTimeout { expire_auction },
                ],
                3,
            );
            let sequence_owners = [&FAILING, &NORMAL, &SECOND, &HOST_GATED];
            let mut input_request = request();
            assert_eq!(context(&input_request), None);
            let outcome =
                block_on(execute(&mut input_request, fixture.input(&sequence_owners))).unwrap();
            assert!(outcome.invoked);
            assert_eq!(context(&input_request), Some(1));
            let mut expected = vec![warning(
                "fake_failing",
                EnrichmentWarningKind::CallbackFailed,
            )];
            let failure = if expire_auction {
                EnrichmentExecutionError::Expired
            } else {
                expected.push(warning(
                    "fake_second",
                    EnrichmentWarningKind::StageWindowUnavailable,
                ));
                EnrichmentExecutionError::WindowUnavailable
            };
            assert_eq!(outcome.failure, Some(failure));
            assert_eq!(outcome.warnings, expected);
            assert!(*fixture.host.suspended.lock().unwrap());
            let sent = fixture.host.sent.lock().unwrap();
            assert_eq!(sent.len(), 2);
            assert_eq!(sent[0].key, "fake_enrichment");
            assert_eq!(sent[1].key, "fake_second");
            assert_eq!(sent[1].calls[0].body["content_context"], json!(1_i64));
            assert_eq!(fixture.budget.remaining(), 1);
        }
    }

    #[test]
    fn a_synchronous_host_query_overrun_does_not_reach_endpoint_or_factory() {
        let fixture = Fixture::new(Vec::new(), 1);
        let restrictions = Restrictions {
            missing: None,
            ceilings: allowed(),
            lag: Some(fixture.clock.as_ref()),
        };
        let selected_owners = [&HOST_GATED];
        let mut input = fixture.input(&selected_owners);
        input.restrictions = &restrictions;
        let mut input_request = request();
        let outcome = block_on(execute(&mut input_request, input)).unwrap();
        assert!(!outcome.invoked);
        assert_eq!(
            outcome.warnings,
            [warning(
                "fake_forbidden",
                EnrichmentWarningKind::WorkLimitExceeded
            )]
        );
        assert!(fixture.host.sent.lock().unwrap().is_empty());
        assert_eq!(fixture.budget.remaining(), 1);
    }

    #[test]
    fn a_fill_exceeding_the_existing_construction_limit_is_not_committed() {
        let fixture = Fixture::new(vec![documents(&["1"])], 1);
        let selected_owners = [&NORMAL];
        let mut input_request = request();
        let before = to_value(&input_request).unwrap();
        let mut input = fixture.input(&selected_owners);
        input.limits.max_serialized_bytes = serialized_json_bytes(&input_request).unwrap();
        let outcome = block_on(execute(&mut input_request, input)).unwrap();
        assert!(outcome.invoked);
        assert_eq!(
            outcome.warnings,
            [warning(
                "fake_enrichment",
                EnrichmentWarningKind::InvalidPatch
            )]
        );
        assert_eq!(to_value(&input_request).unwrap(), before);
    }

    #[test]
    fn malformed_context_is_refused_before_construction_without_protocol_guessing() {
        let fixture = Fixture::new(Vec::new(), 1);
        let selected_owners = [&FORBIDDEN];
        let mut input_request = request();
        input_request
            .site
            .as_mut()
            .unwrap()
            .other
            .insert("content".into(), json!(false));
        let before = to_value(&input_request).unwrap();
        let outcome =
            block_on(execute(&mut input_request, fixture.input(&selected_owners))).unwrap();
        assert!(!outcome.invoked);
        assert_eq!(
            outcome.warnings,
            [warning(
                "fake_forbidden",
                EnrichmentWarningKind::InvalidFacts
            )]
        );
        assert_eq!(to_value(&input_request).unwrap(), before);
        assert!(fixture.host.sent.lock().unwrap().is_empty());
    }

    #[test]
    fn response_decode_uses_the_existing_node_seal_and_raw_construction_cap() {
        let oversized = json!({"id": "1", "padding": [
            0_u8,0_u8,0_u8,0_u8,0_u8,0_u8,0_u8,0_u8,
            0_u8,0_u8,0_u8,0_u8,0_u8,0_u8,0_u8,0_u8
        ]});
        let mut input_request = request();
        for construction_nodes in [16_u64, 1024_u64] {
            let fixture = Fixture::new(vec![Reply::Documents(vec![oversized.clone()])], 1);
            let decode_owners = [&NORMAL];
            let mut input = fixture.input(&decode_owners);
            input.limits.max_nodes = construction_nodes;
            assert_eq!(input.max_parsed_nodes, 16);
            let outcome = block_on(execute(&mut input_request, input)).unwrap();
            assert!(outcome.invoked);
            assert_eq!(
                outcome.warnings,
                [warning(
                    "fake_enrichment",
                    EnrichmentWarningKind::CallbackFailed
                )]
            );
            assert_eq!(context(&input_request), None);
        }
        let permitted = Fixture::new(vec![Reply::Documents(vec![oversized])], 1);
        let mut permitted_request = request();
        let permitted_owners = [&NORMAL];
        let mut permitted_input = permitted.input(&permitted_owners);
        permitted_input.max_parsed_nodes = 1024;
        assert_eq!(permitted_input.limits.max_nodes, 16);
        let permitted_outcome = block_on(execute(&mut permitted_request, permitted_input)).unwrap();
        assert!(permitted_outcome.invoked);
        assert!(permitted_outcome.warnings.is_empty());
        assert_eq!(context(&permitted_request), Some(1));
        let raw = Fixture::new(Vec::new(), 1);
        let raw_owners = [&NORMAL];
        let mut raw_input = raw.input(&raw_owners);
        raw_input.max_outbound_raw_bytes = 1;
        let raw_outcome = block_on(execute(&mut input_request, raw_input)).unwrap();
        assert!(raw_outcome.invoked);
        assert_eq!(
            raw_outcome.warnings,
            [warning(
                "fake_enrichment",
                EnrichmentWarningKind::CallbackFailed
            )]
        );
        assert_eq!(raw.budget.remaining(), 1);
        assert!(raw.host.sent.lock().unwrap().is_empty());
    }
}
