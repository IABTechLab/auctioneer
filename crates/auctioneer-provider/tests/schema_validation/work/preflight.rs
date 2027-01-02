//! Source-bound Input/Counter contributions to the existing attempted Work.
//! S1/S2 price the selected serializer, not these source bodies or helpers.
//! Target inline layouts remain named operands, including inactive owning Err.

use super::context::{
    CoordinatorEffect, CoordinatorHelper, CoordinatorProjection, CoordinatorRole,
    CoordinatorSources, CoordinatorType, CoordinatorWork, TransferScope,
};
use super::histories::SourceCallCensus;
use super::partition::IteratorCollection;
use super::source_events::{self, Plan, Population, Profiles, TestProfile};
use super::{Refusal, ScalarSourceDisposition, SourceRole, scalar_source_dispositions};
use crate::schema_validation::operations::{
    WorkLedger,
    premises::{CurrentPremiseObservation, Premise, ScalarPrefixWork},
    source_syntax::{OriginalCall, tokens},
};
use std::collections::BTreeMap;
use syn::visit_mut::{self, VisitMut};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct Signature {
    pub receiver: Option<CoordinatorType>,
    pub arguments: Vec<CoordinatorType>,
    pub result: CoordinatorType,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct Callback {
    pub argument: usize,
    pub expression: String,
    pub input: CoordinatorType,
    pub output: CoordinatorType,
    pub entries_upper: u64,
    pub exclusion: Option<&'static str>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct HelperSite {
    pub source: OriginalCall,
    pub effect: CoordinatorEffect,
    pub signature: Signature,
    pub callback: Option<Callback>,
    pub residual: Option<(CoordinatorType, CoordinatorType)>,
    // ScalarOk permits only the active Ok execution, not an owning-error price.
    pub successful_scalar_only: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct Transfer {
    pub function: String,
    pub ordinal: usize,
    pub port: &'static str,
    pub representation: CoordinatorType,
    pub population_upper: u64,
    pub scope: TransferScope,
    pub covered_by: Vec<CoordinatorRole>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct IteratorPrefix {
    pub source: source_events::Site,
    pub collection: IteratorCollection,
    pub traversals_upper: u64,
    pub successful_upper: u64,
    pub terminal_upper: u64,
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct PreflightWork {
    pub scalar: ScalarPrefixWork,
    pub sites: Vec<HelperSite>,
    pub transfers: Vec<Transfer>,
    pub own: Plan,
    pub populations: BTreeMap<Population, u64>,
    pub iterators: Vec<IteratorPrefix>,
    pub excluded_callbacks: Vec<(Population, &'static str)>,
}

struct SourceCall {
    expression: syn::Expr,
    propagation: Option<syn::Expr>,
}

#[derive(Default)]
struct CallExpressions {
    calls: Vec<SourceCall>,
}

impl VisitMut for CallExpressions {
    fn visit_expr_call_mut(&mut self, i: &mut syn::ExprCall) {
        self.calls.push(SourceCall {
            expression: syn::Expr::Call(i.clone()),
            propagation: None,
        });
        visit_mut::visit_expr_call_mut(self, i);
    }

    fn visit_expr_method_call_mut(&mut self, i: &mut syn::ExprMethodCall) {
        self.calls.push(SourceCall {
            expression: syn::Expr::MethodCall(i.clone()),
            propagation: None,
        });
        visit_mut::visit_expr_method_call_mut(self, i);
    }

    fn visit_expr_try_mut(&mut self, i: &mut syn::ExprTry) {
        let ordinal = self.calls.len();
        self.visit_expr_mut(&mut i.expr);
        if let Some(call) = self.calls.get_mut(ordinal) {
            call.propagation = Some(syn::Expr::Try(i.clone()));
        }
    }

    fn visit_item_mut(&mut self, _item: &mut syn::Item) {}
}

#[derive(Clone, Copy)]
enum Kind {
    Primitive,
    Adapter,
    Propagation,
}

#[derive(Clone, Copy)]
struct Spec {
    ordinal: usize,
    kind: Kind,
    receiver: Option<&'static str>,
    arguments: &'static [&'static str],
    result: &'static str,
    callback: Option<(&'static str, &'static str, bool)>,
    residual: Option<(&'static str, &'static str)>,
    scalar_ok: bool,
}

fn primitive(
    ordinal: usize,
    receiver: Option<&'static str>,
    arguments: &'static [&'static str],
    result: &'static str,
) -> Spec {
    Spec {
        ordinal,
        kind: Kind::Primitive,
        receiver,
        arguments,
        result,
        callback: None,
        residual: None,
        scalar_ok: false,
    }
}

fn adapter(
    ordinal: usize,
    receiver: &'static str,
    arguments: &'static [&'static str],
    result: &'static str,
    callback: Option<(&'static str, &'static str, bool)>,
    scalar_ok: bool,
) -> Spec {
    Spec {
        ordinal,
        kind: Kind::Adapter,
        receiver: Some(receiver),
        arguments,
        result,
        callback,
        residual: None,
        scalar_ok,
    }
}

fn propagation(
    ordinal: usize,
    source: &'static str,
    value: &'static str,
    residual: &'static str,
    destination: &'static str,
    scalar_ok: bool,
) -> Spec {
    Spec {
        ordinal,
        kind: Kind::Propagation,
        receiver: Some(source),
        arguments: &[],
        result: value,
        callback: None,
        residual: Some((residual, destination)),
        scalar_ok,
    }
}

fn input_specs(function: &str) -> Result<Vec<Spec>, Refusal> {
    let unit = "Result<(),SchemaInputError>";
    let residual = "Result<core::convert::Infallible,SchemaInputError>";
    let specs = match function {
        "Input::measure_schema_input" => vec![propagation(
            1,
            unit,
            "()",
            residual,
            "Result<SchemaInputStats,SchemaInputError>",
            false,
        )],
        "Input::InputMeasurement::charge_bytes" | "Input::InputMeasurement::charge_node" => vec![
            adapter(
                0,
                "Option<u64>",
                &["SchemaInputError"],
                "Result<u64,SchemaInputError>",
                None,
                false,
            ),
            primitive(1, Some("u64"), &["u64"], "Option<u64>"),
            propagation(
                0,
                "Result<u64,SchemaInputError>",
                "u64",
                residual,
                unit,
                false,
            ),
        ],
        "Input::InputMeasurement::check_string_len" => check_string_specs(),
        "Input::InputMeasurement::charge_string" => vec![
            propagation(0, unit, "()", residual, unit, false),
            primitive(1, Some("&str"), &[], "usize"),
            adapter(
                2,
                "Result<u64,serde_json::Error>",
                &[],
                "Result<u64,SchemaInputError>",
                Some(("serde_json::Error", "SchemaInputError", true)),
                true,
            ),
            propagation(
                2,
                "Result<u64,SchemaInputError>",
                "u64",
                residual,
                unit,
                true,
            ),
        ],
        "Input::InputMeasurement::enter_container" => vec![
            adapter(
                0,
                "Option<u32>",
                &["SchemaInputError"],
                "Result<u32,SchemaInputError>",
                None,
                false,
            ),
            primitive(1, Some("u32"), &["u32"], "Option<u32>"),
            propagation(
                0,
                "Result<u32,SchemaInputError>",
                "u32",
                residual,
                unit,
                false,
            ),
            primitive(3, Some("u32"), &["u32"], "u32"),
            propagation(
                4,
                unit,
                "()",
                residual,
                "Result<u32,SchemaInputError>",
                false,
            ),
        ],
        "Input::InputMeasurement::visit" => visit_specs(unit, residual),
        _ => return Err(Refusal::UnsupportedContext),
    };
    Ok(specs)
}

fn visit_specs(unit: &'static str, residual: &'static str) -> Vec<Spec> {
    let mut rows = Vec::new();
    for ordinal in [0, 2, 3, 6, 7, 8, 9, 10] {
        rows.push(propagation(ordinal, unit, "()", residual, unit, false));
    }
    for ordinal in [1, 5] {
        rows.push(propagation(
            ordinal,
            "Result<u32,SchemaInputError>",
            "u32",
            residual,
            unit,
            false,
        ));
    }
    rows.push(adapter(
        13,
        "Result<u64,serde_json::Error>",
        &[],
        "Result<u64,SchemaInputError>",
        Some(("serde_json::Error", "SchemaInputError", true)),
        true,
    ));
    rows.push(propagation(
        13,
        "Result<u64,SchemaInputError>",
        "u64",
        residual,
        unit,
        true,
    ));
    rows
}

fn check_string_specs() -> Vec<Spec> {
    let unit = "Result<(),SchemaInputError>";
    let residual = "Result<core::convert::Infallible,SchemaInputError>";
    vec![
        adapter(
            0,
            "Option<u64>",
            &["SchemaInputError"],
            "Result<u64,SchemaInputError>",
            None,
            false,
        ),
        adapter(
            1,
            "Option<u64>",
            &[],
            "Option<u64>",
            Some(("u64", "Option<u64>", false)),
            false,
        ),
        adapter(
            2,
            "Result<u64,core::num::TryFromIntError>",
            &[],
            "Option<u64>",
            None,
            false,
        ),
        primitive(
            3,
            None,
            &["usize"],
            "Result<u64,core::num::TryFromIntError>",
        ),
        primitive(4, Some("u64"), &["u64"], "Option<u64>"),
        propagation(
            0,
            "Result<u64,SchemaInputError>",
            "u64",
            residual,
            unit,
            false,
        ),
        adapter(
            5,
            "Option<u64>",
            &["SchemaInputError"],
            "Result<u64,SchemaInputError>",
            None,
            false,
        ),
        primitive(6, Some("u64"), &["u64"], "Option<u64>"),
        propagation(
            5,
            "Result<u64,SchemaInputError>",
            "u64",
            residual,
            unit,
            false,
        ),
    ]
}

fn counter_specs(function: &str) -> Result<Vec<Spec>, Refusal> {
    match function {
        "JsonSize::serialized_json_bytes" => Ok(vec![
            primitive(0, None, &[], "Counter"),
            propagation(
                1,
                "Result<(),serde_json::Error>",
                "()",
                "Result<core::convert::Infallible,serde_json::Error>",
                "Result<u64,serde_json::Error>",
                true,
            ),
        ]),
        "JsonSize::Counter::write" => Ok(vec![
            adapter(
                0,
                "Option<u64>",
                &[],
                "Result<u64,std::io::Error>",
                Some(("()", "std::io::Error", true)),
                true,
            ),
            adapter(
                1,
                "Option<u64>",
                &[],
                "Option<u64>",
                Some(("u64", "Option<u64>", false)),
                false,
            ),
            adapter(
                2,
                "Result<u64,core::num::TryFromIntError>",
                &[],
                "Option<u64>",
                None,
                false,
            ),
            primitive(
                3,
                None,
                &["usize"],
                "Result<u64,core::num::TryFromIntError>",
            ),
            primitive(4, Some("&[u8]"), &[], "usize"),
            primitive(5, Some("u64"), &["u64"], "Option<u64>"),
            primitive(8, Some("&[u8]"), &[], "usize"),
            propagation(
                0,
                "Result<u64,std::io::Error>",
                "u64",
                "Result<core::convert::Infallible,std::io::Error>",
                "Result<usize,std::io::Error>",
                true,
            ),
        ]),
        "JsonSize::Counter::flush" => Ok(Vec::new()),
        _ => Err(Refusal::UnsupportedContext),
    }
}

fn source_body<'a>(
    definitions: &'a [(SourceRole, syn::Item)],
    role: SourceRole,
    owner: Option<&str>,
    name: &str,
) -> Result<&'a syn::Block, Refusal> {
    let mut bodies = Vec::new();
    for (unit, item) in definitions {
        if *unit != role {
            continue;
        }
        if owner.is_none()
            && let syn::Item::Fn(function) = item
            && function.sig.ident == name
        {
            bodies.push(function.block.as_ref());
        }
        if let Some(expected) = owner
            && let syn::Item::Impl(implementation) = item
            && tokens(&implementation.self_ty) == expected
        {
            for member in &implementation.items {
                if let syn::ImplItem::Fn(function) = member
                    && function.sig.ident == name
                {
                    bodies.push(&function.block);
                }
            }
        }
    }
    match bodies.as_slice() {
        [body] => Ok(*body),
        [] | [_, _, ..] => Err(Refusal::UnsupportedContext),
    }
}

fn checked_calls(
    body: &syn::Block,
    originals: &[OriginalCall],
    function: &str,
) -> Result<Vec<SourceCall>, Refusal> {
    let mut expressions = CallExpressions::default();
    expressions.visit_block_mut(&mut body.clone());
    if expressions.calls.len() != originals.len() {
        return Err(Refusal::UnsupportedContext);
    }
    for (ordinal, (source, original)) in expressions.calls.iter().zip(originals).enumerate() {
        let (callee, receiver, arguments) = if let syn::Expr::Call(call) = &source.expression {
            (
                tokens(&call.func),
                None,
                call.args.iter().map(tokens).collect::<Vec<_>>(),
            )
        } else if let syn::Expr::MethodCall(call) = &source.expression {
            (
                call.method.to_string(),
                Some(tokens(&call.receiver)),
                call.args.iter().map(tokens).collect(),
            )
        } else {
            return Err(Refusal::UnsupportedContext);
        };
        if original.function != function
            || original.ordinal != ordinal
            || original.expression != tokens(&source.expression)
            || original.callee != callee
            || original.receiver != receiver
            || original.arguments != arguments
        {
            return Err(Refusal::UnsupportedContext);
        }
    }
    Ok(expressions.calls)
}

struct Bounds {
    attempts: u64,
    nodes: u64,
    node_attempts: u64,
    byte_charges: u64,
    scalar_calls: u64,
    writes: u64,
    writer_protocol_entries: u64,
}

impl Bounds {
    fn from_scalar(scalar: &ScalarPrefixWork) -> Result<Self, Refusal> {
        let [_, nodes] = scalar.input_caps;
        let node_attempts = nodes.checked_add(1).ok_or(Refusal::Overflow)?;
        let charged = scalar
            .attempts
            .checked_mul(nodes)
            .ok_or(Refusal::Overflow)?;
        let [Some(protocol_entries), ..] = scalar.total.components() else {
            return Err(Refusal::UnsupportedContext);
        };
        if scalar.counter_prefix_upper == u64::MAX {
            return Err(Refusal::UnsupportedContext);
        }
        Ok(Self {
            attempts: scalar.attempts,
            nodes: charged,
            node_attempts: scalar
                .attempts
                .checked_mul(node_attempts)
                .ok_or(Refusal::Overflow)?,
            byte_charges: charged.checked_mul(3).ok_or(Refusal::Overflow)?,
            scalar_calls: charged.checked_mul(3).ok_or(Refusal::Overflow)?,
            // S1/S2 include every serializer/provided-writer call-site
            // event, including requests with empty chunks. Counter bodies
            // are separate. Thus each write entry consumes a source event;
            // no copied-byte/nonempty-write implication is used here.
            writes: protocol_entries,
            writer_protocol_entries: protocol_entries,
        })
    }

    fn function(&self, function: &str) -> Result<u64, Refusal> {
        match function {
            "Input::measure_schema_input" => Ok(self.attempts),
            "Input::InputMeasurement::charge_node" | "Input::InputMeasurement::visit" => {
                Ok(self.node_attempts)
            }
            "Input::InputMeasurement::charge_bytes" => Ok(self.byte_charges),
            "Input::InputMeasurement::check_string_len"
            | "Input::InputMeasurement::charge_string"
            | "Input::InputMeasurement::enter_container" => Ok(self.nodes),
            "JsonSize::serialized_json_bytes" => Ok(self.scalar_calls),
            "JsonSize::Counter::write" => Ok(self.writes),
            // Every provided-writer invocation has a call-site event in the
            // selected S1/S2 protocol, independently of Counter's own body.
            "JsonSize::Counter::flush" => Ok(self.writer_protocol_entries),
            _ => Err(Refusal::UnsupportedContext),
        }
    }
}

fn callback_source(source: &syn::Expr) -> Result<&syn::ExprClosure, Refusal> {
    let syn::Expr::MethodCall(method) = source else {
        return Err(Refusal::UnsupportedContext);
    };
    if method.args.len() != 1 {
        return Err(Refusal::UnsupportedContext);
    }
    let Some(syn::Expr::Closure(callback)) = method.args.first() else {
        return Err(Refusal::UnsupportedContext);
    };
    Ok(callback)
}

fn site(
    source: &SourceCall,
    original: &OriginalCall,
    spec: Spec,
    entries: u64,
) -> Result<HelperSite, Refusal> {
    let helper = match spec.kind {
        Kind::Primitive => CoordinatorHelper::FixedPrimitive,
        Kind::Adapter => CoordinatorHelper::FixedShell,
        Kind::Propagation => CoordinatorHelper::IdentityResidual,
    };
    let callback = spec
        .callback
        .map(|(input, output, excluded)| {
            let syntax = callback_source(&source.expression)?;
            Ok(Callback {
                argument: 0,
                expression: tokens(syntax),
                input: CoordinatorType::named(input),
                output: CoordinatorType::named(output),
                entries_upper: if excluded { 0 } else { entries },
                exclusion: excluded.then_some("joined S1/S2 fresh finite Counter succeeds"),
            })
        })
        .transpose()?;
    let expression = match spec.kind {
        Kind::Primitive | Kind::Adapter => tokens(&source.expression),
        Kind::Propagation => tokens(
            source
                .propagation
                .as_ref()
                .ok_or(Refusal::UnsupportedContext)?,
        ),
    };
    Ok(HelperSite {
        source: original.clone(),
        effect: CoordinatorEffect {
            owner: CoordinatorRole {
                function: original.function.clone(),
                ordinal: original.ordinal,
                helper,
            },
            premise: match spec.kind {
                Kind::Primitive => Premise::H,
                Kind::Adapter | Kind::Propagation => Premise::E,
            },
            population_upper: entries,
            expression,
        },
        signature: Signature {
            receiver: spec.receiver.map(CoordinatorType::named),
            arguments: spec
                .arguments
                .iter()
                .map(|name| CoordinatorType::named(name))
                .collect(),
            result: CoordinatorType::named(spec.result),
        },
        callback,
        residual: spec.residual.map(|(carrier, destination)| {
            (
                CoordinatorType::named(carrier),
                CoordinatorType::named(destination),
            )
        }),
        successful_scalar_only: spec.scalar_ok,
    })
}

fn transfer(
    work: &mut Vec<Transfer>,
    site: &HelperSite,
    port: &'static str,
    representation: CoordinatorType,
) -> Result<(), Refusal> {
    let role = &site.effect.owner;
    if let Some(shared) = work.iter_mut().find(|entry| {
        entry.function == role.function && entry.ordinal == role.ordinal && entry.port == port
    }) {
        if shared.representation != representation || shared.covered_by.contains(role) {
            return Err(Refusal::UnsupportedContext);
        }
        shared.population_upper = shared.population_upper.max(site.effect.population_upper);
        shared.covered_by.push(role.clone());
    } else {
        work.push(Transfer {
            function: role.function.clone(),
            ordinal: role.ordinal,
            port,
            representation,
            population_upper: site.effect.population_upper,
            scope: if port == "callback environment" {
                TransferScope::CallbackEnvironmentUnresolved
            } else {
                TransferScope::ApprovedFixedProtocol
            },
            covered_by: vec![role.clone()],
        });
    }
    Ok(())
}

fn transfer_sites(sites: &[HelperSite]) -> Result<Vec<Transfer>, Refusal> {
    let mut transfers = Vec::new();
    for site in sites {
        match site.effect.owner.helper {
            CoordinatorHelper::FixedShell => {
                let receiver = site
                    .signature
                    .receiver
                    .clone()
                    .ok_or(Refusal::UnsupportedContext)?;
                transfer(&mut transfers, site, "receiver", receiver)?;
                transfer(
                    &mut transfers,
                    site,
                    "result",
                    site.signature.result.clone(),
                )?;
                for argument in &site.signature.arguments {
                    transfer(&mut transfers, site, "eager fixed error", argument.clone())?;
                }
                if let Some(callback) = &site.callback {
                    // No Error input/output move exists on this source-proved
                    // inactive callback. Its environment is still passed.
                    if callback.exclusion.is_none() {
                        transfer(
                            &mut transfers,
                            site,
                            "callback input",
                            callback.input.clone(),
                        )?;
                        transfer(
                            &mut transfers,
                            site,
                            "callback output",
                            callback.output.clone(),
                        )?;
                    }
                    transfer(
                        &mut transfers,
                        site,
                        "callback environment",
                        CoordinatorType {
                            rust_type: "source-selected closure environment",
                            inline_operand: format!(
                                "I_t(callback:{}#{}:arg0)",
                                site.source.function, site.source.ordinal
                            ),
                        },
                    )?;
                }
            }
            CoordinatorHelper::IdentityResidual => {
                transfer(
                    &mut transfers,
                    site,
                    "result",
                    site.signature
                        .receiver
                        .clone()
                        .ok_or(Refusal::UnsupportedContext)?,
                )?;
                transfer(
                    &mut transfers,
                    site,
                    "propagation output",
                    site.signature.result.clone(),
                )?;
                let (carrier, destination) =
                    site.residual.as_ref().ok_or(Refusal::UnsupportedContext)?;
                transfer(&mut transfers, site, "residual", carrier.clone())?;
                transfer(
                    &mut transfers,
                    site,
                    "residual destination",
                    destination.clone(),
                )?;
            }
            CoordinatorHelper::CheckedU64
            | CoordinatorHelper::FixedPrimitive
            | CoordinatorHelper::ReadinessRead
            | CoordinatorHelper::ReadinessDecision => {}
        }
    }
    Ok(transfers)
}

struct OwnFacts<'a> {
    comparisons: &'a mut Profiles,
    loop_types: &'a mut BTreeMap<String, IteratorCollection>,
    refused: bool,
}

impl VisitMut for OwnFacts<'_> {
    fn visit_expr_for_loop_mut(&mut self, i: &mut syn::ExprForLoop) {
        let candidate = if matches!(i.expr.as_ref(), syn::Expr::Path(value) if value.path.is_ident("items"))
            && matches!(i.pat.as_ref(), syn::Pat::Ident(binding) if binding.ident == "item")
        {
            Some(IteratorCollection::Array)
        } else if matches!(i.expr.as_ref(), syn::Expr::Path(value) if value.path.is_ident("properties"))
            && matches!(i.pat.as_ref(), syn::Pat::Tuple(tuple)
                if matches!(tuple.elems.iter().collect::<Vec<_>>().as_slice(),
                    [syn::Pat::Ident(key), syn::Pat::Ident(item)] if key.ident == "key" && item.ident == "item"))
        {
            Some(IteratorCollection::Map)
        } else {
            None
        };
        if let Some(collection) = candidate {
            self.loop_types.insert(tokens(i), collection);
        } else {
            self.refused = true;
        }
        visit_mut::visit_expr_for_loop_mut(self, i);
    }

    fn visit_expr_binary_mut(&mut self, i: &mut syn::ExprBinary) {
        self.comparisons
            .tests
            .insert(tokens(i), TestProfile::Scalar);
        visit_mut::visit_expr_binary_mut(self, i);
    }

    fn visit_expr_unary_mut(&mut self, i: &mut syn::ExprUnary) {
        self.comparisons
            .tests
            .insert(tokens(i), TestProfile::Boolean);
        visit_mut::visit_expr_unary_mut(self, i);
    }

    fn visit_expr_match_mut(&mut self, i: &mut syn::ExprMatch) {
        self.comparisons
            .tests
            .insert(tokens(i), TestProfile::FixedTag);
        visit_mut::visit_expr_match_mut(self, i);
    }
}

fn role_key(role: &CoordinatorRole) -> String {
    format!("{}#{}:{:?}", role.function, role.ordinal, role.helper)
}

type InspectedFunction = (Vec<HelperSite>, Plan, BTreeMap<String, IteratorCollection>);

fn inspect_function(
    function: &'static str,
    body: &syn::Block,
    originals: &[OriginalCall],
    specs: Vec<Spec>,
    bounds: &Bounds,
) -> Result<InspectedFunction, Refusal> {
    // Full exact function/impl/import/type recipes were checked by the owner.
    // This is a projection of the existing call inventory, not a new census.
    let expressions = checked_calls(body, originals, function)?;
    let entries = bounds.function(function)?;
    let mut sites = Vec::new();
    for spec in specs {
        let ordinal = spec.ordinal;
        sites.push(site(
            expressions
                .get(ordinal)
                .ok_or(Refusal::UnsupportedContext)?,
            originals.get(ordinal).ok_or(Refusal::UnsupportedContext)?,
            spec,
            entries,
        )?);
    }
    let mut profiles = Profiles::default();
    let mut loop_types = BTreeMap::new();
    let mut facts = OwnFacts {
        comparisons: &mut profiles,
        loop_types: &mut loop_types,
        refused: false,
    };
    facts.visit_block_mut(&mut body.clone());
    if facts.refused {
        return Err(Refusal::UnsupportedContext);
    }
    let mut own = source_events::inspect(function, body.stmts.iter().enumerate(), &profiles)
        .map_err(|_error| Refusal::UnsupportedContext)?;
    route_propagations(&mut own, &sites, originals)?;
    Ok((sites, own, loop_types))
}

fn route_propagations(
    own: &mut Plan,
    sites: &[HelperSite],
    originals: &[OriginalCall],
) -> Result<(), Refusal> {
    let anchors = own
        .events
        .iter()
        .filter(|event| event.rule == source_events::Rule::Call)
        .map(|event| (event.site.clone(), event.expression.clone()))
        .collect::<Vec<_>>();
    if anchors.len() != originals.len() {
        return Err(Refusal::UnsupportedContext);
    }
    for (anchor, original) in anchors.iter().zip(originals) {
        if anchor.0.function != original.function || anchor.1 != original.expression {
            return Err(Refusal::UnsupportedContext);
        }
    }
    for site in sites
        .iter()
        .filter(|site| site.effect.owner.helper == CoordinatorHelper::IdentityResidual)
    {
        let (call_site, _) = anchors
            .get(site.source.ordinal)
            .ok_or(Refusal::UnsupportedContext)?;
        let mut propagation_path = call_site.lexical.clone();
        if propagation_path.pop() != Some(0) {
            return Err(Refusal::UnsupportedContext);
        }
        let mut routed = false;
        for event in &mut own.events {
            if event.site.function == call_site.function
                && event.site.lexical == propagation_path
                && event.rule == source_events::Rule::Propagation
                && event.units == [0, 1, 1]
            {
                if routed || event.covered_by.is_some() {
                    return Err(Refusal::UnsupportedContext);
                }
                let region = own
                    .regions
                    .iter_mut()
                    .find(|region| region.population == event.population)
                    .ok_or(Refusal::UnsupportedContext)?;
                for (coefficient, unit) in region.own.iter_mut().zip(event.units) {
                    *coefficient = coefficient.checked_sub(unit).ok_or(Refusal::Overflow)?;
                }
                event.covered_by = Some(role_key(&site.effect.owner));
                routed = true;
            }
        }
        if !routed {
            return Err(Refusal::UnsupportedContext);
        }
    }
    Ok(())
}

type BoundPopulations = (
    BTreeMap<Population, u64>,
    Vec<IteratorPrefix>,
    Vec<(Population, &'static str)>,
);

fn bind_populations(
    own: &Plan,
    sites: &[HelperSite],
    bounds: &Bounds,
    loop_types: &BTreeMap<String, IteratorCollection>,
) -> Result<BoundPopulations, Refusal> {
    let mut populations = BTreeMap::new();
    let mut iterators = Vec::new();
    let mut excluded_callbacks = Vec::new();
    for region in &own.regions {
        let entries = match &region.population {
            Population::Function(function) => bounds.function(function)?,
            Population::Callback(source) => {
                let mut candidates = sites.iter().filter(|site| {
                    site.source.function == source.function
                        && site
                            .callback
                            .as_ref()
                            .is_some_and(|callback| callback.expression == region.expression)
                });
                let matched = candidates.next().ok_or(Refusal::UnsupportedContext)?;
                if candidates.next().is_some() {
                    return Err(Refusal::UnsupportedContext);
                }
                let callback = matched
                    .callback
                    .as_ref()
                    .ok_or(Refusal::UnsupportedContext)?;
                if let Some(reason) = callback.exclusion {
                    excluded_callbacks.push((region.population.clone(), reason));
                }
                callback.entries_upper
            }
            Population::LoopBody(source) => {
                if source.function != "Input::InputMeasurement::visit" {
                    return Err(Refusal::UnsupportedContext);
                }
                bounds.nodes
            }
            Population::LoopTest(source) => {
                if source.function != "Input::InputMeasurement::visit" {
                    return Err(Refusal::UnsupportedContext);
                }
                let collection = *loop_types
                    .get(&region.expression)
                    .ok_or(Refusal::UnsupportedContext)?;
                iterators.push(IteratorPrefix {
                    source: source.clone(),
                    collection,
                    traversals_upper: bounds.nodes,
                    successful_upper: bounds.nodes,
                    terminal_upper: bounds.nodes,
                });
                bounds.nodes.checked_mul(2).ok_or(Refusal::Overflow)?
            }
        };
        if populations
            .insert(region.population.clone(), entries)
            .is_some()
        {
            return Err(Refusal::UnsupportedContext);
        }
    }
    Ok((populations, iterators, excluded_callbacks))
}

type FunctionId = (&'static str, SourceRole, Option<&'static str>, &'static str);

fn selected_functions() -> [FunctionId; 10] {
    [
        (
            "Input::measure_schema_input",
            SourceRole::Input,
            None,
            "measure_schema_input",
        ),
        (
            "Input::InputMeasurement::charge_bytes",
            SourceRole::Input,
            Some("InputMeasurement"),
            "charge_bytes",
        ),
        (
            "Input::InputMeasurement::charge_node",
            SourceRole::Input,
            Some("InputMeasurement"),
            "charge_node",
        ),
        (
            "Input::InputMeasurement::check_string_len",
            SourceRole::Input,
            Some("InputMeasurement"),
            "check_string_len",
        ),
        (
            "Input::InputMeasurement::charge_string",
            SourceRole::Input,
            Some("InputMeasurement"),
            "charge_string",
        ),
        (
            "Input::InputMeasurement::enter_container",
            SourceRole::Input,
            Some("InputMeasurement"),
            "enter_container",
        ),
        (
            "Input::InputMeasurement::visit",
            SourceRole::Input,
            Some("InputMeasurement"),
            "visit",
        ),
        (
            "JsonSize::serialized_json_bytes",
            SourceRole::JsonSize,
            None,
            "serialized_json_bytes",
        ),
        (
            "JsonSize::Counter::write",
            SourceRole::JsonSize,
            Some("Counter"),
            "write",
        ),
        (
            "JsonSize::Counter::flush",
            SourceRole::JsonSize,
            Some("Counter"),
            "flush",
        ),
    ]
}

pub(super) fn inspect(
    source: &CoordinatorSources,
    calls: &SourceCallCensus,
    numeric: &CurrentPremiseObservation,
    attempts: u64,
) -> Result<PreflightWork, Refusal> {
    let scalar = numeric
        .scalar_prefix_work(attempts)
        .map_err(|_error| Refusal::UnsupportedContext)?;
    let definitions = source.checked_preflight_definitions(scalar.input_caps)?;
    let selected = scalar_source_dispositions(&calls.coordinator).map_err(Refusal::ScalarSource)?;
    if selected.as_slice() != numeric.scalar_sites() {
        return Err(Refusal::UnsupportedContext);
    }
    for selection in &selected {
        let call = match selection {
            ScalarSourceDisposition::PrecheckedStringOrKey(call)
            | ScalarSourceDisposition::NullBoolNumber(call) => call,
        };
        if call.arguments.len() != 1 {
            return Err(Refusal::UnsupportedContext);
        }
    }
    let bounds = Bounds::from_scalar(&scalar)?;
    let mut sites = Vec::new();
    let mut loop_types = BTreeMap::new();
    let mut own = Plan {
        events: Vec::new(),
        regions: Vec::new(),
        opaque_entries: Vec::new(),
    };
    for (function, role, owner, name) in selected_functions() {
        let body = source_body(definitions, role, owner, name)?;
        let originals = calls
            .coordinator
            .get(function)
            .ok_or(Refusal::UnsupportedContext)?;
        let specs = match role {
            SourceRole::Input => input_specs(function)?,
            SourceRole::JsonSize => counter_specs(function)?,
            SourceRole::Native
            | SourceRole::Budget
            | SourceRole::JsonField
            | SourceRole::ExchangeSchema
            | SourceRole::ExchangeRun
            | SourceRole::ExchangeSplit
            | SourceRole::ExchangeLimits
            | SourceRole::DispatchGenerator
            | SourceRole::Formats => return Err(Refusal::UnsupportedContext),
        };
        let (mut function_sites, plan, functions_loops) =
            inspect_function(function, body, originals, specs, &bounds)?;
        sites.append(&mut function_sites);
        loop_types.extend(functions_loops);
        own.events.extend(plan.events);
        own.regions.extend(plan.regions);
        own.opaque_entries.extend(plan.opaque_entries);
    }
    let transfers = transfer_sites(&sites)?;
    let (populations, iterators, excluded_callbacks) =
        bind_populations(&own, &sites, &bounds, &loop_types)?;
    // The I1 whole prefix owns the loop-dispatch decisions, not a second own
    // traversal price. Local body/guard/source events remain in their regions.
    for event in &mut own.events {
        if event.rule == source_events::Rule::LoopDispatch
            && matches!(event.population, Population::LoopTest(_))
        {
            event.covered_by = Some(format!(
                "I1:{}:{:?}",
                event.site.function, event.site.lexical
            ));
        }
    }
    for region in &mut own.regions {
        if matches!(region.population, Population::LoopTest(_)) {
            if region.own != [0, 1, 0] {
                return Err(Refusal::UnsupportedContext);
            }
            region.own = [0; 3];
        }
    }
    Ok(PreflightWork {
        scalar,
        sites,
        transfers,
        own,
        populations,
        iterators,
        excluded_callbacks,
    })
}

impl CoordinatorWork {
    // Same retained Work object and source window. The existing S1/S2 owner
    // supplies actual dependency/call-profile facts; no reader is added.
    pub(in crate::schema_validation) fn with_input_counter(
        mut self,
        source: &CoordinatorSources,
        calls: &SourceCallCensus,
        numeric: &CurrentPremiseObservation,
        attempts: u64,
    ) -> Result<Self, Refusal> {
        if self.preflight.is_some()
            || self
                .effects
                .iter()
                .any(|effect| effect.population_upper != attempts)
        {
            return Err(Refusal::UnsupportedContext);
        }
        self.preflight = Some(inspect(source, calls, numeric, attempts)?);
        let mut native = super::closure_env::inspect(&self, source, calls, attempts)?;
        let preflight = self.preflight.as_mut().ok_or(Refusal::UnsupportedContext)?;
        resolve_callback_transfers(preflight, &native.environments)?;
        self.refine_native_owner(source, calls, attempts, &mut native)?;
        self.native_closures = Some(native);
        source.check_native_budget_residual_integrity(
            &calls.coordinator,
            &self.projection,
            attempts,
        )?;
        Ok(self)
    }

    fn refine_native_owner(
        &mut self,
        source: &CoordinatorSources,
        calls: &SourceCallCensus,
        entries: u64,
        native: &mut super::closure_env::NativeClosureWork,
    ) -> Result<(), Refusal> {
        // The raw inspector and its characterizations remain unchanged. Add
        // only the original owner adapter after that raw closure check.
        let sites = source.native_owner_sites(&calls.coordinator, entries)?;
        let owner = sites
            .first()
            .ok_or(Refusal::UnsupportedContext)?
            .call
            .clone();
        if sites.iter().any(|site| site.call != owner)
            || self
                .projection
                .unresolved_calls
                .iter()
                .filter(|call| **call == owner)
                .count()
                != 1
            || sites.iter().any(|site| {
                self.projection
                    .sites
                    .iter()
                    .any(|prior| prior.call == site.call && prior.helper == site.helper)
            })
        {
            return Err(Refusal::UnsupportedContext);
        }
        let addition = CoordinatorProjection {
            sites,
            unresolved_calls: Vec::new(),
        };
        let (effects, transfers) = super::context::coordinator_effects(&addition)?;
        if effects
            .iter()
            .any(|effect| self.effects.iter().any(|prior| prior.owner == effect.owner))
            || transfers.iter().any(|transfer| {
                transfer.scope != TransferScope::ApprovedFixedProtocol
                    || self.transfers.iter().chain(&native.transfers).any(|prior| {
                        prior.function == transfer.function
                            && prior.ordinal == transfer.ordinal
                            && prior.port == transfer.port
                    })
            })
        {
            return Err(Refusal::UnsupportedContext);
        }
        self.projection
            .unresolved_calls
            .retain(|call| call != &owner);
        self.projection.sites.extend(addition.sites);
        self.effects.extend(effects);
        native.transfers.extend(transfers.iter().cloned());
        self.transfers.extend(transfers);
        Ok(())
    }

    pub(in crate::schema_validation) fn helper_base_effects(
        &self,
        numeric: &CurrentPremiseObservation,
    ) -> Result<WorkLedger, Refusal> {
        let mut h = 0_u64;
        let mut e = 0_u64;
        for effect in &self.effects {
            add_effect(effect, &mut h, &mut e)?;
        }
        if let Some(preflight) = &self.preflight {
            for site in &preflight.sites {
                add_effect(&site.effect, &mut h, &mut e)?;
            }
        }
        if let Some(native) = &self.native_closures {
            h = h
                .checked_add(native.lifetime_h_upper()?)
                .ok_or(Refusal::Overflow)?;
            e = e
                .checked_add(native.fallback_e_upper)
                .ok_or(Refusal::Overflow)?;
        }
        let helper = numeric
            .coordinator_base_effects(h, e)
            .map_err(|_error| Refusal::UnsupportedContext)?;
        if let Some(preflight) = &self.preflight {
            let inputs = preflight
                .iterators
                .iter()
                .map(|entry| {
                    (
                        entry.collection,
                        entry.traversals_upper,
                        entry.successful_upper,
                    )
                })
                .collect::<Vec<_>>();
            let iterators = numeric
                .i1_source_effects(&inputs)
                .map_err(|_error| Refusal::UnsupportedContext)?;
            let combined = iterators
                .with_disjoint_helper_work(&helper)
                .ok_or(Refusal::Overflow)?;
            let own = preflight
                .own
                .own_work(&preflight.populations)
                .map_err(|_error| Refusal::UnsupportedContext)?;
            let preflight_and_helpers = combined
                .with_disjoint_own_source_work(&own)
                .ok_or(Refusal::Overflow)?;
            if let Some(native) = &self.native_closures {
                // Whole P_i may bound all Native/Budget/debit prefixes by N;
                // callers can independently use native.own_work(N,B,D).
                let n = preflight.scalar.attempts;
                let native_own = native
                    .own_work(n, n, n)
                    .map_err(|_error| Refusal::UnsupportedContext)?;
                preflight_and_helpers
                    .with_disjoint_own_source_work(&native_own)
                    .ok_or(Refusal::Overflow)
            } else {
                Ok(preflight_and_helpers)
            }
        } else {
            Ok(helper)
        }
    }

    pub(in crate::schema_validation) fn input_counter_own_work(
        &self,
    ) -> Result<WorkLedger, Refusal> {
        let preflight = self.preflight.as_ref().ok_or(Refusal::UnsupportedContext)?;
        preflight
            .own
            .own_work(&preflight.populations)
            .map_err(|_error| Refusal::UnsupportedContext)
    }
}

fn resolve_callback_transfers(
    preflight: &mut PreflightWork,
    environments: &[super::closure_env::EnvironmentLifetime],
) -> Result<(), Refusal> {
    for transfer in &mut preflight.transfers {
        if transfer.port != "callback environment" {
            continue;
        }
        let mut profiles = environments.iter().filter(|profile| {
            profile.environment.identity.function == transfer.function
                && profile.environment.identity.ordinal == transfer.ordinal
                && profile.environment.identity.argument == 0
        });
        let matched = profiles.next().ok_or(Refusal::UnsupportedContext)?;
        if profiles.next().is_some()
            || transfer.scope != TransferScope::CallbackEnvironmentUnresolved
            || transfer.representation.inline_operand != matched.environment.inline_operand
            || transfer.population_upper != matched.creation_upper
        {
            return Err(Refusal::UnsupportedContext);
        }
        transfer.scope = TransferScope::ApprovedFixedProtocol;
    }
    Ok(())
}

fn add_effect(effect: &CoordinatorEffect, h: &mut u64, e: &mut u64) -> Result<(), Refusal> {
    let target = match effect.premise {
        Premise::H => h,
        Premise::E => e,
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
        | Premise::N1 => return Err(Refusal::UnsupportedContext),
    };
    *target = target
        .checked_add(effect.population_upper)
        .ok_or(Refusal::Overflow)?;
    Ok(())
}

pub(super) fn source_call_expression(
    body: &syn::Block,
    originals: &[OriginalCall],
    function: &str,
    ordinal: usize,
) -> Result<syn::Expr, Refusal> {
    checked_calls(body, originals, function)?
        .get(ordinal)
        .map(|call| call.expression.clone())
        .ok_or(Refusal::UnsupportedContext)
}

pub(super) struct EnvironmentSyntax {
    pub function: String,
    pub ordinal: usize,
    pub callback: syn::ExprClosure,
    pub inline_operand: String,
    pub declaration: String,
    pub creation_upper: u64,
    pub body_upper: u64,
    pub excluded: bool,
}

pub(super) fn callback_environments(
    source: &CoordinatorSources,
    calls: &SourceCallCensus,
    work: &PreflightWork,
) -> Result<Vec<EnvironmentSyntax>, Refusal> {
    let definitions = source.checked_preflight_definitions(work.scalar.input_caps)?;
    let mut environments = Vec::new();
    for site in &work.sites {
        let Some(callback) = &site.callback else {
            continue;
        };
        let mut selected = selected_functions()
            .into_iter()
            .filter(|row| row.0 == site.source.function);
        let (function, role, owner, name) = selected.next().ok_or(Refusal::UnsupportedContext)?;
        if selected.next().is_some() {
            return Err(Refusal::UnsupportedContext);
        }
        let body = source_body(definitions, role, owner, name)?;
        let originals = calls
            .coordinator
            .get(function)
            .ok_or(Refusal::UnsupportedContext)?;
        let expressions = checked_calls(body, originals, function)?;
        let expression = &expressions
            .get(site.source.ordinal)
            .ok_or(Refusal::UnsupportedContext)?
            .expression;
        let syntax = callback_source(expression)?;
        if tokens(syntax) != callback.expression {
            return Err(Refusal::UnsupportedContext);
        }
        let declaration = definitions
            .iter()
            .find_map(|(unit, item)| {
                if *unit == SourceRole::JsonSize
                    && let syn::Item::Struct(declaration) = item
                    && declaration.ident == "Counter"
                {
                    Some(tokens(declaration))
                } else {
                    None
                }
            })
            .ok_or(Refusal::UnsupportedContext)?;
        environments.push(EnvironmentSyntax {
            function: function.to_owned(),
            ordinal: site.source.ordinal,
            callback: syntax.clone(),
            inline_operand: format!("I_t(callback:{}#{}:arg0)", function, site.source.ordinal),
            declaration,
            creation_upper: site.effect.population_upper,
            body_upper: callback.entries_upper,
            excluded: callback.exclusion.is_some(),
        });
    }
    Ok(environments)
}

#[cfg(test)]
pub(super) mod tests {
    use super::{Kind, SourceRole, checked_calls, counter_specs, input_specs, source_body};
    use crate::schema_validation::work::context::CoordinatorSources;
    use crate::schema_validation::work::histories::SourceCallCensus;

    pub(in crate::schema_validation::work) fn assert_preflight_site_roster(
        source: &CoordinatorSources,
        calls: &SourceCallCensus,
    ) {
        let definitions = source
            .checked_preflight_definitions([0x0001_0000, 4_096])
            .unwrap();
        let mut counts = [0_u64; 2];
        for (function, role, owner, name) in super::selected_functions() {
            let body = source_body(definitions, role, owner, name).unwrap();
            let original = &calls.coordinator[function];
            let projected = checked_calls(body, original, function).unwrap();
            let rows = match role {
                SourceRole::Input => input_specs(function).unwrap(),
                SourceRole::JsonSize => counter_specs(function).unwrap(),
                SourceRole::Native
                | SourceRole::Budget
                | SourceRole::JsonField
                | SourceRole::ExchangeSchema
                | SourceRole::ExchangeRun
                | SourceRole::ExchangeSplit
                | SourceRole::ExchangeLimits
                | SourceRole::DispatchGenerator
                | SourceRole::Formats => panic!("unexpected preflight unit"),
            };
            for row in rows {
                let index = match row.kind {
                    Kind::Primitive => 0,
                    Kind::Adapter | Kind::Propagation => 1,
                };
                counts[index] = counts[index].checked_add(1).unwrap();
                assert!(projected.get(row.ordinal).is_some());
                if let Kind::Propagation = row.kind {
                    assert!(projected[row.ordinal].propagation.is_some());
                }
            }
        }
        assert_eq!(counts, [13, 34]);
    }
}
