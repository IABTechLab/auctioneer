//! Config-owned Rust generation for discovered non-bidder settings.

use crate::bidder_settings_codegen::object_decoder;
use crate::module_discovery::Discovery;
use crate::module_manifest::{Adapter, Manifest, SettingKind};
use crate::modules::{
    Access, GeneralFact, GeneralFactAccess, GeneralFactRequirement, GeneralPrecision, GeneralStage,
    Role,
};
use proc_macro2::{Span, TokenStream};
use quote::quote;
use std::collections::BTreeSet;
use std::path::Path;
use syn::Error;

/// Render closed settings objects for linked role owners, with no instance tags.
///
/// # Errors
/// Refuses keys or fields which cannot be ordinary Rust identifiers.
pub fn render(
    discovery: &Discovery,
    adapter: Adapter,
    features: &BTreeSet<String>,
) -> Result<String, syn::Error> {
    let decoder = object_decoder("a module settings object");
    let identities = discovery
        .manifests()
        .keys()
        .map(String::as_str)
        .collect::<Vec<_>>();
    let roles = [Role::Enrichment, Role::Analytics, Role::General]
        .into_iter()
        .map(|role| render_role(role, &discovery.linked(role, adapter, features)))
        .collect::<Result<Vec<_>, _>>()?;
    let has_entries = [Role::Enrichment, Role::Analytics, Role::General]
        .into_iter()
        .any(|role| !discovery.linked(role, adapter, features).is_empty());
    let admission = render_admission(discovery, adapter, features)?;
    let contracts = render_resource_contracts(discovery, adapter, features);
    let callback_imports = if has_entries {
        quote! {
            use crate::{ModuleConfigInput, ModuleConfigValidator};
            use ::auctioneer_config::modules::Role;
        }
    } else {
        TokenStream::new()
    };
    let optional = if has_entries {
        quote! {
            fn optional_value<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
            where D: ::serde::Deserializer<'de>, T: ::serde::Deserialize<'de> {
                T::deserialize(deserializer).map(Some)
            }

            fn validate_optional<T: ::validator::Validate>(
                settings: Option<&T>, errors: &mut ::validator::ValidationErrors,
                field: &'static str,
            ) {
                if let Some(value) = settings {
                    errors.merge_self(field, value.validate());
                }
            }
        }
    } else {
        TokenStream::new()
    };
    Ok(quote! {
        use ::std::fmt::{Formatter, Result as FmtResult};
        use ::auctioneer_config::modules::ModulePolicy as SharedModulePolicy;
        use crate::ModuleConfigError;
        use crate::general::{GeneralPlan, registrations as general_registrations};
        use crate::module_resources::ModuleContract;
        #callback_imports
        #decoder
        #optional
        #(#roles)*
        #[doc = "Every declared module identity, independently of executable eligibility."]
        #[doc = "Namespace reservation does not grant serving activation."]
        #[must_use]
        pub const fn identities() -> &'static [&'static str] {
            &[#(#identities),*]
        }
        #[doc = "Linked resource-contract declarations in role/key order, not qualification."]
        #[must_use]
        pub const fn resource_contracts() -> &'static [ModuleContract<'static>] {
            &[#contracts]
        }
        pub type ModulePolicy = SharedModulePolicy<
            enrichment::SettingsMap, analytics::SettingsMap, general::SettingsMap>;
        #admission
    }
    .to_string())
}

fn render_resource_contracts(
    discovery: &Discovery,
    adapter: Adapter,
    features: &BTreeSet<String>,
) -> TokenStream {
    let mut contracts = TokenStream::new();
    for role in [Role::Enrichment, Role::Analytics, Role::General] {
        let variant = match role {
            Role::Enrichment => quote!(Enrichment),
            Role::Analytics => quote!(Analytics),
            Role::General => quote!(General),
        };
        for row in discovery.linked(role, adapter, features) {
            let key = row.key.as_str();
            let resource_contract = row.resource_contract.as_str();
            contracts.extend(quote! {
                ModuleContract { role: Role::#variant, key: #key, resource_contract: #resource_contract },
            });
        }
    }
    contracts
}

/// Compile only eligible owner modules; this never scans the test-support root.
///
/// # Errors
/// Refuses invalid identifiers or non-UTF-8 source paths.
pub fn render_sources(
    discovery: &Discovery,
    crate_dir: &Path,
    role: Role,
    adapter: Adapter,
    features: &BTreeSet<String>,
) -> Result<String, String> {
    let rows = discovery.linked(role, adapter, features);
    let mut owners = Vec::new();
    for row in &rows {
        let name = syn::parse_str::<syn::Ident>(&row.key).map_err(|error| error.to_string())?;
        let path = crate_dir
            .join("src")
            .join(role.name())
            .join(&row.key)
            .join("mod.rs");
        let source = path.to_str().ok_or("non UTF-8 module source path")?;
        owners.push(quote! { #[path = #source] pub(crate) mod #name; });
    }
    let registrations = match role {
        Role::General => {
            let entries = rows
                .iter()
                .map(|row| render_general_registration(row))
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| error.to_string())?;
            quote! { const COMPILED_GENERAL: &[GeneralRegistration] = &[#(#entries),*]; }
        }
        Role::Enrichment | Role::Analytics => {
            let entries = rows
                .iter()
                .map(|row| render_recipient_registration(row))
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| error.to_string())?;
            if role == Role::Enrichment {
                quote! { const COMPILED_ENRICHMENT: &[EnrichmentRegistration] = &[#(#entries),*]; }
            } else {
                quote! { const COMPILED_ANALYTICS: &[AnalyticsRegistration] = &[#(#entries),*]; }
            }
        }
    };
    let source: syn::File =
        syn::parse2(quote! { #(#owners)* #registrations }).map_err(|error| error.to_string())?;
    Ok(quote! { #source }.to_string())
}

fn render_recipient_registration(row: &Manifest) -> Result<TokenStream, Error> {
    let (registration, factory, provider, create) = match row.role {
        Role::Enrichment => (
            quote! { EnrichmentRegistration },
            quote! { EnrichmentFactory },
            quote! { EnrichmentProvider },
            quote! { create_enrichment },
        ),
        Role::Analytics => (
            quote! { AnalyticsRegistration },
            quote! { AnalyticsFactory },
            quote! { AnalyticsProvider },
            quote! { create_analytics },
        ),
        Role::General => {
            return Err(Error::new(
                Span::call_site(),
                "General must not declare a recipient registration",
            ));
        }
    };
    let owner = syn::parse_str::<syn::Ident>(&row.key)?;
    let family = syn::parse_str::<syn::Ident>(row.role.name())?;
    let key = row.key.as_str();
    let resource_contract = row.resource_contract.as_str();
    let recipient = row.recipient.as_ref().ok_or_else(|| {
        Error::new(
            Span::call_site(),
            "transmitting module requires a recipient",
        )
    })?;
    let vendor_id = recipient.vendor_id;
    let purposes = &recipient.purposes;
    let legitimate_interests = &recipient.legitimate_interests;
    let special_features = &recipient.special_features;
    let access = row.data_access.as_ref();
    let ufpd = recipient_access(access.map_or(Access::Omit, |value| value.ufpd));
    let precise_geo = recipient_access(access.map_or(Access::Omit, |value| value.precise_geo));
    let transaction_ids =
        recipient_access(access.map_or(Access::Omit, |value| value.transaction_ids));
    Ok(quote! {
        #registration {
            key: #key, resource_contract: #resource_contract,
            data_access: {
                use ::auctioneer_config::modules::{Access, DataAccess};
                DataAccess {
                    ufpd: #ufpd, precise_geo: #precise_geo, transaction_ids: #transaction_ids,
                }
            },
            recipient: {
                use ::auctioneer_config::modules::RecipientRequirements;
                RecipientRequirements {
                    vendor_id: #vendor_id, purposes: &[#(#purposes),*],
                    legitimate_interests: &[#(#legitimate_interests),*],
                    special_features: &[#(#special_features),*],
                }
            },
            endpoint: {
                use crate::module_settings::#family::SettingsMap;
                fn resolve<'cfg>(settings: Option<&'cfg SettingsMap>) -> Result<crate::ConfiguredEndpoint<'cfg>, crate::ModuleError> {
                    use crate::module_settings::#family::#owner::Settings;
                    let resolve: crate::ModuleEndpointResolver<Settings> = #owner::configured_endpoint;
                    resolve(settings.and_then(|entries| entries.#owner.as_ref()).map(|entry| &entry.settings))
                }
                resolve
            },
            factory: {
                use crate::module_settings::#family::SettingsMap;
                fn create<'cfg>(settings: Option<&'cfg SettingsMap>) -> Box<dyn #provider + 'cfg> {
                    use crate::module_settings::#family::#owner::Settings;
                    let factory: #factory<Settings> = #owner::#create;
                    factory(settings.and_then(|entries| entries.#owner.as_ref()).map(|entry| &entry.settings))
                }
                create
            },
        }
    })
}

fn recipient_access(access: Access) -> TokenStream {
    match access {
        Access::Omit => quote! { Access::Omit },
        Access::Optional => quote! { Access::Optional },
        Access::Required => quote! { Access::Required },
    }
}

fn render_general_registration(row: &Manifest) -> Result<TokenStream, syn::Error> {
    let owner = syn::parse_str::<syn::Ident>(&row.key)?;
    let key = row.key.as_str();
    let resource_contract = row.resource_contract.as_str();
    let stages = row.stages.iter().map(|(stage, inputs)| {
        let stage_tokens = general_stage(*stage);
        let facts = inputs.facts.iter().copied().map(general_requirement);
        let may_add_blocking = inputs.may_add_blocking;
        quote! {
            GeneralStageRegistration {
                stage: #stage_tokens, facts: &[#(#facts),*], may_add_blocking: #may_add_blocking,
            }
        }
    });
    Ok(quote! {
        GeneralRegistration {
            key: #key, resource_contract: #resource_contract,
            stages: {
                use ::auctioneer_config::modules::GeneralStage;
                &[#(#stages),*]
            },
            factory: {
                use crate::module_settings::general::SettingsMap;
                fn create<'cfg>(settings: Option<&'cfg SettingsMap>) -> Box<dyn GeneralModule + 'cfg> {
                    use crate::module_settings::general::#owner::Settings;
                    let factory: GeneralFactory<Settings> = #owner::create_general;
                    factory(settings.and_then(|entries| entries.#owner.as_ref()).map(|entry| &entry.settings))
                }
                create
            },
        }
    })
}

fn general_requirement(requirement: GeneralFactRequirement) -> TokenStream {
    let fact = match requirement.fact {
        GeneralFact::UserKeywords => quote! { GeneralFact::UserKeywords },
        GeneralFact::UserId => quote! { GeneralFact::UserId },
        GeneralFact::BuyerUid => quote! { GeneralFact::BuyerUid },
        GeneralFact::DeviceAdvertisingId => quote! { GeneralFact::DeviceAdvertisingId },
        GeneralFact::UserCoordinates => quote! { GeneralFact::UserCoordinates },
        GeneralFact::DeviceCoordinates => quote! { GeneralFact::DeviceCoordinates },
        GeneralFact::DeviceIpv4 => quote! { GeneralFact::DeviceIpv4 },
        GeneralFact::DeviceIpv6 => quote! { GeneralFact::DeviceIpv6 },
        GeneralFact::SourceTid => quote! { GeneralFact::SourceTid },
        GeneralFact::ImpressionTids => quote! { GeneralFact::ImpressionTids },
    };
    let access = match requirement.access {
        GeneralFactAccess::Optional => quote! { GeneralFactAccess::Optional },
        GeneralFactAccess::Required => quote! { GeneralFactAccess::Required },
    };
    let precision = match requirement.precision {
        None => quote! { None },
        Some(value) => {
            let variant = match value {
                GeneralPrecision::Exact => quote! { GeneralPrecision::Exact },
                GeneralPrecision::Coarse => quote! { GeneralPrecision::Coarse },
            };
            quote! {{
                use ::auctioneer_config::modules::GeneralPrecision;
                Some(#variant)
            }}
        }
    };
    quote! {{
        use ::auctioneer_config::modules::{GeneralFact, GeneralFactAccess, GeneralFactRequirement};
        GeneralFactRequirement { fact: #fact, access: #access, precision: #precision }
    }}
}

fn render_admission(
    discovery: &Discovery,
    adapter: Adapter,
    features: &BTreeSet<String>,
) -> Result<TokenStream, syn::Error> {
    let mut memberships = Vec::new();
    let mut callbacks = Vec::new();
    for role in [Role::Enrichment, Role::Analytics, Role::General] {
        let rows = discovery.linked(role, adapter, features);
        let role_name = syn::parse_str::<syn::Ident>(role.name())?;
        let aggregate = syn::parse_str::<syn::Ident>(&format!("{}_settings", role.name()))?;
        let field = format!("modules.{}", role.name());
        let keys = rows.iter().map(|row| row.key.as_str()).collect::<Vec<_>>();
        if role == Role::General {
            memberships.push(quote! {
                GeneralPlan::validate_activation(
                    &policy.general, general_registrations()
                )?;
            });
        } else {
            memberships.push(quote! {
                {
                    let supported: &[&str] = &[#(#keys),*];
                    if policy.#role_name.iter().any(|name| !supported.contains(&name.as_str())) {
                        return Err(ModuleConfigError { field: #field, reason: "unknown_module" });
                    }
                }
            });
        }
        for row in rows {
            let owner = syn::parse_str::<syn::Ident>(&row.key)?;
            let key = row.key.as_str();
            let active = if role == Role::General {
                quote! { policy.general.entries().iter().any(|(_, names)| names.iter().any(|name| name.as_str() == #key)) }
            } else {
                quote! { policy.#role_name.iter().any(|name| name.as_str() == #key) }
            };
            let endpoint = render_endpoint_admission(role, &role_name, &owner, &field);
            callbacks.push(quote! {
                {
                    use self::#role_name::#owner::Settings;
                    use crate::#role_name::#owner::validate_config as validate_owner;
                    let settings = policy.#aggregate.as_ref()
                        .and_then(|entries| entries.#owner.as_ref())
                        .map(|entry| &entry.settings);
                    let enabled = #active;
                    if enabled || settings.is_some() {
                        let validate: ModuleConfigValidator<Settings> = validate_owner;
                        validate(ModuleConfigInput { settings, enabled })?;
                    }
                    #endpoint
                }
            });
        }
    }
    let timing = render_timing_admission();
    Ok(quote! {
        fn validate_timing<T: ::validator::Validate>(
            timing: Option<&T>, required: bool, field: &'static str,
        ) -> Result<(), ModuleConfigError> {
            match (timing, required) {
                (Some(value), _) => value.validate().map_err(|_error| ModuleConfigError {
                    field, reason: "invalid"
                }),
                (None, true) => Err(ModuleConfigError { field, reason: "required" }),
                (None, false) => Ok(()),
            }
        }

        #[doc = "Check compiled membership, timing and borrowed owner semantics after structural validation."]
        #[doc = "This does not grant runtime activation, qualification or resource admission."]
        #[doc = ""]
        #[doc = "# Errors"]
        #[doc = "Returns fixed membership/stage/timing or owner-declared field/reason identifiers."]
        pub fn validate_config(policy: &ModulePolicy) -> Result<(), ModuleConfigError> {
            #(#memberships)*
            #timing
            #(#callbacks)*
            Ok(())
        }
    })
}

fn render_endpoint_admission(
    role: Role,
    role_name: &syn::Ident,
    owner: &syn::Ident,
    field: &str,
) -> TokenStream {
    if role == Role::General {
        return TokenStream::new();
    }
    quote! {
        if enabled {
            let resolve_endpoint: crate::ModuleEndpointResolver<Settings> =
                crate::#role_name::#owner::configured_endpoint;
            let endpoint = resolve_endpoint(settings).map_err(|_error| ModuleConfigError {
                field: #field, reason: "invalid_endpoint",
            })?;
            let parsed = ::url::Url::parse(endpoint.as_str()).map_err(|_error| ModuleConfigError {
                field: #field, reason: "invalid_endpoint",
            })?;
            if !crate::module_contract::module_url_is_canonical(endpoint.as_str(), &parsed) {
                return Err(ModuleConfigError { field: #field, reason: "noncanonical_endpoint" });
            }
        }
    }
}

fn render_timing_admission() -> TokenStream {
    quote! {
        validate_timing(
            policy.request_timing.as_ref(),
            !policy.enrichment.is_empty()
                || !policy.general.processed_auction_request.is_empty()
                || !policy.general.bidder_request.is_empty(),
            "modules.request_timing",
        )?;
        validate_timing(
            policy.analytics_timing.as_ref(), !policy.analytics.is_empty(),
            "modules.analytics_timing",
        )?;
    }
}

fn general_stage(stage: GeneralStage) -> TokenStream {
    match stage {
        GeneralStage::ProcessedAuctionRequest => quote! { GeneralStage::ProcessedAuctionRequest },
        GeneralStage::BidderRequest => quote! { GeneralStage::BidderRequest },
        GeneralStage::RawBidderResponse => quote! { GeneralStage::RawBidderResponse },
        GeneralStage::AllProcessedBidResponses => quote! { GeneralStage::AllProcessedBidResponses },
        GeneralStage::AuctionResponse => quote! { GeneralStage::AuctionResponse },
    }
}

fn render_role(role: Role, rows: &[&Manifest]) -> Result<TokenStream, syn::Error> {
    let name = syn::parse_str::<syn::Ident>(role.name())?;
    let keys = rows
        .iter()
        .map(|row| syn::parse_str::<syn::Ident>(&row.key))
        .collect::<Result<Vec<_>, _>>()?;
    let owners = rows
        .iter()
        .map(|row| render_owner(row))
        .collect::<Result<Vec<_>, _>>()?;
    let validate = if rows.is_empty() {
        quote! { Ok(()) }
    } else {
        quote! {
            let mut errors = ::validator::ValidationErrors::new();
            #(super::validate_optional(
                self.#keys.as_ref().map(|entry| &entry.settings),
                &mut errors, stringify!(#keys),
            );)*
            if errors.is_empty() { Ok(()) } else { Err(errors) }
        }
    };
    let projection = if rows.is_empty() {
        quote! {
            pub fn project<F>(&self, _selected: F) -> Self
            where F: Fn(&str) -> bool {
                let Self {} = self;
                Self {}
            }
        }
    } else {
        quote! {
            pub fn project<F>(&self, selected: F) -> Self
            where F: Fn(&str) -> bool {
                Self {
                    #(#keys: if selected(stringify!(#keys)) {
                        self.#keys.clone()
                    } else {
                        None
                    },)*
                }
            }
        }
    };
    let data_size = render_projection_data_size(rows, &keys)?;
    let list_cells = render_projection_list_cells(rows, &keys)?;
    Ok(quote! {
        pub mod #name {
            use ::std::fmt::{Debug, Formatter, Result as FmtResult};
            #(#owners)*
            #[derive(Default, ::serde::Serialize)]
            pub struct SettingsMap {
                #(#[serde(skip_serializing_if = "Option::is_none")] pub #keys: Option<#keys::Entry>,)*
            }
            impl SettingsMap {
                #[doc = "Copy only selected linked owners into request-owned typed storage."]
                #[doc = "The caller must admit the policy and fund the copy and its overlap first."]
                #[doc = "This neither constructs providers nor grants runtime activation."]
                #[must_use]
                #projection

                #[doc = "Measure selected strings and string-list cells before copying settings."]
                #[doc = "This counts initialized payload data, not source spare capacity or inline headers."]
                #[doc = "It does not bound allocator overhead, qualify a target or grant funding."]
                #[doc = "Returns None on checked size overflow; the caller must refuse before copying."]
                #[must_use]
                #data_size

                #[doc = "Count selected initialized string-list elements before copying settings."]
                #[doc = "Empty strings count as cells; other fields and spare capacity do not."]
                #[doc = "This does not clone settings, invoke owners or grant resource admission."]
                #[doc = "Returns None on checked count overflow; the caller must refuse before copying."]
                #[must_use]
                #list_cells
            }
            impl<'de> ::serde::Deserialize<'de> for SettingsMap {
                fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                    #[derive(::serde::Deserialize)]
                    #[serde(deny_unknown_fields)]
                    struct Fields { #(#[serde(default, deserialize_with = "super::optional_value")] #keys: Option<#keys::Entry>,)* }
                    let Fields { #(#keys,)* } = super::deserialize_object(deserializer)?;
                    Ok(Self { #(#keys,)* })
                }
            }
            impl ::validator::Validate for SettingsMap {
                fn validate(&self) -> Result<(), ::validator::ValidationErrors> { #validate }
            }
            impl Debug for SettingsMap {
                fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
                    f.write_str("ModuleSettings(<redacted>)")
                }
            }
        }
    })
}

fn render_projection_list_cells(
    rows: &[&Manifest],
    keys: &[syn::Ident],
) -> Result<TokenStream, syn::Error> {
    let mut owners = Vec::new();
    for (row, key) in rows.iter().zip(keys) {
        let mut fields = Vec::new();
        for (name, kind) in row.settings.iter().flat_map(|schema| &schema.fields) {
            if !matches!(*kind, SettingKind::OptionalStringList) {
                continue;
            }
            let field = syn::parse_str::<syn::Ident>(name)?;
            fields.push(quote! {
                if let Some(values) = entry.settings.#field.as_ref() {
                    cells = cells.checked_add(u64::try_from(values.len()).ok()?)?;
                }
            });
        }
        if !fields.is_empty() {
            owners.push(quote! {
                if selected(stringify!(#key)) && let Some(entry) = self.#key.as_ref() {
                    #(#fields)*
                }
            });
        }
    }
    if owners.is_empty() {
        return Ok(quote! {
            pub fn projected_list_cells<F>(&self, _selected: F) -> Option<u64>
            where F: Fn(&str) -> bool {
                let _: &Self = self;
                Some(0)
            }
        });
    }
    Ok(quote! {
        pub fn projected_list_cells<F>(&self, selected: F) -> Option<u64>
        where F: Fn(&str) -> bool {
            let mut cells = 0_u64;
            #(#owners)*
            Some(cells)
        }
    })
}

fn render_projection_data_size(
    rows: &[&Manifest],
    keys: &[syn::Ident],
) -> Result<TokenStream, syn::Error> {
    let mut owners = Vec::new();
    for (row, key) in rows.iter().zip(keys) {
        let mut fields = Vec::new();
        for (name, kind) in row.settings.iter().flat_map(|schema| &schema.fields) {
            let field = syn::parse_str::<syn::Ident>(name)?;
            if let Some(counter) = projection_data_field(&field, *kind) {
                fields.push(counter);
            }
        }
        if !fields.is_empty() {
            owners.push(quote! {
                if selected(stringify!(#key)) && let Some(entry) = self.#key.as_ref() {
                    #(#fields)*
                }
            });
        }
    }
    if owners.is_empty() {
        return Ok(quote! {
            pub fn projected_data_bytes<F>(&self, _selected: F) -> Option<u64>
            where F: Fn(&str) -> bool {
                let _: &Self = self;
                Some(0)
            }
        });
    }
    Ok(quote! {
        pub fn projected_data_bytes<F>(&self, selected: F) -> Option<u64>
        where F: Fn(&str) -> bool {
            let mut bytes = 0_u64;
            #(#owners)*
            Some(bytes)
        }
    })
}

fn projection_data_field(field: &syn::Ident, kind: SettingKind) -> Option<TokenStream> {
    match kind {
        SettingKind::OptionalString | SettingKind::OptionalSecretReference => Some(quote! {
            if let Some(value) = entry.settings.#field.as_ref() {
                bytes = bytes.checked_add(u64::try_from(value.len()).ok()?)?;
            }
        }),
        SettingKind::OptionalStringList => Some(quote! {
            if let Some(values) = entry.settings.#field.as_ref() {
                let cells = u64::try_from(values.len()).ok()?.checked_mul(
                    u64::try_from(::std::mem::size_of::<String>()).ok()?
                )?;
                bytes = bytes.checked_add(cells)?;
                for value in values {
                    bytes = bytes.checked_add(u64::try_from(value.len()).ok()?)?;
                }
            }
        }),
        SettingKind::OptionalI64 | SettingKind::OptionalBool => None,
    }
}

fn render_owner(row: &Manifest) -> Result<TokenStream, syn::Error> {
    let name = syn::parse_str::<syn::Ident>(&row.key)?;
    let entries = row
        .settings
        .iter()
        .flat_map(|schema| schema.fields.iter())
        .collect::<Vec<_>>();
    let fields = entries
        .iter()
        .map(|(key, _)| syn::parse_str::<syn::Ident>(key))
        .collect::<Result<Vec<_>, _>>()?;
    let types = entries
        .iter()
        .map(|(_, kind)| match kind {
            SettingKind::OptionalString | SettingKind::OptionalSecretReference => quote! { String },
            SettingKind::OptionalI64 => quote! { i64 },
            SettingKind::OptionalBool => quote! { bool },
            SettingKind::OptionalStringList => quote! { Vec<String> },
        })
        .collect::<Vec<_>>();
    let decoders = entries.iter().map(|(_, kind)| match kind {
        SettingKind::OptionalSecretReference => quote! {
            #[serde(deserialize_with = "crate::bidder_settings::deserialize_non_null_secret_reference")]
        },
        SettingKind::OptionalString | SettingKind::OptionalI64 | SettingKind::OptionalBool | SettingKind::OptionalStringList => quote! {
            #[serde(deserialize_with = "super::super::optional_value")]
        },
    }).collect::<Vec<_>>();
    let secret_fields = fields
        .iter()
        .zip(entries.iter())
        .filter_map(|(field, (_, kind))| {
            matches!(kind, SettingKind::OptionalSecretReference).then_some(field)
        })
        .collect::<Vec<_>>();
    let validate = if secret_fields.is_empty() {
        quote! { Ok(()) }
    } else {
        quote! {
            let invalid = [#(self.#secret_fields.as_deref()),*].into_iter().flatten()
                .any(|value| !is_valid_secret_reference(value));
            if invalid {
                let mut errors = ::validator::ValidationErrors::new();
                errors.add("settings", ::validator::ValidationError::new("invalid_module_secret_reference"));
                Err(errors)
            } else { Ok(()) }
        }
    };
    let secret_validation_import = if secret_fields.is_empty() {
        TokenStream::new()
    } else {
        quote! { use crate::bidder_settings::is_valid_secret_reference; }
    };
    Ok(quote! {
        pub mod #name {
            use ::std::fmt::{Debug, Formatter, Result as FmtResult};
            #secret_validation_import
            #[derive(Clone, Default, ::serde::Serialize)]
            pub struct Settings {
                #(#[serde(skip_serializing_if = "Option::is_none")] pub #fields: Option<#types>,)*
            }
            impl<'de> ::serde::Deserialize<'de> for Settings {
                fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                    #[derive(::serde::Deserialize)]
                    #[serde(deny_unknown_fields)]
                    struct Fields { #(#[serde(default)] #decoders #fields: Option<#types>,)* }
                    let Fields { #(#fields,)* } = super::super::deserialize_object(deserializer)?;
                    Ok(Self { #(#fields,)* })
                }
            }
            impl ::validator::Validate for Settings {
                fn validate(&self) -> Result<(), ::validator::ValidationErrors> { #validate }
            }
            #[derive(Clone, ::serde::Serialize)]
            pub struct Entry { pub settings: Settings }
            impl<'de> ::serde::Deserialize<'de> for Entry {
                fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                    #[derive(::serde::Deserialize)]
                    #[serde(deny_unknown_fields)]
                    struct Fields { settings: Settings }
                    let fields: Fields = super::super::deserialize_object(deserializer)?;
                    Ok(Self { settings: fields.settings })
                }
            }
            impl Debug for Settings {
                fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
                    f.write_str("ModuleSettings(<redacted>)")
                }
            }
        }
    })
}

#[cfg(test)]
#[cfg(not(target_arch = "wasm32"))]
mod tests {
    use super::{Adapter, Role, render, render_sources};
    use crate::module_discovery::{scan, test_support::Fixture};
    use quote::{ToTokens as _, quote};
    use serde_json::json;
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::Path;

    fn child<'a>(items: &'a [syn::Item], name: &str) -> &'a [syn::Item] {
        let module = items
            .iter()
            .find_map(|item| {
                let syn::Item::Mod(module) = item else {
                    return None;
                };
                (module.ident == name).then_some(module)
            })
            .unwrap();
        &module.content.as_ref().unwrap().1
    }

    fn fields<'a>(items: &'a [syn::Item], name: &str) -> &'a syn::Fields {
        items
            .iter()
            .find_map(|item| {
                let syn::Item::Struct(record) = item else {
                    return None;
                };
                (record.ident == name).then_some(&record.fields)
            })
            .unwrap()
    }

    fn settings_map_method<'a>(items: &'a [syn::Item], name: &str) -> &'a syn::ImplItemFn {
        let methods = items
            .iter()
            .filter_map(|item| {
                let syn::Item::Impl(implementation) = item else {
                    return None;
                };
                let syn::Type::Path(owner) = implementation.self_ty.as_ref() else {
                    return None;
                };
                (implementation.trait_.is_none() && owner.path.is_ident("SettingsMap"))
                    .then_some(implementation)
            })
            .flat_map(|implementation| &implementation.items)
            .filter_map(|item| {
                let syn::ImplItem::Fn(method) = item else {
                    return None;
                };
                (method.sig.ident == name).then_some(method)
            })
            .collect::<Vec<_>>();
        assert_eq!(methods.len(), 1, "one generated {name} method is required");
        methods[0]
    }

    fn registration_entries(items: &[syn::Item]) -> &syn::ExprArray {
        let registrations = items
            .iter()
            .filter_map(|item| {
                let syn::Item::Const(record) = item else {
                    return None;
                };
                (record.ident == "COMPILED_GENERAL").then_some(record)
            })
            .collect::<Vec<_>>();
        assert_eq!(
            registrations.len(),
            1,
            "General declarations need one generated registration slice"
        );
        let syn::Expr::Reference(reference) = &*registrations[0].expr else {
            panic!("registration slice must borrow a literal array");
        };
        let syn::Expr::Array(array) = &*reference.expr else {
            panic!("registration slice must have explicit entries");
        };
        array
    }

    fn recipient_registration_entries(items: &[syn::Item], role: Role) -> &syn::ExprArray {
        let (name, expected_type) = match role {
            Role::Enrichment => ("COMPILED_ENRICHMENT", quote! { &[EnrichmentRegistration] }),
            Role::Analytics => ("COMPILED_ANALYTICS", quote! { &[AnalyticsRegistration] }),
            Role::General => panic!("General is not a transmitting recipient"),
        };
        let declarations = items
            .iter()
            .filter_map(|item| {
                if let syn::Item::Const(declaration) = item {
                    Some(declaration)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        assert_eq!(declarations.len(), 1, "one {name} slice is required");
        let declaration = declarations[0];
        assert_eq!(declaration.ident, name);
        assert!(matches!(declaration.vis, syn::Visibility::Inherited));
        assert_eq!(
            declaration.ty.to_token_stream().to_string(),
            expected_type.to_string()
        );
        array_expression(&declaration.expr)
    }

    fn recipient_source(fixture: &Fixture, role: Role) -> syn::File {
        let found = scan(fixture.root()).unwrap();
        syn::parse_file(
            &render_sources(
                &found,
                fixture.root(),
                role,
                Adapter::Axum,
                &BTreeSet::new(),
            )
            .unwrap(),
        )
        .unwrap()
    }

    fn value_expression(expression: &syn::Expr) -> &syn::Expr {
        if let syn::Expr::Block(block) = expression {
            let Some(syn::Stmt::Expr(value, None)) = block.block.stmts.last() else {
                panic!("generated block must end in a value expression");
            };
            value
        } else {
            expression
        }
    }

    fn array_expression(expression: &syn::Expr) -> &syn::ExprArray {
        let syn::Expr::Reference(reference) = value_expression(expression) else {
            panic!("registration slice must borrow a literal array");
        };
        let syn::Expr::Array(array) = &*reference.expr else {
            panic!("registration slice must have explicit entries");
        };
        array
    }

    fn registration_keys(items: &[syn::Item]) -> Vec<String> {
        registration_entries(items)
            .elems
            .iter()
            .map(|entry| {
                let syn::Expr::Struct(record) = entry else {
                    panic!("literal registration required");
                };
                let key = record
                    .fields
                    .iter()
                    .find(
                        |field| matches!(&field.member, syn::Member::Named(name) if name == "key"),
                    )
                    .unwrap();
                let syn::Expr::Lit(value) = &key.expr else {
                    panic!("literal registration key required");
                };
                let syn::Lit::Str(name) = &value.lit else {
                    panic!("string registration key required");
                };
                name.value()
            })
            .collect()
    }

    fn field_expression<'a>(expression: &'a syn::Expr, name: &str) -> &'a syn::Expr {
        let syn::Expr::Struct(record) = value_expression(expression) else {
            panic!("generated registration must be a literal struct");
        };
        let matching = record
            .fields
            .iter()
            .filter(|field| matches!(&field.member, syn::Member::Named(member) if member == name))
            .collect::<Vec<_>>();
        assert_eq!(matching.len(), 1, "one explicit {name} field is required");
        &matching[0].expr
    }

    fn assert_expression(actual: &syn::Expr, expected: &proc_macro2::TokenStream) {
        assert_eq!(actual.to_token_stream().to_string(), expected.to_string());
    }

    fn general_stage_entries(items: &[syn::Item]) -> &syn::ExprArray {
        let owners = registration_entries(items);
        assert_eq!(owners.elems.len(), 1, "one synthetic owner is required");
        array_expression(field_expression(&owners.elems[0], "stages"))
    }

    fn stage_entry<'a>(
        stages: &'a syn::ExprArray,
        expected: &proc_macro2::TokenStream,
    ) -> &'a syn::Expr {
        let matching = stages
            .elems
            .iter()
            .filter(|entry| {
                field_expression(entry, "stage")
                    .to_token_stream()
                    .to_string()
                    == expected.to_string()
            })
            .collect::<Vec<_>>();
        assert_eq!(
            matching.len(),
            1,
            "one literal {expected} stage is required"
        );
        let syn::Expr::Struct(record) = matching[0] else {
            panic!("stage registration must be a literal struct");
        };
        assert!(record.path.is_ident("GeneralStageRegistration"));
        matching[0]
    }

    fn general_source(fixture: &Fixture) -> syn::File {
        let found = scan(fixture.root()).unwrap();
        let generated = render_sources(
            &found,
            fixture.root(),
            Role::General,
            Adapter::Axum,
            &BTreeSet::new(),
        )
        .unwrap();
        syn::parse2(generated.parse().unwrap()).unwrap()
    }

    fn assert_reader_registration(
        requirement: &serde_json::Value,
        expected_fact: &proc_macro2::TokenStream,
        expected_access: &proc_macro2::TokenStream,
        expected_precision: &proc_macro2::TokenStream,
    ) {
        let fixture = Fixture::new();
        let owner = fixture.add(Role::General, "fake_reader");
        Fixture::edit(&owner, Role::General, |row| {
            row["stages"] = json!({
                "processed_auction_request": {"facts": [requirement], "may_add_blocking": false},
                "bidder_request": {"facts": [], "may_add_blocking": false}
            });
        });
        let generated = general_source(&fixture);
        let stages = general_stage_entries(&generated.items);
        assert_eq!(stages.elems.len(), 2);
        let processed = stage_entry(stages, &quote! { GeneralStage::ProcessedAuctionRequest });
        assert_expression(
            field_expression(processed, "may_add_blocking"),
            &quote! { false },
        );
        let facts = array_expression(field_expression(processed, "facts"));
        assert_eq!(facts.elems.len(), 1);
        let emitted = &facts.elems[0];
        let syn::Expr::Struct(fact_record) = value_expression(emitted) else {
            panic!("fact requirement must be a literal struct");
        };
        assert!(fact_record.path.is_ident("GeneralFactRequirement"));
        assert_expression(field_expression(emitted, "fact"), expected_fact);
        assert_expression(field_expression(emitted, "access"), expected_access);
        assert_expression(field_expression(emitted, "precision"), expected_precision);
        let bidder = stage_entry(stages, &quote! { GeneralStage::BidderRequest });
        assert!(
            array_expression(field_expression(bidder, "facts"))
                .elems
                .is_empty()
        );
        assert_expression(
            field_expression(bidder, "may_add_blocking"),
            &quote! { false },
        );
    }

    fn assert_owner_source(module: &syn::ItemMod, plain: &Path, gated: &Path) {
        let source = match module.ident.to_string().as_str() {
            "fake_plain" => plain.join("mod.rs"),
            "fake_gated" => gated.join("mod.rs"),
            other => panic!("unexpected generated owner: {other}"),
        };
        let meta = module
            .attrs
            .iter()
            .find(|attribute| attribute.path().is_ident("path"))
            .unwrap();
        let syn::Meta::NameValue(value) = &meta.meta else {
            panic!("literal source binding");
        };
        let syn::Expr::Lit(literal) = &value.value else {
            panic!("literal source binding");
        };
        let syn::Lit::Str(path) = &literal.lit else {
            panic!("literal source binding");
        };
        assert_eq!(Path::new(&path.value()), source);
    }

    fn emitted_identity_names(generated: &syn::File) -> Vec<String> {
        let functions = generated
            .items
            .iter()
            .filter_map(|item| {
                let syn::Item::Fn(function) = item else {
                    return None;
                };
                (function.sig.ident == "identities").then_some(function)
            })
            .collect::<Vec<_>>();
        assert_eq!(
            functions.len(),
            1,
            "one unfiltered module identity table must be emitted"
        );
        let declaration = functions[0];
        assert!(matches!(declaration.vis, syn::Visibility::Public(_)));
        let expected: syn::Signature = syn::parse_quote! {
            const fn identities() -> &'static [&'static str]
        };
        assert_eq!(
            declaration.sig.to_token_stream().to_string(),
            expected.to_token_stream().to_string()
        );
        assert_eq!(
            declaration.block.stmts.len(),
            1,
            "identity discovery is data only"
        );
        let Some(syn::Stmt::Expr(expression, None)) = declaration.block.stmts.last() else {
            panic!("the module identity table must return its static slice");
        };
        array_expression(expression)
            .elems
            .iter()
            .map(|entry| {
                let syn::Expr::Lit(value) = entry else {
                    panic!("literal identity required");
                };
                let syn::Lit::Str(name) = &value.lit else {
                    panic!("string identity required");
                };
                name.value()
            })
            .collect()
    }

    #[test]
    fn emitted_module_identity_table_includes_every_unlinked_definition() {
        let fixture = Fixture::new();
        fixture.add(Role::General, "fake_general_linked");
        let reference = fixture.add(Role::General, "fake_general_reference");
        Fixture::edit(&reference, Role::General, |row| {
            row["factory"] = json!(false);
        });
        fs::remove_file(reference.join("mod.rs")).unwrap();
        let gated = fixture.add(Role::Analytics, "fake_analytics_gated");
        Fixture::edit(&gated, Role::Analytics, |row| {
            row["required_feature"] = json!("fake_feature");
        });
        let excluded = fixture.add(Role::Enrichment, "fake_rtd_excluded");
        Fixture::edit(&excluded, Role::Enrichment, |row| {
            row["adapters"] = json!(["fastly"]);
        });
        let found = scan(fixture.root()).unwrap();
        assert_eq!(found.manifests().len(), 4);
        assert_eq!(
            found
                .linked(Role::General, Adapter::Axum, &BTreeSet::new())
                .len(),
            1
        );
        assert!(
            found
                .linked(Role::Analytics, Adapter::Axum, &BTreeSet::new())
                .is_empty()
        );
        assert!(
            found
                .linked(Role::Enrichment, Adapter::Axum, &BTreeSet::new())
                .is_empty()
        );
        let generated =
            syn::parse_file(&render(&found, Adapter::Axum, &BTreeSet::new()).unwrap()).unwrap();
        assert_eq!(
            emitted_identity_names(&generated),
            [
                "fake_analytics_gated",
                "fake_general_linked",
                "fake_general_reference",
                "fake_rtd_excluded"
            ]
        );
    }

    #[test]
    fn discovered_settings_generate_closed_role_maps_and_distinct_boolean_list_fields() {
        let fixture = Fixture::new();
        let owner = fixture.add(Role::General, "fake_guard");
        Fixture::edit(&owner, Role::General, |row| {
            row["settings"] = json!({"fields": {
                "block_domains": "optional_string_list", "require_banner": "optional_bool",
                "reference": "optional_secret_reference"
            }});
        });
        let found = scan(fixture.root()).unwrap();
        let generated =
            syn::parse_file(&render(&found, Adapter::Axum, &BTreeSet::new()).unwrap()).unwrap();
        let general = child(&generated.items, "general");
        assert_eq!(fields(general, "SettingsMap").len(), 1);
        let entry = fields(general, "SettingsMap").iter().next().unwrap();
        assert_eq!(entry.ident.as_ref().unwrap(), "fake_guard");
        assert_eq!(
            entry.ty.to_token_stream().to_string(),
            "Option < fake_guard :: Entry >"
        );
        let concrete = fields(child(general, "fake_guard"), "Settings");
        assert_eq!(concrete.len(), 3);
        let actual = concrete
            .iter()
            .map(|field| {
                (
                    field.ident.as_ref().unwrap().to_string(),
                    field.ty.to_token_stream().to_string(),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(
            actual,
            [
                (
                    "block_domains".to_owned(),
                    "Option < Vec < String > >".to_owned()
                ),
                ("reference".to_owned(), "Option < String >".to_owned()),
                ("require_banner".to_owned(), "Option < bool >".to_owned())
            ]
        );
        assert!(fields(child(&generated.items, "analytics"), "SettingsMap").is_empty());
        assert!(fields(child(&generated.items, "enrichment"), "SettingsMap").is_empty());
    }

    #[test]
    fn list_cell_measurement_counts_only_selected_list_lengths_with_checked_u64_arithmetic() {
        for role in [Role::Enrichment, Role::Analytics, Role::General] {
            let fixture = Fixture::new();
            for key in ["fake_alpha", "fake_zulu", "fake_scalar"] {
                let owner = fixture.add(role, key);
                Fixture::edit(&owner, role, |row| {
                    row["settings"] = json!({"fields": {
                        "validation_control": "optional_string",
                        "credential_reference": "optional_secret_reference",
                        "threshold": "optional_i64", "require_banner": "optional_bool"
                    }});
                    if key != "fake_scalar" {
                        row["settings"]["fields"]["blocked_domains"] =
                            json!("optional_string_list");
                    }
                });
            }
            fixture.add(role, "fake_settings_free");
            let found = scan(fixture.root()).unwrap();
            let generated =
                syn::parse_file(&render(&found, Adapter::Axum, &BTreeSet::new()).unwrap()).unwrap();
            let method =
                settings_map_method(child(&generated.items, role.name()), "projected_list_cells");
            assert!(matches!(method.vis, syn::Visibility::Public(_)));
            assert!(
                method
                    .attrs
                    .iter()
                    .any(|attribute| attribute.path().is_ident("must_use"))
            );
            let expected: syn::ImplItemFn = syn::parse_quote! {
                pub fn projected_list_cells<F>(&self, selected: F) -> Option<u64>
                where F: Fn(&str) -> bool {
                    let mut cells = 0_u64;
                    if selected(stringify!(fake_alpha)) && let Some(entry) = self.fake_alpha.as_ref() {
                        if let Some(values) = entry.settings.blocked_domains.as_ref() {
                            cells = cells.checked_add(u64::try_from(values.len()).ok()?)?;
                        }
                    }
                    if selected(stringify!(fake_zulu)) && let Some(entry) = self.fake_zulu.as_ref() {
                        if let Some(values) = entry.settings.blocked_domains.as_ref() {
                            cells = cells.checked_add(u64::try_from(values.len()).ok()?)?;
                        }
                    }
                    Some(cells)
                }
            };
            assert_eq!(
                method.sig.to_token_stream().to_string(),
                expected.sig.to_token_stream().to_string()
            );
            assert_eq!(
                method.block.to_token_stream().to_string(),
                expected.block.to_token_stream().to_string(),
                "measurement must not size strings, inspect spare capacity, clone, serialize or invoke owners"
            );
        }
    }

    #[test]
    fn list_cell_measurement_is_zero_for_empty_settings_free_and_scalar_only_maps() {
        for role in [Role::Enrichment, Role::Analytics, Role::General] {
            for populated in [false, true] {
                let fixture = Fixture::new();
                if populated {
                    fixture.add(role, "fake_settings_free");
                    let owner = fixture.add(role, "fake_scalar");
                    Fixture::edit(&owner, role, |row| {
                        row["settings"] = json!({"fields": {
                            "validation_control": "optional_string",
                            "credential_reference": "optional_secret_reference",
                            "threshold": "optional_i64", "require_banner": "optional_bool"
                        }});
                    });
                }
                let found = scan(fixture.root()).unwrap();
                let generated =
                    syn::parse_file(&render(&found, Adapter::Axum, &BTreeSet::new()).unwrap())
                        .unwrap();
                let method = settings_map_method(
                    child(&generated.items, role.name()),
                    "projected_list_cells",
                );
                assert!(matches!(method.vis, syn::Visibility::Public(_)));
                let expected: syn::ImplItemFn = syn::parse_quote! {
                    pub fn projected_list_cells<F>(&self, _selected: F) -> Option<u64>
                    where F: Fn(&str) -> bool {
                        let _: &Self = self;
                        Some(0)
                    }
                };
                assert_eq!(
                    method.sig.to_token_stream().to_string(),
                    expected.sig.to_token_stream().to_string()
                );
                assert_eq!(
                    method.block.to_token_stream().to_string(),
                    expected.block.to_token_stream().to_string()
                );
            }
        }
    }

    #[test]
    fn all_role_catalogs_generate_one_borrowed_semantic_admission_entrypoint() {
        let fixture = Fixture::new();
        fixture.add(Role::Enrichment, "fake_context");
        fixture.add(Role::Analytics, "fake_metrics");
        fixture.add(Role::General, "fake_guard");
        let found = scan(fixture.root()).unwrap();
        let generated =
            syn::parse_file(&render(&found, Adapter::Axum, &BTreeSet::new()).unwrap()).unwrap();
        let validators = generated
            .items
            .iter()
            .filter_map(|item| {
                let syn::Item::Fn(function) = item else {
                    return None;
                };
                (function.sig.ident == "validate_config").then_some(function)
            })
            .collect::<Vec<_>>();
        assert_eq!(
            validators.len(),
            1,
            "the generated concrete policy must expose one borrowed owner-semantic validator"
        );
        let expected: syn::Signature = syn::parse_quote! {
            fn validate_config(policy: &ModulePolicy) -> Result<(), ModuleConfigError>
        };
        assert_eq!(
            validators[0].sig.to_token_stream().to_string(),
            expected.to_token_stream().to_string()
        );
        assert!(matches!(validators[0].vis, syn::Visibility::Public(_)));
    }

    fn collect_admission_calls(stream: proc_macro2::TokenStream, ordered: &mut Vec<&'static str>) {
        use proc_macro2::{Delimiter, TokenStream, TokenTree};
        let tokens: Vec<_> = stream.into_iter().collect();
        for (index, token) in tokens.iter().enumerate() {
            let TokenTree::Group(group) = token else {
                continue;
            };
            if group.delimiter() == Delimiter::Parenthesis
                && let Some(mut start) = index.checked_sub(1)
                && matches!(&tokens[start], TokenTree::Ident(_))
            {
                // Walk only the producer's ident(::ident)* call paths.
                while let Some(previous) = start.checked_sub(3) {
                    let [
                        TokenTree::Ident(_),
                        TokenTree::Punct(first),
                        TokenTree::Punct(second),
                    ] = &tokens[previous..start]
                    else {
                        break;
                    };
                    if first.as_char() != ':' || second.as_char() != ':' {
                        break;
                    }
                    start = previous;
                }
                // A field's single ':' is not a namespace separator.
                let prefix = &tokens[..start];
                if !matches!(prefix.last(), Some(TokenTree::Punct(punct))
                            if punct.as_char() == '.')
                    && !matches!(prefix,
                                [.., TokenTree::Punct(first), TokenTree::Punct(second)]
                                if first.as_char() == ':' && second.as_char() == ':')
                    && let Ok(call) = syn::parse2::<syn::ExprCall>(
                        tokens[start..=index]
                            .iter()
                            .cloned()
                            .collect::<TokenStream>(),
                    )
                    && let syn::Expr::Path(path) = call.func.as_ref()
                {
                    let segments = path
                        .path
                        .segments
                        .iter()
                        .map(|segment| segment.ident.to_string())
                        .collect::<Vec<_>>();
                    let kind = if segments == ["GeneralPlan", "validate_activation"]
                        || segments == ["crate", "general", "GeneralPlan", "validate_activation"]
                    {
                        Some("general")
                    } else if path.path.is_ident("validate_timing") {
                        Some("timing")
                    } else if path.path.is_ident("validate") {
                        Some("owner")
                    } else if path.path.is_ident("resolve_endpoint") {
                        Some("endpoint")
                    } else {
                        None
                    };
                    if let Some(category) = kind {
                        ordered.push(category);
                    }
                }
            }
            // Descend here, not in a second pass, to retain source order.
            collect_admission_calls(group.stream(), ordered);
        }
    }

    fn admission_call_order(stream: proc_macro2::TokenStream) -> Vec<&'static str> {
        let mut ordered = Vec::new();
        collect_admission_calls(stream, &mut ordered);
        ordered
    }

    fn assert_admission_call_census() {
        let general = quote! {
            GeneralPlan::validate_activation(
                &policy.general, general_registrations()
            )?;
        };
        let timing = quote! {
            validate_timing(None, false, "enrichment")?;
            validate_timing(None, false, "analytics")?;
        };
        let owner = quote! { validate(ModuleConfigInput { settings, enabled })?; };
        let endpoint = quote! { resolve_endpoint(settings)?; };
        assert_eq!(
            admission_call_order(quote! { #endpoint { if enabled { #endpoint } } }),
            ["endpoint", "endpoint"],
            "a nested endpoint resolver must not escape the census"
        );
        assert_eq!(
            admission_call_order(quote! {
                validate(ModuleConfigInput { settings, enabled: resolve_endpoint(settings).is_ok() })?;
            }),
            ["owner", "endpoint"],
            "a resolver inside a named callback input must retain its source order"
        );
        assert_eq!(
            admission_call_order(quote! { #general { if enabled { #general } } }),
            ["general", "general"],
            "a nested duplicate shared call must be counted"
        );
        assert_eq!(
            admission_call_order(quote! {
                #general
                validate(ModuleConfigInput {
                    settings,
                    enabled: crate::general::GeneralPlan::validate_activation(
                        &policy.general, crate::general::registrations()
                    ).is_ok(),
                })?;
            }),
            ["general", "owner", "general"],
            "a duplicate shared call in a named callback-input field must be counted"
        );
        for membership in [
            quote! { { if enabled { #owner } } {} },
            quote! { {} { if enabled { #owner } } },
        ] {
            assert_eq!(
                admission_call_order(quote! { #membership #general #timing }),
                ["owner", "general", "timing", "timing"],
                "a callback in either leading membership block must precede General"
            );
        }
        assert!(
            admission_call_order(quote! {
                value.validate(input)?;
                value.validate_timing(input)?;
                value.validate_activation(input)?;
                value.resolve_endpoint(input)?;
                other_namespace::validate(input)?;
                other_namespace::validate_timing(input)?;
                other_namespace::resolve_endpoint(input)?;
                other_namespace::GeneralPlan::validate_activation(input)?;
                other_namespace::crate::general::GeneralPlan::validate_activation(input)?;
                let _ = "crate::general::GeneralPlan::validate_activation()";
                let _ = "validate_timing()";
                let _ = "validate()";
                let _ = "resolve_endpoint()";
            })
            .is_empty(),
            "method calls, other namespaces and literal spellings are not admission calls"
        );
    }

    fn assert_general_admission_import(file: &syn::File) {
        let expected = quote! {
            use crate::general::{GeneralPlan, registrations as general_registrations};
        };
        let imports = file
            .items
            .iter()
            .filter(|item| {
                matches!(item, syn::Item::Use(_))
                    && item.to_token_stream().to_string() == expected.to_string()
            })
            .count();
        assert_eq!(
            imports, 1,
            "the short call must bind to the shared checked owner"
        );
    }

    #[test]
    fn generated_general_admission_delegates_once_before_timing_and_owner_callbacks() {
        assert_admission_call_census();
        for populated in [false, true] {
            let fixture = Fixture::new();
            if populated {
                fixture.add(Role::Enrichment, "fake_context");
                fixture.add(Role::Analytics, "fake_metrics");
                fixture.add(Role::General, "fake_guard");
            }
            let found = scan(fixture.root()).unwrap();
            let generated =
                syn::parse_file(&render(&found, Adapter::Axum, &BTreeSet::new()).unwrap()).unwrap();
            assert_general_admission_import(&generated);
            let admission = generated
                .items
                .iter()
                .find_map(|item| {
                    let syn::Item::Fn(function) = item else {
                        return None;
                    };
                    (function.sig.ident == "validate_config").then_some(function)
                })
                .expect("one generated policy admission entrypoint");
            let ordered = admission_call_order(admission.block.to_token_stream());
            let original_calls = ordered
                .iter()
                .copied()
                .filter(|kind| *kind != "endpoint")
                .collect::<Vec<_>>();
            assert_eq!(
                original_calls,
                if populated {
                    vec!["general", "timing", "timing", "owner", "owner", "owner"]
                } else {
                    vec!["general", "timing", "timing"]
                },
                "nested admission or an early owner callback must not escape the census"
            );
            assert_eq!(
                ordered,
                if populated {
                    vec![
                        "general", "timing", "timing", "owner", "endpoint", "owner", "endpoint",
                        "owner",
                    ]
                } else {
                    vec!["general", "timing", "timing"]
                },
                "each enabled transmitting owner must have its central endpoint gate after its semantic callback"
            );
            let expected_path = quote! { GeneralPlan::validate_activation };
            let calls = admission
                .block
                .stmts
                .iter()
                .enumerate()
                .filter_map(|(index, statement)| {
                    let syn::Stmt::Expr(syn::Expr::Try(checked), Some(_)) = statement else {
                        return None;
                    };
                    let syn::Expr::Call(call) = checked.expr.as_ref() else {
                        return None;
                    };
                    (call.func.to_token_stream().to_string() == expected_path.to_string())
                        .then_some((index, call))
                })
                .collect::<Vec<_>>();
            // The two recipient-membership checks precede General; all timing
            // and semantic callbacks follow its single checked-plan admission.
            assert_eq!(
                calls.iter().map(|(index, _)| *index).collect::<Vec<_>>(),
                [2],
                "General must delegate once before timing and callbacks"
            );
            assert_eq!(calls[0].1.args.len(), 2);
            assert_expression(&calls[0].1.args[0], &quote! { &policy.general });
            assert_expression(&calls[0].1.args[1], &quote! { general_registrations() });
            for statement in admission
                .block
                .stmts
                .get(3..5)
                .expect("both timing validators must follow shared admission")
            {
                let syn::Stmt::Expr(syn::Expr::Try(checked), Some(_)) = statement else {
                    panic!("timing must immediately follow shared admission");
                };
                let syn::Expr::Call(call) = checked.expr.as_ref() else {
                    panic!("expected timing validator call");
                };
                assert_expression(&call.func, &quote! { validate_timing });
            }
        }
    }

    fn assert_static_source_registry(role: Role, populated: bool) {
        let fixture = Fixture::new();
        if populated {
            fixture.add(role, "fake_static_owner");
        }
        let found = scan(fixture.root()).unwrap();
        assert_eq!(found.manifests().len(), usize::from(populated));
        assert_eq!(
            found.linked(role, Adapter::Axum, &BTreeSet::new()).len(),
            usize::from(populated)
        );
        let generated = syn::parse_file(
            &render_sources(
                &found,
                fixture.root(),
                role,
                Adapter::Axum,
                &BTreeSet::new(),
            )
            .unwrap(),
        )
        .unwrap();
        let (name, expected_type) = match role {
            Role::Enrichment => ("COMPILED_ENRICHMENT", quote! { &[EnrichmentRegistration] }),
            Role::Analytics => ("COMPILED_ANALYTICS", quote! { &[AnalyticsRegistration] }),
            Role::General => ("COMPILED_GENERAL", quote! { &[GeneralRegistration] }),
        };
        let declarations = generated
            .items
            .iter()
            .filter(|item| match item {
                syn::Item::Static(declaration) => declaration.ident == name,
                syn::Item::Const(declaration) => declaration.ident == name,
                _ => false,
            })
            .collect::<Vec<_>>();
        assert_eq!(declarations.len(), 1, "one {name} registry is required");
        assert!(
            matches!(declarations[0], syn::Item::Static(_)),
            "{name} must be syn::Item::Static, not Const; populated={populated}"
        );
        let syn::Item::Static(declaration) = declarations[0] else {
            panic!("the registry must have static storage before inspecting its entries");
        };
        assert!(matches!(declaration.vis, syn::Visibility::Inherited));
        assert!(matches!(
            declaration.mutability,
            syn::StaticMutability::None
        ));
        assert_eq!(
            declaration.ty.to_token_stream().to_string(),
            expected_type.to_string()
        );
        let entries = array_expression(&declaration.expr);
        assert_eq!(entries.elems.len(), usize::from(populated));
        if populated {
            assert_expression(
                field_expression(&entries.elems[0], "key"),
                &quote! { "fake_static_owner" },
            );
        }
    }

    #[test]
    fn empty_enrichment_registry_has_static_storage() {
        assert_static_source_registry(Role::Enrichment, false);
    }

    #[test]
    fn populated_enrichment_registry_has_static_storage() {
        assert_static_source_registry(Role::Enrichment, true);
    }

    #[test]
    fn empty_analytics_registry_has_static_storage() {
        assert_static_source_registry(Role::Analytics, false);
    }

    #[test]
    fn populated_analytics_registry_has_static_storage() {
        assert_static_source_registry(Role::Analytics, true);
    }

    #[test]
    fn empty_general_registry_has_static_storage() {
        assert_static_source_registry(Role::General, false);
    }

    #[test]
    fn populated_general_registry_has_static_storage() {
        assert_static_source_registry(Role::General, true);
    }

    #[test]
    fn general_source_wiring_also_declares_one_registration_slice_even_when_empty() {
        for populated in [false, true] {
            let fixture = Fixture::new();
            if populated {
                fixture.add(Role::General, "fake_guard");
            }
            let found = scan(fixture.root()).unwrap();
            let generated = syn::parse_file(
                &render_sources(
                    &found,
                    fixture.root(),
                    Role::General,
                    Adapter::Axum,
                    &BTreeSet::new(),
                )
                .unwrap(),
            )
            .unwrap();
            assert_eq!(
                registration_keys(&generated.items),
                if populated {
                    vec!["fake_guard"]
                } else {
                    vec![]
                }
            );
        }
    }

    #[test]
    fn recipient_source_wiring_declares_one_registration_slice_even_when_empty() {
        for role in [Role::Enrichment, Role::Analytics] {
            for populated in [false, true] {
                let fixture = Fixture::new();
                if populated {
                    fixture.add(role, "fake_recipient");
                }
                let generated = recipient_source(&fixture, role);
                let entries = recipient_registration_entries(&generated.items, role);
                assert_eq!(entries.elems.len(), usize::from(populated));
                assert_eq!(generated.items.len(), usize::from(populated) + 1);
                if populated {
                    assert_expression(
                        field_expression(&entries.elems[0], "key"),
                        &quote! { "fake_recipient" },
                    );
                }
            }
        }
    }

    #[test]
    fn recipient_source_registrations_preserve_identity_contract_and_discovered_membership() {
        for (role, expected_type) in [
            (Role::Enrichment, quote! { EnrichmentRegistration }),
            (Role::Analytics, quote! { AnalyticsRegistration }),
        ] {
            let fixture = Fixture::new();
            let plain = fixture.add(role, "fake_plain");
            let gated = fixture.add(role, "fake_gated");
            Fixture::edit(&plain, role, |row| {
                row["resource_contract"] = json!("fake_plain_contract");
            });
            Fixture::edit(&gated, role, |row| {
                row["required_feature"] = json!("fake_feature");
                row["adapters"] = json!(["fastly"]);
                row["resource_contract"] = json!("fake_gated_contract");
            });
            let reference = fixture.add(role, "fake_reference");
            Fixture::edit(&reference, role, |row| row["factory"] = json!(false));
            fs::remove_file(reference.join("mod.rs")).unwrap();
            fixture.add(Role::General, "fake_other_role");
            let found = scan(fixture.root()).unwrap();
            for (adapter, features, expected) in [
                (
                    Adapter::Axum,
                    BTreeSet::new(),
                    vec![("fake_plain", "fake_plain_contract")],
                ),
                (
                    Adapter::Fastly,
                    BTreeSet::new(),
                    vec![("fake_plain", "fake_plain_contract")],
                ),
                (
                    Adapter::Axum,
                    BTreeSet::from(["fake_feature".to_owned()]),
                    vec![("fake_plain", "fake_plain_contract")],
                ),
                (
                    Adapter::Fastly,
                    BTreeSet::from(["fake_feature".to_owned()]),
                    vec![
                        ("fake_gated", "fake_gated_contract"),
                        ("fake_plain", "fake_plain_contract"),
                    ],
                ),
                (
                    Adapter::Cloudflare,
                    BTreeSet::from(["fake_feature".to_owned()]),
                    vec![],
                ),
                (Adapter::Spin, BTreeSet::new(), vec![]),
            ] {
                let generated = syn::parse_file(
                    &render_sources(&found, fixture.root(), role, adapter, &features).unwrap(),
                )
                .unwrap();
                let entries = recipient_registration_entries(&generated.items, role);
                assert_eq!(entries.elems.len(), expected.len());
                assert_eq!(generated.items.len(), expected.len() + 1);
                let modules = generated
                    .items
                    .iter()
                    .filter_map(|item| {
                        if let syn::Item::Mod(module) = item {
                            Some(module)
                        } else {
                            None
                        }
                    })
                    .collect::<Vec<_>>();
                assert_eq!(modules.len(), expected.len());
                for ((entry, module), (key, contract)) in
                    entries.elems.iter().zip(modules).zip(expected)
                {
                    let syn::Expr::Struct(record) = entry else {
                        panic!("recipient registration must be a literal struct");
                    };
                    assert_eq!(
                        record.path.to_token_stream().to_string(),
                        expected_type.to_string()
                    );
                    assert!(record.rest.is_none());
                    assert_eq!(record.fields.len(), 6);
                    assert_expression(field_expression(entry, "key"), &quote! { #key });
                    assert_expression(
                        field_expression(entry, "resource_contract"),
                        &quote! { #contract },
                    );
                    assert_eq!(module.ident, key);
                    assert_owner_source(module, &plain, &gated);
                }
            }
        }
    }

    #[test]
    fn recipient_source_data_access_preserves_each_independent_requirement() {
        let variants = [
            ("omit", quote! { Access::Omit }),
            ("optional", quote! { Access::Optional }),
            ("required", quote! { Access::Required }),
        ];
        for role in [Role::Enrichment, Role::Analytics] {
            for (ufpd, expected_ufpd) in &variants {
                for (geo, expected_geo) in &variants {
                    for (tids, expected_tids) in &variants {
                        let fixture = Fixture::new();
                        let owner = fixture.add(role, "fake_recipient");
                        Fixture::edit(&owner, role, |row| {
                            row["data_access"] = json!({
                                "ufpd": ufpd, "precise_geo": geo, "transaction_ids": tids
                            });
                        });
                        let generated = recipient_source(&fixture, role);
                        let entries = recipient_registration_entries(&generated.items, role);
                        assert_eq!(entries.elems.len(), 1);
                        assert_expression(
                            field_expression(&entries.elems[0], "data_access"),
                            &quote! {{
                                use ::auctioneer_config::modules::{Access, DataAccess};
                                DataAccess {
                                    ufpd: #expected_ufpd, precise_geo: #expected_geo,
                                    transaction_ids: #expected_tids,
                                }
                            }},
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn recipient_source_omitted_data_access_keeps_all_requirements_omitted() {
        for role in [Role::Enrichment, Role::Analytics] {
            for declaration in [None, Some(json!({}))] {
                let fixture = Fixture::new();
                let owner = fixture.add(role, "fake_recipient");
                if let Some(specified) = declaration {
                    Fixture::edit(&owner, role, |row| row["data_access"] = specified);
                }
                let generated = recipient_source(&fixture, role);
                let entries = recipient_registration_entries(&generated.items, role);
                assert_eq!(entries.elems.len(), 1);
                assert_expression(
                    field_expression(&entries.elems[0], "data_access"),
                    &quote! {{
                        use ::auctioneer_config::modules::{Access, DataAccess};
                        DataAccess {
                            ufpd: Access::Omit, precise_geo: Access::Omit,
                            transaction_ids: Access::Omit,
                        }
                    }},
                );
            }
        }
    }

    #[test]
    fn recipient_source_requirements_preserve_recipient_identity_lists_and_defaults() {
        for role in [Role::Enrichment, Role::Analytics] {
            for vendor_id in [1_u16, 37] {
                for purposes in [vec![1_u8], vec![10, 2, 6]] {
                    for interests in [None, Some(vec![7_u8, 3])] {
                        for features in [None, Some(vec![12_u8, 1, 8])] {
                            let fixture = Fixture::new();
                            let owner = fixture.add(role, "fake_recipient");
                            Fixture::edit(&owner, role, |row| {
                                row["recipient"] =
                                    json!({"vendor_id": vendor_id, "purposes": purposes});
                                if let Some(declared_interests) = &interests {
                                    row["recipient"]["legitimate_interests"] =
                                        json!(declared_interests);
                                }
                                if let Some(declared_features) = &features {
                                    row["recipient"]["special_features"] = json!(declared_features);
                                }
                            });
                            let expected_interests = interests.as_deref().unwrap_or(&[]);
                            let expected_features = features.as_deref().unwrap_or(&[]);
                            let generated = recipient_source(&fixture, role);
                            let entries = recipient_registration_entries(&generated.items, role);
                            assert_eq!(entries.elems.len(), 1);
                            assert_expression(
                                field_expression(&entries.elems[0], "recipient"),
                                &quote! {{
                                    use ::auctioneer_config::modules::RecipientRequirements;
                                    RecipientRequirements {
                                        vendor_id: #vendor_id, purposes: &[#(#purposes),*],
                                        legitimate_interests: &[#(#expected_interests),*],
                                        special_features: &[#(#expected_features),*],
                                    }
                                }},
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn recipient_source_callbacks_borrow_each_selected_concrete_settings_with_bound_lifetimes() {
        for (role, expected_factory, expected_provider, owner_factory) in [
            (
                Role::Enrichment,
                quote! { EnrichmentFactory },
                quote! { EnrichmentProvider },
                quote! { create_enrichment },
            ),
            (
                Role::Analytics,
                quote! { AnalyticsFactory },
                quote! { AnalyticsProvider },
                quote! { create_analytics },
            ),
        ] {
            for with_settings in [false, true] {
                let fixture = Fixture::new();
                for key in ["fake_alpha", "fake_zulu"] {
                    let owner = fixture.add(role, key);
                    if with_settings {
                        Fixture::edit(&owner, role, |row| {
                            row["settings"] = json!({"fields": {"endpoint": "optional_string"}});
                        });
                    }
                }
                let generated = recipient_source(&fixture, role);
                let entries = recipient_registration_entries(&generated.items, role);
                assert_eq!(entries.elems.len(), 2);
                let family = syn::parse_str::<syn::Ident>(role.name()).unwrap();
                for (entry, key) in entries.elems.iter().zip(["fake_alpha", "fake_zulu"]) {
                    let owner = syn::parse_str::<syn::Ident>(key).unwrap();
                    assert_expression(field_expression(entry, "key"), &quote! { #key });
                    assert_expression(
                        field_expression(entry, "factory"),
                        &quote! {{
                            use crate::module_settings::#family::SettingsMap;
                            fn create<'cfg>(settings: Option<&'cfg SettingsMap>) -> Box<dyn #expected_provider + 'cfg> {
                                use crate::module_settings::#family::#owner::Settings;
                                let factory: #expected_factory<Settings> = #owner::#owner_factory;
                                factory(settings.and_then(|entries| entries.#owner.as_ref()).map(|entry| &entry.settings))
                            }
                            create
                        }},
                    );
                    assert_expression(
                        field_expression(entry, "endpoint"),
                        &quote! {{
                            use crate::module_settings::#family::SettingsMap;
                            fn resolve<'cfg>(settings: Option<&'cfg SettingsMap>) -> Result<crate::ConfiguredEndpoint<'cfg>, crate::ModuleError> {
                                use crate::module_settings::#family::#owner::Settings;
                                let resolve: crate::ModuleEndpointResolver<Settings> = #owner::configured_endpoint;
                                resolve(settings.and_then(|entries| entries.#owner.as_ref()).map(|entry| &entry.settings))
                            }
                            resolve
                        }},
                    );
                }
            }
        }
    }

    #[test]
    fn general_source_requirements_preserve_each_fact_access_and_precision_expression() {
        for (fact, expected_fact, geo) in [
            ("user_keywords", quote! { GeneralFact::UserKeywords }, false),
            ("user_id", quote! { GeneralFact::UserId }, false),
            ("buyer_uid", quote! { GeneralFact::BuyerUid }, false),
            (
                "device_advertising_id",
                quote! { GeneralFact::DeviceAdvertisingId },
                false,
            ),
            (
                "user_coordinates",
                quote! { GeneralFact::UserCoordinates },
                true,
            ),
            (
                "device_coordinates",
                quote! { GeneralFact::DeviceCoordinates },
                true,
            ),
            ("device_ipv4", quote! { GeneralFact::DeviceIpv4 }, true),
            ("device_ipv6", quote! { GeneralFact::DeviceIpv6 }, true),
            ("source_tid", quote! { GeneralFact::SourceTid }, false),
            (
                "impression_tids",
                quote! { GeneralFact::ImpressionTids },
                false,
            ),
        ] {
            for (access, expected_access) in [
                ("optional", quote! { GeneralFactAccess::Optional }),
                ("required", quote! { GeneralFactAccess::Required }),
            ] {
                let precisions = if geo {
                    vec![
                        (
                            Some("exact"),
                            quote! {{
                                use ::auctioneer_config::modules::GeneralPrecision;
                                Some(GeneralPrecision::Exact)
                            }},
                        ),
                        (
                            Some("coarse"),
                            quote! {{
                                use ::auctioneer_config::modules::GeneralPrecision;
                                Some(GeneralPrecision::Coarse)
                            }},
                        ),
                    ]
                } else {
                    vec![(None, quote! { None })]
                };
                for (precision, expected_precision) in precisions {
                    let mut requirement = json!({"fact": fact, "access": access});
                    if let Some(value) = precision {
                        requirement["precision"] = json!(value);
                    }
                    assert_reader_registration(
                        &requirement,
                        &expected_fact,
                        &expected_access,
                        &expected_precision,
                    );
                }
            }
        }
    }

    #[test]
    fn general_source_no_fact_writers_preserve_request_flags_and_all_stage_expressions() {
        for (writer_stage, expected_writer, expected_other_request) in [
            (
                "processed_auction_request",
                quote! { GeneralStage::ProcessedAuctionRequest },
                quote! { GeneralStage::BidderRequest },
            ),
            (
                "bidder_request",
                quote! { GeneralStage::BidderRequest },
                quote! { GeneralStage::ProcessedAuctionRequest },
            ),
        ] {
            let fixture = Fixture::new();
            let owner = fixture.add(Role::General, "fake_writer");
            Fixture::edit(&owner, Role::General, |row| {
                row["stages"] = json!({
                    "processed_auction_request": {"facts": [], "may_add_blocking": false},
                    "bidder_request": {"facts": [], "may_add_blocking": false},
                    "raw_bidder_response": {"facts": [], "may_add_blocking": false},
                    "all_processed_bid_responses": {"facts": [], "may_add_blocking": false},
                    "auction_response": {"facts": [], "may_add_blocking": false}
                });
                row["stages"][writer_stage]["may_add_blocking"] = json!(true);
            });
            let generated = general_source(&fixture);
            let stages = general_stage_entries(&generated.items);
            assert_eq!(stages.elems.len(), 5);
            let writer = stage_entry(stages, &expected_writer);
            assert!(
                array_expression(field_expression(writer, "facts"))
                    .elems
                    .is_empty()
            );
            assert_expression(
                field_expression(writer, "may_add_blocking"),
                &quote! { true },
            );
            for expected_stage in [
                expected_other_request,
                quote! { GeneralStage::RawBidderResponse },
                quote! { GeneralStage::AllProcessedBidResponses },
                quote! { GeneralStage::AuctionResponse },
            ] {
                let observer = stage_entry(stages, &expected_stage);
                assert!(
                    array_expression(field_expression(observer, "facts"))
                        .elems
                        .is_empty()
                );
                assert_expression(
                    field_expression(observer, "may_add_blocking"),
                    &quote! { false },
                );
            }
        }
    }

    #[test]
    fn general_single_stage_sources_preserve_the_declared_stage_correspondence() {
        for (stage, expected) in [
            (
                "processed_auction_request",
                quote! { GeneralStage::ProcessedAuctionRequest },
            ),
            ("bidder_request", quote! { GeneralStage::BidderRequest }),
            (
                "raw_bidder_response",
                quote! { GeneralStage::RawBidderResponse },
            ),
            (
                "all_processed_bid_responses",
                quote! { GeneralStage::AllProcessedBidResponses },
            ),
            ("auction_response", quote! { GeneralStage::AuctionResponse }),
        ] {
            let fixture = Fixture::new();
            let owner = fixture.add(Role::General, "fake_observer");
            Fixture::edit(&owner, Role::General, |row| {
                row["stages"] = json!({
                    (stage): {"facts": [], "may_add_blocking": false}
                });
            });
            let generated = general_source(&fixture);
            let stages = general_stage_entries(&generated.items);
            assert_eq!(stages.elems.len(), 1);
            let entry = &stages.elems[0];
            assert_expression(field_expression(entry, "stage"), &expected);
            assert!(
                array_expression(field_expression(entry, "facts"))
                    .elems
                    .is_empty()
            );
            assert_expression(
                field_expression(entry, "may_add_blocking"),
                &quote! { false },
            );
        }
    }

    #[test]
    fn settings_free_owners_and_feature_adapter_exclusions_keep_exact_membership() {
        let fixture = Fixture::new();
        let plain = fixture.add(Role::General, "fake_plain");
        let gated = fixture.add(Role::General, "fake_gated");
        Fixture::edit(&gated, Role::General, |row| {
            row["required_feature"] = json!("fake_feature");
            row["adapters"] = json!(["fastly"]);
        });
        let found = scan(fixture.root()).unwrap();
        for (adapter, features, expected) in [
            (Adapter::Axum, BTreeSet::new(), vec!["fake_plain"]),
            (Adapter::Fastly, BTreeSet::new(), vec!["fake_plain"]),
            (
                Adapter::Fastly,
                BTreeSet::from(["fake_feature".to_owned()]),
                vec!["fake_gated", "fake_plain"],
            ),
            (
                Adapter::Cloudflare,
                BTreeSet::from(["fake_feature".to_owned()]),
                vec![],
            ),
        ] {
            let generated = syn::parse_file(&render(&found, adapter, &features).unwrap()).unwrap();
            let general = child(&generated.items, "general");
            let actual = fields(general, "SettingsMap")
                .iter()
                .map(|field| field.ident.as_ref().unwrap().to_string())
                .collect::<Vec<_>>();
            assert_eq!(actual, expected);
            let getter = generated
                .items
                .iter()
                .find_map(|item| {
                    if let syn::Item::Fn(function) = item
                        && function.sig.ident == "resource_contracts"
                    {
                        Some(function)
                    } else {
                        None
                    }
                })
                .expect("one generated contract getter");
            let entries = expected.iter().map(|key| quote! {
                ModuleContract { role: Role::General, key: #key, resource_contract: "fake_contract" }
            });
            assert_eq!(
                getter.block.to_token_stream().to_string(),
                quote!({ &[#(#entries,)*] }).to_string(),
            );
            let sources = syn::parse_file(
                &render_sources(&found, fixture.root(), Role::General, adapter, &features).unwrap(),
            )
            .unwrap();
            assert_eq!(registration_keys(&sources.items), expected);
            assert_eq!(sources.items.len(), expected.len().checked_add(1).unwrap());
            assert_eq!(
                sources
                    .items
                    .iter()
                    .filter(|item| matches!(item, syn::Item::Mod(_)))
                    .count(),
                expected.len()
            );
            for item in sources.items {
                if let syn::Item::Const(record) = &item {
                    assert_eq!(record.ident, "COMPILED_GENERAL");
                    continue;
                }
                let syn::Item::Mod(module) = item else {
                    panic!("source wiring must be an ordinary generated module");
                };
                assert_owner_source(&module, &plain, &gated);
            }
        }
    }
}
