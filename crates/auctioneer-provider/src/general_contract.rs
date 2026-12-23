//! Pure local policy contracts. The engine constructs, funds and commits stages.

use crate::module_settings::general::SettingsMap;
use auctioneer_config::modules::{GeneralFactRequirement, GeneralStage};
use auctioneer_config_data::types::MediaType;

/// Fixed failures; neither provider text nor rejected values cross this seam.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GeneralError {
    UnsupportedStage,
    MissingRequiredFact,
    InvalidAction,
    TaxonomyConflict,
    CapacityUnavailable,
}

/// A module never selects or replaces the engine's winner.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AuctionDecision {
    Continue,
    RejectAuction,
}

/// This requested receiver includes every later chunk of its adapter requests.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReceiverDecision {
    Continue,
    RejectReceiver,
}

/// Prevalidated, permitted blocking facts; absent is not present-empty.
/// Allowed-category conflicts stay engine-internal, not module-visible.
pub struct RootBlocks<'a> {
    pub advertiser_domains: Option<&'a [&'a str]>,
    pub app_bundles: Option<&'a [&'a str]>,
    pub categories: Option<&'a [&'a str]>,
    pub taxonomy: Option<i64>,
}

/// Restrictions on an existing banner, never permission to create a banner.
pub struct BannerBlocks<'a> {
    pub types: Option<&'a [i64]>,
    pub attributes: Option<&'a [i64]>,
}

/// Restrictions on an existing video/audio object.
pub struct AttributeBlocks<'a> {
    pub attributes: Option<&'a [i64]>,
}

/// Only normalized format presence and existing restriction facts are exposed.
pub struct ImpressionFacts<'a> {
    pub original_index: usize,
    pub banner: Option<BannerBlocks<'a>>,
    pub video: Option<AttributeBlocks<'a>>,
    pub audio: Option<AttributeBlocks<'a>>,
    pub has_native: bool,
}

/// Original immutable plan/alias attribution; never resolve an alias again.
pub struct ReceiverFacts<'a> {
    pub original_index: usize,
    pub requested: &'a str,
    pub canonical: &'a str,
}

/// One existing requested receiver/impression membership, never a synthesized pair.
/// Earlier filtering does not renumber this entry or its original receiver.
pub struct RequestedEntryFacts<'a> {
    pub original_index: usize,
    pub receiver: ReceiverFacts<'a>,
    /// Original `ImpressionFacts::original_index`, not a stage-slice position.
    pub impression_index: usize,
}

/// Scoped decoded facts, not a bid, creative, price or unrestricted response.
/// The engine validates codes/shapes before constructing this projection.
pub struct CandidateFacts<'a> {
    pub original_index: usize,
    pub receiver: ReceiverFacts<'a>,
    /// Original `ImpressionFacts::original_index`, not a stage-slice position.
    pub impression_index: usize,
    pub media: MediaType,
    pub advertiser_domains: Option<&'a [&'a str]>,
    pub categories: Option<&'a [&'a str]>,
    pub taxonomy: Option<i64>,
    pub attributes: Option<&'a [i64]>,
    pub deal_id: Option<&'a str>,
}

/// Only this module's funded effective blocking state for this original receiver.
/// The engine filters state to the stage's authorization before exposing it.
pub struct OwnBlockingState<'a> {
    pub receiver_index: usize,
    pub root: RootBlocks<'a>,
    pub impressions: &'a [ImpressionFacts<'a>],
}

/// Processed-request facts before RTD and projection charging.
pub struct ProcessedFacts<'a> {
    pub root: RootBlocks<'a>,
    pub impressions: &'a [ImpressionFacts<'a>],
    pub requested_entries: &'a [RequestedEntryFacts<'a>],
}

/// Only this receiver's already scrubbed/projected facts.
pub struct BidderFacts<'a> {
    pub receiver: ReceiverFacts<'a>,
    pub root: RootBlocks<'a>,
    pub impressions: &'a [ImpressionFacts<'a>],
}

/// PBS-named raw response stage; no raw bytes or JSON are exposed.
pub struct RawResponseFacts<'a> {
    pub receiver: ReceiverFacts<'a>,
    pub candidates: &'a [CandidateFacts<'a>],
    pub blocking_state: Option<&'a OwnBlockingState<'a>>,
}

/// Validated candidate facts before the engine's normal selection.
pub struct AggregateFacts<'a> {
    pub candidates: &'a [CandidateFacts<'a>],
    pub blocking_states: &'a [OwnBlockingState<'a>],
}

/// Engine-selected facts only; there is no response mutation capability.
pub struct FinalFacts<'a> {
    pub selected: &'a [CandidateFacts<'a>],
}

/// Only these existing media objects have the declared blocking write set.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AttributeMedia {
    Banner,
    Video,
    Audio,
}

/// Untrusted typed proposals, not validated patches or funding receipts.
/// The engine checks code semantics, scope, monotonicity and capacity atomically.
pub enum BlockingAddition<'a> {
    AdvertiserDomains(&'a [&'a str]),
    AppBundles(&'a [&'a str]),
    Categories {
        taxonomy: i64,
        values: &'a [&'a str],
    },
    BannerTypes {
        /// Original `ImpressionFacts::original_index`, not a stage-slice position.
        impression_index: usize,
        values: &'a [i64],
    },
    MediaAttributes {
        /// Original `ImpressionFacts::original_index`, not a stage-slice position.
        impression_index: usize,
        media: AttributeMedia,
        values: &'a [i64],
    },
}

/// Engine-owned staged actions, not a replaceable handle or commit capability.
/// Every refusal taints the whole transaction, including ignored operation errors.
pub trait ProcessedActions {
    /// Propose only monotonic restrictions under the declared taxonomy rules.
    ///
    /// # Errors
    /// Refuses malformed, conflicting, out-of-scope or unfunded additions.
    fn add_blocking(&mut self, change: BlockingAddition<'_>) -> Result<(), GeneralError>;

    /// Intersect original receiver/impression entry indices, preserving ancestry.
    ///
    /// # Errors
    /// Refuses invalid indices, exhausted capacity or an already refused action.
    fn restrict_to(&mut self, indices: &[usize]) -> Result<(), GeneralError>;

    /// Remove only named receiver/impression entries, never discover or restore one.
    ///
    /// # Errors
    /// Refuses invalid indices, exhausted capacity or an already refused action.
    fn exclude(&mut self, indices: &[usize]) -> Result<(), GeneralError>;
}

/// Engine-owned receiver-local blocking staging, never bidder parameters or IDs.
pub trait BidderActions {
    /// Propose additions to this receiver's existing fields only.
    ///
    /// # Errors
    /// Refuses malformed, conflicting, out-of-scope or unfunded additions.
    fn add_blocking(&mut self, change: BlockingAddition<'_>) -> Result<(), GeneralError>;
}

/// Engine-owned selection over one receiver's decoded candidates across chunks.
pub trait RawResponseActions {
    /// Intersect original candidate indices without reordering or resurrection.
    ///
    /// # Errors
    /// Refuses invalid indices, exhausted capacity or an already refused action.
    fn restrict_to(&mut self, indices: &[usize]) -> Result<(), GeneralError>;

    /// Remove only named candidates in this receiver's scope.
    ///
    /// # Errors
    /// Refuses invalid indices, exhausted capacity or an already refused action.
    fn exclude(&mut self, indices: &[usize]) -> Result<(), GeneralError>;
}

/// Engine-owned selection over validated aggregate candidates, not a reducer.
pub trait AggregateActions {
    /// Intersect original aggregate indices without reordering or resurrection.
    ///
    /// # Errors
    /// Refuses invalid indices, exhausted capacity or an already refused action.
    fn restrict_to(&mut self, indices: &[usize]) -> Result<(), GeneralError>;

    /// Remove only named existing aggregate candidates.
    ///
    /// # Errors
    /// Refuses invalid indices, exhausted capacity or an already refused action.
    fn exclude(&mut self, indices: &[usize]) -> Result<(), GeneralError>;
}

/// Pure, synchronous local policy. No I/O, SDK services or mutable auction object.
/// All stages are explicit; unsupported methods must return `UnsupportedStage`.
/// Public records themselves grant no authorization, funding or activation.
pub trait GeneralModule: Send + Sync {
    /// Restrict the authorized processed request before RTD/projection charging.
    ///
    /// # Errors
    /// Reports callback failure; discard this invocation's entire staged action.
    fn processed_auction_request(
        &self,
        facts: &ProcessedFacts<'_>,
        actions: &mut dyn ProcessedActions,
    ) -> Result<AuctionDecision, GeneralError>;

    /// Restrict only this receiver after scrub/legacy projection and before schema.
    ///
    /// # Errors
    /// Reports callback failure; discard staged additions and keep this receiver.
    fn bidder_request(
        &self,
        facts: &BidderFacts<'_>,
        actions: &mut dyn BidderActions,
    ) -> Result<ReceiverDecision, GeneralError>;

    /// Select only decoded candidates from this requested receiver.
    ///
    /// # Errors
    /// Reports callback failure; discard the staged mask and keep input candidates.
    fn raw_bidder_response(
        &self,
        facts: &RawResponseFacts<'_>,
        actions: &mut dyn RawResponseActions,
    ) -> Result<(), GeneralError>;

    /// Restrict validated candidates without overriding normal winner selection.
    ///
    /// # Errors
    /// Reports callback failure; discard this mask and retain the existing input.
    fn all_processed_bid_responses(
        &self,
        facts: &AggregateFacts<'_>,
        actions: &mut dyn AggregateActions,
    ) -> Result<(), GeneralError>;

    /// Observe the engine result before serialization, without mutation or veto.
    ///
    /// # Errors
    /// Reports callback failure without changing the selected engine result.
    fn auction_response(&self, facts: &FinalFacts<'_>) -> Result<(), GeneralError>;
}

/// Owner-typed construction after authorization and funding, never during validation.
/// The instance can borrow only its concrete settings, not another settings map.
pub type GeneralFactory<S> = for<'cfg> fn(Option<&'cfg S>) -> Box<dyn GeneralModule + 'cfg>;

/// A linked owner declaration, not qualification, authorization or funding.
/// List order in operator policy, not registration order, selects invocation order.
pub struct GeneralRegistration {
    pub key: &'static str,
    pub resource_contract: &'static str,
    pub stages: &'static [GeneralStageRegistration],
    /// Only the generated wrapper may select an owner's borrowed settings.
    /// The engine must establish every admission gate before construction.
    pub factory: for<'cfg> fn(Option<&'cfg SettingsMap>) -> Box<dyn GeneralModule + 'cfg>,
}

/// One immutable stage declaration, shared by admission and invocation.
#[derive(Debug, serde::Serialize)]
pub struct GeneralStageRegistration {
    pub stage: GeneralStage,
    pub facts: &'static [GeneralFactRequirement],
    pub may_add_blocking: bool,
}
