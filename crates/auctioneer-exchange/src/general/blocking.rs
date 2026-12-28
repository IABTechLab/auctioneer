//! Detached request actions; the caller must fund staging before construction.

use crate::context::RequestConstructionLimits;
use auctioneer_openrtb::types::bid_request::BidRequest;
use auctioneer_provider::general::{
    BidderActions, BlockingAddition, GeneralError, GeneralMembership, GeneralSelection,
    ProcessedActions,
};

struct ImpressionSlot {
    original_index: usize,
    request_index: usize,
}

struct RequestTransaction<'scope, 'mask> {
    prospective: BidRequest,
    scope: &'scope [ImpressionSlot],
    membership: Option<GeneralMembership<'mask>>,
    limits: RequestConstructionLimits,
    may_add_blocking: bool,
    refusal: Option<GeneralError>,
}

struct Commit<'mask, D> {
    request: BidRequest,
    membership: Option<GeneralSelection<'mask>>,
    decision: D,
}

impl<'scope, 'mask> RequestTransaction<'scope, 'mask> {
    fn begin(
        prospective: BidRequest,
        scope: &'scope [ImpressionSlot],
        membership: Option<&'mask mut [bool]>,
        limits: RequestConstructionLimits,
        may_add_blocking: bool,
    ) -> Result<Self, GeneralError> {
        limits
            .ensure(&prospective)
            .map_err(|_error| GeneralError::CapacityUnavailable)?;
        if scope.iter().enumerate().any(|(index, slot)| {
            slot.request_index >= prospective.imp.len()
                || scope.iter().take(index).any(|earlier| {
                    earlier.original_index == slot.original_index
                        || earlier.request_index == slot.request_index
                })
        }) {
            return Err(GeneralError::InvalidAction);
        }
        Ok(Self {
            prospective,
            scope,
            membership: membership.map(GeneralMembership::new),
            limits,
            may_add_blocking,
            refusal: None,
        })
    }

    fn stage(&mut self, change: BlockingAddition<'_>) -> Result<(), GeneralError> {
        if let Some(error) = self.refusal {
            return Err(error);
        }
        // Tests-first refusal scaffold; no live caller can invoke this module.
        let _ = (change, self.scope, self.may_add_blocking);
        self.refusal = Some(GeneralError::InvalidAction);
        Err(GeneralError::InvalidAction)
    }

    fn select(&mut self, indices: &[usize], exclude: bool) -> Result<(), GeneralError> {
        if let Some(error) = self.refusal {
            return Err(error);
        }
        let result = self
            .membership
            .as_mut()
            .ok_or(GeneralError::InvalidAction)
            .and_then(|membership| {
                let result = if exclude {
                    membership.exclude(indices)
                } else {
                    membership.restrict_to(indices)
                };
                result.map_err(|_error| GeneralError::InvalidAction)
            });
        if let Err(error) = result {
            self.refusal = Some(error);
        }
        result
    }

    fn finish<D>(
        self,
        callback: Result<D, GeneralError>,
    ) -> Result<Commit<'mask, D>, GeneralError> {
        if let Some(error) = self.refusal {
            return Err(error);
        }
        let decision = callback?;
        self.limits
            .ensure(&self.prospective)
            .map_err(|_error| GeneralError::InvalidAction)?;
        let membership = self
            .membership
            .map(GeneralMembership::finish)
            .transpose()
            .map_err(|_error| GeneralError::InvalidAction)?;
        Ok(Commit {
            request: self.prospective,
            membership,
            decision,
        })
    }
}

impl ProcessedActions for RequestTransaction<'_, '_> {
    fn add_blocking(&mut self, change: BlockingAddition<'_>) -> Result<(), GeneralError> {
        self.stage(change)
    }

    fn restrict_to(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
        self.select(indices, false)
    }

    fn exclude(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
        self.select(indices, true)
    }
}

impl BidderActions for RequestTransaction<'_, '_> {
    fn add_blocking(&mut self, change: BlockingAddition<'_>) -> Result<(), GeneralError> {
        self.stage(change)
    }
}

#[cfg(test)]
mod tests {
    use super::{ImpressionSlot, RequestTransaction};
    use crate::context::RequestConstructionLimits;
    use auctioneer_openrtb::types::bid_request::BidRequest;
    use auctioneer_provider::general::{
        AttributeMedia, AuctionDecision, BidderActions, BlockingAddition, GeneralError,
        ProcessedActions, ReceiverDecision,
    };
    use auctioneer_runtime::{json_preflight::preflight, serialized_json_bytes};
    use serde_json::{Value, json};

    const SCOPE: [ImpressionSlot; 2] = [
        ImpressionSlot {
            original_index: 7,
            request_index: 0,
        },
        ImpressionSlot {
            original_index: 2,
            request_index: 1,
        },
    ];

    fn limits() -> RequestConstructionLimits {
        RequestConstructionLimits {
            max_nodes: u64::MAX,
            max_serialized_bytes: u64::MAX,
            reusable_scratch_bytes: 0,
            retained_per_scope_bytes: 0,
        }
    }

    fn request(root: Value) -> BidRequest {
        let mut wire = json!({
            "id":"fake_request", "imp":[
                {"id":"fake_seven", "banner":{"btype":[1], "battr":[2]},
                 "video":{"battr":[3]}, "audio":{"battr":[4]}},
                {"id":"fake_two", "banner":{"btype":[]}}
            ]
        });
        wire.as_object_mut()
            .unwrap()
            .extend(root.as_object().unwrap().clone());
        serde_json::from_value(wire).unwrap()
    }

    fn transaction(request: BidRequest) -> RequestTransaction<'static, 'static> {
        RequestTransaction::begin(request, &SCOPE, None, limits(), true).unwrap()
    }

    fn wire(transaction: RequestTransaction<'_, '_>) -> Value {
        serde_json::to_value(
            transaction
                .finish(Ok(ReceiverDecision::Continue))
                .unwrap()
                .request,
        )
        .unwrap()
    }

    #[test]
    fn request_transaction_preserves_an_untouched_request_and_original_membership() {
        let input = request(json!({"badv":["before.example"], "fake_null":null}));
        let before = serde_json::to_vec(&input).unwrap();
        let mut mask = [true, false, true];
        let staged =
            RequestTransaction::begin(input, &SCOPE, Some(&mut mask), limits(), false).unwrap();
        let committed = staged.finish(Ok(AuctionDecision::Continue)).unwrap();
        assert_eq!(serde_json::to_vec(&committed.request).unwrap(), before);
        assert_eq!(
            committed.membership.unwrap().indices().collect::<Vec<_>>(),
            [0, 2]
        );
        assert_eq!(committed.decision, AuctionDecision::Continue);
    }

    #[test]
    fn request_blocks_union_monotonically_without_normalizing_or_reordering_existing_values() {
        let mut staged = transaction(request(json!({
            "badv":["Before.example", "Before.example"], "bapp":[]
        })));
        BidderActions::add_blocking(
            &mut staged,
            BlockingAddition::AdvertiserDomains(&["new.example", "Before.example", "new.example"]),
        )
        .unwrap();
        ProcessedActions::add_blocking(
            &mut staged,
            BlockingAddition::AppBundles(&["com.fake.application", "com.fake.application"]),
        )
        .unwrap();
        BidderActions::add_blocking(
            &mut staged,
            BlockingAddition::AdvertiserDomains(&["later.example"]),
        )
        .unwrap();
        let result = wire(staged);
        assert_eq!(
            result["badv"],
            json!([
                "Before.example",
                "Before.example",
                "new.example",
                "later.example"
            ])
        );
        assert_eq!(result["bapp"], json!(["com.fake.application"]));
    }

    #[test]
    fn request_blocks_fill_absent_fields_but_empty_additions_do_not_create_them() {
        let mut empty = transaction(request(json!({})));
        empty
            .stage(BlockingAddition::AdvertiserDomains(&[]))
            .unwrap();
        empty
            .stage(BlockingAddition::Categories {
                taxonomy: 1,
                values: &[],
            })
            .unwrap();
        let empty = wire(empty);
        assert!(empty.get("badv").is_none());
        assert!(empty.get("bcat").is_none());
        assert!(empty.get("cattax").is_none());
        let mut staged = transaction(request(json!({})));
        staged
            .stage(BlockingAddition::AdvertiserDomains(&["new.example"]))
            .unwrap();
        staged
            .stage(BlockingAddition::AppBundles(&["com.fake.app"]))
            .unwrap();
        let result = wire(staged);
        assert_eq!(result["badv"], json!(["new.example"]));
        assert_eq!(result["bapp"], json!(["com.fake.app"]));
    }

    #[test]
    fn media_blocks_use_original_scope_indices_and_never_create_media() {
        let mut staged = transaction(request(json!({})));
        staged
            .stage(BlockingAddition::BannerTypes {
                impression_index: 2,
                values: &[2, 2, 4],
            })
            .unwrap();
        for (media, code) in [
            (AttributeMedia::Banner, 5),
            (AttributeMedia::Video, 6),
            (AttributeMedia::Audio, 7),
        ] {
            staged
                .stage(BlockingAddition::MediaAttributes {
                    impression_index: 7,
                    media,
                    values: &[code],
                })
                .unwrap();
        }
        let result = wire(staged);
        assert_eq!(result["imp"][1]["banner"]["btype"], json!([2, 4]));
        assert_eq!(result["imp"][0]["banner"]["battr"], json!([2, 5]));
        assert_eq!(result["imp"][0]["video"]["battr"], json!([3, 6]));
        assert_eq!(result["imp"][0]["audio"]["battr"], json!([4, 7]));
        assert!(result["imp"][1].get("video").is_none());
        assert!(result["imp"][1].get("audio").is_none());
    }

    #[test]
    fn missing_media_and_foreign_or_compacted_indices_taint_the_entire_invocation() {
        for change in [
            BlockingAddition::BannerTypes {
                impression_index: 0,
                values: &[2],
            },
            BlockingAddition::BannerTypes {
                impression_index: 99,
                values: &[2],
            },
            BlockingAddition::MediaAttributes {
                impression_index: 2,
                media: AttributeMedia::Video,
                values: &[2],
            },
            BlockingAddition::MediaAttributes {
                impression_index: 2,
                media: AttributeMedia::Audio,
                values: &[2],
            },
        ] {
            let mut staged = transaction(request(json!({})));
            assert_eq!(staged.stage(change), Err(GeneralError::InvalidAction));
            assert_eq!(
                staged.stage(BlockingAddition::AppBundles(&["com.fake.app"])),
                Err(GeneralError::InvalidAction)
            );
            assert!(matches!(
                staged.finish(Ok(ReceiverDecision::Continue)),
                Err(GeneralError::InvalidAction)
            ));
        }
    }

    #[test]
    fn malformed_targeted_string_arrays_are_not_absent_or_empty() {
        for key in ["badv", "bapp", "bcat"] {
            for malformed in [
                json!(null),
                json!({}),
                json!(false),
                json!("value"),
                json!([1_i64]),
                json!([null]),
                json!([""]),
            ] {
                let mut staged = transaction(request(json!({(key):malformed})));
                let change = match key {
                    "badv" => BlockingAddition::AdvertiserDomains(&["new.example"]),
                    "bapp" => BlockingAddition::AppBundles(&["com.fake.app"]),
                    _ => BlockingAddition::Categories {
                        taxonomy: 1,
                        values: &["IAB1"],
                    },
                };
                assert_eq!(
                    staged.stage(change),
                    Err(GeneralError::InvalidAction),
                    "{key}"
                );
                assert!(matches!(
                    staged.finish(Ok(ReceiverDecision::Continue)),
                    Err(GeneralError::InvalidAction)
                ));
            }
        }
    }

    #[test]
    fn malformed_unrelated_fields_are_preserved_when_not_read_or_targeted() {
        let mut staged = transaction(request(json!({"bcat":null, "cattax":"opaque"})));
        staged
            .stage(BlockingAddition::AdvertiserDomains(&["new.example"]))
            .unwrap();
        let result = wire(staged);
        assert_eq!(result["badv"], json!(["new.example"]));
        assert_eq!(result["bcat"], json!(null));
        assert_eq!(result["cattax"], json!("opaque"));
    }

    #[test]
    fn nonempty_categories_with_absent_taxonomy_keep_the_openrtb_default() {
        let mut same = transaction(request(json!({"bcat":["IAB1"]})));
        same.stage(BlockingAddition::Categories {
            taxonomy: 1,
            values: &["IAB2"],
        })
        .unwrap();
        let result = wire(same);
        assert_eq!(result["bcat"], json!(["IAB1", "IAB2"]));
        assert!(result.get("cattax").is_none());
        let mut different = transaction(request(json!({"bcat":["IAB1"]})));
        assert_eq!(
            different.stage(BlockingAddition::Categories {
                taxonomy: 2,
                values: &["100"]
            }),
            Err(GeneralError::TaxonomyConflict)
        );
        assert!(matches!(
            different.finish(Ok(ReceiverDecision::Continue)),
            Err(GeneralError::TaxonomyConflict)
        ));
    }

    #[test]
    fn categories_and_taxonomy_fill_atomically_without_relabeling_allowed_categories() {
        for root in [
            json!({}),
            json!({"bcat":[]}),
            json!({"bcat":[], "cattax":1}),
        ] {
            let mut staged = transaction(request(root));
            staged
                .stage(BlockingAddition::Categories {
                    taxonomy: 2,
                    values: &["100", "100"],
                })
                .unwrap();
            let result = wire(staged);
            assert_eq!(result["bcat"], json!(["100"]));
            assert_eq!(result["cattax"], json!(2_i64));
        }
        for root in [
            json!({"acat":["IAB1"]}),
            json!({"acat":["IAB1"], "bcat":[]}),
        ] {
            let mut staged = transaction(request(root));
            assert_eq!(
                staged.stage(BlockingAddition::Categories {
                    taxonomy: 2,
                    values: &["100"]
                }),
                Err(GeneralError::TaxonomyConflict)
            );
        }
    }

    #[test]
    fn present_invalid_taxonomies_never_fall_back_to_the_default() {
        for invalid in [
            json!(null),
            json!(false),
            json!("1"),
            json!([]),
            json!(0_i64),
            json!(-1_i64),
        ] {
            let mut staged = transaction(request(json!({"cattax":invalid})));
            assert_eq!(
                staged.stage(BlockingAddition::Categories {
                    taxonomy: 1,
                    values: &["IAB1"]
                }),
                Err(GeneralError::InvalidAction)
            );
        }
    }

    #[test]
    fn malformed_media_arrays_and_invalid_codes_are_refused_without_a_commit() {
        for malformed in [
            json!(null),
            json!({}),
            json!(false),
            json!("1"),
            json!([null]),
            json!(["1"]),
            json!([0_i64]),
            json!([-1_i64]),
        ] {
            let mut input = request(json!({}));
            input.imp[0]
                .banner
                .as_mut()
                .unwrap()
                .other
                .insert("btype".into(), malformed);
            let mut staged = transaction(input);
            assert_eq!(
                staged.stage(BlockingAddition::BannerTypes {
                    impression_index: 7,
                    values: &[2]
                }),
                Err(GeneralError::InvalidAction)
            );
            assert!(matches!(
                staged.finish(Ok(ReceiverDecision::Continue)),
                Err(GeneralError::InvalidAction)
            ));
        }
        for invalid in [0_i64, -1, i64::MIN] {
            for change in [
                BlockingAddition::BannerTypes {
                    impression_index: 7,
                    values: &[invalid],
                },
                BlockingAddition::MediaAttributes {
                    impression_index: 7,
                    media: AttributeMedia::Banner,
                    values: &[invalid],
                },
                BlockingAddition::Categories {
                    taxonomy: invalid,
                    values: &["IAB1"],
                },
            ] {
                let mut staged = transaction(request(json!({})));
                assert_eq!(staged.stage(change), Err(GeneralError::InvalidAction));
            }
        }
        for change in [
            BlockingAddition::AdvertiserDomains(&[""]),
            BlockingAddition::AppBundles(&[""]),
            BlockingAddition::Categories {
                taxonomy: 1,
                values: &[""],
            },
        ] {
            assert_eq!(
                transaction(request(json!({}))).stage(change),
                Err(GeneralError::InvalidAction)
            );
        }
    }

    #[test]
    fn later_taxonomy_conflict_discards_prior_blocks_and_ignores_explicit_rejection() {
        let input = request(json!({"bcat":["IAB1"]}));
        let original = serde_json::to_value(&input).unwrap();
        let mut mask = [true, true];
        let mut staged =
            RequestTransaction::begin(input.clone(), &SCOPE, Some(&mut mask), limits(), true)
                .unwrap();
        staged
            .stage(BlockingAddition::AdvertiserDomains(&["new.example"]))
            .unwrap();
        ProcessedActions::exclude(&mut staged, &[0]).unwrap();
        assert_eq!(
            staged.stage(BlockingAddition::Categories {
                taxonomy: 2,
                values: &["100"]
            }),
            Err(GeneralError::TaxonomyConflict)
        );
        assert_eq!(
            ProcessedActions::restrict_to(&mut staged, &[1]),
            Err(GeneralError::TaxonomyConflict)
        );
        assert!(matches!(
            staged.finish(Ok(AuctionDecision::RejectAuction)),
            Err(GeneralError::TaxonomyConflict)
        ));
        assert_eq!(serde_json::to_value(input).unwrap(), original);
    }

    #[test]
    fn membership_and_blocking_share_sticky_refusal_in_both_action_interfaces() {
        let mut mask = [true, true];
        let mut staged =
            RequestTransaction::begin(request(json!({})), &SCOPE, Some(&mut mask), limits(), true)
                .unwrap();
        assert_eq!(
            ProcessedActions::exclude(&mut staged, &[2]),
            Err(GeneralError::InvalidAction)
        );
        assert_eq!(
            BidderActions::add_blocking(&mut staged, BlockingAddition::AppBundles(&["x"])),
            Err(GeneralError::InvalidAction)
        );
        assert!(matches!(
            staged.finish(Ok(AuctionDecision::Continue)),
            Err(GeneralError::InvalidAction)
        ));
        let mut receiver = transaction(request(json!({})));
        assert_eq!(
            ProcessedActions::exclude(&mut receiver, &[]),
            Err(GeneralError::InvalidAction)
        );
    }

    #[test]
    fn processed_masks_keep_duplicate_idempotence_and_never_resurrect_entries() {
        let mut mask = [true, false, true, true];
        let mut staged =
            RequestTransaction::begin(request(json!({})), &SCOPE, Some(&mut mask), limits(), true)
                .unwrap();
        ProcessedActions::restrict_to(&mut staged, &[3, 1, 2, 2]).unwrap();
        ProcessedActions::exclude(&mut staged, &[3, 3]).unwrap();
        staged
            .stage(BlockingAddition::AppBundles(&["com.fake.app"]))
            .unwrap();
        let committed = staged.finish(Ok(AuctionDecision::Continue)).unwrap();
        assert_eq!(
            committed.membership.unwrap().indices().collect::<Vec<_>>(),
            [2]
        );
        assert_eq!(committed.request.other["bapp"], json!(["com.fake.app"]));
    }

    #[test]
    fn undeclared_writers_and_callback_errors_never_produce_a_commit() {
        let mut forbidden =
            RequestTransaction::begin(request(json!({})), &SCOPE, None, limits(), false).unwrap();
        assert_eq!(
            forbidden.stage(BlockingAddition::AdvertiserDomains(&["new.example"])),
            Err(GeneralError::InvalidAction)
        );
        assert!(matches!(
            forbidden.finish(Ok(ReceiverDecision::RejectReceiver)),
            Err(GeneralError::InvalidAction)
        ));
        let mut callback = transaction(request(json!({})));
        callback
            .stage(BlockingAddition::AppBundles(&["com.fake.app"]))
            .unwrap();
        assert!(matches!(
            callback.finish::<ReceiverDecision>(Err(GeneralError::UnsupportedStage)),
            Err(GeneralError::UnsupportedStage)
        ));
    }

    #[test]
    fn full_request_nodes_and_bytes_refuse_independently_after_growth() {
        let input = request(json!({}));
        let bytes = serialized_json_bytes(&input).unwrap();
        let nodes = preflight(&input, u64::MAX, 128).unwrap().nodes;
        for bounds in [
            RequestConstructionLimits {
                max_nodes: nodes,
                ..limits()
            },
            RequestConstructionLimits {
                max_serialized_bytes: bytes,
                ..limits()
            },
        ] {
            let mut staged =
                RequestTransaction::begin(input.clone(), &SCOPE, None, bounds, true).unwrap();
            assert_eq!(
                staged.stage(BlockingAddition::AppBundles(&["com.fake.app"])),
                Err(GeneralError::InvalidAction)
            );
            assert!(matches!(
                staged.finish(Ok(ReceiverDecision::Continue)),
                Err(GeneralError::InvalidAction)
            ));
        }
        let prospective = {
            let mut value = serde_json::to_value(&input).unwrap();
            value["bapp"] = json!(["com.fake.app"]);
            serde_json::from_value::<BidRequest>(value).unwrap()
        };
        let exact = RequestConstructionLimits {
            max_nodes: preflight(&prospective, u64::MAX, 128).unwrap().nodes,
            max_serialized_bytes: serialized_json_bytes(&prospective).unwrap(),
            ..limits()
        };
        let mut staged = RequestTransaction::begin(input, &SCOPE, None, exact, true).unwrap();
        staged
            .stage(BlockingAddition::AppBundles(&["com.fake.app"]))
            .unwrap();
        assert_eq!(wire(staged)["bapp"], json!(["com.fake.app"]));
    }

    #[test]
    fn duplicate_or_out_of_range_scope_bindings_refuse_before_any_action() {
        for scope in [
            [
                ImpressionSlot {
                    original_index: 7,
                    request_index: 0,
                },
                ImpressionSlot {
                    original_index: 7,
                    request_index: 1,
                },
            ],
            [
                ImpressionSlot {
                    original_index: 7,
                    request_index: 0,
                },
                ImpressionSlot {
                    original_index: 2,
                    request_index: 0,
                },
            ],
            [
                ImpressionSlot {
                    original_index: 7,
                    request_index: 0,
                },
                ImpressionSlot {
                    original_index: 2,
                    request_index: 2,
                },
            ],
        ] {
            assert!(matches!(
                RequestTransaction::begin(request(json!({})), &scope, None, limits(), true),
                Err(GeneralError::InvalidAction)
            ));
        }
    }
}
