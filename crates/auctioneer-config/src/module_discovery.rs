//! Fixed-root non-bidder discovery. Declarations are not qualified runtime plans.

use crate::activity::{MAX_COMPONENT_NAME_BYTES, simple_fold_eq};
use crate::build_catalog;
use crate::endpoint_contract;
use crate::module_manifest::{Adapter, Manifest};
use crate::modules::{GeneralFact, GeneralStage, GeneralStageInputs, Role};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::str::from_utf8;

#[derive(Deserialize)]
struct CargoManifest {
    #[serde(default)]
    features: BTreeMap<String, Vec<String>>,
}

#[derive(Debug)]
pub struct Discovery {
    manifests: BTreeMap<String, Manifest>,
    inputs: BTreeSet<PathBuf>,
}

/// Discover only committed production role roots, never `test_support`.
/// Missing roots, links, malformed declarations or ambiguous identities refuse.
///
/// # Errors
/// Returns a build diagnostic without constructing any provider.
pub fn scan(crate_dir: &Path) -> Result<Discovery, String> {
    build_catalog::require_directory(crate_dir).map_err(|error| error.to_string())?;
    let cargo_path = crate_dir.join("Cargo.toml");
    let cargo_bytes = build_catalog::read_file(&cargo_path).map_err(|error| error.to_string())?;
    let cargo_text =
        from_utf8(&cargo_bytes).map_err(|_error| "non UTF-8 provider Cargo manifest".to_owned())?;
    let cargo: CargoManifest = toml::from_str(cargo_text)
        .map_err(|_error| "invalid provider Cargo manifest".to_owned())?;
    let mut inputs = BTreeSet::from([cargo_path]);
    let mut manifests = BTreeMap::<String, Manifest>::new();
    for role in [Role::Enrichment, Role::Analytics, Role::General] {
        let root = crate_dir.join("src").join(role.name());
        build_catalog::require_directory(&root).map_err(|error| error.to_string())?;
        inputs.insert(root.clone());
        for directory in build_catalog::children(&root).map_err(|error| error.to_string())? {
            let metadata =
                build_catalog::input_metadata(&directory).map_err(|error| error.to_string())?;
            inputs.insert(directory.clone());
            if !metadata.is_dir() {
                continue;
            }
            build_catalog::track_tree(&directory, &mut inputs)
                .map_err(|error| error.to_string())?;
            let file = directory.join(format!("{}.toml", role.name()));
            let bytes = build_catalog::read_file(&file).map_err(|error| error.to_string())?;
            let text = from_utf8(&bytes).map_err(|error| {
                format!(
                    "non UTF-8 module manifest\nmanifest: {}\n{error}",
                    file.display()
                )
            })?;
            let manifest: Manifest = toml::from_str(text).map_err(|error| {
                format!(
                    "invalid module manifest\nmanifest: {}\n{error}",
                    file.display()
                )
            })?;
            validate(&directory, role, &manifest, &cargo.features).map_err(|error| {
                format!(
                    "{error}\nmanifest: {}\nmodule: {}",
                    file.display(),
                    manifest.key
                )
            })?;
            if manifests
                .keys()
                .any(|key| simple_fold_eq(key, &manifest.key))
            {
                return Err(format!(
                    "ambiguous module identity\nmanifest: {}\nmodule: {}",
                    file.display(),
                    manifest.key
                ));
            }
            let key = manifest.key.clone();
            build_catalog::validate_provenance_data(
                &directory,
                &key,
                &format!("{}.toml", role.name()),
                &manifest.provenance,
            )
            .map_err(|error| error.to_string())?;
            manifests.insert(key, manifest);
        }
    }
    Ok(Discovery { manifests, inputs })
}

impl Discovery {
    #[must_use]
    pub fn manifests(&self) -> &BTreeMap<String, Manifest> {
        &self.manifests
    }

    #[must_use]
    pub fn input_paths(&self) -> &BTreeSet<PathBuf> {
        &self.inputs
    }

    /// Check public bidder identities against every discovered module owner.
    /// Factory, adapter and feature eligibility cannot release a reserved name.
    ///
    /// # Errors
    /// Returns a fixed diagnostic for a bidder/module identity collision.
    pub fn validate_bidder_identities<'name, I>(&self, bidders: I) -> Result<(), String>
    where
        I: IntoIterator<Item = &'name str>,
    {
        for bidder in bidders {
            if self
                .manifests
                .keys()
                .any(|module| simple_fold_eq(module, bidder))
            {
                return Err("module identity collides with public bidder identity".into());
            }
        }
        Ok(())
    }

    /// Borrow eligible executable declarations without constructing providers.
    #[must_use]
    pub fn linked(
        &self,
        role: Role,
        adapter: Adapter,
        features: &BTreeSet<String>,
    ) -> Vec<&Manifest> {
        self.manifests
            .values()
            .filter(|row| {
                row.role == role
                    && row.factory
                    && row.adapters.contains(&adapter)
                    && row
                        .required_feature
                        .as_ref()
                        .is_none_or(|feature| features.contains(feature))
            })
            .collect()
    }
}

/// Map the artifact's existing target to the public adapter vocabulary.
///
/// # Errors
/// Refuses unknown guest targets instead of treating them as native.
pub fn build_adapter(target: &str) -> Result<Adapter, &'static str> {
    match target {
        "wasm32-unknown-unknown" => Ok(Adapter::Cloudflare),
        "wasm32-wasip1" => Ok(Adapter::Fastly),
        "wasm32-wasip2" => Ok(Adapter::Spin),
        value if value.starts_with("wasm") || value.is_empty() => {
            Err("unsupported module build target")
        }
        _ => Ok(Adapter::Axum),
    }
}

fn distinct<T: Ord>(values: &[T]) -> bool {
    values.iter().collect::<BTreeSet<_>>().len() == values.len()
}

fn valid_stage_inputs(stage: GeneralStage, inputs: &GeneralStageInputs) -> bool {
    let request_stage = matches!(
        stage,
        GeneralStage::ProcessedAuctionRequest | GeneralStage::BidderRequest
    );
    if !request_stage && (!inputs.facts.is_empty() || inputs.may_add_blocking) {
        return false;
    }
    let mut seen = BTreeSet::new();
    inputs.facts.iter().all(|requirement| {
        let geo = matches!(
            requirement.fact,
            GeneralFact::UserCoordinates
                | GeneralFact::DeviceCoordinates
                | GeneralFact::DeviceIpv4
                | GeneralFact::DeviceIpv6
        );
        seen.insert(requirement.fact) && geo == requirement.precision.is_some()
    })
}

fn validate_stages(role: Role, row: &Manifest) -> Result<(), String> {
    if (role == Role::General) == row.stages.is_empty() {
        return Err("module stage declarations invalid".into());
    }
    if role != Role::General {
        return Ok(());
    }
    if row.data_access.is_some() {
        return Err("General class access declarations retired".into());
    }
    if row
        .stages
        .iter()
        .any(|(stage, inputs)| !valid_stage_inputs(*stage, inputs))
    {
        return Err("General stage input declarations invalid".into());
    }
    if row.stages.values().any(|inputs| !inputs.facts.is_empty())
        && row.stages.values().any(|inputs| inputs.may_add_blocking)
    {
        return Err("General protected reader cannot add blocking".into());
    }
    Ok(())
}

/// Match Cargo's Unicode uppercasing and hyphen replacement for build flags.
#[must_use]
pub fn feature_environment_key(feature: &str) -> String {
    let suffix = feature
        .chars()
        .flat_map(char::to_uppercase)
        .map(|character| if character == '-' { '_' } else { character })
        .collect::<String>();
    format!("CARGO_FEATURE_{suffix}")
}

fn validate(
    directory: &Path,
    role: Role,
    row: &Manifest,
    features: &BTreeMap<String, Vec<String>>,
) -> Result<(), String> {
    if row.role != role
        || directory.file_name().and_then(|value| value.to_str()) != Some(row.key.as_str())
        || !build_catalog::valid_key(&row.key)
        || row.key.len() > MAX_COMPONENT_NAME_BYTES
        || matches!(row.key.as_str(), "tests" | "harness")
    {
        return Err("module identity differs from production owner".into());
    }
    if row.adapters.is_empty() || !distinct(&row.adapters) {
        return Err("module adapter declarations invalid".into());
    }
    if ![
        Adapter::Axum,
        Adapter::Cloudflare,
        Adapter::Fastly,
        Adapter::Spin,
    ]
    .iter()
    .all(|adapter| row.adapters.contains(adapter))
    {
        return Err("module authoring currently requires all four adapters".into());
    }
    if row.required_feature.as_ref().is_some_and(|feature| {
        !features.contains_key(feature)
            || matches!(
                feature.as_str(),
                "default" | "test-support" | "test-harness-override"
            )
    }) {
        return Err("module feature is not a serving capability".into());
    }
    if row.required_feature.as_ref().is_some_and(|feature| {
        let normalized = feature_environment_key(feature);
        features
            .keys()
            .filter(|candidate| feature_environment_key(candidate) == normalized)
            .count()
            != 1
    }) {
        return Err("ambiguous module Cargo feature names".into());
    }
    if row.resource_contract.is_empty() || !build_catalog::valid_key(&row.resource_contract) {
        return Err("module resource contract identity invalid".into());
    }
    if row.factory {
        build_catalog::read_file(&directory.join("mod.rs")).map_err(|error| error.to_string())?;
    }
    if !row.factory
        && directory
            .join("mod.rs")
            .try_exists()
            .map_err(|_error| "cannot inspect module source")?
    {
        return Err("reference-only module cannot own executable code".into());
    }
    if row.settings.as_ref().is_some_and(|settings| {
        settings.fields.is_empty()
            || settings
                .fields
                .keys()
                .any(|key| !build_catalog::valid_key(key))
    }) {
        return Err("module settings declaration invalid".into());
    }
    validate_stages(role, row)?;
    if role == Role::General {
        if row.recipient.is_some() || row.endpoint.is_some() {
            return Err("local General cannot declare a recipient or transport".into());
        }
    } else {
        let recipient = row
            .recipient
            .as_ref()
            .ok_or("transmitting module requires a recipient")?;
        if !recipient.requirements().is_valid() {
            return Err("module recipient requirements invalid".into());
        }
    }
    if row.endpoint.as_ref().is_some_and(|endpoint| {
        endpoint.fields.is_empty()
            || endpoint
                .fields
                .keys()
                .any(|key| !build_catalog::valid_key(key))
            || !endpoint_contract::valid_placeholders(endpoint.fields.values().map(String::as_str))
    }) {
        return Err("module endpoint declaration invalid".into());
    }
    Ok(())
}

#[cfg(test)]
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod test_support {
    use super::Role;
    use serde_json::{Value, json};
    use std::fs;
    use std::path::{Path, PathBuf};

    pub(crate) struct Fixture {
        _owner: tempfile::TempDir,
        root: PathBuf,
    }

    impl Fixture {
        pub(crate) fn root(&self) -> &Path {
            &self.root
        }

        pub(crate) fn new() -> Self {
            let owner = tempfile::tempdir().unwrap();
            let root = owner.path().canonicalize().unwrap();
            for role in [Role::Enrichment, Role::Analytics, Role::General] {
                fs::create_dir_all(root.join("src").join(role.name())).unwrap();
            }
            fs::write(
                root.join("Cargo.toml"),
                "[features]\ndefault = []\nfake_feature = []\ntest-support = []\ntest-harness-override = []\n",
            )
            .unwrap();
            Self {
                _owner: owner,
                root,
            }
        }

        pub(crate) fn add(&self, role: Role, key: &str) -> PathBuf {
            let directory = self.root.join("src").join(role.name()).join(key);
            fs::create_dir_all(&directory).unwrap();
            let mut row = json!({
                "key": key, "role": role.name(), "factory": true,
                "adapters": ["axum", "cloudflare", "fastly", "spin"], "resource_contract": "fake_contract",
                "provenance": {"origin": "local"}
            });
            if role == Role::General {
                row["stages"] = json!({
                    "bidder_request": {"facts": [], "may_add_blocking": false},
                    "raw_bidder_response": {"facts": [], "may_add_blocking": false}
                });
            } else {
                row["recipient"] = json!({"vendor_id": 1_u16, "purposes": [1_u8]});
            }
            fs::write(
                directory.join(format!("{}.toml", role.name())),
                toml::to_string(&row).unwrap(),
            )
            .unwrap();
            fs::write(
                directory.join("mod.rs"),
                "// Source data; discovery must not execute this file.\n",
            )
            .unwrap();
            directory
        }

        pub(crate) fn edit(directory: &Path, role: Role, change: impl FnOnce(&mut Value)) {
            let path = directory.join(format!("{}.toml", role.name()));
            let parsed: toml::Value = toml::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
            let mut row = serde_json::to_value(parsed).unwrap();
            change(&mut row);
            fs::write(path, toml::to_string(&row).unwrap()).unwrap();
        }
    }
}

#[cfg(test)]
#[cfg(not(target_arch = "wasm32"))]
mod tests {
    use super::{
        Adapter, Role, build_adapter, feature_environment_key, scan, test_support::Fixture,
    };
    use crate::module_manifest::Manifest;
    use serde_json::json;
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::Path;

    fn stage_inputs(facts: serde_json::Value, may_add_blocking: bool) -> serde_json::Value {
        let mut inputs = json!({"facts": [], "may_add_blocking": may_add_blocking});
        inputs["facts"] = facts;
        inputs
    }

    fn primary_refusal(fixture: &Fixture) -> String {
        let error = scan(fixture.root()).unwrap_err();
        if error.starts_with(&fixture.root().display().to_string()) {
            return error;
        }
        let (reason, context) = error
            .split_once("\nmanifest: ")
            .expect("every manifest refusal identifies its input");
        let path = Path::new(context.lines().next().unwrap());
        assert!(path.starts_with(fixture.root()), "{error}");
        assert!(
            matches!(
                path.file_name().and_then(|name| name.to_str()),
                Some("general.toml" | "enrichment.toml" | "analytics.toml")
            ),
            "{error}"
        );
        assert!(path.is_file(), "{error}");
        if reason != "invalid module manifest" {
            assert!(
                context.lines().any(|line| line.starts_with("module: ")),
                "{error}"
            );
        }
        reason.to_owned()
    }

    fn set_general_stages(directory: &Path, stages: serde_json::Value) {
        Fixture::edit(directory, Role::General, |row| row["stages"] = stages);
    }

    fn set_raw_declaration(directory: &Path, role: Role, field: &str, declaration: &str) {
        Fixture::edit(directory, role, |row| {
            assert!(row.as_object_mut().unwrap().remove(field).is_some());
        });
        let path = directory.join(format!("{}.toml", role.name()));
        let remaining = fs::read_to_string(&path).unwrap();
        fs::write(path, format!("{declaration}\n{remaining}")).unwrap();
    }

    #[test]
    fn bidder_collisions_reserve_every_module_even_when_it_cannot_link() {
        for role in [Role::Enrichment, Role::Analytics, Role::General] {
            for (factory, feature, linked_count) in [
                (true, None, 1),
                (true, Some("fake_feature"), 0),
                (false, None, 0),
            ] {
                let fixture = Fixture::new();
                let owner = fixture.add(role, "fake_reserved");
                Fixture::edit(&owner, role, |row| {
                    row["factory"] = json!(factory);
                    if let Some(required_feature) = feature {
                        row["required_feature"] = json!(required_feature);
                    }
                });
                if !factory {
                    fs::remove_file(owner.join("mod.rs")).unwrap();
                }
                let found = scan(fixture.root()).unwrap();
                assert!(found.manifests().contains_key("fake_reserved"));
                assert_eq!(
                    found.linked(role, Adapter::Axum, &BTreeSet::new()).len(),
                    linked_count
                );
                assert_eq!(found.validate_bidder_identities([]), Ok(()));
                assert_eq!(
                    found.validate_bidder_identities(["fake_before", "fake_after"]),
                    Ok(())
                );
                for public_names in [
                    vec!["fake_reserved"],
                    vec!["fake_before", "fake_reserved", "fake_after"],
                ] {
                    assert_eq!(
                        found.validate_bidder_identities(public_names),
                        Err("module identity collides with public bidder identity".to_owned())
                    );
                }
            }
        }
    }

    #[test]
    fn bidder_module_collisions_use_the_shared_unicode_folding_rule() {
        let fixture = Fixture::new();
        fixture.add(Role::General, "fake_sibling");
        let found = scan(fixture.root()).unwrap();
        assert_eq!(
            found.validate_bidder_identities(["fake_sibling_alias"]),
            Ok(())
        );
        for public_name in ["fake_sibling", "FAKE_SIBLING", "fake_\u{017f}ibling"] {
            assert_eq!(
                found.validate_bidder_identities([public_name]),
                Err("module identity collides with public bidder identity".to_owned())
            );
        }
        let empty = Fixture::new();
        assert_eq!(
            scan(empty.root())
                .unwrap()
                .validate_bidder_identities(["fake_sibling"]),
            Ok(())
        );
    }

    #[test]
    fn general_stage_inputs_reject_positional_toml_sequences() {
        for declaration in [
            "stages = { bidder_request = [[], false] }",
            "stages = { bidder_request = [[], false, \"ignored\"] }",
        ] {
            let fixture = Fixture::new();
            let owner = fixture.add(Role::General, "fake_guard");
            scan(fixture.root()).expect("the adjacent stage table must first pass");
            set_raw_declaration(&owner, Role::General, "stages", declaration);
            assert_eq!(
                primary_refusal(&fixture),
                "invalid module manifest",
                "a positional stage must not become a second wire form: {declaration}"
            );
        }
    }

    #[test]
    fn general_fact_requirements_reject_positional_toml_sequences() {
        for requirement in [
            "[\"device_ipv4\", \"optional\", \"exact\"]",
            "[\"device_ipv4\", \"optional\", \"exact\", \"ignored\"]",
        ] {
            let fixture = Fixture::new();
            let owner = fixture.add(Role::General, "fake_guard");
            set_general_stages(
                &owner,
                json!({"bidder_request": stage_inputs(json!([
                    {"fact": "device_ipv4", "access": "optional", "precision": "exact"}
                ]), false)}),
            );
            scan(fixture.root()).expect("the adjacent requirement table must first pass");
            let declaration = format!(
                "stages = {{ bidder_request = {{ facts = [{requirement}], may_add_blocking = false }} }}"
            );
            set_raw_declaration(&owner, Role::General, "stages", &declaration);
            assert_eq!(
                primary_refusal(&fixture),
                "invalid module manifest",
                "a positional fact must not become a second wire form: {requirement}"
            );
        }
    }

    #[test]
    fn recipient_declarations_reject_positional_toml_sequences() {
        for role in [Role::Enrichment, Role::Analytics] {
            for declaration in [
                "recipient = [1, [1], [], []]",
                "recipient = [1, [1], [], [], \"ignored\"]",
            ] {
                let fixture = Fixture::new();
                let owner = fixture.add(role, "fake_recipient");
                scan(fixture.root()).expect("the adjacent recipient table must first pass");
                set_raw_declaration(&owner, role, "recipient", declaration);
                assert_eq!(primary_refusal(&fixture), "invalid module manifest");
            }
        }
    }

    #[test]
    fn settings_declarations_reject_positional_toml_sequences() {
        for declaration in [
            "settings = [{ probe = \"optional_bool\" }]",
            "settings = [{ probe = \"optional_bool\" }, \"ignored\"]",
        ] {
            let fixture = Fixture::new();
            let owner = fixture.add(Role::General, "fake_guard");
            Fixture::edit(&owner, Role::General, |row| {
                row["settings"] = json!({"fields": {"probe": "optional_bool"}});
            });
            scan(fixture.root()).expect("the adjacent settings table must first pass");
            set_raw_declaration(&owner, Role::General, "settings", declaration);
            assert_eq!(primary_refusal(&fixture), "invalid module manifest");
        }
    }

    #[test]
    fn module_endpoint_declarations_reject_positional_toml_sequences() {
        for role in [Role::Enrichment, Role::Analytics] {
            for declaration in [
                "endpoint = [{ region = \"Region\" }]",
                "endpoint = [{ region = \"Region\" }, \"ignored\"]",
            ] {
                let fixture = Fixture::new();
                let owner = fixture.add(role, "fake_recipient");
                Fixture::edit(&owner, role, |row| {
                    row["endpoint"] = json!({"fields": {"region": "Region"}});
                });
                scan(fixture.root()).expect("the adjacent endpoint table must first pass");
                set_raw_declaration(&owner, role, "endpoint", declaration);
                assert_eq!(primary_refusal(&fixture), "invalid module manifest");
            }
        }
    }

    #[test]
    fn absent_module_endpoints_round_trip_through_manifest_serialization() {
        for role in [Role::Enrichment, Role::Analytics, Role::General] {
            let fixture = Fixture::new();
            fixture.add(role, "fake_owner");
            let found = scan(fixture.root()).unwrap();
            let manifest = found.manifests().get("fake_owner").unwrap();
            assert!(manifest.endpoint.is_none());
            let serialized = serde_json::to_value(manifest).unwrap();
            let restored: Manifest = serde_json::from_value(serialized).unwrap();
            assert!(restored.endpoint.is_none());
        }
    }

    #[test]
    fn module_provenance_rejects_positional_toml_sequences() {
        for role in [Role::Enrichment, Role::Analytics, Role::General] {
            for declaration in [
                "provenance = [\"local\"]",
                "provenance = [\"local\", \"ignored\"]",
            ] {
                let fixture = Fixture::new();
                let owner = fixture.add(role, "fake_owner");
                scan(fixture.root()).expect("the adjacent provenance table must first pass");
                set_raw_declaration(&owner, role, "provenance", declaration);
                assert_eq!(primary_refusal(&fixture), "invalid module manifest");
            }
        }
    }

    #[test]
    fn general_stage_inputs_preserve_exact_request_and_observation_declarations() {
        let fixture = Fixture::new();
        let owner = fixture.add(Role::General, "fake_guard");
        let stages = json!({
            "processed_auction_request": stage_inputs(json!([
                {"fact": "user_id", "access": "required"},
                {"fact": "device_ipv4", "access": "optional", "precision": "exact"}
            ]), false),
            "bidder_request": stage_inputs(json!([
                {"fact": "device_ipv4", "access": "required", "precision": "exact"}
            ]), false),
            "raw_bidder_response": stage_inputs(json!([]), false),
            "all_processed_bid_responses": stage_inputs(json!([]), false),
            "auction_response": stage_inputs(json!([]), false)
        });
        set_general_stages(&owner, stages.clone());
        let found = scan(fixture.root()).expect("the closed per-stage declaration is valid");
        let declared = found.manifests().get("fake_guard").unwrap();
        assert_eq!(serde_json::to_value(&declared.stages).unwrap(), stages);
    }

    #[test]
    fn general_fact_inventory_accepts_each_access_and_geo_precision() {
        for (fact, geo) in [
            ("user_keywords", false),
            ("user_id", false),
            ("buyer_uid", false),
            ("device_advertising_id", false),
            ("user_coordinates", true),
            ("device_coordinates", true),
            ("device_ipv4", true),
            ("device_ipv6", true),
            ("source_tid", false),
            ("impression_tids", false),
        ] {
            for access in ["optional", "required"] {
                for precision in if geo {
                    &["exact", "coarse"][..]
                } else {
                    &[""][..]
                } {
                    let fixture = Fixture::new();
                    let owner = fixture.add(Role::General, "fake_guard");
                    let mut requirement = json!({"fact": fact, "access": access});
                    if geo {
                        requirement["precision"] = json!(precision);
                    }
                    let stages = json!({
                        "processed_auction_request": stage_inputs(json!([requirement]), false)
                    });
                    set_general_stages(&owner, stages.clone());
                    let found = scan(fixture.root()).expect("each declared fact is supported");
                    assert_eq!(
                        serde_json::to_value(&found.manifests().get("fake_guard").unwrap().stages)
                            .unwrap(),
                        stages,
                        "{fact}/{access}/{precision} must retain its exact declaration"
                    );
                }
            }
        }
    }

    #[test]
    fn general_fact_requirements_refuse_each_invalid_dimension() {
        for (facts, expected) in [
            (
                json!([{"fact": "unknown", "access": "optional"}]),
                "invalid module manifest",
            ),
            (json!([{"access": "required"}]), "invalid module manifest"),
            (json!([{"fact": "user_id"}]), "invalid module manifest"),
            (
                json!([{"fact": "user_id", "access": "omit"}]),
                "invalid module manifest",
            ),
            (
                json!([{"fact": "user_id", "access": "optional", "precision": "exact"}]),
                "General stage input declarations invalid",
            ),
            (
                json!([{"fact": "user_keywords", "access": "required", "precision": "coarse"}]),
                "General stage input declarations invalid",
            ),
            (
                json!([{"fact": "source_tid", "access": "optional", "precision": "exact"}]),
                "General stage input declarations invalid",
            ),
            (
                json!([{"fact": "user_coordinates", "access": "optional"}]),
                "General stage input declarations invalid",
            ),
            (
                json!([{"fact": "device_coordinates", "access": "required"}]),
                "General stage input declarations invalid",
            ),
            (
                json!([{"fact": "device_ipv4", "access": "optional"}]),
                "General stage input declarations invalid",
            ),
            (
                json!([{"fact": "device_ipv6", "access": "required"}]),
                "General stage input declarations invalid",
            ),
            (
                json!([{"fact": "device_ipv4", "access": "optional", "precision": "approximate"}]),
                "invalid module manifest",
            ),
            (json!(["user_id"]), "invalid module manifest"),
            (
                json!([
                    {"fact": "user_id", "access": "optional"},
                    {"fact": "user_id", "access": "optional"}
                ]),
                "General stage input declarations invalid",
            ),
            (
                json!([
                    {"fact": "device_ipv4", "access": "optional", "precision": "exact"},
                    {"fact": "device_ipv4", "access": "required", "precision": "coarse"}
                ]),
                "General stage input declarations invalid",
            ),
            (
                json!([{"fact": "user_id", "access": "optional", "precison": "exact"}]),
                "invalid module manifest",
            ),
        ] {
            let fixture = Fixture::new();
            let owner = fixture.add(Role::General, "fake_guard");
            let valid = json!({
                "processed_auction_request": stage_inputs(json!([
                    {"fact": "user_id", "access": "required"}
                ]), false)
            });
            set_general_stages(&owner, valid);
            scan(fixture.root()).expect("the adjacent valid fact must pass first");
            set_general_stages(
                &owner,
                json!({
                    "processed_auction_request": stage_inputs(facts.clone(), false)
                }),
            );
            assert_eq!(
                primary_refusal(&fixture),
                expected,
                "invalid facts were accepted: {facts}"
            );
        }
    }

    #[test]
    fn general_stage_write_capability_is_explicit_and_owner_wide() {
        let fixture = Fixture::new();
        let owner = fixture.add(Role::General, "fake_writer");
        let valid = json!({
            "processed_auction_request": stage_inputs(json!([]), true),
            "bidder_request": stage_inputs(json!([]), false)
        });
        set_general_stages(&owner, valid.clone());
        scan(fixture.root()).expect("a nonreading processed writer is valid");
        set_general_stages(
            &owner,
            json!({
                "bidder_request": stage_inputs(json!([]), true)
            }),
        );
        scan(fixture.root()).expect("a nonreading receiver writer is valid");
        let mut missing = valid;
        missing["processed_auction_request"]
            .as_object_mut()
            .unwrap()
            .remove("may_add_blocking");
        set_general_stages(&owner, missing);
        assert_eq!(
            primary_refusal(&fixture),
            "invalid module manifest",
            "the write flag has no default"
        );
        for (read_stage, write_stage) in [
            ("processed_auction_request", "processed_auction_request"),
            ("processed_auction_request", "bidder_request"),
            ("bidder_request", "processed_auction_request"),
            ("bidder_request", "bidder_request"),
        ] {
            let mut stages = json!({
                "processed_auction_request": stage_inputs(json!([]), false),
                "bidder_request": stage_inputs(json!([]), false)
            });
            stages[read_stage]["facts"] = json!([{"fact": "user_id", "access": "optional"}]);
            set_general_stages(&owner, stages.clone());
            scan(fixture.root()).expect("the nonwriting reader is valid");
            stages[write_stage]["may_add_blocking"] = json!(true);
            set_general_stages(&owner, stages);
            assert_eq!(
                primary_refusal(&fixture),
                "General protected reader cannot add blocking",
                "read/write conflict at {read_stage}/{write_stage}"
            );
        }
    }

    #[test]
    fn general_response_stages_refuse_protected_facts_and_blocking_writes() {
        for stage in [
            "raw_bidder_response",
            "all_processed_bid_responses",
            "auction_response",
        ] {
            let fixture = Fixture::new();
            let owner = fixture.add(Role::General, "fake_observer");
            let valid = json!({(stage): stage_inputs(json!([]), false)});
            set_general_stages(&owner, valid);
            scan(fixture.root()).expect("a response observer is valid");
            set_general_stages(
                &owner,
                json!({(stage): stage_inputs(json!([
                {"fact": "user_id", "access": "optional"}
            ]), false)}),
            );
            assert_eq!(
                primary_refusal(&fixture),
                "General stage input declarations invalid",
                "response read at {stage}"
            );
            set_general_stages(&owner, json!({(stage): stage_inputs(json!([]), true)}));
            assert_eq!(
                primary_refusal(&fixture),
                "General stage input declarations invalid",
                "response write at {stage}"
            );
        }
    }

    #[test]
    fn general_legacy_stage_list_and_class_access_have_no_reader() {
        let fixture = Fixture::new();
        let owner = fixture.add(Role::General, "fake_guard");
        set_general_stages(&owner, json!(["bidder_request"]));
        assert_eq!(
            primary_refusal(&fixture),
            "invalid module manifest",
            "legacy stage lists must be retired"
        );
        let valid = json!({"bidder_request": stage_inputs(json!([]), false)});
        set_general_stages(&owner, valid);
        scan(fixture.root()).expect("the replacement stage map must pass");
        for data_access in [
            json!({}),
            json!({"ufpd": "omit"}),
            json!({"ufpd": "optional"}),
        ] {
            let class_fixture = Fixture::new();
            let class_owner = class_fixture.add(Role::General, "fake_guard");
            set_general_stages(
                &class_owner,
                json!({
                    "bidder_request": stage_inputs(json!([]), false)
                }),
            );
            scan(class_fixture.root()).expect("the class-free replacement must pass");
            Fixture::edit(&class_owner, Role::General, |row| {
                row["data_access"] = data_access.clone();
            });
            assert_eq!(
                scan(class_fixture.root()).unwrap_err(),
                "General class access declarations retired",
                "every explicit legacy class field is forbidden: {data_access}"
            );
        }
    }

    #[test]
    fn general_stage_maps_refuse_empty_unknown_and_incomplete_entries() {
        for (stages, expected) in [
            (json!({}), "module stage declarations invalid"),
            (
                json!({"unknown": {"facts": [], "may_add_blocking": false}}),
                "invalid module manifest",
            ),
            (
                json!({"bidder_request": {"may_add_blocking": false}}),
                "invalid module manifest",
            ),
            (
                json!({"bidder_request": {"facts": [], "may_add_blocking": "false"}}),
                "invalid module manifest",
            ),
            (
                json!({"bidder_request": {"facts": [], "may_add_blocking": false, "extra": true}}),
                "invalid module manifest",
            ),
        ] {
            let fixture = Fixture::new();
            let owner = fixture.add(Role::General, "fake_guard");
            scan(fixture.root()).expect("the replacement map must first be valid");
            set_general_stages(&owner, stages);
            assert_eq!(primary_refusal(&fixture), expected);
        }
    }

    #[test]
    fn recipient_class_requirements_remain_independent_of_general_stage_maps() {
        for role in [Role::Enrichment, Role::Analytics] {
            let fixture = Fixture::new();
            let owner = fixture.add(role, "fake_recipient");
            let initial = scan(fixture.root()).unwrap();
            assert!(initial.manifests()["fake_recipient"].data_access.is_none());
            let access = json!({
                "ufpd": "required", "precise_geo": "optional", "transaction_ids": "omit"
            });
            Fixture::edit(&owner, role, |row| row["data_access"] = access.clone());
            let declared = scan(fixture.root()).expect("recipient classes are not retired");
            assert_eq!(
                serde_json::to_value(&declared.manifests()["fake_recipient"].data_access).unwrap(),
                access
            );
            Fixture::edit(&owner, role, |row| {
                row["stages"] = json!({
                    "bidder_request": {"facts": [], "may_add_blocking": false}
                });
            });
            assert_eq!(
                primary_refusal(&fixture),
                "module stage declarations invalid"
            );
        }
    }

    #[test]
    fn duplicate_general_stage_tables_are_rejected_by_the_toml_reader() {
        let fixture = Fixture::new();
        let owner = fixture.add(Role::General, "fake_guard");
        scan(fixture.root()).expect("the single table must first pass");
        let path = owner.join("general.toml");
        let mut input = fs::read_to_string(&path).unwrap();
        assert!(input.contains("[stages.bidder_request]"));
        input.push_str("\n[stages.bidder_request]\nfacts = []\nmay_add_blocking = false\n");
        fs::write(path, input).unwrap();
        assert_eq!(primary_refusal(&fixture), "invalid module manifest");
    }

    #[test]
    fn role_membership_comes_from_each_fixed_folder_and_tracks_all_inputs() {
        let fixture = Fixture::new();
        let general = fixture.add(Role::General, "fake_local_guard");
        let enrichment = fixture.add(Role::Enrichment, "fake_context");
        let analytics = fixture.add(Role::Analytics, "fake_metrics");
        let outside = fixture.root().join("src/test_support/fake_general");
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("general.toml"), "not a production manifest").unwrap();
        let found = scan(fixture.root()).unwrap();
        assert_eq!(
            found
                .manifests()
                .keys()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["fake_context", "fake_local_guard", "fake_metrics"]
        );
        for (directory, leaf) in [
            (general, "general.toml"),
            (enrichment, "enrichment.toml"),
            (analytics, "analytics.toml"),
        ] {
            assert!(found.input_paths().contains(&directory.join(leaf)));
            assert!(found.input_paths().contains(&directory.join("mod.rs")));
        }
        assert!(
            found
                .input_paths()
                .iter()
                .all(|path| !path.starts_with(&outside))
        );
        assert_eq!(
            found
                .linked(Role::General, Adapter::Axum, &BTreeSet::new())
                .len(),
            1
        );
    }

    #[test]
    fn authoring_requires_every_adapter_without_conflating_feature_gates() {
        for role in [Role::General, Role::Enrichment, Role::Analytics] {
            let fixture = Fixture::new();
            let owner = fixture.add(role, "fake_portable");
            Fixture::edit(&owner, role, |row| {
                row["adapters"] = json!(["axum", "cloudflare", "fastly", "spin"]);
            });
            let complete = scan(fixture.root()).unwrap();
            for adapter in [
                Adapter::Axum,
                Adapter::Cloudflare,
                Adapter::Fastly,
                Adapter::Spin,
            ] {
                assert_eq!(complete.linked(role, adapter, &BTreeSet::new()).len(), 1);
            }
            for missing in 0..4 {
                let mut adapters = vec!["axum", "cloudflare", "fastly", "spin"];
                adapters.remove(missing);
                Fixture::edit(&owner, role, |row| row["adapters"] = json!(adapters));
                let error = primary_refusal(&fixture);
                assert!(
                    error.contains("module authoring currently requires all four adapters"),
                    "{error}"
                );
            }
        }
    }

    #[test]
    fn module_manifest_diagnostics_identify_the_file_owner_and_parser_reason() {
        let fixture = Fixture::new();
        let directory = fixture.add(Role::General, "fake_diagnostic");
        scan(fixture.root()).unwrap();
        Fixture::edit(&directory, Role::General, |row| {
            row["resource_contract"] = json!("");
        });
        let error = scan(fixture.root()).unwrap_err();
        assert!(error.contains("fake_diagnostic"), "{error}");
        assert!(
            error.contains(&directory.join("general.toml").display().to_string()),
            "{error}"
        );
        assert!(
            error.contains("module resource contract identity invalid"),
            "{error}"
        );
        Fixture::edit(&directory, Role::General, |row| {
            row["resource_contract"] = json!("fake_contract");
            row["settings"] = json!({"fields": {"token": "optional_secret_reference"}});
        });
        let parser_error = scan(fixture.root()).unwrap_err();
        assert!(
            parser_error.contains(&directory.join("general.toml").display().to_string()),
            "{parser_error}"
        );
        assert!(parser_error.contains("unknown variant"), "{parser_error}");
        assert!(
            parser_error.contains("optional_secret_reference"),
            "{parser_error}"
        );
    }

    #[test]
    fn feature_and_role_membership_are_independent_on_every_adapter() {
        let fixture = Fixture::new();
        let owner = fixture.add(Role::General, "fake_guard");
        Fixture::edit(&owner, Role::General, |row| {
            row["required_feature"] = json!("fake_feature");
        });
        let found = scan(fixture.root()).unwrap();
        assert_eq!(found.manifests().len(), 1);
        let enabled = BTreeSet::from(["fake_feature".to_owned()]);
        assert_eq!(
            found.linked(Role::General, Adapter::Fastly, &enabled).len(),
            1
        );
        assert!(
            found
                .linked(Role::General, Adapter::Fastly, &BTreeSet::new())
                .is_empty()
        );
        assert_eq!(
            found.linked(Role::General, Adapter::Axum, &enabled).len(),
            1
        );
        assert_eq!(
            found
                .linked(Role::General, Adapter::Cloudflare, &enabled)
                .len(),
            1
        );
        assert_eq!(
            found.linked(Role::General, Adapter::Spin, &enabled).len(),
            1
        );
        assert!(
            found
                .linked(Role::Analytics, Adapter::Fastly, &enabled)
                .is_empty()
        );
    }

    #[test]
    fn reserved_and_undeclared_features_refuse_before_environment_alias_matching() {
        for feature in [
            "default",
            "test-harness-override",
            "fake_undeclared",
            "fake-feature",
        ] {
            let fixture = Fixture::new();
            let owner = fixture.add(Role::General, "fake_guard");
            Fixture::edit(&owner, Role::General, |row| {
                row["required_feature"] = json!("fake_feature");
            });
            scan(fixture.root()).unwrap();
            Fixture::edit(&owner, Role::General, |row| {
                row["required_feature"] = json!(feature);
            });
            assert_eq!(
                primary_refusal(&fixture),
                "module feature is not a serving capability",
                "{feature} must reach the intended refusal"
            );
        }
    }

    #[test]
    fn module_contract_refusals_do_not_depend_on_effective_activation() {
        type Change = fn(&mut serde_json::Value);
        let changes: &[(Change, &str)] = &[
            (
                |row| row["role"] = json!("analytics"),
                "module identity differs from production owner",
            ),
            (|row| row["stages"] = json!([]), "invalid module manifest"),
            (
                |row| row["stages"] = json!(["bidder_request", "bidder_request"]),
                "invalid module manifest",
            ),
            (
                |row| row["adapters"] = json!([]),
                "module adapter declarations invalid",
            ),
            (
                |row| row["adapters"] = json!(["axum", "axum"]),
                "module adapter declarations invalid",
            ),
            (
                |row| row["required_feature"] = json!("test-support"),
                "module feature is not a serving capability",
            ),
            (
                |row| row["resource_contract"] = json!(""),
                "module resource contract identity invalid",
            ),
            (
                |row| row["recipient"] = json!({"vendor_id": 1_u16, "purposes": [1_u8]}),
                "local General cannot declare a recipient or transport",
            ),
            (
                |row| row["endpoint"] = json!({"fields": {"region": "Region"}}),
                "local General cannot declare a recipient or transport",
            ),
            (
                |row| row["settings"] = json!({"fields": {}}),
                "module settings declaration invalid",
            ),
            (
                |row| row["settings"] = json!({"fields": {"bad-key": "optional_bool"}}),
                "module settings declaration invalid",
            ),
            (
                |row| row["unknown"] = json!(true),
                "invalid module manifest",
            ),
        ];
        assert_eq!(changes.len(), 12);
        for (change, expected) in changes {
            let fixture = Fixture::new();
            let owner = fixture.add(Role::General, "fake_guard");
            scan(fixture.root()).unwrap();
            Fixture::edit(&owner, Role::General, change);
            assert_eq!(primary_refusal(&fixture), *expected);
        }
    }

    #[test]
    fn reference_only_owner_cannot_retain_executable_source() {
        let fixture = Fixture::new();
        let owner = fixture.add(Role::General, "fake_reference");
        scan(fixture.root()).unwrap();
        Fixture::edit(&owner, Role::General, |row| row["factory"] = json!(false));
        assert_eq!(
            primary_refusal(&fixture),
            "reference-only module cannot own executable code"
        );
    }

    #[test]
    fn transmitting_owner_requires_its_own_valid_recipient() {
        for role in [Role::Enrichment, Role::Analytics] {
            let fixture = Fixture::new();
            let owner = fixture.add(role, "fake_recipient");
            scan(fixture.root()).unwrap();
            Fixture::edit(&owner, role, |row| {
                row.as_object_mut().unwrap().remove("recipient");
            });
            assert_eq!(
                primary_refusal(&fixture),
                "transmitting module requires a recipient"
            );
        }
    }

    #[test]
    fn recipient_requirements_refuse_each_invalid_dimension_independently() {
        for recipient in [
            json!({"vendor_id": 0_u16, "purposes": [1_u8]}),
            json!({"vendor_id": 1_u16, "purposes": []}),
            json!({"vendor_id": 1_u16, "purposes": [1_u8, 1_u8]}),
            json!({"vendor_id": 1_u16, "purposes": [0_u8]}),
            json!({"vendor_id": 1_u16, "purposes": [11_u8]}),
            json!({"vendor_id": 1_u16, "purposes": [1_u8], "legitimate_interests": [1_u8, 1_u8]}),
            json!({"vendor_id": 1_u16, "purposes": [1_u8], "legitimate_interests": [0_u8]}),
            json!({"vendor_id": 1_u16, "purposes": [1_u8], "special_features": [1_u8, 1_u8]}),
            json!({"vendor_id": 1_u16, "purposes": [1_u8], "special_features": [0_u8]}),
            json!({"vendor_id": 1_u16, "purposes": [1_u8], "special_features": [13_u8]}),
        ] {
            let fixture = Fixture::new();
            let owner = fixture.add(Role::Enrichment, "fake_recipient");
            scan(fixture.root()).unwrap();
            Fixture::edit(&owner, Role::Enrichment, |row| row["recipient"] = recipient);
            assert_eq!(
                primary_refusal(&fixture),
                "module recipient requirements invalid"
            );
        }
    }

    #[test]
    fn transmitting_endpoint_refusal_is_not_shadowed_by_general_transport_rules() {
        for endpoint in [
            json!({"fields": {}}),
            json!({"fields": {"bad-key": "Region"}}),
            json!({"fields": {"region": "Host"}}),
            json!({"fields": {"region": "Region", "other": "Region"}}),
        ] {
            let fixture = Fixture::new();
            let owner = fixture.add(Role::Analytics, "fake_endpoint");
            Fixture::edit(&owner, Role::Analytics, |row| {
                row["endpoint"] = json!({"fields": {"region": "Region"}});
            });
            scan(fixture.root()).unwrap();
            Fixture::edit(&owner, Role::Analytics, |row| row["endpoint"] = endpoint);
            assert_eq!(
                primary_refusal(&fixture),
                "module endpoint declaration invalid"
            );
        }
    }

    #[test]
    fn duplicate_role_names_missing_sources_and_unowned_directories_refuse() {
        let fixture = Fixture::new();
        fixture.add(Role::General, "fake_shared");
        fixture.add(Role::Analytics, "fake_shared");
        assert_eq!(primary_refusal(&fixture), "ambiguous module identity");
        let missing_source = Fixture::new();
        let owner = missing_source.add(Role::General, "fake_guard");
        fs::remove_file(owner.join("mod.rs")).unwrap();
        scan(missing_source.root()).expect_err("an executable declaration requires its source");
        let missing_manifest = Fixture::new();
        fs::create_dir_all(missing_manifest.root().join("src/general/fake_missing")).unwrap();
        scan(missing_manifest.root()).expect_err("a source directory cannot bypass its manifest");
    }

    #[test]
    fn cargo_feature_names_must_have_distinct_build_environment_keys() {
        let fixture = Fixture::new();
        let owner = fixture.add(Role::General, "fake_guard");
        scan(fixture.root()).unwrap();
        fs::write(
            fixture.root().join("Cargo.toml"),
            "[features]\nfake_feature = []\nfake-feature = []\n",
        )
        .unwrap();
        scan(fixture.root())
            .expect("unrelated feature declarations do not change bidder admission");
        Fixture::edit(&owner, Role::General, |row| {
            row["required_feature"] = json!("fake_feature");
        });
        assert_eq!(
            primary_refusal(&fixture),
            "ambiguous module Cargo feature names"
        );
    }

    #[test]
    fn public_adapter_names_bind_only_the_three_known_guest_triples() {
        assert_eq!(
            build_adapter("wasm32-unknown-unknown"),
            Ok(Adapter::Cloudflare)
        );
        assert_eq!(build_adapter("wasm32-wasip1"), Ok(Adapter::Fastly));
        assert_eq!(build_adapter("wasm32-wasip2"), Ok(Adapter::Spin));
        assert_eq!(build_adapter("x86_64-unknown-linux-gnu"), Ok(Adapter::Axum));
        assert_eq!(build_adapter("aarch64-apple-darwin"), Ok(Adapter::Axum));
        build_adapter("wasm32-wasi").expect_err("retired targets are not an adapter alias");
        build_adapter("").expect_err("missing build identity is not native");
    }

    #[test]
    fn cargo_feature_mapping_uses_unicode_uppercase_and_refuses_expanding_collisions() {
        assert_eq!(
            feature_environment_key("fake-\u{00df}"),
            "CARGO_FEATURE_FAKE_SS"
        );
        assert_eq!(feature_environment_key("fake_ss"), "CARGO_FEATURE_FAKE_SS");
        let fixture = Fixture::new();
        let owner = fixture.add(Role::General, "fake_guard");
        fs::write(
            fixture.root().join("Cargo.toml"),
            "[features]\n'fake-\u{00df}' = []\nfake_ss = []\n",
        )
        .unwrap();
        Fixture::edit(&owner, Role::General, |row| {
            row["required_feature"] = json!("fake-\u{00df}");
        });
        assert_eq!(
            primary_refusal(&fixture),
            "ambiguous module Cargo feature names"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_role_owner_symlink_is_never_followed() {
        use std::os::unix::fs::symlink;
        let fixture = Fixture::new();
        let outside = Fixture::new();
        let valid = outside.add(Role::General, "fake_link");
        scan(outside.root()).unwrap();
        let link = fixture.root().join("src/general/fake_link");
        symlink(valid, &link).unwrap();
        assert_eq!(
            primary_refusal(&fixture),
            format!("{}: symlink input", link.display())
        );
    }
}
