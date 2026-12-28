//! Discovered analytics implementation owner. Response-completion funding is separate.

pub use crate::analytics_contract::{
    AnalyticsFactory, AnalyticsOutcome, AnalyticsProvider, AnalyticsRegistration, AnalyticsSummary,
};

include!(concat!(env!("OUT_DIR"), "/module_analytics.rs"));
