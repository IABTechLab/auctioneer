//! Role-aware host transport over the existing bounded outbound call shape.

use crate::fanout::{BidderCall, BidderCallResult, FanoutInternalError};
use async_trait::async_trait;
use auctioneer_config_data::modules::Role;
use auctioneer_runtime::MonotonicInstant;

/// Host transport for an already-authorized and funded transmitting module.
///
/// The historical call/response type names carry no bidder identity. `role`
/// and the linked `key` identify the recipient without registering a bidder.
/// Only Enrichment and Analytics may transmit; General must be refused before
/// any transport work. This port grants no permission or resource qualification.
/// Implementations use the host's existing client and capacity owners.
#[async_trait(?Send)]
pub trait ModuleTransport: Send + Sync {
    /// Dispatch a bounded batch under one absolute stage cutoff.
    ///
    /// Calls arrive finalized, with their existing per-call response caps.
    /// The host must retain those caps, preserve positional results, and never
    /// re-anchor the cutoff while waiting for shared stream capacity. Dropping
    /// the future releases guest ownership and prevents further dispatch; it
    /// does not promise nonreceipt of an already-dispatched request.
    ///
    /// # Errors
    /// Refuses General or unavailable host transport with
    /// `FanoutInternalError::NoOutboundCapability`. Orchestration errors use the
    /// existing fixed failure vocabulary; per-call failures remain positional.
    async fn send_all(
        &self,
        role: Role,
        key: &'static str,
        calls: Vec<BidderCall>,
        cutoff: MonotonicInstant,
    ) -> Result<Vec<BidderCallResult>, FanoutInternalError>;
}

#[cfg(test)]
mod tests {
    use super::ModuleTransport;

    #[test]
    fn module_transport_is_object_safe_and_shares_host_thread_bounds() {
        fn accept(_transport: &dyn ModuleTransport) {}
        fn send_sync<T: Send + Sync>() {}

        let _: fn(&dyn ModuleTransport) = accept;
        send_sync::<&dyn ModuleTransport>();
    }
}
