//! Config-owned Rust generation for discovered non-bidder settings.

use crate::bidder_settings_codegen::object_decoder;
use crate::module_discovery::Discovery;
use crate::module_manifest::{Adapter, Manifest, Role, SettingKind};
use proc_macro2::TokenStream;
use quote::quote;
use std::collections::BTreeSet;
use std::path::Path;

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
    let roles = [Role::Enrichment, Role::Analytics, Role::General]
        .into_iter()
        .map(|role| render_role(role, &discovery.linked(role, adapter, features)))
        .collect::<Result<Vec<_>, _>>()?;
    let has_entries = [Role::Enrichment, Role::Analytics, Role::General]
        .into_iter()
        .any(|role| !discovery.linked(role, adapter, features).is_empty());
    let optional = if has_entries {
        quote! {
            fn optional_value<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
            where D: ::serde::Deserializer<'de>, T: ::serde::Deserialize<'de> {
                T::deserialize(deserializer).map(Some)
            }
        }
    } else {
        TokenStream::new()
    };
    Ok(quote! {
        use ::std::fmt::{Formatter, Result as FmtResult};
        use ::auctioneer_config::modules::ModulePolicy as SharedModulePolicy;
        #decoder
        #optional
        #(#roles)*
        pub type ModulePolicy = SharedModulePolicy<
            enrichment::SettingsMap, analytics::SettingsMap, general::SettingsMap>;
    }
    .to_string())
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
    let mut owners = Vec::new();
    for row in discovery.linked(role, adapter, features) {
        let name = syn::parse_str::<syn::Ident>(&row.key).map_err(|error| error.to_string())?;
        let path = crate_dir
            .join("src")
            .join(role.name())
            .join(&row.key)
            .join("mod.rs");
        let source = path.to_str().ok_or("non UTF-8 module source path")?;
        owners.push(quote! { #[path = #source] pub(crate) mod #name; });
    }
    Ok(quote! { #(#owners)* }.to_string())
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
            #(if let Some(entry) = &self.#keys {
                errors.merge_self(stringify!(#keys), ::validator::Validate::validate(&entry.settings));
            })*
            if errors.is_empty() { Ok(()) } else { Err(errors) }
        }
    };
    Ok(quote! {
        pub mod #name {
            use ::std::fmt::{Debug, Formatter, Result as FmtResult};
            #(#owners)*
            #[derive(Default, ::serde::Serialize)]
            pub struct SettingsMap {
                #(#[serde(skip_serializing_if = "Option::is_none")] pub #keys: Option<#keys::Entry>,)*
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
            #[serde(deserialize_with = "crate::bidder_settings::deserialize_optional_secret_reference")]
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
            #[derive(Default, ::serde::Serialize)]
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
            #[derive(::serde::Serialize)]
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

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::{Adapter, Role, render, render_sources};
    use crate::module_discovery::{scan, test_support::Fixture};
    use quote::ToTokens as _;
    use serde_json::json;
    use std::collections::BTreeSet;
    use std::path::Path;

    fn child<'a>(items: &'a [syn::Item], name: &str) -> &'a [syn::Item] {
        let module = items
            .iter()
            .find_map(|item| match item {
                syn::Item::Mod(module) if module.ident == name => Some(module),
                _ => None,
            })
            .unwrap();
        &module.content.as_ref().unwrap().1
    }

    fn fields<'a>(items: &'a [syn::Item], name: &str) -> &'a syn::Fields {
        items
            .iter()
            .find_map(|item| match item {
                syn::Item::Struct(item) if item.ident == name => Some(&item.fields),
                _ => None,
            })
            .unwrap()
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
        let found = scan(&fixture.root).unwrap();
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
    fn all_role_catalogs_generate_one_borrowed_semantic_admission_entrypoint() {
        let fixture = Fixture::new();
        fixture.add(Role::Enrichment, "fake_context");
        fixture.add(Role::Analytics, "fake_metrics");
        fixture.add(Role::General, "fake_guard");
        let found = scan(&fixture.root).unwrap();
        let generated =
            syn::parse_file(&render(&found, Adapter::Axum, &BTreeSet::new()).unwrap()).unwrap();
        let validators = generated
            .items
            .iter()
            .filter_map(|item| match item {
                syn::Item::Fn(item) if item.sig.ident == "validate_config" => Some(item),
                _ => None,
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

    #[test]
    fn settings_free_owners_and_feature_adapter_exclusions_keep_exact_membership() {
        let fixture = Fixture::new();
        let plain = fixture.add(Role::General, "fake_plain");
        let gated = fixture.add(Role::General, "fake_gated");
        Fixture::edit(&gated, Role::General, |row| {
            row["required_feature"] = json!("fake_feature");
            row["adapters"] = json!(["fastly"]);
        });
        let found = scan(&fixture.root).unwrap();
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
            let sources = syn::parse_file(
                &render_sources(&found, &fixture.root, Role::General, adapter, &features).unwrap(),
            )
            .unwrap();
            assert_eq!(sources.items.len(), expected.len());
            for item in sources.items {
                let syn::Item::Mod(module) = item else {
                    panic!("source wiring must be an ordinary generated module");
                };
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
                let syn::Expr::Lit(value) = &value.value else {
                    panic!("literal source binding");
                };
                let syn::Lit::Str(path) = &value.lit else {
                    panic!("literal source binding");
                };
                assert_eq!(Path::new(&path.value()), source);
            }
        }
    }
}
