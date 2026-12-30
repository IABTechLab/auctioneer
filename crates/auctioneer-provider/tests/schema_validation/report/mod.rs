//! Canonical current source results, never a target qualification or serving receipt.
//!
//! Only the sealed view and same-capture checked bodies supply source authority.
//! Coverage candidates, caller-duty labels and rendered JSON remain DATA. Caller
//! roots are separate from descriptor children; their duties are not discharged
//! by listing them. Common derivations and matched target facts remain missing.
//! No historical reader, component assembler, source loader or build is added.

use super::operations::model::{Binding, Origin, Site, Ty};
use super::{admission, handoff, operations, public_names, stack, storage, type_support, work};
use crate::schema_build::application::CapturedSeed;
use crate::schema_build::{RegistryProjection, ResolvedRegexDependencies};
use crate::schema_heap_layout::HeapLayout;
use crate::schema_residency::descriptor::{ValidationAssignment, ValidationView};
use crate::schema_selection_source::public_names::{Disposition, PublicNameCensus};
use regex_automata::meta::{Cache, Config};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::mem::size_of;
use std::slice;

mod attempts;
mod caller_work;
mod combined_work;
mod correspondence;
mod dispatcher_work;
mod generated_work;
mod preflight_work;

type Bodies<'a> = handoff::CheckedBodies<
    'a,
    (
        String,
        String,
        Result<operations::BodyOperations, operations::Refusal>,
    ),
>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ContextRole {
    InputMeasurement,
    ValidationCoordination,
}

// Report obligations, not additional work units or priced source events.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Duty {
    Work,
    RequestedStorage,
    StructuralStack,
    OrdinaryCleanup,
    Attempts,
    ExternalServices,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ContextDuty {
    role: ContextRole,
    source_owner: String,
    duties: Vec<Duty>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CoverageData {
    binding: Value,
    children: Vec<ValidationAssignment>,
    contexts: Vec<ContextDuty>,
}

// Private diagnostic output only. There is deliberately no Deserialize, cost
// conversion, common-completion constructor or qualified receipt in this API.
#[derive(Debug, Eq, PartialEq)]
struct CurrentReport {
    document: Value,
    derivations: DerivationResults,
    validation_forwarding: operations::source_syntax::OriginalCall,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DerivationGap {
    StorageLifecycle,
    PrimitiveWork,
    PrimitiveStack,
    AffineCoefficients,
    CallerAttempts,
}

impl DerivationGap {
    const fn reason(self) -> &'static str {
        match self {
            Self::StorageLifecycle => "storage_lifecycle_not_closed",
            Self::PrimitiveWork => "ordinary_primitive_work_not_closed",
            Self::PrimitiveStack => "primitive_stack_not_closed",
            Self::AffineCoefficients => "source_affine_coefficients_not_closed",
            Self::CallerAttempts => "caller_attempt_closure_not_closed",
        }
    }
}

// A derivation is complete only when its owner-specific joins have succeeded;
// this is not authority for CommonSourceComplete.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DerivationResult {
    Complete,
    Incomplete(DerivationGap),
}

impl DerivationResult {
    fn document(self) -> Value {
        match self {
            Self::Complete => json!({"status":"Complete"}),
            Self::Incomplete(gap) => json!({"status":"Incomplete","reason":gap.reason()}),
        }
    }

    fn matches_document(self, row: &Value) -> bool {
        row == &self.document()
    }
}

#[derive(Debug, Eq, PartialEq)]
struct GeneratedStorageSchedule {
    owner: String,
    marker: String,
    schedule: storage::OwnerSchedule,
    lifecycle: GeneratedFieldLifecycleData,
    components: Option<GeneratedStorageComponents>,
    cleanup: StorageCleanupComposition,
    stack: Result<stack::GeneratedStackData, stack::GeneratedStackRefusal>,
    dispatch: Result<stack::GeneratedDispatchStackData, stack::DispatchRefusal>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct StorageCleanupComposition {
    fields: usize,
    partial_return_paths: usize,
    unwind_paths: usize,
    wrapper_drop_fields: usize,
    hostname_callbacks: usize,
    largest_initializer_prefix_bytes: usize,
    covered_bundle_peak_bytes: usize,
    field_releases: Vec<StorageFieldRelease>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct StorageFieldRelease {
    wrapper: String,
    field: String,
    program: String,
    initializer: Site,
    completed_siblings: Vec<String>,
    partial_path: Site,
    partial_initialized_fields: Vec<String>,
    partial_drops: Vec<stack::CacheCleanupDuty>,
    unwind_path: Site,
    unwind_initialized_fields: Vec<String>,
    unwind_drops: Vec<stack::CacheCleanupDuty>,
    wrapper_drop: DropDutyData,
    component_bytes: [usize; 3],
}

// Maximum generated-cache bundle peak for one validate_native dispatch.
// This is not an auction-wide or process-resident bound: callers may make
// multiple calls, and whole-call concurrency remains in the unfinished proof.
#[derive(Clone, Debug, Eq, PartialEq)]
struct SingleDispatchStorage {
    owner_peaks: BTreeMap<(String, String), usize>,
    peak_bytes: usize,
}

const DRAFT4_TEMPORARY_PEAK_BYTES: usize = 24;
const THREAD_RETAINED_RANDOM_STATE_STORAGE_FACT: &str = "thread_retained_random_state_storage";

#[derive(Clone, Debug, Eq, PartialEq)]
struct Draft4TemporaryOwner {
    owner: String,
    marker: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Draft4StorageComposition {
    owners: Vec<Draft4TemporaryOwner>,
    storage: SingleDispatchStorage,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct StorageProofInputs {
    caller_storage_composition: Result<(), Refusal>,
    helper_profiles: Result<(), Refusal>,
    primitive_storage_coverage: Result<(), Refusal>,
    draft4_composition: Result<Draft4StorageComposition, Refusal>,
    entropy_lifetime_composition: Result<(), Refusal>,
}

impl StorageProofInputs {
    fn join_work_draft4_owners(
        &mut self,
        generated: &Result<operations::premises::generated::GeneratedWorkSource, Refusal>,
    ) -> &Self {
        let expected = generated.as_ref().map(|source| {
            source
                .declarations
                .iter()
                .filter(|(_, declaration)| {
                    declaration.boundaries.iter().any(|row| {
                        row.role
                            == work::partition::GeneratedWorkRole::N1(
                                work::partition::NumericHelper::Draft4Integer,
                            )
                    })
                })
                .map(|(key, _)| key.clone())
                .collect::<BTreeSet<_>>()
        });
        let matches = match (&self.draft4_composition, expected) {
            (Ok(storage), Ok(work_owners)) => {
                storage
                    .owners
                    .iter()
                    .map(|owner| (owner.owner.clone(), owner.marker.clone()))
                    .collect::<BTreeSet<_>>()
                    == work_owners
            }
            _ => false,
        };
        if !matches {
            self.draft4_composition = Err(Refusal::MissingComponentStoragePremise);
        }
        self
    }

    fn from_source_schedules(
        schedules: &[GeneratedStorageSchedule],
        single_dispatch_storage: &Result<SingleDispatchStorage, Refusal>,
        storage_work_join: &Result<StorageWorkJoin, Refusal>,
        storage_entropy_population: &Result<StorageEntropyPopulation, Refusal>,
        helper_profiles: Result<(), Refusal>,
        caller_storage_composition: Result<(), Refusal>,
    ) -> Self {
        let mut primitive_storage_coverage = Ok(());
        let mut draft4_temporary_owners = Vec::new();
        let mut seen_owners = BTreeSet::new();
        let mut owner_roster_is_valid = !schedules.is_empty();

        if schedules.is_empty() {
            primitive_storage_coverage = Err(Refusal::MissingComponentStoragePremise);
        }
        for schedule in schedules {
            let owner_key = (schedule.owner.clone(), schedule.marker.clone());
            if !seen_owners.insert(owner_key.clone()) {
                primitive_storage_coverage = Err(Refusal::MissingComponentStoragePremise);
                owner_roster_is_valid = false;
                continue;
            }
            if !schedule.schedule.primitive_storage_is_complete() {
                primitive_storage_coverage = Err(Refusal::MissingComponentStoragePremise);
            }
            if schedule.schedule.has_draft4_temporary() {
                draft4_temporary_owners.push(Draft4TemporaryOwner {
                    owner: owner_key.0,
                    marker: owner_key.1,
                });
            }
        }

        draft4_temporary_owners
            .sort_by(|left, right| (&left.owner, &left.marker).cmp(&(&right.owner, &right.marker)));
        let draft4_composition = if owner_roster_is_valid {
            single_dispatch_storage
                .as_ref()
                .map_err(|_error| Refusal::MissingComponentStoragePremise)
                .and_then(|storage| {
                    let work = storage_work_join
                        .as_ref()
                        .map_err(|_error| Refusal::MissingComponentStoragePremise)?;
                    compose_source_storage_peak(storage, &draft4_temporary_owners, work)
                })
                .map(|storage| Draft4StorageComposition {
                    owners: draft4_temporary_owners,
                    storage,
                })
        } else {
            Err(Refusal::MissingComponentStoragePremise)
        };
        Self {
            caller_storage_composition,
            helper_profiles,
            primitive_storage_coverage,
            draft4_composition,
            entropy_lifetime_composition: derive_storage_entropy_lifetime_composition(
                schedules,
                storage_work_join,
                storage_entropy_population,
            ),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct StorageWorkOwnerJoin {
    owner: String,
    marker: String,
    option_map_transfer_site: operations::model::Site,
    programs: Vec<String>,
    generated_cache_constructions_upper: u64,
    hostname_callback_sites: u64,
    hostname_validation_callback_sites: u64,
    hostname_callbacks_per_validation: u64,
    hostname_callbacks_upper: u64,
    callback_storage_bytes_once: usize,
    bundle_peak_bytes: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
// Cross-owner schedule join; entropy seed totals remain exclusively Work-owned.
struct StorageWorkJoin {
    owners: Vec<StorageWorkOwnerJoin>,
    generated_cache_constructions_upper: u64,
    hostname_cache_constructions_upper: u64,
    cache_constructions_upper: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct StorageEntropyPopulation {
    generated_cache_constructions_upper: u64,
    hostname_cache_constructions_upper: u64,
    cache_constructions_upper: u64,
    seed_entries_per_cache: u64,
    seed_entries_upper: u64,
}

impl StorageEntropyPopulation {
    fn counts(self) -> (u64, u64, u64, u64, u64) {
        (
            self.generated_cache_constructions_upper,
            self.hostname_cache_constructions_upper,
            self.cache_constructions_upper,
            self.seed_entries_per_cache,
            self.seed_entries_upper,
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct StorageWorkDispatchAssociation {
    owner: String,
    marker: String,
    roots: [usize; 2],
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct StorageWorkCallbackStorage {
    site: operations::model::Site,
    bytes: usize,
    release_scope: operations::HostnameCacheReleaseScope,
}

// A narrow, cloneable projection for the cross-owner join. Tests can mutate
// exactly the joined facts without cloning source recipes or AST-backed owners.
#[derive(Clone, Debug, Eq, PartialEq)]
struct StorageWorkScheduleInput {
    owner: String,
    marker: String,
    option_map_transfer_site: operations::model::Site,
    roots: [usize; 2],
    dispatch: Result<StorageWorkDispatchAssociation, Refusal>,
    initializer_programs: Vec<String>,
    hostname_callback_sites: usize,
    cleanup_hostname_callbacks: usize,
    callback_storage: Vec<StorageWorkCallbackStorage>,
    bundle: [usize; 4],
}

fn maximum_owner_peak(owner_peaks: &BTreeMap<(String, String), usize>) -> Option<usize> {
    owner_peaks.values().copied().max()
}

fn project_dispatch_association(
    association: Result<(&str, &str, [usize; 2]), &stack::DispatchRefusal>,
) -> Result<StorageWorkDispatchAssociation, Refusal> {
    let (owner, marker, roots) = association.map_err(|_error| Refusal::StorageLifecycle)?;
    Ok(StorageWorkDispatchAssociation {
        owner: owner.to_owned(),
        marker: marker.to_owned(),
        roots,
    })
}

fn require_dispatch_association(
    dispatch: Result<&StorageWorkDispatchAssociation, Refusal>,
    owner: &str,
    marker: &str,
    roots: [usize; 2],
) -> Result<(), Refusal> {
    let joined_dispatch = dispatch.map_err(|_error| Refusal::StorageLifecycle)?;
    if joined_dispatch.owner != owner
        || joined_dispatch.marker != marker
        || joined_dispatch.roots != roots
    {
        return Err(Refusal::StorageLifecycle);
    }
    Ok(())
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct GeneratedStorageComponents {
    bundle: [usize; 4],
    initializers: Vec<GeneratedStorageInitializer>,
    hostname_callbacks: Vec<GeneratedHostnameCallback>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct GeneratedHostnameCallback {
    site: Site,
    wrapper: String,
    constructor: operations::source_syntax::OriginalCall,
    search: operations::source_syntax::OriginalCall,
    release_scope: operations::HostnameCacheReleaseScope,
    bytes: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct GeneratedStorageInitializer {
    field: String,
    program: String,
    initializer: Site,
    none_at: Site,
    unwind_region: Site,
    bytes: [usize; 3],
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DropDutyData {
    field: String,
    program: String,
    site: Site,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CleanupData {
    none_at: Site,
    unwind_region: Site,
    none_drops: Vec<DropDutyData>,
    unwind_drops: Vec<DropDutyData>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct GeneratedFieldLifecycleData {
    transfers: [Site; 3],
    option_map_transfer: OptionMapTransferData,
    validation_borrow: Site,
    initial_readiness: CleanupData,
    initializers: Vec<CleanupData>,
    wrapper_drop: Vec<DropDutyData>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct OptionMapTransferData {
    site: Site,
    protocol: operations::Primitive,
    callee: String,
    constructor: String,
    inner_cache_type: String,
    input: Binding,
    payload: Binding,
    field: String,
    destination: Binding,
    output: Binding,
}

impl OptionMapTransferData {
    fn from_source(source: storage::OptionMapTransfer<'_>) -> Self {
        let (
            site,
            protocol,
            callee,
            constructor,
            inner_cache_type,
            input,
            payload,
            field,
            destination,
            output,
        ) = source.parts();
        Self {
            site: site.clone(),
            protocol,
            callee: callee.to_owned(),
            constructor: constructor.to_owned(),
            inner_cache_type: inner_cache_type.to_owned(),
            input: input.clone(),
            payload: payload.clone(),
            field: field.to_owned(),
            destination: destination.clone(),
            output: output.clone(),
        }
    }
}

impl GeneratedFieldLifecycleData {
    fn from_source(source: &storage::GeneratedFieldLifecycle<'_>) -> Self {
        Self {
            transfers: source.transfer_sites().map(Clone::clone),
            option_map_transfer: OptionMapTransferData::from_source(source.option_map_transfer()),
            validation_borrow: source.validation_borrow().clone(),
            initial_readiness: CleanupData::from_source(source.initial_readiness()),
            initializers: source
                .field_initializers()
                .map(CleanupData::from_source)
                .collect(),
            wrapper_drop: own_drop_duties(source.on_wrapper_drop().duties()),
        }
    }
}

impl CleanupData {
    fn from_source(source: storage::PrefixCleanup<'_>) -> Self {
        let (none_at, none_duties) = source.on_none();
        let (unwind_region, unwind_duties) = source.on_unwind_in_region();
        Self {
            none_at: none_at.clone(),
            unwind_region: unwind_region.clone(),
            none_drops: own_drop_duties(none_duties.duties()),
            unwind_drops: own_drop_duties(unwind_duties.duties()),
        }
    }
}

fn own_drop_duties<'a>(
    duties: impl ExactSizeIterator<Item = (&'a str, &'a str, &'a Site)>,
) -> Vec<DropDutyData> {
    duties
        .map(|(field, program, site)| DropDutyData {
            field: field.to_owned(),
            program: program.to_owned(),
            site: site.clone(),
        })
        .collect()
}

fn check_option_map_transfer(
    wrapper: &str,
    lifecycle: &GeneratedFieldLifecycleData,
) -> Result<(), Refusal> {
    let map = &lifecycle.option_map_transfer;
    let constructor_module = map
        .constructor
        .strip_suffix("::new_search_cache")
        .filter(|module| !module.is_empty())
        .ok_or(Refusal::StorageLifecycle)?;
    let expected_inner_type = format!("{constructor_module}::__SearchCache");
    if map.protocol != operations::Primitive::ValueAccess
        || map.callee != "Option::map"
        || map.inner_cache_type != expected_inner_type
        || map.payload.ty != Ty::Cache(map.inner_cache_type.clone())
        || map.field != "__inner"
        || map.destination != map.payload
        || map.payload.borrowed
        || map.input.ty != Ty::Option(Box::new(map.payload.ty.clone()))
        || map.payload.origin
            != (Origin::Projection {
                base: Box::new(map.input.origin.clone()),
                member: "Some".to_owned(),
            })
        || map.output.ty != Ty::Option(Box::new(Ty::Cache(wrapper.to_owned())))
        || map.output.borrowed
        || map.output.origin != Origin::Temporary(map.site.clone())
        || map.output.declaration.is_some()
        || lifecycle.transfers.iter().enumerate().any(|(index, site)| {
            lifecycle
                .transfers
                .iter()
                .take(index)
                .any(|prior| prior == site)
        })
        || lifecycle
            .transfers
            .iter()
            .any(|site| site == &map.site || site == &lifecycle.validation_borrow)
    {
        return Err(Refusal::StorageLifecycle);
    }
    Ok(())
}

// Retained partial source results, not common-source proof authority.
#[derive(Debug, Eq, PartialEq)]
struct DerivationResults {
    source_policy: Result<[u64; 3], admission::SourceArithmeticRefusal>,
    owned_type_rules: Result<OwnedTypeRuleData, Refusal>,
    caller_storage_source: Result<CallerStorageSourceComposition, Refusal>,
    symbolic_storage_source: Result<SymbolicStorageParts, Refusal>,
    generated_structural_absence: Result<GeneratedAbsenceRows, Refusal>,
    generated_property_sources: Result<GeneratedPropertyRows, Refusal>,
    work_plans: CurrentSourceWorkPlans,
    work_formula: Result<combined_work::OwnedFormula, combined_work::Refusal>,
    scalar_prefix_work: Result<operations::premises::ScalarPrefixWork, Refusal>,
    format_stack_source: Result<FormatStackSourceComposition, Refusal>,
    coordinator_source_work: Result<CoordinatorSourceWork, Refusal>,
    coordinator_scalar_storage: Result<CoordinatorScalarStorage, Refusal>,
    storage: DerivationResult,
    work: DerivationResult,
    partial_source_work: Result<operations::WorkLedger, Refusal>,
    engine_source_work: Result<operations::WorkLedger, Refusal>,
    structural_stack: DerivationResult,
    complete_structural_stack_source: Result<StructuralStackSourceClosure, Refusal>,
    partial_structural_stack_source: Result<StructuralStackSourceComposition, Refusal>,
    shape_correspondence: DerivationResult,
    attempted_work: DerivationResult,
    generated_storage: Vec<GeneratedStorageSchedule>,
    single_dispatch_storage: Result<SingleDispatchStorage, Refusal>,
    storage_work_join: Result<StorageWorkJoin, Refusal>,
    callback_storage_peak_bytes: Result<usize, Refusal>,
    storage_entropy_population: Result<StorageEntropyPopulation, Refusal>,
    storage_proof_inputs: StorageProofInputs,
}

type GeneratedAbsenceRows = BTreeMap<(String, String), work::partition::GeneratedStructuralAbsence>;
type GeneratedPropertyRows = BTreeMap<(String, String), work::partition::PropertySourceBound>;

#[derive(Debug, Eq, PartialEq)]
struct CoordinatorSourceWork {
    source: work::CoordinatorWork,
    // H/E bases only. Symbolic representation movements and our own callback
    // events stay in source; this is deliberately not a complete P_i.
    base_effects: operations::WorkLedger,
    // Native plus Input/Counter H/E and I1 bases and Input/Counter own events.
    // S1/S2, symbolic transfers and native callback events remain separate.
    preflight_helpers_and_own: operations::WorkLedger,
    input_counter_own: operations::WorkLedger,
}

// The original generated marker is replaced, not added as a second opaque
// dependency frame. Each inner path keeps its exact source/operation identity.
#[derive(Clone, Debug, Eq, PartialEq)]
struct GeneratedFormatStackPath {
    owner: String,
    marker: String,
    site: StackOperationSite,
    function: stack::FormatFunction,
    source_prefix: Vec<StackSourceFrame>,
    generated_path: stack::SourceStackActivePath,
    format_path: stack::FormatPath,
}

#[derive(Debug, Eq, PartialEq)]
struct FormatStackSourceComposition {
    readiness: BTreeMap<(String, String), stack::GeneratedReadinessSource>,
    source: stack::FormatStackData,
    native_readiness: operations::source_syntax::OriginalCall,
    generated_initializer: operations::source_syntax::Ast<syn::ItemFn>,
    covered_sites: BTreeSet<(String, String, StackOperationSite)>,
    paths: Vec<GeneratedFormatStackPath>,
}

// Retain the exact paired source rules for the caller cleanup join. Merely
// having the rules does not establish their runtime final-release schedule.
#[derive(Debug, Eq, PartialEq)]
struct OwnedTypeRuleData {
    roots: Vec<type_support::Id>,
    nodes: BTreeMap<type_support::Id, type_support::NominalRule>,
    last_release: type_support::LastRelease,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CallerStorageProtocol {
    source: work::SourceLifeRule,
    owners: Vec<type_support::Id>,
    effect: type_support::SchemaLifeEffect,
}

// An owned projection of the paired source/type join, not a lifetime grant.
// The original source/rule owners remain in the same inspected capture.
#[derive(Debug, Eq, PartialEq)]
struct CallerStorageSourceComposition {
    fields: [(type_support::Id, type_support::NominalRule); 5],
    request_fields: [type_support::Rule; 2],
    request_limits: Vec<work::SourceAnchor>,
    protocols: Vec<CallerStorageProtocol>,
    requested_bytes_upper: type_support::CallerStorageBound,
    requirements: Vec<type_support::CallerStorageRequirement>,
    coverage: type_support::CallerCoverageOperands,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum SymbolicStorageExpression {
    SchemaReporting(Box<type_support::CallerStorageBound>),
    // Each owner value already includes its live cache, hostname callback and
    // Draft-4 overlap. Max applies between serial dispatches, not their parts.
    SerialDispatch(SingleDispatchStorage),
    BorrowedEnvironments {
        environments: Vec<work::closure_env::EnvironmentLifetime>,
        inline_upper: u64,
    },
    // Existing named external boundaries, not an installed byte ceiling.
    // Constructor service ownership and once-per-thread retention stay opaque.
    EntropyBoundaries(Box<ThreadRetainedStorage>),
    Sum(Vec<Self>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ReachedStorageEffect {
    owner: String,
    marker: String,
    site: Site,
    primitive: operations::Primitive,
    callee: String,
    effect: storage::PrimitiveStorageEffect,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum EntropyStorageConstructor {
    Generated {
        owner: String,
        marker: String,
        site: Site,
        program: String,
    },
    Hostname {
        owner: String,
        marker: String,
        site: Site,
        constructor: operations::source_syntax::OriginalCall,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ThreadRetainedStorage {
    slot: &'static str,
    constructor_service_slot: &'static str,
    constructors: Vec<EntropyStorageConstructor>,
    // A single per-thread target operand, not multiplied by construction count.
    target_bytes: Option<u64>,
}

#[derive(Debug, Eq, PartialEq)]
struct SymbolicStorageParts {
    // An existing-owner covered-by relation, NOT a numeric post-mutation
    // footprint derived from the old scoped_nodes expression.
    existing_request_owner: type_support::CallerBorrowedStorageOperands,
    // Schema's accounted contribution, NOT the whole auction's live heap.
    expression: SymbolicStorageExpression,
    primitives: Vec<ReachedStorageEffect>,
    helper_effects: operations::WorkLedger,
    coordinator: work::CoordinatorProjection,
    coordinator_effects: Vec<CoordinatorStorageSite>,
    scalar_exclusion: ScalarStorageExclusion,
    catalogue_owners: BTreeMap<String, String>,
    expiry: StackExpiryBinding,
    format_paths: Vec<GeneratedFormatStackPath>,
    entropy: ThreadRetainedStorage,
    // Later mixed writers/replacement generations keep their own owner. The
    // existing transfer is not another schema allocation or a final release.
    external_reporting_handoff: Vec<CallerStorageProtocol>,
    default_release: type_support::DefaultReleaseStorage,
}

struct SymbolicStorageInputs<'a> {
    schedules: &'a [GeneratedStorageSchedule],
    caller: &'a Result<CallerStorageSourceComposition, Refusal>,
    coordinator: &'a Result<CoordinatorScalarStorage, Refusal>,
    coordinator_work: &'a Result<CoordinatorSourceWork, Refusal>,
    stack_source: &'a Result<StructuralStackSourceComposition, Refusal>,
    formats: &'a Result<FormatStackSourceComposition, Refusal>,
    helper_effects: &'a Result<operations::WorkLedger, Refusal>,
    proof: &'a StorageProofInputs,
    binding: &'a Value,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct StructuralStackOwnerSource {
    owner: String,
    marker: String,
    roots: [usize; 2],
    generated_roots: Vec<usize>,
    function_frames: Vec<usize>,
    generated_call_edges: Vec<stack::SourceStackCallEdge>,
    generated_active_paths: Vec<stack::SourceStackActivePath>,
    composed_paths: Vec<GeneratedStackSourcePath>,
    target_frames_unavailable: bool,
    cache_initializers: usize,
    partial_cleanup_paths: usize,
    unwind_cleanup_paths: usize,
    // Each exact source boundary becomes one required #72-#75 whole-operation
    // stack slot; target bytes and receipts are deliberately not included.
    source_dependency_boundaries: Vec<stack::SourceDependencyStackBoundary>,
    cleanup_join: GeneratedCleanupStackJoin,
    cleanup_stack_paths: Vec<GeneratedCleanupStackPath>,
    dispatch_owner: String,
    dispatch_marker: String,
    dispatch_function: String,
    dispatch_roots: [usize; 2],
    dispatch_forwarding_call: operations::source_syntax::OriginalCall,
    dispatch_root_calls: [operations::source_syntax::OriginalCall; 2],
    dispatch_frame_unavailable: bool,
    dispatch_release_roster: Vec<(String, String)>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct GeneratedStackSourcePath {
    caller_function: String,
    caller_admission_call: operations::source_syntax::OriginalCall,
    coordinator_frames: Vec<&'static str>,
    source_prefix: Vec<StackSourceFrame>,
    coordinator_budget_call: operations::source_syntax::OriginalCall,
    budget_validation_call: operations::source_syntax::OriginalCall,
    coordinator_dispatch_call: operations::source_syntax::OriginalCall,
    dispatcher: String,
    dispatch_call: operations::source_syntax::OriginalCall,
    generated_root: usize,
    generated_path: stack::SourceStackActivePath,
}

#[derive(Clone, Copy)]
struct GeneratedStackPathContext<'a> {
    coordinator: &'a stack::CoordinatorStackData,
    caller_prefix: &'a [StackSourceFrame],
    validation_prefix: &'a [StackSourceFrame],
    caller_admission_calls: &'a [(String, operations::source_syntax::OriginalCall)],
    coordinator_budget_call: &'a operations::source_syntax::OriginalCall,
    budget_validation_call: &'a operations::source_syntax::OriginalCall,
    coordinator_dispatch_call: &'a operations::source_syntax::OriginalCall,
}

#[derive(Clone, Debug, Eq, PartialEq)]
// Partial source handoff: outer caller/helper cleanup paths are still open.
// Unknown target bytes do not prevent eventual symbolic common completion.
struct StructuralStackSourceComposition {
    owners: Vec<StructuralStackOwnerSource>,
    input_stack: stack::InputStackData,
    input_formula: stack::InputSymbolicFormula,
    input_coordinator_frames: Vec<&'static str>,
    input_function_frames: Vec<&'static str>,
    // Source identities map one-to-one to required #72-#75 target slots.
    input_dependency_stack_slots: Vec<stack::InputDependencyStackSlot>,
    input_target_bytes_unavailable: bool,
    coordinator_stack: stack::CoordinatorStackData,
    coordinator_calls: Vec<(String, Vec<operations::source_syntax::OriginalCall>)>,
    coordinator_input_call: operations::source_syntax::OriginalCall,
    coordinator_budget_call: operations::source_syntax::OriginalCall,
    budget_validation_call: operations::source_syntax::OriginalCall,
    coordinator_dispatch_call: operations::source_syntax::OriginalCall,
    caller_admission_calls: Vec<(String, operations::source_syntax::OriginalCall)>,
    validation_callback_roots: Vec<(String, String, usize)>,
    caller_functions: Vec<String>,
    caller_contract: work::CallerContract,
    caller_contract_present: bool,
    caller_stack_source: CallerStackRetention,
    caller_native_prefix: Vec<StackSourceFrame>,
    callback_stack_source: CallbackStackRetention,
    expiry_stack_binding: StackExpiryBinding,
    validation_source_prefix: Vec<StackSourceFrame>,
    input_native_prefix: Vec<StackSourceFrame>,
    unresolved_expiry_bodies: Vec<StackSourceSite>,
    generated_cleanup_uncovered: Vec<(String, String, StackOperationSite)>,
    unexpanded_own_helpers: Vec<(String, String, StackOperationSite)>,
}

struct CallerStackJoinSource {
    contract: work::CallerContract,
    retention: CallerStackRetention,
    calls: Vec<(String, operations::source_syntax::OriginalCall)>,
    prefix: Vec<StackSourceFrame>,
}

fn derive_caller_stack_join(
    caller: &work::CallerInspection,
) -> Result<CallerStackJoinSource, Refusal> {
    let contract = caller
        .contract
        .as_ref()
        .map_err(|_error| Refusal::IncompleteSource)?
        .clone();
    let retention = retain_caller_stack(&contract)?;
    check_caller_requirement_coverage(&retention)?;
    let mut calls = caller
        .functions
        .iter()
        .flat_map(|(function, rows)| {
            rows.iter()
                .filter(|call| call.callee == "validate_native_parameters")
                .map(|call| (function.clone(), call.clone()))
        })
        .collect::<Vec<_>>();
    calls.sort_by(|left, right| (&left.0, left.1.ordinal).cmp(&(&right.0, right.1.ordinal)));
    let prefix = derive_caller_native_prefix(&retention, &calls)?;
    Ok(CallerStackJoinSource {
        contract,
        retention,
        calls,
        prefix,
    })
}

fn unresolved_expiry_source_sites(paths: &[StackSourcePath]) -> Vec<StackSourceSite> {
    let mut sites = paths
        .iter()
        .flat_map(|path| &path.active)
        .filter_map(|frame| {
            if let StackSourceFrame::RequiredCallerExpiry {
                invocation,
                body: None,
                ..
            } = frame
            {
                Some(invocation.clone())
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    sites.dedup();
    sites
}

fn uncovered_generated_cleanup(
    owners: &[StructuralStackOwnerSource],
) -> Vec<(String, String, StackOperationSite)> {
    owners
        .iter()
        .flat_map(|owner| {
            owner
                .generated_active_paths
                .iter()
                .flat_map(|path| &path.duties)
                .filter(|duty| {
                    matches!(&duty.kind, stack::SourceStackDutyKind::Cleanup)
                        && !generated_cleanup_site_is_covered(owner, &duty.site)
                })
                .map(|duty| (owner.owner.clone(), owner.marker.clone(), duty.site.clone()))
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

type AdmissionBefore = Vec<(
    operations::source_syntax::OriginalCall,
    operations::source_syntax::OriginalCall,
)>;

#[derive(Clone, Debug, Eq, PartialEq)]
struct AdmissionBoundCall {
    source: operations::source_syntax::OriginalCall,
    expression: operations::source_syntax::Ast<syn::Expr>,
    parent: Option<usize>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum AdmissionOwnFrame {
    Accessor {
        source: work::SourceAnchor,
        signature: operations::source_syntax::Ast<syn::Signature>,
        body: operations::source_syntax::Ast<syn::Block>,
    },
    Native(operations::source_syntax::Ast<syn::ItemFn>),
    Forwarder(operations::source_syntax::Ast<syn::ItemFn>),
    Generated(operations::source_syntax::Ast<syn::ItemFn>),
    DerivedKey {
        declaration: operations::source_syntax::Ast<syn::ItemStruct>,
        operation: &'static str,
        key: type_support::Id,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum AdmissionOperation {
    BoxStrBorrow,
    BoxStrClone,
    BoxStrCompare,
    ReportingEntry,
    EntryDefault,
    BorrowedAccessor,
    LiteralMatch,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum AdmissionOperationSource {
    Call(operations::source_syntax::OriginalCall),
    KeyField(operations::source_syntax::Ast<syn::ItemStruct>),
    CatalogueBody(operations::source_syntax::Ast<syn::ItemFn>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct AdmissionTargetSlot {
    operation: AdmissionOperation,
    source: AdmissionOperationSource,
    // The original owned/borrowed operands of the existing A1 or C/I
    // whole-operation requirement, not a new target price or helper.
    key: type_support::Id,
    caps: FullRequestStackCaps,
    exits: [&'static str; 3],
    target_bytes: Option<u64>,
    target_binding: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct AdmissionNativeSource {
    entry: operations::source_syntax::OriginalCall,
    function: operations::source_syntax::Ast<syn::ItemFn>,
    calls: Vec<operations::source_syntax::OriginalCall>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct AdmissionStackSource {
    caller: work::CallerAdmissionSource,
    native: Vec<AdmissionNativeSource>,
    catalogue: CatalogueStorageSource,
    key: type_support::Id,
    caps: FullRequestStackCaps,
    native_prefix: Vec<StackSourceFrame>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct AdmissionStackPath {
    entry: operations::source_syntax::OriginalCall,
    at: operations::source_syntax::OriginalCall,
    phase: &'static str,
    // These are candidate normal/error/unwind envelopes, not three releases.
    exit: &'static str,
    expression: StructuralStackExpression,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct AdmissionStackData {
    source: AdmissionStackSource,
    paths: Vec<AdmissionStackPath>,
    // Proper receiver/argument evaluations have returned before the callee.
    before: AdmissionBefore,
}

// Source default-drop nesting only. This is independent of how many values
// retire or when the outer caller releases its final owner.
#[derive(Clone, Debug, Eq, PartialEq)]
struct NominalStackSource {
    roots: Vec<type_support::Id>,
    nodes: BTreeMap<type_support::Id, NominalStackNode>,
    last_release: type_support::LastRelease,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NominalStackNode {
    source: type_support::NominalRule,
    target_bytes: Option<u64>,
    branches: Vec<NominalStackBranch>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NominalStackBranch {
    // Struct fields are serial alternatives. Enum payloads retain their
    // original tag; no path combines two variants or two serial field drops.
    variant: Option<String>,
    fields: Vec<(String, NominalStackRule)>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum NominalStackRule {
    InlineScalar,
    Own(type_support::Id),
    Dependency {
        slot: NominalStackTargetSlot,
        children: Vec<NominalStackChild>,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NominalStackChild {
    member: &'static str,
    // Owned child recipe operands for the whole-operation target contract.
    // Dependency-internal recursion, order and frame multiplicity are not derived.
    rule: NominalStackRule,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NominalStackTargetSlot {
    source_rule: type_support::Rule,
    operation: &'static str,
    exits: [&'static str; 3],
    target_bytes: Option<u64>,
    target_binding: Option<String>,
}

fn nominal_stack_slot(
    source: &type_support::Rule,
    operation: &'static str,
    children: Vec<NominalStackChild>,
) -> NominalStackRule {
    NominalStackRule::Dependency {
        slot: NominalStackTargetSlot {
            source_rule: source.clone(),
            operation,
            exits: ["normal", "returned_error", "unwind"],
            target_bytes: None,
            target_binding: None,
        },
        children,
    }
}

fn nominal_stack_rule(source: &type_support::Rule) -> NominalStackRule {
    use type_support::Rule;

    match source {
        Rule::Scalar => NominalStackRule::InlineScalar,
        Rule::Own(id) => NominalStackRule::Own(id.clone()),
        Rule::String => nominal_stack_slot(source, "String whole-drop operation", Vec::new()),
        Rule::RawString => nominal_stack_slot(
            source,
            "boxed str/RawValue whole-drop operation",
            Vec::new(),
        ),
        Rule::Value => {
            nominal_stack_slot(source, "serde_json::Value whole-drop operation", Vec::new())
        }
        Rule::Number => nominal_stack_slot(
            source,
            "serde_json::Number whole-drop operation",
            Vec::new(),
        ),
        Rule::Option(payload) => nominal_stack_slot(
            source,
            "Option whole-drop operation",
            vec![NominalStackChild {
                member: "Some",
                rule: nominal_stack_rule(payload),
            }],
        ),
        Rule::Vector(element) => nominal_stack_slot(
            source,
            "Vec whole-drop operation",
            vec![NominalStackChild {
                member: "element",
                rule: nominal_stack_rule(element),
            }],
        ),
        Rule::SizedBox(pointee) => nominal_stack_slot(
            source,
            "Box whole-drop operation",
            vec![NominalStackChild {
                member: "pointee",
                rule: nominal_stack_rule(pointee),
            }],
        ),
        Rule::TreeMap { key, value } => nominal_stack_slot(
            source,
            "BTreeMap whole-drop operation",
            vec![
                NominalStackChild {
                    member: "key",
                    rule: nominal_stack_rule(key),
                },
                NominalStackChild {
                    member: "value",
                    rule: nominal_stack_rule(value),
                },
            ],
        ),
    }
}

fn nominal_stack_branches(source: &type_support::NominalRule) -> Vec<NominalStackBranch> {
    use type_support::NominalRule;

    match source {
        NominalRule::Struct(fields) => vec![NominalStackBranch {
            variant: None,
            fields: fields
                .iter()
                .map(|(field, rule)| (field.clone(), nominal_stack_rule(rule)))
                .collect(),
        }],
        NominalRule::ScalarEnum => Vec::new(),
        NominalRule::FixedPayloadEnum(variants) => variants
            .iter()
            .map(|variant| NominalStackBranch {
                variant: Some(variant.name().to_owned()),
                fields: variant
                    .fields()
                    .iter()
                    .map(|(field, _ty, rule)| (field.clone(), nominal_stack_rule(rule)))
                    .collect(),
            })
            .collect(),
        NominalRule::JsonField { payload } => vec![
            NominalStackBranch {
                variant: Some("Missing".to_owned()),
                fields: Vec::new(),
            },
            NominalStackBranch {
                variant: Some("Null".to_owned()),
                fields: Vec::new(),
            },
            NominalStackBranch {
                variant: Some("Value".to_owned()),
                fields: vec![("0".to_owned(), nominal_stack_rule(payload))],
            },
        ],
    }
}

fn retain_nominal_stack_source(
    paired: &type_support::NormalRetirement<'_>,
) -> Result<NominalStackSource, Refusal> {
    let nodes = paired
        .nodes()
        .iter()
        .map(|(id, source)| {
            (
                id.clone(),
                NominalStackNode {
                    source: source.clone(),
                    target_bytes: None,
                    branches: nominal_stack_branches(source),
                },
            )
        })
        .collect();
    let retained = NominalStackSource {
        roots: paired.roots().to_vec(),
        nodes,
        last_release: paired.last_release(),
    };
    check_nominal_stack_source(&retained)?;
    Ok(retained)
}

fn nominal_stack_child_ids(rule: &NominalStackRule, ids: &mut BTreeSet<type_support::Id>) {
    match rule {
        NominalStackRule::InlineScalar => {}
        NominalStackRule::Own(id) => {
            ids.insert(id.clone());
        }
        NominalStackRule::Dependency { children, .. } => {
            for child in children {
                nominal_stack_child_ids(&child.rule, ids);
            }
        }
    }
}

fn check_nominal_stack_node(
    id: &type_support::Id,
    source: &NominalStackSource,
    active: &mut BTreeSet<type_support::Id>,
    visited: &mut BTreeSet<type_support::Id>,
) -> Result<(), Refusal> {
    if active.contains(id) {
        return Err(Refusal::IncompleteSource);
    }
    if visited.contains(id) {
        return Ok(());
    }
    let node = source.nodes.get(id).ok_or(Refusal::IncompleteSource)?;
    if node.target_bytes.is_some() || node.branches != nominal_stack_branches(&node.source) {
        return Err(Refusal::IncompleteSource);
    }
    active.insert(id.clone());
    let mut children = BTreeSet::new();
    for branch in &node.branches {
        let mut fields = BTreeSet::new();
        for (field, rule) in &branch.fields {
            if !fields.insert(field) {
                return Err(Refusal::IncompleteSource);
            }
            nominal_stack_child_ids(rule, &mut children);
        }
    }
    for child in children {
        check_nominal_stack_node(&child, source, active, visited)?;
    }
    active.remove(id);
    visited.insert(id.clone());
    Ok(())
}

fn check_nominal_stack_source(source: &NominalStackSource) -> Result<(), Refusal> {
    let unique_roots = source.roots.iter().collect::<BTreeSet<_>>();
    if source.roots.is_empty() || unique_roots.len() != source.roots.len() {
        return Err(Refusal::IncompleteSource);
    }
    let mut active = BTreeSet::new();
    let mut visited = BTreeSet::new();
    for root in &source.roots {
        check_nominal_stack_node(root, source, &mut active, &mut visited)?;
    }
    if !visited.iter().eq(source.nodes.keys()) {
        return Err(Refusal::IncompleteSource);
    }
    Ok(())
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct FullRequestStackCaps {
    request: type_support::Id,
    // Checked pre-mutation root expressions, not schema-parameter S1/S2 caps.
    // After privacy, only Imp inherits N/depth through RejectedImpStackCap;
    // the possibly enlarged full request has no such bound here.
    nodes: work::CapExpression,
    // Every JSON container level contains a node. This conservative depth
    // operand is the same checked full-request node cap, not a new limit.
    depth: work::CapExpression,
    impressions: work::CapExpression,
    key_bytes: work::CallerKeyBytes,
    request_limits: Vec<work::SourceAnchor>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CallerNominalCleanupPath {
    phase: &'static str,
    source: StackSourcePath,
    owner: type_support::Id,
    requirement: StackSourceRequirement,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CallerScalarCleanup {
    source: operations::source_syntax::Ast<syn::ItemEnum>,
    path: StackSourcePath,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NominalCallerStackBinding {
    role: work::SourceRole,
    function: &'static str,
    signature: operations::source_syntax::Ast<syn::Signature>,
    local: &'static str,
    canonical: &'static str,
    root: type_support::Id,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CallerNominalStackSource {
    request: NominalCallerStackBinding,
    report: NominalCallerStackBinding,
    admission: NominalCallerStackBinding,
    rejected_impression: type_support::Id,
    reporting_key: type_support::Id,
    // Actual retained caller requirements; these are not last-release claims.
    caps: FullRequestStackCaps,
    paths: Vec<CallerNominalCleanupPath>,
    predicate: CallerScalarCleanup,
    // Existing paired ownership protocols; no storage-coverage grant follows.
    storage_source: work::CallerStorageSource,
    protocols: Vec<CallerStorageProtocol>,
}

fn retain_caller_nominal_binding(
    caller: &work::CallerInspection,
    source: &NominalStackSource,
    function: &'static str,
    local: &'static str,
) -> Result<NominalCallerStackBinding, Refusal> {
    let signatures = caller
        .checked_signatures()
        .map_err(|_error| Refusal::IncompleteSource)?;
    let mut selected = signatures.iter().filter(|signature| {
        signature.source().context_source() == Some((work::SourceRole::ExchangeSchema, function))
    });
    let signature = selected.next().ok_or(Refusal::IncompleteSource)?;
    if selected.next().is_some() {
        return Err(Refusal::IncompleteSource);
    }
    let canonical = signature
        .canonical_import(local)
        .map_err(|_error| Refusal::IncompleteSource)?;
    let (module, name) = canonical
        .rsplit_once("::")
        .ok_or(Refusal::IncompleteSource)?;
    let mut roots = source
        .roots
        .iter()
        .filter(|id| id.module == module && id.name == name && id.arguments.is_empty());
    let root = roots.next().ok_or(Refusal::IncompleteSource)?;
    if roots.next().is_some() {
        return Err(Refusal::IncompleteSource);
    }
    Ok(NominalCallerStackBinding {
        role: work::SourceRole::ExchangeSchema,
        function,
        signature: signature.signature().clone().into(),
        local,
        canonical,
        root: root.clone(),
    })
}

fn mutable_nominal_parameter(signature: &syn::Signature, parameter: &str, nominal: &str) -> bool {
    let mut parameters = signature.inputs.iter().filter(|argument| {
        matches!(argument, syn::FnArg::Typed(typed_argument)
            if matches!(typed_argument.pat.as_ref(), syn::Pat::Ident(binding)
                if binding.ident == parameter && binding.subpat.is_none()))
    });
    let Some(syn::FnArg::Typed(argument)) = parameters.next() else {
        return false;
    };
    parameters.next().is_none()
        && matches!(argument.ty.as_ref(), syn::Type::Reference(reference)
        if reference.mutability.is_some() && matches!(reference.elem.as_ref(), syn::Type::Path(path)
            if path.qself.is_none() && path.path.is_ident(nominal)))
}

fn nominal_stack_field<'a>(
    source: &'a NominalStackSource,
    id: &type_support::Id,
    field: &str,
) -> Result<&'a type_support::Rule, Refusal> {
    let node = source.nodes.get(id).ok_or(Refusal::IncompleteSource)?;
    let type_support::NominalRule::Struct(fields) = &node.source else {
        return Err(Refusal::IncompleteSource);
    };
    let mut selected = fields.iter().filter(|(name, _)| name == field);
    let (_, rule) = selected.next().ok_or(Refusal::IncompleteSource)?;
    if selected.next().is_some() {
        return Err(Refusal::IncompleteSource);
    }
    Ok(rule)
}

fn caller_nominal_requirement(
    source: &CallerStackRetention,
    function: &str,
    phase: &str,
) -> Result<StackSourceRequirement, Refusal> {
    let mut selected = source.requirements.iter().filter(|slot| {
        slot.site.role == work::SourceRole::ExchangeSchema
            && slot.site.function == function
            && slot.phase == phase
    });
    let requirement = selected.next().ok_or(Refusal::IncompleteSource)?;
    if selected.next().is_some() {
        return Err(Refusal::IncompleteSource);
    }
    checked_stack_requirement(requirement.clone())
}

fn retain_caller_nominal_stack_source(
    caller: &work::CallerInspection,
    source: &NominalStackSource,
    outer: &StructuralStackSourceComposition,
    ownership: &type_support::CallerStorageClosure<'_>,
    definitions: &[(work::SourceRole, syn::Item)],
) -> Result<CallerNominalStackSource, Refusal> {
    let request = retain_caller_nominal_binding(caller, source, "retain_valid", "BidRequest")?;
    let report = retain_caller_nominal_binding(caller, source, "error", "ErrorEntry")?;
    let admission = retain_caller_nominal_binding(caller, source, "admit", "PerBidderRequest")?;
    if !mutable_nominal_parameter(&request.signature, "request", "BidRequest")
        || !mutable_nominal_parameter(&admission.signature, "pbr", "PerBidderRequest")
        || !matches!(&report.signature.output, syn::ReturnType::Type(_, ty)
            if matches!(ty.as_ref(), syn::Type::Path(path)
                if path.qself.is_none() && path.path.is_ident("ErrorEntry")))
    {
        return Err(Refusal::IncompleteSource);
    }
    let type_support::Rule::Own(admitted_request) =
        nominal_stack_field(source, &admission.root, "request")?
    else {
        return Err(Refusal::IncompleteSource);
    };
    if *admitted_request != request.root {
        return Err(Refusal::IncompleteSource);
    }
    let type_support::Rule::Vector(element) = nominal_stack_field(source, &request.root, "imp")?
    else {
        return Err(Refusal::IncompleteSource);
    };
    let type_support::Rule::Own(impression) = element.as_ref() else {
        return Err(Refusal::IncompleteSource);
    };
    if !source.nodes.contains_key(impression) {
        return Err(Refusal::IncompleteSource);
    }
    let fields = ownership.fields();
    if fields.request().id() != &request.root
        || fields.report().id() != &report.root
        || fields.scoped().id() != &admission.root
        || fields.impression().id() != impression
    {
        return Err(Refusal::IncompleteSource);
    }
    let storage_source = ownership.source().clone();
    let caps = FullRequestStackCaps {
        request: request.root.clone(),
        nodes: storage_source.scoped_nodes().clone(),
        depth: storage_source.scoped_nodes().clone(),
        impressions: storage_source.impressions().clone(),
        key_bytes: storage_source.key_bytes().clone(),
        request_limits: storage_source.request_limits().to_vec(),
    };
    let protocols = ownership
        .protocols()
        .iter()
        .map(|protocol| CallerStorageProtocol {
            source: protocol.source().clone(),
            owners: protocol
                .owners()
                .iter()
                .map(|owner| owner.id().clone())
                .collect(),
            effect: protocol.effect(),
        })
        .collect();
    let paths = caller_nominal_cleanup_paths(&outer.caller_stack_source, impression, &report.root)?;
    let predicate = retain_predicate_scalar_cleanup(&outer.caller_stack_source, definitions)?;
    Ok(CallerNominalStackSource {
        rejected_impression: impression.clone(),
        reporting_key: fields.key().id().clone(),
        request,
        report,
        admission,
        caps,
        paths,
        predicate,
        storage_source,
        protocols,
    })
}

fn retain_nominal_cleanup_path(
    caller: &CallerStackRetention,
    function: &str,
    phase: &'static str,
    owner: &type_support::Id,
) -> Result<CallerNominalCleanupPath, Refusal> {
    let requirement = caller_nominal_requirement(caller, function, phase)?;
    let mut paths = caller.paths.iter().filter(|path| {
        path.site == requirement.site
            && matches!(path.active.last(), Some(StackSourceFrame::Operation(slot)) if *slot == requirement)
    });
    let path = paths.next().ok_or(Refusal::IncompleteSource)?;
    if paths.next().is_some()
        || !matches!(path.active.last(), Some(StackSourceFrame::Operation(slot)) if *slot == requirement)
    {
        return Err(Refusal::IncompleteSource);
    }
    Ok(CallerNominalCleanupPath {
        phase,
        source: path.clone(),
        owner: owner.clone(),
        requirement,
    })
}

fn retain_predicate_scalar_cleanup(
    caller: &CallerStackRetention,
    definitions: &[(work::SourceRole, syn::Item)],
) -> Result<CallerScalarCleanup, Refusal> {
    let mut enums = definitions.iter().filter_map(|(role, item)| {
        if *role == work::SourceRole::Native
            && let syn::Item::Enum(source) = item
            && source.ident == "NativeSchemaError"
        {
            Some(source)
        } else {
            None
        }
    });
    let source = enums.next().ok_or(Refusal::IncompleteSource)?;
    // The existing Native profile checks the complete declaration, including
    // Copy. No payload field or custom drop can hide an owned child here.
    if enums.next().is_some()
        || source
            .variants
            .iter()
            .any(|variant| !variant.fields.is_empty())
    {
        return Err(Refusal::IncompleteSource);
    }
    let slot = caller_nominal_requirement(caller, "retain_valid", "predicate cleanup")?;
    let mut paths = caller
        .paths
        .iter()
        .filter(|path| path.phase == Some("predicate cleanup") && path.site == slot.site);
    let path = paths.next().ok_or(Refusal::IncompleteSource)?;
    if paths.next().is_some()
        || !matches!(path.active.last(), Some(StackSourceFrame::Operation(requirement)) if *requirement == slot)
    {
        return Err(Refusal::IncompleteSource);
    }
    Ok(CallerScalarCleanup {
        source: source.clone().into(),
        path: path.clone(),
    })
}

fn caller_nominal_cleanup_paths(
    caller: &CallerStackRetention,
    impression: &type_support::Id,
    error_entry: &type_support::Id,
) -> Result<Vec<CallerNominalCleanupPath>, Refusal> {
    [
        ("retain_valid", "rejected impression cleanup", impression),
        ("retain_valid", "report transfer", error_entry),
        ("retain_valid", "report cleanup", error_entry),
        ("admit", "unavailable transfer", error_entry),
        ("admit", "unavailable report cleanup", error_entry),
    ]
    .into_iter()
    .map(|(function, phase, owner)| retain_nominal_cleanup_path(caller, function, phase, owner))
    .collect()
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CompleteGeneratedStackPath {
    owner: String,
    marker: String,
    source: GeneratedStackSourcePath,
    duties: Vec<CompleteGeneratedStackDuty>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum CompleteGeneratedStackDuty {
    Dependency {
        source: stack::SourceDependencyStackBoundary,
        exits: [&'static str; 3],
        target_bytes: Option<u64>,
        target_binding: Option<String>,
    },
    OwnFormat {
        site: Site,
        function: stack::FormatFunction,
    },
    Cleanup(GeneratedCleanupSiteCoverage),
}

// A conservative sum of these real source paths and recipes is a symbolic
// upper bound. Only Input's existing D+1 term repeats a runtime recursive frame.
// No target bytes, cleanup population or final-release timing is invented.
#[derive(Clone, Debug, Eq, PartialEq)]
struct StructuralStackSourceOperands {
    entry: StackSourceSite,
    caller_paths: Vec<StackSourcePath>,
    caller_contract: work::CallerContract,
    coordinator_paths: Vec<StackSourcePath>,
    budget_body: operations::source_syntax::Ast<syn::Block>,
    generated_paths: Vec<CompleteGeneratedStackPath>,
    generated_cleanup: Vec<(String, String, GeneratedCleanupStackPath)>,
    generated_cleanup_required: Vec<(String, String, GeneratedCleanupTargetSlot)>,
    formats: Vec<GeneratedFormatStackPath>,
    readiness: BTreeMap<(String, String), stack::GeneratedReadinessSource>,
    input_formula: stack::InputSymbolicFormula,
    input_prefix: Vec<StackSourceFrame>,
    expiry: StackExpiryBinding,
    nominal: NominalStackSource,
    caller_nominal: CallerNominalStackSource,
    admission: AdmissionStackData,
    format_source: stack::FormatStackData,
}

#[derive(Debug, Eq, PartialEq)]
struct StructuralStackSourceClosure {
    source: StructuralStackSourceOperands,
    expression: StructuralStackExpression,
    // The caller's checked N precedes &mut scrub/projection helpers. The
    // expression is only a candidate bound until this separate source join.
    post_scrub_imp_cap: Result<RejectedImpStackCap, Refusal>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum StructuralStackExpression {
    // Addition is deliberately conservative for serial/alternative paths.
    Sum(Vec<Self>),
    Frame(StructuralStackFrameSlot),
    Dependency {
        source: Box<StructuralStackDependency>,
        // Explicit own-child stack operands, never hidden in an opaque slot.
        children: Vec<Self>,
    },
    // Own no-Drop cleanup is expanded here, never an opaque target slot.
    CallerCleanup {
        source: StackSourceRequirement,
        owner: CallerCleanupOwner,
        body: Vec<Self>,
    },
    Input(stack::InputSymbolicFormula),
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum CallerCleanupOwner {
    Nominal(type_support::Id),
    Predicate(operations::source_syntax::Ast<syn::ItemEnum>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct StructuralStackFrameSlot {
    source: StructuralStackFrameSource,
    target_bytes: Option<u64>,
    target_binding: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum StructuralStackFrameSource {
    Admission(Box<AdmissionOwnFrame>),
    Caller(StackSourceFrame),
    Generated {
        owner: String,
        marker: String,
        frame: stack::SourceStackFrame,
    },
    GeneratedDrop {
        owner: String,
        marker: String,
        aggregate: String,
    },
    Format(stack::FormatFrame),
    Nominal(type_support::Id),
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum StructuralStackDependency {
    DispatcherLiteralMatch {
        source: DispatcherLiteralStackSlot,
        exits: [&'static str; 3],
        target_bytes: Option<u64>,
        target_binding: Option<String>,
    },
    Admission(Box<AdmissionTargetSlot>),
    Caller(StackSourceRequirement),
    Generated {
        owner: String,
        marker: String,
        source: stack::SourceDependencyStackBoundary,
        exits: [&'static str; 3],
        target_bytes: Option<u64>,
        target_binding: Option<String>,
    },
    GeneratedCleanup {
        owner: String,
        marker: String,
        slot: GeneratedCleanupTargetSlot,
    },
    Format(stack::FormatSlot),
    Nominal {
        owner: type_support::Id,
        field: Vec<String>,
        slot: NominalStackTargetSlot,
        caps: FullRequestStackCaps,
    },
}

fn complete_generated_dependency(
    owner: &StructuralStackOwnerSource,
    site: &Site,
    operation: &stack::SourceDependencyOperation,
) -> Result<CompleteGeneratedStackDuty, Refusal> {
    let mut selected = owner
        .source_dependency_boundaries
        .iter()
        .filter(|boundary| {
            boundary.site == *site
                && boundary.phase == stack::SourceDependencyPhase::Operation
                && boundary.operation == *operation
        });
    let boundary = selected.next().ok_or(Refusal::IncompleteSource)?;
    if selected.next().is_some() {
        return Err(Refusal::IncompleteSource);
    }
    Ok(CompleteGeneratedStackDuty::Dependency {
        source: boundary.clone(),
        exits: ["normal", "returned_error", "unwind"],
        target_bytes: None,
        target_binding: None,
    })
}

fn complete_generated_duty(
    owner: &StructuralStackOwnerSource,
    site: &Site,
    kind: &stack::SourceStackDutyKind,
    formats: &FormatStackSourceComposition,
) -> Result<CompleteGeneratedStackDuty, Refusal> {
    use stack::{SourceDependencyOperation, SourceStackDutyKind};

    match kind {
        SourceStackDutyKind::Primitive { primitive, callee } => {
            if let Some(function) = generated_format_function(kind)? {
                if !formats.covered_sites.contains(&(
                    owner.owner.clone(),
                    owner.marker.clone(),
                    site.clone(),
                )) {
                    return Err(Refusal::IncompleteSource);
                }
                return Ok(CompleteGeneratedStackDuty::OwnFormat {
                    site: site.clone(),
                    function,
                });
            }
            complete_generated_dependency(
                owner,
                site,
                &SourceDependencyOperation::Primitive {
                    primitive: *primitive,
                    callee: callee.clone(),
                },
            )
        }
        SourceStackDutyKind::Service(binding) => complete_generated_dependency(
            owner,
            site,
            &SourceDependencyOperation::Service(binding.clone()),
        ),
        SourceStackDutyKind::CacheDrop { field, program } => complete_generated_dependency(
            owner,
            site,
            &SourceDependencyOperation::CacheDrop {
                field: field.clone(),
                program: program.clone(),
            },
        ),
        SourceStackDutyKind::Cleanup => {
            let mut selected = owner
                .cleanup_join
                .source_sites
                .iter()
                .filter(|coverage| coverage.source.site() == site);
            let coverage = selected.next().ok_or(Refusal::IncompleteSource)?;
            if selected.next().is_some()
                || coverage.disposition == GeneratedCleanupDisposition::Uncovered
            {
                return Err(Refusal::IncompleteSource);
            }
            Ok(CompleteGeneratedStackDuty::Cleanup(coverage.clone()))
        }
    }
}

fn complete_generated_stack_paths(
    outer: &StructuralStackSourceComposition,
    formats: &FormatStackSourceComposition,
) -> Result<Vec<CompleteGeneratedStackPath>, Refusal> {
    let mut paths = Vec::new();
    for owner in &outer.owners {
        for source in &owner.composed_paths {
            let duties = source
                .generated_path
                .duties
                .iter()
                .map(|duty| complete_generated_duty(owner, &duty.site, &duty.kind, formats))
                .collect::<Result<Vec<_>, _>>()?;
            paths.push(CompleteGeneratedStackPath {
                owner: owner.owner.clone(),
                marker: owner.marker.clone(),
                source: source.clone(),
                duties,
            });
        }
    }
    Ok(paths)
}

fn complete_coordinator_stack_paths(
    outer: &StructuralStackSourceComposition,
) -> Vec<StackSourcePath> {
    outer
        .callback_stack_source
        .paths
        .iter()
        .map(|source| {
            let mut path = source.clone();
            let mut active = outer.caller_native_prefix.clone();
            active.extend(path.active);
            path.active = active;
            path
        })
        .collect()
}

fn check_caller_nominal_phase_paths(
    caller: &CallerStackRetention,
    binding: &CallerNominalStackSource,
) -> Result<(), Refusal> {
    let expected =
        caller_nominal_cleanup_paths(caller, &binding.rejected_impression, &binding.report.root)?;
    if expected != binding.paths
        || binding
            .predicate
            .source
            .variants
            .iter()
            .any(|variant| !variant.fields.is_empty())
        || !caller.paths.contains(&binding.predicate.path)
        || binding.predicate.path.phase != Some("predicate cleanup")
    {
        return Err(Refusal::IncompleteSource);
    }
    Ok(())
}

fn check_caller_stack_life_protocols(
    caller: &CallerStackRetention,
    binding: &CallerNominalStackSource,
) -> Result<(), Refusal> {
    use type_support::SchemaLifeEffect;
    use work::SourceLifeRule;

    for protocol in &binding.protocols {
        let (owners, effect) = match &protocol.source {
            SourceLifeRule::VacantReportingEntry { .. } => (
                vec![binding.reporting_key.clone(), binding.report.root.clone()],
                SchemaLifeEffect::VacantEntryAndEagerKey,
            ),
            SourceLifeRule::ErrorTransfer { .. } => (
                vec![binding.report.root.clone()],
                SchemaLifeEffect::PushTransfersOrRetiresItsInitializedArgumentOnUnwind,
            ),
            SourceLifeRule::RetainDriver { .. } => (
                vec![
                    binding.request.root.clone(),
                    binding.rejected_impression.clone(),
                ],
                SchemaLifeEffect::RetainDriverRetiresRejectedImpAndGuardPreservesSuffix,
            ),
            SourceLifeRule::RequestBorrow { .. } => (
                vec![binding.admission.root.clone(), binding.request.root.clone()],
                SchemaLifeEffect::BorrowReturnDoesNotRetireRequest,
            ),
            SourceLifeRule::ScopedRequestOwner { .. } => (
                vec![
                    binding.admission.root.clone(),
                    binding.request.root.clone(),
                    binding.rejected_impression.clone(),
                ],
                SchemaLifeEffect::EnclosingScopedVectorOwnsSchemaUnwind,
            ),
            SourceLifeRule::ReportingHandoff { .. } => (
                vec![binding.reporting_key.clone(), binding.report.root.clone()],
                SchemaLifeEffect::MixedReportingTransferNotRetirement,
            ),
            SourceLifeRule::NativeExpiryBorrow { closure, clock, .. } => {
                if closure.source().context_source()
                    != Some((
                        caller.expiry_closure.role,
                        caller.expiry_closure.function.as_str(),
                    ))
                    || closure.expression() != caller.expiry_closure.expression
                    || clock.source().context_source()
                        != Some((
                            caller.expiry_clock_call.role,
                            caller.expiry_clock_call.function.as_str(),
                        ))
                    || clock.expression() != caller.expiry_clock_call.expression
                {
                    return Err(Refusal::IncompleteSource);
                }
                (
                    Vec::new(),
                    SchemaLifeEffect::ExpiryEnvironmentBorrowsCallerOwners,
                )
            }
        };
        if protocol.owners != owners || protocol.effect != effect {
            return Err(Refusal::IncompleteSource);
        }
    }
    for path in &binding.paths {
        check_caller_phase_life_rule(caller, binding, path)?;
    }
    Ok(())
}

fn check_caller_phase_life_rule(
    caller: &CallerStackRetention,
    binding: &CallerNominalStackSource,
    path: &CallerNominalCleanupPath,
) -> Result<(), Refusal> {
    use work::SourceLifeRule;

    let matches = binding
        .protocols
        .iter()
        .filter(|protocol| match &protocol.source {
            SourceLifeRule::ErrorTransfer {
                message,
                constructor,
                push,
            } => {
                path.owner == binding.report.root
                    && push.source().context_source()
                        == Some((path.source.site.role, path.source.site.function.as_str()))
                    && push.expression() == path.source.site.expression
                    && caller.requirements.iter().any(|slot| {
                        slot.phase == "report message"
                            && message.source().context_source()
                                == Some((slot.site.role, slot.site.function.as_str()))
                            && message.expression() == slot.site.expression
                    })
                    && caller.paths.iter().any(|evaluation| {
                        constructor.source().context_source()
                            == Some((evaluation.site.role, evaluation.site.function.as_str()))
                            && constructor.expression() == evaluation.site.expression
                            && matches!(
                                evaluation.phase,
                                Some("schema error evaluation" | "unavailable error evaluation")
                            )
                    })
            }
            SourceLifeRule::RetainDriver {
                call, cleanup_path, ..
            } => {
                path.owner == binding.rejected_impression
                    && call.source().context_source()
                        == Some((path.source.site.role, path.source.site.function.as_str()))
                    && call.expression() == path.source.site.expression
                    && cleanup_path.phase() == path.phase
                    && cleanup_path.at() == call
            }
            SourceLifeRule::VacantReportingEntry { .. }
            | SourceLifeRule::RequestBorrow { .. }
            | SourceLifeRule::ScopedRequestOwner { .. }
            | SourceLifeRule::ReportingHandoff { .. }
            | SourceLifeRule::NativeExpiryBorrow { .. } => false,
        })
        .count();
    if matches != 1 {
        return Err(Refusal::IncompleteSource);
    }
    Ok(())
}

fn check_complete_generated_stack_operands(
    source: &StructuralStackSourceOperands,
) -> Result<(), Refusal> {
    check_dispatcher_match_slots(source)?;
    for (owner, marker, slot) in &source.generated_cleanup_required {
        if !source
            .generated_cleanup
            .iter()
            .any(|(path_owner, path_marker, path)| {
                owner == path_owner && marker == path_marker && *slot == path.slot
            })
        {
            return Err(Refusal::IncompleteSource);
        }
    }
    for generated in &source.generated_paths {
        if generated.duties.len() != generated.source.generated_path.duties.len() {
            return Err(Refusal::IncompleteSource);
        }
        for duty in &generated.duties {
            match duty {
                CompleteGeneratedStackDuty::OwnFormat { site, function } => {
                    if !source.formats.iter().any(|path| {
                        path.owner == generated.owner
                            && path.marker == generated.marker
                            && path.site == *site
                            && path.function == *function
                            && path.generated_path == generated.source.generated_path
                            && path.source_prefix == generated.source.source_prefix
                    }) {
                        return Err(Refusal::IncompleteSource);
                    }
                }
                CompleteGeneratedStackDuty::Cleanup(coverage) => match &coverage.disposition {
                    GeneratedCleanupDisposition::DependencyDrops(slots) => {
                        for slot in slots {
                            if !source
                                .generated_cleanup
                                .iter()
                                .any(|(owner, marker, path)| {
                                    *owner == generated.owner
                                        && *marker == generated.marker
                                        && path.generated_frames
                                            == generated.source.generated_path.frames
                                        && path.slot == *slot
                                })
                            {
                                return Err(Refusal::IncompleteSource);
                            }
                        }
                    }
                    GeneratedCleanupDisposition::Uncovered => {
                        return Err(Refusal::IncompleteSource);
                    }
                    GeneratedCleanupDisposition::InlineMetadata
                    | GeneratedCleanupDisposition::CacheTransfer => {}
                },
                CompleteGeneratedStackDuty::Dependency {
                    exits,
                    target_bytes,
                    target_binding,
                    ..
                } => {
                    if *exits != ["normal", "returned_error", "unwind"]
                        || target_bytes.is_some()
                        || target_binding.is_some()
                    {
                        return Err(Refusal::IncompleteSource);
                    }
                }
            }
        }
    }
    Ok(())
}

fn check_dispatcher_match_slots(source: &StructuralStackSourceOperands) -> Result<(), Refusal> {
    let expected = source
        .generated_paths
        .iter()
        .map(|path| (path.owner.clone(), path.marker.clone()))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let prefixes = source
        .generated_paths
        .iter()
        .map(|path| &path.source.source_prefix)
        .chain(
            source
                .generated_cleanup
                .iter()
                .map(|(_, _, path)| &path.source_prefix),
        )
        .chain(source.formats.iter().map(|path| &path.source_prefix));
    for prefix in prefixes {
        let mut slots = prefix.iter().filter_map(|frame| match frame {
            StackSourceFrame::DispatcherLiteralMatch(slot) => Some(slot),
            StackSourceFrame::Function { .. }
            | StackSourceFrame::Callback { .. }
            | StackSourceFrame::Operation(_)
            | StackSourceFrame::RequiredCallerExpiry { .. }
            | StackSourceFrame::GeneratedDispatcher { .. } => None,
        });
        let slot = slots.next().ok_or(Refusal::IncompleteSource)?;
        let index = prefix
            .len()
            .checked_sub(2)
            .ok_or(Refusal::IncompleteSource)?;
        if slots.next().is_some()
            || slot.arms != expected
            || prefix.get(index) != Some(&StackSourceFrame::DispatcherLiteralMatch(slot.clone()))
            || !matches!(prefix.last(), Some(StackSourceFrame::GeneratedDispatcher { function })
                if *function == slot.function)
        {
            return Err(Refusal::IncompleteSource);
        }
    }
    Ok(())
}

// The narrow eleven-path caller projection is not an admission-wide stack
// proof. These original setup calls precede both funding refusal and retain.
// Their storage lifecycle labels cannot replace stack/whole-operation paths.
fn check_caller_admission_entry_stack(
    source: &StructuralStackSourceOperands,
    binding: &CallerNominalStackSource,
) -> Result<(), Refusal> {
    check_admission_stack(&source.admission, binding, &source.nominal)
}

fn admission_bound_calls(
    body: &syn::Block,
    original: &[operations::source_syntax::OriginalCall],
) -> Result<Vec<AdmissionBoundCall>, Refusal> {
    use operations::source_syntax::tokens;
    use std::mem;
    use syn::visit_mut::{self, VisitMut};

    struct Calls<'a> {
        original: &'a [operations::source_syntax::OriginalCall],
        bound: Vec<AdmissionBoundCall>,
        parents: Vec<usize>,
        valid: bool,
    }
    impl VisitMut for Calls<'_> {
        fn visit_expr_mut(&mut self, i: &mut syn::Expr) {
            if matches!(i, syn::Expr::Closure(_)) {
                let parents = mem::take(&mut self.parents);
                visit_mut::visit_expr_mut(self, i);
                self.parents = parents;
                return;
            }
            if matches!(i, syn::Expr::Call(_) | syn::Expr::MethodCall(_)) {
                let ordinal = self.bound.len();
                if let Some(source) = self.original.get(ordinal) {
                    let metadata = if let syn::Expr::Call(call) = &*i {
                        source.callee == tokens(&call.func)
                            && source.receiver.is_none()
                            && source.arguments == call.args.iter().map(tokens).collect::<Vec<_>>()
                    } else if let syn::Expr::MethodCall(call) = &*i {
                        call.method == source.callee.as_str()
                            && source.receiver.as_deref() == Some(tokens(&call.receiver).as_str())
                            && source.arguments == call.args.iter().map(tokens).collect::<Vec<_>>()
                    } else {
                        false
                    };
                    self.valid &=
                        metadata && source.ordinal == ordinal && source.expression == tokens(i);
                    self.bound.push(AdmissionBoundCall {
                        source: source.clone(),
                        expression: i.clone().into(),
                        parent: self.parents.last().copied(),
                    });
                } else {
                    self.valid = false;
                }
                self.parents.push(ordinal);
                visit_mut::visit_expr_mut(self, i);
                self.parents.pop();
            } else {
                visit_mut::visit_expr_mut(self, i);
            }
        }
    }
    let mut calls = Calls {
        original,
        bound: Vec::new(),
        parents: Vec::new(),
        valid: true,
    };
    calls.visit_block_mut(&mut body.clone());
    if !calls.valid || calls.bound.len() != original.len() {
        return Err(Refusal::IncompleteSource);
    }
    Ok(calls.bound)
}

fn admission_own_frame(source: AdmissionOwnFrame) -> StructuralStackExpression {
    stack_frame_expression(StructuralStackFrameSource::Admission(Box::new(source)))
}

fn admission_slot(
    source: &AdmissionStackSource,
    operation: AdmissionOperation,
    origin: AdmissionOperationSource,
    children: Vec<StructuralStackExpression>,
) -> StructuralStackExpression {
    StructuralStackExpression::Dependency {
        source: Box::new(StructuralStackDependency::Admission(Box::new(
            AdmissionTargetSlot {
                operation,
                source: origin,
                key: source.key.clone(),
                caps: source.caps.clone(),
                exits: ["normal", "returned_error", "unwind"],
                target_bytes: None,
                target_binding: None,
            },
        ))),
        children,
    }
}

fn admission_key_frame(
    source: &AdmissionStackSource,
    operation: &'static str,
) -> StructuralStackExpression {
    admission_own_frame(AdmissionOwnFrame::DerivedKey {
        declaration: source.caller.key.clone(),
        operation,
        key: source.key.clone(),
    })
}

fn admission_path_exits(
    entry: &operations::source_syntax::OriginalCall,
    at: &operations::source_syntax::OriginalCall,
    phase: &'static str,
    expression: &StructuralStackExpression,
    paths: &mut Vec<AdmissionStackPath>,
) {
    for exit in ["normal", "returned_error", "unwind"] {
        paths.push(AdmissionStackPath {
            entry: entry.clone(),
            at: at.clone(),
            phase,
            exit,
            expression: expression.clone(),
        });
    }
}

fn admission_setup_expression(
    source: &AdmissionStackSource,
    call: &AdmissionBoundCall,
    calls: &[AdmissionBoundCall],
    nominal: &NominalStackSource,
) -> Result<Option<(&'static str, StructuralStackExpression)>, Refusal> {
    let origin = AdmissionOperationSource::Call(call.source.clone());
    let parent = call.parent.and_then(|ordinal| calls.get(ordinal));
    let prefix = if parent
        .is_some_and(|parent_call| parent_call.source.callee == "validate_native_parameters")
    {
        source.native_prefix.clone()
    } else {
        vec![StackSourceFrame::Function {
            role: work::SourceRole::ExchangeSchema,
            function: "admit".to_owned(),
            target_bytes: None,
        }]
    };
    let mut active = vec![caller_stack_expression(&prefix)?];
    let phase = match call.source.callee.as_str() {
        "as_str" => {
            active.push(admission_own_frame(AdmissionOwnFrame::Accessor {
                source: source.caller.accessor_source,
                signature: source.caller.accessor_signature.clone(),
                body: source.caller.accessor_body.clone(),
            }));
            active.push(admission_slot(
                source,
                AdmissionOperation::BoxStrBorrow,
                origin,
                Vec::new(),
            ));
            "borrowed bidder accessor"
        }
        "clone" => {
            active.push(admission_key_frame(source, "Clone::clone"));
            active.push(admission_slot(
                source,
                AdmissionOperation::BoxStrClone,
                AdmissionOperationSource::KeyField(source.caller.key.clone()),
                Vec::new(),
            ));
            "reporting key clone"
        }
        "entry" => {
            let comparison = StructuralStackExpression::Sum(vec![
                admission_key_frame(source, "Ord::cmp"),
                admission_slot(
                    source,
                    AdmissionOperation::BoxStrCompare,
                    AdmissionOperationSource::KeyField(source.caller.key.clone()),
                    Vec::new(),
                ),
            ]);
            active.push(admission_slot(
                source,
                AdmissionOperation::ReportingEntry,
                origin,
                vec![
                    comparison,
                    nominal_owner_expression(&source.key, nominal, &source.caps)?,
                ],
            ));
            "reporting map entry"
        }
        "or_default" => {
            active.push(admission_slot(
                source,
                AdmissionOperation::EntryDefault,
                origin,
                vec![nominal_owner_expression(
                    &source.key,
                    nominal,
                    &source.caps,
                )?],
            ));
            "reporting vector default"
        }
        "is_none" | "is_empty" => {
            active.push(admission_slot(
                source,
                AdmissionOperation::BorrowedAccessor,
                origin,
                Vec::new(),
            ));
            "borrowed admission accessor"
        }
        _ => return Ok(None),
    };
    Ok(Some((phase, StructuralStackExpression::Sum(active))))
}

fn admission_before(calls: &[AdmissionBoundCall]) -> Result<AdmissionBefore, Refusal> {
    let mut before = Vec::new();
    for child in calls {
        let Some(parent) = child.parent else {
            continue;
        };
        let parent_call = calls.get(parent).ok_or(Refusal::IncompleteSource)?;
        // The exact original admit profile pins these direct operands.
        // Closure bodies were detached by the AST walk, not evaluated eagerly.
        if matches!(
            parent_call.source.callee.as_str(),
            "native_schema_required"
                | "native_schema_available"
                | "validate_native_parameters"
                | "entry"
                | "or_default"
        ) && matches!(child.source.callee.as_str(), "as_str" | "clone" | "entry")
        {
            before.push((child.source.clone(), parent_call.source.clone()));
        }
    }
    Ok(before)
}

fn admission_lookup_path(
    source: &AdmissionStackSource,
    native: &AdmissionNativeSource,
    lookup: &AdmissionBoundCall,
) -> Result<StructuralStackExpression, Refusal> {
    let helper = match lookup.source.callee.as_str() {
        "super :: staging :: native_required" => "native_required",
        "super :: staging :: native_owner" => "native_owner",
        _ => return Err(Refusal::IncompleteSource),
    };
    let mut forwarders = source
        .catalogue
        .forwarding
        .functions
        .iter()
        .filter(|function| function.sig.ident == helper);
    let forwarder = forwarders.next().ok_or(Refusal::IncompleteSource)?;
    if forwarders.next().is_some() {
        return Err(Refusal::IncompleteSource);
    }
    let mut generated = source
        .catalogue
        .generated
        .iter()
        .filter(|function| function.sig.ident == helper);
    let body = generated.next().ok_or(Refusal::IncompleteSource)?;
    if generated.next().is_some() {
        return Err(Refusal::IncompleteSource);
    }
    let mut edges = source
        .catalogue
        .forwarding
        .calls
        .iter()
        .filter(|call| call.function == helper);
    let edge = edges.next().ok_or(Refusal::IncompleteSource)?;
    if edges.next().is_some() {
        return Err(Refusal::IncompleteSource);
    }
    let bound = admission_bound_calls(&forwarder.block, slice::from_ref(edge))?;
    if bound.len() != 1 || edge.callee != format!("generated :: {helper}") {
        return Err(Refusal::IncompleteSource);
    }
    let prefix = admission_native_prefix(source, native)?;
    Ok(StructuralStackExpression::Sum(vec![
        prefix,
        admission_own_frame(AdmissionOwnFrame::Forwarder(forwarder.clone())),
        admission_own_frame(AdmissionOwnFrame::Generated(body.clone())),
        admission_slot(
            source,
            AdmissionOperation::LiteralMatch,
            AdmissionOperationSource::CatalogueBody(body.clone()),
            Vec::new(),
        ),
    ]))
}

fn admission_native_prefix(
    source: &AdmissionStackSource,
    native: &AdmissionNativeSource,
) -> Result<StructuralStackExpression, Refusal> {
    let frames = if native.function.sig.ident == "validate_native_parameters" {
        source.native_prefix.clone()
    } else {
        vec![StackSourceFrame::Function {
            role: work::SourceRole::ExchangeSchema,
            function: "admit".to_owned(),
            target_bytes: None,
        }]
    };
    Ok(StructuralStackExpression::Sum(vec![
        caller_stack_expression(&frames)?,
        admission_own_frame(AdmissionOwnFrame::Native(native.function.clone())),
    ]))
}

fn admission_native_paths(
    source: &AdmissionStackSource,
    paths: &mut Vec<AdmissionStackPath>,
    before: &mut AdmissionBefore,
) -> Result<(), Refusal> {
    for native in &source.native {
        let calls = admission_bound_calls(&native.function.block, &native.calls)?;
        let mut lookups = calls.iter().filter(|call| {
            matches!(
                call.source.callee.as_str(),
                "super :: staging :: native_required" | "super :: staging :: native_owner"
            )
        });
        let lookup = lookups.next().ok_or(Refusal::IncompleteSource)?;
        if lookups.next().is_some() {
            return Err(Refusal::IncompleteSource);
        }
        admission_path_exits(
            &native.entry,
            &lookup.source,
            "catalogue literal lookup",
            &admission_lookup_path(source, native, lookup)?,
            paths,
        );
        if let Some(parent) = lookup.parent {
            let adapter = calls.get(parent).ok_or(Refusal::IncompleteSource)?;
            if !matches!(adapter.source.callee.as_str(), "is_some" | "ok_or") {
                return Err(Refusal::IncompleteSource);
            }
            before.push((lookup.source.clone(), adapter.source.clone()));
            let expression = StructuralStackExpression::Sum(vec![
                admission_native_prefix(source, native)?,
                admission_slot(
                    source,
                    AdmissionOperation::BorrowedAccessor,
                    AdmissionOperationSource::Call(adapter.source.clone()),
                    Vec::new(),
                ),
            ]);
            admission_path_exits(
                &native.entry,
                &adapter.source,
                "catalogue returned adapter",
                &expression,
                paths,
            );
        }
    }
    Ok(())
}

fn derive_admission_stack_paths(
    source: &AdmissionStackSource,
    nominal: &NominalStackSource,
) -> Result<(Vec<AdmissionStackPath>, AdmissionBefore), Refusal> {
    let calls = admission_bound_calls(&source.caller.body, &source.caller.calls)?;
    let mut paths = Vec::new();
    for call in &calls {
        if let Some((phase, expression)) =
            admission_setup_expression(source, call, &calls, nominal)?
        {
            admission_path_exits(&call.source, &call.source, phase, &expression, &mut paths);
        }
    }
    let mut before = admission_before(&calls)?;
    admission_native_paths(source, &mut paths, &mut before)?;
    Ok((paths, before))
}

fn retain_admission_native_sources(
    caller: &work::CallerAdmissionSource,
    definitions: &[(work::SourceRole, syn::Item)],
    census: &BTreeMap<String, Vec<operations::source_syntax::OriginalCall>>,
) -> Result<Vec<AdmissionNativeSource>, Refusal> {
    let mut source = Vec::new();
    for name in [
        "native_schema_required",
        "native_schema_available",
        "validate_native_parameters",
    ] {
        let mut functions = definitions.iter().filter_map(|(role, item)| {
            if *role == work::SourceRole::Native
                && let syn::Item::Fn(function) = item
                && function.sig.ident == name
            {
                Some(function)
            } else {
                None
            }
        });
        let function = functions.next().ok_or(Refusal::IncompleteSource)?;
        if functions.next().is_some() {
            return Err(Refusal::IncompleteSource);
        }
        let identity = format!("Native::{name}");
        let calls = census.get(&identity).ok_or(Refusal::IncompleteSource)?;
        admission_bound_calls(&function.block, calls)?;
        let mut entries = caller.calls.iter().filter(|call| call.callee == name);
        let entry = entries.next().ok_or(Refusal::IncompleteSource)?;
        if entries.next().is_some() || entry.receiver.is_some() {
            return Err(Refusal::IncompleteSource);
        }
        source.push(AdmissionNativeSource {
            entry: entry.clone(),
            function: function.clone().into(),
            calls: calls.clone(),
        });
    }
    Ok(source)
}

fn retain_admission_stack(
    outer: &StructuralStackSourceComposition,
    caller: &work::CallerInspection,
    nominal: &NominalStackSource,
    binding: &CallerNominalStackSource,
    facts: StorageWorkFacts<'_>,
) -> Result<AdmissionStackData, Refusal> {
    let catalogue = facts
        .catalogue_storage
        .as_ref()
        .map_err(|_error| Refusal::IncompleteSource)?;
    if !catalogue.inline_sizes_unavailable {
        return Err(Refusal::IncompleteSource);
    }
    let caller_source = caller
        .admission_stack_source()
        .map_err(|_error| Refusal::IncompleteSource)?;
    let native = retain_admission_native_sources(
        &caller_source,
        facts.coordinator_source.definitions(),
        facts.coordinator_calls,
    )?;
    let source = AdmissionStackSource {
        caller: caller_source,
        native,
        catalogue: catalogue.clone(),
        key: binding.reporting_key.clone(),
        caps: binding.caps.clone(),
        native_prefix: outer.caller_native_prefix.clone(),
    };
    let (paths, before) = derive_admission_stack_paths(&source, nominal)?;
    let data = AdmissionStackData {
        source,
        paths,
        before,
    };
    check_admission_stack(&data, binding, nominal)?;
    Ok(data)
}

fn check_admission_stack(
    data: &AdmissionStackData,
    binding: &CallerNominalStackSource,
    nominal: &NominalStackSource,
) -> Result<(), Refusal> {
    let key = nominal
        .nodes
        .get(&binding.reporting_key)
        .ok_or(Refusal::IncompleteSource)?;
    if key.source
        != type_support::NominalRule::Struct(vec![("0".to_owned(), type_support::Rule::RawString)])
        || data.source.key != binding.reporting_key
        || data.source.caps != binding.caps
    {
        return Err(Refusal::IncompleteSource);
    }
    let names = data
        .source
        .native
        .iter()
        .map(|source| source.function.sig.ident.to_string())
        .collect::<Vec<_>>();
    if names
        != [
            "native_schema_required",
            "native_schema_available",
            "validate_native_parameters",
        ]
        || data.source.caller.source.context_source()
            != Some((work::SourceRole::ExchangeSchema, "admit"))
    {
        return Err(Refusal::IncompleteSource);
    }
    for native in &data.source.native {
        let mut entries = data
            .source
            .caller
            .calls
            .iter()
            .filter(|entry| native.function.sig.ident == entry.callee.as_str());
        if entries.next() != Some(&native.entry) || entries.next().is_some() {
            return Err(Refusal::IncompleteSource);
        }
    }
    let mutations = admission_bound_calls(
        &data.source.caller.imp_mutation_body,
        &data.source.caller.imp_mutation_calls,
    )?;
    let unexpanded = mutations
        .iter()
        .filter(|call| {
            matches!(
                call.source.callee.as_str(),
                "apply_classified" | "apply_classified_with_limits"
            )
        })
        .map(|call| call.source.clone())
        .collect::<Vec<_>>();
    if data.source.caller.imp_mutation_source.context_source()
        != Some((work::SourceRole::ExchangeRun, "scrub_bidder_requests"))
        || data.source.caller.unexpanded_imp_mutations != unexpanded
    {
        return Err(Refusal::IncompleteSource);
    }
    let (paths, before) = derive_admission_stack_paths(&data.source, nominal)?;
    if data.paths != paths || data.before != before {
        return Err(Refusal::IncompleteSource);
    }
    // Keep the existing source-entry guard, extended to the actual additional
    // operation inventory; storage labels alone still discharge nothing.
    for protocol in &binding.protocols {
        if let work::SourceLifeRule::VacantReportingEntry {
            clone,
            entry,
            default,
            ..
        } = &protocol.source
        {
            for site in [clone, entry, default] {
                if !data.paths.iter().any(|path| {
                    path.at.expression == site.expression()
                        && data.source.caller.source == site.source()
                }) {
                    return Err(Refusal::IncompleteSource);
                }
            }
        }
    }
    Ok(())
}

fn check_complete_format_stack_roster(
    source: &StructuralStackSourceOperands,
) -> Result<(), Refusal> {
    let mut paths = Vec::new();
    for generated in &source.generated_paths {
        for duty in &generated.duties {
            if let CompleteGeneratedStackDuty::OwnFormat { site, function } = duty {
                let mut found = false;
                for path in &source.format_source.paths {
                    if path.function != *function {
                        continue;
                    }
                    found = true;
                    check_format_path_shape(path)?;
                    paths.push(GeneratedFormatStackPath {
                        owner: generated.owner.clone(),
                        marker: generated.marker.clone(),
                        site: site.clone(),
                        function: *function,
                        source_prefix: generated.source.source_prefix.clone(),
                        generated_path: generated.source.generated_path.clone(),
                        format_path: path.clone(),
                    });
                }
                if !found {
                    return Err(Refusal::IncompleteSource);
                }
            }
        }
    }
    if paths != source.formats {
        return Err(Refusal::IncompleteSource);
    }
    Ok(())
}

fn check_complete_stack_operands(source: &StructuralStackSourceOperands) -> Result<(), Refusal> {
    check_nominal_stack_source(&source.nominal)?;
    let caller = retain_caller_stack(&source.caller_contract)?;
    let binding = &source.caller_nominal;
    if source.caller_paths != caller.paths
        || source.entry != caller.entry
        || binding.caps.request != binding.request.root
        || &binding.caps.nodes != binding.storage_source.scoped_nodes()
        || binding.caps.depth != binding.caps.nodes
        || &binding.caps.impressions != binding.storage_source.impressions()
        || &binding.caps.key_bytes != binding.storage_source.key_bytes()
        || binding.caps.request_limits != binding.storage_source.request_limits()
        || !binding
            .protocols
            .iter()
            .map(|protocol| &protocol.source)
            .eq(binding.storage_source.rules())
    {
        return Err(Refusal::IncompleteSource);
    }
    check_caller_admission_entry_stack(source, binding)?;
    check_caller_nominal_phase_paths(&caller, binding)?;
    check_caller_stack_life_protocols(&caller, binding)?;
    check_coordinator_stack_call_coverage(source)?;
    check_complete_generated_stack_operands(source)?;
    check_complete_format_stack_roster(source)?;
    Ok(())
}

fn check_coordinator_stack_call_coverage(
    source: &StructuralStackSourceOperands,
) -> Result<(), Refusal> {
    check_expiry_stack_requirements(&source.coordinator_paths, &source.expiry)?;
    let mut natives = source
        .admission
        .source
        .native
        .iter()
        .filter(|native| native.function.sig.ident == "validate_native_parameters");
    let native = natives.next().ok_or(Refusal::IncompleteSource)?;
    if natives.next().is_some() {
        return Err(Refusal::IncompleteSource);
    }
    for (role, function, body) in [
        (
            work::SourceRole::Native,
            "validate_native_parameters",
            native.function.block.as_ref(),
        ),
        (
            work::SourceRole::Budget,
            "SchemaWorkBudget::evaluate",
            &*source.budget_body,
        ),
    ] {
        let key = format!("{role:?}::{function}");
        let calls = operations::source_syntax::original_calls(&key, body);
        let mut other_owners = Vec::new();
        // Catalogue setup and returned adapters already have exact admission
        // paths. Generated forwarding, Budget and the input root have their
        // own source/frame joins rather than being hidden inside a helper slot.
        let retained = source.admission.paths.iter().map(|path| &path.at).chain(
            source.generated_paths.iter().flat_map(|path| {
                [
                    &path.source.coordinator_budget_call,
                    &path.source.budget_validation_call,
                    &path.source.coordinator_dispatch_call,
                ]
            }),
        );
        for call in retained.filter(|call| call.function == key) {
            if calls.get(call.ordinal) != Some(call) {
                return Err(Refusal::IncompleteSource);
            }
            let occurrence = calls
                .iter()
                .take(call.ordinal)
                .filter(|prior| prior.expression == call.expression)
                .count();
            other_owners.push((call.expression.clone(), occurrence));
        }
        // Expiry callbacks have already been rebound to the caller's clock
        // slot. Join the original invocation, not a nonexistent native slot.
        for invocation in source
            .expiry
            .invocations
            .iter()
            .filter(|site| site.role == role && site.function == function)
        {
            let call = calls
                .iter()
                .filter(|call| call.expression == invocation.expression)
                .nth(invocation.occurrence)
                .ok_or(Refusal::IncompleteSource)?;
            other_owners.push((call.expression.clone(), invocation.occurrence));
        }
        if role == work::SourceRole::Native {
            for call in &calls {
                if Some(call.callee.as_str()) == source.input_formula.root_function() {
                    if !source.input_prefix.iter().any(stack_is_native) {
                        return Err(Refusal::IncompleteSource);
                    }
                    other_owners.push((call.expression.clone(), 0));
                }
            }
        }
        let slots = source
            .coordinator_paths
            .iter()
            .flat_map(|path| &path.active)
            .filter_map(|frame| match frame {
                StackSourceFrame::Operation(slot)
                    if slot.site.role == role && slot.site.function == function =>
                {
                    Some((
                        slot.site.expression.clone(),
                        slot.site.occurrence,
                        slot.operation.as_str(),
                    ))
                }
                StackSourceFrame::Function { .. }
                | StackSourceFrame::Callback { .. }
                | StackSourceFrame::Operation(_)
                | StackSourceFrame::RequiredCallerExpiry { .. }
                | StackSourceFrame::GeneratedDispatcher { .. }
                | StackSourceFrame::DispatcherLiteralMatch(_) => None,
            })
            .collect::<Vec<_>>();
        if !stack::calls_have_stack_coverage(&calls, &other_owners, &slots) {
            return Err(Refusal::IncompleteSource);
        }
    }
    Ok(())
}

fn nominal_rule_is_inline(
    rule: &NominalStackRule,
    source: &NominalStackSource,
) -> Result<bool, Refusal> {
    match rule {
        NominalStackRule::InlineScalar => Ok(true),
        NominalStackRule::Own(id) => nominal_owner_is_inline(id, source),
        NominalStackRule::Dependency { slot, children } => {
            if !matches!(&slot.source_rule, type_support::Rule::Option(_)) {
                return Ok(false);
            }
            for child in children {
                if !nominal_rule_is_inline(&child.rule, source)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
    }
}

fn nominal_owner_is_inline(
    id: &type_support::Id,
    source: &NominalStackSource,
) -> Result<bool, Refusal> {
    let node = source.nodes.get(id).ok_or(Refusal::IncompleteSource)?;
    for branch in &node.branches {
        for (_field, rule) in &branch.fields {
            if !nominal_rule_is_inline(rule, source)? {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

fn caller_path_expression(
    path: &StackSourcePath,
    source: &StructuralStackSourceOperands,
) -> Result<StructuralStackExpression, Refusal> {
    let binding = &source.caller_nominal;
    if let Some(cleanup) = binding.paths.iter().find(|cleanup| cleanup.source == *path) {
        let (last, prefix) = path.active.split_last().ok_or(Refusal::IncompleteSource)?;
        if !matches!(last, StackSourceFrame::Operation(slot) if *slot == cleanup.requirement) {
            return Err(Refusal::IncompleteSource);
        }
        let body = vec![nominal_owner_expression(
            &cleanup.owner,
            &source.nominal,
            &binding.caps,
        )?];
        let terminal = match cleanup.phase {
            "report cleanup" | "unavailable report cleanup" => {
                StructuralStackExpression::CallerCleanup {
                    source: cleanup.requirement.clone(),
                    owner: CallerCleanupOwner::Nominal(cleanup.owner.clone()),
                    body,
                }
            }
            "rejected impression cleanup" | "report transfer" | "unavailable transfer" => {
                // The std driver owns its complete protocol. The paired own
                // child recipe is explicit, including initialized-argument unwind.
                StructuralStackExpression::Dependency {
                    source: Box::new(StructuralStackDependency::Caller(
                        cleanup.requirement.clone(),
                    )),
                    children: body,
                }
            }
            _ => return Err(Refusal::IncompleteSource),
        };
        return Ok(StructuralStackExpression::Sum(vec![
            caller_stack_expression(prefix)?,
            terminal,
        ]));
    }
    if *path == binding.predicate.path {
        let (last, prefix) = path.active.split_last().ok_or(Refusal::IncompleteSource)?;
        let StackSourceFrame::Operation(slot) = last else {
            return Err(Refusal::IncompleteSource);
        };
        checked_stack_requirement(slot.clone())?;
        return Ok(StructuralStackExpression::Sum(vec![
            caller_stack_expression(prefix)?,
            StructuralStackExpression::CallerCleanup {
                source: slot.clone(),
                owner: CallerCleanupOwner::Predicate(binding.predicate.source.clone()),
                // The exact Copy enum is fieldless; there is no child owner.
                body: Vec::new(),
            },
        ]));
    }
    caller_stack_expression(&path.active)
}

fn stack_frame_expression(source: StructuralStackFrameSource) -> StructuralStackExpression {
    StructuralStackExpression::Frame(StructuralStackFrameSlot {
        source,
        target_bytes: None,
        target_binding: None,
    })
}

fn caller_stack_expression(
    frames: &[StackSourceFrame],
) -> Result<StructuralStackExpression, Refusal> {
    frames
        .iter()
        .map(|frame| match frame {
            StackSourceFrame::Operation(slot) => {
                if matches!(
                    slot.phase,
                    "predicate cleanup" | "report cleanup" | "unavailable report cleanup"
                ) {
                    return Err(Refusal::IncompleteSource);
                }
                checked_stack_requirement(slot.clone())?;
                Ok(StructuralStackExpression::Dependency {
                    source: Box::new(StructuralStackDependency::Caller(slot.clone())),
                    children: Vec::new(),
                })
            }
            StackSourceFrame::DispatcherLiteralMatch(slot) => {
                if slot.function.is_empty() || slot.arms.is_empty() {
                    return Err(Refusal::IncompleteSource);
                }
                Ok(StructuralStackExpression::Dependency {
                    source: Box::new(StructuralStackDependency::DispatcherLiteralMatch {
                        source: slot.clone(),
                        exits: ["normal", "returned_error", "unwind"],
                        target_bytes: None,
                        target_binding: None,
                    }),
                    children: Vec::new(),
                })
            }
            StackSourceFrame::RequiredCallerExpiry { .. }
            | StackSourceFrame::Function {
                target_bytes: Some(_),
                ..
            }
            | StackSourceFrame::Callback {
                target_bytes: Some(_),
                ..
            } => Err(Refusal::IncompleteSource),
            StackSourceFrame::Function {
                target_bytes: None, ..
            }
            | StackSourceFrame::Callback {
                target_bytes: None, ..
            }
            | StackSourceFrame::GeneratedDispatcher { .. } => Ok(stack_frame_expression(
                StructuralStackFrameSource::Caller(frame.clone()),
            )),
        })
        .collect::<Result<Vec<_>, _>>()
        .map(StructuralStackExpression::Sum)
}

fn generated_frame_expressions(
    owner: &str,
    marker: &str,
    frames: &[stack::SourceStackFrame],
) -> Vec<StructuralStackExpression> {
    frames
        .iter()
        .map(|frame| {
            stack_frame_expression(StructuralStackFrameSource::Generated {
                owner: owner.to_owned(),
                marker: marker.to_owned(),
                frame: frame.clone(),
            })
        })
        .collect()
}

fn generated_path_expression(
    path: &CompleteGeneratedStackPath,
) -> Result<StructuralStackExpression, Refusal> {
    let mut terms = vec![caller_stack_expression(&path.source.source_prefix)?];
    terms.extend(generated_frame_expressions(
        &path.owner,
        &path.marker,
        &path.source.generated_path.frames,
    ));
    for duty in &path.duties {
        match duty {
            CompleteGeneratedStackDuty::Dependency {
                source,
                exits,
                target_bytes,
                target_binding,
            } => {
                if *exits != ["normal", "returned_error", "unwind"]
                    || target_bytes.is_some()
                    || target_binding.is_some()
                {
                    return Err(Refusal::IncompleteSource);
                }
                terms.push(StructuralStackExpression::Dependency {
                    source: Box::new(StructuralStackDependency::Generated {
                        owner: path.owner.clone(),
                        marker: path.marker.clone(),
                        source: source.clone(),
                        exits: *exits,
                        target_bytes: *target_bytes,
                        target_binding: target_binding.clone(),
                    }),
                    children: Vec::new(),
                });
            }
            // Their real inner paths and release paths are separate operands.
            CompleteGeneratedStackDuty::OwnFormat { .. }
            | CompleteGeneratedStackDuty::Cleanup(_) => {}
        }
    }
    Ok(StructuralStackExpression::Sum(terms))
}

fn generated_cleanup_expression(
    owner: &str,
    marker: &str,
    path: &GeneratedCleanupStackPath,
) -> Result<StructuralStackExpression, Refusal> {
    let mut terms = vec![caller_stack_expression(&path.source_prefix)?];
    terms.extend(generated_frame_expressions(
        owner,
        marker,
        &path.generated_frames,
    ));
    for (aggregate, target_bytes) in &path.aggregate_owners {
        if target_bytes.is_some() {
            return Err(Refusal::IncompleteSource);
        }
        terms.push(stack_frame_expression(
            StructuralStackFrameSource::GeneratedDrop {
                owner: owner.to_owned(),
                marker: marker.to_owned(),
                aggregate: aggregate.clone(),
            },
        ));
    }
    if path.slot.exits != ["normal", "returned_error", "unwind"]
        || path.slot.target_bytes.is_some()
        || path.slot.target_binding.is_some()
    {
        return Err(Refusal::IncompleteSource);
    }
    terms.push(StructuralStackExpression::Dependency {
        source: Box::new(StructuralStackDependency::GeneratedCleanup {
            owner: owner.to_owned(),
            marker: marker.to_owned(),
            slot: path.slot.clone(),
        }),
        children: Vec::new(),
    });
    Ok(StructuralStackExpression::Sum(terms))
}

fn format_path_expression(
    path: &GeneratedFormatStackPath,
) -> Result<StructuralStackExpression, Refusal> {
    check_format_path_shape(&path.format_path)?;
    let mut terms = vec![caller_stack_expression(&path.source_prefix)?];
    terms.extend(generated_frame_expressions(
        &path.owner,
        &path.marker,
        &path.generated_path.frames,
    ));
    for frame in &path.format_path.active {
        match frame {
            stack::FormatFrame::Function(_) | stack::FormatFrame::Callback { .. } => {
                terms.push(stack_frame_expression(StructuralStackFrameSource::Format(
                    frame.clone(),
                )));
            }
            stack::FormatFrame::Operation(slot) => {
                terms.push(StructuralStackExpression::Dependency {
                    source: Box::new(StructuralStackDependency::Format(slot.clone())),
                    children: Vec::new(),
                });
            }
        }
    }
    Ok(StructuralStackExpression::Sum(terms))
}

fn nominal_rule_expression(
    owner: &type_support::Id,
    field: &[String],
    rule: &NominalStackRule,
    source: &NominalStackSource,
    caps: &FullRequestStackCaps,
) -> Result<StructuralStackExpression, Refusal> {
    match rule {
        NominalStackRule::InlineScalar => Ok(StructuralStackExpression::Sum(Vec::new())),
        NominalStackRule::Own(child) => nominal_owner_expression(child, source, caps),
        NominalStackRule::Dependency { slot, children } => {
            let mut operands = Vec::new();
            for child in children {
                let mut member = field.to_vec();
                member.push(child.member.to_owned());
                operands.push(nominal_rule_expression(
                    owner,
                    &member,
                    &child.rule,
                    source,
                    caps,
                )?);
            }
            Ok(StructuralStackExpression::Dependency {
                source: Box::new(StructuralStackDependency::Nominal {
                    owner: owner.clone(),
                    field: field.to_vec(),
                    slot: slot.clone(),
                    caps: caps.clone(),
                }),
                children: operands,
            })
        }
    }
}

fn nominal_owner_expression(
    owner: &type_support::Id,
    source: &NominalStackSource,
    caps: &FullRequestStackCaps,
) -> Result<StructuralStackExpression, Refusal> {
    let node = source.nodes.get(owner).ok_or(Refusal::IncompleteSource)?;
    if nominal_owner_is_inline(owner, source)? {
        return Ok(StructuralStackExpression::Sum(Vec::new()));
    }
    let mut terms = vec![stack_frame_expression(StructuralStackFrameSource::Nominal(
        owner.clone(),
    ))];
    for branch in &node.branches {
        for (field, rule) in &branch.fields {
            let mut path = branch.variant.iter().cloned().collect::<Vec<_>>();
            path.push(field.clone());
            terms.push(nominal_rule_expression(owner, &path, rule, source, caps)?);
        }
    }
    Ok(StructuralStackExpression::Sum(terms))
}

fn compose_complete_stack_expression(
    source: &StructuralStackSourceOperands,
) -> Result<StructuralStackExpression, Refusal> {
    check_complete_stack_operands(source)?;
    let mut terms = Vec::new();
    for path in &source.caller_paths {
        terms.push(caller_path_expression(path, source)?);
    }
    for path in &source.coordinator_paths {
        terms.push(caller_stack_expression(&path.active)?);
    }
    terms.push(StructuralStackExpression::Sum(vec![
        caller_stack_expression(&source.input_prefix)?,
        StructuralStackExpression::Input(source.input_formula.clone()),
    ]));
    for path in &source.generated_paths {
        terms.push(generated_path_expression(path)?);
    }
    for (owner, marker, path) in &source.generated_cleanup {
        terms.push(generated_cleanup_expression(owner, marker, path)?);
    }
    for path in &source.formats {
        terms.push(format_path_expression(path)?);
    }
    for path in &source.admission.paths {
        terms.push(path.expression.clone());
    }
    Ok(StructuralStackExpression::Sum(terms))
}

fn retain_complete_stack_operands(
    outer: &StructuralStackSourceComposition,
    formats: &FormatStackSourceComposition,
    caller: &work::CallerInspection,
    nominal: NominalStackSource,
    caller_nominal: CallerNominalStackSource,
    facts: StorageWorkFacts<'_>,
) -> Result<StructuralStackSourceOperands, Refusal> {
    let generated_paths = complete_generated_stack_paths(outer, formats)?;
    let generated_cleanup = outer
        .owners
        .iter()
        .flat_map(|owner| {
            owner
                .cleanup_stack_paths
                .iter()
                .cloned()
                .map(|path| (owner.owner.clone(), owner.marker.clone(), path))
        })
        .collect();
    let generated_cleanup_required = outer
        .owners
        .iter()
        .flat_map(|owner| {
            owner
                .cleanup_join
                .cache_target_slots
                .iter()
                .cloned()
                .map(|slot| (owner.owner.clone(), owner.marker.clone(), slot))
        })
        .collect();
    let admission = retain_admission_stack(outer, caller, &nominal, &caller_nominal, facts)?;
    let budget = work::stack_function(
        facts.coordinator_source.definitions(),
        work::SourceRole::Budget,
        Some("SchemaWorkBudget"),
        "evaluate",
    )
    .map_err(|_error| Refusal::IncompleteSource)?;
    if !budget.matches_profile() {
        return Err(Refusal::IncompleteSource);
    }
    Ok(StructuralStackSourceOperands {
        entry: outer.caller_stack_source.entry.clone(),
        caller_paths: outer.caller_stack_source.paths.clone(),
        caller_contract: outer.caller_contract.clone(),
        coordinator_paths: complete_coordinator_stack_paths(outer),
        budget_body: budget.body().clone().into(),
        generated_paths,
        generated_cleanup,
        generated_cleanup_required,
        formats: formats.paths.clone(),
        readiness: formats.readiness.clone(),
        input_formula: outer.input_formula.clone(),
        input_prefix: outer.input_native_prefix.clone(),
        expiry: outer.expiry_stack_binding.clone(),
        nominal,
        caller_nominal,
        admission,
        format_source: formats.source.clone(),
    })
}

// The pre-mutation full-root cap is inherited only by the retained Imp
// forest. Privacy may grow user/device/regs; no post-privacy root bound follows.
#[derive(Clone, Debug, Eq, PartialEq)]
struct RejectedImpStackCap {
    preservation: work::CallerImpPreservation,
    request: type_support::Id,
    impression: type_support::Id,
    request_rule: type_support::NominalRule,
    impression_rule: type_support::NominalRule,
    caps: FullRequestStackCaps,
    before_scrub: StackSourceSite,
    requested_identity: StackSourceSite,
    handoffs: Vec<StackSourceSite>,
    cleanup: CallerNominalCleanupPath,
}

fn preservation_stack_handoffs(
    preservation: &work::CallerImpPreservation,
) -> Result<Vec<StackSourceSite>, Refusal> {
    preservation
        .handoffs()
        .iter()
        .map(|site| {
            stack_source_site(
                site.source()
                    .context_source()
                    .ok_or(Refusal::PostScrubImpressionCap)?,
                site.expression(),
                0,
            )
        })
        .collect()
}

fn retain_rejected_imp_stack_cap(
    source: &StructuralStackSourceOperands,
    caller: &work::CallerInspection,
) -> Result<RejectedImpStackCap, Refusal> {
    let admission = &source.admission.source.caller;
    let preservation = caller
        .imp_preservation_source(admission)
        .map_err(|_error| Refusal::PostScrubImpressionCap)?;
    preservation
        .matches_admission(admission)
        .map_err(|_error| Refusal::PostScrubImpressionCap)?;
    let binding = &source.caller_nominal;
    let mut cleanups = binding
        .paths
        .iter()
        .filter(|path| path.phase == "rejected impression cleanup");
    let cleanup = cleanups.next().ok_or(Refusal::PostScrubImpressionCap)?;
    if cleanups.next().is_some() {
        return Err(Refusal::PostScrubImpressionCap);
    }
    let before = preservation.before_scrub();
    let identity = preservation.requested_identity();
    let retained = RejectedImpStackCap {
        request: binding.request.root.clone(),
        impression: binding.rejected_impression.clone(),
        request_rule: source
            .nominal
            .nodes
            .get(&binding.request.root)
            .ok_or(Refusal::PostScrubImpressionCap)?
            .source
            .clone(),
        impression_rule: source
            .nominal
            .nodes
            .get(&binding.rejected_impression)
            .ok_or(Refusal::PostScrubImpressionCap)?
            .source
            .clone(),
        caps: binding.caps.clone(),
        before_scrub: stack_source_site(
            before
                .source()
                .context_source()
                .ok_or(Refusal::PostScrubImpressionCap)?,
            before.expression(),
            0,
        )?,
        requested_identity: stack_source_site(
            identity
                .source()
                .context_source()
                .ok_or(Refusal::PostScrubImpressionCap)?,
            identity.expression(),
            0,
        )?,
        handoffs: preservation_stack_handoffs(&preservation)?,
        preservation,
        cleanup: cleanup.clone(),
    };
    check_rejected_imp_stack_cap(source, &retained)?;
    Ok(retained)
}

fn check_preserved_imp_population(
    source: &StructuralStackSourceOperands,
    retained: &RejectedImpStackCap,
) -> Result<(), Refusal> {
    let binding = &source.caller_nominal;
    let preservation = &retained.preservation;
    preservation
        .matches_admission(&source.admission.source.caller)
        .map_err(|_error| Refusal::PostScrubImpressionCap)?;
    if retained.caps != binding.caps
        || preservation.imp_nodes_upper() != &retained.caps.nodes
        || retained.caps.depth != retained.caps.nodes
        || preservation.impressions_upper() != &retained.caps.impressions
        || preservation.covered_scrub_calls()
            != source
                .admission
                .source
                .caller
                .unexpanded_imp_mutations
                .as_slice()
        || retained.handoffs != preservation_stack_handoffs(preservation)?
    {
        return Err(Refusal::PostScrubImpressionCap);
    }
    let before = preservation.before_scrub();
    let identity = preservation.requested_identity();
    if before.source().context_source()
        != Some((
            retained.before_scrub.role,
            retained.before_scrub.function.as_str(),
        ))
        || before.expression() != retained.before_scrub.expression
        || identity.source().context_source()
            != Some((
                retained.requested_identity.role,
                retained.requested_identity.function.as_str(),
            ))
        || identity.expression() != retained.requested_identity.expression
    {
        return Err(Refusal::PostScrubImpressionCap);
    }
    Ok(())
}

fn check_rejected_imp_stack_cap(
    source: &StructuralStackSourceOperands,
    retained: &RejectedImpStackCap,
) -> Result<(), Refusal> {
    check_complete_stack_operands(source)?;
    check_preserved_imp_population(source, retained)?;
    let binding = &source.caller_nominal;
    let request = source
        .nominal
        .nodes
        .get(&retained.request)
        .ok_or(Refusal::PostScrubImpressionCap)?;
    let impression = source
        .nominal
        .nodes
        .get(&retained.impression)
        .ok_or(Refusal::PostScrubImpressionCap)?;
    if retained.request != binding.request.root
        || retained.impression != binding.rejected_impression
        || retained.request_rule != request.source
        || retained.impression_rule != impression.source
        || nominal_stack_field(&source.nominal, &retained.request, "imp")?
            != &type_support::Rule::Vector(Box::new(type_support::Rule::Own(
                retained.impression.clone(),
            )))
    {
        return Err(Refusal::PostScrubImpressionCap);
    }
    let caller = retain_caller_stack(&source.caller_contract)?;
    let expected = retain_nominal_cleanup_path(
        &caller,
        "retain_valid",
        "rejected impression cleanup",
        &retained.impression,
    )?;
    if retained.cleanup != expected || !binding.paths.contains(&retained.cleanup) {
        return Err(Refusal::PostScrubImpressionCap);
    }
    // Vec::retain owns rejection/guard unwind; its returned predicate and
    // native validator are not reinstated by this Imp-only source receipt.
    checked_stack_requirement(retained.cleanup.requirement.clone())?;
    Ok(())
}

fn derive_complete_structural_stack_source(
    partial: &Result<StructuralStackSourceComposition, Refusal>,
    format_result: &Result<FormatStackSourceComposition, Refusal>,
    schedules: &[GeneratedStorageSchedule],
    bodies: &Bodies<'_>,
    facts: StorageWorkFacts<'_>,
) -> Result<StructuralStackSourceClosure, Refusal> {
    let outer = partial
        .as_ref()
        .map_err(|_error| Refusal::IncompleteSource)?;
    let formats = format_result
        .as_ref()
        .map_err(|_error| Refusal::IncompleteSource)?;
    let caller = facts
        .caller
        .as_ref()
        .map_err(|_error| Refusal::IncompleteSource)?;
    check_structural_stack_source_composition(outer)?;
    check_exchange_caller_source(outer, caller)?;
    check_source_generated_stack_rosters(outer, schedules, facts.histories)?;
    if *formats != derive_format_stack_for_facts(partial, bodies, facts)?
        || !outer.unresolved_expiry_bodies.is_empty()
        || !outer.generated_cleanup_uncovered.is_empty()
    {
        return Err(Refusal::IncompleteSource);
    }
    let paired = facts
        .own_types
        .retirement()
        .map_err(|_error| Refusal::IncompleteSource)?;
    let ownership = paired
        .bind_caller_storage(caller)
        .map_err(|_error| Refusal::IncompleteSource)?;
    let nominal = retain_nominal_stack_source(ownership.retirement())?;
    let caller_nominal = retain_caller_nominal_stack_source(
        caller,
        &nominal,
        outer,
        &ownership,
        facts.coordinator_source.definitions(),
    )?;
    let source =
        retain_complete_stack_operands(outer, formats, caller, nominal, caller_nominal, facts)?;
    let expression = compose_complete_stack_expression(&source)?;
    let post_scrub_imp_cap = retain_rejected_imp_stack_cap(&source, caller);
    Ok(StructuralStackSourceClosure {
        source,
        expression,
        post_scrub_imp_cap,
    })
}

fn structural_stack_result(
    source: &Result<StructuralStackSourceClosure, Refusal>,
) -> DerivationResult {
    match source {
        Ok(closed)
            if closed.post_scrub_imp_cap.as_ref().is_ok_and(|retained| {
                check_rejected_imp_stack_cap(&closed.source, retained).is_ok()
            }) =>
        {
            DerivationResult::Complete
        }
        Ok(_) | Err(_) => DerivationResult::Incomplete(DerivationGap::PrimitiveStack),
    }
}

fn derive_partial_structural_stack_source(
    schedules: &[GeneratedStorageSchedule],
    input_stack_result: &Result<stack::InputStackData, work::CallerRefusal>,
    coordinator_stack: &Result<stack::CoordinatorStackData, stack::CoordinatorStackRefusal>,
    caller_result: &Result<work::CallerInspection, work::CallerRefusal>,
    coordinator_calls: &BTreeMap<String, Vec<operations::source_syntax::OriginalCall>>,
    histories: &work::SourceHistories,
) -> Result<StructuralStackSourceComposition, Refusal> {
    let coordinator_stack_data = coordinator_stack
        .as_ref()
        .map_err(|_error| Refusal::IncompleteSource)?;
    let coordinator_call_rows = coordinator_calls
        .iter()
        .map(|(function, calls)| (function.clone(), calls.clone()))
        .collect::<Vec<_>>();
    let coordinator_input_call = find_coordinator_input_call(&coordinator_call_rows)?;
    let coordinator_budget_call = find_coordinator_budget_call(&coordinator_call_rows)?;
    let budget_validation_call = find_budget_validation_call(&coordinator_call_rows)?;
    let coordinator_dispatch_call = find_coordinator_dispatch_call(&coordinator_call_rows)?;
    let caller_data = caller_result
        .as_ref()
        .map_err(|_error| Refusal::IncompleteSource)?;
    let caller = derive_caller_stack_join(caller_data)?;
    let (callbacks, expiry_stack_binding) = derive_bound_callback_stack(
        &caller.retention,
        &caller.calls,
        coordinator_stack_data,
        &coordinator_call_rows,
    )?;
    check_callback_stack_references(&callbacks, &coordinator_call_rows, &coordinator_budget_call)?;
    let validation_source_prefix = derive_validation_source_prefix(
        &callbacks,
        &coordinator_budget_call,
        &budget_validation_call,
        &coordinator_dispatch_call,
    )?;
    let path_context = GeneratedStackPathContext {
        coordinator: coordinator_stack_data,
        caller_admission_calls: &caller.calls,
        coordinator_budget_call: &coordinator_budget_call,
        budget_validation_call: &budget_validation_call,
        coordinator_dispatch_call: &coordinator_dispatch_call,
        caller_prefix: &caller.prefix,
        validation_prefix: &validation_source_prefix,
    };
    let mut owners = Vec::with_capacity(schedules.len());
    for row in schedules {
        let recipe = generated_cleanup_recipe(&row.owner, &row.marker, histories)?;
        owners.push(derive_structural_stack_owner_source(
            row,
            &path_context,
            recipe,
        )?);
    }
    owners.sort_by(|left, right| (&left.owner, &left.marker).cmp(&(&right.owner, &right.marker)));
    let input_stack_data = input_stack_result
        .as_ref()
        .map_err(|_error| Refusal::IncompleteSource)?;
    let (input_formula, input_coordinator_frames) =
        compose_input_stack_formula(input_stack_data, coordinator_stack_data)?;
    let input_native_prefix =
        derive_input_native_prefix(&caller.prefix, &coordinator_input_call, &input_formula)?;
    let input_dependency_stack_slots = input_stack_data
        .source_dependency_stack_slots()
        .ok_or(Refusal::IncompleteSource)?;
    let mut caller_functions = caller_data.functions.keys().cloned().collect::<Vec<_>>();
    caller_functions.sort();
    let validation_callback_roots = structural_stack_callback_roots(&owners);
    let unresolved_expiry_bodies = unresolved_expiry_source_sites(&callbacks.paths);
    let generated_cleanup_uncovered = uncovered_generated_cleanup(&owners);
    let unexpanded_own_helpers = unexpanded_own_helper_sites(&owners);
    let composition = StructuralStackSourceComposition {
        owners,
        input_stack: input_stack_data.clone(),
        input_formula,
        input_coordinator_frames,
        input_function_frames: input_stack_data
            .function_frames()
            .ok_or(Refusal::IncompleteSource)?,
        input_dependency_stack_slots,
        input_target_bytes_unavailable: input_stack_data
            .target_frames_unavailable()
            .ok_or(Refusal::IncompleteSource)?,
        coordinator_stack: coordinator_stack_data.clone(),
        coordinator_calls: coordinator_call_rows,
        coordinator_input_call,
        coordinator_budget_call,
        budget_validation_call,
        coordinator_dispatch_call,
        caller_admission_calls: caller.calls,
        validation_callback_roots,
        caller_functions,
        caller_contract: caller.contract,
        caller_contract_present: caller_data.contract.is_ok(),
        caller_stack_source: caller.retention,
        caller_native_prefix: caller.prefix,
        callback_stack_source: callbacks,
        expiry_stack_binding,
        validation_source_prefix,
        input_native_prefix,
        unresolved_expiry_bodies,
        generated_cleanup_uncovered,
        unexpanded_own_helpers,
    };
    check_structural_stack_source_composition(&composition)?;
    check_exchange_caller_source(&composition, caller_data)?;
    check_source_generated_stack_rosters(&composition, schedules, histories)?;
    Ok(composition)
}

fn compose_format_stack_source(
    outer: &StructuralStackSourceComposition,
    source: &stack::FormatStackData,
    coordinator: &work::CoordinatorSources,
    calls: &work::SourceCallCensus,
    auxiliary: &[syn::Item],
    histories: &work::SourceHistories,
) -> Result<FormatStackSourceComposition, Refusal> {
    let projection = work::native_budget_profiles(coordinator, calls, 1)
        .map_err(|_error| Refusal::IncompleteSource)?;
    let mut readiness_reads = projection
        .sites
        .iter()
        .filter(|site| site.helper == work::CoordinatorHelper::ReadinessRead);
    let native_readiness = readiness_reads.next().ok_or(Refusal::IncompleteSource)?;
    if readiness_reads.next().is_some()
        || native_readiness.call.receiver.as_deref() != Some("INITIALIZED")
        || native_readiness.call.callee != "get"
        || !source.completed_hostname_cell_required
        || !source.target_frames_unavailable
    {
        return Err(Refusal::IncompleteSource);
    }
    // The retained staging initializer forces hostname first and then all
    // generated cells; the matched Native profile publishes only its result.
    // This is conditional success ordering, not an observation of warm TLS.
    let generated_initializer = checked_generated_cell_initializer(auxiliary, &outer.owners)?;
    let readiness = derive_generated_readiness(&outer.owners, histories)?;
    let mut functions = BTreeSet::new();
    for binding in &source.bindings {
        if binding.calls.is_empty() || !functions.insert(binding.function) {
            return Err(Refusal::IncompleteSource);
        }
    }
    if functions != BTreeSet::from([stack::FormatFunction::Uuid, stack::FormatFunction::Hostname]) {
        return Err(Refusal::IncompleteSource);
    }
    let mut covered_sites = BTreeSet::new();
    let mut paths = Vec::new();
    for owner in &outer.owners {
        for generated in &owner.composed_paths {
            for duty in &generated.generated_path.duties {
                let Some(function) = generated_format_function(&duty.kind)? else {
                    continue;
                };
                let inner = source
                    .paths
                    .iter()
                    .filter(|path| path.function == function)
                    .collect::<Vec<_>>();
                if inner.is_empty() {
                    return Err(Refusal::IncompleteSource);
                }
                for path in inner {
                    check_format_path_shape(path)?;
                    paths.push(GeneratedFormatStackPath {
                        owner: owner.owner.clone(),
                        marker: owner.marker.clone(),
                        site: duty.site.clone(),
                        function,
                        source_prefix: generated.source_prefix.clone(),
                        generated_path: generated.generated_path.clone(),
                        format_path: path.clone(),
                    });
                }
                covered_sites.insert((
                    owner.owner.clone(),
                    owner.marker.clone(),
                    duty.site.clone(),
                ));
            }
        }
    }
    if paths.is_empty()
        || covered_sites != outer.unexpanded_own_helpers.iter().cloned().collect()
        || covered_sites.len() != outer.unexpanded_own_helpers.len()
    {
        return Err(Refusal::IncompleteSource);
    }
    Ok(FormatStackSourceComposition {
        readiness,
        source: source.clone(),
        native_readiness: native_readiness.call.clone(),
        generated_initializer,
        covered_sites,
        paths,
    })
}

fn derive_generated_readiness(
    owners: &[StructuralStackOwnerSource],
    histories: &work::SourceHistories,
) -> Result<BTreeMap<(String, String), stack::GeneratedReadinessSource>, Refusal> {
    let mut result = BTreeMap::new();
    for owner in owners {
        let recipe = generated_cleanup_recipe(&owner.owner, &owner.marker, histories)?;
        let source = stack::generated_cell_readiness_source(recipe, &owner.marker)
            .map_err(|_error| Refusal::IncompleteSource)?;
        if result
            .insert((owner.owner.clone(), owner.marker.clone()), source)
            .is_some()
        {
            return Err(Refusal::IncompleteSource);
        }
    }
    if result.is_empty() {
        return Err(Refusal::IncompleteSource);
    }
    Ok(result)
}

fn generated_format_function(
    kind: &stack::SourceStackDutyKind,
) -> Result<Option<stack::FormatFunction>, Refusal> {
    let stack::SourceStackDutyKind::Primitive { primitive, callee } = kind else {
        return Ok(None);
    };
    for function in [stack::FormatFunction::Uuid, stack::FormatFunction::Hostname] {
        if *primitive == function.primitive() {
            return if callee == function.callee() {
                Ok(Some(function))
            } else {
                Err(Refusal::IncompleteSource)
            };
        }
        if callee == function.callee() {
            return Err(Refusal::IncompleteSource);
        }
    }
    Ok(None)
}

fn check_format_path_shape(path: &stack::FormatPath) -> Result<(), Refusal> {
    if path.phase.is_empty()
        || path.active.first() != Some(&stack::FormatFrame::Function(path.function))
    {
        return Err(Refusal::IncompleteSource);
    }
    for frame in &path.active {
        match frame {
            stack::FormatFrame::Function(function)
            | stack::FormatFrame::Callback { function, .. }
                if *function == path.function => {}
            stack::FormatFrame::Operation(slot)
                if slot.function == path.function
                    && slot.target_bytes.is_none()
                    && slot.target_binding.is_none()
                    && slot.exits == ["normal", "returned_error", "unwind"] => {}
            stack::FormatFrame::Function(_)
            | stack::FormatFrame::Callback { .. }
            | stack::FormatFrame::Operation(_) => return Err(Refusal::IncompleteSource),
        }
    }
    Ok(())
}

fn initializer_paths(expression: &syn::Expr, paths: &mut Vec<syn::Path>) -> Result<(), Refusal> {
    if let syn::Expr::Binary(binary) = expression {
        if !matches!(binary.op, syn::BinOp::And(_)) || !binary.attrs.is_empty() {
            return Err(Refusal::IncompleteSource);
        }
        initializer_paths(&binary.left, paths)?;
        initializer_paths(&binary.right, paths)
    } else if let syn::Expr::Call(call) = expression {
        if !call.attrs.is_empty() || !call.args.is_empty() {
            return Err(Refusal::IncompleteSource);
        }
        let syn::Expr::Path(path) = call.func.as_ref() else {
            return Err(Refusal::IncompleteSource);
        };
        if !path.attrs.is_empty()
            || path.qself.is_some()
            || path.path.leading_colon.is_some()
            || path.path.segments.len() != 2
            || path
                .path
                .segments
                .iter()
                .any(|segment| !matches!(segment.arguments, syn::PathArguments::None))
            || path
                .path
                .segments
                .last()
                .is_none_or(|last| last.ident != "initialize_regexes")
        {
            return Err(Refusal::IncompleteSource);
        }
        paths.push(path.path.clone());
        Ok(())
    } else {
        Err(Refusal::IncompleteSource)
    }
}

fn checked_generated_cell_initializer(
    auxiliary: &[syn::Item],
    owners: &[StructuralStackOwnerSource],
) -> Result<operations::source_syntax::Ast<syn::ItemFn>, Refusal> {
    let mut selected = auxiliary.iter().filter_map(|item| {
        if let syn::Item::Fn(function) = item
            && function.sig.ident == "initialize_native"
        {
            Some(function)
        } else {
            None
        }
    });
    let function = selected.next().ok_or(Refusal::IncompleteSource)?;
    if selected.next().is_some() || owners.is_empty() {
        return Err(Refusal::IncompleteSource);
    }
    let [syn::Stmt::Expr(expression, None)] = function.block.stmts.as_slice() else {
        return Err(Refusal::IncompleteSource);
    };
    let mut paths = Vec::new();
    initializer_paths(expression, &mut paths)?;
    let mut names = BTreeSet::new();
    for path in &paths {
        let marker = path
            .segments
            .first()
            .ok_or(Refusal::IncompleteSource)?
            .ident
            .to_string();
        if !names.insert(marker) {
            return Err(Refusal::IncompleteSource);
        }
    }
    let marker_roster = owners
        .iter()
        .map(|owner| owner.marker.clone())
        .collect::<BTreeSet<_>>();
    if marker_roster.len() != owners.len() || names != marker_roster {
        return Err(Refusal::IncompleteSource);
    }
    let expected: syn::ItemFn = syn::parse2(quote::quote! {
        #[cfg(not(target_arch = "wasm32"))]
        pub(super) fn initialize_native() -> bool { #(#paths())&&* }
    })
    .map_err(|_error| Refusal::IncompleteSource)?;
    if operations::source_syntax::tokens(function) != operations::source_syntax::tokens(&expected) {
        return Err(Refusal::IncompleteSource);
    }
    Ok(function.clone().into())
}

fn generated_cleanup_recipe<'a>(
    owner: &str,
    marker: &str,
    histories: &'a work::SourceHistories,
) -> Result<&'a operations::model::Recipe, Refusal> {
    let mut profiles = histories
        .profiles
        .iter()
        .filter(|profile| profile.owner == owner && profile.marker == marker);
    let source = profiles.next().ok_or(Refusal::IncompleteSource)?;
    if profiles.next().is_some() {
        return Err(Refusal::IncompleteSource);
    }
    Ok(&source.recipe)
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct GeneratedCleanupTargetSlot {
    phase: GeneratedCleanupPhase,
    operation: GeneratedCleanupOperation,
    exits: [&'static str; 3],
    target_bytes: Option<u64>,
    target_binding: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum GeneratedCleanupPhase {
    Existing(stack::SourceDependencyStackBoundary),
    DispatcherRelease {
        factory: operations::source_syntax::OriginalCall,
        validation: operations::source_syntax::OriginalCall,
    },
    SourceExit(Site),
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum GeneratedCleanupOperation {
    CacheField(DropDutyData),
    DependencyValue { binding: Binding, owner: Ty },
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum GeneratedCleanupNode {
    Scope {
        site: Site,
        locals: Vec<Binding>,
    },
    Protocol {
        site: Site,
        parameters: Vec<Binding>,
    },
    Aggregate {
        site: Site,
        result: Binding,
        fields: Vec<(String, Binding)>,
    },
}

impl GeneratedCleanupNode {
    fn site(&self) -> &Site {
        match self {
            Self::Scope { site, .. }
            | Self::Protocol { site, .. }
            | Self::Aggregate { site, .. } => site,
        }
    }

    fn bindings(&self) -> Vec<&Binding> {
        match self {
            Self::Scope { locals, .. } => locals
                .iter()
                .filter(|binding| operations::model::needs_cleanup(binding))
                .collect(),
            Self::Protocol { parameters, .. } => parameters
                .iter()
                .filter(|binding| operations::model::needs_cleanup(binding))
                .collect(),
            Self::Aggregate { fields, .. } => fields.iter().map(|(_, binding)| binding).collect(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum GeneratedCleanupDisposition {
    // The unchanged lifecycle proves moves, not another release or target frame.
    CacheTransfer,
    InlineMetadata,
    DependencyDrops(Vec<GeneratedCleanupTargetSlot>),
    Uncovered,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct GeneratedCleanupSiteCoverage {
    source: GeneratedCleanupNode,
    disposition: GeneratedCleanupDisposition,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct GeneratedCleanupStackJoin {
    wrapper: String,
    inner_cache_type: String,
    transfers: [Site; 3],
    option_map_transfer: OptionMapTransferData,
    readiness: CleanupData,
    paths: Vec<stack::CacheCleanupPath>,
    wrapper_drops: Vec<DropDutyData>,
    cache_target_slots: Vec<GeneratedCleanupTargetSlot>,
    source_sites: Vec<GeneratedCleanupSiteCoverage>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct GeneratedCleanupStackPath {
    // Actual caller/coordinator/staging/dispatcher frames; no returned
    // generated validator or pending constructor survives a serial release.
    source_prefix: Vec<StackSourceFrame>,
    generated_frames: Vec<stack::SourceStackFrame>,
    generated_calls: Vec<Site>,
    // Source default-drop composition, not additional numeric frame claims.
    aggregate_owners: Vec<(String, Option<u64>)>,
    slot: GeneratedCleanupTargetSlot,
}

fn cleanup_target_slot(
    phase: GeneratedCleanupPhase,
    operation: GeneratedCleanupOperation,
) -> GeneratedCleanupTargetSlot {
    GeneratedCleanupTargetSlot {
        phase,
        operation,
        exits: ["normal", "returned_error", "unwind"],
        target_bytes: None,
        target_binding: None,
    }
}

fn generated_cleanup_phase(path: &stack::CacheCleanupPath) -> stack::SourceDependencyPhase {
    match path.kind {
        stack::CacheCleanupKind::ReturnedNone => stack::SourceDependencyPhase::ReturnedNone {
            trigger: path.trigger.clone(),
        },
        stack::CacheCleanupKind::Unwind => stack::SourceDependencyPhase::Unwind {
            trigger: path.trigger.clone(),
        },
    }
}

fn cache_drop_boundary(
    drop: &stack::CacheCleanupDuty,
    path: &stack::CacheCleanupPath,
    boundaries: &[stack::SourceDependencyStackBoundary],
) -> Result<stack::SourceDependencyStackBoundary, Refusal> {
    let phase = generated_cleanup_phase(path);
    let mut candidates = boundaries.iter().filter(|boundary| {
        boundary.site == drop.site && boundary.phase == phase
            && matches!(&boundary.operation, stack::SourceDependencyOperation::CacheDrop { field, program }
                if *field == drop.field && *program == drop.program)
    });
    let boundary = candidates.next().ok_or(Refusal::IncompleteSource)?;
    if candidates.next().is_some() {
        return Err(Refusal::IncompleteSource);
    }
    Ok(boundary.clone())
}

fn generated_cache_target_slots(
    row: &GeneratedStorageSchedule,
    paths: &[stack::CacheCleanupPath],
    boundaries: &[stack::SourceDependencyStackBoundary],
) -> Result<Vec<GeneratedCleanupTargetSlot>, Refusal> {
    let dispatch = row
        .dispatch
        .as_ref()
        .map_err(|_error| Refusal::IncompleteSource)?;
    let (owner, marker, roots) = dispatch.association();
    let (factory_root, validation_root) = row.schedule.roots();
    let mut releases = dispatch
        .release_roster()
        .filter(|(released_owner, released_marker)| {
            *released_owner == owner && *released_marker == marker
        });
    if owner != row.owner
        || marker != row.marker
        || roots != [factory_root, validation_root]
        || releases.next().is_none()
        || releases.next().is_some()
    {
        return Err(Refusal::IncompleteSource);
    }
    generated_field_target_slots(
        paths,
        boundaries,
        &row.lifecycle.wrapper_drop,
        dispatch.root_calls(),
    )
}

fn generated_field_target_slots(
    paths: &[stack::CacheCleanupPath],
    boundaries: &[stack::SourceDependencyStackBoundary],
    wrapper_drops: &[DropDutyData],
    calls: [operations::source_syntax::OriginalCall; 2],
) -> Result<Vec<GeneratedCleanupTargetSlot>, Refusal> {
    let mut slots = Vec::new();
    for path in paths {
        validate_cleanup_covered_by_wrapper(&path.initialized_fields, &path.drops, wrapper_drops)
            .map_err(|_error| Refusal::IncompleteSource)?;
        for drop in &path.drops {
            slots.push(cleanup_target_slot(
                GeneratedCleanupPhase::Existing(cache_drop_boundary(drop, path, boundaries)?),
                GeneratedCleanupOperation::CacheField(DropDutyData {
                    field: drop.field.clone(),
                    program: drop.program.clone(),
                    site: drop.site.clone(),
                }),
            ));
        }
    }
    let [factory, validation] = calls;
    for drop in wrapper_drops {
        slots.push(cleanup_target_slot(
            GeneratedCleanupPhase::DispatcherRelease {
                factory: factory.clone(),
                validation: validation.clone(),
            },
            GeneratedCleanupOperation::CacheField(drop.clone()),
        ));
    }
    Ok(slots)
}

fn check_cleanup_release_source(
    row: &GeneratedStorageSchedule,
    paths: &[stack::CacheCleanupPath],
) -> Result<(), Refusal> {
    let fields = row.schedule.initializers().collect::<Vec<_>>();
    let wrapper = fields
        .iter()
        .map(|(field, program, site, _)| DropDutyData {
            field: (*field).to_owned(),
            program: (*program).to_owned(),
            site: (*site).clone(),
        })
        .collect::<Vec<_>>();
    if row.lifecycle.wrapper_drop != wrapper || row.cleanup.field_releases.len() != fields.len() {
        return Err(Refusal::IncompleteSource);
    }
    for (release, (field, program, initializer, completed)) in
        row.cleanup.field_releases.iter().zip(fields)
    {
        if release.wrapper != row.schedule.wrapper()
            || release.field != field
            || release.program != program
            || release.initializer != *initializer
            || release.completed_siblings.as_slice() != completed
            || release.wrapper_drop
                != (DropDutyData {
                    field: field.to_owned(),
                    program: program.to_owned(),
                    site: initializer.clone(),
                })
        {
            return Err(Refusal::IncompleteSource);
        }
        for (kind, trigger, initialized, drops) in [
            (
                stack::CacheCleanupKind::ReturnedNone,
                &release.partial_path,
                &release.partial_initialized_fields,
                &release.partial_drops,
            ),
            (
                stack::CacheCleanupKind::Unwind,
                &release.unwind_path,
                &release.unwind_initialized_fields,
                &release.unwind_drops,
            ),
        ] {
            let mut candidates = paths
                .iter()
                .filter(|path| path.kind == kind && path.trigger == *trigger);
            let path = candidates.next().ok_or(Refusal::IncompleteSource)?;
            if candidates.next().is_some()
                || path.initialized_fields != *initialized
                || path.drops != *drops
                || path.initialized_fields != release.completed_siblings
                || (kind == stack::CacheCleanupKind::ReturnedNone
                    && path.initializer.as_ref() != Some(initializer))
            {
                return Err(Refusal::IncompleteSource);
            }
        }
    }
    Ok(())
}

fn generated_cleanup_source_node(op: &operations::model::Op) -> Option<GeneratedCleanupNode> {
    use operations::model::Kind;
    match &op.kind {
        Kind::Scope { locals, .. } if locals.iter().any(operations::model::needs_cleanup) => {
            Some(GeneratedCleanupNode::Scope {
                site: op.site.clone(),
                locals: locals.clone(),
            })
        }
        Kind::Callback { parameters, .. } | Kind::Iterate { parameters, .. }
            if parameters.iter().any(operations::model::needs_cleanup) =>
        {
            Some(GeneratedCleanupNode::Protocol {
                site: op.site.clone(),
                parameters: parameters.clone(),
            })
        }
        Kind::Construct {
            fields,
            cleanup: Some(operations::Primitive::Cleanup),
        } => Some(GeneratedCleanupNode::Aggregate {
            site: op.site.clone(),
            result: op.value.clone(),
            fields: fields
                .iter()
                .map(|(field, value)| (field.clone(), value.value.clone()))
                .collect(),
        }),
        Kind::Value(_)
        | Kind::Scope { .. }
        | Kind::Bind { .. }
        | Kind::Evaluate(..)
        | Kind::ScalarTest(..)
        | Kind::Choice { .. }
        | Kind::ShortCircuit(..)
        | Kind::Call { .. }
        | Kind::Primitive { .. }
        | Kind::Service(_)
        | Kind::Iterate { .. }
        | Kind::Callback { .. }
        | Kind::Construct { .. }
        | Kind::Exit(..) => None,
    }
}

fn generated_cleanup_source_nodes(
    recipe: &operations::model::Recipe,
    paths: &[stack::SourceStackActivePath],
) -> Result<Vec<GeneratedCleanupNode>, Refusal> {
    let selected = paths
        .iter()
        .flat_map(|path| &path.duties)
        .filter(|duty| matches!(&duty.kind, stack::SourceStackDutyKind::Cleanup))
        .map(|duty| duty.site.clone())
        .collect::<BTreeSet<_>>();
    let mut nodes: BTreeMap<Site, Vec<GeneratedCleanupNode>> = BTreeMap::new();
    for site in &selected {
        let function = recipe
            .functions
            .get(&site.function)
            .ok_or(Refusal::IncompleteSource)?;
        operations::model::walk(&function.body, &mut |op| {
            if op.site == *site
                && let Some(node) = generated_cleanup_source_node(op)
            {
                nodes.entry(site.clone()).or_default().push(node);
            }
            Ok(())
        })
        .map_err(|_error| Refusal::IncompleteSource)?;
    }
    selected
        .into_iter()
        .map(|site| {
            let candidates = nodes.remove(&site).ok_or(Refusal::IncompleteSource)?;
            let [node] = candidates.as_slice() else {
                return Err(Refusal::IncompleteSource);
            };
            Ok(node.clone())
        })
        .collect()
}

fn inline_cleanup_type(ty: &Ty) -> bool {
    match ty {
        Ty::Bool | Ty::Scalar | Ty::Unit => true,
        Ty::Option(inner) => inline_cleanup_type(inner),
        Ty::Tuple(fields) => fields.iter().all(inline_cleanup_type),
        Ty::Value
        | Ty::String
        | Ty::Number
        | Ty::Map
        | Ty::Array
        | Ty::Regex
        | Ty::Input
        | Ty::Cache(_)
        | Ty::LazyRegex(_)
        | Ty::Iterator(_)
        | Ty::Callback(_)
        | Ty::Named(_) => false,
    }
}

fn external_cleanup_type(ty: &Ty) -> bool {
    match ty {
        Ty::Value | Ty::String | Ty::Number | Ty::Map | Ty::Array | Ty::Regex | Ty::Input => true,
        Ty::Option(inner) => external_cleanup_type(inner) || inline_cleanup_type(inner),
        Ty::Tuple(fields) => fields
            .iter()
            .all(|field| external_cleanup_type(field) || inline_cleanup_type(field)),
        // Neither arbitrary nominal names nor Auctioneer-owned cache bodies
        // are hidden in a dependency whole-operation slot.
        Ty::Bool
        | Ty::Scalar
        | Ty::Cache(_)
        | Ty::LazyRegex(_)
        | Ty::Iterator(_)
        | Ty::Callback(_)
        | Ty::Named(_)
        | Ty::Unit => false,
    }
}

fn generated_cleanup_disposition(
    node: &GeneratedCleanupNode,
    transfers: &[Site; 3],
    map: &OptionMapTransferData,
) -> GeneratedCleanupDisposition {
    if transfers.contains(node.site()) || map.site == *node.site() {
        return GeneratedCleanupDisposition::CacheTransfer;
    }
    if matches!(node, GeneratedCleanupNode::Aggregate { result, .. }
        if matches!(&result.ty, Ty::Cache(_) | Ty::Named(_) | Ty::Callback(_) | Ty::LazyRegex(_)))
    {
        return GeneratedCleanupDisposition::Uncovered;
    }
    let mut slots = Vec::new();
    for binding in node.bindings() {
        if binding.borrowed || inline_cleanup_type(&binding.ty) {
            continue;
        }
        if !external_cleanup_type(&binding.ty) {
            return GeneratedCleanupDisposition::Uncovered;
        }
        slots.push(cleanup_target_slot(
            GeneratedCleanupPhase::SourceExit(node.site().clone()),
            GeneratedCleanupOperation::DependencyValue {
                binding: binding.clone(),
                owner: binding.ty.clone(),
            },
        ));
    }
    if slots.is_empty() {
        GeneratedCleanupDisposition::InlineMetadata
    } else {
        GeneratedCleanupDisposition::DependencyDrops(slots)
    }
}

fn derive_generated_cleanup_stack_join(
    row: &GeneratedStorageSchedule,
    recipe: &operations::model::Recipe,
) -> Result<GeneratedCleanupStackJoin, Refusal> {
    let stack_data = row
        .stack
        .as_ref()
        .map_err(|_error| Refusal::IncompleteSource)?;
    if stack::generated_stack_data(recipe, &row.schedule).as_ref() != Ok(stack_data) {
        return Err(Refusal::IncompleteSource);
    }
    let lifecycle = row
        .schedule
        .generated_field_lifecycle(recipe)
        .map_err(|_error| Refusal::IncompleteSource)?;
    if GeneratedFieldLifecycleData::from_source(&lifecycle) != row.lifecycle {
        return Err(Refusal::IncompleteSource);
    }
    check_option_map_transfer(row.schedule.wrapper(), &row.lifecycle)
        .map_err(|_error| Refusal::IncompleteSource)?;
    let paths = stack_data
        .cache_cleanup_paths()
        .map_err(|_error| Refusal::IncompleteSource)?;
    check_cleanup_release_source(row, &paths)?;
    let boundaries = stack_data
        .source_dependency_stack_boundaries()
        .map_err(|_error| Refusal::IncompleteSource)?;
    let cache_target_slots = generated_cache_target_slots(row, &paths, &boundaries)?;
    let source_sites = generated_cleanup_source_nodes(recipe, &stack_data.source_active_paths())?
        .into_iter()
        .map(|source| GeneratedCleanupSiteCoverage {
            disposition: generated_cleanup_disposition(
                &source,
                &row.lifecycle.transfers,
                &row.lifecycle.option_map_transfer,
            ),
            source,
        })
        .collect();
    Ok(GeneratedCleanupStackJoin {
        wrapper: row.schedule.wrapper().to_owned(),
        inner_cache_type: row.lifecycle.option_map_transfer.inner_cache_type.clone(),
        transfers: row.lifecycle.transfers.clone(),
        option_map_transfer: row.lifecycle.option_map_transfer.clone(),
        readiness: row.lifecycle.initial_readiness.clone(),
        paths,
        wrapper_drops: row.lifecycle.wrapper_drop.clone(),
        cache_target_slots,
        source_sites,
    })
}

fn generated_cleanup_retained_frames(
    owner: &StructuralStackOwnerSource,
    boundary: &stack::SourceDependencyStackBoundary,
) -> Result<(Vec<stack::SourceStackFrame>, Vec<Site>), Refusal> {
    let trigger = match &boundary.phase {
        stack::SourceDependencyPhase::ReturnedNone { trigger }
        | stack::SourceDependencyPhase::Unwind { trigger } => trigger,
        stack::SourceDependencyPhase::Operation => return Err(Refusal::IncompleteSource),
    };
    let mut edges = owner
        .generated_call_edges
        .iter()
        .filter(|edge| edge.site.function == owner.roots[0] && edge.target == trigger.function);
    let edge = edges.next().ok_or(Refusal::IncompleteSource)?;
    if edges.next().is_some() {
        return Err(Refusal::IncompleteSource);
    }
    let frames = vec![
        stack::SourceStackFrame::Function(owner.roots[0]),
        stack::SourceStackFrame::Function(trigger.function),
    ];
    let calls = vec![edge.site.clone()];
    let mut retained = owner
        .generated_active_paths
        .iter()
        .filter(|path| path.frames == frames && path.calls == calls && path.duties.is_empty());
    if retained.next().is_none() || retained.next().is_some() {
        return Err(Refusal::IncompleteSource);
    }
    Ok((frames, calls))
}

fn compose_generated_cleanup_paths(
    owner: &StructuralStackOwnerSource,
    context: &GeneratedStackPathContext<'_>,
) -> Result<Vec<GeneratedCleanupStackPath>, Refusal> {
    let prefix = compose_generated_source_prefix(
        context,
        &owner.dispatch_function,
        &owner.dispatch_forwarding_call,
        &owner.dispatch_release_roster,
    )?;
    let join = &owner.cleanup_join;
    let mut paths = Vec::new();
    for slot in &join.cache_target_slots {
        let (generated_frames, generated_calls, aggregate_owners) = match &slot.phase {
            GeneratedCleanupPhase::Existing(boundary) => {
                let (frames, calls) = generated_cleanup_retained_frames(owner, boundary)?;
                (frames, calls, Vec::new())
            }
            GeneratedCleanupPhase::DispatcherRelease {
                factory,
                validation,
            } => {
                if [factory, validation] != owner.dispatch_root_calls.each_ref() {
                    return Err(Refusal::IncompleteSource);
                }
                (
                    Vec::new(),
                    Vec::new(),
                    vec![
                        (join.wrapper.clone(), None),
                        (join.inner_cache_type.clone(), None),
                    ],
                )
            }
            GeneratedCleanupPhase::SourceExit(_) => return Err(Refusal::IncompleteSource),
        };
        paths.push(GeneratedCleanupStackPath {
            source_prefix: prefix.clone(),
            generated_frames,
            generated_calls,
            aggregate_owners,
            slot: slot.clone(),
        });
    }
    for coverage in &join.source_sites {
        if let GeneratedCleanupDisposition::DependencyDrops(slots) = &coverage.disposition {
            for generated in &owner.generated_active_paths {
                if !generated.duties.iter().any(|duty| {
                    duty.site == *coverage.source.site()
                        && matches!(&duty.kind, stack::SourceStackDutyKind::Cleanup)
                }) {
                    continue;
                }
                for slot in slots {
                    paths.push(GeneratedCleanupStackPath {
                        source_prefix: prefix.clone(),
                        generated_frames: generated.frames.clone(),
                        generated_calls: generated.calls.clone(),
                        aggregate_owners: Vec::new(),
                        slot: slot.clone(),
                    });
                }
            }
        }
    }
    Ok(paths)
}

fn source_cache_transfer_matches(
    source: &GeneratedCleanupNode,
    join: &GeneratedCleanupStackJoin,
) -> bool {
    if source.site() == &join.option_map_transfer.site {
        return matches!(source, GeneratedCleanupNode::Protocol { parameters, .. }
            if matches!(parameters.as_slice(), [parameter] if parameter == &join.option_map_transfer.payload));
    }
    let GeneratedCleanupNode::Aggregate {
        site,
        result,
        fields,
    } = source
    else {
        return false;
    };
    if *site == join.transfers[0] {
        return result.ty == Ty::Cache(join.inner_cache_type.clone())
            && !result.borrowed
            && fields.len() == join.wrapper_drops.len()
            && fields
                .iter()
                .zip(&join.wrapper_drops)
                .all(|((field, binding), drop)| {
                    *field == drop.field
                        && !binding.borrowed
                        && binding.ty == Ty::Cache("regex_automata::meta::Cache".to_owned())
                });
    }
    if *site == join.transfers[1] {
        return result.ty == Ty::Option(Box::new(Ty::Cache(join.inner_cache_type.clone())))
            && !result.borrowed
            && matches!(fields.as_slice(), [(field, value)]
                if field == "Some" && value.ty == Ty::Cache(join.inner_cache_type.clone()) && !value.borrowed);
    }
    *site == join.transfers[2]
        && result.ty == Ty::Cache(join.wrapper.clone())
        && !result.borrowed
        && matches!(fields.as_slice(), [(field, value)]
            if field == "__inner" && *value == join.option_map_transfer.destination)
}

fn check_generated_cleanup_site_roster(owner: &StructuralStackOwnerSource) -> Result<(), Refusal> {
    let source_sites = owner
        .generated_active_paths
        .iter()
        .flat_map(|path| &path.duties)
        .filter(|duty| matches!(&duty.kind, stack::SourceStackDutyKind::Cleanup))
        .map(|duty| duty.site.clone())
        .collect::<BTreeSet<_>>();
    let join = &owner.cleanup_join;
    let retained_sites = join
        .source_sites
        .iter()
        .map(|coverage| coverage.source.site().clone())
        .collect::<BTreeSet<_>>();
    if source_sites != retained_sites || retained_sites.len() != join.source_sites.len() {
        return Err(Refusal::IncompleteSource);
    }
    for coverage in &join.source_sites {
        if (matches!(
            &coverage.disposition,
            GeneratedCleanupDisposition::CacheTransfer
        ) && !source_cache_transfer_matches(&coverage.source, join))
            || coverage.disposition
                != generated_cleanup_disposition(
                    &coverage.source,
                    &join.transfers,
                    &join.option_map_transfer,
                )
        {
            return Err(Refusal::IncompleteSource);
        }
    }
    let slots = generated_field_target_slots(
        &join.paths,
        &owner.source_dependency_boundaries,
        &join.wrapper_drops,
        owner.dispatch_root_calls.clone(),
    )?;
    if slots != join.cache_target_slots {
        return Err(Refusal::IncompleteSource);
    }
    Ok(())
}

fn generated_cleanup_site_is_covered(owner: &StructuralStackOwnerSource, site: &Site) -> bool {
    owner.cleanup_join.source_sites.iter().any(|coverage| {
        coverage.source.site() == site
            && !matches!(
                &coverage.disposition,
                GeneratedCleanupDisposition::Uncovered
            )
    })
}

fn structural_stack_callback_roots(
    owners: &[StructuralStackOwnerSource],
) -> Vec<(String, String, usize)> {
    owners
        .iter()
        .map(|owner| {
            (
                owner.owner.clone(),
                owner.marker.clone(),
                owner.dispatch_roots[1],
            )
        })
        .collect()
}

fn compose_input_stack_formula(
    input: &stack::InputStackData,
    coordinator: &stack::CoordinatorStackData,
) -> Result<(stack::InputSymbolicFormula, Vec<&'static str>), Refusal> {
    let formula = input
        .symbolic_formula()
        .map_err(|_error| Refusal::IncompleteSource)?;
    let mut input_paths = coordinator
        .active_paths
        .iter()
        .filter(|path| path.site == "measure_input");
    let input_path = input_paths.next().ok_or(Refusal::IncompleteSource)?;
    let (root, prefix) = input_path
        .frames
        .split_last()
        .ok_or(Refusal::IncompleteSource)?;
    if input_paths.next().is_some() || Some(*root) != formula.root_function() {
        return Err(Refusal::IncompleteSource);
    }
    Ok((formula, prefix.to_vec()))
}

fn derive_structural_stack_owner_source(
    row: &GeneratedStorageSchedule,
    context: &GeneratedStackPathContext<'_>,
    recipe: &operations::model::Recipe,
) -> Result<StructuralStackOwnerSource, Refusal> {
    let stack_data = row
        .stack
        .as_ref()
        .map_err(|_error| Refusal::IncompleteSource)?;
    let dispatch = row
        .dispatch
        .as_ref()
        .map_err(|_error| Refusal::IncompleteSource)?;
    let roots = row.schedule.roots();
    let cleanup_paths = stack_data
        .cache_cleanup_paths()
        .map_err(|_error| Refusal::IncompleteSource)?;
    let partial_cleanup_paths = cleanup_paths
        .iter()
        .filter(|path| path.kind == stack::CacheCleanupKind::ReturnedNone)
        .count();
    let unwind_cleanup_paths = cleanup_paths
        .iter()
        .filter(|path| path.kind == stack::CacheCleanupKind::Unwind)
        .count();
    let initializer_count = row.schedule.initializers().count();
    let source_dependency_boundaries = stack_data
        .source_dependency_stack_boundaries()
        .map_err(|_error| Refusal::IncompleteSource)?;
    let expected_unwind_count = initializer_count
        .checked_add(1)
        .ok_or(Refusal::IncompleteSource)?;
    if partial_cleanup_paths != row.cleanup.partial_return_paths
        || unwind_cleanup_paths != row.cleanup.unwind_paths
        || partial_cleanup_paths != initializer_count
        || unwind_cleanup_paths != expected_unwind_count
    {
        return Err(Refusal::IncompleteSource);
    }
    let association = dispatch.association();
    let mut generated_roots = stack_data.roots().to_vec();
    generated_roots.sort_unstable();
    let mut dispatch_release_roster = dispatch
        .release_roster()
        .map(|(owner, marker)| (owner.to_owned(), marker.to_owned()))
        .collect::<Vec<_>>();
    dispatch_release_roster.sort();
    let dispatch_root_calls = dispatch.root_calls();
    let generated_active_paths = stack_data.source_active_paths();
    let composed_paths = compose_generated_stack_paths(
        context,
        dispatch.dispatcher_identity(),
        association.2,
        &dispatch_root_calls,
        &generated_active_paths,
        dispatch.caller_forwarding(),
        &dispatch_release_roster,
    )?;
    let cleanup_join = derive_generated_cleanup_stack_join(row, recipe)?;
    let mut source = StructuralStackOwnerSource {
        owner: row.owner.clone(),
        marker: row.marker.clone(),
        roots: [roots.0, roots.1],
        generated_roots,
        function_frames: stack_data.function_frames().collect(),
        generated_call_edges: stack_data.source_call_edges(),
        generated_active_paths,
        composed_paths,
        target_frames_unavailable: stack_data.target_frames_unavailable(),
        cache_initializers: initializer_count,
        partial_cleanup_paths,
        unwind_cleanup_paths,
        source_dependency_boundaries,
        cleanup_join,
        cleanup_stack_paths: Vec::new(),
        dispatch_owner: association.0.to_owned(),
        dispatch_marker: association.1.to_owned(),
        dispatch_function: dispatch.dispatcher_identity().to_owned(),
        dispatch_roots: association.2,
        dispatch_forwarding_call: dispatch.caller_forwarding().clone(),
        dispatch_root_calls,
        dispatch_frame_unavailable: dispatch.caller_frame_unavailable(),
        dispatch_release_roster,
    };
    source.cleanup_stack_paths = compose_generated_cleanup_paths(&source, context)?;
    Ok(source)
}

fn compose_generated_stack_paths(
    context: &GeneratedStackPathContext<'_>,
    dispatcher: &str,
    roots: [usize; 2],
    dispatch_calls: &[operations::source_syntax::OriginalCall; 2],
    generated_paths: &[stack::SourceStackActivePath],
    forwarding: &operations::source_syntax::OriginalCall,
    arms: &[(String, String)],
) -> Result<Vec<GeneratedStackSourcePath>, Refusal> {
    let mut callbacks = context
        .coordinator
        .active_paths
        .iter()
        .filter(|path| path.site == "validation_callback");
    let callback = callbacks.next().ok_or(Refusal::IncompleteSource)?;
    if callbacks.next().is_some()
        || generated_paths.is_empty()
        || context.caller_admission_calls.is_empty()
    {
        return Err(Refusal::IncompleteSource);
    }

    let source_prefix = compose_generated_source_prefix(context, dispatcher, forwarding, arms)?;
    context
        .caller_admission_calls
        .iter()
        .flat_map(|(caller_function, caller_call)| {
            generated_paths
                .iter()
                .map(move |path| (caller_function, caller_call, path))
        })
        .map(|(caller_function, caller_call, path)| {
            let Some(stack::SourceStackFrame::Function(root)) = path.frames.first() else {
                return Err(Refusal::IncompleteSource);
            };
            let Some(call_index) = roots.iter().position(|candidate| candidate == root) else {
                return Err(Refusal::IncompleteSource);
            };
            Ok(GeneratedStackSourcePath {
                caller_function: caller_function.clone(),
                caller_admission_call: caller_call.clone(),
                coordinator_frames: callback.frames.clone(),
                source_prefix: source_prefix.clone(),
                coordinator_budget_call: context.coordinator_budget_call.clone(),
                budget_validation_call: context.budget_validation_call.clone(),
                coordinator_dispatch_call: context.coordinator_dispatch_call.clone(),
                dispatcher: dispatcher.to_owned(),
                dispatch_call: dispatch_calls
                    .get(call_index)
                    .ok_or(Refusal::IncompleteSource)?
                    .clone(),
                generated_root: *root,
                generated_path: path.clone(),
            })
        })
        .collect()
}

fn find_coordinator_dispatch_call(
    coordinator_rows: &[(String, Vec<operations::source_syntax::OriginalCall>)],
) -> Result<operations::source_syntax::OriginalCall, Refusal> {
    let mut matches = coordinator_rows
        .iter()
        .filter(|(function, _)| function == "Native::validate_native_parameters")
        .flat_map(|(_, function_calls)| function_calls)
        .filter(|call| {
            if call.function != "Native::validate_native_parameters" {
                return false;
            }
            let Ok(path) = syn::parse_str::<syn::ExprPath>(&call.callee) else {
                return false;
            };
            path.qself.is_none()
                && path.path.leading_colon.is_none()
                && path
                    .path
                    .segments
                    .iter()
                    .map(|segment| segment.ident.to_string())
                    .eq(["super", "staging", "validate_native"])
        });
    let call = matches.next().ok_or(Refusal::IncompleteSource)?.clone();
    if matches.next().is_some() {
        return Err(Refusal::IncompleteSource);
    }
    Ok(call)
}

fn find_coordinator_input_call(
    coordinator_rows: &[(String, Vec<operations::source_syntax::OriginalCall>)],
) -> Result<operations::source_syntax::OriginalCall, Refusal> {
    let mut matches = coordinator_rows
        .iter()
        .filter(|(function, _)| function == "Native::validate_native_parameters")
        .flat_map(|(_, function_calls)| function_calls)
        .filter(|call| {
            call.function == "Native::validate_native_parameters"
                && call.callee == "measure_schema_input"
        });
    let call = matches.next().ok_or(Refusal::IncompleteSource)?.clone();
    if matches.next().is_some() {
        return Err(Refusal::IncompleteSource);
    }
    Ok(call)
}

fn find_coordinator_budget_call(
    coordinator_rows: &[(String, Vec<operations::source_syntax::OriginalCall>)],
) -> Result<operations::source_syntax::OriginalCall, Refusal> {
    let mut matches = coordinator_rows
        .iter()
        .filter(|(function, _)| function == "Native::validate_native_parameters")
        .flat_map(|(_, function_calls)| function_calls)
        .filter(|call| {
            call.function == "Native::validate_native_parameters"
                && call.callee == "evaluate"
                && call.receiver.as_deref() == Some("budget")
        });
    let call = matches.next().ok_or(Refusal::IncompleteSource)?.clone();
    if matches.next().is_some() {
        return Err(Refusal::IncompleteSource);
    }
    Ok(call)
}

fn find_budget_validation_call(
    coordinator_rows: &[(String, Vec<operations::source_syntax::OriginalCall>)],
) -> Result<operations::source_syntax::OriginalCall, Refusal> {
    let mut matches = coordinator_rows
        .iter()
        .filter(|(function, _)| function == "Budget::SchemaWorkBudget::evaluate")
        .flat_map(|(_, function_calls)| function_calls)
        .filter(|call| {
            call.function == "Budget::SchemaWorkBudget::evaluate"
                && call.callee == "validate"
                && call.receiver.is_none()
        });
    let call = matches.next().ok_or(Refusal::IncompleteSource)?.clone();
    if matches.next().is_some() {
        return Err(Refusal::IncompleteSource);
    }
    Ok(call)
}

fn check_exchange_caller_source(
    composition: &StructuralStackSourceComposition,
    caller: &work::CallerInspection,
) -> Result<(), Refusal> {
    let expected = caller
        .contract
        .as_ref()
        .map_err(|_error| Refusal::IncompleteSource)?;
    let mut expected_functions = caller.functions.keys().cloned().collect::<Vec<_>>();
    expected_functions.sort();
    let mut expected_admission_calls = caller
        .functions
        .iter()
        .flat_map(|(function, calls)| {
            calls
                .iter()
                .filter(|call| call.callee == "validate_native_parameters")
                .map(|call| (function.clone(), call.clone()))
        })
        .collect::<Vec<_>>();
    expected_admission_calls
        .sort_by(|left, right| (&left.0, left.1.ordinal).cmp(&(&right.0, right.1.ordinal)));
    if !composition.caller_contract_present
        || composition.caller_contract != *expected
        || composition.caller_functions != expected_functions
        || composition.caller_admission_calls != expected_admission_calls
    {
        return Err(Refusal::IncompleteSource);
    }
    Ok(())
}

fn check_source_generated_stack_rosters(
    composition: &StructuralStackSourceComposition,
    schedules: &[GeneratedStorageSchedule],
    histories: &work::SourceHistories,
) -> Result<(), Refusal> {
    let schedule_by_identity = schedules
        .iter()
        .map(|schedule| {
            (
                (schedule.owner.as_str(), schedule.marker.as_str()),
                schedule,
            )
        })
        .collect::<BTreeMap<_, _>>();
    if schedule_by_identity.len() != schedules.len() || schedules.len() != composition.owners.len()
    {
        return Err(Refusal::IncompleteSource);
    }

    let mut seen = BTreeSet::new();
    for owner in &composition.owners {
        let identity = (owner.owner.as_str(), owner.marker.as_str());
        if !seen.insert(identity) {
            return Err(Refusal::IncompleteSource);
        }
        let schedule = schedule_by_identity
            .get(&identity)
            .ok_or(Refusal::IncompleteSource)?;
        check_source_generated_stack_owner(owner, schedule, composition, histories)?;
    }
    Ok(())
}

fn check_source_generated_stack_owner(
    owner: &StructuralStackOwnerSource,
    schedule: &GeneratedStorageSchedule,
    composition: &StructuralStackSourceComposition,
    histories: &work::SourceHistories,
) -> Result<(), Refusal> {
    let stack_data = schedule
        .stack
        .as_ref()
        .map_err(|_error| Refusal::IncompleteSource)?;
    let expected = stack_data
        .source_dependency_stack_boundaries()
        .map_err(|_error| Refusal::IncompleteSource)?;
    let expected_function_frames = stack_data.function_frames().collect::<Vec<_>>();
    let expected_call_edges = stack_data.source_call_edges();
    let expected_active_paths = stack_data.source_active_paths();
    let dispatch = schedule
        .dispatch
        .as_ref()
        .map_err(|_error| Refusal::IncompleteSource)?;
    let (dispatch_owner, dispatch_marker, dispatch_roots) = dispatch.association();
    let dispatch_root_calls = dispatch.root_calls();
    let path_context = GeneratedStackPathContext {
        coordinator: &composition.coordinator_stack,
        caller_prefix: &composition.caller_native_prefix,
        validation_prefix: &composition.validation_source_prefix,
        caller_admission_calls: &composition.caller_admission_calls,
        coordinator_budget_call: &composition.coordinator_budget_call,
        budget_validation_call: &composition.budget_validation_call,
        coordinator_dispatch_call: &composition.coordinator_dispatch_call,
    };
    let recipe = generated_cleanup_recipe(&owner.owner, &owner.marker, histories)?;
    let expected_cleanup = derive_generated_cleanup_stack_join(schedule, recipe)?;
    let expected_cleanup_paths = compose_generated_cleanup_paths(owner, &path_context)?;
    let mut expected_release_roster = dispatch
        .release_roster()
        .map(|(release_owner, marker)| (release_owner.to_owned(), marker.to_owned()))
        .collect::<Vec<_>>();
    expected_release_roster.sort();
    let expected_composed_paths = compose_generated_stack_paths(
        &path_context,
        dispatch.dispatcher_identity(),
        dispatch_roots,
        &dispatch_root_calls,
        &expected_active_paths,
        dispatch.caller_forwarding(),
        &expected_release_roster,
    )?;
    if expected.is_empty()
        || owner.source_dependency_boundaries != expected
        || expected_active_paths.is_empty()
        || owner.function_frames != expected_function_frames
        || owner.target_frames_unavailable != stack_data.target_frames_unavailable()
        || owner.generated_call_edges != expected_call_edges
        || owner.generated_active_paths != expected_active_paths
        || owner.composed_paths != expected_composed_paths
        || owner.cleanup_join != expected_cleanup
        || owner.cleanup_stack_paths != expected_cleanup_paths
        || owner.dispatch_owner != dispatch_owner
        || owner.dispatch_marker != dispatch_marker
        || owner.dispatch_function != dispatch.dispatcher_identity()
        || owner.dispatch_roots != dispatch_roots
        || owner.dispatch_forwarding_call != *dispatch.caller_forwarding()
        || owner.dispatch_root_calls != dispatch.root_calls()
        || owner.dispatch_frame_unavailable != dispatch.caller_frame_unavailable()
        || owner.dispatch_release_roster != expected_release_roster
    {
        return Err(Refusal::IncompleteSource);
    }
    Ok(())
}

fn check_coordinator_source_call_roster(
    composition: &StructuralStackSourceComposition,
) -> Result<(), Refusal> {
    let mut coordinator_names = BTreeSet::new();
    for (function, calls) in &composition.coordinator_calls {
        if function.is_empty() || !coordinator_names.insert(function.clone()) {
            return Err(Refusal::IncompleteSource);
        }
        if calls
            .iter()
            .any(|call| call.function.as_str() != function.as_str())
            || calls.windows(2).any(|pair| {
                pair.first()
                    .zip(pair.get(1))
                    .is_some_and(|(previous, current)| previous.ordinal >= current.ordinal)
            })
        {
            return Err(Refusal::IncompleteSource);
        }
    }
    if ![
        "Native::validate_native_parameters",
        "Input::measure_schema_input",
        "JsonSize::serialized_json_bytes",
    ]
    .into_iter()
    .all(|required| coordinator_names.contains(required))
        || find_coordinator_dispatch_call(&composition.coordinator_calls)?
            != composition.coordinator_dispatch_call
        || find_coordinator_input_call(&composition.coordinator_calls)?
            != composition.coordinator_input_call
        || find_coordinator_budget_call(&composition.coordinator_calls)?
            != composition.coordinator_budget_call
        || find_budget_validation_call(&composition.coordinator_calls)?
            != composition.budget_validation_call
    {
        return Err(Refusal::IncompleteSource);
    }
    Ok(())
}

fn check_generated_owner_stack_rosters(
    composition: &StructuralStackSourceComposition,
    expected_roster: &BTreeSet<(String, String)>,
) -> Result<(), Refusal> {
    for owner in &composition.owners {
        check_generated_cleanup_site_roster(owner)?;
        let context = GeneratedStackPathContext {
            coordinator: &composition.coordinator_stack,
            caller_admission_calls: &composition.caller_admission_calls,
            coordinator_budget_call: &composition.coordinator_budget_call,
            budget_validation_call: &composition.budget_validation_call,
            coordinator_dispatch_call: &composition.coordinator_dispatch_call,
            caller_prefix: &composition.caller_native_prefix,
            validation_prefix: &composition.validation_source_prefix,
        };
        let prefix = compose_generated_source_prefix(
            &context,
            &owner.dispatch_function,
            &owner.dispatch_forwarding_call,
            &owner.dispatch_release_roster,
        )?;
        if owner.cleanup_stack_paths != compose_generated_cleanup_paths(owner, &context)?
            || owner.composed_paths.iter().any(|path| {
                path.source_prefix != prefix
                    || !matches!(path.source_prefix.last(),
                Some(StackSourceFrame::GeneratedDispatcher { function })
                    if function == &owner.dispatch_function)
            })
        {
            return Err(Refusal::IncompleteSource);
        }
        let frames = owner
            .function_frames
            .iter()
            .copied()
            .collect::<BTreeSet<_>>();
        let dispatch_roster = owner
            .dispatch_release_roster
            .iter()
            .cloned()
            .collect::<BTreeSet<_>>();
        let mut expected_roots = owner.roots.to_vec();
        expected_roots.sort_unstable();
        if owner.owner != owner.dispatch_owner
            || owner.marker != owner.dispatch_marker
            || owner.roots[0] == owner.roots[1]
            || owner.generated_roots != expected_roots
            || owner.dispatch_roots != owner.roots
            || !owner.target_frames_unavailable
            || !frames.contains(&owner.roots[0])
            || !frames.contains(&owner.roots[1])
            || frames.len() != owner.function_frames.len()
            || owner.partial_cleanup_paths != owner.cache_initializers
            || owner.cache_initializers.checked_add(1) != Some(owner.unwind_cleanup_paths)
            || dispatch_roster != *expected_roster
            || dispatch_roster.len() != owner.dispatch_release_roster.len()
        {
            return Err(Refusal::IncompleteSource);
        }
    }
    Ok(())
}

fn check_structural_stack_source_composition(
    composition: &StructuralStackSourceComposition,
) -> Result<(), Refusal> {
    if composition.owners.is_empty()
        || !input_stack_inventory_is_complete(composition)
        || !input_stack_source_is_composed(composition)
        || !coordinator_source_is_complete(composition)
        || !caller_source_is_complete(composition)
    {
        return Err(Refusal::IncompleteSource);
    }
    check_typed_stack_source_join(composition)?;
    let expected_roster = unique_structural_stack_owner_roster(composition)?;
    check_coordinator_source_call_roster(composition)?;
    check_input_stack_slot_roster(composition)?;
    check_caller_admission_roster(composition)?;
    check_structural_stack_callback_roots(composition)?;
    check_generated_owner_stack_rosters(composition, &expected_roster)
}

fn input_stack_inventory_is_complete(composition: &StructuralStackSourceComposition) -> bool {
    let slots = &composition.input_dependency_stack_slots;
    !composition.input_function_frames.is_empty()
        && composition.input_target_bytes_unavailable
        && !slots.is_empty()
        && !slots.windows(2).any(|pair| {
            pair.first()
                .zip(pair.get(1))
                .is_some_and(|(previous, current)| previous >= current)
        })
        && !slots.iter().any(|slot| {
            slot.function.is_empty() || slot.expression.is_empty() || slot.operation.is_empty()
        })
}

fn coordinator_source_is_complete(composition: &StructuralStackSourceComposition) -> bool {
    coordinator_stack_source_is_composed(&composition.coordinator_stack)
        && composition.coordinator_calls.len() == 22
}

fn caller_source_is_complete(composition: &StructuralStackSourceComposition) -> bool {
    !composition.caller_admission_calls.is_empty()
        && !composition.caller_functions.is_empty()
        && composition.caller_contract_present
}

fn unique_structural_stack_owner_roster(
    composition: &StructuralStackSourceComposition,
) -> Result<BTreeSet<(String, String)>, Refusal> {
    let roster = composition
        .owners
        .iter()
        .map(|owner| (owner.owner.clone(), owner.marker.clone()))
        .collect::<BTreeSet<_>>();
    if roster.len() != composition.owners.len() {
        return Err(Refusal::IncompleteSource);
    }
    Ok(roster)
}

fn check_input_stack_slot_roster(
    composition: &StructuralStackSourceComposition,
) -> Result<(), Refusal> {
    if composition
        .input_stack
        .source_dependency_stack_slots()
        .as_deref()
        != Some(composition.input_dependency_stack_slots.as_slice())
    {
        return Err(Refusal::IncompleteSource);
    }
    Ok(())
}

fn check_caller_admission_roster(
    composition: &StructuralStackSourceComposition,
) -> Result<(), Refusal> {
    if composition
        .caller_admission_calls
        .iter()
        .any(|(function, call)| {
            function != &call.function
                || call.callee != "validate_native_parameters"
                || !composition.caller_functions.contains(function)
        })
    {
        return Err(Refusal::IncompleteSource);
    }
    Ok(())
}

fn check_structural_stack_callback_roots(
    composition: &StructuralStackSourceComposition,
) -> Result<(), Refusal> {
    let expected_callback_roots = composition
        .owners
        .iter()
        .map(|owner| (owner.owner.clone(), owner.marker.clone(), owner.roots[1]))
        .collect::<Vec<_>>();
    if !callback_root_roster_matches(
        &expected_callback_roots,
        &composition.validation_callback_roots,
    ) {
        return Err(Refusal::IncompleteSource);
    }
    Ok(())
}

fn callback_root_roster_matches(
    expected: &[(String, String, usize)],
    actual: &[(String, String, usize)],
) -> bool {
    // Recipe function IDs are local to an owner, not a global namespace.
    let expected_ids = expected.iter().collect::<BTreeSet<_>>();
    let actual_ids = actual.iter().collect::<BTreeSet<_>>();
    expected_ids.len() == expected.len()
        && actual_ids.len() == actual.len()
        && expected_ids == actual_ids
}

fn input_stack_source_is_composed(composition: &StructuralStackSourceComposition) -> bool {
    let expected_frames = [
        "measure_schema_input",
        "visit",
        "enter_container",
        "charge_node",
        "charge_bytes",
        "check_string_len",
        "charge_string",
        "serialized_json_bytes",
        "write",
        "flush",
    ];
    let measure_input = composition
        .coordinator_stack
        .active_paths
        .iter()
        .find(|path| path.site == "measure_input");
    composition.input_stack.function_frames().as_deref()
        == Some(composition.input_function_frames.as_slice())
        && composition
            .input_stack
            .cleanup_path_count()
            .is_some_and(|count| count > 0)
        && composition.input_stack.target_frames_unavailable() == Some(true)
        && composition.input_function_frames.as_slice() == expected_frames.as_slice()
        && composition.input_formula.root_function() == Some("measure_schema_input")
        && measure_input.is_some_and(|path| {
            path.frames.split_last().is_some_and(|(root, prefix)| {
                Some(*root) == composition.input_formula.root_function()
                    && prefix == composition.input_coordinator_frames.as_slice()
            })
        })
}

fn expected_coordinator_early_returns() -> [stack::CoordinatorEarlyReturn; 11] {
    [
        stack::CoordinatorEarlyReturn {
            reason: "native_deadline",
            last_returned: "native_expiry_before",
            not_entered: vec!["measure_input", "evaluate", "validation_callback"],
        },
        stack::CoordinatorEarlyReturn {
            reason: "initialization_unavailable",
            last_returned: "native_expiry_before",
            not_entered: vec!["measure_input", "evaluate", "validation_callback"],
        },
        stack::CoordinatorEarlyReturn {
            reason: "owner_unavailable",
            last_returned: "native_expiry_before",
            not_entered: vec!["measure_input", "evaluate", "validation_callback"],
        },
        stack::CoordinatorEarlyReturn {
            reason: "wasm_unavailable",
            last_returned: "native_expiry_before",
            not_entered: vec!["measure_input", "evaluate", "validation_callback"],
        },
        stack::CoordinatorEarlyReturn {
            reason: "input_rejected",
            last_returned: "measure_input",
            not_entered: vec!["evaluate", "validation_callback"],
        },
        stack::CoordinatorEarlyReturn {
            reason: "budget_deadline",
            last_returned: "budget_expiry",
            not_entered: vec!["validation_callback"],
        },
        stack::CoordinatorEarlyReturn {
            reason: "cost_overflow",
            last_returned: "budget_expiry",
            not_entered: vec!["validation_callback"],
        },
        stack::CoordinatorEarlyReturn {
            reason: "zero_work",
            last_returned: "budget_expiry",
            not_entered: vec!["validation_callback"],
        },
        stack::CoordinatorEarlyReturn {
            reason: "single_work",
            last_returned: "budget_expiry",
            not_entered: vec!["validation_callback"],
        },
        stack::CoordinatorEarlyReturn {
            reason: "scratch",
            last_returned: "budget_expiry",
            not_entered: vec!["validation_callback"],
        },
        stack::CoordinatorEarlyReturn {
            reason: "aggregate_work",
            last_returned: "budget_expiry",
            not_entered: vec!["validation_callback"],
        },
    ]
}

fn coordinator_stack_source_is_composed(data: &stack::CoordinatorStackData) -> bool {
    let expected_frames = [
        "validate_native_parameters",
        "measure_schema_input",
        "SchemaWorkBudget::evaluate",
        "validation_callback",
    ];
    let expected_active_paths = [
        stack::CoordinatorActivePath {
            site: "native_expiry_before",
            frames: vec!["validate_native_parameters"],
        },
        stack::CoordinatorActivePath {
            site: "measure_input",
            frames: vec!["validate_native_parameters", "measure_schema_input"],
        },
        stack::CoordinatorActivePath {
            site: "evaluate",
            frames: vec!["validate_native_parameters", "SchemaWorkBudget::evaluate"],
        },
        stack::CoordinatorActivePath {
            site: "budget_expiry",
            frames: vec!["validate_native_parameters", "SchemaWorkBudget::evaluate"],
        },
        stack::CoordinatorActivePath {
            site: "validation_callback",
            frames: vec![
                "validate_native_parameters",
                "SchemaWorkBudget::evaluate",
                "validation_callback",
            ],
        },
        stack::CoordinatorActivePath {
            site: "native_expiry_after",
            frames: vec!["validate_native_parameters"],
        },
    ];
    let expected_return_edges = [
        ("native_expiry_before", "measure_input"),
        ("measure_input", "evaluate"),
        ("budget_expiry", "validation_callback"),
        ("evaluate", "native_expiry_after"),
    ];
    let expected_early_returns = expected_coordinator_early_returns();
    data.frames.as_slice() == expected_frames.as_slice()
        && data.target_frames_unavailable
        && data.active_paths.as_slice() == expected_active_paths.as_slice()
        && data.returned_before_enter.as_slice() == expected_return_edges.as_slice()
        && data.early_returns.as_slice() == expected_early_returns.as_slice()
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct StackSourceSite {
    role: work::SourceRole,
    function: String,
    expression: String,
    occurrence: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct StackSourceRequirement {
    site: StackSourceSite,
    phase: &'static str,
    operation: String,
    exits: Vec<&'static str>,
    target_bytes: Option<u64>,
    target_binding: Option<String>,
    clock_requirement: Option<StackTargetRequirement>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DispatcherLiteralStackSlot {
    function: String,
    arms: Vec<(String, String)>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum StackSourceFrame {
    Function {
        role: work::SourceRole,
        function: String,
        target_bytes: Option<u64>,
    },
    Callback {
        site: StackSourceSite,
        alias: Option<String>,
        target_bytes: Option<u64>,
    },
    Operation(StackSourceRequirement),
    RequiredCallerExpiry {
        invocation: StackSourceSite,
        body: Option<StackSourceSite>,
        target_bytes: Option<u64>,
    },
    GeneratedDispatcher {
        function: String,
    },
    DispatcherLiteralMatch(DispatcherLiteralStackSlot),
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct StackSourcePath {
    site: StackSourceSite,
    phase: Option<&'static str>,
    active: Vec<StackSourceFrame>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CallerStackRetention {
    entry: StackSourceSite,
    expiry_closure: StackSourceSite,
    expiry_clock_call: StackSourceSite,
    own_frames: Vec<StackSourceFrame>,
    paths: Vec<StackSourcePath>,
    requirements: Vec<StackSourceRequirement>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CallbackStackRetention {
    paths: Vec<StackSourcePath>,
    before: Vec<(StackSourceSite, StackSourceSite)>,
    bindings: Vec<(StackSourceSite, StackSourceSite)>,
    own_calls: Vec<(StackSourceSite, Vec<StackSourceFrame>)>,
    failure_skips: Vec<(StackSourceSite, Vec<StackSourceSite>)>,
}

fn stack_source_site(
    source: (work::SourceRole, &str),
    expression: &str,
    occurrence: usize,
) -> Result<StackSourceSite, Refusal> {
    if source.1.is_empty() || expression.is_empty() {
        return Err(Refusal::IncompleteSource);
    }
    Ok(StackSourceSite {
        role: source.0,
        function: source.1.to_owned(),
        expression: expression.to_owned(),
        occurrence,
    })
}

fn checked_stack_requirement(
    requirement: StackSourceRequirement,
) -> Result<StackSourceRequirement, Refusal> {
    if requirement.phase.is_empty()
        || requirement.operation.is_empty()
        || requirement.exits != ["normal", "returned_error", "unwind"]
        || requirement.target_bytes.is_some()
        || requirement.target_binding.is_some()
    {
        return Err(Refusal::IncompleteSource);
    }
    Ok(requirement)
}

fn caller_source_frame(
    kind: &str,
    source: (work::SourceRole, &str),
    site_expression: Option<&str>,
    site_phase: Option<&'static str>,
    target_bytes: Option<u64>,
    requirements: &[StackSourceRequirement],
) -> Result<StackSourceFrame, Refusal> {
    if target_bytes.is_some() {
        return Err(Refusal::IncompleteSource);
    }
    match (kind, site_expression, site_phase) {
        ("own_function", None, None) => Ok(StackSourceFrame::Function {
            role: source.0,
            function: source.1.to_owned(),
            target_bytes,
        }),
        ("own_callback", Some(expression), None) => Ok(StackSourceFrame::Callback {
            site: stack_source_site(source, expression, 0)?,
            alias: None,
            target_bytes,
        }),
        ("whole_operation", Some(expression), Some(phase)) => {
            let site = stack_source_site(source, expression, 0)?;
            let mut matches = requirements
                .iter()
                .filter(|slot| slot.site == site && slot.phase == phase);
            let slot = matches.next().ok_or(Refusal::IncompleteSource)?;
            if matches.next().is_some() {
                return Err(Refusal::IncompleteSource);
            }
            Ok(StackSourceFrame::Operation(slot.clone()))
        }
        _ => Err(Refusal::IncompleteSource),
    }
}

fn retain_caller_requirements(
    contract: &work::CallerContract,
) -> Result<Vec<StackSourceRequirement>, Refusal> {
    let source = contract
        .source_stack_projection()
        .map_err(|_error| Refusal::IncompleteSource)?;
    source
        .requirements()
        .iter()
        .map(|slot| {
            checked_stack_requirement(StackSourceRequirement {
                site: stack_source_site(
                    slot.site()
                        .source()
                        .context_source()
                        .ok_or(Refusal::IncompleteSource)?,
                    slot.site().expression(),
                    0,
                )?,
                phase: slot.phase(),
                operation: slot.operation().to_owned(),
                exits: slot.exits().iter().map(|exit| exit.as_str()).collect(),
                target_bytes: slot.target_bytes(),
                target_binding: slot.target_binding().map(str::to_owned),
                clock_requirement: None,
            })
        })
        .collect()
}

fn retain_caller_frames(
    contract: &work::CallerContract,
    requirements: &[StackSourceRequirement],
) -> Result<Vec<StackSourceFrame>, Refusal> {
    let source = contract
        .source_stack_projection()
        .map_err(|_error| Refusal::IncompleteSource)?;
    source
        .own_frames()
        .iter()
        .map(|(frame, frame_bytes)| {
            caller_source_frame(
                frame.kind(),
                frame
                    .source()
                    .context_source()
                    .ok_or(Refusal::IncompleteSource)?,
                frame.expression(),
                frame.phase(),
                *frame_bytes,
                requirements,
            )
        })
        .collect()
}

fn retain_caller_paths(
    contract: &work::CallerContract,
    requirements: &[StackSourceRequirement],
) -> Result<Vec<StackSourcePath>, Refusal> {
    let source = contract
        .source_stack_projection()
        .map_err(|_error| Refusal::IncompleteSource)?;
    source
        .paths()
        .iter()
        .map(|path| {
            let active = path
                .active()
                .iter()
                .map(|frame| {
                    caller_source_frame(
                        frame.kind(),
                        frame
                            .source()
                            .context_source()
                            .ok_or(Refusal::IncompleteSource)?,
                        frame.expression(),
                        frame.phase(),
                        None,
                        requirements,
                    )
                })
                .collect::<Result<Vec<_>, Refusal>>()?;
            Ok(StackSourcePath {
                site: stack_source_site(
                    path.at()
                        .source()
                        .context_source()
                        .ok_or(Refusal::IncompleteSource)?,
                    path.at().expression(),
                    0,
                )?,
                phase: Some(path.phase()),
                active,
            })
        })
        .collect()
}

fn check_caller_stack_bookkeeping(contract: &work::CallerContract) -> Result<(), Refusal> {
    let source = contract
        .source_stack_projection()
        .map_err(|_error| Refusal::IncompleteSource)?;
    for (first, second) in source.before() {
        let first_owner = first
            .source()
            .context_source()
            .ok_or(Refusal::IncompleteSource)?;
        let second_owner = second
            .source()
            .context_source()
            .ok_or(Refusal::IncompleteSource)?;
        if first_owner != second_owner
            || first_owner.0 != work::SourceRole::ExchangeSchema
            || first.expression().is_empty()
            || second.expression().is_empty()
        {
            return Err(Refusal::IncompleteSource);
        }
    }
    for (site, value) in source.returns() {
        let (role, function) = site
            .source()
            .context_source()
            .ok_or(Refusal::IncompleteSource)?;
        if role != work::SourceRole::ExchangeSchema
            || !["admit", "retain_valid"].contains(&function)
            || site.expression().is_empty()
            || value.is_empty()
        {
            return Err(Refusal::IncompleteSource);
        }
    }
    Ok(())
}

fn retain_caller_stack(contract: &work::CallerContract) -> Result<CallerStackRetention, Refusal> {
    check_caller_stack_bookkeeping(contract)?;
    let requirements = retain_caller_requirements(contract)?;
    let own_frames = retain_caller_frames(contract, &requirements)?;
    let paths = retain_caller_paths(contract, &requirements)?;
    let source = contract
        .source_stack_projection()
        .map_err(|_error| Refusal::IncompleteSource)?;
    let entry = source.entry();
    let expiry = source.expiry_closure();
    let clock = source.expiry_clock_call();
    Ok(CallerStackRetention {
        entry: stack_source_site(
            entry
                .source()
                .context_source()
                .ok_or(Refusal::IncompleteSource)?,
            entry.expression(),
            0,
        )?,
        expiry_closure: stack_source_site(
            expiry
                .source()
                .context_source()
                .ok_or(Refusal::IncompleteSource)?,
            expiry.expression(),
            0,
        )?,
        expiry_clock_call: stack_source_site(
            clock
                .source()
                .context_source()
                .ok_or(Refusal::IncompleteSource)?,
            clock.expression(),
            0,
        )?,
        own_frames,
        paths,
        requirements,
    })
}

fn retain_callback_site(site: &stack::CoordinatorCallbackSite) -> Result<StackSourceSite, Refusal> {
    stack_source_site(site.source_function(), site.expression(), site.occurrence())
}

fn retain_callback_requirement(
    slot: &stack::CoordinatorCallbackSlot,
) -> Result<StackSourceRequirement, Refusal> {
    checked_stack_requirement(StackSourceRequirement {
        site: retain_callback_site(slot.site())?,
        phase: slot.phase(),
        operation: slot.operation().to_owned(),
        exits: slot.exits().iter().map(|exit| exit.as_str()).collect(),
        target_bytes: slot.target_bytes(),
        target_binding: slot.target_binding().map(str::to_owned),
        clock_requirement: slot.clock_requirement(),
    })
}

fn retain_callback_frame(
    frame: &stack::CoordinatorCallbackFrame,
) -> Result<StackSourceFrame, Refusal> {
    if frame.target_bytes().is_some() {
        return Err(Refusal::IncompleteSource);
    }
    let source = frame.source_function();
    match frame.kind() {
        "main" if frame.site().is_none() => Ok(StackSourceFrame::Function {
            role: source.0,
            function: source.1.to_owned(),
            target_bytes: frame.target_bytes(),
        }),
        "own_callback" => {
            let site = frame.site().ok_or(Refusal::IncompleteSource)?;
            if site.source_function() != source {
                return Err(Refusal::IncompleteSource);
            }
            Ok(StackSourceFrame::Callback {
                site: retain_callback_site(site)?,
                alias: frame.alias().map(str::to_owned),
                target_bytes: frame.target_bytes(),
            })
        }
        "whole_operation" => Ok(StackSourceFrame::Operation(retain_callback_requirement(
            frame.dependency().ok_or(Refusal::IncompleteSource)?,
        )?)),
        "required_caller_expiry" => Ok(StackSourceFrame::RequiredCallerExpiry {
            invocation: retain_callback_site(frame.site().ok_or(Refusal::IncompleteSource)?)?,
            body: frame
                .required_caller_body()
                .map(retain_callback_site)
                .transpose()?,
            target_bytes: frame.target_bytes(),
        }),
        _ => Err(Refusal::IncompleteSource),
    }
}

fn retain_callback_path(
    path: &stack::CoordinatorCallbackPath,
) -> Result<Vec<StackSourcePath>, Refusal> {
    let active = path
        .active()
        .iter()
        .map(retain_callback_frame)
        .collect::<Result<Vec<_>, _>>()?;
    let mut paths = vec![StackSourcePath {
        site: retain_callback_site(path.site())?,
        phase: None,
        active: active.clone(),
    }];
    for slot in path.nested().iter().chain(path.cleanup()) {
        let requirement = retain_callback_requirement(slot)?;
        let mut simultaneous = active.clone();
        simultaneous.push(StackSourceFrame::Operation(requirement.clone()));
        paths.push(StackSourcePath {
            site: requirement.site,
            phase: Some(requirement.phase),
            active: simultaneous,
        });
    }
    Ok(paths)
}

fn retain_callback_stack(
    data: &stack::CoordinatorStackData,
) -> Result<CallbackStackRetention, Refusal> {
    let source = data
        .callback_stack_data()
        .source_projection()
        .map_err(|_error| Refusal::IncompleteSource)?;
    let paths = source
        .paths()
        .iter()
        .map(retain_callback_path)
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .flatten()
        .collect();
    let before = source
        .before()
        .iter()
        .map(|(first, second)| Ok((retain_callback_site(first)?, retain_callback_site(second)?)))
        .collect::<Result<Vec<_>, Refusal>>()?;
    let bindings = source
        .bindings()
        .iter()
        .map(|(argument, invocation)| {
            Ok((
                retain_callback_site(argument)?,
                retain_callback_site(invocation)?,
            ))
        })
        .collect::<Result<Vec<_>, Refusal>>()?;
    let own_calls = source
        .own_calls()
        .iter()
        .map(|(site, active)| {
            Ok((
                retain_callback_site(site)?,
                active
                    .iter()
                    .map(retain_callback_frame)
                    .collect::<Result<Vec<_>, _>>()?,
            ))
        })
        .collect::<Result<Vec<_>, Refusal>>()?;
    let failure_skips = source
        .failure_skips()
        .iter()
        .map(|(trigger, skipped)| {
            Ok((
                retain_callback_site(trigger)?,
                skipped
                    .iter()
                    .map(retain_callback_site)
                    .collect::<Result<Vec<_>, _>>()?,
            ))
        })
        .collect::<Result<Vec<_>, Refusal>>()?;
    Ok(CallbackStackRetention {
        paths,
        before,
        bindings,
        own_calls,
        failure_skips,
    })
}

fn stack_is_native(frame: &StackSourceFrame) -> bool {
    matches!(frame, StackSourceFrame::Function {
        role: work::SourceRole::Native, function, target_bytes: None,
    } if function == "validate_native_parameters")
}

fn derive_caller_native_prefix(
    source: &CallerStackRetention,
    calls: &[(String, operations::source_syntax::OriginalCall)],
) -> Result<Vec<StackSourceFrame>, Refusal> {
    let [(function, call)] = calls else {
        return Err(Refusal::IncompleteSource);
    };
    let mut paths = source
        .paths
        .iter()
        .filter(|path| path.active.last().is_some_and(stack_is_native));
    let path = paths.next().ok_or(Refusal::IncompleteSource)?;
    if paths.next().is_some()
        || path.phase != Some("native validation")
        || source.entry.role != work::SourceRole::ExchangeSchema
        || source.entry.function != "admit"
        || path.site.role != source.entry.role
        || path.site.function != source.entry.function
        || call.function != *function
        || call.callee != "validate_native_parameters"
        || call.receiver.is_some()
        || call.arguments.len() != 4
        || call.expression != path.site.expression
        || *function != format!("Context({:?})::{}", path.site.role, path.site.function)
    {
        return Err(Refusal::IncompleteSource);
    }
    let (_, prefix) = path.active.split_last().ok_or(Refusal::IncompleteSource)?;
    if prefix.is_empty()
        || prefix.iter().any(stack_is_native)
        || source
            .paths
            .iter()
            .flat_map(|candidate| &candidate.active)
            .filter(|frame| stack_is_native(frame))
            .count()
            != 1
        || source
            .own_frames
            .iter()
            .filter(|frame| stack_is_native(frame))
            .count()
            != 1
    {
        return Err(Refusal::IncompleteSource);
    }
    Ok(prefix.to_vec())
}

fn callback_source_key(site: &StackSourceSite) -> String {
    format!("{:?}::{}", site.role, site.function)
}

fn derive_validation_source_prefix(
    callbacks: &CallbackStackRetention,
    budget_call: &operations::source_syntax::OriginalCall,
    invocation: &operations::source_syntax::OriginalCall,
    dispatch: &operations::source_syntax::OriginalCall,
) -> Result<Vec<StackSourceFrame>, Refusal> {
    let argument = budget_call
        .arguments
        .get(2)
        .ok_or(Refusal::IncompleteSource)?;
    let mut bindings = callbacks.bindings.iter().filter(|(body, entered)| {
        body.expression == *argument
            && callback_source_key(body) == budget_call.function
            && entered.expression == invocation.expression
            && callback_source_key(entered) == invocation.function
    });
    let (body, _) = bindings.next().ok_or(Refusal::IncompleteSource)?;
    if bindings.next().is_some() {
        return Err(Refusal::IncompleteSource);
    }
    let [(call, active)] = callbacks.own_calls.as_slice() else {
        return Err(Refusal::IncompleteSource);
    };
    let [
        StackSourceFrame::Function {
            role: work::SourceRole::Native,
            function: native,
            target_bytes: None,
        },
        StackSourceFrame::Function {
            role: work::SourceRole::Budget,
            function: budget,
            target_bytes: None,
        },
        StackSourceFrame::Callback {
            site,
            alias: Some(alias),
            target_bytes: None,
        },
    ] = active.as_slice()
    else {
        return Err(Refusal::IncompleteSource);
    };
    if native != "validate_native_parameters"
        || budget != "SchemaWorkBudget::evaluate"
        || alias != "validation_callback"
        || site != body
        || call.expression != dispatch.expression
        || callback_source_key(call) != dispatch.function
    {
        return Err(Refusal::IncompleteSource);
    }
    Ok(active.clone())
}

fn source_site_is_known(
    site: &StackSourceSite,
    callbacks: &CallbackStackRetention,
    calls: &[(String, Vec<operations::source_syntax::OriginalCall>)],
) -> bool {
    callbacks.paths.iter().any(|path| path.site == *site)
        || calls.iter().any(|(function, rows)| {
            *function == callback_source_key(site)
                && rows
                    .iter()
                    .filter(|call| call.expression == site.expression)
                    .nth(site.occurrence)
                    .is_some()
        })
}

fn check_callback_stack_references(
    callbacks: &CallbackStackRetention,
    calls: &[(String, Vec<operations::source_syntax::OriginalCall>)],
    budget_call: &operations::source_syntax::OriginalCall,
) -> Result<(), Refusal> {
    for (first, second) in &callbacks.before {
        if !source_site_is_known(first, callbacks, calls)
            || !source_site_is_known(second, callbacks, calls)
        {
            return Err(Refusal::IncompleteSource);
        }
    }
    for (trigger, skipped) in &callbacks.failure_skips {
        if !source_site_is_known(trigger, callbacks, calls)
            || skipped
                .iter()
                .any(|site| !source_site_is_known(site, callbacks, calls))
        {
            return Err(Refusal::IncompleteSource);
        }
    }
    let forwarded = budget_call
        .arguments
        .get(1)
        .ok_or(Refusal::IncompleteSource)?;
    let mut expiry_bindings = callbacks.bindings.iter().filter(|(argument, invocation)| {
        argument.expression == *forwarded
            && callback_source_key(argument) == budget_call.function
            && invocation.role == work::SourceRole::Budget
            && invocation.function == "SchemaWorkBudget::evaluate"
            && source_site_is_known(invocation, callbacks, calls)
    });
    if expiry_bindings.next().is_none() || expiry_bindings.next().is_some() {
        return Err(Refusal::IncompleteSource);
    }
    Ok(())
}

fn check_caller_requirement_coverage(source: &CallerStackRetention) -> Result<(), Refusal> {
    for (index, requirement) in source.requirements.iter().enumerate() {
        if source
            .requirements
            .iter()
            .take(index)
            .any(|other| other.site == requirement.site && other.phase == requirement.phase)
            || !source.paths.iter().flat_map(|path| &path.active).any(
                |frame| matches!(frame, StackSourceFrame::Operation(slot) if slot == requirement),
            )
        {
            return Err(Refusal::IncompleteSource);
        }
    }
    for frame in source.paths.iter().flat_map(|path| &path.active) {
        if matches!(
            frame,
            StackSourceFrame::Function { .. } | StackSourceFrame::Callback { .. }
        ) && !source.own_frames.contains(frame)
        {
            return Err(Refusal::IncompleteSource);
        }
    }
    Ok(())
}

fn derive_input_native_prefix(
    caller_prefix: &[StackSourceFrame],
    native: &operations::source_syntax::OriginalCall,
    formula: &stack::InputSymbolicFormula,
) -> Result<Vec<StackSourceFrame>, Refusal> {
    if native.function != "Native::validate_native_parameters"
        || Some(native.callee.as_str()) != formula.root_function()
        || caller_prefix.iter().any(stack_is_native)
    {
        return Err(Refusal::IncompleteSource);
    }
    let mut prefix = caller_prefix.to_vec();
    prefix.push(StackSourceFrame::Function {
        role: work::SourceRole::Native,
        function: "validate_native_parameters".to_owned(),
        target_bytes: None,
    });
    Ok(prefix)
}

fn compose_generated_source_prefix(
    context: &GeneratedStackPathContext<'_>,
    dispatcher: &str,
    forwarding: &operations::source_syntax::OriginalCall,
    arms: &[(String, String)],
) -> Result<Vec<StackSourceFrame>, Refusal> {
    if forwarding.function != "validate_native"
        || forwarding.callee != "generated :: validate_native"
        || forwarding.receiver.is_some()
        || forwarding.arguments.len() != 2
    {
        return Err(Refusal::IncompleteSource);
    }
    let mut prefix = context.caller_prefix.to_vec();
    prefix.extend_from_slice(context.validation_prefix);
    if prefix.iter().filter(|frame| stack_is_native(frame)).count() != 1 {
        return Err(Refusal::IncompleteSource);
    }
    prefix.push(StackSourceFrame::Function {
        role: work::SourceRole::Formats,
        function: forwarding.function.clone(),
        target_bytes: None,
    });
    prefix.push(StackSourceFrame::GeneratedDispatcher {
        function: dispatcher.to_owned(),
    });
    let before_dispatcher = prefix
        .len()
        .checked_sub(1)
        .ok_or(Refusal::IncompleteSource)?;
    prefix.insert(
        before_dispatcher,
        StackSourceFrame::DispatcherLiteralMatch(DispatcherLiteralStackSlot {
            function: dispatcher.to_owned(),
            arms: arms.to_vec(),
        }),
    );
    Ok(prefix)
}

// Three source invocation sites, not an unconditional runtime call count.
// ClockService remains a whole-body target obligation, separate from the
// caller-owned closure/comparison frame.
#[derive(Clone, Debug, Eq, PartialEq)]
struct StackExpiryBinding {
    closure: StackSourceSite,
    clock_site: StackSourceSite,
    native_call: operations::source_syntax::OriginalCall,
    clock_call: operations::source_syntax::OriginalCall,
    invocations: Vec<StackSourceSite>,
    requirement: StackTargetRequirement,
}

fn expiry_census_owner<'a>(
    rows: &'a [(String, Vec<operations::source_syntax::OriginalCall>)],
    function: &str,
) -> Result<&'a [operations::source_syntax::OriginalCall], Refusal> {
    let mut owners = rows.iter().filter(|(owner, _)| owner == function);
    let (_, calls) = owners.next().ok_or(Refusal::IncompleteSource)?;
    if owners.next().is_some() || calls.iter().any(|call| call.function != function) {
        return Err(Refusal::IncompleteSource);
    }
    Ok(calls)
}

fn expiry_census_calls<'a>(
    rows: &'a [(String, Vec<operations::source_syntax::OriginalCall>)],
    function: &str,
    callee: &str,
) -> Result<Vec<&'a operations::source_syntax::OriginalCall>, Refusal> {
    let selected = expiry_census_owner(rows, function)?
        .iter()
        .filter(|call| call.callee == callee)
        .collect::<Vec<_>>();
    if selected
        .iter()
        .any(|call| call.receiver.is_some() || !call.arguments.is_empty())
    {
        return Err(Refusal::IncompleteSource);
    }
    Ok(selected)
}

fn expiry_invocation_sources(
    callbacks: &CallbackStackRetention,
    calls: &[(String, Vec<operations::source_syntax::OriginalCall>)],
) -> Result<Vec<StackSourceSite>, Refusal> {
    let native = expiry_census_calls(calls, "Native::validate_native_parameters", "expired")?;
    let budget = expiry_census_calls(calls, "Budget::SchemaWorkBudget::evaluate", "is_expired")?;
    let [first, last] = native.as_slice() else {
        return Err(Refusal::IncompleteSource);
    };
    let [budget_call] = budget.as_slice() else {
        return Err(Refusal::IncompleteSource);
    };
    if first.ordinal >= last.ordinal || first.expression != last.expression {
        return Err(Refusal::IncompleteSource);
    }
    let expected = vec![
        stack_source_site(
            (work::SourceRole::Native, "validate_native_parameters"),
            &first.expression,
            0,
        )?,
        stack_source_site(
            (work::SourceRole::Budget, "SchemaWorkBudget::evaluate"),
            &budget_call.expression,
            0,
        )?,
        stack_source_site(
            (work::SourceRole::Native, "validate_native_parameters"),
            &last.expression,
            1,
        )?,
    ];
    let actual = callbacks
        .paths
        .iter()
        .flat_map(|path| &path.active)
        .filter_map(|frame| {
            if let StackSourceFrame::RequiredCallerExpiry {
                invocation,
                body,
                target_bytes,
            } = frame
            {
                Some(if body.is_none() && target_bytes.is_none() {
                    Ok(invocation.clone())
                } else {
                    Err(Refusal::IncompleteSource)
                })
            } else {
                None
            }
        })
        .collect::<Result<Vec<_>, Refusal>>()?;
    if actual != expected {
        return Err(Refusal::IncompleteSource);
    }
    Ok(actual)
}

fn derive_expiry_stack_binding(
    caller: &CallerStackRetention,
    admission: &[(String, operations::source_syntax::OriginalCall)],
    callbacks: &CallbackStackRetention,
    calls: &[(String, Vec<operations::source_syntax::OriginalCall>)],
) -> Result<StackExpiryBinding, Refusal> {
    let [(_, caller_native)] = admission else {
        return Err(Refusal::IncompleteSource);
    };
    let source_calls = expiry_census_owner(calls, "ExchangeSchema::admit")?;
    let mut natives = source_calls
        .iter()
        .filter(|call| call.callee == "validate_native_parameters");
    let native_call = natives.next().ok_or(Refusal::IncompleteSource)?;
    let mut clocks = source_calls
        .iter()
        .filter(|call| call.callee == "now_monotonic");
    let clock_call = clocks.next().ok_or(Refusal::IncompleteSource)?;
    if natives.next().is_some()
        || clocks.next().is_some()
        || native_call.expression != caller_native.expression
        || native_call.ordinal != caller_native.ordinal
        || native_call.receiver != caller_native.receiver
        || native_call.arguments != caller_native.arguments
        || native_call.arguments.get(3) != Some(&caller.expiry_closure.expression)
        || clock_call.expression != caller.expiry_clock_call.expression
        || clock_call.ordinal <= native_call.ordinal
        || !clock_call.arguments.is_empty()
        || clock_call.receiver.as_deref() != Some("ctx . clock")
        || caller.expiry_closure.role != work::SourceRole::ExchangeSchema
        || caller.expiry_closure.function != "admit"
        || caller.expiry_closure.occurrence != 0
        || caller.expiry_clock_call.role != caller.expiry_closure.role
        || caller.expiry_clock_call.function != caller.expiry_closure.function
        || caller.expiry_clock_call.occurrence != 0
    {
        return Err(Refusal::IncompleteSource);
    }
    Ok(StackExpiryBinding {
        closure: caller.expiry_closure.clone(),
        clock_site: caller.expiry_clock_call.clone(),
        native_call: native_call.clone(),
        clock_call: clock_call.clone(),
        invocations: expiry_invocation_sources(callbacks, calls)?,
        requirement: StackTargetRequirement::Unavailable(StackTargetFact::ClockService),
    })
}

fn bind_expiry_stack_path(
    path: &mut StackSourcePath,
    binding: &StackExpiryBinding,
) -> Result<Option<StackSourceSite>, Refusal> {
    let mut invocation = None;
    for frame in &mut path.active {
        if let StackSourceFrame::RequiredCallerExpiry {
            invocation: site,
            body: None,
            target_bytes: None,
        } = frame
        {
            if invocation.is_some() || path.site != *site {
                return Err(Refusal::IncompleteSource);
            }
            invocation = Some(site.clone());
            *frame = StackSourceFrame::Callback {
                site: binding.closure.clone(),
                alias: None,
                target_bytes: None,
            };
        }
    }
    if let Some(site) = &invocation {
        let mut slots = path.active.iter_mut().filter_map(|frame| {
            if let StackSourceFrame::Operation(slot) = frame
                && slot.phase == "expiry_clock"
            {
                Some(slot)
            } else {
                None
            }
        });
        let slot = slots.next().ok_or(Refusal::IncompleteSource)?;
        if slot.site != *site
            || slot.clock_requirement != Some(binding.requirement)
            || slot.operation != "H_i caller-bound expiry/clock whole operation"
            || slot.exits != ["normal", "returned_error", "unwind"]
            || slot.target_bytes.is_some()
            || slot.target_binding.is_some()
        {
            return Err(Refusal::IncompleteSource);
        }
        slot.site = binding.clock_site.clone();
        "ClockService now_monotonic whole operation".clone_into(&mut slot.operation);
        if slots.next().is_some() {
            return Err(Refusal::IncompleteSource);
        }
    }
    Ok(invocation)
}

fn bind_expiry_stack_paths(
    mut callbacks: CallbackStackRetention,
    binding: &StackExpiryBinding,
) -> Result<CallbackStackRetention, Refusal> {
    let mut bound = Vec::new();
    for path in &mut callbacks.paths {
        if let Some(site) = bind_expiry_stack_path(path, binding)? {
            bound.push(site);
        }
    }
    if bound != binding.invocations
        || callbacks
            .paths
            .iter()
            .flat_map(|path| &path.active)
            .any(|frame| matches!(frame, StackSourceFrame::RequiredCallerExpiry { .. }))
    {
        return Err(Refusal::IncompleteSource);
    }
    check_expiry_stack_requirements(&callbacks.paths, binding)?;
    Ok(callbacks)
}

fn derive_bound_callback_stack(
    caller: &CallerStackRetention,
    admission: &[(String, operations::source_syntax::OriginalCall)],
    coordinator: &stack::CoordinatorStackData,
    calls: &[(String, Vec<operations::source_syntax::OriginalCall>)],
) -> Result<(CallbackStackRetention, StackExpiryBinding), Refusal> {
    let unbound = retain_callback_stack(coordinator)?;
    let binding = derive_expiry_stack_binding(caller, admission, &unbound, calls)?;
    let callbacks = bind_expiry_stack_paths(unbound, &binding)?;
    Ok((callbacks, binding))
}

fn check_expiry_stack_requirements(
    paths: &[StackSourcePath],
    binding: &StackExpiryBinding,
) -> Result<(), Refusal> {
    for invocation in &binding.invocations {
        let mut matching_paths = paths.iter().filter(|path| path.site == *invocation);
        let path = matching_paths.next().ok_or(Refusal::IncompleteSource)?;
        let [
            ..,
            StackSourceFrame::Callback {
                site,
                alias: None,
                target_bytes: None,
            },
            StackSourceFrame::Operation(slot),
        ] = path.active.as_slice()
        else {
            return Err(Refusal::IncompleteSource);
        };
        if matching_paths.next().is_some()
            || path.phase.is_some()
            || *site != binding.closure
            || slot.site != binding.clock_site
            || slot.phase != "expiry_clock"
            || slot.operation != "ClockService now_monotonic whole operation"
            || slot.exits != ["normal", "returned_error", "unwind"]
            || slot.clock_requirement != Some(binding.requirement)
            || slot.target_bytes.is_some()
            || slot.target_binding.is_some()
        {
            return Err(Refusal::IncompleteSource);
        }
    }
    let clock_slots = paths
        .iter()
        .flat_map(|path| &path.active)
        .filter(|frame| {
            matches!(frame, StackSourceFrame::Operation(slot)
            if slot.phase == "expiry_clock")
        })
        .count();
    if clock_slots != binding.invocations.len() || !unresolved_expiry_source_sites(paths).is_empty()
    {
        return Err(Refusal::IncompleteSource);
    }
    Ok(())
}

fn check_typed_stack_source_join(
    composition: &StructuralStackSourceComposition,
) -> Result<(), Refusal> {
    let caller = retain_caller_stack(&composition.caller_contract)?;
    let (callbacks, expiry_binding) = derive_bound_callback_stack(
        &caller,
        &composition.caller_admission_calls,
        &composition.coordinator_stack,
        &composition.coordinator_calls,
    )?;
    if caller != composition.caller_stack_source
        || callbacks != composition.callback_stack_source
        || expiry_binding != composition.expiry_stack_binding
    {
        return Err(Refusal::IncompleteSource);
    }
    check_caller_requirement_coverage(&caller)?;
    check_callback_stack_references(
        &callbacks,
        &composition.coordinator_calls,
        &composition.coordinator_budget_call,
    )?;
    let prefix = derive_caller_native_prefix(&caller, &composition.caller_admission_calls)?;
    let validation = derive_validation_source_prefix(
        &callbacks,
        &composition.coordinator_budget_call,
        &composition.budget_validation_call,
        &composition.coordinator_dispatch_call,
    )?;
    let input = derive_input_native_prefix(
        &prefix,
        &composition.coordinator_input_call,
        &composition.input_formula,
    )?;
    let (input_formula, input_coordinator) =
        compose_input_stack_formula(&composition.input_stack, &composition.coordinator_stack)?;
    if prefix != composition.caller_native_prefix
        || validation != composition.validation_source_prefix
        || input != composition.input_native_prefix
        || input_formula != composition.input_formula
        || input_coordinator != composition.input_coordinator_frames
        || unresolved_expiry_source_sites(&callbacks.paths) != composition.unresolved_expiry_bodies
        || uncovered_generated_cleanup(&composition.owners)
            != composition.generated_cleanup_uncovered
        || unexpanded_own_helper_sites(&composition.owners) != composition.unexpanded_own_helpers
    {
        return Err(Refusal::IncompleteSource);
    }
    Ok(())
}

use super::operations::{
    model::Site as StackOperationSite,
    premises::{TargetFact as StackTargetFact, TargetRequirement as StackTargetRequirement},
};

// Existing primitive markers cannot stand in for Auctioneer-owned format bodies.
fn unexpanded_own_helper_sites(
    owners: &[StructuralStackOwnerSource],
) -> Vec<(String, String, StackOperationSite)> {
    owners
        .iter()
        .flat_map(|owner| {
            owner
                .generated_active_paths
                .iter()
                .flat_map(|path| &path.duties)
                .filter(|duty| {
                    matches!(
                        &duty.kind,
                        stack::SourceStackDutyKind::Primitive {
                            primitive: operations::Primitive::UuidFormat
                                | operations::Primitive::HostnameFormat,
                            ..
                        }
                    )
                })
                .map(|duty| (owner.owner.clone(), owner.marker.clone(), duty.site.clone()))
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

impl DerivationResults {
    fn rows(&self) -> [(&'static str, DerivationResult); 5] {
        [
            ("storage", self.storage),
            ("work", self.work),
            ("structural_stack", self.structural_stack),
            ("shape_correspondence", self.shape_correspondence),
            ("attempted_work", self.attempted_work),
        ]
    }

    fn document(&self) -> Value {
        Value::Object(
            self.rows()
                .into_iter()
                .map(|(name, result)| (name.to_owned(), result.document()))
                .collect(),
        )
    }
}

// Owned diagnostic DATA, consumed only after the existing closing checks.
struct ReportInspection {
    catalogue_storage: Result<CatalogueStorageSource, Refusal>,
    document: Value,
    derivations: DerivationResults,
    own_types: type_support::Inspection,
    build: operations::premises::CurrentBuildData,
    numeric: operations::premises::CurrentPremiseObservation,
    coordinator_source: work::CoordinatorSources,
    calls: work::SourceCallCensus,
    validation_forwarding: operations::source_syntax::OriginalCall,
    caller: Result<work::CallerInspection, work::CallerRefusal>,
    scalar: Result<work::ScalarContract, work::ScalarRefusal>,
    scalar_sites: Result<Vec<work::ScalarSourceDisposition>, work::ScalarRefusal>,
    input_stack: Result<stack::InputStackData, work::CallerRefusal>,
    format_stack: Result<stack::FormatStackData, stack::FormatStackRefusal>,
    coordinator_stack: Result<stack::CoordinatorStackData, stack::CoordinatorStackRefusal>,
    histories: work::SourceHistories,
    seed_entries: Result<work::SeedEntryPopulation, work::SeedRefusal>,
}

impl ReportInspection {
    fn facts(&self) -> StorageWorkFacts<'_> {
        StorageWorkFacts {
            catalogue_storage: &self.catalogue_storage,
            calls: &self.calls,
            format_stack: &self.format_stack,
            coordinator_source: &self.coordinator_source,
            own_types: &self.own_types,
            declarations: &self.histories.declarations,
            seed_entries: &self.seed_entries,
            histories: &self.histories,
            numeric: &self.numeric,
            input_stack: &self.input_stack,
            coordinator_stack: &self.coordinator_stack,
            caller: &self.caller,
            coordinator_calls: &self.calls.coordinator,
        }
    }
}

fn independent_program_search_upper(
    program: &operations::premises::programs::ProgramCorrespondence,
) -> Option<u64> {
    let calls = u64::try_from(program.counters.calls).ok()?;
    let searched_bytes = u64::try_from(program.counters.searched_bytes).ok()?;
    let states = u64::try_from(program.nfa.states).ok()?;
    let branches = u64::try_from(program.nfa.branch_frames).ok()?;
    let steps = searched_bytes.checked_add(2_u64.checked_mul(calls)?)?;
    let edges = 256_u64.checked_mul(states)?.checked_add(branches)?;
    let per_step = 1_u64
        .checked_add(2_u64.checked_mul(states)?)?
        .checked_add(edges)?;
    steps.checked_mul(per_step)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Refusal {
    Binding,
    ChildCoverage,
    ProgramCoverage,
    ContextCoverage,
    ContextDuties(ContextRole),
    RetiredCandidate,
    NonCanonicalField,
    IncompleteSource,
    StorageLifecycle,
    RegistryBinding,
    SourceWindow,
    FormatProfile,
    ProgramProfile,
    StorageEntropyPopulation,
    HelperWork,
    MissingComponentStoragePremise,
    PostScrubImpressionCap,
    MissingCallerStorageComposition,
    MissingEntropyLifetimeComposition,
    DependencyProfile(operations::premises::Refusal),
    DerivationOutput,
}

impl ContextRole {
    fn name(self) -> &'static str {
        match self {
            Self::InputMeasurement => "input_measurement",
            Self::ValidationCoordination => "validation_coordination",
        }
    }

    fn source_owner(self) -> &'static str {
        match self {
            Self::InputMeasurement => "auctioneer_provider::schema::measure_schema_input",
            Self::ValidationCoordination => {
                "auctioneer_provider::schema::validate_native_parameters"
            }
        }
    }

    fn duties(self) -> &'static [Duty] {
        match self {
            Self::InputMeasurement => &[
                Duty::Work,
                Duty::RequestedStorage,
                Duty::StructuralStack,
                Duty::OrdinaryCleanup,
                Duty::Attempts,
            ],
            Self::ValidationCoordination => &[
                Duty::Work,
                Duty::RequestedStorage,
                Duty::StructuralStack,
                Duty::OrdinaryCleanup,
                Duty::Attempts,
                Duty::ExternalServices,
            ],
        }
    }
}

impl Duty {
    fn name(self) -> &'static str {
        match self {
            Self::Work => "work",
            Self::RequestedStorage => "requested_storage",
            Self::StructuralStack => "structural_stack",
            Self::OrdinaryCleanup => "ordinary_cleanup",
            Self::Attempts => "attempts",
            Self::ExternalServices => "external_services",
        }
    }
}

fn required_contexts() -> Vec<ContextDuty> {
    [
        ContextRole::InputMeasurement,
        ContextRole::ValidationCoordination,
    ]
    .into_iter()
    .map(|role| ContextDuty {
        role,
        source_owner: role.source_owner().to_owned(),
        duties: role.duties().to_vec(),
    })
    .collect()
}

fn check_contexts(contexts: &[ContextDuty]) -> Result<(), Refusal> {
    let expected = required_contexts();
    if contexts.len() != expected.len() {
        return Err(Refusal::ContextCoverage);
    }
    for required in expected {
        let mut matching = contexts.iter().filter(|row| row.role == required.role);
        let actual = matching.next().ok_or(Refusal::ContextCoverage)?;
        if matching.next().is_some() || actual.source_owner != required.source_owner {
            return Err(Refusal::ContextCoverage);
        }
        if actual.duties.len() != required.duties.len()
            || required
                .duties
                .iter()
                .any(|duty| !actual.duties.contains(duty))
        {
            return Err(Refusal::ContextDuties(required.role));
        }
    }
    Ok(())
}

fn context_document() -> Vec<Value> {
    required_contexts()
        .into_iter()
        .map(|context| {
            let duties: Vec<_> = context.duties.into_iter().map(Duty::name).collect();
            json!({
                "role":context.role.name(), "source_owner":context.source_owner,
                "duties":duties, "source_proof":"not_established"
            })
        })
        .collect()
}

// Program identities are projected from the descriptor's owned cache duties,
// not reconstructed from a selected cohort or a component heap observation.
fn coverage_document(view: ValidationView<'_>, census: &PublicNameCensus) -> Value {
    let programs: BTreeSet<_> = view
        .assignments()
        .iter()
        .filter(|row| row.role == "cache")
        .map(|row| row.source_owner.as_str())
        .collect();
    let children: Vec<_> = view
        .assignments()
        .iter()
        .map(|row| json!({"child":row.child, "source_owner":row.source_owner, "role":row.role}))
        .collect();
    let names: Vec<_> = census
        .names
        .iter()
        .map(|name| {
            let (disposition, owner) = match &name.disposition {
                Disposition::SchemaOwner(owner) => ("schema_owner", Some(owner)),
                Disposition::LocalSchemaFree => ("local_schema_free", None),
            };
            json!({"name":name.name, "disposition":disposition, "source_owner":owner})
        })
        .collect();
    json!({"programs":programs, "children":children, "public_names":names, "contexts":context_document()})
}

fn render_current_document(
    binding: &Value,
    coverage: &Value,
    results: &DerivationResults,
) -> Result<Value, Refusal> {
    let derivations = results.document();
    let status = derivation_report_status(&derivations)?;
    let mut source_coverage = coverage.clone();
    source_coverage
        .as_object_mut()
        .ok_or(Refusal::ContextCoverage)?
        .insert("contexts".to_owned(), source_context_document(results));
    let premises = source_premise_document(results);
    Ok(json!({
        "schema_version":1_u8, "kind":"schema_validation_resources", "binding":binding,
        "status":status, "coverage":source_coverage, "premises":premises,
        "source_exclusions":[{"kind":"terminal_allocation_failure_diagnostics",
            "conditional_on":"allocation_success", "ordinary_error_unwind_cleanup_excluded":false}],
        "derivations":derivations,
        "external_storage_slots":[{"slot":THREAD_RETAINED_RANDOM_STATE_STORAGE_FACT,
            "status":"required_target_fact", "common_peak_accounting":"outside_pending_target_bound"}],
        "required_target_facts":["matched_artifact_layout_and_frames","allocator_allocation_success",
            "clock_service_facts","entropy_service_facts",THREAD_RETAINED_RANDOM_STATE_STORAGE_FACT,
            "target_policy_and_funding_acceptance"],
        "observations":{"status":"not_collected","scope":"non_qualifying","rows":[]},
        "numeric_policy_adequacy":"not_evaluated", "attempted_work_funding":"not_established",
        "target_status":"TargetIncomplete", "resource_qualification":false,
        "physical_fit":false, "serving_permission":false
    }))
}

fn source_premise_document(results: &DerivationResults) -> Value {
    json!({
        "input_caps": if results.caller_storage_source.is_ok() {
            "caller_source_joined"
        } else {
            "caller_source_join_required"
        },
        "fresh_serial_lifetime": if results.storage == DerivationResult::Complete {
            "source_proved"
        } else {
            "source_proof_required"
        },
        "allocation_success":"matched_allocator_and_artifact_fact_required"
    })
}

fn source_context_document(results: &DerivationResults) -> Value {
    // Do not claim a context's entire duty set from one successful subjoin.
    let closed = results
        .rows()
        .iter()
        .all(|(_, result)| *result == DerivationResult::Complete);
    Value::Array(
        required_contexts()
            .into_iter()
            .map(|context| {
                let duties: Vec<_> = context.duties.into_iter().map(Duty::name).collect();
                json!({
                    "role":context.role.name(), "source_owner":context.source_owner,
                    "duties":duties,
                    "source_proof": if closed { "source_proved" } else { "not_established" }
                })
            })
            .collect(),
    )
}

fn recheck(
    seed: &CapturedSeed,
    view: ValidationView<'_>,
    bodies: Option<&Bodies<'_>>,
) -> Result<(), Refusal> {
    // Run every closing check before selecting a refusal. Binding failures
    // take precedence over provisional analysis, format or coverage results.
    let seed_result = handoff::check_seed(seed, view);
    let view_result = view.recheck();
    let body_result = bodies.map(|checked| checked.recheck(view));
    seed_result.map_err(|_error| Refusal::Binding)?;
    view_result.map_err(|_error| Refusal::Binding)?;
    if let Some(result) = body_result {
        result.map_err(|_error| Refusal::Binding)?;
    }
    Ok(())
}

fn storage_program_peak(
    view: ValidationView<'_>,
    identity: &str,
    layout: HeapLayout,
) -> Result<usize, Refusal> {
    use crate::schema_hybrid_prefix::for_meta_pattern;
    use crate::schema_meta_heap::MetaCacheHeap;

    let mut programs = view
        .programs()
        .filter(|(candidate, _, _)| *candidate == identity);
    let (_, pattern, nfas) = programs.next().ok_or(Refusal::StorageLifecycle)?;
    if programs.next().is_some() {
        return Err(Refusal::StorageLifecycle);
    }
    MetaCacheHeap::from_nfas(nfas, 0x0001_0000, layout, || for_meta_pattern(pattern))
        .map(|heap| heap.peak)
        .map_err(|_error| Refusal::StorageLifecycle)
}

fn storage_program_identity(
    view: ValidationView<'_>,
    owner: &str,
    marker: &str,
    program: &str,
) -> Result<String, Refusal> {
    let symbol = program
        .rsplit_once("::")
        .map(|(_, symbol)| symbol)
        .ok_or(Refusal::StorageLifecycle)?;
    let declarations = view
        .graph()
        .get("declarations")
        .and_then(Value::as_array)
        .ok_or(Refusal::StorageLifecycle)?;
    let mut matching_declarations = declarations.iter().filter(|declaration| {
        declaration.get("owner").and_then(Value::as_str) == Some(owner)
            && declaration.get("marker").and_then(Value::as_str) == Some(marker)
    });
    let declaration = matching_declarations
        .next()
        .ok_or(Refusal::StorageLifecycle)?;
    if matching_declarations.next().is_some() {
        return Err(Refusal::StorageLifecycle);
    }
    let programs = declaration
        .get("programs")
        .and_then(Value::as_array)
        .ok_or(Refusal::StorageLifecycle)?;
    let mut matching_programs = programs
        .iter()
        .filter(|candidate| candidate.get("symbol").and_then(Value::as_str) == Some(symbol));
    let matched_program = matching_programs.next().ok_or(Refusal::StorageLifecycle)?;
    if matching_programs.next().is_some() {
        return Err(Refusal::StorageLifecycle);
    }
    matched_program
        .get("identity")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or(Refusal::StorageLifecycle)
}

fn derive_generated_storage_components(
    schedule: &storage::OwnerSchedule,
    recipe: &operations::model::Recipe,
    owner: &str,
    marker: &str,
    view: ValidationView<'_>,
    hostname_lifecycle: &operations::HostnameCacheLifecycle,
) -> Result<GeneratedStorageComponents, Refusal> {
    let layout =
        HeapLayout::new(size_of::<usize>(), 16).map_err(|_error| Refusal::StorageLifecycle)?;
    let mut seen_programs = BTreeSet::new();
    let mut program_peaks = Vec::new();
    for (_, program, _, _) in schedule.initializers() {
        if seen_programs.insert(program) {
            let identity = storage_program_identity(view, owner, marker, program)?;
            program_peaks.push((
                program.to_owned(),
                storage_program_peak(view, &identity, layout)?,
            ));
        }
    }
    let wrapper_inline = schedule
        .initializers()
        .count()
        .checked_mul(component_cache_inline_bytes())
        .ok_or(Refusal::StorageLifecycle)?;
    let hostname_callbacks = schedule
        .callbacks()
        .filter(|(_, helper, _)| *helper == operations::Primitive::HostnameFormat)
        .collect::<Vec<_>>();
    let hostname_peak = if hostname_callbacks.is_empty() {
        None
    } else {
        Some(
            storage_program_peak(view, view.runtime_hostname().0, layout)?
                .checked_add(component_cache_inline_bytes())
                .ok_or(Refusal::StorageLifecycle)?,
        )
    };
    let phases = schedule
        .cache_component_phases(recipe, &program_peaks, wrapper_inline, hostname_peak)
        .map_err(|_error| Refusal::StorageLifecycle)?;
    let mut initializers = Vec::new();
    for phase in phases.initializers() {
        let (initializer, cleanup_site, bytes) = phase.parts();
        let mut matching = schedule
            .initializers()
            .filter(|entry| entry.2 == initializer);
        let (field, program, _, _) = matching.next().ok_or(Refusal::StorageLifecycle)?;
        if matching.next().is_some() {
            return Err(Refusal::StorageLifecycle);
        }
        let cleanup_data = CleanupData::from_source(cleanup_site);
        initializers.push(GeneratedStorageInitializer {
            field: field.to_owned(),
            program: program.to_owned(),
            initializer: initializer.clone(),
            none_at: cleanup_data.none_at,
            unwind_region: cleanup_data.unwind_region,
            bytes,
        });
    }
    let callbacks = hostname_callbacks
        .into_iter()
        .map(|(site, _helper, wrapper)| {
            Ok(GeneratedHostnameCallback {
                site: site.clone(),
                wrapper: wrapper.to_owned(),
                constructor: hostname_lifecycle.constructor_call().clone(),
                search: hostname_lifecycle.search_call().clone(),
                release_scope: hostname_lifecycle.release_scope(),
                bytes: hostname_peak.ok_or(Refusal::StorageLifecycle)?,
            })
        })
        .collect::<Result<Vec<_>, Refusal>>()?;
    let bundle = phases.into_bundle();
    Ok(GeneratedStorageComponents {
        bundle: [
            bundle.pattern_bytes,
            bundle.inline_bytes,
            bundle.format_bytes,
            bundle.peak,
        ],
        initializers,
        hostname_callbacks: callbacks,
    })
}

fn derive_storage_cleanup_composition(
    schedule: &storage::OwnerSchedule,
    lifecycle: &GeneratedFieldLifecycleData,
    components: &GeneratedStorageComponents,
    hostname_lifecycle: &operations::HostnameCacheLifecycle,
    stack_data: &Result<stack::GeneratedStackData, stack::GeneratedStackRefusal>,
) -> Result<StorageCleanupComposition, Refusal> {
    let resolved_stack_data = stack_data
        .as_ref()
        .map_err(|_error| Refusal::StorageLifecycle)?;
    let paths = resolved_stack_data
        .cache_cleanup_paths()
        .map_err(|_error| Refusal::StorageLifecycle)?;
    join_storage_cleanup_paths(schedule, lifecycle, components, hostname_lifecycle, &paths)
}

fn validate_unique_unwind_regions(
    lifecycle: &GeneratedFieldLifecycleData,
    unwind_paths: &[&stack::CacheCleanupPath],
) -> Result<(), Refusal> {
    let expected_count = lifecycle
        .initializers
        .len()
        .checked_add(1)
        .ok_or(Refusal::StorageLifecycle)?;
    let mut expected_regions = Vec::with_capacity(expected_count);
    expected_regions.push(lifecycle.initial_readiness.unwind_region.clone());
    expected_regions.extend(
        lifecycle
            .initializers
            .iter()
            .map(|cleanup| cleanup.unwind_region.clone()),
    );
    if expected_regions.iter().enumerate().any(|(index, region)| {
        expected_regions
            .iter()
            .take(index)
            .any(|prior| prior == region)
    }) || unwind_paths.iter().enumerate().any(|(index, path)| {
        !expected_regions.contains(&path.trigger)
            || unwind_paths
                .iter()
                .take(index)
                .any(|prior| prior.trigger == path.trigger)
    }) {
        return Err(Refusal::StorageLifecycle);
    }
    Ok(())
}

type ScheduledInitializer<'a> = (&'a str, &'a str, &'a Site, &'a [String]);

fn validate_initializer_cleanup(
    index: usize,
    initializers: &[ScheduledInitializer<'_>],
    lifecycle: &GeneratedFieldLifecycleData,
    components: &GeneratedStorageComponents,
    partial_paths: &[&stack::CacheCleanupPath],
    unwind_paths: &[&stack::CacheCleanupPath],
) -> Result<(), Refusal> {
    let ((field, program, initializer, completed_siblings), cleanup) = initializers
        .get(index)
        .zip(lifecycle.initializers.get(index))
        .ok_or(Refusal::StorageLifecycle)?;
    let partial = partial_paths
        .get(index)
        .copied()
        .ok_or(Refusal::StorageLifecycle)?;
    let component = components
        .initializers
        .get(index)
        .ok_or(Refusal::StorageLifecycle)?;
    let initialized_fields = initializers
        .iter()
        .take(index)
        .map(|(initialized_field, _, _, _)| (*initialized_field).to_owned())
        .collect::<Vec<_>>();
    if partial.initializer.as_ref() != Some(*initializer)
        || partial.trigger != cleanup.none_at
        || partial.initialized_fields != initialized_fields
        || !completed_siblings.iter().eq(initialized_fields.iter())
        || partial.drops != cleanup_duties(&cleanup.none_drops)
        || component.field.as_str() != *field
        || component.program.as_str() != *program
        || &component.initializer != *initializer
        || component.none_at != cleanup.none_at
        || component.unwind_region != cleanup.unwind_region
    {
        return Err(Refusal::StorageLifecycle);
    }
    let unwind = unwind_paths
        .iter()
        .find(|path| path.trigger == cleanup.unwind_region)
        .ok_or(Refusal::StorageLifecycle)?;
    if unwind.initializer.is_some()
        || unwind.initialized_fields != initialized_fields
        || unwind.drops != cleanup_duties(&cleanup.unwind_drops)
    {
        return Err(Refusal::StorageLifecycle);
    }
    Ok(())
}

fn validate_readiness_cleanup(
    lifecycle: &GeneratedFieldLifecycleData,
    unwind_paths: &[&stack::CacheCleanupPath],
) -> Result<(), Refusal> {
    let readiness = &lifecycle.initial_readiness;
    let readiness_path = unwind_paths
        .iter()
        .find(|path| path.trigger == readiness.unwind_region)
        .ok_or(Refusal::StorageLifecycle)?;
    if readiness_path.initializer.is_some()
        || !readiness_path.initialized_fields.is_empty()
        || readiness_path.drops != cleanup_duties(&readiness.unwind_drops)
    {
        return Err(Refusal::StorageLifecycle);
    }
    Ok(())
}

fn derive_storage_field_release(
    index: usize,
    initializers: &[ScheduledInitializer<'_>],
    lifecycle: &GeneratedFieldLifecycleData,
    components: &GeneratedStorageComponents,
    paths: &[stack::CacheCleanupPath],
    wrapper: &str,
) -> Result<StorageFieldRelease, Refusal> {
    use stack::CacheCleanupKind::{ReturnedNone, Unwind};

    let (field, program, initializer, completed_siblings) =
        *initializers.get(index).ok_or(Refusal::StorageLifecycle)?;
    let cleanup = lifecycle
        .initializers
        .get(index)
        .ok_or(Refusal::StorageLifecycle)?;
    let component = components
        .initializers
        .get(index)
        .ok_or(Refusal::StorageLifecycle)?;
    let partial = paths
        .iter()
        .find(|path| path.kind == ReturnedNone && path.initializer.as_ref() == Some(initializer))
        .ok_or(Refusal::StorageLifecycle)?;
    let unwind = paths
        .iter()
        .find(|path| path.kind == Unwind && path.trigger == cleanup.unwind_region)
        .ok_or(Refusal::StorageLifecycle)?;
    let initialized_fields = initializers
        .iter()
        .take(index)
        .map(|(initialized_field, _, _, _)| (*initialized_field).to_owned())
        .collect::<Vec<_>>();
    let wrapper_drop = lifecycle
        .wrapper_drop
        .get(index)
        .ok_or(Refusal::StorageLifecycle)?
        .clone();
    let expected_wrapper_drop = DropDutyData {
        field: field.to_owned(),
        program: program.to_owned(),
        site: initializer.clone(),
    };
    if partial.trigger != cleanup.none_at
        || partial.initialized_fields != initialized_fields
        || !completed_siblings.iter().eq(initialized_fields.iter())
        || partial.drops != cleanup_duties(&cleanup.none_drops)
        || unwind.initializer.is_some()
        || unwind.initialized_fields != initialized_fields
        || unwind.drops != cleanup_duties(&cleanup.unwind_drops)
        || component.field.as_str() != field
        || component.program.as_str() != program
        || &component.initializer != initializer
        || component.none_at != cleanup.none_at
        || component.unwind_region != cleanup.unwind_region
        || wrapper_drop != expected_wrapper_drop
    {
        return Err(Refusal::StorageLifecycle);
    }
    validate_cleanup_covered_by_wrapper(
        &initialized_fields,
        &partial.drops,
        &lifecycle.wrapper_drop,
    )?;
    validate_cleanup_covered_by_wrapper(
        &initialized_fields,
        &unwind.drops,
        &lifecycle.wrapper_drop,
    )?;
    Ok(StorageFieldRelease {
        wrapper: wrapper.to_owned(),
        field: field.to_owned(),
        program: program.to_owned(),
        initializer: initializer.clone(),
        completed_siblings: completed_siblings.to_vec(),
        partial_path: partial.trigger.clone(),
        partial_initialized_fields: partial.initialized_fields.clone(),
        partial_drops: partial.drops.clone(),
        unwind_path: unwind.trigger.clone(),
        unwind_initialized_fields: unwind.initialized_fields.clone(),
        unwind_drops: unwind.drops.clone(),
        wrapper_drop,
        component_bytes: component.bytes,
    })
}

fn derive_storage_field_releases(
    schedule: &storage::OwnerSchedule,
    lifecycle: &GeneratedFieldLifecycleData,
    components: &GeneratedStorageComponents,
    paths: &[stack::CacheCleanupPath],
) -> Result<Vec<StorageFieldRelease>, Refusal> {
    let initializers = schedule.initializers().collect::<Vec<_>>();
    let partial_count = paths
        .iter()
        .filter(|path| path.kind == stack::CacheCleanupKind::ReturnedNone)
        .count();
    let unwind_count = paths
        .iter()
        .filter(|path| path.kind == stack::CacheCleanupKind::Unwind)
        .count();
    let expected_unwind_count = initializers
        .len()
        .checked_add(1)
        .ok_or(Refusal::StorageLifecycle)?;
    if lifecycle.initializers.len() != initializers.len()
        || lifecycle.wrapper_drop.len() != initializers.len()
        || components.initializers.len() != initializers.len()
        || partial_count != initializers.len()
        || unwind_count != expected_unwind_count
    {
        return Err(Refusal::StorageLifecycle);
    }

    initializers
        .iter()
        .enumerate()
        .map(|(index, _)| {
            derive_storage_field_release(
                index,
                &initializers,
                lifecycle,
                components,
                paths,
                schedule.wrapper(),
            )
        })
        .collect()
}

fn validate_hostname_callback_cleanup(
    schedule: &storage::OwnerSchedule,
    components: &GeneratedStorageComponents,
    hostname_lifecycle: &operations::HostnameCacheLifecycle,
) -> Result<usize, Refusal> {
    let callbacks = schedule
        .callbacks()
        .filter(|(_, helper, _)| *helper == operations::Primitive::HostnameFormat)
        .collect::<Vec<_>>();
    if components.hostname_callbacks.len() != callbacks.len() {
        return Err(Refusal::StorageLifecycle);
    }
    if callbacks.is_empty() {
        if components.bundle[2] != 0 {
            return Err(Refusal::StorageLifecycle);
        }
    } else {
        let mut callback_bytes = BTreeSet::new();
        for (actual, (site, _helper, wrapper)) in
            components.hostname_callbacks.iter().zip(&callbacks)
        {
            if &actual.site != *site
                || actual.wrapper != *wrapper
                || &actual.constructor != hostname_lifecycle.constructor_call()
                || &actual.search != hostname_lifecycle.search_call()
                || actual.release_scope != hostname_lifecycle.release_scope()
                || actual.bytes == 0
            {
                return Err(Refusal::StorageLifecycle);
            }
            callback_bytes.insert(actual.bytes);
        }
        if callback_bytes.len() != 1
            || callback_bytes.first().copied() != Some(components.bundle[2])
        {
            return Err(Refusal::StorageLifecycle);
        }
    }
    Ok(callbacks.len())
}

fn check_component_prefix_coverage(
    components: &GeneratedStorageComponents,
) -> Result<usize, Refusal> {
    let [
        pattern_bytes,
        _inline_bytes,
        _format_bytes,
        bundle_peak_bytes,
    ] = components.bundle;
    let mut completed_bytes = 0_usize;
    let mut largest_prefix_bytes = 0_usize;
    for initializer in &components.initializers {
        let [actual_completed, constructor_bytes, actual_peak] = initializer.bytes;
        let expected_peak = actual_completed
            .checked_add(constructor_bytes)
            .ok_or(Refusal::StorageLifecycle)?;
        if actual_completed != completed_bytes
            || actual_peak != expected_peak
            || actual_peak > pattern_bytes
            || actual_peak > bundle_peak_bytes
        {
            return Err(Refusal::StorageLifecycle);
        }
        completed_bytes = actual_peak;
        largest_prefix_bytes = largest_prefix_bytes.max(actual_peak);
    }
    if completed_bytes != pattern_bytes {
        return Err(Refusal::StorageLifecycle);
    }
    Ok(largest_prefix_bytes)
}

// This composes source-owner projections; source semantics are tested by the
// storage, dispatcher and callback parsers that produce those projections.
fn join_storage_cleanup_paths(
    schedule: &storage::OwnerSchedule,
    lifecycle: &GeneratedFieldLifecycleData,
    components: &GeneratedStorageComponents,
    hostname_lifecycle: &operations::HostnameCacheLifecycle,
    paths: &[stack::CacheCleanupPath],
) -> Result<StorageCleanupComposition, Refusal> {
    use stack::CacheCleanupKind::{ReturnedNone, Unwind};

    check_option_map_transfer(schedule.wrapper(), lifecycle)?;
    let initializers = schedule.initializers().collect::<Vec<_>>();
    let field_count = initializers.len();
    if lifecycle.initializers.len() != field_count || components.initializers.len() != field_count {
        return Err(Refusal::StorageLifecycle);
    }
    let partial_paths = paths
        .iter()
        .filter(|path| path.kind == ReturnedNone)
        .collect::<Vec<_>>();
    let unwind_paths = paths
        .iter()
        .filter(|path| path.kind == Unwind)
        .collect::<Vec<_>>();
    if partial_paths.len() != field_count || field_count.checked_add(1) != Some(unwind_paths.len())
    {
        return Err(Refusal::StorageLifecycle);
    }
    validate_unique_unwind_regions(lifecycle, &unwind_paths)?;
    for (index, _) in initializers.iter().enumerate() {
        validate_initializer_cleanup(
            index,
            &initializers,
            lifecycle,
            components,
            &partial_paths,
            &unwind_paths,
        )?;
    }
    validate_readiness_cleanup(lifecycle, &unwind_paths)?;

    let expected_wrapper = initializers
        .iter()
        .map(|(field, program, site, _)| DropDutyData {
            field: (*field).to_owned(),
            program: (*program).to_owned(),
            site: (*site).clone(),
        })
        .collect::<Vec<_>>();
    if lifecycle.wrapper_drop != expected_wrapper {
        return Err(Refusal::StorageLifecycle);
    }

    let hostname_callbacks =
        validate_hostname_callback_cleanup(schedule, components, hostname_lifecycle)?;
    let largest_initializer_prefix_bytes = check_component_prefix_coverage(components)?;

    let component_sum = components.bundle[0]
        .checked_add(components.bundle[1])
        .and_then(|bytes| bytes.checked_add(components.bundle[2]))
        .ok_or(Refusal::StorageLifecycle)?;
    if component_sum != components.bundle[3] {
        return Err(Refusal::StorageLifecycle);
    }
    let field_releases = derive_storage_field_releases(schedule, lifecycle, components, paths)?;
    Ok(StorageCleanupComposition {
        fields: field_count,
        partial_return_paths: partial_paths.len(),
        unwind_paths: unwind_paths.len(),
        wrapper_drop_fields: lifecycle.wrapper_drop.len(),
        hostname_callbacks,
        largest_initializer_prefix_bytes,
        covered_bundle_peak_bytes: components.bundle[3],
        field_releases,
    })
}

#[derive(Clone, Copy)]
struct DispatchReleaseProofInputs<'a> {
    expected_release_roster: &'a [(String, String)],
    schedule: &'a storage::OwnerSchedule,
    lifecycle: &'a GeneratedFieldLifecycleData,
    cleanup: &'a StorageCleanupComposition,
    components: &'a GeneratedStorageComponents,
    stack_data: &'a stack::GeneratedStackData,
    owner: &'a str,
    marker: &'a str,
}

// This is a consistency cross-check between source-owner projections; source
// lifetime and release semantics are proved in their owning parsers.
fn check_dispatch_release_projection_consistency(
    association_result: Result<(&str, &str, [usize; 2]), &stack::DispatchRefusal>,
    release_roster: &[(String, String)],
    inputs: DispatchReleaseProofInputs<'_>,
) -> Result<(), Refusal> {
    let association = project_dispatch_association(association_result)?;
    let stack_paths = inputs
        .stack_data
        .cache_cleanup_paths()
        .map_err(|_error| Refusal::StorageLifecycle)?;
    let expected_field_releases = derive_storage_field_releases(
        inputs.schedule,
        inputs.lifecycle,
        inputs.components,
        &stack_paths,
    )?;
    require_dispatch_association(
        Ok(&association),
        inputs.owner,
        inputs.marker,
        inputs.schedule.roots().into(),
    )?;
    let field_count = inputs.schedule.initializers().count();
    let callback_count = inputs
        .schedule
        .callbacks()
        .filter(|(_, helper, _)| *helper == operations::Primitive::HostnameFormat)
        .count();
    let expected_unwind_paths = field_count
        .checked_add(1)
        .ok_or(Refusal::StorageLifecycle)?;
    let expected_largest_initializer_prefix = check_component_prefix_coverage(inputs.components)?;
    if release_roster != inputs.expected_release_roster
        || inputs.cleanup.fields != field_count
        || inputs.cleanup.partial_return_paths != field_count
        || inputs.cleanup.unwind_paths != expected_unwind_paths
        || inputs.cleanup.wrapper_drop_fields != inputs.lifecycle.wrapper_drop.len()
        || inputs.cleanup.wrapper_drop_fields != field_count
        || inputs.cleanup.hostname_callbacks != callback_count
        || inputs.cleanup.covered_bundle_peak_bytes != inputs.components.bundle[3]
        || inputs.cleanup.largest_initializer_prefix_bytes != expected_largest_initializer_prefix
        || inputs.cleanup.field_releases != expected_field_releases
    {
        return Err(Refusal::StorageLifecycle);
    }
    Ok(())
}

fn cleanup_duties(duties: &[DropDutyData]) -> Vec<stack::CacheCleanupDuty> {
    duties
        .iter()
        .map(|duty| stack::CacheCleanupDuty {
            field: duty.field.clone(),
            program: duty.program.clone(),
            site: duty.site.clone(),
        })
        .collect()
}

fn validate_cleanup_covered_by_wrapper(
    initialized_fields: &[String],
    cleanup_drops: &[stack::CacheCleanupDuty],
    wrapper_drops: &[DropDutyData],
) -> Result<(), Refusal> {
    let initialized = initialized_fields
        .iter()
        .map(String::as_str)
        .collect::<BTreeSet<_>>();
    if initialized.len() != initialized_fields.len() || cleanup_drops.len() != initialized.len() {
        return Err(Refusal::StorageLifecycle);
    }

    let mut wrapper_owners = BTreeMap::new();
    for drop in wrapper_drops {
        if wrapper_owners
            .insert(drop.field.as_str(), drop.program.as_str())
            .is_some()
        {
            return Err(Refusal::StorageLifecycle);
        }
    }

    let mut released = BTreeSet::new();
    for drop in cleanup_drops {
        if !initialized.contains(drop.field.as_str())
            || wrapper_owners.get(drop.field.as_str()).copied() != Some(drop.program.as_str())
            || !released.insert(drop.field.as_str())
        {
            return Err(Refusal::StorageLifecycle);
        }
    }
    if released != initialized {
        return Err(Refusal::StorageLifecycle);
    }
    Ok(())
}

fn derive_single_dispatch_storage(
    schedules: &[GeneratedStorageSchedule],
    graph: &Value,
) -> Result<SingleDispatchStorage, Refusal> {
    let expected_release_roster = dispatch_release_roster(graph)?;
    let mut scheduled_roster = schedules
        .iter()
        .map(|row| (row.owner.clone(), row.marker.clone()))
        .collect::<Vec<_>>();
    scheduled_roster.sort();
    if scheduled_roster != expected_release_roster {
        return Err(Refusal::StorageLifecycle);
    }
    let owner_peaks = schedules
        .iter()
        .map(|row| {
            let dispatch = row
                .dispatch
                .as_ref()
                .map_err(|_error| Refusal::StorageLifecycle)?;
            let components = row.components.as_ref().ok_or(Refusal::StorageLifecycle)?;
            let stack_data = row
                .stack
                .as_ref()
                .map_err(|_error| Refusal::StorageLifecycle)?;
            let actual_release_roster = dispatch
                .release_roster()
                .map(|(owner, marker)| (owner.to_owned(), marker.to_owned()))
                .collect::<Vec<_>>();
            check_dispatch_release_projection_consistency(
                Ok(dispatch.association()),
                &actual_release_roster,
                DispatchReleaseProofInputs {
                    expected_release_roster: &expected_release_roster,
                    schedule: &row.schedule,
                    lifecycle: &row.lifecycle,
                    cleanup: &row.cleanup,
                    components,
                    stack_data,
                    owner: &row.owner,
                    marker: &row.marker,
                },
            )?;
            let peak = components.bundle[3];
            Ok(((row.owner.clone(), row.marker.clone()), peak))
        })
        .collect::<Result<BTreeMap<_, _>, Refusal>>()?;
    let peak_bytes = maximum_owner_peak(&owner_peaks).ok_or(Refusal::StorageLifecycle)?;
    Ok(SingleDispatchStorage {
        owner_peaks,
        peak_bytes,
    })
}

fn dispatch_release_roster(graph: &Value) -> Result<Vec<(String, String)>, Refusal> {
    let declarations = graph
        .get("declarations")
        .and_then(Value::as_array)
        .filter(|declarations| !declarations.is_empty())
        .ok_or(Refusal::StorageLifecycle)?;
    let mut roster = Vec::with_capacity(declarations.len());
    let mut identities = BTreeSet::new();
    for declaration in declarations {
        let owner = declaration
            .get("owner")
            .and_then(Value::as_str)
            .filter(|owner| !owner.is_empty())
            .ok_or(Refusal::StorageLifecycle)?;
        let marker = declaration
            .get("marker")
            .and_then(Value::as_str)
            .filter(|marker| !marker.is_empty())
            .ok_or(Refusal::StorageLifecycle)?;
        if !identities.insert((owner.to_owned(), marker.to_owned())) {
            return Err(Refusal::StorageLifecycle);
        }
        roster.push((owner.to_owned(), marker.to_owned()));
    }
    roster.sort();
    Ok(roster)
}

fn derive_generated_storage_schedules(
    view: ValidationView<'_>,
    bodies: &Bodies<'_>,
    forwarding: Option<&operations::source_syntax::OriginalCall>,
    hostname_lifecycle: &operations::HostnameCacheLifecycle,
) -> Result<Vec<GeneratedStorageSchedule>, Refusal> {
    let classified = bodies
        .analyses()
        .iter()
        .map(|(owner, marker, analysis)| {
            analysis
                .as_ref()
                .map(|body| (owner, marker, body))
                .map_err(|_error| Refusal::IncompleteSource)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut generated_storage = Vec::new();
    for (owner, marker, body) in classified {
        let schedule = storage::owner_schedule_data(body.recipe(), view.graph(), owner, marker)
            .map_err(|_error| Refusal::StorageLifecycle)?;
        let lifecycle = schedule
            .generated_field_lifecycle(body.recipe())
            .map_err(|_error| Refusal::StorageLifecycle)?;
        let stack = stack::generated_stack_data(body.recipe(), &schedule);
        if schedule
            .callbacks()
            .any(|(_, helper, _)| helper == operations::Primitive::HostnameFormat)
            && stack.is_err()
        {
            return Err(Refusal::StorageLifecycle);
        }
        let components = derive_generated_storage_components(
            &schedule,
            body.recipe(),
            owner,
            marker,
            view,
            hostname_lifecycle,
        )?;
        let lifecycle_data = GeneratedFieldLifecycleData::from_source(&lifecycle);
        let cleanup = derive_storage_cleanup_composition(
            &schedule,
            &lifecycle_data,
            &components,
            hostname_lifecycle,
            &stack,
        )?;
        generated_storage.push(GeneratedStorageSchedule {
            owner: owner.clone(),
            marker: marker.clone(),
            lifecycle: lifecycle_data,
            components: Some(components),
            cleanup,
            stack,
            dispatch: stack::generated_dispatch_stack_data(
                body.recipe(),
                &schedule,
                view.graph(),
                owner,
                marker,
                forwarding.ok_or(Refusal::FormatProfile)?,
                bodies.auxiliary(),
            ),
            schedule,
        });
    }
    Ok(generated_storage)
}

struct CurrentGeneratedDerivations {
    generated_storage: Vec<GeneratedStorageSchedule>,
    single_dispatch_storage: Result<SingleDispatchStorage, Refusal>,
    storage_work_join: Result<StorageWorkJoin, Refusal>,
    callback_storage_peak_bytes: Result<usize, Refusal>,
    storage_entropy_population: Result<StorageEntropyPopulation, Refusal>,
    generated_helper_effects: Result<operations::WorkLedger, Refusal>,
    partial_source_work: Result<operations::WorkLedger, Refusal>,
    engine_source_work: Result<operations::WorkLedger, Refusal>,
    generated_structural_absence: Result<GeneratedAbsenceRows, Refusal>,
    generated_property_sources: Result<GeneratedPropertyRows, Refusal>,
}

fn derive_current_generated(
    view: ValidationView<'_>,
    bodies: &Bodies<'_>,
    forwarding: Option<&operations::source_syntax::OriginalCall>,
    hostname_lifecycle: &operations::HostnameCacheLifecycle,
    storage_work: Option<StorageWorkFacts<'_>>,
) -> Result<CurrentGeneratedDerivations, Refusal> {
    let generated_storage =
        derive_generated_storage_schedules(view, bodies, forwarding, hostname_lifecycle)?;
    let single_dispatch_storage = Ok(derive_single_dispatch_storage(
        &generated_storage,
        view.graph(),
    )?);
    let storage_work_join = storage_work.map_or(Err(Refusal::IncompleteSource), |facts| {
        let inputs = storage_work_schedule_inputs(&generated_storage)?;
        derive_storage_work_join(&inputs, facts.declarations)
    });
    let callback_storage_peak_bytes = storage_work_join
        .as_ref()
        .map_err(|_error| Refusal::StorageLifecycle)
        .and_then(derive_callback_storage_peak_bytes);
    let storage_entropy_population =
        derive_storage_entropy_for_facts(storage_work, &storage_work_join);
    let helper_inputs = storage_work.map_or(Err(Refusal::HelperWork), |facts| {
        collect_generated_helper_inputs(bodies, facts)
    });
    let generated_helper_effects =
        storage_work.map_or(Err(Refusal::MissingComponentStoragePremise), |facts| {
            derive_generated_helper_profile_effects(
                helper_inputs
                    .as_ref()
                    .map_err(|_error| Refusal::MissingComponentStoragePremise)?,
                facts,
            )
            .map_err(|_error| Refusal::MissingComponentStoragePremise)
        });
    let generated_work = storage_work.map_or(Err(Refusal::HelperWork), |facts| {
        derive_partial_source_work(&helper_inputs, facts, &storage_work_join)
    });
    let (partial_source_work, engine_source_work) = match generated_work {
        Ok(work) => (Ok(work.helper_and_search), work.with_engine),
        Err(error) => (Err(error), Err(error)),
    };
    let generated_structural_absence = helper_inputs
        .as_ref()
        .map_err(|_error| Refusal::HelperWork)
        .and_then(retain_generated_structural_absence);
    let generated_property_sources = helper_inputs
        .as_ref()
        .map_err(|_error| Refusal::HelperWork)
        .and_then(retain_generated_property_sources);
    Ok(CurrentGeneratedDerivations {
        generated_storage,
        single_dispatch_storage,
        storage_work_join,
        callback_storage_peak_bytes,
        storage_entropy_population,
        generated_helper_effects,
        partial_source_work,
        engine_source_work,
        generated_structural_absence,
        generated_property_sources,
    })
}

struct CurrentOwnSourceCosts {
    source_policy: Result<[u64; 3], admission::SourceArithmeticRefusal>,
    owned_type_rules: Result<OwnedTypeRuleData, Refusal>,
    caller_storage_source: Result<CallerStorageSourceComposition, Refusal>,
    scalar_prefix_work: Result<operations::premises::ScalarPrefixWork, Refusal>,
    coordinator_source_work: Result<CoordinatorSourceWork, Refusal>,
    coordinator_scalar_storage: Result<CoordinatorScalarStorage, Refusal>,
}

fn derive_current_own_source(facts: Option<StorageWorkFacts<'_>>) -> CurrentOwnSourceCosts {
    CurrentOwnSourceCosts {
        source_policy: source_policy_for_facts(facts),
        owned_type_rules: facts.map_or(Err(Refusal::IncompleteSource), retain_owned_type_rules),
        caller_storage_source: facts.map_or(
            Err(Refusal::MissingCallerStorageComposition),
            derive_caller_storage_source,
        ),
        // One P_i includes a complete, possibly refusing measurement prefix.
        // This operand is not V_i or a claim about total attempts.
        scalar_prefix_work: facts.map_or(Err(Refusal::HelperWork), derive_scalar_prefix_work),
        coordinator_source_work: facts
            .map_or(Err(Refusal::HelperWork), derive_coordinator_source_work),
        coordinator_scalar_storage: facts.map_or(
            Err(Refusal::MissingComponentStoragePremise),
            derive_coordinator_scalar_storage,
        ),
    }
}

fn derive_current_derivations(
    view: ValidationView<'_>,
    bodies: &Bodies<'_>,
    forwarding: Option<&operations::source_syntax::OriginalCall>,
    hostname_lifecycle: &operations::HostnameCacheLifecycle,
    storage_work: Option<StorageWorkFacts<'_>>,
) -> Result<DerivationResults, Refusal> {
    let CurrentGeneratedDerivations {
        generated_storage,
        single_dispatch_storage,
        storage_work_join,
        callback_storage_peak_bytes,
        storage_entropy_population,
        generated_helper_effects: effects,
        partial_source_work,
        engine_source_work,
        generated_structural_absence,
        generated_property_sources,
    } = derive_current_generated(view, bodies, forwarding, hostname_lifecycle, storage_work)?;
    let CurrentStructuralStackSources {
        partial: partial_structural_stack_source,
        formats: format_stack_source,
        closed: complete_structural_stack_source,
    } = derive_current_structural_stack_sources(&generated_storage, bodies, storage_work);
    let CurrentOwnSourceCosts {
        source_policy,
        owned_type_rules,
        caller_storage_source,
        scalar_prefix_work,
        coordinator_source_work,
        coordinator_scalar_storage,
    } = derive_current_own_source(storage_work);
    let mut storage_proof_inputs = StorageProofInputs::from_source_schedules(
        &generated_storage,
        &single_dispatch_storage,
        &storage_work_join,
        &storage_entropy_population,
        effects.as_ref().map(|_| ()).map_err(|error| *error),
        Err(Refusal::MissingCallerStorageComposition),
    );
    let symbolic_storage_source = current_symbolic_storage(
        &SymbolicStorageInputs {
            schedules: &generated_storage,
            caller: &caller_storage_source,
            coordinator: &coordinator_scalar_storage,
            coordinator_work: &coordinator_source_work,
            stack_source: &partial_structural_stack_source,
            formats: &format_stack_source,
            helper_effects: &effects,
            proof: &storage_proof_inputs,
            binding: view.binding(),
        },
        storage_work,
    );
    // Storage release-only coverage is source/type/premise-bound and does not
    // depend on a Work/Stack node population or on the whole Stack result.
    storage_proof_inputs.caller_storage_composition = symbolic_storage_source
        .as_ref()
        .map(|_| ())
        .map_err(|error| *error);
    let work_plans = current_source_work_plans(
        bodies,
        storage_work,
        &source_policy,
        &coordinator_source_work,
        &scalar_prefix_work,
    );
    let storage = derive_storage_result(
        &storage_work_join,
        &callback_storage_peak_bytes,
        &storage_entropy_population,
        storage_proof_inputs.join_work_draft4_owners(&work_plans.generated),
    );
    let work_formula = current_work_formula(
        storage_work,
        &work_plans,
        &coordinator_source_work,
        &scalar_prefix_work,
    );
    let [work, attempted_work] = current_work_results(&work_formula);
    Ok(DerivationResults {
        shape_correspondence: current_shape_status(&work_plans.shape),
        work_plans,
        work_formula,
        source_policy,
        owned_type_rules,
        caller_storage_source,
        symbolic_storage_source,
        generated_structural_absence,
        generated_property_sources,
        scalar_prefix_work,
        format_stack_source,
        coordinator_source_work,
        coordinator_scalar_storage,
        storage,
        work,
        partial_source_work,
        engine_source_work,
        structural_stack: structural_stack_result(&complete_structural_stack_source),
        complete_structural_stack_source,
        partial_structural_stack_source,
        attempted_work,
        generated_storage,
        single_dispatch_storage,
        storage_work_join,
        callback_storage_peak_bytes,
        storage_entropy_population,
        storage_proof_inputs,
    })
}

#[derive(Debug, Eq, PartialEq)]
struct CurrentSourceWorkPlans {
    generated: Result<operations::premises::generated::GeneratedWorkSource, Refusal>,
    shape: Result<correspondence::SourceShape, Refusal>,
    dispatcher: Result<dispatcher_work::OwnedDispatcherWork, Refusal>,
    preflight: Result<preflight_work::Projection, preflight_work::Refusal>,
    caller: Result<caller_work::Projection, caller_work::Refusal>,
    attempts: Result<attempts::OwnedPlan, attempts::Refusal>,
}

fn current_source_work_plans(
    bodies: &Bodies<'_>,
    facts: Option<StorageWorkFacts<'_>>,
    policy: &Result<[u64; 3], admission::SourceArithmeticRefusal>,
    coordinator: &Result<CoordinatorSourceWork, Refusal>,
    scalar: &Result<operations::premises::ScalarPrefixWork, Refusal>,
) -> CurrentSourceWorkPlans {
    let (generated, shape, dispatcher) =
        generated_work::source_projections(bodies, facts, policy, coordinator);
    let preflight = preflight_work::for_facts(facts, coordinator, scalar);
    let caller = caller_work::for_facts(facts, coordinator);
    let attempts = attempts::for_facts(facts, coordinator, &caller, &generated);
    CurrentSourceWorkPlans {
        generated: generated.inspect_err(|_error| work::source_refusal("plans/generated", None)),
        shape: shape.inspect_err(|_error| work::source_refusal("plans/shape", None)),
        dispatcher: dispatcher.inspect_err(|_error| work::source_refusal("plans/dispatcher", None)),
        preflight: preflight.inspect_err(|_error| work::source_refusal("plans/preflight", None)),
        caller: caller.inspect_err(|_error| work::source_refusal("plans/caller", None)),
        attempts: attempts.inspect_err(|_error| work::source_refusal("plans/attempts", None)),
    }
}

fn current_work_formula(
    source_facts: Option<StorageWorkFacts<'_>>,
    plans: &CurrentSourceWorkPlans,
    coordinator: &Result<CoordinatorSourceWork, Refusal>,
    scalar: &Result<operations::premises::ScalarPrefixWork, Refusal>,
) -> Result<combined_work::OwnedFormula, combined_work::Refusal> {
    let facts = source_facts.ok_or(combined_work::Refusal::Source)?;
    combined_work::compile(combined_work::Inputs {
        facts,
        plans,
        coordinator,
        scalar,
    })
}

fn current_complete_work_result(
    formula: &Result<combined_work::OwnedFormula, combined_work::Refusal>,
    gap: DerivationGap,
) -> DerivationResult {
    match formula {
        Ok(_) => DerivationResult::Complete,
        Err(_) => DerivationResult::Incomplete(gap),
    }
}

fn current_work_results(
    formula: &Result<combined_work::OwnedFormula, combined_work::Refusal>,
) -> [DerivationResult; 2] {
    [
        current_complete_work_result(formula, DerivationGap::PrimitiveWork),
        current_complete_work_result(formula, DerivationGap::CallerAttempts),
    ]
}

fn current_symbolic_storage(
    input: &SymbolicStorageInputs<'_>,
    facts: Option<StorageWorkFacts<'_>>,
) -> Result<SymbolicStorageParts, Refusal> {
    let source = facts.ok_or(Refusal::MissingCallerStorageComposition)?;
    derive_symbolic_storage_parts(input, source)
}

fn current_shape_status(source: &Result<correspondence::SourceShape, Refusal>) -> DerivationResult {
    match source {
        Ok(_) => DerivationResult::Complete,
        Err(_) => DerivationResult::Incomplete(DerivationGap::AffineCoefficients),
    }
}

fn source_policy_for_facts(
    facts: Option<StorageWorkFacts<'_>>,
) -> Result<[u64; 3], admission::SourceArithmeticRefusal> {
    facts.map_or(
        Err(admission::SourceArithmeticRefusal::SourcePolicy),
        |source| admission::native_source_policy(source.coordinator_source),
    )
}

fn derive_storage_entropy_for_facts(
    source_facts: Option<StorageWorkFacts<'_>>,
    storage_result: &Result<StorageWorkJoin, Refusal>,
) -> Result<StorageEntropyPopulation, Refusal> {
    let facts = source_facts.ok_or(Refusal::StorageEntropyPopulation)?;
    let storage = storage_result
        .as_ref()
        .map_err(|_error| Refusal::StorageEntropyPopulation)?;
    let seeds = facts
        .seed_entries
        .as_ref()
        .map_err(|_error| Refusal::StorageEntropyPopulation)?;
    derive_storage_entropy_population(storage, seeds.counts())
}

struct CurrentStructuralStackSources {
    partial: Result<StructuralStackSourceComposition, Refusal>,
    formats: Result<FormatStackSourceComposition, Refusal>,
    closed: Result<StructuralStackSourceClosure, Refusal>,
}

fn derive_current_structural_stack_sources(
    schedules: &[GeneratedStorageSchedule],
    bodies: &Bodies<'_>,
    storage_work: Option<StorageWorkFacts<'_>>,
) -> CurrentStructuralStackSources {
    let partial_structural_stack_source = storage_work
        .map_or(Err(Refusal::IncompleteSource), |facts| {
            derive_source_stack_for_facts(schedules, facts)
        });
    let format_stack_source = storage_work.map_or(Err(Refusal::IncompleteSource), |facts| {
        derive_format_stack_for_facts(&partial_structural_stack_source, bodies, facts)
    });
    let complete_structural_stack_source =
        storage_work.map_or(Err(Refusal::IncompleteSource), |facts| {
            derive_complete_structural_stack_source(
                &partial_structural_stack_source,
                &format_stack_source,
                schedules,
                bodies,
                facts,
            )
        });
    CurrentStructuralStackSources {
        partial: partial_structural_stack_source,
        formats: format_stack_source,
        closed: complete_structural_stack_source,
    }
}

fn derive_source_stack_for_facts(
    schedules: &[GeneratedStorageSchedule],
    facts: StorageWorkFacts<'_>,
) -> Result<StructuralStackSourceComposition, Refusal> {
    derive_partial_structural_stack_source(
        schedules,
        facts.input_stack,
        facts.coordinator_stack,
        facts.caller,
        facts.coordinator_calls,
        facts.histories,
    )
}

fn reached_storage_effects(
    schedules: &[GeneratedStorageSchedule],
) -> Result<Vec<ReachedStorageEffect>, Refusal> {
    let mut effects = Vec::new();
    let mut owners = BTreeSet::new();
    for schedule in schedules {
        if !owners.insert((schedule.owner.clone(), schedule.marker.clone()))
            || !schedule.schedule.primitive_storage_is_complete()
        {
            return Err(Refusal::MissingComponentStoragePremise);
        }
        for (site, primitive, callee, disposition) in schedule.schedule.primitive_storage() {
            let effect = disposition.ok_or(Refusal::MissingComponentStoragePremise)?;
            // Exhaustive: a newly added effect must acquire a disposition.
            match effect {
                storage::PrimitiveStorageEffect::ExistingCacheBundle
                | storage::PrimitiveStorageEffect::HostnameCallbackCache
                | storage::PrimitiveStorageEffect::NoAdditionalHeap
                | storage::PrimitiveStorageEffect::Draft4StringTemporary => {}
            }
            effects.push(ReachedStorageEffect {
                owner: schedule.owner.clone(),
                marker: schedule.marker.clone(),
                site: site.clone(),
                primitive,
                callee: callee.to_owned(),
                effect,
            });
        }
    }
    if effects.is_empty() {
        return Err(Refusal::MissingComponentStoragePremise);
    }
    Ok(effects)
}

fn checked_storage_expiry(
    caller: &CallerStorageSourceComposition,
    outer: &StructuralStackSourceComposition,
) -> Result<StackExpiryBinding, Refusal> {
    let mut bindings = caller.protocols.iter().filter_map(|protocol| {
        if let work::SourceLifeRule::NativeExpiryBorrow {
            closure,
            clock,
            captures,
        } = &protocol.source
        {
            Some((protocol, closure, clock, captures))
        } else {
            None
        }
    });
    let (protocol, closure, clock, captures) = bindings
        .next()
        .ok_or(Refusal::MissingCallerStorageComposition)?;
    if bindings.next().is_some()
        || protocol.effect != type_support::SchemaLifeEffect::ExpiryEnvironmentBorrowsCallerOwners
        || !protocol.owners.is_empty()
        || captures.is_empty()
        || captures
            .iter()
            .any(|(_, ty)| !matches!(&**ty, syn::Type::Reference(_)))
    {
        return Err(Refusal::MissingCallerStorageComposition);
    }
    let closure_source = closure
        .source()
        .context_source()
        .ok_or(Refusal::MissingCallerStorageComposition)?;
    let clock_source = clock
        .source()
        .context_source()
        .ok_or(Refusal::MissingCallerStorageComposition)?;
    if stack_source_site(closure_source, closure.expression(), 0)?
        != outer.expiry_stack_binding.closure
        || stack_source_site(clock_source, clock.expression(), 0)?
            != outer.expiry_stack_binding.clock_site
        || !outer.unresolved_expiry_bodies.is_empty()
    {
        return Err(Refusal::MissingCallerStorageComposition);
    }
    // This existing check joins original census invocations to the original
    // callback/caller argument; it is not a proof from two copied labels.
    check_expiry_stack_requirements(
        &outer.callback_stack_source.paths,
        &outer.expiry_stack_binding,
    )?;
    Ok(outer.expiry_stack_binding.clone())
}

fn borrowed_environment_storage(
    source: &CoordinatorSourceWork,
) -> Result<SymbolicStorageExpression, Refusal> {
    let native = source
        .source
        .native_closures
        .as_ref()
        .ok_or(Refusal::MissingComponentStoragePremise)?;
    let mut seen = Vec::new();
    let mut inline_upper = 0_u64;
    for lifetime in &native.environments {
        let environment = &lifetime.environment;
        if seen.contains(&environment.identity) || environment.inline_operand.is_empty() {
            return Err(Refusal::MissingComponentStoragePremise);
        }
        seen.push(environment.identity.clone());
        for capture in &environment.captures {
            match capture.access {
                work::closure_env::CaptureAccess::SharedBorrow
                | work::closure_env::CaptureAccess::MutableBorrow => {}
            }
            if capture.declaration.is_empty() || capture.place.is_empty() {
                return Err(Refusal::MissingComponentStoragePremise);
            }
        }
        // Reuse the approved ABI-conditional ceiling from its source owner.
        // Summing all environments conservatively covers their overlap.
        inline_upper = inline_upper
            .checked_add(
                environment
                    .inline_storage_upper()
                    .map_err(|_error| Refusal::MissingComponentStoragePremise)?,
            )
            .ok_or(Refusal::MissingComponentStoragePremise)?;
    }
    if seen.is_empty() {
        return Err(Refusal::MissingComponentStoragePremise);
    }
    Ok(SymbolicStorageExpression::BorrowedEnvironments {
        environments: native.environments.clone(),
        inline_upper,
    })
}

fn entropy_storage_constructors(
    schedules: &[GeneratedStorageSchedule],
) -> Result<ThreadRetainedStorage, Refusal> {
    let mut constructors = Vec::new();
    for schedule in schedules {
        let components = schedule
            .components
            .as_ref()
            .ok_or(Refusal::MissingEntropyLifetimeComposition)?;
        for (_, program, site, _) in schedule.schedule.initializers() {
            constructors.push(EntropyStorageConstructor::Generated {
                owner: schedule.owner.clone(),
                marker: schedule.marker.clone(),
                site: site.clone(),
                program: program.to_owned(),
            });
        }
        for callback in &components.hostname_callbacks {
            constructors.push(EntropyStorageConstructor::Hostname {
                owner: schedule.owner.clone(),
                marker: schedule.marker.clone(),
                site: callback.site.clone(),
                constructor: callback.constructor.clone(),
            });
        }
    }
    if constructors.is_empty() {
        return Err(Refusal::MissingEntropyLifetimeComposition);
    }
    Ok(ThreadRetainedStorage {
        slot: THREAD_RETAINED_RANDOM_STATE_STORAGE_FACT,
        constructors,
        target_bytes: None,
        constructor_service_slot: "entropy_service_facts",
    })
}

fn checked_reporting_handoff(
    caller: &CallerStorageSourceComposition,
) -> Result<Vec<CallerStorageProtocol>, Refusal> {
    let handoffs = caller
        .protocols
        .iter()
        .filter(|protocol| {
            matches!(
                &protocol.source,
                work::SourceLifeRule::ReportingHandoff { .. }
            )
        })
        .cloned()
        .collect::<Vec<_>>();
    let [handoff] = handoffs.as_slice() else {
        return Err(Refusal::MissingCallerStorageComposition);
    };
    if handoff.effect != type_support::SchemaLifeEffect::MixedReportingTransferNotRetirement
        || handoff.owners.is_empty()
    {
        return Err(Refusal::MissingCallerStorageComposition);
    }
    Ok(handoffs)
}

fn checked_default_release_storage(
    caller: &CallerStorageSourceComposition,
    facts: StorageWorkFacts<'_>,
    binding: &Value,
) -> Result<type_support::DefaultReleaseStorage, Refusal> {
    let paired = facts
        .own_types
        .retirement()
        .map_err(|_error| Refusal::MissingComponentStoragePremise)?;
    let release = paired
        .default_release_storage(facts.numeric)
        .map_err(|_error| Refusal::MissingComponentStoragePremise)?;
    if release.premise().binding() != binding
        || release.premise().targets().is_empty()
        || release.roots() != paired.roots()
    {
        return Err(Refusal::MissingComponentStoragePremise);
    }
    for protocol in &caller.protocols {
        match protocol.effect {
            type_support::SchemaLifeEffect::VacantEntryAndEagerKey
            | type_support::SchemaLifeEffect::PushTransfersOrRetiresItsInitializedArgumentOnUnwind
            | type_support::SchemaLifeEffect::RetainDriverRetiresRejectedImpAndGuardPreservesSuffix
            | type_support::SchemaLifeEffect::EnclosingScopedVectorOwnsSchemaUnwind => {
                for owner in &protocol.owners {
                    if release.effect(owner).map_err(|_error| Refusal::MissingComponentStoragePremise)?
                        != type_support::RequestedHeapReleaseEffect::ReleaseExistingOnly
                    {
                        return Err(Refusal::MissingComponentStoragePremise);
                    }
                }
            }
            type_support::SchemaLifeEffect::BorrowReturnDoesNotRetireRequest
            | type_support::SchemaLifeEffect::ExpiryEnvironmentBorrowsCallerOwners
            | type_support::SchemaLifeEffect::MixedReportingTransferNotRetirement => {}
        }
    }
    // This qualitative effect is independent of n/depth: it covers only the
    // approved default release interfaces, not allocator-internal residency,
    // CPU, frame size, or a whole-owner drop price. Work/Stack keep their caps.
    Ok(release)
}

fn derive_symbolic_storage_parts(
    input: &SymbolicStorageInputs<'_>,
    facts: StorageWorkFacts<'_>,
) -> Result<SymbolicStorageParts, Refusal> {
    let caller = input.caller.as_ref().map_err(|error| *error)?;
    let coordinator = input.coordinator.as_ref().map_err(|error| *error)?;
    let coordinator_work = input.coordinator_work.as_ref().map_err(|error| *error)?;
    let outer = input.stack_source.as_ref().map_err(|error| *error)?;
    let formats = input.formats.as_ref().map_err(|error| *error)?;
    let catalogue = facts.catalogue_storage.as_ref().map_err(|error| *error)?;
    let helper_effects = input.helper_effects.as_ref().map_err(|error| *error)?;
    let draft4 = input
        .proof
        .draft4_composition
        .as_ref()
        .map_err(|error| *error)?;
    input
        .proof
        .entropy_lifetime_composition
        .as_ref()
        .map_err(|error| *error)?;
    input
        .proof
        .primitive_storage_coverage
        .as_ref()
        .map_err(|error| *error)?;
    let checked_coordinator = derive_coordinator_scalar_storage(facts)?;
    if *caller != derive_caller_storage_source(facts)?
        || *coordinator != checked_coordinator
        || caller.coverage.reporting_requested_bytes() != &caller.requested_bytes_upper
        || caller.coverage.borrowed_storage().source_limits() != caller.request_limits.as_slice()
    {
        return Err(Refusal::MissingCallerStorageComposition);
    }
    check_source_generated_stack_rosters(outer, input.schedules, facts.histories)?;
    let expiry = checked_storage_expiry(caller, outer)?;
    let primitives = reached_storage_effects(input.schedules)?;
    let environments = borrowed_environment_storage(coordinator_work)?;
    let entropy = entropy_storage_constructors(input.schedules)?;
    let handoff = checked_reporting_handoff(caller)?;
    let expression = SymbolicStorageExpression::Sum(vec![
        SymbolicStorageExpression::SchemaReporting(Box::new(
            caller.coverage.reporting_requested_bytes().clone(),
        )),
        SymbolicStorageExpression::SerialDispatch(draft4.storage.clone()),
        environments,
        SymbolicStorageExpression::EntropyBoundaries(Box::new(entropy.clone())),
    ]);
    let default_release = checked_default_release_storage(caller, facts, input.binding)?;
    Ok(SymbolicStorageParts {
        existing_request_owner: caller.coverage.borrowed_storage().clone(),
        expression,
        primitives,
        helper_effects: helper_effects.clone(),
        coordinator: checked_coordinator.native_helpers,
        coordinator_effects: coordinator.sites.clone(),
        scalar_exclusion: coordinator.scalar_exclusion.clone(),
        catalogue_owners: catalogue.selection.public_owners.clone(),
        expiry,
        format_paths: formats.paths.clone(),
        entropy,
        external_reporting_handoff: handoff,
        default_release,
    })
}

fn derive_caller_storage_source(
    facts: StorageWorkFacts<'_>,
) -> Result<CallerStorageSourceComposition, Refusal> {
    let caller = facts
        .caller
        .as_ref()
        .map_err(|_error| Refusal::MissingCallerStorageComposition)?;
    let paired = facts
        .own_types
        .retirement()
        .map_err(|_error| Refusal::MissingCallerStorageComposition)?;
    let joined = paired
        .bind_caller_storage(caller)
        .map_err(|_error| Refusal::MissingCallerStorageComposition)?;
    let inputs = caller
        .storage_coverage_inputs()
        .map_err(|_error| Refusal::MissingCallerStorageComposition)?;
    let coverage = joined
        .common_coverage(&inputs, facts.numeric)
        .map_err(|_error| Refusal::MissingCallerStorageComposition)?;
    let fields = joined.fields();
    Ok(CallerStorageSourceComposition {
        fields: [
            fields.request(),
            fields.impression(),
            fields.report(),
            fields.scoped(),
            fields.key(),
        ]
        .map(|owner| (owner.id().clone(), owner.rule().clone())),
        request_fields: [
            fields.impression_vector().clone(),
            fields.request_field().clone(),
        ],
        request_limits: joined.source().request_limits().to_vec(),
        protocols: joined
            .protocols()
            .iter()
            .map(|protocol| CallerStorageProtocol {
                source: protocol.source().clone(),
                owners: protocol
                    .owners()
                    .iter()
                    .map(|owner| owner.id().clone())
                    .collect(),
                effect: protocol.effect(),
            })
            .collect(),
        requested_bytes_upper: joined.requested_bytes_upper().clone(),
        requirements: joined.requirements().to_vec(),
        coverage,
    })
}

fn derive_scalar_prefix_work(
    facts: StorageWorkFacts<'_>,
) -> Result<operations::premises::ScalarPrefixWork, Refusal> {
    facts
        .numeric
        .scalar_prefix_work(1)
        .map_err(|_error| Refusal::HelperWork)
}

fn retain_owned_type_rules(facts: StorageWorkFacts<'_>) -> Result<OwnedTypeRuleData, Refusal> {
    facts
        .own_types
        .retirement()
        .map(|rules| OwnedTypeRuleData {
            roots: rules.roots().to_vec(),
            nodes: rules.nodes().clone(),
            last_release: rules.last_release(),
        })
        .map_err(|_error| Refusal::IncompleteSource)
}

fn derive_format_stack_for_facts(
    partial_stack: &Result<StructuralStackSourceComposition, Refusal>,
    bodies: &Bodies<'_>,
    facts: StorageWorkFacts<'_>,
) -> Result<FormatStackSourceComposition, Refusal> {
    compose_format_stack_source(
        partial_stack
            .as_ref()
            .map_err(|_error| Refusal::IncompleteSource)?,
        facts
            .format_stack
            .as_ref()
            .map_err(|_error| Refusal::IncompleteSource)?,
        facts.coordinator_source,
        facts.calls,
        bodies.auxiliary(),
        facts.histories,
    )
}

fn derive_coordinator_source_work(
    facts: StorageWorkFacts<'_>,
) -> Result<CoordinatorSourceWork, Refusal> {
    use operations::premises::Premise;
    let source = work::native_budget_work(facts.coordinator_source, facts.calls, 1)
        .and_then(|source| {
            source.with_input_counter(facts.coordinator_source, facts.calls, facts.numeric, 1)
        })
        .map_err(|_error| Refusal::HelperWork)?;
    let mut h_calls = 0_u64;
    let mut e_calls = 0_u64;
    for effect in &source.effects {
        let target = match effect.premise {
            Premise::H => &mut h_calls,
            Premise::E => &mut e_calls,
            Premise::P1
            | Premise::P2
            | Premise::SeedMultiplicity
            | Premise::ProbeFactor
            | Premise::G
            | Premise::S1
            | Premise::S2
            | Premise::U1
            | Premise::J1
            | Premise::A1
            | Premise::R1
            | Premise::I1
            | Premise::N1 => return Err(Refusal::HelperWork),
        };
        *target = target
            .checked_add(effect.population_upper)
            .ok_or(Refusal::HelperWork)?;
    }
    let base_effects = facts
        .numeric
        .coordinator_base_effects(h_calls, e_calls)
        .map_err(|_error| Refusal::HelperWork)?;
    Ok(CoordinatorSourceWork {
        preflight_helpers_and_own: source
            .helper_base_effects(facts.numeric)
            .map_err(|_error| Refusal::HelperWork)?,
        input_counter_own: source
            .input_counter_own_work()
            .map_err(|_error| Refusal::HelperWork)?,
        source,
        base_effects,
    })
}

// C/I's closed auxiliary grammar proves the generated literal match/matches!
// bodies. The sealed body recheck below reuses that proof; this is not another
// dispatch parser or a heap claim inferred from callee/method spelling.
#[derive(Clone, Debug, Eq, PartialEq)]
struct CatalogueForwardingSource {
    functions: [operations::source_syntax::Ast<syn::ItemFn>; 2],
    generated: operations::source_syntax::Ast<syn::ItemMod>,
    calls: [operations::source_syntax::OriginalCall; 2],
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CatalogueSelectionStorage {
    public_owners: BTreeMap<String, String>,
    required_names: BTreeSet<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CatalogueStorageSource {
    forwarding: CatalogueForwardingSource,
    generated: [operations::source_syntax::Ast<syn::ItemFn>; 2],
    selection: CatalogueSelectionStorage,
    // Borrowed input/output and bool have no requested heap. Their inline
    // representation is still an independent target fact, not zero bytes.
    inline_sizes_unavailable: bool,
}

fn checked_catalogue_forwarders(
    source: &operations::CatalogueSourceBindings,
    census: &BTreeMap<String, Vec<operations::source_syntax::OriginalCall>>,
) -> Result<CatalogueForwardingSource, Refusal> {
    use operations::source_syntax::{original_calls, tokens};
    let [module] = source.generated.as_slice() else {
        return Err(Refusal::MissingComponentStoragePremise);
    };
    let expected_module: syn::ItemMod = syn::parse_quote! {
        #[cfg(any(not(target_arch = "wasm32"), feature = "schema-artifact-staging"))]
        #[expect(
            clippy::absolute_paths,
            reason = "the schema converter requires absolute custom-format paths in its generated scopes"
        )]
        mod generated {
            include!(concat!(env!("OUT_DIR"), "/schema-staging.rs"));
        }
    };
    if tokens(module) != tokens(&expected_module) || source.functions.len() != 2 {
        return Err(Refusal::MissingComponentStoragePremise);
    }
    let expected: [syn::ItemFn; 2] = [
        syn::parse_quote! {
            #[cfg(not(target_arch = "wasm32"))]
            pub(super) fn native_owner(name: &str) -> Option<&'static str> {
                generated::native_owner(name)
            }
        },
        syn::parse_quote! {
            #[cfg(not(target_arch = "wasm32"))]
            pub(super) fn native_required(name: &str) -> bool {
                generated::native_required(name)
            }
        },
    ];
    let mut functions = Vec::new();
    let mut calls = Vec::new();
    for profile in expected {
        let name = profile.sig.ident.to_string();
        let mut candidates = source
            .functions
            .iter()
            .filter(|function| function.sig.ident == profile.sig.ident);
        let actual = candidates
            .next()
            .ok_or(Refusal::MissingComponentStoragePremise)?;
        if candidates.next().is_some() || tokens(actual) != tokens(&profile) {
            return Err(Refusal::MissingComponentStoragePremise);
        }
        let original = original_calls(&name, &actual.block);
        let [call] = original.as_slice() else {
            return Err(Refusal::MissingComponentStoragePremise);
        };
        if census.get(&name) != Some(&original) {
            return Err(Refusal::MissingComponentStoragePremise);
        }
        functions.push(actual.clone());
        calls.push(call.clone());
    }
    Ok(CatalogueForwardingSource {
        functions: functions
            .try_into()
            .map_err(|_items| Refusal::MissingComponentStoragePremise)?,
        generated: module.clone(),
        calls: calls
            .try_into()
            .map_err(|_items| Refusal::MissingComponentStoragePremise)?,
    })
}

fn checked_catalogue_edges(
    graph: &Value,
    selection: &Value,
    census: &PublicNameCensus,
) -> Result<CatalogueSelectionStorage, Refusal> {
    let refusal = Refusal::MissingComponentStoragePremise;
    let auxiliary = graph.get("auxiliary").ok_or(refusal)?;
    if auxiliary.get("status").and_then(Value::as_str) != Some("Complete") {
        return Err(refusal);
    }
    let mut members = BTreeSet::new();
    for member in selection
        .get("members")
        .and_then(Value::as_array)
        .ok_or(refusal)?
    {
        let name = member.get("name").and_then(Value::as_str).ok_or(refusal)?;
        if name.is_empty() || !members.insert(name) {
            return Err(refusal);
        }
    }
    if census.names.is_empty() {
        return Err(refusal);
    }
    let mut expected = BTreeMap::new();
    let mut public_names = BTreeSet::new();
    for public in &census.names {
        if public.name.is_empty()
            || !members.contains(public.name.as_str())
            || !public_names.insert(public.name.as_str())
        {
            return Err(refusal);
        }
        if let Disposition::SchemaOwner(owner) = &public.disposition {
            if owner.is_empty() {
                return Err(refusal);
            }
            expected.insert(public.name.clone(), owner.clone());
        }
    }
    let mut owners = BTreeMap::new();
    let mut required_names = BTreeSet::new();
    for edge in auxiliary
        .get("dispatch_edges")
        .and_then(Value::as_array)
        .ok_or(refusal)?
    {
        match edge.get("from").and_then(Value::as_str) {
            Some("native_owner") => {
                let name = edge.get("member").and_then(Value::as_str).ok_or(refusal)?;
                let owner = edge.get("owner").and_then(Value::as_str).ok_or(refusal)?;
                if edge.get("role").and_then(Value::as_str) != Some("native-owner-lookup")
                    || edge.get("ownership").and_then(Value::as_str) != Some("literal-only")
                    || expected.get(name).map(String::as_str) != Some(owner)
                    || owners.insert(name.to_owned(), owner.to_owned()).is_some()
                {
                    return Err(refusal);
                }
            }
            Some("native_required") => {
                let name = edge.get("member").and_then(Value::as_str).ok_or(refusal)?;
                if edge.get("role").and_then(Value::as_str) != Some("native-required-predicate")
                    || edge.get("ownership").and_then(Value::as_str) != Some("literal-only")
                    || edge.get("policy_correspondence").and_then(Value::as_str)
                        != Some("accepted-source-owner")
                    || !members.contains(name)
                    || !required_names.insert(name.to_owned())
                {
                    return Err(refusal);
                }
            }
            _ => {}
        }
    }
    if owners != expected {
        return Err(refusal);
    }
    Ok(CatalogueSelectionStorage {
        public_owners: owners,
        required_names,
    })
}

fn captured_catalogue_functions(
    auxiliary: &[syn::Item],
) -> Result<[operations::source_syntax::Ast<syn::ItemFn>; 2], Refusal> {
    let mut functions = Vec::new();
    for name in ["native_owner", "native_required"] {
        let mut candidates = auxiliary.iter().filter_map(|item| {
            if let syn::Item::Fn(function) = item
                && function.sig.ident == name
            {
                Some(function)
            } else {
                None
            }
        });
        let actual = candidates
            .next()
            .ok_or(Refusal::MissingComponentStoragePremise)?;
        if candidates.next().is_some() {
            return Err(Refusal::MissingComponentStoragePremise);
        }
        functions.push(actual.clone().into());
    }
    functions
        .try_into()
        .map_err(|_items| Refusal::MissingComponentStoragePremise)
}

fn derive_catalogue_storage_source(
    seed: &CapturedSeed,
    view: ValidationView<'_>,
    bodies: &Bodies<'_>,
    census: &PublicNameCensus,
    hostname: &operations::HostnameCacheLifecycle,
    calls: &work::SourceCallCensus,
) -> Result<CatalogueStorageSource, Refusal> {
    recheck(seed, view, Some(bodies))?;
    let result = (|| {
        public_names::check_public_dispositions(seed, view, census)
            .map_err(|_error| Refusal::MissingComponentStoragePremise)?;
        let source = operations::current_catalogue_source_bindings(hostname)
            .map_err(|_error| Refusal::MissingComponentStoragePremise)?;
        let forwarding = checked_catalogue_forwarders(source, &calls.formats)?;
        let generated = captured_catalogue_functions(bodies.auxiliary())?;
        let selection = checked_catalogue_edges(view.graph(), view.selection(), census)?;
        Ok(CatalogueStorageSource {
            forwarding,
            generated,
            selection,
            inline_sizes_unavailable: true,
        })
    })();
    recheck(seed, view, Some(bodies))?;
    result
}

// Storage dispositions only for the existing schema coordinator/scalar path.
// Ok records this scoped projection, not whole Storage: delegated caller,
// catalogue and generated-engine owners still require their existing joins.
// Source matching precedes these reviewed profiles. No heap claim applies to
// generic Serialize/Counter callers, caller expiry bodies or generated engines.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CoordinatorStorageProfile {
    FixedH,
    FixedShellE,
    BorrowedAccessorA1,
    BorrowedScalarS1S2,
    ScalarOkAdapter,
    ExcludedCounterError,
    OwnInputCall,
    OwnBudgetCall,
    CallerExpiry,
    CatalogLookup,
    GeneratedValidation,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CoordinatorStorageSite {
    call: operations::source_syntax::OriginalCall,
    profile: CoordinatorStorageProfile,
}

#[derive(Debug, Eq, PartialEq)]
struct CoordinatorScalarStorage {
    definitions: Vec<(work::SourceRole, operations::source_syntax::Ast<syn::Item>)>,
    functions: Vec<String>,
    sites: Vec<CoordinatorStorageSite>,
    native_helpers: work::CoordinatorProjection,
    scalar_exclusion: ScalarStorageExclusion,
    // These are original scopes, not a blanket Counter/serializer theorem.
    scalar_ok_only_functions: [&'static str; 2],
    // No-new-heap never assigns zero inline/frame bytes. Those keep their
    // existing per-target representation/stack owners.
    inline_sizes_unavailable: bool,
    // F is owned by the native entry, while evaluate borrows &mut F. Its
    // actual environment and release must be joined to the caller, not zeroed.
    caller_expiry_payload_required: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ScalarStorageExclusion {
    sites: Vec<work::ScalarSourceDisposition>,
    counter_prefix_upper: u64,
    input_caps: [u64; 2],
}

type CoordinatorStorageFunction = (
    work::SourceRole,
    Option<&'static str>,
    &'static str,
    &'static str,
);

const COORDINATOR_STORAGE_FUNCTIONS: [CoordinatorStorageFunction; 16] = [
    (
        work::SourceRole::Native,
        None,
        "native_schema_required",
        "Native::native_schema_required",
    ),
    (
        work::SourceRole::Native,
        None,
        "native_schema_available",
        "Native::native_schema_available",
    ),
    (
        work::SourceRole::Native,
        None,
        "validate_native_parameters",
        "Native::validate_native_parameters",
    ),
    (
        work::SourceRole::Budget,
        Some("SchemaWorkBudget"),
        "new",
        "Budget::SchemaWorkBudget::new",
    ),
    (
        work::SourceRole::Budget,
        Some("SchemaWorkBudget"),
        "remaining",
        "Budget::SchemaWorkBudget::remaining",
    ),
    (
        work::SourceRole::Budget,
        Some("SchemaWorkBudget"),
        "evaluate",
        "Budget::SchemaWorkBudget::evaluate",
    ),
    (
        work::SourceRole::Input,
        None,
        "measure_schema_input",
        "Input::measure_schema_input",
    ),
    (
        work::SourceRole::Input,
        Some("InputMeasurement"),
        "charge_bytes",
        "Input::InputMeasurement::charge_bytes",
    ),
    (
        work::SourceRole::Input,
        Some("InputMeasurement"),
        "charge_node",
        "Input::InputMeasurement::charge_node",
    ),
    (
        work::SourceRole::Input,
        Some("InputMeasurement"),
        "check_string_len",
        "Input::InputMeasurement::check_string_len",
    ),
    (
        work::SourceRole::Input,
        Some("InputMeasurement"),
        "charge_string",
        "Input::InputMeasurement::charge_string",
    ),
    (
        work::SourceRole::Input,
        Some("InputMeasurement"),
        "enter_container",
        "Input::InputMeasurement::enter_container",
    ),
    (
        work::SourceRole::Input,
        Some("InputMeasurement"),
        "visit",
        "Input::InputMeasurement::visit",
    ),
    (
        work::SourceRole::JsonSize,
        Some("Counter"),
        "write",
        "JsonSize::Counter::write",
    ),
    (
        work::SourceRole::JsonSize,
        Some("Counter"),
        "flush",
        "JsonSize::Counter::flush",
    ),
    (
        work::SourceRole::JsonSize,
        None,
        "serialized_json_bytes",
        "JsonSize::serialized_json_bytes",
    ),
];

fn coordinator_storage_scope(function: &str) -> bool {
    ["Native::", "Budget::", "Input::", "JsonSize::"]
        .into_iter()
        .any(|prefix| function.starts_with(prefix))
}

fn coordinator_storage_functions(
    source: &work::CoordinatorSources,
    calls: &work::SourceCallCensus,
) -> Result<Vec<String>, Refusal> {
    for role in [
        work::SourceRole::Native,
        work::SourceRole::Budget,
        work::SourceRole::Input,
        work::SourceRole::JsonSize,
    ] {
        if !work::stack_profile_matches(source.definitions(), role) {
            return Err(Refusal::MissingComponentStoragePremise);
        }
    }
    let mut expected = BTreeSet::new();
    for &(role, owner, name, function) in &COORDINATOR_STORAGE_FUNCTIONS {
        let selected = work::stack_function(source.definitions(), role, owner, name)
            .map_err(|_error| Refusal::MissingComponentStoragePremise)?;
        let rows = calls
            .coordinator
            .get(function)
            .ok_or(Refusal::MissingComponentStoragePremise)?;
        if !selected.matches_profile()
            || *rows != operations::source_syntax::original_calls(function, selected.body())
            || !expected.insert(function.to_owned())
        {
            return Err(Refusal::MissingComponentStoragePremise);
        }
    }
    let actual = calls
        .coordinator
        .keys()
        .filter(|name| coordinator_storage_scope(name))
        .cloned()
        .collect::<BTreeSet<_>>();
    if actual != expected {
        return Err(Refusal::MissingComponentStoragePremise);
    }
    Ok(expected.into_iter().collect())
}

fn scalar_storage_exclusion(
    calls: &work::SourceCallCensus,
    numeric: &operations::premises::CurrentPremiseObservation,
    caps: [u64; 2],
) -> Result<ScalarStorageExclusion, Refusal> {
    let sites = work::scalar_source_dispositions(&calls.coordinator)
        .map_err(|_error| Refusal::MissingComponentStoragePremise)?;
    let prefix = numeric
        .scalar_prefix_work(1)
        .map_err(|_error| Refusal::MissingComponentStoragePremise)?;
    if sites.as_slice() != numeric.scalar_sites()
        || prefix.input_caps != caps
        || prefix.attempts != 1
        || numeric.scalar_counter_prefix_upper() != Some(prefix.counter_prefix_upper)
        || prefix.counter_prefix_upper == 0
        || prefix.counter_prefix_upper == u64::MAX
    {
        return Err(Refusal::MissingComponentStoragePremise);
    }
    // scalar_prefix_work checked both approved usize32/64 conversion profiles,
    // the frozen S1/S2 ceilings and the actual retained scalar protocol.
    let result = ScalarStorageExclusion {
        sites,
        counter_prefix_upper: prefix.counter_prefix_upper,
        input_caps: caps,
    };
    check_scalar_storage_scope(&result)?;
    Ok(result)
}

fn check_scalar_storage_scope(exclusion: &ScalarStorageExclusion) -> Result<(), Refusal> {
    let [
        work::ScalarSourceDisposition::PrecheckedStringOrKey(text),
        work::ScalarSourceDisposition::NullBoolNumber(value),
    ] = exclusion.sites.as_slice()
    else {
        return Err(Refusal::MissingComponentStoragePremise);
    };
    if exclusion.counter_prefix_upper == 0
        || exclusion.counter_prefix_upper == u64::MAX
        || exclusion.input_caps.contains(&0)
        || text.function != "Input::InputMeasurement::charge_string"
        || value.function != "Input::InputMeasurement::visit"
        || text.callee != "serialized_json_bytes"
        || value.callee != "serialized_json_bytes"
        || text.receiver.is_some()
        || value.receiver.is_some()
        || text.arguments.as_slice() != ["text"]
        || value.arguments.as_slice() != ["value"]
        || text.expression != "serialized_json_bytes (text)"
        || value.expression != "serialized_json_bytes (value)"
    {
        return Err(Refusal::MissingComponentStoragePremise);
    }
    Ok(())
}

fn scalar_storage_call(
    site: &work::ScalarSourceDisposition,
) -> &operations::source_syntax::OriginalCall {
    match site {
        work::ScalarSourceDisposition::PrecheckedStringOrKey(call)
        | work::ScalarSourceDisposition::NullBoolNumber(call) => call,
    }
}

fn coordinator_scalar_storage_site(
    call: &operations::source_syntax::OriginalCall,
    exclusion: &ScalarStorageExclusion,
) -> Result<CoordinatorStorageSite, Refusal> {
    use CoordinatorStorageProfile as Profile;
    check_scalar_storage_scope(exclusion)?;
    let scalar_sites = &exclusion.sites;
    let scalar = scalar_sites
        .iter()
        .map(scalar_storage_call)
        .any(|site| *site == *call);
    let scalar_adapter = call.callee == "map_err"
        && scalar_sites.iter().map(scalar_storage_call).any(|site| {
            site.function == call.function
                && call.receiver.as_deref() == Some(site.expression.as_str())
        });
    let profile = if scalar {
        Profile::BorrowedScalarS1S2
    } else if scalar_adapter {
        // The method runs on Ok; only its owning-error callback is excluded.
        Profile::ScalarOkAdapter
    } else if call.function == "JsonSize::Counter::write" && call.callee == "io :: Error :: other" {
        Profile::ExcludedCounterError
    } else if call.function == "JsonSize::Counter::write" && call.callee == "ok_or_else" {
        Profile::ScalarOkAdapter
    } else if call.function == "JsonSize::serialized_json_bytes"
        && call.callee == "serde_json :: to_writer"
    {
        Profile::BorrowedScalarS1S2
    } else {
        coordinator_storage_profile(call)?
    };
    Ok(CoordinatorStorageSite {
        call: call.clone(),
        profile,
    })
}

fn coordinator_storage_profile(
    call: &operations::source_syntax::OriginalCall,
) -> Result<CoordinatorStorageProfile, Refusal> {
    use CoordinatorStorageProfile as Profile;
    let profile = match call.callee.as_str() {
        "u64 :: try_from" | "checked_add" | "checked_sub" | "checked_mul" | "max" | "len"
        | "Counter :: default" | "get" => Profile::FixedH,
        "Ok" | "Err" | "Some" | "ok" | "and_then" | "map" | "map_err" | "ok_or" | "ok_or_else"
        | "unwrap_or_else" => Profile::FixedShellE,
        "is_some" => Profile::BorrowedAccessorA1,
        "charge_bytes"
        | "charge_node"
        | "check_string_len"
        | "charge_string"
        | "enter_container"
        | "visit"
        | "measure_schema_input" => Profile::OwnInputCall,
        "evaluate" => Profile::OwnBudgetCall,
        "expired" | "is_expired" => Profile::CallerExpiry,
        "validate" | "super :: staging :: validate_native" => Profile::GeneratedValidation,
        "super :: staging :: native_owner" | "super :: staging :: native_required" => {
            Profile::CatalogLookup
        }
        _ => return Err(Refusal::MissingComponentStoragePremise),
    };
    Ok(profile)
}

fn derive_coordinator_scalar_storage(
    facts: StorageWorkFacts<'_>,
) -> Result<CoordinatorScalarStorage, Refusal> {
    facts
        .catalogue_storage
        .as_ref()
        .map_err(|_error| Refusal::MissingComponentStoragePremise)?;
    // This also matches the native publication/OnceLock profile. Readiness
    // initializers themselves remain with C/I, not this runtime receipt.
    let native_helpers = work::native_budget_profiles(facts.coordinator_source, facts.calls, 1)
        .map_err(|_error| Refusal::MissingComponentStoragePremise)?;
    let functions = coordinator_storage_functions(facts.coordinator_source, facts.calls)?;
    let scalar_exclusion = scalar_storage_exclusion(
        facts.calls,
        facts.numeric,
        [
            facts.histories.input_limits.serialized_bytes,
            facts.histories.input_limits.nodes,
        ],
    )?;
    let mut sites = Vec::new();
    for function in &functions {
        for call in facts
            .calls
            .coordinator
            .get(function)
            .ok_or(Refusal::MissingComponentStoragePremise)?
        {
            sites.push(coordinator_scalar_storage_site(call, &scalar_exclusion)?);
        }
    }
    // Input recursion/implicit for protocols are borrowed, as pinned by the
    // complete Input profile and I1. Fixed owned locals/errors are exactly the
    // scalar declarations in those retained definitions. Caller expiry and
    // catalogue/engine bodies remain explicit delegated owners in sites.
    let definitions = facts
        .coordinator_source
        .definitions()
        .iter()
        .filter(|(role, _)| {
            matches!(
                role,
                work::SourceRole::Native
                    | work::SourceRole::Budget
                    | work::SourceRole::Input
                    | work::SourceRole::JsonSize
            )
        })
        .map(|(role, item)| (*role, item.clone().into()))
        .collect();
    Ok(CoordinatorScalarStorage {
        definitions,
        functions,
        sites,
        native_helpers,
        scalar_exclusion,
        scalar_ok_only_functions: [
            "JsonSize::Counter::write",
            "JsonSize::serialized_json_bytes",
        ],
        inline_sizes_unavailable: true,
        caller_expiry_payload_required: true,
    })
}
#[derive(Default)]
struct GeneratedHelperInputs {
    property_sources: Vec<(
        (String, String),
        Result<work::partition::PropertySourceBound, work::partition::CoupledRefusal>,
    )>,
    structural_absences: Vec<(
        (String, String),
        Result<work::partition::GeneratedStructuralAbsence, work::partition::CoupledRefusal>,
    )>,
    own_source: Vec<Result<operations::WorkLedger, work::partition::CoupledRefusal>>,
    accessors:
        Vec<Result<Vec<work::partition::AccessorSiteBound>, work::partition::CoupledRefusal>>,
    iterators: Vec<(work::partition::IteratorCollection, u64, u64)>,
    lookups: Vec<(u64, u64)>,
    numeric: Vec<(work::partition::NumericHelper, u64)>,
    strings: Vec<work::partition::StringSiteBound>,
}

impl GeneratedHelperInputs {
    fn extend(
        &mut self,
        bounds: &work::partition::CoupledSearchBounds,
        recipe: &operations::model::Recipe,
    ) -> Result<(), Refusal> {
        self.own_source
            .push(bounds.validation_own_source_work(recipe));
        self.own_source
            .push(bounds.factory_own_source_work(recipe).map(
                |[(_, source), (_, control), (_, scalar)]| {
                    operations::WorkLedger::own_source(source, control, scalar)
                },
            ));
        // Work-only joins must not mask an independently complete storage proof.
        self.accessors.push(bounds.accessor_site_bounds(recipe));
        self.accessors
            .push(bounds.factory_accessor_site_bounds(recipe));
        let iterators = bounds
            .iterator_site_bounds(recipe)
            .map_err(|_error| Refusal::HelperWork)?;
        self.iterators.extend(
            iterators
                .iter()
                .map(work::partition::IteratorSiteBound::effect_input),
        );
        let lookups = bounds
            .json_lookup_site_bounds(recipe)
            .map_err(|_error| Refusal::HelperWork)?;
        self.lookups.extend(
            lookups
                .iter()
                .map(work::partition::JsonLookupSiteBound::effect_input),
        );
        let numeric = bounds
            .numeric_site_bounds(recipe)
            .map_err(|_error| Refusal::HelperWork)?;
        self.numeric.extend(
            numeric
                .iter()
                .map(work::partition::NumericSiteBound::effect_input),
        );
        let strings = bounds
            .string_site_bounds(recipe)
            .map_err(|_error| Refusal::HelperWork)?;
        self.strings.extend(strings);
        Ok(())
    }
}

fn collect_generated_helper_inputs(
    bodies: &Bodies<'_>,
    facts: StorageWorkFacts<'_>,
) -> Result<GeneratedHelperInputs, Refusal> {
    if facts.histories.profiles.len() != bodies.analyses().len() {
        return Err(Refusal::HelperWork);
    }
    let mut recipes = BTreeMap::new();
    for (owner, marker, analysis) in bodies.analyses() {
        let body = analysis.as_ref().map_err(|_error| Refusal::HelperWork)?;
        if recipes
            .insert((owner.clone(), marker.clone()), body.recipe())
            .is_some()
        {
            return Err(Refusal::HelperWork);
        }
    }
    let mut inputs = GeneratedHelperInputs::default();
    let mut seen = BTreeSet::new();
    for profile in &facts.histories.profiles {
        let identity = (profile.owner.clone(), profile.marker.clone());
        if !seen.insert(identity.clone()) {
            return Err(Refusal::HelperWork);
        }
        let recipe = recipes.get(&identity).ok_or(Refusal::HelperWork)?;
        if &profile.recipe != *recipe {
            return Err(Refusal::HelperWork);
        }
        let bounds = profile
            .bounds
            .as_ref()
            .map_err(|_error| Refusal::HelperWork)?;
        if bounds.node_cap() != facts.histories.input_limits.nodes {
            return Err(Refusal::HelperWork);
        }
        inputs.extend(bounds, recipe)?;
        inputs.structural_absences.push((
            identity.clone(),
            bounds.generated_structural_absence(recipe),
        ));
        inputs
            .property_sources
            .push((identity, bounds.property_source_bound(recipe)));
    }
    if seen.len() != recipes.len() {
        return Err(Refusal::HelperWork);
    }
    Ok(inputs)
}

fn retain_generated_structural_absence(
    inputs: &GeneratedHelperInputs,
) -> Result<GeneratedAbsenceRows, Refusal> {
    if inputs.structural_absences.is_empty() {
        return Err(Refusal::HelperWork);
    }
    let mut rows = BTreeMap::new();
    for (identity, result) in &inputs.structural_absences {
        let proof = result.as_ref().map_err(|_error| Refusal::HelperWork)?;
        if proof.effect_input() != (0, 0) || rows.insert(identity.clone(), proof.clone()).is_some()
        {
            return Err(Refusal::HelperWork);
        }
    }
    Ok(rows)
}

fn retain_generated_property_sources(
    inputs: &GeneratedHelperInputs,
) -> Result<GeneratedPropertyRows, Refusal> {
    if inputs.property_sources.is_empty() {
        return Err(Refusal::HelperWork);
    }
    let mut rows = BTreeMap::new();
    for (identity, source) in &inputs.property_sources {
        let proof = source.as_ref().map_err(|_error| Refusal::HelperWork)?;
        proof
            .property_visits_upper()
            .map_err(|_error| Refusal::HelperWork)?;
        if rows.insert(identity.clone(), proof.clone()).is_some() {
            return Err(Refusal::HelperWork);
        }
    }
    Ok(rows)
}

fn derive_generated_helper_profile_effects(
    inputs: &GeneratedHelperInputs,
    facts: StorageWorkFacts<'_>,
) -> Result<operations::WorkLedger, Refusal> {
    let iterator_work = facts
        .numeric
        .i1_source_effects(&inputs.iterators)
        .map_err(|_error| Refusal::HelperWork)?;
    let lookup_work = facts
        .numeric
        .j1_source_effects(facts.histories.input_limits.nodes, &inputs.lookups)
        .map_err(|_error| Refusal::HelperWork)?;
    let numeric_work = facts
        .numeric
        .n1_source_effects(&inputs.numeric)
        .map_err(|_error| Refusal::HelperWork)?;
    let string_sites = inputs
        .strings
        .iter()
        .map(work::partition::StringSiteBound::effect_input)
        .collect::<Vec<_>>();
    let string_work = facts
        .numeric
        .r1_source_effects(&string_sites)
        .map_err(|_error| Refusal::HelperWork)?;
    let mut accessor_sites = Vec::new();
    for sites in &inputs.accessors {
        accessor_sites.extend(
            sites
                .as_ref()
                .map_err(|_error| Refusal::HelperWork)?
                .iter()
                .map(work::partition::AccessorSiteBound::effect_input),
        );
    }
    let accessor_work = facts
        .numeric
        .a1_source_effects(&accessor_sites)
        .map_err(|_error| Refusal::HelperWork)?;
    let combined = iterator_work
        .with_disjoint_lookup_work(&lookup_work)
        .and_then(|work| work.with_disjoint_helper_work(&numeric_work))
        .and_then(|work| work.with_disjoint_helper_work(&string_work))
        .and_then(|work| work.with_disjoint_helper_work(&accessor_work))
        .ok_or(Refusal::HelperWork)?;
    Ok(combined)
}

fn derive_generated_helper_work(
    inputs: &GeneratedHelperInputs,
    facts: StorageWorkFacts<'_>,
) -> Result<operations::WorkLedger, Refusal> {
    let mut combined = derive_generated_helper_profile_effects(inputs, facts)?;
    for source in &inputs.own_source {
        combined = combined
            .with_disjoint_own_source_work(source.as_ref().map_err(|_error| Refusal::HelperWork)?)
            .ok_or(Refusal::HelperWork)?;
    }
    Ok(combined)
}

struct GeneratedSourceWork {
    // Retain the original narrow inspected subtotal; it is not full Work.
    helper_and_search: operations::WorkLedger,
    with_engine: Result<operations::WorkLedger, Refusal>,
}

fn component_cache_inline_bytes() -> usize {
    size_of::<Cache>()
}

fn derive_partial_source_work(
    inputs: &Result<GeneratedHelperInputs, Refusal>,
    facts: StorageWorkFacts<'_>,
    storage_work_join_result: &Result<StorageWorkJoin, Refusal>,
) -> Result<GeneratedSourceWork, Refusal> {
    let helper_work = derive_generated_helper_work(
        inputs.as_ref().map_err(|_error| Refusal::HelperWork)?,
        facts,
    )?;
    let joined_storage_work = storage_work_join_result
        .as_ref()
        .map_err(|_error| Refusal::HelperWork)?;
    let search_transitions = derive_p1_search_transition_upper(
        &facts.histories.searches,
        facts.numeric.programs(),
        facts.numeric.program_search_transition_upper(),
        facts.declarations,
        joined_storage_work,
    )?;
    // This is the same conditional inline layout operand used by the cache
    // storage component above, not a physical/native-to-guest layout claim.
    let engine_work = facts
        .numeric
        .program_engine_work(Some(component_cache_inline_bytes()))
        .map_err(|_error| Refusal::HelperWork)
        .and_then(|engine| {
            helper_work
                .clone()
                .with_disjoint_engine_work(engine.values().map(|row| &row.ledger))
                .ok_or(Refusal::HelperWork)
        });
    // The existing source/certificate population join is an independent P1
    // correspondence check, not another priced engine path.
    let with_engine = engine_work.and_then(|composed| {
        if composed.components()[13] == Some(search_transitions) {
            Ok(composed)
        } else {
            Err(Refusal::HelperWork)
        }
    });
    Ok(GeneratedSourceWork {
        helper_and_search: helper_work
            .with_disjoint_search_transitions(search_transitions)
            .ok_or(Refusal::HelperWork)?,
        with_engine,
    })
}

fn derive_p1_search_transition_upper(
    histories: &[work::SearchHistory],
    programs: &BTreeMap<String, operations::premises::programs::ProgramCorrespondence>,
    transition_upper: &BTreeMap<String, u64>,
    declarations: &[work::DeclarationHistory],
    storage_work_join: &StorageWorkJoin,
) -> Result<u64, Refusal> {
    let (generated, hostname_callbacks_upper) =
        derive_p1_search_population(declarations, storage_work_join)?;
    if histories.len() != programs.len()
        || programs.len() != transition_upper.len()
        || generated.len().checked_add(1) != Some(programs.len())
    {
        return Err(Refusal::HelperWork);
    }
    let mut seen = BTreeSet::new();
    let mut total = 0_u64;
    // Generated counters already include their validation populations; the
    // hostname certificate describes one callback and needs its joined count.
    for history in histories {
        if !seen.insert(history.identity.clone()) {
            return Err(Refusal::HelperWork);
        }
        let program = programs.get(&history.identity).ok_or(Refusal::HelperWork)?;
        let upper = transition_upper
            .get(&history.identity)
            .ok_or(Refusal::HelperWork)?;
        let calls = usize::try_from(history.calls).map_err(|_error| Refusal::HelperWork)?;
        let input_bytes =
            usize::try_from(history.input_bytes).map_err(|_error| Refusal::HelperWork)?;
        let searched_bytes = input_bytes.checked_mul(calls).ok_or(Refusal::HelperWork)?;
        let endpoint = input_bytes.checked_add(1).ok_or(Refusal::HelperWork)?;
        if history.pattern != program.pattern
            || calls != program.counters.calls
            || searched_bytes != program.counters.searched_bytes
            || endpoint != program.counters.endpoint
        {
            return Err(Refusal::HelperWork);
        }
        if generated.contains(&history.identity) {
            total = total.checked_add(*upper).ok_or(Refusal::HelperWork)?;
        } else {
            let callback_upper = upper
                .checked_mul(hostname_callbacks_upper)
                .ok_or(Refusal::HelperWork)?;
            total = total
                .checked_add(callback_upper)
                .ok_or(Refusal::HelperWork)?;
        }
    }
    if seen.len() != programs.len() || !generated.is_subset(&seen) {
        return Err(Refusal::HelperWork);
    }
    Ok(total)
}

fn derive_p1_search_population(
    declarations: &[work::DeclarationHistory],
    storage_work_join: &StorageWorkJoin,
) -> Result<(BTreeSet<String>, u64), Refusal> {
    let mut owners = BTreeMap::new();
    for owner in &storage_work_join.owners {
        if owners
            .insert((owner.owner.as_str(), owner.marker.as_str()), owner)
            .is_some()
        {
            return Err(Refusal::HelperWork);
        }
    }
    if owners.len() != declarations.len() {
        return Err(Refusal::HelperWork);
    }
    let mut generated = BTreeSet::new();
    let mut generated_cache_constructions_upper = 0_u64;
    let mut hostname_callbacks_upper = 0_u64;
    for declaration in declarations {
        if !declaration.hostname_factory_callback_sites.is_empty() {
            return Err(Refusal::HelperWork);
        }
        let owner = owners
            .remove(&(declaration.owner.as_str(), declaration.marker.as_str()))
            .ok_or(Refusal::HelperWork)?;
        hostname_callbacks_upper = hostname_callbacks_upper
            .checked_add(declaration.hostname_callbacks_upper)
            .ok_or(Refusal::HelperWork)?;
        let mut owner_generated = 0_u64;
        let mut owner_programs = BTreeSet::new();
        for population in &declaration.programs {
            if !generated.insert(population.history.identity.clone()) {
                return Err(Refusal::HelperWork);
            }
            owner_programs.insert(population.history.identity.clone());
            owner_generated = owner_generated
                .checked_add(population.cache_constructions_upper)
                .ok_or(Refusal::HelperWork)?;
            generated_cache_constructions_upper = generated_cache_constructions_upper
                .checked_add(population.cache_constructions_upper)
                .ok_or(Refusal::HelperWork)?;
        }
        if owner.programs.len() != owner_programs.len()
            || owner_programs != owner.programs.iter().cloned().collect::<BTreeSet<_>>()
            || owner_generated != owner.generated_cache_constructions_upper
            || declaration.hostname_callbacks_upper != owner.hostname_callbacks_upper
        {
            return Err(Refusal::HelperWork);
        }
    }
    let cache_constructions_upper = generated_cache_constructions_upper
        .checked_add(hostname_callbacks_upper)
        .ok_or(Refusal::HelperWork)?;
    if hostname_callbacks_upper == 0
        || hostname_callbacks_upper != storage_work_join.hostname_cache_constructions_upper
        || generated_cache_constructions_upper
            != storage_work_join.generated_cache_constructions_upper
        || cache_constructions_upper != storage_work_join.cache_constructions_upper
        || !owners.is_empty()
    {
        return Err(Refusal::HelperWork);
    }
    Ok((generated, hostname_callbacks_upper))
}

fn storage_work_schedule_inputs(
    schedules: &[GeneratedStorageSchedule],
) -> Result<Vec<StorageWorkScheduleInput>, Refusal> {
    schedules
        .iter()
        .map(|schedule| {
            let components = schedule
                .components
                .as_ref()
                .ok_or(Refusal::StorageLifecycle)?;
            let owner_roots = schedule.schedule.roots();
            let dispatch = schedule
                .dispatch
                .as_ref()
                .map(|dispatch| {
                    let (owner, marker, dispatch_roots) = dispatch.association();
                    StorageWorkDispatchAssociation {
                        owner: owner.to_owned(),
                        marker: marker.to_owned(),
                        roots: dispatch_roots,
                    }
                })
                .map_err(|_error| Refusal::StorageLifecycle);
            Ok(StorageWorkScheduleInput {
                owner: schedule.owner.clone(),
                marker: schedule.marker.clone(),
                option_map_transfer_site: schedule.lifecycle.option_map_transfer.site.clone(),
                roots: [owner_roots.0, owner_roots.1],
                dispatch,
                initializer_programs: components
                    .initializers
                    .iter()
                    .map(|initializer| initializer.program.clone())
                    .collect(),
                hostname_callback_sites: schedule
                    .schedule
                    .callbacks()
                    .filter(|(_, helper, _)| *helper == operations::Primitive::HostnameFormat)
                    .count(),
                cleanup_hostname_callbacks: schedule.cleanup.hostname_callbacks,
                callback_storage: components
                    .hostname_callbacks
                    .iter()
                    .map(|callback| StorageWorkCallbackStorage {
                        site: callback.site.clone(),
                        bytes: callback.bytes,
                        release_scope: callback.release_scope,
                    })
                    .collect(),
                bundle: components.bundle,
            })
        })
        .collect()
}

fn derive_storage_work_owner_join(
    schedule: &StorageWorkScheduleInput,
    declaration: &work::DeclarationHistory,
) -> Result<StorageWorkOwnerJoin, Refusal> {
    require_storage_work_option_map_site(schedule, declaration)?;
    require_dispatch_association(
        schedule.dispatch.as_ref().map_err(|error| *error),
        &schedule.owner,
        &schedule.marker,
        schedule.roots,
    )?;

    let storage_programs = storage_initializer_symbols(schedule)?;
    let work_programs = work_program_map(declaration, &schedule.owner, &schedule.marker)?;
    if storage_programs != work_programs.keys().cloned().collect::<BTreeSet<_>>() {
        return Err(Refusal::StorageLifecycle);
    }

    let generated_cache_constructions_upper = work_programs
        .values()
        .try_fold(0_u64, |total, (_, count)| total.checked_add(*count))
        .ok_or(Refusal::StorageLifecycle)?;
    let callback_site_count = schedule.hostname_callback_sites;
    let callback_sites =
        u64::try_from(callback_site_count).map_err(|_error| Refusal::StorageLifecycle)?;
    let validation_callback_sites =
        u64::try_from(declaration.hostname_validation_callback_sites.len())
            .map_err(|_error| Refusal::StorageLifecycle)?;
    let callbacks_per_validation = declaration.hostname_callbacks_per_validation;
    let hostname_callbacks_upper = declaration.hostname_callbacks_upper;
    let expected_callback_sites = declaration
        .hostname_factory_callback_sites
        .iter()
        .chain(&declaration.hostname_validation_callback_sites)
        .cloned()
        .collect::<BTreeSet<_>>();
    let actual_callback_sites = schedule
        .callback_storage
        .iter()
        .map(|callback| callback.site.clone())
        .collect::<BTreeSet<_>>();
    if hostname_callbacks_upper < callbacks_per_validation
        || declaration.hostname_validation_callback_sites.is_empty()
            != (callbacks_per_validation == 0)
        || actual_callback_sites.len() != schedule.callback_storage.len()
        || expected_callback_sites != actual_callback_sites
        || callback_site_count != schedule.callback_storage.len()
        || schedule.cleanup_hostname_callbacks != callback_site_count
    {
        return Err(Refusal::StorageLifecycle);
    }

    // Invocation totals stay with Work; this local cache contributes once to
    // the live Storage peak because each callback releases it on return.
    let callback_storage_bytes_once = if callback_site_count == 0 {
        if schedule.bundle[2] != 0 {
            return Err(Refusal::StorageLifecycle);
        }
        0
    } else {
        if schedule.callback_storage.iter().any(|callback| {
            callback.release_scope
                != operations::HostnameCacheReleaseScope::IsSomeAndThenClosureExit
                || callback.bytes == 0
                || callback.bytes != schedule.bundle[2]
        }) {
            return Err(Refusal::StorageLifecycle);
        }
        schedule.bundle[2]
    };
    if callback_storage_bytes_once > schedule.bundle[3] {
        return Err(Refusal::StorageLifecycle);
    }

    Ok(StorageWorkOwnerJoin {
        owner: schedule.owner.clone(),
        marker: schedule.marker.clone(),
        option_map_transfer_site: schedule.option_map_transfer_site.clone(),
        programs: work_programs
            .values()
            .map(|(identity, _)| (*identity).to_owned())
            .collect(),
        generated_cache_constructions_upper,
        hostname_callback_sites: callback_sites,
        hostname_validation_callback_sites: validation_callback_sites,
        hostname_callbacks_per_validation: callbacks_per_validation,
        hostname_callbacks_upper,
        callback_storage_bytes_once,
        bundle_peak_bytes: schedule.bundle[3],
    })
}

fn require_storage_work_option_map_site(
    schedule: &StorageWorkScheduleInput,
    declaration: &work::DeclarationHistory,
) -> Result<(), Refusal> {
    if declaration.factory_wrapper_map_site.as_ref() != Some(&schedule.option_map_transfer_site) {
        return Err(Refusal::StorageLifecycle);
    }
    Ok(())
}

fn storage_initializer_symbols(
    schedule: &StorageWorkScheduleInput,
) -> Result<BTreeSet<String>, Refusal> {
    let mut symbols = BTreeSet::new();
    for program in &schedule.initializer_programs {
        let symbol = storage_initializer_symbol(program, &schedule.marker)?;
        if !symbols.insert(symbol.to_owned()) {
            return Err(Refusal::StorageLifecycle);
        }
    }
    Ok(symbols)
}

fn work_program_map<'a>(
    declaration: &'a work::DeclarationHistory,
    owner: &str,
    marker: &str,
) -> Result<BTreeMap<String, (&'a str, u64)>, Refusal> {
    let mut programs = BTreeMap::new();
    for program in &declaration.programs {
        let symbol = work_program_symbol(&program.history.identity, owner, marker)?;
        if programs
            .insert(
                symbol.to_owned(),
                (
                    program.history.identity.as_str(),
                    program.cache_constructions_upper,
                ),
            )
            .is_some()
        {
            return Err(Refusal::StorageLifecycle);
        }
    }
    Ok(programs)
}

fn storage_initializer_symbol<'a>(program: &'a str, marker: &str) -> Result<&'a str, Refusal> {
    let expected_module = format!("__{}_impl", marker.to_lowercase());
    let (module, symbol) = program.rsplit_once("::").ok_or(Refusal::StorageLifecycle)?;
    if module != expected_module || symbol.is_empty() {
        return Err(Refusal::StorageLifecycle);
    }
    Ok(symbol)
}

fn work_program_symbol<'a>(
    identity: &'a str,
    owner: &str,
    marker: &str,
) -> Result<&'a str, Refusal> {
    let expected_prefix = format!("{owner}::{marker}::");
    let symbol = identity
        .strip_prefix(&expected_prefix)
        .filter(|symbol| !symbol.is_empty() && !symbol.contains("::"))
        .ok_or(Refusal::StorageLifecycle)?;
    Ok(symbol)
}

fn derive_storage_work_join(
    schedules: &[StorageWorkScheduleInput],
    declarations: &[work::DeclarationHistory],
) -> Result<StorageWorkJoin, Refusal> {
    if schedules.is_empty() || schedules.len() != declarations.len() {
        return Err(Refusal::StorageLifecycle);
    }

    let mut declarations_by_owner = BTreeMap::new();
    for declaration in declarations {
        if declarations_by_owner
            .insert(
                (declaration.owner.clone(), declaration.marker.clone()),
                declaration,
            )
            .is_some()
        {
            return Err(Refusal::StorageLifecycle);
        }
    }

    let mut owners = Vec::with_capacity(schedules.len());
    let mut generated_cache_constructions_upper = 0_u64;
    let mut hostname_cache_constructions_upper = 0_u64;

    for schedule in schedules {
        let identity = (schedule.owner.clone(), schedule.marker.clone());
        let declaration = declarations_by_owner
            .remove(&identity)
            .ok_or(Refusal::StorageLifecycle)?;
        let owner = derive_storage_work_owner_join(schedule, declaration)?;
        generated_cache_constructions_upper = generated_cache_constructions_upper
            .checked_add(owner.generated_cache_constructions_upper)
            .ok_or(Refusal::StorageLifecycle)?;
        hostname_cache_constructions_upper = hostname_cache_constructions_upper
            .checked_add(owner.hostname_callbacks_upper)
            .ok_or(Refusal::StorageLifecycle)?;
        owners.push(owner);
    }
    if !declarations_by_owner.is_empty() {
        return Err(Refusal::StorageLifecycle);
    }
    owners.sort_by_key(|row| (row.owner.clone(), row.marker.clone()));

    let cache_constructions_upper = generated_cache_constructions_upper
        .checked_add(hostname_cache_constructions_upper)
        .ok_or(Refusal::StorageLifecycle)?;

    Ok(StorageWorkJoin {
        owners,
        generated_cache_constructions_upper,
        hostname_cache_constructions_upper,
        cache_constructions_upper,
    })
}

// Reconcile Storage's owner schedule with Work's entropy population. This
// establishes population consistency, not cache lifetime overlap.
fn derive_storage_entropy_population(
    storage: &StorageWorkJoin,
    seed_counts: (u64, u64, u64, u64, u64),
) -> Result<StorageEntropyPopulation, Refusal> {
    if storage.owners.is_empty() {
        return Err(Refusal::StorageEntropyPopulation);
    }

    let (generated, hostname) = storage.owners.iter().try_fold(
        (0_u64, 0_u64),
        |(generated_total, hostname_total), owner| {
            let next_generated = generated_total
                .checked_add(owner.generated_cache_constructions_upper)
                .ok_or(Refusal::StorageEntropyPopulation)?;
            let next_hostname = hostname_total
                .checked_add(owner.hostname_callbacks_upper)
                .ok_or(Refusal::StorageEntropyPopulation)?;
            Ok((next_generated, next_hostname))
        },
    )?;
    let total = generated
        .checked_add(hostname)
        .ok_or(Refusal::StorageEntropyPopulation)?;
    if generated != storage.generated_cache_constructions_upper
        || hostname != storage.hostname_cache_constructions_upper
        || total != storage.cache_constructions_upper
    {
        return Err(Refusal::StorageEntropyPopulation);
    }

    let (seed_generated, seed_hostname, seed_total, per_cache, seed_entries) = seed_counts;
    if (generated, hostname, total) != (seed_generated, seed_hostname, seed_total)
        || total
            .checked_mul(per_cache)
            .ok_or(Refusal::StorageEntropyPopulation)?
            != seed_entries
    {
        return Err(Refusal::StorageEntropyPopulation);
    }

    Ok(StorageEntropyPopulation {
        generated_cache_constructions_upper: generated,
        hostname_cache_constructions_upper: hostname,
        cache_constructions_upper: total,
        seed_entries_per_cache: per_cache,
        seed_entries_upper: seed_entries,
    })
}

fn derive_storage_entropy_lifetime_composition(
    schedules: &[GeneratedStorageSchedule],
    storage_work_join_result: &Result<StorageWorkJoin, Refusal>,
    storage_entropy_population: &Result<StorageEntropyPopulation, Refusal>,
) -> Result<(), Refusal> {
    let joined_storage_work = storage_work_join_result
        .as_ref()
        .map_err(|_error| Refusal::MissingEntropyLifetimeComposition)?;
    let population = storage_entropy_population
        .as_ref()
        .map_err(|_error| Refusal::MissingEntropyLifetimeComposition)?;
    if schedules.is_empty() || schedules.len() != joined_storage_work.owners.len() {
        return Err(Refusal::MissingEntropyLifetimeComposition);
    }

    let mut work_owners = BTreeMap::new();
    for owner in &joined_storage_work.owners {
        if work_owners
            .insert((owner.owner.as_str(), owner.marker.as_str()), owner)
            .is_some()
        {
            return Err(Refusal::MissingEntropyLifetimeComposition);
        }
    }
    let mut schedule_owners = BTreeSet::new();
    for schedule in schedules {
        let owner_key = (schedule.owner.as_str(), schedule.marker.as_str());
        if !schedule_owners.insert(owner_key) {
            return Err(Refusal::MissingEntropyLifetimeComposition);
        }
        let work_owner = work_owners
            .remove(&owner_key)
            .ok_or(Refusal::MissingEntropyLifetimeComposition)?;
        let components = schedule
            .components
            .as_ref()
            .ok_or(Refusal::MissingEntropyLifetimeComposition)?;
        check_storage_entropy_owner_lifetime(schedule, work_owner, components)?;
    }

    let expected_seed_entries = joined_storage_work
        .cache_constructions_upper
        .checked_mul(population.seed_entries_per_cache)
        .ok_or(Refusal::MissingEntropyLifetimeComposition)?;
    if !work_owners.is_empty()
        || population.generated_cache_constructions_upper
            != joined_storage_work.generated_cache_constructions_upper
        || population.hostname_cache_constructions_upper
            != joined_storage_work.hostname_cache_constructions_upper
        || population.cache_constructions_upper != joined_storage_work.cache_constructions_upper
        || population.seed_entries_upper != expected_seed_entries
    {
        return Err(Refusal::MissingEntropyLifetimeComposition);
    }
    Ok(())
}

fn check_storage_entropy_owner_lifetime(
    schedule: &GeneratedStorageSchedule,
    work_owner: &StorageWorkOwnerJoin,
    components: &GeneratedStorageComponents,
) -> Result<(), Refusal> {
    check_storage_entropy_initializer_lifetime(schedule, work_owner, components)?;
    check_storage_entropy_callback_lifetime(schedule, work_owner, components)
}

fn check_storage_entropy_initializer_lifetime(
    schedule: &GeneratedStorageSchedule,
    work_owner: &StorageWorkOwnerJoin,
    components: &GeneratedStorageComponents,
) -> Result<(), Refusal> {
    let mut source_initializers = schedule
        .schedule
        .initializers()
        .map(|(field, program, site, _)| (field.to_owned(), program.to_owned(), site.clone()))
        .collect::<Vec<_>>();
    source_initializers.sort();
    join_entropy_program_names(
        &schedule.owner,
        &schedule.marker,
        source_initializers
            .iter()
            .map(|(_, program, _)| program.as_str()),
        &work_owner.programs,
    )?;

    let mut component_initializers = components
        .initializers
        .iter()
        .map(|row| {
            (
                row.field.clone(),
                row.program.clone(),
                row.initializer.clone(),
            )
        })
        .collect::<Vec<_>>();
    component_initializers.sort();
    if component_initializers != source_initializers {
        return Err(Refusal::MissingEntropyLifetimeComposition);
    }
    let [_, _, _, bundle_peak] = components.bundle;
    for initializer in &components.initializers {
        let [completed, constructing, peak] = initializer.bytes;
        if !cache_construction_peak_is_covered(completed, constructing, peak, bundle_peak) {
            return Err(Refusal::MissingEntropyLifetimeComposition);
        }
    }
    Ok(())
}

fn join_entropy_program_names<'a>(
    owner: &str,
    marker: &str,
    local: impl Iterator<Item = &'a str>,
    qualified: &[String],
) -> Result<(), Refusal> {
    let mut source_symbols = BTreeSet::new();
    for program in local {
        let symbol = storage_initializer_symbol(program, marker)
            .map_err(|_error| Refusal::MissingEntropyLifetimeComposition)?;
        if !source_symbols.insert(symbol) {
            return Err(Refusal::MissingEntropyLifetimeComposition);
        }
    }
    let mut work_symbols = BTreeSet::new();
    for identity in qualified {
        let symbol = work_program_symbol(identity, owner, marker)
            .map_err(|_error| Refusal::MissingEntropyLifetimeComposition)?;
        if !work_symbols.insert(symbol) {
            return Err(Refusal::MissingEntropyLifetimeComposition);
        }
    }
    if source_symbols != work_symbols {
        return Err(Refusal::MissingEntropyLifetimeComposition);
    }
    Ok(())
}

fn check_storage_entropy_callback_lifetime(
    schedule: &GeneratedStorageSchedule,
    work_owner: &StorageWorkOwnerJoin,
    components: &GeneratedStorageComponents,
) -> Result<(), Refusal> {
    let source_hostname_callbacks: BTreeSet<operations::model::Site> = schedule
        .schedule
        .callbacks()
        .filter(|(_, helper, _)| *helper == operations::Primitive::HostnameFormat)
        .map(|(site, _, _)| (*site).clone())
        .collect::<BTreeSet<_>>();
    let callback_sites = u64::try_from(source_hostname_callbacks.len())
        .map_err(|_error| Refusal::MissingEntropyLifetimeComposition)?;
    let [_, _, hostname_peak, bundle_peak] = components.bundle;
    if callback_sites != work_owner.hostname_callback_sites
        || work_owner.hostname_callbacks_upper < work_owner.hostname_callbacks_per_validation
        || work_owner.bundle_peak_bytes != bundle_peak
    {
        return Err(Refusal::MissingEntropyLifetimeComposition);
    }

    let component_callback_sites = components
        .hostname_callbacks
        .iter()
        .map(|callback| callback.site.clone())
        .collect::<BTreeSet<_>>();
    if component_callback_sites.len() != components.hostname_callbacks.len()
        || component_callback_sites != source_hostname_callbacks
    {
        return Err(Refusal::MissingEntropyLifetimeComposition);
    }
    if source_hostname_callbacks.is_empty()
        && (work_owner.callback_storage_bytes_once != 0 || hostname_peak != 0)
    {
        return Err(Refusal::MissingEntropyLifetimeComposition);
    }
    for callback in &components.hostname_callbacks {
        if !hostname_callback_peak_is_covered(
            callback.bytes,
            work_owner.callback_storage_bytes_once,
            hostname_peak,
            callback.release_scope,
        ) {
            return Err(Refusal::MissingEntropyLifetimeComposition);
        }
    }
    Ok(())
}

fn cache_construction_peak_is_covered(
    completed_bytes: usize,
    constructing_bytes: usize,
    peak_bytes: usize,
    bundle_peak_bytes: usize,
) -> bool {
    completed_bytes.checked_add(constructing_bytes) == Some(peak_bytes)
        && peak_bytes <= bundle_peak_bytes
}

fn hostname_callback_peak_is_covered(
    callback_bytes: usize,
    owner_bytes: usize,
    hostname_peak_bytes: usize,
    release_scope: operations::HostnameCacheReleaseScope,
) -> bool {
    release_scope == operations::HostnameCacheReleaseScope::IsSomeAndThenClosureExit
        && callback_bytes != 0
        && callback_bytes == owner_bytes
        && callback_bytes == hostname_peak_bytes
}

fn derive_callback_storage_peak_bytes(storage: &StorageWorkJoin) -> Result<usize, Refusal> {
    if storage.owners.is_empty() {
        return Err(Refusal::StorageLifecycle);
    }
    storage
        .owners
        .iter()
        .map(|owner| owner.callback_storage_bytes_once)
        .max()
        .ok_or(Refusal::StorageLifecycle)
}

fn derive_storage_components_result(
    single_dispatch_storage: &Result<SingleDispatchStorage, Refusal>,
    storage_work_join: &Result<StorageWorkJoin, Refusal>,
    callback_storage_peak_bytes: &Result<usize, Refusal>,
    storage_entropy_population: &Result<StorageEntropyPopulation, Refusal>,
) -> DerivationResult {
    if single_dispatch_storage.is_ok()
        && storage_work_join.is_ok()
        && callback_storage_peak_bytes.is_ok()
        && storage_entropy_population.is_ok()
    {
        DerivationResult::Complete
    } else {
        DerivationResult::Incomplete(DerivationGap::StorageLifecycle)
    }
}

fn compose_draft4_temporary_peaks(
    storage: &SingleDispatchStorage,
    owners: &[Draft4TemporaryOwner],
) -> Result<SingleDispatchStorage, Refusal> {
    let mut owner_peaks = storage.owner_peaks.clone();
    let mut seen = BTreeSet::new();
    for owner in owners {
        let key = (owner.owner.clone(), owner.marker.clone());
        if !seen.insert(key.clone()) {
            return Err(Refusal::MissingComponentStoragePremise);
        }
        let peak = owner_peaks
            .get_mut(&key)
            .ok_or(Refusal::MissingComponentStoragePremise)?;
        *peak = peak
            .checked_add(DRAFT4_TEMPORARY_PEAK_BYTES)
            .ok_or(Refusal::MissingComponentStoragePremise)?;
    }
    let peak_bytes =
        maximum_owner_peak(&owner_peaks).ok_or(Refusal::MissingComponentStoragePremise)?;
    Ok(SingleDispatchStorage {
        owner_peaks,
        peak_bytes,
    })
}

fn compose_source_storage_peak(
    storage: &SingleDispatchStorage,
    draft4_owners: &[Draft4TemporaryOwner],
    work: &StorageWorkJoin,
) -> Result<SingleDispatchStorage, Refusal> {
    let storage_owners: BTreeSet<_> = storage.owner_peaks.keys().cloned().collect();
    let mut work_owners = BTreeSet::new();
    for owner in &work.owners {
        let key = (owner.owner.clone(), owner.marker.clone());
        let Some(bundle_peak) = storage.owner_peaks.get(&key) else {
            return Err(Refusal::MissingComponentStoragePremise);
        };
        if !work_owners.insert(key)
            || owner.bundle_peak_bytes != *bundle_peak
            || (owner.hostname_callback_sites == 0) != (owner.callback_storage_bytes_once == 0)
            || owner.callback_storage_bytes_once > owner.bundle_peak_bytes
        {
            return Err(Refusal::MissingComponentStoragePremise);
        }
    }
    if storage_owners != work_owners {
        return Err(Refusal::MissingComponentStoragePremise);
    }

    // The callback cache is already a component of each bundle peak; this
    // adds only the separately-lived Draft-4 String at its owning validation.
    compose_draft4_temporary_peaks(storage, draft4_owners)
}

// The component joins are necessary but not sufficient for the canonical
// Storage row. Every reached primitive needs a storage disposition, and
// RandomState overlap/retention must be owned at its actual lifetime sites.
fn derive_storage_result(
    storage_work_join: &Result<StorageWorkJoin, Refusal>,
    callback_storage_peak_bytes: &Result<usize, Refusal>,
    storage_entropy_population: &Result<StorageEntropyPopulation, Refusal>,
    proof_inputs: &StorageProofInputs,
) -> DerivationResult {
    let composed_storage = proof_inputs
        .draft4_composition
        .as_ref()
        .map(|composition| composition.storage.clone())
        .map_err(|_error| Refusal::MissingComponentStoragePremise);
    let component_result = derive_storage_components_result(
        &composed_storage,
        storage_work_join,
        callback_storage_peak_bytes,
        storage_entropy_population,
    );
    if component_result == DerivationResult::Complete
        && proof_inputs.caller_storage_composition.is_ok()
        && proof_inputs.helper_profiles.is_ok()
        && proof_inputs.primitive_storage_coverage.is_ok()
        && proof_inputs.draft4_composition.is_ok()
        && proof_inputs.entropy_lifetime_composition.is_ok()
    {
        DerivationResult::Complete
    } else {
        DerivationResult::Incomplete(DerivationGap::StorageLifecycle)
    }
}

#[derive(Clone, Copy)]
struct ValidationSourceFacts<'a> {
    forwarding: Option<&'a operations::source_syntax::OriginalCall>,
    hostname_lifecycle: &'a operations::HostnameCacheLifecycle,
    storage_work: Option<StorageWorkFacts<'a>>,
}

#[derive(Clone, Copy)]
struct StorageWorkFacts<'a> {
    catalogue_storage: &'a Result<CatalogueStorageSource, Refusal>,
    calls: &'a work::SourceCallCensus,
    format_stack: &'a Result<stack::FormatStackData, stack::FormatStackRefusal>,
    coordinator_source: &'a work::CoordinatorSources,
    own_types: &'a type_support::Inspection,
    declarations: &'a [work::DeclarationHistory],
    seed_entries: &'a Result<work::SeedEntryPopulation, work::SeedRefusal>,
    histories: &'a work::SourceHistories,
    numeric: &'a operations::premises::CurrentPremiseObservation,
    input_stack: &'a Result<stack::InputStackData, work::CallerRefusal>,
    coordinator_stack: &'a Result<stack::CoordinatorStackData, stack::CoordinatorStackRefusal>,
    caller: &'a Result<work::CallerInspection, work::CallerRefusal>,
    coordinator_calls: &'a BTreeMap<String, Vec<operations::source_syntax::OriginalCall>>,
}

impl<'a> ValidationSourceFacts<'a> {
    fn source_only(
        forwarding: Option<&'a operations::source_syntax::OriginalCall>,
        hostname_lifecycle: &'a operations::HostnameCacheLifecycle,
    ) -> Self {
        Self {
            forwarding,
            hostname_lifecycle,
            storage_work: None,
        }
    }
}

fn describe_validation(
    seed: &CapturedSeed,
    view: ValidationView<'_>,
    bodies: &Bodies<'_>,
    source: ValidationSourceFacts<'_>,
    census: &PublicNameCensus,
    coverage: &CoverageData,
) -> Result<CurrentReport, Refusal> {
    recheck(seed, view, Some(bodies))?;
    let result = (|| {
        if coverage.binding != *view.binding() {
            return Err(Refusal::Binding);
        }
        view.check_handoff(&coverage.children)
            .map_err(|_error| Refusal::ChildCoverage)?;
        check_contexts(&coverage.contexts)?;
        public_names::check_public_dispositions(seed, view, census)
            .map_err(|_error| Refusal::Binding)?;
        let validation_forwarding = source.forwarding.ok_or(Refusal::FormatProfile)?;
        let derivations = derive_current_derivations(
            view,
            bodies,
            Some(validation_forwarding),
            source.hostname_lifecycle,
            source.storage_work,
        )?;
        let document = render_current_document(
            view.binding(),
            &coverage_document(view, census),
            &derivations,
        )?;
        let report = CurrentReport {
            document,
            derivations,
            validation_forwarding: validation_forwarding.clone(),
        };
        check_current_output(&report, &report.document)?;
        Ok(report)
    })();
    recheck(seed, view, Some(bodies))?;
    result
}

/// Describe the current capture without issuing completeness or qualification.
///
/// The census must come from the existing independent discovery owner for this
/// capture's lane. It is checked against the sealed graph, not accepted as proof.
///
/// # Errors
/// Refuses mismatched source/body/name coverage or a failed closing check.
pub(crate) fn current_report(
    seed: &CapturedSeed,
    view: ValidationView<'_>,
    census: &PublicNameCensus,
    dependencies: &ResolvedRegexDependencies,
) -> Result<Value, String> {
    inspect_current_report(seed, view, census, dependencies).map(|inspection| inspection.document)
}

struct CurrentSourceInspection {
    format_stack: Result<stack::FormatStackData, stack::FormatStackRefusal>,
    coordinator_source: work::CoordinatorSources,
    primitive: operations::PrimitiveSource,
    hostname_cache_lifecycle: operations::HostnameCacheLifecycle,
    validation_forwarding: operations::source_syntax::OriginalCall,
    own_types: type_support::Inspection,
    calls: work::SourceCallCensus,
    caller: Result<work::CallerInspection, work::CallerRefusal>,
    scalar: Result<work::ScalarContract, work::ScalarRefusal>,
    scalar_sites: Result<Vec<work::ScalarSourceDisposition>, work::ScalarRefusal>,
    input_stack: Result<stack::InputStackData, work::CallerRefusal>,
    coordinator_stack: Result<stack::CoordinatorStackData, stack::CoordinatorStackRefusal>,
    histories: work::SourceHistories,
    build: operations::premises::CurrentBuildData,
    numeric: operations::premises::CurrentPremiseObservation,
    seed_entries: Result<work::SeedEntryPopulation, work::SeedRefusal>,
}

fn inspect_current_sources(
    inputs: &handoff::SourceInputs<'_>,
    seed: &CapturedSeed,
    view: ValidationView<'_>,
    dependencies: &ResolvedRegexDependencies,
    registry: &RegistryProjection,
    manifest: &Value,
) -> Result<CurrentSourceInspection, Refusal> {
    let (_, bytes, _) = inputs
        .source_record("crates/auctioneer-provider/src/schema/staging.rs")
        .ok_or(Refusal::FormatProfile)?;
    let primitive =
        operations::current_uuid_primitive(bytes).map_err(|_error| Refusal::FormatProfile)?;
    let hostname_cache_lifecycle = operations::current_hostname_cache_lifecycle(bytes)
        .map_err(|_error| Refusal::FormatProfile)?;
    let inspection = operations::premises::programs::inspect_current_programs(inputs, seed, view)
        .map_err(|_error| Refusal::ProgramProfile)?;
    let programs = inspection
        .programs
        .map_err(|_error| Refusal::ProgramProfile)?;
    let validation_forwarding = inspection
        .calls
        .validation_forwarding
        .clone()
        .ok_or(Refusal::FormatProfile)?;
    let format_stack = stack::format_stack_data(
        &primitive,
        &hostname_cache_lifecycle,
        &inspection.calls.formats,
    );
    if inspection.calls.formats.get("validate_native") != Some(&vec![validation_forwarding.clone()])
    {
        return Err(Refusal::FormatProfile);
    }
    check_program_context(view, &programs)?;
    let build = operations::premises::CurrentBuildData::from_current_sources(
        inputs,
        view,
        dependencies,
        manifest,
    )
    .map_err(Refusal::DependencyProfile)?;
    operations::premises::check_current_build(&build, manifest, view.binding(), view.compiler())
        .map_err(Refusal::DependencyProfile)?;
    // Preserve independent diagnostic refusals; numeric binding requires a
    // successful scalar source projection, not its unresolved-duty labels.
    let caller = work::inspect_caller_sources(inputs, seed, view, 0);
    let scalar =
        work::derive_current_scalar_sources(inputs, manifest, view, registry, dependencies, 0);
    let scalar_sites = scalar
        .as_ref()
        .map_err(|_error| work::ScalarRefusal::MissingSourceProof)
        .and_then(|_profile| work::scalar_source_dispositions(&inspection.calls.coordinator));
    let (input_stack, coordinator_stack) =
        match work::matched_context_definitions(inputs, seed, view) {
            Ok(definitions) => (
                Ok(stack::input_stack_data(&definitions)),
                stack::coordinator_stack_data(&definitions),
            ),
            Err(error) => (
                Err(error),
                Err(stack::CoordinatorStackRefusal::SourceProfile),
            ),
        };
    let helper_runtime = dependencies
        .helper_runtime_registry(manifest)
        .map_err(|_error| Refusal::RegistryBinding)?;
    let numeric = operations::premises::PremiseData::from_current(operations::premises::Binding {
        build: &build,
        registry,
        helper_runtime: &helper_runtime,
        programs: &programs,
        scalar: scalar.as_ref().map_err(|_error| {
            Refusal::DependencyProfile(operations::premises::Refusal::ScalarProfile)
        })?,
        scalar_calls: &inspection.calls.coordinator,
        uuid: &primitive,
        manifest,
        view,
        dependencies,
    })
    .map_err(Refusal::DependencyProfile)?;
    let seed_entries = work::seed_entry_population(
        &programs.histories.declarations,
        numeric.seed_entries_per_cache(),
    );
    Ok(CurrentSourceInspection {
        format_stack,
        coordinator_source: inspection.coordinator_source,
        primitive,
        hostname_cache_lifecycle,
        validation_forwarding,
        own_types: type_support::inspect(inputs, seed),
        calls: inspection.calls,
        caller,
        scalar,
        scalar_sites,
        input_stack,
        coordinator_stack,
        histories: programs.histories,
        build,
        numeric,
        seed_entries,
    })
}

fn inspect_current_report(
    seed: &CapturedSeed,
    view: ValidationView<'_>,
    census: &PublicNameCensus,
    dependencies: &ResolvedRegexDependencies,
) -> Result<ReportInspection, String> {
    let describe = || -> Result<ReportInspection, Refusal> {
        recheck(seed, view, None)?;
        let result = (|| {
            let (registry, manifest) = check_dependency_context(seed, view, dependencies)?;
            let source = handoff::with_current_sources(seed, view, |inputs| {
                inspect_current_sources(inputs, seed, view, dependencies, &registry, &manifest)
            })
            .map_err(|failure| match failure {
                handoff::SourceError::Interpretation(error) => error,
                handoff::SourceError::Binding
                | handoff::SourceError::CompilerBinding
                | handoff::SourceError::SourceCoverage
                | handoff::SourceError::SourcePath(_)
                | handoff::SourceError::SourceRead(_)
                | handoff::SourceError::SourceChanged(_) => Refusal::SourceWindow,
            })?;
            let bodies = handoff::checked_bodies(seed, view, |body| {
                Ok((
                    body.owner.to_owned(),
                    body.marker.to_owned(),
                    operations::classify_source_body(
                        body.syntax,
                        slice::from_ref(&source.primitive),
                        &[],
                    ),
                ))
            })
            .map_err(|_error| Refusal::Binding)?;
            let coverage = CoverageData {
                binding: view.binding().clone(),
                children: view.assignments().to_vec(),
                contexts: required_contexts(),
            };
            let catalogue_storage = derive_catalogue_storage_source(
                seed,
                view,
                &bodies,
                census,
                &source.hostname_cache_lifecycle,
                &source.calls,
            );
            let current = describe_validation(
                seed,
                view,
                &bodies,
                ValidationSourceFacts {
                    forwarding: Some(&source.validation_forwarding),
                    hostname_lifecycle: &source.hostname_cache_lifecycle,
                    storage_work: Some(StorageWorkFacts {
                        catalogue_storage: &catalogue_storage,
                        calls: &source.calls,
                        format_stack: &source.format_stack,
                        coordinator_source: &source.coordinator_source,
                        own_types: &source.own_types,
                        declarations: &source.histories.declarations,
                        seed_entries: &source.seed_entries,
                        histories: &source.histories,
                        numeric: &source.numeric,
                        input_stack: &source.input_stack,
                        coordinator_stack: &source.coordinator_stack,
                        caller: &source.caller,
                        coordinator_calls: &source.calls.coordinator,
                    }),
                },
                census,
                &coverage,
            )?;
            Ok(ReportInspection {
                catalogue_storage,
                document: current.document,
                derivations: current.derivations,
                own_types: source.own_types,
                build: source.build,
                numeric: source.numeric,
                coordinator_source: source.coordinator_source,
                calls: source.calls,
                validation_forwarding: source.validation_forwarding,
                caller: source.caller,
                scalar: source.scalar,
                scalar_sites: source.scalar_sites,
                input_stack: source.input_stack,
                format_stack: source.format_stack,
                coordinator_stack: source.coordinator_stack,
                histories: source.histories,
                seed_entries: source.seed_entries,
            })
        })();
        recheck(seed, view, None)?;
        result
    };
    describe().map_err(|error| format!("canonical validation report refused: {error:?}"))
}

fn check_program_context(
    view: ValidationView<'_>,
    programs: &operations::premises::programs::CurrentPrograms<'_>,
) -> Result<(), Refusal> {
    operations::premises::programs::check_program_context(view, programs).map_err(program_refusal)
}

fn check_configuration_binding(actual: &Config, retained: &Config) -> Result<(), Refusal> {
    operations::premises::programs::check_configuration_binding(actual, retained)
        .map_err(program_refusal)
}

fn program_refusal(reason: operations::premises::Refusal) -> Refusal {
    if matches!(reason, operations::premises::Refusal::ProgramProfile) {
        Refusal::ProgramProfile
    } else {
        Refusal::DependencyProfile(reason)
    }
}

// Consume the original retained metadata; this neither resolves packages again
// nor treats a passing dependency profile as completion of any derivation.
fn check_dependency_context(
    seed: &CapturedSeed,
    view: ValidationView<'_>,
    dependencies: &ResolvedRegexDependencies,
) -> Result<(RegistryProjection, Value), Refusal> {
    let manifest: Value =
        serde_json::from_slice(&seed.manifest_bytes).map_err(|_error| Refusal::RegistryBinding)?;
    let registry = dependencies
        .registry(&manifest)
        .map_err(|_error| Refusal::RegistryBinding)?;
    operations::premises::validate_dependencies(
        &registry,
        dependencies.engine_source(),
        dependencies.engine_features(),
    )
    .map_err(Refusal::DependencyProfile)?;
    let features = serde_json::to_value(dependencies.engine_features())
        .map_err(|_error| Refusal::RegistryBinding)?;
    let compiler = view.compiler();
    let compiler_identity = json!({
        "canonical_root":compiler.canonical_root(),
        "archive_sha256":compiler.archive_sha256(),
        "patches":compiler.patches(),
        "verified_by":"schema_vendor::verify",
        "verifier_source":"crates/auctioneer-provider/tests/schema_vendor/mod.rs"
    });
    if view.binding().get("regex_features") != Some(&features)
        || view.binding().get("schema_compiler") != Some(&compiler_identity)
        || view.binding().get("syntax_source").and_then(Value::as_str)
            != dependencies.syntax_root().to_str()
    {
        return Err(Refusal::RegistryBinding);
    }
    Ok((registry, manifest))
}

// An in-memory output-format check, never deserialization of source authority.
pub(super) fn check_current_report(document: &Value) -> Result<(), Refusal> {
    if document.get("native_cache_heap_candidate").is_some()
        || document.get("kind").and_then(Value::as_str)
            == Some("conditional_native_schema_cache_heap_candidate")
    {
        return Err(Refusal::RetiredCandidate);
    }
    exact_fields(
        document,
        &[
            "schema_version",
            "kind",
            "binding",
            "status",
            "coverage",
            "premises",
            "source_exclusions",
            "derivations",
            "external_storage_slots",
            "required_target_facts",
            "observations",
            "numeric_policy_adequacy",
            "attempted_work_funding",
            "target_status",
            "resource_qualification",
            "physical_fit",
            "serving_permission",
        ],
        Refusal::NonCanonicalField,
    )?;
    let binding = document.get("binding").ok_or(Refusal::NonCanonicalField)?;
    let coverage = document.get("coverage").ok_or(Refusal::NonCanonicalField)?;
    if !binding.is_object() {
        return Err(Refusal::NonCanonicalField);
    }
    check_report_policy(document)?;
    let status = derivation_report_status(
        document
            .get("derivations")
            .ok_or(Refusal::NonCanonicalField)?,
    )?;
    if document.get("status").and_then(Value::as_str) != Some(status) {
        return Err(Refusal::NonCanonicalField);
    }
    exact_fields(
        coverage,
        &["programs", "children", "public_names", "contexts"],
        Refusal::NonCanonicalField,
    )?;
    let program_owners = check_children(coverage.get("children").ok_or(Refusal::ChildCoverage)?)?;
    let programs = coverage
        .get("programs")
        .and_then(Value::as_array)
        .ok_or(Refusal::ProgramCoverage)?;
    let mut identities = BTreeSet::new();
    for program in programs {
        let identity = program
            .as_str()
            .filter(|id| !id.is_empty())
            .ok_or(Refusal::ProgramCoverage)?;
        if !identities.insert(identity) {
            return Err(Refusal::ProgramCoverage);
        }
    }
    if identities.is_empty() || identities != program_owners {
        return Err(Refusal::ProgramCoverage);
    }
    check_public_names(
        coverage
            .get("public_names")
            .ok_or(Refusal::NonCanonicalField)?,
    )?;
    check_context_document(coverage.get("contexts").ok_or(Refusal::ContextCoverage)?)
}

// Derivation-row correspondence only, not authentication of arbitrary binding
// or coverage DATA. The enclosing producer owns those source/closing checks.
fn check_current_output(report: &CurrentReport, document: &Value) -> Result<(), Refusal> {
    check_current_report(document)?;
    if document.get("premises") != Some(&source_premise_document(&report.derivations))
        || document
            .get("coverage")
            .and_then(|coverage| coverage.get("contexts"))
            != Some(&source_context_document(&report.derivations))
    {
        return Err(Refusal::DerivationOutput);
    }
    // The format check already derives aggregate status from these exact rows.
    if report.derivations.rows().into_iter().any(|(name, result)| {
        document
            .get("derivations")
            .and_then(|rows| rows.get(name))
            .is_none_or(|row| !result.matches_document(row))
    }) {
        return Err(Refusal::DerivationOutput);
    }
    Ok(())
}

fn check_report_policy(document: &Value) -> Result<(), Refusal> {
    check_source_claim_shape(document.get("premises").ok_or(Refusal::NonCanonicalField)?)?;
    for (field, expected) in [
        ("schema_version", json!(1_u8)),
        ("kind", json!("schema_validation_resources")),
        (
            "source_exclusions",
            json!([{
                "kind":"terminal_allocation_failure_diagnostics",
                "conditional_on":"allocation_success",
                "ordinary_error_unwind_cleanup_excluded":false
            }]),
        ),
        (
            "external_storage_slots",
            json!([{
                "slot":THREAD_RETAINED_RANDOM_STATE_STORAGE_FACT,
                "status":"required_target_fact",
                "common_peak_accounting":"outside_pending_target_bound"
            }]),
        ),
        (
            "required_target_facts",
            json!([
                "matched_artifact_layout_and_frames",
                "allocator_allocation_success",
                "clock_service_facts",
                "entropy_service_facts",
                THREAD_RETAINED_RANDOM_STATE_STORAGE_FACT,
                "target_policy_and_funding_acceptance"
            ]),
        ),
        (
            "observations",
            json!({"status":"not_collected", "scope":"non_qualifying", "rows":[]}),
        ),
        ("numeric_policy_adequacy", json!("not_evaluated")),
        ("attempted_work_funding", json!("not_established")),
        ("target_status", json!("TargetIncomplete")),
        ("resource_qualification", json!(false)),
        ("physical_fit", json!(false)),
        ("serving_permission", json!(false)),
    ] {
        if document.get(field) != Some(&expected) {
            return Err(Refusal::NonCanonicalField);
        }
    }
    Ok(())
}

// Shape alone grants no proof. The producer separately binds these finite
// states to the actual source results, just as it binds derivation rows.
fn check_source_claim_shape(value: &Value) -> Result<(), Refusal> {
    exact_fields(
        value,
        &["input_caps", "fresh_serial_lifetime", "allocation_success"],
        Refusal::NonCanonicalField,
    )?;
    if !matches!(
        value.get("input_caps").and_then(Value::as_str),
        Some("caller_source_join_required" | "caller_source_joined")
    ) || !matches!(
        value.get("fresh_serial_lifetime").and_then(Value::as_str),
        Some("source_proof_required" | "source_proved")
    ) || value.get("allocation_success").and_then(Value::as_str)
        != Some("matched_allocator_and_artifact_fact_required")
    {
        return Err(Refusal::NonCanonicalField);
    }
    Ok(())
}

// Classifies report DATA only; this does not verify or construct a source proof.
fn derivation_report_status(rows: &Value) -> Result<&'static str, Refusal> {
    let owners = [
        ("storage", "storage_lifecycle_not_closed"),
        ("work", "ordinary_primitive_work_not_closed"),
        ("structural_stack", "primitive_stack_not_closed"),
        (
            "shape_correspondence",
            "source_affine_coefficients_not_closed",
        ),
        ("attempted_work", "caller_attempt_closure_not_closed"),
    ];
    let names = owners.map(|(name, _)| name);
    exact_fields(rows, &names, Refusal::NonCanonicalField)?;
    let mut all_complete = true;
    for (name, reason) in owners {
        let row = rows.get(name).ok_or(Refusal::NonCanonicalField)?;
        match row.get("status").and_then(Value::as_str) {
            Some("Complete") => exact_fields(row, &["status"], Refusal::NonCanonicalField)?,
            Some("Incomplete") => {
                exact_fields(row, &["status", "reason"], Refusal::NonCanonicalField)?;
                if row.get("reason").and_then(Value::as_str) != Some(reason) {
                    return Err(Refusal::NonCanonicalField);
                }
                all_complete = false;
            }
            _ => return Err(Refusal::NonCanonicalField),
        }
    }
    Ok(if all_complete {
        "CommonSourceComplete"
    } else {
        "Incomplete"
    })
}

fn exact_fields(value: &Value, expected: &[&str], refusal: Refusal) -> Result<(), Refusal> {
    let fields = value.as_object().ok_or(refusal)?;
    if fields.len() != expected.len() || expected.iter().any(|field| !fields.contains_key(*field)) {
        return Err(refusal);
    }
    Ok(())
}

fn text<'a>(value: &'a Value, field: &str, refusal: Refusal) -> Result<&'a str, Refusal> {
    value
        .get(field)
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
        .ok_or(refusal)
}

fn check_children(value: &Value) -> Result<BTreeSet<&str>, Refusal> {
    let children = value
        .as_array()
        .filter(|rows| !rows.is_empty())
        .ok_or(Refusal::ChildCoverage)?;
    let mut identities = BTreeSet::new();
    let mut owners = BTreeMap::<&str, BTreeSet<&str>>::new();
    for row in children {
        exact_fields(
            row,
            &["child", "source_owner", "role"],
            Refusal::ChildCoverage,
        )?;
        let child = text(row, "child", Refusal::ChildCoverage)?;
        let owner = text(row, "source_owner", Refusal::ChildCoverage)?;
        let role = text(row, "role", Refusal::ChildCoverage)?;
        if !identities.insert(child) || !owners.entry(owner).or_default().insert(role) {
            return Err(Refusal::ChildCoverage);
        }
    }
    let program_roles = BTreeSet::from(["cache", "mutable-scratch", "search-fallback"]);
    let declaration_roles = BTreeSet::from(["declaration-stack", "declaration-work"]);
    let callback_roles = BTreeSet::from(["callback-stack", "callback-work"]);
    let mut programs = BTreeSet::new();
    for (owner, roles) in owners {
        if roles == program_roles {
            programs.insert(owner);
            continue;
        }
        if roles != declaration_roles && roles != callback_roles {
            return Err(Refusal::ChildCoverage);
        }
    }
    Ok(programs)
}

fn check_public_names(value: &Value) -> Result<(), Refusal> {
    let names = value
        .as_array()
        .filter(|rows| !rows.is_empty())
        .ok_or(Refusal::NonCanonicalField)?;
    let mut seen = BTreeSet::new();
    for row in names {
        exact_fields(
            row,
            &["name", "disposition", "source_owner"],
            Refusal::NonCanonicalField,
        )?;
        if !seen.insert(text(row, "name", Refusal::NonCanonicalField)?) {
            return Err(Refusal::NonCanonicalField);
        }
        match text(row, "disposition", Refusal::NonCanonicalField)? {
            "schema_owner" => {
                text(row, "source_owner", Refusal::NonCanonicalField)?;
            }
            "local_schema_free" if row.get("source_owner").is_some_and(Value::is_null) => {}
            _ => return Err(Refusal::NonCanonicalField),
        }
    }
    Ok(())
}

fn check_context_document(value: &Value) -> Result<(), Refusal> {
    let rows = value.as_array().ok_or(Refusal::ContextCoverage)?;
    let mut contexts = Vec::new();
    for row in rows {
        exact_fields(
            row,
            &["role", "source_owner", "duties", "source_proof"],
            Refusal::ContextCoverage,
        )?;
        let role = match text(row, "role", Refusal::ContextCoverage)? {
            "input_measurement" => ContextRole::InputMeasurement,
            "validation_coordination" => ContextRole::ValidationCoordination,
            _ => return Err(Refusal::ContextCoverage),
        };
        if !matches!(
            row.get("source_proof").and_then(Value::as_str),
            Some("not_established" | "source_proved")
        ) {
            return Err(Refusal::NonCanonicalField);
        }
        let duty_values = row
            .get("duties")
            .and_then(Value::as_array)
            .ok_or(Refusal::ContextDuties(role))?;
        let duties = duty_values
            .iter()
            .map(|duty| {
                role.duties()
                    .iter()
                    .copied()
                    .find(|required| Some(required.name()) == duty.as_str())
                    .ok_or(Refusal::ContextDuties(role))
            })
            .collect::<Result<_, _>>()?;
        contexts.push(ContextDuty {
            role,
            source_owner: text(row, "source_owner", Refusal::ContextCoverage)?.to_owned(),
            duties,
        });
    }
    check_contexts(&contexts)
}

// Only a refusal is representable; this cannot grant an installed cost/route.
fn qualification_refusal(_report: &CurrentReport) -> Refusal {
    Refusal::IncompleteSource
}

#[cfg(test)]
mod tests {
    use super::{
        Bodies, CleanupData, Config, ContextDuty, ContextRole, CoverageData, CurrentReport,
        DerivationResults, DropDutyData, Duty, GeneratedStorageComponents,
        GeneratedStorageInitializer, GeneratedStorageSchedule, Refusal, RegistryProjection,
        ReportInspection, ResolvedRegexDependencies, SingleDispatchStorage, Site,
        StorageCleanupComposition, StorageWorkDispatchAssociation, StorageWorkJoin,
        ValidationSourceFacts, check_configuration_binding, check_current_output,
        check_current_report, check_dependency_context, check_program_context,
        derive_storage_work_join, describe_validation, independent_program_search_upper,
        inspect_current_report, maximum_owner_peak, qualification_refusal,
        require_dispatch_association, storage_initializer_symbol, storage_work_schedule_inputs,
        validate_cleanup_covered_by_wrapper, work_program_symbol,
    };
    use crate::schema_build::application::CapturedSeed;
    use crate::schema_residency::{
        descriptor::ValidationView, read_regular, with_current_descriptor,
    };
    use crate::schema_selected_half_search::CounterBound;
    use crate::schema_selection_source::{
        Lane,
        public_names::{self, Disposition, PublicNameCensus},
    };
    use crate::schema_validation::operations::premises::programs::CurrentPrograms;
    use crate::schema_validation::operations::premises::tests::{
        CurrentPremiseControl, collect_current_engine_binding_controls,
        collect_current_engine_controls, collect_current_helper_runtime_controls,
        collect_current_observation_controls, collect_current_premise_controls,
        collect_current_scalar_prefix_controls, collect_current_scalar_site_controls,
    };
    use crate::schema_validation::operations::premises::{Binding, CurrentBuildData};
    use crate::schema_validation::{
        handoff, operations, public_names as dispositions, stack, type_support,
        work::{self, CallerInspection, SourceHistories},
    };
    use proc_macro2::{TokenStream, TokenTree};
    use quote::ToTokens as _;
    use regex_automata::meta::Cache;
    use serde_json::{Value, json};
    use std::mem::size_of;
    use std::{
        collections::{BTreeMap, BTreeSet},
        fs, io, mem,
        path::{Path, PathBuf},
        slice,
        str::from_utf8,
    };
    use syn::ext::IdentExt as _;
    use syn::visit_mut::{self, VisitMut};

    #[test]
    fn callback_roots_use_the_complete_owner_local_identity() {
        let expected = vec![
            ("fake_owner_a".to_owned(), "FakeA".to_owned(), 3),
            ("fake_owner_b".to_owned(), "FakeB".to_owned(), 3),
        ];
        assert!(super::callback_root_roster_matches(&expected, &expected));
        let mut reordered = expected.clone();
        reordered.reverse();
        assert!(super::callback_root_roster_matches(&expected, &reordered));
        assert!(!super::callback_root_roster_matches(
            &expected,
            &expected[..1]
        ));

        let mut duplicated = expected.clone();
        duplicated[1] = duplicated[0].clone();
        assert!(!super::callback_root_roster_matches(&expected, &duplicated));
        assert!(!super::callback_root_roster_matches(
            &duplicated,
            &duplicated
        ));

        let mut wrong_function = expected.clone();
        wrong_function[1].2 = 4;
        assert!(!super::callback_root_roster_matches(
            &expected,
            &wrong_function
        ));
        let mut wrong_owner = expected.clone();
        wrong_owner[1].0 = "fake_other_owner".to_owned();
        assert!(!super::callback_root_roster_matches(
            &expected,
            &wrong_owner
        ));
        let mut wrong_marker = expected.clone();
        wrong_marker[1].1 = "FakeOther".to_owned();
        assert!(!super::callback_root_roster_matches(
            &expected,
            &wrong_marker
        ));
    }

    #[test]
    fn single_dispatch_storage_uses_maximum_owner_peak() {
        let owner_peaks = BTreeMap::from([
            (("fake_owner_a".to_owned(), "fake_marker_a".to_owned()), 11),
            (("fake_owner_b".to_owned(), "fake_marker_b".to_owned()), 29),
        ]);
        assert_eq!(maximum_owner_peak(&owner_peaks), Some(29));
        assert_eq!(maximum_owner_peak(&BTreeMap::new()), None);
    }

    #[test]
    fn partial_and_unwind_cleanup_are_covered_by_initialized_wrapper_fields() {
        use stack::CacheCleanupDuty;

        let site = |function| Site {
            function,
            lexical: vec![0],
        };
        let wrapper_drops = vec![
            DropDutyData {
                field: "fake_cache_a".to_owned(),
                program: "fake_program::A".to_owned(),
                site: site(1),
            },
            DropDutyData {
                field: "fake_cache_b".to_owned(),
                program: "fake_program::B".to_owned(),
                site: site(2),
            },
        ];
        let initialized = vec!["fake_cache_a".to_owned()];
        let drop_a = || CacheCleanupDuty {
            field: "fake_cache_a".to_owned(),
            program: "fake_program::A".to_owned(),
            site: site(3),
        };
        assert_eq!(
            validate_cleanup_covered_by_wrapper(&initialized, &[drop_a()], &wrapper_drops),
            Ok(())
        );
        assert_eq!(
            validate_cleanup_covered_by_wrapper(&[], &[], &wrapper_drops),
            Ok(())
        );
        for (fields, drops, wrapper) in [
            (initialized.clone(), vec![], wrapper_drops.clone()),
            (
                vec!["fake_cache_a".to_owned(), "fake_cache_a".to_owned()],
                vec![drop_a(), drop_a()],
                wrapper_drops.clone(),
            ),
            (
                initialized.clone(),
                vec![CacheCleanupDuty {
                    field: "fake_foreign_field".to_owned(),
                    program: "fake_program::A".to_owned(),
                    site: site(3),
                }],
                wrapper_drops.clone(),
            ),
            (
                initialized.clone(),
                vec![CacheCleanupDuty {
                    field: "fake_cache_a".to_owned(),
                    program: "fake_foreign_program::A".to_owned(),
                    site: site(3),
                }],
                wrapper_drops.clone(),
            ),
            (
                initialized.clone(),
                vec![drop_a()],
                vec![wrapper_drops[1].clone()],
            ),
            (
                initialized.clone(),
                vec![drop_a(), drop_a()],
                wrapper_drops.clone(),
            ),
            (
                initialized.clone(),
                vec![drop_a()],
                vec![wrapper_drops[0].clone(), wrapper_drops[0].clone()],
            ),
        ] {
            assert_eq!(
                validate_cleanup_covered_by_wrapper(&fields, &drops, &wrapper),
                Err(Refusal::StorageLifecycle)
            );
        }
    }

    #[test]
    fn single_dispatch_storage_refuses_missing_dispatch_evidence() {
        assert_eq!(
            super::project_dispatch_association(Ok(("fake_owner", "fake_marker", [1, 2]))),
            Ok(super::StorageWorkDispatchAssociation {
                owner: "fake_owner".to_owned(),
                marker: "fake_marker".to_owned(),
                roots: [1, 2],
            })
        );
        assert_eq!(
            super::project_dispatch_association(Err(
                &super::stack::DispatchRefusal::MissingDispatcher
            )),
            Err(Refusal::StorageLifecycle)
        );
    }

    #[test]
    fn single_dispatch_storage_requires_exact_dispatch_identity() {
        let association = StorageWorkDispatchAssociation {
            owner: "fake_owner".to_owned(),
            marker: "fake_marker".to_owned(),
            roots: [1, 2],
        };
        assert_eq!(
            require_dispatch_association(Ok(&association), "fake_owner", "fake_marker", [1, 2]),
            Ok(())
        );
        for (field, owner, marker, roots) in [
            ("owner", "fake_other", "fake_marker", [1, 2]),
            ("marker", "fake_owner", "fake_other", [1, 2]),
            ("roots", "fake_owner", "fake_marker", [1, 3]),
        ] {
            let changed_association = StorageWorkDispatchAssociation {
                owner: owner.to_owned(),
                marker: marker.to_owned(),
                roots,
            };
            assert_eq!(
                require_dispatch_association(
                    Ok(&changed_association),
                    "fake_owner",
                    "fake_marker",
                    [1, 2],
                ),
                Err(Refusal::StorageLifecycle),
                "mismatched dispatch {field} must refuse"
            );
        }
    }

    fn contexts() -> Vec<ContextDuty> {
        vec![
            ContextDuty {
                role: ContextRole::InputMeasurement,
                source_owner: "auctioneer_provider::schema::measure_schema_input".to_owned(),
                duties: vec![
                    Duty::Work,
                    Duty::RequestedStorage,
                    Duty::StructuralStack,
                    Duty::OrdinaryCleanup,
                    Duty::Attempts,
                ],
            },
            ContextDuty {
                role: ContextRole::ValidationCoordination,
                source_owner: "auctioneer_provider::schema::validate_native_parameters".to_owned(),
                duties: vec![
                    Duty::Work,
                    Duty::RequestedStorage,
                    Duty::StructuralStack,
                    Duty::OrdinaryCleanup,
                    Duty::Attempts,
                    Duty::ExternalServices,
                ],
            },
        ]
    }

    fn programs(view: ValidationView<'_>) -> BTreeSet<String> {
        let mut result = BTreeSet::from(["schema::staging::formats::HOSTNAME_PATTERN".to_owned()]);
        for declaration in view.graph()["declarations"].as_array().unwrap() {
            for program in declaration["programs"].as_array().unwrap() {
                assert!(result.insert(program["identity"].as_str().unwrap().to_owned()));
            }
        }
        result
    }

    fn assert_child_inventory(view: ValidationView<'_>, coverage: &CoverageData) {
        assert_eq!(coverage.binding, *view.binding());
        assert_eq!(coverage.children.as_slice(), view.assignments());
        assert_eq!(view.check_handoff(&coverage.children), Ok(()));
        assert!(!coverage.children.is_empty());
        let roles = |owner: &str| {
            coverage
                .children
                .iter()
                .filter(|row| row.source_owner == owner)
                .map(|row| row.role.as_str())
                .collect::<BTreeSet<_>>()
        };
        let program_ids = programs(view);
        assert!(!program_ids.is_empty());
        for owner in &program_ids {
            assert_eq!(
                roles(owner),
                BTreeSet::from(["cache", "mutable-scratch", "search-fallback"])
            );
        }
        let declarations = view.graph()["declarations"].as_array().unwrap();
        assert!(!declarations.is_empty());
        let mut callbacks = BTreeSet::new();
        for declaration in declarations {
            let owner = format!(
                "{}::{}",
                declaration["owner"].as_str().unwrap(),
                declaration["marker"].as_str().unwrap()
            );
            assert_eq!(
                roles(&owner),
                BTreeSet::from(["declaration-stack", "declaration-work"])
            );
            for callback in declaration["callbacks"].as_array().unwrap() {
                callbacks.insert(callback.as_str().unwrap());
            }
        }
        assert!(
            declarations
                .iter()
                .any(|row| row["programs"].as_array().unwrap().is_empty())
        );
        for callback in &callbacks {
            assert_eq!(
                roles(&format!("schema::staging::formats::{callback}")),
                BTreeSet::from(["callback-stack", "callback-work"])
            );
        }
        assert_eq!(
            coverage.children.len(),
            program_ids
                .len()
                .checked_mul(3)
                .unwrap()
                .checked_add(declarations.len().checked_mul(2).unwrap())
                .unwrap()
                .checked_add(callbacks.len().checked_mul(2).unwrap())
                .unwrap()
        );
    }

    fn with_case<T>(
        inspect: impl FnOnce(
            &CapturedSeed,
            ValidationView<'_>,
            &Bodies<'_>,
            Option<&operations::source_syntax::OriginalCall>,
            &operations::HostnameCacheLifecycle,
            &PublicNameCensus,
            &CoverageData,
            &ResolvedRegexDependencies,
        ) -> T,
    ) -> T {
        with_current_descriptor(|seed, descriptor, dependencies| {
            let view = descriptor.validation_view().unwrap();
            handoff::check_seed(seed, view).expect("accepted current capture before report setup");
            let bodies = handoff::checked_bodies(seed, view, |body| {
                Ok((
                    body.owner.to_owned(),
                    body.marker.to_owned(),
                    operations::classify_source_body(body.syntax, &[], &[]),
                ))
            })
            .expect("existing checked body owner, not another parser/build");
            assert_eq!(bodies.recheck(view), Ok(()));
            assert_eq!(
                bodies.analyses().len(),
                view.graph()["declarations"].as_array().unwrap().len()
            );
            assert!(bodies.analyses().iter().all(|(_, _, body)| body.is_ok()));
            let (forwarding, hostname_lifecycle) =
                handoff::with_current_sources(seed, view, |inputs| {
                    let (_, bytes, _) = inputs
                        .source_record("crates/auctioneer-provider/src/schema/staging.rs")
                        .ok_or(())?;
                    let forwarding = operations::inspect_current_formats(bytes)
                        .map_err(|_error| ())?
                        .validation_forwarding
                        .map_err(|_error| ())?;
                    let hostname_lifecycle =
                        operations::current_hostname_cache_lifecycle(bytes).map_err(|_error| ())?;
                    Ok::<_, ()>((forwarding, hostname_lifecycle))
                })
                .expect("current staging source owns its validation and cache lifecycle");
            let lane = if cfg!(feature = "insecure-bidders") {
                Lane::Development
            } else {
                Lane::Secure
            };
            let census = public_names::discover(Path::new(env!("CARGO_MANIFEST_DIR")), lane)?;
            assert!(!census.names.is_empty());
            assert_eq!(
                dispositions::check_public_dispositions(seed, view, &census),
                Ok(())
            );
            let coverage = CoverageData {
                binding: view.binding().clone(),
                children: view.assignments().to_vec(),
                contexts: contexts(),
            };
            assert_child_inventory(view, &coverage);
            let result = inspect(
                seed,
                view,
                &bodies,
                Some(&forwarding),
                &hostname_lifecycle,
                &census,
                &coverage,
                dependencies,
            );
            assert_eq!(bodies.recheck(view), Ok(()));
            Ok(result)
        })
        .unwrap()
    }

    fn assert_current_report_rejections(
        seed: &CapturedSeed,
        view: ValidationView<'_>,
        bodies: &Bodies<'_>,
        forwarding: Option<&operations::source_syntax::OriginalCall>,
        hostname_lifecycle: &operations::HostnameCacheLifecycle,
        census: &PublicNameCensus,
        coverage: &CoverageData,
    ) {
        assert_eq!(
            describe_validation(
                seed,
                view,
                bodies,
                ValidationSourceFacts::source_only(forwarding, hostname_lifecycle),
                census,
                coverage
            )
            .map(|report| report.document),
            Ok(expected_document(view, census))
        );
        assert_children_refuse(
            seed,
            view,
            bodies,
            forwarding,
            hostname_lifecycle,
            census,
            coverage,
        );
        assert_contexts_refuse(
            seed,
            view,
            bodies,
            forwarding,
            hostname_lifecycle,
            census,
            coverage,
        );
    }

    fn expected_coverage(view: ValidationView<'_>, census: &PublicNameCensus) -> Value {
        let children: Vec<_> = view
            .assignments()
            .iter()
            .map(|row| {
                json!({
                    "child": row.child, "source_owner": row.source_owner, "role": row.role
                })
            })
            .collect();
        let names: Vec<_> = census
            .names
            .iter()
            .map(|name| {
                let (disposition, owner) = match &name.disposition {
                    Disposition::SchemaOwner(owner) => ("schema_owner", Some(owner)),
                    Disposition::LocalSchemaFree => ("local_schema_free", None),
                };
                json!({"name":name.name, "disposition":disposition, "source_owner":owner})
            })
            .collect();
        json!({
            "programs": programs(view), "children": children, "public_names": names,
            "contexts": [
                {"role":"input_measurement", "source_owner":"auctioneer_provider::schema::measure_schema_input",
                 "duties":["work","requested_storage","structural_stack","ordinary_cleanup","attempts"],
                 "source_proof":"not_established"},
                {"role":"validation_coordination", "source_owner":"auctioneer_provider::schema::validate_native_parameters",
                 "duties":["work","requested_storage","structural_stack","ordinary_cleanup","attempts","external_services"],
                 "source_proof":"not_established"}
            ]
        })
    }

    // Expected output DATA only. This never constructs CurrentReport or a view.
    fn expected_document(view: ValidationView<'_>, census: &PublicNameCensus) -> Value {
        json!({
            "schema_version":1_u8, "kind":"schema_validation_resources", "binding":view.binding(),
            "status":"Incomplete", "coverage":expected_coverage(view, census),
            "premises":{
                "input_caps":"caller_source_join_required", "fresh_serial_lifetime":"source_proof_required",
                "allocation_success":"matched_allocator_and_artifact_fact_required"
            },
            "source_exclusions":[{"kind":"terminal_allocation_failure_diagnostics",
                "conditional_on":"allocation_success", "ordinary_error_unwind_cleanup_excluded":false}],
            "derivations":{
                "storage":{"status":"Incomplete","reason":"storage_lifecycle_not_closed"},
                "work":{"status":"Incomplete","reason":"ordinary_primitive_work_not_closed"},
                "structural_stack":{"status":"Incomplete","reason":"primitive_stack_not_closed"},
                "shape_correspondence":{"status":"Incomplete","reason":"source_affine_coefficients_not_closed"},
                "attempted_work":{"status":"Incomplete","reason":"caller_attempt_closure_not_closed"}
            },
            "external_storage_slots":[{"slot":"thread_retained_random_state_storage",
                "status":"required_target_fact", "common_peak_accounting":"outside_pending_target_bound"}],
            "required_target_facts":["matched_artifact_layout_and_frames","allocator_allocation_success",
            "clock_service_facts","entropy_service_facts","thread_retained_random_state_storage",
            "target_policy_and_funding_acceptance"],
            "observations":{"status":"not_collected","scope":"non_qualifying","rows":[]},
            "numeric_policy_adequacy":"not_evaluated", "attempted_work_funding":"not_established",
            "target_status":"TargetIncomplete", "resource_qualification":false,
            "physical_fit":false, "serving_permission":false
        })
    }

    fn assert_children_refuse(
        seed: &CapturedSeed,
        view: ValidationView<'_>,
        bodies: &Bodies<'_>,
        forwarding: Option<&operations::source_syntax::OriginalCall>,
        hostname_lifecycle: &operations::HostnameCacheLifecycle,
        census: &PublicNameCensus,
        coverage: &CoverageData,
    ) {
        let original = coverage.children.first().unwrap();
        let mut missing = coverage.clone();
        assert_eq!(missing.children.remove(0), *original);
        let mut duplicate = coverage.clone();
        duplicate.children.push(original.clone());
        let mut misowned = coverage.clone();
        misowned.children.first_mut().unwrap().source_owner = "fake_misowned_child".to_owned();
        let mut wrong_role = coverage.clone();
        wrong_role.children.first_mut().unwrap().role = "fake_unrecognized_role".to_owned();
        for changed in [&missing, &duplicate, &misowned, &wrong_role] {
            assert_ne!(changed.children, coverage.children);
            assert_eq!(
                describe_validation(
                    seed,
                    view,
                    bodies,
                    ValidationSourceFacts::source_only(forwarding, hostname_lifecycle),
                    census,
                    changed,
                ),
                Err(Refusal::ChildCoverage)
            );
        }
        let mut stale = coverage.clone();
        stale.binding["identity"] = json!("fake_stale_report_binding");
        assert_ne!(stale.binding, *view.binding());
        assert_eq!(
            describe_validation(
                seed,
                view,
                bodies,
                ValidationSourceFacts::source_only(forwarding, hostname_lifecycle),
                census,
                &stale,
            ),
            Err(Refusal::Binding)
        );
    }

    fn assert_contexts_refuse(
        seed: &CapturedSeed,
        view: ValidationView<'_>,
        bodies: &Bodies<'_>,
        forwarding: Option<&operations::source_syntax::OriginalCall>,
        hostname_lifecycle: &operations::HostnameCacheLifecycle,
        census: &PublicNameCensus,
        coverage: &CoverageData,
    ) {
        assert_eq!(coverage.contexts.len(), 2);
        for (index, original) in coverage.contexts.iter().enumerate() {
            assert!(!original.source_owner.is_empty());
            assert!(!original.duties.is_empty());
            let mut missing = coverage.clone();
            assert_eq!(missing.contexts.remove(index), *original);
            let mut duplicate = coverage.clone();
            duplicate.contexts.push(original.clone());
            let mut misowned = coverage.clone();
            misowned.contexts[index].source_owner = "fake_misowned_context".to_owned();
            for changed in [&missing, &duplicate, &misowned] {
                assert_ne!(changed.contexts, coverage.contexts);
                assert_eq!(
                    describe_validation(
                        seed,
                        view,
                        bodies,
                        ValidationSourceFacts::source_only(forwarding, hostname_lifecycle,),
                        census,
                        changed,
                    ),
                    Err(Refusal::ContextCoverage)
                );
            }
            for (duty_index, duty) in original.duties.iter().enumerate() {
                let mut absent = coverage.clone();
                assert_eq!(absent.contexts[index].duties.remove(duty_index), *duty);
                let mut repeated = coverage.clone();
                repeated.contexts[index].duties.push(*duty);
                for changed in [&absent, &repeated] {
                    assert_eq!(
                        describe_validation(
                            seed,
                            view,
                            bodies,
                            ValidationSourceFacts::source_only(forwarding, hostname_lifecycle,),
                            census,
                            changed,
                        ),
                        Err(Refusal::ContextDuties(original.role))
                    );
                }
            }
        }
    }

    fn current_certificate_counter_controls(
        view: ValidationView<'_>,
        programs: &mut CurrentPrograms<'_>,
    ) -> Vec<Result<(), Refusal>> {
        type CounterSlot = fn(&mut CounterBound) -> &mut usize;
        let slots: [CounterSlot; 3] = [
            |row| &mut row.calls,
            |row| &mut row.searched_bytes,
            |row| &mut row.endpoint,
        ];
        assert!(programs.certificates.len() > 1);
        let mut outcomes = Vec::new();
        for slot in slots {
            let counters = &mut programs
                .certificates
                .first_mut()
                .unwrap()
                .certificate
                .counters;
            let value = slot(counters);
            let before = *value;
            *value = before.checked_add(1).unwrap();
            assert_ne!(*value, before);
            outcomes.push(check_program_context(view, programs));
            let restored_counters = &mut programs
                .certificates
                .first_mut()
                .unwrap()
                .certificate
                .counters;
            *slot(restored_counters) = before;
            assert_eq!(check_program_context(view, programs), Ok(()));
            for index in 1..programs.certificates.len() {
                let certificate = &mut programs.certificates[index];
                let other_value = slot(&mut certificate.certificate.counters);
                let other_before = *other_value;
                *other_value = other_before.checked_add(1).unwrap();
                assert_ne!(*other_value, other_before);
                let result = check_program_context(view, programs);
                let restored = &mut programs.certificates[index];
                *slot(&mut restored.certificate.counters) = other_before;
                assert_eq!(check_program_context(view, programs), Ok(()));
                assert_eq!(result, Err(Refusal::ProgramProfile), "program {index}");
            }
        }
        outcomes
    }

    fn current_history_controls(
        view: ValidationView<'_>,
        programs: &mut CurrentPrograms<'_>,
    ) -> Vec<(&'static str, Result<(), Refusal>)> {
        let original = programs.histories.searches.clone();
        assert!(!original.is_empty());
        let mut outcomes = Vec::new();
        for mutation in [
            "missing",
            "duplicate",
            "extra",
            "pattern",
            "bytes",
            "calls",
            "overflow",
        ] {
            let histories = &mut programs.histories.searches;
            match mutation {
                "missing" => {
                    assert!(histories.pop().is_some());
                }
                "duplicate" => histories.push(histories.first().unwrap().clone()),
                "extra" => {
                    let mut extra = histories.first().unwrap().clone();
                    extra.identity.push_str("::fake_unbound_program");
                    histories.push(extra);
                }
                "pattern" => histories
                    .first_mut()
                    .unwrap()
                    .pattern
                    .push_str("fake_drift"),
                "bytes" => {
                    let row = histories.first_mut().unwrap();
                    row.input_bytes = row.input_bytes.checked_add(1).unwrap();
                }
                "calls" => {
                    let row = histories.first_mut().unwrap();
                    row.calls = row.calls.checked_add(1).unwrap();
                }
                _ => histories.first_mut().unwrap().input_bytes = u64::MAX,
            }
            assert_ne!(*histories, original);
            outcomes.push((mutation, check_program_context(view, programs)));
            programs.histories.searches = original.clone();
            assert_eq!(check_program_context(view, programs), Ok(()));
        }
        outcomes
    }

    fn assert_current_counter_history_binding(
        view: ValidationView<'_>,
        programs: &mut CurrentPrograms<'_>,
    ) {
        let counters = current_certificate_counter_controls(view, programs);
        let histories = current_history_controls(view, programs);
        assert_eq!(
            (counters, histories),
            (
                vec![Err(Refusal::ProgramProfile); 3],
                vec![
                    ("missing", Err(Refusal::ProgramProfile)),
                    ("duplicate", Err(Refusal::ProgramProfile)),
                    ("extra", Err(Refusal::ProgramProfile)),
                    ("pattern", Err(Refusal::ProgramProfile)),
                    ("bytes", Err(Refusal::ProgramProfile)),
                    ("calls", Err(Refusal::ProgramProfile)),
                    ("overflow", Err(Refusal::ProgramProfile)),
                ]
            ),
            "actual certificates and histories must have exact membership, patterns and counters"
        );
    }

    type BindingControl = (String, Result<(), Refusal>, Result<(), Refusal>);
    type BuildEdit = fn(&mut operations::premises::CurrentBuildData);

    fn current_configuration_controls(view: ValidationView<'_>) -> Vec<BindingControl> {
        use regex_automata::{MatchKind, nfa::thompson::WhichCaptures, util::prefilter::Prefilter};

        type ConfigurationEdit = fn(&Config) -> Config;
        let edits: [(&str, ConfigurationEdit); 18] = [
            ("match-kind", |c| c.clone().match_kind(MatchKind::All)),
            ("utf8-empty", |c| c.clone().utf8_empty(!c.get_utf8_empty())),
            ("auto-prefilter", |c| {
                c.clone().auto_prefilter(!c.get_auto_prefilter())
            }),
            ("captures", |c| {
                c.clone().which_captures(WhichCaptures::None)
            }),
            ("nfa-cap", |c| c.clone().nfa_size_limit(Some(1))),
            ("onepass-cap", |c| c.clone().onepass_size_limit(Some(1))),
            ("hybrid-cap", |c| c.clone().hybrid_cache_capacity(1)),
            ("dfa-cap", |c| c.clone().dfa_size_limit(Some(1))),
            ("dfa-states", |c| c.clone().dfa_state_limit(Some(1))),
            ("byte-classes", |c| {
                c.clone().byte_classes(!c.get_byte_classes())
            }),
            ("line-terminator", |c| c.clone().line_terminator(1)),
            ("pool-cap", |c| c.clone().pool_capacity(2)),
            ("hybrid", |c| c.clone().hybrid(!c.get_hybrid())),
            ("manual-prefilter", |c| {
                c.clone().prefilter(Some(
                    Prefilter::new(MatchKind::LeftmostFirst, &["fake_needle"])
                        .expect("literal prefilter is supported"),
                ))
            }),
            ("onepass", |c| c.clone().onepass(!c.get_onepass())),
            ("backtrack", |c| c.clone().backtrack(!c.get_backtrack())),
            ("nfa-cap-unset", |c| c.clone().nfa_size_limit(None)),
            ("onepass-cap-unset", |c| c.clone().onepass_size_limit(None)),
        ];
        let mut checked = 0_usize;
        let mut results = Vec::new();
        for (identity, retained) in view.program_configurations() {
            assert!(matches!(retained.get_which_captures(), WhichCaptures::All));
            assert_ne!(retained.get_nfa_size_limit(), Some(1));
            assert!(retained.get_nfa_size_limit().is_some());
            assert_ne!(retained.get_onepass_size_limit(), Some(1));
            assert!(retained.get_onepass_size_limit().is_some());
            assert_ne!(retained.get_dfa_size_limit(), Some(1));
            assert_ne!(retained.get_dfa_state_limit(), Some(1));
            assert_ne!(retained.get_line_terminator(), 1);
            assert_eq!(retained.get_match_kind(), MatchKind::LeftmostFirst);
            assert_eq!(retained.get_hybrid_cache_capacity(), 0x0001_0000);
            assert_eq!(retained.get_pool_capacity(), 1);
            assert!(retained.get_prefilter().is_none());
            assert_eq!(check_configuration_binding(retained, retained), Ok(()));
            let masked = retained.clone().dfa(true);
            assert!(!retained.get_dfa());
            assert!(
                !masked.get_dfa(),
                "dfa-build is absent in this feature profile"
            );
            results.push((
                format!("{identity}:masked-dfa"),
                check_configuration_binding(&masked, retained),
                Ok(()),
            ));
            for (name, edit) in edits {
                let changed = edit(retained);
                if name == "manual-prefilter" {
                    assert!(changed.get_prefilter().is_some());
                }
                results.push((
                    format!("supplied configuration drift for {identity}: {name}"),
                    check_configuration_binding(&changed, retained),
                    Err(Refusal::ProgramProfile),
                ));
                results.push((
                    format!("retained configuration drift for {identity}: {name}"),
                    check_configuration_binding(retained, &changed),
                    Err(Refusal::ProgramProfile),
                ));
                assert_eq!(check_configuration_binding(retained, retained), Ok(()));
            }
            checked = checked.checked_add(1_usize).unwrap();
        }
        assert_eq!(checked, view.programs().count());
        assert!(checked > 0);
        results
    }

    fn current_build_edits() -> [(&'static str, BuildEdit); 13] {
        let edits: [(&str, BuildEdit); 13] = [
            ("engine-root", |d| {
                d.engine.canonical_root.push("fake_changed");
            }),
            ("engine-archive", |d| d.engine.archive_sha256.push('0')),
            ("engine-patch", |d| d.engine.patch_sha256.push('0')),
            ("engine-tree", |d| d.engine.tree_sha256.push('0')),
            ("engine-features", |d| {
                d.engine_features.push("fake_changed".into());
            }),
            ("syntax-root", |d| d.syntax_root.push("fake_changed")),
            ("rustc-executable", |d| {
                d.rustc_executable.push("fake_changed");
            }),
            ("rustc-verbose", |d| {
                d.rustc_verbose.push_str("\nfake_changed\n");
            }),
            ("compiler-root", |d| {
                d.schema_compiler_root.push("fake_changed");
            }),
            ("compiler-archive", |d| d.schema_compiler_archive.push('0')),
            ("compiler-patches-missing", |d| {
                d.schema_compiler_patches.pop_first();
            }),
            ("compiler-patches-extra", |d| {
                d.schema_compiler_patches
                    .insert("fake_changed".into(), "0".into());
            }),
            ("compiler-options", |d| {
                d.compiler_options.push_str(" fake_changed");
            }),
        ];
        edits
    }

    fn current_build_controls(
        actual: &operations::premises::CurrentBuildData,
        manifest: &Value,
        view: ValidationView<'_>,
    ) -> Vec<BindingControl> {
        use operations::premises::{
            CurrentBuildData, Refusal as PremiseRefusal, check_current_build,
        };
        let check = |data: &CurrentBuildData, candidate_manifest: &Value, retained: &Value| {
            check_current_build(data, candidate_manifest, retained, view.compiler())
                .map(|_qualification| ())
                .map_err(Refusal::DependencyProfile)
        };
        assert_eq!(check(actual, manifest, view.binding()), Ok(()));
        assert!(!actual.engine.tree_sha256.is_empty());
        assert!(!actual.rustc_verbose.is_empty());
        assert!(!actual.schema_compiler_patches.is_empty());
        assert!(!actual.compiler_options.is_empty());
        let mut results = Vec::new();
        for (name, edit) in current_build_edits() {
            let mut changed = actual.clone();
            edit(&mut changed);
            assert_ne!(changed, *actual, "build control must change {name}");
            results.push((
                format!("actual build drift: {name}"),
                check(&changed, manifest, view.binding()),
                Err(Refusal::DependencyProfile(PremiseRefusal::Identity)),
            ));
            assert_eq!(check(actual, manifest, view.binding()), Ok(()));
        }
        for pointer in [
            "/build_environment/RUSTC",
            "/build/compiler_verbose",
            "/options",
        ] {
            let mut changed = manifest.clone();
            let slot = changed
                .pointer_mut(pointer)
                .expect("required retained build member");
            assert!(slot.as_str().is_some_and(|s| !s.is_empty()));
            *slot = json!("fake_changed");
            results.push((
                format!("retained build drift: {pointer}"),
                check(actual, &changed, view.binding()),
                Err(Refusal::DependencyProfile(PremiseRefusal::Identity)),
            ));
            *changed.pointer_mut(pointer).unwrap() = Value::Null;
            results.push((
                format!("missing retained build member: {pointer}"),
                check(actual, &changed, view.binding()),
                Err(Refusal::DependencyProfile(PremiseRefusal::Identity)),
            ));
            assert_eq!(check(actual, manifest, view.binding()), Ok(()));
        }
        for field in [
            "regex_source",
            "regex_features",
            "schema_compiler",
            "syntax_source",
            "rust_release",
        ] {
            results.push((
                format!("required retained owner exists: {field}"),
                view.binding()
                    .get(field)
                    .map(|_value| ())
                    .ok_or(Refusal::DependencyProfile(PremiseRefusal::Identity)),
                Ok(()),
            ));
            let mut changed = view.binding().clone();
            changed[field] = json!("fake_changed");
            results.push((
                format!("retained owner drift: {field}"),
                check(actual, manifest, &changed),
                Err(Refusal::DependencyProfile(PremiseRefusal::Identity)),
            ));
            assert!(changed.as_object_mut().unwrap().remove(field).is_some());
            results.push((
                format!("missing retained owner: {field}"),
                check(actual, manifest, &changed),
                Err(Refusal::DependencyProfile(PremiseRefusal::Identity)),
            ));
            assert_eq!(check(actual, manifest, view.binding()), Ok(()));
        }
        results
    }

    fn captured_build_data(
        inputs: &handoff::SourceInputs<'_>,
        view: ValidationView<'_>,
        dependencies: &ResolvedRegexDependencies,
        manifest: &Value,
    ) -> operations::premises::CurrentBuildData {
        operations::premises::CurrentBuildData::from_current_sources(
            inputs,
            view,
            dependencies,
            manifest,
        )
        .unwrap()
    }

    struct NumericControlGroups {
        original: Vec<CurrentPremiseControl>,
        scalar_sites: Vec<CurrentPremiseControl>,
        scalar_prefixes: Vec<CurrentPremiseControl>,
        helper_runtime: Vec<CurrentPremiseControl>,
        engine: Vec<CurrentPremiseControl>,
        engine_bindings: Vec<CurrentPremiseControl>,
        engine_retained: Result<(), operations::premises::Refusal>,
    }

    type CapturedNumericControls<'source> = (
        CurrentPrograms<'source>,
        CurrentBuildData,
        NumericControlGroups,
    );

    fn captured_numeric_controls<'source>(
        inputs: &handoff::SourceInputs<'_>,
        seed: &CapturedSeed,
        view: ValidationView<'source>,
        dependencies: &ResolvedRegexDependencies,
        registry: &RegistryProjection,
        manifest: &Value,
    ) -> Result<CapturedNumericControls<'source>, Refusal> {
        let inspected =
            operations::premises::programs::inspect_current_programs(inputs, seed, view)
                .map_err(|_error| Refusal::ProgramProfile)?;
        let programs = inspected
            .programs
            .map_err(|_error| Refusal::ProgramProfile)?;
        let build = captured_build_data(inputs, view, dependencies, manifest);
        let (_, bytes, _) = inputs
            .source_record("crates/auctioneer-provider/src/schema/staging.rs")
            .ok_or(Refusal::FormatProfile)?;
        let uuid =
            operations::current_uuid_primitive(bytes).map_err(|_error| Refusal::FormatProfile)?;
        let scalar =
            work::derive_current_scalar_sources(inputs, manifest, view, registry, dependencies, 0)
                .map_err(|_error| {
                    Refusal::DependencyProfile(operations::premises::Refusal::ScalarProfile)
                })?;
        let helper_runtime = dependencies
            .helper_runtime_registry(manifest)
            .map_err(|_error| Refusal::RegistryBinding)?;
        let context = Binding {
            build: &build,
            registry,
            helper_runtime: &helper_runtime,
            programs: &programs,
            scalar: &scalar,
            scalar_calls: &inspected.calls.coordinator,
            uuid: &uuid,
            manifest,
            view,
            dependencies,
        };
        let controls = NumericControlGroups {
            original: collect_current_premise_controls(context),
            scalar_sites: collect_current_scalar_site_controls(context),
            scalar_prefixes: collect_current_scalar_prefix_controls(context),
            helper_runtime: collect_current_helper_runtime_controls(context),
            engine: collect_current_engine_controls(context),
            engine_bindings: collect_current_engine_binding_controls(context, size_of::<Cache>()),
            engine_retained: operations::premises::PremiseData::from_current(context).and_then(
                |observation| {
                    operations::premises::tests::check_current_engine_retention(
                        context,
                        &observation,
                        Some(size_of::<Cache>()),
                    )
                },
            ),
        };
        Ok((programs, build, controls))
    }

    fn assert_identity_support(identity_support: &[(&str, bool)]) {
        assert_eq!(
            identity_support,
            [
                ("Context(ExchangeSplit)::GroupedBidders::bidder_imps", true),
                ("Context(ExchangeSplit)::discover_participation", true),
                ("Context(ExchangeSplit)::capture_grouped_request", true),
                (
                    "Context(ExchangeSplit)::BidderParticipation::bidder_imps",
                    true
                ),
                (
                    "Context(ExchangeSplit)::BidderParticipation::take_disabled_bidder_warnings",
                    true,
                ),
                ("Context(ExchangeRun)::apply_sampling", true),
                ("Context(ExchangeRun)::record_construction_outcome", true),
                ("Caller(BidderTypes)::BidderName::new", true),
                ("Caller(BidderTypes)::BidderName::as_str", true),
            ],
            "requested-name lineage support must be inventoried, not hidden behind the core census"
        );
    }

    fn assert_current_numeric_controls(controls: Vec<CurrentPremiseControl>) {
        assert_eq!(
            controls.len(),
            108,
            "every actual-numeric control must execute"
        );
        assert_current_control_outcomes(controls);
    }

    fn assert_normal_numeric_controls(controls: Vec<CurrentPremiseControl>) {
        assert_eq!(
            controls.len(),
            56,
            "every normal numeric projection control must execute"
        );
        assert_current_control_outcomes(controls);
    }

    fn assert_scalar_site_controls(controls: Vec<CurrentPremiseControl>) {
        assert_eq!(
            controls.len(),
            61,
            "twenty source-record drifts, each before/changed/restored, plus retained observation"
        );
        assert_current_control_outcomes(controls);
    }

    fn assert_numeric_control_groups(
        controls: NumericControlGroups,
        observations: Vec<CurrentPremiseControl>,
    ) {
        assert_current_numeric_controls(controls.original);
        assert_normal_numeric_controls(observations);
        assert_scalar_site_controls(controls.scalar_sites);
        assert_eq!(controls.scalar_prefixes.len(), 14);
        assert_current_control_outcomes(controls.scalar_prefixes);
        assert_eq!(controls.helper_runtime.len(), 9);
        assert_current_control_outcomes(controls.helper_runtime);
        assert_eq!(controls.engine.len(), 29);
        assert_current_control_outcomes(controls.engine);
        assert_eq!(controls.engine_bindings.len(), 30);
        assert_current_control_outcomes(controls.engine_bindings);
        assert_eq!(
            controls.engine_retained,
            Ok(()),
            "actual engine rows retain source populations and complete cache operands"
        );
    }

    fn retain_scalar_site_control(inspection: &ReportInspection) -> CurrentPremiseControl {
        let expected = expected_current_scalar_sites();
        CurrentPremiseControl {
            name: "normal observation retains original scalar serialization sites".into(),
            actual: inspection
                .scalar_sites
                .as_ref()
                .map_err(|_error| operations::premises::Refusal::ScalarProfile)
                .and_then(|sites| {
                    if sites == &expected && inspection.numeric.scalar_sites() == expected {
                        Ok(())
                    } else {
                        Err(operations::premises::Refusal::ScalarProfile)
                    }
                }),
            expected: Ok(()),
        }
    }

    fn assert_current_control_outcomes(controls: Vec<CurrentPremiseControl>) {
        let mut names = BTreeSet::new();
        for row in &controls {
            assert!(!row.name.is_empty());
            assert!(
                names.insert(row.name.as_str()),
                "duplicate numeric control: {}",
                row.name
            );
        }
        let failures = controls
            .into_iter()
            .filter(|row| row.actual != row.expected)
            .collect::<Vec<_>>();
        assert!(
            failures.is_empty(),
            "actual numeric-premise association controls failed: {failures:#?}"
        );
    }

    fn assert_binding_controls(
        build: &operations::premises::CurrentBuildData,
        manifest: &Value,
        view: ValidationView<'_>,
    ) {
        let mut binding_controls = current_configuration_controls(view);
        binding_controls.extend(current_build_controls(build, manifest, view));
        let mut changed = build.clone();
        let (patch_key, digest) = changed.schema_compiler_patches.first_key_value().unwrap();
        let patch = patch_key.clone();
        let altered_digest = format!("{digest}0");
        assert_ne!(&altered_digest, digest);
        changed
            .schema_compiler_patches
            .insert(patch.clone(), altered_digest.clone());
        let mut retained = view.binding().clone();
        assert!(retained["schema_compiler"]["patches"].get(&patch).is_some());
        retained["schema_compiler"]["patches"][&patch] = json!(altered_digest);
        binding_controls.push((
            "matching candidate patch changes still require the original compiler owner".into(),
            operations::premises::check_current_build(
                &changed,
                manifest,
                &retained,
                view.compiler(),
            )
            .map(|_qualification| ())
            .map_err(Refusal::DependencyProfile),
            Err(Refusal::DependencyProfile(
                operations::premises::Refusal::Identity,
            )),
        ));
        let mut recaptured = build.clone();
        assert!(recaptured.rustc_verbose.contains("release: 1.100.1\n"));
        recaptured.rustc_verbose = recaptured.rustc_verbose.replace("1.100.1", "1.99.0");
        let mut recaptured_manifest = manifest.clone();
        recaptured_manifest["build"]["compiler_verbose"] = json!(recaptured.rustc_verbose);
        let mut recaptured_binding = view.binding().clone();
        recaptured_binding["rust_release"] = json!("1.99.0");
        binding_controls.push((
            "consistent recapture cannot replace the reviewed Rust release".into(),
            operations::premises::check_current_build(
                &recaptured,
                &recaptured_manifest,
                &recaptured_binding,
                view.compiler(),
            )
            .map(|_qualification| ())
            .map_err(Refusal::DependencyProfile),
            Err(Refusal::DependencyProfile(
                operations::premises::Refusal::Identity,
            )),
        ));
        let failures = binding_controls
            .into_iter()
            .filter(|(_, actual, expected)| actual != expected)
            .collect::<Vec<_>>();
        assert!(
            failures.is_empty(),
            "actual-build correspondence controls failed: {failures:#?}"
        );
    }

    fn assert_configuration_integration<'a>(
        view: ValidationView<'a>,
        programs: &mut CurrentPrograms<'a>,
        changed: &'a Config,
    ) {
        let &(identity, original) = programs.configurations.first().unwrap();
        assert_ne!(original.get_utf8_empty(), changed.get_utf8_empty());
        programs.configurations.first_mut().unwrap().1 = changed;
        assert_eq!(
            check_program_context(view, programs),
            Err(Refusal::ProgramProfile),
            "configuration join must be reached for {identity}"
        );
        programs.configurations.first_mut().unwrap().1 = original;
        assert_eq!(check_program_context(view, programs), Ok(()));
    }

    fn assert_current_program_correspondence(
        seed: &CapturedSeed,
        view: ValidationView<'_>,
        dependencies: &ResolvedRegexDependencies,
    ) -> NumericControlGroups {
        use crate::schema_cache_bounds::NfaDimensions;
        type DimensionSlot = fn(&mut NfaDimensions) -> &mut usize;

        let (registry, manifest) = check_dependency_context(seed, view, dependencies).unwrap();
        let original_config = view.program_configurations().next().unwrap().1;
        let changed_config = original_config
            .clone()
            .utf8_empty(!original_config.get_utf8_empty());
        let (mut programs, build, numeric_controls) =
            handoff::with_current_sources(seed, view, |inputs| {
                captured_numeric_controls(inputs, seed, view, dependencies, &registry, &manifest)
            })
            .unwrap();
        assert_eq!(check_program_context(view, &programs), Ok(()));
        assert_binding_controls(&build, &manifest, view);
        assert_configuration_integration(view, &mut programs, &changed_config);
        assert_current_counter_history_binding(view, &mut programs);
        let original = programs
            .certificates
            .first()
            .unwrap()
            .certificate
            .work_dimensions
            .nfa;
        let donor = view
            .programs()
            .flat_map(|(_, _, nfas)| nfas)
            .map(|nfa| NfaDimensions::from_nfa(nfa).unwrap())
            .find(|dimensions| *dimensions != original)
            .expect("actual retained programs have distinct NFA dimensions");
        assert_ne!(donor, original);
        programs
            .certificates
            .first_mut()
            .unwrap()
            .certificate
            .work_dimensions
            .nfa = donor;
        let donated = check_program_context(view, &programs);
        programs
            .certificates
            .first_mut()
            .unwrap()
            .certificate
            .work_dimensions
            .nfa = original;

        let slots: [DimensionSlot; 5] = [
            |row| &mut row.states,
            |row| &mut row.patterns,
            |row| &mut row.slots,
            |row| &mut row.branch_frames,
            |row| &mut row.capture_states,
        ];
        let mut altered = Vec::new();
        for slot in slots {
            let mut changed = original;
            let value = slot(&mut changed);
            *value = value.checked_add(1).unwrap();
            assert_ne!(changed, original);
            programs
                .certificates
                .first_mut()
                .unwrap()
                .certificate
                .work_dimensions
                .nfa = changed;
            altered.push(check_program_context(view, &programs));
            programs
                .certificates
                .first_mut()
                .unwrap()
                .certificate
                .work_dimensions
                .nfa = original;
        }
        let original_pattern = programs.certificates.first().unwrap().pattern;
        let donor_pattern = view
            .programs()
            .map(|(_, pattern, _)| pattern)
            .find(|pattern| *pattern != original_pattern)
            .expect("distinct actual program patterns");
        assert_ne!(donor_pattern, original_pattern);
        programs.certificates.first_mut().unwrap().pattern = donor_pattern;
        let substituted_pattern = check_program_context(view, &programs);
        programs.certificates.first_mut().unwrap().pattern = original_pattern;
        assert_eq!(check_program_context(view, &programs), Ok(()));
        assert_eq!(view.recheck(), Ok(()));
        assert_eq!(donated, Err(Refusal::ProgramProfile));
        assert_eq!(altered, vec![Err(Refusal::ProgramProfile); 5]);
        assert_eq!(substituted_pattern, Err(Refusal::ProgramProfile));
        numeric_controls
    }

    fn assert_retained_build_data(
        inspection: &ReportInspection,
        seed: &CapturedSeed,
        view: ValidationView<'_>,
    ) {
        let actual_manifest: Value = serde_json::from_slice(&seed.manifest_bytes).unwrap();
        assert_eq!(
            operations::premises::check_current_build(
                &inspection.build,
                &actual_manifest,
                view.binding(),
                view.compiler()
            ),
            Ok(operations::premises::Qualification::Unqualified)
        );
    }

    fn original_call_census_data(inspection: &ReportInspection, view: ValidationView<'_>) -> Value {
        let declarations = inspection
            .calls
            .declarations
            .iter()
            .map(|declaration| {
                json!({
                    "owner": &declaration.owner,
                    "marker": &declaration.marker,
                    "expansion_sha256": &declaration.expansion_sha256,
                    "functions": declaration.functions.as_ref().unwrap(),
                })
            })
            .collect::<Vec<_>>();
        let caller = inspection.caller.as_ref().unwrap();
        // Each OriginalCall retains its function, ordinal and complete operands.
        // validation_forwarding aliases its format row; do not emit it twice.
        json!({
            "lane": if cfg!(feature = "insecure-bidders") { "development" } else { "secure" },
            "binding": view.binding(),
            "declarations": declarations,
            "coordinator": &inspection.calls.coordinator,
            "formats": &inspection.calls.formats,
            "dispatch": &inspection.calls.dispatch,
            "forwarding": &inspection.calls.forwarding,
            "caller": &caller.functions,
        })
    }

    #[expect(
        clippy::print_stderr,
        reason = "libtest must capture source census data"
    )]
    fn publish_original_call_census(data: &Value) {
        eprintln!("schema-original-call-data: {data}");
    }

    fn assert_report_call_inventory(inspection: &ReportInspection, view: ValidationView<'_>) {
        let expected = view.graph()["declarations"].as_array().unwrap();
        assert!(!expected.is_empty());
        assert_eq!(
            inspection.calls.declarations.len(),
            expected.len(),
            "report must retain every original declaration through its closing window"
        );
        let expected_identities = expected
            .iter()
            .map(|row| {
                (
                    row["owner"].as_str().unwrap(),
                    row["marker"].as_str().unwrap(),
                    row["expansion_sha256"].as_str().unwrap(),
                )
            })
            .collect::<BTreeSet<_>>();
        assert_eq!(
            inspection
                .calls
                .declarations
                .iter()
                .map(|row| (
                    row.owner.as_str(),
                    row.marker.as_str(),
                    row.expansion_sha256.as_str(),
                ))
                .collect::<BTreeSet<_>>(),
            expected_identities
        );
        for declaration in &inspection.calls.declarations {
            let functions = declaration.functions.as_ref().unwrap();
            assert!(!functions.is_empty());
            for (function, calls) in functions {
                for (ordinal, call) in calls.iter().enumerate() {
                    assert_eq!(call.function, *function);
                    assert_eq!(call.ordinal, ordinal);
                }
            }
        }
        assert_eq!(inspection.calls.coordinator.len(), 22);
        assert_eq!(inspection.calls.formats["formats::uuid"].len(), 7);
        assert_validation_forwarding(inspection);
        assert!(
            inspection
                .calls
                .formats
                .contains_key("formats::HOSTNAME_PATTERN::<initializer>")
        );
        assert!(
            inspection
                .calls
                .forwarding
                .contains_key("Native::initialize_native_schemas_with_cell")
        );
        assert_eq!(
            inspection.calls.dispatch["initialize_native"]
                .iter()
                .filter(|call| call.callee.ends_with("initialize_regexes"))
                .count(),
            expected.len()
        );
        let caller = inspection.caller.as_ref().unwrap();
        assert_reporting_call_inventory(caller);
        assert!(
            caller.functions["Context(ExchangeRun)::run_auction"]
                .iter()
                .any(|call| call.callee == "fold_prefanout_bookkeeping")
        );
        assert!(
            caller.functions["Context(ExchangeRun)::fold_prefanout_bookkeeping"]
                .iter()
                .any(|call| call.callee == "entry")
        );
    }

    fn assert_validation_forwarding(inspection: &ReportInspection) {
        assert_eq!(
            inspection.calls.validation_forwarding.as_ref(),
            Some(&inspection.validation_forwarding)
        );
        assert_eq!(
            inspection.calls.formats["validate_native"].as_slice(),
            slice::from_ref(&inspection.validation_forwarding)
        );
        assert_eq!(
            inspection.validation_forwarding.callee,
            "generated :: validate_native"
        );
        assert_eq!(
            inspection.validation_forwarding.arguments,
            ["owner", "value"]
        );
    }

    fn assert_reporting_call_inventory(caller: &CallerInspection) {
        let module_helpers = BTreeSet::from([
            "Caller(CorePrepare)::validate_modules",
            "Caller(CorePrepare)::prepare_modules",
            "Context(ExchangeRun)::run_receiver_stage",
            "Context(ExchangeRun)::run_bidder_sink",
        ]);
        assert_eq!(caller.functions.len(), 41);
        assert_eq!(
            caller
                .functions
                .keys()
                .map(String::as_str)
                .filter(|name| module_helpers.contains(name))
                .collect::<BTreeSet<_>>(),
            module_helpers
        );
        assert_eq!(
            caller
                .functions
                .keys()
                .map(String::as_str)
                .filter(|name| !module_helpers.contains(name))
                .collect::<BTreeSet<_>>(),
            [
                "Caller(CorePrepare)::prepare_auction",
                "Caller(CorePrepare)::prepare_state",
                "Caller(CorePrepare)::admit_input",
                "Caller(CorePrepare)::normalization_limits",
                "Caller(NormalizedPrepare)::prepare",
                "Caller(ImplicitFill)::run",
                "Caller(CoreServices)::AuctionFunding::ensure",
                "Caller(CoreServices)::AuctionResourceProfile::construction_limits",
                "Caller(CoreServices)::normalized_construction_limits",
                "Caller(PolicyHost)::resolve_policy_host",
                "Caller(PolicyHost)::requested_policy_host",
                "Caller(PolicyResolve)::apply_resource_overrides",
                "Caller(PolicyResolve)::clamp_host_to_boot",
                "Caller(CoreOperation)::PreparedAuction::run",
                "Caller(ExchangeContext)::RequestConstructionLimits::ensure",
                "Caller(ExchangeContext)::RequestConstructionLimits::with_supplement",
                "Context(ExchangeRun)::scrub_bidder_requests",
                "Context(ExchangeRun)::run_auction",
                "Context(ExchangeLimits)::apply_max_bidder_names",
                "Context(ExchangeLimits)::cap_entries",
                "Context(ExchangeSplit)::group_by_bidder",
                "Context(ExchangeSplit)::discover_participation",
                "Context(ExchangeSplit)::capture_grouped_request",
                "Context(ExchangeSplit)::group_one_imp",
                "Context(ExchangeSplit)::materialize_per_bidder",
                "Context(ExchangeRun)::run_make_requests",
                "Context(ExchangeSchema)::admit",
                "Context(ExchangeSchema)::retain_valid",
                "Context(ExchangeSchema)::error",
                "Context(ExchangeRun)::fold_prefanout_bookkeeping",
                "Context(ExchangeSplit)::GroupedBidders::bidder_imps",
                "Context(ExchangeSplit)::BidderParticipation::bidder_imps",
                "Context(ExchangeSplit)::BidderParticipation::take_disabled_bidder_warnings",
                "Context(ExchangeRun)::apply_sampling",
                "Context(ExchangeRun)::record_construction_outcome",
                "Caller(BidderTypes)::BidderName::new",
                "Caller(BidderTypes)::BidderName::as_str",
            ]
            .into_iter()
            .collect::<BTreeSet<_>>(),
            "all 33 original members and the four extraction members remain selected"
        );
        assert!(
            caller
                .functions
                .contains_key("Context(ExchangeRun)::fold_prefanout_bookkeeping")
        );
    }

    struct WorkBoundRetention {
        actual: Vec<(String, bool)>,
        expected: Vec<(String, bool)>,
    }

    fn assert_retained_work_bounds(work_bounds: &WorkBoundRetention) {
        assert_eq!(
            work_bounds.actual, work_bounds.expected,
            "canonical inspection must retain every original coupled bound, not just its summary"
        );
    }

    fn retained_work_bounds(
        histories: &SourceHistories,
        bodies: &Bodies<'_>,
    ) -> WorkBoundRetention {
        let recipes = bodies
            .analyses()
            .iter()
            .map(|(owner, marker, body)| {
                (
                    (owner.as_str(), marker.as_str()),
                    body.as_ref().unwrap().recipe(),
                )
            })
            .collect::<BTreeMap<_, _>>();
        let mut actual = histories
            .profiles
            .iter()
            .map(|profile| {
                let recipe = recipes[&(profile.owner.as_str(), profile.marker.as_str())];
                let retained = profile.bounds.as_ref().is_ok_and(|bounds| {
                    bounds.roots() == recipe.roots.as_slice()
                        && bounds.node_cap() == histories.input_limits.nodes
                        && (
                            bounds.population().factories,
                            bounds.population().validations,
                        ) == (1, 1)
                        && bounds.check_own_source_populations() == Ok(())
                        && bounds.validation_boundary_profiles(recipe).as_ref()
                            == Ok(&profile.sites)
                        && bounds.factory_boundary_profiles(recipe).as_ref()
                            == Ok(&profile.factory_sites)
                });
                (format!("{}::{}", profile.owner, profile.marker), retained)
            })
            .collect::<Vec<_>>();
        actual.sort_by(|left, right| left.0.cmp(&right.0));
        let expected = recipes
            .keys()
            .map(|(owner, marker)| (format!("{owner}::{marker}"), true))
            .collect();
        WorkBoundRetention { actual, expected }
    }

    fn collect_normal_numeric_controls(
        inspection: &ReportInspection,
        view: ValidationView<'_>,
    ) -> Vec<CurrentPremiseControl> {
        collect_current_observation_controls(
            &inspection.numeric,
            view,
            &inspection.histories,
            inspection.scalar.as_ref().unwrap(),
        )
    }

    fn coordinator_scalar_storage_fixture() -> super::ScalarStorageExclusion {
        let call =
            |function: &str, ordinal, argument: &str| operations::source_syntax::OriginalCall {
                function: function.to_owned(),
                ordinal,
                expression: format!("serialized_json_bytes ({argument})"),
                callee: "serialized_json_bytes".to_owned(),
                receiver: None,
                arguments: vec![argument.to_owned()],
            };
        super::ScalarStorageExclusion {
            sites: vec![
                work::ScalarSourceDisposition::PrecheckedStringOrKey(call(
                    "Input::InputMeasurement::charge_string",
                    3,
                    "text",
                )),
                work::ScalarSourceDisposition::NullBoolNumber(call(
                    "Input::InputMeasurement::visit",
                    14,
                    "value",
                )),
            ],
            counter_prefix_upper: 458_741,
            input_caps: [0x0001_0000, 4_096],
        }
    }

    #[test]
    fn scalar_storage_exclusion_rejects_missing_or_different_scopes() {
        let original = coordinator_scalar_storage_fixture();
        assert_eq!(super::check_scalar_storage_scope(&original), Ok(()));
        let mut missing = original.clone();
        missing.sites.pop().unwrap();
        let mut wrong_subject = original.clone();
        let work::ScalarSourceDisposition::PrecheckedStringOrKey(text) =
            &mut wrong_subject.sites[0]
        else {
            panic!("literal scalar string site");
        };
        text.arguments = vec!["fake_container".to_owned()];
        let mut wrong_owner = original.clone();
        let work::ScalarSourceDisposition::NullBoolNumber(value) = &mut wrong_owner.sites[1] else {
            panic!("literal scalar value site");
        };
        "Input::fake_generic_serializer".clone_into(&mut value.function);
        let mut unbounded = original.clone();
        unbounded.counter_prefix_upper = u64::MAX;
        let mut absent = original.clone();
        absent.counter_prefix_upper = 0;
        let mut no_caps = original.clone();
        no_caps.input_caps = [0, 0];
        let controls = [
            missing,
            wrong_subject,
            wrong_owner,
            unbounded,
            absent,
            no_caps,
        ];
        assert_eq!(controls.len(), 6);
        for changed in controls {
            assert_ne!(changed, original);
            assert_eq!(
                super::check_scalar_storage_scope(&changed),
                Err(Refusal::MissingComponentStoragePremise)
            );
        }
    }

    #[test]
    fn coordinator_scalar_storage_keeps_error_exclusion_and_delegation_distinct() {
        use super::CoordinatorStorageProfile as Profile;
        let exclusion = coordinator_scalar_storage_fixture();
        let mut call = operations::source_syntax::OriginalCall {
            function: "JsonSize::Counter::write".to_owned(),
            ordinal: 6,
            expression: "io :: Error :: other (\"JSON size overflow\")".to_owned(),
            callee: "io :: Error :: other".to_owned(),
            receiver: None,
            arguments: vec!["\"JSON size overflow\"".to_owned()],
        };
        assert_eq!(
            super::coordinator_scalar_storage_site(&call, &exclusion).map(|site| site.profile),
            Ok(Profile::ExcludedCounterError)
        );
        "JsonSize::fake_generic_counter".clone_into(&mut call.function);
        assert_eq!(
            super::coordinator_scalar_storage_site(&call, &exclusion),
            Err(Refusal::MissingComponentStoragePremise)
        );
        let mut scalar_adapter = super::scalar_storage_call(&exclusion.sites[0]).clone();
        scalar_adapter.receiver = Some(scalar_adapter.expression.clone());
        "map_err".clone_into(&mut scalar_adapter.callee);
        assert_eq!(
            super::coordinator_scalar_storage_site(&scalar_adapter, &exclusion)
                .map(|site| site.profile),
            Ok(Profile::ScalarOkAdapter)
        );
        let fixed = operations::source_syntax::OriginalCall {
            function: "Budget::SchemaWorkBudget::evaluate".to_owned(),
            ordinal: 0,
            expression: "is_expired ()".to_owned(),
            callee: "is_expired".to_owned(),
            receiver: None,
            arguments: Vec::new(),
        };
        assert_eq!(
            super::coordinator_scalar_storage_site(&fixed, &exclusion).map(|site| site.profile),
            Ok(Profile::CallerExpiry)
        );
        let mut unknown = fixed;
        "fake_allocating_helper".clone_into(&mut unknown.callee);
        assert_eq!(
            super::coordinator_scalar_storage_site(&unknown, &exclusion),
            Err(Refusal::MissingComponentStoragePremise)
        );
    }

    fn assert_actual_coordinator_scalar_storage(source: &super::CoordinatorScalarStorage) {
        use super::CoordinatorStorageProfile as Profile;
        assert_eq!(source.functions.len(), 16);
        assert_eq!(source.scalar_exclusion.counter_prefix_upper, 458_741);
        assert_eq!(source.scalar_exclusion.input_caps, [0x0001_0000, 4_096]);
        assert_eq!(
            source.scalar_exclusion.sites,
            expected_current_scalar_sites()
        );
        assert_eq!(
            source.scalar_ok_only_functions,
            [
                "JsonSize::Counter::write",
                "JsonSize::serialized_json_bytes"
            ]
        );
        assert!(source.inline_sizes_unavailable);
        assert!(source.caller_expiry_payload_required);
        let excluded = source
            .sites
            .iter()
            .filter(|row| row.profile == Profile::ExcludedCounterError)
            .map(|row| (row.call.function.as_str(), row.call.ordinal))
            .collect::<Vec<_>>();
        assert_eq!(excluded, [("JsonSize::Counter::write", 6)]);
        assert_eq!(
            source
                .sites
                .iter()
                .filter(|row| row.profile == Profile::CallerExpiry)
                .map(|row| (row.call.function.as_str(), row.call.ordinal))
                .collect::<Vec<_>>(),
            [
                ("Budget::SchemaWorkBudget::evaluate", 0),
                ("Native::validate_native_parameters", 0),
                ("Native::validate_native_parameters", 21),
            ]
        );
        assert_eq!(
            source
                .sites
                .iter()
                .filter(|row| row.profile == Profile::GeneratedValidation)
                .count(),
            2
        );
        assert_eq!(
            source
                .sites
                .iter()
                .filter(|row| row.profile == Profile::CatalogLookup)
                .count(),
            3
        );
    }

    mod catalogue_storage_tests {
        use super::super::{
            CatalogueSelectionStorage, CatalogueStorageSource, Refusal,
            captured_catalogue_functions, checked_catalogue_edges, checked_catalogue_forwarders,
            operations,
        };
        use crate::schema_selection_source::public_names::{
            Disposition, PublicName, PublicNameCensus,
        };
        use operations::source_syntax::{original_calls, tokens};
        use serde_json::{Value, json};
        use std::collections::{BTreeMap, BTreeSet};

        fn forwarding() -> operations::CatalogueSourceBindings {
            let functions: [syn::ItemFn; 2] = [
                syn::parse_quote! {
                    #[cfg(not(target_arch = "wasm32"))]
                    pub(super) fn native_owner(name: &str) -> Option<&'static str> {
                        generated::native_owner(name)
                    }
                },
                syn::parse_quote! {
                    #[cfg(not(target_arch = "wasm32"))]
                    pub(super) fn native_required(name: &str) -> bool {
                        generated::native_required(name)
                    }
                },
            ];
            let module: syn::ItemMod = syn::parse_quote! {
                #[cfg(any(not(target_arch = "wasm32"), feature = "schema-artifact-staging"))]
                #[expect(
                    clippy::absolute_paths,
                    reason = "the schema converter requires absolute custom-format paths in its generated scopes"
                )]
                mod generated {
                    include!(concat!(env!("OUT_DIR"), "/schema-staging.rs"));
                }
            };
            operations::CatalogueSourceBindings {
                functions: functions.into_iter().map(Into::into).collect(),
                generated: vec![module.into()],
            }
        }

        fn calls(
            source: &operations::CatalogueSourceBindings,
        ) -> BTreeMap<String, Vec<operations::source_syntax::OriginalCall>> {
            source
                .functions
                .iter()
                .map(|function| {
                    let name = function.sig.ident.to_string();
                    let calls = original_calls(&name, &function.block);
                    (name, calls)
                })
                .collect()
        }

        fn census() -> PublicNameCensus {
            PublicNameCensus {
                names: vec![
                    PublicName {
                        name: "fake_base".into(),
                        implementation: "fake_impl".into(),
                        parent: None,
                        disposition: Disposition::SchemaOwner("fake_owner".into()),
                    },
                    PublicName {
                        name: "fake_alias".into(),
                        implementation: "fake_impl".into(),
                        parent: Some("fake_base".into()),
                        disposition: Disposition::SchemaOwner("fake_owner".into()),
                    },
                    PublicName {
                        name: "fake_local".into(),
                        implementation: "fake_local_impl".into(),
                        parent: None,
                        disposition: Disposition::LocalSchemaFree,
                    },
                ],
                imported_aliases: Vec::new(),
            }
        }

        fn rows() -> (Value, Value) {
            let graph = json!({"auxiliary":{"status":"Complete","dispatch_edges":[
                {"from":"native_owner","member":"fake_base","owner":"fake_owner",
                 "role":"native-owner-lookup","ownership":"literal-only"},
                {"from":"native_owner","member":"fake_alias","owner":"fake_owner",
                 "role":"native-owner-lookup","ownership":"literal-only"},
                {"from":"native_required","member":"fake_alias",
                 "role":"native-required-predicate","ownership":"literal-only",
                 "policy_correspondence":"accepted-source-owner"}
            ]}});
            let selection = json!({"members":[
                {"name":"fake_base"},{"name":"fake_alias"},{"name":"fake_local"}
            ]});
            (graph, selection)
        }

        fn assert_provider_scope(source: &operations::CatalogueSourceBindings) {
            let census = calls(source);
            let accepted = checked_catalogue_forwarders(source, &census).unwrap();
            assert_eq!(source.functions.len(), 2);
            let [provider] = source.generated.as_slice() else {
                panic!("one retained generated provider");
            };
            let expected_cfg: syn::Attribute = syn::parse_quote! {
                #[cfg(any(not(target_arch = "wasm32"), feature = "schema-artifact-staging"))]
            };
            assert_eq!(provider.attrs.len(), 2);
            assert_eq!(tokens(&provider.attrs[0]), tokens(&expected_cfg));
            let mut missing_cfg = source.clone();
            missing_cfg.generated[0].attrs.remove(0);
            let mut wrong_feature = source.clone();
            wrong_feature.generated[0].attrs[0] = syn::parse_quote! {
                #[cfg(any(not(target_arch = "wasm32"), feature = "fake-staging"))]
            };
            for candidate in [missing_cfg, wrong_feature] {
                assert_eq!(candidate.functions, source.functions);
                assert_eq!(calls(&candidate), census);
                assert_ne!(candidate.generated, source.generated);
                assert_eq!(
                    checked_catalogue_forwarders(&candidate, &census).map(|_| ()),
                    Err(Refusal::MissingComponentStoragePremise)
                );
            }
            assert_eq!(checked_catalogue_forwarders(source, &census), Ok(accepted));
        }

        #[test]
        fn catalogue_forwarders_require_original_borrowed_bodies_and_generated_provider() {
            let source = forwarding();
            let selected = checked_catalogue_forwarders(&source, &calls(&source)).unwrap();
            assert_eq!(
                selected
                    .calls
                    .iter()
                    .map(|call| (
                        call.function.as_str(),
                        call.ordinal,
                        call.callee.as_str(),
                        call.receiver.as_deref(),
                    ))
                    .collect::<Vec<_>>(),
                [
                    ("native_owner", 0, "generated :: native_owner", None),
                    ("native_required", 0, "generated :: native_required", None),
                ]
            );
            assert_eq!(selected.calls[0].arguments, ["name"]);
            assert_eq!(selected.calls[1].arguments, ["name"]);
            assert_provider_scope(&source);

            let mut hidden_allocation = source.clone();
            *hidden_allocation.functions[0].block = syn::parse_quote!({
                let _owned = name.to_owned();
                generated::native_owner(name)
            });
            let mut wrong_callee = source.clone();
            *wrong_callee.functions[0].block =
                syn::parse_quote!({ generated::native_required(name) });
            let mut wrong_argument = source.clone();
            *wrong_argument.functions[0].block =
                syn::parse_quote!({ generated::native_owner("fake_other") });
            let mut unreachable = source.clone();
            *unreachable.functions[0].block = syn::parse_quote!({
                if false {
                    generated::native_owner(name);
                }
                None
            });
            let mut wrong_return = source.clone();
            wrong_return.functions[0].sig.output = syn::parse_quote!(-> Option<String>);
            let mut wrong_module = source.clone();
            let wrong_include: syn::ItemMod = syn::parse_quote! {
                mod generated { include!(concat!(env!("OUT_DIR"), "/fake-other.rs")); }
            };
            wrong_module.generated[0].content = wrong_include.content;
            let mut shadow_provider = source.clone();
            let shadow_module: syn::ItemMod = syn::parse_quote! {
                mod generated {
                    fn native_owner(_: &str) -> Option<&'static str> { Some("fake_owner") }
                }
            };
            shadow_provider.generated[0].content = shadow_module.content;
            let mut duplicate = source.clone();
            duplicate.functions.push(source.functions[0].clone());
            let mut missing = source.clone();
            missing.functions.pop();
            for candidate in [
                hidden_allocation,
                wrong_callee,
                wrong_argument,
                unreachable,
                wrong_return,
                wrong_module,
                shadow_provider,
                duplicate,
                missing,
            ] {
                // Recompute the candidate census: these controls must refuse the
                // body/provider, not merely an out-of-date call-row projection.
                assert_eq!(
                    checked_catalogue_forwarders(&candidate, &calls(&candidate)).map(|_| ()),
                    Err(Refusal::MissingComponentStoragePremise)
                );
            }
        }

        #[test]
        fn catalogue_forwarders_reject_changed_or_missing_original_call_rows() {
            let source = forwarding();
            let mut changed = calls(&source);
            changed.get_mut("native_owner").unwrap()[0].ordinal = 1;
            assert_eq!(
                checked_catalogue_forwarders(&source, &changed).map(|_| ()),
                Err(Refusal::MissingComponentStoragePremise)
            );
            changed = calls(&source);
            changed.remove("native_required");
            assert_eq!(
                checked_catalogue_forwarders(&source, &changed).map(|_| ()),
                Err(Refusal::MissingComponentStoragePremise)
            );
        }

        #[test]
        fn catalogue_ci_projection_keeps_aliases_and_schema_free_dispositions_separate() {
            let (graph, selection) = rows();
            assert_eq!(
                checked_catalogue_edges(&graph, &selection, &census()),
                Ok(CatalogueSelectionStorage {
                    public_owners: BTreeMap::from([
                        ("fake_base".into(), "fake_owner".into()),
                        ("fake_alias".into(), "fake_owner".into()),
                    ]),
                    required_names: BTreeSet::from(["fake_alias".into()]),
                })
            );
            for (pointer, value) in [
                ("/auxiliary/status", json!("Absent")),
                (
                    "/auxiliary/dispatch_edges/0/ownership",
                    json!("callee-owned"),
                ),
                (
                    "/auxiliary/dispatch_edges/0/owner",
                    json!("fake_other_owner"),
                ),
                ("/auxiliary/dispatch_edges/0/member", json!("fake_local")),
                ("/auxiliary/dispatch_edges/1/role", json!("fake_other_role")),
                ("/auxiliary/dispatch_edges/2/ownership", json!("unknown")),
                ("/auxiliary/dispatch_edges/2/member", json!("fake_unknown")),
                (
                    "/auxiliary/dispatch_edges/2/policy_correspondence",
                    json!("unknown"),
                ),
            ] {
                let mut candidate = graph.clone();
                *candidate.pointer_mut(pointer).unwrap() = value;
                assert_eq!(
                    checked_catalogue_edges(&candidate, &selection, &census()),
                    Err(Refusal::MissingComponentStoragePremise)
                );
            }
            let mut duplicate_owner = graph.clone();
            let owner = duplicate_owner["auxiliary"]["dispatch_edges"][0].clone();
            duplicate_owner["auxiliary"]["dispatch_edges"]
                .as_array_mut()
                .unwrap()
                .push(owner);
            let mut duplicate_required = graph.clone();
            let required = duplicate_required["auxiliary"]["dispatch_edges"][2].clone();
            duplicate_required["auxiliary"]["dispatch_edges"]
                .as_array_mut()
                .unwrap()
                .push(required);
            let mut missing_owner = graph.clone();
            missing_owner["auxiliary"]["dispatch_edges"]
                .as_array_mut()
                .unwrap()
                .remove(0);
            for candidate in [duplicate_owner, duplicate_required, missing_owner] {
                assert_eq!(
                    checked_catalogue_edges(&candidate, &selection, &census()),
                    Err(Refusal::MissingComponentStoragePremise)
                );
            }
        }

        #[test]
        fn catalogue_generated_ast_selection_requires_both_unique_original_functions() {
            let source = forwarding();
            let original = source
                .functions
                .iter()
                .map(|function| syn::Item::Fn((**function).clone()))
                .collect::<Vec<_>>();
            let selected = captured_catalogue_functions(&original).unwrap();
            assert_eq!(selected.as_slice(), source.functions.as_slice());
            let mut duplicate = original.clone();
            duplicate.push(original[0].clone());
            for candidate in [&original[..1], duplicate.as_slice()] {
                assert_eq!(
                    captured_catalogue_functions(candidate).map(|_| ()),
                    Err(Refusal::MissingComponentStoragePremise)
                );
            }
        }

        pub(super) fn assert_actual_catalogue_storage_source(
            result: &Result<CatalogueStorageSource, Refusal>,
            census: &PublicNameCensus,
        ) {
            let source = result
                .as_ref()
                .expect("actual sealed C/I catalogue storage join");
            let bindings = operations::CatalogueSourceBindings {
                functions: source.forwarding.functions.to_vec(),
                generated: vec![source.forwarding.generated.clone()],
            };
            assert_provider_scope(&bindings);
            assert_eq!(
                source
                    .forwarding
                    .calls
                    .iter()
                    .map(|call| (
                        call.function.as_str(),
                        call.ordinal,
                        call.callee.as_str(),
                        call.receiver.as_deref(),
                    ))
                    .collect::<Vec<_>>(),
                [
                    ("native_owner", 0, "generated :: native_owner", None),
                    ("native_required", 0, "generated :: native_required", None),
                ]
            );
            assert_eq!(
                source
                    .generated
                    .iter()
                    .map(|function| function.sig.ident.to_string())
                    .collect::<Vec<_>>(),
                ["native_owner", "native_required"]
            );
            let expected = census
                .names
                .iter()
                .filter_map(|public| {
                    if let Disposition::SchemaOwner(owner) = &public.disposition {
                        Some((public.name.clone(), owner.clone()))
                    } else {
                        None
                    }
                })
                .collect::<BTreeMap<_, _>>();
            assert!(!expected.is_empty());
            assert_eq!(source.selection.public_owners, expected);
            assert!(source.inline_sizes_unavailable);
        }
    }

    fn assert_current_scalar_sites(
        sites: &Result<Vec<work::ScalarSourceDisposition>, work::ScalarRefusal>,
        scalar_counter_prefix_upper: Option<u64>,
    ) {
        assert_eq!(sites, &Ok(expected_current_scalar_sites()));
        assert_eq!(
            scalar_counter_prefix_upper,
            Some(458_741),
            "actual observation must retain the conditional per-serialization Counter prefix byte ceiling independently of attempts",
        );
    }

    fn expected_current_scalar_sites() -> Vec<work::ScalarSourceDisposition> {
        use crate::schema_validation::operations::source_syntax::OriginalCall;
        use work::ScalarSourceDisposition::{NullBoolNumber, PrecheckedStringOrKey};

        vec![
            PrecheckedStringOrKey(OriginalCall {
                function: "Input::InputMeasurement::charge_string".to_owned(),
                ordinal: 3,
                expression: "serialized_json_bytes (text)".to_owned(),
                callee: "serialized_json_bytes".to_owned(),
                receiver: None,
                arguments: vec!["text".to_owned()],
            }),
            NullBoolNumber(OriginalCall {
                function: "Input::InputMeasurement::visit".to_owned(),
                ordinal: 14,
                expression: "serialized_json_bytes (value)".to_owned(),
                callee: "serialized_json_bytes".to_owned(),
                receiver: None,
                arguments: vec!["value".to_owned()],
            }),
        ]
    }

    fn expected_validation_forwarding() -> operations::source_syntax::OriginalCall {
        operations::source_syntax::OriginalCall {
            function: "validate_native".to_owned(),
            ordinal: 0,
            expression: "generated :: validate_native (owner , value)".to_owned(),
            callee: "generated :: validate_native".to_owned(),
            receiver: None,
            arguments: vec!["owner".to_owned(), "value".to_owned()],
        }
    }

    fn assert_seed_entry_population(inspection: &ReportInspection) {
        assert_eq!(inspection.numeric.seed_entries_per_cache(), Some(2));
        let generated_cache_constructions_upper = inspection
            .histories
            .declarations
            .iter()
            .flat_map(|row| &row.programs)
            .map(|program| program.cache_constructions_upper)
            .sum::<u64>();
        let hostname_cache_constructions_upper = inspection
            .histories
            .declarations
            .iter()
            .map(|row| row.hostname_callbacks_upper)
            .sum::<u64>();
        let cache_constructions_upper = generated_cache_constructions_upper
            .checked_add(hostname_cache_constructions_upper)
            .expect("source-bounded cache construction total fits u64");
        let seed_entries_upper = cache_constructions_upper
            .checked_mul(2)
            .expect("reviewed seed multiplicity fits source-bounded total");
        assert_eq!(
            inspection
                .seed_entries
                .as_ref()
                .map(work::SeedEntryPopulation::counts),
            Ok((
                generated_cache_constructions_upper,
                hostname_cache_constructions_upper,
                cache_constructions_upper,
                2,
                seed_entries_upper,
            ))
        );
        let storage_result = &inspection.derivations.storage_work_join;
        assert!(storage_result.is_ok(), "actual source storage/work join");
        let Ok(storage_join) = storage_result else {
            return;
        };
        let work_counts = match &inspection.seed_entries {
            Ok(population) => population.counts(),
            Err(error) => panic!("actual Work-owned entropy population: {error:?}"),
        };
        assert_storage_entropy_population(inspection, work_counts);
        assert_structural_stack_source(inspection);
        assert_storage_completion_refusals(inspection);
        assert_storage_completion_status(inspection);
        assert_storage_entropy_count_mutations(storage_join, work_counts);
        assert_storage_entropy_owner_mutations(storage_join, work_counts);
        assert_storage_entropy_overflow_mutations(storage_join, work_counts);
    }

    fn assert_storage_entropy_population(
        inspection: &ReportInspection,
        work_counts: (u64, u64, u64, u64, u64),
    ) {
        assert_eq!(
            inspection
                .derivations
                .storage_entropy_population
                .as_ref()
                .map(|population| population.counts()),
            Ok(work_counts)
        );
    }

    fn assert_generated_source_path_refusals(
        composition: &super::StructuralStackSourceComposition,
        generated_storage: &[super::GeneratedStorageSchedule],
        histories: &work::SourceHistories,
    ) {
        let mut changed_1 = composition.clone();
        changed_1.owners.remove(0);
        assert_eq!(
            super::check_structural_stack_source_composition(&changed_1),
            Err(super::Refusal::IncompleteSource),
            "a missing generated owner cannot borrow the complete dispatch roster"
        );

        let mut changed_2 = composition.clone();
        changed_2.owners[0].source_dependency_boundaries.pop();
        assert_eq!(
            super::check_source_generated_stack_rosters(&changed_2, generated_storage, histories),
            Err(super::Refusal::IncompleteSource),
            "a missing generated dependency boundary cannot borrow its source roster"
        );

        let mut changed_3 = composition.clone();
        changed_3.owners[0].generated_active_paths.pop();
        assert_eq!(
            super::check_source_generated_stack_rosters(&changed_3, generated_storage, histories),
            Err(super::Refusal::IncompleteSource),
            "a missing generated active path cannot disappear from source composition"
        );

        let mut changed_4 = composition.clone();
        changed_4.owners[0].composed_paths.pop();
        assert_eq!(
            super::check_source_generated_stack_rosters(&changed_4, generated_storage, histories),
            Err(super::Refusal::IncompleteSource),
            "a generated path must retain its coordinator and dispatcher prefix"
        );

        let mut changed_5 = composition.clone();
        let Some(budget_path) = changed_5
            .owners
            .iter_mut()
            .find_map(|owner| owner.composed_paths.first_mut())
        else {
            panic!("generated paths retain the full validation callback chain");
        };
        budget_path.budget_validation_call.callee.push_str("_drift");
        assert_eq!(
            super::check_source_generated_stack_rosters(&changed_5, generated_storage, histories),
            Err(super::Refusal::IncompleteSource),
            "a generated path must retain the exact budget-to-callback edge"
        );

        let mut changed_6 = composition.clone();
        let Some(caller_path) = changed_6
            .owners
            .iter_mut()
            .find_map(|owner| owner.composed_paths.first_mut())
        else {
            panic!("generated paths retain their exchange caller entry");
        };
        caller_path.caller_admission_call.callee.push_str("_drift");
        assert_eq!(
            super::check_source_generated_stack_rosters(&changed_6, generated_storage, histories),
            Err(super::Refusal::IncompleteSource),
            "a generated path must retain its exact exchange caller entry"
        );
    }

    fn assert_generated_dispatch_roster_refusals(
        composition: &super::StructuralStackSourceComposition,
        generated_storage: &[super::GeneratedStorageSchedule],
        histories: &work::SourceHistories,
    ) {
        let Some(owner_index) = composition
            .owners
            .iter()
            .position(|owner| !owner.generated_call_edges.is_empty())
        else {
            panic!("generated validation functions retain internal call edges");
        };
        let mut changed_7 = composition.clone();
        changed_7.owners[owner_index].generated_call_edges.pop();
        assert_eq!(
            super::check_source_generated_stack_rosters(&changed_7, generated_storage, histories),
            Err(super::Refusal::IncompleteSource),
            "a missing generated call edge cannot disappear from source composition"
        );

        let mut changed_8 = composition.clone();
        changed_8.owners[0].dispatch_root_calls[1]
            .callee
            .push_str("_drift");
        assert_eq!(
            super::check_source_generated_stack_rosters(&changed_8, generated_storage, histories),
            Err(super::Refusal::IncompleteSource),
            "a dispatcher callback cannot point at a different generated entry"
        );
    }

    fn assert_coordinator_call_identity_refusals(
        composition: &super::StructuralStackSourceComposition,
    ) {
        let mut changed_9 = composition.clone();
        changed_9.coordinator_calls.pop();
        assert_eq!(
            super::check_structural_stack_source_composition(&changed_9),
            Err(super::Refusal::IncompleteSource),
            "a missing coordinator function refuses the source handoff"
        );

        let mut changed_10 = composition.clone();
        changed_10
            .coordinator_dispatch_call
            .callee
            .push_str("_drift");
        assert_eq!(
            super::check_structural_stack_source_composition(&changed_10),
            Err(super::Refusal::IncompleteSource),
            "the callback-to-dispatch edge must match the coordinator source census"
        );

        let mut changed_11 = composition.clone();
        changed_11.coordinator_input_call.callee.push_str("_drift");
        assert_eq!(
            super::check_structural_stack_source_composition(&changed_11),
            Err(super::Refusal::IncompleteSource),
            "the input-measurement edge must match the coordinator source census"
        );

        let mut renamed_input_measurement_call = composition.clone();
        let Some((_, renamed_calls)) = renamed_input_measurement_call
            .coordinator_calls
            .iter_mut()
            .find(|(function, calls)| {
                function == "Native::validate_native_parameters"
                    && calls
                        .iter()
                        .any(|call| call.callee == "measure_schema_input")
            })
        else {
            panic!("the coordinator census contains the input-measurement edge");
        };
        let Some(measurement_call) = renamed_calls
            .iter_mut()
            .find(|call| call.callee == "measure_schema_input")
        else {
            panic!("the selected source row has the input-measurement edge");
        };
        measurement_call.callee.push_str("_drift");
        assert_eq!(
            super::check_structural_stack_source_composition(&renamed_input_measurement_call),
            Err(super::Refusal::IncompleteSource),
            "a renamed input-measurement source call refuses composition"
        );

        let mut duplicate_input_measurement_call = composition.clone();
        let Some((_, duplicate_calls)) = duplicate_input_measurement_call
            .coordinator_calls
            .iter_mut()
            .find(|(function, calls)| {
                function == "Native::validate_native_parameters"
                    && calls
                        .iter()
                        .any(|call| call.callee == "measure_schema_input")
            })
        else {
            panic!("the coordinator census contains the input-measurement edge");
        };
        let Some(mut duplicate_measurement_call) = duplicate_calls
            .iter()
            .find(|call| call.callee == "measure_schema_input")
            .cloned()
        else {
            panic!("the selected source row has the input-measurement edge");
        };
        duplicate_measurement_call.ordinal = duplicate_calls.len();
        duplicate_calls.push(duplicate_measurement_call);
        assert_eq!(
            super::check_structural_stack_source_composition(&duplicate_input_measurement_call),
            Err(super::Refusal::IncompleteSource),
            "duplicate input-measurement source calls refuse composition"
        );
    }

    fn assert_budget_validation_call_refusals(
        composition: &super::StructuralStackSourceComposition,
    ) {
        let mut changed_budget_receiver = composition.clone();
        changed_budget_receiver.coordinator_budget_call.receiver = Some("other_budget".to_owned());
        assert_eq!(
            super::check_structural_stack_source_composition(&changed_budget_receiver),
            Err(super::Refusal::IncompleteSource),
            "the budget invocation must retain its source receiver"
        );

        let mut duplicate_budget_validation_call = composition.clone();
        let Some((_, validation_calls)) = duplicate_budget_validation_call
            .coordinator_calls
            .iter_mut()
            .find(|(function, calls)| {
                function.as_str() == "Budget::SchemaWorkBudget::evaluate"
                    && calls.iter().any(|call| call.callee == "validate")
            })
        else {
            panic!("the budget census contains its validation callback call");
        };
        let Some(mut duplicate_validation_call) = validation_calls
            .iter()
            .find(|call| call.callee == "validate")
            .cloned()
        else {
            panic!("the selected budget source row has its callback call");
        };
        duplicate_validation_call.ordinal = validation_calls.len();
        validation_calls.push(duplicate_validation_call);
        assert_eq!(
            super::check_structural_stack_source_composition(&duplicate_budget_validation_call),
            Err(super::Refusal::IncompleteSource),
            "duplicate budget callback calls refuse composition"
        );
    }

    fn assert_coordinator_path_refusals(composition: &super::StructuralStackSourceComposition) {
        let mut missing_coordinator_active_path = composition.clone();
        missing_coordinator_active_path
            .coordinator_stack
            .active_paths
            .pop();
        assert_eq!(
            super::check_structural_stack_source_composition(&missing_coordinator_active_path),
            Err(super::Refusal::IncompleteSource),
            "a missing coordinator active path refuses the stack composition"
        );

        let mut coordinator_target_bytes_claimed_available = composition.clone();
        coordinator_target_bytes_claimed_available
            .coordinator_stack
            .target_frames_unavailable = false;
        assert_eq!(
            super::check_structural_stack_source_composition(
                &coordinator_target_bytes_claimed_available
            ),
            Err(super::Refusal::IncompleteSource),
            "source frame identities do not stand in for target frame bytes"
        );

        let mut missing_coordinator_early_return = composition.clone();
        missing_coordinator_early_return
            .coordinator_stack
            .early_returns
            .pop();
        assert_eq!(
            super::check_structural_stack_source_composition(&missing_coordinator_early_return),
            Err(super::Refusal::IncompleteSource),
            "a missing coordinator refusal branch cannot disappear"
        );

        let mut missing_caller_admission_calls = composition.clone();
        missing_caller_admission_calls
            .caller_admission_calls
            .clear();
        assert_eq!(
            super::check_structural_stack_source_composition(&missing_caller_admission_calls),
            Err(super::Refusal::IncompleteSource),
            "the exchange caller must reach the coordinator before its active paths"
        );

        let mut changed_20 = composition.clone();
        let Some((_, admission_call)) = changed_20.caller_admission_calls.first_mut() else {
            panic!("the original caller contains a schema admission call");
        };
        admission_call.callee = "other_admission".to_owned();
        assert_eq!(
            super::check_structural_stack_source_composition(&changed_20),
            Err(super::Refusal::IncompleteSource),
            "the caller edge must retain the schema admission callee"
        );

        let mut missing_validation_callback_root = composition.clone();
        missing_validation_callback_root
            .validation_callback_roots
            .pop();
        assert_eq!(
            super::check_structural_stack_source_composition(&missing_validation_callback_root),
            Err(super::Refusal::IncompleteSource),
            "every admitted generated validation root must remain under the callback"
        );

        let mut changed_22 = composition.clone();
        let Some((_, coordinator_calls)) = changed_22
            .coordinator_calls
            .iter_mut()
            .find(|(_, calls)| !calls.is_empty())
        else {
            panic!("the source coordinator includes call sites");
        };
        coordinator_calls[0].function.push_str("_drift");
        assert_eq!(
            super::check_structural_stack_source_composition(&changed_22),
            Err(super::Refusal::IncompleteSource),
            "coordinator call identity remains bound to its owning function"
        );
    }

    fn assert_generated_root_refusals(composition: &super::StructuralStackSourceComposition) {
        let mut changed_generated_owner_marker = composition.clone();
        changed_generated_owner_marker.owners[0]
            .marker
            .push_str("_drift");
        assert_eq!(
            super::check_structural_stack_source_composition(&changed_generated_owner_marker),
            Err(super::Refusal::IncompleteSource),
            "a mismatched owner/marker cannot reuse another dispatch's roots"
        );

        let mut missing_generated_function_root = composition.clone();
        missing_generated_function_root.owners[0]
            .generated_roots
            .pop();
        assert_eq!(
            super::check_structural_stack_source_composition(&missing_generated_function_root),
            Err(super::Refusal::IncompleteSource),
            "generated function roots remain bound to the owner schedule"
        );

        let mut swapped_dispatch_roots = composition.clone();
        swapped_dispatch_roots.owners[0].dispatch_roots.swap(0, 1);
        assert_eq!(
            super::check_structural_stack_source_composition(&swapped_dispatch_roots),
            Err(super::Refusal::IncompleteSource),
            "dispatch roots remain bound to the generated owner roots"
        );

        let mut generated_target_bytes_claimed_available = composition.clone();
        generated_target_bytes_claimed_available.owners[0].target_frames_unavailable = false;
        assert_eq!(
            super::check_structural_stack_source_composition(
                &generated_target_bytes_claimed_available
            ),
            Err(super::Refusal::IncompleteSource),
            "source frames cannot be misreported as target-byte evidence"
        );
    }

    fn assert_input_dependency_stack_refusals(
        composition: &super::StructuralStackSourceComposition,
    ) {
        let mut missing_input_function_frame = composition.clone();
        missing_input_function_frame.input_function_frames.pop();
        assert_eq!(
            super::check_structural_stack_source_composition(&missing_input_function_frame),
            Err(super::Refusal::IncompleteSource),
            "a missing input function refuses the source composition"
        );

        let mut missing_input_dependency_slot = composition.clone();
        missing_input_dependency_slot
            .input_dependency_stack_slots
            .pop();
        assert_eq!(
            super::check_structural_stack_source_composition(&missing_input_dependency_slot),
            Err(super::Refusal::IncompleteSource),
            "a missing input dependency slot refuses the source composition"
        );

        let mut duplicate_input_dependency_slot = composition.clone();
        let Some(duplicate_slot) = duplicate_input_dependency_slot
            .input_dependency_stack_slots
            .first()
            .cloned()
        else {
            panic!("the input stack has a dependency slot");
        };
        duplicate_input_dependency_slot
            .input_dependency_stack_slots
            .push(duplicate_slot);
        duplicate_input_dependency_slot
            .input_dependency_stack_slots
            .sort();
        assert_eq!(
            super::check_structural_stack_source_composition(&duplicate_input_dependency_slot),
            Err(super::Refusal::IncompleteSource),
            "a duplicate input dependency slot refuses the source composition"
        );

        let mut changed_30 = composition.clone();
        let Some(changed_slot) = changed_30.input_dependency_stack_slots.first_mut() else {
            panic!("the input stack has a dependency slot");
        };
        changed_slot.operation = "";
        assert_eq!(
            super::check_structural_stack_source_composition(&changed_30),
            Err(super::Refusal::IncompleteSource),
            "an unnamed input dependency operation refuses the source composition"
        );

        let mut changed_input_root_frame = composition.clone();
        let Some(root) = changed_input_root_frame.input_function_frames.first_mut() else {
            panic!("the input stack contains its root frame");
        };
        *root = "visit";
        assert_eq!(
            super::check_structural_stack_source_composition(&changed_input_root_frame),
            Err(super::Refusal::IncompleteSource),
            "the coordinator measure call remains bound to the input stack root"
        );
        for prefix in [vec![], vec!["SchemaWorkBudget::evaluate"]] {
            let mut changed_prefix = composition.clone();
            changed_prefix.input_coordinator_frames = prefix;
            assert_eq!(
                super::check_structural_stack_source_composition(&changed_prefix),
                Err(super::Refusal::IncompleteSource),
                "the input formula retains its actual active coordinator prefix"
            );
        }
    }

    fn assert_caller_source_refusals(
        composition: &super::StructuralStackSourceComposition,
        caller_data: &work::CallerInspection,
    ) {
        let mut missing_caller_contract = composition.clone();
        missing_caller_contract.caller_contract_present = false;
        assert_eq!(
            super::check_structural_stack_source_composition(&missing_caller_contract),
            Err(super::Refusal::IncompleteSource),
            "missing exchange-caller source cannot be represented as an empty stack"
        );

        let mut missing_caller_function = composition.clone();
        missing_caller_function.caller_functions.pop();
        assert_eq!(
            super::check_exchange_caller_source(&missing_caller_function, caller_data),
            Err(super::Refusal::IncompleteSource),
            "a missing exchange-caller function cannot be omitted from the stack census"
        );
    }

    fn assert_structural_stack_source(inspection: &ReportInspection) {
        assert_complete_symbolic_stack(inspection);
        let composition = match &inspection.derivations.partial_structural_stack_source {
            Ok(composition) => composition,
            Err(error) => panic!("actual structural-stack source join: {error:?}"),
        };
        assert_eq!(
            super::check_structural_stack_source_composition(composition),
            Ok(())
        );
        let exchange_caller = match &inspection.caller {
            Ok(caller) => caller,
            Err(error) => panic!("actual exchange caller inspection: {error:?}"),
        };
        assert_eq!(
            super::check_exchange_caller_source(composition, exchange_caller),
            Ok(())
        );
        assert_eq!(
            super::check_source_generated_stack_rosters(
                composition,
                &inspection.derivations.generated_storage,
                &inspection.histories,
            ),
            Ok(())
        );
        assert_structural_stack_facts(composition, &inspection.derivations.generated_storage);
        assert_generated_cleanup_stack_facts(
            composition,
            &inspection.derivations.generated_storage,
            &inspection.histories,
        );
        assert_structural_stack_refusal_controls(
            composition,
            &inspection.derivations.generated_storage,
            exchange_caller,
            &inspection.histories,
        );
    }

    fn assert_complete_symbolic_stack(inspection: &ReportInspection) {
        let result = &inspection.derivations.complete_structural_stack_source;
        let closed = result
            .as_ref()
            .expect("actual source stack formula and all cleanup phases");
        assert_rejected_imp_stack_cap(inspection, closed);
        assert_admission_stack_receipt(&closed.source);
        assert_eq!(
            super::structural_stack_result(result),
            super::DerivationResult::Complete
        );
        assert_eq!(
            inspection.derivations.structural_stack,
            super::DerivationResult::Complete
        );
        assert_eq!(
            super::compose_complete_stack_expression(&closed.source),
            Ok(closed.expression.clone())
        );
        assert_eq!(
            closed.source.nominal.last_release,
            type_support::LastRelease::Unresolved
        );
        assert_eq!(closed.source.caller_nominal.paths.len(), 5);
        let phases = closed
            .source
            .caller_nominal
            .paths
            .iter()
            .map(|path| path.phase)
            .collect::<Vec<_>>();
        assert_eq!(
            phases,
            [
                "rejected impression cleanup",
                "report transfer",
                "report cleanup",
                "unavailable transfer",
                "unavailable report cleanup",
            ]
        );
        assert_eq!(
            closed.source.caller_nominal.request.canonical,
            "auctioneer_openrtb::types::bid_request::BidRequest"
        );
        assert_eq!(
            closed.source.caller_nominal.report.canonical,
            "auctioneer_exchange::response::ErrorEntry"
        );
        assert_complete_stack_expression_targets(&closed.expression);
        assert_dispatcher_literal_stack_slot(&closed.source);
        assert_coordinator_stack_census_controls(&closed.source);
        assert_nominal_stack_literal_controls(&closed.source.nominal);
        assert_complete_stack_phase_refusals(&closed.source);
        assert_complete_stack_join_refusals(&closed.source);
    }

    fn assert_rejected_imp_stack_cap(
        inspection: &ReportInspection,
        closed: &super::StructuralStackSourceClosure,
    ) {
        let retained = closed
            .post_scrub_imp_cap
            .as_ref()
            .expect("paired Imp-only post-helper source receipt");
        assert_eq!(
            super::check_rejected_imp_stack_cap(&closed.source, retained),
            Ok(())
        );
        let caller = inspection.caller.as_ref().unwrap();
        assert_eq!(
            caller.imp_preservation_source(&closed.source.admission.source.caller),
            Ok(retained.preservation.clone())
        );
        assert_eq!(retained.request.name, "BidRequest");
        assert_eq!(retained.impression.name, "Imp");
        assert_eq!(retained.cleanup.phase, "rejected impression cleanup");
        assert_eq!(retained.cleanup.owner, retained.impression);
        assert_eq!(
            retained.cleanup.requirement.exits,
            ["normal", "returned_error", "unwind"]
        );
        assert_eq!(retained.cleanup.requirement.target_bytes, None);
        assert_eq!(retained.cleanup.requirement.target_binding, None);
        assert_rejected_imp_cap_refusals(&closed.source, retained);
    }

    fn assert_rejected_imp_cap_refusals(
        source: &super::StructuralStackSourceOperands,
        retained: &super::RejectedImpStackCap,
    ) {
        let mut wrong_cap = retained.clone();
        let nodes = wrong_cap.caps.nodes.clone();
        wrong_cap.caps.nodes = work::CapExpression::Add(Box::new(nodes.clone()), Box::new(nodes));
        assert_eq!(
            super::check_rejected_imp_stack_cap(source, &wrong_cap),
            Err(Refusal::PostScrubImpressionCap)
        );

        let mut wrong_owner = retained.clone();
        wrong_owner.impression = source.caller_nominal.report.root.clone();
        assert_eq!(
            super::check_rejected_imp_stack_cap(source, &wrong_owner),
            Err(Refusal::PostScrubImpressionCap)
        );

        let mut missing_handoff = retained.clone();
        assert!(!missing_handoff.handoffs.is_empty());
        missing_handoff.handoffs.pop();
        assert_eq!(
            super::check_rejected_imp_stack_cap(source, &missing_handoff),
            Err(Refusal::PostScrubImpressionCap)
        );

        for exit in ["normal", "returned_error", "unwind"] {
            let mut wrong_cleanup = retained.clone();
            assert_eq!(
                wrong_cleanup.cleanup.requirement.exits,
                ["normal", "returned_error", "unwind"]
            );
            wrong_cleanup
                .cleanup
                .requirement
                .exits
                .retain(|candidate| *candidate != exit);
            assert_eq!(
                super::check_rejected_imp_stack_cap(source, &wrong_cleanup),
                Err(Refusal::PostScrubImpressionCap)
            );
        }

        let mut drifted_admission = source.clone();
        let original = drifted_admission
            .admission
            .source
            .caller
            .imp_mutation_calls
            .first_mut()
            .unwrap();
        original.expression.push_str("_drift");
        assert_eq!(
            super::check_rejected_imp_stack_cap(&drifted_admission, retained),
            Err(Refusal::IncompleteSource)
        );
    }

    fn assert_admission_stack_receipt(source: &super::StructuralStackSourceOperands) {
        let data = &source.admission;
        assert_eq!(
            super::check_admission_stack(data, &source.caller_nominal, &source.nominal),
            Ok(())
        );
        assert_eq!(
            data.source
                .native
                .iter()
                .map(|native| native.function.sig.ident.to_string())
                .collect::<Vec<_>>(),
            [
                "native_schema_required",
                "native_schema_available",
                "validate_native_parameters",
            ]
        );
        assert_eq!(
            data.before
                .iter()
                .map(|(operand, callee)| (operand.callee.as_str(), callee.callee.as_str()))
                .collect::<Vec<_>>(),
            [
                ("as_str", "native_schema_required"),
                ("as_str", "native_schema_available"),
                ("entry", "or_default"),
                ("clone", "entry"),
                ("as_str", "validate_native_parameters"),
                ("super :: staging :: native_owner", "is_some"),
                ("super :: staging :: native_owner", "ok_or"),
            ]
        );
        for phase in [
            "borrowed bidder accessor",
            "reporting key clone",
            "reporting map entry",
            "reporting vector default",
            "borrowed admission accessor",
            "catalogue literal lookup",
            "catalogue returned adapter",
        ] {
            let paths = data
                .paths
                .iter()
                .filter(|path| path.phase == phase)
                .collect::<Vec<_>>();
            assert!(!paths.is_empty(), "source setup phase: {phase}");
            for path in paths {
                assert_complete_stack_expression_targets(&path.expression);
                assert_eq!(
                    data.paths
                        .iter()
                        .filter(|candidate| candidate.phase == phase
                            && candidate.at == path.at
                            && candidate.entry == path.entry)
                        .map(|candidate| candidate.exit)
                        .collect::<Vec<_>>(),
                    ["normal", "returned_error", "unwind"]
                );
            }
        }
        assert!(!data.source.caller.unexpanded_imp_mutations.is_empty());
        assert_admission_stack_refusals(source);
    }

    fn assert_admission_stack_refusals(source: &super::StructuralStackSourceOperands) {
        for exit in ["normal", "returned_error", "unwind"] {
            let mut changed = source.admission.clone();
            let position = changed
                .paths
                .iter()
                .position(|path| path.phase == "catalogue literal lookup" && path.exit == exit)
                .expect("each source lookup exit exists before removal");
            changed.paths.remove(position);
            assert_eq!(
                super::check_admission_stack(&changed, &source.caller_nominal, &source.nominal,),
                Err(Refusal::IncompleteSource)
            );
        }
        let mut changed = source.admission.clone();
        assert!(!changed.before.is_empty());
        changed.before.pop();
        assert_eq!(
            super::check_admission_stack(&changed, &source.caller_nominal, &source.nominal,),
            Err(Refusal::IncompleteSource)
        );
        let mut changed_call = source.admission.clone();
        let call = changed_call.source.caller.calls.first_mut().unwrap();
        assert_eq!(call.callee, "native_schema_required");
        assert!(!call.arguments.is_empty());
        call.arguments.clear();
        assert_eq!(
            super::check_admission_stack(&changed_call, &source.caller_nominal, &source.nominal,),
            Err(Refusal::IncompleteSource)
        );
        let mut missing_phase = source.clone();
        assert!(!missing_phase.formats.is_empty());
        missing_phase.formats.pop();
        assert_eq!(
            super::check_complete_format_stack_roster(&missing_phase),
            Err(Refusal::IncompleteSource)
        );
    }

    fn assert_complete_stack_expression_targets(expression: &super::StructuralStackExpression) {
        use super::{StructuralStackDependency, StructuralStackExpression};

        let mut pending = vec![expression];
        while let Some(term) = pending.pop() {
            match term {
                StructuralStackExpression::Sum(children) => pending.extend(children),
                StructuralStackExpression::Frame(slot) => {
                    assert_eq!(slot.target_bytes, None);
                    assert_eq!(slot.target_binding, None);
                }
                StructuralStackExpression::CallerCleanup { source, body, .. } => {
                    assert_eq!(source.exits, ["normal", "returned_error", "unwind"]);
                    assert_eq!(source.target_bytes, None);
                    assert_eq!(source.target_binding, None);
                    pending.extend(body);
                }
                StructuralStackExpression::Input(formula) => {
                    assert_eq!(formula.root_function(), Some("measure_schema_input"));
                }
                StructuralStackExpression::Dependency { source, children } => {
                    pending.extend(children);
                    match source.as_ref() {
                        StructuralStackDependency::Admission(slot) => {
                            assert_eq!(slot.exits, ["normal", "returned_error", "unwind"]);
                            assert_eq!(slot.target_bytes, None);
                            assert_eq!(slot.target_binding, None);
                        }
                        StructuralStackDependency::Nominal { slot, .. } => {
                            assert_eq!(slot.exits, ["normal", "returned_error", "unwind"]);
                            assert_eq!(slot.target_bytes, None);
                            assert_eq!(slot.target_binding, None);
                        }
                        StructuralStackDependency::Generated {
                            exits,
                            target_bytes,
                            target_binding,
                            ..
                        }
                        | StructuralStackDependency::DispatcherLiteralMatch {
                            exits,
                            target_bytes,
                            target_binding,
                            ..
                        } => {
                            assert_eq!(*exits, ["normal", "returned_error", "unwind"]);
                            assert_eq!(*target_bytes, None);
                            assert_eq!(*target_binding, None);
                        }
                        StructuralStackDependency::Caller(_)
                        | StructuralStackDependency::GeneratedCleanup { .. }
                        | StructuralStackDependency::Format(_) => {}
                    }
                }
            }
        }
    }

    fn assert_nominal_stack_literal_controls(source: &super::NominalStackSource) {
        use super::{NominalStackChild, NominalStackRule, NominalStackTargetSlot};
        let child = type_support::Id {
            module: "fake::types".to_owned(),
            name: "Child".to_owned(),
            arguments: vec![],
        };
        let rule = type_support::Rule::Vector(Box::new(type_support::Rule::Own(child.clone())));
        assert_eq!(
            super::nominal_stack_rule(&rule),
            NominalStackRule::Dependency {
                slot: NominalStackTargetSlot {
                    source_rule: rule.clone(),
                    operation: "Vec whole-drop operation",
                    exits: ["normal", "returned_error", "unwind"],
                    target_bytes: None,
                    target_binding: None,
                },
                children: vec![NominalStackChild {
                    member: "element",
                    rule: NominalStackRule::Own(child),
                }],
            }
        );
        let mut missing = source.clone();
        let root = missing.roots.first().unwrap().clone();
        assert!(missing.nodes.remove(&root).is_some());
        assert_eq!(
            super::check_nominal_stack_source(&missing),
            Err(Refusal::IncompleteSource)
        );
        let mut wrong_frame = source.clone();
        wrong_frame.nodes.values_mut().next().unwrap().target_bytes = Some(0);
        assert_eq!(
            super::check_nominal_stack_source(&wrong_frame),
            Err(Refusal::IncompleteSource)
        );
    }

    fn assert_complete_stack_phase_refusals(source: &super::StructuralStackSourceOperands) {
        for omitted in 0..5 {
            let mut changed = source.caller_nominal.clone();
            assert_eq!(changed.paths.len(), 5);
            changed.paths.remove(omitted);
            let caller = super::retain_caller_stack(&source.caller_contract).unwrap();
            assert_eq!(
                super::check_caller_nominal_phase_paths(&caller, &changed),
                Err(Refusal::IncompleteSource),
                "each concrete caller cleanup phase is required"
            );
        }
        for changed_phase in ["normal", "returned_error", "unwind"] {
            let mut paths = source.caller_nominal.paths.clone();
            let first = paths.first_mut().unwrap();
            assert_eq!(
                first.requirement.exits,
                ["normal", "returned_error", "unwind"]
            );
            first
                .requirement
                .exits
                .retain(|exit| *exit != changed_phase);
            assert_eq!(
                super::checked_stack_requirement(first.requirement.clone()),
                Err(Refusal::IncompleteSource),
                "each ordinary/error/unwind stack requirement remains mandatory: {changed_phase}"
            );
        }
    }

    fn assert_dispatcher_literal_stack_slot(source: &super::StructuralStackSourceOperands) {
        assert!(!source.generated_paths.is_empty());
        assert_eq!(super::check_dispatcher_match_slots(source), Ok(()));
        for path in &source.generated_paths {
            let prefix = &path.source.source_prefix;
            let super::StructuralStackExpression::Sum(terms) =
                super::caller_stack_expression(prefix).unwrap()
            else {
                panic!("generated dispatcher has a composed source prefix");
            };
            let last = terms.len().checked_sub(2).unwrap();
            assert!(
                matches!(
                    &terms[last],
                    super::StructuralStackExpression::Dependency { .. }
                ),
                "generated dispatcher literal match requires a whole-operation slot"
            );
        }
        let mut missing = source.clone();
        let prefix = &mut missing.generated_paths[0].source.source_prefix;
        let before = prefix.len();
        prefix.retain(|frame| !matches!(frame, super::StackSourceFrame::DispatcherLiteralMatch(_)));
        assert_eq!(prefix.len().checked_add(1).unwrap(), before);
        assert_eq!(
            super::check_dispatcher_match_slots(&missing),
            Err(Refusal::IncompleteSource)
        );
        assert_eq!(
            super::compose_complete_stack_expression(&missing),
            Err(Refusal::IncompleteSource)
        );
    }

    #[test]
    fn dispatcher_literal_match_has_an_independent_whole_operation_row() {
        use super::{
            DispatcherLiteralStackSlot, StackSourceFrame, StructuralStackDependency,
            StructuralStackExpression,
        };
        let frames = [StackSourceFrame::DispatcherLiteralMatch(
            DispatcherLiteralStackSlot {
                function: "fake_dispatch".into(),
                arms: vec![
                    ("fake_alpha".into(), "FakeSchema7".into()),
                    ("fake_beta".into(), "FakeSchema19".into()),
                ],
            },
        )];
        assert_eq!(
            super::caller_stack_expression(&frames),
            Ok(StructuralStackExpression::Sum(vec![
                StructuralStackExpression::Dependency {
                    source: Box::new(StructuralStackDependency::DispatcherLiteralMatch {
                        source: DispatcherLiteralStackSlot {
                            function: "fake_dispatch".into(),
                            arms: vec![
                                ("fake_alpha".into(), "FakeSchema7".into()),
                                ("fake_beta".into(), "FakeSchema19".into())
                            ],
                        },
                        exits: ["normal", "returned_error", "unwind"],
                        target_bytes: None,
                        target_binding: None,
                    }),
                    children: Vec::new(),
                }
            ]))
        );
    }

    fn assert_coordinator_stack_census_controls(source: &super::StructuralStackSourceOperands) {
        use operations::source_syntax::tokens;
        assert_eq!(super::check_coordinator_stack_call_coverage(source), Ok(()));
        assert_coordinator_expiry_census_refusals(source);
        let expressions: [syn::Expr; 4] = [
            syn::parse_quote!(INITIALIZED.get()),
            syn::parse_quote!(
                work.map(|work_units| SchemaEvaluationCost {
                    work_units,
                    scratch_bytes: NATIVE_SCHEMA_SCRATCH_BYTES,
                })
                .ok_or(SchemaCostError::Overflow)
            ),
            syn::parse_quote!(self.remaining.checked_sub(cost.work_units)),
            syn::parse_quote!(
                self.remaining
                    .checked_sub(cost.work_units)
                    .ok_or(SchemaEvaluationError::AggregateWork)
            ),
        ];
        for expression in expressions {
            let original = tokens(&expression);
            let mut changed = source.clone();
            let mut removed = 0_usize;
            for path in &mut changed.coordinator_paths {
                let before = path.active.len();
                path.active.retain(|frame| {
                    !matches!(frame,
                    super::StackSourceFrame::Operation(slot) if slot.site.expression == original)
                });
                removed = removed
                    .checked_add(before.checked_sub(path.active.len()).unwrap())
                    .unwrap();
            }
            assert!(removed > 0, "required coordinator slot {original}");
            assert_eq!(
                super::check_coordinator_stack_call_coverage(&changed),
                Err(Refusal::IncompleteSource),
                "coordinator slot {original}"
            );
            assert_eq!(
                super::compose_complete_stack_expression(&changed),
                Err(Refusal::IncompleteSource)
            );
        }
        let mut unknown = source.clone();
        unknown
            .budget_body
            .stmts
            .insert(0, syn::parse_quote!(fake_uncovered_stack_call();));
        assert_eq!(
            super::check_coordinator_stack_call_coverage(&unknown),
            Err(Refusal::IncompleteSource)
        );
    }

    fn assert_coordinator_expiry_census_refusals(source: &super::StructuralStackSourceOperands) {
        assert_eq!(source.expiry.invocations.len(), 3);
        let mut missing_expiry = source.clone();
        let invocation = missing_expiry.expiry.invocations.pop().unwrap();
        assert_eq!(
            super::check_coordinator_stack_call_coverage(&missing_expiry),
            Err(Refusal::IncompleteSource)
        );
        assert_eq!(
            super::compose_complete_stack_expression(&missing_expiry),
            Err(Refusal::IncompleteSource)
        );
        assert!(missing_expiry.coordinator_paths.iter().any(|path| {
            path.site == invocation
                && matches!(path.active.last(),
                    Some(super::StackSourceFrame::Operation(slot)) if slot.phase == "expiry_clock")
        }));
        let before = missing_expiry.coordinator_paths.len();
        missing_expiry
            .coordinator_paths
            .retain(|path| path.site != invocation);
        assert_eq!(
            missing_expiry.coordinator_paths.len().checked_add(1),
            Some(before)
        );
        assert_eq!(
            super::check_expiry_stack_requirements(
                &missing_expiry.coordinator_paths,
                &missing_expiry.expiry
            ),
            Ok(()),
            "balanced clock paths must pass before the census refusal"
        );
        assert_eq!(
            super::check_coordinator_stack_call_coverage(&missing_expiry),
            Err(Refusal::IncompleteSource)
        );
        assert_eq!(
            super::compose_complete_stack_expression(&missing_expiry),
            Err(Refusal::IncompleteSource)
        );
    }

    fn assert_complete_stack_join_refusals(source: &super::StructuralStackSourceOperands) {
        use type_support::SchemaLifeEffect;
        assert_eq!(
            super::compose_complete_stack_expression(source).map(|_| ()),
            Ok(())
        );
        assert!(!source.caller_nominal.protocols.is_empty());
        assert!(
            source
                .caller_nominal
                .protocols
                .iter()
                .any(|protocol| !protocol.owners.is_empty())
        );
        let caller = super::retain_caller_stack(&source.caller_contract).unwrap();
        assert_caller_phase_life_rule_refusals(&caller, &source.caller_nominal);
        for ordinal in 0..source.caller_nominal.protocols.len() {
            let mut wrong_effect = source.clone();
            let protocol = &mut wrong_effect.caller_nominal.protocols[ordinal];
            let original_effect = protocol.effect;
            protocol.effect = if original_effect == SchemaLifeEffect::VacantEntryAndEagerKey {
                SchemaLifeEffect::BorrowReturnDoesNotRetireRequest
            } else {
                SchemaLifeEffect::VacantEntryAndEagerKey
            };
            assert_ne!(protocol.effect, original_effect);
            assert_eq!(
                super::check_caller_stack_life_protocols(&caller, &wrong_effect.caller_nominal),
                Err(Refusal::IncompleteSource)
            );
            assert_eq!(
                super::compose_complete_stack_expression(&wrong_effect),
                Err(Refusal::IncompleteSource),
                "life-protocol effect {ordinal}"
            );
            if let Some(first) = source.caller_nominal.protocols[ordinal].owners.first() {
                let replacement = if *first == source.caller_nominal.request.root {
                    source.caller_nominal.report.root.clone()
                } else {
                    source.caller_nominal.request.root.clone()
                };
                assert_ne!(*first, replacement);
                let mut wrong_owner = source.clone();
                wrong_owner.caller_nominal.protocols[ordinal].owners[0] = replacement;
                assert_eq!(
                    super::check_caller_stack_life_protocols(&caller, &wrong_owner.caller_nominal),
                    Err(Refusal::IncompleteSource)
                );
                assert_eq!(
                    super::compose_complete_stack_expression(&wrong_owner),
                    Err(Refusal::IncompleteSource),
                    "life-protocol owner {ordinal}"
                );
            }
        }
        let mut missing_formats = source.clone();
        assert!(!missing_formats.formats.is_empty());
        missing_formats.formats.clear();
        assert_eq!(
            super::compose_complete_stack_expression(&missing_formats),
            Err(Refusal::IncompleteSource)
        );
        let mut missing_cleanup = source.clone();
        assert!(!missing_cleanup.generated_cleanup_required.is_empty());
        assert!(!missing_cleanup.generated_cleanup.is_empty());
        missing_cleanup.generated_cleanup.clear();
        assert_eq!(
            super::compose_complete_stack_expression(&missing_cleanup),
            Err(Refusal::IncompleteSource)
        );
        let mut missing_protocol = source.clone();
        assert!(!missing_protocol.caller_nominal.protocols.is_empty());
        missing_protocol.caller_nominal.protocols.pop();
        assert_eq!(
            super::compose_complete_stack_expression(&missing_protocol),
            Err(Refusal::IncompleteSource)
        );
        let mut changed_cap = source.clone();
        let nodes = changed_cap.caller_nominal.caps.nodes.clone();
        changed_cap.caller_nominal.caps.nodes =
            super::work::CapExpression::Add(Box::new(nodes.clone()), Box::new(nodes));
        assert_eq!(
            super::compose_complete_stack_expression(&changed_cap),
            Err(Refusal::IncompleteSource)
        );
    }

    fn assert_caller_phase_life_rule_refusals(
        caller: &super::CallerStackRetention,
        binding: &super::CallerNominalStackSource,
    ) {
        assert_eq!(
            super::check_caller_stack_life_protocols(caller, binding),
            Ok(())
        );
        let ordinal = binding
            .paths
            .iter()
            .position(|path| {
                path.phase == "rejected impression cleanup"
                    && path.owner == binding.rejected_impression
            })
            .unwrap();
        assert_ne!(binding.rejected_impression, binding.report.root);
        assert_eq!(
            super::check_caller_phase_life_rule(caller, binding, &binding.paths[ordinal]),
            Ok(())
        );
        for wrong_owner in [true, false] {
            let mut changed = binding.clone();
            if wrong_owner {
                changed.paths[ordinal].owner = binding.report.root.clone();
            } else {
                changed.paths[ordinal].phase = "report cleanup";
            }
            assert_ne!(changed.paths[ordinal], binding.paths[ordinal]);
            assert_eq!(changed.protocols, binding.protocols);
            assert_eq!(
                super::check_caller_phase_life_rule(caller, &changed, &changed.paths[ordinal]),
                Err(Refusal::IncompleteSource)
            );
            // Call the life join directly: no phase recomputation or protocol
            // mutation may mask its path-owner/phase refusal.
            assert_eq!(
                super::check_caller_stack_life_protocols(caller, &changed),
                Err(Refusal::IncompleteSource)
            );
        }
    }

    fn assert_structural_stack_facts(
        composition: &super::StructuralStackSourceComposition,
        generated_storage: &[super::GeneratedStorageSchedule],
    ) {
        assert_eq!(composition.owners.len(), generated_storage.len());
        assert_input_structural_stack_facts(composition);
        assert_eq!(composition.coordinator_stack.frames.len(), 4);
        assert!(composition.coordinator_stack.target_frames_unavailable);
        assert_eq!(composition.coordinator_stack.active_paths.len(), 6);
        assert_eq!(composition.coordinator_stack.returned_before_enter.len(), 4);
        assert_eq!(composition.coordinator_stack.early_returns.len(), 11);
        assert_generated_structural_stack_facts(composition);
        assert_expiry_stack_facts(composition);
    }

    fn assert_input_structural_stack_facts(composition: &super::StructuralStackSourceComposition) {
        assert_eq!(composition.input_function_frames.len(), 10);
        assert_eq!(
            composition.input_formula.root_function(),
            Some("measure_schema_input")
        );
        assert_eq!(
            composition.input_coordinator_frames,
            ["validate_native_parameters"]
        );
        assert!(!composition.input_dependency_stack_slots.is_empty());
        assert!(
            composition
                .input_stack
                .cleanup_path_count()
                .is_some_and(|count| count > 0)
        );
        assert!(composition.input_target_bytes_unavailable);
    }

    fn assert_generated_structural_stack_facts(
        composition: &super::StructuralStackSourceComposition,
    ) {
        assert!(
            composition
                .owners
                .iter()
                .all(|owner| !owner.source_dependency_boundaries.is_empty())
        );
        assert!(
            composition
                .owners
                .iter()
                .all(|owner| !owner.generated_active_paths.is_empty())
        );
        assert!(composition.owners.iter().all(|owner| {
            owner
                .generated_active_paths
                .len()
                .checked_mul(composition.caller_admission_calls.len())
                == Some(owner.composed_paths.len())
        }));
        assert!(
            composition
                .owners
                .iter()
                .all(|owner| owner.dispatch_frame_unavailable)
        );
        assert_eq!(composition.coordinator_calls.len(), 22);
        assert_eq!(
            composition.coordinator_input_call.function,
            "Native::validate_native_parameters"
        );
        assert_eq!(
            composition.coordinator_input_call.callee,
            "measure_schema_input"
        );
        assert_eq!(composition.coordinator_budget_call.callee, "evaluate");
        assert_eq!(
            composition.coordinator_budget_call.receiver.as_deref(),
            Some("budget")
        );
        assert_eq!(composition.budget_validation_call.callee, "validate");
        assert!(!composition.caller_admission_calls.is_empty());
        assert!(composition.caller_contract_present);
        assert!(!composition.caller_functions.is_empty());
    }

    fn expiry_literal_site(
        role: work::SourceRole,
        function: &str,
        expression: &syn::Expr,
        occurrence: usize,
    ) -> super::StackSourceSite {
        super::StackSourceSite {
            role,
            function: function.to_owned(),
            expression: expression.to_token_stream().to_string(),
            occurrence,
        }
    }

    fn assert_expiry_stack_facts(composition: &super::StructuralStackSourceComposition) {
        let binding = &composition.expiry_stack_binding;
        let closure = expiry_literal_site(
            work::SourceRole::ExchangeSchema,
            "admit",
            &syn::parse_quote!(|| { ctx.clock.now_monotonic() >= tmax.deadline.deadline_at }),
            0,
        );
        let clock = expiry_literal_site(
            work::SourceRole::ExchangeSchema,
            "admit",
            &syn::parse_quote!(ctx.clock.now_monotonic()),
            0,
        );
        let invocations = [
            expiry_literal_site(
                work::SourceRole::Native,
                "validate_native_parameters",
                &syn::parse_quote!(expired()),
                0,
            ),
            expiry_literal_site(
                work::SourceRole::Budget,
                "SchemaWorkBudget::evaluate",
                &syn::parse_quote!(is_expired()),
                0,
            ),
            expiry_literal_site(
                work::SourceRole::Native,
                "validate_native_parameters",
                &syn::parse_quote!(expired()),
                1,
            ),
        ];
        assert_eq!(binding.closure, closure);
        assert_eq!(binding.clock_site, clock);
        assert_eq!(binding.invocations, invocations);
        assert_eq!(binding.native_call.function, "ExchangeSchema::admit");
        assert_eq!(binding.native_call.arguments.len(), 4);
        assert_eq!(
            binding.native_call.arguments.get(3),
            Some(&closure.expression)
        );
        assert_eq!(binding.clock_call.function, "ExchangeSchema::admit");
        assert_eq!(binding.clock_call.expression, clock.expression);
        assert_eq!(binding.clock_call.callee, "now_monotonic");
        assert_eq!(binding.clock_call.receiver.as_deref(), Some("ctx . clock"));
        assert!(binding.clock_call.arguments.is_empty());
        assert!(binding.clock_call.ordinal > binding.native_call.ordinal);
        assert_eq!(
            binding.requirement,
            super::StackTargetRequirement::Unavailable(super::StackTargetFact::ClockService)
        );
        assert!(composition.unresolved_expiry_bodies.is_empty());
        assert_bound_expiry_stack_paths(composition, &invocations);
    }

    fn assert_bound_expiry_stack_paths(
        composition: &super::StructuralStackSourceComposition,
        invocations: &[super::StackSourceSite],
    ) {
        let binding = &composition.expiry_stack_binding;
        let closure = &binding.closure;
        let clock = &binding.clock_site;
        for invocation in invocations {
            let paths = composition
                .callback_stack_source
                .paths
                .iter()
                .filter(|path| path.site == *invocation)
                .collect::<Vec<_>>();
            assert_eq!(paths.len(), 1);
            let path = paths.first().unwrap();
            assert_eq!(path.phase, None);
            let [
                ..,
                super::StackSourceFrame::Callback {
                    site,
                    alias,
                    target_bytes,
                },
                super::StackSourceFrame::Operation(slot),
            ] = path.active.as_slice()
            else {
                panic!("expiry own callback precedes the clock whole-body slot");
            };
            assert_eq!(site, closure);
            assert_eq!(*alias, None);
            assert_eq!(*target_bytes, None);
            assert_eq!(&slot.site, clock);
            assert_eq!(slot.phase, "expiry_clock");
            assert_eq!(slot.operation, "ClockService now_monotonic whole operation");
            assert_eq!(slot.exits, ["normal", "returned_error", "unwind"]);
            assert_eq!(slot.clock_requirement, Some(binding.requirement));
            assert_eq!(slot.target_bytes, None);
            assert_eq!(slot.target_binding, None);
        }
    }

    fn assert_expiry_call_multiplicity_refusals(
        composition: &super::StructuralStackSourceComposition,
    ) {
        for (function, callee) in [
            ("ExchangeSchema::admit", "now_monotonic"),
            ("ExchangeSchema::admit", "validate_native_parameters"),
            ("Native::validate_native_parameters", "expired"),
            ("Budget::SchemaWorkBudget::evaluate", "is_expired"),
        ] {
            for duplicate in [false, true] {
                let mut changed = composition.clone();
                let (_, calls) = changed
                    .coordinator_calls
                    .iter_mut()
                    .find(|(owner, _)| owner == function)
                    .unwrap();
                let index = calls.iter().position(|call| call.callee == callee).unwrap();
                let original = calls.remove(index);
                assert_eq!(original.function, function);
                assert_eq!(original.callee, callee);
                if duplicate {
                    calls.insert(index, original.clone());
                    calls.insert(index, original);
                }
                assert_eq!(
                    super::check_structural_stack_source_composition(&changed),
                    Err(Refusal::IncompleteSource),
                    "expiry source multiplicity: {function}::{callee}, duplicate={duplicate}"
                );
            }
        }
    }

    fn assert_expiry_binding_refusals(composition: &super::StructuralStackSourceComposition) {
        let raw = super::retain_callback_stack(&composition.coordinator_stack).unwrap();
        let wrong: syn::Expr = syn::parse_quote!(|| { false });
        let mut caller = composition.caller_stack_source.clone();
        assert_ne!(
            caller.expiry_closure.expression,
            wrong.to_token_stream().to_string()
        );
        caller.expiry_closure.expression = wrong.to_token_stream().to_string();
        assert_eq!(
            super::derive_expiry_stack_binding(
                &caller,
                &composition.caller_admission_calls,
                &raw,
                &composition.coordinator_calls,
            ),
            Err(Refusal::IncompleteSource),
            "an arbitrary caller closure cannot bind the checked expiry invocation"
        );
        let mut changed_argument = composition.clone();
        let (_, admission_calls) = changed_argument
            .coordinator_calls
            .iter_mut()
            .find(|(owner, _)| owner == "ExchangeSchema::admit")
            .unwrap();
        let native = admission_calls
            .iter_mut()
            .find(|call| call.callee == "validate_native_parameters")
            .unwrap();
        assert_eq!(native.arguments.len(), 4);
        let argument = &mut native.arguments[3];
        assert_eq!(
            *argument,
            composition.expiry_stack_binding.closure.expression
        );
        *argument = wrong.to_token_stream().to_string();
        assert_eq!(
            super::check_structural_stack_source_composition(&changed_argument),
            Err(Refusal::IncompleteSource),
            "the original native argument must be the checked caller expiry closure"
        );
        let mut changed_clock = composition.clone();
        let (_, clock_calls) = changed_clock
            .coordinator_calls
            .iter_mut()
            .find(|(owner, _)| owner == "ExchangeSchema::admit")
            .unwrap();
        let clock = clock_calls
            .iter_mut()
            .find(|call| call.callee == "now_monotonic")
            .unwrap();
        assert_eq!(clock.receiver.as_deref(), Some("ctx . clock"));
        clock.receiver = Some("other_clock".to_owned());
        assert_eq!(
            super::check_structural_stack_source_composition(&changed_clock),
            Err(Refusal::IncompleteSource),
            "a different clock receiver cannot inherit ClockService provenance"
        );
        assert_expiry_call_multiplicity_refusals(composition);
    }

    fn assert_generated_cleanup_stack_facts(
        composition: &super::StructuralStackSourceComposition,
        schedules: &[super::GeneratedStorageSchedule],
        histories: &work::SourceHistories,
    ) {
        for owner in &composition.owners {
            let rows = schedules
                .iter()
                .filter(|row| row.owner == owner.owner && row.marker == owner.marker)
                .collect::<Vec<_>>();
            assert_eq!(rows.len(), 1);
            let row = rows.first().unwrap();
            let recipe =
                super::generated_cleanup_recipe(&owner.owner, &owner.marker, histories).unwrap();
            assert_eq!(
                super::derive_generated_cleanup_stack_join(row, recipe),
                Ok(owner.cleanup_join.clone())
            );
            assert_eq!(super::check_generated_cleanup_site_roster(owner), Ok(()));
            for path in &owner.cleanup_stack_paths {
                assert_eq!(path.slot.exits, ["normal", "returned_error", "unwind"]);
                assert_eq!(path.slot.target_bytes, None);
                assert_eq!(path.slot.target_binding, None);
                match &path.slot.phase {
                    super::GeneratedCleanupPhase::DispatcherRelease {
                        factory,
                        validation,
                    } => {
                        assert_eq!([factory, validation], owner.dispatch_root_calls.each_ref());
                        assert!(path.generated_frames.is_empty());
                        assert!(path.generated_calls.is_empty());
                        assert_eq!(
                            path.aggregate_owners,
                            [
                                (owner.cleanup_join.wrapper.clone(), None),
                                (owner.cleanup_join.inner_cache_type.clone(), None),
                            ]
                        );
                    }
                    super::GeneratedCleanupPhase::Existing(boundary) => {
                        assert_eq!(
                            super::generated_cleanup_retained_frames(owner, boundary),
                            Ok((path.generated_frames.clone(), path.generated_calls.clone()))
                        );
                        assert!(path.aggregate_owners.is_empty());
                    }
                    super::GeneratedCleanupPhase::SourceExit(_) => {
                        assert!(path.aggregate_owners.is_empty());
                    }
                }
            }
        }
        let staged = composition
            .owners
            .iter()
            .filter(|owner| owner.marker == "StagedSchema9")
            .collect::<Vec<_>>();
        assert_eq!(staged.len(), 1);
        assert_eq!(
            staged.first().unwrap().cleanup_join.wrapper_drops,
            [DropDutyData {
                field: "__jsonschema_regex_0_cache".to_owned(),
                program: "__stagedschema9_impl::__JSONSCHEMA_REGEX_0_REGEX".to_owned(),
                site: Site {
                    function: 6,
                    lexical: vec![0, 1, 0, 0]
                },
            }]
        );
    }

    fn mutate_generated_cleanup_control(
        owner: &mut super::StructuralStackOwnerSource,
        mutation: &str,
    ) {
        match mutation {
            "missing-site" => {
                assert!(owner.cleanup_join.source_sites.pop().is_some());
            }
            "duplicate-site" => {
                let original = owner.cleanup_join.source_sites.first().unwrap().clone();
                owner.cleanup_join.source_sites.push(original);
            }
            "ignored-cleanup" => {
                let coverage = owner
                    .cleanup_join
                    .source_sites
                    .iter_mut()
                    .find(|coverage| {
                        matches!(
                            &coverage.disposition,
                            super::GeneratedCleanupDisposition::CacheTransfer
                        )
                    })
                    .unwrap();
                coverage.disposition = super::GeneratedCleanupDisposition::InlineMetadata;
            }
            "missing-slot" => {
                assert!(owner.cleanup_join.cache_target_slots.pop().is_some());
            }
            "foreign-program" => {
                let slot = owner.cleanup_join.cache_target_slots.first_mut().unwrap();
                let super::GeneratedCleanupOperation::CacheField(drop) = &mut slot.operation else {
                    panic!("source cache release slot");
                };
                drop.program.push_str("_foreign");
            }
            "wrong-phase" => {
                let slot = owner.cleanup_join.cache_target_slots.first_mut().unwrap();
                let super::GeneratedCleanupOperation::CacheField(drop) = &slot.operation else {
                    panic!("source cache release slot");
                };
                slot.phase = super::GeneratedCleanupPhase::SourceExit(drop.site.clone());
            }
            "missing-path" => {
                assert!(owner.cleanup_stack_paths.pop().is_some());
            }
            _ => panic!("unknown cleanup control"),
        }
    }

    fn assert_generated_nonroot_frame_refusal(
        composition: &super::StructuralStackSourceComposition,
        schedules: &[super::GeneratedStorageSchedule],
        histories: &work::SourceHistories,
    ) {
        let mut changed = composition.clone();
        let (changed_owner, removed_index) = changed
            .owners
            .iter_mut()
            .find_map(|candidate_owner| {
                candidate_owner
                    .function_frames
                    .iter()
                    .position(|candidate_frame| !candidate_owner.roots.contains(candidate_frame))
                    .map(|candidate_index| (candidate_owner, candidate_index))
            })
            .unwrap();
        let removed_frame = changed_owner.function_frames.remove(removed_index);
        assert!(!changed_owner.roots.contains(&removed_frame));
        assert_eq!(
            super::check_source_generated_stack_rosters(&changed, schedules, histories),
            Err(Refusal::IncompleteSource),
            "a missing non-root own frame cannot be hidden by intact roots and source paths"
        );
    }

    fn assert_generated_cleanup_record_refusals(
        composition: &super::StructuralStackSourceComposition,
        schedules: &[super::GeneratedStorageSchedule],
        histories: &work::SourceHistories,
    ) {
        for mutation in [
            "missing-site",
            "duplicate-site",
            "ignored-cleanup",
            "missing-slot",
            "foreign-program",
            "wrong-phase",
            "missing-path",
        ] {
            let mut changed = composition.clone();
            let owner = changed
                .owners
                .iter_mut()
                .find(|owner| !owner.cleanup_join.cache_target_slots.is_empty())
                .unwrap();
            mutate_generated_cleanup_control(owner, mutation);
            assert_eq!(
                super::check_source_generated_stack_rosters(&changed, schedules, histories),
                Err(Refusal::IncompleteSource),
                "source-qualified cleanup covered-by join refuses {mutation}"
            );
        }
    }

    fn assert_generated_cleanup_recipe_refusals(
        schedules: &[super::GeneratedStorageSchedule],
        histories: &work::SourceHistories,
    ) {
        use operations::model::Kind;

        let row = schedules.first().unwrap();
        let original = super::generated_cleanup_recipe(&row.owner, &row.marker, histories).unwrap();
        assert_eq!(
            super::derive_generated_cleanup_stack_join(row, original)
                .unwrap()
                .option_map_transfer,
            row.lifecycle.option_map_transfer
        );
        for duplicate in [false, true] {
            let mut recipe = original.clone();
            let (factory, _) = row.schedule.roots();
            let function = recipe.functions.get_mut(&factory).unwrap();
            let Kind::Scope { steps, .. } = &mut function.body.kind else {
                panic!("original source factory body");
            };
            let [mapped] = steps.as_mut_slice() else {
                panic!("original single-expression cache factory");
            };
            assert_eq!(mapped.site, row.lifecycle.option_map_transfer.site);
            let Kind::Callback { parameters, .. } = &mut mapped.kind else {
                panic!("original Option::map payload transfer");
            };
            assert_eq!(
                parameters.as_slice(),
                slice::from_ref(&row.lifecycle.option_map_transfer.payload)
            );
            if duplicate {
                parameters.push(parameters.first().unwrap().clone());
            } else {
                parameters.first_mut().unwrap().ty = super::Ty::Cache("fake_owned".to_owned());
            }
            assert_eq!(
                super::derive_generated_cleanup_stack_join(row, &recipe),
                Err(Refusal::IncompleteSource),
                "the checked factory must retain its exact payload type and multiplicity; duplicate={duplicate}"
            );
        }
    }

    fn assert_generated_cleanup_type_refusals(
        composition: &super::StructuralStackSourceComposition,
    ) {
        let join = &composition.owners.first().unwrap().cleanup_join;
        let site = Site {
            function: usize::MAX,
            lexical: vec![0],
        };
        assert!(!join.transfers.contains(&site));
        assert_ne!(join.option_map_transfer.site, site);
        let binding = super::Binding {
            ty: super::Ty::Scalar,
            place: "fake_metadata".to_owned(),
            borrowed: false,
            origin: super::Origin::Temporary(site.clone()),
            declaration: None,
        };
        let mut node = super::GeneratedCleanupNode::Aggregate {
            site,
            result: super::Binding {
                ty: super::Ty::Tuple(vec![super::Ty::Scalar]),
                ..binding.clone()
            },
            fields: vec![("0".to_owned(), binding)],
        };
        let classify = |source: &super::GeneratedCleanupNode| {
            super::generated_cleanup_disposition(source, &join.transfers, &join.option_map_transfer)
        };
        assert_eq!(
            classify(&node),
            super::GeneratedCleanupDisposition::InlineMetadata
        );
        for ty in [
            super::Ty::Cache("fake_owned".to_owned()),
            super::Ty::Named("fake_owned".to_owned()),
        ] {
            let super::GeneratedCleanupNode::Aggregate { result, fields, .. } = &mut node else {
                panic!("literal aggregate control");
            };
            result.ty = super::Ty::Tuple(vec![ty.clone()]);
            fields.first_mut().unwrap().1.ty = ty;
            assert_eq!(
                classify(&node),
                super::GeneratedCleanupDisposition::Uncovered
            );
        }
        let super::GeneratedCleanupNode::Aggregate { result, fields, .. } = &mut node else {
            panic!("literal aggregate control");
        };
        result.ty = super::Ty::Cache("fake_owned".to_owned());
        fields.clear();
        assert_eq!(
            classify(&node),
            super::GeneratedCleanupDisposition::Uncovered,
            "an empty field list cannot stand in for an arbitrary nominal owner's source drop proof"
        );
    }

    fn assert_structural_stack_refusal_controls(
        composition: &super::StructuralStackSourceComposition,
        generated_storage: &[super::GeneratedStorageSchedule],
        caller_data: &work::CallerInspection,
        histories: &work::SourceHistories,
    ) {
        assert_generated_source_path_refusals(composition, generated_storage, histories);
        assert_generated_dispatch_roster_refusals(composition, generated_storage, histories);
        assert_coordinator_call_identity_refusals(composition);
        assert_budget_validation_call_refusals(composition);
        assert_coordinator_path_refusals(composition);
        assert_generated_root_refusals(composition);
        assert_input_dependency_stack_refusals(composition);
        assert_caller_source_refusals(composition, caller_data);
        assert_expiry_binding_refusals(composition);
        assert_generated_cleanup_record_refusals(composition, generated_storage, histories);
        assert_generated_cleanup_type_refusals(composition);
        assert_generated_nonroot_frame_refusal(composition, generated_storage, histories);
        assert_generated_cleanup_recipe_refusals(generated_storage, histories);
    }

    #[test]
    fn entropy_program_names_join_only_within_the_same_source_owner() {
        let local = "__fakemarker_impl::PATTERN_0_REGEX";
        let qualified = "fake_owner::FakeMarker::PATTERN_0_REGEX";
        let join = |source: &[&str], work: &[&str]| {
            super::join_entropy_program_names(
                "fake_owner",
                "FakeMarker",
                source.iter().copied(),
                &work
                    .iter()
                    .map(|identity| (*identity).to_owned())
                    .collect::<Vec<_>>(),
            )
        };
        assert_eq!(join(&[local], &[qualified]), Ok(()));
        assert_eq!(join(&[], &[]), Ok(()));
        for (source, work) in [
            (vec![], vec![qualified]),
            (vec![local], vec![]),
            (vec![local, local], vec![qualified]),
            (vec![local], vec![qualified, qualified]),
            (vec!["__fakeother_impl::PATTERN_0_REGEX"], vec![qualified]),
            (
                vec![local],
                vec!["fake_other_owner::FakeMarker::PATTERN_0_REGEX"],
            ),
            (
                vec![local],
                vec!["fake_owner::FakeOtherMarker::PATTERN_0_REGEX"],
            ),
            (vec![local], vec!["fake_owner::FakeMarker::PATTERN_1_REGEX"]),
            (vec![qualified], vec![qualified]),
            (vec![local], vec![local]),
        ] {
            assert_eq!(
                join(&source, &work),
                Err(super::Refusal::MissingEntropyLifetimeComposition),
                "program symbols cannot erase owner, marker or multiplicity correspondence"
            );
        }
    }

    #[test]
    fn draft4_temporary_peak_is_added_once_to_its_source_owner() {
        let key = ("fake_owner".to_owned(), "fake_marker".to_owned());
        let storage = super::SingleDispatchStorage {
            owner_peaks: BTreeMap::from([(key.clone(), 100)]),
            peak_bytes: 100,
        };
        let owner = super::Draft4TemporaryOwner {
            owner: key.0.clone(),
            marker: key.1.clone(),
        };
        let composed =
            match super::compose_draft4_temporary_peaks(&storage, slice::from_ref(&owner)) {
                Ok(value) => value,
                Err(reason) => {
                    panic!("Draft-4 temporary should compose for a listed owner: {reason:?}")
                }
            };
        assert_eq!(composed.owner_peaks.get(&key), Some(&124));
        assert_eq!(composed.peak_bytes, 124);
        assert_eq!(
            super::compose_draft4_temporary_peaks(&storage, &[owner.clone(), owner]),
            Err(super::Refusal::MissingComponentStoragePremise)
        );
        let unknown = super::Draft4TemporaryOwner {
            owner: "fake_unknown_owner".to_owned(),
            marker: "fake_unknown_marker".to_owned(),
        };
        assert_eq!(
            super::compose_draft4_temporary_peaks(&storage, &[unknown]),
            Err(super::Refusal::MissingComponentStoragePremise)
        );
        let overflowing = super::SingleDispatchStorage {
            owner_peaks: BTreeMap::from([(key.clone(), usize::MAX - 23)]),
            peak_bytes: usize::MAX - 23,
        };
        assert_eq!(
            super::compose_draft4_temporary_peaks(
                &overflowing,
                &[super::Draft4TemporaryOwner {
                    owner: key.0,
                    marker: key.1,
                }]
            ),
            Err(super::Refusal::MissingComponentStoragePremise)
        );
    }

    #[test]
    fn draft4_serial_peak_is_maximum_after_each_owning_bundle_overlap() {
        let first = ("toy_first".to_owned(), "toy_marker".to_owned());
        let second = ("toy_second".to_owned(), "toy_marker".to_owned());
        let storage = super::SingleDispatchStorage {
            owner_peaks: BTreeMap::from([(first.clone(), 100), (second.clone(), 120)]),
            peak_bytes: 120,
        };
        for (keys, expected_first, expected_second, expected_peak) in [
            (vec![], 100, 120, 120),
            (vec![first.clone()], 124, 120, 124),
            (vec![second.clone()], 100, 144, 144),
            (vec![first.clone(), second.clone()], 124, 144, 144),
        ] {
            let owners = keys
                .into_iter()
                .map(|(owner, marker)| super::Draft4TemporaryOwner { owner, marker })
                .collect::<Vec<_>>();
            let composed = super::compose_draft4_temporary_peaks(&storage, &owners).unwrap();
            assert_eq!(
                composed.owner_peaks,
                BTreeMap::from([
                    (first.clone(), expected_first),
                    (second.clone(), expected_second)
                ])
            );
            assert_eq!(composed.peak_bytes, expected_peak);
        }
    }

    fn assert_storage_completion_status(inspection: &ReportInspection) {
        let composed_storage = inspection
            .derivations
            .storage_proof_inputs
            .draft4_composition
            .as_ref()
            .map(|composition| composition.storage.clone())
            .map_err(|_error| super::Refusal::MissingComponentStoragePremise);
        assert_eq!(
            super::derive_storage_components_result(
                &composed_storage,
                &inspection.derivations.storage_work_join,
                &inspection.derivations.callback_storage_peak_bytes,
                &inspection.derivations.storage_entropy_population,
            ),
            super::DerivationResult::Complete
        );
        let incomplete =
            super::DerivationResult::Incomplete(super::DerivationGap::StorageLifecycle);
        let missing_dispatch: Result<super::SingleDispatchStorage, super::Refusal> =
            Err(super::Refusal::StorageLifecycle);
        let missing_join: Result<super::StorageWorkJoin, super::Refusal> =
            Err(super::Refusal::StorageLifecycle);
        let missing_callback: Result<usize, super::Refusal> = Err(super::Refusal::StorageLifecycle);
        let missing_entropy: Result<super::StorageEntropyPopulation, super::Refusal> =
            Err(super::Refusal::StorageEntropyPopulation);
        assert_eq!(
            super::derive_storage_components_result(
                &missing_dispatch,
                &inspection.derivations.storage_work_join,
                &inspection.derivations.callback_storage_peak_bytes,
                &inspection.derivations.storage_entropy_population,
            ),
            incomplete,
            "missing the single-dispatch peak keeps Storage incomplete"
        );
        assert_eq!(
            super::derive_storage_components_result(
                &inspection.derivations.single_dispatch_storage,
                &missing_join,
                &inspection.derivations.callback_storage_peak_bytes,
                &inspection.derivations.storage_entropy_population,
            ),
            incomplete,
            "missing the cross-owner join keeps Storage incomplete"
        );
        assert_eq!(
            super::derive_storage_components_result(
                &inspection.derivations.single_dispatch_storage,
                &inspection.derivations.storage_work_join,
                &missing_callback,
                &inspection.derivations.storage_entropy_population,
            ),
            incomplete,
            "missing the callback peak keeps Storage incomplete"
        );
        assert_eq!(
            super::derive_storage_components_result(
                &inspection.derivations.single_dispatch_storage,
                &inspection.derivations.storage_work_join,
                &inspection.derivations.callback_storage_peak_bytes,
                &missing_entropy,
            ),
            incomplete,
            "missing the entropy population keeps Storage incomplete"
        );
        assert_eq!(
            inspection.document["derivations"]["storage"],
            json!({"status":"Complete"}),
            "Storage consumes the source-owned primitive, peak and entropy joins; primitive coverage={:?}, unresolved={:?}, entropy={:?}",
            inspection
                .derivations
                .storage_proof_inputs
                .primitive_storage_coverage,
            unclassified_storage_primitives(inspection),
            inspection
                .derivations
                .storage_proof_inputs
                .entropy_lifetime_composition,
        );
        assert_storage_proof_prerequisites_refuse_independently(inspection);
        assert!(inspection.derivations.storage.matches_document(&json!({
            "status":"Complete"
        })));
        assert!(!inspection.derivations.storage.matches_document(
            &json!({"status":"Incomplete","reason":"storage_lifecycle_not_closed"})
        ));
        assert!(
            !inspection
                .derivations
                .storage
                .matches_document(&json!({"status":"Complete","extra":true}))
        );
    }

    fn assert_actual_iterator_storage_effects(inspection: &ReportInspection) {
        assert_generated_work_source_projection(inspection);
        let mut has_iterator_site = false;
        for schedule in &inspection.derivations.generated_storage {
            for (_, helper, callee, effect) in schedule.schedule.primitive_storage() {
                if helper == operations::Primitive::IteratorProtocol {
                    has_iterator_site = true;
                    assert_eq!(
                        effect,
                        Some(super::storage::PrimitiveStorageEffect::NoAdditionalHeap),
                        "I1 storage applies only to exact borrowed iterator constructors: {callee}"
                    );
                }
            }
        }
        assert!(has_iterator_site, "actual source must exercise I1 storage");
        let source_work = match &inspection.derivations.partial_source_work {
            Ok(work) => work,
            Err(error) => panic!("actual iterator and P1 source work joins: {error:?}"),
        };
        let components = source_work.components();
        for index in [0, 1, 2, 3, 5, 6, 7, 10, 12] {
            assert!(
                components.get(index).is_some_and(Option::is_some),
                "I1 work unit {index} is owned"
            );
        }
        assert!(
            components
                .get(2)
                .and_then(|component| *component)
                .is_some_and(|visits| visits > 0)
        );
        assert!(
            components
                .get(13)
                .and_then(|component| *component)
                .is_some_and(|transitions| transitions > 0)
        );
        let storage_work_join = actual_storage_work_join(inspection);
        assert_eq!(
            components[13],
            super::derive_p1_search_transition_upper(
                &inspection.histories.searches,
                inspection.numeric.programs(),
                inspection.numeric.program_search_transition_upper(),
                &inspection.histories.declarations,
                storage_work_join,
            )
            .ok(),
            "partial Work retains the exact P1 aggregate"
        );
        for index in [4, 8, 9, 11] {
            assert_eq!(
                components.get(index),
                Some(&None),
                "unproved work unit {index} stays open"
            );
        }
        assert_partial_work_needs_the_common_source_constructor(inspection);
        let engine = inspection
            .derivations
            .engine_source_work
            .as_ref()
            .unwrap_or_else(|error| {
                panic!(
                    "whole-engine source work: {error:?}; operands={:?}",
                    inspection
                        .numeric
                        .program_engine_diagnostics(Some(size_of::<Cache>())),
                )
            });
        for index in [0, 1, 2, 3, 5, 6, 7, 10, 11, 12, 13] {
            assert!(
                engine.components()[index].is_some(),
                "whole-engine unit {index} is retained"
            );
        }
        assert_eq!(
            engine.components()[13],
            components[13],
            "P1 is charged once in both projections"
        );
        assert!(engine.components()[11].is_some_and(|bytes| bytes > 0));
        for index in [4, 8, 9] {
            assert_eq!(
                engine.components()[index],
                None,
                "non-engine unit {index} remains unproved"
            );
        }
    }

    fn assert_partial_work_needs_the_common_source_constructor(inspection: &ReportInspection) {
        let coordinator = &inspection.derivations.coordinator_source_work;
        let scalar = &inspection.derivations.scalar_prefix_work;
        let plans = &inspection.derivations.work_plans;
        let missing = super::current_work_formula(None, plans, coordinator, scalar);
        assert_eq!(missing, Err(super::combined_work::Refusal::Source));
        let missing_coordinator = Err(super::Refusal::HelperWork);
        let absent_owner = super::current_work_formula(
            Some(inspection.facts()),
            plans,
            &missing_coordinator,
            scalar,
        );
        assert_eq!(absent_owner, Err(super::combined_work::Refusal::Source));
        for rejected in [&missing, &absent_owner] {
            let result =
                super::current_complete_work_result(rejected, super::DerivationGap::PrimitiveWork);
            assert_eq!(
                result,
                super::DerivationResult::Incomplete(super::DerivationGap::PrimitiveWork)
            );
            assert_eq!(
                result.document(),
                json!({"status":"Incomplete","reason":"ordinary_primitive_work_not_closed"}),
                "partial source ledgers do not close a constructor missing required source"
            );
            assert_eq!(
                super::current_complete_work_result(rejected, super::DerivationGap::CallerAttempts),
                super::DerivationResult::Incomplete(super::DerivationGap::CallerAttempts),
            );
        }
    }

    fn assert_generated_work_source_projection(inspection: &ReportInspection) {
        use super::operations::premises::generated::{
            GeneratedLayoutKey, GeneratedWorkLayouts, GeneratedWorkRefusal,
        };

        assert_generated_symbolic_expression(inspection);
        super::generated_work::assert_numeric_consistency(inspection);
        super::generated_work::assert_generated_admission_quantification(inspection);
        let projection = inspection
            .derivations
            .work_plans
            .generated
            .as_ref()
            .unwrap_or_else(|error| panic!("generated symbolic Work source: {error:?}"));
        assert_eq!(
            projection.declarations.len(),
            inspection.histories.profiles.len()
        );
        assert!(
            projection
                .engine
                .keys()
                .eq(inspection.numeric.programs().keys())
        );
        let requirements = projection.layout_requirements().unwrap();
        assert!(requirements.contains(&GeneratedLayoutKey::MetaCache));
        for source in projection.declarations.values() {
            assert_eq!(
                source.boundaries.len(),
                source.property.boundary_frontier().len()
            );
            assert_eq!(source.absence, (0, 0));
            assert_eq!(source.own.len(), 2);
        }
        let missing_layouts = GeneratedWorkLayouts {
            cache_inline_bytes: None,
            transfers: BTreeMap::new(),
        };
        assert_eq!(
            inspection
                .numeric
                .generated()
                .generated_boundary_work(
                    &inspection.histories,
                    &missing_layouts,
                    &projection.formats,
                )
                .map(|_work| ()),
            Err(GeneratedWorkRefusal::MissingLayout(
                GeneratedLayoutKey::MetaCache
            )),
        );
    }

    fn assert_generated_symbolic_expression(inspection: &ReportInspection) {
        use super::operations::premises::generated::{
            GeneratedLayoutKey, GeneratedWorkLayouts, GeneratedWorkRefusal,
            symbolic::{self, CheckedFunction, RequiredJoin},
        };

        let source = inspection
            .derivations
            .work_plans
            .generated
            .as_ref()
            .unwrap();
        let format = &inspection
            .derivations
            .format_stack_source
            .as_ref()
            .unwrap()
            .source;
        let expression = symbolic::fold(
            &inspection.numeric.generated(),
            source,
            &inspection.histories,
            format,
            &inspection.calls,
        )
        .unwrap();
        assert_eq!(symbolic::common_domain(source, &expression), Ok(()));
        assert_eq!(expression.layouts, source.layout_requirements().unwrap());
        assert_eq!(expression.population_caps.len(), source.declarations.len());
        let outputs = expression
            .required_joins
            .iter()
            .filter(|join| matches!(join, RequiredJoin::FactoryOutputConsumption { .. }))
            .count();
        assert_eq!(outputs, source.declarations.len());
        let missing = GeneratedWorkLayouts {
            cache_inline_bytes: None,
            transfers: BTreeMap::new(),
        };
        for (unit, (function, b, c)) in expression.coefficients().into_iter().enumerate() {
            assert_eq!(function.unit, unit);
            assert_eq!(
                function.function,
                CheckedFunction::GeneratedBoundaryKernelAtSourceCaps
            );
            assert_eq!((b, c), (0, 0));
            assert_eq!(
                function.evaluate(&missing),
                Err(GeneratedWorkRefusal::MissingLayout(
                    GeneratedLayoutKey::MetaCache
                ))
            );
        }
    }

    fn assert_source_storage_peak_join_refusals(inspection: &ReportInspection) {
        let base = match &inspection.derivations.single_dispatch_storage {
            Ok(storage) => storage,
            Err(error) => panic!("source cache bundle is available: {error:?}"),
        };
        let composition = match &inspection
            .derivations
            .storage_proof_inputs
            .draft4_composition
        {
            Ok(composition) => composition,
            Err(error) => panic!("source peak composition is available: {error:?}"),
        };
        let work = actual_storage_work_join(inspection);

        let mut missing_owner = work.clone();
        missing_owner.owners.pop();
        assert_eq!(
            super::compose_source_storage_peak(base, &composition.owners, &missing_owner),
            Err(super::Refusal::MissingComponentStoragePremise),
            "a missing Work owner cannot disappear from peak composition"
        );

        let mut duplicate_owner = work.clone();
        let Some(first) = duplicate_owner.owners.first().cloned() else {
            panic!("actual Work join has a storage owner");
        };
        duplicate_owner.owners.push(first);
        assert_eq!(
            super::compose_source_storage_peak(base, &composition.owners, &duplicate_owner),
            Err(super::Refusal::MissingComponentStoragePremise),
            "duplicate Work owners cannot hide a missing storage owner"
        );

        let mut changed_bundle = work.clone();
        let Some(bundle_owner) = changed_bundle.owners.first_mut() else {
            panic!("actual Work join has a storage owner");
        };
        bundle_owner.bundle_peak_bytes = bundle_owner
            .bundle_peak_bytes
            .checked_add(1)
            .expect("source bundle leaves one representable mutation");
        assert_eq!(
            super::compose_source_storage_peak(base, &composition.owners, &changed_bundle),
            Err(super::Refusal::MissingComponentStoragePremise),
            "a changed Work bundle cannot borrow the component peak"
        );

        let mut missing_callback = work.clone();
        let Some(callback_owner) = missing_callback
            .owners
            .iter_mut()
            .find(|owner| owner.hostname_callback_sites > 0)
        else {
            panic!("actual source includes a hostname callback owner");
        };
        callback_owner.callback_storage_bytes_once = 0;
        assert_eq!(
            super::compose_source_storage_peak(base, &composition.owners, &missing_callback),
            Err(super::Refusal::MissingComponentStoragePremise),
            "callback storage cannot be omitted from its bundle owner"
        );
    }

    fn assert_storage_draft4_and_primitive_coverage(inspection: &ReportInspection) {
        let mut expected_draft4_owners = inspection
            .derivations
            .generated_storage
            .iter()
            .filter(|schedule| {
                schedule
                    .schedule
                    .primitive_storage()
                    .any(|(_, helper, callee, _)| {
                        helper == operations::Primitive::Numeric
                            && callee == "jsonschema::__private::types::is_integer_draft4"
                    })
            })
            .map(|schedule| super::Draft4TemporaryOwner {
                owner: schedule.owner.clone(),
                marker: schedule.marker.clone(),
            })
            .collect::<Vec<_>>();
        expected_draft4_owners
            .sort_by(|left, right| (&left.owner, &left.marker).cmp(&(&right.owner, &right.marker)));
        assert!(!expected_draft4_owners.is_empty());
        let generated = inspection
            .derivations
            .work_plans
            .generated
            .as_ref()
            .unwrap();
        let work_draft4_owners = generated
            .declarations
            .iter()
            .filter(|(_, declaration)| {
                declaration.boundaries.iter().any(|row| {
                    matches!(
                        row.role,
                        work::partition::GeneratedWorkRole::N1(
                            work::partition::NumericHelper::Draft4Integer
                        )
                    )
                })
            })
            .map(|(key, _)| super::Draft4TemporaryOwner {
                owner: key.0.clone(),
                marker: key.1.clone(),
            })
            .collect::<Vec<_>>();
        assert_eq!(
            expected_draft4_owners, work_draft4_owners,
            "independent Work classification owns the complete Draft-4 temporary roster"
        );
        let composition = match &inspection
            .derivations
            .storage_proof_inputs
            .draft4_composition
        {
            Ok(composition) => composition,
            Err(error) => panic!("source Draft-4 storage composition: {error:?}"),
        };
        assert_eq!(composition.owners, expected_draft4_owners);
        let base_storage = match &inspection.derivations.single_dispatch_storage {
            Ok(storage) => storage,
            Err(error) => panic!("source single-dispatch cache bundle: {error:?}"),
        };
        let mut expected_owner_peaks = base_storage.owner_peaks.clone();
        for owner in &expected_draft4_owners {
            let Some(peak) =
                expected_owner_peaks.get_mut(&(owner.owner.clone(), owner.marker.clone()))
            else {
                panic!("Draft-4 temporary maps to an existing source owner");
            };
            *peak = peak
                .checked_add(super::DRAFT4_TEMPORARY_PEAK_BYTES)
                .expect("independent source owner peak remains representable");
        }
        let expected_peak = expected_owner_peaks
            .values()
            .copied()
            .max()
            .expect("the actual source contains cache owners");
        assert_eq!(composition.storage.owner_peaks, expected_owner_peaks);
        assert_eq!(composition.storage.peak_bytes, expected_peak);

        let unclassified_primitive_set = unclassified_storage_primitives(inspection);
        assert_eq!(
            unclassified_primitive_set,
            BTreeSet::new(),
            "every reached primitive has a source-applicable storage disposition"
        );
        assert_eq!(
            inspection
                .derivations
                .storage_proof_inputs
                .primitive_storage_coverage,
            Ok(()),
            "the borrowed string decisions do not create an additional heap owner"
        );
        assert_eq!(
            inspection.derivations.storage_proof_inputs.helper_profiles,
            Ok(()),
            "literal operands, source result bindings and per-site populations are checked before Storage closes"
        );
    }

    fn unclassified_storage_primitives(
        inspection: &ReportInspection,
    ) -> BTreeSet<(operations::Primitive, String)> {
        inspection
            .derivations
            .generated_storage
            .iter()
            .flat_map(|schedule| schedule.schedule.primitive_storage())
            .filter_map(|(_, helper, callee, effect)| {
                effect.is_none().then_some((helper, callee.to_owned()))
            })
            .collect()
    }

    fn assert_storage_entropy_lifetime_refusals(inspection: &ReportInspection) {
        let schedules = &inspection.derivations.generated_storage;
        let work_join = &inspection.derivations.storage_work_join;
        let population = &inspection.derivations.storage_entropy_population;
        assert_eq!(
            inspection
                .derivations
                .storage_proof_inputs
                .entropy_lifetime_composition,
            Ok(()),
            "constructor overlap and callback release are joined at their source sites"
        );
        let missing_work: Result<super::StorageWorkJoin, super::Refusal> =
            Err(super::Refusal::StorageLifecycle);
        assert_eq!(
            super::derive_storage_entropy_lifetime_composition(
                schedules,
                &missing_work,
                population
            ),
            Err(super::Refusal::MissingEntropyLifetimeComposition),
            "missing Storage/Work owner composition refuses"
        );
        let mut owner_identity_drift = match work_join {
            Ok(value) => value.clone(),
            Err(error) => panic!("source Storage/Work owner join is available: {error:?}"),
        };
        let Some(identity_owner) = owner_identity_drift.owners.first_mut() else {
            panic!("source Storage/Work join has an owner");
        };
        identity_owner.marker.push_str("_drift");
        assert_eq!(
            super::derive_storage_entropy_lifetime_composition(
                schedules,
                &Ok(owner_identity_drift),
                population,
            ),
            Err(super::Refusal::MissingEntropyLifetimeComposition),
            "a changed owner identity cannot borrow another owner's lifetime proof"
        );
        let mut bundle_peak_drift = match work_join {
            Ok(value) => value.clone(),
            Err(error) => panic!("source Storage/Work owner join is available: {error:?}"),
        };
        let Some(bundle_owner) = bundle_peak_drift.owners.first_mut() else {
            panic!("source Storage/Work join has an owner");
        };
        let Some(changed_peak) = bundle_owner.bundle_peak_bytes.checked_add(1) else {
            panic!("source bundle peak leaves one representable test mutation");
        };
        bundle_owner.bundle_peak_bytes = changed_peak;
        assert_eq!(
            super::derive_storage_entropy_lifetime_composition(
                schedules,
                &Ok(bundle_peak_drift),
                population,
            ),
            Err(super::Refusal::MissingEntropyLifetimeComposition),
            "a changed bundle peak cannot detach constructor storage from its owner"
        );
        let mut population_drift = match population {
            Ok(value) => *value,
            Err(error) => panic!("source entropy population is available: {error:?}"),
        };
        let Some(changed_seeds) = population_drift.seed_entries_upper.checked_add(1) else {
            panic!("source seed population leaves one representable test mutation");
        };
        population_drift.seed_entries_upper = changed_seeds;
        assert_eq!(
            super::derive_storage_entropy_lifetime_composition(
                schedules,
                work_join,
                &Ok(population_drift),
            ),
            Err(super::Refusal::MissingEntropyLifetimeComposition),
            "a changed entropy population cannot claim the source cache lifetimes"
        );
    }

    fn assert_missing_storage_proof_keeps_incomplete(inspection: &ReportInspection) {
        let incomplete =
            super::DerivationResult::Incomplete(super::DerivationGap::StorageLifecycle);
        let inputs = [
            super::StorageProofInputs {
                caller_storage_composition: Err(super::Refusal::MissingCallerStorageComposition),
                helper_profiles: Ok(()),
                primitive_storage_coverage: Ok(()),
                draft4_composition: inspection
                    .derivations
                    .storage_proof_inputs
                    .draft4_composition
                    .clone(),
                entropy_lifetime_composition: Ok(()),
            },
            super::StorageProofInputs {
                caller_storage_composition: Ok(()),
                helper_profiles: Ok(()),
                primitive_storage_coverage: Err(super::Refusal::MissingComponentStoragePremise),
                draft4_composition: inspection
                    .derivations
                    .storage_proof_inputs
                    .draft4_composition
                    .clone(),
                entropy_lifetime_composition: Ok(()),
            },
            super::StorageProofInputs {
                caller_storage_composition: Ok(()),
                helper_profiles: Ok(()),
                primitive_storage_coverage: Ok(()),
                draft4_composition: Err(super::Refusal::MissingComponentStoragePremise),
                entropy_lifetime_composition: Ok(()),
            },
            super::StorageProofInputs {
                caller_storage_composition: Ok(()),
                helper_profiles: Ok(()),
                primitive_storage_coverage: Ok(()),
                draft4_composition: inspection
                    .derivations
                    .storage_proof_inputs
                    .draft4_composition
                    .clone(),
                entropy_lifetime_composition: Err(
                    super::Refusal::MissingEntropyLifetimeComposition,
                ),
            },
            super::StorageProofInputs {
                caller_storage_composition: Ok(()),
                helper_profiles: Err(super::Refusal::MissingComponentStoragePremise),
                primitive_storage_coverage: Ok(()),
                draft4_composition: inspection
                    .derivations
                    .storage_proof_inputs
                    .draft4_composition
                    .clone(),
                entropy_lifetime_composition: Ok(()),
            },
        ];
        for proof_inputs in inputs {
            assert_eq!(
                super::derive_storage_result(
                    &inspection.derivations.storage_work_join,
                    &inspection.derivations.callback_storage_peak_bytes,
                    &inspection.derivations.storage_entropy_population,
                    &proof_inputs,
                ),
                incomplete,
                "each missing source/storage proof keeps Storage incomplete"
            );
        }
    }

    fn assert_storage_proof_prerequisites_refuse_independently(inspection: &ReportInspection) {
        assert_actual_iterator_storage_effects(inspection);
        assert_source_storage_peak_join_refusals(inspection);
        assert_storage_draft4_and_primitive_coverage(inspection);
        assert_storage_entropy_lifetime_refusals(inspection);
        assert_missing_storage_proof_keeps_incomplete(inspection);
    }

    #[test]
    fn storage_lifetime_peak_predicates_reject_uncovered_overlap() {
        assert!(super::cache_construction_peak_is_covered(10, 5, 15, 15));
        assert!(!super::cache_construction_peak_is_covered(10, 5, 14, 15));
        assert!(!super::cache_construction_peak_is_covered(10, 5, 15, 14));
        assert!(!super::cache_construction_peak_is_covered(
            usize::MAX,
            1,
            0,
            0
        ));

        let release = operations::HostnameCacheReleaseScope::IsSomeAndThenClosureExit;
        assert!(super::hostname_callback_peak_is_covered(
            24, 24, 24, release
        ));
        assert!(!super::hostname_callback_peak_is_covered(
            24, 23, 24, release
        ));
        assert!(!super::hostname_callback_peak_is_covered(
            24, 24, 23, release
        ));
        assert!(!super::hostname_callback_peak_is_covered(0, 0, 0, release));
    }

    fn assert_storage_completion_refusals(inspection: &ReportInspection) {
        assert_eq!(
            inspection
                .derivations
                .single_dispatch_storage
                .as_ref()
                .map(|_| ()),
            Ok(())
        );
        assert_eq!(
            inspection
                .derivations
                .callback_storage_peak_bytes
                .as_ref()
                .map(|_| ()),
            Ok(())
        );
        let incomplete =
            super::DerivationResult::Incomplete(super::DerivationGap::StorageLifecycle);
        let missing_dispatch: Result<super::SingleDispatchStorage, super::Refusal> =
            Err(super::Refusal::StorageLifecycle);
        let missing_join: Result<super::StorageWorkJoin, super::Refusal> =
            Err(super::Refusal::StorageLifecycle);
        let missing_callback: Result<usize, super::Refusal> = Err(super::Refusal::StorageLifecycle);
        let missing_entropy: Result<super::StorageEntropyPopulation, super::Refusal> =
            Err(super::Refusal::StorageEntropyPopulation);
        assert_eq!(
            super::derive_storage_components_result(
                &missing_dispatch,
                &inspection.derivations.storage_work_join,
                &inspection.derivations.callback_storage_peak_bytes,
                &inspection.derivations.storage_entropy_population,
            ),
            incomplete,
            "missing the single-dispatch peak keeps Storage incomplete"
        );
        assert_eq!(
            super::derive_storage_components_result(
                &inspection.derivations.single_dispatch_storage,
                &missing_join,
                &inspection.derivations.callback_storage_peak_bytes,
                &inspection.derivations.storage_entropy_population,
            ),
            incomplete,
            "missing the cross-owner join keeps Storage incomplete"
        );
        assert_eq!(
            super::derive_storage_components_result(
                &inspection.derivations.single_dispatch_storage,
                &inspection.derivations.storage_work_join,
                &missing_callback,
                &inspection.derivations.storage_entropy_population,
            ),
            incomplete,
            "missing the callback peak keeps Storage incomplete"
        );
        assert_eq!(
            super::derive_storage_components_result(
                &inspection.derivations.single_dispatch_storage,
                &inspection.derivations.storage_work_join,
                &inspection.derivations.callback_storage_peak_bytes,
                &missing_entropy,
            ),
            incomplete,
            "missing the entropy population keeps Storage incomplete"
        );
    }

    fn assert_storage_entropy_count_mutations(
        storage: &super::StorageWorkJoin,
        work_counts: (u64, u64, u64, u64, u64),
    ) {
        let original_axes = [
            work_counts.0,
            work_counts.1,
            work_counts.2,
            work_counts.3,
            work_counts.4,
        ];
        for index in 0..5 {
            let mut changed = original_axes;
            changed[index] = changed[index].saturating_add(1);
            assert_ne!(changed, original_axes);
            assert_eq!(
                super::derive_storage_entropy_population(
                    storage,
                    (changed[0], changed[1], changed[2], changed[3], changed[4]),
                ),
                Err(super::Refusal::StorageEntropyPopulation),
                "Storage/Work rejects entropy-population drift at count {index}"
            );
        }

        let mut generated_aggregate_drift = storage.clone();
        generated_aggregate_drift.generated_cache_constructions_upper = generated_aggregate_drift
            .generated_cache_constructions_upper
            .saturating_add(1);
        assert_eq!(
            super::derive_storage_entropy_population(&generated_aggregate_drift, work_counts),
            Err(super::Refusal::StorageEntropyPopulation),
            "Work rejects drift from Storage's generated-cache aggregate"
        );

        let mut hostname_aggregate_drift = storage.clone();
        hostname_aggregate_drift.hostname_cache_constructions_upper = hostname_aggregate_drift
            .hostname_cache_constructions_upper
            .saturating_add(1);
        assert_eq!(
            super::derive_storage_entropy_population(&hostname_aggregate_drift, work_counts),
            Err(super::Refusal::StorageEntropyPopulation),
            "Work rejects drift from Storage's hostname-cache aggregate"
        );

        let mut total_aggregate_drift = storage.clone();
        total_aggregate_drift.cache_constructions_upper = total_aggregate_drift
            .cache_constructions_upper
            .saturating_add(1);
        assert_eq!(
            super::derive_storage_entropy_population(&total_aggregate_drift, work_counts),
            Err(super::Refusal::StorageEntropyPopulation),
            "Work rejects drift from Storage's combined cache aggregate"
        );
    }

    fn assert_storage_entropy_owner_mutations(
        storage: &super::StorageWorkJoin,
        work_counts: (u64, u64, u64, u64, u64),
    ) {
        let mut generated_owner_drift = storage.clone();
        let Some(generated_owner) = generated_owner_drift.owners.first_mut() else {
            panic!("the source-derived Storage/Work join contains owners");
        };
        generated_owner.generated_cache_constructions_upper = generated_owner
            .generated_cache_constructions_upper
            .saturating_add(1);
        assert_eq!(
            super::derive_storage_entropy_population(&generated_owner_drift, work_counts),
            Err(super::Refusal::StorageEntropyPopulation),
            "Storage owner drift is rejected before the Work entropy join"
        );

        let mut hostname_owner_drift = storage.clone();
        let Some(hostname_owner) = hostname_owner_drift.owners.first_mut() else {
            panic!("the source-derived Storage/Work join contains owners");
        };
        hostname_owner.hostname_callbacks_upper =
            hostname_owner.hostname_callbacks_upper.saturating_add(1);
        assert_eq!(
            super::derive_storage_entropy_population(&hostname_owner_drift, work_counts),
            Err(super::Refusal::StorageEntropyPopulation),
            "Storage callback drift is rejected before the Work entropy join"
        );
    }

    fn assert_storage_entropy_overflow_mutations(
        storage: &super::StorageWorkJoin,
        work_counts: (u64, u64, u64, u64, u64),
    ) {
        let mut empty_owner_population = storage.clone();
        empty_owner_population.owners.clear();
        assert_eq!(
            super::derive_storage_entropy_population(&empty_owner_population, work_counts),
            Err(super::Refusal::StorageEntropyPopulation),
            "an empty Storage owner set cannot establish entropy population"
        );

        let mut combined_population_overflow = storage.clone();
        for owner_row in &mut combined_population_overflow.owners {
            owner_row.generated_cache_constructions_upper = 0;
            owner_row.hostname_callbacks_upper = 0;
        }
        let Some(combined_overflow_owner) = combined_population_overflow.owners.first_mut() else {
            panic!("the source-derived Storage/Work join contains owners");
        };
        combined_overflow_owner.generated_cache_constructions_upper = u64::MAX;
        combined_overflow_owner.hostname_callbacks_upper = 1;
        assert_eq!(
            super::derive_storage_entropy_population(&combined_population_overflow, work_counts),
            Err(super::Refusal::StorageEntropyPopulation),
            "the combined Storage construction population refuses overflow"
        );

        let mut owner_sum_overflow = storage.clone();
        for owner_row in &mut owner_sum_overflow.owners {
            owner_row.generated_cache_constructions_upper = 0;
        }
        let mut owners = owner_sum_overflow.owners.iter_mut();
        let Some(first_owner) = owners.next() else {
            panic!("the source-derived Storage/Work join contains owners");
        };
        let Some(second_owner) = owners.next() else {
            panic!("the source-derived Storage/Work join contains multiple owners");
        };
        first_owner.generated_cache_constructions_upper = u64::MAX;
        second_owner.generated_cache_constructions_upper = 1;
        assert_eq!(
            super::derive_storage_entropy_population(&owner_sum_overflow, work_counts),
            Err(super::Refusal::StorageEntropyPopulation),
            "the Storage owner population refuses aggregation overflow"
        );

        assert!(
            work_counts.2 > 1,
            "the source-derived cache count exercises checked seed multiplication"
        );
        let overflowing_seed_counts = (
            work_counts.0,
            work_counts.1,
            work_counts.2,
            u64::MAX,
            work_counts.4,
        );
        assert_eq!(
            super::derive_storage_entropy_population(storage, overflowing_seed_counts),
            Err(super::Refusal::StorageEntropyPopulation),
            "the Work seed-entry product refuses overflow"
        );
    }

    fn assert_callback_storage_peak_ignores_invocation_multiplicity(
        inspection: &ReportInspection,
        storage: &super::StorageWorkJoin,
    ) {
        let source_peak = inspection
            .derivations
            .generated_storage
            .iter()
            .filter_map(|row| {
                row.components
                    .as_ref()
                    .map(|components| components.bundle[2])
            })
            .max()
            .unwrap_or(0);
        assert_eq!(
            super::derive_callback_storage_peak_bytes(storage),
            Ok(source_peak)
        );

        let schedules =
            super::storage_work_schedule_inputs(&inspection.derivations.generated_storage)
                .expect("actual storage schedules project to the cross-owner input");
        let mut declarations = inspection.histories.declarations.clone();
        let callback = declarations
            .iter_mut()
            .find(|row| row.hostname_callbacks_upper > 0)
            .expect("source fixture has a hostname callback owner");
        callback.hostname_callbacks_upper = callback
            .hostname_callbacks_upper
            .checked_add(1)
            .expect("callback invocation bound has headroom");
        let higher_multiplicity = super::derive_storage_work_join(&schedules, &declarations)
            .expect("a higher Work invocation bound keeps the source callback site");
        assert_eq!(
            higher_multiplicity.hostname_cache_constructions_upper,
            storage
                .hostname_cache_constructions_upper
                .checked_add(1)
                .expect("hostname bound has headroom")
        );
        assert_eq!(
            super::derive_callback_storage_peak_bytes(&higher_multiplicity),
            Ok(source_peak),
            "an extra Work invocation does not multiply one-live-callback storage"
        );
    }

    #[test]
    fn current_source_covers_every_discovered_owner() {
        let (
            catalogue_storage,
            report,
            scalar,
            (scalar_sites, scalar_counter_prefix_upper),
            input_stack_result,
            work_bounds,
            identity_support,
            numeric_controls,
            observation_controls,
            (own_types, call_census),
        ) = with_case(
            |seed, view, bodies, forwarding, hostname_lifecycle, census, coverage, dependencies| {
                let mut numeric_controls =
                    assert_current_program_correspondence(seed, view, dependencies);
                assert_current_report_rejections(
                    seed,
                    view,
                    bodies,
                    forwarding,
                    hostname_lifecycle,
                    census,
                    coverage,
                );
                let inspection = inspect_current_report(seed, view, census, dependencies).unwrap();
                assert_storage_work_join(&inspection);
                numeric_controls
                    .scalar_sites
                    .push(retain_scalar_site_control(&inspection));
                let observation_controls = collect_normal_numeric_controls(&inspection, view);
                assert_retained_build_data(&inspection, seed, view);
                assert_report_call_inventory(&inspection, view);
                assert_program_search_bounds(&inspection);
                assert_seed_entry_population(&inspection);
                assert_generated_storage_roster_and_transfers(
                    &inspection.derivations,
                    view,
                    bodies,
                );
                assert_generated_storage_components(&inspection.derivations, view);
                assert_generated_stack_sources(&inspection.derivations, bodies);
                assert_generated_dispatch_sources(&inspection.derivations, view);
                let work_bounds = retained_work_bounds(&inspection.histories, bodies);
                let caller = inspection.caller.as_ref().unwrap();
                let identity_support = [
                    "Context(ExchangeSplit)::GroupedBidders::bidder_imps",
                    "Context(ExchangeSplit)::discover_participation",
                    "Context(ExchangeSplit)::capture_grouped_request",
                    "Context(ExchangeSplit)::BidderParticipation::bidder_imps",
                    "Context(ExchangeSplit)::BidderParticipation::take_disabled_bidder_warnings",
                    "Context(ExchangeRun)::apply_sampling",
                    "Context(ExchangeRun)::record_construction_outcome",
                    "Caller(BidderTypes)::BidderName::new",
                    "Caller(BidderTypes)::BidderName::as_str",
                ]
                .map(|name| (name, caller.functions.contains_key(name)));
                let call_census = original_call_census_data(&inspection, view);
                let report = inspection.document;
                assert_eq!(report["binding"], *view.binding());
                assert_eq!(check_current_report(&report), Ok(()));
                (
                    (
                        inspection.catalogue_storage,
                        PublicNameCensus {
                            names: census.names.clone(),
                            imported_aliases: census.imported_aliases.clone(),
                        },
                    ),
                    report,
                    inspection.scalar,
                    (
                        inspection.scalar_sites,
                        inspection.numeric.scalar_counter_prefix_upper(),
                    ),
                    inspection.input_stack,
                    work_bounds,
                    identity_support,
                    numeric_controls,
                    observation_controls,
                    (inspection.own_types, call_census),
                )
            },
        );
        // Outer capture closing checks precede diagnostic publication too.
        // The inventory is not delivery or a substitute for any derivation.
        publish_original_call_census(&call_census);
        catalogue_storage_tests::assert_actual_catalogue_storage_source(
            &catalogue_storage.0,
            &catalogue_storage.1,
        );
        type_support::assert_current(&own_types);
        assert_current_input_stack(input_stack_result);
        assert_retained_work_bounds(&work_bounds);
        assert_identity_support(&identity_support);
        assert_scalar_profile(scalar);
        assert_numeric_control_groups(numeric_controls, observation_controls);
        assert_current_scalar_sites(&scalar_sites, scalar_counter_prefix_upper);
        assert_current_report_complete(&report);
    }

    #[test]
    fn current_source_closes_storage_stack_and_shape_independently_of_work() {
        let rows = with_case(
            |seed, view, _bodies, _forwarding, _hostname, census, _coverage, dependencies| {
                let inspection = inspect_current_report(seed, view, census, dependencies).unwrap();
                [
                    (
                        "storage",
                        inspection.derivations.storage,
                        inspection.document["derivations"]["storage"].clone(),
                    ),
                    (
                        "structural_stack",
                        inspection.derivations.structural_stack,
                        inspection.document["derivations"]["structural_stack"].clone(),
                    ),
                    (
                        "shape_correspondence",
                        inspection.derivations.shape_correspondence,
                        inspection.document["derivations"]["shape_correspondence"].clone(),
                    ),
                ]
            },
        );
        // Assertions follow the source window's closing checks. This records
        // the three actual source results without replacing either full gate.
        for (name, result, document) in &rows {
            assert_eq!(
                *result,
                super::DerivationResult::Complete,
                "{name}; actual results={rows:?}"
            );
            assert_eq!(*document, json!({"status":"Complete"}), "{name}");
        }
    }

    #[test]
    fn current_work_completion_refuses_a_missing_premise_without_target_layout_data() {
        with_case(
            |seed, view, _bodies, _forwarding, _hostname, census, _coverage, dependencies| {
                let mut inspection =
                    inspect_current_report(seed, view, census, dependencies).unwrap();
                let formula = |candidate: &ReportInspection| {
                    super::current_work_formula(
                        Some(candidate.facts()),
                        &candidate.derivations.work_plans,
                        &candidate.derivations.coordinator_source_work,
                        &candidate.derivations.scalar_prefix_work,
                    )
                };
                assert_eq!(formula(&inspection).map(|_| ()), Ok(()));
                inspection.numeric.clear_r1_for_control();
                let missing = formula(&inspection);
                assert_eq!(missing, Err(super::combined_work::Refusal::Source));
                assert_eq!(
                    super::current_work_results(&missing),
                    [
                        super::DerivationResult::Incomplete(super::DerivationGap::PrimitiveWork),
                        super::DerivationResult::Incomplete(super::DerivationGap::CallerAttempts),
                    ]
                );
            },
        );
    }

    #[test]
    fn current_storage_refuses_a_missing_real_primitive_effect_and_draft4_work_owner() {
        with_case(
            |seed, view, _bodies, _forwarding, _hostname, census, _coverage, dependencies| {
                let mut inspection =
                    inspect_current_report(seed, view, census, dependencies).unwrap();
                let original = &inspection.derivations.storage_proof_inputs;
                assert_eq!(original.primitive_storage_coverage, Ok(()));
                assert_eq!(original.draft4_composition.as_ref().map(|_| ()), Ok(()));
                let mut cases = 0_usize;
                for owner in 0..inspection.derivations.generated_storage.len() {
                    let primitives = inspection.derivations.generated_storage[owner]
                        .schedule
                        .primitive_storage()
                        .count();
                    for ordinal in 0..primitives {
                        let effect = inspection.derivations.generated_storage[owner]
                            .schedule
                            .replace_primitive_effect_for_control(ordinal, None)
                            .unwrap();
                        let changed = super::StorageProofInputs::from_source_schedules(
                            &inspection.derivations.generated_storage,
                            &inspection.derivations.single_dispatch_storage,
                            &inspection.derivations.storage_work_join,
                            &inspection.derivations.storage_entropy_population,
                            Ok(()),
                            Ok(()),
                        );
                        assert_eq!(
                            changed.primitive_storage_coverage,
                            Err(super::Refusal::MissingComponentStoragePremise)
                        );
                        assert_eq!(
                            inspection.derivations.generated_storage[owner]
                                .schedule
                                .replace_primitive_effect_for_control(ordinal, Some(effect)),
                            None
                        );
                        cases = cases.checked_add(1).unwrap();
                    }
                }
                assert!(cases > 0);
                let key = inspection
                    .derivations
                    .storage_proof_inputs
                    .draft4_composition
                    .as_ref()
                    .unwrap()
                    .owners
                    .first()
                    .map(|owner| (owner.owner.clone(), owner.marker.clone()))
                    .unwrap();
                let removed = inspection
                    .derivations
                    .work_plans
                    .generated
                    .as_mut()
                    .unwrap()
                    .declarations
                    .remove(&key)
                    .unwrap();
                let mut changed = inspection.derivations.storage_proof_inputs.clone();
                changed.join_work_draft4_owners(&inspection.derivations.work_plans.generated);
                assert_eq!(
                    changed.draft4_composition,
                    Err(super::Refusal::MissingComponentStoragePremise)
                );
                inspection
                    .derivations
                    .work_plans
                    .generated
                    .as_mut()
                    .unwrap()
                    .declarations
                    .insert(key, removed);
                let mut restored = inspection.derivations.storage_proof_inputs.clone();
                restored.join_work_draft4_owners(&inspection.derivations.work_plans.generated);
                assert_eq!(restored, inspection.derivations.storage_proof_inputs);
            },
        );
    }

    #[test]
    fn current_dispatcher_rejoins_exact_roots_populations_and_required_consumers() {
        with_case(
            |seed, view, _bodies, _forwarding, _hostname, census, _coverage, dependencies| {
                let inspection = inspect_current_report(seed, view, census, dependencies).unwrap();
                super::generated_work::assert_source_projection_diagnostics(&inspection);
                let generated = inspection
                    .derivations
                    .work_plans
                    .generated
                    .as_ref()
                    .unwrap();
                let mut expression = operations::premises::generated::symbolic::fold(
                    &inspection.numeric.generated(),
                    generated,
                    &inspection.histories,
                    inspection.format_stack.as_ref().unwrap(),
                    &inspection.calls,
                )
                .unwrap();
                let dispatcher = inspection
                    .derivations
                    .work_plans
                    .dispatcher
                    .as_ref()
                    .unwrap();
                super::dispatcher_work::assert_source_expression_controls(
                    dispatcher,
                    &mut expression,
                );
            },
        );
    }

    fn assert_storage_work_join_refusals(
        schedules: &[GeneratedStorageSchedule],
        declarations: &[work::DeclarationHistory],
    ) {
        let schedule_inputs = storage_work_schedule_inputs(schedules).unwrap();
        assert_storage_work_identity_refusals(&schedule_inputs, declarations);
        assert_storage_work_option_map_site_refusals(&schedule_inputs, declarations);
        assert_storage_initializer_path_refusals(&schedule_inputs, declarations);
        assert_storage_work_dispatch_refusals(&schedule_inputs, declarations);
        assert_storage_work_callback_work_refusals(&schedule_inputs, declarations);
        assert_storage_work_callback_storage_refusals(&schedule_inputs, declarations);
    }

    fn assert_actual_format_stack_join(inspection: &ReportInspection) {
        let formats = inspection
            .derivations
            .format_stack_source
            .as_ref()
            .expect("actual UUID/hostname bodies replace their generated markers");
        let outer = inspection
            .derivations
            .partial_structural_stack_source
            .as_ref()
            .unwrap();
        assert_eq!(formats.source.paths.len(), 23);
        assert_eq!(formats.source.bindings.len(), 2);
        assert_eq!(formats.source.decoded.elements, 16);
        assert!(!formats.source.decoded.escapes);
        assert_eq!(formats.native_readiness.callee, "get");
        assert_eq!(
            formats.native_readiness.receiver.as_deref(),
            Some("INITIALIZED")
        );
        assert_eq!(
            formats.covered_sites,
            outer.unexpanded_own_helpers.iter().cloned().collect()
        );
        assert_eq!(
            formats.covered_sites.len(),
            outer.unexpanded_own_helpers.len()
        );
        assert!(!formats.covered_sites.is_empty());
        assert!(formats.source.target_frames_unavailable);
        for path in &formats.paths {
            assert_eq!(path.function, path.format_path.function);
            assert!(formats.covered_sites.contains(&(
                path.owner.clone(),
                path.marker.clone(),
                path.site.clone()
            )));
            assert_eq!(super::check_format_path_shape(&path.format_path), Ok(()));
            assert!(
                path.generated_path
                    .duties
                    .iter()
                    .any(|duty| duty.site == path.site
                        && super::generated_format_function(&duty.kind) == Ok(Some(path.function)))
            );
            assert!(!path.source_prefix.is_empty());
        }
        assert_format_initializer_refusals(formats, outer);
        assert_actual_readiness_join(formats, outer, &inspection.histories);
        assert_format_site_refusals();
        let mut wrong_root = formats.source.paths.first().unwrap().clone();
        wrong_root.active[0] = stack::FormatFrame::Function(match wrong_root.function {
            stack::FormatFunction::Uuid => stack::FormatFunction::Hostname,
            stack::FormatFunction::Hostname => stack::FormatFunction::Uuid,
        });
        assert_eq!(
            super::check_format_path_shape(&wrong_root),
            Err(Refusal::IncompleteSource)
        );
    }

    fn assert_actual_readiness_join(
        formats: &super::FormatStackSourceComposition,
        outer: &super::StructuralStackSourceComposition,
        histories: &work::SourceHistories,
    ) {
        let expected = outer
            .owners
            .iter()
            .map(|row| (row.owner.clone(), row.marker.clone()))
            .collect::<BTreeSet<_>>();
        assert!(!expected.is_empty());
        assert_eq!(
            formats.readiness.keys().cloned().collect::<BTreeSet<_>>(),
            expected
        );
        for ((owner, marker), source) in &formats.readiness {
            let recipe = super::generated_cleanup_recipe(owner, marker, histories).unwrap();
            assert_eq!(
                stack::generated_cell_readiness_source(recipe, marker),
                Ok(source.clone())
            );
            assert_eq!(&source.marker, marker);
            assert_eq!(source.forced.len(), source.declared_programs.len());
            assert_eq!(
                source
                    .forced
                    .iter()
                    .map(|row| &row.program)
                    .collect::<BTreeSet<_>>(),
                source.declared_programs.iter().collect::<BTreeSet<_>>()
            );
            assert_eq!(source.original_body.site.function, source.function);
            for force in &source.forced {
                assert_eq!(force.update.function, source.function);
                assert_eq!(force.predicate.function, source.function);
                assert_eq!(force.read.function, source.function);
            }
        }
        assert_eq!(
            super::derive_generated_readiness(&[], histories),
            Err(Refusal::IncompleteSource)
        );
        let mut duplicated = outer.owners.clone();
        duplicated.push(outer.owners.first().unwrap().clone());
        assert_eq!(
            super::derive_generated_readiness(&duplicated, histories),
            Err(Refusal::IncompleteSource)
        );
        let mut wrong_owner = outer.owners.clone();
        wrong_owner.first_mut().unwrap().marker.push_str("_missing");
        assert_eq!(
            super::derive_generated_readiness(&wrong_owner, histories),
            Err(Refusal::IncompleteSource)
        );
    }

    fn assert_format_initializer_refusals(
        formats: &super::FormatStackSourceComposition,
        outer: &super::StructuralStackSourceComposition,
    ) {
        let auxiliary = vec![syn::Item::Fn(
            formats.generated_initializer.clone().into_syntax(),
        )];
        assert_eq!(
            super::checked_generated_cell_initializer(&auxiliary, &outer.owners),
            Ok(formats.generated_initializer.clone())
        );
        assert_eq!(
            super::checked_generated_cell_initializer(&[], &outer.owners),
            Err(Refusal::IncompleteSource)
        );
        assert_eq!(
            super::checked_generated_cell_initializer(
                &[auxiliary[0].clone(), auxiliary[0].clone()],
                &outer.owners
            ),
            Err(Refusal::IncompleteSource)
        );
        let mut original_paths = Vec::new();
        let [syn::Stmt::Expr(expression, None)] =
            formats.generated_initializer.block.stmts.as_slice()
        else {
            panic!("actual initializer expression");
        };
        super::initializer_paths(expression, &mut original_paths).unwrap();
        assert!(original_paths.len() > 1);
        let mut missing_paths = original_paths.clone();
        missing_paths.pop().unwrap();
        let first = original_paths.first().unwrap();
        let duplicate: syn::Block = syn::parse2(quote::quote! {
            { #(#original_paths())&&* && #first() }
        })
        .unwrap();
        let missing: syn::Block =
            syn::parse2(quote::quote! { { #(#missing_paths())&&* } }).unwrap();
        for block in [
            duplicate,
            missing,
            syn::parse_quote!({ false }),
            syn::parse_quote!({ true }),
        ] {
            let mut function = formats.generated_initializer.clone();
            function.block = Box::new(block);
            assert_eq!(
                super::checked_generated_cell_initializer(
                    &[syn::Item::Fn(function.into_syntax())],
                    &outer.owners
                ),
                Err(Refusal::IncompleteSource)
            );
        }
        let mut visibility = formats.generated_initializer.clone();
        visibility.vis = syn::parse_quote!(pub);
        assert_eq!(
            super::checked_generated_cell_initializer(
                &[syn::Item::Fn(visibility.into_syntax())],
                &outer.owners
            ),
            Err(Refusal::IncompleteSource)
        );
    }

    fn assert_format_site_refusals() {
        for function in [stack::FormatFunction::Uuid, stack::FormatFunction::Hostname] {
            assert_eq!(
                super::generated_format_function(&stack::SourceStackDutyKind::Primitive {
                    primitive: function.primitive(),
                    callee: function.callee().to_owned(),
                }),
                Ok(Some(function))
            );
            for (primitive, callee) in [
                (function.primitive(), "fake::unrelated".to_owned()),
                (
                    operations::Primitive::ValueAccess,
                    function.callee().to_owned(),
                ),
            ] {
                assert_eq!(
                    super::generated_format_function(&stack::SourceStackDutyKind::Primitive {
                        primitive,
                        callee,
                    }),
                    Err(Refusal::IncompleteSource)
                );
            }
        }
    }

    fn assert_coordinator_source_work(inspection: &ReportInspection) {
        super::caller_work::assert_inspection(inspection);
        super::combined_work::assert_actual_source(inspection);
        assert_symbolic_storage_source_algebra(inspection);
        assert_actual_symbolic_storage_parts(inspection);
        assert_actual_caller_storage_source(inspection);
        assert_actual_coordinator_scalar_storage(
            inspection
                .derivations
                .coordinator_scalar_storage
                .as_ref()
                .expect("matched coordinator/scalar sources carry scoped storage dispositions"),
        );
        let coordinator = inspection
            .derivations
            .coordinator_source_work
            .as_ref()
            .expect("actual source coordinator roles retain approved H/E bases");
        assert_eq!(coordinator.source.effects.len(), 22);
        assert_eq!(coordinator.source.transfers.len(), 57);
        assert_eq!(
            coordinator.source.own.as_ref().map(|_| ()),
            Ok(()),
            "actual own events: {:?}",
            coordinator.source.own
        );
        let base = coordinator.base_effects.components();
        assert_actual_preflight_join(coordinator);
        for (index, expected) in [
            (0, 688),
            (1, 254),
            (5, 254),
            (6, 0),
            (7, 88_064),
            (10, 11_008),
            (12, 11_008),
        ] {
            assert_eq!(base[index], Some(expected));
        }
    }

    fn assert_actual_symbolic_storage_parts(inspection: &ReportInspection) {
        let parts = inspection
            .derivations
            .symbolic_storage_source
            .as_ref()
            .expect("actual source/type/premise storage operands close together");
        let caller = inspection
            .derivations
            .caller_storage_source
            .as_ref()
            .unwrap();
        let coordinator = inspection
            .derivations
            .coordinator_scalar_storage
            .as_ref()
            .unwrap();
        assert_eq!(
            &parts.existing_request_owner,
            caller.coverage.borrowed_storage()
        );
        assert_eq!(parts.coordinator, coordinator.native_helpers);
        assert_eq!(parts.coordinator_effects, coordinator.sites);
        assert_eq!(parts.scalar_exclusion, coordinator.scalar_exclusion);
        assert!(!parts.catalogue_owners.is_empty());
        assert!(!parts.format_paths.is_empty());
        assert!(
            parts
                .helper_effects
                .components()
                .iter()
                .any(|component| component.is_some_and(|value| value > 0))
        );
        assert_eq!(
            super::reached_storage_effects(&inspection.derivations.generated_storage),
            Ok(parts.primitives.clone())
        );
        assert_eq!(
            super::checked_reporting_handoff(caller),
            Ok(parts.external_reporting_handoff.clone())
        );
        assert_eq!(
            super::entropy_storage_constructors(&inspection.derivations.generated_storage),
            Ok(parts.entropy.clone())
        );
        let outer = inspection
            .derivations
            .partial_structural_stack_source
            .as_ref()
            .unwrap();
        assert_eq!(
            super::checked_storage_expiry(caller, outer),
            Ok(parts.expiry.clone())
        );
        assert_actual_symbolic_storage_expression(parts, caller);
    }

    fn assert_actual_symbolic_storage_expression(
        parts: &super::SymbolicStorageParts,
        caller: &super::CallerStorageSourceComposition,
    ) {
        let super::SymbolicStorageExpression::Sum(terms) = &parts.expression else {
            panic!("schema contributions retain conservative overlap");
        };
        let [
            super::SymbolicStorageExpression::SchemaReporting(reporting),
            super::SymbolicStorageExpression::SerialDispatch(serial),
            super::SymbolicStorageExpression::BorrowedEnvironments {
                environments,
                inline_upper,
            },
            super::SymbolicStorageExpression::EntropyBoundaries(entropy),
        ] = terms.as_slice()
        else {
            panic!("reporting, serial temporaries, borrowed environments");
        };
        assert_eq!(&**reporting, caller.coverage.reporting_requested_bytes());
        assert!(!serial.owner_peaks.is_empty());
        assert!(!environments.is_empty());
        assert!(*inline_upper > 0);
        assert_eq!(
            parts.entropy.slot,
            super::THREAD_RETAINED_RANDOM_STATE_STORAGE_FACT
        );
        assert_eq!(
            parts.entropy.constructor_service_slot,
            "entropy_service_facts"
        );
        assert_eq!(parts.entropy.target_bytes, None);
        assert_eq!(&**entropy, &parts.entropy);
        assert!(!parts.entropy.constructors.is_empty());
        assert!(!parts.default_release.premise().targets().is_empty());
        for (owner, _) in &caller.fields {
            assert_eq!(
                parts.default_release.effect(owner),
                Ok(type_support::RequestedHeapReleaseEffect::ReleaseExistingOnly)
            );
        }
    }

    fn independent_symbolic_serial_storage(
        inspection: &ReportInspection,
    ) -> super::SingleDispatchStorage {
        let mut peaks = inspection
            .derivations
            .single_dispatch_storage
            .as_ref()
            .unwrap()
            .owner_peaks
            .clone();
        for schedule in &inspection.derivations.generated_storage {
            if schedule
                .schedule
                .primitive_storage()
                .any(|(_, _, _, effect)| {
                    effect == Some(super::storage::PrimitiveStorageEffect::Draft4StringTemporary)
                })
            {
                let peak = peaks
                    .get_mut(&(schedule.owner.clone(), schedule.marker.clone()))
                    .unwrap();
                *peak = peak
                    .checked_add(super::DRAFT4_TEMPORARY_PEAK_BYTES)
                    .unwrap();
            }
        }
        let peak_bytes = peaks.values().copied().max().unwrap();
        super::SingleDispatchStorage {
            owner_peaks: peaks,
            peak_bytes,
        }
    }

    fn assert_symbolic_storage_source_algebra(inspection: &ReportInspection) {
        use super::SymbolicStorageExpression::{
            BorrowedEnvironments, EntropyBoundaries, SchemaReporting, SerialDispatch, Sum,
        };
        let parts = inspection
            .derivations
            .symbolic_storage_source
            .as_ref()
            .unwrap();
        let caller = inspection
            .derivations
            .caller_storage_source
            .as_ref()
            .unwrap();
        let native = inspection
            .derivations
            .coordinator_source_work
            .as_ref()
            .unwrap()
            .source
            .native_closures
            .as_ref()
            .unwrap();
        let inline_upper = native
            .environments
            .iter()
            .try_fold(0_u64, |total, lifetime| {
                let slots = lifetime
                    .environment
                    .capture_occurrences_upper
                    .checked_add(1)?;
                total.checked_add(slots.checked_mul(128)?)
            })
            .unwrap();
        assert_eq!(
            parts.expression,
            Sum(vec![
                SchemaReporting(Box::new(
                    caller.coverage.reporting_requested_bytes().clone()
                )),
                SerialDispatch(independent_symbolic_serial_storage(inspection)),
                BorrowedEnvironments {
                    environments: native.environments.clone(),
                    inline_upper
                },
                EntropyBoundaries(Box::new(parts.entropy.clone())),
            ])
        );
        // The source owner already requires this receipt in common_coverage.
        // Retain that check here; do not introduce a second proof owner/gate.
        let inputs = inspection
            .caller
            .as_ref()
            .unwrap()
            .storage_coverage_inputs()
            .unwrap();
        assert_eq!(
            caller.coverage.imp_preservation(),
            inputs.imp_preservation()
        );
        let mut unknown = caller.fields[1].0.clone();
        unknown.name.push_str("_Unlisted");
        assert_eq!(
            parts.default_release.effect(&unknown).map_err(|_error| ()),
            Err(())
        );
        assert_eq!(parts.entropy.target_bytes, None);
        assert_eq!(
            parts.entropy.constructor_service_slot,
            "entropy_service_facts"
        );
        assert_eq!(
            parts.entropy.slot,
            super::THREAD_RETAINED_RANDOM_STATE_STORAGE_FACT
        );
    }

    fn assert_actual_caller_storage_source(inspection: &ReportInspection) {
        let source = inspection
            .derivations
            .caller_storage_source
            .as_ref()
            .expect("actual caller source binds to original paired type owners");
        let names = source
            .fields
            .iter()
            .map(|(id, _)| id.name.as_str())
            .collect::<Vec<_>>();
        assert_eq!(
            names,
            [
                "BidRequest",
                "Imp",
                "ErrorEntry",
                "PerBidderRequest",
                "BidderName"
            ]
        );
        assert_eq!(source.protocols.len(), 8);
        assert_eq!(source.requirements.len(), 5);
        assert_eq!(
            source.request_fields,
            [
                type_support::Rule::Vector(Box::new(type_support::Rule::Own(
                    source.fields[1].0.clone()
                ))),
                type_support::Rule::Own(source.fields[0].0.clone()),
            ]
        );
        assert!(!source.request_limits.is_empty());
        let borrowed = source.coverage.borrowed_storage();
        assert_eq!(
            borrowed.owners().map(|id| id.name.as_str()),
            [
                "NormalizedBidRequest",
                "BidRequest",
                "PerBidderRequest",
                "Imp"
            ]
        );
        assert_eq!(
            source.coverage.reporting_requested_bytes(),
            &source.requested_bytes_upper
        );
        assert_eq!(
            source
                .protocols
                .iter()
                .filter(|protocol| {
                    protocol.effect ==
            type_support::SchemaLifeEffect::PushTransfersOrRetiresItsInitializedArgumentOnUnwind
                })
                .count(),
            2
        );
        let rules = inspection.derivations.owned_type_rules.as_ref().unwrap();
        for (owner, rule) in &source.fields {
            assert_eq!(rules.nodes.get(owner), Some(rule));
        }
        for protocol in &source.protocols {
            for owner in &protocol.owners {
                assert!(rules.nodes.contains_key(owner));
            }
        }
        assert!(matches!(
            source.requested_bytes_upper,
            type_support::CallerStorageBound::Multiply(_)
        ));
    }

    fn assert_actual_preflight_join(coordinator: &super::CoordinatorSourceWork) {
        assert_actual_native_closure_join(coordinator);
        let preflight = coordinator
            .source
            .preflight
            .as_ref()
            .expect("actual source owns Input/Counter prefixes");
        assert_eq!(preflight.sites.len(), 47);
        let h = preflight
            .sites
            .iter()
            .filter(|site| site.effect.premise == operations::premises::Premise::H)
            .count();
        let e = preflight
            .sites
            .iter()
            .filter(|site| site.effect.premise == operations::premises::Premise::E)
            .count();
        assert_eq!((h, e), (13, 34));
        assert_eq!(preflight.scalar.input_caps, [0x0001_0000, 4_096]);
        assert_eq!(preflight.scalar.counter_prefix_upper, 458_741);
        assert_eq!(preflight.scalar.attempts, 1);
        assert!(!preflight.iterators.is_empty());
        assert!(!preflight.transfers.is_empty());
        let combined = coordinator.preflight_helpers_and_own.components();
        for index in [0, 1, 2, 3, 5, 6, 7, 10, 12] {
            assert!(combined.get(index).is_some_and(Option::is_some));
        }
        let own = coordinator.input_counter_own.components();
        for index in [0, 1, 5] {
            assert!(own.get(index).is_some_and(Option::is_some));
        }
        for index in [4, 8, 9, 11, 13] {
            assert_eq!(
                combined.get(index),
                Some(&None),
                "scope does not grant other work owners"
            );
        }
    }

    fn assert_actual_native_closure_join(coordinator: &super::CoordinatorSourceWork) {
        let native = coordinator
            .source
            .native_closures
            .as_ref()
            .expect("actual Native/Budget work retains source-bound captures and fallback");
        let selected = native
            .environments
            .iter()
            .filter(|environment| {
                matches!(
                    environment.environment.identity.function.as_str(),
                    "Native::validate_native_parameters"
                        | "Budget::SchemaWorkBudget::evaluate"
                        | "ExchangeSchema::admit"
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(selected.len(), 9);
        assert_owner_adapter_port_roster(coordinator);
        assert_eq!(native.extra_transfers.len(), 5);
        assert!(
            native
                .transfers
                .iter()
                .all(|transfer| transfer.scope == work::TransferScope::ApprovedFixedProtocol)
        );
        assert_eq!(
            native
                .own
                .populations
                .iter()
                .filter(|population| population.bound == work::OwnPopulationBound::Unresolved)
                .count(),
            0
        );
        assert_eq!(native.fallback_e_upper, 1);
        assert_eq!(native.fallback.stage, work::CoordinatorStage::Admitted);
        assert_eq!(native.expiry_environment.capture_occurrences_upper, 2);
        assert!(
            selected
                .iter()
                .all(|environment| environment.environment.captures.iter().all(
                    |capture| matches!(
                        capture.access,
                        work::closure_env::CaptureAccess::SharedBorrow
                            | work::closure_env::CaptureAccess::MutableBorrow
                    )
                ))
        );
        native
            .own_work(1, 1, 1)
            .expect("actual normal path resolves every source population");
        assert_eq!(
            native.own_work(1, 0, 1).err(),
            Some(work::source_events::Refusal::PopulationRoster)
        );
    }

    fn assert_owner_adapter_port_roster(coordinator: &super::CoordinatorSourceWork) {
        use work::{CoordinatorHelper, TransferPort};

        let native = coordinator.source.native_closures.as_ref().unwrap();
        let mut owners = coordinator.source.projection.sites.iter().filter(|site| {
            site.helper == CoordinatorHelper::FixedShell
                && site.call.callee == "ok_or"
                && site.call.arguments == ["NativeSchemaError :: Unavailable"]
        });
        let owner = owners.next().unwrap();
        assert!(owners.next().is_none());
        assert_eq!(owner.signature.receiver.rust_type, "Option<&'static str>");
        let (added, original): (Vec<_>, Vec<_>) = native.transfers.iter().partition(|transfer| {
            transfer.function == owner.call.function && transfer.ordinal == owner.call.ordinal
        });
        assert_eq!(original.len(), 51);
        assert_eq!(added.len(), 6);
        assert_eq!(native.transfers.len(), 57);
        assert_eq!(coordinator.source.projection.sites.len(), 22);
        assert_eq!(
            added
                .iter()
                .map(|transfer| transfer.port.clone())
                .collect::<BTreeSet<_>>(),
            BTreeSet::from([
                TransferPort::Receiver,
                TransferPort::Argument(0),
                TransferPort::Result,
                TransferPort::PropagationOutput,
                TransferPort::Residual,
                TransferPort::ResidualDestination,
            ])
        );
    }

    fn assert_scalar_prefix_work(inspection: &ReportInspection) {
        assert_eq!(inspection.derivations.source_policy, Ok([1_024, 16, 128]));
        let scalar_prefix = inspection
            .derivations
            .scalar_prefix_work
            .as_ref()
            .expect("the actual scalar source/provider join supplies conditional P_i data");
        assert_eq!(scalar_prefix.input_caps, [0x0001_0000, 4_096]);
        assert_eq!(scalar_prefix.attempts, 1);
        assert_eq!(scalar_prefix.counter_prefix_upper, 458_741);
        assert_eq!(scalar_prefix.per_attempt, scalar_prefix.total);
        let components = scalar_prefix.total.components();
        for index in [0, 6, 7] {
            assert_eq!(components[index], Some(1_146_880));
        }
        for index in [1, 2, 3, 4, 5, 8, 9, 10, 11, 12, 13] {
            assert_eq!(
                components[index], None,
                "S1/S2 do not invent other helper or own Counter effects"
            );
        }
    }

    fn assert_generated_semantic_counts(inspection: &ReportInspection) {
        let absence = inspection
            .derivations
            .generated_structural_absence
            .as_ref()
            .unwrap();
        let owners = inspection
            .histories
            .declarations
            .iter()
            .map(|declaration| (declaration.owner.clone(), declaration.marker.clone()))
            .collect::<BTreeSet<_>>();
        assert!(!owners.is_empty());
        assert_eq!(absence.keys().cloned().collect::<BTreeSet<_>>(), owners);
        assert!(absence.values().all(|proof| proof.effect_input() == (0, 0)));
        let property = inspection
            .derivations
            .generated_property_sources
            .as_ref()
            .expect("actual generated property exams retain own/I1/J1 correspondence");
        assert_eq!(property.keys().cloned().collect::<BTreeSet<_>>(), owners);
        for source in property.values() {
            assert_eq!(source.property_visits_upper().map(|_| ()), Ok(()));
            assert!(source.property_visits_upper().unwrap() >= source.own_rule_upper());
        }
    }

    fn assert_storage_work_join(inspection: &ReportInspection) {
        assert_coordinator_source_work(inspection);
        assert_scalar_prefix_work(inspection);
        assert_generated_semantic_counts(inspection);
        assert_actual_format_stack_join(inspection);
        let storage_work = match &inspection.derivations.storage_work_join {
            Ok(join) => join,
            Err(reason) => panic!(
                "actual storage/work join refused: {reason:?}; {}",
                storage_work_join_refusal_detail(inspection)
            ),
        };
        let generated_upper = inspection
            .histories
            .declarations
            .iter()
            .flat_map(|row| &row.programs)
            .map(|program| program.cache_constructions_upper)
            .try_fold(0_u64, u64::checked_add)
            .expect("source-bounded generated cache total fits u64");
        let hostname_upper = inspection
            .histories
            .declarations
            .iter()
            .map(|row| row.hostname_callbacks_upper)
            .try_fold(0_u64, u64::checked_add)
            .expect("source-bounded hostname cache total fits u64");
        let total_upper = generated_upper
            .checked_add(hostname_upper)
            .expect("source-bounded cache construction total fits u64");
        assert_eq!(
            storage_work.owners.len(),
            inspection.histories.declarations.len()
        );
        assert_eq!(
            storage_work.generated_cache_constructions_upper,
            generated_upper
        );
        assert_eq!(
            storage_work.hostname_cache_constructions_upper,
            hostname_upper
        );
        assert_eq!(storage_work.cache_constructions_upper, total_upper);
        for row in &storage_work.owners {
            let declaration = inspection
                .histories
                .declarations
                .iter()
                .find(|declaration| {
                    declaration.owner == row.owner && declaration.marker == row.marker
                })
                .unwrap();
            let schedule = inspection
                .derivations
                .generated_storage
                .iter()
                .find(|schedule| schedule.owner == row.owner && schedule.marker == row.marker)
                .unwrap();
            let components = schedule.components.as_ref().unwrap();
            assert_storage_work_owner_site_and_programs(
                row,
                declaration,
                &schedule.lifecycle.option_map_transfer.site,
            );
            assert_eq!(
                row.hostname_callback_sites,
                u64::try_from(
                    schedule
                        .schedule
                        .callbacks()
                        .filter(|(_, helper, _)| *helper == operations::Primitive::HostnameFormat)
                        .count()
                )
                .unwrap()
            );
            assert_eq!(
                row.hostname_validation_callback_sites,
                u64::try_from(declaration.hostname_validation_callback_sites.len()).unwrap()
            );
            assert_eq!(
                row.hostname_callbacks_per_validation,
                declaration.hostname_callbacks_per_validation
            );
            assert_eq!(
                row.hostname_callbacks_upper,
                declaration.hostname_callbacks_upper
            );
            assert_eq!(row.callback_storage_bytes_once, components.bundle[2]);
            assert_eq!(row.bundle_peak_bytes, components.bundle[3]);
        }
        assert_storage_work_join_refusals(
            &inspection.derivations.generated_storage,
            &inspection.histories.declarations,
        );
        assert_callback_storage_peak_ignores_invocation_multiplicity(inspection, storage_work);
    }

    fn assert_storage_work_owner_site_and_programs(
        row: &super::StorageWorkOwnerJoin,
        declaration: &work::DeclarationHistory,
        storage_site: &operations::model::Site,
    ) {
        assert_eq!(row.option_map_transfer_site, *storage_site);
        assert_eq!(
            declaration.factory_wrapper_map_site.as_ref(),
            Some(&row.option_map_transfer_site)
        );
        let mut programs = declaration
            .programs
            .iter()
            .map(|program| program.history.identity.clone())
            .collect::<Vec<_>>();
        programs.sort();
        assert_eq!(row.programs, programs);
        assert_eq!(
            row.generated_cache_constructions_upper,
            declaration
                .programs
                .iter()
                .map(|program| program.cache_constructions_upper)
                .sum::<u64>()
        );
    }

    fn assert_storage_work_option_map_site_refusals(
        schedules: &[super::StorageWorkScheduleInput],
        declarations: &[work::DeclarationHistory],
    ) {
        let expected = Err(Refusal::StorageLifecycle);
        for schedule in schedules {
            let declaration = declarations
                .iter()
                .find(|declaration| {
                    declaration.owner == schedule.owner && declaration.marker == schedule.marker
                })
                .expect("each Storage owner has a Work declaration");
            assert_eq!(
                declaration.factory_wrapper_map_site.as_ref(),
                Some(&schedule.option_map_transfer_site),
                "Storage and Work independently identify the same wrapper Option::map site"
            );
        }

        let mut storage_site_drift = schedules.to_vec();
        storage_site_drift[0]
            .option_map_transfer_site
            .lexical
            .push(usize::MAX);

        let mut work_site_drift = declarations.to_vec();
        let work_site_drift_declaration = work_site_drift
            .iter_mut()
            .find(|declaration| declaration.factory_wrapper_map_site.is_some())
            .expect("source fixture has a Work wrapper Option::map site");
        work_site_drift_declaration
            .factory_wrapper_map_site
            .as_mut()
            .expect("selected Work declaration has a wrapper site")
            .lexical
            .push(usize::MAX);

        let mut missing_work_site = declarations.to_vec();
        let missing_site_declaration = missing_work_site
            .iter_mut()
            .find(|declaration| declaration.factory_wrapper_map_site.is_some())
            .expect("source fixture has a Work wrapper Option::map site");
        missing_site_declaration.factory_wrapper_map_site = None;

        assert_eq!(
            [
                storage_work_outcome(derive_storage_work_join(&storage_site_drift, declarations,)),
                storage_work_outcome(derive_storage_work_join(schedules, &work_site_drift,)),
                storage_work_outcome(derive_storage_work_join(schedules, &missing_work_site,)),
            ],
            [expected; 3]
        );
    }

    fn storage_work_join_refusal_detail(inspection: &ReportInspection) -> String {
        let schedules =
            match super::storage_work_schedule_inputs(&inspection.derivations.generated_storage) {
                Ok(schedules) => schedules,
                Err(reason) => return format!("schedule projection refused: {reason:?}"),
            };
        let schedule_ids = schedules
            .iter()
            .map(|row| (row.owner.as_str(), row.marker.as_str()))
            .collect::<Vec<_>>();
        let declaration_ids = inspection
            .histories
            .declarations
            .iter()
            .map(|row| (row.owner.as_str(), row.marker.as_str()))
            .collect::<Vec<_>>();
        let owner_results = schedules
            .iter()
            .map(|schedule| {
                let matched_declaration = inspection.histories.declarations.iter().find(|row| {
                    row.owner == schedule.owner && row.marker == schedule.marker
                });
                match matched_declaration {
                    Some(declaration_row) => format!(
                        "{}/{}: {:?}; init={:?}; work_programs={:?}; factory_sites={:?}; validation_sites={:?}; callbacks={}/{}, cleanup={}, stored_sites={:?}, bundle={:?}",
                        schedule.owner,
                        schedule.marker,
                        super::derive_storage_work_owner_join(schedule, declaration_row),
                        schedule.initializer_programs,
                        declaration_row
                            .programs
                            .iter()
                            .map(|program| (
                                program.history.identity.as_str(),
                                program.cache_constructions_upper,
                            ))
                            .collect::<Vec<_>>(),
                        declaration_row.hostname_factory_callback_sites,
                        declaration_row.hostname_validation_callback_sites,
                        declaration_row.hostname_callbacks_per_validation,
                        declaration_row.hostname_callbacks_upper,
                        schedule.cleanup_hostname_callbacks,
                        schedule
                            .callback_storage
                            .iter()
                            .map(|callback| &callback.site)
                            .collect::<Vec<_>>(),
                        schedule.bundle,
                    ),
                    None => format!(
                        "{}/{}: missing declaration",
                        schedule.owner, schedule.marker
                    ),
                }
            })
            .collect::<Vec<_>>();
        format!(
            "schedule_ids={schedule_ids:?}; declaration_ids={declaration_ids:?}; owner_results={owner_results:?}"
        )
    }

    fn assert_storage_work_identity_refusals(
        schedules: &[super::StorageWorkScheduleInput],
        declarations: &[work::DeclarationHistory],
    ) {
        let expected = Err(Refusal::StorageLifecycle);
        let mut duplicate_schedule = schedules.to_vec();
        let last = duplicate_schedule
            .len()
            .checked_sub(1)
            .expect("source fixture includes an owner schedule");
        duplicate_schedule[last] = duplicate_schedule
            .first()
            .cloned()
            .expect("source fixture includes an owner schedule");

        let mut duplicate_declaration = declarations.to_vec();
        duplicate_declaration[1] = duplicate_declaration[0].clone();
        let mut mismatched_owner = declarations.to_vec();
        mismatched_owner[0].marker.push_str("_drift");
        let mut missing_program = declarations.to_vec();
        let missing_program_declaration = missing_program
            .iter_mut()
            .find(|declaration| !declaration.programs.is_empty())
            .expect("source fixture includes a generated cache owner");
        missing_program_declaration.programs.pop();
        let mut duplicate_program = declarations.to_vec();
        let duplicate_program_declaration = duplicate_program
            .iter_mut()
            .find(|declaration| declaration.programs.len() > 1)
            .expect("source fixture includes an owner with multiple programs");
        duplicate_program_declaration.programs[1].history.identity = duplicate_program_declaration
            .programs[0]
            .history
            .identity
            .clone();
        let schedule_prefix_len = schedules
            .len()
            .checked_sub(1)
            .expect("source fixture includes an owner schedule");
        let schedule_prefix = schedules
            .get(..schedule_prefix_len)
            .expect("schedule prefix is within the fixture");
        let declaration_prefix_len = declarations
            .len()
            .checked_sub(1)
            .expect("source fixture includes a work declaration");
        let declaration_prefix = declarations
            .get(..declaration_prefix_len)
            .expect("declaration prefix is within the fixture");

        assert_eq!(
            [
                storage_work_outcome(derive_storage_work_join(schedule_prefix, declarations,)),
                storage_work_outcome(derive_storage_work_join(&duplicate_schedule, declarations,)),
                storage_work_outcome(derive_storage_work_join(schedules, declaration_prefix,)),
                storage_work_outcome(derive_storage_work_join(schedules, &duplicate_declaration,)),
                storage_work_outcome(derive_storage_work_join(schedules, &mismatched_owner,)),
                storage_work_outcome(derive_storage_work_join(schedules, &missing_program,)),
                storage_work_outcome(derive_storage_work_join(schedules, &duplicate_program,)),
            ],
            [expected; 7]
        );
    }

    fn assert_storage_initializer_path_refusals(
        schedules: &[super::StorageWorkScheduleInput],
        declarations: &[work::DeclarationHistory],
    ) {
        let expected = Err(Refusal::StorageLifecycle);
        let mut module_drift = schedules.to_vec();
        let module_drift_schedule = module_drift
            .iter_mut()
            .find(|module_candidate| !module_candidate.initializer_programs.is_empty())
            .expect("source fixture includes a generated initializer");
        let module_drift_initializer = module_drift_schedule
            .initializer_programs
            .first_mut()
            .expect("selected schedule has an initializer");
        let (module_prefix, module_symbol_name) = module_drift_initializer
            .rsplit_once("::")
            .expect("generated initializer is module-qualified");
        *module_drift_initializer = format!("{module_prefix}_drift::{module_symbol_name}");

        let mut symbol_drift = schedules.to_vec();
        let symbol_drift_schedule = symbol_drift
            .iter_mut()
            .find(|symbol_candidate| !symbol_candidate.initializer_programs.is_empty())
            .expect("source fixture includes a generated initializer");
        let symbol_drift_initializer = symbol_drift_schedule
            .initializer_programs
            .first_mut()
            .expect("selected schedule has an initializer");
        let (symbol_module_path, symbol_drift_name) = symbol_drift_initializer
            .rsplit_once("::")
            .expect("generated initializer is module-qualified");
        *symbol_drift_initializer = format!("{symbol_module_path}::{symbol_drift_name}_drift");

        let mut duplicate_initializer = schedules.to_vec();
        let duplicate_schedule = duplicate_initializer
            .iter_mut()
            .find(|duplicate_candidate| duplicate_candidate.initializer_programs.len() > 1)
            .expect("source fixture includes an owner with multiple initializers");
        duplicate_schedule.initializer_programs[1] =
            duplicate_schedule.initializer_programs[0].clone();

        assert_eq!(
            [
                storage_work_outcome(derive_storage_work_join(&module_drift, declarations,)),
                storage_work_outcome(derive_storage_work_join(&symbol_drift, declarations,)),
                storage_work_outcome(derive_storage_work_join(
                    &duplicate_initializer,
                    declarations,
                )),
            ],
            [expected; 3]
        );
    }

    #[test]
    fn storage_work_program_paths_join_only_by_owner_scoped_symbol() {
        let marker = "StagedSchema6";
        let symbol = "__JSONSCHEMA_REGEX_0_REGEX";
        assert_eq!(
            storage_initializer_symbol("__stagedschema6_impl::__JSONSCHEMA_REGEX_0_REGEX", marker,),
            Ok(symbol)
        );
        assert_eq!(
            work_program_symbol(
                "fake_bidder::StagedSchema6::__JSONSCHEMA_REGEX_0_REGEX",
                "fake_bidder",
                marker,
            ),
            Ok(symbol)
        );

        assert_eq!(
            storage_initializer_symbol("__stagedschema7_impl::__JSONSCHEMA_REGEX_0_REGEX", marker,),
            Err(Refusal::StorageLifecycle)
        );
        assert_eq!(
            storage_initializer_symbol("__stagedschema6_impl::", marker),
            Err(Refusal::StorageLifecycle)
        );
        assert_eq!(
            work_program_symbol(
                "other_bidder::StagedSchema6::__JSONSCHEMA_REGEX_0_REGEX",
                "fake_bidder",
                marker,
            ),
            Err(Refusal::StorageLifecycle)
        );
        assert_eq!(
            work_program_symbol(
                "fake_bidder::StagedSchema7::__JSONSCHEMA_REGEX_0_REGEX",
                "fake_bidder",
                marker,
            ),
            Err(Refusal::StorageLifecycle)
        );
        assert_eq!(
            work_program_symbol("fake_bidder::StagedSchema6::", "fake_bidder", marker),
            Err(Refusal::StorageLifecycle)
        );
        assert_eq!(
            work_program_symbol(
                "fake_bidder::StagedSchema6::nested::PROGRAM",
                "fake_bidder",
                marker,
            ),
            Err(Refusal::StorageLifecycle)
        );
    }

    fn assert_storage_work_dispatch_refusals(
        schedules: &[super::StorageWorkScheduleInput],
        declarations: &[work::DeclarationHistory],
    ) {
        let expected = Err(Refusal::StorageLifecycle);
        let mut owner_drift = schedules.to_vec();
        owner_drift[0]
            .dispatch
            .as_mut()
            .unwrap()
            .owner
            .push_str("_drift");
        let mut marker_drift = schedules.to_vec();
        marker_drift[0]
            .dispatch
            .as_mut()
            .unwrap()
            .marker
            .push_str("_drift");
        let mut root_drift = schedules.to_vec();
        let root = root_drift[0]
            .dispatch
            .as_mut()
            .unwrap()
            .roots
            .first_mut()
            .unwrap();
        *root = root.checked_add(1).expect("root identity has headroom");

        assert_eq!(
            [
                storage_work_outcome(derive_storage_work_join(&owner_drift, declarations,)),
                storage_work_outcome(derive_storage_work_join(&marker_drift, declarations,)),
                storage_work_outcome(derive_storage_work_join(&root_drift, declarations,)),
            ],
            [expected; 3]
        );
    }

    fn assert_storage_work_callback_work_refusals(
        schedules: &[super::StorageWorkScheduleInput],
        declarations: &[work::DeclarationHistory],
    ) {
        let expected = Err(Refusal::StorageLifecycle);
        let callback_declaration = declarations
            .iter()
            .find(|declaration| !declaration.hostname_validation_callback_sites.is_empty())
            .expect("source fixture includes a validation hostname callback owner");
        let callback_owner = schedules
            .iter()
            .find(|schedule| {
                schedule.owner == callback_declaration.owner
                    && schedule.marker == callback_declaration.marker
            })
            .expect("validation callback owner has a storage schedule");
        let mut missing_callback_work = declarations.to_vec();
        let missing_work_declaration = missing_callback_work
            .iter_mut()
            .find(|declaration| {
                declaration.owner == callback_owner.owner
                    && declaration.marker == callback_owner.marker
            })
            .expect("callback owner has a work declaration");
        missing_work_declaration.hostname_callbacks_per_validation = 0;

        let mut undercounted_callback_construction = declarations.to_vec();
        let undercounted_construction_declaration = undercounted_callback_construction
            .iter_mut()
            .find(|declaration| {
                declaration.owner == callback_owner.owner
                    && declaration.marker == callback_owner.marker
            })
            .expect("callback owner has a work declaration");
        undercounted_construction_declaration.hostname_callbacks_upper =
            undercounted_construction_declaration
                .hostname_callbacks_per_validation
                .checked_sub(1)
                .expect("callback owner has positive per-validation work");

        let callback_free_declaration = declarations
            .iter()
            .find(|declaration| declaration.hostname_validation_callback_sites.is_empty())
            .expect("source fixture includes an owner without validation callbacks");
        let mut unmatched_callback_population = declarations.to_vec();
        let unmatched_population_declaration = unmatched_callback_population
            .iter_mut()
            .find(|declaration| {
                declaration.owner == callback_free_declaration.owner
                    && declaration.marker == callback_free_declaration.marker
            })
            .expect("callback-free owner has a work declaration");
        unmatched_population_declaration.hostname_callbacks_per_validation = 1;
        unmatched_population_declaration.hostname_callbacks_upper = 1;

        let mut changed_validation_callback_site = declarations.to_vec();
        let changed_site_declaration = changed_validation_callback_site
            .iter_mut()
            .find(|declaration| !declaration.hostname_validation_callback_sites.is_empty())
            .expect("source fixture includes a validation hostname callback owner");
        changed_site_declaration
            .hostname_validation_callback_sites
            .first_mut()
            .expect("validation callback owner has a source site")
            .lexical
            .push(0);

        assert_eq!(
            [
                storage_work_outcome(derive_storage_work_join(schedules, &missing_callback_work,)),
                storage_work_outcome(derive_storage_work_join(
                    schedules,
                    &undercounted_callback_construction,
                )),
                storage_work_outcome(derive_storage_work_join(
                    schedules,
                    &unmatched_callback_population,
                )),
                storage_work_outcome(derive_storage_work_join(
                    schedules,
                    &changed_validation_callback_site,
                )),
            ],
            [expected; 4]
        );
    }

    fn assert_storage_work_callback_storage_refusals(
        schedules: &[super::StorageWorkScheduleInput],
        declarations: &[work::DeclarationHistory],
    ) {
        let expected = Err(Refusal::StorageLifecycle);
        let mut missing_callback_storage = schedules.to_vec();
        let removed_callback = missing_callback_storage
            .iter_mut()
            .find_map(|schedule| schedule.callback_storage.pop());
        assert!(
            removed_callback.is_some(),
            "source fixture has callback storage"
        );

        let mut callback_count_drift = schedules.to_vec();
        let callback_owner = callback_count_drift
            .iter_mut()
            .find(|schedule| !schedule.callback_storage.is_empty())
            .expect("source fixture includes a hostname callback owner");
        let decremented_cleanup_count = callback_owner.cleanup_hostname_callbacks.checked_sub(1);
        match decremented_cleanup_count {
            Some(count) => callback_owner.cleanup_hostname_callbacks = count,
            None => panic!("source callback owner has a positive cleanup count"),
        }

        let mut changed_callback_storage = schedules.to_vec();
        let callback = changed_callback_storage
            .iter_mut()
            .find_map(|schedule| schedule.callback_storage.first_mut())
            .expect("source fixture has callback storage");
        callback.bytes = callback
            .bytes
            .checked_add(1)
            .expect("callback storage value has headroom");

        assert_eq!(
            [
                storage_work_outcome(derive_storage_work_join(
                    &missing_callback_storage,
                    declarations,
                )),
                storage_work_outcome(derive_storage_work_join(
                    &callback_count_drift,
                    declarations,
                )),
                storage_work_outcome(derive_storage_work_join(
                    &changed_callback_storage,
                    declarations,
                )),
            ],
            [expected; 3]
        );
    }

    fn storage_work_outcome(result: Result<StorageWorkJoin, Refusal>) -> Result<(), Refusal> {
        result.map(|_| ())
    }

    fn actual_storage_work_join(inspection: &ReportInspection) -> &StorageWorkJoin {
        match &inspection.derivations.storage_work_join {
            Ok(join) => join,
            Err(error) => panic!("actual hostname callback population join: {error:?}"),
        }
    }

    fn assert_program_search_bounds(inspection: &ReportInspection) {
        let independent_bounds = inspection
            .numeric
            .programs()
            .iter()
            .map(|(identity, program)| {
                (identity.clone(), independent_program_search_upper(program))
            })
            .collect::<BTreeMap<_, _>>();
        assert!(
            independent_bounds.values().all(Option::is_some),
            "actual program search bounds must fit checked arithmetic"
        );
        let checked_bounds = independent_bounds
            .into_iter()
            .map(|(identity, upper)| (identity, upper.unwrap_or_default()))
            .collect::<BTreeMap<_, _>>();
        assert_eq!(
            inspection.numeric.program_search_transition_upper(),
            &checked_bounds,
            "P1 search-work bounds must cover each actual certificate-bound program"
        );
        assert_eq!(
            checked_bounds
                .keys()
                .map(String::as_str)
                .collect::<BTreeSet<_>>(),
            inspection
                .histories
                .searches
                .iter()
                .map(|row| row.identity.as_str())
                .collect::<BTreeSet<_>>(),
            "P1 bounds must have the exact captured-program population"
        );
        let generated = inspection
            .histories
            .declarations
            .iter()
            .flat_map(|declaration| &declaration.programs)
            .map(|population| population.history.identity.as_str())
            .collect::<BTreeSet<_>>();
        let storage_work_join = actual_storage_work_join(inspection);
        let hostname_rows = checked_bounds
            .iter()
            .filter(|(identity, _)| !generated.contains(identity.as_str()))
            .collect::<Vec<_>>();
        assert_eq!(hostname_rows.len(), 1, "one non-generated hostname program");
        let generated_total = checked_bounds
            .iter()
            .filter(|(identity, _)| generated.contains(identity.as_str()))
            .try_fold(0_u64, |sum, (_, upper)| sum.checked_add(*upper));
        let hostname_total = hostname_rows[0]
            .1
            .checked_mul(storage_work_join.hostname_cache_constructions_upper);
        let total = generated_total.and_then(|generated_work| {
            let hostname = hostname_total?;
            generated_work.checked_add(hostname)
        });
        assert!(
            total.is_some(),
            "attempt-weighted generated and callback-weighted hostname P1 bounds fit"
        );
        assert_eq!(
            super::derive_p1_search_transition_upper(
                &inspection.histories.searches,
                inspection.numeric.programs(),
                inspection.numeric.program_search_transition_upper(),
                &inspection.histories.declarations,
                storage_work_join,
            ),
            total.ok_or(Refusal::HelperWork),
            "generated P1 bounds already include attempts; hostname P1 is multiplied by callback population"
        );
        assert_p1_search_join_refusals(inspection);
    }

    fn assert_p1_search_join_refusals(inspection: &ReportInspection) {
        assert_p1_history_refusals(inspection);
        assert_p1_owner_population_refusals(inspection);
        assert_p1_overflow_refusals(inspection);
    }

    fn p1_join_refuses(
        histories: &[work::SearchHistory],
        programs: &BTreeMap<String, operations::premises::programs::ProgramCorrespondence>,
        transition_upper: &BTreeMap<String, u64>,
        declarations: &[work::DeclarationHistory],
        storage_work_join: &StorageWorkJoin,
    ) -> bool {
        super::derive_p1_search_transition_upper(
            histories,
            programs,
            transition_upper,
            declarations,
            storage_work_join,
        ) == Err(Refusal::HelperWork)
    }

    fn assert_p1_history_refusals(inspection: &ReportInspection) {
        let histories = &inspection.histories.searches;
        let programs = inspection.numeric.programs();
        let transition_upper = inspection.numeric.program_search_transition_upper();
        let declarations = &inspection.histories.declarations;
        let storage_work_join = actual_storage_work_join(inspection);
        let rejects = |candidate_histories, candidate_declarations| {
            p1_join_refuses(
                candidate_histories,
                programs,
                transition_upper,
                candidate_declarations,
                storage_work_join,
            )
        };
        let mut missing = histories.clone();
        missing.remove(0);
        let mut duplicate = histories.clone();
        duplicate.push(histories[0].clone());
        let mut changed_pattern = histories.clone();
        changed_pattern[0].pattern.push('x');
        let mut changed_calls = histories.clone();
        changed_calls[0].calls = changed_calls[0]
            .calls
            .checked_add(1)
            .expect("test call count has mutation headroom");
        let mut changed_bytes = histories.clone();
        changed_bytes[0].input_bytes = changed_bytes[0]
            .input_bytes
            .checked_add(1)
            .expect("test input size has mutation headroom");
        assert!(
            [
                rejects(&missing, declarations),
                rejects(&duplicate, declarations),
                rejects(&changed_pattern, declarations),
                rejects(&changed_calls, declarations),
                rejects(&changed_bytes, declarations),
            ]
            .into_iter()
            .all(|refused| refused),
            "P1 refuses missing, duplicate, pattern, call and byte-history drift"
        );
        assert_p1_endpoint_and_bound_refusals(inspection);
    }

    fn assert_p1_endpoint_and_bound_refusals(inspection: &ReportInspection) {
        let histories = &inspection.histories.searches;
        let programs = inspection.numeric.programs();
        let transition_upper = inspection.numeric.program_search_transition_upper();
        let declarations = &inspection.histories.declarations;
        let storage_work_join = actual_storage_work_join(inspection);
        let rejects = |candidate_histories, candidate_programs| {
            p1_join_refuses(
                candidate_histories,
                candidate_programs,
                transition_upper,
                declarations,
                storage_work_join,
            )
        };
        let rejects_with_upper = |candidate_histories, candidate_transition_upper| {
            p1_join_refuses(
                candidate_histories,
                programs,
                candidate_transition_upper,
                declarations,
                storage_work_join,
            )
        };
        let endpoint_history = histories
            .iter()
            .enumerate()
            .map(|(index, history)| {
                let mut candidate_history = history.clone();
                if index == 0 {
                    candidate_history.input_bytes = candidate_history
                        .input_bytes
                        .checked_add(1)
                        .expect("test input size has mutation headroom");
                }
                candidate_history
            })
            .collect::<Vec<_>>();
        let endpoint_identity = endpoint_history[0].identity.clone();
        let endpoint_bytes =
            usize::try_from(endpoint_history[0].input_bytes).expect("test endpoint fits usize");
        let endpoint_programs = programs
            .iter()
            .map(|(identity, program)| {
                let searched_bytes = if identity == &endpoint_identity {
                    endpoint_bytes
                        .checked_mul(program.counters.calls)
                        .expect("test search byte total fits usize")
                } else {
                    program.counters.searched_bytes
                };
                (
                    identity.clone(),
                    operations::premises::programs::ProgramCorrespondence {
                        pattern: program.pattern.clone(),
                        direction: program.direction,
                        nfa: program.nfa,
                        counters: CounterBound {
                            calls: program.counters.calls,
                            searched_bytes,
                            endpoint: program.counters.endpoint,
                        },
                    },
                )
            })
            .collect::<BTreeMap<_, _>>();
        assert!(
            rejects(&endpoint_history, &endpoint_programs),
            "P1 refuses endpoint-only drift after searched-byte agreement"
        );
        let mut missing_upper = transition_upper.clone();
        missing_upper.remove(&histories[0].identity);
        let mut extra_upper = transition_upper.clone();
        extra_upper.insert("unbound-program".to_owned(), 1);
        assert!(
            rejects_with_upper(histories, &missing_upper)
                && rejects_with_upper(histories, &extra_upper),
            "P1 requires exact bound identity"
        );
    }

    fn assert_p1_owner_population_refusals(inspection: &ReportInspection) {
        assert_p1_callback_population_refusals(inspection);
        assert_p1_generated_population_refusals(inspection);
    }

    fn assert_p1_callback_population_refusals(inspection: &ReportInspection) {
        let histories = &inspection.histories.searches;
        let programs = inspection.numeric.programs();
        let transition_upper = inspection.numeric.program_search_transition_upper();
        let declarations = &inspection.histories.declarations;
        let storage_work_join = actual_storage_work_join(inspection);
        let rejects = |candidate_declarations, candidate_storage_work_join| {
            p1_join_refuses(
                histories,
                programs,
                transition_upper,
                candidate_declarations,
                candidate_storage_work_join,
            )
        };
        let mut callback_drift = declarations.clone();
        callback_drift[0].hostname_callbacks_upper = callback_drift[0]
            .hostname_callbacks_upper
            .checked_add(1)
            .expect("callback population has arithmetic headroom");
        let mut callback_total_drift = declarations.clone();
        let callback_row = callback_total_drift
            .iter_mut()
            .find(|declaration| declaration.hostname_callbacks_upper > 0)
            .expect("source capture has a hostname callback owner");
        callback_row.hostname_callbacks_upper = callback_row
            .hostname_callbacks_upper
            .checked_add(1)
            .expect("callback upper has mutation headroom");
        let callback_owner_key = (callback_row.owner.clone(), callback_row.marker.clone());
        let mut callback_total_join = storage_work_join.clone();
        callback_total_join
            .owners
            .iter_mut()
            .find(|owner| {
                owner.owner == callback_owner_key.0 && owner.marker == callback_owner_key.1
            })
            .expect("callback declaration has its storage owner")
            .hostname_callbacks_upper = callback_row.hostname_callbacks_upper;
        let mut zero_callbacks = declarations.clone();
        for declaration in &mut zero_callbacks {
            declaration.hostname_callbacks_upper = 0;
        }
        let mut zero_callback_join = storage_work_join.clone();
        for owner in &mut zero_callback_join.owners {
            owner.hostname_callbacks_upper = 0;
        }
        zero_callback_join.hostname_cache_constructions_upper = 0;
        zero_callback_join.cache_constructions_upper =
            zero_callback_join.generated_cache_constructions_upper;
        let mut factory_callback = declarations.clone();
        let validation_site = declarations
            .iter()
            .flat_map(|declaration| &declaration.hostname_validation_callback_sites)
            .next()
            .expect("source capture has a validation hostname callback")
            .clone();
        factory_callback[0]
            .hostname_factory_callback_sites
            .push(validation_site);
        assert!(
            [
                rejects(&callback_drift, storage_work_join),
                rejects(&callback_total_drift, &callback_total_join),
                rejects(&zero_callbacks, &zero_callback_join),
                rejects(&factory_callback, storage_work_join),
            ]
            .into_iter()
            .all(|refused| refused),
            "P1 refuses callback population drift, zero callbacks and unpriced factory callbacks"
        );
    }

    fn assert_p1_generated_population_refusals(inspection: &ReportInspection) {
        assert_p1_generated_identity_refusals(inspection);
        assert_p1_storage_total_refusals(inspection);
    }

    fn assert_p1_generated_identity_refusals(inspection: &ReportInspection) {
        let histories = &inspection.histories.searches;
        let programs = inspection.numeric.programs();
        let transition_upper = inspection.numeric.program_search_transition_upper();
        let declarations = &inspection.histories.declarations;
        let storage_work_join = actual_storage_work_join(inspection);
        let rejects = |candidate_declarations, candidate_storage_work_join| {
            p1_join_refuses(
                histories,
                programs,
                transition_upper,
                candidate_declarations,
                candidate_storage_work_join,
            )
        };
        let mut missing_generated = declarations.clone();
        missing_generated
            .iter_mut()
            .find(|declaration| !declaration.programs.is_empty())
            .expect("captured declarations own generated programs")
            .programs
            .pop();
        let mut duplicate_generated = declarations.clone();
        let (generated_owner, marker, population) = duplicate_generated
            .iter()
            .find_map(|declaration| {
                declaration.programs.first().map(|population| {
                    (
                        declaration.owner.clone(),
                        declaration.marker.clone(),
                        population.clone(),
                    )
                })
            })
            .expect("captured declarations own generated programs");
        duplicate_generated
            .iter_mut()
            .find(|declaration| {
                declaration.owner == generated_owner && declaration.marker == marker
            })
            .expect("program retains its declaration owner")
            .programs
            .push(population);
        let mut owner_drift = storage_work_join.clone();
        owner_drift.owners[0]
            .programs
            .push("foreign-program".to_owned());
        let mut duplicate_owner_join = storage_work_join.clone();
        assert!(
            duplicate_owner_join.owners.len() > 1,
            "multiple storage owners exist"
        );
        duplicate_owner_join.owners[0] = duplicate_owner_join.owners[1].clone();
        let mut owner_cache_drift = storage_work_join.clone();
        let owner_with_cache = owner_cache_drift
            .owners
            .iter_mut()
            .find(|storage_owner| storage_owner.generated_cache_constructions_upper > 0)
            .expect("storage owner has a generated cache population");
        owner_with_cache.generated_cache_constructions_upper = owner_with_cache
            .generated_cache_constructions_upper
            .checked_add(1)
            .expect("owner cache count has mutation headroom");
        let mut duplicate_owner_program = storage_work_join.clone();
        let duplicate_owner = duplicate_owner_program
            .owners
            .iter_mut()
            .find(|storage_owner| !storage_owner.programs.is_empty())
            .expect("storage owner has a generated program");
        let first_program = duplicate_owner
            .programs
            .first()
            .expect("storage owner has a generated program")
            .clone();
        duplicate_owner.programs.push(first_program);
        assert!(
            [
                rejects(&missing_generated, storage_work_join),
                rejects(&duplicate_generated, storage_work_join),
                rejects(declarations, &owner_drift),
                rejects(declarations, &duplicate_owner_join),
                rejects(declarations, &owner_cache_drift),
                rejects(declarations, &duplicate_owner_program),
            ]
            .into_iter()
            .all(|refused| refused),
            "P1 refuses duplicate owners, generated identity and owner-program/cache drift"
        );
    }

    fn assert_p1_storage_total_refusals(inspection: &ReportInspection) {
        let histories = &inspection.histories.searches;
        let programs = inspection.numeric.programs();
        let transition_upper = inspection.numeric.program_search_transition_upper();
        let declarations = &inspection.histories.declarations;
        let storage_work_join = actual_storage_work_join(inspection);
        let rejects = |candidate_storage_work_join| {
            p1_join_refuses(
                histories,
                programs,
                transition_upper,
                declarations,
                candidate_storage_work_join,
            )
        };
        let mut generated_total_drift = storage_work_join.clone();
        generated_total_drift.generated_cache_constructions_upper = generated_total_drift
            .generated_cache_constructions_upper
            .checked_add(1)
            .expect("generated cache count has mutation headroom");
        generated_total_drift.cache_constructions_upper = generated_total_drift
            .cache_constructions_upper
            .checked_add(1)
            .expect("cache count has mutation headroom");
        let mut cache_total_drift = storage_work_join.clone();
        cache_total_drift.cache_constructions_upper = cache_total_drift
            .cache_constructions_upper
            .checked_add(1)
            .expect("cache count has mutation headroom");
        assert!(
            rejects(&generated_total_drift) && rejects(&cache_total_drift),
            "P1 refuses aggregate generated/cache population drift"
        );
    }

    fn assert_p1_overflow_refusals(inspection: &ReportInspection) {
        let histories = &inspection.histories.searches;
        let programs = inspection.numeric.programs();
        let transition_upper = inspection.numeric.program_search_transition_upper();
        let declarations = &inspection.histories.declarations;
        let storage_work_join = actual_storage_work_join(inspection);
        let rejects = |candidate_declarations, candidate_storage_work_join| {
            p1_join_refuses(
                histories,
                programs,
                transition_upper,
                candidate_declarations,
                candidate_storage_work_join,
            )
        };
        let generated = declarations
            .iter()
            .flat_map(|declaration| &declaration.programs)
            .map(|population| population.history.identity.as_str())
            .collect::<BTreeSet<_>>();
        let hostname = histories
            .iter()
            .find(|history| !generated.contains(history.identity.as_str()))
            .expect("one hostname history exists");
        let hostname_upper = transition_upper[&hostname.identity];
        assert!(
            hostname_upper > 1,
            "hostname callback multiplication can overflow"
        );
        let mut callback_overflow = declarations.clone();
        let mut callback_overflow_join = storage_work_join.clone();
        let callback_index = callback_overflow
            .iter()
            .position(|declaration| declaration.hostname_callbacks_per_validation > 0)
            .expect("hostname callback has a validation population");
        let other_callbacks = callback_overflow
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != callback_index)
            .try_fold(0_u64, |total, (_, declaration)| {
                total.checked_add(declaration.hostname_callbacks_upper)
            })
            .expect("other callback populations fit below u64::MAX");
        let callback_upper = u64::MAX
            .checked_sub(storage_work_join.generated_cache_constructions_upper)
            .and_then(|upper| upper.checked_sub(other_callbacks))
            .expect("generated cache population fits below u64::MAX");
        assert!(
            callback_upper > callback_overflow[callback_index].hostname_callbacks_per_validation,
            "callback overflow mutation preserves the per-validation floor"
        );
        let callback_declaration = &mut callback_overflow[callback_index];
        callback_declaration.hostname_callbacks_upper = callback_upper;
        callback_overflow_join
            .owners
            .iter_mut()
            .find(|owner| {
                owner.owner == callback_declaration.owner
                    && owner.marker == callback_declaration.marker
            })
            .expect("callback declaration has its storage owner")
            .hostname_callbacks_upper = callback_upper;
        callback_overflow_join.hostname_cache_constructions_upper = callback_upper
            .checked_add(other_callbacks)
            .expect("callback population is exactly the remaining total capacity");
        callback_overflow_join.cache_constructions_upper = u64::MAX;

        let mut callback_sum_overflow = declarations.clone();
        assert!(callback_sum_overflow.len() > 1, "multiple owner rows exist");
        for declaration in &mut callback_sum_overflow {
            declaration.hostname_callbacks_upper = 0;
        }
        callback_sum_overflow[0].hostname_callbacks_upper = u64::MAX;
        callback_sum_overflow[1].hostname_callbacks_upper = 1;
        let mut callback_sum_join = storage_work_join.clone();
        for owner in &mut callback_sum_join.owners {
            owner.hostname_callbacks_upper = 0;
        }
        for declaration in &callback_sum_overflow[..2] {
            callback_sum_join
                .owners
                .iter_mut()
                .find(|owner| {
                    owner.owner == declaration.owner && owner.marker == declaration.marker
                })
                .expect("callback declaration has its storage owner")
                .hostname_callbacks_upper = declaration.hostname_callbacks_upper;
        }
        assert!(
            rejects(&callback_overflow, &callback_overflow_join)
                && rejects(&callback_sum_overflow, &callback_sum_join),
            "P1 refuses callback multiplication and population overflow"
        );
        assert_p1_generated_sum_overflow(inspection);
        assert_p1_cache_total_overflow(inspection);
    }

    fn assert_p1_cache_total_overflow(inspection: &ReportInspection) {
        let histories = &inspection.histories.searches;
        let programs = inspection.numeric.programs();
        let transition_upper = inspection.numeric.program_search_transition_upper();
        let mut declarations = inspection.histories.declarations.clone();
        let mut storage_work_join = actual_storage_work_join(inspection).clone();
        let mut first = true;
        for declaration in &mut declarations {
            for population in &mut declaration.programs {
                population.cache_constructions_upper = if first {
                    first = false;
                    u64::MAX
                } else {
                    0
                };
            }
        }
        assert!(!first, "captured declarations own generated programs");
        for owner in &mut storage_work_join.owners {
            let declaration = declarations
                .iter()
                .find(|declaration| {
                    declaration.owner == owner.owner && declaration.marker == owner.marker
                })
                .expect("storage owner has a declaration");
            owner.generated_cache_constructions_upper = declaration
                .programs
                .iter()
                .map(|population| population.cache_constructions_upper)
                .try_fold(0_u64, u64::checked_add)
                .expect("per-owner generated cache population fits");
        }
        storage_work_join.generated_cache_constructions_upper = storage_work_join
            .owners
            .iter()
            .map(|owner| owner.generated_cache_constructions_upper)
            .try_fold(0_u64, u64::checked_add)
            .expect("aggregate generated cache population fits");
        storage_work_join.cache_constructions_upper = u64::MAX;
        assert_eq!(
            storage_work_join.generated_cache_constructions_upper,
            u64::MAX,
            "one generated cache row carries the synthetic maximum"
        );
        assert!(
            p1_join_refuses(
                histories,
                programs,
                transition_upper,
                &declarations,
                &storage_work_join,
            ),
            "P1 refuses overflow when composing generated and hostname cache populations"
        );
    }

    fn assert_p1_generated_sum_overflow(inspection: &ReportInspection) {
        let histories = &inspection.histories.searches;
        let programs = inspection.numeric.programs();
        let transition_upper = inspection.numeric.program_search_transition_upper();
        let declarations = &inspection.histories.declarations;
        let storage_work_join = actual_storage_work_join(inspection);
        let rejects = |candidate_transition_upper| {
            p1_join_refuses(
                histories,
                programs,
                candidate_transition_upper,
                declarations,
                storage_work_join,
            )
        };
        let generated = declarations
            .iter()
            .flat_map(|declaration| &declaration.programs)
            .map(|population| population.history.identity.as_str())
            .collect::<BTreeSet<_>>();
        let mut aggregate_overflow = transition_upper.clone();
        let mut generated_rows = generated.iter();
        let first = generated_rows
            .next()
            .expect("first generated program exists");
        let second = generated_rows
            .next()
            .expect("multiple generated programs exist");
        aggregate_overflow.insert((*first).to_owned(), u64::MAX);
        aggregate_overflow.insert((*second).to_owned(), 1);
        assert!(
            rejects(&aggregate_overflow),
            "P1 refuses generated aggregate overflow"
        );
    }

    fn assert_scalar_profile(scalar: Result<work::ScalarContract, work::ScalarRefusal>) {
        assert_eq!(
            scalar.map(|profile| (
                profile.raw_utf8_with_quotes_upper(),
                profile.writes_per_nonempty_request_upper(),
                profile.writes_per_empty_request_upper(),
                profile.interrupted_retries_upper(),
            )),
            Ok((0, 1, 0, 0)),
            "actual scalar protocol must consume the checked source/registry window",
        );
    }

    fn assert_current_report_complete(report: &Value) {
        assert_eq!(
            report["status"],
            "CommonSourceComplete",
            "current-source completion gate; derivation statuses: storage={:?}, work={:?}, structural_stack={:?}, shape_correspondence={:?}, attempted_work={:?}",
            report["derivations"]["storage"]["status"],
            report["derivations"]["work"]["status"],
            report["derivations"]["structural_stack"]["status"],
            report["derivations"]["shape_correspondence"]["status"],
            report["derivations"]["attempted_work"]["status"],
        );
        for derivation in [
            "storage",
            "work",
            "structural_stack",
            "shape_correspondence",
            "attempted_work",
        ] {
            assert_eq!(
                report["derivations"][derivation]["status"], "Complete",
                "missing common derivation: {derivation}"
            );
        }
        assert_eq!(report["numeric_policy_adequacy"], "not_evaluated");
        assert_eq!(report["attempted_work_funding"], "not_established");
        assert_eq!(report["target_status"], "TargetIncomplete");
        for flag in [
            "resource_qualification",
            "physical_fit",
            "serving_permission",
        ] {
            assert_eq!(report[flag], false, "common proof cannot grant {flag}");
        }
    }

    fn assert_current_input_stack(
        input_stack_result: Result<stack::InputStackData, work::CallerRefusal>,
    ) {
        let input_stack = input_stack_result.unwrap();
        assert_eq!(
            input_stack.own_frame_count(),
            Some(10),
            "the canonical inspection must retain its same-window input-stack derivation: {input_stack:?}"
        );
        assert_eq!(input_stack.target_frames_unavailable(), Some(true));
    }

    fn assert_fieldset(current: &Value) {
        let fields: BTreeSet<_> = current
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            fields,
            BTreeSet::from([
                "schema_version",
                "kind",
                "binding",
                "status",
                "coverage",
                "premises",
                "source_exclusions",
                "derivations",
                "external_storage_slots",
                "required_target_facts",
                "observations",
                "numeric_policy_adequacy",
                "attempted_work_funding",
                "target_status",
                "resource_qualification",
                "physical_fit",
                "serving_permission"
            ])
        );
        assert_eq!(fields.len(), 17);
    }

    fn assert_report_mutants(current: &Value) {
        for field in current.as_object().unwrap().keys() {
            let mut missing = current.clone();
            assert!(missing.as_object_mut().unwrap().remove(field).is_some());
            assert_eq!(
                check_current_report(&missing),
                Err(Refusal::NonCanonicalField)
            );
        }
        for (field, value) in [
            ("schema_version", json!(0_u8)),
            ("kind", json!("conditional_source_shape")),
            ("status", json!("CommonSourceComplete")),
            ("target_status", json!("TargetBound")),
            ("resource_qualification", json!(true)),
            ("physical_fit", json!(true)),
            ("serving_permission", json!(true)),
            ("numeric_policy_adequacy", json!("qualified")),
            ("attempted_work_funding", json!("funded")),
            ("heuristic_fallback", json!({"work_units":1_024_u64})),
            (
                "external_storage_slots",
                json!([{
                    "slot":"fake_unbounded_storage",
                    "status":"required_target_fact",
                    "common_peak_accounting":"outside_pending_target_bound"
                }]),
            ),
            (
                "external_storage_slots",
                json!([{
                    "slot":"thread_retained_random_state_storage",
                    "status":"required_target_fact",
                    "common_peak_accounting":"included_as_zero"
                }]),
            ),
        ] {
            let mut changed = current.clone();
            assert_ne!(changed.get(field), Some(&value));
            changed[field] = value;
            assert_eq!(
                check_current_report(&changed),
                Err(Refusal::NonCanonicalField)
            );
        }
        let old = json!({"schema_version":1_u8, "kind":"conditional_native_schema_cache_heap_candidate",
            "native_cache_heap_candidate":{"requested_bytes":7_u64}});
        assert_eq!(check_current_report(&old), Err(Refusal::RetiredCandidate));
        for (field, value) in [
            (
                "native_cache_heap_candidate",
                json!({"requested_bytes":7_u64}),
            ),
            (
                "kind",
                json!("conditional_native_schema_cache_heap_candidate"),
            ),
        ] {
            let mut hybrid = current.clone();
            assert_ne!(hybrid.get(field), Some(&value));
            hybrid[field] = value;
            assert_eq!(
                check_current_report(&hybrid),
                Err(Refusal::RetiredCandidate)
            );
        }
        let mut missing_role = current.clone();
        let contexts = missing_role["coverage"]["contexts"].as_array_mut().unwrap();
        assert_eq!(contexts.len(), 2);
        contexts.pop().unwrap();
        assert_eq!(
            check_current_report(&missing_role),
            Err(Refusal::ContextCoverage)
        );
    }

    fn assert_program_mutants(current: &Value) {
        let programs = current["coverage"]["programs"].as_array().unwrap();
        assert!(!programs.is_empty());
        let program = programs.first().unwrap().as_str().unwrap();
        let children = current["coverage"]["children"].as_array().unwrap();
        let associated = children
            .iter()
            .position(|row| row["source_owner"] == program)
            .unwrap();
        assert_eq!(
            children
                .iter()
                .filter(|row| row["source_owner"] == program)
                .count(),
            3
        );
        let mut omitted = current.clone();
        assert_eq!(
            omitted["coverage"]["programs"]
                .as_array_mut()
                .unwrap()
                .remove(0),
            program
        );
        assert_eq!(
            check_current_report(&omitted),
            Err(Refusal::ProgramCoverage)
        );
        let mut rebound = current.clone();
        rebound["coverage"]["programs"][0] = json!("fake_rebound_program");
        assert_ne!(
            rebound["coverage"]["programs"],
            current["coverage"]["programs"]
        );
        assert_eq!(
            check_current_report(&rebound),
            Err(Refusal::ProgramCoverage)
        );
        let mut missing_child = current.clone();
        let removed = missing_child["coverage"]["children"]
            .as_array_mut()
            .unwrap()
            .remove(associated);
        assert_eq!(removed["source_owner"], program);
        assert_eq!(
            check_current_report(&missing_child),
            Err(Refusal::ChildCoverage)
        );
        let mut missing_identity = current.clone();
        assert_eq!(
            missing_identity["coverage"]["children"][associated]
                .as_object_mut()
                .unwrap()
                .remove("source_owner"),
            Some(json!(program))
        );
        assert_eq!(
            check_current_report(&missing_identity),
            Err(Refusal::ChildCoverage)
        );
    }

    // Format DATA only: accepted JSON cannot construct a source/target receipt.
    fn assert_derivation_formats(report: &CurrentReport) {
        assert_missing_owner_derivation_constructor(report);
        let current = &report.document;
        let names = [
            "storage",
            "work",
            "structural_stack",
            "shape_correspondence",
            "attempted_work",
        ];
        let mut partial_results = Vec::new();
        for name in names {
            assert_eq!(current["derivations"][name]["status"], "Incomplete");
            let mut partial = current.clone();
            partial["derivations"][name] = json!({"status":"Complete"});
            assert_ne!(partial["derivations"][name], current["derivations"][name]);
            assert_eq!(partial["status"], "Incomplete");
            partial_results.push(check_current_report(&partial));
            let mut premature = partial.clone();
            premature["status"] = json!("CommonSourceComplete");
            assert_eq!(
                check_current_report(&premature),
                Err(Refusal::NonCanonicalField)
            );
            assert_derivation_refusals(current, name);
        }
        let mut mixed_results = Vec::new();
        for mask in 1_u8..31 {
            if mask.count_ones() <= 1 {
                continue;
            }
            let mut mixed = current.clone();
            for (index, name) in names.into_iter().enumerate() {
                if mask & (1 << index) != 0 {
                    mixed["derivations"][name] = json!({"status":"Complete"});
                }
            }
            mixed_results.push(check_current_report(&mixed));
            mixed["status"] = json!("CommonSourceComplete");
            assert_eq!(
                check_current_report(&mixed),
                Err(Refusal::NonCanonicalField)
            );
        }
        assert_eq!(mixed_results.len(), 25);
        let mut unknown_status = current.clone();
        unknown_status["status"] = json!("fake_unknown_state");
        assert_eq!(
            check_current_report(&unknown_status),
            Err(Refusal::NonCanonicalField)
        );
        let mut complete = current.clone();
        for name in names {
            complete["derivations"][name] = json!({"status":"Complete"});
        }
        assert_eq!(
            check_current_report(&complete),
            Err(Refusal::NonCanonicalField)
        );
        complete["status"] = json!("CommonSourceComplete");
        let complete_result = check_current_report(&complete);
        for flag in [
            "resource_qualification",
            "physical_fit",
            "serving_permission",
        ] {
            assert_eq!(complete[flag], false);
            let mut qualified = complete.clone();
            qualified[flag] = json!(true);
            assert_eq!(
                check_current_report(&qualified),
                Err(Refusal::NonCanonicalField)
            );
        }
        let mut extra = current.clone();
        extra["derivations"]["fake_extra_derivation"] = json!({"status":"Complete"});
        assert_eq!(
            check_current_report(&extra),
            Err(Refusal::NonCanonicalField)
        );
        assert_eq!(partial_results, vec![Ok(()); 5]);
        assert_eq!(mixed_results, vec![Ok(()); 25]);
        assert_eq!(complete_result, Ok(()));
    }

    fn assert_missing_owner_derivation_constructor(report: &CurrentReport) {
        // This report was constructed through source_only: no caller/coordinator
        // StorageWorkFacts exist. Do not force the fully captured report red.
        let derived = &report.derivations;
        assert_eq!(
            derived.work_formula,
            Err(super::combined_work::Refusal::Source)
        );
        for (result, gap) in [
            (&derived.storage, super::DerivationGap::StorageLifecycle),
            (&derived.work, super::DerivationGap::PrimitiveWork),
            (
                &derived.structural_stack,
                super::DerivationGap::PrimitiveStack,
            ),
            (
                &derived.shape_correspondence,
                super::DerivationGap::AffineCoefficients,
            ),
            (
                &derived.attempted_work,
                super::DerivationGap::CallerAttempts,
            ),
        ] {
            assert_eq!(*result, super::DerivationResult::Incomplete(gap));
        }
    }

    fn assert_derivation_refusals(current: &Value, name: &str) {
        let other_reason = if name == "storage" {
            "ordinary_primitive_work_not_closed"
        } else {
            "storage_lifecycle_not_closed"
        };
        assert_ne!(current["derivations"][name]["reason"], other_reason);
        for replacement in [
            json!({"status":"Complete","reason":"storage_lifecycle_not_closed"}),
            json!({"status":"Complete","fake_extra":false}),
            json!({"status":"Incomplete","reason":"fake_unknown_gap"}),
            json!({"status":"Incomplete","reason":other_reason}),
            json!({"status":"Incomplete"}),
            json!({"reason":current["derivations"][name]["reason"]}),
            json!({"status":"fake_unknown_state"}),
        ] {
            let mut changed = current.clone();
            changed["derivations"][name] = replacement;
            assert_eq!(
                check_current_report(&changed),
                Err(Refusal::NonCanonicalField)
            );
        }
        let mut missing = current.clone();
        assert!(
            missing["derivations"]
                .as_object_mut()
                .unwrap()
                .remove(name)
                .is_some()
        );
        assert_eq!(
            check_current_report(&missing),
            Err(Refusal::NonCanonicalField)
        );
    }

    #[test]
    fn canonical_report_rejects_retired_and_hybrid_fields() {
        with_case(
            |seed,
             view,
             bodies,
             forwarding,
             hostname_lifecycle,
             census,
             coverage,
             _dependencies| {
                let current = expected_document(view, census);
                assert_fieldset(&current);
                assert_eq!(check_current_report(&current), Ok(()));
                assert_report_mutants(&current);
                assert_program_mutants(&current);
                let report = describe_validation(
                    seed,
                    view,
                    bodies,
                    ValidationSourceFacts::source_only(forwarding, hostname_lifecycle),
                    census,
                    coverage,
                )
                .unwrap();
                assert_eq!(report.document, current);
                assert_derivation_formats(&report);
                assert_generated_storage_roster_and_transfers(&report.derivations, view, bodies);
                assert_generated_storage_components(&report.derivations, view);
                assert_generated_stack_sources(&report.derivations, bodies);
                assert_generated_dispatch_sources(&report.derivations, view);
                assert_source_derivation_output(&report);
            },
        );
    }

    fn assert_generated_storage_roster_and_transfers(
        report: &DerivationResults,
        view: ValidationView<'_>,
        bodies: &Bodies<'_>,
    ) {
        let expected = view.graph()["declarations"].as_array().unwrap();
        assert!(!expected.is_empty());
        let schedules = &report.generated_storage;
        assert_generated_storage_roster(schedules, expected);
        for row in schedules {
            assert_option_map_transfer(row);
            assert_eq!(
                check_generated_field_lifecycle(row, bodies),
                Ok(()),
                "report retains the complete source-derived field lifecycle for {}",
                row.owner
            );
        }
    }

    fn check_generated_field_lifecycle(
        row: &super::GeneratedStorageSchedule,
        bodies: &Bodies<'_>,
    ) -> Result<(), super::Refusal> {
        let mut matching = bodies
            .analyses()
            .iter()
            .filter(|(owner, marker, _)| owner == &row.owner && marker == &row.marker);
        let (_, _, analysis) = matching.next().ok_or(super::Refusal::StorageLifecycle)?;
        if matching.next().is_some() {
            return Err(super::Refusal::StorageLifecycle);
        }
        let body = analysis
            .as_ref()
            .map_err(|_error| super::Refusal::StorageLifecycle)?;
        let source = row
            .schedule
            .generated_field_lifecycle(body.recipe())
            .map_err(|_error| super::Refusal::StorageLifecycle)?;
        let (readiness_none, none_drops) = source.initial_readiness().on_none();
        let (readiness_unwind, unwind_drops) = source.initial_readiness().on_unwind_in_region();
        let initial_readiness = super::CleanupData {
            none_at: readiness_none.clone(),
            unwind_region: readiness_unwind.clone(),
            none_drops: super::own_drop_duties(none_drops.duties()),
            unwind_drops: super::own_drop_duties(unwind_drops.duties()),
        };
        let expected = super::GeneratedFieldLifecycleData {
            transfers: source.transfer_sites().map(Clone::clone),
            option_map_transfer: super::OptionMapTransferData::from_source(
                source.option_map_transfer(),
            ),
            validation_borrow: source.validation_borrow().clone(),
            initial_readiness,
            initializers: source
                .field_initializers()
                .map(super::CleanupData::from_source)
                .collect(),
            wrapper_drop: super::own_drop_duties(source.on_wrapper_drop().duties()),
        };
        if row.lifecycle != expected {
            return Err(super::Refusal::StorageLifecycle);
        }
        Ok(())
    }

    fn assert_generated_storage_roster(
        schedules: &[super::GeneratedStorageSchedule],
        expected: &[Value],
    ) {
        assert_eq!(schedules.len(), expected.len());
        let actual_owners = schedules
            .iter()
            .map(|row| {
                let (factory, validation) = row.schedule.roots();
                assert_ne!(factory, validation);
                (row.owner.as_str(), row.marker.as_str())
            })
            .collect::<BTreeSet<_>>();
        assert_eq!(actual_owners.len(), schedules.len());
        let expected_owners = expected
            .iter()
            .map(|row| {
                (
                    row["owner"].as_str().unwrap(),
                    row["marker"].as_str().unwrap(),
                )
            })
            .collect::<BTreeSet<_>>();
        assert_eq!(actual_owners, expected_owners);
    }

    fn assert_option_map_transfer(row: &super::GeneratedStorageSchedule) {
        assert_eq!(
            super::check_option_map_transfer(row.schedule.wrapper(), &row.lifecycle),
            Ok(())
        );
        for mutation in [
            "borrowed-output",
            "foreign-output-origin",
            "wrong-output-site",
            "declared-output",
        ] {
            let mut lifecycle = row.lifecycle.clone();
            let map = &mut lifecycle.option_map_transfer;
            if mutation == "borrowed-output" {
                map.output.borrowed = true;
            } else if mutation == "foreign-output-origin" {
                map.output.origin = super::Origin::Static("fake_foreign_output".to_owned());
            } else if mutation == "wrong-output-site" {
                match &mut map.output.origin {
                    super::Origin::Temporary(site) => site.lexical.push(0),
                    super::Origin::Parameter { .. }
                    | super::Origin::Static(_)
                    | super::Origin::Projection { .. } => {
                        panic!("the output starts as a temporary");
                    }
                }
            } else if mutation == "declared-output" {
                map.output.declaration = Some(map.site.clone());
            } else {
                panic!("unknown Option::map transfer mutation: {mutation}");
            }
            assert_eq!(
                super::check_option_map_transfer(row.schedule.wrapper(), &lifecycle),
                Err(super::Refusal::StorageLifecycle),
                "report rejects {mutation}"
            );
        }
    }

    fn assert_staged_schema_phase(report: &DerivationResults) {
        let staged_schema = report
            .generated_storage
            .iter()
            .filter(|row| row.marker == "StagedSchema9")
            .collect::<Vec<_>>();
        assert_eq!(
            staged_schema.len(),
            1,
            "captured staged-schema marker is unique"
        );
        let staged_components = staged_schema[0]
            .components
            .as_ref()
            .expect("source report retains staged components");
        assert_eq!(
            staged_components.initializers,
            vec![GeneratedStorageInitializer {
                field: "__jsonschema_regex_0_cache".to_owned(),
                program: "__stagedschema9_impl::__JSONSCHEMA_REGEX_0_REGEX".to_owned(),
                initializer: Site {
                    function: 6,
                    lexical: vec![0, 1, 0, 0],
                },
                none_at: Site {
                    function: 6,
                    lexical: vec![0, 1, 0, 0, 0],
                },
                unwind_region: Site {
                    function: 6,
                    lexical: vec![0, 1, 0, 0],
                },
                bytes: [0, 32_170, 32_170],
            }],
            "captured complete phase literal for StagedSchema9"
        );
        assert_eq!(
            staged_schema[0].lifecycle.wrapper_drop,
            vec![DropDutyData {
                field: "__jsonschema_regex_0_cache".to_owned(),
                program: "__stagedschema9_impl::__JSONSCHEMA_REGEX_0_REGEX".to_owned(),
                site: Site {
                    function: 6,
                    lexical: vec![0, 1, 0, 0],
                },
            }],
            "captured wrapper-drop phase for StagedSchema9"
        );
        assert_eq!(
            staged_schema[0].lifecycle.initializers,
            vec![CleanupData {
                none_at: Site {
                    function: 6,
                    lexical: vec![0, 1, 0, 0, 0],
                },
                unwind_region: Site {
                    function: 6,
                    lexical: vec![0, 1, 0, 0],
                },
                none_drops: Vec::new(),
                unwind_drops: Vec::new(),
            }],
            "captured partial-failure cleanup for StagedSchema9"
        );
    }

    fn assert_single_dispatch_storage(
        report: &DerivationResults,
        view: ValidationView<'_>,
        expected_bundles: &BTreeMap<String, [usize; 4]>,
    ) {
        let declarations = view.graph()["declarations"]
            .as_array()
            .expect("declarations");
        let mut expected_owner_peaks = BTreeMap::new();
        for declaration in declarations {
            let owner = declaration["owner"].as_str().expect("owner");
            let marker = declaration["marker"].as_str().expect("marker");
            let peak = expected_bundles
                .get(owner)
                .expect("independent owner bundle")[3];
            assert!(
                expected_owner_peaks
                    .insert((owner.to_owned(), marker.to_owned()), peak)
                    .is_none(),
                "unique owner/marker declaration"
            );
        }
        assert_eq!(expected_owner_peaks.len(), expected_bundles.len());
        let expected_dispatch_peak = expected_owner_peaks
            .values()
            .copied()
            .max()
            .expect("nonempty owner dispatches");
        assert_eq!(
            report.single_dispatch_storage,
            Ok(SingleDispatchStorage {
                owner_peaks: expected_owner_peaks,
                peak_bytes: expected_dispatch_peak,
            }),
            "one dispatcher call selects one owner-specific bundle peak"
        );
    }

    fn assert_generated_storage_phases(
        report: &DerivationResults,
        view: ValidationView<'_>,
        expected_bundles: &BTreeMap<String, [usize; 4]>,
        heaps_by_identity: &BTreeMap<&str, usize>,
    ) {
        assert_eq!(expected_bundles.len(), report.generated_storage.len());
        for row in &report.generated_storage {
            let components = row
                .components
                .as_ref()
                .expect("canonical report retains actual component/prefix join");
            let expected_bundle = expected_bundles
                .get(&row.owner)
                .expect("each generated owner has a component bundle");
            assert_eq!(
                components.bundle, *expected_bundle,
                "independent bundle oracle for {}",
                row.owner
            );

            let declarations = view.graph()["declarations"]
                .as_array()
                .expect("declarations");
            let mut matching = declarations.iter().filter(|declaration| {
                declaration["owner"].as_str() == Some(row.owner.as_str())
                    && declaration["marker"].as_str() == Some(row.marker.as_str())
            });
            let declaration = matching.next().expect("source declaration");
            assert!(matching.next().is_none(), "unique source declaration");
            let mut programs = BTreeMap::new();
            for program in declaration["programs"].as_array().expect("programs") {
                let symbol = program["symbol"].as_str().expect("program symbol");
                let identity = program["identity"].as_str().expect("program identity");
                assert!(programs.insert(symbol, identity).is_none());
            }

            let mut completed_bytes = 0_usize;
            let mut failures = row.schedule.failed_initializers();
            let mut expected_phases = Vec::new();
            for (field, program, site, _) in row.schedule.initializers() {
                let (unwind_region, none_at, _) =
                    failures.next().expect("matching failure cleanup");
                let symbol = program.rsplit_once("::").expect("qualified program").1;
                let identity = programs
                    .remove(symbol)
                    .expect("declared initializer program");
                let constructor_bytes = *heaps_by_identity
                    .get(identity)
                    .expect("initializer program heap");
                let peak_bytes = completed_bytes
                    .checked_add(constructor_bytes)
                    .expect("component prefix arithmetic");
                expected_phases.push(GeneratedStorageInitializer {
                    field: field.to_owned(),
                    program: program.to_owned(),
                    initializer: site.clone(),
                    none_at: none_at.clone(),
                    unwind_region: unwind_region.clone(),
                    bytes: [completed_bytes, constructor_bytes, peak_bytes],
                });
                completed_bytes = peak_bytes;
            }
            assert!(programs.is_empty(), "all declared programs are initialized");
            assert!(failures.next().is_none(), "all cleanup rows are consumed");
            assert_eq!(
                components.initializers, expected_phases,
                "prefix phases for {}",
                row.owner
            );
        }
    }

    fn expected_storage_field_releases(
        row: &super::GeneratedStorageSchedule,
    ) -> Vec<super::StorageFieldRelease> {
        let paths = row
            .stack
            .as_ref()
            .expect("generated owner has parsed cleanup paths")
            .cache_cleanup_paths()
            .expect("generated owner cleanup paths are source-derived");
        row.schedule
            .initializers()
            .enumerate()
            .map(
                |(index, (field, program, initializer, completed_siblings))| {
                    let cleanup = row
                        .lifecycle
                        .initializers
                        .get(index)
                        .expect("source lifecycle has each initializer");
                    let component = row
                        .components
                        .as_ref()
                        .expect("generated owner has components")
                        .initializers
                        .get(index)
                        .expect("component source has each initializer");
                    let partial = paths
                        .iter()
                        .find(|path| {
                            path.kind == stack::CacheCleanupKind::ReturnedNone
                                && path.initializer.as_ref() == Some(initializer)
                        })
                        .expect("stack source has a partial-return path for each initializer");
                    let unwind = paths
                        .iter()
                        .find(|path| {
                            path.kind == stack::CacheCleanupKind::Unwind
                                && path.trigger == cleanup.unwind_region
                        })
                        .expect("stack source has an unwind path for each initializer");
                    let wrapper_drop = row
                        .lifecycle
                        .wrapper_drop
                        .get(index)
                        .expect("source lifecycle has each wrapper field drop")
                        .clone();
                    super::StorageFieldRelease {
                        wrapper: row.schedule.wrapper().to_owned(),
                        field: field.to_owned(),
                        program: program.to_owned(),
                        initializer: initializer.clone(),
                        completed_siblings: completed_siblings.to_vec(),
                        partial_path: partial.trigger.clone(),
                        partial_initialized_fields: partial.initialized_fields.clone(),
                        partial_drops: partial.drops.clone(),
                        unwind_path: unwind.trigger.clone(),
                        unwind_initialized_fields: unwind.initialized_fields.clone(),
                        unwind_drops: unwind.drops.clone(),
                        wrapper_drop,
                        component_bytes: component.bytes,
                    }
                },
            )
            .collect()
    }

    fn assert_generated_storage_counts(
        report: &DerivationResults,
        expected_bundles: &BTreeMap<String, [usize; 4]>,
    ) {
        for row in &report.generated_storage {
            let field_count = row.schedule.initializers().count();
            let expected_bundle = expected_bundles
                .get(&row.owner)
                .expect("independent bundle oracle includes every generated owner");
            assert_eq!(
                row.cleanup,
                StorageCleanupComposition {
                    fields: field_count,
                    partial_return_paths: field_count,
                    unwind_paths: field_count.saturating_add(1),
                    wrapper_drop_fields: field_count,
                    hostname_callbacks: row
                        .schedule
                        .callbacks()
                        .filter(|(_, helper, _)| {
                            *helper == operations::Primitive::HostnameFormat
                        })
                        .count(),
                    largest_initializer_prefix_bytes: expected_bundle[0],
                    covered_bundle_peak_bytes: expected_bundle[3],
                    field_releases: expected_storage_field_releases(row),
                },
                "source cleanup and component join for {}::{}",
                row.owner,
                row.marker
            );
            if field_count == 0 {
                assert_eq!(row.cleanup.partial_return_paths, 0);
                assert_eq!(row.cleanup.unwind_paths, 1);
                assert_eq!(row.cleanup.wrapper_drop_fields, 0);
            }
        }
    }

    #[derive(Clone, Copy)]
    enum InitializerPrefixMutation {
        WrongCompletedPrefix,
        WrongPrefixPeak,
        MissingInitializer,
        BundleDoesNotCoverPrefix,
    }

    impl InitializerPrefixMutation {
        const ALL: [Self; 4] = [
            Self::WrongCompletedPrefix,
            Self::WrongPrefixPeak,
            Self::MissingInitializer,
            Self::BundleDoesNotCoverPrefix,
        ];

        fn label(self) -> &'static str {
            match self {
                Self::WrongCompletedPrefix => "wrong completed prefix",
                Self::WrongPrefixPeak => "wrong initializer peak",
                Self::MissingInitializer => "missing initializer",
                Self::BundleDoesNotCoverPrefix => "bundle does not cover prefix",
            }
        }

        fn apply(self, components: &mut GeneratedStorageComponents) {
            match self {
                Self::WrongCompletedPrefix => {
                    let next = &mut components.initializers[1].bytes;
                    assert!(next[1] > 0, "next initializer has a nonzero allocation");
                    next[0] = next[0].saturating_add(1);
                    next[1] = next[1].saturating_sub(1);
                }
                Self::WrongPrefixPeak => {
                    components.initializers[0].bytes[2] =
                        components.initializers[0].bytes[2].saturating_add(1);
                    let next = &mut components.initializers[1].bytes;
                    assert!(next[1] > 0, "next initializer has a nonzero allocation");
                    next[0] = next[0].saturating_add(1);
                    next[1] = next[1].saturating_sub(1);
                }
                Self::MissingInitializer => {
                    components.initializers.pop();
                }
                Self::BundleDoesNotCoverPrefix => components.bundle[3] = 0,
            }
        }
    }

    fn assert_initializer_prefix_refusals(row: &super::GeneratedStorageSchedule) {
        let components = row
            .components
            .as_ref()
            .expect("generated owner has storage components")
            .clone();
        assert!(
            components.initializers.len() >= 2,
            "prefix mutation fixture has multiple initializers"
        );
        assert!(
            components.bundle[3] > 0,
            "prefix mutation fixture has a nonzero bundle peak"
        );
        let observed = InitializerPrefixMutation::ALL
            .into_iter()
            .map(|mutation| {
                let mut mutated = components.clone();
                mutation.apply(&mut mutated);
                (
                    mutation.label(),
                    super::check_component_prefix_coverage(&mutated),
                )
            })
            .collect::<Vec<_>>();
        assert!(
            observed.iter().all(|(_, result)| result.is_err()),
            "storage prefix proof must refuse each corrupted phase: {observed:?}"
        );
    }

    fn assert_cleanup_owner_coverage_refusals(row: &super::GeneratedStorageSchedule) {
        let initializers = row.schedule.initializers().collect::<Vec<_>>();
        assert!(
            initializers.len() >= 2,
            "a nonempty initialized prefix exists"
        );
        let initializer = initializers[1].2.clone();
        let source_cleanup = row
            .lifecycle
            .initializers
            .get(1)
            .expect("the second initializer has source cleanup")
            .clone();
        let components = row
            .components
            .as_ref()
            .expect("generated owner has storage components");
        let paths = row
            .stack
            .as_ref()
            .expect("generated owner has parsed stack paths")
            .cache_cleanup_paths()
            .expect("generated owner has source cleanup paths");

        for kind in [
            stack::CacheCleanupKind::ReturnedNone,
            stack::CacheCleanupKind::Unwind,
        ] {
            let path_index = paths
                .iter()
                .position(|path| match kind {
                    stack::CacheCleanupKind::ReturnedNone => {
                        path.kind == kind && path.initializer.as_ref() == Some(&initializer)
                    }
                    stack::CacheCleanupKind::Unwind => {
                        path.kind == kind && path.trigger == source_cleanup.unwind_region
                    }
                })
                .expect("the second initializer has both cleanup paths");
            let mut mutated_lifecycle = row.lifecycle.clone();
            let mut mutated_paths = paths.clone();
            let cleanup_drops = match kind {
                stack::CacheCleanupKind::ReturnedNone => {
                    &mut mutated_lifecycle
                        .initializers
                        .get_mut(1)
                        .expect("source cleanup remains present")
                        .none_drops
                }
                stack::CacheCleanupKind::Unwind => {
                    &mut mutated_lifecycle
                        .initializers
                        .get_mut(1)
                        .expect("source cleanup remains present")
                        .unwind_drops
                }
            };
            let path_drops = &mut mutated_paths
                .get_mut(path_index)
                .expect("the source path remains present")
                .drops;
            assert_eq!(cleanup_drops.len(), 1, "one initialized sibling is dropped");
            assert_eq!(path_drops.len(), 1, "one initialized sibling is dropped");
            cleanup_drops[0].field = "fake_unowned_cache".to_owned();
            path_drops[0].field = "fake_unowned_cache".to_owned();

            assert_eq!(
                super::derive_storage_field_releases(
                    &row.schedule,
                    &mutated_lifecycle,
                    components,
                    &mutated_paths,
                ),
                Err(Refusal::StorageLifecycle),
                "{kind:?} drop cannot escape the initialized wrapper-owned prefix"
            );
        }
    }

    fn assert_generated_storage_components(report: &DerivationResults, view: ValidationView<'_>) {
        use crate::schema_validation::tests::{expected_cache_bundles, inspect_program_heaps};

        assert_staged_schema_phase(report);
        let heap_rows = inspect_program_heaps(view).0;
        let expected_bundles =
            expected_cache_bundles(view, &heap_rows).expect("independent component bundle oracle");
        assert_single_dispatch_storage(report, view, &expected_bundles);
        assert_generated_storage_counts(report, &expected_bundles);
        let multi_cache = report
            .generated_storage
            .iter()
            .find(|row| row.schedule.initializers().count() == 3)
            .expect("a three-field generated owner exercises sibling cleanup");
        assert_eq!(multi_cache.cleanup.fields, 3);
        assert_eq!(multi_cache.cleanup.partial_return_paths, 3);
        assert_eq!(multi_cache.cleanup.unwind_paths, 4);
        assert_initializer_prefix_refusals(multi_cache);
        assert_cleanup_owner_coverage_refusals(multi_cache);
        let heaps_by_identity = heap_rows
            .iter()
            .map(|row| {
                (
                    row.identity(),
                    row.heap().expect("program heap exists").peak,
                )
            })
            .collect::<BTreeMap<_, _>>();
        assert_generated_storage_phases(report, view, &expected_bundles, &heaps_by_identity);
    }

    fn assert_generated_stack_sources(report: &DerivationResults, bodies: &Bodies<'_>) {
        let expected = bodies
            .analyses()
            .iter()
            .map(|(owner, marker, result)| {
                (
                    (owner.as_str(), marker.as_str()),
                    result.as_ref().unwrap().recipe(),
                )
            })
            .collect::<BTreeMap<_, _>>();
        let mut outcomes = Vec::new();
        for row in &report.generated_storage {
            let recipe = expected[&(row.owner.as_str(), row.marker.as_str())];
            outcomes.push((
                row.owner.as_str(),
                row.stack.as_ref().map(|projection| {
                    (
                        projection.roots() == recipe.roots.as_slice(),
                        projection.function_frames().collect::<BTreeSet<_>>()
                            == recipe.functions.keys().copied().collect(),
                        projection.target_frames_unavailable(),
                    )
                }),
            ));
        }
        assert_eq!(outcomes.len(), expected.len());
        assert!(!outcomes.is_empty());
        assert!(
            outcomes
                .iter()
                .all(|(_, result)| *result == Ok((true, true, true))),
            "canonical report must retain generated stack roots, frames and unavailable target bytes: {outcomes:?}"
        );
    }

    fn assert_generated_dispatch_sources(report: &DerivationResults, view: ValidationView<'_>) {
        let expected_forwarding = expected_validation_forwarding();
        let mut expected_roster = view.graph()["declarations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| {
                (
                    row["owner"].as_str().unwrap(),
                    row["marker"].as_str().unwrap(),
                )
            })
            .collect::<Vec<_>>();
        expected_roster.sort_unstable();
        let outcomes = report
            .generated_storage
            .iter()
            .map(|row| {
                let owner = row.owner.as_str();
                let marker = row.marker.as_str();
                let (factory, validation) = row.schedule.roots();
                (
                    owner,
                    row.dispatch.as_ref().map(|joined| {
                        (
                            joined.association() == (owner, marker, [factory, validation]),
                            joined.release_roster().collect::<Vec<_>>() == expected_roster,
                            joined.caller_frame_unavailable(),
                            joined.caller_forwarding() == &expected_forwarding,
                        )
                    }),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(outcomes.len(), expected_roster.len());
        assert!(!outcomes.is_empty());
        assert!(
            outcomes
                .iter()
                .all(|(_, result)| *result == Ok((true, true, true, true))),
            "canonical report must retain the AST-derived dispatch roots and cache-release roster: {outcomes:?}"
        );
        assert!(
            report
                .generated_storage
                .iter()
                .any(|row| !row.cleanup.field_releases.is_empty()),
            "the source fixture exercises the generated cache release projection"
        );
    }

    fn assert_source_derivation_output(report: &CurrentReport) {
        assert_eq!(check_current_output(report, &report.document), Ok(()));
        assert_source_claim_output(report);
        let mut noncanonical = report.document.clone();
        assert_eq!(noncanonical["serving_permission"], false);
        noncanonical["serving_permission"] = json!(true);
        assert_eq!(
            check_current_output(report, &noncanonical),
            Err(Refusal::NonCanonicalField)
        );
        let rows = [
            ("storage", "storage_lifecycle_not_closed"),
            ("work", "ordinary_primitive_work_not_closed"),
            ("structural_stack", "primitive_stack_not_closed"),
            (
                "shape_correspondence",
                "source_affine_coefficients_not_closed",
            ),
            ("attempted_work", "caller_attempt_closure_not_closed"),
        ];
        let mut outcomes = Vec::new();
        for mask in 1_u8..32 {
            let mut forged = report.document.clone();
            for (index, (name, reason)) in rows.iter().enumerate() {
                let status = report.document["derivations"][name]["status"]
                    .as_str()
                    .unwrap();
                assert!(matches!(status, "Incomplete" | "Complete"));
                if mask & (1_u8 << index) != 0 {
                    forged["derivations"][name] = if status == "Incomplete" {
                        json!({"status":"Complete"})
                    } else {
                        json!({"status":"Incomplete","reason":reason})
                    };
                }
            }
            let all_complete = rows
                .iter()
                .all(|(name, _)| forged["derivations"][name]["status"] == "Complete");
            forged["status"] = json!(if all_complete {
                "CommonSourceComplete"
            } else {
                "Incomplete"
            });
            assert_ne!(forged["derivations"], report.document["derivations"]);
            assert_eq!(check_current_report(&forged), Ok(()));
            outcomes.push(check_current_output(report, &forged));
            assert_eq!(check_current_output(report, &report.document), Ok(()));
        }
        assert_eq!(
            outcomes,
            vec![Err(Refusal::DerivationOutput); 31],
            "format-valid completion rows must agree with actual producer results"
        );
    }

    // Source flags are output claims, not user-supplied completion switches.
    // Keep the original 31 derivation-row forgery controls independently.
    fn assert_source_claim_output(report: &CurrentReport) {
        for field in ["input_caps", "fresh_serial_lifetime"] {
            let mut changed = report.document.clone();
            let current = changed["premises"][field].as_str().unwrap();
            changed["premises"][field] = json!(match current {
                "caller_source_join_required" => "caller_source_joined",
                "caller_source_joined" => "caller_source_join_required",
                "source_proof_required" => "source_proved",
                "source_proved" => "source_proof_required",
                _ => panic!("unexpected source claim"),
            });
            assert_eq!(check_current_report(&changed), Ok(()));
            assert_eq!(
                check_current_output(report, &changed),
                Err(Refusal::DerivationOutput)
            );
        }
        let mut changed = report.document.clone();
        for row in changed["coverage"]["contexts"].as_array_mut().unwrap() {
            row["source_proof"] = json!(if row["source_proof"] == "source_proved" {
                "not_established"
            } else {
                "source_proved"
            });
        }
        assert_eq!(check_current_report(&changed), Ok(()));
        assert_eq!(
            check_current_output(report, &changed),
            Err(Refusal::DerivationOutput)
        );
        for field in ["input_caps", "fresh_serial_lifetime", "allocation_success"] {
            let mut invalid = report.document.clone();
            invalid["premises"][field] = json!("unverified_claim");
            assert_eq!(
                check_current_report(&invalid),
                Err(Refusal::NonCanonicalField)
            );
        }
    }

    #[derive(Debug, Default, Eq, PartialEq)]
    struct RetiredSites {
        declarations: BTreeSet<String>,
        calls: BTreeSet<String>,
        references: BTreeSet<String>,
        fields: BTreeSet<String>,
        kinds: BTreeSet<String>,
    }

    impl RetiredSites {
        fn combine(&mut self, other: Self) {
            self.declarations.extend(other.declarations);
            self.calls.extend(other.calls);
            self.references.extend(other.references);
            self.fields.extend(other.fields);
            self.kinds.extend(other.kinds);
        }
    }

    fn retired_function(name: &str) -> bool {
        matches!(
            name,
            "assert_selected_cache_heap" | "selected_cache_bundle" | "check_current_report_fields"
        )
    }

    fn retired_kind(kind: &str) -> bool {
        matches!(
            kind,
            "conditional_native_schema_cache_heap_candidate" | "conditional_source_shape"
        )
    }

    // Only a literal string or json!(literal string), not arbitrary dataflow.
    fn assigned_retired_kind(expression: &syn::Expr) -> Option<String> {
        let kind = match expression {
            syn::Expr::Lit(value) => {
                let syn::Lit::Str(literal) = &value.lit else {
                    return None;
                };
                literal.value()
            }
            syn::Expr::Macro(value)
                if value
                    .mac
                    .path
                    .segments
                    .last()
                    .is_some_and(|segment| segment.ident == "json") =>
            {
                syn::parse2::<syn::LitStr>(value.mac.tokens.clone())
                    .ok()?
                    .value()
            }
            syn::Expr::Array(_)
            | syn::Expr::Assign(_)
            | syn::Expr::Async(_)
            | syn::Expr::Await(_)
            | syn::Expr::Binary(_)
            | syn::Expr::Block(_)
            | syn::Expr::Break(_)
            | syn::Expr::Call(_)
            | syn::Expr::Cast(_)
            | syn::Expr::Closure(_)
            | syn::Expr::Const(_)
            | syn::Expr::Continue(_)
            | syn::Expr::Field(_)
            | syn::Expr::ForLoop(_)
            | syn::Expr::Group(_)
            | syn::Expr::If(_)
            | syn::Expr::Index(_)
            | syn::Expr::Infer(_)
            | syn::Expr::Let(_)
            | syn::Expr::Loop(_)
            | syn::Expr::Macro(_)
            | syn::Expr::Match(_)
            | syn::Expr::MethodCall(_)
            | syn::Expr::Paren(_)
            | syn::Expr::Path(_)
            | syn::Expr::Range(_)
            | syn::Expr::RawAddr(_)
            | syn::Expr::Reference(_)
            | syn::Expr::Repeat(_)
            | syn::Expr::Return(_)
            | syn::Expr::Struct(_)
            | syn::Expr::Try(_)
            | syn::Expr::TryBlock(_)
            | syn::Expr::Tuple(_)
            | syn::Expr::Unary(_)
            | syn::Expr::Unsafe(_)
            | syn::Expr::Verbatim(_)
            | syn::Expr::While(_)
            | syn::Expr::Yield(_)
            | _ => return None,
        };
        retired_kind(&kind).then_some(kind)
    }

    fn retired_json(stream: TokenStream) -> (bool, BTreeSet<String>) {
        let tokens: Vec<_> = stream.into_iter().collect();
        let mut field = false;
        let mut kinds = BTreeSet::new();
        for window in tokens.windows(2) {
            let [TokenTree::Literal(key_token), TokenTree::Punct(colon)] = window else {
                continue;
            };
            if let Ok(key) =
                syn::parse2::<syn::LitStr>(TokenStream::from(TokenTree::Literal(key_token.clone())))
                && colon.as_char() == ':'
                && key.value() == "native_cache_heap_candidate"
            {
                field = true;
            }
        }
        for window in tokens.windows(3) {
            let [
                TokenTree::Literal(key_token),
                TokenTree::Punct(colon),
                TokenTree::Literal(value_token),
            ] = window
            else {
                continue;
            };
            let (Ok(key), Ok(value)) = (
                syn::parse2::<syn::LitStr>(TokenStream::from(TokenTree::Literal(
                    key_token.clone(),
                ))),
                syn::parse2::<syn::LitStr>(TokenStream::from(TokenTree::Literal(
                    value_token.clone(),
                ))),
            ) else {
                continue;
            };
            let kind = value.value();
            if key.value() == "kind" && colon.as_char() == ':' && retired_kind(&kind) {
                kinds.insert(kind);
            }
        }
        for token in &tokens {
            if let TokenTree::Group(group) = token {
                let (nested_field, nested_kinds) = retired_json(group.stream());
                field |= nested_field;
                kinds.extend(nested_kinds);
            }
        }
        (field, kinds)
    }

    // Authored census fixtures have no writer exclusions.
    fn census(syntax: &mut syn::File) -> RetiredSites {
        census_with(syntax, FixtureOwner::None)
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum FixtureOwner {
        None,
        Report,
        Admission,
    }

    fn fixture_owner(path: &Path) -> FixtureOwner {
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/schema_validation");
        if path == directory.join("report/mod.rs") {
            FixtureOwner::Report
        } else if path == directory.join("admission.rs") {
            FixtureOwner::Admission
        } else {
            FixtureOwner::None
        }
    }

    fn private_unit_module(module: &syn::ItemMod) -> bool {
        module.ident == "tests"
            && matches!(module.vis, syn::Visibility::Inherited)
            && matches!(module.attrs.as_slice(), [attribute] if matches!(&attribute.style, syn::AttrStyle::Outer) && matches!(&attribute.meta,
                syn::Meta::List(list) if list.path.is_ident("cfg") && list.tokens.to_string() == "test"))
    }

    fn negative_fixture(owner: FixtureOwner, function: &syn::ItemFn) -> bool {
        if !matches!(function.vis, syn::Visibility::Inherited) {
            return false;
        }
        match owner {
            FixtureOwner::None => false,
            FixtureOwner::Report => {
                let expected: syn::Signature =
                    syn::parse_quote!(fn assert_report_mutants(current: &Value));
                function.sig.to_token_stream().to_string() == expected.to_token_stream().to_string()
                    && function.attrs.is_empty()
            }
            FixtureOwner::Admission => {
                let expected: syn::Signature =
                    syn::parse_quote!(fn retired_candidate_cannot_supply_costs());
                function.sig.to_token_stream().to_string() == expected.to_token_stream().to_string()
                    && matches!(function.attrs.as_slice(), [attribute] if attribute.path().is_ident("test")
                        && matches!(&attribute.style, syn::AttrStyle::Outer)
                        && matches!(&attribute.meta, syn::Meta::Path(_)))
            }
        }
    }

    // Only the two exact private negative-fixture functions may contain retired
    // writer data. Symbols/references are scanned there too. This is not a
    // wildcard test-module exemption or a general dataflow classifier.
    struct Inventory {
        sites: RetiredSites,
        writers: bool,
        owner: FixtureOwner,
        modules: Vec<String>,
        private_unit: bool,
        function: Option<String>,
    }
    impl VisitMut for Inventory {
        fn visit_item_mod_mut(&mut self, i: &mut syn::ItemMod) {
            let previous_writers = self.writers;
            let previous_unit = self.private_unit;
            let depth = self.modules.len();
            self.private_unit = self.modules.is_empty() && private_unit_module(i);
            self.modules.push(i.ident.unraw().to_string());
            self.writers = true;
            visit_mut::visit_item_mod_mut(self, i);
            self.writers = previous_writers;
            self.private_unit = previous_unit;
            self.modules.truncate(depth);
        }
        fn visit_item_fn_mut(&mut self, i: &mut syn::ItemFn) {
            let name = i.sig.ident.to_string();
            let previous_writers = self.writers;
            let ancestor = self.function.replace(name.clone());
            self.writers =
                !(ancestor.is_none() && self.private_unit && negative_fixture(self.owner, i));
            if retired_function(&name) {
                self.sites.declarations.insert(name);
            }
            visit_mut::visit_item_fn_mut(self, i);
            self.writers = previous_writers;
            self.function = ancestor;
        }
        fn visit_expr_path_mut(&mut self, i: &mut syn::ExprPath) {
            if let Some(segment) = i.path.segments.last()
                && retired_function(&segment.ident.to_string())
            {
                self.sites.references.insert(segment.ident.to_string());
            }
            visit_mut::visit_expr_path_mut(self, i);
        }
        fn visit_expr_call_mut(&mut self, i: &mut syn::ExprCall) {
            if let syn::Expr::Path(path) = i.func.as_ref()
                && let Some(segment) = path.path.segments.last()
                && retired_function(&segment.ident.to_string())
            {
                self.sites.calls.insert(segment.ident.to_string());
            }
            visit_mut::visit_expr_call_mut(self, i);
        }
        fn visit_expr_assign_mut(&mut self, i: &mut syn::ExprAssign) {
            if self.writers
                && let syn::Expr::Index(index) = i.left.as_ref()
                && let syn::Expr::Lit(key_expression) = index.index.as_ref()
                && let syn::Lit::Str(key) = &key_expression.lit
            {
                match key.value().as_str() {
                    "native_cache_heap_candidate" => {
                        self.sites.fields.insert(key.value());
                    }
                    "kind" => {
                        if let Some(kind) = assigned_retired_kind(i.right.as_ref()) {
                            self.sites.kinds.insert(kind);
                        }
                    }
                    _ => {}
                }
            }
            visit_mut::visit_expr_assign_mut(self, i);
        }
        fn visit_macro_mut(&mut self, i: &mut syn::Macro) {
            if self.writers
                && i.path
                    .segments
                    .last()
                    .is_some_and(|segment| segment.ident == "json")
            {
                let (field, kinds) = retired_json(i.tokens.clone());
                if field {
                    self.sites
                        .fields
                        .insert("native_cache_heap_candidate".to_owned());
                }
                self.sites.kinds.extend(kinds);
            }
            visit_mut::visit_macro_mut(self, i);
        }
    }
    fn census_with(syntax: &mut syn::File, owner: FixtureOwner) -> RetiredSites {
        let mut inventory = Inventory {
            sites: RetiredSites::default(),
            writers: true,
            owner,
            modules: Vec::new(),
            private_unit: false,
            function: None,
        };
        inventory.visit_file_mut(syntax);
        inventory.sites
    }

    #[derive(Debug, Eq, PartialEq)]
    enum CensusRefusal {
        ModuleCoverage,
        Source,
    }

    fn path_token(tokens: TokenStream) -> bool {
        tokens.into_iter().any(|token| match token {
            TokenTree::Ident(name) => name == "path",
            TokenTree::Group(group) => path_token(group.stream()),
            TokenTree::Literal(_) | TokenTree::Punct(_) => false,
        })
    }

    fn ordinary_source(
        directory: &Path,
        name: &str,
    ) -> Result<(PathBuf, syn::File), CensusRefusal> {
        let mut found = Vec::new();
        for path in [
            directory.join(format!("{name}.rs")),
            directory.join(name).join("mod.rs"),
        ] {
            match fs::symlink_metadata(&path) {
                Ok(_) => found.push(path),
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(_error) => return Err(CensusRefusal::Source),
            }
        }
        let [path] = found.as_slice() else {
            return Err(CensusRefusal::ModuleCoverage);
        };
        let bytes = read_regular(path).map_err(|_error| CensusRefusal::Source)?;
        let syntax = syn::parse_file(from_utf8(&bytes).map_err(|_error| CensusRefusal::Source)?)
            .map_err(|_error| CensusRefusal::Source)?;
        Ok((path.clone(), syntax))
    }

    // Follow all ordinary declarations, including cfg branches, with the
    // existing bounded regular reader. Missing/ambiguous modules never skip.
    fn module_census(
        syntax: &mut syn::File,
        directory: &Path,
        seen: &mut BTreeSet<PathBuf>,
        resolve: &mut impl FnMut(&Path, &str) -> Result<(PathBuf, syn::File), CensusRefusal>,
        owner: FixtureOwner,
    ) -> Result<RetiredSites, CensusRefusal> {
        struct Modules {
            directory: PathBuf,
            requests: Vec<(PathBuf, String)>,
            overridden: bool,
        }
        impl VisitMut for Modules {
            fn visit_item_mod_mut(&mut self, i: &mut syn::ItemMod) {
                self.overridden |= i.attrs.iter().any(|attribute| {
                    attribute.path().is_ident("path") || matches!(&attribute.meta,
                        syn::Meta::List(list) if list.path.is_ident("cfg_attr") && path_token(list.tokens.clone()))
                });
                let name = i.ident.unraw().to_string();
                if i.content.is_some() {
                    self.directory.push(&name);
                    visit_mut::visit_item_mod_mut(self, i);
                    self.directory.pop();
                } else {
                    self.requests.push((self.directory.clone(), name));
                }
            }
        }
        let mut result = census_with(syntax, owner);
        let mut modules = Modules {
            directory: directory.to_owned(),
            requests: Vec::new(),
            overridden: false,
        };
        modules.visit_file_mut(syntax);
        if modules.overridden {
            return Err(CensusRefusal::ModuleCoverage);
        }
        for (child_directory, name) in modules.requests {
            let (path, mut child) = resolve(&child_directory, &name)?;
            let child_owner = fixture_owner(&path);
            if !seen.insert(path) {
                return Err(CensusRefusal::ModuleCoverage);
            }
            result.combine(module_census(
                &mut child,
                &child_directory.join(name),
                seen,
                resolve,
                child_owner,
            )?);
        }
        Ok(result)
    }

    fn assert_module_controls() {
        let mut syntax: syn::File = syn::parse_quote!(
            mod observations;
        );
        let mut seen = BTreeSet::from([PathBuf::from("fixture/root.rs")]);
        let mut requested = false;
        let found = module_census(
            &mut syntax,
            Path::new("fixture"),
            &mut seen,
            &mut |directory, name| {
                assert_eq!(directory, Path::new("fixture"));
                assert_eq!(name, "observations");
                requested = true;
                Ok((
                    PathBuf::from("fixture/observations.rs"),
                    syn::parse_quote!(
                        fn selected_cache_bundle() {}
                    ),
                ))
            },
            FixtureOwner::None,
        )
        .unwrap();
        assert!(requested);
        assert!(seen.contains(Path::new("fixture/observations.rs")));
        assert_eq!(
            found,
            RetiredSites {
                declarations: BTreeSet::from(["selected_cache_bundle".to_owned()]),
                ..RetiredSites::default()
            }
        );
        let mut missing = BTreeSet::from([PathBuf::from("fixture/root.rs")]);
        assert_eq!(
            module_census(
                &mut syntax,
                Path::new("fixture"),
                &mut missing,
                &mut |_, _| Err(CensusRefusal::ModuleCoverage),
                FixtureOwner::None
            ),
            Err(CensusRefusal::ModuleCoverage)
        );
        let mut unit_data: syn::File = syn::parse_quote! {
            #[cfg(test)] mod tests {
                fn negative_fixture() { json!({"native_cache_heap_candidate":{}, "kind":"conditional_native_schema_cache_heap_candidate"}); }
                fn assert_selected_cache_heap() {}
            }
        };
        assert_eq!(
            census_with(&mut unit_data, FixtureOwner::None),
            RetiredSites {
                declarations: BTreeSet::from(["assert_selected_cache_heap".to_owned()]),
                fields: BTreeSet::from(["native_cache_heap_candidate".to_owned()]),
                kinds: BTreeSet::from(
                    ["conditional_native_schema_cache_heap_candidate".to_owned()]
                ),
                ..RetiredSites::default()
            }
        );
    }

    fn expected_retired_writers() -> RetiredSites {
        RetiredSites {
            fields: BTreeSet::from(["native_cache_heap_candidate".to_owned()]),
            kinds: BTreeSet::from(["conditional_native_schema_cache_heap_candidate".to_owned()]),
            ..RetiredSites::default()
        }
    }

    fn assert_fixture_owner_controls() {
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/schema_validation");
        assert_eq!(
            fixture_owner(&directory.join("report/mod.rs")),
            FixtureOwner::Report
        );
        assert_eq!(
            fixture_owner(&directory.join("admission.rs")),
            FixtureOwner::Admission
        );
        assert_eq!(
            fixture_owner(&directory.join("observations.rs")),
            FixtureOwner::None
        );
        assert_eq!(
            fixture_owner(&directory.join("observations/report.rs")),
            FixtureOwner::None
        );
        let mut report: syn::File = syn::parse_quote! {
            #[cfg(test)] mod tests {
                fn assert_report_mutants(current: &Value) {
                    json!({"native_cache_heap_candidate":{}, "kind":"conditional_native_schema_cache_heap_candidate"});
                }
            }
        };
        assert_eq!(
            census_with(&mut report, FixtureOwner::Report),
            RetiredSites::default()
        );
        assert_eq!(
            census_with(&mut report, FixtureOwner::None),
            expected_retired_writers()
        );
        let mut admission: syn::File = syn::parse_quote! {
            #[cfg(test)] mod tests {
                #[test] fn retired_candidate_cannot_supply_costs() {
                    json!({"native_cache_heap_candidate":{}, "kind":"conditional_native_schema_cache_heap_candidate"});
                }
            }
        };
        assert_eq!(
            census_with(&mut admission, FixtureOwner::Admission),
            RetiredSites::default()
        );
        assert_eq!(
            census_with(&mut admission, FixtureOwner::Report),
            expected_retired_writers()
        );
        let mut symbols: syn::File = syn::parse_quote! {
            #[cfg(test)] mod tests {
                fn assert_report_mutants(current: &Value) {
                    let f = selected_cache_bundle;
                    assert_selected_cache_heap();
                    json!({"native_cache_heap_candidate":{}, "kind":"conditional_native_schema_cache_heap_candidate"});
                }
            }
        };
        assert_eq!(
            census_with(&mut symbols, FixtureOwner::Report),
            RetiredSites {
                calls: BTreeSet::from(["assert_selected_cache_heap".to_owned()]),
                references: BTreeSet::from([
                    "selected_cache_bundle".to_owned(),
                    "assert_selected_cache_heap".to_owned()
                ]),
                ..RetiredSites::default()
            }
        );
    }

    fn assert_writer_scope_refusals() {
        let mut observations: syn::File = syn::parse_quote! {
            #[cfg(test)] mod tests {
                pub(super) fn renamed_active_writer() {
                    json!({"native_cache_heap_candidate":{}, "kind":"conditional_native_schema_cache_heap_candidate"});
                }
                pub(super) use self::renamed_active_writer as exported_writer;
            }
        };
        assert_eq!(
            census_with(&mut observations, FixtureOwner::None),
            expected_retired_writers()
        );
        let examples: [syn::File; 4] = [
            syn::parse_quote! {
                #[cfg(test)] mod tests {
                    pub(super) fn assert_report_mutants(current: &Value) {
                        json!({"native_cache_heap_candidate":{}, "kind":"conditional_native_schema_cache_heap_candidate"});
                    }
                    pub(super) use self::assert_report_mutants as exported_writer;
                }
            },
            syn::parse_quote! {
                #[cfg(test)] mod tests { mod namespace {
                    fn assert_report_mutants(current: &Value) {
                        json!({"native_cache_heap_candidate":{}, "kind":"conditional_native_schema_cache_heap_candidate"});
                    }
                }}
            },
            syn::parse_quote! {
                #[cfg(test)] pub(super) mod tests {
                    fn assert_report_mutants(current: &Value) {
                        json!({"native_cache_heap_candidate":{}, "kind":"conditional_native_schema_cache_heap_candidate"});
                    }
                }
            },
            syn::parse_quote! {
                #[cfg(test)] mod tests {
                    fn assert_report_mutants(current: &Value) -> Value {
                        json!({"native_cache_heap_candidate":{}, "kind":"conditional_native_schema_cache_heap_candidate"})
                    }
                }
            },
        ];
        for mut syntax in examples {
            assert_eq!(
                census_with(&mut syntax, FixtureOwner::Report),
                expected_retired_writers()
            );
        }
    }

    fn assert_census_controls() {
        assert_eq!(
            census(&mut syn::parse_quote! {
                fn retained_component(report: &Value) { let _read = &report["native_cache_heap_candidate"]; }
            }),
            RetiredSites::default()
        );
        assert_eq!(
            census(&mut syn::parse_quote! { fn selected_cache_bundle() {} }),
            RetiredSites {
                declarations: BTreeSet::from(["selected_cache_bundle".to_owned()]),
                ..RetiredSites::default()
            }
        );
        assert_eq!(
            census(&mut syn::parse_quote! { fn caller() { assert_selected_cache_heap(); } }),
            RetiredSites {
                calls: BTreeSet::from(["assert_selected_cache_heap".to_owned()]),
                references: BTreeSet::from(["assert_selected_cache_heap".to_owned()]),
                ..RetiredSites::default()
            }
        );
        assert_eq!(
            census(&mut syn::parse_quote! {
                fn reference() { let f = selected_cache_bundle; let borrowed = &assert_selected_cache_heap; }
            }),
            RetiredSites {
                references: BTreeSet::from([
                    "selected_cache_bundle".to_owned(),
                    "assert_selected_cache_heap".to_owned()
                ]),
                ..RetiredSites::default()
            }
        );
        assert_eq!(
            census(
                &mut syn::parse_quote! { fn writer(mut report: Value) { report["native_cache_heap_candidate"] = Value::Null; } }
            ),
            RetiredSites {
                fields: BTreeSet::from(["native_cache_heap_candidate".to_owned()]),
                ..RetiredSites::default()
            }
        );
        assert_eq!(
            census(
                &mut syn::parse_quote! { fn writer() { json!({"native_cache_heap_candidate":{}}); } }
            ),
            RetiredSites {
                fields: BTreeSet::from(["native_cache_heap_candidate".to_owned()]),
                ..RetiredSites::default()
            }
        );
        assert_eq!(
            census(
                &mut syn::parse_quote! { fn writer() { json!({"kind":"conditional_native_schema_cache_heap_candidate"}); } }
            ),
            RetiredSites {
                kinds: BTreeSet::from(
                    ["conditional_native_schema_cache_heap_candidate".to_owned()]
                ),
                ..RetiredSites::default()
            }
        );
    }

    fn assert_retired_shape_controls() {
        assert_eq!(
            census(&mut syn::parse_quote! { fn check_current_report_fields() {} }),
            RetiredSites {
                declarations: BTreeSet::from(["check_current_report_fields".to_owned()]),
                ..RetiredSites::default()
            }
        );
        assert_eq!(
            census(&mut syn::parse_quote! {
                fn caller() { let checker = check_current_report_fields; check_current_report_fields(); }
            }),
            RetiredSites {
                calls: BTreeSet::from(["check_current_report_fields".to_owned()]),
                references: BTreeSet::from(["check_current_report_fields".to_owned()]),
                ..RetiredSites::default()
            }
        );
        let expected = RetiredSites {
            kinds: BTreeSet::from(["conditional_source_shape".to_owned()]),
            ..RetiredSites::default()
        };
        assert_eq!(
            census(&mut syn::parse_quote! {
                fn writer() { json!({"kind":"conditional_source_shape",
                    "numeric_policy_adequacy":"not_evaluated", "attempted_work_funding":"not_established"}); }
            }),
            expected
        );
        let mut negative: syn::File = syn::parse_quote! {
            #[cfg(test)] mod tests {
                #[test] fn retired_candidate_cannot_supply_costs() {
                    json!({"kind":"conditional_source_shape",
                        "numeric_policy_adequacy":"not_evaluated", "attempted_work_funding":"not_established"});
                }
            }
        };
        assert_eq!(
            census_with(&mut negative, FixtureOwner::Admission),
            RetiredSites::default()
        );
        assert_eq!(census_with(&mut negative, FixtureOwner::None), expected);
    }

    fn assert_indexed_kind_controls() {
        let examples: [(syn::File, &str); 4] = [
            (
                syn::parse_quote! {
                    fn writer(mut report: Value) { report["kind"] = json!("conditional_native_schema_cache_heap_candidate"); }
                },
                "conditional_native_schema_cache_heap_candidate",
            ),
            (
                syn::parse_quote! {
                    fn writer(mut report: Value) { report["kind"] = serde_json::json!("conditional_source_shape"); }
                },
                "conditional_source_shape",
            ),
            (
                syn::parse_quote! {
                    fn writer(mut report: StringFields) { report["kind"] = "conditional_native_schema_cache_heap_candidate"; }
                },
                "conditional_native_schema_cache_heap_candidate",
            ),
            (
                syn::parse_quote! {
                    fn writer(mut report: StringFields) { report["kind"] = "conditional_source_shape"; }
                },
                "conditional_source_shape",
            ),
        ];
        for (mut syntax, kind) in examples {
            assert_eq!(
                census(&mut syntax),
                RetiredSites {
                    kinds: BTreeSet::from([kind.to_owned()]),
                    ..RetiredSites::default()
                }
            );
        }
        assert_eq!(
            census(&mut syn::parse_quote! {
                fn writer(mut report: Value) {
                    report["kind"] = json!("schema_validation_resources");
                    report["message"] = json!("conditional_source_shape");
                }
            }),
            RetiredSites::default()
        );
    }

    #[test]
    fn retired_assembly_has_no_active_callers() {
        assert_census_controls();
        assert_module_controls();
        assert_fixture_owner_controls();
        assert_writer_scope_refusals();
        assert_retired_shape_controls();
        assert_indexed_kind_controls();
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
        let root = directory.join("schema_source_conformance.rs");
        let bytes = read_regular(&root).expect("existing bounded ordinary-source reader");
        let mut actual = syn::parse_file(from_utf8(&bytes).unwrap()).expect("ordinary root source");
        let mut seen = BTreeSet::from([root]);
        let retired = module_census(
            &mut actual,
            &directory,
            &mut seen,
            &mut ordinary_source,
            FixtureOwner::None,
        )
        .expect("complete ordinary module graph, never an omitted unreadable owner");
        for required in [
            "schema_validation/report/mod.rs",
            "schema_validation/storage/mod.rs",
            "schema_validation/storage/source.rs",
        ] {
            assert!(
                seen.contains(&directory.join(required)),
                "required active report/storage owner: {required}"
            );
        }
        assert_eq!(retired, RetiredSites::default());
    }

    #[test]
    fn unqualified_source_never_grants_serving_permission() {
        with_case(
            |seed,
             view,
             bodies,
             forwarding,
             hostname_lifecycle,
             census,
             coverage,
             _dependencies| {
                let result = describe_validation(
                    seed,
                    view,
                    bodies,
                    ValidationSourceFacts::source_only(forwarding, hostname_lifecycle),
                    census,
                    coverage,
                );
                assert_eq!(
                    result.as_ref().map(|report| &report.document),
                    Ok(&expected_document(view, census))
                );
                let report = result.unwrap();
                assert_eq!(qualification_refusal(&report), Refusal::IncompleteSource);
                for field in [
                    "resource_qualification",
                    "physical_fit",
                    "serving_permission",
                ] {
                    assert_eq!(report.document[field], false);
                }
                let mut forged = report.document.clone();
                forged["status"] = json!("CommonSourceComplete");
                assert_eq!(
                    check_current_report(&forged),
                    Err(Refusal::NonCanonicalField)
                );
                let mut hypothetical = report.document.clone();
                assert!(hypothetical.get("supplied_target_facts").is_none());
                hypothetical["supplied_target_facts"] =
                    json!({"kind":"hypothetical", "requested_bytes":7_u64});
                assert_eq!(
                    check_current_report(&hypothetical),
                    Err(Refusal::NonCanonicalField)
                );
                let native_observation = json!({"kind":"native_requested_heap_observation", "peak_requested_bytes":7_u64});
                assert_eq!(
                    check_current_report(&native_observation),
                    Err(Refusal::NonCanonicalField)
                );
                let mut missing_source = report.document.clone();
                let children = mem::take(
                    missing_source["coverage"]["children"]
                        .as_array_mut()
                        .unwrap(),
                );
                assert!(!children.is_empty());
                assert_eq!(
                    check_current_report(&missing_source),
                    Err(Refusal::ChildCoverage)
                );
            },
        );
    }
}
