//! Canonical blocking facts borrow payloads into caller-funded reference slots.

use super::blocking::{category_taxonomy, string_array};
use auctioneer_openrtb::types::bid_request::BidRequest;
use auctioneer_provider::general::{GeneralError, MalformedBlockingField, RootBlocks};

/// Backing storage is supplied and funded before constructing a stage view.
/// Filling it must never reserve, grow, or copy any string payload.
pub(super) struct RootBacking<'request> {
    pub advertiser_domains: Vec<&'request str>,
    pub app_bundles: Vec<&'request str>,
    pub categories: Vec<&'request str>,
}

pub(super) fn root_blocks<'request, 'view>(
    request: &'request BidRequest,
    backing: &'view mut RootBacking<'request>,
) -> Result<RootBlocks<'view>, GeneralError>
where
    'request: 'view,
{
    backing.advertiser_domains.clear();
    backing.app_bundles.clear();
    backing.categories.clear();
    let domains = string_array(&request.other, "badv").map_err(|_error| MalformedBlockingField);
    let bundles = string_array(&request.other, "bapp").map_err(|_error| MalformedBlockingField);
    let categories = string_array(&request.other, "bcat").map_err(|_error| MalformedBlockingField);
    let taxonomy = category_taxonomy(&request.other).map_err(|_error| MalformedBlockingField);
    if [
        (
            domains.ok().flatten().map_or(0, Vec::len),
            backing.advertiser_domains.capacity(),
        ),
        (
            bundles.ok().flatten().map_or(0, Vec::len),
            backing.app_bundles.capacity(),
        ),
        (
            categories.ok().flatten().map_or(0, Vec::len),
            backing.categories.capacity(),
        ),
    ]
    .iter()
    .any(|(needed, capacity)| needed > capacity)
    {
        return Err(GeneralError::CapacityUnavailable);
    }
    // Validation and all capacity checks precede filling any reference slots.
    for (source_values, destination) in [
        (domains, &mut backing.advertiser_domains),
        (bundles, &mut backing.app_bundles),
        (categories, &mut backing.categories),
    ] {
        if let Ok(Some(values)) = source_values {
            for value in values {
                if let Some(text) = value.as_str() {
                    destination.push(text);
                }
            }
        }
    }
    Ok(RootBlocks {
        advertiser_domains: domains
            .map(|values| values.map(|_values| backing.advertiser_domains.as_slice())),
        app_bundles: bundles.map(|values| values.map(|_values| backing.app_bundles.as_slice())),
        categories: categories.map(|values| values.map(|_values| backing.categories.as_slice())),
        taxonomy,
    })
}

#[cfg(any(test, feature = "test-support"))]
pub(super) const fn layouts() -> [super::LayoutRow; 1] {
    [super::layout::<RootBacking<'static>>("RootBacking")]
}

#[cfg(test)]
mod tests {
    use super::{RootBacking, root_blocks};
    use auctioneer_openrtb::types::bid_request::BidRequest;
    use auctioneer_provider::general::{GeneralError, MalformedBlockingField, RootBlocks};
    use serde_json::{Value, json};
    use std::ptr;

    fn request(fields: Value) -> BidRequest {
        let mut document = json!({
            "id": "fake_root_request", "imp": [],
            "ext": {"badv": ["fake_shadow_domain"], "bapp": ["fake_shadow_app"],
                "bcat": ["fake_shadow_category"], "cattax": 9_i64},
            "user": {"id": "fake_protected_user", "keywords": "fake_protected_keywords"}
        });
        let Value::Object(added_fields) = fields else {
            panic!("root fixture fields must be an object");
        };
        document.as_object_mut().unwrap().extend(added_fields);
        serde_json::from_value(document).expect("canonical typed root fixture")
    }

    fn backing<'request>(capacities: [usize; 3]) -> RootBacking<'request> {
        RootBacking {
            advertiser_domains: Vec::with_capacity(capacities[0]),
            app_bundles: Vec::with_capacity(capacities[1]),
            categories: Vec::with_capacity(capacities[2]),
        }
    }

    fn allocation_shape<'request>(
        storage: &RootBacking<'request>,
    ) -> [(usize, *const &'request str); 3] {
        [
            (
                storage.advertiser_domains.capacity(),
                storage.advertiser_domains.as_ptr(),
            ),
            (storage.app_bundles.capacity(), storage.app_bundles.as_ptr()),
            (storage.categories.capacity(), storage.categories.as_ptr()),
        ]
    }

    fn assert_empty(storage: &RootBacking<'_>) {
        assert!(storage.advertiser_domains.is_empty());
        assert!(storage.app_bundles.is_empty());
        assert!(storage.categories.is_empty());
    }

    fn assert_borrowed(actual: &[&str], source_array: &Value) {
        let original = source_array.as_array().unwrap();
        assert_eq!(actual.len(), original.len());
        for (value, source_value) in actual.iter().zip(original) {
            let source_text = source_value.as_str().unwrap();
            assert!(ptr::eq(value.as_ptr(), source_text.as_ptr()));
            assert_eq!(value.len(), source_text.len());
        }
    }

    fn assert_absent_facts(facts: &RootBlocks<'_>) {
        assert_eq!(facts.advertiser_domains.unwrap(), None);
        assert_eq!(facts.app_bundles.unwrap(), None);
        assert_eq!(facts.categories.unwrap(), None);
        assert_eq!(facts.taxonomy.unwrap(), None);
    }

    fn assert_empty_facts(facts: &RootBlocks<'_>) {
        assert_eq!(facts.advertiser_domains.unwrap(), Some([].as_slice()));
        assert_eq!(facts.app_bundles.unwrap(), Some([].as_slice()));
        assert_eq!(facts.categories.unwrap(), Some([].as_slice()));
        assert_eq!(facts.taxonomy.unwrap(), None);
    }

    fn assert_populated_facts(facts: &RootBlocks<'_>, populated: &BidRequest) {
        let domains = facts.advertiser_domains.unwrap().unwrap();
        assert_eq!(domains, ["fake_first.example", "fake_second.example"]);
        assert_eq!(facts.app_bundles.unwrap(), Some(["fake_app"].as_slice()));
        assert_eq!(
            facts.categories.unwrap(),
            Some(["fake_caf\u{e9}"].as_slice())
        );
        assert_eq!(facts.taxonomy.unwrap(), Some(3));
        assert_eq!(domains.len(), 2);
        for (field, values) in [
            ("badv", domains),
            ("bapp", facts.app_bundles.unwrap().unwrap()),
            ("bcat", facts.categories.unwrap().unwrap()),
        ] {
            assert_borrowed(values, &populated.other[field]);
        }
    }

    fn assert_capacity_neighbor(facts: &RootBlocks<'_>) {
        assert_eq!(
            facts.advertiser_domains.unwrap(),
            Some(["fake_domain.example"].as_slice())
        );
        assert_eq!(facts.app_bundles.unwrap(), Some(["fake_app"].as_slice()));
        assert_eq!(
            facts.categories.unwrap(),
            Some(["fake_category"].as_slice())
        );
    }

    #[test]
    fn root_facts_preserve_absence_empty_order_and_canonical_payload_borrows() {
        let absent = request(json!({}));
        let empty = request(json!({"badv": [], "bapp": [], "bcat": []}));
        let populated = request(json!({
            "badv": ["fake_first.example", "fake_second.example"],
            "bapp": ["fake_app"], "bcat": ["fake_caf\u{e9}"], "cattax": 3_i64,
            "acat": ["fake_engine_only_category"]
        }));
        let mut storage = backing([2, 1, 1]);
        let original_allocation = allocation_shape(&storage);
        let before = serde_json::to_value(&populated).unwrap();
        assert_absent_facts(&root_blocks(&absent, &mut storage).unwrap());
        assert_empty_facts(&root_blocks(&empty, &mut storage).unwrap());
        assert_populated_facts(&root_blocks(&populated, &mut storage).unwrap(), &populated);
        assert_populated_facts(&root_blocks(&populated, &mut storage).unwrap(), &populated);
        assert_empty_facts(&root_blocks(&empty, &mut storage).unwrap());
        assert_absent_facts(&root_blocks(&absent, &mut storage).unwrap());
        assert_empty(&storage);
        assert_eq!(allocation_shape(&storage), original_allocation);
        assert_eq!(serde_json::to_value(&populated).unwrap(), before);
    }

    #[test]
    fn root_facts_mark_each_malformed_string_field_with_same_field_positives() {
        for field in ["badv", "bapp", "bcat"] {
            for malformed in [
                Value::Null,
                json!(true),
                json!("fake_scalar"),
                json!({"fake_key": "fake_value"}),
                json!(["fake_valid", 7_i64]),
                json!(["fake_valid", ""]),
                json!([null]),
                json!([null, "fake_valid"]),
                json!(["fake_valid", null]),
            ] {
                let mut document = json!({});
                document[field] = malformed;
                let invalid_input = request(document);
                let before = serde_json::to_value(&invalid_input).unwrap();
                let mut valid = json!({});
                valid[field] = json!(["fake_valid"]);
                let valid_input = request(valid);
                let mut storage = backing([2, 2, 2]);
                let facts = root_blocks(&invalid_input, &mut storage).unwrap();
                let actual = match field {
                    "badv" => facts.advertiser_domains,
                    "bapp" => facts.app_bundles,
                    "bcat" => facts.categories,
                    _ => panic!("unknown root fixture field"),
                };
                assert_eq!(actual, Err(MalformedBlockingField));
                assert_empty(&storage);
                assert_eq!(serde_json::to_value(&invalid_input).unwrap(), before);
                let valid_facts = root_blocks(&valid_input, &mut storage).unwrap();
                let valid_field = match field {
                    "badv" => valid_facts.advertiser_domains,
                    "bapp" => valid_facts.app_bundles,
                    "bcat" => valid_facts.categories,
                    _ => panic!("unknown root fixture field"),
                };
                assert_eq!(valid_field.unwrap(), Some(["fake_valid"].as_slice()));
            }
        }
    }

    #[test]
    fn root_facts_validate_taxonomy_without_inventing_an_absent_value() {
        for category_shape in [None, Some(json!([])), Some(json!(["fake_category"]))] {
            let mut fields = json!({});
            if let Some(categories) = &category_shape {
                fields["bcat"] = categories.clone();
            }
            let expected_count = category_shape
                .as_ref()
                .map(|value| value.as_array().unwrap().len());
            for code in [1_i64, 9, 500, i64::MAX] {
                let mut document = fields.clone();
                document["cattax"] = json!(code);
                let input = request(document);
                let mut storage = backing([0, 0, 1]);
                let facts = root_blocks(&input, &mut storage).unwrap();
                assert_eq!(facts.categories.unwrap().map(<[_]>::len), expected_count);
                assert_eq!(facts.taxonomy.unwrap(), Some(code));
            }
            for malformed in [
                Value::Null,
                json!("1"),
                json!(1.5_f64),
                json!(-1_i64),
                json!(0_i64),
                json!(10_i64),
                json!(499_i64),
                json!(u64::MAX),
            ] {
                let mut document = fields.clone();
                document["cattax"] = malformed;
                let input = request(document);
                let mut storage = backing([0, 0, 1]);
                let facts = root_blocks(&input, &mut storage).unwrap();
                assert_eq!(facts.taxonomy, Err(MalformedBlockingField));
                assert_eq!(facts.categories.unwrap().map(<[_]>::len), expected_count);
            }
            let input = request(fields);
            let mut storage = backing([0, 0, 1]);
            let facts = root_blocks(&input, &mut storage).unwrap();
            assert_eq!(facts.categories.unwrap().map(<[_]>::len), expected_count);
            assert_eq!(facts.taxonomy.unwrap(), None);
        }
    }

    #[test]
    fn root_facts_require_each_independent_backing_capacity_without_growing_buffers() {
        let input = request(json!({
            "badv": ["fake_domain.example"], "bapp": ["fake_app"], "bcat": ["fake_category"]
        }));
        let before = serde_json::to_value(&input).unwrap();
        for (missing, expected_lens) in [[0, 1, 1], [1, 0, 1], [1, 1, 0]].into_iter().enumerate() {
            let mut capacities = [1, 1, 1];
            capacities[missing] = 0;
            let mut storage = backing(capacities);
            if missing != 0 {
                storage.advertiser_domains.push("fake_stale_domain");
            }
            if missing != 1 {
                storage.app_bundles.push("fake_stale_app");
            }
            if missing != 2 {
                storage.categories.push("fake_stale_category");
            }
            assert_eq!(
                [
                    storage.advertiser_domains.len(),
                    storage.app_bundles.len(),
                    storage.categories.len()
                ],
                expected_lens
            );
            let original_allocation = allocation_shape(&storage);
            assert_eq!(
                root_blocks(&input, &mut storage).err(),
                Some(GeneralError::CapacityUnavailable)
            );
            assert_empty(&storage);
            assert_eq!(allocation_shape(&storage), original_allocation);
        }
        let mut storage = backing([1, 1, 1]);
        let original_allocation = allocation_shape(&storage);
        assert_capacity_neighbor(&root_blocks(&input, &mut storage).unwrap());
        assert_eq!(allocation_shape(&storage), original_allocation);
        assert_eq!(serde_json::to_value(&input).unwrap(), before);
    }

    #[test]
    fn root_facts_clear_stale_slots_on_refusal_and_reuse_the_same_backing() {
        let valid = request(json!({
            "badv": ["fake_domain.example"], "bapp": ["fake_app"], "bcat": ["fake_category"]
        }));
        let invalid = request(json!({
            "badv": ["fake_new_domain.example"], "bapp": ["fake_new_app"],
            "bcat": ["fake_valid_category", false]
        }));
        let mut storage = backing([2, 2, 2]);
        let original_allocation = allocation_shape(&storage);
        root_blocks(&valid, &mut storage).unwrap();
        assert_eq!(storage.advertiser_domains, ["fake_domain.example"]);
        assert_eq!(storage.app_bundles, ["fake_app"]);
        assert_eq!(storage.categories, ["fake_category"]);
        let invalid_facts = root_blocks(&invalid, &mut storage).unwrap();
        assert_eq!(invalid_facts.categories, Err(MalformedBlockingField));
        assert_eq!(
            invalid_facts.advertiser_domains.unwrap(),
            Some(["fake_new_domain.example"].as_slice())
        );
        assert_eq!(
            invalid_facts.app_bundles.unwrap(),
            Some(["fake_new_app"].as_slice())
        );
        assert!(storage.categories.is_empty());
        root_blocks(&valid, &mut storage).unwrap();
        assert_eq!(storage.advertiser_domains, ["fake_domain.example"]);
        assert_eq!(storage.app_bundles, ["fake_app"]);
        assert_eq!(storage.categories, ["fake_category"]);
        assert_eq!(allocation_shape(&storage), original_allocation);
    }
}
