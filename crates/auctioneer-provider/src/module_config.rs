//! Borrowed owner-semantic module configuration validation.
//! Structural validation precedes these callbacks; activation is separately funded.

use std::{error::Error, fmt};

/// One owner-local view; inactive supplied settings must still be checked.
pub struct ModuleConfigInput<'a, S> {
    pub settings: Option<&'a S>,
    pub enabled: bool,
}

impl<S> Copy for ModuleConfigInput<'_, S> {}

impl<S> Clone for ModuleConfigInput<'_, S> {
    fn clone(&self) -> Self {
        *self
    }
}

/// Pure owner callback; it never constructs a provider or resolves a secret.
pub type ModuleConfigValidator<S> =
    for<'a> fn(ModuleConfigInput<'a, S>) -> Result<(), ModuleConfigError>;

/// Static identifiers only, never rejected values or provider-controlled text.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ModuleConfigError {
    pub field: &'static str,
    pub reason: &'static str,
}

impl fmt::Display for ModuleConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "module configuration invalid: {} ({})",
            self.field, self.reason
        )
    }
}

impl Error for ModuleConfigError {}

#[cfg(test)]
mod tests {
    use super::{ModuleConfigError, ModuleConfigInput, ModuleConfigValidator};

    struct FakeSettings {
        valid: bool,
    }

    #[test]
    fn semantic_callback_borrows_without_requiring_settings_clone_or_default() {
        fn validate(input: ModuleConfigInput<'_, FakeSettings>) -> Result<(), ModuleConfigError> {
            let reason = match (input.settings, input.enabled) {
                (Some(settings), _) if !settings.valid => Some("fake_invalid"),
                (None, true) => Some("fake_required"),
                (Some(_), _) | (None, false) => None,
            };
            reason.map_or(Ok(()), |identifier| {
                Err(ModuleConfigError {
                    field: "fake_field",
                    reason: identifier,
                })
            })
        }
        fn copy_input<T: Copy>(input: T) -> T {
            input
        }
        let callback: ModuleConfigValidator<FakeSettings> = validate;
        let invalid = FakeSettings { valid: false };
        let valid = FakeSettings { valid: true };
        let borrowed = ModuleConfigInput {
            settings: Some(&valid),
            enabled: false,
        };
        callback(copy_input(borrowed)).unwrap();
        callback(borrowed).unwrap();
        for enabled in [false, true] {
            assert_eq!(
                callback(ModuleConfigInput {
                    settings: Some(&invalid),
                    enabled
                }),
                Err(ModuleConfigError {
                    field: "fake_field",
                    reason: "fake_invalid"
                })
            );
            callback(ModuleConfigInput {
                settings: Some(&valid),
                enabled,
            })
            .unwrap();
        }
        assert_eq!(
            callback(ModuleConfigInput {
                settings: None,
                enabled: true
            }),
            Err(ModuleConfigError {
                field: "fake_field",
                reason: "fake_required"
            })
        );
        callback(ModuleConfigInput {
            settings: None,
            enabled: false,
        })
        .unwrap();
        assert!(!invalid.valid);
        assert!(valid.valid);
        let error = ModuleConfigError {
            field: "fake_field",
            reason: "fake_reason",
        };
        assert_eq!(
            error.to_string(),
            "module configuration invalid: fake_field (fake_reason)"
        );
        assert_eq!(
            size_of::<ModuleConfigError>(),
            2 * size_of::<&'static str>()
        );
    }
}
