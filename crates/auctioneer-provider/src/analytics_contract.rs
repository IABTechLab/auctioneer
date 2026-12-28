//! Minimal authorized terminal facts and pure post-response delivery contracts.

use crate::module_contract::ModuleError;
use crate::module_settings::analytics::SettingsMap;
use crate::sink::ModuleRequestSink;
use crate::{BidderHttpResponse, ConfiguredEndpoint};
use auctioneer_config::modules::{DataAccess, RecipientRequirements};
use std::time::Duration;

/// The accepted terminal category, not a mutable result or winner override.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AnalyticsOutcome {
    Bids,
    NoBid,
    GeneralRejected,
}

/// Counts of distinct requested receivers, not transport chunks.
/// A split receiver can be both successful and failed; those sets need not
/// partition attempts. Elapsed time is captured at the accepted terminal outcome.
/// Only the engine derives and funds this data after the authorization-union gate.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
pub struct AnalyticsSummary {
    outcome: AnalyticsOutcome,
    admitted: u32,
    attempted: u32,
    successful: u32,
    failed: u32,
    elapsed: Duration,
}

impl AnalyticsSummary {
    /// Validate counts without retaining a request, result or transport record.
    /// This constructor itself supplies no authorization or post-response owner.
    ///
    /// # Errors
    /// Refuses terminal counts above attempted, attempted above admitted, or
    /// any attempted work for a pre-dispatch General rejection.
    pub const fn new(
        outcome: AnalyticsOutcome,
        admitted: u32,
        attempted: u32,
        successful: u32,
        failed: u32,
        elapsed: Duration,
    ) -> Result<Self, ModuleError> {
        if successful > attempted
            || failed > attempted
            || attempted > admitted
            || matches!(outcome, AnalyticsOutcome::GeneralRejected) && attempted != 0
        {
            return Err(ModuleError::InvalidInput);
        }
        Ok(Self {
            outcome,
            admitted,
            attempted,
            successful,
            failed,
            elapsed,
        })
    }

    #[must_use]
    pub const fn outcome(&self) -> AnalyticsOutcome {
        self.outcome
    }
    #[must_use]
    pub const fn admitted(&self) -> u32 {
        self.admitted
    }
    #[must_use]
    pub const fn attempted(&self) -> u32 {
        self.attempted
    }
    #[must_use]
    pub const fn successful(&self) -> u32 {
        self.successful
    }
    #[must_use]
    pub const fn failed(&self) -> u32 {
        self.failed
    }
    #[must_use]
    pub const fn elapsed(&self) -> Duration {
        self.elapsed
    }
}

/// Pure delivery preparation/status reading; it cannot delay or alter a result.
pub trait AnalyticsProvider: Send + Sync {
    /// Construct from the already-authorized minimal summary, without host I/O.
    ///
    /// # Errors
    /// Reports a fixed failure; the engine discards uncommitted construction.
    fn make_requests(
        &self,
        facts: &AnalyticsSummary,
        remaining: Duration,
        sink: &mut ModuleRequestSink<'_, '_>,
    ) -> Result<(), ModuleError>;

    /// Read a fixed status through the existing sealed response contract.
    ///
    /// # Errors
    /// Reports a fixed failure without changing the completed auction result.
    fn read_status(
        &self,
        response: &BidderHttpResponse,
        remaining: Duration,
    ) -> Result<(), ModuleError>;
}

/// Instances borrow only their concrete settings, never a host service collection.
pub type AnalyticsFactory<S> = for<'cfg> fn(Option<&'cfg S>) -> Box<dyn AnalyticsProvider + 'cfg>;

/// A linked declaration, not qualification, authorization, funding or activation.
pub struct AnalyticsRegistration {
    pub key: &'static str,
    pub resource_contract: &'static str,
    pub data_access: DataAccess,
    pub recipient: RecipientRequirements<'static>,
    /// Resolve the exact admitted literal independently of provider construction.
    pub endpoint:
        for<'cfg> fn(Option<&'cfg SettingsMap>) -> Result<ConfiguredEndpoint<'cfg>, ModuleError>,
    /// Only the generated wrapper selects the owner's borrowed settings.
    pub factory: for<'cfg> fn(Option<&'cfg SettingsMap>) -> Box<dyn AnalyticsProvider + 'cfg>,
}

#[cfg(test)]
mod tests {
    use super::{AnalyticsOutcome, AnalyticsSummary};
    use crate::module_contract::ModuleError;
    use std::time::Duration;

    #[test]
    fn summary_retains_distinct_receiver_counts_including_overlapping_terminals() {
        let summary = AnalyticsSummary::new(
            AnalyticsOutcome::Bids,
            5,
            3,
            3,
            2,
            Duration::from_millis(17),
        )
        .unwrap();
        assert_eq!(summary.outcome(), AnalyticsOutcome::Bids);
        assert_eq!(summary.admitted(), 5);
        assert_eq!(summary.attempted(), 3);
        assert_eq!(summary.successful(), 3);
        assert_eq!(summary.failed(), 2);
        assert_eq!(summary.elapsed(), Duration::from_millis(17));
    }

    #[test]
    fn summary_refuses_each_independent_population_violation() {
        for (admitted, attempted, successful, failed) in [
            (2, 3, 0, 0),
            (3, 2, 3, 0),
            (3, 2, 0, 3),
            (0, 1, 0, 0),
            (1, 0, 1, 0),
            (1, 0, 0, 1),
        ] {
            assert_eq!(
                AnalyticsSummary::new(
                    AnalyticsOutcome::NoBid,
                    admitted,
                    attempted,
                    successful,
                    failed,
                    Duration::ZERO
                ),
                Err(ModuleError::InvalidInput)
            );
        }
    }

    #[test]
    fn summary_accepts_zero_max_and_unfinished_attempts_without_partitioning() {
        for outcome in [AnalyticsOutcome::Bids, AnalyticsOutcome::NoBid] {
            for (admitted, attempted, successful, failed) in [
                (0, 0, 0, 0),
                (4, 2, 0, 0),
                (u32::MAX, u32::MAX, u32::MAX, u32::MAX),
            ] {
                AnalyticsSummary::new(
                    outcome,
                    admitted,
                    attempted,
                    successful,
                    failed,
                    Duration::ZERO,
                )
                .unwrap();
            }
        }
    }

    #[test]
    fn general_rejection_is_pre_dispatch_even_with_admitted_receivers() {
        AnalyticsSummary::new(
            AnalyticsOutcome::GeneralRejected,
            7,
            0,
            0,
            0,
            Duration::from_millis(3),
        )
        .unwrap();
        assert_eq!(
            AnalyticsSummary::new(
                AnalyticsOutcome::GeneralRejected,
                7,
                1,
                0,
                0,
                Duration::from_millis(3)
            ),
            Err(ModuleError::InvalidInput)
        );
    }
}
