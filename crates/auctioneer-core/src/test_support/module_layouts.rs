//! Compiler layout facts for the closed native module fixture, never resource bounds.
//!
//! These getters construct no owner, allocate no storage and poll no future.
//! Rows overlap: prepared-state and embedded run-future layouts already belong
//! to the existing construction/handler charge, not another Context addition.

use crate::auction::{module_fixture_layouts, module_future_layouts};
use std::mem::{align_of, size_of};

/// Static source label, requested layout size in bytes, and alignment in bytes.
pub type LayoutFact = (&'static str, usize, usize);

/// Layouts of the actual prepared, analytics and completed-result owners.
/// This reports compiler values without accepting a policy or qualification.
#[must_use]
pub const fn core() -> [LayoutFact; 14] {
    module_fixture_layouts()
}

/// Concrete closure/future layouts obtained before their Box type erasure.
/// The delivery future is embedded in the run future, not another heap charge.
#[must_use]
pub const fn analytics_futures() -> [LayoutFact; 4] {
    module_future_layouts()
}

#[must_use]
pub(crate) const fn fact<T>(label: &'static str) -> LayoutFact {
    (label, size_of::<T>(), align_of::<T>())
}
