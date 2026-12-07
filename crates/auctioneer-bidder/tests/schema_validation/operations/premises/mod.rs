//! Premise DATA and partial registry identity checks, not source authority.
//!
//! The retained registry projection is checked against frozen package identities.
//! Current build observations also join the existing source/descriptor owners;
//! those identity checks do not construct a complete applicable numeric packet.
//! The arithmetic fixture's remaining bindings still compare supplied DATA.
//! Registry identity alone does not prove operation applicability. Approval records
//! belong to documentation, not executable data or validation conditions.
//! Effect arithmetic remains unqualified DATA; covered-by composition and
//! actual-capture attachment are absent.

use crate::schema_build::{
    RegistryProjection, ResolvedRegexDependencies, schema_regex_vendor::VerifiedSource,
};
use crate::schema_residency::descriptor::ValidationView;
use crate::schema_validation::handoff::SourceInputs;
use crate::schema_vendor::VerifiedSource as CompilerSource;
use auctioneer_config::schema_staging_codegen::CANDIDATE_OPTIONS;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

mod effects;
pub(in crate::schema_validation) mod programs;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Qualification {
    Unqualified,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Premise {
    P1,
    P2,
    SeedMultiplicity,
    ProbeFactor,
    G,
    S1,
    S2,
    U1,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct RequiredConstants {
    p1_entry_eoi: Option<u64>,
    p1_lookup: Option<u64>,
    p1_state: Option<u64>,
    p1_byte_edges: Option<u64>,
    p1_branch_edges: Option<u64>,
    p2_construct: Option<u64>,
    p2_drop: Option<u64>,
    seed_entries: Option<u64>,
    probe_factor: Option<u64>,
    g_capacity_increment: Option<u64>,
    g_key_hash: Option<u64>,
    g_key_comparison: Option<u64>,
    g_length_prefix: Option<u64>,
    s1_raw: Option<u64>,
    s1_framing: Option<u64>,
    s1_null_bool: Option<u64>,
    s2_events: Option<u64>,
    s2_integer_buffer: Option<u64>,
    s2_float_buffer: Option<u64>,
    s2_number: Option<u64>,
    u1_length: Option<u64>,
    u1_length_guard: Option<u64>,
    u1_scanned: Option<u64>,
    u1_copied: Option<u64>,
    u1_cached_dispatch: Option<u64>,
    u1_cold_initialization: Option<u64>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Dependency<'a> {
    version: &'a str,
    checksum: &'a str,
    features: BTreeSet<&'a str>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Dependencies<'a> {
    regex: Dependency<'a>,
    serde_json: Dependency<'a>,
    itoa: Dependency<'a>,
    zmij: Dependency<'a>,
    uuid_simd: Dependency<'a>,
    vsimd: Dependency<'a>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Caps {
    bytes: u64,
    nodes: u64,
    depth: u64,
    hostname_bytes: u64,
    nfa_bytes: u64,
    hybrid_bytes: u64,
    pool: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum MatchKind {
    LeftmostFirst,
    All,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SearchApi {
    HalfExistence,
    Iteration,
    Captures,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct SearchProfile {
    match_kind: MatchKind,
    earliest: bool,
    api: SearchApi,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct Binding<'a> {
    premise_digest: &'a str,
    dependencies: Dependencies<'a>,
    regex_patch: &'a str,
    vendor_tree_archive: &'a str,
    compiler: &'a str,
    compiler_patch: &'a str,
    compiler_options: &'a str,
    component_certificate: &'a str,
    std_abi_allocator_service: &'a str,
    scalar_call_profile: &'a str,
    uuid_dispatch_profile: &'a str,
    caps: Caps,
    search: SearchProfile,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct PremiseData<'a> {
    qualification: Qualification,
    binding: Binding<'a>,
    constants: RequiredConstants,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Refusal {
    RegistryCoverage,
    Identity,
    Patch,
    Features,
    Cap,
    SearchMode,
    MissingNumeric(Premise),
    NumericChanged(Premise),
}

// Actual retained-owner observations, not a qualification or target receipt.
// rustc and the patched schema compiler are distinct identities; engine archive
// and tree are distinct too. No approval/comment identifier belongs here.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CurrentBuildData {
    pub engine: VerifiedSource,
    pub engine_features: Vec<String>,
    pub syntax_root: PathBuf,
    pub rustc_executable: PathBuf,
    pub rustc_verbose: String,
    pub schema_compiler_root: PathBuf,
    pub schema_compiler_archive: String,
    pub schema_compiler_patches: BTreeMap<String, String>,
    pub compiler_options: String,
}

impl CurrentBuildData {
    pub(in crate::schema_validation) fn from_current_sources(
        inputs: &SourceInputs<'_>,
        view: ValidationView<'_>,
        dependencies: &ResolvedRegexDependencies,
        manifest: &Value,
    ) -> Result<Self, Refusal> {
        let (rustc_executable, rustc_verbose) = inputs.compiler();
        let compiler = view.compiler();
        let compiler_options = manifest
            .get("options")
            .and_then(Value::as_str)
            .ok_or(Refusal::Identity)?;
        Ok(Self {
            engine: dependencies.engine_source().clone(),
            engine_features: dependencies.engine_features().to_vec(),
            syntax_root: dependencies.syntax_root().to_path_buf(),
            rustc_executable: rustc_executable.to_path_buf(),
            rustc_verbose: rustc_verbose.to_owned(),
            schema_compiler_root: compiler.canonical_root().to_path_buf(),
            schema_compiler_archive: compiler.archive_sha256().to_owned(),
            schema_compiler_patches: compiler.patches().clone(),
            compiler_options: compiler_options.to_owned(),
        })
    }
}

pub(in crate::schema_validation) fn check_current_build(
    actual: &CurrentBuildData,
    manifest: &Value,
    retained: &Value,
    compiler: &CompilerSource,
) -> Result<Qualification, Refusal> {
    validate_engine(&actual.engine, &actual.engine_features)
        .map_err(|_reason| Refusal::Identity)?;
    let engine = serde_json::to_value(&actual.engine).map_err(|_error| Refusal::Identity)?;
    let features =
        serde_json::to_value(&actual.engine_features).map_err(|_error| Refusal::Identity)?;
    let syntax = actual.syntax_root.to_str().ok_or(Refusal::Identity)?;
    let executable = manifest
        .pointer("/build_environment/RUSTC")
        .and_then(Value::as_str)
        .ok_or(Refusal::Identity)?;
    let verbose = manifest
        .pointer("/build/compiler_verbose")
        .and_then(Value::as_str)
        .ok_or(Refusal::Identity)?;
    let release = actual
        .rustc_verbose
        .lines()
        .find_map(|line| line.strip_prefix("release: "))
        .filter(|value| !value.is_empty())
        .ok_or(Refusal::Identity)?;
    let root = actual
        .schema_compiler_root
        .to_str()
        .ok_or(Refusal::Identity)?;
    let compiler_identity = json!({
        "canonical_root":root,
        "archive_sha256":actual.schema_compiler_archive,
        "patches":actual.schema_compiler_patches,
        "verified_by":"schema_vendor::verify",
        "verifier_source":"crates/auctioneer-bidder/tests/schema_vendor/mod.rs"
    });
    if !actual.schema_compiler_root.is_absolute()
        || actual.schema_compiler_root != compiler.canonical_root()
        || actual.schema_compiler_archive != compiler.archive_sha256()
        || &actual.schema_compiler_patches != compiler.patches()
        || retained.get("schema_compiler") != Some(&compiler_identity)
        || retained.get("regex_source") != Some(&engine)
        || retained.get("regex_features") != Some(&features)
        || retained.get("syntax_source").and_then(Value::as_str) != Some(syntax)
        || retained.get("rust_release").and_then(Value::as_str) != Some(release)
        || actual.rustc_executable.as_path() != Path::new(executable)
        || actual.rustc_verbose != verbose
        || actual.compiler_options != CANDIDATE_OPTIONS
        || manifest.get("options").and_then(Value::as_str) != Some(actual.compiler_options.as_str())
    {
        return Err(Refusal::Identity);
    }
    Ok(Qualification::Unqualified)
}

// Registry extraction owns lock/metadata/edge correspondence. These reviewed
// values constrain its retained DATA, not downloaded-source or call authority.
pub(in crate::schema_validation) fn validate_dependencies(
    registry: &RegistryProjection,
    engine: &VerifiedSource,
    engine_features: &[String],
) -> Result<Qualification, Refusal> {
    validate_engine(engine, engine_features)?;
    let reviewed = [
        (
            "serde_json",
            "1.0.150",
            "e8014e44b4736ed0538adeecded0fce2a272f22dc9578a7eb6b2d9993c74cfb9",
            &["default", "float_roundtrip", "raw_value", "std"][..],
        ),
        (
            "itoa",
            "1.0.19",
            "3bd1574e617a9a6c1f8f8181bd7e841e1f20e4277607ef28945765188d6284d4",
            &[][..],
        ),
        (
            "zmij",
            "1.0.23",
            "29666d0abbfad1e3dc4dcf6144730dd3a3ab225bbbdac83319345b1b44ccfc1b",
            &[][..],
        ),
        (
            "uuid-simd",
            "0.8.0",
            "23b082222b4f6619906941c17eb2297fff4c2fb96cb60164170522942a200bd8",
            &["alloc", "detect", "std"][..],
        ),
        (
            "vsimd",
            "0.8.0",
            "5c3082ca00d5a5ef149bb8b555a72ae84c9c59f7250f013ac822ac2e49b19c64",
            &["alloc", "detect", "std"][..],
        ),
    ];
    if registry.packages.len() != reviewed.len() {
        return Err(Refusal::RegistryCoverage);
    }
    for (name, version, checksum, features) in reviewed {
        let actual = registry
            .packages
            .get(name)
            .ok_or(Refusal::RegistryCoverage)?;
        if actual.version != version
            || actual.checksum != checksum
            || actual.source != "registry+https://github.com/rust-lang/crates.io-index"
        {
            return Err(Refusal::Identity);
        }
        let expected = features
            .iter()
            .map(|feature| (*feature).to_owned())
            .collect::<BTreeSet<_>>();
        if actual.features != expected {
            return Err(Refusal::Features);
        }
    }
    Ok(Qualification::Unqualified)
}

fn validate_engine(engine: &VerifiedSource, features: &[String]) -> Result<(), Refusal> {
    if engine.archive_sha256 != "41d60ef07df457506a0a1a2073112eb4aae5733dbd2813c3da77d1b0fd441158" {
        return Err(Refusal::Identity);
    }
    if engine.patch_sha256 != "5d853f05430eda9b9e80fb1f359cddce730dcf86a61be32efa2605a46702e020" {
        return Err(Refusal::Patch);
    }
    let reviewed = BTreeSet::from([
        "alloc",
        "dfa-onepass",
        "dfa-search",
        "hybrid",
        "meta",
        "nfa",
        "nfa-backtrack",
        "nfa-pikevm",
        "nfa-thompson",
        "perf",
        "perf-inline",
        "perf-literal",
        "perf-literal-multisubstring",
        "perf-literal-substring",
        "std",
        "syntax",
        "unicode",
        "unicode-age",
        "unicode-bool",
        "unicode-case",
        "unicode-gencat",
        "unicode-perl",
        "unicode-script",
        "unicode-segment",
        "unicode-word-boundary",
    ]);
    let actual = features.iter().map(String::as_str).collect::<BTreeSet<_>>();
    if actual.len() != features.len() || actual != reviewed {
        return Err(Refusal::Features);
    }
    Ok(())
}

pub(in crate::schema_validation) fn validate(
    packet: &PremiseData<'_>,
    binding: &Binding<'_>,
) -> Result<Qualification, Refusal> {
    let actual = &packet.binding;
    for (value, bound) in [
        (actual.premise_digest, binding.premise_digest),
        (actual.vendor_tree_archive, binding.vendor_tree_archive),
        (actual.compiler, binding.compiler),
        (actual.compiler_options, binding.compiler_options),
        (actual.component_certificate, binding.component_certificate),
        (
            actual.std_abi_allocator_service,
            binding.std_abi_allocator_service,
        ),
        (actual.scalar_call_profile, binding.scalar_call_profile),
        (actual.uuid_dispatch_profile, binding.uuid_dispatch_profile),
    ] {
        if value != bound {
            return Err(Refusal::Identity);
        }
    }
    for (dependency, bound) in [
        (&actual.dependencies.regex, &binding.dependencies.regex),
        (
            &actual.dependencies.serde_json,
            &binding.dependencies.serde_json,
        ),
        (&actual.dependencies.itoa, &binding.dependencies.itoa),
        (&actual.dependencies.zmij, &binding.dependencies.zmij),
        (
            &actual.dependencies.uuid_simd,
            &binding.dependencies.uuid_simd,
        ),
        (&actual.dependencies.vsimd, &binding.dependencies.vsimd),
    ] {
        if dependency.version != bound.version || dependency.checksum != bound.checksum {
            return Err(Refusal::Identity);
        }
        if dependency.features != bound.features {
            return Err(Refusal::Features);
        }
    }
    if actual.regex_patch != binding.regex_patch || actual.compiler_patch != binding.compiler_patch
    {
        return Err(Refusal::Patch);
    }
    if actual.caps != binding.caps {
        return Err(Refusal::Cap);
    }
    if actual.search != binding.search {
        return Err(Refusal::SearchMode);
    }

    let constants = &packet.constants;
    for (premise, value, approved) in [
        (Premise::P1, constants.p1_entry_eoi, 2),
        (Premise::P1, constants.p1_lookup, 1),
        (Premise::P1, constants.p1_state, 2),
        (Premise::P1, constants.p1_byte_edges, 256),
        (Premise::P1, constants.p1_branch_edges, 1),
        (Premise::P2, constants.p2_construct, 2),
        (Premise::P2, constants.p2_drop, 2),
        (Premise::SeedMultiplicity, constants.seed_entries, 2),
        (Premise::ProbeFactor, constants.probe_factor, 2),
        (Premise::G, constants.g_capacity_increment, 1),
        (Premise::G, constants.g_key_hash, 2),
        (Premise::G, constants.g_key_comparison, 2),
        (Premise::G, constants.g_length_prefix, 8),
        (Premise::S1, constants.s1_raw, 7),
        (Premise::S1, constants.s1_framing, 3),
        (Premise::S1, constants.s1_null_bool, 5),
        (Premise::S2, constants.s2_events, 4),
        (Premise::S2, constants.s2_integer_buffer, 40),
        (Premise::S2, constants.s2_float_buffer, 24),
        (Premise::S2, constants.s2_number, 160),
        (Premise::U1, constants.u1_length, 36),
        (Premise::U1, constants.u1_length_guard, 1),
        (Premise::U1, constants.u1_scanned, 72),
        (Premise::U1, constants.u1_copied, 16),
        (Premise::U1, constants.u1_cached_dispatch, 1),
        (Premise::U1, constants.u1_cold_initialization, 1),
    ] {
        match value {
            None => return Err(Refusal::MissingNumeric(premise)),
            Some(number) if number != approved => return Err(Refusal::NumericChanged(premise)),
            Some(_) => {}
        }
    }
    Ok(Qualification::Unqualified)
}

#[cfg(test)]
pub(in crate::schema_validation) mod tests {
    use super::validate_dependencies;
    use super::{
        Binding, Caps, Dependencies, Dependency, MatchKind, Premise, PremiseData, Qualification,
        Refusal, RequiredConstants, SearchApi, SearchProfile, validate,
    };
    use crate::schema_build::{RegistryPackage, RegistryProjection, schema_regex_vendor};
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    pub(in crate::schema_validation) fn engine_fixture() -> super::VerifiedSource {
        super::VerifiedSource {
            canonical_root: PathBuf::from("/fake/vendor/regex-automata"),
            archive_sha256: "41d60ef07df457506a0a1a2073112eb4aae5733dbd2813c3da77d1b0fd441158"
                .into(),
            patch_sha256: "5d853f05430eda9b9e80fb1f359cddce730dcf86a61be32efa2605a46702e020".into(),
            tree_sha256: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
        }
    }

    pub(in crate::schema_validation) fn engine_features_fixture() -> Vec<String> {
        schema_regex_vendor::FEATURES
            .into_iter()
            .map(str::to_owned)
            .collect()
    }

    fn check_registry_fixture(registry: &RegistryProjection) -> Result<Qualification, Refusal> {
        validate_dependencies(registry, &engine_fixture(), &engine_features_fixture())
    }

    #[test]
    fn captured_engine_identity_and_features_require_the_frozen_dependency_profile() {
        let registry = registry_fixture();
        assert_eq!(
            check_registry_fixture(&registry),
            Ok(Qualification::Unqualified)
        );
        let mut reordered = engine_features_fixture();
        reordered.reverse();
        assert_ne!(reordered, engine_features_fixture());
        assert_eq!(
            validate_dependencies(&registry, &engine_fixture(), &reordered),
            Ok(Qualification::Unqualified)
        );
        let mut results = Vec::new();
        for mutation in ["archive", "patch", "missing", "extra", "duplicate"] {
            let mut engine = engine_fixture();
            let mut features = engine_features_fixture();
            match mutation {
                "archive" => {
                    engine.archive_sha256 =
                        "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".into();
                    assert_ne!(engine, engine_fixture());
                }
                "patch" => {
                    engine.patch_sha256 =
                        "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc".into();
                    assert_ne!(engine, engine_fixture());
                }
                "missing" => {
                    assert_eq!(features.pop().unwrap(), "unicode-word-boundary");
                }
                "extra" => features.push("fake_unreviewed_feature".into()),
                _ => {
                    assert_eq!(features.first().unwrap(), "alloc");
                    features.push("alloc".into());
                }
            }
            results.push((
                mutation,
                validate_dependencies(&registry, &engine, &features),
            ));
        }
        assert_eq!(
            results,
            [
                ("archive", Err(Refusal::Identity)),
                ("patch", Err(Refusal::Patch)),
                ("missing", Err(Refusal::Features)),
                ("extra", Err(Refusal::Features)),
                ("duplicate", Err(Refusal::Features)),
            ]
        );
    }

    pub(in crate::schema_validation) fn registry_fixture() -> RegistryProjection {
        let rows = [
            (
                "serde_json",
                "1.0.150",
                "e8014e44b4736ed0538adeecded0fce2a272f22dc9578a7eb6b2d9993c74cfb9",
                &["default", "float_roundtrip", "raw_value", "std"][..],
            ),
            (
                "itoa",
                "1.0.19",
                "3bd1574e617a9a6c1f8f8181bd7e841e1f20e4277607ef28945765188d6284d4",
                &[][..],
            ),
            (
                "zmij",
                "1.0.23",
                "29666d0abbfad1e3dc4dcf6144730dd3a3ab225bbbdac83319345b1b44ccfc1b",
                &[][..],
            ),
            (
                "uuid-simd",
                "0.8.0",
                "23b082222b4f6619906941c17eb2297fff4c2fb96cb60164170522942a200bd8",
                &["alloc", "detect", "std"][..],
            ),
            (
                "vsimd",
                "0.8.0",
                "5c3082ca00d5a5ef149bb8b555a72ae84c9c59f7250f013ac822ac2e49b19c64",
                &["alloc", "detect", "std"][..],
            ),
        ];
        RegistryProjection {
            packages: rows
                .into_iter()
                .map(|(name, version, checksum, features)| {
                    (
                        name.to_owned(),
                        RegistryPackage {
                            package_id: format!("fake_registry::{name}::{version}"),
                            version: version.to_owned(),
                            source: "registry+https://github.com/rust-lang/crates.io-index".into(),
                            checksum: checksum.to_owned(),
                            features: features
                                .iter()
                                .map(|feature| (*feature).to_owned())
                                .collect(),
                        },
                    )
                })
                .collect(),
            lock_sha256: "fake_retained_lock_witness".into(),
        }
    }

    type RegistryIdentitySlot = fn(&mut RegistryPackage) -> &mut String;

    fn assert_registry_identity_controls() {
        assert_eq!(
            check_registry_fixture(&registry_fixture()),
            Ok(Qualification::Unqualified)
        );
        let names = ["serde_json", "itoa", "zmij", "uuid-simd", "vsimd"];
        let fields: [(&str, &str, RegistryIdentitySlot); 3] = [
            ("version", "99.0.0", |package| &mut package.version),
            (
                "checksum",
                "1111111111111111111111111111111111111111111111111111111111111111",
                |package| &mut package.checksum,
            ),
            (
                "source",
                "registry+https://example.invalid/index",
                |package| &mut package.source,
            ),
        ];
        for name in names {
            for (field, valid_drift, select) in fields {
                for replacement in ["changed_unreviewed_registry_field", valid_drift] {
                    let mut changed = registry_fixture();
                    let package = changed.packages.get_mut(name).unwrap();
                    let slot = select(package);
                    assert!(!slot.is_empty());
                    assert_ne!(slot.as_str(), replacement);
                    *slot = replacement.into();
                    assert_eq!(
                        check_registry_fixture(&changed),
                        Err(Refusal::Identity),
                        "{name} {field}"
                    );
                }
            }
            let mut missing = registry_fixture();
            assert!(missing.packages.remove(name).is_some());
            assert_eq!(
                check_registry_fixture(&missing),
                Err(Refusal::RegistryCoverage)
            );
            let mut renamed = registry_fixture();
            let original = renamed.packages.remove(name).unwrap();
            assert!(
                renamed
                    .packages
                    .insert("fake_other_dependency".into(), original)
                    .is_none()
            );
            assert_eq!(renamed.packages.len(), 5);
            assert_eq!(
                check_registry_fixture(&renamed),
                Err(Refusal::RegistryCoverage)
            );
        }
        let mut extra = registry_fixture();
        let duplicate = registry_fixture().packages.remove("itoa").unwrap();
        assert!(
            extra
                .packages
                .insert("fake_extra_dependency".into(), duplicate)
                .is_none()
        );
        assert_eq!(
            check_registry_fixture(&extra),
            Err(Refusal::RegistryCoverage)
        );
    }

    fn assert_registry_feature_controls() {
        assert_eq!(
            check_registry_fixture(&registry_fixture()),
            Ok(Qualification::Unqualified)
        );
        for name in ["serde_json", "itoa", "zmij", "uuid-simd", "vsimd"] {
            let original = registry_fixture();
            for feature in &original.packages[name].features {
                let mut missing = registry_fixture();
                assert!(
                    missing
                        .packages
                        .get_mut(name)
                        .unwrap()
                        .features
                        .remove(feature)
                );
                assert_eq!(
                    check_registry_fixture(&missing),
                    Err(Refusal::Features),
                    "{name} missing {feature}"
                );
            }
            let mut extra_controls = 0_usize;
            for feature in [
                "preserve_order",
                "arbitrary_precision",
                "float_roundtrip",
                "unbounded_depth",
                "fake_new_feature",
            ] {
                if original.packages[name].features.contains(feature) {
                    continue;
                }
                let mut extra = registry_fixture();
                assert!(
                    extra
                        .packages
                        .get_mut(name)
                        .unwrap()
                        .features
                        .insert(feature.into())
                );
                assert_eq!(
                    check_registry_fixture(&extra),
                    Err(Refusal::Features),
                    "{name} extra {feature}"
                );
                extra_controls = extra_controls.checked_add(1).unwrap();
            }
            assert!(
                extra_controls >= 4,
                "nonempty extra-feature controls for {name}"
            );
        }
    }

    pub(in crate::schema_validation) fn binding() -> Binding<'static> {
        Binding {
            premise_digest: "synthetic-unqualified-packet",
            dependencies: Dependencies {
                regex: Dependency {
                    version: "0.4.19",
                    checksum: "synthetic-unqualified-regex-archive",
                    features: BTreeSet::from(["hybrid", "std"]),
                },
                serde_json: Dependency {
                    version: "1.0.150",
                    checksum: "synthetic-unqualified-serde-json-archive",
                    features: BTreeSet::from(["std"]),
                },
                itoa: Dependency {
                    version: "1.0.19",
                    checksum: "synthetic-unqualified-itoa-archive",
                    features: BTreeSet::new(),
                },
                zmij: Dependency {
                    version: "1.0.23",
                    checksum: "synthetic-unqualified-zmij-archive",
                    features: BTreeSet::new(),
                },
                uuid_simd: Dependency {
                    version: "0.8.0",
                    checksum: "synthetic-unqualified-uuid-simd-archive",
                    features: BTreeSet::from(["alloc", "detect", "std"]),
                },
                vsimd: Dependency {
                    version: "0.8.0",
                    checksum: "synthetic-unqualified-vsimd-archive",
                    features: BTreeSet::from(["alloc", "detect", "std"]),
                },
            },
            regex_patch: "5d853f05430eda9b9e80fb1f359cddce730dcf86a61be32efa2605a46702e020",
            vendor_tree_archive: "synthetic-unqualified-verified-vendor",
            compiler: "synthetic-unqualified-compiler-release-commit",
            compiler_patch: "synthetic-unqualified-compiler-patch",
            compiler_options: "synthetic-unqualified-compiler-options",
            component_certificate: "synthetic-unqualified-complete-serial-half-search",
            std_abi_allocator_service: "synthetic-unqualified-std-abi-allocator-service",
            scalar_call_profile: "synthetic-unqualified-prechecked-scalar-only",
            uuid_dispatch_profile: "synthetic-unqualified-warm-cold-dispatch",
            caps: Caps {
                bytes: 0x0001_0000,
                nodes: 4_096,
                depth: 32,
                hostname_bytes: 255,
                nfa_bytes: 0x0001_0000,
                hybrid_bytes: 0x0001_0000,
                pool: 1,
            },
            search: SearchProfile {
                match_kind: MatchKind::LeftmostFirst,
                earliest: true,
                api: SearchApi::HalfExistence,
            },
        }
    }

    pub(in crate::schema_validation) fn packet() -> PremiseData<'static> {
        PremiseData {
            qualification: Qualification::Unqualified,
            binding: binding(),
            constants: RequiredConstants {
                p1_entry_eoi: Some(2),
                p1_lookup: Some(1),
                p1_state: Some(2),
                p1_byte_edges: Some(256),
                p1_branch_edges: Some(1),
                p2_construct: Some(2),
                p2_drop: Some(2),
                seed_entries: Some(2),
                probe_factor: Some(2),
                g_capacity_increment: Some(1),
                g_key_hash: Some(2),
                g_key_comparison: Some(2),
                g_length_prefix: Some(8),
                s1_raw: Some(7),
                s1_framing: Some(3),
                s1_null_bool: Some(5),
                s2_events: Some(4),
                s2_integer_buffer: Some(40),
                s2_float_buffer: Some(24),
                s2_number: Some(160),
                u1_length: Some(36),
                u1_length_guard: Some(1),
                u1_scanned: Some(72),
                u1_copied: Some(16),
                u1_cached_dispatch: Some(1),
                u1_cold_initialization: Some(1),
            },
        }
    }

    pub(in crate::schema_validation) fn compiler_slot<'a>(
        binding: &'a mut Binding<'static>,
    ) -> &'a mut &'static str {
        &mut binding.compiler
    }

    pub(in crate::schema_validation) fn std_abi_allocator_service_slot<'a>(
        binding: &'a mut Binding<'static>,
    ) -> &'a mut &'static str {
        &mut binding.std_abi_allocator_service
    }

    pub(in crate::schema_validation) fn packet_binding_mut<'a>(
        packet: &'a mut PremiseData<'static>,
    ) -> &'a mut Binding<'static> {
        &mut packet.binding
    }

    fn assert_valid(packet: &PremiseData<'_>, bound: &Binding<'_>) {
        assert_eq!(packet.qualification, Qualification::Unqualified);
        assert_eq!(
            validate(packet, bound),
            Ok(Qualification::Unqualified),
            "complete synthetic before-state must be accepted without qualification"
        );
    }

    fn assert_binding_drift(
        original: &PremiseData<'static>,
        bound: &Binding<'static>,
        changed: &Binding<'static>,
        expected: Refusal,
    ) {
        assert_ne!(changed, bound, "each control must alter the before-state");
        assert_eq!(validate(original, changed), Err(expected));
        let mut changed_packet = original.clone();
        changed_packet.binding = changed.clone();
        assert_eq!(validate(&changed_packet, bound), Err(expected));
    }

    fn neighboring_values(expected: u64) -> BTreeSet<u64> {
        BTreeSet::from([
            0,
            expected.checked_sub(1).expect("positive literal fixture"),
            expected.checked_add(1).expect("bounded literal fixture"),
        ])
    }

    type IdentitySlot = for<'a> fn(&'a mut Binding<'static>) -> &'a mut &'static str;
    type DependencySlot = for<'a> fn(&'a mut Dependencies<'static>) -> &'a mut Dependency<'static>;
    type CapSlot = fn(&mut Caps) -> &mut u64;
    type NumericSlot = fn(&mut RequiredConstants) -> &mut Option<u64>;

    fn dependencies() -> [DependencySlot; 6] {
        [
            |profile| &mut profile.regex,
            |profile| &mut profile.serde_json,
            |profile| &mut profile.itoa,
            |profile| &mut profile.zmij,
            |profile| &mut profile.uuid_simd,
            |profile| &mut profile.vsimd,
        ]
    }

    // Literal fixture oracles, not values copied from a checker constant table.
    fn constants() -> [(Premise, NumericSlot, u64); 26] {
        [
            (Premise::P1, |n| &mut n.p1_entry_eoi, 2),
            (Premise::P1, |n| &mut n.p1_lookup, 1),
            (Premise::P1, |n| &mut n.p1_state, 2),
            (Premise::P1, |n| &mut n.p1_byte_edges, 256),
            (Premise::P1, |n| &mut n.p1_branch_edges, 1),
            (Premise::P2, |n| &mut n.p2_construct, 2),
            (Premise::P2, |n| &mut n.p2_drop, 2),
            (Premise::SeedMultiplicity, |n| &mut n.seed_entries, 2),
            (Premise::ProbeFactor, |n| &mut n.probe_factor, 2),
            (Premise::G, |n| &mut n.g_capacity_increment, 1),
            (Premise::G, |n| &mut n.g_key_hash, 2),
            (Premise::G, |n| &mut n.g_key_comparison, 2),
            (Premise::G, |n| &mut n.g_length_prefix, 8),
            (Premise::S1, |n| &mut n.s1_raw, 7),
            (Premise::S1, |n| &mut n.s1_framing, 3),
            (Premise::S1, |n| &mut n.s1_null_bool, 5),
            (Premise::S2, |n| &mut n.s2_events, 4),
            (Premise::S2, |n| &mut n.s2_integer_buffer, 40),
            (Premise::S2, |n| &mut n.s2_float_buffer, 24),
            (Premise::S2, |n| &mut n.s2_number, 160),
            (Premise::U1, |n| &mut n.u1_length, 36),
            (Premise::U1, |n| &mut n.u1_length_guard, 1),
            (Premise::U1, |n| &mut n.u1_scanned, 72),
            (Premise::U1, |n| &mut n.u1_copied, 16),
            (Premise::U1, |n| &mut n.u1_cached_dispatch, 1),
            (Premise::U1, |n| &mut n.u1_cold_initialization, 1),
        ]
    }

    #[test]
    fn complete_synthetic_packet_is_accepted_but_unqualified() {
        let mut original = packet();
        let bound = binding();
        for (_, slot, expected) in constants() {
            assert_eq!(*slot(&mut original.constants), Some(expected));
        }
        assert_valid(&original, &bound);
    }

    #[test]
    fn packet_and_bound_identity_drift_refuse_without_workload_input() {
        let slots: [IdentitySlot; 8] = [
            |row| &mut row.premise_digest,
            |row| &mut row.vendor_tree_archive,
            |row| &mut row.compiler,
            |row| &mut row.compiler_options,
            |row| &mut row.component_certificate,
            |row| &mut row.std_abi_allocator_service,
            |row| &mut row.scalar_call_profile,
            |row| &mut row.uuid_dispatch_profile,
        ];
        let original = packet();
        let bound = binding();
        assert_valid(&original, &bound);
        for slot in slots {
            let mut changed_packet = original.clone();
            assert!(!slot(&mut changed_packet.binding).is_empty());
            *slot(&mut changed_packet.binding) = "changed-unqualified-identity";
            assert_eq!(validate(&changed_packet, &bound), Err(Refusal::Identity));
            let mut changed_bound = bound.clone();
            *slot(&mut changed_bound) = "changed-unqualified-identity";
            assert_eq!(validate(&original, &changed_bound), Err(Refusal::Identity));
        }
    }

    #[test]
    fn dependency_versions_and_checksums_refuse_independently() {
        assert_registry_identity_controls();
        let original = packet();
        let bound = binding();
        assert_valid(&original, &bound);
        for slot in dependencies() {
            let mut changed_version = bound.clone();
            assert!(!slot(&mut changed_version.dependencies).version.is_empty());
            slot(&mut changed_version.dependencies).version = "changed-version";
            assert_binding_drift(&original, &bound, &changed_version, Refusal::Identity);
            let mut changed_checksum = bound.clone();
            assert!(!slot(&mut changed_checksum.dependencies).checksum.is_empty());
            slot(&mut changed_checksum.dependencies).checksum = "changed-checksum";
            assert_binding_drift(&original, &bound, &changed_checksum, Refusal::Identity);
        }
    }

    #[test]
    fn regex_and_compiler_patch_drift_refuse_independently() {
        let slots: [IdentitySlot; 2] = [|row| &mut row.regex_patch, |row| &mut row.compiler_patch];
        let original = packet();
        let bound = binding();
        assert_valid(&original, &bound);
        for slot in slots {
            let mut changed = bound.clone();
            assert!(!slot(&mut changed).is_empty());
            *slot(&mut changed) = "changed-patch";
            assert_binding_drift(&original, &bound, &changed, Refusal::Patch);
        }
    }

    #[test]
    fn dependency_features_require_exact_sets_without_workload_input() {
        assert_registry_feature_controls();
        let original = packet();
        let bound = binding();
        assert_valid(&original, &bound);
        for slot in dependencies() {
            let mut extra = bound.clone();
            assert!(
                slot(&mut extra.dependencies)
                    .features
                    .insert("unreviewed-feature")
            );
            assert_binding_drift(&original, &bound, &extra, Refusal::Features);
            let mut snapshot = bound.clone();
            let features = slot(&mut snapshot.dependencies).features.clone();
            // Empty resolved feature sets have only an extra-feature control.
            for feature in features {
                let mut missing = bound.clone();
                assert!(slot(&mut missing.dependencies).features.remove(feature));
                assert_binding_drift(&original, &bound, &missing, Refusal::Features);
            }
        }
    }

    #[test]
    fn each_cap_drift_refuses_without_workload_input() {
        let slots: [(CapSlot, u64); 7] = [
            (|caps| &mut caps.bytes, 0x0001_0000),
            (|caps| &mut caps.nodes, 4_096),
            (|caps| &mut caps.depth, 32),
            (|caps| &mut caps.hostname_bytes, 255),
            (|caps| &mut caps.nfa_bytes, 0x0001_0000),
            (|caps| &mut caps.hybrid_bytes, 0x0001_0000),
            (|caps| &mut caps.pool, 1),
        ];
        let original = packet();
        let bound = binding();
        assert_valid(&original, &bound);
        for (slot, expected) in slots {
            for replacement in neighboring_values(expected) {
                let mut changed = bound.clone();
                assert_eq!(*slot(&mut changed.caps), expected);
                *slot(&mut changed.caps) = replacement;
                assert_binding_drift(&original, &bound, &changed, Refusal::Cap);
            }
        }
    }

    #[test]
    fn search_mode_dimensions_refuse_independently() {
        let original = packet();
        let bound = binding();
        assert_valid(&original, &bound);
        assert_eq!(bound.search.match_kind, MatchKind::LeftmostFirst);
        assert!(bound.search.earliest);
        assert_eq!(bound.search.api, SearchApi::HalfExistence);
        let mut changed_match_kind = bound.clone();
        changed_match_kind.search.match_kind = MatchKind::All;
        assert_binding_drift(&original, &bound, &changed_match_kind, Refusal::SearchMode);
        let mut changed_earliest = bound.clone();
        changed_earliest.search.earliest = false;
        assert_binding_drift(&original, &bound, &changed_earliest, Refusal::SearchMode);
        for api in [SearchApi::Iteration, SearchApi::Captures] {
            let mut changed_api = bound.clone();
            changed_api.search.api = api;
            assert_binding_drift(&original, &bound, &changed_api, Refusal::SearchMode);
        }
    }

    #[test]
    fn missing_numeric_constants_refuse_without_workload_input() {
        let original = packet();
        let bound = binding();
        assert_valid(&original, &bound);
        for (premise, slot, expected) in constants() {
            let mut changed = original.clone();
            assert_eq!(*slot(&mut changed.constants), Some(expected));
            *slot(&mut changed.constants) = None;
            assert_eq!(
                validate(&changed, &bound),
                Err(Refusal::MissingNumeric(premise))
            );
        }
    }

    #[test]
    fn changed_numeric_constants_require_rereview() {
        let original = packet();
        let bound = binding();
        assert_valid(&original, &bound);
        for (premise, slot, expected) in constants() {
            for replacement in neighboring_values(expected) {
                let mut changed = original.clone();
                assert_eq!(*slot(&mut changed.constants), Some(expected));
                *slot(&mut changed.constants) = Some(replacement);
                assert_eq!(
                    validate(&changed, &bound),
                    Err(Refusal::NumericChanged(premise))
                );
            }
        }
    }
}
