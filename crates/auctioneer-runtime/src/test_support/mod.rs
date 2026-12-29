//! Shared test helpers without a process-wide allocator installation.

#![allow(
    clippy::expect_used,
    reason = "Assertion-based setup is intentional in test-only fixture APIs."
)]

use crate::FakeClock;

pub mod alloc_track;

/// Compiler layout only; constructs no clock, waiter or allocation.
#[must_use]
pub const fn fake_clock_layouts() -> [(&'static str, usize, usize); 1] {
    FakeClock::storage_layouts()
}
