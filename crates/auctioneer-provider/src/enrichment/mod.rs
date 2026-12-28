//! Discovered enrichment implementation owner. Runtime activation is separate.

pub use crate::contextual::{
    ContentContext, ContentContextError, ContextualFacts, ContextualPatch,
};
pub use crate::enrichment_contract::{
    EnrichmentFactory, EnrichmentProvider, EnrichmentRegistration,
};

include!(concat!(env!("OUT_DIR"), "/module_enrichment.rs"));
