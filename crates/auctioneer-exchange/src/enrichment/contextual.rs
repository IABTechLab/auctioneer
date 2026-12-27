//! Select contextual facts and validate the whole proposal before mutation.

use crate::context::RequestConstructionLimits;
use auctioneer_openrtb::types::bid_request::BidRequest;
use auctioneer_provider::enrichment::{ContextualFacts, ContextualPatch};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ContextualError {
    Malformed,
    NoSite,
    Construction,
}

fn facts(request: &BidRequest) -> Result<ContextualFacts<'_>, ContextualError> {
    let _: &BidRequest = request;
    Err(ContextualError::Malformed)
}

fn apply(
    request: &mut BidRequest,
    patch: ContextualPatch,
    limits: RequestConstructionLimits,
) -> Result<(), ContextualError> {
    let _: (&mut BidRequest, ContextualPatch, RequestConstructionLimits) = (request, patch, limits);
    Err(ContextualError::Malformed)
}

#[cfg(test)]
mod tests {
    use super::{ContextualError, apply, facts};
    use crate::context::RequestConstructionLimits;
    use auctioneer_openrtb::{
        prepare::{PrepareLimits, prepare},
        request_headers::RequestHeaders,
        types::bid_request::BidRequest,
    };
    use auctioneer_provider::enrichment::{ContentContext, ContextualPatch};
    use serde_json::{Value, json};

    fn with_site(site: Value) -> BidRequest {
        serde_json::from_value(json!({"id":"auction", "site":site})).unwrap()
    }

    fn limits() -> RequestConstructionLimits {
        RequestConstructionLimits {
            max_nodes: u64::MAX,
            max_serialized_bytes: u64::MAX,
            reusable_scratch_bytes: 0,
            retained_per_scope_bytes: 0,
        }
    }

    fn proposal(context: ContentContext) -> ContextualPatch {
        ContextualPatch {
            site_content_context: Some(context),
        }
    }

    fn assert_refused_unchanged(
        mut request: BidRequest,
        bounds: RequestConstructionLimits,
        expected: ContextualError,
    ) {
        let before = serde_json::to_vec(&request).unwrap();
        assert_eq!(
            apply(&mut request, proposal(ContentContext::Video), bounds),
            Err(expected)
        );
        assert_eq!(serde_json::to_vec(&request).unwrap(), before);
    }

    #[test]
    fn contextual_projection_borrows_only_normalized_domain_and_closed_context() {
        for (code, expected) in [
            (1_i64, ContentContext::Video),
            (2_i64, ContentContext::Game),
            (3_i64, ContentContext::Music),
            (4_i64, ContentContext::Application),
            (5_i64, ContentContext::Text),
            (6_i64, ContentContext::Other),
            (7_i64, ContentContext::Unknown),
        ] {
            let request = with_site(json!({
                "domain":"site.example", "page":"https://page.example/private?q=secret",
                "publisher":{"domain":"publisher.example"},
                "content":{"context":code, "title":"publisher title"}
            }));
            let actual = facts(&request).unwrap();
            let original = request.site.as_ref().unwrap().domain.as_ref().unwrap();
            assert_eq!(actual.site_domain, Some("site.example"));
            assert_eq!(actual.site_domain.unwrap().as_ptr(), original.as_ptr());
            assert_eq!(actual.content_context, Some(expected));
        }
    }

    #[test]
    fn contextual_projection_does_not_invent_domain_from_page_or_publisher() {
        let request = with_site(json!({
            "page":"https://page.example/private", "publisher":{"domain":"publisher.example"}
        }));
        let actual = facts(&request).unwrap();
        assert_eq!(actual.site_domain, None);
        assert_eq!(actual.content_context, None);
        for inventory in [json!({"app":{}}), json!({"dooh":{}})] {
            let mut wire = json!({"id":"auction"});
            wire.as_object_mut()
                .unwrap()
                .extend(inventory.as_object().unwrap().clone());
            let request: BidRequest = serde_json::from_value(wire).unwrap();
            let actual = facts(&request).unwrap();
            assert_eq!(actual.site_domain, None);
            assert_eq!(actual.content_context, None);
        }
    }

    #[test]
    fn contextual_projection_uses_existing_normalization_precedence() {
        for (site, referer, expected) in [
            (
                json!({"domain":"explicit.example", "page":"https://page.example/p"}),
                Some("https://referer.example/p"),
                "explicit.example",
            ),
            (
                json!({"page":"https://page.example/p"}),
                Some("https://referer.example/p"),
                "referer.example",
            ),
            (
                json!({"page":"https://page.example/p"}),
                None,
                "page.example",
            ),
        ] {
            let request = serde_json::from_value(json!({
                "id":"auction", "site":site,
                "imp":[{"id":"imp", "banner":{"w":300_i32,"h":250_i32}}]
            }))
            .unwrap();
            let normalized = prepare(
                request,
                &RequestHeaders {
                    referer,
                    ..Default::default()
                },
                &PrepareLimits::default(),
            )
            .unwrap()
            .into_inner();
            assert_eq!(facts(&normalized).unwrap().site_domain, Some(expected));
        }
    }

    #[test]
    fn contextual_projection_refuses_null_or_malformed_publisher_content() {
        for content in [
            json!(null),
            json!([]),
            json!(false),
            json!("opaque"),
            json!(1_i64),
            json!({"context":null}),
            json!({"context":"1"}),
            json!({"context":1.0_f64}),
            json!({"context":0_i64}),
            json!({"context":8_i64}),
            json!({"context":u64::MAX}),
        ] {
            let request = with_site(json!({"domain":"site.example", "content":content}));
            assert_eq!(facts(&request).err(), Some(ContextualError::Malformed));
        }
    }

    #[test]
    fn contextual_fill_creates_only_missing_context_and_preserves_identity() {
        for (context, code) in [
            (ContentContext::Video, 1_i64),
            (ContentContext::Game, 2_i64),
            (ContentContext::Music, 3_i64),
            (ContentContext::Application, 4_i64),
            (ContentContext::Text, 5_i64),
            (ContentContext::Other, 6_i64),
            (ContentContext::Unknown, 7_i64),
        ] {
            let before = json!({"id":"auction", "site":{"domain":"site.example"},
                "imp":[{"id":"imp", "ext":{"tid":"original-tid"}}],
                "user":{"buyeruid":"original-id"}, "tmax":90_i64});
            let mut request: BidRequest = serde_json::from_value(before.clone()).unwrap();
            let mut expected = before;
            expected["site"]["content"] = json!({"context":code});
            assert_eq!(apply(&mut request, proposal(context), limits()), Ok(()));
            assert_eq!(serde_json::to_value(&request).unwrap(), expected);
        }
    }

    #[test]
    fn contextual_fill_preserves_content_siblings_and_is_idempotent() {
        for site in [
            json!({}),
            json!({"content":{}}),
            json!({"content":{"title":"publisher title", "ext":{"untouched":true}}}),
        ] {
            let mut request = with_site(site.clone());
            let mut expected = site;
            if expected.get("content").is_none() {
                expected["content"] = json!({});
            }
            expected["content"]["context"] = json!(1_i64);
            assert_eq!(
                apply(&mut request, proposal(ContentContext::Video), limits()),
                Ok(())
            );
            assert_eq!(
                serde_json::to_value(&request).unwrap(),
                json!({"id":"auction", "site":expected})
            );
            let once = serde_json::to_vec(&request).unwrap();
            assert_eq!(
                apply(&mut request, proposal(ContentContext::Video), limits()),
                Ok(())
            );
            assert_eq!(serde_json::to_vec(&request).unwrap(), once);
        }
    }

    #[test]
    fn contextual_fill_refuses_publisher_conflicts_without_any_mutation() {
        for content in [
            json!(null),
            json!([]),
            json!(false),
            json!("opaque"),
            json!({"context":null}),
            json!({"context":"1"}),
            json!({"context":1.0_f64}),
            json!({"context":0_i64}),
            json!({"context":2_i64, "title":"publisher title"}),
        ] {
            assert_refused_unchanged(
                with_site(json!({"content":content})),
                limits(),
                ContextualError::Malformed,
            );
        }
    }

    #[test]
    fn contextual_none_is_an_exact_noop_even_for_opaque_inventory() {
        for wire in [
            json!({"id":"auction", "site":{"content":null}}),
            json!({"id":"auction", "app":{}}),
            json!({"id":"auction", "dooh":{}}),
        ] {
            let mut request: BidRequest = serde_json::from_value(wire).unwrap();
            let before = serde_json::to_vec(&request).unwrap();
            assert_eq!(
                apply(&mut request, ContextualPatch::default(), limits()),
                Ok(())
            );
            assert_eq!(serde_json::to_vec(&request).unwrap(), before);
        }
    }

    #[test]
    fn contextual_fill_never_creates_site_on_app_or_dooh() {
        for wire in [
            json!({"id":"auction", "app":{}}),
            json!({"id":"auction", "dooh":{}}),
        ] {
            assert_refused_unchanged(
                serde_json::from_value(wire).unwrap(),
                limits(),
                ContextualError::NoSite,
            );
        }
    }

    #[test]
    fn contextual_fill_checks_node_boundary_before_commit() {
        for site in [json!({}), json!({"content":{}})] {
            let request = with_site(site);
            let bounds = RequestConstructionLimits {
                max_nodes: 8,
                ..limits()
            };
            bounds
                .ensure(&request)
                .expect("baseline fits independently");
            assert_refused_unchanged(request.clone(), bounds, ContextualError::Construction);
            let mut accepted = request;
            assert_eq!(
                apply(
                    &mut accepted,
                    proposal(ContentContext::Video),
                    RequestConstructionLimits {
                        max_nodes: 9,
                        ..bounds
                    }
                ),
                Ok(())
            );
            assert_eq!(
                serde_json::to_value(&accepted).unwrap(),
                json!({
                    "id":"auction", "site":{"content":{"context":1_i64}}
                })
            );
        }
    }

    #[test]
    fn contextual_fill_checks_exact_serialized_byte_boundary_before_commit() {
        for site in [
            json!({}),
            json!({"content":{}}),
            json!({"name":"escaped\n\"", "content":{"title":"\u{96ea}"}}),
        ] {
            let request = with_site(site.clone());
            let mut expected = json!({"id":"auction", "site":site});
            if expected["site"].get("content").is_none() {
                expected["site"]["content"] = json!({});
            }
            expected["site"]["content"]["context"] = json!(1_i64);
            let exact = u64::try_from(serde_json::to_vec(&expected).unwrap().len()).unwrap();
            let bounds = RequestConstructionLimits {
                max_serialized_bytes: exact - 1,
                ..limits()
            };
            bounds
                .ensure(&request)
                .expect("baseline fits independently");
            assert_refused_unchanged(request.clone(), bounds, ContextualError::Construction);
            let mut accepted = request;
            assert_eq!(
                apply(
                    &mut accepted,
                    proposal(ContentContext::Video),
                    RequestConstructionLimits {
                        max_serialized_bytes: exact,
                        ..bounds
                    }
                ),
                Ok(())
            );
            assert_eq!(serde_json::to_value(&accepted).unwrap(), expected);
        }
    }

    #[test]
    fn contextual_provider_order_never_overwrites_an_earlier_fill() {
        let mut request = with_site(json!({}));
        assert_eq!(
            apply(&mut request, proposal(ContentContext::Game), limits()),
            Ok(())
        );
        let first = serde_json::to_vec(&request).unwrap();
        assert_eq!(
            apply(&mut request, proposal(ContentContext::Video), limits()),
            Err(ContextualError::Malformed)
        );
        assert_eq!(serde_json::to_vec(&request).unwrap(), first);
        assert_eq!(
            facts(&request).unwrap().content_context,
            Some(ContentContext::Game)
        );
    }
}
