//! Borrowed module transport adapter over the host's existing outbound owners.

use super::BoundedFetch;
use super::wave::{WaveHost, drive_until};
use async_trait::async_trait;
use auctioneer_config_data::modules::Role;
use auctioneer_exchange::module_transport::ModuleTransport;
use auctioneer_exchange::{BidderCall, BidderCallResult, FanoutInternalError};
use auctioneer_runtime::{MonotonicInstant, StreamGate};
use std::sync::Arc;

/// Borrows one existing bounded fetch and its shared stream/decode owners.
/// Construction neither opens a client nor supplies qualification or funding.
/// Every call retains the same response caps and absolute wave cutoff.
pub struct ModuleTransportAdapter<'host> {
    fetch: &'host BoundedFetch,
    gate: &'host Arc<StreamGate>,
    host: WaveHost<'host>,
}

impl<'host> ModuleTransportAdapter<'host> {
    /// Bind the same funded owners used by the host's bounded outbound path.
    #[must_use]
    pub const fn new(
        fetch: &'host BoundedFetch,
        gate: &'host Arc<StreamGate>,
        host: WaveHost<'host>,
    ) -> Self {
        Self { fetch, gate, host }
    }
}

#[async_trait(?Send)]
impl ModuleTransport for ModuleTransportAdapter<'_> {
    async fn send_all(
        &self,
        role: Role,
        key: &'static str,
        calls: Vec<BidderCall>,
        cutoff: MonotonicInstant,
    ) -> Result<Vec<BidderCallResult>, FanoutInternalError> {
        drive_modules(
            role,
            key,
            calls,
            cutoff,
            self.fetch,
            self.gate,
            WaveHost {
                clock: self.host.clock,
                timer: self.host.timer,
                cooperator: self.host.cooperator,
            },
        )
        .await
    }
}

/// One neutral drive for borrowed adapters and the existing owned wave host.
/// General refuses before reading clocks or touching shared capacity.
pub(crate) async fn drive_modules(
    role: Role,
    key: &'static str,
    calls: Vec<BidderCall>,
    cutoff: MonotonicInstant,
    fetch: &BoundedFetch,
    gate: &Arc<StreamGate>,
    host: WaveHost<'_>,
) -> Result<Vec<BidderCallResult>, FanoutInternalError> {
    match role {
        Role::General => Err(FanoutInternalError::NoOutboundCapability),
        Role::Enrichment | Role::Analytics => {
            let result = drive_until(calls, cutoff, host, fetch, fetch.limits(), gate).await;
            let failed = match &result {
                Ok(results) => results.iter().any(|call| call.result.is_err()),
                Err(_) => true,
            };
            if failed {
                log::warn!(target: "auctioneer::fanout", "module_outbound_error; role={}; owner={key}", role.name());
            }
            result
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ModuleTransportAdapter;
    use crate::conformance::TestProxyClient;
    use crate::host_primitives::{EdgeZeroFanout, RaceTimersStrategy};
    use crate::outbound::BoundedFetch;
    use crate::outbound::wave::WaveHost;
    use crate::test_support::boot_parity_fixture;
    use auctioneer_config_data::modules::Role;
    use auctioneer_exchange::module_transport::ModuleTransport as _;
    use auctioneer_exchange::{
        BidderCall, BidderFanout as _, FanoutError, FanoutInternalError, TimeoutCause,
    };
    use auctioneer_provider::analytics::{AnalyticsOutcome, AnalyticsProvider, AnalyticsSummary};
    use auctioneer_provider::enrichment::{
        ContentContext, ContextualFacts, ContextualPatch, EnrichmentProvider,
    };
    use auctioneer_provider::test_support::fake_analytics::{
        AnalyticsRequest, AnalyticsResponse, FakeAnalyticsProgram, FakeAnalyticsSettingsView,
        create_analytics_with_program,
    };
    use auctioneer_provider::test_support::fake_enrichment::{
        EnrichmentRequest, EnrichmentResponse, FakeEnrichmentProgram, FakeEnrichmentSettingsView,
        create_enrichment_with_program,
    };
    use auctioneer_provider::{
        CallBudget, EndpointRejectReason, ModuleEndpointValidator, ModuleError,
        ModuleRequestConstruction, SinkLimits,
    };
    use auctioneer_runtime::{
        Clock as _, FakeClock, MonotonicInstant, NoopDecodeCooperator, StreamGate,
    };
    use edgezero_core::outbound::HttpClient;
    use futures::executor::block_on;
    use futures::task::noop_waker;
    use serde_json::{Value, json};
    use std::future::Future as _;
    use std::ptr;
    use std::sync::Arc;
    use std::task::{Context, Poll};
    use std::time::Duration;

    const ENRICHMENT: &str = "https://recipient.example.test/patch";
    const ANALYTICS: &str = "https://recipient.example.test/report";
    const ALLOWANCE: Duration = Duration::from_secs(1);
    const COOPERATOR: NoopDecodeCooperator = NoopDecodeCooperator;

    struct Fixture {
        clock: Arc<FakeClock>,
        client: TestProxyClient,
        fetch: BoundedFetch,
        gate: Arc<StreamGate>,
    }

    impl Fixture {
        fn new() -> Self {
            let clock = Arc::new(FakeClock::new(time::OffsetDateTime::UNIX_EPOCH));
            let client = TestProxyClient::builder(&clock)
                .respond(
                    ENRICHMENT,
                    200,
                    serde_json::to_vec(&json!({"id": "5"})).unwrap(),
                )
                .respond(
                    ANALYTICS,
                    200,
                    serde_json::to_vec(&json!({"id": "delivered"})).unwrap(),
                )
                .build();
            let limits =
                boot_parity_fixture::profile_for_adapter("unequal_explicit_caps", "axum").limits;
            Self {
                clock,
                fetch: BoundedFetch::new(HttpClient::with_client(client.clone()), limits),
                client,
                gate: StreamGate::new(limits.max_active_body_streams),
            }
        }

        fn adapter(&self) -> ModuleTransportAdapter<'_> {
            ModuleTransportAdapter::new(
                &self.fetch,
                &self.gate,
                WaveHost {
                    clock: self.clock.as_ref(),
                    timer: self.clock.as_ref(),
                    cooperator: &COOPERATOR,
                },
            )
        }

        fn cutoff(&self) -> MonotonicInstant {
            self.clock.now_monotonic().checked_add(ALLOWANCE).unwrap()
        }

        fn fanout(&self, wave: bool) -> EdgeZeroFanout {
            let clock = Arc::clone(&self.clock);
            let timer = Arc::clone(&self.clock);
            let client = HttpClient::with_client(self.client.clone());
            if wave {
                EdgeZeroFanout::with_wave_scheduler(
                    client,
                    clock,
                    timer,
                    Arc::new(NoopDecodeCooperator),
                    Arc::new(RaceTimersStrategy),
                    *self.fetch.limits(),
                    Arc::clone(&self.gate),
                )
            } else {
                EdgeZeroFanout::new(client, clock, timer, Arc::new(RaceTimersStrategy))
            }
        }
    }

    struct Destination(&'static str);

    impl ModuleEndpointValidator for Destination {
        fn validate(&self, url: &url::Url) -> Result<(), EndpointRejectReason> {
            if url.as_str() == self.0 {
                Ok(())
            } else {
                Err(EndpointRejectReason::AuthorityMismatch)
            }
        }
    }

    fn enrichment() -> Box<dyn EnrichmentProvider> {
        create_enrichment_with_program(
            FakeEnrichmentSettingsView {
                endpoint: Some(ENRICHMENT),
                forbid_construction: false,
            },
            FakeEnrichmentProgram::Run {
                request: EnrichmentRequest::Send,
                response: EnrichmentResponse::Decode { remaining: None },
            },
        )
    }

    fn analytics() -> Box<dyn AnalyticsProvider> {
        create_analytics_with_program(
            FakeAnalyticsSettingsView {
                endpoint: Some(ANALYTICS),
                forbid_construction: false,
            },
            FakeAnalyticsProgram::Run {
                request: AnalyticsRequest::Send,
                response: AnalyticsResponse::Decode { remaining: None },
            },
        )
    }

    fn summary() -> AnalyticsSummary {
        AnalyticsSummary::new(
            AnalyticsOutcome::Bids,
            5,
            3,
            3,
            2,
            Duration::from_millis(17),
        )
        .unwrap()
    }

    fn call(fixture: &Fixture, role: Role) -> BidderCall {
        let destination = Destination(match role {
            Role::Enrichment => ENRICHMENT,
            Role::Analytics => ANALYTICS,
            Role::General => panic!("General cannot construct transport calls"),
        });
        let budget = CallBudget::new(1);
        let mut sink =
            ModuleRequestConstruction::new(SinkLimits::new(1024, 1), &budget, &destination);
        match role {
            Role::Enrichment => enrichment().make_requests(
                &ContextualFacts {
                    site_domain: Some("publisher.example"),
                    content_context: Some(ContentContext::Text),
                },
                ALLOWANCE,
                &mut sink.as_sink(),
            ),
            Role::Analytics => {
                analytics().make_requests(&summary(), ALLOWANCE, &mut sink.as_sink())
            }
            Role::General => panic!("General cannot construct transport calls"),
        }
        .unwrap();
        let mut outcome = sink.into_outcome();
        assert_eq!(budget.remaining(), 0);
        assert!(outcome.errors.is_empty());
        assert_eq!(outcome.suppressed_error_count, 0);
        assert_eq!(outcome.rejected_call_count, 0);
        assert_eq!(outcome.accepted.len(), 1);
        let request = outcome.accepted.pop().unwrap();
        assert!(!request.body().is_empty());
        BidderCall {
            request,
            timeout: ALLOWANCE,
            max_transport_bytes: fixture.fetch.limits().max_transport_bytes,
            max_decoded_bytes: fixture.fetch.limits().max_decoded_bytes,
        }
    }

    fn assert_released(fixture: &Fixture) {
        assert_eq!(fixture.gate.free(), fixture.gate.capacity());
        assert_eq!(fixture.gate.in_flight(), 0);
        assert_eq!(fixture.gate.granted(), 0);
        assert_eq!(fixture.gate.waiting_len(), 0);
        assert_eq!(fixture.gate.node_count(), 0);
    }

    #[test]
    fn non_wave_fanout_has_no_module_transport_capability() {
        let fixture = Fixture::new();
        let fanout = Arc::new(fixture.fanout(false));
        assert!(fanout.module_transport().is_none());
        assert!(Arc::clone(&fanout).module_transport_owned().is_none());
        assert_eq!(Arc::strong_count(&fanout), 1);
        assert_eq!(fixture.client.dispatch_count(), 0);
        assert_released(&fixture);
    }

    #[test]
    fn owned_module_transport_retains_the_same_wave_fanout_allocation() {
        let fixture = Fixture::new();
        let fanout = Arc::new(fixture.fanout(true));
        let weak = Arc::downgrade(&fanout);
        assert_eq!(Arc::strong_count(&fanout), 1);
        let transport = Arc::clone(&fanout)
            .module_transport_owned()
            .expect("the bounded wave owner must lend its original Arc allocation");
        assert_eq!(Arc::strong_count(&fanout), 2);
        assert!(ptr::eq(
            Arc::as_ptr(&fanout).cast::<()>(),
            Arc::as_ptr(&transport).cast::<()>(),
        ));
        drop(fanout);
        assert!(weak.upgrade().is_some());
        let mut results = block_on(transport.send_all(
            Role::Analytics,
            "fake_analytics",
            vec![call(&fixture, Role::Analytics)],
            fixture.cutoff(),
        ))
        .unwrap();
        assert_eq!(results.len(), 1);
        let response = results
            .pop()
            .unwrap()
            .result
            .unwrap()
            .within_node_budget(fixture.fetch.limits().max_parsed_nodes);
        assert_eq!(analytics().read_status(&response, ALLOWANCE), Ok(()));
        assert_eq!(fixture.client.dispatch_count(), 1);
        drop(transport);
        assert!(weak.upgrade().is_none());
        assert_released(&fixture);
    }

    #[test]
    fn wave_fanout_module_capability_sends_through_its_existing_outbound_owner() {
        let fixture = Fixture::new();
        let fanout = fixture.fanout(true);
        let transport = fanout
            .module_transport()
            .expect("the bounded wave owner must expose its module transport");
        let mut results = block_on(transport.send_all(
            Role::Enrichment,
            "fake_enrichment",
            vec![call(&fixture, Role::Enrichment)],
            fixture.cutoff(),
        ))
        .unwrap();
        assert_eq!(results.len(), 1);
        let response = results
            .pop()
            .unwrap()
            .result
            .unwrap()
            .within_node_budget(fixture.fetch.limits().max_parsed_nodes);
        assert_eq!(
            enrichment().make_patch(&response, ALLOWANCE),
            Ok(ContextualPatch {
                site_content_context: Some(ContentContext::Text)
            })
        );
        assert_eq!(fixture.client.dispatch_count(), 1);
        assert_eq!(fixture.client.dispatched(), [ENRICHMENT]);
        assert_released(&fixture);
    }

    #[test]
    fn enrichment_transport_uses_existing_fetch_and_one_sealed_patch_response() {
        let fixture = Fixture::new();
        let mut results = block_on(fixture.adapter().send_all(
            Role::Enrichment,
            "fake_enrichment",
            vec![call(&fixture, Role::Enrichment)],
            fixture.cutoff(),
        ))
        .unwrap();
        assert_eq!(results.len(), 1);
        // JSON parsing remains the separately funded consumer's admission.
        let response = results
            .pop()
            .unwrap()
            .result
            .unwrap()
            .within_node_budget(fixture.fetch.limits().max_parsed_nodes);
        let provider = enrichment();
        assert_eq!(
            provider.make_patch(&response, ALLOWANCE),
            Ok(ContextualPatch {
                site_content_context: Some(ContentContext::Text)
            })
        );
        assert_eq!(
            provider.make_patch(&response, ALLOWANCE),
            Err(ModuleError::InvalidResponse)
        );
        assert_eq!(fixture.client.dispatch_count(), 1);
        assert_eq!(fixture.client.dispatched(), [ENRICHMENT]);
        let bodies = fixture.client.dispatched_bodies();
        assert_eq!(
            serde_json::from_slice::<Value>(&bodies[0]).unwrap(),
            json!({"site_domain": "publisher.example", "content_context": 5_i64})
        );
        assert_released(&fixture);
    }

    #[test]
    fn analytics_transport_uses_existing_fetch_and_one_sealed_acknowledgement() {
        let fixture = Fixture::new();
        let mut results = block_on(fixture.adapter().send_all(
            Role::Analytics,
            "fake_analytics",
            vec![call(&fixture, Role::Analytics)],
            fixture.cutoff(),
        ))
        .unwrap();
        assert_eq!(results.len(), 1);
        let response = results
            .pop()
            .unwrap()
            .result
            .unwrap()
            .within_node_budget(fixture.fetch.limits().max_parsed_nodes);
        let provider = analytics();
        assert_eq!(provider.read_status(&response, ALLOWANCE), Ok(()));
        assert_eq!(
            provider.read_status(&response, ALLOWANCE),
            Err(ModuleError::InvalidResponse)
        );
        assert_eq!(fixture.client.dispatch_count(), 1);
        assert_eq!(fixture.client.dispatched(), [ANALYTICS]);
        let bodies = fixture.client.dispatched_bodies();
        assert_eq!(
            serde_json::from_slice::<Value>(&bodies[0]).unwrap(),
            json!({
                "outcome": "bids", "admitted": 5_u32, "attempted": 3_u32,
                "successful": 3_u32, "failed": 2_u32,
                "elapsed": {"secs": 0_u64, "nanos": 17_000_000_u32}
            })
        );
        assert_released(&fixture);
    }

    #[test]
    fn general_transport_refuses_without_consuming_shared_capacity_or_dispatching() {
        let fixture = Fixture::new();
        for calls in [vec![], vec![call(&fixture, Role::Enrichment)]] {
            let result = block_on(fixture.adapter().send_all(
                Role::General,
                "fake_general",
                calls,
                fixture.cutoff(),
            ));
            assert!(matches!(
                result,
                Err(FanoutInternalError::NoOutboundCapability)
            ));
            assert_eq!(fixture.client.dispatch_count(), 0);
            assert_released(&fixture);
        }
    }

    #[test]
    fn empty_transmitting_batches_succeed_without_dispatch_or_capacity() {
        let fixture = Fixture::new();
        for (role, key) in [
            (Role::Enrichment, "fake_enrichment"),
            (Role::Analytics, "fake_analytics"),
        ] {
            let result = block_on(
                fixture
                    .adapter()
                    .send_all(role, key, vec![], fixture.cutoff()),
            )
            .unwrap();
            assert!(result.is_empty());
            assert_eq!(fixture.client.dispatch_count(), 0);
            assert_released(&fixture);
        }
    }

    #[test]
    fn expired_module_cutoff_returns_a_positional_timeout_without_dispatch() {
        let fixture = Fixture::new();
        for (role, key) in [
            (Role::Enrichment, "fake_enrichment"),
            (Role::Analytics, "fake_analytics"),
        ] {
            testing_logger::setup();
            let result = block_on(fixture.adapter().send_all(
                role,
                key,
                vec![call(&fixture, role)],
                fixture.clock.now_monotonic(),
            ))
            .unwrap();
            assert_eq!(result.len(), 1);
            assert!(matches!(
                result[0].result,
                Err(FanoutError::Timeout(TimeoutCause::AuctionDeadline))
            ));
            assert_eq!(fixture.client.dispatch_count(), 0);
            assert_released(&fixture);
            testing_logger::validate(|captured| {
                let entries: Vec<_> = captured
                    .iter()
                    .filter(|row| row.body.starts_with("module_outbound_error;"))
                    .collect();
                assert_eq!(entries.len(), 1);
                assert_eq!(entries[0].target, "auctioneer::fanout");
                assert_eq!(entries[0].level, log::Level::Warn);
                assert_eq!(
                    entries[0].body,
                    match role {
                        Role::Enrichment =>
                            "module_outbound_error; role=enrichment; owner=fake_enrichment",
                        Role::Analytics =>
                            "module_outbound_error; role=analytics; owner=fake_analytics",
                        Role::General => panic!("General has no outbound call"),
                    }
                );
            });
        }
    }

    #[test]
    fn module_stream_wait_retains_the_original_absolute_cutoff() {
        let fixture = Fixture::new();
        let held = block_on(fixture.gate.acquire_wave(fixture.gate.capacity())).unwrap();
        let adapter = fixture.adapter();
        let stage_window = Duration::from_millis(17);
        let cutoff = fixture
            .clock
            .now_monotonic()
            .checked_add(stage_window)
            .unwrap();
        let mut pending = Box::pin(adapter.send_all(
            Role::Enrichment,
            "fake_enrichment",
            vec![call(&fixture, Role::Enrichment)],
            cutoff,
        ));
        let waker = noop_waker();
        let mut context = Context::from_waker(&waker);
        assert!(pending.as_mut().poll(&mut context).is_pending());
        assert_eq!(fixture.client.dispatch_count(), 0);
        assert_eq!(fixture.gate.waiting_len(), 1);
        fixture.clock.advance(stage_window);
        let Poll::Ready(result) = pending.as_mut().poll(&mut context) else {
            panic!("the original stage cutoff must end a blocked stream wait");
        };
        let completed = result.unwrap();
        assert_eq!(completed.len(), 1);
        assert!(matches!(
            completed[0].result,
            Err(FanoutError::Timeout(TimeoutCause::AuctionDeadline))
        ));
        assert_eq!(fixture.client.dispatch_count(), 0);
        drop(pending);
        drop(held);
        assert_released(&fixture);
        let recovered = block_on(adapter.send_all(
            Role::Enrichment,
            "fake_enrichment",
            vec![call(&fixture, Role::Enrichment)],
            fixture.cutoff(),
        ))
        .unwrap();
        assert_eq!(recovered.len(), 1);
        recovered[0]
            .result
            .as_ref()
            .expect("the recovered enrichment call must succeed");
        assert_eq!(fixture.client.dispatch_count(), 1);
        assert_released(&fixture);
    }

    #[test]
    fn cancelling_module_stream_wait_releases_its_queue_and_recovers() {
        let fixture = Fixture::new();
        let held = block_on(fixture.gate.acquire_wave(fixture.gate.capacity())).unwrap();
        let adapter = fixture.adapter();
        let mut pending = Box::pin(adapter.send_all(
            Role::Analytics,
            "fake_analytics",
            vec![call(&fixture, Role::Analytics)],
            fixture.cutoff(),
        ));
        let waker = noop_waker();
        let mut context = Context::from_waker(&waker);
        assert!(pending.as_mut().poll(&mut context).is_pending());
        assert_eq!(fixture.gate.waiting_len(), 1);
        assert_eq!(fixture.client.dispatch_count(), 0);
        drop(pending);
        assert_eq!(fixture.gate.waiting_len(), 0);
        assert_eq!(fixture.gate.node_count(), 0);
        drop(held);
        assert_released(&fixture);
        let recovered = block_on(adapter.send_all(
            Role::Analytics,
            "fake_analytics",
            vec![call(&fixture, Role::Analytics)],
            fixture.cutoff(),
        ))
        .unwrap();
        assert_eq!(recovered.len(), 1);
        recovered[0]
            .result
            .as_ref()
            .expect("the recovered analytics call must succeed");
        assert_eq!(fixture.client.dispatch_count(), 1);
        assert_released(&fixture);
    }

    #[test]
    fn module_response_caps_are_independent_and_preserve_valid_sibling_positions() {
        let bytes = u64::try_from(serde_json::to_vec(&json!({"id": "5"})).unwrap().len()).unwrap();
        for transport_cap in [false, true] {
            let fixture = Fixture::new();
            let mut narrow = call(&fixture, Role::Enrichment);
            if transport_cap {
                narrow.max_transport_bytes = bytes.checked_sub(1).unwrap();
            } else {
                narrow.max_decoded_bytes = bytes.checked_sub(1).unwrap();
            }
            let mut exact = call(&fixture, Role::Enrichment);
            exact.max_transport_bytes = bytes;
            exact.max_decoded_bytes = bytes;
            let mut results = block_on(fixture.adapter().send_all(
                Role::Enrichment,
                "fake_enrichment",
                vec![narrow, exact],
                fixture.cutoff(),
            ))
            .unwrap();
            assert_eq!(results.len(), 2);
            assert!(matches!(
                results[0].result,
                Err(FanoutError::OversizeResponse(_))
            ));
            let response = results
                .pop()
                .unwrap()
                .result
                .unwrap()
                .within_node_budget(fixture.fetch.limits().max_parsed_nodes);
            assert_eq!(
                enrichment().make_patch(&response, ALLOWANCE),
                Ok(ContextualPatch {
                    site_content_context: Some(ContentContext::Text)
                })
            );
            assert_eq!(fixture.client.dispatch_count(), 2);
            assert_released(&fixture);
        }
    }
}
