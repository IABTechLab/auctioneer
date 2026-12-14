//! Caller-schedule correspondence only, not a source-completion capability.
//!
//! Fixed AST recipes justify the parent's invocation/input-walk events. Frozen
//! bytes bind the remaining opaque context identities, not their runtime costs.
//! Callee/iterator/serializer/allocation/drop work remains unproved here. The
//! parent's allocation-success premise excludes fatal OOM diagnostics only;
//! ordinary returned errors, partial construction and unwind are not excluded.

use super::{ContextBinding, ContextSources, Refusal, SourceRole};
use crate::schema_validation::operations::source_syntax::{
    literal_doc, literal_root_doc, parse_file, tokens, without_docs,
};
use auctioneer_bidder::schema::SchemaInputLimits;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt::{self, Debug};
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
}

impl Debug for CoordinatorSources {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CoordinatorSources")
            .field("selected_items", &self.definitions.len())
            .finish()
    }
}

pub(in crate::schema_validation) struct NativePolicySource<'a> {
    pub function: &'a syn::ItemFn,
    pub expression: &'a syn::Expr,
}

impl CoordinatorSources {
    pub(super) fn retain(definitions: Vec<(SourceRole, syn::Item)>) -> Self {
        Self { definitions }
    }

    pub(in crate::schema_validation) fn definitions(&self) -> &[(SourceRole, syn::Item)] {
        &self.definitions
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

// Conditional semantic DATA only. Actual callers still need check_sources'
// complete identity join; this kernel cannot construct an AttemptContext.
pub(super) struct MatchedDefinitions {
    pub limits: SchemaInputLimits,
    pub definitions: Vec<(SourceRole, syn::Item)>,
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
        if role == SourceRole::Native {
            let selected = require_recipe(&parsed, native_initialization_recipe(), role)?
                .into_iter()
                .map(|item| (role, item))
                .collect::<Vec<_>>();
            forwarding = original_definition_calls(&selected)?;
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
        use auctioneer_bidder::schema::{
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
