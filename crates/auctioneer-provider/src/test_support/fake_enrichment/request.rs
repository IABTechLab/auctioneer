//! Real sink output and refund controls for the canonical contextual fake.

use super::{EnrichmentRequest, FakeEnrichment, FakeEnrichmentProgram};
use crate::enrichment::{ContentContext, ContextualFacts};
use crate::module_contract::ModuleError;
use crate::sink::ModuleRequestSink;
use std::time::Duration;

#[derive(serde::Serialize)]
struct Payload<'a> {
    site_domain: Option<&'a str>,
    content_context: Option<ContentContext>,
}

pub(super) fn make_requests(
    provider: &FakeEnrichment<'_>,
    facts: &ContextualFacts<'_>,
    remaining: Duration,
    sink: &mut ModuleRequestSink<'_, '_>,
) -> Result<(), ModuleError> {
    let FakeEnrichmentProgram::Run { request, .. } = &provider.program else {
        return Err(ModuleError::Unsupported);
    };
    match request {
        EnrichmentRequest::Fail(error) => return Err(*error),
        EnrichmentRequest::Expect {
            site_domain,
            content_context,
            remaining: expected,
        } if site_domain.as_deref() != facts.site_domain
            || *content_context != facts.content_context
            || *expected != remaining =>
        {
            return Err(ModuleError::InvalidInput);
        }
        EnrichmentRequest::Send
        | EnrichmentRequest::Expect { .. }
        | EnrichmentRequest::SendThenFail(_) => {}
    }
    let endpoint = provider
        .settings
        .endpoint
        .ok_or(ModuleError::InvalidInput)?;
    let payload = Payload {
        site_domain: facts.site_domain,
        content_context: facts.content_context,
    };
    sink.write_json(
        |meta| {
            meta.set_method("POST")?;
            meta.set_url(endpoint)?;
            meta.header("Content-Type", "application/json")
        },
        &payload,
    )
    .map_err(|_error| ModuleError::ConstructionFailed)?;
    if let EnrichmentRequest::SendThenFail(error) = request {
        return Err(*error);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::{
        EnrichmentRequest, EnrichmentResponse, FakeEnrichmentProgram, FakeEnrichmentSettingsView,
        create_enrichment, create_enrichment_with_program,
    };
    use crate::endpoint_validator::ModuleEndpointValidator;
    use crate::enrichment::{ContentContext, ContextualFacts, EnrichmentProvider};
    use crate::module_contract::ModuleError;
    use crate::sink::ModuleRequestConstruction;
    use crate::{CallBudget, EndpointRejectReason, OutboundBuildError, SinkLimits};
    use serde_json::json;
    use std::time::Duration;

    const ENDPOINT: &str = "https://recipient.example.test/patch?route=one";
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

    const fn facts() -> ContextualFacts<'static> {
        ContextualFacts {
            site_domain: Some("publisher.example"),
            content_context: Some(ContentContext::Text),
        }
    }

    fn provider(request: EnrichmentRequest) -> Box<dyn EnrichmentProvider> {
        create_enrichment_with_program(
            FakeEnrichmentSettingsView {
                endpoint: Some(ENDPOINT),
                forbid_construction: false,
            },
            FakeEnrichmentProgram::Run {
                request,
                response: EnrichmentResponse::Decode { remaining: None },
            },
        )
    }

    #[test]
    fn factory_forwards_nonempty_typed_context_into_the_enforcing_sink() {
        let endpoint = String::from(ENDPOINT);
        let settings = FakeEnrichmentSettingsView {
            endpoint: Some(&endpoint),
            forbid_construction: false,
        };
        let provider = create_enrichment(Some(&settings));
        for (input, expected) in [
            (
                facts(),
                json!({"site_domain": "publisher.example", "content_context": 5_i64}),
            ),
            (
                ContextualFacts {
                    site_domain: None,
                    content_context: None,
                },
                json!({"site_domain": null, "content_context": null}),
            ),
        ] {
            let budget = CallBudget::new(1);
            let mut sink = ModuleRequestConstruction::new(
                SinkLimits::new(1024, 1),
                &budget,
                &ExactDestination,
            );
            assert_eq!(
                provider.make_requests(&input, REMAINING, &mut sink.as_sink()),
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
                expected
            );
        }
    }

    #[test]
    fn closed_program_checks_domain_context_and_remaining_independently() {
        let provider = provider(EnrichmentRequest::Expect {
            site_domain: Some(String::from("publisher.example")),
            content_context: Some(ContentContext::Text),
            remaining: REMAINING,
        });
        for (input, remaining, expected) in [
            (facts(), REMAINING, Ok(())),
            (
                ContextualFacts {
                    site_domain: Some("other.example"),
                    ..facts()
                },
                REMAINING,
                Err(ModuleError::InvalidInput),
            ),
            (
                ContextualFacts {
                    content_context: Some(ContentContext::Video),
                    ..facts()
                },
                REMAINING,
                Err(ModuleError::InvalidInput),
            ),
            (
                facts(),
                Duration::from_millis(18),
                Err(ModuleError::InvalidInput),
            ),
        ] {
            let budget = CallBudget::new(1);
            let mut sink = ModuleRequestConstruction::new(
                SinkLimits::new(1024, 1),
                &budget,
                &ExactDestination,
            );
            assert_eq!(
                provider.make_requests(&input, remaining, &mut sink.as_sink()),
                expected
            );
            let outcome = sink.into_outcome();
            assert_eq!(outcome.accepted.len(), usize::from(expected.is_ok()));
            assert!(outcome.errors.is_empty());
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
                provider(EnrichmentRequest::Fail(error)).make_requests(
                    &facts(),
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
        provider(EnrichmentRequest::Send)
            .make_requests(&facts(), REMAINING, &mut sink.as_sink())
            .unwrap();
        assert_eq!(sink.accepted_count(), 1);
        assert_eq!(
            provider(EnrichmentRequest::SendThenFail(
                ModuleError::InvalidResponse
            ))
            .make_requests(&facts(), REMAINING, &mut sink.as_sink()),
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
                "https://recipient.example.test/patch?route=two",
                OutboundBuildError::EndpointRejected {
                    reason: EndpointRejectReason::AuthorityMismatch,
                },
            ),
        ] {
            let settings = FakeEnrichmentSettingsView {
                endpoint: Some(endpoint),
                forbid_construction: false,
            };
            let provider = create_enrichment(Some(&settings));
            let budget = CallBudget::new(calls);
            let mut sink =
                ModuleRequestConstruction::new(SinkLimits::new(cap, 1), &budget, &ExactDestination);
            assert_eq!(
                provider.make_requests(&facts(), REMAINING, &mut sink.as_sink()),
                Err(ModuleError::ConstructionFailed)
            );
            let outcome = sink.into_outcome();
            assert!(outcome.accepted.is_empty());
            assert_eq!(outcome.errors, [expected]);
            assert_eq!(budget.remaining(), calls);
        }
    }
}
