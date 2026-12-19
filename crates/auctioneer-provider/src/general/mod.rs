//! Discovered local policy implementation owner. Stage admission is separate.

pub use crate::general_contract::{
    AggregateActions, AggregateFacts, AttributeBlocks, AttributeMedia, AuctionDecision,
    BannerBlocks, BidderActions, BidderFacts, BlockingAddition, CandidateFacts, FinalFacts,
    GeneralError, GeneralFactory, GeneralModule, ImpressionFacts, OwnBlockingState,
    ProcessedActions, ProcessedFacts, RawResponseActions, RawResponseFacts, ReceiverDecision,
    ReceiverFacts, RequestedEntryFacts, RootBlocks,
};
pub use crate::general_membership::{GeneralMembership, GeneralMembershipError, GeneralSelection};

include!(concat!(env!("OUT_DIR"), "/module_general.rs"));
