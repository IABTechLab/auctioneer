//! One analytics recipient fixture, excluded from normal serving discovery.

mod request;
mod response;

use crate::analytics::{AnalyticsProvider, AnalyticsSummary};
use crate::module_contract::ModuleError;
use crate::sink::ModuleRequestSink;
use crate::{BidderHttpResponse, ConfiguredEndpoint, ModuleConfigError, ModuleConfigInput};
use std::time::Duration;

/// Borrow only the generated owner's concrete endpoint and test sentinel flag.
#[derive(Clone, Copy, Default)]
pub struct FakeAnalyticsSettingsView<'cfg> {
    pub endpoint: Option<&'cfg str>,
    pub forbid_construction: bool,
}

/// Closed owned summary assertions and independent construction failures.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AnalyticsRequest {
    Send,
    Expect {
        summary: AnalyticsSummary,
        remaining: Duration,
    },
    Fail(ModuleError),
    SendThenFail(ModuleError),
}

/// Decode the sealed fixture acknowledgement, or return an independent failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AnalyticsResponse {
    Decode { remaining: Option<Duration> },
    Fail(ModuleError),
}

/// Request-local controls only; no closure, global state, raw map or host service.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FakeAnalyticsProgram {
    Run {
        request: AnalyticsRequest,
        response: AnalyticsResponse,
    },
    ForbidConstruction,
}

struct FakeAnalytics<'cfg> {
    settings: FakeAnalyticsSettingsView<'cfg>,
    program: FakeAnalyticsProgram,
}

/// Pure semantic validation, including supplied inactive endpoint settings.
///
/// # Errors
/// Refuses invalid supplied endpoints and enabled recipients without endpoints.
pub fn validate_config(
    input: ModuleConfigInput<'_, FakeAnalyticsSettingsView<'_>>,
) -> Result<(), ModuleConfigError> {
    let endpoint = input.settings.and_then(|settings| settings.endpoint);
    if let Some(value) = endpoint {
        checked_endpoint(value).map_err(|_reason| ModuleConfigError {
            field: "endpoint",
            reason: "invalid_endpoint",
        })?;
    } else if input.enabled {
        return Err(ModuleConfigError {
            field: "endpoint",
            reason: "required",
        });
    }
    Ok(())
}

fn checked_endpoint(value: &str) -> Result<ConfiguredEndpoint<'_>, ModuleError> {
    ConfiguredEndpoint::new(value).map_err(|_error| ModuleError::InvalidInput)
}

/// Resolve the borrowed literal without constructing a provider or payload.
///
/// # Errors
/// Refuses absent or invalid endpoints with the fixed `InvalidInput` failure.
pub fn configured_endpoint<'cfg>(
    settings: Option<&'cfg FakeAnalyticsSettingsView<'_>>,
) -> Result<ConfiguredEndpoint<'cfg>, ModuleError> {
    checked_endpoint(
        settings
            .and_then(|value| value.endpoint)
            .ok_or(ModuleError::InvalidInput)?,
    )
}

/// A settings-borrowing factory with an observable nonempty delivery program.
///
/// # Panics
/// Panics with the fixed test sentinel only when construction is forbidden.
#[must_use]
pub fn create_analytics<'cfg>(
    settings: Option<&'cfg FakeAnalyticsSettingsView<'_>>,
) -> Box<dyn AnalyticsProvider + 'cfg> {
    create_analytics_with_program(
        settings.copied().unwrap_or_default(),
        FakeAnalyticsProgram::Run {
            request: AnalyticsRequest::Send,
            response: AnalyticsResponse::Decode { remaining: None },
        },
    )
}

/// Borrow the child owner's endpoint and move its closed program into one instance.
///
/// # Panics
/// Panics with `fake_analytics_forbidden_construction` for the explicit sentinel.
#[must_use]
pub fn create_analytics_with_program(
    settings: FakeAnalyticsSettingsView<'_>,
    program: FakeAnalyticsProgram,
) -> Box<dyn AnalyticsProvider + '_> {
    forbid_construction(
        settings.forbid_construction || matches!(program, FakeAnalyticsProgram::ForbidConstruction),
    );
    Box::new(FakeAnalytics { settings, program })
}

#[expect(clippy::panic, reason = "test-only forbidden construction oracle")]
fn forbid_construction(forbidden: bool) {
    if forbidden {
        panic!("fake_analytics_forbidden_construction");
    }
}

impl AnalyticsProvider for FakeAnalytics<'_> {
    fn make_requests(
        &self,
        facts: &AnalyticsSummary,
        remaining: Duration,
        sink: &mut ModuleRequestSink<'_>,
    ) -> Result<(), ModuleError> {
        // Tests-first scaffold: positive controls require actual sink output.
        let _ = (self.settings, &self.program, facts, remaining, sink);
        Err(ModuleError::Unsupported)
    }

    fn read_status(
        &self,
        response: &BidderHttpResponse,
        remaining: Duration,
    ) -> Result<(), ModuleError> {
        let _ = (self.settings, &self.program, response, remaining);
        Err(ModuleError::Unsupported)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        FakeAnalyticsProgram, FakeAnalyticsSettingsView, configured_endpoint, create_analytics,
        create_analytics_with_program, validate_config,
    };
    use crate::analytics::AnalyticsFactory;
    use crate::module_contract::{ModuleEndpointResolver, ModuleError};
    use crate::{BidderHttpResponse, ModuleConfigError, ModuleConfigInput, ModuleConfigValidator};
    use std::time::Duration;

    #[test]
    fn semantic_validation_checks_inactive_settings_without_constructing() {
        let validator: ModuleConfigValidator<FakeAnalyticsSettingsView<'_>> = validate_config;
        for enabled in [false, true] {
            for endpoint in [
                "not-a-url",
                "https://canary@recipient.example.test/report",
                "https://127.0.0.2/report",
                "https://recipient.example.test/{{.Secret}}",
            ] {
                let settings = FakeAnalyticsSettingsView {
                    endpoint: Some(endpoint),
                    forbid_construction: true,
                };
                assert_eq!(
                    validator(ModuleConfigInput {
                        settings: Some(&settings),
                        enabled
                    }),
                    Err(ModuleConfigError {
                        field: "endpoint",
                        reason: "invalid_endpoint"
                    })
                );
            }
            let settings = FakeAnalyticsSettingsView {
                endpoint: Some("https://recipient.example.test/report"),
                forbid_construction: true,
            };
            validator(ModuleConfigInput {
                settings: Some(&settings),
                enabled,
            })
            .unwrap();
            for settings in [None, Some(&FakeAnalyticsSettingsView::default())] {
                assert_eq!(
                    validator(ModuleConfigInput { settings, enabled }),
                    if enabled {
                        Err(ModuleConfigError {
                            field: "endpoint",
                            reason: "required",
                        })
                    } else {
                        Ok(())
                    }
                );
            }
        }
    }

    #[test]
    fn factory_accepts_the_frozen_borrowed_settings_signature() {
        let factory: AnalyticsFactory<FakeAnalyticsSettingsView<'_>> = create_analytics;
        let endpoint = String::from("https://recipient.example.test/report");
        let settings = FakeAnalyticsSettingsView {
            endpoint: Some(&endpoint),
            forbid_construction: false,
        };
        let provider = factory(Some(&settings));
        let response = BidderHttpResponse::new(
            200,
            vec![],
            serde_json::to_vec(&serde_json::json!({"id": "delivered"})).unwrap(),
        )
        .within_node_budget(16);
        assert_eq!(
            provider.read_status(&response, Duration::from_millis(7)),
            Ok(())
        );
        drop(provider);
        assert_eq!(settings.endpoint, Some(endpoint.as_str()));
    }

    #[test]
    fn endpoint_resolution_borrows_the_literal_without_running_the_forbidden_factory() {
        let resolver: ModuleEndpointResolver<FakeAnalyticsSettingsView<'_>> = configured_endpoint;
        let literal = String::from("https://recipient.example.test/report?route=one");
        let settings = FakeAnalyticsSettingsView {
            endpoint: Some(&literal),
            forbid_construction: true,
        };
        let endpoint = resolver(Some(&settings)).unwrap();
        assert_eq!(endpoint.as_str(), literal);
        assert!(std::ptr::eq(endpoint.as_str().as_ptr(), literal.as_ptr()));
        assert_eq!(resolver(None).err(), Some(ModuleError::InvalidInput));
        for endpoint in [
            None,
            Some("not-a-url"),
            Some("https://canary@recipient.example.test/report"),
        ] {
            let settings = FakeAnalyticsSettingsView {
                endpoint,
                forbid_construction: true,
            };
            assert_eq!(
                resolver(Some(&settings)).err(),
                Some(ModuleError::InvalidInput)
            );
        }
    }

    #[test]
    fn canonical_fixture_is_absent_from_the_serving_catalog() {
        assert!(!crate::module_settings::identities().contains(&"fake_analytics"));
        assert!(
            !crate::module_settings::resource_contracts()
                .iter()
                .any(|entry| entry.key == "fake_analytics")
        );
    }

    #[test]
    fn forbidden_factory_has_its_exact_role_specific_payload() {
        for forbid_construction in [false, true] {
            let result = std::panic::catch_unwind(|| {
                create_analytics_with_program(
                    FakeAnalyticsSettingsView {
                        endpoint: None,
                        forbid_construction,
                    },
                    FakeAnalyticsProgram::ForbidConstruction,
                )
            });
            let payload = result.err().expect("forbidden factory must panic");
            assert_eq!(
                payload.downcast_ref::<&str>(),
                Some(&"fake_analytics_forbidden_construction")
            );
        }
        let settings = FakeAnalyticsSettingsView {
            endpoint: None,
            forbid_construction: true,
        };
        let payload = std::panic::catch_unwind(|| create_analytics(Some(&settings)))
            .err()
            .unwrap();
        assert_eq!(
            payload.downcast_ref::<&str>(),
            Some(&"fake_analytics_forbidden_construction")
        );
    }
}
