//! Closed failures shared by the pure transmitting-role contracts.

use std::{error::Error, fmt};

/// Resolve the exact configured literal for authoring checks and admitted construction.
/// This pure callback borrows only the owner's concrete settings, never host services.
/// Configuration checks never construct a provider or grant runtime permission/funding.
/// Runtime construction still resolves only after permission/funding and before factory work.
pub type ModuleEndpointResolver<S> =
    for<'cfg> fn(Option<&'cfg S>) -> Result<crate::ConfiguredEndpoint<'cfg>, ModuleError>;

pub(crate) fn module_url_is_canonical(raw: &str, parsed: &url::Url) -> bool {
    raw == parsed.as_str()
}

/// Fixed failures, never provider text, rejected values or host diagnostics.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ModuleError {
    InvalidInput,
    InvalidResponse,
    ConstructionFailed,
    Unsupported,
}

impl fmt::Display for ModuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidInput => "module input invalid",
            Self::InvalidResponse => "module response invalid",
            Self::ConstructionFailed => "module construction failed",
            Self::Unsupported => "module operation unsupported",
        })
    }
}

impl Error for ModuleError {}

#[cfg(test)]
mod tests {
    use super::ModuleError;
    use std::error::Error;

    #[test]
    fn module_failures_have_only_the_four_fixed_diagnostics() {
        for (error, expected) in [
            (ModuleError::InvalidInput, "module input invalid"),
            (ModuleError::InvalidResponse, "module response invalid"),
            (
                ModuleError::ConstructionFailed,
                "module construction failed",
            ),
            (ModuleError::Unsupported, "module operation unsupported"),
        ] {
            assert_eq!(error.to_string(), expected);
            let _: &dyn Error = &error;
        }
    }
}
