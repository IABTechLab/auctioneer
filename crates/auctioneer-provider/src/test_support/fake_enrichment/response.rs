//! Sealed decoding controls; the fixture encodes a context code in the DTO id.

use super::{EnrichmentResponse, FakeEnrichment, FakeEnrichmentProgram};
use crate::BidderHttpResponse;
use crate::enrichment::{ContentContext, ContextualPatch};
use crate::module_contract::ModuleError;
use std::time::Duration;

pub(super) fn make_patch(
    provider: &FakeEnrichment<'_>,
    response: &BidderHttpResponse,
    remaining: Duration,
) -> Result<ContextualPatch, ModuleError> {
    let FakeEnrichmentProgram::Run {
        response: program, ..
    } = &provider.program
    else {
        return Err(ModuleError::Unsupported);
    };
    match program {
        EnrichmentResponse::Fail(error) => return Err(*error),
        EnrichmentResponse::Decode {
            remaining: Some(expected),
        } if *expected != remaining => {
            return Err(ModuleError::InvalidInput);
        }
        EnrichmentResponse::Decode { .. } | EnrichmentResponse::Patch(_) => {}
    }
    if !(200..300).contains(&response.status()) {
        return Err(ModuleError::InvalidResponse);
    }
    let decoded = response
        .parse_bid_response()
        .map_err(|_errors| ModuleError::InvalidResponse)?;
    let code = decoded
        .id
        .parse::<i64>()
        .map_err(|_error| ModuleError::InvalidResponse)?;
    let context = ContentContext::try_from(code).map_err(|_error| ModuleError::InvalidResponse)?;
    match program {
        EnrichmentResponse::Decode { .. } => Ok(ContextualPatch {
            site_content_context: Some(context),
        }),
        EnrichmentResponse::Patch(patch) => Ok(*patch),
        EnrichmentResponse::Fail(error) => Err(*error),
    }
}

#[cfg(test)]
mod tests {
    use super::super::{
        EnrichmentRequest, EnrichmentResponse, FakeEnrichmentProgram, FakeEnrichmentSettingsView,
        create_enrichment_with_program,
    };
    use crate::enrichment::{ContentContext, ContextualPatch, EnrichmentProvider};
    use crate::module_contract::ModuleError;
    use crate::{BidderErrorKind, BidderHttpResponse};
    use serde_json::json;
    use std::time::Duration;

    const REMAINING: Duration = Duration::from_millis(7);

    fn provider(response: EnrichmentResponse) -> Box<dyn EnrichmentProvider> {
        create_enrichment_with_program(
            FakeEnrichmentSettingsView {
                endpoint: Some("https://recipient.example.test/patch"),
                forbid_construction: false,
            },
            FakeEnrichmentProgram::Run {
                request: EnrichmentRequest::Fail(ModuleError::ConstructionFailed),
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
    fn sealed_context_codes_produce_each_nonempty_approved_patch_once() {
        let provider = provider(EnrichmentResponse::Decode { remaining: None });
        for (code, context) in [
            ("1", ContentContext::Video),
            ("2", ContentContext::Game),
            ("3", ContentContext::Music),
            ("4", ContentContext::Application),
            ("5", ContentContext::Text),
            ("6", ContentContext::Other),
            ("7", ContentContext::Unknown),
        ] {
            let response = response(200, code, 16);
            assert_eq!(
                provider.make_patch(&response, REMAINING),
                Ok(ContextualPatch {
                    site_content_context: Some(context)
                })
            );
            assert_eq!(
                provider.make_patch(&response, REMAINING),
                Err(ModuleError::InvalidResponse)
            );
            assert!(matches!(
                response.parse_bid_response().unwrap_err().as_slice(),
                [error] if error.kind == BidderErrorKind::ResponseParse
            ));
        }
    }

    #[test]
    fn explicit_typed_patch_selection_still_spends_the_decode_seal() {
        for patch in [
            ContextualPatch {
                site_content_context: Some(ContentContext::Game),
            },
            ContextualPatch {
                site_content_context: None,
            },
        ] {
            let provider = provider(EnrichmentResponse::Patch(patch));
            let response = response(200, "5", 16);
            assert_eq!(provider.make_patch(&response, REMAINING), Ok(patch));
            assert_eq!(
                provider.make_patch(&response, REMAINING),
                Err(ModuleError::InvalidResponse)
            );
        }
    }

    #[test]
    fn remaining_allowance_is_checked_independently_of_decode_success() {
        let provider = provider(EnrichmentResponse::Decode {
            remaining: Some(REMAINING),
        });
        assert_eq!(
            provider.make_patch(&response(200, "5", 16), REMAINING),
            Ok(ContextualPatch {
                site_content_context: Some(ContentContext::Text)
            })
        );
        assert_eq!(
            provider.make_patch(&response(200, "5", 16), Duration::from_millis(8)),
            Err(ModuleError::InvalidInput)
        );
        assert_eq!(
            provider.make_patch(&response(200, "0", 16), REMAINING),
            Err(ModuleError::InvalidResponse)
        );
    }

    #[test]
    fn node_refusal_cannot_be_retried_with_a_wider_attachment() {
        let provider = provider(EnrichmentResponse::Decode { remaining: None });
        for nodes in [0, 1] {
            let response = response(200, "5", nodes);
            assert_eq!(
                provider.make_patch(&response, REMAINING),
                Err(ModuleError::InvalidResponse)
            );
            let widened = response.within_node_budget(16);
            assert_eq!(
                provider.make_patch(&widened, REMAINING),
                Err(ModuleError::InvalidResponse)
            );
            assert_eq!(widened.max_parsed_nodes(), nodes);
        }
    }

    #[test]
    fn status_syntax_type_and_context_failures_are_fixed_and_independent() {
        let provider = provider(EnrichmentResponse::Decode { remaining: None });
        for response in [
            response(500, "5", 16),
            response(200, "0", 16),
            response(200, "8", 16),
            response(200, "canary", 16),
            BidderHttpResponse::new(
                200,
                vec![],
                serde_json::to_vec(&json!({"id": 5_i64})).unwrap(),
            )
            .within_node_budget(16),
            BidderHttpResponse::new(200, vec![], b"{".to_vec()).within_node_budget(16),
        ] {
            assert_eq!(
                provider.make_patch(&response, REMAINING),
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
                provider(EnrichmentResponse::Fail(error))
                    .make_patch(&response(200, "5", 16), REMAINING),
                Err(error)
            );
        }
    }
}
