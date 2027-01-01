//! Compile the settings contract with synthetic declarations in owned source copies.

#![cfg(all(unix, not(target_arch = "wasm32")))]

mod bidder_settings_compile;
#[expect(
    dead_code,
    reason = "shared build runner also supports discovery probes"
)]
mod build_workspace;

#[cfg(test)]
mod tests {
    use super::build_workspace::{
        BuildWorkspace, install_synthetic_fake, prepare_synthetic_catalog, require_success,
    };
    use std::{
        env,
        fmt::Write as _,
        fs,
        io::{Write as _, stderr},
        panic::catch_unwind,
        path::{Path, PathBuf},
        process::Command,
        str::from_utf8,
    };

    fn copy(source: &Path, destination: &Path) {
        fs::create_dir_all(destination.parent().unwrap()).unwrap();
        fs::copy(source, destination).unwrap();
    }

    #[test]
    fn generated_settings_contract_uses_actual_apis_with_only_fake_declarations() {
        let workspace = BuildWorkspace::with_prepared_crates(
            "fake_unused_probe",
            &quote::quote!(
                fn main() {}
            )
            .to_string(),
            &[
                "auctioneer-core",
                "auctioneer-exchange",
                "auctioneer-privacy",
            ],
            prepare_settings_contract,
        );
        check_reference_module_bidder_collision(&workspace);
        install_general_fixture(&workspace);
        install_recipient_fixtures(&workspace);
        install_tcf_data(&workspace);
        install_native_identity(&workspace);
        let output = workspace.cargo_package(
            "auctioneer-core",
            "test",
            &[
                "--test",
                "generated_settings_contract",
                "--",
                "--test-threads=1",
                "--show-output",
            ],
            true,
        );
        let stdout = from_utf8(&output.stdout).unwrap();
        writeln!(stderr(), "{stdout}").unwrap();
        let reference = workspace.bidder().join("src/general/fake_sibling");
        fs::remove_file(reference.join("general.toml")).unwrap();
        fs::remove_dir(reference).unwrap();
        require_success(&output, "fake generated-settings contract");
        reconcile_tests(stdout);
        run_catalog_resource_variants(&workspace);
    }

    fn reference_module(workspace: &BuildWorkspace, key: &str) -> PathBuf {
        let directory = workspace.bidder().join("src/general").join(key);
        fs::create_dir_all(&directory).unwrap();
        let declaration = serde_json::json!({
            "key": key, "role": "general", "factory": false,
            "adapters": ["fastly"], "resource_contract": "fake_namespace_contract",
            "stages": {"bidder_request": {"facts": [], "may_add_blocking": false}},
            "provenance": {"origin": "local"}
        });
        fs::write(
            directory.join("general.toml"),
            toml::to_string(&declaration).unwrap(),
        )
        .unwrap();
        directory
    }

    fn check_reference_module_bidder_collision(workspace: &BuildWorkspace) {
        let bidder_manifest: toml::Value = toml::from_str(
            &fs::read_to_string(
                workspace
                    .bidder()
                    .join("src/bidders/fake_integer_probe/bidder.toml"),
            )
            .unwrap(),
        )
        .unwrap();
        assert!(
            bidder_manifest["definitions"]
                .as_table()
                .unwrap()
                .contains_key("fake_wire_base")
        );
        let unrelated = reference_module(workspace, "fake_unrelated_reference");
        let positive = workspace.cargo_package("auctioneer-provider", "build", &["--lib"], true);
        require_success(&positive, "unlinked noncolliding module declaration");
        fs::remove_file(unrelated.join("general.toml")).unwrap();
        fs::remove_dir(unrelated).unwrap();

        let collision = reference_module(workspace, "fake_wire_base");
        let negative = workspace.cargo_package("auctioneer-provider", "build", &["--lib"], true);
        let diagnostic = String::from_utf8(negative.stderr).unwrap();
        assert!(
            !negative.status.success(),
            "the real build must reject the reference-only module/public bidder collision: {diagnostic}"
        );
        assert!(
            diagnostic.contains("module identity collides with public bidder identity"),
            "the refusal must come from the namespace guard: {diagnostic}"
        );
        fs::remove_file(collision.join("general.toml")).unwrap();
        fs::remove_dir(collision).unwrap();
    }

    const RESOURCE_TEST: &str = "sdk_validation_catalog_scratch_fits_config_charge";

    fn run_catalog_resource_variants(workspace: &BuildWorkspace) {
        let path = workspace
            .root()
            .join("crates/auctioneer-core/tests/generated_settings_contract.rs");
        let mut contract = syn::parse_file(&fs::read_to_string(&path).unwrap()).unwrap();
        let test: syn::Item = syn::parse_quote! {
            #[test]
            fn sdk_validation_catalog_scratch_fits_config_charge() {
                sdk_validation_allocation::check();
            }
        };
        contract.items.push(test);
        fs::write(path, quote::quote!(#contract).to_string()).unwrap();

        let string_path = workspace
            .bidder()
            .join("src/bidders/fake_string_probe/bidder.toml");
        let mut string: toml::Value =
            toml::from_str(&fs::read_to_string(&string_path).unwrap()).unwrap();
        assert!(
            string
                .as_table_mut()
                .unwrap()
                .remove("definitions")
                .is_some()
        );
        fs::write(string_path, toml::to_string(&string).unwrap()).unwrap();
        let integer_path = workspace
            .bidder()
            .join("src/bidders/fake_integer_probe/bidder.toml");
        let mut integer: toml::Value =
            toml::from_str(&fs::read_to_string(&integer_path).unwrap()).unwrap();
        let mut failures = Vec::new();
        let mut previous_definitions = 3;
        for count in [1_usize, 256, 512] {
            assert_eq!(
                integer["definitions"].as_table().unwrap().len(),
                previous_definitions
            );
            let definitions = (0..count)
                .map(|index| {
                    (
                        format!("fake_resource_{index:04}_{}", "n".repeat(45)),
                        toml::Value::Table(toml::toml! {
                            endpoint = "https://settings.example.test/openrtb"
                            defaultEnabled = false
                            [capabilities.site]
                            mediaTypes = ["banner"]
                        }),
                    )
                })
                .collect::<toml::Table>();
            integer["definitions"] = toml::Value::Table(definitions);
            fs::write(&integer_path, toml::to_string(&integer).unwrap()).unwrap();
            let output = workspace.cargo_package(
                "auctioneer-core",
                "test",
                &[
                    "--test",
                    "generated_settings_contract",
                    RESOURCE_TEST,
                    "--",
                    "--exact",
                    "--nocapture",
                    "--test-threads=1",
                ],
                true,
            );
            let stdout = String::from_utf8(output.stdout).unwrap();
            let diagnostic = String::from_utf8(output.stderr).unwrap();
            reconcile_resource_test(&stdout, &diagnostic, count, output.status.success());
            // Keep actual measurements visible without leaking the filtered
            // child libtest reports into the outer report-count gate.
            for measurement in diagnostic
                .lines()
                .filter(|line| line.starts_with("sdk-validation-allocation:"))
            {
                writeln!(stderr(), "{measurement}").unwrap();
            }
            if !output.status.success() {
                failures.push(format!(
                    "definitions={count}: {}\n{stdout}\n{diagnostic}",
                    output.status
                ));
            }
            previous_definitions = count;
        }
        workspace.report();
        assert!(
            failures.is_empty(),
            "catalog resource variants failed without changing config funding: {failures:?}"
        );
    }

    fn reconcile_resource_test(stdout: &str, diagnostic: &str, definitions: usize, success: bool) {
        let suffix = if success { " ... ok" } else { " ... FAILED" };
        let passed: Vec<_> = stdout
            .lines()
            .filter_map(|line| line.strip_prefix("test ")?.strip_suffix(suffix))
            .collect();
        assert_eq!(
            passed,
            [RESOURCE_TEST],
            "the actual SDK allocation case must execute once: {stdout}\n{diagnostic}"
        );
        let summary = if success {
            "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 66 filtered out"
        } else {
            "test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 66 filtered out"
        };
        assert!(stdout.contains(summary), "{stdout}\n{diagnostic}");
        let measurements: Vec<_> = diagnostic
            .lines()
            .filter(|line| line.starts_with("sdk-validation-allocation:"))
            .collect();
        assert_eq!(
            measurements.len(),
            2,
            "both resource cases must report: {diagnostic}"
        );
        for (measurement, case, payload, cap, nodes, component, charge) in [
            (
                measurements[0],
                "minimal",
                20_usize,
                155_usize,
                6_usize,
                43_573_usize,
                228_789_usize,
            ),
            (measurements[1], "invalid-tmax", 69, 204, 9, 58_035, 243_251),
        ] {
            assert!(measurement.starts_with(&format!("sdk-validation-allocation: definitions={definitions} name_bytes=64 case={case} payload={payload} backend_cap={cap} blob_cap={cap} nodes={nodes} product_bytes=1447 component_charge={component} ")), "{measurement}");
            assert!(
                measurement.ends_with(&format!("charge={charge} callbacks=0")),
                "{measurement}"
            );
        }
    }

    fn prepare_settings_contract(workspace: &BuildWorkspace) {
        prepare_synthetic_catalog(workspace.bidder());
        install_synthetic_fake(workspace.bidder());
        let source = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = source.join("../..");
        let core = workspace.root().join("crates/auctioneer-core");
        copy(
            &root.join("edgezero.toml"),
            &workspace.root().join("edgezero.toml"),
        );
        // This is a normal integration test of the copied crates, not source
        // imported into an alternate crate with substitute implementations.
        copy(
            &source.join("tests/support/generated_settings_contract.rs"),
            &core.join("tests/generated_settings_contract.rs"),
        );
        copy(
            &source.join("tests/support/generated_exchange_settings.rs"),
            &core.join("tests/generated_exchange_settings.rs"),
        );
        copy(
            &source.join("tests/support/generated_general_modules.rs"),
            &core.join("tests/generated_general_modules/mod.rs"),
        );
        for module in ["bounded_store", "config_funding_support", "fanout_limits"] {
            copy(
                &root
                    .join("crates/auctioneer-core/tests")
                    .join(module)
                    .join("mod.rs"),
                &core.join("tests").join(module).join("mod.rs"),
            );
        }
        install_settings_observations(workspace.bidder());
        for (key, fields) in [
            (
                "fake_integer_probe",
                "primary_number = 'optional_i64'\nsecondary_number = 'optional_i64'",
            ),
            ("fake_string_probe", "token = 'optional_string'"),
        ] {
            let directory = workspace.bidder().join("src/bidders").join(key);
            fs::create_dir_all(&directory).unwrap();
            fs::write(directory.join("bidder.toml"), format!(
                "key = '{key}'\nfactory = true\n[settings.fields]\n{fields}\n[provenance]\norigin = 'local'\n"
            )).unwrap();
            let (owner_source, config_source) = synthetic_config_owner(key);
            fs::write(directory.join("mod.rs"), owner_source).unwrap();
            fs::write(directory.join("config.rs"), config_source).unwrap();
            let path = directory.join("bidder.toml");
            let mut manifest: toml::Value =
                toml::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
            let names: &[(&str, Option<&str>, bool)] = if key == "fake_integer_probe" {
                &[
                    ("fake_wire_base", None, false),
                    ("fake_wire_parent", Some("fake_wire_base"), true),
                    ("fake_wire_leaf", Some("fake_wire_parent"), true),
                ]
            } else {
                &[("fake_wire_text", None, false)]
            };
            let definitions = names
                .iter()
                .map(|(name, parent, enabled)| {
                    let mut definition = toml::toml! {
                        endpoint = "https://settings.example.test/openrtb"
                        [capabilities.site]
                        mediaTypes = ["banner"]
                    };
                    definition.insert("defaultEnabled".into(), (*enabled).into());
                    if let Some(alias_base) = parent {
                        definition.insert("aliasOf".into(), (*alias_base).into());
                    }
                    ((*name).to_owned(), toml::Value::Table(definition))
                })
                .collect::<toml::Table>();
            manifest
                .as_table_mut()
                .unwrap()
                .insert("definitions".into(), toml::Value::Table(definitions));
            fs::write(path, toml::to_string(&manifest).unwrap()).unwrap();
        }
        let string_manifest = workspace
            .bidder()
            .join("src/bidders/fake_string_probe/bidder.toml");
        let mut declaration: toml::Value =
            toml::from_str(&fs::read_to_string(&string_manifest).unwrap()).unwrap();
        declaration.as_table_mut().unwrap().insert(
            "endpoint".into(),
            toml::toml! {
                [fields]
                a_route = "ZuluRoute"
                z_token = "AlphaToken"
            }
            .into(),
        );
        fs::write(string_manifest, toml::to_string(&declaration).unwrap()).unwrap();
        let reference = reference_module(workspace, "fake_sibling");
        assert!(reference.join("general.toml").is_file());
        assert!(!reference.join("mod.rs").exists());
    }

    fn install_recipient_fixtures(workspace: &BuildWorkspace) {
        for (role, key) in [
            ("enrichment", "fake_enrichment_recipient"),
            ("analytics", "fake_analytics_recipient"),
        ] {
            let canonical_key = format!("fake_{role}");
            let canonical = workspace
                .bidder()
                .join("src/test_support")
                .join(&canonical_key)
                .join(format!("{role}.toml"));
            let mut declaration: toml::Value =
                toml::from_str(&fs::read_to_string(canonical).unwrap()).unwrap();
            assert_eq!(declaration["key"].as_str(), Some(canonical_key.as_str()));
            declaration["key"] = key.into();
            let directory = workspace.bidder().join("src").join(role).join(key);
            fs::create_dir_all(&directory).unwrap();
            fs::write(
                directory.join(format!("{role}.toml")),
                toml::to_string(&declaration).unwrap(),
            )
            .unwrap();
            let source = recipient_forwarder(role, key);
            fs::write(directory.join("mod.rs"), quote::quote!(#source).to_string()).unwrap();
        }
    }

    fn recipient_forwarder(role: &str, key: &str) -> syn::File {
        let role_name = syn::parse_str::<syn::Ident>(role).unwrap();
        let owner = syn::parse_str::<syn::Ident>(key).unwrap();
        let canonical = quote::format_ident!("fake_{role}");
        let type_name = match role {
            "enrichment" => "Enrichment",
            "analytics" => "Analytics",
            _ => panic!("unexpected synthetic recipient role"),
        };
        let provider = quote::format_ident!("{type_name}Provider");
        let settings_view = quote::format_ident!("Fake{type_name}SettingsView");
        let program = quote::format_ident!("Fake{type_name}Program");
        let request = quote::format_ident!("{type_name}Request");
        let response = quote::format_ident!("{type_name}Response");
        let factory = quote::format_ident!("create_{role}_with_program");
        let create = quote::format_ident!("create_{role}");
        syn::parse2(quote::quote! {
            use crate::#role_name::#provider;
            use crate::module_settings::#role_name::#owner::Settings;
            use crate::test_support::#canonical as fake;
            use crate::{ConfiguredEndpoint, ModuleConfigError, ModuleConfigInput, ModuleError};

            fn view(settings: Option<&Settings>) -> fake::#settings_view<'_> {
                fake::#settings_view {
                    endpoint: settings.and_then(|value| value.endpoint.as_deref()),
                    forbid_construction: settings.and_then(|value| value.forbid_construction) == Some(true),
                }
            }

            pub fn #create(settings: Option<&Settings>) -> Box<dyn #provider + '_> {
                fake::#factory(view(settings), fake::#program::Run {
                    request: fake::#request::Send,
                    response: fake::#response::Decode { remaining: None },
                })
            }

            pub fn configured_endpoint<'cfg>(
                settings: Option<&'cfg Settings>,
            ) -> Result<ConfiguredEndpoint<'cfg>, ModuleError> {
                let endpoint = view(settings).endpoint.ok_or(ModuleError::InvalidInput)?;
                ConfiguredEndpoint::new(endpoint).map_err(|_error| ModuleError::InvalidInput)
            }

            pub fn validate_config(input: ModuleConfigInput<'_, Settings>) -> Result<(), ModuleConfigError> {
                let borrowed = input.settings.map(|settings| view(Some(settings)));
                fake::validate_config(ModuleConfigInput {
                    settings: borrowed.as_ref(),
                    enabled: input.enabled,
                })
            }
        })
        .unwrap()
    }

    fn install_general_fixture(workspace: &BuildWorkspace) {
        let stage = |facts: serde_json::Value, writes: bool| {
            serde_json::json!({
                "facts": facts, "may_add_blocking": writes
            })
        };
        let rows = [
            (
                "fake_general_reader",
                serde_json::json!({
                    "processed_auction_request": stage(serde_json::json!([
                        {"fact": "user_id", "access": "required"},
                        {"fact": "device_ipv4", "access": "optional", "precision": "exact"}
                    ]), false),
                    "bidder_request": stage(serde_json::json!([
                        {"fact": "device_ipv4", "access": "required", "precision": "exact"}
                    ]), false)
                }),
            ),
            (
                "fake_general_writer",
                serde_json::json!({
                    "processed_auction_request": stage(serde_json::json!([]), true),
                    "bidder_request": stage(serde_json::json!([]), false),
                    "raw_bidder_response": stage(serde_json::json!([]), false),
                    "all_processed_bid_responses": stage(serde_json::json!([]), false),
                    "auction_response": stage(serde_json::json!([]), false)
                }),
            ),
            (
                "fake_general_receiver_writer",
                serde_json::json!({
                    "bidder_request": stage(serde_json::json!([]), true)
                }),
            ),
        ];
        for (key, stages) in rows {
            let directory = workspace.bidder().join("src/general").join(key);
            fs::create_dir_all(&directory).unwrap();
            let declaration = serde_json::json!({
                "key": key, "role": "general", "factory": true,
                "adapters": ["axum", "cloudflare", "fastly", "spin"],
                "resource_contract": "fake_general_contract", "stages": stages,
                "settings": {"fields": {
                    "threshold": "optional_i64", "label": "optional_string",
                    "tokens": "optional_string_list", "credential": "optional_secret_reference",
                    "forbid_factory": "optional_bool",
                    "processed_action": "optional_string", "processed_when": "optional_string",
                    "processed_index": "optional_i64",
                    "receiver_action": "optional_string", "receiver_when": "optional_string",
                    "raw_action": "optional_string", "raw_index": "optional_i64",
                    "aggregate_action": "optional_string", "aggregate_index": "optional_i64",
                    "final_selected": "optional_i64"
                }},
                "provenance": {"origin": "local"}
            });
            fs::write(
                directory.join("general.toml"),
                toml::to_string(&declaration).unwrap(),
            )
            .unwrap();
            let owner = syn::parse_str::<syn::Ident>(key).unwrap();
            let source: syn::File = syn::parse2(quote::quote! {
                use crate::general::GeneralModule;
                use crate::module_settings::general::#owner::Settings;
                use crate::test_support::fake_general;
                use crate::{ModuleConfigError, ModuleConfigInput};
                fn view(settings: Option<&Settings>) -> fake_general::FakeGeneralSettingsView<'_> {
                    fake_general::FakeGeneralSettingsView {
                        forbid_construction: settings.and_then(|value| value.forbid_factory) == Some(true),
                        processed_action: settings.and_then(|value| value.processed_action.as_deref()),
                        processed_when: settings.and_then(|value| value.processed_when.as_deref()),
                        processed_index: settings.and_then(|value| value.processed_index),
                        receiver_action: settings.and_then(|value| value.receiver_action.as_deref()),
                        receiver_when: settings.and_then(|value| value.receiver_when.as_deref()),
                        raw_action: settings.and_then(|value| value.raw_action.as_deref()),
                        raw_index: settings.and_then(|value| value.raw_index),
                        aggregate_action: settings.and_then(|value| value.aggregate_action.as_deref()),
                        aggregate_index: settings.and_then(|value| value.aggregate_index),
                        final_selected: settings.and_then(|value| value.final_selected),
                    }
                }
                pub fn create_general(settings: Option<&Settings>) -> Box<dyn GeneralModule + '_> {
                    fake_general::create_general_from_settings(view(settings))
                }
                pub fn validate_config(input: ModuleConfigInput<'_, Settings>) -> Result<(), ModuleConfigError> {
                    fake_general::program_from_settings(view(input.settings)).map(|_program| ())
                }
            }).unwrap();
            fs::write(directory.join("mod.rs"), quote::quote!(#source).to_string()).unwrap();
        }
    }

    fn install_tcf_data(workspace: &BuildWorkspace) {
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../auctioneer-privacy/tests/data/tcf_v2/valid_full_consent.txt");
        copy(
            &source,
            &workspace.root().join(
                "crates/auctioneer-core/tests/generated_general_modules/valid_full_consent.txt",
            ),
        );
    }

    fn identity_digest(label: &[u8], parts: &[&[u8]]) -> [u8; 32] {
        use sha2::{Digest as _, Sha256};
        let encoded = serde_json::to_vec(&(label, parts)).unwrap();
        Sha256::digest(encoded).into()
    }

    fn native_identity_receipt(identities: &[(&str, [u8; 32])]) -> syn::Item {
        let constants = identities.iter().map(|(name, digest)| {
            let identifier = syn::parse_str::<syn::Ident>(name).unwrap();
            quote::quote! {
                pub(super) const #identifier: [u8; 32] = [#(#digest),*];
            }
        });
        syn::parse_quote! {
            mod fixture_identity {
                #(#constants)*
            }
        }
    }

    // Only these crates supply leaves/algorithms used by the finite native
    // storage ledger. The full lock still identifies the actual child build.
    const LAYOUT_DEPENDENCIES: [(&str, &str, &str); 10] = [
        (
            "bytes",
            "1.12.1",
            "fc652a48c352aef3ea3aed32080501cf3ef6ed5da78602a020c991775b0aff04",
        ),
        (
            "futures-executor",
            "0.3.34",
            "031b47cf1a3c6cc8bc2fc76cd437f521619387907d469316e7c0bc278f1f5432",
        ),
        (
            "hashbrown",
            "0.17.1",
            "ed5909b6e89a2db4456e54cd5f673791d7eca6732202bbf2a9cc504fe2f9b84a",
        ),
        (
            "http",
            "1.4.2",
            "6970f50e31d6fc17d3fa27329444bfa74e196cf62e95052a3f6fee181dba6425",
        ),
        (
            "idna",
            "1.1.0",
            "3b0875f23caa03898994f6ddc501886a45c7d3d62d04d2d90788d47be1b1e4de",
        ),
        (
            "ipnetwork",
            "0.21.1",
            "cf370abdafd54d13e54a620e8c3e1145f28e46cc9d704bc6d94414559df41763",
        ),
        (
            "lru",
            "0.19.1",
            "83be4da409554841af087163ad187608824ad8ca8713d8e124c8e0f704a2f92f",
        ),
        (
            "percent-encoding",
            "2.3.2",
            "9b4f627cb1b25917193a259e49bdad08f671f8d9708acfd5fe0a8c1455d87220",
        ),
        (
            "serde_json",
            "1.0.150",
            "e8014e44b4736ed0538adeecded0fce2a272f22dc9578a7eb6b2d9993c74cfb9",
        ),
        (
            "url",
            "2.5.9",
            "f00cd2407bb42c0ef17be88d4cf020f5cceffd121665bac9b8b9493a369b3b1a",
        ),
    ];

    fn layout_dependencies(lock: &[u8]) -> Result<[u8; 32], String> {
        let document: toml::Value =
            toml::from_str(from_utf8(lock).map_err(|error| error.to_string())?)
                .map_err(|error| error.to_string())?;
        let packages = document
            .get("package")
            .and_then(toml::Value::as_array)
            .ok_or_else(|| "layout dependencies: missing package table".to_owned())?;
        for (name, version, checksum) in LAYOUT_DEPENDENCIES {
            let mut matching = packages
                .iter()
                .filter(|row| row.get("name").and_then(toml::Value::as_str) == Some(name));
            let row = matching
                .next()
                .ok_or_else(|| format!("layout dependency {name}: missing"))?;
            if matching.next().is_some()
                || row.get("version").and_then(toml::Value::as_str) != Some(version)
                || row.get("checksum").and_then(toml::Value::as_str) != Some(checksum)
                || row.get("source").and_then(toml::Value::as_str)
                    != Some("registry+https://github.com/rust-lang/crates.io-index")
            {
                return Err(format!(
                    "layout dependency {name}: reviewed version/checksum required"
                ));
            }
        }
        let encoded =
            serde_json::to_vec(&LAYOUT_DEPENDENCIES).map_err(|error| error.to_string())?;
        Ok(identity_digest(
            b"reviewed finite layout dependencies",
            &[&encoded],
        ))
    }

    #[test]
    fn finite_layout_dependencies_pin_the_reviewed_external_storage_roster() {
        let names: Vec<_> = LAYOUT_DEPENDENCIES
            .iter()
            .map(|(name, _, _)| *name)
            .collect();
        assert_eq!(
            names,
            [
                "bytes",
                "futures-executor",
                "hashbrown",
                "http",
                "idna",
                "ipnetwork",
                "lru",
                "once_cell",
                "percent-encoding",
                "serde_json",
                "url",
            ]
        );
    }

    #[test]
    fn finite_layout_dependencies_ignore_unrelated_lock_edits_and_name_relevant_drift() {
        let lock =
            fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock")).unwrap();
        let accepted = layout_dependencies(&lock).unwrap();
        let mut document: toml::Value = toml::from_str(from_utf8(&lock).unwrap()).unwrap();
        let packages = document["package"].as_array_mut().unwrap();
        let unrelated = packages
            .iter_mut()
            .find(|row| row["name"].as_str() == Some("syn"))
            .unwrap();
        unrelated["version"] = toml::Value::String("99.0.0".into());
        assert_eq!(
            layout_dependencies(toml::to_string(&document).unwrap().as_bytes()),
            Ok(accepted)
        );
        for (name, _, _) in LAYOUT_DEPENDENCIES {
            for field in ["version", "checksum", "source"] {
                let mut changed = document.clone();
                let row = changed["package"]
                    .as_array_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|row| row["name"].as_str() == Some(name))
                    .unwrap();
                row[field] = toml::Value::String("fake_drift".into());
                let error =
                    layout_dependencies(toml::to_string(&changed).unwrap().as_bytes()).unwrap_err();
                assert!(error.contains(name), "{name}/{field}: {error}");
            }
            let mut duplicate = document.clone();
            let duplicated_packages = duplicate["package"].as_array_mut().unwrap();
            let duplicated_entry = duplicated_packages
                .iter()
                .find(|row| row["name"].as_str() == Some(name))
                .unwrap()
                .clone();
            duplicated_packages.push(duplicated_entry);
            assert!(
                layout_dependencies(toml::to_string(&duplicate).unwrap().as_bytes())
                    .unwrap_err()
                    .contains(name)
            );
            duplicate["package"]
                .as_array_mut()
                .unwrap()
                .retain(|row| row["name"].as_str() != Some(name));
            assert!(
                layout_dependencies(toml::to_string(&duplicate).unwrap().as_bytes())
                    .unwrap_err()
                    .contains(name)
            );
        }
    }

    fn native_compiler_identity(workspace: &BuildWorkspace, pins: &[u8]) -> Vec<u8> {
        let rust_entries: Vec<_> = from_utf8(pins)
            .unwrap()
            .lines()
            .filter(|line| line.split_whitespace().next() == Some("rust"))
            .collect();
        assert_eq!(rust_entries, ["rust 1.98.1"], "reviewed Rust pin required");
        let mut command = Command::new("rustc");
        command.env_clear().current_dir(workspace.root()).arg("-vV");
        for name in [
            "PATH",
            "HOME",
            "CARGO_HOME",
            "RUSTUP_HOME",
            "RUSTUP_TOOLCHAIN",
            "TMPDIR",
        ] {
            if let Some(value) = env::var_os(name) {
                command.env(name, value);
            }
        }
        let output = workspace.command(&mut command);
        require_success(&output, "finite fixture compiler identity");
        let identity = from_utf8(&output.stdout).unwrap();
        for (field, expected) in [
            ("release", "1.98.1"),
            ("commit-hash", "48a229ceaefd4985c50990b14116b6d856af0985"),
        ] {
            let values: Vec<_> = identity
                .lines()
                .filter_map(|line| line.split_once(": "))
                .filter_map(|(name, value)| (name == field).then_some(value))
                .collect();
            assert_eq!(values, [expected], "reviewed compiler {field} required");
        }
        output.stdout
    }

    fn install_native_identity(workspace: &BuildWorkspace) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let core = workspace.root().join("crates/auctioneer-core");
        let path = core.join("tests/generated_general_modules/mod.rs");
        let fixture = fs::read(&path).unwrap();
        let consent =
            fs::read(core.join("tests/generated_general_modules/valid_full_consent.txt")).unwrap();
        let lock = fs::read(workspace.root().join("Cargo.lock")).unwrap();
        let reviewed_lock = fs::read(root.join("Cargo.lock")).unwrap();
        let layout_dependencies = layout_dependencies(&reviewed_lock).unwrap();
        assert_eq!(
            self::layout_dependencies(&lock).unwrap(),
            layout_dependencies
        );
        let tool_versions = fs::read(root.join(".tool-versions")).unwrap();
        let actual_compiler = native_compiler_identity(workspace, &tool_versions);
        let core_manifest = fs::read(core.join("Cargo.toml")).unwrap();
        let provider_manifest = fs::read(workspace.bidder().join("Cargo.toml")).unwrap();
        let evidence =
            fs::read(root.join("docs/testing/evidence/provider-policy-layout-20261219.md"))
                .unwrap();
        let metadata = fs::read(workspace.bidder().join("src/meta.rs")).unwrap();
        let validators = fs::read(
            workspace
                .root()
                .join("crates/auctioneer-config/src/module_settings_codegen.rs"),
        )
        .unwrap();
        let registry = fs::read(workspace.bidder().join("src/registry/mod.rs")).unwrap();
        let features = identity_digest(
            b"actual copied-core invocation",
            &[
                b"test --test generated_settings_contract --no-default-features; dev test-support",
                &core_manifest,
                &provider_manifest,
            ],
        );
        let toolchain = identity_digest(
            b"actual bounded compiler identity",
            &[&actual_compiler, &tool_versions],
        );
        let lock_id = identity_digest(b"actual verified copied lock", &[&lock]);
        let source = [
            identity_digest(b"metadata source", &[&metadata, &fixture]),
            identity_digest(b"validator source", &[&validators, &fixture]),
            identity_digest(b"registry source", &[&registry, &fixture]),
            identity_digest(
                b"complete finite context source",
                &[&fixture, &core_manifest, &provider_manifest],
            ),
        ];
        let qualification = identity_digest(
            b"conditional bounded native host review",
            &[&evidence, &fixture, &consent],
        );
        let registry_storage = identity_digest(
            b"canonical fixture registry storage",
            &[&registry, &fixture],
        );
        let context_storage = identity_digest(b"finite context and setup storage", &[&fixture]);
        let [
            metadata_source,
            validator_source,
            registry_source,
            context_source,
        ] = source;
        let receipt = native_identity_receipt(&[
            ("FEATURES", features),
            ("TOOLCHAIN", toolchain),
            ("LOCK", lock_id),
            ("LAYOUT_DEPENDENCIES", layout_dependencies),
            ("METADATA", metadata_source),
            ("VALIDATORS", validator_source),
            ("REGISTRY", registry_source),
            ("CONTEXT", context_source),
            ("QUALIFICATION", qualification),
            ("REGISTRY_STORAGE", registry_storage),
            ("CONTEXT_STORAGE", context_storage),
        ]);
        let mut parsed = syn::parse_file(from_utf8(&fixture).unwrap()).unwrap();
        parsed.items.push(receipt);
        fs::write(path, quote::quote!(#parsed).to_string()).unwrap();
    }

    const EXPECTED_TESTS: [&str; 66] = [
        "config_callbacks::effective_policy_accepts_linked_authoring_but_runtime_still_requires_qualification",
        "config_callbacks::effective_policy_authoring_checks_general_and_enrichment_timing_boundaries",
        "config_callbacks::effective_policy_refuses_linked_reader_writer_conflict_before_unavailable",
        "generated_general_modules::tests::generated_general_program_reaches_every_real_trait_stage",
        "generated_general_modules::tests::generated_general_predicates_observe_presence_and_supplied_precision",
        "generated_general_modules::tests::generated_general_factory_uses_selected_request_owned_settings",
        "generated_general_modules::tests::generated_general_invalid_settings_refuse_without_constructing_a_module",
        "generated_general_modules::tests::generated_general_forbidden_constructor_requires_the_exact_sentinel",
        "generated_general_modules::tests::generated_general_instances_do_not_share_programs_or_call_history",
        "generated_general_modules::tests::projected_general_settings_outlive_authoring_policy_and_prune_unselected_owners",
        "generated_general_modules::tests::auction_plan_retains_checked_general_order_and_selected_settings_after_policy_drop",
        "generated_general_modules::tests::generated_recipient_factories_preserve_typed_settings_and_nonempty_wire_outputs",
        "generated_general_modules::tests::generated_recipient_validation_and_forbidden_factories_remain_role_local",
        "generated_general_modules::tests::finite_general_formula_covers_both_closed_programs",
        "generated_general_modules::tests::finite_general_formula_refuses_layout_drift_and_overflow",
        "generated_general_modules::tests::finite_general_corpus_refuses_drift_and_unreviewed_installation",
        "generated_general_modules::tests::finite_general_live_processed_orders_outlive_authoring_policy",
        "generated_general_modules::tests::finite_general_live_receiver_writes_remain_scoped",
        "generated_general_modules::tests::finite_recipients_live_enrichment_and_analytics_complete_once",
        "generated_general_modules::tests::finite_recipients_live_cancellation_and_aux_refusal_do_not_dispatch_analytics",
        "generated_general_modules::tests::local_general_gdpr_without_bidder_consent_reads_exact",
        "generated_general_modules::tests::local_general_optional_exact_observed_coarse",
        "generated_general_modules::tests::local_general_required_exact_denial_skips_always",
        "generated_general_modules::tests::local_general_required_exact_permitted_runs_always",
        "generated_general_modules::tests::local_general_required_exact_precision_predicate_rejects",
        "generated_general_modules::tests::module_host_fetch_controls_same_programs",
        "generated_general_modules::tests::general_host_mixed_denied_missing_prefers_unavailable",
        "generated_general_modules::tests::analytics_recipient_id_ceiling_controls_summary",
        "generated_general_modules::tests::analytics_derived_sf1_optin_controls_summary",
        "generated_general_modules::tests::analytics_host_skipped_reader_leaves_read_union",
        "config_callbacks::module_namespace_host_alias_refusal_precedes_callbacks_even_for_inactive_owners",
        "config_callbacks::effective_policy_rejects_module_aliases_from_operator_and_product_defaults",
        "generated_exchange_settings::tests::module_namespace_refuses_request_aliases_before_disabled_unknown_and_host_fallback",
        "generated_exchange_settings::tests::module_namespace_refuses_host_aliases_without_warning_or_silent_drop",
        "compiled_sdk::sdk_and_typed_paths_dispatch_discovered_callbacks_once_with_real_compiled_aliases",
        "compiled_sdk::sdk_and_typed_paths_reject_bindings_before_any_discovered_callback",
        "compiled_sdk::sdk_and_typed_paths_check_disabled_and_shadowed_supplied_settings",
        "compiled_sdk::sdk_and_typed_paths_preserve_compiled_ancestry_and_per_identity_requiredness",
        "config_callbacks::complete_policy_validation_preserves_generated_settings_and_owner_refusals",
        "config_limits::aggregate_validation_delegates_structural_limits_with_fixed_redacted_errors",
        "config_callbacks::shared_admission_rejects_settings_for_unlinked_factories",
        "config_callbacks::shared_admission_visits_each_identity_once_with_fieldwise_alias_fallback",
        "config_callbacks::shared_admission_checks_disabled_and_shadowed_supplied_values",
        "config_callbacks::shared_admission_enforces_requiredness_only_for_known_enabled_identities",
        "config_callbacks::shared_admission_rejects_bindings_before_any_callback",
        "config_callbacks::shared_admission_rejects_settings_limits_before_any_callback",
        "config_callbacks::shared_admission_redacts_rejected_values_and_credential_references",
        "config_callbacks::supplied_values_are_independent_even_when_disabled_or_overridden",
        "config_callbacks::effective_requiredness_and_fieldwise_fallback_use_the_same_callback",
        "config_callbacks::missing_null_zero_empty_and_request_local_context_remain_distinct",
        "config_callbacks::swapped_callbacks_fail_the_behavioral_contract_without_factories",
        "allocation_meter::canonical_allocator_tracks_allocations_without_refunding_deallocations",
        "config_limits::typed_settings_byte_ceiling_includes_the_envelope_and_json_escaping",
        "generated_exchange_settings::tests::both_request_and_host_aliases_borrow_settings_with_independent_field_precedence",
        "generated_exchange_settings::tests::wrong_base_or_missing_binding_never_falls_back_through_typed_projection",
        "generated_exchange_settings::tests::wrong_requested_binding_blocks_only_that_alias_before_construction",
        "generated_endpoints::generated_bindings_cannot_relax_template_membership_or_traversal_refusals",
        "generated_endpoints::generated_bindings_encode_values_through_the_existing_capped_builder",
        "generated_endpoints::query_set_validates_borrowed_macros_even_in_values_it_would_remove",
        "request_binding::settings_binding_borrows_both_entries_and_preserves_fieldwise_zero_precedence",
        "request_binding::settings_binding_enforces_limits_for_programmatic_callers_and_clears_previous_binding",
        "request_binding::settings_binding_refuses_each_wrong_or_missing_implementation_before_projection",
        "retained_owner::tests::projected_settings_alias_and_base_lookups_borrow_owned_strings_without_allocating",
        "retained_owner::tests::projecting_settings_copies_only_requested_and_resolved_base_values",
        "retention::projecting_settings_copies_selected_strings_once_independent_of_unrelated_populations",
        "runtime::malformed_generated_settings_fail_closed_without_payload_text_in_diagnostics",
    ];

    fn reconcile_tests(stdout: &str) {
        let mut expected = EXPECTED_TESTS.to_vec();
        let mut passed: Vec<_> = stdout
            .lines()
            .filter_map(|line| line.strip_prefix("test ")?.strip_suffix(" ... ok"))
            .collect();
        expected.sort_unstable();
        passed.sort_unstable();
        assert_eq!(
            passed, expected,
            "the exact child contract must execute: {stdout}"
        );
        assert!(
            stdout.contains(
                "test result: ok. 66 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out"
            ),
            "{stdout}"
        );
    }

    #[test]
    #[should_panic(expected = "the exact child contract must execute")]
    fn child_report_rejects_zero_test_success() {
        reconcile_tests(
            "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out",
        );
    }

    #[test]
    fn child_report_requires_the_complete_unique_pass_set() {
        fn report(names: &[&str]) -> String {
            let mut output = String::new();
            for name in names {
                writeln!(output, "test {name} ... ok").unwrap();
            }
            output.push_str(
                "test result: ok. 66 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out",
            );
            output
        }
        reconcile_tests(&report(&EXPECTED_TESTS));
        assert!(catch_unwind(|| reconcile_tests(&report(&EXPECTED_TESTS[1..]))).is_err());
        let mut duplicate = EXPECTED_TESTS;
        duplicate[0] = duplicate[1];
        assert!(catch_unwind(|| reconcile_tests(&report(&duplicate))).is_err());
        let mut renamed = EXPECTED_TESTS;
        renamed[0] = "fake_renamed_test";
        assert!(catch_unwind(|| reconcile_tests(&report(&renamed))).is_err());

        let resource_stdout = format!(
            "test {RESOURCE_TEST} ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 66 filtered out\n"
        );
        // Synthetic report-parser input, not captured SDK allocation evidence.
        // Actual allocation measurements come from run_catalog_resource_variants.
        let resource_diagnostic = "sdk-validation-allocation: definitions=256 name_bytes=64 case=minimal payload=20 backend_cap=155 blob_cap=155 nodes=6 product_bytes=1447 component_charge=43573 peak=1 retained=0 cumulative=1 charge=228789 callbacks=0\nsdk-validation-allocation: definitions=256 name_bytes=64 case=invalid-tmax payload=69 backend_cap=204 blob_cap=204 nodes=9 product_bytes=1447 component_charge=58035 peak=1 retained=0 cumulative=1 charge=243251 callbacks=0\n";
        reconcile_resource_test(&resource_stdout, resource_diagnostic, 256, true);
        for diagnostic in [
            resource_diagnostic.replace("definitions=256", "definitions=1"),
            resource_diagnostic.replace("name_bytes=64", "name_bytes=18"),
            resource_diagnostic.replace("backend_cap=155", "backend_cap=156"),
            resource_diagnostic.replace("product_bytes=1447", "product_bytes=1448"),
            resource_diagnostic.replace("charge=228789", "charge=43573"),
            resource_diagnostic.replace("charge=243251", "charge=58035"),
            resource_diagnostic.replace("callbacks=0", "callbacks=1"),
            resource_diagnostic.lines().next().unwrap().to_owned(),
        ] {
            assert!(
                catch_unwind(|| reconcile_resource_test(&resource_stdout, &diagnostic, 256, true))
                    .is_err()
            );
        }
        assert!(
            catch_unwind(|| reconcile_resource_test(
                "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out",
                resource_diagnostic,
                256,
                true
            ))
            .is_err()
        );
        let resource_failure = format!(
            "test {RESOURCE_TEST} ... FAILED\ntest result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 66 filtered out\n"
        );
        reconcile_resource_test(&resource_failure, resource_diagnostic, 256, false);
    }

    fn synthetic_config_owner(key: &str) -> (String, String) {
        let (validation, error) = match key {
            "fake_integer_probe" => (
                quote::quote! {
                    let requested = self.0.requested.and_then(BidderSettings::as_fake_integer_probe);
                    let base = self.0.base.and_then(BidderSettings::as_fake_integer_probe);
                    for supplied in [requested, base].into_iter().flatten() {
                        if supplied.primary_number.is_some_and(|value| value < 0) {
                            errors.add("primary_number", ValidationError::new("invalid"));
                        }
                        if supplied.secondary_number.is_some_and(|value| value < 0) {
                            errors.add("secondary_number", ValidationError::new("invalid"));
                        }
                    }
                    if self.0.enabled && self.0.definition.is_some() {
                        let resolved = auctioneer_provider::bidder_settings::fake_integer_probe::resolve(requested, base);
                        if resolved.primary_number().is_none() {
                            errors.add("primary_number", ValidationError::new("required"));
                        } else if resolved.secondary_number().is_none() {
                            errors.add("secondary_number", ValidationError::new("required"));
                        }
                    }
                },
                quote::quote! {
                    let fields = errors.field_errors();
                    let field = if fields.contains_key("primary_number") { "primary_number" } else { "secondary_number" };
                    let reason = if fields[field].iter().any(|error| error.code == "invalid") { "invalid" } else { "required" };
                    BidderConfigError {field, reason}
                },
            ),
            "fake_string_probe" => (
                quote::quote! {
                    let requested = self.0.requested.and_then(BidderSettings::as_fake_string_probe);
                    let base = self.0.base.and_then(BidderSettings::as_fake_string_probe);
                    for supplied in [requested, base].into_iter().flatten() {
                        if supplied.token.as_deref().is_some_and(str::is_empty) {
                            errors.add("token", ValidationError::new("invalid"));
                        }
                    }
                    if self.0.enabled && self.0.definition.is_some()
                        && auctioneer_provider::bidder_settings::fake_string_probe::resolve(requested, base).token().is_none() {
                        errors.add("token", ValidationError::new("required"));
                    }
                },
                quote::quote! {
                    let fields = errors.field_errors();
                    BidderConfigError { field:"token", reason: if fields["token"].iter().any(|error| error.code == "invalid") { "invalid" } else { "required" } }
                },
            ),
            _ => panic!("unknown synthetic settings owner"),
        };
        let root = quote::quote! {
            mod config;
            use crate::{BidderConfigError, BidderConfigInput};
            use validator::Validate as _;
            pub(crate) fn create_bidder() -> Box<dyn crate::Bidder> { crate::fake_synthetic::create_bidder() }
            pub(crate) fn validate_config(input: BidderConfigInput<'_>) -> Result<(), BidderConfigError> {
                crate::settings_observations::record(#key, input);
                config::Config(input).validate().map_err(config::error)
            }
        }.to_string();
        let config = quote::quote! {
            use auctioneer_provider::BidderSettings;
            use crate::{BidderConfigError, BidderConfigInput};
            use validator::{Validate, ValidationError, ValidationErrors};
            pub(super) struct Config<'a>(pub(super) BidderConfigInput<'a>);
            impl Validate for Config<'_> {
                fn validate(&self) -> Result<(), ValidationErrors> {
                    let mut errors = ValidationErrors::new();
                    #validation
                    if errors.is_empty() { Ok(()) } else { Err(errors) }
                }
            }
            pub(super) fn error(errors: ValidationErrors) -> BidderConfigError {
                #error
            }
        }
        .to_string();
        (root, config)
    }

    fn install_settings_observations(bidder: &Path) {
        let path = bidder.join("src/lib.rs");
        let mut library = syn::parse_file(&fs::read_to_string(&path).unwrap()).unwrap();
        let observations: syn::File = syn::parse2(quote::quote! {
            pub mod settings_observations {
                use crate::{BidderConfigInput, BidderSettings};
                use std::cell::RefCell;

                #[derive(Debug, PartialEq, Eq)]
                pub struct Observation {
                    pub owner: &'static str,
                    pub definition: Option<String>,
                    pub enabled: bool,
                    pub primary: Option<i64>,
                    pub secondary: Option<i64>,
                }

                thread_local! {
                    static SEEN: RefCell<Vec<Observation>> = const { RefCell::new(Vec::new()) };
                }

                pub fn record(owner: &'static str, input: BidderConfigInput<'_>) {
                    let resolved = crate::bidder_settings::fake_integer_probe::resolve(
                        input.requested.and_then(BidderSettings::as_fake_integer_probe),
                        input.base.and_then(BidderSettings::as_fake_integer_probe),
                    );
                    SEEN.with_borrow_mut(|seen| seen.push(Observation {
                        owner,
                        definition: input.definition.map(|info| info.name.clone()),
                        enabled: input.enabled,
                        primary: resolved.primary_number(),
                        secondary: resolved.secondary_number(),
                    }));
                }

                pub fn take() -> Vec<Observation> {
                    SEEN.with_borrow_mut(std::mem::take)
                }
            }
        })
        .unwrap();
        library.items.extend(observations.items);
        fs::write(path, quote::quote!(#library).to_string()).unwrap();
    }
}
