//! Original dispatcher coordination only, owned by `P_i(A; caps)`.
//! Generated factory/validation bodies and engine lifetimes are delegated to
//! their existing source kernels, not repriced here or added a second time.
//! Layout substitution is conditional DATA, never a physical target witness.

use super::{Bodies, StorageWorkFacts, collect_generated_helper_inputs};
use crate::schema_validation::{
    operations::{
        WorkLedger,
        model::{Recipe, Site, Ty},
        premises::{
            CurrentPremiseObservation, RetirementShell, Shell, Transfer,
            generated::{
                DeclarationKey, FactoryRepresentation, GeneratedLayoutKey, GeneratedWorkSource,
                symbolic,
            },
        },
        source_syntax::{Ast, OriginalCall, original_calls, tokens},
    },
    work::{
        partition::{GeneratedWorkRole, StringHelper},
        source_events::{self, Plan, Population},
    },
};
use std::collections::{BTreeMap, BTreeSet};
use std::slice;
use syn::{Expr, ItemFn, Pat, Stmt};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum Refusal {
    Source,
    Roster,
    Delegation,
    Join,
    Layout(LayoutId),
    Premise,
    Overflow,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum LayoutId {
    FactoryOption(DeclarationKey),
    FactoryValue(DeclarationKey),
    ResultConstruction(DeclarationKey),
    DispatcherResult,
    ForwarderResult,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct LayoutRequest {
    pub id: LayoutId,
    pub representation: Ty,
    // Reuse this existing generated operand for map outputs. Empty/simple
    // factories still retain their actual original typed Option result.
    pub generated: Option<GeneratedLayoutKey>,
    pub source: OriginalCall,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct LiteralPrefix {
    pub owner: String,
    pub bytes: u64,
    pub arm: usize,
    pub pattern: Ast<Pat>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct DelegatedRoots {
    pub declaration: DeclarationKey,
    pub factory_root: usize,
    pub validation_root: usize,
    pub factories_upper: u64,
    pub validations_upper: u64,
    pub factory: OriginalCall,
    pub validation: OriginalCall,
    pub option_constructor: OriginalCall,
    pub propagation: Ast<syn::ExprTry>,
    pub output: Ty,
    pub value: Ty,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct FactoryOutputJoin {
    pub declaration: DeclarationKey,
    pub map: Site,
    pub representation: GeneratedLayoutKey,
    pub consumer: OriginalCall,
    pub option_layout: LayoutId,
    // P2 and generated aggregate retirement retain this original owner.
    // The extra retirement below applies to the consumed Option tag only.
    pub payload_owner: DeclarationKey,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct OwnedDispatcherWork {
    pub dispatcher: Ast<ItemFn>,
    pub forwarder: Ast<ItemFn>,
    pub dispatcher_own: Plan,
    pub forwarder_own: Plan,
    pub prefixes: Vec<LiteralPrefix>,
    pub delegates: Vec<DelegatedRoots>,
    pub factory_outputs: Vec<FactoryOutputJoin>,
    pub layouts: Vec<LayoutRequest>,
    pub dispatch_calls: Vec<OriginalCall>,
    pub forwarding_call: OriginalCall,
    // Handled by the external service owner, not hidden in P or V.
    pub entropy_entries_upper: u64,
}

struct SyntaxBranch {
    key: DeclarationKey,
    factory: Expr,
    validation: Expr,
    constructor: Expr,
    propagation: syn::ExprTry,
}

fn only_function<'a>(items: &'a [syn::Item], name: &str) -> Result<&'a ItemFn, Refusal> {
    let mut functions = items.iter().filter_map(|item| {
        if let syn::Item::Fn(function) = item
            && function.sig.ident == name
        {
            Some(function)
        } else {
            None
        }
    });
    let function = functions.next().ok_or(Refusal::Source)?;
    if functions.next().is_some() {
        return Err(Refusal::Source);
    }
    Ok(function)
}

fn path_call<'a>(
    expression: &'a Expr,
    marker: &str,
    method: &str,
) -> Result<&'a syn::ExprCall, Refusal> {
    let Expr::Call(call) = expression else {
        return Err(Refusal::Source);
    };
    let Expr::Path(path) = call.func.as_ref() else {
        return Err(Refusal::Source);
    };
    let segments = &path.path.segments;
    if !call.attrs.is_empty()
        || !path.attrs.is_empty()
        || path.qself.is_some()
        || path.path.leading_colon.is_some()
        || segments.len() != 2
        || segments.first().is_none_or(|segment| {
            segment.ident != marker || !matches!(segment.arguments, syn::PathArguments::None)
        })
        || segments.last().is_none_or(|segment| {
            segment.ident != method || !matches!(segment.arguments, syn::PathArguments::None)
        })
    {
        return Err(Refusal::Source);
    }
    Ok(call)
}

fn branch(key: DeclarationKey, expression: &Expr) -> Result<SyntaxBranch, Refusal> {
    let Expr::Block(block) = expression else {
        return Err(Refusal::Source);
    };
    if !block.attrs.is_empty() || block.label.is_some() {
        return Err(Refusal::Source);
    }
    let [Stmt::Local(local), Stmt::Expr(constructor, None)] = block.block.stmts.as_slice() else {
        return Err(Refusal::Source);
    };
    let Pat::Ident(cache) = &local.pat else {
        return Err(Refusal::Source);
    };
    let initializer = local.init.as_ref().ok_or(Refusal::Source)?;
    if !local.attrs.is_empty()
        || !cache.attrs.is_empty()
        || cache.ident != "cache"
        || cache.mutability.is_none()
        || cache.by_ref.is_some()
        || cache.subpat.is_some()
        || initializer.diverge.is_some()
    {
        return Err(Refusal::Source);
    }
    let Expr::Try(propagation) = initializer.expr.as_ref() else {
        return Err(Refusal::Source);
    };
    if !propagation.attrs.is_empty()
        || !path_call(&propagation.expr, &key.1, "new_search_cache")?
            .args
            .is_empty()
    {
        return Err(Refusal::Source);
    }
    let Expr::Call(some) = constructor else {
        return Err(Refusal::Source);
    };
    if !some.attrs.is_empty() || tokens(&some.func) != "Some" || some.args.len() != 1 {
        return Err(Refusal::Source);
    }
    let validation = some.args.first().ok_or(Refusal::Source)?;
    let valid = path_call(validation, &key.1, "is_valid")?;
    let args = valid.args.iter().map(tokens).collect::<Vec<_>>();
    if args != ["value", "& mut cache"] {
        return Err(Refusal::Source);
    }
    Ok(SyntaxBranch {
        key,
        factory: propagation.expr.as_ref().clone(),
        validation: validation.clone(),
        constructor: constructor.clone(),
        propagation: propagation.clone(),
    })
}

fn syntax(
    function: &ItemFn,
    roster: &BTreeMap<String, String>,
) -> Result<(Vec<LiteralPrefix>, Vec<SyntaxBranch>), Refusal> {
    let expected: syn::Signature = syn::parse_quote! {
        fn validate_native(owner: &str, value: &serde_json::Value) -> Option<bool>
    };
    if tokens(&function.sig) != tokens(&expected) || roster.is_empty() {
        return Err(Refusal::Source);
    }
    let [Stmt::Expr(Expr::Match(choice), None)] = function.block.stmts.as_slice() else {
        return Err(Refusal::Source);
    };
    if !choice.attrs.is_empty() || tokens(&choice.expr) != "owner" {
        return Err(Refusal::Source);
    }
    let (last, cases) = choice.arms.split_last().ok_or(Refusal::Source)?;
    if !last.attrs.is_empty()
        || !matches!(&last.pat, Pat::Wild(wild) if wild.attrs.is_empty())
        || tokens(&last.body) != "None"
        || cases.len() != roster.len()
    {
        return Err(Refusal::Roster);
    }
    let mut seen = BTreeSet::new();
    let mut prefixes = Vec::new();
    let mut branches = Vec::new();
    for (arm, case) in cases.iter().enumerate() {
        let Pat::Lit(literal) = &case.pat else {
            return Err(Refusal::Source);
        };
        let syn::Lit::Str(name) = &literal.lit else {
            return Err(Refusal::Source);
        };
        if !case.attrs.is_empty() || !literal.attrs.is_empty() {
            return Err(Refusal::Source);
        }
        let owner = name.value();
        let marker = roster.get(&owner).ok_or(Refusal::Roster)?;
        if !seen.insert(owner.clone()) {
            return Err(Refusal::Roster);
        }
        prefixes.push(LiteralPrefix {
            bytes: u64::try_from(owner.len()).map_err(|_error| Refusal::Overflow)?,
            owner: owner.clone(),
            arm,
            pattern: case.pat.clone().into(),
        });
        branches.push(branch((owner, marker.clone()), &case.body)?);
    }
    Ok((prefixes, branches))
}

fn original(calls: &[OriginalCall], expression: &Expr) -> Result<OriginalCall, Refusal> {
    let rendered = tokens(expression);
    let mut matches = calls.iter().filter(|call| call.expression == rendered);
    let call = matches.next().ok_or(Refusal::Source)?;
    if matches.next().is_some() {
        return Err(Refusal::Source);
    }
    Ok(call.clone())
}

fn own(function: &ItemFn, calls: &[OriginalCall]) -> Result<Plan, Refusal> {
    let name = function.sig.ident.to_string();
    if original_calls(&name, &function.block) != calls {
        return Err(Refusal::Source);
    }
    let plan =
        source_events::inspect_dispatcher_function(function).map_err(|_error| Refusal::Source)?;
    let [region] = plan.regions.as_slice() else {
        return Err(Refusal::Source);
    };
    let edges = plan
        .events
        .iter()
        .filter(|event| event.rule == source_events::Rule::Call)
        .map(|event| event.expression.as_str())
        .collect::<Vec<_>>();
    if edges
        != calls
            .iter()
            .map(|call| call.expression.as_str())
            .collect::<Vec<_>>()
        || plan.opaque_entries.len() != calls.len()
        || !matches!(&region.population,
            Population::Function(identity) if *identity == name)
    {
        return Err(Refusal::Source);
    }
    Ok(plan)
}

fn forwarding(function: &ItemFn, call: &OriginalCall) -> Result<Plan, Refusal> {
    // Same profile as the existing operations selector; this argument must be
    // its original retained function, not a reconstructed body from the call.
    let expected: ItemFn = syn::parse_quote! {
        #[cfg(not(target_arch = "wasm32"))]
        pub(super) fn validate_native(owner: &str, value: &Value) -> Option<bool> {
            generated::validate_native(owner, value)
        }
    };
    if tokens(function) != tokens(&expected) {
        return Err(Refusal::Source);
    }
    own(function, slice::from_ref(call))
}

fn output_type(recipe: &Recipe, root: usize, identity: &str) -> Result<Ty, Refusal> {
    let function = recipe.functions.get(&root).ok_or(Refusal::Delegation)?;
    if function.identity != identity {
        return Err(Refusal::Delegation);
    }
    Ok(function.result.clone())
}

fn delegate(
    body: SyntaxBranch,
    source: &GeneratedWorkSource,
    facts: StorageWorkFacts<'_>,
    calls: &[OriginalCall],
) -> Result<DelegatedRoots, Refusal> {
    let generated = source.declarations.get(&body.key).ok_or(Refusal::Roster)?;
    let [validation, factory] = &generated.own;
    let mut profiles = facts
        .histories
        .profiles
        .iter()
        .filter(|profile| profile.owner == body.key.0 && profile.marker == body.key.1);
    let profile = profiles.next().ok_or(Refusal::Roster)?;
    if profiles.next().is_some() || validation.population == 0 || factory.population == 0 {
        return Err(Refusal::Delegation);
    }
    let output = output_type(
        &profile.recipe,
        factory.root,
        &format!("{}::new_search_cache", body.key.1),
    )?;
    let valid = output_type(
        &profile.recipe,
        validation.root,
        &format!("{}::is_valid", body.key.1),
    )?;
    let Ty::Option(value) = &output else {
        return Err(Refusal::Delegation);
    };
    if valid != Ty::Bool {
        return Err(Refusal::Delegation);
    }
    Ok(DelegatedRoots {
        declaration: body.key,
        factory_root: factory.root,
        validation_root: validation.root,
        factories_upper: factory.population,
        validations_upper: validation.population,
        factory: original(calls, &body.factory)?,
        validation: original(calls, &body.validation)?,
        option_constructor: original(calls, &body.constructor)?,
        propagation: body.propagation.into(),
        output: output.clone(),
        value: value.as_ref().clone(),
    })
}

fn join_outputs(
    generated: &GeneratedWorkSource,
    delegates: &[DelegatedRoots],
) -> Result<Vec<FactoryOutputJoin>, Refusal> {
    let mut result = Vec::new();
    for delegated in delegates {
        let body = generated
            .declarations
            .get(&delegated.declaration)
            .ok_or(Refusal::Join)?;
        for row in &body.boundaries {
            if let GeneratedWorkRole::FactoryMap { outer, .. } = &row.role {
                if delegated.value != Ty::Cache(outer.clone()) {
                    return Err(Refusal::Join);
                }
                let representation = GeneratedLayoutKey::FactoryCache {
                    owner: delegated.declaration.0.clone(),
                    marker: delegated.declaration.1.clone(),
                    representation: FactoryRepresentation::OutputOption,
                    cache_type: outer.clone(),
                };
                result.push(FactoryOutputJoin {
                    declaration: delegated.declaration.clone(),
                    map: row.site.clone(),
                    representation,
                    consumer: delegated.factory.clone(),
                    option_layout: LayoutId::FactoryOption(delegated.declaration.clone()),
                    payload_owner: delegated.declaration.clone(),
                });
            }
        }
    }
    Ok(result)
}

fn layout_requests(
    delegates: &[DelegatedRoots],
    joins: &[FactoryOutputJoin],
    forwarding_call: &OriginalCall,
) -> Result<Vec<LayoutRequest>, Refusal> {
    let mut requests = Vec::new();
    for delegate in delegates {
        let mut outputs = joins
            .iter()
            .filter(|join| join.declaration == delegate.declaration);
        let generated = outputs.next().map(|join| join.representation.clone());
        if outputs.next().is_some() {
            return Err(Refusal::Join);
        }
        requests.push(LayoutRequest {
            id: LayoutId::FactoryOption(delegate.declaration.clone()),
            representation: delegate.output.clone(),
            generated,
            source: delegate.factory.clone(),
        });
        requests.push(LayoutRequest {
            id: LayoutId::FactoryValue(delegate.declaration.clone()),
            representation: delegate.value.clone(),
            generated: None,
            source: delegate.factory.clone(),
        });
        requests.push(LayoutRequest {
            id: LayoutId::ResultConstruction(delegate.declaration.clone()),
            representation: Ty::Option(Box::new(Ty::Bool)),
            generated: None,
            source: delegate.option_constructor.clone(),
        });
    }
    requests.push(LayoutRequest {
        id: LayoutId::DispatcherResult,
        representation: Ty::Option(Box::new(Ty::Bool)),
        generated: None,
        source: forwarding_call.clone(),
    });
    requests.push(LayoutRequest {
        id: LayoutId::ForwarderResult,
        representation: Ty::Option(Box::new(Ty::Bool)),
        generated: None,
        source: forwarding_call.clone(),
    });
    Ok(requests)
}

fn required_joins(
    expression: &symbolic::Work<'_>,
    calls: &[OriginalCall],
    forwarding_call: &OriginalCall,
    outputs: &[FactoryOutputJoin],
) -> Result<(), Refusal> {
    let mut dispatch = 0_u64;
    let mut forward = 0_u64;
    let mut entropy = 0_u64;
    let mut seen = BTreeSet::new();
    for join in &expression.required_joins {
        match join {
            symbolic::RequiredJoin::GeneratedDispatcherOwn { calls: original } => {
                if *original != calls {
                    return Err(Refusal::Join);
                }
                dispatch = dispatch.checked_add(1).ok_or(Refusal::Overflow)?;
            }
            symbolic::RequiredJoin::StagingForwarderOwn { call } => {
                if *call != forwarding_call {
                    return Err(Refusal::Join);
                }
                forward = forward.checked_add(1).ok_or(Refusal::Overflow)?;
            }
            symbolic::RequiredJoin::FactoryOutputConsumption {
                declaration,
                map,
                representation,
            } => {
                let mut rows = outputs.iter().enumerate().filter(|(_index, output)| {
                    &output.declaration == *declaration
                        && &output.map == *map
                        && &output.representation == representation
                });
                let (index, _row) = rows.next().ok_or(Refusal::Join)?;
                if rows.next().is_some() || !seen.insert(index) {
                    return Err(Refusal::Join);
                }
            }
            symbolic::RequiredJoin::EntropyServiceBody { entries_upper } => {
                if *entries_upper != expression.external_seed_entries_upper {
                    return Err(Refusal::Join);
                }
                entropy = entropy.checked_add(1).ok_or(Refusal::Overflow)?;
            }
        }
    }
    if dispatch != 1 || forward != 1 || entropy != 1 || seen.len() != outputs.len() {
        return Err(Refusal::Join);
    }
    Ok(())
}

pub(super) fn project(
    bodies: &Bodies<'_>,
    facts: StorageWorkFacts<'_>,
    staging_forwarder: &Ast<ItemFn>,
    generated: &GeneratedWorkSource,
) -> Result<OwnedDispatcherWork, Refusal> {
    collect_generated_helper_inputs(bodies, facts).map_err(|_error| Refusal::Source)?;
    let formats = facts
        .format_stack
        .as_ref()
        .map_err(|_error| Refusal::Source)?;
    let view = facts.numeric.generated();
    let expression = symbolic::fold(&view, generated, facts.histories, formats, facts.calls)
        .map_err(|_error| Refusal::Source)?;
    symbolic::common_domain(generated, &expression).map_err(|_error| Refusal::Source)?;
    let dispatcher = only_function(bodies.auxiliary(), "validate_native")?;
    let calls = facts
        .calls
        .dispatch
        .get("validate_native")
        .ok_or(Refusal::Source)?;
    let forwarding_call = facts
        .calls
        .validation_forwarding
        .as_ref()
        .ok_or(Refusal::Source)?;
    let roster = generated
        .declarations
        .keys()
        .map(|(owner, marker)| (owner.clone(), marker.clone()))
        .collect::<BTreeMap<_, _>>();
    if roster.len() != generated.declarations.len() {
        return Err(Refusal::Roster);
    }
    let (prefixes, branches) = syntax(dispatcher, &roster)?;
    let dispatcher_own = own(dispatcher, calls)?;
    let forwarder_own = forwarding(staging_forwarder, forwarding_call)?;
    let delegates = branches
        .into_iter()
        .map(|body| delegate(body, generated, facts, calls))
        .collect::<Result<Vec<_>, _>>()?;
    let factory_outputs = join_outputs(generated, &delegates)?;
    required_joins(&expression, calls, forwarding_call, &factory_outputs)?;
    let layouts = layout_requests(&delegates, &factory_outputs, forwarding_call)?;
    Ok(OwnedDispatcherWork {
        dispatcher: dispatcher.clone().into(),
        forwarder: staging_forwarder.clone(),
        dispatcher_own,
        forwarder_own,
        prefixes,
        delegates,
        factory_outputs,
        layouts,
        dispatch_calls: calls.clone(),
        forwarding_call: forwarding_call.clone(),
        entropy_entries_upper: expression.external_seed_entries_upper,
    })
}

const OWN: &[usize] = &[0, 1, 5];
const HELPER: &[usize] = &[0, 1, 5, 6, 7, 10, 12];

fn add(total: &mut [u64; 14], ledger: &WorkLedger, selected: &[usize]) -> Result<(), Refusal> {
    for (unit, (destination, component)) in total.iter_mut().zip(ledger.components()).enumerate() {
        match (selected.contains(&unit), component) {
            (true, Some(value)) => {
                *destination = destination.checked_add(value).ok_or(Refusal::Overflow)?;
            }
            (false, None) => {}
            (true, None) | (false, Some(_)) => return Err(Refusal::Premise),
        }
    }
    Ok(())
}

fn one_entry(plan: &Plan) -> Result<WorkLedger, Refusal> {
    let populations = plan
        .regions
        .iter()
        .map(|region| (region.population.clone(), 1))
        .collect();
    plan.own_work(&populations)
        .map_err(|_error| Refusal::Source)
}

fn transfer(
    requests: &[LayoutRequest],
    id: &LayoutId,
    values: &impl Fn(&LayoutRequest) -> Option<u64>,
    handoffs: u64,
) -> Result<Transfer, Refusal> {
    let mut matches = requests.iter().filter(|request| &request.id == id);
    let request = matches.next().ok_or_else(|| Refusal::Layout(id.clone()))?;
    if matches.next().is_some() {
        return Err(Refusal::Layout(id.clone()));
    }
    let bytes = values(request).ok_or_else(|| Refusal::Layout(id.clone()))?;
    if bytes == 0 && matches!(request.representation, Ty::Option(_)) {
        return Err(Refusal::Layout(id.clone()));
    }
    Ok(Transfer {
        stride: Some(bytes),
        handoffs,
    })
}

impl OwnedDispatcherWork {
    pub(super) fn check_expression(&self, expression: &symbolic::Work<'_>) -> Result<(), Refusal> {
        self.check_structure(expression.source)?;
        required_joins(
            expression,
            &self.dispatch_calls,
            &self.forwarding_call,
            &self.factory_outputs,
        )?;
        if self.entropy_entries_upper != expression.external_seed_entries_upper {
            return Err(Refusal::Join);
        }
        Ok(())
    }

    // Closed dispatcher-only coefficient function over actual I_t operands.
    // This result belongs to P per native attempt; do not also add it to V.
    // Every request is checked before arithmetic, including unused/zero slots.
    pub(super) fn evaluate(
        &self,
        numeric: &CurrentPremiseObservation,
        generated: &GeneratedWorkSource,
        values: &impl Fn(&LayoutRequest) -> Option<u64>,
    ) -> Result<[u64; 14], Refusal> {
        self.check_structure(generated)?;
        for request in &self.layouts {
            transfer(&self.layouts, &request.id, values, 0)?;
        }
        let mut total = [0; 14];
        add(&mut total, &one_entry(&self.dispatcher_own)?, OWN)?;
        add(&mut total, &one_entry(&self.forwarder_own)?, OWN)?;
        let comparisons = self
            .prefixes
            .iter()
            .map(|prefix| StringHelper::LiteralComparison {
                bytes: prefix.bytes,
            })
            .collect::<Vec<_>>();
        let literal = numeric
            .r1_source_effects(&[(&comparisons, 1)])
            .map_err(|_error| Refusal::Premise)?;
        add(&mut total, &literal, HELPER)?;
        for delegate in &self.delegates {
            self.price_factory(numeric, values, delegate, &mut total)?;
        }
        // Source dispatcher -> source forwarder -> native's matched consuming
        // Option adapter. These are distinct move boundaries, not new payload
        // owners or a second native unwrap/drop price.
        for id in [LayoutId::DispatcherResult, LayoutId::ForwarderResult] {
            let movement = transfer(&self.layouts, &id, values, 1)?;
            let effect = numeric
                .caller()
                .representation_transfers(&[movement])
                .map_err(|_error| Refusal::Premise)?;
            add(&mut total, &effect, HELPER)?;
        }
        Ok(total)
    }

    pub(super) fn check_structure(&self, generated: &GeneratedWorkSource) -> Result<(), Refusal> {
        let roster = self
            .delegates
            .iter()
            .map(|delegate| {
                (
                    delegate.declaration.0.clone(),
                    delegate.declaration.1.clone(),
                )
            })
            .collect::<BTreeMap<_, _>>();
        if roster.len() != self.delegates.len() {
            return Err(Refusal::Roster);
        }
        let (prefixes, branches) = syntax(&self.dispatcher, &roster)?;
        if prefixes != self.prefixes
            || own(&self.dispatcher, &self.dispatch_calls)? != self.dispatcher_own
            || forwarding(&self.forwarder, &self.forwarding_call)? != self.forwarder_own
            || branches.len() != self.delegates.len()
        {
            return Err(Refusal::Source);
        }
        for (body, delegate) in branches.iter().zip(&self.delegates) {
            if body.key != delegate.declaration
                || original(&self.dispatch_calls, &body.factory)? != delegate.factory
                || original(&self.dispatch_calls, &body.validation)? != delegate.validation
                || original(&self.dispatch_calls, &body.constructor)? != delegate.option_constructor
                || tokens(&body.propagation) != tokens(&delegate.propagation)
                || delegate.output != Ty::Option(Box::new(delegate.value.clone()))
                || delegate.factory_root == delegate.validation_root
                || delegate.factories_upper == 0
                || delegate.validations_upper == 0
            {
                return Err(Refusal::Delegation);
            }
        }
        self.check_output_joins(generated)?;
        self.check_delegated_populations(generated)?;
        if layout_requests(
            &self.delegates,
            &self.factory_outputs,
            &self.forwarding_call,
        )? != self.layouts
        {
            return Err(Refusal::Source);
        }
        Ok(())
    }

    fn check_delegated_populations(&self, generated: &GeneratedWorkSource) -> Result<(), Refusal> {
        for delegate in &self.delegates {
            let original = generated
                .declarations
                .get(&delegate.declaration)
                .ok_or(Refusal::Join)?;
            let [validation, factory] = &original.own;
            if delegate.factory_root != factory.root
                || delegate.validation_root != validation.root
                || delegate.factories_upper != factory.population
                || delegate.validations_upper != validation.population
            {
                return Err(Refusal::Delegation);
            }
        }
        Ok(())
    }

    fn check_output_joins(&self, generated: &GeneratedWorkSource) -> Result<(), Refusal> {
        // Consume the existing normal source projection, not a new authority.
        // Reprojection binds the original map site and cache type as well as
        // the matched consumer, payload owner and complete Option layout.
        if generated.declarations.len() != self.delegates.len()
            || join_outputs(generated, &self.delegates)? != self.factory_outputs
        {
            return Err(Refusal::Join);
        }
        Ok(())
    }

    fn price_factory(
        &self,
        numeric: &CurrentPremiseObservation,
        values: &impl Fn(&LayoutRequest) -> Option<u64>,
        delegate: &DelegatedRoots,
        total: &mut [u64; 14],
    ) -> Result<(), Refusal> {
        let option = transfer(
            &self.layouts,
            &LayoutId::FactoryOption(delegate.declaration.clone()),
            values,
            4,
        )?;
        let payload = transfer(
            &self.layouts,
            &LayoutId::FactoryValue(delegate.declaration.clone()),
            values,
            4,
        )?;
        // Option ? consumes an original factory result; the local cache then
        // crosses its distinct selected validation-call protocol. These are
        // sequential complete representations, not overlapping nested fields.
        let protocol = numeric
            .caller()
            .shell(Shell::OptionResult, 1, &[option])
            .map_err(|_error| Refusal::Premise)?;
        add(total, &protocol, HELPER)?;
        let local = numeric
            .caller()
            .representation_transfers(&[payload])
            .map_err(|_error| Refusal::Premise)?;
        add(total, &local, HELPER)?;
        // Language Some(bool)/None construction is source-owned, not another
        // std E helper. Its own site and this complete destination are distinct.
        let result = transfer(
            &self.layouts,
            &LayoutId::ResultConstruction(delegate.declaration.clone()),
            values,
            1,
        )?;
        let constructed = numeric
            .caller()
            .representation_transfers(&[result])
            .map_err(|_error| Refusal::Premise)?;
        add(total, &constructed, HELPER)?;
        let tag = numeric
            .caller()
            .retirement(RetirementShell::Tag, &[])
            .map_err(|_error| Refusal::Premise)?;
        add(total, &tag, HELPER)?;
        // Payload aggregate/default destruction and P2/G remain delegated.
        // No cache payload is recursively retired again here.
        Ok(())
    }
}

#[cfg(test)]
pub(super) fn assert_actual_source_controls(
    work: &OwnedDispatcherWork,
    numeric: &CurrentPremiseObservation,
    generated: &GeneratedWorkSource,
) {
    let baseline = work
        .evaluate(numeric, generated, &|_request| Some(1))
        .unwrap();
    assert!(baseline[0] > 0);
    assert!(baseline[1] > 0);
    assert!(baseline[6] > 0);
    assert_eq!(
        baseline[13], 0,
        "generated search stays in its original kernel"
    );
    assert_factory_output_identities(work, numeric, generated);
    assert_factory_output_roster(work, numeric, generated);
    let first = work.layouts.first().unwrap().id.clone();
    assert_eq!(
        work.evaluate(numeric, generated, &|request| if request.id == first {
            None
        } else {
            Some(1)
        }),
        Err(Refusal::Layout(first.clone()))
    );
    assert_eq!(
        work.evaluate(numeric, generated, &|_request| Some(u64::MAX)),
        Err(Refusal::Premise),
        "a fully present but overflowing actual transfer row must refuse"
    );
    let mut missing_prefix = work.clone();
    missing_prefix.prefixes.remove(0);
    assert_eq!(
        missing_prefix.evaluate(numeric, generated, &|_request| Some(1)),
        Err(Refusal::Source)
    );
    let mut changed_prefix = work.clone();
    changed_prefix.prefixes[0].bytes = 0;
    assert_eq!(
        changed_prefix.evaluate(numeric, generated, &|_request| Some(1)),
        Err(Refusal::Source)
    );
    let mut changed_type = work.clone();
    changed_type.layouts[0].representation = Ty::Bool;
    assert_eq!(
        changed_type.evaluate(numeric, generated, &|_request| Some(1)),
        Err(Refusal::Source)
    );
    let mut changed_call = work.clone();
    changed_call.delegates[0].factory.callee = "Fake_other::new_search_cache".into();
    assert_eq!(
        changed_call.evaluate(numeric, generated, &|_request| Some(1)),
        Err(Refusal::Delegation)
    );
}

#[cfg(test)]
pub(super) fn assert_source_expression_controls(
    work: &OwnedDispatcherWork,
    expression: &mut symbolic::Work<'_>,
) {
    assert_eq!(work.check_expression(expression), Ok(()));
    assert_root_population_bindings(work, expression);
    let mut changed_entropy = work.clone();
    changed_entropy.entropy_entries_upper = changed_entropy
        .entropy_entries_upper
        .checked_add(1)
        .unwrap();
    assert_ne!(
        changed_entropy.entropy_entries_upper,
        work.entropy_entries_upper
    );
    assert_eq!(
        changed_entropy.check_expression(expression),
        Err(Refusal::Join)
    );
    assert_expression_entropy_count(work, expression);
    assert_required_join_membership(work, expression);
    assert_eq!(work.check_expression(expression), Ok(()));
}

#[cfg(test)]
fn assert_root_population_bindings(work: &OwnedDispatcherWork, expression: &symbolic::Work<'_>) {
    assert!(
        !work.delegates.is_empty(),
        "actual delegated-root before-state"
    );
    for index in 0..work.delegates.len() {
        let mut factory_root = work.clone();
        factory_root.delegates[index].factory_root = usize::MAX;
        assert_ne!(
            factory_root.delegates[index].factory_root,
            work.delegates[index].factory_root
        );
        assert_ne!(
            factory_root.delegates[index].factory_root,
            factory_root.delegates[index].validation_root
        );
        assert_eq!(
            factory_root.check_expression(expression),
            Err(Refusal::Delegation)
        );
        let mut validation_root = work.clone();
        validation_root.delegates[index].validation_root = usize::MAX;
        assert_ne!(
            validation_root.delegates[index].validation_root,
            work.delegates[index].validation_root
        );
        assert_ne!(
            validation_root.delegates[index].validation_root,
            validation_root.delegates[index].factory_root
        );
        assert_eq!(
            validation_root.check_expression(expression),
            Err(Refusal::Delegation)
        );
        let mut factories = work.clone();
        factories.delegates[index].factories_upper = factories.delegates[index]
            .factories_upper
            .checked_add(1)
            .unwrap();
        assert!(factories.delegates[index].factories_upper > 0);
        assert_ne!(
            factories.delegates[index].factories_upper,
            work.delegates[index].factories_upper
        );
        assert_eq!(
            factories.check_expression(expression),
            Err(Refusal::Delegation)
        );
        let mut validations = work.clone();
        validations.delegates[index].validations_upper = validations.delegates[index]
            .validations_upper
            .checked_add(1)
            .unwrap();
        assert!(validations.delegates[index].validations_upper > 0);
        assert_ne!(
            validations.delegates[index].validations_upper,
            work.delegates[index].validations_upper
        );
        assert_eq!(
            validations.check_expression(expression),
            Err(Refusal::Delegation)
        );
        assert_swapped_root_bindings(work, expression, index);
    }
}

#[cfg(test)]
fn assert_swapped_root_bindings(
    work: &OwnedDispatcherWork,
    expression: &symbolic::Work<'_>,
    index: usize,
) {
    use std::mem;

    let original = &work.delegates[index];
    let [validation, factory] = &expression.source.declarations[&original.declaration].own;
    assert_eq!(original.factory_root, factory.root);
    assert_eq!(original.validation_root, validation.root);
    assert_ne!(factory.root, validation.root);
    let mut changed = work.clone();
    let roots = &mut changed.delegates[index];
    mem::swap(&mut roots.factory_root, &mut roots.validation_root);
    assert_eq!(roots.factory_root, validation.root);
    assert_eq!(roots.validation_root, factory.root);
    assert_ne!(roots.factory_root, roots.validation_root);
    assert_eq!(
        changed.check_expression(expression),
        Err(Refusal::Delegation),
    );
    assert_eq!(work.check_expression(expression), Ok(()));
}

#[cfg(test)]
fn assert_required_join_membership(
    work: &OwnedDispatcherWork,
    expression: &mut symbolic::Work<'_>,
) {
    assert_eq!(
        expression.required_joins.len(),
        work.factory_outputs.len().checked_add(3).unwrap(),
        "one join per original factory output plus dispatcher/forwarder/entropy",
    );
    assert!(
        expression.required_joins.len() > 3,
        "actual factory and service/forwarding joins"
    );
    for index in 0..expression.required_joins.len() {
        let original = expression.required_joins.remove(index);
        assert_eq!(work.check_expression(expression), Err(Refusal::Join));
        expression.required_joins.insert(index, original);
        assert_eq!(work.check_expression(expression), Ok(()));
        let duplicate = expression.required_joins[index].clone();
        expression.required_joins.push(duplicate);
        assert_eq!(work.check_expression(expression), Err(Refusal::Join));
        expression.required_joins.pop().unwrap();
        assert_eq!(work.check_expression(expression), Ok(()));
    }
    assert_required_join_replacements(work, expression);
}

#[cfg(test)]
fn assert_required_join_replacements(
    work: &OwnedDispatcherWork,
    expression: &mut symbolic::Work<'_>,
) {
    let originals = expression.required_joins.clone();
    for (index, expected) in originals.iter().enumerate() {
        // Prefer another factory key, so that row tests identity as well as
        // cardinality. Singleton roles use another original variant as donor.
        let factory_donor = if matches!(
            expected,
            symbolic::RequiredJoin::FactoryOutputConsumption { .. }
        ) {
            originals.iter().find(|candidate| {
                matches!(
                    candidate,
                    symbolic::RequiredJoin::FactoryOutputConsumption { .. }
                ) && *candidate != expected
            })
        } else {
            None
        };
        let donor = factory_donor
            .or_else(|| originals.iter().find(|candidate| *candidate != expected))
            .unwrap();
        expression.required_joins[index] = donor.clone();
        assert_eq!(expression.required_joins.len(), originals.len());
        assert_ne!(&expression.required_joins[index], expected);
        assert_eq!(work.check_expression(expression), Err(Refusal::Join));
        expression.required_joins[index] = expected.clone();
        assert_eq!(work.check_expression(expression), Ok(()));
    }
    assert_eq!(expression.required_joins, originals);
}

#[cfg(test)]
fn assert_expression_entropy_count(
    work: &OwnedDispatcherWork,
    expression: &mut symbolic::Work<'_>,
) {
    let (entropy_index, entries_upper) = expression
        .required_joins
        .iter()
        .enumerate()
        .find_map(|(ordinal, join)| {
            if let symbolic::RequiredJoin::EntropyServiceBody {
                entries_upper: entries,
            } = join
            {
                Some((ordinal, *entries))
            } else {
                None
            }
        })
        .unwrap();
    assert_eq!(entries_upper, expression.external_seed_entries_upper);
    let original = expression.required_joins[entropy_index].clone();
    let changed = entries_upper.checked_add(1).unwrap();
    assert_ne!(changed, entries_upper);
    expression.required_joins[entropy_index] = symbolic::RequiredJoin::EntropyServiceBody {
        entries_upper: changed,
    };
    assert_eq!(
        expression.required_joins.len(),
        work.factory_outputs.len().checked_add(3).unwrap(),
    );
    assert_eq!(work.check_expression(expression), Err(Refusal::Join));
    expression.required_joins[entropy_index] = original;
    assert_eq!(work.check_expression(expression), Ok(()));
}

#[cfg(test)]
fn assert_factory_output_identities(
    work: &OwnedDispatcherWork,
    numeric: &CurrentPremiseObservation,
    generated: &GeneratedWorkSource,
) {
    assert!(
        !work.factory_outputs.is_empty(),
        "actual factory-output before-state"
    );
    let mut changed_consumer = work.clone();
    changed_consumer.factory_outputs[0].consumer.callee = "Wrong::new_search_cache".into();
    assert_output_join_refusal(&changed_consumer, numeric, generated);

    let mut changed_payload = work.clone();
    changed_payload.factory_outputs[0].payload_owner = ("wrong".into(), "Wrong".into());
    assert_output_join_refusal(&changed_payload, numeric, generated);

    let mut changed_option = work.clone();
    changed_option.factory_outputs[0].option_layout = LayoutId::DispatcherResult;
    assert_output_join_refusal(&changed_option, numeric, generated);

    let mut changed_representation = work.clone();
    changed_representation.factory_outputs[0].representation = GeneratedLayoutKey::Input;
    assert_output_join_refusal(&changed_representation, numeric, generated);

    let mut changed_map = work.clone();
    changed_map.factory_outputs[0].map.lexical.push(usize::MAX);
    assert_output_join_refusal(&changed_map, numeric, generated);
}

#[cfg(test)]
fn assert_factory_output_roster(
    work: &OwnedDispatcherWork,
    numeric: &CurrentPremiseObservation,
    generated: &GeneratedWorkSource,
) {
    // Removing both records used to repair the local self-consistency check.
    // The retained original generated roles must still require the output.
    let mut unlinked = work.clone();
    unlinked.factory_outputs.clear();
    for request in &mut unlinked.layouts {
        request.generated = None;
    }
    assert_output_join_refusal(&unlinked, numeric, generated);

    let mut duplicated = work.clone();
    let duplicate = duplicated.factory_outputs[0].clone();
    duplicated.factory_outputs.push(duplicate);
    assert_output_join_refusal(&duplicated, numeric, generated);
}

#[cfg(test)]
fn assert_output_join_refusal(
    changed: &OwnedDispatcherWork,
    numeric: &CurrentPremiseObservation,
    generated: &GeneratedWorkSource,
) {
    // The source join must fail before missing-layout or arithmetic handling.
    for layout in [None, Some(1)] {
        assert_eq!(
            changed.evaluate(numeric, generated, &|_request| layout),
            Err(Refusal::Join)
        );
    }
}

#[cfg(test)]
mod tests {
    use super::{Refusal, own, syntax};
    use crate::schema_validation::operations::source_syntax::original_calls;
    use std::collections::BTreeMap;

    fn fixture() -> syn::ItemFn {
        syn::parse_quote! {
            fn validate_native(owner: &str, value: &serde_json::Value) -> Option<bool> {
                match owner {
                    "fake_a" => {
                        let mut cache = Fake0::new_search_cache()?;
                        Some(Fake0::is_valid(value, &mut cache))
                    }
                    "fake_bbbb" => {
                        let mut cache = Fake1::new_search_cache()?;
                        Some(Fake1::is_valid(value, &mut cache))
                    }
                    "fake_ccccccc" => {
                        let mut cache = Fake2::new_search_cache()?;
                        Some(Fake2::is_valid(value, &mut cache))
                    }
                    _ => None,
                }
            }
        }
    }

    fn roster() -> BTreeMap<String, String> {
        [
            ("fake_a", "Fake0"),
            ("fake_bbbb", "Fake1"),
            ("fake_ccccccc", "Fake2"),
        ]
        .into_iter()
        .map(|(owner, marker)| (owner.into(), marker.into()))
        .collect()
    }

    #[test]
    fn literal_prefixes_and_propagation_have_independent_own_oracles() {
        let fixture = fixture();
        let (prefixes, branches) = syntax(&fixture, &roster()).unwrap();
        assert_eq!(
            prefixes
                .iter()
                .map(|prefix| prefix.bytes)
                .collect::<Vec<_>>(),
            [6, 9, 12]
        );
        assert_eq!(branches.len(), 3);
        let calls = original_calls("validate_native", &fixture.block);
        assert_eq!(calls.len(), 9);
        let plan = own(&fixture, &calls).unwrap();
        let ledger = super::one_entry(&plan).unwrap().components();
        assert_eq!(
            [ledger[0], ledger[1], ledger[5]],
            [Some(32), Some(6), Some(3)]
        );
        assert_eq!(
            ledger[13], None,
            "own dispatch does not price an engine search"
        );
    }

    #[test]
    fn changed_owner_or_callee_cannot_inherit_the_dispatch_profile() {
        let fixture = fixture();
        let mut changed = roster();
        changed.insert("fake_a".into(), "Fake_other".into());
        assert_eq!(syntax(&fixture, &changed).map(|_| ()), Err(Refusal::Source));
        changed = roster();
        changed.remove("fake_bbbb");
        assert_eq!(syntax(&fixture, &changed).map(|_| ()), Err(Refusal::Roster));
        let mut originals = original_calls("validate_native", &fixture.block);
        originals[0].callee = "Fake_other::new_search_cache".into();
        assert_eq!(own(&fixture, &originals).map(|_| ()), Err(Refusal::Source));
    }
}
