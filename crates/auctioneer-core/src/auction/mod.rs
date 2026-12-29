//! Settings-first, resource-owning in-process auction boundary.

mod analytics;
pub mod audit;
mod operation;
mod prepare;
mod result;
mod services;

pub use analytics::{AnalyticsHost, AnalyticsStartError, PostEgressExecutor, PostEgressStart};
pub use audit::CompletionStatus;
pub use operation::PreparedAuction;
pub use prepare::{AuctionInput, prepare_auction};
pub(crate) use prepare::{MAX_AUCTION_BODY, disabled_from_overlay};
pub use result::{AuctionFailure, AuctionFailureReason, CompletedAuction, CompletedResponse};
pub use services::{
    AuctionFunding, AuctionResourceInputs, AuctionResourceProfile, AuctionServices,
    ModuleProfileError, SchemaAllowance,
};

#[cfg(any(test, feature = "test-support"))]
use crate::test_support::module_layouts::{LayoutFact, fact};

#[cfg(any(test, feature = "test-support"))]
pub(crate) const fn module_fixture_layouts() -> [LayoutFact; 14] {
    use crate::config::module_settings::RuntimeModuleSettings;

    const fn output_layout<F>(
        _function: fn(operation::PreparedAuction<'static>) -> F,
    ) -> LayoutFact {
        fact::<F>("prepared_run_future_embedded_already_funded")
    }

    [
        fact::<operation::PreparedState>("prepared_state_already_funded"),
        fact::<operation::PreparedModules>("prepared_modules"),
        fact::<operation::PreparedAuction<'static>>("prepared_auction_inline"),
        fact::<RuntimeModuleSettings>("runtime_module_settings_inline"),
        fact::<analytics::AnalyticsHost>("analytics_host"),
        fact::<analytics::AnalyticsAdmission>("analytics_admission_inline"),
        fact::<analytics::AnalyticsRecipient>("analytics_recipient"),
        fact::<analytics::AnalyticsPayload>("analytics_payload_inline"),
        fact::<analytics::PendingAnalytics>("pending_analytics_inline"),
        fact::<analytics::AnalyticsOperation>("analytics_operation_inline"),
        fact::<analytics::AnalyticsView<'static>>("analytics_view_borrowed"),
        fact::<result::CompletedAuction>("completed_auction_inline"),
        fact::<result::CompletedResponse>("completed_response_inline"),
        output_layout(operation::PreparedAuction::run),
    ]
}

#[cfg(any(test, feature = "test-support"))]
pub(crate) const fn module_future_layouts() -> [LayoutFact; 4] {
    analytics::module_future_layouts()
}
