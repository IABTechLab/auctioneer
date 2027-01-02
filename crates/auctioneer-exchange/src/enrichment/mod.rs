//! Private contextual transaction; live recipient/funding admission stays closed.

mod contextual;
pub(crate) mod execution;

/// Compiler layout only, not an allocation bound or execution authority.
#[cfg(any(test, feature = "test-support"))]
#[must_use]
pub const fn enrichment_layouts() -> [(&'static str, usize, usize); 1] {
    execution::layouts()
}
