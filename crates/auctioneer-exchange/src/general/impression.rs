//! Existing media blocking facts use caller-funded numeric slots, not raw JSON views.

use super::blocking::{CodeSet, code_array};
use auctioneer_openrtb::types::bid_request::Imp;
use auctioneer_provider::general::{
    AttributeBlocks, BannerBlocks, GeneralError, ImpressionFacts, MalformedBlockingField,
};

pub(super) struct ImpressionBacking {
    pub banner_types: Vec<i64>,
    pub banner_attributes: Vec<i64>,
    pub video_attributes: Vec<i64>,
    pub audio_attributes: Vec<i64>,
}

pub(super) fn impression_facts<'view>(
    original_index: usize,
    impression: &Imp,
    backing: &'view mut ImpressionBacking,
) -> Result<ImpressionFacts<'view>, GeneralError> {
    backing.banner_types.clear();
    backing.banner_attributes.clear();
    backing.video_attributes.clear();
    backing.audio_attributes.clear();
    let banner_types = impression
        .banner
        .as_ref()
        .map(|media| code_array(&media.other, "btype", CodeSet::Banner))
        .transpose()
        .map(Option::flatten)
        .map_err(|_error| MalformedBlockingField);
    let banner_attributes = impression
        .banner
        .as_ref()
        .map(|media| code_array(&media.other, "battr", CodeSet::Attribute))
        .transpose()
        .map(Option::flatten)
        .map_err(|_error| MalformedBlockingField);
    let video_attributes = impression
        .video
        .as_ref()
        .map(|media| code_array(&media.other, "battr", CodeSet::Attribute))
        .transpose()
        .map(Option::flatten)
        .map_err(|_error| MalformedBlockingField);
    let audio_attributes = impression
        .audio
        .as_ref()
        .map(|media| code_array(&media.other, "battr", CodeSet::Attribute))
        .transpose()
        .map(Option::flatten)
        .map_err(|_error| MalformedBlockingField);
    if [
        (
            banner_types.ok().flatten().map_or(0, Vec::len),
            backing.banner_types.capacity(),
        ),
        (
            banner_attributes.ok().flatten().map_or(0, Vec::len),
            backing.banner_attributes.capacity(),
        ),
        (
            video_attributes.ok().flatten().map_or(0, Vec::len),
            backing.video_attributes.capacity(),
        ),
        (
            audio_attributes.ok().flatten().map_or(0, Vec::len),
            backing.audio_attributes.capacity(),
        ),
    ]
    .iter()
    .any(|(needed, capacity)| needed > capacity)
    {
        return Err(GeneralError::CapacityUnavailable);
    }
    for (source_values, destination) in [
        (banner_types, &mut backing.banner_types),
        (banner_attributes, &mut backing.banner_attributes),
        (video_attributes, &mut backing.video_attributes),
        (audio_attributes, &mut backing.audio_attributes),
    ] {
        if let Ok(Some(values)) = source_values {
            for value in values {
                if let Some(code) = value.as_i64() {
                    destination.push(code);
                }
            }
        }
    }
    Ok(ImpressionFacts {
        original_index,
        banner: impression.banner.as_ref().map(|_media| BannerBlocks {
            types: banner_types.map(|values| values.map(|_values| backing.banner_types.as_slice())),
            attributes: banner_attributes
                .map(|values| values.map(|_values| backing.banner_attributes.as_slice())),
        }),
        video: impression.video.as_ref().map(|_media| AttributeBlocks {
            attributes: video_attributes
                .map(|values| values.map(|_values| backing.video_attributes.as_slice())),
        }),
        audio: impression.audio.as_ref().map(|_media| AttributeBlocks {
            attributes: audio_attributes
                .map(|values| values.map(|_values| backing.audio_attributes.as_slice())),
        }),
        has_native: impression.native.is_some(),
    })
}

#[cfg(any(test, feature = "test-support"))]
pub(super) const fn layouts() -> [super::LayoutRow; 1] {
    [super::layout::<ImpressionBacking>("ImpressionBacking")]
}

#[cfg(test)]
mod tests {
    use super::{ImpressionBacking, impression_facts};
    use auctioneer_openrtb::types::bid_request::Imp;
    use auctioneer_provider::general::{
        BlockingField, GeneralError, ImpressionFacts, MalformedBlockingField,
    };
    use serde_json::{Value, json};

    const FIELDS: [(&str, &str); 4] = [
        ("banner", "btype"),
        ("banner", "battr"),
        ("video", "battr"),
        ("audio", "battr"),
    ];

    fn impression(fields: Value) -> Imp {
        let mut document =
            json!({"id": "fake_impression", "ext": {"btype": [4_i64], "battr": [23_i64]}});
        let Value::Object(added_fields) = fields else {
            panic!("impression fixture fields must be an object");
        };
        document.as_object_mut().unwrap().extend(added_fields);
        serde_json::from_value(document).expect("typed impression facts fixture")
    }

    fn one_field(slot: usize, value: Value) -> Imp {
        let (media, field) = FIELDS[slot];
        let mut fields = json!({});
        fields[media] = json!({"ext": {"btype": [4_i64], "battr": [23_i64]}});
        fields[media][field] = value;
        impression(fields)
    }

    fn backing(capacities: [usize; 4]) -> ImpressionBacking {
        ImpressionBacking {
            banner_types: Vec::with_capacity(capacities[0]),
            banner_attributes: Vec::with_capacity(capacities[1]),
            video_attributes: Vec::with_capacity(capacities[2]),
            audio_attributes: Vec::with_capacity(capacities[3]),
        }
    }

    fn allocation_shape(storage: &ImpressionBacking) -> [(usize, *const i64); 4] {
        [
            (
                storage.banner_types.capacity(),
                storage.banner_types.as_ptr(),
            ),
            (
                storage.banner_attributes.capacity(),
                storage.banner_attributes.as_ptr(),
            ),
            (
                storage.video_attributes.capacity(),
                storage.video_attributes.as_ptr(),
            ),
            (
                storage.audio_attributes.capacity(),
                storage.audio_attributes.as_ptr(),
            ),
        ]
    }

    fn assert_empty(storage: &ImpressionBacking) {
        assert!(storage.banner_types.is_empty());
        assert!(storage.banner_attributes.is_empty());
        assert!(storage.video_attributes.is_empty());
        assert!(storage.audio_attributes.is_empty());
    }

    fn codes<'facts, 'view>(
        facts: &'facts ImpressionFacts<'view>,
        slot: usize,
    ) -> &'facts BlockingField<&'view [i64]> {
        match slot {
            0 | 1 => {
                let Some(banner) = facts.banner.as_ref() else {
                    panic!("banner fixture must remain present");
                };
                if slot == 0 {
                    &banner.types
                } else {
                    &banner.attributes
                }
            }
            2 => {
                let Some(video) = facts.video.as_ref() else {
                    panic!("video fixture must remain present");
                };
                &video.attributes
            }
            3 => {
                let Some(audio) = facts.audio.as_ref() else {
                    panic!("audio fixture must remain present");
                };
                &audio.attributes
            }
            _ => panic!("unknown impression fixture slot"),
        }
    }

    fn assert_bare_media(facts: &ImpressionFacts<'_>) {
        assert_eq!(facts.original_index, 4);
        for slot in 0..4 {
            assert_eq!(codes(facts, slot).unwrap(), None);
        }
        assert!(!facts.has_native);
    }

    fn assert_empty_media(facts: &ImpressionFacts<'_>) {
        assert_eq!(facts.original_index, 2);
        assert_eq!(codes(facts, 0).unwrap(), Some([].as_slice()));
        assert_eq!(codes(facts, 1).unwrap(), Some([].as_slice()));
        assert_eq!(codes(facts, 2).unwrap(), Some([].as_slice()));
        assert_eq!(codes(facts, 3).unwrap(), Some([].as_slice()));
        assert!(facts.has_native);
    }

    fn assert_populated_media(facts: &ImpressionFacts<'_>) {
        assert_eq!(facts.original_index, 11);
        assert_eq!(codes(facts, 0).unwrap(), Some([4_i64, 1, 4].as_slice()));
        assert_eq!(codes(facts, 1).unwrap(), Some([23_i64, 500].as_slice()));
        assert_eq!(codes(facts, 2).unwrap(), Some([1_i64, 501].as_slice()));
        assert_eq!(codes(facts, 3).unwrap(), Some([2_i64, 600].as_slice()));
        assert!(!facts.has_native);
    }

    fn assert_second_media(facts: &ImpressionFacts<'_>) {
        assert_eq!(facts.original_index, 2);
        assert_eq!(codes(facts, 0).unwrap(), Some([2_i64].as_slice()));
        assert_eq!(codes(facts, 1).unwrap(), Some([].as_slice()));
        assert!(facts.video.is_none());
        assert_eq!(codes(facts, 3).unwrap(), Some([1_i64].as_slice()));
        assert!(facts.has_native);
    }

    fn assert_capacity_neighbor(facts: &ImpressionFacts<'_>) {
        for (slot, expected) in [1_i64, 2, 3, 4].into_iter().enumerate() {
            assert_eq!(codes(facts, slot).unwrap(), Some([expected].as_slice()));
        }
    }

    #[test]
    fn impression_facts_preserve_original_indices_media_presence_and_empty_fields() {
        let absent = impression(json!({}));
        let null_media =
            impression(json!({"banner": null, "video": null, "audio": null, "native": null}));
        let bare = impression(json!({"banner": {}, "video": {}, "audio": {}}));
        let empty = impression(
            json!({"banner": {"btype": [], "battr": []}, "video": {"battr": []}, "audio": {"battr": []}, "native": {}}),
        );
        let populated = impression(json!({
            "banner": {"btype": [4_i64, 1_i64, 4_i64], "battr": [23_i64, 500_i64]},
            "video": {"battr": [1_i64, 501_i64]}, "audio": {"battr": [2_i64, 600_i64]}
        }));
        let before = serde_json::to_value(&populated).unwrap();
        let mut storage = backing([3, 2, 2, 2]);
        let original_allocation = allocation_shape(&storage);
        for source in [&absent, &null_media] {
            let facts = impression_facts(7, source, &mut storage).unwrap();
            assert_eq!(facts.original_index, 7);
            assert!(facts.banner.is_none() && facts.video.is_none() && facts.audio.is_none());
            assert!(!facts.has_native);
        }
        assert_bare_media(&impression_facts(4, &bare, &mut storage).unwrap());
        assert_empty_media(&impression_facts(2, &empty, &mut storage).unwrap());
        assert_populated_media(&impression_facts(11, &populated, &mut storage).unwrap());
        impression_facts(7, &absent, &mut storage).unwrap();
        assert_empty(&storage);
        assert_eq!(allocation_shape(&storage), original_allocation);
        assert_eq!(serde_json::to_value(&populated).unwrap(), before);
    }

    #[test]
    fn impression_facts_refuse_malformed_codes_in_each_canonical_media_field() {
        for slot in 0..4 {
            for malformed in [
                Value::Null,
                json!(true),
                json!("1"),
                json!([1_i64, "2"]),
                json!([1_i64, 1.5_f64]),
                json!([u64::MAX]),
            ] {
                let input = one_field(slot, malformed);
                let before = serde_json::to_value(&input).unwrap();
                let mut storage = backing([2, 2, 2, 2]);
                let facts = impression_facts(7, &input, &mut storage).unwrap();
                assert_eq!(codes(&facts, slot).err(), Some(MalformedBlockingField));
                assert_empty(&storage);
                assert_eq!(serde_json::to_value(&input).unwrap(), before);
                let valid = one_field(slot, json!([1_i64]));
                let valid_facts = impression_facts(7, &valid, &mut storage).unwrap();
                assert_eq!(codes(&valid_facts, slot).unwrap(), Some([1_i64].as_slice()));
            }
        }
    }

    #[test]
    fn impression_facts_keep_banner_and_attribute_code_boundaries_independent() {
        for slot in 0..4 {
            let valid: &[i64] = if slot == 0 {
                &[1, 4]
            } else {
                &[1, 23, 500, i64::MAX]
            };
            let invalid: &[i64] = if slot == 0 {
                &[-1, 0, 5, 500]
            } else {
                &[-1, 0, 24, 499]
            };
            for code in valid {
                let input = one_field(slot, json!([code]));
                let mut storage = backing([1, 1, 1, 1]);
                let facts = impression_facts(7, &input, &mut storage).unwrap();
                assert_eq!(codes(&facts, slot).unwrap(), Some([*code].as_slice()));
            }
            for code in invalid {
                let input = one_field(slot, json!([code]));
                let mut storage = backing([1, 1, 1, 1]);
                let facts = impression_facts(7, &input, &mut storage).unwrap();
                assert_eq!(codes(&facts, slot).err(), Some(MalformedBlockingField));
                assert_empty(&storage);
            }
        }
    }

    #[test]
    fn impression_facts_refuse_each_insufficient_backing_without_growing_siblings() {
        let input = impression(
            json!({"banner": {"btype": [1_i64], "battr": [2_i64]}, "video": {"battr": [3_i64]}, "audio": {"battr": [4_i64]}}),
        );
        let before = serde_json::to_value(&input).unwrap();
        for (missing, expected_lens) in [[0, 1, 1, 1], [1, 0, 1, 1], [1, 1, 0, 1], [1, 1, 1, 0]]
            .into_iter()
            .enumerate()
        {
            let mut capacities = [1, 1, 1, 1];
            capacities[missing] = 0;
            let mut storage = backing(capacities);
            for (slot, values) in [
                &mut storage.banner_types,
                &mut storage.banner_attributes,
                &mut storage.video_attributes,
                &mut storage.audio_attributes,
            ]
            .into_iter()
            .enumerate()
            {
                if slot != missing {
                    values.push(1);
                }
            }
            assert_eq!(
                [
                    storage.banner_types.len(),
                    storage.banner_attributes.len(),
                    storage.video_attributes.len(),
                    storage.audio_attributes.len()
                ],
                expected_lens
            );
            let original_allocation = allocation_shape(&storage);
            assert_eq!(
                impression_facts(7, &input, &mut storage).err(),
                Some(GeneralError::CapacityUnavailable)
            );
            assert_empty(&storage);
            assert_eq!(allocation_shape(&storage), original_allocation);
        }
        let mut storage = backing([1, 1, 1, 1]);
        let original_allocation = allocation_shape(&storage);
        assert_capacity_neighbor(&impression_facts(7, &input, &mut storage).unwrap());
        assert_eq!(allocation_shape(&storage), original_allocation);
        assert_eq!(serde_json::to_value(&input).unwrap(), before);
    }

    #[test]
    fn impression_facts_clear_stale_slots_and_replace_successful_views_atomically() {
        let first = impression(
            json!({"banner": {"btype": [4_i64, 1_i64], "battr": [23_i64]}, "video": {"battr": [500_i64]}, "audio": {"battr": [600_i64]}}),
        );
        let second = impression(
            json!({"banner": {"btype": [2_i64], "battr": []}, "audio": {"battr": [1_i64]}, "native": {}}),
        );
        let invalid =
            impression(json!({"banner": {"btype": [3_i64]}, "audio": {"battr": [1_i64, false]}}));
        let mut storage = backing([2, 2, 2, 2]);
        let original_allocation = allocation_shape(&storage);
        impression_facts(7, &first, &mut storage).unwrap();
        assert_second_media(&impression_facts(2, &second, &mut storage).unwrap());
        let invalid_facts = impression_facts(2, &invalid, &mut storage).unwrap();
        assert_eq!(invalid_facts.original_index, 2);
        assert_eq!(codes(&invalid_facts, 0).unwrap(), Some([3_i64].as_slice()));
        assert_eq!(codes(&invalid_facts, 1).unwrap(), None);
        assert!(invalid_facts.video.is_none());
        assert_eq!(codes(&invalid_facts, 3), &Err(MalformedBlockingField));
        assert_eq!(storage.banner_types, [3_i64]);
        assert!(storage.banner_attributes.is_empty());
        assert!(storage.video_attributes.is_empty());
        assert!(storage.audio_attributes.is_empty());
        impression_facts(7, &first, &mut storage).unwrap();
        assert_eq!(storage.banner_types, [4_i64, 1]);
        assert_eq!(storage.banner_attributes, [23_i64]);
        assert_eq!(storage.video_attributes, [500_i64]);
        assert_eq!(storage.audio_attributes, [600_i64]);
        assert_eq!(allocation_shape(&storage), original_allocation);
    }
}
