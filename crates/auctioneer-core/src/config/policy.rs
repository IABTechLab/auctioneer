//! Shared policy models composed with this build's bidder-owned settings.

use auctioneer_config::policy::OperatorPolicy as SharedOperatorPolicy;
pub use auctioneer_config::policy::*;
use auctioneer_provider::BidderSettings;
use auctioneer_provider::module_settings::ModulePolicy;

/// Shared policy composed with the discovered bidder settings aggregate.
pub type OperatorPolicy = SharedOperatorPolicy<BidderSettings, ModulePolicy>;
