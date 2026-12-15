//! Source/capture refinement for the retained Native/Budget Work only.
//! The approved closure ceiling is conditional ABI DATA, never native layout.
//! Original creation/body/final ownership stay distinct from internal T edges.

use super::Refusal;
use super::context::{
    self, CoordinatorCallbackId, CoordinatorHelper, CoordinatorOwnWork, CoordinatorSignature,
    CoordinatorSources, CoordinatorStage, CoordinatorType, CoordinatorWork, OwnPopulationBound,
    TransferPort, TransferScope,
};
use super::histories::SourceCallCensus;
use super::source_events::{Population, Refusal as EventRefusal, Rule};
use crate::schema_validation::operations::{
    WorkLedger,
    source_syntax::{OriginalCall, tokens},
};
use std::collections::{BTreeMap, BTreeSet};
use syn::visit_mut::VisitMut;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum CaptureAccess {
    SharedBorrow,
    MutableBorrow,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct SourceCapture {
    pub place: String,
    pub payload_type: &'static str,
    pub access: CaptureAccess,
    pub declaration: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CallbackEnvironment {
    pub identity: CoordinatorCallbackId,
    pub expression: String,
    pub inline_operand: String,
    // Repeated source uses add conservatively; fields of the same captured
    // place are not separately counted merely by visiting its base path.
    pub captures: Vec<SourceCapture>,
    pub capture_occurrences_upper: u64,
}

impl CallbackEnvironment {
    // Conditional on the existing <=two-word/alignment<=eight compiler/ABI
    // profile. This is a ceiling, never an actual native or guest layout.
    pub(in crate::schema_validation) fn inline_storage_upper(&self) -> Result<u64, Refusal> {
        self.capture_occurrences_upper
            .checked_add(1)
            .and_then(|places| places.checked_mul(128))
            .ok_or(Refusal::Overflow)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct NativeFallback {
    pub call: OriginalCall,
    pub validation_callback: CoordinatorCallbackId,
    pub validation_expression: String,
    pub callback: CoordinatorCallbackId,
    pub callback_expression: String,
    pub stage: CoordinatorStage,
    pub signature: CoordinatorSignature,
    pub environment: CallbackEnvironment,
}

#[derive(Clone, Copy)]
enum EnvironmentSlot {
    Adapter,
    NativeValidation,
    NativeFallback,
    Preflight,
}

struct EnvironmentCapture<'a> {
    parameters: BTreeSet<String>,
    locals: BTreeSet<String>,
    captures: Vec<SourceCapture>,
    stats_declaration: &'a syn::Expr,
    available_declaration: &'a syn::Expr,
    slot: EnvironmentSlot,
    fallback_expression: Option<&'a str>,
    owner_declaration: &'a syn::Expr,
    signature_source: &'a str,
    refused: bool,
}

impl VisitMut for EnvironmentCapture<'_> {
    fn visit_local_mut(&mut self, i: &mut syn::Local) {
        let local = i;
        let syn::Pat::Ident(binding) = &local.pat else {
            self.refused = true;
            return;
        };
        if binding.by_ref.is_some()
            || binding.subpat.is_some()
            || self.parameters.contains(&binding.ident.to_string())
            || self.locals.contains(&binding.ident.to_string())
        {
            self.refused = true;
            return;
        }
        let Some(initializer) = &mut local.init else {
            self.refused = true;
            return;
        };
        if initializer.diverge.is_some() {
            self.refused = true;
            return;
        }
        self.visit_expr_mut(&mut initializer.expr);
        self.locals.insert(binding.ident.to_string());
    }

    fn visit_expr_field_mut(&mut self, i: &mut syn::ExprField) {
        let field = i;
        if matches!(self.slot, EnvironmentSlot::Adapter)
            && matches!(field.base.as_ref(), syn::Expr::Path(base) if base.path.is_ident("stats"))
            && matches!(&field.member, syn::Member::Named(member) if member == "nodes")
        {
            self.captures.push(SourceCapture {
                place: tokens(field),
                payload_type: "u64",
                access: CaptureAccess::SharedBorrow,
                declaration: tokens(self.stats_declaration),
            });
            return;
        }
        if matches!(self.slot, EnvironmentSlot::Preflight)
            && matches!(field.base.as_ref(), syn::Expr::Path(base) if base.path.is_ident("self"))
            && matches!(&field.member, syn::Member::Unnamed(member) if member.index == 0)
        {
            self.captures.push(SourceCapture {
                place: tokens(field),
                payload_type: "u64",
                access: CaptureAccess::SharedBorrow,
                declaration: self.signature_source.to_owned(),
            });
            return;
        }
        self.refused = true;
    }

    fn visit_expr_assign_mut(&mut self, i: &mut syn::ExprAssign) {
        let assignment = i;
        if matches!(
            self.slot,
            EnvironmentSlot::NativeValidation | EnvironmentSlot::NativeFallback
        ) && matches!(assignment.left.as_ref(), syn::Expr::Path(place) if place.path.is_ident("available"))
        {
            self.captures.push(SourceCapture {
                place: tokens(&assignment.left),
                payload_type: "bool",
                access: CaptureAccess::MutableBorrow,
                declaration: tokens(self.available_declaration),
            });
            self.visit_expr_mut(&mut assignment.right);
            return;
        }
        self.refused = true;
    }

    fn visit_expr_path_mut(&mut self, i: &mut syn::ExprPath) {
        let expression = i;
        if expression.qself.is_some() {
            self.refused = true;
            return;
        }
        if matches!(self.slot, EnvironmentSlot::NativeValidation)
            && (expression.path.is_ident("owner") || expression.path.is_ident("value"))
        {
            let (payload_type, declaration) = if expression.path.is_ident("owner") {
                ("str", tokens(self.owner_declaration))
            } else {
                ("serde_json::Value", self.signature_source.to_owned())
            };
            self.captures.push(SourceCapture {
                place: tokens(expression),
                payload_type,
                access: CaptureAccess::SharedBorrow,
                declaration,
            });
            return;
        }
        if matches!(self.slot, EnvironmentSlot::NativeValidation)
            && tokens(&expression.path) == "super :: staging :: validate_native"
        {
            return;
        }
        let name = tokens(&expression.path);
        if self.parameters.contains(&name)
            || self.locals.contains(&name)
            || expression.path.is_ident("NATIVE_SCHEMA_SCRATCH_BYTES")
        {
            return;
        }
        // These are the matched schema module's enum constructors, not free
        // local variables. Its imports and full declarations were rechecked.
        if expression.path.segments.len() == 2
            && expression.path.segments.first().is_some_and(|segment| {
                matches!(
                    segment.ident.to_string().as_str(),
                    "SchemaCostError"
                        | "SchemaEvaluationError"
                        | "NativeSchemaError"
                        | "SchemaInputError"
                )
            })
        {
            return;
        }
        if matches!(self.slot, EnvironmentSlot::Preflight) && name == "io :: Error :: other" {
            return;
        }
        self.refused = true;
    }

    fn visit_expr_closure_mut(&mut self, i: &mut syn::ExprClosure) {
        if matches!(self.slot, EnvironmentSlot::NativeValidation)
            && self.fallback_expression == Some(tokens(i).as_str())
            && i.inputs.is_empty()
            && i.capture.is_none()
            && i.asyncness.is_none()
        {
            self.visit_expr_mut(&mut i.body);
        } else {
            self.refused = true;
        }
    }
}

fn source_environment(
    callback: &syn::ExprClosure,
    identity: CoordinatorCallbackId,
    inline_operand: String,
    native: &syn::Block,
    slot: EnvironmentSlot,
    fallback_expression: Option<&str>,
    signature_source: &str,
) -> Result<CallbackEnvironment, Refusal> {
    if callback.capture.is_some() || callback.asyncness.is_some() || callback.constness.is_some() {
        return Err(Refusal::UnsupportedContext);
    }
    let mut parameters = BTreeSet::new();
    for parameter in &callback.inputs {
        if let syn::Pat::Path(path) = parameter
            && tokens(path) == "SchemaCostError :: Overflow"
        {
            continue;
        }
        let syn::Pat::Ident(binding) = parameter else {
            return Err(Refusal::UnsupportedContext);
        };
        if binding.by_ref.is_some() || binding.subpat.is_some() {
            return Err(Refusal::UnsupportedContext);
        }
        parameters.insert(binding.ident.to_string());
    }
    let mut capture = EnvironmentCapture {
        parameters,
        locals: BTreeSet::new(),
        captures: Vec::new(),
        stats_declaration: context::coordinator_local(native, "stats")?,
        available_declaration: context::coordinator_local(native, "available")?,
        owner_declaration: context::coordinator_local(native, "owner")?,
        slot,
        fallback_expression,
        signature_source,
        refused: false,
    };
    let mut body = callback.body.clone();
    capture.visit_expr_mut(&mut body);
    if capture.refused {
        return Err(Refusal::UnsupportedContext);
    }
    let capture_occurrences_upper =
        u64::try_from(capture.captures.len()).map_err(|_error| Refusal::Overflow)?;
    Ok(CallbackEnvironment {
        identity,
        expression: tokens(callback),
        inline_operand,
        captures: capture.captures,
        capture_occurrences_upper,
    })
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum EnvironmentBound {
    NativeEntries,
    BudgetEntries,
    DebitEvents,
    ExpiryEntries {
        native_calls: u64,
        budget_calls: u64,
    },
    SourceHelper {
        function: String,
        ordinal: usize,
    },
    ScalarErrorExcluded {
        function: String,
        ordinal: usize,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct EnvironmentLifetime {
    pub environment: CallbackEnvironment,
    pub creation_upper: u64,
    pub body_upper: u64,
    pub creation_bound: EnvironmentBound,
    pub body_bound: EnvironmentBound,
    pub retirement_h_upper: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct NativeTransfer {
    pub identity: CoordinatorCallbackId,
    pub role: &'static str,
    pub representation: CoordinatorType,
    pub population_upper: u64,
    pub scope: TransferScope,
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct NativeClosureWork {
    pub environments: Vec<EnvironmentLifetime>,
    pub fallback: NativeFallback,
    pub expiry_reference: SourceCapture,
    pub expiry_call: OriginalCall,
    pub expiry_environment: CallbackEnvironment,
    pub transfers: Vec<context::CoordinatorTransfer>,
    pub extra_transfers: Vec<NativeTransfer>,
    pub own: CoordinatorOwnWork,
    pub fallback_e_upper: u64,
}

impl NativeClosureWork {
    // Read-only identity projection from the already checked Budget root.
    // This own region is BudgetEntries; the Native admitted callback keeps
    // its separate DebitEvents region and source-gate obligation.
    pub(in crate::schema_validation) fn budget_validation_call<'a>(
        &self,
        calls: &'a SourceCallCensus,
    ) -> Result<&'a OriginalCall, Refusal> {
        let function = "Budget::SchemaWorkBudget::evaluate";
        let expected: syn::Expr = syn::parse_quote!(validate());
        let expression = tokens(&expected);
        let originals = calls
            .coordinator
            .get(function)
            .ok_or(Refusal::UnsupportedContext)?;
        let mut selected = originals
            .iter()
            .filter(|call| call.expression == expression);
        let original = selected.next().ok_or(Refusal::UnsupportedContext)?;
        if selected.next().is_some()
            || original.function != function
            || original.callee != "validate"
            || original.receiver.is_some()
            || !original.arguments.is_empty()
            || originals.get(original.ordinal) != Some(original)
        {
            return Err(Refusal::UnsupportedContext);
        }
        let mut events = self.own.plan.events.iter().filter(|event| {
            event.rule == Rule::Call
                && event.site.function == function
                && event.expression == original.expression
        });
        let event = events.next().ok_or(Refusal::UnsupportedContext)?;
        let population = Population::Function(function.to_owned());
        if events.next().is_some()
            || event.population != population
            || self
                .own
                .plan
                .regions
                .iter()
                .filter(|region| region.population == population && region.parent.is_none())
                .count()
                != 1
        {
            return Err(Refusal::UnsupportedContext);
        }
        let mut bindings = self
            .own
            .populations
            .iter()
            .filter(|binding| binding.population == population);
        let binding = bindings.next().ok_or(Refusal::UnsupportedContext)?;
        if bindings.next().is_some() || binding.bound != OwnPopulationBound::BudgetEntries {
            return Err(Refusal::UnsupportedContext);
        }
        Ok(original)
    }

    pub(in crate::schema_validation) fn own_work(
        &self,
        native_entries: u64,
        budget_entries: u64,
        debit_events: u64,
    ) -> Result<WorkLedger, EventRefusal> {
        if budget_entries > native_entries || debit_events > budget_entries {
            return Err(EventRefusal::PopulationRoster);
        }
        let mut populations = BTreeMap::new();
        for binding in &self.own.populations {
            let bound = match binding.bound {
                OwnPopulationBound::NativeEntries => native_entries,
                OwnPopulationBound::BudgetEntries => budget_entries,
                OwnPopulationBound::DebitEvents => debit_events,
                OwnPopulationBound::Unresolved => {
                    return Err(EventRefusal::MissingPopulation(binding.population.clone()));
                }
            };
            if populations
                .insert(binding.population.clone(), bound)
                .is_some()
            {
                return Err(EventRefusal::PopulationRoster);
            }
        }
        self.own.plan.own_work(&populations)
    }

    pub(in crate::schema_validation) fn lifetime_h_upper(&self) -> Result<u64, Refusal> {
        self.environments
            .iter()
            .try_fold(0_u64, |sum, environment| {
                sum.checked_add(environment.retirement_h_upper)
                    .ok_or(Refusal::Overflow)
            })
    }
}

fn original_method(
    calls: &SourceCallCensus,
    expression: &syn::Expr,
) -> Result<OriginalCall, Refusal> {
    let method = context::coordinator_method(expression)?;
    let function = "Native::validate_native_parameters";
    let census = calls
        .coordinator
        .get(function)
        .ok_or(Refusal::UnsupportedContext)?;
    let mut matches = census
        .iter()
        .enumerate()
        .filter(|(_, call)| call.expression == tokens(expression));
    let (ordinal, call) = matches.next().ok_or(Refusal::UnsupportedContext)?;
    if matches.next().is_some()
        || call.function != function
        || call.ordinal != ordinal
        || method.method != call.callee.as_str()
        || call.receiver.as_deref() != Some(tokens(&method.receiver).as_str())
        || call.arguments != method.args.iter().map(tokens).collect::<Vec<_>>()
    {
        return Err(Refusal::UnsupportedContext);
    }
    Ok(call.clone())
}

fn checked_forwarding(calls: &SourceCallCensus) -> Result<(), Refusal> {
    // Existing inspect_current_formats validated the complete original
    // validate_native(&str,&Value)->Option<bool> definition before producing
    // this record. Consume that same retained owner; never parse another copy.
    let forwarding = calls
        .validation_forwarding
        .as_ref()
        .ok_or(Refusal::UnsupportedContext)?;
    if forwarding.function != "validate_native"
        || forwarding.ordinal != 0
        || forwarding.expression != "generated :: validate_native (owner , value)"
        || forwarding.callee != "generated :: validate_native"
        || forwarding.receiver.is_some()
        || forwarding
            .arguments
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            != ["owner", "value"]
    {
        return Err(Refusal::UnsupportedContext);
    }
    Ok(())
}

fn fallback(
    native: &syn::Block,
    calls: &SourceCallCensus,
    signature_source: &str,
) -> Result<NativeFallback, Refusal> {
    checked_forwarding(calls)?;
    let valid = context::coordinator_method(context::coordinator_try(
        context::coordinator_local(native, "valid")?,
    )?)?;
    let evaluation_expression = valid.receiver.as_ref();
    let evaluation = context::coordinator_method(evaluation_expression)?;
    let validation_call = original_method(calls, evaluation_expression)?;
    let Some(syn::Expr::Closure(validation)) = evaluation.args.get(2) else {
        return Err(Refusal::UnsupportedContext);
    };
    let syn::Expr::Block(validation_body) = validation.body.as_ref() else {
        return Err(Refusal::UnsupportedContext);
    };
    let [syn::Stmt::Expr(expression, None)] = validation_body.block.stmts.as_slice() else {
        return Err(Refusal::UnsupportedContext);
    };
    let call = original_method(calls, expression)?;
    let callback = context::coordinator_callback(context::coordinator_method(expression)?)?;
    if !callback.inputs.is_empty() {
        return Err(Refusal::UnsupportedContext);
    }
    let identity = CoordinatorCallbackId {
        function: call.function.clone(),
        ordinal: call.ordinal,
        argument: 0,
    };
    let operand = format!(
        "I_t(callback:{}#{}:arg0)",
        identity.function, identity.ordinal
    );
    let environment = source_environment(
        callback,
        identity.clone(),
        operand,
        native,
        EnvironmentSlot::NativeFallback,
        None,
        signature_source,
    )?;
    Ok(NativeFallback {
        call,
        validation_callback: CoordinatorCallbackId {
            function: validation_call.function,
            ordinal: validation_call.ordinal,
            argument: 2,
        },
        validation_expression: tokens(validation),
        callback: identity,
        callback_expression: tokens(callback),
        stage: context::CoordinatorStage::Admitted,
        signature: CoordinatorSignature {
            receiver: CoordinatorType::named("Option<bool>"),
            arguments: Vec::new(),
            result: CoordinatorType::named("bool"),
        },
        environment,
    })
}

fn lifetime(
    environment: CallbackEnvironment,
    creation_upper: u64,
    body_upper: u64,
    creation_bound: EnvironmentBound,
    body_bound: EnvironmentBound,
) -> Result<EnvironmentLifetime, Refusal> {
    // Approved struct shell (1+f)*H plus f scalar/reference child leaves.
    // Captured places conservatively bound fields; no pointee is retired.
    let fields = environment.capture_occurrences_upper;
    let h = fields
        .checked_add(1)
        .and_then(|shell| shell.checked_add(fields))
        .and_then(|coefficient| coefficient.checked_mul(creation_upper))
        .ok_or(Refusal::Overflow)?;
    environment.inline_storage_upper()?;
    Ok(EnvironmentLifetime {
        environment,
        creation_upper,
        body_upper,
        creation_bound,
        body_bound,
        retirement_h_upper: h,
    })
}

fn adapter_environments(
    work: &CoordinatorWork,
    source: &CoordinatorSources,
    native: &syn::Block,
    entries: u64,
) -> Result<Vec<EnvironmentLifetime>, Refusal> {
    let policy = source.native_policy()?.expression;
    let budget = context::retained_budget_evaluate(source.definitions())?;
    let cost = context::coordinator_local(native, "cost")?;
    let expressions = [
        context::coordinator_try(context::coordinator_local(native, "stats")?)?,
        context::coordinator_method(policy)?.receiver.as_ref(),
        policy,
        context::coordinator_method(cost)?.receiver.as_ref(),
        context::coordinator_try(context::coordinator_local(native, "valid")?)?,
        context::coordinator_try(context::coordinator_local(budget, "cost")?)?,
    ];
    let mut environments = Vec::new();
    for expression in expressions {
        let mut candidates = work.projection.sites.iter().filter(|site| {
            site.helper == CoordinatorHelper::FixedShell
                && site.call.expression == tokens(expression)
        });
        let site = candidates.next().ok_or(Refusal::UnsupportedContext)?;
        if candidates.next().is_some() {
            return Err(Refusal::UnsupportedContext);
        }
        let matched = site.callback.as_ref().ok_or(Refusal::UnsupportedContext)?;
        let callback = context::coordinator_callback(context::coordinator_method(expression)?)?;
        if matched.expression != tokens(callback) {
            return Err(Refusal::UnsupportedContext);
        }
        let environment = source_environment(
            callback,
            matched.identity.clone(),
            matched.environment_operand.clone(),
            native,
            EnvironmentSlot::Adapter,
            None,
            &tokens(&source.native_policy()?.function.sig),
        )?;
        let axis = if matched.identity.function == "Budget::SchemaWorkBudget::evaluate" {
            EnvironmentBound::BudgetEntries
        } else {
            EnvironmentBound::NativeEntries
        };
        environments.push(lifetime(environment, entries, entries, axis.clone(), axis)?);
    }
    Ok(environments)
}

fn full_own(
    work: &CoordinatorWork,
    fallback: &NativeFallback,
) -> Result<CoordinatorOwnWork, Refusal> {
    let partial = work
        .own
        .as_ref()
        .map_err(|_error| Refusal::UnsupportedContext)?;
    let mut populations = partial.populations.clone();
    let mut validation = None;
    for region in &partial.plan.regions {
        if region.expression == fallback.validation_expression
            && matches!(&region.population, Population::Callback(site)
                if site.function == fallback.call.function)
            && validation.replace(region.population.clone()).is_some()
        {
            return Err(Refusal::UnsupportedContext);
        }
    }
    let parent = validation.ok_or(Refusal::UnsupportedContext)?;
    let mut selected = None;
    for region in &partial.plan.regions {
        if region.expression == fallback.callback_expression
            && region.parent.as_ref() == Some(&parent)
            && selected.replace(region.population.clone()).is_some()
        {
            return Err(Refusal::UnsupportedContext);
        }
    }
    let fallback_population = selected.ok_or(Refusal::UnsupportedContext)?;
    let binding = populations
        .iter_mut()
        .find(|binding| binding.population == fallback_population)
        .ok_or(Refusal::UnsupportedContext)?;
    if binding.bound != OwnPopulationBound::Unresolved {
        return Err(Refusal::UnsupportedContext);
    }
    binding.bound = OwnPopulationBound::DebitEvents;
    Ok(CoordinatorOwnWork {
        plan: partial.plan.clone(),
        populations,
    })
}

fn all_environments(
    work: &CoordinatorWork,
    source: &CoordinatorSources,
    calls: &SourceCallCensus,
    native: &syn::Block,
    fallback: &NativeFallback,
    entries: u64,
) -> Result<Vec<EnvironmentLifetime>, Refusal> {
    let mut environments = adapter_environments(work, source, native, entries)?;
    let function = source.native_policy()?.function;
    let signature_source = tokens(&function.sig);
    let valid = context::coordinator_method(context::coordinator_try(
        context::coordinator_local(native, "valid")?,
    )?)?;
    let evaluation = context::coordinator_method(&valid.receiver)?;
    let Some(syn::Expr::Closure(validation)) = evaluation.args.get(2) else {
        return Err(Refusal::UnsupportedContext);
    };
    let validation_env = source_environment(
        validation,
        fallback.validation_callback.clone(),
        format!(
            "I_t(callback:{}#{}:arg2)",
            fallback.validation_callback.function, fallback.validation_callback.ordinal
        ),
        native,
        EnvironmentSlot::NativeValidation,
        Some(&fallback.callback_expression),
        &signature_source,
    )?;
    environments.push(lifetime(
        validation_env,
        entries,
        entries,
        EnvironmentBound::NativeEntries,
        EnvironmentBound::DebitEvents,
    )?);
    environments.push(lifetime(
        fallback.environment.clone(),
        entries,
        entries,
        EnvironmentBound::DebitEvents,
        EnvironmentBound::DebitEvents,
    )?);
    environments.extend(preflight_environments(work, source, calls, native)?);
    Ok(environments)
}

fn preflight_environments(
    work: &CoordinatorWork,
    source: &CoordinatorSources,
    calls: &SourceCallCensus,
    native: &syn::Block,
) -> Result<Vec<EnvironmentLifetime>, Refusal> {
    let mut environments = Vec::new();
    if let Some(preflight) = &work.preflight {
        for syntax in super::preflight::callback_environments(source, calls, preflight)? {
            let identity = CoordinatorCallbackId {
                function: syntax.function,
                ordinal: syntax.ordinal,
                argument: 0,
            };
            let environment = source_environment(
                &syntax.callback,
                identity,
                syntax.inline_operand,
                native,
                EnvironmentSlot::Preflight,
                None,
                &syntax.declaration,
            )?;
            let creation = EnvironmentBound::SourceHelper {
                function: environment.identity.function.clone(),
                ordinal: environment.identity.ordinal,
            };
            let body = if syntax.body_upper == 0 && syntax.excluded {
                EnvironmentBound::ScalarErrorExcluded {
                    function: environment.identity.function.clone(),
                    ordinal: environment.identity.ordinal,
                }
            } else {
                creation.clone()
            };
            environments.push(lifetime(
                environment,
                syntax.creation_upper,
                syntax.body_upper,
                creation,
                body,
            )?);
        }
    }
    Ok(environments)
}

fn resolved_transfers(
    work: &CoordinatorWork,
    environments: &[EnvironmentLifetime],
) -> Result<Vec<context::CoordinatorTransfer>, Refusal> {
    let mut transfers = work.transfers.clone();
    for transfer in &mut transfers {
        if transfer.port == TransferPort::CallbackEnvironment {
            let matched = environments
                .iter()
                .find(|profile| {
                    profile.environment.identity.function == transfer.function
                        && profile.environment.identity.ordinal == transfer.ordinal
                        && profile.environment.identity.argument == 0
                })
                .ok_or(Refusal::UnsupportedContext)?;
            if transfer.representation.inline_operand != matched.environment.inline_operand {
                return Err(Refusal::UnsupportedContext);
            }
            transfer.scope = TransferScope::ApprovedFixedProtocol;
        }
    }
    Ok(transfers)
}

fn expiry_borrows(caller: &syn::ItemFn) -> Result<Vec<SourceCapture>, Refusal> {
    // The complete caller recipe binds the imported borrowed signature and
    // this exact Clock/deadline expression. Borrowed roots bound its precise
    // place captures; neither context nor deadline pointees are copied/dropped.
    let mut signature = BTreeMap::new();
    for input in &caller.sig.inputs {
        let syn::FnArg::Typed(parameter) = input else {
            return Err(Refusal::UnsupportedContext);
        };
        let syn::Pat::Ident(binding) = parameter.pat.as_ref() else {
            return Err(Refusal::UnsupportedContext);
        };
        signature.insert(binding.ident.to_string(), tokens(&parameter.ty));
    }
    if signature.get("ctx").map(String::as_str) != Some("& AuctionContext < '_ >")
        || signature.get("tmax").map(String::as_str) != Some("& TmaxResolution")
    {
        return Err(Refusal::UnsupportedContext);
    }
    let declaration = tokens(&caller.sig);
    Ok(vec![
        SourceCapture {
            place: "ctx".to_owned(),
            payload_type: "&AuctionContext<'_>",
            access: CaptureAccess::SharedBorrow,
            declaration: declaration.clone(),
        },
        SourceCapture {
            place: "tmax".to_owned(),
            payload_type: "&TmaxResolution",
            access: CaptureAccess::SharedBorrow,
            declaration,
        },
    ])
}

fn expiry_environment(
    source: &CoordinatorSources,
    calls: &SourceCallCensus,
) -> Result<(OriginalCall, CallbackEnvironment), Refusal> {
    let caller = source.checked_exchange_admit()?;
    let function = "ExchangeSchema::admit";
    let originals = calls
        .coordinator
        .get(function)
        .ok_or(Refusal::UnsupportedContext)?;
    let mut candidates = originals
        .iter()
        .filter(|call| call.callee == "validate_native_parameters");
    let call = candidates.next().ok_or(Refusal::UnsupportedContext)?;
    if candidates.next().is_some() {
        return Err(Refusal::UnsupportedContext);
    }
    let expression =
        super::preflight::source_call_expression(&caller.block, originals, function, call.ordinal)?;
    let syn::Expr::Call(invocation) = expression else {
        return Err(Refusal::UnsupportedContext);
    };
    let Some(syn::Expr::Closure(callback)) = invocation.args.get(3) else {
        return Err(Refusal::UnsupportedContext);
    };
    if callback.capture.is_some()
        || callback.asyncness.is_some()
        || callback.constness.is_some()
        || !callback.inputs.is_empty()
    {
        return Err(Refusal::UnsupportedContext);
    }
    let captures = expiry_borrows(caller)?;
    let identity = CoordinatorCallbackId {
        function: function.to_owned(),
        ordinal: call.ordinal,
        argument: 3,
    };
    let inline_operand = format!(
        "I_t(callback:{}#{}:arg3)",
        identity.function, identity.ordinal
    );
    Ok((
        call.clone(),
        CallbackEnvironment {
            identity,
            expression: tokens(callback),
            inline_operand,
            captures,
            capture_occurrences_upper: 2,
        },
    ))
}

fn expiry_body_bound(
    source: &CoordinatorSources,
    calls: &SourceCallCensus,
    entries: u64,
) -> Result<(u64, EnvironmentBound), Refusal> {
    let native = source.native_policy()?.function;
    let budget = context::retained_budget_evaluate(source.definitions())?;
    let mut counts = Vec::new();
    for (function, body, callee) in [
        (
            "Native::validate_native_parameters",
            native.block.as_ref(),
            "expired",
        ),
        ("Budget::SchemaWorkBudget::evaluate", budget, "is_expired"),
    ] {
        let originals = calls
            .coordinator
            .get(function)
            .ok_or(Refusal::UnsupportedContext)?;
        super::preflight::source_call_expression(body, originals, function, 0)?;
        let mut count = 0_u64;
        for call in originals {
            if call.callee == callee && call.receiver.is_none() && call.arguments.is_empty() {
                count = count.checked_add(1).ok_or(Refusal::Overflow)?;
            }
        }
        counts.push(count);
    }
    let [native_calls, budget_calls] = counts.as_slice() else {
        return Err(Refusal::UnsupportedContext);
    };
    let total = native_calls
        .checked_add(*budget_calls)
        .and_then(|count| count.checked_mul(entries))
        .ok_or(Refusal::Overflow)?;
    Ok((
        total,
        EnvironmentBound::ExpiryEntries {
            native_calls: *native_calls,
            budget_calls: *budget_calls,
        },
    ))
}

fn additional_transfers(
    fallback: &NativeFallback,
    expiry: &CallbackEnvironment,
    entries: u64,
) -> Vec<NativeTransfer> {
    vec![
        NativeTransfer {
            identity: expiry.identity.clone(),
            role: "borrowed expiry caller environment",
            representation: CoordinatorType {
                rust_type: "source-selected closure environment",
                inline_operand: expiry.inline_operand.clone(),
            },
            population_upper: entries,
            scope: TransferScope::ApprovedFixedProtocol,
        },
        NativeTransfer {
            identity: fallback.validation_callback.clone(),
            role: "validation environment",
            representation: CoordinatorType {
                rust_type: "source-selected closure environment",
                inline_operand: format!(
                    "I_t(callback:{}#{}:arg2)",
                    fallback.validation_callback.function, fallback.validation_callback.ordinal
                ),
            },
            population_upper: entries,
            scope: TransferScope::ApprovedFixedProtocol,
        },
        NativeTransfer {
            identity: fallback.callback.clone(),
            role: "fallback environment",
            representation: CoordinatorType {
                rust_type: "source-selected closure environment",
                inline_operand: fallback.environment.inline_operand.clone(),
            },
            population_upper: entries,
            scope: TransferScope::ApprovedFixedProtocol,
        },
        NativeTransfer {
            identity: fallback.callback.clone(),
            role: "fallback receiver",
            representation: CoordinatorType::named("Option<bool>"),
            population_upper: entries,
            scope: TransferScope::ApprovedFixedProtocol,
        },
        NativeTransfer {
            identity: fallback.callback.clone(),
            role: "fallback result / callback result",
            representation: CoordinatorType::named("bool"),
            population_upper: entries,
            scope: TransferScope::ApprovedFixedProtocol,
        },
    ]
}

pub(super) fn inspect(
    work: &CoordinatorWork,
    source: &CoordinatorSources,
    calls: &SourceCallCensus,
    entries: u64,
) -> Result<NativeClosureWork, Refusal> {
    if work.projection != source.native_budget_profiles(&calls.coordinator, entries)? {
        return Err(Refusal::UnsupportedContext);
    }
    let function = source.native_policy()?.function;
    let native = context::coordinator_native_block(function)?;
    let signature_source = tokens(&function.sig);
    let fallback = fallback(native, calls, &signature_source)?;
    let mut environments = all_environments(work, source, calls, native, &fallback, entries)?;
    let (expiry_call, expiry_environment) = expiry_environment(source, calls)?;
    let (expiry_entries, expiry_bound) = expiry_body_bound(source, calls, entries)?;
    environments.push(lifetime(
        expiry_environment.clone(),
        entries,
        expiry_entries,
        EnvironmentBound::NativeEntries,
        expiry_bound,
    )?);
    let valid = context::coordinator_method(context::coordinator_try(
        context::coordinator_local(native, "valid")?,
    )?)?;
    let evaluation = context::coordinator_method(&valid.receiver)?;
    let expiry = evaluation.args.get(1).ok_or(Refusal::UnsupportedContext)?;
    if tokens(expiry) != "& mut expired" {
        return Err(Refusal::UnsupportedContext);
    }
    let expiry_reference = SourceCapture {
        place: tokens(expiry),
        payload_type: "F: FnMut()->bool",
        access: CaptureAccess::MutableBorrow,
        declaration: tokens(&function.sig),
    };
    let own = full_own(work, &fallback)?;

    let transfers = resolved_transfers(work, &environments)?;
    let extra_transfers = additional_transfers(&fallback, &expiry_environment, entries);
    Ok(NativeClosureWork {
        environments,
        fallback,
        expiry_reference,
        expiry_call,
        expiry_environment,
        transfers,
        extra_transfers,
        own,
        fallback_e_upper: entries,
    })
}

#[cfg(test)]
pub(super) mod tests {
    use super::context::{coordinator_callback, coordinator_method, coordinator_native_block};
    use super::{
        CaptureAccess, CoordinatorCallbackId, EnvironmentBound, EnvironmentSlot, inspect,
        source_environment,
    };
    use crate::schema_validation::operations;
    use crate::schema_validation::operations::source_syntax::{OriginalCall, tokens};
    use crate::schema_validation::work::{
        self, CoordinatorSources, SourceCallCensus, TransferScope,
    };
    use syn::token::Move;

    pub(in crate::schema_validation::work) fn assert_native_closures(
        source: &CoordinatorSources,
        calls: &SourceCallCensus,
    ) {
        let checked = operations::inspect_current_formats(work::FORMATS).unwrap();
        let prepared = SourceCallCensus {
            coordinator: calls.coordinator.clone(),
            forwarding: calls.forwarding.clone(),
            validation_forwarding: Some(checked.validation_forwarding.unwrap()),
            ..SourceCallCensus::default()
        };
        for (entries, h) in [(0, 0), (1, 23)] {
            assert_native_closure_instance(source, &prepared, entries, h);
        }
        let missing_calls = SourceCallCensus {
            validation_forwarding: None,
            ..prepared
        };
        let missing = work::native_budget_work(source, &missing_calls, 0).unwrap();
        assert_eq!(
            inspect(&missing, source, &missing_calls, 0).err(),
            Some(work::Refusal::UnsupportedContext)
        );
        assert_native_closure_drifts(source, calls);
    }

    fn assert_budget_validation_call(
        native: &mut super::NativeClosureWork,
        calls: &SourceCallCensus,
    ) {
        enum Change {
            Missing,
            Duplicate,
            Ordinal,
            Expression,
        }
        let original = native.budget_validation_call(calls).unwrap().clone();
        assert_eq!(original.callee, "validate");
        assert!(original.receiver.is_none());
        assert!(original.arguments.is_empty());
        for change in [
            Change::Missing,
            Change::Duplicate,
            Change::Ordinal,
            Change::Expression,
        ] {
            let mut changed = SourceCallCensus {
                coordinator: calls.coordinator.clone(),
                ..SourceCallCensus::default()
            };
            let entries = changed.coordinator.get_mut(&original.function).unwrap();
            assert_eq!(entries.get(original.ordinal), Some(&original));
            match change {
                Change::Missing => {
                    assert_eq!(entries.remove(original.ordinal), original);
                }
                Change::Duplicate => entries.push(original.clone()),
                Change::Ordinal => entries[original.ordinal].ordinal = usize::MAX,
                Change::Expression => entries[original.ordinal]
                    .expression
                    .push_str(" wrong_expression"),
            }
            assert_eq!(
                native.budget_validation_call(&changed),
                Err(work::Refusal::UnsupportedContext)
            );
        }
        let population = super::Population::Function(original.function.clone());
        let binding = native
            .own
            .populations
            .iter_mut()
            .find(|binding| binding.population == population)
            .unwrap();
        let before = binding.bound;
        assert_eq!(before, super::OwnPopulationBound::BudgetEntries);
        binding.bound = super::OwnPopulationBound::NativeEntries;
        assert_eq!(
            native.budget_validation_call(calls),
            Err(work::Refusal::UnsupportedContext)
        );
        native
            .own
            .populations
            .iter_mut()
            .find(|candidate| candidate.population == population)
            .unwrap()
            .bound = before;
        assert_eq!(native.budget_validation_call(calls), Ok(&original));
    }

    fn assert_native_closure_instance(
        source: &CoordinatorSources,
        calls: &SourceCallCensus,
        entries: u64,
        h: u64,
    ) {
        let partial = work::native_budget_work(source, calls, entries).unwrap();
        let mut full = inspect(&partial, source, calls, entries).unwrap();
        assert_budget_validation_call(&mut full, calls);
        assert_eq!(partial.effects.len(), 20);
        assert_eq!(full.environments.len(), 9);
        assert_eq!(full.transfers.len(), 51);
        assert_eq!(full.extra_transfers.len(), 5);
        assert_eq!(full.lifetime_h_upper(), Ok(h));
        assert_eq!(full.fallback_e_upper, entries);
        assert_eq!(full.expiry_environment.capture_occurrences_upper, 2);
        assert!(full.environments.iter().any(|profile| profile.body_bound
            == (EnvironmentBound::ExpiryEntries {
                native_calls: 2,
                budget_calls: 1
            })
            && profile.body_upper == entries.checked_mul(3).unwrap()));
        assert_eq!(full.fallback.stage, work::CoordinatorStage::Admitted);
        assert_eq!(full.fallback.environment.capture_occurrences_upper, 1);
        let capture = &full.fallback.environment.captures[0];
        assert_eq!(capture.place, "available");
        assert_eq!(capture.payload_type, "bool");
        assert_eq!(capture.access, CaptureAccess::MutableBorrow);
        let mut caps = full
            .environments
            .iter()
            .map(|profile| profile.environment.inline_storage_upper().unwrap())
            .collect::<Vec<_>>();
        caps.sort_unstable();
        assert_eq!(caps, [128, 128, 128, 128, 128, 256, 256, 384, 512]);
        assert!(
            full.environments
                .iter()
                .any(
                    |profile| profile.creation_bound == EnvironmentBound::NativeEntries
                        && profile.body_bound == EnvironmentBound::DebitEvents
                        && profile.environment.capture_occurrences_upper == 3
                )
        );
        assert!(
            full.transfers
                .iter()
                .all(|entry| entry.scope == TransferScope::ApprovedFixedProtocol)
        );
        assert_eq!(
            full.own
                .populations
                .iter()
                .filter(|binding| binding.bound == work::OwnPopulationBound::Unresolved)
                .count(),
            0
        );
        full.own_work(entries, entries, entries).unwrap();
        assert_eq!(
            full.own_work(0, 1, 0).err(),
            Some(super::EventRefusal::PopulationRoster)
        );
        assert_eq!(
            full.own_work(1, 0, 1).err(),
            Some(super::EventRefusal::PopulationRoster)
        );
        assert_eq!(
            partial
                .own
                .as_ref()
                .unwrap()
                .populations
                .iter()
                .filter(|binding| binding.bound == work::OwnPopulationBound::Unresolved)
                .count(),
            1
        );
    }
    fn assert_native_closure_drifts(source: &CoordinatorSources, calls: &SourceCallCensus) {
        type Edit = fn(&mut OriginalCall);
        let checked = operations::inspect_current_formats(work::FORMATS).unwrap();
        let original = checked.validation_forwarding.unwrap();
        let controls: [Edit; 6] = [
            |call| call.function.push_str("_other"),
            |call| call.ordinal = 1,
            |call| call.expression.push('x'),
            |call| call.callee.push_str("_other"),
            |call| call.receiver = Some("other".to_owned()),
            |call| call.arguments[0] = "other".to_owned(),
        ];
        for edit in controls {
            let mut prepared = SourceCallCensus {
                coordinator: calls.coordinator.clone(),
                validation_forwarding: Some(original.clone()),
                ..SourceCallCensus::default()
            };
            edit(prepared.validation_forwarding.as_mut().unwrap());
            let partial = work::native_budget_work(source, &prepared, 0).unwrap();
            assert_eq!(
                inspect(&partial, source, &prepared, 0).err(),
                Some(work::Refusal::UnsupportedContext)
            );
        }
        assert_native_capture_drifts(source);
    }

    fn assert_native_capture_drifts(source: &CoordinatorSources) {
        let policy = source.native_policy().unwrap();
        let native = coordinator_native_block(policy.function).unwrap();
        let first = coordinator_method(policy.expression)
            .unwrap()
            .receiver
            .as_ref();
        let callback = coordinator_callback(coordinator_method(first).unwrap()).unwrap();
        let identity = CoordinatorCallbackId {
            function: "Native::validate_native_parameters".to_owned(),
            ordinal: 0,
            argument: 0,
        };
        let signature = tokens(&policy.function.sig);
        for modified in [
            {
                let mut changed = callback.clone();
                changed.capture = Some(Move::default());
                changed
            },
            {
                let mut changed = callback.clone();
                changed.body = Box::new(syn::parse_quote!(stats.serialized_bytes));
                changed
            },
        ] {
            assert_eq!(
                source_environment(
                    &modified,
                    identity.clone(),
                    "I_callback".to_owned(),
                    native,
                    EnvironmentSlot::Adapter,
                    None,
                    &signature
                )
                .err(),
                Some(work::Refusal::UnsupportedContext)
            );
        }
        let valid = source_environment(
            callback,
            identity,
            "I_callback".to_owned(),
            native,
            EnvironmentSlot::Adapter,
            None,
            &signature,
        )
        .unwrap();
        let mut overflow = valid;
        overflow.capture_occurrences_upper = u64::MAX;
        assert_eq!(
            overflow.inline_storage_upper(),
            Err(work::Refusal::Overflow)
        );
    }
}
