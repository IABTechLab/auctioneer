//! Traversal/affine caller-bound DATA, not source authority.
//!
//! Coefficients bound own Op events, helper entries, iterator callbacks and
//! top-level regex invocations. They are not new work units or a closed `WorkLedger`. Actual
//! use must obtain this same canonical `Recipe` from the sealed body handoff and
//! bind the node cap to the existing caller context. Fixture caps are not
//! installed limits. An origin spelling alone is never a partition witness.
//! Ordinary primitive, cleanup, byte, frame and target obligations stay open.
//! Pattern/Option event rules are shared with the operation model; neither
//! consumer supplies an alternate completion or dependency-cost route.

use super::source_refusal;
use crate::schema_validation::{
    operations::{
        self, Primitive,
        model::{
            Action, Arm, Atom, Binding, Comparison, Decisions, Function, IterationBound, Kind, Op,
            Origin, Pattern, Recipe, Site, StopRule, Ty, choice_decisions,
        },
    },
    storage::{FieldInitializer, factory_initializers_data, owner_schedule_data},
};
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::iter::once;
use std::slice::from_ref;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct NodeCapData {
    nodes: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct SourceBoundCoeff {
    constant: u64,
    nodes: u64,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum SourceRequirement {
    CanonicalRecipe,
    BorrowedInputTree,
    FormalActualBindings,
    IteratorMemberProtocol,
    CallerNodeCap,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CallBound {
    site: Site,
    target: usize,
    formal_ordinal: usize,
    formal: Binding,
    actual: Binding,
    per_attempt: SourceBoundCoeff,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct SourceBounds {
    roots: Vec<usize>,
    cap: NodeCapData,
    attempts: u64,
    helper_calls: Vec<CallBound>,
    iterator_callbacks_per_attempt: SourceBoundCoeff,
    required_sources: BTreeSet<SourceRequirement>,
}

// Supplied invocation ceilings, not an actual caller-population witness.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CoupledPopulation {
    pub factories: u64,
    pub validations: u64,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum CoupledDuty {
    CallerPopulations,
    SourceBinding,
    ValidationTraversal,
    SearchMultiplicity,
    PrimitiveSourceCalls,
    OrdinaryWork,
    OrdinaryCleanup,
    PartialConstructionCleanup,
}

#[derive(Debug, Eq, PartialEq)]
struct ConstantHelperBound {
    site: Site,
    target: usize,
    upper: u64,
}

#[derive(Debug, Eq, PartialEq)]
struct OptionalCallbackBound {
    site: Site,
    minimum: u64,
    maximum: u64,
}

#[derive(Debug, Eq, PartialEq)]
struct ProgramFactoryBound {
    field: String,
    program: String,
    initializer_probe: Site,
    constructor: Site,
    completed_siblings: Vec<String>,
    initializer_checks_upper: u64,
    constructor_calls_upper: u64,
}

#[derive(Debug, Eq, PartialEq)]
struct ConstantFactoryBounds {
    root: usize,
    entries_upper: u64,
    helpers: Vec<ConstantHelperBound>,
    wrapper_map: OptionalCallbackBound,
    // These are initializer probes, not all Lazy/Option helper work and not
    // immutable regex reconstructions. Field as_ref setup remains a duty.
    initializer_checks_upper: u64,
    programs: Vec<ProgramFactoryBound>,
    completed_prefixes: Vec<Vec<String>>,
}

/// Narrow factory/entry DATA only, never success for the whole input Recipe.
/// Both original roots and initialization requirements must remain present.
/// A missing input projection is not a zero traversal, search or helper cost.
#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CoupledFactoryBounds {
    roots: Vec<usize>,
    initialization: BTreeMap<String, Vec<String>>,
    population: CoupledPopulation,
    node_cap: u64,
    root_entries_upper: u64,
    validation_root: usize,
    factory: ConstantFactoryBounds,
    input_partition: Option<SourceBounds>,
    required: BTreeSet<CoupledDuty>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct SitePopulationBound {
    site: Site,
    per_validation: SourceBoundCoeff,
    per_validation_upper: u64,
    invocations_upper: u64,
}

// Erased wrappers can share a source Site. These Recipe-local operation roles
// distinguish them; they do not grant a dependency premise or numeric cost.
// For-next populations include advances/None. Protocol setup, callbacks and
// cleanup still need their own coverage; these are not closed work bounds.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
enum BoundaryRole {
    Direct(Primitive, String),
    Callback(Primitive, String),
    Iteration(Primitive, String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct BoundarySiteBound {
    role: BoundaryRole,
    population: SitePopulationBound,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub(in crate::schema_validation) enum IteratorCollection {
    Array,
    Map,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct IteratorSiteBound {
    site: Site,
    callee: String,
    collection: IteratorCollection,
    traversals: SitePopulationBound,
    successful_advances: SitePopulationBound,
}

impl IteratorSiteBound {
    pub(in crate::schema_validation) fn effect_input(&self) -> (IteratorCollection, u64, u64) {
        (
            self.collection,
            self.traversals.invocations_upper,
            self.successful_advances.invocations_upper,
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct JsonLookupSiteBound {
    site: Site,
    query_bytes: u64,
    population: SitePopulationBound,
}

impl JsonLookupSiteBound {
    pub(in crate::schema_validation) fn effect_input(&self) -> (u64, u64) {
        (self.query_bytes, self.population.invocations_upper)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum NumericHelper {
    Compare,
    Draft4Integer,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct NumericSiteBound {
    site: Site,
    helper: NumericHelper,
    population: SitePopulationBound,
}

impl NumericSiteBound {
    pub(in crate::schema_validation) fn effect_input(&self) -> (NumericHelper, u64) {
        (self.helper, self.population.invocations_upper)
    }
}

// One source boundary can own several distinct literal comparisons.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::schema_validation) enum StringHelper {
    BorrowedView,
    LiteralComparison { bytes: u64 },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct StringSiteBound {
    site: Site,
    helpers: Vec<StringHelper>,
    population: SitePopulationBound,
}

impl StringSiteBound {
    pub(in crate::schema_validation) fn effect_input(&self) -> (&[StringHelper], u64) {
        (&self.helpers, self.population.invocations_upper)
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::schema_validation) enum AccessorHelper {
    Fixed,
    OptionShell,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum AccessorPopulation {
    Validation(SitePopulationBound),
    Factory(u64),
}

// Keep the complete role-qualified source row; a spelling alone is not A1.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct AccessorSiteBound {
    profile: BoundaryProfile,
    helper: AccessorHelper,
    population: AccessorPopulation,
}

impl AccessorSiteBound {
    pub(in crate::schema_validation) fn effect_input(&self) -> (AccessorHelper, u64) {
        let calls = match &self.population {
            AccessorPopulation::Validation(population) => population.invocations_upper,
            AccessorPopulation::Factory(calls) => *calls,
        };
        (self.helper, calls)
    }
}

// Original Recipe metadata only, not a dependency cost or source authority.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub(in crate::schema_validation) struct BoundaryProfile {
    source_function: String,
    site: Site,
    role: BoundaryRole,
    receiver: Option<Binding>,
    arguments: Vec<(Binding, Option<Atom>)>,
    parameters: Vec<Binding>,
    result: Binding,
    iteration_collection: Option<Ty>,
    string_patterns: Vec<(Pattern, bool)>,
    // Lexical free-place uses, not compiler capture fields, modes or layouts.
    // Repeated uses retain their distinct source sites. None is not an empty closure.
    callback_uses: Option<Vec<(Site, Binding)>>,
}

// Metadata from the existing closed generated Recipe, not a dependency-cost
// certificate. Private construction keeps zeros behind the complete census.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct GeneratedStructuralAbsence {
    functions: BTreeSet<usize>,
    primitives: BTreeSet<(Site, Primitive)>,
    equality_visits: u64,
    uniqueness_visits: u64,
}

impl GeneratedStructuralAbsence {
    // Equality and uniqueness only. Property examinations and every other
    // helper/library unit remain unproved by this generated-source absence.
    pub(in crate::schema_validation) const fn effect_input(&self) -> (u64, u64) {
        (self.equality_visits, self.uniqueness_visits)
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum PropertySourceRequirement {
    CanonicalClosedRecipe,
    OriginalSourceWindow,
    BorrowedInputAndNodeCap,
    CallerFactoryValidationPopulations,
    ApprovedBoundaryRows,
    OwnedCacheTransferAndRelease,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum PropertyNonJson {
    Readiness,
    CacheConstruction,
    RegexInput,
    RegexHalfSearch,
    UuidBytes,
    HostnameBytes,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum PropertyMemberCoverage {
    ObjectMembers { successful_advances_upper: u64 },
    ArrayItems,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum PropertyCoveredBy {
    Accessor(AccessorHelper),
    StringRoute,
    Iterator {
        driver: Site,
        traversals_upper: u64,
        successful_advances_upper: u64,
        members: PropertyMemberCoverage,
    },
    // Each object-member examination belongs to this exact J1 map-event owner.
    // These are its real retained inputs, not another copy of its effect price.
    Lookup {
        nodes_cap: u64,
        query_bytes: u64,
        invocations_upper: u64,
    },
    Numeric(NumericHelper),
    OwnedFactoryTransfer,
    NonJson(PropertyNonJson),
    Unresolved,
}

// Every row retains the exact source receiver/argument/result lineage.
// These are covered-by REQUIREMENTS for the existing approved-row joins;
// unresolved and not-yet-applied helper work is never assigned a zero.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct PropertyBoundaryCoverage {
    profile: BoundaryProfile,
    covered_by: PropertyCoveredBy,
}

impl PropertyBoundaryCoverage {
    pub(in crate::schema_validation) fn source_profile(&self) -> &BoundaryProfile {
        &self.profile
    }

    pub(in crate::schema_validation) const fn covered_by(&self) -> &PropertyCoveredBy {
        &self.covered_by
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct PropertySourceBound {
    population: CoupledPopulation,
    node_cap: u64,
    source_requirements: BTreeSet<PropertySourceRequirement>,
    boundary_roles: BTreeSet<BoundaryKey>,
    absence: GeneratedStructuralAbsence,
    factory: (u64, u64),
    validation: (u64, u64),
    own_upper: u64,
    mapping: Vec<PropertyRuleEvent>,
    frontier: Vec<PropertyBoundaryCoverage>,
}

impl PropertySourceBound {
    // Conditional on the retained source requirements and each existing approved-row
    // applicability join. No helper price or completed Work ledger is created.
    pub(in crate::schema_validation) fn property_visits_upper(
        &self,
    ) -> Result<u64, CoupledRefusal> {
        property_check_retained_scope(self)?;
        let mut iterators = BTreeMap::new();
        let mut lookups = Vec::new();
        for row in &self.frontier {
            match row.covered_by() {
                PropertyCoveredBy::Iterator { .. } => {
                    property_reconcile_iterator(row, &mut iterators)?;
                }
                PropertyCoveredBy::Lookup {
                    nodes_cap,
                    query_bytes,
                    invocations_upper,
                } => {
                    if *nodes_cap != self.node_cap
                        || json_lookup_query_bytes(&row.profile)? != *query_bytes
                    {
                        return Err(CoupledRefusal::BoundaryCoverage);
                    }
                    lookups.push((*nodes_cap, *invocations_upper));
                }
                PropertyCoveredBy::Accessor(_)
                | PropertyCoveredBy::StringRoute
                | PropertyCoveredBy::Numeric(_)
                | PropertyCoveredBy::OwnedFactoryTransfer
                | PropertyCoveredBy::NonJson(_) => property_require_non_member(row)?,
                PropertyCoveredBy::Unresolved => return Err(CoupledRefusal::BoundaryCoverage),
            }
        }
        let mut total = self.own_upper;
        for (nodes, invocations) in lookups {
            // Allocation absence says nothing about readonly member examinations.
            let visits = operations::premises::j1_map_visits_upper(nodes, invocations)
                .ok_or(CoupledRefusal::Overflow)?;
            total = total.checked_add(visits).ok_or(CoupledRefusal::Overflow)?;
        }
        for (_, coverage) in iterators {
            let visits = property_iterator_members(&coverage)?;
            total = total.checked_add(visits).ok_or(CoupledRefusal::Overflow)?;
        }
        Ok(total)
    }

    // OWN source only, not the complete property_visits ledger component.
    pub(in crate::schema_validation) const fn own_rule_upper(&self) -> u64 {
        self.own_upper
    }

    pub(in crate::schema_validation) fn boundary_frontier(&self) -> &[PropertyBoundaryCoverage] {
        &self.frontier
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum GeneratedWorkRole {
    A1(AccessorHelper),
    R1(Vec<StringHelper>),
    I1 {
        driver: Site,
        collection: IteratorCollection,
        traversals: u64,
        successful_advances: u64,
        is_driver: bool,
    },
    J1 {
        query_bytes: u64,
    },
    N1(NumericHelper),
    Readiness,
    InputNew {
        lineage: Binding,
    },
    InputEarliest {
        lineage: Binding,
    },
    EngineSearch {
        input: Binding,
    },
    EngineConstruction,
    FactoryMap {
        inner: String,
        outer: String,
    },
    Format(PropertyNonJson),
}

// Exact original boundary plus its already-source-derived invocation ceiling.
#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct GeneratedBoundaryWorkInput {
    pub profile: BoundaryProfile,
    pub site: Site,
    pub role: GeneratedWorkRole,
    pub invocations_upper: u64,
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct GeneratedOwnWorkInput {
    pub root: usize,
    pub population: u64,
    pub rows: [(u64, u64); 3],
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct GeneratedEnvironmentWork {
    pub site: Site,
    pub uses: Vec<(Site, Binding)>,
    pub fields_upper: u64,
    pub creations_upper: u64,
    pub bodies_upper: u64,
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum GeneratedFactoryOwnerRole {
    Struct { fields: u64 },
    OptionInput { map: Site },
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct GeneratedFactoryOwner {
    pub site: Site,
    pub role: GeneratedFactoryOwnerRole,
}

// Disjoint original source-root slots; no anonymous helper/site population.
#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct GeneratedBodyWorkInputs {
    pub property: PropertySourceBound,
    pub own: [GeneratedOwnWorkInput; 2],
    pub absence: (u64, u64),
    pub environments: Vec<GeneratedEnvironmentWork>,
    pub factory_owners: Vec<GeneratedFactoryOwner>,
    pub boundaries: Vec<GeneratedBoundaryWorkInput>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PropertyRuleRole {
    EntryOrRegion,
    RuleApplication,
    RuleOperandOrResult,
    ScalarRule,
    RuleSelection,
    PatternAlternatives,
    GuardDecision,
    ShortCircuitDecisions,
    MemberDriver,
    OptionDispatch,
    OwnerOrOutcome,
    OptionalExit,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PropertyOwnCounter {
    Source,
    Control,
}

// A slot may be unused; this does not redefine every Op as a property exam.
// Source-site coverage DATA only. Static row counts do not price execution;
// the retained OwnOccurrences polynomials supply all dynamic multiplicities.
#[derive(Clone, Debug, Eq, PartialEq)]
struct PropertyRuleEvent {
    site: Site,
    role: PropertyRuleRole,
    counter: PropertyOwnCounter,
    events_at_one_reach: usize,
}

// Only our executable-node, decision and scalar-test contributions. These do
// not price opaque bodies or make any other WorkLedger component zero.
#[derive(Debug, Eq, PartialEq)]
struct OwnSourceBounds {
    source_visits: SourceBoundCoeff,
    control_visits: SourceBoundCoeff,
    scalar_comparisons: SourceBoundCoeff,
}

impl OwnSourceBounds {
    fn coefficients(&self) -> [SourceBoundCoeff; 3] {
        [
            self.source_visits,
            self.control_visits,
            self.scalar_comparisons,
        ]
    }

    fn checked(
        &self,
        cap: NodeCapData,
        invocations: u64,
    ) -> Result<[(u64, u64); 3], CoupledRefusal> {
        let mut result = [(0, 0); 3];
        for (row, coefficient) in result.iter_mut().zip(self.coefficients()) {
            let each =
                checked_bound(coefficient, cap).map_err(|_error| CoupledRefusal::Overflow)?;
            let total = each
                .checked_mul(invocations)
                .ok_or(CoupledRefusal::Overflow)?;
            *row = (each, total);
        }
        Ok(result)
    }
}

#[derive(Debug, Eq, PartialEq)]
struct ProgramSearchBound {
    program: String,
    field: String,
    sites: Vec<SitePopulationBound>,
    per_validation_upper: u64,
    invocations_upper: u64,
}

// Invocation DATA only: haystack bytes and engine work remain separate duties.
#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CoupledSearchBounds {
    input: CoupledFactoryBounds,
    programs: Vec<ProgramSearchBound>,
    boundary_sites: Vec<BoundarySiteBound>,
    iterator_sites: Vec<IteratorSiteBound>,
    own_source: Result<OwnSourceBounds, Refusal>,
    per_validation_upper: u64,
    invocations_upper: u64,
}

impl CoupledSearchBounds {
    pub(in crate::schema_validation) fn roots(&self) -> &[usize] {
        &self.input.roots
    }

    pub(in crate::schema_validation) fn node_cap(&self) -> u64 {
        self.input.node_cap
    }

    pub(in crate::schema_validation) fn population(&self) -> CoupledPopulation {
        self.input.population
    }

    pub(in crate::schema_validation) fn factory_wrapper_map_site(&self) -> &Site {
        &self.input.factory.wrapper_map.site
    }

    pub(in crate::schema_validation) fn check_own_source_populations(
        &self,
    ) -> Result<(), CoupledRefusal> {
        self.checked_own_source_populations().map(|_| ())
    }

    fn checked_own_source_populations(&self) -> Result<[(u64, u64); 3], CoupledRefusal> {
        let own_source = match &self.own_source {
            Ok(value) => value,
            Err(Refusal::Overflow) => return Err(CoupledRefusal::Overflow),
            Err(_) => return Err(CoupledRefusal::OwnSourceCoverage),
        };
        let totals = own_source.checked(
            NodeCapData {
                nodes: self.input.node_cap,
            },
            self.input.population.validations,
        )?;
        if own_source.source_visits.constant == 0 && own_source.source_visits.nodes == 0 {
            return Err(CoupledRefusal::OwnSourceCoverage);
        }
        Ok(totals)
    }

    // S, C, P pairs: (per-factory bound, all-F total). This is own executable
    // source only. External helper bodies, payload movement and retirement remain with
    // their existing owners; other WorkLedger units are not assigned zero.
    pub(in crate::schema_validation) fn factory_own_source_work(
        &self,
        recipe: &Recipe,
    ) -> Result<[(u64, u64); 3], CoupledRefusal> {
        self.factory_boundary_profiles(recipe)?;
        let own = factory_own_source_bounds(recipe, &self.input).map_err(|refusal| {
            if matches!(
                refusal,
                Refusal::Overflow
                    | Refusal::AtSource {
                        cause: operations::Refusal::Overflow,
                        ..
                    }
            ) {
                CoupledRefusal::Overflow
            } else {
                CoupledRefusal::OwnSourceCoverage
            }
        })?;
        if own
            .coefficients()
            .iter()
            .any(|coefficient| coefficient.nodes != 0)
            || own.source_visits.constant == 0
        {
            return Err(CoupledRefusal::OwnSourceCoverage);
        }
        own.checked(
            NodeCapData {
                nodes: self.input.node_cap,
            },
            self.input.population.factories,
        )
    }

    // Project only retained validation events, never factory or helper work.
    pub(in crate::schema_validation) fn validation_own_source_work(
        &self,
        recipe: &Recipe,
    ) -> Result<operations::WorkLedger, CoupledRefusal> {
        self.validation_boundary_profiles(recipe)?;
        let [(_, source), (_, control), (_, scalar)] = self.checked_own_source_populations()?;
        Ok(operations::WorkLedger::own_source(source, control, scalar))
    }

    // Check all reached generated functions, irrespective of F or V. The
    // enclosing source handoff still owns canonical identity and window closure.
    pub(in crate::schema_validation) fn generated_structural_absence(
        &self,
        recipe: &Recipe,
    ) -> Result<GeneratedStructuralAbsence, CoupledRefusal> {
        self.boundary_profiles(recipe)?;
        coupled_source_calls(recipe)?;
        let functions = closed_generated_functions(recipe, &self.input)?;
        let mut primitives = BTreeSet::new();
        for id in &functions {
            let function = recipe
                .functions
                .get(id)
                .ok_or(CoupledRefusal::BoundaryCoverage)?;
            operations::model::walk(&function.body, &mut |op| {
                if op.site.function != *id || op.site.lexical.is_empty() {
                    return Err(operations::Refusal::UnsupportedSource);
                }
                record_structural_absence(op, &mut primitives)
            })
            .map_err(|_error| CoupledRefusal::BoundaryCoverage)?;
        }
        Ok(GeneratedStructuralAbsence {
            functions,
            primitives,
            equality_visits: 0,
            uniqueness_visits: 0,
        })
    }

    pub(in crate::schema_validation) fn generated_work_inputs(
        &self,
        recipe: &Recipe,
    ) -> Result<GeneratedBodyWorkInputs, CoupledRefusal> {
        let property = self
            .property_source_bound(recipe)
            .inspect_err(|_error| source_refusal("generated_work_inputs/property", None))?;
        property.property_visits_upper()?;
        let factory_profiles = self
            .factory_boundary_profiles(recipe)
            .inspect_err(|_error| source_refusal("generated_work_inputs/factory_profiles", None))?;
        let mut strings = self
            .string_site_bounds(recipe)
            .inspect_err(|_error| source_refusal("generated_work_inputs/strings", None))?
            .into_iter();
        let mut boundaries = Vec::new();
        for row in property.boundary_frontier() {
            let in_factory = factory_profiles
                .iter()
                .filter(|profile| *profile == row.source_profile())
                .count();
            let invocations_upper = match in_factory {
                0 => {
                    self.matched_population(row.source_profile())?
                        .invocations_upper
                }
                1 => self.input.factory.entries_upper,
                _ => return Err(CoupledRefusal::BoundaryCoverage),
            };
            boundaries.push(GeneratedBoundaryWorkInput {
                profile: row.source_profile().clone(),
                site: row.source_profile().site.clone(),
                role: generated_work_role(row, invocations_upper, &mut strings)
                    .inspect_err(|_error| source_refusal("generated_work_inputs/role", None))?,
                invocations_upper,
            });
        }
        if strings.next().is_some() {
            return Err(CoupledRefusal::BoundaryCoverage);
        }
        let own = [
            GeneratedOwnWorkInput {
                root: self.input.validation_root,
                population: self.input.population.validations,
                rows: self
                    .checked_own_source_populations()
                    .inspect_err(|_error| {
                        source_refusal("generated_work_inputs/validation_own", None);
                    })?,
            },
            GeneratedOwnWorkInput {
                root: self.input.factory.root,
                population: self.input.population.factories,
                rows: self.factory_own_source_work(recipe).inspect_err(|_error| {
                    source_refusal("generated_work_inputs/factory_own", None);
                })?,
            },
        ];
        let absence = property.absence.effect_input();
        let environments = generated_environments(&boundaries)
            .inspect_err(|_error| source_refusal("generated_work_inputs/environments", None))?;
        let factory_owners = generated_factory_owners(recipe, &self.input, &factory_profiles)
            .inspect_err(|_error| source_refusal("generated_work_inputs/factory_owners", None))?;
        Ok(GeneratedBodyWorkInputs {
            property,
            own,
            absence,
            environments,
            factory_owners,
            boundaries,
        })
    }

    // Our rule applications enter a source node; implicit alternatives, guards
    // and short circuits enter retained control events. Borrowed member yielding
    // and lookup probes belong to the I1/J1 frontier, not another own event.
    // S+C is only an upper envelope: ordinary operand/owner events may be slack.
    // Static mapping-row counts never price execution or dependency work.
    pub(in crate::schema_validation) fn property_source_bound(
        &self,
        recipe: &Recipe,
    ) -> Result<PropertySourceBound, CoupledRefusal> {
        let absence = self.generated_structural_absence(recipe)?;
        let mapping = property_rule_mapping(recipe, &absence)?;
        let profiles = self.boundary_profiles(recipe)?;
        let frontier = self.property_source_frontier(recipe, profiles)?;
        // Applicability and closed source checks precede even F=V=0.
        let factory = property_checked_sum(
            self.factory_own_source_work(recipe)?,
            self.input.population.factories,
        )?;
        let validation = property_checked_sum(
            self.checked_own_source_populations()?,
            self.input.population.validations,
        )?;
        let own_upper = property_own_upper(factory, validation)?;
        let boundary_roles = frontier
            .iter()
            .map(|row| {
                (
                    row.profile.site.function,
                    row.profile.site.lexical.clone(),
                    row.profile.role.clone(),
                )
            })
            .collect();
        Ok(PropertySourceBound {
            population: self.input.population,
            node_cap: self.input.node_cap,
            source_requirements: property_scope_requirements(),
            boundary_roles,
            absence,
            factory,
            validation,
            own_upper,
            mapping,
            frontier,
        })
    }

    fn property_source_frontier(
        &self,
        recipe: &Recipe,
        profiles: Vec<BoundaryProfile>,
    ) -> Result<Vec<PropertyBoundaryCoverage>, CoupledRefusal> {
        let mut pending = BTreeMap::new();
        for row in self
            .accessor_site_bounds(recipe)?
            .into_iter()
            .chain(self.factory_accessor_site_bounds(recipe)?)
        {
            property_record_coverage(
                &mut pending,
                &row.profile,
                PropertyCoveredBy::Accessor(row.helper),
            )?;
        }
        let wrapper = profiles
            .iter()
            .find(|profile| {
                profile.site == self.input.factory.wrapper_map.site
                    && profile.role
                        == BoundaryRole::Callback(Primitive::ValueAccess, "Option::map".to_owned())
            })
            .ok_or(CoupledRefusal::BoundaryCoverage)?;
        property_record_coverage(
            &mut pending,
            wrapper,
            PropertyCoveredBy::OwnedFactoryTransfer,
        )?;
        self.property_direct_frontier(recipe, &profiles, &mut pending)?;
        for row in self.iterator_site_bounds(recipe)? {
            property_record_iterator(recipe, row, &mut pending)?;
        }
        property_finish_frontier(profiles, pending)
    }

    fn property_direct_frontier(
        &self,
        recipe: &Recipe,
        profiles: &[BoundaryProfile],
        pending: &mut BTreeMap<BoundaryKey, PropertyCoveredBy>,
    ) -> Result<(), CoupledRefusal> {
        property_record_direct(
            profiles,
            Primitive::StringAccess,
            self.string_site_bounds(recipe)?
                .into_iter()
                .map(|row| (row.site, PropertyCoveredBy::StringRoute))
                .collect(),
            pending,
        )?;
        property_record_direct(
            profiles,
            Primitive::MapAccess,
            self.json_lookup_site_bounds(recipe)?
                .into_iter()
                .map(|row| {
                    (
                        row.site,
                        PropertyCoveredBy::Lookup {
                            nodes_cap: self.input.node_cap,
                            query_bytes: row.query_bytes,
                            invocations_upper: row.population.invocations_upper,
                        },
                    )
                })
                .collect(),
            pending,
        )?;
        property_record_direct(
            profiles,
            Primitive::Numeric,
            self.numeric_site_bounds(recipe)?
                .into_iter()
                .map(|row| (row.site, PropertyCoveredBy::Numeric(row.helper)))
                .collect(),
            pending,
        )
    }

    pub(super) fn check_boundary_coverage(&self, recipe: &Recipe) -> Result<(), CoupledRefusal> {
        self.boundary_profiles(recipe).map(|_| ())
    }

    pub(in crate::schema_validation) fn boundary_profiles(
        &self,
        recipe: &Recipe,
    ) -> Result<Vec<BoundaryProfile>, CoupledRefusal> {
        let mut profiles = self.validation_boundary_profiles(recipe)?;
        profiles.extend(self.factory_boundary_profiles(recipe)?);
        Ok(profiles)
    }

    pub(in crate::schema_validation) fn factory_boundary_profiles(
        &self,
        recipe: &Recipe,
    ) -> Result<Vec<BoundaryProfile>, CoupledRefusal> {
        if self.input.roots != recipe.roots || self.input.initialization != recipe.initialization {
            return Err(CoupledRefusal::BoundaryCoverage);
        }
        factory_boundary_inventory(recipe, &self.input)
    }

    pub(in crate::schema_validation) fn json_lookup_site_bounds(
        &self,
        recipe: &Recipe,
    ) -> Result<Vec<JsonLookupSiteBound>, CoupledRefusal> {
        let profiles = self.validation_boundary_profiles(recipe)?;
        let mut lookups = Vec::new();
        for profile in profiles {
            if !matches!(&profile.role, BoundaryRole::Direct(Primitive::MapAccess, _)) {
                continue;
            }
            let query_bytes = json_lookup_query_bytes(&profile)?;
            let population = self.matched_population(&profile)?;
            lookups.push(JsonLookupSiteBound {
                site: profile.site,
                query_bytes,
                population,
            });
        }
        Ok(lookups)
    }

    pub(in crate::schema_validation) fn numeric_site_bounds(
        &self,
        recipe: &Recipe,
    ) -> Result<Vec<NumericSiteBound>, CoupledRefusal> {
        let profiles = self.validation_boundary_profiles(recipe)?;
        let mut numerics = Vec::new();
        for profile in profiles {
            if !matches!(&profile.role, BoundaryRole::Direct(Primitive::Numeric, _)) {
                continue;
            }
            let helper = numeric_helper(&profile)?;
            let population = self.matched_population(&profile)?;
            numerics.push(NumericSiteBound {
                site: profile.site,
                helper,
                population,
            });
        }
        Ok(numerics)
    }

    pub(in crate::schema_validation) fn string_site_bounds(
        &self,
        recipe: &Recipe,
    ) -> Result<Vec<StringSiteBound>, CoupledRefusal> {
        let profiles = self.validation_boundary_profiles(recipe)?;
        let mut strings = Vec::new();
        for profile in profiles {
            if !matches!(
                &profile.role,
                BoundaryRole::Direct(Primitive::StringAccess, _)
            ) {
                continue;
            }
            let helpers = string_helpers(&profile)?;
            let population = self.matched_population(&profile)?;
            strings.push(StringSiteBound {
                site: profile.site,
                helpers,
                population,
            });
        }
        Ok(strings)
    }

    pub(in crate::schema_validation) fn accessor_site_bounds(
        &self,
        recipe: &Recipe,
    ) -> Result<Vec<AccessorSiteBound>, CoupledRefusal> {
        let profiles = self.validation_boundary_profiles(recipe)?;
        check_accessor_operations(recipe, &profiles, &self.programs)?;
        let mut accessors = Vec::new();
        for profile in profiles {
            if !is_accessor_role(&profile.role) {
                continue;
            }
            let helper = accessor_helper(&profile)?;
            let receiver = profile
                .receiver
                .as_ref()
                .ok_or(CoupledRefusal::BoundaryCoverage)?;
            if let Some(program) = accessor_option_program(receiver)?
                && !self
                    .input
                    .factory
                    .programs
                    .iter()
                    .any(|row| row.program == program)
            {
                return Err(CoupledRefusal::BoundaryCoverage);
            }
            let population = self.matched_population(&profile)?;
            accessors.push(AccessorSiteBound {
                profile,
                helper,
                population: AccessorPopulation::Validation(population),
            });
        }
        Ok(accessors)
    }

    pub(in crate::schema_validation) fn factory_accessor_site_bounds(
        &self,
        recipe: &Recipe,
    ) -> Result<Vec<AccessorSiteBound>, CoupledRefusal> {
        let profiles = self.factory_boundary_profiles(recipe)?;
        let mut accessors = Vec::new();
        let mut seen = BTreeSet::new();
        let mut transfer_seen = false;
        for profile in profiles {
            if !is_accessor_role(&profile.role) {
                continue;
            }
            if profile.site == self.input.factory.wrapper_map.site
                && profile.role
                    == BoundaryRole::Callback(Primitive::ValueAccess, "Option::map".to_owned())
            {
                // The factory inventory rechecks this owned transfer. It is not A1.
                if transfer_seen {
                    return Err(CoupledRefusal::BoundaryCoverage);
                }
                transfer_seen = true;
                continue;
            }
            let helper = accessor_helper(&profile)?;
            if helper != AccessorHelper::Fixed
                || profile.role
                    != BoundaryRole::Direct(
                        Primitive::ValueAccess,
                        "Option(Regex)::is_some".to_owned(),
                    )
            {
                return Err(CoupledRefusal::BoundaryCoverage);
            }
            let receiver = profile
                .receiver
                .as_ref()
                .ok_or(CoupledRefusal::BoundaryCoverage)?;
            let Some(program) = accessor_option_program(receiver)? else {
                return Err(CoupledRefusal::BoundaryCoverage);
            };
            let matched = self
                .input
                .factory
                .programs
                .iter()
                .find(|row| {
                    row.program == program
                        && row.initializer_probe == coupled_child(&profile.site, 0)
                })
                .ok_or(CoupledRefusal::BoundaryCoverage)?;
            if !seen.insert(matched.program.clone()) {
                return Err(CoupledRefusal::BoundaryCoverage);
            }
            accessors.push(AccessorSiteBound {
                profile,
                helper,
                population: AccessorPopulation::Factory(matched.initializer_checks_upper),
            });
        }
        if !transfer_seen || seen.len() != self.input.factory.programs.len() {
            return Err(CoupledRefusal::BoundaryCoverage);
        }
        Ok(accessors)
    }

    fn matched_population(
        &self,
        profile: &BoundaryProfile,
    ) -> Result<SitePopulationBound, CoupledRefusal> {
        let mut populations = self
            .boundary_sites
            .iter()
            .filter(|row| row.role == profile.role && row.population.site == profile.site);
        let population = &populations
            .next()
            .ok_or(CoupledRefusal::BoundaryCoverage)?
            .population;
        if populations.next().is_some()
            || !population_matches(
                population,
                self.input.node_cap,
                self.input.population.validations,
            )?
        {
            return Err(CoupledRefusal::BoundaryCoverage);
        }
        Ok(population.clone())
    }

    pub(in crate::schema_validation) fn validation_boundary_profiles(
        &self,
        recipe: &Recipe,
    ) -> Result<Vec<BoundaryProfile>, CoupledRefusal> {
        let input = self
            .input
            .input_partition
            .as_ref()
            .ok_or(CoupledRefusal::BoundaryCoverage)?;
        if self.input.roots != recipe.roots
            || self.input.initialization != recipe.initialization
            || input.roots.as_slice() != from_ref(&self.input.validation_root)
            || input.cap.nodes != self.input.node_cap
            || input.attempts != self.input.population.validations
        {
            return Err(CoupledRefusal::BoundaryCoverage);
        }
        boundary_inventory(recipe, input, &self.boundary_sites)
    }

    // Iterator site identities/types are checked against the canonical Recipe
    // census; populations retain this analysis's cap and attempt arithmetic.
    pub(in crate::schema_validation) fn iterator_site_bounds(
        &self,
        recipe: &Recipe,
    ) -> Result<&[IteratorSiteBound], CoupledRefusal> {
        let profiles = self.validation_boundary_profiles(recipe)?;
        let actual = profiles
            .iter()
            .filter(|profile| matches!(&profile.role, BoundaryRole::Iteration(_, _)))
            .collect::<Vec<_>>();
        if actual.len() != self.iterator_sites.len() {
            return Err(CoupledRefusal::BoundaryCoverage);
        }
        let mut seen = BTreeSet::new();
        for row in &self.iterator_sites {
            if !seen.insert((row.site.function, row.site.lexical.clone())) {
                return Err(CoupledRefusal::BoundaryCoverage);
            }
            let profile = actual
                .iter()
                .find(|profile| profile.site == row.site)
                .ok_or(CoupledRefusal::BoundaryCoverage)?;
            let expected_collection = match row.collection {
                IteratorCollection::Array => Ty::Array,
                IteratorCollection::Map => Ty::Map,
            };
            if profile.role
                != BoundaryRole::Iteration(Primitive::IteratorProtocol, row.callee.clone())
                || profile.iteration_collection.as_ref() != Some(&expected_collection)
                || row.traversals.site != row.site
                || row.successful_advances.site != row.site
                || !population_matches(
                    &row.traversals,
                    self.input.node_cap,
                    self.input.population.validations,
                )?
                || !population_matches(
                    &row.successful_advances,
                    self.input.node_cap,
                    self.input.population.validations,
                )?
            {
                return Err(CoupledRefusal::BoundaryCoverage);
            }
        }
        Ok(&self.iterator_sites)
    }

    // Preserve factory order and the independently bounded F and V populations.
    pub(in crate::schema_validation) fn program_populations(
        &self,
    ) -> Result<Vec<(&str, u64, u64)>, CoupledRefusal> {
        if self.input.factory.programs.len() != self.programs.len() {
            return Err(CoupledRefusal::OwnerBinding);
        }
        self.input
            .factory
            .programs
            .iter()
            .zip(&self.programs)
            .map(|(factory, search)| {
                if factory.program != search.program || factory.field != search.field {
                    return Err(CoupledRefusal::OwnerBinding);
                }
                Ok((
                    factory.program.as_str(),
                    factory.constructor_calls_upper,
                    search.invocations_upper,
                ))
            })
            .collect()
    }

    pub(in crate::schema_validation) fn hostname_populations(
        &self,
        recipe: &Recipe,
    ) -> Result<(u64, u64), CoupledRefusal> {
        self.check_boundary_coverage(recipe)?;
        let per_validation = self
            .boundary_sites
            .iter()
            .filter(|row| is_hostname_format_role(&row.role))
            .try_fold(0_u64, |total, row| {
                total
                    .checked_add(row.population.per_validation_upper)
                    .ok_or(CoupledRefusal::Overflow)
            })?;
        let total = per_validation
            .checked_mul(self.input.population.validations)
            .ok_or(CoupledRefusal::Overflow)?;
        Ok((per_validation, total))
    }
}

fn is_accessor_role(role: &BoundaryRole) -> bool {
    matches!(
        role,
        BoundaryRole::Direct(Primitive::ValueAccess, _)
            | BoundaryRole::Callback(Primitive::ValueAccess, _)
            | BoundaryRole::Iteration(Primitive::ValueAccess, _)
    )
}

// Join the existing inventory to its original operations, without re-deriving
// reachability or populations. Erased wrappers remain distinguished by role.
fn check_accessor_operations(
    recipe: &Recipe,
    profiles: &[BoundaryProfile],
    searches: &[ProgramSearchBound],
) -> Result<(), CoupledRefusal> {
    let mut pending = BTreeMap::new();
    for profile in profiles.iter().filter(|row| is_accessor_role(&row.role)) {
        let key = (
            profile.site.function,
            profile.site.lexical.clone(),
            profile.role.clone(),
        );
        if pending.insert(key, profile).is_some() {
            return Err(CoupledRefusal::BoundaryCoverage);
        }
    }
    let functions = pending
        .keys()
        .map(|(function, _, _)| *function)
        .collect::<BTreeSet<_>>();
    for id in functions {
        let function = recipe
            .functions
            .get(&id)
            .ok_or(CoupledRefusal::BoundaryCoverage)?;
        operations::model::walk(&function.body, &mut |op| {
            let role = match &op.kind {
                Kind::Primitive {
                    lemma: Primitive::ValueAccess,
                    callee,
                    ..
                } => BoundaryRole::Direct(Primitive::ValueAccess, callee.clone()),
                Kind::Callback {
                    protocol: Primitive::ValueAccess,
                    callee,
                    ..
                } => BoundaryRole::Callback(Primitive::ValueAccess, callee.clone()),
                Kind::Iterate {
                    protocol: Primitive::ValueAccess,
                    callee,
                    ..
                } => BoundaryRole::Iteration(Primitive::ValueAccess, callee.clone()),
                Kind::Value(_)
                | Kind::Scope { .. }
                | Kind::Bind { .. }
                | Kind::Evaluate(..)
                | Kind::ScalarTest(..)
                | Kind::Choice { .. }
                | Kind::ShortCircuit(..)
                | Kind::Call { .. }
                | Kind::Service(_)
                | Kind::Construct { .. }
                | Kind::Exit(..)
                | Kind::Primitive { .. }
                | Kind::Callback { .. }
                | Kind::Iterate { .. } => return Ok(()),
            };
            let key = (op.site.function, op.site.lexical.clone(), role);
            let profile = pending
                .remove(&key)
                .ok_or(operations::Refusal::UnsupportedSource)?;
            if profile.source_function != function.identity || profile.result != op.value {
                return Err(operations::Refusal::UnsupportedSource);
            }
            accessor_operation_bindings(op, searches)
                .map_err(|_error| operations::Refusal::UnsupportedSource)
        })
        .map_err(|_error| CoupledRefusal::BoundaryCoverage)?;
    }
    if !pending.is_empty() {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    Ok(())
}

fn accessor_operation_bindings(
    op: &Op,
    searches: &[ProgramSearchBound],
) -> Result<(), CoupledRefusal> {
    match &op.kind {
        Kind::Primitive {
            receiver: Some(receiver),
            arguments,
            source_calls,
            ..
        } => {
            let [argument] = arguments.as_slice() else {
                return Err(CoupledRefusal::BoundaryCoverage);
            };
            if !source_calls.is_empty()
                || argument.value != *receiver
                || !expression_site(&argument.site, &coupled_child(&op.site, 0))
            {
                return Err(CoupledRefusal::BoundaryCoverage);
            }
            if matches!(&receiver.ty, Ty::Option(_)) {
                accessor_option_source(argument, searches)?;
            }
            Ok(())
        }
        Kind::Callback {
            receiver,
            evaluation,
            body,
            ..
        } => {
            if *receiver != evaluation.value
                || body.value.ty != Ty::Bool
                || body.value.borrowed
                || !expression_site(&evaluation.site, &coupled_child(&op.site, 0))
                || !expression_site(&body.site, &coupled_child(&op.site, 1))
            {
                return Err(CoupledRefusal::BoundaryCoverage);
            }
            accessor_readiness_view(evaluation)
        }
        Kind::Value(_)
        | Kind::Scope { .. }
        | Kind::Bind { .. }
        | Kind::Evaluate(..)
        | Kind::ScalarTest(..)
        | Kind::Choice { .. }
        | Kind::ShortCircuit(..)
        | Kind::Call { .. }
        | Kind::Service(_)
        | Kind::Construct { .. }
        | Kind::Exit(..)
        | Kind::Primitive { .. }
        | Kind::Iterate { .. } => Err(CoupledRefusal::BoundaryCoverage),
    }
}

// Check only the readiness result's borrowed interface; H remains separate.
fn accessor_readiness_view(op: &Op) -> Result<(), CoupledRefusal> {
    let Kind::Primitive {
        lemma: Primitive::Readiness,
        callee,
        receiver: Some(storage),
        arguments,
        source_calls,
    } = &op.kind
    else {
        return Err(CoupledRefusal::BoundaryCoverage);
    };
    let (Ty::LazyRegex(program), [argument]) = (&storage.ty, arguments.as_slice()) else {
        return Err(CoupledRefusal::BoundaryCoverage);
    };
    let expected_storage = Binding {
        ty: Ty::LazyRegex(program.clone()),
        place: program.clone(),
        borrowed: true,
        origin: Origin::Static(program.clone()),
        declaration: None,
    };
    let expected_view = Binding {
        ty: Ty::Option(Box::new(Ty::Regex)),
        ..expected_storage.clone()
    };
    if !source_calls.is_empty()
        || callee != &format!("{:?}::as_ref", storage.ty)
        || *storage != expected_storage
        || argument.value != expected_storage
        || !matches!(&argument.kind, Kind::Value(Atom::Place))
        || !expression_site(&argument.site, &coupled_child(&op.site, 0))
        || op.value != expected_view
    {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    Ok(())
}

fn accessor_option_source(op: &Op, searches: &[ProgramSearchBound]) -> Result<(), CoupledRefusal> {
    let Kind::Primitive {
        lemma,
        callee,
        receiver,
        source_calls,
        ..
    } = &op.kind
    else {
        return Err(CoupledRefusal::BoundaryCoverage);
    };
    if !source_calls.is_empty() {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    if *lemma == Primitive::Readiness {
        return accessor_readiness_view(op);
    }
    if *lemma == Primitive::ValueAccess
        && matches!(
            callee.as_str(),
            "Option(Scalar)::as_ref" | "Option(Regex)::as_ref"
        )
        && op.value.borrowed
    {
        // The same inventory independently checks this inner A1 operation.
        return Ok(());
    }
    let Some(option_receiver) = receiver else {
        return Err(CoupledRefusal::BoundaryCoverage);
    };
    let Some(program) = accessor_option_program(&op.value)? else {
        return Err(CoupledRefusal::BoundaryCoverage);
    };
    let expected = Binding {
        ty: Ty::Option(Box::new(Ty::Scalar)),
        place: option_receiver.place.clone(),
        borrowed: false,
        origin: option_receiver.origin.clone(),
        declaration: None,
    };
    if *lemma != Primitive::RegexSearch
        || callee != "Regex::search_half_with"
        || option_receiver.ty != Ty::Regex
        || !option_receiver.borrowed
        || op.value != expected
        || !searches
            .iter()
            .any(|row| row.program == program && row.sites.iter().any(|site| site.site == op.site))
    {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    Ok(())
}

fn accessor_helper(profile: &BoundaryProfile) -> Result<AccessorHelper, CoupledRefusal> {
    let Some(receiver) = &profile.receiver else {
        return Err(CoupledRefusal::BoundaryCoverage);
    };
    if profile.source_function.is_empty()
        || profile.site.lexical.is_empty()
        || profile.iteration_collection.is_some()
        || !profile.string_patterns.is_empty()
    {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    match &profile.role {
        BoundaryRole::Direct(Primitive::ValueAccess, callee) => {
            accessor_fixed_profile(profile, receiver, callee)?;
            Ok(AccessorHelper::Fixed)
        }
        BoundaryRole::Callback(Primitive::ValueAccess, callee)
            if callee == "Option::is_some_and" =>
        {
            accessor_callback_profile(profile, receiver)?;
            Ok(AccessorHelper::OptionShell)
        }
        BoundaryRole::Direct(_, _)
        | BoundaryRole::Callback(_, _)
        | BoundaryRole::Iteration(_, _) => Err(CoupledRefusal::BoundaryCoverage),
    }
}

fn accessor_fixed_profile(
    profile: &BoundaryProfile,
    receiver: &Binding,
    callee: &str,
) -> Result<(), CoupledRefusal> {
    let [(argument, None)] = profile.arguments.as_slice() else {
        return Err(CoupledRefusal::BoundaryCoverage);
    };
    if argument != receiver || !profile.parameters.is_empty() || profile.callback_uses.is_some() {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    if matches!(&receiver.ty, Ty::Option(_)) && accessor_option_program(receiver)?.is_none() {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    let (ty, borrowed) = accessor_fixed_result(receiver, callee)?;
    let expected = Binding {
        ty,
        place: receiver.place.clone(),
        borrowed,
        origin: receiver.origin.clone(),
        declaration: None,
    };
    if profile.result != expected {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    Ok(())
}

fn accessor_fixed_result(receiver: &Binding, callee: &str) -> Result<(Ty, bool), CoupledRefusal> {
    match (&receiver.ty, callee) {
        (
            Ty::Value,
            "Value::is_string" | "Value::is_number" | "Value::is_boolean" | "Value::is_null"
            | "Value::is_array" | "Value::is_object",
        )
        | (Ty::String, "String::is_empty")
        | (Ty::Array, "Array::is_empty")
        | (Ty::Map, "Map::is_empty")
            if receiver.borrowed =>
        {
            Ok((Ty::Bool, false))
        }
        (Ty::String, "String::len") | (Ty::Array, "Array::len") | (Ty::Map, "Map::len")
            if receiver.borrowed =>
        {
            Ok((Ty::Scalar, false))
        }
        (Ty::Option(inner), "Option(Scalar)::is_some") if inner.as_ref() == &Ty::Scalar => {
            Ok((Ty::Bool, false))
        }
        (Ty::Option(inner), "Option(Regex)::is_some") if inner.as_ref() == &Ty::Regex => {
            Ok((Ty::Bool, false))
        }
        (Ty::Option(inner), "Option(Scalar)::as_ref") if inner.as_ref() == &Ty::Scalar => {
            Ok((receiver.ty.clone(), true))
        }
        (Ty::Option(inner), "Option(Regex)::as_ref") if inner.as_ref() == &Ty::Regex => {
            Ok((receiver.ty.clone(), true))
        }
        (
            Ty::Value
            | Ty::String
            | Ty::Number
            | Ty::Bool
            | Ty::Scalar
            | Ty::Map
            | Ty::Array
            | Ty::Regex
            | Ty::Input
            | Ty::Cache(_)
            | Ty::LazyRegex(_)
            | Ty::Option(_)
            | Ty::Iterator(_)
            | Ty::Tuple(_)
            | Ty::Callback(_)
            | Ty::Named(_)
            | Ty::Unit,
            _,
        ) => Err(CoupledRefusal::BoundaryCoverage),
    }
}

// Only the current borrowed Regex and search-result Option representations.
// This is provenance/type DATA, not a readiness or payload-transfer effect.
fn accessor_option_program(receiver: &Binding) -> Result<Option<&str>, CoupledRefusal> {
    let Ty::Option(inner) = &receiver.ty else {
        return Ok(None);
    };
    if receiver.place.is_empty() || receiver.declaration.is_some() {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    match inner.as_ref() {
        Ty::Regex => {
            let Origin::Static(program) = &receiver.origin else {
                return Err(CoupledRefusal::BoundaryCoverage);
            };
            if !receiver.borrowed || receiver.place != *program {
                return Err(CoupledRefusal::BoundaryCoverage);
            }
            Ok(Some(program))
        }
        Ty::Scalar => {
            let Origin::Projection { base, member } = &receiver.origin else {
                return Err(CoupledRefusal::BoundaryCoverage);
            };
            let Origin::Static(program) = base.as_ref() else {
                return Err(CoupledRefusal::BoundaryCoverage);
            };
            if member != "Some" {
                return Err(CoupledRefusal::BoundaryCoverage);
            }
            Ok(Some(program))
        }
        Ty::Value
        | Ty::String
        | Ty::Number
        | Ty::Bool
        | Ty::Map
        | Ty::Array
        | Ty::Input
        | Ty::Cache(_)
        | Ty::LazyRegex(_)
        | Ty::Option(_)
        | Ty::Iterator(_)
        | Ty::Tuple(_)
        | Ty::Callback(_)
        | Ty::Named(_)
        | Ty::Unit => Err(CoupledRefusal::BoundaryCoverage),
    }
}

fn accessor_callback_profile(
    profile: &BoundaryProfile,
    receiver: &Binding,
) -> Result<(), CoupledRefusal> {
    let [parameter] = profile.parameters.as_slice() else {
        return Err(CoupledRefusal::BoundaryCoverage);
    };
    if receiver.ty != Ty::Option(Box::new(Ty::Regex))
        || !profile.arguments.is_empty()
        || profile.callback_uses.is_none()
        || parameter.place.is_empty()
        || accessor_option_program(receiver)?.is_none()
    {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    let scope = coupled_child(&profile.site, 1);
    let origin = Origin::Projection {
        base: Box::new(receiver.origin.clone()),
        member: "Some".to_owned(),
    };
    let expected_result = Binding {
        ty: Ty::Bool,
        place: String::new(),
        borrowed: false,
        origin: Origin::Temporary(profile.site.clone()),
        declaration: None,
    };
    // The callback environment/body remain separate from this borrowed shell.
    if !member_matches(parameter, &Ty::Regex, &origin, &scope) || profile.result != expected_result
    {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    Ok(())
}

fn string_helpers(profile: &BoundaryProfile) -> Result<Vec<StringHelper>, CoupledRefusal> {
    let BoundaryRole::Direct(Primitive::StringAccess, callee) = &profile.role else {
        return Err(CoupledRefusal::BoundaryCoverage);
    };
    let Some(receiver) = &profile.receiver else {
        return Err(CoupledRefusal::BoundaryCoverage);
    };
    if receiver.ty != Ty::String
        || !receiver.borrowed
        || profile
            .arguments
            .first()
            .is_none_or(|(argument, _)| argument != receiver)
        || !profile.parameters.is_empty()
        || profile.iteration_collection.is_some()
        || profile.callback_uses.is_some()
    {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    match callee.as_str() {
        "String::as_str" => {
            let mut expected = receiver.clone();
            expected.declaration = None;
            if profile.arguments.len() != 1
                || profile.result != expected
                || !profile.string_patterns.is_empty()
            {
                return Err(CoupledRefusal::BoundaryCoverage);
            }
            Ok(vec![StringHelper::BorrowedView])
        }
        "String::starts_with" | "str::Eq" | "str::Ne" => {
            string_comparison_helpers(profile, receiver, callee)
        }
        "str::pattern_decision" => string_pattern_helpers(profile, receiver),
        _ => Err(CoupledRefusal::BoundaryCoverage),
    }
}

fn string_boolean_result(profile: &BoundaryProfile, receiver: &Binding, inherited: bool) -> bool {
    profile.result.ty == Ty::Bool
        && !profile.result.borrowed
        && profile.result.declaration.is_none()
        && if inherited {
            profile.result.place == receiver.place && profile.result.origin == receiver.origin
        } else {
            profile.result.place.is_empty()
                && profile.result.origin == Origin::Temporary(profile.site.clone())
        }
}

fn borrowed_literal_bytes(
    binding: &Binding,
    literal: Option<&Atom>,
) -> Result<Option<u64>, CoupledRefusal> {
    if binding.ty != Ty::String || !binding.borrowed {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    let Some(atom) = literal else {
        return Ok(None);
    };
    let Atom::String(value) = atom else {
        return Err(CoupledRefusal::BoundaryCoverage);
    };
    if binding.declaration.is_some()
        || !binding.place.is_empty()
        || !matches!(&binding.origin, Origin::Temporary(_))
    {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    u64::try_from(value.len())
        .map(Some)
        .map_err(|_error| CoupledRefusal::Overflow)
}

fn string_comparison_helpers(
    profile: &BoundaryProfile,
    receiver: &Binding,
    callee: &str,
) -> Result<Vec<StringHelper>, CoupledRefusal> {
    let [(left, left_literal), (right, right_literal)] = profile.arguments.as_slice() else {
        return Err(CoupledRefusal::BoundaryCoverage);
    };
    let method = callee == "String::starts_with";
    if !string_boolean_result(profile, receiver, method) || !profile.string_patterns.is_empty() {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    let left_bytes = borrowed_literal_bytes(left, left_literal.as_ref())?;
    let right_bytes = borrowed_literal_bytes(right, right_literal.as_ref())?;
    let bytes = if method {
        right_bytes
    } else {
        right_bytes.or(left_bytes)
    }
    .ok_or(CoupledRefusal::BoundaryCoverage)?;
    // q bounds min(n,q) even before an admitted receiver-byte cap is proved.
    Ok(vec![StringHelper::LiteralComparison { bytes }])
}

fn string_pattern_helpers(
    profile: &BoundaryProfile,
    receiver: &Binding,
) -> Result<Vec<StringHelper>, CoupledRefusal> {
    if profile.arguments.len() != 1
        || profile.string_patterns.is_empty()
        || !string_boolean_result(profile, receiver, false)
        || profile.string_patterns.iter().any(|(_, guarded)| *guarded)
    {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    let mut pending = profile
        .string_patterns
        .iter()
        .map(|(pattern, _)| pattern)
        .rev()
        .collect::<Vec<_>>();
    let mut helpers = Vec::new();
    while let Some(pattern) = pending.pop() {
        match pattern {
            Pattern::Wild => {}
            Pattern::Literal(spelling) => {
                let literal = syn::parse_str::<syn::LitStr>(spelling)
                    .map_err(|_error| CoupledRefusal::BoundaryCoverage)?;
                let bytes = u64::try_from(literal.value().len())
                    .map_err(|_error| CoupledRefusal::Overflow)?;
                helpers.push(StringHelper::LiteralComparison { bytes });
            }
            Pattern::Or(choices) if !choices.is_empty() => pending.extend(choices.iter().rev()),
            Pattern::Binding(_) | Pattern::Variant(_, _) | Pattern::Tuple(_) | Pattern::Or(_) => {
                return Err(CoupledRefusal::BoundaryCoverage);
            }
        }
    }
    Ok(helpers)
}

fn numeric_helper(profile: &BoundaryProfile) -> Result<NumericHelper, CoupledRefusal> {
    let BoundaryRole::Direct(Primitive::Numeric, callee) = &profile.role else {
        return Err(CoupledRefusal::BoundaryCoverage);
    };
    let Some((number, None)) = profile.arguments.first() else {
        return Err(CoupledRefusal::BoundaryCoverage);
    };
    if profile.receiver.is_some()
        || number.ty != Ty::Number
        || !number.borrowed
        || profile.result.ty != Ty::Bool
        || profile.result.borrowed
    {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    if callee == "jsonschema::__private::types::is_integer_draft4" {
        return if profile.arguments.len() == 1 {
            Ok(NumericHelper::Draft4Integer)
        } else {
            Err(CoupledRefusal::BoundaryCoverage)
        };
    }
    let [_, (literal, Some(Atom::Scalar(spelling)))] = profile.arguments.as_slice() else {
        return Err(CoupledRefusal::BoundaryCoverage);
    };
    let integer = syn::parse_str::<syn::LitInt>(spelling)
        .map_err(|_error| CoupledRefusal::BoundaryCoverage)?;
    if !matches!(
        callee.as_str(),
        "jsonschema::__private::numeric::ge"
            | "jsonschema::__private::numeric::gt"
            | "jsonschema::__private::numeric::le"
            | "jsonschema::__private::numeric::lt"
            | "jsonschema::__private::numeric::eq"
    ) || literal.ty != Ty::Scalar
        || literal.borrowed
        || literal.declaration.is_some()
        || !literal.place.is_empty()
        || !matches!(&literal.origin, Origin::Temporary(_))
        || integer.suffix() != "u64"
        || integer
            .base10_parse::<u64>()
            .ok()
            .is_none_or(|limit| limit > 1)
    {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    Ok(NumericHelper::Compare)
}

fn json_lookup_query_bytes(profile: &BoundaryProfile) -> Result<u64, CoupledRefusal> {
    let Some(receiver) = &profile.receiver else {
        return Err(CoupledRefusal::BoundaryCoverage);
    };
    let [
        (argument_receiver, None),
        (query, Some(Atom::String(literal))),
    ] = profile.arguments.as_slice()
    else {
        return Err(CoupledRefusal::BoundaryCoverage);
    };
    if profile.role != BoundaryRole::Direct(Primitive::MapAccess, "Map::contains_key".to_owned())
        || receiver.ty != Ty::Map
        || !receiver.borrowed
        || argument_receiver != receiver
        || query.ty != Ty::String
        || !query.borrowed
        || query.declaration.is_some()
        || !query.place.is_empty()
        || !matches!(&query.origin, Origin::Temporary(_))
        || profile.result.ty != Ty::Bool
        || profile.result.borrowed
    {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    u64::try_from(literal.len()).map_err(|_error| CoupledRefusal::Overflow)
}

pub(in crate::schema_validation) fn hostname_profile_sites(
    profiles: &[BoundaryProfile],
) -> Vec<Site> {
    profiles
        .iter()
        .filter(|row| is_hostname_format_role(&row.role))
        .map(|row| row.site.clone())
        .collect()
}

fn is_hostname_format_role(role: &BoundaryRole) -> bool {
    matches!(
        role,
        BoundaryRole::Direct(Primitive::HostnameFormat, callee)
            if callee == "crate::schema::staging::formats::hostname"
    )
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum CoupledRefusal {
    RootBinding,
    OwnerBinding,
    Initialization,
    Initializer,
    SourceCalls(Site),
    LocalBinding(Site),
    CallBinding(Site),
    IterationBinding(Site),
    BoundaryCoverage,
    OwnSourceCoverage,
    SourceRefusal {
        function: Option<String>,
        site: Site,
        cause: operations::Refusal,
    },
    Overflow,
}

// The storage owner checks factory/transfer structure. This consumer projects
// its source sites and separately matches the initializer's executable probes.
// Neither supplied populations nor this narrow result closes input/work duties.
pub(in crate::schema_validation) fn coupled_factory_bounds(
    recipe: &Recipe,
    graph: &Value,
    owner: &str,
    marker: &str,
    node_cap: u64,
    population: CoupledPopulation,
) -> Result<CoupledFactoryBounds, CoupledRefusal> {
    let (factory_root, validation_root) = coupled_roots(recipe, marker)?;
    let (initializer, programs) = coupled_initialization(recipe, marker)?;
    coupled_source_calls(recipe)?;
    let schedule = owner_schedule_data(recipe, graph, owner, marker)
        .map_err(|_error| CoupledRefusal::OwnerBinding)?;
    if schedule.roots() != (factory_root, validation_root) {
        return Err(CoupledRefusal::OwnerBinding);
    }
    let projection = factory_projection(recipe, factory_root, initializer)?;
    let probes = initializer_probes(recipe, initializer, programs)?;
    let program_sites = factory_program_sites(schedule.initializers(), &probes)?;

    // All source checks precede even zero-population arithmetic. F and V are
    // independent supplied ceilings; no caller-lifetime relation is proved.
    let root_entries_upper = population
        .factories
        .checked_add(population.validations)
        .ok_or(CoupledRefusal::Overflow)?;
    let probe_count = u64::try_from(probes.len()).map_err(|_error| CoupledRefusal::Overflow)?;
    let initializer_checks_upper = population
        .factories
        .checked_mul(probe_count)
        .ok_or(CoupledRefusal::Overflow)?;
    let completed_prefixes = factory_completed_prefixes(&program_sites);
    let bounded_programs = program_sites
        .into_iter()
        .map(|row| ProgramFactoryBound {
            field: row.field,
            program: row.program,
            initializer_probe: row.initializer_probe,
            constructor: row.constructor,
            completed_siblings: row.completed_siblings,
            initializer_checks_upper: population.factories,
            constructor_calls_upper: population.factories,
        })
        .collect();
    Ok(CoupledFactoryBounds {
        roots: recipe.roots.clone(),
        initialization: recipe.initialization.clone(),
        population,
        node_cap,
        root_entries_upper,
        validation_root,
        factory: ConstantFactoryBounds {
            root: factory_root,
            entries_upper: population.factories,
            helpers: projection
                .helpers
                .into_iter()
                .map(|(site, target)| ConstantHelperBound {
                    site,
                    target,
                    upper: population.factories,
                })
                .collect(),
            wrapper_map: OptionalCallbackBound {
                site: projection.wrapper_map,
                minimum: 0,
                maximum: population.factories,
            },
            initializer_checks_upper,
            programs: bounded_programs,
            completed_prefixes,
        },
        input_partition: None,
        required: BTreeSet::from([
            CoupledDuty::CallerPopulations,
            CoupledDuty::SourceBinding,
            CoupledDuty::ValidationTraversal,
            CoupledDuty::SearchMultiplicity,
            CoupledDuty::PrimitiveSourceCalls,
            CoupledDuty::OrdinaryWork,
            CoupledDuty::OrdinaryCleanup,
            CoupledDuty::PartialConstructionCleanup,
        ]),
    })
}

// The factory owner establishes the selected validation root in this same
// Recipe. Only invocation DATA is projected; both original roots, all program
// requirements and the unresolved ordinary work/cleanup duties remain intact.
pub(in crate::schema_validation) fn coupled_input_bounds(
    recipe: &Recipe,
    graph: &Value,
    owner: &str,
    marker: &str,
    node_cap: u64,
    population: CoupledPopulation,
) -> Result<CoupledFactoryBounds, CoupledRefusal> {
    coupled_partition(recipe, graph, owner, marker, node_cap, population)
        .map(|analysis| analysis.input)
}

struct CoupledAnalysis {
    input: CoupledFactoryBounds,
    searches: Vec<SearchOccurrences>,
    boundaries: Vec<BoundaryOccurrences>,
    iterator_sites: Vec<IteratorOccurrences>,
    own_source: Result<OwnSourceBounds, Refusal>,
}

// Component projections share this one analysis of the original Recipe. The
// input-only result does not assert representability of search aggregates.
fn coupled_partition(
    recipe: &Recipe,
    graph: &Value,
    owner: &str,
    marker: &str,
    node_cap: u64,
    population: CoupledPopulation,
) -> Result<CoupledAnalysis, CoupledRefusal> {
    let mut bounded = coupled_factory_bounds(recipe, graph, owner, marker, node_cap, population)?;
    let analysis = partition_analysis(
        recipe,
        from_ref(&bounded.validation_root),
        NodeCapData { nodes: node_cap },
        population.validations,
        &bounded.factory.programs,
    )
    .map_err(|refusal| coupled_input_refusal(recipe, refusal, bounded.validation_root))?;
    bounded.input_partition = Some(analysis.input);
    Ok(CoupledAnalysis {
        input: bounded,
        searches: analysis.searches,
        boundaries: analysis.boundaries,
        iterator_sites: analysis.iterator_sites,
        own_source: analysis.own_source,
    })
}

pub(in crate::schema_validation) fn coupled_search_bounds(
    recipe: &Recipe,
    graph: &Value,
    owner: &str,
    marker: &str,
    node_cap: u64,
    population: CoupledPopulation,
) -> Result<CoupledSearchBounds, CoupledRefusal> {
    let analysis = coupled_partition(recipe, graph, owner, marker, node_cap, population)?;
    search_projection(recipe, analysis)
}

fn search_projection(
    recipe: &Recipe,
    analysis: CoupledAnalysis,
) -> Result<CoupledSearchBounds, CoupledRefusal> {
    let CoupledAnalysis {
        input,
        searches,
        boundaries,
        iterator_sites,
        own_source,
    } = analysis;
    let cap = NodeCapData {
        nodes: input.node_cap,
    };
    let validations = input.population.validations;
    let mut programs = program_search_bounds(recipe, &input, searches, cap, validations)?;
    let (per_validation_upper, invocations_upper) =
        summarize_program_search_bounds(&mut programs, validations)?;
    let boundary_sites =
        boundary_site_bounds(recipe, input.validation_root, boundaries, cap, validations)?;
    let bounded_iterator_sites = iterator_site_bounds(
        recipe,
        input.validation_root,
        iterator_sites,
        cap,
        validations,
    )?;
    Ok(CoupledSearchBounds {
        input,
        programs,
        boundary_sites,
        iterator_sites: bounded_iterator_sites,
        own_source,
        per_validation_upper,
        invocations_upper,
    })
}

fn program_search_bounds(
    recipe: &Recipe,
    input: &CoupledFactoryBounds,
    searches: Vec<SearchOccurrences>,
    cap: NodeCapData,
    validations: u64,
) -> Result<Vec<ProgramSearchBound>, CoupledRefusal> {
    let mut programs: Vec<_> = input
        .factory
        .programs
        .iter()
        .map(|program| ProgramSearchBound {
            program: program.program.clone(),
            field: program.field.clone(),
            sites: Vec::new(),
            per_validation_upper: 0,
            invocations_upper: 0,
        })
        .collect();
    for search in searches {
        let row = programs
            .iter_mut()
            .find(|row| row.program == search.program && row.field == search.field)
            .ok_or_else(|| CoupledRefusal::CallBinding(search.site.clone()))?;
        let coefficient = search
            .occurrences
            .coefficient()
            .map_err(|refusal| coupled_input_refusal(recipe, refusal, input.validation_root))?;
        let per_validation_upper = checked_bound(coefficient, cap)
            .map_err(|refusal| coupled_input_refusal(recipe, refusal, input.validation_root))?;
        let invocations_upper = per_validation_upper
            .checked_mul(validations)
            .ok_or(CoupledRefusal::Overflow)?;
        row.per_validation_upper = row
            .per_validation_upper
            .checked_add(per_validation_upper)
            .ok_or(CoupledRefusal::Overflow)?;
        row.sites.push(SitePopulationBound {
            site: search.site,
            per_validation: coefficient,
            per_validation_upper,
            invocations_upper,
        });
    }
    Ok(programs)
}

fn summarize_program_search_bounds(
    programs: &mut [ProgramSearchBound],
    validations: u64,
) -> Result<(u64, u64), CoupledRefusal> {
    let mut per_validation_upper = 0_u64;
    for program in programs {
        program.invocations_upper = program
            .per_validation_upper
            .checked_mul(validations)
            .ok_or(CoupledRefusal::Overflow)?;
        per_validation_upper = per_validation_upper
            .checked_add(program.per_validation_upper)
            .ok_or(CoupledRefusal::Overflow)?;
    }
    // Even V=0 must retain per-program and whole-projection overflow checks.
    let invocations_upper = per_validation_upper
        .checked_mul(validations)
        .ok_or(CoupledRefusal::Overflow)?;
    Ok((per_validation_upper, invocations_upper))
}

fn boundary_site_bounds(
    recipe: &Recipe,
    validation_root: usize,
    boundaries: Vec<BoundaryOccurrences>,
    cap: NodeCapData,
    validations: u64,
) -> Result<Vec<BoundarySiteBound>, CoupledRefusal> {
    boundaries
        .into_iter()
        .map(|boundary| {
            let coefficient = boundary
                .occurrences
                .coefficient()
                .map_err(|refusal| coupled_input_refusal(recipe, refusal, validation_root))?;
            let upper = checked_bound(coefficient, cap)
                .map_err(|refusal| coupled_input_refusal(recipe, refusal, validation_root))?;
            let total = upper
                .checked_mul(validations)
                .ok_or(CoupledRefusal::Overflow)?;
            Ok(BoundarySiteBound {
                role: boundary.role,
                population: SitePopulationBound {
                    site: boundary.site,
                    per_validation: coefficient,
                    per_validation_upper: upper,
                    invocations_upper: total,
                },
            })
        })
        .collect()
}

fn iterator_site_bounds(
    recipe: &Recipe,
    validation_root: usize,
    iterator_sites: Vec<IteratorOccurrences>,
    cap: NodeCapData,
    validations: u64,
) -> Result<Vec<IteratorSiteBound>, CoupledRefusal> {
    iterator_sites
        .into_iter()
        .map(|iterator| {
            let traversal_coefficient = iterator
                .traversals
                .coefficient()
                .map_err(|refusal| coupled_input_refusal(recipe, refusal, validation_root))?;
            let advance_coefficient = iterator
                .successful_advances
                .coefficient()
                .map_err(|refusal| coupled_input_refusal(recipe, refusal, validation_root))?;
            Ok(IteratorSiteBound {
                site: iterator.site.clone(),
                callee: iterator.callee,
                collection: iterator.collection,
                traversals: site_population(
                    iterator.site.clone(),
                    traversal_coefficient,
                    cap,
                    validations,
                )?,
                successful_advances: site_population(
                    iterator.site,
                    advance_coefficient,
                    cap,
                    validations,
                )?,
            })
        })
        .collect()
}

fn site_population(
    site: Site,
    per_validation: SourceBoundCoeff,
    cap: NodeCapData,
    attempts: u64,
) -> Result<SitePopulationBound, CoupledRefusal> {
    let per_validation_upper =
        checked_bound(per_validation, cap).map_err(|_error| CoupledRefusal::Overflow)?;
    let invocations_upper = per_validation_upper
        .checked_mul(attempts)
        .ok_or(CoupledRefusal::Overflow)?;
    Ok(SitePopulationBound {
        site,
        per_validation,
        per_validation_upper,
        invocations_upper,
    })
}

fn population_matches(
    population: &SitePopulationBound,
    node_cap: u64,
    attempts: u64,
) -> Result<bool, CoupledRefusal> {
    let expected = site_population(
        population.site.clone(),
        population.per_validation,
        NodeCapData { nodes: node_cap },
        attempts,
    )?;
    Ok(population == &expected)
}

fn property_scope_requirements() -> BTreeSet<PropertySourceRequirement> {
    BTreeSet::from([
        PropertySourceRequirement::CanonicalClosedRecipe,
        PropertySourceRequirement::OriginalSourceWindow,
        PropertySourceRequirement::BorrowedInputAndNodeCap,
        PropertySourceRequirement::CallerFactoryValidationPopulations,
        PropertySourceRequirement::ApprovedBoundaryRows,
        PropertySourceRequirement::OwnedCacheTransferAndRelease,
    ])
}

fn generated_work_role(
    row: &PropertyBoundaryCoverage,
    invocations: u64,
    strings: &mut impl Iterator<Item = StringSiteBound>,
) -> Result<GeneratedWorkRole, CoupledRefusal> {
    match row.covered_by() {
        PropertyCoveredBy::Accessor(helper) => Ok(GeneratedWorkRole::A1(*helper)),
        PropertyCoveredBy::StringRoute => {
            let source = strings.next().ok_or(CoupledRefusal::BoundaryCoverage)?;
            if source.site != row.profile.site || source.population.invocations_upper != invocations
            {
                return Err(CoupledRefusal::BoundaryCoverage);
            }
            Ok(GeneratedWorkRole::R1(source.helpers))
        }
        PropertyCoveredBy::Iterator {
            driver,
            traversals_upper,
            successful_advances_upper,
            members,
        } => generated_iterator_work_role(
            row,
            driver,
            *traversals_upper,
            *successful_advances_upper,
            members,
        ),
        PropertyCoveredBy::Lookup {
            query_bytes,
            invocations_upper,
            ..
        } => {
            if *invocations_upper != invocations {
                return Err(CoupledRefusal::BoundaryCoverage);
            }
            Ok(GeneratedWorkRole::J1 {
                query_bytes: *query_bytes,
            })
        }
        PropertyCoveredBy::Numeric(helper) => Ok(GeneratedWorkRole::N1(*helper)),
        PropertyCoveredBy::OwnedFactoryTransfer => generated_factory_map_role(&row.profile),
        PropertyCoveredBy::Unresolved => Err(CoupledRefusal::BoundaryCoverage),
        PropertyCoveredBy::NonJson(kind) => generated_non_json_work_role(row, *kind),
    }
}

fn generated_iterator_work_role(
    row: &PropertyBoundaryCoverage,
    driver: &Site,
    traversals: u64,
    successful_advances: u64,
    members: &PropertyMemberCoverage,
) -> Result<GeneratedWorkRole, CoupledRefusal> {
    let collection = match members {
        PropertyMemberCoverage::ObjectMembers { .. } => IteratorCollection::Map,
        PropertyMemberCoverage::ArrayItems => IteratorCollection::Array,
    };
    let is_driver = match &row.profile.role {
        BoundaryRole::Iteration(Primitive::IteratorProtocol, _) => true,
        BoundaryRole::Direct(Primitive::IteratorProtocol, _) => false,
        BoundaryRole::Direct(_, _)
        | BoundaryRole::Callback(_, _)
        | BoundaryRole::Iteration(_, _) => {
            return Err(CoupledRefusal::BoundaryCoverage);
        }
    };
    Ok(GeneratedWorkRole::I1 {
        driver: driver.clone(),
        collection,
        traversals,
        successful_advances,
        is_driver,
    })
}

fn generated_non_json_work_role(
    row: &PropertyBoundaryCoverage,
    kind: PropertyNonJson,
) -> Result<GeneratedWorkRole, CoupledRefusal> {
    if property_non_json_profile(&row.profile) != Some(kind) {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    match kind {
        PropertyNonJson::Readiness => Ok(GeneratedWorkRole::Readiness),
        PropertyNonJson::CacheConstruction => Ok(GeneratedWorkRole::EngineConstruction),
        PropertyNonJson::RegexInput => {
            if let Some(receiver) = &row.profile.receiver {
                Ok(GeneratedWorkRole::InputEarliest {
                    lineage: receiver.clone(),
                })
            } else {
                Ok(GeneratedWorkRole::InputNew {
                    lineage: row.profile.result.clone(),
                })
            }
        }
        PropertyNonJson::RegexHalfSearch => {
            let [_, _, (input, None)] = row.profile.arguments.as_slice() else {
                return Err(CoupledRefusal::BoundaryCoverage);
            };
            let mut lineage = input.clone();
            lineage.borrowed = false;
            Ok(GeneratedWorkRole::EngineSearch { input: lineage })
        }
        PropertyNonJson::UuidBytes | PropertyNonJson::HostnameBytes => {
            Ok(GeneratedWorkRole::Format(kind))
        }
    }
}

fn generated_factory_map_role(
    profile: &BoundaryProfile,
) -> Result<GeneratedWorkRole, CoupledRefusal> {
    if !property_owned_transfer_domain(profile) {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    let Some(receiver) = &profile.receiver else {
        return Err(CoupledRefusal::BoundaryCoverage);
    };
    let (Ty::Option(inner), Ty::Option(outer)) = (&receiver.ty, &profile.result.ty) else {
        return Err(CoupledRefusal::BoundaryCoverage);
    };
    let (Ty::Cache(inner_name), Ty::Cache(outer_name)) = (inner.as_ref(), outer.as_ref()) else {
        return Err(CoupledRefusal::BoundaryCoverage);
    };
    Ok(GeneratedWorkRole::FactoryMap {
        inner: inner_name.clone(),
        outer: outer_name.clone(),
    })
}

fn generated_environments(
    boundaries: &[GeneratedBoundaryWorkInput],
) -> Result<Vec<GeneratedEnvironmentWork>, CoupledRefusal> {
    let mut environments = Vec::new();
    for row in boundaries {
        let Some(uses) = &row.profile.callback_uses else {
            continue;
        };
        if uses.iter().any(|(_, binding)| {
            !binding.borrowed && !matches!(binding.ty, Ty::Bool | Ty::Scalar | Ty::Unit)
        }) {
            return Err(CoupledRefusal::BoundaryCoverage);
        }
        let (creations_upper, bodies_upper) = if let GeneratedWorkRole::I1 {
            traversals,
            successful_advances,
            is_driver: true,
            ..
        } = row.role
        {
            (traversals, successful_advances)
        } else {
            (row.invocations_upper, row.invocations_upper)
        };
        let fields_upper = u64::try_from(uses.len()).map_err(|_error| CoupledRefusal::Overflow)?;
        fields_upper
            .checked_add(1)
            .and_then(|shell| shell.checked_add(fields_upper))
            .ok_or(CoupledRefusal::Overflow)?;
        environments.push(GeneratedEnvironmentWork {
            site: row.site.clone(),
            uses: uses.clone(),
            fields_upper,
            creations_upper,
            bodies_upper,
        });
    }
    Ok(environments)
}

fn generated_factory_owners(
    recipe: &Recipe,
    input: &CoupledFactoryBounds,
    profiles: &[BoundaryProfile],
) -> Result<Vec<GeneratedFactoryOwner>, CoupledRefusal> {
    let wrapper = profiles.iter().find(|row| row.site == input.factory.wrapper_map.site
        && matches!(&row.role, BoundaryRole::Callback(Primitive::ValueAccess, name) if name == "Option::map"))
        .ok_or(CoupledRefusal::BoundaryCoverage)?;
    let receiver = wrapper
        .receiver
        .as_ref()
        .ok_or(CoupledRefusal::BoundaryCoverage)?;
    let mut owners = Vec::new();
    let entries =
        once(input.factory.root).chain(input.factory.helpers.iter().map(|row| row.target));
    for id in entries {
        let function = recipe
            .functions
            .get(&id)
            .ok_or(CoupledRefusal::BoundaryCoverage)?;
        operations::model::walk(&function.body, &mut |op| {
            if let Kind::Construct { fields, .. } = &op.kind {
                let role = match &op.value.ty {
                    Ty::Cache(_) => GeneratedFactoryOwnerRole::Struct {
                        fields: u64::try_from(fields.len())
                            .map_err(|_error| operations::Refusal::Overflow)?,
                    },
                    Ty::Option(_) if op.value.ty == receiver.ty => {
                        GeneratedFactoryOwnerRole::OptionInput {
                            map: wrapper.site.clone(),
                        }
                    }
                    Ty::Option(_)
                    | Ty::Value
                    | Ty::String
                    | Ty::Number
                    | Ty::Bool
                    | Ty::Scalar
                    | Ty::Map
                    | Ty::Array
                    | Ty::Regex
                    | Ty::Input
                    | Ty::LazyRegex(_)
                    | Ty::Iterator(_)
                    | Ty::Tuple(_)
                    | Ty::Callback(_)
                    | Ty::Named(_)
                    | Ty::Unit => {
                        return Err(operations::Refusal::UnsupportedSource);
                    }
                };
                owners.push(GeneratedFactoryOwner {
                    site: op.site.clone(),
                    role,
                });
            }
            Ok(())
        })
        .map_err(|_error| CoupledRefusal::BoundaryCoverage)?;
    }
    Ok(owners)
}

fn property_check_retained_scope(data: &PropertySourceBound) -> Result<(), CoupledRefusal> {
    if data.source_requirements != property_scope_requirements()
        || data.node_cap == 0
        || data.absence.functions.is_empty()
        || data.mapping.is_empty()
        || data.factory.0 == 0
        || data.validation.0 == 0
        || data.absence.effect_input() != (0, 0)
    {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    for (each, population, expected) in [
        (data.factory.0, data.population.factories, data.factory.1),
        (
            data.validation.0,
            data.population.validations,
            data.validation.1,
        ),
    ] {
        if each
            .checked_mul(population)
            .ok_or(CoupledRefusal::Overflow)?
            != expected
        {
            return Err(CoupledRefusal::BoundaryCoverage);
        }
    }
    if property_own_upper(data.factory, data.validation)? != data.own_upper
        || data.mapping.iter().any(|event| {
            !data.absence.functions.contains(&event.site.function)
                || event.site.lexical.is_empty()
                || event.events_at_one_reach == 0
        })
    {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    let mut seen = BTreeSet::new();
    for row in &data.frontier {
        let key = (
            row.profile.site.function,
            row.profile.site.lexical.clone(),
            row.profile.role.clone(),
        );
        if !seen.insert(key) {
            return Err(CoupledRefusal::BoundaryCoverage);
        }
    }
    if seen != data.boundary_roles {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    Ok(())
}

fn property_require_non_member(row: &PropertyBoundaryCoverage) -> Result<(), CoupledRefusal> {
    // The request/dispatch is already an own rule event. These exact internal
    // profiles operate on tags/lengths/borrowed bytes/scalars/cache ownership,
    // not object members or schema rules. Their other effects are NOT zero:
    // the existing approved whole-helper/transfer owners remain mandatory.
    let valid = match row.covered_by() {
        PropertyCoveredBy::Accessor(helper) => accessor_helper(&row.profile)? == *helper,
        PropertyCoveredBy::StringRoute => {
            string_helpers(&row.profile)?;
            true
        }
        PropertyCoveredBy::Numeric(helper) => numeric_helper(&row.profile)? == *helper,
        PropertyCoveredBy::NonJson(kind) => property_non_json_profile(&row.profile) == Some(*kind),
        PropertyCoveredBy::OwnedFactoryTransfer => property_owned_transfer_domain(&row.profile),
        PropertyCoveredBy::Iterator { .. }
        | PropertyCoveredBy::Lookup { .. }
        | PropertyCoveredBy::Unresolved => false,
    };
    if !valid {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    Ok(())
}

fn property_owned_transfer_domain(profile: &BoundaryProfile) -> bool {
    let Some(receiver) = &profile.receiver else {
        return false;
    };
    let (Ty::Option(inner), Ty::Option(outer)) = (&receiver.ty, &profile.result.ty) else {
        return false;
    };
    let [parameter] = profile.parameters.as_slice() else {
        return false;
    };
    profile.role == BoundaryRole::Callback(Primitive::ValueAccess, "Option::map".to_owned())
        && matches!(inner.as_ref(), Ty::Cache(_))
        && matches!(outer.as_ref(), Ty::Cache(_))
        && profile.callback_uses.is_some()
        && profile.arguments.is_empty()
        && !receiver.borrowed
        && !profile.result.borrowed
        && parameter.ty == **inner
        && !parameter.borrowed
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct PropertyIteratorReconciliation {
    owner: PropertyCoveredBy,
    setup: bool,
    driver: bool,
}

fn property_reconcile_iterator(
    row: &PropertyBoundaryCoverage,
    owners: &mut BTreeMap<Site, PropertyIteratorReconciliation>,
) -> Result<(), CoupledRefusal> {
    let PropertyCoveredBy::Iterator {
        driver, members, ..
    } = row.covered_by()
    else {
        return Err(CoupledRefusal::BoundaryCoverage);
    };
    let expected_collection = match members {
        PropertyMemberCoverage::ObjectMembers { .. } => Ty::Map,
        PropertyMemberCoverage::ArrayItems => Ty::Array,
    };
    let is_driver = match &row.profile.role {
        BoundaryRole::Iteration(Primitive::IteratorProtocol, _) => {
            if row.profile.site != *driver
                || row.profile.iteration_collection.as_ref() != Some(&expected_collection)
            {
                return Err(CoupledRefusal::BoundaryCoverage);
            }
            true
        }
        BoundaryRole::Direct(Primitive::IteratorProtocol, _) => {
            let Some(receiver) = &row.profile.receiver else {
                return Err(CoupledRefusal::BoundaryCoverage);
            };
            if receiver.ty != expected_collection || !receiver.borrowed {
                return Err(CoupledRefusal::BoundaryCoverage);
            }
            false
        }
        BoundaryRole::Direct(_, _)
        | BoundaryRole::Callback(_, _)
        | BoundaryRole::Iteration(_, _) => {
            return Err(CoupledRefusal::BoundaryCoverage);
        }
    };
    let coverage = owners
        .entry(driver.clone())
        .or_insert_with(|| PropertyIteratorReconciliation {
            owner: row.covered_by.clone(),
            setup: false,
            driver: false,
        });
    if coverage.owner != row.covered_by {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    let found = if is_driver {
        &mut coverage.driver
    } else {
        &mut coverage.setup
    };
    if *found {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    *found = true;
    Ok(())
}

fn property_iterator_members(
    coverage: &PropertyIteratorReconciliation,
) -> Result<u64, CoupledRefusal> {
    let PropertyCoveredBy::Iterator {
        traversals_upper,
        successful_advances_upper,
        members,
        ..
    } = &coverage.owner
    else {
        return Err(CoupledRefusal::BoundaryCoverage);
    };
    if !coverage.setup
        || !coverage.driver
        || (*traversals_upper == 0 && *successful_advances_upper != 0)
    {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    match members {
        PropertyMemberCoverage::ObjectMembers {
            successful_advances_upper: member_upper,
        } => {
            if member_upper != successful_advances_upper {
                return Err(CoupledRefusal::BoundaryCoverage);
            }
            Ok(*member_upper)
        }
        // The exact slice driver has no object-member/rule loop inside it;
        // callback rules remain in own_upper, never a second library charge.
        PropertyMemberCoverage::ArrayItems => Ok(0),
    }
}

fn property_checked_sum(
    rows: [(u64, u64); 3],
    population: u64,
) -> Result<(u64, u64), CoupledRefusal> {
    let [(source, source_total), (control, control_total), _scalar] = rows;
    let each = source
        .checked_add(control)
        .ok_or(CoupledRefusal::Overflow)?;
    // Check the per-entry sum first: zero populations cannot hide overflow.
    let total = each
        .checked_mul(population)
        .ok_or(CoupledRefusal::Overflow)?;
    if source.checked_mul(population) != Some(source_total)
        || control.checked_mul(population) != Some(control_total)
        || source_total.checked_add(control_total) != Some(total)
    {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    Ok((each, total))
}

fn property_record_coverage(
    pending: &mut BTreeMap<BoundaryKey, PropertyCoveredBy>,
    profile: &BoundaryProfile,
    owner: PropertyCoveredBy,
) -> Result<(), CoupledRefusal> {
    let key = (
        profile.site.function,
        profile.site.lexical.clone(),
        profile.role.clone(),
    );
    if pending.insert(key, owner).is_some() {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    Ok(())
}

fn property_record_direct(
    profiles: &[BoundaryProfile],
    primitive: Primitive,
    rows: Vec<(Site, PropertyCoveredBy)>,
    pending: &mut BTreeMap<BoundaryKey, PropertyCoveredBy>,
) -> Result<(), CoupledRefusal> {
    // The existing typed projection checks every full profile in this census
    // order. Keep role-qualified identities even when erased sites coincide.
    let selected = profiles.iter().filter(|profile| {
        matches!(&profile.role, BoundaryRole::Direct(actual, _) if *actual == primitive)
    }).collect::<Vec<_>>();
    if selected.len() != rows.len() {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    for (profile, (site, owner)) in selected.into_iter().zip(rows) {
        if profile.site != site {
            return Err(CoupledRefusal::BoundaryCoverage);
        }
        property_record_coverage(pending, profile, owner)?;
    }
    Ok(())
}

fn property_record_iterator(
    recipe: &Recipe,
    row: &IteratorSiteBound,
    pending: &mut BTreeMap<BoundaryKey, PropertyCoveredBy>,
) -> Result<(), CoupledRefusal> {
    let function = recipe
        .functions
        .get(&row.site.function)
        .ok_or(CoupledRefusal::BoundaryCoverage)?;
    let mut found = false;
    operations::model::walk(&function.body, &mut |op| {
        if property_iterator_operation(op, row, pending)? {
            if found {
                return Err(operations::Refusal::UnsupportedSource);
            }
            found = true;
        }
        Ok(())
    })
    .map_err(|_error| CoupledRefusal::BoundaryCoverage)?;
    if !found {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    Ok(())
}

fn property_iterator_operation(
    op: &Op,
    row: &IteratorSiteBound,
    pending: &mut BTreeMap<BoundaryKey, PropertyCoveredBy>,
) -> Result<bool, operations::Refusal> {
    if op.site != row.site {
        return Ok(false);
    }
    let Kind::Iterate {
        protocol,
        callee,
        bound,
        receiver,
        evaluation,
        ..
    } = &op.kind
    else {
        return Ok(false);
    };
    if *protocol != Primitive::IteratorProtocol
        || *callee != row.callee
        || !iterator_matches(evaluation, bound, receiver)
    {
        return Err(operations::Refusal::UnsupportedSource);
    }
    let Kind::Primitive {
        lemma,
        callee: setup,
        ..
    } = &evaluation.kind
    else {
        return Err(operations::Refusal::UnsupportedSource);
    };
    let members = match row.collection {
        IteratorCollection::Map => PropertyMemberCoverage::ObjectMembers {
            successful_advances_upper: row.successful_advances.invocations_upper,
        },
        IteratorCollection::Array => PropertyMemberCoverage::ArrayItems,
    };
    let owner = PropertyCoveredBy::Iterator {
        driver: row.site.clone(),
        traversals_upper: row.traversals.invocations_upper,
        successful_advances_upper: row.successful_advances.invocations_upper,
        members,
    };
    // Setup and advancement share one whole-prefix owner, never two I1 charges.
    for (site, role) in [
        (&op.site, BoundaryRole::Iteration(*protocol, callee.clone())),
        (
            &evaluation.site,
            BoundaryRole::Direct(*lemma, setup.clone()),
        ),
    ] {
        let key = (site.function, site.lexical.clone(), role);
        if pending.insert(key, owner.clone()).is_some() {
            return Err(operations::Refusal::UnsupportedSource);
        }
    }
    Ok(true)
}

fn property_finish_frontier(
    profiles: Vec<BoundaryProfile>,
    mut pending: BTreeMap<BoundaryKey, PropertyCoveredBy>,
) -> Result<Vec<PropertyBoundaryCoverage>, CoupledRefusal> {
    let mut frontier = Vec::new();
    let mut seen = BTreeSet::new();
    for profile in profiles {
        let key = (
            profile.site.function,
            profile.site.lexical.clone(),
            profile.role.clone(),
        );
        if !seen.insert(key.clone()) {
            return Err(CoupledRefusal::BoundaryCoverage);
        }
        let covered_by = pending.remove(&key).unwrap_or_else(|| {
            property_non_json_profile(&profile)
                .map_or(PropertyCoveredBy::Unresolved, PropertyCoveredBy::NonJson)
        });
        frontier.push(PropertyBoundaryCoverage {
            profile,
            covered_by,
        });
    }
    if !pending.is_empty() {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    Ok(frontier)
}

fn property_own_upper(factory: (u64, u64), validation: (u64, u64)) -> Result<u64, CoupledRefusal> {
    factory
        .1
        .checked_add(validation.1)
        .ok_or(CoupledRefusal::Overflow)
}

fn property_non_json_profile(profile: &BoundaryProfile) -> Option<PropertyNonJson> {
    let BoundaryRole::Direct(primitive, callee) = &profile.role else {
        return None;
    };
    if !profile.parameters.is_empty()
        || profile.callback_uses.is_some()
        || profile.iteration_collection.is_some()
        || !profile.string_patterns.is_empty()
        || !property_non_json_type(&profile.result.ty)
        || profile
            .receiver
            .as_ref()
            .is_some_and(|receiver| !property_non_json_type(&receiver.ty))
        || profile
            .arguments
            .iter()
            .any(|(argument, _)| !property_non_json_type(&argument.ty))
    {
        return None;
    }
    match primitive {
        Primitive::Readiness => property_readiness_domain(profile, callee),
        Primitive::CacheConstruction => property_cache_domain(profile, callee),
        Primitive::RegexSearch => property_regex_domain(profile, callee),
        Primitive::UuidFormat => property_format_domain(profile, callee, true),
        Primitive::HostnameFormat => property_format_domain(profile, callee, false),
        Primitive::ValueAccess
        | Primitive::StringAccess
        | Primitive::MapAccess
        | Primitive::IteratorProtocol
        | Primitive::Numeric
        | Primitive::Equality
        | Primitive::Uniqueness
        | Primitive::StateMapConstruction
        | Primitive::Cleanup => None,
    }
}

fn property_non_json_type(ty: &Ty) -> bool {
    match ty {
        Ty::String
        | Ty::Number
        | Ty::Bool
        | Ty::Scalar
        | Ty::Regex
        | Ty::Input
        | Ty::LazyRegex(_)
        | Ty::Unit => true,
        Ty::Cache(owner) => owner == "regex_automata::meta::Cache",
        Ty::Option(inner) => property_non_json_type(inner),
        Ty::Tuple(fields) => fields.iter().all(property_non_json_type),
        Ty::Value | Ty::Map | Ty::Array | Ty::Iterator(_) | Ty::Callback(_) | Ty::Named(_) => false,
    }
}

fn property_readiness_domain(profile: &BoundaryProfile, callee: &str) -> Option<PropertyNonJson> {
    let receiver = profile.receiver.as_ref()?;
    let Ty::LazyRegex(program) = &receiver.ty else {
        return None;
    };
    let [(argument, None)] = profile.arguments.as_slice() else {
        return None;
    };
    let expected = Binding {
        ty: Ty::Option(Box::new(Ty::Regex)),
        ..receiver.clone()
    };
    (receiver.borrowed
        && receiver.declaration.is_none()
        && receiver.place == *program
        && receiver.origin == Origin::Static(program.clone())
        && argument == receiver
        && profile.result == expected
        && callee == format!("{:?}::as_ref", receiver.ty))
    .then_some(PropertyNonJson::Readiness)
}

fn property_cache_domain(profile: &BoundaryProfile, callee: &str) -> Option<PropertyNonJson> {
    let receiver = profile.receiver.as_ref()?;
    let [(argument, None)] = profile.arguments.as_slice() else {
        return None;
    };
    (callee == "Regex::create_cache"
        && receiver.ty == Ty::Regex
        && receiver.borrowed
        && argument == receiver
        && profile.result.ty == Ty::Cache("regex_automata::meta::Cache".to_owned())
        && !profile.result.borrowed)
        .then_some(PropertyNonJson::CacheConstruction)
}

fn property_regex_domain(profile: &BoundaryProfile, callee: &str) -> Option<PropertyNonJson> {
    if callee == "regex_automata::Input::new" {
        let [(subject, None)] = profile.arguments.as_slice() else {
            return None;
        };
        return (profile.receiver.is_none()
            && subject.ty == Ty::String
            && subject.borrowed
            && profile.result.ty == Ty::Input
            && !profile.result.borrowed)
            .then_some(PropertyNonJson::RegexInput);
    }
    let receiver = profile.receiver.as_ref()?;
    if callee == "Input::earliest" {
        let [(input, None), (flag, Some(Atom::Bool(true)))] = profile.arguments.as_slice() else {
            return None;
        };
        return (receiver.ty == Ty::Input
            && input == receiver
            && flag.ty == Ty::Bool
            && profile.result == *receiver)
            .then_some(PropertyNonJson::RegexInput);
    }
    let [(regex, None), (cache, None), (input, None)] = profile.arguments.as_slice() else {
        return None;
    };
    (callee == "Regex::search_half_with"
        && receiver.ty == Ty::Regex
        && receiver.borrowed
        && regex == receiver
        && cache.borrowed
        && cache.ty == Ty::Cache("regex_automata::meta::Cache".to_owned())
        && input.ty == Ty::Input
        && input.borrowed
        && accessor_option_program(&profile.result).is_ok_and(|program| program.is_some()))
    .then_some(PropertyNonJson::RegexHalfSearch)
}

fn property_format_domain(
    profile: &BoundaryProfile,
    callee: &str,
    uuid: bool,
) -> Option<PropertyNonJson> {
    let [(subject, None)] = profile.arguments.as_slice() else {
        return None;
    };
    let (expected, kind) = if uuid {
        (
            "crate::schema::staging::formats::uuid",
            PropertyNonJson::UuidBytes,
        )
    } else {
        (
            "crate::schema::staging::formats::hostname",
            PropertyNonJson::HostnameBytes,
        )
    };
    (callee == expected
        && profile.receiver.is_none()
        && subject.ty == Ty::String
        && subject.borrowed
        && profile.result.ty == Ty::Bool
        && !profile.result.borrowed
        && profile.result.origin == Origin::Temporary(profile.site.clone()))
    .then_some(kind)
}

fn property_rule_mapping(
    recipe: &Recipe,
    absence: &GeneratedStructuralAbsence,
) -> Result<Vec<PropertyRuleEvent>, CoupledRefusal> {
    let mut mapping = Vec::new();
    for id in &absence.functions {
        let function = recipe
            .functions
            .get(id)
            .ok_or(CoupledRefusal::BoundaryCoverage)?;
        operations::model::walk(&function.body, &mut |op| {
            property_map_rule_operation(op, &mut mapping)
        })
        .map_err(|_error| CoupledRefusal::BoundaryCoverage)?;
    }
    Ok(mapping)
}

fn property_map_rule_operation(
    op: &Op,
    mapping: &mut Vec<PropertyRuleEvent>,
) -> Result<(), operations::Refusal> {
    let role = match &op.kind {
        Kind::Scope { .. } => PropertyRuleRole::EntryOrRegion,
        Kind::Call { .. } | Kind::Primitive { .. } => PropertyRuleRole::RuleApplication,
        Kind::Value(_) | Kind::Bind { .. } | Kind::Evaluate(..) => {
            PropertyRuleRole::RuleOperandOrResult
        }
        Kind::ScalarTest(..) => PropertyRuleRole::ScalarRule,
        Kind::Choice { .. } | Kind::ShortCircuit(..) => PropertyRuleRole::RuleSelection,
        Kind::Iterate { .. } => PropertyRuleRole::MemberDriver,
        Kind::Callback { .. } => PropertyRuleRole::OptionDispatch,
        Kind::Construct { .. } | Kind::Exit(..) => PropertyRuleRole::OwnerOrOutcome,
        Kind::Service(_) => return Err(operations::Refusal::UnsupportedSource),
    };
    property_push_rule(mapping, op, role, PropertyOwnCounter::Source, 1);
    property_rule_controls(op, mapping)
}

fn property_rule_controls(
    op: &Op,
    mapping: &mut Vec<PropertyRuleEvent>,
) -> Result<(), operations::Refusal> {
    match &op.kind {
        Kind::Choice { selector, arms } => {
            let decisions =
                choice_decisions(selector, arms)?.ok_or(operations::Refusal::UnsupportedSource)?;
            property_push_rule(
                mapping,
                op,
                PropertyRuleRole::PatternAlternatives,
                PropertyOwnCounter::Control,
                decisions.controls,
            );
            for arm in arms {
                if let Some(guard) = &arm.guard {
                    property_push_rule(
                        mapping,
                        guard,
                        PropertyRuleRole::GuardDecision,
                        PropertyOwnCounter::Control,
                        1,
                    );
                }
            }
        }
        Kind::ShortCircuit(_, operands) => {
            property_push_rule(
                mapping,
                op,
                PropertyRuleRole::ShortCircuitDecisions,
                PropertyOwnCounter::Control,
                operands.len(),
            );
        }
        Kind::Exit(operations::model::Exit::TryNone(_), _) => {
            property_push_rule(
                mapping,
                op,
                PropertyRuleRole::OptionalExit,
                PropertyOwnCounter::Control,
                Decisions::OPTION_TRY.controls,
            );
        }
        Kind::Value(_)
        | Kind::Scope { .. }
        | Kind::Bind { .. }
        | Kind::Evaluate(..)
        | Kind::ScalarTest(..)
        | Kind::Call { .. }
        | Kind::Primitive { .. }
        | Kind::Service(_)
        | Kind::Iterate { .. }
        | Kind::Callback { .. }
        | Kind::Construct { .. }
        | Kind::Exit(operations::model::Exit::Return(_) | operations::model::Exit::Break(_), _) => {
        }
    }
    Ok(())
}

fn property_push_rule(
    mapping: &mut Vec<PropertyRuleEvent>,
    op: &Op,
    role: PropertyRuleRole,
    counter: PropertyOwnCounter,
    events_at_one_reach: usize,
) {
    if events_at_one_reach != 0 {
        mapping.push(PropertyRuleEvent {
            site: op.site.clone(),
            role,
            counter,
            events_at_one_reach,
        });
    }
}

fn closed_generated_functions(
    recipe: &Recipe,
    input: &CoupledFactoryBounds,
) -> Result<BTreeSet<usize>, CoupledRefusal> {
    let validation = input
        .input_partition
        .as_ref()
        .ok_or(CoupledRefusal::BoundaryCoverage)?;
    // Reuse the owner inventories; this is not another reachability analysis.
    let functions = input
        .roots
        .iter()
        .copied()
        .chain(input.factory.helpers.iter().map(|call| call.target))
        .chain(validation.helper_calls.iter().map(|call| call.target))
        .collect::<BTreeSet<_>>();
    if functions.is_empty()
        || functions != recipe.functions.keys().copied().collect::<BTreeSet<_>>()
    {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    Ok(functions)
}

fn record_structural_absence(
    op: &Op,
    primitives: &mut BTreeSet<(Site, Primitive)>,
) -> Result<(), operations::Refusal> {
    let primitive = match &op.kind {
        Kind::Primitive { lemma, .. }
        | Kind::Callback {
            protocol: lemma, ..
        }
        | Kind::Iterate {
            protocol: lemma, ..
        }
        | Kind::Construct {
            cleanup: Some(lemma),
            ..
        } => *lemma,
        Kind::Service(_) => return Err(operations::Refusal::UnsupportedSource),
        Kind::Value(_)
        | Kind::Scope { .. }
        | Kind::Bind { .. }
        | Kind::Evaluate(..)
        | Kind::ScalarTest(..)
        | Kind::Choice { .. }
        | Kind::ShortCircuit(..)
        | Kind::Call { .. }
        | Kind::Construct { cleanup: None, .. }
        | Kind::Exit(..) => return Ok(()),
    };
    match primitive {
        Primitive::Equality | Primitive::Uniqueness => Err(operations::Refusal::UnsupportedSource),
        // Only absence of generated structural machinery is established.
        // None of these opaque bodies is priced or made zero by this match.
        Primitive::UuidFormat
        | Primitive::StateMapConstruction
        | Primitive::ValueAccess
        | Primitive::StringAccess
        | Primitive::MapAccess
        | Primitive::IteratorProtocol
        | Primitive::Numeric
        | Primitive::RegexSearch
        | Primitive::CacheConstruction
        | Primitive::Readiness
        | Primitive::HostnameFormat
        | Primitive::Cleanup => {
            primitives.insert((op.site.clone(), primitive));
            Ok(())
        }
    }
}

// Structural coverage is not dependency pricing or proof authority. Actual
// callers must keep the original Recipe and source-window closing checks.
fn check_boundary_inventory(
    recipe: &Recipe,
    input: &SourceBounds,
    sites: &[BoundarySiteBound],
) -> Result<(), CoupledRefusal> {
    boundary_inventory(recipe, input, sites).map(|_| ())
}

fn boundary_inventory(
    recipe: &Recipe,
    input: &SourceBounds,
    sites: &[BoundarySiteBound],
) -> Result<Vec<BoundaryProfile>, CoupledRefusal> {
    let roots = input.roots.iter().copied().collect::<BTreeSet<_>>();
    if roots.is_empty() || roots.len() != input.roots.len() || input.cap.nodes == 0 {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    let mut definitions = roots;
    let mut calls = BTreeMap::new();
    for call in &input.helper_calls {
        if calls
            .insert((call.site.function, call.site.lexical.clone()), call.target)
            .is_some()
        {
            return Err(CoupledRefusal::BoundaryCoverage);
        }
        definitions.insert(call.target);
    }
    let mut census = BoundaryCensus::default();
    // Deriver already owns reachability/cycle checks. Inventory each checked
    // definition once; this neither repeats its graph analysis nor prices work.
    for id in &definitions {
        census.record_function(recipe, *id)?;
    }
    if calls != census.expected_calls {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    let mut actual_sites = BTreeSet::new();
    for row in sites {
        let population = &row.population;
        if !actual_sites.insert((
            population.site.function,
            population.site.lexical.clone(),
            row.role.clone(),
        )) {
            return Err(CoupledRefusal::BoundaryCoverage);
        }
        let upper = checked_bound(population.per_validation, input.cap)
            .map_err(|_error| CoupledRefusal::Overflow)?;
        let total = upper
            .checked_mul(input.attempts)
            .ok_or(CoupledRefusal::Overflow)?;
        if population.per_validation_upper != upper || population.invocations_upper != total {
            return Err(CoupledRefusal::BoundaryCoverage);
        }
    }
    if actual_sites != census.expected_sites {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    census.finish()
}

fn factory_constant_event(
    own: &mut OwnOccurrences,
    event: OwnEvent,
    repeats: usize,
) -> Result<(), Refusal> {
    own.record(
        event,
        Occurrences {
            constant: u64::try_from(repeats).map_err(|_error| Refusal::Overflow)?,
            ..Occurrences::default()
        },
    )
}

// Event counting only. The existing factory owner validates the complete
// canonical bodies and their finite call/callback protocol before this fold.
// No callee spelling selects a price or supplies an unknown body as zero.
fn factory_node_events(op: &Op, own: &mut OwnOccurrences) -> Result<(), Refusal> {
    factory_constant_event(own, OwnEvent::SourceVisit, 1)?;
    match &op.kind {
        Kind::ScalarTest(_, _) => factory_constant_event(own, OwnEvent::ScalarComparison, 1),
        Kind::ShortCircuit(_, values) => {
            factory_constant_event(own, OwnEvent::ControlVisit, values.len())
        }
        Kind::Choice { selector, arms } => {
            if arms.iter().any(|arm| arm.guard.is_some()) {
                return Err(unsupported(op));
            }
            let decisions = choice_decisions(selector, arms)?.ok_or_else(|| unsupported(op))?;
            factory_constant_event(own, OwnEvent::ControlVisit, decisions.controls)?;
            factory_constant_event(own, OwnEvent::ScalarComparison, decisions.scalar_tests)
        }
        Kind::Exit(operations::model::Exit::TryNone(_), _) => {
            factory_constant_event(own, OwnEvent::ControlVisit, Decisions::OPTION_TRY.controls)?;
            factory_constant_event(
                own,
                OwnEvent::ScalarComparison,
                Decisions::OPTION_TRY.scalar_tests,
            )
        }
        Kind::Primitive { source_calls, .. } if !source_calls.is_empty() => Err(unsupported(op)),
        Kind::Iterate { .. } | Kind::Service(_) => Err(unsupported(op)),
        Kind::Value(_)
        | Kind::Scope { .. }
        | Kind::Bind { .. }
        | Kind::Evaluate(..)
        | Kind::Call { .. }
        | Kind::Primitive { .. }
        | Kind::Callback { .. }
        | Kind::Construct { .. }
        | Kind::Exit(operations::model::Exit::Return(_) | operations::model::Exit::Break(_), _) => {
            Ok(())
        }
    }
}

fn factory_own_source_bounds(
    recipe: &Recipe,
    input: &CoupledFactoryBounds,
) -> Result<OwnSourceBounds, Refusal> {
    let mut own = OwnOccurrences::default();
    // Root once and one callee-body entry per original factory helper call.
    // Do not deduplicate symbols or use the combined F+V root-entry ceiling.
    let entries =
        once(input.factory.root).chain(input.factory.helpers.iter().map(|row| row.target));
    for id in entries {
        let function = recipe.functions.get(&id).ok_or_else(|| Refusal::AtSource {
            site: Site {
                function: id,
                lexical: vec![0],
            },
            cause: operations::Refusal::UnclassifiedCall,
        })?;
        operations::model::walk(&function.body, &mut |op| {
            if op.site.function != id {
                return Err(operations::Refusal::UnsupportedSource);
            }
            factory_node_events(op, &mut own).map_err(|refusal| match refusal {
                Refusal::Overflow => operations::Refusal::Overflow,
                Refusal::Source(cause) | Refusal::AtSource { cause, .. } => cause,
                Refusal::CallBinding(_)
                | Refusal::IterationBinding(_)
                | Refusal::LocalBinding(_) => operations::Refusal::UnsupportedSource,
            })
        })
        .map_err(|cause| Refusal::AtSource {
            site: function.body.site.clone(),
            cause,
        })?;
    }
    own.coefficients()
}

fn factory_boundary_inventory(
    recipe: &Recipe,
    input: &CoupledFactoryBounds,
) -> Result<Vec<BoundaryProfile>, CoupledRefusal> {
    let validation = recipe
        .functions
        .get(&input.validation_root)
        .ok_or(CoupledRefusal::BoundaryCoverage)?;
    let Some((marker, "is_valid")) = validation.identity.rsplit_once("::") else {
        return Err(CoupledRefusal::BoundaryCoverage);
    };
    let (root, validation_root) =
        coupled_roots(recipe, marker).map_err(|_error| CoupledRefusal::BoundaryCoverage)?;
    if input.factory.root != root || input.validation_root != validation_root {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    let (initializer, initializer_programs) = coupled_initialization(recipe, marker)
        .map_err(|_error| CoupledRefusal::BoundaryCoverage)?;
    let projection = factory_projection(recipe, root, initializer)
        .map_err(|_error| CoupledRefusal::BoundaryCoverage)?;
    let probes = initializer_probes(recipe, initializer, initializer_programs)
        .map_err(|_error| CoupledRefusal::BoundaryCoverage)?;
    let initializers = factory_initializers_data(recipe, root)
        .map_err(|_error| CoupledRefusal::BoundaryCoverage)?;
    let program_sites =
        factory_program_sites(initializers.iter().map(FieldInitializer::parts), &probes)
            .map_err(|_error| CoupledRefusal::BoundaryCoverage)?;
    check_factory_metadata(input, &projection, &program_sites)?;

    let mut census = BoundaryCensus::default();
    // These three definitions come from the checked factory projection, not a
    // second reachability analysis or an input-tree derivation of zero-arg roots.
    let definitions = once(root)
        .chain(projection.helpers.iter().map(|(_, target)| *target))
        .collect::<BTreeSet<_>>();
    for id in definitions {
        census.record_function(recipe, id)?;
    }
    let calls = projection
        .helpers
        .iter()
        .map(|(site, target)| ((site.function, site.lexical.clone()), *target))
        .collect::<BTreeMap<_, _>>();
    if census.expected_calls != calls {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    census.finish()
}

fn check_factory_metadata(
    input: &CoupledFactoryBounds,
    projection: &FactoryProjection,
    programs: &[FactoryProgramSites],
) -> Result<(), CoupledRefusal> {
    let factory = &input.factory;
    if factory.helpers.len() != projection.helpers.len()
        || factory
            .helpers
            .iter()
            .zip(&projection.helpers)
            .any(|(row, (site, target))| row.site != *site || row.target != *target)
        || factory.wrapper_map.site != projection.wrapper_map
        || factory.programs.len() != programs.len()
        || factory.programs.iter().zip(programs).any(|(row, source)| {
            row.field != source.field
                || row.program != source.program
                || row.initializer_probe != source.initializer_probe
                || row.constructor != source.constructor
                || row.completed_siblings != source.completed_siblings
        })
        || factory.completed_prefixes != factory_completed_prefixes(programs)
    {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    // Structural checks do not vanish at F=0; F never substitutes for V.
    let factories = input.population.factories;
    let root_entries = factories
        .checked_add(input.population.validations)
        .ok_or(CoupledRefusal::Overflow)?;
    let probe_count = u64::try_from(programs.len()).map_err(|_error| CoupledRefusal::Overflow)?;
    let initializer_checks = factories
        .checked_mul(probe_count)
        .ok_or(CoupledRefusal::Overflow)?;
    if input.root_entries_upper != root_entries
        || factory.entries_upper != factories
        || factory.helpers.iter().any(|row| row.upper != factories)
        || factory.wrapper_map.minimum != 0
        || factory.wrapper_map.maximum != factories
        || factory.initializer_checks_upper != initializer_checks
        || factory.programs.iter().any(|row| {
            row.initializer_checks_upper != factories || row.constructor_calls_upper != factories
        })
    {
        return Err(CoupledRefusal::BoundaryCoverage);
    }
    Ok(())
}

type BoundaryKey = (usize, Vec<usize>, BoundaryRole);
type StringPatterns = BTreeMap<(usize, Vec<usize>), Vec<(Pattern, bool)>>;

#[derive(Default)]
struct BoundaryCensus {
    expected_calls: BTreeMap<(usize, Vec<usize>), usize>,
    expected_sites: BTreeSet<BoundaryKey>,
    profiles: Vec<BoundaryProfile>,
    string_patterns: StringPatterns,
    callback_uses: BTreeMap<BoundaryKey, (Site, Vec<(Site, Binding)>)>,
}

impl BoundaryCensus {
    fn record_function(&mut self, recipe: &Recipe, id: usize) -> Result<(), CoupledRefusal> {
        let function = recipe
            .functions
            .get(&id)
            .ok_or(CoupledRefusal::BoundaryCoverage)?;
        operations::model::walk(&function.body, &mut |op| {
            if op.site.function != id {
                return Err(operations::Refusal::UnsupportedSource);
            }
            self.record(function, op)
        })
        .map_err(|_error| CoupledRefusal::BoundaryCoverage)
    }

    fn record(&mut self, function: &Function, op: &Op) -> Result<(), operations::Refusal> {
        if matches!(&op.kind, Kind::Value(Atom::Place))
            && !(op.value.declaration.is_none() && matches!(&op.value.origin, Origin::Static(_)))
        {
            for (scope, uses) in self.callback_uses.values_mut() {
                if op.site.function == scope.function
                    && op.site.lexical.starts_with(&scope.lexical)
                    && op.value.declaration.as_ref().is_none_or(|declaration| {
                        declaration.function != scope.function
                            || !declaration.lexical.starts_with(&scope.lexical)
                    })
                {
                    uses.push((op.site.clone(), op.value.clone()));
                }
            }
        }
        if let Kind::Choice { selector, arms } = &op.kind
            && matches!(
                &selector.kind,
                Kind::Primitive { lemma: Primitive::StringAccess, callee, .. }
                    if callee == "str::pattern_decision"
            )
            && self
                .string_patterns
                .insert(
                    (selector.site.function, selector.site.lexical.clone()),
                    arms.iter()
                        .map(|arm| (arm.pattern.clone(), arm.guard.is_some()))
                        .collect::<Vec<_>>(),
                )
                .is_some()
        {
            return Err(operations::Refusal::UnsupportedSource);
        }
        if let Kind::Call { target, .. } = &op.kind
            && self
                .expected_calls
                .insert((op.site.function, op.site.lexical.clone()), *target)
                .is_some()
        {
            return Err(operations::Refusal::UnsupportedSource);
        }
        self.record_profile(function, op)
    }

    fn record_profile(&mut self, function: &Function, op: &Op) -> Result<(), operations::Refusal> {
        // Keep this raw Kind census independent of the counting hook.
        let role = match &op.kind {
            Kind::Primitive { lemma, callee, .. } => BoundaryRole::Direct(*lemma, callee.clone()),
            Kind::Callback {
                protocol, callee, ..
            } => BoundaryRole::Callback(*protocol, callee.clone()),
            Kind::Iterate {
                protocol, callee, ..
            } => BoundaryRole::Iteration(*protocol, callee.clone()),
            Kind::Value(_)
            | Kind::Scope { .. }
            | Kind::Bind { .. }
            | Kind::Evaluate(..)
            | Kind::ScalarTest(..)
            | Kind::Choice { .. }
            | Kind::ShortCircuit(..)
            | Kind::Call { .. }
            | Kind::Service(_)
            | Kind::Construct { .. }
            | Kind::Exit(..) => return Ok(()),
        };
        if !self
            .expected_sites
            .insert((op.site.function, op.site.lexical.clone(), role.clone()))
        {
            return Err(operations::Refusal::UnsupportedSource);
        }
        if (matches!(&op.kind, Kind::Callback { .. })
            || matches!(&op.kind, Kind::Iterate { callee, .. } if callee == "Iterator::all"))
            && self
                .callback_uses
                .insert(
                    (op.site.function, op.site.lexical.clone(), role.clone()),
                    (coupled_child(&op.site, 1), Vec::new()),
                )
                .is_some()
        {
            return Err(operations::Refusal::UnsupportedSource);
        }
        self.profiles.push(boundary_profile(function, op, role)?);
        Ok(())
    }

    fn finish(mut self) -> Result<Vec<BoundaryProfile>, CoupledRefusal> {
        for profile in &mut self.profiles {
            if matches!(&profile.role, BoundaryRole::Callback(_, _))
                || matches!(&profile.role, BoundaryRole::Iteration(_, name) if name == "Iterator::all")
            {
                let (_, uses) = self
                    .callback_uses
                    .remove(&(
                        profile.site.function,
                        profile.site.lexical.clone(),
                        profile.role.clone(),
                    ))
                    .ok_or(CoupledRefusal::BoundaryCoverage)?;
                profile.callback_uses = Some(uses);
            }
            if matches!(
                &profile.role,
                BoundaryRole::Direct(Primitive::StringAccess, callee)
                    if callee == "str::pattern_decision"
            ) {
                profile.string_patterns = self
                    .string_patterns
                    .remove(&(profile.site.function, profile.site.lexical.clone()))
                    .ok_or(CoupledRefusal::BoundaryCoverage)?;
            }
        }
        if !self.string_patterns.is_empty() || !self.callback_uses.is_empty() {
            return Err(CoupledRefusal::BoundaryCoverage);
        }
        Ok(self.profiles)
    }
}

fn boundary_profile(
    function: &Function,
    op: &Op,
    role: BoundaryRole,
) -> Result<BoundaryProfile, operations::Refusal> {
    let (receiver, arguments, parameters, iteration_collection) = if let Kind::Primitive {
        receiver,
        arguments,
        ..
    } = &op.kind
    {
        (
            receiver.clone(),
            arguments
                .iter()
                .map(|argument| {
                    let literal = if let Kind::Value(atom) = &argument.kind
                        && !matches!(atom, Atom::Place)
                    {
                        Some(atom.clone())
                    } else {
                        None
                    };
                    (argument.value.clone(), literal)
                })
                .collect(),
            Vec::new(),
            None,
        )
    } else if let Kind::Callback {
        receiver,
        parameters,
        ..
    } = &op.kind
    {
        (Some(receiver.clone()), Vec::new(), parameters.clone(), None)
    } else if let Kind::Iterate {
        receiver,
        parameters,
        bound,
        ..
    } = &op.kind
    {
        (
            Some(receiver.clone()),
            Vec::new(),
            parameters.clone(),
            Some(bound.collection.ty.clone()),
        )
    } else {
        return Err(operations::Refusal::UnsupportedSource);
    };
    Ok(BoundaryProfile {
        source_function: function.identity.clone(),
        site: op.site.clone(),
        role,
        receiver,
        arguments,
        parameters,
        result: op.value.clone(),
        iteration_collection,
        string_patterns: Vec::new(),
        callback_uses: None,
    })
}

fn coupled_input_refusal(recipe: &Recipe, refusal: Refusal, root: usize) -> CoupledRefusal {
    match refusal {
        Refusal::LocalBinding(site) => CoupledRefusal::LocalBinding(site),
        Refusal::CallBinding(site) => CoupledRefusal::CallBinding(site),
        Refusal::IterationBinding(site) => CoupledRefusal::IterationBinding(site),
        Refusal::AtSource { site, cause } => CoupledRefusal::SourceRefusal {
            function: recipe
                .functions
                .get(&site.function)
                .map(|function| function.identity.clone()),
            site,
            cause,
        },
        Refusal::Source(cause) => CoupledRefusal::SourceRefusal {
            function: recipe
                .functions
                .get(&root)
                .map(|function| function.identity.clone()),
            site: Site {
                function: root,
                lexical: Vec::new(),
            },
            cause,
        },
        Refusal::Overflow => CoupledRefusal::Overflow,
    }
}

fn coupled_function(recipe: &Recipe, identity: &str) -> Option<usize> {
    let mut found = recipe
        .functions
        .iter()
        .filter(|(_, function)| function.identity == identity);
    let (id, _) = found.next()?;
    found.next().is_none().then_some(*id)
}

fn coupled_roots(recipe: &Recipe, marker: &str) -> Result<(usize, usize), CoupledRefusal> {
    let factory = coupled_function(recipe, &format!("{marker}::new_search_cache"))
        .ok_or(CoupledRefusal::RootBinding)?;
    let validation = coupled_function(recipe, &format!("{marker}::is_valid"))
        .ok_or(CoupledRefusal::RootBinding)?;
    if recipe.roots.len() != 2
        || recipe.roots.iter().copied().collect::<BTreeSet<_>>()
            != BTreeSet::from([factory, validation])
    {
        return Err(CoupledRefusal::RootBinding);
    }
    Ok((factory, validation))
}

fn coupled_initialization<'a>(
    recipe: &'a Recipe,
    marker: &str,
) -> Result<(usize, &'a [String]), CoupledRefusal> {
    let identity = format!("__{}_impl::initialize_regexes", marker.to_lowercase());
    let initializer = coupled_function(recipe, &identity).ok_or(CoupledRefusal::Initialization)?;
    let programs = recipe
        .initialization
        .get(&identity)
        .ok_or(CoupledRefusal::Initialization)?;
    if recipe.initialization.len() != 1
        || programs.iter().any(String::is_empty)
        || programs.iter().collect::<BTreeSet<_>>().len() != programs.len()
    {
        return Err(CoupledRefusal::Initialization);
    }
    Ok((initializer, programs))
}

fn coupled_source_calls(recipe: &Recipe) -> Result<(), CoupledRefusal> {
    for function in recipe.functions.values() {
        let mut first = None;
        operations::model::walk(&function.body, &mut |op| {
            if first.is_none()
                && let Kind::Primitive { source_calls, .. } = &op.kind
                && !source_calls.is_empty()
            {
                first = Some(op.site.clone());
            }
            Ok(())
        })
        .map_err(|_error| CoupledRefusal::OwnerBinding)?;
        if let Some(site) = first {
            return Err(CoupledRefusal::SourceCalls(site));
        }
    }
    Ok(())
}

struct FactoryProjection {
    helpers: Vec<(Site, usize)>,
    wrapper_map: Site,
}

fn coupled_calls(recipe: &Recipe, id: usize) -> Result<Vec<(Site, usize)>, CoupledRefusal> {
    let function = recipe
        .functions
        .get(&id)
        .ok_or(CoupledRefusal::OwnerBinding)?;
    let mut calls = Vec::new();
    operations::model::walk(&function.body, &mut |op| {
        if let Kind::Call { target, .. } = &op.kind {
            if op.site.function != id || !recipe.functions.contains_key(target) {
                return Err(operations::Refusal::UnclassifiedCall);
            }
            calls.push((op.site.clone(), *target));
        }
        Ok(())
    })
    .map_err(|_error| CoupledRefusal::OwnerBinding)?;
    Ok(calls)
}

// Metadata projection only: wrapper/guard/constructor interpretation remains
// in owner_schedule_data. The accepted wrapper and inner factory each call once.
fn factory_projection(
    recipe: &Recipe,
    root: usize,
    initializer: usize,
) -> Result<FactoryProjection, CoupledRefusal> {
    let outer = coupled_calls(recipe, root)?;
    let [(outer_site, inner)] = outer.as_slice() else {
        return Err(CoupledRefusal::OwnerBinding);
    };
    let calls = coupled_calls(recipe, *inner)?;
    let [(initializer_site, target)] = calls.as_slice() else {
        return Err(CoupledRefusal::OwnerBinding);
    };
    if *target != initializer {
        return Err(CoupledRefusal::OwnerBinding);
    }
    let function = recipe
        .functions
        .get(&root)
        .ok_or(CoupledRefusal::OwnerBinding)?;
    let mut maps = Vec::new();
    operations::model::walk(&function.body, &mut |op| {
        if let Kind::Callback {
            protocol: Primitive::ValueAccess,
            callee,
            ..
        } = &op.kind
            && callee == "Option::map"
        {
            maps.push(op.site.clone());
        }
        Ok(())
    })
    .map_err(|_error| CoupledRefusal::OwnerBinding)?;
    let [wrapper_map] = maps.as_slice() else {
        return Err(CoupledRefusal::OwnerBinding);
    };
    Ok(FactoryProjection {
        helpers: vec![
            (outer_site.clone(), *inner),
            (initializer_site.clone(), *target),
        ],
        wrapper_map: wrapper_map.clone(),
    })
}

fn coupled_child(site: &Site, ordinal: usize) -> Site {
    let mut child = site.clone();
    child.lexical.push(ordinal);
    child
}

fn initializer_parts(function: &Function) -> Result<(&Binding, &[Op]), CoupledRefusal> {
    let Kind::Scope {
        label: None,
        steps,
        locals,
    } = &function.body.kind
    else {
        return Err(CoupledRefusal::Initializer);
    };
    let Some((bind, tail)) = steps.split_first() else {
        return Err(CoupledRefusal::Initializer);
    };
    let Some((returned, checks)) = tail.split_last() else {
        return Err(CoupledRefusal::Initializer);
    };
    let Kind::Bind {
        pattern: Pattern::Binding(name),
        bindings,
        value,
    } = &bind.kind
    else {
        return Err(CoupledRefusal::Initializer);
    };
    let [ready] = bindings.as_slice() else {
        return Err(CoupledRefusal::Initializer);
    };
    let mut expected = value.value.clone();
    expected.place.clone_from(name);
    expected.declaration = Some(bind.site.clone());
    if !function.parameters.is_empty()
        || function.result != Ty::Bool
        || locals != bindings
        || ready != &expected
        || ready.ty != Ty::Bool
        || ready.borrowed
        || bind.value.ty != Ty::Unit
        || !matches!(&value.kind, Kind::Value(Atom::Bool(true)))
        || value.value.origin != Origin::Temporary(value.site.clone())
        || value.value.declaration.is_some()
        || bind.site != coupled_child(&function.body.site, 0)
        || value.site != coupled_child(&bind.site, 0)
        || returned.value != *ready
        || !matches!(&returned.kind, Kind::Value(Atom::Place))
        || returned.site
            != coupled_child(
                &function.body.site,
                steps
                    .len()
                    .checked_sub(1)
                    .ok_or(CoupledRefusal::Initializer)?,
            )
    {
        return Err(CoupledRefusal::Initializer);
    }
    Ok((ready, checks))
}

fn readiness_probe(result: &Op) -> Result<(String, Site), CoupledRefusal> {
    let Kind::Primitive {
        lemma: Primitive::ValueAccess,
        callee,
        receiver: Some(optional),
        arguments,
        source_calls,
    } = &result.kind
    else {
        return Err(CoupledRefusal::Initializer);
    };
    let [probe] = arguments.as_slice() else {
        return Err(CoupledRefusal::Initializer);
    };
    let Kind::Primitive {
        lemma: Primitive::Readiness,
        callee: probe_callee,
        receiver: Some(lazy),
        arguments: inputs,
        source_calls: probe_calls,
    } = &probe.kind
    else {
        return Err(CoupledRefusal::Initializer);
    };
    let [place] = inputs.as_slice() else {
        return Err(CoupledRefusal::Initializer);
    };
    let Ty::LazyRegex(program) = &lazy.ty else {
        return Err(CoupledRefusal::Initializer);
    };
    let mut expected_probe = lazy.clone();
    expected_probe.ty = Ty::Option(Box::new(Ty::Regex));
    let mut expected_result = expected_probe.clone();
    expected_result.ty = Ty::Bool;
    expected_result.borrowed = false;
    if callee != "Option(Regex)::is_some"
        || probe_callee != &format!("{:?}::as_ref", lazy.ty)
        || !source_calls.is_empty()
        || !probe_calls.is_empty()
        || !lazy.borrowed
        || lazy.declaration.is_some()
        || lazy.place != *program
        || lazy.origin != Origin::Static(program.clone())
        || place.value != *lazy
        || !matches!(&place.kind, Kind::Value(Atom::Place))
        || optional != &expected_probe
        || probe.value != expected_probe
        || result.value != expected_result
        || probe.site != coupled_child(&result.site, 0)
        || place.site != coupled_child(&probe.site, 0)
    {
        return Err(CoupledRefusal::Initializer);
    }
    Ok((program.clone(), probe.site.clone()))
}

fn initializer_probes(
    recipe: &Recipe,
    id: usize,
    programs: &[String],
) -> Result<BTreeMap<String, Site>, CoupledRefusal> {
    let function = recipe
        .functions
        .get(&id)
        .ok_or(CoupledRefusal::Initializer)?;
    if function.body.site.function != id {
        return Err(CoupledRefusal::Initializer);
    }
    let (ready, checks) = initializer_parts(function)?;
    if checks.len() != programs.len() {
        return Err(CoupledRefusal::Initializer);
    }
    let mut probes = BTreeMap::new();
    for (ordinal, check) in checks.iter().enumerate() {
        let Kind::Evaluate(Action::AndAssign(target), operands) = &check.kind else {
            return Err(CoupledRefusal::Initializer);
        };
        let [left, right] = operands.as_slice() else {
            return Err(CoupledRefusal::Initializer);
        };
        let index = ordinal.checked_add(1).ok_or(CoupledRefusal::Initializer)?;
        if target != ready
            || left.value != *ready
            || check.value.ty != Ty::Unit
            || !matches!(&left.kind, Kind::Value(Atom::Place))
            || check.site != coupled_child(&function.body.site, index)
            || left.site != coupled_child(&check.site, 0)
            || right.site != coupled_child(&check.site, 1)
        {
            return Err(CoupledRefusal::Initializer);
        }
        let (program, site) = readiness_probe(right)?;
        if !programs.contains(&program) || probes.insert(program, site).is_some() {
            return Err(CoupledRefusal::Initializer);
        }
    }
    // A bijection, not execution in the metadata map's sorted order. Each
    // recorded lexical site preserves its actual eager-probe position.
    Ok(probes)
}

struct FactoryProgramSites {
    field: String,
    program: String,
    initializer_probe: Site,
    constructor: Site,
    completed_siblings: Vec<String>,
}

fn factory_program_sites<'a>(
    initializers: impl Iterator<Item = (&'a str, &'a str, &'a Site, &'a [String])>,
    probes: &BTreeMap<String, Site>,
) -> Result<Vec<FactoryProgramSites>, CoupledRefusal> {
    initializers
        .map(|(field, program, constructor, prior)| {
            Ok(FactoryProgramSites {
                field: field.to_owned(),
                program: program.to_owned(),
                initializer_probe: probes
                    .get(program)
                    .ok_or(CoupledRefusal::Initializer)?
                    .clone(),
                constructor: constructor.clone(),
                completed_siblings: prior.to_vec(),
            })
        })
        .collect()
}

fn factory_completed_prefixes(programs: &[FactoryProgramSites]) -> Vec<Vec<String>> {
    programs
        .iter()
        .map(|row| row.completed_siblings.clone())
        .chain(once(programs.iter().map(|row| row.field.clone()).collect()))
        .collect()
}

#[derive(Debug, Eq, PartialEq)]
enum Refusal {
    Source(operations::Refusal),
    AtSource {
        site: Site,
        cause: operations::Refusal,
    },
    LocalBinding(Site),
    IterationBinding(Site),
    CallBinding(Site),
    Overflow,
}

impl From<operations::Refusal> for Refusal {
    fn from(refusal: operations::Refusal) -> Self {
        Self::Source(refusal)
    }
}

#[derive(Clone, Eq, PartialEq)]
struct InputNode {
    root: usize,
    // Each entry is one authenticated child iteration, not an origin label.
    members: Vec<usize>,
}

#[derive(Clone, Eq, PartialEq)]
enum Provenance {
    Input(InputNode),
    Cache(Origin),
    Boolean,
    // Payloads and keys are authenticated borrows, never Value children.
    Scalar,
    Regex(String),
}

type ProvenanceBindings = [(Binding, Provenance)];

struct MemberAxis {
    identity: usize,
    node: InputNode,
    cap: u64,
}

#[derive(Clone, Default)]
struct Occurrences {
    constant: u64,
    by_depth: BTreeMap<(usize, usize), u64>,
}

impl Occurrences {
    fn scaled(mut self, factor: u64) -> Result<Self, Refusal> {
        self.constant = self.constant.checked_mul(factor).ok_or(Refusal::Overflow)?;
        for count in self.by_depth.values_mut() {
            *count = count.checked_mul(factor).ok_or(Refusal::Overflow)?;
        }
        Ok(self)
    }

    fn combine(&mut self, other: Self) -> Result<(), Refusal> {
        self.constant = self
            .constant
            .checked_add(other.constant)
            .ok_or(Refusal::Overflow)?;
        for (key, count) in other.by_depth {
            let prior = self.by_depth.entry(key).or_default();
            *prior = prior.checked_add(count).ok_or(Refusal::Overflow)?;
        }
        Ok(())
    }

    fn coefficient(&self) -> Result<SourceBoundCoeff, Refusal> {
        // Distinct depths partition one borrowed tree. Separate source passes
        // at the same depth add; they are never declared disjoint by label.
        let mut roots = BTreeMap::<usize, u64>::new();
        for (&(root, _depth), &count) in &self.by_depth {
            let maximum = roots.entry(root).or_default();
            *maximum = (*maximum).max(count);
        }
        let nodes = roots.values().try_fold(0_u64, |sum, count| {
            sum.checked_add(*count).ok_or(Refusal::Overflow)
        })?;
        Ok(SourceBoundCoeff {
            constant: self.constant,
            nodes,
        })
    }
}

struct CallOccurrences {
    binding: CallBound,
    occurrences: Occurrences,
}

struct SearchOccurrences {
    site: Site,
    program: String,
    field: String,
    occurrences: Occurrences,
}

#[derive(Clone, Copy)]
enum OwnEvent {
    SourceVisit,
    ControlVisit,
    ScalarComparison,
}

#[derive(Default)]
struct OwnOccurrences {
    source_visits: Occurrences,
    control_visits: Occurrences,
    scalar_comparisons: Occurrences,
}

impl OwnOccurrences {
    fn record(&mut self, event: OwnEvent, occurrences: Occurrences) -> Result<(), Refusal> {
        let slot = match event {
            OwnEvent::SourceVisit => &mut self.source_visits,
            OwnEvent::ControlVisit => &mut self.control_visits,
            OwnEvent::ScalarComparison => &mut self.scalar_comparisons,
        };
        slot.combine(occurrences)
    }

    fn coefficients(self) -> Result<OwnSourceBounds, Refusal> {
        Ok(OwnSourceBounds {
            source_visits: self.source_visits.coefficient()?,
            control_visits: self.control_visits.coefficient()?,
            scalar_comparisons: self.scalar_comparisons.coefficient()?,
        })
    }
}

struct BoundaryOccurrences {
    site: Site,
    role: BoundaryRole,
    occurrences: Occurrences,
}

struct IteratorOccurrences {
    site: Site,
    callee: String,
    collection: IteratorCollection,
    traversals: Occurrences,
    successful_advances: Occurrences,
}

struct PartitionAnalysis {
    input: SourceBounds,
    searches: Vec<SearchOccurrences>,
    boundaries: Vec<BoundaryOccurrences>,
    iterator_sites: Vec<IteratorOccurrences>,
    own_source: Result<OwnSourceBounds, Refusal>,
}

struct Deriver<'a> {
    recipe: &'a Recipe,
    programs: &'a [ProgramFactoryBound],
    child_cap: u64,
    active_functions: BTreeSet<usize>,
    active_members: Vec<MemberAxis>,
    next_member: usize,
    calls: Vec<CallOccurrences>,
    searches: Vec<SearchOccurrences>,
    boundaries: Vec<BoundaryOccurrences>,
    iterator_sites: Vec<IteratorOccurrences>,
    own_source: Result<OwnOccurrences, Refusal>,
    callbacks: Occurrences,
    labels: Vec<String>,
}

fn parameters<'a>(
    function: &'a Function,
    id: usize,
    site: &Site,
) -> Result<&'a [Binding], Refusal> {
    let supported = match (function.parameters.as_slice(), &function.result) {
        ([input], Ty::Bool) => input.ty == Ty::Value,
        ([input, cache], Ty::Bool) => {
            matches!(input.ty, Ty::Value | Ty::String) && matches!(&cache.ty, Ty::Cache(_))
        }
        ([cache], Ty::Unit) => matches!(&cache.ty, Ty::Cache(_)),
        _ => false,
    };
    if !supported
        || function.body.site
            != (Site {
                function: id,
                lexical: vec![0],
            })
    {
        return Err(Refusal::CallBinding(site.clone()));
    }
    for (ordinal, parameter) in function.parameters.iter().enumerate() {
        if !parameter.borrowed
            || parameter.declaration.is_some()
            || parameter.origin
                != (Origin::Parameter {
                    function: id,
                    ordinal,
                })
        {
            return Err(Refusal::CallBinding(site.clone()));
        }
    }
    Ok(&function.parameters)
}

fn bound_value(bindings: &ProvenanceBindings, binding: &Binding) -> Option<Provenance> {
    bindings
        .iter()
        .rev()
        .find(|(known, _)| known.place == binding.place)
        .and_then(|(known, value)| (known == binding).then(|| value.clone()))
}

fn input_node(bindings: &ProvenanceBindings, binding: &Binding) -> Option<InputNode> {
    match bound_value(bindings, binding)? {
        Provenance::Input(node) => Some(node),
        Provenance::Cache(_) | Provenance::Boolean | Provenance::Scalar | Provenance::Regex(_) => {
            None
        }
    }
}

// Field types come from the canonical lowerer's declaration lookup. Here the
// entire evaluated place must agree with the caller's already-bound lineage.
// Cache fields and borrows never introduce an input-tree member.
fn argument_value(op: &Op, bindings: &ProvenanceBindings) -> Option<Provenance> {
    match &op.kind {
        Kind::Value(Atom::Place) => bound_value(bindings, &op.value),
        Kind::Evaluate(Action::Borrow { mutable: true }, values) => {
            let [value] = values.as_slice() else {
                return None;
            };
            let mut expected = value.value.clone();
            expected.borrowed = true;
            if op.value != expected || !matches!(&op.value.ty, Ty::Cache(_)) {
                return None;
            }
            match argument_value(value, bindings)? {
                Provenance::Cache(origin) => Some(Provenance::Cache(origin)),
                Provenance::Input(_)
                | Provenance::Boolean
                | Provenance::Scalar
                | Provenance::Regex(_) => None,
            }
        }
        Kind::Evaluate(Action::Field(member), values) => {
            let [base] = values.as_slice() else {
                return None;
            };
            if !matches!(&base.value.ty, Ty::Cache(_)) || !matches!(&op.value.ty, Ty::Cache(_)) {
                return None;
            }
            let expected = Binding {
                ty: op.value.ty.clone(),
                place: format!("{}.{member}", base.value.place),
                borrowed: base.value.borrowed,
                origin: Origin::Projection {
                    base: Box::new(base.value.origin.clone()),
                    member: member.clone(),
                },
                declaration: None,
            };
            if op.value != expected {
                return None;
            }
            let Provenance::Cache(origin) = argument_value(base, bindings)? else {
                return None;
            };
            Some(Provenance::Cache(Origin::Projection {
                base: Box::new(origin),
                member: member.clone(),
            }))
        }
        Kind::Primitive {
            lemma,
            callee,
            receiver: Some(receiver),
            arguments,
            source_calls,
        } if *lemma == Primitive::StringAccess
            && callee == "String::as_str"
            && source_calls.is_empty() =>
        {
            let [argument] = arguments.as_slice() else {
                return None;
            };
            let mut expected = receiver.clone();
            expected.declaration = None;
            (argument.value == *receiver
                && op.value == expected
                && argument_value(argument, bindings) == Some(Provenance::Scalar))
            .then_some(Provenance::Scalar)
        }
        Kind::Value(_)
        | Kind::Scope { .. }
        | Kind::Bind { .. }
        | Kind::Evaluate(_, _)
        | Kind::ScalarTest(_, _)
        | Kind::Choice { .. }
        | Kind::ShortCircuit(_, _)
        | Kind::Call { .. }
        | Kind::Service(_)
        | Kind::Iterate { .. }
        | Kind::Callback { .. }
        | Kind::Construct { .. }
        | Kind::Exit(_, _)
        | Kind::Primitive { .. } => None,
    }
}

fn evaluated_arguments(
    site: &Site,
    parameters: &[Binding],
    arguments: &[Binding],
    evaluation: &[Op],
    bindings: &ProvenanceBindings,
) -> Option<Vec<Provenance>> {
    if arguments.len() != parameters.len() || evaluation.len() != parameters.len() {
        return None;
    }
    let mut values = Vec::new();
    for (ordinal, ((formal, argument), expression)) in
        parameters.iter().zip(arguments).zip(evaluation).enumerate()
    {
        if !expression_site(&expression.site, &coupled_child(site, ordinal))
            || argument != &expression.value
            || argument.ty != formal.ty
            || !argument.borrowed
        {
            return None;
        }
        let value = argument_value(expression, bindings)?;
        if !matches!(
            (&formal.ty, &value),
            (Ty::Value, Provenance::Input(_))
                | (Ty::Cache(_), Provenance::Cache(_))
                | (Ty::String, Provenance::Scalar)
        ) {
            return None;
        }
        values.push(value);
    }
    Some(values)
}

fn root_values(recipe: &Recipe, root: usize, site: &Site) -> Result<Vec<Provenance>, Refusal> {
    let function = recipe
        .functions
        .get(&root)
        .ok_or_else(|| Refusal::AtSource {
            site: site.clone(),
            cause: operations::Refusal::UnclassifiedCall,
        })?;
    parameters(function, root, site)?
        .iter()
        .map(|parameter| match &parameter.ty {
            Ty::Value => Ok(Provenance::Input(InputNode {
                root,
                members: Vec::new(),
            })),
            Ty::Cache(_) => Ok(Provenance::Cache(parameter.origin.clone())),
            Ty::String
            | Ty::Number
            | Ty::Bool
            | Ty::Scalar
            | Ty::Map
            | Ty::Array
            | Ty::Regex
            | Ty::Input
            | Ty::LazyRegex(_)
            | Ty::Option(_)
            | Ty::Iterator(_)
            | Ty::Tuple(_)
            | Ty::Callback(_)
            | Ty::Named(_)
            | Ty::Unit => Err(Refusal::CallBinding(site.clone())),
        })
        .collect()
}

struct Traversal<'a> {
    parameters: &'a [Binding],
    evaluation: &'a Op,
    body: &'a Op,
    parent: InputNode,
    collection: &'a Binding,
}

fn iterator_matches(evaluation: &Op, bound: &IterationBound, receiver: &Binding) -> bool {
    let (expected, element) = match (&bound.collection.ty, &bound.element) {
        (Ty::Array, Ty::Value) => ("Array::iter", Ty::Value),
        (Ty::Map, Ty::Value) => ("Map::values", Ty::Value),
        (Ty::Map, Ty::String) => ("Map::keys", Ty::String),
        (Ty::Map, Ty::Tuple(types)) if types == &[Ty::String, Ty::Value] => {
            ("Map::iter", Ty::Tuple(vec![Ty::String, Ty::Value]))
        }
        _ => return false,
    };
    let collection = &bound.collection;
    let Kind::Primitive {
        lemma,
        callee,
        receiver: Some(actual),
        arguments,
        source_calls,
    } = &evaluation.kind
    else {
        return false;
    };
    let [argument] = arguments.as_slice() else {
        return false;
    };
    *lemma == Primitive::IteratorProtocol
        && callee == expected
        && bound.element == element
        && source_calls.is_empty()
        && actual == collection
        && argument.value == *collection
        && matches!(&argument.kind, Kind::Value(Atom::Place))
        && receiver == &evaluation.value
        && receiver.ty == Ty::Iterator(Box::new(element))
        && receiver.borrowed
        && receiver.origin == collection.origin
        && receiver.place == collection.place
        && receiver.declaration.is_none()
}

fn member_matches(parameter: &Binding, ty: &Ty, origin: &Origin, declaration: &Site) -> bool {
    parameter.ty == *ty
        && parameter.borrowed
        && parameter.declaration.as_ref() == Some(declaration)
        && parameter.origin == *origin
}

fn value_parameter<'a>(
    parameters: &'a [Binding],
    declaration: &Site,
    collection: &Binding,
) -> Option<&'a Binding> {
    let member = Origin::Projection {
        base: Box::new(collection.origin.clone()),
        member: "member".to_owned(),
    };
    match (&collection.ty, parameters) {
        (Ty::Array | Ty::Map, [value])
            if member_matches(value, &Ty::Value, &member, declaration) =>
        {
            Some(value)
        }
        (Ty::Map, [key]) if member_matches(key, &Ty::String, &member, declaration) => Some(key),
        (Ty::Map, [key, value]) => {
            let mut key_site = declaration.clone();
            key_site.lexical.push(0);
            let mut value_site = declaration.clone();
            value_site.lexical.push(1);
            let key_origin = Origin::Projection {
                base: Box::new(member.clone()),
                member: "0".to_owned(),
            };
            let value_origin = Origin::Projection {
                base: Box::new(member),
                member: "1".to_owned(),
            };
            // The key is checked, but only the Value slot acquires tree provenance.
            (member_matches(key, &Ty::String, &key_origin, &key_site)
                && member_matches(value, &Ty::Value, &value_origin, &value_site))
            .then_some(value)
        }
        _ => None,
    }
}

fn traversal<'a>(op: &'a Op, bindings: &ProvenanceBindings) -> Result<Traversal<'a>, Refusal> {
    let Kind::Iterate {
        protocol,
        callee,
        stop,
        none_on_exhaustion,
        bound,
        receiver,
        parameters,
        body,
        evaluation,
    } = &op.kind
    else {
        return Err(unsupported(op));
    };
    let refusal = || Refusal::IterationBinding(op.site.clone());
    let mut body_site = op.site.clone();
    body_site.lexical.push(1);
    if *protocol != Primitive::IteratorProtocol
        || !matches!(
            (callee.as_str(), stop, &op.value.ty),
            ("Iterator::all", StopRule::FirstFalseOrExhaustion, Ty::Bool)
                | ("Iterator::next/for", StopRule::BreakOrExhaustion, Ty::Unit)
        )
        || !*none_on_exhaustion
        || !bound.collection.borrowed
        || !iterator_matches(evaluation, bound, receiver)
        || !expression_site(&body.site, &body_site)
    {
        return Err(refusal());
    }
    value_parameter(parameters, &body_site, &bound.collection).ok_or_else(refusal)?;
    let parent = input_node(bindings, &bound.collection).ok_or_else(refusal)?;
    Ok(Traversal {
        parameters,
        evaluation,
        body,
        parent,
        collection: &bound.collection,
    })
}

impl Deriver<'_> {
    // Refuse only the failed numeric component. Source/binding checks continue
    // in this same walk; an overflow never becomes a zero or masks search work.
    fn record_own(&mut self, event: OwnEvent, next: Result<Occurrences, Refusal>) {
        let Ok(own) = &mut self.own_source else {
            return;
        };
        if let Err(error) = next.and_then(|occurrences| own.record(event, occurrences)) {
            self.own_source = Err(error);
        }
    }

    fn own_entry(&mut self, event: OwnEvent, repeats: usize) {
        if self.own_source.is_err() {
            return;
        }
        let next = u64::try_from(repeats)
            .map_err(|_error| Refusal::Overflow)
            .and_then(|factor| self.occurrences()?.scaled(factor));
        self.record_own(event, next);
    }

    fn record_boundary(&mut self, op: &Op, occurrences: Occurrences) -> Result<(), Refusal> {
        let role = match &op.kind {
            Kind::Primitive { lemma, callee, .. } => BoundaryRole::Direct(*lemma, callee.clone()),
            Kind::Callback {
                protocol, callee, ..
            } => BoundaryRole::Callback(*protocol, callee.clone()),
            Kind::Iterate {
                protocol, callee, ..
            } => BoundaryRole::Iteration(*protocol, callee.clone()),
            Kind::Value(_)
            | Kind::Scope { .. }
            | Kind::Bind { .. }
            | Kind::Evaluate(..)
            | Kind::ScalarTest(..)
            | Kind::Choice { .. }
            | Kind::ShortCircuit(..)
            | Kind::Call { .. }
            | Kind::Service(_)
            | Kind::Construct { .. }
            | Kind::Exit(..) => return Err(unsupported(op)),
        };
        if let Some(prior) = self
            .boundaries
            .iter_mut()
            .find(|row| row.site == op.site && row.role == role)
        {
            prior.occurrences.combine(occurrences)?;
        } else {
            self.boundaries.push(BoundaryOccurrences {
                site: op.site.clone(),
                role,
                occurrences,
            });
        }
        Ok(())
    }

    fn occurrences(&self) -> Result<Occurrences, Refusal> {
        let Some(deepest) = self
            .active_members
            .iter()
            .max_by_key(|axis| axis.node.members.len())
        else {
            return Ok(Occurrences {
                constant: 1,
                ..Occurrences::default()
            });
        };
        // The selected node fixes the indices on its path. Only other active
        // axes rescan: each retains its own array or key-funded map ceiling.
        let mut multiplicity = 1_u64;
        for axis in &self.active_members {
            if !deepest.node.members.contains(&axis.identity) {
                multiplicity = multiplicity
                    .checked_mul(axis.cap)
                    .ok_or(Refusal::Overflow)?;
            }
        }
        Ok(Occurrences {
            constant: 0,
            by_depth: BTreeMap::from([(
                (deepest.node.root, deepest.node.members.len()),
                multiplicity,
            )]),
        })
    }

    fn enter(&mut self, id: usize, values: Vec<Provenance>, site: &Site) -> Result<(), Refusal> {
        let recipe = self.recipe;
        let function = recipe.functions.get(&id).ok_or_else(|| Refusal::AtSource {
            site: site.clone(),
            cause: operations::Refusal::UnclassifiedCall,
        })?;
        let parameters = parameters(function, id, site)?;
        if parameters.len() != values.len() {
            return Err(Refusal::CallBinding(site.clone()));
        }
        let bindings: Vec<_> = parameters.iter().cloned().zip(values).collect();
        if !self.active_functions.insert(id) {
            return Err(Refusal::AtSource {
                site: site.clone(),
                cause: operations::Refusal::MissingDecreasingMeasure,
            });
        }
        let result = self.visit(&function.body, &bindings);
        self.active_functions.remove(&id);
        result
    }

    fn call(&mut self, op: &Op, bindings: &ProvenanceBindings) -> Result<(), Refusal> {
        let Kind::Call {
            target,
            arguments,
            evaluation,
        } = &op.kind
        else {
            return Err(unsupported(op));
        };
        let recipe = self.recipe;
        let function = recipe
            .functions
            .get(target)
            .ok_or_else(|| Refusal::AtSource {
                site: op.site.clone(),
                cause: operations::Refusal::UnclassifiedCall,
            })?;
        let parameters = parameters(function, *target, &op.site)?;
        let values = evaluated_arguments(&op.site, parameters, arguments, evaluation, bindings)
            .ok_or_else(|| Refusal::CallBinding(op.site.clone()))?;
        for expression in evaluation {
            self.visit(expression, bindings)?;
        }
        let parameter = parameters
            .first()
            .ok_or_else(|| Refusal::CallBinding(op.site.clone()))?;
        let argument = arguments
            .first()
            .ok_or_else(|| Refusal::CallBinding(op.site.clone()))?;
        // One row counts this call site; every formal ordinal was checked above.
        let binding = CallBound {
            site: op.site.clone(),
            target: *target,
            formal_ordinal: 0,
            formal: parameter.clone(),
            actual: argument.clone(),
            per_attempt: SourceBoundCoeff {
                constant: 0,
                nodes: 0,
            },
        };
        let occurrences = self.occurrences()?;
        if let Some(prior) = self
            .calls
            .iter_mut()
            .find(|prior| prior.binding.site == op.site)
        {
            if prior.binding != binding {
                return Err(Refusal::CallBinding(op.site.clone()));
            }
            prior.occurrences.combine(occurrences)?;
        } else {
            self.calls.push(CallOccurrences {
                binding,
                occurrences,
            });
        }
        self.enter(*target, values, &op.site)
    }

    fn choice(&mut self, op: &Op, bindings: &ProvenanceBindings) -> Result<(), Refusal> {
        let Kind::Choice { selector, arms } = &op.kind else {
            return Err(unsupported(op));
        };
        if arms
            .iter()
            .any(|arm| arm.guard.is_some() && matches!(&arm.pattern, Pattern::Or(_)))
        {
            return Err(unsupported(op));
        }
        self.visit(selector, bindings)?;
        let decisions = choice_decisions(selector, arms)
            .map_err(|cause| Refusal::AtSource {
                site: op.site.clone(),
                cause,
            })?
            .ok_or_else(|| unsupported(op))?;
        self.own_entry(OwnEvent::ControlVisit, decisions.controls);
        self.own_entry(OwnEvent::ScalarComparison, decisions.scalar_tests);
        for (ordinal, arm) in arms.iter().enumerate() {
            let mut branch = bindings.to_vec();
            match &arm.pattern {
                Pattern::Variant(name, fields)
                    if payload_type(name).is_some()
                        && matches!(fields.as_slice(), [Pattern::Binding(_)]) =>
                {
                    branch.push(container_binding(
                        op, selector, arm, ordinal, bindings, name, fields,
                    )?);
                }
                pattern if nonbinding_pattern(pattern, selector) => {}
                Pattern::Wild
                | Pattern::Literal(_)
                | Pattern::Binding(_)
                | Pattern::Variant(_, _)
                | Pattern::Tuple(_)
                | Pattern::Or(_) => return Err(unsupported(op)),
            }
            // Every failed guard can precede the selected arm. Its decision
            // and complete prefix remain additive, not an exclusive body.
            if let Some(guard) = &arm.guard {
                self.own_entry(OwnEvent::ControlVisit, 1);
                self.visit(guard, &branch)?;
            }
            self.visit(&arm.body, &branch)?;
        }
        Ok(())
    }

    fn iteration(&mut self, op: &Op, bindings: &ProvenanceBindings) -> Result<(), Refusal> {
        let Traversal {
            parameters,
            evaluation,
            body,
            parent: mut node,
            collection,
        } = traversal(op, bindings)?;
        let mut entries = self.occurrences()?;
        self.visit(evaluation, bindings)?;
        let member = self.next_member;
        self.next_member = member.checked_add(1).ok_or(Refusal::Overflow)?;
        node.members.push(member);
        // Object entries fund both a key and a value in the existing J count.
        let cap = match &collection.ty {
            Ty::Array => self.child_cap,
            Ty::Map => self.child_cap.checked_div(2).ok_or(Refusal::Overflow)?,
            Ty::Value
            | Ty::String
            | Ty::Number
            | Ty::Bool
            | Ty::Scalar
            | Ty::Regex
            | Ty::Input
            | Ty::Cache(_)
            | Ty::LazyRegex(_)
            | Ty::Option(_)
            | Ty::Iterator(_)
            | Ty::Tuple(_)
            | Ty::Callback(_)
            | Ty::Named(_)
            | Ty::Unit => return Err(Refusal::IterationBinding(op.site.clone())),
        };
        self.active_members.push(MemberAxis {
            identity: member,
            node: node.clone(),
            cap,
        });
        let occurrences = self.occurrences()?;
        self.record_iterator_work(op, &collection.ty, entries.clone(), occurrences.clone())?;
        self.callbacks.combine(occurrences.clone())?;
        if matches!(&op.kind, Kind::Iterate { callee, .. } if callee == "Iterator::next/for") {
            entries.combine(occurrences)?;
            self.record_own(OwnEvent::ControlVisit, Ok(entries.clone()));
        }
        self.record_boundary(op, entries)?;
        let mut nested = bindings.to_vec();
        for parameter in parameters {
            let provenance = if parameter.ty == Ty::Value {
                Provenance::Input(node.clone())
            } else {
                Provenance::Scalar
            };
            nested.push((parameter.clone(), provenance));
        }
        let result = self.visit(body, &nested);
        self.active_members.pop();
        result
    }

    fn record_iterator_work(
        &mut self,
        op: &Op,
        collection_type: &Ty,
        traversals: Occurrences,
        successful_advances: Occurrences,
    ) -> Result<(), Refusal> {
        let Kind::Iterate {
            protocol, callee, ..
        } = &op.kind
        else {
            return Err(unsupported(op));
        };
        let collection = match collection_type {
            Ty::Array => IteratorCollection::Array,
            Ty::Map => IteratorCollection::Map,
            Ty::Value
            | Ty::String
            | Ty::Number
            | Ty::Bool
            | Ty::Scalar
            | Ty::Regex
            | Ty::Input
            | Ty::Cache(_)
            | Ty::LazyRegex(_)
            | Ty::Option(_)
            | Ty::Iterator(_)
            | Ty::Tuple(_)
            | Ty::Callback(_)
            | Ty::Named(_)
            | Ty::Unit => return Err(Refusal::IterationBinding(op.site.clone())),
        };
        if *protocol != Primitive::IteratorProtocol
            || !matches!(callee.as_str(), "Iterator::all" | "Iterator::next/for")
        {
            return Err(unsupported(op));
        }
        if let Some(prior) = self
            .iterator_sites
            .iter_mut()
            .find(|row| row.site == op.site)
        {
            if prior.callee != *callee || prior.collection != collection {
                return Err(Refusal::IterationBinding(op.site.clone()));
            }
            prior.traversals.combine(traversals)?;
            prior.successful_advances.combine(successful_advances)?;
        } else {
            self.iterator_sites.push(IteratorOccurrences {
                site: op.site.clone(),
                callee: callee.clone(),
                collection,
                traversals,
                successful_advances,
            });
        }
        Ok(())
    }

    fn sequence(&mut self, values: &[Op], bindings: &ProvenanceBindings) -> Result<(), Refusal> {
        for value in values {
            self.visit(value, bindings)?;
        }
        Ok(())
    }

    // This is a 0/1 callback under the existing occurrence, not a JSON child
    // iterator. Its protocol/search work is still an outstanding duty.
    fn regex_callback(&mut self, op: &Op, bindings: &ProvenanceBindings) -> Result<(), Refusal> {
        let Kind::Callback {
            protocol: Primitive::ValueAccess,
            callee,
            receiver,
            parameters,
            body,
            evaluation,
        } = &op.kind
        else {
            return Err(unsupported(op));
        };
        let Kind::Primitive {
            lemma: Primitive::Readiness,
            callee: readiness,
            receiver: Some(storage),
            arguments,
            source_calls,
        } = &evaluation.kind
        else {
            return Err(unsupported(op));
        };
        let (Ty::LazyRegex(program), [parameter], [argument]) =
            (&storage.ty, parameters.as_slice(), arguments.as_slice())
        else {
            return Err(unsupported(op));
        };
        let expected_storage = Binding {
            ty: Ty::LazyRegex(program.clone()),
            place: program.clone(),
            borrowed: true,
            origin: Origin::Static(program.clone()),
            declaration: None,
        };
        let expected_receiver = Binding {
            ty: Ty::Option(Box::new(Ty::Regex)),
            ..expected_storage.clone()
        };
        let expected_parameter = Binding {
            ty: Ty::Regex,
            place: parameter.place.clone(),
            borrowed: true,
            origin: Origin::Projection {
                base: Box::new(expected_storage.origin.clone()),
                member: "Some".to_owned(),
            },
            declaration: Some(coupled_child(&op.site, 1)),
        };
        if callee != "Option::is_some_and"
            || readiness != &format!("{:?}::as_ref", storage.ty)
            || !source_calls.is_empty()
            || !self.programs.iter().any(|row| row.program == *program)
            || *storage != expected_storage
            || argument.value != expected_storage
            || !matches!(&argument.kind, Kind::Value(Atom::Place))
            || !expression_site(&argument.site, &coupled_child(&evaluation.site, 0))
            || *receiver != expected_receiver
            || evaluation.value != expected_receiver
            || *parameter != expected_parameter
            || parameter.place.is_empty()
            || !expression_site(&evaluation.site, &coupled_child(&op.site, 0))
            || !expression_site(&body.site, &coupled_child(&op.site, 1))
        {
            return Err(Refusal::CallBinding(op.site.clone()));
        }
        self.visit(evaluation, bindings)?;
        let mut nested = bindings.to_vec();
        nested.push((parameter.clone(), Provenance::Regex(program.clone())));
        let occurrences = self.occurrences()?;
        self.record_boundary(op, occurrences)?;
        self.visit(body, &nested)
    }

    fn regex_search(&mut self, op: &Op, bindings: &ProvenanceBindings) -> Result<(), Refusal> {
        let Kind::Primitive {
            receiver: Some(receiver),
            arguments,
            ..
        } = &op.kind
        else {
            return Err(unsupported(op));
        };
        let Some(Provenance::Regex(program)) = bound_value(bindings, receiver) else {
            return Err(unsupported(op));
        };
        let [regex, cache, input] = arguments.as_slice() else {
            return Err(unsupported(op));
        };
        let Some(row) = self.programs.iter().find(|row| row.program == program) else {
            return Err(unsupported(op));
        };
        let Some(Provenance::Cache(Origin::Projection { member, .. })) =
            argument_value(cache, bindings)
        else {
            return Err(Refusal::CallBinding(op.site.clone()));
        };
        if regex.value != *receiver
            || !expression_site(&regex.site, &coupled_child(&op.site, 0))
            || !expression_site(&cache.site, &coupled_child(&op.site, 1))
            || !expression_site(&input.site, &coupled_child(&op.site, 2))
            || member != row.field
            || !borrowed_search_input(input, bindings)
        {
            return Err(Refusal::CallBinding(op.site.clone()));
        }
        let field = row.field.clone();
        let occurrences = self.occurrences()?;
        if let Some(prior) = self.searches.iter_mut().find(|prior| prior.site == op.site) {
            if prior.program != program || prior.field != field {
                return Err(Refusal::CallBinding(op.site.clone()));
            }
            prior.occurrences.combine(occurrences)?;
        } else {
            self.searches.push(SearchOccurrences {
                site: op.site.clone(),
                program,
                field,
                occurrences,
            });
        }
        Ok(())
    }

    fn scope(&mut self, op: &Op, bindings: &ProvenanceBindings) -> Result<(), Refusal> {
        let Kind::Scope {
            label: scope_label,
            steps,
            locals,
        } = &op.kind
        else {
            return Err(unsupported(op));
        };
        if let Some(active_label) = scope_label
            && (active_label.is_empty()
                || self.labels.contains(active_label)
                || op.value.ty != Ty::Bool)
        {
            return Err(unsupported(op));
        }
        let declared: Vec<_> = steps
            .iter()
            .filter_map(|step| {
                if let Kind::Bind {
                    bindings: declared_bindings,
                    ..
                } = &step.kind
                {
                    Some(declared_bindings.as_slice())
                } else {
                    None
                }
            })
            .flatten()
            .collect();
        if !declared.iter().copied().eq(locals) || !scope_sites(op, steps) {
            return Err(Refusal::LocalBinding(op.site.clone()));
        }
        if op.value.ty == Ty::Bool && steps.last().is_none_or(|tail| tail.value.ty != Ty::Bool) {
            return Err(Refusal::LocalBinding(op.site.clone()));
        }
        let mut nested = bindings.to_vec();
        if let Some(active_label) = scope_label {
            self.labels.push(active_label.clone());
        }
        for step in steps {
            if matches!(&step.kind, Kind::Bind { .. }) {
                self.bind_local(step, &mut nested)?;
            } else {
                self.visit(step, &nested)?;
            }
        }
        if scope_label.is_some() {
            self.labels.pop();
        }
        Ok(())
    }

    fn bind_local(
        &mut self,
        op: &Op,
        active: &mut Vec<(Binding, Provenance)>,
    ) -> Result<(), Refusal> {
        let Kind::Bind {
            pattern,
            bindings,
            value,
        } = &op.kind
        else {
            return Err(unsupported(op));
        };
        let (Pattern::Binding(name), [binding]) = (pattern, bindings.as_slice()) else {
            return Err(unsupported(op));
        };
        if binding.ty != value.value.ty || !matches!(binding.ty, Ty::Bool | Ty::String) {
            return Err(unsupported(op));
        }
        let mut expected = value.value.clone();
        expected.place.clone_from(name);
        expected.declaration = Some(op.site.clone());
        if binding != &expected
            || (binding.ty == Ty::Bool && binding.borrowed)
            || name.is_empty()
            || !expression_site(&value.site, &coupled_child(&op.site, 0))
            || !temporary(op, &Ty::Unit)
        {
            return Err(Refusal::LocalBinding(op.site.clone()));
        }
        // Scope handles these directly, rather than through visit().
        self.own_entry(OwnEvent::SourceVisit, 1);
        self.visit(value, active)?;
        let provenance = if binding.ty == Ty::Bool {
            Provenance::Boolean
        } else {
            argument_value(value, active).ok_or_else(|| Refusal::LocalBinding(op.site.clone()))?
        };
        active.push((binding.clone(), provenance));
        Ok(())
    }

    fn evaluate(&mut self, op: &Op, bindings: &ProvenanceBindings) -> Result<(), Refusal> {
        let Kind::Evaluate(action, values) = &op.kind else {
            return Err(unsupported(op));
        };
        match action {
            Action::CastScalar => self.scalar_cast(op, values, bindings),
            Action::Not => {
                let [value] = values.as_slice() else {
                    return Err(Refusal::LocalBinding(op.site.clone()));
                };
                if !temporary(op, &Ty::Bool)
                    || value.value.ty != Ty::Bool
                    || !expression_site(&value.site, &coupled_child(&op.site, 0))
                {
                    return Err(Refusal::LocalBinding(op.site.clone()));
                }
                self.visit(value, bindings)
            }
            Action::Assign(target) => {
                let [left, right] = values.as_slice() else {
                    return Err(Refusal::LocalBinding(op.site.clone()));
                };
                if !bound_boolean(bindings, target)
                    || left.value != *target
                    || !matches!(&left.kind, Kind::Value(Atom::Place))
                    || right.value.ty != Ty::Bool
                    || left.site != coupled_child(&op.site, 0)
                    || !expression_site(&right.site, &coupled_child(&op.site, 1))
                    || !temporary(op, &Ty::Unit)
                {
                    return Err(Refusal::LocalBinding(op.site.clone()));
                }
                self.sequence(values, bindings)
            }
            Action::Borrow { mutable: true } | Action::Field(_)
                if matches!(argument_value(op, bindings), Some(Provenance::Cache(_))) =>
            {
                self.sequence(values, bindings)
            }
            Action::Dereference
                if values.len() == 1
                    && temporary(op, &Ty::Bool)
                    && values.first().is_some_and(|value| {
                        value.value.ty == Ty::Bool
                            && value.value.borrowed
                            && bound_boolean(bindings, &value.value)
                    }) =>
            {
                self.sequence(values, bindings)
            }
            Action::Borrow { mutable: false } if borrowed_search_input(op, bindings) => {
                self.sequence(values, bindings)
            }
            Action::Borrow { .. }
            | Action::Field(_)
            | Action::Negate
            | Action::Dereference
            | Action::AndAssign(_) => Err(unsupported(op)),
        }
    }

    // A scalar cast changes no helper/iterator population. This visits its
    // operand once; scalar semantics, work and width remain separate duties.
    fn scalar_cast(
        &mut self,
        op: &Op,
        values: &[Op],
        bindings: &ProvenanceBindings,
    ) -> Result<(), Refusal> {
        let [value] = values else {
            return Err(unsupported(op));
        };
        if value.value.ty != Ty::Scalar
            || !temporary(op, &Ty::Scalar)
            || !expression_site(&value.site, &coupled_child(&op.site, 0))
        {
            return Err(unsupported(op));
        }
        self.visit(value, bindings)
    }

    fn visit(&mut self, op: &Op, bindings: &ProvenanceBindings) -> Result<(), Refusal> {
        if op.value.ty == Ty::Bool && !boolean_result(op, bindings) {
            return Err(Refusal::LocalBinding(op.site.clone()));
        }
        // The outer function Scope is its entry; do not add a second entry in
        // enter(). Callback/protocol setup and opaque bodies remain separate.
        self.own_entry(OwnEvent::SourceVisit, 1);
        match &op.kind {
            Kind::Value(_) => Ok(()),
            Kind::Scope { .. } => self.scope(op, bindings),
            Kind::ScalarTest(_, values) => {
                self.own_entry(OwnEvent::ScalarComparison, 1);
                self.sequence(values, bindings)
            }
            Kind::ShortCircuit(_, values) => {
                self.own_entry(OwnEvent::ControlVisit, values.len());
                self.sequence(values, bindings)
            }
            Kind::Evaluate(_, _) => self.evaluate(op, bindings),
            Kind::Choice { .. } => self.choice(op, bindings),
            Kind::Call { .. } => self.call(op, bindings),
            Kind::Iterate { .. } => self.iteration(op, bindings),
            Kind::Callback { .. } => self.regex_callback(op, bindings),
            Kind::Primitive {
                lemma,
                callee,
                arguments,
                source_calls,
                ..
            } if source_calls.is_empty() => {
                let occurrences = self.occurrences()?;
                self.record_boundary(op, occurrences)?;
                if *lemma == Primitive::RegexSearch && callee == "Regex::search_half_with" {
                    self.regex_search(op, bindings)?;
                }
                self.sequence(arguments, bindings)
            }
            Kind::Exit(exit, result) => {
                if matches!(exit, operations::model::Exit::TryNone(_)) {
                    self.own_entry(OwnEvent::ControlVisit, Decisions::OPTION_TRY.controls);
                    self.own_entry(
                        OwnEvent::ScalarComparison,
                        Decisions::OPTION_TRY.scalar_tests,
                    );
                }
                if let operations::model::Exit::Break(label) = exit
                    && (label.is_empty() || !self.labels.contains(label))
                {
                    return Err(unsupported(op));
                }
                if let Some(value) = result {
                    self.visit(value, bindings)?;
                }
                Ok(())
            }
            Kind::Bind { .. }
            | Kind::Primitive { .. }
            | Kind::Service(_)
            | Kind::Construct { .. } => Err(unsupported(op)),
        }
    }
}

fn unsupported(op: &Op) -> Refusal {
    Refusal::AtSource {
        site: op.site.clone(),
        cause: operations::Refusal::UnsupportedSource,
    }
}

fn borrowed_search_input(op: &Op, bindings: &ProvenanceBindings) -> bool {
    let Kind::Evaluate(Action::Borrow { mutable: false }, values) = &op.kind else {
        return false;
    };
    let [earliest] = values.as_slice() else {
        return false;
    };
    let Kind::Primitive {
        lemma: Primitive::RegexSearch,
        callee,
        receiver: Some(receiver),
        arguments,
        source_calls,
    } = &earliest.kind
    else {
        return false;
    };
    let [new, flag] = arguments.as_slice() else {
        return false;
    };
    let mut borrowed = earliest.value.clone();
    borrowed.borrowed = true;
    if callee != "Input::earliest"
        || !source_calls.is_empty()
        || op.value != borrowed
        || !expression_site(&earliest.site, &coupled_child(&op.site, 0))
        || !expression_site(&new.site, &coupled_child(&earliest.site, 0))
        || !expression_site(&flag.site, &coupled_child(&earliest.site, 1))
        || !matches!(&flag.kind, Kind::Value(Atom::Bool(true)))
        || flag.value.ty != Ty::Bool
        || *receiver != new.value
        || earliest.value != new.value
    {
        return false;
    }
    let Kind::Primitive {
        lemma: Primitive::RegexSearch,
        callee: constructor_callee,
        receiver: None,
        arguments: constructor_arguments,
        source_calls: constructor_source_calls,
    } = &new.kind
    else {
        return false;
    };
    let [subject] = constructor_arguments.as_slice() else {
        return false;
    };
    constructor_callee == "regex_automata::Input::new"
        && constructor_source_calls.is_empty()
        && temporary(new, &Ty::Input)
        && expression_site(&subject.site, &coupled_child(&new.site, 0))
        && subject.value.ty == Ty::String
        && subject.value.borrowed
        && argument_value(subject, bindings) == Some(Provenance::Scalar)
}

fn temporary(op: &Op, ty: &Ty) -> bool {
    op.value.ty == *ty
        && op.value.place.is_empty()
        && !op.value.borrowed
        && op.value.declaration.is_none()
        && op.value.origin == Origin::Temporary(op.site.clone())
}

fn bound_boolean(bindings: &ProvenanceBindings, binding: &Binding) -> bool {
    bindings
        .iter()
        .rev()
        .find(|(known, _)| known.place == binding.place)
        .is_some_and(|(known, provenance)| {
            known == binding && matches!(provenance, Provenance::Boolean)
        })
}

fn boolean_result(op: &Op, bindings: &ProvenanceBindings) -> bool {
    match &op.kind {
        Kind::Value(Atom::Place) => bound_boolean(bindings, &op.value),
        Kind::Value(Atom::Scalar(_) | Atom::String(_) | Atom::None | Atom::Unit) => false,
        Kind::Primitive { .. } => boolean_primitive(op),
        Kind::Value(Atom::Bool(_))
        | Kind::Scope { .. }
        | Kind::Bind { .. }
        | Kind::Evaluate(_, _)
        | Kind::ScalarTest(_, _)
        | Kind::Choice { .. }
        | Kind::ShortCircuit(_, _)
        | Kind::Call { .. }
        | Kind::Service(_)
        | Kind::Iterate { .. }
        | Kind::Callback { .. }
        | Kind::Construct { .. }
        | Kind::Exit(_, _) => temporary(op, &Ty::Bool),
    }
}

// Primitive method results retain the evaluated receiver's place/origin in
// the canonical lowerer. Binary comparisons and pattern selectors are fresh
// temporaries; admitting their shape supplies no opaque comparison cost.
// This correspondence does not discharge the primitive's source/work lemma.
fn boolean_primitive(op: &Op) -> bool {
    let Kind::Primitive {
        lemma,
        callee,
        receiver: receiver_option,
        arguments,
        ..
    } = &op.kind
    else {
        return false;
    };
    let Some(receiver) = receiver_option else {
        return temporary(op, &Ty::Bool);
    };
    let Some(argument) = arguments.first() else {
        return false;
    };
    if argument.value != *receiver {
        return false;
    }
    if *lemma == Primitive::StringAccess && callee == "str::pattern_decision" {
        return expression_site(&argument.site, &op.site) && temporary(op, &Ty::Bool);
    }
    if *lemma == Primitive::StringAccess
        && matches!(
            callee.as_str(),
            "str::Eq" | "str::Ne" | "str::Lt" | "str::Le" | "str::Gt" | "str::Ge"
        )
    {
        let [left, right] = arguments.as_slice() else {
            return false;
        };
        return left.value.ty == Ty::String
            && right.value.ty == Ty::String
            && expression_site(&left.site, &coupled_child(&op.site, 0))
            && expression_site(&right.site, &coupled_child(&op.site, 1))
            && temporary(op, &Ty::Bool);
    }
    expression_site(&argument.site, &coupled_child(&op.site, 0))
        && op.value
            == (Binding {
                ty: Ty::Bool,
                place: receiver.place.clone(),
                borrowed: false,
                origin: receiver.origin.clone(),
                declaration: None,
            })
}

// The canonical lowerer erases Paren/Group while descending through child 0.
// Only expression slots admit those zero suffixes; declarations stay exact.
// This is conditional on CanonicalRecipe, not source or work authority.
fn expression_site(actual: &Site, expected: &Site) -> bool {
    actual.function == expected.function
        && actual
            .lexical
            .strip_prefix(expected.lexical.as_slice())
            .is_some_and(|wrappers| wrappers.iter().all(|ordinal| *ordinal == 0))
}

fn scope_sites(op: &Op, steps: &[Op]) -> bool {
    let mut previous = None;
    for step in steps {
        let Some(relative) = step.site.lexical.strip_prefix(op.site.lexical.as_slice()) else {
            return false;
        };
        let Some((ordinal, wrappers)) = relative.split_first() else {
            return false;
        };
        if step.site.function != op.site.function
            || wrappers.iter().any(|component| *component != 0)
            || (matches!(&step.kind, Kind::Bind { .. }) && !wrappers.is_empty())
            || previous.is_some_and(|prior| prior >= *ordinal)
        {
            return false;
        }
        previous = Some(*ordinal);
    }
    true
}

fn container_type(name: &str) -> Option<Ty> {
    match name {
        "serde_json::Value::Array" | "jsonschema::__private::serde_json::Value::Array" => {
            Some(Ty::Array)
        }
        "serde_json::Value::Object" | "jsonschema::__private::serde_json::Value::Object" => {
            Some(Ty::Map)
        }
        _ => None,
    }
}

fn payload_type(name: &str) -> Option<Ty> {
    container_type(name).or(match name {
        "serde_json::Value::String" | "jsonschema::__private::serde_json::Value::String" => {
            Some(Ty::String)
        }
        "serde_json::Value::Number" | "jsonschema::__private::serde_json::Value::Number" => {
            Some(Ty::Number)
        }
        "serde_json::Value::Bool" | "jsonschema::__private::serde_json::Value::Bool" => {
            Some(Ty::Bool)
        }
        _ => None,
    })
}

fn selected_type(selector: &Op) -> Option<&Ty> {
    if let Kind::ScalarTest(Comparison::TypeDiscriminant, values) = &selector.kind {
        return values.first().map(|value| &value.value.ty);
    }
    if let Kind::Primitive {
        lemma: Primitive::StringAccess,
        callee,
        arguments,
        source_calls,
        ..
    } = &selector.kind
        && callee == "str::pattern_decision"
        && source_calls.is_empty()
    {
        return arguments.first().map(|value| &value.value.ty);
    }
    (selector.value.ty == Ty::Bool).then_some(&selector.value.ty)
}

fn nonbinding_pattern(pattern: &Pattern, selector: &Op) -> bool {
    match pattern {
        Pattern::Wild => true,
        Pattern::Literal(tokens) => matches!(
            (selected_type(selector), syn::parse_str::<syn::Lit>(tokens)),
            (Some(Ty::String), Ok(syn::Lit::Str(_)))
                | (Some(Ty::Bool), Ok(syn::Lit::Bool(_)))
                | (Some(Ty::Scalar), Ok(syn::Lit::Int(_)))
        ),
        Pattern::Or(patterns) => {
            !patterns.is_empty() && patterns.iter().all(|p| nonbinding_pattern(p, selector))
        }
        Pattern::Variant(name, fields) if selected_type(selector) == Some(&Ty::Value) => {
            (payload_type(name).is_some() && fields == &[Pattern::Wild])
                || (name == "Value::Null" && fields.is_empty())
        }
        Pattern::Binding(_) | Pattern::Variant(_, _) | Pattern::Tuple(_) => false,
    }
}

// Payload provenance comes from the actual typed match arm and selector, then
// the iterator checks its exact receiver and binder sites. The spelling of a
// Projection alone cannot introduce either a container or a member.
fn container_binding(
    op: &Op,
    selector: &Op,
    arm: &Arm,
    ordinal: usize,
    bindings: &ProvenanceBindings,
    name: &str,
    fields: &[Pattern],
) -> Result<(Binding, Provenance), Refusal> {
    let refusal = || Refusal::IterationBinding(op.site.clone());
    let Kind::ScalarTest(Comparison::TypeDiscriminant, values) = &selector.kind else {
        return Err(refusal());
    };
    let ([value], [Pattern::Binding(place)]) = (values.as_slice(), fields) else {
        return Err(refusal());
    };
    if value.value.ty != Ty::Value
        || !value.value.borrowed
        || !matches!(&value.kind, Kind::Value(Atom::Place))
    {
        return Err(refusal());
    }
    let node = input_node(bindings, &value.value).ok_or_else(refusal)?;
    let mut anchor = op.site.clone();
    anchor
        .lexical
        .push(ordinal.checked_add(1).ok_or(Refusal::Overflow)?);
    let mut body_site = anchor.clone();
    body_site.lexical.push(1);
    if !expression_site(&arm.body.site, &body_site) {
        return Err(refusal());
    }
    anchor.lexical.push(0);
    Ok((
        Binding {
            ty: payload_type(name).ok_or_else(refusal)?,
            place: place.clone(),
            borrowed: true,
            origin: Origin::Projection {
                base: Box::new(value.value.origin.clone()),
                member: name.to_owned(),
            },
            declaration: Some(anchor),
        },
        match payload_type(name).ok_or_else(refusal)? {
            Ty::Array | Ty::Map => Provenance::Input(node),
            Ty::Bool => Provenance::Boolean,
            Ty::String | Ty::Number => Provenance::Scalar,
            Ty::Value
            | Ty::Scalar
            | Ty::Regex
            | Ty::Input
            | Ty::Cache(_)
            | Ty::LazyRegex(_)
            | Ty::Option(_)
            | Ty::Iterator(_)
            | Ty::Tuple(_)
            | Ty::Callback(_)
            | Ty::Named(_)
            | Ty::Unit => return Err(refusal()),
        },
    ))
}

fn checked_bound(coefficient: SourceBoundCoeff, cap: NodeCapData) -> Result<u64, Refusal> {
    coefficient
        .nodes
        .checked_mul(cap.nodes)
        .and_then(|value| value.checked_add(coefficient.constant))
        .ok_or(Refusal::Overflow)
}

// Supported signatures carry a borrowed Value, optionally its ancillary cache,
// or a cache-only Unit helper. Array/map members use the canonical all protocol.
// Other grammar refuses; no coarse counter is a fallback.
// All source checks and per-attempt duties survive zero execution attempts.
fn derive_source_bounds(
    recipe: &Recipe,
    cap: NodeCapData,
    attempts: u64,
) -> Result<SourceBounds, Refusal> {
    if recipe.roots.is_empty()
        || recipe.roots.iter().collect::<BTreeSet<_>>().len() != recipe.roots.len()
        || !recipe.initialization.is_empty()
    {
        return Err(operations::Refusal::UnsupportedSource.into());
    }
    partition_roots(recipe, &recipe.roots, cap, attempts, &[])
}

// All projections share one provenance/counting kernel and original Recipe.
// Root selection is private: the coupled caller supplies its just-checked root,
// while the standalone entry above retains its empty-initialization guard.
fn partition_roots(
    recipe: &Recipe,
    roots: &[usize],
    cap: NodeCapData,
    attempts: u64,
    programs: &[ProgramFactoryBound],
) -> Result<SourceBounds, Refusal> {
    partition_analysis(recipe, roots, cap, attempts, programs).map(|analysis| analysis.input)
}

fn partition_analysis(
    recipe: &Recipe,
    roots: &[usize],
    cap: NodeCapData,
    attempts: u64,
    programs: &[ProgramFactoryBound],
) -> Result<PartitionAnalysis, Refusal> {
    let mut deriver = Deriver {
        recipe,
        programs,
        child_cap: cap.nodes.checked_sub(1).ok_or(Refusal::Overflow)?,
        active_functions: BTreeSet::new(),
        active_members: Vec::new(),
        next_member: 0,
        calls: Vec::new(),
        searches: Vec::new(),
        boundaries: Vec::new(),
        iterator_sites: Vec::new(),
        own_source: Ok(OwnOccurrences::default()),
        callbacks: Occurrences::default(),
        labels: Vec::new(),
    };
    for &root in roots {
        let site = Site {
            function: root,
            lexical: Vec::new(),
        };
        deriver.enter(root, root_values(recipe, root, &site)?, &site)?;
    }
    let callbacks = deriver.callbacks.coefficient()?;
    let mut maximum = checked_bound(callbacks, cap)?;
    let mut helper_calls = Vec::new();
    for CallOccurrences {
        mut binding,
        occurrences,
    } in deriver.calls
    {
        binding.per_attempt = occurrences.coefficient()?;
        maximum = maximum
            .checked_add(checked_bound(binding.per_attempt, cap)?)
            .ok_or(Refusal::Overflow)?;
        helper_calls.push(binding);
    }
    maximum.checked_mul(attempts).ok_or(Refusal::Overflow)?;
    let input = SourceBounds {
        roots: roots.to_vec(),
        cap,
        attempts,
        helper_calls,
        iterator_callbacks_per_attempt: callbacks,
        required_sources: BTreeSet::from([
            SourceRequirement::CanonicalRecipe,
            SourceRequirement::BorrowedInputTree,
            SourceRequirement::FormalActualBindings,
            SourceRequirement::IteratorMemberProtocol,
            SourceRequirement::CallerNodeCap,
        ]),
    };
    Ok(PartitionAnalysis {
        input,
        searches: deriver.searches,
        boundaries: deriver.boundaries,
        iterator_sites: deriver.iterator_sites,
        own_source: deriver.own_source.and_then(OwnOccurrences::coefficients),
    })
}

#[cfg(test)]
mod tests {
    use super::{
        CallBound, NodeCapData, Refusal, SourceBoundCoeff, SourceBounds, SourceRequirement,
        derive_source_bounds,
    };
    use crate::schema_validation::operations::{
        self,
        model::{self, Binding, Kind, Op, Origin, Recipe, Site, StopRule, Ty},
    };
    use auctioneer_provider::schema::{SchemaInputLimits, measure_schema_input};
    use serde_json::{Value, json};
    use std::collections::BTreeSet;

    fn requirements() -> BTreeSet<SourceRequirement> {
        BTreeSet::from([
            SourceRequirement::CanonicalRecipe,
            SourceRequirement::BorrowedInputTree,
            SourceRequirement::FormalActualBindings,
            SourceRequirement::IteratorMemberProtocol,
            SourceRequirement::CallerNodeCap,
        ])
    }

    // The sole source difference is whether the helper receives the member or
    // its ancestor. Neither source fixture is a selected-program witness.
    fn fixture(descendant: bool) -> Recipe {
        let argument: syn::Expr = if descendant {
            syn::parse_quote!(item)
        } else {
            syn::parse_quote!(instance)
        };
        let source: syn::File = syn::parse_quote! {
            fn is_valid(instance: &serde_json::Value) -> bool {
                match instance {
                    serde_json::Value::Array(items) => items.iter().all(|item| middle(#argument)),
                    _ => false,
                }
            }
            fn middle(instance: &serde_json::Value) -> bool {
                match instance {
                    serde_json::Value::Array(items) => items.iter().all(|item| leaf(item)),
                    _ => false,
                }
            }
            fn leaf(instance: &serde_json::Value) -> bool { instance.is_boolean() }
        };
        operations::classify_source_body(&source, &[], &[])
            .expect("both source variants pass the existing canonical classifier")
            .recipe()
            .clone()
    }

    fn function(recipe: &Recipe, name: &str) -> usize {
        let mut matching = recipe
            .functions
            .iter()
            .filter(|(_, function)| function.identity == name);
        let (id, _) = matching.next().expect("fixture function");
        assert!(matching.next().is_none());
        *id
    }

    fn call_bound(
        recipe: &Recipe,
        source_function: &str,
        target_function: &str,
        nodes: u64,
    ) -> CallBound {
        let caller_id = function(recipe, source_function);
        let target = function(recipe, target_function);
        let formal = &recipe.functions[&target].parameters[0];
        assert_eq!(recipe.functions[&target].parameters.len(), 1);
        assert_eq!(formal.ty, Ty::Value);
        assert!(formal.borrowed);
        assert_eq!(
            formal.origin,
            Origin::Parameter {
                function: target,
                ordinal: 0,
            }
        );
        let mut found = Vec::new();
        model::walk(&recipe.functions[&caller_id].body, &mut |op| {
            if let Kind::Call {
                target: actual_target,
                arguments,
                evaluation,
            } = &op.kind
                && *actual_target == target
            {
                assert_eq!(op.site.function, caller_id);
                assert_eq!(arguments.len(), 1);
                assert_eq!(evaluation.len(), 1);
                assert_eq!(arguments[0], evaluation[0].value);
                assert_eq!(arguments[0].ty, formal.ty);
                assert!(arguments[0].borrowed);
                found.push(CallBound {
                    site: op.site.clone(),
                    target,
                    formal_ordinal: 0,
                    formal: formal.clone(),
                    actual: arguments[0].clone(),
                    per_attempt: SourceBoundCoeff { constant: 0, nodes },
                });
            }
            Ok(())
        })
        .unwrap();
        assert_eq!(found.len(), 1);
        found.pop().unwrap()
    }

    fn iteration(recipe: &Recipe, name: &str) -> (Site, Binding, Binding) {
        let id = function(recipe, name);
        let mut found = Vec::new();
        model::walk(&recipe.functions[&id].body, &mut |op| {
            if let Kind::Iterate {
                callee,
                stop,
                none_on_exhaustion,
                bound,
                parameters,
                body,
                ..
            } = &op.kind
            {
                assert_eq!(callee, "Iterator::all");
                assert_eq!(*stop, StopRule::FirstFalseOrExhaustion);
                assert!(*none_on_exhaustion);
                assert_eq!(bound.collection.ty, Ty::Array);
                assert!(bound.collection.borrowed);
                assert_eq!(bound.element, Ty::Value);
                assert_eq!(parameters.len(), 1);
                assert_eq!(parameters[0].ty, Ty::Value);
                assert!(parameters[0].borrowed);
                assert_eq!(parameters[0].declaration.as_ref(), Some(&body.site));
                assert_eq!(
                    parameters[0].origin,
                    Origin::Projection {
                        base: Box::new(bound.collection.origin.clone()),
                        member: "member".to_owned(),
                    }
                );
                found.push((
                    op.site.clone(),
                    bound.collection.clone(),
                    parameters[0].clone(),
                ));
            }
            Ok(())
        })
        .unwrap();
        assert_eq!(found.len(), 1);
        found.pop().unwrap()
    }

    fn assert_bindings(recipe: &Recipe, descendant: bool) {
        let root = function(recipe, "is_valid");
        let middle = function(recipe, "middle");
        assert_eq!(recipe.roots, vec![root]);
        let root_input = &recipe.functions[&root].parameters[0];
        let middle_input = &recipe.functions[&middle].parameters[0];
        let (_, outer_collection, outer_item) = iteration(recipe, "is_valid");
        let (_, inner_collection, inner_item) = iteration(recipe, "middle");
        for (collection, input) in [
            (&outer_collection, root_input),
            (&inner_collection, middle_input),
        ] {
            assert_eq!(
                collection.origin,
                Origin::Projection {
                    base: Box::new(input.origin.clone()),
                    member: "serde_json::Value::Array".to_owned(),
                }
            );
        }
        let outer_call = call_bound(recipe, "is_valid", "middle", 1);
        assert_eq!(
            outer_call.actual.origin,
            if descendant {
                outer_item.origin
            } else {
                root_input.origin.clone()
            }
        );
        let inner_call = call_bound(recipe, "middle", "leaf", 1);
        assert_eq!(inner_call.actual.origin, inner_item.origin);
    }

    // Literal coefficients are supplied by each test, never calculated from
    // the deriver or inferred from the observed JSON's node count.
    fn expected(
        recipe: &Recipe,
        cap: NodeCapData,
        attempts: u64,
        leaf_nodes: u64,
        callback_nodes: u64,
    ) -> SourceBounds {
        SourceBounds {
            roots: recipe.roots.clone(),
            cap,
            attempts,
            helper_calls: vec![
                call_bound(recipe, "is_valid", "middle", 1),
                call_bound(recipe, "middle", "leaf", leaf_nodes),
            ],
            iterator_callbacks_per_attempt: SourceBoundCoeff {
                constant: 0,
                nodes: callback_nodes,
            },
            required_sources: requirements(),
        }
    }

    fn measured_nodes(value: &Value, cap: NodeCapData) -> u64 {
        // Diagnostic fixture limits only. Actual use must borrow installed
        // limits from the existing checked caller context, not these literals.
        measure_schema_input(
            value,
            SchemaInputLimits {
                serialized_bytes: 0x0001_0000,
                nodes: cap.nodes,
                depth: 32,
            },
        )
        .expect("literal JSON witness is admitted within its diagnostic cap")
        .nodes
    }

    fn at_nodes(coefficient: SourceBoundCoeff, nodes: u64) -> u64 {
        coefficient
            .nodes
            .checked_mul(nodes)
            .and_then(|value| value.checked_add(coefficient.constant))
            .expect("small literal coefficient projection")
    }

    #[test]
    fn disjoint_children_across_helpers_have_linear_coefficients() {
        let recipe = fixture(true);
        assert_bindings(&recipe, true);
        let cap = NodeCapData { nodes: 7 };
        let witness = json!([[true, true], [true]]);
        let nodes = measured_nodes(&witness, cap);
        assert_eq!(nodes, 6);
        let rows = witness.as_array().unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].as_array().unwrap().len(), 2);
        assert_eq!(rows[1].as_array().unwrap().len(), 1);
        // Both all() calls finish: three true boolean leaves, five callbacks.
        assert_eq!(
            rows[0]
                .as_array()
                .unwrap()
                .len()
                .checked_add(rows[1].as_array().unwrap().len()),
            Some(3)
        );
        assert_eq!(rows.len().checked_add(3), Some(5));
        let literal = expected(&recipe, cap, 1, 1, 1);
        assert_eq!(at_nodes(literal.helper_calls[1].per_attempt, nodes), 6);
        assert_eq!(at_nodes(literal.iterator_callbacks_per_attempt, nodes), 6);
        // Six is an upper bound, not an assertion of six executed leaf calls.
        assert_eq!(derive_source_bounds(&recipe, cap, 1), Ok(literal));
        assert_eq!(
            derive_source_bounds(&recipe, NodeCapData { nodes: 11 }, 1),
            Ok(expected(&recipe, NodeCapData { nodes: 11 }, 1, 1, 1))
        );
        let zero = expected(&recipe, cap, 0, 1, 1);
        assert_eq!(zero.required_sources, requirements());
        assert_eq!(zero.helper_calls[1].per_attempt.nodes, 1);
        assert_eq!(derive_source_bounds(&recipe, cap, 0), Ok(zero));
    }

    #[test]
    fn ancestor_rescans_require_source_bound_cap_lifting() {
        let recipe = fixture(false);
        assert_bindings(&recipe, false);
        let cap = NodeCapData { nodes: 7 };
        let witness = json!([true, true, true]);
        let nodes = measured_nodes(&witness, cap);
        assert_eq!((cap.nodes, nodes), (7, 4));
        let members = u64::try_from(witness.as_array().unwrap().len()).unwrap();
        assert_eq!(members, 3);
        assert_eq!(members.checked_mul(members), Some(9));
        assert_eq!(members.checked_add(9), Some(12));
        assert!(9 > nodes, "one J cannot cover the ancestor rescan");
        // n <= J-1 <= 6: n*n <= 6*J; n+n*n <= 7*J.
        // These are cap-lifted ceilings, not the exact 9/12 witness counts.
        let literal = expected(&recipe, cap, 1, 6, 7);
        assert_eq!(at_nodes(literal.helper_calls[1].per_attempt, nodes), 24);
        assert_eq!(at_nodes(literal.iterator_callbacks_per_attempt, nodes), 28);
        assert_eq!(derive_source_bounds(&recipe, cap, 1), Ok(literal));
        // Vary only the cap; observed J stays four. Fitting J would give three
        // instead of either required cap-dependent leaf coefficient.
        let larger = NodeCapData { nodes: 11 };
        assert_eq!(measured_nodes(&witness, larger), 4);
        assert_eq!(
            derive_source_bounds(&recipe, larger, 1),
            Ok(expected(&recipe, larger, 1, 10, 11))
        );
        assert_eq!(
            derive_source_bounds(&recipe, cap, 0),
            Ok(expected(&recipe, cap, 0, 6, 7))
        );
        assert_eq!(
            derive_source_bounds(&recipe, NodeCapData { nodes: u64::MAX }, 1),
            Err(Refusal::Overflow)
        );
    }

    fn assert_guarded_alternatives_refuse() {
        let syntax: syn::File = syn::parse_quote! {
            fn is_valid(instance: &serde_json::Value) -> bool {
                match true {
                    true | _ if true == false => true,
                    _ => false,
                }
            }
        };
        let classified = operations::classify_source_body(&syntax, &[], &[]).unwrap();
        let recipe = classified.recipe();
        let root = recipe.roots[0];
        let Kind::Scope { steps, .. } = &recipe.functions[&root].body.kind else {
            panic!("guarded fixture scope");
        };
        assert_eq!(steps.len(), 1);
        let site = steps[0].site.clone();
        let mut unguarded = recipe.clone();
        let Kind::Scope {
            steps: unguarded_steps,
            ..
        } = &mut unguarded.functions.get_mut(&root).unwrap().body.kind
        else {
            panic!("guarded fixture scope");
        };
        let Kind::Choice { arms, .. } = &mut unguarded_steps[0].kind else {
            panic!("guarded fixture choice");
        };
        assert!(matches!(&arms[0].pattern, model::Pattern::Or(_)));
        assert!(arms[0].guard.take().is_some());
        for attempts in [0, 1] {
            let cap = NodeCapData { nodes: 7 };
            assert_eq!(
                derive_source_bounds(&unguarded, cap, attempts),
                Ok(SourceBounds {
                    roots: recipe.roots.clone(),
                    cap,
                    attempts,
                    helper_calls: Vec::new(),
                    iterator_callbacks_per_attempt: SourceBoundCoeff {
                        constant: 0,
                        nodes: 0
                    },
                    required_sources: requirements(),
                })
            );
            assert_eq!(
                derive_source_bounds(recipe, cap, attempts),
                Err(Refusal::AtSource {
                    site: site.clone(),
                    cause: operations::Refusal::UnsupportedSource,
                })
            );
        }
    }

    // Fixture-shaped projection only, not another source parser or validator.
    fn iteration_mut(recipe: &mut Recipe, owner: usize) -> &mut Op {
        let function = recipe.functions.get_mut(&owner).unwrap();
        let Kind::Scope { steps, .. } = &mut function.body.kind else {
            panic!("fixture function scope");
        };
        assert_eq!(steps.len(), 1);
        let Kind::Choice { arms, .. } = &mut steps[0].kind else {
            panic!("fixture array match");
        };
        assert_eq!(arms.len(), 2);
        let body = &mut arms[0].body;
        assert!(matches!(&body.kind, Kind::Iterate { .. }));
        body
    }

    #[test]
    fn changed_iteration_and_call_bindings_are_refused() {
        assert_guarded_alternatives_refuse();
        let recipe = fixture(true);
        assert_bindings(&recipe, true);
        let cap = NodeCapData { nodes: 7 };
        assert_eq!(
            derive_source_bounds(&recipe, cap, 1),
            Ok(expected(&recipe, cap, 1, 1, 1))
        );
        let root = function(&recipe, "is_valid");
        let middle = function(&recipe, "middle");
        let (loop_site, _, _) = iteration(&recipe, "is_valid");
        let call_site = call_bound(&recipe, "is_valid", "middle", 1).site;
        let mut unborrowed = recipe.clone();
        let Kind::Iterate { bound, .. } = &mut iteration_mut(&mut unborrowed, root).kind else {
            panic!("fixture iterator");
        };
        assert!(bound.collection.borrowed);
        bound.collection.borrowed = false;
        let mut invented_origin = recipe.clone();
        let Kind::Iterate { parameters, .. } = &mut iteration_mut(&mut invented_origin, root).kind
        else {
            panic!("fixture iterator");
        };
        // Keep the attractive 'member' label and type while removing its
        // source-proven borrowed-container/binder correspondence.
        parameters[0].origin = Origin::Projection {
            base: Box::new(Origin::Temporary(loop_site.clone())),
            member: "member".to_owned(),
        };
        let mut wrong_site = recipe.clone();
        let Kind::Iterate {
            parameters: wrong_parameters,
            ..
        } = &mut iteration_mut(&mut wrong_site, root).kind
        else {
            panic!("fixture iterator");
        };
        assert_eq!(wrong_parameters[0].declaration.as_ref(), Some(&call_site));
        wrong_parameters[0].declaration = Some(Site {
            function: root,
            lexical: vec![999],
        });
        for changed in [&unborrowed, &invented_origin, &wrong_site] {
            for attempts in [1, 0] {
                assert_eq!(
                    derive_source_bounds(changed, cap, attempts),
                    Err(Refusal::IterationBinding(loop_site.clone()))
                );
            }
        }
        let mut changed_actual = recipe.clone();
        let root_input = changed_actual.functions[&root].parameters[0].clone();
        let Kind::Iterate { body, .. } = &mut iteration_mut(&mut changed_actual, root).kind else {
            panic!("fixture iterator");
        };
        let Kind::Call {
            arguments,
            evaluation,
            ..
        } = &mut body.kind
        else {
            panic!("fixture helper call");
        };
        assert_eq!(arguments[0], evaluation[0].value);
        arguments[0] = root_input;
        assert_ne!(arguments[0], evaluation[0].value);
        let mut changed_formal = recipe.clone();
        let parameter = &mut changed_formal
            .functions
            .get_mut(&middle)
            .unwrap()
            .parameters[0];
        assert_eq!(
            parameter.origin,
            Origin::Parameter {
                function: middle,
                ordinal: 0,
            }
        );
        parameter.origin = Origin::Temporary(call_site.clone());
        for changed in [&changed_actual, &changed_formal] {
            for attempts in [1, 0] {
                assert_eq!(
                    derive_source_bounds(changed, cap, attempts),
                    Err(Refusal::CallBinding(call_site.clone()))
                );
            }
        }
    }

    // Generated-ABI-shaped DATA fixtures only: no factory root, source window,
    // selected-owner receipt or installed cap is manufactured by these tests.
    #[derive(Clone, Copy)]
    enum ParameterFixture {
        Boolean,
        ObjectChildren,
        ObjectAncestor,
    }

    fn parameterized_fixture(shape: ParameterFixture) -> Recipe {
        let objects = !matches!(shape, ParameterFixture::Boolean);
        let argument: syn::Expr = if matches!(shape, ParameterFixture::ObjectAncestor) {
            syn::parse_quote!(instance)
        } else {
            syn::parse_quote!(member)
        };
        let entry: syn::Block = if objects {
            syn::parse_quote!({
                __cache.reset();
                match instance {
                    serde_json::Value::Object(obj) =>
                        obj.iter().all(|(key, member)| middle(#argument, __cache)),
                    _ => false,
                }
            })
        } else {
            syn::parse_quote!({
                __cache.reset();
                leaf(instance, __cache)
            })
        };
        let middle: Option<syn::ItemFn> = objects.then(|| {
            syn::parse_quote! {
                fn middle(instance: &serde_json::Value, __cache: &mut InnerCache) -> bool {
                    match instance {
                        serde_json::Value::Object(obj) =>
                            obj.iter().all(|(key, member)| leaf(member, __cache)),
                        _ => false,
                    }
                }
            }
        });
        let syntax: syn::File = syn::parse_quote! {
            struct InnerCache {}
            struct OuterCache { __inner: InnerCache }
            impl InnerCache { fn reset(&mut self) {} }
            fn is_valid(instance: &serde_json::Value, __cache: &mut OuterCache) -> bool {
                entry_is_valid(instance, &mut __cache.__inner)
            }
            fn entry_is_valid(instance: &serde_json::Value, __cache: &mut InnerCache) -> bool #entry
            #middle
            fn leaf(instance: &serde_json::Value, __cache: &mut InnerCache) -> bool {
                instance.is_boolean()
            }
        };
        let recipe = operations::classify_source_body(&syntax, &[], &[])
            .expect("ABI-shaped fixture passes the existing classifier")
            .recipe()
            .clone();
        assert_eq!(recipe.roots, vec![function(&recipe, "is_valid")]);
        assert!(recipe.initialization.is_empty());
        assert_eq!(recipe.functions.len(), if objects { 5 } else { 4 });
        recipe
    }

    struct FixtureCall {
        bound: CallBound,
        arguments: Vec<Binding>,
    }

    fn parameter_call(
        recipe: &Recipe,
        source_function: &str,
        target_function: &str,
        per_attempt: SourceBoundCoeff,
    ) -> FixtureCall {
        let caller_id = function(recipe, source_function);
        let target = function(recipe, target_function);
        let parameters = &recipe.functions[&target].parameters;
        let mut found = Vec::new();
        model::walk(&recipe.functions[&caller_id].body, &mut |op| {
            if let Kind::Call {
                target: actual,
                arguments,
                evaluation,
            } = &op.kind
                && *actual == target
            {
                assert_eq!(op.site.function, caller_id);
                assert_eq!(arguments.len(), parameters.len());
                assert_eq!(evaluation.len(), parameters.len());
                for (ordinal, ((argument, expression), formal)) in
                    arguments.iter().zip(evaluation).zip(parameters).enumerate()
                {
                    assert_eq!(argument, &expression.value);
                    assert_eq!(argument.ty, formal.ty);
                    assert!(argument.borrowed && formal.borrowed);
                    assert_eq!(
                        formal.origin,
                        Origin::Parameter {
                            function: target,
                            ordinal
                        }
                    );
                    assert!(formal.declaration.is_none());
                }
                found.push(FixtureCall {
                    bound: CallBound {
                        site: op.site.clone(),
                        target,
                        formal_ordinal: 0,
                        formal: parameters[0].clone(),
                        actual: arguments[0].clone(),
                        per_attempt,
                    },
                    arguments: arguments.clone(),
                });
            }
            Ok(())
        })
        .unwrap();
        assert_eq!(found.len(), 1);
        found.pop().unwrap()
    }

    fn assert_parameter_signature(recipe: &Recipe, name: &str, cache: &str) {
        let id = function(recipe, name);
        let function = &recipe.functions[&id];
        assert_eq!(function.result, Ty::Bool);
        assert_eq!(function.parameters.len(), 2);
        for (ordinal, ty) in [Ty::Value, Ty::Cache(cache.to_owned())]
            .into_iter()
            .enumerate()
        {
            let parameter = &function.parameters[ordinal];
            assert_eq!(parameter.ty, ty);
            assert!(parameter.borrowed);
            assert!(parameter.declaration.is_none());
            assert_eq!(
                parameter.origin,
                Origin::Parameter {
                    function: id,
                    ordinal
                }
            );
        }
    }

    fn assert_wrapper_borrow(recipe: &Recipe) {
        let root = function(recipe, "is_valid");
        let entry = function(recipe, "entry_is_valid");
        let cache = &recipe.functions[&root].parameters[1];
        let mut visits = 0_u64;
        model::walk(&recipe.functions[&root].body, &mut |op| {
            if let Kind::Call {
                target, evaluation, ..
            } = &op.kind
                && *target == entry
            {
                visits = visits.checked_add(1).unwrap();
                let Kind::Evaluate(model::Action::Borrow { mutable: true }, borrowed) =
                    &evaluation[1].kind
                else {
                    panic!("mutable wrapper cache borrow");
                };
                assert_eq!(borrowed.len(), 1);
                let Kind::Evaluate(model::Action::Field(field), base) = &borrowed[0].kind else {
                    panic!("wrapper cache field projection");
                };
                assert_eq!(field, "__inner");
                assert_eq!(base.len(), 1);
                assert_eq!(&base[0].value, cache);
                assert!(matches!(&base[0].kind, Kind::Value(model::Atom::Place)));
                assert_eq!(evaluation[1].value, borrowed[0].value);
            }
            Ok(())
        })
        .unwrap();
        assert_eq!(visits, 1);
    }

    struct ObjectIteration {
        site: Site,
        collection: Binding,
        parameters: Vec<Binding>,
    }

    fn object_iteration(recipe: &Recipe, owner: &str) -> ObjectIteration {
        let id = function(recipe, owner);
        let mut found = Vec::new();
        model::walk(&recipe.functions[&id].body, &mut |op| {
            if let Kind::Iterate {
                protocol,
                callee,
                stop,
                none_on_exhaustion,
                bound,
                receiver,
                parameters,
                body,
                evaluation,
            } = &op.kind
            {
                assert_eq!(*protocol, operations::Primitive::IteratorProtocol);
                assert_eq!(callee, "Iterator::all");
                assert_eq!(*stop, StopRule::FirstFalseOrExhaustion);
                assert!(*none_on_exhaustion);
                assert_eq!(bound.collection.ty, Ty::Map);
                assert!(bound.collection.borrowed);
                assert_eq!(bound.element, Ty::Tuple(vec![Ty::String, Ty::Value]));
                assert_eq!(receiver, &evaluation.value);
                let Kind::Primitive {
                    callee: iterator,
                    receiver: Some(collection),
                    arguments,
                    source_calls,
                    ..
                } = &evaluation.kind
                else {
                    panic!("map iterator receiver");
                };
                assert_eq!(iterator, "Map::iter");
                assert_eq!(collection, &bound.collection);
                assert_eq!(arguments.len(), 1);
                assert_eq!(arguments[0].value, *collection);
                assert!(source_calls.is_empty());
                assert_eq!(parameters.len(), 2);
                for (ordinal, (parameter, ty)) in
                    parameters.iter().zip([Ty::String, Ty::Value]).enumerate()
                {
                    assert_eq!(parameter.ty, ty);
                    assert!(parameter.borrowed);
                    let mut declaration = body.site.clone();
                    declaration.lexical.push(ordinal);
                    assert_eq!(parameter.declaration.as_ref(), Some(&declaration));
                    assert_eq!(
                        parameter.origin,
                        Origin::Projection {
                            base: Box::new(Origin::Projection {
                                base: Box::new(collection.origin.clone()),
                                member: "member".to_owned(),
                            }),
                            member: ordinal.to_string(),
                        }
                    );
                }
                found.push(ObjectIteration {
                    site: op.site.clone(),
                    collection: collection.clone(),
                    parameters: parameters.clone(),
                });
            }
            Ok(())
        })
        .unwrap();
        assert_eq!(found.len(), 1);
        found.pop().unwrap()
    }

    fn assert_parameter_bindings(recipe: &Recipe, shape: ParameterFixture) {
        let objects = !matches!(shape, ParameterFixture::Boolean);
        for name in ["entry_is_valid", "leaf"] {
            assert_parameter_signature(recipe, name, "InnerCache");
        }
        assert_parameter_signature(recipe, "is_valid", "OuterCache");
        assert_wrapper_borrow(recipe);
        let root = function(recipe, "is_valid");
        let entry = function(recipe, "entry_is_valid");
        let root_parameters = &recipe.functions[&root].parameters;
        let entry_parameters = &recipe.functions[&entry].parameters;
        let constant = SourceBoundCoeff {
            constant: 1,
            nodes: 0,
        };
        let wrapper = parameter_call(recipe, "is_valid", "entry_is_valid", constant);
        assert_eq!(
            wrapper.arguments,
            vec![
                root_parameters[0].clone(),
                Binding {
                    ty: Ty::Cache("InnerCache".to_owned()),
                    place: "__cache.__inner".to_owned(),
                    borrowed: true,
                    origin: Origin::Projection {
                        base: Box::new(root_parameters[1].origin.clone()),
                        member: "__inner".to_owned()
                    },
                    declaration: None,
                }
            ]
        );
        let reset = parameter_call(recipe, "entry_is_valid", "InnerCache::reset", constant);
        assert_eq!(reset.arguments, vec![entry_parameters[1].clone()]);
        assert_eq!(reset.bound.formal.ty, Ty::Cache("InnerCache".to_owned()));
        assert_eq!(recipe.functions[&reset.bound.target].result, Ty::Unit);
        if objects {
            assert_object_bindings(recipe, shape);
        } else {
            assert_eq!(
                parameter_call(recipe, "entry_is_valid", "leaf", constant).arguments,
                vec![entry_parameters[0].clone(), entry_parameters[1].clone()]
            );
        }
    }

    fn assert_object_bindings(recipe: &Recipe, shape: ParameterFixture) {
        assert_parameter_signature(recipe, "middle", "InnerCache");
        let upper = object_iteration(recipe, "entry_is_valid");
        let lower = object_iteration(recipe, "middle");
        for (owner, iteration) in [("entry_is_valid", &upper), ("middle", &lower)] {
            let id = function(recipe, owner);
            assert_eq!(
                iteration.collection.origin,
                Origin::Projection {
                    base: Box::new(recipe.functions[&id].parameters[0].origin.clone()),
                    member: "serde_json::Value::Object".to_owned(),
                }
            );
        }
        let entry = function(recipe, "entry_is_valid");
        let middle = function(recipe, "middle");
        let entry_parameters = &recipe.functions[&entry].parameters;
        let middle_parameters = &recipe.functions[&middle].parameters;
        let selected = if matches!(shape, ParameterFixture::ObjectAncestor) {
            entry_parameters[0].clone()
        } else {
            upper.parameters[1].clone()
        };
        let linear = SourceBoundCoeff {
            constant: 0,
            nodes: 1,
        };
        assert_eq!(
            parameter_call(recipe, "entry_is_valid", "middle", linear).arguments,
            vec![selected, entry_parameters[1].clone()]
        );
        assert_eq!(
            parameter_call(recipe, "middle", "leaf", linear).arguments,
            vec![lower.parameters[1].clone(), middle_parameters[1].clone()]
        );
        assert_ne!(upper.parameters[0].ty, upper.parameters[1].ty);
    }

    // Expected coefficients are literal inputs. Only identities/bindings are
    // projected from Recipe; no expected coefficient calls the deriver.
    fn parameterized_expected(
        recipe: &Recipe,
        cap: NodeCapData,
        attempts: u64,
        object_coefficients: Option<(u64, u64)>,
    ) -> SourceBounds {
        let constant = SourceBoundCoeff {
            constant: 1,
            nodes: 0,
        };
        let mut calls = vec![
            parameter_call(recipe, "is_valid", "entry_is_valid", constant).bound,
            parameter_call(recipe, "entry_is_valid", "InnerCache::reset", constant).bound,
        ];
        let callbacks = if let Some((leaf_nodes, callback_nodes)) = object_coefficients {
            calls.push(
                parameter_call(
                    recipe,
                    "entry_is_valid",
                    "middle",
                    SourceBoundCoeff {
                        constant: 0,
                        nodes: 1,
                    },
                )
                .bound,
            );
            calls.push(
                parameter_call(
                    recipe,
                    "middle",
                    "leaf",
                    SourceBoundCoeff {
                        constant: 0,
                        nodes: leaf_nodes,
                    },
                )
                .bound,
            );
            SourceBoundCoeff {
                constant: 0,
                nodes: callback_nodes,
            }
        } else {
            calls.push(parameter_call(recipe, "entry_is_valid", "leaf", constant).bound);
            SourceBoundCoeff {
                constant: 0,
                nodes: 0,
            }
        };
        SourceBounds {
            roots: recipe.roots.clone(),
            cap,
            attempts,
            helper_calls: calls,
            iterator_callbacks_per_attempt: callbacks,
            required_sources: requirements(),
        }
    }

    #[test]
    fn parameterized_calls_preserve_instance_and_cache_bindings() {
        let recipe = parameterized_fixture(ParameterFixture::Boolean);
        assert_parameter_bindings(&recipe, ParameterFixture::Boolean);
        let cap = NodeCapData { nodes: 7 };
        assert_eq!(measured_nodes(&json!(true), cap), 1);
        let literal = parameterized_expected(&recipe, cap, 1, None);
        assert_eq!(literal.helper_calls.len(), 3);
        assert_eq!(
            literal
                .helper_calls
                .iter()
                .map(|call| call.per_attempt)
                .collect::<Vec<_>>(),
            vec![
                SourceBoundCoeff {
                    constant: 1,
                    nodes: 0
                };
                3
            ]
        );
        assert_eq!(
            literal.iterator_callbacks_per_attempt,
            SourceBoundCoeff {
                constant: 0,
                nodes: 0
            }
        );
        assert_eq!(derive_source_bounds(&recipe, cap, 1), Ok(literal));
        assert_eq!(
            derive_source_bounds(&recipe, cap, 0),
            Ok(parameterized_expected(&recipe, cap, 0, None))
        );
    }

    #[test]
    fn object_entry_values_partition_across_parameterized_helpers() {
        let recipe = parameterized_fixture(ParameterFixture::ObjectChildren);
        assert_parameter_bindings(&recipe, ParameterFixture::ObjectChildren);
        let cap = NodeCapData { nodes: 17 };
        let witness = json!({"a": {"x": true, "y": true}, "b": {"z": true}});
        let nodes = measured_nodes(&witness, cap);
        assert_eq!(nodes, 11);
        let rows = witness.as_object().unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows["a"].as_object().unwrap().len(), 2);
        assert_eq!(rows["b"].as_object().unwrap().len(), 1);
        assert_eq!(
            rows["a"]
                .as_object()
                .unwrap()
                .len()
                .checked_add(rows["b"].as_object().unwrap().len()),
            Some(3)
        );
        assert_eq!(rows.len().checked_add(3), Some(5));
        let literal = parameterized_expected(&recipe, cap, 1, Some((1, 1)));
        assert_eq!(literal.helper_calls.len(), 4);
        assert_eq!(at_nodes(literal.helper_calls[2].per_attempt, nodes), 11);
        assert_eq!(at_nodes(literal.helper_calls[3].per_attempt, nodes), 11);
        assert_eq!(at_nodes(literal.iterator_callbacks_per_attempt, nodes), 11);
        // Actual 2/3 helper entries and five callbacks are below these ceilings;
        // the two wrapper/reset entries remain separate constant occurrences.
        assert_eq!(derive_source_bounds(&recipe, cap, 1), Ok(literal));
        assert_eq!(
            derive_source_bounds(&recipe, cap, 0),
            Ok(parameterized_expected(&recipe, cap, 0, Some((1, 1))))
        );
    }

    #[test]
    fn object_ancestor_rescans_require_key_funded_cap_lifting() {
        let recipe = parameterized_fixture(ParameterFixture::ObjectAncestor);
        assert_parameter_bindings(&recipe, ParameterFixture::ObjectAncestor);
        let cap = NodeCapData { nodes: 13 };
        let witness = json!({"a": true, "b": true, "c": true});
        let nodes = measured_nodes(&witness, cap);
        assert_eq!((cap.nodes, nodes), (13, 7));
        let members = u64::try_from(witness.as_object().unwrap().len()).unwrap();
        assert_eq!(members, 3);
        assert_eq!(members.checked_mul(members), Some(9));
        assert_eq!(members.checked_add(9), Some(12));
        assert!(9 > nodes);
        // Each map member funds a key and a value. M(13)=6, M(19)=9.
        // n*n <= M(C)*J; n+n*n <= (1+M(C))*J, not exact witness counts.
        let literal = parameterized_expected(&recipe, cap, 1, Some((6, 7)));
        assert_eq!(at_nodes(literal.helper_calls[3].per_attempt, nodes), 42);
        assert_eq!(at_nodes(literal.iterator_callbacks_per_attempt, nodes), 49);
        assert_eq!(derive_source_bounds(&recipe, cap, 1), Ok(literal));
        let larger = NodeCapData { nodes: 19 };
        assert_eq!(measured_nodes(&witness, larger), 7);
        let larger_literal = parameterized_expected(&recipe, larger, 1, Some((9, 10)));
        assert_eq!(
            at_nodes(larger_literal.helper_calls[3].per_attempt, nodes),
            63
        );
        assert_eq!(
            at_nodes(larger_literal.iterator_callbacks_per_attempt, nodes),
            70
        );
        assert_eq!(derive_source_bounds(&recipe, larger, 1), Ok(larger_literal));
        assert_eq!(
            derive_source_bounds(&recipe, cap, 0),
            Ok(parameterized_expected(&recipe, cap, 0, Some((6, 7))))
        );
        for attempts in [1, 0] {
            assert_eq!(
                derive_source_bounds(&recipe, NodeCapData { nodes: u64::MAX }, attempts),
                Err(Refusal::Overflow)
            );
        }
    }

    // These are fixture-shape accessors, never a second source recognizer.
    fn wrapper_call_mut(recipe: &mut Recipe) -> &mut Op {
        let id = function(recipe, "is_valid");
        let Kind::Scope { steps, .. } = &mut recipe.functions.get_mut(&id).unwrap().body.kind
        else {
            panic!("fixture wrapper scope");
        };
        assert_eq!(steps.len(), 1);
        assert!(matches!(&steps[0].kind, Kind::Call { .. }));
        &mut steps[0]
    }

    fn object_iteration_mut(recipe: &mut Recipe) -> &mut Op {
        let id = function(recipe, "entry_is_valid");
        let Kind::Scope { steps, .. } = &mut recipe.functions.get_mut(&id).unwrap().body.kind
        else {
            panic!("fixture entry scope");
        };
        assert_eq!(steps.len(), 2);
        let Kind::Choice { arms, .. } = &mut steps[1].kind else {
            panic!("fixture object match");
        };
        assert_eq!(arms.len(), 2);
        assert!(matches!(&arms[0].body.kind, Kind::Iterate { .. }));
        &mut arms[0].body
    }

    #[derive(Clone, Copy)]
    enum CacheDrift {
        ArgumentOnly,
        InventedOrigin,
        FormalOrigin,
    }

    fn cache_mutant(recipe: &Recipe, drift: CacheDrift, site: &Site) -> Recipe {
        let mut changed = recipe.clone();
        if matches!(drift, CacheDrift::FormalOrigin) {
            let id = function(&changed, "entry_is_valid");
            let formal = &mut changed.functions.get_mut(&id).unwrap().parameters[1];
            assert_eq!(
                formal.origin,
                Origin::Parameter {
                    function: id,
                    ordinal: 1
                }
            );
            formal.origin = Origin::Temporary(site.clone());
        } else {
            let Kind::Call {
                arguments,
                evaluation,
                ..
            } = &mut wrapper_call_mut(&mut changed).kind
            else {
                panic!("fixture wrapper call");
            };
            assert_eq!(arguments.len(), 2);
            assert_eq!(arguments[1], evaluation[1].value);
            assert!(
                matches!(&arguments[1].origin, Origin::Projection { member, .. } if member == "__inner")
            );
            arguments[1].origin = Origin::Temporary(site.clone());
            if matches!(drift, CacheDrift::InventedOrigin) {
                evaluation[1].value = arguments[1].clone();
                assert_eq!(arguments[1], evaluation[1].value);
            } else {
                assert_ne!(arguments[1], evaluation[1].value);
            }
        }
        changed
    }

    #[derive(Clone, Copy)]
    enum ObjectDrift {
        KeySlot,
        ValueSlot,
        Declaration,
        Unborrowed,
        Protocol,
    }

    fn object_mutant(recipe: &Recipe, drift: ObjectDrift) -> Recipe {
        let mut changed = recipe.clone();
        let Kind::Iterate {
            bound,
            parameters,
            callee,
            body,
            ..
        } = &mut object_iteration_mut(&mut changed).kind
        else {
            panic!("fixture object iterator");
        };
        assert_eq!(parameters.len(), 2);
        match drift {
            ObjectDrift::KeySlot | ObjectDrift::ValueSlot => {
                let (ordinal, before, after) = if matches!(drift, ObjectDrift::KeySlot) {
                    (0, "0", "1")
                } else {
                    (1, "1", "0")
                };
                let Kind::Call { .. } = &body.kind else {
                    panic!("fixture member call");
                };
                let Origin::Projection { member, .. } = &mut parameters[ordinal].origin else {
                    panic!("fixture tuple member origin");
                };
                assert_eq!(member.as_str(), before);
                *member = after.to_owned();
                assert_eq!(parameters[0].ty, Ty::String);
                assert_eq!(parameters[1].ty, Ty::Value);
            }
            ObjectDrift::Declaration => {
                let mut before = body.site.clone();
                before.lexical.push(1);
                assert_eq!(parameters[1].declaration.as_ref(), Some(&before));
                parameters[1].declaration = Some(Site {
                    function: before.function,
                    lexical: vec![999],
                });
            }
            ObjectDrift::Unborrowed => {
                assert!(bound.collection.borrowed);
                bound.collection.borrowed = false;
            }
            ObjectDrift::Protocol => {
                assert_eq!(callee.as_str(), "Iterator::all");
                *callee = "Iterator::any".to_owned();
            }
        }
        changed
    }

    #[test]
    fn cache_and_object_binder_drift_are_independently_refused() {
        let recipe = parameterized_fixture(ParameterFixture::ObjectChildren);
        assert_parameter_bindings(&recipe, ParameterFixture::ObjectChildren);
        let cap = NodeCapData { nodes: 17 };
        assert_eq!(
            derive_source_bounds(&recipe, cap, 1),
            Ok(parameterized_expected(&recipe, cap, 1, Some((1, 1))))
        );
        let wrapper = parameter_call(
            &recipe,
            "is_valid",
            "entry_is_valid",
            SourceBoundCoeff {
                constant: 1,
                nodes: 0,
            },
        )
        .bound
        .site;
        for drift in [
            CacheDrift::ArgumentOnly,
            CacheDrift::InventedOrigin,
            CacheDrift::FormalOrigin,
        ] {
            let changed = cache_mutant(&recipe, drift, &wrapper);
            for attempts in [1, 0] {
                assert_eq!(
                    derive_source_bounds(&changed, cap, attempts),
                    Err(Refusal::CallBinding(wrapper.clone()))
                );
            }
        }
        let site = object_iteration(&recipe, "entry_is_valid").site;
        for drift in [
            ObjectDrift::KeySlot,
            ObjectDrift::ValueSlot,
            ObjectDrift::Declaration,
            ObjectDrift::Unborrowed,
            ObjectDrift::Protocol,
        ] {
            let changed = object_mutant(&recipe, drift);
            for attempts in [1, 0] {
                assert_eq!(
                    derive_source_bounds(&changed, cap, attempts),
                    Err(Refusal::IterationBinding(site.clone()))
                );
            }
        }
    }
}

#[cfg(test)]
mod coupled_tests {
    use super::{
        ConstantFactoryBounds, ConstantHelperBound, CoupledDuty, CoupledFactoryBounds,
        CoupledPopulation, CoupledRefusal, CoupledSearchBounds, Kind, NodeCapData, Occurrences, Op,
        OptionalCallbackBound, Origin, OwnEvent, OwnOccurrences, Primitive, ProgramFactoryBound,
        Recipe, Refusal, Site, coupled_factory_bounds, coupled_search_bounds, derive_source_bounds,
    };
    use crate::schema_validation::{operations, storage};
    use auctioneer_provider::schema::{SchemaInputLimits, measure_schema_input};
    use quote::{ToTokens as _, quote};
    use serde_json::{Value, json};
    use std::collections::{BTreeMap, BTreeSet};

    const OWNER: &str = "fake_coupled_owner";
    const MARKER: &str = "Coupled";
    const INITIALIZER: &str = "__coupled_impl::initialize_regexes";
    const FACTORY: &str = "__coupled_impl::new_search_cache";
    const PUBLIC_FACTORY: &str = "Coupled::new_search_cache";
    const PUBLIC_VALIDATION: &str = "Coupled::is_valid";

    struct Fixture {
        syntax: syn::File,
        recipe: Recipe,
        graph: Value,
    }

    fn programs(two: bool) -> Vec<String> {
        if two {
            vec![
                "__coupled_impl::PATTERN_0_REGEX".to_owned(),
                "__coupled_impl::PATTERN_1_REGEX".to_owned(),
            ]
        } else {
            vec![]
        }
    }

    fn program_tokens(two: bool) -> proc_macro2::TokenStream {
        if !two {
            return quote! {};
        }
        quote! {
            static PATTERN_0_REGEX: __Lazy<Option<__ra::meta::Regex>> = __Lazy::new(|| {
                __ra::meta::Regex::builder()
                    .configure(__ra::meta::Regex::config()
                        .match_kind(__ra::MatchKind::LeftmostFirst).utf8_empty(true)
                        .nfa_size_limit(Some(65_536)).hybrid_cache_capacity(65_536).pool_capacity(1))
                    .syntax(__ra::util::syntax::Config::default().utf8(true)).build("a").ok()
            });
            static PATTERN_1_REGEX: __Lazy<Option<__ra::meta::Regex>> = __Lazy::new(|| {
                __ra::meta::Regex::builder()
                    .configure(__ra::meta::Regex::config()
                        .match_kind(__ra::MatchKind::LeftmostFirst).utf8_empty(true)
                        .nfa_size_limit(Some(65_536)).hybrid_cache_capacity(65_536).pool_capacity(1))
                    .syntax(__ra::util::syntax::Config::default().utf8(true)).build("b").ok()
            });
        }
    }

    fn coupled_syntax(two: bool) -> syn::File {
        let statics = program_tokens(two);
        let (fields, initializers, readiness) = if two {
            (
                quote! { pattern_0_cache: __ra::meta::Cache, pattern_1_cache: __ra::meta::Cache, },
                quote! {
                    pattern_0_cache: PATTERN_0_REGEX.as_ref()?.create_cache(),
                    pattern_1_cache: PATTERN_1_REGEX.as_ref()?.create_cache(),
                },
                quote! {
                    ready &= PATTERN_0_REGEX.as_ref().is_some();
                    ready &= PATTERN_1_REGEX.as_ref().is_some();
                },
            )
        } else {
            (quote! {}, quote! {}, quote! {})
        };
        syn::parse2(quote! {
            struct Coupled;
            struct CoupledSearchCache { __inner: __coupled_impl::__SearchCache }
            impl Coupled {
                #[doc = " Initializes every generated pattern regex, including after a"]
                #[doc = " failed constructor. Returns false if any cached construction"]
                #[doc = " failed. Repeated calls do not reconstruct or retry regexes."]
                #[doc = " This does not initialize custom formats or bound search caches."]
                pub fn initialize_regexes() -> bool { __coupled_impl::initialize_regexes() }
                pub fn new_search_cache() -> Option<CoupledSearchCache> {
                    __coupled_impl::new_search_cache().map(|__inner| CoupledSearchCache { __inner })
                }
                pub fn is_valid(instance: &serde_json::Value, __cache: &mut CoupledSearchCache) -> bool {
                    { __coupled_impl::entry_is_valid(instance, &mut __cache.__inner) }
                }
            }
            #[doc(hidden)]
            #[allow(non_snake_case, dead_code, unused_imports, unused_variables, unreachable_code, clippy::all)]
            mod __coupled_impl {
                use regex_automata as __ra;
                use std::sync::LazyLock as __Lazy;
                #statics
                pub(super) struct __SearchCache { #fields }
                impl __SearchCache { fn reset(&mut self) {} }
                pub(super) fn initialize_regexes() -> bool {
                    let mut ready = true;
                    #readiness
                    ready
                }
                pub(super) fn new_search_cache() -> Option<__SearchCache> {
                    if !initialize_regexes() { return None; }
                    Some(__SearchCache { #initializers })
                }
                pub(super) fn entry_is_valid(instance: &serde_json::Value, __cache: &mut __SearchCache) -> bool {
                    __cache.reset();
                    match instance {
                        serde_json::Value::Array(arr) => arr.iter().all(|instance| leaf(instance, __cache)),
                        _ => instance.is_boolean(),
                    }
                }
                fn leaf(instance: &serde_json::Value, __cache: &mut __SearchCache) -> bool {
                    instance.is_boolean()
                }
            }
        }).unwrap()
    }

    fn graph() -> Value {
        // Auxiliary DATA only, never a descriptor or source-authority constructor.
        json!({"auxiliary":{
            "dispatch_edges":[
                {"from":"validate_native","to":"Coupled","role":"validation-call-cache-factory"},
                {"from":"validate_native","to":"Coupled","role":"is-valid-with-call-cache"}
            ],
            "roots":[{"kind":"inline-retention-row",
                "details":{"owner":OWNER,"marker":MARKER,"cache":"CoupledSearchCache"}}]
        }})
    }

    fn fixture(two: bool) -> Fixture {
        let syntax = coupled_syntax(two);
        let classified = operations::classify_source_body(&syntax, &[], &[]);
        assert!(
            classified.is_ok(),
            "canonical fixture classification: {classified:?}"
        );
        let recipe = classified.unwrap().recipe().clone();
        let graph = graph();
        let schedule_result = storage::owner_schedule_data(&recipe, &graph, OWNER, MARKER);
        assert!(
            schedule_result.is_ok(),
            "existing factory owner setup: {schedule_result:?}"
        );
        let schedule = schedule_result.unwrap();
        assert_eq!(
            schedule.roots(),
            (
                function(&recipe, PUBLIC_FACTORY),
                function(&recipe, PUBLIC_VALIDATION)
            )
        );
        assert_eq!(
            recipe.roots,
            vec![
                function(&recipe, PUBLIC_VALIDATION),
                function(&recipe, PUBLIC_FACTORY)
            ]
        );
        assert_eq!(
            recipe.initialization,
            BTreeMap::from([(INITIALIZER.to_owned(), programs(two))])
        );
        let fields: Vec<_> = schedule
            .initializers()
            .map(|(field, program, _, prior)| {
                (field.to_owned(), program.to_owned(), prior.to_vec())
            })
            .collect();
        let expected = if two {
            vec![
                (
                    "pattern_0_cache".to_owned(),
                    programs(true)[0].clone(),
                    vec![],
                ),
                (
                    "pattern_1_cache".to_owned(),
                    programs(true)[1].clone(),
                    vec!["pattern_0_cache".to_owned()],
                ),
            ]
        } else {
            vec![]
        };
        assert_eq!(fields, expected);
        assert!(schedule.callbacks().next().is_none());
        Fixture {
            syntax,
            recipe,
            graph,
        }
    }

    fn function(recipe: &Recipe, name: &str) -> usize {
        let found: Vec<_> = recipe
            .functions
            .iter()
            .filter(|(_, function)| function.identity == name)
            .map(|(id, _)| *id)
            .collect();
        assert_eq!(found.len(), 1, "one fixture function: {name}");
        found[0]
    }

    fn site(recipe: &Recipe, owner: &str, mut predicate: impl FnMut(&Op) -> bool) -> Site {
        let mut found = Vec::new();
        operations::model::walk(
            &recipe.functions[&function(recipe, owner)].body,
            &mut |op| {
                if predicate(op) {
                    found.push(op.site.clone());
                }
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(found.len(), 1, "one independent source site in {owner}");
        found.pop().unwrap()
    }

    fn helper(
        recipe: &Recipe,
        source_function: &str,
        target_function: &str,
        upper: u64,
    ) -> ConstantHelperBound {
        let target = function(recipe, target_function);
        ConstantHelperBound {
            site: site(
                recipe,
                source_function,
                |op| matches!(&op.kind, Kind::Call { target: id, .. } if *id == target),
            ),
            target,
            upper,
        }
    }

    fn program_bounds(recipe: &Recipe, two: bool, upper: u64) -> Vec<ProgramFactoryBound> {
        programs(two)
            .into_iter()
            .enumerate()
            .map(|(ordinal, program)| {
                let from_program = |op: &Op, lemma, callee: &str| {
                    matches!(&op.kind,
                Kind::Primitive { lemma: actual, callee: name, receiver: Some(receiver), .. }
                if *actual == lemma && name.ends_with(callee)
                    && receiver.origin == Origin::Static(program.clone()))
                };
                ProgramFactoryBound {
                    field: format!("pattern_{ordinal}_cache"),
                    initializer_probe: site(recipe, INITIALIZER, |op| {
                        from_program(op, Primitive::Readiness, "::as_ref")
                    }),
                    constructor: site(recipe, FACTORY, |op| {
                        from_program(op, Primitive::CacheConstruction, "Regex::create_cache")
                    }),
                    completed_siblings: if ordinal == 0 {
                        vec![]
                    } else {
                        vec!["pattern_0_cache".to_owned()]
                    },
                    program,
                    initializer_checks_upper: upper,
                    constructor_calls_upper: upper,
                }
            })
            .collect()
    }

    fn duties() -> BTreeSet<CoupledDuty> {
        BTreeSet::from([
            CoupledDuty::CallerPopulations,
            CoupledDuty::SourceBinding,
            CoupledDuty::ValidationTraversal,
            CoupledDuty::SearchMultiplicity,
            CoupledDuty::PrimitiveSourceCalls,
            CoupledDuty::OrdinaryWork,
            CoupledDuty::OrdinaryCleanup,
            CoupledDuty::PartialConstructionCleanup,
        ])
    }

    fn factory_source_bounds(
        case: &Fixture,
        cap: u64,
        population: CoupledPopulation,
    ) -> CoupledSearchBounds {
        coupled_search_bounds(&case.recipe, &case.graph, OWNER, MARKER, cap, population).unwrap()
    }

    fn assert_shared_factory_source_work() {
        for (two, each, three) in [
            (false, [19, 1, 0], [57, 3, 0]),
            (true, [37, 3, 2], [111, 9, 6]),
        ] {
            let case = fixture(two);
            for cap in [7, 11] {
                for (factories, validations, totals) in
                    [(0, 0, [0; 3]), (3, 0, three), (3, 2, three), (0, 7, [0; 3])]
                {
                    let population = CoupledPopulation {
                        factories,
                        validations,
                    };
                    let bounds = factory_source_bounds(&case, cap, population);
                    assert_eq!(
                        bounds.factory_own_source_work(&case.recipe),
                        Ok([
                            (each[0], totals[0]),
                            (each[1], totals[1]),
                            (each[2], totals[2]),
                        ]),
                    );
                    assert_eq!(bounds.input.population, population);
                    assert_eq!(
                        bounds.input.factory.completed_prefixes.len(),
                        if two { 3 } else { 1 }
                    );
                }
            }
        }
    }

    fn assert_shared_factory_source_refusals() {
        let case = fixture(true);
        for factories in [0, 3] {
            let population = CoupledPopulation {
                factories,
                validations: 2,
            };
            let original = factory_source_bounds(&case, 7, population);
            assert_eq!(
                original.factory_own_source_work(&case.recipe).map(|_| ()),
                Ok(())
            );
            let mut changed = case.recipe.clone();
            assert!(!changed.roots.is_empty());
            changed.roots.clear();
            assert_eq!(
                original.factory_own_source_work(&changed),
                Err(CoupledRefusal::BoundaryCoverage)
            );
            let mut initialization = case.recipe.clone();
            assert!(!initialization.initialization.is_empty());
            initialization.initialization.clear();
            assert_eq!(
                original.factory_own_source_work(&initialization),
                Err(CoupledRefusal::BoundaryCoverage),
            );
            let mut stale = factory_source_bounds(&case, 7, population);
            assert_eq!(stale.input.factory.entries_upper, factories);
            stale.input.factory.entries_upper ^= 1;
            assert_eq!(
                stale.factory_own_source_work(&case.recipe),
                Err(CoupledRefusal::BoundaryCoverage),
            );
            let mut prefix = factory_source_bounds(&case, 7, population);
            let first = prefix.input.factory.programs.first_mut().unwrap();
            assert!(first.completed_siblings.is_empty());
            first
                .completed_siblings
                .push("not_a_completed_field".into());
            assert_eq!(
                prefix.factory_own_source_work(&case.recipe),
                Err(CoupledRefusal::BoundaryCoverage),
            );
            assert_eq!(
                original.factory_own_source_work(&short_circuit_initializer(&case)),
                Err(CoupledRefusal::BoundaryCoverage),
            );
        }
        assert_shared_factory_source_overflow();
    }

    fn assert_shared_factory_source_overflow() {
        let case = fixture(false);
        let at = 970_881_267_037_344_821;
        let accepted = factory_source_bounds(
            &case,
            7,
            CoupledPopulation {
                factories: at,
                validations: 0,
            },
        );
        assert_eq!(
            accepted.factory_own_source_work(&case.recipe),
            Ok([
                (19, 18_446_744_073_709_551_599),
                (1, 970_881_267_037_344_821),
                (0, 0)
            ]),
        );
        let refused = factory_source_bounds(
            &case,
            7,
            CoupledPopulation {
                factories: at + 1,
                validations: 0,
            },
        );
        assert_eq!(
            refused.factory_own_source_work(&case.recipe),
            Err(CoupledRefusal::Overflow),
        );
        for event in [
            OwnEvent::SourceVisit,
            OwnEvent::ControlVisit,
            OwnEvent::ScalarComparison,
        ] {
            let mut own = OwnOccurrences::default();
            own.record(
                event,
                Occurrences {
                    constant: u64::MAX,
                    ..Default::default()
                },
            )
            .unwrap();
            assert_eq!(
                own.record(
                    event,
                    Occurrences {
                        constant: 1,
                        ..Default::default()
                    }
                ),
                Err(Refusal::Overflow),
            );
        }
    }

    fn expected(
        fixture: &Fixture,
        two: bool,
        cap: u64,
        population: CoupledPopulation,
        root_total: u64,
        readiness_total: u64,
    ) -> CoupledFactoryBounds {
        let recipe = &fixture.recipe;
        let factory = population.factories;
        CoupledFactoryBounds {
            roots: recipe.roots.clone(),
            initialization: recipe.initialization.clone(),
            population,
            node_cap: cap,
            root_entries_upper: root_total,
            validation_root: function(recipe, PUBLIC_VALIDATION),
            factory: ConstantFactoryBounds {
                root: function(recipe, PUBLIC_FACTORY),
                entries_upper: factory,
                helpers: vec![
                    helper(recipe, PUBLIC_FACTORY, FACTORY, factory),
                    helper(recipe, FACTORY, INITIALIZER, factory),
                ],
                wrapper_map: OptionalCallbackBound {
                    site: site(recipe, PUBLIC_FACTORY, |op| {
                        matches!(&op.kind,
                        Kind::Callback { callee, .. } if callee == "Option::map")
                    }),
                    minimum: 0,
                    maximum: factory,
                },
                initializer_checks_upper: readiness_total,
                programs: program_bounds(recipe, two, factory),
                completed_prefixes: if two {
                    vec![
                        vec![],
                        vec!["pattern_0_cache".to_owned()],
                        vec!["pattern_0_cache".to_owned(), "pattern_1_cache".to_owned()],
                    ]
                } else {
                    vec![vec![]]
                },
            },
            input_partition: None,
            required: duties(),
        }
    }

    fn derive(
        fixture: &Fixture,
        cap: u64,
        population: CoupledPopulation,
    ) -> Result<CoupledFactoryBounds, CoupledRefusal> {
        coupled_factory_bounds(
            &fixture.recipe,
            &fixture.graph,
            OWNER,
            MARKER,
            cap,
            population,
        )
    }

    #[test]
    fn coupled_factories_keep_constant_work_separate_from_input_traversals() {
        for (two, readiness) in [(false, 0), (true, 6)] {
            let fixture = fixture(two);
            let population = CoupledPopulation {
                factories: 3,
                validations: 2,
            };
            assert_eq!(
                derive(&fixture, 7, population),
                Ok(expected(&fixture, two, 7, population, 5, readiness))
            );
            let seven = derive(&fixture, 7, population).unwrap();
            let eleven = derive(&fixture, 11, population).unwrap();
            assert_eq!(seven.factory, eleven.factory);
            assert_eq!((seven.node_cap, eleven.node_cap), (7, 11));
            assert_eq!(seven.factory.entries_upper, 3);
            assert_eq!(
                seven
                    .factory
                    .helpers
                    .iter()
                    .map(|row| row.upper)
                    .collect::<Vec<_>>(),
                [3, 3]
            );
            assert_eq!(
                (
                    seven.factory.wrapper_map.minimum,
                    seven.factory.wrapper_map.maximum
                ),
                (0, 3)
            );
            for row in &seven.factory.programs {
                assert_eq!(
                    (row.initializer_checks_upper, row.constructor_calls_upper),
                    (3, 3)
                );
            }
            let value = json!([true, true, true]);
            let measured = measure_schema_input(
                &value,
                SchemaInputLimits {
                    serialized_bytes: 0x0001_0000,
                    nodes: 7,
                    depth: 32,
                },
            )
            .unwrap();
            assert_eq!(measured.nodes, 4);
            assert_eq!(value.as_array().unwrap().len(), 3);
            assert_eq!(
                (seven.input_partition, eleven.input_partition),
                (None, None)
            );
            // The whole coupled input grammar is still unsupported, not a
            // pruned validation-only success or a fallback to the old counter.
            assert_eq!(
                derive_source_bounds(&fixture.recipe, NodeCapData { nodes: 7 }, 2),
                Err(Refusal::Source(operations::Refusal::UnsupportedSource))
            );
        }
        assert_shared_factory_source_work();
    }

    #[test]
    fn factory_readiness_prefixes_and_source_duties_survive_zero_entries() {
        let fixture = fixture(true);
        let population = CoupledPopulation {
            factories: 3,
            validations: 2,
        };
        assert_eq!(
            derive(&fixture, 7, population),
            Ok(expected(&fixture, true, 7, population, 5, 6))
        );
        let zero = CoupledPopulation {
            factories: 0,
            validations: 0,
        };
        assert_eq!(
            derive(&fixture, 7, zero),
            Ok(expected(&fixture, true, 7, zero, 0, 0))
        );
        let bounds = derive(&fixture, 7, zero).unwrap();
        assert_eq!(bounds.factory.programs.len(), 2);
        assert_eq!(
            bounds.factory.completed_prefixes,
            [
                vec![],
                vec!["pattern_0_cache".to_owned()],
                vec!["pattern_0_cache".to_owned(), "pattern_1_cache".to_owned()]
            ]
        );
        assert_eq!(bounds.required, duties());
        assert_eq!(bounds.initialization, fixture.recipe.initialization);
        assert_eq!(bounds.roots, fixture.recipe.roots);
        assert_eq!(bounds.input_partition, None);
        let mut unknown = fixture.recipe.clone();
        let initializer = function(&unknown, INITIALIZER);
        let Kind::Scope { steps, .. } =
            &mut unknown.functions.get_mut(&initializer).unwrap().body.kind
        else {
            panic!("initializer block");
        };
        let Kind::Evaluate(_, operands) = &mut steps[1].kind else {
            panic!("eager readiness assignment");
        };
        let Kind::Primitive { arguments, .. } = &mut operands[1].kind else {
            panic!("is_some");
        };
        let probe = &mut arguments[0];
        let anchor = probe.site.clone();
        let mut unresolved = probe.clone();
        unresolved.kind = Kind::Call {
            target: usize::MAX,
            arguments: vec![],
            evaluation: vec![],
        };
        let Kind::Primitive { source_calls, .. } = &mut probe.kind else {
            panic!("readiness source probe");
        };
        assert!(source_calls.is_empty());
        source_calls.push(unresolved);
        for entries in [zero, population] {
            assert_eq!(
                coupled_factory_bounds(&unknown, &fixture.graph, OWNER, MARKER, 7, entries),
                Err(CoupledRefusal::SourceCalls(anchor.clone()))
            );
        }
    }

    fn short_circuit_initializer(fixture: &Fixture) -> Recipe {
        let mut syntax = fixture.syntax.clone();
        let module = syntax
            .items
            .iter_mut()
            .find_map(|item| {
                if let syn::Item::Mod(module) = item
                    && module.ident == "__coupled_impl"
                {
                    Some(module)
                } else {
                    None
                }
            })
            .unwrap();
        let function = module
            .content
            .as_mut()
            .unwrap()
            .1
            .iter_mut()
            .find_map(|item| {
                if let syn::Item::Fn(function) = item
                    && function.sig.ident == "initialize_regexes"
                {
                    Some(function)
                } else {
                    None
                }
            })
            .unwrap();
        let before: syn::Block = syn::parse_quote!({
            let mut ready = true;
            ready &= PATTERN_0_REGEX.as_ref().is_some();
            ready &= PATTERN_1_REGEX.as_ref().is_some();
            ready
        });
        assert_eq!(
            function.block.to_token_stream().to_string(),
            before.to_token_stream().to_string()
        );
        *function.block = syn::parse_quote!({
            PATTERN_0_REGEX.as_ref().is_some() && PATTERN_1_REGEX.as_ref().is_some()
        });
        let classified = operations::classify_source_body(&syntax, &[], &[]).unwrap();
        classified.recipe().clone()
    }

    fn assert_binding_mutants(fixture: &Fixture, population: CoupledPopulation) {
        let mut missing = fixture.recipe.clone();
        let factory = function(&missing, PUBLIC_FACTORY);
        let position = missing.roots.iter().position(|id| *id == factory).unwrap();
        assert_eq!(missing.roots.remove(position), factory);
        assert_eq!(
            coupled_factory_bounds(&missing, &fixture.graph, OWNER, MARKER, 7, population),
            Err(CoupledRefusal::RootBinding)
        );
        let mut duplicate = fixture.recipe.clone();
        duplicate.roots.push(factory);
        assert_eq!(
            coupled_factory_bounds(&duplicate, &fixture.graph, OWNER, MARKER, 7, population),
            Err(CoupledRefusal::RootBinding)
        );
        let mut initialization = fixture.recipe.clone();
        assert_eq!(
            initialization.initialization.remove(INITIALIZER),
            Some(programs(true))
        );
        assert_eq!(
            coupled_factory_bounds(
                &initialization,
                &fixture.graph,
                OWNER,
                MARKER,
                7,
                population
            ),
            Err(CoupledRefusal::Initialization)
        );
        let mut duplicate_program = fixture.recipe.clone();
        let programs = duplicate_program
            .initialization
            .get_mut(INITIALIZER)
            .unwrap();
        assert_eq!(programs.len(), 2);
        programs.push(programs[0].clone());
        assert_eq!(
            coupled_factory_bounds(
                &duplicate_program,
                &fixture.graph,
                OWNER,
                MARKER,
                7,
                population
            ),
            Err(CoupledRefusal::Initialization)
        );
        let mut graph = fixture.graph.clone();
        assert_eq!(
            graph["auxiliary"]["roots"][0]["details"]["cache"],
            "CoupledSearchCache"
        );
        graph["auxiliary"]["roots"][0]["details"]["cache"] = json!("OtherSearchCache");
        assert_eq!(
            coupled_factory_bounds(&fixture.recipe, &graph, OWNER, MARKER, 7, population),
            Err(CoupledRefusal::OwnerBinding)
        );
        let changed = short_circuit_initializer(fixture);
        storage::owner_schedule_data(&changed, &fixture.graph, OWNER, MARKER).unwrap();
        assert_eq!(
            coupled_factory_bounds(&changed, &fixture.graph, OWNER, MARKER, 7, population),
            Err(CoupledRefusal::Initializer)
        );
    }

    #[test]
    fn coupled_factory_bindings_and_overflow_refuse_independently() {
        let fixture = fixture(true);
        let population = CoupledPopulation {
            factories: 3,
            validations: 2,
        };
        assert_eq!(
            derive(&fixture, 7, population),
            Ok(expected(&fixture, true, 7, population, 5, 6))
        );
        for entries in [
            population,
            CoupledPopulation {
                factories: 0,
                validations: 0,
            },
        ] {
            assert_binding_mutants(&fixture, entries);
        }
        assert_eq!(u64::MAX.checked_mul(2), None);
        assert_eq!(
            derive(
                &fixture,
                7,
                CoupledPopulation {
                    factories: u64::MAX,
                    validations: 0
                }
            ),
            Err(CoupledRefusal::Overflow)
        );
        // Moving only validation entries must not change factory bounds.
        let no_validation = CoupledPopulation {
            factories: 3,
            validations: 0,
        };
        assert_eq!(
            derive(&fixture, 7, no_validation),
            Ok(expected(&fixture, true, 7, no_validation, 3, 6))
        );
        assert_shared_factory_source_refusals();
    }

    mod input_tests {
        use super::super::{
            Action, CallBound, Kind, NodeCapData, Op, Origin, SourceBoundCoeff, SourceBounds,
            SourceRequirement, coupled_factory_bounds, coupled_input_bounds,
        };
        use super::{
            CoupledFactoryBounds, CoupledPopulation, CoupledRefusal, FACTORY, Fixture, INITIALIZER,
            MARKER, OWNER, PUBLIC_VALIDATION, Recipe, expected, fixture as factory_fixture,
            function, programs,
        };
        use crate::schema_validation::operations;
        use auctioneer_provider::schema::{SchemaInputLimits, measure_schema_input};
        use serde_json::json;
        use std::collections::BTreeSet;

        const STRING_LEAF: &str = "__coupled_impl::string_leaf";
        const SENTINEL: &str = "__coupled_impl::sentinel";
        const KEY_LEAF: &str = "__coupled_impl::key_leaf";
        const ENTRY: &str = "__coupled_impl::entry_is_valid";
        const RESET: &str = "__coupled_impl::__SearchCache::reset";
        const LEAF: &str = "__coupled_impl::leaf";

        #[test]
        fn erased_wrappers_change_only_expression_addresses() {
            let expected = super::super::Site {
                function: 7,
                lexical: vec![0, 1, 2],
            };
            for lexical in [vec![0, 1, 2], vec![0, 1, 2, 0], vec![0, 1, 2, 0, 0]] {
                let actual = super::super::Site {
                    function: 7,
                    lexical,
                };
                assert!(super::super::expression_site(&actual, &expected));
            }
            for actual in [
                super::super::Site {
                    function: 8,
                    lexical: vec![0, 1, 2],
                },
                super::super::Site {
                    function: 7,
                    lexical: vec![0, 1],
                },
                super::super::Site {
                    function: 7,
                    lexical: vec![0, 1, 3],
                },
                super::super::Site {
                    function: 7,
                    lexical: vec![0, 1, 2, 0, 1],
                },
            ] {
                assert!(!super::super::expression_site(&actual, &expected));
            }
            let mut fixture = local_fixture();
            let scope = object_scope(&mut fixture.recipe);
            let Kind::Scope {
                steps: original_steps,
                ..
            } = &scope.kind
            else {
                panic!("object local scope");
            };
            assert!(super::super::scope_sites(scope, original_steps));
            let mut changed = scope.clone();
            let Kind::Scope {
                steps: changed_steps,
                ..
            } = &mut changed.kind
            else {
                panic!("cloned object scope");
            };
            assert!(matches!(&changed_steps[0].kind, Kind::Bind { .. }));
            changed_steps[0].site.lexical.push(0);
            let Kind::Scope {
                steps: final_steps, ..
            } = &changed.kind
            else {
                panic!("changed object scope");
            };
            assert!(!super::super::scope_sites(&changed, final_steps));
        }

        fn input(
            fixture: &Fixture,
            cap: u64,
            population: CoupledPopulation,
        ) -> Result<CoupledFactoryBounds, CoupledRefusal> {
            coupled_input_bounds(
                &fixture.recipe,
                &fixture.graph,
                OWNER,
                MARKER,
                cap,
                population,
            )
        }

        fn input_call(
            recipe: &Recipe,
            source_function: &str,
            target_function: &str,
            ordinal: usize,
            count: usize,
            coefficient: SourceBoundCoeff,
        ) -> CallBound {
            let target = function(recipe, target_function);
            let mut calls = Vec::new();
            operations::model::walk(
                &recipe.functions[&function(recipe, source_function)].body,
                &mut |op| {
                    if let Kind::Call {
                        target: id,
                        arguments,
                        evaluation,
                    } = &op.kind
                        && *id == target
                    {
                        assert_eq!(arguments.len(), evaluation.len());
                        for (argument, expression) in arguments.iter().zip(evaluation) {
                            assert_eq!(argument, &expression.value);
                        }
                        calls.push(CallBound {
                            site: op.site.clone(),
                            target,
                            formal_ordinal: 0,
                            formal: recipe.functions[&target].parameters[0].clone(),
                            actual: arguments[0].clone(),
                            per_attempt: coefficient,
                        });
                    }
                    Ok(())
                },
            )
            .unwrap();
            assert_eq!(calls.len(), count, "independent lexical call census");
            calls.remove(ordinal)
        }

        fn expected_input(
            fixture: &Fixture,
            two: bool,
            locals: bool,
            cap: u64,
            population: CoupledPopulation,
            totals: (u64, u64),
        ) -> CoupledFactoryBounds {
            let recipe = &fixture.recipe;
            let constant = SourceBoundCoeff {
                constant: 1,
                nodes: 0,
            };
            let member = SourceBoundCoeff {
                constant: 0,
                nodes: 1,
            };
            let mut calls = vec![
                input_call(recipe, PUBLIC_VALIDATION, ENTRY, 0, 1, constant),
                input_call(recipe, ENTRY, RESET, 0, 1, constant),
                input_call(recipe, ENTRY, LEAF, 0, if locals { 2 } else { 1 }, member),
            ];
            if locals {
                calls.push(input_call(recipe, ENTRY, LEAF, 1, 2, member));
            }
            let mut result = expected(fixture, two, cap, population, totals.0, totals.1);
            result.input_partition = Some(SourceBounds {
                roots: vec![function(recipe, PUBLIC_VALIDATION)],
                cap: NodeCapData { nodes: cap },
                attempts: population.validations,
                helper_calls: calls,
                iterator_callbacks_per_attempt: member,
                required_sources: BTreeSet::from([
                    SourceRequirement::CanonicalRecipe,
                    SourceRequirement::BorrowedInputTree,
                    SourceRequirement::FormalActualBindings,
                    SourceRequirement::IteratorMemberProtocol,
                    SourceRequirement::CallerNodeCap,
                ]),
            });
            result
        }

        fn local_fixture() -> Fixture {
            let mut fixture = factory_fixture(true);
            let items = fixture
                .syntax
                .items
                .iter_mut()
                .find_map(|item| {
                    if let syn::Item::Mod(module) = item
                        && module.ident == "__coupled_impl"
                    {
                        Some(&mut module.content.as_mut().unwrap().1)
                    } else {
                        None
                    }
                })
                .unwrap();
            let entry = items
                .iter_mut()
                .find_map(|item| {
                    if let syn::Item::Fn(function) = item
                        && function.sig.ident == "entry_is_valid"
                    {
                        Some(function)
                    } else {
                        None
                    }
                })
                .unwrap();
            *entry.block = syn::parse_quote!({
                __cache.reset();
                match instance {
                    serde_json::Value::Object(obj) => {
                        let mut __req_0 = false;
                        let __object_pass = obj.iter().all(|(key, instance)| {
                            let mut covered = false;
                            match key.as_str() {
                                "a" => {
                                    if !leaf(instance, __cache) {
                                        return false;
                                    }
                                    __req_0 = true;
                                    covered = true;
                                }
                                _ => {}
                            }
                            if !covered {
                                if !leaf(instance, __cache) {
                                    return false;
                                }
                            }
                            true
                        });
                        __object_pass && __req_0
                    }
                    _ => instance.is_boolean(),
                }
            });
            let classified = operations::classify_source_body(&fixture.syntax, &[], &[]);
            assert!(
                classified.is_ok(),
                "local-flow fixture classification: {classified:?}"
            );
            fixture.recipe = classified.unwrap().recipe().clone();
            assert_eq!(
                fixture.recipe.initialization.get(INITIALIZER),
                Some(&programs(true))
            );
            let population = CoupledPopulation {
                factories: 3,
                validations: 2,
            };
            assert_eq!(
                coupled_factory_bounds(
                    &fixture.recipe,
                    &fixture.graph,
                    OWNER,
                    MARKER,
                    7,
                    population
                ),
                Ok(expected(&fixture, true, 7, population, 5, 6))
            );
            fixture
        }

        fn protocol_fixture(rescan: bool) -> Fixture {
            let mut fixture = factory_fixture(true);
            let items = fixture
                .syntax
                .items
                .iter_mut()
                .find_map(|item| {
                    if let syn::Item::Mod(module) = item
                        && module.ident == "__coupled_impl"
                    {
                        Some(&mut module.content.as_mut().unwrap().1)
                    } else {
                        None
                    }
                })
                .unwrap();
            let entry = items
                .iter_mut()
                .find_map(|item| {
                    if let syn::Item::Fn(function) = item
                        && function.sig.ident == "entry_is_valid"
                    {
                        Some(function)
                    } else {
                        None
                    }
                })
                .unwrap();
            let values = quote::quote! {
                obj.values().all(|instance| match instance {
                    serde_json::Value::String(s) => string_leaf(s, __cache),
                    serde_json::Value::Number(n) => jsonschema::__private::types::is_integer_draft4(n),
                    serde_json::Value::Bool(b) => *b,
                    _ => true,
                })
            };
            let object = if rescan {
                quote::quote! { 'pass: {
                    if (obj.len() as u64) < 1 { return false; }
                    for (key, instance) in obj.iter() {
                        let key_str = key.as_str();
                        if !key_leaf(key_str, __cache) { break 'pass false; }
                        if !(#values) { break 'pass false; }
                    }
                    true
                } }
            } else {
                quote::quote! {{
                    if (obj.len() as u64) < 1 { return false; }
                    #values
                }}
            };
            *entry.block = syn::parse2(quote::quote!({
                __cache.reset();
                match instance {
                    serde_json::Value::Object(obj) => #object,
                    _ => true,
                }
            }))
            .unwrap();
            items.push(syn::parse_quote! {
                fn string_leaf(subject: &str, __cache: &mut __SearchCache) -> bool {
                    PATTERN_0_REGEX.as_ref().is_some_and(|regex| {
                        sentinel(subject, __cache) && regex.search_half_with(
                            &mut __cache.pattern_0_cache,
                            &__ra::Input::new(subject).earliest(true),
                        ).is_some()
                    })
                }
            });
            items.push(syn::parse_quote! {
                fn sentinel(subject: &str, __cache: &mut __SearchCache) -> bool {
                    matches!(subject, "x" | "y")
                }
            });
            items.push(syn::parse_quote! {
                fn key_leaf(subject: &str, __cache: &mut __SearchCache) -> bool {
                    matches!(subject, "s" | "n")
                }
            });
            fixture.recipe = operations::classify_source_body(&fixture.syntax, &[], &[])
                .unwrap()
                .recipe()
                .clone();
            coupled_factory_bounds(
                &fixture.recipe,
                &fixture.graph,
                OWNER,
                MARKER,
                7,
                CoupledPopulation {
                    factories: 3,
                    validations: 2,
                },
            )
            .unwrap();
            fixture
        }

        fn helper_coefficients(
            bounds: &CoupledFactoryBounds,
            recipe: &Recipe,
            name: &str,
        ) -> Vec<(u64, u64)> {
            // The canonical recipe contains only reachable functions. The
            // positive rows below still require every expected helper once.
            let targets: Vec<_> = recipe
                .functions
                .iter()
                .filter(|(_, function)| function.identity == name)
                .map(|(id, _)| *id)
                .collect();
            assert!(targets.len() <= 1);
            let Some(target) = targets.first() else {
                return vec![];
            };
            bounds
                .input_partition
                .as_ref()
                .unwrap()
                .helper_calls
                .iter()
                .filter(|row| row.target == *target)
                .map(|row| (row.per_attempt.constant, row.per_attempt.nodes))
                .collect()
        }

        fn assert_key_only_protocol() {
            let mut fixture = protocol_fixture(false);
            let entry = fixture
                .syntax
                .items
                .iter_mut()
                .find_map(|item| {
                    let syn::Item::Mod(module) = item else {
                        return None;
                    };
                    module.content.as_mut()?.1.iter_mut().find_map(|member| {
                        if let syn::Item::Fn(function) = member
                            && function.sig.ident == "entry_is_valid"
                        {
                            Some(function)
                        } else {
                            None
                        }
                    })
                })
                .unwrap();
            *entry.block = syn::parse_quote!({
                __cache.reset();
                match instance {
                    serde_json::Value::Object(obj) => {
                        obj.keys().all(|key| key_leaf(key.as_str(), __cache))
                    }
                    _ => true,
                }
            });
            fixture.recipe = operations::classify_source_body(&fixture.syntax, &[], &[])
                .unwrap()
                .recipe()
                .clone();
            for cap in [7, 11] {
                let bounds = input(
                    &fixture,
                    cap,
                    CoupledPopulation {
                        factories: 3,
                        validations: 2,
                    },
                )
                .unwrap();
                assert_eq!(
                    helper_coefficients(&bounds, &fixture.recipe, KEY_LEAF),
                    vec![(0, 1)]
                );
                assert!(helper_coefficients(&bounds, &fixture.recipe, STRING_LEAF).is_empty());
                let projection = bounds.input_partition.unwrap();
                assert_eq!(projection.helper_calls.len(), 3);
                assert_eq!(
                    projection.iterator_callbacks_per_attempt,
                    SourceBoundCoeff {
                        constant: 0,
                        nodes: 1
                    }
                );
            }
        }

        #[test]
        fn emitted_protocols_keep_scalar_and_optional_callback_coefficients() {
            let witness = json!({"s":"x", "n":1_u64});
            for (rescan, cap, string_nodes, callback_nodes) in [
                (false, 7, 1, 1),
                (false, 11, 1, 1),
                (true, 7, 3, 4),
                (true, 11, 5, 6),
            ] {
                let fixture = protocol_fixture(rescan);
                let limits = SchemaInputLimits {
                    serialized_bytes: 128,
                    nodes: cap,
                    depth: 4,
                };
                assert_eq!(measure_schema_input(&witness, limits).unwrap().nodes, 5);
                let bounds = input(
                    &fixture,
                    cap,
                    CoupledPopulation {
                        factories: 3,
                        validations: 2,
                    },
                )
                .unwrap();
                assert_eq!(bounds.root_entries_upper, 5);
                assert_eq!(bounds.factory.initializer_checks_upper, 6);
                assert_eq!(bounds.required, super::duties());
                assert_eq!(
                    helper_coefficients(&bounds, &fixture.recipe, STRING_LEAF),
                    vec![(0, string_nodes)]
                );
                assert_eq!(
                    helper_coefficients(&bounds, &fixture.recipe, SENTINEL),
                    vec![(0, string_nodes)]
                );
                assert_eq!(
                    helper_coefficients(&bounds, &fixture.recipe, ENTRY),
                    vec![(1, 0)]
                );
                assert_eq!(
                    helper_coefficients(&bounds, &fixture.recipe, RESET),
                    vec![(1, 0)]
                );
                assert_eq!(
                    helper_coefficients(&bounds, &fixture.recipe, KEY_LEAF),
                    if rescan { vec![(0, 1)] } else { vec![] }
                );
                let projection = bounds.input_partition.unwrap();
                assert_eq!(projection.helper_calls.len(), if rescan { 5 } else { 4 });
                assert_eq!(
                    projection.iterator_callbacks_per_attempt,
                    SourceBoundCoeff {
                        constant: 0,
                        nodes: callback_nodes
                    }
                );
            }
            assert_key_only_protocol();
        }

        mod search_tests {
            use super::super::super::{
                AccessorHelper, AccessorPopulation, AccessorSiteBound, BoundaryProfile,
                BoundaryRole, CoupledSearchBounds, GeneratedWorkRole, IteratorCollection,
                JsonLookupSiteBound, NodeCapData, NumericHelper, NumericSiteBound, OwnSourceBounds,
                ProgramSearchBound, PropertyCoveredBy, PropertyMemberCoverage, PropertyNonJson,
                PropertyOwnCounter, PropertyRuleRole, PropertySourceRequirement, Refusal,
                SourceBoundCoeff, StringHelper, accessor_helper, check_boundary_inventory,
                checked_bound, coupled_partition, coupled_search_bounds, numeric_helper,
                partition_analysis, property_checked_sum, property_finish_frontier,
                property_non_json_profile, property_own_upper, property_record_coverage,
                record_structural_absence, search_projection,
            };
            use super::super::{
                FACTORY, INITIALIZER, PUBLIC_FACTORY, helper, program_bounds, site,
            };
            use super::{
                CoupledPopulation, CoupledRefusal, ENTRY, Fixture, LEAF, MARKER, OWNER,
                PUBLIC_VALIDATION, RESET, Recipe, SENTINEL, STRING_LEAF, factory_fixture, function,
                input, operations, protocol_fixture, protocol_search,
            };
            use crate::schema_validation::operations::{
                Primitive,
                model::{Atom, Exit, Kind, Op, Origin, Pattern, Site, Ty},
            };
            use serde_json::json;
            use std::collections::{BTreeMap, BTreeSet};
            use std::iter;

            const FIRST: &str = "__coupled_impl::PATTERN_0_REGEX";
            const SECOND: &str = "__coupled_impl::PATTERN_1_REGEX";
            const OTHER: &str = "__coupled_impl::other_leaf";

            fn searches(
                fixture: &Fixture,
                cap: u64,
                population: CoupledPopulation,
            ) -> Result<CoupledSearchBounds, CoupledRefusal> {
                coupled_search_bounds(
                    &fixture.recipe,
                    &fixture.graph,
                    OWNER,
                    MARKER,
                    cap,
                    population,
                )
            }

            fn source_sites(recipe: &Recipe, owner: &str, expected: usize) -> Vec<Site> {
                let mut sites = Vec::new();
                operations::model::walk(
                    &recipe.functions[&function(recipe, owner)].body,
                    &mut |op| {
                        if let Kind::Primitive {
                            lemma: Primitive::RegexSearch,
                            callee,
                            ..
                        } = &op.kind
                            && callee == "Regex::search_half_with"
                        {
                            sites.push(op.site.clone());
                        }
                        Ok(())
                    },
                )
                .unwrap();
                assert_eq!(sites.len(), expected, "independent lexical search census");
                sites
            }

            fn assert_program(
                row: &ProgramSearchBound,
                program: &str,
                field: &str,
                sites: &[Site],
                coefficient: (u64, u64),
                maxima: (u64, u64),
            ) {
                assert_eq!(row.program, program);
                assert_eq!(row.field, field);
                assert_eq!(
                    row.sites.iter().map(|site| &site.site).collect::<Vec<_>>(),
                    sites.iter().collect::<Vec<_>>()
                );
                for site in &row.sites {
                    assert_eq!(
                        (site.per_validation.constant, site.per_validation.nodes),
                        coefficient
                    );
                    assert_eq!((site.per_validation_upper, site.invocations_upper), maxima);
                }
            }

            struct SingleSearchExpectation {
                nodes: u64,
                per_call: u64,
                all_calls: u64,
                witness_calls: u64,
                roots: u64,
                probes: u64,
            }

            fn assert_single_result(
                bounds: &CoupledSearchBounds,
                fixture: &Fixture,
                population: CoupledPopulation,
                wanted: &SingleSearchExpectation,
            ) {
                assert_eq!(bounds.input.root_entries_upper, wanted.roots);
                assert_eq!(bounds.input.factory.initializer_checks_upper, wanted.probes);
                assert_eq!(bounds.input.required, super::super::duties());
                assert_eq!(bounds.input.roots, fixture.recipe.roots);
                assert_eq!(bounds.input.initialization, fixture.recipe.initialization);
                assert_eq!(bounds.programs.len(), 2);
                assert_program(
                    &bounds.programs[0],
                    FIRST,
                    "pattern_0_cache",
                    &source_sites(&fixture.recipe, STRING_LEAF, 1),
                    (0, wanted.nodes),
                    (wanted.per_call, wanted.all_calls),
                );
                assert_program(
                    &bounds.programs[1],
                    SECOND,
                    "pattern_1_cache",
                    &[],
                    (0, 0),
                    (0, 0),
                );
                // The admitted witness is distinct from the declared cap.
                let coefficient = bounds.programs[0].sites[0].per_validation;
                assert_eq!(
                    coefficient
                        .nodes
                        .checked_mul(5)
                        .unwrap()
                        .checked_add(coefficient.constant)
                        .unwrap()
                        .checked_mul(population.validations)
                        .unwrap(),
                    wanted.witness_calls
                );
                assert_eq!(
                    (
                        bounds.programs[0].per_validation_upper,
                        bounds.programs[0].invocations_upper
                    ),
                    (wanted.per_call, wanted.all_calls)
                );
                assert_eq!(
                    (
                        bounds.programs[1].per_validation_upper,
                        bounds.programs[1].invocations_upper
                    ),
                    (0, 0)
                );
                assert_eq!(
                    (bounds.per_validation_upper, bounds.invocations_upper),
                    (wanted.per_call, wanted.all_calls)
                );
            }

            #[test]
            fn search_sites_bind_programs_and_independent_populations() {
                assert_own_source_events();
                assert_own_source_overflow();
                assert_own_loop_events();
                let witness = json!({"s": "x", "n": 1_u64});
                for (
                    rescan,
                    cap,
                    factories,
                    validations,
                    nodes,
                    per_call,
                    all_calls,
                    witness_calls,
                    roots,
                    probes,
                ) in [
                    (false, 7, 3, 2, 1, 7, 14, 10, 5, 6),
                    (false, 11, 3, 2, 1, 11, 22, 10, 5, 6),
                    (true, 7, 3, 2, 3, 21, 42, 30, 5, 6),
                    (true, 11, 3, 2, 5, 55, 110, 50, 5, 6),
                    (false, 7, 9, 2, 1, 7, 14, 10, 11, 18),
                    (true, 11, 3, 0, 5, 55, 0, 0, 3, 6),
                ] {
                    let fixture = protocol_fixture(rescan);
                    let limits = super::SchemaInputLimits {
                        serialized_bytes: 128,
                        nodes: cap,
                        depth: 4,
                    };
                    assert_eq!(
                        super::measure_schema_input(&witness, limits).unwrap().nodes,
                        5
                    );
                    let population = CoupledPopulation {
                        factories,
                        validations,
                    };
                    input(&fixture, cap, population).unwrap();
                    let result = searches(&fixture, cap, population);
                    assert!(result.is_ok(), "search invocation derivation: {result:?}");
                    let bounds = result.unwrap();
                    assert_eq!(bounds.roots(), fixture.recipe.roots.as_slice());
                    assert_eq!(bounds.node_cap(), cap);
                    assert_eq!(bounds.population(), population);
                    assert_single_result(
                        &bounds,
                        &fixture,
                        population,
                        &SingleSearchExpectation {
                            nodes,
                            per_call,
                            all_calls,
                            witness_calls,
                            roots,
                            probes,
                        },
                    );
                    assert_eq!(
                        bounds.program_populations(),
                        Ok(vec![(FIRST, factories, all_calls), (SECOND, factories, 0)])
                    );
                    assert_eq!(bounds.hostname_populations(&fixture.recipe), Ok((0, 0)));
                }
                let no_regex = factory_fixture(false);
                let mut bounds = searches(
                    &no_regex,
                    7,
                    CoupledPopulation {
                        factories: 3,
                        validations: 2,
                    },
                )
                .unwrap();
                assert!(bounds.programs.is_empty());
                assert_eq!(
                    (bounds.per_validation_upper, bounds.invocations_upper),
                    (0, 0)
                );
                assert_eq!(bounds.input.required, super::super::duties());
                assert_eq!(bounds.boundary_sites.len(), 4);
                assert_function_boundaries(&bounds, &no_regex, ENTRY, 3, (1, 0), (1, 2));
                assert_function_boundaries(&bounds, &no_regex, LEAF, 1, (0, 1), (7, 14));
                assert_eq!(bounds.check_boundary_coverage(&no_regex.recipe), Ok(()));
                assert_eq!(bounds.check_own_source_populations(), Ok(()));
                assert_eq!(bounds.program_populations(), Ok(vec![]));
                assert_eq!(bounds.hostname_populations(&no_regex.recipe), Ok((0, 0)));
                let own_source = bounds.own_source.as_mut().unwrap();
                assert!(own_source.source_visits.constant > 0);
                own_source.source_visits = SourceBoundCoeff {
                    constant: 0,
                    nodes: 0,
                };
                assert_eq!(
                    bounds.check_own_source_populations(),
                    Err(CoupledRefusal::OwnSourceCoverage)
                );
                assert_constant_searches();
                assert_next_populations();
                assert_accessor_populations();
            }

            fn assert_accessor_populations() {
                for (cap, factories, validations, calls) in [
                    (7, 3, 2, 14),
                    (11, 3, 2, 22),
                    (7, 9, 2, 14),
                    (7, 0, 2, 14),
                    (7, 3, 0, 0),
                ] {
                    let mut fixture = protocol_fixture(false);
                    *function_mut(&mut fixture, "string_leaf").block = syn::parse_quote!({
                        PATTERN_0_REGEX.as_ref().is_some_and(|regex| {
                            sentinel(subject, __cache)
                                && regex
                                    .search_half_with(
                                        &mut __cache.pattern_0_cache,
                                        &__ra::Input::new(subject).earliest(true),
                                    )
                                    .is_some()
                                && regex
                                    .search_half_with(
                                        &mut __cache.pattern_0_cache,
                                        &__ra::Input::new(subject).earliest(true),
                                    )
                                    .as_ref()
                                    .is_some()
                        })
                    });
                    rebuild(&mut fixture);
                    let bounds = searches(
                        &fixture,
                        cap,
                        CoupledPopulation {
                            factories,
                            validations,
                        },
                    )
                    .unwrap();
                    assert_validation_accessor_populations(
                        &bounds,
                        &fixture,
                        cap,
                        validations,
                        calls,
                    );
                    assert_factory_accessor_populations(&bounds, &fixture, factories);
                }
            }

            fn assert_validation_accessor_populations(
                bounds: &CoupledSearchBounds,
                fixture: &Fixture,
                cap: u64,
                validations: u64,
                calls: u64,
            ) {
                let rows = bounds.accessor_site_bounds(&fixture.recipe).unwrap();
                let profiles = bounds
                    .validation_boundary_profiles(&fixture.recipe)
                    .unwrap();
                assert_eq!(rows.len(), 5);
                let mut effects = rows
                    .iter()
                    .map(|row| validation_accessor_effect(row, &profiles, cap))
                    .collect::<Vec<_>>();
                effects.sort_unstable();
                assert_eq!(
                    effects,
                    vec![
                        ("Map::len", AccessorHelper::Fixed, validations),
                        ("Option(Scalar)::as_ref", AccessorHelper::Fixed, calls),
                        ("Option(Scalar)::is_some", AccessorHelper::Fixed, calls),
                        ("Option(Scalar)::is_some", AccessorHelper::Fixed, calls),
                        ("Option::is_some_and", AccessorHelper::OptionShell, calls),
                    ]
                );
                assert_eq!(
                    rows.iter()
                        .map(|row| (&row.profile.site, &row.profile.role))
                        .collect::<BTreeSet<_>>()
                        .len(),
                    5
                );
            }

            fn validation_accessor_effect<'a>(
                row: &'a AccessorSiteBound,
                profiles: &[BoundaryProfile],
                cap: u64,
            ) -> (&'a str, AccessorHelper, u64) {
                assert!(profiles.contains(&row.profile));
                assert_eq!(accessor_helper(&row.profile), Ok(row.helper));
                let AccessorPopulation::Validation(population) = &row.population else {
                    panic!("validation accessor must retain its source polynomial");
                };
                assert_eq!(population.site, row.profile.site);
                let (callee, coefficient, upper) = match &row.profile.role {
                    BoundaryRole::Direct(Primitive::ValueAccess, callee)
                        if callee == "Map::len" =>
                    {
                        (callee.as_str(), (1, 0), 1)
                    }
                    BoundaryRole::Direct(Primitive::ValueAccess, callee)
                        if matches!(
                            callee.as_str(),
                            "Option(Scalar)::is_some" | "Option(Scalar)::as_ref"
                        ) =>
                    {
                        (callee.as_str(), (0, 1), cap)
                    }
                    BoundaryRole::Callback(Primitive::ValueAccess, callee)
                        if callee == "Option::is_some_and" =>
                    {
                        assert!(row.profile.callback_uses.is_some());
                        assert_eq!(row.profile.parameters.len(), 1);
                        assert!(row.profile.parameters[0].borrowed);
                        (callee.as_str(), (0, 1), cap)
                    }
                    BoundaryRole::Direct(_, _)
                    | BoundaryRole::Callback(_, _)
                    | BoundaryRole::Iteration(_, _) => {
                        panic!("unexpected accessor role: {:?}", row.profile.role);
                    }
                };
                assert_eq!(
                    (
                        population.per_validation.constant,
                        population.per_validation.nodes,
                    ),
                    coefficient
                );
                assert_eq!(population.per_validation_upper, upper);
                let (helper, total) = row.effect_input();
                assert_eq!(
                    row.population,
                    AccessorPopulation::Validation(super::super::super::SitePopulationBound {
                        site: row.profile.site.clone(),
                        per_validation: SourceBoundCoeff {
                            constant: coefficient.0,
                            nodes: coefficient.1,
                        },
                        per_validation_upper: upper,
                        invocations_upper: total,
                    })
                );
                (callee, helper, total)
            }

            fn assert_factory_accessor_populations(
                bounds: &CoupledSearchBounds,
                fixture: &Fixture,
                factories: u64,
            ) {
                let factory = bounds.factory_boundary_profiles(&fixture.recipe).unwrap();
                let rows = bounds
                    .factory_accessor_site_bounds(&fixture.recipe)
                    .unwrap();
                assert_eq!(rows.len(), 2);
                assert_eq!(
                    rows.iter()
                        .map(AccessorSiteBound::effect_input)
                        .collect::<Vec<_>>(),
                    vec![
                        (AccessorHelper::Fixed, factories),
                        (AccessorHelper::Fixed, factories),
                    ]
                );
                assert_ne!(rows[0].profile.site, rows[1].profile.site);
                for row in &rows {
                    assert!(factory.contains(&row.profile));
                    assert_eq!(
                        row.profile.role,
                        BoundaryRole::Direct(
                            Primitive::ValueAccess,
                            "Option(Regex)::is_some".to_owned()
                        )
                    );
                    assert_eq!(row.population, AccessorPopulation::Factory(factories));
                    assert_ne!(row.profile.site, *bounds.factory_wrapper_map_site());
                }
                let owned = factory
                    .iter()
                    .find(|profile| {
                        profile.role
                            == BoundaryRole::Callback(
                                Primitive::ValueAccess,
                                "Option::map".to_owned(),
                            )
                    })
                    .unwrap();
                assert!(!owned.receiver.as_ref().unwrap().borrowed);
                assert_eq!(
                    accessor_helper(owned),
                    Err(CoupledRefusal::BoundaryCoverage)
                );
            }

            fn assert_own_source_events() {
                let cases: [(syn::File, [u64; 3], [u64; 3]); 5] = [
                    (
                        syn::parse_quote! {
                            fn is_valid(instance: &serde_json::Value) -> bool { true }
                        },
                        [2, 0, 0],
                        [6, 0, 0],
                    ),
                    (
                        syn::parse_quote! {
                            fn is_valid(instance: &serde_json::Value) -> bool {
                                if true { true } else { false }
                            }
                        },
                        [7, 1, 0],
                        [21, 3, 0],
                    ),
                    (
                        syn::parse_quote! {
                            fn is_valid(instance: &serde_json::Value) -> bool {
                                1_u64 < 2_u64 && 2_u64 < 3_u64
                            }
                        },
                        [8, 2, 2],
                        [24, 6, 6],
                    ),
                    (
                        syn::parse_quote! {
                            fn is_valid(instance: &serde_json::Value) -> bool {
                                let good = 1_u64 < 2_u64;
                                !good
                            }
                        },
                        [7, 0, 1],
                        [21, 0, 3],
                    ),
                    (
                        syn::parse_quote! {
                            fn is_valid(instance: &serde_json::Value) -> bool {
                                leaf(instance) && leaf(instance)
                            }
                            fn leaf(instance: &serde_json::Value) -> bool { true }
                        },
                        [10, 2, 0],
                        [30, 6, 0],
                    ),
                ];
                for (syntax, each, three) in cases {
                    let classified = operations::classify_source_body(&syntax, &[], &[]).unwrap();
                    let recipe = classified.recipe();
                    assert!(recipe.initialization.is_empty());
                    for cap in [7, 11] {
                        for validations in [0, 3] {
                            let bounds = partition_analysis(
                                recipe,
                                &recipe.roots,
                                NodeCapData { nodes: cap },
                                validations,
                                &[],
                            )
                            .unwrap();
                            let own_source = bounds.own_source.unwrap();
                            assert_eq!(
                                own_source.coefficients().map(|c| (c.constant, c.nodes)),
                                each.map(|value| (value, 0)),
                            );
                            let totals = if validations == 0 { [0, 0, 0] } else { three };
                            assert_eq!(
                                own_source.checked(NodeCapData { nodes: cap }, validations),
                                Ok([
                                    (each[0], totals[0]),
                                    (each[1], totals[1]),
                                    (each[2], totals[2])
                                ]),
                            );
                        }
                    }
                    assert_validation_own_source_events(&syntax, each, three);
                }
                assert_own_pattern_events();
                assert_own_try_events();
                assert_own_guard_events();
            }

            fn assert_validation_own_source_events(
                syntax: &syn::File,
                each: [u64; 3],
                three: [u64; 3],
            ) {
                let mut fixture = factory_fixture(false);
                for item in &syntax.items {
                    let syn::Item::Fn(declaration) = item else {
                        panic!("own-source fixture function");
                    };
                    if declaration.sig.ident == "is_valid" {
                        function_mut(&mut fixture, "entry_is_valid").block =
                            declaration.block.clone();
                    } else {
                        *function_mut(&mut fixture, &declaration.sig.ident.to_string()) =
                            declaration.clone();
                    }
                }
                rebuild(&mut fixture);
                // The unchanged public wrapper adds seven executable nodes:
                // two scopes, the call, and four argument/projection nodes.
                for cap in [7, 11] {
                    for factories in [0, 9] {
                        for (validations, totals) in [
                            (0, [0, 0, 0]),
                            (1, [each[0].checked_add(7).unwrap(), each[1], each[2]]),
                            (3, [three[0].checked_add(21).unwrap(), three[1], three[2]]),
                        ] {
                            let population = CoupledPopulation {
                                factories,
                                validations,
                            };
                            let bounds = searches(&fixture, cap, population).unwrap();
                            assert_eq!(bounds.roots(), fixture.recipe.roots.as_slice());
                            assert_eq!(bounds.node_cap(), cap);
                            assert_eq!(bounds.population(), population);
                            assert_eq!(bounds.check_boundary_coverage(&fixture.recipe), Ok(()));
                            assert_eq!(bounds.check_own_source_populations(), Ok(()));
                            assert_eq!(
                                bounds
                                    .validation_own_source_work(&fixture.recipe)
                                    .map(|work| work.components()),
                                Ok([
                                    Some(totals[0]),
                                    Some(totals[1]),
                                    None,
                                    None,
                                    None,
                                    Some(totals[2]),
                                    None,
                                    None,
                                    None,
                                    None,
                                    None,
                                    None,
                                    None,
                                    None,
                                ])
                            );
                        }
                    }
                }
            }

            fn assert_own_guard_events() {
                let cases: [(syn::File, [u64; 3], [u64; 3]); 2] = [
                    (
                        syn::parse_quote! {
                            fn is_valid(instance: &serde_json::Value) -> bool {
                                match instance {
                                    serde_json::Value::String(_) if false => true,
                                    _ => false,
                                }
                            }
                        },
                        [7, 2, 1],
                        [21, 6, 3],
                    ),
                    (
                        syn::parse_quote! {
                            fn is_valid(instance: &serde_json::Value) -> bool {
                                match instance {
                                    serde_json::Value::String(_) if false => true,
                                    serde_json::Value::String(_) if true => false,
                                    _ => true,
                                }
                            }
                        },
                        [9, 4, 2],
                        [27, 12, 6],
                    ),
                ];
                let mut checked = 0_usize;
                for (syntax, each, three) in cases {
                    let classified = operations::classify_source_body(&syntax, &[], &[]).unwrap();
                    let recipe = classified.recipe();
                    for nodes in [7, 11] {
                        for validations in [0, 3] {
                            let cap = NodeCapData { nodes };
                            let analysis =
                                partition_analysis(recipe, &recipe.roots, cap, validations, &[]);
                            assert_eq!(analysis.as_ref().map(|_| ()), Ok(()));
                            let own_source = analysis.unwrap().own_source.unwrap();
                            assert_eq!(
                                own_source.coefficients().map(|c| (c.constant, c.nodes)),
                                each.map(|n| (n, 0))
                            );
                            let totals = if validations == 0 { [0, 0, 0] } else { three };
                            assert_eq!(
                                own_source.checked(cap, validations),
                                Ok([
                                    (each[0], totals[0]),
                                    (each[1], totals[1]),
                                    (each[2], totals[2])
                                ])
                            );
                            checked = checked.checked_add(1).unwrap();
                        }
                    }
                }
                assert_eq!(checked, 8);
            }

            fn assert_own_try_events() {
                let syntax = syn::parse_quote! {
                    fn is_valid(instance: &serde_json::Value) -> bool { true }
                };
                let classified = operations::classify_source_body(&syntax, &[], &[]).unwrap();
                let template = classified.recipe();
                assert_eq!(template.roots.len(), 1);
                let root = template.roots[0];
                let Kind::Scope { steps, .. } = &template.functions[&root].body.kind else {
                    panic!("try fixture scope");
                };
                assert_eq!(steps.len(), 1);
                let seed = steps[0].clone();
                // Prefix-event DATA only, not admitted Rust or source authority.
                let make_try = |ordinal| {
                    let mut op = seed.clone();
                    op.site.lexical = vec![0, ordinal];
                    op.value.origin = Origin::Temporary(op.site.clone());
                    let mut operand = op.clone();
                    operand.site.lexical.push(0);
                    operand.value.ty = Ty::Option(Box::new(Ty::Bool));
                    operand.value.origin = Origin::Temporary(operand.site.clone());
                    operand.kind = Kind::Value(Atom::None);
                    op.kind = Kind::Exit(
                        Exit::TryNone(template.functions[&root].body.site.clone()),
                        Some(Box::new(operand)),
                    );
                    op
                };
                let cases: [(Vec<Op>, [u64; 3], [u64; 3]); 2] = [
                    (vec![make_try(0)], [3, 1, 1], [9, 3, 3]),
                    (vec![make_try(0), make_try(1)], [5, 2, 2], [15, 6, 6]),
                ];
                let mut checked = 0_usize;
                for (prefix, each, three) in cases {
                    let mut recipe = template.clone();
                    let Kind::Scope {
                        steps: prefix_steps,
                        ..
                    } = &mut recipe.functions.get_mut(&root).unwrap().body.kind
                    else {
                        panic!("try fixture scope");
                    };
                    *prefix_steps = prefix;
                    for nodes in [7, 11] {
                        for validations in [0, 3] {
                            let cap = NodeCapData { nodes };
                            let bounds =
                                partition_analysis(&recipe, &recipe.roots, cap, validations, &[])
                                    .unwrap();
                            let own_source = bounds.own_source.unwrap();
                            assert_eq!(
                                own_source.coefficients().map(|c| (c.constant, c.nodes)),
                                each.map(|n| (n, 0))
                            );
                            let totals = if validations == 0 { [0, 0, 0] } else { three };
                            assert_eq!(
                                own_source.checked(cap, validations),
                                Ok([
                                    (each[0], totals[0]),
                                    (each[1], totals[1]),
                                    (each[2], totals[2])
                                ])
                            );
                            checked = checked.checked_add(1).unwrap();
                        }
                    }
                }
                assert_eq!(checked, 8);
            }

            fn own_pattern_event_cases() -> [(syn::File, [u64; 3], [u64; 3]); 5] {
                [
                    (
                        syn::parse_quote! {
                            fn is_valid(instance: &serde_json::Value) -> bool {
                                match instance {
                                    serde_json::Value::String(_) => true,
                                    _ => false,
                                }
                            }
                        },
                        [6, 1, 1],
                        [18, 3, 3],
                    ),
                    (
                        syn::parse_quote! {
                            fn is_valid(instance: &serde_json::Value) -> bool {
                                match instance {
                                    serde_json::Value::String(_) => true,
                                    serde_json::Value::Bool(_) => true,
                                    _ => false,
                                }
                            }
                        },
                        [7, 2, 2],
                        [21, 6, 6],
                    ),
                    (
                        syn::parse_quote! {
                            fn is_valid(instance: &serde_json::Value) -> bool {
                                match instance {
                                    serde_json::Value::String(_) => true,
                                    serde_json::Value::Bool(_) => true,
                                    serde_json::Value::Null => true,
                                    _ => false,
                                }
                            }
                        },
                        [8, 3, 3],
                        [24, 9, 9],
                    ),
                    (
                        syn::parse_quote! {
                            fn is_valid(instance: &serde_json::Value) -> bool {
                                match instance {
                                    serde_json::Value::String(_) | serde_json::Value::Bool(_) => true,
                                    _ => false,
                                }
                            }
                        },
                        [6, 2, 2],
                        [18, 6, 6],
                    ),
                    (
                        syn::parse_quote! {
                            fn is_valid(instance: &serde_json::Value) -> bool {
                                match instance {
                                    serde_json::Value::String(_)
                                        | serde_json::Value::Bool(_)
                                        | serde_json::Value::Null => true,
                                    _ => false,
                                }
                            }
                        },
                        [6, 3, 3],
                        [18, 9, 9],
                    ),
                ]
            }

            fn assert_own_pattern_events() {
                let cases = own_pattern_event_cases();
                assert_eq!(cases.len(), 5);
                let mut checked = 0_usize;
                for (syntax, each, three) in cases {
                    let classified = operations::classify_source_body(&syntax, &[], &[]).unwrap();
                    let recipe = classified.recipe();
                    assert_eq!(recipe.roots.len(), 1);
                    assert_eq!(recipe.functions.len(), 1);
                    assert!(recipe.initialization.is_empty());
                    for nodes in [7, 11] {
                        for validations in [0, 3] {
                            let cap = NodeCapData { nodes };
                            let analysis =
                                partition_analysis(recipe, &recipe.roots, cap, validations, &[])
                                    .unwrap();
                            assert_eq!(analysis.input.roots, recipe.roots);
                            assert!(analysis.input.helper_calls.is_empty());
                            let own_source = analysis.own_source.unwrap();
                            assert_eq!(
                                own_source.coefficients().map(|c| (c.constant, c.nodes)),
                                each.map(|value| (value, 0)),
                            );
                            let totals = if validations == 0 { [0, 0, 0] } else { three };
                            assert_eq!(
                                own_source.checked(cap, validations),
                                Ok([
                                    (each[0], totals[0]),
                                    (each[1], totals[1]),
                                    (each[2], totals[2]),
                                ]),
                            );
                            checked = checked.checked_add(1).unwrap();
                        }
                    }
                }
                assert_eq!(checked, 20);
            }

            fn assert_own_source_overflow() {
                for index in 0..3 {
                    for validations in [0, 2] {
                        let unit = SourceBoundCoeff {
                            constant: 1,
                            nodes: 0,
                        };
                        let mut coefficients = [unit; 3];
                        coefficients[index] = SourceBoundCoeff {
                            constant: u64::MAX,
                            nodes: 1,
                        };
                        let bounds = OwnSourceBounds {
                            source_visits: coefficients[0],
                            control_visits: coefficients[1],
                            scalar_comparisons: coefficients[2],
                        };
                        assert_eq!(
                            bounds.checked(NodeCapData { nodes: 2 }, validations),
                            Err(CoupledRefusal::Overflow)
                        );
                    }
                    let unit = SourceBoundCoeff {
                        constant: 1,
                        nodes: 0,
                    };
                    let mut coefficients = [unit; 3];
                    coefficients[index] = SourceBoundCoeff {
                        constant: u64::MAX,
                        nodes: 0,
                    };
                    let bounds = OwnSourceBounds {
                        source_visits: coefficients[0],
                        control_visits: coefficients[1],
                        scalar_comparisons: coefficients[2],
                    };
                    let mut zero = [(1, 0); 3];
                    zero[index] = (u64::MAX, 0);
                    assert_eq!(bounds.checked(NodeCapData { nodes: 2 }, 0), Ok(zero));
                    assert_eq!(
                        bounds.checked(NodeCapData { nodes: 2 }, 2),
                        Err(CoupledRefusal::Overflow)
                    );
                }
            }

            fn assert_own_loop_events() {
                let all: syn::File = syn::parse_quote! {
                    fn is_valid(instance: &serde_json::Value) -> bool {
                        match instance {
                            serde_json::Value::Array(items) => items.iter().all(|item| true),
                            _ => false,
                        }
                    }
                };
                let next: syn::File = syn::parse_quote! {
                    fn is_valid(instance: &serde_json::Value) -> bool {
                        match instance {
                            serde_json::Value::Array(items) => {
                                for item in items.iter() {
                                    if false { return false; }
                                }
                                true
                            }
                            _ => false,
                        }
                    }
                };
                for (syntax, coefficients, cases) in [
                    (
                        all,
                        [(8, 1), (1, 0), (1, 0)],
                        [(7, [15, 1, 1], [30, 2, 2]), (11, [19, 1, 1], [38, 2, 2])],
                    ),
                    (
                        next,
                        [(10, 7), (2, 2), (1, 0)],
                        [
                            (7, [59, 16, 1], [118, 32, 2]),
                            (11, [87, 24, 1], [174, 48, 2]),
                        ],
                    ),
                ] {
                    let classified = operations::classify_source_body(&syntax, &[], &[]).unwrap();
                    let recipe = classified.recipe();
                    for (nodes, each, two) in cases {
                        for validations in [0, 2] {
                            let cap = NodeCapData { nodes };
                            let analysis =
                                partition_analysis(recipe, &recipe.roots, cap, validations, &[])
                                    .unwrap();
                            let own_source = analysis.own_source.unwrap();
                            assert_eq!(
                                own_source.coefficients().map(|c| (c.constant, c.nodes)),
                                coefficients
                            );
                            let totals = if validations == 0 { [0, 0, 0] } else { two };
                            assert_eq!(
                                own_source.checked(cap, validations),
                                Ok([
                                    (each[0], totals[0]),
                                    (each[1], totals[1]),
                                    (each[2], totals[2]),
                                ])
                            );
                        }
                    }
                }
            }

            fn assert_own_projection_overflow_is_separate() {
                assert_validation_own_source_refusals();
                let fixture = factory_fixture(false);
                let mut analysis = coupled_partition(
                    &fixture.recipe,
                    &fixture.graph,
                    OWNER,
                    MARKER,
                    7,
                    CoupledPopulation {
                        factories: 3,
                        validations: 2,
                    },
                )
                .unwrap();
                analysis.own_source = Err(Refusal::Overflow);
                let searches = search_projection(&fixture.recipe, analysis).unwrap();
                assert!(searches.programs.is_empty());
                assert_eq!(
                    (searches.per_validation_upper, searches.invocations_upper),
                    (0, 0)
                );
                assert_eq!(searches.check_boundary_coverage(&fixture.recipe), Ok(()));
                assert_eq!(
                    searches.check_own_source_populations(),
                    Err(CoupledRefusal::Overflow)
                );
                let syntax: syn::File = syn::parse_quote! {
                    fn is_valid(instance: &serde_json::Value) -> bool {
                        match instance {
                            serde_json::Value::Array(outer) => outer.iter().all(|item| {
                                match instance {
                                    serde_json::Value::Array(inner) => inner.iter().all(|value| {
                                        true && true && true && true
                                    }),
                                    _ => false,
                                }
                            }),
                            _ => false,
                        }
                    }
                };
                let classified = operations::classify_source_body(&syntax, &[], &[]).unwrap();
                let recipe = classified.recipe();
                let cap = NodeCapData { nodes: 0x8000_0000 };
                for validations in [0, 1] {
                    let nested_analysis =
                        partition_analysis(recipe, &recipe.roots, cap, validations, &[]).unwrap();
                    assert!(nested_analysis.input.helper_calls.is_empty());
                    assert_eq!(
                        nested_analysis.input.iterator_callbacks_per_attempt,
                        SourceBoundCoeff {
                            constant: 0,
                            nodes: 0x8000_0000,
                        }
                    );
                    assert_eq!(
                        super::super::super::checked_bound(
                            nested_analysis.input.iterator_callbacks_per_attempt,
                            cap
                        ),
                        Ok(0x4000_0000_0000_0000),
                    );
                    assert_eq!(
                        nested_analysis
                            .own_source
                            .unwrap()
                            .checked(cap, validations),
                        Err(CoupledRefusal::Overflow),
                    );
                }
                assert_literal_own_projection_overflow();
            }

            fn assert_validation_own_source_refusals() {
                let fixture = factory_fixture(false);
                for validations in [0, 3] {
                    let population = CoupledPopulation {
                        factories: 0,
                        validations,
                    };
                    let mut failed = searches(&fixture, 7, population).unwrap();
                    assert_eq!(failed.own_source.as_ref().map(|_| ()), Ok(()));
                    failed.own_source = Err(Refusal::Source(operations::Refusal::UnclassifiedCall));
                    assert_eq!(
                        failed.validation_own_source_work(&fixture.recipe),
                        Err(CoupledRefusal::OwnSourceCoverage)
                    );
                    failed.own_source = Err(Refusal::Overflow);
                    assert_eq!(
                        failed.validation_own_source_work(&fixture.recipe),
                        Err(CoupledRefusal::Overflow)
                    );

                    let mut empty = searches(&fixture, 7, population).unwrap();
                    assert!(empty.own_source.as_ref().unwrap().source_visits.constant > 0);
                    empty.own_source.as_mut().unwrap().source_visits = SourceBoundCoeff {
                        constant: 0,
                        nodes: 0,
                    };
                    assert_eq!(
                        empty.validation_own_source_work(&fixture.recipe),
                        Err(CoupledRefusal::OwnSourceCoverage)
                    );

                    let mut missing = searches(&fixture, 7, population).unwrap();
                    assert!(missing.input.input_partition.take().is_some());
                    assert_eq!(
                        missing.validation_own_source_work(&fixture.recipe),
                        Err(CoupledRefusal::BoundaryCoverage)
                    );
                    let mut cap = searches(&fixture, 7, population).unwrap();
                    assert_eq!(cap.input.input_partition.as_ref().unwrap().cap.nodes, 7);
                    cap.input.input_partition.as_mut().unwrap().cap.nodes = 11;
                    assert_eq!(
                        cap.validation_own_source_work(&fixture.recipe),
                        Err(CoupledRefusal::BoundaryCoverage)
                    );
                    let mut attempts = searches(&fixture, 7, population).unwrap();
                    assert_eq!(
                        attempts.input.input_partition.as_ref().unwrap().attempts,
                        validations
                    );
                    attempts.input.input_partition.as_mut().unwrap().attempts =
                        validations.checked_add(1).unwrap();
                    assert_eq!(
                        attempts.validation_own_source_work(&fixture.recipe),
                        Err(CoupledRefusal::BoundaryCoverage)
                    );
                    let original = searches(&fixture, 7, population).unwrap();
                    let mut changed = fixture.recipe.clone();
                    assert_eq!(changed.roots.len(), 2);
                    changed.roots.pop().unwrap();
                    assert_eq!(
                        original.validation_own_source_work(&changed),
                        Err(CoupledRefusal::BoundaryCoverage)
                    );
                }
                assert_validation_own_source_overflow(&fixture);
            }

            fn assert_validation_own_source_overflow(fixture: &Fixture) {
                for index in 0..3 {
                    for validations in [0, 2] {
                        let population = CoupledPopulation {
                            factories: 0,
                            validations,
                        };
                        let mut bounds = searches(fixture, 7, population).unwrap();
                        let unit = SourceBoundCoeff {
                            constant: 1,
                            nodes: 0,
                        };
                        let mut coefficients = [unit; 3];
                        coefficients[index] = SourceBoundCoeff {
                            constant: u64::MAX,
                            nodes: 1,
                        };
                        bounds.own_source = Ok(OwnSourceBounds {
                            source_visits: coefficients[0],
                            control_visits: coefficients[1],
                            scalar_comparisons: coefficients[2],
                        });
                        assert_eq!(
                            bounds.validation_own_source_work(&fixture.recipe),
                            Err(CoupledRefusal::Overflow)
                        );
                        coefficients[index].nodes = 0;
                        bounds.own_source = Ok(OwnSourceBounds {
                            source_visits: coefficients[0],
                            control_visits: coefficients[1],
                            scalar_comparisons: coefficients[2],
                        });
                        if validations == 0 {
                            assert_eq!(
                                bounds
                                    .validation_own_source_work(&fixture.recipe)
                                    .map(|work| work.components()),
                                Ok([
                                    Some(0),
                                    Some(0),
                                    None,
                                    None,
                                    None,
                                    Some(0),
                                    None,
                                    None,
                                    None,
                                    None,
                                    None,
                                    None,
                                    None,
                                    None,
                                ])
                            );
                        } else {
                            assert_eq!(
                                bounds.validation_own_source_work(&fixture.recipe),
                                Err(CoupledRefusal::Overflow)
                            );
                        }
                    }
                }
            }

            fn assert_literal_own_projection_overflow() {
                let literal: syn::File = syn::parse_quote! {
                    fn is_valid(instance: &serde_json::Value) -> bool { true }
                };
                let literal_classified =
                    operations::classify_source_body(&literal, &[], &[]).unwrap();
                let literal_recipe = literal_classified.recipe();
                let literal_cap = NodeCapData { nodes: 7 };
                let literal_analysis = partition_analysis(
                    literal_recipe,
                    &literal_recipe.roots,
                    literal_cap,
                    u64::MAX,
                    &[],
                )
                .unwrap();
                assert_eq!(literal_analysis.input.attempts, u64::MAX);
                assert!(literal_analysis.input.helper_calls.is_empty());
                assert_eq!(
                    literal_analysis.input.iterator_callbacks_per_attempt,
                    SourceBoundCoeff {
                        constant: 0,
                        nodes: 0,
                    }
                );
                assert_eq!(
                    literal_analysis
                        .own_source
                        .unwrap()
                        .checked(literal_cap, u64::MAX),
                    Err(CoupledRefusal::Overflow),
                );
            }

            fn assert_next_populations() {
                let fixture = protocol_fixture(true);
                let entry = function(&fixture.recipe, ENTRY);
                let mut sites = Vec::new();
                operations::model::walk(&fixture.recipe.functions[&entry].body, &mut |op| {
                    if matches!(&op.kind, Kind::Iterate { callee, none_on_exhaustion: true, .. } if callee == "Iterator::next/for") {
                        sites.push(op.site.clone());
                    }
                    Ok(())
                }).unwrap();
                assert_eq!(sites.len(), 1);
                for (cap, validations, each, total) in
                    [(7, 0, 8, 0), (7, 2, 8, 16), (11, 2, 12, 24)]
                {
                    let bounds = searches(
                        &fixture,
                        cap,
                        CoupledPopulation {
                            factories: 3,
                            validations,
                        },
                    )
                    .unwrap();
                    let rows = bounds
                        .boundary_sites
                        .iter()
                        .filter(|row| {
                            row.population.site == sites[0]
                                && row.role
                                    == BoundaryRole::Iteration(
                                        Primitive::IteratorProtocol,
                                        "Iterator::next/for".to_owned(),
                                    )
                        })
                        .collect::<Vec<_>>();
                    assert_eq!(rows.len(), 1);
                    let row = &rows[0].population;
                    // At most J successful advances plus the terminating None;
                    // a source break can only shorten this bound.
                    assert_eq!(
                        (
                            row.per_validation.constant,
                            row.per_validation.nodes,
                            row.per_validation_upper,
                            row.invocations_upper
                        ),
                        (1, 1, each, total)
                    );
                    assert_eq!(bounds.check_boundary_coverage(&fixture.recipe), Ok(()));
                }
                assert_nested_next_populations();
                assert_no_opaque_boundaries();
            }

            fn assert_nested_next_populations() {
                for (
                    rescan,
                    cap,
                    validations,
                    outer,
                    outer_total,
                    inner_nodes,
                    inner,
                    inner_total,
                ) in [
                    (false, 7, 0, 8, 0, 1, 7, 0),
                    (false, 7, 2, 8, 16, 1, 7, 14),
                    (false, 11, 2, 12, 24, 1, 11, 22),
                    (true, 7, 0, 8, 0, 7, 49, 0),
                    (true, 7, 2, 8, 16, 7, 49, 98),
                    (true, 11, 2, 12, 24, 11, 121, 242),
                ] {
                    let mut fixture = factory_fixture(false);
                    let body: syn::Block = if rescan {
                        syn::parse_quote!({
                            for instance in arr.iter() {
                                if !leaf(instance, __cache) {
                                    return false;
                                }
                            }
                        })
                    } else {
                        syn::parse_quote!({
                            match outer {
                                serde_json::Value::Array(nested) => {
                                    for instance in nested.iter() {
                                        if !leaf(instance, __cache) {
                                            return false;
                                        }
                                    }
                                }
                                _ => {}
                            }
                        })
                    };
                    *function_mut(&mut fixture, "entry_is_valid").block = syn::parse_quote!({
                        __cache.reset();
                        match instance {
                            serde_json::Value::Array(arr) => {
                                for outer in arr.iter() { #body }
                                true
                            }
                            _ => true,
                        }
                    });
                    rebuild(&mut fixture);
                    let entry = function(&fixture.recipe, ENTRY);
                    let mut sites = Vec::new();
                    operations::model::walk(&fixture.recipe.functions[&entry].body, &mut |op| {
                        if matches!(&op.kind, Kind::Iterate { callee, none_on_exhaustion: true, .. } if callee == "Iterator::next/for") {
                            sites.push(op.site.clone());
                        }
                        Ok(())
                    }).unwrap();
                    assert_eq!(sites.len(), 2);
                    let bounds = searches(
                        &fixture,
                        cap,
                        CoupledPopulation {
                            factories: 3,
                            validations,
                        },
                    )
                    .unwrap();
                    for (site, coefficient, each, total) in [
                        (&sites[0], (1, 1), outer, outer_total),
                        (&sites[1], (0, inner_nodes), inner, inner_total),
                    ] {
                        let rows = bounds
                            .boundary_sites
                            .iter()
                            .filter(|row| {
                                row.population.site == *site
                                    && row.role
                                        == BoundaryRole::Iteration(
                                            Primitive::IteratorProtocol,
                                            "Iterator::next/for".to_owned(),
                                        )
                            })
                            .collect::<Vec<_>>();
                        assert_eq!(rows.len(), 1);
                        let row = &rows[0].population;
                        assert_eq!(
                            (row.per_validation.constant, row.per_validation.nodes),
                            coefficient
                        );
                        assert_eq!(
                            (row.per_validation_upper, row.invocations_upper),
                            (each, total)
                        );
                    }
                    assert_eq!(bounds.check_boundary_coverage(&fixture.recipe), Ok(()));
                }
            }

            #[derive(Clone, Copy)]
            enum PropertyFixtureKind {
                Literal,
                ArrayLoop,
                OneAlternative,
                TwoAlternatives,
                Lookup,
            }

            fn property_fixture(kind: PropertyFixtureKind) -> Fixture {
                let mut case = factory_fixture(false);
                *function_mut(&mut case, "entry_is_valid").block = match kind {
                    PropertyFixtureKind::Literal => syn::parse_quote!({
                        __cache.reset();
                        true
                    }),
                    PropertyFixtureKind::ArrayLoop => syn::parse_quote!({
                        __cache.reset();
                        match instance {
                            serde_json::Value::Array(items) => items.iter().all(|item| true),
                            _ => true,
                        }
                    }),
                    PropertyFixtureKind::OneAlternative => property_object_body(false),
                    PropertyFixtureKind::TwoAlternatives => property_object_body(true),
                    PropertyFixtureKind::Lookup => syn::parse_quote!({
                        __cache.reset();
                        match instance {
                            serde_json::Value::Object(items) => items.contains_key("a"),
                            _ => true,
                        }
                    }),
                };
                rebuild(&mut case);
                case
            }

            // Delimiter placement is part of the source-cost fixture.
            #[rustfmt::skip]
            fn property_object_body(two: bool) -> syn::Block {
                if two {
                    syn::parse_quote!({
                        __cache.reset();
                        match instance {
                            serde_json::Value::Object(items) => items.iter().all(|(key, value)| {
                                match key.as_str() {
                                    "a" | "b" => value.is_boolean(),
                                    _ => true,
                                }
                            }),
                            _ => true,
                        }
                    })
                } else {
                    syn::parse_quote!({
                        __cache.reset();
                        match instance {
                            serde_json::Value::Object(items) => items.iter().all(|(key, value)| {
                                match key.as_str() {
                                    "a" => value.is_boolean(),
                                    _ => true,
                                }
                            }),
                            _ => true,
                        }
                    })
                }
            }

            fn assert_property_numeric_controls() {
                assert_generated_work_source_controls();
                assert_property_numeric_literals();
                assert_property_numeric_unresolved();
                assert_property_numeric_iterator_refusals();
                assert_property_numeric_scope_and_overflow();
            }

            fn assert_generated_work_source_controls() {
                assert_generated_factory_work_inputs();
                assert_generated_borrowed_input_populations();
                let case = factory_fixture(true);
                let mut bounds = searches(
                    &case,
                    7,
                    CoupledPopulation {
                        factories: 0,
                        validations: 0,
                    },
                )
                .unwrap();
                bounds.own_source = Err(Refusal::Source(operations::Refusal::UnsupportedSource));
                assert_eq!(
                    bounds.generated_work_inputs(&case.recipe),
                    Err(CoupledRefusal::OwnSourceCoverage)
                );
            }

            fn assert_generated_factory_work_inputs() {
                for (factories, validations, expected) in [
                    (0, 0, [0, 0, 0]),
                    (3, 0, [111, 9, 6]),
                    (0, 2, [0, 0, 0]),
                    (3, 2, [111, 9, 6]),
                ] {
                    let case = factory_fixture(true);
                    let bounds = searches(
                        &case,
                        7,
                        CoupledPopulation {
                            factories,
                            validations,
                        },
                    )
                    .unwrap();
                    let body = bounds.generated_work_inputs(&case.recipe).unwrap();
                    let factory = body.own.last().unwrap();
                    assert_eq!(factory.root, function(&case.recipe, PUBLIC_FACTORY));
                    assert_eq!(factory.population, factories);
                    let [source_total, control_total, scalar_total] = expected;
                    assert_eq!(
                        factory.rows,
                        [(37, source_total), (3, control_total), (2, scalar_total)]
                    );
                    let validation = body.own.first().unwrap();
                    assert_eq!(validation.root, function(&case.recipe, PUBLIC_VALIDATION));
                    assert_eq!(validation.population, validations);
                    assert_eq!(
                        body.boundaries.len(),
                        body.property.boundary_frontier().len()
                    );
                    let readiness = body
                        .boundaries
                        .iter()
                        .filter(|row| matches!(&row.role, GeneratedWorkRole::Readiness))
                        .map(|row| row.invocations_upper)
                        .collect::<Vec<_>>();
                    let constructors = body
                        .boundaries
                        .iter()
                        .filter(|row| matches!(&row.role, GeneratedWorkRole::EngineConstruction))
                        .map(|row| row.invocations_upper)
                        .collect::<Vec<_>>();
                    let wrappers = body
                        .boundaries
                        .iter()
                        .filter(|row| matches!(&row.role, GeneratedWorkRole::FactoryMap { .. }))
                        .map(|row| row.invocations_upper)
                        .collect::<Vec<_>>();
                    assert_eq!(readiness, vec![factories; 4]);
                    assert_eq!(constructors, vec![factories; 2]);
                    assert_eq!(wrappers, vec![factories]);
                    assert_eq!(body.absence, (0, 0));
                }
            }

            fn assert_generated_borrowed_input_populations() {
                for (rescan, cap, factories, validations, expected) in [
                    (false, 7, 3, 2, 14),
                    (false, 11, 3, 2, 22),
                    (true, 7, 3, 2, 42),
                    (true, 11, 3, 2, 110),
                    (false, 7, 9, 2, 14),
                    (true, 11, 3, 0, 0),
                ] {
                    let case = protocol_fixture(rescan);
                    let bounds = searches(
                        &case,
                        cap,
                        CoupledPopulation {
                            factories,
                            validations,
                        },
                    )
                    .unwrap();
                    let body = bounds.generated_work_inputs(&case.recipe).unwrap();
                    let starts = body
                        .boundaries
                        .iter()
                        .filter_map(|row| {
                            if let GeneratedWorkRole::InputNew { lineage } = &row.role {
                                Some((lineage, row.invocations_upper))
                            } else {
                                None
                            }
                        })
                        .collect::<Vec<_>>();
                    let flags = body
                        .boundaries
                        .iter()
                        .filter_map(|row| {
                            if let GeneratedWorkRole::InputEarliest { lineage } = &row.role {
                                Some((lineage, row.invocations_upper))
                            } else {
                                None
                            }
                        })
                        .collect::<Vec<_>>();
                    let entered_searches = body
                        .boundaries
                        .iter()
                        .filter_map(|row| {
                            if let GeneratedWorkRole::EngineSearch { input: lineage } = &row.role {
                                Some((lineage, row.invocations_upper))
                            } else {
                                None
                            }
                        })
                        .collect::<Vec<_>>();
                    let [(lineage, calls)] = starts.as_slice() else {
                        panic!("one borrowed setup");
                    };
                    assert_eq!(*calls, expected);
                    assert_eq!(flags, vec![(*lineage, expected)]);
                    assert_eq!(entered_searches, vec![(*lineage, expected)]);
                }
            }

            fn assert_property_numeric_literals() {
                for (kind, cap, total) in [
                    (PropertyFixtureKind::Literal, 7, 84),
                    (PropertyFixtureKind::ArrayLoop, 7, 112),
                    (PropertyFixtureKind::OneAlternative, 7, 238),
                    (PropertyFixtureKind::TwoAlternatives, 7, 252),
                    (PropertyFixtureKind::OneAlternative, 11, 318),
                    (PropertyFixtureKind::TwoAlternatives, 11, 340),
                    (PropertyFixtureKind::Lookup, 7, 130),
                    (PropertyFixtureKind::Lookup, 11, 146),
                ] {
                    let case = property_fixture(kind);
                    let bounds = searches(
                        &case,
                        cap,
                        CoupledPopulation {
                            factories: 3,
                            validations: 2,
                        },
                    )
                    .unwrap();
                    let data = bounds.property_source_bound(&case.recipe).unwrap();
                    let retained = data.clone();
                    assert_eq!(retained, data);
                    assert_eq!(data.property_visits_upper(), Ok(total));
                    assert_eq!(retained.property_visits_upper(), Ok(total));
                    assert_eq!(data.source_requirements.len(), 6);
                    let old = bounds
                        .validation_own_source_work(&case.recipe)
                        .unwrap()
                        .components();
                    assert_eq!([old[4], old[8], old[9]], [None, None, None]);
                }
            }

            fn assert_property_numeric_unresolved() {
                let case = property_fixture(PropertyFixtureKind::Literal);
                for (factories, validations, expected) in [(0, 0, 0), (0, 2, 24), (3, 0, 60)] {
                    let bounds = searches(
                        &case,
                        7,
                        CoupledPopulation {
                            factories,
                            validations,
                        },
                    )
                    .unwrap();
                    let original = bounds.property_source_bound(&case.recipe).unwrap();
                    assert_eq!(original.property_visits_upper(), Ok(expected));
                    let mut changed = original.clone();
                    assert!(!changed.frontier.is_empty());
                    changed.frontier[0].covered_by = PropertyCoveredBy::Unresolved;
                    assert_eq!(
                        changed.property_visits_upper(),
                        Err(CoupledRefusal::BoundaryCoverage)
                    );
                    let mut missing_scope = original.clone();
                    assert!(
                        missing_scope
                            .source_requirements
                            .remove(&PropertySourceRequirement::OriginalSourceWindow)
                    );
                    assert_eq!(
                        missing_scope.property_visits_upper(),
                        Err(CoupledRefusal::BoundaryCoverage)
                    );
                }
            }

            fn assert_property_numeric_iterator_refusals() {
                let case = property_fixture(PropertyFixtureKind::TwoAlternatives);
                for validations in [0, 2] {
                    let bounds = searches(
                        &case,
                        7,
                        CoupledPopulation {
                            factories: 0,
                            validations,
                        },
                    )
                    .unwrap();
                    let original = bounds.property_source_bound(&case.recipe).unwrap();
                    assert_eq!(original.property_visits_upper().map(|_upper| ()), Ok(()));
                    let position = original
                        .frontier
                        .iter()
                        .position(|row| {
                            matches!(row.covered_by, PropertyCoveredBy::Iterator { .. })
                        })
                        .unwrap();
                    let mut duplicate = original.clone();
                    duplicate
                        .frontier
                        .push(duplicate.frontier[position].clone());
                    assert_eq!(
                        duplicate.property_visits_upper(),
                        Err(CoupledRefusal::BoundaryCoverage)
                    );
                    let mut missing = original.clone();
                    missing.frontier.remove(position);
                    assert_eq!(
                        missing.property_visits_upper(),
                        Err(CoupledRefusal::BoundaryCoverage)
                    );
                    let mut mismatched = original.clone();
                    let PropertyCoveredBy::Iterator {
                        successful_advances_upper: iterator_successes,
                        ..
                    } = &mut mismatched.frontier[position].covered_by
                    else {
                        panic!("iterator owner");
                    };
                    *iterator_successes = iterator_successes.checked_add(1).unwrap();
                    assert_eq!(
                        mismatched.property_visits_upper(),
                        Err(CoupledRefusal::BoundaryCoverage)
                    );
                    let mut member_only = original.clone();
                    let mut changed_rows = 0_usize;
                    for row in &mut member_only.frontier {
                        if let PropertyCoveredBy::Iterator {
                            members:
                                PropertyMemberCoverage::ObjectMembers {
                                    successful_advances_upper: member_successes,
                                },
                            ..
                        } = &mut row.covered_by
                        {
                            *member_successes = member_successes.checked_add(1).unwrap();
                            changed_rows = changed_rows.checked_add(1).unwrap();
                        }
                    }
                    assert_eq!(changed_rows, 2);
                    assert_eq!(
                        member_only.property_visits_upper(),
                        Err(CoupledRefusal::BoundaryCoverage)
                    );
                }
            }

            fn assert_property_numeric_scope_and_overflow() {
                let case = property_fixture(PropertyFixtureKind::Lookup);
                let bounds = searches(
                    &case,
                    7,
                    CoupledPopulation {
                        factories: 0,
                        validations: 0,
                    },
                )
                .unwrap();
                let original = bounds.property_source_bound(&case.recipe).unwrap();
                assert_eq!(original.property_visits_upper(), Ok(0));
                let mut huge = original.clone();
                huge.node_cap = u64::MAX;
                for row in &mut huge.frontier {
                    if let PropertyCoveredBy::Lookup {
                        nodes_cap,
                        invocations_upper,
                        ..
                    } = &mut row.covered_by
                    {
                        assert_eq!((*nodes_cap, *invocations_upper), (7, 0));
                        *nodes_cap = u64::MAX;
                    }
                }
                assert_eq!(huge.property_visits_upper(), Err(CoupledRefusal::Overflow));
                let mut source_total = original.clone();
                source_total.population = CoupledPopulation {
                    factories: 1,
                    validations: 0,
                };
                source_total.factory = (u64::MAX, u64::MAX);
                source_total.own_upper = u64::MAX;
                for row in &mut source_total.frontier {
                    if let PropertyCoveredBy::Lookup {
                        invocations_upper, ..
                    } = &mut row.covered_by
                    {
                        *invocations_upper = 1;
                    }
                }
                assert_eq!(
                    source_total.property_visits_upper(),
                    Err(CoupledRefusal::Overflow)
                );
                let mut cap = original.clone();
                cap.node_cap = 11;
                assert_eq!(
                    cap.property_visits_upper(),
                    Err(CoupledRefusal::BoundaryCoverage)
                );
            }

            fn assert_property_correspondence_controls() {
                assert_property_literal_rows();
                assert_property_population_rows();
                assert_property_member_frontier();
                assert_property_non_json_frontier();
                assert_property_format_domains();
                assert_property_regex_domains();
                assert_property_loop_and_choice_refusals();
                assert_property_unresolved_frontier();
                assert_property_source_refusals();
                assert_property_counter_refusals();
                assert_property_numeric_controls();
            }

            fn assert_property_literal_rows() {
                for (kind, cap, each, total) in [
                    (PropertyFixtureKind::Literal, 7, 12_u64, 84),
                    (PropertyFixtureKind::ArrayLoop, 7, 26, 112),
                    (PropertyFixtureKind::ArrayLoop, 11, 30, 120),
                    (PropertyFixtureKind::OneAlternative, 7, 82, 224),
                    (PropertyFixtureKind::TwoAlternatives, 7, 89, 238),
                    (PropertyFixtureKind::OneAlternative, 11, 118, 296),
                    (PropertyFixtureKind::TwoAlternatives, 11, 129, 318),
                    (PropertyFixtureKind::Lookup, 7, 19, 98),
                ] {
                    let case = property_fixture(kind);
                    let bounds = searches(
                        &case,
                        cap,
                        CoupledPopulation {
                            factories: 3,
                            validations: 2,
                        },
                    )
                    .unwrap();
                    let data = bounds.property_source_bound(&case.recipe).unwrap();
                    assert_eq!(data.factory, (20, 60));
                    assert_eq!(data.validation, (each, each.checked_mul(2).unwrap()));
                    assert_eq!(data.own_rule_upper(), total);
                    assert!(!data.mapping.is_empty());
                    assert!(
                        data.mapping
                            .iter()
                            .any(|event| event.counter == PropertyOwnCounter::Source)
                    );
                    assert!(
                        data.mapping
                            .iter()
                            .any(|event| event.role == PropertyRuleRole::EntryOrRegion)
                    );
                    for event in &data.mapping {
                        assert!(data.absence.functions.contains(&event.site.function));
                        assert!(!event.site.lexical.is_empty());
                        assert!(event.events_at_one_reach > 0);
                    }
                    assert_eq!(data.absence.effect_input(), (0, 0));
                    let old = bounds
                        .validation_own_source_work(&case.recipe)
                        .unwrap()
                        .components();
                    assert_eq!([old[4], old[8], old[9]], [None, None, None]);
                    for row in data.boundary_frontier() {
                        assert!(!row.source_profile().source_function.is_empty());
                        assert!(!matches!(row.covered_by(), PropertyCoveredBy::Unresolved));
                    }
                }
            }

            fn assert_property_population_rows() {
                let case = property_fixture(PropertyFixtureKind::Literal);
                for (factories, validations, factory_total, validation_total, total) in [
                    (0, 0, 0, 0, 0),
                    (0, 2, 0, 24, 24),
                    (3, 0, 60, 0, 60),
                    (3, 2, 60, 24, 84),
                    (9, 2, 180, 24, 204),
                ] {
                    let bounds = searches(
                        &case,
                        7,
                        CoupledPopulation {
                            factories,
                            validations,
                        },
                    )
                    .unwrap();
                    let data = bounds.property_source_bound(&case.recipe).unwrap();
                    assert_eq!(data.factory, (20, factory_total));
                    assert_eq!(data.validation, (12, validation_total));
                    assert_eq!(data.own_rule_upper(), total);
                }
            }

            fn assert_property_member_frontier() {
                for (kind, object_members) in [
                    (PropertyFixtureKind::ArrayLoop, false),
                    (PropertyFixtureKind::TwoAlternatives, true),
                ] {
                    let case = property_fixture(kind);
                    let bounds = searches(
                        &case,
                        7,
                        CoupledPopulation {
                            factories: 9,
                            validations: 2,
                        },
                    )
                    .unwrap();
                    let data = bounds.property_source_bound(&case.recipe).unwrap();
                    let owners = data
                        .frontier
                        .iter()
                        .filter_map(|row| {
                            if let PropertyCoveredBy::Iterator {
                                driver,
                                traversals_upper,
                                successful_advances_upper,
                                members,
                            } = row.covered_by()
                            {
                                assert_eq!(
                                    (*traversals_upper, *successful_advances_upper),
                                    (2, 14)
                                );
                                assert_eq!(
                                    members,
                                    &if object_members {
                                        PropertyMemberCoverage::ObjectMembers {
                                            successful_advances_upper: 14,
                                        }
                                    } else {
                                        PropertyMemberCoverage::ArrayItems
                                    },
                                );
                                Some(driver)
                            } else {
                                None
                            }
                        })
                        .collect::<Vec<_>>();
                    assert_eq!(owners.len(), 2);
                    assert_eq!(owners[0], owners[1]);
                }
                assert_property_lookup_frontier();
            }

            fn assert_property_lookup_frontier() {
                let case = property_fixture(PropertyFixtureKind::Lookup);
                let bounds = searches(
                    &case,
                    7,
                    CoupledPopulation {
                        factories: 9,
                        validations: 2,
                    },
                )
                .unwrap();
                let data = bounds.property_source_bound(&case.recipe).unwrap();
                let lookups = data
                    .frontier
                    .iter()
                    .filter_map(|row| {
                        if let PropertyCoveredBy::Lookup {
                            nodes_cap,
                            query_bytes,
                            invocations_upper,
                        } = row.covered_by()
                        {
                            assert_eq!(row.profile.receiver.as_ref().unwrap().ty, Ty::Map);
                            Some((*nodes_cap, *query_bytes, *invocations_upper))
                        } else {
                            None
                        }
                    })
                    .collect::<Vec<_>>();
                assert_eq!(lookups, [(7, 1, 2)]);
            }

            fn assert_property_non_json_frontier() {
                let case = factory_fixture(true);
                for (factories, validations) in [(0, 0), (3, 2)] {
                    let bounds = searches(
                        &case,
                        7,
                        CoupledPopulation {
                            factories,
                            validations,
                        },
                    )
                    .unwrap();
                    let data = bounds.property_source_bound(&case.recipe).unwrap();
                    let mut readiness = 0_usize;
                    let mut constructors = 0_usize;
                    for row in data.boundary_frontier() {
                        match row.covered_by() {
                            PropertyCoveredBy::NonJson(PropertyNonJson::Readiness) => {
                                readiness = readiness.checked_add(1).unwrap();
                                assert!(matches!(
                                    &row.profile.receiver.as_ref().unwrap().ty,
                                    Ty::LazyRegex(_)
                                ));
                            }
                            PropertyCoveredBy::NonJson(PropertyNonJson::CacheConstruction) => {
                                constructors = constructors.checked_add(1).unwrap();
                                assert_eq!(row.profile.receiver.as_ref().unwrap().ty, Ty::Regex);
                            }
                            PropertyCoveredBy::Accessor(_)
                            | PropertyCoveredBy::StringRoute
                            | PropertyCoveredBy::Iterator { .. }
                            | PropertyCoveredBy::Lookup { .. }
                            | PropertyCoveredBy::Numeric(_)
                            | PropertyCoveredBy::OwnedFactoryTransfer => {}
                            PropertyCoveredBy::NonJson(
                                PropertyNonJson::RegexInput
                                | PropertyNonJson::RegexHalfSearch
                                | PropertyNonJson::UuidBytes
                                | PropertyNonJson::HostnameBytes,
                            )
                            | PropertyCoveredBy::Unresolved => {
                                panic!("unexpected factory frontier")
                            }
                        }
                    }
                    assert_eq!((readiness, constructors), (4, 2));
                }
            }

            fn assert_property_unresolved_frontier() {
                let case = factory_fixture(true);
                let bounds = searches(
                    &case,
                    7,
                    CoupledPopulation {
                        factories: 0,
                        validations: 0,
                    },
                )
                .unwrap();
                let data = bounds.property_source_bound(&case.recipe).unwrap();
                let original = data
                    .frontier
                    .iter()
                    .find(|row| {
                        row.covered_by == PropertyCoveredBy::NonJson(PropertyNonJson::Readiness)
                    })
                    .unwrap();
                let mut changed = original.profile.clone();
                changed.receiver.as_mut().unwrap().ty = Ty::Value;
                let retained =
                    property_finish_frontier(vec![changed.clone()], BTreeMap::new()).unwrap();
                assert_eq!(retained[0].profile, changed);
                assert_eq!(retained[0].covered_by, PropertyCoveredBy::Unresolved);
                let mut duplicate = BTreeMap::new();
                property_record_coverage(
                    &mut duplicate,
                    &original.profile,
                    PropertyCoveredBy::Unresolved,
                )
                .unwrap();
                assert_eq!(
                    property_record_coverage(
                        &mut duplicate,
                        &original.profile,
                        PropertyCoveredBy::Unresolved
                    ),
                    Err(CoupledRefusal::BoundaryCoverage),
                );
                assert_eq!(
                    property_finish_frontier(vec![], duplicate),
                    Err(CoupledRefusal::BoundaryCoverage),
                );
                assert_eq!(
                    property_finish_frontier(vec![changed.clone(), changed], BTreeMap::new()),
                    Err(CoupledRefusal::BoundaryCoverage),
                );
            }

            fn assert_property_source_refusals() {
                let case = property_fixture(PropertyFixtureKind::Literal);
                for (factories, validations) in [(0, 0), (3, 2)] {
                    let population = CoupledPopulation {
                        factories,
                        validations,
                    };
                    let bounds = searches(&case, 7, population).unwrap();
                    assert_eq!(
                        bounds.property_source_bound(&case.recipe).map(|_bound| ()),
                        Ok(())
                    );
                    let mut roots = case.recipe.clone();
                    assert_eq!(roots.roots.len(), 2);
                    roots.roots.pop().unwrap();
                    assert_eq!(
                        bounds.property_source_bound(&roots),
                        Err(CoupledRefusal::BoundaryCoverage)
                    );
                    let mut missing = searches(&case, 7, population).unwrap();
                    assert!(missing.input.input_partition.take().is_some());
                    assert_eq!(
                        missing.property_source_bound(&case.recipe),
                        Err(CoupledRefusal::BoundaryCoverage)
                    );
                }
                let unique = structural_fixture(true);
                let bounded = searches(
                    &unique,
                    7,
                    CoupledPopulation {
                        factories: 0,
                        validations: 0,
                    },
                )
                .unwrap();
                assert_eq!(
                    bounded.property_source_bound(&unique.recipe),
                    Err(CoupledRefusal::BoundaryCoverage)
                );
            }

            fn assert_property_counter_refusals() {
                assert_eq!(
                    property_checked_sum([(u64::MAX, 0), (1, 0), (0, 0)], 0),
                    Err(CoupledRefusal::Overflow),
                );
                assert_eq!(
                    property_checked_sum([(2, 0), (1, 0), (0, 0)], 0),
                    Ok((3, 0)),
                );
                assert_eq!(
                    property_checked_sum([(2, 4), (1, 2), (0, 0)], 2),
                    Ok((3, 6)),
                );
                assert_eq!(
                    property_checked_sum([(2, 4), (1, 0), (0, 0)], 2),
                    Err(CoupledRefusal::BoundaryCoverage),
                );
                assert_eq!(
                    property_own_upper((u64::MAX, u64::MAX), (1, 1)),
                    Err(CoupledRefusal::Overflow)
                );
            }

            fn assert_property_format_domains() {
                let mut case = property_fixture(PropertyFixtureKind::Literal);
                *function_mut(&mut case, "entry_is_valid").block = syn::parse_quote!({
                    __cache.reset();
                    match instance {
                        serde_json::Value::String(subject) => {
                            crate::schema::staging::formats::uuid(subject)
                                && crate::schema::staging::formats::hostname(subject)
                        }
                        _ => true,
                    }
                });
                rebuild(&mut case);
                for validations in [0, 2] {
                    let bounds = searches(
                        &case,
                        7,
                        CoupledPopulation {
                            factories: 0,
                            validations,
                        },
                    )
                    .unwrap();
                    let data = bounds.property_source_bound(&case.recipe).unwrap();
                    let domains = data
                        .frontier
                        .iter()
                        .filter_map(|row| {
                            if let PropertyCoveredBy::NonJson(kind) = row.covered_by() {
                                assert_eq!(row.profile.arguments[0].0.ty, Ty::String);
                                assert!(row.profile.arguments[0].0.borrowed);
                                Some(*kind)
                            } else {
                                None
                            }
                        })
                        .collect::<Vec<_>>();
                    assert_eq!(
                        domains,
                        [PropertyNonJson::UuidBytes, PropertyNonJson::HostnameBytes]
                    );
                }
            }

            fn assert_property_regex_domains() {
                let case = protocol_fixture(false);
                let bounds = searches(
                    &case,
                    7,
                    CoupledPopulation {
                        factories: 0,
                        validations: 0,
                    },
                )
                .unwrap();
                let data = bounds.property_source_bound(&case.recipe).unwrap();
                let inputs = data
                    .frontier
                    .iter()
                    .filter(|row| {
                        row.covered_by == PropertyCoveredBy::NonJson(PropertyNonJson::RegexInput)
                    })
                    .count();
                let search_entries = data
                    .frontier
                    .iter()
                    .filter(|row| {
                        row.covered_by
                            == PropertyCoveredBy::NonJson(PropertyNonJson::RegexHalfSearch)
                    })
                    .count();
                assert_eq!((inputs, search_entries), (2, 1));
                let original = data
                    .frontier
                    .iter()
                    .find(|row| {
                        row.profile
                            .arguments
                            .iter()
                            .any(|(_, literal)| *literal == Some(Atom::Bool(true)))
                            && row.covered_by
                                == PropertyCoveredBy::NonJson(PropertyNonJson::RegexInput)
                    })
                    .unwrap();
                let mut changed = original.profile.clone();
                let flag = changed
                    .arguments
                    .iter_mut()
                    .find(|(_, literal)| *literal == Some(Atom::Bool(true)))
                    .unwrap();
                flag.1 = Some(Atom::Bool(false));
                assert_eq!(property_non_json_profile(&changed), None);
                let retained = property_finish_frontier(vec![changed], BTreeMap::new()).unwrap();
                assert_eq!(retained[0].covered_by, PropertyCoveredBy::Unresolved);
            }

            fn property_loop_body(recipe: &mut Recipe) -> &mut Op {
                let entry = function(recipe, ENTRY);
                let Kind::Scope { steps, .. } =
                    &mut recipe.functions.get_mut(&entry).unwrap().body.kind
                else {
                    panic!("entry scope");
                };
                let Kind::Choice { arms, .. } = &mut steps[1].kind else {
                    panic!("input choice");
                };
                &mut arms[0].body
            }

            fn assert_property_loop_and_choice_refusals() {
                let loop_case = property_fixture(PropertyFixtureKind::ArrayLoop);
                let alternative = property_fixture(PropertyFixtureKind::TwoAlternatives);
                for validations in [0, 2] {
                    let population = CoupledPopulation {
                        factories: 0,
                        validations,
                    };
                    let loop_bounds = searches(&loop_case, 7, population).unwrap();
                    let mut loop_recipe = loop_case.recipe.clone();
                    let Kind::Iterate { receiver, .. } =
                        &mut property_loop_body(&mut loop_recipe).kind
                    else {
                        panic!("borrowed loop");
                    };
                    assert!(receiver.borrowed);
                    receiver.borrowed = false;
                    assert_eq!(
                        loop_bounds.property_source_bound(&loop_recipe),
                        Err(CoupledRefusal::BoundaryCoverage),
                    );
                    let alternative_bounds = searches(&alternative, 7, population).unwrap();
                    let mut choice_recipe = alternative.recipe.clone();
                    let Kind::Iterate { body, .. } =
                        &mut property_loop_body(&mut choice_recipe).kind
                    else {
                        panic!("object loop");
                    };
                    let Kind::Scope { steps, .. } = &mut body.kind else {
                        panic!("property callback");
                    };
                    let Kind::Choice { arms, .. } = &mut steps[0].kind else {
                        panic!("literal alternatives");
                    };
                    assert!(matches!(&arms[0].pattern, Pattern::Or(choices) if choices.len() == 2));
                    arms[0].pattern = Pattern::Binding("unbound".to_owned());
                    assert_eq!(
                        alternative_bounds.property_source_bound(&choice_recipe),
                        Err(CoupledRefusal::BoundaryCoverage),
                    );
                }
            }

            fn assert_structural_absence_controls() {
                assert_structural_absence_literals();
                assert_reached_structural_rows_refuse();
                assert_structural_absence_drift();
                assert_structural_source_calls_refuse();
                assert_structural_protocol_drift();
                assert_scalar_equality_is_not_structural();
                assert_numeric_equality_is_not_structural();
                assert_property_correspondence_controls();
            }

            fn assert_structural_absence_literals() {
                for (two, expected_primitives) in [(false, 8), (true, 16)] {
                    let case = factory_fixture(two);
                    for (factories, validations) in [(0, 0), (0, 2), (3, 0), (3, 2)] {
                        let bounds = searches(
                            &case,
                            7,
                            CoupledPopulation {
                                factories,
                                validations,
                            },
                        )
                        .unwrap();
                        let absence = bounds.generated_structural_absence(&case.recipe).unwrap();
                        assert_eq!(absence.effect_input(), (0, 0));
                        assert_eq!(absence.functions.len(), 7);
                        assert_eq!(absence.primitives.len(), expected_primitives);
                        assert!(
                            absence
                                .primitives
                                .iter()
                                .any(|(_, primitive)| *primitive == Primitive::ValueAccess)
                        );
                        let original = bounds
                            .validation_own_source_work(&case.recipe)
                            .unwrap()
                            .components();
                        assert_eq!([original[4], original[8], original[9]], [None, None, None]);
                    }
                }
            }

            fn structural_fixture(unique: bool) -> Fixture {
                let mut case = factory_fixture(false);
                *function_mut(&mut case, "entry_is_valid").block = if unique {
                    syn::parse_quote!({
                        __cache.reset();
                        match instance {
                            serde_json::Value::Array(items) => {
                                jsonschema::__private::unique_items::is_unique(items)
                            }
                            _ => true,
                        }
                    })
                } else {
                    syn::parse_quote!({
                        __cache.reset();
                        jsonschema::__private::cmp::equal(instance, instance)
                    })
                };
                rebuild(&mut case);
                case
            }

            fn assert_reached_structural_rows_refuse() {
                for (unique, primitive) in
                    [(false, Primitive::Equality), (true, Primitive::Uniqueness)]
                {
                    let case = structural_fixture(unique);
                    for (factories, validations) in [(0, 0), (0, 2), (3, 0), (3, 2)] {
                        let bounds = searches(
                            &case,
                            7,
                            CoupledPopulation {
                                factories,
                                validations,
                            },
                        )
                        .unwrap();
                        assert!(bounds.boundary_sites.iter().any(|row| {
                            matches!(&row.role, BoundaryRole::Direct(actual, _) if *actual == primitive)
                        }));
                        assert_eq!(
                            bounds.generated_structural_absence(&case.recipe),
                            Err(CoupledRefusal::BoundaryCoverage),
                        );
                        let original = bounds
                            .validation_own_source_work(&case.recipe)
                            .unwrap()
                            .components();
                        assert_eq!([original[8], original[9]], [None, None]);
                    }
                }
            }

            fn assert_structural_absence_drift() {
                let case = factory_fixture(false);
                for validations in [0, 2] {
                    let population = CoupledPopulation {
                        factories: 0,
                        validations,
                    };
                    let original = searches(&case, 7, population).unwrap();
                    assert_eq!(
                        original
                            .generated_structural_absence(&case.recipe)
                            .map(|_absence| ()),
                        Ok(())
                    );
                    let mut missing = searches(&case, 7, population).unwrap();
                    assert!(missing.input.input_partition.take().is_some());
                    assert_eq!(
                        missing.generated_structural_absence(&case.recipe),
                        Err(CoupledRefusal::BoundaryCoverage),
                    );
                    let mut extra = case.recipe.clone();
                    let leaf = function(&extra, LEAF);
                    let unreached_body = extra.functions[&leaf].clone();
                    assert!(extra.functions.insert(usize::MAX, unreached_body).is_none());
                    assert_eq!(
                        original.generated_structural_absence(&extra),
                        Err(CoupledRefusal::BoundaryCoverage),
                    );
                    let mut omitted = case.recipe.clone();
                    assert!(omitted.functions.remove(&leaf).is_some());
                    assert_eq!(
                        original.generated_structural_absence(&omitted),
                        Err(CoupledRefusal::BoundaryCoverage),
                    );
                    let mut root = case.recipe.clone();
                    assert_eq!(root.roots.len(), 2);
                    root.roots.pop().unwrap();
                    assert_eq!(
                        original.generated_structural_absence(&root),
                        Err(CoupledRefusal::BoundaryCoverage),
                    );
                }
            }

            fn assert_structural_source_calls_refuse() {
                let case = factory_fixture(false);
                for validations in [0, 2] {
                    let bounds = searches(
                        &case,
                        7,
                        CoupledPopulation {
                            factories: 0,
                            validations,
                        },
                    )
                    .unwrap();
                    assert_eq!(
                        bounds
                            .generated_structural_absence(&case.recipe)
                            .map(|_absence| ()),
                        Ok(())
                    );
                    let mut changed = case.recipe.clone();
                    let leaf = function(&changed, LEAF);
                    let Kind::Scope { steps, .. } =
                        &mut changed.functions.get_mut(&leaf).unwrap().body.kind
                    else {
                        panic!("leaf scope");
                    };
                    let probe = steps.last_mut().unwrap();
                    let anchor = probe.site.clone();
                    let Kind::Primitive {
                        arguments,
                        source_calls,
                        ..
                    } = &mut probe.kind
                    else {
                        panic!("leaf primitive");
                    };
                    assert!(source_calls.is_empty());
                    assert_eq!(arguments.len(), 1);
                    source_calls.push(arguments[0].clone());
                    assert_eq!(
                        bounds.generated_structural_absence(&changed),
                        Err(CoupledRefusal::SourceCalls(anchor)),
                    );
                }
            }

            fn assert_structural_protocol_drift() {
                let case = factory_fixture(false);
                let mut observed = Vec::new();
                for function in case.recipe.functions.values() {
                    operations::model::walk(&function.body, &mut |op| {
                        if matches!(
                            &op.kind,
                            Kind::Primitive { .. }
                                | Kind::Callback { .. }
                                | Kind::Iterate { .. }
                                | Kind::Construct {
                                    cleanup: Some(_),
                                    ..
                                }
                        ) {
                            observed.push(op.clone());
                        }
                        Ok(())
                    })
                    .unwrap();
                }
                assert_eq!(observed.len(), 8);
                for original in observed {
                    for primitive in [Primitive::Equality, Primitive::Uniqueness] {
                        let mut changed = original.clone();
                        assert!(replace_structural_tag(&mut changed, primitive));
                        let mut evidence = BTreeSet::new();
                        assert_eq!(
                            record_structural_absence(&changed, &mut evidence),
                            Err(operations::Refusal::UnsupportedSource),
                        );
                        assert!(evidence.is_empty());
                    }
                }
            }

            fn replace_structural_tag(op: &mut Op, primitive: Primitive) -> bool {
                match &mut op.kind {
                    Kind::Primitive { lemma, .. }
                    | Kind::Callback {
                        protocol: lemma, ..
                    }
                    | Kind::Iterate {
                        protocol: lemma, ..
                    }
                    | Kind::Construct {
                        cleanup: Some(lemma),
                        ..
                    } => {
                        *lemma = primitive;
                        true
                    }
                    Kind::Value(_)
                    | Kind::Scope { .. }
                    | Kind::Bind { .. }
                    | Kind::Evaluate(..)
                    | Kind::ScalarTest(..)
                    | Kind::Choice { .. }
                    | Kind::ShortCircuit(..)
                    | Kind::Call { .. }
                    | Kind::Service(_)
                    | Kind::Construct { cleanup: None, .. }
                    | Kind::Exit(..) => false,
                }
            }

            fn assert_scalar_equality_is_not_structural() {
                let mut case = factory_fixture(false);
                *function_mut(&mut case, "entry_is_valid").block = syn::parse_quote!({
                    __cache.reset();
                    true == false
                });
                rebuild(&mut case);
                let bounds = searches(
                    &case,
                    7,
                    CoupledPopulation {
                        factories: 3,
                        validations: 2,
                    },
                )
                .unwrap();
                assert_eq!(
                    bounds
                        .generated_structural_absence(&case.recipe)
                        .unwrap()
                        .effect_input(),
                    (0, 0),
                );
                assert_eq!(
                    bounds
                        .validation_own_source_work(&case.recipe)
                        .unwrap()
                        .components()[5],
                    Some(2),
                );
            }

            fn assert_numeric_equality_is_not_structural() {
                let mut case = factory_fixture(false);
                *function_mut(&mut case, "entry_is_valid").block = syn::parse_quote!({
                    __cache.reset();
                    match instance {
                        serde_json::Value::Number(number) => {
                            jsonschema::__private::numeric::eq(number, 1_u64)
                        }
                        _ => true,
                    }
                });
                rebuild(&mut case);
                let bounds = searches(
                    &case,
                    7,
                    CoupledPopulation {
                        factories: 3,
                        validations: 2,
                    },
                )
                .unwrap();
                let absence = bounds.generated_structural_absence(&case.recipe).unwrap();
                assert_eq!(absence.effect_input(), (0, 0));
                assert!(
                    absence
                        .primitives
                        .iter()
                        .any(|(_, primitive)| *primitive == Primitive::Numeric)
                );
                let original = bounds
                    .validation_own_source_work(&case.recipe)
                    .unwrap()
                    .components();
                assert_eq!([original[4], original[8], original[9]], [None, None, None]);
            }

            fn assert_no_opaque_boundaries() {
                let mut fixture = factory_fixture(false);
                *function_mut(&mut fixture, "entry_is_valid").block = syn::parse_quote!({
                    __cache.reset();
                    true
                });
                rebuild(&mut fixture);
                for validations in [0, 2] {
                    let bounds = searches(
                        &fixture,
                        7,
                        CoupledPopulation {
                            factories: 3,
                            validations,
                        },
                    )
                    .unwrap();
                    assert!(bounds.programs.is_empty());
                    assert!(bounds.boundary_sites.is_empty());
                    // Empty opaque inventory does not erase the own call graph.
                    assert_eq!(
                        bounds
                            .input
                            .input_partition
                            .as_ref()
                            .unwrap()
                            .helper_calls
                            .len(),
                        2
                    );
                    assert_eq!(bounds.input.required, super::super::duties());
                    assert_eq!(bounds.check_boundary_coverage(&fixture.recipe), Ok(()));
                }
                assert_structural_absence_controls();
            }

            fn assert_function_boundaries(
                bounds: &CoupledSearchBounds,
                fixture: &Fixture,
                owner: &str,
                count: usize,
                coefficient: (u64, u64),
                maxima: (u64, u64),
            ) {
                let id = function(&fixture.recipe, owner);
                let mut expected = Vec::new();
                operations::model::walk(&fixture.recipe.functions[&id].body, &mut |op| {
                    if let Some(role) = expected_boundary_role(op) {
                        expected.push((op.site.clone(), role));
                    }
                    Ok(())
                })
                .unwrap();
                assert_eq!(
                    expected.len(),
                    count,
                    "independent source boundary census: {owner}"
                );
                let actual = bounds
                    .boundary_sites
                    .iter()
                    .filter(|row| row.population.site.function == id)
                    .collect::<Vec<_>>();
                assert_eq!(actual.len(), count, "complete occurrence census: {owner}");
                for (site, role) in expected {
                    let rows = actual
                        .iter()
                        .filter(|row| row.population.site == site && row.role == role)
                        .collect::<Vec<_>>();
                    assert_eq!(rows.len(), 1, "one row per lexical boundary");
                    let row = &rows[0].population;
                    assert_eq!(
                        (row.per_validation.constant, row.per_validation.nodes),
                        coefficient
                    );
                    assert_eq!((row.per_validation_upper, row.invocations_upper), maxima);
                }
            }

            fn expected_boundary_role(op: &Op) -> Option<BoundaryRole> {
                match &op.kind {
                    Kind::Primitive { lemma, callee, .. } => {
                        Some(BoundaryRole::Direct(*lemma, callee.clone()))
                    }
                    Kind::Callback {
                        protocol, callee, ..
                    } => Some(BoundaryRole::Callback(*protocol, callee.clone())),
                    Kind::Iterate {
                        protocol, callee, ..
                    } => Some(BoundaryRole::Iteration(*protocol, callee.clone())),
                    Kind::Value(_)
                    | Kind::Scope { .. }
                    | Kind::Bind { .. }
                    | Kind::Evaluate(..)
                    | Kind::ScalarTest(..)
                    | Kind::Choice { .. }
                    | Kind::ShortCircuit(..)
                    | Kind::Call { .. }
                    | Kind::Service(_)
                    | Kind::Construct { .. }
                    | Kind::Exit(..) => None,
                }
            }

            fn assert_boundary_refusals(bounds: &CoupledSearchBounds, fixture: &Fixture) {
                let input = bounds.input.input_partition.as_ref().unwrap();
                let rows = &bounds.boundary_sites;
                assert_eq!(bounds.check_boundary_coverage(&fixture.recipe), Ok(()));
                assert!(!rows.is_empty());
                assert!(!input.helper_calls.is_empty());
                let mut missing = rows.clone();
                missing.pop();
                assert_eq!(
                    check_boundary_inventory(&fixture.recipe, input, &missing),
                    Err(CoupledRefusal::BoundaryCoverage)
                );
                let mut duplicate = rows.clone();
                duplicate.push(rows[0].clone());
                assert_eq!(
                    check_boundary_inventory(&fixture.recipe, input, &duplicate),
                    Err(CoupledRefusal::BoundaryCoverage)
                );
                let mut extra = rows.clone();
                let mut foreign = rows[0].clone();
                foreign.population.site = bounds.input.factory.programs[0].constructor.clone();
                extra.push(foreign);
                assert_eq!(
                    check_boundary_inventory(&fixture.recipe, input, &extra),
                    Err(CoupledRefusal::BoundaryCoverage)
                );
                let mut wrong_owner = rows.clone();
                wrong_owner[0].population.site.function = bounds.input.factory.root;
                assert_eq!(
                    check_boundary_inventory(&fixture.recipe, input, &wrong_owner),
                    Err(CoupledRefusal::BoundaryCoverage)
                );
                for whole in [false, true] {
                    let mut incorrect = rows.clone();
                    if whole {
                        incorrect[0].population.invocations_upper = incorrect[0]
                            .population
                            .invocations_upper
                            .checked_add(1)
                            .unwrap();
                    } else {
                        incorrect[0].population.per_validation_upper = incorrect[0]
                            .population
                            .per_validation_upper
                            .checked_add(1)
                            .unwrap();
                    }
                    assert_eq!(
                        check_boundary_inventory(&fixture.recipe, input, &incorrect),
                        Err(CoupledRefusal::BoundaryCoverage)
                    );
                }
                let mut overflow = rows.clone();
                overflow[0].population.per_validation.constant = u64::MAX;
                overflow[0].population.per_validation.nodes = 1;
                assert_eq!(
                    check_boundary_inventory(&fixture.recipe, input, &overflow),
                    Err(CoupledRefusal::Overflow)
                );
                assert_boundary_call_refusals(bounds, fixture);
            }

            fn assert_boundary_call_refusals(bounds: &CoupledSearchBounds, fixture: &Fixture) {
                let input = bounds.input.input_partition.as_ref().unwrap();
                let rows = &bounds.boundary_sites;
                let mut missing_call = input.clone();
                let mut wrong_role = rows.clone();
                wrong_role[0].role = BoundaryRole::Direct(
                    Primitive::StringAccess,
                    "fake_missing_boundary".to_owned(),
                );
                assert_eq!(
                    check_boundary_inventory(&fixture.recipe, input, &wrong_role),
                    Err(CoupledRefusal::BoundaryCoverage)
                );
                missing_call.helper_calls.pop();
                assert_eq!(
                    check_boundary_inventory(&fixture.recipe, &missing_call, rows),
                    Err(CoupledRefusal::BoundaryCoverage)
                );
                let mut duplicate_call = input.clone();
                duplicate_call
                    .helper_calls
                    .push(input.helper_calls[0].clone());
                assert_eq!(
                    check_boundary_inventory(&fixture.recipe, &duplicate_call, rows),
                    Err(CoupledRefusal::BoundaryCoverage)
                );
                let mut wrong_call = input.clone();
                wrong_call.helper_calls[0].target = bounds.input.factory.root;
                assert_eq!(
                    check_boundary_inventory(&fixture.recipe, &wrong_call, rows),
                    Err(CoupledRefusal::BoundaryCoverage)
                );
                let mut erased = fixture.recipe.clone();
                assert!(!erased.initialization.is_empty());
                erased.initialization.clear();
                assert_eq!(
                    bounds.check_boundary_coverage(&erased),
                    Err(CoupledRefusal::BoundaryCoverage)
                );
                let mut filtered = fixture.recipe.clone();
                assert_eq!(filtered.roots.len(), 2);
                filtered
                    .roots
                    .retain(|root| *root == bounds.input.validation_root);
                assert_eq!(filtered.roots.len(), 1);
                assert_eq!(
                    bounds.check_boundary_coverage(&filtered),
                    Err(CoupledRefusal::BoundaryCoverage)
                );
                // Mutant DATA only: two distinct definitions with the same
                // site/role must refuse, not be treated as repeated execution.
                let mut ambiguous = fixture.recipe.clone();
                let entry = function(&ambiguous, ENTRY);
                let mut duplicates = Vec::new();
                operations::model::walk(&ambiguous.functions[&entry].body, &mut |op| {
                    if matches!(&op.kind, Kind::Primitive { callee, .. } if callee == "Map::values")
                    {
                        duplicates.push(op.clone());
                    }
                    Ok(())
                })
                .unwrap();
                assert_eq!(duplicates.len(), 1);
                let Kind::Scope { steps, .. } =
                    &mut ambiguous.functions.get_mut(&entry).unwrap().body.kind
                else {
                    panic!("entry scope");
                };
                steps.insert(0, duplicates.pop().unwrap());
                assert_eq!(
                    check_boundary_inventory(&ambiguous, input, rows),
                    Err(CoupledRefusal::BoundaryCoverage)
                );
            }

            fn assert_boundary_populations() {
                for (cap, factories, validations, twice, all_twice, once, all_once) in [
                    (7, 3, 2, 14, 28, 7, 14),
                    (11, 3, 2, 22, 44, 11, 22),
                    (7, 9, 2, 14, 28, 7, 14),
                    (7, 3, 0, 14, 0, 7, 0),
                ] {
                    let fixture = repeated_helper_fixture();
                    let population = CoupledPopulation {
                        factories,
                        validations,
                    };
                    let bounds = searches(&fixture, cap, population).unwrap();
                    assert_eq!(bounds.boundary_sites.len(), 15);
                    assert_function_boundaries(
                        &bounds,
                        &fixture,
                        ENTRY,
                        2,
                        (1, 0),
                        (1, validations),
                    );
                    assert_function_boundaries(
                        &bounds,
                        &fixture,
                        STRING_LEAF,
                        6,
                        (0, 2),
                        (twice, all_twice),
                    );
                    assert_function_boundaries(
                        &bounds,
                        &fixture,
                        OTHER,
                        6,
                        (0, 1),
                        (once, all_once),
                    );
                    assert_function_boundaries(
                        &bounds,
                        &fixture,
                        SENTINEL,
                        1,
                        (0, 2),
                        (twice, all_twice),
                    );
                    assert_function_boundaries(&bounds, &fixture, RESET, 0, (0, 0), (0, 0));
                    assert_function_boundaries(
                        &bounds,
                        &fixture,
                        PUBLIC_VALIDATION,
                        0,
                        (0, 0),
                        (0, 0),
                    );
                    assert_boundary_refusals(&bounds, &fixture);
                }
            }

            pub(super) fn assert_shared_site_boundary_roles(fixture: &Fixture) {
                let entry = function(&fixture.recipe, ENTRY);
                let mut paired = Vec::new();
                operations::model::walk(&fixture.recipe.functions[&entry].body, &mut |op| {
                    if let Kind::Primitive { lemma: Primitive::StringAccess, callee, arguments, .. } = &op.kind
                        && callee == "str::pattern_decision"
                    {
                        let [operand] = arguments.as_slice() else { panic!("one string selector operand"); };
                        assert!(matches!(&operand.kind, Kind::Primitive { lemma: Primitive::StringAccess, callee: operand_callee, .. } if operand_callee == "String::as_str"));
                        assert_eq!(op.site, operand.site);
                        paired.push(op.site.clone());
                    }
                    Ok(())
                }).unwrap();
                assert_eq!(paired.len(), 1);
                let site = &paired[0];
                for (validations, total) in [(0, 0), (1, 11)] {
                    let bounds = searches(
                        fixture,
                        11,
                        CoupledPopulation {
                            factories: 3,
                            validations,
                        },
                    )
                    .unwrap();
                    assert_eq!(bounds.check_boundary_coverage(&fixture.recipe), Ok(()));
                    let indices = bounds
                        .boundary_sites
                        .iter()
                        .enumerate()
                        .filter(|(_, row)| row.population.site == *site)
                        .map(|(index, _)| index)
                        .collect::<Vec<_>>();
                    assert_eq!(indices.len(), 2);
                    let mut roles = bounds
                        .boundary_sites
                        .iter()
                        .filter(|row| row.population.site == *site)
                        .map(|row| row.role.clone())
                        .collect::<Vec<_>>();
                    roles.sort();
                    assert_eq!(
                        roles,
                        vec![
                            BoundaryRole::Direct(
                                Primitive::StringAccess,
                                "String::as_str".to_owned()
                            ),
                            BoundaryRole::Direct(
                                Primitive::StringAccess,
                                "str::pattern_decision".to_owned()
                            )
                        ]
                    );
                    for index in indices {
                        let row = &bounds.boundary_sites[index].population;
                        assert_eq!(
                            (
                                row.per_validation.constant,
                                row.per_validation.nodes,
                                row.per_validation_upper,
                                row.invocations_upper
                            ),
                            (0, 1, 11, total)
                        );
                        let input = bounds.input.input_partition.as_ref().unwrap();
                        let mut missing = bounds.boundary_sites.clone();
                        missing.remove(index);
                        assert_eq!(
                            check_boundary_inventory(&fixture.recipe, input, &missing),
                            Err(CoupledRefusal::BoundaryCoverage)
                        );
                        let mut duplicate = bounds.boundary_sites.clone();
                        duplicate.push(bounds.boundary_sites[index].clone());
                        assert_eq!(
                            check_boundary_inventory(&fixture.recipe, input, &duplicate),
                            Err(CoupledRefusal::BoundaryCoverage)
                        );
                    }
                }
            }

            fn items(fixture: &mut Fixture) -> &mut Vec<syn::Item> {
                fixture
                    .syntax
                    .items
                    .iter_mut()
                    .find_map(|item| {
                        if let syn::Item::Mod(module) = item
                            && module.ident == "__coupled_impl"
                        {
                            Some(&mut module.content.as_mut().unwrap().1)
                        } else {
                            None
                        }
                    })
                    .unwrap()
            }

            fn function_mut<'a>(fixture: &'a mut Fixture, name: &str) -> &'a mut syn::ItemFn {
                items(fixture)
                    .iter_mut()
                    .find_map(|item| {
                        if let syn::Item::Fn(declaration) = item
                            && declaration.sig.ident == name
                        {
                            Some(declaration)
                        } else {
                            None
                        }
                    })
                    .unwrap()
            }

            fn rebuild(fixture: &mut Fixture) {
                fixture.recipe = operations::classify_source_body(&fixture.syntax, &[], &[])
                    .unwrap()
                    .recipe()
                    .clone();
                input(
                    fixture,
                    7,
                    CoupledPopulation {
                        factories: 3,
                        validations: 2,
                    },
                )
                .unwrap();
            }

            fn assert_constant_searches() {
                let mut fixture = protocol_fixture(false);
                *function_mut(&mut fixture, "entry_is_valid").block = syn::parse_quote!({
                    __cache.reset();
                    match instance {
                        serde_json::Value::String(subject) => string_leaf(subject, __cache),
                        _ => true,
                    }
                });
                rebuild(&mut fixture);
                for (cap, validations, total) in [(7, 2, 2), (11, 0, 0), (11, 5, 5)] {
                    let bounds = searches(
                        &fixture,
                        cap,
                        CoupledPopulation {
                            factories: 3,
                            validations,
                        },
                    )
                    .unwrap();
                    assert_eq!(bounds.programs.len(), 2);
                    assert_program(
                        &bounds.programs[0],
                        FIRST,
                        "pattern_0_cache",
                        &source_sites(&fixture.recipe, STRING_LEAF, 1),
                        (1, 0),
                        (1, total),
                    );
                    assert_program(
                        &bounds.programs[1],
                        SECOND,
                        "pattern_1_cache",
                        &[],
                        (0, 0),
                        (0, 0),
                    );
                    assert_eq!(
                        (
                            bounds.programs[0].per_validation_upper,
                            bounds.programs[0].invocations_upper
                        ),
                        (1, total)
                    );
                    assert_eq!(
                        (bounds.per_validation_upper, bounds.invocations_upper),
                        (1, total)
                    );
                    assert_eq!(bounds.input.required, super::super::duties());
                }
            }

            fn eight_searches(program: &syn::Ident, field: &syn::Ident) -> syn::Block {
                let mut expression: syn::Expr = syn::parse_quote!(sentinel(subject, __cache));
                for _ in 0..8_u8 {
                    expression = syn::parse_quote!(#expression && regex.search_half_with(
                        &mut __cache.#field,
                        &__ra::Input::new(subject).earliest(true),
                    ).is_some());
                }
                syn::parse_quote!({ #program.as_ref().is_some_and(|regex| { #expression }) })
            }

            fn eight_site_fixture() -> Fixture {
                let mut fixture = protocol_fixture(false);
                *function_mut(&mut fixture, "string_leaf").block = eight_searches(
                    &syn::parse_quote!(PATTERN_0_REGEX),
                    &syn::parse_quote!(pattern_0_cache),
                );
                rebuild(&mut fixture);
                fixture
            }

            fn repeated_helper_fixture() -> Fixture {
                let mut fixture = protocol_fixture(false);
                *function_mut(&mut fixture, "entry_is_valid").block = syn::parse_quote!({
                    __cache.reset();
                    match instance {
                        serde_json::Value::Object(obj) => {
                            obj.values().all(|instance| match instance {
                                serde_json::Value::String(subject) => {
                                    string_leaf(subject, __cache)
                                        && string_leaf(subject, __cache)
                                        && other_leaf(subject, __cache)
                                }
                                _ => true,
                            })
                        }
                        _ => true,
                    }
                });
                items(&mut fixture).push(syn::parse_quote! {
                    fn other_leaf(subject: &str, __cache: &mut __SearchCache) -> bool {
                        PATTERN_1_REGEX.as_ref().is_some_and(|regex| regex.search_half_with(
                            &mut __cache.pattern_1_cache,
                            &__ra::Input::new(subject).earliest(true),
                        ).is_some())
                    }
                });
                rebuild(&mut fixture);
                fixture
            }

            fn assert_boundary_profiles() {
                for validations in [2, 0] {
                    let mut sample = super::super::fixture(false);
                    *function_mut(&mut sample, "leaf").block = syn::parse_quote!({
                        match instance {
                            serde_json::Value::Number(n) => {
                                jsonschema::__private::numeric::ge(n, 1u64)
                            }
                            serde_json::Value::Object(obj) => obj.contains_key("fake_\u{e9}"),
                            serde_json::Value::String(subject) => match subject.as_str() {
                                "fake_one" | "fake_two" => subject.starts_with("fake_"),
                                _ => true,
                            },
                            _ => false,
                        }
                    });
                    rebuild(&mut sample);
                    let mut bounds = searches(
                        &sample,
                        7,
                        CoupledPopulation {
                            factories: 3,
                            validations,
                        },
                    )
                    .unwrap();
                    let profile_result = bounds.validation_boundary_profiles(&sample.recipe);
                    assert_eq!(profile_result.as_ref().map(|_| ()), Ok(()));
                    let profiles = profile_result.unwrap();
                    assert_eq!(profiles.len(), bounds.boundary_sites.len());
                    let profile_sites = profiles
                        .iter()
                        .map(|row| {
                            (
                                row.site.function,
                                row.site.lexical.clone(),
                                row.role.clone(),
                            )
                        })
                        .collect::<BTreeSet<_>>();
                    assert_eq!(profile_sites.len(), profiles.len());
                    assert_eq!(
                        profile_sites,
                        bounds
                            .boundary_sites
                            .iter()
                            .map(|row| (
                                row.population.site.function,
                                row.population.site.lexical.clone(),
                                row.role.clone(),
                            ))
                            .collect::<BTreeSet<_>>()
                    );
                    assert_profile_contents(&profiles);
                    bounds.boundary_sites.pop().unwrap();
                    assert_eq!(
                        bounds.validation_boundary_profiles(&sample.recipe),
                        Err(CoupledRefusal::BoundaryCoverage)
                    );
                }
            }

            #[test]
            fn source_iterator_sites_bind_collection_and_both_populations() {
                let fixture = protocol_fixture(false);
                let population = CoupledPopulation {
                    factories: 3,
                    validations: 2,
                };
                let bounds = searches(&fixture, 7, population).unwrap();
                let rows = bounds.iterator_site_bounds(&fixture.recipe).unwrap();
                assert_eq!(rows.len(), 1);
                let row = &rows[0];
                assert_eq!(row.callee, "Iterator::all");
                assert_eq!(row.collection, IteratorCollection::Map);
                assert_eq!(
                    row.traversals.per_validation,
                    SourceBoundCoeff {
                        constant: 1,
                        nodes: 0
                    }
                );
                assert_eq!(row.traversals.per_validation_upper, 1);
                assert_eq!(row.traversals.invocations_upper, 2);
                assert_eq!(
                    row.successful_advances.per_validation,
                    SourceBoundCoeff {
                        constant: 0,
                        nodes: 1
                    }
                );
                assert_eq!(row.successful_advances.per_validation_upper, 7);
                assert_eq!(row.successful_advances.invocations_upper, 14);

                let mut missing = bounds;
                missing.iterator_sites.clear();
                assert_eq!(
                    missing.iterator_site_bounds(&fixture.recipe),
                    Err(CoupledRefusal::BoundaryCoverage)
                );

                let mut duplicate = searches(&fixture, 7, population).unwrap();
                duplicate
                    .iterator_sites
                    .push(duplicate.iterator_sites[0].clone());
                assert_eq!(
                    duplicate.iterator_site_bounds(&fixture.recipe),
                    Err(CoupledRefusal::BoundaryCoverage)
                );

                let mut wrong_collection = searches(&fixture, 7, population).unwrap();
                wrong_collection.iterator_sites[0].collection = IteratorCollection::Array;
                assert_eq!(
                    wrong_collection.iterator_site_bounds(&fixture.recipe),
                    Err(CoupledRefusal::BoundaryCoverage)
                );

                let mut wrong_population = searches(&fixture, 7, population).unwrap();
                wrong_population.iterator_sites[0]
                    .successful_advances
                    .invocations_upper += 1;
                assert_eq!(
                    wrong_population.iterator_site_bounds(&fixture.recipe),
                    Err(CoupledRefusal::BoundaryCoverage)
                );
                assert_fixed_accessor_populations();
            }

            fn assert_fixed_accessor_populations() {
                let mut fixture = super::super::fixture(false);
                *function_mut(&mut fixture, "entry_is_valid").block = syn::parse_quote!({
                    __cache.reset();
                    match instance {
                        serde_json::Value::Array(arr) => {
                            arr.iter().all(|instance| leaf(instance, __cache))
                        }
                        _ => true,
                    }
                });
                *function_mut(&mut fixture, "leaf").block = syn::parse_quote!({
                    instance.is_string()
                        && instance.is_number()
                        && instance.is_boolean()
                        && instance.is_null()
                        && instance.is_array()
                        && instance.is_object()
                        && match instance {
                            serde_json::Value::String(subject) => {
                                subject.len() > 0
                                    && !subject.is_empty()
                                    && !subject.as_str().is_empty()
                            }
                            serde_json::Value::Array(arr) => arr.len() > 0 && !arr.is_empty(),
                            serde_json::Value::Object(obj) => obj.len() > 0 && !obj.is_empty(),
                            _ => true,
                        }
                });
                rebuild(&mut fixture);
                for (cap, factories, validations, calls) in
                    [(7, 3, 2, 14), (11, 3, 2, 22), (7, 9, 2, 14), (7, 3, 0, 0)]
                {
                    let bounds = searches(
                        &fixture,
                        cap,
                        CoupledPopulation {
                            factories,
                            validations,
                        },
                    )
                    .unwrap();
                    assert_fixed_accessor_rows(&bounds, &fixture, cap, calls);
                }
                assert_empty_accessor_families(fixture);
            }

            fn assert_fixed_accessor_rows(
                bounds: &CoupledSearchBounds,
                fixture: &Fixture,
                cap: u64,
                calls: u64,
            ) {
                let rows = bounds.accessor_site_bounds(&fixture.recipe).unwrap();
                assert_eq!(rows.len(), 13);
                let profiles = bounds
                    .validation_boundary_profiles(&fixture.recipe)
                    .unwrap();
                let mut names = rows
                    .iter()
                    .map(|row| fixed_accessor_name(row, &profiles, cap, calls))
                    .collect::<Vec<_>>();
                names.sort_unstable();
                assert_eq!(
                    names,
                    vec![
                        "Array::is_empty",
                        "Array::len",
                        "Map::is_empty",
                        "Map::len",
                        "String::is_empty",
                        "String::is_empty",
                        "String::len",
                        "Value::is_array",
                        "Value::is_boolean",
                        "Value::is_null",
                        "Value::is_number",
                        "Value::is_object",
                        "Value::is_string",
                    ]
                );
                assert_eq!(
                    rows.iter()
                        .map(|row| (&row.profile.site, &row.profile.role))
                        .collect::<BTreeSet<_>>()
                        .len(),
                    13
                );
                // The as_str operation stays in R1, not a second A1 row.
                assert_eq!(bounds.string_site_bounds(&fixture.recipe).unwrap().len(), 1);
                assert_eq!(
                    bounds.factory_accessor_site_bounds(&fixture.recipe),
                    Ok(Vec::new())
                );
            }

            fn fixed_accessor_name<'a>(
                row: &'a AccessorSiteBound,
                profiles: &[BoundaryProfile],
                cap: u64,
                calls: u64,
            ) -> &'a str {
                assert!(profiles.contains(&row.profile));
                assert_eq!(row.effect_input(), (AccessorHelper::Fixed, calls));
                assert_eq!(accessor_helper(&row.profile), Ok(AccessorHelper::Fixed));
                let AccessorPopulation::Validation(population) = &row.population else {
                    panic!("borrowed accessor lost its validation population");
                };
                assert_eq!(population.site, row.profile.site);
                assert_eq!(
                    population.per_validation,
                    SourceBoundCoeff {
                        constant: 0,
                        nodes: 1,
                    }
                );
                assert_eq!(population.per_validation_upper, cap);
                let BoundaryRole::Direct(Primitive::ValueAccess, callee) = &row.profile.role else {
                    panic!("fixed accessor role");
                };
                let receiver = row.profile.receiver.as_ref().unwrap();
                assert!(receiver.borrowed);
                assert_eq!(row.profile.arguments, vec![(receiver.clone(), None)]);
                assert!(row.profile.parameters.is_empty());
                assert_eq!(row.profile.callback_uses, None);
                assert!(row.profile.iteration_collection.is_none());
                assert!(row.profile.string_patterns.is_empty());
                callee.as_str()
            }

            fn assert_empty_accessor_families(mut fixture: Fixture) {
                *function_mut(&mut fixture, "leaf").block = syn::parse_quote!({ true });
                rebuild(&mut fixture);
                for validations in [0, 2] {
                    let bounds = searches(
                        &fixture,
                        11,
                        CoupledPopulation {
                            factories: 9,
                            validations,
                        },
                    )
                    .unwrap();
                    assert_eq!(bounds.accessor_site_bounds(&fixture.recipe), Ok(Vec::new()));
                    assert_eq!(
                        bounds.factory_accessor_site_bounds(&fixture.recipe),
                        Ok(Vec::new())
                    );
                }
            }

            #[test]
            fn numeric_sites_bind_all_approved_calls_and_independent_populations() {
                for (cap, factories, validations, calls) in
                    [(7, 3, 2, 14), (11, 3, 2, 22), (7, 9, 2, 14), (7, 3, 0, 0)]
                {
                    let mut fixture = super::super::fixture(false);
                    *function_mut(&mut fixture, "leaf").block = syn::parse_quote!({
                        match instance {
                            serde_json::Value::Number(n) => {
                                jsonschema::__private::numeric::ge(n, 0u64)
                                    && jsonschema::__private::numeric::gt(n, 1u64)
                                    && jsonschema::__private::numeric::le(n, 0u64)
                                    && jsonschema::__private::numeric::lt(n, 1u64)
                                    && jsonschema::__private::numeric::eq(n, 1u64)
                                    && jsonschema::__private::types::is_integer_draft4(n)
                            }
                            _ => false,
                        }
                    });
                    rebuild(&mut fixture);
                    let bounds = searches(
                        &fixture,
                        cap,
                        CoupledPopulation {
                            factories,
                            validations,
                        },
                    )
                    .unwrap();
                    let rows = bounds.numeric_site_bounds(&fixture.recipe).unwrap();
                    assert_eq!(rows.len(), 6);
                    assert_eq!(
                        rows.iter()
                            .map(|row| &row.site)
                            .collect::<BTreeSet<_>>()
                            .len(),
                        6
                    );
                    assert_eq!(
                        rows.iter()
                            .map(NumericSiteBound::effect_input)
                            .collect::<Vec<_>>(),
                        vec![
                            (NumericHelper::Compare, calls),
                            (NumericHelper::Compare, calls),
                            (NumericHelper::Compare, calls),
                            (NumericHelper::Compare, calls),
                            (NumericHelper::Compare, calls),
                            (NumericHelper::Draft4Integer, calls),
                        ]
                    );
                    assert!(rows.iter().all(|row| row.population.per_validation
                        == SourceBoundCoeff {
                            constant: 0,
                            nodes: 1
                        }));
                    assert!(
                        rows.iter()
                            .all(|row| row.population.per_validation_upper == cap)
                    );
                    assert_numeric_profile_refusals(&bounds, &fixture.recipe);
                }
            }

            #[test]
            fn string_sites_bind_decoded_literals_all_alternatives_and_populations() {
                for (cap, factories, validations, calls) in
                    [(7, 3, 2, 14), (11, 3, 2, 22), (7, 9, 2, 14), (7, 3, 0, 0)]
                {
                    let mut fixture = super::super::fixture(false);
                    *function_mut(&mut fixture, "leaf").block = syn::parse_quote!({
                        match instance {
                            serde_json::Value::String(subject) => {
                                subject.starts_with("a&\u{e9}")
                                    && matches!(subject.as_str(), "\u{e9}" | "fake_" | "")
                                    && subject != "z"
                            }
                            _ => false,
                        }
                    });
                    rebuild(&mut fixture);
                    let bounds = searches(
                        &fixture,
                        cap,
                        CoupledPopulation {
                            factories,
                            validations,
                        },
                    )
                    .unwrap();
                    let rows = bounds.string_site_bounds(&fixture.recipe).unwrap();
                    assert_eq!(rows.len(), 4);
                    assert_eq!(
                        bounds
                            .validation_boundary_profiles(&fixture.recipe)
                            .unwrap()
                            .iter()
                            .filter(|profile| matches!(
                                &profile.role,
                                BoundaryRole::Direct(Primitive::StringAccess, _)
                            ))
                            .map(|profile| (&profile.site, &profile.role))
                            .collect::<BTreeSet<_>>()
                            .len(),
                        4
                    );
                    assert_eq!(
                        rows.iter()
                            .map(|row| &row.site)
                            .collect::<BTreeSet<_>>()
                            .len(),
                        3
                    );
                    let mut effects = rows
                        .iter()
                        .flat_map(|row| {
                            let (helpers, site_calls) = row.effect_input();
                            helpers.iter().map(move |helper| (*helper, site_calls))
                        })
                        .collect::<Vec<_>>();
                    effects.sort_unstable();
                    assert_eq!(
                        effects,
                        vec![
                            (StringHelper::BorrowedView, calls),
                            (StringHelper::LiteralComparison { bytes: 0 }, calls),
                            (StringHelper::LiteralComparison { bytes: 1 }, calls),
                            (StringHelper::LiteralComparison { bytes: 2 }, calls),
                            (StringHelper::LiteralComparison { bytes: 4 }, calls),
                            (StringHelper::LiteralComparison { bytes: 5 }, calls),
                        ]
                    );
                    assert!(rows.iter().all(|row| row.population.per_validation
                        == SourceBoundCoeff {
                            constant: 0,
                            nodes: 1
                        }));
                }
            }

            #[test]
            fn string_sites_refuse_nonliteral_or_ordering_and_accept_empty_family() {
                let blocks: [syn::Block; 2] = [
                    syn::parse_quote!({
                        match instance {
                            serde_json::Value::String(subject) => subject.starts_with(subject),
                            _ => false,
                        }
                    }),
                    syn::parse_quote!({
                        match instance {
                            serde_json::Value::String(subject) => subject.as_str() < "z",
                            _ => false,
                        }
                    }),
                ];
                for validations in [0, 2] {
                    for block in &blocks {
                        let mut fixture = super::super::fixture(false);
                        *function_mut(&mut fixture, "leaf").block = block.clone();
                        rebuild(&mut fixture);
                        let bounds = searches(
                            &fixture,
                            7,
                            CoupledPopulation {
                                factories: 3,
                                validations,
                            },
                        )
                        .unwrap();
                        assert_eq!(
                            bounds.string_site_bounds(&fixture.recipe),
                            Err(CoupledRefusal::BoundaryCoverage)
                        );
                    }
                    let mut fixture = super::super::fixture(false);
                    *function_mut(&mut fixture, "leaf").block = syn::parse_quote!({ true });
                    rebuild(&mut fixture);
                    let bounds = searches(
                        &fixture,
                        11,
                        CoupledPopulation {
                            factories: 9,
                            validations,
                        },
                    )
                    .unwrap();
                    assert_eq!(bounds.string_site_bounds(&fixture.recipe), Ok(Vec::new()));
                }
            }

            fn assert_numeric_profile_refusals(bounds: &CoupledSearchBounds, recipe: &Recipe) {
                type Edit = fn(&mut BoundaryProfile);
                let profiles = bounds.validation_boundary_profiles(recipe).unwrap();
                let original = profiles
                    .iter()
                    .find(|profile| {
                        matches!(
                            &profile.role, BoundaryRole::Direct(Primitive::Numeric, name)
                                if name == "jsonschema::__private::numeric::ge"
                        )
                    })
                    .unwrap();
                assert_eq!(numeric_helper(original), Ok(NumericHelper::Compare));
                let edits: [Edit; 9] = [
                    |profile| profile.receiver = Some(profile.arguments[0].0.clone()),
                    |profile| profile.arguments[0].0.borrowed = false,
                    |profile| profile.arguments[0].0.ty = Ty::Scalar,
                    |profile| profile.arguments[0].1 = Some(Atom::Scalar("0u64".into())),
                    |profile| profile.arguments[1].0.borrowed = true,
                    |profile| profile.arguments[1].0.ty = Ty::Number,
                    |profile| profile.result.ty = Ty::Scalar,
                    |profile| profile.result.borrowed = true,
                    |profile| {
                        profile.role = BoundaryRole::Direct(
                            Primitive::Numeric,
                            "fake_unreviewed_numeric".into(),
                        );
                    },
                ];
                for edit in edits {
                    let mut changed = original.clone();
                    edit(&mut changed);
                    assert_ne!(&changed, original);
                    assert_eq!(
                        numeric_helper(&changed),
                        Err(CoupledRefusal::BoundaryCoverage)
                    );
                }
                assert_eq!(numeric_helper(original), Ok(NumericHelper::Compare));
            }

            #[test]
            fn numeric_sites_refuse_unreviewed_literals_and_accept_an_empty_family() {
                for validations in [0, 2] {
                    for literal in [syn::parse_quote!(2u64), syn::parse_quote!(1i64)] {
                        let mut fixture = super::super::fixture(false);
                        let value: syn::Expr = literal;
                        *function_mut(&mut fixture, "leaf").block = syn::parse_quote!({
                            match instance {
                                serde_json::Value::Number(n) => {
                                    jsonschema::__private::numeric::ge(n, #value)
                                }
                                _ => false,
                            }
                        });
                        rebuild(&mut fixture);
                        let bounds = searches(
                            &fixture,
                            7,
                            CoupledPopulation {
                                factories: 3,
                                validations,
                            },
                        )
                        .unwrap();
                        assert_eq!(
                            bounds.numeric_site_bounds(&fixture.recipe),
                            Err(CoupledRefusal::BoundaryCoverage)
                        );
                    }
                    let mut fixture = super::super::fixture(false);
                    *function_mut(&mut fixture, "leaf").block = syn::parse_quote!({ true });
                    rebuild(&mut fixture);
                    let bounds = searches(
                        &fixture,
                        11,
                        CoupledPopulation {
                            factories: 9,
                            validations,
                        },
                    )
                    .unwrap();
                    assert_eq!(bounds.numeric_site_bounds(&fixture.recipe), Ok(Vec::new()));
                }
            }

            #[test]
            fn json_lookup_sites_bind_literal_bytes_and_validation_populations() {
                for (cap, factories, validations, total) in
                    [(7, 3, 2, 14), (11, 3, 2, 22), (7, 9, 2, 14), (7, 3, 0, 0)]
                {
                    let mut fixture = super::super::fixture(false);
                    *function_mut(&mut fixture, "leaf").block = syn::parse_quote!({
                        match instance {
                            serde_json::Value::Object(obj) => {
                                obj.contains_key("fake_\u{e9}") && obj.contains_key("")
                            }
                            _ => false,
                        }
                    });
                    rebuild(&mut fixture);
                    let bounds = searches(
                        &fixture,
                        cap,
                        CoupledPopulation {
                            factories,
                            validations,
                        },
                    )
                    .unwrap();
                    let rows = bounds.json_lookup_site_bounds(&fixture.recipe).unwrap();
                    assert_eq!(rows.len(), 2);
                    assert_ne!(rows[0].site, rows[1].site);
                    assert_eq!(
                        rows.iter()
                            .map(JsonLookupSiteBound::effect_input)
                            .collect::<Vec<_>>(),
                        vec![(7, total), (0, total)]
                    );
                    for row in &rows {
                        assert_eq!(row.population.per_validation_upper, cap);
                        assert_eq!(
                            row.population.per_validation,
                            SourceBoundCoeff {
                                constant: 0,
                                nodes: 1,
                            }
                        );
                    }
                    assert_json_lookup_source_refusals(&bounds, &fixture);
                    assert_eq!(bounds.json_lookup_site_bounds(&fixture.recipe), Ok(rows));
                }
            }

            fn assert_json_lookup_source_refusals(bounds: &CoupledSearchBounds, fixture: &Fixture) {
                #[derive(Debug)]
                enum LookupEdit {
                    OwnedReceiver,
                    UnknownCallee,
                    DynamicQuery,
                    OwnedQuery,
                    WrongReceiverType,
                }
                for mutation in [
                    LookupEdit::OwnedReceiver,
                    LookupEdit::UnknownCallee,
                    LookupEdit::DynamicQuery,
                    LookupEdit::OwnedQuery,
                    LookupEdit::WrongReceiverType,
                ] {
                    let mut changed = fixture.recipe.clone();
                    let leaf = function(&changed, "__coupled_impl::leaf");
                    let op =
                        first_json_lookup_mut(&mut changed.functions.get_mut(&leaf).unwrap().body);
                    let before = op.clone();
                    let Kind::Primitive {
                        callee,
                        receiver,
                        arguments,
                        ..
                    } = &mut op.kind
                    else {
                        panic!("fixture lookup");
                    };
                    match mutation {
                        LookupEdit::OwnedReceiver => receiver.as_mut().unwrap().borrowed = false,
                        LookupEdit::UnknownCallee => callee.push_str("_unreviewed"),
                        LookupEdit::DynamicQuery => arguments[1].kind = Kind::Value(Atom::Place),
                        LookupEdit::OwnedQuery => arguments[1].value.borrowed = false,
                        LookupEdit::WrongReceiverType => receiver.as_mut().unwrap().ty = Ty::Array,
                    }
                    assert_ne!(*op, before);
                    assert_eq!(
                        bounds.json_lookup_site_bounds(&changed),
                        Err(CoupledRefusal::BoundaryCoverage),
                        "unmatched lookup source profile {mutation:?} refuses even at V=0"
                    );
                }
            }

            #[test]
            fn json_lookup_population_retains_constant_and_node_axes() {
                let mut fixture = super::super::fixture(false);
                *function_mut(&mut fixture, "entry_is_valid").block = syn::parse_quote!({
                    __cache.reset();
                    leaf(instance, __cache)
                        && match instance {
                            serde_json::Value::Array(arr) => arr
                                .iter()
                                .all(|instance| leaf(instance, __cache) && leaf(instance, __cache)),
                            _ => true,
                        }
                });
                *function_mut(&mut fixture, "leaf").block = syn::parse_quote!({
                    match instance {
                        serde_json::Value::Object(obj) => obj.contains_key("tag"),
                        _ => true,
                    }
                });
                rebuild(&mut fixture);
                for (cap, validations, calls) in [(7, 2, 30), (11, 2, 46), (7, 0, 0)] {
                    let bounds = searches(
                        &fixture,
                        cap,
                        CoupledPopulation {
                            factories: 3,
                            validations,
                        },
                    )
                    .unwrap();
                    let rows = bounds.json_lookup_site_bounds(&fixture.recipe).unwrap();
                    assert_eq!(rows.len(), 1);
                    assert_eq!(
                        rows[0].population.per_validation,
                        SourceBoundCoeff {
                            constant: 1,
                            nodes: 2,
                        }
                    );
                    assert_eq!(rows[0].effect_input(), (3, calls));
                    assert_eq!(
                        checked_bound(rows[0].population.per_validation, NodeCapData { nodes: 2 }),
                        Ok(5)
                    );
                }
            }

            fn first_json_lookup_mut(body: &mut Op) -> &mut Op {
                let Kind::Scope {
                    steps: function_steps,
                    ..
                } = &mut body.kind
                else {
                    panic!("fixture function scope");
                };
                let Kind::Choice { arms, .. } = &mut function_steps[0].kind else {
                    panic!("fixture match");
                };
                let Kind::Scope {
                    steps: arm_steps, ..
                } = &mut arms[0].body.kind
                else {
                    panic!("fixture object arm scope");
                };
                let Kind::ShortCircuit(_, operands) = &mut arm_steps[0].kind else {
                    panic!("fixture paired lookup expression");
                };
                &mut operands[0]
            }

            fn assert_profile_contents(profiles: &[BoundaryProfile]) {
                use crate::schema_validation::operations::model::{Atom, Pattern, Ty};

                let numeric_profiles = profiles
                    .iter()
                    .filter(|row| matches!(&row.role, BoundaryRole::Direct(Primitive::Numeric, _)))
                    .collect::<Vec<_>>();
                assert_eq!(numeric_profiles.len(), 1);
                let numeric = numeric_profiles[0];
                assert_eq!(numeric.source_function, "__coupled_impl::leaf");
                assert_eq!(numeric.receiver, None);
                assert_eq!(numeric.arguments.len(), 2);
                assert_eq!(numeric.arguments[0].0.ty, Ty::Number);
                assert!(numeric.arguments[0].0.borrowed);
                assert_eq!(numeric.arguments[0].1, None);
                assert_eq!(numeric.arguments[1].0.ty, Ty::Scalar);
                assert_eq!(
                    numeric.arguments[1].1,
                    Some(Atom::Scalar("1u64".to_owned()))
                );
                assert_eq!(numeric.result.ty, Ty::Bool);
                assert!(numeric.parameters.is_empty());
                assert!(numeric.string_patterns.is_empty());
                let contains = profiles
                        .iter()
                        .filter(|row| matches!(&row.role, BoundaryRole::Direct(Primitive::MapAccess, name) if name == "Map::contains_key"))
                        .collect::<Vec<_>>();
                assert_eq!(contains.len(), 1);
                assert_eq!(contains[0].receiver.as_ref().unwrap().ty, Ty::Map);
                assert_eq!(
                    contains[0].arguments[1].1,
                    Some(Atom::String("fake_\u{e9}".to_owned()))
                );
                let decision = profiles
                        .iter()
                        .filter(|row| matches!(&row.role, BoundaryRole::Direct(Primitive::StringAccess, name) if name == "str::pattern_decision"))
                        .collect::<Vec<_>>();
                assert_eq!(decision.len(), 1);
                assert_eq!(
                    decision[0].string_patterns,
                    vec![
                        (
                            Pattern::Or(vec![
                                Pattern::Literal("\"fake_one\"".to_owned()),
                                Pattern::Literal("\"fake_two\"".to_owned()),
                            ]),
                            false
                        ),
                        (Pattern::Wild, false),
                    ]
                );
                assert!(profiles.iter().any(|row| matches!(
                    &row.role,
                    BoundaryRole::Iteration(Primitive::IteratorProtocol, _)
                ) && row.parameters.len() == 1));
            }

            fn assert_profile_uses(
                fixture: &Fixture,
                validations: u64,
                owner: &str,
                callee: &str,
                expected: &[&[&str]],
            ) {
                use crate::schema_validation::operations::model::Atom;

                let bounds = searches(
                    fixture,
                    7,
                    CoupledPopulation {
                        factories: 3,
                        validations,
                    },
                )
                .unwrap();
                let profiles = bounds
                    .validation_boundary_profiles(&fixture.recipe)
                    .unwrap();
                for profile in &profiles {
                    if matches!(&profile.role, BoundaryRole::Direct(_, _))
                        || matches!(&profile.role, BoundaryRole::Iteration(_, name) if name == "Iterator::next/for")
                    {
                        assert_eq!(profile.callback_uses, None);
                    }
                }
                let rows = profiles
                    .iter()
                    .filter(|profile| {
                        profile.source_function == owner
                            && match &profile.role {
                                BoundaryRole::Callback(_, name)
                                | BoundaryRole::Iteration(_, name) => name == callee,
                                BoundaryRole::Direct(_, _) => false,
                            }
                    })
                    .collect::<Vec<_>>();
                assert_eq!(rows.len(), expected.len(), "original callback population");
                let source = &fixture.recipe.functions[&function(&fixture.recipe, owner)];
                let mut places = Vec::new();
                operations::model::walk(&source.body, &mut |op| {
                    if matches!(&op.kind, Kind::Value(Atom::Place)) {
                        places.push((op.site.clone(), op.value.clone()));
                    }
                    Ok(())
                })
                .unwrap();
                for (profile, expected_uses) in rows.into_iter().zip(expected) {
                    assert!(
                        profile.callback_uses.is_some(),
                        "missing callback source-use census"
                    );
                    let uses = profile.callback_uses.as_ref().unwrap();
                    let mut names = uses
                        .iter()
                        .map(|(_, binding)| binding.place.as_str())
                        .collect::<Vec<_>>();
                    names.sort_unstable();
                    let mut sorted_expected = expected_uses.to_vec();
                    sorted_expected.sort_unstable();
                    assert_eq!(names, sorted_expected);
                    let mut scope = profile.site.lexical.clone();
                    scope.push(1);
                    let mut unique = BTreeSet::new();
                    for (site, binding) in uses {
                        assert_eq!(site.function, profile.site.function);
                        assert!(site.lexical.starts_with(&scope));
                        assert!(unique.insert((site.function, site.lexical.clone())));
                        assert!(
                            places.contains(&(site.clone(), binding.clone())),
                            "original place-use anchor must survive"
                        );
                        assert!(binding.declaration.as_ref().is_none_or(|declaration| {
                            declaration.function != profile.site.function
                                || !declaration.lexical.starts_with(&scope)
                        }));
                    }
                }
            }

            fn assert_callback_source_uses() {
                for validations in [2, 0] {
                    assert_basic_callback_source_uses(validations);
                    assert_nested_callback_source_uses(validations);
                    assert_static_callback_source_uses(validations);
                }
            }

            fn assert_basic_callback_source_uses(validations: u64) {
                let fixture = protocol_fixture(false);
                assert_profile_uses(
                    &fixture,
                    validations,
                    ENTRY,
                    "Iterator::all",
                    &[&["__cache"]],
                );
                assert_profile_uses(
                    &fixture,
                    validations,
                    STRING_LEAF,
                    "Option::is_some_and",
                    &[&["__cache", "__cache", "subject", "subject"]],
                );

                let eight = eight_site_fixture();
                assert_profile_uses(
                    &eight,
                    validations,
                    STRING_LEAF,
                    "Option::is_some_and",
                    &[&[
                        "__cache", "__cache", "__cache", "__cache", "__cache", "__cache",
                        "__cache", "__cache", "__cache", "subject", "subject", "subject",
                        "subject", "subject", "subject", "subject", "subject", "subject",
                    ]],
                );

                let local = super::local_fixture();
                assert_profile_uses(
                    &local,
                    validations,
                    ENTRY,
                    "Iterator::all",
                    &[&["__cache", "__cache", "__req_0"]],
                );

                let rescan = protocol_fixture(true);
                assert_profile_uses(
                    &rescan,
                    validations,
                    ENTRY,
                    "Iterator::all",
                    &[&["__cache"]],
                );
                let bounds = searches(
                    &rescan,
                    7,
                    CoupledPopulation {
                        factories: 3,
                        validations,
                    },
                )
                .unwrap();
                let profiles = bounds.validation_boundary_profiles(&rescan.recipe).unwrap();
                let loops = profiles.iter().filter(|row| matches!(&row.role, BoundaryRole::Iteration(_, name) if name == "Iterator::next/for")).collect::<Vec<_>>();
                assert_eq!(loops.len(), 1);
                assert_eq!(loops[0].callback_uses, None);
            }

            fn assert_nested_callback_source_uses(validations: u64) {
                let mut fixture = super::super::fixture(false);
                *function_mut(&mut fixture, "entry_is_valid").block = syn::parse_quote!({
                    __cache.reset();
                    match instance {
                        serde_json::Value::Array(items) => items.iter().all(|instance| true),
                        _ => false,
                    }
                });
                rebuild(&mut fixture);
                assert_profile_uses(&fixture, validations, ENTRY, "Iterator::all", &[&[]]);

                *function_mut(&mut fixture, "entry_is_valid").block = syn::parse_quote!({
                    __cache.reset();
                    match instance {
                        serde_json::Value::Array(items) => {
                            items.iter().all(|instance| match instance {
                                serde_json::Value::Array(items) => {
                                    items.iter().all(|instance| leaf(instance, __cache))
                                }
                                _ => true,
                            })
                        }
                        _ => false,
                    }
                });
                rebuild(&mut fixture);
                assert_profile_uses(
                    &fixture,
                    validations,
                    ENTRY,
                    "Iterator::all",
                    &[&["__cache"], &["__cache"]],
                );

                let mut keys = protocol_fixture(false);
                *function_mut(&mut keys, "entry_is_valid").block = syn::parse_quote!({
                    __cache.reset();
                    match instance {
                        serde_json::Value::Object(obj) => {
                            obj.iter().all(|(key, instance)| match instance {
                                serde_json::Value::Array(items) => {
                                    items.iter().all(|instance| key_leaf(key, __cache))
                                }
                                _ => true,
                            })
                        }
                        _ => false,
                    }
                });
                rebuild(&mut keys);
                assert_profile_uses(
                    &keys,
                    validations,
                    ENTRY,
                    "Iterator::all",
                    &[&["__cache"], &["__cache", "key"]],
                );
            }

            fn assert_static_callback_source_uses(validations: u64) {
                use crate::schema_validation::operations::model::Atom;

                let mut fixture = protocol_fixture(false);
                *function_mut(&mut fixture, "string_leaf").block = syn::parse_quote!({
                    let ready = PATTERN_1_REGEX.as_ref().is_some();
                    PATTERN_0_REGEX.as_ref().is_some_and(|regex| {
                        PATTERN_1_REGEX.as_ref().is_some()
                            && ready
                            && sentinel(subject, __cache)
                            && regex
                                .search_half_with(
                                    &mut __cache.pattern_0_cache,
                                    &__ra::Input::new(subject).earliest(true),
                                )
                                .is_some()
                    })
                });
                rebuild(&mut fixture);
                let callback = super::super::site(&fixture.recipe, STRING_LEAF, |op| {
                    matches!(&op.kind, Kind::Callback { .. })
                });
                let mut scope = callback.lexical.clone();
                scope.push(1);
                let source = &fixture.recipe.functions[&function(&fixture.recipe, STRING_LEAF)];
                let mut statics = 0_u64;
                operations::model::walk(&source.body, &mut |op| {
                    if matches!(&op.kind, Kind::Value(Atom::Place))
                        && op.value.place == SECOND
                        && op.site.lexical.starts_with(&scope)
                    {
                        statics = statics.checked_add(1).unwrap();
                    }
                    Ok(())
                })
                .unwrap();
                assert_eq!(statics, 1_u64, "in-body static before-state");
                assert_profile_uses(
                    &fixture,
                    validations,
                    STRING_LEAF,
                    "Option::is_some_and",
                    &[&["__cache", "__cache", "subject", "subject", "ready"]],
                );
            }

            #[test]
            fn repeated_helpers_and_distinct_sites_preserve_search_multiplicity() {
                assert_callback_source_uses();
                assert_boundary_profiles();
                assert_boundary_populations();
                let population = CoupledPopulation {
                    factories: 3,
                    validations: 2,
                };
                let fixture = repeated_helper_fixture();
                let result = searches(&fixture, 7, population);
                assert!(
                    result.is_ok(),
                    "repeated-helper search derivation: {result:?}"
                );
                let bounds = result.unwrap();
                assert_eq!(bounds.programs.len(), 2);
                assert_program(
                    &bounds.programs[0],
                    FIRST,
                    "pattern_0_cache",
                    &source_sites(&fixture.recipe, STRING_LEAF, 1),
                    (0, 2),
                    (14, 28),
                );
                assert_program(
                    &bounds.programs[1],
                    SECOND,
                    "pattern_1_cache",
                    &source_sites(&fixture.recipe, OTHER, 1),
                    (0, 1),
                    (7, 14),
                );
                assert_eq!(
                    (
                        bounds.programs[0].per_validation_upper,
                        bounds.programs[0].invocations_upper
                    ),
                    (14, 28)
                );
                assert_eq!(
                    (
                        bounds.programs[1].per_validation_upper,
                        bounds.programs[1].invocations_upper
                    ),
                    (7, 14)
                );
                assert_eq!(
                    (bounds.per_validation_upper, bounds.invocations_upper),
                    (21, 42)
                );
                assert_eight_site_multiplicity(population);
                assert_hostname_multiplicity();
            }

            fn assert_eight_site_multiplicity(population: CoupledPopulation) {
                let eight = eight_site_fixture();
                let eight_bounds = searches(&eight, 7, population).unwrap();
                assert_eq!(eight_bounds.programs.len(), 2);
                assert_program(
                    &eight_bounds.programs[0],
                    FIRST,
                    "pattern_0_cache",
                    &source_sites(&eight.recipe, STRING_LEAF, 8),
                    (0, 1),
                    (7, 14),
                );
                assert_eq!(
                    (
                        eight_bounds.programs[0].per_validation_upper,
                        eight_bounds.programs[0].invocations_upper
                    ),
                    (56, 112)
                );
                assert_program(
                    &eight_bounds.programs[1],
                    SECOND,
                    "pattern_1_cache",
                    &[],
                    (0, 0),
                    (0, 0),
                );
                assert_eq!(
                    (
                        eight_bounds.per_validation_upper,
                        eight_bounds.invocations_upper
                    ),
                    (56, 112)
                );
            }

            fn assert_hostname_multiplicity() {
                let mut hostname = repeated_helper_fixture();
                *function_mut(&mut hostname, "string_leaf").block = syn::parse_quote!({
                    sentinel(subject, __cache)
                        && crate::schema::staging::formats::hostname(subject)
                        && crate::schema::staging::formats::hostname(subject)
                        && crate::schema::staging::formats::uuid(subject)
                });
                *function_mut(&mut hostname, "other_leaf").block =
                    syn::parse_quote!({ crate::schema::staging::formats::hostname(subject) });
                rebuild(&mut hostname);
                let mut hostname_sites = Vec::new();
                let mut uuid_sites = Vec::new();
                for (owner, count) in [(STRING_LEAF, 2), (OTHER, 1)] {
                    let start = hostname_sites.len();
                    operations::model::walk(
                        &hostname.recipe.functions[&function(&hostname.recipe, owner)].body,
                        &mut |op| {
                            match &op.kind {
                                Kind::Primitive {
                                    lemma: Primitive::HostnameFormat,
                                    callee,
                                    ..
                                } if callee == "crate::schema::staging::formats::hostname" => {
                                    hostname_sites.push(op.site.clone());
                                }
                                Kind::Primitive {
                                    lemma: Primitive::UuidFormat,
                                    callee,
                                    ..
                                } if callee == "crate::schema::staging::formats::uuid" => {
                                    uuid_sites.push(op.site.clone());
                                }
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
                                | Kind::Exit(..) => {}
                            }
                            Ok(())
                        },
                    )
                    .unwrap();
                    assert_eq!(hostname_sites.len().checked_sub(start).unwrap(), count);
                }
                assert_eq!(hostname_sites.len(), 3);
                assert_eq!(uuid_sites.len(), 1);
                assert_ne!(hostname_sites[0], hostname_sites[1]);
                assert_ne!(hostname_sites[0].function, hostname_sites[2].function);
                assert_hostname_population_cases(&hostname, &hostname_sites);
            }

            fn assert_hostname_population_cases(hostname: &Fixture, hostname_sites: &[Site]) {
                for (
                    cap,
                    factories,
                    validations,
                    twice,
                    twice_total,
                    once,
                    once_total,
                    each,
                    total,
                ) in [
                    (7, 3, 2, 14, 28, 7, 14, 35, 70),
                    (11, 3, 2, 22, 44, 11, 22, 55, 110),
                    (7, 9, 2, 14, 28, 7, 14, 35, 70),
                    (7, 3, 0, 14, 0, 7, 0, 35, 0),
                    (7, 0, 2, 14, 28, 7, 14, 35, 70),
                ] {
                    let bounds = searches(
                        hostname,
                        cap,
                        CoupledPopulation {
                            factories,
                            validations,
                        },
                    )
                    .unwrap();
                    assert_eq!(bounds.check_boundary_coverage(&hostname.recipe), Ok(()));
                    assert_hostname_boundary_rows(
                        &bounds,
                        hostname_sites,
                        [
                            (2, twice, twice_total),
                            (2, twice, twice_total),
                            (1, once, once_total),
                        ],
                    );
                    // The existing Deriver, not a second helper walk, owns repeats.
                    let sentinel = function(&hostname.recipe, SENTINEL);
                    let calls = bounds
                        .input
                        .input_partition
                        .as_ref()
                        .unwrap()
                        .helper_calls
                        .iter()
                        .filter(|row| row.target == sentinel)
                        .collect::<Vec<_>>();
                    assert_eq!(calls.len(), 1);
                    assert_eq!(
                        (calls[0].per_attempt.constant, calls[0].per_attempt.nodes),
                        (0, 2)
                    );
                    assert_eq!(
                        bounds.program_populations(),
                        Ok(vec![(FIRST, factories, 0), (SECOND, factories, 0)])
                    );
                    // UUID and ordinary lower-helper entries are not hostname calls.
                    assert_eq!(
                        bounds.hostname_populations(&hostname.recipe),
                        Ok((each, total))
                    );
                }
            }

            fn assert_hostname_boundary_rows(
                bounds: &CoupledSearchBounds,
                hostname_sites: &[Site],
                expected: [(u64, u64, u64); 3],
            ) {
                let rows = bounds
                    .boundary_sites
                    .iter()
                    .filter(|row| {
                        row.role
                            == BoundaryRole::Direct(
                                Primitive::HostnameFormat,
                                "crate::schema::staging::formats::hostname".to_owned(),
                            )
                    })
                    .collect::<Vec<_>>();
                assert_eq!(rows.len(), 3);
                for (site, (nodes, upper, invocations)) in hostname_sites.iter().zip(expected) {
                    let matching = rows
                        .iter()
                        .filter(|row| row.population.site == *site)
                        .collect::<Vec<_>>();
                    assert_eq!(matching.len(), 1);
                    let row = &matching[0].population;
                    assert_eq!(
                        (
                            row.per_validation.constant,
                            row.per_validation.nodes,
                            row.per_validation_upper,
                            row.invocations_upper
                        ),
                        (0, nodes, upper, invocations)
                    );
                }
            }

            fn assert_cross_program_overflow() {
                let mut fixture = repeated_helper_fixture();
                *function_mut(&mut fixture, "string_leaf").block = eight_searches(
                    &syn::parse_quote!(PATTERN_0_REGEX),
                    &syn::parse_quote!(pattern_0_cache),
                );
                *function_mut(&mut fixture, "other_leaf").block = eight_searches(
                    &syn::parse_quote!(PATTERN_1_REGEX),
                    &syn::parse_quote!(pattern_1_cache),
                );
                rebuild(&mut fixture);
                let bounds = searches(
                    &fixture,
                    7,
                    CoupledPopulation {
                        factories: 3,
                        validations: 2,
                    },
                )
                .unwrap();
                assert_eq!(bounds.programs.len(), 2);
                assert_program(
                    &bounds.programs[0],
                    FIRST,
                    "pattern_0_cache",
                    &source_sites(&fixture.recipe, STRING_LEAF, 8),
                    (0, 2),
                    (14, 28),
                );
                assert_program(
                    &bounds.programs[1],
                    SECOND,
                    "pattern_1_cache",
                    &source_sites(&fixture.recipe, OTHER, 8),
                    (0, 1),
                    (7, 14),
                );
                assert_eq!(
                    (
                        bounds.programs[0].per_validation_upper,
                        bounds.programs[0].invocations_upper
                    ),
                    (112, 224)
                );
                assert_eq!(
                    (
                        bounds.programs[1].per_validation_upper,
                        bounds.programs[1].invocations_upper
                    ),
                    (56, 112)
                );
                assert_eq!(
                    (bounds.per_validation_upper, bounds.invocations_upper),
                    (168, 336)
                );
                // Each program fits independently; only the whole sum fails.
                for (cap, validations) in [(0x0C00_0000_0000_0000, 0), (7, 0x0200_0000_0000_0000)] {
                    let population = CoupledPopulation {
                        factories: 0,
                        validations,
                    };
                    input(&fixture, cap, population).unwrap();
                    assert_eq!(
                        searches(&fixture, cap, population),
                        Err(CoupledRefusal::Overflow)
                    );
                }
            }

            #[test]
            fn search_refusals_and_overflow_survive_zero_workload() {
                assert_own_projection_overflow_is_separate();
                let fixture = protocol_fixture(false);
                for validations in [0, 1] {
                    let population = CoupledPopulation {
                        factories: 3,
                        validations,
                    };
                    let result = searches(&fixture, 7, population);
                    assert!(result.is_ok(), "positive source setup: {result:?}");
                    for change_lemma in [false, true] {
                        let mut recipe = fixture.recipe.clone();
                        let search = protocol_search(&mut recipe);
                        let Kind::Primitive { lemma, callee, .. } = &mut search.kind else {
                            panic!("search primitive");
                        };
                        assert_eq!(*lemma, Primitive::RegexSearch);
                        assert_eq!(callee.as_str(), "Regex::search_half_with");
                        if change_lemma {
                            *lemma = Primitive::ValueAccess;
                        } else {
                            *callee = "Regex::search_with".to_owned();
                        }
                        assert_eq!(
                            coupled_search_bounds(
                                &recipe,
                                &fixture.graph,
                                OWNER,
                                MARKER,
                                7,
                                population
                            ),
                            // The unchanged ownership foundation rejects the
                            // malformed engine entry before numeric projection.
                            Err(CoupledRefusal::OwnerBinding)
                        );
                    }
                }
                let aggregate = eight_site_fixture();
                let zero = CoupledPopulation {
                    factories: 0,
                    validations: 0,
                };
                input(&aggregate, 0x4000_0000_0000_0000, zero).unwrap();
                assert_eq!(
                    searches(&aggregate, 0x4000_0000_0000_0000, zero),
                    Err(CoupledRefusal::Overflow)
                );
                let many = CoupledPopulation {
                    factories: 0,
                    validations: 0x0800_0000_0000_0000,
                };
                input(&aggregate, 7, many).unwrap();
                assert_eq!(searches(&aggregate, 7, many), Err(CoupledRefusal::Overflow));
                assert_cross_program_overflow();
                assert_hostname_refusals_and_overflow();
                assert_factory_boundary_refusals();
                assert_accessor_refusals();
            }

            fn assert_accessor_refusals() {
                for validations in [0, 2] {
                    let population = CoupledPopulation {
                        factories: 3,
                        validations,
                    };
                    assert_fixed_accessor_refusals(population);
                    assert_callback_accessor_refusals(population);
                }
            }

            fn assert_fixed_accessor_refusals(population: CoupledPopulation) {
                type Edit = fn(&mut BoundaryProfile);

                let fixture = super::super::fixture(false);
                let bounds = searches(&fixture, 7, population).unwrap();
                let profiles = bounds
                    .validation_boundary_profiles(&fixture.recipe)
                    .unwrap();
                let original = profiles
                    .iter()
                    .find(|profile| profile.source_function == LEAF)
                    .unwrap();
                assert_eq!(accessor_helper(original), Ok(AccessorHelper::Fixed));
                let edits: [Edit; 15] = [
                    |row| row.receiver = None,
                    |row| row.receiver.as_mut().unwrap().borrowed = false,
                    |row| row.receiver.as_mut().unwrap().ty = Ty::Array,
                    |row| row.arguments.clear(),
                    |row| row.arguments.push(row.arguments[0].clone()),
                    |row| row.arguments[0].1 = Some(Atom::Bool(true)),
                    |row| row.arguments[0].0.place.push_str("_changed"),
                    |row| row.result.ty = Ty::Scalar,
                    |row| row.result.borrowed = true,
                    |row| row.result.origin = Origin::Temporary(row.site.clone()),
                    |row| row.result.declaration = Some(row.site.clone()),
                    |row| row.parameters.push(row.result.clone()),
                    |row| row.callback_uses = Some(vec![]),
                    |row| row.iteration_collection = Some(Ty::Array),
                    |row| {
                        row.role = BoundaryRole::Direct(
                            Primitive::ValueAccess,
                            "Value::fake_unreviewed".to_owned(),
                        );
                    },
                ];
                for edit in edits {
                    let mut changed = original.clone();
                    edit(&mut changed);
                    assert_ne!(&changed, original);
                    assert_eq!(
                        accessor_helper(&changed),
                        Err(CoupledRefusal::BoundaryCoverage),
                        "changed accessor metadata refuses even at V=0"
                    );
                }
                assert_fixed_accessor_source(&bounds, &fixture);
            }

            fn assert_fixed_accessor_source(bounds: &CoupledSearchBounds, fixture: &Fixture) {
                enum AccessorSourceEdit {
                    OwnedReceiver,
                    WrongReceiverType,
                    MissingArguments,
                    LiteralReceiver,
                    BorrowedResult,
                    WrongResultType,
                    UnreviewedCallee,
                    ChangedArgumentPlace,
                }

                for mutation in [
                    AccessorSourceEdit::OwnedReceiver,
                    AccessorSourceEdit::WrongReceiverType,
                    AccessorSourceEdit::MissingArguments,
                    AccessorSourceEdit::LiteralReceiver,
                    AccessorSourceEdit::BorrowedResult,
                    AccessorSourceEdit::WrongResultType,
                    AccessorSourceEdit::UnreviewedCallee,
                    AccessorSourceEdit::ChangedArgumentPlace,
                ] {
                    let mut recipe = fixture.recipe.clone();
                    let leaf = function(&recipe, LEAF);
                    let Kind::Scope { steps, .. } =
                        &mut recipe.functions.get_mut(&leaf).unwrap().body.kind
                    else {
                        panic!("leaf scope");
                    };
                    let op = &mut steps[0];
                    let before = op.clone();
                    let Kind::Primitive {
                        receiver,
                        arguments,
                        callee,
                        ..
                    } = &mut op.kind
                    else {
                        panic!("Value predicate");
                    };
                    match mutation {
                        AccessorSourceEdit::OwnedReceiver => {
                            receiver.as_mut().unwrap().borrowed = false;
                        }
                        AccessorSourceEdit::WrongReceiverType => {
                            receiver.as_mut().unwrap().ty = Ty::Map;
                        }
                        AccessorSourceEdit::MissingArguments => arguments.clear(),
                        AccessorSourceEdit::LiteralReceiver => {
                            arguments[0].kind = Kind::Value(Atom::Bool(true));
                        }
                        AccessorSourceEdit::BorrowedResult => op.value.borrowed = true,
                        AccessorSourceEdit::WrongResultType => op.value.ty = Ty::Scalar,
                        AccessorSourceEdit::UnreviewedCallee => callee.push_str("_unreviewed"),
                        AccessorSourceEdit::ChangedArgumentPlace => {
                            arguments[0].value.place.push_str("_changed");
                        }
                    }
                    assert_ne!(*op, before);
                    assert_eq!(
                        bounds.accessor_site_bounds(&recipe),
                        Err(CoupledRefusal::BoundaryCoverage)
                    );
                }
            }

            fn assert_callback_accessor_refusals(population: CoupledPopulation) {
                type Edit = fn(&mut BoundaryProfile);

                let fixture = protocol_fixture(false);
                let bounds = searches(&fixture, 7, population).unwrap();
                let profiles = bounds
                    .validation_boundary_profiles(&fixture.recipe)
                    .unwrap();
                let callback = profiles
                    .iter()
                    .find(|row| {
                        row.role
                            == BoundaryRole::Callback(
                                Primitive::ValueAccess,
                                "Option::is_some_and".to_owned(),
                            )
                    })
                    .unwrap();
                assert_eq!(accessor_helper(callback), Ok(AccessorHelper::OptionShell));
                let edits: [Edit; 8] = [
                    |row| row.receiver.as_mut().unwrap().borrowed = false,
                    |row| row.parameters[0].borrowed = false,
                    |row| row.parameters[0].ty = Ty::Named("fake_owned".to_owned()),
                    |row| row.parameters[0].origin = Origin::Temporary(row.site.clone()),
                    |row| row.parameters[0].declaration = None,
                    |row| row.result.ty = Ty::Option(Box::new(Ty::Cache("fake".to_owned()))),
                    |row| row.callback_uses = None,
                    |row| {
                        row.role = BoundaryRole::Callback(
                            Primitive::ValueAccess,
                            "Option::map".to_owned(),
                        );
                    },
                ];
                for edit in edits {
                    let mut changed = callback.clone();
                    edit(&mut changed);
                    assert_ne!(&changed, callback);
                    assert_eq!(
                        accessor_helper(&changed),
                        Err(CoupledRefusal::BoundaryCoverage)
                    );
                }
                assert_callback_accessor_source(&bounds, &fixture);
            }

            fn assert_callback_accessor_source(bounds: &CoupledSearchBounds, fixture: &Fixture) {
                enum CallbackSourceEdit {
                    Receiver,
                    Parameter,
                    Result,
                }

                for mutation in [
                    CallbackSourceEdit::Receiver,
                    CallbackSourceEdit::Parameter,
                    CallbackSourceEdit::Result,
                ] {
                    let mut recipe = fixture.recipe.clone();
                    let op = super::protocol_callback(&mut recipe);
                    let before = op.clone();
                    let Kind::Callback {
                        receiver,
                        parameters,
                        ..
                    } = &mut op.kind
                    else {
                        panic!("regex Option callback");
                    };
                    match mutation {
                        CallbackSourceEdit::Receiver => receiver.borrowed = false,
                        CallbackSourceEdit::Parameter => parameters[0].borrowed = false,
                        CallbackSourceEdit::Result => {
                            op.value.ty = Ty::Option(Box::new(Ty::Cache("fake".to_owned())));
                        }
                    }
                    assert_ne!(*op, before);
                    assert_eq!(
                        bounds.accessor_site_bounds(&recipe),
                        Err(CoupledRefusal::BoundaryCoverage)
                    );
                }
            }

            fn assert_factory_boundary_refusals() {
                let no_regex = factory_fixture(false);
                let with_regex = factory_fixture(true);
                let mut factory_results = Vec::new();
                for population in [
                    CoupledPopulation {
                        factories: 0,
                        validations: 0,
                    },
                    CoupledPopulation {
                        factories: 2,
                        validations: 1,
                    },
                ] {
                    assert_factory_profiles(&no_regex, population, [1, 0, 0]);
                    assert_factory_profiles(&with_regex, population, [1, 4, 4]);
                    factory_results.push(
                        missing_factory_helper(&no_regex, population)
                            .check_boundary_coverage(&no_regex.recipe),
                    );
                    factory_results.push(
                        misbound_factory_map(&no_regex, population)
                            .check_boundary_coverage(&no_regex.recipe),
                    );
                    append_factory_anchor_refusals(&with_regex, population, &mut factory_results);
                }
                assert_eq!(factory_results.len(), 12);
                assert_eq!(
                    factory_results,
                    iter::repeat_with(|| Err(CoupledRefusal::BoundaryCoverage))
                        .take(12)
                        .collect::<Vec<_>>()
                );
            }

            fn missing_factory_helper(
                no_regex: &Fixture,
                population: CoupledPopulation,
            ) -> CoupledSearchBounds {
                let mut missing = searches(no_regex, 7, population).unwrap();
                assert_eq!(missing.check_boundary_coverage(&no_regex.recipe), Ok(()));
                assert_eq!(missing.input.factory.programs.len(), 0);
                assert_eq!(missing.input.factory.helpers.len(), 2);
                assert_eq!(
                    missing.input.factory.helpers,
                    vec![
                        helper(
                            &no_regex.recipe,
                            PUBLIC_FACTORY,
                            FACTORY,
                            population.factories
                        ),
                        helper(&no_regex.recipe, FACTORY, INITIALIZER, population.factories),
                    ]
                );
                let removed = missing.input.factory.helpers.remove(1);
                assert_eq!(removed.target, function(&no_regex.recipe, INITIALIZER));
                assert_eq!(missing.input.factory.helpers.len(), 1);
                missing
            }

            fn assert_factory_profiles(
                fixture: &Fixture,
                population: CoupledPopulation,
                counts: [usize; 3],
            ) {
                let mut bounds = searches(fixture, 7, population).unwrap();
                let validation = bounds
                    .validation_boundary_profiles(&fixture.recipe)
                    .unwrap();
                let profiles = bounds.boundary_profiles(&fixture.recipe).unwrap();
                assert_eq!(&profiles[..validation.len()], validation.as_slice());
                let factory = &profiles[validation.len()..];
                assert_eq!(
                    factory,
                    bounds.factory_boundary_profiles(&fixture.recipe).unwrap()
                );
                assert_eq!(factory.len(), counts.iter().sum::<usize>());
                for (owner, count) in [PUBLIC_FACTORY, FACTORY, INITIALIZER]
                    .into_iter()
                    .zip(counts)
                {
                    assert_eq!(
                        factory
                            .iter()
                            .filter(|row| row.source_function == owner)
                            .count(),
                        count
                    );
                }
                let maps = factory
                    .iter()
                    .filter(|row| matches!(&row.role, BoundaryRole::Callback(_, _)))
                    .collect::<Vec<_>>();
                assert_eq!(maps.len(), 1);
                assert_owned_factory_map(fixture, maps[0]);
                for row in factory {
                    if matches!(&row.role, BoundaryRole::Direct(_, _)) {
                        assert_eq!(row.callback_uses, None);
                    }
                }
                assert_eq!(
                    bounds.input.factory.root,
                    function(&fixture.recipe, PUBLIC_FACTORY)
                );
                bounds.input.factory.root = function(&fixture.recipe, PUBLIC_VALIDATION);
                assert_eq!(
                    bounds.factory_boundary_profiles(&fixture.recipe),
                    Err(CoupledRefusal::BoundaryCoverage)
                );
                assert_eq!(
                    bounds.check_boundary_coverage(&fixture.recipe),
                    Err(CoupledRefusal::BoundaryCoverage)
                );
            }

            fn assert_owned_factory_map(fixture: &Fixture, profile: &BoundaryProfile) {
                assert_eq!(
                    profile.role,
                    BoundaryRole::Callback(Primitive::ValueAccess, "Option::map".to_owned())
                );
                assert_eq!(profile.callback_uses, Some(vec![]));
                assert!(profile.arguments.is_empty());
                assert!(profile.string_patterns.is_empty());
                let root = function(&fixture.recipe, PUBLIC_FACTORY);
                let mut found = 0_usize;
                operations::model::walk(&fixture.recipe.functions[&root].body, &mut |op| {
                    if let Kind::Callback {
                        callee,
                        receiver,
                        parameters,
                        ..
                    } = &op.kind
                        && callee == "Option::map"
                    {
                        found = found.checked_add(1).unwrap();
                        assert_eq!(profile.site, op.site);
                        assert_eq!(profile.receiver.as_ref(), Some(receiver));
                        assert_eq!(&profile.parameters, parameters);
                        assert_eq!(profile.result, op.value);
                        assert!(!receiver.borrowed);
                        assert_eq!(parameters.len(), 1);
                        assert!(!parameters[0].borrowed);
                        assert!(!profile.result.borrowed);
                    }
                    Ok(())
                })
                .unwrap();
                assert_eq!(found, 1);
            }

            fn misbound_factory_map(
                no_regex: &Fixture,
                population: CoupledPopulation,
            ) -> CoupledSearchBounds {
                let mut wrong_map = searches(no_regex, 7, population).unwrap();
                assert_eq!(wrong_map.check_boundary_coverage(&no_regex.recipe), Ok(()));
                assert_eq!(
                    wrong_map.input.factory.wrapper_map.site,
                    site(&no_regex.recipe, PUBLIC_FACTORY, |op| {
                        matches!(&op.kind,
                            Kind::Callback { protocol: Primitive::ValueAccess, callee, .. }
                                if callee == "Option::map")
                    })
                );
                let initializer = function(&no_regex.recipe, INITIALIZER);
                assert_ne!(
                    wrong_map.input.factory.wrapper_map.site.function,
                    initializer
                );
                wrong_map.input.factory.wrapper_map.site.function = initializer;
                wrong_map
            }

            fn append_factory_anchor_refusals(
                with_regex: &Fixture,
                population: CoupledPopulation,
                factory_results: &mut Vec<Result<(), CoupledRefusal>>,
            ) {
                // The no-regex control has no constructor/probe rows to corrupt.
                for (ordinal, (field, program)) in
                    [("pattern_0_cache", FIRST), ("pattern_1_cache", SECOND)]
                        .into_iter()
                        .enumerate()
                {
                    for probe in [false, true] {
                        let mut wrong_anchor = searches(with_regex, 7, population).unwrap();
                        assert_eq!(
                            wrong_anchor.check_boundary_coverage(&with_regex.recipe),
                            Ok(())
                        );
                        assert_eq!(wrong_anchor.input.factory.programs.len(), 2);
                        assert_eq!(
                            wrong_anchor.input.factory.programs,
                            program_bounds(&with_regex.recipe, true, population.factories)
                        );
                        let row = &mut wrong_anchor.input.factory.programs[ordinal];
                        assert_eq!(row.field, field);
                        assert_eq!(row.program, program);
                        let anchor = if probe {
                            assert_eq!(
                                row.initializer_probe.function,
                                function(&with_regex.recipe, INITIALIZER)
                            );
                            &mut row.initializer_probe
                        } else {
                            assert_eq!(
                                row.constructor.function,
                                function(&with_regex.recipe, FACTORY)
                            );
                            &mut row.constructor
                        };
                        let validation = function(&with_regex.recipe, PUBLIC_VALIDATION);
                        assert_ne!(anchor.function, validation);
                        anchor.function = validation;
                        factory_results
                            .push(wrong_anchor.check_boundary_coverage(&with_regex.recipe));
                    }
                }
            }

            fn assert_hostname_refusals_and_overflow() {
                let mut hostname = repeated_helper_fixture();
                *function_mut(&mut hostname, "string_leaf").block = syn::parse_quote!({
                    crate::schema::staging::formats::hostname(subject)
                        && crate::schema::staging::formats::hostname(subject)
                });
                *function_mut(&mut hostname, "other_leaf").block =
                    syn::parse_quote!({ crate::schema::staging::formats::hostname(subject) });
                rebuild(&mut hostname);
                let mut hostname_sites = Vec::new();
                for (owner, count) in [(STRING_LEAF, 2), (OTHER, 1)] {
                    let start = hostname_sites.len();
                    operations::model::walk(
                        &hostname.recipe.functions[&function(&hostname.recipe, owner)].body,
                        &mut |op| {
                            if matches!(
                                &op.kind,
                                Kind::Primitive {
                                    lemma: Primitive::HostnameFormat,
                                    callee,
                                    ..
                                } if callee == "crate::schema::staging::formats::hostname"
                            ) {
                                hostname_sites.push(op.site.clone());
                            }
                            Ok(())
                        },
                    )
                    .unwrap();
                    assert_eq!(hostname_sites.len().checked_sub(start).unwrap(), count);
                }
                assert_eq!(hostname_sites.len(), 3);
                let direct_hostname = BoundaryRole::Direct(
                    Primitive::HostnameFormat,
                    "crate::schema::staging::formats::hostname".to_owned(),
                );
                for (validations, total) in [(0, 0), (1, 35)] {
                    let population = CoupledPopulation {
                        factories: 0,
                        validations,
                    };
                    let positive = searches(&hostname, 7, population).unwrap();
                    assert_eq!(positive.check_boundary_coverage(&hostname.recipe), Ok(()));
                    assert_eq!(
                        positive.hostname_populations(&hostname.recipe),
                        Ok((35, total))
                    );
                    assert_hostname_role_refusals(
                        &hostname,
                        &hostname_sites,
                        &direct_hostname,
                        population,
                        total,
                    );
                    assert_hostname_sum_overflow(
                        &hostname,
                        &hostname_sites,
                        &direct_hostname,
                        population,
                    );
                }

                // Per-validation and individual V-scaled rows fit, but the total does not.
                let validations = 0x0800_0000_0000_0000_u64;
                assert_eq!(14_u64.checked_mul(validations), Some(0x7000_0000_0000_0000));
                assert_eq!(7_u64.checked_mul(validations), Some(0x3800_0000_0000_0000));
                assert_eq!(35_u64.checked_mul(validations), None);
                let population = CoupledPopulation {
                    factories: 0,
                    validations,
                };
                input(&hostname, 7, population).unwrap();
                let overflow = searches(&hostname, 7, population).unwrap();
                assert_eq!(overflow.check_boundary_coverage(&hostname.recipe), Ok(()));
                assert_eq!(
                    overflow.hostname_populations(&hostname.recipe),
                    Err(CoupledRefusal::Overflow)
                );
            }

            fn assert_hostname_role_refusals(
                hostname: &Fixture,
                hostname_sites: &[Site],
                direct_hostname: &BoundaryRole,
                population: CoupledPopulation,
                total: u64,
            ) {
                for role in [
                    BoundaryRole::Direct(
                        Primitive::ValueAccess,
                        "crate::schema::staging::formats::hostname".to_owned(),
                    ),
                    BoundaryRole::Direct(
                        Primitive::HostnameFormat,
                        "crate::schema::staging::formats::uuid".to_owned(),
                    ),
                    BoundaryRole::Callback(
                        Primitive::HostnameFormat,
                        "crate::schema::staging::formats::hostname".to_owned(),
                    ),
                    BoundaryRole::Iteration(
                        Primitive::HostnameFormat,
                        "crate::schema::staging::formats::hostname".to_owned(),
                    ),
                ] {
                    let mut changed = searches(hostname, 7, population).unwrap();
                    assert_eq!(
                        changed.hostname_populations(&hostname.recipe),
                        Ok((35, total))
                    );
                    let row = changed
                        .boundary_sites
                        .iter_mut()
                        .find(|row| {
                            row.population.site == hostname_sites[0] && row.role == *direct_hostname
                        })
                        .unwrap();
                    assert_eq!(row.population.per_validation_upper, 14);
                    assert_eq!(row.role, *direct_hostname);
                    row.role = role;
                    assert_eq!(
                        changed.check_boundary_coverage(&hostname.recipe),
                        Err(CoupledRefusal::BoundaryCoverage)
                    );
                    assert_eq!(
                        changed.hostname_populations(&hostname.recipe),
                        Err(CoupledRefusal::BoundaryCoverage)
                    );
                }
            }

            fn assert_hostname_sum_overflow(
                hostname: &Fixture,
                hostname_sites: &[Site],
                direct_hostname: &BoundaryRole,
                population: CoupledPopulation,
            ) {
                let validations = population.validations;
                // Every lexical row and the input sum fit; only the hostname sum overflows.
                let cap = 0x3800_0000_0000_0000_u64;
                assert_eq!(cap.checked_mul(2), Some(0x7000_0000_0000_0000));
                assert_eq!(cap.checked_mul(5), None);
                input(hostname, cap, population).unwrap();
                let overflow = searches(hostname, cap, population).unwrap();
                assert_eq!(overflow.check_boundary_coverage(&hostname.recipe), Ok(()));
                for (site, each) in hostname_sites.iter().zip([
                    0x7000_0000_0000_0000_u64,
                    0x7000_0000_0000_0000,
                    0x3800_0000_0000_0000,
                ]) {
                    let rows = overflow
                        .boundary_sites
                        .iter()
                        .filter(|row| row.population.site == *site && row.role == *direct_hostname)
                        .collect::<Vec<_>>();
                    assert_eq!(rows.len(), 1);
                    assert_eq!(rows[0].population.per_validation_upper, each);
                    assert_eq!(
                        rows[0].population.invocations_upper,
                        each.checked_mul(validations).unwrap()
                    );
                }
                assert_eq!(
                    overflow.hostname_populations(&hostname.recipe),
                    Err(CoupledRefusal::Overflow)
                );
            }
        }

        fn protocol_callback(recipe: &mut Recipe) -> &mut Op {
            let id = function(recipe, STRING_LEAF);
            let Kind::Scope { steps, .. } = &mut recipe.functions.get_mut(&id).unwrap().body.kind
            else {
                panic!("string helper scope");
            };
            assert_eq!(steps.len(), 1);
            assert!(matches!(&steps[0].kind, Kind::Callback { .. }));
            &mut steps[0]
        }

        fn protocol_search(recipe: &mut Recipe) -> &mut Op {
            let Kind::Callback { body, .. } = &mut protocol_callback(recipe).kind else {
                panic!("optional regex callback");
            };
            let Kind::Scope { steps, .. } = &mut body.kind else {
                panic!("regex callback scope");
            };
            let Kind::ShortCircuit(_, values) = &mut steps[0].kind else {
                panic!("sentinel/search conjunction");
            };
            let Kind::Primitive { arguments, .. } = &mut values[1].kind else {
                panic!("search is_some");
            };
            assert_eq!(arguments.len(), 1);
            &mut arguments[0]
        }

        fn assert_search_binding_mutants(fixture: &Fixture, population: CoupledPopulation) {
            for change_input in [false, true] {
                let mut recipe = fixture.recipe.clone();
                let search = protocol_search(&mut recipe);
                let anchor = search.site.clone();
                let Kind::Primitive { arguments, .. } = &mut search.kind else {
                    panic!("regex search primitive");
                };
                assert_eq!(arguments.len(), 3);
                let index = if change_input { 2 } else { 1 };
                let Kind::Evaluate(Action::Borrow { .. }, values) = &mut arguments[index].kind
                else {
                    panic!("borrowed search operand");
                };
                if change_input {
                    let Kind::Primitive {
                        arguments: input_arguments,
                        ..
                    } = &mut values[0].kind
                    else {
                        panic!("earliest input");
                    };
                    assert!(matches!(
                        &input_arguments[1].kind,
                        Kind::Value(super::super::Atom::Bool(true))
                    ));
                    input_arguments[1].kind = Kind::Value(super::super::Atom::Bool(false));
                } else {
                    let Kind::Evaluate(Action::Field(field), _) = &mut values[0].kind else {
                        panic!("search cache field");
                    };
                    assert_eq!(field.as_str(), "pattern_0_cache");
                    *field = "pattern_1_cache".to_owned();
                }
                assert_eq!(
                    coupled_input_bounds(&recipe, &fixture.graph, OWNER, MARKER, 11, population),
                    Err(CoupledRefusal::CallBinding(anchor))
                );
            }
        }

        #[test]
        fn emitted_protocol_bindings_refuse_at_zero_validations() {
            let fixture = protocol_fixture(true);
            for validations in [0, 1] {
                let population = CoupledPopulation {
                    factories: 3,
                    validations,
                };
                input(&fixture, 11, population).unwrap();
                assert_scalar_cast_binding(&fixture, population);
                assert_search_binding_mutants(&fixture, population);
                let mut formal = fixture.recipe.clone();
                let target = function(&formal, STRING_LEAF);
                let anchor = super::site(
                    &formal,
                    ENTRY,
                    |op| matches!(&op.kind, Kind::Call { target: id, .. } if *id == target),
                );
                let parameter = &mut formal.functions.get_mut(&target).unwrap().parameters[0];
                assert!(matches!(
                    &parameter.origin,
                    Origin::Parameter { ordinal: 0, .. }
                ));
                parameter.origin = Origin::Parameter {
                    function: target,
                    ordinal: 7,
                };
                assert_eq!(
                    coupled_input_bounds(&formal, &fixture.graph, OWNER, MARKER, 11, population),
                    Err(CoupledRefusal::CallBinding(anchor))
                );
                let mut callback = fixture.recipe.clone();
                let op = protocol_callback(&mut callback);
                let callback_site = op.site.clone();
                let Kind::Callback { parameters, .. } = &mut op.kind else {
                    panic!("optional regex callback parameters");
                };
                assert!(parameters[0].declaration.is_some());
                parameters[0].declaration = None;
                assert_eq!(
                    coupled_input_bounds(&callback, &fixture.graph, OWNER, MARKER, 11, population),
                    Err(CoupledRefusal::CallBinding(callback_site))
                );
                let mut labelled = fixture.recipe.clone();
                let mut anchors = Vec::new();
                operations::model::walk(
                    &labelled.functions[&function(&labelled, ENTRY)].body,
                    &mut |candidate| {
                        if matches!(
                            &candidate.kind,
                            Kind::Exit(operations::model::Exit::Break(_), _)
                        ) {
                            anchors.push(candidate.site.clone());
                        }
                        Ok(())
                    },
                )
                .unwrap();
                assert_eq!(anchors.len(), 2);
                let Kind::Scope { label, .. } = &mut object_scope(&mut labelled).kind else {
                    panic!("labelled pass scope");
                };
                assert_eq!(label.as_deref(), Some("pass"));
                *label = Some("wrong".to_owned());
                assert_eq!(
                    coupled_input_bounds(&labelled, &fixture.graph, OWNER, MARKER, 11, population),
                    Err(CoupledRefusal::SourceRefusal {
                        function: Some(ENTRY.to_owned()),
                        site: anchors[0].clone(),
                        cause: operations::Refusal::UnsupportedSource,
                    })
                );
            }
        }

        fn assert_scalar_cast_binding(fixture: &Fixture, population: CoupledPopulation) {
            let mut recipe = fixture.recipe.clone();
            let Kind::Scope { steps, .. } = &mut object_scope(&mut recipe).kind else {
                panic!("count-check scope");
            };
            let Kind::Choice { selector, .. } = &mut steps[0].kind else {
                panic!("count comparison guard");
            };
            let Kind::ScalarTest(_, operands) = &mut selector.kind else {
                panic!("count comparison");
            };
            let cast = &mut operands[0];
            let anchor = cast.site.clone();
            let Kind::Evaluate(Action::CastScalar, cast_operands) = &mut cast.kind else {
                panic!("count cast");
            };
            assert_eq!(cast_operands.len(), 1);
            assert_eq!(
                cast_operands[0].site,
                super::super::coupled_child(&anchor, 0)
            );
            cast_operands[0].site.lexical.push(99);
            assert_eq!(
                coupled_input_bounds(&recipe, &fixture.graph, OWNER, MARKER, 11, population),
                Err(CoupledRefusal::SourceRefusal {
                    function: Some(ENTRY.to_owned()),
                    site: anchor,
                    cause: operations::Refusal::UnsupportedSource,
                })
            );
        }

        fn object_scope(recipe: &mut Recipe) -> &mut Op {
            let entry = function(recipe, ENTRY);
            let Kind::Scope { steps, .. } =
                &mut recipe.functions.get_mut(&entry).unwrap().body.kind
            else {
                panic!("entry scope");
            };
            let Kind::Choice { arms, .. } = &mut steps[1].kind else {
                panic!("input Object match");
            };
            &mut arms[0].body
        }

        fn property_branch(recipe: &mut Recipe) -> &mut Op {
            let Kind::Scope {
                steps: object_steps,
                ..
            } = &mut object_scope(recipe).kind
            else {
                panic!("object scope");
            };
            let Kind::Bind { value, .. } = &mut object_steps[1].kind else {
                panic!("object pass binding");
            };
            let Kind::Iterate { body, .. } = &mut value.kind else {
                panic!("object entry all");
            };
            let Kind::Scope {
                steps: callback_steps,
                ..
            } = &mut body.kind
            else {
                panic!("member callback scope");
            };
            let Kind::Choice { arms, .. } = &mut callback_steps[1].kind else {
                panic!("literal property match");
            };
            &mut arms[0].body
        }

        fn first_leaf_call(recipe: &mut Recipe) -> &mut Op {
            let Kind::Scope { steps, .. } = &mut property_branch(recipe).kind else {
                panic!("property branch scope");
            };
            let Kind::Choice { selector, .. } = &mut steps[0].kind else {
                panic!("leaf result guard");
            };
            let Kind::Evaluate(Action::Not, values) = &mut selector.kind else {
                panic!("negated leaf result");
            };
            &mut values[0]
        }

        #[derive(Clone, Copy)]
        enum LocalDrift {
            Declaration,
            Assignment,
            Actual,
            Formal,
        }

        fn local_mutant(fixture: &Fixture, drift: LocalDrift) -> (Recipe, CoupledRefusal) {
            let mut recipe = fixture.recipe.clone();
            let refusal = match drift {
                LocalDrift::Declaration => {
                    let scope = object_scope(&mut recipe);
                    let anchor = scope.site.clone();
                    let Kind::Scope { steps, locals, .. } = &mut scope.kind else {
                        panic!("object locals");
                    };
                    let Kind::Bind { bindings, .. } = &steps[0].kind else {
                        panic!("required flag declaration");
                    };
                    assert_eq!(locals[0], bindings[0]);
                    assert_eq!(locals[0].declaration.as_ref(), Some(&steps[0].site));
                    locals[0].declaration = None;
                    CoupledRefusal::LocalBinding(anchor)
                }
                LocalDrift::Assignment => {
                    let Kind::Scope { steps, .. } = &mut property_branch(&mut recipe).kind else {
                        panic!("property assignment scope");
                    };
                    let assignment = &mut steps[1];
                    let Kind::Evaluate(Action::Assign(target), values) = &mut assignment.kind
                    else {
                        panic!("required flag assignment");
                    };
                    assert_eq!(target.place, "__req_0");
                    assert_eq!(*target, values[0].value);
                    target.place = "covered".to_owned();
                    CoupledRefusal::LocalBinding(assignment.site.clone())
                }
                LocalDrift::Actual => {
                    let call = first_leaf_call(&mut recipe);
                    let Kind::Call {
                        arguments,
                        evaluation,
                        ..
                    } = &mut call.kind
                    else {
                        panic!("leaf call");
                    };
                    assert_eq!(arguments[0], evaluation[0].value);
                    assert!(arguments[0].declaration.is_some());
                    arguments[0].declaration = None;
                    CoupledRefusal::CallBinding(call.site.clone())
                }
                LocalDrift::Formal => {
                    let site = first_leaf_call(&mut recipe).site.clone();
                    let leaf = function(&recipe, LEAF);
                    let formal = &mut recipe.functions.get_mut(&leaf).unwrap().parameters[1];
                    assert_eq!(
                        formal.origin,
                        Origin::Parameter {
                            function: leaf,
                            ordinal: 1
                        }
                    );
                    formal.origin = Origin::Parameter {
                        function: leaf,
                        ordinal: 0,
                    };
                    CoupledRefusal::CallBinding(site)
                }
            };
            (recipe, refusal)
        }

        #[test]
        fn coupled_input_keeps_factory_and_validation_populations_separate() {
            let population = CoupledPopulation {
                factories: 3,
                validations: 2,
            };
            for (two, readiness) in [(false, 0), (true, 6)] {
                let fixture = factory_fixture(two);
                assert_eq!(
                    input(&fixture, 7, population),
                    Ok(expected_input(
                        &fixture,
                        two,
                        false,
                        7,
                        population,
                        (5, readiness)
                    ))
                );
                let seven = input(&fixture, 7, population).unwrap();
                let eleven = input(&fixture, 11, population).unwrap();
                assert_eq!(seven.factory, eleven.factory);
                assert_eq!(seven.roots, fixture.recipe.roots);
                assert_eq!(seven.initialization, fixture.recipe.initialization);
                let projection = seven.input_partition.as_ref().unwrap();
                assert_eq!(
                    projection.roots,
                    [function(&fixture.recipe, PUBLIC_VALIDATION)]
                );
                assert_eq!(projection.attempts, 2);
                assert_eq!(
                    projection
                        .helper_calls
                        .iter()
                        .map(|row| row.per_attempt)
                        .collect::<Vec<_>>(),
                    [
                        SourceBoundCoeff {
                            constant: 1,
                            nodes: 0
                        },
                        SourceBoundCoeff {
                            constant: 1,
                            nodes: 0
                        },
                        SourceBoundCoeff {
                            constant: 0,
                            nodes: 1
                        },
                    ]
                );
                let measured = measure_schema_input(
                    &json!([true, true, true]),
                    SchemaInputLimits {
                        serialized_bytes: 0x0001_0000,
                        nodes: 7,
                        depth: 32,
                    },
                )
                .unwrap();
                assert_eq!(measured.nodes, 4);
                // Three callback/leaf executions witness, but do not define, the J upper.
                assert_eq!(
                    (
                        projection.cap.nodes,
                        eleven.input_partition.unwrap().cap.nodes
                    ),
                    (7, 11)
                );
                let no_validation = CoupledPopulation {
                    factories: 3,
                    validations: 0,
                };
                let zero = input(&fixture, 7, no_validation).unwrap();
                assert_eq!(zero.factory, seven.factory);
                assert_eq!(zero.root_entries_upper, 3);
                assert_eq!(zero.input_partition.unwrap().attempts, 0);
                let no_factory = CoupledPopulation {
                    factories: 0,
                    validations: 2,
                };
                let validation_only = input(&fixture, 7, no_factory).unwrap();
                assert_eq!(validation_only.factory.entries_upper, 0);
                assert_eq!(
                    validation_only.input_partition.as_ref(),
                    seven.input_partition.as_ref()
                );
                assert_eq!(validation_only.required, seven.required);
            }
        }

        #[test]
        fn object_pass_locals_require_exact_source_bindings() {
            let fixture = local_fixture();
            let population = CoupledPopulation {
                factories: 3,
                validations: 2,
            };
            assert_eq!(
                input(&fixture, 7, population),
                Ok(expected_input(&fixture, true, true, 7, population, (5, 6)))
            );
            let value = json!({"a": true, "b": true, "c": true});
            let measured = measure_schema_input(
                &value,
                SchemaInputLimits {
                    serialized_bytes: 0x0001_0000,
                    nodes: 11,
                    depth: 32,
                },
            )
            .unwrap();
            assert_eq!((measured.nodes, value.as_object().unwrap().len()), (7, 3));
            // Full-success witness: one named-property leaf, two fallback leaves,
            // three callbacks. Separate lexical sites retain separate J ceilings.
            assert_eq!(
                value
                    .as_object()
                    .unwrap()
                    .keys()
                    .filter(|key| key.as_str() == "a")
                    .count(),
                1
            );
            assert_eq!(
                value
                    .as_object()
                    .unwrap()
                    .keys()
                    .filter(|key| key.as_str() != "a")
                    .count(),
                2
            );
            for validations in [0, 1] {
                let entries = CoupledPopulation {
                    factories: 3,
                    validations,
                };
                assert_eq!(
                    input(&fixture, 11, entries),
                    Ok(expected_input(
                        &fixture,
                        true,
                        true,
                        11,
                        entries,
                        (3_u64.checked_add(validations).unwrap(), 6)
                    ))
                );
                for drift in [
                    LocalDrift::Declaration,
                    LocalDrift::Assignment,
                    LocalDrift::Actual,
                    LocalDrift::Formal,
                ] {
                    let (changed, refusal) = local_mutant(&fixture, drift);
                    coupled_factory_bounds(&changed, &fixture.graph, OWNER, MARKER, 11, entries)
                        .unwrap();
                    assert_eq!(
                        coupled_input_bounds(&changed, &fixture.graph, OWNER, MARKER, 11, entries),
                        Err(refusal)
                    );
                }
            }
            search_tests::assert_shared_site_boundary_roles(&fixture);
        }

        fn assert_input_source_mutants(fixture: &Fixture, population: CoupledPopulation) {
            let mut missing = fixture.recipe.clone();
            let validation = function(&missing, PUBLIC_VALIDATION);
            let position = missing
                .roots
                .iter()
                .position(|root| *root == validation)
                .unwrap();
            assert_eq!(missing.roots.remove(position), validation);
            assert_eq!(
                coupled_input_bounds(&missing, &fixture.graph, OWNER, MARKER, 7, population),
                Err(CoupledRefusal::RootBinding)
            );
            let mut initialization = fixture.recipe.clone();
            assert_eq!(
                initialization.initialization.remove(INITIALIZER),
                Some(programs(true))
            );
            assert_eq!(
                coupled_input_bounds(
                    &initialization,
                    &fixture.graph,
                    OWNER,
                    MARKER,
                    7,
                    population
                ),
                Err(CoupledRefusal::Initialization)
            );
            let mut unknown = fixture.recipe.clone();
            let leaf = function(&unknown, LEAF);
            let Kind::Scope { steps, .. } =
                &mut unknown.functions.get_mut(&leaf).unwrap().body.kind
            else {
                panic!("leaf scope");
            };
            let probe = &mut steps[0];
            let anchor = probe.site.clone();
            let mut unresolved = probe.clone();
            unresolved.kind = Kind::Call {
                target: usize::MAX,
                arguments: vec![],
                evaluation: vec![],
            };
            let Kind::Primitive { source_calls, .. } = &mut probe.kind else {
                panic!("leaf value access");
            };
            assert!(source_calls.is_empty());
            source_calls.push(unresolved);
            assert_eq!(
                coupled_input_bounds(&unknown, &fixture.graph, OWNER, MARKER, 7, population),
                Err(CoupledRefusal::SourceCalls(anchor))
            );
            let mut graph = fixture.graph.clone();
            assert_eq!(
                graph["auxiliary"]["roots"][0]["details"]["cache"],
                "CoupledSearchCache"
            );
            graph["auxiliary"]["roots"][0]["details"]["cache"] = json!("OtherSearchCache");
            assert_eq!(
                coupled_input_bounds(&fixture.recipe, &graph, OWNER, MARKER, 7, population),
                Err(CoupledRefusal::OwnerBinding)
            );
        }

        #[test]
        fn coupled_input_source_checks_and_overflow_survive_zero_validations() {
            let fixture = factory_fixture(true);
            let zero = CoupledPopulation {
                factories: 0,
                validations: 0,
            };
            assert_eq!(
                input(&fixture, 7, zero),
                Ok(expected_input(&fixture, true, false, 7, zero, (0, 0)))
            );
            let bounds = input(&fixture, 7, zero).unwrap();
            assert_eq!(bounds.factory.programs.len(), 2);
            assert_eq!(
                bounds.input_partition.as_ref().unwrap().helper_calls.len(),
                3
            );
            assert_eq!(
                bounds
                    .input_partition
                    .as_ref()
                    .unwrap()
                    .required_sources
                    .len(),
                5
            );
            for validations in [0, 1] {
                assert_input_source_mutants(
                    &fixture,
                    CoupledPopulation {
                        factories: 0,
                        validations,
                    },
                );
            }
            // Per-invocation affine arithmetic is checked before multiplying
            // by zero. Factory arithmetic alone accepts this independent cap.
            coupled_factory_bounds(
                &fixture.recipe,
                &fixture.graph,
                OWNER,
                MARKER,
                u64::MAX,
                zero,
            )
            .unwrap();
            assert_eq!(u64::MAX.checked_add(1), None);
            assert_eq!(
                input(&fixture, u64::MAX, zero),
                Err(CoupledRefusal::Overflow)
            );
            assert_eq!(input(&fixture, 0, zero), Err(CoupledRefusal::Overflow));
            assert_eq!(
                input(
                    &fixture,
                    7,
                    CoupledPopulation {
                        factories: u64::MAX,
                        validations: 0
                    }
                ),
                Err(CoupledRefusal::Overflow)
            );
            // No required source or ordinary-work/cleanup duty disappears at V=0.
            assert_eq!(bounds.required, super::duties());
            assert_eq!(bounds.initialization, fixture.recipe.initialization);
            assert_eq!(bounds.roots, fixture.recipe.roots);
            assert_eq!(
                function(&fixture.recipe, FACTORY),
                bounds.factory.helpers[0].target
            );
        }
    }
}
