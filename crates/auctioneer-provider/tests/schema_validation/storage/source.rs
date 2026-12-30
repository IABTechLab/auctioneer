//! Actual cache source-structure contract, not a storage total or cleanup proof.
//! Field programs and the enclosing wrapper retain the existing `MetaCache` and
//! `BundleHeap` cost owners. No engine heap model or serving authority lives here.

use crate::schema_build::application::CapturedSeed;
use crate::schema_bundle_heap::{BundleHeapError, CacheBundleHeap};
use crate::schema_residency::descriptor::ValidationView;
use crate::schema_validation::{
    handoff::{self, CheckedBodies},
    operations::{
        self, BodyOperations, Primitive,
        model::{
            self, Action, Atom, Binding, Exit, Function, Kind, Op, Origin, Pattern, Recipe, Site,
            Ty,
        },
    },
};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::mem;

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct FieldInitializer {
    field: String,
    program: String,
    site: Site,
    early_return: Site,
    completed_siblings: Vec<String>,
}

impl FieldInitializer {
    pub(in crate::schema_validation) fn parts(&self) -> (&str, &str, &Site, &[String]) {
        (
            &self.field,
            &self.program,
            &self.site,
            &self.completed_siblings,
        )
    }
}

#[derive(Debug, Eq, PartialEq)]
pub(super) struct CallbackOverlap {
    site: Site,
    helper: Primitive,
    wrapper: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum PrimitiveStorageEffect {
    ExistingCacheBundle,
    HostnameCallbackCache,
    NoAdditionalHeap,
    Draft4StringTemporary,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct PrimitiveStorageSite {
    site: Site,
    helper: Primitive,
    callee: String,
    effect: Option<PrimitiveStorageEffect>,
}

// Own-source transfer relation; dependency semantics/cost remain a premise.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct OptionMapTransfer<'a> {
    site: &'a Site,
    protocol: Primitive,
    callee: &'a str,
    constructor: &'a str,
    inner_cache_type: &'a str,
    input: &'a Binding,
    payload: &'a Binding,
    field: &'a str,
    destination: &'a Binding,
    output: &'a Binding,
}

impl<'a> OptionMapTransfer<'a> {
    pub(in crate::schema_validation) fn parts(
        self,
    ) -> (
        &'a Site,
        Primitive,
        &'a str,
        &'a str,
        &'a str,
        &'a Binding,
        &'a Binding,
        &'a str,
        &'a Binding,
        &'a Binding,
    ) {
        (
            self.site,
            self.protocol,
            self.callee,
            self.constructor,
            self.inner_cache_type,
            self.input,
            self.payload,
            self.field,
            self.destination,
            self.output,
        )
    }
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct OwnerSchedule {
    wrapper: String,
    factory_root: usize,
    validation_root: usize,
    initializers: Vec<FieldInitializer>,
    callbacks: Vec<CallbackOverlap>,
    primitive_storage: Vec<PrimitiveStorageSite>,
}

// Generated fields only. Default Rust drop invokes these duties serially;
// iterator order is membership order, not a destructor-order claim.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct SerialFieldDrops<'a>(&'a [FieldInitializer]);

impl<'a> SerialFieldDrops<'a> {
    pub(in crate::schema_validation) fn duties(
        self,
    ) -> impl ExactSizeIterator<Item = (&'a str, &'a str, &'a Site)> + 'a {
        self.0
            .iter()
            .map(|field| (field.field.as_str(), field.program.as_str(), &field.site))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct PrefixCleanup<'a> {
    none_at: &'a Site,
    unwind_region: &'a Site,
    initialized: SerialFieldDrops<'a>,
}

impl<'a> PrefixCleanup<'a> {
    pub(in crate::schema_validation) fn on_none(self) -> (&'a Site, SerialFieldDrops<'a>) {
        (self.none_at, self.initialized)
    }

    // Whole initializer region: readiness/argument evaluation and constructor.
    // Not an active callee: stack must retain argument-before-callee exclusion.
    pub(in crate::schema_validation) fn on_unwind_in_region(
        self,
    ) -> (&'a Site, SerialFieldDrops<'a>) {
        (self.unwind_region, self.initialized)
    }
}

// Local default-drop implication, not proof that a caller drops its return.
// Dependency constructor/drop internals, callbacks and other owners are outside.
#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct GeneratedFieldLifecycle<'a> {
    transfers: [&'a Site; 3],
    option_map_transfer: OptionMapTransfer<'a>,
    validation_borrow: &'a Site,
    initial_readiness: PrefixCleanup<'a>,
    initializers: Vec<PrefixCleanup<'a>>,
    wrapper_drop: SerialFieldDrops<'a>,
}

impl<'a> GeneratedFieldLifecycle<'a> {
    // Source aggregates only: inner cache, inner Some, outer wrapper.
    pub(in crate::schema_validation) fn transfer_sites(&self) -> [&'a Site; 3] {
        self.transfers
    }

    pub(in crate::schema_validation) fn option_map_transfer(&self) -> OptionMapTransfer<'a> {
        self.option_map_transfer
    }

    pub(in crate::schema_validation) fn validation_borrow(&self) -> &'a Site {
        self.validation_borrow
    }

    pub(in crate::schema_validation) fn initial_readiness(&self) -> PrefixCleanup<'a> {
        self.initial_readiness
    }

    pub(in crate::schema_validation) fn field_initializers(
        &self,
    ) -> impl ExactSizeIterator<Item = PrefixCleanup<'a>> + '_ {
        self.initializers.iter().copied()
    }

    // One duty per initialized field when the returned wrapper is destroyed,
    // normally or during supported ordinary unwind; no caller release assertion.
    pub(in crate::schema_validation) fn on_wrapper_drop(&self) -> SerialFieldDrops<'a> {
        self.wrapper_drop
    }
}

// Cache-component evidence only, conditional on the supplied component envelopes.
// The map transfer shape is source-proved, but its helper effect, callback
// cleanup, entropy and external release are not yet joined here.
#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct InitializerComponentPhase<'a> {
    initializer: &'a Site,
    cleanup: PrefixCleanup<'a>,
    // Only completed siblings are owned on the current initializer's None path.
    completed_bytes: usize,
    // The current program's full-lifecycle envelope conservatively funds construction.
    constructor_bytes: usize,
    // Completed siblings plus the current constructor; no wrapper/hostname here.
    peak_bytes: usize,
}

impl<'a> InitializerComponentPhase<'a> {
    pub(in crate::schema_validation) fn parts(&self) -> (&'a Site, PrefixCleanup<'a>, [usize; 3]) {
        (
            self.initializer,
            self.cleanup,
            [
                self.completed_bytes,
                self.constructor_bytes,
                self.peak_bytes,
            ],
        )
    }
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CacheComponentPhases<'a> {
    lifecycle: GeneratedFieldLifecycle<'a>,
    initializers: Vec<InitializerComponentPhase<'a>>,
    // Existing full wrapper/hostname overlap envelope, not callback lifetime proof.
    bundle: CacheBundleHeap,
}

impl<'a> CacheComponentPhases<'a> {
    pub(in crate::schema_validation) fn initializers(&self) -> &[InitializerComponentPhase<'a>] {
        &self.initializers
    }

    pub(in crate::schema_validation) fn into_bundle(self) -> CacheBundleHeap {
        self.bundle
    }
}

impl OwnerSchedule {
    pub(in crate::schema_validation) fn generated_field_lifecycle<'a>(
        &'a self,
        recipe: &'a Recipe,
    ) -> Result<GeneratedFieldLifecycle<'a>, Refusal> {
        let function = |id| recipe.functions.get(&id).ok_or(Refusal::MissingRoot);
        let roots = NativeRoots {
            factory: Some(function(self.factory_root)?.identity.clone()),
            validation: Some(function(self.validation_root)?.identity.clone()),
            wrapper: Some(self.wrapper.clone()),
        };
        if derive_owner(recipe, &roots)? != *self {
            return Err(Refusal::Constructor);
        }
        let (factory, _, option_map_transfer) =
            factory_link(recipe, self.factory_root, &self.wrapper)?;
        let Kind::Scope { steps, .. } = &function(factory)?.body.kind else {
            return Err(Refusal::Constructor);
        };
        let [guard, success] = steps.as_slice() else {
            return Err(Refusal::Constructor);
        };
        let Kind::Choice { arms, .. } = &guard.kind else {
            return Err(Refusal::Constructor);
        };
        let [failure, _] = arms.as_slice() else {
            return Err(Refusal::Constructor);
        };
        let none = single_expression(&failure.body)?;
        let [(_, inner)] = constructed_fields(success)? else {
            return Err(Refusal::Constructor);
        };
        let mapped = single_expression(&function(self.factory_root)?.body)?;
        let Kind::Callback { body, .. } = &mapped.kind else {
            return Err(Refusal::Constructor);
        };
        let wrapped = single_expression(body)?;
        let validation = single_expression(&function(self.validation_root)?.body)?;
        let initializers = self
            .initializers
            .iter()
            .enumerate()
            .map(|(ordinal, field)| {
                let prefix = self
                    .initializers
                    .get(..ordinal)
                    .ok_or(Refusal::Constructor)?;
                Ok(PrefixCleanup {
                    none_at: &field.early_return,
                    unwind_region: &field.site,
                    initialized: SerialFieldDrops(prefix),
                })
            })
            .collect::<Result<Vec<_>, Refusal>>()?;
        Ok(GeneratedFieldLifecycle {
            transfers: [&inner.site, &success.site, &wrapped.site],
            option_map_transfer,
            validation_borrow: &validation.site,
            initial_readiness: PrefixCleanup {
                none_at: &none.site,
                unwind_region: &guard.site,
                initialized: SerialFieldDrops(&[]),
            },
            initializers,
            wrapper_drop: SerialFieldDrops(&self.initializers),
        })
    }

    // Source-ordered cache components only. The complete bundle conservatively
    // funds every prefix; other helper/service lifetimes remain separate duties.
    pub(in crate::schema_validation) fn cache_component_phases<'a>(
        &'a self,
        recipe: &'a Recipe,
        program_peaks: &[(String, usize)],
        wrapper_inline: usize,
        hostname_peak: Option<usize>,
    ) -> Result<CacheComponentPhases<'a>, Refusal> {
        let lifecycle = self.generated_field_lifecycle(recipe)?;
        let bundle = self.component_bundle(program_peaks, wrapper_inline, hostname_peak)?;
        let supplied: BTreeMap<_, _> = program_peaks
            .iter()
            .map(|(program, peak)| (program.as_str(), *peak))
            .collect();
        let mut completed_bytes = 0_usize;
        let mut initializers = Vec::new();
        for (field, cleanup) in self.initializers.iter().zip(lifecycle.field_initializers()) {
            let constructor_bytes = supplied
                .get(field.program.as_str())
                .copied()
                .ok_or_else(|| Refusal::MissingProgramCost(field.program.clone()))?;
            // The nonnegative full sum was already checked by component_bundle;
            // retain checked intermediate arithmetic rather than rely on wrapping.
            let peak_bytes = completed_bytes
                .checked_add(constructor_bytes)
                .ok_or(Refusal::ComponentHeap(BundleHeapError::Arithmetic))?;
            initializers.push(InitializerComponentPhase {
                initializer: &field.site,
                cleanup,
                completed_bytes,
                constructor_bytes,
                peak_bytes,
            });
            completed_bytes = peak_bytes;
        }
        Ok(CacheComponentPhases {
            lifecycle,
            initializers,
            bundle,
        })
    }

    // Conditional component DATA only. A successful projection does not price
    // cache construction, cleanup, ordinary helpers or complete call frames.
    pub(in crate::schema_validation) fn component_bundle(
        &self,
        program_peaks: &[(String, usize)],
        wrapper_inline: usize,
        hostname_peak: Option<usize>,
    ) -> Result<CacheBundleHeap, Refusal> {
        let mut supplied = BTreeMap::new();
        for (program, peak) in program_peaks {
            if supplied.insert(program.as_str(), *peak).is_some() {
                return Err(Refusal::DuplicateProgramCost(program.clone()));
            }
            if !self.initializers.iter().any(|row| row.program == *program) {
                return Err(Refusal::UnexpectedProgramCost(program.clone()));
            }
        }
        let pattern_peaks = self
            .initializers
            .iter()
            .map(|row| {
                supplied
                    .get(row.program.as_str())
                    .copied()
                    .ok_or_else(|| Refusal::MissingProgramCost(row.program.clone()))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let has_hostname = self
            .callbacks
            .iter()
            .any(|row| row.helper == Primitive::HostnameFormat);
        let callback_peak = match (has_hostname, hostname_peak) {
            (true, Some(bytes)) if bytes > 0 => bytes,
            (false, None) => 0,
            _ => return Err(Refusal::CallbackCost),
        };
        CacheBundleHeap::compose(&pattern_peaks, wrapper_inline, callback_peak)
            .map_err(Refusal::ComponentHeap)
    }

    pub(in crate::schema_validation) fn roots(&self) -> (usize, usize) {
        (self.factory_root, self.validation_root)
    }

    pub(in crate::schema_validation) fn wrapper(&self) -> &str {
        &self.wrapper
    }

    pub(in crate::schema_validation) fn initializers(
        &self,
    ) -> impl Iterator<Item = (&str, &str, &Site, &[String])> + '_ {
        self.initializers.iter().map(FieldInitializer::parts)
    }

    pub(in crate::schema_validation) fn callbacks(
        &self,
    ) -> impl Iterator<Item = (&Site, Primitive, &str)> + '_ {
        self.callbacks
            .iter()
            .map(|row| (&row.site, row.helper, row.wrapper.as_str()))
    }

    pub(in crate::schema_validation) fn primitive_storage(
        &self,
    ) -> impl Iterator<Item = (&Site, Primitive, &str, Option<PrimitiveStorageEffect>)> + '_ {
        self.primitive_storage
            .iter()
            .map(|row| (&row.site, row.helper, row.callee.as_str(), row.effect))
    }

    pub(in crate::schema_validation) fn primitive_storage_is_complete(&self) -> bool {
        primitive_storage_effects_are_complete(self.primitive_storage.iter().map(|row| row.effect))
    }

    pub(in crate::schema_validation) fn has_draft4_temporary(&self) -> bool {
        self.primitive_storage
            .iter()
            .any(|row| row.effect == Some(PrimitiveStorageEffect::Draft4StringTemporary))
    }

    #[cfg(test)]
    pub(in crate::schema_validation) fn replace_primitive_effect_for_control(
        &mut self,
        ordinal: usize,
        effect: Option<PrimitiveStorageEffect>,
    ) -> Option<PrimitiveStorageEffect> {
        mem::replace(&mut self.primitive_storage.get_mut(ordinal)?.effect, effect)
    }

    pub(in crate::schema_validation) fn failed_initializers(
        &self,
    ) -> impl Iterator<Item = (&Site, &Site, &[String])> + '_ {
        self.initializers.iter().map(|row| {
            (
                &row.site,
                &row.early_return,
                row.completed_siblings.as_slice(),
            )
        })
    }
}

#[derive(Debug, Eq, PartialEq)]
pub(super) struct OwnerAnalysis {
    owner: String,
    marker: String,
    operations: BodyOperations,
    schedule: OwnerSchedule,
}

// Projections of the already classified C/I auxiliary rows, not capabilities.
#[derive(Clone, Debug, Eq, PartialEq)]
struct NativeRoots {
    factory: Option<String>,
    validation: Option<String>,
    wrapper: Option<String>,
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Refusal {
    NotDerived,
    Operations(operations::Refusal),
    InitializerOrder,
    Constructor,
    CacheEscape,
    CacheReset,
    CacheClone,
    CacheRebind,
    MissingRoot,
    CallbackOverlap,
    MissingProgramCost(String),
    DuplicateProgramCost(String),
    UnexpectedProgramCost(String),
    CallbackCost,
    ComponentHeap(BundleHeapError),
}

fn native_roots(graph: &Value, owner: &str, marker: &str) -> NativeRoots {
    let auxiliary = graph.get("auxiliary");
    let method = |role: &str, name: &str| {
        let mut matching = auxiliary
            .and_then(|value| value.get("dispatch_edges"))
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter(|row| {
                row.get("from").and_then(Value::as_str) == Some("validate_native")
                    && row.get("to").and_then(Value::as_str) == Some(marker)
                    && row.get("role").and_then(Value::as_str) == Some(role)
            });
        let first = matching.next();
        (first.is_some() && matching.next().is_none()).then(|| format!("{marker}::{name}"))
    };
    let mut wrappers = auxiliary
        .and_then(|value| value.get("roots"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|row| {
            let details = row.get("details");
            row.get("kind").and_then(Value::as_str) == Some("inline-retention-row")
                && details
                    .and_then(|value| value.get("owner"))
                    .and_then(Value::as_str)
                    == Some(owner)
                && details
                    .and_then(|value| value.get("marker"))
                    .and_then(Value::as_str)
                    == Some(marker)
        });
    let first = wrappers.next();
    let wrapper = if wrappers.next().is_none() {
        first
            .and_then(|row| row.get("details"))
            .and_then(|details| details.get("cache"))
            .and_then(Value::as_str)
            .map(str::to_owned)
    } else {
        None
    };
    NativeRoots {
        factory: method("validation-call-cache-factory", "new_search_cache"),
        validation: method("is-valid-with-call-cache", "is_valid"),
        wrapper,
    }
}

fn root_id(recipe: &Recipe, identity: Option<&str>) -> Result<usize, Refusal> {
    let name = identity.ok_or(Refusal::MissingRoot)?;
    let mut matching = recipe
        .functions
        .iter()
        .filter(|(_, function)| function.identity == name);
    let (id, _) = matching.next().ok_or(Refusal::MissingRoot)?;
    if matching.next().is_some() || recipe.roots.iter().filter(|root| *root == id).count() != 1 {
        return Err(Refusal::MissingRoot);
    }
    Ok(*id)
}

// Keep the shared traversal, adapting only its cache-specific diagnostic channel.
fn inspect(op: &Op, mut visit: impl FnMut(&Op) -> Result<(), Refusal>) -> Result<(), Refusal> {
    let mut result = Ok(());
    model::walk(op, &mut |node| {
        if result.is_ok() {
            result = visit(node);
        }
        Ok(())
    })
    .map_err(Refusal::Operations)?;
    result
}

fn cache_type(ty: &Ty) -> bool {
    match ty {
        Ty::Cache(_) => true,
        Ty::Option(inner) | Ty::Iterator(inner) => cache_type(inner),
        Ty::Tuple(fields) => fields.iter().any(cache_type),
        Ty::Value
        | Ty::String
        | Ty::Number
        | Ty::Bool
        | Ty::Scalar
        | Ty::Map
        | Ty::Array
        | Ty::Regex
        | Ty::Input
        | Ty::LazyRegex(_)
        | Ty::Callback(_)
        | Ty::Named(_)
        | Ty::Unit => false,
    }
}

fn parameter_origin(origin: &Origin) -> Option<(usize, usize)> {
    match origin {
        Origin::Parameter { function, ordinal } => Some((*function, *ordinal)),
        Origin::Projection { base, .. } => parameter_origin(base),
        Origin::Static(_) | Origin::Temporary(_) => None,
    }
}

fn cache_parameter(binding: &Binding, id: usize, function: &Function) -> bool {
    parameter_origin(&binding.origin).is_some_and(|(owner, ordinal)| {
        owner == id
            && function
                .parameters
                .get(ordinal)
                .is_some_and(|parameter| cache_type(&parameter.ty))
    })
}

fn single_expression(mut op: &Op) -> Result<&Op, Refusal> {
    while let Kind::Scope {
        label,
        steps,
        locals,
    } = &op.kind
    {
        let [expression] = steps.as_slice() else {
            return Err(Refusal::NotDerived);
        };
        if label.is_some() || !locals.is_empty() {
            return Err(Refusal::NotDerived);
        }
        op = expression;
    }
    Ok(op)
}

fn constructed_fields(op: &Op) -> Result<&[(String, Op)], Refusal> {
    let Kind::Construct {
        fields,
        cleanup: Some(Primitive::Cleanup),
    } = &op.kind
    else {
        return Err(Refusal::Constructor);
    };
    Ok(fields)
}

fn factory_link<'a>(
    recipe: &'a Recipe,
    id: usize,
    wrapper: &str,
) -> Result<(usize, &'a str, OptionMapTransfer<'a>), Refusal> {
    let factory = recipe.functions.get(&id).ok_or(Refusal::MissingRoot)?;
    if !factory.parameters.is_empty()
        || factory.result != Ty::Option(Box::new(Ty::Cache(wrapper.to_owned())))
    {
        return Err(Refusal::Constructor);
    }
    let mapped = single_expression(&factory.body)?;
    let Kind::Callback {
        protocol,
        callee,
        receiver,
        parameters,
        body,
        evaluation,
    } = &mapped.kind
    else {
        return Err(Refusal::Constructor);
    };
    let [parameter] = parameters.as_slice() else {
        return Err(Refusal::Constructor);
    };
    let Ty::Cache(inner) = &parameter.ty else {
        return Err(Refusal::Constructor);
    };
    let Kind::Call {
        target,
        arguments,
        evaluation: inputs,
    } = &evaluation.kind
    else {
        return Err(Refusal::Constructor);
    };
    let target_function = recipe.functions.get(target).ok_or(Refusal::Constructor)?;
    let (module, name) = target_function
        .identity
        .rsplit_once("::")
        .ok_or(Refusal::Constructor)?;
    if *protocol != Primitive::ValueAccess
        || callee != "Option::map"
        || *receiver != evaluation.value
        || parameter.borrowed
        || !arguments.is_empty()
        || !inputs.is_empty()
        || !target_function.parameters.is_empty()
        || name != "new_search_cache"
        || *inner != format!("{module}::__SearchCache")
        || target_function.result != Ty::Option(Box::new(parameter.ty.clone()))
        || receiver.ty != target_function.result
        || mapped.value.ty != factory.result
        || mapped.value.borrowed
        || mapped.value.origin != Origin::Temporary(mapped.site.clone())
        || mapped.value.declaration.is_some()
        || parameter.origin
            != (Origin::Projection {
                base: Box::new(receiver.origin.clone()),
                member: "Some".to_owned(),
            })
    {
        return Err(Refusal::Constructor);
    }
    let transfer = single_expression(body)?;
    let [(field, value)] = constructed_fields(transfer)? else {
        return Err(Refusal::Constructor);
    };
    if transfer.value.ty != Ty::Cache(wrapper.to_owned())
        || field != "__inner"
        || value.value != *parameter
        || !matches!(&value.kind, Kind::Value(Atom::Place))
    {
        return Err(Refusal::Constructor);
    }
    Ok((
        *target,
        inner,
        OptionMapTransfer {
            site: &mapped.site,
            protocol: *protocol,
            callee,
            constructor: &target_function.identity,
            inner_cache_type: inner,
            input: receiver,
            payload: parameter,
            field,
            destination: &value.value,
            output: &mapped.value,
        },
    ))
}

fn readiness_guard(
    recipe: &Recipe,
    factory: &Function,
    guard: &Op,
    identity: &str,
) -> Result<(), Refusal> {
    let Kind::Choice { selector, arms } = &guard.kind else {
        return Err(Refusal::Constructor);
    };
    let [yes, no] = arms.as_slice() else {
        return Err(Refusal::Constructor);
    };
    let Kind::Evaluate(Action::Not, operands) = &selector.kind else {
        return Err(Refusal::Constructor);
    };
    let [ready] = operands.as_slice() else {
        return Err(Refusal::Constructor);
    };
    let Kind::Call {
        target,
        arguments,
        evaluation,
    } = &ready.kind
    else {
        return Err(Refusal::Constructor);
    };
    let initializer = recipe.functions.get(target).ok_or(Refusal::Constructor)?;
    let failure = single_expression(&yes.body)?;
    let Kind::Exit(Exit::Return(exit), Some(value)) = &failure.kind else {
        return Err(Refusal::Constructor);
    };
    if initializer.identity != identity
        || initializer.result != Ty::Bool
        || !initializer.parameters.is_empty()
        || !arguments.is_empty()
        || !evaluation.is_empty()
        || yes.pattern != Pattern::Literal("true".to_owned())
        || no.pattern != Pattern::Literal("false".to_owned())
        || yes.guard.is_some()
        || no.guard.is_some()
        || *exit != factory.body.site
        || !matches!(&value.kind, Kind::Value(Atom::None))
        || !matches!(&no.body.kind, Kind::Value(Atom::Unit))
    {
        return Err(Refusal::Constructor);
    }
    readiness_without_cache_owners(recipe, *target)
}

// Readiness precedes the generated fields. Cache owners in its own call
// closure cannot inherit those fields' component or release obligations.
fn readiness_without_cache_owners(recipe: &Recipe, root: usize) -> Result<(), Refusal> {
    let mut visited = BTreeSet::new();
    let mut pending = vec![root];
    while let Some(id) = pending.pop() {
        if !visited.insert(id) {
            continue;
        }
        let function = recipe.functions.get(&id).ok_or(Refusal::Constructor)?;
        if cache_type(&function.result)
            || function
                .parameters
                .iter()
                .any(|parameter| cache_type(&parameter.ty))
        {
            return Err(Refusal::CacheRebind);
        }
        inspect(&function.body, |op| {
            let cache_binding = match &op.kind {
                Kind::Scope { locals, .. } => locals.iter().any(|local| cache_type(&local.ty)),
                Kind::Bind { bindings, .. } => {
                    bindings.iter().any(|binding| cache_type(&binding.ty))
                }
                Kind::Value(_)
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
                | Kind::Exit(..) => false,
            };
            if cache_type(&op.value.ty) || cache_binding {
                return Err(Refusal::CacheRebind);
            }
            if let Kind::Call { target, .. } = &op.kind {
                pending.push(*target);
            }
            Ok(())
        })?;
    }
    Ok(())
}

fn initializer_program<'a>(value: &'a Op, exit: &Site) -> Result<(&'a str, &'a Site), Refusal> {
    let Origin::Static(program) = &value.value.origin else {
        return Err(Refusal::Constructor);
    };
    let Kind::Primitive {
        lemma: Primitive::CacheConstruction,
        callee,
        receiver: Some(regex),
        arguments,
        source_calls,
    } = &value.kind
    else {
        return Err(Refusal::Constructor);
    };
    let [ready] = arguments.as_slice() else {
        return Err(Refusal::Constructor);
    };
    let Kind::Exit(Exit::TryNone(target), Some(optional)) = &ready.kind else {
        return Err(Refusal::Constructor);
    };
    let Kind::Primitive {
        lemma: Primitive::Readiness,
        callee: accessor,
        receiver: Some(lazy),
        arguments: inputs,
        source_calls: indirect,
    } = &optional.kind
    else {
        return Err(Refusal::Constructor);
    };
    let [source] = inputs.as_slice() else {
        return Err(Refusal::Constructor);
    };
    if value.value.ty != Ty::Cache("regex_automata::meta::Cache".to_owned())
        || value.value.borrowed
        || callee != "Regex::create_cache"
        || !source_calls.is_empty()
        || regex.ty != Ty::Regex
        || !regex.borrowed
        || *regex != ready.value
        || regex.origin != value.value.origin
        || *target != *exit
        || optional.value.ty != Ty::Option(Box::new(Ty::Regex))
        || optional.value.origin != value.value.origin
        || !optional.value.borrowed
        || lazy.ty != Ty::LazyRegex(program.clone())
        || lazy.origin != value.value.origin
        || !lazy.borrowed
        || accessor.as_str() != format!("{:?}::as_ref", lazy.ty)
        || !indirect.is_empty()
        || source.value != *lazy
        || !matches!(&source.kind, Kind::Value(Atom::Place))
    {
        return Err(Refusal::Constructor);
    }
    Ok((program, &ready.site))
}

fn field_schedule(
    recipe: &Recipe,
    id: usize,
    inner: &str,
) -> Result<Vec<FieldInitializer>, Refusal> {
    let factory = recipe.functions.get(&id).ok_or(Refusal::Constructor)?;
    let (module, _) = factory
        .identity
        .rsplit_once("::")
        .ok_or(Refusal::Constructor)?;
    let initializer = format!("{module}::initialize_regexes");
    let programs = recipe
        .initialization
        .get(&initializer)
        .ok_or(Refusal::Constructor)?;
    if recipe.initialization.len() != 1 {
        return Err(Refusal::Constructor);
    }
    let expected: BTreeSet<_> = programs.iter().map(String::as_str).collect();
    if expected.len() != programs.len() {
        return Err(Refusal::Constructor);
    }
    let Kind::Scope {
        label: None,
        steps,
        locals,
    } = &factory.body.kind
    else {
        return Err(Refusal::Constructor);
    };
    let [guard, success] = steps.as_slice() else {
        return Err(Refusal::Constructor);
    };
    if !locals.is_empty() {
        return Err(Refusal::Constructor);
    }
    readiness_guard(recipe, factory, guard, &initializer)?;
    let [(tag, cache)] = constructed_fields(success)? else {
        return Err(Refusal::Constructor);
    };
    if tag != "Some"
        || success.value.ty != factory.result
        || cache.value.ty != Ty::Cache(inner.to_owned())
    {
        return Err(Refusal::Constructor);
    }
    let fields = constructed_fields(cache)?;
    let mut seen_fields = BTreeSet::new();
    let mut seen_programs = BTreeSet::new();
    let mut completed = Vec::new();
    let mut initializers = Vec::new();
    for (ordinal, (field, value)) in fields.iter().enumerate() {
        let (program, early_return) = initializer_program(value, &factory.body.site)?;
        if !seen_fields.insert(field)
            || !seen_programs.insert(program)
            || !expected.contains(program)
        {
            return Err(Refusal::Constructor);
        }
        let mut lexical = cache.site.lexical.clone();
        lexical.push(ordinal);
        if value.site.function != id || value.site.lexical != lexical {
            return Err(Refusal::InitializerOrder);
        }
        initializers.push(FieldInitializer {
            field: field.clone(),
            program: program.to_owned(),
            site: value.site.clone(),
            early_return: early_return.clone(),
            completed_siblings: completed.clone(),
        });
        completed.push(field.clone());
    }
    if seen_programs != expected {
        return Err(Refusal::Constructor);
    }
    Ok(initializers)
}

// Factory-only DATA from the same matchers, without a graph or validation walk.
pub(in crate::schema_validation) fn factory_initializers_data(
    recipe: &Recipe,
    root: usize,
) -> Result<Vec<FieldInitializer>, Refusal> {
    let function = recipe.functions.get(&root).ok_or(Refusal::MissingRoot)?;
    let Ty::Option(result) = &function.result else {
        return Err(Refusal::Constructor);
    };
    let Ty::Cache(wrapper) = result.as_ref() else {
        return Err(Refusal::Constructor);
    };
    let (factory, inner, _) = factory_link(recipe, root, wrapper)?;
    field_schedule(recipe, factory, inner)
}

fn validation_entry(
    recipe: &Recipe,
    id: usize,
    wrapper: &str,
    factory: usize,
    inner: &str,
) -> Result<(), Refusal> {
    let function = recipe.functions.get(&id).ok_or(Refusal::MissingRoot)?;
    let [instance, cache] = function.parameters.as_slice() else {
        return Err(Refusal::CallbackOverlap);
    };
    if function.result != Ty::Bool
        || instance.ty != Ty::Value
        || !instance.borrowed
        || cache.ty != Ty::Cache(wrapper.to_owned())
        || !cache.borrowed
    {
        return Err(Refusal::CallbackOverlap);
    }
    let entry = single_expression(&function.body)?;
    let Kind::Call {
        target,
        arguments,
        evaluation,
    } = &entry.kind
    else {
        return Err(Refusal::CallbackOverlap);
    };
    let [input, context] = arguments.as_slice() else {
        return Err(Refusal::CallbackOverlap);
    };
    let target_function = recipe
        .functions
        .get(target)
        .ok_or(Refusal::CallbackOverlap)?;
    let factory_function = recipe.functions.get(&factory).ok_or(Refusal::Constructor)?;
    let (module, _) = factory_function
        .identity
        .rsplit_once("::")
        .ok_or(Refusal::Constructor)?;
    if target_function.identity != format!("{module}::entry_is_valid")
        || target_function.result != Ty::Bool
        || input != instance
        || !context.borrowed
        || context.ty != Ty::Cache(inner.to_owned())
        || context.origin
            != (Origin::Projection {
                base: Box::new(cache.origin.clone()),
                member: "__inner".to_owned(),
            })
        || evaluation.len() != arguments.len()
        || evaluation
            .iter()
            .zip(arguments)
            .any(|(expression, binding)| expression.value != *binding)
    {
        return Err(Refusal::CallbackOverlap);
    }
    Ok(())
}

fn empty_reset(function: &Function) -> bool {
    let [receiver] = function.parameters.as_slice() else {
        return false;
    };
    let Ty::Cache(owner) = &receiver.ty else {
        return false;
    };
    matches!(&function.body.kind, Kind::Scope { label: None, steps, locals } if steps.is_empty() && locals.is_empty())
        && function.identity == format!("{owner}::reset")
        && function.result == Ty::Unit
        && receiver.borrowed
}

fn cache_call(
    recipe: &Recipe,
    id: usize,
    function: &Function,
    target: usize,
    arguments: &[Binding],
) -> Result<(), Refusal> {
    let called = recipe.functions.get(&target).ok_or(Refusal::NotDerived)?;
    if arguments.len() != called.parameters.len() {
        return Err(Refusal::CacheEscape);
    }
    if cache_type(&called.result) {
        return Err(Refusal::CacheRebind);
    }
    let has_cache_argument = arguments.iter().any(|binding| cache_type(&binding.ty));
    let method = called.identity.rsplit("::").next();
    if has_cache_argument && method == Some("clone") {
        return Err(Refusal::CacheClone);
    }
    // The selected emitter calls a source-empty reset. Accept its matched body,
    // not a reset name, and do not claim its entry/frame/work costs are zero.
    if has_cache_argument && matches!(method, Some("reset" | "clear")) && !empty_reset(called) {
        return Err(Refusal::CacheReset);
    }
    for (actual, parameter) in arguments.iter().zip(&called.parameters) {
        if (cache_type(&actual.ty) || cache_type(&parameter.ty))
            && (actual.ty != parameter.ty
                || !actual.borrowed
                || !parameter.borrowed
                || !cache_parameter(actual, id, function))
        {
            return Err(Refusal::CacheEscape);
        }
    }
    Ok(())
}

fn cache_effect(recipe: &Recipe, id: usize, function: &Function, op: &Op) -> Result<(), Refusal> {
    if let Kind::Exit(_, Some(value)) = &op.kind
        && cache_type(&value.value.ty)
        && !matches!(&value.kind, Kind::Value(Atom::None))
    {
        return Err(Refusal::CacheEscape);
    }
    if let Kind::Evaluate(Action::Assign(target) | Action::AndAssign(target), _) = &op.kind
        && (cache_type(&target.ty) || cache_parameter(target, id, function))
    {
        return Err(Refusal::CacheRebind);
    }
    if let Kind::Bind { bindings, .. } = &op.kind
        && bindings.iter().any(|binding| cache_type(&binding.ty))
    {
        return Err(Refusal::CacheRebind);
    }
    if let Kind::Scope { locals, .. } = &op.kind
        && locals
            .iter()
            .any(|binding| cache_type(&binding.ty) && !binding.borrowed)
    {
        return Err(Refusal::CacheRebind);
    }
    if let Kind::Construct { fields, .. } = &op.kind
        && fields.iter().any(|(_, value)| cache_type(&value.value.ty))
    {
        return Err(Refusal::CacheEscape);
    }
    if let Kind::Iterate {
        receiver,
        parameters,
        ..
    }
    | Kind::Callback {
        receiver,
        parameters,
        ..
    } = &op.kind
        && (cache_type(&receiver.ty)
            || parameters.iter().any(|parameter| cache_type(&parameter.ty)))
    {
        return Err(Refusal::NotDerived);
    }
    primitive_cache_effect(id, function, op)?;
    if let Kind::Call {
        target, arguments, ..
    } = &op.kind
    {
        cache_call(recipe, id, function, *target, arguments)?;
    }
    if cache_type(&op.value.ty)
        && !matches!(&op.kind, Kind::Value(Atom::None))
        && (!op.value.borrowed || !cache_parameter(&op.value, id, function))
    {
        return Err(Refusal::CacheEscape);
    }
    Ok(())
}

fn primitive_cache_effect(id: usize, function: &Function, op: &Op) -> Result<(), Refusal> {
    let Kind::Primitive {
        lemma,
        callee,
        receiver,
        arguments,
        ..
    } = &op.kind
    else {
        return Ok(());
    };
    let cache_input = receiver
        .as_ref()
        .is_some_and(|binding| cache_type(&binding.ty))
        || arguments
            .iter()
            .any(|argument| cache_type(&argument.value.ty));
    if cache_input {
        match callee.rsplit("::").next() {
            Some("reset" | "clear") => return Err(Refusal::CacheReset),
            Some("clone") => return Err(Refusal::CacheClone),
            Some(_) | None => {}
        }
        if *lemma != Primitive::RegexSearch
            || callee != "Regex::search_half_with"
            || arguments.iter().any(|argument| {
                cache_type(&argument.value.ty)
                    && (!argument.value.borrowed || !cache_parameter(&argument.value, id, function))
            })
        {
            return Err(Refusal::NotDerived);
        }
    }
    if *lemma == Primitive::CacheConstruction {
        return Err(Refusal::CacheRebind);
    }
    Ok(())
}

fn validation_functions(
    recipe: &Recipe,
    root: usize,
    wrapper: &str,
    factory: usize,
    inner: &str,
) -> Result<BTreeSet<usize>, Refusal> {
    validation_entry(recipe, root, wrapper, factory, inner)?;
    // A source-coverage set only: neither visits nor invocation counts are work
    // bounds. The classifier already owns call typing and cycle refusal.
    let mut visited = BTreeSet::new();
    let mut pending = vec![root];
    while let Some(id) = pending.pop() {
        if !visited.insert(id) {
            continue;
        }
        let function = recipe.functions.get(&id).ok_or(Refusal::NotDerived)?;
        for parameter in &function.parameters {
            if cache_type(&parameter.ty)
                && (!parameter.borrowed
                    || !matches!(&parameter.ty, Ty::Cache(owner) if owner == wrapper || owner == inner))
            {
                return Err(Refusal::CacheEscape);
            }
        }
        inspect(&function.body, |op| {
            cache_effect(recipe, id, function, op)?;
            if let Kind::Call { target, .. } = &op.kind {
                pending.push(*target);
            }
            Ok(())
        })?;
    }
    Ok(visited)
}

fn primitive_storage_effects_are_complete(
    effects: impl Iterator<Item = Option<PrimitiveStorageEffect>>,
) -> bool {
    let mut saw_effect = false;
    for effect in effects {
        saw_effect = true;
        if effect.is_none() {
            return false;
        }
    }
    saw_effect
}

fn typed_method(receiver: Option<&Binding>, callee: &str, ty: &Ty, method: &str) -> bool {
    receiver
        .is_some_and(|binding| &binding.ty == ty && callee == format!("{:?}::{method}", binding.ty))
}

fn option_method(receiver: Option<&Binding>, callee: &str, method: &str) -> bool {
    receiver.is_some_and(|binding| {
        matches!(binding.ty, Ty::Option(_)) && callee == format!("{:?}::{method}", binding.ty)
    })
}

fn borrowed_iterator_result(receiver: &Ty, method: &str) -> Option<Ty> {
    match (receiver, method) {
        (Ty::Array, "iter") | (Ty::Map, "values") => Some(Ty::Iterator(Box::new(Ty::Value))),
        (Ty::Map, "iter") => Some(Ty::Iterator(Box::new(Ty::Tuple(vec![
            Ty::String,
            Ty::Value,
        ])))),
        (Ty::Map, "keys") => Some(Ty::Iterator(Box::new(Ty::String))),
        _ => None,
    }
}

fn borrowed_iterator_constructor(
    receiver_binding: Option<&Binding>,
    callee: &str,
    result_binding: Option<&Binding>,
) -> bool {
    let Some(receiver_data) = receiver_binding else {
        return false;
    };
    let Some(result_data) = result_binding else {
        return false;
    };
    let prefix = format!("{:?}::", receiver_data.ty);
    let Some(method) = callee.strip_prefix(&prefix) else {
        return false;
    };
    let Some(result_ty) = borrowed_iterator_result(&receiver_data.ty, method) else {
        return false;
    };
    receiver_data.borrowed
        && result_data.borrowed
        && receiver_data.place == result_data.place
        && receiver_data.origin == result_data.origin
        && result_data.ty == result_ty
}

// Binding-only R1 storage disposition; operand/pattern applicability is separate.
fn borrowed_string_decision(
    receiver_binding: Option<&Binding>,
    callee: &str,
    result_binding: Option<&Binding>,
) -> bool {
    matches!(callee, "str::pattern_decision" | "str::Eq" | "str::Ne")
        && receiver_binding.is_some_and(|binding| binding.ty == Ty::String && binding.borrowed)
        && result_binding.is_some_and(|binding| {
            binding.ty == Ty::Bool
                && !binding.borrowed
                && binding.place.is_empty()
                && binding.declaration.is_none()
                && matches!(&binding.origin, Origin::Temporary(_))
        })
}

fn primitive_access_storage_effect(
    helper: Primitive,
    callee: &str,
    receiver_binding: Option<&Binding>,
    result_binding: Option<&Binding>,
) -> Option<PrimitiveStorageEffect> {
    use PrimitiveStorageEffect as Effect;

    match helper {
        Primitive::ValueAccess
            if [
                (Ty::Value, "is_string"),
                (Ty::Value, "is_number"),
                (Ty::Value, "is_boolean"),
                (Ty::Value, "is_null"),
                (Ty::Value, "is_array"),
                (Ty::Value, "is_object"),
                (Ty::String, "is_empty"),
                (Ty::String, "len"),
                (Ty::Array, "is_empty"),
                (Ty::Array, "len"),
                (Ty::Map, "is_empty"),
                (Ty::Map, "len"),
            ]
            .iter()
            .any(|(ty, method)| typed_method(receiver_binding, callee, ty, method))
                || ["is_some", "as_ref"]
                    .iter()
                    .any(|method| option_method(receiver_binding, callee, method)) =>
        {
            Some(Effect::NoAdditionalHeap)
        }
        Primitive::StringAccess
            if typed_method(receiver_binding, callee, &Ty::String, "as_str")
                || typed_method(receiver_binding, callee, &Ty::String, "starts_with")
                || borrowed_string_decision(receiver_binding, callee, result_binding) =>
        {
            Some(Effect::NoAdditionalHeap)
        }
        Primitive::MapAccess
            if typed_method(receiver_binding, callee, &Ty::Map, "contains_key") =>
        {
            Some(Effect::NoAdditionalHeap)
        }
        Primitive::IteratorProtocol
            if borrowed_iterator_constructor(receiver_binding, callee, result_binding) =>
        {
            Some(Effect::NoAdditionalHeap)
        }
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
        | Primitive::Equality
        | Primitive::Uniqueness
        | Primitive::Cleanup => None,
    }
}

fn primitive_storage_effect(
    helper: Primitive,
    callee: &str,
    receiver_binding: Option<&Binding>,
    result_binding: Option<&Binding>,
) -> Option<PrimitiveStorageEffect> {
    use PrimitiveStorageEffect as Effect;

    if let Some(effect) =
        primitive_access_storage_effect(helper, callee, receiver_binding, result_binding)
    {
        return Some(effect);
    }

    match helper {
        Primitive::Numeric if callee == "jsonschema::__private::types::is_integer_draft4" => {
            Some(Effect::Draft4StringTemporary)
        }
        Primitive::Numeric
            if matches!(
                callee,
                "jsonschema::__private::numeric::ge"
                    | "jsonschema::__private::numeric::gt"
                    | "jsonschema::__private::numeric::le"
                    | "jsonschema::__private::numeric::lt"
                    | "jsonschema::__private::numeric::eq"
            ) =>
        {
            Some(Effect::NoAdditionalHeap)
        }
        Primitive::UuidFormat if callee == "crate::schema::staging::formats::uuid" => {
            Some(Effect::NoAdditionalHeap)
        }
        Primitive::HostnameFormat if callee == "crate::schema::staging::formats::hostname" => {
            Some(Effect::HostnameCallbackCache)
        }
        Primitive::StateMapConstruction
            if receiver_binding.is_none()
                && result_binding.is_some_and(|binding| {
                    !binding.borrowed
                        && binding.place.is_empty()
                        && binding.declaration.is_none()
                        && matches!(&binding.origin, Origin::Temporary(_))
                        && match (callee, &binding.ty) {
                            (
                                "std::collections::HashMap::new"
                                | "std::collections::HashMap::default",
                                Ty::Named(owner),
                            ) => owner == "StateMap",
                            ("std::hash::RandomState::default", Ty::Named(owner)) => {
                                owner == "std::hash::RandomState"
                            }
                            _ => false,
                        }
                }) =>
        {
            Some(Effect::ExistingCacheBundle)
        }
        Primitive::CacheConstruction
            if typed_method(receiver_binding, callee, &Ty::Regex, "create_cache") =>
        {
            Some(Effect::ExistingCacheBundle)
        }
        Primitive::RegexSearch
            if callee == "regex_automata::Input::new"
                || typed_method(receiver_binding, callee, &Ty::Input, "earliest") =>
        {
            Some(Effect::NoAdditionalHeap)
        }
        Primitive::RegexSearch
            if typed_method(receiver_binding, callee, &Ty::Regex, "search_half_with") =>
        {
            Some(Effect::ExistingCacheBundle)
        }
        Primitive::Readiness
            if receiver_binding.is_some_and(|binding| {
                matches!(binding.ty, Ty::LazyRegex(_))
                    && callee == format!("{:?}::as_ref", binding.ty)
            }) =>
        {
            Some(Effect::NoAdditionalHeap)
        }
        Primitive::Equality
        | Primitive::Uniqueness
        | Primitive::Cleanup
        | Primitive::Numeric
        | Primitive::UuidFormat
        | Primitive::HostnameFormat
        | Primitive::StateMapConstruction
        | Primitive::CacheConstruction
        | Primitive::RegexSearch
        | Primitive::Readiness
        | Primitive::ValueAccess
        | Primitive::StringAccess
        | Primitive::MapAccess
        | Primitive::IteratorProtocol => None,
    }
}

fn primitive_storage_sites(
    recipe: &Recipe,
    validation: &BTreeSet<usize>,
) -> Result<Vec<PrimitiveStorageSite>, Refusal> {
    let mut sites = Vec::new();
    for id in validation {
        let function = recipe.functions.get(id).ok_or(Refusal::MissingRoot)?;
        inspect(&function.body, |op| {
            if let Kind::Primitive {
                lemma,
                callee,
                receiver,
                ..
            } = &op.kind
            {
                sites.push(PrimitiveStorageSite {
                    site: op.site.clone(),
                    helper: *lemma,
                    callee: callee.clone(),
                    effect: primitive_storage_effect(
                        *lemma,
                        callee,
                        receiver.as_ref(),
                        Some(&op.value),
                    ),
                });
            }
            Ok(())
        })?;
    }
    sites.sort_by(|left, right| {
        (&left.site, left.helper, &left.callee).cmp(&(&right.site, right.helper, &right.callee))
    });
    Ok(sites)
}

fn callback_schedule(
    recipe: &Recipe,
    validation: &BTreeSet<usize>,
    wrapper: &str,
) -> Result<Vec<CallbackOverlap>, Refusal> {
    let mut callbacks = Vec::new();
    for (id, function) in &recipe.functions {
        inspect(&function.body, |op| {
            if let Kind::Primitive { lemma, .. } = &op.kind
                && matches!(lemma, Primitive::HostnameFormat | Primitive::UuidFormat)
            {
                if !validation.contains(id) || op.site.function != *id {
                    return Err(Refusal::CallbackOverlap);
                }
                callbacks.push(CallbackOverlap {
                    site: op.site.clone(),
                    helper: *lemma,
                    wrapper: wrapper.to_owned(),
                });
            }
            Ok(())
        })?;
    }
    Ok(callbacks)
}

// Source schedules retain cleanup obligations; none of these matches prices or
// discharges normal release, partial-prefix cleanup, library work or target frames.
fn derive_owner(recipe: &Recipe, roots: &NativeRoots) -> Result<OwnerSchedule, Refusal> {
    let factory_root = root_id(recipe, roots.factory.as_deref())?;
    let validation_root = root_id(recipe, roots.validation.as_deref())?;
    let wrapper = roots.wrapper.as_deref().ok_or(Refusal::CallbackOverlap)?;
    let (factory, inner, _) = factory_link(recipe, factory_root, wrapper)?;
    let initializers = field_schedule(recipe, factory, inner)?;
    let validation = validation_functions(recipe, validation_root, wrapper, factory, inner)?;
    let callbacks = callback_schedule(recipe, &validation, wrapper)?;
    let primitive_storage = primitive_storage_sites(recipe, &validation)?;
    Ok(OwnerSchedule {
        wrapper: wrapper.to_owned(),
        factory_root,
        validation_root,
        initializers,
        callbacks,
        primitive_storage,
    })
}

// Reuses the owner recognizer on supplied DATA. This entry does not capture a
// source body, seal an owner, price cleanup or establish source completeness.
pub(in crate::schema_validation) fn owner_schedule_data(
    recipe: &Recipe,
    graph: &Value,
    owner: &str,
    marker: &str,
) -> Result<OwnerSchedule, Refusal> {
    derive_owner(recipe, &native_roots(graph, owner, marker))
}

pub(super) fn check_sources<'a>(
    seed: &'a CapturedSeed,
    view: ValidationView<'a>,
) -> Result<CheckedBodies<'a, Result<OwnerAnalysis, Refusal>>, handoff::Refusal> {
    handoff::checked_bodies(seed, view, |body| {
        let analysis = operations::classify_source_body(body.syntax, &[], &[])
            .map_err(Refusal::Operations)
            .and_then(|operations| {
                let roots = native_roots(view.graph(), body.owner, body.marker);
                let schedule = derive_owner(operations.recipe(), &roots)?;
                schedule
                    .generated_field_lifecycle(operations.recipe())
                    .map(|_lifecycle| ())?;
                Ok(OwnerAnalysis {
                    owner: body.owner.to_owned(),
                    marker: body.marker.to_owned(),
                    operations,
                    schedule,
                })
            });
        Ok(analysis)
    })
}

#[cfg(test)]
mod tests {
    use super::{
        CallbackOverlap, FieldInitializer, NativeRoots, OwnerAnalysis, OwnerSchedule, Refusal,
        check_sources, derive_owner, native_roots,
    };
    use crate::schema_build::application::CapturedSeed;
    use crate::schema_bundle_heap::{BundleHeapError, CacheBundleHeap, format_peak};
    use crate::schema_formats::HOSTNAME_SOURCE;
    use crate::schema_heap_layout::HeapLayout;
    use crate::schema_hybrid_prefix::for_meta_pattern;
    use crate::schema_meta_heap::MetaCacheHeap;
    use crate::schema_residency::descriptor::ValidationView;
    use crate::schema_residency::with_current_descriptor;
    use crate::schema_validation::{
        handoff,
        operations::{
            self, BodyOperations, Primitive,
            model::{self, Action, Atom, Binding, Exit, Kind, Op, Origin, Recipe, Site, Ty},
        },
    };
    use regex_automata::{meta::Cache, nfa::thompson::NFA};
    use serde_json::Value;
    use std::ptr;
    use std::{
        collections::{BTreeMap, BTreeSet},
        iter,
    };

    fn row_string<'a>(row: &'a Value, key: &str) -> &'a str {
        row.get(key)
            .and_then(Value::as_str)
            .expect("required descriptor string")
    }

    fn descriptor_program_identity<'a>(
        graph: &'a Value,
        owner: &str,
        marker: &str,
        program: &str,
    ) -> &'a str {
        let declarations = graph["declarations"]
            .as_array()
            .expect("actual descriptor declaration rows");
        let mut owners = declarations.iter().filter(|declaration| {
            declaration["owner"].as_str() == Some(owner)
                && declaration["marker"].as_str() == Some(marker)
        });
        let declaration = owners.next().expect("actual owner and marker declaration");
        assert!(owners.next().is_none());
        let declared_programs = declaration["programs"]
            .as_array()
            .expect("actual declaration program rows");
        let symbol = program
            .rsplit_once("::")
            .expect("source initializer has a qualified symbol")
            .1;
        let mut program_matches = declared_programs
            .iter()
            .filter(|candidate| candidate["symbol"].as_str() == Some(symbol));
        let descriptor_program = program_matches
            .next()
            .expect("actual symbol has a descriptor program");
        assert!(program_matches.next().is_none());
        descriptor_program["identity"]
            .as_str()
            .expect("descriptor program identity")
    }

    fn callbacks(recipe: &Recipe) -> Vec<(Site, Primitive)> {
        let mut result = Vec::new();
        for function in recipe.functions.values() {
            model::walk(&function.body, &mut |op| {
                if let Kind::Primitive { lemma, .. } = &op.kind
                    && matches!(lemma, Primitive::HostnameFormat | Primitive::UuidFormat)
                {
                    result.push((op.site.clone(), *lemma));
                }
                Ok(())
            })
            .expect("shared recipe traversal");
        }
        result
    }

    fn assert_typed_storage_effect(
        helper: Primitive,
        ty: Ty,
        method: &str,
        expected: super::PrimitiveStorageEffect,
    ) {
        let callee = format!("{ty:?}::{method}");
        let receiver = Binding {
            ty,
            place: "source_receiver".to_owned(),
            borrowed: true,
            origin: Origin::Static("storage_effect_test".to_owned()),
            declaration: None,
        };
        assert_eq!(
            super::primitive_storage_effect(helper, &callee, Some(&receiver), None),
            Some(expected),
            "{callee}"
        );
    }

    fn assert_plain_storage_effect(
        helper: Primitive,
        callee: &str,
        expected: super::PrimitiveStorageEffect,
    ) {
        let result_type = match (helper, callee) {
            (
                Primitive::StateMapConstruction,
                "std::collections::HashMap::new" | "std::collections::HashMap::default",
            ) => Some("StateMap"),
            (Primitive::StateMapConstruction, "std::hash::RandomState::default") => {
                Some("std::hash::RandomState")
            }
            _ => None,
        };
        let result = result_type.map(|owner| Binding {
            ty: Ty::Named(owner.to_owned()),
            place: String::new(),
            borrowed: false,
            origin: Origin::Temporary(Site {
                function: 0,
                lexical: vec![0],
            }),
            declaration: None,
        });
        assert_eq!(
            super::primitive_storage_effect(helper, callee, None, result.as_ref()),
            Some(expected),
            "{callee}"
        );
    }

    fn borrowed_iterator_bindings(
        receiver_ty: Ty,
        method: &str,
        item_ty: Ty,
    ) -> (String, Binding, Binding) {
        let place = "source_iterator".to_owned();
        let origin = Origin::Static("storage_effect_test".to_owned());
        let callee = format!("{receiver_ty:?}::{method}");
        let receiver = Binding {
            ty: receiver_ty,
            place: place.clone(),
            borrowed: true,
            origin: origin.clone(),
            declaration: None,
        };
        let result = Binding {
            ty: Ty::Iterator(Box::new(item_ty)),
            place,
            borrowed: true,
            origin,
            declaration: None,
        };
        (callee, receiver, result)
    }

    fn borrowed_string_decision_bindings() -> (Binding, Binding) {
        let receiver = Binding {
            ty: Ty::String,
            place: "text".to_owned(),
            borrowed: true,
            origin: Origin::Parameter {
                function: 0,
                ordinal: 0,
            },
            declaration: None,
        };
        let result = Binding {
            ty: Ty::Bool,
            place: String::new(),
            borrowed: false,
            origin: Origin::Temporary(Site {
                function: 0,
                lexical: vec![0, 1],
            }),
            declaration: None,
        };
        (receiver, result)
    }

    #[test]
    fn borrowed_string_decision_storage_effects_match_reviewed_paths() {
        let (receiver, result) = borrowed_string_decision_bindings();
        for callee in ["str::pattern_decision", "str::Eq", "str::Ne"] {
            assert_eq!(
                super::primitive_storage_effect(
                    Primitive::StringAccess,
                    callee,
                    Some(&receiver),
                    Some(&result),
                ),
                Some(super::PrimitiveStorageEffect::NoAdditionalHeap),
                "{callee}",
            );
        }
    }

    #[test]
    fn borrowed_string_decision_storage_effects_refuse_unsupported_bindings_and_paths() {
        let (receiver, result) = borrowed_string_decision_bindings();
        for callee in ["str::pattern_decision", "str::Eq", "str::Ne"] {
            for invalid_receiver in [
                None,
                Some(Binding {
                    borrowed: false,
                    ..receiver.clone()
                }),
                Some(Binding {
                    ty: Ty::Scalar,
                    ..receiver.clone()
                }),
            ] {
                assert_eq!(
                    super::primitive_storage_effect(
                        Primitive::StringAccess,
                        callee,
                        invalid_receiver.as_ref(),
                        Some(&result),
                    ),
                    None,
                    "{callee}: {invalid_receiver:?}",
                );
            }
            for invalid_result in [
                None,
                Some(Binding {
                    ty: Ty::String,
                    ..result.clone()
                }),
                Some(Binding {
                    borrowed: true,
                    ..result.clone()
                }),
                Some(Binding {
                    place: receiver.place.clone(),
                    ..result.clone()
                }),
                Some(Binding {
                    origin: receiver.origin.clone(),
                    ..result.clone()
                }),
                Some(Binding {
                    declaration: Some(Site {
                        function: 0,
                        lexical: vec![0, 1],
                    }),
                    ..result.clone()
                }),
            ] {
                assert_eq!(
                    super::primitive_storage_effect(
                        Primitive::StringAccess,
                        callee,
                        Some(&receiver),
                        invalid_result.as_ref(),
                    ),
                    None,
                    "{callee}: {invalid_result:?}",
                );
            }
        }
        for callee in [
            "str::Lt",
            "str::Le",
            "str::Gt",
            "str::Ge",
            "str::equals",
            "unreviewed::pattern_decision",
        ] {
            assert_eq!(
                super::primitive_storage_effect(
                    Primitive::StringAccess,
                    callee,
                    Some(&receiver),
                    Some(&result),
                ),
                None,
                "{callee}",
            );
        }
    }

    #[test]
    fn borrowed_string_decision_storage_effects_match_lowered_results() {
        let syntax = syn::parse_quote! {
            fn is_valid(instance: &serde_json::Value) -> bool {
                match instance {
                    serde_json::Value::String(text) => {
                        matches!(text.as_str(), "na" | "eu")
                            && (match text.as_str() {
                                "ap" => true,
                                _ => false,
                            })
                            && text.as_str() == "na"
                            && text.as_str() != "eu"
                    }
                    _ => true,
                }
            }
        };
        let operations = operations::classify_source_body(&syntax, &[], &[]).unwrap();
        let mut decisions = Vec::new();
        for function in operations.recipe().functions.values() {
            model::walk(&function.body, &mut |op| {
                if let Kind::Primitive {
                    lemma: Primitive::StringAccess,
                    callee,
                    receiver,
                    ..
                } = &op.kind
                    && matches!(
                        callee.as_str(),
                        "str::pattern_decision" | "str::Eq" | "str::Ne"
                    )
                {
                    let binding = receiver.as_ref().unwrap();
                    assert_eq!(binding.ty, Ty::String);
                    assert!(binding.borrowed);
                    assert_eq!(
                        op.value,
                        Binding {
                            ty: Ty::Bool,
                            place: String::new(),
                            borrowed: false,
                            origin: Origin::Temporary(op.site.clone()),
                            declaration: None,
                        },
                    );
                    assert_eq!(
                        super::primitive_storage_effect(
                            Primitive::StringAccess,
                            callee,
                            receiver.as_ref(),
                            Some(&op.value),
                        ),
                        Some(super::PrimitiveStorageEffect::NoAdditionalHeap),
                        "{callee}",
                    );
                    decisions.push(callee.clone());
                }
                Ok(())
            })
            .unwrap();
        }
        decisions.sort();
        assert_eq!(
            decisions,
            vec![
                "str::Eq".to_owned(),
                "str::Ne".to_owned(),
                "str::pattern_decision".to_owned(),
                "str::pattern_decision".to_owned(),
            ],
        );
    }

    #[test]
    fn primitive_storage_effects_match_reviewed_callee_and_receiver_types() {
        use super::PrimitiveStorageEffect as Effect;

        let numeric = [
            (
                "jsonschema::__private::types::is_integer_draft4",
                Effect::Draft4StringTemporary,
            ),
            (
                "jsonschema::__private::numeric::ge",
                Effect::NoAdditionalHeap,
            ),
            (
                "jsonschema::__private::numeric::gt",
                Effect::NoAdditionalHeap,
            ),
            (
                "jsonschema::__private::numeric::le",
                Effect::NoAdditionalHeap,
            ),
            (
                "jsonschema::__private::numeric::lt",
                Effect::NoAdditionalHeap,
            ),
            (
                "jsonschema::__private::numeric::eq",
                Effect::NoAdditionalHeap,
            ),
        ];
        assert_eq!(numeric.len(), 6);
        for (callee, effect) in numeric {
            assert_plain_storage_effect(Primitive::Numeric, callee, effect);
        }

        let state_map_constructors = [
            "std::collections::HashMap::new",
            "std::collections::HashMap::default",
            "std::hash::RandomState::default",
        ];
        assert_eq!(state_map_constructors.len(), 3);
        for callee in state_map_constructors {
            assert_plain_storage_effect(
                Primitive::StateMapConstruction,
                callee,
                Effect::ExistingCacheBundle,
            );
        }
        assert_plain_storage_effect(
            Primitive::UuidFormat,
            "crate::schema::staging::formats::uuid",
            Effect::NoAdditionalHeap,
        );
        assert_plain_storage_effect(
            Primitive::HostnameFormat,
            "crate::schema::staging::formats::hostname",
            Effect::HostnameCallbackCache,
        );

        let typed_effects = [
            (
                Primitive::CacheConstruction,
                Ty::Regex,
                "create_cache",
                Effect::ExistingCacheBundle,
            ),
            (
                Primitive::RegexSearch,
                Ty::Input,
                "earliest",
                Effect::NoAdditionalHeap,
            ),
            (
                Primitive::RegexSearch,
                Ty::Regex,
                "search_half_with",
                Effect::ExistingCacheBundle,
            ),
            (
                Primitive::Readiness,
                Ty::LazyRegex("hostname".to_owned()),
                "as_ref",
                Effect::NoAdditionalHeap,
            ),
        ];
        assert_eq!(typed_effects.len(), 4);
        for (helper, ty, method, effect) in typed_effects {
            assert_typed_storage_effect(helper, ty, method, effect);
        }
        assert_plain_storage_effect(
            Primitive::RegexSearch,
            "regex_automata::Input::new",
            Effect::NoAdditionalHeap,
        );
    }

    #[test]
    fn iterator_and_accessor_storage_effects_match_exact_types() {
        use super::PrimitiveStorageEffect as Effect;

        let iterator_constructors = [
            (Ty::Array, "iter", Ty::Value),
            (Ty::Map, "iter", Ty::Tuple(vec![Ty::String, Ty::Value])),
            (Ty::Map, "values", Ty::Value),
            (Ty::Map, "keys", Ty::String),
        ];
        assert_eq!(iterator_constructors.len(), 4);
        for (receiver_ty, method, item_ty) in iterator_constructors {
            let (callee, receiver, result) =
                borrowed_iterator_bindings(receiver_ty, method, item_ty);
            assert_eq!(
                super::primitive_storage_effect(
                    Primitive::IteratorProtocol,
                    &callee,
                    Some(&receiver),
                    Some(&result),
                ),
                Some(Effect::NoAdditionalHeap),
                "{callee}"
            );
        }

        let value_access = [
            (Ty::Value, "is_string"),
            (Ty::Value, "is_number"),
            (Ty::Value, "is_boolean"),
            (Ty::Value, "is_null"),
            (Ty::Value, "is_array"),
            (Ty::Value, "is_object"),
            (Ty::String, "is_empty"),
            (Ty::String, "len"),
            (Ty::Array, "is_empty"),
            (Ty::Array, "len"),
            (Ty::Map, "is_empty"),
            (Ty::Map, "len"),
            (Ty::Option(Box::new(Ty::Value)), "is_some"),
            (Ty::Option(Box::new(Ty::Value)), "as_ref"),
        ];
        assert_eq!(value_access.len(), 14);
        for (ty, method) in value_access {
            assert_typed_storage_effect(
                Primitive::ValueAccess,
                ty,
                method,
                Effect::NoAdditionalHeap,
            );
        }
        let specialized_accessors = [
            (Primitive::StringAccess, Ty::String, "as_str"),
            (Primitive::StringAccess, Ty::String, "starts_with"),
            (Primitive::MapAccess, Ty::Map, "contains_key"),
        ];
        assert_eq!(specialized_accessors.len(), 3);
        for (helper, ty, method) in specialized_accessors {
            assert_typed_storage_effect(helper, ty, method, Effect::NoAdditionalHeap);
        }
        assert_iterator_storage_effects_match_lowered_results();
    }

    #[test]
    fn primitive_storage_effects_refuse_unmatched_callee_and_receiver_types() {
        assert_state_map_storage_effects_refuse_wrong_result_types_and_ownership();
        assert_eq!(
            super::primitive_storage_effect(
                Primitive::Numeric,
                "fake::is_integer_draft4",
                None,
                None,
            ),
            None
        );
        assert_eq!(
            super::primitive_storage_effect(
                Primitive::StateMapConstruction,
                "std::collections::HashMap::new",
                None,
                None,
            ),
            None
        );
        let wrong_receiver = Binding {
            ty: Ty::Input,
            place: "source_receiver".to_owned(),
            borrowed: true,
            origin: Origin::Static("storage_effect_test".to_owned()),
            declaration: None,
        };
        assert_eq!(
            super::primitive_storage_effect(
                Primitive::CacheConstruction,
                "Regex::create_cache",
                Some(&wrong_receiver),
                None,
            ),
            None
        );
        assert_eq!(
            super::primitive_storage_effect(
                Primitive::Readiness,
                "Option(Regex)::as_ref",
                Some(&Binding {
                    ty: Ty::Option(Box::new(Ty::Regex)),
                    place: "source_receiver".to_owned(),
                    borrowed: true,
                    origin: Origin::Static("storage_effect_test".to_owned()),
                    declaration: None,
                }),
                None,
            ),
            None
        );
        let lazy_receiver = Binding {
            ty: Ty::LazyRegex("hostname".to_owned()),
            place: "source_receiver".to_owned(),
            borrowed: true,
            origin: Origin::Static("storage_effect_test".to_owned()),
            declaration: None,
        };
        assert_eq!(
            super::primitive_storage_effect(
                Primitive::Readiness,
                "unreviewed::as_ref",
                Some(&lazy_receiver),
                None,
            ),
            None
        );
    }

    #[test]
    fn iterator_storage_effects_refuse_mismatched_ownership() {
        let (map_iter_callee, map_iter_receiver, wrong_result) =
            borrowed_iterator_bindings(Ty::Map, "iter", Ty::Value);
        assert_eq!(
            super::primitive_storage_effect(
                Primitive::IteratorProtocol,
                &map_iter_callee,
                Some(&map_iter_receiver),
                Some(&wrong_result),
            ),
            None
        );
        let (_, array_receiver, array_result) =
            borrowed_iterator_bindings(Ty::Array, "iter", Ty::Value);
        assert_eq!(
            super::primitive_storage_effect(
                Primitive::IteratorProtocol,
                "Array::unreviewed",
                Some(&array_receiver),
                Some(&array_result),
            ),
            None
        );
        let (owned_callee, mut owned_receiver, owned_result) =
            borrowed_iterator_bindings(Ty::Array, "iter", Ty::Value);
        owned_receiver.borrowed = false;
        assert_eq!(
            super::primitive_storage_effect(
                Primitive::IteratorProtocol,
                &owned_callee,
                Some(&owned_receiver),
                Some(&owned_result),
            ),
            None
        );
        let (missing_result_callee, missing_result_receiver, _) =
            borrowed_iterator_bindings(Ty::Array, "iter", Ty::Value);
        assert_eq!(
            super::primitive_storage_effect(
                Primitive::IteratorProtocol,
                &missing_result_callee,
                Some(&missing_result_receiver),
                None,
            ),
            None
        );
        let (unborrowed_callee, unborrowed_receiver, mut unborrowed_result) =
            borrowed_iterator_bindings(Ty::Array, "iter", Ty::Value);
        unborrowed_result.borrowed = false;
        assert_eq!(
            super::primitive_storage_effect(
                Primitive::IteratorProtocol,
                &unborrowed_callee,
                Some(&unborrowed_receiver),
                Some(&unborrowed_result),
            ),
            None
        );
        let (moved_callee, moved_receiver, mut moved_result) =
            borrowed_iterator_bindings(Ty::Array, "iter", Ty::Value);
        moved_result.place = "other_place".to_owned();
        assert_eq!(
            super::primitive_storage_effect(
                Primitive::IteratorProtocol,
                &moved_callee,
                Some(&moved_receiver),
                Some(&moved_result),
            ),
            None
        );
        let (detached_callee, detached_receiver, mut detached_result) =
            borrowed_iterator_bindings(Ty::Array, "iter", Ty::Value);
        detached_result.origin = Origin::Static("other_origin".to_owned());
        assert_eq!(
            super::primitive_storage_effect(
                Primitive::IteratorProtocol,
                &detached_callee,
                Some(&detached_receiver),
                Some(&detached_result),
            ),
            None
        );
    }

    fn assert_iterator_storage_effects_match_lowered_results() {
        let syntax = syn::parse_quote! {
            fn is_valid(instance: &serde_json::Value) -> bool {
                match instance {
                    serde_json::Value::Array(arr) => arr.iter().all(|value| value.is_null()),
                    serde_json::Value::Object(obj) => {
                        obj.iter().all(|(key, value)| value.is_null())
                            && obj.values().all(|value| value.is_null())
                            && obj.keys().all(|key| key.is_empty())
                    }
                    _ => true,
                }
            }
        };
        let operations = operations::classify_source_body(&syntax, &[], &[])
            .expect("borrowed iterator source passes the shared lowerer");
        let mut constructors = BTreeSet::new();
        for function in operations.recipe().functions.values() {
            model::walk(&function.body, &mut |op| {
                if let Kind::Primitive {
                    lemma: Primitive::IteratorProtocol,
                    callee,
                    receiver,
                    ..
                } = &op.kind
                {
                    assert_eq!(
                        super::primitive_storage_effect(
                            Primitive::IteratorProtocol,
                            callee,
                            receiver.as_ref(),
                            Some(&op.value),
                        ),
                        Some(super::PrimitiveStorageEffect::NoAdditionalHeap),
                    );
                    constructors.insert(callee.clone());
                }
                Ok(())
            })
            .expect("walk the lowered iterator constructors");
        }
        assert_eq!(
            constructors,
            BTreeSet::from([
                "Array::iter".to_owned(),
                "Map::iter".to_owned(),
                "Map::values".to_owned(),
                "Map::keys".to_owned(),
            ]),
        );
    }

    fn assert_state_map_storage_effects_refuse_wrong_result_types_and_ownership() {
        let result = Binding {
            ty: Ty::Named("StateMap".to_owned()),
            place: String::new(),
            borrowed: false,
            origin: Origin::Temporary(Site {
                function: 0,
                lexical: vec![0],
            }),
            declaration: None,
        };
        for (callee, ty) in [
            ("std::collections::HashMap::new", Ty::Map),
            (
                "std::collections::HashMap::default",
                Ty::Named("std::hash::RandomState".to_owned()),
            ),
            ("std::hash::RandomState::default", result.ty.clone()),
            ("unreviewed::StateMap::new", result.ty.clone()),
        ] {
            let mut wrong_result = result.clone();
            wrong_result.ty = ty;
            assert_eq!(
                super::primitive_storage_effect(
                    Primitive::StateMapConstruction,
                    callee,
                    None,
                    Some(&wrong_result),
                ),
                None,
                "{callee}",
            );
        }
        let mut borrowed_result = result.clone();
        borrowed_result.borrowed = true;
        assert_eq!(
            super::primitive_storage_effect(
                Primitive::StateMapConstruction,
                "std::collections::HashMap::new",
                None,
                Some(&borrowed_result),
            ),
            None,
        );
        assert_eq!(
            super::primitive_storage_effect(
                Primitive::StateMapConstruction,
                "std::collections::HashMap::new",
                Some(&result),
                Some(&result),
            ),
            None,
        );
    }

    #[test]
    fn unreviewed_primitive_storage_effects_refuse() {
        let unclassified = [
            (Primitive::Equality, "jsonschema::__private::cmp::equal"),
            (Primitive::Equality, "serde_json::Value::eq"),
            (
                Primitive::Uniqueness,
                "jsonschema::__private::unique_items::is_unique",
            ),
            (Primitive::Cleanup, "std::mem::drop"),
        ];
        assert_eq!(unclassified.len(), 4);
        for (helper, callee) in unclassified {
            assert_eq!(
                super::primitive_storage_effect(helper, callee, None, None),
                None,
                "unreviewed effect must keep storage incomplete: {callee}"
            );
        }
    }

    fn expected_initializers(
        recipe: &Recipe,
        factory_root: usize,
        declaration: &Value,
    ) -> Vec<FieldInitializer> {
        let mut factories = Vec::new();
        let public_factory = recipe.functions.get(&factory_root).expect("public factory");
        model::walk(&public_factory.body, &mut |op| {
            if let Kind::Call { target, .. } = &op.kind
                && recipe
                    .functions
                    .get(target)
                    .expect("classified call target")
                    .identity
                    .ends_with("::new_search_cache")
            {
                factories.push(*target);
            }
            Ok(())
        })
        .expect("public factory recipe");
        assert_eq!(factories.len(), 1);
        let factory_id = *factories.first().expect("single inner factory");
        let factory = recipe.functions.get(&factory_id).expect("inner factory");
        let Kind::Scope { steps, .. } = &factory.body.kind else {
            panic!("inner factory scope");
        };
        let Kind::Construct {
            fields: some_fields,
            ..
        } = &steps.last().unwrap().kind
        else {
            panic!("inner factory Some constructor");
        };
        assert_eq!(some_fields.len(), 1);
        let (tag, cache) = some_fields.first().expect("single Some field");
        assert_eq!(tag.as_str(), "Some");
        let Kind::Construct { fields, .. } = &cache.kind else {
            panic!("inner cache field constructor");
        };
        let expected: Vec<FieldInitializer> = fields
            .iter()
            .enumerate()
            .map(|(ordinal, (field, value))| {
                assert_eq!(
                    value.value.ty,
                    Ty::Cache("regex_automata::meta::Cache".into())
                );
                assert_eq!(value.site.function, factory_id);
                let Origin::Static(program) = &value.value.origin else {
                    panic!("initializer's complete static program identity");
                };
                let Kind::Primitive { arguments, .. } = &value.kind else {
                    panic!("cache constructor primitive");
                };
                let [ready] = arguments.as_slice() else {
                    panic!("single readiness argument");
                };
                assert!(matches!(&ready.kind, Kind::Exit(Exit::TryNone(target), _) if *target == factory.body.site));
                FieldInitializer {
                    field: field.clone(),
                    program: program.clone(),
                    site: value.site.clone(),
                    early_return: ready.site.clone(),
                    completed_siblings: fields
                        .get(..ordinal)
                        .expect("preceding field prefix")
                        .iter()
                        .map(|row| row.0.clone())
                        .collect(),
                }
            })
            .collect();
        assert_initializer_programs(recipe, &factory.identity, declaration, &expected);
        expected
    }

    fn assert_initializer_programs(
        recipe: &Recipe,
        factory_identity: &str,
        declaration: &Value,
        initializers: &[FieldInitializer],
    ) {
        let programs: BTreeSet<_> = initializers.iter().map(|row| row.program.clone()).collect();
        assert_eq!(programs.len(), initializers.len());
        let module = factory_identity.rsplit_once("::").unwrap().0;
        let declared = declaration
            .get("programs")
            .and_then(Value::as_array)
            .expect("descriptor programs");
        let declared_programs: BTreeSet<_> = declared
            .iter()
            .map(|row| format!("{module}::{}", row_string(row, "symbol")))
            .collect();
        assert_eq!(declared_programs.len(), declared.len());
        assert_eq!(programs, declared_programs);
        let initialized: Vec<_> = recipe.initialization.values().flatten().cloned().collect();
        let initialized_programs: BTreeSet<_> = initialized.iter().cloned().collect();
        assert_eq!(initialized_programs.len(), initialized.len());
        assert_eq!(programs, initialized_programs);
    }

    fn assert_owner(analysis: &OwnerAnalysis, declaration: &Value, roots: &NativeRoots) {
        assert_eq!(analysis.owner, row_string(declaration, "owner"));
        assert_eq!(analysis.marker, row_string(declaration, "marker"));
        let recipe = analysis.operations.recipe();
        let schedule = &analysis.schedule;
        let wrapper = roots.wrapper.as_ref().expect("checked native wrapper");
        assert_eq!(&schedule.wrapper, wrapper);
        let root_id = |candidate: &Option<String>| {
            let name = candidate.as_deref().expect("checked native root");
            let mut matching = recipe
                .functions
                .iter()
                .filter(|(_, function)| function.identity == name);
            let (id, _) = matching.next().expect("exact recipe root");
            assert!(matching.next().is_none());
            assert!(recipe.roots.contains(id));
            *id
        };
        let factory_root = root_id(&roots.factory);
        let validation_root = root_id(&roots.validation);
        assert_eq!(schedule.factory_root, factory_root);
        assert_eq!(schedule.validation_root, validation_root);
        let initializers = expected_initializers(recipe, factory_root, declaration);
        assert_eq!(schedule.initializers.len(), initializers.len());
        for (actual, expected) in schedule.initializers.iter().zip(&initializers) {
            assert_eq!(actual.field, expected.field);
            assert_eq!(actual.program, expected.program);
            assert_eq!(actual.site, expected.site);
            assert_eq!(actual.completed_siblings, expected.completed_siblings);
            assert_eq!(actual.early_return, expected.early_return);
        }
        let callbacks = callbacks(recipe)
            .into_iter()
            .map(|(site, helper)| CallbackOverlap {
                site,
                helper,
                wrapper: wrapper.clone(),
            })
            .collect::<Vec<_>>();
        assert_eq!(schedule.callbacks.len(), callbacks.len());
        for (actual, expected) in schedule.callbacks.iter().zip(&callbacks) {
            assert_eq!(actual.site, expected.site);
            assert_eq!(actual.helper, expected.helper);
        }
        for callback in &schedule.callbacks {
            assert_eq!(&callback.wrapper, wrapper);
        }
        assert_primitive_storage_schedule(recipe, schedule, wrapper, factory_root, validation_root);
    }

    fn assert_primitive_storage_schedule(
        recipe: &Recipe,
        schedule: &OwnerSchedule,
        wrapper: &str,
        factory_root: usize,
        validation_root: usize,
    ) {
        let (factory, inner, _) = super::factory_link(recipe, factory_root, wrapper)
            .expect("source-linked cache factory");
        let validation =
            super::validation_functions(recipe, validation_root, wrapper, factory, inner)
                .expect("source validation call closure");
        let mut expected_primitives = Vec::new();
        for function_id in &validation {
            let function = recipe.functions.get(function_id).expect("source function");
            model::walk(&function.body, &mut |op| {
                if let Kind::Primitive { lemma, callee, .. } = &op.kind {
                    expected_primitives.push((op.site.clone(), *lemma, callee.clone()));
                }
                Ok(())
            })
            .expect("walk source primitive sites");
        }
        expected_primitives.sort();
        let actual_primitives = schedule
            .primitive_storage
            .iter()
            .map(|row| (row.site.clone(), row.helper, row.callee.clone()))
            .collect::<Vec<_>>();
        assert_eq!(actual_primitives, expected_primitives);
        assert!(!super::primitive_storage_effects_are_complete(iter::empty()));
        let mut replaced_effect = false;
        if !schedule
            .primitive_storage
            .iter()
            .any(|row| row.effect.is_some())
        {
            panic!("each owner reaches a primitive with a reviewed storage disposition");
        }
        let unknown_effect = schedule.primitive_storage.iter().map(|row| {
            if !replaced_effect && row.effect.is_some() {
                replaced_effect = true;
                None
            } else {
                row.effect
            }
        });
        assert!(!super::primitive_storage_effects_are_complete(
            unknown_effect
        ));
        for row in &schedule.primitive_storage {
            if row.helper == Primitive::Numeric
                && row.callee == "jsonschema::__private::types::is_integer_draft4"
            {
                assert_eq!(
                    row.effect,
                    Some(super::PrimitiveStorageEffect::Draft4StringTemporary)
                );
            }
        }
    }

    #[test]
    fn actual_cache_lifetimes_cover_discovered_owners() {
        with_current_descriptor(|seed, descriptor, _dependencies| {
            let view = descriptor.validation_view().unwrap();
            let declarations = view.graph()["declarations"].as_array().unwrap();
            assert!(!declarations.is_empty());
            assert!(
                declarations
                    .iter()
                    .any(|row| !row["programs"].as_array().unwrap().is_empty())
            );
            assert!(
                declarations
                    .iter()
                    .any(|row| row["programs"].as_array().unwrap().is_empty())
            );
            for row in declarations {
                let roots = native_roots(
                    view.graph(),
                    row["owner"].as_str().unwrap(),
                    row["marker"].as_str().unwrap(),
                );
                assert!(roots.factory.is_some());
                assert!(roots.validation.is_some());
                assert!(roots.wrapper.is_some());
            }
            let check_result = check_sources(seed, view);
            assert!(
                check_result.is_ok(),
                "actual source must first pass the sealed handoff"
            );
            let checked = check_result.unwrap();
            assert_eq!(checked.recheck(view), Ok(()));
            assert_eq!(checked.analyses().len(), declarations.len());
            for result in checked.analyses() {
                if let Err(Refusal::Operations(reason)) = result {
                    panic!(
                        "actual body classification must precede lifetime derivation: {reason:?}"
                    );
                }
            }
            assert!(
                checked.analyses().iter().all(Result::is_ok),
                "actual cache source schedules must be derived"
            );
            let actual = checked
                .analyses()
                .iter()
                .map(|row| row.as_ref().unwrap().owner.as_str())
                .collect::<BTreeSet<_>>();
            let expected = declarations
                .iter()
                .map(|row| row["owner"].as_str().unwrap())
                .collect::<BTreeSet<_>>();
            assert_eq!(actual, expected);
            let mut programs = BTreeMap::new();
            for (program, pattern, nfas) in view.programs() {
                assert!(
                    programs
                        .insert(program.to_owned(), (pattern.to_owned(), nfas))
                        .is_none(),
                    "program identities are unique in the actual descriptor"
                );
            }
            for result in checked.analyses() {
                let analysis = result.as_ref().unwrap();
                let declaration = declarations
                    .iter()
                    .find(|row| row["owner"] == analysis.owner)
                    .unwrap();
                let roots = native_roots(view.graph(), &analysis.owner, &analysis.marker);
                assert_owner(analysis, declaration, &roots);
                assert_actual_field_lifecycle(analysis);
                assert_actual_component_phases(analysis, view, &programs);
            }
            let mut changed = CapturedSeed {
                identity_sha256: seed.identity_sha256.clone(),
                manifest_bytes: seed.manifest_bytes.clone(),
                rust: seed.rust.clone(),
                build_root: seed.build_root.clone(),
                out_dir: seed.out_dir.clone(),
                snapshots: seed.snapshots.clone(),
            };
            changed.rust.push(b' ');
            assert_ne!(changed.rust, seed.rust);
            assert_eq!(
                check_sources(&changed, view).map(|_checked| ()),
                Err(handoff::Refusal::Binding)
            );
            assert_eq!(checked.recheck(view), Ok(()));
            Ok(())
        })
        .unwrap();
    }

    fn assert_actual_field_lifecycle(analysis: &OwnerAnalysis) {
        let recipe = analysis.operations.recipe();
        let lifecycle = analysis
            .schedule
            .generated_field_lifecycle(recipe)
            .expect("actual source schedule has a generated lifecycle");
        let factory = recipe
            .functions
            .get(&analysis.schedule.factory_root)
            .expect("actual source factory root");
        let mapped = super::single_expression(&factory.body).expect("single cache mapping");
        let (cache_factory_root, _, _) = super::factory_link(
            recipe,
            analysis.schedule.factory_root,
            &analysis.schedule.wrapper,
        )
        .expect("actual cache factory link");
        let cache_factory = recipe
            .functions
            .get(&cache_factory_root)
            .expect("actual inner cache factory");
        let Kind::Scope { steps, .. } = &cache_factory.body.kind else {
            panic!("actual inner factory scope")
        };
        let [readiness, _] = steps.as_slice() else {
            panic!("actual readiness and construction steps")
        };
        let Kind::Choice { arms, .. } = &readiness.kind else {
            panic!("actual readiness choice")
        };
        let [failure, _] = arms.as_slice() else {
            panic!("actual readiness failure and success arms")
        };
        let readiness_none =
            super::single_expression(&failure.body).expect("actual readiness None expression");
        let (
            transfer_site,
            protocol,
            callee,
            constructor,
            inner_cache_type,
            input,
            payload,
            transferred_field,
            destination,
            output,
        ) = lifecycle.option_map_transfer().parts();
        assert_eq!(transfer_site, &mapped.site);
        assert_eq!(protocol, Primitive::ValueAccess);
        assert_eq!(callee, "Option::map");
        assert_option_map_constructor_type(constructor, inner_cache_type);
        assert_eq!(transferred_field, "__inner");
        assert_eq!(destination, payload);
        assert_eq!(input.ty, Ty::Option(Box::new(payload.ty.clone())));
        assert_eq!(
            output.ty,
            Ty::Option(Box::new(Ty::Cache(analysis.schedule.wrapper.clone())))
        );

        let expected_drops = analysis
            .schedule
            .initializers
            .iter()
            .map(|initializer| {
                let (field, program, site, _) = initializer.parts();
                (field, program, site)
            })
            .collect::<Vec<_>>();
        assert_eq!(
            lifecycle.on_wrapper_drop().duties().collect::<Vec<_>>(),
            expected_drops,
            "every actual cache field is owned by the wrapper drop"
        );

        let (readiness_site, readiness_drops) = lifecycle.initial_readiness().on_none();
        assert_eq!(readiness_site, &readiness_none.site);
        assert!(readiness_drops.duties().next().is_none());
        let (readiness_unwind_site, readiness_unwind_drops) =
            lifecycle.initial_readiness().on_unwind_in_region();
        assert_eq!(readiness_unwind_site, &readiness.site);
        assert!(readiness_unwind_drops.duties().next().is_none());
        let field_cleanups = lifecycle.field_initializers();
        assert_eq!(field_cleanups.len(), analysis.schedule.initializers.len());
        for (index, cleanup) in field_cleanups.enumerate() {
            let initializer = &analysis.schedule.initializers[index];
            let expected_prefix = analysis
                .schedule
                .initializers
                .iter()
                .take(index)
                .map(|completed| {
                    let (field, program, site, _) = completed.parts();
                    (field, program, site)
                })
                .collect::<Vec<_>>();
            let (none_site, none_drops) = cleanup.on_none();
            assert_eq!(none_site, &initializer.early_return);
            assert_eq!(none_drops.duties().collect::<Vec<_>>(), expected_prefix);

            let (unwind_site, unwind_drops) = cleanup.on_unwind_in_region();
            assert_eq!(unwind_site, &initializer.site);
            assert_eq!(unwind_drops.duties().collect::<Vec<_>>(), expected_prefix);
        }
    }

    fn assert_option_map_constructor_type(constructor: &str, inner_cache_type: &str) {
        let (constructor_module, constructor_name) = constructor
            .rsplit_once("::")
            .expect("cache constructor identity is qualified");
        let expected_inner_type = format!("{constructor_module}::__SearchCache");
        assert_eq!(constructor_name, "new_search_cache");
        assert_eq!(inner_cache_type, expected_inner_type.as_str());
    }

    fn assert_actual_component_phases(
        analysis: &OwnerAnalysis,
        view: ValidationView<'_>,
        programs: &BTreeMap<String, (String, [&NFA; 2])>,
    ) {
        let schedule = &analysis.schedule;
        let layout = HeapLayout::new(size_of::<usize>(), 16).expect("reviewed native cache layout");
        let program_peak = |identity: &str| {
            let (pattern, nfas) = programs
                .get(identity)
                .expect("actual descriptor contains each initialized regex program");
            MetaCacheHeap::from_nfas(*nfas, 0x0001_0000, layout, || for_meta_pattern(pattern))
                .expect("actual retained NFAs admit the reviewed conditional cache component")
                .peak
        };
        let program_peaks = schedule
            .initializers()
            .map(|(_, program, _, _)| {
                let identity = descriptor_program_identity(
                    view.graph(),
                    &analysis.owner,
                    &analysis.marker,
                    program,
                );
                (program.to_owned(), program_peak(identity))
            })
            .collect::<Vec<_>>();
        let callback_formats = schedule
            .callbacks()
            .map(|(_, helper, _)| match helper {
                Primitive::HostnameFormat => "hostname",
                Primitive::UuidFormat => "uuid",
                Primitive::StateMapConstruction
                | Primitive::ValueAccess
                | Primitive::StringAccess
                | Primitive::MapAccess
                | Primitive::IteratorProtocol
                | Primitive::Numeric
                | Primitive::RegexSearch
                | Primitive::CacheConstruction
                | Primitive::Readiness
                | Primitive::Equality
                | Primitive::Uniqueness
                | Primitive::Cleanup => panic!("only covered format callbacks are admitted"),
            })
            .collect::<Vec<_>>();
        let has_hostname = callback_formats.contains(&"hostname");
        let hostname_peak = has_hostname.then(|| {
            let (_, pattern) = view.runtime_hostname();
            assert_eq!(pattern, HOSTNAME_SOURCE);
            format_peak(["hostname"]).expect("authenticated hostname cache bundle")
        });
        let inline_bytes = schedule
            .initializers()
            .count()
            .checked_mul(size_of::<Cache>())
            .expect("bounded generated cache field count");
        let recipe = analysis.operations.recipe();
        let phases = schedule
            .cache_component_phases(recipe, &program_peaks, inline_bytes, hostname_peak)
            .expect("actual source schedule composes existing cache components");
        assert_eq!(phases.initializers().len(), schedule.initializers().count());

        let mut completed_bytes = 0_usize;
        for ((_, program, site, _), phase) in schedule.initializers().zip(phases.initializers()) {
            let constructor_bytes = program_peaks
                .iter()
                .find_map(|(candidate, bytes)| (candidate.as_str() == program).then_some(*bytes))
                .expect("actual initialized program has one component envelope");
            let peak_bytes = completed_bytes
                .checked_add(constructor_bytes)
                .expect("reviewed component sums remain checked");
            let (phase_site, _, values) = phase.parts();
            assert_eq!(phase_site, site);
            assert_eq!(
                values,
                [completed_bytes, constructor_bytes, peak_bytes],
                "source initializer carries its completed sibling prefix"
            );
            completed_bytes = peak_bytes;
        }

        let pattern_bytes = program_peaks
            .iter()
            .try_fold(0_usize, |sum, (_, bytes)| sum.checked_add(*bytes))
            .expect("reviewed component sum is representable");
        let format_bytes = hostname_peak.unwrap_or(0);
        let expected_peak = pattern_bytes
            .checked_add(inline_bytes)
            .and_then(|bytes| bytes.checked_add(format_bytes))
            .expect("reviewed bundle sum is representable");
        let bundle = phases.into_bundle();
        assert_eq!(bundle.pattern_bytes, pattern_bytes);
        assert_eq!(bundle.inline_bytes, inline_bytes);
        assert_eq!(bundle.format_bytes, format_bytes);
        assert_eq!(bundle.peak, expected_peak);
    }

    // Private emitter-shaped input only; it never enters the actual-source join.
    fn fixture(with_fields: bool) -> BodyOperations {
        fixture_with_body(
            with_fields,
            &quote::quote! {
                match instance {
                    serde_json::Value::String(value) => crate::schema::staging::formats::hostname(value),
                    _ => true,
                }
            },
        )
    }

    fn fixture_with_body(with_fields: bool, body: &proc_macro2::TokenStream) -> BodyOperations {
        fixture_with_readiness(with_fields, body, &quote::quote! { true })
    }

    fn fixture_with_readiness(
        with_fields: bool,
        body: &proc_macro2::TokenStream,
        readiness: &proc_macro2::TokenStream,
    ) -> BodyOperations {
        fixture_with_readiness_helpers(with_fields, body, readiness, &quote::quote! {})
    }

    fn fixture_with_readiness_helpers(
        with_fields: bool,
        body: &proc_macro2::TokenStream,
        readiness: &proc_macro2::TokenStream,
        helpers: &proc_macro2::TokenStream,
    ) -> BodyOperations {
        let fields = if with_fields {
            quote::quote! {
                pattern_0_cache: __ra::meta::Cache,
                pattern_1_cache: __ra::meta::Cache,
            }
        } else {
            quote::quote! {}
        };
        let initializers = if with_fields {
            quote::quote! {
                pattern_0_cache: PATTERN_0_REGEX.as_ref()?.create_cache(),
                pattern_1_cache: PATTERN_1_REGEX.as_ref()?.create_cache(),
            }
        } else {
            quote::quote! {}
        };
        let programs = if with_fields {
            quote::quote! {
                static PATTERN_0_REGEX: __Lazy<Option<__ra::meta::Regex>> = __Lazy::new(|| None);
                static PATTERN_1_REGEX: __Lazy<Option<__ra::meta::Regex>> = __Lazy::new(|| None);
            }
        } else {
            quote::quote! {}
        };
        let syntax = syn::parse2(quote::quote! {
            struct FakeMarker;
            struct FakeMarkerSearchCache { __inner: __fakemarker_impl::__SearchCache }
            impl FakeMarker {
                fn is_valid(instance: &serde_json::Value, cache: &mut FakeMarkerSearchCache) -> bool {
                    { __fakemarker_impl::entry_is_valid(instance, &mut cache.__inner) }
                }
                fn new_search_cache() -> Option<FakeMarkerSearchCache> {
                    __fakemarker_impl::new_search_cache().map(|inner| FakeMarkerSearchCache { __inner: inner })
                }
                fn initialize_regexes() -> bool { __fakemarker_impl::initialize_regexes() }
            }
            mod __fakemarker_impl {
                use regex_automata as __ra;
                use std::sync::LazyLock as __Lazy;
                #programs
                #helpers
                struct __SearchCache { #fields }
                fn initialize_regexes() -> bool { #readiness }
                fn new_search_cache() -> Option<__SearchCache> {
                    if !initialize_regexes() { return None; }
                    Some(__SearchCache { #initializers })
                }
                fn entry_is_valid(instance: &serde_json::Value, cache: &mut __SearchCache) -> bool {
                    #body
                }
            }
        }).expect("private typed source input");
        let result = operations::classify_source_body(&syntax, &[], &[]);
        assert!(
            result.is_ok(),
            "private input must pass the shared classifier: {result:?}"
        );
        result.unwrap()
    }

    fn roots() -> NativeRoots {
        NativeRoots {
            factory: Some("FakeMarker::new_search_cache".into()),
            validation: Some("FakeMarker::is_valid".into()),
            wrapper: Some("FakeMarkerSearchCache".into()),
        }
    }

    fn mutate_option_map_transfer(recipe: &mut Recipe, mutation: &str) {
        let factory = recipe
            .functions
            .values_mut()
            .find(|function| function.identity == "FakeMarker::new_search_cache")
            .expect("fixture cache factory");
        let mut map_callback_found = false;
        let mut wrapper_constructor_found = false;
        walk_mut(&mut factory.body, &mut |op| {
            let Kind::Callback {
                callee,
                parameters,
                body,
                ..
            } = &mut op.kind
            else {
                return;
            };
            if callee != "Option::map" || !contains_inner_wrapper_constructor(body) {
                return;
            }
            assert!(
                !map_callback_found,
                "one Option::map transfers the cache into its wrapper"
            );
            map_callback_found = true;
            match mutation {
                "borrowed-parameter" => {
                    parameters.first_mut().expect("one map parameter").borrowed = true;
                }
                "borrowed-output" => op.value.borrowed = true,
                "foreign-output-origin" => {
                    op.value.origin = Origin::Static("fake_foreign_map_output".to_owned());
                }
                "wrong-output-site" => match &mut op.value.origin {
                    Origin::Temporary(site) => site.lexical.push(0),
                    Origin::Parameter { .. } | Origin::Static(_) | Origin::Projection { .. } => {
                        panic!("map output starts as its own temporary");
                    }
                },
                "declared-output" => op.value.declaration = Some(op.site.clone()),
                "different-callee" => *callee = "Option::and_then".to_owned(),
                "different-field" | "different-destination" => {
                    walk_mut(body, &mut |transfer| {
                        let Kind::Construct { fields, .. } = &mut transfer.kind else {
                            return;
                        };
                        let Some(index) = fields.iter().position(|(field, _)| field == "__inner")
                        else {
                            return;
                        };
                        assert!(!wrapper_constructor_found, "one inner-wrapper transfer");
                        wrapper_constructor_found = true;
                        assert_eq!(fields.len(), 1, "wrapper has one inner field");
                        let (field, value) = &mut fields[index];
                        if mutation == "different-field" {
                            *field = "__other".to_owned();
                        } else {
                            value.value.place.push_str("_other");
                        }
                    });
                }
                _ => panic!("undeclared Option::map transfer mutation"),
            }
        });
        assert!(map_callback_found, "one optional cache map callback");
        if matches!(mutation, "different-field" | "different-destination") {
            assert!(wrapper_constructor_found, "one inner-wrapper transfer");
        }
    }

    fn contains_inner_wrapper_constructor(op: &Op) -> bool {
        let mut found = false;
        let walked = model::walk(op, &mut |candidate| {
            if let Kind::Construct { fields, .. } = &candidate.kind {
                found |= fields.iter().any(|(field, _)| field == "__inner");
            }
            Ok(())
        });
        walked.is_ok() && found
    }

    fn walk_mut(op: &mut Op, visit: &mut impl FnMut(&mut Op)) {
        visit(op);
        match &mut op.kind {
            Kind::Scope { steps, .. }
            | Kind::Evaluate(_, steps)
            | Kind::ScalarTest(_, steps)
            | Kind::ShortCircuit(_, steps) => {
                for step in steps {
                    walk_mut(step, visit);
                }
            }
            Kind::Bind { value, .. } | Kind::Exit(_, Some(value)) => walk_mut(value, visit),
            Kind::Choice { selector, arms } => {
                walk_mut(selector, visit);
                for arm in arms {
                    if let Some(guard) = &mut arm.guard {
                        walk_mut(guard, visit);
                    }
                    walk_mut(&mut arm.body, visit);
                }
            }
            Kind::Call { evaluation, .. } => {
                for argument in evaluation {
                    walk_mut(argument, visit);
                }
            }
            Kind::Primitive {
                arguments,
                source_calls,
                ..
            } => {
                for child in arguments.iter_mut().chain(source_calls) {
                    walk_mut(child, visit);
                }
            }
            Kind::Iterate {
                body, evaluation, ..
            }
            | Kind::Callback {
                body, evaluation, ..
            } => {
                walk_mut(evaluation, visit);
                walk_mut(body, visit);
            }
            Kind::Construct { fields, .. } => {
                for (_, value) in fields {
                    walk_mut(value, visit);
                }
            }
            Kind::Value(_) | Kind::Service(_) | Kind::Exit(_, None) => {}
        }
    }

    fn fields_mut(recipe: &mut Recipe) -> &mut Vec<(String, Op)> {
        let factory = recipe
            .functions
            .values_mut()
            .find(|function| function.identity == "__fakemarker_impl::new_search_cache")
            .unwrap();
        let Kind::Scope { steps, .. } = &mut factory.body.kind else {
            panic!("private factory scope");
        };
        let Kind::Construct {
            fields: some_fields,
            ..
        } = &mut steps.last_mut().unwrap().kind
        else {
            panic!("private Some constructor");
        };
        assert_eq!(some_fields.len(), 1);
        let (tag, cache) = some_fields.first_mut().expect("single Some field");
        assert_eq!(tag.as_str(), "Some");
        let Kind::Construct { fields, .. } = &mut cache.kind else {
            panic!("private inner cache constructor");
        };
        fields
    }

    // A newly added fixture initializer gets fresh lexical anchors. Only the
    // reorder control deliberately keeps anchors inconsistent with field order.
    fn reanchor_initializer(op: &mut Op, slot: usize, ordinal: usize) {
        assert!(matches!(&op.value.origin, Origin::Static(_)));
        assert!(op.value.declaration.is_none());
        *op.site
            .lexical
            .get_mut(slot)
            .expect("initializer lexical slot") = ordinal;
        if let Kind::Primitive {
            arguments,
            source_calls,
            ..
        } = &mut op.kind
        {
            for child in arguments.iter_mut().chain(source_calls) {
                reanchor_initializer(child, slot, ordinal);
            }
        } else if let Kind::Exit(_, Some(value)) = &mut op.kind {
            reanchor_initializer(value, slot, ordinal);
        } else {
            assert!(
                matches!(&op.kind, Kind::Value(_)),
                "private cache initializer chain"
            );
        }
    }

    #[test]
    fn initializer_order_preserves_complete_sibling_prefixes() {
        let operations = fixture(true);
        let original = operations.recipe();
        let mut before = original.clone();
        let original_fields = fields_mut(&mut before);
        assert_eq!(
            original_fields
                .iter()
                .map(|row| row.0.as_str())
                .collect::<Vec<_>>(),
            ["pattern_0_cache", "pattern_1_cache"]
        );
        let anchors: Vec<Site> = original_fields
            .iter()
            .map(|row| row.1.site.clone())
            .collect();
        assert_ne!(anchors[0], anchors[1]);
        let mut readiness = Vec::new();
        for (_, value) in original_fields.iter() {
            let mut exits = Vec::new();
            model::walk(value, &mut |op| {
                if matches!(&op.kind, Kind::Exit(Exit::TryNone(_), _)) {
                    exits.push(op.site.clone());
                }
                Ok(())
            })
            .unwrap();
            assert_eq!(exits.len(), 1);
            readiness.push(exits[0].clone());
        }
        let schedule = derive_owner(original, &roots()).unwrap();
        assert_eq!(
            schedule
                .failed_initializers()
                .map(|(initializer, exit, prefix)| {
                    (initializer.clone(), exit.clone(), prefix.to_vec())
                })
                .collect::<Vec<_>>(),
            vec![
                (anchors[0].clone(), readiness[0].clone(), vec![]),
                (
                    anchors[1].clone(),
                    readiness[1].clone(),
                    vec!["pattern_0_cache".to_owned()],
                ),
            ]
        );
        assert_eq!(
            derive_owner(original, &roots()).map(|derived| derived.initializers),
            Ok(vec![
                FieldInitializer {
                    field: "pattern_0_cache".into(),
                    program: "__fakemarker_impl::PATTERN_0_REGEX".into(),
                    site: anchors[0].clone(),
                    early_return: readiness[0].clone(),
                    completed_siblings: vec![],
                },
                FieldInitializer {
                    field: "pattern_1_cache".into(),
                    program: "__fakemarker_impl::PATTERN_1_REGEX".into(),
                    site: anchors[1].clone(),
                    early_return: readiness[1].clone(),
                    completed_siblings: vec!["pattern_0_cache".into()],
                },
            ])
        );
        let mut reordered = original.clone();
        fields_mut(&mut reordered).swap(0, 1);
        assert_eq!(fields_mut(&mut reordered)[0].1.site, anchors[1]);
        assert_eq!(
            derive_owner(&reordered, &roots()),
            Err(Refusal::InitializerOrder)
        );
        let mut extra = original.clone();
        let fields = fields_mut(&mut extra);
        let mut additional = fields[0].1.clone();
        let slot = additional.site.lexical.len().checked_sub(1).unwrap();
        reanchor_initializer(&mut additional, slot, fields.len());
        fields.push(("extra_cache".into(), additional));
        assert_eq!(fields.len(), 3);
        assert_eq!(derive_owner(&extra, &roots()), Err(Refusal::Constructor));
        assert_component_bundle(original);
        assert_generated_field_lifecycle(original, &anchors, &readiness);
        assert_eq!(
            schedule
                .generated_field_lifecycle(&reordered)
                .map(|_lifecycle| ()),
            Err(Refusal::InitializerOrder)
        );
        assert_eq!(
            schedule
                .generated_field_lifecycle(&extra)
                .map(|_lifecycle| ()),
            Err(Refusal::Constructor)
        );
    }

    #[test]
    fn option_map_transfer_refuses_each_unowned_shape() {
        let operations = fixture(true);
        let original = operations.recipe();
        let schedule = derive_owner(original, &roots()).expect("fixture source schedule");
        assert_eq!(
            schedule.generated_field_lifecycle(original).map(|_| ()),
            Ok(())
        );

        let mut checked = 0_usize;
        for mutation in [
            "borrowed-parameter",
            "borrowed-output",
            "foreign-output-origin",
            "wrong-output-site",
            "declared-output",
            "different-callee",
            "different-field",
            "different-destination",
        ] {
            let mut changed = original.clone();
            mutate_option_map_transfer(&mut changed, mutation);
            assert_ne!(changed, *original, "{mutation} changes its fixture");
            assert_eq!(
                schedule
                    .generated_field_lifecycle(&changed)
                    .map(|_lifecycle| ()),
                Err(Refusal::Constructor),
                "{mutation}"
            );
            checked = checked.checked_add(1).expect("bounded mutation count");
        }
        assert_eq!(checked, 8, "all unowned transfer shapes are exercised");
    }

    fn assert_generated_field_lifecycle(recipe: &Recipe, anchors: &[Site], readiness: &[Site]) {
        assert_eq!(anchors.len(), 2);
        assert_eq!(readiness.len(), 2);
        let schedule = derive_owner(recipe, &roots()).unwrap();
        let result = schedule.generated_field_lifecycle(recipe);
        assert_eq!(result.as_ref().map(|_lifecycle| ()), Ok(()));
        let lifecycle = result.unwrap();
        let duties = lifecycle
            .on_wrapper_drop()
            .duties()
            .map(|(field, program, site)| (field.to_owned(), program.to_owned(), site.clone()))
            .collect::<Vec<_>>();
        assert_eq!(
            duties,
            vec![
                (
                    "pattern_0_cache".to_owned(),
                    "__fakemarker_impl::PATTERN_0_REGEX".to_owned(),
                    anchors[0].clone(),
                ),
                (
                    "pattern_1_cache".to_owned(),
                    "__fakemarker_impl::PATTERN_1_REGEX".to_owned(),
                    anchors[1].clone(),
                ),
            ]
        );
        let failures = lifecycle
            .field_initializers()
            .map(|failure| {
                let (none, none_drops) = failure.on_none();
                let (unwind_region, unwind_drops) = failure.on_unwind_in_region();
                let none_fields = none_drops
                    .duties()
                    .map(|(field, _, _)| field.to_owned())
                    .collect::<Vec<_>>();
                let unwind_fields = unwind_drops
                    .duties()
                    .map(|(field, _, _)| field.to_owned())
                    .collect::<Vec<_>>();
                (
                    none.clone(),
                    unwind_region.clone(),
                    none_fields,
                    unwind_fields,
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(
            failures,
            vec![
                (readiness[0].clone(), anchors[0].clone(), vec![], vec![]),
                (
                    readiness[1].clone(),
                    anchors[1].clone(),
                    vec!["pattern_0_cache".to_owned()],
                    vec!["pattern_0_cache".to_owned()],
                ),
            ]
        );
        assert_eq!(
            lifecycle.initial_readiness().on_none().1.duties().count(),
            0
        );
        assert_eq!(
            lifecycle
                .initial_readiness()
                .on_unwind_in_region()
                .1
                .duties()
                .count(),
            0
        );
        assert_lifecycle_anchors(recipe, &schedule, &lifecycle);
        let mut stale = derive_owner(recipe, &roots()).unwrap();
        assert_eq!(
            stale.initializers[1].completed_siblings,
            ["pattern_0_cache"]
        );
        stale.initializers[1].completed_siblings.clear();
        assert_eq!(
            stale.generated_field_lifecycle(recipe).map(|_lifecycle| ()),
            Err(Refusal::Constructor)
        );
    }

    fn assert_lifecycle_anchors(
        recipe: &Recipe,
        schedule: &OwnerSchedule,
        lifecycle: &super::GeneratedFieldLifecycle<'_>,
    ) {
        let mut anchors = BTreeMap::new();
        for function in recipe.functions.values() {
            model::walk(&function.body, &mut |op| {
                let role = match (&op.kind, &op.value.ty) {
                    (Kind::Construct { .. }, Ty::Cache(name))
                        if name == "__fakemarker_impl::__SearchCache" =>
                    {
                        Some("inner")
                    }
                    (Kind::Construct { .. }, Ty::Cache(name))
                        if name == "FakeMarkerSearchCache" =>
                    {
                        Some("wrapper")
                    }
                    (Kind::Construct { .. }, Ty::Option(inner))
                        if **inner == Ty::Cache("__fakemarker_impl::__SearchCache".into()) =>
                    {
                        Some("some")
                    }
                    (Kind::Callback { callee, .. }, _) if callee == "Option::map" => Some("map"),
                    (Kind::Choice { .. }, _)
                        if function.identity == "__fakemarker_impl::new_search_cache" =>
                    {
                        Some("initial_region")
                    }
                    (Kind::Exit(Exit::Return(_), Some(value)), _)
                        if function.identity == "__fakemarker_impl::new_search_cache"
                            && matches!(&value.kind, Kind::Value(Atom::None)) =>
                    {
                        Some("initial_none")
                    }
                    _ => None,
                };
                if let Some(anchor_role) = role {
                    assert!(anchors.insert(anchor_role, op.site.clone()).is_none());
                }
                Ok(())
            })
            .unwrap();
        }
        assert_eq!(
            lifecycle.transfer_sites().map(Clone::clone),
            [
                anchors["inner"].clone(),
                anchors["some"].clone(),
                anchors["wrapper"].clone(),
            ]
        );
        let map = lifecycle.option_map_transfer();
        assert_eq!(map.site, &anchors["map"]);
        assert_eq!(map.protocol, Primitive::ValueAccess);
        assert_eq!(map.callee, "Option::map");
        assert_eq!(map.field, "__inner");
        assert_eq!(map.destination, map.payload);
        assert!(!map.payload.borrowed);
        assert_eq!(map.input.ty, Ty::Option(Box::new(map.payload.ty.clone())));
        assert_eq!(
            map.output.ty,
            Ty::Option(Box::new(Ty::Cache("FakeMarkerSearchCache".into())))
        );
        assert_eq!(
            map.payload.origin,
            Origin::Projection {
                base: Box::new(map.input.origin.clone()),
                member: "Some".to_owned(),
            }
        );
        assert_eq!(
            lifecycle.initial_readiness().on_none().0,
            &anchors["initial_none"]
        );
        assert_eq!(
            lifecycle.initial_readiness().on_unwind_in_region().0,
            &anchors["initial_region"]
        );
        let validation = &recipe.functions[&schedule.validation_root];
        let mut calls = Vec::new();
        model::walk(&validation.body, &mut |op| {
            if matches!(&op.kind, Kind::Call { .. }) {
                calls.push(op.site.clone());
            }
            Ok(())
        })
        .unwrap();
        assert_eq!(calls, [lifecycle.validation_borrow().clone()]);
    }

    fn assert_component_bundle(recipe: &Recipe) {
        let schedule = derive_owner(recipe, &roots()).unwrap();
        let first = "__fakemarker_impl::PATTERN_0_REGEX".to_owned();
        let second = "__fakemarker_impl::PATTERN_1_REGEX".to_owned();
        let costs = vec![(second.clone(), 29), (first.clone(), 11)];
        assert_eq!(schedule.initializers.len(), 2);
        assert_eq!(schedule.initializers[0].program, first);
        assert_eq!(schedule.initializers[1].program, second);
        assert_eq!(schedule.callbacks.len(), 1);
        assert_eq!(schedule.callbacks[0].helper, Primitive::HostnameFormat);
        assert_eq!(
            schedule.component_bundle(&costs, 7, Some(13)),
            Ok(bundle_literal(40, 7, 13, 60))
        );
        for (rows, inline, hostname, wanted) in [
            (
                vec![(first.clone(), 17), (second.clone(), 29)],
                7,
                13,
                bundle_literal(46, 7, 13, 66),
            ),
            (
                vec![(first.clone(), 11), (second.clone(), 31)],
                7,
                13,
                bundle_literal(42, 7, 13, 62),
            ),
            (costs.clone(), 19, 13, bundle_literal(40, 19, 13, 72)),
            (costs.clone(), 7, 23, bundle_literal(40, 7, 23, 70)),
        ] {
            assert_eq!(
                schedule.component_bundle(&rows, inline, Some(hostname)),
                Ok(wanted)
            );
        }
        assert_component_cost_refusals(&schedule, &first, &second, &costs);
        assert_component_overflow(&schedule, &first, &second);
        assert_component_callback_shapes(&costs);
        assert_component_phases(recipe, &schedule, &costs);
    }

    fn component_phase_numbers(
        phases: &super::CacheComponentPhases<'_>,
    ) -> (Vec<[usize; 3]>, [usize; 4]) {
        (
            phases
                .initializers
                .iter()
                .map(|phase| {
                    [
                        phase.completed_bytes,
                        phase.constructor_bytes,
                        phase.peak_bytes,
                    ]
                })
                .collect(),
            [
                phases.bundle.pattern_bytes,
                phases.bundle.inline_bytes,
                phases.bundle.format_bytes,
                phases.bundle.peak,
            ],
        )
    }

    fn assert_component_phases(
        recipe: &Recipe,
        schedule: &OwnerSchedule,
        costs: &[(String, usize)],
    ) {
        assert_eq!(schedule.initializers.len(), 2);
        let first = schedule.initializers[0].program.clone();
        let second = schedule.initializers[1].program.clone();
        assert_component_phase_refusals(recipe, schedule, &first, &second, costs);
        assert_component_phase_drift(recipe, schedule, costs);
        let result = schedule.cache_component_phases(recipe, costs, 7, Some(13));
        assert_eq!(
            result.as_ref().map(component_phase_numbers),
            Ok((vec![[0, 11, 11], [11, 29, 40]], [40, 7, 13, 60])),
            "source-bound cache-component phases must be derived"
        );
        let phases = result.unwrap();
        assert_component_phase_sources(recipe, schedule, &phases);
        let forward_order = vec![(first.clone(), 11), (second.clone(), 29)];
        assert_ne!(costs, forward_order.as_slice());
        assert_eq!(
            schedule
                .cache_component_phases(recipe, &forward_order, 7, Some(13))
                .as_ref(),
            Ok(&phases),
            "source order, not supplied component order"
        );
        for (rows, inline, hostname, prefixes, bundle) in [
            (
                vec![(first.clone(), 17), (second.clone(), 29)],
                7,
                13,
                [[0, 17, 17], [17, 29, 46]],
                [46, 7, 13, 66],
            ),
            (
                vec![(first, 11), (second, 31)],
                7,
                13,
                [[0, 11, 11], [11, 31, 42]],
                [42, 7, 13, 62],
            ),
            (
                costs.to_vec(),
                19,
                13,
                [[0, 11, 11], [11, 29, 40]],
                [40, 19, 13, 72],
            ),
            (
                costs.to_vec(),
                7,
                23,
                [[0, 11, 11], [11, 29, 40]],
                [40, 7, 23, 70],
            ),
        ] {
            assert_eq!(
                schedule
                    .cache_component_phases(recipe, &rows, inline, Some(hostname))
                    .as_ref()
                    .map(component_phase_numbers),
                Ok((prefixes.to_vec(), bundle))
            );
        }
    }

    fn assert_component_phase_sources(
        recipe: &Recipe,
        schedule: &OwnerSchedule,
        phases: &super::CacheComponentPhases<'_>,
    ) {
        let lifecycle = schedule.generated_field_lifecycle(recipe).unwrap();
        assert_eq!(phases.lifecycle, lifecycle);
        let validation =
            super::single_expression(&recipe.functions[&schedule.validation_root].body).unwrap();
        assert!(ptr::eq(
            phases.lifecycle.validation_borrow(),
            ptr::from_ref(&validation.site)
        ));
        assert_eq!(phases.initializers.len(), schedule.initializers.len());
        for ((phase, field), cleanup) in phases
            .initializers
            .iter()
            .zip(&schedule.initializers)
            .zip(lifecycle.field_initializers())
        {
            assert!(ptr::eq(phase.initializer, ptr::from_ref(&field.site)));
            assert_eq!(phase.cleanup, cleanup);
            let (none, none_drops) = phase.cleanup.on_none();
            let (region, unwind_drops) = phase.cleanup.on_unwind_in_region();
            assert!(ptr::eq(none, ptr::from_ref(&field.early_return)));
            assert!(ptr::eq(region, ptr::from_ref(&field.site)));
            for duties in [none_drops, unwind_drops] {
                assert_eq!(
                    duties
                        .duties()
                        .map(|(name, _, _)| name.to_owned())
                        .collect::<Vec<_>>(),
                    field.completed_siblings
                );
            }
        }
    }

    fn assert_component_phase_refusals(
        recipe: &Recipe,
        schedule: &OwnerSchedule,
        first: &str,
        second: &str,
        costs: &[(String, usize)],
    ) {
        for (missing, rows) in [
            (first, vec![(second.to_owned(), 29)]),
            (second, vec![(first.to_owned(), 11)]),
        ] {
            assert_eq!(
                schedule.cache_component_phases(recipe, &rows, 7, Some(13)),
                Err(Refusal::MissingProgramCost(missing.to_owned()))
            );
        }
        for duplicate in [first, second] {
            let mut rows = costs.to_vec();
            rows.push((duplicate.to_owned(), 0));
            assert_eq!(
                schedule.cache_component_phases(recipe, &rows, 7, Some(13)),
                Err(Refusal::DuplicateProgramCost(duplicate.to_owned()))
            );
        }
        let mut extra = costs.to_vec();
        extra.push(("fake_unowned_program".into(), 0));
        assert_eq!(
            schedule.cache_component_phases(recipe, &extra, 7, Some(13)),
            Err(Refusal::UnexpectedProgramCost(
                "fake_unowned_program".into()
            ))
        );
        for absent in [None, Some(0)] {
            assert_eq!(
                schedule.cache_component_phases(recipe, costs, 7, absent),
                Err(Refusal::CallbackCost)
            );
        }
        for (first_peak, second_peak, inline) in
            [(usize::MAX, 1, 0), (usize::MAX, 0, 1), (usize::MAX, 0, 0)]
        {
            let rows = vec![
                (first.to_owned(), first_peak),
                (second.to_owned(), second_peak),
            ];
            assert_eq!(
                schedule.cache_component_phases(recipe, &rows, inline, Some(13)),
                Err(Refusal::ComponentHeap(BundleHeapError::Arithmetic))
            );
        }
    }

    fn assert_component_phase_drift(
        recipe: &Recipe,
        schedule: &OwnerSchedule,
        costs: &[(String, usize)],
    ) {
        assert_eq!(schedule.initializers.len(), 2);
        for root in [schedule.factory_root, schedule.validation_root] {
            let mut missing = recipe.clone();
            let position = missing.roots.iter().position(|id| *id == root).unwrap();
            assert_eq!(missing.roots.remove(position), root);
            assert_eq!(
                schedule.cache_component_phases(&missing, costs, 7, Some(13)),
                Err(Refusal::MissingRoot)
            );
        }
        let mut reordered = recipe.clone();
        fields_mut(&mut reordered).swap(0, 1);
        assert_eq!(
            schedule.cache_component_phases(&reordered, costs, 7, Some(13)),
            Err(Refusal::InitializerOrder)
        );
        let mut renamed = recipe.clone();
        let fields = fields_mut(&mut renamed);
        assert_eq!(fields[0].0, "pattern_0_cache");
        fields[0].0 = "fake_renamed_cache".into();
        assert_eq!(
            schedule.cache_component_phases(&renamed, costs, 7, Some(13)),
            Err(Refusal::Constructor)
        );
        for change_site in [false, true] {
            let mut stale = derive_owner(recipe, &roots()).unwrap();
            assert_eq!(stale, *schedule);
            assert_eq!(stale.initializers.len(), 2);
            if change_site {
                stale.initializers[0].site.lexical.push(99);
            } else {
                assert_eq!(
                    stale.initializers[1].completed_siblings,
                    ["pattern_0_cache"]
                );
                stale.initializers[1].completed_siblings.clear();
            }
            assert_ne!(stale, *schedule);
            assert_eq!(
                stale.cache_component_phases(recipe, costs, 7, Some(13)),
                Err(Refusal::Constructor)
            );
        }
    }

    fn bundle_literal(
        patterns: usize,
        inline: usize,
        format: usize,
        total: usize,
    ) -> CacheBundleHeap {
        CacheBundleHeap {
            pattern_bytes: patterns,
            inline_bytes: inline,
            format_bytes: format,
            peak: total,
        }
    }

    fn assert_component_cost_refusals(
        schedule: &OwnerSchedule,
        first_program: &str,
        second_program: &str,
        costs: &[(String, usize)],
    ) {
        let first = first_program.to_owned();
        let second = second_program.to_owned();
        assert_eq!(
            schedule.component_bundle(&[(first.clone(), 11)], 7, Some(13)),
            Err(Refusal::MissingProgramCost(second.clone()))
        );
        assert_eq!(
            schedule.component_bundle(&[(first.clone(), 11), (first.clone(), 29)], 7, Some(13)),
            Err(Refusal::DuplicateProgramCost(first.clone()))
        );
        let mut extra = costs.to_vec();
        extra.push(("fake_unowned_program".into(), 0));
        assert_eq!(
            schedule.component_bundle(&extra, 7, Some(13)),
            Err(Refusal::UnexpectedProgramCost(
                "fake_unowned_program".into()
            ))
        );
        for absent in [None, Some(0)] {
            assert_eq!(
                schedule.component_bundle(costs, 7, absent),
                Err(Refusal::CallbackCost)
            );
        }
    }

    fn assert_component_overflow(
        schedule: &OwnerSchedule,
        first_program: &str,
        second_program: &str,
    ) {
        use crate::schema_bundle_heap::BundleHeapError;
        let first = first_program.to_owned();
        let second = second_program.to_owned();
        for (rows, inline, callback) in [
            (
                vec![(first.clone(), usize::MAX), (second.clone(), 1)],
                0,
                13,
            ),
            (
                vec![(first.clone(), usize::MAX), (second.clone(), 0)],
                1,
                13,
            ),
            (
                vec![(first.clone(), usize::MAX), (second.clone(), 0)],
                0,
                13,
            ),
        ] {
            assert_eq!(
                schedule.component_bundle(&rows, inline, Some(callback)),
                Err(Refusal::ComponentHeap(BundleHeapError::Arithmetic))
            );
        }
    }

    fn assert_component_callback_shapes(costs: &[(String, usize)]) {
        let repeated_operations = fixture_with_body(
            true,
            &quote::quote! {
                match instance {
                    serde_json::Value::String(value) => {
                        crate::schema::staging::formats::hostname(value)
                            && crate::schema::staging::formats::hostname(value)
                    }
                    _ => true,
                }
            },
        );
        let repeated = derive_owner(repeated_operations.recipe(), &roots()).unwrap();
        assert_eq!(repeated.callbacks.len(), 2);
        assert_ne!(repeated.callbacks[0].site, repeated.callbacks[1].site);
        assert_eq!(
            repeated.component_bundle(costs, 7, Some(13)),
            Ok(bundle_literal(40, 7, 13, 60))
        );

        let no_format_operations = fixture_with_body(true, &quote::quote! { true });
        let without_hostname = derive_owner(no_format_operations.recipe(), &roots()).unwrap();
        assert!(without_hostname.callbacks.is_empty());
        assert_eq!(
            without_hostname.component_bundle(costs, 7, None),
            Ok(bundle_literal(40, 7, 0, 47))
        );
        assert_eq!(
            without_hostname.component_bundle(costs, 7, Some(13)),
            Err(Refusal::CallbackCost)
        );
        let uuid_operations = fixture_with_body(
            true,
            &quote::quote! {
                match instance {
                    serde_json::Value::String(value) => crate::schema::staging::formats::uuid(value),
                    _ => true,
                }
            },
        );
        let uuid = derive_owner(uuid_operations.recipe(), &roots()).unwrap();
        assert_eq!(uuid.callbacks.len(), 1);
        assert_eq!(uuid.callbacks[0].helper, Primitive::UuidFormat);
        assert_eq!(
            uuid.component_bundle(costs, 7, None),
            Ok(bundle_literal(40, 7, 0, 47))
        );
        assert_eq!(
            uuid.component_bundle(costs, 7, Some(13)),
            Err(Refusal::CallbackCost)
        );
    }

    fn append_effect(recipe: &mut Recipe, effect: impl FnOnce(Op) -> Kind) {
        let (id, function) = recipe
            .functions
            .iter_mut()
            .find(|(_, function)| function.identity == "__fakemarker_impl::entry_is_valid")
            .unwrap();
        let parameter = function.parameters[1].clone();
        assert!(parameter.borrowed);
        let cache_type = parameter.ty.clone();
        let Kind::Scope { steps, .. } = &mut function.body.kind else {
            panic!("private validation scope");
        };
        let site = Site {
            function: *id,
            lexical: vec![0, steps.len()],
        };
        let place = Op {
            site: Site {
                function: *id,
                lexical: vec![0, steps.len(), 0],
            },
            value: parameter,
            kind: Kind::Value(Atom::Place),
        };
        let kind = effect(place);
        let ty = if matches!(&kind, Kind::Primitive { callee, .. } if callee == "clone") {
            cache_type
        } else {
            Ty::Unit
        };
        steps.push(Op {
            site: site.clone(),
            value: Binding {
                ty,
                place: String::new(),
                borrowed: false,
                origin: Origin::Temporary(site),
                declaration: None,
            },
            kind,
        });
    }

    fn assert_readiness_cache_ownership_is_not_hidden() {
        let plain = fixture_with_readiness(true, &quote::quote! { true }, &quote::quote! { true });
        assert_eq!(
            derive_owner(plain.recipe(), &roots()).as_ref().map(|_| ()),
            Ok(())
        );

        let changed = fixture_with_readiness(
            true,
            &quote::quote! { true },
            &quote::quote! {
                PATTERN_0_REGEX.as_ref().is_some_and(|pattern| {
                    let orphan_cache = pattern.create_cache();
                    true
                })
            },
        );
        let recipe = changed.recipe();
        let readiness = recipe
            .functions
            .values()
            .find(|function| function.identity == "__fakemarker_impl::initialize_regexes")
            .expect("reached readiness helper");
        let mut constructors = Vec::new();
        let mut owned_locals = Vec::new();
        model::walk(&readiness.body, &mut |op| {
            if let Kind::Primitive {
                lemma: Primitive::CacheConstruction,
                callee,
                ..
            } = &op.kind
            {
                assert_eq!(callee, "Regex::create_cache");
                constructors.push(op.site.clone());
            }
            if let Kind::Scope { locals, .. } = &op.kind {
                owned_locals.extend(
                    locals
                        .iter()
                        .filter(|binding| matches!(&binding.ty, Ty::Cache(_)) && !binding.borrowed)
                        .cloned(),
                );
            }
            Ok(())
        })
        .expect("classified readiness body");
        assert_eq!(constructors.len(), 1);
        assert_eq!(owned_locals.len(), 1);
        assert_eq!(owned_locals[0].place, "orphan_cache");
        // This owner has normal/unwind cleanup, but no generated field identity
        // or completed-sibling entry. It cannot inherit a field's release proof.
        assert_eq!(derive_owner(recipe, &roots()), Err(Refusal::CacheRebind));
        assert_transitive_readiness_ownership();
    }

    fn assert_transitive_readiness_ownership() {
        let mut results = Vec::new();
        let mut constructor_counts = Vec::new();
        for helper_body in [
            quote::quote! { true },
            quote::quote! {
                PATTERN_0_REGEX.as_ref().is_some_and(|pattern| {
                    let orphan_cache = pattern.create_cache();
                    true
                })
            },
        ] {
            let operations = fixture_with_readiness_helpers(
                true,
                &quote::quote! { true },
                &quote::quote! { probe_ready() },
                &quote::quote! { fn probe_ready() -> bool { #helper_body } },
            );
            let recipe = operations.recipe();
            let root = recipe
                .functions
                .values()
                .find(|function| function.identity == "__fakemarker_impl::initialize_regexes")
                .unwrap();
            let (leaf_id, leaf) = recipe
                .functions
                .iter()
                .find(|(_, function)| function.identity == "__fakemarker_impl::probe_ready")
                .unwrap();
            let mut targets = Vec::new();
            model::walk(&root.body, &mut |op| {
                if let Kind::Call { target, .. } = &op.kind {
                    targets.push(*target);
                }
                Ok(())
            })
            .unwrap();
            assert_eq!(targets, [*leaf_id]);
            let mut constructors = Vec::new();
            model::walk(&leaf.body, &mut |op| {
                if matches!(
                    &op.kind,
                    Kind::Primitive {
                        lemma: Primitive::CacheConstruction,
                        ..
                    }
                ) {
                    constructors.push(op.site.clone());
                }
                Ok(())
            })
            .unwrap();
            constructor_counts.push(constructors.len());
            results
                .push(derive_owner(recipe, &roots()).map(|schedule| schedule.initializers.len()));
        }
        assert_eq!(constructor_counts, [0, 1]);
        assert_eq!(results, [Ok(2), Err(Refusal::CacheRebind)]);
    }

    #[test]
    fn cache_escape_reset_clone_and_rebind_are_refused() {
        let operations = fixture(true);
        let original = operations.recipe();
        assert!(
            derive_owner(original, &roots()).is_ok(),
            "private positive schedule"
        );
        let mut escape = original.clone();
        append_effect(&mut escape, |place| {
            Kind::Exit(
                Exit::Return(Site {
                    function: place.site.function,
                    lexical: vec![0],
                }),
                Some(Box::new(place)),
            )
        });
        assert_eq!(derive_owner(&escape, &roots()), Err(Refusal::CacheEscape));
        let mut reset = original.clone();
        append_effect(&mut reset, |place| Kind::Primitive {
            lemma: Primitive::CacheConstruction,
            callee: "reset".into(),
            receiver: Some(place.value.clone()),
            arguments: vec![place],
            source_calls: Vec::new(),
        });
        assert_eq!(derive_owner(&reset, &roots()), Err(Refusal::CacheReset));
        let mut cloned = original.clone();
        append_effect(&mut cloned, |place| Kind::Primitive {
            lemma: Primitive::CacheConstruction,
            callee: "clone".into(),
            receiver: Some(place.value.clone()),
            arguments: vec![place],
            source_calls: Vec::new(),
        });
        assert_eq!(derive_owner(&cloned, &roots()), Err(Refusal::CacheClone));
        let mut rebind = original.clone();
        append_effect(&mut rebind, |place| {
            Kind::Evaluate(
                Action::Assign(place.value.clone()),
                vec![place.clone(), place],
            )
        });
        assert_eq!(derive_owner(&rebind, &roots()), Err(Refusal::CacheRebind));
        assert_readiness_cache_ownership_is_not_hidden();
    }

    #[test]
    fn zero_cache_owner_still_requires_wrapper_and_callback_obligations() {
        let operations = fixture(false);
        let original = operations.recipe();
        let mut before = original.clone();
        assert!(fields_mut(&mut before).is_empty());
        let callback_sites = callbacks(original);
        assert_eq!(callback_sites.len(), 1);
        assert_eq!(callback_sites[0].1, Primitive::HostnameFormat);
        let root_id = |name: &str| {
            let (id, _) = original
                .functions
                .iter()
                .find(|(_, function)| function.identity == name)
                .unwrap();
            assert!(original.roots.contains(id));
            *id
        };
        assert_eq!(
            derive_owner(original, &roots()),
            Ok(OwnerSchedule {
                wrapper: "FakeMarkerSearchCache".into(),
                factory_root: root_id("FakeMarker::new_search_cache"),
                validation_root: root_id("FakeMarker::is_valid"),
                initializers: vec![],
                callbacks: vec![CallbackOverlap {
                    site: callback_sites[0].0.clone(),
                    helper: Primitive::HostnameFormat,
                    wrapper: "FakeMarkerSearchCache".into(),
                }],
                primitive_storage: vec![super::PrimitiveStorageSite {
                    site: callback_sites[0].0.clone(),
                    helper: Primitive::HostnameFormat,
                    callee: "crate::schema::staging::formats::hostname".into(),
                    effect: Some(super::PrimitiveStorageEffect::HostnameCallbackCache),
                }],
            })
        );
        let mut missing_factory = roots();
        assert!(missing_factory.factory.take().is_some());
        assert_eq!(
            derive_owner(original, &missing_factory),
            Err(Refusal::MissingRoot)
        );
        let mut missing_validation = roots();
        assert!(missing_validation.validation.take().is_some());
        assert_eq!(
            derive_owner(original, &missing_validation),
            Err(Refusal::MissingRoot)
        );
        let mut missing_overlap = roots();
        assert!(missing_overlap.wrapper.take().is_some());
        assert_eq!(
            derive_owner(original, &missing_overlap),
            Err(Refusal::CallbackOverlap)
        );
        let schedule = derive_owner(original, &roots()).unwrap();
        assert_eq!(
            schedule.component_bundle(&[], 7, Some(13)),
            Ok(CacheBundleHeap {
                pattern_bytes: 0,
                inline_bytes: 7,
                format_bytes: 13,
                peak: 20,
            })
        );
        assert_eq!(
            schedule.component_bundle(&[], 7, None),
            Err(Refusal::CallbackCost)
        );
        assert_eq!(
            schedule.component_bundle(&[("fake_unowned_program".into(), 0)], 7, Some(13)),
            Err(Refusal::UnexpectedProgramCost(
                "fake_unowned_program".into()
            ))
        );
        let result = schedule.generated_field_lifecycle(original);
        assert_eq!(result.as_ref().map(|_lifecycle| ()), Ok(()));
        let lifecycle = result.unwrap();
        assert_eq!(lifecycle.on_wrapper_drop().duties().count(), 0);
        assert_eq!(lifecycle.field_initializers().count(), 0);
        assert_eq!(
            lifecycle.initial_readiness().on_none().1.duties().count(),
            0
        );
        assert_eq!(
            lifecycle
                .initial_readiness()
                .on_unwind_in_region()
                .1
                .duties()
                .count(),
            0
        );
        assert_zero_field_component_phases(original, &schedule);
    }

    fn assert_zero_field_component_phases(original: &Recipe, schedule: &OwnerSchedule) {
        let mut no_roots = original.clone();
        assert!(!no_roots.roots.is_empty());
        no_roots.roots.clear();
        assert_eq!(
            schedule.cache_component_phases(&no_roots, &[], 7, Some(13)),
            Err(Refusal::MissingRoot)
        );
        assert_eq!(
            schedule.cache_component_phases(original, &[], usize::MAX, Some(13)),
            Err(Refusal::ComponentHeap(BundleHeapError::Arithmetic))
        );
        let phase_result = schedule.cache_component_phases(original, &[], 7, Some(13));
        assert_eq!(
            phase_result.as_ref().map(component_phase_numbers),
            Ok((vec![], [0, 7, 13, 20])),
            "zero fields still require source-bound wrapper/hostname component phases"
        );
        let phases = phase_result.unwrap();
        assert_component_phase_sources(original, schedule, &phases);
    }
}
