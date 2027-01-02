//! Sealed status controls; the fixture's DTO id must acknowledge delivery.

use super::{AnalyticsResponse, FakeAnalytics, FakeAnalyticsProgram};
use crate::BidderHttpResponse;
use crate::module_contract::ModuleError;
use std::time::Duration;

pub(super) fn read_status(
    provider: &FakeAnalytics<'_>,
    response: &BidderHttpResponse,
    remaining: Duration,
) -> Result<(), ModuleError> {
    let FakeAnalyticsProgram::Run {
        response: program, ..
    } = &provider.program
    else {
        return Err(ModuleError::Unsupported);
    };
    match program {
        AnalyticsResponse::Fail(error) => return Err(*error),
        AnalyticsResponse::Decode {
            remaining: Some(expected),
        } if *expected != remaining => {
            return Err(ModuleError::InvalidInput);
        }
        AnalyticsResponse::Decode { .. } => {}
    }
    if !(200..300).contains(&response.status()) {
        return Err(ModuleError::InvalidResponse);
    }
    let decoded = response
        .parse_bid_response()
        .map_err(|_errors| ModuleError::InvalidResponse)?;
    if decoded.id != "delivered" {
        return Err(ModuleError::InvalidResponse);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::{
        AnalyticsRequest, AnalyticsResponse, FakeAnalyticsProgram, FakeAnalyticsSettingsView,
        create_analytics_with_program,
    };
    use crate::analytics::AnalyticsProvider;
    use crate::module_contract::ModuleError;
    use crate::{BidderErrorKind, BidderHttpResponse};
    use serde_json::json;
    use std::time::Duration;

    const REMAINING: Duration = Duration::from_millis(7);

    fn provider(response: AnalyticsResponse) -> Box<dyn AnalyticsProvider> {
        create_analytics_with_program(
            FakeAnalyticsSettingsView {
                endpoint: Some("https://recipient.example.test/report"),
                forbid_construction: false,
            },
            FakeAnalyticsProgram::Run {
                request: AnalyticsRequest::Fail(ModuleError::ConstructionFailed),
                response,
            },
        )
    }

    fn response(status: u16, id: &str, nodes: u32) -> BidderHttpResponse {
        BidderHttpResponse::new(
            status,
            vec![],
            serde_json::to_vec(&json!({"id": id})).unwrap(),
        )
        .within_node_budget(nodes)
    }

    #[test]
    fn sealed_acknowledgement_produces_a_real_status_and_spends_the_receipt() {
        let provider = provider(AnalyticsResponse::Decode { remaining: None });
        let response = response(200, "delivered", 16);
        assert_eq!(provider.read_status(&response, REMAINING), Ok(()));
        assert_eq!(
            provider.read_status(&response, REMAINING),
            Err(ModuleError::InvalidResponse)
        );
        assert!(matches!(
            response.parse_bid_response().unwrap_err().as_slice(),
            [error] if error.kind == BidderErrorKind::ResponseParse
        ));
    }

    #[test]
    fn remaining_allowance_is_checked_independently_of_decode_success() {
        let provider = provider(AnalyticsResponse::Decode {
            remaining: Some(REMAINING),
        });
        assert_eq!(
            provider.read_status(&response(200, "delivered", 16), REMAINING),
            Ok(())
        );
        assert_eq!(
            provider.read_status(&response(200, "delivered", 16), Duration::from_millis(8)),
            Err(ModuleError::InvalidInput)
        );
        assert_eq!(
            provider.read_status(&response(200, "rejected", 16), REMAINING),
            Err(ModuleError::InvalidResponse)
        );
    }

    #[test]
    fn node_refusal_cannot_be_retried_with_a_wider_attachment() {
        let provider = provider(AnalyticsResponse::Decode { remaining: None });
        for nodes in [0, 1] {
            let response = response(200, "delivered", nodes);
            assert_eq!(
                provider.read_status(&response, REMAINING),
                Err(ModuleError::InvalidResponse)
            );
            let widened = response.within_node_budget(16);
            assert_eq!(
                provider.read_status(&widened, REMAINING),
                Err(ModuleError::InvalidResponse)
            );
            assert_eq!(widened.max_parsed_nodes(), nodes);
        }
    }

    #[test]
    fn status_syntax_type_and_acknowledgement_failures_are_fixed_and_independent() {
        let provider = provider(AnalyticsResponse::Decode { remaining: None });
        for response in [
            response(500, "delivered", 16),
            response(200, "rejected", 16),
            response(200, "canary", 16),
            BidderHttpResponse::new(
                200,
                vec![],
                serde_json::to_vec(&json!({"id": true})).unwrap(),
            )
            .within_node_budget(16),
            BidderHttpResponse::new(200, vec![], b"{".to_vec()).within_node_budget(16),
        ] {
            assert_eq!(
                provider.read_status(&response, REMAINING),
                Err(ModuleError::InvalidResponse)
            );
        }
    }

    #[test]
    fn explicit_response_errors_survive_independent_request_failure_programs() {
        for error in [
            ModuleError::InvalidInput,
            ModuleError::InvalidResponse,
            ModuleError::ConstructionFailed,
        ] {
            assert_eq!(
                provider(AnalyticsResponse::Fail(error))
                    .read_status(&response(200, "delivered", 16), REMAINING),
                Err(error)
            );
        }
    }
}
