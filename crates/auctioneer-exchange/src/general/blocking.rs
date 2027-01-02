//! Detached request actions; the caller must fund staging before construction.

use crate::context::RequestConstructionLimits;
use auctioneer_openrtb::types::bid_request::BidRequest;
use auctioneer_provider::general::{
    AttributeMedia, AuctionDecision, BidderActions, BidderFacts, BlockingAddition, GeneralError,
    GeneralMembership, GeneralModule, GeneralSelection, ProcessedActions, ProcessedFacts,
    ReceiverDecision,
};
use auctioneer_runtime::json_preflight::{MAX_CONSTRUCTION_DEPTH, preflight};
use auctioneer_runtime::serialized_json_bytes;
use serde::Serialize;
use serde_json::{Map, Value};

pub(super) struct ImpressionSlot {
    pub original_index: usize,
    pub request_index: usize,
}

struct RequestTransaction<'scope, 'mask, 'scratch> {
    prospective: BidRequest,
    scope: &'scope [ImpressionSlot],
    membership: Option<GeneralMembership<'mask, 'scratch>>,
    limits: RequestConstructionLimits,
    used_nodes: u64,
    used_bytes: u64,
    may_add_blocking: bool,
    refusal: Option<GeneralError>,
}

pub(super) struct Commit<'mask, D> {
    pub request: BidRequest,
    pub membership: Option<GeneralSelection<'mask>>,
    pub decision: D,
}

/// A discarded invocation exposes neither a request nor a usable selection.
pub(super) struct RequestOutcome<'mask, D>(pub Result<Commit<'mask, D>, GeneralError>);

impl<'mask, D> From<Result<Commit<'mask, D>, GeneralError>> for RequestOutcome<'mask, D> {
    fn from(result: Result<Commit<'mask, D>, GeneralError>) -> Self {
        Self(result)
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "membership and its independently funded workspace are separate borrows"
)]
pub(super) fn processed_request<'mask>(
    module: &dyn GeneralModule,
    facts: &ProcessedFacts<'_>,
    prospective: BidRequest,
    scope: &[ImpressionSlot],
    membership: &'mask mut [bool],
    scratch: &mut [bool],
    limits: RequestConstructionLimits,
    may_add_blocking: bool,
) -> Result<RequestOutcome<'mask, AuctionDecision>, GeneralError> {
    let mut transaction = RequestTransaction::begin(
        prospective,
        scope,
        Some((membership, scratch)),
        limits,
        may_add_blocking,
    )?;
    let callback = module.processed_auction_request(facts, &mut transaction);
    Ok(transaction.finish(callback).into())
}

pub(super) fn receiver_request(
    module: &dyn GeneralModule,
    facts: &BidderFacts<'_>,
    prospective: BidRequest,
    scope: &[ImpressionSlot],
    limits: RequestConstructionLimits,
    may_add_blocking: bool,
) -> Result<RequestOutcome<'static, ReceiverDecision>, GeneralError> {
    let mut transaction =
        RequestTransaction::begin(prospective, scope, None, limits, may_add_blocking)?;
    let callback = module.bidder_request(facts, &mut transaction);
    Ok(transaction.finish(callback).into())
}

impl<'scope, 'mask, 'scratch> RequestTransaction<'scope, 'mask, 'scratch> {
    fn begin(
        prospective: BidRequest,
        scope: &'scope [ImpressionSlot],
        membership: Option<(&'mask mut [bool], &'scratch mut [bool])>,
        limits: RequestConstructionLimits,
        may_add_blocking: bool,
    ) -> Result<Self, GeneralError> {
        let (used_nodes, used_bytes) = measure_usage(&prospective, limits.max_nodes)
            .map_err(|_error| GeneralError::CapacityUnavailable)?;
        if used_bytes > limits.max_serialized_bytes {
            return Err(GeneralError::CapacityUnavailable);
        }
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
            membership: membership
                .map(|(entries, scratch)| GeneralMembership::new(entries, scratch))
                .transpose()
                .map_err(|_error| GeneralError::CapacityUnavailable)?,
            limits,
            used_nodes,
            used_bytes,
            may_add_blocking,
            refusal: None,
        })
    }

    fn stage(&mut self, change: BlockingAddition<'_>) -> Result<(), GeneralError> {
        if let Some(error) = self.refusal {
            return Err(error);
        }
        let result = if self.may_add_blocking {
            changed_usage(&self.prospective, self.scope, change, self.limits.max_nodes).and_then(
                |old| {
                    self.apply(change)?;
                    let new = changed_usage(
                        &self.prospective,
                        self.scope,
                        change,
                        self.limits.max_nodes,
                    )?;
                    self.account(old, new)
                },
            )
        } else {
            Err(GeneralError::InvalidAction)
        };
        if let Err(error) = result {
            self.refusal = Some(error);
        }
        result
    }

    fn account(&mut self, old: (u64, u64), new: (u64, u64)) -> Result<(), GeneralError> {
        let nodes = self
            .used_nodes
            .checked_sub(old.0)
            .and_then(|nodes| nodes.checked_add(new.0))
            .ok_or(GeneralError::InvalidAction)?;
        let bytes = self
            .used_bytes
            .checked_sub(old.1)
            .and_then(|bytes| bytes.checked_add(new.1))
            .ok_or(GeneralError::InvalidAction)?;
        if nodes > self.limits.max_nodes || bytes > self.limits.max_serialized_bytes {
            return Err(GeneralError::InvalidAction);
        }
        self.used_nodes = nodes;
        self.used_bytes = bytes;
        Ok(())
    }

    fn apply(&mut self, change: BlockingAddition<'_>) -> Result<(), GeneralError> {
        match change {
            BlockingAddition::AdvertiserDomains(values) => {
                self.check_strings(values)?;
                union_strings(&mut self.prospective.other, "badv", values)
            }
            BlockingAddition::AppBundles(values) => {
                self.check_strings(values)?;
                union_strings(&mut self.prospective.other, "bapp", values)
            }
            BlockingAddition::Categories { taxonomy, values } => {
                self.check_strings(values)?;
                union_categories(&mut self.prospective.other, taxonomy, values)
            }
            BlockingAddition::BannerTypes {
                impression_index,
                values,
            } => {
                self.check_input(values)?;
                union_codes(
                    self.media(impression_index, AttributeMedia::Banner)?,
                    "btype",
                    values,
                    CodeSet::Banner,
                )
            }
            BlockingAddition::MediaAttributes {
                impression_index,
                media,
                values,
            } => {
                self.check_input(values)?;
                union_codes(
                    self.media(impression_index, media)?,
                    "battr",
                    values,
                    CodeSet::Attribute,
                )
            }
        }
    }

    fn check_input<T: Serialize>(&self, values: &[T]) -> Result<(), GeneralError> {
        let count = u64::try_from(values.len()).map_err(|_error| GeneralError::InvalidAction)?;
        if count > self.limits.max_nodes {
            return Err(GeneralError::InvalidAction);
        }
        // Bound copied proposals before allocating. These logical limits do not
        // replace the caller's independently funded staging/growth envelope.
        let bytes = serialized_json_bytes(values).map_err(|_error| GeneralError::InvalidAction)?;
        if bytes > self.limits.max_serialized_bytes {
            return Err(GeneralError::InvalidAction);
        }
        Ok(())
    }

    fn check_strings(&self, values: &[&str]) -> Result<(), GeneralError> {
        if u64::try_from(values.len()).map_err(|_error| GeneralError::InvalidAction)?
            > self.limits.max_nodes
        {
            return Err(GeneralError::InvalidAction);
        }
        let mut bytes = 0_u64;
        for value in values {
            bytes = bytes
                .checked_add(
                    u64::try_from(value.len()).map_err(|_error| GeneralError::InvalidAction)?,
                )
                .filter(|candidate| *candidate <= self.limits.max_serialized_bytes)
                .ok_or(GeneralError::InvalidAction)?;
        }
        self.check_input(values)
    }

    fn media(
        &mut self,
        original_index: usize,
        media: AttributeMedia,
    ) -> Result<&mut Map<String, Value>, GeneralError> {
        let index = self
            .scope
            .iter()
            .find(|slot| slot.original_index == original_index)
            .ok_or(GeneralError::InvalidAction)?
            .request_index;
        let impression = self
            .prospective
            .imp
            .get_mut(index)
            .ok_or(GeneralError::InvalidAction)?;
        match media {
            AttributeMedia::Banner => impression.banner.as_mut().map(|value| &mut value.other),
            AttributeMedia::Video => impression.video.as_mut().map(|value| &mut value.other),
            AttributeMedia::Audio => impression.audio.as_mut().map(|value| &mut value.other),
        }
        .ok_or(GeneralError::InvalidAction)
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

fn measure_usage<T: Serialize>(value: &T, max_nodes: u64) -> Result<(u64, u64), GeneralError> {
    let stats = preflight(value, max_nodes, MAX_CONSTRUCTION_DEPTH)
        .map_err(|_error| GeneralError::InvalidAction)?;
    let bytes = serialized_json_bytes(value).map_err(|_error| GeneralError::InvalidAction)?;
    Ok((stats.nodes, bytes))
}

fn root_usage(
    fields: &Map<String, Value>,
    keys: &[&str],
    max_nodes: u64,
) -> Result<(u64, u64), GeneralError> {
    let mut nodes = 0_u64;
    let mut bytes = 0_u64;
    for key in keys {
        if let Some(value) = fields.get(*key) {
            let (value_nodes, value_bytes) = measure_usage(value, max_nodes)?;
            nodes = nodes
                .checked_add(1)
                .and_then(|sum| sum.checked_add(value_nodes))
                .ok_or(GeneralError::InvalidAction)?;
            let key_bytes =
                serialized_json_bytes(key).map_err(|_error| GeneralError::InvalidAction)?;
            // The unchanged root id supplies a sibling: each entry pays a colon and comma.
            bytes = bytes
                .checked_add(key_bytes)
                .and_then(|sum| sum.checked_add(2))
                .and_then(|sum| sum.checked_add(value_bytes))
                .ok_or(GeneralError::InvalidAction)?;
        }
    }
    Ok((nodes, bytes))
}

fn media_usage(
    request: &BidRequest,
    scope: &[ImpressionSlot],
    original_index: usize,
    media: AttributeMedia,
    max_nodes: u64,
) -> Result<(u64, u64), GeneralError> {
    let index = scope
        .iter()
        .find(|slot| slot.original_index == original_index)
        .ok_or(GeneralError::InvalidAction)?
        .request_index;
    let impression = request.imp.get(index).ok_or(GeneralError::InvalidAction)?;
    // Measure the typed object so empty parents and flattened/typed siblings keep exact commas.
    match media {
        AttributeMedia::Banner => measure_usage(
            impression
                .banner
                .as_ref()
                .ok_or(GeneralError::InvalidAction)?,
            max_nodes,
        ),
        AttributeMedia::Video => measure_usage(
            impression
                .video
                .as_ref()
                .ok_or(GeneralError::InvalidAction)?,
            max_nodes,
        ),
        AttributeMedia::Audio => measure_usage(
            impression
                .audio
                .as_ref()
                .ok_or(GeneralError::InvalidAction)?,
            max_nodes,
        ),
    }
}

fn changed_usage(
    request: &BidRequest,
    scope: &[ImpressionSlot],
    change: BlockingAddition<'_>,
    max_nodes: u64,
) -> Result<(u64, u64), GeneralError> {
    // Initial admission covers opaque depth; these edits add only shallow scalar arrays/codes.
    match change {
        BlockingAddition::AdvertiserDomains(_) => root_usage(&request.other, &["badv"], max_nodes),
        BlockingAddition::AppBundles(_) => root_usage(&request.other, &["bapp"], max_nodes),
        BlockingAddition::Categories { .. } => {
            root_usage(&request.other, &["bcat", "cattax"], max_nodes)
        }
        BlockingAddition::BannerTypes {
            impression_index, ..
        } => media_usage(
            request,
            scope,
            impression_index,
            AttributeMedia::Banner,
            max_nodes,
        ),
        BlockingAddition::MediaAttributes {
            impression_index,
            media,
            ..
        } => media_usage(request, scope, impression_index, media, max_nodes),
    }
}

pub(super) fn string_array<'a>(
    fields: &'a Map<String, Value>,
    key: &str,
) -> Result<Option<&'a Vec<Value>>, GeneralError> {
    fields
        .get(key)
        .map(|member| {
            let values = member.as_array().ok_or(GeneralError::InvalidAction)?;
            if values
                .iter()
                .any(|value| value.as_str().is_none_or(str::is_empty))
            {
                return Err(GeneralError::InvalidAction);
            }
            Ok(values)
        })
        .transpose()
}

fn union_strings(
    fields: &mut Map<String, Value>,
    key: &str,
    values: &[&str],
) -> Result<(), GeneralError> {
    let prior = string_array(fields, key)?;
    if values.iter().any(|value| value.is_empty()) {
        return Err(GeneralError::InvalidAction);
    }
    if values.is_empty() {
        return Ok(());
    }
    // One caller-funded index buffer; sorting borrows proposal strings and copies no payloads.
    let mut pending = Vec::new();
    pending
        .try_reserve_exact(values.len())
        .map_err(|_error| GeneralError::CapacityUnavailable)?;
    pending.extend((0..values.len()).map(|index| (index, true)));
    pending.sort_unstable_by_key(|(index, _)| (values.get(*index), *index));
    pending.dedup_by_key(|(index, _)| values.get(*index));
    if let Some(existing) = prior {
        for entry in existing {
            let value = entry.as_str().ok_or(GeneralError::InvalidAction)?;
            if let Ok(index) =
                pending.binary_search_by(|(index, _)| values.get(*index).copied().cmp(&Some(value)))
            {
                let slot = pending.get_mut(index).ok_or(GeneralError::InvalidAction)?;
                slot.1 = false;
            }
        }
    }
    pending.sort_unstable_by_key(|(index, _)| *index);
    let output = fields
        .entry(key)
        .or_insert_with(|| Value::Array(Vec::new()))
        .as_array_mut()
        .ok_or(GeneralError::InvalidAction)?;
    for (index, add) in pending {
        if add {
            let value = values
                .get(index)
                .copied()
                .ok_or(GeneralError::InvalidAction)?;
            output.push(Value::String(value.to_owned()));
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
pub(super) enum CodeSet {
    Banner,
    Attribute,
    Taxonomy,
}

impl CodeSet {
    fn contains(self, code: i64) -> bool {
        // OpenRTB 2.6 banner types; AdCOM 1.0 at 26c59ba1 for attributes
        // and taxonomy. The latter lists reserve 500+ for vendor-specific codes.
        match self {
            Self::Banner => matches!(code, 1..=4),
            Self::Attribute => matches!(code, 1..=23 | 500..),
            Self::Taxonomy => matches!(code, 1..=9 | 500..),
        }
    }
}

pub(super) fn code_array<'fields>(
    fields: &'fields Map<String, Value>,
    key: &str,
    codes: CodeSet,
) -> Result<Option<&'fields Vec<Value>>, GeneralError> {
    fields
        .get(key)
        .map(|member| {
            let values = member.as_array().ok_or(GeneralError::InvalidAction)?;
            if values
                .iter()
                .any(|value| value.as_i64().is_none_or(|code| !codes.contains(code)))
            {
                return Err(GeneralError::InvalidAction);
            }
            Ok(values)
        })
        .transpose()
}

pub(super) fn category_taxonomy(fields: &Map<String, Value>) -> Result<Option<i64>, GeneralError> {
    fields
        .get("cattax")
        .map(|value| {
            value
                .as_i64()
                .filter(|code| CodeSet::Taxonomy.contains(*code))
                .ok_or(GeneralError::InvalidAction)
        })
        .transpose()
}

fn union_codes(
    fields: &mut Map<String, Value>,
    key: &str,
    values: &[i64],
    codes: CodeSet,
) -> Result<(), GeneralError> {
    if values.iter().any(|value| !codes.contains(*value)) {
        return Err(GeneralError::InvalidAction);
    }
    let prior = code_array(fields, key, codes)?;
    if values.is_empty() {
        return Ok(());
    }
    // Index proposals so publisher duplicates cannot amplify membership work.
    let mut pending = Vec::new();
    pending
        .try_reserve_exact(values.len())
        .map_err(|_error| GeneralError::CapacityUnavailable)?;
    pending.extend((0..values.len()).map(|index| (index, true)));
    pending.sort_unstable_by_key(|(index, _)| (values.get(*index), *index));
    pending.dedup_by_key(|(index, _)| values.get(*index));
    if let Some(existing) = prior {
        for entry in existing {
            let value = entry.as_i64().ok_or(GeneralError::InvalidAction)?;
            if let Ok(index) =
                pending.binary_search_by(|(index, _)| values.get(*index).copied().cmp(&Some(value)))
            {
                let slot = pending.get_mut(index).ok_or(GeneralError::InvalidAction)?;
                slot.1 = false;
            }
        }
    }
    pending.sort_unstable_by_key(|(index, _)| *index);
    let output = fields
        .entry(key)
        .or_insert_with(|| Value::Array(Vec::new()))
        .as_array_mut()
        .ok_or(GeneralError::InvalidAction)?;
    for (index, add) in pending {
        if add {
            let value = values
                .get(index)
                .copied()
                .ok_or(GeneralError::InvalidAction)?;
            output.push(Value::from(value));
        }
    }
    Ok(())
}

fn union_categories(
    fields: &mut Map<String, Value>,
    taxonomy: i64,
    values: &[&str],
) -> Result<(), GeneralError> {
    if !CodeSet::Taxonomy.contains(taxonomy) || values.iter().any(|value| value.is_empty()) {
        return Err(GeneralError::InvalidAction);
    }
    let nonempty = string_array(fields, "bcat")?.is_some_and(|existing| !existing.is_empty());
    let effective = category_taxonomy(fields)?.unwrap_or(1);
    let allowed = string_array(fields, "acat")?.is_some_and(|existing| !existing.is_empty());
    if (taxonomy != effective && (nonempty || values.is_empty())) || (!values.is_empty() && allowed)
    {
        return Err(GeneralError::TaxonomyConflict);
    }
    union_strings(fields, "bcat", values)?;
    if taxonomy != effective {
        fields.insert("cattax".into(), Value::from(taxonomy));
    }
    Ok(())
}

impl ProcessedActions for RequestTransaction<'_, '_, '_> {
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

impl BidderActions for RequestTransaction<'_, '_, '_> {
    fn add_blocking(&mut self, change: BlockingAddition<'_>) -> Result<(), GeneralError> {
        self.stage(change)
    }
}

#[cfg(any(test, feature = "test-support"))]
pub(super) const fn layouts() -> [super::LayoutRow; 6] {
    [
        super::layout::<ImpressionSlot>("ImpressionSlot"),
        super::layout::<RequestTransaction<'static, 'static, 'static>>("RequestTransaction"),
        super::layout::<Commit<'static, AuctionDecision>>("ProcessedCommit"),
        super::layout::<Commit<'static, ReceiverDecision>>("ReceiverCommit"),
        super::layout::<RequestOutcome<'static, AuctionDecision>>("ProcessedRequestOutcome"),
        super::layout::<RequestOutcome<'static, ReceiverDecision>>("ReceiverRequestOutcome"),
    ]
}

#[cfg(test)]
mod tests {
    use super::{
        Commit, ImpressionSlot, RequestOutcome, RequestTransaction, processed_request,
        receiver_request,
    };
    use crate::context::RequestConstructionLimits;
    use auctioneer_openrtb::types::bid_request::BidRequest;
    use auctioneer_provider::general::{
        AttributeBlocks, AttributeMedia, AuctionDecision, BannerBlocks, BidderActions, BidderFacts,
        BlockingAddition, GeneralError, ImpressionFacts, ProcessedActions, ProcessedFacts,
        ReceiverDecision, ReceiverFacts, RequestedEntryFacts, RootBlocks,
    };
    use auctioneer_provider::test_support::fake_general::{
        FakeGeneral, FakeGeneralProgram, Predicate, ProcessedProgram, ReceiverProgram,
    };
    use auctioneer_runtime::{json_preflight::preflight, serialized_json_bytes};
    use serde_json::{Value, json};
    use std::ptr;
    use std::sync::atomic::{AtomicUsize, Ordering};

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
                {"id":"fake_seven", "banner":{"btype":[1_i64], "battr":[2_i64]},
                 "video":{"battr":[3_i64]}, "audio":{"battr":[4_i64]}},
                {"id":"fake_two", "banner":{"btype":[]}}
            ]
        });
        let Value::Object(fields) = root else {
            panic!("fake request root must be an object");
        };
        wire.as_object_mut().unwrap().extend(fields);
        serde_json::from_value(wire).unwrap()
    }

    fn transaction(request: BidRequest) -> RequestTransaction<'static, 'static, 'static> {
        RequestTransaction::begin(request, &SCOPE, None, limits(), true).unwrap()
    }

    fn wire(transaction: RequestTransaction<'_, '_, '_>) -> Value {
        serde_json::to_value(
            transaction
                .finish(Ok(ReceiverDecision::Continue))
                .unwrap()
                .request,
        )
        .unwrap()
    }

    const INVOCATION_IMPRESSIONS: [ImpressionFacts<'static>; 2] = [
        ImpressionFacts {
            original_index: 7,
            banner: Some(BannerBlocks {
                types: Ok(Some(&[1])),
                attributes: Ok(Some(&[2])),
            }),
            video: Some(AttributeBlocks {
                attributes: Ok(Some(&[3])),
            }),
            audio: Some(AttributeBlocks {
                attributes: Ok(Some(&[4])),
            }),
            has_native: false,
        },
        ImpressionFacts {
            original_index: 2,
            banner: Some(BannerBlocks {
                types: Ok(Some(&[])),
                attributes: Ok(None),
            }),
            video: None,
            audio: None,
            has_native: false,
        },
    ];

    const fn invocation_receiver() -> ReceiverFacts<'static> {
        ReceiverFacts {
            original_index: 3,
            requested: "fake_alias",
            canonical: "fake_bidder",
        }
    }

    const INVOCATION_ENTRIES: [RequestedEntryFacts<'static>; 2] = [
        RequestedEntryFacts {
            original_index: 0,
            receiver: invocation_receiver(),
            impression_index: 7,
        },
        RequestedEntryFacts {
            original_index: 2,
            receiver: ReceiverFacts {
                original_index: 4,
                requested: "fake_other",
                canonical: "fake_other_bidder",
            },
            impression_index: 2,
        },
    ];

    const fn invocation_root() -> RootBlocks<'static> {
        RootBlocks {
            advertiser_domains: Ok(Some(&["before.example"])),
            app_bundles: Ok(None),
            categories: Ok(Some(&["IAB1"])),
            taxonomy: Ok(None),
        }
    }

    fn invocation_processed_facts() -> ProcessedFacts<'static> {
        ProcessedFacts {
            root: invocation_root(),
            impressions: &INVOCATION_IMPRESSIONS,
            requested_entries: &INVOCATION_ENTRIES,
            data: None,
        }
    }

    fn invocation_bidder_facts() -> BidderFacts<'static> {
        BidderFacts {
            receiver: invocation_receiver(),
            root: invocation_root(),
            impressions: &INVOCATION_IMPRESSIONS,
            data: None,
        }
    }

    fn invocation_request() -> BidRequest {
        request(json!({"badv":["before.example"], "bcat":["IAB1"]}))
    }

    fn committed<D>(result: Result<RequestOutcome<'_, D>, GeneralError>) -> Commit<'_, D> {
        match result.unwrap() {
            RequestOutcome(Ok(commit)) => commit,
            RequestOutcome(Err(_error)) => panic!("expected a validated invocation commit"),
        }
    }

    fn assert_setup_refusal(
        bounds: RequestConstructionLimits,
        scope: &[ImpressionSlot],
        expected: GeneralError,
    ) {
        let calls = AtomicUsize::new(0);
        let processed = |_facts: &ProcessedFacts<'_>, actions: &mut dyn ProcessedActions| {
            calls.fetch_add(1, Ordering::SeqCst);
            actions.add_blocking(BlockingAddition::AppBundles(&["com.fake.callback"]))?;
            Ok(AuctionDecision::Continue)
        };
        let bidder = |_facts: &BidderFacts<'_>, actions: &mut dyn BidderActions| {
            calls.fetch_add(1, Ordering::SeqCst);
            actions.add_blocking(BlockingAddition::AppBundles(&["com.fake.callback"]))?;
            Ok(ReceiverDecision::Continue)
        };
        let module = FakeGeneral {
            processed: Some(&processed),
            bidder: Some(&bidder),
            ..FakeGeneral::default()
        };
        let mut scratch = [true, false, true];
        let mut workspace = [false; 3];
        assert!(matches!(
            processed_request(&module, &invocation_processed_facts(), invocation_request(),
                scope, &mut scratch, &mut workspace, bounds, true),
            Err(error) if error == expected
        ));
        assert!(matches!(
            receiver_request(&module, &invocation_bidder_facts(), invocation_request(),
                scope, bounds, true),
            Err(error) if error == expected
        ));
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert_eq!(scratch, [true, false, true]);
        let processed_commit = committed(processed_request(
            &module,
            &invocation_processed_facts(),
            invocation_request(),
            &SCOPE,
            &mut scratch,
            &mut workspace,
            limits(),
            true,
        ));
        assert_eq!(
            processed_commit.request.other["bapp"],
            json!(["com.fake.callback"])
        );
        assert_eq!(
            processed_commit
                .membership
                .unwrap()
                .indices()
                .collect::<Vec<_>>(),
            [0, 2]
        );
        let receiver_commit = committed(receiver_request(
            &module,
            &invocation_bidder_facts(),
            invocation_request(),
            &SCOPE,
            limits(),
            true,
        ));
        assert_eq!(
            receiver_commit.request.other["bapp"],
            json!(["com.fake.callback"])
        );
        assert!(receiver_commit.membership.is_none());
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn processed_invocation_commits_real_program_blocks_and_entry_masks() {
        let original = invocation_request();
        let before = serde_json::to_vec(&original).unwrap();
        for (program, domains, indices) in [
            (
                ProcessedProgram::BlockReceiverNames,
                json!(["before.example", "fake_alias", "fake_other"]),
                &[0, 2][..],
            ),
            (
                ProcessedProgram::Exclude {
                    when: Predicate::Always,
                    original_index: 2,
                },
                json!(["before.example"]),
                &[0][..],
            ),
        ] {
            let module = FakeGeneral {
                program: Some(FakeGeneralProgram {
                    processed: program,
                    ..FakeGeneralProgram::default()
                }),
                ..FakeGeneral::default()
            };
            let mut scratch = [true, false, true];
            let mut workspace = [false; 3];
            let commit = committed(processed_request(
                &module,
                &invocation_processed_facts(),
                invocation_request(),
                &SCOPE,
                &mut scratch,
                &mut workspace,
                limits(),
                true,
            ));
            assert_eq!(commit.decision, AuctionDecision::Continue);
            assert_eq!(commit.request.other["badv"], domains);
            assert_eq!(commit.request.other["bcat"], json!(["IAB1"]));
            assert_eq!(
                commit.membership.unwrap().indices().collect::<Vec<_>>(),
                indices
            );
            assert_eq!(serde_json::to_vec(&original).unwrap(), before);
        }
    }

    #[test]
    fn request_invocations_preserve_valid_explicit_rejections() {
        let module = FakeGeneral {
            program: Some(FakeGeneralProgram {
                processed: ProcessedProgram::Reject {
                    when: Predicate::Always,
                },
                receiver: ReceiverProgram::Reject {
                    when: Predicate::Always,
                },
                ..FakeGeneralProgram::default()
            }),
            ..FakeGeneral::default()
        };
        let mut scratch = [true, false, true];
        let mut workspace = [false; 3];
        let processed = committed(processed_request(
            &module,
            &invocation_processed_facts(),
            invocation_request(),
            &SCOPE,
            &mut scratch,
            &mut workspace,
            limits(),
            false,
        ));
        assert_eq!(processed.decision, AuctionDecision::RejectAuction);
        assert_eq!(
            processed.membership.unwrap().indices().collect::<Vec<_>>(),
            [0, 2]
        );
        assert_eq!(
            serde_json::to_value(processed.request).unwrap(),
            serde_json::to_value(invocation_request()).unwrap()
        );
        let receiver = committed(receiver_request(
            &module,
            &invocation_bidder_facts(),
            invocation_request(),
            &SCOPE,
            limits(),
            false,
        ));
        assert_eq!(receiver.decision, ReceiverDecision::RejectReceiver);
        assert!(receiver.membership.is_none());
        assert_eq!(
            serde_json::to_value(receiver.request).unwrap(),
            serde_json::to_value(invocation_request()).unwrap()
        );
    }

    #[test]
    fn request_invocations_discard_callback_errors_after_valid_actions() {
        let original = invocation_request();
        let before = serde_json::to_vec(&original).unwrap();
        let live_membership = [true, false, true];
        let mut scratch = live_membership;
        let mut workspace = [false; 3];
        let calls = AtomicUsize::new(0);
        let processed_facts = invocation_processed_facts();
        let bidder_facts = invocation_bidder_facts();
        let processed = |facts: &ProcessedFacts<'_>, actions: &mut dyn ProcessedActions| {
            assert!(ptr::eq(
                ptr::from_ref(facts),
                ptr::from_ref(&processed_facts)
            ));
            calls.fetch_add(1, Ordering::SeqCst);
            actions.add_blocking(BlockingAddition::AppBundles(&["com.fake.discarded"]))?;
            actions.exclude(&[2])?;
            Err(GeneralError::UnsupportedStage)
        };
        let bidder = |facts: &BidderFacts<'_>, actions: &mut dyn BidderActions| {
            assert!(ptr::eq(ptr::from_ref(facts), ptr::from_ref(&bidder_facts)));
            calls.fetch_add(1, Ordering::SeqCst);
            actions.add_blocking(BlockingAddition::AppBundles(&["com.fake.discarded"]))?;
            Err(GeneralError::UnsupportedStage)
        };
        let module = FakeGeneral {
            processed: Some(&processed),
            bidder: Some(&bidder),
            ..FakeGeneral::default()
        };
        assert!(matches!(
            processed_request(
                &module,
                &processed_facts,
                invocation_request(),
                &SCOPE,
                &mut scratch,
                &mut workspace,
                limits(),
                true
            ),
            Ok(RequestOutcome(Err(GeneralError::UnsupportedStage)))
        ));
        assert!(matches!(
            receiver_request(
                &module,
                &bidder_facts,
                invocation_request(),
                &SCOPE,
                limits(),
                true
            ),
            Ok(RequestOutcome(Err(GeneralError::UnsupportedStage)))
        ));
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        assert_eq!(
            scratch,
            [true, false, false],
            "only detached scratch changed"
        );
        assert_eq!(live_membership, [true, false, true]);
        assert_eq!(serde_json::to_vec(&original).unwrap(), before);
    }

    #[test]
    fn processed_invocation_sticky_taint_overrides_later_rejection() {
        let original = invocation_request();
        let before = serde_json::to_vec(&original).unwrap();
        let live_membership = [true, false, true];
        let mut scratch = live_membership;
        let mut workspace = [false; 3];
        let calls = AtomicUsize::new(0);
        let hook = |_facts: &ProcessedFacts<'_>, actions: &mut dyn ProcessedActions| {
            calls.fetch_add(1, Ordering::SeqCst);
            actions.add_blocking(BlockingAddition::AppBundles(&["com.fake.discarded"]))?;
            actions.exclude(&[2])?;
            let _ignored = actions.add_blocking(BlockingAddition::Categories {
                taxonomy: 2,
                values: &["100"],
            });
            assert_eq!(actions.exclude(&[0]), Err(GeneralError::TaxonomyConflict));
            Ok(AuctionDecision::RejectAuction)
        };
        let module = FakeGeneral {
            processed: Some(&hook),
            ..FakeGeneral::default()
        };
        assert!(matches!(
            processed_request(
                &module,
                &invocation_processed_facts(),
                invocation_request(),
                &SCOPE,
                &mut scratch,
                &mut workspace,
                limits(),
                true
            ),
            Ok(RequestOutcome(Err(GeneralError::TaxonomyConflict)))
        ));
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(scratch, [true, false, false]);
        assert_eq!(live_membership, [true, false, true]);
        assert_eq!(serde_json::to_vec(&original).unwrap(), before);
    }

    #[test]
    fn receiver_invocation_commits_only_its_scope_and_discards_foreign_actions() {
        let original = invocation_request();
        let before = serde_json::to_vec(&original).unwrap();
        let scope = [ImpressionSlot {
            original_index: 2,
            request_index: 0,
        }];
        let mut facts = invocation_bidder_facts();
        facts.impressions = &INVOCATION_IMPRESSIONS[1..];
        for (target, may_write, discard) in [(2, true, false), (7, true, true), (2, false, true)] {
            let calls = AtomicUsize::new(0);
            let hook = |received: &BidderFacts<'_>, actions: &mut dyn BidderActions| {
                assert!(ptr::eq(ptr::from_ref(received), ptr::from_ref(&facts)));
                assert_eq!(received.impressions.len(), 1);
                assert_eq!(received.impressions[0].original_index, 2);
                assert_eq!(received.receiver.requested, "fake_alias");
                calls.fetch_add(1, Ordering::SeqCst);
                let _ignored = actions.add_blocking(BlockingAddition::BannerTypes {
                    impression_index: target,
                    values: &[4],
                });
                let later = actions.add_blocking(BlockingAddition::AdvertiserDomains(&[received
                    .receiver
                    .requested]));
                if discard {
                    assert_eq!(later, Err(GeneralError::InvalidAction));
                    Ok(ReceiverDecision::RejectReceiver)
                } else {
                    later?;
                    Ok(ReceiverDecision::Continue)
                }
            };
            let module = FakeGeneral {
                bidder: Some(&hook),
                ..FakeGeneral::default()
            };
            let mut prospective = invocation_request();
            let _removed = prospective.imp.remove(0);
            assert_eq!(
                serde_json::to_value(&prospective).unwrap()["imp"][0]["banner"]["btype"],
                json!([])
            );
            let outcome =
                receiver_request(&module, &facts, prospective, &scope, limits(), may_write);
            if discard {
                assert!(matches!(
                    outcome,
                    Ok(RequestOutcome(Err(GeneralError::InvalidAction)))
                ));
            } else {
                let commit = committed(outcome);
                assert_eq!(commit.decision, ReceiverDecision::Continue);
                assert!(commit.membership.is_none());
                let result = serde_json::to_value(commit.request).unwrap();
                assert_eq!(result["badv"], json!(["before.example", "fake_alias"]));
                assert_eq!(result["imp"].as_array().unwrap().len(), 1);
                assert_eq!(result["imp"][0]["id"], "fake_two");
                assert_eq!(result["imp"][0]["banner"]["btype"], json!([4_i64]));
            }
            assert_eq!(calls.load(Ordering::SeqCst), 1);
            assert_eq!(serde_json::to_vec(&original).unwrap(), before);
        }
    }

    #[test]
    fn request_invocation_capacity_refuses_before_callback() {
        let input = invocation_request();
        for bounds in [
            RequestConstructionLimits {
                max_nodes: preflight(&input, u64::MAX, 128)
                    .unwrap()
                    .nodes
                    .checked_sub(1)
                    .unwrap(),
                ..limits()
            },
            RequestConstructionLimits {
                max_serialized_bytes: serialized_json_bytes(&input)
                    .unwrap()
                    .checked_sub(1)
                    .unwrap(),
                ..limits()
            },
        ] {
            assert_setup_refusal(bounds, &SCOPE, GeneralError::CapacityUnavailable);
        }
    }

    #[test]
    fn request_invocation_scope_refuses_before_callback() {
        let scope = [
            ImpressionSlot {
                original_index: 7,
                request_index: 0,
            },
            ImpressionSlot {
                original_index: 2,
                request_index: 0,
            },
        ];
        assert_setup_refusal(limits(), &scope, GeneralError::InvalidAction);
    }

    #[test]
    fn mismatched_membership_workspace_refuses_before_callback_or_mask_mutation() {
        let calls = AtomicUsize::new(0);
        let hook = |_facts: &ProcessedFacts<'_>, _actions: &mut dyn ProcessedActions| {
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(AuctionDecision::Continue)
        };
        let module = FakeGeneral {
            processed: Some(&hook),
            ..FakeGeneral::default()
        };
        for length in [2, 4] {
            let mut mask = [true, false, true];
            let mut workspace = [true; 4];
            assert!(matches!(
                processed_request(
                    &module,
                    &invocation_processed_facts(),
                    invocation_request(),
                    &SCOPE,
                    &mut mask,
                    &mut workspace[..length],
                    limits(),
                    true,
                ),
                Err(GeneralError::CapacityUnavailable)
            ));
            assert_eq!(mask, [true, false, true]);
            assert_eq!(workspace, [true; 4]);
        }
        assert_eq!(calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn request_transaction_preserves_an_untouched_request_and_original_membership() {
        let input = request(json!({"badv":["before.example"], "fake_null":null}));
        let before = serde_json::to_vec(&input).unwrap();
        let mut mask = [true, false, true];
        let mut workspace = [false; 3];
        let staged = RequestTransaction::begin(
            input,
            &SCOPE,
            Some((&mut mask, &mut workspace)),
            limits(),
            false,
        )
        .unwrap();
        let committed = staged.finish(Ok(AuctionDecision::Continue)).unwrap();
        assert_eq!(serde_json::to_vec(&committed.request).unwrap(), before);
        assert_eq!(
            committed.membership.unwrap().indices().collect::<Vec<_>>(),
            [0, 2]
        );
        assert_eq!(committed.decision, AuctionDecision::Continue);
    }

    #[test]
    fn mismatched_membership_workspace_is_an_engine_capacity_refusal() {
        for count in [2, 4] {
            let input = request(json!({}));
            let mut membership = [true, false, true];
            let mut workspace = vec![true; count];
            assert!(matches!(
                RequestTransaction::begin(
                    input,
                    &SCOPE,
                    Some((&mut membership, &mut workspace)),
                    limits(),
                    true,
                ),
                Err(GeneralError::CapacityUnavailable)
            ));
            assert_eq!(membership, [true, false, true]);
            assert_eq!(workspace, vec![true; count]);
        }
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
    fn large_vendor_attribute_unions_preserve_publisher_duplicates_and_proposal_order() {
        for (media, field) in [
            (AttributeMedia::Banner, "banner"),
            (AttributeMedia::Video, "video"),
            (AttributeMedia::Audio, "audio"),
        ] {
            let mut original = serde_json::to_value(request(json!({}))).unwrap();
            original["imp"][0][field]["battr"] = json!(vec![500_i64; 50_000]);
            let input: BidRequest = serde_json::from_value(original.clone()).unwrap();
            let bounds = RequestConstructionLimits {
                max_nodes: 0x0001_0000,
                max_serialized_bytes: 0x0004_0000,
                ..limits()
            };
            bounds.ensure(&input).unwrap();
            let mut proposed: Vec<i64> = (501..=1_500).rev().collect();
            proposed.extend([500, 501, 1_500]);
            assert!(serialized_json_bytes(&proposed).unwrap() < bounds.max_serialized_bytes);
            assert!(u64::try_from(proposed.len()).unwrap() < bounds.max_nodes);
            let mut expected = original.clone();
            let mut expected_codes = vec![500_i64; 50_000];
            expected_codes.extend((501..=1_500).rev());
            expected["imp"][0][field]["battr"] = json!(expected_codes);
            let expected_request: BidRequest = serde_json::from_value(expected.clone()).unwrap();
            bounds.ensure(&expected_request).unwrap();
            let mut staged =
                RequestTransaction::begin(input.clone(), &SCOPE, None, bounds, true).unwrap();
            BidderActions::add_blocking(
                &mut staged,
                BlockingAddition::MediaAttributes {
                    impression_index: 7,
                    media,
                    values: &proposed,
                },
            )
            .unwrap();
            assert_eq!(wire(staged), expected);
            assert_eq!(serde_json::to_value(&input).unwrap(), original);
        }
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
        let empty_result = wire(empty);
        assert!(empty_result.get("badv").is_none());
        assert!(empty_result.get("bcat").is_none());
        assert!(empty_result.get("cattax").is_none());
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
        assert_eq!(result["imp"][1]["banner"]["btype"], json!([2_i64, 4_i64]));
        assert_eq!(result["imp"][0]["banner"]["battr"], json!([2_i64, 5_i64]));
        assert_eq!(result["imp"][0]["video"]["battr"], json!([3_i64, 6_i64]));
        assert_eq!(result["imp"][0]["audio"]["battr"], json!([4_i64, 7_i64]));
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
            json!({"bcat":[], "cattax":1_i64}),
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
        let mut workspace = [false; 2];
        let mut staged = RequestTransaction::begin(
            input.clone(),
            &SCOPE,
            Some((&mut mask, &mut workspace)),
            limits(),
            true,
        )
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
        let mut workspace = [false; 2];
        let mut staged = RequestTransaction::begin(
            request(json!({})),
            &SCOPE,
            Some((&mut mask, &mut workspace)),
            limits(),
            true,
        )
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
        let mut workspace = [false; 4];
        let mut staged = RequestTransaction::begin(
            request(json!({})),
            &SCOPE,
            Some((&mut mask, &mut workspace)),
            limits(),
            true,
        )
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

    fn assert_running_usage(staged: &RequestTransaction<'_, '_, '_>) {
        assert_eq!(
            staged.used_nodes,
            preflight(&staged.prospective, u64::MAX, 128).unwrap().nodes
        );
        assert_eq!(
            staged.used_bytes,
            u64::try_from(serde_json::to_vec(&staged.prospective).unwrap().len()).unwrap()
        );
    }

    #[test]
    fn incremental_usage_matches_the_whole_request_after_mixed_actions() {
        let mut input = request(json!({
            "badv":["Before.example", "Before.example"],
            "bcat":[], "cattax":i64::MAX,
            "fake_opaque":{"nested":[{"untouched":"value"}]}
        }));
        input.imp[1].banner = Some(serde_json::from_value(json!({})).unwrap());
        let mut staged = transaction(input);
        assert_running_usage(&staged);
        for change in [
            BlockingAddition::AdvertiserDomains(&[
                "z.example",
                "Before.example",
                "a\n\"\\\t\u{212a}\u{1f600}",
                "z.example",
            ]),
            BlockingAddition::AppBundles(&["z.fake", "a.fake", "z.fake", "m.fake"]),
            BlockingAddition::Categories {
                taxonomy: 1,
                values: &["IAB1", "IAB1"],
            },
            BlockingAddition::MediaAttributes {
                impression_index: 2,
                media: AttributeMedia::Banner,
                values: &[500, 500],
            },
            BlockingAddition::BannerTypes {
                impression_index: 2,
                values: &[4, 2, 4],
            },
            BlockingAddition::MediaAttributes {
                impression_index: 7,
                media: AttributeMedia::Video,
                values: &[i64::MAX],
            },
            BlockingAddition::MediaAttributes {
                impression_index: 7,
                media: AttributeMedia::Audio,
                values: &[500],
            },
            BlockingAddition::AppBundles(&["a.fake", "z.fake"]),
            BlockingAddition::AdvertiserDomains(&[]),
        ] {
            staged.stage(change).unwrap();
            assert_running_usage(&staged);
        }
        let result = wire(staged);
        assert_eq!(result["bapp"], json!(["z.fake", "a.fake", "m.fake"]));
        assert_eq!(result["cattax"], json!(1_i64));
        assert_eq!(result["imp"][1]["banner"]["btype"], json!([4_i64, 2_i64]));
        assert_eq!(
            result["badv"],
            json!([
                "Before.example",
                "Before.example",
                "z.example",
                "a\n\"\\\t\u{212a}\u{1f600}"
            ])
        );
    }

    #[test]
    fn incremental_media_growth_counts_first_members_and_existing_siblings_exactly() {
        for (media, name) in [
            (AttributeMedia::Banner, "banner"),
            (AttributeMedia::Video, "video"),
            (AttributeMedia::Audio, "audio"),
        ] {
            for parent in [json!({}), json!({"w":300_i64, "fake_opaque":[true, null]})] {
                let mut input = request(json!({}));
                match media {
                    AttributeMedia::Banner => {
                        input.imp[0].banner = Some(serde_json::from_value(parent).unwrap());
                    }
                    AttributeMedia::Video => {
                        input.imp[0].video = Some(serde_json::from_value(parent).unwrap());
                    }
                    AttributeMedia::Audio => {
                        input.imp[0].audio = Some(serde_json::from_value(parent).unwrap());
                    }
                }
                let mut expected = serde_json::to_value(&input).unwrap();
                expected["imp"][0][name]["battr"] = json!([500_i64]);
                let exact = RequestConstructionLimits {
                    max_nodes: preflight(&expected, u64::MAX, 128).unwrap().nodes,
                    max_serialized_bytes: u64::try_from(
                        serde_json::to_vec(&expected).unwrap().len(),
                    )
                    .unwrap(),
                    ..limits()
                };
                let change = BlockingAddition::MediaAttributes {
                    impression_index: 7,
                    media,
                    values: &[500, 500],
                };
                let mut positive =
                    RequestTransaction::begin(input.clone(), &SCOPE, None, exact, true).unwrap();
                positive.stage(change).unwrap();
                assert_running_usage(&positive);
                assert_eq!(wire(positive), expected);
                for bounds in [
                    RequestConstructionLimits {
                        max_nodes: exact.max_nodes.checked_sub(1).unwrap(),
                        ..exact
                    },
                    RequestConstructionLimits {
                        max_serialized_bytes: exact.max_serialized_bytes.checked_sub(1).unwrap(),
                        ..exact
                    },
                ] {
                    bounds.ensure(&input).unwrap();
                    let mut staged =
                        RequestTransaction::begin(input.clone(), &SCOPE, None, bounds, true)
                            .unwrap();
                    assert_eq!(staged.stage(change), Err(GeneralError::InvalidAction));
                    assert!(matches!(
                        staged.finish(Ok(ReceiverDecision::Continue)),
                        Err(GeneralError::InvalidAction)
                    ));
                }
            }
        }
    }

    #[test]
    fn incremental_category_usage_combines_array_growth_with_taxonomy_replacement() {
        let input = request(json!({"bcat":[], "cattax":i64::MAX}));
        let before = serde_json::to_value(&input).unwrap();
        let mut expected = before.clone();
        expected["bcat"] = json!(["x"]);
        expected["cattax"] = json!(1_i64);
        let bounds = RequestConstructionLimits {
            max_serialized_bytes: u64::try_from(serde_json::to_vec(&input).unwrap().len()).unwrap(),
            ..limits()
        };
        let mut array_only = before;
        array_only["bcat"] = json!(["x"]);
        assert!(
            u64::try_from(serde_json::to_vec(&array_only).unwrap().len()).unwrap()
                > bounds.max_serialized_bytes
        );
        let mut staged = RequestTransaction::begin(input, &SCOPE, None, bounds, true).unwrap();
        staged
            .stage(BlockingAddition::Categories {
                taxonomy: 1,
                values: &["x"],
            })
            .unwrap();
        assert_running_usage(&staged);
        assert_eq!(wire(staged), expected);
    }

    #[test]
    fn incremental_category_creation_accounts_for_absent_arrays_and_taxonomy() {
        for root in [
            json!({}),
            json!({"bcat":[]}),
            json!({"bcat":[], "cattax":1_i64}),
        ] {
            let input = request(root);
            let mut expected = serde_json::to_value(&input).unwrap();
            expected["bcat"] = json!(["100"]);
            expected["cattax"] = json!(500_i64);
            let exact = RequestConstructionLimits {
                max_nodes: preflight(&expected, u64::MAX, 128).unwrap().nodes,
                max_serialized_bytes: u64::try_from(serde_json::to_vec(&expected).unwrap().len())
                    .unwrap(),
                ..limits()
            };
            let change = BlockingAddition::Categories {
                taxonomy: 500,
                values: &["100", "100"],
            };
            let mut positive =
                RequestTransaction::begin(input.clone(), &SCOPE, None, exact, true).unwrap();
            positive.stage(change).unwrap();
            assert_running_usage(&positive);
            assert_eq!(wire(positive), expected);
            for bounds in [
                RequestConstructionLimits {
                    max_nodes: exact.max_nodes.checked_sub(1).unwrap(),
                    ..exact
                },
                RequestConstructionLimits {
                    max_serialized_bytes: exact.max_serialized_bytes.checked_sub(1).unwrap(),
                    ..exact
                },
            ] {
                bounds.ensure(&input).unwrap();
                let mut staged =
                    RequestTransaction::begin(input.clone(), &SCOPE, None, bounds, true).unwrap();
                assert_eq!(staged.stage(change), Err(GeneralError::InvalidAction));
                assert_eq!(
                    staged.stage(BlockingAddition::AppBundles(&[])),
                    Err(GeneralError::InvalidAction)
                );
                assert!(matches!(
                    staged.finish(Ok(ReceiverDecision::RejectReceiver)),
                    Err(GeneralError::InvalidAction)
                ));
            }
        }
    }

    #[test]
    fn incremental_usage_arithmetic_refuses_without_publishing_partial_totals() {
        for (used, old, new) in [
            ((0, 0), (1, 0), (0, 0)),
            ((0, 0), (0, 1), (0, 0)),
            ((u64::MAX, 0), (0, 0), (1, 0)),
            ((0, u64::MAX), (0, 0), (0, 1)),
        ] {
            let mut staged = transaction(request(json!({})));
            staged.used_nodes = used.0;
            staged.used_bytes = used.1;
            assert_eq!(staged.account(old, new), Err(GeneralError::InvalidAction));
            assert_eq!((staged.used_nodes, staged.used_bytes), used);
        }
    }

    #[test]
    fn malformed_proposals_leave_prospective_data_and_usage_unchanged() {
        for change in [
            BlockingAddition::AdvertiserDomains(&["valid.example", ""]),
            BlockingAddition::AppBundles(&["com.fake.valid", ""]),
            BlockingAddition::Categories {
                taxonomy: 1,
                values: &["IAB2", ""],
            },
            BlockingAddition::BannerTypes {
                impression_index: 7,
                values: &[4, 0],
            },
            BlockingAddition::MediaAttributes {
                impression_index: 7,
                media: AttributeMedia::Video,
                values: &[500, 24],
            },
        ] {
            let mut staged = transaction(request(json!({"bcat":["IAB1"]})));
            let before = serde_json::to_vec(&staged.prospective).unwrap();
            let usage = (staged.used_nodes, staged.used_bytes);
            assert_eq!(staged.stage(change), Err(GeneralError::InvalidAction));
            assert_eq!(serde_json::to_vec(&staged.prospective).unwrap(), before);
            assert_eq!((staged.used_nodes, staged.used_bytes), usage);
            assert!(matches!(
                staged.finish(Ok(ReceiverDecision::RejectReceiver)),
                Err(GeneralError::InvalidAction)
            ));
        }
    }

    #[test]
    fn final_full_ensure_independently_refuses_unaccounted_growth() {
        let input = request(json!({}));
        for bounds in [
            RequestConstructionLimits {
                max_nodes: preflight(&input, u64::MAX, 128).unwrap().nodes,
                ..limits()
            },
            RequestConstructionLimits {
                max_serialized_bytes: u64::try_from(serde_json::to_vec(&input).unwrap().len())
                    .unwrap(),
                ..limits()
            },
        ] {
            let mut staged =
                RequestTransaction::begin(input.clone(), &SCOPE, None, bounds, true).unwrap();
            assert_running_usage(&staged);
            staged
                .prospective
                .other
                .insert("fake_unaccounted".into(), json!(true));
            assert!(bounds.ensure(&staged.prospective).is_err());
            assert!(matches!(
                staged.finish(Ok(ReceiverDecision::Continue)),
                Err(GeneralError::InvalidAction)
            ));
        }
    }

    #[test]
    fn proposal_node_count_refuses_before_copying_duplicate_codes() {
        let input = request(json!({}));
        assert_eq!(
            serde_json::to_value(&input).unwrap()["imp"][0]["banner"]["btype"],
            json!([1_i64])
        );
        let mut expected_wire = serde_json::to_value(&input).unwrap();
        expected_wire["imp"][0]["banner"]["btype"] = json!([1_i64, 4_i64]);
        let expected: BidRequest = serde_json::from_value(expected_wire).unwrap();
        let bounds = RequestConstructionLimits {
            max_nodes: preflight(&expected, u64::MAX, 128).unwrap().nodes,
            ..limits()
        };
        let count = usize::try_from(bounds.max_nodes).unwrap();
        let permitted = vec![4_i64; count];
        let mut positive =
            RequestTransaction::begin(input.clone(), &SCOPE, None, bounds, true).unwrap();
        positive
            .stage(BlockingAddition::BannerTypes {
                impression_index: 7,
                values: &permitted,
            })
            .unwrap();
        assert_eq!(wire(positive), serde_json::to_value(&expected).unwrap());

        let oversized = vec![4_i64; count + 1];
        assert!(u64::try_from(oversized.len()).unwrap() > bounds.max_nodes);
        let mut staged = RequestTransaction::begin(input, &SCOPE, None, bounds, true).unwrap();
        let before = serde_json::to_value(&staged.prospective).unwrap();
        // Deduplication would fit; post-apply ensure alone cannot refuse this proposal.
        bounds.ensure(&expected).unwrap();
        assert_eq!(
            staged.stage(BlockingAddition::BannerTypes {
                impression_index: 7,
                values: &oversized
            }),
            Err(GeneralError::InvalidAction)
        );
        assert_eq!(serde_json::to_value(&staged.prospective).unwrap(), before);
        assert!(matches!(
            staged.finish(Ok(ReceiverDecision::Continue)),
            Err(GeneralError::InvalidAction)
        ));
    }

    #[test]
    fn proposal_string_bytes_refuse_before_copying_duplicate_strings() {
        let input = request(json!({}));
        let before = serde_json::to_value(&input).unwrap();
        assert!(before.get("bapp").is_none());
        let mut expected_wire = before.clone();
        expected_wire["bapp"] = json!(["com.fake.app"]);
        let expected: BidRequest = serde_json::from_value(expected_wire).unwrap();
        let bounds = RequestConstructionLimits {
            max_serialized_bytes: serialized_json_bytes(&expected).unwrap(),
            ..limits()
        };
        assert!(serialized_json_bytes(&input).unwrap() < bounds.max_serialized_bytes);
        let mut positive =
            RequestTransaction::begin(input.clone(), &SCOPE, None, bounds, true).unwrap();
        positive
            .stage(BlockingAddition::AppBundles(&["com.fake.app"]))
            .unwrap();
        assert_eq!(wire(positive), serde_json::to_value(&expected).unwrap());

        let count = usize::try_from(bounds.max_serialized_bytes)
            .unwrap()
            .checked_div("com.fake.app".len())
            .unwrap()
            .checked_add(1)
            .unwrap();
        let oversized = vec!["com.fake.app"; count];
        let string_bytes: usize = oversized.iter().map(|value| value.len()).sum();
        assert!(u64::try_from(string_bytes).unwrap() > bounds.max_serialized_bytes);
        assert!(u64::try_from(oversized.len()).unwrap() < bounds.max_nodes);
        let mut staged = RequestTransaction::begin(input, &SCOPE, None, bounds, true).unwrap();
        // The unchanged request and the deduplicated result both fit this same bound.
        bounds.ensure(&expected).unwrap();
        assert_eq!(
            staged.stage(BlockingAddition::AppBundles(&oversized)),
            Err(GeneralError::InvalidAction)
        );
        assert_eq!(serde_json::to_value(&staged.prospective).unwrap(), before);
        assert!(matches!(
            staged.finish(Ok(ReceiverDecision::Continue)),
            Err(GeneralError::InvalidAction)
        ));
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

    #[test]
    fn complete_discard_keeps_the_independent_committed_request_and_mask_unchanged() {
        let committed_request = request(json!({"bcat":["IAB1"]}));
        let before = serde_json::to_vec(&committed_request).unwrap();
        let committed_mask = [true, false, true];
        for invalid_action in [false, true] {
            let mut scratch = committed_mask;
            let mut workspace = [false; 3];
            let mut staged = RequestTransaction::begin(
                committed_request.clone(),
                &SCOPE,
                Some((&mut scratch, &mut workspace)),
                limits(),
                true,
            )
            .unwrap();
            staged
                .stage(BlockingAddition::AppBundles(&["com.fake.app"]))
                .unwrap();
            ProcessedActions::exclude(&mut staged, &[0]).unwrap();
            let expected = if invalid_action {
                assert_eq!(
                    staged.stage(BlockingAddition::Categories {
                        taxonomy: 2,
                        values: &["100"]
                    }),
                    Err(GeneralError::TaxonomyConflict)
                );
                GeneralError::TaxonomyConflict
            } else {
                GeneralError::UnsupportedStage
            };
            assert!(
                matches!(staged.finish::<AuctionDecision>(Err(GeneralError::UnsupportedStage)),
                             Err(error) if error == expected)
            );
            assert_eq!(
                scratch,
                [false, false, true],
                "separate scratch really changed"
            );
            assert_eq!(committed_mask, [true, false, true]);
            assert_eq!(serde_json::to_vec(&committed_request).unwrap(), before);
        }
    }

    #[test]
    fn valid_explicit_decisions_survive_and_empty_membership_actions_keep_their_meaning() {
        let mut scratch = [true, false, true];
        let mut workspace = [false; 3];
        let mut staged = RequestTransaction::begin(
            request(json!({})),
            &SCOPE,
            Some((&mut scratch, &mut workspace)),
            limits(),
            false,
        )
        .unwrap();
        ProcessedActions::exclude(&mut staged, &[]).unwrap();
        let commit = staged.finish(Ok(AuctionDecision::RejectAuction)).unwrap();
        assert_eq!(commit.decision, AuctionDecision::RejectAuction);
        assert_eq!(
            commit.membership.unwrap().indices().collect::<Vec<_>>(),
            [0, 2]
        );
        let receiver = transaction(request(json!({})))
            .finish(Ok(ReceiverDecision::RejectReceiver))
            .unwrap();
        assert_eq!(receiver.decision, ReceiverDecision::RejectReceiver);
        let mut scratch_empty = [true, false, true];
        let mut workspace_empty = [false; 3];
        let mut empty = RequestTransaction::begin(
            request(json!({})),
            &SCOPE,
            Some((&mut scratch_empty, &mut workspace_empty)),
            limits(),
            false,
        )
        .unwrap();
        ProcessedActions::restrict_to(&mut empty, &[]).unwrap();
        assert_eq!(
            empty
                .finish(Ok(AuctionDecision::Continue))
                .unwrap()
                .membership
                .unwrap()
                .indices()
                .count(),
            0
        );
    }

    #[test]
    fn overlength_duplicate_membership_lists_taint_an_earlier_valid_block() {
        let mut mask = [true, true];
        let mut workspace = [false; 2];
        let mut staged = RequestTransaction::begin(
            request(json!({})),
            &SCOPE,
            Some((&mut mask, &mut workspace)),
            limits(),
            true,
        )
        .unwrap();
        staged
            .stage(BlockingAddition::AppBundles(&["com.fake.app"]))
            .unwrap();
        assert_eq!(
            ProcessedActions::restrict_to(&mut staged, &[1, 1, 1]),
            Err(GeneralError::InvalidAction)
        );
        assert!(matches!(
            staged.finish(Ok(AuctionDecision::Continue)),
            Err(GeneralError::InvalidAction)
        ));
    }

    #[test]
    fn reordered_destination_impressions_still_bind_to_the_original_scope() {
        let mut input = request(json!({}));
        input.imp.reverse();
        let scope = [
            ImpressionSlot {
                original_index: 7,
                request_index: 1,
            },
            ImpressionSlot {
                original_index: 2,
                request_index: 0,
            },
        ];
        let mut staged = RequestTransaction::begin(input, &scope, None, limits(), true).unwrap();
        staged
            .stage(BlockingAddition::BannerTypes {
                impression_index: 7,
                values: &[4],
            })
            .unwrap();
        let result = wire(staged);
        assert_eq!(result["imp"][0]["id"], json!("fake_two"));
        assert_eq!(result["imp"][0]["banner"]["btype"], json!([]));
        assert_eq!(result["imp"][1]["id"], json!("fake_seven"));
        assert_eq!(result["imp"][1]["banner"]["btype"], json!([1_i64, 4_i64]));
    }

    fn with_media_block(media: AttributeMedia, key: &str, value: Value) -> BidRequest {
        let mut input = request(json!({}));
        let fields = match media {
            AttributeMedia::Banner => &mut input.imp[0].banner.as_mut().unwrap().other,
            AttributeMedia::Video => &mut input.imp[0].video.as_mut().unwrap().other,
            AttributeMedia::Audio => &mut input.imp[0].audio.as_mut().unwrap().other,
        };
        fields.insert(key.to_owned(), value);
        input
    }

    #[test]
    fn every_existing_media_attribute_array_must_be_valid_even_for_an_empty_proposal() {
        for media in [
            AttributeMedia::Banner,
            AttributeMedia::Video,
            AttributeMedia::Audio,
        ] {
            for invalid in [
                json!(null),
                json!({}),
                json!(false),
                json!([1_i64, null]),
                json!([1.5_f64]),
                json!([24_i64]),
                json!([499_i64]),
            ] {
                for values in [&[][..], &[2_i64][..]] {
                    let mut staged = transaction(with_media_block(media, "battr", invalid.clone()));
                    assert_eq!(
                        staged.stage(BlockingAddition::MediaAttributes {
                            impression_index: 7,
                            media,
                            values
                        }),
                        Err(GeneralError::InvalidAction)
                    );
                    assert!(matches!(
                        staged.finish(Ok(ReceiverDecision::Continue)),
                        Err(GeneralError::InvalidAction)
                    ));
                }
            }
        }
    }

    #[test]
    fn allowed_categories_exclude_blocks_independently_of_taxonomy_equality() {
        let mut same = transaction(request(json!({"acat":["IAB1"], "cattax":1_i64})));
        assert_eq!(
            same.stage(BlockingAddition::Categories {
                taxonomy: 1,
                values: &["IAB2"]
            }),
            Err(GeneralError::TaxonomyConflict)
        );
        let mut empty = transaction(request(json!({"acat":[], "bcat":["100"], "cattax":2_i64})));
        empty
            .stage(BlockingAddition::Categories {
                taxonomy: 2,
                values: &["200"],
            })
            .unwrap();
        let result = wire(empty);
        assert_eq!(result["bcat"], json!(["100", "200"]));
        assert_eq!(result["cattax"], json!(2_i64));
        for invalid in [json!(null), json!({}), json!([1_i64]), json!([""])] {
            let mut staged = transaction(request(json!({"acat":invalid})));
            assert_eq!(
                staged.stage(BlockingAddition::Categories {
                    taxonomy: 1,
                    values: &["IAB1"]
                }),
                Err(GeneralError::InvalidAction)
            );
        }
        let mut standalone = transaction(request(json!({"bcat":[], "cattax":1_i64})));
        assert_eq!(
            standalone.stage(BlockingAddition::Categories {
                taxonomy: 2,
                values: &[]
            }),
            Err(GeneralError::TaxonomyConflict)
        );
    }

    #[test]
    fn protocol_code_edges_and_vendor_extensions_are_not_resource_limits() {
        for code in [1_i64, 23, 500, i64::MAX] {
            let mut staged = transaction(request(json!({})));
            staged
                .stage(BlockingAddition::MediaAttributes {
                    impression_index: 7,
                    media: AttributeMedia::Banner,
                    values: &[code],
                })
                .unwrap();
            assert!(
                wire(staged)["imp"][0]["banner"]["battr"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|value| value.as_i64() == Some(code))
            );
        }
        for code in [1_i64, 9, 500, i64::MAX] {
            let mut staged = transaction(request(json!({})));
            staged
                .stage(BlockingAddition::Categories {
                    taxonomy: code,
                    values: &["fake_category"],
                })
                .unwrap();
            let result = wire(staged);
            assert_eq!(result["bcat"], json!(["fake_category"]));
            assert_eq!(
                result.get("cattax").map_or(Some(1), Value::as_i64),
                Some(code)
            );
        }
    }

    #[test]
    fn reserved_protocol_gaps_cannot_authorize_a_blocking_patch() {
        for code in [24_i64, 499] {
            let mut staged = transaction(request(json!({})));
            assert_eq!(
                staged.stage(BlockingAddition::MediaAttributes {
                    impression_index: 7,
                    media: AttributeMedia::Banner,
                    values: &[code]
                }),
                Err(GeneralError::InvalidAction)
            );
        }
        for code in [10_i64, 499] {
            let mut staged = transaction(request(json!({})));
            assert_eq!(
                staged.stage(BlockingAddition::Categories {
                    taxonomy: code,
                    values: &["fake_category"]
                }),
                Err(GeneralError::InvalidAction)
            );
        }
        for code in [5_i64, 500] {
            let mut staged = transaction(request(json!({})));
            assert_eq!(
                staged.stage(BlockingAddition::BannerTypes {
                    impression_index: 7,
                    values: &[code]
                }),
                Err(GeneralError::InvalidAction)
            );
        }
    }

    #[test]
    fn initial_whole_request_overflow_refuses_before_actions() {
        let input = request(json!({}));
        let bytes = serialized_json_bytes(&input).unwrap();
        let nodes = preflight(&input, u64::MAX, 128).unwrap().nodes;
        for bounds in [
            RequestConstructionLimits {
                max_nodes: nodes - 1,
                ..limits()
            },
            RequestConstructionLimits {
                max_serialized_bytes: bytes - 1,
                ..limits()
            },
        ] {
            assert!(matches!(
                RequestTransaction::begin(input.clone(), &SCOPE, None, bounds, true),
                Err(GeneralError::CapacityUnavailable)
            ));
        }
        for depth in [128_u32, 129] {
            let mut nested = json!(true);
            for _ in 1..depth {
                nested = Value::Array(vec![nested]);
            }
            let mut deep = request(json!({}));
            deep.other.insert("fake_opaque_sibling".into(), nested);
            assert_eq!(preflight(&deep, u64::MAX, 128).is_ok(), depth == 128);
            let result = RequestTransaction::begin(deep, &SCOPE, None, limits(), true);
            if depth == 128 {
                let mut staged = result.unwrap();
                staged
                    .stage(BlockingAddition::AppBundles(&["com.fake.app"]))
                    .unwrap();
                staged.finish(Ok(ReceiverDecision::Continue)).unwrap();
            } else {
                assert!(matches!(result, Err(GeneralError::CapacityUnavailable)));
            }
        }
    }
}
