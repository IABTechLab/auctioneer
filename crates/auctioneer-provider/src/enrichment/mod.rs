//! Discovered enrichment implementation owner. Runtime activation is separate.

pub use crate::contextual::{
    ContentContext, ContentContextError, ContextualFacts, ContextualPatch,
};
pub use crate::enrichment_contract::{
    EnrichmentFactory, EnrichmentProvider, EnrichmentRegistration,
};

include!(concat!(env!("OUT_DIR"), "/module_enrichment.rs"));

/// Borrow linked declarations without constructing providers or granting activation.
#[must_use]
pub fn registrations() -> &'static [EnrichmentRegistration] {
    COMPILED_ENRICHMENT.get(..0).unwrap_or(&[])
}
