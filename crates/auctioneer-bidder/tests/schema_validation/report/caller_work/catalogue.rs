//! Catalogue coordination per scope and source-bound per-attempt owner lookup.
//! Original C/I selector bodies remain DATA. Literal `matches!` own events use
//! the direct source rule, never an inferred compiler expansion.

use super::super::{CatalogueStorageSource, CoordinatorSourceWork};
use super::source::{self, CallBinding, CallerWorkParts, Count, DelegatedOwner, PopulationAxis};
use crate::schema_validation::{
    operations::{
        WorkLedger,
        premises::{CurrentPremiseObservation, Shell, Transfer},
        source_syntax::{Ast, OriginalCall, original_calls, tokens},
    },
    work::{
        self,
        partition::StringHelper,
        source_events::{self, Plan, Population, Profiles},
    },
};
use std::collections::{BTreeMap, BTreeSet};
use std::ptr;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation::report) enum Refusal {
    Source,
    SourceCheck {
        function: String,
        check: &'static str,
    },
    OwnSource(source_events::Refusal),
    Stage {
        stage: &'static str,
        source: Box<Self>,
    },
    Overlap,
    Layout(Layout),
    Numeric,
    Overflow,
}

fn source_check(function: &str, check: &'static str) -> Refusal {
    Refusal::SourceCheck {
        function: function.to_owned(),
        check,
    }
}

fn at_stage(stage: &'static str, source: Refusal) -> Refusal {
    Refusal::Stage {
        stage,
        source: Box::new(source),
    }
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::schema_validation::report) struct Layout {
    pub function: String,
    pub port: &'static str,
    pub rust_type: &'static str,
    pub handoffs: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Body {
    identity: String,
    original: Ast<syn::ItemFn>,
    own: Plan,
    calls: Vec<OriginalCall>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation::report) struct CatalogueSourceWork {
    source: CatalogueStorageSource,
    bodies: Vec<Body>,
    callers: Vec<OriginalCall>,
    literals: Vec<StringHelper>,
    layouts: Vec<Layout>,
}

// The caller's one BorrowedView kernel owns accessor return -> caller
// argument -> Native parameter. Only these two aliases leave catalogue T.
pub(in crate::schema_validation::report) struct ScopeReceipt<'a> {
    caller: &'a CallerWorkParts,
    catalogue: &'a CatalogueSourceWork,
    inputs: [&'a Layout; 2],
}

impl ScopeReceipt<'_> {
    pub(in crate::schema_validation::report) fn covers_input(&self, request: &Layout) -> bool {
        self.inputs.iter().any(|input| ptr::eq(*input, request))
    }

    pub(in crate::schema_validation::report) fn matches(
        &self,
        caller: &CallerWorkParts,
        catalogue: &CatalogueSourceWork,
    ) -> bool {
        ptr::eq(self.caller, caller) && ptr::eq(self.catalogue, catalogue)
    }
}

fn scope_binding(caller: &CallerWorkParts, ordinal: usize) -> Result<&CallBinding, Refusal> {
    let mut selected = caller.bindings.iter().filter(|binding| {
        binding.source == caller.admission.source && binding.call.ordinal == ordinal
    });
    let binding = selected.next().ok_or(Refusal::Source)?;
    if selected.next().is_some()
        || caller.admission.calls.get(ordinal) != Some(&binding.call)
        || binding.call.function != caller.admission.source.function_identity()
        || binding.event.function != binding.call.function
    {
        return Err(Refusal::Source);
    }
    Ok(binding)
}

fn scope_delegate(
    caller: &CallerWorkParts,
    binding: &CallBinding,
    owner: &DelegatedOwner,
) -> Result<(), Refusal> {
    let mut rows = caller.delegates.iter().filter(|row| {
        &row.owner == owner
            && row.source.function == binding.call.function
            && row.source.ordinal == binding.call.ordinal
    });
    let row = rows.next().ok_or(Refusal::Source)?;
    if rows.next().is_some() || row.source != binding.call || row.population != binding.population {
        return Err(Refusal::Source);
    }
    Ok(())
}

fn scope_view<'a>(
    caller: &'a CallerWorkParts,
    view_ordinal: usize,
    parent_ordinal: usize,
    owner: &DelegatedOwner,
    population: PopulationAxis,
) -> Result<&'a CallBinding, Refusal> {
    let view = scope_binding(caller, view_ordinal)?;
    let parent = scope_binding(caller, parent_ordinal)?;
    scope_delegate(caller, view, &DelegatedOwner::NameView)?;
    scope_delegate(caller, parent, owner)?;
    let receiver: syn::Type = syn::parse_quote!(&BidderName);
    let result: syn::Type = syn::parse_quote!(&str);
    let expected = Count::PopulationAxis(population);
    if view.call.callee != "as_str"
        || view.call.receiver.as_deref() != Some("pbr . base")
        || !view.call.arguments.is_empty()
        || view.types.receiver.as_ref().map(tokens) != Some(tokens(&receiver))
        || !view.types.arguments.is_empty()
        || tokens(&view.types.result) != tokens(&result)
        || view.population != expected
        || parent.population != expected
        || parent.call.receiver.is_some()
        || parent.types.receiver.is_some()
        || parent.call.arguments.first() != Some(&view.call.expression)
        || parent.types.arguments.first() != Some(&view.types.result)
    {
        return Err(Refusal::Source);
    }
    Ok(parent)
}

fn scope_view_kernel(caller: &CallerWorkParts) -> Result<(), Refusal> {
    if caller.admission.source.context_source() != Some((work::SourceRole::ExchangeSchema, "admit"))
        || caller
            .delegates
            .iter()
            .filter(|row| row.owner == DelegatedOwner::NameView)
            .count()
            != 3
    {
        return Err(Refusal::Source);
    }
    let expected_calls = Count::Add(vec![
        Count::PopulationAxis(PopulationAxis::Scopes),
        Count::PopulationAxis(PopulationAxis::Scopes),
        Count::PopulationAxis(PopulationAxis::Native),
    ]);
    let mut kernels = caller.kernels.iter().filter_map(|application| {
        if let source::Kernel::BorrowedView {
            calls: kernel_calls,
            ..
        } = &application.kernel
        {
            Some((application, kernel_calls))
        } else {
            None
        }
    });
    let (kernel, population) = kernels.next().ok_or(Refusal::Source)?;
    if kernels.next().is_some()
        || *population != expected_calls
        || !kernel.sources.is_empty()
        || !matches!(kernel.body.as_ref(), Some((anchor, body))
            if *anchor == caller.admission.accessor_source
                && *body == caller.admission.accessor_body)
    {
        return Err(Refusal::Source);
    }
    let [
        source::ImplicitBoundary::BoxStrBorrow {
            source: accessor_source,
            signature,
            receiver,
            result,
            ..
        },
    ] = caller.implicit_boundaries.as_slice()
    else {
        return Err(Refusal::Source);
    };
    let expected_receiver: syn::Type = syn::parse_quote!(&Box<str>);
    let expected_result: syn::Type = syn::parse_quote!(&str);
    let expected_body: syn::Block = syn::parse_quote!({ &self.0 });
    if *accessor_source != caller.admission.accessor_source
        || caller.key_declaration != caller.admission.key
        || *signature != caller.admission.accessor_signature
        || tokens(receiver) != tokens(&expected_receiver)
        || tokens(result) != tokens(&expected_result)
        || tokens(&caller.admission.accessor_body) != tokens(&expected_body)
    {
        return Err(Refusal::Source);
    }
    Ok(())
}

fn scope_parameter(function: &syn::ItemFn) -> Result<(), Refusal> {
    let signature = &function.sig;
    let Some(syn::FnArg::Typed(parameter)) = signature.inputs.first() else {
        return Err(Refusal::Source);
    };
    let expected: syn::Type = syn::parse_quote!(&str);
    let returned: syn::ReturnType = syn::parse_quote!(-> bool);
    if signature.inputs.len() != 1
        || !signature.generics.params.is_empty()
        || signature.generics.where_clause.is_some()
        || signature.asyncness.is_some()
        || signature.constness.is_some()
        || !matches!(signature.safety, syn::Safety::Default)
        || signature.abi.is_some()
        || signature.variadic.is_some()
        || tokens(parameter.ty.as_ref()) != tokens(&expected)
        || tokens(&signature.output) != tokens(&returned)
        || !matches!(parameter.pat.as_ref(), syn::Pat::Ident(name)
            if name.ident == "name" && name.by_ref.is_none()
                && name.mutability.is_none() && name.subpat.is_none())
    {
        return Err(Refusal::Source);
    }
    Ok(())
}

fn selected<'a>(
    source: &'a work::CoordinatorSources,
    name: &str,
) -> Result<&'a syn::ItemFn, Refusal> {
    let mut found = source.definitions().iter().filter_map(|(role, item)| {
        if *role == work::SourceRole::Native
            && let syn::Item::Fn(function) = item
            && function.sig.ident == name
        {
            Some(function)
        } else {
            None
        }
    });
    let function = found.next().ok_or(Refusal::Source)?;
    if found.next().is_some() {
        return Err(Refusal::Source);
    }
    Ok(function)
}

fn body(
    identity: &str,
    function: &syn::ItemFn,
    census: &[OriginalCall],
    public: bool,
) -> Result<Body, Refusal> {
    let original_identity = if public {
        identity.to_owned()
    } else {
        function.sig.ident.to_string()
    };
    if original_calls(&original_identity, &function.block) != census {
        return Err(source_check(identity, "original call census"));
    }
    let mut profiles = Profiles::default();
    if public {
        // The checked Native recipe fixes both cfg blocks. Summing both
        // source regions is conservative for either compiled branch.
        for statement in &function.block.stmts {
            if !matches!(statement, syn::Stmt::Expr(syn::Expr::Block(_), None)) {
                return Err(source_check(identity, "public cfg blocks"));
            }
            profiles.selected_blocks.insert(tokens(statement));
        }
    }
    if !public
        && let [syn::Stmt::Expr(syn::Expr::Match(choice), None)] = function.block.stmts.as_slice()
    {
        profiles.literal_matches.insert(tokens(choice));
    }
    let own = source_events::inspect(identity, function.block.stmts.iter().enumerate(), &profiles)
        .map_err(Refusal::OwnSource)?;
    if own.regions.len() != 1
        || own
            .regions
            .iter()
            .any(|region| !matches!(&region.population, Population::Function(_)))
    {
        return Err(source_check(identity, "single function region"));
    }
    Ok(Body {
        identity: identity.to_owned(),
        original: function.clone().into(),
        own,
        calls: census.to_vec(),
    })
}

fn layout(function: &str, port: &'static str, rust_type: &'static str, handoffs: u64) -> Layout {
    Layout {
        function: function.to_owned(),
        port,
        rust_type,
        handoffs,
    }
}

fn disjoint(coordinator: &CoordinatorSourceWork) -> Result<(), Refusal> {
    let owns_wrapper = |name: &str| {
        matches!(
            name,
            "Native::native_schema_required" | "Native::native_schema_available"
        )
    };
    let own = coordinator
        .source
        .own
        .as_ref()
        .map_err(|error| Refusal::OwnSource(error.clone()))?;
    let refined = coordinator
        .source
        .native_closures
        .as_ref()
        .ok_or(Refusal::Source)?;
    if own
        .plan
        .regions
        .iter()
        .chain(&refined.own.plan.regions)
        .any(|region| match &region.population {
            Population::Function(name) => owns_wrapper(name),
            Population::Callback(site)
            | Population::LoopBody(site)
            | Population::LoopTest(site) => owns_wrapper(&site.function),
        })
        || coordinator
            .source
            .effects
            .iter()
            .any(|effect| owns_wrapper(&effect.owner.function))
        || coordinator
            .source
            .transfers
            .iter()
            .any(|transfer| owns_wrapper(&transfer.function))
    {
        return Err(Refusal::Overlap);
    }
    Ok(())
}

pub(in crate::schema_validation::report) fn derive(
    source: &CatalogueStorageSource,
    sources: &work::CoordinatorSources,
    calls: &work::SourceCallCensus,
    coordinator: &CoordinatorSourceWork,
    caller: &CallerWorkParts,
) -> Result<CatalogueSourceWork, Refusal> {
    disjoint(coordinator).map_err(|error| at_stage("coordinator disjointness", error))?;
    // Reuse the exact existing source/type matcher, including at zero. Its
    // zero here is a checking population, not this projection's scope bound.
    work::native_budget_profiles(sources, calls, 0)
        .map_err(|_error| source_check("Native/Budget", "source profile"))?;
    let mut bodies = Vec::new();
    let mut callers = Vec::new();
    let mut layouts = Vec::new();
    append_public(
        sources,
        calls,
        caller,
        &mut callers,
        &mut bodies,
        &mut layouts,
    )
    .map_err(|error| at_stage("public wrappers", error))?;
    append_catalogue(source, calls, &mut bodies, &mut layouts)
        .map_err(|error| at_stage("catalogue forwarders/selectors", error))?;
    let literals = source
        .selection
        .public_owners
        .keys()
        .chain(&source.selection.required_names)
        .map(|name| {
            u64::try_from(name.len())
                .map(|bytes| StringHelper::LiteralComparison { bytes })
                .map_err(|_error| Refusal::Overflow)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let identities = bodies
        .iter()
        .map(|row| &row.identity)
        .collect::<BTreeSet<_>>();
    if identities.len() != 6 {
        return Err(source_check("catalogue", "six distinct body identities"));
    }
    Ok(CatalogueSourceWork {
        source: source.clone(),
        bodies,
        callers,
        literals,
        layouts,
    })
}

fn append_public(
    sources: &work::CoordinatorSources,
    calls: &work::SourceCallCensus,
    caller: &CallerWorkParts,
    callers: &mut Vec<OriginalCall>,
    bodies: &mut Vec<Body>,
    layouts: &mut Vec<Layout>,
) -> Result<(), Refusal> {
    for (owner, name) in [
        (DelegatedOwner::CatalogueRequired, "native_schema_required"),
        (
            DelegatedOwner::CatalogueAvailable,
            "native_schema_available",
        ),
    ] {
        let mut delegates = caller.delegates.iter().filter(|row| row.owner == owner);
        let actual = delegates
            .next()
            .ok_or_else(|| source_check(name, "delegate present"))?;
        if delegates.next().is_some()
            || actual.source.callee != name
            || actual.population != Count::PopulationAxis(PopulationAxis::Scopes)
        {
            return Err(source_check(name, "unique scope-weighted delegate"));
        }
        callers.push(actual.source.clone());
        let identity = format!("Native::{name}");
        bodies.push(body(
            &identity,
            selected(sources, name).map_err(|error| at_stage("public source selection", error))?,
            calls
                .coordinator
                .get(&identity)
                .ok_or_else(|| source_check(&identity, "coordinator census present"))?,
            true,
        )?);
        layouts.push(layout(&identity, "input", "&str", 1));
        if owner == DelegatedOwner::CatalogueRequired {
            layouts.push(layout(&identity, "return", "bool", 1));
        } else {
            layouts.push(layout(
                &identity,
                "is_some receiver",
                "&Option<&'static str>",
                4,
            ));
            layouts.push(layout(&identity, "is_some result / return", "bool", 4));
        }
    }
    Ok(())
}

fn append_catalogue(
    source: &CatalogueStorageSource,
    calls: &work::SourceCallCensus,
    bodies: &mut Vec<Body>,
    layouts: &mut Vec<Layout>,
) -> Result<(), Refusal> {
    append_forwarders(source, calls, bodies, layouts)
        .map_err(|error| at_stage("forwarders", error))?;
    append_selectors(source, calls, bodies, layouts).map_err(|error| at_stage("selectors", error))
}

fn append_forwarders(
    source: &CatalogueStorageSource,
    calls: &work::SourceCallCensus,
    bodies: &mut Vec<Body>,
    layouts: &mut Vec<Layout>,
) -> Result<(), Refusal> {
    for function in &source.forwarding.functions {
        let name = function.sig.ident.to_string();
        let census = calls
            .formats
            .get(&name)
            .ok_or_else(|| source_check(&name, "forwarder census present"))?;
        if source
            .forwarding
            .calls
            .iter()
            .filter(|row| row.function == name)
            .count()
            != 1
        {
            return Err(source_check(&name, "one forwarding call"));
        }
        bodies.push(body(&format!("staging::{name}"), function, census, false)?);
        layouts.push(layout(&format!("staging::{name}"), "input", "&str", 1));
        layouts.push(layout(
            &format!("staging::{name}"),
            "return",
            if name == "native_owner" {
                "Option<&'static str>"
            } else {
                "bool"
            },
            1,
        ));
    }
    Ok(())
}

fn append_selectors(
    source: &CatalogueStorageSource,
    calls: &work::SourceCallCensus,
    bodies: &mut Vec<Body>,
    layouts: &mut Vec<Layout>,
) -> Result<(), Refusal> {
    for function in &source.generated {
        let source_function: &syn::ItemFn = function;
        let name = function.sig.ident.to_string();
        let census = calls
            .dispatch
            .get(&name)
            .ok_or_else(|| source_check(&name, "selector census present"))?;
        if name != "native_owner" && name != "native_required" {
            return Err(source_check(&name, "known selector"));
        }
        let is_macro = matches!(function.block.stmts.as_slice(),
            [syn::Stmt::Expr(syn::Expr::Macro(value), None)]
            if value.attrs.is_empty() && value.mac.path.is_ident("matches")
                && matches!(value.mac.delimiter, syn::MacroDelimiter::Paren(_)));
        let row = if is_macro && name == "native_required" {
            if !census.is_empty() {
                return Err(source_check(&name, "literal macro has no calls"));
            }
            let identity = format!("generated::{name}");
            let own = source_events::inspect_literal_required(
                &identity,
                function,
                &source.selection.required_names,
            )
            .map_err(Refusal::OwnSource)?;
            Body {
                identity,
                original: source_function.clone().into(),
                own,
                calls: census.clone(),
            }
        } else {
            body(&format!("generated::{name}"), function, census, false)?
        };
        bodies.push(row);
        layouts.push(layout(&format!("generated::{name}"), "input", "&str", 1));
        layouts.push(layout(
            &format!("generated::{name}"),
            "return",
            if name == "native_owner" {
                "Option<&'static str>"
            } else {
                "bool"
            },
            if name == "native_owner" { 4 } else { 1 },
        ));
    }
    Ok(())
}

fn zero(numeric: &CurrentPremiseObservation) -> Result<WorkLedger, Refusal> {
    numeric
        .caller()
        .shell(Shell::Primitive, 0, &[])
        .map_err(|_error| Refusal::Numeric)
}

fn repeat(
    numeric: &CurrentPremiseObservation,
    mut row: WorkLedger,
    mut scopes: u64,
) -> Result<WorkLedger, Refusal> {
    let mut total = zero(numeric)?;
    while scopes != 0 {
        if scopes & 1 != 0 {
            total = total
                .with_disjoint_helper_work(&row)
                .ok_or(Refusal::Overflow)?;
        }
        scopes >>= 1_u32;
        if scopes != 0 {
            row = row
                .clone()
                .with_disjoint_helper_work(&row)
                .ok_or(Refusal::Overflow)?;
        }
    }
    Ok(total)
}

// Per-attempt Native -> staging -> generated owner lookup only. Native
// wrapper inputs and its consuming adapter retain their existing owners.
pub(in crate::schema_validation::report) struct NativeOwnerLookup<'a> {
    owner: &'a CatalogueSourceWork,
    census: &'a work::SourceCallCensus,
    entry: OriginalCall,
    bodies: [&'a Body; 2],
    layouts: [&'a Layout; 4],
    literals: Vec<StringHelper>,
    constructors: u64,
}

impl CatalogueSourceWork {
    // Join only calls whose retained Native body and own-call event are priced here.
    pub(in crate::schema_validation::report) fn consumes_native_call(
        &self,
        call: &OriginalCall,
    ) -> bool {
        if !matches!(
            call.function.as_str(),
            "Native::native_schema_required" | "Native::native_schema_available"
        ) {
            return false;
        }
        let mut bodies = self
            .bodies
            .iter()
            .filter(|row| row.identity == call.function);
        let Some(row) = bodies.next() else {
            return false;
        };
        if bodies.next().is_some() || row.calls.get(call.ordinal) != Some(call) {
            return false;
        }
        let Ok(checked) = body(&row.identity, &row.original, &row.calls, true) else {
            return false;
        };
        if checked != *row {
            return false;
        }
        let mut events = row.own.events.iter().filter(|event| {
            event.rule == source_events::Rule::Call
                && event.site.function == row.identity
                && event.expression == call.expression
                && matches!(&event.population, Population::Function(owner) if owner == &row.identity)
        });
        let Some(event) = events.next() else {
            return false;
        };
        events.next().is_none()
            && row
                .own
                .opaque_entries
                .iter()
                .filter(|site| **site == event.site)
                .count()
                == 1
    }

    pub(in crate::schema_validation::report) fn scope_receipt<'a>(
        &'a self,
        caller: &'a CallerWorkParts,
    ) -> Result<ScopeReceipt<'a>, Refusal> {
        scope_view_kernel(caller)?;
        if self.callers.len() != 2 {
            return Err(Refusal::Source);
        }
        let required = self.scope_input(
            caller,
            1,
            0,
            &DelegatedOwner::CatalogueRequired,
            "native_schema_required",
        )?;
        let available = self.scope_input(
            caller,
            3,
            2,
            &DelegatedOwner::CatalogueAvailable,
            "native_schema_available",
        )?;
        let native = scope_view(
            caller,
            12,
            11,
            &DelegatedOwner::NativeValidation,
            PopulationAxis::Native,
        )?;
        if native.call.callee != "validate_native_parameters" {
            return Err(Refusal::Source);
        }
        for function in [
            "staging::native_owner",
            "staging::native_required",
            "generated::native_owner",
            "generated::native_required",
        ] {
            self.scope_port(function)?;
        }
        Ok(ScopeReceipt {
            caller,
            catalogue: self,
            inputs: [required, available],
        })
    }

    fn scope_input(
        &self,
        caller: &CallerWorkParts,
        view_ordinal: usize,
        parent_ordinal: usize,
        owner: &DelegatedOwner,
        function: &str,
    ) -> Result<&Layout, Refusal> {
        let parent = scope_view(
            caller,
            view_ordinal,
            parent_ordinal,
            owner,
            PopulationAxis::Scopes,
        )?;
        let result: syn::Type = syn::parse_quote!(bool);
        if parent.call.callee != function
            || parent.call.arguments.len() != 1
            || parent.types.arguments.len() != 1
            || tokens(&parent.types.result) != tokens(&result)
            || self
                .callers
                .iter()
                .filter(|call| **call == parent.call)
                .count()
                != 1
        {
            return Err(Refusal::Source);
        }
        let identity = format!("Native::{function}");
        let mut bodies = self.bodies.iter().filter(|body| body.identity == identity);
        let body = bodies.next().ok_or(Refusal::Source)?;
        if bodies.next().is_some() || body.original.sig.ident != function {
            return Err(Refusal::Source);
        }
        scope_parameter(&body.original)?;
        self.scope_port(&identity)
    }

    fn scope_port(&self, function: &str) -> Result<&Layout, Refusal> {
        let mut rows = self
            .layouts
            .iter()
            .filter(|request| request.function == function && request.port == "input");
        let request = rows.next().ok_or(Refusal::Source)?;
        if rows.next().is_some() || *request != layout(function, "input", "&str", 1) {
            return Err(Refusal::Source);
        }
        Ok(request)
    }

    pub(in crate::schema_validation::report) fn layouts(&self) -> &[Layout] {
        &self.layouts
    }

    pub(in crate::schema_validation::report) fn upper(
        &self,
        numeric: &CurrentPremiseObservation,
        scopes: u64,
        values: &impl Fn(&Layout) -> Option<u64>,
    ) -> Result<WorkLedger, Refusal> {
        self.upper_with_inputs(numeric, scopes, values, None)
    }

    pub(in crate::schema_validation::report) fn upper_joined(
        &self,
        numeric: &CurrentPremiseObservation,
        scopes: u64,
        values: &impl Fn(&Layout) -> Option<u64>,
        receipt: &ScopeReceipt<'_>,
    ) -> Result<WorkLedger, Refusal> {
        if !ptr::eq(receipt.catalogue, self) {
            return Err(Refusal::Overlap);
        }
        self.upper_with_inputs(numeric, scopes, values, Some(receipt))
    }

    fn upper_with_inputs(
        &self,
        numeric: &CurrentPremiseObservation,
        scopes: u64,
        values: &impl Fn(&Layout) -> Option<u64>,
        receipt: Option<&ScopeReceipt<'_>>,
    ) -> Result<WorkLedger, Refusal> {
        let mut transfers = Vec::new();
        for request in &self.layouts {
            // Even an alias and a zero population retain their layout obligation.
            let bytes = values(request).ok_or_else(|| Refusal::Layout(request.clone()))?;
            if bytes == 0 {
                return Err(Refusal::Layout(request.clone()));
            }
            if !receipt.is_some_and(|shared| shared.covers_input(request)) {
                transfers.push(Transfer {
                    stride: Some(bytes),
                    handoffs: request.handoffs,
                });
            }
        }
        let moved = numeric
            .caller()
            .representation_transfers(&transfers)
            .map_err(|_error| Refusal::Numeric)?;
        // Constructor/consuming Option protocols only; no H for own wrappers.
        let shells = numeric
            .coordinator_base_effects(0, scopes.checked_mul(2).ok_or(Refusal::Overflow)?)
            .map_err(|_error| Refusal::Numeric)?;
        let mut total = repeat(numeric, moved, scopes)?
            .with_disjoint_helper_work(&shells)
            .ok_or(Refusal::Overflow)?;
        for row in &self.bodies {
            let populations: BTreeMap<_, _> = row
                .own
                .regions
                .iter()
                .map(|region| (region.population.clone(), scopes))
                .collect();
            let effect = row
                .own
                .own_work(&populations)
                .map_err(|_error| Refusal::Source)?;
            total = total
                .with_disjoint_own_source_work(&effect)
                .ok_or(Refusal::Overflow)?;
        }
        let literal = numeric
            .r1_source_effects(&[(self.literals.as_slice(), scopes)])
            .map_err(|_error| Refusal::Numeric)?;
        total = total
            .with_disjoint_helper_work(&literal)
            .ok_or(Refusal::Overflow)?;
        Ok(total)
    }

    pub(in crate::schema_validation::report) fn native_owner_lookup<'a>(
        &'a self,
        entry: &OriginalCall,
        census: &'a work::SourceCallCensus,
    ) -> Result<NativeOwnerLookup<'a>, Refusal> {
        let mut actual = census
            .coordinator
            .get("Native::validate_native_parameters")
            .ok_or(Refusal::Source)?
            .iter()
            .filter(|call| call.callee == "super :: staging :: native_owner");
        if actual.next() != Some(entry)
            || actual.next().is_some()
            || entry.receiver.is_some()
            || entry.arguments.as_slice() != ["name"]
        {
            return Err(Refusal::Source);
        }
        let bodies = [
            self.lookup_body("staging::native_owner", census, true)?,
            self.lookup_body("generated::native_owner", census, false)?,
        ];
        let layouts = self.lookup_layouts()?;
        let literals = self
            .source
            .selection
            .public_owners
            .keys()
            .map(|name| {
                u64::try_from(name.len())
                    .map(|bytes| StringHelper::LiteralComparison { bytes })
                    .map_err(|_error| Refusal::Overflow)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let constructors = lookup_constructors(&bodies[1].original)?;
        Ok(NativeOwnerLookup {
            owner: self,
            census,
            entry: entry.clone(),
            bodies,
            layouts,
            literals,
            constructors,
        })
    }

    fn lookup_body(
        &self,
        identity: &str,
        census: &work::SourceCallCensus,
        staging: bool,
    ) -> Result<&Body, Refusal> {
        let mut rows = self.bodies.iter().filter(|body| body.identity == identity);
        let row = rows.next().ok_or(Refusal::Source)?;
        if rows.next().is_some() {
            return Err(Refusal::Source);
        }
        let functions = if staging {
            self.source.forwarding.functions.as_slice()
        } else {
            self.source.generated.as_slice()
        };
        let mut originals = functions
            .iter()
            .filter(|function| function.sig.ident == "native_owner");
        let original = originals.next().ok_or(Refusal::Source)?;
        if originals.next().is_some() {
            return Err(Refusal::Source);
        }
        let calls = if staging {
            &census.formats
        } else {
            &census.dispatch
        };
        let rebuilt = body(
            identity,
            original,
            calls.get("native_owner").ok_or(Refusal::Source)?,
            false,
        )?;
        if row != &rebuilt {
            return Err(Refusal::Source);
        }
        Ok(row)
    }

    fn lookup_layouts(&self) -> Result<[&Layout; 4], Refusal> {
        let selected = self
            .layouts
            .iter()
            .filter(|request| {
                matches!(
                    request.function.as_str(),
                    "staging::native_owner" | "generated::native_owner"
                )
            })
            .collect::<Vec<_>>();
        let expected = [
            layout("staging::native_owner", "input", "&str", 1),
            layout("staging::native_owner", "return", "Option<&'static str>", 1),
            layout("generated::native_owner", "input", "&str", 1),
            layout(
                "generated::native_owner",
                "return",
                "Option<&'static str>",
                4,
            ),
        ];
        if selected.len() != expected.len()
            || selected
                .iter()
                .zip(&expected)
                .any(|(actual, expected_port)| *actual != expected_port)
        {
            return Err(Refusal::Source);
        }
        selected.try_into().map_err(|_rows| Refusal::Source)
    }
}

// Sum all source alternatives, including the None fallback. This deliberately
// avoids a new numeric assumption about a selected branch: each actual match
// chooses at most one of these constructor alternatives.
fn lookup_constructors(function: &syn::ItemFn) -> Result<u64, Refusal> {
    let [syn::Stmt::Expr(syn::Expr::Match(choice), None)] = function.block.stmts.as_slice() else {
        return Err(Refusal::Source);
    };
    if choice.arms.is_empty() {
        return Err(Refusal::Source);
    }
    for arm in &choice.arms {
        if matches!(&arm.pat, syn::Pat::Guard(_)) || !arm.attrs.is_empty() {
            return Err(Refusal::Source);
        }
        let constructor = if let syn::Expr::Call(call) = arm.body.as_ref() {
            matches!(call.func.as_ref(),
                syn::Expr::Path(path) if path.qself.is_none() && path.path.is_ident("Some"))
                && call.args.len() == 1
                && matches!(call.args.first(), Some(syn::Expr::Lit(literal))
                    if matches!(&literal.lit, syn::Lit::Str(_)))
        } else if let syn::Expr::Path(path) = arm.body.as_ref() {
            path.qself.is_none() && path.path.is_ident("None")
        } else {
            false
        };
        if !constructor {
            return Err(Refusal::Source);
        }
    }
    u64::try_from(choice.arms.len()).map_err(|_error| Refusal::Overflow)
}

impl NativeOwnerLookup<'_> {
    pub(in crate::schema_validation::report) fn entry(&self) -> &OriginalCall {
        &self.entry
    }

    fn check(&self) -> Result<(), Refusal> {
        let fresh = self.owner.native_owner_lookup(&self.entry, self.census)?;
        if self.bodies != fresh.bodies
            || self.layouts != fresh.layouts
            || self.literals != fresh.literals
            || self.constructors != fresh.constructors
        {
            return Err(Refusal::Source);
        }
        Ok(())
    }

    pub(in crate::schema_validation::report) fn upper(
        &self,
        numeric: &CurrentPremiseObservation,
        entries: u64,
        values: &impl Fn(&Layout) -> Option<u64>,
    ) -> Result<WorkLedger, Refusal> {
        self.check()?;
        // Validate every original port before a zero entry population.
        let transfers = self
            .layouts
            .iter()
            .map(|request| {
                let bytes = values(request).ok_or_else(|| Refusal::Layout((*request).clone()))?;
                if bytes == 0 {
                    return Err(Refusal::Layout((*request).clone()));
                }
                Ok(Transfer {
                    stride: Some(bytes),
                    handoffs: request.handoffs,
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let moved = numeric
            .caller()
            .representation_transfers(&transfers)
            .map_err(|_error| Refusal::Numeric)?;
        let mut total = repeat(numeric, moved, entries)?;
        let shells = numeric
            .coordinator_base_effects(
                0,
                self.constructors
                    .checked_mul(entries)
                    .ok_or(Refusal::Overflow)?,
            )
            .map_err(|_error| Refusal::Numeric)?;
        total = total
            .with_disjoint_helper_work(&shells)
            .ok_or(Refusal::Overflow)?;
        for row in self.bodies {
            let populations = row
                .own
                .regions
                .iter()
                .map(|region| (region.population.clone(), entries))
                .collect();
            let effect = row
                .own
                .own_work(&populations)
                .map_err(|_error| Refusal::Source)?;
            total = total
                .with_disjoint_own_source_work(&effect)
                .ok_or(Refusal::Overflow)?;
        }
        let literal = numeric
            .r1_source_effects(&[(self.literals.as_slice(), entries)])
            .map_err(|_error| Refusal::Numeric)?;
        total
            .with_disjoint_helper_work(&literal)
            .ok_or(Refusal::Overflow)
    }
}

#[cfg(test)]
pub(super) fn assert_native_lookup(
    source: &CatalogueSourceWork,
    numeric: &CurrentPremiseObservation,
    census: &work::SourceCallCensus,
) {
    let entry = census.coordinator["Native::validate_native_parameters"]
        .iter()
        .find(|call| call.callee == "super :: staging :: native_owner")
        .unwrap();
    let mut lookup = source.native_owner_lookup(entry, census).unwrap();
    assert_eq!(lookup.entry(), entry);
    assert_eq!(
        lookup.bodies.map(|body| body.identity.as_str()),
        ["staging::native_owner", "generated::native_owner"]
    );
    assert_eq!(lookup.layouts.len(), 4);
    let missing = lookup.layouts[0].clone();
    assert_eq!(
        lookup.upper(numeric, 0, &|_| None),
        Err(Refusal::Layout(missing))
    );
    assert_eq!(lookup.upper(numeric, 0, &|_| Some(8)), zero(numeric));
    let first = lookup.upper(numeric, 1, &|_| Some(8)).unwrap();
    assert_eq!(
        lookup.upper(numeric, 2, &|_| Some(8)),
        Ok(first.clone().with_disjoint_helper_work(&first).unwrap())
    );
    assert_eq!(
        lookup.upper(numeric, u64::MAX, &|_| Some(8)),
        Err(Refusal::Overflow)
    );
    let saved = lookup.constructors;
    lookup.constructors = 0;
    assert_eq!(lookup.upper(numeric, 0, &|_| Some(8)), Err(Refusal::Source));
    lookup.constructors = saved;
    lookup.literals.clear();
    assert_eq!(lookup.upper(numeric, 0, &|_| Some(8)), Err(Refusal::Source));
    let mut aliased_ports = source.native_owner_lookup(entry, census).unwrap();
    aliased_ports.layouts[1] = aliased_ports.layouts[0];
    assert_eq!(
        aliased_ports.upper(numeric, 0, &|_| Some(8)),
        Err(Refusal::Source)
    );
    let mut wrong_body = source.native_owner_lookup(entry, census).unwrap();
    wrong_body.bodies[1] = wrong_body.bodies[0];
    assert_eq!(
        wrong_body.upper(numeric, 0, &|_| Some(8)),
        Err(Refusal::Source)
    );
    let mut changed_body = source
        .lookup_body("generated::native_owner", census, false)
        .unwrap()
        .clone();
    changed_body.own.events.first_mut().unwrap().units[0] = u64::MAX;
    let mut changed_own = source.native_owner_lookup(entry, census).unwrap();
    changed_own.bodies[1] = &changed_body;
    assert_eq!(
        changed_own.upper(numeric, 0, &|_| Some(8)),
        Err(Refusal::Source)
    );
    let mut changed = entry.clone();
    changed.arguments = vec!["other_name".to_owned()];
    assert!(matches!(
        source.native_owner_lookup(&changed, census),
        Err(Refusal::Source)
    ));
}

#[cfg(test)]
pub(super) fn assert_current(source: &CatalogueSourceWork, numeric: &CurrentPremiseObservation) {
    assert_eq!(source.bodies.len(), 6);
    assert_eq!(source.callers.len(), 2);
    assert_eq!(source.source.generated.len(), 2);
    for row in &source.bodies {
        let identity = if row.identity.starts_with("Native::") {
            row.identity.clone()
        } else {
            row.original.sig.ident.to_string()
        };
        assert_eq!(row.calls, original_calls(&identity, &row.original.block));
    }
    assert_eq!(source.layouts().len(), 13);
    let missing = source.layouts().first().unwrap().clone();
    assert_eq!(
        source.upper(numeric, 0, &|_| None),
        Err(Refusal::Layout(missing))
    );
    let empty = source.upper(numeric, 0, &|_| Some(8)).unwrap();
    assert_eq!(empty, zero(numeric).unwrap());
    let first = source.upper(numeric, 1, &|_| Some(8)).unwrap();
    let second = source.upper(numeric, 2, &|_| Some(8)).unwrap();
    assert_eq!(
        second,
        first.clone().with_disjoint_helper_work(&first).unwrap()
    );
    source_events::assert_literal_required_controls();
}

#[cfg(test)]
pub(in crate::schema_validation::report) fn assert_scope_controls(
    source: &CatalogueSourceWork,
    caller: &mut CallerWorkParts,
    numeric: &CurrentPremiseObservation,
) {
    assert_native_call_controls(source);
    assert_scope_upper(source, caller, numeric);
    let ordinal = caller
        .bindings
        .iter()
        .position(|binding| binding.source == caller.admission.source && binding.call.ordinal == 1)
        .unwrap();
    let original = caller.bindings[ordinal].clone();
    let mut foreign = original.clone();
    foreign.call.function.push_str("::foreign");
    let mut population = original.clone();
    population.population = Count::Literal(0);
    let mut returned = original.clone();
    let changed_result: syn::Type = syn::parse_quote!(&[u8]);
    returned.types.result = changed_result.into();
    let mut receiver = original.clone();
    let changed_receiver: syn::Type = syn::parse_quote!(&String);
    receiver.types.receiver = Some(changed_receiver.into());
    for changed in [foreign, population, returned, receiver] {
        assert_ne!(changed, original);
        caller.bindings[ordinal] = changed;
        assert_scope_refusal(source, caller, numeric);
        caller.bindings[ordinal] = original.clone();
        assert_eq!(source.scope_receipt(caller).map(|_| ()), Ok(()));
    }
    let native = caller
        .bindings
        .iter()
        .position(|binding| binding.source == caller.admission.source && binding.call.ordinal == 12)
        .unwrap();
    let original_population = caller.bindings[native].population.clone();
    caller.bindings[native].population = Count::PopulationAxis(PopulationAxis::Scopes);
    assert_scope_refusal(source, caller, numeric);
    caller.bindings[native].population = original_population;
    let mut changed_port = source.clone();
    let input = changed_port
        .layouts
        .iter_mut()
        .find(|request| {
            request.function == "Native::native_schema_required" && request.port == "input"
        })
        .unwrap();
    input.port = "return";
    assert_scope_refusal(&changed_port, caller, numeric);
    assert_scope_upper(source, caller, numeric);
}

#[cfg(test)]
fn assert_native_call_controls(source: &CatalogueSourceWork) {
    for (identity, expected) in [
        ("Native::native_schema_required", 1),
        ("Native::native_schema_available", 2),
    ] {
        let row = source
            .bodies
            .iter()
            .find(|row| row.identity == identity)
            .unwrap();
        assert_eq!(row.calls.len(), expected);
        for call in &row.calls {
            assert!(source.consumes_native_call(call));

            let mut foreign = call.clone();
            foreign.function.push_str("::foreign");
            assert_ne!(foreign.function, call.function);
            assert!(!source.consumes_native_call(&foreign));

            let mut changed = call.clone();
            changed.arguments.push("foreign_argument".into());
            assert_ne!(changed.arguments, call.arguments);
            assert!(!source.consumes_native_call(&changed));

            let mut unpriced = source.clone();
            let body = unpriced
                .bodies
                .iter_mut()
                .find(|body| body.identity == identity)
                .unwrap();
            body.own.events.retain(|event| {
                event.rule != source_events::Rule::Call || event.expression != call.expression
            });
            assert_eq!(body.calls, row.calls);
            assert_ne!(body.own, row.own);
            assert!(!unpriced.consumes_native_call(call));
        }
    }
}

#[cfg(test)]
fn assert_scope_refusal(
    source: &CatalogueSourceWork,
    caller: &CallerWorkParts,
    numeric: &CurrentPremiseObservation,
) {
    for scopes in [0, 2] {
        assert_eq!(
            source.scope_receipt(caller).and_then(|receipt| {
                source.upper_joined(numeric, scopes, &|_| Some(8), &receipt)
            }),
            Err(Refusal::Source),
        );
    }
}

#[cfg(test)]
fn assert_scope_upper(
    source: &CatalogueSourceWork,
    caller: &CallerWorkParts,
    numeric: &CurrentPremiseObservation,
) {
    let receipt = source.scope_receipt(caller).unwrap();
    assert!(receipt.matches(caller, source));
    assert_scope_input_identity(source, &receipt);
    assert_eq!(
        receipt.inputs.map(|input| input.function.as_str()),
        [
            "Native::native_schema_required",
            "Native::native_schema_available"
        ],
    );
    let forwarding = source
        .layouts
        .iter()
        .filter(|request| request.port == "input" && !receipt.covers_input(request))
        .map(|request| request.function.as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        forwarding,
        [
            "staging::native_owner",
            "staging::native_required",
            "generated::native_owner",
            "generated::native_required",
        ]
    );
    let missing = source.layouts.first().unwrap().clone();
    for bytes in [None, Some(0)] {
        assert_eq!(
            source.upper_joined(numeric, 0, &|_| bytes, &receipt),
            Err(Refusal::Layout(missing.clone())),
        );
    }
    let omitted = numeric
        .caller()
        .representation_transfers(&[
            Transfer {
                stride: Some(8),
                handoffs: 1,
            },
            Transfer {
                stride: Some(8),
                handoffs: 1,
            },
        ])
        .unwrap();
    for scopes in [0, 2] {
        let joined = source
            .upper_joined(numeric, scopes, &|_| Some(8), &receipt)
            .unwrap();
        let shared = repeat(numeric, omitted.clone(), scopes).unwrap();
        assert_eq!(
            joined.with_disjoint_helper_work(&shared),
            Some(source.upper(numeric, scopes, &|_| Some(8)).unwrap()),
        );
    }
}

#[cfg(test)]
fn assert_scope_input_identity(source: &CatalogueSourceWork, receipt: &ScopeReceipt<'_>) {
    let mut covered = 0_usize;
    for request in &source.layouts {
        let expected = request.port == "input"
            && matches!(
                request.function.as_str(),
                "Native::native_schema_required" | "Native::native_schema_available"
            );
        assert_eq!(receipt.covers_input(request), expected);
        if expected {
            covered = covered.checked_add(1).unwrap();
        }
        let copied = request.clone();
        assert_eq!(&copied, request);
        assert!(
            !receipt.covers_input(&copied),
            "equal metadata is not one of the original shared-input ports",
        );
    }
    assert_eq!(covered, 2);
}

#[cfg(test)]
mod tests {
    use super::{Refusal, at_stage, body, original_calls, source_events};

    #[test]
    fn source_refusals_retain_the_stage_and_original_lexical_site() {
        let accepted: syn::ItemFn = syn::parse_quote! {
            fn native_owner(name: &str) -> Option<&'static str> {
                match name { "fake" => Some("fake"), _ => None }
            }
        };
        let calls = original_calls("native_owner", &accepted.block);
        assert_eq!(
            body("generated::native_owner", &accepted, &calls, false)
                .unwrap()
                .calls,
            calls,
        );
        assert_eq!(
            body("generated::native_owner", &accepted, &[], false),
            Err(Refusal::SourceCheck {
                function: "generated::native_owner".to_owned(),
                check: "original call census",
            }),
        );
        let unsupported: syn::ItemFn = syn::parse_quote! {
            fn native_owner(name: &str) -> Option<&'static str> {
                loop { break None; }
            }
        };
        let unsupported_calls = original_calls("native_owner", &unsupported.block);
        let original = source_events::Refusal::Syntax(source_events::Site {
            function: "generated::native_owner".to_owned(),
            lexical: vec![0],
        });
        assert_eq!(
            body(
                "generated::native_owner",
                &unsupported,
                &unsupported_calls,
                false
            )
            .map_err(|error| at_stage("selectors", error)),
            Err(Refusal::Stage {
                stage: "selectors",
                source: Box::new(Refusal::OwnSource(original)),
            }),
        );
    }
}
