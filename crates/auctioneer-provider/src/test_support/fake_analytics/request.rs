//! Real sink output and refund controls for the canonical analytics fake.

use super::{AnalyticsRequest, FakeAnalytics, FakeAnalyticsProgram};
use crate::analytics::AnalyticsSummary;
use crate::module_contract::ModuleError;
use crate::sink::ModuleRequestSink;
use std::time::Duration;

pub(super) fn make_requests(
    provider: &FakeAnalytics<'_>,
    facts: &AnalyticsSummary,
    remaining: Duration,
    sink: &mut ModuleRequestSink<'_, '_>,
) -> Result<(), ModuleError> {
    let FakeAnalyticsProgram::Run { request, .. } = &provider.program else {
        return Err(ModuleError::Unsupported);
    };
    match request {
        AnalyticsRequest::Fail(error) => return Err(*error),
        AnalyticsRequest::Expect {
            summary,
            remaining: expected,
        } if summary != facts || *expected != remaining => {
            return Err(ModuleError::InvalidInput);
        }
        AnalyticsRequest::Send
        | AnalyticsRequest::Expect { .. }
        | AnalyticsRequest::SendThenFail(_) => {}
    }
    let endpoint = provider
        .settings
        .endpoint
        .ok_or(ModuleError::InvalidInput)?;
    sink.write_json(
        |meta| {
            meta.set_method("POST")?;
            meta.set_url(endpoint)?;
            meta.header("Content-Type", "application/json")
        },
        facts,
    )
    .map_err(|_error| ModuleError::ConstructionFailed)?;
    if let AnalyticsRequest::SendThenFail(error) = request {
        return Err(*error);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::{
        AnalyticsRequest, AnalyticsResponse, FakeAnalyticsProgram, FakeAnalyticsSettingsView,
        create_analytics, create_analytics_with_program,
    };
    use crate::analytics::{AnalyticsOutcome, AnalyticsProvider, AnalyticsSummary};
    use crate::endpoint_validator::ModuleEndpointValidator;
    use crate::module_contract::ModuleError;
    use crate::sink::ModuleRequestConstruction;
    use crate::{CallBudget, EndpointRejectReason, OutboundBuildError, SinkLimits};
    use serde_json::json;
    use std::time::Duration;

    const ENDPOINT: &str = "https://recipient.example.test/report?route=one";
    const REMAINING: Duration = Duration::from_millis(19);

    struct ExactDestination;
    impl ModuleEndpointValidator for ExactDestination {
        fn validate(&self, url: &url::Url) -> Result<(), EndpointRejectReason> {
            if url.as_str() == ENDPOINT {
                Ok(())
            } else {
                Err(EndpointRejectReason::AuthorityMismatch)
            }
        }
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

    fn provider(request: AnalyticsRequest) -> Box<dyn AnalyticsProvider> {
        create_analytics_with_program(
            FakeAnalyticsSettingsView {
                endpoint: Some(ENDPOINT),
                forbid_construction: false,
            },
            FakeAnalyticsProgram::Run {
                request,
                response: AnalyticsResponse::Decode { remaining: None },
            },
        )
    }

    #[test]
    fn factory_forwards_the_minimal_summary_into_a_nonempty_delivery() {
        let endpoint = String::from(ENDPOINT);
        let settings = FakeAnalyticsSettingsView {
            endpoint: Some(&endpoint),
            forbid_construction: false,
        };
        let provider = create_analytics(Some(&settings));
        let budget = CallBudget::new(1);
        let mut sink =
            ModuleRequestConstruction::new(SinkLimits::new(1024, 1), &budget, &ExactDestination);
        assert_eq!(
            provider.make_requests(&summary(), REMAINING, &mut sink.as_sink()),
            Ok(())
        );
        assert_eq!(sink.accepted_count(), 1);
        assert_eq!(budget.remaining(), 0);
        let outcome = sink.into_outcome();
        assert_eq!(outcome.accepted.len(), 1);
        assert!(outcome.errors.is_empty());
        let request = outcome.accepted.first().unwrap();
        assert_eq!(request.url(), ENDPOINT);
        assert_eq!(request.method(), "POST");
        assert_eq!(
            request.headers().collect::<Vec<_>>(),
            [("Content-Type", "application/json")]
        );
        assert!(request.covered_imp_ids().next().is_none());
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(request.body()).unwrap(),
            json!({
                "outcome": "bids", "admitted": 5_u32, "attempted": 3_u32,
                "successful": 3_u32, "failed": 2_u32,
                "elapsed": {"secs": 0_u64, "nanos": 17_000_000_u32},
            })
        );
    }

    #[test]
    fn closed_program_checks_each_summary_fact_and_remaining_independently() {
        let provider = provider(AnalyticsRequest::Expect {
            summary: summary(),
            remaining: REMAINING,
        });
        for (outcome, admitted, attempted, successful, failed, elapsed, remaining, expected) in [
            (AnalyticsOutcome::Bids, 5, 3, 3, 2, 17, REMAINING, Ok(())),
            (
                AnalyticsOutcome::NoBid,
                5,
                3,
                3,
                2,
                17,
                REMAINING,
                Err(ModuleError::InvalidInput),
            ),
            (
                AnalyticsOutcome::Bids,
                6,
                3,
                3,
                2,
                17,
                REMAINING,
                Err(ModuleError::InvalidInput),
            ),
            (
                AnalyticsOutcome::Bids,
                5,
                4,
                3,
                2,
                17,
                REMAINING,
                Err(ModuleError::InvalidInput),
            ),
            (
                AnalyticsOutcome::Bids,
                5,
                3,
                2,
                2,
                17,
                REMAINING,
                Err(ModuleError::InvalidInput),
            ),
            (
                AnalyticsOutcome::Bids,
                5,
                3,
                3,
                1,
                17,
                REMAINING,
                Err(ModuleError::InvalidInput),
            ),
            (
                AnalyticsOutcome::Bids,
                5,
                3,
                3,
                2,
                18,
                REMAINING,
                Err(ModuleError::InvalidInput),
            ),
            (
                AnalyticsOutcome::Bids,
                5,
                3,
                3,
                2,
                17,
                Duration::from_millis(18),
                Err(ModuleError::InvalidInput),
            ),
        ] {
            let actual = AnalyticsSummary::new(
                outcome,
                admitted,
                attempted,
                successful,
                failed,
                Duration::from_millis(elapsed),
            )
            .unwrap();
            let budget = CallBudget::new(1);
            let mut sink = ModuleRequestConstruction::new(
                SinkLimits::new(1024, 1),
                &budget,
                &ExactDestination,
            );
            assert_eq!(
                provider.make_requests(&actual, remaining, &mut sink.as_sink()),
                expected
            );
            let request_outcome = sink.into_outcome();
            assert_eq!(
                request_outcome.accepted.len(),
                usize::from(expected.is_ok())
            );
            assert!(request_outcome.errors.is_empty());
        }
    }

    #[test]
    fn independent_fixed_errors_do_not_construct_or_spend_calls() {
        for error in [
            ModuleError::InvalidInput,
            ModuleError::InvalidResponse,
            ModuleError::ConstructionFailed,
        ] {
            let budget = CallBudget::new(1);
            let mut sink = ModuleRequestConstruction::new(
                SinkLimits::new(1024, 1),
                &budget,
                &ExactDestination,
            );
            assert_eq!(
                provider(AnalyticsRequest::Fail(error)).make_requests(
                    &summary(),
                    REMAINING,
                    &mut sink.as_sink()
                ),
                Err(error)
            );
            assert_eq!(sink.accepted_count(), 0);
            assert!(sink.into_outcome().errors.is_empty());
            assert_eq!(budget.remaining(), 1);
        }
    }

    #[test]
    fn semantic_failure_leaves_staged_siblings_for_engine_discard_and_refund() {
        let budget = CallBudget::new(2);
        let mut sink =
            ModuleRequestConstruction::new(SinkLimits::new(1024, 1), &budget, &ExactDestination);
        provider(AnalyticsRequest::Send)
            .make_requests(&summary(), REMAINING, &mut sink.as_sink())
            .unwrap();
        assert_eq!(sink.accepted_count(), 1);
        assert_eq!(
            provider(AnalyticsRequest::SendThenFail(ModuleError::InvalidResponse)).make_requests(
                &summary(),
                REMAINING,
                &mut sink.as_sink()
            ),
            Err(ModuleError::InvalidResponse)
        );
        assert_eq!(sink.accepted_count(), 2);
        assert_eq!(budget.remaining(), 0);
        let outcome = sink.into_outcome_discarding_accepted();
        assert!(outcome.accepted.is_empty());
        assert!(outcome.errors.is_empty());
        assert_eq!(budget.remaining(), 2);
    }

    #[test]
    fn sink_refusals_remain_typed_and_refundable_without_provider_bypass() {
        for (calls, cap, endpoint, expected) in [
            (
                0,
                1024,
                ENDPOINT,
                OutboundBuildError::CallBudgetExhausted { max_calls: 0 },
            ),
            (1, 1, ENDPOINT, OutboundBuildError::OversizeRaw { limit: 1 }),
            (
                1,
                1024,
                "https://recipient.example.test/other?route=one",
                OutboundBuildError::EndpointRejected {
                    reason: EndpointRejectReason::AuthorityMismatch,
                },
            ),
            (
                1,
                1024,
                "https://recipient.example.test/report?route=two",
                OutboundBuildError::EndpointRejected {
                    reason: EndpointRejectReason::AuthorityMismatch,
                },
            ),
        ] {
            let settings = FakeAnalyticsSettingsView {
                endpoint: Some(endpoint),
                forbid_construction: false,
            };
            let provider = create_analytics(Some(&settings));
            let budget = CallBudget::new(calls);
            let mut sink =
                ModuleRequestConstruction::new(SinkLimits::new(cap, 1), &budget, &ExactDestination);
            assert_eq!(
                provider.make_requests(&summary(), REMAINING, &mut sink.as_sink()),
                Err(ModuleError::ConstructionFailed)
            );
            let outcome = sink.into_outcome();
            assert!(outcome.accepted.is_empty());
            assert_eq!(outcome.errors, [expected]);
            assert_eq!(budget.remaining(), calls);
        }
    }
}
