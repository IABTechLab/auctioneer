//! Caller-cap expressions and scope duties, never source authority.
//!
//! The fixed workspace bytes below are DATA. The existing context recipe check
//! remains conditional data validation, not a sealed caller or artifact join.
//! Resource/policy fields are symbolic operands, not installed numerical facts.
//! Successful core preparation is the entry premise; arbitrary low-level owned
//! preparation and cleanup before that entry are not covered. Panic mode,
//! ordinary cleanup costs and compiled-artifact correspondence stay missing.
//! The byte join reuses the context/source-window owners, not the
//! independent test-side source assertions as its implementation.

mod imp_preservation;
pub(in crate::schema_validation) use imp_preservation::CallerImpPreservation;

use super::{ContextSources, SourceRole};
use crate::schema_build::application::CapturedSeed;
use crate::schema_residency::descriptor::ValidationView;
use crate::schema_validation::handoff::SourceInputs;
use crate::schema_validation::operations::source_syntax::{
    Ast, OriginalCall, literal_doc, original_calls, parse_file, tokens, without_docs,
};
use quote::{ToTokens, quote};
use serde_json::Value;
use std::collections::BTreeMap;
use std::mem;
use syn::ext::IdentExt as _;
use syn::visit_mut::{self, VisitMut as _};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum CallerUnit {
    CorePrepare,
    CoreServices,
    CoreOperation,
    PolicyHost,
    PolicyResolve,
    NormalizedPrepare,
    ImplicitFill,
    ExchangeContext,
    RuntimeBudget,
    CoreAuctionRoot,
    CoreConfigRoot,
    OpenRtbRoot,
    RuntimeRoot,
    ExchangeRoot,
    BidderTypes,
    BidderRoot,
    PrivacyProjection,
    ScrubClassified,
    ScrubFields,
    ScrubRoot,
    ScrubLimits,
    ExchangeModules,
    ExchangeGeneral,
    ExchangeGeneralExecution,
    ExchangeGeneralBlocking,
    ExchangeGeneralInstances,
    ExchangeGeneralView,
    ExchangeGeneralRoot,
    ExchangeGeneralImpression,
    ExchangeGeneralSelection,
    ExchangeEnrichment,
    ExchangeEnrichmentExecution,
    ExchangeEnrichmentContextual,
    ExchangeModuleTiming,
    ExchangePlan,
    ProviderGeneral,
    ProviderGeneralPlan,
    ProviderGeneralContract,
    ProviderGeneralMembership,
    ProviderEnrichment,
    ProviderEnrichmentContract,
    ProviderModuleResources,
    ProviderModuleApplicability,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CallerSupportIdentity {
    pub unit: CallerUnit,
    pub path: &'static str,
    pub sha256: String,
}

fn imp_support_unit(unit: CallerUnit) -> bool {
    matches!(
        unit,
        CallerUnit::PrivacyProjection
            | CallerUnit::ScrubClassified
            | CallerUnit::ScrubFields
            | CallerUnit::ScrubRoot
            | CallerUnit::ScrubLimits
    )
}

fn module_support_unit(unit: CallerUnit) -> bool {
    matches!(
        unit,
        CallerUnit::ExchangeModules
            | CallerUnit::ExchangeGeneral
            | CallerUnit::ExchangeGeneralExecution
            | CallerUnit::ExchangeGeneralBlocking
            | CallerUnit::ExchangeGeneralInstances
            | CallerUnit::ExchangeGeneralView
            | CallerUnit::ExchangeGeneralRoot
            | CallerUnit::ExchangeGeneralImpression
            | CallerUnit::ExchangeGeneralSelection
            | CallerUnit::ExchangeEnrichment
            | CallerUnit::ExchangeEnrichmentExecution
            | CallerUnit::ExchangeEnrichmentContextual
            | CallerUnit::ExchangeModuleTiming
            | CallerUnit::ExchangePlan
            | CallerUnit::ProviderGeneral
            | CallerUnit::ProviderGeneralPlan
            | CallerUnit::ProviderGeneralContract
            | CallerUnit::ProviderGeneralMembership
            | CallerUnit::ProviderEnrichment
            | CallerUnit::ProviderEnrichmentContract
            | CallerUnit::ProviderModuleResources
            | CallerUnit::ProviderModuleApplicability
    )
}

struct BorrowedCallerSource<'a> {
    unit: CallerUnit,
    path: &'static str,
    bytes: &'a [u8],
    sha256: &'a str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Owner {
    Caller(CallerUnit),
    Context(super::SourceRole),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct SourceAnchor {
    owner: Owner,
    item: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum CapField {
    ResourceImpressions,
    RequestedHostBidders,
    FundedBidders,
    CoreInputNodes,
    HostParsedNodes,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum CapExpression {
    Field(CapField),
    Literal { source: SourceAnchor, value: u64 },
    Min(Box<Self>, Box<Self>),
    Max(Box<Self>, Box<Self>),
    Add(Box<Self>, Box<Self>),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ScopeGuard {
    DeadlineBeforeScope,
    RegistryBeforeSchema,
    ConfigurationBeforeSchema,
    OptionalSchemaBypass,
    FundingAndProjectionBeforeRetain,
    WholeScopedRequestBeforeScrub,
    RetainedNonemptyResult,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct GuardSource {
    guard: ScopeGuard,
    source: SourceAnchor,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CleanupDuty {
    RejectedImpression,
    RetainErrorAndUnwind,
    ScopedRequestRelease,
    PartialMaterialization,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum BorrowDuty {
    UnchangedBidderParametersFromScopedEnsure,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CallerStackSite {
    source: SourceAnchor,
    expression: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum CallerStackFrame {
    Own(SourceAnchor),
    Callback(CallerStackSite),
    WholeOperation {
        site: CallerStackSite,
        phase: &'static str,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum CallerStackExit {
    Normal,
    ReturnedError,
    Unwind,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CallerStackPath {
    phase: &'static str,
    at: CallerStackSite,
    active: Vec<CallerStackFrame>,
}

// Each dependency/cleanup requirement is a whole-operation #72-#75 target
// obligation. These records neither price internals nor establish last release.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CallerStackRequirement {
    site: CallerStackSite,
    phase: &'static str,
    operation: &'static str,
    exits: Vec<CallerStackExit>,
    target_bytes: Option<u64>,
    // Artifact/compiler/target/profile/features/ABI/panic correspondence.
    target_binding: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CallerStackContract {
    entry: CallerStackSite,
    expiry_closure: CallerStackSite,
    expiry_clock_call: CallerStackSite,
    own_frames: Vec<(CallerStackFrame, Option<u64>)>,
    paths: Vec<CallerStackPath>,
    // Completed evaluations, not simultaneous frames.
    before: Vec<(CallerStackSite, CallerStackSite)>,
    returns: Vec<(CallerStackSite, String)>,
    requirements: Vec<CallerStackRequirement>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum CallerStackRefusal {
    NotDerived,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CallerContract {
    original_impressions_upper: CapExpression,
    effective_bidder_cap: CapExpression,
    scoped_nodes_upper: CapExpression,
    required_borrow: BorrowDuty,
    parameter_borrow_preserved: Option<bool>,
    source_chain: Vec<SourceAnchor>,
    schema_stack: Result<CallerStackContract, CallerStackRefusal>,
    scope_guards: Vec<GuardSource>,
    cleanup_duties: Vec<CleanupDuty>,
    unresolved_helpers: Vec<&'static str>,
    panic_unwinds: Option<bool>,
    cleanup_work: Option<u64>,
    tree_navigation_work: Option<u64>,
    compiled_artifact_binding: Option<String>,
}

impl SourceAnchor {
    pub(in crate::schema_validation) fn function_identity(self) -> String {
        format!("{:?}::{}", self.owner, self.item)
    }
    pub(in crate::schema_validation) fn json_field_view() -> Self {
        context_anchor(SourceRole::JsonField, "JsonField::as_ref")
    }
    pub(in crate::schema_validation) fn context_source(self) -> Option<(SourceRole, &'static str)> {
        match self.owner {
            Owner::Context(role) => Some((role, self.item)),
            Owner::Caller(_) => None,
        }
    }
}

impl CallerStackSite {
    pub(in crate::schema_validation) fn source(&self) -> SourceAnchor {
        self.source
    }
    pub(in crate::schema_validation) fn expression(&self) -> &str {
        &self.expression
    }
}

impl CallerStackFrame {
    pub(in crate::schema_validation) fn kind(&self) -> &'static str {
        match self {
            Self::Own(_) => "own_function",
            Self::Callback(_) => "own_callback",
            Self::WholeOperation { .. } => "whole_operation",
        }
    }

    pub(in crate::schema_validation) fn source(&self) -> SourceAnchor {
        match self {
            Self::Own(source) => *source,
            Self::Callback(site) | Self::WholeOperation { site, .. } => site.source,
        }
    }

    pub(in crate::schema_validation) fn expression(&self) -> Option<&str> {
        match self {
            Self::Own(_) => None,
            Self::Callback(site) | Self::WholeOperation { site, .. } => Some(&site.expression),
        }
    }

    pub(in crate::schema_validation) fn phase(&self) -> Option<&'static str> {
        match self {
            Self::WholeOperation { phase, .. } => Some(*phase),
            Self::Own(_) | Self::Callback(_) => None,
        }
    }
}

impl CallerStackExit {
    pub(in crate::schema_validation) fn as_str(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::ReturnedError => "returned_error",
            Self::Unwind => "unwind",
        }
    }
}

impl CallerStackPath {
    pub(in crate::schema_validation) fn phase(&self) -> &'static str {
        self.phase
    }
    pub(in crate::schema_validation) fn at(&self) -> &CallerStackSite {
        &self.at
    }
    pub(in crate::schema_validation) fn active(&self) -> &[CallerStackFrame] {
        &self.active
    }
}

impl CallerStackRequirement {
    pub(in crate::schema_validation) fn site(&self) -> &CallerStackSite {
        &self.site
    }
    pub(in crate::schema_validation) fn phase(&self) -> &'static str {
        self.phase
    }
    pub(in crate::schema_validation) fn operation(&self) -> &'static str {
        self.operation
    }
    pub(in crate::schema_validation) fn exits(&self) -> &[CallerStackExit] {
        &self.exits
    }
    pub(in crate::schema_validation) fn target_bytes(&self) -> Option<u64> {
        self.target_bytes
    }
    pub(in crate::schema_validation) fn target_binding(&self) -> Option<&str> {
        self.target_binding.as_deref()
    }
}

// Borrow the original checked DATA; do not reopen or reconstruct its sources.
impl CallerStackContract {
    pub(in crate::schema_validation) fn entry(&self) -> &CallerStackSite {
        &self.entry
    }
    pub(in crate::schema_validation) fn expiry_closure(&self) -> &CallerStackSite {
        &self.expiry_closure
    }
    pub(in crate::schema_validation) fn expiry_clock_call(&self) -> &CallerStackSite {
        &self.expiry_clock_call
    }
    pub(in crate::schema_validation) fn own_frames(&self) -> &[(CallerStackFrame, Option<u64>)] {
        &self.own_frames
    }
    pub(in crate::schema_validation) fn paths(&self) -> &[CallerStackPath] {
        &self.paths
    }
    pub(in crate::schema_validation) fn before(&self) -> &[(CallerStackSite, CallerStackSite)] {
        &self.before
    }
    pub(in crate::schema_validation) fn returns(&self) -> &[(CallerStackSite, String)] {
        &self.returns
    }
    pub(in crate::schema_validation) fn requirements(&self) -> &[CallerStackRequirement] {
        &self.requirements
    }
}

impl CallerContract {
    pub(in crate::schema_validation) fn source_stack_projection(
        &self,
    ) -> Result<&CallerStackContract, CallerStackRefusal> {
        self.schema_stack.as_ref().map_err(|error| *error)
    }

    pub(in crate::schema_validation) fn schema_stack_data(
        &self,
    ) -> &Result<CallerStackContract, CallerStackRefusal> {
        &self.schema_stack
    }
}

pub(in crate::schema_validation) struct CallerInspection {
    pub functions: BTreeMap<String, Vec<super::operations::source_syntax::OriginalCall>>,
    pub contract: Result<CallerContract, Refusal>,
    pub signatures: Vec<CheckedCallerSignature>,
    pub ast: CallerAst,
    pub storage_source: Result<CallerStorageSource, CallerStorageRefusal>,
}

pub(in crate::schema_validation) struct CallerAst {
    sources: ParsedSources,
    matched: Vec<Matched>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum CallerStorageRefusal {
    CallerRecipe,
    StandardVectorBinding,
    ReportingMapType,
    OwnershipSite,
    MessageLiteral,
    KeyByteSource,
    PopulationSource,
    CapCorrespondence,
}

/// Original population recipes and their exact actual caller operands.
/// No numeric cap is substituted for an input/profile field.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CallerPopulationLineage {
    run_prefix: Ast<syn::Block>,
    bodies: Vec<(SourceAnchor, Ast<syn::Block>)>,
    impressions: CapExpression,
    bidders: CapExpression,
    scoped_nodes: CapExpression,
    borrow: BorrowDuty,
}

impl CallerPopulationLineage {
    pub(in crate::schema_validation) fn run_prefix(&self) -> &Ast<syn::Block> {
        &self.run_prefix
    }
    pub(in crate::schema_validation) fn bodies(&self) -> &[(SourceAnchor, Ast<syn::Block>)] {
        &self.bodies
    }
    pub(in crate::schema_validation) fn impressions(&self) -> &CapExpression {
        &self.impressions
    }
    pub(in crate::schema_validation) fn bidders(&self) -> &CapExpression {
        &self.bidders
    }
    pub(in crate::schema_validation) fn scoped_nodes(&self) -> &CapExpression {
        &self.scoped_nodes
    }
    pub(in crate::schema_validation) fn borrow(&self) -> BorrowDuty {
        self.borrow
    }
}

/// Private construction ties the population/storage operands to this actual
/// retained caller, not a supplied cap tuple or a cleared requirement flag.
pub(in crate::schema_validation) struct CallerCoverageInputs<'a> {
    caller: &'a CallerInspection,
    storage: &'a CallerStorageSource,
    lineage: CallerPopulationLineage,
    imp_preservation: CallerImpPreservation,
}

impl CallerCoverageInputs<'_> {
    pub(in crate::schema_validation) fn caller(&self) -> &CallerInspection {
        self.caller
    }
    pub(in crate::schema_validation) fn storage(&self) -> &CallerStorageSource {
        self.storage
    }
    pub(in crate::schema_validation) fn lineage(&self) -> &CallerPopulationLineage {
        &self.lineage
    }
    pub(in crate::schema_validation) fn imp_preservation(&self) -> &CallerImpPreservation {
        &self.imp_preservation
    }
}

/// Byte provenance for the full prepared root, independently of schema B/J.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum CallerKeyByteSource {
    FundedInput(CallerStackSite),
    FullInputLimit(CallerStackSite),
    NormalizedRootAllowance(CallerStackSite),
    PreparedConstruction(CallerStackSite),
    InstalledLimit(CallerStackSite),
    PreparedRootBorrow(CallerStackSite),
    PreparedRootEnsure(CallerStackSite),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CallerKeyBytes {
    root_limit: CallerStackSite,
    admission_cap: CallerStackSite,
    json_admission: Ast<syn::Block>,
    typed_admission: Ast<syn::Block>,
    sources: Vec<CallerKeyByteSource>,
}

impl CallerKeyBytes {
    pub(in crate::schema_validation) fn root_limit(&self) -> &CallerStackSite {
        &self.root_limit
    }
    pub(in crate::schema_validation) fn admission_cap(&self) -> &CallerStackSite {
        &self.admission_cap
    }
    pub(in crate::schema_validation) fn json_admission(&self) -> &Ast<syn::Block> {
        &self.json_admission
    }
    pub(in crate::schema_validation) fn typed_admission(&self) -> &Ast<syn::Block> {
        &self.typed_admission
    }
    pub(in crate::schema_validation) fn sources(&self) -> &[CallerKeyByteSource] {
        &self.sources
    }
}

/// Original expression sites, not release claims inferred from their labels.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum SourceLifeRule {
    VacantReportingEntry {
        clone: CallerStackSite,
        entry: CallerStackSite,
        default: CallerStackSite,
        fresh_map: CallerStackSite,
    },
    ErrorTransfer {
        message: CallerStackSite,
        constructor: CallerStackSite,
        push: CallerStackSite,
    },
    RetainDriver {
        call: CallerStackSite,
        rejected: CallerStackSite,
        cleanup_path: CallerStackPath,
    },
    RequestBorrow {
        call: CallerStackSite,
        returned: Vec<CallerStackSite>,
    },
    ScopedRequestOwner {
        materialized: CallerStackSite,
        borrow_loop: CallerStackSite,
    },
    NativeExpiryBorrow {
        closure: CallerStackSite,
        clock: CallerStackSite,
        captures: Vec<(&'static str, Ast<syn::Type>)>,
    },
    ReportingHandoff {
        fold: CallerStackSite,
        bundles: CallerStackSite,
    },
}

/// Schema-only allocation provenance, before any type/layout/dependency join.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CallerStorageSource {
    rules: Vec<SourceLifeRule>,
    fixed_messages: Vec<(String, u64)>,
    key_bytes: CallerKeyBytes,
    impressions: CapExpression,
    bidders: CapExpression,
    scoped_nodes: CapExpression,
    request_limits: Vec<SourceAnchor>,
}

impl CallerStorageSource {
    pub(in crate::schema_validation) fn rules(&self) -> &[SourceLifeRule] {
        &self.rules
    }

    pub(in crate::schema_validation) fn fixed_messages(&self) -> &[(String, u64)] {
        &self.fixed_messages
    }

    pub(in crate::schema_validation) fn key_bytes(&self) -> &CallerKeyBytes {
        &self.key_bytes
    }

    pub(in crate::schema_validation) fn impressions(&self) -> &CapExpression {
        &self.impressions
    }

    pub(in crate::schema_validation) fn bidders(&self) -> &CapExpression {
        &self.bidders
    }

    pub(in crate::schema_validation) fn scoped_nodes(&self) -> &CapExpression {
        &self.scoped_nodes
    }

    pub(in crate::schema_validation) fn request_limits(&self) -> &[SourceAnchor] {
        &self.request_limits
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum CallerTypeBindingGap {
    NotProjected,
    ImportBinding {
        source: SourceRole,
        local: &'static str,
    },
}

/// Original validated signature plus finite import-binding evidence.
/// Canonical imports are not graph-root, ownership or final-release joins.
pub(in crate::schema_validation) struct CheckedCallerSignature {
    source: SourceAnchor,
    signature: syn::Signature,
    nominal_imports: BTreeMap<&'static str, Result<&'static str, CallerTypeBindingGap>>,
    type_walk: Result<(), CallerTypeBindingGap>,
}

impl CheckedCallerSignature {
    pub(in crate::schema_validation) fn source(&self) -> SourceAnchor {
        self.source
    }

    pub(in crate::schema_validation) fn signature(&self) -> &syn::Signature {
        &self.signature
    }

    pub(in crate::schema_validation) fn canonical_import(
        &self,
        local: &str,
    ) -> Result<&'static str, CallerTypeBindingGap> {
        self.type_walk?;
        self.nominal_imports
            .get(local)
            .copied()
            .unwrap_or(Err(CallerTypeBindingGap::NotProjected))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CallerAdmissionSource {
    pub source: SourceAnchor,
    pub body: Ast<syn::Block>,
    pub calls: Vec<OriginalCall>,
    pub accessor_source: SourceAnchor,
    pub accessor_signature: Ast<syn::Signature>,
    pub accessor_body: Ast<syn::Block>,
    pub key: Ast<syn::ItemStruct>,
    pub imp_mutation_source: SourceAnchor,
    pub imp_mutation_body: Ast<syn::Block>,
    pub imp_mutation_calls: Vec<OriginalCall>,
    pub unexpanded_imp_mutations: Vec<OriginalCall>,
}

impl CallerInspection {
    // Reuse the checked whole caller prefix: this initialization precedes the
    // per-bidder loop, which borrows the same output through schema admission.
    pub(in crate::schema_validation) fn shared_schema_budget_source(
        &self,
    ) -> Result<OriginalCall, CallerStorageRefusal> {
        self.storage_source()?;
        checked_storage_recipe(&self.ast).map_err(|_error| CallerStorageRefusal::CallerRecipe)?;
        let source = context_anchor(SourceRole::ExchangeRun, "run_auction");
        let site = byte_source_site(
            &self.ast,
            source,
            &quote!(native_schema_work_budget(ctx.schema_scratch_bytes)),
        )?;
        let calls = self
            .functions
            .get(&source.function_identity())
            .ok_or(CallerStorageRefusal::OwnershipSite)?;
        let observed = super::operations::source_syntax::original_calls(
            &source.function_identity(),
            self.checked_body(source)?,
        );
        if &observed != calls {
            return Err(CallerStorageRefusal::OwnershipSite);
        }
        let mut selected = calls
            .iter()
            .filter(|call| call.expression == site.expression());
        let original = selected.next().ok_or(CallerStorageRefusal::OwnershipSite)?;
        if selected.next().is_some() || original.receiver.is_some() {
            return Err(CallerStorageRefusal::OwnershipSite);
        }
        Ok(original.clone())
    }

    pub(in crate::schema_validation) fn checked_work_body(
        &self,
        source: SourceAnchor,
    ) -> Result<(&syn::Block, &[OriginalCall]), CallerStorageRefusal> {
        self.storage_source()?;
        checked_storage_recipe(&self.ast).map_err(|_error| CallerStorageRefusal::CallerRecipe)?;
        let admitted = source == caller_anchor(CallerUnit::BidderTypes, "BidderName::as_str")
            || matches!(
                source.context_source(),
                Some((
                    SourceRole::ExchangeSchema,
                    "admit" | "retain_valid" | "error"
                ))
            );
        if !admitted {
            return Err(CallerStorageRefusal::OwnershipSite);
        }
        checked_work_prelude_scope(
            self.ast
                .sources
                .file(source.owner)
                .map_err(|_error| CallerStorageRefusal::OwnershipSite)?,
        )?;
        checked_work_context_types(&self.ast.sources)?;
        let body = schema_storage_body(&self.ast, source)?;
        let calls = self
            .functions
            .get(&source.function_identity())
            .ok_or(CallerStorageRefusal::OwnershipSite)?;
        Ok((body, calls))
    }

    pub(in crate::schema_validation) fn checked_work_signature(
        &self,
        source: SourceAnchor,
    ) -> Result<&syn::Signature, CallerStorageRefusal> {
        self.checked_work_body(source)?;
        only(
            self.ast.matched.iter().filter(|item| item.anchor == source),
            source.owner,
        )
        .map(|item| &item.signature)
        .map_err(|_error| CallerStorageRefusal::OwnershipSite)
    }

    pub(in crate::schema_validation) fn checked_work_key_declaration(
        &self,
    ) -> Result<&syn::ItemStruct, CallerStorageRefusal> {
        self.storage_source()?;
        bidder_identity_bindings(&self.ast.sources)
            .map_err(|_error| CallerStorageRefusal::OwnershipSite)?;
        let owner = Owner::Caller(CallerUnit::BidderTypes);
        let declaration = identity_structure_source(
            &self.ast.sources,
            owner,
            &syn::parse_quote! {
                #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
                pub struct BidderName(Box<str>);
            },
        )
        .map_err(|_error| CallerStorageRefusal::OwnershipSite)?;
        for unit in [CallerUnit::BidderTypes, CallerUnit::BidderRoot] {
            checked_work_prelude_scope(
                self.ast
                    .sources
                    .file(Owner::Caller(unit))
                    .map_err(|_error| CallerStorageRefusal::OwnershipSite)?,
            )?;
            checked_builtin_clone(
                self.ast
                    .sources
                    .file(Owner::Caller(unit))
                    .map_err(|_error| CallerStorageRefusal::OwnershipSite)?,
            )?;
        }
        Ok(declaration)
    }
    pub(in crate::schema_validation) fn admission_stack_source(
        &self,
    ) -> Result<CallerAdmissionSource, CallerStorageRefusal> {
        self.storage_source()?;
        let source = context_anchor(SourceRole::ExchangeSchema, "admit");
        let accessor_source = caller_anchor(CallerUnit::BidderTypes, "BidderName::as_str");
        let signature = only(
            self.ast
                .matched
                .iter()
                .filter(|function| function.anchor == accessor_source),
            accessor_source.owner,
        )
        .map_err(|_error| CallerStorageRefusal::OwnershipSite)?;
        let key = identity_structure_source(
            &self.ast.sources,
            Owner::Caller(CallerUnit::BidderTypes),
            &syn::parse_quote! {
                #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
                pub struct BidderName(Box<str>);
            },
        )
        .map_err(|_error| CallerStorageRefusal::OwnershipSite)?;
        let identity = format!("{:?}::{}", source.owner, source.item);
        let imp_mutation_source = context_anchor(SourceRole::ExchangeRun, "scrub_bidder_requests");
        let mutation_identity = format!(
            "{:?}::{}",
            imp_mutation_source.owner, imp_mutation_source.item
        );
        let imp_mutation_calls = self
            .functions
            .get(&mutation_identity)
            .ok_or(CallerStorageRefusal::OwnershipSite)?
            .clone();
        let unexpanded_imp_mutations = imp_mutation_calls
            .iter()
            .filter(|call| {
                matches!(
                    call.callee.as_str(),
                    "apply_classified" | "apply_classified_with_limits"
                )
            })
            .cloned()
            .collect();
        Ok(CallerAdmissionSource {
            source,
            body: self.checked_body(source)?.clone().into(),
            calls: self
                .functions
                .get(&identity)
                .ok_or(CallerStorageRefusal::OwnershipSite)?
                .clone(),
            accessor_source,
            accessor_signature: signature.signature.clone().into(),
            accessor_body: self.checked_body(accessor_source)?.clone().into(),
            key: key.clone().into(),
            // The original caller passes &mut BidRequest to these helpers.
            // Their field-level mutation bodies are outside this source window.
            imp_mutation_source,
            imp_mutation_body: self.checked_body(imp_mutation_source)?.clone().into(),
            imp_mutation_calls,
            unexpanded_imp_mutations,
        })
    }

    pub(in crate::schema_validation) fn imp_preservation_source(
        &self,
        admission: &CallerAdmissionSource,
    ) -> Result<CallerImpPreservation, CallerStorageRefusal> {
        // Reuse the retained original source owner, not a supplied label,
        // independent source reader, or a newly manufactured call inventory.
        if admission != &self.admission_stack_source()? {
            return Err(CallerStorageRefusal::PopulationSource);
        }
        let contract = self
            .contract
            .as_ref()
            .map_err(|_error| CallerStorageRefusal::CallerRecipe)?;
        imp_preservation::project(&self.ast, contract, admission)
            .map_err(|_error| CallerStorageRefusal::PopulationSource)
    }

    pub(in crate::schema_validation) fn storage_coverage_inputs(
        &self,
    ) -> Result<CallerCoverageInputs<'_>, CallerStorageRefusal> {
        let storage = self.storage_source()?;
        let contract = self
            .contract
            .as_ref()
            .map_err(|_error| CallerStorageRefusal::CallerRecipe)?;
        if storage.impressions != contract.original_impressions_upper
            || storage.bidders != contract.effective_bidder_cap
            || storage.scoped_nodes != contract.scoped_nodes_upper
        {
            return Err(CallerStorageRefusal::CapCorrespondence);
        }
        let lineage = retain_population_lineage(&self.ast, contract)?;
        let admission = self.admission_stack_source()?;
        let imp_preservation = self.imp_preservation_source(&admission)?;
        Ok(CallerCoverageInputs {
            caller: self,
            storage,
            lineage,
            imp_preservation,
        })
    }

    pub(in crate::schema_validation) fn storage_source(
        &self,
    ) -> Result<&CallerStorageSource, CallerStorageRefusal> {
        self.contract
            .as_ref()
            .map_err(|_error| CallerStorageRefusal::CallerRecipe)?;
        self.storage_source.as_ref().map_err(|error| *error)
    }

    pub(in crate::schema_validation) fn checked_body(
        &self,
        source: SourceAnchor,
    ) -> Result<&syn::Block, CallerStorageRefusal> {
        self.storage_source()?;
        schema_stack_body(&self.ast.matched, source)
            .map_err(|_error| CallerStorageRefusal::OwnershipSite)
    }

    /// Existing caller checks must succeed before this metadata is consumed.
    pub(in crate::schema_validation) fn checked_signatures(
        &self,
    ) -> Result<&[CheckedCallerSignature], &Refusal> {
        self.contract.as_ref()?;
        Ok(&self.signatures)
    }
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Refusal {
    MissingSource(CallerUnit),
    SourceShape(CallerUnit),
    Context(super::Refusal),
}

const CALLER_PATHS: [(CallerUnit, &str); 43] = [
    (
        CallerUnit::CorePrepare,
        "crates/auctioneer-core/src/auction/prepare.rs",
    ),
    (
        CallerUnit::CoreServices,
        "crates/auctioneer-core/src/auction/services.rs",
    ),
    (
        CallerUnit::CoreOperation,
        "crates/auctioneer-core/src/auction/operation.rs",
    ),
    (
        CallerUnit::PolicyHost,
        "crates/auctioneer-core/src/config/policy_host.rs",
    ),
    (
        CallerUnit::PolicyResolve,
        "crates/auctioneer-core/src/config/resolve.rs",
    ),
    (
        CallerUnit::NormalizedPrepare,
        "crates/auctioneer-openrtb/src/prepare/mod.rs",
    ),
    (
        CallerUnit::ImplicitFill,
        "crates/auctioneer-openrtb/src/prepare/implicit_fill.rs",
    ),
    (
        CallerUnit::ExchangeContext,
        "crates/auctioneer-exchange/src/context.rs",
    ),
    (
        CallerUnit::RuntimeBudget,
        "crates/auctioneer-runtime/src/budget.rs",
    ),
    (
        CallerUnit::CoreAuctionRoot,
        "crates/auctioneer-core/src/auction/mod.rs",
    ),
    (
        CallerUnit::CoreConfigRoot,
        "crates/auctioneer-core/src/config/mod.rs",
    ),
    (
        CallerUnit::OpenRtbRoot,
        "crates/auctioneer-openrtb/src/lib.rs",
    ),
    (
        CallerUnit::RuntimeRoot,
        "crates/auctioneer-runtime/src/lib.rs",
    ),
    (
        CallerUnit::ExchangeRoot,
        "crates/auctioneer-exchange/src/lib.rs",
    ),
    (
        CallerUnit::BidderTypes,
        "crates/auctioneer-provider/src/types.rs",
    ),
    (
        CallerUnit::BidderRoot,
        "crates/auctioneer-provider/src/lib.rs",
    ),
    (
        CallerUnit::PrivacyProjection,
        "crates/auctioneer-exchange/src/privacy_projection.rs",
    ),
    (
        CallerUnit::ScrubClassified,
        "crates/auctioneer-exchange/src/scrub/classified.rs",
    ),
    (
        CallerUnit::ScrubFields,
        "crates/auctioneer-exchange/src/scrub/fields.rs",
    ),
    (
        CallerUnit::ScrubRoot,
        "crates/auctioneer-exchange/src/scrub/mod.rs",
    ),
    (
        CallerUnit::ScrubLimits,
        "crates/auctioneer-exchange/src/scrub/limits.rs",
    ),
    (
        CallerUnit::ExchangeModules,
        "crates/auctioneer-exchange/src/run/modules.rs",
    ),
    (
        CallerUnit::ExchangeGeneral,
        "crates/auctioneer-exchange/src/general/mod.rs",
    ),
    (
        CallerUnit::ExchangeGeneralExecution,
        "crates/auctioneer-exchange/src/general/execution.rs",
    ),
    (
        CallerUnit::ExchangeGeneralBlocking,
        "crates/auctioneer-exchange/src/general/blocking.rs",
    ),
    (
        CallerUnit::ExchangeGeneralInstances,
        "crates/auctioneer-exchange/src/general/instances.rs",
    ),
    (
        CallerUnit::ExchangeGeneralView,
        "crates/auctioneer-exchange/src/general/view.rs",
    ),
    (
        CallerUnit::ExchangeGeneralRoot,
        "crates/auctioneer-exchange/src/general/root.rs",
    ),
    (
        CallerUnit::ExchangeGeneralImpression,
        "crates/auctioneer-exchange/src/general/impression.rs",
    ),
    (
        CallerUnit::ExchangeGeneralSelection,
        "crates/auctioneer-exchange/src/general/selection.rs",
    ),
    (
        CallerUnit::ExchangeEnrichment,
        "crates/auctioneer-exchange/src/enrichment/mod.rs",
    ),
    (
        CallerUnit::ExchangeEnrichmentExecution,
        "crates/auctioneer-exchange/src/enrichment/execution.rs",
    ),
    (
        CallerUnit::ExchangeEnrichmentContextual,
        "crates/auctioneer-exchange/src/enrichment/contextual.rs",
    ),
    (
        CallerUnit::ExchangeModuleTiming,
        "crates/auctioneer-exchange/src/module_timing.rs",
    ),
    (
        CallerUnit::ProviderGeneral,
        "crates/auctioneer-provider/src/general/mod.rs",
    ),
    (
        CallerUnit::ProviderGeneralContract,
        "crates/auctioneer-provider/src/general_contract.rs",
    ),
    (
        CallerUnit::ProviderGeneralMembership,
        "crates/auctioneer-provider/src/general_membership.rs",
    ),
    (
        CallerUnit::ProviderEnrichment,
        "crates/auctioneer-provider/src/enrichment/mod.rs",
    ),
    (
        CallerUnit::ProviderEnrichmentContract,
        "crates/auctioneer-provider/src/enrichment_contract.rs",
    ),
    (
        CallerUnit::ProviderModuleResources,
        "crates/auctioneer-provider/src/module_resources.rs",
    ),
    (
        CallerUnit::ProviderModuleApplicability,
        "crates/auctioneer-provider/src/module_applicability.rs",
    ),
    (
        CallerUnit::ExchangePlan,
        "crates/auctioneer-exchange/src/plan.rs",
    ),
    (
        CallerUnit::ProviderGeneralPlan,
        "crates/auctioneer-provider/src/general_plan.rs",
    ),
];

struct ParsedSources {
    files: Vec<(Owner, syn::File)>,
    support_identities: Vec<CallerSupportIdentity>,
}

pub(in crate::schema_validation) fn source_paths() -> &'static [(CallerUnit, &'static str)] {
    &CALLER_PATHS
}

// Byte correspondence only, within the owning source window. No compiled/type/
// cfg/full-closure or cost authority follows from these borrowed inputs.
pub(in crate::schema_validation) fn join_consumed_sources(
    inputs: &SourceInputs<'_>,
    seed: &CapturedSeed,
    view: ValidationView<'_>,
    attempts: u64,
) -> Result<CallerContract, Refusal> {
    inspect_consumed_sources(inputs, seed, view, attempts)?.contract
}

pub(in crate::schema_validation) fn inspect_consumed_sources(
    inputs: &SourceInputs<'_>,
    seed: &CapturedSeed,
    view: ValidationView<'_>,
    attempts: u64,
) -> Result<CallerInspection, Refusal> {
    let manifest: Value = serde_json::from_slice(&seed.manifest_bytes)
        .map_err(|_error| Refusal::Context(super::Refusal::BindingMismatch))?;
    let context = consumed_context_sources(inputs, &manifest, view.binding())?;
    let sources = CALLER_PATHS
        .iter()
        .map(|&(unit, path)| {
            let (_, bytes, sha256) = inputs
                .source_record(path)
                .ok_or(Refusal::MissingSource(unit))?;
            check_imp_support_identity(unit, path, sha256, &manifest)?;
            Ok(BorrowedCallerSource {
                unit,
                path,
                bytes,
                sha256,
            })
        })
        .collect::<Result<Vec<_>, Refusal>>()?;
    inspect_caller_sources(&context, &sources, attempts)
}

fn check_imp_support_identity(
    unit: CallerUnit,
    path: &str,
    sha256: &str,
    manifest: &Value,
) -> Result<(), Refusal> {
    if !imp_support_unit(unit) && !module_support_unit(unit) {
        return Ok(());
    }
    let rows = manifest
        .pointer("/identity/inputs")
        .and_then(Value::as_array)
        .ok_or_else(|| shape(Owner::Caller(unit)))?;
    let mut matching = rows.iter().filter(|row| row["id"].as_str() == Some(path));
    let row = matching.next().ok_or_else(|| shape(Owner::Caller(unit)))?;
    if matching.next().is_some()
        || row["kind"].as_str() != Some("ModelSource")
        || row["sha256"].as_str() != Some(sha256)
    {
        return Err(shape(Owner::Caller(unit)));
    }
    Ok(())
}

pub(super) fn consumed_context_sources<'a>(
    inputs: &'a SourceInputs<'_>,
    manifest: &Value,
    binding: &Value,
) -> Result<ContextSources<'a>, Refusal> {
    let source = |role| -> Result<&'a [u8], Refusal> {
        let path = super::context_source_paths()
            .iter()
            .find(|row| row.0 == role)
            .map(|row| row.1)
            .ok_or_else(|| shape(Owner::Context(role)))?;
        let (_, bytes, sha256) = inputs
            .source_record(path)
            .ok_or_else(|| shape(Owner::Context(role)))?;
        check_context_receipt(role, path, sha256, manifest, binding)?;
        Ok(bytes)
    };
    Ok(ContextSources {
        native: source(SourceRole::Native)?,
        budget: source(SourceRole::Budget)?,
        input: source(SourceRole::Input)?,
        json_size: source(SourceRole::JsonSize)?,
        json_field: source(SourceRole::JsonField)?,
        exchange_schema: source(SourceRole::ExchangeSchema)?,
        exchange_run: source(SourceRole::ExchangeRun)?,
        exchange_split: source(SourceRole::ExchangeSplit)?,
        exchange_limits: source(SourceRole::ExchangeLimits)?,
        dispatch_generator: source(SourceRole::DispatchGenerator)?,
        formats: source(SourceRole::Formats)?,
    })
}

fn check_context_receipt(
    role: SourceRole,
    path: &str,
    sha256: &str,
    manifest: &Value,
    binding: &Value,
) -> Result<(), Refusal> {
    let (runtime_receipt, input_kind) = match role {
        SourceRole::Native => (Some("native"), None),
        SourceRole::Formats => (Some("staging"), Some("FormatHelperSource")),
        SourceRole::DispatchGenerator => (None, Some("GeneratorSource")),
        SourceRole::Budget
        | SourceRole::Input
        | SourceRole::JsonSize
        | SourceRole::JsonField
        | SourceRole::ExchangeSchema
        | SourceRole::ExchangeRun
        | SourceRole::ExchangeSplit
        | SourceRole::ExchangeLimits => return Ok(()),
    };
    if let Some(runtime) = runtime_receipt {
        let receipt = binding["runtime"]
            .get(runtime)
            .ok_or(Refusal::Context(super::Refusal::BindingMismatch))?;
        if receipt["path"].as_str() != Some(path) || receipt["sha256"].as_str() != Some(sha256) {
            return Err(Refusal::Context(super::Refusal::BindingMismatch));
        }
    }
    if let Some(kind) = input_kind {
        let rows = manifest
            .pointer("/identity/inputs")
            .and_then(Value::as_array)
            .ok_or(Refusal::Context(super::Refusal::BindingMismatch))?;
        let mut matching = rows.iter().filter(|row| row["id"].as_str() == Some(path));
        let row = matching
            .next()
            .ok_or(Refusal::Context(super::Refusal::BindingMismatch))?;
        if matching.next().is_some()
            || row["kind"].as_str() != Some(kind)
            || row["sha256"].as_str() != Some(sha256)
        {
            return Err(Refusal::Context(super::Refusal::BindingMismatch));
        }
    }
    Ok(())
}

fn shape(owner: Owner) -> Refusal {
    match owner {
        Owner::Caller(unit) => Refusal::SourceShape(unit),
        Owner::Context(role) => Refusal::Context(super::Refusal::SourceShape(role)),
    }
}

fn same(owner: Owner, actual: &impl ToTokens, supported: &impl ToTokens) -> Result<(), Refusal> {
    if tokens(actual) == tokens(supported) {
        Ok(())
    } else {
        Err(shape(owner))
    }
}

fn root_attributes(file: &syn::File) -> bool {
    file.shebang.is_none()
        && file.attrs.iter().all(|attribute| {
            matches!(&attribute.meta, syn::Meta::NameValue(meta)
            if attribute.path().is_ident("doc")
            && matches!(&meta.value, syn::Expr::Lit(value)
                if matches!(&value.lit, syn::Lit::Str(_))))
        })
}

impl ParsedSources {
    fn new(
        context: &ContextSources<'_>,
        sources: &[BorrowedCallerSource<'_>],
    ) -> Result<Self, Refusal> {
        let mut files = Vec::new();
        let mut support_identities = Vec::new();
        for (unit, path) in CALLER_PATHS {
            let owner = Owner::Caller(unit);
            let (_, bytes, sha256) = SourceInputs::checked_record_data(
                sources.iter().map(|source| {
                    (
                        source.unit,
                        (source.path, source.bytes, source.bytes, source.sha256),
                    )
                }),
                &unit,
                Some(path),
                (
                    Refusal::MissingSource(unit),
                    shape(owner),
                    shape(owner),
                    shape(owner),
                ),
            )?;
            let file = parse_file(bytes).map_err(|()| shape(owner))?;
            if !root_attributes(&file) {
                return Err(shape(owner));
            }
            files.push((owner, file));
            if imp_support_unit(unit) {
                support_identities.push(CallerSupportIdentity {
                    unit,
                    path,
                    sha256: sha256.to_owned(),
                });
            }
        }
        if sources.len() != CALLER_PATHS.len() {
            return Err(Refusal::SourceShape(CallerUnit::CorePrepare));
        }
        for (role, bytes) in [
            (super::SourceRole::ExchangeRun, context.exchange_run),
            (super::SourceRole::ExchangeLimits, context.exchange_limits),
            (super::SourceRole::ExchangeSplit, context.exchange_split),
            (super::SourceRole::ExchangeSchema, context.exchange_schema),
        ] {
            let owner = Owner::Context(role);
            let file = parse_file(bytes).map_err(|()| shape(owner))?;
            if !root_attributes(&file) {
                return Err(shape(owner));
            }
            files.push((owner, file));
        }
        Ok(Self {
            files,
            support_identities,
        })
    }

    fn file(&self, owner: Owner) -> Result<&syn::File, Refusal> {
        self.files
            .iter()
            .find(|(key, _)| *key == owner)
            .map(|(_, file)| file)
            .ok_or_else(|| shape(owner))
    }
}

fn caller_anchor(unit: CallerUnit, item: &'static str) -> SourceAnchor {
    SourceAnchor {
        owner: Owner::Caller(unit),
        item,
    }
}

fn context_anchor(role: super::SourceRole, item: &'static str) -> SourceAnchor {
    SourceAnchor {
        owner: Owner::Context(role),
        item,
    }
}

enum Declaration {
    Free(syn::ItemFn),
    Method(syn::ItemImpl),
}

struct Rule {
    anchor: SourceAnchor,
    declaration: Declaration,
}

fn free_rule(anchor: SourceAnchor, declaration: syn::ItemFn) -> Rule {
    Rule {
        anchor,
        declaration: Declaration::Free(declaration),
    }
}

fn method_rule(anchor: SourceAnchor, declaration: syn::ItemImpl) -> Rule {
    Rule {
        anchor,
        declaration: Declaration::Method(declaration),
    }
}

struct Matched {
    anchor: SourceAnchor,
    signature: syn::Signature,
    body: syn::Block,
}

fn only<'a, T: 'a>(mut items: impl Iterator<Item = &'a T>, owner: Owner) -> Result<&'a T, Refusal> {
    let first = items.next().ok_or_else(|| shape(owner))?;
    if items.next().is_some() {
        return Err(shape(owner));
    }
    Ok(first)
}

fn match_free(
    file: &syn::File,
    rule: &Rule,
    expected: &syn::ItemFn,
) -> Result<(syn::Signature, syn::Block), Refusal> {
    let actual = only(
        file.items.iter().filter_map(|item| {
            if let syn::Item::Fn(function) = item
                && function.sig.ident == rule.anchor.item
            {
                Some(function)
            } else {
                None
            }
        }),
        rule.anchor.owner,
    )?;
    let mut header = actual.clone();
    header.block.stmts.clear();
    normalize_signature(&mut header.sig);
    let mut wanted = expected.clone();
    normalize_signature(&mut wanted.sig);
    same(
        rule.anchor.owner,
        &without_docs(syn::Item::Fn(header)),
        &without_docs(syn::Item::Fn(wanted)),
    )?;
    Ok((actual.sig.clone(), actual.block.as_ref().clone()))
}

fn same_impl_kind(actual: &syn::ItemImpl, expected: &syn::ItemImpl) -> bool {
    match (&actual.trait_, &expected.trait_) {
        (None, None) => true,
        (Some((actual_path, _)), Some((expected_path, _))) => {
            tokens(actual_path) == tokens(expected_path)
        }
        (None, Some(_)) | (Some(_), None) => false,
    }
}

fn match_method(
    file: &syn::File,
    rule: &Rule,
    expected: &syn::ItemImpl,
) -> Result<(syn::Signature, syn::Block), Refusal> {
    let actual = only(
        file.items.iter().filter_map(|item| {
            if let syn::Item::Impl(implementation) = item
                && tokens(&implementation.self_ty) == tokens(&expected.self_ty)
                && same_impl_kind(implementation, expected)
            {
                Some(implementation)
            } else {
                None
            }
        }),
        rule.anchor.owner,
    )?;
    let mut actual_header = actual.clone();
    actual_header.items.clear();
    let mut expected_header = expected.clone();
    expected_header.items.clear();
    same(
        rule.anchor.owner,
        &without_docs(syn::Item::Impl(actual_header)),
        &without_docs(syn::Item::Impl(expected_header)),
    )?;
    let wanted = only(
        expected.items.iter().filter_map(|member| {
            if let syn::ImplItem::Fn(method) = member {
                Some(method)
            } else {
                None
            }
        }),
        rule.anchor.owner,
    )?;
    let method = only(
        actual.items.iter().filter_map(|member| {
            if let syn::ImplItem::Fn(method) = member
                && method.sig.ident == wanted.sig.ident
            {
                Some(method)
            } else {
                None
            }
        }),
        rule.anchor.owner,
    )?;
    let mut header = method.clone();
    header.attrs.retain(|attribute| !literal_doc(attribute));
    header.block.stmts.clear();
    normalize_signature(&mut header.sig);
    let mut wanted_header = wanted.clone();
    normalize_signature(&mut wanted_header.sig);
    same(rule.anchor.owner, &header, &wanted_header)?;
    Ok((method.sig.clone(), method.block.clone()))
}

fn match_rules(sources: &ParsedSources) -> Result<Vec<Matched>, Refusal> {
    let rules = core_rules()
        .into_iter()
        .chain(policy_rules())
        .chain(operation_rules())
        .chain(exchange_rules())
        .chain(identity_rules());
    let mut matched: Vec<Matched> = Vec::new();
    for rule in rules {
        if matched.iter().any(|prior| prior.anchor == rule.anchor) {
            return Err(shape(rule.anchor.owner));
        }
        let file = sources.file(rule.anchor.owner)?;
        let (signature, body) = match &rule.declaration {
            Declaration::Free(expected) => match_free(file, &rule, expected)?,
            Declaration::Method(expected) => match_method(file, &rule, expected)?,
        };
        matched.push(Matched {
            anchor: rule.anchor,
            signature,
            body,
        });
    }
    Ok(matched)
}

fn body(matched: &[Matched], anchor: SourceAnchor) -> Result<&syn::Block, Refusal> {
    matched
        .iter()
        .find(|function| function.anchor == anchor)
        .map(|function| &function.body)
        .ok_or_else(|| shape(anchor.owner))
}

fn local<'a>(
    block: &'a syn::Block,
    anchor: SourceAnchor,
    name: &str,
) -> Result<(usize, &'a syn::Local), Refusal> {
    let mut found = block
        .stmts
        .iter()
        .enumerate()
        .filter_map(|(index, statement)| {
            if let syn::Stmt::Local(binding) = statement
                && match &binding.pat {
                    syn::Pat::Ident(pattern) => pattern.ident == name,
                    syn::Pat::Type(typed) => {
                        matches!(typed.pat.as_ref(), syn::Pat::Ident(pattern) if pattern.ident == name)
                    }
                    syn::Pat::Const(_) | syn::Pat::Guard(_) | syn::Pat::Lit(_) | syn::Pat::Macro(_)
                    | syn::Pat::Or(_) | syn::Pat::Paren(_) | syn::Pat::Path(_) | syn::Pat::Range(_)
                    | syn::Pat::Reference(_) | syn::Pat::Rest(_) | syn::Pat::Slice(_) | syn::Pat::Struct(_)
                    | syn::Pat::Tuple(_) | syn::Pat::TupleStruct(_) | syn::Pat::Verbatim(_) | syn::Pat::Wild(_) | _ => false,
                }
            {
                Some((index, binding))
            } else {
                None
            }
        });
    let first = found.next().ok_or_else(|| shape(anchor.owner))?;
    if found.next().is_some() {
        return Err(shape(anchor.owner));
    }
    Ok(first)
}

fn statement(
    block: &syn::Block,
    anchor: SourceAnchor,
    ordinal: usize,
    expected: &syn::Stmt,
) -> Result<(), Refusal> {
    same(
        anchor.owner,
        block
            .stmts
            .get(ordinal)
            .ok_or_else(|| shape(anchor.owner))?,
        expected,
    )
}

fn exact_body(
    matched: &[Matched],
    anchor: SourceAnchor,
    supported: &syn::Block,
) -> Result<(), Refusal> {
    same(anchor.owner, body(matched, anchor)?, supported)
}

fn constant(
    sources: &ParsedSources,
    unit: CallerUnit,
    supported: syn::ItemConst,
) -> Result<u64, Refusal> {
    let owner = Owner::Caller(unit);
    let actual = only(
        sources.file(owner)?.items.iter().filter_map(|item| {
            if let syn::Item::Const(value) = item
                && value.ident == supported.ident
            {
                Some(value)
            } else {
                None
            }
        }),
        owner,
    )?;
    same(
        owner,
        &without_docs(syn::Item::Const(actual.clone())),
        &syn::Item::Const(supported),
    )?;
    let syn::Expr::Lit(value) = actual.expr.as_ref() else {
        return Err(shape(owner));
    };
    let syn::Lit::Int(integer) = &value.lit else {
        return Err(shape(owner));
    };
    integer.base10_parse().map_err(|_error| shape(owner))
}

// This is only a lexical import-binding projection for the finite caller
// recipes, not general Rust resolution. The target modules are matched below.
fn import_leaves(tree: &syn::UseTree, prefix: &str, leaves: &mut Vec<(String, String)>) {
    let join = |name: &str| {
        if prefix.is_empty() {
            name.to_owned()
        } else {
            format!("{prefix}::{name}")
        }
    };
    match tree {
        syn::UseTree::Path(path) => {
            import_leaves(&path.tree, &join(&path.ident.to_string()), leaves);
        }
        syn::UseTree::Group(group) => {
            for item in &group.items {
                import_leaves(item, prefix, leaves);
            }
        }
        syn::UseTree::Name(name) => {
            leaves.push((name.ident.to_string(), join(&name.ident.to_string())));
        }
        syn::UseTree::Rename(rename) => {
            leaves.push((rename.rename.to_string(), join(&rename.ident.to_string())));
        }
        syn::UseTree::Glob(_) => leaves.push(("*".into(), join("*"))),
    }
}

fn imports(sources: &ParsedSources, owner: Owner, wanted: &[(&str, &str)]) -> Result<(), Refusal> {
    imports_file(sources.file(owner)?, owner, wanted)
}

fn imports_file(file: &syn::File, owner: Owner, wanted: &[(&str, &str)]) -> Result<(), Refusal> {
    for (name, target) in wanted {
        let mut found = Vec::new();
        for item in &file.items {
            let syn::Item::Use(import) = item else {
                continue;
            };
            let mut leaves = Vec::new();
            import_leaves(&import.tree, "", &mut leaves);
            for (local, destination) in leaves {
                if local == "*" && destination != "auctioneer_config::source::*" {
                    return Err(shape(owner));
                }
                if local == *name {
                    let public = matches!(
                        owner,
                        Owner::Caller(
                            CallerUnit::CoreAuctionRoot
                                | CallerUnit::OpenRtbRoot
                                | CallerUnit::RuntimeRoot
                                | CallerUnit::ExchangeRoot
                                | CallerUnit::BidderRoot
                                | CallerUnit::ProviderGeneral
                        )
                    );
                    let visibility_matches = if public {
                        matches!(import.vis, syn::Visibility::Public(_))
                    } else {
                        matches!(import.vis, syn::Visibility::Inherited)
                    };
                    if import.leading_colon.is_some()
                        || !import.attrs.is_empty()
                        || !visibility_matches
                    {
                        return Err(shape(owner));
                    }
                    found.push(destination);
                }
            }
        }
        if found != [target.to_string()] {
            return Err(shape(owner));
        }
        // A local definition cannot redirect an explicitly bound recipe name.
        if file.items.iter().any(|item| match item {
            syn::Item::Fn(value) => value.sig.ident == *name,
            syn::Item::Type(value) => value.ident == *name,
            syn::Item::Struct(value) => value.ident == *name,
            syn::Item::Enum(value) => value.ident == *name,
            syn::Item::Const(value) => value.ident == *name,
            syn::Item::Static(value) => value.ident == *name,
            syn::Item::Mod(value) => {
                value.ident == *name
                    && !(owner == Owner::Caller(CallerUnit::OpenRtbRoot) && *name == "prepare")
            }
            syn::Item::ExternCrate(_)
            | syn::Item::ForeignMod(_)
            | syn::Item::Impl(_)
            | syn::Item::Macro(_)
            | syn::Item::Trait(_)
            | syn::Item::TraitAlias(_)
            | syn::Item::Union(_)
            | syn::Item::Use(_)
            | syn::Item::Verbatim(_)
            | _ => false,
        }) {
            return Err(shape(owner));
        }
    }
    Ok(())
}

fn module(
    sources: &ParsedSources,
    unit: CallerUnit,
    expected: &syn::ItemMod,
) -> Result<(), Refusal> {
    let owner = Owner::Caller(unit);
    let actual = only(
        sources.file(owner)?.items.iter().filter_map(|item| {
            if let syn::Item::Mod(module) = item
                && module.ident == expected.ident
            {
                Some(module)
            } else {
                None
            }
        }),
        owner,
    )?;
    same(owner, actual, expected)
}

fn core_bindings(sources: &ParsedSources) -> Result<(), Refusal> {
    use CallerUnit::{CoreOperation, CorePrepare, CoreServices};
    imports(
        sources,
        Owner::Caller(CorePrepare),
        &[
            ("PreparedAuction", "super::operation::PreparedAuction"),
            ("PreparedState", "super::operation::PreparedState"),
            ("AuctionFunding", "super::AuctionFunding"),
            ("AuctionServices", "super::AuctionServices"),
            ("AuctioneerAppConfig", "crate::config::AuctioneerAppConfig"),
            ("GeneralPlan", "auctioneer_provider::general::GeneralPlan"),
            (
                "ModuleDemand",
                "auctioneer_provider::module_resources::ModuleDemand",
            ),
            (
                "QualifiedModuleResources",
                "auctioneer_provider::module_resources::QualifiedModuleResources",
            ),
            (
                "resolve_policy_host",
                "crate::config::policy_host::resolve_policy_host",
            ),
            ("prepare", "auctioneer_openrtb::prepare"),
            ("PrepareLimits", "auctioneer_openrtb::PrepareLimits"),
            ("preflight", "auctioneer_runtime::json_preflight::preflight"),
            ("bounded_json", "auctioneer_runtime::bounded_json"),
        ],
    )?;
    imports(
        sources,
        Owner::Caller(CoreServices),
        &[
            (
                "NORMALIZATION_IMPLICIT_NODES",
                "auctioneer_runtime::budget::NORMALIZATION_IMPLICIT_NODES",
            ),
            (
                "RequestConstructionLimits",
                "auctioneer_exchange::context::RequestConstructionLimits",
            ),
            (
                "ResolvedIsolateLimits",
                "auctioneer_runtime::ResolvedIsolateLimits",
            ),
        ],
    )?;
    imports(
        sources,
        Owner::Caller(CoreOperation),
        &[
            ("run_auction", "auctioneer_exchange::run_auction"),
            ("AuctionContext", "auctioneer_exchange::AuctionContext"),
            (
                "NormalizedBidRequest",
                "auctioneer_openrtb::NormalizedBidRequest",
            ),
            ("AuctionServices", "super::AuctionServices"),
        ],
    )?;
    core_module_bindings(sources)
}

fn core_module_bindings(sources: &ParsedSources) -> Result<(), Refusal> {
    use CallerUnit::{CoreAuctionRoot, CoreConfigRoot};
    imports(
        sources,
        Owner::Caller(CoreAuctionRoot),
        &[
            ("AuctionServices", "services::AuctionServices"),
            ("AuctionFunding", "services::AuctionFunding"),
        ],
    )?;
    imports(
        sources,
        Owner::Caller(CoreConfigRoot),
        &[
            (
                "SharedAppConfig",
                "auctioneer_config::policy::OperatorPolicy",
            ),
            ("BidderSettings", "auctioneer_provider::BidderSettings"),
            (
                "ModulePolicy",
                "auctioneer_provider::module_settings::ModulePolicy",
            ),
        ],
    )?;
    for expected in [
        syn::parse_quote!(
            mod prepare;
        ),
        syn::parse_quote!(
            mod services;
        ),
        syn::parse_quote!(
            mod operation;
        ),
    ] {
        module(sources, CoreAuctionRoot, &expected)?;
    }
    for expected in [
        syn::parse_quote!(
            pub mod policy_host;
        ),
        syn::parse_quote!(
            pub mod resolve;
        ),
    ] {
        module(sources, CoreConfigRoot, &expected)?;
    }
    let file = sources.file(Owner::Caller(CoreConfigRoot))?;
    let alias = only(
        file.items.iter().filter_map(|item| {
            if let syn::Item::Type(alias) = item
                && alias.ident == "AuctioneerAppConfig"
            {
                Some(alias)
            } else {
                None
            }
        }),
        Owner::Caller(CoreConfigRoot),
    )?;
    let mut declaration = alias.clone();
    declaration
        .attrs
        .retain(|attribute| !literal_doc(attribute));
    let supported: syn::ItemType = syn::parse_quote! {
        pub type AuctioneerAppConfig = SharedAppConfig<BidderSettings, ModulePolicy>;
    };
    same(Owner::Caller(CoreConfigRoot), &declaration, &supported)
}

fn runtime_bindings(sources: &ParsedSources) -> Result<(), Refusal> {
    use CallerUnit::{ExchangeRoot, OpenRtbRoot, RuntimeRoot};
    imports(
        sources,
        Owner::Caller(OpenRtbRoot),
        &[
            ("prepare", "prepare::prepare"),
            ("PrepareLimits", "prepare::PrepareLimits"),
            ("NormalizedBidRequest", "normalized::NormalizedBidRequest"),
        ],
    )?;
    imports(
        sources,
        Owner::Caller(RuntimeRoot),
        &[
            ("ResolvedIsolateLimits", "budget::ResolvedIsolateLimits"),
            (
                "RequestConstructionCosts",
                "budget::RequestConstructionCosts",
            ),
            ("ResourceError", "auction_budget::ResourceError"),
        ],
    )?;
    imports(
        sources,
        Owner::Caller(ExchangeRoot),
        &[
            ("run_auction", "run::run_auction"),
            ("AuctionContext", "context::AuctionContext"),
        ],
    )?;
    module(
        sources,
        OpenRtbRoot,
        &syn::parse_quote!(
            pub mod prepare;
        ),
    )?;
    module(
        sources,
        OpenRtbRoot,
        &syn::parse_quote!(
            mod normalized;
        ),
    )?;
    module(
        sources,
        RuntimeRoot,
        &syn::parse_quote!(
            pub mod budget;
        ),
    )?;
    module(
        sources,
        ExchangeRoot,
        &syn::parse_quote!(
            pub mod context;
        ),
    )?;
    module(
        sources,
        ExchangeRoot,
        &syn::parse_quote!(
            pub mod run;
        ),
    )?;
    runtime_leaf_bindings(sources)
}

fn runtime_leaf_bindings(sources: &ParsedSources) -> Result<(), Refusal> {
    imports(
        sources,
        Owner::Caller(CallerUnit::PolicyHost),
        &[
            ("clamp_host_to_boot", "super::resolve::clamp_host_to_boot"),
            (
                "apply_resource_overrides",
                "super::resolve::apply_resource_overrides",
            ),
        ],
    )?;
    imports(
        sources,
        Owner::Caller(CallerUnit::NormalizedPrepare),
        &[
            ("BidRequest", "crate::types::bid_request::BidRequest"),
            (
                "NormalizedBidRequest",
                "crate::normalized::NormalizedBidRequest",
            ),
        ],
    )?;
    imports(
        sources,
        Owner::Context(super::SourceRole::ExchangeRun),
        &[
            (
                "apply_max_bidder_names",
                "crate::limits::apply_max_bidder_names",
            ),
            (
                "materialize_per_bidder",
                "crate::split::materialize_per_bidder",
            ),
            (
                "discover_participation",
                "crate::split::discover_participation",
            ),
            (
                "capture_grouped_request",
                "crate::split::capture_grouped_request",
            ),
            (
                "RequestConstructionLimits",
                "crate::context::RequestConstructionLimits",
            ),
        ],
    )
}

fn core_rules() -> Vec<Rule> {
    use CallerUnit::{CorePrepare, CoreServices, ImplicitFill, NormalizedPrepare};
    vec![
        free_rule(
            caller_anchor(CorePrepare, "prepare_auction"),
            syn::parse_quote! {
                pub fn prepare_auction<'host>(
                    settings: &AuctioneerAppConfig, input: AuctionInput<'_>,
                    host: AuctionServices<'host>, funding: AuctionFunding,
                ) -> Result<PreparedAuction<'host>, AuctionFailure> {}
            },
        ),
        free_rule(
            caller_anchor(CorePrepare, "prepare_state"),
            syn::parse_quote! {
                fn prepare_state(
                    settings: &AuctioneerAppConfig, input: AuctionInput<'_>,
                    services: &AuctionServices<'_>, funding: &AuctionFunding,
                    debug_requested: &mut bool,
                ) -> Result<PreparedState, AuctionFailureReason> {}
            },
        ),
        free_rule(
            caller_anchor(CorePrepare, "admit_input"),
            syn::parse_quote! {
                fn admit_input<'input>(
                    settings: &AuctioneerAppConfig, input: AuctionInput<'input>,
                    host: &HostConfig, services: &AuctionServices<'_>,
                ) -> Result<AdmittedInput<'input>, AuctionFailureReason> {}
            },
        ),
        free_rule(
            caller_anchor(CorePrepare, "normalization_limits"),
            syn::parse_quote! {
                fn normalization_limits(limits: &auctioneer_runtime::ResolvedIsolateLimits) -> PrepareLimits {}
            },
        ),
        free_rule(
            caller_anchor(CorePrepare, "validate_modules"),
            syn::parse_quote! {
                fn validate_modules(settings: &AuctioneerAppConfig, services: &AuctionServices<'_>, host: &HostConfig)
                    -> Result<bool, AuctionFailureReason> {}
            },
        ),
        free_rule(
            caller_anchor(CorePrepare, "prepare_modules"),
            syn::parse_quote! {
                fn prepare_modules(settings: &AuctioneerAppConfig, active: bool, mut plan: AuctionPlan)
                    -> Result<(AuctionPlan, Option<Box<PreparedModules>>), AuctionFailureReason> {}
            },
        ),
        free_rule(
            caller_anchor(NormalizedPrepare, "prepare"),
            syn::parse_quote! {
                #[inline]
                pub fn prepare(mut req: BidRequest, headers: &RequestHeaders<'_>, limits: &PrepareLimits)
                    -> Result<NormalizedBidRequest, ValidationError> {}
            },
        ),
        free_rule(
            caller_anchor(ImplicitFill, "run"),
            syn::parse_quote! {
                pub(super) fn run(req: &mut BidRequest, headers: &RequestHeaders<'_>, max_copied_header_bytes: u32) {}
            },
        ),
        method_rule(
            caller_anchor(CoreServices, "AuctionFunding::ensure"),
            syn::parse_quote! {
                impl AuctionFunding {
                    pub(crate) fn ensure(&self, profile: &AuctionResourceProfile) -> Result<(), ResourceError> {}
                }
            },
        ),
        method_rule(
            caller_anchor(CoreServices, "AuctionResourceProfile::construction_limits"),
            syn::parse_quote! {
                impl AuctionResourceProfile {
                    pub(crate) fn construction_limits(&self) -> Result<RequestConstructionLimits, ResourceError> {}
                }
            },
        ),
        free_rule(
            caller_anchor(CoreServices, "normalized_construction_limits"),
            syn::parse_quote! {
                fn normalized_construction_limits(
                    input_nodes: u64, inbound_bytes: u64, copied_header_bytes: u64,
                    costs: RequestConstructionCosts,
                ) -> Result<RequestConstructionLimits, ResourceError> {}
            },
        ),
    ]
}

fn policy_rules() -> Vec<Rule> {
    vec![
        free_rule(
            caller_anchor(CallerUnit::PolicyHost, "resolve_policy_host"),
            syn::parse_quote! {
                #[must_use]
                pub fn resolve_policy_host(product: &HostConfig, policy: &OperatorPolicy, funded: &ResolvedIsolateLimits)
                    -> HostConfig {}
            },
        ),
        free_rule(
            caller_anchor(CallerUnit::PolicyHost, "requested_policy_host"),
            syn::parse_quote! {
                pub(super) fn requested_policy_host(product: &HostConfig, overlay: &HostPolicy) -> HostConfig {}
            },
        ),
        free_rule(
            caller_anchor(CallerUnit::PolicyResolve, "apply_resource_overrides"),
            syn::parse_quote! {
                pub(super) fn apply_resource_overrides(base: &mut ResourceLimits, requested: &AuctionConfig) {}
            },
        ),
        free_rule(
            caller_anchor(CallerUnit::PolicyResolve, "clamp_host_to_boot"),
            syn::parse_quote! {
                pub(crate) fn clamp_host_to_boot(host: &mut HostConfig, boot: &auctioneer_runtime::ResolvedIsolateLimits) {}
            },
        ),
    ]
}

fn operation_rules() -> Vec<Rule> {
    use super::SourceRole::ExchangeRun;
    vec![
        method_rule(
            caller_anchor(CallerUnit::CoreOperation, "PreparedAuction::run"),
            syn::parse_quote! {
                impl<'host> PreparedAuction<'host> {
                    pub async fn run(mut self) -> Result<CompletedAuction, AuctionFailure> {}
                }
            },
        ),
        method_rule(
            caller_anchor(
                CallerUnit::ExchangeContext,
                "RequestConstructionLimits::ensure",
            ),
            syn::parse_quote! {
                impl RequestConstructionLimits {
                    pub fn ensure(&self, request: &BidRequest) -> Result<(), crate::AuctionError> {}
                }
            },
        ),
        method_rule(
            caller_anchor(
                CallerUnit::ExchangeContext,
                "RequestConstructionLimits::with_supplement",
            ),
            syn::parse_quote! {
                impl RequestConstructionLimits {
                    pub(crate) fn with_supplement(self, nodes: u32, bytes: u64) -> Result<Self, crate::AuctionError> {}
                }
            },
        ),
        free_rule(
            context_anchor(ExchangeRun, "scrub_bidder_requests"),
            syn::parse_quote! {
                fn scrub_bidder_requests(
                    per_bidder: &mut [PerBidderRequest], decisions: &BTreeMap<BidderName, BidderDecision>,
                    keep_bits: IpKeepBits, audit: &mut DisclosureAudit, limits: Option<RequestConstructionLimits>,
                    clock: &dyn auctioneer_runtime::Clock, deadline_at: auctioneer_runtime::MonotonicInstant,
                ) -> Result<bool, AuctionError> {}
            },
        ),
        free_rule(
            context_anchor(ExchangeRun, "run_auction"),
            syn::parse_quote! {
                #[expect(
                    clippy::too_many_lines,
                    reason = "auction driver walks the fixed step sequence; helpers are already extracted"
                )]
                pub async fn run_auction(
                    req: &NormalizedBidRequest, ctx: &AuctionContext<'_>, plan: &AuctionPlan,
                    audit: &mut DisclosureAudit,
                ) -> Result<AuctionOutcome, AuctionError> {}
            },
        ),
    ]
}

fn exchange_limit_rules() -> [Rule; 2] {
    use super::SourceRole::ExchangeLimits;
    [
        free_rule(
            context_anchor(ExchangeLimits, "apply_max_bidder_names"),
            syn::parse_quote! {
                pub(crate) fn apply_max_bidder_names(names: Vec<BidderName>, cap: usize)
                    -> (Vec<BidderName>, Vec<BidderCapDrop>) {}
            },
        ),
        free_rule(
            context_anchor(ExchangeLimits, "cap_entries"),
            syn::parse_quote! {
                fn cap_entries<T>(mut per_bidder: Vec<T>, cap: usize, bidder: impl Fn(T) -> BidderName)
                    -> (Vec<T>, Vec<BidderCapDrop>) {}
            },
        ),
    ]
}

fn exchange_rules() -> Vec<Rule> {
    use super::SourceRole::{ExchangeRun, ExchangeSchema, ExchangeSplit};
    let [name_cap, entry_cap] = exchange_limit_rules();
    let [make_requests, receiver_stage, bidder_sink] = receiver_construction_rules();
    vec![
        name_cap,
        entry_cap,
        free_rule(
            context_anchor(ExchangeSplit, "group_by_bidder"),
            syn::parse_quote! {
                pub fn group_by_bidder(
                    req: &BidRequest, aliases: &AliasMap, registry: &BidderRegistry,
                    disabled: &BTreeSet<BidderName>, dropped_alias_names: &BTreeSet<BidderName>,
                ) -> Result<GroupedBidders, AuctionError> {}
            },
        ),
        free_rule(
            context_anchor(ExchangeSplit, "discover_participation"),
            syn::parse_quote! {
                pub(crate) fn discover_participation(
                    req: &BidRequest, aliases: &AliasMap, registry: &BidderRegistry,
                    disabled: &BTreeSet<BidderName>, dropped_alias_names: &BTreeSet<BidderName>,
                ) -> Result<BidderParticipation, AuctionError> {}
            },
        ),
        free_rule(
            context_anchor(ExchangeSplit, "capture_grouped_request"),
            syn::parse_quote! {
                pub(crate) fn capture_grouped_request(
                    req: &BidRequest, participation: BidderParticipation,
                ) -> Result<GroupedBidders, AuctionError> {}
            },
        ),
        free_rule(
            context_anchor(ExchangeSplit, "group_one_imp"),
            syn::parse_quote! {
                fn group_one_imp(
                    imp_idx: usize, imp: &Value, inputs: &SplitInputs<'_>,
                    disabled: &BTreeSet<BidderName>,
                    per_bidder_imps: &mut BTreeMap<BidderName, Vec<usize>>,
                    disabled_bidder_warnings: &mut Vec<(BidderName, ErrorEntry)>,
                ) -> Result<(), AuctionError> {}
            },
        ),
        free_rule(
            context_anchor(ExchangeSplit, "materialize_per_bidder"),
            syn::parse_quote! {
                pub fn materialize_per_bidder(
                    grouped: &GroupedBidders, survivors: &[BidderName], aliases: &AliasMap,
                    registry: &BidderRegistry, dropped_alias_names: &BTreeSet<BidderName>,
                ) -> Result<Vec<PerBidderRequest>, AuctionError> {}
            },
        ),
        make_requests,
        receiver_stage,
        bidder_sink,
        free_rule(
            context_anchor(ExchangeSchema, "admit"),
            syn::parse_quote! {
                pub(super) fn admit(ctx: &AuctionContext<'_>, pbr: &mut PerBidderRequest,
                    tmax: &TmaxResolution, out: &mut MakeRequestsOutput) -> bool {}
            },
        ),
        free_rule(
            context_anchor(ExchangeSchema, "retain_valid"),
            syn::parse_quote! {
                fn retain_valid<F>(request: &mut BidRequest, errors: &mut Vec<ErrorEntry>, mut validate: F)
                where F: FnMut(&Value) -> Result<(), NativeSchemaError>, {}
            },
        ),
        free_rule(
            context_anchor(ExchangeSchema, "error"),
            syn::parse_quote! {
                fn error(reason: NativeSchemaError) -> ErrorEntry {}
            },
        ),
        free_rule(
            context_anchor(ExchangeRun, "fold_prefanout_bookkeeping"),
            syn::parse_quote! {
                fn fold_prefanout_bookkeeping(
                    bidder_pre_errors: BTreeMap<BidderName, Vec<ErrorEntry>>,
                    disabled_bidder_warnings: Vec<(BidderName, ErrorEntry)>,
                    bidder_cap_drops: Vec<BidderCapDrop>, outbound_drops: Vec<OutboundCapDrop>,
                    bundles: &mut BTreeMap<BidderName, BidderResultBundle>,
                ) {}
            },
        ),
    ]
}

fn receiver_construction_rules() -> [Rule; 3] {
    use super::SourceRole::ExchangeRun;
    [
        free_rule(
            context_anchor(ExchangeRun, "run_make_requests"),
            syn::parse_quote! {
                #[expect(
                    clippy::too_many_arguments,
                    reason = "one borrowed receiver stage joins the existing construction owners"
                )]
                async fn run_make_requests(
                    ctx: &AuctionContext<'_>, underlying: &BidRequest, pbr: &mut PerBidderRequest,
                    gpc: Option<&str>, tmax: &TmaxResolution, projection: LegacyProjection<'_>,
                    out: &mut MakeRequestsOutput,
                    receiver_stage: Option<modules::ReceiverStage<'_, '_, '_>>,
                ) {}
            },
        ),
        free_rule(
            context_anchor(ExchangeRun, "run_receiver_stage"),
            syn::parse_quote! {
                fn run_receiver_stage(
                    pbr: &mut PerBidderRequest, out: &mut MakeRequestsOutput,
                    mut receiver_stage: Option<modules::ReceiverStage<'_, '_, '_>>,
                    clock: &dyn auctioneer_runtime::Clock,
                    deadline: auctioneer_runtime::MonotonicInstant,
                ) -> bool {}
            },
        ),
        free_rule(
            context_anchor(ExchangeRun, "run_bidder_sink"),
            syn::parse_quote! {
                fn run_bidder_sink(
                    ctx: &AuctionContext<'_>, pbr: &PerBidderRequest, adapter: &dyn Bidder,
                    info_for_adapter: &BidderRequestInfo<'_>, validator: &BoundEndpointValidator<'_>,
                    t_mr: auctioneer_runtime::MonotonicInstant, out: &mut MakeRequestsOutput,
                ) {}
            },
        ),
    ]
}

fn identity_rules() -> Vec<Rule> {
    use super::SourceRole::{ExchangeRun, ExchangeSplit};
    vec![
        method_rule(
            context_anchor(ExchangeSplit, "GroupedBidders::bidder_imps"),
            syn::parse_quote! {
                #[expect(clippy::multiple_inherent_impl,
                    reason = "projection accounting is isolated in the resource submodule")]
                impl GroupedBidders {
                    #[must_use]
                    pub fn bidder_imps(&self) -> &BTreeMap<BidderName, Vec<usize>> {}
                }
            },
        ),
        method_rule(
            context_anchor(ExchangeSplit, "BidderParticipation::bidder_imps"),
            syn::parse_quote! {
                impl BidderParticipation {
                    pub(crate) fn bidder_imps(&self) -> &BTreeMap<BidderName, Vec<usize>> {}
                }
            },
        ),
        method_rule(
            context_anchor(
                ExchangeSplit,
                "BidderParticipation::take_disabled_bidder_warnings",
            ),
            syn::parse_quote! {
                impl BidderParticipation {
                    pub(crate) fn take_disabled_bidder_warnings(&mut self) -> Vec<(BidderName, ErrorEntry)> {}
                }
            },
        ),
        free_rule(
            context_anchor(ExchangeRun, "apply_sampling"),
            syn::parse_quote! {
                fn apply_sampling(
                    names: Vec<BidderName>, aliases: &AliasMap,
                    overrides: &BTreeMap<BidderName, f64>, rng: &dyn Rng,
                    bundles: &mut BTreeMap<BidderName, BidderResultBundle>,
                ) -> Vec<BidderName> {}
            },
        ),
        free_rule(
            context_anchor(ExchangeRun, "record_construction_outcome"),
            syn::parse_quote! {
                fn record_construction_outcome(
                    bidder: &BidderName, outcome: SinkOutcome, elapsed: Duration,
                    out: &mut MakeRequestsOutput,
                ) {}
            },
        ),
        method_rule(
            caller_anchor(CallerUnit::BidderTypes, "BidderName::new"),
            syn::parse_quote! {
                impl BidderName {
                    #[must_use]
                    pub fn new<T>(name: T) -> Self where T: Into<Box<str>>, {}
                }
            },
        ),
        method_rule(
            caller_anchor(CallerUnit::BidderTypes, "BidderName::as_str"),
            syn::parse_quote! {
                impl BidderName {
                    #[must_use]
                    pub fn as_str(&self) -> &str {}
                }
            },
        ),
    ]
}

fn identity_structure(
    sources: &ParsedSources,
    owner: Owner,
    expected: &syn::ItemStruct,
) -> Result<(), Refusal> {
    identity_structure_source(sources, owner, expected).map(|_| ())
}

fn identity_structure_source<'a>(
    sources: &'a ParsedSources,
    owner: Owner,
    expected: &syn::ItemStruct,
) -> Result<&'a syn::ItemStruct, Refusal> {
    let actual = only(
        sources.file(owner)?.items.iter().filter_map(|item| {
            if let syn::Item::Struct(structure) = item
                && structure.ident == expected.ident
            {
                Some(structure)
            } else {
                None
            }
        }),
        owner,
    )?;
    same(
        owner,
        &without_docs(syn::Item::Struct(actual.clone())),
        expected,
    )?;
    Ok(actual)
}

fn bidder_identity_bindings(sources: &ParsedSources) -> Result<(), Refusal> {
    use super::SourceRole::{ExchangeRun, ExchangeSplit};
    imports(
        sources,
        Owner::Caller(CallerUnit::BidderRoot),
        &[("BidderName", "types::BidderName")],
    )?;
    module(
        sources,
        CallerUnit::BidderRoot,
        &syn::parse_quote!(
            pub mod types;
        ),
    )?;
    for owner in [Owner::Context(ExchangeRun), Owner::Context(ExchangeSplit)] {
        imports(
            sources,
            owner,
            &[
                ("BidderName", "auctioneer_provider::BidderName"),
                ("BTreeMap", "std::collections::BTreeMap"),
            ],
        )?;
    }
    imports(
        sources,
        Owner::Context(ExchangeRun),
        &[("PerBidderRequest", "crate::split::PerBidderRequest")],
    )?;
    imports(
        sources,
        Owner::Context(ExchangeSplit),
        &[("mem", "std::mem")],
    )?;
    identity_structure(
        sources,
        Owner::Caller(CallerUnit::BidderTypes),
        &syn::parse_quote! {
            #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
            pub struct BidderName(Box<str>);
        },
    )?;
    identity_structure(
        sources,
        Owner::Context(ExchangeSplit),
        &syn::parse_quote! {
            #[derive(Debug)]
            pub struct GroupedBidders {
                request_value: Value,
                per_bidder_imps: BTreeMap<BidderName, Vec<usize>>,
                disabled_bidder_warnings: Vec<(BidderName, ErrorEntry)>,
            }
        },
    )?;
    identity_structure(
        sources,
        Owner::Context(ExchangeSplit),
        &syn::parse_quote! {
            #[derive(Debug)]
            pub(crate) struct BidderParticipation {
                per_bidder_imps: BTreeMap<BidderName, Vec<usize>>,
                disabled_bidder_warnings: Vec<(BidderName, ErrorEntry)>,
            }
        },
    )?;
    identity_structure(
        sources,
        Owner::Context(ExchangeSplit),
        &syn::parse_quote! {
            #[derive(Debug)]
            pub struct PerBidderRequest {
                pub bidder: BidderName,
                pub base: BidderName,
                pub request: BidRequest,
            }
        },
    )
}

fn normalize_signature(signature: &mut syn::Signature) {
    signature.inputs = mem::take(&mut signature.inputs).into_iter().collect();
    signature.generics.params = mem::take(&mut signature.generics.params)
        .into_iter()
        .collect();
    if let Some(clause) = &mut signature.generics.where_clause {
        clause.predicates = mem::take(&mut clause.predicates).into_iter().collect();
    }
}

fn prepare_gate() -> syn::Block {
    syn::parse_quote! {{
        let mut debug_requested = host.debug_requested;
        let state = match prepare_state(settings, input, &host, &funding, &mut debug_requested) {
            Ok(state) => state,
            Err(reason) => {
                return Err(AuctionFailure::new(reason, funding).with_debug_requested(debug_requested));
            }
        };
        Ok(PreparedAuction::new(state, host, funding))
    }}
}

fn admission_gate() -> syn::Block {
    syn::parse_quote! {{
        let body_cap = services.resources.inputs().limits.inbound_request_bytes
            .min(u64::try_from(MAX_AUCTION_BODY).unwrap_or(u64::MAX));
        let max_nodes = host.resource_limits.max_parsed_nodes;
        match input {
            AuctionInput::Json { bytes, headers } => {
                if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > body_cap {
                    return Err(AuctionFailureReason::invalid(&"request body too large"));
                }
                let (_, original_ext) = bounded_json::count_json_nodes_with_field(bytes, max_nodes, "ext")
                    .map_err(node_error)?;
                let account = resolve::resolve_account(bytes, settings, services.product_account, max_nodes)
                    .map_err(AuctionFailureReason::Engine)?;
                let raw = serde_json::from_slice(bytes)
                    .map_err(|error| AuctionFailureReason::invalid(&error))?;
                Ok(AdmittedInput { raw, account, original_ext, headers, })
            }
            AuctionInput::Typed { request, headers } => {
                preflight(request, u64::from(max_nodes), MAX_CONSTRUCTION_DEPTH)
                    .map_err(|error| AuctionFailureReason::invalid(&error))?;
                let bytes = serialized_json_bytes(request)
                    .map_err(|error| AuctionFailureReason::invalid(&error))?;
                if bytes > body_cap {
                    return Err(AuctionFailureReason::invalid(&"request body too large"));
                }
                let account = resolve::resolve_account_from_request(request, settings, services.product_account)
                    .map_err(AuctionFailureReason::Engine)?;
                Ok(AdmittedInput {
                    raw: request.clone(), account,
                    original_ext: bounded_json::JsonFieldShape::Unavailable, headers,
                })
            }
        }
    }}
}

fn normalization_gate() -> syn::Block {
    syn::parse_quote! {{
        let got = u32::try_from(req.imp.len()).unwrap_or(u32::MAX);
        if got > limits.max_impressions {
            return Err(ValidationError::TooManyImpressions { got, max: limits.max_impressions, });
        }
        implicit_fill::run(&mut req, headers, limits.max_copied_header_bytes);
        req.validate()?;
        checks::reject_legacy_25_privacy(&req)?;
        checks::reject_empty_channel_name(&req)?;
        Ok(NormalizedBidRequest { inner: req, warnings: Vec::new(), })
    }}
}

fn implicit_gate() -> syn::Block {
    syn::parse_quote! {{
        let combined = usize::try_from(max_copied_header_bytes).unwrap_or(usize::MAX);
        let per_field = combined.div_euclid(2);
        let mut page_budget = per_field;
        let mut ua_budget = combined.saturating_sub(per_field);
        site_default(req, headers, &mut page_budget, combined);
        fill_device(req, headers, &mut ua_budget);
        fill_at(req);
        fill_channel(req);
        ios_lmt_override(req);
        gpc(req, headers);
    }}
}

fn prefix(block: &syn::Block, anchor: SourceAnchor, supported: syn::Block) -> Result<(), Refusal> {
    for (ordinal, expected) in supported.stmts.into_iter().enumerate() {
        statement(block, anchor, ordinal, &expected)?;
    }
    Ok(())
}

fn module_free_recipe(
    file: &syn::File,
    unit: CallerUnit,
    name: &'static str,
    expected: &syn::ItemFn,
) -> Result<(), Refusal> {
    let mut header = expected.clone();
    header.block.stmts.clear();
    let rule = free_rule(caller_anchor(unit, name), header.clone());
    let (_, actual) = match_free(file, &rule, &header)?;
    same(Owner::Caller(unit), &actual, expected.block.as_ref())
}

fn module_impl_recipe(
    file: &syn::File,
    unit: CallerUnit,
    expected: &syn::ItemImpl,
) -> Result<(), Refusal> {
    let owner = Owner::Caller(unit);
    let actual = only(
        file.items.iter().filter_map(|item| {
            if let syn::Item::Impl(implementation) = item
                && tokens(&implementation.self_ty) == tokens(&expected.self_ty)
                && same_impl_kind(implementation, expected)
            {
                Some(implementation)
            } else {
                None
            }
        }),
        owner,
    )?;
    let actual_item = without_docs(syn::Item::Impl(actual.clone()));
    let expected_item = without_docs(syn::Item::Impl(expected.clone()));
    same(owner, &actual_item, &expected_item).inspect_err(|_error| {
        let (syn::Item::Impl(actual_impl), syn::Item::Impl(expected_impl)) =
            (&actual_item, &expected_item)
        else {
            return;
        };
        for wanted in &expected_impl.items {
            let syn::ImplItem::Fn(wanted_fn) = wanted else {
                continue;
            };
            let found = actual_impl.items.iter().find(|member| {
                matches!(member, syn::ImplItem::Fn(method)
                    if method.sig.ident == wanted_fn.sig.ident)
            });
            if found.is_none_or(|member| tokens(member) != tokens(wanted)) {
                let expected_owner = tokens(&expected_impl.self_ty);
                let expected_method = wanted_fn.sig.ident.to_string();
                super::source_refusal(
                    "caller/module_method",
                    Some((&expected_owner, &expected_method)),
                );
            }
        }
    })
}

fn module_method_recipe(
    file: &syn::File,
    unit: CallerUnit,
    name: &'static str,
    expected: &syn::ItemImpl,
) -> Result<(), Refusal> {
    let mut header = expected.clone();
    for member in &mut header.items {
        if let syn::ImplItem::Fn(method) = member {
            method.block.stmts.clear();
        }
    }
    let rule = method_rule(caller_anchor(unit, name), header.clone());
    let (_, actual) = match_method(file, &rule, &header)?;
    let [syn::ImplItem::Fn(method)] = expected.items.as_slice() else {
        return Err(shape(Owner::Caller(unit)));
    };
    same(Owner::Caller(unit), &actual, &method.block)
}

fn module_production_recipe(
    file: &syn::File,
    unit: CallerUnit,
    expected: &syn::File,
) -> Result<(), Refusal> {
    if !root_attributes(file) {
        return Err(shape(Owner::Caller(unit)));
    }
    let test_attribute: syn::Attribute = syn::parse_quote!(#[cfg(test)]);
    let items = file
        .items
        .iter()
        .filter(|item| {
            !matches!(item, syn::Item::Mod(module)
            if module.ident == "tests"
                && matches!(module.vis, syn::Visibility::Inherited)
                && module.content.is_some()
                && matches!(module.attrs.as_slice(), [attribute]
                    if tokens(attribute) == tokens(&test_attribute)))
        })
        .cloned()
        .map(without_docs)
        .collect();
    let actual = syn::File {
        shebang: None,
        frontmatter: None,
        attrs: Vec::new(),
        items,
    };
    let mut supported = expected.clone();
    supported.items = supported.items.into_iter().map(without_docs).collect();
    same(Owner::Caller(unit), &actual, &supported)
}

fn module_function_group(
    file: &syn::File,
    unit: CallerUnit,
    expected: &syn::File,
) -> Result<(), Refusal> {
    let owner = Owner::Caller(unit);
    for expected_item in &expected.items {
        let syn::Item::Fn(wanted) = expected_item else {
            return Err(shape(owner));
        };
        let actual = only(file.items.iter().filter(|candidate| {
            matches!(candidate, syn::Item::Fn(function) if function.sig.ident == wanted.sig.ident)
        }), owner)?;
        same(
            owner,
            &without_docs(actual.clone()),
            &without_docs(expected_item.clone()),
        )
        .inspect_err(|_error| {
            let expected_name = wanted.sig.ident.to_string();
            super::source_refusal("caller/module_function", Some(("expected", &expected_name)));
        })?;
    }
    Ok(())
}
fn checked_plan_gate(general: &syn::File, auction: &syn::File) -> Result<(), Refusal> {
    let mut expected = general_plan_declaration_recipe();
    expected
        .items
        .push(syn::Item::Impl(general_plan_checked_recipe()));
    expected
        .items
        .push(syn::Item::Fn(general_plan_link_recipe()));
    expected
        .items
        .push(syn::Item::Impl(general_plan_debug_recipe()));
    module_production_recipe(general, CallerUnit::ProviderGeneralPlan, &expected)?;
    module_production_recipe(auction, CallerUnit::ExchangePlan, &auction_plan_recipe())
}

fn checked_plan_boundary(parsed: &ParsedSources) -> Result<(), Refusal> {
    module(
        parsed,
        CallerUnit::BidderRoot,
        &syn::parse_quote!(
            mod general_plan;
        ),
    )?;
    module(
        parsed,
        CallerUnit::BidderRoot,
        &syn::parse_quote!(
            pub mod general;
        ),
    )?;
    module(
        parsed,
        CallerUnit::ExchangeRoot,
        &syn::parse_quote!(
            pub mod plan;
        ),
    )?;
    imports(
        parsed,
        Owner::Caller(CallerUnit::ProviderGeneral),
        &[("GeneralPlan", "crate::general_plan::GeneralPlan")],
    )?;
    imports(
        parsed,
        Owner::Caller(CallerUnit::ExchangeRoot),
        &[("AuctionPlan", "plan::AuctionPlan")],
    )?;
    imports(
        parsed,
        Owner::Caller(CallerUnit::CorePrepare),
        &[
            ("AuctionPlan", "auctioneer_exchange::AuctionPlan"),
            ("GeneralPlan", "auctioneer_provider::general::GeneralPlan"),
            ("general", "auctioneer_provider::general"),
        ],
    )?;
    imports(
        parsed,
        Owner::Caller(CallerUnit::ExchangeModules),
        &[
            ("AuctionPlan", "crate::AuctionPlan"),
            ("GeneralPlan", "auctioneer_provider::general::GeneralPlan"),
            ("ptr", "std::ptr"),
        ],
    )?;
    checked_plan_gate(
        parsed.file(Owner::Caller(CallerUnit::ProviderGeneralPlan))?,
        parsed.file(Owner::Caller(CallerUnit::ExchangePlan))?,
    )
}

fn module_seam_bindings(parsed: &ParsedSources) -> Result<(), Refusal> {
    module(
        parsed,
        CallerUnit::ExchangeRoot,
        &syn::parse_quote!(
            mod general;
        ),
    )?;
    module(
        parsed,
        CallerUnit::ExchangeRoot,
        &syn::parse_quote!(
            mod enrichment;
        ),
    )?;
    module(
        parsed,
        CallerUnit::ExchangeRoot,
        &syn::parse_quote!(
            pub mod module_timing;
        ),
    )?;
    for expected in [
        syn::parse_quote!(
            mod blocking;
        ),
        syn::parse_quote!(
            pub(crate) mod execution;
        ),
        syn::parse_quote!(
            mod impression;
        ),
        syn::parse_quote!(
            mod instances;
        ),
        syn::parse_quote!(
            mod root;
        ),
        syn::parse_quote!(
            mod view;
        ),
    ] {
        module(parsed, CallerUnit::ExchangeGeneral, &expected)?;
    }
    module(
        parsed,
        CallerUnit::ExchangeEnrichment,
        &syn::parse_quote!(
            pub(crate) mod execution;
        ),
    )?;
    module(
        parsed,
        CallerUnit::ExchangeEnrichment,
        &syn::parse_quote!(
            mod contextual;
        ),
    )?;
    let run = parsed.file(Owner::Context(SourceRole::ExchangeRun))?;
    let declaration: syn::ItemMod = syn::parse_quote!(
        mod modules;
    );
    let actual = only(
        run.items.iter().filter_map(|item| {
            if let syn::Item::Mod(module) = item
                && module.ident == "modules"
            {
                Some(module)
            } else {
                None
            }
        }),
        Owner::Context(SourceRole::ExchangeRun),
    )?;
    same(
        Owner::Context(SourceRole::ExchangeRun),
        actual,
        &declaration,
    )?;
    module_request_imports(parsed)?;
    module_execution_imports(parsed)?;
    for unit in [
        CallerUnit::ExchangeModules,
        CallerUnit::ExchangeGeneralExecution,
        CallerUnit::ExchangeGeneralBlocking,
        CallerUnit::ExchangeEnrichmentExecution,
        CallerUnit::ExchangeEnrichmentContextual,
        CallerUnit::ExchangeModuleTiming,
        CallerUnit::ExchangePlan,
        CallerUnit::ProviderGeneralPlan,
    ] {
        let owner = Owner::Caller(unit);
        checked_work_prelude_scope(parsed.file(owner)?).map_err(|_error| shape(owner))?;
    }
    Ok(())
}

fn module_request_imports(parsed: &ParsedSources) -> Result<(), Refusal> {
    imports(
        parsed,
        Owner::Context(SourceRole::ExchangeRun),
        &[(
            "GeneralStage",
            "auctioneer_config_data::modules::GeneralStage",
        )],
    )?;
    imports(
        parsed,
        Owner::Caller(CallerUnit::ExchangeModules),
        &[
            (
                "GeneralExecution",
                "crate::general::execution::GeneralExecution",
            ),
            (
                "GeneralExecutionInput",
                "crate::general::execution::GeneralExecutionInput",
            ),
            (
                "record_engine_failure",
                "crate::general::execution::record_engine_failure",
            ),
            (
                "GeneralWarning",
                "crate::general::execution::GeneralWarning",
            ),
            (
                "GeneralWarningKind",
                "crate::general::execution::GeneralWarningKind",
            ),
            ("BidderName", "auctioneer_provider::BidderName"),
            (
                "execute_enrichment",
                "crate::enrichment::execution::execute",
            ),
            ("resolve_tmax", "crate::tmax::resolve_tmax"),
            (
                "EnrichedConstruction",
                "crate::module_timing::EnrichedConstruction",
            ),
            (
                "request_stage_cutoff",
                "crate::module_timing::request_stage_cutoff",
            ),
            ("BidderParticipation", "crate::split::BidderParticipation"),
            (
                "checked_allocation_capacity",
                "auctioneer_runtime::checked_allocation_capacity",
            ),
            (
                "HostRestrictionSource",
                "auctioneer_privacy::HostRestrictionSource",
            ),
            ("HostRestrictions", "auctioneer_privacy::HostRestrictions"),
            ("Component", "auctioneer_privacy::Component"),
            ("Duration", "std::time::Duration"),
        ],
    )
}

fn module_execution_imports(parsed: &ParsedSources) -> Result<(), Refusal> {
    let owner = Owner::Caller(CallerUnit::ExchangeGeneralExecution);
    imports(
        parsed,
        owner,
        &[
            ("processed_request", "super::blocking::processed_request"),
            ("receiver_request", "super::blocking::receiver_request"),
            ("RequestOutcome", "super::blocking::RequestOutcome"),
            ("Commit", "super::blocking::Commit"),
            ("ImpressionSlot", "super::blocking::ImpressionSlot"),
            ("GeneralPlan", "auctioneer_provider::general::GeneralPlan"),
            (
                "GeneralRegistration",
                "auctioneer_provider::general::GeneralRegistration",
            ),
            ("GeneralInstances", "super::instances::GeneralInstances"),
            (
                "construct_instances",
                "super::instances::construct_instances",
            ),
            ("root_blocks", "super::root::root_blocks"),
            ("RootBacking", "super::root::RootBacking"),
            ("impression_facts", "super::impression::impression_facts"),
            ("build_data", "super::view::build_data"),
            ("Cell", "std::cell::Cell"),
            (
                "BidRequest",
                "auctioneer_openrtb::types::bid_request::BidRequest",
            ),
            (
                "request_stage_cutoff",
                "crate::module_timing::request_stage_cutoff",
            ),
            (
                "RequestConstructionLimits",
                "crate::context::RequestConstructionLimits",
            ),
        ],
    )?;
    module_execution_fault_import(parsed.file(owner)?)
}

fn module_execution_fault_import(file: &syn::File) -> Result<(), Refusal> {
    let owner = Owner::Caller(CallerUnit::ExchangeGeneralExecution);
    let expected: syn::ItemUse = syn::parse_quote! {
        #[cfg(any(test, feature = "test-support"))]
        use crate::test_support::general_faults;
    };
    let mut checked = file.clone();
    for item in &mut checked.items {
        let syn::Item::Use(import) = item else {
            continue;
        };
        let mut leaves = Vec::new();
        import_leaves(&import.tree, "", &mut leaves);
        if leaves.iter().any(|(name, _)| name == "general_faults") {
            same(owner, import, &expected)?;
            // Normalize only this exact cfg for the existing duplicate/shadow checks.
            import.attrs.clear();
        }
    }
    imports_file(
        &checked,
        owner,
        &[("general_faults", "crate::test_support::general_faults")],
    )
}

#[rustfmt::skip]
fn host_window_recipe() -> syn::ItemImpl {
    syn::parse_quote! {
impl<'a> HostReadWindow<'a> {
    pub(super) fn new(
        clock: &'a dyn Clock,
        deadline: AuctionDeadline,
        request_timing: Option<ModuleRequestTiming>,
        maximum_sync_duration: Duration,
    ) -> Result<Self, AuctionError> {
        let now = clock.now_monotonic();
        if maximum_sync_duration.is_zero() || now >= deadline.deadline_at {
            return Err(unavailable());
        }
        let cutoff = match request_timing {
            Some(timing) => request_stage_cutoff(
                deadline.deadline_at,
                now,
                Duration::from_millis(timing.minimum_bidder_window_ms),
                Duration::from_millis(timing.construction_allowance_ms),
            )
            .map_err(|_error| unavailable())?,
            None => deadline.deadline_at,
        };
        Ok(Self {
            clock,
            cutoff,
            last: now,
            maximum_sync_duration,
        })
    }

    fn sample(&mut self) -> Result<MonotonicInstant, HostReadFailure> {
        let now = self.clock.now_monotonic();
        if now < self.last {
            return Err(HostReadFailure::ClockRegressed);
        }
        if now >= self.cutoff {
            return Err(HostReadFailure::WindowUnavailable);
        }
        self.last = now;
        Ok(now)
    }

    fn read(
        &mut self,
        component: Component<'static>,
        source: Option<&dyn HostRestrictionSource>,
    ) -> Result<Option<HostRestrictions>, HostReadFailure> {
        let started = self.sample()?;
        let answer = source.and_then(|host| host.module_restrictions(component));
        let finished = self.clock.now_monotonic();
        if finished < self.last {
            return Err(HostReadFailure::ClockRegressed);
        }
        let elapsed = finished
            .checked_duration_since(started)
            .ok_or(HostReadFailure::ClockRegressed)?;
        if elapsed > self.maximum_sync_duration {
            return Err(HostReadFailure::SyncDurationExceeded);
        }
        if finished >= self.cutoff {
            return Err(HostReadFailure::WindowUnavailable);
        }
        self.last = finished;
        Ok(answer)
    }
}
    }
}
fn general_plan_declaration_recipe() -> syn::File {
    syn::parse_quote! {
        use crate::ModuleConfigError;
        use crate::general_contract::GeneralRegistration;
        use auctioneer_config::modules::{GeneralStage, GeneralStages};
        use std::fmt;
        use validator::Validate as _;
        #[derive(Clone)]
        pub struct GeneralPlan {
            processed_auction_request: Vec<&'static GeneralRegistration>,
            bidder_request: Vec<&'static GeneralRegistration>,
            raw_bidder_response: Vec<&'static GeneralRegistration>,
            all_processed_bid_responses: Vec<&'static GeneralRegistration>,
            auction_response: Vec<&'static GeneralRegistration>,
        }
    }
}

fn snapshot_recipe() -> syn::ItemImpl {
    let mut snapshot = snapshot_members_recipe();
    snapshot
        .items
        .insert(0, syn::ImplItem::Fn(snapshot_capture_recipe()));
    snapshot
}

#[rustfmt::skip]
fn snapshot_capture_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    pub(super) fn capture(
        selection: &ModuleExecutionSelection<'_>,
        source: Option<&dyn HostRestrictionSource>,
        mut window: HostReadWindow<'_>,
        request_timing: Option<ModuleRequestTiming>,
    ) -> Result<Self, AuctionError> {
        let stages = [
            GeneralStage::ProcessedAuctionRequest,
            GeneralStage::BidderRequest,
            GeneralStage::RawBidderResponse,
            GeneralStage::AllProcessedBidResponses,
            GeneralStage::AuctionResponse,
        ];
        let general = stages.iter().try_fold(0_usize, |sum, stage| {
            sum.checked_add(
                selection
                    .general
                    .map_or(0, |plan| plan.for_stage(*stage).len()),
            )
            .ok_or(ResourceError::CapacityOverflow)
        })?;
        let count = general
            .checked_add(selection.enrichment.len())
            .and_then(|sum| sum.checked_add(selection.analytics.len()))
            .ok_or(ResourceError::CapacityOverflow)?;
        ensure_slots::<(Component<'static>, Option<HostRestrictions>)>(count)?;
        let mut snapshot = Self {
            entries: Vec::with_capacity(count),
        };
        let original_deadline = window.cutoff;
        let mut general_missing = false;
        let mut general_slow = false;
        if let Some(plan) = selection.general {
            for stage in stages {
                for owner in plan.for_stage(stage) {
                    let request_stage = [
                        GeneralStage::ProcessedAuctionRequest,
                        GeneralStage::BidderRequest,
                    ].iter().any(|request_stage_kind| {
                        plan.for_stage(*request_stage_kind).iter().any(|candidate| candidate.key == owner.key)
                    });
                    let cutoff = if request_stage {
                        host_request_cutoff(&window, original_deadline, request_timing, false)
                    } else {
                        Some(original_deadline)
                    };
                    let captured = snapshot.capture_entry(
                        Component::General(owner.key),
                        source,
                        &mut window,
                        cutoff,
                    )?;
                    general_missing |= matches!(captured, HostCapture::Missing);
                    general_slow |= matches!(captured, HostCapture::Slow);
                }
            }
        }
        for owner in selection.enrichment {
            let cutoff = host_request_cutoff(&window, original_deadline, request_timing, true);
            let captured = snapshot.capture_entry(Component::Rtd(owner.key), source, &mut window, cutoff)?;
            if matches!(captured, HostCapture::Slow) && window.clock.now_monotonic() < original_deadline {
                log::warn!(target: "auctioneer::modules", "enrichment_host_read_too_slow; owner={}", owner.key);
            }
        }
        for owner in selection.analytics {
            snapshot.capture_entry(Component::Analytics(owner.key), source, &mut window, Some(original_deadline),)?;
        }
        window.cutoff = original_deadline;
        match window.sample() {
            Ok(_) => snapshot.log_general_host_answers(general_missing, general_slow),
            Err(HostReadFailure::ClockRegressed) => return Err(unavailable()),
            Err(HostReadFailure::WindowUnavailable | HostReadFailure::SyncDurationExceeded) => {}
        }
        Ok(snapshot)
    }
    }
}

#[rustfmt::skip]
fn snapshot_members_recipe() -> syn::ItemImpl {
    syn::parse_quote! {
impl ModuleHostSnapshot {
    fn capture_entry(
        &mut self,
        component: Component<'static>,
        source: Option<&dyn HostRestrictionSource>,
        window: &mut HostReadWindow<'_>,
        cutoff: Option<MonotonicInstant>,
    ) -> Result<HostCapture, AuctionError> {
        if self.entries.iter().any(|(earlier, _)| *earlier == component) {
            return Ok(HostCapture::Available);
        }
        let mut captured = HostCapture::WindowUnavailable;
        if let Some(active_cutoff) = cutoff {
            window.cutoff = active_cutoff;
            match self.insert(component, source, window) {
                Ok(()) => {
                    return Ok(
                        if self
                            .entries
                            .last()
                            .is_some_and(|(_, answer)| answer.is_none())
                        {
                            HostCapture::Missing
                        } else {
                            HostCapture::Available
                        },
                    );
                }
                Err(HostReadFailure::ClockRegressed) => return Err(unavailable()),
                Err(HostReadFailure::SyncDurationExceeded) => captured = HostCapture::Slow,
                Err(HostReadFailure::WindowUnavailable) => {}
            }
        }
        self.entries.push((component, None));
        Ok(captured)
    }

    fn log_general_host_answers(&self, missing: bool, slow: bool) {
        if missing {
            log::warn!(target: "auctioneer::modules", "general_host_ceiling_unavailable");
            return;
        }
        if slow {
            log::warn!(target: "auctioneer::modules", "general_host_read_too_slow");
            return;
        }
        if self.entries.iter().any(|(component, answer)| {
            matches!(component, Component::General(_)) && answer.is_none()
        }) {
            log::warn!(target: "auctioneer::modules", "general_engine_unavailable; stage=ProcessedAuctionRequest");
            return;
        }
        for (component, answer) in &self.entries {
            if let Component::General(key) = component
                && answer.is_some_and(|ceilings| !ceilings.allow_fetch)
            {
                log::warn!(target: "auctioneer::modules", "general_host_execution_denied; owner={key}");
            }
        }
    }

    fn insert(
        &mut self,
        component: Component<'static>,
        source: Option<&dyn HostRestrictionSource>,
        window: &mut HostReadWindow<'_>,
    ) -> Result<(), HostReadFailure> {
        if self
            .entries
            .iter()
            .any(|(earlier, _)| *earlier == component)
        {
            return Ok(());
        }
        let answer = window.read(component, source)?;
        self.entries.push((component, answer));
        Ok(())
    }
}
    }
}
fn general_plan_checked_recipe() -> syn::ItemImpl {
    syn::parse_quote! {
        impl GeneralPlan {
            pub fn try_new(stages: &GeneralStages, registrations: &'static [GeneralRegistration],)
                -> Result<Self, ModuleConfigError> {
                Self::validate_activation(stages, registrations)?;
                let resolve =
                    |names: &[String]| -> Result<Vec<&'static GeneralRegistration>, ModuleConfigError> {
                        let mut ordered = Vec::with_capacity(names.len());
                        for name in names {
                            ordered.push(linked_registration(name, registrations)?);
                        }
                        Ok(ordered)
                    };
                Ok(Self {
                    processed_auction_request: resolve(&stages.processed_auction_request)?,
                    bidder_request: resolve(&stages.bidder_request)?,
                    raw_bidder_response: resolve(&stages.raw_bidder_response)?,
                    all_processed_bid_responses: resolve(&stages.all_processed_bid_responses)?,
                    auction_response: resolve(&stages.auction_response)?,
                })
            }
            pub fn validate_activation(
                stages: &GeneralStages, registrations: &'static [GeneralRegistration],
            ) -> Result<(), ModuleConfigError> {
                stages.validate().map_err(|_error| ModuleConfigError {
                    field: "modules.general", reason: "invalid",
                })?;
                let mut protected_reader = false;
                let mut receiver_writer = false;
                for (stage, names) in stages.entries() {
                    for name in names {
                        let owner = linked_registration(name, registrations)?;
                        if !owner.stages.iter().any(|entry| entry.stage == stage) {
                            return Err(ModuleConfigError {
                                field: "modules.general", reason: "unsupported_stage",
                            });
                        }
                        for capability in owner.stages {
                            protected_reader |= !capability.facts.is_empty();
                            receiver_writer |= capability.stage == GeneralStage::BidderRequest
                                && capability.may_add_blocking;
                        }
                    }
                }
                if protected_reader && receiver_writer {
                    return Err(ModuleConfigError {
                        field: "modules.general",
                        reason: "protected_reader_receiver_writer_conflict",
                    });
                }
                Ok(())
            }
            #[must_use]
            pub fn for_stage(&self, stage: GeneralStage) -> &[&'static GeneralRegistration] {
                match stage {
                    GeneralStage::ProcessedAuctionRequest => &self.processed_auction_request,
                    GeneralStage::BidderRequest => &self.bidder_request,
                    GeneralStage::RawBidderResponse => &self.raw_bidder_response,
                    GeneralStage::AllProcessedBidResponses => &self.all_processed_bid_responses,
                    GeneralStage::AuctionResponse => &self.auction_response,
                }
            }
        }
    }
}

#[rustfmt::skip]
fn snapshot_reader_recipe() -> syn::ItemImpl {
    syn::parse_quote! {
impl HostRestrictionSource for ModuleHostSnapshot {
    fn restrictions(&self, _requested: &str, _canonical: &str) -> HostRestrictions {
        HostRestrictions::default()
    }

    fn module_restrictions(&self, component: Component<'_>) -> Option<HostRestrictions> {
        self.entries
            .iter()
            .find(|(original, _)| *original == component)
            .and_then(|(_, answer)| *answer)
    }
}
    }
}
fn general_plan_link_recipe() -> syn::ItemFn {
    syn::parse_quote! {
        fn linked_registration(
            name: &str, registrations: &'static [GeneralRegistration],
        ) -> Result<&'static GeneralRegistration, ModuleConfigError> {
            registrations.iter().find(|owner| owner.key == name).ok_or(ModuleConfigError {
                field: "modules.general", reason: "unknown_module",
            })
        }
    }
}

#[rustfmt::skip]
fn capture_host_recipe() -> syn::ItemFn {
    syn::parse_quote! {
pub(super) fn capture_host(
    ctx: &AuctionContext<'_>,
    request: &BidRequest,
) -> (Option<ModuleHostSnapshot>, bool) {
    let result = ctx
        .modules
        .map(|input| {
            let deadline = resolve_tmax(
                request.tmax.and_then(|value| u64::try_from(value).ok()),
                ctx.host,
                ctx.request_start,
            )?
            .with_outer_deadline(ctx.outer_deadline)
            .deadline;
            let selection = input.selection();
            let window = HostReadWindow::new(
                ctx.clock,
                deadline,
                None,
                input.resources().envelope().maximum_sync_duration,
            )?;
            ModuleHostSnapshot::capture(selection, ctx.host_restrictions, window, input.request_timing(),)
        })
        .transpose();
    match result {
        Ok(snapshot) => (snapshot, false),
        Err(_error) => (None, true),
    }
}
    }
}
fn general_plan_debug_recipe() -> syn::ItemImpl {
    syn::parse_quote! {
        impl fmt::Debug for GeneralPlan {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.debug_struct("GeneralPlan").field(
                    "stage_entries",
                    &[
                        self.processed_auction_request.len(), self.bidder_request.len(),
                        self.raw_bidder_response.len(), self.all_processed_bid_responses.len(),
                        self.auction_response.len(),
                    ],
                ).finish_non_exhaustive()
            }
        }
    }
}

#[rustfmt::skip]
fn processed_stage_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn processed(
        &mut self,
        input: &RequestModuleInput<'_, 'run, 'budget>,
        state: &mut RequestModuleState<'_>,
    ) -> Result<(), AuctionError> {
        let Some(driver) = self.general.as_mut() else {
            return Ok(());
        };
        state.participation.retain_receivers(state.live);
        let scope = OriginalModuleScope::capture(state.participation)?;
        let entries = scope.requested(&input.plan.aliases.map)?;
        let processed = if let Some(restrictions) = input.host {
            driver.processed(
                state.root.as_deref_mut().ok_or_else(unavailable)?,
                &entries,
                input.privacy,
                restrictions,
            )
        } else {
            Err(GeneralExecutionError::Unavailable)
        };
        drop(entries);
        let (processed_outcome, failure) = match processed {
            Ok(outcome) => (Some(outcome), None),
            Err(error) => (driver.take_processed_outcome(), Some(error)),
        };
        if let Some(outcome) = processed_outcome {
            self.reject_general |= !matches!(outcome.decision, ProcessedDecision::Continue);
            if matches!(outcome.decision, ProcessedDecision::Continue) {
                state.participation.retain_entries(&outcome.keep)?;
                state
                    .live
                    .retain(|name| state.participation.bidder_imps().contains_key(name));
            }
            if !matches!(outcome.decision, ProcessedDecision::HostUnavailable) {
                append_warnings(
                    &outcome.warnings,
                    &scope,
                    state.bookkeeping,
                    state.bundles,
                    &mut self.warnings,
                )?;
            }
        }
        self.reject_general |= failure.is_some_and(|error| error != GeneralExecutionError::Expired);
        if failure.is_some_and(|error| error != GeneralExecutionError::Expired)
            && !general_host_answer_missing(input)
        {
            driver.record_engine_failure(GeneralStage::ProcessedAuctionRequest);
        }
        self.reads = driver.derived_reads();
        self.scope = Some(Box::new(scope));
        Ok(())
    }
    }
}
fn auction_plan_recipe() -> syn::File {
    syn::parse_quote! {
        use crate::alias::ResolvedAliases;
        use crate::budgets::{BootEnvelope, ResolvedBudgets};
        use auctioneer_provider::{BidderName, general::GeneralPlan};
        use std::collections::{BTreeMap, BTreeSet};
        #[derive(Clone, Debug)]
        #[non_exhaustive]
        pub struct AuctionPlan {
            pub aliases: ResolvedAliases,
            pub disabled_bidders: BTreeSet<BidderName>,
            pub budgets: ResolvedBudgets,
            pub boot_envelope: Option<BootEnvelope>,
            pub bidder_sample_rates: BTreeMap<BidderName, f64>,
            pub general: Option<Box<GeneralPlan>>,
        }
        impl AuctionPlan {
            #[must_use]
            pub fn new(
                aliases: ResolvedAliases, disabled_bidders: BTreeSet<BidderName>,
                budgets: ResolvedBudgets, bidder_sample_rates: BTreeMap<BidderName, f64>,
            ) -> Self {
                Self {
                    aliases, disabled_bidders, budgets, boot_envelope: None,
                    bidder_sample_rates, general: None,
                }
            }
            #[must_use]
            pub fn with_boot_envelope(mut self, envelope: BootEnvelope) -> Self {
                self.boot_envelope = Some(envelope);
                self
            }
            #[must_use]
            pub fn with_general_plan(mut self, general: GeneralPlan) -> Self {
                self.general = Some(Box::new(general));
                self
            }
            #[must_use]
            pub fn general_plan(&self) -> Option<&GeneralPlan> {
                self.general.as_deref()
            }
        }
    }
}

#[rustfmt::skip]
fn finish_enrichment_recipe() -> syn::ItemFn {
    syn::parse_quote! {
fn finish_enrichment(
    ctx: &AuctionContext<'_>,
    timing: ModuleRequestTiming,
    resolved: &TmaxResolution,
    outcome: EnrichmentOutcome,
    bookkeeping: &mut BookkeepingBudget,
    warnings: &mut Vec<ErrorEntry>,
) -> Result<EnrichmentConstruction, AuctionError> {
    for warning in outcome.warnings {
        log::warn!(target: "auctioneer::modules", "enrichment_contribution_discarded: {:?}; owner={}", warning.kind, warning.owner);
        let message = "enrichment module contribution discarded";
        bookkeeping.warning(message)?;
        warnings.push(ErrorEntry {
            code: 10999,
            message: message.into(),
        });
    }
    if outcome.failure == Some(EnrichmentExecutionError::ClockRegressed) {
        return Err(unavailable());
    }
    if outcome.failure.is_some() && ctx.clock.now_monotonic() < resolved.deadline.deadline_at {
        log::warn!(target: "auctioneer::modules", "enrichment_stage_unavailable");
        let message = "enrichment stage unavailable";
        bookkeeping.warning(message)?;
        warnings.push(ErrorEntry {
            code: 10999,
            message: message.into(),
        });
    }
    if outcome.invoked && ctx.clock.now_monotonic() < resolved.deadline.deadline_at {
        let stamp = match EnrichedConstruction::at_entry(
            resolved.deadline.deadline_at,
            ctx.clock.now_monotonic(),
            Duration::from_millis(timing.minimum_bidder_window_ms),
            Duration::from_millis(timing.construction_allowance_ms),
            resolved.bidder_visible_tmax_ms,
        ) {
            Ok(stamp) => stamp,
            Err(ModuleTimingError::WindowUnavailable) => {
                log::warn!(target: "auctioneer::modules", "enrichment_bidder_window_unavailable");
                let message = "enrichment bidder window unavailable";
                bookkeeping.warning(message)?;
                warnings.push(ErrorEntry { code: 10999, message: message.into(), });
                return Ok(EnrichmentConstruction::WindowUnavailable);
            }
            Err(ModuleTimingError::Expired) => return Ok(EnrichmentConstruction::Skipped),
            Err(_) => return Err(unavailable()),
        };
        return Ok(EnrichmentConstruction::Ready(stamp));
    }
    Ok(EnrichmentConstruction::Skipped)
}
    }
}
fn qualified_prepare_prefix() -> syn::Block {
    syn::parse_quote! {{
        funding.ensure(services.resources).map_err(AuctionFailureReason::Resource)?;
        if services.deadline_spent() { return Err(AuctionFailureReason::Deadline); }
        if !services.bindings_match() {
            return Err(AuctionFailureReason::Unavailable(
                "bidder implementation bindings do not match registry",
            ));
        }
        let limits = &services.resources.inputs().limits;
        let host = resolve_policy_host(services.product_host, settings, limits);
        let modules_active = validate_modules(settings, services, &host)?;
        let AdmittedInput { raw, account, original_ext, headers, } =
            admit_input(settings, input, &host, services)?;
        let request = prepare(raw, &headers, &normalization_limits(limits))
            .map_err(|error| AuctionFailureReason::invalid(&error))?;
    }}
}

#[rustfmt::skip]
fn request_output_initial_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    pub(super) fn new() -> Self {
        Self {
            construction: EnrichmentConstruction::Skipped,
            warnings: Vec::new(),
            tmax: None,
            general: None,
            scope: None,
            reads: DerivedReadSet::from_requirements([]),
            reject_general: false,
        }
    }
    }
}
fn module_validation_recipe() -> syn::Block {
    syn::parse_quote! {{
        let Some(policy) = settings.modules.as_deref() else { return Ok(false); };
        let active = !policy.enrichment.is_empty() || !policy.analytics.is_empty()
            || policy.general.entries().iter().any(|(_, names)| !names.is_empty());
        let unavailable = |diagnostic: &'static str| {
            log::warn!(target: "auctioneer::modules", "{diagnostic}");
            AuctionFailureReason::Unavailable("module execution is unavailable")
        };
        let resources = if active {
            Some(services.resources.module_resources()
                .ok_or_else(|| unavailable("module_qualification_unavailable"))?,)
        } else { None };
        if let Some(checked_resource) = resources {
            let demand = ModuleDemand::measure(policy).map_err(|_error| unavailable("module_demand_invalid"))?;
            checked_resource.admit_demand(&demand).map_err(|_error| unavailable("module_demand_exceeded"))?;
        }
        policy.validate().map_err(|_error| unavailable("module_policy_invalid"))?;
        module_settings::validate_config(policy).map_err(|_error| unavailable("module_settings_invalid"))?;
        if !u64::try_from(host.resource_limits.max_tmax_ms)
            .is_ok_and(|maximum| policy.request_window_fits(maximum))
        { return Err(unavailable("module_timing_infeasible")); }
        if (!policy.enrichment.is_empty() || !policy.analytics.is_empty())
            && services.fanout.module_transport().is_none()
        { return Err(unavailable("module_transport_unavailable")); }
        if !policy.analytics.is_empty() {
            if services.analytics_host.is_none() {
                return Err(unavailable("module_analytics_host_unavailable"));
            }
            if resources.and_then(QualifiedModuleResources::analytics_peak_bytes).is_none() {
                return Err(unavailable("module_analytics_funding_unavailable"));
            }
        }
        if let Some(analytics_host) = services.analytics_host
            .filter(|_| !policy.analytics.is_empty())
        {
            let transport = services.fanout.module_transport()
                .ok_or_else(|| unavailable("module_transport_unavailable"))?;
            if !analytics_host.matches_request_owner(transport, services.clock) {
                return Err(unavailable("module_analytics_owner_mismatch"));
            }
        }
        Ok(active)
    }}
}

#[rustfmt::skip]
fn request_general_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    pub(super) fn run_general(
        &mut self,
        input: &RequestModuleInput<'_, 'run, 'budget>,
        state: &mut RequestModuleState<'_>,
    ) -> Result<(), AuctionError> {
        let active = input.plan.general_plan().is_some()
            || input
                .ctx
                .modules
                .is_some_and(|module| !module.selection().enrichment.is_empty());
        if !active {
            return Ok(());
        }
        let resolved = resolve_tmax(
            input
                .request
                .tmax
                .and_then(|value| u64::try_from(value).ok()),
            input.ctx.host,
            input.ctx.request_start,
        )?
        .with_outer_deadline(input.ctx.outer_deadline);
        self.reject_general = input.host_failed && input.plan.general_plan().is_some();
        match general_driver(input.ctx, input.plan, resolved.deadline) {
            Ok(driver) => self.general = driver.map(Box::new),
            Err(_error) => {
                self.reject_general = true;
                if !general_host_answer_missing(input) {
                    record_engine_failure(
                        input.ctx.clock,
                        resolved.deadline,
                        GeneralStage::ProcessedAuctionRequest,
                    );
                }
            }
        }
        let underlying = input.request;
        *state.root = Some(Box::new(underlying.clone()));
        self.processed(input, state)?;
        self.tmax = Some(resolved);
        Ok(())
    }
    }
}
fn module_projection_recipe() -> syn::Block {
    syn::parse_quote! {{
        let modules = if let Some(policy) = settings.modules.as_deref().filter(|_| active) {
            let unavailable = || AuctionFailureReason::Unavailable("module execution is unavailable");
            let general = if policy.general.entries().iter().any(|(_, names)| !names.is_empty()) {
                Some(GeneralPlan::try_new(&policy.general, general::registrations())
                    .map_err(|_error| unavailable())?,)
            } else { None };
            let resolve_enrichment = |name: &String| {
                enrichment::registrations().iter().find(|owner| owner.key == name.as_str())
                    .ok_or_else(unavailable)
            };
            let resolve_analytics = |name: &String| {
                analytics::registrations().iter().find(|owner| owner.key == name.as_str())
                    .ok_or_else(unavailable)
            };
            let enrichment = policy.enrichment.iter().map(resolve_enrichment)
                .collect::<Result<Vec<_>, _>>()?;
            let analytics = policy.analytics.iter().map(resolve_analytics)
                .collect::<Result<Vec<_>, _>>()?;
            if let Some(checked_general) = general { plan = plan.with_general_plan(checked_general); }
            Some(Box::new(PreparedModules {
                settings: RuntimeModuleSettings::project(policy), enrichment, analytics,
                request_timing: policy.request_timing, analytics_timing: policy.analytics_timing,
            }))
        } else { None };
        Ok((plan, modules))
    }}
}

// Exact source recipes consumed by the complete caller gates below.

#[rustfmt::skip]
fn request_rejection_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    pub(super) fn rejection(&self, clock: &dyn Clock) -> Option<TmaxResolution> {
        let resolved = self.tmax.as_ref()?;
        if self.reject_general && clock.now_monotonic() < resolved.deadline.deadline_at {
            // Copy timing scalars without borrowing the independently moved warnings.
            return Some(TmaxResolution {
                bidder_visible_tmax_ms: resolved.bidder_visible_tmax_ms,
                deadline: resolved.deadline,
            });
        }
        None
    }
    }
}

#[rustfmt::skip]
fn request_enrich_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    pub(super) async fn enrich(
        &mut self,
        input: &RequestModuleInput<'_, 'run, 'budget>,
        call_budget: &CallBudget,
        root: &mut Option<Box<BidRequest>>,
        bookkeeping: &mut BookkeepingBudget,
    ) -> Result<(), AuctionError> {
        let ctx = input.ctx;
        let Some(module) = ctx
            .modules
            .filter(|module| !module.selection().enrichment.is_empty())
        else {
            return Ok(());
        };
        let resolved = self.tmax.as_ref().ok_or_else(unavailable)?;
        if ctx.clock.now_monotonic() >= resolved.deadline.deadline_at {
            return Ok(());
        }
        let timing = module.request_timing().ok_or_else(unavailable)?;
        let limits = ctx.construction_limits.ok_or_else(unavailable)?;
        let request = root.as_deref_mut().ok_or_else(unavailable)?;
        let outcome = match execute_enrichment(
            request,
            EnrichmentExecutionInput {
                owners: module.selection().enrichment,
                settings: module.selection().settings.enrichment,
                privacy: input.privacy,
                restrictions: input.host.ok_or_else(unavailable)?,
                transport: ctx.fanout.module_transport().ok_or_else(unavailable)?,
                clock: ctx.clock,
                deadline: resolved.deadline,
                timing,
                limits,
                call_budget,
                maximum_sync_duration: module.resources().envelope().maximum_sync_duration,
                max_transport_bytes: ctx.host.resource_limits.max_transport_bytes,
                max_decoded_bytes: ctx.host.resource_limits.max_decoded_bytes,
                max_outbound_raw_bytes: usize::try_from(
                    ctx.host.resource_limits.max_outbound_raw_bytes,
                )
                .map_err(|_error| ResourceError::CapacityOverflow)?,
                max_impressions: u16::try_from(input.request.imp.len())
                    .map_err(|_error| ResourceError::CapacityOverflow)?,
                max_outbound_request_bytes: ctx.host.resource_limits.max_outbound_request_bytes,
                max_parsed_nodes: ctx.host.resource_limits.max_parsed_nodes,
            },
        )
        .await
        {
            Ok(outcome) => outcome,
            Err(
                error @ (EnrichmentExecutionError::Unavailable
                | EnrichmentExecutionError::CapacityUnavailable
                | EnrichmentExecutionError::WindowUnavailable
                | EnrichmentExecutionError::Expired),
            ) => EnrichmentOutcome {
                failure: Some(error),
                ..EnrichmentOutcome::default()
            },
            Err(
                EnrichmentExecutionError::InvalidInput
                | EnrichmentExecutionError::ClockRegressed,
            ) => return Err(unavailable()),
        };
        self.construction = finish_enrichment(
            ctx,
            timing,
            resolved,
            outcome,
            bookkeeping,
            &mut self.warnings,
        )?;
        Ok(())
    }
    }
}

fn request_output_recipe() -> syn::ItemImpl {
    let initial = request_output_initial_recipe();
    let general = request_general_recipe();
    let processed = processed_stage_recipe();
    let rejection = request_rejection_recipe();
    let enrich = request_enrich_recipe();
    syn::parse_quote! {
        impl<'run, 'budget: 'run> RequestModuleOutput<'run, 'budget> {
            #initial #general #processed #rejection #enrich
        }
    }
}

// Component checks are also composed into the original receipt below.
fn qualified_module_admission_gate(
    preparation: &syn::Block,
    validation: &syn::Block,
    projection: &syn::Block,
    modules: &syn::File,
) -> Result<(), Refusal> {
    let anchor = caller_anchor(CallerUnit::CorePrepare, "prepare_state");
    let mut expected = qualified_prepare_prefix();
    expected.stmts.extend(qualified_prepare_middle().stmts);
    expected.stmts.extend(qualified_prepare_tail().stmts);
    same(anchor.owner, preparation, &expected)
        .inspect_err(|_error| super::source_refusal("caller/module_preparation", None))?;
    same(anchor.owner, validation, &module_validation_recipe())
        .inspect_err(|_error| super::source_refusal("caller/module_validation", None))?;
    same(anchor.owner, projection, &module_projection_recipe())
        .inspect_err(|_error| super::source_refusal("caller/module_projection", None))?;
    initial_module_admission_recipe(modules)
        .map_err(|_error| shape(anchor.owner))
        .inspect_err(|_error| super::source_refusal("caller/module_initial_admission", None))
}

#[rustfmt::skip]
fn qualified_prepare_middle() -> syn::Block {
    syn::parse_quote! {{
        *debug_requested = DebugPermission::requested(&request, *debug_requested);
        auctioneer_privacy::validate_wire_signal_input(&request).map_err(AuctionFailureReason::Privacy)?;
        let disabled = disabled_from_overlay(settings, services.bidders);
        let aliases = resolve_aliases(&request, services.bidders, &disabled, &host.aliases)
            .map_err(AuctionFailureReason::Engine)?;
        let requested = participating_bidders(&request, services.bidders, &aliases.map);
        let needed = |name: &str| {
            requested.iter().any(|candidate| {
                candidate.as_str() == name || aliases.map.bases.get(candidate)
                    .is_some_and(|base| base.as_str() == name)
            })
        };
        let budgets = resolve_policy_budgets(settings, services.product_host,
            &account.selection, services.bidders, &aliases,);
        let sample_rates = settings.bidders.iter().filter(|(name, _)| needed(name))
            .filter_map(|(name, row)| {
                row.sample_rate.map(|rate| (BidderName::new(name.as_str()), rate))
            }).collect();
        let timeouts = settings.bidders.iter().filter(|(name, _)| needed(name))
            .filter_map(|(name, row)| {
                row.timeout_ms.map(|timeout| (BidderName::new(name.as_str()), timeout))
            }).collect::<BTreeMap<_, _>>();
        let bidder_settings = RuntimeBidderSettings::project(settings, &requested, &aliases.map);
    }}
}

#[rustfmt::skip]
fn qualified_prepare_tail() -> syn::Block {
    syn::parse_quote! {{
        let base_plan = AuctionPlan::new(aliases, disabled, budgets, sample_rates).with_boot_envelope(
            BootEnvelope {
                max_transport_bytes: limits.max_transport_bytes,
                max_decoded_bytes: limits.max_decoded_bytes,
                construction_costs: services.resources.inputs().construction_costs,
            },
        );
        let (final_plan, modules) = prepare_modules(settings, modules_active, base_plan)?;
        if services.deadline_spent() { return Err(AuctionFailureReason::Deadline); }
        Ok(PreparedState {
            request, host, account, plan: final_plan, settings: bidder_settings,
            floor_currency: settings.floor_currency.as_ref().map(|snapshot| FloorCurrencyConfig {
                expires_at: snapshot.expires_at, usd_per_unit: snapshot.usd_per_unit.clone(),
            }),
            timeouts, features: resolve::resolved_features(settings), original_ext,
            debug_requested: *debug_requested, modules,
        })
    }}
}

fn initial_module_admission_recipe(modules: &syn::File) -> Result<(), Refusal> {
    module_free_recipe(
        modules,
        CallerUnit::ExchangeModules,
        "admit_execution",
        &initial_admission_recipe(),
    )?;
    module_free_recipe(
        modules,
        CallerUnit::ExchangeModules,
        "plans_match",
        &plans_match_recipe(),
    )
}

#[rustfmt::skip]
fn plans_match_recipe() -> syn::ItemFn {
    syn::parse_quote! {
        fn plans_match(actual: Option<&GeneralPlan>, selected: Option<&GeneralPlan>) -> bool {
            match (actual, selected) {
                (None, None) => true,
                (Some(actual_plan), Some(selected_plan)) => ptr::eq(actual_plan, selected_plan),
                _ => false,
            }
        }
    }
}

#[rustfmt::skip]
fn initial_admission_recipe() -> syn::ItemFn {
    syn::parse_quote! {
        pub(super) fn admit_execution(ctx: &AuctionContext<'_>, plan: &AuctionPlan)
            -> Result<(), AuctionError> {
            if !plans_match(
                plan.general_plan(),
                ctx.modules.and_then(|input| input.selection().general),
            ) { return Err(unavailable()); }
            if let Some(input) = ctx.modules {
                input.resources().admit_execution(input.selection())
                    .map_err(|_error| unavailable())?;
                let receipt = ctx.projection_reservation.ok_or_else(unavailable)?;
                if ctx.construction_limits.is_none() || ctx.response_reservation.is_none() {
                    return Err(unavailable());
                }
                if ((!input.selection().enrichment.is_empty() || !input.selection().analytics.is_empty())
                    && ctx.host_restrictions.is_none()
                    && input.selection().general.is_none_or(|general| {
                        [GeneralStage::ProcessedAuctionRequest, GeneralStage::BidderRequest,
                         GeneralStage::RawBidderResponse, GeneralStage::AllProcessedBidResponses,
                         GeneralStage::AuctionResponse,].iter().all(|stage| general.for_stage(*stage).is_empty())
                    }))
                    || (!input.selection().enrichment.is_empty()
                        && (ctx.fanout.module_transport().is_none() || input.request_timing().is_none()))
                { return Err(unavailable()); }
                receipt.ensure_capacity(ChargeKind::Projection,
                    input.resources().catalog_costs().context_per_auction_bytes,)?;
            }
            Ok(())
        }
    }
}

fn processed_enrichment_gate(block: &syn::Block, modules: &syn::File) -> Result<(), Refusal> {
    let anchor = context_anchor(super::SourceRole::ExchangeRun, "run_auction");
    prefix(block, anchor, request_prefix_recipe())?;
    request_helper_recipes(modules).map_err(|_error| shape(anchor.owner))
}

fn request_prefix_recipe() -> syn::Block {
    let mut block: syn::Block = syn::parse_quote!({});
    for fragment in [
        run_identity_prefix_gate(),
        live_identity_gate(),
        module_request_start_recipe(),
        module_rejection_recipe(),
        module_request_end_recipe(),
        sampled_identity_gate(),
        materialization_identity_gate(),
    ] {
        block.stmts.extend(fragment.stmts);
    }
    block
}

fn request_helper_recipes(modules: &syn::File) -> Result<(), Refusal> {
    let unit = CallerUnit::ExchangeModules;
    module_handoff_enums(modules)
        .inspect_err(|_error| super::source_refusal("caller/module_enums", None))?;
    module_free_recipe(modules, unit, "capture_host", &capture_host_recipe())
        .inspect_err(|_error| super::source_refusal("caller/module_capture_host", None))?;
    module_free_recipe(
        modules,
        unit,
        "general_host_answer_missing",
        &general_host_answer_missing_recipe(),
    )?;
    module_free_recipe(
        modules,
        unit,
        "retain_general_receivers",
        &retain_receivers_recipe(),
    )
    .inspect_err(|_error| super::source_refusal("caller/module_retain_receivers", None))?;
    module_free_recipe(
        modules,
        unit,
        "log_dispatch_refusal",
        &dispatch_log_recipe(),
    )
    .inspect_err(|_error| super::source_refusal("caller/module_dispatch_log", None))?;
    module_free_recipe(
        modules,
        unit,
        "account_debug_warning",
        &account_debug_warning_recipe(),
    )
    .inspect_err(|_error| super::source_refusal("caller/module_debug_warning", None))?;
    module_impl_recipe(modules, unit, &host_window_recipe())
        .inspect_err(|_error| super::source_refusal("caller/module_host_window", None))?;
    module_impl_recipe(modules, unit, &snapshot_recipe())
        .inspect_err(|_error| super::source_refusal("caller/module_host_snapshot", None))?;
    module_impl_recipe(modules, unit, &snapshot_reader_recipe())
        .inspect_err(|_error| super::source_refusal("caller/module_host_reader", None))?;
    module_impl_recipe(modules, unit, &request_output_recipe())
        .inspect_err(|_error| super::source_refusal("caller/module_request_output", None))?;
    module_impl_recipe(modules, unit, &enrichment_construction_handoff_recipe())
        .inspect_err(|_error| super::source_refusal("caller/module_construction", None))?;
    module_free_recipe(
        modules,
        unit,
        "host_request_cutoff",
        &host_request_cutoff_recipe(),
    )
    .inspect_err(|_error| super::source_refusal("caller/module_host_cutoff", None))?;
    module_free_recipe(
        modules,
        unit,
        "finish_enrichment",
        &finish_enrichment_recipe(),
    )
    .inspect_err(|_error| super::source_refusal("caller/module_finish_enrichment", None))
}

#[rustfmt::skip]
fn general_host_answer_missing_recipe() -> syn::ItemFn {
    syn::parse_quote! {
fn general_host_answer_missing(input: &RequestModuleInput<'_, '_, '_>) -> bool {
    let Some(host) = input.host else {
        return false;
    };
    input.plan.general_plan().is_some_and(|plan| {
        [
            GeneralStage::ProcessedAuctionRequest,
            GeneralStage::BidderRequest,
            GeneralStage::RawBidderResponse,
            GeneralStage::AllProcessedBidResponses,
            GeneralStage::AuctionResponse,
        ]
        .iter()
        .flat_map(|stage| plan.for_stage(*stage))
        .any(|owner| {
            host.module_restrictions(Component::General(owner.key))
                .is_none()
        })
    })
}
    }
}

#[rustfmt::skip]
fn retain_receivers_recipe() -> syn::ItemFn {
    syn::parse_quote! {
        pub(super) fn retain_general_receivers(
            general: Option<&mut GeneralExecution<'_, '_>>,
            original: Option<&OriginalModuleScope>,
            survivors: &[BidderName],
        ) -> Result<(), AuctionError> {
            let Some(driver) = general else { return Ok(()); };
            let scope = original.ok_or_else(invalid_scope)?;
            driver.retain_receivers(|index| {
                scope.receivers.get(index)
                    .is_some_and(|name| survivors.binary_search(name).is_ok())
            });
            Ok(())
        }
    }
}

#[rustfmt::skip]
fn dispatch_log_recipe() -> syn::ItemFn {
    syn::parse_quote! {
        pub(super) fn log_dispatch_refusal(
            reason: ModuleTimingError,
            clock: &dyn Clock,
            deadline: AuctionDeadline,
        ) {
            if clock.now_monotonic() >= deadline.deadline_at { return; }
            let diagnostic = match reason {
                ModuleTimingError::ConstructionAllowanceExceeded => {
                    "enrichment_construction_allowance_exceeded"
                }
            ModuleTimingError::WindowUnavailable => return,
                ModuleTimingError::Expired
                | ModuleTimingError::InvalidSettings
                | ModuleTimingError::ClockRegressed
                | ModuleTimingError::AdvertisedWindowExceeded => "enrichment_dispatch_window_unavailable",
            };
            log::warn!(target: "auctioneer::modules", "{diagnostic}");
        }
    }
}

#[rustfmt::skip]
fn account_debug_warning_recipe() -> syn::ItemFn {
    syn::parse_quote! {
        pub(super) fn account_debug_warning(
            permission: DebugPermission,
            bookkeeping: &mut BookkeepingBudget,
            warnings: &mut Vec<ErrorEntry>,
        ) -> Result<(), AuctionError> {
            if permission == DebugPermission::AccountDenied {
                bookkeeping.warning("debug disabled for account")?;
                warnings.push(account_denied_warning());
            }
            Ok(())
        }
    }
}

fn module_handoff_enums(modules: &syn::File) -> Result<(), Refusal> {
    let expected: [syn::ItemEnum; 2] = [
        syn::parse_quote! {
            #[derive(Debug)]
            enum HostReadFailure { WindowUnavailable, ClockRegressed, SyncDurationExceeded, }
        },
        syn::parse_quote! {
            pub(super) enum EnrichmentConstruction {
                Skipped, Ready(EnrichedConstruction), WindowUnavailable,
            }
        },
    ];
    let owner = Owner::Caller(CallerUnit::ExchangeModules);
    for recipe in expected {
        let mut declarations = modules.items.iter().filter_map(|declaration| {
            let syn::Item::Enum(enumeration) = declaration else {
                return None;
            };
            (enumeration.ident == recipe.ident).then_some(enumeration)
        });
        let mut actual = declarations.next().ok_or_else(|| shape(owner))?.clone();
        if declarations.next().is_some() {
            return Err(shape(owner));
        }
        actual
            .attrs
            .retain(|attribute| !attribute.path().is_ident("doc"));
        same(owner, &actual, &recipe)?;
    }
    Ok(())
}

#[rustfmt::skip]
fn host_request_cutoff_recipe() -> syn::ItemFn {
    syn::parse_quote! {
        fn host_request_cutoff(
            window: &HostReadWindow<'_>, deadline: MonotonicInstant,
            request_timing: Option<ModuleRequestTiming>, enrichment: bool,
        ) -> Option<MonotonicInstant> {
            let timing = request_timing?;
            let allowance = Duration::from_millis(timing.construction_allowance_ms);
            let reserved = if enrichment { allowance.checked_mul(2)? } else { allowance };
            request_stage_cutoff(deadline, window.last,
                Duration::from_millis(timing.minimum_bidder_window_ms), reserved,).ok()
        }
    }
}

#[rustfmt::skip]
fn enrichment_construction_handoff_recipe() -> syn::ItemImpl {
    syn::parse_quote! {
        impl EnrichmentConstruction {
            pub(super) fn permits_construction(&self) -> bool {
                !matches!(self, Self::WindowUnavailable)
            }
            pub(super) fn for_bidders(&self, original: &TmaxResolution) -> TmaxResolution {
                TmaxResolution {
                    bidder_visible_tmax_ms: match self {
                        Self::Ready(stamp) => stamp.bidder_visible_tmax_ms(),
                        Self::Skipped | Self::WindowUnavailable => original.bidder_visible_tmax_ms,
                    },
                    deadline: original.deadline,
                }
            }
            pub(super) fn check_dispatch(
                self,
                now: MonotonicInstant,
                has_calls: bool,
            ) -> Result<(), ModuleTimingError> {
                match self {
                    Self::Ready(stamp) if has_calls => stamp.check_dispatch(now).map(|_tmax| ()),
                    Self::Skipped | Self::Ready(_) => Ok(()),
                    Self::WindowUnavailable => Err(ModuleTimingError::WindowUnavailable),
                }
            }
        }
    }
}

fn enriched_tmax_gate(
    block: &syn::Block,
    modules: &syn::File,
    timing: &syn::File,
) -> Result<(), Refusal> {
    processed_enrichment_gate(block, modules)?;
    module_function_group(
        modules,
        CallerUnit::ExchangeModules,
        &policy_rejection_recipe(),
    )?;
    terminal_read_handoffs(block)?;
    let anchor = context_anchor(super::SourceRole::ExchangeRun, "run_auction");
    timing_recipes(timing)
        .map_err(|_error| shape(anchor.owner))
        .inspect_err(|_error| super::source_refusal("caller/module_timing", None))?;
    dispatch_fence_recipe(block)
        .inspect_err(|_error| super::source_refusal("caller/module_dispatch_fence", None))
}

#[derive(Default)]
struct ModuleTerminalLiterals(Vec<syn::ExprStruct>);

impl syn::visit_mut::VisitMut for ModuleTerminalLiterals {
    fn visit_expr_struct_mut(&mut self, expression: &mut syn::ExprStruct) {
        if expression.path.is_ident("ModuleTerminal") {
            self.0.push(expression.clone());
        }
        syn::visit_mut::visit_expr_struct_mut(self, expression);
    }
}

fn terminal_read_handoffs(block: &syn::Block) -> Result<(), Refusal> {
    let owner = Owner::Context(super::SourceRole::ExchangeRun);
    let mut terminals = ModuleTerminalLiterals::default();
    let mut inspected = block.clone();
    syn::visit_mut::VisitMut::visit_block_mut(&mut terminals, &mut inspected);
    // Five early exits and the ordinary completed-auction handoff.
    if terminals.0.len() != 6 {
        return Err(shape(owner));
    }
    for (index, actual) in terminals.0.iter().enumerate() {
        let reads: syn::Expr = if index == 0 {
            syn::parse_quote!(request_modules.reads)
        } else {
            syn::parse_quote!(general_reads)
        };
        let rejected = index == 0;
        let expected: syn::ExprStruct = syn::parse_quote! {
            ModuleTerminal {
                privacy: &privacy,
                reads: #reads,
                host: frozen_module_host,
                receivers: analytics_receivers.as_ref(),
                general_rejected: #rejected,
            }
        };
        same(owner, actual, &expected)?;
    }
    Ok(())
}

fn timing_recipes(file: &syn::File) -> Result<(), Refusal> {
    let mut expected: syn::File = syn::parse_quote! {
        use auctioneer_runtime::MonotonicInstant;
        use std::time::Duration;
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub enum ModuleTimingError {
            Expired, InvalidSettings, WindowUnavailable, ClockRegressed,
            ConstructionAllowanceExceeded, AdvertisedWindowExceeded,
        }
        #[must_use = "check the original batch stamp immediately before dispatch"]
        pub struct EnrichedConstruction {
            deadline: MonotonicInstant, started_at: MonotonicInstant,
            construction_allowance: Duration, bidder_visible_tmax_ms: u32,
        }
    };
    expected.items.push(syn::Item::Fn(stage_cutoff_recipe()));
    expected
        .items
        .push(syn::Item::Impl(enriched_construction_recipe()));
    expected
        .items
        .push(syn::Item::Fn(analytics_deadline_recipe()));
    expected.items.extend(timing_remaining_recipe().items);
    module_production_recipe(file, CallerUnit::ExchangeModuleTiming, &expected)
}

#[rustfmt::skip]
fn stage_cutoff_recipe() -> syn::ItemFn {
    syn::parse_quote! {
        pub fn request_stage_cutoff(
            deadline: MonotonicInstant, now: MonotonicInstant,
            minimum_bidder_window: Duration, construction_allowance: Duration,
        ) -> Result<MonotonicInstant, ModuleTimingError> {
            let remaining = request_time(deadline, now, minimum_bidder_window, construction_allowance)?;
            let stage_window = remaining.checked_sub(minimum_bidder_window)
                .and_then(|window| window.checked_sub(construction_allowance))
                .filter(|window| !window.is_zero()).ok_or(ModuleTimingError::WindowUnavailable)?;
            now.checked_add(stage_window).ok_or(ModuleTimingError::WindowUnavailable)
        }
    }
}

#[rustfmt::skip]
fn enriched_construction_recipe() -> syn::ItemImpl {
    syn::parse_quote! {
        impl EnrichedConstruction {
            pub fn at_entry(
                deadline: MonotonicInstant, now: MonotonicInstant,
                minimum_bidder_window: Duration, construction_allowance: Duration,
                existing_bidder_visible_tmax_ms: u32,
            ) -> Result<Self, ModuleTimingError> {
                let remaining = request_time(deadline, now, minimum_bidder_window, construction_allowance)?;
                let bidder_window = remaining.checked_sub(construction_allowance)
                    .filter(|window| *window >= minimum_bidder_window)
                    .ok_or(ModuleTimingError::WindowUnavailable)?;
                let capped_ms = bidder_window.as_millis()
                    .min(u128::from(existing_bidder_visible_tmax_ms));
                let bidder_visible_tmax_ms = u32::try_from(capped_ms)
                    .map_err(|_error| ModuleTimingError::WindowUnavailable)?;
                if bidder_visible_tmax_ms == 0 { return Err(ModuleTimingError::WindowUnavailable); }
                Ok(Self { deadline, started_at: now, construction_allowance, bidder_visible_tmax_ms, })
            }
            #[must_use]
            pub fn bidder_visible_tmax_ms(&self) -> u32 { self.bidder_visible_tmax_ms }
            pub fn check_dispatch(self, now: MonotonicInstant) -> Result<u32, ModuleTimingError> {
                let remaining = remaining_time(self.deadline, now)?;
                let elapsed = now.checked_duration_since(self.started_at)
                    .ok_or(ModuleTimingError::ClockRegressed)?;
                if elapsed > self.construction_allowance {
                    return Err(ModuleTimingError::ConstructionAllowanceExceeded);
                }
                if Duration::from_millis(u64::from(self.bidder_visible_tmax_ms)) > remaining {
                    return Err(ModuleTimingError::AdvertisedWindowExceeded);
                }
                Ok(self.bidder_visible_tmax_ms)
            }
        }
    }
}

#[rustfmt::skip]
fn analytics_deadline_recipe() -> syn::ItemFn {
    syn::parse_quote! {
        pub fn analytics_deadline(
            completed_at: MonotonicInstant, host_deadline: MonotonicInstant, total_lifetime: Duration,
        ) -> Result<MonotonicInstant, ModuleTimingError> {
            let host_remaining = remaining_time(host_deadline, completed_at)?;
            if total_lifetime.is_zero() { return Err(ModuleTimingError::InvalidSettings); }
            completed_at.checked_add(total_lifetime.min(host_remaining))
                .ok_or(ModuleTimingError::WindowUnavailable)
        }
    }
}

#[rustfmt::skip]
fn timing_remaining_recipe() -> syn::File {
    syn::parse_quote! {
        fn remaining_time(deadline: MonotonicInstant, now: MonotonicInstant,)
            -> Result<Duration, ModuleTimingError> {
            deadline.checked_duration_since(now).filter(|remaining| !remaining.is_zero())
                .ok_or(ModuleTimingError::Expired)
        }
        fn request_time(
            deadline: MonotonicInstant, now: MonotonicInstant,
            minimum_bidder_window: Duration, construction_allowance: Duration,
        ) -> Result<Duration, ModuleTimingError> {
            let remaining = remaining_time(deadline, now)?;
            if minimum_bidder_window.is_zero() || construction_allowance.is_zero() {
                return Err(ModuleTimingError::InvalidSettings);
            }
            Ok(remaining)
        }
    }
}

#[derive(Default)]
struct ModuleTimingBindings {
    names: Vec<syn::Ident>,
}

impl visit_mut::VisitMut for ModuleTimingBindings {
    fn visit_pat_ident_mut(&mut self, i: &mut syn::PatIdent) {
        self.names.push(i.ident.clone());
        visit_mut::visit_pat_ident_mut(self, i);
    }
}

fn dispatch_fence_recipe(block: &syn::Block) -> Result<(), Refusal> {
    let owner = Owner::Context(super::SourceRole::ExchangeRun);
    let mut syntax = block.clone();
    let mut bindings = ModuleTimingBindings::default();
    bindings.visit_block_mut(&mut syntax);
    for name in ["deadline", "enriched_construction"] {
        if bindings.names.iter().filter(|ident| *ident == name).count() != 1 {
            return Err(shape(owner));
        }
    }
    let expected = dispatch_pair_recipe();
    let first = expected.stmts.first().ok_or_else(|| shape(owner))?;
    let matches = block
        .stmts
        .windows(expected.stmts.len())
        .filter(|window| {
            window
                .first()
                .is_some_and(|statement| tokens(statement) == tokens(first))
        })
        .collect::<Vec<_>>();
    let [actual] = matches.as_slice() else {
        return Err(shape(owner));
    };
    let supported = &expected.stmts;
    same(owner, &quote!(#(#actual)*), &quote!(#(#supported)*))
}

#[rustfmt::skip]
fn dispatch_pair_recipe() -> syn::Block {
    syn::parse_quote! {{
        if let Err(reason) =
            enriched_construction.check_dispatch(ctx.clock.now_monotonic(), !calls.is_empty())
        {
            modules::log_dispatch_refusal(reason, ctx.clock, deadline);
            capped.retain(|pbr| {
                !modules::policy_rejected(module_scope.as_deref(), &receiver_warnings, &pbr.bidder)
            });
            debug.discard_unsent(&mut bundles);
            drop(calls);
            drop(slots);
            let response = short_circuit_tmax_expired(
                underlying,
                &capped,
                &[],
                &[],
                bundles,
                construction_diagnostics,
                seatnonbid,
                bidder_visible_tmax_ms,
                auction_timestamp_ms,
                ctx.features,
                prebid_warnings,
            );
            return finish_outcome(
                underlying,
                ctx,
                aliases,
                response,
                None,
                debug,
                ModuleTerminal {
                    privacy: &privacy,
                    reads: general_reads,
                    host: frozen_module_host,
                    receivers: analytics_receivers.as_ref(),
                    general_rejected: false,
                },
            );
        }
        let results = if calls.is_empty() { Vec::new() } else {
            ctx.fanout.send_all(calls, deadline).await.map_err(|err| match err {
                FanoutInternalError::NoOutboundCapability => AuctionError::FanoutUnavailable,
                FanoutInternalError::Internal(msg) => AuctionError::Internal(msg),
                FanoutInternalError::BatchContractViolation { .. } => {
                    AuctionError::Internal("outbound batch contract violation".to_owned())
                }
            })?
        };
    }}
}

#[rustfmt::skip]
fn policy_rejection_recipe() -> syn::File {
    syn::parse_quote! {
    pub(super) fn policy_rejected(
        scope: Option<&OriginalModuleScope>,
        warnings: &[GeneralWarning],
        bidder: &BidderName,
    ) -> bool {
        scope.is_some_and(|original| {
            warnings.iter().any(|warning| {
                warning.kind == GeneralWarningKind::PreDispatchDrop
                    && warning.receiver_index
                        .and_then(|index| original.receivers.get(index))
                        == Some(bidder)
            })
        })
    }
    }
}

fn receiver_module_gate(
    block: &syn::Block,
    receiver: &syn::Block,
    sink: &syn::Block,
) -> Result<(), Refusal> {
    let owner = Owner::Context(super::SourceRole::ExchangeRun);
    let mut expected = request_key_prefix_gate();
    expected.stmts.extend(request_key_suffix_gate().stmts);
    same(owner, block, &expected)?;
    same(owner, receiver, &receiver_invocation_recipe())?;
    same(owner, sink, &bidder_sink_recipe())
}

fn core_gates(matched: &[Matched], parsed: &ParsedSources) -> Result<(), Refusal> {
    use CallerUnit::{CorePrepare, ImplicitFill, NormalizedPrepare};
    exact_body(
        matched,
        caller_anchor(CorePrepare, "prepare_auction"),
        &prepare_gate(),
    )?;
    exact_body(
        matched,
        caller_anchor(CorePrepare, "admit_input"),
        &admission_gate(),
    )?;
    exact_body(
        matched,
        caller_anchor(NormalizedPrepare, "prepare"),
        &normalization_gate(),
    )?;
    exact_body(
        matched,
        caller_anchor(ImplicitFill, "run"),
        &implicit_gate(),
    )?;
    let anchor = caller_anchor(CorePrepare, "prepare_state");
    qualified_module_admission_gate(
        body(matched, anchor)?,
        body(matched, caller_anchor(CorePrepare, "validate_modules"))?,
        body(matched, caller_anchor(CorePrepare, "prepare_modules"))?,
        parsed.file(Owner::Caller(CallerUnit::ExchangeModules))?,
    )?;
    checked_plan_boundary(parsed)?;
    module_seam_bindings(parsed)
}

fn normalization_limits_gate() -> syn::Block {
    syn::parse_quote! {{
        PrepareLimits {
            max_impressions: u32::from(
                limits.max_impressions_per_auction.min(MAX_AUCTION_IMPRESSIONS),
            ),
            max_copied_header_bytes: limits.max_copied_header_bytes,
        }
    }}
}

fn construction_limits_gate() -> syn::Block {
    syn::parse_quote! {{
        let limits = &self.inputs.limits;
        normalized_construction_limits(
            u64::from(limits.max_parsed_nodes),
            limits.inbound_request_bytes,
            u64::from(limits.max_copied_header_bytes),
            self.inputs.construction_costs,
        )
    }}
}

fn normalized_construction_gate() -> syn::Block {
    syn::parse_quote! {{
        let max_nodes = input_nodes.checked_add(NORMALIZATION_IMPLICIT_NODES)
            .ok_or(ResourceError::CapacityOverflow)?;
        let max_serialized_bytes =
            normalization_wire_allowance(inbound_bytes, copied_header_bytes, input_nodes)
                .map_err(|_error| ResourceError::CapacityOverflow)?;
        Ok(RequestConstructionLimits {
            max_nodes, max_serialized_bytes,
            reusable_scratch_bytes: costs.reusable_scratch_bytes,
            retained_per_scope_bytes: costs.retained_per_scope_bytes,
        })
    }}
}

fn scoped_construction_gate() -> syn::Block {
    syn::parse_quote! {{
        Ok(Self {
            max_nodes: self.max_nodes.checked_add(u64::from(nodes))
                .ok_or(auctioneer_runtime::ResourceError::CapacityOverflow)?,
            max_serialized_bytes: self.max_serialized_bytes.checked_add(bytes)
                .ok_or(auctioneer_runtime::ResourceError::CapacityOverflow)?,
            reusable_scratch_bytes: self.reusable_scratch_bytes,
            retained_per_scope_bytes: self.retained_per_scope_bytes,
        })
    }}
}

fn scoped_ensure_gate() -> syn::Block {
    syn::parse_quote! {{
        let refuse = || crate::AuctionError::Internal("request construction limit exceeded".into());
        preflight(request, self.max_nodes, MAX_CONSTRUCTION_DEPTH).map_err(|_error| refuse())?;
        let bytes = serialized_json_bytes(request).map_err(|_error| refuse())?;
        if bytes > self.max_serialized_bytes { return Err(refuse()); }
        Ok(())
    }}
}

fn storage_gates(matched: &[Matched]) -> Result<(), Refusal> {
    use CallerUnit::{CoreServices, ExchangeContext};
    exact_body(
        matched,
        caller_anchor(CoreServices, "AuctionResourceProfile::construction_limits"),
        &construction_limits_gate(),
    )?;
    exact_body(
        matched,
        caller_anchor(CoreServices, "normalized_construction_limits"),
        &normalized_construction_gate(),
    )?;
    exact_body(
        matched,
        caller_anchor(
            ExchangeContext,
            "RequestConstructionLimits::with_supplement",
        ),
        &scoped_construction_gate(),
    )?;
    exact_body(
        matched,
        caller_anchor(ExchangeContext, "RequestConstructionLimits::ensure"),
        &scoped_ensure_gate(),
    )
}

fn clamp_gate() -> syn::Block {
    syn::parse_quote! {{
        let limits = &mut host.resource_limits;
        limits.max_bidders_per_auction = limits.max_bidders_per_auction
            .min(usize::try_from(boot.max_bidders_per_auction).unwrap_or(usize::MAX));
        limits.max_outbound_requests = limits.max_outbound_requests
            .min(usize::try_from(boot.max_outbound_requests).unwrap_or(usize::MAX));
        limits.max_bidder_response_bytes = limits.max_bidder_response_bytes
            .min(usize::try_from(boot.max_decoded_bytes).unwrap_or(usize::MAX));
        limits.max_outbound_raw_bytes = limits.max_outbound_raw_bytes.min(boot.max_outbound_raw_bytes);
        limits.max_outbound_request_bytes = limits.max_outbound_request_bytes.min(boot.max_outbound_request_bytes);
        limits.max_transport_bytes = limits.max_transport_bytes.min(boot.max_transport_bytes);
        limits.max_decoded_bytes = limits.max_decoded_bytes.min(boot.max_decoded_bytes);
        limits.max_parsed_nodes = limits.max_parsed_nodes.min(boot.max_parsed_nodes);
    }}
}

fn policy_gates(matched: &[Matched]) -> Result<(), Refusal> {
    exact_body(
        matched,
        caller_anchor(CallerUnit::PolicyResolve, "clamp_host_to_boot"),
        &clamp_gate(),
    )?;
    exact_body(
        matched,
        caller_anchor(CallerUnit::PolicyHost, "resolve_policy_host"),
        &syn::parse_quote! {{
            let mut host = requested_policy_host(product, &policy.host);
            clamp_host_to_boot(&mut host, funded);
            host
        }},
    )?;
    let anchor = caller_anchor(CallerUnit::PolicyHost, "requested_policy_host");
    let block = body(matched, anchor)?;
    prefix(
        block,
        anchor,
        syn::parse_quote! {{
            let mut host = product.clone();
            apply_resource_overrides(&mut host.resource_limits, &overlay.resource_limits);
        }},
    )?;
    let expected = syn::Stmt::Expr(syn::parse_quote!(host), None);
    same(
        anchor.owner,
        block.stmts.last().ok_or_else(|| shape(anchor.owner))?,
        &expected,
    )
}

fn cap_gate() -> syn::Block {
    syn::parse_quote! {{
        if cap == 0 || per_bidder.len() <= cap { return (per_bidder, vec![]); }
        let dropped = per_bidder.split_off(cap);
        let drops = dropped.into_iter().map(|entry| BidderCapDrop {
            bidder: bidder(entry), cap,
        }).collect();
        (per_bidder, drops)
    }}
}

fn scope_gate() -> syn::Block {
    syn::parse_quote! {{
        for pbr in per_bidder {
            if clock.now_monotonic() >= deadline_at { return Ok(false); }
            if let Some(scope_limits) = limits
                && let Err(error) = scope_limits.ensure(&pbr.request)
            {
                audit.start_scope();
                audit.fail_scope();
                return Err(error);
            }
            let decision = decisions.get(&pbr.bidder)
                .ok_or_else(|| AuctionError::Internal("missing survivor privacy decision".into()))?;
            let disclosure = receiver_scrub_decisions(decision);
            match limits {
                Some(scope_limits) => apply_classified_with_limits(
                    &mut pbr.request, disclosure, keep_bits, audit,
                    scope_limits.max_nodes, MAX_CONSTRUCTION_DEPTH,
                )?,
                None => apply_classified(&mut pbr.request, disclosure, keep_bits, audit)?,
            }
        }
        Ok(clock.now_monotonic() < deadline_at)
    }}
}

fn scope_recipes(parsed: &ParsedSources, matched: &[Matched]) -> Result<(), Refusal> {
    use super::SourceRole::ExchangeRun;
    let source = context_anchor(ExchangeRun, "scrub_bidder_requests");
    exact_body(matched, source, &scope_gate())?;
    imports(
        parsed,
        source.owner,
        &[
            ("BidderDecision", "auctioneer_privacy::BidderDecision"),
            (
                "AuctionPermissions",
                "auctioneer_privacy::AuctionPermissions",
            ),
            ("ScrubDecisions", "crate::scrub::ScrubDecisions"),
        ],
    )?;
    let expected: syn::ItemFn = syn::parse_quote! {
        fn receiver_scrub_decisions(decision: &BidderDecision) -> ScrubDecisions {
            let (pass_id, pass_geo) = match decision.gdpr {
                AuctionPermissions::AllowAll => (true, true),
                AuctionPermissions::Partial { pass_id, pass_geo, .. } => (pass_id, pass_geo),
                AuctionPermissions::DenyBidRequest => (false, false),
            };
            ScrubDecisions {
                pass_id: pass_id && decision.allow_host_ids,
                pass_geo,
                transmit_ufpd: decision.transmit_ufpd,
                transmit_precise_geo: decision.transmit_precise_geo,
                transmit_tid: decision.transmit_tid,
                ccpa: decision.ccpa,
                lmt: decision.lmt,
                coppa: decision.coppa,
            }
        }
    };
    let mut header = expected.clone();
    header.block.stmts.clear();
    let rule = free_rule(
        context_anchor(ExchangeRun, "receiver_scrub_decisions"),
        header.clone(),
    );
    let (_, actual) = match_free(parsed.file(source.owner)?, &rule, &header)?;
    same(source.owner, &actual, expected.block.as_ref())
}

#[rustfmt::skip]
fn run_identity_prefix_gate() -> syn::Block {
    syn::parse_quote! {{
        let underlying: &BidRequest = req;
        let debug_permission = DebugPermission::resolve(underlying, ctx.debug_requested, ctx.account.config);
        let max_calls = u32::try_from(ctx.host.resource_limits.max_outbound_requests).unwrap_or(u32::MAX);
        if let Some(limits) = ctx.construction_limits { limits.ensure(underlying)?; }
        modules::admit_execution(ctx, plan)?;
        let ResolvedPrivacy { context: mut privacy, projection, } = resolve_privacy(ctx, underlying, plan)?;
        let mut bundles: BTreeMap<BidderName, BidderResultBundle> = BTreeMap::new();
        let mut seatnonbid: BTreeMap<BidderName, Vec<NonBidRow>> = BTreeMap::new();
        let mut decisions = BTreeMap::new();
        let aliases = &plan.aliases.map;
        let mut participation = discover_participation(underlying, aliases, ctx.bidders,
            &plan.disabled_bidders, &plan.aliases.dropped_alias_names,)?;
        let mut disabled_bidder_warnings = participation.take_disabled_bidder_warnings();
        let return_all_bid_status = returnallbidstatus(underlying, ctx.features);
        let mut bookkeeping = BookkeepingBudget::new(ctx.host.resource_limits.max_outbound_raw_bytes,
            ctx.host.resource_limits.max_parsed_nodes,)?;
        bookkeeping.response(&underlying.id)?;
        underlying.imp.iter().try_for_each(|imp| bookkeeping.impression(&imp.id))?;
        for (bidder, indices) in participation.bidder_imps() {
            bookkeeping.bidder(bidder.as_str())?;
            bookkeeping.selection_names(bidder.as_str(), indices.len())?;
            if return_all_bid_status {
                for &index in indices {
                    let imp = underlying.imp.get(index).ok_or_else(|| {
                        AuctionError::Internal("grouped impression index out of bounds".into())
                    })?;
                    bookkeeping.nonbid(&imp.id)?;
                }
            }
        }
        for (bidder, _) in disabled_bidder_warnings.iter().chain(&plan.aliases.disabled_warnings) {
            bookkeeping.bidder(bidder.as_str())?;
        }
        disabled_bidder_warnings.extend(plan.aliases.disabled_warnings.iter().cloned());
        if let Some(receipt) = ctx.response_reservation {
            receipt.ensure_capacity(ChargeKind::Response,
                resource::with_debug(bookkeeping.retained_peak()?, max_calls)?,)?;
        }
    }}
}

#[rustfmt::skip]
fn live_identity_gate() -> syn::Block {
    syn::parse_quote! {{
        let mut live = Vec::new();
        for (bidder, indices) in participation.bidder_imps() {
            let base = aliases.bases.get(bidder).unwrap_or(bidder);
            let decision = cached_privacy_decision(&mut decisions, bidder, || {
                let mut decision = privacy.bidder_decision(base.as_str(), bidder.as_str());
                if let Some(source) = ctx.host_restrictions {
                    let ceilings = ctx.bidder_bindings
                        .binary_search_by_key(&base.as_str(), |binding| binding.bidder).ok()
                        .and_then(|index| ctx.bidder_bindings.get(index))
                        .filter(|binding| !binding.implementation.is_empty())
                        .map(|binding| source.restrictions(bidder.as_str(), binding.implementation))
                        .unwrap_or_default();
                    decision.restrict(ceilings);
                }
                decision
            });
            for &index in indices {
                let imp = underlying.imp.get(index).ok_or_else(|| {
                    AuctionError::Internal("grouped impression index out of bounds".into())
                })?;
                privacy_allows_bidder(&decision, bidder, &imp.id, &mut bundles,
                    &mut seatnonbid, return_all_bid_status,);
            }
            if decision.fetch_denial.is_none() { live.push(bidder.clone()); }
        }
    }}
}

#[rustfmt::skip]
fn sampled_identity_gate() -> syn::Block {
    syn::parse_quote! {{
        let sampled = apply_sampling(live, aliases, &plan.bidder_sample_rates, ctx.rng, &mut bundles,);
        let cap = ctx.host.resource_limits.max_bidders_per_auction.max(1);
        let (survivors, bidder_cap_drops) = apply_max_bidder_names(sampled, cap);
    }}
}

#[rustfmt::skip]
fn module_request_start_recipe() -> syn::Block {
    syn::parse_quote! {{
        let mut module_root = None;
        let (module_host, module_host_failed) = modules::capture_host(ctx, underlying);
        let frozen_module_host = module_host.as_ref()
            .map(|snapshot| -> &dyn HostRestrictionSource { snapshot });
        let mut analytics_receivers = modules::capture_analytics(ctx, &live)?;
        let mut request_modules = modules::RequestModuleOutput::new();
        let call_budget = CallBudget::new(max_calls);
        request_modules.run_general(
            &modules::RequestModuleInput {
                ctx, plan, request: underlying, privacy: &privacy,
                host: frozen_module_host, host_failed: module_host_failed,
            },
            &mut modules::RequestModuleState {
                root: &mut module_root, participation: &mut participation, live: &mut live,
                bookkeeping: &mut bookkeeping, bundles: &mut bundles,
            },
        )?;
    }}
}

#[rustfmt::skip]
fn module_rejection_recipe() -> syn::Block {
    syn::parse_quote! {{
        if let Some(resolved) = request_modules.rejection(ctx.clock) {
            let mut warnings = collect_prebid_warnings(req, &mut privacy, &mut bookkeeping)?;
            warnings.append(&mut request_modules.warnings);
            modules::account_debug_warning(debug_permission, &mut bookkeeping, &mut warnings)?;
            fold_prefanout_bookkeeping(
                BTreeMap::new(), disabled_bidder_warnings, Vec::new(), Vec::new(), &mut bundles,
            );
            if let Some(receipt) = ctx.response_reservation {
                receipt.ensure_capacity(
                    ChargeKind::Response,
                    resource::with_debug(bookkeeping.retained_peak()?, max_calls)?,
                )?;
            }
            let response = ResponseInput {
                bidder_visible_tmax_ms: resolved.bidder_visible_tmax_ms,
                auction_timestamp_ms: auction_timestamp(ctx), return_all_bid_status, seatnonbid,
                bundles, construction_diagnostics: BTreeMap::new(), prebid_errors: Vec::new(),
                prebid_warnings: warnings,
            };
            let debug = AuctionDebug {
                permission: debug_permission,
                capture: (debug_permission == DebugPermission::Allowed)
                    .then(|| Capture::new(max_calls)),
                deadline_at: resolved.deadline.deadline_at,
            };
            return finish_outcome(underlying, ctx, aliases, response, None, debug,
                ModuleTerminal {
                    privacy: &privacy, reads: request_modules.reads, host: frozen_module_host,
                    receivers: analytics_receivers.as_ref(), general_rejected: true,
                },
            )?.into_general_rejection();
        }
    }}
}

#[rustfmt::skip]
fn module_request_end_recipe() -> syn::Block {
    syn::parse_quote! {{
        if !live.is_empty() && underlying.site.is_some() {
        request_modules.enrich(
            &modules::RequestModuleInput {
                ctx, plan, request: underlying, privacy: &privacy,
                host: frozen_module_host, host_failed: module_host_failed,
            },
            &call_budget, &mut module_root, &mut bookkeeping,
        ).await?;
        }
        let modules::RequestModuleOutput {
            reads: general_reads, scope: module_scope, mut general, tmax: module_tmax,
            warnings: mut module_warnings, construction: enriched_construction, ..
        } = request_modules;
        let effective_request = module_root.as_deref().unwrap_or(underlying);
    }}
}

#[rustfmt::skip]
fn materialization_identity_gate() -> syn::Block {
    syn::parse_quote! {{
        modules::retain_general_receivers(general.as_deref_mut(), module_scope.as_deref(), &survivors)?;
        let grouped = capture_grouped_request(effective_request, participation)?;
        grouped.ensure_supplement_capacity(&survivors,
            ctx.host.resource_limits.max_parsed_nodes,
            usize::try_from(ctx.host.resource_limits.max_outbound_raw_bytes).unwrap_or(usize::MAX),)?;
        if let Some(receipt) = ctx.projection_reservation {
            let engine = construction_costs();
            let reusable_scratch_bytes = ctx.construction_limits
                .map_or(engine.reusable_scratch_bytes, |limits| {
                    limits.reusable_scratch_bytes.max(engine.reusable_scratch_bytes)
                });
            let retained_per_scope_bytes = ctx.construction_limits
                .map_or(engine.retained_per_scope_bytes, |limits| {
                    limits.retained_per_scope_bytes.max(engine.retained_per_scope_bytes)
                });
            let retained_growth = u64::try_from(survivors.len())
                .map_err(|_overflow| ResourceError::CapacityOverflow)?
                .checked_mul(retained_per_scope_bytes).ok_or(ResourceError::CapacityOverflow)?;
            let legacy_context = construction_diagnostic_costs(
                u32::try_from(survivors.len()).map_err(|_error| ResourceError::CapacityOverflow)?,
            ).context_per_auction_bytes;
            let complete_context = ctx.modules.map_or(legacy_context, |input| {
                input.resources().catalog_costs().context_per_auction_bytes
            });
            if complete_context < legacy_context {
                return Err(ResourceError::Exhausted { kind: ChargeKind::Projection, }.into());
            }
            let charge = grouped.projection_charge(&survivors)?
                .checked_add(retained_growth).ok_or(ResourceError::CapacityOverflow)?
                .checked_add(reusable_scratch_bytes)
                .and_then(|bytes| bytes.checked_add(complete_context))
                .ok_or(ResourceError::CapacityOverflow)?;
            receipt.ensure_capacity(ChargeKind::Projection, charge)?;
        }
        let mut capped = materialize_per_bidder(&grouped, &survivors, aliases,
            ctx.bidders, &plan.aliases.dropped_alias_names,)?;
        drop(survivors);
        drop(grouped);
        let mut prebid_warnings = collect_prebid_warnings(req, &mut privacy, &mut bookkeeping)?;
        prebid_warnings.append(&mut module_warnings);
        modules::account_debug_warning(debug_permission, &mut bookkeeping, &mut prebid_warnings)?;
        let mut bookkeeping_charge = bookkeeping.retained_peak()?;
        if let Some(receipt) = ctx.response_reservation {
            receipt.ensure_capacity(ChargeKind::Response,
                resource::with_debug(bookkeeping_charge, max_calls)?,)?;
        }
    }}
}

#[rustfmt::skip]
fn construction_identity_gate() -> syn::Block {
    syn::parse_quote! {{
        let resolved = match module_tmax {
            Some(resolved_module_tmax) => resolved_module_tmax,
            None => resolve_tmax(
                effective_request.tmax.and_then(|t| u64::try_from(t).ok()),
                ctx.host, ctx.request_start,
            )?.with_outer_deadline(ctx.outer_deadline),
        };
        let bidder_visible_tmax_ms = resolved.bidder_visible_tmax_ms;
        let construction_tmax = enriched_construction.for_bidders(&resolved);
        let deadline = resolved.deadline;
        let mut debug = AuctionDebug {
            permission: debug_permission,
            capture: (debug_permission == DebugPermission::Allowed).then(|| Capture::new(max_calls)),
            deadline_at: deadline.deadline_at,
        };
        let now = ctx.clock.now_monotonic();
        let remaining = deadline.deadline_at.saturating_duration_since(now);
        let auction_timestamp_ms = auction_timestamp(ctx);
        let scoped_limits = ctx.construction_limits.map(|limits| {
            limits.with_supplement(ctx.host.resource_limits.max_parsed_nodes,
                ctx.host.resource_limits.max_outbound_raw_bytes,)
        }).transpose()?;
        if remaining == Duration::ZERO || !scrub_bidder_requests(&mut capped, &decisions,
            ctx.account.config.ip_keep_bits(), audit, scoped_limits, ctx.clock, deadline.deadline_at,)?
        {
            let response = short_circuit_tmax_expired(underlying, &capped, &disabled_bidder_warnings,
                &bidder_cap_drops, bundles, BTreeMap::new(), seatnonbid, bidder_visible_tmax_ms,
                auction_timestamp_ms, ctx.features, prebid_warnings,);
            return finish_outcome(underlying, ctx, aliases, response, None, debug,
                ModuleTerminal {
                    privacy: &privacy, reads: general_reads, host: frozen_module_host,
                    receivers: analytics_receivers.as_ref(), general_rejected: false,
                },
            );
        }
        let gpc = underlying.regs.as_ref().and_then(|r| r.ext.as_ref())
            .and_then(|e| e.gpc.as_deref());
        let mut make_requests_output = MakeRequestsOutput {
            bidder_pairs: Vec::new(), bidder_pre_errors: BTreeMap::new(),
            construction_diagnostics: BTreeMap::new(), timing: BTreeMap::new(),
            budget: call_budget,
            outbound_drops: Vec::new(),
            schema_work: native_schema_work_budget(ctx.schema_scratch_bytes),
            module_warnings: Vec::new(), module_drops: Vec::new(),
        };
        for pbr in &mut capped {
            if !enriched_construction.permits_construction() { break; }
            if ctx.clock.now_monotonic() >= deadline.deadline_at { break; }
            let receiver_stage = modules::receiver_stage(
                general.as_deref_mut(), module_scope.as_deref(), plan, underlying,
                &pbr.bidder, &decisions, ctx.account.config.ip_keep_bits(),
            )?;
            run_make_requests(ctx, effective_request, pbr, gpc, &construction_tmax, projection,
                &mut make_requests_output, receiver_stage,
            ).await;
        }
    }}
}

fn run_locals(matched: &[Matched], parsed: &ParsedSources) -> Result<(), Refusal> {
    let anchor = context_anchor(super::SourceRole::ExchangeRun, "run_auction");
    let block = body(matched, anchor)?;
    let handoffs = block
        .stmts
        .iter()
        .enumerate()
        .filter_map(|(ordinal, statement)| {
            if let syn::Stmt::Expr(syn::Expr::Call(call), Some(_)) = statement
                && matches!(call.func.as_ref(), syn::Expr::Path(path)
                    if path.qself.is_none() && path.path.is_ident("fold_prefanout_bookkeeping"))
            {
                Some(ordinal)
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    let [end] = handoffs.as_slice() else {
        return Err(shape(anchor.owner));
    };
    let actual = block
        .stmts
        .get(..=*end)
        .ok_or_else(|| shape(anchor.owner))?;
    let expected = [
        run_identity_prefix_gate(),
        live_identity_gate(),
        module_request_start_recipe(),
        module_rejection_recipe(),
        module_request_end_recipe(),
        sampled_identity_gate(),
        materialization_identity_gate(),
        construction_identity_gate(),
        syn::parse_quote!({
            let MakeRequestsOutput {
                bidder_pairs,
                bidder_pre_errors,
                construction_diagnostics,
                mut timing,
                outbound_drops,
                module_warnings: receiver_warnings,
                module_drops,
                ..
            } = make_requests_output;
            drop(decisions);
            modules::receiver_warnings(
                module_scope.as_deref(),
                &receiver_warnings,
                module_drops,
                &mut bookkeeping,
                &mut bundles,
                &mut prebid_warnings,
            )?;
            bookkeeping_charge = bookkeeping.retained_peak()?;
            fold_prefanout_bookkeeping(
                bidder_pre_errors,
                disabled_bidder_warnings,
                bidder_cap_drops,
                outbound_drops,
                &mut bundles,
            );
        }),
    ]
    .into_iter()
    .flat_map(|fragment| fragment.stmts)
    .collect::<Vec<_>>();
    // Cover the intervening statements too: aliases, shadows and duplicate
    // scopes must not hide between individually matched locals.
    same(
        anchor.owner,
        &quote::quote!(#(#actual)*),
        &quote::quote!(#(#expected)*),
    )
    .inspect_err(|_error| super::source_refusal("caller/run_prefix", None))?;
    construction_reference_profile(block, anchor.owner)
        .inspect_err(|_error| super::source_refusal("caller/construction_reference", None))?;
    enriched_tmax_gate(
        block,
        parsed.file(Owner::Caller(CallerUnit::ExchangeModules))?,
        parsed.file(Owner::Caller(CallerUnit::ExchangeModuleTiming))?,
    )
}

#[derive(Default)]
struct ConstructionReferences {
    names: Vec<syn::Ident>,
    unsupported: bool,
}

impl visit_mut::VisitMut for ConstructionReferences {
    fn visit_ident_mut(&mut self, i: &mut syn::Ident) {
        if i.unraw() == "run_make_requests" {
            self.names.push(i.clone());
        }
    }

    fn visit_macro_mut(&mut self, i: &mut syn::Macro) {
        // Closed literal payloads only; an opaque macro could hide a reference.
        let allowed = [quote!(vec![tmax_expired_error()]), quote!(vec![])];
        if !allowed.iter().any(|literal| tokens(literal) == tokens(i)) {
            self.unsupported = true;
        }
    }

    fn visit_attribute_mut(&mut self, i: &mut syn::Attribute) {
        self.unsupported = true;
        visit_mut::visit_attribute_mut(self, i);
    }

    fn visit_item_mut(&mut self, i: &mut syn::Item) {
        self.unsupported = true;
        visit_mut::visit_item_mut(self, i);
    }

    fn visit_expr_mut(&mut self, i: &mut syn::Expr) {
        if matches!(i, syn::Expr::Verbatim(_)) {
            self.unsupported = true;
        }
        visit_mut::visit_expr_mut(self, i);
    }

    fn visit_type_mut(&mut self, i: &mut syn::Type) {
        if matches!(i, syn::Type::Verbatim(_)) {
            self.unsupported = true;
        }
        visit_mut::visit_type_mut(self, i);
    }
}

fn construction_reference_profile(block: &syn::Block, owner: Owner) -> Result<(), Refusal> {
    let mut syntax = block.clone();
    let mut references = ConstructionReferences::default();
    references.visit_block_mut(&mut syntax);
    if references.unsupported || references.names.len() != 1 {
        return Err(shape(owner));
    }
    // The exact prefix above contains that one reference. This is not a
    // transitive non-reentry or general Rust-resolution certificate.
    Ok(())
}

#[rustfmt::skip]
fn identity_helper_gates(matched: &[Matched]) -> Result<(), Refusal> {
    use super::SourceRole::{ExchangeRun, ExchangeSplit};
    for (anchor, expected) in [
        (
            context_anchor(ExchangeSplit, "GroupedBidders::bidder_imps"),
            syn::parse_quote!({ &self.per_bidder_imps }),
        ),
        (
            context_anchor(ExchangeSplit, "BidderParticipation::bidder_imps"),
            syn::parse_quote!({ &self.per_bidder_imps }),
        ),
        (
            context_anchor(ExchangeSplit, "BidderParticipation::take_disabled_bidder_warnings"),
            syn::parse_quote!({ mem::take(&mut self.disabled_bidder_warnings) }),
        ),
        (
            caller_anchor(CallerUnit::BidderTypes, "BidderName::new"),
            syn::parse_quote!({ Self(name.into()) }),
        ),
        (
            caller_anchor(CallerUnit::BidderTypes, "BidderName::as_str"),
            syn::parse_quote!({ &self.0 }),
        ),
        (
            context_anchor(ExchangeRun, "apply_sampling"),
            syn::parse_quote!({
                let mut kept = Vec::with_capacity(names.len());
                for bidder in names {
                    let base = aliases.bases.get(&bidder).unwrap_or(&bidder);
                    let rate = overrides
                        .get(&bidder)
                        .or_else(|| overrides.get(base))
                        .copied();
                    match rate {
                        Some(r) if !should_keep(r, rng) => {
                            bundles.entry(bidder).or_default();
                        }
                        _ => kept.push(bidder),
                    }
                }
                kept
            }),
        ),
        (
            context_anchor(ExchangeRun, "record_construction_outcome"),
            syn::parse_quote!({
                if !outcome.diagnostics.is_empty() {
                    out.construction_diagnostics
                        .insert(bidder.clone(), outcome.diagnostics);
                }
                if outcome.rejected_call_count > 0 {
                    out.outbound_drops.push(OutboundCapDrop {
                        bidder: bidder.clone(),
                        dropped_count: usize::try_from(outcome.rejected_call_count)
                            .unwrap_or(usize::MAX),
                    });
                }
                let errors = out.bidder_pre_errors.entry(bidder.clone()).or_default();
                errors.extend(
                    outcome
                        .errors
                        .iter()
                        .filter(|error| !matches!(error, OutboundBuildError::CallBudgetExhausted { .. }))
                        .map(|_| ErrorEntry {
                            code: 5,
                            message: "outbound request construction failed".into(),
                        }),
                );
                if outcome.suppressed_error_count > 0 {
                    errors.push(ErrorEntry {
                        code: 5,
                        message: "additional outbound request construction failures".into(),
                    });
                }
                out.bidder_pairs.push((bidder.clone(), outcome.accepted));
                out.timing.entry(bidder.clone()).or_default().make_requests = elapsed;
            }),
        ),
    ] {
        exact_body(matched, anchor, &expected)?;
    }
    Ok(())
}

fn schema_scope_gates(matched: &[Matched]) -> Result<Vec<GuardSource>, Refusal> {
    use super::SourceRole::{ExchangeRun, ExchangeSchema};
    let anchor = context_anchor(ExchangeRun, "run_make_requests");
    let block = body(matched, anchor)?;
    statement(
        block,
        anchor,
        1,
        &syn::parse_quote! {
            let Some((info, adapter)) = ctx.bidders.get(pbr.base.as_str()) else { return; };
        },
    )?;
    let (configuration_at, configuration) = local(block, anchor, "has_configured_endpoint")?;
    let expected: syn::Stmt = syn::parse_quote! {
        let has_configured_endpoint = match bind_bidder_configuration(ctx, pbr, adapter, &mut info_for_adapter) {
            Ok(selected) => selected,
            Err(error) => {
                out.bidder_pre_errors.entry(pbr.bidder.clone()).or_default()
                    .push(ErrorEntry { code: error.code, message: error.message, });
                return;
            }
        };
    };
    same(anchor.owner, configuration, &expected)?;
    statement(
        block,
        anchor,
        configuration_at
            .checked_add(3)
            .ok_or_else(|| shape(anchor.owner))?,
        &syn::parse_quote! {
            if !run_receiver_stage(
                pbr, out, receiver_stage, ctx.clock, tmax.deadline.deadline_at,
            ) { return; }
        },
    )?;
    statement(
        block,
        anchor,
        configuration_at
            .checked_add(4)
            .ok_or_else(|| shape(anchor.owner))?,
        &syn::parse_quote! { if !schema::admit(ctx, pbr, tmax, out) { return; } },
    )?;
    let admit = context_anchor(ExchangeSchema, "admit");
    statement(
        body(matched, admit)?,
        admit,
        2,
        &syn::parse_quote! {
            if !mandatory && !funded_legacy { return true; }
        },
    )?;
    statement(
        body(matched, admit)?,
        admit,
        3,
        &syn::parse_quote! {
            let errors = out.bidder_pre_errors.entry(pbr.bidder.clone()).or_default();
        },
    )?;
    statement(
        body(matched, admit)?,
        admit,
        4,
        &syn::parse_quote! {
            if ctx.schema_scratch_bytes < NATIVE_SCHEMA_SCRATCH_BYTES || ctx.projection_reservation.is_none() {
                errors.push(error(NativeSchemaError::Unavailable));
                return false;
            }
        },
    )?;
    let returned = syn::Stmt::Expr(syn::parse_quote!(!pbr.request.imp.is_empty()), None);
    same(
        admit.owner,
        body(matched, admit)?
            .stmts
            .last()
            .ok_or_else(|| shape(admit.owner))?,
        &returned,
    )?;
    Ok(schema_scope_sources(anchor, admit))
}

fn schema_scope_sources(anchor: SourceAnchor, admit: SourceAnchor) -> Vec<GuardSource> {
    use super::SourceRole::ExchangeRun;
    vec![
        GuardSource {
            guard: ScopeGuard::DeadlineBeforeScope,
            source: context_anchor(ExchangeRun, "run_auction"),
        },
        GuardSource {
            guard: ScopeGuard::RegistryBeforeSchema,
            source: anchor,
        },
        GuardSource {
            guard: ScopeGuard::ConfigurationBeforeSchema,
            source: anchor,
        },
        GuardSource {
            guard: ScopeGuard::OptionalSchemaBypass,
            source: admit,
        },
        GuardSource {
            guard: ScopeGuard::FundingAndProjectionBeforeRetain,
            source: admit,
        },
        GuardSource {
            guard: ScopeGuard::WholeScopedRequestBeforeScrub,
            source: context_anchor(ExchangeRun, "scrub_bidder_requests"),
        },
        GuardSource {
            guard: ScopeGuard::RetainedNonemptyResult,
            source: admit,
        },
    ]
}

fn schema_error_reporting_gates(matched: &[Matched]) -> Result<(), Refusal> {
    use super::SourceRole::ExchangeSchema;
    exact_body(
        matched,
        context_anchor(ExchangeSchema, "retain_valid"),
        &syn::parse_quote! {{
            request.imp.retain(|imp| {
                let result = imp.ext.as_ref()
                    .and_then(|ext| ext.bidder.as_ref())
                    .ok_or(NativeSchemaError::InvalidParameters)
                    .and_then(&mut validate);
                match result {
                    Ok(()) => true,
                    Err(reason) => {
                        errors.push(error(reason));
                        false
                    }
                }
            });
        }},
    )?;
    exact_body(
        matched,
        context_anchor(ExchangeSchema, "error"),
        &syn::parse_quote! {{
            let (code, message) = match reason {
                NativeSchemaError::InvalidParameters => (2, "invalid bidder parameters"),
                NativeSchemaError::Unavailable => (5, "bidder schema unavailable"),
                NativeSchemaError::Resource => (5, "bidder schema resource allowance exhausted"),
                NativeSchemaError::Deadline => (5, "bidder schema deadline expired"),
            };
            ErrorEntry { code, message: message.into(), }
        }},
    )?;
    Ok(())
}

#[rustfmt::skip]
fn materialized_keys_gate() -> syn::Block {
    syn::parse_quote! {{
        let inputs = SplitInputs { aliases, registry, dropped_alias_names, };
        let request_value = &grouped.request_value;
        let mut out = Vec::with_capacity(survivors.len());
        for bidder_name in survivors {
            let indices = grouped.per_bidder_imps.get(bidder_name)
                .ok_or_else(|| AuctionError::Internal("ungrouped bidder selected".into()))?;
            let mut imps = Vec::with_capacity(indices.len());
            for &index in indices {
                let imp = request_value.get("imp").and_then(|original_imps| original_imps.get(index))
                    .ok_or_else(|| {
                        AuctionError::Internal("grouped impression index out of bounds".into())
                    })?;
                let ext = imp.get("ext").unwrap_or(&Value::Null);
                let name = bidder_name.as_str();
                let mut params = ext.get("bidder").and_then(|params| params.get(name))
                    .or_else(|| {
                        ext.pointer("/prebid/bidder").and_then(|params| params.get(name))
                    })
                    .or_else(|| ext.get(name)).cloned().unwrap_or(Value::Null);
                if let Some(supplement) = request_value.pointer("/ext/prebid/bidderparams")
                    .and_then(|supplements| supplements.get(name))
                { merge_supplement(&mut params, supplement); }
                let scoped = build_scoped_imp(imp, bidder_name, params, &inputs);
                if scoped.get("id") != imp.get("id") {
                    return Err(AuctionError::InvalidImpFirstPartyData(
                        "bidder-specific FPD must preserve the original impression id".into(),));
                }
                imps.push(scoped);
            }
            let base = aliases.bases.get(bidder_name).cloned().unwrap_or_else(|| bidder_name.clone());
            let mut object = root::project(request_value, bidder_name, aliases)?;
            object.insert("imp".into(), Value::Array(imps));
            let br_value = Value::Object(object);
            let bid_request: BidRequest = serde_json::from_value(br_value)
                .map_err(|err| AuctionError::InvalidImpFirstPartyData(err.to_string()))?;
            bid_request.validate().map_err(|err| AuctionError::InvalidImpFirstPartyData(err.to_string()))?;
            out.push(PerBidderRequest { bidder: bidder_name.clone(), base, request: bid_request, });
        }
        Ok(out)
    }}
}

#[rustfmt::skip]
fn request_key_prefix_gate() -> syn::Block {
    syn::parse_quote! {{
        let t_mr = ctx.clock.now_monotonic();
        let Some((info, adapter)) = ctx.bidders.get(pbr.base.as_str()) else { return; };
        let macros: Vec<&str> = info.endpoint_macros.iter().map(String::as_str).collect();
        let allow: Option<Vec<&str>> = info.host_allowlist.as_ref()
            .map(|hosts| hosts.iter().map(String::as_str).collect());
        let publisher_id = extract_publisher_id(underlying);
        let mut info_for_adapter = BidderRequestInfo::new(pbr.bidder.clone(), pbr.base.clone(),
            &ctx.account.id, publisher_id, info.endpoint.as_deref().unwrap_or_default(),
            &macros, allow.as_deref(), gpc, ctx.entry_point, &underlying.cur,);
        info_for_adapter.original_request_ext_shape = ctx.original_request_ext_shape;
        info_for_adapter.floor_currency = ctx.floor_currency;
        let has_configured_endpoint = match bind_bidder_configuration(ctx, pbr, adapter, &mut info_for_adapter) {
            Ok(selected) => selected,
            Err(error) => {
                out.bidder_pre_errors.entry(pbr.bidder.clone()).or_default()
                    .push(ErrorEntry { code: error.code, message: error.message, });
                return;
            }
        };
        pbr.request.tmax = Some(i64::from(tmax.bidder_visible_tmax_ms));
        apply_legacy_projection(&mut pbr.request, projection, info.openrtb.gpp_supported);
        if !run_receiver_stage(
            pbr, out, receiver_stage, ctx.clock, tmax.deadline.deadline_at,
        ) { return; }
        if !schema::admit(ctx, pbr, tmax, out) { return; }
    }}
}

#[rustfmt::skip]
fn request_key_suffix_gate() -> syn::Block {
    syn::parse_quote! {{
        let credentials = match credentials_for(ctx, adapter, &pbr.request, &info_for_adapter,
            tmax, &out.budget,).await {
            Ok(credentials) => credentials,
            Err(error) => {
                out.bidder_pre_errors.entry(pbr.bidder.clone()).or_default()
                    .push(ErrorEntry { code: error.code, message: error.message, });
                return;
            }
        };
        info_for_adapter.credentials = credentials.as_ref();
        let validator = BoundEndpointValidator::new(info, &info_for_adapter, has_configured_endpoint);
        run_bidder_sink(ctx, pbr, adapter, &info_for_adapter, &validator, t_mr, out);
    }}
}

#[rustfmt::skip]
fn bidder_sink_recipe() -> syn::Block {
    syn::parse_quote! {{
        let mut sink = OutboundRequestSink::new(SinkLimits::new(
            usize::try_from(ctx.host.resource_limits.max_outbound_raw_bytes).unwrap_or(usize::MAX),
            u16::try_from(pbr.request.imp.len()).unwrap_or(u16::MAX),), &out.budget, validator,);
        let outcome = match adapter.make_requests(&pbr.request, info_for_adapter, &mut sink) {
            Ok(()) => sink.into_outcome(),
            Err(errs) => {
                let outcome = sink.into_outcome_discarding_accepted();
                for err in errs {
                    out.bidder_pre_errors.entry(pbr.bidder.clone()).or_default()
                        .push(ErrorEntry { code: err.code, message: err.message, });
                }
                outcome
            }
        };
        record_construction_outcome(&pbr.bidder, outcome,
            ctx.clock.now_monotonic().saturating_duration_since(t_mr), out,);
    }}
}

#[rustfmt::skip]
fn receiver_invocation_recipe() -> syn::Block {
    syn::parse_quote! {{
        if let Some(stage) = receiver_stage.as_mut() {
            let (outcome, failure) = match stage.apply(&pbr.bidder, &mut pbr.request) {
                Ok(outcome) => (Some(outcome), None),
                Err(error) => (stage.driver.take_receiver_outcome(), Some(error)),
            };
            if failure.is_some_and(|error| error != GeneralExecutionError::Expired) {
                stage.driver.record_engine_failure(GeneralStage::BidderRequest);
            }
            let mut rejected = failure.is_some();
            if let Some(completed) = outcome {
                rejected |= completed.decision == ReceiverDecision::RejectReceiver;
                out.module_warnings.extend(completed.warnings);
            }
            if rejected {
                if failure.is_some_and(|error| error != GeneralExecutionError::Expired)
                    && clock.now_monotonic() < deadline {
                    out.module_drops.push(pbr.bidder.clone());
                }
                return false;
            }
        }
        true
    }}
}

fn requested_key_writes(matched: &[Matched]) -> Result<(), Refusal> {
    use super::SourceRole::{ExchangeRun, ExchangeSplit};
    exact_body(
        matched,
        context_anchor(ExchangeSplit, "materialize_per_bidder"),
        &materialized_keys_gate(),
    )?;
    receiver_module_gate(
        body(matched, context_anchor(ExchangeRun, "run_make_requests"))?,
        body(matched, context_anchor(ExchangeRun, "run_receiver_stage"))?,
        body(matched, context_anchor(ExchangeRun, "run_bidder_sink"))?,
    )
}

fn split_gates(matched: &[Matched]) -> Result<(), Refusal> {
    use super::SourceRole::{ExchangeLimits, ExchangeSplit};
    exact_body(
        matched,
        context_anchor(ExchangeLimits, "cap_entries"),
        &cap_gate(),
    )?;
    exact_body(
        matched,
        context_anchor(ExchangeLimits, "apply_max_bidder_names"),
        &syn::parse_quote! {{
            cap_entries(names, cap, |name| name)
        }},
    )?;
    let grouping = context_anchor(ExchangeSplit, "group_one_imp");
    let grouping_body = body(matched, grouping)?;
    let (_, names) = local(grouping_body, grouping, "bidders_on_imp")?;
    let expected_membership: syn::Stmt = syn::parse_quote! {
        let mut bidders_on_imp: BTreeSet<&str> = BTreeSet::new();
    };
    same(grouping.owner, names, &expected_membership)?;
    let bidder_loop = only(
        grouping_body.stmts.iter().filter_map(|statement| {
            if let syn::Stmt::Expr(syn::Expr::ForLoop(loop_), None) = statement
                && tokens(&loop_.expr) == quote!(bidders_on_imp).to_string()
            {
                Some(loop_)
            } else {
                None
            }
        }),
        grouping.owner,
    )?;
    let requested_key_insert: syn::Stmt = syn::parse_quote! {
        per_bidder_imps
            .entry(bidder_name)
            .or_insert_with(|| Vec::with_capacity(1))
            .push(imp_idx);
    };
    same(
        grouping.owner,
        bidder_loop
            .body
            .stmts
            .last()
            .ok_or_else(|| shape(grouping.owner))?,
        &requested_key_insert,
    )?;
    for (name, expected) in [
        ("group_by_bidder", grouped_wrapper_gate()),
        ("discover_participation", participation_population_gate()),
        ("capture_grouped_request", grouped_root_population_gate()),
    ] {
        exact_body(matched, context_anchor(ExchangeSplit, name), &expected)?;
    }
    let grouping_by_bidder = context_anchor(ExchangeSplit, "discover_participation");
    let (_, requested_map) = local(
        body(matched, grouping_by_bidder)?,
        grouping_by_bidder,
        "per_bidder_imps",
    )?;
    let requested_map_initializer: syn::Stmt =
        syn::parse_quote!(let mut per_bidder_imps = BTreeMap::new(););
    same(
        grouping_by_bidder.owner,
        requested_map,
        &requested_map_initializer,
    )?;
    let materialization = context_anchor(ExchangeSplit, "materialize_per_bidder");
    let materialization_body = body(matched, materialization)?;
    let (_, output) = local(materialization_body, materialization, "out")?;
    let expected_capacity: syn::Stmt =
        syn::parse_quote!(let mut out = Vec::with_capacity(survivors.len()););
    same(materialization.owner, output, &expected_capacity)?;
    Ok(())
}

fn operation_gates(matched: &[Matched]) -> Result<(), Refusal> {
    let anchor = caller_anchor(CallerUnit::CoreOperation, "PreparedAuction::run");
    let block = body(matched, anchor)?;
    let (_, construction) = local(block, anchor, "construction")?;
    let expected: syn::Stmt = syn::parse_quote! {
        let construction = match services.resources.construction_limits() {
            Ok(limits) => limits,
            Err(error) => {
                return Err(AuctionFailure::new(AuctionFailureReason::Resource(error), self.funding,));
            }
        };
    };
    same(anchor.owner, construction, &expected)?;
    let (_, result) = local(block, anchor, "result")?;
    let initial = result.init.as_ref().ok_or_else(|| shape(anchor.owner))?;
    let syn::Expr::Block(scope) = initial.expr.as_ref() else {
        return Err(shape(anchor.owner));
    };
    let position = scope
        .block
        .stmts
        .iter()
        .position(|statement| {
            tokens(statement) == tokens(&quote!(context.construction_limits = Some(construction);))
        })
        .ok_or_else(|| shape(anchor.owner))?;
    let final_call = syn::Stmt::Expr(
        syn::parse_quote! {
            run_auction(&state.request, &context, &state.plan, audit).await
        },
        None,
    );
    same(
        anchor.owner,
        scope
            .block
            .stmts
            .last()
            .ok_or_else(|| shape(anchor.owner))?,
        &final_call,
    )?;
    statement(
        &scope.block,
        anchor,
        position.checked_add(1).ok_or_else(|| shape(anchor.owner))?,
        &syn::parse_quote!(context.modules = module_input.as_ref();),
    )?;
    statement(
        &scope.block,
        anchor,
        position.checked_add(2).ok_or_else(|| shape(anchor.owner))?,
        &syn::parse_quote!(context.analytics_admitted = analytics_admission.is_some();),
    )?;
    if position.checked_add(3) != Some(scope.block.stmts.len().saturating_sub(1)) {
        return Err(shape(anchor.owner));
    }
    Ok(())
}

fn expressions(
    sources: &ParsedSources,
    matched: &[Matched],
) -> Result<(CapExpression, CapExpression, CapExpression), Refusal> {
    let impression_ceiling = constant(
        sources,
        CallerUnit::CorePrepare,
        syn::parse_quote! {
            pub(crate) const MAX_AUCTION_IMPRESSIONS: u16 = 100;
        },
    )?;
    let implicit_nodes = constant(
        sources,
        CallerUnit::RuntimeBudget,
        syn::parse_quote! {
            pub const NORMALIZATION_IMPLICIT_NODES: u64 = 30;
        },
    )?;
    exact_body(
        matched,
        caller_anchor(CallerUnit::CorePrepare, "normalization_limits"),
        &normalization_limits_gate(),
    )?;
    let run = context_anchor(super::SourceRole::ExchangeRun, "run_auction");
    let (_, cap) = local(body(matched, run)?, run, "cap")?;
    let initial = cap.init.as_ref().ok_or_else(|| shape(run.owner))?;
    let syn::Expr::MethodCall(maximum) = initial.expr.as_ref() else {
        return Err(shape(run.owner));
    };
    if maximum.args.len() != 1 {
        return Err(shape(run.owner));
    }
    let Some(syn::Expr::Lit(literal)) = maximum.args.first() else {
        return Err(shape(run.owner));
    };
    let syn::Lit::Int(integer) = &literal.lit else {
        return Err(shape(run.owner));
    };
    let floor = integer
        .base10_parse::<u64>()
        .map_err(|_error| shape(run.owner))?;
    Ok((
        CapExpression::Min(
            Box::new(CapExpression::Field(CapField::ResourceImpressions)),
            Box::new(CapExpression::Literal {
                source: caller_anchor(CallerUnit::CorePrepare, "MAX_AUCTION_IMPRESSIONS"),
                value: impression_ceiling,
            }),
        ),
        CapExpression::Max(
            Box::new(CapExpression::Min(
                Box::new(CapExpression::Field(CapField::RequestedHostBidders)),
                Box::new(CapExpression::Field(CapField::FundedBidders)),
            )),
            Box::new(CapExpression::Literal {
                source: run,
                value: floor,
            }),
        ),
        CapExpression::Add(
            Box::new(CapExpression::Add(
                Box::new(CapExpression::Field(CapField::CoreInputNodes)),
                Box::new(CapExpression::Literal {
                    source: caller_anchor(
                        CallerUnit::RuntimeBudget,
                        "NORMALIZATION_IMPLICIT_NODES",
                    ),
                    value: implicit_nodes,
                }),
            )),
            Box::new(CapExpression::Field(CapField::HostParsedNodes)),
        ),
    ))
}

// Known local source shapes produce DATA, conditional on the named helper
// semantics below. They do not close an actual caller/artifact or cost proof.
fn derive_caller_sources(
    context: &ContextSources<'_>,
    sources: &[BorrowedCallerSource<'_>],
    attempts: u64,
) -> Result<CallerContract, Refusal> {
    inspect_caller_sources(context, sources, attempts)?.contract
}

fn inspect_caller_sources(
    context: &ContextSources<'_>,
    sources: &[BorrowedCallerSource<'_>],
    _attempts: u64,
) -> Result<CallerInspection, Refusal> {
    super::context::check_sources(context).map_err(Refusal::Context)?;
    let parsed = ParsedSources::new(context, sources)
        .inspect_err(|_error| super::source_refusal("caller/parsed_sources", None))?;
    core_bindings(&parsed)
        .inspect_err(|_error| super::source_refusal("caller/core_bindings", None))?;
    runtime_bindings(&parsed)
        .inspect_err(|_error| super::source_refusal("caller/runtime_bindings", None))?;
    bidder_identity_bindings(&parsed)
        .inspect_err(|_error| super::source_refusal("caller/bidder_identity_bindings", None))?;
    let matched = match_rules(&parsed)
        .inspect_err(|_error| super::source_refusal("caller/match_rules", None))?;
    let mut functions = BTreeMap::new();
    for function in &matched {
        let identity = format!("{:?}::{}", function.anchor.owner, function.anchor.item);
        let original = super::operations::source_syntax::original_calls(&identity, &function.body);
        if functions.insert(identity, original).is_some() {
            return Err(shape(function.anchor.owner));
        }
    }
    let signatures = retain_checked_signatures(&parsed, &matched);
    let contract = derive_matched_caller(&parsed, &matched);
    let ast = CallerAst {
        sources: parsed,
        matched,
    };
    let storage_source = retain_storage_source(&ast);
    Ok(CallerInspection {
        functions,
        contract,
        signatures,
        ast,
        storage_source,
    })
}

// Reuse the uninterrupted original recipes, including all intervening writes.
// No source read, new parser, function selector or dependency interpretation.
fn retain_storage_source(ast: &CallerAst) -> Result<CallerStorageSource, CallerStorageRefusal> {
    checked_storage_recipe(ast).map_err(|_error| CallerStorageRefusal::CallerRecipe)?;
    checked_reporting_sink(&ast.sources)?;
    let admit = context_anchor(SourceRole::ExchangeSchema, "admit");
    let retain = context_anchor(SourceRole::ExchangeSchema, "retain_valid");
    let error = context_anchor(SourceRole::ExchangeSchema, "error");
    let admission = schema_stack_admission(schema_storage_body(ast, admit)?, admit)
        .map_err(|_error| CallerStorageRefusal::OwnershipSite)?;
    let predicate = schema_stack_predicate(schema_storage_body(ast, retain)?, retain)
        .map_err(|_error| CallerStorageRefusal::OwnershipSite)?;
    let message = schema_stack_message(schema_storage_body(ast, error)?, error)
        .map_err(|_error| CallerStorageRefusal::OwnershipSite)?;
    let basis = SchemaCallerStackBasis {
        admit,
        retain,
        error,
        native: context_anchor(SourceRole::Native, "validate_native_parameters"),
        admission,
        predicate,
        message,
    };
    let mut rules = reporting_entry_rule(ast, admit)?;
    rules.extend(reporting_life_rules(&basis)?);
    rules.push(schema_request_borrow_rule(ast, &basis.admission)?);
    rules.push(schema_expiry_borrow_rule(ast, &basis.admission)?);
    rules.push(scoped_request_owner_rule(ast)?);
    rules.push(reporting_handoff_rule(ast)?);
    let (impressions, bidders, scoped_nodes) = expressions(&ast.sources, &ast.matched)
        .map_err(|_error| CallerStorageRefusal::CallerRecipe)?;
    Ok(CallerStorageSource {
        rules,
        fixed_messages: reporting_messages(schema_storage_body(ast, error)?)?,
        key_bytes: retain_key_byte_sources(ast)?,
        impressions,
        bidders,
        scoped_nodes,
        request_limits: vec![
            caller_anchor(
                CallerUnit::CoreServices,
                "AuctionResourceProfile::construction_limits",
            ),
            caller_anchor(CallerUnit::CoreServices, "normalized_construction_limits"),
            caller_anchor(
                CallerUnit::ExchangeContext,
                "RequestConstructionLimits::with_supplement",
            ),
            caller_anchor(
                CallerUnit::ExchangeContext,
                "RequestConstructionLimits::ensure",
            ),
            context_anchor(SourceRole::ExchangeRun, "scrub_bidder_requests"),
        ],
    })
}

fn retain_key_byte_sources(ast: &CallerAst) -> Result<CallerKeyBytes, CallerStorageRefusal> {
    let admission = caller_anchor(CallerUnit::CorePrepare, "admit_input");
    let block = schema_storage_body(ast, admission)?;
    let (_, cap) = local(block, admission, "body_cap")
        .map_err(|_error| CallerStorageRefusal::KeyByteSource)?;
    let initial = cap
        .init
        .as_ref()
        .ok_or(CallerStorageRefusal::KeyByteSource)?;
    let admission_cap = byte_source_site(ast, admission, initial.expr.as_ref())?;
    let [_, _, syn::Stmt::Expr(syn::Expr::Match(input), None)] = block.stmts.as_slice() else {
        return Err(CallerStorageRefusal::KeyByteSource);
    };
    // The existing full admission recipe pins both variants, their ordering,
    // and their actual byte checks. Typed embedding is not an HTTP shortcut.
    let [json, typed] = input.arms.as_slice() else {
        return Err(CallerStorageRefusal::KeyByteSource);
    };
    let (syn::Expr::Block(json_body), syn::Expr::Block(typed_body)) =
        (json.body.as_ref(), typed.body.as_ref())
    else {
        return Err(CallerStorageRefusal::KeyByteSource);
    };
    let root_limit = byte_source_site(
        ast,
        caller_anchor(
            CallerUnit::ExchangeContext,
            "RequestConstructionLimits::ensure",
        ),
        &quote!(self.max_serialized_bytes),
    )?;
    let mut sources = root_byte_funding_sources(ast)?;
    sources.extend(root_byte_execution_sources(ast)?);
    Ok(CallerKeyBytes {
        root_limit,
        admission_cap,
        json_admission: json_body.block.clone().into(),
        typed_admission: typed_body.block.clone().into(),
        sources,
    })
}

fn root_byte_funding_sources(
    ast: &CallerAst,
) -> Result<Vec<CallerKeyByteSource>, CallerStorageRefusal> {
    Ok(vec![
        CallerKeyByteSource::FundedInput(byte_source_site(
            ast,
            caller_anchor(CallerUnit::CorePrepare, "prepare_state"),
            &quote!(funding.ensure(services.resources)),
        )?),
        CallerKeyByteSource::FullInputLimit(byte_source_site(
            ast,
            caller_anchor(
                CallerUnit::CoreServices,
                "AuctionResourceProfile::construction_limits",
            ),
            &quote!(limits.inbound_request_bytes),
        )?),
        CallerKeyByteSource::NormalizedRootAllowance(byte_source_site(
            ast,
            caller_anchor(CallerUnit::CoreServices, "normalized_construction_limits"),
            &quote!(normalization_wire_allowance(
                inbound_bytes,
                copied_header_bytes,
                input_nodes
            )),
        )?),
    ])
}

fn root_byte_execution_sources(
    ast: &CallerAst,
) -> Result<Vec<CallerKeyByteSource>, CallerStorageRefusal> {
    let prepared = caller_anchor(CallerUnit::CoreOperation, "PreparedAuction::run");
    Ok(vec![
        CallerKeyByteSource::PreparedConstruction(byte_source_site(
            ast,
            prepared,
            &quote!(services.resources.construction_limits()),
        )?),
        CallerKeyByteSource::InstalledLimit(byte_source_site(
            ast,
            prepared,
            &quote!(context.construction_limits = Some(construction)),
        )?),
        CallerKeyByteSource::PreparedRootBorrow(byte_source_site(
            ast,
            prepared,
            &quote!(&state.request),
        )?),
        CallerKeyByteSource::PreparedRootEnsure(byte_source_site(
            ast,
            context_anchor(SourceRole::ExchangeRun, "run_auction"),
            &quote!(limits.ensure(underlying)),
        )?),
    ])
}

fn byte_source_site(
    ast: &CallerAst,
    source: SourceAnchor,
    expression: &impl ToTokens,
) -> Result<CallerStackSite, CallerStorageRefusal> {
    let block = schema_storage_body(ast, source)?;
    // Selection requires one occurrence in the original retained AST, after
    // its existing exact recipe gate; no phase label establishes identity.
    CallerStackExpressions::new(source, block)
        .site(expression)
        .map_err(|_error| CallerStorageRefusal::KeyByteSource)
}

fn retain_population_lineage(
    ast: &CallerAst,
    contract: &CallerContract,
) -> Result<CallerPopulationLineage, CallerStorageRefusal> {
    checked_storage_recipe(ast).map_err(|_error| CallerStorageRefusal::PopulationSource)?;
    for (name, expected) in [
        ("group_by_bidder", grouped_wrapper_gate()),
        ("discover_participation", participation_population_gate()),
        ("capture_grouped_request", grouped_root_population_gate()),
    ] {
        exact_body(
            &ast.matched,
            context_anchor(SourceRole::ExchangeSplit, name),
            &expected,
        )
        .map_err(|_error| CallerStorageRefusal::PopulationSource)?;
    }
    exact_body(
        &ast.matched,
        context_anchor(SourceRole::ExchangeSplit, "group_one_imp"),
        &grouped_imp_population_gate(),
    )
    .map_err(|_error| CallerStorageRefusal::PopulationSource)?;
    let run_prefix = retained_population_prefix(ast)?;
    let anchors = [
        context_anchor(SourceRole::ExchangeSplit, "group_by_bidder"),
        context_anchor(SourceRole::ExchangeSplit, "discover_participation"),
        context_anchor(SourceRole::ExchangeSplit, "capture_grouped_request"),
        context_anchor(SourceRole::ExchangeSplit, "group_one_imp"),
        context_anchor(SourceRole::ExchangeSplit, "GroupedBidders::bidder_imps"),
        context_anchor(
            SourceRole::ExchangeSplit,
            "BidderParticipation::bidder_imps",
        ),
        context_anchor(
            SourceRole::ExchangeSplit,
            "BidderParticipation::take_disabled_bidder_warnings",
        ),
        context_anchor(SourceRole::ExchangeRun, "apply_sampling"),
        context_anchor(SourceRole::ExchangeLimits, "cap_entries"),
        context_anchor(SourceRole::ExchangeLimits, "apply_max_bidder_names"),
        context_anchor(SourceRole::ExchangeSplit, "materialize_per_bidder"),
        context_anchor(SourceRole::ExchangeRun, "run_make_requests"),
        context_anchor(SourceRole::ExchangeRun, "record_construction_outcome"),
        context_anchor(SourceRole::ExchangeSchema, "admit"),
        context_anchor(SourceRole::ExchangeSchema, "retain_valid"),
    ];
    let bodies = anchors
        .into_iter()
        .map(|source| Ok((source, schema_storage_body(ast, source)?.clone().into())))
        .collect::<Result<Vec<_>, CallerStorageRefusal>>()?;
    Ok(CallerPopulationLineage {
        run_prefix: run_prefix.into(),
        bodies,
        impressions: contract.original_impressions_upper.clone(),
        bidders: contract.effective_bidder_cap.clone(),
        scoped_nodes: contract.scoped_nodes_upper.clone(),
        borrow: match contract.required_borrow {
            BorrowDuty::UnchangedBidderParametersFromScopedEnsure => {
                schema_error_reporting_gates(&ast.matched)
                    .map_err(|_error| CallerStorageRefusal::PopulationSource)?;
                BorrowDuty::UnchangedBidderParametersFromScopedEnsure
            }
        },
    })
}

fn retained_population_prefix(ast: &CallerAst) -> Result<syn::Block, CallerStorageRefusal> {
    let run = context_anchor(SourceRole::ExchangeRun, "run_auction");
    let block = schema_storage_body(ast, run)?;
    let ends = block
        .stmts
        .iter()
        .enumerate()
        .filter_map(|(index, statement)| {
            if let syn::Stmt::Expr(syn::Expr::Call(call), Some(_)) = statement
                && matches!(call.func.as_ref(), syn::Expr::Path(path)
                if path.path.is_ident("fold_prefanout_bookkeeping"))
            {
                Some(index)
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    let [end] = ends.as_slice() else {
        return Err(CallerStorageRefusal::PopulationSource);
    };
    let prefix = block
        .stmts
        .get(..=*end)
        .ok_or(CallerStorageRefusal::PopulationSource)?;
    let mut retained = block.clone();
    retained.stmts = prefix.to_vec();
    Ok(retained)
}

// These complete the already-selected grouping recipes. Discovery alone owns
// prepared-root membership; capture moves that same map and warnings. The
// convenience wrapper has no hook interposition; the live caller's separated
// module handoff is checked by imp_preservation, not by this wrapper.
// This establishes no post-hook bounds or physical storage funding by itself.
fn grouped_wrapper_gate() -> syn::Block {
    syn::parse_quote! {{
        let participation = discover_participation(req, aliases, registry, disabled, dropped_alias_names)?;
        capture_grouped_request(req, participation)
    }}
}

// Each distinct requested name receives an index at most once per original
// impression. The explicit name check is source, NOT a composer numeric bound.
#[rustfmt::skip]
fn participation_population_gate() -> syn::Block {
    syn::parse_quote! {{
        preflight(req, u64::MAX, MAX_CONSTRUCTION_DEPTH)
            .map_err(|_error| AuctionError::Internal("request construction limit exceeded".into()))?;
        for imp in &req.imp {
            if let Some(ext) = &imp.ext
                && (ext.bidder.as_ref().and_then(Value::as_object)
                    .is_some_and(|bidders| bidders.keys().any(|key| key.len() > MAX_BIDDER_NAME_BYTES))
                    || ext.prebid.as_ref().is_some_and(|prebid| {
                        prebid.bidder.keys().any(|key| key.len() > MAX_BIDDER_NAME_BYTES)
                    }))
            {
                return Err(AuctionError::BadInput(format!(
                    "imp bidder name exceeds the {MAX_BIDDER_NAME_BYTES}-byte bidder identity limit"
                )));
            }
        }
        let inputs = SplitInputs { aliases, registry, dropped_alias_names, };
        let mut per_bidder_imps = BTreeMap::new();
        let mut disabled_bidder_warnings: Vec<(BidderName, ErrorEntry)> = Vec::new();
        for (imp_idx, imp) in req.imp.iter().enumerate() {
            let imp_value = serde_json::to_value(imp)
                .map_err(|err| AuctionError::Internal(format!("split serialize: {err}")))?;
            group_one_imp(imp_idx, &imp_value, &inputs, disabled,
                &mut per_bidder_imps, &mut disabled_bidder_warnings,)?;
        }
        Ok(BidderParticipation { per_bidder_imps, disabled_bidder_warnings, })
    }}
}

#[rustfmt::skip]
fn grouped_root_population_gate() -> syn::Block {
    syn::parse_quote! {{
        preflight(req, u64::MAX, MAX_CONSTRUCTION_DEPTH)
            .map_err(|_error| AuctionError::Internal("request construction limit exceeded".into()))?;
        let request_value: Value = serde_json::to_value(req)
            .map_err(|err| AuctionError::Internal(format!("split serialize: {err}")))?;
        let BidderParticipation { per_bidder_imps, disabled_bidder_warnings, } = participation;
        Ok(GroupedBidders { request_value, per_bidder_imps, disabled_bidder_warnings, })
    }}
}

#[rustfmt::skip]
fn grouped_imp_population_gate() -> syn::Block {
    syn::parse_quote! {{
        let imp_ext = imp.get("ext").unwrap_or(&Value::Null);
        let mut bidders_on_imp: BTreeSet<&str> = BTreeSet::new();
        if let Some(obj) = imp_ext.pointer("/bidder").and_then(Value::as_object) {
            bidders_on_imp.extend(obj.keys().map(String::as_str));
        }
        if let Some(obj) = imp_ext.pointer("/prebid/bidder").and_then(Value::as_object) {
            bidders_on_imp.extend(obj.keys().map(String::as_str));
        }
        if let Some(obj) = imp_ext.as_object() {
            for key in obj.keys() {
                if matches!(key.as_str(), "tid" | "prebid" | "bidder") { continue; }
                if !is_known_bidder(key, inputs) { continue; }
                bidders_on_imp.insert(key.as_str());
            }
        }
        let mut imp_landed_with_any_bidder = false;
        for name in bidders_on_imp {
            let bidder_name = BidderName::new(name);
            if inputs.dropped_alias_names.contains(&bidder_name) { continue; }
            let base = inputs.aliases.bases.get(&bidder_name).unwrap_or(&bidder_name);
            let Some((info, _adapter)) = inputs.registry.get(base.as_str()) else { continue; };
            if disabled.contains(&bidder_name) {
                disabled_bidder_warnings.push((
                    bidder_name.clone(),
                    ErrorEntry { code: 6, message: format!(
                        "bidder {} disabled by overlay (imp[{imp_idx}])", bidder_name.as_str()
                    ), },
                ));
                continue;
            }
            if info.disabled {
                disabled_bidder_warnings.push((
                    bidder_name.clone(),
                    ErrorEntry { code: 6, message: format!(
                        "bidder {} is disabled (imp[{imp_idx}])", bidder_name.as_str()
                    ), },
                ));
                continue;
            }
            imp_landed_with_any_bidder = true;
            per_bidder_imps.entry(bidder_name).or_insert_with(|| Vec::with_capacity(1)).push(imp_idx);
        }
        if !imp_landed_with_any_bidder {
            return Err(AuctionError::BadInput(format!(
                "imp {imp_id} has no valid bidders",
                imp_id = imp.get("id").and_then(Value::as_str).unwrap_or_default(),
            )));
        }
        Ok(())
    }}
}

fn checked_builtin_clone(file: &syn::File) -> Result<(), CallerStorageRefusal> {
    let mut trait_names = vec!["Clone".to_owned()];
    for item in &file.items {
        if let syn::Item::Use(import) = item {
            let mut leaves = Vec::new();
            import_leaves(&import.tree, "", &mut leaves);
            for (name, destination) in leaves {
                if name == "Clone" || name == "*" {
                    return Err(CallerStorageRefusal::OwnershipSite);
                }
                if matches!(
                    destination.as_str(),
                    "core::clone::Clone" | "std::clone::Clone"
                ) {
                    trait_names.push(name);
                }
            }
        }
        if let syn::Item::Macro(macro_item) = item
            && macro_item
                .ident
                .as_ref()
                .is_some_and(|name| name == "Clone")
        {
            return Err(CallerStorageRefusal::OwnershipSite);
        }
        if let syn::Item::ExternCrate(external) = item
            && external
                .attrs
                .iter()
                .any(|attr| attr.path().is_ident("macro_use"))
        {
            return Err(CallerStorageRefusal::OwnershipSite);
        }
    }
    for item in &file.items {
        if let syn::Item::Impl(implementation) = item
            && matches!(implementation.self_ty.as_ref(), syn::Type::Path(path) if path.qself.is_none() && path.path.is_ident("BidderName"))
            && implementation.trait_.as_ref().is_some_and(|(path, _)| {
                path.segments.last().is_some_and(|segment| {
                    trait_names
                        .iter()
                        .any(|name| segment.ident == name.as_str())
                })
            })
        {
            return Err(CallerStorageRefusal::OwnershipSite);
        }
    }
    Ok(())
}

fn checked_work_context_types(sources: &ParsedSources) -> Result<(), CallerStorageRefusal> {
    let owner = Owner::Caller(CallerUnit::ExchangeContext);
    imports(
        sources,
        owner,
        &[
            ("Clock", "auctioneer_runtime::Clock"),
            ("Reservation", "auctioneer_runtime::Reservation"),
            ("preflight", "auctioneer_runtime::json_preflight::preflight"),
            (
                "MAX_CONSTRUCTION_DEPTH",
                "auctioneer_runtime::json_preflight::MAX_CONSTRUCTION_DEPTH",
            ),
        ],
    )
    .map_err(|_error| CallerStorageRefusal::OwnershipSite)?;
    let file = sources
        .file(owner)
        .map_err(|_error| CallerStorageRefusal::OwnershipSite)?;
    checked_work_prelude_scope(file)?;
    let context = only(
        file.items.iter().filter_map(|item| {
            if let syn::Item::Struct(declaration) = item
                && declaration.ident == "AuctionContext"
            {
                Some(declaration)
            } else {
                None
            }
        }),
        owner,
    )
    .map_err(|_error| CallerStorageRefusal::OwnershipSite)?;
    let expected: [(&str, syn::Type); 3] = [
        ("schema_scratch_bytes", syn::parse_quote!(u64)),
        (
            "projection_reservation",
            syn::parse_quote!(Option<&'a Reservation<'a>>),
        ),
        ("clock", syn::parse_quote!(&'a dyn Clock)),
    ];
    for (name, expected_type) in expected {
        let field = only(
            context
                .fields
                .iter()
                .filter(|field| field.ident.as_ref().is_some_and(|ident| ident == name)),
            owner,
        )
        .map_err(|_error| CallerStorageRefusal::OwnershipSite)?;
        same(owner, &field.ty, &expected_type)
            .map_err(|_error| CallerStorageRefusal::OwnershipSite)?;
    }
    Ok(())
}

fn checked_work_prelude_scope(file: &syn::File) -> Result<(), CallerStorageRefusal> {
    let protected = [
        "Box", "str", "String", "Vec", "Option", "Result", "Some", "None", "Ok", "Err", "u64",
    ];
    for declaration in &file.items {
        let shadow = match declaration {
            syn::Item::Use(import) => {
                let mut leaves = Vec::new();
                import_leaves(&import.tree, "", &mut leaves);
                leaves
                    .iter()
                    .any(|(name, _)| name == "*" || protected.contains(&name.as_str()))
            }
            syn::Item::Fn(item) => protected.iter().any(|name| item.sig.ident == *name),
            syn::Item::Struct(item) => protected.iter().any(|name| item.ident == *name),
            syn::Item::Enum(item) => protected.iter().any(|name| item.ident == *name),
            syn::Item::Type(item) => protected.iter().any(|name| item.ident == *name),
            syn::Item::Const(item) => protected.iter().any(|name| item.ident == *name),
            syn::Item::Static(item) => protected.iter().any(|name| item.ident == *name),
            syn::Item::Mod(item) => protected.iter().any(|name| item.ident == *name),
            syn::Item::Trait(item) => protected.iter().any(|name| item.ident == *name),
            syn::Item::TraitAlias(item) => protected.iter().any(|name| item.ident == *name),
            syn::Item::Union(item) => protected.iter().any(|name| item.ident == *name),
            syn::Item::Impl(_) => false,
            syn::Item::Macro(_)
            | syn::Item::ExternCrate(_)
            | syn::Item::ForeignMod(_)
            | syn::Item::Verbatim(_)
            | _ => true,
        };
        if shadow {
            return Err(CallerStorageRefusal::OwnershipSite);
        }
    }
    Ok(())
}
fn checked_storage_recipe(ast: &CallerAst) -> Result<(), Refusal> {
    core_gates(&ast.matched, &ast.sources)?;
    policy_gates(&ast.matched)?;
    storage_gates(&ast.matched)?;
    operation_gates(&ast.matched)?;
    identity_helper_gates(&ast.matched)?;
    requested_key_writes(&ast.matched)?;
    split_gates(&ast.matched)?;
    run_locals(&ast.matched, &ast.sources)?;
    scope_recipes(&ast.sources, &ast.matched)?;
    schema_scope_gates(&ast.matched)?;
    schema_error_reporting_gates(&ast.matched)?;
    Ok(())
}

fn schema_storage_body(
    ast: &CallerAst,
    source: SourceAnchor,
) -> Result<&syn::Block, CallerStorageRefusal> {
    schema_stack_body(&ast.matched, source).map_err(|_error| CallerStorageRefusal::OwnershipSite)
}

fn reporting_entry_rule(
    ast: &CallerAst,
    admit: SourceAnchor,
) -> Result<Vec<SourceLifeRule>, CallerStorageRefusal> {
    let block = schema_storage_body(ast, admit)?;
    let (_, errors) =
        local(block, admit, "errors").map_err(|_error| CallerStorageRefusal::OwnershipSite)?;
    let Some(initial) = &errors.init else {
        return Err(CallerStorageRefusal::OwnershipSite);
    };
    let syn::Expr::MethodCall(default) = initial.expr.as_ref() else {
        return Err(CallerStorageRefusal::OwnershipSite);
    };
    let syn::Expr::MethodCall(entry) = default.receiver.as_ref() else {
        return Err(CallerStorageRefusal::OwnershipSite);
    };
    let Some(syn::Expr::MethodCall(clone)) = entry.args.first() else {
        return Err(CallerStorageRefusal::OwnershipSite);
    };
    let run = context_anchor(SourceRole::ExchangeRun, "run_auction");
    let run_body = schema_storage_body(ast, run)?;
    let (_, output) = local(run_body, run, "make_requests_output")
        .map_err(|_error| CallerStorageRefusal::OwnershipSite)?;
    let Some(output_initial) = &output.init else {
        return Err(CallerStorageRefusal::OwnershipSite);
    };
    let syn::Expr::Struct(output_value) = output_initial.expr.as_ref() else {
        return Err(CallerStorageRefusal::OwnershipSite);
    };
    only(output_value.fields.iter().filter(|field|
        matches!(&field.member, syn::Member::Named(name) if name == "bidder_pre_errors")), run.owner)
        .map_err(|_error| CallerStorageRefusal::OwnershipSite)?;
    let sites = CallerStackExpressions::new(admit, block);
    let run_sites = CallerStackExpressions::new(run, run_body);
    // The exact recipe above proves source-unique keys, the initially empty
    // map and configuration failure returning before this current-key entry.
    Ok(vec![SourceLifeRule::VacantReportingEntry {
        clone: sites
            .site(clone)
            .map_err(|_error| CallerStorageRefusal::OwnershipSite)?,
        entry: sites
            .site(entry)
            .map_err(|_error| CallerStorageRefusal::OwnershipSite)?,
        default: sites
            .site(default)
            .map_err(|_error| CallerStorageRefusal::OwnershipSite)?,
        fresh_map: run_sites
            .site(output_value)
            .map_err(|_error| CallerStorageRefusal::OwnershipSite)?,
    }])
}

fn reporting_life_rules(
    basis: &SchemaCallerStackBasis,
) -> Result<Vec<SourceLifeRule>, CallerStorageRefusal> {
    let mut paths = schema_stack_cleanup_paths(basis)
        .into_iter()
        .filter(|path| path.at == basis.predicate.retain_call);
    let cleanup_path = paths.next().ok_or(CallerStorageRefusal::OwnershipSite)?;
    if paths.next().is_some() {
        return Err(CallerStorageRefusal::OwnershipSite);
    }
    Ok(vec![
        SourceLifeRule::ErrorTransfer {
            message: basis.message.clone(),
            constructor: basis.admission.unavailable_error.clone(),
            push: basis.admission.unavailable_push.clone(),
        },
        SourceLifeRule::ErrorTransfer {
            message: basis.message.clone(),
            constructor: basis.predicate.invalid_error.clone(),
            push: basis.predicate.invalid_push.clone(),
        },
        SourceLifeRule::RetainDriver {
            call: basis.predicate.retain_call.clone(),
            rejected: basis.predicate.rejected.clone(),
            cleanup_path,
        },
    ])
}

fn schema_request_borrow_rule(
    ast: &CallerAst,
    admission: &SchemaAdmissionSites,
) -> Result<SourceLifeRule, CallerStorageRefusal> {
    let run = context_anchor(SourceRole::ExchangeRun, "run_make_requests");
    let run_body = schema_storage_body(ast, run)?;
    let call = only(
        run_body.stmts.iter().filter_map(|statement| {
            if let syn::Stmt::Expr(syn::Expr::If(conditional), None) = statement
                && let syn::Expr::Unary(negation) = conditional.cond.as_ref()
                && let syn::Expr::Call(call) = negation.expr.as_ref()
                && matches!(call.func.as_ref(), syn::Expr::Path(path)
                if tokens(&path.path) == tokens(&quote!(schema::admit)))
            {
                Some(call)
            } else {
                None
            }
        }),
        run.owner,
    )
    .map_err(|_error| CallerStorageRefusal::OwnershipSite)?;
    let admit = context_anchor(SourceRole::ExchangeSchema, "admit");
    let admit_body = schema_storage_body(ast, admit)?;
    let [_, _, syn::Stmt::Expr(syn::Expr::If(bypass), None), ..] = admit_body.stmts.as_slice()
    else {
        return Err(CallerStorageRefusal::OwnershipSite);
    };
    let [syn::Stmt::Expr(returned, Some(_))] = bypass.then_branch.stmts.as_slice() else {
        return Err(CallerStorageRefusal::OwnershipSite);
    };
    let run_sites = CallerStackExpressions::new(run, run_body);
    let admit_sites = CallerStackExpressions::new(admit, admit_body);
    Ok(SourceLifeRule::RequestBorrow {
        call: run_sites
            .site(call)
            .map_err(|_error| CallerStorageRefusal::OwnershipSite)?,
        returned: vec![
            admit_sites
                .site(returned)
                .map_err(|_error| CallerStorageRefusal::OwnershipSite)?,
            admission.unavailable_return.clone(),
            admission.final_result.clone(),
        ],
    })
}

fn schema_expiry_borrow_rule(
    ast: &CallerAst,
    admission: &SchemaAdmissionSites,
) -> Result<SourceLifeRule, CallerStorageRefusal> {
    let anchor = context_anchor(SourceRole::ExchangeSchema, "admit");
    let function = only(
        ast.matched
            .iter()
            .filter(|function| function.anchor == anchor),
        anchor.owner,
    )
    .map_err(|_error| CallerStorageRefusal::OwnershipSite)?;
    let mut captures = Vec::new();
    for parameter_name in ["ctx", "tmax"] {
        let parameter = only(function.signature.inputs.iter().filter_map(|input| {
            if let syn::FnArg::Typed(parameter) = input
                && matches!(parameter.pat.as_ref(), syn::Pat::Ident(name) if name.ident == parameter_name)
            { Some(parameter) } else { None }
        }), anchor.owner).map_err(|_error| CallerStorageRefusal::OwnershipSite)?;
        if !matches!(parameter.ty.as_ref(), syn::Type::Reference(reference)
            if reference.mutability.is_none())
        {
            return Err(CallerStorageRefusal::OwnershipSite);
        }
        captures.push((parameter_name, parameter.ty.as_ref().clone().into()));
    }
    // The existing exact admission statement pins the non-move closure to
    // ctx.clock.now_monotonic() >= tmax.deadline.deadline_at. Its only free
    // roots are these shared-reference parameters. The clock body remains
    // its existing external whole-operation obligation.
    Ok(SourceLifeRule::NativeExpiryBorrow {
        closure: admission.expiry_closure.clone(),
        clock: admission.expiry_clock_call.clone(),
        captures,
    })
}

fn scoped_request_owner_rule(ast: &CallerAst) -> Result<SourceLifeRule, CallerStorageRefusal> {
    let run = context_anchor(SourceRole::ExchangeRun, "run_auction");
    let block = schema_storage_body(ast, run)?;
    let (_, capped) =
        local(block, run, "capped").map_err(|_error| CallerStorageRefusal::OwnershipSite)?;
    let Some(initial) = &capped.init else {
        return Err(CallerStorageRefusal::OwnershipSite);
    };
    let borrowed = only(
        block.stmts.iter().filter_map(|statement| {
            if let syn::Stmt::Expr(syn::Expr::ForLoop(loop_), None) = statement
                && tokens(&loop_.expr) == tokens(&quote!(&mut capped))
            {
                Some(loop_)
            } else {
                None
            }
        }),
        run.owner,
    )
    .map_err(|_error| CallerStorageRefusal::OwnershipSite)?;
    let sites = CallerStackExpressions::new(run, block);
    Ok(SourceLifeRule::ScopedRequestOwner {
        materialized: sites
            .site(initial.expr.as_ref())
            .map_err(|_error| CallerStorageRefusal::OwnershipSite)?,
        borrow_loop: sites
            .site(borrowed)
            .map_err(|_error| CallerStorageRefusal::OwnershipSite)?,
    })
}

fn reporting_handoff_rule(ast: &CallerAst) -> Result<SourceLifeRule, CallerStorageRefusal> {
    let run = context_anchor(SourceRole::ExchangeRun, "run_auction");
    let fold = context_anchor(SourceRole::ExchangeRun, "fold_prefanout_bookkeeping");
    let block = schema_storage_body(ast, fold)?;
    statement(
        block,
        fold,
        0,
        &syn::parse_quote! {
            for (bidder, errs) in bidder_pre_errors {
                bundles.entry(bidder).or_default().errors.extend(errs);
            }
        },
    )
    .map_err(|_error| CallerStorageRefusal::OwnershipSite)?;
    let run_body = schema_storage_body(ast, run)?;
    let fold_call = only(
        run_body.stmts.iter().filter_map(|statement| {
            if let syn::Stmt::Expr(syn::Expr::Call(call), Some(_)) = statement
                && matches!(call.func.as_ref(), syn::Expr::Path(path)
                if path.path.is_ident("fold_prefanout_bookkeeping"))
            {
                Some(call)
            } else {
                None
            }
        }),
        run.owner,
    )
    .map_err(|_error| CallerStorageRefusal::OwnershipSite)?;
    let Some(syn::Stmt::Expr(syn::Expr::ForLoop(transfer), None)) = block.stmts.first() else {
        return Err(CallerStorageRefusal::OwnershipSite);
    };
    let [syn::Stmt::Expr(bundles, Some(_))] = transfer.body.stmts.as_slice() else {
        return Err(CallerStorageRefusal::OwnershipSite);
    };
    let run_sites = CallerStackExpressions::new(run, run_body);
    let fold_sites = CallerStackExpressions::new(fold, block);
    Ok(SourceLifeRule::ReportingHandoff {
        fold: run_sites
            .site(fold_call)
            .map_err(|_error| CallerStorageRefusal::OwnershipSite)?,
        bundles: fold_sites
            .site(bundles)
            .map_err(|_error| CallerStorageRefusal::OwnershipSite)?,
    })
}

fn reporting_messages(block: &syn::Block) -> Result<Vec<(String, u64)>, CallerStorageRefusal> {
    let Some(syn::Stmt::Local(binding)) = block.stmts.first() else {
        return Err(CallerStorageRefusal::MessageLiteral);
    };
    let Some(initial) = &binding.init else {
        return Err(CallerStorageRefusal::MessageLiteral);
    };
    let syn::Expr::Match(reasons) = initial.expr.as_ref() else {
        return Err(CallerStorageRefusal::MessageLiteral);
    };
    reasons
        .arms
        .iter()
        .map(|arm| {
            let syn::Expr::Tuple(pair) = arm.body.as_ref() else {
                return Err(CallerStorageRefusal::MessageLiteral);
            };
            let elements = pair.elems.iter().collect::<Vec<_>>();
            let [_, syn::Expr::Lit(message)] = elements.as_slice() else {
                return Err(CallerStorageRefusal::MessageLiteral);
            };
            let syn::Lit::Str(literal) = &message.lit else {
                return Err(CallerStorageRefusal::MessageLiteral);
            };
            let bytes = u64::try_from(literal.value().len())
                .map_err(|_error| CallerStorageRefusal::MessageLiteral)?;
            Ok((tokens(&arm.pat), bytes))
        })
        .collect()
}

fn checked_reporting_sink(sources: &ParsedSources) -> Result<(), CallerStorageRefusal> {
    let run_owner = Owner::Context(SourceRole::ExchangeRun);
    let file = sources
        .file(run_owner)
        .map_err(|_error| CallerStorageRefusal::ReportingMapType)?;
    let output = only(
        file.items.iter().filter_map(|item| {
            if let syn::Item::Struct(structure) = item
                && structure.ident == "MakeRequestsOutput"
            {
                Some(structure)
            } else {
                None
            }
        }),
        run_owner,
    )
    .map_err(|_error| CallerStorageRefusal::ReportingMapType)?;
    if !output.generics.params.is_empty() || output.generics.where_clause.is_some() {
        return Err(CallerStorageRefusal::ReportingMapType);
    }
    let errors = only(
        output.fields.iter().filter(|field| {
            field
                .ident
                .as_ref()
                .is_some_and(|name| name == "bidder_pre_errors")
        }),
        run_owner,
    )
    .map_err(|_error| CallerStorageRefusal::ReportingMapType)?;
    let expected: syn::Type = syn::parse_quote!(BTreeMap<BidderName, Vec<ErrorEntry>>);
    same(run_owner, &errors.ty, &expected)
        .map_err(|_error| CallerStorageRefusal::ReportingMapType)?;
    if !errors.attrs.is_empty() {
        return Err(CallerStorageRefusal::ReportingMapType);
    }
    imports(
        sources,
        Owner::Context(SourceRole::ExchangeSchema),
        &[("MakeRequestsOutput", "super::MakeRequestsOutput")],
    )
    .map_err(|_error| CallerStorageRefusal::ReportingMapType)?;
    for local in ["std", "Vec"] {
        for owner in [
            Owner::Caller(CallerUnit::ExchangeRoot),
            Owner::Context(SourceRole::ExchangeRun),
            Owner::Context(SourceRole::ExchangeSchema),
        ] {
            checked_prelude_name(sources, owner, local)?;
        }
    }
    Ok(())
}

fn checked_prelude_name(
    sources: &ParsedSources,
    owner: Owner,
    name: &str,
) -> Result<(), CallerStorageRefusal> {
    let gap = CallerStorageRefusal::StandardVectorBinding;
    let file = sources.file(owner).map_err(|_error| gap)?;
    if !root_attributes(file) {
        return Err(gap);
    }
    for item in &file.items {
        let shadow = if let syn::Item::Use(import) = item {
            let mut leaves = Vec::new();
            import_leaves(&import.tree, "", &mut leaves);
            leaves
                .iter()
                .any(|(local, _)| local == name || local == "*")
        } else if let syn::Item::Struct(definition) = item {
            definition.ident == name
        } else if let syn::Item::Enum(definition) = item {
            definition.ident == name
        } else if let syn::Item::Type(definition) = item {
            definition.ident == name
        } else if let syn::Item::Union(definition) = item {
            definition.ident == name
        } else if let syn::Item::Trait(definition) = item {
            definition.ident == name
        } else if let syn::Item::TraitAlias(definition) = item {
            definition.ident == name
        } else if let syn::Item::Mod(definition) = item {
            definition.ident == name
        } else {
            !matches!(
                item,
                syn::Item::Const(_) | syn::Item::Static(_) | syn::Item::Fn(_) | syn::Item::Impl(_)
            )
        };
        if shadow {
            return Err(gap);
        }
    }
    Ok(())
}

// Retain the already selected signatures; no source bytes are read or parsed.
fn retain_checked_signatures(
    sources: &ParsedSources,
    matched: &[Matched],
) -> Vec<CheckedCallerSignature> {
    matched
        .iter()
        .map(|function| {
            let mut nominal_imports = BTreeMap::new();
            let mut type_walk = Ok(());
            for input in &function.signature.inputs {
                if let syn::FnArg::Typed(parameter) = input {
                    type_walk = type_walk.and_then(|()| {
                        retain_signature_imports(
                            sources,
                            function.anchor.owner,
                            &parameter.ty,
                            &mut nominal_imports,
                        )
                    });
                }
            }
            if let syn::ReturnType::Type(_, ty) = &function.signature.output {
                type_walk = type_walk.and_then(|()| {
                    retain_signature_imports(
                        sources,
                        function.anchor.owner,
                        ty,
                        &mut nominal_imports,
                    )
                });
            }
            CheckedCallerSignature {
                source: function.anchor,
                signature: function.signature.clone(),
                nominal_imports,
                type_walk,
            }
        })
        .collect()
}

fn retain_signature_imports(
    sources: &ParsedSources,
    owner: Owner,
    ty: &syn::Type,
    bindings: &mut BTreeMap<&'static str, Result<&'static str, CallerTypeBindingGap>>,
) -> Result<(), CallerTypeBindingGap> {
    match ty {
        syn::Type::Reference(reference) => {
            retain_signature_imports(sources, owner, &reference.elem, bindings)
        }
        syn::Type::Path(path) if path.qself.is_none() => {
            for local in [
                "BidRequest",
                "ErrorEntry",
                "PerBidderRequest",
                "NormalizedBidRequest",
            ] {
                if path.path.is_ident(local) && !bindings.contains_key(local) {
                    bindings.insert(local, checked_nominal_import(sources, owner, local));
                }
            }
            for segment in &path.path.segments {
                if let syn::PathArguments::AngleBracketed(arguments) = &segment.arguments {
                    for generic_argument in &arguments.args {
                        if let syn::GenericArgument::Type(argument_type) = generic_argument {
                            retain_signature_imports(sources, owner, argument_type, bindings)?;
                        }
                    }
                }
            }
            Ok(())
        }
        syn::Type::Array(_)
        | syn::Type::FnPtr(_)
        | syn::Type::Group(_)
        | syn::Type::ImplTrait(_)
        | syn::Type::Infer(_)
        | syn::Type::Macro(_)
        | syn::Type::Never(_)
        | syn::Type::Paren(_)
        | syn::Type::Path(_)
        | syn::Type::Ptr(_)
        | syn::Type::Slice(_)
        | syn::Type::TraitObject(_)
        | syn::Type::Tuple(_)
        | syn::Type::Verbatim(_) => Ok(()),
        _ => Err(CallerTypeBindingGap::NotProjected),
    }
}

// These are only the requested ownership identities in existing matched
// signatures, not an own-type roster or a general Rust name resolver.
fn checked_nominal_import(
    sources: &ParsedSources,
    owner: Owner,
    local: &'static str,
) -> Result<&'static str, CallerTypeBindingGap> {
    use SourceRole::{ExchangeRun, ExchangeSchema, ExchangeSplit};

    let canonical = match local {
        "BidRequest" => "auctioneer_openrtb::types::bid_request::BidRequest",
        "ErrorEntry" => "auctioneer_exchange::response::ErrorEntry",
        "PerBidderRequest" => "auctioneer_exchange::split::PerBidderRequest",
        "NormalizedBidRequest" => "auctioneer_openrtb::normalized::NormalizedBidRequest",
        _ => return Err(CallerTypeBindingGap::NotProjected),
    };
    let hops: &[(SourceRole, &str)] = match (owner, local) {
        (Owner::Context(ExchangeRun), "NormalizedBidRequest") => {
            &[(ExchangeRun, "auctioneer_openrtb::NormalizedBidRequest")]
        }
        (Owner::Context(ExchangeSchema), "BidRequest") => &[(
            ExchangeSchema,
            "auctioneer_openrtb::types::bid_request::BidRequest",
        )],
        (Owner::Context(ExchangeRun), "BidRequest") => &[(
            ExchangeRun,
            "auctioneer_openrtb::types::bid_request::BidRequest",
        )],
        (Owner::Context(ExchangeSplit), "BidRequest") => &[(
            ExchangeSplit,
            "auctioneer_openrtb::types::bid_request::BidRequest",
        )],
        (Owner::Context(ExchangeSchema), "ErrorEntry") => &[
            (ExchangeSchema, "super::ErrorEntry"),
            (ExchangeRun, "crate::response::ErrorEntry"),
        ],
        (Owner::Context(ExchangeSchema), "PerBidderRequest") => &[
            (ExchangeSchema, "super::PerBidderRequest"),
            (ExchangeRun, "crate::split::PerBidderRequest"),
        ],
        (Owner::Context(ExchangeRun), "ErrorEntry") => {
            &[(ExchangeRun, "crate::response::ErrorEntry")]
        }
        (Owner::Context(ExchangeSplit), "ErrorEntry") => {
            &[(ExchangeSplit, "crate::response::ErrorEntry")]
        }
        (Owner::Context(ExchangeRun), "PerBidderRequest") => {
            &[(ExchangeRun, "crate::split::PerBidderRequest")]
        }
        (Owner::Context(ExchangeSplit), "PerBidderRequest") => {
            // This is the checked local declaration, not an import hop.
            // Its exact existing identity recipe must still succeed; the
            // retirement join then uses the paired graph's canonical root.
            bidder_identity_bindings(sources).map_err(|_error| {
                CallerTypeBindingGap::ImportBinding {
                    source: ExchangeSplit,
                    local,
                }
            })?;
            &[]
        }
        _ => return Err(CallerTypeBindingGap::NotProjected),
    };
    for &(source, target) in hops {
        imports(sources, Owner::Context(source), &[(local, target)])
            .map_err(|_error| CallerTypeBindingGap::ImportBinding { source, local })?;
    }
    Ok(canonical)
}

// These sites come from the original selected ASTs after the existing source,
// type and import gates. The expression census is local to those bodies only.
struct CallerStackExpressions {
    source: SourceAnchor,
    expressions: Vec<String>,
}

impl CallerStackExpressions {
    fn new(source: SourceAnchor, block: &syn::Block) -> Self {
        let mut syntax = block.clone();
        let mut selected = Self {
            source,
            expressions: Vec::new(),
        };
        selected.visit_block_mut(&mut syntax);
        selected
    }

    fn site(&self, syntax: &impl ToTokens) -> Result<CallerStackSite, CallerStackRefusal> {
        let expression = tokens(syntax);
        only(
            self.expressions
                .iter()
                .filter(|actual| *actual == &expression),
            self.source.owner,
        )
        .map_err(|_error| CallerStackRefusal::NotDerived)?;
        Ok(CallerStackSite {
            source: self.source,
            expression,
        })
    }
}

impl visit_mut::VisitMut for CallerStackExpressions {
    fn visit_expr_mut(&mut self, i: &mut syn::Expr) {
        self.expressions.push(tokens(i));
        visit_mut::visit_expr_mut(self, i);
    }

    fn visit_arm_mut(&mut self, i: &mut syn::Arm) {
        // A return-site arm excludes its separator, not its pattern/body.
        let mut returned = i.clone();
        returned.comma = None;
        self.expressions.push(tokens(&returned));
        visit_mut::visit_arm_mut(self, i);
    }
}

struct SchemaAdmissionSites {
    entry: CallerStackSite,
    validation: CallerStackSite,
    native_call: CallerStackSite,
    expiry_closure: CallerStackSite,
    expiry_clock_call: CallerStackSite,
    unavailable_error: CallerStackSite,
    unavailable_push: CallerStackSite,
    unavailable_return: CallerStackSite,
    unavailable_value: String,
    final_result: CallerStackSite,
}

struct SchemaPredicateSites {
    retain_call: CallerStackSite,
    predicate: CallerStackSite,
    result_call: CallerStackSite,
    receiver: SchemaReceiverSites,
    invalid_error: CallerStackSite,
    invalid_push: CallerStackSite,
    success: CallerStackSite,
    accepted_value: String,
    rejected: CallerStackSite,
    missing_error: String,
}

struct SchemaReceiverSites {
    option_view: CallerStackSite,
    option_then: CallerStackSite,
    callback: CallerStackSite,
    json_field_view: CallerStackSite,
    missing: CallerStackSite,
}

fn schema_stack_receiver_sites(
    source: SourceAnchor,
    block: &syn::Block,
    result: &syn::ExprMethodCall,
) -> Result<SchemaReceiverSites, CallerStackRefusal> {
    let syn::Expr::MethodCall(missing) = result.receiver.as_ref() else {
        return Err(CallerStackRefusal::NotDerived);
    };
    let syn::Expr::MethodCall(option_then) = missing.receiver.as_ref() else {
        return Err(CallerStackRefusal::NotDerived);
    };
    let syn::Expr::MethodCall(option_view) = option_then.receiver.as_ref() else {
        return Err(CallerStackRefusal::NotDerived);
    };
    let Some(syn::Expr::Closure(callback)) = option_then.args.first() else {
        return Err(CallerStackRefusal::NotDerived);
    };
    let syn::Expr::MethodCall(json_field_view) = callback.body.as_ref() else {
        return Err(CallerStackRefusal::NotDerived);
    };
    if missing.method != "ok_or"
        || option_then.method != "and_then"
        || option_view.method != "as_ref"
        || json_field_view.method != "as_ref"
        || option_then.args.len() != 1
        || callback.inputs.len() != 1
        || !option_view.args.is_empty()
        || !json_field_view.args.is_empty()
    {
        return Err(CallerStackRefusal::NotDerived);
    }
    let expressions = CallerStackExpressions::new(source, block);
    Ok(SchemaReceiverSites {
        option_view: expressions.site(option_view)?,
        option_then: expressions.site(option_then)?,
        callback: expressions.site(callback)?,
        json_field_view: expressions.site(json_field_view)?,
        missing: expressions.site(missing)?,
    })
}

#[derive(Clone, Copy)]
struct SchemaPredicateNodes<'a> {
    retain_call: &'a syn::ExprMethodCall,
    predicate: &'a syn::ExprClosure,
    result_call: &'a syn::ExprMethodCall,
    missing_reason: &'a syn::Expr,
    success: &'a syn::Arm,
    rejection: &'a syn::Arm,
}

struct SchemaCallerStackBasis {
    admit: SourceAnchor,
    retain: SourceAnchor,
    error: SourceAnchor,
    native: SourceAnchor,
    admission: SchemaAdmissionSites,
    predicate: SchemaPredicateSites,
    message: CallerStackSite,
}

fn schema_stack_body(
    matched: &[Matched],
    anchor: SourceAnchor,
) -> Result<&syn::Block, CallerStackRefusal> {
    only(
        matched.iter().filter(|function| function.anchor == anchor),
        anchor.owner,
    )
    .map(|function| &function.body)
    .map_err(|_error| CallerStackRefusal::NotDerived)
}

fn schema_stack_admission_profile(
    block: &syn::Block,
    anchor: SourceAnchor,
) -> Result<(), CallerStackRefusal> {
    for (ordinal, expected) in [
        syn::parse_quote! {
            let mandatory = native_schema_required(pbr.base.as_str());
        },
        syn::parse_quote! {
            let funded_legacy = ctx.schema_scratch_bytes >= NATIVE_SCHEMA_SCRATCH_BYTES
                && native_schema_available(pbr.base.as_str());
        },
    ]
    .iter()
    .enumerate()
    {
        statement(block, anchor, ordinal, expected)
            .map_err(|_error| CallerStackRefusal::NotDerived)?;
    }
    statement(
        block,
        anchor,
        5,
        &syn::parse_quote! {
            retain_valid(&mut pbr.request, errors, |value| {
                validate_native_parameters(pbr.base.as_str(), value, &mut out.schema_work, || {
                    ctx.clock.now_monotonic() >= tmax.deadline.deadline_at
                })
            });
        },
    )
    .map_err(|_error| CallerStackRefusal::NotDerived)
}

fn schema_stack_expiry_sites(
    block: &syn::Block,
    source: SourceAnchor,
    native: &syn::ExprCall,
) -> Result<(CallerStackSite, CallerStackSite), CallerStackRefusal> {
    let Some(syn::Expr::Closure(expiry)) = native.args.last() else {
        return Err(CallerStackRefusal::NotDerived);
    };
    let syn::Expr::Block(body) = expiry.body.as_ref() else {
        return Err(CallerStackRefusal::NotDerived);
    };
    let [syn::Stmt::Expr(syn::Expr::Binary(comparison), None)] = body.block.stmts.as_slice() else {
        return Err(CallerStackRefusal::NotDerived);
    };
    let syn::Expr::MethodCall(clock) = comparison.left.as_ref() else {
        return Err(CallerStackRefusal::NotDerived);
    };
    if !expiry.inputs.is_empty()
        || !matches!(comparison.op, syn::BinOp::Ge(_))
        || !clock.args.is_empty()
    {
        return Err(CallerStackRefusal::NotDerived);
    }
    // The existing whole admission profile pins receiver, deadline and call.
    let expressions = CallerStackExpressions::new(source, block);
    Ok((expressions.site(expiry)?, expressions.site(clock)?))
}

fn schema_stack_admission(
    block: &syn::Block,
    source: SourceAnchor,
) -> Result<SchemaAdmissionSites, CallerStackRefusal> {
    schema_stack_admission_profile(block, source)?;
    let [
        _,
        _,
        _,
        _,
        syn::Stmt::Expr(syn::Expr::If(unavailable), None),
        syn::Stmt::Expr(syn::Expr::Call(entry), Some(_)),
        syn::Stmt::Expr(final_result, None),
    ] = block.stmts.as_slice()
    else {
        return Err(CallerStackRefusal::NotDerived);
    };
    let Some(syn::Expr::Closure(validation)) = entry.args.last() else {
        return Err(CallerStackRefusal::NotDerived);
    };
    let syn::Expr::Block(validation_body) = validation.body.as_ref() else {
        return Err(CallerStackRefusal::NotDerived);
    };
    let [syn::Stmt::Expr(syn::Expr::Call(native_call), None)] =
        validation_body.block.stmts.as_slice()
    else {
        return Err(CallerStackRefusal::NotDerived);
    };
    let [
        syn::Stmt::Expr(syn::Expr::MethodCall(unavailable_push), Some(_)),
        syn::Stmt::Expr(syn::Expr::Return(unavailable_return), Some(_)),
    ] = unavailable.then_branch.stmts.as_slice()
    else {
        return Err(CallerStackRefusal::NotDerived);
    };
    let Some(syn::Expr::Call(unavailable_error)) = unavailable_push.args.first() else {
        return Err(CallerStackRefusal::NotDerived);
    };
    let Some(unavailable_value) = &unavailable_return.expr else {
        return Err(CallerStackRefusal::NotDerived);
    };
    let (expiry_closure, expiry_clock_call) =
        schema_stack_expiry_sites(block, source, native_call)?;
    let expressions = CallerStackExpressions::new(source, block);
    Ok(SchemaAdmissionSites {
        entry: expressions.site(entry)?,
        validation: expressions.site(validation)?,
        native_call: expressions.site(native_call)?,
        expiry_closure,
        expiry_clock_call,
        unavailable_error: expressions.site(unavailable_error)?,
        unavailable_push: expressions.site(unavailable_push)?,
        unavailable_return: expressions.site(unavailable_return)?,
        unavailable_value: expressions.site(unavailable_value.as_ref())?.expression,
        final_result: expressions.site(final_result)?,
    })
}

fn schema_stack_predicate(
    block: &syn::Block,
    source: SourceAnchor,
) -> Result<SchemaPredicateSites, CallerStackRefusal> {
    let [syn::Stmt::Expr(syn::Expr::MethodCall(retain_call), Some(_))] = block.stmts.as_slice()
    else {
        return Err(CallerStackRefusal::NotDerived);
    };
    let Some(syn::Expr::Closure(predicate)) = retain_call.args.first() else {
        return Err(CallerStackRefusal::NotDerived);
    };
    let syn::Expr::Block(predicate_body) = predicate.body.as_ref() else {
        return Err(CallerStackRefusal::NotDerived);
    };
    let [
        syn::Stmt::Local(result),
        syn::Stmt::Expr(syn::Expr::Match(branches), None),
    ] = predicate_body.block.stmts.as_slice()
    else {
        return Err(CallerStackRefusal::NotDerived);
    };
    let Some(initializer) = &result.init else {
        return Err(CallerStackRefusal::NotDerived);
    };
    let syn::Expr::MethodCall(result_call) = initializer.expr.as_ref() else {
        return Err(CallerStackRefusal::NotDerived);
    };
    let syn::Expr::MethodCall(missing) = result_call.receiver.as_ref() else {
        return Err(CallerStackRefusal::NotDerived);
    };
    let Some(missing_reason) = missing.args.first() else {
        return Err(CallerStackRefusal::NotDerived);
    };
    let [success, rejection] = branches.arms.as_slice() else {
        return Err(CallerStackRefusal::NotDerived);
    };
    schema_stack_predicate_result(
        source,
        block,
        SchemaPredicateNodes {
            retain_call,
            predicate,
            result_call,
            missing_reason,
            success,
            rejection,
        },
    )
}

fn schema_stack_predicate_result(
    source: SourceAnchor,
    block: &syn::Block,
    nodes: SchemaPredicateNodes<'_>,
) -> Result<SchemaPredicateSites, CallerStackRefusal> {
    let SchemaPredicateNodes {
        retain_call,
        predicate,
        result_call,
        missing_reason,
        success,
        rejection,
    } = nodes;
    let syn::Expr::Block(rejected_body) = rejection.body.as_ref() else {
        return Err(CallerStackRefusal::NotDerived);
    };
    let [
        syn::Stmt::Expr(syn::Expr::MethodCall(invalid_push), Some(_)),
        syn::Stmt::Expr(rejected, None),
    ] = rejected_body.block.stmts.as_slice()
    else {
        return Err(CallerStackRefusal::NotDerived);
    };
    let Some(syn::Expr::Call(invalid_error)) = invalid_push.args.first() else {
        return Err(CallerStackRefusal::NotDerived);
    };
    let mut returned = success.clone();
    returned.comma = None;
    let expressions = CallerStackExpressions::new(source, block);
    expressions.site(missing_reason)?;
    Ok(SchemaPredicateSites {
        retain_call: expressions.site(retain_call)?,
        predicate: expressions.site(predicate)?,
        result_call: expressions.site(result_call)?,
        receiver: schema_stack_receiver_sites(source, block, result_call)?,
        invalid_error: expressions.site(invalid_error)?,
        invalid_push: expressions.site(invalid_push)?,
        success: expressions.site(&returned)?,
        accepted_value: expressions.site(success.body.as_ref())?.expression,
        rejected: expressions.site(rejected)?,
        missing_error: tokens(&quote!(Err(#missing_reason))),
    })
}

fn schema_stack_message(
    block: &syn::Block,
    source: SourceAnchor,
) -> Result<CallerStackSite, CallerStackRefusal> {
    let [_, syn::Stmt::Expr(syn::Expr::Struct(entry), None)] = block.stmts.as_slice() else {
        return Err(CallerStackRefusal::NotDerived);
    };
    let message = only(
        entry
            .fields
            .iter()
            .filter(|field| matches!(&field.member, syn::Member::Named(name) if name == "message")),
        source.owner,
    )
    .map_err(|_error| CallerStackRefusal::NotDerived)?;
    CallerStackExpressions::new(source, block).site(&message.expr)
}

fn caller_stack_whole(site: &CallerStackSite, phase: &'static str) -> CallerStackFrame {
    CallerStackFrame::WholeOperation {
        site: site.clone(),
        phase,
    }
}

fn caller_stack_path(
    phase: &'static str,
    at: &CallerStackSite,
    retained: &[CallerStackFrame],
    suffix: Vec<CallerStackFrame>,
) -> CallerStackPath {
    CallerStackPath {
        phase,
        at: at.clone(),
        active: retained.iter().cloned().chain(suffix).collect(),
    }
}

impl SchemaCallerStackBasis {
    fn retained_frames(&self) -> Vec<CallerStackFrame> {
        vec![
            CallerStackFrame::Own(self.admit),
            CallerStackFrame::Own(self.retain),
            caller_stack_whole(&self.predicate.retain_call, "retain"),
        ]
    }

    fn predicate_frames(&self) -> Vec<CallerStackFrame> {
        let mut active = self.retained_frames();
        active.push(CallerStackFrame::Callback(self.predicate.predicate.clone()));
        active
    }
}

fn schema_stack_validation_paths(basis: &SchemaCallerStackBasis) -> Vec<CallerStackPath> {
    use CallerStackFrame::{Callback, Own};

    let mut adapter = basis.predicate_frames();
    adapter.push(caller_stack_whole(
        &basis.predicate.result_call,
        "validation adapter",
    ));
    vec![
        caller_stack_path(
            "native validation",
            &basis.admission.native_call,
            &adapter,
            vec![
                Callback(basis.admission.validation.clone()),
                Own(basis.native),
            ],
        ),
        caller_stack_path(
            "missing parameters",
            &basis.predicate.result_call,
            &adapter,
            Vec::new(),
        ),
    ]
}

fn schema_stack_receiver_paths(basis: &SchemaCallerStackBasis) -> Vec<CallerStackPath> {
    use CallerStackFrame::{Callback, Own};
    let receiver = &basis.predicate.receiver;
    let predicate = basis.predicate_frames();
    vec![
        caller_stack_path(
            "optional extension view",
            &receiver.option_view,
            &predicate,
            vec![caller_stack_whole(
                &receiver.option_view,
                "optional extension view",
            )],
        ),
        caller_stack_path(
            "optional parameter adapter",
            &receiver.json_field_view,
            &predicate,
            vec![
                caller_stack_whole(&receiver.option_then, "optional parameter adapter"),
                Callback(receiver.callback.clone()),
                Own(SourceAnchor::json_field_view()),
            ],
        ),
        caller_stack_path(
            "missing parameter conversion",
            &receiver.missing,
            &predicate,
            vec![caller_stack_whole(
                &receiver.missing,
                "missing parameter conversion",
            )],
        ),
    ]
}

fn schema_stack_reporting_paths(basis: &SchemaCallerStackBasis) -> Vec<CallerStackPath> {
    use CallerStackFrame::Own;

    let predicate = basis.predicate_frames();
    let admission = [Own(basis.admit)];
    let evaluation = vec![
        Own(basis.error),
        caller_stack_whole(&basis.message, "report message"),
    ];
    vec![
        caller_stack_path(
            "schema error evaluation",
            &basis.predicate.invalid_error,
            &predicate,
            evaluation.clone(),
        ),
        caller_stack_path(
            "schema error push",
            &basis.predicate.invalid_push,
            &predicate,
            vec![caller_stack_whole(
                &basis.predicate.invalid_push,
                "report transfer",
            )],
        ),
        caller_stack_path(
            "unavailable error evaluation",
            &basis.admission.unavailable_error,
            &admission,
            evaluation,
        ),
        caller_stack_path(
            "unavailable error push",
            &basis.admission.unavailable_push,
            &admission,
            vec![caller_stack_whole(
                &basis.admission.unavailable_push,
                "unavailable transfer",
            )],
        ),
        caller_stack_path(
            "unavailable return",
            &basis.admission.unavailable_return,
            &admission,
            Vec::new(),
        ),
    ]
}

fn schema_stack_cleanup_paths(basis: &SchemaCallerStackBasis) -> Vec<CallerStackPath> {
    let predicate = basis.predicate_frames();
    let retained = basis.retained_frames();
    let admission = [CallerStackFrame::Own(basis.admit)];
    // Protocol/cleanup slots are requirements, not dependency-internal proofs.
    // Rejected Imp retirement retains Vec::retain, not its returned predicate.
    vec![
        caller_stack_path(
            "predicate cleanup",
            &basis.predicate.predicate,
            &predicate,
            vec![caller_stack_whole(
                &basis.predicate.predicate,
                "predicate cleanup",
            )],
        ),
        caller_stack_path(
            "report cleanup",
            &basis.predicate.invalid_push,
            &predicate,
            vec![caller_stack_whole(
                &basis.predicate.invalid_push,
                "report cleanup",
            )],
        ),
        caller_stack_path(
            "unavailable report cleanup",
            &basis.admission.unavailable_push,
            &admission,
            vec![caller_stack_whole(
                &basis.admission.unavailable_push,
                "unavailable report cleanup",
            )],
        ),
        caller_stack_path(
            "rejected impression cleanup",
            &basis.predicate.retain_call,
            &retained,
            vec![caller_stack_whole(
                &basis.predicate.retain_call,
                "rejected impression cleanup",
            )],
        ),
    ]
}

fn schema_stack_requirement(
    site: &CallerStackSite,
    phase: &'static str,
    operation: &'static str,
) -> CallerStackRequirement {
    CallerStackRequirement {
        site: site.clone(),
        phase,
        operation,
        exits: vec![
            CallerStackExit::Normal,
            CallerStackExit::ReturnedError,
            CallerStackExit::Unwind,
        ],
        target_bytes: None,
        target_binding: None,
    }
}

fn schema_stack_requirements(basis: &SchemaCallerStackBasis) -> Vec<CallerStackRequirement> {
    let mut requirements = vec![
        schema_stack_requirement(
            &basis.predicate.retain_call,
            "retain",
            "Vec::retain whole operation including predicate protocol",
        ),
        schema_stack_requirement(
            &basis.predicate.result_call,
            "validation adapter",
            "Result::and_then whole operation including validation callback protocol",
        ),
        schema_stack_requirement(
            &basis.message,
            "report message",
            "message Into<String> whole operation including partial/error/unwind cleanup",
        ),
        schema_stack_requirement(
            &basis.predicate.invalid_push,
            "report transfer",
            "Vec::push whole operation including schema-created ErrorEntry transfer/cleanup",
        ),
        schema_stack_requirement(
            &basis.admission.unavailable_push,
            "unavailable transfer",
            "Vec::push whole operation including unavailable ErrorEntry transfer/cleanup",
        ),
        schema_stack_requirement(
            &basis.predicate.predicate,
            "predicate cleanup",
            "retain predicate local/error ordinary/unwind cleanup whole operation",
        ),
        schema_stack_requirement(
            &basis.predicate.invalid_push,
            "report cleanup",
            "schema-created report temporary/partial/error/unwind cleanup whole operation",
        ),
        schema_stack_requirement(
            &basis.admission.unavailable_push,
            "unavailable report cleanup",
            "unavailable report temporary/partial/error/unwind cleanup whole operation",
        ),
        schema_stack_requirement(
            &basis.predicate.retain_call,
            "rejected impression cleanup",
            "Vec::retain rejected Imp ordinary/error/unwind cleanup whole operation",
        ),
    ];
    requirements.extend([
        schema_stack_requirement(
            &basis.predicate.receiver.option_view,
            "optional extension view",
            "Option::as_ref whole operation",
        ),
        schema_stack_requirement(
            &basis.predicate.receiver.option_then,
            "optional parameter adapter",
            "Option::and_then whole operation including callback protocol and cleanup",
        ),
        schema_stack_requirement(
            &basis.predicate.receiver.missing,
            "missing parameter conversion",
            "Option::ok_or whole operation",
        ),
    ]);
    requirements
}

fn schema_stack_receiver_coverage(
    stack: &CallerStackContract,
    block: &syn::Block,
    retain: SourceAnchor,
) -> Result<(), CallerStackRefusal> {
    use CallerStackFrame::{Callback, Own};
    let calls = original_calls(&retain.function_identity(), block);
    if calls.len() != 8 {
        return Err(CallerStackRefusal::NotDerived);
    }
    for (ordinal, phase) in [
        (0, "retain"),
        (1, "validation adapter"),
        (2, "missing parameter conversion"),
        (3, "optional parameter adapter"),
        (4, "optional extension view"),
        (6, "report transfer"),
    ] {
        let call = calls.get(ordinal).ok_or(CallerStackRefusal::NotDerived)?;
        if call.ordinal != ordinal
            || stack
                .requirements
                .iter()
                .filter(|row| {
                    row.site.source == retain
                        && row.site.expression == call.expression
                        && row.phase == phase
                })
                .count()
                != 1
        {
            return Err(CallerStackRefusal::NotDerived);
        }
    }
    for (ordinal, owner) in [
        (5, SourceAnchor::json_field_view()),
        (7, context_anchor(SourceRole::ExchangeSchema, "error")),
    ] {
        let frame = Own(owner);
        let call = calls.get(ordinal).ok_or(CallerStackRefusal::NotDerived)?;
        if !stack.own_frames.iter().any(|(entry, _)| entry == &frame)
            || !stack.paths.iter().any(|path| {
                path.at.source == retain
                    && path.at.expression == call.expression
                    && path.active.contains(&frame)
            })
        {
            return Err(CallerStackRefusal::NotDerived);
        }
    }
    let expected_callback: syn::Expr = syn::parse_quote!(|ext| ext.bidder.as_ref());
    let callback = stack
        .paths
        .iter()
        .find(|path| path.phase == "optional parameter adapter")
        .and_then(|path| {
            path.active.iter().find(|frame| {
                matches!(frame, Callback(site)
            if site.expression == tokens(&expected_callback))
            })
        })
        .ok_or(CallerStackRefusal::NotDerived)?;
    if !stack.own_frames.iter().any(|(frame, _)| frame == callback) {
        return Err(CallerStackRefusal::NotDerived);
    }
    Ok(())
}

fn schema_stack_before(basis: &SchemaCallerStackBasis) -> Vec<(CallerStackSite, CallerStackSite)> {
    vec![
        (
            basis.predicate.result_call.clone(),
            basis.predicate.invalid_error.clone(),
        ),
        (
            basis.predicate.invalid_error.clone(),
            basis.predicate.invalid_push.clone(),
        ),
        (
            basis.admission.unavailable_error.clone(),
            basis.admission.unavailable_push.clone(),
        ),
        (
            basis.predicate.invalid_push.clone(),
            basis.predicate.rejected.clone(),
        ),
        (
            basis.admission.unavailable_push.clone(),
            basis.admission.unavailable_return.clone(),
        ),
    ]
}

fn schema_stack_returns(basis: &SchemaCallerStackBasis) -> Vec<(CallerStackSite, String)> {
    vec![
        (
            basis.predicate.result_call.clone(),
            basis.predicate.missing_error.clone(),
        ),
        (
            basis.predicate.success.clone(),
            basis.predicate.accepted_value.clone(),
        ),
        (
            basis.predicate.rejected.clone(),
            basis.predicate.rejected.expression.clone(),
        ),
        (
            basis.admission.unavailable_return.clone(),
            basis.admission.unavailable_value.clone(),
        ),
        (
            basis.admission.final_result.clone(),
            basis.admission.final_result.expression.clone(),
        ),
    ]
}

// Only the selected admission/retention/reporting nesting is projected. The
// existing source window and type/call selectors still own provenance; neither
// whole-auction work nor native-callee internals are derived here.
fn schema_caller_stack(matched: &[Matched]) -> Result<CallerStackContract, CallerStackRefusal> {
    use CallerStackFrame::{Callback, Own};

    let admit = context_anchor(SourceRole::ExchangeSchema, "admit");
    let retain = context_anchor(SourceRole::ExchangeSchema, "retain_valid");
    let error = context_anchor(SourceRole::ExchangeSchema, "error");
    let admission_body = schema_stack_body(matched, admit)?;
    let predicate_body = schema_stack_body(matched, retain)?;
    let error_body = schema_stack_body(matched, error)?;
    schema_scope_gates(matched).map_err(|_error| CallerStackRefusal::NotDerived)?;
    schema_error_reporting_gates(matched).map_err(|_error| CallerStackRefusal::NotDerived)?;
    let basis = SchemaCallerStackBasis {
        admit,
        retain,
        error,
        native: context_anchor(SourceRole::Native, "validate_native_parameters"),
        admission: schema_stack_admission(admission_body, admit)?,
        predicate: schema_stack_predicate(predicate_body, retain)?,
        message: schema_stack_message(error_body, error)?,
    };
    let mut paths = schema_stack_validation_paths(&basis);
    paths.extend(schema_stack_reporting_paths(&basis));
    paths.extend(schema_stack_cleanup_paths(&basis));
    paths.extend(schema_stack_receiver_paths(&basis));
    let stack = CallerStackContract {
        entry: basis.admission.entry.clone(),
        expiry_closure: basis.admission.expiry_closure.clone(),
        expiry_clock_call: basis.admission.expiry_clock_call.clone(),
        own_frames: vec![
            (Own(admit), None),
            (Own(retain), None),
            (Own(error), None),
            (Own(basis.native), None),
            (Callback(basis.predicate.predicate.clone()), None),
            (Callback(basis.admission.validation.clone()), None),
            (Callback(basis.predicate.receiver.callback.clone()), None),
            (Own(SourceAnchor::json_field_view()), None),
        ],
        paths,
        before: schema_stack_before(&basis),
        returns: schema_stack_returns(&basis),
        requirements: schema_stack_requirements(&basis),
    };
    schema_stack_receiver_coverage(&stack, predicate_body, retain)?;
    Ok(stack)
}

fn derive_matched_caller(
    parsed: &ParsedSources,
    matched: &[Matched],
) -> Result<CallerContract, Refusal> {
    core_gates(matched, parsed)
        .inspect_err(|_error| super::source_refusal("caller/core_gates", None))?;
    policy_gates(matched)
        .inspect_err(|_error| super::source_refusal("caller/policy_gates", None))?;
    storage_gates(matched)
        .inspect_err(|_error| super::source_refusal("caller/storage_gates", None))?;
    operation_gates(matched)
        .inspect_err(|_error| super::source_refusal("caller/operation_gates", None))?;
    identity_helper_gates(matched)
        .inspect_err(|_error| super::source_refusal("caller/identity_helper_gates", None))?;
    requested_key_writes(matched)
        .inspect_err(|_error| super::source_refusal("caller/requested_key_writes", None))?;
    split_gates(matched).inspect_err(|_error| super::source_refusal("caller/split_gates", None))?;
    run_locals(matched, parsed)
        .inspect_err(|_error| super::source_refusal("caller/run_locals", None))?;
    let reporting = context_anchor(super::SourceRole::ExchangeRun, "fold_prefanout_bookkeeping");
    // Ownership evidence only; schema-owned pricing stops at admission return.
    statement(
        body(matched, reporting)?,
        reporting,
        0,
        &syn::parse_quote! {
            for (bidder, errs) in bidder_pre_errors {
                bundles.entry(bidder).or_default().errors.extend(errs);
            }
        },
    )?;
    scope_recipes(parsed, matched)
        .inspect_err(|_error| super::source_refusal("caller/scope_recipes", None))?;
    let scope_guards = schema_scope_gates(matched)?;
    schema_error_reporting_gates(matched)?;
    let (original_impressions_upper, effective_bidder_cap, scoped_nodes_upper) =
        expressions(parsed, matched)?;
    Ok(CallerContract {
        original_impressions_upper,
        effective_bidder_cap,
        scoped_nodes_upper,
        required_borrow: BorrowDuty::UnchangedBidderParametersFromScopedEnsure,
        parameter_borrow_preserved: None,
        source_chain: matched.iter().map(|function| function.anchor).collect(),
        schema_stack: schema_caller_stack(matched),
        scope_guards,
        cleanup_duties: vec![
            CleanupDuty::RejectedImpression,
            CleanupDuty::RetainErrorAndUnwind,
            CleanupDuty::ScopedRequestRelease,
            CleanupDuty::PartialMaterialization,
        ],
        unresolved_helpers: vec![
            "authentic parent and remaining type ancestry",
            "integer ordering/conversion semantics and costs",
            "typed JSON and normalization impression preservation",
            "Vec/BTreeSet/BTreeMap cardinality and iterator protocols",
            "scoped parameter preservation after ensure",
        ],
        panic_unwinds: None,
        cleanup_work: None,
        tree_navigation_work: None,
        compiled_artifact_binding: None,
    })
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::context::check_sources;
    use super::{
        BorrowDuty, BorrowedCallerSource, CALLER_PATHS, CallerContract, CallerStackContract,
        CallerStackExit, CallerStackFrame, CallerStackPath, CallerStackRefusal,
        CallerStackRequirement, CallerStackSite, CallerUnit, CapExpression, CapField, CleanupDuty,
        GuardSource, Owner, Refusal, ScopeGuard, SourceAnchor, check_context_receipt, match_method,
        method_rule, tokens,
    };
    use crate::schema_build::application::CapturedSeed;
    use crate::schema_residency::descriptor::ValidationView;
    use crate::schema_validation::handoff::SourceInputs;
    use crate::schema_validation::work::{
        BUDGET, ContextBinding, ContextSources, DISPATCH_GENERATOR, EXCHANGE_LIMITS, EXCHANGE_RUN,
        EXCHANGE_SCHEMA, EXCHANGE_SPLIT, FORMATS, INPUT, JSON_FIELD, JSON_SIZE, NATIVE,
        Refusal as ContextRefusal, SourceRole, bind_attempt_context, context_source_paths,
    };
    use quote::{ToTokens as _, quote};
    use serde_json::{Value, json};
    use sha2::{Digest as _, Sha256};
    use std::ptr::eq;
    use std::str::from_utf8;
    use syn::visit_mut::{self, VisitMut};

    #[test]
    fn schema_storage_source_retains_freshness_messages_and_ownership_sites() {
        let context = context();
        let rows = sources();
        let inspection =
            super::inspect_caller_sources(&context, &borrowed_sources(&rows), 0).unwrap();
        assert_checked_work_sources(&inspection);
        let source = inspection.storage_source().unwrap();
        assert_eq!(
            source
                .fixed_messages()
                .iter()
                .map(|(_, bytes)| *bytes)
                .collect::<Vec<_>>(),
            [25, 25, 42, 30]
        );
        assert_eq!(source.impressions(), &expected().original_impressions_upper);
        assert_eq!(source.bidders(), &expected().effective_bidder_cap);
        assert_eq!(source.scoped_nodes(), &expected().scoped_nodes_upper);
        let effects = source
            .rules()
            .iter()
            .map(assert_storage_rule)
            .collect::<Vec<_>>();
        assert_eq!(
            effects,
            [
                "vacant", "push", "push", "retain", "borrow", "expiry", "scope", "handoff"
            ]
        );
        assert_full_root_key_byte_sources(source.key_bytes());
        assert_eq!(
            inspection
                .checked_body(source.key_bytes().root_limit().source())
                .map(|_| ()),
            Ok(())
        );
    }

    fn assert_checked_work_sources(inspection: &super::CallerInspection) {
        let source = super::caller_anchor(CallerUnit::BidderTypes, "BidderName::as_str");
        let (body, calls) = inspection.checked_work_body(source).unwrap();
        let expected: syn::Block = syn::parse_quote!({ &self.0 });
        assert_eq!(tokens(body), tokens(&expected));
        assert!(calls.is_empty());
        let expected_signature: syn::Signature = syn::parse_quote!(fn as_str(&self) -> &str);
        assert_eq!(
            tokens(inspection.checked_work_signature(source).unwrap()),
            tokens(&expected_signature)
        );
        let declaration = inspection.checked_work_key_declaration().unwrap();
        assert_eq!(declaration.ident, "BidderName");
        assert_eq!(declaration.fields.len(), 1);
        let owner = Owner::Caller(CallerUnit::BidderTypes);
        let original = inspection.ast.sources.file(owner).unwrap();
        assert_eq!(super::checked_work_prelude_scope(original), Ok(()));
        let mut shadow = original.clone();
        shadow.items.push(syn::parse_quote!(
            type Box<T> = Other<T>;
        ));
        assert_eq!(
            super::checked_work_prelude_scope(&shadow),
            Err(super::CallerStorageRefusal::OwnershipSite)
        );
        shadow = original.clone();
        shadow.items.push(syn::parse_quote!(
            use fake::Clone;
        ));
        assert_eq!(
            super::checked_builtin_clone(&shadow),
            Err(super::CallerStorageRefusal::OwnershipSite)
        );
        shadow = original.clone();
        shadow.items.push(syn::parse_quote! {
            impl core::clone::Clone for BidderName { fn clone(&self) -> Self { loop {} } }
        });
        assert_eq!(
            super::checked_builtin_clone(&shadow),
            Err(super::CallerStorageRefusal::OwnershipSite)
        );
    }
    #[test]
    fn shared_budget_constructor_rejoins_all_call_metadata_to_retained_source() {
        enum Field {
            Function,
            Ordinal,
            Arguments,
        }
        let mut inspection = storage_source_fixture();
        let expected = inspection.shared_schema_budget_source().unwrap();
        let identity = expected.function.clone();
        let position = inspection.functions[&identity]
            .iter()
            .position(|call| call == &expected)
            .unwrap();
        let mut checked = 0_usize;
        for field in [Field::Function, Field::Ordinal, Field::Arguments] {
            let mut changed = expected.clone();
            match field {
                Field::Function => changed.function.push_str("::other"),
                Field::Ordinal => changed.ordinal = changed.ordinal.checked_add(1).unwrap(),
                Field::Arguments => changed.arguments.push("other".into()),
            }
            assert_ne!(changed, expected);
            inspection.functions.get_mut(&identity).unwrap()[position] = changed;
            assert_eq!(
                inspection.shared_schema_budget_source(),
                Err(super::CallerStorageRefusal::OwnershipSite),
            );
            inspection.functions.get_mut(&identity).unwrap()[position] = expected.clone();
            assert_eq!(
                inspection.shared_schema_budget_source(),
                Ok(expected.clone())
            );
            checked = checked.checked_add(1).unwrap();
        }
        assert_eq!(checked, 3);
    }

    #[test]
    fn population_inputs_bind_actual_caps_and_original_grouping_recipes() {
        let inspection = storage_source_fixture();
        let inputs = inspection.storage_coverage_inputs().unwrap();
        let expected = expected();
        assert_eq!(
            inputs.lineage().impressions(),
            &expected.original_impressions_upper
        );
        assert_eq!(inputs.lineage().bidders(), &expected.effective_bidder_cap);
        assert_eq!(
            inputs.lineage().scoped_nodes(),
            &expected.scoped_nodes_upper
        );
        assert_eq!(inputs.lineage().borrow(), expected.required_borrow);
        assert!(eq(inputs.storage(), inspection.storage_source().unwrap()));
        assert_eq!(
            inputs
                .lineage()
                .bodies()
                .iter()
                .map(|(source, _)| *source)
                .collect::<Vec<_>>(),
            vec![
                existing(SourceRole::ExchangeSplit, "group_by_bidder"),
                existing(SourceRole::ExchangeSplit, "discover_participation"),
                existing(SourceRole::ExchangeSplit, "capture_grouped_request"),
                existing(SourceRole::ExchangeSplit, "group_one_imp"),
                existing(SourceRole::ExchangeSplit, "GroupedBidders::bidder_imps"),
                existing(
                    SourceRole::ExchangeSplit,
                    "BidderParticipation::bidder_imps"
                ),
                existing(
                    SourceRole::ExchangeSplit,
                    "BidderParticipation::take_disabled_bidder_warnings"
                ),
                existing(SourceRole::ExchangeRun, "apply_sampling"),
                existing(SourceRole::ExchangeLimits, "cap_entries"),
                existing(SourceRole::ExchangeLimits, "apply_max_bidder_names"),
                existing(SourceRole::ExchangeSplit, "materialize_per_bidder"),
                existing(SourceRole::ExchangeRun, "run_make_requests"),
                existing(SourceRole::ExchangeRun, "record_construction_outcome"),
                existing(SourceRole::ExchangeSchema, "admit"),
                existing(SourceRole::ExchangeSchema, "retain_valid"),
            ],
            "the complete original population lineage and its extraction owners remain retained"
        );
        assert!(
            inputs
                .lineage()
                .bodies()
                .iter()
                .any(|(source, _)| source.context_source()
                    == Some((SourceRole::ExchangeSplit, "group_one_imp")))
        );
        assert!(
            inputs
                .lineage()
                .bodies()
                .iter()
                .any(|(source, _)| source.context_source()
                    == Some((SourceRole::ExchangeRun, "run_make_requests")))
        );
        assert_eq!(
            tokens(inputs.lineage().run_prefix()),
            tokens(&super::retained_population_prefix(&inspection.ast).unwrap())
        );
    }

    #[test]
    fn population_inputs_refuse_a_different_cap_dimension() {
        let mut inspection = storage_source_fixture();
        let contract = inspection.contract.as_mut().unwrap();
        contract.original_impressions_upper = contract.scoped_nodes_upper.clone();
        assert_eq!(
            inspection.storage_coverage_inputs().map(|_| ()),
            Err(super::CallerStorageRefusal::CapCorrespondence)
        );
    }

    #[test]
    fn population_inputs_refuse_nonroot_keys_and_duplicate_impression_membership() {
        for duplicate in [false, true] {
            let mut inspection = storage_source_fixture();
            let group = inspection
                .ast
                .matched
                .iter_mut()
                .find(|function| {
                    function.anchor
                        == super::context_anchor(SourceRole::ExchangeSplit, "group_one_imp")
                })
                .unwrap();
            let names = group
                .body
                .stmts
                .iter_mut()
                .find_map(|statement| {
                    if let syn::Stmt::Expr(syn::Expr::ForLoop(names), None) = statement
                        && tokens(&names.expr) == tokens(&quote!(bidders_on_imp))
                    {
                        Some(names)
                    } else {
                        None
                    }
                })
                .unwrap();
            if duplicate {
                let repeated = names.body.stmts.last().unwrap().clone();
                let end = names.body.stmts.len();
                names.body.stmts.insert(end - 1, repeated);
            } else {
                names.body.stmts[0] = syn::parse_quote! {
                    let bidder_name = BidderName::new("fake_not_a_prepared_root_key");
                };
            }
            assert_eq!(
                inspection.storage_coverage_inputs().map(|_| ()),
                Err(super::CallerStorageRefusal::PopulationSource)
            );
        }
    }

    fn assert_full_root_key_byte_sources(bytes: &super::CallerKeyBytes) {
        assert_eq!(
            bytes.root_limit().expression(),
            tokens(&quote!(self.max_serialized_bytes))
        );
        assert_eq!(
            bytes.root_limit().source(),
            super::caller_anchor(
                CallerUnit::ExchangeContext,
                "RequestConstructionLimits::ensure"
            )
        );
        assert_eq!(
            bytes.admission_cap().source(),
            super::caller_anchor(CallerUnit::CorePrepare, "admit_input")
        );
        assert_eq!(
            tokens(&bytes.json_admission().stmts[0]),
            tokens(&quote! {
                if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > body_cap {
                    return Err(AuctionFailureReason::invalid(&"request body too large"));
                }
            })
        );
        assert_eq!(
            tokens(&bytes.typed_admission().stmts[1]),
            tokens(&quote! {
                let bytes = serialized_json_bytes(request)
                    .map_err(|error| AuctionFailureReason::invalid(&error))?;
            })
        );
        assert_eq!(
            tokens(&bytes.typed_admission().stmts[2]),
            tokens(&quote! {
                if bytes > body_cap {
                    return Err(AuctionFailureReason::invalid(&"request body too large"));
                }
            })
        );
        assert_root_byte_source_links(bytes.sources());
    }

    fn assert_root_byte_source_links(sources: &[super::CallerKeyByteSource]) {
        use crate::schema_validation::work::CallerKeyByteSource;
        let expressions = sources
            .iter()
            .map(|source| match source {
                CallerKeyByteSource::FundedInput(site)
                | CallerKeyByteSource::FullInputLimit(site)
                | CallerKeyByteSource::NormalizedRootAllowance(site)
                | CallerKeyByteSource::PreparedConstruction(site)
                | CallerKeyByteSource::InstalledLimit(site)
                | CallerKeyByteSource::PreparedRootBorrow(site)
                | CallerKeyByteSource::PreparedRootEnsure(site) => site.expression().to_owned(),
            })
            .collect::<Vec<_>>();
        assert_eq!(
            expressions,
            [
                tokens(&quote!(funding.ensure(services.resources))),
                tokens(&quote!(limits.inbound_request_bytes)),
                tokens(&quote!(normalization_wire_allowance(
                    inbound_bytes,
                    copied_header_bytes,
                    input_nodes
                ))),
                tokens(&quote!(services.resources.construction_limits())),
                tokens(&quote!(context.construction_limits = Some(construction))),
                tokens(&quote!(&state.request)),
                tokens(&quote!(limits.ensure(underlying))),
            ]
        );
    }

    #[test]
    fn long_requested_key_is_not_bounded_by_tiny_schema_parameters() {
        let piece = "request-declared-alias-";
        let alias = piece.repeat(piece.len());
        let parameters = json!({});
        let mut bidders = serde_json::Map::new();
        bidders.insert(alias.clone(), parameters.clone());
        let root = json!({"imp": [{"ext": {"bidder": bidders}}]});
        let parameter_bytes = serde_json::to_vec(&parameters).unwrap();
        let root_bytes = serde_json::to_vec(&root).unwrap();
        assert!(alias.len() > parameter_bytes.len());
        assert!(root_bytes.len() > alias.len());
        let inspection = storage_source_fixture();
        let source = inspection.storage_source().unwrap();
        assert_full_root_key_byte_sources(source.key_bytes());
    }

    fn assert_storage_rule(rule: &super::SourceLifeRule) -> &'static str {
        match rule {
            super::SourceLifeRule::VacantReportingEntry { .. } => {
                assert_vacant_reporting_rule(rule);
                "vacant"
            }
            super::SourceLifeRule::ErrorTransfer {
                message,
                constructor,
                push,
            } => {
                assert_eq!(message.expression(), tokens(&quote!(message.into())));
                assert_eq!(
                    constructor.source().context_source().map(|(role, _)| role),
                    Some(SourceRole::ExchangeSchema)
                );
                assert_eq!(
                    push.source().context_source().map(|(role, _)| role),
                    Some(SourceRole::ExchangeSchema)
                );
                "push"
            }
            super::SourceLifeRule::RetainDriver {
                call,
                rejected,
                cleanup_path,
            } => {
                assert_eq!(rejected.expression(), tokens(&quote!(false)));
                assert_eq!(call, cleanup_path.at());
                "retain"
            }
            super::SourceLifeRule::RequestBorrow { .. } => {
                assert_request_borrow_rule(rule);
                "borrow"
            }
            super::SourceLifeRule::ScopedRequestOwner {
                materialized,
                borrow_loop,
            } => {
                assert_eq!(materialized.source(), borrow_loop.source());
                "scope"
            }
            super::SourceLifeRule::ReportingHandoff { fold, bundles } => {
                assert_eq!(
                    fold.source().context_source(),
                    Some((SourceRole::ExchangeRun, "run_auction"))
                );
                assert_eq!(
                    bundles.expression(),
                    tokens(&quote!(
                        bundles.entry(bidder).or_default().errors.extend(errs)
                    ))
                );
                "handoff"
            }
            super::SourceLifeRule::NativeExpiryBorrow { .. } => {
                assert_expiry_borrow_rule(rule);
                "expiry"
            }
        }
    }

    fn assert_vacant_reporting_rule(rule: &super::SourceLifeRule) {
        let super::SourceLifeRule::VacantReportingEntry {
            clone,
            entry,
            default,
            fresh_map,
        } = rule
        else {
            panic!("vacant reporting fixture");
        };
        assert_eq!(clone.expression(), tokens(&quote!(pbr.bidder.clone())));
        assert_eq!(
            entry.expression(),
            tokens(&quote!(out.bidder_pre_errors.entry(pbr.bidder.clone())))
        );
        assert_eq!(
            default.expression(),
            tokens(&quote!(
                out.bidder_pre_errors.entry(pbr.bidder.clone()).or_default()
            ))
        );
        assert_eq!(
            fresh_map.source().context_source(),
            Some((SourceRole::ExchangeRun, "run_auction"))
        );
    }

    fn assert_request_borrow_rule(rule: &super::SourceLifeRule) {
        let super::SourceLifeRule::RequestBorrow { call, returned } = rule else {
            panic!("request borrow fixture");
        };
        assert_eq!(
            call.expression(),
            tokens(&quote!(schema::admit(ctx, pbr, tmax, out)))
        );
        assert_eq!(
            returned
                .iter()
                .map(|site| site.expression().to_owned())
                .collect::<Vec<_>>(),
            [
                tokens(&quote!(return true)),
                tokens(&quote!(return false)),
                tokens(&quote!(!pbr.request.imp.is_empty()))
            ]
        );
    }

    fn assert_expiry_borrow_rule(rule: &super::SourceLifeRule) {
        let super::SourceLifeRule::NativeExpiryBorrow {
            closure,
            clock,
            captures,
        } = rule
        else {
            panic!("expiry borrow fixture");
        };
        let expected_closure: syn::ExprClosure =
            syn::parse_quote!(|| { ctx.clock.now_monotonic() >= tmax.deadline.deadline_at });
        assert_eq!(closure.expression(), tokens(&expected_closure));
        assert_eq!(
            clock.expression(),
            tokens(&quote!(ctx.clock.now_monotonic()))
        );
        assert_eq!(
            captures
                .iter()
                .map(|(name, ty)| (*name, tokens(ty)))
                .collect::<Vec<_>>(),
            [
                ("ctx", tokens(&quote!(&AuctionContext<'_>))),
                ("tmax", tokens(&quote!(&TmaxResolution)))
            ]
        );
    }
    #[test]
    fn schema_storage_source_refuses_allocated_empty_or_cross_key_provenance() {
        let context = context();
        let rows = sources();
        for replacement in [
            syn::parse_quote! {
                let errors = out.bidder_pre_errors.entry(pbr.base.clone()).or_default();
            },
            syn::parse_quote! {
                let errors = &mut Vec::with_capacity(1);
            },
        ] {
            let mut inspection =
                super::inspect_caller_sources(&context, &borrowed_sources(&rows), 0).unwrap();
            let admission = inspection
                .ast
                .matched
                .iter_mut()
                .find(|function| {
                    function.anchor == super::context_anchor(SourceRole::ExchangeSchema, "admit")
                })
                .unwrap();
            admission.body.stmts[3] = replacement;
            assert_eq!(
                super::retain_storage_source(&inspection.ast).map(|_| ()),
                Err(super::CallerStorageRefusal::CallerRecipe)
            );
        }
    }

    #[test]
    fn schema_storage_source_refuses_changed_rejection_or_lost_handoff() {
        let context = context();
        let rows = sources();
        for (item, replacement, refusal) in [
            (
                "retain_valid",
                syn::parse_quote!({
                    request.imp.retain(|imp| {
                        let result = imp
                            .ext
                            .as_ref()
                            .and_then(|ext| ext.bidder.as_ref())
                            .ok_or(NativeSchemaError::InvalidParameters)
                            .and_then(&mut validate);
                        match result {
                            Ok(()) => true,
                            Err(reason) => {
                                errors.push(error(reason));
                                true
                            }
                        }
                    });
                }),
                super::CallerStorageRefusal::CallerRecipe,
            ),
            (
                "fold_prefanout_bookkeeping",
                syn::parse_quote!({
                    for (bidder, errs) in bidder_pre_errors {
                        drop((bidder, errs));
                    }
                }),
                super::CallerStorageRefusal::OwnershipSite,
            ),
        ] {
            let mut inspection =
                super::inspect_caller_sources(&context, &borrowed_sources(&rows), 0).unwrap();
            let role = if item == "retain_valid" {
                SourceRole::ExchangeSchema
            } else {
                SourceRole::ExchangeRun
            };
            let function = inspection
                .ast
                .matched
                .iter_mut()
                .find(|function| function.anchor.context_source() == Some((role, item)))
                .unwrap();
            function.body = replacement;
            assert_eq!(
                super::retain_storage_source(&inspection.ast).map(|_| ()),
                Err(refusal)
            );
        }
    }

    #[test]
    fn checked_signatures_retain_original_schema_types_and_canonical_import_hops() {
        let context = context();
        let rows = sources();
        let mut inspected =
            super::inspect_caller_sources(&context, &borrowed_sources(&rows), 1).unwrap();
        assert_eq!(inspected.contract.as_ref(), Ok(&expected()));
        let signatures = inspected.checked_signatures().unwrap();
        let retain = signatures
            .iter()
            .find(|signature| {
                signature.source().context_source()
                    == Some((SourceRole::ExchangeSchema, "retain_valid"))
            })
            .unwrap();
        let expected_retain: syn::ItemFn = syn::parse_quote! {
            fn retain_valid<F>(
                request: &mut BidRequest, errors: &mut Vec<ErrorEntry>, mut validate: F
            )
            where F: FnMut(&Value) -> Result<(), NativeSchemaError>,
            {}
        };
        assert_eq!(tokens(retain.signature()), tokens(&expected_retain.sig));
        assert_eq!(
            retain.canonical_import("BidRequest"),
            Ok("auctioneer_openrtb::types::bid_request::BidRequest")
        );
        assert_eq!(
            retain.canonical_import("ErrorEntry"),
            Ok("auctioneer_exchange::response::ErrorEntry")
        );
        assert_eq!(
            retain.canonical_import("Vec"),
            Err(super::CallerTypeBindingGap::NotProjected)
        );
        let admission = signatures
            .iter()
            .find(|signature| {
                signature.source().context_source() == Some((SourceRole::ExchangeSchema, "admit"))
            })
            .unwrap();
        assert_eq!(
            admission.canonical_import("PerBidderRequest"),
            Ok("auctioneer_exchange::split::PerBidderRequest")
        );
        let error = signatures
            .iter()
            .find(|signature| {
                signature.source().context_source() == Some((SourceRole::ExchangeSchema, "error"))
            })
            .unwrap();
        let expected_error: syn::ItemFn = syn::parse_quote! {
            fn error(reason: NativeSchemaError) -> ErrorEntry {}
        };
        assert_eq!(tokens(error.signature()), tokens(&expected_error.sig));
        assert_eq!(
            error.canonical_import("ErrorEntry"),
            Ok("auctioneer_exchange::response::ErrorEntry")
        );
        let materialize = signatures
            .iter()
            .find(|signature| {
                signature.source().context_source()
                    == Some((SourceRole::ExchangeSplit, "materialize_per_bidder"))
            })
            .unwrap();
        assert_eq!(
            materialize.canonical_import("PerBidderRequest"),
            Ok("auctioneer_exchange::split::PerBidderRequest")
        );
        inspected.contract = Err(Refusal::SourceShape(CallerUnit::CorePrepare));
        assert_eq!(
            inspected.checked_signatures().map(|_| ()),
            Err(&Refusal::SourceShape(CallerUnit::CorePrepare))
        );
    }

    #[test]
    fn checked_signature_imports_refuse_same_named_redirects_and_missing_hops() {
        let context = context();
        let rows = sources();
        for (changed_role, local, wanted_role, canonical) in [
            (
                SourceRole::ExchangeSchema,
                "BidRequest",
                SourceRole::ExchangeSchema,
                "auctioneer_openrtb::types::bid_request::BidRequest",
            ),
            (
                SourceRole::ExchangeRun,
                "ErrorEntry",
                SourceRole::ExchangeSchema,
                "auctioneer_exchange::response::ErrorEntry",
            ),
            (
                SourceRole::ExchangeSchema,
                "PerBidderRequest",
                SourceRole::ExchangeSchema,
                "auctioneer_exchange::split::PerBidderRequest",
            ),
        ] {
            let mut parsed = super::ParsedSources::new(&context, &borrowed_sources(&rows)).unwrap();
            let owner = Owner::Context(wanted_role);
            assert_eq!(
                super::checked_nominal_import(&parsed, owner, local),
                Ok(canonical)
            );
            let file = parsed
                .files
                .iter_mut()
                .find(|(source_owner, _)| *source_owner == Owner::Context(changed_role))
                .map(|(_, file)| file)
                .unwrap();
            let import = file
                .items
                .iter_mut()
                .find_map(|item| {
                    let syn::Item::Use(import) = item else {
                        return None;
                    };
                    let mut leaves = Vec::new();
                    super::import_leaves(&import.tree, "", &mut leaves);
                    leaves
                        .iter()
                        .any(|(name, _)| name == local)
                        .then_some(import)
                })
                .unwrap();
            *import = match local {
                "BidRequest" => syn::parse_quote!(
                    use fake_module::BidRequest;
                ),
                "ErrorEntry" => syn::parse_quote!(
                    use fake_module::ErrorEntry;
                ),
                "PerBidderRequest" => syn::parse_quote!(
                    use fake_module::PerBidderRequest;
                ),
                _ => panic!("finite import fixture"),
            };
            assert_eq!(
                super::checked_nominal_import(&parsed, owner, local),
                Err(super::CallerTypeBindingGap::ImportBinding {
                    source: changed_role,
                    local
                })
            );
            let restored = super::ParsedSources::new(&context, &borrowed_sources(&rows)).unwrap();
            assert_eq!(
                super::checked_nominal_import(&restored, owner, local),
                Ok(canonical)
            );
        }
    }

    #[test]
    fn checked_local_request_binding_refuses_redirects_and_changed_declarations() {
        let context = context();
        let rows = sources();
        let owner = Owner::Context(SourceRole::ExchangeSplit);
        for replacement in [
            syn::parse_quote!(
                use fake_module::PerBidderRequest;
            ),
            syn::parse_quote!(
                type PerBidderRequest = fake_module::PerBidderRequest;
            ),
            syn::parse_quote!(
                pub struct UnrelatedRequest;
            ),
            syn::parse_quote! {
                #[derive(Debug)]
                pub struct PerBidderRequest {
                    pub bidder: BidderName, pub base: BidderName, pub request: FakeBidRequest,
                }
            },
        ] {
            let mut parsed = super::ParsedSources::new(&context, &borrowed_sources(&rows)).unwrap();
            assert_eq!(
                super::checked_nominal_import(&parsed, owner, "PerBidderRequest"),
                Ok("auctioneer_exchange::split::PerBidderRequest")
            );
            let file = parsed
                .files
                .iter_mut()
                .find(|(source_owner, _)| *source_owner == owner)
                .map(|(_, file)| file)
                .unwrap();
            let declaration = file.items.iter_mut().find(|item|
                matches!(item, syn::Item::Struct(structure) if structure.ident == "PerBidderRequest"))
                .unwrap();
            *declaration = replacement;
            assert_eq!(
                super::checked_nominal_import(&parsed, owner, "PerBidderRequest"),
                Err(super::CallerTypeBindingGap::ImportBinding {
                    source: SourceRole::ExchangeSplit,
                    local: "PerBidderRequest",
                })
            );
        }
    }

    #[test]
    fn checked_method_match_retains_the_validated_original_signature() {
        let expected: syn::ItemImpl = syn::parse_quote! {
            impl FakeSignatureOwner {
                fn selected<'a>(&'a self, value: &'a str) -> &'a str {}
            }
        };
        let rule = method_rule(
            caller(CallerUnit::CoreServices, "FakeSignatureOwner::selected"),
            expected.clone(),
        );
        let source: syn::File = syn::parse_quote! {
            impl FakeSignatureOwner {
                fn selected<'a>(&'a self, value: &'a str) -> &'a str { value }
            }
        };
        let (signature, block) = match_method(&source, &rule, &expected).unwrap();
        let expected_function: syn::ItemFn = syn::parse_quote! {
            fn selected<'a>(&'a self, value: &'a str) -> &'a str {}
        };
        let expected_block: syn::Block = syn::parse_quote!({ value });
        assert_eq!(tokens(&signature), tokens(&expected_function.sig));
        assert_eq!(tokens(&block), tokens(&expected_block));
    }

    // Owned mutation DATA only; the actual join borrows source-window bytes.
    #[derive(Clone, Debug, Eq, PartialEq)]
    struct CallerSource {
        unit: CallerUnit,
        path: &'static str,
        bytes: Vec<u8>,
        sha256: String,
    }

    fn derive_caller_sources(
        context: &ContextSources<'_>,
        sources: &[CallerSource],
        attempts: u64,
    ) -> Result<CallerContract, Refusal> {
        let borrowed: Vec<_> = sources
            .iter()
            .map(|source| BorrowedCallerSource {
                unit: source.unit,
                path: source.path,
                bytes: &source.bytes,
                sha256: &source.sha256,
            })
            .collect();
        super::derive_caller_sources(context, &borrowed, attempts)
    }

    const CALLER_SOURCES: [(CallerUnit, &str, &[u8]); 43] = [
        (
            CallerUnit::CorePrepare,
            "crates/auctioneer-core/src/auction/prepare.rs",
            include_bytes!("../../../../../auctioneer-core/src/auction/prepare.rs"),
        ),
        (
            CallerUnit::CoreServices,
            "crates/auctioneer-core/src/auction/services.rs",
            include_bytes!("../../../../../auctioneer-core/src/auction/services.rs"),
        ),
        (
            CallerUnit::CoreOperation,
            "crates/auctioneer-core/src/auction/operation.rs",
            include_bytes!("../../../../../auctioneer-core/src/auction/operation.rs"),
        ),
        (
            CallerUnit::PolicyHost,
            "crates/auctioneer-core/src/config/policy_host.rs",
            include_bytes!("../../../../../auctioneer-core/src/config/policy_host.rs"),
        ),
        (
            CallerUnit::PolicyResolve,
            "crates/auctioneer-core/src/config/resolve.rs",
            include_bytes!("../../../../../auctioneer-core/src/config/resolve.rs"),
        ),
        (
            CallerUnit::NormalizedPrepare,
            "crates/auctioneer-openrtb/src/prepare/mod.rs",
            include_bytes!("../../../../../auctioneer-openrtb/src/prepare/mod.rs"),
        ),
        (
            CallerUnit::ImplicitFill,
            "crates/auctioneer-openrtb/src/prepare/implicit_fill.rs",
            include_bytes!("../../../../../auctioneer-openrtb/src/prepare/implicit_fill.rs"),
        ),
        (
            CallerUnit::ExchangeContext,
            "crates/auctioneer-exchange/src/context.rs",
            include_bytes!("../../../../../auctioneer-exchange/src/context.rs"),
        ),
        (
            CallerUnit::RuntimeBudget,
            "crates/auctioneer-runtime/src/budget.rs",
            include_bytes!("../../../../../auctioneer-runtime/src/budget.rs"),
        ),
        (
            CallerUnit::CoreAuctionRoot,
            "crates/auctioneer-core/src/auction/mod.rs",
            include_bytes!("../../../../../auctioneer-core/src/auction/mod.rs"),
        ),
        (
            CallerUnit::CoreConfigRoot,
            "crates/auctioneer-core/src/config/mod.rs",
            include_bytes!("../../../../../auctioneer-core/src/config/mod.rs"),
        ),
        (
            CallerUnit::OpenRtbRoot,
            "crates/auctioneer-openrtb/src/lib.rs",
            include_bytes!("../../../../../auctioneer-openrtb/src/lib.rs"),
        ),
        (
            CallerUnit::RuntimeRoot,
            "crates/auctioneer-runtime/src/lib.rs",
            include_bytes!("../../../../../auctioneer-runtime/src/lib.rs"),
        ),
        (
            CallerUnit::ExchangeRoot,
            "crates/auctioneer-exchange/src/lib.rs",
            include_bytes!("../../../../../auctioneer-exchange/src/lib.rs"),
        ),
        (
            CallerUnit::BidderTypes,
            "crates/auctioneer-provider/src/types.rs",
            include_bytes!("../../../../src/types.rs"),
        ),
        (
            CallerUnit::BidderRoot,
            "crates/auctioneer-provider/src/lib.rs",
            include_bytes!("../../../../src/lib.rs"),
        ),
        (
            CallerUnit::PrivacyProjection,
            "crates/auctioneer-exchange/src/privacy_projection.rs",
            include_bytes!("../../../../../auctioneer-exchange/src/privacy_projection.rs"),
        ),
        (
            CallerUnit::ScrubClassified,
            "crates/auctioneer-exchange/src/scrub/classified.rs",
            include_bytes!("../../../../../auctioneer-exchange/src/scrub/classified.rs"),
        ),
        (
            CallerUnit::ScrubFields,
            "crates/auctioneer-exchange/src/scrub/fields.rs",
            include_bytes!("../../../../../auctioneer-exchange/src/scrub/fields.rs"),
        ),
        (
            CallerUnit::ScrubRoot,
            "crates/auctioneer-exchange/src/scrub/mod.rs",
            include_bytes!("../../../../../auctioneer-exchange/src/scrub/mod.rs"),
        ),
        (
            CallerUnit::ScrubLimits,
            "crates/auctioneer-exchange/src/scrub/limits.rs",
            include_bytes!("../../../../../auctioneer-exchange/src/scrub/limits.rs"),
        ),
        (
            CallerUnit::ExchangeModules,
            "crates/auctioneer-exchange/src/run/modules.rs",
            include_bytes!("../../../../../auctioneer-exchange/src/run/modules.rs"),
        ),
        (
            CallerUnit::ExchangeGeneral,
            "crates/auctioneer-exchange/src/general/mod.rs",
            include_bytes!("../../../../../auctioneer-exchange/src/general/mod.rs"),
        ),
        (
            CallerUnit::ExchangeGeneralExecution,
            "crates/auctioneer-exchange/src/general/execution.rs",
            include_bytes!("../../../../../auctioneer-exchange/src/general/execution.rs"),
        ),
        (
            CallerUnit::ExchangeGeneralBlocking,
            "crates/auctioneer-exchange/src/general/blocking.rs",
            include_bytes!("../../../../../auctioneer-exchange/src/general/blocking.rs"),
        ),
        (
            CallerUnit::ExchangeGeneralInstances,
            "crates/auctioneer-exchange/src/general/instances.rs",
            include_bytes!("../../../../../auctioneer-exchange/src/general/instances.rs"),
        ),
        (
            CallerUnit::ExchangeGeneralView,
            "crates/auctioneer-exchange/src/general/view.rs",
            include_bytes!("../../../../../auctioneer-exchange/src/general/view.rs"),
        ),
        (
            CallerUnit::ExchangeGeneralRoot,
            "crates/auctioneer-exchange/src/general/root.rs",
            include_bytes!("../../../../../auctioneer-exchange/src/general/root.rs"),
        ),
        (
            CallerUnit::ExchangeGeneralImpression,
            "crates/auctioneer-exchange/src/general/impression.rs",
            include_bytes!("../../../../../auctioneer-exchange/src/general/impression.rs"),
        ),
        (
            CallerUnit::ExchangeGeneralSelection,
            "crates/auctioneer-exchange/src/general/selection.rs",
            include_bytes!("../../../../../auctioneer-exchange/src/general/selection.rs"),
        ),
        (
            CallerUnit::ExchangeEnrichment,
            "crates/auctioneer-exchange/src/enrichment/mod.rs",
            include_bytes!("../../../../../auctioneer-exchange/src/enrichment/mod.rs"),
        ),
        (
            CallerUnit::ExchangeEnrichmentExecution,
            "crates/auctioneer-exchange/src/enrichment/execution.rs",
            include_bytes!("../../../../../auctioneer-exchange/src/enrichment/execution.rs"),
        ),
        (
            CallerUnit::ExchangeEnrichmentContextual,
            "crates/auctioneer-exchange/src/enrichment/contextual.rs",
            include_bytes!("../../../../../auctioneer-exchange/src/enrichment/contextual.rs"),
        ),
        (
            CallerUnit::ExchangeModuleTiming,
            "crates/auctioneer-exchange/src/module_timing.rs",
            include_bytes!("../../../../../auctioneer-exchange/src/module_timing.rs"),
        ),
        (
            CallerUnit::ProviderGeneral,
            "crates/auctioneer-provider/src/general/mod.rs",
            include_bytes!("../../../../src/general/mod.rs"),
        ),
        (
            CallerUnit::ProviderGeneralContract,
            "crates/auctioneer-provider/src/general_contract.rs",
            include_bytes!("../../../../src/general_contract.rs"),
        ),
        (
            CallerUnit::ProviderGeneralMembership,
            "crates/auctioneer-provider/src/general_membership.rs",
            include_bytes!("../../../../src/general_membership.rs"),
        ),
        (
            CallerUnit::ProviderEnrichment,
            "crates/auctioneer-provider/src/enrichment/mod.rs",
            include_bytes!("../../../../src/enrichment/mod.rs"),
        ),
        (
            CallerUnit::ProviderEnrichmentContract,
            "crates/auctioneer-provider/src/enrichment_contract.rs",
            include_bytes!("../../../../src/enrichment_contract.rs"),
        ),
        (
            CallerUnit::ProviderModuleResources,
            "crates/auctioneer-provider/src/module_resources.rs",
            include_bytes!("../../../../src/module_resources.rs"),
        ),
        (
            CallerUnit::ProviderModuleApplicability,
            "crates/auctioneer-provider/src/module_applicability.rs",
            include_bytes!("../../../../src/module_applicability.rs"),
        ),
        (
            CallerUnit::ExchangePlan,
            "crates/auctioneer-exchange/src/plan.rs",
            include_bytes!("../../../../../auctioneer-exchange/src/plan.rs"),
        ),
        (
            CallerUnit::ProviderGeneralPlan,
            "crates/auctioneer-provider/src/general_plan.rs",
            include_bytes!("../../../../src/general_plan.rs"),
        ),
    ];

    fn digest(bytes: &[u8]) -> String {
        hex::encode(Sha256::digest(bytes))
    }

    pub(in crate::schema_validation) fn storage_source_fixture() -> super::CallerInspection {
        let context = context();
        let rows = sources();
        super::inspect_caller_sources(&context, &borrowed_sources(&rows), 0).unwrap()
    }

    pub(in crate::schema_validation) fn syntax_caller_bytes() -> impl Iterator<Item = &'static [u8]>
    {
        CALLER_SOURCES.into_iter().map(|(_, _, bytes)| bytes)
    }

    fn sources() -> Vec<CallerSource> {
        CALLER_SOURCES
            .iter()
            .map(|&(unit, path, bytes)| CallerSource {
                unit,
                path,
                bytes: bytes.to_vec(),
                sha256: digest(bytes),
            })
            .collect()
    }

    fn context() -> ContextSources<'static> {
        ContextSources {
            native: NATIVE,
            budget: BUDGET,
            input: INPUT,
            json_size: JSON_SIZE,
            json_field: JSON_FIELD,
            exchange_schema: EXCHANGE_SCHEMA,
            exchange_run: EXCHANGE_RUN,
            exchange_split: EXCHANGE_SPLIT,
            exchange_limits: EXCHANGE_LIMITS,
            dispatch_generator: DISPATCH_GENERATOR,
            formats: FORMATS,
        }
    }

    // Independent setup oracle only, never the implementation of the join.
    // Return diagnostics so the caller checks them after the window closes.
    pub(in crate::schema_validation) fn consumed_source_setup(
        inputs: &SourceInputs<'_>,
        seed: &CapturedSeed,
        view: ValidationView<'_>,
    ) -> Result<(), &'static str> {
        if inputs.source_count() != 67 {
            return Err("exact caller/context source census");
        }
        for unknown in [
            "mod.rs",
            "native.rs",
            "Nfa",
            "../src/schema/native.rs",
            "/crates/auctioneer-provider/src/schema/native.rs",
        ] {
            if inputs.source_record(unknown).is_some() {
                return Err("undeclared or suffix-only source lookup");
            }
        }
        let frozen = context();
        for &(role, path) in context_source_paths() {
            let (absolute, bytes, sha256) = inputs.source_record(path).ok_or("context source")?;
            if !absolute.ends_with(path)
                || bytes != source_bytes(&frozen, &[], Owner::Context(role))
                || sha256 != digest(bytes)
            {
                return Err("context byte correspondence");
            }
            if role == SourceRole::Native {
                let matched = ContextSources {
                    native: bytes,
                    ..frozen
                };
                let limits =
                    check_sources(&matched).map_err(|_error| "matched native source limits")?;
                if (limits.serialized_bytes, limits.nodes, limits.depth) != (0x0001_0000, 4_096, 32)
                {
                    return Err("independent native input limits");
                }
            }
        }
        for (unit, path) in CALLER_PATHS {
            let (absolute, bytes, sha256) = inputs.source_record(path).ok_or("caller source")?;
            let mut matching = CALLER_SOURCES.iter().filter(|row| row.0 == unit);
            let frozen_row = matching.next().ok_or("caller fixture before-state")?;
            if matching.next().is_some()
                || frozen_row.1 != path
                || !absolute.ends_with(path)
                || frozen_row.2 != bytes
                || sha256 != digest(bytes)
            {
                return Err("caller byte correspondence");
            }
        }
        for path in [
            "crates/auctioneer-provider/src/types.rs",
            "crates/auctioneer-provider/src/lib.rs",
        ] {
            if inputs.source_record(path).is_none() {
                return Err("requested-name type and re-export source census");
            }
        }
        for path in [
            "crates/auctioneer-openrtb/src/types/bid_request.rs",
            "crates/auctioneer-openrtb/src/types/device.rs",
            "crates/auctioneer-openrtb/src/types/inventory.rs",
            "crates/auctioneer-openrtb/src/types/user.rs",
            "crates/auctioneer-openrtb/src/types/regs.rs",
            "crates/auctioneer-openrtb/src/types/source.rs",
            "crates/auctioneer-openrtb/src/ext/imp.rs",
            "crates/auctioneer-openrtb/src/ext/misc.rs",
            "crates/auctioneer-openrtb/src/ext/request_prebid.rs",
            "crates/auctioneer-openrtb/src/normalized.rs",
            "crates/auctioneer-openrtb/src/types/mod.rs",
            "crates/auctioneer-openrtb/src/ext/mod.rs",
            "crates/auctioneer-exchange/src/response.rs",
        ] {
            if inputs.source_record(path).is_none() {
                return Err("type-support source census");
            }
        }
        consumed_binding_setup(inputs, seed, view)
    }

    fn consumed_binding_setup(
        inputs: &SourceInputs<'_>,
        seed: &CapturedSeed,
        view: ValidationView<'_>,
    ) -> Result<(), &'static str> {
        let manifest: Value = serde_json::from_slice(&seed.manifest_bytes)
            .map_err(|_error| "captured manifest JSON")?;
        let rows = manifest
            .pointer("/identity/inputs")
            .and_then(Value::as_array)
            .ok_or("captured source input rows")?;
        for (role, kind, runtime) in [
            (SourceRole::Native, None, Some("native")),
            (
                SourceRole::Formats,
                Some("FormatHelperSource"),
                Some("staging"),
            ),
            (SourceRole::DispatchGenerator, Some("GeneratorSource"), None),
        ] {
            let path = context_source_paths()
                .iter()
                .find(|row| row.0 == role)
                .map(|row| row.1)
                .ok_or("owning context path")?;
            let (_, bytes, sha256) = inputs.source_record(path).ok_or("bound context source")?;
            if sha256 != digest(bytes) {
                return Err("bound context digest");
            }
            if let Some(receipt) = runtime {
                let recorded = &view.binding()["runtime"][receipt];
                if recorded["path"].as_str() != Some(path)
                    || recorded["sha256"].as_str() != Some(sha256)
                {
                    return Err("descriptor runtime path/digest correspondence");
                }
            }
            if let Some(input_kind) = kind {
                let matching: Vec<_> = rows.iter().filter(|row| row["id"] == path).collect();
                let [row] = matching.as_slice() else {
                    return Err("manifest source input coverage");
                };
                if row["kind"] != input_kind || row["sha256"].as_str() != Some(sha256) {
                    return Err("manifest generator/format correspondence");
                }
            }
        }
        Ok(())
    }

    pub(in crate::schema_validation) fn assert_consumed_projection(
        projections: [Result<CallerContract, Refusal>; 2],
    ) {
        // Literal cap expressions, source chain and every unresolved duty come
        // from the existing independent oracle, never from the deriver.
        let wanted = expected();
        pending(&wanted);
        assert_eq!(
            project(&wanted.original_impressions_upper, 7, 19, 3, 23, 41),
            7
        );
        assert_eq!(
            project(&wanted.original_impressions_upper, 137, 19, 3, 23, 41),
            100
        );
        assert_eq!(project(&wanted.effective_bidder_cap, 7, 19, 3, 23, 41), 3);
        assert_eq!(project(&wanted.effective_bidder_cap, 7, 2, 13, 23, 41), 2);
        assert_eq!(project(&wanted.effective_bidder_cap, 7, 0, 13, 23, 41), 1);
        assert_eq!(project(&wanted.scoped_nodes_upper, 7, 19, 3, 23, 41), 94);
        assert_eq!(project(&wanted.scoped_nodes_upper, 7, 19, 3, 29, 41), 100);
        assert_eq!(project(&wanted.scoped_nodes_upper, 7, 19, 3, 23, 47), 100);
        for projection in projections {
            assert_eq!(
                projection.as_ref(),
                Ok(&wanted),
                "actual byte correspondence only; unresolved duties remain unchanged"
            );
        }
    }

    fn caller(unit: CallerUnit, item: &'static str) -> SourceAnchor {
        SourceAnchor {
            owner: Owner::Caller(unit),
            item,
        }
    }

    fn existing(role: SourceRole, item: &'static str) -> SourceAnchor {
        SourceAnchor {
            owner: Owner::Context(role),
            item,
        }
    }

    fn expected_source_chain() -> Vec<SourceAnchor> {
        vec![
            caller(CallerUnit::CorePrepare, "prepare_auction"),
            caller(CallerUnit::CorePrepare, "prepare_state"),
            caller(CallerUnit::CorePrepare, "admit_input"),
            caller(CallerUnit::CorePrepare, "normalization_limits"),
            caller(CallerUnit::CorePrepare, "validate_modules"),
            caller(CallerUnit::CorePrepare, "prepare_modules"),
            caller(CallerUnit::NormalizedPrepare, "prepare"),
            caller(CallerUnit::ImplicitFill, "run"),
            caller(CallerUnit::CoreServices, "AuctionFunding::ensure"),
            caller(
                CallerUnit::CoreServices,
                "AuctionResourceProfile::construction_limits",
            ),
            caller(CallerUnit::CoreServices, "normalized_construction_limits"),
            caller(CallerUnit::PolicyHost, "resolve_policy_host"),
            caller(CallerUnit::PolicyHost, "requested_policy_host"),
            caller(CallerUnit::PolicyResolve, "apply_resource_overrides"),
            caller(CallerUnit::PolicyResolve, "clamp_host_to_boot"),
            caller(CallerUnit::CoreOperation, "PreparedAuction::run"),
            caller(
                CallerUnit::ExchangeContext,
                "RequestConstructionLimits::ensure",
            ),
            caller(
                CallerUnit::ExchangeContext,
                "RequestConstructionLimits::with_supplement",
            ),
            existing(SourceRole::ExchangeRun, "scrub_bidder_requests"),
            existing(SourceRole::ExchangeRun, "run_auction"),
            existing(SourceRole::ExchangeLimits, "apply_max_bidder_names"),
            existing(SourceRole::ExchangeLimits, "cap_entries"),
            existing(SourceRole::ExchangeSplit, "group_by_bidder"),
            existing(SourceRole::ExchangeSplit, "discover_participation"),
            existing(SourceRole::ExchangeSplit, "capture_grouped_request"),
            existing(SourceRole::ExchangeSplit, "group_one_imp"),
            existing(SourceRole::ExchangeSplit, "materialize_per_bidder"),
            existing(SourceRole::ExchangeRun, "run_make_requests"),
            existing(SourceRole::ExchangeRun, "run_receiver_stage"),
            existing(SourceRole::ExchangeRun, "run_bidder_sink"),
            existing(SourceRole::ExchangeSchema, "admit"),
            existing(SourceRole::ExchangeSchema, "retain_valid"),
            existing(SourceRole::ExchangeSchema, "error"),
            existing(SourceRole::ExchangeRun, "fold_prefanout_bookkeeping"),
            existing(SourceRole::ExchangeSplit, "GroupedBidders::bidder_imps"),
            existing(
                SourceRole::ExchangeSplit,
                "BidderParticipation::bidder_imps",
            ),
            existing(
                SourceRole::ExchangeSplit,
                "BidderParticipation::take_disabled_bidder_warnings",
            ),
            existing(SourceRole::ExchangeRun, "apply_sampling"),
            existing(SourceRole::ExchangeRun, "record_construction_outcome"),
            caller(CallerUnit::BidderTypes, "BidderName::new"),
            caller(CallerUnit::BidderTypes, "BidderName::as_str"),
        ]
    }

    fn expected_scope_guards() -> Vec<GuardSource> {
        vec![
            GuardSource {
                guard: ScopeGuard::DeadlineBeforeScope,
                source: existing(SourceRole::ExchangeRun, "run_auction"),
            },
            GuardSource {
                guard: ScopeGuard::RegistryBeforeSchema,
                source: existing(SourceRole::ExchangeRun, "run_make_requests"),
            },
            GuardSource {
                guard: ScopeGuard::ConfigurationBeforeSchema,
                source: existing(SourceRole::ExchangeRun, "run_make_requests"),
            },
            GuardSource {
                guard: ScopeGuard::OptionalSchemaBypass,
                source: existing(SourceRole::ExchangeSchema, "admit"),
            },
            GuardSource {
                guard: ScopeGuard::FundingAndProjectionBeforeRetain,
                source: existing(SourceRole::ExchangeSchema, "admit"),
            },
            GuardSource {
                guard: ScopeGuard::WholeScopedRequestBeforeScrub,
                source: existing(SourceRole::ExchangeRun, "scrub_bidder_requests"),
            },
            GuardSource {
                guard: ScopeGuard::RetainedNonemptyResult,
                source: existing(SourceRole::ExchangeSchema, "admit"),
            },
        ]
    }

    fn expected() -> CallerContract {
        let original_impressions_upper = CapExpression::Min(
            Box::new(CapExpression::Field(CapField::ResourceImpressions)),
            Box::new(CapExpression::Literal {
                source: caller(CallerUnit::CorePrepare, "MAX_AUCTION_IMPRESSIONS"),
                value: 100,
            }),
        );
        let effective_bidder_cap = CapExpression::Max(
            Box::new(CapExpression::Min(
                Box::new(CapExpression::Field(CapField::RequestedHostBidders)),
                Box::new(CapExpression::Field(CapField::FundedBidders)),
            )),
            Box::new(CapExpression::Literal {
                source: existing(SourceRole::ExchangeRun, "run_auction"),
                value: 1,
            }),
        );
        let scoped_nodes_upper = CapExpression::Add(
            Box::new(CapExpression::Add(
                Box::new(CapExpression::Field(CapField::CoreInputNodes)),
                Box::new(CapExpression::Literal {
                    source: caller(CallerUnit::RuntimeBudget, "NORMALIZATION_IMPLICIT_NODES"),
                    value: 30,
                }),
            )),
            Box::new(CapExpression::Field(CapField::HostParsedNodes)),
        );
        CallerContract {
            original_impressions_upper,
            effective_bidder_cap,
            scoped_nodes_upper,
            required_borrow: BorrowDuty::UnchangedBidderParametersFromScopedEnsure,
            parameter_borrow_preserved: None,
            source_chain: expected_source_chain(),
            schema_stack: Ok(expected_schema_caller_stack(&schema_caller_stack_fixture())),
            scope_guards: expected_scope_guards(),
            cleanup_duties: vec![
                CleanupDuty::RejectedImpression,
                CleanupDuty::RetainErrorAndUnwind,
                CleanupDuty::ScopedRequestRelease,
                CleanupDuty::PartialMaterialization,
            ],
            unresolved_helpers: vec![
                "authentic parent and remaining type ancestry",
                "integer ordering/conversion semantics and costs",
                "typed JSON and normalization impression preservation",
                "Vec/BTreeSet/BTreeMap cardinality and iterator protocols",
                "scoped parameter preservation after ensure",
            ],
            panic_unwinds: None,
            cleanup_work: None,
            tree_navigation_work: None,
            compiled_artifact_binding: None,
        }
    }

    fn source_bytes<'a>(
        context: &'a ContextSources<'_>,
        rows: &'a [CallerSource],
        owner: Owner,
    ) -> &'a [u8] {
        match owner {
            Owner::Caller(unit) => {
                let matching: Vec<_> = rows.iter().filter(|row| row.unit == unit).collect();
                assert_eq!(matching.len(), 1);
                &matching[0].bytes
            }
            Owner::Context(role) => match role {
                SourceRole::Native => context.native,
                SourceRole::Budget => context.budget,
                SourceRole::Input => context.input,
                SourceRole::JsonSize => context.json_size,
                SourceRole::JsonField => context.json_field,
                SourceRole::ExchangeSchema => context.exchange_schema,
                SourceRole::ExchangeRun => context.exchange_run,
                SourceRole::ExchangeSplit => context.exchange_split,
                SourceRole::ExchangeLimits => context.exchange_limits,
                SourceRole::DispatchGenerator => context.dispatch_generator,
                SourceRole::Formats => context.formats,
            },
        }
    }

    // Independent fixture inspection/mutation uses Syn, as the existing source
    // owner does. This is not a new executable recognizer or a source receipt.
    fn syntax(bytes: &[u8]) -> syn::File {
        syn::parse_file(from_utf8(bytes).unwrap()).unwrap()
    }

    fn function(file: &syn::File, name: &str) -> syn::Block {
        let mut matching = Vec::new();
        for item in &file.items {
            if let syn::Item::Fn(definition) = item
                && definition.sig.ident == name
            {
                matching.push(definition.block.as_ref().clone());
            }
            if let Some((owner, method)) = name.split_once("::")
                && let syn::Item::Impl(implementation) = item
                && let syn::Type::Path(ty) = implementation.self_ty.as_ref()
                && ty.qself.is_none()
                && ty
                    .path
                    .segments
                    .last()
                    .is_some_and(|segment| segment.ident == owner)
            {
                for member in &implementation.items {
                    if let syn::ImplItem::Fn(definition) = member
                        && definition.sig.ident == method
                    {
                        matching.push(definition.block.clone());
                    }
                }
            }
        }
        assert_eq!(
            matching.len(),
            1,
            "one actual top-level source function: {name}"
        );
        matching.pop().unwrap()
    }

    fn local<'a>(body: &'a syn::Block, name: &str) -> &'a syn::Local {
        let matching: Vec<_> = body
            .stmts
            .iter()
            .filter_map(|statement| {
                let syn::Stmt::Local(binding) = statement else {
                    return None;
                };
                matches!(&binding.pat, syn::Pat::Ident(pattern) if pattern.ident == name)
                    .then_some(binding)
            })
            .collect();
        assert_eq!(matching.len(), 1, "one source local: {name}");
        matching[0]
    }

    fn before(context: &ContextSources<'_>, rows: &[CallerSource]) {
        // These deliberately fake JSON labels exercise only the existing
        // conditional context recipe check. They cannot bind a real capture.
        let identity = json!({"fixture":"fake_caller_identity"});
        let roots = json!({"fixture":"fake_caller_roots"});
        let census = json!({"fixture":"fake_caller_census"});
        let binding = ContextBinding {
            descriptor_binding: &identity,
            capture_binding: &identity,
            context_roots: &roots,
            compiled_sources: &census,
        };
        assert_eq!(bind_attempt_context(&binding, context).map(|_| ()), Ok(()));
        assert_eq!(
            rows.iter()
                .filter(|row| !super::imp_support_unit(row.unit)
                    && !super::module_support_unit(row.unit))
                .count(),
            16
        );
        assert_eq!(
            rows.iter()
                .filter(|row| super::imp_support_unit(row.unit))
                .count(),
            5
        );
        assert_eq!(
            rows.iter()
                .filter(|row| !super::module_support_unit(row.unit))
                .count(),
            21
        );
        assert_eq!(
            rows.iter()
                .filter(|row| super::module_support_unit(row.unit)
                    && !matches!(
                        row.unit,
                        CallerUnit::ExchangePlan | CallerUnit::ProviderGeneralPlan
                    ))
                .count(),
            20
        );
        assert_eq!(
            rows.iter()
                .filter(|row| matches!(
                    row.unit,
                    CallerUnit::ExchangePlan | CallerUnit::ProviderGeneralPlan
                ))
                .count(),
            2
        );
        assert_eq!(
            rows.iter()
                .filter(|row| super::module_support_unit(row.unit))
                .count(),
            22
        );
        assert_eq!(rows.len(), 43);
        for (unit, path, bytes) in CALLER_SOURCES {
            let matching: Vec<_> = rows.iter().filter(|row| row.unit == unit).collect();
            assert_eq!(matching.len(), 1);
            assert_eq!(matching[0].path, path);
            assert_eq!(matching[0].bytes, bytes);
            assert_eq!(matching[0].sha256, digest(bytes));
        }
        for anchor in expected().source_chain {
            let file = syntax(source_bytes(context, rows, anchor.owner));
            assert!(!function(&file, anchor.item).stmts.is_empty());
        }
    }

    // Arithmetic over explicitly hypothetical field values, not runtime policy
    // facts and not the implementation of source-derived expressions.
    fn project(
        expression: &CapExpression,
        impressions: u64,
        requested: u64,
        funded: u64,
        core_nodes: u64,
        host_nodes: u64,
    ) -> u64 {
        match expression {
            CapExpression::Field(field) => match field {
                CapField::ResourceImpressions => impressions,
                CapField::RequestedHostBidders => requested,
                CapField::FundedBidders => funded,
                CapField::CoreInputNodes => core_nodes,
                CapField::HostParsedNodes => host_nodes,
            },
            CapExpression::Literal { source, value } => {
                assert!(matches!(
                    source.owner,
                    Owner::Caller(CallerUnit::CorePrepare | CallerUnit::RuntimeBudget)
                        | Owner::Context(SourceRole::ExchangeRun)
                ));
                assert!(!source.item.is_empty());
                *value
            }
            CapExpression::Min(left, right) => {
                project(left, impressions, requested, funded, core_nodes, host_nodes).min(project(
                    right,
                    impressions,
                    requested,
                    funded,
                    core_nodes,
                    host_nodes,
                ))
            }
            CapExpression::Max(left, right) => {
                project(left, impressions, requested, funded, core_nodes, host_nodes).max(project(
                    right,
                    impressions,
                    requested,
                    funded,
                    core_nodes,
                    host_nodes,
                ))
            }
            CapExpression::Add(left, right) => {
                project(left, impressions, requested, funded, core_nodes, host_nodes)
                    .checked_add(project(
                        right,
                        impressions,
                        requested,
                        funded,
                        core_nodes,
                        host_nodes,
                    ))
                    .expect("small hypothetical scoped-population operands")
            }
        }
    }

    fn pending(contract: &CallerContract) {
        assert_eq!(
            contract.unresolved_helpers,
            [
                "authentic parent and remaining type ancestry",
                "integer ordering/conversion semantics and costs",
                "typed JSON and normalization impression preservation",
                "Vec/BTreeSet/BTreeMap cardinality and iterator protocols",
                "scoped parameter preservation after ensure",
            ]
        );
        assert_eq!(contract.panic_unwinds, None);
        assert_eq!(contract.cleanup_work, None);
        assert_eq!(contract.tree_navigation_work, None);
        assert_eq!(contract.parameter_borrow_preserved, None);
        assert_eq!(
            contract.required_borrow,
            BorrowDuty::UnchangedBidderParametersFromScopedEnsure
        );
        assert_eq!(contract.compiled_artifact_binding, None);
        assert_eq!(
            contract.cleanup_duties,
            [
                CleanupDuty::RejectedImpression,
                CleanupDuty::RetainErrorAndUnwind,
                CleanupDuty::ScopedRequestRelease,
                CleanupDuty::PartialMaterialization,
            ]
        );
    }

    #[test]
    fn original_impressions_follow_both_core_admission_representations() {
        let context = context();
        let rows = sources();
        before(&context, &rows);
        let file = syntax(source_bytes(
            &context,
            &rows,
            Owner::Caller(CallerUnit::CorePrepare),
        ));
        let constants: Vec<_> = file
            .items
            .iter()
            .filter_map(|item| {
                if let syn::Item::Const(value) = item
                    && value.ident == "MAX_AUCTION_IMPRESSIONS"
                {
                    Some(value)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(constants.len(), 1);
        assert_eq!(constants[0].ty.to_token_stream().to_string(), "u16");
        assert_eq!(constants[0].expr.to_token_stream().to_string(), "100");
        let limits = function(&file, "normalization_limits");
        let expected_limits: syn::Block = syn::parse_quote! {{
            PrepareLimits {
                max_impressions: u32::from(
                    limits.max_impressions_per_auction.min(MAX_AUCTION_IMPRESSIONS),
                ),
                max_copied_header_bytes: limits.max_copied_header_bytes,
            }
        }};
        assert_eq!(
            limits.to_token_stream().to_string(),
            expected_limits.to_token_stream().to_string()
        );
        let admitted = function(&file, "admit_input");
        let syn::Stmt::Expr(syn::Expr::Match(branches), None) = admitted.stmts.last().unwrap()
        else {
            panic!("actual representation dispatch");
        };
        assert_eq!(branches.arms.len(), 2);
        assert_eq!(
            branches.arms[0].pat.to_token_stream().to_string(),
            quote!(AuctionInput::Json { bytes, headers }).to_string()
        );
        assert_eq!(
            branches.arms[1].pat.to_token_stream().to_string(),
            quote!(AuctionInput::Typed { request, headers }).to_string()
        );
        let normalized = syntax(source_bytes(
            &context,
            &rows,
            Owner::Caller(CallerUnit::NormalizedPrepare),
        ));
        let prepare = function(&normalized, "prepare");
        let got = local(&prepare, "got");
        let expected_got: syn::Stmt = syn::parse_quote! {
            let got = u32::try_from(req.imp.len()).unwrap_or(u32::MAX);
        };
        assert_eq!(
            got.to_token_stream().to_string(),
            expected_got.to_token_stream().to_string()
        );
        let contract = expected();
        pending(&contract);
        assert_eq!(
            project(&contract.original_impressions_upper, 7, 19, 3, 23, 41),
            7
        );
        assert_eq!(
            project(&contract.original_impressions_upper, 137, 19, 3, 23, 41),
            100
        );
        assert_eq!(
            project(&contract.original_impressions_upper, 0, 19, 3, 23, 41),
            0
        );
        assert_eq!(
            derive_caller_sources(&context, &rows, 1),
            Ok(contract.clone())
        );
        assert_eq!(derive_caller_sources(&context, &rows, 0), Ok(contract));
    }

    #[test]
    fn bidder_cap_records_clamp_then_nonzero_effective_cap() {
        let context = context();
        let rows = sources();
        before(&context, &rows);
        let run = function(&syntax(context.exchange_run), "run_auction");
        let cap = local(&run, "cap");
        let expected_cap: syn::Stmt = syn::parse_quote! {
            let cap = ctx.host.resource_limits.max_bidders_per_auction.max(1);
        };
        assert_eq!(
            cap.to_token_stream().to_string(),
            expected_cap.to_token_stream().to_string()
        );
        let host = function(
            &syntax(source_bytes(
                &context,
                &rows,
                Owner::Caller(CallerUnit::PolicyHost),
            )),
            "resolve_policy_host",
        );
        let expected_host: syn::Block = syn::parse_quote! {{
            let mut host = requested_policy_host(product, &policy.host);
            clamp_host_to_boot(&mut host, funded);
            host
        }};
        assert_eq!(
            host.to_token_stream().to_string(),
            expected_host.to_token_stream().to_string()
        );
        let contract = expected();
        // Only one hypothetical input changes at each adjacent boundary.
        for (impressions, requested, funded, original, bidders) in [
            (7_u64, 9_u64, 3_u64, 7_u64, 3_u64),
            (137, 9, 3, 100, 3),
            (137, 9, 11, 100, 9),
            (137, 2, 11, 100, 2),
            (137, 0, 11, 100, 1),
            (137, 0, 0, 100, 1),
            (137, 9, 0, 100, 1),
        ] {
            assert_eq!(
                project(
                    &contract.original_impressions_upper,
                    impressions,
                    requested,
                    funded,
                    23,
                    41,
                ),
                original
            );
            assert_eq!(
                project(
                    &contract.effective_bidder_cap,
                    impressions,
                    requested,
                    funded,
                    23,
                    41,
                ),
                bidders
            );
        }
        pending(&contract);
        assert_eq!(
            derive_caller_sources(&context, &rows, 1),
            Ok(contract.clone())
        );
        assert_eq!(derive_caller_sources(&context, &rows, 0), Ok(contract));
    }

    fn assert_scope_entry_and_parameter_borrow(context: &ContextSources<'_>) {
        let admit = function(&syntax(context.exchange_schema), "admit");
        let expected_bypass: syn::Stmt = syn::parse_quote! {
            if !mandatory && !funded_legacy { return true; }
        };
        assert_eq!(
            admit.stmts[2].to_token_stream().to_string(),
            expected_bypass.to_token_stream().to_string()
        );
        let expected_funding: syn::Stmt = syn::parse_quote! {
            if ctx.schema_scratch_bytes < NATIVE_SCHEMA_SCRATCH_BYTES
                || ctx.projection_reservation.is_none()
            {
                errors.push(error(NativeSchemaError::Unavailable));
                return false;
            }
        };
        assert_eq!(
            admit.stmts[4].to_token_stream().to_string(),
            expected_funding.to_token_stream().to_string()
        );
        let retain = function(&syntax(context.exchange_schema), "retain_valid");
        assert_eq!(retain.stmts.len(), 1);
        let syn::Stmt::Expr(syn::Expr::MethodCall(call), Some(_)) = &retain.stmts[0] else {
            panic!("actual retain call");
        };
        assert_eq!(call.method, "retain");
        assert_eq!(
            call.receiver.to_token_stream().to_string(),
            quote!(request.imp).to_string()
        );
        assert_eq!(call.args.len(), 1);
        let syn::Expr::Closure(predicate) = call.args.first().unwrap() else {
            panic!("actual retain predicate");
        };
        let syn::Expr::Block(predicate_body) = predicate.body.as_ref() else {
            panic!("actual predicate body");
        };
        let borrowed = local(&predicate_body.block, "result");
        let expected_borrow: syn::Stmt = syn::parse_quote! {
            let result = imp.ext.as_ref()
                .and_then(|ext| ext.bidder.as_ref())
                .ok_or(NativeSchemaError::InvalidParameters)
                .and_then(&mut validate);
        };
        assert_eq!(
            borrowed.to_token_stream().to_string(),
            expected_borrow.to_token_stream().to_string()
        );
    }

    fn assert_scoped_ensure_source(context: &ContextSources<'_>, rows: &[CallerSource]) {
        let budget = syntax(source_bytes(
            context,
            rows,
            Owner::Caller(CallerUnit::RuntimeBudget),
        ));
        let implicit: Vec<_> = budget
            .items
            .iter()
            .filter_map(|item| {
                if let syn::Item::Const(value) = item
                    && value.ident == "NORMALIZATION_IMPLICIT_NODES"
                {
                    Some(value)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(implicit.len(), 1);
        assert_eq!(implicit[0].expr.to_token_stream().to_string(), "30");
        let scrub = function(&syntax(context.exchange_run), "scrub_bidder_requests");
        let syn::Stmt::Expr(syn::Expr::ForLoop(scopes), None) = &scrub.stmts[0] else {
            panic!("actual serial scrub loop");
        };
        let expected_ensure: syn::Stmt = syn::parse_quote! {
            if let Some(scope_limits) = limits
                && let Err(error) = scope_limits.ensure(&pbr.request)
            {
                audit.start_scope();
                audit.fail_scope();
                return Err(error);
            }
        };
        assert_eq!(
            scopes.body.stmts[1].to_token_stream().to_string(),
            expected_ensure.to_token_stream().to_string()
        );
    }

    fn assert_scoped_limit_composition(context: &ContextSources<'_>, rows: &[CallerSource]) {
        let services = syntax(source_bytes(
            context,
            rows,
            Owner::Caller(CallerUnit::CoreServices),
        ));
        let normalized = function(&services, "normalized_construction_limits");
        let expected_nodes: syn::Stmt = syn::parse_quote! {
            let max_nodes = input_nodes
                .checked_add(NORMALIZATION_IMPLICIT_NODES)
                .ok_or(ResourceError::CapacityOverflow)?;
        };
        assert_eq!(
            local(&normalized, "max_nodes")
                .to_token_stream()
                .to_string(),
            expected_nodes.to_token_stream().to_string()
        );
        let run = function(&syntax(context.exchange_run), "run_auction");
        let expected_scoped: syn::Stmt = syn::parse_quote! {
            let scoped_limits = ctx
                .construction_limits
                .map(|limits| {
                    limits.with_supplement(
                        ctx.host.resource_limits.max_parsed_nodes,
                        ctx.host.resource_limits.max_outbound_raw_bytes,
                    )
                })
                .transpose()?;
        };
        assert_eq!(
            local(&run, "scoped_limits").to_token_stream().to_string(),
            expected_scoped.to_token_stream().to_string()
        );
    }

    fn assert_scope_guard_sources(
        context: &ContextSources<'_>,
        rows: &[CallerSource],
        contract: &CallerContract,
    ) {
        for gate in &contract.scope_guards {
            let owner = function(
                &syntax(source_bytes(context, rows, gate.source.owner)),
                gate.source.item,
            );
            assert!(!owner.stmts.is_empty());
            let anchor = match gate.guard {
                ScopeGuard::DeadlineBeforeScope => existing(SourceRole::ExchangeRun, "run_auction"),
                ScopeGuard::RegistryBeforeSchema | ScopeGuard::ConfigurationBeforeSchema => {
                    existing(SourceRole::ExchangeRun, "run_make_requests")
                }
                ScopeGuard::OptionalSchemaBypass
                | ScopeGuard::FundingAndProjectionBeforeRetain
                | ScopeGuard::RetainedNonemptyResult => {
                    existing(SourceRole::ExchangeSchema, "admit")
                }
                ScopeGuard::WholeScopedRequestBeforeScrub => {
                    existing(SourceRole::ExchangeRun, "scrub_bidder_requests")
                }
            };
            assert_eq!(gate.source, anchor);
        }
    }

    struct SchemaCallerStackFixture {
        admit: SourceAnchor,
        retain: SourceAnchor,
        error: SourceAnchor,
        native: SourceAnchor,
        entry: CallerStackSite,
        predicate: CallerStackSite,
        validation: CallerStackSite,
        retain_call: CallerStackSite,
        result_call: CallerStackSite,
        native_call: CallerStackSite,
        invalid_error: CallerStackSite,
        invalid_push: CallerStackSite,
        unavailable_error: CallerStackSite,
        unavailable_push: CallerStackSite,
        message: CallerStackSite,
    }

    fn schema_caller_stack_fixture() -> SchemaCallerStackFixture {
        let admit = existing(SourceRole::ExchangeSchema, "admit");
        let retain = existing(SourceRole::ExchangeSchema, "retain_valid");
        let error = existing(SourceRole::ExchangeSchema, "error");
        let native = existing(SourceRole::Native, "validate_native_parameters");
        let make_site = |source, expression: proc_macro2::TokenStream| {
            let syntax = syn::parse2::<syn::Expr>(expression)
                .expect("literal caller stack fixture is an expression");
            CallerStackSite {
                source,
                expression: tokens(&syntax),
            }
        };
        let predicate = make_site(
            retain,
            quote!(|imp| {
                let result = imp
                    .ext
                    .as_ref()
                    .and_then(|ext| ext.bidder.as_ref())
                    .ok_or(NativeSchemaError::InvalidParameters)
                    .and_then(&mut validate);
                match result {
                    Ok(()) => true,
                    Err(reason) => {
                        errors.push(error(reason));
                        false
                    }
                }
            }),
        );
        let validation = make_site(
            admit,
            quote!(|value| {
                validate_native_parameters(pbr.base.as_str(), value, &mut out.schema_work, || {
                    ctx.clock.now_monotonic() >= tmax.deadline.deadline_at
                })
            }),
        );
        let validation_expression = syn::parse_str::<syn::Expr>(&validation.expression).unwrap();
        let entry = make_site(
            admit,
            quote!(retain_valid(
                &mut pbr.request, errors, #validation_expression
            )),
        );
        let predicate_expression = syn::parse_str::<syn::Expr>(&predicate.expression).unwrap();
        let retain_call = make_site(retain, quote!(request.imp.retain(#predicate_expression)));
        let result_call = make_site(
            retain,
            quote!(
                imp.ext
                    .as_ref()
                    .and_then(|ext| ext.bidder.as_ref())
                    .ok_or(NativeSchemaError::InvalidParameters)
                    .and_then(&mut validate)
            ),
        );
        let native_call = make_site(
            admit,
            quote!(validate_native_parameters(
                pbr.base.as_str(),
                value,
                &mut out.schema_work,
                || { ctx.clock.now_monotonic() >= tmax.deadline.deadline_at }
            )),
        );
        let invalid_error = make_site(retain, quote!(error(reason)));
        let invalid_push = make_site(retain, quote!(errors.push(error(reason))));
        let unavailable_error = make_site(admit, quote!(error(NativeSchemaError::Unavailable)));
        let unavailable_push = make_site(
            admit,
            quote!(errors.push(error(NativeSchemaError::Unavailable))),
        );
        let message = make_site(error, quote!(message.into()));
        SchemaCallerStackFixture {
            admit,
            retain,
            error,
            native,
            entry,
            predicate,
            validation,
            retain_call,
            result_call,
            native_call,
            invalid_error,
            invalid_push,
            unavailable_error,
            unavailable_push,
            message,
        }
    }

    fn expected_schema_validation_paths(
        fixture: &SchemaCallerStackFixture,
    ) -> Vec<CallerStackPath> {
        use CallerStackFrame::{Callback, Own, WholeOperation};

        let admit = fixture.admit;
        let retain = fixture.retain;
        let native = fixture.native;
        let predicate = &fixture.predicate;
        let validation = &fixture.validation;
        let retain_call = &fixture.retain_call;
        let result_call = &fixture.result_call;
        let native_call = &fixture.native_call;
        vec![
            CallerStackPath {
                phase: "native validation",
                at: native_call.clone(),
                active: vec![
                    Own(admit),
                    Own(retain),
                    WholeOperation {
                        site: retain_call.clone(),
                        phase: "retain",
                    },
                    Callback(predicate.clone()),
                    WholeOperation {
                        site: result_call.clone(),
                        phase: "validation adapter",
                    },
                    Callback(validation.clone()),
                    Own(native),
                ],
            },
            CallerStackPath {
                phase: "missing parameters",
                at: result_call.clone(),
                active: vec![
                    Own(admit),
                    Own(retain),
                    WholeOperation {
                        site: retain_call.clone(),
                        phase: "retain",
                    },
                    Callback(predicate.clone()),
                    WholeOperation {
                        site: result_call.clone(),
                        phase: "validation adapter",
                    },
                ],
            },
        ]
    }

    fn expected_schema_reporting_paths(fixture: &SchemaCallerStackFixture) -> Vec<CallerStackPath> {
        use CallerStackFrame::{Callback, Own, WholeOperation};

        let admit = fixture.admit;
        let retain = fixture.retain;
        let error = fixture.error;
        let predicate = &fixture.predicate;
        let retain_call = &fixture.retain_call;
        let invalid_error = &fixture.invalid_error;
        let invalid_push = &fixture.invalid_push;
        let unavailable_error = &fixture.unavailable_error;
        let unavailable_push = &fixture.unavailable_push;
        let message = &fixture.message;
        let make_site = |source, expression: proc_macro2::TokenStream| CallerStackSite {
            source,
            expression: expression.to_string(),
        };
        vec![
            CallerStackPath {
                phase: "schema error evaluation",
                at: invalid_error.clone(),
                active: vec![
                    Own(admit),
                    Own(retain),
                    WholeOperation {
                        site: retain_call.clone(),
                        phase: "retain",
                    },
                    Callback(predicate.clone()),
                    Own(error),
                    WholeOperation {
                        site: message.clone(),
                        phase: "report message",
                    },
                ],
            },
            CallerStackPath {
                phase: "schema error push",
                at: invalid_push.clone(),
                active: vec![
                    Own(admit),
                    Own(retain),
                    WholeOperation {
                        site: retain_call.clone(),
                        phase: "retain",
                    },
                    Callback(predicate.clone()),
                    WholeOperation {
                        site: invalid_push.clone(),
                        phase: "report transfer",
                    },
                ],
            },
            CallerStackPath {
                phase: "unavailable error evaluation",
                at: unavailable_error.clone(),
                active: vec![
                    Own(admit),
                    Own(error),
                    WholeOperation {
                        site: message.clone(),
                        phase: "report message",
                    },
                ],
            },
            CallerStackPath {
                phase: "unavailable error push",
                at: unavailable_push.clone(),
                active: vec![
                    Own(admit),
                    WholeOperation {
                        site: unavailable_push.clone(),
                        phase: "unavailable transfer",
                    },
                ],
            },
            CallerStackPath {
                phase: "unavailable return",
                at: make_site(admit, quote!(return false)),
                active: vec![Own(admit)],
            },
        ]
    }

    fn expected_schema_cleanup_paths(fixture: &SchemaCallerStackFixture) -> Vec<CallerStackPath> {
        use CallerStackFrame::{Callback, Own, WholeOperation};

        let admit = fixture.admit;
        let retain = fixture.retain;
        let predicate = &fixture.predicate;
        let retain_call = &fixture.retain_call;
        let invalid_push = &fixture.invalid_push;
        let unavailable_push = &fixture.unavailable_push;
        vec![
            // These phase-specific paths require the named dependency
            // cleanup protocol; no dependency internals are source-proved.
            CallerStackPath {
                phase: "predicate cleanup",
                at: predicate.clone(),
                active: vec![
                    Own(admit),
                    Own(retain),
                    WholeOperation {
                        site: retain_call.clone(),
                        phase: "retain",
                    },
                    Callback(predicate.clone()),
                    WholeOperation {
                        site: predicate.clone(),
                        phase: "predicate cleanup",
                    },
                ],
            },
            CallerStackPath {
                phase: "report cleanup",
                at: invalid_push.clone(),
                active: vec![
                    Own(admit),
                    Own(retain),
                    WholeOperation {
                        site: retain_call.clone(),
                        phase: "retain",
                    },
                    Callback(predicate.clone()),
                    WholeOperation {
                        site: invalid_push.clone(),
                        phase: "report cleanup",
                    },
                ],
            },
            CallerStackPath {
                phase: "unavailable report cleanup",
                at: unavailable_push.clone(),
                active: vec![
                    Own(admit),
                    WholeOperation {
                        site: unavailable_push.clone(),
                        phase: "unavailable report cleanup",
                    },
                ],
            },
            CallerStackPath {
                phase: "rejected impression cleanup",
                at: retain_call.clone(),
                active: vec![
                    Own(admit),
                    Own(retain),
                    WholeOperation {
                        site: retain_call.clone(),
                        phase: "retain",
                    },
                    WholeOperation {
                        site: retain_call.clone(),
                        phase: "rejected impression cleanup",
                    },
                ],
            },
        ]
    }

    fn expected_schema_caller_requirements(
        fixture: &SchemaCallerStackFixture,
    ) -> Vec<CallerStackRequirement> {
        use CallerStackExit::{Normal, ReturnedError, Unwind};

        let retain_call = &fixture.retain_call;
        let result_call = &fixture.result_call;
        let message = fixture.message.clone();
        let invalid_push = &fixture.invalid_push;
        let unavailable_push = &fixture.unavailable_push;
        let predicate = &fixture.predicate;
        vec![
            CallerStackRequirement {
                site: retain_call.clone(),
                phase: "retain",
                operation: "Vec::retain whole operation including predicate protocol",
                exits: vec![Normal, ReturnedError, Unwind],
                target_bytes: None,
                target_binding: None,
            },
            CallerStackRequirement {
                site: result_call.clone(),
                phase: "validation adapter",
                operation: "Result::and_then whole operation including validation callback protocol",
                exits: vec![Normal, ReturnedError, Unwind],
                target_bytes: None,
                target_binding: None,
            },
            CallerStackRequirement {
                site: message,
                phase: "report message",
                operation: "message Into<String> whole operation including partial/error/unwind cleanup",
                exits: vec![Normal, ReturnedError, Unwind],
                target_bytes: None,
                target_binding: None,
            },
            CallerStackRequirement {
                site: invalid_push.clone(),
                phase: "report transfer",
                operation: "Vec::push whole operation including schema-created ErrorEntry transfer/cleanup",
                exits: vec![Normal, ReturnedError, Unwind],
                target_bytes: None,
                target_binding: None,
            },
            CallerStackRequirement {
                site: unavailable_push.clone(),
                phase: "unavailable transfer",
                operation: "Vec::push whole operation including unavailable ErrorEntry transfer/cleanup",
                exits: vec![Normal, ReturnedError, Unwind],
                target_bytes: None,
                target_binding: None,
            },
            CallerStackRequirement {
                site: predicate.clone(),
                phase: "predicate cleanup",
                operation: "retain predicate local/error ordinary/unwind cleanup whole operation",
                exits: vec![Normal, ReturnedError, Unwind],
                target_bytes: None,
                target_binding: None,
            },
            CallerStackRequirement {
                site: invalid_push.clone(),
                phase: "report cleanup",
                operation: "schema-created report temporary/partial/error/unwind cleanup whole operation",
                exits: vec![Normal, ReturnedError, Unwind],
                target_bytes: None,
                target_binding: None,
            },
            CallerStackRequirement {
                site: unavailable_push.clone(),
                phase: "unavailable report cleanup",
                operation: "unavailable report temporary/partial/error/unwind cleanup whole operation",
                exits: vec![Normal, ReturnedError, Unwind],
                target_bytes: None,
                target_binding: None,
            },
            CallerStackRequirement {
                site: retain_call.clone(),
                phase: "rejected impression cleanup",
                operation: "Vec::retain rejected Imp ordinary/error/unwind cleanup whole operation",
                exits: vec![Normal, ReturnedError, Unwind],
                target_bytes: None,
                target_binding: None,
            },
        ]
    }

    fn expected_complete_caller_requirements(
        fixture: &SchemaCallerStackFixture,
    ) -> Vec<CallerStackRequirement> {
        let retain = fixture.retain;
        let mut requirements = expected_schema_caller_requirements(fixture);
        for (expression_tokens, phase, operation) in [
            (
                quote!(imp.ext.as_ref()),
                "optional extension view",
                "Option::as_ref whole operation",
            ),
            (
                quote!(imp.ext.as_ref().and_then(|ext| ext.bidder.as_ref())),
                "optional parameter adapter",
                "Option::and_then whole operation including callback protocol and cleanup",
            ),
            (
                quote!(
                    imp.ext
                        .as_ref()
                        .and_then(|ext| ext.bidder.as_ref())
                        .ok_or(NativeSchemaError::InvalidParameters)
                ),
                "missing parameter conversion",
                "Option::ok_or whole operation",
            ),
        ] {
            let expression: syn::Expr = syn::parse2(expression_tokens).unwrap();
            requirements.push(CallerStackRequirement {
                site: CallerStackSite {
                    source: retain,
                    expression: tokens(&expression),
                },
                phase,
                operation,
                exits: vec![
                    CallerStackExit::Normal,
                    CallerStackExit::ReturnedError,
                    CallerStackExit::Unwind,
                ],
                target_bytes: None,
                target_binding: None,
            });
        }
        requirements
    }

    fn expected_schema_caller_stack(fixture: &SchemaCallerStackFixture) -> CallerStackContract {
        use CallerStackFrame::{Callback, Own};

        let admit = fixture.admit;
        let retain = fixture.retain;
        let error = fixture.error;
        let native = fixture.native;
        let entry = fixture.entry.clone();
        let predicate = &fixture.predicate;
        let validation = &fixture.validation;
        let result_call = &fixture.result_call;
        let invalid_error = &fixture.invalid_error;
        let invalid_push = &fixture.invalid_push;
        let unavailable_error = &fixture.unavailable_error;
        let unavailable_push = &fixture.unavailable_push;
        let make_site = |source, expression: proc_macro2::TokenStream| CallerStackSite {
            source,
            expression: expression.to_string(),
        };
        let expiry: syn::Expr =
            syn::parse_quote!(|| { ctx.clock.now_monotonic() >= tmax.deadline.deadline_at });
        let clock: syn::Expr = syn::parse_quote!(ctx.clock.now_monotonic());
        let mut paths = expected_schema_validation_paths(fixture);
        paths.extend(expected_schema_reporting_paths(fixture));
        paths.extend(expected_schema_cleanup_paths(fixture));
        paths.extend(expected_schema_receiver_paths(fixture));
        let requirements = expected_complete_caller_requirements(fixture);
        CallerStackContract {
            entry,
            expiry_closure: CallerStackSite {
                source: admit,
                expression: tokens(&expiry),
            },
            expiry_clock_call: CallerStackSite {
                source: admit,
                expression: tokens(&clock),
            },
            own_frames: vec![
                (Own(admit), None),
                (Own(retain), None),
                (Own(error), None),
                (Own(native), None),
                (Callback(predicate.clone()), None),
                (Callback(validation.clone()), None),
                (
                    Callback(make_site(retain, quote!(|ext| ext.bidder.as_ref()))),
                    None,
                ),
                (Own(SourceAnchor::json_field_view()), None),
            ],
            paths,
            before: vec![
                (result_call.clone(), invalid_error.clone()),
                (invalid_error.clone(), invalid_push.clone()),
                (unavailable_error.clone(), unavailable_push.clone()),
                (invalid_push.clone(), make_site(retain, quote!(false))),
                (
                    unavailable_push.clone(),
                    make_site(admit, quote!(return false)),
                ),
            ],
            returns: vec![
                (
                    result_call.clone(),
                    quote!(Err(NativeSchemaError::InvalidParameters)).to_string(),
                ),
                (
                    make_site(retain, quote!(Ok(()) => true)),
                    quote!(true).to_string(),
                ),
                (make_site(retain, quote!(false)), quote!(false).to_string()),
                (
                    make_site(admit, quote!(return false)),
                    quote!(false).to_string(),
                ),
                (
                    make_site(admit, quote!(!pbr.request.imp.is_empty())),
                    quote!(!pbr.request.imp.is_empty()).to_string(),
                ),
            ],
            requirements,
        }
    }

    fn expected_schema_receiver_paths(fixture: &SchemaCallerStackFixture) -> Vec<CallerStackPath> {
        use CallerStackFrame::{Callback, Own, WholeOperation};
        let site = |expression_tokens: proc_macro2::TokenStream| {
            let expression: syn::Expr = syn::parse2(expression_tokens).unwrap();
            CallerStackSite {
                source: fixture.retain,
                expression: tokens(&expression),
            }
        };
        let view = site(quote!(imp.ext.as_ref()));
        let adapter = site(quote!(imp.ext.as_ref().and_then(|ext| ext.bidder.as_ref())));
        let missing = site(quote!(
            imp.ext
                .as_ref()
                .and_then(|ext| ext.bidder.as_ref())
                .ok_or(NativeSchemaError::InvalidParameters)
        ));
        let callback = site(quote!(|ext| ext.bidder.as_ref()));
        let json_field = site(quote!(ext.bidder.as_ref()));
        let prefix = [
            Own(fixture.admit),
            Own(fixture.retain),
            WholeOperation {
                site: fixture.retain_call.clone(),
                phase: "retain",
            },
            Callback(fixture.predicate.clone()),
        ];
        [
            (
                "optional extension view",
                view.clone(),
                vec![WholeOperation {
                    site: view,
                    phase: "optional extension view",
                }],
            ),
            (
                "optional parameter adapter",
                json_field,
                vec![
                    WholeOperation {
                        site: adapter,
                        phase: "optional parameter adapter",
                    },
                    Callback(callback),
                    Own(SourceAnchor::json_field_view()),
                ],
            ),
            (
                "missing parameter conversion",
                missing.clone(),
                vec![WholeOperation {
                    site: missing,
                    phase: "missing parameter conversion",
                }],
            ),
        ]
        .into_iter()
        .map(|(phase, at, suffix)| CallerStackPath {
            phase,
            at,
            active: prefix.iter().cloned().chain(suffix).collect(),
        })
        .collect()
    }

    fn assert_schema_caller_path_exclusions(
        path: &CallerStackPath,
        fixture: &SchemaCallerStackFixture,
    ) {
        use CallerStackFrame::{Callback, Own, WholeOperation};

        let admit = fixture.admit;
        let retain = fixture.retain;
        let error = fixture.error;
        let native = fixture.native;
        let predicate = &fixture.predicate;
        let validation = &fixture.validation;
        let retain_call = &fixture.retain_call;
        let result_call = fixture.result_call.clone();
        let invalid_push = fixture.invalid_push.clone();
        let unavailable_push = fixture.unavailable_push.clone();
        if path.phase != "native validation" {
            assert!(!path.active.contains(&Own(native)));
            assert!(!path.active.contains(&Callback(validation.clone())));
        }
        if path.phase.contains("error evaluation") {
            assert!(!path.active.iter().any(|frame| matches!(frame,
                WholeOperation { site, .. }
                    if site == &invalid_push || site == &unavailable_push)));
        }
        if path.phase.contains("error push") {
            assert!(!path.active.contains(&Own(error)));
            assert!(!path.active.iter().any(|frame| matches!(frame,
                WholeOperation { site, .. } if site == &result_call)));
        }
        if path.phase == "rejected impression cleanup" {
            assert_eq!(
                path.active,
                vec![
                    Own(admit),
                    Own(retain),
                    WholeOperation {
                        site: retain_call.clone(),
                        phase: "retain"
                    },
                    WholeOperation {
                        site: retain_call.clone(),
                        phase: "rejected impression cleanup"
                    },
                ]
            );
            assert!(!path.active.contains(&Callback(predicate.clone())));
        }
    }

    fn assert_schema_caller_path_sources(
        path: &CallerStackPath,
        stack: &CallerStackContract,
        fixture: &SchemaCallerStackFixture,
    ) {
        use CallerStackFrame::{Callback, Own, WholeOperation};

        let admit = fixture.admit;
        let retain = fixture.retain;
        let error = fixture.error;
        let native = fixture.native;
        for frame in &path.active {
            if let WholeOperation { site, phase } = frame {
                assert_eq!(
                    stack
                        .requirements
                        .iter()
                        .filter(
                            |requirement| &requirement.site == site && &requirement.phase == phase
                        )
                        .count(),
                    1
                );
            }
            let source = match frame {
                Own(source) => source,
                Callback(site) | WholeOperation { site, .. } => &site.source,
            };
            assert!(
                [
                    admit,
                    retain,
                    error,
                    native,
                    SourceAnchor::json_field_view()
                ]
                .contains(source),
                "no broader auction, fanout or request-building frame: {source:?}"
            );
        }
    }

    fn assert_schema_caller_requirements(stack: &CallerStackContract) {
        use CallerStackExit::{Normal, ReturnedError, Unwind};
        use CallerStackFrame::WholeOperation;

        for requirement in &stack.requirements {
            assert_eq!(requirement.exits, [Normal, ReturnedError, Unwind]);
            assert_eq!(requirement.target_bytes, None);
            assert_eq!(requirement.target_binding, None);
            assert!(
                stack
                    .paths
                    .iter()
                    .any(|path| path.active.iter().any(|frame| {
                        matches!(frame, WholeOperation { site, phase }
                    if site == &requirement.site && phase == &requirement.phase)
                    }))
            );
        }
    }

    fn assert_schema_caller_stack(context: &ContextSources<'_>, rows: &[CallerSource]) {
        let fixture = schema_caller_stack_fixture();
        let expected_stack = expected_schema_caller_stack(&fixture);
        let actual = derive_caller_sources(context, rows, 0).expect("existing source contract");
        pending(&actual);
        assert_eq!(actual.schema_stack_data(), &Ok(expected_stack));
        let stack = actual
            .schema_stack_data()
            .as_ref()
            .expect("source-derived admission topology");
        assert_eq!(stack.paths.len(), 14);
        assert_eq!(stack.requirements.len(), 12);
        for path in &stack.paths {
            assert_schema_caller_path_exclusions(path, &fixture);
            assert_schema_caller_path_sources(path, stack, &fixture);
        }
        assert_schema_caller_requirements(stack);
        assert!(stack.own_frames.iter().all(|(_, bytes)| bytes.is_none()));
        assert_schema_stack_selected_bodies(context, rows);
        assert_schema_stack_receivers(context, rows);
        assert_schema_stack_callbacks(context, rows);
        assert_schema_expiry_callbacks(context, rows);
        assert_schema_stack_unique_expressions(context, rows);
    }

    #[test]
    fn schema_receiver_chain_keeps_option_callback_and_json_field_frames() {
        let matched = schema_stack_test_matches(&context(), &sources());
        let stack = super::schema_caller_stack(&matched).unwrap();
        let retain = existing(SourceRole::ExchangeSchema, "retain_valid");
        let closure: syn::Expr = syn::parse_quote!(|ext| ext.bidder.as_ref());
        let callback = CallerStackFrame::Callback(CallerStackSite {
            source: retain,
            expression: tokens(&closure),
        });
        let own = CallerStackFrame::Own(super::SourceAnchor::json_field_view());
        for frame in [&callback, &own] {
            assert!(stack.own_frames.iter().any(|(actual, _)| actual == frame));
            assert!(stack.paths.iter().any(|path| path.active.contains(frame)));
        }
        let expressions: [syn::Expr; 3] = [
            syn::parse_quote!(imp.ext.as_ref()),
            syn::parse_quote!(imp.ext.as_ref().and_then(|ext| ext.bidder.as_ref())),
            syn::parse_quote!(
                imp.ext
                    .as_ref()
                    .and_then(|ext| ext.bidder.as_ref())
                    .ok_or(NativeSchemaError::InvalidParameters)
            ),
        ];
        for expression in expressions {
            assert!(
                stack
                    .requirements
                    .iter()
                    .any(|row| row.site.source == retain
                        && row.site.expression == tokens(&expression))
            );
        }
        assert_eq!(stack.requirements.len(), 12);
        assert_eq!(stack.own_frames.len(), 8);
        assert_schema_caller_requirements(&stack);
        let retain_body = super::schema_stack_body(&matched, retain).unwrap();
        assert_eq!(
            super::schema_stack_receiver_coverage(&stack, retain_body, retain),
            Ok(())
        );
        for ordinal in 0..8 {
            let mut changed = stack.clone();
            let call =
                super::original_calls(&retain.function_identity(), retain_body)[ordinal].clone();
            if let Some(index) = changed
                .requirements
                .iter()
                .position(|row| row.site.source == retain && row.site.expression == call.expression)
            {
                changed.requirements.remove(index);
            } else {
                let owner = if ordinal == 5 {
                    SourceAnchor::json_field_view()
                } else {
                    existing(SourceRole::ExchangeSchema, "error")
                };
                changed
                    .own_frames
                    .retain(|(frame, _)| frame != &CallerStackFrame::Own(owner));
            }
            assert_eq!(
                super::schema_stack_receiver_coverage(&changed, retain_body, retain),
                Err(CallerStackRefusal::NotDerived),
                "call ordinal {ordinal}"
            );
        }
    }

    #[test]
    fn schema_receiver_coverage_reaches_count_path_and_callback_refusals() {
        let matched = schema_stack_test_matches(&context(), &sources());
        let stack = super::schema_caller_stack(&matched).unwrap();
        let retain = existing(SourceRole::ExchangeSchema, "retain_valid");
        let body = super::schema_stack_body(&matched, retain).unwrap();
        assert_eq!(
            super::schema_stack_receiver_coverage(&stack, body, retain),
            Ok(())
        );
        let mut extra_call = body.clone();
        extra_call
            .stmts
            .push(syn::parse_quote!(fake_uncovered_call();));
        assert_eq!(
            super::original_calls(&retain.function_identity(), &extra_call).len(),
            9
        );
        assert_eq!(
            super::schema_stack_receiver_coverage(&stack, &extra_call, retain),
            Err(CallerStackRefusal::NotDerived)
        );
        for (ordinal, owner) in [
            (5, SourceAnchor::json_field_view()),
            (7, existing(SourceRole::ExchangeSchema, "error")),
        ] {
            let frame = CallerStackFrame::Own(owner);
            let mut changed = stack.clone();
            let calls = super::original_calls(&retain.function_identity(), body);
            let mut removed = 0;
            for path in &mut changed.paths {
                if path.at.source == retain && path.at.expression == calls[ordinal].expression {
                    let before = path.active.len();
                    path.active.retain(|entry| entry != &frame);
                    removed += before.checked_sub(path.active.len()).unwrap();
                }
            }
            assert!(removed > 0);
            assert!(changed.own_frames.iter().any(|(entry, _)| entry == &frame));
            assert_eq!(
                super::schema_stack_receiver_coverage(&changed, body, retain),
                Err(CallerStackRefusal::NotDerived)
            );
        }
        let callback: syn::Expr = syn::parse_quote!(|ext| ext.bidder.as_ref());
        let mut changed = stack.clone();
        let path = changed
            .paths
            .iter_mut()
            .find(|path| path.phase == "optional parameter adapter")
            .unwrap();
        let frame = path
            .active
            .iter()
            .find(|frame| {
                matches!(frame,
            CallerStackFrame::Callback(site) if site.expression == tokens(&callback))
            })
            .cloned()
            .unwrap();
        path.active.retain(|entry| entry != &frame);
        assert!(changed.own_frames.iter().any(|(entry, _)| entry == &frame));
        assert_eq!(
            super::schema_stack_receiver_coverage(&changed, body, retain),
            Err(CallerStackRefusal::NotDerived)
        );
    }

    fn schema_stack_test_matches(
        context: &ContextSources<'_>,
        rows: &[CallerSource],
    ) -> Vec<super::Matched> {
        let parsed = super::ParsedSources::new(context, &borrowed_sources(rows)).unwrap();
        super::match_rules(&parsed).unwrap()
    }

    fn assert_schema_stack_selected_bodies(context: &ContextSources<'_>, rows: &[CallerSource]) {
        let matched = schema_stack_test_matches(context, rows);
        assert_eq!(
            super::schema_caller_stack(&matched),
            Ok(expected_schema_caller_stack(&schema_caller_stack_fixture()))
        );
        for item in ["admit", "retain_valid", "error"] {
            let anchor = existing(SourceRole::ExchangeSchema, item);
            let mut missing = schema_stack_test_matches(context, rows);
            missing.retain(|function| function.anchor != anchor);
            assert_eq!(
                super::schema_caller_stack(&missing),
                Err(CallerStackRefusal::NotDerived)
            );
            let mut duplicate = schema_stack_test_matches(context, rows);
            let original = duplicate
                .iter()
                .find(|function| function.anchor == anchor)
                .unwrap();
            let repeated = super::Matched {
                anchor: original.anchor,
                signature: original.signature.clone(),
                body: original.body.clone(),
            };
            duplicate.push(repeated);
            assert_eq!(
                super::schema_caller_stack(&duplicate),
                Err(CallerStackRefusal::NotDerived)
            );
            let mut changed = schema_stack_test_matches(context, rows);
            changed
                .iter_mut()
                .find(|function| function.anchor == anchor)
                .unwrap()
                .body
                .stmts
                .clear();
            assert_eq!(
                super::schema_caller_stack(&changed),
                Err(CallerStackRefusal::NotDerived)
            );
        }
    }

    fn assert_schema_stack_receivers(context: &ContextSources<'_>, rows: &[CallerSource]) {
        let mut matched = schema_stack_test_matches(context, rows);
        let anchor = existing(SourceRole::ExchangeSchema, "retain_valid");
        let function = matched
            .iter_mut()
            .find(|function| function.anchor == anchor)
            .unwrap();
        let syn::Stmt::Expr(syn::Expr::MethodCall(call), Some(_)) = &mut function.body.stmts[0]
        else {
            panic!("original retain operation");
        };
        assert_eq!(tokens(&call.receiver), quote!(request.imp).to_string());
        *call.receiver = syn::parse_quote!(request.other_imp);
        assert_eq!(
            super::schema_caller_stack(&matched),
            Err(CallerStackRefusal::NotDerived)
        );
    }

    fn assert_schema_stack_callbacks(context: &ContextSources<'_>, rows: &[CallerSource]) {
        let mut matched = schema_stack_test_matches(context, rows);
        let anchor = existing(SourceRole::ExchangeSchema, "admit");
        let function = matched
            .iter_mut()
            .find(|function| function.anchor == anchor)
            .unwrap();
        let syn::Stmt::Expr(syn::Expr::Call(entry), Some(_)) = &mut function.body.stmts[5] else {
            panic!("original schema admission call");
        };
        let Some(syn::Expr::Closure(callback)) = entry.args.last_mut() else {
            panic!("original validation callback");
        };
        assert_eq!(
            tokens(callback),
            schema_caller_stack_fixture().validation.expression
        );
        *callback.body = syn::parse_quote!({ validate_other_parameters(value) });
        assert_eq!(
            super::schema_caller_stack(&matched),
            Err(CallerStackRefusal::NotDerived)
        );
    }

    fn assert_schema_expiry_source_refusal(
        context: &ContextSources<'_>,
        rows: &[CallerSource],
        replacement: &syn::Block,
        label: &str,
    ) {
        let mut file = syntax(context.exchange_schema);
        replace_function_body(&mut file, "admit", replacement);
        let bytes = file.to_token_stream().to_string().into_bytes();
        assert_ne!(bytes, context.exchange_schema, "{label}");
        let changed_context = ContextSources {
            exchange_schema: &bytes,
            ..*context
        };
        for attempts in [0, 1] {
            assert_eq!(
                derive_caller_sources(&changed_context, rows, attempts),
                Err(Refusal::Context(ContextRefusal::SourceShape(
                    SourceRole::ExchangeSchema
                ))),
                "changed source, not a stale digest: {label}"
            );
        }
    }

    fn replace_schema_expiry_callback(
        block: &mut syn::Block,
        original: &syn::Expr,
        replacement: syn::Expr,
        label: &str,
    ) {
        let Some(syn::Stmt::Expr(syn::Expr::Call(entry), Some(_))) = block.stmts.get_mut(5) else {
            panic!("original schema admission call");
        };
        let Some(syn::Expr::Closure(validation)) = entry.args.last_mut() else {
            panic!("original validation callback");
        };
        let syn::Expr::Block(body) = validation.body.as_mut() else {
            panic!("original validation body");
        };
        let [syn::Stmt::Expr(syn::Expr::Call(native), None)] = body.block.stmts.as_mut_slice()
        else {
            panic!("original native validation call");
        };
        let expiry = native.args.last_mut().unwrap();
        assert_eq!(tokens(expiry), tokens(original), "{label}");
        *expiry = replacement;
    }

    fn assert_schema_expiry_callbacks(context: &ContextSources<'_>, rows: &[CallerSource]) {
        let original: syn::Expr =
            syn::parse_quote!(|| { ctx.clock.now_monotonic() >= tmax.deadline.deadline_at });
        let clock: syn::Expr = syn::parse_quote!(ctx.clock.now_monotonic());
        let controls: [(&str, syn::Expr, usize); 2] = [
            (
                "wrong expiry comparison",
                syn::parse_quote!(|| { ctx.clock.now_monotonic() < tmax.deadline.deadline_at }),
                1,
            ),
            (
                "repeated clock evaluation",
                syn::parse_quote!(|| {
                    ctx.clock.now_monotonic();
                    ctx.clock.now_monotonic() >= tmax.deadline.deadline_at
                }),
                2,
            ),
        ];
        for (label, replacement, clock_occurrences) in controls {
            let mut matched = schema_stack_test_matches(context, rows);
            let anchor = existing(SourceRole::ExchangeSchema, "admit");
            let function = matched
                .iter_mut()
                .find(|function| function.anchor == anchor)
                .unwrap();
            assert_eq!(
                super::CallerStackExpressions::new(anchor, &function.body).site(&clock),
                Ok(CallerStackSite {
                    source: anchor,
                    expression: tokens(&clock)
                })
            );
            replace_schema_expiry_callback(&mut function.body, &original, replacement, label);
            let expressions = super::CallerStackExpressions::new(anchor, &function.body);
            assert_eq!(
                expressions
                    .expressions
                    .iter()
                    .filter(|expression| **expression == tokens(&clock))
                    .count(),
                clock_occurrences,
                "{label}"
            );
            if clock_occurrences == 2 {
                assert_eq!(
                    expressions.site(&clock),
                    Err(CallerStackRefusal::NotDerived),
                    "{label}"
                );
            }
            assert_schema_expiry_source_refusal(context, rows, &function.body, label);
            assert_eq!(
                super::schema_caller_stack(&matched),
                Err(CallerStackRefusal::NotDerived),
                "{label}"
            );
        }
    }

    fn assert_schema_stack_unique_expressions(context: &ContextSources<'_>, rows: &[CallerSource]) {
        let mut matched = schema_stack_test_matches(context, rows);
        let anchor = existing(SourceRole::ExchangeSchema, "admit");
        let function = matched
            .iter_mut()
            .find(|function| function.anchor == anchor)
            .unwrap();
        let statement = function.body.stmts[5].clone();
        let syn::Stmt::Expr(entry, Some(_)) = &statement else {
            panic!("original admission expression");
        };
        let expected = schema_caller_stack_fixture().entry;
        assert_eq!(tokens(entry), expected.expression);
        assert_eq!(
            super::CallerStackExpressions::new(anchor, &function.body).site(entry),
            Ok(expected)
        );
        function.body.stmts.insert(5, statement.clone());
        assert_eq!(
            super::CallerStackExpressions::new(anchor, &function.body).site(entry),
            Err(CallerStackRefusal::NotDerived)
        );
        assert_eq!(
            super::schema_caller_stack(&matched),
            Err(CallerStackRefusal::NotDerived)
        );
    }

    #[test]
    fn scope_gates_do_not_discharge_retention_or_cleanup() {
        let context = context();
        let rows = sources();
        before(&context, &rows);
        assert_receiver_scrub_helper_source(&context, &rows);
        assert_scope_entry_and_parameter_borrow(&context);
        let contract = expected();
        assert_scoped_ensure_source(&context, &rows);
        assert_scoped_limit_composition(&context, &rows);
        assert_eq!(project(&contract.scoped_nodes_upper, 7, 9, 3, 23, 41), 94);
        assert_eq!(project(&contract.scoped_nodes_upper, 7, 9, 3, 31, 41), 102);
        assert_eq!(project(&contract.scoped_nodes_upper, 7, 9, 3, 31, 53), 114);
        // This expression is not a B-tree invariant or navigation-work proof.
        assert_eq!(contract.tree_navigation_work, None);
        assert_eq!(contract.scope_guards.len(), 7);
        assert_scope_guard_sources(&context, &rows, &contract);
        pending(&contract);
        // No reached retain predicate is not evidence of free scope setup/drop.
        assert_eq!(
            derive_caller_sources(&context, &rows, 0),
            Ok(contract.clone())
        );
        assert_eq!(derive_caller_sources(&context, &rows, 3), Ok(contract));
        assert_fold_reporting_transfers(&context, &rows);
        assert_requested_key_reporting(&context, &rows);
        assert_schema_caller_stack(&context, &rows);
        assert_imp_preservation_support(&context, &rows);
        assert_imp_preservation_drifts(&context, &rows);
        assert_imp_support_identity_receipts();
        assert_imp_support_namespace_and_signature_drifts(&context, &rows);
    }

    fn assert_receiver_scrub_helper_source(context: &ContextSources<'_>, rows: &[CallerSource]) {
        let owner = Owner::Context(SourceRole::ExchangeRun);
        let mut parsed = super::ParsedSources::new(context, &borrowed_sources(rows)).unwrap();
        let matched = super::match_rules(&parsed).unwrap();
        assert_eq!(super::scope_recipes(&parsed, &matched), Ok(()));
        let original_file = parsed.file(owner).unwrap().clone();
        for replacement in [
            syn::parse_quote!(pass_id),
            syn::parse_quote!(decision.allow_host_ids),
        ] {
            let changed = module_expression_control(
                &original_file,
                "receiver_scrub_decisions",
                syn::parse_quote!(pass_id && decision.allow_host_ids),
                replacement,
            );
            parsed
                .files
                .iter_mut()
                .find(|(key, _)| *key == owner)
                .unwrap()
                .1 = changed;
            assert_eq!(
                super::scope_recipes(&parsed, &matched),
                Err(Refusal::Context(ContextRefusal::SourceShape(
                    SourceRole::ExchangeRun
                )))
            );
        }
        parsed
            .files
            .iter_mut()
            .find(|(key, _)| *key == owner)
            .unwrap()
            .1 = original_file;
        assert_eq!(super::scope_recipes(&parsed, &matched), Ok(()));
    }

    fn replace_function_body(file: &mut syn::File, name: &str, replacement: &syn::Block) {
        let mut changed = Vec::new();
        for item in &mut file.items {
            if let syn::Item::Fn(function) = item
                && function.sig.ident == name
            {
                *function.block = replacement.clone();
                changed.push(replacement);
            }
            if let Some((owner, method)) = name.split_once("::")
                && let syn::Item::Impl(implementation) = item
                && implementation.self_ty.to_token_stream().to_string() == owner
            {
                for member in &mut implementation.items {
                    if let syn::ImplItem::Fn(function) = member
                        && function.sig.ident == method
                    {
                        function.block = replacement.clone();
                        changed.push(replacement);
                    }
                }
            }
        }
        assert_eq!(changed.len(), 1, "one original fixture function: {name}");
    }

    fn allocated_error_map_control(file: &syn::File) -> syn::Block {
        let mut block = function(file, "run_auction");
        let initializer = block
            .stmts
            .iter_mut()
            .find_map(|statement| {
                let syn::Stmt::Local(binding) = statement else {
                    return None;
                };
                matches!(&binding.pat, syn::Pat::Ident(pattern)
                if pattern.ident == "make_requests_output")
                .then_some(binding)
            })
            .unwrap();
        let syn::Expr::Struct(output) = initializer.init.as_mut().unwrap().expr.as_mut() else {
            panic!("original output struct initializer");
        };
        let field = output.fields.iter_mut().find(|field| {
            matches!(&field.member, syn::Member::Named(name) if name == "bidder_pre_errors")
        }).unwrap();
        assert_eq!(
            field.expr.to_token_stream().to_string(),
            quote!(BTreeMap::new()).to_string()
        );
        field.expr = syn::parse_quote! {
            capped.iter().map(|pbr| (pbr.bidder.clone(), Vec::with_capacity(11))).collect()
        };
        block
    }

    fn admission_base_key_control(file: &syn::File) -> syn::Block {
        let mut block = function(file, "admit");
        let syn::Stmt::Local(binding) = &mut block.stmts[3] else {
            panic!("schema error map entry binding");
        };
        let Some(initializer) = binding.init.as_mut() else {
            panic!("schema error map initializer");
        };
        let syn::Expr::MethodCall(default) = initializer.expr.as_mut() else {
            panic!("schema error map default");
        };
        let syn::Expr::MethodCall(entry) = default.receiver.as_mut() else {
            panic!("schema error map entry");
        };
        assert_eq!(entry.method, "entry");
        let Some(key) = entry.args.first() else {
            panic!("schema error map key");
        };
        assert_eq!(
            key.to_token_stream().to_string(),
            quote!(pbr.bidder.clone()).to_string()
        );
        entry.args[0] = syn::parse_quote!(pbr.base.clone());
        block
    }

    fn grouped_base_key_control(file: &syn::File) -> syn::Block {
        struct RebindMapKey {
            changed: usize,
        }

        impl VisitMut for RebindMapKey {
            fn visit_expr_method_call_mut(&mut self, i: &mut syn::ExprMethodCall) {
                if i.method == "entry"
                    && i.receiver.to_token_stream().to_string() == "per_bidder_imps"
                {
                    assert_eq!(i.args.len(), 1);
                    assert_eq!(i.args[0].to_token_stream().to_string(), "bidder_name");
                    i.args[0] = syn::parse_quote!(base.clone());
                    self.changed = self.changed.checked_add(1).expect("mutation count fits");
                }
                visit_mut::visit_expr_method_call_mut(self, i);
            }
        }

        let mut block = function(file, "group_one_imp");
        let mut visitor = RebindMapKey { changed: 0 };
        visitor.visit_block_mut(&mut block);
        assert_eq!(visitor.changed, 1, "one requested-identity map insertion");
        block
    }

    fn materialized_base_key_control(file: &syn::File) -> syn::Block {
        struct RebindMaterializedIdentity {
            changed: usize,
        }

        impl VisitMut for RebindMaterializedIdentity {
            fn visit_expr_struct_mut(&mut self, i: &mut syn::ExprStruct) {
                if i.path.to_token_stream().to_string() == "PerBidderRequest" {
                    let mut fields = i.fields.iter_mut().filter(|field| {
                        matches!(&field.member, syn::Member::Named(name) if name == "bidder")
                    });
                    let Some(field) = fields.next() else {
                        panic!("requested bidder field");
                    };
                    assert!(fields.next().is_none());
                    assert_eq!(
                        field.expr.to_token_stream().to_string(),
                        quote!(bidder_name.clone()).to_string()
                    );
                    field.expr = syn::parse_quote!(base.clone());
                    self.changed = self.changed.checked_add(1).expect("mutation count fits");
                }
                visit_mut::visit_expr_struct_mut(self, i);
            }
        }

        let mut block = function(file, "materialize_per_bidder");
        let mut visitor = RebindMaterializedIdentity { changed: 0 };
        visitor.visit_block_mut(&mut block);
        assert_eq!(visitor.changed, 1, "one materialized requested bidder");
        block
    }

    fn retain_without_schema_error_control(file: &syn::File) -> syn::Block {
        struct RemoveSchemaErrorPush {
            changed: usize,
        }

        impl VisitMut for RemoveSchemaErrorPush {
            fn visit_expr_method_call_mut(&mut self, i: &mut syn::ExprMethodCall) {
                if i.method == "push" && i.receiver.to_token_stream().to_string() == "errors" {
                    assert_eq!(i.args.len(), 1);
                    *i = syn::parse_quote!(errors.clear());
                    self.changed = self.changed.checked_add(1).expect("mutation count fits");
                }
                visit_mut::visit_expr_method_call_mut(self, i);
            }
        }

        let mut block = function(file, "retain_valid");
        let mut visitor = RemoveSchemaErrorPush { changed: 0 };
        visitor.visit_block_mut(&mut block);
        assert_eq!(visitor.changed, 1, "one schema-error vector append");
        block
    }

    fn changed_schema_error_mapping_control(file: &syn::File) -> syn::Block {
        let mut block = function(file, "error");
        let syn::Stmt::Local(binding) = &mut block.stmts[0] else {
            panic!("schema-error mapping local");
        };
        let Some(initializer) = binding.init.as_mut() else {
            panic!("schema-error mapping initializer");
        };
        let syn::Expr::Match(mapping) = initializer.expr.as_mut() else {
            panic!("schema-error mapping match");
        };
        let Some(arm) = mapping.arms.first_mut() else {
            panic!("invalid-parameters mapping arm");
        };
        let syn::Expr::Tuple(fields) = arm.body.as_mut() else {
            panic!("invalid-parameters mapping tuple");
        };
        let Some(syn::Expr::Lit(message)) = fields.elems.get_mut(1) else {
            panic!("invalid-parameters message literal");
        };
        message.lit = syn::parse_quote!("fake schema error message");
        block
    }

    fn pre_schema_error_write_control(file: &syn::File) -> syn::Block {
        let mut block = function(file, "run_make_requests");
        let schema_admission: syn::Stmt = syn::parse_quote! {
            if !schema::admit(ctx, pbr, tmax, out) { return; }
        };
        let matches = block
            .stmts
            .iter()
            .enumerate()
            .filter_map(|(index, statement)| {
                (tokens(statement) == tokens(&schema_admission)).then_some(index)
            })
            .collect::<Vec<_>>();
        let [index] = matches.as_slice() else {
            panic!("one schema admission call in request construction");
        };
        block.stmts.insert(
            *index,
            syn::parse_quote! {
                out.bidder_pre_errors.entry(pbr.bidder.clone()).or_default().push(
                    ErrorEntry { code: 5, message: "fake earlier error".into() }
                );
            },
        );
        block
    }

    fn changed_grouped_map_control(file: &syn::File) -> syn::Block {
        struct ChangeRequestedMap {
            changed: usize,
        }

        impl VisitMut for ChangeRequestedMap {
            fn visit_local_mut(&mut self, i: &mut syn::Local) {
                if matches!(&i.pat, syn::Pat::Ident(pattern) if pattern.ident == "per_bidder_imps")
                {
                    let Some(initializer) = i.init.as_mut() else {
                        panic!("requested-impression map initializer");
                    };
                    *initializer.expr = syn::parse_quote!(HashMap::new());
                    self.changed = self.changed.checked_add(1).expect("mutation count fits");
                }
                visit_mut::visit_local_mut(self, i);
            }
        }

        let mut block = function(file, "discover_participation");
        let mut visitor = ChangeRequestedMap { changed: 0 };
        visitor.visit_block_mut(&mut block);
        assert_eq!(
            visitor.changed, 1,
            "one requested-impression map initializer"
        );
        block
    }

    fn duplicated_scope_control(file: &syn::File) -> syn::Block {
        let mut block = function(file, "run_auction");
        let loops = block
            .stmts
            .iter()
            .enumerate()
            .filter_map(|(index, statement)| {
                matches!(statement, syn::Stmt::Expr(syn::Expr::ForLoop(loop_), None)
                if loop_.pat.to_token_stream().to_string() == "pbr"
                    && loop_.expr.to_token_stream().to_string() == quote!(&mut capped).to_string())
                .then_some(index)
            })
            .collect::<Vec<_>>();
        let [index] = loops.as_slice() else {
            panic!("one original construction loop");
        };
        block.stmts.insert(*index, syn::parse_quote! {
            if let Some(first) = capped.first() {
                capped.push(PerBidderRequest {
                    bidder: first.bidder.clone(), base: first.base.clone(), request: first.request.clone(),
                });
            }
        });
        block
    }

    fn shadowed_grouped_control(file: &syn::File) -> syn::Block {
        let mut block = function(file, "run_auction");
        let (index, _) = super::local(
            &block,
            existing(SourceRole::ExchangeRun, "run_auction"),
            "live",
        )
        .unwrap();
        block.stmts.insert(
            index,
            syn::parse_quote! {
                let participation = fake_grouped_wrapper(participation);
            },
        );
        block
    }

    fn repeated_construction_control(file: &syn::File) -> syn::Block {
        let mut block = function(file, "run_auction");
        let loops = block
            .stmts
            .iter()
            .enumerate()
            .filter_map(|(index, statement)| {
                matches!(statement, syn::Stmt::Expr(syn::Expr::ForLoop(loop_), None)
                if loop_.pat.to_token_stream().to_string() == "pbr"
                && loop_.expr.to_token_stream().to_string() == quote!(&mut capped).to_string())
                .then_some(index)
            })
            .collect::<Vec<_>>();
        let [index] = loops.as_slice() else {
            panic!("one original construction loop");
        };
        block.stmts.insert(
            index.checked_add(1).unwrap(),
            syn::parse_quote! {
                for fake_pbr in &mut capped {
                    run_make_requests(ctx, underlying, fake_pbr, gpc, &resolved, projection,
                        &mut make_requests_output).await;
                }
            },
        );
        block
    }

    fn borrowed_sources(rows: &[CallerSource]) -> Vec<BorrowedCallerSource<'_>> {
        rows.iter()
            .map(|row| BorrowedCallerSource {
                unit: row.unit,
                path: row.path,
                bytes: &row.bytes,
                sha256: &row.sha256,
            })
            .collect()
    }

    type RequestedKeyControl = (&'static str, Owner, &'static str, syn::Block);

    fn requested_key_controls(
        original: &super::ParsedSources,
    ) -> impl Iterator<Item = RequestedKeyControl> {
        requested_key_identity_controls(original)
            .into_iter()
            .chain(requested_key_group_controls(original))
            .chain(requested_key_closure_controls(original))
    }

    fn requested_key_identity_controls(
        original: &super::ParsedSources,
    ) -> [RequestedKeyControl; 4] {
        let run_owner = Owner::Context(SourceRole::ExchangeRun);
        let split_owner = Owner::Context(SourceRole::ExchangeSplit);
        let run = original.file(run_owner).unwrap();
        let mut cross_key = function(run, "record_construction_outcome");
        cross_key.stmts.insert(
            0,
            syn::parse_quote! {
                let bidder = &BidderName::new("fake_other");
            },
        );
        [
            (
                "recursive map view",
                split_owner,
                "GroupedBidders::bidder_imps",
                syn::parse_quote!({ self.bidder_imps() }),
            ),
            (
                "duplicated sampling",
                run_owner,
                "apply_sampling",
                syn::parse_quote!({
                    let mut kept = names.clone();
                    kept.extend(names);
                    kept
                }),
            ),
            (
                "cross-key earlier reporting",
                run_owner,
                "record_construction_outcome",
                cross_key,
            ),
            (
                "allocated empty incoming vectors",
                run_owner,
                "run_auction",
                allocated_error_map_control(run),
            ),
        ]
    }

    fn requested_key_group_controls(original: &super::ParsedSources) -> [RequestedKeyControl; 4] {
        let split_owner = Owner::Context(SourceRole::ExchangeSplit);
        let schema_owner = Owner::Context(SourceRole::ExchangeSchema);
        [
            (
                "schema errors keyed by base",
                schema_owner,
                "admit",
                admission_base_key_control(original.file(schema_owner).unwrap()),
            ),
            (
                "grouped scope keyed by base",
                split_owner,
                "group_one_imp",
                grouped_base_key_control(original.file(split_owner).unwrap()),
            ),
            (
                "requested-impression map shape changes",
                split_owner,
                "discover_participation",
                changed_grouped_map_control(original.file(split_owner).unwrap()),
            ),
            (
                "materialized alias replaced by base",
                split_owner,
                "materialize_per_bidder",
                materialized_base_key_control(original.file(split_owner).unwrap()),
            ),
        ]
    }

    fn requested_key_closure_controls(original: &super::ParsedSources) -> [RequestedKeyControl; 6] {
        let run_owner = Owner::Context(SourceRole::ExchangeRun);
        let schema_owner = Owner::Context(SourceRole::ExchangeSchema);
        let run = original.file(run_owner).unwrap();
        [
            (
                "schema vector populated before admission",
                run_owner,
                "run_make_requests",
                pre_schema_error_write_control(run),
            ),
            (
                "schema validation omits its error append",
                Owner::Context(SourceRole::ExchangeSchema),
                "retain_valid",
                retain_without_schema_error_control(original.file(schema_owner).unwrap()),
            ),
            (
                "schema error mapping changes",
                Owner::Context(SourceRole::ExchangeSchema),
                "error",
                changed_schema_error_mapping_control(original.file(schema_owner).unwrap()),
            ),
            (
                "duplicated requested scope",
                run_owner,
                "run_auction",
                duplicated_scope_control(run),
            ),
            (
                "shadowed grouped lineage",
                run_owner,
                "run_auction",
                shadowed_grouped_control(run),
            ),
            (
                "repeated construction after loop",
                run_owner,
                "run_auction",
                repeated_construction_control(run),
            ),
        ]
    }

    fn assert_construction_reference_profile(original: &super::ParsedSources) {
        let owner = Owner::Context(SourceRole::ExchangeRun);
        let block = function(original.file(owner).unwrap(), "run_auction");
        let controls: [(&str, syn::Stmt); 5] = [
            (
                "function value",
                syn::parse_quote!(let fake_reentry = run_make_requests;),
            ),
            (
                "qualified raw reference",
                syn::parse_quote!(let fake_reentry = self::r#run_make_requests;),
            ),
            (
                "local item",
                syn::parse_quote!(
                    const FAKE_LOCAL: usize = 0;
                ),
            ),
            ("opaque macro", syn::parse_quote!(fake_opaque!();)),
            (
                "conditional expression",
                syn::parse_quote!(#[cfg(any())] fake_probe();),
            ),
        ];
        for (label, statement) in controls {
            assert_eq!(super::construction_reference_profile(&block, owner), Ok(()));
            let mut changed = block.clone();
            let insertion = changed.stmts.len().checked_sub(1).unwrap();
            changed.stmts.insert(insertion, statement);
            assert_ne!(
                changed.to_token_stream().to_string(),
                block.to_token_stream().to_string()
            );
            assert_eq!(
                super::construction_reference_profile(&changed, owner),
                Err(Refusal::Context(ContextRefusal::SourceShape(
                    SourceRole::ExchangeRun
                ))),
                "whole-function reference refusal: {label}"
            );
            assert_eq!(super::construction_reference_profile(&block, owner), Ok(()));
        }
    }

    fn assert_requested_key_reporting(context: &ContextSources<'_>, rows: &[CallerSource]) {
        let borrowed = borrowed_sources(rows);
        let original = super::ParsedSources::new(context, &borrowed).unwrap();
        assert_construction_reference_profile(&original);
        let mut outcomes = Vec::new();
        // Original AST DATA below the byte gate; digest refusal must not mask
        // missing ownership semantics in the actual caller matcher.
        for (label, owner, name, replacement) in requested_key_controls(&original) {
            let mut parsed = super::ParsedSources::new(context, &borrowed).unwrap();
            let matched = super::match_rules(&parsed).unwrap();
            assert_eq!(
                super::derive_matched_caller(&parsed, &matched),
                Ok(expected())
            );
            let (_, file) = parsed
                .files
                .iter_mut()
                .find(|(key, _)| *key == owner)
                .unwrap();
            assert_ne!(
                function(file, name).to_token_stream().to_string(),
                replacement.to_token_stream().to_string(),
                "changed original fixture: {label}"
            );
            replace_function_body(file, name, &replacement);
            assert_eq!(
                function(file, name).to_token_stream().to_string(),
                replacement.to_token_stream().to_string()
            );
            let changed = super::match_rules(&parsed).unwrap();
            outcomes.push((label, super::derive_matched_caller(&parsed, &changed)));
            let restored_match = super::match_rules(&original).unwrap();
            assert_eq!(
                super::derive_matched_caller(&original, &restored_match),
                Ok(expected())
            );
        }
        let refused = |role| Err(Refusal::Context(ContextRefusal::SourceShape(role)));
        assert_eq!(
            outcomes,
            vec![
                ("recursive map view", refused(SourceRole::ExchangeSplit)),
                ("duplicated sampling", refused(SourceRole::ExchangeRun)),
                (
                    "cross-key earlier reporting",
                    refused(SourceRole::ExchangeRun)
                ),
                (
                    "allocated empty incoming vectors",
                    refused(SourceRole::ExchangeRun)
                ),
                (
                    "schema errors keyed by base",
                    refused(SourceRole::ExchangeSchema)
                ),
                (
                    "grouped scope keyed by base",
                    refused(SourceRole::ExchangeSplit)
                ),
                (
                    "requested-impression map shape changes",
                    refused(SourceRole::ExchangeSplit)
                ),
                (
                    "materialized alias replaced by base",
                    refused(SourceRole::ExchangeSplit)
                ),
                (
                    "schema vector populated before admission",
                    refused(SourceRole::ExchangeRun)
                ),
                (
                    "schema validation omits its error append",
                    refused(SourceRole::ExchangeSchema)
                ),
                (
                    "schema error mapping changes",
                    refused(SourceRole::ExchangeSchema)
                ),
                (
                    "duplicated requested scope",
                    refused(SourceRole::ExchangeRun)
                ),
                ("shadowed grouped lineage", refused(SourceRole::ExchangeRun)),
                (
                    "repeated construction after loop",
                    refused(SourceRole::ExchangeRun)
                ),
            ],
            "requested-key freshness must follow source lineage, not empty length or base identity"
        );
    }

    fn assert_fold_reporting_transfers(context: &ContextSources<'_>, rows: &[CallerSource]) {
        let borrowed = borrowed_sources(rows);
        let parsed = super::ParsedSources::new(context, &borrowed).unwrap();
        let anchor = existing(SourceRole::ExchangeRun, "fold_prefanout_bookkeeping");
        let original: syn::Stmt = syn::parse_quote! {
            for (bidder, errs) in bidder_pre_errors {
                bundles.entry(bidder).or_default().errors.extend(errs);
            }
        };
        let mut outcomes = Vec::new();
        // Hypothetical AST DATA below the byte-identity gate: these must fail
        // for changed transfers, not merely for changed source hashes.
        let controls: [(&str, syn::Stmt); 4] = [
            (
                "cloned source map",
                syn::parse_quote! {
                    for (bidder, errs) in bidder_pre_errors.clone() {
                        bundles.entry(bidder).or_default().errors.extend(errs);
                    }
                },
            ),
            (
                "cloned destination key",
                syn::parse_quote! {
                    for (bidder, errs) in bidder_pre_errors {
                        bundles.entry(bidder.clone()).or_default().errors.extend(errs);
                    }
                },
            ),
            (
                "cloned incoming entries",
                syn::parse_quote! {
                    for (bidder, errs) in bidder_pre_errors {
                        bundles.entry(bidder).or_default().errors.extend(errs.clone());
                    }
                },
            ),
            (
                "duplicated destination entries",
                syn::parse_quote! {
                    for (bidder, errs) in bidder_pre_errors {
                        let destination = &mut bundles.entry(bidder).or_default().errors;
                        destination.extend(errs.clone());
                        destination.extend(errs);
                    }
                },
            ),
        ];
        for (label, replacement) in controls {
            let mut matched = super::match_rules(&parsed).unwrap();
            assert_eq!(
                super::derive_matched_caller(&parsed, &matched),
                Ok(expected())
            );
            let function = matched.iter_mut().find(|row| row.anchor == anchor).unwrap();
            assert_eq!(
                function.body.stmts[0].to_token_stream().to_string(),
                original.to_token_stream().to_string(),
            );
            assert_ne!(
                replacement.to_token_stream().to_string(),
                original.to_token_stream().to_string(),
            );
            function.body.stmts[0] = replacement;
            outcomes.push((label, super::derive_matched_caller(&parsed, &matched)));
            let restored = super::match_rules(&parsed).unwrap();
            assert_eq!(
                super::derive_matched_caller(&parsed, &restored),
                Ok(expected())
            );
        }
        let refused = || {
            Err(Refusal::Context(ContextRefusal::SourceShape(
                SourceRole::ExchangeRun,
            )))
        };
        assert_eq!(
            outcomes,
            vec![
                ("cloned source map", refused()),
                ("cloned destination key", refused()),
                ("cloned incoming entries", refused()),
                ("duplicated destination entries", refused()),
            ],
            "normal reporting must move entries exactly once"
        );
    }

    fn assert_missing_caller_sources(context: &ContextSources<'_>, rows: &[CallerSource]) {
        for (unit, _, _) in CALLER_SOURCES {
            let mut missing = rows.to_vec();
            let index = missing.iter().position(|row| row.unit == unit).unwrap();
            assert_eq!(missing.remove(index).unit, unit);
            for attempts in [1, 0] {
                assert_eq!(
                    derive_caller_sources(context, &missing, attempts),
                    Err(Refusal::MissingSource(unit))
                );
            }
        }
    }

    fn assert_rehashed_caller_constants(context: &ContextSources<'_>, rows: &[CallerSource]) {
        for (unit, name, literal, substitution) in [
            (
                CallerUnit::CorePrepare,
                "MAX_AUCTION_IMPRESSIONS",
                "100",
                syn::parse_quote!(101),
            ),
            (
                CallerUnit::RuntimeBudget,
                "NORMALIZATION_IMPLICIT_NODES",
                "30",
                syn::parse_quote!(31),
            ),
        ] {
            let replacement: syn::Expr = substitution;
            let mut changed = rows.to_vec();
            let row = changed.iter_mut().find(|row| row.unit == unit).unwrap();
            let original = row.bytes.clone();
            let mut file = syntax(&row.bytes);
            let mut hits = 0_usize;
            for item in &mut file.items {
                if let syn::Item::Const(value) = item
                    && value.ident == name
                {
                    assert_eq!(value.expr.to_token_stream().to_string(), literal);
                    *value.expr = replacement.clone();
                    hits = hits.checked_add(1).unwrap();
                }
            }
            assert_eq!(hits, 1);
            row.bytes = file.to_token_stream().to_string().into_bytes();
            row.sha256 = digest(&row.bytes);
            assert_eq!(row.sha256, digest(&row.bytes));
            assert_ne!(row.bytes, original);
            for attempts in [1, 0] {
                assert_eq!(
                    derive_caller_sources(context, &changed, attempts),
                    Err(Refusal::SourceShape(unit))
                );
            }
        }
    }

    fn assert_rehashed_bidder_clamp(context: &ContextSources<'_>, rows: &[CallerSource]) {
        let mut clamped = rows.to_vec();
        let row = clamped
            .iter_mut()
            .find(|row| row.unit == CallerUnit::PolicyResolve)
            .unwrap();
        let original = row.bytes.clone();
        let mut file = syntax(&row.bytes);
        let mut hits = 0_usize;
        for item in &mut file.items {
            if let syn::Item::Fn(function) = item
                && function.sig.ident == "clamp_host_to_boot"
            {
                let expected: syn::Stmt = syn::parse_quote! {
                    limits.max_bidders_per_auction = limits.max_bidders_per_auction
                        .min(usize::try_from(boot.max_bidders_per_auction).unwrap_or(usize::MAX));
                };
                assert_eq!(
                    function.block.stmts[1].to_token_stream().to_string(),
                    expected.to_token_stream().to_string()
                );
                function.block.stmts[1] = syn::parse_quote! {
                    limits.max_bidders_per_auction = limits.max_bidders_per_auction
                        .max(usize::try_from(boot.max_bidders_per_auction).unwrap_or(usize::MAX));
                };
                hits = hits.checked_add(1).unwrap();
            }
        }
        assert_eq!(hits, 1);
        row.bytes = file.to_token_stream().to_string().into_bytes();
        row.sha256 = digest(&row.bytes);
        assert_eq!(row.sha256, digest(&row.bytes));
        assert_ne!(row.bytes, original);
        for attempts in [1, 0] {
            assert_eq!(
                derive_caller_sources(context, &clamped, attempts),
                Err(Refusal::SourceShape(CallerUnit::PolicyResolve))
            );
        }
    }

    fn assert_changed_effective_floor(context: &ContextSources<'_>, rows: &[CallerSource]) {
        let mut file = syntax(context.exchange_run);
        let mut hits = 0_usize;
        for item in &mut file.items {
            if let syn::Item::Fn(function) = item
                && function.sig.ident == "run_auction"
            {
                for statement in &mut function.block.stmts {
                    if let syn::Stmt::Local(binding) = statement
                        && matches!(&binding.pat, syn::Pat::Ident(name) if name.ident == "cap")
                    {
                        let initial = &mut binding.init.as_mut().unwrap().expr;
                        let expected: syn::Expr = syn::parse_quote!(
                            ctx.host.resource_limits.max_bidders_per_auction.max(1)
                        );
                        assert_eq!(
                            initial.to_token_stream().to_string(),
                            expected.to_token_stream().to_string()
                        );
                        **initial = syn::parse_quote!(
                            ctx.host.resource_limits.max_bidders_per_auction.max(0)
                        );
                        hits = hits.checked_add(1).unwrap();
                    }
                }
            }
        }
        assert_eq!(hits, 1);
        let bytes = file.to_token_stream().to_string().into_bytes();
        assert_ne!(bytes, context.exchange_run);
        let changed_context = ContextSources {
            exchange_run: &bytes,
            ..*context
        };
        for attempts in [1, 0] {
            assert_eq!(
                derive_caller_sources(&changed_context, rows, attempts),
                Err(Refusal::Context(super::super::Refusal::SourceShape(
                    SourceRole::ExchangeRun
                )))
            );
        }
    }

    fn assert_rehashed_import_redirects(context: &ContextSources<'_>, rows: &[CallerSource]) {
        for (unit, prefix, binding) in [
            (CallerUnit::CoreAuctionRoot, "services", "AuctionServices"),
            (
                CallerUnit::CoreConfigRoot,
                "auctioneer_config",
                "SharedAppConfig",
            ),
            (
                CallerUnit::CoreConfigRoot,
                "auctioneer_provider",
                "ModulePolicy",
            ),
            (CallerUnit::OpenRtbRoot, "prepare", "PrepareLimits"),
            (CallerUnit::RuntimeRoot, "budget", "ResolvedIsolateLimits"),
            (CallerUnit::ExchangeRoot, "run", "run_auction"),
            (CallerUnit::BidderRoot, "types", "BidderName"),
        ] {
            let mut redirected = rows.to_vec();
            let row = redirected
                .iter_mut()
                .find(|source| source.unit == unit)
                .unwrap();
            let before = row.bytes.clone();
            let mut file = syntax(&row.bytes);
            let mut hits = 0_usize;
            for item in &mut file.items {
                if let syn::Item::Use(import) = item
                    && import.to_token_stream().to_string().contains(binding)
                    && let syn::UseTree::Path(path) = &mut import.tree
                    && path.ident == prefix
                {
                    assert_eq!(path.ident, prefix);
                    path.ident = syn::parse_quote!(fake_caller_module);
                    hits = hits.checked_add(1).unwrap();
                }
            }
            assert_eq!(hits, 1);
            row.bytes = file.to_token_stream().to_string().into_bytes();
            row.sha256 = digest(&row.bytes);
            assert_eq!(row.sha256, digest(&row.bytes));
            assert_ne!(row.bytes, before);
            for attempts in [1, 0] {
                assert_eq!(
                    derive_caller_sources(context, &redirected, attempts),
                    Err(Refusal::SourceShape(unit))
                );
            }
        }
    }

    fn assert_rehashed_module_execution_guard(context: &ContextSources<'_>, rows: &[CallerSource]) {
        let original: syn::Stmt = syn::parse_quote! {
            let modules_active = validate_modules(settings, services, &host)?;
        };
        for attempts in [0, 1] {
            assert_eq!(
                derive_caller_sources(context, rows, attempts),
                Ok(expected())
            );
        }
        let controls: [(&str, Option<syn::Stmt>); 4] = [
            ("deleted module execution guard", None),
            (
                "inverted module execution predicate",
                Some(syn::parse_quote! {
                    let modules_active = !validate_modules(settings, services, &host)?;
                }),
            ),
            (
                "wrong module execution configuration field",
                Some(syn::parse_quote! {
                    let modules_active = settings.floor_currency.is_some();
                }),
            ),
            (
                "cfg-disabled module execution guard",
                Some(syn::parse_quote! {
                    #[cfg(any())]
                    let modules_active = validate_modules(settings, services, &host)?;
                }),
            ),
        ];
        for (label, replacement) in controls {
            let mut changed = rows.to_vec();
            let row = changed
                .iter_mut()
                .find(|row| row.unit == CallerUnit::CorePrepare)
                .unwrap();
            let before = row.bytes.clone();
            let mut file = syntax(&row.bytes);
            let mut block = function(&file, "prepare_state");
            assert_eq!(
                block
                    .stmts
                    .iter()
                    .filter(|statement| tokens(*statement) == tokens(&original))
                    .count(),
                1,
                "one original module execution guard: {label}"
            );
            let guard_index = block
                .stmts
                .iter()
                .position(|statement| tokens(statement) == tokens(&original))
                .expect("the unique module execution guard must exist");
            assert_eq!(
                tokens(&block.stmts.remove(guard_index)),
                tokens(&original),
                "{label}"
            );
            if let Some(candidate) = replacement {
                assert_ne!(tokens(&candidate), tokens(&original), "{label}");
                block.stmts.insert(guard_index, candidate);
            }
            replace_function_body(&mut file, "prepare_state", &block);
            row.bytes = file.to_token_stream().to_string().into_bytes();
            row.sha256 = digest(&row.bytes);
            assert_eq!(row.sha256, digest(&row.bytes), "{label}");
            assert_ne!(row.bytes, before, "{label}");
            for attempts in [0, 1] {
                assert_eq!(
                    derive_caller_sources(context, &changed, attempts),
                    Err(Refusal::SourceShape(CallerUnit::CorePrepare)),
                    "changed source, not a stale digest: {label}, attempts {attempts}"
                );
            }
        }
    }

    fn assert_rehashed_module_fault_imports(context: &ContextSources<'_>, rows: &[CallerSource]) {
        let parsed = super::ParsedSources::new(context, &borrowed_sources(rows)).unwrap();
        assert_eq!(super::module_execution_imports(&parsed), Ok(()));
        let expected: syn::Item = syn::parse_quote! {
            #[cfg(any(test, feature = "test-support"))]
            use crate::test_support::general_faults;
        };
        for (label, replacements) in module_fault_import_controls(&expected) {
            let mut changed = rows.to_vec();
            let row = changed
                .iter_mut()
                .find(|row| row.unit == CallerUnit::ExchangeGeneralExecution)
                .unwrap();
            let before = row.bytes.clone();
            let mut file = syntax(&row.bytes);
            let positions = file
                .items
                .iter()
                .enumerate()
                .filter_map(|(index, item)| (tokens(item) == tokens(&expected)).then_some(index))
                .collect::<Vec<_>>();
            assert_eq!(positions.len(), 1, "one exact fault import: {label}");
            let index = positions[0];
            drop(file.items.splice(index..=index, replacements));
            row.bytes = file.to_token_stream().to_string().into_bytes();
            row.sha256 = digest(&row.bytes);
            assert_ne!(row.bytes, before, "{label}");
            assert_ne!(row.sha256, digest(&before), "{label}");
            for attempts in [0, 1] {
                assert_eq!(
                    derive_caller_sources(context, &changed, attempts),
                    Err(Refusal::SourceShape(CallerUnit::ExchangeGeneralExecution)),
                    "changed fault binding, not a stale digest: {label}, attempts {attempts}"
                );
            }
        }
    }

    fn module_fault_import_controls(expected: &syn::Item) -> Vec<(&'static str, Vec<syn::Item>)> {
        vec![
            ("missing fault import", Vec::new()),
            (
                "unconditional fault import",
                vec![syn::parse_quote! {
                    use crate::test_support::general_faults;
                }],
            ),
            (
                "disabled fault import",
                vec![syn::parse_quote! {
                    #[cfg(any())]
                    use crate::test_support::general_faults;
                }],
            ),
            (
                "fault import missing feature gate",
                vec![syn::parse_quote! {
                    #[cfg(test)]
                    use crate::test_support::general_faults;
                }],
            ),
            (
                "redirected fault import",
                vec![syn::parse_quote! {
                    #[cfg(any(test, feature = "test-support"))]
                    use crate::test_support::privacy_fixture as general_faults;
                }],
            ),
            (
                "duplicate fault import",
                vec![expected.clone(), expected.clone()],
            ),
            (
                "local fault shadow",
                vec![
                    expected.clone(),
                    syn::parse_quote!(
                        mod general_faults {}
                    ),
                ],
            ),
            (
                "wildcard beside fault import",
                vec![
                    expected.clone(),
                    syn::parse_quote!(
                        use fake_caller_module::*;
                    ),
                ],
            ),
        ]
    }

    fn assert_rehashed_general_plan_guard(context: &ContextSources<'_>, rows: &[CallerSource]) {
        let file = syntax(context.exchange_run);
        let original: syn::Stmt = syn::parse_quote! {
            modules::admit_execution(ctx, plan)?;
        };
        let controls: [(&str, Option<syn::Stmt>); 4] = [
            ("deleted General plan guard", None),
            (
                "inverted General plan guard",
                Some(syn::parse_quote! {
                    if modules::admit_execution(ctx, plan).is_ok() {
                        return Err(AuctionError::Internal("module execution is unavailable".into(),));
                    }
                }),
            ),
            (
                "wrong General plan field",
                Some(syn::parse_quote! {
                    if plan.boot_envelope.is_some() {
                        return Err(AuctionError::Internal("module execution is unavailable".into(),));
                    }
                }),
            ),
            (
                "cfg-disabled General plan guard",
                Some(syn::parse_quote! {
                    #[cfg(any())]
                    modules::admit_execution(ctx, plan)?;
                }),
            ),
        ];
        for (label, replacement) in controls {
            let mut changed = file.clone();
            let mut block = function(&changed, "run_auction");
            let positions = block
                .stmts
                .iter()
                .enumerate()
                .filter_map(|(index, statement)| {
                    (tokens(statement) == tokens(&original)).then_some(index)
                })
                .collect::<Vec<_>>();
            assert_eq!(positions, [4_usize], "one ordered original guard: {label}");
            assert_eq!(tokens(&block.stmts.remove(4)), tokens(&original));
            if let Some(statement) = replacement {
                assert_ne!(tokens(&statement), tokens(&original), "{label}");
                block.stmts.insert(4, statement);
            }
            replace_function_body(&mut changed, "run_auction", &block);
            assert_rehashed_participation_refusal(
                context,
                rows,
                label,
                SourceRole::ExchangeRun,
                &changed,
            );
        }
    }

    fn assert_policy_module_composition(context: &ContextSources<'_>, rows: &[CallerSource]) {
        let replacements: [syn::Type; 3] = [
            syn::parse_quote!(SharedAppConfig<BidderSettings>),
            syn::parse_quote!(SharedAppConfig<BidderSettings, ()>),
            syn::parse_quote!(SharedAppConfig<BidderSettings, fake_settings::ModulePolicy>),
        ];
        for replacement in replacements {
            let mut changed = rows.to_vec();
            let row = changed
                .iter_mut()
                .find(|source| source.unit == CallerUnit::CoreConfigRoot)
                .unwrap();
            let mut file = syntax(&row.bytes);
            let mut checked = 0_usize;
            for item in &mut file.items {
                if let syn::Item::Type(alias) = item
                    && alias.ident == "AuctioneerAppConfig"
                {
                    assert_ne!(
                        alias.ty.to_token_stream().to_string(),
                        replacement.to_token_stream().to_string()
                    );
                    *alias.ty = replacement.clone();
                    checked = checked.checked_add(1).unwrap();
                }
            }
            assert_eq!(checked, 1);
            row.bytes = file.to_token_stream().to_string().into_bytes();
            row.sha256 = digest(&row.bytes);
            for attempts in [0, 1] {
                assert_eq!(
                    derive_caller_sources(context, &changed, attempts),
                    Err(Refusal::SourceShape(CallerUnit::CoreConfigRoot))
                );
            }
        }
    }

    fn assert_rehashed_participation_recipes(context: &ContextSources<'_>, rows: &[CallerSource]) {
        let run = syntax(context.exchange_run);
        let split = syntax(context.exchange_split);
        let mut controls = participation_lineage_controls(&run, &split);
        assert_eq!(controls.len(), 3);
        controls.extend(participation_cfg_controls(&split));
        assert_eq!(controls.len(), 9);
        for (label, role, file) in controls {
            assert_rehashed_participation_refusal(context, rows, label, role, &file);
        }
    }

    fn participation_lineage_controls(
        run: &syn::File,
        split: &syn::File,
    ) -> Vec<(&'static str, SourceRole, syn::File)> {
        let original = function(run, "run_auction");
        let capture: syn::Stmt = syn::parse_quote! {
            let grouped = capture_grouped_request(effective_request, participation)?;
        };
        let (capture_index, captured) = super::local(
            &original,
            existing(SourceRole::ExchangeRun, "run_auction"),
            "grouped",
        )
        .unwrap();
        assert_eq!(tokens(captured), tokens(&capture));
        let (live_index, _) = super::local(
            &original,
            existing(SourceRole::ExchangeRun, "run_auction"),
            "live",
        )
        .unwrap();
        assert!(live_index < capture_index);

        let mut stale = original.clone();
        stale.stmts[capture_index] = syn::parse_quote! {
            let grouped = capture_grouped_request(&stale_request, participation)?;
        };
        stale.stmts.insert(
            live_index,
            syn::parse_quote! {
                let stale_request = underlying.clone();
            },
        );
        let mut stale_source = run.clone();
        replace_function_body(&mut stale_source, "run_auction", &stale);

        let mut regrouped = original.clone();
        regrouped.stmts.insert(
            capture_index,
            syn::parse_quote! {
                let participation = discover_participation(underlying, aliases, ctx.bidders,
                    &plan.disabled_bidders, &plan.aliases.dropped_alias_names,)?;
            },
        );
        let mut regrouped_source = run.clone();
        replace_function_body(&mut regrouped_source, "run_auction", &regrouped);

        let mut replacement = function(split, "capture_grouped_request");
        let moved: syn::Stmt = syn::parse_quote! {
            let BidderParticipation { per_bidder_imps, disabled_bidder_warnings, } = participation;
        };
        assert_eq!(tokens(&replacement.stmts[2]), tokens(&moved));
        replacement.stmts.insert(
            3,
            syn::parse_quote! {
                let per_bidder_imps = BTreeMap::new();
            },
        );
        let mut replacement_source = split.clone();
        replace_function_body(
            &mut replacement_source,
            "capture_grouped_request",
            &replacement,
        );

        vec![
            ("stale root clone", SourceRole::ExchangeRun, stale_source),
            (
                "second participation discovery",
                SourceRole::ExchangeRun,
                regrouped_source,
            ),
            (
                "replacement captured map",
                SourceRole::ExchangeSplit,
                replacement_source,
            ),
        ]
    }

    fn participation_cfg_controls(split: &syn::File) -> Vec<(&'static str, SourceRole, syn::File)> {
        let mut controls = Vec::new();
        for name in [
            "group_by_bidder",
            "discover_participation",
            "capture_grouped_request",
        ] {
            let mut file = split.clone();
            let mut changed = 0_usize;
            for item in &mut file.items {
                if let syn::Item::Fn(function) = item
                    && function.sig.ident == name
                {
                    assert!(
                        !function
                            .attrs
                            .iter()
                            .any(|attribute| attribute.path().is_ident("cfg"))
                    );
                    function.attrs.push(syn::parse_quote!(#[cfg(any())]));
                    changed = changed.checked_add(1).expect("mutation count fits");
                }
            }
            assert_eq!(changed, 1_usize, "one cfg-disabled function: {name}");
            controls.push((name, SourceRole::ExchangeSplit, file));
        }
        for name in ["bidder_imps", "take_disabled_bidder_warnings"] {
            let mut file = split.clone();
            let mut changed = 0_usize;
            for item in &mut file.items {
                if let syn::Item::Impl(implementation) = item
                    && tokens(&implementation.self_ty) == "BidderParticipation"
                {
                    for member in &mut implementation.items {
                        if let syn::ImplItem::Fn(method) = member
                            && method.sig.ident == name
                        {
                            assert!(method.attrs.is_empty());
                            method.attrs.push(syn::parse_quote!(#[cfg(any())]));
                            changed = changed.checked_add(1).expect("mutation count fits");
                        }
                    }
                }
            }
            assert_eq!(
                changed, 1_usize,
                "one cfg-disabled participation method: {name}"
            );
            controls.push((name, SourceRole::ExchangeSplit, file));
        }
        let mut cfg_carrier = split.clone();
        let mut changed = 0_usize;
        for item in &mut cfg_carrier.items {
            if let syn::Item::Struct(structure) = item
                && structure.ident == "BidderParticipation"
            {
                assert!(
                    !structure
                        .attrs
                        .iter()
                        .any(|attribute| attribute.path().is_ident("cfg"))
                );
                structure.attrs.push(syn::parse_quote!(#[cfg(any())]));
                changed = changed.checked_add(1).expect("mutation count fits");
            }
        }
        assert_eq!(changed, 1_usize, "one original participation carrier");
        controls.push((
            "cfg-disabled carrier",
            SourceRole::ExchangeSplit,
            cfg_carrier,
        ));
        assert_eq!(controls.len(), 6);
        controls
    }

    fn assert_rehashed_participation_refusal(
        context: &ContextSources<'_>,
        rows: &[CallerSource],
        label: &str,
        role: SourceRole,
        file: &syn::File,
    ) {
        let bytes = file.to_token_stream().to_string().into_bytes();
        let original = syntax(source_bytes(context, rows, Owner::Context(role)))
            .to_token_stream()
            .to_string()
            .into_bytes();
        assert_ne!(bytes, original, "changed source: {label}");
        assert_ne!(
            digest(&bytes),
            digest(&original),
            "fresh source digest: {label}"
        );
        for derived in rehashed_participation_semantics(context, rows, label, role, file) {
            assert_eq!(
                derived,
                Err(Refusal::Context(ContextRefusal::SourceShape(role))),
                "semantic refusal: {label}",
            );
        }
    }

    fn assert_unmutated_rehashed_participation_sources(
        context: &ContextSources<'_>,
        rows: &[CallerSource],
    ) {
        let outcomes = [SourceRole::ExchangeRun, SourceRole::ExchangeSplit].map(|role| {
            let file = syntax(source_bytes(context, rows, Owner::Context(role)));
            (
                role,
                rehashed_participation_semantics(context, rows, "unmutated source", role, &file),
            )
        });
        for (role, case_outcomes) in outcomes {
            for derived in case_outcomes {
                assert_eq!(
                    derived,
                    Ok(expected()),
                    "unmutated semantic source: {role:?}"
                );
            }
        }
    }

    fn rehashed_participation_semantics(
        context: &ContextSources<'_>,
        rows: &[CallerSource],
        label: &str,
        role: SourceRole,
        file: &syn::File,
    ) -> [Result<CallerContract, Refusal>; 2] {
        let bytes = file.to_token_stream().to_string().into_bytes();
        let sha256 = digest(&bytes);
        let path = context_source_paths()
            .iter()
            .find(|row| row.0 == role)
            .unwrap()
            .1;
        let refused = || Refusal::Context(ContextRefusal::SourceShape(role));
        let (_, checked, checked_sha256) = SourceInputs::checked_record_data(
            [(
                role,
                (path, bytes.as_slice(), bytes.as_slice(), sha256.as_str()),
            )]
            .into_iter(),
            &role,
            Some(path),
            (refused(), refused(), refused(), refused()),
        )
        .unwrap();
        assert_eq!(checked, bytes, "rehash does not substitute bytes: {label}");
        assert_eq!(
            checked_sha256,
            digest(checked),
            "independent digest: {label}"
        );
        let changed_context = if role == SourceRole::ExchangeRun {
            ContextSources {
                exchange_run: checked,
                ..*context
            }
        } else {
            assert_eq!(role, SourceRole::ExchangeSplit);
            ContextSources {
                exchange_split: checked,
                ..*context
            }
        };
        let borrowed = borrowed_sources(rows);
        [0, 1].map(|attempts| {
            assert_eq!(
                derive_caller_sources(context, rows, attempts),
                Ok(expected()),
                "before: {label}"
            );
            assert_eq!(
                derive_caller_sources(&changed_context, rows, attempts),
                Err(refused()),
                "rehash: {label}"
            );
            // Independently rehashed source also reaches the exact semantic
            // selectors below the frozen-byte gate; identity alone is no proof.
            let parsed = super::ParsedSources::new(&changed_context, &borrowed).unwrap();
            let derived = super::bidder_identity_bindings(&parsed)
                .and_then(|()| super::match_rules(&parsed))
                .and_then(|matched| super::derive_matched_caller(&parsed, &matched));
            assert_eq!(
                derive_caller_sources(context, rows, attempts),
                Ok(expected()),
                "restored: {label}"
            );
            derived
        })
    }

    // Selector DATA only: these ASTs cannot establish a caller/source binding.
    fn assert_impl_kind_selection() {
        let expected: syn::ItemImpl = syn::parse_quote! {
            impl FakeMethodOwner {
                fn selected(&self) -> u64 {}
            }
        };
        let rule = method_rule(
            caller(CallerUnit::CoreServices, "FakeMethodOwner::selected"),
            expected.clone(),
        );
        let actual: syn::File = syn::parse_quote! {
            impl FakeMethodOwner {
                fn selected(&self) -> u64 { 7 }
            }
            impl FakeUnrelatedTrait for FakeMethodOwner {
                fn selected(&self) -> u64 { 19 }
            }
        };
        assert_eq!(actual.items.len(), 2);
        let selected: syn::Block = syn::parse_quote!({ 7 });
        assert_eq!(
            match_method(&actual, &rule, &expected)
                .map(|(_, block)| block.to_token_stream().to_string()),
            Ok(selected.to_token_stream().to_string())
        );
        let mut duplicate = actual.clone();
        let syn::Item::Impl(inherent) = actual.items.first().unwrap() else {
            panic!("inherent selector before-state");
        };
        assert!(inherent.trait_.is_none());
        duplicate.items.push(syn::Item::Impl(inherent.clone()));
        assert_eq!(
            match_method(&duplicate, &rule, &expected).map(|_| ()),
            Err(Refusal::SourceShape(CallerUnit::CoreServices))
        );
        let mut wrong_trait = actual.clone();
        assert!(matches!(
            wrong_trait.items.first(),
            Some(syn::Item::Impl(implementation)) if implementation.trait_.is_none()
        ));
        *wrong_trait.items.first_mut().unwrap() = syn::parse_quote! {
            impl FakeRedirectedTrait for FakeMethodOwner {
                fn selected(&self) -> u64 { 7 }
            }
        };
        assert_eq!(
            match_method(&wrong_trait, &rule, &expected).map(|_| ()),
            Err(Refusal::SourceShape(CallerUnit::CoreServices))
        );
    }

    // Literal receipt DATA exercises only the join's correspondence guards.
    fn assert_consumed_receipt_controls() {
        let native = "crates/auctioneer-provider/src/schema/native.rs";
        let formats = "crates/auctioneer-provider/src/schema/staging.rs";
        let generator = "crates/auctioneer-config/src/schema_staging_build.rs";
        let manifest = json!({"identity":{"inputs":[
            {"id":formats,"kind":"FormatHelperSource","sha256":"format-sha"},
            {"id":generator,"kind":"GeneratorSource","sha256":"generator-sha"}
        ]}});
        let binding = json!({"runtime":{
            "native":{"path":native,"sha256":"native-sha"},
            "staging":{"path":formats,"sha256":"format-sha"}
        }});
        let refused = Err(Refusal::Context(super::super::Refusal::BindingMismatch));
        for (role, path, sha256, runtime_receipt, input_row) in [
            (
                SourceRole::Native,
                native,
                "native-sha",
                Some("native"),
                None,
            ),
            (
                SourceRole::Formats,
                formats,
                "format-sha",
                Some("staging"),
                Some(0),
            ),
            (
                SourceRole::DispatchGenerator,
                generator,
                "generator-sha",
                None,
                Some(1),
            ),
        ] {
            let check = |manifest_data: &Value, binding_data: &Value| {
                check_context_receipt(role, path, sha256, manifest_data, binding_data)
            };
            assert_eq!(check(&manifest, &binding), Ok(()));
            if let Some(runtime) = runtime_receipt {
                let mut missing = binding.clone();
                assert!(
                    missing["runtime"]
                        .as_object_mut()
                        .unwrap()
                        .remove(runtime)
                        .is_some()
                );
                assert_eq!(check(&manifest, &missing), refused);
                for field in ["path", "sha256"] {
                    let mut changed = binding.clone();
                    assert_ne!(changed["runtime"][runtime][field], json!("native.rs"));
                    changed["runtime"][runtime][field] = json!("native.rs");
                    assert_eq!(check(&manifest, &changed), refused);
                }
            }
            if let Some(index) = input_row {
                assert_eq!(check(&Value::Null, &binding), refused);
                let mut missing = manifest.clone();
                let removed = missing["identity"]["inputs"]
                    .as_array_mut()
                    .unwrap()
                    .remove(index);
                assert_eq!(removed, manifest["identity"]["inputs"][index]);
                assert_eq!(check(&missing, &binding), refused);
                let mut duplicate = manifest.clone();
                duplicate["identity"]["inputs"]
                    .as_array_mut()
                    .unwrap()
                    .push(manifest["identity"]["inputs"][index].clone());
                assert_eq!(check(&duplicate, &binding), refused);
                for field in ["id", "kind", "sha256"] {
                    let mut changed = manifest.clone();
                    assert_ne!(changed["identity"]["inputs"][index][field], json!("wrong"));
                    changed["identity"]["inputs"][index][field] = json!("wrong");
                    assert_eq!(check(&changed, &binding), refused);
                }
            }
        }
    }

    #[test]
    fn missing_and_rehashed_caller_sources_refuse_at_zero_attempts() {
        let context = context();
        let rows = sources();
        before(&context, &rows);
        assert_eq!(derive_caller_sources(&context, &rows, 1), Ok(expected()));
        assert_unmutated_rehashed_participation_sources(&context, &rows);
        assert_missing_caller_sources(&context, &rows);
        assert_rehashed_caller_constants(&context, &rows);
        assert_rehashed_bidder_clamp(&context, &rows);
        assert_changed_effective_floor(&context, &rows);
        assert_rehashed_import_redirects(&context, &rows);
        assert_rehashed_module_execution_guard(&context, &rows);
        assert_rehashed_module_fault_imports(&context, &rows);
        assert_rehashed_general_plan_guard(&context, &rows);
        assert_rehashed_participation_recipes(&context, &rows);
        assert_policy_module_composition(&context, &rows);
        assert_context_preflight_imports(&context, &rows);
        assert_impl_kind_selection();
        assert_consumed_receipt_controls();
        assert_original_caller_calls(&context, &rows);
    }

    fn assert_original_caller_calls(context: &ContextSources<'_>, rows: &[CallerSource]) {
        use std::collections::BTreeSet;
        let borrowed = rows
            .iter()
            .map(|row| BorrowedCallerSource {
                unit: row.unit,
                path: row.path,
                bytes: &row.bytes,
                sha256: &row.sha256,
            })
            .collect::<Vec<_>>();
        let inspected = super::inspect_caller_sources(context, &borrowed, 0).unwrap();
        assert_eq!(inspected.contract, Ok(expected()));
        let expected_functions = expected_source_chain()
            .iter()
            .map(|anchor| format!("{:?}::{}", anchor.owner, anchor.item))
            .collect::<BTreeSet<_>>();
        assert_eq!(
            inspected.functions.keys().cloned().collect::<BTreeSet<_>>(),
            expected_functions,
            "caller calls require every selected source function"
        );
        let run = &inspected.functions["Context(ExchangeRun)::run_auction"];
        assert!(
            run.iter()
                .any(|call| call.callee == "fold_prefanout_bookkeeping")
        );
        assert!(
            inspected.functions["Context(ExchangeRun)::fold_prefanout_bookkeeping"]
                .iter()
                .any(|call| call.callee == "entry")
        );
        assert!(run.iter().any(|call| call.callee == "clone"));
        assert!(
            run.windows(2)
                .all(|pair| { matches!(pair, [first, second] if first.ordinal < second.ordinal) })
        );
        assert_late_caller_refusal_retains_calls(context, rows);
    }

    fn assert_late_caller_refusal_retains_calls(
        context: &ContextSources<'_>,
        rows: &[CallerSource],
    ) {
        let mut changed = rows.to_vec();
        let changed_source = changed
            .iter_mut()
            .find(|row| row.unit == CallerUnit::CorePrepare)
            .unwrap();
        let mut file = syntax(&changed_source.bytes);
        let mut functions = file.items.iter_mut().filter_map(|item| {
            if let syn::Item::Fn(function) = item
                && function.sig.ident == "prepare_auction"
            {
                Some(function)
            } else {
                None
            }
        });
        let function = functions.next().unwrap();
        assert!(functions.next().is_none());
        let original = function.block.clone();
        *function.block = syn::parse_quote!({
            fake_census_before();
            let fake_result = #original;
            fake_census_after();
            fake_result
        });
        changed_source.bytes = file.to_token_stream().to_string().into_bytes();
        changed_source.sha256 = digest(&changed_source.bytes);
        let borrowed = changed
            .iter()
            .map(|row| BorrowedCallerSource {
                unit: row.unit,
                path: row.path,
                bytes: &row.bytes,
                sha256: &row.sha256,
            })
            .collect::<Vec<_>>();
        let inspected = super::inspect_caller_sources(context, &borrowed, 0).unwrap();
        assert_eq!(
            inspected.contract,
            Err(Refusal::SourceShape(CallerUnit::CorePrepare))
        );
        let calls = &inspected.functions["Caller(CorePrepare)::prepare_auction"];
        let markers = calls
            .iter()
            .filter(|call| call.callee.starts_with("fake_census_"))
            .map(|call| call.callee.as_str())
            .collect::<Vec<_>>();
        assert_eq!(markers, ["fake_census_before", "fake_census_after"]);
        assert!(calls.last().unwrap().ordinal > calls.first().unwrap().ordinal);
    }
    fn assert_imp_preservation_support(context: &ContextSources<'_>, rows: &[CallerSource]) {
        use super::imp_preservation::ImpRemoval;
        let inspected = super::inspect_caller_sources(context, &borrowed_sources(rows), 0).unwrap();
        let admission = inspected.admission_stack_source().unwrap();
        assert_eq!(admission.unexpanded_imp_mutations.len(), 2);
        let receipt = inspected.imp_preservation_source(&admission).unwrap();
        assert_eq!(receipt.matches_admission(&admission), Ok(()));
        assert_eq!(
            receipt.impressions_upper(),
            &expected().original_impressions_upper
        );
        assert_eq!(receipt.imp_nodes_upper(), &expected().scoped_nodes_upper);
        assert_imp_preservation_source_roster(&receipt);
        assert_eq!(receipt.child_signatures().len(), 3);
        assert_eq!(
            receipt
                .child_signatures()
                .iter()
                .map(|(source, _)| *source)
                .collect::<Vec<_>>(),
            [
                super::caller_anchor(CallerUnit::ScrubFields, "user"),
                super::caller_anchor(CallerUnit::ScrubFields, "device"),
                super::context_anchor(SourceRole::ExchangeRun, "bind_bidder_configuration"),
            ]
        );
        assert_eq!(receipt.identities().len(), 5);
        assert_eq!(
            receipt.covered_scrub_calls(),
            admission.unexpanded_imp_mutations.as_slice()
        );
        assert_eq!(
            receipt
                .removals()
                .iter()
                .map(|site| site.rule)
                .collect::<Vec<_>>(),
            [
                ImpRemoval::OptionalStringTake,
                ImpRemoval::MapTidRemove,
                ImpRemoval::MalformedShadowExtRemove
            ]
        );
        assert_eq!(
            receipt
                .removals()
                .iter()
                .map(|site| site.source.source())
                .collect::<Vec<_>>(),
            [
                super::caller_anchor(CallerUnit::ScrubFields, "tid_option"),
                super::caller_anchor(CallerUnit::ScrubFields, "tid_map"),
                super::caller_anchor(CallerUnit::ScrubFields, "Imp::clear_canonical_tid"),
            ]
        );
        assert_eq!(
            receipt.requested_identity().expression(),
            "decisions . get (& pbr . bidder)"
        );
        assert_eq!(
            receipt.before_scrub().expression(),
            "scope_limits . ensure (& pbr . request)"
        );
        assert_eq!(receipt.handoffs().len(), 3);
        assert_eq!(receipt.preflight_boundaries().len(), 2);
        assert_eq!(receipt.read_only_preflights().len(), 2);
        assert_eq!(receipt.namespace().len(), 10);
        let inputs = inspected.storage_coverage_inputs().unwrap();
        assert_eq!(inputs.imp_preservation(), &receipt);
        assert_imp_admission_correspondence(&receipt, &inspected, &admission);
    }

    fn assert_imp_preservation_source_roster(receipt: &super::CallerImpPreservation) {
        assert_eq!(receipt.sources().len(), 10);
        assert_eq!(
            receipt
                .sources()
                .iter()
                .map(|source| source.source)
                .collect::<Vec<_>>(),
            [
                super::caller_anchor(CallerUnit::PrivacyProjection, "apply_legacy_projection"),
                super::caller_anchor(CallerUnit::ScrubClassified, "apply_classified"),
                super::caller_anchor(CallerUnit::ScrubClassified, "apply_classified_with_limits"),
                super::caller_anchor(CallerUnit::ScrubClassified, "scope"),
                super::caller_anchor(CallerUnit::ScrubClassified, "mutate"),
                super::caller_anchor(CallerUnit::ScrubFields, "tid_option"),
                super::caller_anchor(CallerUnit::ScrubFields, "tid_map"),
                super::caller_anchor(CallerUnit::ScrubFields, "tid"),
                super::caller_anchor(CallerUnit::ScrubFields, "Source::clear_canonical_tid"),
                super::caller_anchor(CallerUnit::ScrubFields, "Imp::clear_canonical_tid"),
            ]
        );
    }

    fn assert_imp_admission_correspondence(
        receipt: &super::CallerImpPreservation,
        inspected: &super::CallerInspection,
        admission: &super::CallerAdmissionSource,
    ) {
        let mut changed = admission.clone();
        changed.unexpanded_imp_mutations.clear();
        assert_eq!(
            receipt.matches_admission(&changed),
            Err(super::CallerStorageRefusal::PopulationSource)
        );
        assert_eq!(
            inspected.imp_preservation_source(&changed).err(),
            Some(super::CallerStorageRefusal::PopulationSource)
        );
        let mut drifted = admission.clone();
        drifted.imp_mutation_calls[0]
            .arguments
            .push("other".to_owned());
        assert_ne!(&drifted, admission);
        assert_eq!(
            receipt.matches_admission(&drifted),
            Err(super::CallerStorageRefusal::PopulationSource)
        );
        let mut wrong_key = admission.clone();
        wrong_key.key.ident = syn::Ident::new("OtherRequestedKey", proc_macro2::Span::call_site());
        assert_eq!(
            receipt.matches_admission(&wrong_key),
            Err(super::CallerStorageRefusal::PopulationSource)
        );
    }
    fn assert_imp_preservation_drifts(context: &ContextSources<'_>, rows: &[CallerSource]) {
        let mutations: [(CallerUnit, &str, syn::Stmt, &str); 4] = [
            (
                CallerUnit::PrivacyProjection,
                "apply_legacy_projection",
                syn::parse_quote!(request.imp.push(Default::default());),
                "append impression",
            ),
            (
                CallerUnit::ScrubFields,
                "tid",
                syn::parse_quote! {
                    for imp in &mut req.imp { imp.other.insert("added".to_owned(), Value::Bool(true)); }
                },
                "add impression field",
            ),
            (
                CallerUnit::ScrubClassified,
                "mutate",
                syn::parse_quote!(req.imp.clear();),
                "wrong mutation target",
            ),
            (
                CallerUnit::ScrubFields,
                "Imp::clear_canonical_tid",
                syn::parse_quote!(other.insert("added".to_owned(), Value::Bool(true));),
                "grow impression in canonical clear",
            ),
        ];
        for (unit, name, statement, label) in mutations {
            let mut changed = rows.to_vec();
            let row = changed.iter_mut().find(|row| row.unit == unit).unwrap();
            let mut file = syntax(&row.bytes);
            let original = function(&file, name);
            let mut replacement = original.clone();
            let tail = replacement.stmts.pop().unwrap();
            replacement.stmts.push(statement);
            replacement.stmts.push(tail);
            assert_ne!(tokens(&original), tokens(&replacement), "{label}");
            replace_function_body(&mut file, name, &replacement);
            row.bytes = file.to_token_stream().to_string().into_bytes();
            row.sha256 = digest(&row.bytes);
            for attempts in [0, 1] {
                let inspected =
                    super::inspect_caller_sources(context, &borrowed_sources(&changed), attempts)
                        .unwrap();
                let admission = inspected.admission_stack_source().unwrap();
                assert_eq!(
                    super::imp_preservation::project(
                        &inspected.ast,
                        inspected.contract.as_ref().unwrap(),
                        &admission
                    )
                    .err(),
                    Some(Refusal::SourceShape(unit)),
                    "{label}"
                );
                assert_eq!(
                    inspected.storage_coverage_inputs().err(),
                    Some(super::CallerStorageRefusal::PopulationSource),
                    "{label}"
                );
            }
        }
        assert_canonical_tid_delegation_drifts(context, rows);
        assert_missing_imp_support(context, rows);
    }

    fn assert_canonical_tid_delegation_drifts(context: &ContextSources<'_>, rows: &[CallerSource]) {
        let calls: [syn::Stmt; 2] = [
            syn::parse_quote!(source.clear_canonical_tid(audit);),
            syn::parse_quote!(imp.clear_canonical_tid(audit);),
        ];
        for (index, call) in calls.iter().enumerate() {
            for attempts in [0, 1] {
                let mut inspected =
                    super::inspect_caller_sources(context, &borrowed_sources(rows), attempts)
                        .unwrap();
                let admission = inspected.admission_stack_source().unwrap();
                assert_eq!(
                    inspected.imp_preservation_source(&admission).map(|_| ()),
                    Ok(())
                );
                // Mutate only the admitted AST: digest refusal cannot mask a
                // missing same-owner clear delegation.
                let (_, file) = inspected
                    .ast
                    .sources
                    .files
                    .iter_mut()
                    .find(|(owner, _)| *owner == Owner::Caller(CallerUnit::ScrubFields))
                    .unwrap();
                let original = function(file, "tid");
                let mut replacement = original.clone();
                let body = match &mut replacement.stmts[index] {
                    syn::Stmt::Expr(syn::Expr::If(branch), _) if index == 0 => {
                        &mut branch.then_branch
                    }
                    syn::Stmt::Expr(syn::Expr::ForLoop(loop_), _) if index == 1 => &mut loop_.body,
                    syn::Stmt::Local(_)
                    | syn::Stmt::Item(_)
                    | syn::Stmt::Expr(..)
                    | syn::Stmt::Macro(_) => {
                        panic!("canonical source branch or impression loop")
                    }
                };
                assert_eq!(body.stmts.len(), 1);
                assert_eq!(tokens(&body.stmts[0]), tokens(call));
                body.stmts.clear();
                assert_ne!(tokens(&replacement), tokens(&original));
                replace_function_body(file, "tid", &replacement);
                assert_eq!(
                    super::imp_preservation::project(
                        &inspected.ast,
                        inspected.contract.as_ref().unwrap(),
                        &admission
                    )
                    .err(),
                    Some(Refusal::SourceShape(CallerUnit::ScrubFields))
                );
                assert_eq!(
                    inspected.imp_preservation_source(&admission).err(),
                    Some(super::CallerStorageRefusal::PopulationSource)
                );
                assert_eq!(
                    inspected.storage_coverage_inputs().err(),
                    Some(super::CallerStorageRefusal::PopulationSource)
                );
            }
        }
    }

    fn assert_missing_imp_support(context: &ContextSources<'_>, rows: &[CallerSource]) {
        for unit in [
            CallerUnit::PrivacyProjection,
            CallerUnit::ScrubClassified,
            CallerUnit::ScrubFields,
            CallerUnit::ScrubRoot,
            CallerUnit::ScrubLimits,
        ] {
            let mut missing = rows.to_vec();
            let index = missing.iter().position(|row| row.unit == unit).unwrap();
            assert_eq!(missing.remove(index).unit, unit);
            for attempts in [0, 1] {
                assert_eq!(
                    super::inspect_caller_sources(context, &borrowed_sources(&missing), attempts)
                        .err(),
                    Some(Refusal::MissingSource(unit))
                );
            }
        }
    }

    fn assert_imp_support_identity_receipts() {
        let rows = sources();
        for unit in [
            CallerUnit::PrivacyProjection,
            CallerUnit::ScrubClassified,
            CallerUnit::ScrubFields,
            CallerUnit::ScrubRoot,
            CallerUnit::ScrubLimits,
        ] {
            let source = rows.iter().find(|row| row.unit == unit).unwrap();
            let manifest = json!({"identity":{"inputs":[{
                "id":source.path,"kind":"ModelSource","sha256":source.sha256
            }]}});
            assert_eq!(
                super::check_imp_support_identity(unit, source.path, &source.sha256, &manifest),
                Ok(())
            );
            for (field, value) in [
                ("id", json!(format!("./{}", source.path))),
                ("kind", json!("GeneratorSource")),
                ("sha256", json!("other")),
            ] {
                let mut changed = manifest.clone();
                changed["identity"]["inputs"][0][field] = value;
                assert_ne!(changed, manifest);
                assert_eq!(
                    super::check_imp_support_identity(unit, source.path, &source.sha256, &changed),
                    Err(Refusal::SourceShape(unit))
                );
            }
            let mut missing = manifest;
            missing["identity"]["inputs"]
                .as_array_mut()
                .unwrap()
                .clear();
            assert_eq!(
                super::check_imp_support_identity(unit, source.path, &source.sha256, &missing),
                Err(Refusal::SourceShape(unit))
            );
        }
    }

    fn assert_imp_support_namespace_and_signature_drifts(
        context: &ContextSources<'_>,
        rows: &[CallerSource],
    ) {
        use syn::token::Mut;

        type HeaderEdit = fn(&mut syn::Signature);
        let header_edits: [HeaderEdit; 3] = [
            |signature| {
                let syn::FnArg::Typed(argument) = &mut signature.inputs[0] else {
                    panic!("typed borrowed request");
                };
                let syn::Type::Reference(reference) = argument.ty.as_mut() else {
                    panic!("shared request");
                };
                assert!(reference.mutability.is_none());
                reference.mutability = Some(Mut::default());
            },
            |signature| {
                assert!(signature.generics.params.is_empty());
                signature.generics.params.push(syn::parse_quote!(T));
            },
            |signature| {
                let syn::FnArg::Typed(argument) = &mut signature.inputs[0] else {
                    panic!("typed request");
                };
                *argument.ty = syn::parse_quote!(&OtherCarrier);
            },
        ];
        for name in ["request", "request_with_limits"] {
            for edit in header_edits {
                let mut changed = rows.to_vec();
                let row = changed
                    .iter_mut()
                    .find(|row| row.unit == CallerUnit::ScrubLimits)
                    .unwrap();
                let mut file = syntax(&row.bytes);
                let mut touched = 0_usize;
                for item in &mut file.items {
                    if let syn::Item::Fn(function) = item
                        && function.sig.ident == name
                    {
                        edit(&mut function.sig);
                        touched = touched.checked_add(1).unwrap();
                    }
                }
                assert_eq!(touched, 1);
                row.bytes = file.to_token_stream().to_string().into_bytes();
                row.sha256 = digest(&row.bytes);
                assert_imp_support_refusal(context, &changed);
            }
        }
        assert_imp_support_namespace_drifts(context, rows);
        assert_bidder_configuration_read_only(context, rows);
    }

    fn assert_bidder_configuration_read_only(context: &ContextSources<'_>, rows: &[CallerSource]) {
        use syn::token::Mut;
        for attempts in [0, 1] {
            let mut inspected =
                super::inspect_caller_sources(context, &borrowed_sources(rows), attempts).unwrap();
            let admission = inspected.admission_stack_source().unwrap();
            assert_eq!(
                super::imp_preservation::project(
                    &inspected.ast,
                    inspected.contract.as_ref().unwrap(),
                    &admission
                )
                .map(|_| ()),
                Ok(())
            );
            assert_eq!(
                inspected.imp_preservation_source(&admission).map(|_| ()),
                Ok(())
            );
            // Pristine bytes have passed the source gate. Mutate only the
            // retained AST so that digest refusal cannot mask this binding.
            let (_, file) = inspected
                .ast
                .sources
                .files
                .iter_mut()
                .find(|(owner, _)| *owner == Owner::Context(SourceRole::ExchangeRun))
                .unwrap();
            let mut touched = 0_usize;
            for item in &mut file.items {
                if let syn::Item::Fn(function) = item
                    && function.sig.ident == "bind_bidder_configuration"
                {
                    let original = tokens(&function.sig);
                    let syn::FnArg::Typed(argument) = &mut function.sig.inputs[1] else {
                        panic!("typed per-bidder request");
                    };
                    assert_eq!(tokens(&argument.pat), "pbr");
                    let syn::Type::Reference(reference) = argument.ty.as_mut() else {
                        panic!("shared per-bidder request");
                    };
                    assert_eq!(tokens(&reference.elem), "PerBidderRequest");
                    assert!(reference.mutability.is_none());
                    reference.mutability = Some(Mut::default());
                    assert_ne!(tokens(&function.sig), original);
                    touched = touched.checked_add(1).unwrap();
                }
            }
            assert_eq!(touched, 1);
            assert_eq!(
                super::imp_preservation::project(
                    &inspected.ast,
                    inspected.contract.as_ref().unwrap(),
                    &admission
                )
                .err(),
                Some(Refusal::Context(super::super::Refusal::SourceShape(
                    SourceRole::ExchangeRun
                ))),
                "mutable bidder-configuration request must refuse impression preservation"
            );
            assert_eq!(
                inspected.imp_preservation_source(&admission).err(),
                Some(super::CallerStorageRefusal::PopulationSource)
            );
        }
    }

    fn assert_context_preflight_imports(context: &ContextSources<'_>, rows: &[CallerSource]) {
        let pristine = super::inspect_caller_sources(context, &borrowed_sources(rows), 0).unwrap();
        assert_eq!(
            super::checked_work_context_types(&pristine.ast.sources),
            Ok(())
        );
        let expected: syn::ItemUse = syn::parse_quote! {
            use auctioneer_runtime::json_preflight::{MAX_CONSTRUCTION_DEPTH, preflight};
        };
        let redirects: [(&str, syn::ItemUse); 2] = [
            (
                "preflight",
                syn::parse_quote! {
                    use auctioneer_runtime::json_preflight::{MAX_CONSTRUCTION_DEPTH, fake_preflight as preflight};
                },
            ),
            (
                "MAX_CONSTRUCTION_DEPTH",
                syn::parse_quote! {
                    use auctioneer_runtime::json_preflight::{fake_depth as MAX_CONSTRUCTION_DEPTH, preflight};
                },
            ),
        ];
        for (name, replacement) in redirects {
            let mut changed = rows.to_vec();
            let row = changed
                .iter_mut()
                .find(|row| row.unit == CallerUnit::ExchangeContext)
                .unwrap();
            let mut file = syntax(&row.bytes);
            let original_ensure = function(&file, "RequestConstructionLimits::ensure");
            let mut touched = 0_usize;
            for item in &mut file.items {
                if let syn::Item::Use(import) = item
                    && tokens(import) == tokens(&expected)
                {
                    *import = replacement.clone();
                    touched = touched.checked_add(1).unwrap();
                }
            }
            assert_eq!(touched, 1, "{name}");
            assert_eq!(
                tokens(&function(&file, "RequestConstructionLimits::ensure")),
                tokens(&original_ensure)
            );
            let original = row.bytes.clone();
            row.bytes = file.to_token_stream().to_string().into_bytes();
            row.sha256 = digest(&row.bytes);
            assert_ne!(row.bytes, original);
            for attempts in [0, 1] {
                let inspected =
                    super::inspect_caller_sources(context, &borrowed_sources(&changed), attempts)
                        .unwrap();
                assert_eq!(
                    super::checked_work_context_types(&inspected.ast.sources),
                    Err(super::CallerStorageRefusal::OwnershipSite),
                    "redirected context node-cap binding {name} must refuse"
                );
                assert_eq!(
                    inspected
                        .checked_work_body(super::context_anchor(
                            SourceRole::ExchangeSchema,
                            "admit"
                        ))
                        .map(|_| ()),
                    Err(super::CallerStorageRefusal::OwnershipSite),
                    "{name}"
                );
            }
        }
    }

    fn assert_imp_support_namespace_drifts(context: &ContextSources<'_>, rows: &[CallerSource]) {
        for redirect in [false, true] {
            let mut changed = rows.to_vec();
            let row = changed
                .iter_mut()
                .find(|row| row.unit == CallerUnit::ScrubRoot)
                .unwrap();
            let mut file = syntax(&row.bytes);
            let mut touched = 0_usize;
            for item in &mut file.items {
                if redirect && let syn::Item::Use(import) = item {
                    let mut leaves = Vec::new();
                    super::import_leaves(&import.tree, "", &mut leaves);
                    if leaves.iter().any(|leaf| leaf.0 == "apply_classified") {
                        *import = syn::parse_quote!(
                            pub use other::apply_classified;
                        );
                        touched = touched.checked_add(1).unwrap();
                    }
                }
                if !redirect
                    && let syn::Item::Mod(module) = item
                    && module.ident == "fields"
                {
                    assert!(module.attrs.is_empty());
                    module
                        .attrs
                        .push(syn::parse_quote!(#[cfg(feature = "unreviewed")]));
                    touched = touched.checked_add(1).unwrap();
                }
            }
            assert_eq!(touched, 1);
            row.bytes = file.to_token_stream().to_string().into_bytes();
            row.sha256 = digest(&row.bytes);
            assert_imp_support_refusal(context, &changed);
        }
    }

    #[test]
    fn imp_preservation_device_header_keeps_exact_source_attributes() {
        let context = context();
        let rows = sources();
        let inspected =
            super::inspect_caller_sources(&context, &borrowed_sources(&rows), 0).unwrap();
        let admission = inspected.admission_stack_source().unwrap();
        assert_eq!(
            inspected.imp_preservation_source(&admission).map(|_| ()),
            Ok(())
        );
        for conditional in [false, true] {
            let mut changed = rows.clone();
            let row = changed
                .iter_mut()
                .find(|row| row.unit == CallerUnit::ScrubFields)
                .unwrap();
            let mut parsed = syntax(&row.bytes);
            let adapter = parsed
                .items
                .iter_mut()
                .find_map(|item| {
                    if let syn::Item::Fn(function) = item
                        && function.sig.ident == "device"
                    {
                        Some(function)
                    } else {
                        None
                    }
                })
                .unwrap();
            assert_eq!(adapter.attrs.len(), 1);
            assert!(
                adapter
                    .attrs
                    .iter()
                    .all(|attribute| attribute.path().is_ident("expect"))
            );
            let original = tokens(adapter);
            if conditional {
                adapter
                    .attrs
                    .push(syn::parse_quote!(#[cfg(feature = "unreviewed")]));
            } else {
                adapter.attrs.clear();
            }
            assert_ne!(tokens(adapter), original);
            row.bytes = parsed.to_token_stream().to_string().into_bytes();
            row.sha256 = digest(&row.bytes);
            assert_imp_support_refusal(&context, &changed);
        }
    }

    #[test]
    fn imp_preservation_handoff_keeps_original_call_punctuation() {
        let context = context();
        let rows = sources();
        let inspected =
            super::inspect_caller_sources(&context, &borrowed_sources(&rows), 0).unwrap();
        let admission = inspected.admission_stack_source().unwrap();
        let receipt = inspected.imp_preservation_source(&admission).unwrap();
        let source = super::context_anchor(SourceRole::ExchangeRun, "scrub_bidder_requests");
        let call = admission
            .unexpanded_imp_mutations
            .iter()
            .find(|call| call.callee == "apply_classified_with_limits")
            .unwrap();
        let original: syn::Expr = syn::parse_quote!(apply_classified_with_limits(
            &mut pbr.request,
            disclosure,
            keep_bits,
            audit,
            scope_limits.max_nodes,
            MAX_CONSTRUCTION_DEPTH,
        ));
        let missing_comma: syn::Expr = syn::parse_quote!(apply_classified_with_limits(
            &mut pbr.request,
            disclosure,
            keep_bits,
            audit,
            scope_limits.max_nodes,
            MAX_CONSTRUCTION_DEPTH
        ));
        assert_eq!(call.expression, tokens(&original));
        assert_ne!(call.expression, tokens(&missing_comma));
        let expressions =
            super::CallerStackExpressions::new(source, inspected.checked_body(source).unwrap());
        assert_eq!(
            expressions.site(&missing_comma).err(),
            Some(CallerStackRefusal::NotDerived)
        );
        assert!(
            receipt
                .handoffs()
                .iter()
                .any(|site| site.source() == source && site.expression() == call.expression)
        );
    }

    const MODULE_TIMING_SOURCE: &[u8] =
        include_bytes!("../../../../../auctioneer-exchange/src/module_timing.rs");
    const MODULE_RUN_SOURCE: &[u8] =
        include_bytes!("../../../../../auctioneer-exchange/src/run/modules.rs");
    const MODULE_IMP_SOURCES: [&[u8]; 5] = [
        EXCHANGE_SPLIT,
        MODULE_RUN_SOURCE,
        include_bytes!("../../../../../auctioneer-exchange/src/general/execution.rs"),
        include_bytes!("../../../../../auctioneer-exchange/src/general/blocking.rs"),
        include_bytes!("../../../../../auctioneer-exchange/src/enrichment/contextual.rs"),
    ];

    struct ModuleExpressionControl {
        original: syn::Expr,
        replacement: syn::Expr,
        hits: usize,
    }

    impl VisitMut for ModuleExpressionControl {
        fn visit_expr_mut(&mut self, i: &mut syn::Expr) {
            if tokens(i) == tokens(&self.original) {
                i.clone_from(&self.replacement);
                self.hits = self.hits.checked_add(1).unwrap();
            } else {
                visit_mut::visit_expr_mut(self, i);
            }
        }
    }

    fn replace_module_body(file: &mut syn::File, name: &str, replacement: &syn::Block) {
        let mut hits = 0_usize;
        for item in &mut file.items {
            if let syn::Item::Fn(definition) = item
                && definition.sig.ident == name
            {
                definition.block.as_mut().clone_from(replacement);
                hits = hits.checked_add(1).unwrap();
            }
            if let Some((owner, method)) = name.split_once("::")
                && let syn::Item::Impl(implementation) = item
                && let syn::Type::Path(ty) = implementation.self_ty.as_ref()
                && ty.qself.is_none()
                && ty
                    .path
                    .segments
                    .last()
                    .is_some_and(|segment| segment.ident == owner)
            {
                for member in &mut implementation.items {
                    if let syn::ImplItem::Fn(definition) = member
                        && definition.sig.ident == method
                    {
                        definition.block.clone_from(replacement);
                        hits = hits.checked_add(1).unwrap();
                    }
                }
            }
        }
        assert_eq!(hits, 1, "one original module fixture function: {name}");
    }

    fn module_expression_control(
        file: &syn::File,
        name: &str,
        original: syn::Expr,
        replacement: syn::Expr,
    ) -> syn::File {
        assert_ne!(tokens(&original), tokens(&replacement));
        let before = tokens(file).into_bytes();
        let mut block = function(file, name);
        let mut control = ModuleExpressionControl {
            original,
            replacement,
            hits: 0,
        };
        control.visit_block_mut(&mut block);
        assert_eq!(control.hits, 1, "one original expression in {name}");
        let mut changed = file.clone();
        replace_module_body(&mut changed, name, &block);
        let changed_bytes = tokens(&changed).into_bytes();
        assert_ne!(before, changed_bytes);
        assert_ne!(digest(&before), digest(&changed_bytes));
        let reparsed = syntax(&changed_bytes);
        assert_eq!(tokens(&function(&reparsed, name)), tokens(&block));
        reparsed
    }

    fn module_call_expression(file: &syn::File, name: &str, callee: &syn::Expr) -> syn::Expr {
        let calls = super::original_calls(name, &function(file, name));
        let matching = calls
            .iter()
            .filter(|call| call.callee == tokens(callee))
            .collect::<Vec<_>>();
        assert_eq!(matching.len(), 1);
        syn::parse_str(&matching.first().unwrap().expression).unwrap()
    }

    fn module_argument_control(
        file: &syn::File,
        name: &str,
        callee: &syn::Expr,
        index: usize,
        expected: &syn::Expr,
        replacement: syn::Expr,
    ) -> (syn::Expr, syn::Expr) {
        let original = module_call_expression(file, name, callee);
        let syn::Expr::Call(mut changed) = original.clone() else {
            panic!("the original module operation must be a call");
        };
        let argument = changed.args.iter_mut().nth(index).unwrap();
        assert_eq!(tokens(argument), tokens(expected));
        *argument = replacement;
        (original, syn::Expr::Call(changed))
    }

    fn module_call_position(block: &syn::Block, callee: &str) -> usize {
        let calls = super::original_calls("module component setup", block);
        assert_eq!(calls.iter().filter(|call| call.callee == callee).count(), 1);
        calls.iter().position(|call| call.callee == callee).unwrap()
    }

    fn module_activation_control(
        block: &syn::Block,
        original: syn::Expr,
        replacement: syn::Expr,
    ) -> (syn::Expr, syn::Expr) {
        let active = local(block, "active")
            .init
            .as_ref()
            .unwrap()
            .expr
            .as_ref()
            .clone();
        let mut changed = active.clone();
        let mut control = ModuleExpressionControl {
            original,
            replacement,
            hits: 0,
        };
        control.visit_expr_mut(&mut changed);
        assert_eq!(
            control.hits, 1,
            "one independently varied activation operand"
        );
        (active, changed)
    }

    #[test]
    fn qualified_module_admission_preserves_profile_and_preparation_precedence() {
        let rows = sources();
        let source = rows
            .iter()
            .find(|row| row.unit == CallerUnit::CorePrepare)
            .unwrap();
        let file = syntax(&source.bytes);
        let preparation = function(&file, "prepare_state");
        let block = function(&file, "validate_modules");
        let projection = function(&file, "prepare_modules");
        let modules = syntax(MODULE_RUN_SOURCE);
        assert_eq!(
            super::qualified_module_admission_gate(&preparation, &block, &projection, &modules),
            Ok(())
        );
        let admitted = module_call_position(&block, "admit_demand");
        assert!(module_call_position(&block, "module_resources") < admitted);
        assert!(admitted < module_call_position(&block, "module_settings :: validate_config"));
        assert!(
            module_call_position(&preparation, "validate_modules")
                < module_call_position(&preparation, "admit_input")
        );
        assert!(
            module_call_position(&preparation, "prepare")
                < module_call_position(&preparation, "prepare_modules")
        );
        let controls = [
            module_activation_control(
                &block,
                syn::parse_quote!(!policy.enrichment.is_empty()),
                syn::parse_quote!(false),
            ),
            module_activation_control(
                &block,
                syn::parse_quote!(!policy.analytics.is_empty()),
                syn::parse_quote!(false),
            ),
            module_activation_control(
                &block,
                syn::parse_quote!(
                    policy
                        .general
                        .entries()
                        .iter()
                        .any(|(_, names)| !names.is_empty())
                ),
                syn::parse_quote!(false),
            ),
            (
                module_call_expression(&file, "validate_modules", &syn::parse_quote!(Some)),
                syn::parse_quote!(None),
            ),
            (
                syn::parse_quote!(
                    checked_resource
                        .admit_demand(&demand)
                        .map_err(|_error| unavailable("module_demand_exceeded"))?
                ),
                syn::parse_quote!(checked_resource.admit_demand(&demand).unwrap_or(())),
            ),
        ];
        for (original, replacement) in controls {
            let changed =
                module_expression_control(&file, "validate_modules", original, replacement);
            assert_eq!(
                super::qualified_module_admission_gate(
                    &preparation,
                    &function(&changed, "validate_modules"),
                    &projection,
                    &modules
                ),
                Err(Refusal::SourceShape(CallerUnit::CorePrepare))
            );
        }
        assert_module_projection_refusals(&file, &modules);
        assert_initial_plan_binding_refusal(&preparation, &block, &projection, &modules);
        assert_checked_plan_boundaries(&rows);
    }

    #[test]
    fn module_timing_admission_binds_effective_maximum_and_fixed_diagnostic() {
        let rows = sources();
        let source = rows
            .iter()
            .find(|row| row.unit == CallerUnit::CorePrepare)
            .unwrap();
        let file = syntax(&source.bytes);
        let preparation = function(&file, "prepare_state");
        let projection = function(&file, "prepare_modules");
        let modules = syntax(MODULE_RUN_SOURCE);
        assert_eq!(
            super::qualified_module_admission_gate(
                &preparation,
                &function(&file, "validate_modules"),
                &projection,
                &modules,
            ),
            Ok(())
        );
        for (original, replacement) in [
            (
                syn::parse_quote!(u64::try_from(host.resource_limits.max_tmax_ms)),
                syn::parse_quote!(u64::try_from(1_u64)),
            ),
            (
                syn::parse_quote!(policy.request_window_fits(maximum)),
                syn::parse_quote!(true),
            ),
            (
                syn::parse_quote!(unavailable("module_timing_infeasible")),
                syn::parse_quote!(unavailable("module_policy_invalid")),
            ),
        ] {
            let changed =
                module_expression_control(&file, "validate_modules", original, replacement);
            assert_eq!(
                super::qualified_module_admission_gate(
                    &preparation,
                    &function(&changed, "validate_modules"),
                    &projection,
                    &modules,
                ),
                Err(Refusal::SourceShape(CallerUnit::CorePrepare))
            );
        }
    }

    fn assert_checked_plan_boundaries(rows: &[CallerSource]) {
        let general = syntax(
            &rows
                .iter()
                .find(|row| row.unit == CallerUnit::ProviderGeneralPlan)
                .unwrap()
                .bytes,
        );
        let auction = syntax(
            &rows
                .iter()
                .find(|row| row.unit == CallerUnit::ExchangePlan)
                .unwrap()
                .bytes,
        );
        assert_eq!(super::checked_plan_gate(&general, &auction), Ok(()));
        let controls = [
            (
                CallerUnit::ProviderGeneralPlan,
                "GeneralPlan::try_new",
                syn::parse_quote!(Self::validate_activation(stages, registrations)?),
                syn::parse_quote!(()),
            ),
            (
                CallerUnit::ProviderGeneralPlan,
                "GeneralPlan::for_stage",
                syn::parse_quote!(&self.processed_auction_request),
                syn::parse_quote!(&self.bidder_request),
            ),
            (
                CallerUnit::ProviderGeneralPlan,
                "linked_registration",
                syn::parse_quote!(owner.key == name),
                syn::parse_quote!(true),
            ),
            (
                CallerUnit::ExchangePlan,
                "AuctionPlan::general_plan",
                syn::parse_quote!(self.general.as_deref()),
                syn::parse_quote!(None),
            ),
            (
                CallerUnit::ExchangePlan,
                "AuctionPlan::with_general_plan",
                syn::parse_quote!(Some(Box::new(general))),
                syn::parse_quote!(None),
            ),
        ];
        for (unit, name, original, replacement) in controls {
            let file = if unit == CallerUnit::ProviderGeneralPlan {
                &general
            } else {
                &auction
            };
            let changed = module_expression_control(file, name, original, replacement);
            let result = if unit == CallerUnit::ProviderGeneralPlan {
                super::checked_plan_gate(&changed, &auction)
            } else {
                super::checked_plan_gate(&general, &changed)
            };
            assert_eq!(result, Err(Refusal::SourceShape(unit)), "{name}");
        }
        assert_checked_plan_storage_refusal(&general, &auction);
    }

    fn assert_checked_plan_storage_refusal(general: &syn::File, auction: &syn::File) {
        let mut changed = auction.clone();
        let structure = changed
            .items
            .iter_mut()
            .find_map(|item| {
                if let syn::Item::Struct(structure) = item
                    && structure.ident == "AuctionPlan"
                {
                    Some(structure)
                } else {
                    None
                }
            })
            .unwrap();
        let field = structure
            .fields
            .iter_mut()
            .find(|field| field.ident.as_ref().is_some_and(|ident| ident == "general"))
            .unwrap();
        let expected: syn::Type = syn::parse_quote!(Option<Box<GeneralPlan>>);
        assert_eq!(tokens(&field.ty), tokens(&expected));
        field.ty = syn::parse_quote!(Option<GeneralPlan>);
        assert_ne!(tokens(auction), tokens(&changed));
        assert_eq!(
            super::checked_plan_gate(general, &changed),
            Err(Refusal::SourceShape(CallerUnit::ExchangePlan))
        );
    }

    fn assert_module_projection_refusals(file: &syn::File, modules: &syn::File) {
        for (name, original, replacement) in [
            (
                "prepare_state",
                syn::parse_quote!(validate_modules(settings, services, &host)?),
                syn::parse_quote!(false),
            ),
            (
                "prepare_modules",
                syn::parse_quote!(settings.modules.as_deref().filter(|_| active)),
                syn::parse_quote!(settings.modules.as_deref()),
            ),
        ] {
            let changed = module_expression_control(file, name, original, replacement);
            assert_eq!(
                super::qualified_module_admission_gate(
                    &function(&changed, "prepare_state"),
                    &function(&changed, "validate_modules"),
                    &function(&changed, "prepare_modules"),
                    modules
                ),
                Err(Refusal::SourceShape(CallerUnit::CorePrepare))
            );
        }
    }

    fn assert_initial_plan_binding_refusal(
        preparation: &syn::Block,
        validation: &syn::Block,
        projection: &syn::Block,
        modules: &syn::File,
    ) {
        let unbound: syn::Block = syn::parse_quote!({
            if plan.general_plan().is_some() && ctx.modules.is_none() {
                return Err(unavailable());
            }
            if let Some(input) = ctx.modules {
                input
                    .resources()
                    .admit_execution(input.selection())
                    .map_err(|_error| unavailable())?;
                let receipt = ctx.projection_reservation.ok_or_else(unavailable)?;
                if ctx.construction_limits.is_none() || ctx.response_reservation.is_none() {
                    return Err(unavailable());
                }
                if ((!input.selection().enrichment.is_empty()
                    || !input.selection().analytics.is_empty())
                    && ctx.host_restrictions.is_none())
                    || (!input.selection().enrichment.is_empty()
                        && (ctx.fanout.module_transport().is_none()
                            || input.request_timing().is_none()))
                {
                    return Err(unavailable());
                }
                receipt.ensure_capacity(
                    ChargeKind::Projection,
                    input.resources().catalog_costs().context_per_auction_bytes,
                )?;
            }
            Ok(())
        });
        let mut weaker = modules.clone();
        replace_module_body(&mut weaker, "admit_execution", &unbound);
        assert_eq!(
            super::qualified_module_admission_gate(preparation, validation, projection, &weaker),
            Err(Refusal::SourceShape(CallerUnit::CorePrepare))
        );
    }

    #[test]
    fn module_request_hooks_preserve_privacy_writer_snapshot_order() {
        let file = syntax(EXCHANGE_RUN);
        let block = function(&file, "run_auction");
        let modules = syntax(MODULE_RUN_SOURCE);
        assert_eq!(super::processed_enrichment_gate(&block, &modules), Ok(()));
        let processed = function(&modules, "RequestModuleOutput::processed");
        let filter = module_call_position(&processed, "retain_receivers");
        assert!(
            module_call_position(&block, "privacy_allows_bidder")
                < module_call_position(&block, "modules :: capture_host")
        );
        assert!(
            module_call_position(&block, "modules :: capture_host")
                < module_call_position(&block, "run_general")
        );
        assert!(filter < module_call_position(&processed, "requested"));
        assert!(
            module_call_position(&block, "run_general") < module_call_position(&block, "enrich")
        );
        assert!(
            module_call_position(&block, "enrich")
                < module_call_position(&block, "capture_grouped_request")
        );
        let controls = [
            (
                syn::parse_quote!(module_root.as_deref().unwrap_or(underlying)),
                syn::parse_quote!(underlying),
            ),
            (
                syn::parse_quote!(capture_grouped_request(effective_request, participation)?),
                syn::parse_quote!(capture_grouped_request(underlying, participation)?),
            ),
        ];
        for (original, replacement) in controls {
            let changed = module_expression_control(&file, "run_auction", original, replacement);
            assert_eq!(
                super::processed_enrichment_gate(&function(&changed, "run_auction"), &modules),
                Err(Refusal::Context(ContextRefusal::SourceShape(
                    SourceRole::ExchangeRun
                )))
            );
        }
        assert_processed_source_refusals(&block, &modules);
        assert_host_read_window_refusals(&block, &modules);
    }

    fn assert_processed_source_refusals(block: &syn::Block, modules: &syn::File) {
        let controls = [
            (
                syn::parse_quote!(state.participation.retain_receivers(state.live)),
                syn::parse_quote!(()),
            ),
            (
                syn::parse_quote!(state.participation.retain_entries(&outcome.keep)?),
                syn::parse_quote!(()),
            ),
            (
                syn::parse_quote!(
                    state
                        .live
                        .retain(|name| state.participation.bidder_imps().contains_key(name))
                ),
                syn::parse_quote!(()),
            ),
        ];
        for (original, replacement) in controls {
            let changed = module_expression_control(
                modules,
                "RequestModuleOutput::processed",
                original,
                replacement,
            );
            assert_eq!(
                super::processed_enrichment_gate(block, &changed),
                Err(Refusal::Context(ContextRefusal::SourceShape(
                    SourceRole::ExchangeRun
                )))
            );
        }
        let unfiltered = module_expression_control(
            modules,
            "RequestModuleOutput::processed",
            syn::parse_quote!(state.participation.retain_receivers(state.live)),
            syn::parse_quote!(()),
        );
        let late_filter = module_expression_control(
            &unfiltered,
            "RequestModuleOutput::processed",
            syn::parse_quote!(OriginalModuleScope::capture(state.participation)?),
            syn::parse_quote!({
                let scope = OriginalModuleScope::capture(state.participation)?;
                state.participation.retain_receivers(state.live);
                scope
            }),
        );
        assert_eq!(
            super::processed_enrichment_gate(block, &late_filter),
            Err(Refusal::Context(ContextRefusal::SourceShape(
                SourceRole::ExchangeRun
            )))
        );
    }

    fn assert_host_read_window_refusals(block: &syn::Block, modules: &syn::File) {
        let controls = [
            (
                "HostReadWindow::sample",
                syn::parse_quote!(now < self.last),
                syn::parse_quote!(false),
            ),
            (
                "HostReadWindow::sample",
                syn::parse_quote!(now >= self.cutoff),
                syn::parse_quote!(false),
            ),
            (
                "HostReadWindow::read",
                syn::parse_quote!(elapsed > self.maximum_sync_duration),
                syn::parse_quote!(false),
            ),
            (
                "ModuleHostSnapshot::capture_entry",
                syn::parse_quote!(return Err(unavailable())),
                syn::parse_quote!(()),
            ),
            (
                "ModuleHostSnapshot::insert",
                syn::parse_quote!(window.read(component, source)?),
                syn::parse_quote!(window.read(component, source).unwrap_or(None)),
            ),
        ];
        for (name, original, replacement) in controls {
            let changed = module_expression_control(modules, name, original, replacement);
            assert_eq!(
                super::processed_enrichment_gate(block, &changed),
                Err(Refusal::Context(ContextRefusal::SourceShape(
                    SourceRole::ExchangeRun
                )))
            );
        }
        let (original, replacement) = module_argument_control(
            modules,
            "capture_host",
            &syn::parse_quote!(ModuleHostSnapshot::capture),
            3,
            &syn::parse_quote!(input.request_timing()),
            syn::parse_quote!(None),
        );
        let changed = module_expression_control(modules, "capture_host", original, replacement);
        assert_eq!(
            super::processed_enrichment_gate(block, &changed),
            Err(Refusal::Context(ContextRefusal::SourceShape(
                SourceRole::ExchangeRun
            )))
        );
    }

    #[test]
    fn enrichment_tmax_preserves_one_original_deadline_and_shared_stamp() {
        let file = syntax(EXCHANGE_RUN);
        let block = function(&file, "run_auction");
        let modules = syntax(MODULE_RUN_SOURCE);
        let timing = syntax(MODULE_TIMING_SOURCE);
        assert_eq!(super::enriched_tmax_gate(&block, &modules, &timing), Ok(()));
        let (original_stamp, fresh_deadline) = module_argument_control(
            &modules,
            "finish_enrichment",
            &syn::parse_quote!(EnrichedConstruction::at_entry),
            0,
            &syn::parse_quote!(resolved.deadline.deadline_at),
            syn::parse_quote!(ctx.clock.now_monotonic()),
        );
        let controls = [
            (
                syn::parse_quote!(
                    outcome.invoked && ctx.clock.now_monotonic() < resolved.deadline.deadline_at
                ),
                syn::parse_quote!(ctx.clock.now_monotonic() < resolved.deadline.deadline_at),
            ),
            (original_stamp, fresh_deadline),
            (
                syn::parse_quote!(Ok(EnrichmentConstruction::Ready(stamp))),
                syn::parse_quote!(Ok(EnrichmentConstruction::Skipped)),
            ),
        ];
        for (original, replacement) in controls {
            let changed =
                module_expression_control(&modules, "finish_enrichment", original, replacement);
            assert_eq!(
                super::enriched_tmax_gate(&block, &changed, &timing),
                Err(Refusal::Context(ContextRefusal::SourceShape(
                    SourceRole::ExchangeRun
                )))
            );
        }
        assert_shared_stamp_refusals(&file, &modules, &timing);
        let lost_outbound_stamp = module_expression_control(
            &modules,
            "EnrichmentConstruction::for_bidders",
            syn::parse_quote!(stamp.bidder_visible_tmax_ms()),
            syn::parse_quote!(original.bidder_visible_tmax_ms),
        );
        assert_eq!(
            super::enriched_tmax_gate(&block, &lost_outbound_stamp, &timing),
            Err(Refusal::Context(ContextRefusal::SourceShape(
                SourceRole::ExchangeRun
            ))),
        );
        assert_dispatch_stamp_refusals(&file, &modules, &timing);
        assert_policy_timeout_and_terminal_refusals(&file, &modules, &timing);
        let changed_timing = module_expression_control(
            &timing,
            "EnrichedConstruction::at_entry",
            syn::parse_quote!(
                bidder_window
                    .as_millis()
                    .min(u128::from(existing_bidder_visible_tmax_ms))
            ),
            syn::parse_quote!(bidder_window.as_millis()),
        );
        assert_eq!(
            super::enriched_tmax_gate(&block, &modules, &changed_timing),
            Err(Refusal::Context(ContextRefusal::SourceShape(
                SourceRole::ExchangeRun
            )))
        );
    }

    fn assert_policy_timeout_and_terminal_refusals(
        file: &syn::File,
        modules: &syn::File,
        timing: &syn::File,
    ) {
        let removed = module_expression_control(
            file,
            "run_auction",
            syn::parse_quote!(capped.retain(|pbr| {
                !modules::policy_rejected(module_scope.as_deref(), &receiver_warnings, &pbr.bidder)
            })),
            syn::parse_quote!(()),
        );
        assert!(
            super::enriched_tmax_gate(&function(&removed, "run_auction"), modules, timing).is_err()
        );
        let changed = module_expression_control(
            modules,
            "policy_rejected",
            syn::parse_quote!(warning.kind == GeneralWarningKind::PreDispatchDrop),
            syn::parse_quote!(warning.kind == GeneralWarningKind::CallbackFailed),
        );
        assert_eq!(
            super::enriched_tmax_gate(&function(file, "run_auction"), &changed, timing),
            Err(Refusal::SourceShape(CallerUnit::ExchangeModules))
        );
        for target in 0..6 {
            let mut block = function(file, "run_auction");
            let mut control = LostTerminalReads {
                target,
                seen: 0,
                changed: 0,
            };
            syn::visit_mut::VisitMut::visit_block_mut(&mut control, &mut block);
            assert_eq!((control.seen, control.changed), (6, 1));
            assert_eq!(
                super::enriched_tmax_gate(&block, modules, timing),
                Err(Refusal::Context(ContextRefusal::SourceShape(
                    SourceRole::ExchangeRun
                )))
            );
        }
    }

    struct LostTerminalReads {
        target: usize,
        seen: usize,
        changed: usize,
    }

    impl syn::visit_mut::VisitMut for LostTerminalReads {
        fn visit_expr_struct_mut(&mut self, expression: &mut syn::ExprStruct) {
            if expression.path.is_ident("ModuleTerminal") {
                if self.seen == self.target {
                    let reads = expression
                        .fields
                        .iter_mut()
                        .find(|field| field.member == syn::Member::Named(syn::parse_quote!(reads)))
                        .unwrap();
                    reads.expr = syn::parse_quote!(DerivedReadSet::default());
                    self.changed += 1;
                }
                self.seen += 1;
            }
            syn::visit_mut::visit_expr_struct_mut(self, expression);
        }
    }

    #[test]
    fn complete_caller_derivation_refuses_rehashed_module_gate_drift() {
        let context = context();
        let rows = sources();
        for attempts in [0, 1] {
            assert_eq!(
                derive_caller_sources(&context, &rows, attempts),
                Ok(expected())
            );
            let inspected =
                super::inspect_caller_sources(&context, &borrowed_sources(&rows), attempts)
                    .unwrap();
            inspected.storage_coverage_inputs().unwrap();
        }
        let controls = [
            (
                CallerUnit::ExchangeModuleTiming,
                "EnrichedConstruction::at_entry",
                syn::parse_quote!(
                    bidder_window
                        .as_millis()
                        .min(u128::from(existing_bidder_visible_tmax_ms))
                ),
                syn::parse_quote!(bidder_window.as_millis()),
            ),
            (
                CallerUnit::ExchangeGeneralBlocking,
                "RequestTransaction::finish",
                syn::parse_quote!(
                    self.limits
                        .ensure(&self.prospective)
                        .map_err(|_error| GeneralError::InvalidAction)?
                ),
                syn::parse_quote!(()),
            ),
        ];
        for (unit, item, original, replacement) in controls {
            let mut changed = rows.clone();
            let row = changed.iter_mut().find(|row| row.unit == unit).unwrap();
            let before = row.bytes.clone();
            let file = module_expression_control(&syntax(&before), item, original, replacement);
            row.bytes = file.to_token_stream().to_string().into_bytes();
            row.sha256 = digest(&row.bytes);
            assert_ne!(row.bytes, before, "the control changes {item}");
            assert_eq!(
                row.sha256,
                digest(&row.bytes),
                "fresh digest, not identity refusal"
            );
            for attempts in [0, 1] {
                if unit == CallerUnit::ExchangeModuleTiming {
                    assert_eq!(
                        derive_caller_sources(&context, &changed, attempts),
                        Err(Refusal::Context(ContextRefusal::SourceShape(
                            SourceRole::ExchangeRun
                        ))),
                        "complete timing derivation must consume {item}; attempts={attempts}"
                    );
                } else {
                    // The imp-preservation join belongs to the complete storage
                    // receipt, not the scalar work contract. Keep one owner so
                    // deleting that original join cannot be masked elsewhere.
                    let inspected = super::inspect_caller_sources(
                        &context,
                        &borrowed_sources(&changed),
                        attempts,
                    )
                    .unwrap();
                    assert_eq!(inspected.contract, Ok(expected()));
                    assert_eq!(
                        inspected.storage_coverage_inputs().err(),
                        Some(super::CallerStorageRefusal::PopulationSource),
                        "complete storage derivation must consume {item}; attempts={attempts}"
                    );
                }
            }
        }
    }

    fn assert_shared_stamp_refusals(run: &syn::File, modules: &syn::File, timing: &syn::File) {
        let block = function(run, "run_auction");
        let finish = module_call_expression(
            modules,
            "RequestModuleOutput::enrich",
            &syn::parse_quote!(finish_enrichment),
        );
        let assignment: syn::Expr = syn::parse_quote!(self.construction = #finish?);
        let lost_stamp = module_expression_control(
            modules,
            "RequestModuleOutput::enrich",
            assignment,
            syn::parse_quote!(()),
        );
        assert_eq!(
            super::enriched_tmax_gate(&block, &lost_stamp, timing),
            Err(Refusal::Context(ContextRefusal::SourceShape(
                SourceRole::ExchangeRun
            )))
        );
    }

    fn assert_dispatch_stamp_refusals(run: &syn::File, modules: &syn::File, timing: &syn::File) {
        let block = function(run, "run_auction");
        let check = module_call_expression(run, "run_auction", &syn::parse_quote!(check_dispatch));
        let original: syn::Expr = syn::parse_quote!(let Err(reason) = #check);
        let unfenced =
            module_expression_control(run, "run_auction", original, syn::parse_quote!(false));
        assert_eq!(
            super::enriched_tmax_gate(&function(&unfenced, "run_auction"), modules, timing),
            Err(Refusal::Context(ContextRefusal::SourceShape(
                SourceRole::ExchangeRun
            )))
        );
        let guard: syn::ExprIf = syn::parse_quote! {
            if let Err(reason) = #check {}
        };
        let mut candidates = block.stmts.iter().filter_map(|statement| {
            if let syn::Stmt::Expr(syn::Expr::If(branch), None) = statement
                && tokens(&branch.cond) == tokens(&guard.cond)
            {
                Some(branch)
            } else {
                None
            }
        });
        let matched_guard = candidates.next().unwrap();
        assert!(candidates.next().is_none());
        let spurious_empty_timeout = module_expression_control(
            run,
            "run_auction",
            syn::parse_quote!(!calls.is_empty()),
            syn::parse_quote!(true),
        );
        assert_eq!(
            super::enriched_tmax_gate(
                &function(&spurious_empty_timeout, "run_auction"),
                modules,
                timing
            ),
            Err(Refusal::Context(ContextRefusal::SourceShape(
                SourceRole::ExchangeRun
            )))
        );
        let legacy: syn::Expr = syn::parse_quote! {
            if enriched_construction.check_dispatch(ctx.clock.now_monotonic()).is_err() {
                return Err(AuctionError::Internal("module construction window unavailable".into()));
            }
        };
        let internal_failure = module_expression_control(
            run,
            "run_auction",
            syn::Expr::If(matched_guard.clone()),
            legacy,
        );
        assert_eq!(
            super::enriched_tmax_gate(&function(&internal_failure, "run_auction"), modules, timing),
            Err(Refusal::Context(ContextRefusal::SourceShape(
                SourceRole::ExchangeRun
            )))
        );
        let retained_unsent_debug = module_expression_control(
            run,
            "run_auction",
            syn::parse_quote!(debug.discard_unsent(&mut bundles)),
            syn::parse_quote!(()),
        );
        assert_eq!(
            super::enriched_tmax_gate(
                &function(&retained_unsent_debug, "run_auction"),
                modules,
                timing
            ),
            Err(Refusal::Context(ContextRefusal::SourceShape(
                SourceRole::ExchangeRun
            )))
        );
    }

    #[test]
    fn receiver_module_hook_precedes_schema_credentials_and_construction() {
        let file = syntax(EXCHANGE_RUN);
        let block = function(&file, "run_make_requests");
        let receiver = function(&file, "run_receiver_stage");
        let sink = function(&file, "run_bidder_sink");
        assert_eq!(
            super::receiver_module_gate(&block, &receiver, &sink),
            Ok(())
        );
        let stage = module_call_position(&block, "run_receiver_stage");
        assert!(
            module_call_position(&receiver, "apply")
                < module_call_position(&receiver, "take_receiver_outcome")
        );
        assert!(module_call_position(&block, "apply_legacy_projection") < stage);
        assert!(stage < module_call_position(&block, "schema :: admit"));
        assert!(
            module_call_position(&block, "schema :: admit")
                < module_call_position(&block, "credentials_for")
        );
        assert!(
            module_call_position(&block, "credentials_for")
                < module_call_position(&block, "run_bidder_sink")
        );
        assert!(
            module_call_position(&sink, "make_requests")
                < module_call_position(&sink, "record_construction_outcome")
        );
        assert_receiver_source_refusals(&file);
        assert_receiver_order_refusal(&file);
    }

    fn assert_receiver_source_refusals(file: &syn::File) {
        let controls = [
            (
                "run_receiver_stage",
                syn::parse_quote!(receiver_stage.as_mut()),
                syn::parse_quote!(None),
            ),
            (
                "run_receiver_stage",
                syn::parse_quote!(stage.apply(&pbr.bidder, &mut pbr.request)),
                syn::parse_quote!(stage.apply(&pbr.base, &mut pbr.request)),
            ),
            (
                "run_receiver_stage",
                syn::parse_quote!(stage.driver.take_receiver_outcome()),
                syn::parse_quote!(None),
            ),
            (
                "run_receiver_stage",
                syn::parse_quote!(out.module_warnings.extend(completed.warnings)),
                syn::parse_quote!(()),
            ),
            (
                "run_receiver_stage",
                syn::parse_quote!(
                    rejected |= completed.decision == ReceiverDecision::RejectReceiver
                ),
                syn::parse_quote!(()),
            ),
            (
                "run_make_requests",
                syn::parse_quote!(!schema::admit(ctx, pbr, tmax, out)),
                syn::parse_quote!(false),
            ),
            (
                "run_bidder_sink",
                syn::parse_quote!(sink.into_outcome_discarding_accepted()),
                syn::parse_quote!(sink.into_outcome()),
            ),
        ];
        for (name, original, replacement) in controls {
            let changed = module_expression_control(file, name, original, replacement);
            assert_eq!(
                super::receiver_module_gate(
                    &function(&changed, "run_make_requests"),
                    &function(&changed, "run_receiver_stage"),
                    &function(&changed, "run_bidder_sink")
                ),
                Err(Refusal::Context(ContextRefusal::SourceShape(
                    SourceRole::ExchangeRun
                )))
            );
        }
    }

    fn assert_receiver_order_refusal(file: &syn::File) {
        let no_schema = module_expression_control(
            file,
            "run_make_requests",
            syn::parse_quote!(!schema::admit(ctx, pbr, tmax, out)),
            syn::parse_quote!(false),
        );
        let early_schema = module_expression_control(
            &no_schema,
            "run_make_requests",
            syn::parse_quote!(run_receiver_stage(
                pbr,
                out,
                receiver_stage,
                ctx.clock,
                tmax.deadline.deadline_at,
            )),
            syn::parse_quote!({
                if !schema::admit(ctx, pbr, tmax, out) {
                    return;
                }
                run_receiver_stage(
                    pbr,
                    out,
                    receiver_stage,
                    ctx.clock,
                    tmax.deadline.deadline_at,
                )
            }),
        );
        assert_eq!(
            super::receiver_module_gate(
                &function(&early_schema, "run_make_requests"),
                &function(&early_schema, "run_receiver_stage"),
                &function(&early_schema, "run_bidder_sink")
            ),
            Err(Refusal::Context(ContextRefusal::SourceShape(
                SourceRole::ExchangeRun
            )))
        );
    }

    fn module_imp_gate(files: &[syn::File; 5]) -> Result<(), Refusal> {
        let [split, modules, execution, blocking, contextual] = files;
        super::imp_preservation::module_imp_handoff_gate(
            split, modules, execution, blocking, contextual,
        )
    }

    #[test]
    fn module_original_roster_only_filters_before_original_identity_handoffs() {
        let files = MODULE_IMP_SOURCES.map(syntax);
        assert_eq!(module_imp_gate(&files), Ok(()));
        let indexed = module_call_expression(
            &files[3],
            "union_codes",
            &syn::parse_quote!(binary_search_by),
        );
        let linear: syn::Expr = syn::parse_quote!(
            pending
                .iter()
                .position(|(index, _)| { values.get(*index).copied() == Some(value) })
                .ok_or(0_usize)
        );
        let controls = [
            (
                0,
                "BidderParticipation::retain_receivers",
                syn::parse_quote!(permitted.binary_search(name).is_ok()),
                syn::parse_quote!(true),
            ),
            (
                0,
                "BidderParticipation::retain_entries",
                syn::parse_quote!(count != keep.len()),
                syn::parse_quote!(false),
            ),
            (
                0,
                "BidderParticipation::retain_entries",
                syn::parse_quote!(entries.next().copied().unwrap_or(false)),
                syn::parse_quote!(true),
            ),
            (
                1,
                "ReceiverStage::apply",
                syn::parse_quote!(original.id == imp.id),
                syn::parse_quote!(true),
            ),
            (
                1,
                "ReceiverStage::apply",
                syn::parse_quote!(self.original.receiver(name, self.aliases)),
                syn::parse_quote!(
                    self.original
                        .receiver(&BidderName::new("fake_foreign"), self.aliases)
                ),
            ),
            (
                3,
                "RequestTransaction::stage",
                syn::parse_quote!(self.apply(change)),
                syn::parse_quote!({
                    let duplicate = self
                        .prospective
                        .imp
                        .first()
                        .cloned()
                        .ok_or(GeneralError::InvalidAction)?;
                    self.prospective.imp.push(duplicate);
                    self.apply(change)
                }),
            ),
            (3, "union_codes", indexed, linear),
            (
                2,
                "GeneralExecution::first_diagnostic",
                syn::parse_quote!(emitted.set(emitted.get() | bit)),
                syn::parse_quote!(emitted.set(0)),
            ),
            (
                2,
                "GeneralExecution::mark_diagnostics",
                syn::parse_quote!(diagnostic_stage(warning.stage) >= 2),
                syn::parse_quote!(true),
            ),
        ];
        for (index, name, original, replacement) in controls {
            let mut changed = files.clone();
            let target = changed.get_mut(index).unwrap();
            *target = module_expression_control(target, name, original, replacement);
            assert_eq!(
                module_imp_gate(&changed),
                Err(Refusal::Context(ContextRefusal::SourceShape(
                    SourceRole::ExchangeRun
                )))
            );
        }
    }

    #[test]
    fn module_request_commits_preserve_whole_request_capacity_before_visibility() {
        assert_enrichment_execution_refusals();
        let files = MODULE_IMP_SOURCES.map(syntax);
        assert_eq!(module_imp_gate(&files), Ok(()));
        assert_module_execution_capacity_refusals(&files);
        assert_module_transaction_capacity_refusals(&files);
    }

    fn assert_module_execution_capacity_refusals(files: &[syn::File; 5]) {
        let controls = [
            (
                2,
                "GeneralExecution::invoke_processed",
                syn::parse_quote!(identity(membership.len())?),
                syn::parse_quote!(identity(entries.len())?),
            ),
            (
                2,
                "GeneralExecution::retains_blocking",
                syn::parse_quote!(ptr::eq(*entry, owner)),
                syn::parse_quote!(true),
            ),
            (
                2,
                "RequestBacking::impressions",
                syn::parse_quote!(validate_impressions(request, originals)?),
                syn::parse_quote!(()),
            ),
            (
                1,
                "general_driver",
                syn::parse_quote!(limits.with_supplement(
                    ctx.host.resource_limits.max_parsed_nodes,
                    ctx.host.resource_limits.max_outbound_raw_bytes,
                )?),
                syn::parse_quote!(limits),
            ),
            (
                2,
                "GeneralExecution::invoke_receiver",
                syn::parse_quote!(self.receiver_limits),
                syn::parse_quote!(self.limits),
            ),
        ];
        assert_module_capacity_controls(files, controls);
    }

    fn assert_module_transaction_capacity_refusals(files: &[syn::File; 5]) {
        let controls = [
            (
                3,
                "RequestTransaction::begin",
                syn::parse_quote!(
                    measure_usage(&prospective, limits.max_nodes)
                        .map_err(|_error| GeneralError::CapacityUnavailable)?
                ),
                syn::parse_quote!((0_u64, 0_u64)),
            ),
            (
                3,
                "RequestTransaction::stage",
                syn::parse_quote!(self.account(old, new)),
                syn::parse_quote!(Ok(())),
            ),
            (
                3,
                "RequestTransaction::begin",
                syn::parse_quote!(used_bytes > limits.max_serialized_bytes),
                syn::parse_quote!(false),
            ),
            (
                3,
                "RequestTransaction::begin",
                syn::parse_quote!(
                    membership
                        .map(|(entries, scratch)| GeneralMembership::new(entries, scratch))
                        .transpose()
                        .map_err(|_error| GeneralError::CapacityUnavailable)?
                ),
                syn::parse_quote!(None),
            ),
            (
                3,
                "RequestTransaction::account",
                syn::parse_quote!(
                    nodes > self.limits.max_nodes || bytes > self.limits.max_serialized_bytes
                ),
                syn::parse_quote!(false),
            ),
            (
                3,
                "RequestTransaction::account",
                syn::parse_quote!(self.used_nodes.checked_sub(old.0)),
                syn::parse_quote!(Some(self.used_nodes)),
            ),
            (
                3,
                "RequestTransaction::account",
                syn::parse_quote!(self.used_bytes.checked_sub(old.1)),
                syn::parse_quote!(Some(self.used_bytes)),
            ),
            (
                3,
                "root_usage",
                syn::parse_quote!(nodes.checked_add(1)),
                syn::parse_quote!(Some(nodes)),
            ),
            (
                3,
                "root_usage",
                syn::parse_quote!(sum.checked_add(2)),
                syn::parse_quote!(Some(sum)),
            ),
            (
                3,
                "changed_usage",
                syn::parse_quote!(root_usage(&request.other, &["bcat", "cattax"], max_nodes)),
                syn::parse_quote!(root_usage(&request.other, &["bcat"], max_nodes)),
            ),
            (
                3,
                "RequestTransaction::finish",
                syn::parse_quote!(
                    self.limits
                        .ensure(&self.prospective)
                        .map_err(|_error| GeneralError::InvalidAction)?
                ),
                syn::parse_quote!(()),
            ),
            (
                4,
                "apply",
                syn::parse_quote!(ensure_growth(request, limits, added_nodes, added_bytes)?),
                syn::parse_quote!(()),
            ),
        ];
        assert_module_capacity_controls(files, controls);
    }

    fn assert_module_capacity_controls(
        files: &[syn::File; 5],
        controls: impl IntoIterator<Item = (usize, &'static str, syn::Expr, syn::Expr)>,
    ) {
        for (index, name, original, replacement) in controls {
            let mut changed = files.clone();
            let target = changed.get_mut(index).unwrap();
            *target = module_expression_control(target, name, original, replacement);
            assert_eq!(
                module_imp_gate(&changed),
                Err(Refusal::Context(ContextRefusal::SourceShape(
                    SourceRole::ExchangeRun
                )))
            );
        }
    }

    fn assert_enrichment_execution_refusals() {
        let rows = sources();
        let source = rows
            .iter()
            .find(|row| row.unit == CallerUnit::ExchangeEnrichmentExecution)
            .unwrap();
        let execution = syntax(&source.bytes);
        assert_eq!(
            super::imp_preservation::enrichment_execution_gate(&execution),
            Ok(())
        );
        assert_enrichment_unchecked_root_writes(&execution);
        assert_enrichment_unchecked_commits(&execution);
    }

    fn assert_enrichment_unchecked_root_writes(execution: &syn::File) {
        for (name, mutation) in [
            (
                "execute",
                syn::parse_quote!(request.imp.push(Default::default());),
            ),
            (
                "execute_owner",
                syn::parse_quote!(request.imp.push(Default::default());),
            ),
            (
                "apply_responses",
                syn::parse_quote!(prospective.imp.push(Default::default());),
            ),
        ] {
            let mut changed = execution.clone();
            let original = function(execution, name);
            let mut unchecked = original.clone();
            let terminal = unchecked
                .stmts
                .pop()
                .expect("original return after request effects");
            unchecked.stmts.push(mutation);
            unchecked.stmts.push(terminal);
            assert_ne!(tokens(&unchecked), tokens(&original), "{name}");
            replace_module_body(&mut changed, name, &unchecked);
            let before = execution.to_token_stream().to_string().into_bytes();
            let after = changed.to_token_stream().to_string().into_bytes();
            assert_ne!(after, before, "{name}");
            assert_ne!(digest(&after), digest(&before), "{name}");
            assert_eq!(
                super::imp_preservation::enrichment_execution_gate(&syntax(&after)),
                Err(Refusal::SourceShape(
                    CallerUnit::ExchangeEnrichmentExecution
                )),
                "{name}"
            );
        }
    }

    fn assert_enrichment_unchecked_commits(execution: &syn::File) {
        for (name, original, replacement) in [
            (
                "execute_owner",
                syn::parse_quote!(*request = prospective),
                syn::parse_quote!(*request = BidRequest::default()),
            ),
            (
                "apply_responses",
                syn::parse_quote!(input.limits.ensure(&prospective)),
                syn::parse_quote!(Ok::<(), crate::AuctionError>(())),
            ),
            (
                "apply_responses",
                syn::parse_quote!(contextual::apply(&mut prospective, patch, input.limits)),
                syn::parse_quote!(Ok::<(), contextual::ContextualError>(())),
            ),
        ] {
            let changed = module_expression_control(execution, name, original, replacement);
            assert_eq!(
                super::imp_preservation::enrichment_execution_gate(&changed),
                Err(Refusal::SourceShape(
                    CallerUnit::ExchangeEnrichmentExecution
                )),
                "{name}"
            );
        }
    }

    fn assert_imp_support_refusal(context: &ContextSources<'_>, rows: &[CallerSource]) {
        for attempts in [0, 1] {
            let inspected =
                super::inspect_caller_sources(context, &borrowed_sources(rows), attempts).unwrap();
            let admission = inspected.admission_stack_source().unwrap();
            assert_eq!(
                inspected.imp_preservation_source(&admission).err(),
                Some(super::CallerStorageRefusal::PopulationSource)
            );
        }
    }
}
