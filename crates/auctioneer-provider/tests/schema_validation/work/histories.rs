//! Declaration populations and per-fresh-cache histories do not price work or certify
//! any target, and cannot replace the enclosing source/capture closing checks.

use super::{
    ContextSources, caller, context, entropy,
    partition::{self, CoupledPopulation},
};
use crate::schema_build::application::CapturedSeed;
use crate::schema_residency::descriptor::ValidationView;
use crate::schema_residency::expanded::DeclarationBody;
use crate::schema_validation::{
    handoff::{self, SourceInputs},
    operations,
};
use auctioneer_provider::schema::SchemaInputLimits;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::slice;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct SearchHistory {
    pub identity: String,
    pub pattern: String,
    pub input_bytes: u64,
    pub calls: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct ProgramPopulation {
    pub history: SearchHistory,
    pub cache_constructions_upper: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct DeclarationHistory {
    pub owner: String,
    pub marker: String,
    pub factory_wrapper_map_site: Option<operations::model::Site>,
    pub programs: Vec<ProgramPopulation>,
    pub hostname_factory_callback_sites: Vec<operations::model::Site>,
    pub hostname_validation_callback_sites: Vec<operations::model::Site>,
    pub hostname_callbacks_per_validation: u64,
    pub hostname_callbacks_upper: u64,
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct SourceHistories {
    pub input_limits: SchemaInputLimits,
    // Retained from the same bound source window, not another history row.
    pub hostname_source: Vec<u8>,
    pub searches: Vec<SearchHistory>,
    pub declarations: Vec<DeclarationHistory>,
    pub profiles: Vec<DeclarationProfiles>,
}

impl SourceHistories {
    pub(in crate::schema_validation) fn hostname_history(
        &self,
        pattern: &str,
    ) -> Result<(u64, u64), Refusal> {
        hostname_history(&self.hostname_source, pattern)
    }
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct DeclarationProfiles {
    pub owner: String,
    pub marker: String,
    pub recipe: operations::model::Recipe,
    pub sites: Vec<partition::BoundaryProfile>,
    pub factory_sites: Vec<partition::BoundaryProfile>,
    pub bounds: Result<partition::CoupledSearchBounds, partition::CoupledRefusal>,
}

// Owned diagnostic DATA, not resolved edges, costs or a source receipt.
#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct DeclarationCalls {
    pub owner: String,
    pub marker: String,
    pub expansion_sha256: String,
    pub functions:
        Result<BTreeMap<String, Vec<operations::source_syntax::OriginalCall>>, operations::Refusal>,
}

#[derive(Default)]
pub(in crate::schema_validation) struct SourceCallCensus {
    pub declarations: Vec<DeclarationCalls>,
    pub coordinator: BTreeMap<String, Vec<operations::source_syntax::OriginalCall>>,
    pub formats: BTreeMap<String, Vec<operations::source_syntax::OriginalCall>>,
    pub validation_forwarding: Option<operations::source_syntax::OriginalCall>,
    pub validation_forwarding_source: Option<operations::source_syntax::Ast<syn::ItemFn>>,
    pub dispatch: BTreeMap<String, Vec<operations::source_syntax::OriginalCall>>,
    pub forwarding: BTreeMap<String, Vec<operations::source_syntax::OriginalCall>>,
}

pub(in crate::schema_validation) struct HistoryInspection {
    pub calls: SourceCallCensus,
    pub histories: Result<SourceHistories, Refusal>,
    pub coordinator_source: super::CoordinatorSources,
}

// Borrow the normal retained source/census pair; no history reconstruction or
// new capture is needed. native_entries=1 is one conditional P_i ceiling.
pub(in crate::schema_validation) fn native_budget_profiles(
    source: &super::CoordinatorSources,
    calls: &SourceCallCensus,
    native_entries: u64,
) -> Result<super::CoordinatorProjection, super::Refusal> {
    source.native_budget_profiles(&calls.coordinator, native_entries)
}

pub(in crate::schema_validation) fn native_budget_work(
    source: &super::CoordinatorSources,
    calls: &SourceCallCensus,
    native_entries: u64,
) -> Result<super::CoordinatorWork, super::Refusal> {
    source.native_budget_work(&calls.coordinator, native_entries)
}

impl HistoryInspection {
    pub(in crate::schema_validation) fn native_budget_profiles(
        &self,
        native_entries: u64,
    ) -> Result<super::CoordinatorProjection, super::Refusal> {
        super::native_budget_profiles(&self.coordinator_source, &self.calls, native_entries)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Refusal {
    OpeningSeed,
    OpeningView,
    Manifest,
    ContextBinding,
    ContextLimits,
    FormatPrimitive,
    Dispatch,
    BodyOperations,
    SearchBounds,
    HostnamePopulations,
    OwnSourcePopulations,
    ProgramPopulations,
    BoundaryProfiles,
    BodyWindow,
    ClosingBodyWindow,
    ClosingSeed,
    ClosingView,
    Hostname,
    Programs,
}

#[derive(Debug)]
struct FreshSchedule {
    limits: SchemaInputLimits,
    population: CoupledPopulation,
    coordinator: BTreeMap<String, Vec<operations::source_syntax::OriginalCall>>,
    forwarding: BTreeMap<String, Vec<operations::source_syntax::OriginalCall>>,
    coordinator_source: super::CoordinatorSources,
}

fn fresh_schedule(sources: &ContextSources<'_>) -> Result<FreshSchedule, Refusal> {
    let population =
        context::fresh_dispatch(sources.dispatch_generator).map_err(|_error| Refusal::Dispatch)?;
    let matched = context::checked_definitions(sources).map_err(|_error| Refusal::ContextLimits)?;
    Ok(FreshSchedule {
        limits: matched.limits,
        population,
        coordinator: matched.calls,
        forwarding: matched.forwarding,
        coordinator_source: context::CoordinatorSources::retain(
            matched.definitions,
            matched.native_initialization,
            matched.native_budget_setup,
        ),
    })
}

fn hostname_history(source: &[u8], pattern: &str) -> Result<(u64, u64), Refusal> {
    entropy::hostname_history(source, pattern).map_err(|()| Refusal::Hostname)
}

fn bind_programs<'a>(
    graph: &Value,
    owner: &str,
    marker: &str,
    searches: impl Iterator<Item = (&'a str, u64)>,
    input_bytes: u64,
) -> Result<Vec<SearchHistory>, Refusal> {
    let declarations = graph["declarations"].as_array().ok_or(Refusal::Programs)?;
    let mut matching = declarations.iter().filter(|row| {
        row["owner"].as_str() == Some(owner) && row["marker"].as_str() == Some(marker)
    });
    let declaration = matching.next().ok_or(Refusal::Programs)?;
    if matching.next().is_some() {
        return Err(Refusal::Programs);
    }
    let programs = declaration["programs"]
        .as_array()
        .ok_or(Refusal::Programs)?;
    let mut declared = BTreeMap::new();
    let mut identities = BTreeSet::new();
    for program in programs {
        let field = |name: &str| {
            program[name]
                .as_str()
                .filter(|text| !text.is_empty())
                .ok_or(Refusal::Programs)
        };
        let symbol = field("symbol")?;
        let identity = field("identity")?;
        let pattern = field("pattern")?;
        if !identities.insert(identity) || declared.insert(symbol, (identity, pattern)).is_some() {
            return Err(Refusal::Programs);
        }
    }
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    for (qualified, calls) in searches {
        let (module, symbol) = qualified.rsplit_once("::").ok_or(Refusal::Programs)?;
        if module.is_empty() || !seen.insert(symbol) {
            return Err(Refusal::Programs);
        }
        let &(identity, pattern) = declared.get(symbol).ok_or(Refusal::Programs)?;
        rows.push(SearchHistory {
            identity: identity.to_owned(),
            pattern: pattern.to_owned(),
            input_bytes,
            calls,
        });
    }
    if seen.len() != declared.len() {
        return Err(Refusal::Programs);
    }
    Ok(rows)
}

fn bind_populations<'a>(
    graph: &Value,
    owner: &str,
    marker: &str,
    populations: impl Iterator<Item = (&'a str, u64, u64)>,
    input_bytes: u64,
    hostname: (u64, u64),
) -> Result<DeclarationHistory, Refusal> {
    let supplied = populations.collect::<Vec<_>>();
    let histories = bind_programs(
        graph,
        owner,
        marker,
        supplied.iter().map(|&(program, _, calls)| (program, calls)),
        input_bytes,
    )?;
    if histories.len() != supplied.len() {
        return Err(Refusal::Programs);
    }
    let programs = histories
        .into_iter()
        .zip(supplied)
        .map(
            |(history, (_, cache_constructions_upper, _))| ProgramPopulation {
                history,
                cache_constructions_upper,
            },
        )
        .collect();
    Ok(DeclarationHistory {
        owner: owner.to_owned(),
        marker: marker.to_owned(),
        factory_wrapper_map_site: None,
        programs,
        hostname_factory_callback_sites: Vec::new(),
        hostname_validation_callback_sites: Vec::new(),
        hostname_callbacks_per_validation: hostname.0,
        hostname_callbacks_upper: hostname.1,
    })
}

pub(in crate::schema_validation) fn source_search_histories(
    inputs: &SourceInputs<'_>,
    seed: &CapturedSeed,
    view: ValidationView<'_>,
) -> Result<SourceHistories, Refusal> {
    inspect_source_histories(inputs, seed, view)?.histories
}

pub(in crate::schema_validation) fn inspect_source_histories(
    inputs: &SourceInputs<'_>,
    seed: &CapturedSeed,
    view: ValidationView<'_>,
) -> Result<HistoryInspection, Refusal> {
    let opening_seed = handoff::check_seed(seed, view);
    let opening_view = view.recheck();
    opening_seed.map_err(|_error| Refusal::OpeningSeed)?;
    opening_view.map_err(|_error| Refusal::OpeningView)?;
    let provisional = inspect_bound_histories(inputs, seed, view);
    let closing_seed = handoff::check_seed(seed, view);
    let closing_view = view.recheck();
    closing_seed.map_err(|_error| Refusal::ClosingSeed)?;
    closing_view.map_err(|_error| Refusal::ClosingView)?;
    provisional
}

fn inspect_bound_histories(
    inputs: &SourceInputs<'_>,
    seed: &CapturedSeed,
    view: ValidationView<'_>,
) -> Result<HistoryInspection, Refusal> {
    let manifest: Value =
        serde_json::from_slice(&seed.manifest_bytes).map_err(|_error| Refusal::Manifest)?;
    let context = caller::consumed_context_sources(inputs, &manifest, view.binding())
        .map_err(|_error| Refusal::ContextBinding)?;
    let schedule = fresh_schedule(&context)?;
    let formats = operations::inspect_current_formats(context.formats)
        .map_err(|_error| Refusal::FormatPrimitive)?;
    let bodies = handoff::checked_bodies(seed, view, |body| {
        Ok(inspect_declaration(
            &body,
            formats.uuid.as_ref().ok(),
            &schedule,
            view.graph(),
        ))
    })
    .map_err(|_error| Refusal::BodyWindow)?;
    let mut dispatch = BTreeMap::new();
    for item in bodies.auxiliary() {
        if let syn::Item::Fn(function) = item {
            let identity = function.sig.ident.to_string();
            let calls = operations::source_syntax::original_calls(&identity, &function.block);
            if dispatch.insert(identity, calls).is_some() {
                return Err(Refusal::BodyWindow);
            }
        }
    }
    bodies
        .recheck(view)
        .map_err(|_error| Refusal::ClosingBodyWindow)?;
    let mut declaration_calls = Vec::new();
    let mut results = Vec::new();
    // Retain every observation before choosing any semantic failure.
    for (calls, result) in bodies.into_analyses() {
        declaration_calls.push(calls);
        results.push(result);
    }
    let histories = (|| {
        formats.uuid.map_err(|_error| Refusal::FormatPrimitive)?;
        formats
            .initialization
            .map_err(|_error| Refusal::FormatPrimitive)?;
        let mut rows = Vec::new();
        let mut declarations = Vec::new();
        let mut profiles = Vec::new();
        for result in results {
            let (declaration, profile) = result?;
            rows.extend(
                declaration
                    .programs
                    .iter()
                    .map(|program| program.history.clone()),
            );
            declarations.push(declaration);
            profiles.push(profile);
        }
        let (hostname_identity, hostname_pattern) = view.runtime_hostname();
        let (input_bytes, calls) = hostname_history(context.formats, hostname_pattern)?;
        rows.push(SearchHistory {
            identity: hostname_identity.to_owned(),
            pattern: hostname_pattern.to_owned(),
            input_bytes,
            calls,
        });
        Ok(SourceHistories {
            input_limits: schedule.limits,
            hostname_source: context.formats.to_vec(),
            searches: order_histories(rows, view)?,
            declarations,
            profiles,
        })
    })();
    let validation_forwarding = formats.validation_forwarding.ok();
    Ok(HistoryInspection {
        calls: SourceCallCensus {
            declarations: declaration_calls,
            coordinator: schedule.coordinator,
            formats: formats.functions,
            validation_forwarding,
            validation_forwarding_source: formats.validation_forwarding_source.ok(),
            dispatch,
            forwarding: schedule.forwarding,
        },
        histories,
        coordinator_source: schedule.coordinator_source,
    })
}

fn inspect_declaration(
    body: &DeclarationBody<'_>,
    primitive: Option<&operations::PrimitiveSource>,
    schedule: &FreshSchedule,
    graph: &Value,
) -> (
    DeclarationCalls,
    Result<(DeclarationHistory, DeclarationProfiles), Refusal>,
) {
    let (functions, result) = match operations::inspect_source_body(
        body.syntax,
        primitive.map_or(&[][..], slice::from_ref),
        &[],
    ) {
        Ok(inspected) => (
            Ok(inspected.functions),
            inspected
                .classified
                .map_err(|_error| Refusal::BodyOperations)
                .and_then(|classified| declaration_history(body, &classified, schedule, graph)),
        ),
        Err(error) => (Err(error), Err(Refusal::BodyOperations)),
    };
    (
        DeclarationCalls {
            owner: body.owner.to_owned(),
            marker: body.marker.to_owned(),
            expansion_sha256: body.expansion_sha256.to_owned(),
            functions,
        },
        result,
    )
}

fn declaration_history(
    body: &DeclarationBody<'_>,
    classified: &operations::BodyOperations,
    schedule: &FreshSchedule,
    graph: &Value,
) -> Result<(DeclarationHistory, DeclarationProfiles), Refusal> {
    let bounds = partition::coupled_search_bounds(
        classified.recipe(),
        graph,
        body.owner,
        body.marker,
        schedule.limits.nodes,
        schedule.population,
    )
    .map_err(|_error| Refusal::SearchBounds)?;
    let hostname = bounds
        .hostname_populations(classified.recipe())
        .map_err(|_error| Refusal::HostnamePopulations)?;
    let sites = bounds
        .validation_boundary_profiles(classified.recipe())
        .map_err(|_error| Refusal::BoundaryProfiles)?;
    let factory_sites = bounds
        .factory_boundary_profiles(classified.recipe())
        .map_err(|_error| Refusal::BoundaryProfiles)?;
    let hostname_factory_callback_sites = partition::hostname_profile_sites(&factory_sites);
    let hostname_validation_callback_sites = partition::hostname_profile_sites(&sites);
    bounds
        .check_own_source_populations()
        .map_err(|_error| Refusal::OwnSourcePopulations)?;
    let populations = bounds
        .program_populations()
        .map_err(|_error| Refusal::ProgramPopulations)?;
    let factory_wrapper_map_site = bounds.factory_wrapper_map_site().clone();
    let mut declaration = bind_populations(
        graph,
        body.owner,
        body.marker,
        populations.into_iter(),
        schedule.limits.serialized_bytes,
        hostname,
    )?;
    declaration.factory_wrapper_map_site = Some(factory_wrapper_map_site);
    declaration.hostname_factory_callback_sites = hostname_factory_callback_sites;
    declaration.hostname_validation_callback_sites = hostname_validation_callback_sites;
    let profiles = DeclarationProfiles {
        owner: body.owner.to_owned(),
        marker: body.marker.to_owned(),
        recipe: classified.recipe().clone(),
        sites,
        factory_sites,
        bounds: Ok(bounds),
    };
    Ok((declaration, profiles))
}

fn order_histories(
    rows: Vec<SearchHistory>,
    view: ValidationView<'_>,
) -> Result<Vec<SearchHistory>, Refusal> {
    let mut by_identity = BTreeMap::new();
    for row in rows {
        if by_identity.insert(row.identity.clone(), row).is_some() {
            return Err(Refusal::Programs);
        }
    }
    let mut ordered = Vec::new();
    for (identity, pattern, _) in view.programs() {
        let row = by_identity.remove(identity).ok_or(Refusal::Programs)?;
        if row.pattern != pattern {
            return Err(Refusal::Programs);
        }
        ordered.push(row);
    }
    if !by_identity.is_empty() {
        return Err(Refusal::Programs);
    }
    Ok(ordered)
}

#[cfg(test)]
mod tests {
    use super::super::context::CoordinatorOwnWork;
    use super::*;
    use crate::schema_validation::operations::source_syntax::OriginalCall;
    use serde_json::json;
    use std::iter::empty;
    use std::mem;
    use std::str::from_utf8;

    fn sources() -> ContextSources<'static> {
        ContextSources {
            native: super::super::NATIVE,
            budget: super::super::BUDGET,
            input: super::super::INPUT,
            json_size: super::super::JSON_SIZE,
            json_field: super::super::JSON_FIELD,
            exchange_schema: super::super::EXCHANGE_SCHEMA,
            exchange_run: super::super::EXCHANGE_RUN,
            exchange_split: super::super::EXCHANGE_SPLIT,
            exchange_limits: super::super::EXCHANGE_LIMITS,
            dispatch_generator: super::super::DISPATCH_GENERATOR,
            formats: super::super::FORMATS,
        }
    }

    fn changed(source: &[u8], from: &str, to: &str) -> Vec<u8> {
        let original = from_utf8(source).unwrap();
        assert_eq!(original.matches(from).count(), 1, "unique source control");
        original.replacen(from, to, 1).into_bytes()
    }

    #[test]
    fn fresh_dispatch_uses_source_limits_and_one_validation_per_cache() {
        let schedule = fresh_schedule(&sources()).unwrap();
        assert_eq!(
            (
                schedule.limits.serialized_bytes,
                schedule.limits.nodes,
                schedule.limits.depth
            ),
            (0x0001_0000, 4_096, 32)
        );
        assert_eq!(
            schedule.population,
            CoupledPopulation {
                factories: 1,
                validations: 1
            }
        );
        for (from, to) in [
            (
                "let mut cache = #marker::new_search_cache()?;",
                "let mut cache = #marker::new_search_cache()?; let _other = #marker::new_search_cache()?;",
            ),
            (
                "Some(#marker::is_valid(value, &mut cache))",
                "Some(#marker::is_valid(value, &mut cache) && #marker::is_valid(value, &mut cache))",
            ),
            (
                "#marker::is_valid(value, &mut cache)",
                "#marker::is_valid(value, &mut other)",
            ),
            (
                "#(#validators,)*\n                _ => None,",
                "#(#validators,)*\n                _ => Some(true),",
            ),
        ] {
            let dispatch = changed(sources().dispatch_generator, from, to);
            let supplied = ContextSources {
                dispatch_generator: &dispatch,
                ..sources()
            };
            assert_eq!(fresh_schedule(&supplied).err(), Some(Refusal::Dispatch));
        }
        for (from, to) in [
            (
                "serialized_bytes: 0x0001_0000",
                "serialized_bytes: 0x0001_0001",
            ),
            ("nodes: 4_096", "nodes: 4_097"),
            ("depth: 32", "depth: 33"),
        ] {
            let native = changed(sources().native, from, to);
            let supplied = ContextSources {
                native: &native,
                ..sources()
            };
            assert_eq!(
                fresh_schedule(&supplied).err(),
                Some(Refusal::ContextLimits)
            );
        }
        assert_retained_coordinator_sources(schedule);
        assert_retained_policy_drifts();
    }

    fn assert_retained_coordinator_sources(schedule: FreshSchedule) {
        use super::super::SourceRole;
        use crate::schema_validation::operations::source_syntax::tokens;

        let handoff = HistoryInspection {
            coordinator_source: schedule.coordinator_source,
            calls: SourceCallCensus {
                coordinator: schedule.coordinator,
                forwarding: schedule.forwarding,
                ..SourceCallCensus::default()
            },
            histories: Err(Refusal::Programs),
        };
        assert_eq!(handoff.histories.as_ref().err(), Some(&Refusal::Programs));
        let mut names = Vec::new();
        for (role, item) in handoff.coordinator_source.definitions() {
            if !matches!(
                role,
                SourceRole::Native | SourceRole::Input | SourceRole::Budget
            ) {
                continue;
            }
            if let syn::Item::Fn(function) = item {
                names.push(format!("{role:?}::{}", function.sig.ident));
            }
            if let syn::Item::Impl(implementation) = item {
                for member in &implementation.items {
                    if let syn::ImplItem::Fn(function) = member {
                        names.push(format!(
                            "{role:?}::{}::{}",
                            tokens(&implementation.self_ty),
                            function.sig.ident
                        ));
                    }
                }
            }
        }
        names.sort_unstable();
        assert_eq!(
            names.iter().map(String::as_str).collect::<Vec<_>>(),
            [
                "Budget::SchemaWorkBudget::evaluate",
                "Budget::SchemaWorkBudget::new",
                "Budget::SchemaWorkBudget::remaining",
                "Input::InputMeasurement::charge_bytes",
                "Input::InputMeasurement::charge_node",
                "Input::InputMeasurement::charge_string",
                "Input::InputMeasurement::check_string_len",
                "Input::InputMeasurement::enter_container",
                "Input::InputMeasurement::visit",
                "Input::measure_schema_input",
                "Native::native_schema_available",
                "Native::native_schema_required",
                "Native::validate_native_parameters",
            ]
        );
        context::assert_budget_setup_source(&handoff.coordinator_source);
        assert_retained_native_policy(&handoff);
        assert_native_budget_profiles(&handoff);
        assert_native_budget_work(&handoff);
        super::super::closure_env::tests::assert_native_closures(
            &handoff.coordinator_source,
            &handoff.calls,
        );
        super::super::preflight::tests::assert_preflight_site_roster(
            &handoff.coordinator_source,
            &handoff.calls,
        );
    }

    fn assert_retained_native_policy(handoff: &HistoryInspection) {
        use crate::schema_validation::operations::source_syntax::tokens;

        let policy = handoff.coordinator_source.native_policy().unwrap();
        assert_eq!(policy.function.sig.ident, "validate_native_parameters");
        let expected: syn::Expr = syn::parse_quote!(
            stats
                .serialized_bytes
                .checked_mul(16)
                .and_then(|bytes| {
                    let nodes = stats.nodes.checked_mul(128)?;
                    bytes.checked_add(nodes)
                })
                .and_then(|units| units.checked_add(1_024))
        );
        assert_eq!(tokens(policy.expression), tokens(&expected));
        let calls = &handoff.calls.coordinator["Native::validate_native_parameters"];
        assert_eq!(
            calls
                .iter()
                .filter(|call| call.expression == tokens(policy.expression))
                .count(),
            1
        );
    }

    fn assert_retained_policy_drifts() {
        for (from, to) in [
            ("checked_mul(16)", "checked_mul(17)"),
            ("checked_mul(128)", "checked_mul(129)"),
            ("checked_add(1_024)", "checked_add(1_025)"),
            ("let work = stats", "let other_work = stats"),
            (
                "pub fn validate_native_parameters<",
                "pub fn fake_validate_native_parameters<",
            ),
        ] {
            let native = changed(sources().native, from, to);
            let supplied = ContextSources {
                native: &native,
                ..sources()
            };
            assert_eq!(
                fresh_schedule(&supplied).err(),
                Some(Refusal::ContextLimits)
            );
        }
        let input = changed(
            sources().input,
            "pub fn measure_schema_input(",
            "pub fn fake_measure_schema_input(",
        );
        assert_eq!(
            fresh_schedule(&ContextSources {
                input: &input,
                ..sources()
            })
            .err(),
            Some(Refusal::ContextLimits)
        );
        let budget = changed(
            sources().budget,
            "pub fn evaluate<",
            "pub fn fake_evaluate<",
        );
        assert_eq!(
            fresh_schedule(&ContextSources {
                budget: &budget,
                ..sources()
            })
            .err(),
            Some(Refusal::ContextLimits)
        );
        assert_missing_retained_policy();
    }

    fn assert_missing_retained_policy() {
        use super::super::SourceRole;

        let matched = context::checked_definitions(&sources()).unwrap();
        let mut definitions = matched.definitions;
        let index = definitions
            .iter()
            .position(|(role, item)| {
                *role == SourceRole::Native
                    && matches!(item, syn::Item::Fn(function)
                        if function.sig.ident == "validate_native_parameters")
            })
            .unwrap();
        let removed = definitions.remove(index);
        assert!(
            matches!(removed, (SourceRole::Native, syn::Item::Fn(function))
            if function.sig.ident == "validate_native_parameters")
        );
        let missing = context::CoordinatorSources::retain(
            definitions,
            matched.native_initialization,
            matched.native_budget_setup,
        );
        assert_eq!(
            missing.native_policy().err(),
            Some(super::super::Refusal::SourceShape(SourceRole::Native))
        );
    }

    fn assert_native_budget_profiles(handoff: &HistoryInspection) {
        use super::super::CoordinatorStage;

        for attempts in [0, 7] {
            let projection = handoff.native_budget_profiles(attempts).unwrap();
            assert_eq!(projection.sites.len(), 20);
            assert_coordinator_population_groups(&projection, attempts);
            assert_coordinator_callback_bindings(&projection);
            assert_selected_native_roles(&projection);
        }
        assert!(
            handoff
                .native_budget_profiles(0)
                .unwrap()
                .sites
                .iter()
                .all(|site| site.stage != CoordinatorStage::Admitted)
        );
        assert_native_budget_call_drifts(handoff);
        assert_native_budget_source_drifts();
        assert_missing_readiness_type();
    }

    fn assert_coordinator_population_groups(
        projection: &super::super::CoordinatorProjection,
        attempts: u64,
    ) {
        use super::super::{CoordinatorHelper, CoordinatorStage};

        let mut groups: BTreeMap<(&str, &str), u64> = BTreeMap::new();
        let mut helpers = [0_u64; 5];
        for site in &projection.sites {
            let lane = match site.stage {
                CoordinatorStage::Attempt => {
                    assert_eq!(site.population_upper, attempts);
                    "attempt"
                }
                CoordinatorStage::Admitted => panic!("unproved admitted callback profile"),
            };
            let group_count = groups
                .entry((site.call.function.as_str(), lane))
                .or_insert(0);
            *group_count = group_count.checked_add(1).unwrap();
            let helper: usize = match site.helper {
                CoordinatorHelper::CheckedU64 => 0,
                CoordinatorHelper::FixedShell => 1,
                CoordinatorHelper::FixedPrimitive => {
                    panic!("preflight role in native-only projection")
                }
                CoordinatorHelper::IdentityResidual => 2,
                CoordinatorHelper::ReadinessRead => 3,
                CoordinatorHelper::ReadinessDecision => 4,
            };
            helpers[helper] = helpers[helper].checked_add(1).unwrap();
            assert_eq!(
                site.signature.result.inline_operand,
                format!("I_t({})", site.signature.result.rust_type)
            );
        }
        assert_eq!(helpers, [5, 8, 5, 1, 1]);
        assert_eq!(
            groups,
            BTreeMap::from([
                (("Native::validate_native_parameters", "attempt"), 15),
                (("Budget::SchemaWorkBudget::evaluate", "attempt"), 5),
            ])
        );
    }

    fn assert_selected_native_roles(projection: &super::super::CoordinatorProjection) {
        use super::super::CoordinatorHelper;

        assert_eq!(
            projection
                .sites
                .iter()
                .filter(|site| site.callback.is_some())
                .count(),
            6
        );
        assert_eq!(
            projection
                .sites
                .iter()
                .filter(|site| site.enclosing_callback.is_some())
                .count(),
            4
        );
        assert!(
            projection
                .unresolved_calls
                .iter()
                .any(|call| call.callee == "unwrap_or_else")
        );
        assert!(
            projection
                .unresolved_calls
                .iter()
                .any(|call| call.function == "Native::native_schema_available"
                    && call.callee == "is_some")
        );
        let decision = projection
            .sites
            .iter()
            .find(|site| site.helper == CoordinatorHelper::ReadinessDecision)
            .unwrap();
        assert_eq!(decision.expression, "INITIALIZED . get () != Some (& true)");
        assert_eq!(decision.signature.receiver.rust_type, "Option<&bool>");
        let primitive = projection
            .sites
            .iter()
            .find(|site| site.helper == CoordinatorHelper::CheckedU64)
            .unwrap();
        assert_eq!(primitive.call.callee, "checked_mul");
        assert_eq!(
            primitive.call.receiver.as_deref(),
            Some("stats . serialized_bytes")
        );
    }

    fn assert_coordinator_callback_bindings(projection: &super::super::CoordinatorProjection) {
        for site in &projection.sites {
            if let Some(callback) = &site.callback {
                assert_eq!(callback.identity.function, site.call.function);
                assert_eq!(callback.identity.ordinal, site.call.ordinal);
                assert_eq!(callback.identity.argument, 0);
                assert_eq!(site.call.arguments.first(), Some(&callback.expression));
                assert_eq!(callback.parameters.len(), 1);
                assert!(!callback.body.is_empty());
                assert_eq!(
                    callback.environment_operand,
                    format!(
                        "I_t(callback:{}#{}:arg0)",
                        site.call.function, site.call.ordinal
                    )
                );
                assert!(!callback.input.inline_operand.is_empty());
                assert!(!callback.output.inline_operand.is_empty());
            }
            if let Some(identity) = &site.enclosing_callback {
                assert!(projection.sites.iter().any(|parent| {
                    parent
                        .callback
                        .as_ref()
                        .is_some_and(|callback| callback.identity == *identity)
                }));
            }
            if let Some(residual) = &site.residual {
                assert!(!residual.representation.inline_operand.is_empty());
                assert!(!residual.destination.inline_operand.is_empty());
            }
        }
    }

    fn assert_native_budget_call_drifts(handoff: &HistoryInspection) {
        use crate::schema_validation::operations::source_syntax::OriginalCall;
        type Edit = fn(&mut OriginalCall);

        let function = "Native::validate_native_parameters";
        let calls = &handoff.calls.coordinator[function];
        let index = calls
            .iter()
            .position(|call| {
                call.callee == "checked_mul"
                    && call.receiver.as_deref() == Some("stats . serialized_bytes")
            })
            .unwrap();
        let edits: [Edit; 6] = [
            |call| call.function = "Native::fake".into(),
            |call| call.ordinal = usize::MAX,
            |call| call.callee = "checked_add".into(),
            |call| call.receiver = Some("stats . nodes".into()),
            |call| call.arguments = vec!["17".into()],
            |call| call.expression = "fake ()".into(),
        ];
        for edit in edits {
            let mut changed = handoff.calls.coordinator.clone();
            edit(&mut changed.get_mut(function).unwrap()[index]);
            assert_eq!(
                handoff
                    .coordinator_source
                    .native_budget_profiles(&changed, 0)
                    .err(),
                Some(super::super::Refusal::UnsupportedContext)
            );
        }
        let mut missing = handoff.calls.coordinator.clone();
        let removed = missing.get_mut(function).unwrap().remove(index);
        assert_eq!(removed.callee, "checked_mul");
        assert_eq!(
            handoff
                .coordinator_source
                .native_budget_profiles(&missing, 0)
                .err(),
            Some(super::super::Refusal::UnsupportedContext)
        );
    }

    fn coordinator_projection_fixture(
        sources: &ContextSources<'_>,
    ) -> Result<HistoryInspection, Refusal> {
        let schedule = fresh_schedule(sources)?;
        Ok(HistoryInspection {
            coordinator_source: schedule.coordinator_source,
            calls: SourceCallCensus {
                coordinator: schedule.coordinator,
                forwarding: schedule.forwarding,
                ..SourceCallCensus::default()
            },
            histories: Err(Refusal::Programs),
        })
    }

    fn assert_native_budget_source_drifts() {
        for (from, to) in [
            ("checked_mul(16)", "checked_add(16)"),
            ("bytes.checked_add(nodes)", "bytes.checked_sub(nodes)"),
            (
                "and_then(|units| units.checked_add(1_024))",
                "map(|units| units.checked_add(1_024))",
            ),
            (
                "map_err(|_error| NativeSchemaError::InvalidParameters)",
                "map_err(|_error| NativeSchemaError::Resource)",
            ),
            ("use std::sync::OnceLock;", "use std::sync::LazyLock;"),
            (
                "static INITIALIZED: OnceLock<bool>",
                "static INITIALIZED: OnceLock<u64>",
            ),
        ] {
            let native = changed(sources().native, from, to);
            let supplied = ContextSources {
                native: &native,
                ..sources()
            };
            let result = coordinator_projection_fixture(&supplied).and_then(|handoff| {
                handoff
                    .native_budget_profiles(0)
                    .map_err(|_error| Refusal::ContextLimits)
            });
            assert_eq!(result.err(), Some(Refusal::ContextLimits));
        }
        for (from, to) in [
            (
                "checked_sub(cost.work_units)",
                "checked_sub(cost.scratch_bytes)",
            ),
            (
                "|SchemaCostError::Overflow| SchemaEvaluationError::CostOverflow",
                "|SchemaCostError::Overflow| SchemaEvaluationError::AggregateWork",
            ),
            (
                "projected_cost: Result<SchemaEvaluationCost, SchemaCostError>",
                "projected_cost: Result<u64, SchemaCostError>",
            ),
        ] {
            let budget = changed(sources().budget, from, to);
            let supplied = ContextSources {
                budget: &budget,
                ..sources()
            };
            let result = coordinator_projection_fixture(&supplied).and_then(|handoff| {
                handoff
                    .native_budget_profiles(0)
                    .map_err(|_error| Refusal::ContextLimits)
            });
            assert_eq!(result.err(), Some(Refusal::ContextLimits));
        }
    }

    fn assert_missing_readiness_type() {
        use super::super::SourceRole;

        let matched = context::checked_definitions(&sources()).unwrap();
        let mut initialization = matched.native_initialization;
        let index = initialization
            .iter()
            .position(|(role, item)| {
                *role == SourceRole::Native
                    && matches!(item, syn::Item::Static(value)
                if value.ident == "INITIALIZED")
            })
            .unwrap();
        let removed = initialization.remove(index);
        assert!(
            matches!(removed, (SourceRole::Native, syn::Item::Static(value))
            if value.ident == "INITIALIZED")
        );
        let missing = context::CoordinatorSources::retain(
            matched.definitions,
            initialization,
            matched.native_budget_setup,
        );
        assert_eq!(
            missing.native_budget_profiles(&matched.calls, 0).err(),
            Some(super::super::Refusal::SourceShape(SourceRole::Native))
        );
    }

    fn assert_native_budget_work(handoff: &HistoryInspection) {
        use super::super::TransferScope;
        use crate::schema_validation::operations::premises::Premise;

        for entries in [0, 1] {
            let work = super::super::native_budget_work(
                &handoff.coordinator_source,
                &handoff.calls,
                entries,
            )
            .unwrap();
            assert_eq!(work.effects.len(), 20);
            assert_eq!(
                work.effects
                    .iter()
                    .filter(|term| term.premise == Premise::H)
                    .count(),
                7
            );
            assert_eq!(
                work.effects
                    .iter()
                    .filter(|term| term.premise == Premise::E)
                    .count(),
                13
            );
            assert!(
                work.effects
                    .iter()
                    .all(|term| term.population_upper == entries)
            );
            assert_eq!(work.transfers.len(), 51);
            assert_eq!(
                work.transfers
                    .iter()
                    .filter(|term| term.scope == TransferScope::CallbackEnvironmentUnresolved)
                    .count(),
                6
            );
            assert_eq!(
                work.transfers
                    .iter()
                    .filter(|term| term.covered_by.len() == 2)
                    .count(),
                5
            );
            assert!(
                work.transfers
                    .iter()
                    .all(|term| !term.representation.inline_operand.is_empty())
            );
            let own = work.own.as_ref().unwrap();
            assert_native_budget_own_events(own, entries);
            assert_coordinator_effect_sharing(&work);
        }
        super::super::source_events::tests::assert_finite_event_rules();
        assert_coordinator_effect_refusals(handoff);
        assert_owner_adapter_refinement(handoff);
        assert_native_budget_residual_integrity(handoff);
    }

    fn assert_native_budget_residual_integrity(handoff: &HistoryInspection) {
        use super::super::Refusal;

        for entries in [0, 1] {
            let source = &handoff.coordinator_source;
            let census = &handoff.calls.coordinator;
            let mut observed = source.native_budget_profiles(census, entries).unwrap();
            let additions = source.native_owner_sites(census, entries).unwrap();
            let owner = &additions.first().unwrap().call;
            observed.unresolved_calls.retain(|call| call != owner);
            observed.sites.extend(additions);
            assert!(!observed.unresolved_calls.is_empty());
            assert_eq!(
                source.check_native_budget_residual_integrity(census, &observed, entries),
                Ok(())
            );
            for index in 0..observed.unresolved_calls.len() {
                let removed = observed.unresolved_calls.remove(index);
                assert_eq!(
                    source.check_native_budget_residual_integrity(census, &observed, entries),
                    Err(Refusal::UnsupportedContext)
                );
                observed.unresolved_calls.insert(index, removed.clone());
                observed.unresolved_calls.push(removed.clone());
                assert_eq!(
                    source.check_native_budget_residual_integrity(census, &observed, entries),
                    Err(Refusal::UnsupportedContext)
                );
                assert!(observed.unresolved_calls.pop().is_some());
                observed.unresolved_calls[index].callee = "fake_unconsumed_call".to_owned();
                assert_eq!(
                    source.check_native_budget_residual_integrity(census, &observed, entries),
                    Err(Refusal::UnsupportedContext)
                );
                observed.unresolved_calls[index] = removed;
            }
            assert_native_budget_census_drift(handoff, &observed, entries);
            let retained = mem::take(&mut observed.unresolved_calls);
            assert_eq!(
                source.check_native_budget_residual_integrity(census, &observed, entries),
                Err(Refusal::UnsupportedContext)
            );
            observed.unresolved_calls = retained;
            assert_eq!(
                source.check_native_budget_residual_integrity(census, &observed, entries),
                Ok(())
            );
        }
    }

    fn assert_native_budget_census_drift(
        handoff: &HistoryInspection,
        observed: &super::super::CoordinatorProjection,
        entries: u64,
    ) {
        use super::super::Refusal;

        let source = &handoff.coordinator_source;
        for original in &observed.unresolved_calls {
            let mut census = handoff.calls.coordinator.clone();
            let calls = census.get_mut(&original.function).unwrap();
            let removed = calls.remove(original.ordinal);
            assert_eq!(&removed, original);
            assert_eq!(
                source.check_native_budget_residual_integrity(&census, observed, entries),
                Err(Refusal::UnsupportedContext)
            );
            census
                .get_mut(&original.function)
                .unwrap()
                .insert(original.ordinal, removed.clone());
            census
                .get_mut(&original.function)
                .unwrap()
                .push(removed.clone());
            assert_eq!(
                source.check_native_budget_residual_integrity(&census, observed, entries),
                Err(Refusal::UnsupportedContext)
            );
            assert!(census.get_mut(&original.function).unwrap().pop().is_some());
            census.get_mut(&original.function).unwrap()[original.ordinal]
                .arguments
                .push("fake_unmatched_argument".to_owned());
            assert_eq!(
                source.check_native_budget_residual_integrity(&census, observed, entries),
                Err(Refusal::UnsupportedContext)
            );
        }
        let mut census = handoff.calls.coordinator.clone();
        let row = observed.unresolved_calls.first().unwrap();
        assert!(
            census
                .insert("Native::fake_unmatched_scope".to_owned(), vec![row.clone()])
                .is_none()
        );
        assert_eq!(
            source.check_native_budget_residual_integrity(&census, observed, entries),
            Err(Refusal::UnsupportedContext)
        );
    }

    fn assert_owner_adapter_refinement(handoff: &HistoryInspection) {
        use super::super::{CoordinatorHelper, TransferPort, TransferScope};
        use crate::schema_validation::operations::premises::Premise;

        for entries in [0, 1] {
            let sites = handoff
                .coordinator_source
                .native_owner_sites(&handoff.calls.coordinator, entries)
                .unwrap();
            assert_eq!(sites.len(), 2);
            assert_eq!(
                sites.iter().map(|site| site.helper).collect::<Vec<_>>(),
                [
                    CoordinatorHelper::FixedShell,
                    CoordinatorHelper::IdentityResidual
                ]
            );
            assert!(sites.iter().all(|site| site.population_upper == entries));
            let adapter = sites.first().unwrap();
            let residual = sites.last().unwrap();
            assert_eq!(adapter.call, residual.call);
            assert_eq!(adapter.call.callee, "ok_or");
            assert_eq!(adapter.call.arguments, ["NativeSchemaError :: Unavailable"]);
            assert_eq!(adapter.signature.receiver.rust_type, "Option<&'static str>");
            assert_eq!(
                adapter
                    .signature
                    .arguments
                    .iter()
                    .map(|ty| ty.rust_type)
                    .collect::<Vec<_>>(),
                ["NativeSchemaError"]
            );
            assert_eq!(
                adapter.signature.result.rust_type,
                "Result<&'static str,NativeSchemaError>"
            );
            assert_eq!(residual.signature.result.rust_type, "&'static str");
            assert_eq!(
                residual.residual.as_ref().unwrap().destination.rust_type,
                "Result<(),NativeSchemaError>"
            );
            let projection = super::super::CoordinatorProjection {
                sites: sites.clone(),
                unresolved_calls: Vec::new(),
            };
            let (effects, transfers) =
                super::super::context::coordinator_effects(&projection).unwrap();
            assert_eq!(effects.len(), 2);
            assert!(effects.iter().all(|effect| effect.premise == Premise::E));
            assert_eq!(transfers.len(), 6);
            assert!(
                transfers
                    .iter()
                    .all(|transfer| transfer.scope == TransferScope::ApprovedFixedProtocol)
            );
            assert_eq!(
                transfers
                    .iter()
                    .filter(|transfer| transfer.port == TransferPort::Result)
                    .count(),
                1
            );
            assert_owner_call_drifts(handoff, &adapter.call, entries);
            assert_eq!(
                handoff
                    .coordinator_source
                    .native_owner_sites(&handoff.calls.coordinator, entries),
                Ok(sites)
            );
        }
    }

    fn assert_owner_call_drifts(
        handoff: &HistoryInspection,
        original: &OriginalCall,
        entries: u64,
    ) {
        use super::super::Refusal;

        enum Change {
            Missing,
            Duplicate,
            Ordinal,
            Arguments,
            Receiver,
        }
        for change in [
            Change::Missing,
            Change::Duplicate,
            Change::Ordinal,
            Change::Arguments,
            Change::Receiver,
        ] {
            let mut changed = handoff.calls.coordinator.clone();
            let calls = changed.get_mut(&original.function).unwrap();
            match change {
                Change::Missing => {
                    calls.remove(original.ordinal);
                }
                Change::Duplicate => calls.push(original.clone()),
                Change::Ordinal => calls[original.ordinal].ordinal = usize::MAX,
                Change::Arguments => calls[original.ordinal]
                    .arguments
                    .push("fake_extra_argument".to_owned()),
                Change::Receiver => {
                    calls[original.ordinal].receiver = Some("fake_other_receiver".to_owned());
                }
            }
            assert_eq!(
                handoff
                    .coordinator_source
                    .native_owner_sites(&changed, entries),
                Err(Refusal::UnsupportedContext)
            );
        }
    }

    fn assert_native_budget_own_events(own: &CoordinatorOwnWork, entries: u64) {
        use super::super::OwnPopulationBound;
        use super::super::source_events::Refusal as SourceEventRefusal;
        assert_eq!(own.plan.regions.len(), 10);
        assert_eq!(
            own.plan
                .events
                .iter()
                .filter(|event| event.covered_by.is_some())
                .count(),
            6
        );
        assert_eq!(
            own.populations
                .iter()
                .filter(|binding| binding.bound == OwnPopulationBound::NativeEntries)
                .count(),
            6
        );
        assert_eq!(
            own.populations
                .iter()
                .filter(|binding| binding.bound == OwnPopulationBound::BudgetEntries)
                .count(),
            2
        );
        assert_eq!(
            own.populations
                .iter()
                .filter(|binding| binding.bound == OwnPopulationBound::DebitEvents)
                .count(),
            1
        );
        assert_eq!(
            own.populations
                .iter()
                .filter(|binding| binding.bound == OwnPopulationBound::Unresolved)
                .count(),
            1
        );
        let known = own
            .populations
            .iter()
            .filter_map(|binding| {
                (binding.bound != OwnPopulationBound::Unresolved)
                    .then_some((binding.population.clone(), entries))
            })
            .collect();
        assert_eq!(
            own.plan.own_work(&known).err(),
            Some(SourceEventRefusal::PopulationRoster)
        );
    }

    fn assert_coordinator_effect_sharing(work: &super::super::CoordinatorWork) {
        use super::super::{CoordinatorHelper, TransferPort};

        let shared_results = work
            .transfers
            .iter()
            .filter(|term| term.port == TransferPort::Result && term.covered_by.len() == 2)
            .collect::<Vec<_>>();
        assert_eq!(shared_results.len(), 4);
        for result in shared_results {
            assert!(
                result
                    .covered_by
                    .iter()
                    .any(|owner| owner.helper == CoordinatorHelper::FixedShell)
            );
            assert!(
                result
                    .covered_by
                    .iter()
                    .any(|owner| owner.helper == CoordinatorHelper::IdentityResidual)
            );
        }
        let callback = work
            .transfers
            .iter()
            .find(|term| term.port == TransferPort::CallbackResult && term.covered_by.len() == 2)
            .unwrap();
        assert_eq!(callback.representation.rust_type, "Option<u64>");
        assert!(
            callback
                .covered_by
                .iter()
                .any(|owner| owner.helper == CoordinatorHelper::IdentityResidual)
        );
        assert!(
            !work
                .transfers
                .iter()
                .any(|term| term.covered_by.iter().any(|owner| matches!(
                    owner.helper,
                    CoordinatorHelper::ReadinessRead | CoordinatorHelper::ReadinessDecision
                )))
        );
        for event in work
            .own
            .as_ref()
            .unwrap()
            .plan
            .events
            .iter()
            .filter(|event| event.covered_by.is_some())
        {
            let owner = event.covered_by.as_ref().unwrap();
            assert_eq!(
                work.effects
                    .iter()
                    .filter(|term| format!(
                        "{}#{}:{:?}",
                        term.owner.function, term.owner.ordinal, term.owner.helper
                    ) == *owner)
                    .count(),
                1
            );
        }
    }

    fn assert_coordinator_effect_refusals(handoff: &HistoryInspection) {
        let mut duplicate = handoff.native_budget_profiles(0).unwrap();
        duplicate.sites.push(duplicate.sites[0].clone());
        assert_eq!(
            context::coordinator_effects(&duplicate).err(),
            Some(super::super::Refusal::UnsupportedContext)
        );
        let mut mismatch = handoff.native_budget_profiles(0).unwrap();
        let adapter = mismatch
            .sites
            .iter_mut()
            .find(|site| {
                site.call.function == "Native::validate_native_parameters"
                    && site.signature.result.rust_type
                        == "Result<SchemaInputStats,NativeSchemaError>"
            })
            .unwrap();
        adapter.signature.result.inline_operand = "I_t(fake_wrapper)".into();
        assert_eq!(
            context::coordinator_effects(&mismatch).err(),
            Some(super::super::Refusal::UnsupportedContext)
        );
    }

    #[test]
    fn hostname_history_is_guarded_and_fresh_not_callback_population() {
        let source = sources().formats;
        let pattern = r"^([a-zA-Z0-9]|[a-zA-Z0-9][a-zA-Z0-9\-]{0,61}[a-zA-Z0-9])(\.([a-zA-Z0-9]|[a-zA-Z0-9][a-zA-Z0-9\-]{0,61}[a-zA-Z0-9]))*$";
        assert_eq!(hostname_history(source, pattern), Ok((255, 1)));
        let mut retained = super::SourceHistories {
            input_limits: fresh_schedule(&sources()).unwrap().limits,
            hostname_source: source.to_vec(),
            searches: Vec::new(),
            declarations: Vec::new(),
            profiles: Vec::new(),
        };
        assert_eq!(retained.hostname_history(pattern), Ok((255, 1)));
        for (from, to) in [
            ("value.len() < 256", "value.len() <= 256"),
            (
                "let mut cache = pattern.create_cache();",
                "let mut cache = pattern.create_cache(); let _other = pattern.create_cache();",
            ),
            (".earliest(true)", ".earliest(false)"),
            (".pool_capacity(1)", ".pool_capacity(2)"),
        ] {
            let mutation = changed(source, from, to);
            assert_eq!(hostname_history(&mutation, pattern), Err(Refusal::Hostname));
            retained.hostname_source = mutation;
            assert_eq!(retained.hostname_history(pattern), Err(Refusal::Hostname));
            retained.hostname_source = source.to_vec();
            assert_eq!(retained.hostname_history(pattern), Ok((255, 1)));
        }
        assert_eq!(
            hostname_history(source, "^fake_changed$"),
            Err(Refusal::Hostname)
        );
        assert_eq!(
            retained.hostname_history("^fake_changed$"),
            Err(Refusal::Hostname)
        );
    }

    fn graph() -> Value {
        json!({"declarations": [{
            "owner": "fake_schema", "marker": "StagedSchema7", "programs": [
                {"symbol":"PATTERN_B", "identity":"fake:b", "pattern":"z$"},
                {"symbol":"PATTERN_A", "identity":"fake:a", "pattern":"^x"}
            ]
        }]})
    }

    fn bind(graph: &Value, bounds: &[(&str, u64)]) -> Result<Vec<SearchHistory>, Refusal> {
        bind_programs(
            graph,
            "fake_schema",
            "StagedSchema7",
            bounds.iter().copied(),
            29,
        )
    }

    #[test]
    fn program_histories_join_symbols_not_order_or_equal_patterns() {
        let bounds = [("__fake_impl::PATTERN_A", 7), ("__fake_impl::PATTERN_B", 0)];
        assert_eq!(
            bind(&graph(), &bounds),
            Ok(vec![
                SearchHistory {
                    identity: "fake:a".into(),
                    pattern: "^x".into(),
                    input_bytes: 29,
                    calls: 7
                },
                SearchHistory {
                    identity: "fake:b".into(),
                    pattern: "z$".into(),
                    input_bytes: 29,
                    calls: 0
                },
            ])
        );
        let mut equal = graph();
        equal["declarations"][0]["programs"][0]["pattern"] = json!("^x");
        let rows = bind(&equal, &bounds).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(
            (&rows[0].identity, rows[0].calls),
            (&"fake:a".to_owned(), 7)
        );
        assert_eq!(
            (&rows[1].identity, rows[1].calls),
            (&"fake:b".to_owned(), 0)
        );
        let mut reverse = bounds;
        reverse.reverse();
        let mut reversed = bind(&graph(), &reverse).unwrap();
        reversed.sort_by(|left, right| left.identity.cmp(&right.identity));
        assert_eq!((reversed[0].calls, reversed[1].calls), (7, 0));
        let mut no_programs = graph();
        no_programs["declarations"][0]["programs"] = json!([]);
        assert_eq!(bind(&no_programs, &[]), Ok(Vec::new()));

        assert_population_cases();
        assert_population_order(&equal, &no_programs);
    }

    type PopulationCase = (
        [(&'static str, u64, u64); 2],
        (u64, u64),
        (u64, u64, u64, u64, u64, u64),
    );

    const POPULATION_CASES: [PopulationCase; 10] = [
        (
            [
                ("__fake_impl::PATTERN_A", 3, 7),
                ("__fake_impl::PATTERN_B", 3, 0),
            ],
            (5, 10),
            (3, 7, 3, 0, 5, 10),
        ),
        (
            [
                ("__fake_impl::PATTERN_A", 9, 7),
                ("__fake_impl::PATTERN_B", 9, 0),
            ],
            (5, 10),
            (9, 7, 9, 0, 5, 10),
        ),
        (
            [
                ("__fake_impl::PATTERN_A", 3, 7),
                ("__fake_impl::PATTERN_B", 9, 0),
            ],
            (5, 10),
            (3, 7, 9, 0, 5, 10),
        ),
        (
            [
                ("__fake_impl::PATTERN_A", 3, 11),
                ("__fake_impl::PATTERN_B", 3, 0),
            ],
            (5, 10),
            (3, 11, 3, 0, 5, 10),
        ),
        (
            [
                ("__fake_impl::PATTERN_A", 3, 7),
                ("__fake_impl::PATTERN_B", 3, 0),
            ],
            (7, 14),
            (3, 7, 3, 0, 7, 14),
        ),
        (
            [
                ("__fake_impl::PATTERN_A", 3, 7),
                ("__fake_impl::PATTERN_B", 3, 0),
            ],
            (5, 15),
            (3, 7, 3, 0, 5, 15),
        ),
        (
            [
                ("__fake_impl::PATTERN_A", 0, 7),
                ("__fake_impl::PATTERN_B", 0, 0),
            ],
            (5, 10),
            (0, 7, 0, 0, 5, 10),
        ),
        (
            [
                ("__fake_impl::PATTERN_A", 3, 0),
                ("__fake_impl::PATTERN_B", 3, 0),
            ],
            (5, 10),
            (3, 0, 3, 0, 5, 10),
        ),
        (
            [
                ("__fake_impl::PATTERN_A", 3, 7),
                ("__fake_impl::PATTERN_B", 3, 0),
            ],
            (0, 0),
            (3, 7, 3, 0, 0, 0),
        ),
        (
            [
                ("__fake_impl::PATTERN_A", 3, 7),
                ("__fake_impl::PATTERN_B", 3, 0),
            ],
            (5, 0),
            (3, 7, 3, 0, 5, 0),
        ),
    ];

    fn assert_population_cases() {
        for (populations, hostname, expected) in POPULATION_CASES {
            assert_eq!(
                bind_populations(
                    &graph(),
                    "fake_schema",
                    "StagedSchema7",
                    populations.into_iter(),
                    29,
                    hostname,
                ),
                Ok(DeclarationHistory {
                    owner: "fake_schema".into(),
                    marker: "StagedSchema7".into(),
                    factory_wrapper_map_site: None,
                    hostname_factory_callback_sites: Vec::new(),
                    hostname_validation_callback_sites: Vec::new(),
                    programs: vec![
                        ProgramPopulation {
                            history: SearchHistory {
                                identity: "fake:a".into(),
                                pattern: "^x".into(),
                                input_bytes: 29,
                                calls: expected.1,
                            },
                            cache_constructions_upper: expected.0,
                        },
                        ProgramPopulation {
                            history: SearchHistory {
                                identity: "fake:b".into(),
                                pattern: "z$".into(),
                                input_bytes: 29,
                                calls: expected.3,
                            },
                            cache_constructions_upper: expected.2,
                        },
                    ],
                    hostname_callbacks_per_validation: expected.4,
                    hostname_callbacks_upper: expected.5,
                })
            );
        }
    }

    fn assert_population_order(equal: &Value, no_programs: &Value) {
        let populations = [
            ("__fake_impl::PATTERN_A", 3, 7),
            ("__fake_impl::PATTERN_B", 9, 0),
        ];
        let equal_rows = bind_populations(
            equal,
            "fake_schema",
            "StagedSchema7",
            populations.into_iter(),
            29,
            (5, 10),
        )
        .unwrap();
        assert_eq!(
            equal_rows
                .programs
                .iter()
                .map(|row| (
                    row.history.identity.as_str(),
                    row.history.pattern.as_str(),
                    row.history.input_bytes,
                    row.cache_constructions_upper,
                    row.history.calls,
                ))
                .collect::<Vec<_>>(),
            vec![("fake:a", "^x", 29, 3, 7), ("fake:b", "^x", 29, 9, 0)]
        );
        let reverse_rows = bind_populations(
            &graph(),
            "fake_schema",
            "StagedSchema7",
            populations.into_iter().rev(),
            29,
            (5, 10),
        )
        .unwrap();
        assert_eq!(
            reverse_rows
                .programs
                .iter()
                .map(|row| (
                    row.history.identity.as_str(),
                    row.history.pattern.as_str(),
                    row.history.input_bytes,
                    row.cache_constructions_upper,
                    row.history.calls,
                ))
                .collect::<Vec<_>>(),
            vec![("fake:b", "z$", 29, 9, 0), ("fake:a", "^x", 29, 3, 7)]
        );
        for (hostname, per_validation, total) in [((0, 0), 0, 0), ((5, 10), 5, 10)] {
            assert_eq!(
                bind_populations(
                    no_programs,
                    "fake_schema",
                    "StagedSchema7",
                    empty(),
                    29,
                    hostname,
                ),
                Ok(DeclarationHistory {
                    owner: "fake_schema".into(),
                    marker: "StagedSchema7".into(),
                    factory_wrapper_map_site: None,
                    programs: Vec::new(),
                    hostname_factory_callback_sites: Vec::new(),
                    hostname_validation_callback_sites: Vec::new(),
                    hostname_callbacks_per_validation: per_validation,
                    hostname_callbacks_upper: total,
                })
            );
        }
    }

    #[test]
    fn program_history_coverage_refuses_independent_owner_and_symbol_drift() {
        let bounds = [("__fake_impl::PATTERN_A", 7), ("__fake_impl::PATTERN_B", 0)];
        assert_eq!(bind(&graph(), &bounds).as_ref().map(|_| ()), Ok(()));
        assert_eq!(
            bind_populations(
                &graph(),
                "fake_schema",
                "StagedSchema7",
                bounds.iter().map(|&(program, calls)| (program, 3, calls)),
                29,
                (5, 10),
            )
            .as_ref()
            .map(|_| ()),
            Ok(())
        );
        for path in ["owner", "marker"] {
            let mut mutation = graph();
            mutation["declarations"][0][path] = json!("fake_other");
            assert_eq!(bind(&mutation, &bounds), Err(Refusal::Programs));
            assert_eq!(
                bind_populations(
                    &mutation,
                    "fake_schema",
                    "StagedSchema7",
                    bounds.iter().map(|&(program, calls)| (program, 3, calls)),
                    29,
                    (5, 10),
                ),
                Err(Refusal::Programs)
            );
        }
        for incomplete in [
            vec![("__fake_impl::PATTERN_A", 7)],
            vec![("__fake_impl::PATTERN_A", 7), ("__fake_impl::PATTERN_A", 0)],
            vec![("__fake_impl::PATTERN_A", 7), ("__fake_impl::OTHER", 0)],
        ] {
            assert_eq!(bind(&graph(), &incomplete), Err(Refusal::Programs));
            assert_eq!(
                bind_populations(
                    &graph(),
                    "fake_schema",
                    "StagedSchema7",
                    incomplete
                        .iter()
                        .map(|&(program, calls)| (program, 3, calls)),
                    29,
                    (5, 10),
                ),
                Err(Refusal::Programs)
            );
        }
        for extra in ["__fake_impl::PATTERN_A", "__fake_impl::OTHER"] {
            let mut surplus = bounds.to_vec();
            surplus.push((extra, 11));
            assert_eq!(bind(&graph(), &surplus), Err(Refusal::Programs));
            assert_eq!(
                bind_populations(
                    &graph(),
                    "fake_schema",
                    "StagedSchema7",
                    surplus.iter().map(|&(program, calls)| (program, 3, calls)),
                    29,
                    (5, 10),
                ),
                Err(Refusal::Programs)
            );
        }
        assert_duplicate_programs(&bounds);
    }

    fn assert_duplicate_programs(bounds: &[(&str, u64)]) {
        let mut duplicate = graph();
        let declaration = duplicate["declarations"][0].clone();
        duplicate["declarations"]
            .as_array_mut()
            .unwrap()
            .push(declaration);
        assert_eq!(bind(&duplicate, bounds), Err(Refusal::Programs));
        assert_eq!(
            bind_populations(
                &duplicate,
                "fake_schema",
                "StagedSchema7",
                bounds.iter().map(|&(program, calls)| (program, 3, calls)),
                29,
                (5, 10),
            ),
            Err(Refusal::Programs)
        );
        for field in ["symbol", "identity"] {
            let mut repeated_field = graph();
            repeated_field["declarations"][0]["programs"][1][field] =
                repeated_field["declarations"][0]["programs"][0][field].clone();
            assert_eq!(bind(&repeated_field, bounds), Err(Refusal::Programs));
            assert_eq!(
                bind_populations(
                    &repeated_field,
                    "fake_schema",
                    "StagedSchema7",
                    bounds.iter().map(|&(program, calls)| (program, 3, calls)),
                    29,
                    (5, 10),
                ),
                Err(Refusal::Programs)
            );
        }
        for field in ["symbol", "identity"] {
            let mut extra_program = graph();
            let mut extra = extra_program["declarations"][0]["programs"][0].clone();
            let mut supplied = bounds.to_vec();
            if field == "symbol" {
                extra["identity"] = json!("fake:extra");
            } else {
                extra["symbol"] = json!("OTHER");
                supplied.push(("__fake_impl::OTHER", 11));
            }
            extra_program["declarations"][0]["programs"]
                .as_array_mut()
                .unwrap()
                .push(extra);
            assert_eq!(bind(&extra_program, &supplied), Err(Refusal::Programs));
            assert_eq!(
                bind_populations(
                    &extra_program,
                    "fake_schema",
                    "StagedSchema7",
                    supplied.iter().map(|&(program, calls)| (program, 3, calls)),
                    29,
                    (5, 10),
                ),
                Err(Refusal::Programs)
            );
        }
    }
}
