//! One contextual recipient fixture, excluded from normal serving discovery.

mod request;
mod response;

use crate::enrichment::{ContextualFacts, ContextualPatch, EnrichmentProvider};
use crate::module_contract::ModuleError;
use crate::sink::ModuleRequestSink;
use crate::{BidderHttpResponse, ConfiguredEndpoint, ModuleConfigError, ModuleConfigInput};
use std::time::Duration;

/// Borrow only the generated owner's concrete endpoint and test sentinel flag.
#[derive(Clone, Copy, Default)]
pub struct FakeEnrichmentSettingsView<'cfg> {
    pub endpoint: Option<&'cfg str>,
    pub forbid_construction: bool,
}

/// Closed owned input assertions and independent construction failures.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EnrichmentRequest {
    Send,
    Expect {
        site_domain: Option<String>,
        content_context: Option<crate::enrichment::ContentContext>,
        remaining: Duration,
    },
    Fail(ModuleError),
    SendThenFail(ModuleError),
}

/// Decode the fixture's sealed context code, select a typed patch, or fail.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EnrichmentResponse {
    Decode { remaining: Option<Duration> },
    Patch(ContextualPatch),
    Fail(ModuleError),
}

/// Request-local controls only; no closure, global state, raw map or host service.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FakeEnrichmentProgram {
    Run {
        request: EnrichmentRequest,
        response: EnrichmentResponse,
    },
    ForbidConstruction,
}

struct FakeEnrichment<'cfg> {
    settings: FakeEnrichmentSettingsView<'cfg>,
    program: FakeEnrichmentProgram,
}

/// Pure semantic validation, including supplied inactive endpoint settings.
///
/// # Errors
/// Refuses invalid supplied endpoints and enabled recipients without endpoints.
pub fn validate_config(
    input: ModuleConfigInput<'_, FakeEnrichmentSettingsView<'_>>,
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
    settings: Option<&'cfg FakeEnrichmentSettingsView<'_>>,
) -> Result<ConfiguredEndpoint<'cfg>, ModuleError> {
    checked_endpoint(
        settings
            .and_then(|value| value.endpoint)
            .ok_or(ModuleError::InvalidInput)?,
    )
}

/// A settings-borrowing factory with an observable nonempty request/decode program.
///
/// # Panics
/// Panics with the fixed test sentinel only when construction is forbidden.
#[must_use]
pub fn create_enrichment<'cfg>(
    settings: Option<&'cfg FakeEnrichmentSettingsView<'_>>,
) -> Box<dyn EnrichmentProvider + 'cfg> {
    create_enrichment_with_program(
        settings.copied().unwrap_or_default(),
        FakeEnrichmentProgram::Run {
            request: EnrichmentRequest::Send,
            response: EnrichmentResponse::Decode { remaining: None },
        },
    )
}

/// Borrow the child owner's endpoint and move its closed program into one instance.
///
/// # Panics
/// Panics with `fake_enrichment_forbidden_construction` for the explicit sentinel.
#[must_use]
pub fn create_enrichment_with_program(
    settings: FakeEnrichmentSettingsView<'_>,
    program: FakeEnrichmentProgram,
) -> Box<dyn EnrichmentProvider + '_> {
    forbid_construction(
        settings.forbid_construction
            || matches!(program, FakeEnrichmentProgram::ForbidConstruction),
    );
    Box::new(FakeEnrichment { settings, program })
}

#[expect(clippy::panic, reason = "test-only forbidden construction oracle")]
fn forbid_construction(forbidden: bool) {
    if forbidden {
        panic!("fake_enrichment_forbidden_construction");
    }
}

impl EnrichmentProvider for FakeEnrichment<'_> {
    fn make_requests(
        &self,
        facts: &ContextualFacts<'_>,
        remaining: Duration,
        sink: &mut ModuleRequestSink<'_>,
    ) -> Result<(), ModuleError> {
        // Tests-first scaffold: positive controls require actual sink output.
        let _ = (self.settings, &self.program, facts, remaining, sink);
        Err(ModuleError::Unsupported)
    }

    fn make_patch(
        &self,
        response: &BidderHttpResponse,
        remaining: Duration,
    ) -> Result<ContextualPatch, ModuleError> {
        let _ = (self.settings, &self.program, response, remaining);
        Err(ModuleError::Unsupported)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        FakeEnrichmentProgram, FakeEnrichmentSettingsView, configured_endpoint, create_enrichment,
        create_enrichment_with_program, validate_config,
    };
    use crate::enrichment::EnrichmentFactory;
    use crate::enrichment::{ContentContext, ContextualPatch};
    use crate::module_contract::{ModuleEndpointResolver, ModuleError};
    use crate::{BidderHttpResponse, ModuleConfigError, ModuleConfigInput, ModuleConfigValidator};
    use std::time::Duration;

    #[test]
    fn semantic_validation_checks_inactive_settings_without_constructing() {
        let validator: ModuleConfigValidator<FakeEnrichmentSettingsView<'_>> = validate_config;
        for enabled in [false, true] {
            for endpoint in [
                "not-a-url",
                "https://canary@recipient.example.test/patch",
                "https://127.0.0.2/patch",
                "https://recipient.example.test/{{.Secret}}",
            ] {
                let settings = FakeEnrichmentSettingsView {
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
            let settings = FakeEnrichmentSettingsView {
                endpoint: Some("https://recipient.example.test/patch"),
                forbid_construction: true,
            };
            validator(ModuleConfigInput {
                settings: Some(&settings),
                enabled,
            })
            .unwrap();
            for settings in [None, Some(&FakeEnrichmentSettingsView::default())] {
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
        let factory: EnrichmentFactory<FakeEnrichmentSettingsView<'_>> = create_enrichment;
        let endpoint = String::from("https://recipient.example.test/patch");
        let settings = FakeEnrichmentSettingsView {
            endpoint: Some(&endpoint),
            forbid_construction: false,
        };
        let provider = factory(Some(&settings));
        let response = BidderHttpResponse::new(
            200,
            vec![],
            serde_json::to_vec(&serde_json::json!({"id": "5"})).unwrap(),
        )
        .within_node_budget(16);
        assert_eq!(
            provider.make_patch(&response, Duration::from_millis(7)),
            Ok(ContextualPatch {
                site_content_context: Some(ContentContext::Text)
            })
        );
        drop(provider);
        assert_eq!(settings.endpoint, Some(endpoint.as_str()));
    }

    #[test]
    fn endpoint_resolution_borrows_the_literal_without_running_the_forbidden_factory() {
        let resolver: ModuleEndpointResolver<FakeEnrichmentSettingsView<'_>> = configured_endpoint;
        let literal = String::from("https://recipient.example.test/patch?route=one");
        let settings = FakeEnrichmentSettingsView {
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
            Some("https://canary@recipient.example.test/patch"),
        ] {
            let settings = FakeEnrichmentSettingsView {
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
        assert!(!crate::module_settings::identities().contains(&"fake_enrichment"));
        assert!(
            !crate::module_settings::resource_contracts()
                .iter()
                .any(|entry| entry.key == "fake_enrichment")
        );
    }

    #[test]
    fn forbidden_factory_has_its_exact_role_specific_payload() {
        for forbid_construction in [false, true] {
            let result = std::panic::catch_unwind(|| {
                create_enrichment_with_program(
                    FakeEnrichmentSettingsView {
                        endpoint: None,
                        forbid_construction,
                    },
                    FakeEnrichmentProgram::ForbidConstruction,
                )
            });
            let payload = result.err().expect("forbidden factory must panic");
            assert_eq!(
                payload.downcast_ref::<&str>(),
                Some(&"fake_enrichment_forbidden_construction")
            );
        }
        let settings = FakeEnrichmentSettingsView {
            endpoint: None,
            forbid_construction: true,
        };
        let payload = std::panic::catch_unwind(|| create_enrichment(Some(&settings)))
            .err()
            .unwrap();
        assert_eq!(
            payload.downcast_ref::<&str>(),
            Some(&"fake_enrichment_forbidden_construction")
        );
    }
}
