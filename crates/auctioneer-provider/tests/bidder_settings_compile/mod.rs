//! Compiled consumers for fixture-owned settings, independent of shipped bidders.

#![expect(
    clippy::expect_used,
    reason = "test-only compiler helpers fail loudly on fixture and child dependency errors"
)]

use super::build_workspace::{BuildWorkspace, prepare_synthetic_catalog};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf, is_separator};
use std::process::{Command, ExitStatus};

struct Harness {
    workspace: BuildWorkspace,
    target_dir: PathBuf,
    generated: RefCell<Option<PathBuf>>,
    settings_dependencies: RefCell<BTreeMap<String, BTreeSet<PathBuf>>>,
    dependency_dirs: RefCell<BTreeSet<PathBuf>>,
}

impl Harness {
    fn fixture(&self, name: &str) -> PathBuf {
        self.workspace.bidder().join("src/bidders").join(name)
    }
}

fn harness_dirs(label: &str) -> Harness {
    harness_dirs_with(label, |_| {})
}

fn harness_dirs_with(label: &str, prepare: impl FnOnce(&Path)) -> Harness {
    let workspace = BuildWorkspace::with_prepared_crates(
        label,
        &quote::quote!(
            fn main() {}
        )
        .to_string(),
        &[],
        |workspace| {
            prepare_synthetic_catalog(workspace.bidder());
            prepare(workspace.bidder());
        },
    );
    Harness {
        target_dir: workspace.target().to_owned(),
        workspace,
        generated: RefCell::new(None),
        settings_dependencies: RefCell::new(BTreeMap::new()),
        dependency_dirs: RefCell::new(BTreeSet::new()),
    }
}

fn selected_build_output(
    events: &[serde_json::Value],
    manifest: &Path,
    profile_dir: &Path,
) -> io::Result<Option<PathBuf>> {
    let mut ids = BTreeSet::new();
    for event in events {
        if event["reason"] == "compiler-artifact"
            && event["manifest_path"].as_str().map(Path::new) == Some(manifest)
            && event.get("target").and_then(|target| target.get("kind"))
                == Some(&serde_json::json!(["lib"]))
        {
            ids.insert(
                event["package_id"]
                    .as_str()
                    .ok_or_else(|| io::Error::other("missing generated-output package ID"))?,
            );
        }
    }
    if ids.len() > 1 {
        return Err(io::Error::other("ambiguous generated-output package"));
    }
    let Some(id) = ids.first() else {
        return Ok(None);
    };
    let mut selected = None;
    for event in events {
        if event["reason"] != "build-script-executed" || event["package_id"] != *id {
            continue;
        }
        let out_dir = PathBuf::from(
            event["out_dir"]
                .as_str()
                .ok_or_else(|| io::Error::other("missing generated-output directory"))?,
        );
        if !owned_build_output(&out_dir, profile_dir) || selected.replace(out_dir).is_some() {
            return Err(io::Error::other(
                "invalid or ambiguous generated-output directory",
            ));
        }
    }
    Ok(selected)
}

fn owned_build_output(out_dir: &Path, profile_dir: &Path) -> bool {
    let Some(hash_dir) = out_dir.parent() else {
        return false;
    };
    let Some(hash) = hash_dir.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    out_dir.is_absolute()
        && out_dir.to_str().is_some_and(|path| {
            !path
                .split(is_separator)
                .any(|part| matches!(part, "." | ".."))
        })
        && out_dir.file_name().is_some_and(|name| name == "out")
        && hash_dir.parent() == Some(profile_dir.join("build/auctioneer-provider").as_path())
        && !hash.is_empty()
        && hash.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn cargo_build_with_bidder_dir(harness: &Harness) -> (ExitStatus, String) {
    cargo_build_with_bidder_dir_features(harness, &[])
}

fn cargo_build_with_bidder_dir_features(
    harness: &Harness,
    features: &[&str],
) -> (ExitStatus, String) {
    *harness.generated.borrow_mut() = None;
    harness.settings_dependencies.borrow_mut().clear();
    harness.dependency_dirs.borrow_mut().clear();
    let mut arguments = vec!["--lib", "--message-format=json"];
    for &feature in features {
        arguments.extend(["--features", feature]);
    }
    let output = harness.workspace.cargo("build", &arguments, true);
    let mut diagnostic =
        String::from_utf8(output.stderr).expect("Cargo diagnostics must be valid UTF-8");
    for line in output.stdout.split(|byte| *byte == b'\n') {
        let Ok(event) = serde_json::from_slice::<serde_json::Value>(line) else {
            continue;
        };
        if event.get("reason").and_then(serde_json::Value::as_str) == Some("compiler-message")
            && let Some(rendered) = event
                .get("message")
                .and_then(|message| message.get("rendered"))
                .and_then(serde_json::Value::as_str)
        {
            diagnostic.push_str(rendered);
        }
        record_dependency(harness, &event);
    }
    let events: Vec<serde_json::Value> = output
        .stdout
        .split(|byte| *byte == b'\n')
        .filter_map(|line| serde_json::from_slice(line).ok())
        .collect();
    if let Some(out_dir) = selected_build_output(
        &events,
        &harness.workspace.bidder().join("Cargo.toml"),
        &harness.workspace.target().join("debug"),
    )
    .expect("current child build output must be unique and owned")
    {
        assert_eq!(
            fs::canonicalize(&out_dir).expect("canonical child output"),
            out_dir,
            "generated settings must use the canonical child output directory",
        );
        *harness.generated.borrow_mut() = Some(out_dir.join("bidder_settings.rs"));
    }
    (output.status, diagnostic)
}

fn write_endpoint_contract(bidder: &Path, key: &str, fields: &[(&str, &str)]) -> io::Result<()> {
    let path = bidder.join("src/bidders").join(key).join("bidder.toml");
    let mut manifest: toml::Table = toml::from_str(&fs::read_to_string(&path)?)
        .map_err(|_error| io::Error::other("invalid owned fixture manifest"))?;
    let endpoint_fields = toml::Value::Table(
        fields
            .iter()
            .map(|(field, name)| ((*field).into(), (*name).into()))
            .collect(),
    );
    manifest.insert(
        "endpoint".into(),
        toml::Value::Table(toml::Table::from_iter([("fields".into(), endpoint_fields)])),
    );
    let source = toml::to_string(&manifest).map_err(io::Error::other)?;
    fs::write(path, source)
}

/// Only this child build may supply the consumer's direct dependencies.
fn record_dependency(harness: &Harness, event: &serde_json::Value) {
    if event.get("reason").and_then(serde_json::Value::as_str) != Some("compiler-artifact") {
        return;
    }
    if let Some(filenames) = event["filenames"].as_array() {
        for filename in filenames.iter().filter_map(serde_json::Value::as_str) {
            let path = Path::new(filename);
            let Some(directory) = path.parent() else {
                continue;
            };
            let Some(package) = directory
                .parent()
                .and_then(Path::parent)
                .and_then(Path::file_name)
                .and_then(|name| name.to_str())
            else {
                continue;
            };
            let Some(hash) = directory
                .parent()
                .and_then(Path::file_name)
                .and_then(|name| name.to_str())
            else {
                continue;
            };
            let Some(name) = event
                .get("target")
                .and_then(|target| target.get("name"))
                .and_then(serde_json::Value::as_str)
            else {
                continue;
            };
            if matches!(
                path.extension().and_then(|extension| extension.to_str()),
                Some("rlib" | "so" | "dylib")
            ) && directory
                .parent()
                .and_then(Path::parent)
                .and_then(Path::parent)
                == Some(harness.workspace.target().join("debug/build").as_path())
                && directory
                    .file_name()
                    .is_some_and(|component| component == "out")
                && !hash.is_empty()
                && hash.bytes().all(|byte| byte.is_ascii_hexdigit())
                && path.file_stem().and_then(|stem| stem.to_str())
                    == Some(format!("lib{name}-{hash}").as_str())
            {
                assert!(
                    !package.is_empty(),
                    "child dependency package must not be empty"
                );
                assert_eq!(
                    fs::canonicalize(path).expect("canonical child dependency"),
                    path,
                    "child dependency must use its canonical artifact path",
                );
                harness
                    .dependency_dirs
                    .borrow_mut()
                    .insert(directory.to_owned());
            }
        }
    }
    let Some(name @ ("serde" | "serde_json" | "auctioneer_provider" | "validator")) = event
        .get("target")
        .and_then(|target| target.get("name"))
        .and_then(serde_json::Value::as_str)
    else {
        return;
    };
    let Some(filenames) = event.get("filenames").and_then(serde_json::Value::as_array) else {
        return;
    };
    for filename in filenames.iter().filter_map(serde_json::Value::as_str) {
        let path = PathBuf::from(filename);
        if path.extension().is_none_or(|extension| extension != "rlib") {
            continue;
        }
        harness
            .settings_dependencies
            .borrow_mut()
            .entry(name.to_owned())
            .or_default()
            .insert(path);
    }
}

fn write_schema(bidder: &Path, key: &str, fields: &str) {
    let directory = bidder.join("src/bidders").join(key);
    fs::create_dir_all(&directory).expect("create settings owner");
    fs::write(
        directory.join("bidder.toml"),
        format!(
            "key = '{key}'\nfactory = false\nrequired_feature = 'insecure-bidders'\n\
             [settings.fields]\n{fields}\n[provenance]\norigin = 'local'\n"
        ),
    )
    .expect("write settings declaration");
}

fn save_settings(harness: &Harness, name: &str) -> PathBuf {
    let generated = harness.generated.borrow();
    let source = generated
        .as_ref()
        .expect("current child build must report generated output")
        .with_file_name("bidder_settings.rs");
    let directory = harness.target_dir.join("settings_consumers").join(name);
    fs::create_dir_all(&directory).expect("create settings snapshot directory");
    for filename in ["bidder_settings.rs", "bidder_endpoint.rs"] {
        fs::copy(source.with_file_name(filename), directory.join(filename))
            .expect("save current generated bindings");
    }
    directory
}

fn consumer_compiler(
    directory: &Path,
    source: &Path,
    output: &Path,
    libraries: &[(&str, &Path)],
    inputs: &[(&str, &Path)],
) -> Command {
    let mut command = Command::new(env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()));
    command
        .current_dir(directory)
        .args([
            "--edition=2024",
            "-Dwarnings",
            "--crate-name",
            "settings_probe",
        ])
        .arg(source)
        .arg("-o")
        .arg(output);
    for (variable, path) in inputs {
        command.env(variable, path);
    }
    for (name, library) in libraries {
        let mut external = OsString::from(name);
        external.push("=");
        external.push(library);
        command.arg("--extern").arg(external);
        let mut search = OsString::from("dependency=");
        search.push(library.parent().expect("dependency has parent directory"));
        command.arg("-L").arg(search);
    }
    command
        .env_remove("RUSTC_WRAPPER")
        .env_remove("RUSTC_WORKSPACE_WRAPPER");
    command
}

fn compatibility_probe(directory: &Path) -> PathBuf {
    let compatibility_source = directory.join("compatibility.rs");
    fs::write(
        &compatibility_source,
        r#"
#[derive(serde::Serialize, serde::Deserialize)]
struct Probe { value: bool }
fn config_traits<T: serde::Serialize + serde::de::DeserializeOwned + validator::Validate>() {}
fn main() {
    config_traits::<auctioneer_provider::BidderSettings>();
    let probe: Probe = serde_json::from_str("{\"value\":true}").unwrap();
    assert!(probe.value);
    assert_eq!(serde_json::to_string(&probe).unwrap(), "{\"value\":true}");
}
"#,
    )
    .expect("write dependency compatibility probe");
    compatibility_source
}

fn consumer_sources(directory: &Path, source: &str) -> (PathBuf, PathBuf) {
    fs::create_dir_all(directory).expect("create consumer directory");
    let source_path = directory.join("main.rs");
    fs::write(&source_path, source).expect("write executable settings consumer");
    let compatibility_source = compatibility_probe(directory);
    (source_path, compatibility_source)
}

fn add_dependency_search(command: &mut Command, harness: &Harness) {
    for directory in harness.dependency_dirs.borrow().iter() {
        command
            .arg("-L")
            .arg(format!("dependency={}", directory.display()));
    }
}

fn execute_consumer(harness: &Harness, source: &str, inputs: &[(&str, &Path)]) {
    let directory = harness.target_dir.join("settings_consumers/consumer");
    let (source_path, compatibility_source) = consumer_sources(&directory, source);
    let dependencies = harness.settings_dependencies.borrow();
    let serde_libraries = dependencies.get("serde").expect("child must report serde");
    let json_libraries = dependencies
        .get("serde_json")
        .expect("child must report serde_json");
    let config_libraries = dependencies
        .get("auctioneer_provider")
        .expect("child must report auctioneer_provider");
    assert_eq!(config_libraries.len(), 1, "one child configuration library");
    let config_library = config_libraries
        .iter()
        .next()
        .expect("configuration library");
    let validator_libraries = dependencies
        .get("validator")
        .expect("child must report validator");
    let pairs = serde_libraries
        .len()
        .checked_mul(json_libraries.len())
        .and_then(|pairs| pairs.checked_mul(validator_libraries.len()))
        .expect("dependency pair count");
    assert!(
        (1..=16).contains(&pairs),
        "unexpected dependency variant count: {pairs}"
    );
    let mut compatible = false;
    let mut rejected = Vec::new();
    // Host/build features can produce distinct rlibs. Establish compatibility
    // independently so a generated-consumer error can never be skipped as a variant.
    for (index, (serde_path, json_path, validator_library)) in serde_libraries
        .iter()
        .flat_map(|serde_path| {
            json_libraries.iter().flat_map(move |json_path| {
                validator_libraries
                    .iter()
                    .map(move |validator_library| (serde_path, json_path, validator_library))
            })
        })
        .enumerate()
    {
        let attempt = directory.join(format!("pair_{index}"));
        fs::create_dir_all(&attempt).expect("create dependency pair directory");
        let libraries = [
            ("serde", serde_path.as_path()),
            ("serde_json", json_path.as_path()),
            ("auctioneer_provider", config_library.as_path()),
            ("validator", validator_library.as_path()),
        ];
        let mut probe = consumer_compiler(
            &attempt,
            &compatibility_source,
            &attempt.join("compatibility.rmeta"),
            &libraries,
            &[],
        );
        add_dependency_search(&mut probe, harness);
        probe.arg("--emit=metadata");
        let compatibility = harness.workspace.command(&mut probe);
        if !compatibility.status.success() {
            rejected.push(format!(
                "{} + {}:\n{}\n",
                serde_path.display(),
                json_path.display(),
                String::from_utf8_lossy(&compatibility.stderr)
            ));
            continue;
        }
        compatible = true;
        let binary = attempt.join(format!("probe{}", env::consts::EXE_SUFFIX));
        let mut command = consumer_compiler(&attempt, &source_path, &binary, &libraries, inputs);
        add_dependency_search(&mut command, harness);
        let compilation = harness.workspace.command(&mut command);
        assert!(
            compilation.status.success(),
            "settings consumer must compile with {} + {}: {}",
            serde_path.display(),
            json_path.display(),
            String::from_utf8_lossy(&compilation.stderr)
        );
        let execution = harness
            .workspace
            .command(Command::new(&binary).current_dir(&attempt));
        assert!(
            execution.status.success(),
            "settings consumer must execute: {}",
            String::from_utf8_lossy(&execution.stderr)
        );
        assert_eq!(
            execution.stdout, b"settings consumer passed\n",
            "the compiled settings consumer must reach its success marker"
        );
    }
    assert!(
        compatible,
        "no compatible child dependency pair:\n{}",
        rejected.join("\n")
    );
    harness.workspace.report();
}

fn assert_generated_settings_without_declared_schema(harness: &Harness) {
    let generated = save_settings(harness, "empty");
    execute_consumer(
        harness,
        r#"
pub use auctioneer_provider::bidder_settings;
pub mod generated {
    include!(concat!(env!("SETTINGS_BASE"), "/bidder_settings.rs"));
}
fn main() {
    fn traits<T: Clone + std::fmt::Debug + serde::Serialize + serde::de::DeserializeOwned>() {}
    traits::<generated::BidderSettings>();
    for key in ["fake_probe", "std", "serde", "V0"] {
        assert!(serde_json::from_value::<generated::BidderSettings>(serde_json::json!({
            "implementation": key, "settings": {}
        })).is_err());
    }
    for wire in [serde_json::json!({}), serde_json::json!([]), serde_json::json!(null)] {
        assert!(serde_json::from_value::<generated::BidderSettings>(wire).is_err());
    }
    println!("settings consumer passed");
}
"#,
        &[("SETTINGS_BASE", &generated)],
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cargo_output_selection_binds_owner_profile_shape_and_unique_receipt() {
        let manifest = Path::new("/fixture/crates/auctioneer-provider/Cargo.toml");
        let profile = Path::new("/fixture/target/debug");
        let artifact = serde_json::json!({"reason":"compiler-artifact", "manifest_path":manifest,
            "package_id":"fixture-package", "target":{"kind":["lib"]}});
        let output = serde_json::json!({"reason":"build-script-executed", "package_id":"fixture-package",
            "out_dir":"/fixture/target/debug/build/auctioneer-provider/a1/out"});
        assert_eq!(
            selected_build_output(&[artifact.clone(), output.clone()], manifest, profile).unwrap(),
            Some(PathBuf::from(
                "/fixture/target/debug/build/auctioneer-provider/a1/out"
            ))
        );
        selected_build_output(
            &[artifact.clone(), output.clone(), output.clone()],
            manifest,
            profile,
        )
        .unwrap_err();
        let mut foreign = output.clone();
        foreign["package_id"] = serde_json::json!("foreign-package");
        assert!(
            selected_build_output(&[artifact.clone(), foreign], manifest, profile)
                .unwrap()
                .is_none()
        );
        for path in [
            "/fixture/target/release/build/auctioneer-provider/a1/out",
            "/fixture/target/foreign-target/debug/build/auctioneer-provider/a1/out",
            "/fixture/target/debug/build/foreign/a1/out",
            "/fixture/target/debug/build/auctioneer-provider/nothex/out",
            "/fixture/target/debug/build/auctioneer-provider/a1/extra/out",
            "/fixture/target/debug/build/auctioneer-provider/../a1/out",
            "/foreign/target/debug/build/auctioneer-provider/a1/out",
            "relative/debug/build/auctioneer-provider/a1/out",
        ] {
            let mut bad = output.clone();
            bad["out_dir"] = serde_json::json!(path);
            assert!(
                selected_build_output(&[artifact.clone(), bad], manifest, profile).is_err(),
                "{path}"
            );
        }
    }

    use proc_macro2::TokenStream;

    #[test]
    fn generated_settings_without_declared_schema() {
        let harness = harness_dirs("settings_empty");
        let (status, stderr) = cargo_build_with_bidder_dir(&harness);
        assert!(status.success(), "empty settings must build: {stderr}");
        assert_generated_settings_without_declared_schema(&harness);
    }

    #[test]
    fn generated_synthetic_settings_preserve_wire_resolution_and_redaction_semantics() {
        let harness = harness_dirs_with("settings_semantics", |bidder| {
            write_schema(
                bidder,
                "fake_integer_probe",
                "primary_number = 'optional_i64'\nsecondary_number = 'optional_i64'",
            );
            write_schema(bidder, "fake_string_probe", "token = 'optional_string'");
            write_endpoint_contract(
                bidder,
                "fake_string_probe",
                &[("a_route", "ZuluRoute"), ("z_token", "AlphaToken")],
            )
            .unwrap();
            write_module_settings_schema(bidder);
        });
        let (status, stderr) = cargo_build_with_bidder_dir_features(&harness, &["test-support"]);
        assert!(status.success(), "synthetic settings must build: {stderr}");
        let generated = save_settings(&harness, "semantics");
        execute_consumer(
            &harness,
            include_str!("bidder_settings_semantics.rs"),
            &[("SETTINGS_BASE", &generated)],
        );
        assert_module_settings_consumer(&harness);
    }

    fn primary_general_settings_stages() -> serde_json::Value {
        serde_json::json!({
            "processed_auction_request": {
                "facts": [
                    {"fact": "user_id", "access": "required"},
                    {"fact": "device_ipv4", "access": "optional", "precision": "exact"}
                ],
                "may_add_blocking": false
            },
            "bidder_request": {
                "facts": [{"fact": "source_tid", "access": "optional"}],
                "may_add_blocking": false
            },
            "raw_bidder_response": {"facts": [], "may_add_blocking": false}
        })
    }

    fn module_settings_declaration(role: &str, key: &str) -> serde_json::Value {
        let mut manifest = serde_json::json!({
            "key": key, "role": role, "factory": true,
            "adapters": ["axum"],
            "resource_contract": "fake_settings_contract", "provenance": {"origin": "local"},
            "settings": {"fields": {
                "blocked_domains": "optional_string_list", "require_banner": "optional_bool",
                "threshold": "optional_i64", "credential_reference": "optional_secret_reference",
                "validation_control": "optional_string"
            }}
        });
        if key == "fake_general_settings" {
            manifest["settings"]["fields"]["additional_domains"] =
                serde_json::json!("optional_string_list");
        }
        manifest
    }

    fn write_module_settings_schema(provider: &Path) {
        for (role, key) in [
            ("enrichment", "fake_enrichment_settings"),
            ("analytics", "fake_analytics_settings"),
            ("general", "fake_general_settings"),
            ("general", "fake_sibling_settings"),
        ] {
            let directory = provider.join("src").join(role).join(key);
            fs::create_dir_all(&directory).unwrap();
            let mut manifest = module_settings_declaration(role, key);
            if role == "general" {
                manifest["stages"] = primary_general_settings_stages();
            } else {
                let (recipient, access) = if role == "enrichment" {
                    (
                        serde_json::json!({"vendor_id": 1_u16, "purposes": [1_u8],
                            "legitimate_interests": [2_u8], "special_features": [1_u8]}),
                        serde_json::json!({"ufpd": "required", "precise_geo": "optional",
                            "transaction_ids": "omit"}),
                    )
                } else {
                    (
                        serde_json::json!({"vendor_id": 2_u16, "purposes": [3_u8, 1_u8],
                            "legitimate_interests": [4_u8], "special_features": [2_u8]}),
                        serde_json::json!({"ufpd": "omit", "precise_geo": "required",
                            "transaction_ids": "optional"}),
                    )
                };
                manifest["recipient"] = recipient;
                manifest["data_access"] = access;
            }
            if key == "fake_sibling_settings" {
                manifest["resource_contract"] = serde_json::json!("fake_sibling_contract");
                manifest["stages"] = serde_json::json!({
                    "bidder_request": {
                        "facts": [
                            {"fact": "buyer_uid", "access": "optional"},
                            {"fact": "impression_tids", "access": "required"}
                        ],
                        "may_add_blocking": false
                    }
                });
            }
            fs::write(
                directory.join(format!("{role}.toml")),
                toml::to_string(&manifest).unwrap(),
            )
            .unwrap();
            let family = quote::format_ident!("{role}");
            let owner = quote::format_ident!("{key}");
            let factory = if role == "general" {
                general_factory_probe(if key == "fake_general_settings" {
                    7
                } else {
                    13
                })
            } else {
                recipient_factory_probe(role)
            };
            let source = quote::quote! {
                use crate::{ModuleConfigError, ModuleConfigInput};
                use crate::module_settings::#family::#owner::Settings;
                use std::sync::atomic::{AtomicUsize, Ordering};
                static VALIDATION_CALLS: AtomicUsize = AtomicUsize::new(0);
                // A synthetic semantic callback, not an operational role implementation.
                pub fn validate_config(input: ModuleConfigInput<'_, Settings>) -> Result<(), ModuleConfigError> {
                    let Some(settings) = input.settings else {
                        return Err(ModuleConfigError { field: "fake_settings", reason: if input.enabled {
                            "fake_required"
                        } else { "fake_unexpected_absent" } });
                    };
                    match settings.validation_control.as_deref() {
                        Some("record") => { VALIDATION_CALLS.fetch_add(1, Ordering::SeqCst); }
                        Some("probe") => return Err(ModuleConfigError {
                            field: "fake_validation_calls", reason: match VALIDATION_CALLS.load(Ordering::SeqCst) {
                                0 => "fake_zero", 1 => "fake_one", 2 => "fake_two", _ => "fake_many"
                            }
                        }),
                        Some(_) | None => {}
                    }
                    if settings.threshold.is_some_and(|value| value < 0_i64) {
                        return Err(ModuleConfigError { field: "fake_threshold", reason: "fake_negative" });
                    }
                    if settings.require_banner == Some(true) {
                        return Err(ModuleConfigError { field: "fake_enabled", reason: if input.enabled {
                            "fake_active"
                        } else { "fake_inactive" } });
                    }
                    Ok(())
                }
                #factory
            };
            fs::write(directory.join("mod.rs"), source.to_string()).unwrap();
        }
    }

    fn general_factory_probe(rejection_threshold: i64) -> TokenStream {
        quote::quote! {
            // A compiler-only borrower, not the canonical runtime fake or a qualified owner.
            struct FactoryProbe<'cfg> { settings: Option<&'cfg Settings> }
            pub fn create_general<'cfg>(settings: Option<&'cfg Settings>)
                -> Box<dyn crate::general::GeneralModule + 'cfg>
            {
                assert!(!settings.is_some_and(|value|
                    value.validation_control.as_deref() == Some("forbid_factory")));
                Box::new(FactoryProbe { settings })
            }
            impl crate::general::GeneralModule for FactoryProbe<'_> {
                fn processed_auction_request(
                    &self, _facts: &crate::general::ProcessedFacts<'_>,
                    _actions: &mut dyn crate::general::ProcessedActions,
                ) -> Result<crate::general::AuctionDecision, crate::general::GeneralError> {
                    Ok(crate::general::AuctionDecision::Continue)
                }
                fn bidder_request(
                    &self, _facts: &crate::general::BidderFacts<'_>,
                    _actions: &mut dyn crate::general::BidderActions,
                ) -> Result<crate::general::ReceiverDecision, crate::general::GeneralError> {
                    Ok(if self.settings.and_then(|value| value.threshold) == Some(#rejection_threshold) {
                        crate::general::ReceiverDecision::RejectReceiver
                    } else { crate::general::ReceiverDecision::Continue })
                }
                fn raw_bidder_response(
                    &self, _facts: &crate::general::RawResponseFacts<'_>,
                    _actions: &mut dyn crate::general::RawResponseActions,
                ) -> Result<(), crate::general::GeneralError> { Ok(()) }
                fn all_processed_bid_responses(
                    &self, _facts: &crate::general::AggregateFacts<'_>,
                    _actions: &mut dyn crate::general::AggregateActions,
                ) -> Result<(), crate::general::GeneralError> {
                    Err(crate::general::GeneralError::UnsupportedStage)
                }
                fn auction_response(&self, _facts: &crate::general::FinalFacts<'_>)
                    -> Result<(), crate::general::GeneralError>
                {
                    Err(crate::general::GeneralError::UnsupportedStage)
                }
            }
        }
    }

    fn recipient_factory_probe(role: &str) -> TokenStream {
        let type_name = match role {
            "enrichment" => "Enrichment",
            "analytics" => "Analytics",
            _ => panic!("only transmitting roles have recipient factories"),
        };
        let family = quote::format_ident!("{role}");
        let fake = quote::format_ident!("fake_{role}");
        let view = quote::format_ident!("Fake{type_name}SettingsView");
        let program = quote::format_ident!("Fake{type_name}Program");
        let request = quote::format_ident!("{type_name}Request");
        let response = quote::format_ident!("{type_name}Response");
        let provider = quote::format_ident!("{type_name}Provider");
        let factory = quote::format_ident!("create_{role}");
        let create = quote::format_ident!("create_{role}_with_program");
        let fallback = format!("https://recipient.example.test/{role}");
        quote::quote! {
            use crate::test_support::#fake as recipient_fixture;

            // Compiler-only program: URI controls borrow the existing string;
            // other controls keep their old meaning and a static destination.
            fn recipient_settings(settings: Option<&Settings>) -> recipient_fixture::#view<'_> {
                let control = settings.and_then(|value| value.validation_control.as_deref());
                recipient_fixture::#view {
                    endpoint: Some(control.filter(|value|
                        value.starts_with("https://") || value.starts_with("http://")
                    ).unwrap_or(#fallback)),
                    forbid_construction: control == Some("forbid_factory"),
                }
            }

            pub fn configured_endpoint<'cfg>(
                settings: Option<&'cfg Settings>,
            ) -> Result<crate::ConfiguredEndpoint<'cfg>, crate::ModuleError> {
                let endpoint = recipient_settings(settings).endpoint
                    .ok_or(crate::ModuleError::InvalidInput)?;
                crate::ConfiguredEndpoint::new(endpoint)
                    .map_err(|_error| crate::ModuleError::InvalidInput)
            }

            pub fn #factory<'cfg>(settings: Option<&'cfg Settings>)
                -> Box<dyn crate::#family::#provider + 'cfg>
            {
                recipient_fixture::#create(
                    recipient_settings(settings),
                    recipient_fixture::#program::Run {
                        request: recipient_fixture::#request::Send,
                        response: recipient_fixture::#response::Decode { remaining: None },
                    },
                )
            }

            struct CompilerRecipientDestination<'cfg>(crate::ConfiguredEndpoint<'cfg>);

            impl crate::ModuleEndpointValidator for CompilerRecipientDestination<'_> {
                fn validate(&self, url: &url::Url) -> Result<(), crate::EndpointRejectReason> {
                    if url.as_str() == self.0.as_str() {
                        Ok(())
                    } else {
                        Err(crate::EndpointRejectReason::AuthorityMismatch)
                    }
                }
            }

            impl Settings {
                // Keep the existing consumer dependency closure unchanged.
                pub fn compiler_recipient_destination(
                    endpoint: crate::ConfiguredEndpoint<'_>,
                ) -> impl crate::ModuleEndpointValidator + '_ {
                    CompilerRecipientDestination(endpoint)
                }
            }
        }
    }

    fn module_membership_controls() -> TokenStream {
        quote::quote! {
            let unknowns = [
                (json!({"enrichment": ["fake_missing"]}), "modules.enrichment"),
                (json!({"analytics": ["fake_missing"]}), "modules.analytics"),
                (json!({"general": {"bidder_request": ["fake_missing"]}}), "modules.general"),
            ];
            for (document, field) in unknowns {
                let candidate: ModulePolicy = serde_json::from_value(document).unwrap();
                candidate.validate().unwrap();
                assert_eq!(validate_config(&candidate), Err(ModuleConfigError { field, reason: "unknown_module" }));
            }
            let unsupported: ModulePolicy = serde_json::from_value(json!({
                "general": {"auction_response": ["fake_general_settings"]},
                "general_settings": {"fake_general_settings": {"settings": {"threshold": -1_i64}}}
            })).unwrap();
            unsupported.validate().unwrap();
            assert_eq!(validate_config(&unsupported), Err(ModuleConfigError { field: "modules.general", reason: "unsupported_stage" }));
            let missing: ModulePolicy = serde_json::from_value(json!({
                "general": {"bidder_request": ["fake_general_settings"]},
                "request_timing": {"minimum_bidder_window_ms": 17_u64, "construction_allowance_ms": 29_u64}
            })).unwrap();
            missing.validate().unwrap();
            assert_eq!(validate_config(&missing), Err(ModuleConfigError { field: "fake_settings", reason: "fake_required" }));
            let empty: ModulePolicy = serde_json::from_value(json!({})).unwrap();
            empty.validate().unwrap();
            validate_config(&empty).expect("inactive omitted owners must not be invoked");
        }
    }

    fn module_callback_controls() -> TokenStream {
        quote::quote! {
            let blocked: ModulePolicy = serde_json::from_value(json!({
                "enrichment": ["fake_enrichment_settings"],
                "enrichment_settings": {"fake_enrichment_settings": {"settings": {"validation_control": "record"}}},
                "general": {"auction_response": ["fake_general_settings"]}
            })).unwrap();
            blocked.validate().unwrap();
            assert_eq!(validate_config(&blocked), Err(ModuleConfigError { field: "modules.general", reason: "unsupported_stage" }));
            let earlier_probe: ModulePolicy = serde_json::from_value(json!({
                "enrichment_settings": {"fake_enrichment_settings": {"settings": {"validation_control": "probe"}}}
            })).unwrap();
            earlier_probe.validate().unwrap();
            assert_eq!(validate_config(&earlier_probe), Err(ModuleConfigError { field: "fake_validation_calls", reason: "fake_zero" }));
            let multiple_stages: ModulePolicy = serde_json::from_value(json!({
                "general": {"bidder_request": ["fake_general_settings"], "raw_bidder_response": ["fake_general_settings"]},
                "request_timing": {"minimum_bidder_window_ms": 17_u64, "construction_allowance_ms": 29_u64},
                "general_settings": {"fake_general_settings": {"settings": {"validation_control": "record"}}}
            })).unwrap();
            multiple_stages.validate().unwrap();
            validate_config(&multiple_stages).unwrap();
            let general_probe: ModulePolicy = serde_json::from_value(json!({
                "general_settings": {"fake_general_settings": {"settings": {"validation_control": "probe"}}}
            })).unwrap();
            general_probe.validate().unwrap();
            assert_eq!(validate_config(&general_probe), Err(ModuleConfigError { field: "fake_validation_calls", reason: "fake_one" }));
            for (role, owner) in [
                ("enrichment", "fake_enrichment_settings"),
                ("analytics", "fake_analytics_settings"),
                ("general", "fake_general_settings"),
            ] {
                let aggregate = format!("{role}_settings");
                let inactive: ModulePolicy = serde_json::from_value(json!({
                    (aggregate.clone()): {(owner): {"settings": {"threshold": -1_i64}}}
                })).unwrap();
                inactive.validate().unwrap();
                assert_eq!(validate_config(&inactive), Err(ModuleConfigError { field: "fake_threshold", reason: "fake_negative" }));
                for active in [false, true] {
                    let mut value = json!({(aggregate.clone()): {(owner): {"settings": {"require_banner": true}}}});
                    if active {
                        value[role] = if role == "general" { json!({"bidder_request": [owner], "raw_bidder_response": [owner]}) } else { json!([owner]) };
                        if role == "analytics" {
                            value["analytics_timing"] = json!({"total_lifetime_ms": 31_u64});
                        } else {
                            value["request_timing"] = json!({"minimum_bidder_window_ms": 17_u64, "construction_allowance_ms": 29_u64});
                        }
                    }
                    let candidate: ModulePolicy = serde_json::from_value(value).unwrap();
                    candidate.validate().unwrap();
                    assert_eq!(validate_config(&candidate), Err(ModuleConfigError { field: "fake_enabled", reason: if active { "fake_active" } else { "fake_inactive" } }));
                }
            }
        }
    }

    fn module_timing_controls() -> TokenStream {
        quote::quote! {
            let request_timing = json!({
                "minimum_bidder_window_ms": 17_u64, "construction_allowance_ms": 29_u64
            });
            let analytics_timing = json!({"total_lifetime_ms": 31_u64});
            for (role, owner, stage, field, timing) in [
                ("enrichment", "fake_enrichment_settings", None, "request_timing", request_timing.clone()),
                ("analytics", "fake_analytics_settings", None, "analytics_timing", analytics_timing),
                ("general", "fake_general_settings", Some("processed_auction_request"), "request_timing", request_timing.clone()),
                ("general", "fake_general_settings", Some("bidder_request"), "request_timing", request_timing),
            ] {
                let aggregate = format!("{role}_settings");
                let mut document = json!({(aggregate): {(owner): {"settings": {}}}});
                document[role] = if let Some(stage_name) = stage { json!({(stage_name): [owner]}) } else { json!([owner]) };
                let timing_missing: ModulePolicy = serde_json::from_value(document.clone()).unwrap();
                timing_missing.validate().unwrap();
                let error_field = format!("modules.{field}");
                let failure = validate_config(&timing_missing).expect_err("active roles must not acquire default timing");
                assert_eq!(failure.field, error_field);
                assert_eq!(failure.reason, "required");
                document[field] = timing;
                let supplied: ModulePolicy = serde_json::from_value(document).unwrap();
                supplied.validate().unwrap();
                validate_config(&supplied).expect("only the relevant role timing is required");
            }
            for document in [
                json!({"general": {"raw_bidder_response": ["fake_general_settings"]},
                    "general_settings": {"fake_general_settings": {"settings": {}}}}),
                json!({"enrichment_settings": {"fake_enrichment_settings": {"settings": {}}}}),
                json!({"analytics_settings": {"fake_analytics_settings": {"settings": {}}}}),
            ] {
                let unrequested: ModulePolicy = serde_json::from_value(document).unwrap();
                unrequested.validate().unwrap();
                validate_config(&unrequested).expect("inactive or response-only work needs no request timing");
            }
            for (field, value) in [
                ("request_timing", json!({"minimum_bidder_window_ms": 0_u64, "construction_allowance_ms": 29_u64})),
                ("analytics_timing", json!({"total_lifetime_ms": 0_u64})),
            ] {
                let timing_invalid: ModulePolicy = serde_json::from_value(json!({(field): value})).unwrap();
                timing_invalid.validate().expect_err("invalid timing is not valid structural input");
                let failure = validate_config(&timing_invalid).expect_err("the timing gate also refuses invalid supplied values");
                assert_eq!(failure.field, format!("modules.{field}"));
                assert_eq!(failure.reason, "invalid");
            }
            let timing_blocked: ModulePolicy = serde_json::from_value(json!({
                "enrichment": ["fake_enrichment_settings"],
                "enrichment_settings": {"fake_enrichment_settings": {"settings": {"validation_control": "record"}}}
            })).unwrap();
            timing_blocked.validate().unwrap();
            assert_eq!(validate_config(&timing_blocked), Err(ModuleConfigError { field: "modules.request_timing", reason: "required" }));
            let timing_probe: ModulePolicy = serde_json::from_value(json!({
                "enrichment_settings": {"fake_enrichment_settings": {"settings": {"validation_control": "probe"}}}
            })).unwrap();
            timing_probe.validate().unwrap();
            assert_eq!(validate_config(&timing_probe), Err(ModuleConfigError { field: "fake_validation_calls", reason: "fake_zero" }));
        }
    }

    fn module_registration_controls() -> TokenStream {
        quote::quote! {
            let contracts: Vec<_> = auctioneer_provider::module_settings::resource_contracts()
                .iter().map(|entry| (entry.role.name(), entry.key, entry.resource_contract)).collect();
            assert_eq!(contracts, [
                ("enrichment", "fake_enrichment_settings", "fake_settings_contract"),
                ("analytics", "fake_analytics_settings", "fake_settings_contract"),
                ("general", "fake_general_settings", "fake_settings_contract"),
                ("general", "fake_sibling_settings", "fake_sibling_contract"),
            ], "resource contracts must follow the actual linked role/key join");
            use auctioneer_provider::general::{self, GeneralError, ReceiverDecision};
            let declared = general::registrations();
            assert_eq!(declared.len(), 2, "each linked owner must be registered once despite multiple stages");
            assert_eq!(declared.iter().map(|entry| entry.key).collect::<Vec<_>>(),
                ["fake_general_settings", "fake_sibling_settings"]);
            let registration = &declared[0];
            assert_eq!(registration.key, "fake_general_settings");
            assert_eq!(registration.resource_contract, "fake_settings_contract");
            assert_eq!(serde_json::to_value(registration.stages).unwrap(), json!([
                {
                    "stage": "processed_auction_request",
                    "facts": [
                        {"fact": "user_id", "access": "required"},
                        {"fact": "device_ipv4", "access": "optional", "precision": "exact"}
                    ],
                    "may_add_blocking": false
                },
                {
                    "stage": "bidder_request",
                    "facts": [{"fact": "source_tid", "access": "optional"}],
                    "may_add_blocking": false
                },
                {"stage": "raw_bidder_response", "facts": [], "may_add_blocking": false}
            ]));
            assert_eq!(declared[1].resource_contract, "fake_sibling_contract");
            assert_eq!(serde_json::to_value(declared[1].stages).unwrap(), json!([
                {
                    "stage": "bidder_request",
                    "facts": [
                        {"fact": "buyer_uid", "access": "optional"},
                        {"fact": "impression_tids", "access": "required"}
                    ],
                    "may_add_blocking": false
                }
            ]));
            let no_construction: ModulePolicy = serde_json::from_value(json!({
                "general": {"bidder_request": ["fake_general_settings"]},
                "request_timing": {"minimum_bidder_window_ms": 17_u64, "construction_allowance_ms": 29_u64},
                "general_settings": {"fake_general_settings": {"settings": {
                    "validation_control": "forbid_factory"
                }}, "fake_sibling_settings": {"settings": {"validation_control": "forbid_factory"}}}
            })).unwrap();
            no_construction.validate().unwrap();
            validate_config(&no_construction).unwrap();
            struct NoActions;
            impl general::BidderActions for NoActions {
                fn add_blocking(&mut self, _change: general::BlockingAddition<'_>) -> Result<(), GeneralError> {
                    panic!("the borrowing probe must not propose actions")
                }
            }
            let facts = general::BidderFacts {
                receiver: general::ReceiverFacts { original_index: 3, requested: "fake_alias", canonical: "fake_bidder" },
                root: general::RootBlocks { advertiser_domains: None, app_bundles: None, categories: None, taxonomy: None },
                impressions: &[],
                data: None,
            };
            let borrowed: ModulePolicy = serde_json::from_value(json!({
                "general_settings": {
                    "fake_general_settings": {"settings": {"threshold": 7_i64}},
                    "fake_sibling_settings": {"settings": {"threshold": 13_i64}}
                }
            })).unwrap();
            let settings = borrowed.general_settings.as_ref();
            let empty_map = auctioneer_provider::module_settings::general::SettingsMap::default();
            for declaration in declared {
                let module = (declaration.factory)(settings);
                assert_eq!(module.bidder_request(&facts, &mut NoActions), Ok(ReceiverDecision::RejectReceiver));
                let absent = (declaration.factory)(None);
                assert_eq!(absent.bidder_request(&facts, &mut NoActions), Ok(ReceiverDecision::Continue));
                let empty = (declaration.factory)(Some(&empty_map));
                assert_eq!(empty.bidder_request(&facts, &mut NoActions), Ok(ReceiverDecision::Continue));
            }
        }
    }

    fn module_settings_projection_controls() -> TokenStream {
        quote::quote! {
            let authored = json!({
                "general_settings": {
                    "fake_general_settings": {"settings": {
                        "threshold": 7_i64,
                        "blocked_domains": ["example.net", "example.org"],
                        "credential_reference": "fake_owned_reference"
                    }},
                    "fake_sibling_settings": {"settings": {"threshold": 13_i64}}
                },
                "enrichment_settings": {"fake_enrichment_settings": {"settings": {"require_banner": false}}},
                "analytics_settings": {"fake_analytics_settings": {"settings": {"threshold": 19_i64}}}
            });
            let (general, enrichment, analytics) = {
                let policy: ModulePolicy = serde_json::from_value(authored.clone()).unwrap();
                let settings = policy.general_settings.as_ref().unwrap();
                assert!(settings.fake_general_settings.is_some());
                assert!(settings.fake_sibling_settings.is_some());
                let primary = settings.project(|key| key == "fake_general_settings");
                let sibling = settings.project(|key| key == "fake_sibling_settings");
                let none = settings.project(|_| false);
                let both = settings.project(|_| true);
                assert_eq!(serde_json::to_value(&primary).unwrap(), json!({
                    "fake_general_settings": {"settings": {
                        "threshold": 7_i64,
                        "blocked_domains": ["example.net", "example.org"],
                        "credential_reference": "fake_owned_reference"
                    }}
                }));
                assert_eq!(serde_json::to_value(sibling).unwrap(), json!({
                    "fake_sibling_settings": {"settings": {"threshold": 13_i64}}
                }));
                assert_eq!(serde_json::to_value(none).unwrap(), json!({}));
                assert_eq!(serde_json::to_value(both).unwrap(), authored["general_settings"]);
                assert_eq!(serde_json::to_value(&policy).unwrap()["general_settings"], authored["general_settings"]);
                (
                    primary,
                    policy.enrichment_settings.as_ref().unwrap().project(|key| key == "fake_enrichment_settings"),
                    policy.analytics_settings.as_ref().unwrap().project(|key| key == "fake_analytics_settings"),
                )
            };
            assert_eq!(serde_json::to_value(&general).unwrap(), json!({
                "fake_general_settings": {"settings": {
                    "threshold": 7_i64,
                    "blocked_domains": ["example.net", "example.org"],
                    "credential_reference": "fake_owned_reference"
                }}
            }));
            assert_eq!(serde_json::to_value(&enrichment).unwrap(), authored["enrichment_settings"]);
            assert_eq!(serde_json::to_value(&analytics).unwrap(), authored["analytics_settings"]);
            assert_eq!(format!("{general:?}"), "ModuleSettings(<redacted>)");
            assert_eq!(format!("{enrichment:?}"), "ModuleSettings(<redacted>)");
            assert_eq!(format!("{analytics:?}"), "ModuleSettings(<redacted>)");
            let empty = auctioneer_provider::module_settings::general::SettingsMap::default();
            assert_eq!(serde_json::to_value(empty.project(|_| true)).unwrap(), json!({}));
        }
    }

    fn module_data_demand_general_controls() -> TokenStream {
        quote::quote! {
            fn check_selected_general_data_before_copy() {
                assert_eq!(std::mem::size_of::<String>(), 24, "native consumer ABI witness");
                let mut measured_policy: ModulePolicy = serde_json::from_value(json!({
                    "general_settings": {
                        "fake_general_settings": {"settings": {
                            "blocked_domains":["example.net", "example.org"],
                            "credential_reference":"fake_owned_reference",
                            "validation_control":"ab\u{96ea}",
                            "threshold":7_i64, "require_banner":false
                        }},
                        "fake_sibling_settings": {"settings": {
                            "threshold":13_i64, "validation_control":"s"
                        }}
                    }
                })).unwrap();
                let measured_map = measured_policy.general_settings.as_mut().unwrap();
                assert_eq!(measured_map.projected_data_bytes(|_| false), Some(0));
                assert_eq!(measured_map.projected_data_bytes(|key| key == "fake_general_settings"), Some(95));
                assert_eq!(measured_map.projected_data_bytes(|key| key == "fake_sibling_settings"), Some(1));
                assert_eq!(measured_map.projected_data_bytes(|_| true), Some(96));
                {
                    let retained = &mut measured_map.fake_general_settings.as_mut().unwrap().settings;
                    let domains = retained.blocked_domains.as_mut().unwrap();
                    domains.reserve(domains.capacity());
                    assert!(domains.capacity() > domains.len());
                    for domain in domains {
                        domain.reserve(domain.capacity());
                        assert!(domain.capacity() > domain.len());
                    }
                    let reference = retained.credential_reference.as_mut().unwrap();
                    reference.reserve(reference.capacity());
                    assert!(reference.capacity() > reference.len());
                }
                assert_eq!(measured_map.projected_data_bytes(|key| key == "fake_general_settings"), Some(95));
                measured_map.fake_sibling_settings.as_mut().unwrap().settings.validation_control =
                    Some("unselected payload must not be copied".to_owned());
                assert_eq!(measured_map.projected_data_bytes(|key| key == "fake_general_settings"), Some(95));
                let owned_copy = measured_map.project(|key| key == "fake_general_settings");
                drop(measured_policy);
                assert_eq!(owned_copy.projected_data_bytes(|_| true), Some(95));
                assert_eq!(owned_copy.projected_data_bytes(|key| key == "fake_sibling_settings"), Some(0));
            }
        }
    }

    fn module_data_demand_role_controls() -> TokenStream {
        quote::quote! {
            fn check_projection_data_for_every_role() {
                let role_policy: ModulePolicy = serde_json::from_value(json!({
                    "enrichment_settings":{"fake_enrichment_settings":{"settings":{
                        "validation_control":"z", "blocked_domains":[""],
                        "credential_reference":"ref0", "threshold":19_i64,
                        "require_banner":false
                    }}},
                    "analytics_settings":{"fake_analytics_settings":{"settings":{
                        "validation_control":"lo", "blocked_domains":[],
                        "threshold":19_i64, "require_banner":true
                    }}}
                })).unwrap();
                let enrichment_map = role_policy.enrichment_settings.as_ref().unwrap();
                let analytics_map = role_policy.analytics_settings.as_ref().unwrap();
                assert_eq!(enrichment_map.projected_data_bytes(|_| true), Some(29));
                assert_eq!(enrichment_map.projected_data_bytes(|_| false), Some(0));
                assert_eq!(analytics_map.projected_data_bytes(|_| true), Some(2));
                assert_eq!(analytics_map.projected_data_bytes(|_| false), Some(0));
                let scalar_policy: ModulePolicy = serde_json::from_value(json!({
                    "general_settings":{"fake_general_settings":{"settings":{
                        "threshold":7_i64, "require_banner":false
                    }}}
                })).unwrap();
                assert_eq!(scalar_policy.general_settings.as_ref().unwrap().projected_data_bytes(|_| true), Some(0));
                let absent = auctioneer_provider::module_settings::general::SettingsMap::default();
                assert_eq!(absent.projected_data_bytes(|_| true), Some(0));
            }
        }
    }

    fn module_data_demand_callback_controls() -> TokenStream {
        quote::quote! {
            fn check_data_measurement_does_not_run_owner_callbacks() {
                let call_probe: ModulePolicy = serde_json::from_value(json!({
                    "general_settings":{"fake_general_settings":{"settings":{
                        "validation_control":"probe"
                    }}}
                })).unwrap();
                let expected_calls = ModuleConfigError {
                    field:"fake_validation_calls", reason:"fake_one"
                };
                assert_eq!(validate_config(&call_probe), Err(expected_calls));
                let recording_policy: ModulePolicy = serde_json::from_value(json!({
                    "general_settings":{"fake_general_settings":{"settings":{
                        "validation_control":"record"
                    }}}
                })).unwrap();
                assert_eq!(recording_policy.general_settings.as_ref().unwrap()
                    .projected_data_bytes(|_| true), Some(6));
                assert_eq!(validate_config(&call_probe), Err(expected_calls));
                validate_config(&recording_policy).unwrap();
                assert_eq!(validate_config(&call_probe), Err(ModuleConfigError {
                    field:"fake_validation_calls", reason:"fake_two"
                }));
            }
        }
    }

    fn module_list_cell_sibling_controls(
        aggregate: &str,
        owner: &str,
        sibling: Option<&str>,
    ) -> (TokenStream, TokenStream, TokenStream) {
        let Some(key) = sibling else {
            return (TokenStream::new(), TokenStream::new(), TokenStream::new());
        };
        let member = quote::format_ident!("{key}");
        let callback = quote::quote! {
            {
                let sibling_probe: ModulePolicy = serde_json::from_value(json!({
                    #aggregate: {#key: {"settings": {"validation_control": "probe"}}}
                })).unwrap();
                assert_eq!(validate_config(&sibling_probe), Err(ModuleConfigError {
                    field: "fake_validation_calls", reason: "fake_zero"
                }));
            }
        };
        let document = quote::quote! {
            document[#aggregate][#key] = json!({"settings": {
                "blocked_domains": ["unselected", ""], "validation_control": "record"
            }});
        };
        let checks = quote::quote! {
            assert_eq!(map.projected_list_cells(|selected| selected == #key), Some(2));
            {
                let list = map.#member.as_mut().unwrap().settings.blocked_domains.as_mut().unwrap();
                assert_eq!(list.len(), 2);
                list.reserve(list.capacity().checked_add(1).unwrap());
                assert!(list.capacity() > list.len());
                list.push("another unselected cell".to_owned());
            }
            assert_eq!(map.projected_list_cells(|selected| selected == #owner), Some(expected));
            assert_eq!(map.projected_list_cells(|selected| selected == #key), Some(3));
            assert_eq!(map.projected_list_cells(|_| true), expected.checked_add(3));
        };
        (callback, document, checks)
    }

    fn module_list_cell_controls() -> TokenStream {
        let two_lists = module_two_list_cell_controls();
        let mut roles = Vec::new();
        for (role, owner, sibling, expected_calls) in [
            ("enrichment", "fake_enrichment_settings", None, "fake_zero"),
            ("analytics", "fake_analytics_settings", None, "fake_zero"),
            (
                "general",
                "fake_general_settings",
                Some("fake_sibling_settings"),
                "fake_two",
            ),
        ] {
            let family = quote::format_ident!("{role}");
            let aggregate = format!("{role}_settings");
            let field = quote::format_ident!("{aggregate}");
            let primary = quote::format_ident!("{owner}");
            let sibling_cells = if sibling.is_some() { 2_u64 } else { 0 };
            let document_mutability = sibling.map(|_| quote::quote! { mut });
            let (sibling_callback_check, sibling_document, sibling_checks) =
                module_list_cell_sibling_controls(&aggregate, owner, sibling);
            roles.push(quote::quote! {{
                use auctioneer_provider::module_settings::#family::SettingsMap;
                let probe: ModulePolicy = serde_json::from_value(json!({
                    #aggregate: {#owner: {"settings": {"validation_control": "probe"}}}
                })).unwrap();
                let unchanged_calls = ModuleConfigError { field: "fake_validation_calls", reason: #expected_calls };
                assert_eq!(validate_config(&probe), Err(unchanged_calls));
                #sibling_callback_check
                let absent = SettingsMap::default();
                assert_eq!(absent.projected_list_cells(|_| true), Some(0));
                assert_eq!(absent.projected_list_cells(|_| false), Some(0));
                assert_eq!(absent.projected_list_cells(|selected| selected == #owner), Some(0));
                let scalar: ModulePolicy = serde_json::from_value(json!({
                    #aggregate: {#owner: {"settings": {
                        "threshold": 19_i64, "require_banner": true,
                        "validation_control": "record", "credential_reference": "ref0"
                    }}}
                })).unwrap();
                assert_eq!(scalar.#field.as_ref().unwrap().projected_list_cells(|_| true), Some(0));
                assert_eq!(scalar.#field.as_ref().unwrap().projected_list_cells(|selected| selected == #owner), Some(0));
                for (list, expected) in [
                    (json!([]), 0_u64),
                    (json!([""]), 1_u64),
                    (json!(["", "named", ""]), 3_u64),
                ] {
                    let #document_mutability document = json!({#aggregate: {#owner: {"settings": {
                        "blocked_domains": list, "validation_control": "record",
                        "threshold": 19_i64, "require_banner": false,
                        "credential_reference": "ref0"
                    }}}});
                    #sibling_document
                    let mut policy: ModulePolicy = serde_json::from_value(document).unwrap();
                    let map = policy.#field.as_mut().unwrap();
                    assert_eq!(map.projected_list_cells(|_| false), Some(0));
                    assert_eq!(map.projected_list_cells(|selected| selected == "fake_unknown"), Some(0));
                    assert_eq!(map.projected_list_cells(|selected| selected == #owner), Some(expected));
                    assert_eq!(map.projected_list_cells(|_| true), expected.checked_add(#sibling_cells));
                    {
                        let settings = &mut map.#primary.as_mut().unwrap().settings;
                        let cells = settings.blocked_domains.as_mut().unwrap();
                        cells.reserve(cells.capacity().checked_add(1).unwrap());
                        assert!(cells.capacity() > cells.len());
                        for cell in cells {
                            cell.reserve(cell.capacity().checked_add(1).unwrap());
                            assert!(cell.capacity() > cell.len());
                            cell.push_str("cell content does not change its count");
                        }
                        settings.threshold = Some(-1_i64);
                        settings.require_banner = Some(true);
                        settings.credential_reference = Some("another_reference".to_owned());
                    }
                    assert_eq!(map.projected_list_cells(|_| false), Some(0));
                    assert_eq!(map.projected_list_cells(|selected| selected == #owner), Some(expected));
                    assert_eq!(map.projected_list_cells(|_| true), expected.checked_add(#sibling_cells));
                    #sibling_checks
                    let projected = map.project(|selected| selected == #owner);
                    drop(policy);
                    assert_eq!(projected.projected_list_cells(|_| true), Some(expected));
                    assert_eq!(projected.projected_list_cells(|_| false), Some(0));
                }
                assert_eq!(validate_config(&probe), Err(unchanged_calls));
                #sibling_callback_check
            }});
        }
        quote::quote! {
            #two_lists
            fn check_projected_list_cells() {
                #(#roles)*
                check_two_list_fields();
            }
        }
    }

    fn module_two_list_cell_controls() -> TokenStream {
        quote::quote! {
            fn check_two_list_fields() {
                use auctioneer_provider::module_settings::general::SettingsMap;

                assert_eq!(std::mem::size_of::<String>(), 24);
                let document = json!({
                    "fake_general_settings": {"settings": {
                        "blocked_domains": ["one", "two"],
                        "additional_domains": ["", "three", "four"]
                    }},
                    "fake_sibling_settings": {"settings": {
                        "blocked_domains": ["sibling"]
                    }}
                });
                let map: SettingsMap = serde_json::from_value(document.clone()).unwrap();
                let primary = &map.fake_general_settings.as_ref().unwrap().settings;
                assert_eq!(primary.blocked_domains.as_ref().unwrap().len(), 2);
                assert_eq!(primary.additional_domains.as_ref().unwrap().len(), 3);
                assert_eq!(map.projected_list_cells(|key| key == "fake_general_settings"), Some(5));
                assert_eq!(map.projected_list_cells(|key| key == "fake_sibling_settings"), Some(1));
                assert_eq!(map.projected_list_cells(|_| true), Some(6));
                assert_eq!(map.projected_list_cells(|_| false), Some(0));
                assert_eq!(map.projected_list_cells(|key| key == "fake_unknown"), Some(0));
                assert_eq!(map.projected_data_bytes(|key| key == "fake_general_settings"), Some(135));
                assert_eq!(map.projected_data_bytes(|key| key == "fake_sibling_settings"), Some(31));
                assert_eq!(map.projected_data_bytes(|_| true), Some(166));
                assert_eq!(map.projected_data_bytes(|_| false), Some(0));
                assert_eq!(map.projected_data_bytes(|key| key == "fake_unknown"), Some(0));
                let projected = map.project(|key| key == "fake_general_settings");
                assert_eq!(serde_json::to_value(&map).unwrap(), document);
                drop(map);
                assert_eq!(serde_json::to_value(&projected).unwrap(), json!({
                    "fake_general_settings": {"settings": {
                        "blocked_domains": ["one", "two"],
                        "additional_domains": ["", "three", "four"]
                    }}
                }));
                assert_eq!(projected.projected_list_cells(|_| true), Some(5));
                assert_eq!(projected.projected_data_bytes(|_| true), Some(135));
                assert_eq!(projected.projected_list_cells(|key| key == "fake_sibling_settings"), Some(0));
                assert_eq!(projected.projected_data_bytes(|key| key == "fake_sibling_settings"), Some(0));
            }
        }
    }

    fn recipient_assertion_controls() -> TokenStream {
        quote::quote! {
            fn assert_recipient_request(
                outcome: auctioneer_provider::SinkOutcome,
                endpoint: &str,
                expected: serde_json::Value,
            ) {
                assert!(outcome.errors.is_empty());
                assert_eq!(outcome.accepted.len(), 1);
                let request = &outcome.accepted[0];
                assert_eq!(request.url(), endpoint);
                assert_eq!(request.method(), "POST");
                assert_eq!(request.headers().collect::<Vec<_>>(),
                    [("Content-Type", "application/json")]);
                assert!(request.covered_imp_ids().next().is_none());
                assert!(!request.body().is_empty());
                assert_eq!(serde_json::from_slice::<serde_json::Value>(request.body()).unwrap(), expected);
            }

            fn assert_recipient_sentinel(construct: impl FnOnce(), expected: Option<&str>) {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(construct));
                match expected {
                    Some(expected) => {
                        let payload = result.expect_err("only the selected forbidden settings must panic");
                        assert_eq!(payload.downcast_ref::<&str>().copied(), Some(expected));
                    }
                    None => assert!(result.is_ok(), "unrelated or absent controls must not forbid construction"),
                }
            }

        }
    }

    fn recipient_registration_controls() -> TokenStream {
        quote::quote! {
                use auctioneer_provider::{
                    BidderHttpResponse, CallBudget, ModuleError, ModuleRequestConstruction, SinkLimits,
                };
                use auctioneer_provider::analytics::{self, AnalyticsOutcome, AnalyticsSummary};
                use auctioneer_provider::enrichment::{self, ContentContext, ContextualFacts, ContextualPatch};
                use auctioneer_provider::module_settings::analytics::{
                    SettingsMap as AnalyticsMap, fake_analytics_settings::Settings as AnalyticsSettings,
                };
                use auctioneer_provider::module_settings::enrichment::{
                    SettingsMap as EnrichmentMap, fake_enrichment_settings::Settings as EnrichmentSettings,
                };
                use std::time::Duration;

                let enrichments = enrichment::registrations();
                let analytics = analytics::registrations();
                assert_eq!((enrichments.len(), analytics.len()), (1, 1),
                    "both discovered recipient owners need executable registrations");
                let enrichment = &enrichments[0];
                let analytics = &analytics[0];
                assert_eq!((enrichment.key, enrichment.resource_contract),
                    ("fake_enrichment_settings", "fake_settings_contract"));
                assert_eq!((analytics.key, analytics.resource_contract),
                    ("fake_analytics_settings", "fake_settings_contract"));
                assert_eq!(serde_json::to_value(&enrichment.data_access).unwrap(),
                    json!({"ufpd": "required", "precise_geo": "optional", "transaction_ids": "omit"}));
                assert_eq!(serde_json::to_value(&analytics.data_access).unwrap(),
                    json!({"ufpd": "omit", "precise_geo": "required", "transaction_ids": "optional"}));
                for (recipient, vendor, purposes, interests, features) in [
                    (enrichment.recipient, 1_u16, &[1_u8][..], &[2_u8][..], &[1_u8][..]),
                    (analytics.recipient, 2_u16, &[3_u8, 1][..], &[4_u8][..], &[2_u8][..]),
                ] {
                    assert_eq!(recipient.vendor_id, vendor);
                    assert_eq!(recipient.purposes, purposes);
                    assert_eq!(recipient.legitimate_interests, interests);
                    assert_eq!(recipient.special_features, features);
                }

                let (enrichment_map, analytics_map) = {
                    let author: ModulePolicy = serde_json::from_value(json!({
                        "enrichment_settings": {"fake_enrichment_settings": {"settings": {
                            "validation_control": "https://recipient.example.test/patch?role=enrichment"
                        }}},
                        "analytics_settings": {"fake_analytics_settings": {"settings": {
                            "validation_control": "https://recipient.example.test/report?role=analytics"
                        }}}
                    })).unwrap();
                    author.validate().unwrap();
                    validate_config(&author).unwrap();
                    let enrichment = author.enrichment_settings.as_ref().unwrap();
                    let analytics = author.analytics_settings.as_ref().unwrap();
                    let projected_enrichment = enrichment.project(|key| key == "fake_enrichment_settings");
                    let projected_analytics = analytics.project(|key| key == "fake_analytics_settings");
                    assert_ne!(enrichment.fake_enrichment_settings.as_ref().unwrap().settings.validation_control.as_ref().unwrap().as_ptr(),
                        projected_enrichment.fake_enrichment_settings.as_ref().unwrap().settings.validation_control.as_ref().unwrap().as_ptr());
                    assert_ne!(analytics.fake_analytics_settings.as_ref().unwrap().settings.validation_control.as_ref().unwrap().as_ptr(),
                        projected_analytics.fake_analytics_settings.as_ref().unwrap().settings.validation_control.as_ref().unwrap().as_ptr());
                    (projected_enrichment, projected_analytics)
                };
                let enrichment_literal = enrichment_map.fake_enrichment_settings.as_ref().unwrap()
                    .settings.validation_control.as_deref().unwrap();
                let analytics_literal = analytics_map.fake_analytics_settings.as_ref().unwrap()
                    .settings.validation_control.as_deref().unwrap();
                let enrichment_endpoint = (enrichment.endpoint)(Some(&enrichment_map)).unwrap();
                let analytics_endpoint = (analytics.endpoint)(Some(&analytics_map)).unwrap();
                assert_eq!(enrichment_endpoint.as_str(), "https://recipient.example.test/patch?role=enrichment");
                assert_eq!(analytics_endpoint.as_str(), "https://recipient.example.test/report?role=analytics");
                assert!(std::ptr::eq(enrichment_endpoint.as_str().as_ptr(), enrichment_literal.as_ptr()));
                assert!(std::ptr::eq(analytics_endpoint.as_str().as_ptr(), analytics_literal.as_ptr()));
        }
    }

    fn recipient_forwarding_controls() -> TokenStream {
        quote::quote! {
                let enrichment_provider = (enrichment.factory)(Some(&enrichment_map));
                let analytics_provider = (analytics.factory)(Some(&analytics_map));
                let remaining = Duration::from_millis(19);
                let enrichment_budget = CallBudget::new(1);
                let enrichment_destination = EnrichmentSettings::compiler_recipient_destination(enrichment_endpoint);
                let mut enrichment_sink = ModuleRequestConstruction::new(
                    SinkLimits::new(1024, 1), &enrichment_budget, &enrichment_destination);
                assert_eq!(enrichment_provider.make_requests(&ContextualFacts {
                    site_domain: Some("publisher.example"), content_context: Some(ContentContext::Text),
                }, remaining, &mut enrichment_sink.as_sink()), Ok(()));
                assert_eq!(enrichment_sink.accepted_count(), 1);
                assert_eq!(enrichment_budget.remaining(), 0);
                assert_recipient_request(enrichment_sink.into_outcome(), enrichment_literal,
                    json!({"site_domain": "publisher.example", "content_context": 5_i64}));

                let analytics_budget = CallBudget::new(1);
                let analytics_destination = AnalyticsSettings::compiler_recipient_destination(analytics_endpoint);
                let mut analytics_sink = ModuleRequestConstruction::new(
                    SinkLimits::new(1024, 1), &analytics_budget, &analytics_destination);
                let summary = AnalyticsSummary::new(
                    AnalyticsOutcome::Bids, 5, 3, 3, 2, Duration::from_millis(17)).unwrap();
                assert_eq!(analytics_provider.make_requests(&summary, remaining, &mut analytics_sink.as_sink()), Ok(()));
                assert_eq!(analytics_sink.accepted_count(), 1);
                assert_eq!(analytics_budget.remaining(), 0);
                assert_recipient_request(analytics_sink.into_outcome(), analytics_literal,
                    json!({"outcome": "bids", "admitted": 5_u32, "attempted": 3_u32,
                        "successful": 3_u32, "failed": 2_u32,
                        "elapsed": {"secs": 0_u64, "nanos": 17_000_000_u32}}));

                let patch = BidderHttpResponse::new(200, vec![],
                    serde_json::to_vec(&json!({"id": "5"})).unwrap()).within_node_budget(16);
                assert_eq!(enrichment_provider.make_patch(&patch, remaining), Ok(ContextualPatch {
                    site_content_context: Some(ContentContext::Text),
                }));
                assert_eq!(enrichment_provider.make_patch(&patch, remaining), Err(ModuleError::InvalidResponse));
                assert!(patch.parse_bid_response().is_err());
                let delivered = BidderHttpResponse::new(200, vec![],
                    serde_json::to_vec(&json!({"id": "delivered"})).unwrap()).within_node_budget(16);
                assert_eq!(analytics_provider.read_status(&delivered, remaining), Ok(()));
                assert_eq!(analytics_provider.read_status(&delivered, remaining), Err(ModuleError::InvalidResponse));
                assert!(delivered.parse_bid_response().is_err());
        }
    }

    fn recipient_sentinel_controls() -> TokenStream {
        quote::quote! {
                for enrichment_forbidden in [false, true] {
                    for analytics_forbidden in [false, true] {
                        let policy: ModulePolicy = serde_json::from_value(json!({
                            "enrichment_settings": {"fake_enrichment_settings": {"settings": {
                                "validation_control": if enrichment_forbidden { "forbid_factory" } else { "forbid_factory_suffix" }
                            }}},
                            "analytics_settings": {"fake_analytics_settings": {"settings": {
                                "validation_control": if analytics_forbidden { "forbid_factory" } else { "forbid_factory_suffix" }
                            }}}
                        })).unwrap();
                        policy.validate().unwrap();
                        validate_config(&policy).unwrap();
                        assert_eq!((enrichment.endpoint)(policy.enrichment_settings.as_ref()).unwrap().as_str(),
                            "https://recipient.example.test/enrichment");
                        assert_eq!((analytics.endpoint)(policy.analytics_settings.as_ref()).unwrap().as_str(),
                            "https://recipient.example.test/analytics");
                        assert_recipient_sentinel(|| {
                            let _provider = (enrichment.factory)(policy.enrichment_settings.as_ref());
                        }, enrichment_forbidden.then_some("fake_enrichment_forbidden_construction"));
                        assert_recipient_sentinel(|| {
                            let _provider = (analytics.factory)(policy.analytics_settings.as_ref());
                        }, analytics_forbidden.then_some("fake_analytics_forbidden_construction"));
                    }
                }
                let empty_enrichment = EnrichmentMap::default();
                for selected in [None, Some(&empty_enrichment)] {
                    assert_eq!((enrichment.endpoint)(selected).unwrap().as_str(), "https://recipient.example.test/enrichment");
                    assert_recipient_sentinel(|| { let _provider = (enrichment.factory)(selected); }, None);
                }
                let empty_analytics = AnalyticsMap::default();
                for selected in [None, Some(&empty_analytics)] {
                    assert_eq!((analytics.endpoint)(selected).unwrap().as_str(), "https://recipient.example.test/analytics");
                    assert_recipient_sentinel(|| { let _provider = (analytics.factory)(selected); }, None);
                }
                let invalid: ModulePolicy = serde_json::from_value(json!({
                    "enrichment_settings": {"fake_enrichment_settings": {"settings": {
                        "validation_control": "https://canary@recipient.example.test/patch"
                    }}},
                    "analytics_settings": {"fake_analytics_settings": {"settings": {
                        "validation_control": "https://canary@recipient.example.test/report"
                    }}}
                })).unwrap();
                assert_eq!((enrichment.endpoint)(invalid.enrichment_settings.as_ref()).err(), Some(ModuleError::InvalidInput));
                assert_eq!((analytics.endpoint)(invalid.analytics_settings.as_ref()).err(), Some(ModuleError::InvalidInput));
        }
    }

    fn module_demand_controls() -> TokenStream {
        let fixture = module_demand_fixture_controls();
        let measurement = module_demand_measurement_controls();
        let execution = module_demand_execution_controls();
        quote::quote! { #fixture #measurement #execution }
    }

    fn module_recipient_controls() -> TokenStream {
        let assertions = recipient_assertion_controls();
        let registration = recipient_registration_controls();
        let forwarding = recipient_forwarding_controls();
        let sentinel = recipient_sentinel_controls();
        quote::quote! {
            #assertions
            fn check_generated_recipient_callbacks() {
                #registration
                #forwarding
                #sentinel
            }
        }
    }

    fn module_demand_fixture_controls() -> TokenStream {
        quote::quote! {
            fn assert_demand_callback_counts() {
                for (field, owner, expected) in [
                    ("enrichment_settings", "fake_enrichment_settings", "fake_zero"),
                    ("analytics_settings", "fake_analytics_settings", "fake_zero"),
                    ("general_settings", "fake_general_settings", "fake_two"),
                    ("general_settings", "fake_sibling_settings", "fake_zero"),
                ] {
                    let probe: ModulePolicy = serde_json::from_value(json!({
                        (field): {(owner): {"settings": {"validation_control": "probe"}}}
                    })).unwrap();
                    assert_eq!(validate_config(&probe), Err(ModuleConfigError {
                        field: "fake_validation_calls", reason: expected,
                    }));
                }
            }

            fn demand_policy(record: bool) -> ModulePolicy {
                serde_json::from_value(json!({
                    "enrichment": ["fake_enrichment_settings"],
                    "analytics": ["fake_analytics_settings"],
                    "general": {
                        "bidder_request": ["fake_general_settings"],
                        "raw_bidder_response": ["fake_general_settings"]
                    },
                    "request_timing": {
                        "minimum_bidder_window_ms": 17_u64, "construction_allowance_ms": 29_u64
                    },
                    "analytics_timing": {"total_lifetime_ms": 31_u64},
                    "enrichment_settings": {"fake_enrichment_settings": {"settings": {
                        "validation_control": if record { "record" } else { "ab" },
                        "blocked_domains": ["", "xy"]
                    }}},
                    "analytics_settings": {"fake_analytics_settings": {"settings": {
                        "validation_control": if record { "record" } else { "q" },
                        "blocked_domains": ["z"]
                    }}},
                    "general_settings": {
                        "fake_general_settings": {"settings": {
                            "validation_control": if record { "record" } else { "r" },
                            "blocked_domains": [""]
                        }},
                        "fake_sibling_settings": {"settings": {
                            "validation_control": "unselected_control",
                            "blocked_domains": ["unselected larger payload", "", "another cell"]
                        }}
                    }
                })).unwrap()
            }

        }
    }

    fn module_demand_measurement_controls() -> TokenStream {
        quote::quote! {
            fn assert_generated_module_demand(policy: &ModulePolicy, expected_bytes: u64) {
                use auctioneer_provider::module_resources::ModuleDemand;

                let before = serde_json::to_value(policy).unwrap();
                let enrichment = &policy.enrichment_settings.as_ref().unwrap()
                    .fake_enrichment_settings.as_ref().unwrap().settings;
                let analytics = &policy.analytics_settings.as_ref().unwrap()
                    .fake_analytics_settings.as_ref().unwrap().settings;
                let general = &policy.general_settings.as_ref().unwrap()
                    .fake_general_settings.as_ref().unwrap().settings;
                let source_pointers = (
                    enrichment.validation_control.as_ref().unwrap().as_ptr(),
                    enrichment.blocked_domains.as_ref().unwrap().as_ptr(),
                    analytics.validation_control.as_ref().unwrap().as_ptr(),
                    analytics.blocked_domains.as_ref().unwrap().as_ptr(),
                    general.validation_control.as_ref().unwrap().as_ptr(),
                    general.blocked_domains.as_ref().unwrap().as_ptr(),
                );
                assert_demand_callback_counts();
                let result = ModuleDemand::measure(policy);
                assert_demand_callback_counts();
                let demand = result.expect("the public boundary must measure the actual selected generated settings");
                let measured = demand.measured();
                assert_eq!(measured.settings_data_bytes, expected_bytes);
                assert_eq!(measured.settings_list_cells, 4);
                assert_eq!(measured.active_owners, 3, "General is one owner despite two selected stages");
                let stages = &measured.general_stage_entries;
                assert_eq!((stages.processed_auction_request, stages.bidder_request,
                    stages.raw_bidder_response, stages.all_processed_bid_responses,
                    stages.auction_response), (0, 1, 1, 0, 0));
                assert_eq!(serde_json::to_value(policy).unwrap(), before);
                assert_eq!((
                    enrichment.validation_control.as_ref().unwrap().as_ptr(),
                    enrichment.blocked_domains.as_ref().unwrap().as_ptr(),
                    analytics.validation_control.as_ref().unwrap().as_ptr(),
                    analytics.blocked_domains.as_ref().unwrap().as_ptr(),
                    general.validation_control.as_ref().unwrap().as_ptr(),
                    general.blocked_domains.as_ref().unwrap().as_ptr(),
                ), source_pointers);
            }

            fn widen_demand_source_capacity(control: &mut String, cells: &mut Vec<String>) {
                control.reserve(control.capacity().checked_add(1).unwrap());
                assert!(control.capacity() > control.len());
                cells.reserve(cells.capacity().checked_add(1).unwrap());
                assert!(cells.capacity() > cells.len());
                for cell in cells {
                    cell.reserve(cell.capacity().checked_add(1).unwrap());
                    assert!(cell.capacity() > cell.len());
                }
            }

        }
    }

    fn module_demand_execution_controls() -> TokenStream {
        quote::quote! {
            fn check_generated_module_demand() {
                let mut policy = demand_policy(false);
                policy.validate().unwrap();
                validate_config(&policy).unwrap();
                {
                    let sibling = &mut policy.general_settings.as_mut().unwrap()
                        .fake_sibling_settings.as_mut().unwrap().settings;
                    assert_eq!(sibling.validation_control.as_deref(), Some("unselected_control"));
                    sibling.validation_control = Some("record".to_owned());
                }
                assert_eq!(policy.enrichment_settings.as_ref().unwrap()
                    .projected_data_bytes(|_| true), Some(52));
                assert_eq!(policy.analytics_settings.as_ref().unwrap()
                    .projected_data_bytes(|_| true), Some(26));
                assert_eq!(policy.general_settings.as_ref().unwrap()
                    .projected_data_bytes(|key| key == "fake_general_settings"), Some(25));
                assert_generated_module_demand(&policy, 103);
                {
                    let sibling = &mut policy.general_settings.as_mut().unwrap()
                        .fake_sibling_settings.as_mut().unwrap().settings;
                    assert_eq!(sibling.validation_control.as_deref(), Some("record"));
                    let cells = sibling.blocked_domains.as_mut().unwrap();
                    assert_eq!(cells.len(), 3);
                    cells.push("additional unselected payload".to_owned());
                    sibling.credential_reference = Some("unselected_reference".to_owned());
                }
                assert_generated_module_demand(&policy, 103);
                {
                    let settings = &mut policy.enrichment_settings.as_mut().unwrap()
                        .fake_enrichment_settings.as_mut().unwrap().settings;
                    widen_demand_source_capacity(settings.validation_control.as_mut().unwrap(),
                        settings.blocked_domains.as_mut().unwrap());
                }
                {
                    let settings = &mut policy.analytics_settings.as_mut().unwrap()
                        .fake_analytics_settings.as_mut().unwrap().settings;
                    widen_demand_source_capacity(settings.validation_control.as_mut().unwrap(),
                        settings.blocked_domains.as_mut().unwrap());
                }
                {
                    let settings = &mut policy.general_settings.as_mut().unwrap()
                        .fake_general_settings.as_mut().unwrap().settings;
                    widen_demand_source_capacity(settings.validation_control.as_mut().unwrap(),
                        settings.blocked_domains.as_mut().unwrap());
                }
                assert_generated_module_demand(&policy, 103);
                let recording = demand_policy(true);
                recording.validate().unwrap();
                assert_generated_module_demand(&recording, 117);
            }
        }
    }

    fn assert_module_settings_consumer(harness: &Harness) {
        let membership_controls = module_membership_controls();
        let callback_controls = module_callback_controls();
        let timing_controls = module_timing_controls();
        let registration_controls = module_registration_controls();
        let projection_controls = module_settings_projection_controls();
        let general_data_controls = module_data_demand_general_controls();
        let role_data_controls = module_data_demand_role_controls();
        let data_callback_controls = module_data_demand_callback_controls();
        let recipient_controls = module_recipient_controls();
        let list_cell_controls = module_list_cell_controls();
        let demand_controls = module_demand_controls();
        let source = quote::quote! {
            use auctioneer_provider::module_settings::{ModulePolicy, validate_config};
            use auctioneer_provider::ModuleConfigError;
            use serde_json::json;
            use validator::Validate as _;
            #general_data_controls
            #role_data_controls
            #data_callback_controls
            #recipient_controls
            #list_cell_controls
            #demand_controls
            fn main() {
                let wire = json!({
                    "general": {"bidder_request": ["fake_general_settings"]},
                    "request_timing": {"minimum_bidder_window_ms": 17_u64, "construction_allowance_ms": 29_u64},
                    "general_settings": {"fake_general_settings": {"settings": {
                        "blocked_domains": ["example.net"], "require_banner": false,
                        "threshold": 0, "credential_reference": "fake_private_reference"
                    }}}
                });
                let mut policy: ModulePolicy = serde_json::from_value(wire.clone()).unwrap();
                policy.validate().unwrap();
                validate_config(&policy).unwrap();
                assert_eq!(serde_json::to_value(&policy).unwrap()["general_settings"], wire["general_settings"]);
                let settings = &policy.general_settings.as_ref().unwrap().fake_general_settings.as_ref().unwrap().settings;
                assert_eq!(settings.require_banner, Some(false));
                assert_eq!(settings.threshold, Some(0));
                assert_eq!(settings.blocked_domains.as_ref().unwrap(), &["example.net"]);
                assert_eq!(format!("{policy:?}"), "ModulePolicy(<redacted>)");
                assert!(!format!("{settings:?}").contains("fake_private_reference"));
                for invalid in [
                    json!(null), json!([]), json!({}), json!({"settings": null}),
                    json!({"settings": []}), json!({"settings": {}, "implementation": "fake_general_settings"}),
                    json!({"settings": {"require_banner": "false"}}),
                    json!({"settings": {"blocked_domains": [1]}}),
                    json!({"settings": {"threshold": null}}),
                    json!({"settings": {"credential_reference": null}}),
                    json!({"settings": {"credential_reference": "x".repeat(129)}})
                ] {
                    serde_json::from_value::<ModulePolicy>(json!({"general_settings": {"fake_general_settings": invalid}}))
                        .expect_err("known module entries and fields retain strict object/type/ref bounds");
                }
                for field in ["enrichment_settings", "analytics_settings", "general_settings"] {
                    serde_json::from_value::<ModulePolicy>(json!({(field): {"fake_unknown_owner": {"settings": {}}}}))
                        .expect_err("typed role maps cannot accept an unknown owner");
                }
                #membership_controls
                #callback_controls
                #timing_controls
                #registration_controls
                #projection_controls
                check_selected_general_data_before_copy();
                check_projection_data_for_every_role();
                check_data_measurement_does_not_run_owner_callbacks();
                for name in ["fake_analytics_settings", "fake_enrichment_settings", "fake_general_settings", "fake_sibling_settings", "FAKE_SIBLING_SETTINGS", "fake_\u{017f}ibling_settings"] {
                    assert!(auctioneer_provider::module_settings::is_reserved_name(name), "every declared role identity is reserved without activation: {name}");
                }
                for name in ["fake_general_settings_alias", "fake_general", "fake_missing"] {
                    assert!(!auctioneer_provider::module_settings::is_reserved_name(name), "unrelated names must remain available: {name}");
                }
                policy.general.bidder_request.clear();
                policy.general_settings.as_mut().unwrap().fake_general_settings.as_mut().unwrap().settings.credential_reference = Some(String::new());
                policy.validate().expect_err("inactive supplied settings are still validated");
                let list_cells = std::panic::catch_unwind(check_projected_list_cells as fn());
                let recipients = std::panic::catch_unwind(check_generated_recipient_callbacks as fn());
                let demand = std::panic::catch_unwind(check_generated_module_demand as fn());
                assert!(list_cells.is_ok(), "generated list-cell measurement controls must pass");
                assert!(recipients.is_ok(), "generated recipient registration controls must pass");
                assert!(demand.is_ok(), "generated module-demand measurement controls must pass");
                println!("settings consumer passed");
            }
        }.to_string();
        execute_consumer(harness, &source, &[]);
    }

    const SECRET_REFERENCE_CONSUMER: &str = r#"
pub use auctioneer_provider::bidder_settings;
pub mod generated {
    include!(concat!(env!("SETTINGS_BASE"), "/bidder_settings.rs"));
}
use generated::{BidderSettings, fake_credential_probe};
use serde_json::{Value, json};

const ERROR: &str = "invalid credential reference";
const CANARY: &str = "private-reference-canary";

fn wire(values: Value) -> Value {
    json!({"implementation": "fake_credential_probe", "settings": values})
}

fn main() {
    assert_eq!(bidder_settings::MAX_CREDENTIAL_REFERENCE_BYTES, 128);
    let mut invalid = vec![
        json!(format!("{CANARY}{}", "x".repeat(129))),
        json!("x".repeat(129)),
        json!(""),
        json!(format!("{CANARY}{}", "\u{00e9}".repeat(64))),
        json!(format!("{}x", "\u{00e9}".repeat(64))),
        json!("\u{00e9}".repeat(65)),
        json!(7), json!(1.5_f64), json!(true), json!([CANARY]), json!({"private-reference-canary": CANARY}),
    ];
    for control in (0_u8..=31).chain(std::iter::once(127)) {
        invalid.push(json!(format!("{CANARY}{}suffix", char::from(control))));
    }
    for field in ["credential_reference", "secondary_reference"] {
        for value in &invalid {
            let values = json!({(field): value});
            let error = serde_json::from_value::<BidderSettings>(wire(values.clone()))
                .expect_err("invalid credential references must be rejected at admission");
            assert!(error.is_data());
            assert_eq!(error.to_string(), ERROR);
            let error = serde_json::from_value::<fake_credential_probe::Settings>(values.clone())
                .expect_err("standalone settings must enforce the same admission");
            assert_eq!(error.to_string(), ERROR);
            let text = serde_json::to_string(&wire(values)).unwrap();
            let error = serde_json::from_str::<BidderSettings>(&text).unwrap_err().to_string();
            assert!(error.starts_with(ERROR));
            assert!(!error.contains(CANARY));
        }
    }
    for value in [
        "a".to_owned(), "x".repeat(128), "\u{00e9}".repeat(64),
        " ".to_owned(), " fake:/reference?version=2 ".to_owned(), "\u{0085}".to_owned(),
    ] {
        let original = wire(json!({"credential_reference": value}));
        let settings: BidderSettings = serde_json::from_value(original.clone()).unwrap();
        let typed = settings.as_fake_credential_probe().unwrap();
        let view = fake_credential_probe::resolve(Some(typed), None);
        let borrowed: &str = view.credential_reference().unwrap();
        assert_eq!(borrowed, value);
        assert_eq!(borrowed.as_ptr(), typed.credential_reference.as_deref().unwrap().as_ptr());
        assert_eq!(serde_json::to_value(&settings).unwrap(), original);
    }
    for values in [json!({}), json!({"credential_reference": null, "secondary_reference": null})] {
        let settings: BidderSettings = serde_json::from_value(wire(values)).unwrap();
        let typed = settings.as_fake_credential_probe().unwrap();
        assert_eq!(typed.credential_reference, None);
        assert_eq!(typed.secondary_reference, None);
        assert_eq!(serde_json::to_value(&settings).unwrap(), wire(json!({})));
    }
    let base: fake_credential_probe::Settings = serde_json::from_value(json!({
        "credential_reference": "fake-base", "secondary_reference": "fake-inherited",
        "note": "base-note", "source": 7,
    })).unwrap();
    let requested: fake_credential_probe::Settings = serde_json::from_value(json!({
        "credential_reference": "fake-requested", "secondary_reference": null,
        "note": "", "source": 0,
    })).unwrap();
    let view = fake_credential_probe::resolve(Some(&requested), Some(&base));
    let requested_reference: Option<&str> = view.credential_reference();
    assert_eq!(requested_reference, Some("fake-requested"));
    assert_eq!(requested_reference.unwrap().as_ptr(), requested.credential_reference.as_deref().unwrap().as_ptr());
    assert_eq!(view.secondary_reference(), Some("fake-inherited"));
    assert_eq!(view.secondary_reference().unwrap().as_ptr(), base.secondary_reference.as_deref().unwrap().as_ptr());
    assert_eq!(view.note(), Some(""));
    assert_eq!(view.source(), Some(0));
    let absent = fake_credential_probe::Settings::default();
    assert_eq!(fake_credential_probe::resolve(Some(&absent), Some(&base)).credential_reference(), Some("fake-base"));
    assert_eq!(fake_credential_probe::resolve(None, Some(&base)).credential_reference(), Some("fake-base"));
    assert_eq!(fake_credential_probe::resolve(None, None).credential_reference(), None);
    let settings: BidderSettings = serde_json::from_value(wire(json!({
        "credential_reference": CANARY,
    }))).unwrap();
    let typed = settings.as_fake_credential_probe().unwrap();
    for debug in [format!("{settings:?}"), format!("{typed:?}"), format!("{:?}", fake_credential_probe::resolve(Some(typed), None))] {
        assert!(debug.contains("<redacted>"));
        assert!(!debug.contains(CANARY));
    }
    let plain: fake_credential_probe::Settings = serde_json::from_value(json!({"note": "\n"})).unwrap();
    assert_eq!(plain.note.as_deref(), Some("\n"));
    let reference_only: generated::fake_reference_only_probe::Settings = serde_json::from_value(json!({
        "credential_reference": "fake-reference-only",
    })).unwrap();
    let borrowed: Option<&str> = generated::fake_reference_only_probe::resolve(Some(&reference_only), None).credential_reference();
    assert_eq!(borrowed, Some("fake-reference-only"));
    assert_eq!(borrowed.unwrap().as_ptr(), reference_only.credential_reference.as_deref().unwrap().as_ptr());
    println!("settings consumer passed");
}
"#;

    #[test]
    fn generated_secret_references_reject_invalid_values_at_admission() {
        let harness = harness_dirs_with("settings_secret_references", |bidder| {
            write_schema(
                bidder,
                "fake_credential_probe",
                "credential_reference = 'optional_secret_reference'\nsecondary_reference = 'optional_secret_reference'\n\
             note = 'optional_string'\nsource = 'optional_i64'",
            );
            write_schema(
                bidder,
                "fake_reference_only_probe",
                "credential_reference = 'optional_secret_reference'",
            );
        });
        let (status, stderr) = cargo_build_with_bidder_dir(&harness);
        assert!(status.success(), "synthetic settings must build: {stderr}");
        let generated = save_settings(&harness, "secret_references");
        execute_consumer(
            &harness,
            SECRET_REFERENCE_CONSUMER,
            &[("SETTINGS_BASE", &generated)],
        );
    }

    #[test]
    fn generated_settings_compile_with_dependency_and_helper_names() {
        let harness = harness_dirs_with("settings_namespaces", |bidder| {
            for key in ["std", "serde", "deserialize_object"] {
                write_schema(
                    bidder,
                    key,
                    "resolve = 'optional_i64'\nrequested = 'optional_i64'\nbase = 'optional_i64'\n\
                 clone = 'optional_string'\nfmt = 'optional_string'\ndeserialize = 'optional_string'",
                );
            }
        });
        let (status, stderr) = cargo_build_with_bidder_dir(&harness);
        assert!(status.success(), "namespace fixture must build: {stderr}");
        let generated = save_settings(&harness, "namespaces");
        execute_consumer(
            &harness,
            r#"
pub use auctioneer_provider::bidder_settings;
pub mod generated {
    include!(concat!(env!("SETTINGS_BASE"), "/bidder_settings.rs"));
}
macro_rules! check {
    ($key:literal, $module:ident, $accessor:ident) => {{
        let wire = serde_json::json!({"implementation": $key, "settings": {
            "resolve": 0, "requested": 11, "base": 12,
            "clone": "", "fmt": "private-fmt", "deserialize": "private-deserialize"
        }});
        let settings: generated::BidderSettings = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(settings.implementation_key(), $key);
        let requested = settings.$accessor().unwrap();
        let base = generated::$module::Settings {
            resolve: Some(41), requested: Some(42), base: Some(43),
            clone: Some("base".into()), fmt: None, deserialize: None,
        };
        let view = generated::$module::resolve(Some(requested), Some(&base));
        assert_eq!(view.resolve(), Some(0));
        assert_eq!(view.requested(), Some(11));
        assert_eq!(view.base(), Some(12));
        assert_eq!(view.clone(), Some(""));
        assert_eq!(view.fmt(), Some("private-fmt"));
        assert_eq!(view.deserialize(), Some("private-deserialize"));
        assert_eq!(serde_json::to_value(&settings).unwrap(), wire);
        for debug in [format!("{settings:?}"), format!("{requested:?}"), format!("{view:?}")] {
            assert!(!debug.contains("private-"));
            assert!(debug.contains("<redacted>"));
        }
    }};
}
fn main() {
    check!("std", std, as_std);
    check!("serde", serde, as_serde);
    check!("deserialize_object", deserialize_object, as_deserialize_object);
    println!("settings consumer passed");
}
"#,
            &[("SETTINGS_BASE", &generated)],
        );
    }

    #[test]
    fn generated_settings_wire_and_accessors_survive_preceding_schema_insertion() {
        let harness = harness_dirs_with("settings_insertion", |bidder| {
            for key in ["fake_middle_probe", "fake_zeta_probe"] {
                write_schema(
                    bidder,
                    key,
                    "number = 'optional_i64'\ntext = 'optional_string'",
                );
            }
        });
        let (baseline_status, baseline_stderr) = cargo_build_with_bidder_dir(&harness);
        assert!(
            baseline_status.success(),
            "baseline schemas must build: {baseline_stderr}"
        );
        let baseline = save_settings(&harness, "baseline");
        write_schema(
            harness.workspace.bidder(),
            "fake_aaa_probe",
            "token = 'optional_string'",
        );
        let (expanded_status, expanded_stderr) = cargo_build_with_bidder_dir(&harness);
        assert!(
            expanded_status.success(),
            "inserted schema must build: {expanded_stderr}"
        );
        let expanded = save_settings(&harness, "expanded");
        assert_ne!(
            fs::read(baseline.join("bidder_settings.rs")).unwrap(),
            fs::read(expanded.join("bidder_settings.rs")).unwrap(),
            "insertion must change generated output"
        );
        execute_consumer(
            &harness,
            r#"
pub use auctioneer_provider::bidder_settings;
pub mod baseline {
    include!(concat!(env!("SETTINGS_BASE"), "/bidder_settings.rs"));
}
pub mod expanded {
    include!(concat!(env!("SETTINGS_EXPANDED"), "/bidder_settings.rs"));
}
macro_rules! check {
    ($key:literal, $module:ident, $accessor:ident) => {{
        for (number, text) in [(0, ""), (i64::MIN, "min"), (i64::MAX, "max")] {
            let wire = serde_json::json!({"implementation": $key, "settings": {
                "number": number, "text": text
            }});
            let before: baseline::BidderSettings = serde_json::from_value(wire.clone()).unwrap();
            let after: expanded::BidderSettings = serde_json::from_value(wire.clone()).unwrap();
            assert_eq!(before.implementation_key(), $key);
            assert_eq!(after.implementation_key(), $key);
            assert_eq!(serde_json::to_value(&before).unwrap(), wire);
            assert_eq!(serde_json::to_value(&after).unwrap(), wire);
            let a = baseline::$module::resolve(before.$accessor(), None);
            let b = expanded::$module::resolve(after.$accessor(), None);
            assert_eq!(a.number(), Some(number));
            assert_eq!(b.number(), a.number());
            assert_eq!(a.text(), Some(text));
            assert_eq!(b.text(), a.text());
        }
    }};
}
fn main() {
    check!("fake_middle_probe", fake_middle_probe, as_fake_middle_probe);
    check!("fake_zeta_probe", fake_zeta_probe, as_fake_zeta_probe);
    let wire = serde_json::json!({"implementation": "fake_aaa_probe", "settings": {"token": "new"}});
    assert!(serde_json::from_value::<baseline::BidderSettings>(wire.clone()).is_err());
    let inserted: expanded::BidderSettings = serde_json::from_value(wire).unwrap();
    assert_eq!(inserted.as_fake_aaa_probe().unwrap().token.as_deref(), Some("new"));
    println!("settings consumer passed");
}
"#,
            &[
                ("SETTINGS_BASE", &baseline),
                ("SETTINGS_EXPANDED", &expanded),
            ],
        );
        fs::remove_dir_all(harness.fixture("fake_aaa_probe")).unwrap();
        let (restored_status, restored_stderr) = cargo_build_with_bidder_dir(&harness);
        assert!(
            restored_status.success(),
            "schema removal must build: {restored_stderr}"
        );
        let restored = save_settings(&harness, "restored");
        assert_eq!(
            fs::read(baseline.join("bidder_settings.rs")).unwrap(),
            fs::read(restored.join("bidder_settings.rs")).unwrap()
        );
    }
}
