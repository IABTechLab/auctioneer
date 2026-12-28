//! One contextual recipient fixture, excluded from normal serving discovery.

mod request;
mod response;

use crate::enrichment::{ContentContext, ContextualFacts, ContextualPatch, EnrichmentProvider};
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
        content_context: Option<ContentContext>,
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
        Ok(())
    } else if input.enabled {
        Err(ModuleConfigError {
            field: "endpoint",
            reason: "required",
        })
    } else {
        Ok(())
    }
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

fn forbid_construction(forbidden: bool) {
    assert!(!forbidden, "fake_enrichment_forbidden_construction");
}

impl EnrichmentProvider for FakeEnrichment<'_> {
    fn make_requests(
        &self,
        facts: &ContextualFacts<'_>,
        remaining: Duration,
        sink: &mut ModuleRequestSink<'_, '_>,
    ) -> Result<(), ModuleError> {
        request::make_requests(self, facts, remaining, sink)
    }

    fn make_patch(
        &self,
        response: &BidderHttpResponse,
        remaining: Duration,
    ) -> Result<ContextualPatch, ModuleError> {
        response::make_patch(self, response, remaining)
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
    use crate::module_settings;
    use crate::{BidderHttpResponse, ModuleConfigError, ModuleConfigInput, ModuleConfigValidator};
    use std::{panic::catch_unwind, ptr, time::Duration};

    #[test]
    fn semantic_validation_checks_inactive_settings_without_constructing() {
        let validator: ModuleConfigValidator<FakeEnrichmentSettingsView<'_>> = validate_config;
        for enabled in [false, true] {
            for invalid_endpoint in [
                "not-a-url",
                "https://canary@recipient.example.test/patch",
                "https://127.0.0.2/patch",
                "https://recipient.example.test/{{.Secret}}",
            ] {
                let invalid_settings = FakeEnrichmentSettingsView {
                    endpoint: Some(invalid_endpoint),
                    forbid_construction: true,
                };
                assert_eq!(
                    validator(ModuleConfigInput {
                        settings: Some(&invalid_settings),
                        enabled
                    }),
                    Err(ModuleConfigError {
                        field: "endpoint",
                        reason: "invalid_endpoint"
                    })
                );
            }
            let valid_settings = FakeEnrichmentSettingsView {
                endpoint: Some("https://recipient.example.test/patch"),
                forbid_construction: true,
            };
            validator(ModuleConfigInput {
                settings: Some(&valid_settings),
                enabled,
            })
            .unwrap();
            for optional_settings in [None, Some(&FakeEnrichmentSettingsView::default())] {
                assert_eq!(
                    validator(ModuleConfigInput {
                        settings: optional_settings,
                        enabled
                    }),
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
        let configured_settings = FakeEnrichmentSettingsView {
            endpoint: Some(&literal),
            forbid_construction: true,
        };
        let resolved_endpoint = resolver(Some(&configured_settings)).unwrap();
        assert_eq!(resolved_endpoint.as_str(), literal);
        assert!(ptr::eq(
            resolved_endpoint.as_str().as_ptr(),
            literal.as_ptr()
        ));
        assert_eq!(resolver(None).err(), Some(ModuleError::InvalidInput));
        for candidate_endpoint in [
            None,
            Some("not-a-url"),
            Some("https://canary@recipient.example.test/patch"),
        ] {
            let candidate_settings = FakeEnrichmentSettingsView {
                endpoint: candidate_endpoint,
                forbid_construction: true,
            };
            assert_eq!(
                resolver(Some(&candidate_settings)).err(),
                Some(ModuleError::InvalidInput)
            );
        }
    }

    #[test]
    fn canonical_fixture_is_absent_from_the_serving_catalog() {
        assert!(!module_settings::identities().contains(&"fake_enrichment"));
        assert!(
            !module_settings::resource_contracts()
                .iter()
                .any(|entry| entry.key == "fake_enrichment")
        );
    }

    #[test]
    fn forbidden_factory_has_its_exact_role_specific_payload() {
        for forbid_construction in [false, true] {
            let result = catch_unwind(|| {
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
        let payload = catch_unwind(|| create_enrichment(Some(&settings)))
            .err()
            .unwrap();
        assert_eq!(
            payload.downcast_ref::<&str>(),
            Some(&"fake_enrichment_forbidden_construction")
        );
    }
}
