//! Source/counter projection for the exact schema-reporting caller core.
//! No expression math, helper coefficients, native layouts or request-drop
//! permission is produced here. All caller/Clock own events belong to P, not V.

use super::retirement;

use crate::schema_validation::{
    operations::{
        premises::CurrentPremiseObservation,
        source_syntax::{Ast, OriginalCall, tokens},
    },
    type_support::{self, Id, NominalRule, Rule},
    work::{
        self, CallerInspection, SourceAnchor, SourceLifeRule,
        source_events::{self, Plan, Population, Profiles, TestProfile},
    },
};
use std::collections::{BTreeMap, BTreeSet};
use std::mem;
use syn::visit_mut::{self, VisitMut};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Refusal {
    Source,
    Type,
    UnknownCall(Box<OriginalCall>),
    Population,
    PostScrubPopulation,
    NativeEnvironment,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::schema_validation) enum PopulationAxis {
    Scopes,
    Impressions,
    Predicates,
    Native,
    Clock,
    Errors,
    Views,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Count {
    Literal(u64),
    PopulationAxis(PopulationAxis),
    Add(Vec<Self>),
    Multiply(Vec<Self>),
    Maximum(Vec<Self>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum LayoutOperand {
    Wrapper {
        owner: Id,
        port: WrapperPort,
    },
    ReportingNode,
    ErrorEntry(Id),
    ErrorChoicePair(Id),
    NativeErrorArgument {
        source: SourceAnchor,
    },
    Environment {
        source: SourceAnchor,
        lexical: Vec<usize>,
    },
    Impression(Id),
    SourceProtocol {
        source: SourceAnchor,
        ordinal: usize,
        port: ProtocolPort,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum WrapperPort {
    BoxChild,
    KeyReturn,
    NameView,
}

#[derive(Debug, Eq, PartialEq)]
struct WrapperOperation {
    calls: Count,
    sources: Vec<OriginalCall>,
}

// Reviewed manual applicability, not a captured compiler expansion. Original
// declarations, bodies and plans remain in the caller source owner.
#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct WrapperScope {
    binding: serde_json::Value,
    owner: Id,
    declaration: String,
    accessor: SourceAnchor,
    signature: String,
    body: String,
    clone_operation: WrapperOperation,
    view_operation: WrapperOperation,
}

fn wrapper_operations(
    applications: &[KernelApplication],
) -> Result<(WrapperOperation, WrapperOperation), Refusal> {
    let mut clone = None;
    let mut view = None;
    for application in applications {
        let selected = match &application.kernel {
            Kernel::CloneKey { calls } => Some((&mut clone, calls)),
            Kernel::BorrowedView { calls } => Some((&mut view, calls)),
            Kernel::FixedTransfers { .. }
            | Kernel::Primitive { .. }
            | Kernel::OptionResult { .. }
            | Kernel::VacantEntry { .. }
            | Kernel::Message { .. }
            | Kernel::Push { .. }
            | Kernel::Retain { .. }
            | Kernel::TemporaryErrorDrop { .. }
            | Kernel::ErrorOwnTransfers { .. }
            | Kernel::JsonFieldView { .. }
            | Kernel::Environment { .. } => None,
        };
        if let Some((slot, calls)) = selected
            && slot
                .replace(WrapperOperation {
                    calls: calls.clone(),
                    sources: application.sources.clone(),
                })
                .is_some()
        {
            return Err(Refusal::Source);
        }
    }
    Ok((clone.ok_or(Refusal::Source)?, view.ok_or(Refusal::Source)?))
}

impl WrapperScope {
    fn new(
        numeric: &CurrentPremiseObservation,
        caller: &CallerInspection,
        owner: &Id,
        admission: &work::CallerAdmissionSource,
        kernels: &[KernelApplication],
    ) -> Result<Self, Refusal> {
        // These existing checks include the exact non-Copy tuple declaration,
        // unshadowed builtin Clone and Box/str/prelude/type-origin bindings.
        let key = caller
            .checked_work_key_declaration()
            .map_err(|_error| Refusal::Source)?;
        let signature = caller
            .checked_work_signature(admission.accessor_source)
            .map_err(|_error| Refusal::Source)?;
        let (body, calls) = caller
            .checked_work_body(admission.accessor_source)
            .map_err(|_error| Refusal::Source)?;
        let expected_signature: syn::Signature = syn::parse_quote!(fn as_str(&self) -> &str);
        let expected_body: syn::Block = syn::parse_quote!({ &self.0 });
        if !calls.is_empty()
            || tokens(signature) != tokens(&expected_signature)
            || tokens(body) != tokens(&expected_body)
        {
            return Err(Refusal::Source);
        }
        let (clone_operation, view_operation) = wrapper_operations(kernels)?;
        if clone_operation.sources.len() != 1 || !view_operation.sources.is_empty() {
            return Err(Refusal::Source);
        }
        Ok(Self {
            binding: numeric.source_binding().clone(),
            owner: owner.clone(),
            declaration: tokens(key),
            accessor: admission.accessor_source,
            signature: tokens(signature),
            body: tokens(body),
            clone_operation,
            view_operation,
        })
    }

    pub(in crate::schema_validation) fn layout(&self, port: WrapperPort) -> LayoutOperand {
        LayoutOperand::Wrapper {
            owner: self.owner.clone(),
            port,
        }
    }

    pub(in crate::schema_validation) fn check(
        &self,
        parts: &CallerWorkParts,
        numeric: &CurrentPremiseObservation,
    ) -> Result<(), Refusal> {
        if &self.binding != numeric.source_binding()
            || tokens(&*parts.key_declaration) != self.declaration
            || tokens(&*parts.admission.key) != self.declaration
            || tokens(&*parts.derived_clone.declaration) != self.declaration
            || parts.admission.accessor_source != self.accessor
            || tokens(&*parts.admission.accessor_signature) != self.signature
            || tokens(&*parts.admission.accessor_body) != self.body
        {
            return Err(Refusal::Source);
        }
        let (clone, view) = wrapper_operations(&parts.kernels)?;
        if clone != self.clone_operation || view != self.view_operation {
            return Err(Refusal::Source);
        }
        Self::check_manual_clone(&parts.derived_clone)?;
        self.check_accessor(parts)?;
        let mut roots = parts
            .retirement
            .applications()
            .iter()
            .filter(|application| application.root == retirement::Root::KeyTemporary);
        let key = roots.next().ok_or(Refusal::Source)?;
        if roots.next().is_some() || key.owner != self.owner {
            return Err(Refusal::Source);
        }
        parts.retirement.check().map_err(|_error| Refusal::Source)
    }

    fn check_manual_clone(clone: &DerivedCloneBinding) -> Result<(), Refusal> {
        let expected_type = ast_type(syn::parse_quote!(Box<str>));
        let expected_manual: syn::Block = syn::parse_quote!({
            Self {
                0: ::core::clone::Clone::clone(&self.0),
            }
        });
        // This checks manual-scope metadata only. It must never manufacture
        // an own-body plan for compiler output which was not captured.
        if clone.field != "0"
            || clone.field_type != expected_type
            || clone.own_plan != Err(DerivedCloneGap::CompilerElaborationNotRetained)
            || tokens(&*clone.semantic_body) != tokens(&expected_manual)
        {
            return Err(Refusal::Source);
        }
        Ok(())
    }

    fn check_accessor(&self, parts: &CallerWorkParts) -> Result<(), Refusal> {
        let [
            ImplicitBoundary::BoxStrBorrow {
                source,
                owner,
                signature,
                receiver,
                result,
            },
        ] = parts.implicit_boundaries.as_slice()
        else {
            return Err(Refusal::Source);
        };
        if *source != self.accessor
            || *owner != self.owner
            || tokens(&**signature) != self.signature
            || *receiver != ast_type(syn::parse_quote!(&Box<str>))
            || *result != ast_type(syn::parse_quote!(&str))
        {
            return Err(Refusal::Source);
        }
        let mut bodies = parts.own.iter().filter(|body| body.source == self.accessor);
        let body = bodies.next().ok_or(Refusal::Source)?;
        if bodies.next().is_some() || tokens(&*body.body) != self.body {
            return Err(Refusal::Source);
        }
        let rebuilt = source_events::inspect(
            &self.accessor.function_identity(),
            body.body.stmts.iter().enumerate(),
            &Profiles::default(),
        )
        .map_err(|_error| Refusal::Source)?;
        if body.plan != rebuilt {
            return Err(Refusal::Source);
        }
        let mut applications = parts
            .kernels
            .iter()
            .filter(|application| matches!(application.kernel, Kernel::BorrowedView { .. }));
        let view = applications.next().ok_or(Refusal::Source)?;
        let Some((view_source, view_body)) = &view.body else {
            return Err(Refusal::Source);
        };
        if applications.next().is_some()
            || *view_source != self.accessor
            || tokens(&**view_body) != self.body
        {
            return Err(Refusal::Source);
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum ProtocolPort {
    Receiver,
    Return,
    Argument(usize),
    CallbackInput,
    CallbackResult,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Kernel {
    FixedTransfers {
        calls: Count,
        representations: Vec<LayoutOperand>,
    },
    Primitive {
        calls: Count,
    },
    OptionResult {
        calls: Count,
        representations: Vec<LayoutOperand>,
    },
    BorrowedView {
        calls: Count,
    },
    CloneKey {
        calls: Count,
    },
    VacantEntry {
        calls: Count,
    },
    Message {
        bytes: u64,
        calls: Count,
    },
    Push {
        per_scope: Count,
        scopes: Count,
        entry: Id,
    },
    Retain {
        calls: Count,
        impression: Id,
    },
    // The actual scalar/string child rules, not a second whole-owner price.
    TemporaryErrorDrop {
        owner: Id,
        calls: Count,
    },
    ErrorOwnTransfers {
        owner: Id,
        source: SourceAnchor,
        calls: Count,
    },
    JsonFieldView {
        owner: Id,
        calls: Count,
        source: Box<Ast<syn::ImplItemFn>>,
        plan: Box<Plan>,
        return_covered_by: LayoutOperand,
    },
    Environment {
        fields_upper: u64,
        calls: Count,
        source: SourceAnchor,
        lexical: Vec<usize>,
        internal_handoffs: u64,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct KernelApplication {
    pub sources: Vec<OriginalCall>,
    pub body: Option<(SourceAnchor, Ast<syn::Block>)>,
    pub kernel: Kernel,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct OwnBody {
    pub source: SourceAnchor,
    pub body: Ast<syn::Block>,
    pub plan: Plan,
    pub populations: BTreeMap<Population, Count>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum DelegatedOwner {
    CatalogueRequired,
    CatalogueAvailable,
    NativeValidation,
    ClockCaller,
    JsonFieldView,
    ErrorConstructor,
    NativeExpiryEnvironment,
    NameView,
    RetainBody,
    // Rust constructors have their own source/representation protocol. They
    // are not an opaque library body inferred from the spelling Some/Ok/Err.
    FixedConstructor,
    EntryDefault,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct DelegatedCall {
    pub source: OriginalCall,
    pub owner: DelegatedOwner,
    pub population: Count,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum BodyRole {
    Admit,
    Retain,
    Error,
    View,
    JsonField,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct TypeBinding {
    pub receiver: Option<Ast<syn::Type>>,
    pub arguments: Vec<Ast<syn::Type>>,
    pub result: Ast<syn::Type>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CallBinding {
    pub call: OriginalCall,
    pub source: SourceAnchor,
    pub event: source_events::Site,
    pub population: Count,
    pub types: TypeBinding,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct RepresentationBinding {
    pub operand: LayoutOperand,
    pub rust_type: Ast<syn::Type>,
    // One whole representation; no nested overlapping field operands.
    pub covered_by: Vec<(SourceAnchor, usize, ProtocolPort)>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum ImplicitBoundary {
    // Own &self.0 plus standard Box<str> deref/coercion, never String R1.
    BoxStrBorrow {
        source: SourceAnchor,
        owner: Id,
        signature: Ast<syn::Signature>,
        receiver: Ast<syn::Type>,
        result: Ast<syn::Type>,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CallbackBinding {
    pub source: OriginalCall,
    pub argument: usize,
    pub expression: String,
    pub creation: Count,
    pub entries: Count,
    pub inputs: Vec<Ast<syn::Type>>,
    pub output: Ast<syn::Type>,
    // This source binding is a borrow/forward from retain_valid's F to
    // admit's exact closure, not a second callback body.
    pub forwards_to: Option<(OriginalCall, usize)>,
    pub environment_owned_by_native: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum DerivedCloneGap {
    CompilerElaborationNotRetained,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct DerivedCloneBinding {
    pub declaration: Ast<syn::ItemStruct>,
    pub semantic_body: Ast<syn::Block>,
    pub field: &'static str,
    pub field_type: Ast<syn::Type>,
    // Fieldwise semantics justify one Box<str> clone, not a guessed wrapper
    // H or an assertion about the compiler's unretained generated source.
    pub own_plan: Result<Plan, DerivedCloneGap>,
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CallerWorkParts {
    pub wrappers: WrapperScope,
    pub coverage: type_support::CallerCoverageOperands,
    pub ownership: Vec<SourceLifeRule>,
    pub key_declaration: Ast<syn::ItemStruct>,
    pub own: Vec<OwnBody>,
    pub kernels: Vec<KernelApplication>,
    pub delegates: Vec<DelegatedCall>,
    pub bindings: Vec<CallBinding>,
    pub representations: Vec<RepresentationBinding>,
    pub implicit_boundaries: Vec<ImplicitBoundary>,
    pub derived_clone: DerivedCloneBinding,
    pub admission: work::CallerAdmissionSource,
    pub callbacks: Vec<CallbackBinding>,
    pub retirement: retirement::CommonUpper,
}

struct CheckedBody {
    role: BodyRole,
    source: SourceAnchor,
    body: Ast<syn::Block>,
    calls: Vec<OriginalCall>,
    identity: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct LocalConsumption {
    pub delegate: DelegatedCall,
    pub body: Option<SourceAnchor>,
    pub kernel: Option<usize>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct ConsumptionReceipt {
    pub local: Vec<LocalConsumption>,
    // These are deliberately OPEN until the composition owner joins them to
    // its catalogue, Native preflight/expiry or required Clock-service term.
    pub external: Vec<DelegatedCall>,
    pub body_kernels: Vec<usize>,
}

impl ConsumptionReceipt {
    pub(in crate::schema_validation) fn contains(&self, call: &DelegatedCall) -> bool {
        let mut selected = self
            .local
            .iter()
            .map(|row| &row.delegate)
            .chain(&self.external)
            .filter(|row| **row == *call);
        selected.next().is_some() && selected.next().is_none()
    }
}

fn required_delegations(
    parts: &CallerWorkParts,
    bodies: &[CheckedBody],
) -> Result<Vec<DelegatedCall>, Refusal> {
    let mut expected = Vec::new();
    for body in bodies {
        let (plan, _) = inspect_body(body)?;
        let counts = populations(body, &plan)?;
        let events = plan
            .events
            .iter()
            .filter(|event| event.rule == source_events::Rule::Call);
        for (original, event) in body.calls.iter().zip(events) {
            let Some(owner) = delegated_owner(body.role, original.ordinal) else {
                continue;
            };
            if owner == DelegatedOwner::JsonFieldView {
                continue;
            }
            let population = counts
                .get(&event.population)
                .ok_or(Refusal::Population)?
                .clone();
            if owner == DelegatedOwner::NativeValidation {
                expected.push(DelegatedCall {
                    source: original.clone(),
                    owner: DelegatedOwner::NativeExpiryEnvironment,
                    population: population.clone(),
                });
            }
            expected.push(DelegatedCall {
                source: original.clone(),
                owner,
                population,
            });
        }
    }
    expected.push(
        required_json_constructor(parts)
            .inspect_err(|_error| work::source_refusal("caller/json_constructor", None))?,
    );
    if expected.len() != parts.delegates.len()
        || expected.iter().any(|row| {
            parts
                .delegates
                .iter()
                .filter(|actual| *actual == row)
                .count()
                != 1
        })
    {
        return Err(Refusal::Source);
    }
    Ok(expected)
}

fn required_json_constructor(parts: &CallerWorkParts) -> Result<DelegatedCall, Refusal> {
    let mut methods = parts.kernels.iter().filter_map(|row| match &row.kernel {
        Kernel::JsonFieldView {
            source,
            plan,
            calls,
            ..
        } => Some((source, plan, calls)),
        Kernel::FixedTransfers { .. }
        | Kernel::Primitive { .. }
        | Kernel::OptionResult { .. }
        | Kernel::BorrowedView { .. }
        | Kernel::CloneKey { .. }
        | Kernel::VacantEntry { .. }
        | Kernel::Message { .. }
        | Kernel::Push { .. }
        | Kernel::Retain { .. }
        | Kernel::TemporaryErrorDrop { .. }
        | Kernel::ErrorOwnTransfers { .. }
        | Kernel::Environment { .. } => None,
    });
    let (method, plan, calls) = methods.next().ok_or(Refusal::Source)?;
    if methods.next().is_some() || *calls != Count::PopulationAxis(PopulationAxis::Predicates) {
        return Err(Refusal::Source);
    }
    let anchor = SourceAnchor::json_field_view();
    let originals = parts
        .bindings
        .iter()
        .filter(|row| row.source == anchor)
        .map(|row| row.call.clone())
        .collect::<Vec<_>>();
    // Coordinator method identities include the instantiated self type;
    // the caller anchor is a source selector, not that method's census key.
    let identity = originals.first().ok_or(Refusal::Source)?.function.clone();
    let body = CheckedBody {
        role: BodyRole::JsonField,
        source: anchor,
        body: method.block.clone().into(),
        calls: originals,
        identity,
    };
    let (original, _) = inspect_body(&body)?;
    if original != **plan || body.calls.len() != 1 {
        return Err(Refusal::Source);
    }
    let call = body.calls.first().ok_or(Refusal::Source)?;
    typed_role(BodyRole::JsonField, call)?;
    Ok(DelegatedCall {
        source: call.clone(),
        owner: DelegatedOwner::FixedConstructor,
        population: calls.clone(),
    })
}

fn delegation_sum(delegates: &[DelegatedCall], owner: &DelegatedOwner) -> Result<Count, Refusal> {
    let calls = delegates
        .iter()
        .filter(|row| &row.owner == owner)
        .map(|row| row.population.clone())
        .collect::<Vec<_>>();
    if calls.is_empty() {
        return Err(Refusal::Population);
    }
    Ok(Count::Add(calls))
}

fn required_own_body<'a>(
    parts: &'a CallerWorkParts,
    body: &CheckedBody,
    plan: &Plan,
    delegates: &[DelegatedCall],
) -> Result<&'a OwnBody, Refusal> {
    let mut selected = parts.own.iter().filter(|row| row.source == body.source);
    let retained = selected.next().ok_or(Refusal::Source)?;
    let mut counts = populations(body, plan)?;
    for count in counts.values_mut() {
        if *count == Count::PopulationAxis(PopulationAxis::Errors) {
            *count = delegation_sum(delegates, &DelegatedOwner::ErrorConstructor)?;
        }
        if *count == Count::PopulationAxis(PopulationAxis::Views) {
            *count = delegation_sum(delegates, &DelegatedOwner::NameView)?;
        }
    }
    if selected.next().is_some()
        || retained.body != body.body
        || &retained.plan != plan
        || retained.populations != counts
    {
        return Err(Refusal::Source);
    }
    Ok(retained)
}

fn unique_kernel(
    parts: &CallerWorkParts,
    predicate: impl Fn(&KernelApplication) -> bool,
) -> Result<usize, Refusal> {
    let mut selected = parts
        .kernels
        .iter()
        .enumerate()
        .filter(|(_, row)| predicate(row));
    let (index, _) = selected.next().ok_or(Refusal::Source)?;
    if selected.next().is_some() {
        return Err(Refusal::Source);
    }
    Ok(index)
}

fn required_body_kernel(
    parts: &CallerWorkParts,
    body: &CheckedBody,
    expected: &Kernel,
) -> Result<usize, Refusal> {
    unique_kernel(parts, |row| {
        row.sources.is_empty()
            && row
                .body
                .as_ref()
                .is_some_and(|(anchor, syntax)| *anchor == body.source && syntax == &body.body)
            && &row.kernel == expected
    })
}

fn required_callback_kernels(
    parts: &CallerWorkParts,
    body: &CheckedBody,
    native: &work::closure_env::NativeClosureWork,
) -> Result<Vec<usize>, Refusal> {
    let (plan, facts) = inspect_body(body)?;
    let counts = populations(body, &plan)?;
    let callbacks = callback_bindings(body, &plan, &counts)?;
    for callback in &callbacks {
        if parts
            .callbacks
            .iter()
            .filter(|row| *row == callback)
            .count()
            != 1
        {
            return Err(Refusal::Source);
        }
    }
    let mut used = Vec::new();
    for region in &plan.regions {
        let Population::Callback(site) = &region.population else {
            continue;
        };
        let role = callback_role(body, &region.expression)?;
        let mut syntax = facts
            .closures
            .iter()
            .filter(|closure| tokens(*closure) == region.expression);
        let closure = syntax.next().ok_or(Refusal::Source)?;
        if syntax.next().is_some() {
            return Err(Refusal::Source);
        }
        if role == CallbackRole::Clock {
            check_native_expiry(body, closure, native)?;
            continue;
        }
        let parent = region.parent.as_ref().ok_or(Refusal::Population)?;
        let kernel = Kernel::Environment {
            fields_upper: capture_upper(body.role, closure)?,
            calls: counts.get(parent).ok_or(Refusal::Population)?.clone(),
            source: body.source,
            lexical: site.lexical.clone(),
            internal_handoffs: 4,
        };
        used.push(required_body_kernel(parts, body, &kernel)?);
    }
    if used.len()
        != callbacks
            .iter()
            .filter(|row| !row.environment_owned_by_native)
            .count()
    {
        return Err(Refusal::Source);
    }
    Ok(used)
}

fn required_intrinsic_kernel(
    parts: &CallerWorkParts,
    body: &CheckedBody,
    delegates: &[DelegatedCall],
) -> Result<Option<usize>, Refusal> {
    let kernel = match body.role {
        BodyRole::Error => {
            let mut owners = parts
                .retirement
                .applications()
                .iter()
                .filter(|row| row.root == retirement::Root::ErrorTemporary);
            let owner = owners.next().ok_or(Refusal::Source)?;
            if owners.next().is_some() {
                return Err(Refusal::Source);
            }
            Kernel::ErrorOwnTransfers {
                owner: owner.owner.clone(),
                source: body.source,
                calls: delegation_sum(delegates, &DelegatedOwner::ErrorConstructor)?,
            }
        }
        BodyRole::View => Kernel::BorrowedView {
            calls: delegation_sum(delegates, &DelegatedOwner::NameView)?,
        },
        BodyRole::Admit | BodyRole::Retain | BodyRole::JsonField => return Ok(None),
    };
    required_body_kernel(parts, body, &kernel).map(Some)
}

fn body_by_role(bodies: &[CheckedBody], role: BodyRole) -> Result<&CheckedBody, Refusal> {
    let mut selected = bodies.iter().filter(|body| body.role == role);
    let body = selected.next().ok_or(Refusal::Source)?;
    if selected.next().is_some() {
        return Err(Refusal::Source);
    }
    Ok(body)
}

fn local_consumption(
    parts: &CallerWorkParts,
    bodies: &[CheckedBody],
    delegate: &DelegatedCall,
    message_bytes: u64,
) -> Result<Option<LocalConsumption>, Refusal> {
    let mut consumed = LocalConsumption {
        delegate: delegate.clone(),
        body: None,
        kernel: None,
    };
    match delegate.owner {
        DelegatedOwner::EntryDefault => {
            consumed.kernel = Some(unique_kernel(parts, |row| {
                matches!(&row.kernel, Kernel::VacantEntry { calls } if calls == &delegate.population)
                    && row.sources.len() == 1
                    && row.sources.first().is_some_and(|call| {
                        delegate.source.receiver.as_ref() == Some(&call.expression)
                    })
            })?);
        }
        DelegatedOwner::ErrorConstructor => {
            let body = body_by_role(bodies, BodyRole::Error)?;
            let calls = delegation_sum(&parts.delegates, &DelegatedOwner::ErrorConstructor)?;
            consumed.body = Some(body.source);
            consumed.kernel = Some(unique_kernel(parts, |row| {
                row.sources == body.calls
                    && matches!(&row.kernel, Kernel::Message { bytes, calls: count }
                    if *bytes == message_bytes && *count == calls)
            })?);
        }
        DelegatedOwner::RetainBody => {
            let body = body_by_role(bodies, BodyRole::Retain)?;
            let original = parts
                .own
                .iter()
                .find(|row| row.source == body.source)
                .ok_or(Refusal::Source)?;
            if original
                .populations
                .get(&Population::Function(body.identity.clone()))
                != Some(&delegate.population)
            {
                return Err(Refusal::Population);
            }
            consumed.body = Some(body.source);
        }
        DelegatedOwner::NameView => {
            let body = body_by_role(bodies, BodyRole::View)?;
            let kernel = Kernel::BorrowedView {
                calls: delegation_sum(&parts.delegates, &DelegatedOwner::NameView)?,
            };
            consumed.body = Some(body.source);
            consumed.kernel = Some(required_body_kernel(parts, body, &kernel)?);
        }
        DelegatedOwner::FixedConstructor => {
            consumed.kernel = Some(unique_kernel(parts, |row| {
                matches!(&row.kernel, Kernel::JsonFieldView { plan, calls, .. }
                    if calls == &delegate.population && plan.events.iter().any(|event|
                        event.rule == source_events::Rule::Call
                            && event.site.function == delegate.source.function
                            && event.expression == delegate.source.expression))
            })?);
        }
        DelegatedOwner::CatalogueRequired
        | DelegatedOwner::CatalogueAvailable
        | DelegatedOwner::NativeValidation
        | DelegatedOwner::ClockCaller
        | DelegatedOwner::NativeExpiryEnvironment => return Ok(None),
        DelegatedOwner::JsonFieldView => return Err(Refusal::Source),
    }
    Ok(Some(consumed))
}

pub(in crate::schema_validation) fn check_consumption(
    parts: &CallerWorkParts,
    caller: &CallerInspection,
    native: &work::closure_env::NativeClosureWork,
) -> Result<ConsumptionReceipt, Refusal> {
    let bodies = checked_sources(caller)?;
    let delegates = required_delegations(parts, &bodies)
        .inspect_err(|_error| work::source_refusal("caller/required_delegations", None))?;
    if bodies.len() != parts.own.len() {
        return Err(Refusal::Source);
    }
    let mut body_kernels = Vec::new();
    for body in &bodies {
        let (plan, _) = inspect_body(body)?;
        required_own_body(parts, body, &plan, &delegates).inspect_err(|_error| {
            work::source_refusal("caller/own_body", Some((&body.identity, "-")));
        })?;
        body_kernels.extend(required_callback_kernels(parts, body, native).inspect_err(
            |_error| work::source_refusal("caller/callback_kernels", Some((&body.identity, "-"))),
        )?);
        if let Some(index) =
            required_intrinsic_kernel(parts, body, &delegates).inspect_err(|_error| {
                work::source_refusal("caller/intrinsic_kernel", Some((&body.identity, "-")));
            })?
        {
            body_kernels.push(index);
        }
    }
    if body_kernels.iter().collect::<BTreeSet<_>>().len() != body_kernels.len()
        || parts
            .kernels
            .iter()
            .filter(|row| row.sources.is_empty())
            .count()
            != body_kernels.len()
    {
        work::source_refusal("caller/body_kernel_membership", None);
        return Err(Refusal::Source);
    }
    let message_bytes = caller
        .storage_source()
        .map_err(|_storage_error| Refusal::Source)?
        .fixed_messages()
        .iter()
        .map(|(_, bytes)| *bytes)
        .max()
        .ok_or(Refusal::Source)?;
    let mut result = ConsumptionReceipt {
        local: Vec::new(),
        external: Vec::new(),
        body_kernels,
    };
    for delegate in &delegates {
        if let Some(local) = local_consumption(parts, &bodies, delegate, message_bytes)
            .inspect_err(|_error| {
                work::source_refusal(
                    "caller/local_consumption",
                    Some((&delegate.source.function, &delegate.source.expression)),
                );
            })?
        {
            result.local.push(local);
        } else {
            result.external.push(delegate.clone());
        }
    }
    Ok(result)
}

#[cfg(test)]
pub(in crate::schema_validation::report) fn assert_consumption_controls(
    parts: &mut CallerWorkParts,
    caller: &CallerInspection,
    native: &work::closure_env::NativeClosureWork,
) {
    let original = check_consumption(parts, caller, native).unwrap();
    for index in &original.body_kernels {
        let removed = parts.kernels.remove(*index);
        assert_eq!(
            check_consumption(parts, caller, native),
            Err(Refusal::Source)
        );
        parts.kernels.insert(*index, removed);
        let duplicate = parts.kernels[*index].clone();
        parts.kernels.push(duplicate);
        assert_eq!(
            check_consumption(parts, caller, native),
            Err(Refusal::Source)
        );
        assert!(parts.kernels.pop().is_some());
        let old = mem::replace(
            &mut parts.kernels[*index].kernel,
            Kernel::Primitive {
                calls: Count::Literal(0),
            },
        );
        assert_eq!(
            check_consumption(parts, caller, native),
            Err(Refusal::Source)
        );
        parts.kernels[*index].kernel = old;
        assert_eq!(
            check_consumption(parts, caller, native),
            Ok(original.clone())
        );
    }
    for index in 0..parts.delegates.len() {
        let removed = parts.delegates.remove(index);
        assert_eq!(
            check_consumption(parts, caller, native),
            Err(Refusal::Source)
        );
        parts.delegates.insert(index, removed);
        parts.delegates.push(parts.delegates[index].clone());
        assert_eq!(
            check_consumption(parts, caller, native),
            Err(Refusal::Source)
        );
        assert!(parts.delegates.pop().is_some());
        let old = mem::replace(
            &mut parts.delegates[index].owner,
            DelegatedOwner::JsonFieldView,
        );
        assert_eq!(
            check_consumption(parts, caller, native),
            Err(Refusal::Source)
        );
        parts.delegates[index].owner = old;
    }
    assert_eq!(check_consumption(parts, caller, native), Ok(original));
}

fn checked_sources(caller: &CallerInspection) -> Result<Vec<CheckedBody>, Refusal> {
    let admission = caller
        .admission_stack_source()
        .map_err(|_error| Refusal::Source)?;
    let source = caller.storage_source().map_err(|_error| Refusal::Source)?;
    let mut retain = None;
    let mut error = None;
    for rule in source.rules() {
        match rule {
            SourceLifeRule::RetainDriver { call, .. } => {
                if retain.replace(call.source()).is_some() {
                    return Err(Refusal::Source);
                }
            }
            SourceLifeRule::ErrorTransfer { message, .. } => {
                if error.is_some_and(|original| original != message.source()) {
                    return Err(Refusal::Source);
                }
                error = Some(message.source());
            }
            SourceLifeRule::VacantReportingEntry { .. }
            | SourceLifeRule::RequestBorrow { .. }
            | SourceLifeRule::ScopedRequestOwner { .. }
            | SourceLifeRule::NativeExpiryBorrow { .. }
            | SourceLifeRule::ReportingHandoff { .. } => {}
        }
    }
    let mut bodies = Vec::new();
    for (role, anchor) in [
        (BodyRole::Admit, admission.source),
        (BodyRole::Retain, retain.ok_or(Refusal::Source)?),
        (BodyRole::Error, error.ok_or(Refusal::Source)?),
        (BodyRole::View, admission.accessor_source),
    ] {
        let (body, calls) = caller
            .checked_work_body(anchor)
            .map_err(|_error| Refusal::Source)?;
        bodies.push(CheckedBody {
            role,
            source: anchor,
            body: body.clone().into(),
            calls: calls.to_vec(),
            identity: anchor.function_identity(),
        });
    }
    Ok(bodies)
}

#[derive(Default)]
struct SourceFacts {
    profiles: Profiles,
    calls: Vec<syn::Expr>,
    closures: Vec<syn::ExprClosure>,
    invalid: bool,
}

impl VisitMut for SourceFacts {
    fn visit_expr_call_mut(&mut self, i: &mut syn::ExprCall) {
        self.calls.push(syn::Expr::Call(i.clone()));
        visit_mut::visit_expr_call_mut(self, i);
    }
    fn visit_expr_method_call_mut(&mut self, i: &mut syn::ExprMethodCall) {
        self.calls.push(syn::Expr::MethodCall(i.clone()));
        visit_mut::visit_expr_method_call_mut(self, i);
    }
    fn visit_expr_closure_mut(&mut self, i: &mut syn::ExprClosure) {
        self.closures.push(i.clone());
        visit_mut::visit_expr_closure_mut(self, i);
    }
    fn visit_expr_match_mut(&mut self, i: &mut syn::ExprMatch) {
        if matches!(tokens(&i.expr).as_str(), "result" | "reason" | "self") {
            self.profiles.tests.insert(tokens(i), TestProfile::FixedTag);
        } else {
            self.invalid = true;
        }
        visit_mut::visit_expr_match_mut(self, i);
    }
    fn visit_expr_binary_mut(&mut self, i: &mut syn::ExprBinary) {
        let scalar = [
            "ctx . schema_scratch_bytes >= NATIVE_SCHEMA_SCRATCH_BYTES",
            "ctx . schema_scratch_bytes < NATIVE_SCHEMA_SCRATCH_BYTES",
            "ctx . clock . now_monotonic () >= tmax . deadline . deadline_at",
        ];
        let profile = if matches!(i.op, syn::BinOp::And(_) | syn::BinOp::Or(_)) {
            TestProfile::Boolean
        } else if matches!(i.op, syn::BinOp::Ge(_) | syn::BinOp::Lt(_))
            && scalar.contains(&tokens(i).as_str())
        {
            TestProfile::Scalar
        } else {
            self.invalid = true;
            return;
        };
        self.profiles.tests.insert(tokens(i), profile);
        visit_mut::visit_expr_binary_mut(self, i);
    }
    fn visit_expr_unary_mut(&mut self, i: &mut syn::ExprUnary) {
        if matches!(i.op, syn::UnOp::Not(_)) {
            self.profiles.tests.insert(tokens(i), TestProfile::Boolean);
        } else {
            self.invalid = true;
        }
        visit_mut::visit_expr_unary_mut(self, i);
    }
    fn visit_item_mut(&mut self, _item: &mut syn::Item) {
        self.invalid = true;
    }
}

fn inspect_body(body: &CheckedBody) -> Result<(Plan, SourceFacts), Refusal> {
    let mut facts = SourceFacts::default();
    facts.visit_block_mut(&mut body.body.clone().into_syntax());
    if facts.invalid || facts.calls.len() != body.calls.len() {
        return Err(Refusal::Source);
    }
    let identity = body.identity.clone();
    for (ordinal, (syntax, original)) in facts.calls.iter().zip(&body.calls).enumerate() {
        check_call(&identity, ordinal, syntax, original)?;
    }
    let plan = source_events::inspect(
        &identity,
        body.body.stmts.iter().enumerate(),
        &facts.profiles,
    )
    .map_err(|_error| Refusal::Source)?;
    let events = plan
        .events
        .iter()
        .filter(|event| event.rule == source_events::Rule::Call)
        .collect::<Vec<_>>();
    if events.len() != body.calls.len() || events.len() != plan.opaque_entries.len() {
        return Err(Refusal::Source);
    }
    for ((event, original), opaque) in events.iter().zip(&body.calls).zip(&plan.opaque_entries) {
        if event.expression != original.expression || event.site != *opaque {
            return Err(Refusal::Source);
        }
    }
    Ok((plan, facts))
}

fn check_call(
    function: &str,
    ordinal: usize,
    syntax: &syn::Expr,
    original: &OriginalCall,
) -> Result<(), Refusal> {
    let (callee, receiver, arguments) = if let syn::Expr::Call(value) = syntax
        && matches!(value.func.as_ref(), syn::Expr::Path(path) if path.qself.is_none())
    {
        (
            tokens(&value.func),
            None,
            value.args.iter().map(tokens).collect::<Vec<_>>(),
        )
    } else if let syn::Expr::MethodCall(value) = syntax
        && value.turbofish.is_none()
    {
        (
            value.method.to_string(),
            Some(tokens(&value.receiver)),
            value.args.iter().map(tokens).collect(),
        )
    } else {
        return Err(Refusal::UnknownCall(Box::new(original.clone())));
    };
    if original.function != function
        || original.ordinal != ordinal
        || original.expression != tokens(syntax)
        || original.callee != callee
        || original.receiver != receiver
        || original.arguments != arguments
    {
        return Err(Refusal::Source);
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CallbackRole {
    Validation,
    Clock,
    Predicate,
    Extension,
}

fn callback_role(body: &CheckedBody, expression: &str) -> Result<CallbackRole, Refusal> {
    let candidates = match body.role {
        BodyRole::Admit => vec![
            (10, 2, CallbackRole::Validation),
            (11, 3, CallbackRole::Clock),
        ],
        BodyRole::Retain => vec![
            (0, 0, CallbackRole::Predicate),
            (3, 0, CallbackRole::Extension),
        ],
        BodyRole::Error | BodyRole::View | BodyRole::JsonField => return Err(Refusal::Source),
    };
    let mut found = None;
    for (ordinal, argument, role) in candidates {
        let call = body.calls.get(ordinal).ok_or(Refusal::Source)?;
        if call.arguments.get(argument).map(String::as_str) == Some(expression)
            && found.replace(role).is_some()
        {
            return Err(Refusal::Source);
        }
    }
    found.ok_or(Refusal::Source)
}

fn populations(body: &CheckedBody, plan: &Plan) -> Result<BTreeMap<Population, Count>, Refusal> {
    let mut populations = BTreeMap::new();
    for region in &plan.regions {
        let count = match &region.population {
            Population::Function(_) => Count::PopulationAxis(match body.role {
                BodyRole::Admit | BodyRole::Retain => PopulationAxis::Scopes,
                BodyRole::Error => PopulationAxis::Errors,
                BodyRole::View => PopulationAxis::Views,
                BodyRole::JsonField => PopulationAxis::Predicates,
            }),
            Population::Callback(_) => {
                Count::PopulationAxis(match callback_role(body, &region.expression)? {
                    CallbackRole::Validation => PopulationAxis::Native,
                    CallbackRole::Clock => PopulationAxis::Clock,
                    CallbackRole::Predicate | CallbackRole::Extension => PopulationAxis::Predicates,
                })
            }
            Population::LoopBody(_) | Population::LoopTest(_) => return Err(Refusal::Population),
        };
        if populations
            .insert(region.population.clone(), count)
            .is_some()
        {
            return Err(Refusal::Population);
        }
    }
    Ok(populations)
}

fn ast_type(value: syn::Type) -> Ast<syn::Type> {
    value.into()
}

fn type_binding(
    receiver: Option<syn::Type>,
    arguments: Vec<syn::Type>,
    result: syn::Type,
) -> TypeBinding {
    TypeBinding {
        receiver: receiver.map(Into::into),
        arguments: arguments.into_iter().map(Into::into).collect(),
        result: result.into(),
    }
}

fn typed_role(role: BodyRole, call: &OriginalCall) -> Result<TypeBinding, Refusal> {
    match role {
        BodyRole::Admit => admit_type(call),
        BodyRole::Retain => retain_type(call),
        BodyRole::Error
            if call.ordinal == 0
                && call.callee == "into"
                && call.receiver.as_deref() == Some("message") =>
        {
            Ok(type_binding(
                Some(syn::parse_quote!(&str)),
                vec![],
                syn::parse_quote!(String),
            ))
        }
        BodyRole::JsonField
            if call.ordinal == 0 && call.callee == "Some" && call.receiver.is_none() =>
        {
            Ok(type_binding(
                None,
                vec![syn::parse_quote!(&Value)],
                syn::parse_quote!(Option<&Value>),
            ))
        }
        BodyRole::Error | BodyRole::View | BodyRole::JsonField => {
            Err(Refusal::UnknownCall(Box::new(call.clone())))
        }
    }
}

fn admit_type(call: &OriginalCall) -> Result<TypeBinding, Refusal> {
    match call.ordinal {
        0..=6 => admit_reporting_type(call),
        7..=14 => admit_validation_type(call),
        _ => Err(Refusal::UnknownCall(Box::new(call.clone()))),
    }
}

fn admit_reporting_type(call: &OriginalCall) -> Result<TypeBinding, Refusal> {
    Ok(
        match (call.ordinal, call.callee.as_str(), call.receiver.as_deref()) {
            (0, "native_schema_required", None) | (2, "native_schema_available", None) => {
                type_binding(None, vec![syn::parse_quote!(&str)], syn::parse_quote!(bool))
            }
            (1 | 3, "as_str", Some("pbr . base")) => type_binding(
                Some(syn::parse_quote!(&BidderName)),
                vec![],
                syn::parse_quote!(&str),
            ),
            (4, "or_default", Some(_)) => type_binding(
                Some(syn::parse_quote!(
                    std::collections::btree_map::Entry<'_, BidderName, Vec<ErrorEntry>>
                )),
                vec![],
                syn::parse_quote!(&mut Vec<ErrorEntry>),
            ),
            (5, "entry", Some("out . bidder_pre_errors")) => type_binding(
                Some(
                    syn::parse_quote!(&mut std::collections::BTreeMap<BidderName, Vec<ErrorEntry>>),
                ),
                vec![syn::parse_quote!(BidderName)],
                syn::parse_quote!(
                    std::collections::btree_map::Entry<'_, BidderName, Vec<ErrorEntry>>
                ),
            ),
            (6, "clone", Some("pbr . bidder")) => type_binding(
                Some(syn::parse_quote!(&BidderName)),
                vec![],
                syn::parse_quote!(BidderName),
            ),
            _ => return Err(Refusal::UnknownCall(Box::new(call.clone()))),
        },
    )
}

fn admit_validation_type(call: &OriginalCall) -> Result<TypeBinding, Refusal> {
    Ok(
        match (call.ordinal, call.callee.as_str(), call.receiver.as_deref()) {
            (7, "is_none", Some("ctx . projection_reservation")) => type_binding(
                Some(syn::parse_quote!(&Option<&Reservation<'_>>)),
                vec![],
                syn::parse_quote!(bool),
            ),
            (8, "push", Some("errors")) => type_binding(
                Some(syn::parse_quote!(&mut Vec<ErrorEntry>)),
                vec![syn::parse_quote!(ErrorEntry)],
                syn::parse_quote!(()),
            ),
            (9, "error", None) => type_binding(
                None,
                vec![syn::parse_quote!(NativeSchemaError)],
                syn::parse_quote!(ErrorEntry),
            ),
            (10, "retain_valid", None) => type_binding(
                None,
                vec![
                    syn::parse_quote!(&mut BidRequest),
                    syn::parse_quote!(&mut Vec<ErrorEntry>),
                    syn::parse_quote!(F),
                ],
                syn::parse_quote!(()),
            ),
            (11, "validate_native_parameters", None) => type_binding(
                None,
                vec![
                    syn::parse_quote!(&str),
                    syn::parse_quote!(&Value),
                    syn::parse_quote!(&mut SchemaWorkBudget),
                    syn::parse_quote!(F),
                ],
                syn::parse_quote!(Result<(), NativeSchemaError>),
            ),
            (13, "now_monotonic", Some("ctx . clock")) => type_binding(
                Some(syn::parse_quote!(&dyn Clock)),
                vec![],
                syn::parse_quote!(MonotonicInstant),
            ),
            (14, "is_empty", Some("pbr . request . imp")) => type_binding(
                Some(syn::parse_quote!(&Vec<Imp>)),
                vec![],
                syn::parse_quote!(bool),
            ),
            (12, "as_str", Some("pbr . base")) => type_binding(
                Some(syn::parse_quote!(&BidderName)),
                vec![],
                syn::parse_quote!(&str),
            ),
            _ => return Err(Refusal::UnknownCall(Box::new(call.clone()))),
        },
    )
}

fn retain_type(call: &OriginalCall) -> Result<TypeBinding, Refusal> {
    Ok(
        match (call.ordinal, call.callee.as_str(), call.receiver.as_deref()) {
            (0, "retain", Some("request . imp")) => type_binding(
                Some(syn::parse_quote!(&mut Vec<Imp>)),
                vec![syn::parse_quote!(F)],
                syn::parse_quote!(()),
            ),
            (1, "and_then", Some(_)) => type_binding(
                Some(syn::parse_quote!(Result<&Value, NativeSchemaError>)),
                vec![syn::parse_quote!(&mut F)],
                syn::parse_quote!(Result<(), NativeSchemaError>),
            ),
            (2, "ok_or", Some(_)) => type_binding(
                Some(syn::parse_quote!(Option<&Value>)),
                vec![syn::parse_quote!(NativeSchemaError)],
                syn::parse_quote!(Result<&Value, NativeSchemaError>),
            ),
            (3, "and_then", Some(_)) => type_binding(
                Some(syn::parse_quote!(Option<&ImpExt>)),
                vec![syn::parse_quote!(F)],
                syn::parse_quote!(Option<&Value>),
            ),
            (4, "as_ref", Some("imp . ext")) => type_binding(
                Some(syn::parse_quote!(&Option<ImpExt>)),
                vec![],
                syn::parse_quote!(Option<&ImpExt>),
            ),
            (5, "as_ref", Some("ext . bidder")) => type_binding(
                Some(syn::parse_quote!(&JsonField<Value>)),
                vec![],
                syn::parse_quote!(Option<&Value>),
            ),
            (6, "push", Some("errors")) => type_binding(
                Some(syn::parse_quote!(&mut Vec<ErrorEntry>)),
                vec![syn::parse_quote!(ErrorEntry)],
                syn::parse_quote!(()),
            ),
            (7, "error", None) => type_binding(
                None,
                vec![syn::parse_quote!(NativeSchemaError)],
                syn::parse_quote!(ErrorEntry),
            ),
            _ => return Err(Refusal::UnknownCall(Box::new(call.clone()))),
        },
    )
}

fn representation(
    source: SourceAnchor,
    call: &OriginalCall,
    port: ProtocolPort,
    ty: &Ast<syn::Type>,
    bindings: &mut Vec<RepresentationBinding>,
) -> LayoutOperand {
    let operand = LayoutOperand::SourceProtocol {
        source,
        ordinal: call.ordinal,
        port,
    };
    bindings.push(RepresentationBinding {
        operand: operand.clone(),
        rust_type: ty.clone(),
        covered_by: vec![(source, call.ordinal, port)],
    });
    operand
}

#[derive(Clone, Copy)]
struct KernelOwners<'a> {
    entry: &'a Id,
    impression: &'a Id,
    message_bytes: u64,
}

fn delegated_owner(role: BodyRole, ordinal: usize) -> Option<DelegatedOwner> {
    match (role, ordinal) {
        (BodyRole::Admit, 0) => Some(DelegatedOwner::CatalogueRequired),
        (BodyRole::Admit, 2) => Some(DelegatedOwner::CatalogueAvailable),
        (BodyRole::Admit, 1 | 3 | 12) => Some(DelegatedOwner::NameView),
        (BodyRole::Admit, 4) => Some(DelegatedOwner::EntryDefault),
        (BodyRole::Admit, 9) | (BodyRole::Retain, 7) => Some(DelegatedOwner::ErrorConstructor),
        (BodyRole::Admit, 10) => Some(DelegatedOwner::RetainBody),
        (BodyRole::Admit, 11) => Some(DelegatedOwner::NativeValidation),
        (BodyRole::Admit, 13) => Some(DelegatedOwner::ClockCaller),
        (BodyRole::Retain, 5) => Some(DelegatedOwner::JsonFieldView),
        (BodyRole::JsonField, 0) => Some(DelegatedOwner::FixedConstructor),
        _ => None,
    }
}

fn option_result_kernel(
    body: &CheckedBody,
    call: &OriginalCall,
    population: Count,
    types: &TypeBinding,
    representations: &mut Vec<RepresentationBinding>,
) -> Result<Kernel, Refusal> {
    let receiver = types.receiver.as_ref().ok_or(Refusal::Type)?;
    let mut operands = vec![
        representation(
            body.source,
            call,
            ProtocolPort::Receiver,
            receiver,
            representations,
        ),
        representation(
            body.source,
            call,
            ProtocolPort::Return,
            &types.result,
            representations,
        ),
    ];
    if body.role == BodyRole::Retain && call.ordinal == 2 {
        operands.push(representation(
            body.source,
            call,
            ProtocolPort::Argument(0),
            types.arguments.first().ok_or(Refusal::Type)?,
            representations,
        ));
    }
    if body.role == BodyRole::Retain && call.ordinal == 3 {
        let input: Ast<syn::Type> = ast_type(syn::parse_quote!(&ImpExt));
        operands.push(representation(
            body.source,
            call,
            ProtocolPort::CallbackInput,
            &input,
            representations,
        ));
        // Option<&Value> is returned by this callback directly into the
        // adapter result: one representation/requirement, not two.
        let last = representations
            .iter_mut()
            .find(|binding| {
                binding.operand
                    == LayoutOperand::SourceProtocol {
                        source: body.source,
                        ordinal: call.ordinal,
                        port: ProtocolPort::Return,
                    }
            })
            .ok_or(Refusal::Type)?;
        last.covered_by
            .push((body.source, call.ordinal, ProtocolPort::CallbackResult));
    }
    Ok(Kernel::OptionResult {
        calls: population,
        representations: operands,
    })
}

fn application(
    body: &CheckedBody,
    call: &OriginalCall,
    population: Count,
    types: &TypeBinding,
    representations: &mut Vec<RepresentationBinding>,
    owners: KernelOwners<'_>,
) -> Result<Result<Kernel, DelegatedOwner>, Refusal> {
    let delegated = delegated_owner(body.role, call.ordinal);
    if let Some(owner) = delegated {
        return Ok(Err(owner));
    }
    let kernel = match (body.role, call.ordinal) {
        (BodyRole::Admit, 5) => Kernel::VacantEntry { calls: population },
        (BodyRole::Admit, 6) => Kernel::CloneKey { calls: population },
        (BodyRole::Admit, 8) | (BodyRole::Retain, 6) => Kernel::Push {
            per_scope: Count::Maximum(vec![
                Count::Literal(1),
                Count::PopulationAxis(PopulationAxis::Impressions),
            ]),
            scopes: Count::PopulationAxis(PopulationAxis::Scopes),
            entry: owners.entry.clone(),
        },
        (BodyRole::Retain, 0) => Kernel::Retain {
            calls: population,
            impression: owners.impression.clone(),
        },
        (BodyRole::Error, 0) => Kernel::Message {
            bytes: owners.message_bytes,
            calls: population,
        },
        (BodyRole::Admit, 14) => Kernel::Primitive { calls: population },
        (BodyRole::Admit, 7) | (BodyRole::Retain, 1..=4) => {
            option_result_kernel(body, call, population, types, representations)?
        }
        _ => return Err(Refusal::UnknownCall(Box::new(call.clone()))),
    };
    Ok(Ok(kernel))
}

fn join_pipeline_interfaces(projected: &mut Projection) -> Result<(), Refusal> {
    let mut retain = projected
        .bindings
        .iter()
        .filter(|binding| binding.call.ordinal == 0 && binding.call.callee == "retain");
    let source = retain.next().ok_or(Refusal::Source)?.source;
    if retain.next().is_some() {
        return Err(Refusal::Source);
    }
    for (producer, consumer) in [(4, 3), (3, 2), (2, 1)] {
        let child = projected
            .bindings
            .iter()
            .find(|binding| binding.source == source && binding.call.ordinal == producer)
            .ok_or(Refusal::Source)?;
        let parent = projected
            .bindings
            .iter()
            .find(|binding| binding.source == source && binding.call.ordinal == consumer)
            .ok_or(Refusal::Source)?;
        if parent.call.receiver.as_ref() != Some(&child.call.expression)
            || parent.types.receiver.as_ref() != Some(&child.types.result)
        {
            return Err(Refusal::Type);
        }
        let returned = LayoutOperand::SourceProtocol {
            source,
            ordinal: producer,
            port: ProtocolPort::Return,
        };
        let received = LayoutOperand::SourceProtocol {
            source,
            ordinal: consumer,
            port: ProtocolPort::Receiver,
        };
        let output = projected
            .representations
            .iter_mut()
            .find(|binding| binding.operand == returned)
            .ok_or(Refusal::Type)?;
        output
            .covered_by
            .push((source, consumer, ProtocolPort::Receiver));
        projected
            .representations
            .retain(|binding| binding.operand != received);
        for application in &mut projected.kernels {
            if let Kernel::OptionResult {
                representations, ..
            } = &mut application.kernel
            {
                representations.retain(|operand| *operand != received);
            }
        }
    }
    Ok(())
}

fn close_return_interface(
    body: &CheckedBody,
    calls: &[CallBinding],
    representations: &mut Vec<RepresentationBinding>,
    kernels: &mut Vec<KernelApplication>,
) -> Result<(), Refusal> {
    if body.role != BodyRole::Retain {
        return Ok(());
    }
    let binding = calls
        .iter()
        .find(|binding| binding.source == body.source && binding.call.ordinal == 1)
        .ok_or(Refusal::Source)?;
    let input_type = ast_type(syn::parse_quote!(&Value));
    let input = representation(
        body.source,
        &binding.call,
        ProtocolPort::CallbackInput,
        &input_type,
        representations,
    );
    let returned = representations
        .iter_mut()
        .find(|entry| {
            entry.operand
                == LayoutOperand::SourceProtocol {
                    source: body.source,
                    ordinal: 1,
                    port: ProtocolPort::Return,
                }
        })
        .ok_or(Refusal::Type)?;
    returned
        .covered_by
        .push((body.source, 1, ProtocolPort::CallbackResult));
    kernels.push(KernelApplication {
        sources: vec![binding.call.clone()],
        body: None,
        kernel: Kernel::FixedTransfers {
            calls: binding.population.clone(),
            representations: vec![input],
        },
    });
    Ok(())
}

struct CaptureFacts<'a> {
    roots: &'a [&'a str],
    bound: BTreeSet<String>,
    occurrences: u64,
    invalid: bool,
}

impl VisitMut for CaptureFacts<'_> {
    fn visit_expr_path_mut(&mut self, i: &mut syn::ExprPath) {
        let name = tokens(i);
        if i.qself.is_some() {
            self.invalid = true;
            return;
        }
        if self.roots.iter().any(|root| i.path.is_ident(root)) {
            if let Some(next) = self.occurrences.checked_add(1) {
                self.occurrences = next;
            } else {
                self.invalid = true;
            }
            return;
        }
        if !self.bound.contains(&name)
            && !matches!(
                name.as_str(),
                "true"
                    | "false"
                    | "None"
                    | "NativeSchemaError :: InvalidParameters"
                    | "NativeSchemaError :: Unavailable"
                    | "NativeSchemaError :: Resource"
                    | "NativeSchemaError :: Deadline"
            )
        {
            self.invalid = true;
        }
    }
    fn visit_expr_call_mut(&mut self, i: &mut syn::ExprCall) {
        // Function/constructor identity is checked against every original
        // call before captures are counted. Only arguments are free places.
        for argument in &mut i.args {
            self.visit_expr_mut(argument);
        }
    }
    fn visit_local_mut(&mut self, i: &mut syn::Local) {
        let Some(initializer) = &mut i.init else {
            self.invalid = true;
            return;
        };
        self.visit_expr_mut(&mut initializer.expr);
        self.visit_pat_mut(&mut i.pat);
    }
    fn visit_pat_ident_mut(&mut self, i: &mut syn::PatIdent) {
        self.bound.insert(i.ident.to_string());
        visit_mut::visit_pat_ident_mut(self, i);
    }
    fn visit_expr_closure_mut(&mut self, i: &mut syn::ExprClosure) {
        let before = self.bound.clone();
        for parameter in &mut i.inputs {
            self.visit_pat_mut(parameter);
        }
        self.visit_expr_mut(&mut i.body);
        self.bound = before;
    }
}

fn capture_upper(role: BodyRole, original: &syn::ExprClosure) -> Result<u64, Refusal> {
    let roots: &[&str] = match role {
        BodyRole::Admit => &["ctx", "pbr", "tmax", "out"],
        BodyRole::Retain => &["request", "errors", "validate"],
        BodyRole::Error | BodyRole::View | BodyRole::JsonField => &[],
    };
    let mut captures = CaptureFacts {
        roots,
        bound: BTreeSet::new(),
        occurrences: 0,
        invalid: false,
    };
    let mut syntax = original.clone();
    captures.visit_expr_closure_mut(&mut syntax);
    if captures.invalid {
        return Err(Refusal::Source);
    }
    Ok(captures.occurrences)
}

fn environment_kernels(
    body: &CheckedBody,
    facts: &SourceFacts,
    plan: &Plan,
    counts: &BTreeMap<Population, Count>,
    native: &work::closure_env::NativeClosureWork,
) -> Result<Vec<KernelApplication>, Refusal> {
    let mut applications = Vec::new();
    for region in &plan.regions {
        let Population::Callback(site) = &region.population else {
            continue;
        };
        let role = callback_role(body, &region.expression)?;
        let mut selected = facts
            .closures
            .iter()
            .filter(|closure| tokens(*closure) == region.expression);
        let original = selected.next().ok_or(Refusal::Source)?;
        if selected.next().is_some()
            || original.capture.is_some()
            || original.asyncness.is_some()
            || original.constness.is_some()
        {
            return Err(Refusal::Source);
        }
        if role == CallbackRole::Clock {
            check_native_expiry(body, original, native)?;
            // Original creation stays in this own AST plan; representation
            // transfer/final release already belong to Native's exact slot.
            continue;
        }
        let fields_upper = capture_upper(body.role, original)?;
        let parent = region.parent.as_ref().ok_or(Refusal::Population)?;
        let count = counts.get(parent).ok_or(Refusal::Population)?.clone();
        applications.push(KernelApplication {
            sources: Vec::new(),
            body: Some((body.source, body.body.clone())),
            kernel: Kernel::Environment {
                fields_upper,
                calls: count,
                source: body.source,
                lexical: site.lexical.clone(),
                internal_handoffs: 4,
            },
        });
    }
    Ok(applications)
}

fn check_native_expiry(
    body: &CheckedBody,
    closure: &syn::ExprClosure,
    native: &work::closure_env::NativeClosureWork,
) -> Result<(), Refusal> {
    let call = body.calls.get(11).ok_or(Refusal::NativeEnvironment)?;
    let counterpart = &native.expiry_call;
    if body.role != BodyRole::Admit
        || counterpart.function != "ExchangeSchema::admit"
        || call.function != body.source.function_identity()
        || call.ordinal != counterpart.ordinal
        || call.expression != counterpart.expression
        || call.callee != counterpart.callee
        || call.receiver != counterpart.receiver
        || call.arguments != counterpart.arguments
        || native.expiry_environment.identity.function != counterpart.function
        || native.expiry_environment.identity.ordinal != call.ordinal
        || native.expiry_environment.identity.argument != 3
        || native.expiry_environment.expression != tokens(closure)
    {
        return Err(Refusal::NativeEnvironment);
    }
    Ok(())
}

fn struct_field<'a>(
    owner: &Id,
    name: &str,
    nodes: &'a BTreeMap<Id, NominalRule>,
) -> Result<&'a Rule, Refusal> {
    let NominalRule::Struct(fields) = nodes.get(owner).ok_or(Refusal::Type)? else {
        return Err(Refusal::Type);
    };
    let mut selected = fields.iter().filter(|(field, _rule)| field == name);
    let (_, result) = selected.next().ok_or(Refusal::Type)?;
    if selected.next().is_some() {
        return Err(Refusal::Type);
    }
    Ok(result)
}

fn payload_owner(rule: &Rule) -> Result<&Id, Refusal> {
    match rule {
        Rule::Own(id) => Ok(id),
        Rule::Option(inner) | Rule::SizedBox(inner) => payload_owner(inner),
        Rule::Scalar
        | Rule::String
        | Rule::RawString
        | Rule::Value
        | Rule::Number
        | Rule::Vector(_)
        | Rule::TreeMap { .. } => Err(Refusal::Type),
    }
}

fn json_field_owner(impression: &Id, nodes: &BTreeMap<Id, NominalRule>) -> Result<Id, Refusal> {
    let extension = payload_owner(struct_field(impression, "ext", nodes)?)?;
    let field = payload_owner(struct_field(extension, "bidder", nodes)?)?;
    if !matches!(
        nodes.get(field),
        Some(NominalRule::JsonField {
            payload: Rule::Value
        })
    ) {
        return Err(Refusal::Type);
    }
    Ok(field.clone())
}

#[derive(Default)]
struct Projection {
    retirement: Option<retirement::CommonUpper>,
    own: Vec<OwnBody>,
    kernels: Vec<KernelApplication>,
    delegates: Vec<DelegatedCall>,
    bindings: Vec<CallBinding>,
    representations: Vec<RepresentationBinding>,
    pushes: Vec<OriginalCall>,
    errors: Vec<OriginalCall>,
    callbacks: Vec<CallbackBinding>,
}

fn bind_original_calls(
    projected: &mut Projection,
    body: &CheckedBody,
    plan: &Plan,
    counts: &BTreeMap<Population, Count>,
    owners: KernelOwners<'_>,
) -> Result<(), Refusal> {
    let call_events = plan
        .events
        .iter()
        .filter(|event| event.rule == source_events::Rule::Call);
    for (original, event) in body.calls.iter().zip(call_events) {
        let types = typed_role(body.role, original)?;
        if types.arguments.len() != original.arguments.len() {
            return Err(Refusal::Type);
        }
        let count = counts
            .get(&event.population)
            .ok_or(Refusal::Population)?
            .clone();
        projected.bindings.push(CallBinding {
            call: original.clone(),
            source: body.source,
            event: event.site.clone(),
            population: count.clone(),
            types: types.clone(),
        });
        match application(
            body,
            original,
            count.clone(),
            &types,
            &mut projected.representations,
            owners,
        )? {
            Ok(Kernel::Push { .. }) => projected.pushes.push(original.clone()),
            Ok(kernel) => projected.kernels.push(KernelApplication {
                sources: vec![original.clone()],
                body: None,
                kernel,
            }),
            Err(owner) => {
                if owner == DelegatedOwner::ErrorConstructor {
                    projected.errors.push(original.clone());
                }
                projected.delegates.push(DelegatedCall {
                    source: original.clone(),
                    owner,
                    population: count,
                });
            }
        }
    }
    Ok(())
}

fn bind_body(
    projected: &mut Projection,
    body: CheckedBody,
    entry: &Id,
    impression: &Id,
    message_bytes: u64,
    native: &work::closure_env::NativeClosureWork,
) -> Result<(), Refusal> {
    let (plan, facts) = inspect_body(&body)?;
    let counts = populations(&body, &plan)?;
    projected
        .kernels
        .extend(environment_kernels(&body, &facts, &plan, &counts, native)?);
    projected
        .callbacks
        .extend(callback_bindings(&body, &plan, &counts)?);
    if body.role == BodyRole::Admit {
        projected.delegates.push(DelegatedCall {
            source: body.calls.get(11).ok_or(Refusal::Source)?.clone(),
            owner: DelegatedOwner::NativeExpiryEnvironment,
            population: Count::PopulationAxis(PopulationAxis::Native),
        });
    }
    bind_original_calls(
        projected,
        &body,
        &plan,
        &counts,
        KernelOwners {
            entry,
            impression,
            message_bytes,
        },
    )?;
    close_return_interface(
        &body,
        &projected.bindings,
        &mut projected.representations,
        &mut projected.kernels,
    )?;
    if body.role == BodyRole::Error {
        projected.kernels.push(KernelApplication {
            sources: Vec::new(),
            body: Some((body.source, body.body.clone())),
            kernel: Kernel::ErrorOwnTransfers {
                owner: entry.clone(),
                source: body.source,
                calls: Count::PopulationAxis(PopulationAxis::Errors),
            },
        });
    }
    if body.role == BodyRole::View {
        projected.kernels.push(KernelApplication {
            sources: Vec::new(),
            body: Some((body.source, body.body.clone())),
            kernel: Kernel::BorrowedView {
                calls: Count::PopulationAxis(PopulationAxis::Views),
            },
        });
    }
    projected.own.push(OwnBody {
        source: body.source,
        body: body.body,
        plan,
        populations: counts,
    });
    Ok(())
}

fn callback_bindings(
    body: &CheckedBody,
    plan: &Plan,
    counts: &BTreeMap<Population, Count>,
) -> Result<Vec<CallbackBinding>, Refusal> {
    let mut result = Vec::new();
    for region in &plan.regions {
        if !matches!(region.population, Population::Callback(_)) {
            continue;
        }
        let role = callback_role(body, &region.expression)?;
        let (ordinal, argument, inputs, output): (usize, usize, Vec<syn::Type>, syn::Type) =
            match role {
                CallbackRole::Validation => (
                    10,
                    2,
                    vec![syn::parse_quote!(&Value)],
                    syn::parse_quote!(Result<(), NativeSchemaError>),
                ),
                CallbackRole::Clock => (11, 3, vec![], syn::parse_quote!(bool)),
                CallbackRole::Predicate => (
                    0,
                    0,
                    vec![syn::parse_quote!(&mut Imp)],
                    syn::parse_quote!(bool),
                ),
                CallbackRole::Extension => (
                    3,
                    0,
                    vec![syn::parse_quote!(&ImpExt)],
                    syn::parse_quote!(Option<&Value>),
                ),
            };
        let parent = region.parent.as_ref().ok_or(Refusal::Population)?;
        result.push(CallbackBinding {
            source: body.calls.get(ordinal).ok_or(Refusal::Source)?.clone(),
            argument,
            expression: region.expression.clone(),
            creation: counts.get(parent).ok_or(Refusal::Population)?.clone(),
            entries: counts
                .get(&region.population)
                .ok_or(Refusal::Population)?
                .clone(),
            inputs: inputs.into_iter().map(Into::into).collect(),
            output: output.into(),
            forwards_to: None,
            environment_owned_by_native: role == CallbackRole::Clock,
        });
    }
    Ok(result)
}

fn bind_forwarding(projected: &mut Projection) -> Result<(), Refusal> {
    let mut validations = projected
        .callbacks
        .iter()
        .filter(|binding| binding.source.callee == "retain_valid" && binding.argument == 2);
    let validation = validations.next().ok_or(Refusal::Source)?.clone();
    if validations.next().is_some() {
        return Err(Refusal::Source);
    }
    let mut adapters = projected.bindings.iter().filter(|binding| {
        binding.call.callee == "and_then"
            && binding.call.ordinal == 1
            && binding.call.arguments == ["& mut validate"]
    });
    let adapter = adapters.next().ok_or(Refusal::Source)?;
    if adapters.next().is_some() {
        return Err(Refusal::Source);
    }
    let borrowed = representation(
        adapter.source,
        &adapter.call,
        ProtocolPort::Argument(0),
        adapter.types.arguments.first().ok_or(Refusal::Type)?,
        &mut projected.representations,
    );
    projected.kernels.push(KernelApplication {
        sources: vec![adapter.call.clone()],
        body: None,
        kernel: Kernel::FixedTransfers {
            calls: adapter.population.clone(),
            representations: vec![borrowed],
        },
    });
    projected.callbacks.push(CallbackBinding {
        source: adapter.call.clone(),
        argument: 0,
        expression: "& mut validate".into(),
        creation: adapter.population.clone(),
        entries: Count::PopulationAxis(PopulationAxis::Native),
        inputs: vec![ast_type(syn::parse_quote!(&Value))],
        output: ast_type(syn::parse_quote!(Result<(), NativeSchemaError>)),
        forwards_to: Some((validation.source, validation.argument)),
        environment_owned_by_native: false,
    });
    Ok(())
}

fn retirement_kernel_owns(child: &retirement::Application, kernel: &Kernel) -> bool {
    match (&child.root, kernel) {
        (retirement::Root::RejectedImp, Kernel::Retain { impression, .. }) => {
            *impression == child.owner
        }
        (retirement::Root::ErrorTemporary, Kernel::TemporaryErrorDrop { owner, .. }) => {
            *owner == child.owner
        }
        (retirement::Root::KeyTemporary, Kernel::CloneKey { .. }) => true,
        _ => false,
    }
}

fn check_retirement_sites(
    projected: &Projection,
    child: &retirement::Application,
    owner: &KernelApplication,
) -> Result<(), Refusal> {
    for rule in &child.source_rules {
        let site = match rule {
            SourceLifeRule::RetainDriver { call, .. } => call,
            SourceLifeRule::ErrorTransfer { constructor, .. } => constructor,
            SourceLifeRule::VacantReportingEntry { clone, .. } => clone,
            SourceLifeRule::RequestBorrow { .. }
            | SourceLifeRule::ScopedRequestOwner { .. }
            | SourceLifeRule::NativeExpiryBorrow { .. }
            | SourceLifeRule::ReportingHandoff { .. } => return Err(Refusal::Source),
        };
        if !owner.sources.iter().any(|call| {
            call.expression == site.expression()
                && projected
                    .bindings
                    .iter()
                    .any(|binding| binding.call == *call && binding.source == site.source())
        }) {
            return Err(Refusal::Source);
        }
    }
    Ok(())
}

fn bind_retirement<'a>(
    projected: &mut Projection,
    caller: &'a CallerInspection,
    types: &type_support::NormalRetirement<'a>,
) -> Result<(), Refusal> {
    let common = retirement::derive(types, caller)
        .and_then(|source| source.common_upper())
        .map_err(|_error| Refusal::PostScrubPopulation)?;
    common
        .check()
        .map_err(|_error| Refusal::PostScrubPopulation)?;
    for child in common.applications() {
        let mut owners = projected
            .kernels
            .iter()
            .filter(|application| retirement_kernel_owns(child, &application.kernel));
        let owner = owners.next().ok_or(Refusal::Source)?;
        if owners.next().is_some() {
            return Err(Refusal::Source);
        }
        check_retirement_sites(projected, child, owner)?;
    }
    projected.retirement = Some(common);
    Ok(())
}

fn bind_error_population(projected: &mut Projection) -> Result<(), Refusal> {
    let error_calls = projected
        .delegates
        .iter()
        .filter(|delegate| delegate.owner == DelegatedOwner::ErrorConstructor)
        .map(|delegate| delegate.population.clone())
        .collect::<Vec<_>>();
    if error_calls.len() != 2 {
        return Err(Refusal::Source);
    }
    let errors = Count::Add(error_calls);
    for body in &mut projected.own {
        for count in body.populations.values_mut() {
            if *count == Count::PopulationAxis(PopulationAxis::Errors) {
                *count = errors.clone();
            }
        }
    }
    for application in &mut projected.kernels {
        match &mut application.kernel {
            Kernel::Message { calls, .. }
            | Kernel::ErrorOwnTransfers { calls, .. }
            | Kernel::TemporaryErrorDrop { calls, .. } => *calls = errors.clone(),
            Kernel::Primitive { .. }
            | Kernel::FixedTransfers { .. }
            | Kernel::OptionResult { .. }
            | Kernel::BorrowedView { .. }
            | Kernel::CloneKey { .. }
            | Kernel::VacantEntry { .. }
            | Kernel::Push { .. }
            | Kernel::Retain { .. }
            | Kernel::JsonFieldView { .. }
            | Kernel::Environment { .. } => {}
        }
    }
    Ok(())
}

fn bind_view_population(projected: &mut Projection) -> Result<(), Refusal> {
    let view_calls = projected
        .delegates
        .iter()
        .filter(|delegate| delegate.owner == DelegatedOwner::NameView)
        .map(|delegate| delegate.population.clone())
        .collect::<Vec<_>>();
    if view_calls.len() != 3 {
        return Err(Refusal::Source);
    }
    let views = Count::Add(view_calls);
    let mut found = false;
    for body in &mut projected.own {
        for count in body.populations.values_mut() {
            if *count == Count::PopulationAxis(PopulationAxis::Views) {
                *count = views.clone();
                found = true;
            }
        }
    }
    for application in &mut projected.kernels {
        if let Kernel::BorrowedView { calls } = &mut application.kernel {
            *calls = views.clone();
        }
    }
    if !found {
        return Err(Refusal::Population);
    }
    Ok(())
}

fn share_json_return(
    projected: &mut Projection,
    body: &CheckedBody,
    types: &TypeBinding,
    caller: &DelegatedCall,
) -> Result<LayoutOperand, Refusal> {
    let consumer = projected
        .bindings
        .iter()
        .find(|binding| binding.call == caller.source)
        .map(|binding| binding.source)
        .ok_or(Refusal::Source)?;
    let output = LayoutOperand::SourceProtocol {
        source: consumer,
        ordinal: 3,
        port: ProtocolPort::Return,
    };
    let shared = projected
        .representations
        .iter_mut()
        .find(|binding| binding.operand == output)
        .ok_or(Refusal::Type)?;
    if shared.rust_type != types.result {
        return Err(Refusal::Type);
    }
    shared.covered_by.extend([
        (body.source, 0, ProtocolPort::Return),
        (consumer, caller.source.ordinal, ProtocolPort::Return),
    ]);
    Ok(output)
}

fn bind_json_field(
    projected: &mut Projection,
    context: &work::CoordinatorSources,
    census: &work::SourceCallCensus,
    owner: Id,
) -> Result<(), Refusal> {
    let (method, identity) = context
        .checked_json_field_view()
        .map_err(|_error| Refusal::Source)?;
    let originals = census.coordinator.get(&identity).ok_or(Refusal::Source)?;
    let body = CheckedBody {
        role: BodyRole::JsonField,
        source: SourceAnchor::json_field_view(),
        body: method.block.clone().into(),
        calls: originals.clone(),
        identity,
    };
    let (plan, _) = inspect_body(&body)?;
    let counts = populations(&body, &plan)?;
    let mut selected = projected
        .delegates
        .iter()
        .filter(|call| call.owner == DelegatedOwner::JsonFieldView);
    let caller = selected.next().ok_or(Refusal::Source)?.clone();
    if selected.next().is_some() {
        return Err(Refusal::Source);
    }
    projected
        .delegates
        .retain(|call| call.owner != DelegatedOwner::JsonFieldView);
    let original = body.calls.first().ok_or(Refusal::Source)?;
    if body.calls.len() != 1 {
        return Err(Refusal::Source);
    }
    let types = typed_role(body.role, original)?;
    let event = plan
        .events
        .iter()
        .find(|event| event.rule == source_events::Rule::Call)
        .ok_or(Refusal::Source)?;
    projected.bindings.push(CallBinding {
        call: original.clone(),
        source: body.source,
        event: event.site.clone(),
        population: caller.population.clone(),
        types: types.clone(),
    });
    projected.delegates.push(DelegatedCall {
        source: original.clone(),
        owner: DelegatedOwner::FixedConstructor,
        population: counts
            .get(&event.population)
            .ok_or(Refusal::Population)?
            .clone(),
    });
    let output = share_json_return(projected, &body, &types, &caller)?;
    projected.kernels.push(KernelApplication {
        sources: vec![caller.source],
        body: None,
        kernel: Kernel::JsonFieldView {
            owner,
            calls: caller.population,
            source: Box::new(method.clone().into()),
            plan: Box::new(plan),
            return_covered_by: output,
        },
    });
    Ok(())
}

fn bind_reporting_kernels(projected: &mut Projection, entry: &Id) -> Result<(), Refusal> {
    if projected.pushes.len() != 2 || projected.errors.len() != 2 {
        return Err(Refusal::Source);
    }
    projected.kernels.push(KernelApplication {
        sources: mem::take(&mut projected.pushes),
        body: None,
        kernel: Kernel::Push {
            per_scope: Count::Maximum(vec![
                Count::Literal(1),
                Count::PopulationAxis(PopulationAxis::Impressions),
            ]),
            scopes: Count::PopulationAxis(PopulationAxis::Scopes),
            entry: entry.clone(),
        },
    });
    projected.kernels.push(KernelApplication {
        sources: mem::take(&mut projected.errors),
        body: None,
        kernel: Kernel::TemporaryErrorDrop {
            owner: entry.clone(),
            calls: Count::PopulationAxis(PopulationAxis::Errors),
        },
    });
    bind_error_population(projected)?;
    Ok(())
}

fn key_boundaries(
    caller: &CallerInspection,
    source: SourceAnchor,
    owner: &Id,
    key: &syn::ItemStruct,
) -> Result<(ImplicitBoundary, DerivedCloneBinding), Refusal> {
    let signature = caller
        .checked_work_signature(source)
        .map_err(|_error| Refusal::Source)?;
    let implicit = ImplicitBoundary::BoxStrBorrow {
        source,
        owner: owner.clone(),
        signature: signature.clone().into(),
        receiver: ast_type(syn::parse_quote!(&Box<str>)),
        result: ast_type(syn::parse_quote!(&str)),
    };
    let semantic_body: syn::Block = syn::parse_quote!({
        Self {
            0: ::core::clone::Clone::clone(&self.0),
        }
    });
    let derived = DerivedCloneBinding {
        declaration: key.clone().into(),
        semantic_body: semantic_body.into(),
        field: "0",
        field_type: ast_type(syn::parse_quote!(Box<str>)),
        own_plan: Err(DerivedCloneGap::CompilerElaborationNotRetained),
    };
    Ok((implicit, derived))
}

/// Source roles and exact owned event plans only; all bodies are in the `P` domain.
/// Generated factory/validation and service bodies remain named delegates.
pub(in crate::schema_validation) fn inspect<'a>(
    numeric: &CurrentPremiseObservation,
    caller: &'a CallerInspection,
    types: &type_support::NormalRetirement<'a>,
    context: &work::CoordinatorSources,
    census: &work::SourceCallCensus,
    native: &work::closure_env::NativeClosureWork,
) -> Result<CallerWorkParts, Refusal> {
    let joined = types
        .bind_caller_storage(caller)
        .map_err(|_error| Refusal::Type)?;
    let inputs = caller
        .storage_coverage_inputs()
        .map_err(|_error| Refusal::Source)?;
    let coverage = joined
        .common_coverage(&inputs, numeric)
        .map_err(|_error| Refusal::Source)?;
    let fields = joined.fields();
    let source = caller.storage_source().map_err(|_error| Refusal::Source)?;
    let message_bytes = source
        .fixed_messages()
        .iter()
        .map(|(_, bytes)| *bytes)
        .max()
        .ok_or(Refusal::Source)?;
    let key = caller
        .checked_work_key_declaration()
        .map_err(|_error| Refusal::Source)?;
    let key_owner = fields.key();
    let NominalRule::Struct(key_fields) = key_owner.rule() else {
        return Err(Refusal::Type);
    };
    if !matches!(key_fields.as_slice(), [(name, Rule::RawString)] if name == "0") {
        return Err(Refusal::Type);
    }
    let mut projected = Projection::default();
    for body in checked_sources(caller)? {
        bind_body(
            &mut projected,
            body,
            fields.report().id(),
            fields.impression().id(),
            message_bytes,
            native,
        )?;
    }
    join_pipeline_interfaces(&mut projected)?;
    bind_forwarding(&mut projected)?;
    bind_view_population(&mut projected)?;
    let json_owner = json_field_owner(fields.impression().id(), types.nodes())?;
    bind_json_field(&mut projected, context, census, json_owner)?;
    bind_reporting_kernels(&mut projected, fields.report().id())?;
    bind_retirement(&mut projected, caller, types)?;
    let admission = caller
        .admission_stack_source()
        .map_err(|_error| Refusal::Source)?;
    let (implicit, derived_clone) =
        key_boundaries(caller, admission.accessor_source, key_owner.id(), key)?;
    let wrappers = WrapperScope::new(
        numeric,
        caller,
        key_owner.id(),
        &admission,
        &projected.kernels,
    )?;
    let parts = CallerWorkParts {
        wrappers,
        coverage,
        ownership: source.rules().to_vec(),
        key_declaration: key.clone().into(),
        own: projected.own,
        kernels: projected.kernels,
        delegates: projected.delegates,
        bindings: projected.bindings,
        representations: projected.representations,
        implicit_boundaries: vec![implicit],
        callbacks: projected.callbacks,
        derived_clone,
        admission,
        retirement: projected.retirement.ok_or(Refusal::PostScrubPopulation)?,
    };
    parts.wrappers.check(&parts, numeric)?;
    Ok(parts)
}

#[cfg(test)]
pub(super) fn assert_current_retirement<'a>(
    parts: &CallerWorkParts,
    numeric: &CurrentPremiseObservation,
    caller: &'a CallerInspection,
    types: &type_support::NormalRetirement<'a>,
) {
    let borrowed = retirement::derive(types, caller).unwrap();
    let fresh = borrowed.common_upper().unwrap();
    assert_eq!(parts.retirement, fresh);
    assert_wrapper_scope(parts, numeric, caller);
    retirement::tests::assert_current_rows(numeric);
    retirement::tests::assert_common_source(&borrowed, numeric);
    assert_eq!(
        parts.retirement.source().last_release(),
        type_support::LastRelease::Unresolved
    );
    let handoffs = parts
        .ownership
        .iter()
        .filter(|rule| {
            matches!(
                rule,
                SourceLifeRule::RequestBorrow { .. }
                    | SourceLifeRule::ScopedRequestOwner { .. }
                    | SourceLifeRule::ReportingHandoff { .. }
            )
        })
        .cloned()
        .collect::<Vec<_>>();
    assert_eq!(parts.retirement.source().handoffs(), handoffs);
    assert_current_source(parts);
}

#[cfg(test)]
fn assert_wrapper_scope(
    parts: &CallerWorkParts,
    numeric: &CurrentPremiseObservation,
    caller: &CallerInspection,
) {
    assert_eq!(parts.wrappers.check(parts, numeric), Ok(()));
    let fresh = || {
        WrapperScope::new(
            numeric,
            caller,
            &parts.wrappers.owner,
            &parts.admission,
            &parts.kernels,
        )
        .unwrap()
    };
    assert_eq!(fresh(), parts.wrappers);
    for port in [
        WrapperPort::BoxChild,
        WrapperPort::KeyReturn,
        WrapperPort::NameView,
    ] {
        assert_eq!(
            parts.wrappers.layout(port),
            LayoutOperand::Wrapper {
                owner: parts.wrappers.owner.clone(),
                port,
            }
        );
    }
    let mutations: [fn(&mut WrapperScope); 8] = [
        |changed| {
            changed.binding = serde_json::Value::Array(vec![changed.binding.clone()]);
        },
        |changed| changed.declaration.push(' '),
        |changed| changed.signature.push(' '),
        |changed| changed.body.push(' '),
        |changed| {
            changed.clone_operation.calls = Count::Add(vec![
                changed.clone_operation.calls.clone(),
                Count::Literal(1),
            ]);
        },
        |changed| {
            changed.view_operation.calls = Count::Add(vec![
                changed.view_operation.calls.clone(),
                Count::Literal(1),
            ]);
        },
        |changed| {
            changed.clone_operation.sources[0].ordinal = changed.clone_operation.sources[0]
                .ordinal
                .checked_add(1)
                .unwrap();
        },
        |changed| changed.owner.name.push_str("::foreign"),
    ];
    for mutate in mutations {
        let mut changed = fresh();
        mutate(&mut changed);
        assert_ne!(changed, parts.wrappers);
        assert_eq!(changed.check(parts, numeric), Err(Refusal::Source));
    }
    assert_eq!(parts.wrappers.check(parts, numeric), Ok(()));
}

#[cfg(test)]
pub(super) fn assert_current_source(parts: &CallerWorkParts) {
    assert_eq!(parts.own.len(), 4);
    assert_eq!(parts.bindings.len(), 25);
    assert_eq!(parts.callbacks.len(), 5);
    assert_eq!(parts.implicit_boundaries.len(), 1);
    assert_eq!(parts.derived_clone.field, "0");
    assert_eq!(
        parts.derived_clone.field_type,
        ast_type(syn::parse_quote!(Box<str>))
    );
    assert_eq!(
        parts.derived_clone.own_plan,
        Err(DerivedCloneGap::CompilerElaborationNotRetained)
    );
    let clock = parts
        .delegates
        .iter()
        .filter(|call| call.owner == DelegatedOwner::ClockCaller)
        .collect::<Vec<_>>();
    assert_eq!(clock.len(), 1);
    assert_eq!(clock[0].source.callee, "now_monotonic");
    assert_eq!(
        clock[0].population,
        Count::PopulationAxis(PopulationAxis::Clock)
    );
    assert_eq!(
        parts
            .delegates
            .iter()
            .filter(|call| call.owner == DelegatedOwner::NativeExpiryEnvironment)
            .count(),
        1
    );
    let view = parts
        .own
        .iter()
        .find(|body| body.source == parts.admission.accessor_source)
        .unwrap();
    assert!(view.plan.opaque_entries.is_empty());
    assert!(
        view.plan
            .events
            .iter()
            .any(|event| event.rule == source_events::Rule::Borrow)
    );
    let admit = parts
        .own
        .iter()
        .find(|body| body.source == parts.admission.source)
        .unwrap();
    assert!(
        admit
            .plan
            .events
            .iter()
            .any(|event| event.rule == source_events::Rule::Comparison
                && matches!(event.population, Population::Callback(_))
                && event.expression.contains("now_monotonic")
                && event.covered_by.is_none())
    );
    assert_original_call_drifts(parts);
}

#[cfg(test)]
fn assert_original_call_drifts(parts: &CallerWorkParts) {
    let original = &parts.bindings.first().unwrap().call;
    let syntax: syn::Expr = syn::parse_quote!(native_schema_required(pbr.base.as_str()));
    assert_eq!(check_call(&original.function, 0, &syntax, original), Ok(()));
    let mut changed = original.clone();
    changed.function.push_str("::wrong");
    assert_eq!(
        check_call(&original.function, 0, &syntax, &changed),
        Err(Refusal::Source)
    );
    changed = original.clone();
    changed.arguments = vec!["wrong".into()];
    assert_eq!(
        check_call(&original.function, 0, &syntax, &changed),
        Err(Refusal::Source)
    );
    changed = original.clone();
    changed.receiver = Some("wrong".into());
    assert_eq!(
        check_call(&original.function, 0, &syntax, &changed),
        Err(Refusal::Source)
    );
    changed = original.clone();
    changed.expression.push_str("changed");
    assert_eq!(
        check_call(&original.function, 0, &syntax, &changed),
        Err(Refusal::Source)
    );
    // Binding checks have no population argument: zero entries cannot bypass
    // their complete original receiver/arguments/result recipe.
}
