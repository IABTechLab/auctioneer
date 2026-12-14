//! Premise DATA and partial registry identity checks, not source authority.
//!
//! The retained registry projection is checked against frozen package identities.
//! Current build observations also join the existing source/descriptor owners;
//! those identity checks do not construct a complete applicable numeric packet.
//! The original numeric table is associated with current owners and retained
//! through the normal source window as an unqualified owned observation.
//! The arithmetic fixture's remaining bindings still compare supplied DATA.
//! Registry identity alone does not prove operation applicability. Approval records
//! belong to documentation, not executable data or validation conditions.
//! Effect arithmetic remains unqualified DATA. Full operation applicability,
//! lifetime/covered-by composition and all five derivations remain incomplete.

use super::{PrimitiveSource, WorkLedger, source_syntax::OriginalCall};
use crate::schema_build::{
    RegistryProjection, ResolvedRegexDependencies, schema_regex_vendor::VerifiedSource,
};
use crate::schema_residency::descriptor::ValidationView;
use crate::schema_selected_half_search::{CounterBound, HalfSearchCertificate};
use crate::schema_validation::handoff::SourceInputs;
use crate::schema_validation::work::partition::{IteratorCollection, NumericHelper, StringHelper};
use crate::schema_validation::work::{
    ScalarContract, ScalarSourceDisposition, scalar_source_dispositions,
};
use crate::schema_vendor::VerifiedSource as CompilerSource;
use auctioneer_config::schema_staging_codegen::CANDIDATE_OPTIONS;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::slice;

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
    H,
    E,
    J1,
    A1,
    R1,
    I1,
    N1,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct HelperConstants {
    j1_lookup: [Option<u64>; 3],
    a1_accessor: [Option<u64>; 7],
    a1_option_map: [Option<u64>; 7],
    r1_str_view: [Option<u64>; 7],
    r1_compare_base: [Option<u64>; 7],
    r1_compare_per_byte: [Option<u64>; 7],
    i1_frame: [Option<u64>; 7],
    i1_per_advance: [Option<u64>; 7],
    i1_map_nodes_per_advance: Option<u64>,
    n1_number_compare: [Option<u64>; 7],
    n1_integer_classification: [Option<u64>; 7],
}

impl HelperConstants {
    fn reviewed() -> Self {
        Self {
            j1_lookup: [Some(2), Some(2), Some(2)],
            a1_accessor: [
                Some(16),
                Some(2),
                Some(2),
                Some(0),
                Some(2_048),
                Some(256),
                Some(256),
            ],
            a1_option_map: [
                Some(16),
                Some(2),
                Some(2),
                Some(0),
                Some(2_048),
                Some(256),
                Some(256),
            ],
            r1_str_view: [
                Some(16),
                Some(0),
                Some(0),
                Some(0),
                Some(2_048),
                Some(256),
                Some(256),
            ],
            r1_compare_base: [
                Some(16),
                Some(4),
                Some(2),
                Some(0),
                Some(2_048),
                Some(256),
                Some(256),
            ],
            r1_compare_per_byte: [
                Some(8),
                Some(2),
                Some(2),
                Some(4),
                Some(1_024),
                Some(128),
                Some(128),
            ],
            i1_frame: [
                Some(64),
                Some(32),
                Some(32),
                Some(0),
                Some(8_192),
                Some(1_024),
                Some(1_024),
            ],
            i1_per_advance: [
                Some(0),
                Some(0),
                Some(0),
                Some(0),
                Some(399_360),
                Some(3_120),
                Some(3_120),
            ],
            i1_map_nodes_per_advance: Some(195),
            n1_number_compare: [
                Some(64),
                Some(32),
                Some(32),
                Some(0),
                Some(8_192),
                Some(1_024),
                Some(1_024),
            ],
            n1_integer_classification: [
                Some(1_480),
                Some(404),
                Some(292),
                Some(448),
                Some(189_624),
                Some(23_808),
                Some(23_808),
            ],
        }
    }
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
    h_coefficients: [Option<u64>; 7],
    e_coefficients: [Option<u64>; 7],
    helpers: HelperConstants,
}

impl RequiredConstants {
    fn reviewed() -> Self {
        Self {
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
            h_coefficients: [
                Some(64),
                Some(32),
                Some(32),
                Some(0),
                Some(8_192),
                Some(1_024),
                Some(1_024),
            ],
            e_coefficients: [
                Some(16),
                Some(2),
                Some(2),
                Some(0),
                Some(2_048),
                Some(256),
                Some(256),
            ],
            helpers: HelperConstants::reviewed(),
        }
    }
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
pub(in crate::schema_validation) struct FixtureBinding<'a> {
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
pub(in crate::schema_validation) struct FixturePremiseData<'a> {
    qualification: Qualification,
    binding: FixtureBinding<'a>,
    constants: RequiredConstants,
}

impl FixturePremiseData<'_> {
    pub(in crate::schema_validation) fn seed_entries_per_cache(&self) -> Option<u64> {
        self.constants.seed_entries
    }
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
    CurrentContext,
    ProgramProfile,
    ProgramWork,
    HelperWork,
    ScalarProfile,
}

#[derive(Clone, Copy)]
pub(in crate::schema_validation) struct Binding<'a, 'source: 'a> {
    pub build: &'a CurrentBuildData,
    pub registry: &'a RegistryProjection,
    pub helper_runtime: &'a RegistryProjection,
    pub programs: &'a programs::CurrentPrograms<'source>,
    pub scalar: &'a ScalarContract,
    pub scalar_calls: &'a BTreeMap<String, Vec<OriginalCall>>,
    pub uuid: &'a PrimitiveSource,
    pub manifest: &'a Value,
    pub view: ValidationView<'source>,
    pub dependencies: &'a ResolvedRegexDependencies,
}

// Conditional Counter/source DATA, not serializer or helper applicability.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CurrentScalarProfile {
    pub raw_utf8_with_quotes_upper: u64,
    pub writes_per_nonempty_request_upper: u64,
    pub writes_per_empty_request_upper: u64,
    pub interrupted_retries_upper: u64,
    // Native, Input, JsonSize, in the scalar owner's order.
    pub required_sources: [bool; 3],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum TargetFact {
    ArtifactAbiPanicLayoutAndFrames,
    AllocatorAllocationSuccess,
    ClockService,
    EntropyService,
    TargetPolicyAndFundingAcceptance,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum TargetRequirement {
    Unavailable(TargetFact),
}

// A candidate retains real owners; it grants no applicability or covered-by closure.
pub(in crate::schema_validation) struct PremiseData<'a> {
    qualification: Qualification,
    constants: RequiredConstants,
    programs: Vec<programs::Association<'a, &'a HalfSearchCertificate>>,
    caps: Caps,
    scalar_profile: CurrentScalarProfile,
    scalar_sites: Vec<ScalarSourceDisposition>,
}

// Owned correspondence DATA, not cost, layout or qualification authority.
#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CurrentPremiseObservation {
    qualification: Qualification,
    constants: RequiredConstants,
    caps: Caps,
    scalar_profile: CurrentScalarProfile,
    scalar_counter_prefix_upper: Option<u64>,
    scalar_sites: Vec<ScalarSourceDisposition>,
    target_requirements: [TargetRequirement; 5],
    binding: Value,
    programs: BTreeMap<String, programs::ProgramCorrespondence>,
    program_search_transition_upper: BTreeMap<String, u64>,
}

impl CurrentPremiseObservation {
    /// Reviewed `RandomState` seed entries for one cache construction.
    /// This is per-construction work data, not a process/thread population.
    pub(in crate::schema_validation) fn seed_entries_per_cache(&self) -> Option<u64> {
        self.constants.seed_entries
    }

    /// Conditional per-serialization Counter prefix byte ceiling for usize32/64
    /// under the selected S1/S2 source protocol, independent of attempts.
    /// Not a target fact, serializer infallibility or writer-only error claim.
    pub(in crate::schema_validation) fn scalar_counter_prefix_upper(&self) -> Option<u64> {
        self.scalar_counter_prefix_upper
    }

    pub(in crate::schema_validation) fn scalar_sites(&self) -> &[ScalarSourceDisposition] {
        &self.scalar_sites
    }

    pub(in crate::schema_validation) fn programs(
        &self,
    ) -> &BTreeMap<String, programs::ProgramCorrespondence> {
        &self.programs
    }

    pub(in crate::schema_validation) fn program_search_transition_upper(
        &self,
    ) -> &BTreeMap<String, u64> {
        &self.program_search_transition_upper
    }

    pub(in crate::schema_validation) fn i1_source_effects(
        &self,
        inputs: &[(IteratorCollection, u64, u64)],
    ) -> Result<WorkLedger, Refusal> {
        effects::i1_source_effects(&self.constants, inputs).map_err(|_error| Refusal::HelperWork)
    }

    pub(in crate::schema_validation) fn j1_source_effects(
        &self,
        nodes: u64,
        inputs: &[(u64, u64)],
    ) -> Result<WorkLedger, Refusal> {
        if nodes != self.caps.nodes {
            return Err(Refusal::Cap);
        }
        effects::j1_source_effects(&self.constants, self.caps.bytes, nodes, inputs)
            .map_err(|_error| Refusal::HelperWork)
    }

    pub(in crate::schema_validation) fn n1_source_effects(
        &self,
        inputs: &[(NumericHelper, u64)],
    ) -> Result<WorkLedger, Refusal> {
        effects::n1_source_effects(&self.constants, inputs).map_err(|_error| Refusal::HelperWork)
    }

    pub(in crate::schema_validation) fn r1_source_effects(
        &self,
        inputs: &[(&[StringHelper], u64)],
    ) -> Result<WorkLedger, Refusal> {
        effects::r1_source_effects(&self.constants, inputs).map_err(|_error| Refusal::HelperWork)
    }
}

impl<'a> PremiseData<'a> {
    pub(in crate::schema_validation) fn from_current(
        context: Binding<'a, '_>,
    ) -> Result<CurrentPremiseObservation, Refusal> {
        let packet = Self::observe(context)?;
        validate(&packet, &context)?;
        packet.into_observation(context)
    }

    fn into_observation(
        self,
        context: Binding<'a, '_>,
    ) -> Result<CurrentPremiseObservation, Refusal> {
        let scalar_counter_prefix_upper = [32, 64]
            .into_iter()
            .try_fold(0_u64, |upper, bits| {
                effects::counter_prefix_upper(&self.constants, self.caps.bytes, bits)
                    .map(|bound| upper.max(bound))
            })
            .map_err(|_error| Refusal::ScalarProfile)?;
        let mut programs = BTreeMap::new();
        let mut program_search_transition_upper = BTreeMap::new();
        for row in self.programs {
            let certificate = row.certificate;
            let correspondence = programs::ProgramCorrespondence {
                pattern: row.pattern.to_owned(),
                direction: certificate.direction,
                nfa: certificate.work_dimensions.nfa,
                counters: CounterBound {
                    calls: certificate.counters.calls,
                    searched_bytes: certificate.counters.searched_bytes,
                    endpoint: certificate.counters.endpoint,
                },
            };
            let search_upper = effects::current_p1_search_upper(&self.constants, &correspondence)
                .map_err(|_error| Refusal::ProgramWork)?;
            if program_search_transition_upper
                .insert(row.identity.to_owned(), search_upper)
                .is_some()
            {
                return Err(Refusal::ProgramProfile);
            }
            if programs
                .insert(row.identity.to_owned(), correspondence)
                .is_some()
            {
                return Err(Refusal::ProgramProfile);
            }
        }
        Ok(CurrentPremiseObservation {
            qualification: self.qualification,
            constants: self.constants,
            caps: self.caps,
            scalar_profile: self.scalar_profile,
            scalar_counter_prefix_upper: Some(scalar_counter_prefix_upper),
            scalar_sites: self.scalar_sites,
            target_requirements: unavailable_target_requirements(),
            binding: context.view.binding().clone(),
            programs,
            program_search_transition_upper,
        })
    }

    // Project observations without granting applicability or source completeness.
    fn observe(context: Binding<'a, '_>) -> Result<Self, Refusal> {
        let caps = current_caps(context)?;
        Ok(Self {
            qualification: Qualification::Unqualified,
            constants: RequiredConstants::reviewed(),
            programs: context
                .programs
                .certificates
                .iter()
                .map(|row| programs::Association {
                    identity: row.identity,
                    pattern: row.pattern,
                    certificate: &row.certificate,
                })
                .collect(),
            caps,
            scalar_profile: context.scalar.current_profile(),
            // Keep the original records; field-level association is checked
            // against the same source owner before this observation escapes.
            scalar_sites: scalar_source_dispositions(context.scalar_calls)
                .map_err(|_error| Refusal::ScalarProfile)?,
        })
    }

    fn check_associations(&self, context: &Binding<'_, '_>) -> Result<(), Refusal> {
        let original = &context.programs.certificates;
        if self.programs.len() != original.len() {
            return Err(Refusal::ProgramProfile);
        }
        let mut seen = BTreeSet::new();
        for row in &self.programs {
            let expected = original
                .iter()
                .find(|candidate| candidate.identity == row.identity)
                .ok_or(Refusal::ProgramProfile)?;
            if !seen.insert(row.identity)
                || row.pattern != expected.pattern
                || row.certificate != &expected.certificate
            {
                return Err(Refusal::ProgramProfile);
            }
        }
        Ok(())
    }

    fn check_caps(&self, context: &Binding<'_, '_>) -> Result<(), Refusal> {
        let reviewed = Caps {
            bytes: 0x0001_0000,
            nodes: 4_096,
            depth: 32,
            hostname_bytes: 255,
            nfa_bytes: 0x0001_0000,
            hybrid_bytes: 0x0001_0000,
            pool: 1,
        };
        if self.caps != reviewed || self.caps != current_caps(*context)? {
            return Err(Refusal::Cap);
        }
        Ok(())
    }

    fn check_scalar(&self, context: &Binding<'_, '_>) -> Result<(), Refusal> {
        let profile = self.scalar_profile;
        let source_sites = scalar_source_dispositions(context.scalar_calls)
            .map_err(|_error| Refusal::ScalarProfile)?;
        if profile != context.scalar.current_profile()
            || profile.writes_per_nonempty_request_upper != 1
            || profile.writes_per_empty_request_upper != 0
            || profile.interrupted_retries_upper != 0
            || profile.required_sources != [true, true, true]
            || self.scalar_sites != source_sites
        {
            return Err(Refusal::ScalarProfile);
        }
        Ok(())
    }
}

pub(in crate::schema_validation) fn validate(
    packet: &PremiseData<'_>,
    binding: &Binding<'_, '_>,
) -> Result<Qualification, Refusal> {
    check_current_build(
        binding.build,
        binding.manifest,
        binding.view.binding(),
        binding.view.compiler(),
    )?;
    validate_dependencies(
        binding.registry,
        binding.dependencies.engine_source(),
        binding.dependencies.engine_features(),
    )?;
    validate_helper_runtime_dependencies(binding.helper_runtime, binding.registry)?;
    super::lower::check_primitives(slice::from_ref(binding.uuid))
        .map_err(|_error| Refusal::Identity)?;
    programs::check_program_context(binding.view, binding.programs)?;
    packet.check_associations(binding)?;
    packet.check_caps(binding)?;
    packet.check_scalar(binding)?;
    check_constants(&packet.constants)?;
    Ok(packet.qualification)
}

fn current_caps(context: Binding<'_, '_>) -> Result<Caps, Refusal> {
    let limits = context.programs.histories.input_limits;
    let (hostname, _) = context.view.runtime_hostname();
    let hostname_bytes = context
        .programs
        .histories
        .searches
        .iter()
        .find(|row| row.identity == hostname)
        .ok_or(Refusal::ProgramProfile)?
        .input_bytes;
    let (_, config) = context
        .programs
        .configurations
        .first()
        .ok_or(Refusal::ProgramProfile)?;
    let nfa_bytes = config.get_nfa_size_limit().ok_or(Refusal::Cap)?;
    Ok(Caps {
        bytes: limits.serialized_bytes,
        nodes: limits.nodes,
        depth: u64::from(limits.depth),
        hostname_bytes,
        nfa_bytes: u64::try_from(nfa_bytes).map_err(|_error| Refusal::Cap)?,
        hybrid_bytes: u64::try_from(config.get_hybrid_cache_capacity())
            .map_err(|_error| Refusal::Cap)?,
        pool: u64::try_from(config.get_pool_capacity()).map_err(|_error| Refusal::Cap)?,
    })
}

fn unavailable_target_requirements() -> [TargetRequirement; 5] {
    [
        TargetRequirement::Unavailable(TargetFact::ArtifactAbiPanicLayoutAndFrames),
        TargetRequirement::Unavailable(TargetFact::AllocatorAllocationSuccess),
        TargetRequirement::Unavailable(TargetFact::ClockService),
        TargetRequirement::Unavailable(TargetFact::EntropyService),
        TargetRequirement::Unavailable(TargetFact::TargetPolicyAndFundingAcceptance),
    ]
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
    check_reviewed_rust_release(release)?;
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

fn check_reviewed_rust_release(release: &str) -> Result<(), Refusal> {
    if release == "1.98.1" {
        Ok(())
    } else {
        Err(Refusal::Identity)
    }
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

pub(in crate::schema_validation) fn validate_helper_runtime_dependencies(
    runtime: &RegistryProjection,
    scalar_and_uuid: &RegistryProjection,
) -> Result<Qualification, Refusal> {
    if runtime.packages.len() != 7 {
        return Err(Refusal::RegistryCoverage);
    }
    if runtime.lock_sha256 != scalar_and_uuid.lock_sha256 {
        return Err(Refusal::Identity);
    }
    for name in ["serde_json", "uuid-simd"] {
        let actual = runtime
            .packages
            .get(name)
            .ok_or(Refusal::RegistryCoverage)?;
        let matched = scalar_and_uuid
            .packages
            .get(name)
            .ok_or(Refusal::RegistryCoverage)?;
        if actual != matched {
            return Err(Refusal::Identity);
        }
    }
    for (name, version, checksum, features) in [
        (
            "jsonschema",
            "0.62.0",
            "4c5400a8dc340fa3ed743068cf8f3c1719f4f71e1260115dffc64da6bf339135",
            &["macros"][..],
        ),
        (
            "jsonschema-value",
            "0.62.0",
            "fcb55c1402635417a02ce0a53e890ce191cf5b276fc1ec92284fc544d257d127",
            &["default", "macros", "serde_json"][..],
        ),
        (
            "num-cmp",
            "0.1.0",
            "63335b2e2c34fae2fb0aa2cecfd9f0832a1e24b3b32ecec612c3426d46dc8aaa",
            &[][..],
        ),
        (
            "num-traits",
            "0.2.19",
            "071dfc062690e90b734c0b2273ce72ad0ffa95f0c74596bc250dcfd960262841",
            &["default", "i128", "std"][..],
        ),
        (
            "outref",
            "0.5.2",
            "1a80800c0488c3a21695ea981a54918fbb37abf04f4d0720c453632255e2ff0e",
            &[][..],
        ),
    ] {
        let actual = runtime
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

pub(in crate::schema_validation) fn validate_fixture(
    packet: &FixturePremiseData<'_>,
    binding: &FixtureBinding<'_>,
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

    check_constants(&packet.constants)?;
    Ok(Qualification::Unqualified)
}

fn check_constants(constants: &RequiredConstants) -> Result<(), Refusal> {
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
    for (premise, values, expected_values) in [
        (
            Premise::H,
            constants.h_coefficients,
            [64, 32, 32, 0, 8_192, 1_024, 1_024],
        ),
        (
            Premise::E,
            constants.e_coefficients,
            [16, 2, 2, 0, 2_048, 256, 256],
        ),
    ] {
        for (value, expected) in values.into_iter().zip(expected_values) {
            match value {
                None => return Err(Refusal::MissingNumeric(premise)),
                Some(number) if number != expected => {
                    return Err(Refusal::NumericChanged(premise));
                }
                Some(_) => {}
            }
        }
    }
    check_helper_constants(&constants.helpers)?;
    Ok(())
}

fn check_helper_constants(helpers: &HelperConstants) -> Result<(), Refusal> {
    for (value, expected) in helpers.j1_lookup.iter().zip([2, 2, 2]) {
        match value {
            None => return Err(Refusal::MissingNumeric(Premise::J1)),
            Some(number) if *number != expected => {
                return Err(Refusal::NumericChanged(Premise::J1));
            }
            Some(_) => {}
        }
    }
    for (premise, values, expected_values) in [
        (
            Premise::A1,
            &helpers.a1_accessor,
            [16, 2, 2, 0, 2_048, 256, 256],
        ),
        (
            Premise::A1,
            &helpers.a1_option_map,
            [16, 2, 2, 0, 2_048, 256, 256],
        ),
        (
            Premise::R1,
            &helpers.r1_str_view,
            [16, 0, 0, 0, 2_048, 256, 256],
        ),
        (
            Premise::R1,
            &helpers.r1_compare_base,
            [16, 4, 2, 0, 2_048, 256, 256],
        ),
        (
            Premise::R1,
            &helpers.r1_compare_per_byte,
            [8, 2, 2, 4, 1_024, 128, 128],
        ),
        (
            Premise::I1,
            &helpers.i1_frame,
            [64, 32, 32, 0, 8_192, 1_024, 1_024],
        ),
        (
            Premise::I1,
            &helpers.i1_per_advance,
            [0, 0, 0, 0, 399_360, 3_120, 3_120],
        ),
        (
            Premise::N1,
            &helpers.n1_number_compare,
            [64, 32, 32, 0, 8_192, 1_024, 1_024],
        ),
        (
            Premise::N1,
            &helpers.n1_integer_classification,
            [1_480, 404, 292, 448, 189_624, 23_808, 23_808],
        ),
    ] {
        for (value, expected) in values.iter().zip(expected_values) {
            match value {
                None => return Err(Refusal::MissingNumeric(premise)),
                Some(number) if *number != expected => {
                    return Err(Refusal::NumericChanged(premise));
                }
                Some(_) => {}
            }
        }
    }
    match helpers.i1_map_nodes_per_advance {
        None => Err(Refusal::MissingNumeric(Premise::I1)),
        Some(195) => Ok(()),
        Some(_) => Err(Refusal::NumericChanged(Premise::I1)),
    }
}

#[cfg(test)]
pub(in crate::schema_validation) mod tests {
    use super::validate_dependencies;
    use super::{
        Binding, Caps, CurrentPremiseObservation, CurrentScalarProfile, Dependencies, Dependency,
        FixtureBinding, FixturePremiseData, HelperConstants, MatchKind, Premise, PremiseData,
        Qualification, Refusal, RequiredConstants, SearchApi, SearchProfile, TargetFact,
        TargetRequirement, validate, validate_fixture,
    };
    use crate::schema_build::{RegistryPackage, RegistryProjection, schema_regex_vendor};
    use crate::schema_cache_bounds::NfaDimensions;
    use crate::schema_residency::descriptor::ValidationView;
    use crate::schema_selected_half_search::HalfDirection;
    use crate::schema_validation::operations::source_syntax::OriginalCall;
    use crate::schema_validation::work::ScalarSourceDisposition::{
        NullBoolNumber, PrecheckedStringOrKey,
    };
    use crate::schema_validation::work::{ScalarContract, SourceHistories};
    use crate::schema_validation::work::{ScalarSourceDisposition, scalar_source_dispositions};
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    // Owned outcomes cross the outer closing checks before the report asserts.
    pub(in crate::schema_validation) fn collect_current_observation_controls(
        observation: &CurrentPremiseObservation,
        view: ValidationView<'_>,
        histories: &SourceHistories,
        scalar: &ScalarContract,
    ) -> Vec<CurrentPremiseControl> {
        let mut controls = vec![CurrentPremiseControl {
            name: "normal observation remains unqualified".into(),
            actual: (observation.qualification == Qualification::Unqualified)
                .then_some(())
                .ok_or(Refusal::CurrentContext),
            expected: Ok(()),
        }];
        collect_observation_constant_controls(observation, &mut controls);
        collect_observation_cap_controls(observation, &mut controls);
        let profile = observation.scalar_profile;
        controls.push(CurrentPremiseControl {
            name: "normal observation scalar owner correspondence".into(),
            actual: (profile == scalar.current_profile())
                .then_some(())
                .ok_or(Refusal::ScalarProfile),
            expected: Ok(()),
        });
        controls.push(CurrentPremiseControl {
            name: "normal observation scalar literal profile".into(),
            actual: ((
                profile.raw_utf8_with_quotes_upper,
                profile.writes_per_nonempty_request_upper,
                profile.writes_per_empty_request_upper,
                profile.interrupted_retries_upper,
            ) == (0, 1, 0, 0)
                && profile.required_sources == [true, true, true])
            .then_some(())
            .ok_or(Refusal::ScalarProfile),
            expected: Ok(()),
        });
        controls.push(CurrentPremiseControl {
            name: "normal observation target requirements remain unavailable".into(),
            actual: (observation.target_requirements
                == [
                    TargetRequirement::Unavailable(TargetFact::ArtifactAbiPanicLayoutAndFrames),
                    TargetRequirement::Unavailable(TargetFact::AllocatorAllocationSuccess),
                    TargetRequirement::Unavailable(TargetFact::ClockService),
                    TargetRequirement::Unavailable(TargetFact::EntropyService),
                    TargetRequirement::Unavailable(TargetFact::TargetPolicyAndFundingAcceptance),
                ])
            .then_some(())
            .ok_or(Refusal::CurrentContext),
            expected: Ok(()),
        });
        controls.push(CurrentPremiseControl {
            name: "normal observation descriptor binding".into(),
            actual: (&observation.binding == view.binding())
                .then_some(())
                .ok_or(Refusal::Identity),
            expected: Ok(()),
        });
        collect_observed_program_controls(observation, view, histories, &mut controls);
        controls
    }

    fn collect_observation_constant_controls(
        observation: &CurrentPremiseObservation,
        controls: &mut Vec<CurrentPremiseControl>,
    ) {
        let mut actual = observation.constants.clone();
        for (index, (premise, slot, expected)) in constants().into_iter().enumerate() {
            controls.push(CurrentPremiseControl {
                name: format!("normal observation numeric {index}: {premise:?}"),
                actual: (*slot(&mut actual) == Some(expected))
                    .then_some(())
                    .ok_or(Refusal::NumericChanged(premise)),
                expected: Ok(()),
            });
        }
    }

    fn collect_observation_cap_controls(
        observation: &CurrentPremiseObservation,
        controls: &mut Vec<CurrentPremiseControl>,
    ) {
        let caps: [(&str, CapSlot, u64); 7] = [
            ("bytes", |c| &mut c.bytes, 0x0001_0000),
            ("nodes", |c| &mut c.nodes, 4_096),
            ("depth", |c| &mut c.depth, 32),
            ("hostname", |c| &mut c.hostname_bytes, 255),
            ("nfa", |c| &mut c.nfa_bytes, 0x0001_0000),
            ("hybrid", |c| &mut c.hybrid_bytes, 0x0001_0000),
            ("pool", |c| &mut c.pool, 1),
        ];
        let mut actual = observation.caps.clone();
        for (name, slot, expected) in caps {
            controls.push(CurrentPremiseControl {
                name: format!("normal observation cap: {name}"),
                actual: (*slot(&mut actual) == expected)
                    .then_some(())
                    .ok_or(Refusal::Cap),
                expected: Ok(()),
            });
        }
    }

    fn collect_observed_program_controls(
        observation: &CurrentPremiseObservation,
        view: ValidationView<'_>,
        histories: &SourceHistories,
        controls: &mut Vec<CurrentPremiseControl>,
    ) {
        let expected = view
            .programs()
            .map(|(id, _, _)| id)
            .collect::<BTreeSet<_>>();
        let observed = observation
            .programs
            .keys()
            .map(String::as_str)
            .collect::<BTreeSet<_>>();
        let history_ids = histories
            .searches
            .iter()
            .map(|row| row.identity.as_str())
            .collect::<BTreeSet<_>>();
        let membership = (!expected.is_empty()
            && expected.len() == view.programs().count()
            && observed == expected
            && history_ids.len() == histories.searches.len()
            && history_ids == expected)
            .then_some(())
            .ok_or(Refusal::ProgramProfile);
        controls.push(CurrentPremiseControl {
            name: "normal observation exact program membership".into(),
            actual: membership,
            expected: Ok(()),
        });
        controls.push(CurrentPremiseControl {
            name: "normal observation program patterns".into(),
            actual: membership
                .and_then(|()| observed_program_patterns(observation, view, histories)),
            expected: Ok(()),
        });
        controls.push(CurrentPremiseControl {
            name: "normal observation program counters".into(),
            actual: membership.and_then(|()| observed_program_counters(observation, histories)),
            expected: Ok(()),
        });
        controls.push(CurrentPremiseControl {
            name: "normal observation retained NFA dimensions".into(),
            actual: membership.and_then(|()| observed_program_dimensions(observation, view)),
            expected: Ok(()),
        });
    }

    fn observed_program_patterns(
        observation: &CurrentPremiseObservation,
        view: ValidationView<'_>,
        histories: &SourceHistories,
    ) -> Result<(), Refusal> {
        for (identity, pattern, _) in view.programs() {
            let row = observation
                .programs
                .get(identity)
                .ok_or(Refusal::ProgramProfile)?;
            let history = histories
                .searches
                .iter()
                .find(|candidate| candidate.identity == identity)
                .ok_or(Refusal::ProgramProfile)?;
            if row.pattern != pattern || history.pattern != pattern {
                return Err(Refusal::ProgramProfile);
            }
        }
        Ok(())
    }

    fn observed_program_counters(
        observation: &CurrentPremiseObservation,
        histories: &SourceHistories,
    ) -> Result<(), Refusal> {
        for (identity, row) in &observation.programs {
            let history = histories
                .searches
                .iter()
                .find(|candidate| candidate.identity.as_str() == identity.as_str())
                .ok_or(Refusal::ProgramProfile)?;
            let calls = usize::try_from(history.calls).map_err(|_error| Refusal::ProgramProfile)?;
            let bytes =
                usize::try_from(history.input_bytes).map_err(|_error| Refusal::ProgramProfile)?;
            let searched = bytes.checked_mul(calls).ok_or(Refusal::ProgramProfile)?;
            let endpoint = bytes.checked_add(1).ok_or(Refusal::ProgramProfile)?;
            if row.counters.calls != calls
                || row.counters.searched_bytes != searched
                || row.counters.endpoint != endpoint
            {
                return Err(Refusal::ProgramProfile);
            }
        }
        Ok(())
    }

    fn observed_program_dimensions(
        observation: &CurrentPremiseObservation,
        view: ValidationView<'_>,
    ) -> Result<(), Refusal> {
        for (identity, _, [forward, reverse]) in view.programs() {
            let row = observation
                .programs
                .get(identity)
                .ok_or(Refusal::ProgramProfile)?;
            let active = match row.direction {
                HalfDirection::CoreForward => forward,
                HalfDirection::ReverseAnchored => reverse,
            };
            let dimensions =
                NfaDimensions::from_nfa(active).map_err(|_error| Refusal::ProgramProfile)?;
            if row.nfa != dimensions {
                return Err(Refusal::ProgramProfile);
            }
        }
        Ok(())
    }

    #[derive(Debug, Eq, PartialEq)]
    pub(in crate::schema_validation) struct CurrentPremiseControl {
        pub name: String,
        pub actual: Result<(), Refusal>,
        pub expected: Result<(), Refusal>,
    }

    fn current_probe<'a, 'source: 'a>(
        context: Binding<'a, 'source>,
        edit: impl FnOnce(&mut PremiseData<'a>) -> Result<(), Refusal>,
    ) -> Result<(), Refusal> {
        let mut candidate = PremiseData::observe(context)?;
        edit(&mut candidate)?;
        validate(&candidate, &context).map(|_qualification| ())
    }

    pub(in crate::schema_validation) fn collect_current_helper_runtime_controls(
        context: Binding<'_, '_>,
    ) -> Vec<CurrentPremiseControl> {
        let mut controls = Vec::new();
        for name in [
            "jsonschema",
            "jsonschema-value",
            "num-cmp",
            "num-traits",
            "outref",
            "serde_json",
            "uuid-simd",
        ] {
            let actual = context
                .dependencies
                .helper_runtime_registry(context.manifest)
                .map_err(|_error| Refusal::CurrentContext)
                .and_then(|mut missing| {
                    missing
                        .packages
                        .remove(name)
                        .ok_or(Refusal::CurrentContext)?;
                    current_probe(
                        Binding {
                            helper_runtime: &missing,
                            ..context
                        },
                        |_packet| Ok(()),
                    )
                });
            controls.push(CurrentPremiseControl {
                name: format!("actual typed binding refuses missing helper runtime: {name}"),
                actual,
                expected: Err(Refusal::RegistryCoverage),
            });
        }
        let changed_lock = context
            .dependencies
            .helper_runtime_registry(context.manifest)
            .map_err(|_error| Refusal::CurrentContext)
            .and_then(|mut changed| {
                changed.lock_sha256.push_str("_fake_changed");
                current_probe(
                    Binding {
                        helper_runtime: &changed,
                        ..context
                    },
                    |_packet| Ok(()),
                )
            });
        controls.push(CurrentPremiseControl {
            name: "actual typed binding refuses helper runtime from another lock".into(),
            actual: changed_lock,
            expected: Err(Refusal::Identity),
        });
        controls.push(CurrentPremiseControl {
            name: "original helper runtime binding remains accepted".into(),
            actual: current_probe(context, |_packet| Ok(())),
            expected: Ok(()),
        });
        controls
    }

    // Association controls edit projected DATA only; report asserts after closing.
    pub(in crate::schema_validation) fn collect_current_scalar_site_controls(
        context: Binding<'_, '_>,
    ) -> Vec<CurrentPremiseControl> {
        type CallEdit = fn(&mut OriginalCall);
        let edits: [(&str, CallEdit); 6] = [
            ("function", |call| {
                call.function.push_str("::scalar_control");
            }),
            ("ordinal", |call| call.ordinal ^= 1),
            ("expression", |call| {
                call.expression.push_str(" scalar_control");
            }),
            ("callee", |call| call.callee.push_str("_scalar_control")),
            ("receiver", |call| {
                call.receiver = match call.receiver.take() {
                    Some(_) => None,
                    None => Some("scalar_control".into()),
                };
            }),
            ("arguments", |call| {
                call.arguments.push("scalar_control".into());
            }),
        ];
        let mut controls = Vec::new();
        for (index, site) in [(0, "prechecked-string-or-key"), (1, "null-bool-number")] {
            for (field, edit) in edits {
                collect_scalar_site_edit(
                    context,
                    &format!("{site} {field}"),
                    |sites| {
                        let call = match &mut sites[index] {
                            PrecheckedStringOrKey(call) | NullBoolNumber(call) => call,
                        };
                        edit(call);
                    },
                    &mut controls,
                );
            }
            collect_scalar_site_edit(
                context,
                &format!("{site} tag"),
                |sites| {
                    sites[index] = match &sites[index] {
                        PrecheckedStringOrKey(call) => NullBoolNumber(call.clone()),
                        NullBoolNumber(call) => PrecheckedStringOrKey(call.clone()),
                    };
                },
                &mut controls,
            );
            collect_scalar_site_edit(
                context,
                &format!("{site} remove"),
                |sites| {
                    sites.remove(index);
                },
                &mut controls,
            );
            collect_scalar_site_edit(
                context,
                &format!("{site} duplicate"),
                |sites| {
                    sites.push(sites[index].clone());
                },
                &mut controls,
            );
        }
        collect_scalar_site_edit(
            context,
            "extra fake caller",
            |sites| {
                let mut fake = sites[0].clone();
                match &mut fake {
                    PrecheckedStringOrKey(call) | NullBoolNumber(call) => {
                        call.function.push_str("::fake");
                    }
                }
                sites.push(fake);
            },
            &mut controls,
        );
        collect_scalar_site_edit(
            context,
            "reverse order",
            |sites| sites.reverse(),
            &mut controls,
        );
        controls
    }

    fn collect_scalar_site_edit(
        context: Binding<'_, '_>,
        name: &str,
        edit: impl Fn(&mut Vec<ScalarSourceDisposition>),
        controls: &mut Vec<CurrentPremiseControl>,
    ) {
        let source_sites = scalar_source_dispositions(context.scalar_calls);
        for (stage, expected) in [
            ("before", Ok(())),
            ("changed", Err(Refusal::ScalarProfile)),
            ("restored", Ok(())),
        ] {
            let actual = current_probe(context, |packet| {
                let original = source_sites
                    .as_ref()
                    .map_err(|_error| Refusal::CurrentContext)?;
                if !matches!(
                    original.as_slice(),
                    [PrecheckedStringOrKey(_), NullBoolNumber(_)]
                ) || packet.scalar_sites != *original
                {
                    return Err(Refusal::CurrentContext);
                }
                let before = packet.scalar_sites.clone();
                if stage != "before" {
                    edit(&mut packet.scalar_sites);
                    if packet.scalar_sites == before {
                        return Err(Refusal::CurrentContext);
                    }
                }
                if stage == "restored" {
                    packet.scalar_sites = before;
                    if packet.scalar_sites != *original {
                        return Err(Refusal::CurrentContext);
                    }
                }
                Ok(())
            });
            controls.push(CurrentPremiseControl {
                name: format!("actual scalar site {name}: {stage}"),
                actual,
                expected,
            });
        }
    }

    // Return every outcome; the report owner asserts only after its closing checks.
    pub(in crate::schema_validation) fn collect_current_premise_controls(
        context: Binding<'_, '_>,
    ) -> Vec<CurrentPremiseControl> {
        let positive = PremiseData::from_current(context)
            .map(|packet| (packet.qualification, packet.target_requirements));
        let mut controls = vec![CurrentPremiseControl {
            name: "actual numeric association remains unqualified".into(),
            actual: positive.map(|(qualification, _requirements)| match qualification {
                Qualification::Unqualified => (),
            }),
            expected: Ok(()),
        }];
        controls.push(CurrentPremiseControl {
            name: "actual capture validates a typed premise packet".into(),
            actual: PremiseData::observe(context)
                .and_then(|packet| validate(&packet, &context))
                .map(|_qualification| ()),
            expected: Ok(()),
        });
        controls.push(CurrentPremiseControl {
            name: "all actual target requirements remain unavailable".into(),
            actual: positive.and_then(|(_qualification, requirements)| {
                if requirements
                    == [
                        TargetRequirement::Unavailable(TargetFact::ArtifactAbiPanicLayoutAndFrames),
                        TargetRequirement::Unavailable(TargetFact::AllocatorAllocationSuccess),
                        TargetRequirement::Unavailable(TargetFact::ClockService),
                        TargetRequirement::Unavailable(TargetFact::EntropyService),
                        TargetRequirement::Unavailable(
                            TargetFact::TargetPolicyAndFundingAcceptance,
                        ),
                    ]
                {
                    Ok(())
                } else {
                    Err(Refusal::CurrentContext)
                }
            }),
            expected: Ok(()),
        });
        collect_current_constant_controls(context, &mut controls);
        collect_current_cap_controls(context, &mut controls);
        collect_current_program_controls(context, &mut controls);
        collect_current_scalar_controls(context, &mut controls);
        controls
    }

    fn collect_current_constant_controls(
        context: Binding<'_, '_>,
        controls: &mut Vec<CurrentPremiseControl>,
    ) {
        for (index, (premise, slot, expected)) in constants().into_iter().enumerate() {
            controls.push(CurrentPremiseControl {
                name: format!("actual numeric before-state {index}: {premise:?}"),
                actual: PremiseData::observe(context).and_then(|mut packet| {
                    if *slot(&mut packet.constants) == Some(expected) {
                        Ok(())
                    } else {
                        Err(Refusal::NumericChanged(premise))
                    }
                }),
                expected: Ok(()),
            });
            controls.push(CurrentPremiseControl {
                name: format!("actual missing numeric {index}: {premise:?}"),
                actual: current_probe(context, |packet| {
                    *slot(&mut packet.constants) = None;
                    Ok(())
                }),
                expected: Err(Refusal::MissingNumeric(premise)),
            });
        }
    }

    fn collect_current_cap_controls(
        context: Binding<'_, '_>,
        controls: &mut Vec<CurrentPremiseControl>,
    ) {
        let caps: [(&str, CapSlot, u64, u64); 7] = [
            ("bytes", |c| &mut c.bytes, 0x0001_0000, 0x0001_0001),
            ("nodes", |c| &mut c.nodes, 4_096, 4_097),
            ("depth", |c| &mut c.depth, 32, 33),
            ("hostname", |c| &mut c.hostname_bytes, 255, 256),
            ("nfa", |c| &mut c.nfa_bytes, 0x0001_0000, 0x0001_0001),
            ("hybrid", |c| &mut c.hybrid_bytes, 0x0001_0000, 0x0001_0001),
            ("pool", |c| &mut c.pool, 1, 2),
        ];
        for (name, slot, expected, changed) in caps {
            controls.push(CurrentPremiseControl {
                name: format!("actual cap before-state: {name}"),
                actual: PremiseData::observe(context).and_then(|mut packet| {
                    if *slot(&mut packet.caps) == expected {
                        Ok(())
                    } else {
                        Err(Refusal::Cap)
                    }
                }),
                expected: Ok(()),
            });
            controls.push(CurrentPremiseControl {
                name: format!("actual cap drift: {name}"),
                actual: current_probe(context, |packet| {
                    *slot(&mut packet.caps) = changed;
                    Ok(())
                }),
                expected: Err(Refusal::Cap),
            });
        }
    }

    fn collect_current_program_controls(
        context: Binding<'_, '_>,
        controls: &mut Vec<CurrentPremiseControl>,
    ) {
        controls.push(CurrentPremiseControl {
            name: "actual missing program association".into(),
            actual: current_probe(context, |packet| {
                packet.programs.pop().ok_or(Refusal::CurrentContext)?;
                Ok(())
            }),
            expected: Err(Refusal::ProgramProfile),
        });
        controls.push(CurrentPremiseControl {
            name: "actual duplicate program association".into(),
            actual: current_probe(context, |packet| {
                let original = packet.programs.first().ok_or(Refusal::CurrentContext)?;
                let duplicate = super::programs::Association {
                    identity: original.identity,
                    pattern: original.pattern,
                    certificate: original.certificate,
                };
                packet.programs.push(duplicate);
                Ok(())
            }),
            expected: Err(Refusal::ProgramProfile),
        });
        controls.push(CurrentPremiseControl {
            name: "actual donated program pattern".into(),
            actual: current_probe(context, |packet| {
                let original = packet.programs.first().ok_or(Refusal::CurrentContext)?;
                let donor = context
                    .programs
                    .certificates
                    .iter()
                    .find(|row| row.pattern != original.pattern)
                    .ok_or(Refusal::CurrentContext)?;
                packet
                    .programs
                    .first_mut()
                    .ok_or(Refusal::CurrentContext)?
                    .pattern = donor.pattern;
                Ok(())
            }),
            expected: Err(Refusal::ProgramProfile),
        });
    }

    fn collect_current_scalar_controls(
        context: Binding<'_, '_>,
        controls: &mut Vec<CurrentPremiseControl>,
    ) {
        type ScalarEdit = fn(&mut CurrentScalarProfile);

        controls.push(CurrentPremiseControl {
            name: "actual scalar protocol before-state".into(),
            actual: PremiseData::observe(context).and_then(|packet| {
                let profile = packet.scalar_profile;
                if profile.raw_utf8_with_quotes_upper == 0
                    && profile.writes_per_nonempty_request_upper == 1
                    && profile.writes_per_empty_request_upper == 0
                    && profile.interrupted_retries_upper == 0
                    && profile.required_sources == [true, true, true]
                {
                    Ok(())
                } else {
                    Err(Refusal::ScalarProfile)
                }
            }),
            expected: Ok(()),
        });
        let profiles: [(&str, ScalarEdit); 7] = [
            ("raw-utf8", |p| p.raw_utf8_with_quotes_upper = 1),
            ("nonempty-writes", |p| {
                p.writes_per_nonempty_request_upper = 2;
            }),
            ("empty-writes", |p| p.writes_per_empty_request_upper = 1),
            ("interrupted-retries", |p| p.interrupted_retries_upper = 1),
            ("native-source", |p| p.required_sources[0] = false),
            ("input-source", |p| p.required_sources[1] = false),
            ("json-size-source", |p| p.required_sources[2] = false),
        ];
        for (name, edit) in profiles {
            controls.push(CurrentPremiseControl {
                name: format!("actual scalar profile drift: {name}"),
                actual: current_probe(context, |packet| {
                    edit(&mut packet.scalar_profile);
                    Ok(())
                }),
                expected: Err(Refusal::ScalarProfile),
            });
        }
    }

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

    fn helper_runtime_fixture() -> RegistryProjection {
        let mut runtime = registry_fixture();
        runtime
            .packages
            .retain(|name, _| matches!(name.as_str(), "serde_json" | "uuid-simd"));
        for (name, version, checksum, features) in [
            (
                "jsonschema",
                "0.62.0",
                "4c5400a8dc340fa3ed743068cf8f3c1719f4f71e1260115dffc64da6bf339135",
                &["macros"][..],
            ),
            (
                "jsonschema-value",
                "0.62.0",
                "fcb55c1402635417a02ce0a53e890ce191cf5b276fc1ec92284fc544d257d127",
                &["default", "macros", "serde_json"][..],
            ),
            (
                "num-cmp",
                "0.1.0",
                "63335b2e2c34fae2fb0aa2cecfd9f0832a1e24b3b32ecec612c3426d46dc8aaa",
                &[][..],
            ),
            (
                "num-traits",
                "0.2.19",
                "071dfc062690e90b734c0b2273ce72ad0ffa95f0c74596bc250dcfd960262841",
                &["default", "i128", "std"][..],
            ),
            (
                "outref",
                "0.5.2",
                "1a80800c0488c3a21695ea981a54918fbb37abf04f4d0720c453632255e2ff0e",
                &[][..],
            ),
        ] {
            assert!(
                runtime
                    .packages
                    .insert(
                        name.to_owned(),
                        RegistryPackage {
                            package_id: format!("fake_registry::{name}::{version}"),
                            version: version.to_owned(),
                            source: "registry+https://github.com/rust-lang/crates.io-index"
                                .to_owned(),
                            checksum: checksum.to_owned(),
                            features: features.iter().map(|value| (*value).to_owned()).collect(),
                        }
                    )
                    .is_none()
            );
        }
        runtime
    }

    #[test]
    fn helper_runtime_identity_covers_numeric_and_uuid_transitive_packages() {
        let runtime = helper_runtime_fixture();
        let scalar = registry_fixture();
        assert_eq!(runtime.packages.len(), 7);
        assert_eq!(
            super::validate_helper_runtime_dependencies(&runtime, &scalar),
            Ok(Qualification::Unqualified)
        );
        let mut feature_removals = 0_usize;
        for name in [
            "jsonschema",
            "jsonschema-value",
            "num-cmp",
            "num-traits",
            "outref",
        ] {
            let mut missing = helper_runtime_fixture();
            assert!(missing.packages.remove(name).is_some());
            assert_eq!(
                super::validate_helper_runtime_dependencies(&missing, &scalar),
                Err(Refusal::RegistryCoverage)
            );
            let mut version = helper_runtime_fixture();
            version
                .packages
                .get_mut(name)
                .unwrap()
                .version
                .push_str("-unreviewed");
            assert_eq!(
                super::validate_helper_runtime_dependencies(&version, &scalar),
                Err(Refusal::Identity)
            );
            let mut checksum = helper_runtime_fixture();
            checksum.packages.get_mut(name).unwrap().checksum = "00".repeat(32);
            assert_eq!(
                super::validate_helper_runtime_dependencies(&checksum, &scalar),
                Err(Refusal::Identity)
            );
            let mut source = helper_runtime_fixture();
            source.packages.get_mut(name).unwrap().source =
                "registry+https://example.invalid/index".to_owned();
            assert_eq!(
                super::validate_helper_runtime_dependencies(&source, &scalar),
                Err(Refusal::Identity)
            );
            let mut features = helper_runtime_fixture();
            assert!(
                features
                    .packages
                    .get_mut(name)
                    .unwrap()
                    .features
                    .insert("fake_unreviewed".to_owned())
            );
            assert_eq!(
                super::validate_helper_runtime_dependencies(&features, &scalar),
                Err(Refusal::Features)
            );
            for feature in &runtime.packages[name].features {
                let mut omitted = helper_runtime_fixture();
                assert!(
                    omitted
                        .packages
                        .get_mut(name)
                        .unwrap()
                        .features
                        .remove(feature)
                );
                assert_eq!(
                    super::validate_helper_runtime_dependencies(&omitted, &scalar),
                    Err(Refusal::Features)
                );
                feature_removals = feature_removals.checked_add(1).unwrap();
            }
        }
        assert_eq!(feature_removals, 7);
    }

    #[test]
    fn helper_runtime_identity_joins_the_same_lock_and_shared_packages() {
        let scalar = registry_fixture();
        let mut lock = helper_runtime_fixture();
        lock.lock_sha256.push_str("_changed");
        assert_eq!(
            super::validate_helper_runtime_dependencies(&lock, &scalar),
            Err(Refusal::Identity)
        );
        for name in ["serde_json", "uuid-simd"] {
            let mut changed = helper_runtime_fixture();
            changed
                .packages
                .get_mut(name)
                .unwrap()
                .package_id
                .push_str("_other_package");
            assert_eq!(
                super::validate_helper_runtime_dependencies(&changed, &scalar),
                Err(Refusal::Identity)
            );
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

    pub(in crate::schema_validation) fn binding() -> FixtureBinding<'static> {
        FixtureBinding {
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

    pub(in crate::schema_validation) fn packet() -> FixturePremiseData<'static> {
        FixturePremiseData {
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
                h_coefficients: [
                    Some(64),
                    Some(32),
                    Some(32),
                    Some(0),
                    Some(8_192),
                    Some(1_024),
                    Some(1_024),
                ],
                e_coefficients: [
                    Some(16),
                    Some(2),
                    Some(2),
                    Some(0),
                    Some(2_048),
                    Some(256),
                    Some(256),
                ],
                helpers: HelperConstants::reviewed(),
            },
        }
    }

    pub(in crate::schema_validation) fn compiler_slot<'a>(
        binding: &'a mut FixtureBinding<'static>,
    ) -> &'a mut &'static str {
        &mut binding.compiler
    }

    pub(in crate::schema_validation) fn std_abi_allocator_service_slot<'a>(
        binding: &'a mut FixtureBinding<'static>,
    ) -> &'a mut &'static str {
        &mut binding.std_abi_allocator_service
    }

    pub(in crate::schema_validation) fn packet_binding_mut<'a>(
        packet: &'a mut FixturePremiseData<'static>,
    ) -> &'a mut FixtureBinding<'static> {
        &mut packet.binding
    }

    fn assert_valid(packet: &FixturePremiseData<'_>, bound: &FixtureBinding<'_>) {
        assert_eq!(packet.qualification, Qualification::Unqualified);
        assert_eq!(
            validate_fixture(packet, bound),
            Ok(Qualification::Unqualified),
            "complete synthetic before-state must be accepted without qualification"
        );
    }

    fn assert_binding_drift(
        original: &FixturePremiseData<'static>,
        bound: &FixtureBinding<'static>,
        changed: &FixtureBinding<'static>,
        expected: Refusal,
    ) {
        assert_ne!(changed, bound, "each control must alter the before-state");
        assert_eq!(validate_fixture(original, changed), Err(expected));
        let mut changed_packet = original.clone();
        changed_packet.binding = changed.clone();
        assert_eq!(validate_fixture(&changed_packet, bound), Err(expected));
    }

    fn neighboring_values(expected: u64) -> BTreeSet<u64> {
        let upper = expected.checked_add(1).expect("bounded literal fixture");
        match expected.checked_sub(1) {
            Some(lower) => BTreeSet::from([0, lower, upper]),
            None => BTreeSet::from([
                upper,
                upper.checked_add(1).expect("bounded literal fixture"),
            ]),
        }
    }

    type IdentitySlot = for<'a> fn(&'a mut FixtureBinding<'static>) -> &'a mut &'static str;
    type DependencySlot = for<'a> fn(&'a mut Dependencies<'static>) -> &'a mut Dependency<'static>;
    type CapSlot = fn(&mut Caps) -> &mut u64;
    type NumericSlot = fn(&mut RequiredConstants) -> &mut Option<u64>;
    type HelperRowSlot = fn(&mut HelperConstants) -> &mut [Option<u64>; 7];

    fn helper_rows() -> [(Premise, HelperRowSlot, [u64; 7]); 9] {
        [
            (
                Premise::A1,
                |helpers| &mut helpers.a1_accessor,
                [16, 2, 2, 0, 2_048, 256, 256],
            ),
            (
                Premise::A1,
                |helpers| &mut helpers.a1_option_map,
                [16, 2, 2, 0, 2_048, 256, 256],
            ),
            (
                Premise::R1,
                |helpers| &mut helpers.r1_str_view,
                [16, 0, 0, 0, 2_048, 256, 256],
            ),
            (
                Premise::R1,
                |helpers| &mut helpers.r1_compare_base,
                [16, 4, 2, 0, 2_048, 256, 256],
            ),
            (
                Premise::R1,
                |helpers| &mut helpers.r1_compare_per_byte,
                [8, 2, 2, 4, 1_024, 128, 128],
            ),
            (
                Premise::I1,
                |helpers| &mut helpers.i1_frame,
                [64, 32, 32, 0, 8_192, 1_024, 1_024],
            ),
            (
                Premise::I1,
                |helpers| &mut helpers.i1_per_advance,
                [0, 0, 0, 0, 399_360, 3_120, 3_120],
            ),
            (
                Premise::N1,
                |helpers| &mut helpers.n1_number_compare,
                [64, 32, 32, 0, 8_192, 1_024, 1_024],
            ),
            (
                Premise::N1,
                |helpers| &mut helpers.n1_integer_classification,
                [1_480, 404, 292, 448, 189_624, 23_808, 23_808],
            ),
        ]
    }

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

    #[test]
    fn reviewed_std_premises_reject_a_different_compiler_release() {
        assert_eq!(super::check_reviewed_rust_release("1.98.1"), Ok(()));
        for release in ["", "1.98.0", "1.98.2", "1.99.0", "1.98.1-nightly"] {
            assert_eq!(
                super::check_reviewed_rust_release(release),
                Err(Refusal::Identity)
            );
        }
    }

    // Literal fixture oracles, not values copied from a checker constant table.
    fn constants() -> [(Premise, NumericSlot, u64); 40] {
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
            (Premise::H, |n| &mut n.h_coefficients[0], 64),
            (Premise::H, |n| &mut n.h_coefficients[1], 32),
            (Premise::H, |n| &mut n.h_coefficients[2], 32),
            (Premise::H, |n| &mut n.h_coefficients[3], 0),
            (Premise::H, |n| &mut n.h_coefficients[4], 8_192),
            (Premise::H, |n| &mut n.h_coefficients[5], 1_024),
            (Premise::H, |n| &mut n.h_coefficients[6], 1_024),
            (Premise::E, |n| &mut n.e_coefficients[0], 16),
            (Premise::E, |n| &mut n.e_coefficients[1], 2),
            (Premise::E, |n| &mut n.e_coefficients[2], 2),
            (Premise::E, |n| &mut n.e_coefficients[3], 0),
            (Premise::E, |n| &mut n.e_coefficients[4], 2_048),
            (Premise::E, |n| &mut n.e_coefficients[5], 256),
            (Premise::E, |n| &mut n.e_coefficients[6], 256),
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
            assert_eq!(
                validate_fixture(&changed_packet, &bound),
                Err(Refusal::Identity)
            );
            let mut changed_bound = bound.clone();
            *slot(&mut changed_bound) = "changed-unqualified-identity";
            assert_eq!(
                validate_fixture(&original, &changed_bound),
                Err(Refusal::Identity)
            );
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
                validate_fixture(&changed, &bound),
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
                    validate_fixture(&changed, &bound),
                    Err(Refusal::NumericChanged(premise))
                );
            }
        }
    }

    #[test]
    fn every_approved_whole_helper_cell_is_required_and_fixed() {
        let original = packet();
        let bound = binding();
        assert_valid(&original, &bound);
        for (premise, slot, row_expected) in helper_rows() {
            assert_eq!(
                *slot(&mut original.clone().constants.helpers),
                row_expected.map(Some),
                "independent literal helper row {premise:?}"
            );
            for (index, expected_value) in row_expected.into_iter().enumerate() {
                let mut missing = original.clone();
                assert_eq!(
                    slot(&mut missing.constants.helpers)[index],
                    Some(expected_value)
                );
                slot(&mut missing.constants.helpers)[index] = None;
                assert_eq!(
                    validate_fixture(&missing, &bound),
                    Err(Refusal::MissingNumeric(premise)),
                    "missing {premise:?} coefficient {index}"
                );
                for replacement in neighboring_values(expected_value) {
                    let mut changed = original.clone();
                    assert_eq!(
                        slot(&mut changed.constants.helpers)[index],
                        Some(expected_value)
                    );
                    slot(&mut changed.constants.helpers)[index] = Some(replacement);
                    assert_eq!(
                        validate_fixture(&changed, &bound),
                        Err(Refusal::NumericChanged(premise)),
                        "changed {premise:?} coefficient {index}"
                    );
                }
            }
        }

        let mut missing = original.clone();
        assert_eq!(
            missing.constants.helpers.i1_map_nodes_per_advance,
            Some(195)
        );
        missing.constants.helpers.i1_map_nodes_per_advance = None;
        assert_eq!(
            validate_fixture(&missing, &bound),
            Err(Refusal::MissingNumeric(Premise::I1))
        );
        for replacement in neighboring_values(195) {
            let mut changed = original.clone();
            assert_eq!(
                changed.constants.helpers.i1_map_nodes_per_advance,
                Some(195)
            );
            changed.constants.helpers.i1_map_nodes_per_advance = Some(replacement);
            assert_eq!(
                validate_fixture(&changed, &bound),
                Err(Refusal::NumericChanged(Premise::I1))
            );
        }
    }
}
