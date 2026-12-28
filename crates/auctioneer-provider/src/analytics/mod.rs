//! Discovered analytics implementation owner. Response-completion funding is separate.

pub use crate::analytics_contract::{
    AnalyticsFactory, AnalyticsOutcome, AnalyticsProvider, AnalyticsRegistration, AnalyticsSummary,
};

include!(concat!(env!("OUT_DIR"), "/module_analytics.rs"));

/// Borrow linked declarations without constructing providers or granting activation.
#[must_use]
pub fn registrations() -> &'static [AnalyticsRegistration] {
    COMPILED_ANALYTICS.get(..0).unwrap_or(&[])
}
