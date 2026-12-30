//! Select contextual facts and validate the whole proposal before mutation.

use crate::context::RequestConstructionLimits;
use auctioneer_openrtb::types::bid_request::BidRequest;
use auctioneer_openrtb::types::inventory::Site;
use auctioneer_provider::enrichment::{ContentContext, ContextualFacts, ContextualPatch};
use auctioneer_runtime::json_preflight::{MAX_CONSTRUCTION_DEPTH, preflight};
use auctioneer_runtime::serialized_json_bytes;
use serde::Serialize;
use serde_json::{Map, Value};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ContextualError {
    Malformed,
    NoSite,
    Construction,
}

pub(super) fn facts(request: &BidRequest) -> Result<ContextualFacts<'_>, ContextualError> {
    let Some(site) = request.site.as_ref() else {
        return Ok(ContextualFacts {
            site_domain: None,
            content_context: None,
        });
    };
    Ok(ContextualFacts {
        site_domain: site.domain.as_deref(),
        content_context: existing_context(publisher_content(site)?)?,
    })
}

fn publisher_content(site: &Site) -> Result<Option<&Map<String, Value>>, ContextualError> {
    site.other
        .get("content")
        .map(|value| value.as_object().ok_or(ContextualError::Malformed))
        .transpose()
}

fn existing_context(
    content: Option<&Map<String, Value>>,
) -> Result<Option<ContentContext>, ContextualError> {
    content
        .and_then(|object| object.get("context"))
        .map(|value| {
            let code = value.as_i64().ok_or(ContextualError::Malformed)?;
            ContentContext::try_from(code).map_err(|_error| ContextualError::Malformed)
        })
        .transpose()
}

#[derive(Serialize)]
struct ContentMember {
    context: ContentContext,
}

fn member_bytes<T: Serialize>(
    key: &str,
    value: &T,
    has_members: bool,
) -> Result<u64, ContextualError> {
    let key_bytes = serialized_json_bytes(key).map_err(|_error| ContextualError::Construction)?;
    let value_bytes =
        serialized_json_bytes(value).map_err(|_error| ContextualError::Construction)?;
    // Quoted key and value are measured; only colon and an optional comma remain.
    key_bytes
        .checked_add(1)
        .and_then(|bytes| bytes.checked_add(value_bytes))
        .and_then(|bytes| bytes.checked_add(u64::from(has_members)))
        .ok_or(ContextualError::Construction)
}

fn ensure_growth(
    request: &BidRequest,
    limits: RequestConstructionLimits,
    added_nodes: u64,
    added_bytes: u64,
) -> Result<(), ContextualError> {
    // The flat integer fill creates no container deeper than root/site/content.
    // Inspect the entire original tree, including opaque siblings, at the existing cap.
    let stats = preflight(request, limits.max_nodes, MAX_CONSTRUCTION_DEPTH)
        .map_err(|_error| ContextualError::Construction)?;
    let nodes = stats
        .nodes
        .checked_add(added_nodes)
        .ok_or(ContextualError::Construction)?;
    let bytes = serialized_json_bytes(request)
        .map_err(|_error| ContextualError::Construction)?
        .checked_add(added_bytes)
        .ok_or(ContextualError::Construction)?;
    if nodes > limits.max_nodes || bytes > limits.max_serialized_bytes {
        return Err(ContextualError::Construction);
    }
    Ok(())
}

pub(super) fn apply(
    request: &mut BidRequest,
    patch: ContextualPatch,
    limits: RequestConstructionLimits,
) -> Result<(), ContextualError> {
    let Some(context) = patch.site_content_context else {
        return Ok(());
    };
    let site = request.site.as_ref().ok_or(ContextualError::NoSite)?;
    let fields = publisher_content(site)?;
    if let Some(existing) = existing_context(fields)? {
        if existing != context {
            return Err(ContextualError::Malformed);
        }
        return ensure_growth(request, limits, 0, 0);
    }
    let (added_nodes, added_bytes) = if let Some(object) = fields {
        // Existing content adds only the context key and integer value.
        (2, member_bytes("context", &context, !object.is_empty())?)
    } else {
        let site_bytes =
            serialized_json_bytes(site).map_err(|_error| ContextualError::Construction)?;
        // New content adds its key/object plus the context key/integer.
        (
            4,
            member_bytes("content", &ContentMember { context }, site_bytes != 2)?,
        )
    };
    ensure_growth(request, limits, added_nodes, added_bytes)?;

    // No mutation or allocation precedes whole-proposal admission. There is
    // no callback/await between that check and this single field insertion.
    let destination = request.site.as_mut().ok_or(ContextualError::NoSite)?;
    match destination.other.get_mut("content") {
        Some(Value::Object(object)) => {
            object.insert("context".into(), Value::from(i64::from(context)));
        }
        Some(_) => return Err(ContextualError::Malformed),
        None => {
            let mut object = Map::new();
            object.insert("context".into(), Value::from(i64::from(context)));
            destination
                .other
                .insert("content".into(), Value::Object(object));
        }
    }
    Ok(())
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
    use auctioneer_runtime::json_preflight::{PreflightError, preflight};
    use serde_json::{Value, json};

    fn with_site(site: Value) -> BidRequest {
        let mut wire = json!({"id":"auction"});
        wire["site"] = site;
        serde_json::from_value(wire).unwrap()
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

    fn at_depth(depth: u32) -> BidRequest {
        let mut nested = json!(0_i64);
        for _ in 1..depth {
            nested = Value::Array(vec![nested]);
        }
        let mut request = with_site(json!({}));
        request.other.insert("fake_depth".into(), nested);
        request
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
            let inventory_request: BidRequest = serde_json::from_value(wire).unwrap();
            let inventory_facts = facts(&inventory_request).unwrap();
            assert_eq!(inventory_facts.site_domain, None);
            assert_eq!(inventory_facts.content_context, None);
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
            json!({"domain":"site.example"}),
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

    #[test]
    fn contextual_fill_preserves_an_independent_depth_128_sibling() {
        let mut request = at_depth(128);
        assert_eq!(preflight(&request, u64::MAX, 128).unwrap().max_depth, 128);
        assert!(
            request
                .site
                .as_ref()
                .unwrap()
                .other
                .get("content")
                .is_none()
        );
        let original = serde_json::to_vec(&request.other).unwrap();
        assert_eq!(
            apply(&mut request, proposal(ContentContext::Video), limits()),
            Ok(())
        );
        assert_eq!(preflight(&request, u64::MAX, 128).unwrap().max_depth, 128);
        assert_eq!(serde_json::to_vec(&request.other).unwrap(), original);
        assert_eq!(request.id, "auction");
        assert_eq!(
            request.site.as_ref().unwrap().other["content"],
            json!({"context":1_i64})
        );
    }

    #[test]
    fn contextual_fill_refuses_an_already_overdeep_129_input_unchanged() {
        let request = at_depth(129);
        assert_eq!(preflight(&request, u64::MAX, 129).unwrap().max_depth, 129);
        assert_eq!(
            preflight(&request, u64::MAX, 128),
            Err(PreflightError::Depth)
        );
        assert!(
            request
                .site
                .as_ref()
                .unwrap()
                .other
                .get("content")
                .is_none()
        );
        assert_refused_unchanged(request, limits(), ContextualError::Construction);
    }
}
