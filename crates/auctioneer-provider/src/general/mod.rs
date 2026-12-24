//! Discovered local policy implementation owner. Stage admission is separate.

pub use crate::general_contract::{
    AggregateActions, AggregateFacts, AttributeBlocks, AttributeMedia, AuctionDecision,
    BannerBlocks, BidderActions, BidderFacts, BlockingAddition, CandidateFacts, FinalFacts,
    GeneralError, GeneralFactory, GeneralModule, GeneralRegistration, GeneralStageRegistration,
    ImpressionFacts, OwnBlockingState, ProcessedActions, ProcessedFacts, RawResponseActions,
    RawResponseFacts, ReceiverDecision, ReceiverFacts, RequestedEntryFacts, RootBlocks,
};
pub use crate::general_membership::{GeneralMembership, GeneralMembershipError, GeneralSelection};
pub use crate::general_plan::GeneralPlan;

include!(concat!(env!("OUT_DIR"), "/module_general.rs"));

/// Borrow linked declarations without constructing providers or granting activation.
#[must_use]
pub fn registrations() -> &'static [GeneralRegistration] {
    COMPILED_GENERAL
}
