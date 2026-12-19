//! Caller-schedule correspondence only, not a source-completion capability.
//!
//! Fixed AST recipes justify the parent's invocation/input-walk events. Frozen
//! bytes bind the remaining opaque context identities, not their runtime costs.
//! Callee/iterator/serializer/allocation/drop work remains unproved here. The
//! parent's allocation-success premise excludes fatal OOM diagnostics only;
//! ordinary returned errors, partial construction and unwind are not excluded.

use super::{ContextBinding, ContextSources, Refusal, SourceRole};
use crate::schema_validation::operations::source_syntax::{
    Ast, literal_doc, literal_root_doc, parse_file, tokens, without_docs,
};
use auctioneer_provider::schema::SchemaInputLimits;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Debug};
use std::ptr::{eq, from_ref};
use syn::ext::IdentExt as _;
use syn::token::Pound;
use syn::visit_mut::{self, VisitMut};

pub(super) fn check(
    binding: &ContextBinding<'_>,
    sources: &ContextSources<'_>,
) -> Result<SchemaInputLimits, Refusal> {
    if binding.descriptor_binding != binding.capture_binding {
        return Err(Refusal::BindingMismatch);
    }
    if !nonempty_collection(binding.context_roots) || !nonempty_collection(binding.compiled_sources)
    {
        return Err(Refusal::UnsupportedContext);
    }

    check_sources(sources)
}

// Source correspondence only; this deliberately accepts no JSON binding.
pub(super) fn check_sources(sources: &ContextSources<'_>) -> Result<SchemaInputLimits, Refusal> {
    checked_definitions(sources).map(|matched| matched.limits)
}

pub(super) fn checked_definitions(
    sources: &ContextSources<'_>,
) -> Result<MatchedDefinitions, Refusal> {
    let matched = matched_definitions(sources)?;

    // Identity-only binding. This does not prove the full run/split/generator/
    // format closure, caller caps or any common runtime primitive cost.
    for (role, actual, frozen) in [
        (SourceRole::Native, sources.native, super::NATIVE),
        (SourceRole::Budget, sources.budget, super::BUDGET),
        (SourceRole::Input, sources.input, super::INPUT),
        (SourceRole::JsonSize, sources.json_size, super::JSON_SIZE),
        (SourceRole::JsonField, sources.json_field, super::JSON_FIELD),
        (
            SourceRole::ExchangeSchema,
            sources.exchange_schema,
            super::EXCHANGE_SCHEMA,
        ),
        (
            SourceRole::ExchangeRun,
            sources.exchange_run,
            super::EXCHANGE_RUN,
        ),
        (
            SourceRole::ExchangeSplit,
            sources.exchange_split,
            super::EXCHANGE_SPLIT,
        ),
        (
            SourceRole::ExchangeLimits,
            sources.exchange_limits,
            super::EXCHANGE_LIMITS,
        ),
        (
            SourceRole::DispatchGenerator,
            sources.dispatch_generator,
            super::DISPATCH_GENERATOR,
        ),
        (SourceRole::Formats, sources.formats, super::FORMATS),
    ] {
        if actual != frozen {
            return Err(Refusal::SourceShape(role));
        }
    }
    Ok(matched)
}

// The existing checked AST, moved through the source handoff without reparsing.
// This retains source identity only; helper applicability and work stay open.
pub(in crate::schema_validation) struct CoordinatorSources {
    definitions: Vec<(SourceRole, syn::Item)>,
    native_initialization: Vec<(SourceRole, syn::Item)>,
    // Setup evidence only; excluded from definitions/calls/forwarding.
    native_budget_setup: Option<syn::ItemFn>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct BudgetSetupSource {
    pub factory: Ast<syn::ItemFn>,
    pub constructor: Ast<syn::ImplItemFn>,
    // The actual constructor field expression, never a substituted constant.
    pub allowance: Ast<syn::Expr>,
}

impl Debug for CoordinatorSources {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CoordinatorSources")
            .field("definitions", &self.definitions.len())
            .field("native_initialization", &self.native_initialization.len())
            .field("native_budget_setup", &self.native_budget_setup.is_some())
            .finish()
    }
}

pub(in crate::schema_validation) struct NativePolicySource<'a> {
    pub function: &'a syn::ItemFn,
    pub expression: &'a syn::Expr,
}

impl CoordinatorSources {
    pub(in crate::schema_validation) fn checked_json_field_view(
        &self,
    ) -> Result<(&syn::ImplItemFn, String), Refusal> {
        checked_retained_items(
            &self.definitions,
            SourceRole::JsonField,
            json_field_recipe(),
        )?;
        let mut selected = None;
        for (role, item) in &self.definitions {
            if *role != SourceRole::JsonField {
                continue;
            }
            if let syn::Item::Impl(implementation) = item
                && implementation.trait_.is_none()
            {
                for member in &implementation.items {
                    if let syn::ImplItem::Fn(method) = member
                        && method.sig.ident == "as_ref"
                    {
                        let identity = format!(
                            "JsonField::{}::{}",
                            tokens(&implementation.self_ty),
                            method.sig.ident
                        );
                        if selected.replace((method, identity)).is_some() {
                            return Err(Refusal::UnsupportedContext);
                        }
                    }
                }
            }
        }
        selected.ok_or(Refusal::UnsupportedContext)
    }
    pub(super) fn checked_exchange_admit(&self) -> Result<&syn::ItemFn, Refusal> {
        checked_retained_items(
            &self.definitions,
            SourceRole::ExchangeSchema,
            exchange_recipe(),
        )?;
        let mut candidates = self.definitions.iter().filter_map(|(role, item)| {
            if *role == SourceRole::ExchangeSchema
                && let syn::Item::Fn(function) = item
                && function.sig.ident == "admit"
            {
                Some(function)
            } else {
                None
            }
        });
        let function = candidates.next().ok_or(Refusal::UnsupportedContext)?;
        if candidates.next().is_some() {
            return Err(Refusal::UnsupportedContext);
        }
        Ok(function)
    }

    pub(super) fn checked_preflight_definitions(
        &self,
        caps: [u64; 2],
    ) -> Result<&[(SourceRole, syn::Item)], Refusal> {
        checked_retained_items(&self.definitions, SourceRole::Native, native_recipe())?;
        checked_retained_items(&self.definitions, SourceRole::Input, input_recipe())?;
        checked_retained_items(&self.definitions, SourceRole::JsonSize, json_size_recipe())?;
        let mut extraction = NativeLimits {
            hits: Some(0),
            limits: None,
        };
        let native = self.native_policy()?;
        extraction.visit_block_mut(&mut native.function.block.clone());
        let limits = extraction
            .limits
            .ok_or(Refusal::SourceShape(SourceRole::Native))?;
        if extraction.hits != Some(1) || [limits.serialized_bytes, limits.nodes] != caps {
            return Err(Refusal::SourceShape(SourceRole::Native));
        }
        Ok(&self.definitions)
    }
    pub(super) fn retain(
        definitions: Vec<(SourceRole, syn::Item)>,
        native_initialization: Vec<(SourceRole, syn::Item)>,
        native_budget_setup: Option<syn::ItemFn>,
    ) -> Self {
        Self {
            definitions,
            native_initialization,
            native_budget_setup,
        }
    }

    pub(in crate::schema_validation) fn definitions(&self) -> &[(SourceRole, syn::Item)] {
        &self.definitions
    }

    // Setup/source evidence only. This adds no execution-body or call census.
    pub(in crate::schema_validation) fn budget_setup_source(
        &self,
    ) -> Result<BudgetSetupSource, Refusal> {
        checked_retained_items(&self.definitions, SourceRole::Budget, budget_recipe())?;
        let factory = self
            .native_budget_setup
            .as_ref()
            .ok_or(Refusal::SourceShape(SourceRole::Native))?;
        let supported = native_budget_setup_recipe();
        let actual = syn::Item::Fn(factory.clone());
        if !supported
            .items
            .iter()
            .any(|item| recipe_item_matches(&actual, item))
        {
            return Err(Refusal::SourceShape(SourceRole::Native));
        }
        let constructor = retained_budget_constructor(&self.definitions)?;
        let allowance = budget_constructor_allowance(constructor)?;
        Ok(BudgetSetupSource {
            factory: factory.clone().into(),
            constructor: constructor.clone().into(),
            allowance: allowance.clone().into(),
        })
    }

    // The parent reuses its existing policy matcher on this actual definition
    // or expression. No tuple, coefficient or adequacy is inferred here.
    pub(in crate::schema_validation) fn native_policy(
        &self,
    ) -> Result<NativePolicySource<'_>, Refusal> {
        let mut candidates = self.definitions.iter().filter_map(|(role, item)| {
            if *role == SourceRole::Native
                && let syn::Item::Fn(function) = item
                && function.sig.ident == "validate_native_parameters"
            {
                Some(function)
            } else {
                None
            }
        });
        let function = candidates
            .next()
            .ok_or(Refusal::SourceShape(SourceRole::Native))?;
        if candidates.next().is_some() {
            return Err(Refusal::SourceShape(SourceRole::Native));
        }
        let expression = native_policy_expression(&function.block)?;
        Ok(NativePolicySource {
            function,
            expression,
        })
    }

    pub(super) fn native_budget_profiles(
        &self,
        census: &BTreeMap<String, Vec<super::operations::source_syntax::OriginalCall>>,
        attempts: u64,
    ) -> Result<CoordinatorProjection, Refusal> {
        // Do not skip source/type/call validation at a zero population.
        checked_retained_items(&self.definitions, SourceRole::Native, native_recipe())?;
        checked_retained_items(&self.definitions, SourceRole::Budget, budget_recipe())?;
        checked_retained_items(&self.definitions, SourceRole::Input, input_recipe())?;
        checked_retained_items(
            &self.native_initialization,
            SourceRole::Native,
            native_initialization_recipe(),
        )?;
        let native = self.native_policy()?;
        let budget = retained_budget_evaluate(&self.definitions)?;
        let mut projection = CoordinatorProjector {
            census,
            function: "Native::validate_native_parameters",
            sites: Vec::new(),
            attempts,
        };
        projection.native_sites(native.function, native.expression)?;
        projection.function = "Budget::SchemaWorkBudget::evaluate";
        projection.budget_sites(budget)?;
        let unresolved_calls = census
            .iter()
            .filter(|(identity, _)| {
                identity.starts_with("Native::") || identity.starts_with("Budget::")
            })
            .flat_map(|(_, calls)| calls)
            .filter(|call| !projection.sites.iter().any(|site| site.call == **call))
            .cloned()
            .collect();
        Ok(CoordinatorProjection {
            sites: projection.sites,
            unresolved_calls,
        })
    }

    fn check_native_budget_census(
        &self,
        census: &BTreeMap<String, Vec<super::operations::source_syntax::OriginalCall>>,
    ) -> Result<(), Refusal> {
        // Reuse the original selected AST/call collector. Initializers retain
        // their separate native_initialization/forwarding owner; they cannot
        // be injected into this census and called an unpriced P operation.
        let original = original_definition_calls(&self.definitions)?;
        for (identity, calls) in &original {
            if (identity.starts_with("Native::") || identity.starts_with("Budget::"))
                && census.get(identity) != Some(calls)
            {
                return Err(Refusal::UnsupportedContext);
            }
        }
        if census.keys().any(|identity| {
            (identity.starts_with("Native::") || identity.starts_with("Budget::"))
                && !original.contains_key(identity)
        }) {
            return Err(Refusal::UnsupportedContext);
        }
        Ok(())
    }

    // Source-integrity check ONLY. The remaining calls still need the normal
    // own/kernel/delegate consumption join; equality here does not price them.
    pub(super) fn check_native_budget_residual_integrity(
        &self,
        census: &BTreeMap<String, Vec<super::operations::source_syntax::OriginalCall>>,
        observed: &CoordinatorProjection,
        entries: u64,
    ) -> Result<(), Refusal> {
        self.check_native_budget_census(census)?;
        let mut original = self.native_budget_profiles(census, entries)?;
        let additions = self.native_owner_sites(census, entries)?;
        let owner = &additions.first().ok_or(Refusal::UnsupportedContext)?.call;
        if additions.iter().any(|site| &site.call != owner)
            || original
                .unresolved_calls
                .iter()
                .filter(|call| *call == owner)
                .count()
                != 1
        {
            return Err(Refusal::UnsupportedContext);
        }
        original.unresolved_calls.retain(|call| call != owner);
        original.sites.extend(additions);
        if observed != &original {
            return Err(Refusal::UnsupportedContext);
        }
        Ok(())
    }

    pub(super) fn native_owner_sites(
        &self,
        census: &BTreeMap<String, Vec<super::operations::source_syntax::OriginalCall>>,
        entries: u64,
    ) -> Result<Vec<CoordinatorHelperSite>, Refusal> {
        let native = self.native_policy()?.function;
        let block = coordinator_native_block(native)?;
        let mut projection = CoordinatorProjector {
            census,
            function: "Native::validate_native_parameters",
            sites: Vec::new(),
            attempts: entries,
        };
        projection.native_owner(block)?;
        Ok(projection.sites)
    }

    pub(super) fn native_budget_work(
        &self,
        census: &BTreeMap<String, Vec<super::operations::source_syntax::OriginalCall>>,
        native_entries: u64,
    ) -> Result<CoordinatorWork, Refusal> {
        let projection = self.native_budget_profiles(census, native_entries)?;
        let (effects, transfers) = coordinator_effects(&projection)?;
        let native = self.native_policy()?.function;
        let native_block = coordinator_native_block(native)?;
        let budget = retained_budget_evaluate(&self.definitions)?;
        let profiles = coordinator_event_profiles(&projection, native_block, budget)?;
        let initial = native
            .block
            .stmts
            .first()
            .ok_or(Refusal::UnsupportedContext)?;
        let selected = native
            .block
            .stmts
            .iter()
            .enumerate()
            .find(|(_, statement)| {
                matches!(statement, syn::Stmt::Expr(syn::Expr::Block(scope), _)
                if eq(from_ref(&scope.block), from_ref(native_block)))
            })
            .ok_or(Refusal::UnsupportedContext)?;
        let mut native_profiles = profiles;
        native_profiles.selected_blocks.insert(tokens(selected.1));
        let own = (|| {
            let mut plan = super::source_events::inspect(
                "Native::validate_native_parameters",
                [(0, initial), selected],
                &native_profiles,
            )?;
            let budget_plan = super::source_events::inspect(
                "Budget::SchemaWorkBudget::evaluate",
                budget.stmts.iter().enumerate(),
                &native_profiles,
            )?;
            plan.events.extend(budget_plan.events);
            plan.regions.extend(budget_plan.regions);
            plan.opaque_entries.extend(budget_plan.opaque_entries);
            let populations = coordinator_own_populations(&projection, &plan, native_block)
                .map_err(|_error| super::source_events::Refusal::PopulationRoster)?;
            Ok(CoordinatorOwnWork { plan, populations })
        })();
        Ok(CoordinatorWork {
            projection,
            effects,
            transfers,
            own,
            preflight: None,
            native_closures: None,
        })
    }
}

fn native_policy_expression(block: &syn::Block) -> Result<&syn::Expr, Refusal> {
    let mut found = None;
    for statement in &block.stmts {
        let syn::Stmt::Expr(syn::Expr::Block(scope), _) = statement else {
            continue;
        };
        for nested in &scope.block.stmts {
            let syn::Stmt::Local(local) = nested else {
                continue;
            };
            let syn::Pat::Ident(binding) = &local.pat else {
                continue;
            };
            if binding.ident != "work" {
                continue;
            }
            let initializer = local
                .init
                .as_ref()
                .ok_or(Refusal::SourceShape(SourceRole::Native))?;
            if binding.by_ref.is_some()
                || binding.subpat.is_some()
                || initializer.diverge.is_some()
                || found.replace(initializer.expr.as_ref()).is_some()
            {
                return Err(Refusal::SourceShape(SourceRole::Native));
            }
        }
    }
    found.ok_or(Refusal::SourceShape(SourceRole::Native))
}

// Population basis, not lexical order: a returned-error prefix is still an
// attempt even if a successful execution can reach the same site after debit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum CoordinatorStage {
    Attempt,
    Admitted,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::schema_validation) enum CoordinatorHelper {
    CheckedU64,
    FixedPrimitive,
    FixedShell,
    IdentityResidual,
    ReadinessRead,
    ReadinessDecision,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CoordinatorType {
    pub rust_type: &'static str,
    pub inline_operand: String,
}

impl CoordinatorType {
    pub(super) fn named(rust_type: &'static str) -> Self {
        Self {
            rust_type,
            inline_operand: format!("I_t({rust_type})"),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CoordinatorSignature {
    pub receiver: CoordinatorType,
    pub arguments: Vec<CoordinatorType>,
    pub result: CoordinatorType,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CoordinatorCallbackId {
    pub function: String,
    pub ordinal: usize,
    pub argument: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CoordinatorCallback {
    pub identity: CoordinatorCallbackId,
    pub expression: String,
    pub parameters: Vec<String>,
    pub body: String,
    pub environment_operand: String,
    pub input: CoordinatorType,
    pub output: CoordinatorType,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CoordinatorResidual {
    pub representation: CoordinatorType,
    pub destination: CoordinatorType,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CoordinatorHelperSite {
    pub call: super::operations::source_syntax::OriginalCall,
    pub expression: String,
    pub helper: CoordinatorHelper,
    pub stage: CoordinatorStage,
    pub population_upper: u64,
    pub signature: CoordinatorSignature,
    pub callback: Option<CoordinatorCallback>,
    pub enclosing_callback: Option<CoordinatorCallbackId>,
    pub residual: Option<CoordinatorResidual>,
}

// Source/type DATA only. Selected std/check/backend/layout profiles, callback
// work, transfers and final retirement still need the parent's independent join.
#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CoordinatorProjection {
    pub sites: Vec<CoordinatorHelperSite>,
    pub unresolved_calls: Vec<super::operations::source_syntax::OriginalCall>,
}

struct CoordinatorProjector<'a> {
    census: &'a BTreeMap<String, Vec<super::operations::source_syntax::OriginalCall>>,
    function: &'static str,
    sites: Vec<CoordinatorHelperSite>,
    attempts: u64,
}

fn checked_retained_items(
    definitions: &[(SourceRole, syn::Item)],
    role: SourceRole,
    supported: syn::File,
) -> Result<(), Refusal> {
    if definitions
        .iter()
        .filter(|(actual_role, _)| *actual_role == role)
        .count()
        != supported.items.len()
    {
        return Err(Refusal::SourceShape(role));
    }
    for expected in supported.items {
        if definitions
            .iter()
            .filter(|(actual_role, actual)| {
                *actual_role == role && recipe_item_matches(actual, &expected)
            })
            .count()
            != 1
        {
            return Err(Refusal::SourceShape(role));
        }
    }
    Ok(())
}

fn retained_budget_constructor(
    definitions: &[(SourceRole, syn::Item)],
) -> Result<&syn::ImplItemFn, Refusal> {
    let mut selected = None;
    for (role, item) in definitions {
        if *role == SourceRole::Budget
            && let syn::Item::Impl(implementation) = item
            && tokens(&implementation.self_ty) == "SchemaWorkBudget"
        {
            for member in &implementation.items {
                if let syn::ImplItem::Fn(function) = member
                    && function.sig.ident == "new"
                    && selected.replace(function).is_some()
                {
                    return Err(Refusal::SourceShape(SourceRole::Budget));
                }
            }
        }
    }
    selected.ok_or(Refusal::SourceShape(SourceRole::Budget))
}

fn budget_constructor_allowance(constructor: &syn::ImplItemFn) -> Result<&syn::Expr, Refusal> {
    let [syn::Stmt::Expr(syn::Expr::Struct(value), None)] = constructor.block.stmts.as_slice()
    else {
        return Err(Refusal::SourceShape(SourceRole::Budget));
    };
    let mut remaining = value
        .fields
        .iter()
        .filter(|field| matches!(&field.member, syn::Member::Named(name) if name == "remaining"));
    let field = remaining
        .next()
        .ok_or(Refusal::SourceShape(SourceRole::Budget))?;
    if remaining.next().is_some() {
        return Err(Refusal::SourceShape(SourceRole::Budget));
    }
    Ok(&field.expr)
}

fn select_native_budget_setup(parsed: &syn::File) -> Result<Option<syn::ItemFn>, Refusal> {
    let mut selected = parsed.items.iter().filter(|item| {
        matches!(item, syn::Item::Fn(function)
            if function.sig.ident == "native_schema_work_budget")
    });
    let Some(actual) = selected.next() else {
        return Ok(None);
    };
    if selected.next().is_some() {
        return Err(Refusal::SourceShape(SourceRole::Native));
    }
    let supported = native_budget_setup_recipe();
    if !supported
        .items
        .iter()
        .any(|item| recipe_item_matches(actual, item))
    {
        return Err(Refusal::SourceShape(SourceRole::Native));
    }
    let syn::Item::Fn(function) = actual else {
        return Err(Refusal::SourceShape(SourceRole::Native));
    };
    Ok(Some(function.clone()))
}

fn native_budget_setup_recipe() -> syn::File {
    syn::parse_quote! {
        #[must_use]
        pub const fn native_schema_work_budget(funded_scratch: u64) -> SchemaWorkBudget {
            SchemaWorkBudget::new(SchemaWorkLimits::new(
                SINGLE_WORK,
                AUCTION_WORK,
                funded_scratch,
            ))
        }
    }
}

#[cfg(test)]
pub(super) fn assert_budget_setup_source(source: &CoordinatorSources) {
    let actual = source.budget_setup_source().unwrap();
    assert_eq!(actual.factory.sig.ident, "native_schema_work_budget");
    assert_eq!(actual.constructor.sig.ident, "new");
    let expected: syn::Expr = syn::parse_quote!(limits.auction_work_units);
    assert_eq!(tokens(&*actual.allowance), tokens(&expected));
    assert!(!source.definitions.iter().any(|(role, item)| {
        *role == SourceRole::Native
            && matches!(item, syn::Item::Fn(function)
                if function.sig.ident == "native_schema_work_budget")
    }));

    let mut missing = CoordinatorSources::retain(
        source.definitions.clone(),
        source.native_initialization.clone(),
        None,
    );
    assert_eq!(
        missing.budget_setup_source(),
        Err(Refusal::SourceShape(SourceRole::Native))
    );
    missing.native_budget_setup = Some((*actual.factory).clone());
    assert_eq!(missing.budget_setup_source(), Ok(actual.clone()));
    let factory = missing.native_budget_setup.as_mut().unwrap();
    factory.sig.ident = syn::Ident::new("wrong_budget", factory.sig.ident.span());
    assert_eq!(
        missing.budget_setup_source(),
        Err(Refusal::SourceShape(SourceRole::Native))
    );

    let mut wrong_allowance = CoordinatorSources::retain(
        source.definitions.clone(),
        source.native_initialization.clone(),
        source.native_budget_setup.clone(),
    );
    let changed_constructor = wrong_allowance
        .definitions
        .iter_mut()
        .filter(|(role, _)| *role == SourceRole::Budget)
        .filter_map(|(_, item)| {
            if let syn::Item::Impl(implementation) = item {
                Some(implementation)
            } else {
                None
            }
        })
        .flat_map(|implementation| &mut implementation.items)
        .find_map(|member| {
            if let syn::ImplItem::Fn(function) = member
                && function.sig.ident == "new"
            {
                Some(function)
            } else {
                None
            }
        })
        .unwrap();
    let syn::Stmt::Expr(syn::Expr::Struct(value), None) =
        changed_constructor.block.stmts.first_mut().unwrap()
    else {
        panic!("actual budget constructor before-state");
    };
    for field in &mut value.fields {
        if matches!(&field.member, syn::Member::Named(name) if name == "remaining") {
            field.expr = syn::parse_quote!(limits.single_evaluation_work_units);
        }
    }
    assert_eq!(
        wrong_allowance.budget_setup_source(),
        Err(Refusal::SourceShape(SourceRole::Budget))
    );
}

pub(super) fn retained_budget_evaluate(
    definitions: &[(SourceRole, syn::Item)],
) -> Result<&syn::Block, Refusal> {
    for (role, item) in definitions {
        if *role != SourceRole::Budget {
            continue;
        }
        if let syn::Item::Impl(implementation) = item
            && tokens(&implementation.self_ty) == "SchemaWorkBudget"
        {
            for member in &implementation.items {
                if let syn::ImplItem::Fn(function) = member
                    && function.sig.ident == "evaluate"
                {
                    return Ok(&function.block);
                }
            }
        }
    }
    Err(Refusal::SourceShape(SourceRole::Budget))
}

pub(super) fn coordinator_local<'a>(
    block: &'a syn::Block,
    name: &str,
) -> Result<&'a syn::Expr, Refusal> {
    let mut found = None;
    for statement in &block.stmts {
        if let syn::Stmt::Local(local) = statement
            && let syn::Pat::Ident(binding) = &local.pat
            && binding.ident == name
        {
            let initializer = local.init.as_ref().ok_or(Refusal::UnsupportedContext)?;
            if initializer.diverge.is_some() || found.replace(initializer.expr.as_ref()).is_some() {
                return Err(Refusal::UnsupportedContext);
            }
        }
    }
    found.ok_or(Refusal::UnsupportedContext)
}

pub(super) fn coordinator_native_block(function: &syn::ItemFn) -> Result<&syn::Block, Refusal> {
    let mut found = None;
    for statement in &function.block.stmts {
        if let syn::Stmt::Expr(syn::Expr::Block(scope), _) = statement
            && coordinator_local(&scope.block, "work").is_ok()
            && found.replace(&scope.block).is_some()
        {
            return Err(Refusal::SourceShape(SourceRole::Native));
        }
    }
    found.ok_or(Refusal::SourceShape(SourceRole::Native))
}

pub(super) fn coordinator_method(expression: &syn::Expr) -> Result<&syn::ExprMethodCall, Refusal> {
    if let syn::Expr::MethodCall(method) = expression {
        return Ok(method);
    }
    Err(Refusal::UnsupportedContext)
}

pub(super) fn coordinator_try(expression: &syn::Expr) -> Result<&syn::Expr, Refusal> {
    if let syn::Expr::Try(propagation) = expression {
        return Ok(&propagation.expr);
    }
    Err(Refusal::UnsupportedContext)
}

pub(super) fn coordinator_callback(
    method: &syn::ExprMethodCall,
) -> Result<&syn::ExprClosure, Refusal> {
    if method.args.len() == 1
        && let Some(syn::Expr::Closure(callback)) = method.args.first()
    {
        return Ok(callback);
    }
    Err(Refusal::UnsupportedContext)
}

impl CoordinatorProjector<'_> {
    fn site_mut(&mut self, index: usize) -> Result<&mut CoordinatorHelperSite, Refusal> {
        self.sites.get_mut(index).ok_or(Refusal::UnsupportedContext)
    }

    fn add(
        &mut self,
        expression: &syn::Expr,
        helper: CoordinatorHelper,
        stage: CoordinatorStage,
        signature: (&'static str, &[&'static str], &'static str),
    ) -> Result<usize, Refusal> {
        let method = coordinator_method(expression)?;
        let calls = self
            .census
            .get(self.function)
            .ok_or(Refusal::UnsupportedContext)?;
        let expected = tokens(expression);
        let mut candidates = calls
            .iter()
            .enumerate()
            .filter(|(_, call)| call.expression == expected);
        let (ordinal, call) = candidates.next().ok_or(Refusal::UnsupportedContext)?;
        if candidates.next().is_some()
            || call.function != self.function
            || call.ordinal != ordinal
            || method.method != call.callee.as_str()
            || call.receiver.as_deref() != Some(tokens(&method.receiver).as_str())
            || call.arguments != method.args.iter().map(tokens).collect::<Vec<_>>()
        {
            return Err(Refusal::UnsupportedContext);
        }
        let index = self.sites.len();
        self.sites.push(CoordinatorHelperSite {
            call: call.clone(),
            expression: expected,
            helper,
            stage,
            population_upper: match stage {
                CoordinatorStage::Attempt => self.attempts,
                CoordinatorStage::Admitted => return Err(Refusal::UnsupportedContext),
            },
            signature: CoordinatorSignature {
                receiver: CoordinatorType::named(signature.0),
                arguments: signature
                    .1
                    .iter()
                    .map(|name| CoordinatorType::named(name))
                    .collect(),
                result: CoordinatorType::named(signature.2),
            },
            callback: None,
            enclosing_callback: None,
            residual: None,
        });
        Ok(index)
    }

    fn callback(
        &mut self,
        index: usize,
        expression: &syn::Expr,
        input: &'static str,
        output: &'static str,
    ) -> Result<CoordinatorCallbackId, Refusal> {
        let callback = coordinator_callback(coordinator_method(expression)?)?;
        let site = self.site_mut(index)?;
        let identity = CoordinatorCallbackId {
            function: site.call.function.clone(),
            ordinal: site.call.ordinal,
            argument: 0,
        };
        site.callback = Some(CoordinatorCallback {
            identity: identity.clone(),
            expression: tokens(callback),
            parameters: callback.inputs.iter().map(tokens).collect(),
            body: tokens(&callback.body),
            environment_operand: format!(
                "I_t(callback:{}#{}:arg0)",
                identity.function, identity.ordinal
            ),
            input: CoordinatorType::named(input),
            output: CoordinatorType::named(output),
        });
        Ok(identity)
    }

    fn propagate(
        &mut self,
        expression: &syn::Expr,
        stage: CoordinatorStage,
        source: &'static str,
        value: &'static str,
        residual: &'static str,
        destination: &'static str,
    ) -> Result<usize, Refusal> {
        let operand = coordinator_try(expression)?;
        let index = self.add(
            operand,
            CoordinatorHelper::IdentityResidual,
            stage,
            (source, &[], value),
        )?;
        let site = self.site_mut(index)?;
        site.expression = tokens(expression);
        site.residual = Some(CoordinatorResidual {
            representation: CoordinatorType::named(residual),
            destination: CoordinatorType::named(destination),
        });
        Ok(index)
    }

    fn native_sites(&mut self, function: &syn::ItemFn, policy: &syn::Expr) -> Result<(), Refusal> {
        let block = coordinator_native_block(function)?;
        self.native_readiness(block)?;
        self.native_measurement(block)?;
        self.native_policy_sites(policy)?;
        self.native_cost(block)?;
        self.native_budget_result(block)
    }

    fn native_readiness(&mut self, block: &syn::Block) -> Result<(), Refusal> {
        use CoordinatorHelper::{ReadinessDecision, ReadinessRead};
        use CoordinatorStage::Attempt;

        let Some(syn::Stmt::Expr(syn::Expr::If(gate), _)) = block.stmts.first() else {
            return Err(Refusal::SourceShape(SourceRole::Native));
        };
        let syn::Expr::Binary(condition) = gate.cond.as_ref() else {
            return Err(Refusal::SourceShape(SourceRole::Native));
        };
        let syn::Expr::Binary(decision) = condition.left.as_ref() else {
            return Err(Refusal::SourceShape(SourceRole::Native));
        };
        self.add(
            &decision.left,
            ReadinessRead,
            Attempt,
            ("&std::sync::OnceLock<bool>", &[], "Option<&bool>"),
        )?;
        let index = self.add(
            &decision.left,
            ReadinessDecision,
            Attempt,
            ("Option<&bool>", &["Option<&bool>"], "bool"),
        )?;
        self.site_mut(index)?.expression = tokens(decision);
        Ok(())
    }

    fn native_owner(&mut self, block: &syn::Block) -> Result<(), Refusal> {
        use CoordinatorStage::Attempt;

        let owner = coordinator_local(block, "owner")?;
        let adapter = coordinator_try(owner)?;
        self.add(
            adapter,
            CoordinatorHelper::FixedShell,
            Attempt,
            (
                "Option<&'static str>",
                &["NativeSchemaError"],
                "Result<&'static str,NativeSchemaError>",
            ),
        )?;
        self.propagate(
            owner,
            Attempt,
            "Result<&'static str,NativeSchemaError>",
            "&'static str",
            "Result<std::convert::Infallible,NativeSchemaError>",
            "Result<(),NativeSchemaError>",
        )?;
        Ok(())
    }

    fn native_measurement(&mut self, block: &syn::Block) -> Result<(), Refusal> {
        use CoordinatorStage::Attempt;

        let stats = coordinator_local(block, "stats")?;
        let adapter = coordinator_try(stats)?;
        let index = self.add(
            adapter,
            CoordinatorHelper::FixedShell,
            Attempt,
            (
                "Result<SchemaInputStats,SchemaInputError>",
                &[],
                "Result<SchemaInputStats,NativeSchemaError>",
            ),
        )?;
        self.callback(index, adapter, "SchemaInputError", "NativeSchemaError")?;
        self.propagate(
            stats,
            Attempt,
            "Result<SchemaInputStats,NativeSchemaError>",
            "SchemaInputStats",
            "Result<std::convert::Infallible,NativeSchemaError>",
            "Result<(),NativeSchemaError>",
        )?;
        Ok(())
    }

    fn native_policy_sites(&mut self, policy: &syn::Expr) -> Result<(), Refusal> {
        use CoordinatorHelper::{CheckedU64, FixedShell};
        use CoordinatorStage::Attempt;

        let outer = coordinator_method(policy)?;
        let inner_expression = outer.receiver.as_ref();
        let inner = coordinator_method(inner_expression)?;
        let first = inner.receiver.as_ref();
        self.add(first, CheckedU64, Attempt, ("u64", &["u64"], "Option<u64>"))?;
        let inner_index = self.add(
            inner_expression,
            FixedShell,
            Attempt,
            ("Option<u64>", &[], "Option<u64>"),
        )?;
        let inner_callback = self.callback(inner_index, inner_expression, "u64", "Option<u64>")?;
        let outer_index = self.add(
            policy,
            FixedShell,
            Attempt,
            ("Option<u64>", &[], "Option<u64>"),
        )?;
        let outer_callback = self.callback(outer_index, policy, "u64", "Option<u64>")?;
        let callback = coordinator_callback(inner)?;
        let syn::Expr::Block(body) = callback.body.as_ref() else {
            return Err(Refusal::SourceShape(SourceRole::Native));
        };
        self.native_node_arithmetic(&body.block, &inner_callback)?;
        let units = coordinator_callback(outer)?.body.as_ref();
        let units_index = self.add(units, CheckedU64, Attempt, ("u64", &["u64"], "Option<u64>"))?;
        self.site_mut(units_index)?.enclosing_callback = Some(outer_callback);
        Ok(())
    }

    fn native_node_arithmetic(
        &mut self,
        block: &syn::Block,
        callback: &CoordinatorCallbackId,
    ) -> Result<(), Refusal> {
        use CoordinatorStage::Attempt;

        let nodes = coordinator_local(block, "nodes")?;
        let checked = coordinator_try(nodes)?;
        let node_index = self.add(
            checked,
            CoordinatorHelper::CheckedU64,
            Attempt,
            ("u64", &["u64"], "Option<u64>"),
        )?;
        self.site_mut(node_index)?.enclosing_callback = Some(callback.clone());
        let propagation = self.propagate(
            nodes,
            Attempt,
            "Option<u64>",
            "u64",
            "Option<std::convert::Infallible>",
            "Option<u64>",
        )?;
        self.site_mut(propagation)?.enclosing_callback = Some(callback.clone());
        let Some(syn::Stmt::Expr(bytes, None)) = block.stmts.last() else {
            return Err(Refusal::SourceShape(SourceRole::Native));
        };
        let bytes_index = self.add(
            bytes,
            CoordinatorHelper::CheckedU64,
            Attempt,
            ("u64", &["u64"], "Option<u64>"),
        )?;
        self.site_mut(bytes_index)?.enclosing_callback = Some(callback.clone());
        Ok(())
    }

    fn native_cost(&mut self, block: &syn::Block) -> Result<(), Refusal> {
        use CoordinatorHelper::FixedShell;
        use CoordinatorStage::Attempt;

        let cost = coordinator_local(block, "cost")?;
        let mapped = coordinator_method(cost)?.receiver.as_ref();
        let index = self.add(
            mapped,
            FixedShell,
            Attempt,
            ("Option<u64>", &[], "Option<SchemaEvaluationCost>"),
        )?;
        self.callback(index, mapped, "u64", "SchemaEvaluationCost")?;
        self.add(
            cost,
            FixedShell,
            Attempt,
            (
                "Option<SchemaEvaluationCost>",
                &["SchemaCostError"],
                "Result<SchemaEvaluationCost,SchemaCostError>",
            ),
        )?;
        Ok(())
    }

    fn native_budget_result(&mut self, block: &syn::Block) -> Result<(), Refusal> {
        use CoordinatorStage::Attempt;

        let valid = coordinator_local(block, "valid")?;
        let adapter = coordinator_try(valid)?;
        let index = self.add(
            adapter,
            CoordinatorHelper::FixedShell,
            Attempt,
            (
                "Result<bool,SchemaEvaluationError>",
                &[],
                "Result<bool,NativeSchemaError>",
            ),
        )?;
        self.callback(index, adapter, "SchemaEvaluationError", "NativeSchemaError")?;
        self.propagate(
            valid,
            Attempt,
            "Result<bool,NativeSchemaError>",
            "bool",
            "Result<std::convert::Infallible,NativeSchemaError>",
            "Result<(),NativeSchemaError>",
        )?;
        Ok(())
    }

    fn budget_sites(&mut self, block: &syn::Block) -> Result<(), Refusal> {
        use CoordinatorHelper::{CheckedU64, FixedShell};
        use CoordinatorStage::Attempt;

        let cost = coordinator_local(block, "cost")?;
        let mapped = coordinator_try(cost)?;
        let index = self.add(
            mapped,
            FixedShell,
            Attempt,
            (
                "Result<SchemaEvaluationCost,SchemaCostError>",
                &[],
                "Result<SchemaEvaluationCost,SchemaEvaluationError>",
            ),
        )?;
        self.callback(index, mapped, "SchemaCostError", "SchemaEvaluationError")?;
        self.propagate(
            cost,
            Attempt,
            "Result<SchemaEvaluationCost,SchemaEvaluationError>",
            "SchemaEvaluationCost",
            "Result<std::convert::Infallible,SchemaEvaluationError>",
            "Result<bool,SchemaEvaluationError>",
        )?;
        let remaining = coordinator_local(block, "remaining")?;
        let adapter = coordinator_try(remaining)?;
        let checked = coordinator_method(adapter)?.receiver.as_ref();
        self.add(
            checked,
            CheckedU64,
            Attempt,
            ("u64", &["u64"], "Option<u64>"),
        )?;
        self.add(
            adapter,
            FixedShell,
            Attempt,
            (
                "Option<u64>",
                &["SchemaEvaluationError"],
                "Result<u64,SchemaEvaluationError>",
            ),
        )?;
        self.propagate(
            remaining,
            Attempt,
            "Result<u64,SchemaEvaluationError>",
            "u64",
            "Result<std::convert::Infallible,SchemaEvaluationError>",
            "Result<bool,SchemaEvaluationError>",
        )?;
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::schema_validation) struct CoordinatorRole {
    pub function: String,
    pub ordinal: usize,
    pub helper: CoordinatorHelper,
}

impl CoordinatorRole {
    fn of(site: &CoordinatorHelperSite) -> Self {
        Self {
            function: site.call.function.clone(),
            ordinal: site.call.ordinal,
            helper: site.helper,
        }
    }

    fn key(&self) -> String {
        format!("{}#{}:{:?}", self.function, self.ordinal, self.helper)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CoordinatorEffect {
    pub owner: CoordinatorRole,
    pub premise: super::operations::premises::Premise,
    pub population_upper: u64,
    pub expression: String,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::schema_validation) enum TransferPort {
    Receiver,
    Argument(usize),
    Result,
    CallbackInput,
    CallbackResult,
    CallbackEnvironment,
    PropagationOutput,
    Residual,
    ResidualDestination,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum TransferScope {
    // The existing approved fixed protocol supplies M_t<=4, not a target I_t.
    ApprovedFixedProtocol,
    // Creation/environment/final release are not paid merely by an E dispatch.
    CallbackEnvironmentUnresolved,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CoordinatorTransfer {
    pub function: String,
    pub ordinal: usize,
    pub port: TransferPort,
    pub representation: CoordinatorType,
    pub scope: TransferScope,
    pub covered_by: Vec<CoordinatorRole>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum OwnPopulationBound {
    NativeEntries,
    BudgetEntries,
    DebitEvents,
    Unresolved,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct OwnPopulationBinding {
    pub population: super::source_events::Population,
    pub bound: OwnPopulationBound,
    pub helper: Option<CoordinatorRole>,
}

// A source-backed symbolic partial P_i, never CommonSourceComplete. H/E refer
// to the existing approved owner; each approved transfer is M_t*I_t with the
// existing protocol bound. No layout, callback owner or missing effect is zero.
#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CoordinatorWork {
    pub projection: CoordinatorProjection,
    pub effects: Vec<CoordinatorEffect>,
    pub transfers: Vec<CoordinatorTransfer>,
    pub own: Result<CoordinatorOwnWork, super::source_events::Refusal>,
    pub preflight: Option<super::preflight::PreflightWork>,
    pub native_closures: Option<super::closure_env::NativeClosureWork>,
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CoordinatorOwnWork {
    pub plan: super::source_events::Plan,
    pub populations: Vec<OwnPopulationBinding>,
}

pub(super) fn coordinator_effects(
    projection: &CoordinatorProjection,
) -> Result<(Vec<CoordinatorEffect>, Vec<CoordinatorTransfer>), Refusal> {
    use super::operations::premises::Premise;
    let mut effects = Vec::new();
    let mut transfers = Vec::new();
    let mut seen = BTreeSet::new();
    for site in &projection.sites {
        let owner = CoordinatorRole::of(site);
        if !seen.insert(owner.clone()) {
            return Err(Refusal::UnsupportedContext);
        }
        let premise = match site.helper {
            CoordinatorHelper::CheckedU64
            | CoordinatorHelper::FixedPrimitive
            | CoordinatorHelper::ReadinessRead
            | CoordinatorHelper::ReadinessDecision => Premise::H,
            CoordinatorHelper::FixedShell | CoordinatorHelper::IdentityResidual => Premise::E,
        };
        effects.push(CoordinatorEffect {
            owner,
            premise,
            population_upper: site.population_upper,
            expression: site.expression.clone(),
        });
        match site.helper {
            CoordinatorHelper::FixedShell => shell_transfers(&mut transfers, site)?,
            CoordinatorHelper::IdentityResidual => {
                residual_transfers(&mut transfers, site, &projection.sites)?;
            }
            CoordinatorHelper::CheckedU64
            | CoordinatorHelper::FixedPrimitive
            | CoordinatorHelper::ReadinessRead
            | CoordinatorHelper::ReadinessDecision => {}
        }
    }
    check_coordinator_role_pairs(&effects)?;
    Ok((effects, transfers))
}

fn check_coordinator_role_pairs(effects: &[CoordinatorEffect]) -> Result<(), Refusal> {
    use CoordinatorHelper::{
        CheckedU64, FixedPrimitive, FixedShell, IdentityResidual, ReadinessDecision, ReadinessRead,
    };
    let mut groups = BTreeMap::<(&str, usize), Vec<CoordinatorHelper>>::new();
    for effect in effects {
        groups
            .entry((&effect.owner.function, effect.owner.ordinal))
            .or_default()
            .push(effect.owner.helper);
    }
    for roles in groups.values_mut() {
        roles.sort_unstable();
        if !matches!(
            roles.as_slice(),
            [CheckedU64 | FixedPrimitive | FixedShell]
                | [CheckedU64 | FixedPrimitive | FixedShell, IdentityResidual]
                | [ReadinessRead, ReadinessDecision]
        ) {
            return Err(Refusal::UnsupportedContext);
        }
    }
    Ok(())
}

fn transfer(
    transfers: &mut Vec<CoordinatorTransfer>,
    owner: CoordinatorRole,
    port: TransferPort,
    representation: CoordinatorType,
    scope: TransferScope,
) -> Result<(), Refusal> {
    if let Some(prior) = transfers.iter_mut().find(|prior| {
        prior.function == owner.function && prior.ordinal == owner.ordinal && prior.port == port
    }) {
        if prior.representation != representation
            || prior.scope != scope
            || prior.covered_by.contains(&owner)
        {
            return Err(Refusal::UnsupportedContext);
        }
        prior.covered_by.push(owner);
        return Ok(());
    }
    transfers.push(CoordinatorTransfer {
        function: owner.function.clone(),
        ordinal: owner.ordinal,
        port,
        representation,
        scope,
        covered_by: vec![owner],
    });
    Ok(())
}

fn shell_transfers(
    transfers: &mut Vec<CoordinatorTransfer>,
    site: &CoordinatorHelperSite,
) -> Result<(), Refusal> {
    use TransferScope::ApprovedFixedProtocol;
    let owner = CoordinatorRole::of(site);
    transfer(
        transfers,
        owner.clone(),
        TransferPort::Receiver,
        site.signature.receiver.clone(),
        ApprovedFixedProtocol,
    )?;
    transfer(
        transfers,
        owner.clone(),
        TransferPort::Result,
        site.signature.result.clone(),
        ApprovedFixedProtocol,
    )?;
    for (ordinal, argument) in site.signature.arguments.iter().enumerate() {
        transfer(
            transfers,
            owner.clone(),
            TransferPort::Argument(ordinal),
            argument.clone(),
            ApprovedFixedProtocol,
        )?;
    }
    if let Some(callback) = &site.callback {
        transfer(
            transfers,
            owner.clone(),
            TransferPort::CallbackInput,
            callback.input.clone(),
            ApprovedFixedProtocol,
        )?;
        transfer(
            transfers,
            owner.clone(),
            TransferPort::CallbackResult,
            callback.output.clone(),
            ApprovedFixedProtocol,
        )?;
        transfer(
            transfers,
            owner,
            TransferPort::CallbackEnvironment,
            CoordinatorType {
                rust_type: "source-selected closure environment",
                inline_operand: callback.environment_operand.clone(),
            },
            TransferScope::CallbackEnvironmentUnresolved,
        )?;
    }
    Ok(())
}

fn residual_transfers(
    transfers: &mut Vec<CoordinatorTransfer>,
    site: &CoordinatorHelperSite,
    sites: &[CoordinatorHelperSite],
) -> Result<(), Refusal> {
    use TransferScope::ApprovedFixedProtocol;
    let owner = CoordinatorRole::of(site);
    let residual = site.residual.as_ref().ok_or(Refusal::UnsupportedContext)?;
    // The adapter result and its ? input are one interface representation.
    transfer(
        transfers,
        owner.clone(),
        TransferPort::Result,
        site.signature.receiver.clone(),
        ApprovedFixedProtocol,
    )?;
    transfer(
        transfers,
        owner.clone(),
        TransferPort::PropagationOutput,
        site.signature.result.clone(),
        ApprovedFixedProtocol,
    )?;
    transfer(
        transfers,
        owner.clone(),
        TransferPort::Residual,
        residual.representation.clone(),
        ApprovedFixedProtocol,
    )?;
    if let Some(parent) = &site.enclosing_callback {
        let callback_site = sites
            .iter()
            .find(|candidate| {
                candidate
                    .callback
                    .as_ref()
                    .is_some_and(|callback| callback.identity == *parent)
            })
            .ok_or(Refusal::UnsupportedContext)?;
        if callback_site
            .callback
            .as_ref()
            .ok_or(Refusal::UnsupportedContext)?
            .output
            != residual.destination
        {
            return Err(Refusal::UnsupportedContext);
        }
        // A None residual returns through the parent's existing callback edge.
        let shared = transfers
            .iter_mut()
            .find(|entry| {
                entry.function == parent.function
                    && entry.ordinal == parent.ordinal
                    && entry.port == TransferPort::CallbackResult
            })
            .ok_or(Refusal::UnsupportedContext)?;
        if shared.representation != residual.destination || shared.covered_by.contains(&owner) {
            return Err(Refusal::UnsupportedContext);
        }
        shared.covered_by.push(owner);
    } else {
        transfer(
            transfers,
            owner,
            TransferPort::ResidualDestination,
            residual.destination.clone(),
            ApprovedFixedProtocol,
        )?;
    }
    Ok(())
}

fn coordinator_event_profiles(
    projection: &CoordinatorProjection,
    native: &syn::Block,
    budget: &syn::Block,
) -> Result<super::source_events::Profiles, Refusal> {
    use super::source_events::TestProfile;
    let mut profiles = super::source_events::Profiles::default();
    for site in &projection.sites {
        if matches!(
            site.helper,
            CoordinatorHelper::ReadinessDecision | CoordinatorHelper::IdentityResidual
        ) {
            profiles.tests.insert(
                site.expression.clone(),
                TestProfile::Helper(CoordinatorRole::of(site).key()),
            );
        }
        if let Some(callback) = &site.callback
            && callback.input.rust_type == "SchemaCostError"
        {
            // The retained Budget declaration has precisely the Overflow variant.
            profiles
                .fixed_parameters
                .insert(callback.expression.clone());
        }
    }
    for statement in &budget.stmts {
        if let syn::Stmt::Expr(syn::Expr::If(branch), _) = statement
            && matches!(branch.cond.as_ref(), syn::Expr::Binary(_))
        {
            // Exact Budget fields and literals were checked before this walk.
            profiles
                .tests
                .insert(tokens(&branch.cond), TestProfile::Scalar);
        }
    }
    for statement in &native.stmts {
        if let syn::Stmt::Expr(syn::Expr::If(branch), _) = statement {
            coordinator_native_condition(&mut profiles, &branch.cond)?;
        }
    }
    let valid = coordinator_try(coordinator_local(native, "valid")?)?;
    let callback = coordinator_callback(coordinator_method(valid)?)?;
    if !matches!(callback.body.as_ref(), syn::Expr::Match(_)) {
        return Err(Refusal::UnsupportedContext);
    }
    profiles
        .tests
        .insert(tokens(&callback.body), TestProfile::FixedTag);
    Ok(profiles)
}

fn coordinator_native_condition(
    profiles: &mut super::source_events::Profiles,
    expression: &syn::Expr,
) -> Result<(), Refusal> {
    use super::source_events::TestProfile;

    match expression {
        syn::Expr::Binary(condition) => {
            profiles
                .tests
                .insert(tokens(condition), TestProfile::Boolean);
            profiles
                .compile_time_booleans
                .insert(tokens(&condition.right));
        }
        syn::Expr::Unary(condition) => {
            profiles
                .tests
                .insert(tokens(condition), TestProfile::Boolean);
        }
        syn::Expr::Call(_) | syn::Expr::Path(_) => {}
        syn::Expr::Array(_)
        | syn::Expr::Assign(_)
        | syn::Expr::Async(_)
        | syn::Expr::Await(_)
        | syn::Expr::Block(_)
        | syn::Expr::Break(_)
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
        | syn::Expr::Lit(_)
        | syn::Expr::Loop(_)
        | syn::Expr::Macro(_)
        | syn::Expr::Match(_)
        | syn::Expr::MethodCall(_)
        | syn::Expr::Paren(_)
        | syn::Expr::Range(_)
        | syn::Expr::RawAddr(_)
        | syn::Expr::Reference(_)
        | syn::Expr::Repeat(_)
        | syn::Expr::Return(_)
        | syn::Expr::Struct(_)
        | syn::Expr::Try(_)
        | syn::Expr::TryBlock(_)
        | syn::Expr::Tuple(_)
        | syn::Expr::Unsafe(_)
        | syn::Expr::Verbatim(_)
        | syn::Expr::While(_)
        | syn::Expr::Yield(_)
        | _ => return Err(Refusal::UnsupportedContext),
    }
    Ok(())
}

fn coordinator_own_populations(
    projection: &CoordinatorProjection,
    own: &super::source_events::Plan,
    native: &syn::Block,
) -> Result<Vec<OwnPopulationBinding>, Refusal> {
    use super::source_events::Population;
    let valid = coordinator_method(coordinator_try(coordinator_local(native, "valid")?)?)?;
    let evaluation = coordinator_method(&valid.receiver)?;
    let validation = evaluation.args.get(2).ok_or(Refusal::UnsupportedContext)?;
    let validation_expression = tokens(validation);
    let mut bindings = Vec::new();
    for region in &own.regions {
        let (function, is_callback) = match &region.population {
            Population::Function(function) => (function.as_str(), false),
            Population::Callback(site) => (site.function.as_str(), true),
            Population::LoopBody(_) | Population::LoopTest(_) => {
                bindings.push(OwnPopulationBinding {
                    population: region.population.clone(),
                    bound: OwnPopulationBound::Unresolved,
                    helper: None,
                });
                continue;
            }
        };
        let helper = projection
            .sites
            .iter()
            .find(|site| {
                site.call.function == function
                    && site
                        .callback
                        .as_ref()
                        .is_some_and(|callback| callback.expression == region.expression)
            })
            .map(CoordinatorRole::of);
        let bound = if !is_callback || helper.is_some() {
            match function {
                "Native::validate_native_parameters" => OwnPopulationBound::NativeEntries,
                "Budget::SchemaWorkBudget::evaluate" => OwnPopulationBound::BudgetEntries,
                _ => return Err(Refusal::UnsupportedContext),
            }
        } else if function == "Native::validate_native_parameters"
            && region.expression == validation_expression
        {
            OwnPopulationBound::DebitEvents
        } else {
            // In particular the untyped staging unwrap_or_else callback.
            OwnPopulationBound::Unresolved
        };
        bindings.push(OwnPopulationBinding {
            population: region.population.clone(),
            bound,
            helper,
        });
    }
    Ok(bindings)
}

// Conditional semantic DATA only. Actual callers still need check_sources'
// complete identity join; this kernel cannot construct an AttemptContext.
pub(super) struct MatchedDefinitions {
    pub limits: SchemaInputLimits,
    pub definitions: Vec<(SourceRole, syn::Item)>,
    pub native_initialization: Vec<(SourceRole, syn::Item)>,
    pub native_budget_setup: Option<syn::ItemFn>,
    pub calls: BTreeMap<String, Vec<super::operations::source_syntax::OriginalCall>>,
    pub forwarding: BTreeMap<String, Vec<super::operations::source_syntax::OriginalCall>>,
}

// Selected syntax DATA only; the existing reader/window still owns its bytes.
// No source authority, helper price, capture layout or qualification is issued.
pub(super) fn matched_definitions(
    sources: &ContextSources<'_>,
) -> Result<MatchedDefinitions, Refusal> {
    // Literal recipes stay independent of the include_bytes! identities.
    let mut definitions = Vec::new();
    let mut forwarding = BTreeMap::new();
    let mut native_initialization = Vec::new();
    let mut native_budget_setup = None;
    for (role, bytes, supported) in [
        (SourceRole::Native, sources.native, native_recipe()),
        (SourceRole::Budget, sources.budget, budget_recipe()),
        (SourceRole::Input, sources.input, input_recipe()),
        (SourceRole::JsonSize, sources.json_size, json_size_recipe()),
        (
            SourceRole::JsonField,
            sources.json_field,
            json_field_recipe(),
        ),
        (
            SourceRole::ExchangeSchema,
            sources.exchange_schema,
            exchange_recipe(),
        ),
    ] {
        let parsed = parse(bytes, role)?;
        if role == SourceRole::JsonField {
            checked_json_field_scope(&parsed, &supported)?;
        }
        if role == SourceRole::Native {
            native_budget_setup = select_native_budget_setup(&parsed)?;
            let selected = require_recipe(&parsed, native_initialization_recipe(), role)?
                .into_iter()
                .map(|item| (role, item))
                .collect::<Vec<_>>();
            forwarding = original_definition_calls(&selected)?;
            native_initialization = selected;
        }
        if matches!(role, SourceRole::Input | SourceRole::JsonSize) {
            require_input_ownership(&parsed, &supported, role)?;
        }
        definitions.extend(
            require_recipe(&parsed, supported, role)?
                .into_iter()
                .map(|item| (role, item)),
        );
    }

    let mut extraction = NativeLimits {
        hits: Some(0),
        limits: None,
    };
    for (role, item) in &mut definitions {
        if *role == SourceRole::Native
            && let syn::Item::Fn(function) = item
            && function.sig.ident == "validate_native_parameters"
        {
            extraction.visit_block_mut(&mut function.block);
        }
    }
    if extraction.hits != Some(1) {
        return Err(Refusal::SourceShape(SourceRole::Native));
    }
    let limits = extraction
        .limits
        .ok_or(Refusal::SourceShape(SourceRole::Native))?;
    let calls = original_definition_calls(&definitions)?;
    Ok(MatchedDefinitions {
        limits,
        definitions,
        native_initialization,
        native_budget_setup,
        calls,
        forwarding,
    })
}

fn original_definition_calls(
    definitions: &[(SourceRole, syn::Item)],
) -> Result<BTreeMap<String, Vec<super::operations::source_syntax::OriginalCall>>, Refusal> {
    let mut calls = BTreeMap::new();
    for (role, item) in definitions {
        if let syn::Item::Fn(function) = item {
            let identity = format!("{role:?}::{}", function.sig.ident);
            let original =
                super::operations::source_syntax::original_calls(&identity, &function.block);
            if calls.insert(identity, original).is_some() {
                return Err(Refusal::SourceShape(*role));
            }
        }
        if let syn::Item::Impl(implementation) = item {
            let owner = tokens(&implementation.self_ty);
            for member in &implementation.items {
                if let syn::ImplItem::Fn(function) = member {
                    let identity = format!("{role:?}::{owner}::{}", function.sig.ident);
                    let original = super::operations::source_syntax::original_calls(
                        &identity,
                        &function.block,
                    );
                    if calls.insert(identity, original).is_some() {
                        return Err(Refusal::SourceShape(*role));
                    }
                }
            }
        }
    }
    Ok(calls)
}

pub(super) fn check_recipes(sources: &ContextSources<'_>) -> Result<SchemaInputLimits, Refusal> {
    matched_definitions(sources).map(|matched| matched.limits)
}

fn nonempty_collection(value: &Value) -> bool {
    match value {
        Value::Array(items) => !items.is_empty(),
        Value::Object(items) => !items.is_empty(),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => false,
    }
}

// Selection cannot erase an impl, declaration, binding or expansion that can
// change the implicit cleanup of the matched input/Counter types. Test-only
// modules cannot affect this production closure; unused functions may remain
// only when their syntax introduces no additional items or macro effects.

fn checked_json_field_scope(actual: &syn::File, supported: &syn::File) -> Result<(), Refusal> {
    let namespace: syn::File = syn::parse_quote! {
        use serde::{Deserialize, Deserializer, Serialize, Serializer};
        const _: fn(JsonField<()>) -> Option<()> = move_payload::<()>;
    };
    let test_attribute: syn::Attribute = syn::parse_quote!(#[cfg(test)]);
    for item in &actual.items {
        if supported
            .items
            .iter()
            .chain(&namespace.items)
            .any(|expected| recipe_item_matches(item, expected))
        {
            continue;
        }
        let admitted = match item {
            syn::Item::Mod(module) => {
                module.attrs.len() == 1
                    && module
                        .attrs
                        .first()
                        .is_some_and(|attr| tokens(attr) == tokens(&test_attribute))
            }
            syn::Item::Fn(function) => unmatched_input_function(function, supported),
            syn::Item::Impl(implementation) => {
                implementation.trait_.is_some() && implementation.attrs.iter().all(literal_doc)
            }
            syn::Item::Const(_)
            | syn::Item::Enum(_)
            | syn::Item::ExternCrate(_)
            | syn::Item::ForeignMod(_)
            | syn::Item::Macro(_)
            | syn::Item::Static(_)
            | syn::Item::Struct(_)
            | syn::Item::Trait(_)
            | syn::Item::TraitAlias(_)
            | syn::Item::Type(_)
            | syn::Item::Union(_)
            | syn::Item::Use(_)
            | syn::Item::Verbatim(_)
            | _ => false,
        };
        if !admitted {
            return Err(Refusal::SourceShape(SourceRole::JsonField));
        }
    }
    Ok(())
}
fn require_input_ownership(
    actual: &syn::File,
    supported: &syn::File,
    role: SourceRole,
) -> Result<(), Refusal> {
    let test_attribute: syn::Attribute = syn::parse_quote!(#[cfg(test)]);
    for item in &actual.items {
        if supported
            .items
            .iter()
            .any(|expected| recipe_item_matches(item, expected))
        {
            continue;
        }
        if let syn::Item::Mod(module) = item
            && module.attrs.len() == 1
            && module
                .attrs
                .first()
                .is_some_and(|attribute| tokens(attribute) == tokens(&test_attribute))
        {
            continue;
        }
        if let syn::Item::Fn(function) = item
            && unmatched_input_function(function, supported)
        {
            continue;
        }
        return Err(Refusal::SourceShape(role));
    }
    Ok(())
}

fn unmatched_input_function(function: &syn::ItemFn, supported: &syn::File) -> bool {
    let mut referenced = ReferencedInputName {
        candidate: function.sig.ident.unraw(),
        found: false,
    };
    // The enabled traversal API is VisitMut; scan scratch clones so neither
    // the original source items nor the independent profile can be rewritten.
    referenced.visit_file_mut(&mut supported.clone());
    if referenced.found {
        return false;
    }
    if function
        .attrs
        .iter()
        .any(|attribute| !literal_doc(attribute))
    {
        return false;
    }
    let mut noise = UnexpandedInputNoise { closed: true };
    noise.visit_signature_mut(&mut function.sig.clone());
    noise.visit_block_mut(&mut function.block.clone());
    noise.closed
}

// Conservatively forbid every profile name, not only its explicit free calls:
// an additional function can also shadow prelude constructors such as Ok/Err.
struct ReferencedInputName {
    candidate: syn::Ident,
    found: bool,
}

impl VisitMut for ReferencedInputName {
    fn visit_ident_mut(&mut self, i: &mut syn::Ident) {
        if i.unraw() == self.candidate {
            self.found = true;
        }
    }
}

struct UnexpandedInputNoise {
    closed: bool,
}

impl VisitMut for UnexpandedInputNoise {
    fn visit_token_stream_mut(&mut self, _tokens: &mut proc_macro2::TokenStream) {
        self.closed = false;
    }

    fn visit_item_mut(&mut self, _item: &mut syn::Item) {
        self.closed = false;
    }

    fn visit_macro_mut(&mut self, _macro: &mut syn::Macro) {
        self.closed = false;
    }

    fn visit_attribute_mut(&mut self, i: &mut syn::Attribute) {
        if !literal_doc(i) {
            self.closed = false;
        }
    }
}

fn parse(source: &[u8], role: SourceRole) -> Result<syn::File, Refusal> {
    let file = parse_file(source).map_err(|()| Refusal::SourceShape(role))?;
    if file.shebang.is_some()
        || file.frontmatter.is_some()
        || file
            .attrs
            .iter()
            .any(|attribute| !literal_root_doc(attribute))
    {
        return Err(Refusal::SourceShape(role));
    }
    Ok(file)
}

// Only selected top-level definitions count. A test or unused nested helper
// cannot supply a recipe. Duplicate definitions/impls refuse, as do unexpected
// non-doc attributes, changed signatures, callee arguments or nested control flow.
fn require_recipe(
    actual: &syn::File,
    supported: syn::File,
    role: SourceRole,
) -> Result<Vec<syn::Item>, Refusal> {
    let mut selected = Vec::new();
    for expected in supported.items {
        let mut candidates = actual.items.iter().filter(|item| match (*item, &expected) {
            (syn::Item::Fn(left), syn::Item::Fn(right)) => left.sig.ident == right.sig.ident,
            (syn::Item::Const(left), syn::Item::Const(right)) => left.ident == right.ident,
            (syn::Item::Static(left), syn::Item::Static(right)) => left.ident == right.ident,
            (syn::Item::Struct(left), syn::Item::Struct(right)) => left.ident == right.ident,
            (syn::Item::Enum(left), syn::Item::Enum(right)) => left.ident == right.ident,
            (syn::Item::Impl(left), syn::Item::Impl(right)) => {
                tokens(&left.self_ty) == tokens(&right.self_ty)
                    && left.trait_.as_ref().map(|(path, _)| tokens(path))
                        == right.trait_.as_ref().map(|(path, _)| tokens(path))
            }
            (syn::Item::Use(_), syn::Item::Use(_)) => tokens(*item) == tokens(&expected),
            _ => false,
        });
        let Some(candidate) = candidates.next() else {
            return Err(Refusal::SourceShape(role));
        };
        if candidates.next().is_some() || !recipe_item_matches(candidate, &expected) {
            return Err(Refusal::SourceShape(role));
        }
        selected.push(candidate.clone());
    }
    Ok(selected)
}

// Narrow test-only access to the existing profiles. The body is borrowed from
// the original selected item; narrowed clones are used only for comparison.
#[cfg(test)]
pub(in crate::schema_validation) struct StackFunction<'a> {
    body: &'a syn::Block,
    profile_body: syn::Block,
    actual: syn::Item,
    supported: syn::Item,
}

#[cfg(test)]
impl<'a> StackFunction<'a> {
    pub fn body(&self) -> &'a syn::Block {
        self.body
    }

    pub fn profile_body(&self) -> &syn::Block {
        &self.profile_body
    }

    pub fn matches_profile(&self) -> bool {
        recipe_item_matches(&self.actual, &self.supported)
    }
}

#[cfg(test)]
pub(in crate::schema_validation) enum StackSelectionRefusal {
    Missing,
    Duplicate,
}

#[cfg(test)]
fn stack_profile(role: SourceRole) -> Option<syn::File> {
    match role {
        SourceRole::Native => Some(native_recipe()),
        SourceRole::Budget => Some(budget_recipe()),
        SourceRole::Input => Some(input_recipe()),
        SourceRole::JsonSize => Some(json_size_recipe()),
        SourceRole::JsonField
        | SourceRole::ExchangeSchema
        | SourceRole::ExchangeRun
        | SourceRole::ExchangeSplit
        | SourceRole::ExchangeLimits
        | SourceRole::DispatchGenerator
        | SourceRole::Formats => None,
    }
}

#[cfg(test)]
fn stack_function_members<'a>(
    item: &'a syn::Item,
    owner: Option<&str>,
    name: &str,
) -> Vec<(&'a syn::Block, syn::Item)> {
    match (owner, item) {
        (None, syn::Item::Fn(function)) if function.sig.ident == name => {
            vec![(&function.block, item.clone())]
        }
        (Some(owner_name), syn::Item::Impl(implementation))
            if tokens(&implementation.self_ty) == owner_name =>
        {
            implementation
                .items
                .iter()
                .filter_map(|member| {
                    let syn::ImplItem::Fn(function) = member else {
                        return None;
                    };
                    if function.sig.ident != name {
                        return None;
                    }
                    let mut selected = implementation.clone();
                    selected.items = vec![member.clone()];
                    Some((&function.block, syn::Item::Impl(selected)))
                })
                .collect()
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
pub(in crate::schema_validation) fn stack_function<'a>(
    definitions: &'a [(SourceRole, syn::Item)],
    role: SourceRole,
    owner: Option<&str>,
    name: &str,
) -> Result<StackFunction<'a>, StackSelectionRefusal> {
    let mut candidates = definitions
        .iter()
        .filter(|(actual_role, _)| *actual_role == role)
        .flat_map(|(_, item)| stack_function_members(item, owner, name));
    let (body, actual) = candidates.next().ok_or(StackSelectionRefusal::Missing)?;
    if candidates.next().is_some() {
        return Err(StackSelectionRefusal::Duplicate);
    }
    let profile = stack_profile(role).ok_or(StackSelectionRefusal::Missing)?;
    let (profile_body, supported) = profile
        .items
        .iter()
        .flat_map(|item| stack_function_members(item, owner, name))
        .next()
        .ok_or(StackSelectionRefusal::Missing)?;
    Ok(StackFunction {
        body,
        profile_body: profile_body.clone(),
        actual,
        supported,
    })
}

#[cfg(test)]
pub(in crate::schema_validation) fn stack_profile_matches(
    definitions: &[(SourceRole, syn::Item)],
    role: SourceRole,
) -> bool {
    let Some(profile) = stack_profile(role) else {
        return false;
    };
    let mut actual = profile.clone();
    actual.items = definitions
        .iter()
        .filter(|(selected, _)| *selected == role)
        .map(|(_, item)| item.clone())
        .collect();
    require_recipe(&actual, profile, role).is_ok()
}

fn recipe_item_matches(actual: &syn::Item, supported: &syn::Item) -> bool {
    tokens(&without_docs(actual.clone())) == tokens(&without_docs(supported.clone()))
}

// One local cache is constructed and exclusively borrowed by one validation
// in each selected dispatch arm. This is per fresh cache, not an auction count.
pub(super) fn fresh_dispatch(
    source: &[u8],
) -> Result<super::partition::CoupledPopulation, Refusal> {
    let pound = Pound::default();
    // Nested quote bodies retain lexical spacing. Preserve the generator's
    // joint punctuation instead of weakening the existing token comparison.
    let question = proc_macro2::Punct::new('?', proc_macro2::Spacing::Joint);
    let ampersand = proc_macro2::Punct::new('&', proc_macro2::Spacing::Joint);
    let expected: syn::File = syn::parse_quote! {
        fn native_dispatch(owners: &[String]) -> TokenStream {
            let mut initializers = Vec::new();
            let mut validators = Vec::new();
            for (index, owner) in owners.iter().enumerate() {
                let marker = format_ident!("StagedSchema{index}");
                initializers.push(quote! { #pound marker::initialize_regexes() });
                validators.push(quote! {
                    #pound owner => {
                        let mut cache = #pound marker::new_search_cache()#question;
                        Some(#pound marker::is_valid(value, &mut cache))
                    }
                });
            }
            let initialization = if initializers.is_empty() {
                quote! { true }
            } else {
                quote! { #pound(#pound initializers)#ampersand #ampersand * }
            };
            quote! {
                #[cfg(not(target_arch = "wasm32"))]
                pub(super) fn initialize_native() -> bool { #pound initialization }
                #[cfg(not(target_arch = "wasm32"))]
                pub(super) fn validate_native(owner: &str, value: &serde_json::Value) -> Option<bool> {
                    match owner {
                        #pound(#pound validators,)*
                        _ => None,
                    }
                }
            }
        }
    };
    drop(require_recipe(
        &parse(source, SourceRole::DispatchGenerator)?,
        expected,
        SourceRole::DispatchGenerator,
    )?);
    Ok(super::partition::CoupledPopulation {
        factories: 1,
        validations: 1,
    })
}

struct NativeLimits {
    hits: Option<usize>,
    limits: Option<SchemaInputLimits>,
}

impl VisitMut for NativeLimits {
    fn visit_expr_struct_mut(&mut self, i: &mut syn::ExprStruct) {
        if i.qself.is_none() && i.path.is_ident("SchemaInputLimits") {
            self.hits = self.hits.and_then(|hits| hits.checked_add(1));
            let field = |name: &str| -> Option<u64> {
                let member = i.fields.iter().find(
                    |field| matches!(&field.member, syn::Member::Named(ident) if ident == name),
                )?;
                let syn::Expr::Lit(literal) = &member.expr else {
                    return None;
                };
                let syn::Lit::Int(integer) = &literal.lit else {
                    return None;
                };
                integer.base10_parse().ok()
            };
            self.limits = (|| {
                Some(SchemaInputLimits {
                    serialized_bytes: field("serialized_bytes")?,
                    nodes: field("nodes")?,
                    depth: u32::try_from(field("depth")?).ok()?,
                })
            })();
        }
        visit_mut::visit_expr_struct_mut(self, i);
    }
}

fn native_initialization_recipe() -> syn::File {
    syn::parse_quote! {
        use auctioneer_runtime::CatalogResourceCosts;
        #[cfg(not(target_arch = "wasm32"))]
        use std::sync::OnceLock;
        #[must_use]
        pub const fn native_schema_funded(costs: CatalogResourceCosts) -> bool {
            costs.resident_bytes >= NATIVE_CATALOG_RESIDENT_BYTES
                && costs.initialization_bytes >= NATIVE_CATALOG_INITIALIZATION_BYTES
                && costs.schema_validation_per_auction_bytes >= NATIVE_SCHEMA_SCRATCH_BYTES
        }
        #[cfg(not(target_arch = "wasm32"))]
        static INITIALIZED: OnceLock<bool> = OnceLock::new();
        #[must_use]
        pub fn initialize_native_schemas(costs: CatalogResourceCosts) -> bool {
            #[cfg(not(target_arch = "wasm32"))]
            {
                initialize_native_schemas_with_cell(
                    costs,
                    cfg!(feature = "schema-artifact-staging"),
                    &INITIALIZED,
                    super::staging::initialize_native,
                )
            }
            #[cfg(target_arch = "wasm32")]
            {
                let _: CatalogResourceCosts = costs;
                false
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        fn initialize_native_schemas_with_cell(
            costs: CatalogResourceCosts,
            staging_only: bool,
            cell: &OnceLock<bool>,
            initialize: impl FnOnce() -> bool,
        ) -> bool {
            if !native_schema_funded(costs) || staging_only { return false; }
            *cell.get_or_init(initialize)
        }
    }
}

// These are parsed data, never compiled copies of handwritten implementation.
// The entire cfg-gated native body is pinned, including the non-wasm schedule.
fn native_recipe() -> syn::File {
    syn::parse_quote! {
        #[cfg(not(target_arch = "wasm32"))]
        use super::{
            SchemaCostError, SchemaEvaluationCost, SchemaEvaluationError, SchemaInputLimits,
            measure_schema_input,
        };
        use super::{SchemaWorkBudget, SchemaWorkLimits};
        use serde_json::Value;
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub enum NativeSchemaError {
            InvalidParameters,
            Unavailable,
            Resource,
            Deadline,
        }
        #[must_use]
        pub fn native_schema_required(name: &str) -> bool {
            #[cfg(not(target_arch = "wasm32"))]
            { super::staging::native_required(name) }
            #[cfg(target_arch = "wasm32")]
            {
                let _: &str = name;
                false
            }
        }
        #[must_use]
        pub fn native_schema_available(name: &str) -> bool {
            #[cfg(not(target_arch = "wasm32"))]
            { super::staging::native_owner(name).is_some() }
            #[cfg(target_arch = "wasm32")]
            {
                let _: &str = name;
                false
            }
        }
        pub fn validate_native_parameters<F>(
            name: &str,
            value: &Value,
            budget: &mut SchemaWorkBudget,
            mut expired: F,
        ) -> Result<(), NativeSchemaError>
        where F: FnMut() -> bool,
        {
            if expired() { return Err(NativeSchemaError::Deadline); }
            #[cfg(not(target_arch = "wasm32"))]
            {
                if INITIALIZED.get() != Some(&true) || cfg!(feature = "schema-artifact-staging") {
                    return Err(NativeSchemaError::Unavailable);
                }
                let owner = super::staging::native_owner(name).ok_or(NativeSchemaError::Unavailable)?;
                let stats = measure_schema_input(
                    value,
                    SchemaInputLimits { serialized_bytes: 0x0001_0000, nodes: 4_096, depth: 32, },
                ).map_err(|_error| NativeSchemaError::InvalidParameters)?;
                let work = stats.serialized_bytes.checked_mul(16)
                    .and_then(|bytes| {
                        let nodes = stats.nodes.checked_mul(128)?;
                        bytes.checked_add(nodes)
                    })
                    .and_then(|units| units.checked_add(1_024));
                let cost = work.map(|work_units| SchemaEvaluationCost {
                    work_units,
                    scratch_bytes: NATIVE_SCHEMA_SCRATCH_BYTES,
                }).ok_or(SchemaCostError::Overflow);
                let mut available = true;
                let valid = budget.evaluate(cost, &mut expired, || {
                    super::staging::validate_native(owner, value).unwrap_or_else(|| {
                        available = false;
                        false
                    })
                }).map_err(|error| match error {
                    SchemaEvaluationError::Deadline => NativeSchemaError::Deadline,
                    SchemaEvaluationError::CostOverflow
                    | SchemaEvaluationError::ZeroWork
                    | SchemaEvaluationError::SingleWork
                    | SchemaEvaluationError::Scratch
                    | SchemaEvaluationError::AggregateWork => NativeSchemaError::Resource,
                })?;
                if expired() { return Err(NativeSchemaError::Deadline); }
                if !available { return Err(NativeSchemaError::Unavailable); }
                if valid { Ok(()) } else { Err(NativeSchemaError::InvalidParameters) }
            }
            #[cfg(target_arch = "wasm32")]
            {
                let _: (&str, &Value, &mut SchemaWorkBudget) = (name, value, budget);
                Err(NativeSchemaError::Unavailable)
            }
        }
    }
}

fn budget_recipe() -> syn::File {
    syn::parse_quote! {
        use std::mem::needs_drop;
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct SchemaWorkLimits {
            pub single_evaluation_work_units: u64,
            pub auction_work_units: u64,
            pub evaluation_scratch_bytes: u64,
        }
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct SchemaEvaluationCost {
            pub work_units: u64,
            pub scratch_bytes: u64,
        }
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum SchemaCostError { Overflow, }
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum SchemaEvaluationError {
            CostOverflow,
            ZeroWork,
            SingleWork,
            Scratch,
            AggregateWork,
            Deadline,
        }
        #[derive(Debug)]
        pub struct SchemaWorkBudget {
            limits: SchemaWorkLimits,
            remaining: u64,
        }
        const _: () = {
            let requires_drop = needs_drop::<SchemaWorkBudget>();
            assert!(!requires_drop, "schema work budget must not require drop");
        };
        impl SchemaWorkBudget {
            #[must_use]
            pub const fn new(limits: SchemaWorkLimits) -> Self {
                Self { limits, remaining: limits.auction_work_units, }
            }
            #[must_use]
            pub const fn remaining(&self) -> u64 { self.remaining }
            pub fn evaluate<C: FnOnce() -> bool, V: FnOnce() -> bool>(
                &mut self,
                projected_cost: Result<SchemaEvaluationCost, SchemaCostError>,
                is_expired: C,
                validate: V,
            ) -> Result<bool, SchemaEvaluationError> {
                if is_expired() { return Err(SchemaEvaluationError::Deadline); }
                let cost = projected_cost
                    .map_err(|SchemaCostError::Overflow| SchemaEvaluationError::CostOverflow)?;
                if cost.work_units == 0 { return Err(SchemaEvaluationError::ZeroWork); }
                if cost.work_units > self.limits.single_evaluation_work_units {
                    return Err(SchemaEvaluationError::SingleWork);
                }
                if cost.scratch_bytes > self.limits.evaluation_scratch_bytes {
                    return Err(SchemaEvaluationError::Scratch);
                }
                let remaining = self.remaining.checked_sub(cost.work_units)
                    .ok_or(SchemaEvaluationError::AggregateWork)?;
                self.remaining = remaining;
                Ok(validate())
            }
        }
    }
}

fn input_type_recipe() -> syn::File {
    syn::parse_quote! {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct SchemaInputLimits {
            pub serialized_bytes: u64,
            pub nodes: u64,
            pub depth: u32,
        }
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct SchemaInputStats {
            pub serialized_bytes: u64,
            pub nodes: u64,
            pub max_depth: u32,
        }
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum SchemaInputError {
            Bytes,
            Nodes,
            Depth,
            Representation,
            InvalidDepthLimit,
        }
    }
}

fn input_recipe() -> syn::File {
    let mut profile: syn::File = syn::parse_quote! {
        use auctioneer_runtime::serialized_json_bytes;
        use serde_json::Value;
        pub const MAX_SCHEMA_INPUT_DEPTH: u32 = 32;
        pub fn measure_schema_input(
            value: &Value,
            limits: SchemaInputLimits,
        ) -> Result<SchemaInputStats, SchemaInputError> {
            if limits.depth > MAX_SCHEMA_INPUT_DEPTH {
                return Err(SchemaInputError::InvalidDepthLimit);
            }
            let mut measurement = InputMeasurement {
                limits,
                stats: SchemaInputStats { serialized_bytes: 0, nodes: 0, max_depth: 0, },
            };
            measurement.visit(value, 0)?;
            Ok(measurement.stats)
        }
        struct InputMeasurement { limits: SchemaInputLimits, stats: SchemaInputStats, }
        impl InputMeasurement {
            fn charge_bytes(&mut self, bytes: u64) -> Result<(), SchemaInputError> {
                let next = self.stats.serialized_bytes.checked_add(bytes).ok_or(SchemaInputError::Bytes)?;
                if next > self.limits.serialized_bytes { return Err(SchemaInputError::Bytes); }
                self.stats.serialized_bytes = next;
                Ok(())
            }
            fn charge_node(&mut self) -> Result<(), SchemaInputError> {
                let next = self.stats.nodes.checked_add(1).ok_or(SchemaInputError::Nodes)?;
                if next > self.limits.nodes { return Err(SchemaInputError::Nodes); }
                self.stats.nodes = next;
                Ok(())
            }
            fn check_string_len(&self, raw_len: usize) -> Result<(), SchemaInputError> {
                let minimum = u64::try_from(raw_len).ok()
                    .and_then(|length| length.checked_add(2)).ok_or(SchemaInputError::Bytes)?;
                let remaining = self.limits.serialized_bytes.checked_sub(self.stats.serialized_bytes)
                    .ok_or(SchemaInputError::Bytes)?;
                if minimum > remaining { return Err(SchemaInputError::Bytes); }
                Ok(())
            }
            fn charge_string(&mut self, text: &str) -> Result<(), SchemaInputError> {
                self.check_string_len(text.len())?;
                let bytes = serialized_json_bytes(text)
                    .map_err(|_serialization| SchemaInputError::Representation)?;
                self.charge_bytes(bytes)
            }
            fn enter_container(&mut self, parent_depth: u32) -> Result<u32, SchemaInputError> {
                let depth = parent_depth.checked_add(1).ok_or(SchemaInputError::Depth)?;
                if depth > self.limits.depth { return Err(SchemaInputError::Depth); }
                self.stats.max_depth = self.stats.max_depth.max(depth);
                self.charge_bytes(2)?;
                Ok(depth)
            }
            fn visit(&mut self, value: &Value, parent_depth: u32) -> Result<(), SchemaInputError> {
                self.charge_node()?;
                match value {
                    Value::Array(items) => {
                        let depth = self.enter_container(parent_depth)?;
                        let mut first = true;
                        for item in items {
                            if !first { self.charge_bytes(1)?; }
                            first = false;
                            self.visit(item, depth)?;
                        }
                        Ok(())
                    }
                    Value::Object(properties) => {
                        let depth = self.enter_container(parent_depth)?;
                        let mut first = true;
                        for (key, item) in properties {
                            if !first { self.charge_bytes(1)?; }
                            first = false;
                            self.charge_node()?;
                            self.charge_string(key)?;
                            self.charge_bytes(1)?;
                            self.visit(item, depth)?;
                        }
                        Ok(())
                    }
                    Value::String(text) => self.charge_string(text),
                    Value::Null | Value::Bool(_) | Value::Number(_) => {
                        let bytes = serialized_json_bytes(value)
                            .map_err(|_serialization| SchemaInputError::Representation)?;
                        self.charge_bytes(bytes)
                    }
                }
            }
        }
    };
    profile.items.extend(input_type_recipe().items);
    profile
}

fn json_size_recipe() -> syn::File {
    syn::parse_quote! {
        use serde::Serialize;
        use std::io::{self, Write};
        #[derive(Default)]
        struct Counter(u64);
        #[expect(
            clippy::missing_trait_methods,
            reason = "provided Write methods delegate to write; vectored capability methods are unstable"
        )]
        impl Write for Counter {
            fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
                self.0 = u64::try_from(buf.len()).ok()
                    .and_then(|len| self.0.checked_add(len))
                    .ok_or_else(|| io::Error::other("JSON size overflow"))?;
                Ok(buf.len())
            }
            fn flush(&mut self) -> io::Result<()> { Ok(()) }
        }
        pub fn serialized_json_bytes<T: Serialize + ?Sized>(value: &T) -> Result<u64, serde_json::Error> {
            let mut counter = Counter::default();
            serde_json::to_writer(&mut counter, value)?;
            Ok(counter.0)
        }
    }
}

fn json_field_recipe() -> syn::File {
    syn::parse_quote! {
        #[derive(Clone, Debug, Default, PartialEq, Eq)]
        pub enum JsonField<T> {
            #[default]
            Missing,
            Null,
            Value(T),
        }
        impl<T> JsonField<T> {
            #[must_use]
            pub fn is_missing(&self) -> bool {
                matches!(self, Self::Missing)
            }
            #[must_use]
            pub fn as_ref(&self) -> Option<&T> {
                match self {
                    Self::Value(value) => Some(value),
                    Self::Missing | Self::Null => None,
                }
            }
            pub fn as_mut(&mut self) -> Option<&mut T> {
                match self {
                    Self::Value(value) => Some(value),
                    Self::Missing | Self::Null => None,
                }
            }
        }
    }
}

fn exchange_recipe() -> syn::File {
    let resource: syn::Arm = syn::parse_quote!(
        NativeSchemaError::Resource => (5, "bidder schema resource allowance exhausted"),
    );
    syn::parse_quote! {
        use super::{AuctionContext, ErrorEntry, MakeRequestsOutput, PerBidderRequest, TmaxResolution};
        use auctioneer_provider::schema::{
            NATIVE_SCHEMA_SCRATCH_BYTES, NativeSchemaError, native_schema_available,
            native_schema_required, validate_native_parameters,
        };
        use auctioneer_openrtb::types::bid_request::BidRequest;
        use serde_json::Value;
        fn error(reason: NativeSchemaError) -> ErrorEntry {
            let (code, message) = match reason {
                NativeSchemaError::InvalidParameters => (2, "invalid bidder parameters"),
                NativeSchemaError::Unavailable => (5, "bidder schema unavailable"),
                #resource
                NativeSchemaError::Deadline => (5, "bidder schema deadline expired"),
            };
            ErrorEntry { code, message: message.into(), }
        }
        pub(super) fn admit(
            ctx: &AuctionContext<'_>,
            pbr: &mut PerBidderRequest,
            tmax: &TmaxResolution,
            out: &mut MakeRequestsOutput,
        ) -> bool {
            let mandatory = native_schema_required(pbr.base.as_str());
            let funded_legacy = ctx.schema_scratch_bytes >= NATIVE_SCHEMA_SCRATCH_BYTES
                && native_schema_available(pbr.base.as_str());
            if !mandatory && !funded_legacy { return true; }
            let errors = out.bidder_pre_errors.entry(pbr.bidder.clone()).or_default();
            if ctx.schema_scratch_bytes < NATIVE_SCHEMA_SCRATCH_BYTES
                || ctx.projection_reservation.is_none()
            {
                errors.push(error(NativeSchemaError::Unavailable));
                return false;
            }
            retain_valid(&mut pbr.request, errors, |value| {
                validate_native_parameters(pbr.base.as_str(), value, &mut out.schema_work, || {
                    ctx.clock.now_monotonic() >= tmax.deadline.deadline_at
                })
            });
            !pbr.request.imp.is_empty()
        }
        fn retain_valid<F>(request: &mut BidRequest, errors: &mut Vec<ErrorEntry>, mut validate: F)
        where F: FnMut(&Value) -> Result<(), NativeSchemaError>,
        {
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
        }
    }
}
