//! Pure contextual preparation and sealed response decoding, never host I/O.

use crate::contextual::{ContextualFacts, ContextualPatch};
use crate::module_contract::ModuleError;
use crate::module_settings::enrichment::SettingsMap;
use crate::sink::ModuleRequestSink;
use crate::{BidderHttpResponse, ConfiguredEndpoint};
use auctioneer_config::modules::{DataAccess, RecipientRequirements};
use std::time::Duration;

/// An admitted recipient may construct requests and propose a fill-only patch.
/// The engine alone owns authorization, funding, dispatch and patch commit.
pub trait EnrichmentProvider: Send + Sync {
    /// Construct within the engine-bound destination and remaining allowance.
    ///
    /// # Errors
    /// Reports a fixed failure; the engine discards uncommitted construction.
    fn make_requests(
        &self,
        facts: &ContextualFacts<'_>,
        remaining: Duration,
        sink: &mut ModuleRequestSink<'_, '_>,
    ) -> Result<(), ModuleError>;

    /// Decode only through the response's existing byte/node/decode seal.
    ///
    /// # Errors
    /// Reports a fixed failure; no patch is committed on failure.
    fn make_patch(
        &self,
        response: &BidderHttpResponse,
        remaining: Duration,
    ) -> Result<ContextualPatch, ModuleError>;
}

/// Instances borrow only their concrete settings, not an authoring publication.
pub type EnrichmentFactory<S> = for<'cfg> fn(Option<&'cfg S>) -> Box<dyn EnrichmentProvider + 'cfg>;

/// A linked declaration, not qualification, authorization, funding or activation.
pub struct EnrichmentRegistration {
    pub key: &'static str,
    pub resource_contract: &'static str,
    pub data_access: DataAccess,
    pub recipient: RecipientRequirements<'static>,
    /// Resolve the exact admitted literal independently of provider construction.
    pub endpoint:
        for<'cfg> fn(Option<&'cfg SettingsMap>) -> Result<ConfiguredEndpoint<'cfg>, ModuleError>,
    /// Only the generated wrapper selects the owner's borrowed settings.
    pub factory: for<'cfg> fn(Option<&'cfg SettingsMap>) -> Box<dyn EnrichmentProvider + 'cfg>,
}
