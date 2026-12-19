//! Same-capture program/certificate correspondence, not premise authority.
//!
//! Finite histories are conditional caller DATA. Their association cannot
//! establish production call budgets, the full dependency tuple or any cost.
//! Certificates must be constructed from descriptor-owned patterns here, not
//! relabelled by callers. Existing outer source/capture checks still apply.

use super::Refusal as ContextRefusal;
use crate::schema_build::application::CapturedSeed;
use crate::schema_cache_bounds::NfaDimensions;
use crate::schema_residency::descriptor::ValidationView;
use crate::schema_selected_half_search::{
    CounterBound, HalfDirection, HalfSearchCertificate, HalfSearchError,
};
use crate::schema_validation::{
    handoff::{SourceInputs, check_seed},
    work,
};
use regex_automata::meta::Config;
use regex_automata::{MatchKind, nfa::thompson::WhichCaptures};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Program<'a> {
    identity: &'a str,
    pattern: &'a str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct History<'a> {
    pub identity: &'a str,
    pub pattern: &'a str,
    pub input_bytes: usize,
    pub calls: Option<usize>,
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct Association<'a, C> {
    pub identity: &'a str,
    pub pattern: &'a str,
    pub certificate: C,
}

// Pattern/direction/NFA/counter summary, not a complete certificate or cost input.
#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct ProgramCorrespondence {
    pub pattern: String,
    pub direction: HalfDirection,
    pub nfa: NfaDimensions,
    pub counters: CounterBound,
}

// Original, conditional input DATA. Native certificate byte/layout values
// remain native-only; this structure neither prices work nor certifies guests.
pub(in crate::schema_validation) struct CurrentPrograms<'a> {
    pub histories: work::SourceHistories,
    pub certificates: Vec<Association<'a, HalfSearchCertificate>>,
    pub configurations: Vec<(&'a str, &'a Config)>,
}

type DeclarationRows<'a> = BTreeMap<(&'a str, &'a str), &'a Value>;
type ProfileIndices<'a> = BTreeMap<(&'a str, &'a str), usize>;

struct DeclaredProgram<'a> {
    identity: &'a str,
    pattern: &'a str,
}

fn graph_text<'a>(row: &'a Value, field: &str) -> Result<&'a str, ContextRefusal> {
    row.get(field)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .ok_or(ContextRefusal::ProgramProfile)
}

fn declaration_rows(graph: &Value) -> Result<DeclarationRows<'_>, ContextRefusal> {
    let rows = graph
        .get("declarations")
        .and_then(Value::as_array)
        .ok_or(ContextRefusal::ProgramProfile)?;
    let mut declarations = BTreeMap::new();
    for row in rows {
        let key = (graph_text(row, "owner")?, graph_text(row, "marker")?);
        if declarations.insert(key, row).is_some() {
            return Err(ContextRefusal::ProgramProfile);
        }
    }
    Ok(declarations)
}

fn source_profile_indices<'a>(
    source: &'a work::SourceHistories,
    declarations: &DeclarationRows<'_>,
    declaration_count: usize,
) -> Result<ProfileIndices<'a>, ContextRefusal> {
    if declaration_count != declarations.len() || source.profiles.len() != declarations.len() {
        return Err(ContextRefusal::ProgramProfile);
    }
    let mut profiles = BTreeMap::new();
    for (index, profile) in source.profiles.iter().enumerate() {
        let key = (profile.owner.as_str(), profile.marker.as_str());
        if !declarations.contains_key(&key) || profiles.insert(key, index).is_some() {
            return Err(ContextRefusal::ProgramProfile);
        }
    }
    Ok(profiles)
}

fn declared_programs(graph: &Value) -> Result<BTreeMap<&str, DeclaredProgram<'_>>, ContextRefusal> {
    let rows = graph
        .get("programs")
        .and_then(Value::as_array)
        .ok_or(ContextRefusal::ProgramProfile)?;
    let mut programs = BTreeMap::new();
    let mut identities = BTreeSet::new();
    for row in rows {
        let symbol = graph_text(row, "symbol")?;
        let identity = graph_text(row, "identity")?;
        let program = DeclaredProgram {
            identity,
            pattern: graph_text(row, "pattern")?,
        };
        if !identities.insert(identity) || programs.insert(symbol, program).is_some() {
            return Err(ContextRefusal::ProgramProfile);
        }
    }
    Ok(programs)
}

fn generated_cache_populations(
    source: &work::SourceHistories,
    searches: &[work::SearchHistory],
    declaration: &work::DeclarationHistory,
    graph: &Value,
    bounds: &work::partition::CoupledSearchBounds,
) -> Result<Vec<(String, u64)>, ContextRefusal> {
    let declared = declared_programs(graph)?;
    let originals = bounds
        .program_populations()
        .map_err(|_error| ContextRefusal::ProgramProfile)?;
    if originals.len() != declared.len() || declaration.programs.len() != declared.len() {
        return Err(ContextRefusal::ProgramProfile);
    }
    let mut seen = BTreeSet::new();
    let mut populations = Vec::new();
    for (qualified, constructions, calls) in originals {
        // Only factory-bound local symbols need this adapter. Histories and
        // certificates retain the exact descriptor-qualified graph identity.
        let (_, symbol) = qualified
            .rsplit_once("::")
            .filter(|(module, symbol)| !module.is_empty() && !symbol.is_empty())
            .ok_or(ContextRefusal::ProgramProfile)?;
        let expected = declared.get(symbol).ok_or(ContextRefusal::ProgramProfile)?;
        if !seen.insert(expected.identity) {
            return Err(ContextRefusal::ProgramProfile);
        }
        let mut candidates = declaration
            .programs
            .iter()
            .filter(|row| row.history.identity == expected.identity);
        let population = candidates.next().ok_or(ContextRefusal::ProgramProfile)?;
        let flattened = searches
            .iter()
            .find(|row| row.identity == expected.identity)
            .ok_or(ContextRefusal::ProgramProfile)?;
        if candidates.next().is_some()
            || population.history != *flattened
            || population.history.pattern != expected.pattern
            || population.history.input_bytes != source.input_limits.serialized_bytes
            || population.history.calls != calls
            || population.cache_constructions_upper != constructions
        {
            return Err(ContextRefusal::ProgramProfile);
        }
        populations.push((expected.identity.to_owned(), constructions));
    }
    Ok(populations)
}

fn checked_source_declaration(
    source: &work::SourceHistories,
    searches: &[work::SearchHistory],
    declaration: &work::DeclarationHistory,
    profile_index: usize,
    graph: &Value,
) -> Result<Vec<(String, u64)>, ContextRefusal> {
    let profile = source
        .profiles
        .get(profile_index)
        .ok_or(ContextRefusal::ProgramProfile)?;
    let bounds = profile
        .bounds
        .as_ref()
        .map_err(|_error| ContextRefusal::ProgramProfile)?;
    bounds
        .check_own_source_populations()
        .map_err(|_error| ContextRefusal::ProgramProfile)?;
    let (callbacks_per_validation, callbacks) = bounds
        .hostname_populations(&profile.recipe)
        .map_err(|error| {
            if matches!(error, work::partition::CoupledRefusal::Overflow) {
                ContextRefusal::ProgramWork
            } else {
                ContextRefusal::ProgramProfile
            }
        })?;
    if bounds.node_cap() != source.input_limits.nodes
        || profile.owner != declaration.owner
        || profile.marker != declaration.marker
        || declaration.factory_wrapper_map_site.as_ref() != Some(bounds.factory_wrapper_map_site())
        || declaration.hostname_callbacks_per_validation != callbacks_per_validation
        || declaration.hostname_callbacks_upper != callbacks
        || !declaration.hostname_factory_callback_sites.is_empty()
        || declaration.hostname_factory_callback_sites
            != work::partition::hostname_profile_sites(&profile.factory_sites)
        || declaration.hostname_validation_callback_sites
            != work::partition::hostname_profile_sites(&profile.sites)
        || declaration.hostname_validation_callback_sites.is_empty()
            != (declaration.hostname_callbacks_per_validation == 0)
    {
        return Err(ContextRefusal::ProgramProfile);
    }
    generated_cache_populations(source, searches, declaration, graph, bounds)
}

fn check_population_searches(
    view: ValidationView<'_>,
    searches: &[work::SearchHistory],
    populations: &BTreeMap<String, u64>,
    source: &work::SourceHistories,
) -> Result<(), ContextRefusal> {
    let (hostname, hostname_pattern) = view.runtime_hostname();
    let hostname_bounds = source
        .hostname_history(hostname_pattern)
        .map_err(|_error| ContextRefusal::ProgramProfile)?;
    let expected = view
        .programs()
        .map(|(identity, pattern, _)| (identity, pattern))
        .collect::<BTreeMap<_, _>>();
    if expected.is_empty()
        || expected.len() != view.programs().count()
        || searches.len() != expected.len()
        || populations.len() != expected.len()
    {
        return Err(ContextRefusal::ProgramProfile);
    }
    let mut seen = BTreeSet::new();
    for search in searches {
        let pattern = expected
            .get(search.identity.as_str())
            .ok_or(ContextRefusal::ProgramProfile)?;
        if !seen.insert(search.identity.as_str())
            || !populations.contains_key(&search.identity)
            || search.pattern != *pattern
            || (search.identity == hostname
                && (search.input_bytes, search.calls) != hostname_bounds)
        {
            return Err(ContextRefusal::ProgramProfile);
        }
    }
    Ok(())
}

// Borrow the original source rows and independent F/V bounds. Conditional
// candidate DATA cannot replace their original captured source association.
pub(super) fn cache_populations(
    view: ValidationView<'_>,
    searches: &[work::SearchHistory],
    declarations: &[work::DeclarationHistory],
    source: &work::SourceHistories,
) -> Result<BTreeMap<String, u64>, ContextRefusal> {
    if searches != source.searches.as_slice() || declarations != source.declarations.as_slice() {
        return Err(ContextRefusal::ProgramProfile);
    }
    cache_populations_for_rows(view, searches, declarations, source)
}

// The actual inner checker shares the original typed profiles/Recipes while
// consuming these DATA rows. Tests edit only the rows, not source authority.
pub(super) fn cache_populations_for_rows(
    view: ValidationView<'_>,
    searches: &[work::SearchHistory],
    declarations: &[work::DeclarationHistory],
    source: &work::SourceHistories,
) -> Result<BTreeMap<String, u64>, ContextRefusal> {
    let limits = source.input_limits;
    if (limits.serialized_bytes, limits.nodes, limits.depth) != (0x0001_0000, 4_096, 32) {
        return Err(ContextRefusal::ProgramProfile);
    }
    let roster = declaration_rows(view.graph())?;
    let profiles = source_profile_indices(source, &roster, declarations.len())?;
    let mut seen = BTreeSet::new();
    let mut populations = BTreeMap::new();
    let mut callbacks = 0_u64;
    for declaration in declarations {
        let key = (declaration.owner.as_str(), declaration.marker.as_str());
        if !seen.insert(key) {
            return Err(ContextRefusal::ProgramProfile);
        }
        let graph = roster.get(&key).ok_or(ContextRefusal::ProgramProfile)?;
        let index = *profiles.get(&key).ok_or(ContextRefusal::ProgramProfile)?;
        for (identity, count) in
            checked_source_declaration(source, searches, declaration, index, graph)?
        {
            if populations.insert(identity, count).is_some() {
                return Err(ContextRefusal::ProgramProfile);
            }
        }
        callbacks = callbacks
            .checked_add(declaration.hostname_callbacks_upper)
            .ok_or(ContextRefusal::ProgramWork)?;
    }
    let (hostname, _) = view.runtime_hostname();
    if populations.insert(hostname.to_owned(), callbacks).is_some() {
        return Err(ContextRefusal::ProgramProfile);
    }
    check_population_searches(view, searches, &populations, source)?;
    populations
        .values()
        .try_fold(0_u64, |total, count| total.checked_add(*count))
        .ok_or(ContextRefusal::ProgramWork)?;
    Ok(populations)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct ProgramEngineInputs {
    pub eager_bytes: usize,
    pub heap_peak_bytes: usize,
    pub map_buckets: usize,
    pub cache_histories: u64,
    pub search_multiplier: u64,
}

// Retain only original certificate dimensions and source populations. These
// numeric observations do not clone a certificate or supply a target layout.
pub(super) fn retain_engine_inputs(
    view: ValidationView<'_>,
    current: &CurrentPrograms<'_>,
) -> Result<BTreeMap<String, ProgramEngineInputs>, ContextRefusal> {
    let source = &current.histories;
    let populations = cache_populations(view, &source.searches, &source.declarations, source)?;
    if populations.len() != current.certificates.len() {
        return Err(ContextRefusal::ProgramProfile);
    }
    let (hostname, _) = view.runtime_hostname();
    let mut retained = BTreeMap::new();
    for original in &current.certificates {
        let certificate = &original.certificate;
        let histories = *populations
            .get(original.identity)
            .ok_or(ContextRefusal::ProgramProfile)?;
        let peak = certificate
            .eager_bytes
            .checked_add(certificate.active_peak)
            .and_then(|total| total.checked_add(certificate.inactive_fresh_peak))
            .ok_or(ContextRefusal::ProgramWork)?;
        if peak != certificate.peak || peak == 0 || certificate.work_dimensions.map_buckets == 0 {
            return Err(ContextRefusal::ProgramProfile);
        }
        let inputs = ProgramEngineInputs {
            eager_bytes: certificate.eager_bytes,
            heap_peak_bytes: certificate.peak,
            map_buckets: certificate.work_dimensions.map_buckets,
            cache_histories: histories,
            search_multiplier: if original.identity == hostname {
                histories
            } else {
                1
            },
        };
        if retained
            .insert(original.identity.to_owned(), inputs)
            .is_some()
        {
            return Err(ContextRefusal::ProgramProfile);
        }
    }
    Ok(retained)
}

// Consume the actual declared configuration and source-proved dimensions,
// not defaults reconstructed by the certificate builder or fixture bindings.
pub(in crate::schema_validation) fn check_program_context(
    view: ValidationView<'_>,
    programs: &CurrentPrograms<'_>,
) -> Result<(), ContextRefusal> {
    let limits = programs.histories.input_limits;
    if (limits.serialized_bytes, limits.nodes, limits.depth) != (0x0001_0000, 4_096, 32) {
        return Err(ContextRefusal::Cap);
    }
    let retained = view
        .programs()
        .map(|(id, pattern, nfas)| (id, (pattern, nfas)))
        .collect::<BTreeMap<_, _>>();
    let expected = retained.keys().copied().collect::<BTreeSet<_>>();
    let certificates = programs
        .certificates
        .iter()
        .map(|row| row.identity)
        .collect::<BTreeSet<_>>();
    let configurations = programs
        .configurations
        .iter()
        .map(|(id, _)| *id)
        .collect::<BTreeSet<_>>();
    let histories = programs
        .histories
        .searches
        .iter()
        .map(|row| (row.identity.as_str(), row))
        .collect::<BTreeMap<_, _>>();
    let history_ids = histories.keys().copied().collect::<BTreeSet<_>>();
    if expected.is_empty()
        || certificates != expected
        || configurations != expected
        || history_ids != expected
        || programs.certificates.len() != expected.len()
        || programs.configurations.len() != expected.len()
        || programs.histories.searches.len() != expected.len()
    {
        return Err(ContextRefusal::ProgramProfile);
    }
    for row in &programs.certificates {
        let &(pattern, [forward, reverse]) = retained
            .get(row.identity)
            .ok_or(ContextRefusal::ProgramProfile)?;
        let history = histories
            .get(row.identity)
            .ok_or(ContextRefusal::ProgramProfile)?;
        let input_bytes = usize::try_from(history.input_bytes)
            .map_err(|_error| ContextRefusal::ProgramProfile)?;
        let calls =
            usize::try_from(history.calls).map_err(|_error| ContextRefusal::ProgramProfile)?;
        let counters = CounterBound::new(input_bytes, Some(calls), usize::MAX)
            .map_err(|_error| ContextRefusal::ProgramProfile)?;
        let active = match row.certificate.direction {
            HalfDirection::CoreForward => forward,
            HalfDirection::ReverseAnchored => reverse,
        };
        let dimensions =
            NfaDimensions::from_nfa(active).map_err(|_error| ContextRefusal::ProgramProfile)?;
        if row.pattern != pattern
            || history.pattern != pattern
            || row.certificate.counters != counters
            || row.certificate.work_dimensions.nfa != dimensions
        {
            return Err(ContextRefusal::ProgramProfile);
        }
    }
    for (_, config) in &programs.configurations {
        if config.get_nfa_size_limit() != Some(0x0001_0000)
            || config.get_hybrid_cache_capacity() != 0x0001_0000
            || config.get_pool_capacity() != 1
        {
            return Err(ContextRefusal::Cap);
        }
        if config.get_match_kind() != regex_automata::MatchKind::LeftmostFirst {
            return Err(ContextRefusal::SearchMode);
        }
    }
    let retained_configurations = view.program_configurations().collect::<BTreeMap<_, _>>();
    if retained_configurations.len() != expected.len()
        || retained_configurations
            .keys()
            .copied()
            .collect::<BTreeSet<_>>()
            != expected
    {
        return Err(ContextRefusal::ProgramProfile);
    }
    for (identity, config) in &programs.configurations {
        let retained_config = retained_configurations
            .get(identity)
            .ok_or(ContextRefusal::ProgramProfile)?;
        check_configuration_binding(config, retained_config)?;
    }
    Ok(())
}

#[derive(Debug, Eq, PartialEq)]
struct EffectiveConfiguration {
    match_kind: MatchKind,
    flags: [bool; 7],
    limits: [Option<usize>; 4],
    hybrid_bytes: usize,
    pool: usize,
    line_terminator: u8,
}

fn effective_configuration(config: &Config) -> Result<EffectiveConfiguration, ContextRefusal> {
    if config.get_prefilter().is_some()
        || !matches!(config.get_which_captures(), WhichCaptures::All)
    {
        return Err(ContextRefusal::ProgramProfile);
    }
    Ok(EffectiveConfiguration {
        match_kind: config.get_match_kind(),
        flags: [
            config.get_utf8_empty(),
            config.get_auto_prefilter(),
            config.get_byte_classes(),
            config.get_hybrid(),
            config.get_dfa(),
            config.get_onepass(),
            config.get_backtrack(),
        ],
        limits: [
            config.get_nfa_size_limit(),
            config.get_onepass_size_limit(),
            config.get_dfa_size_limit(),
            config.get_dfa_state_limit(),
        ],
        hybrid_bytes: config.get_hybrid_cache_capacity(),
        pool: config.get_pool_capacity(),
        line_terminator: config.get_line_terminator(),
    })
}

// Public effective settings, not Debug output or private unset-state equality.
pub(in crate::schema_validation) fn check_configuration_binding(
    actual: &Config,
    retained: &Config,
) -> Result<(), ContextRefusal> {
    if effective_configuration(actual)? == effective_configuration(retained)? {
        Ok(())
    } else {
        Err(ContextRefusal::ProgramProfile)
    }
}

pub(in crate::schema_validation) struct CurrentProgramInspection<'a> {
    pub coordinator_source: work::CoordinatorSources,
    pub calls: work::SourceCallCensus,
    pub programs: Result<CurrentPrograms<'a>, Refusal>,
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Refusal {
    Binding,
    Coverage,
    SourceHistory(work::HistoryRefusal),
    HistoryWidth,
    Pattern(String),
    History {
        program: String,
        reason: HalfSearchError,
    },
    Certificate {
        program: String,
        reason: HalfSearchError,
    },
}

pub(in crate::schema_validation) fn inspect_current_programs<'a>(
    inputs: &SourceInputs<'_>,
    seed: &CapturedSeed,
    view: ValidationView<'a>,
) -> Result<CurrentProgramInspection<'a>, Refusal> {
    let inspection =
        work::inspect_source_histories(inputs, seed, view).map_err(Refusal::SourceHistory)?;
    Ok(CurrentProgramInspection {
        coordinator_source: inspection.coordinator_source,
        calls: inspection.calls,
        programs: bind_inspected_programs(seed, view, inspection.histories),
    })
}

fn bind_inspected_programs<'a>(
    seed: &CapturedSeed,
    view: ValidationView<'a>,
    source_histories: Result<work::SourceHistories, work::HistoryRefusal>,
) -> Result<CurrentPrograms<'a>, Refusal> {
    let histories = source_histories.map_err(Refusal::SourceHistory)?;
    let supplied = histories
        .searches
        .iter()
        .map(|row| {
            Ok(History {
                identity: &row.identity,
                pattern: &row.pattern,
                input_bytes: usize::try_from(row.input_bytes)
                    .map_err(|_error| Refusal::HistoryWidth)?,
                calls: Some(usize::try_from(row.calls).map_err(|_error| Refusal::HistoryWidth)?),
            })
        })
        .collect::<Result<Vec<_>, Refusal>>()?;
    let certificates = bind_current(seed, view, &supplied)?;
    if certificates.iter().any(|row| {
        row.certificate.work_dimensions.nfa.states == 0
            || row.certificate.work_dimensions.map_buckets == 0
    }) {
        return Err(Refusal::Coverage);
    }
    Ok(CurrentPrograms {
        histories,
        certificates,
        configurations: view.program_configurations().collect(),
    })
}

fn associate<'a, C>(
    programs: &[Program<'a>],
    histories: &[History<'_>],
    mut derive: impl FnMut(Program<'a>, History<'_>) -> Result<C, HalfSearchError>,
) -> Result<Vec<Association<'a, C>>, Refusal> {
    if programs.is_empty() || programs.len() != histories.len() {
        return Err(Refusal::Coverage);
    }
    let mut expected = BTreeSet::new();
    for program in programs {
        if program.identity.is_empty()
            || program.pattern.is_empty()
            || !expected.insert(program.identity)
        {
            return Err(Refusal::Coverage);
        }
    }
    let mut supplied = BTreeMap::new();
    for history in histories {
        if !expected.contains(history.identity)
            || supplied.insert(history.identity, *history).is_some()
        {
            return Err(Refusal::Coverage);
        }
    }
    // Complete correspondence and history checks precede every constructor.
    let mut checked = Vec::with_capacity(programs.len());
    for program in programs {
        let history = supplied
            .get(program.identity)
            .copied()
            .ok_or(Refusal::Coverage)?;
        if history.pattern != program.pattern {
            return Err(Refusal::Pattern(program.identity.to_owned()));
        }
        CounterBound::new(history.input_bytes, history.calls, usize::MAX).map_err(|reason| {
            Refusal::History {
                program: program.identity.to_owned(),
                reason,
            }
        })?;
        checked.push((*program, history));
    }
    checked
        .into_iter()
        .map(|(program, history)| {
            let certificate = derive(program, history).map_err(|reason| Refusal::Certificate {
                program: program.identity.to_owned(),
                reason,
            })?;
            Ok(Association {
                identity: program.identity,
                pattern: program.pattern,
                certificate,
            })
        })
        .collect()
}

fn associate_checked<'a, C>(
    programs: &[Program<'a>],
    histories: &[History<'_>],
    mut recheck: impl FnMut() -> Result<(), Refusal>,
    derive: impl FnMut(Program<'a>, History<'_>) -> Result<C, HalfSearchError>,
) -> Result<Vec<Association<'a, C>>, Refusal> {
    recheck()?;
    let provisional = associate(programs, histories, derive);
    recheck()?;
    provisional
}

pub(in crate::schema_validation) fn bind_current<'a>(
    seed: &CapturedSeed,
    view: ValidationView<'a>,
    histories: &[History<'_>],
) -> Result<Vec<Association<'a, HalfSearchCertificate>>, Refusal> {
    let programs = view
        .programs()
        .map(|(identity, pattern, _)| Program { identity, pattern })
        .collect::<Vec<_>>();
    associate_checked(
        &programs,
        histories,
        || {
            let seed_result = check_seed(seed, view);
            let view_result = view.recheck();
            seed_result.map_err(|_error| Refusal::Binding)?;
            view_result.map_err(|_error| Refusal::Binding)
        },
        |program, history| {
            HalfSearchCertificate::from_pattern(program.pattern, history.input_bytes, history.calls)
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn programs() -> [Program<'static>; 2] {
        [
            Program {
                identity: "fake_generated",
                pattern: "^a+$",
            },
            Program {
                identity: "fake_hostname",
                pattern: "^b+$",
            },
        ]
    }

    fn histories() -> [History<'static>; 2] {
        [
            History {
                identity: "fake_generated",
                pattern: "^a+$",
                input_bytes: 17,
                calls: Some(2),
            },
            History {
                identity: "fake_hostname",
                pattern: "^b+$",
                input_bytes: 5,
                calls: Some(3),
            },
        ]
    }

    fn witness(
        program: Program<'_>,
        history: History<'_>,
    ) -> Result<(usize, Option<usize>), HalfSearchError> {
        if program.identity != history.identity || program.pattern != history.pattern {
            return Err(HalfSearchError::Configuration);
        }
        Ok((history.input_bytes, history.calls))
    }

    #[test]
    fn descriptor_order_and_exact_patterns_drive_certificate_construction() {
        let programs = programs();
        let histories = histories();
        let mut calls = Vec::new();
        let result = associate(
            &programs,
            &[histories[1], histories[0]],
            |program, history| {
                calls.push((program, history.input_bytes, history.calls));
                witness(program, history)
            },
        );
        assert_eq!(
            result,
            Ok(vec![
                Association {
                    identity: "fake_generated",
                    pattern: "^a+$",
                    certificate: (17, Some(2))
                },
                Association {
                    identity: "fake_hostname",
                    pattern: "^b+$",
                    certificate: (5, Some(3))
                },
            ])
        );
        assert_eq!(
            calls,
            [(programs[0], 17, Some(2)), (programs[1], 5, Some(3))]
        );
        for index in 0..2 {
            let mut changed = histories;
            assert_eq!(changed[index].pattern, programs[index].pattern);
            changed[index].pattern = "^changed+$";
            let refused = associate(&programs, &changed, |_, _| -> Result<(), HalfSearchError> {
                panic!("pattern drift must precede every certificate call")
            });
            assert_eq!(
                refused,
                Err(Refusal::Pattern(programs[index].identity.into()))
            );
        }
    }

    #[test]
    fn every_program_requires_one_history_before_any_certificate_call() {
        let programs = programs();
        let histories = histories();
        assert_eq!(
            associate(&programs, &histories, witness)
                .as_ref()
                .map(|_| ()),
            Ok(())
        );
        let mut variants = vec![Vec::new()];
        for index in 0..2 {
            let mut missing = histories.to_vec();
            assert_eq!(missing.remove(index), histories[index]);
            variants.push(missing);
            let mut duplicate = histories.to_vec();
            duplicate.push(histories[index]);
            variants.push(duplicate);
            let mut substituted = histories.to_vec();
            assert_eq!(substituted[index].identity, programs[index].identity);
            substituted[index].identity = "fake_unowned";
            variants.push(substituted);
        }
        let mut extra = histories.to_vec();
        extra.push(History {
            identity: "fake_extra",
            ..histories[0]
        });
        variants.push(extra);
        let equal_count_duplicate = vec![histories[0], histories[0]];
        assert_eq!(equal_count_duplicate.len(), histories.len());
        variants.push(equal_count_duplicate);
        for changed in variants {
            assert_ne!(changed.as_slice(), histories.as_slice());
            assert_eq!(
                associate(&programs, &changed, |_, _| -> Result<(), HalfSearchError> {
                    panic!("coverage refusal must precede every certificate call")
                }),
                Err(Refusal::Coverage)
            );
        }
        for expected in [vec![], vec![programs[0], programs[0]]] {
            assert_eq!(
                associate(&expected, &histories, witness),
                Err(Refusal::Coverage)
            );
        }
    }

    #[test]
    fn finite_histories_refuse_missing_zero_and_overflow_before_derivation() {
        let programs = programs();
        let histories = histories();
        assert_eq!(
            associate(&programs, &histories, witness)
                .as_ref()
                .map(|_| ()),
            Ok(())
        );
        for index in 0..2 {
            for (bytes, calls, reason) in [
                (9, None, HalfSearchError::MissingSearchBudget),
                (9, Some(0), HalfSearchError::InvalidSearchBudget),
                (usize::MAX, Some(1), HalfSearchError::ProgressArithmetic),
                (
                    usize::MAX.checked_div(2).unwrap().checked_add(1).unwrap(),
                    Some(2),
                    HalfSearchError::ProgressArithmetic,
                ),
            ] {
                let mut changed = histories;
                changed[index].input_bytes = bytes;
                changed[index].calls = calls;
                assert_ne!(changed[index], histories[index]);
                assert_eq!(
                    associate(&programs, &changed, |_, _| -> Result<(), HalfSearchError> {
                        panic!("all history bounds must be checked before derivation")
                    }),
                    Err(Refusal::History {
                        program: programs[index].identity.into(),
                        reason
                    })
                );
            }
        }
        let errors: [fn() -> HalfSearchError; 3] = [
            || HalfSearchError::Strategy,
            || HalfSearchError::EmptyMatches,
            || HalfSearchError::Configuration,
        ];
        for reason in errors {
            let refused = associate(&programs, &histories, |program, _| {
                if program.identity == "fake_hostname" {
                    Err(reason())
                } else {
                    Ok(())
                }
            });
            assert_eq!(
                refused,
                Err(Refusal::Certificate {
                    program: "fake_hostname".into(),
                    reason: reason()
                })
            );
        }
    }

    #[test]
    fn identical_patterns_do_not_merge_distinct_program_histories() {
        let programs = [
            Program {
                identity: "fake_first",
                pattern: "^shared+$",
            },
            Program {
                identity: "fake_second",
                pattern: "^shared+$",
            },
        ];
        let histories = [
            History {
                identity: "fake_first",
                pattern: "^shared+$",
                input_bytes: 3,
                calls: Some(2),
            },
            History {
                identity: "fake_second",
                pattern: "^shared+$",
                input_bytes: 11,
                calls: Some(7),
            },
        ];
        assert_eq!(
            associate(&programs, &histories, witness),
            Ok(vec![
                Association {
                    identity: "fake_first",
                    pattern: "^shared+$",
                    certificate: (3, Some(2))
                },
                Association {
                    identity: "fake_second",
                    pattern: "^shared+$",
                    certificate: (11, Some(7))
                },
            ])
        );
        assert_binding_and_nonempty_controls(programs, histories);
    }

    fn assert_binding_and_nonempty_controls(
        programs: [Program<'_>; 2],
        histories: [History<'_>; 2],
    ) {
        // A returned constructor error still closes the same binding window.
        for closing_failure in [false, true] {
            let mut checks = Vec::new();
            let mut constructors = Vec::new();
            let result = associate_checked(
                &programs,
                &histories,
                || {
                    checks.push(());
                    if closing_failure && checks.len() == 2 {
                        Err(Refusal::Binding)
                    } else {
                        Ok(())
                    }
                },
                |program, _| -> Result<(), HalfSearchError> {
                    constructors.push(program.identity);
                    Err(HalfSearchError::Strategy)
                },
            );
            assert_eq!(checks.len(), 2);
            assert_eq!(constructors, ["fake_first"]);
            assert_eq!(
                result,
                Err(if closing_failure {
                    Refusal::Binding
                } else {
                    Refusal::Certificate {
                        program: "fake_first".into(),
                        reason: HalfSearchError::Strategy,
                    }
                })
            );
        }
        let mut checks = Vec::new();
        assert_eq!(
            associate_checked(
                &programs,
                &histories,
                || {
                    checks.push(());
                    Err(Refusal::Binding)
                },
                |_, _| -> Result<(), HalfSearchError> {
                    panic!("opening refusal must precede construction")
                }
            ),
            Err(Refusal::Binding)
        );
        assert_eq!(checks.len(), 1);
        assert_eq!(
            associate(&[], &[], |_, _| -> Result<(), HalfSearchError> {
                panic!("an empty roster is not a vacuous association")
            }),
            Err(Refusal::Coverage)
        );
        for empty_identity in [false, true] {
            let mut invalid_programs = programs;
            let mut invalid_histories = histories;
            if empty_identity {
                assert!(!invalid_programs[0].identity.is_empty());
                invalid_programs[0].identity = "";
                invalid_histories[0].identity = "";
            } else {
                assert!(!invalid_programs[0].pattern.is_empty());
                invalid_programs[0].pattern = "";
                invalid_histories[0].pattern = "";
            }
            assert_eq!(
                associate(
                    &invalid_programs,
                    &invalid_histories,
                    |_, _| -> Result<(), HalfSearchError> {
                        panic!("empty labels refuse even when both inputs agree")
                    }
                ),
                Err(Refusal::Coverage)
            );
        }
    }
}
