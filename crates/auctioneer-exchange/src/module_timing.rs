//! Pure deadline arithmetic, not host qualification or module activation.

use auctioneer_runtime::MonotonicInstant;
use std::time::Duration;

/// Fixed failures without operator values or provider diagnostics.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ModuleTimingError {
    Expired,
    InvalidSettings,
    WindowUnavailable,
    ClockRegressed,
    ConstructionAllowanceExceeded,
    AdvertisedWindowExceeded,
}

/// One batch's construction-entry stamp; never reset it per receiver.
/// A successful fence is not permission to await or do unbounded work afterward.
#[must_use = "check the original batch stamp immediately before dispatch"]
pub struct EnrichedConstruction {
    bidder_visible_tmax_ms: u32,
}

/// Find a strictly future stage cutoff while preserving both remaining reserves.
///
/// # Errors
/// Refuses expiry, zero settings and an unavailable representable stage window.
pub fn request_stage_cutoff(
    _deadline: MonotonicInstant,
    _now: MonotonicInstant,
    _minimum_bidder_window: Duration,
    _construction_allowance: Duration,
) -> Result<MonotonicInstant, ModuleTimingError> {
    Err(ModuleTimingError::WindowUnavailable)
}

impl EnrichedConstruction {
    /// Stamp only after an enrichment invocation, including failed invocations.
    /// Denied, configured-only and skipped modules must use the existing path.
    ///
    /// # Errors
    /// Refuses expiry, zero settings or the absence of a protected positive window.
    pub fn at_entry(
        _deadline: MonotonicInstant,
        _now: MonotonicInstant,
        _minimum_bidder_window: Duration,
        _construction_allowance: Duration,
        _existing_bidder_visible_tmax_ms: u32,
    ) -> Result<Self, ModuleTimingError> {
        Err(ModuleTimingError::WindowUnavailable)
    }

    /// The single integer-millisecond stamp for every constructed receiver.
    #[must_use]
    pub fn bidder_visible_tmax_ms(&self) -> u32 {
        self.bidder_visible_tmax_ms
    }

    /// Consume the stamp at the final no-await, bounded dispatch fence.
    ///
    /// # Errors
    /// Refuses expiry, reversed time, exceeded construction or overadvertised time.
    pub fn check_dispatch(self, _now: MonotonicInstant) -> Result<u32, ModuleTimingError> {
        Err(ModuleTimingError::WindowUnavailable)
    }
}

/// Anchor the one total analytics deadline to successful response completion.
/// This does not establish productive host lifetime, funding or authorization.
///
/// # Errors
/// Refuses an expired host lifetime or zero duration. Cap before adding so an
/// overflowing uncapped duration cannot reject a representable host deadline.
pub fn analytics_deadline(
    _completed_at: MonotonicInstant,
    _host_deadline: MonotonicInstant,
    _total_lifetime: Duration,
) -> Result<MonotonicInstant, ModuleTimingError> {
    Err(ModuleTimingError::WindowUnavailable)
}

#[cfg(test)]
mod tests {
    use super::{
        EnrichedConstruction, ModuleTimingError, analytics_deadline, request_stage_cutoff,
    };
    use auctioneer_runtime::MonotonicInstant;
    use std::time::Duration;

    fn after(start: MonotonicInstant, microseconds: u64) -> MonotonicInstant {
        start
            .checked_add(Duration::from_micros(microseconds))
            .unwrap()
    }

    #[test]
    fn stage_cutoff_preserves_independently_varied_bidder_and_construction_reserves() {
        let start = MonotonicInstant::now();
        let deadline = after(start, 1_000_000);
        for (minimum, construction, expected) in
            [(80, 30, 890_000), (40, 30, 930_000), (80, 10, 910_000)]
        {
            assert_eq!(
                request_stage_cutoff(
                    deadline,
                    start,
                    Duration::from_millis(minimum),
                    Duration::from_millis(construction)
                ),
                Ok(after(start, expected)),
            );
        }
    }

    #[test]
    fn request_work_requires_time_strictly_before_its_reserved_cutoff() {
        let start = MonotonicInstant::now();
        let deadline = after(start, 1_000_000);
        for (elapsed, expected) in [
            (889_999, Ok(after(start, 890_000))),
            (890_000, Err(ModuleTimingError::WindowUnavailable)),
            (890_001, Err(ModuleTimingError::WindowUnavailable)),
            (1_000_000, Err(ModuleTimingError::Expired)),
        ] {
            assert_eq!(
                request_stage_cutoff(
                    deadline,
                    after(start, elapsed),
                    Duration::from_millis(80),
                    Duration::from_millis(30)
                ),
                expected
            );
        }
    }

    #[test]
    fn expiry_precedes_invalid_settings_in_both_request_calculations() {
        let start = MonotonicInstant::now();
        let deadline = after(start, 1_000);
        for now in [deadline, after(deadline, 1)] {
            assert_eq!(
                request_stage_cutoff(deadline, now, Duration::ZERO, Duration::ZERO),
                Err(ModuleTimingError::Expired)
            );
            assert!(matches!(
                EnrichedConstruction::at_entry(deadline, now, Duration::ZERO, Duration::ZERO, 0),
                Err(ModuleTimingError::Expired)
            ));
        }
    }

    #[test]
    fn each_zero_reserve_refuses_and_oversized_reserves_cannot_wrap() {
        let start = MonotonicInstant::now();
        let deadline = after(start, 1_000_000);
        for (minimum, construction, expected) in [
            (
                Duration::ZERO,
                Duration::from_millis(30),
                ModuleTimingError::InvalidSettings,
            ),
            (
                Duration::from_millis(80),
                Duration::ZERO,
                ModuleTimingError::InvalidSettings,
            ),
            (
                Duration::MAX,
                Duration::from_millis(30),
                ModuleTimingError::WindowUnavailable,
            ),
            (
                Duration::from_millis(80),
                Duration::MAX,
                ModuleTimingError::WindowUnavailable,
            ),
        ] {
            assert_eq!(
                request_stage_cutoff(deadline, start, minimum, construction),
                Err(expected)
            );
            assert!(
                matches!(EnrichedConstruction::at_entry(deadline, start, minimum, construction, 900), Err(error) if error == expected)
            );
        }
    }

    #[test]
    fn construction_stamp_rounds_down_and_never_raises_existing_advertised_time() {
        let start = MonotonicInstant::now();
        let deadline = after(start, 1_000_999);
        for (existing, expected) in [(900, 770), (600, 600), (u32::MAX, 770)] {
            let stamp = EnrichedConstruction::at_entry(
                deadline,
                after(start, 200_000),
                Duration::from_millis(80),
                Duration::from_millis(30),
                existing,
            )
            .unwrap();
            assert_eq!(stamp.bidder_visible_tmax_ms(), expected);
        }
    }

    #[test]
    fn construction_caps_a_large_representable_window_before_narrowing_to_u32() {
        let start = MonotonicInstant::now();
        let large_ms = u64::from(u32::MAX) + 1_000;
        let stamp = EnrichedConstruction::at_entry(
            after(start, large_ms * 1_000),
            start,
            Duration::from_millis(80),
            Duration::from_millis(30),
            u32::MAX,
        )
        .unwrap();
        assert_eq!(stamp.bidder_visible_tmax_ms(), u32::MAX);
    }

    #[test]
    fn a_positive_submillisecond_window_cannot_advertise_zero_or_round_up() {
        let start = MonotonicInstant::now();
        assert!(matches!(
            EnrichedConstruction::at_entry(
                after(start, 1_000),
                start,
                Duration::from_micros(200),
                Duration::from_micros(500),
                1,
            ),
            Err(ModuleTimingError::WindowUnavailable)
        ));
    }

    #[test]
    fn protected_physical_window_is_independent_of_the_smaller_advertised_window() {
        let start = MonotonicInstant::now();
        let deadline = after(start, 1_000_000);
        for existing in [40, 80, 200] {
            let stamp = EnrichedConstruction::at_entry(
                deadline,
                after(start, 890_000),
                Duration::from_millis(80),
                Duration::from_millis(30),
                existing,
            )
            .unwrap();
            assert_eq!(stamp.bidder_visible_tmax_ms(), existing.min(80));
        }
        for (elapsed, existing) in [(890_001, 200), (890_000, 0)] {
            assert!(matches!(
                EnrichedConstruction::at_entry(
                    deadline,
                    after(start, elapsed),
                    Duration::from_millis(80),
                    Duration::from_millis(30),
                    existing
                ),
                Err(ModuleTimingError::WindowUnavailable)
            ));
        }
    }

    #[test]
    fn shorter_original_cutoffs_cannot_be_replaced_by_a_fresh_auction_window() {
        let start = MonotonicInstant::now();
        let deadline = after(start, 500_000);
        let stamp = EnrichedConstruction::at_entry(
            deadline,
            after(start, 100_000),
            Duration::from_millis(80),
            Duration::from_millis(30),
            900,
        )
        .unwrap();
        assert_eq!(stamp.bidder_visible_tmax_ms(), 370);
        assert_eq!(stamp.check_dispatch(after(start, 130_000)), Ok(370));
    }

    #[test]
    fn the_dispatch_fence_accepts_equality_and_rejects_one_microsecond_over_allowance() {
        let start = MonotonicInstant::now();
        let deadline = after(start, 1_000_000);
        for (elapsed, expected) in [
            (229_999, Ok(770)),
            (230_000, Ok(770)),
            (
                230_001,
                Err(ModuleTimingError::ConstructionAllowanceExceeded),
            ),
            (1_000_000, Err(ModuleTimingError::Expired)),
        ] {
            let stamp = EnrichedConstruction::at_entry(
                deadline,
                after(start, 200_000),
                Duration::from_millis(80),
                Duration::from_millis(30),
                900,
            )
            .unwrap();
            assert_eq!(stamp.check_dispatch(after(start, elapsed)), expected);
        }
    }

    #[test]
    fn a_dispatch_fence_cannot_rewind_the_construction_entry_instant() {
        let start = MonotonicInstant::now();
        let stamp = EnrichedConstruction::at_entry(
            after(start, 1_000_000),
            after(start, 200_000),
            Duration::from_millis(80),
            Duration::from_millis(30),
            900,
        )
        .unwrap();
        assert_eq!(
            stamp.check_dispatch(after(start, 199_999)),
            Err(ModuleTimingError::ClockRegressed)
        );
    }

    #[test]
    fn the_fence_independently_checks_advertised_time_without_rewriting_it() {
        let start = MonotonicInstant::now();
        let mut stamp = EnrichedConstruction::at_entry(
            after(start, 1_000_000),
            after(start, 200_000),
            Duration::from_millis(80),
            Duration::from_millis(30),
            900,
        )
        .unwrap();
        assert_eq!(stamp.bidder_visible_tmax_ms(), 770);
        stamp.bidder_visible_tmax_ms = 800;
        assert_eq!(
            stamp.check_dispatch(after(start, 201_000)),
            Err(ModuleTimingError::AdvertisedWindowExceeded)
        );
    }

    #[test]
    fn analytics_uses_response_completion_and_the_shorter_host_lifetime() {
        let start = MonotonicInstant::now();
        let completed = after(start, 100_000);
        for (host_end, expected) in [(200_000, 140_000), (120_000, 120_000), (140_000, 140_000)] {
            assert_eq!(
                analytics_deadline(completed, after(start, host_end), Duration::from_millis(40)),
                Ok(after(start, expected))
            );
        }
    }

    #[test]
    fn analytics_refuses_expiry_and_zero_but_caps_before_adding_an_extreme_lifetime() {
        let start = MonotonicInstant::now();
        assert_eq!(
            analytics_deadline(start, start, Duration::ZERO),
            Err(ModuleTimingError::Expired)
        );
        assert_eq!(
            analytics_deadline(start, after(start, 1_000), Duration::ZERO),
            Err(ModuleTimingError::InvalidSettings)
        );
        assert_eq!(
            analytics_deadline(start, after(start, 1_000), Duration::MAX),
            Ok(after(start, 1_000))
        );
    }
}
