//! Consumed generated-work composition under the original source window.
//! Layout operands come from existing component/type owners. Evaluated native
//! operands exercise arithmetic, not guest authority or `CommonSourceComplete`.
//! Applicability (including completed-readiness ordering and backend) remains
//! with the enclosing original-source/type owners; these are conditional units,
//! never proof that those separate requirements passed.
//! External format scopes must supply their own complete non-engine per-call
//! work; a missing or multiply assigned scope refuses, including at zero calls.

use super::{CurrentPremiseObservation, Refusal, WorkLedger, helpers, programs};
use crate::schema_validation::{
    operations::model::{Binding, Site},
    stack::{FormatDependencyProfile, FormatFunction, FormatSlot, FormatSlotKind, FormatStackData},
    work::{
        DeclarationHistory, DeclarationProfiles, FormatWorkProjection, ProgramPopulation,
        SearchHistory, SourceCallCensus, SourceHistories, format_work_projection,
        partition::{
            self, GeneratedBodyWorkInputs, GeneratedBoundaryWorkInput, GeneratedEnvironmentWork,
            GeneratedFactoryOwnerRole, GeneratedWorkRole, PropertyNonJson,
        },
        source_events::Population,
        source_refusal,
    },
};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Deref;

mod known_helpers;
pub(in crate::schema_validation) mod symbolic;

#[cfg(test)]
pub(in crate::schema_validation) use tests::assert_extra_accumulation;

pub(in crate::schema_validation) type DeclarationKey = (String, String);

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::schema_validation) enum GeneratedLayoutKey {
    MetaCache,
    Input,
    UuidSlice,
    UuidOut,
    UuidResult,
    Environment {
        owner: String,
        marker: String,
        site: Site,
    },
    FormatEnvironment {
        function: FormatFunction,
        lexical: Vec<usize>,
    },
    FactoryCache {
        owner: String,
        marker: String,
        representation: FactoryRepresentation,
        cache_type: String,
    },
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::schema_validation) enum FactoryRepresentation {
    InputOption,
    OutputOption,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct GeneratedTransferOperand {
    // Complete representation from the existing component/type layout owner.
    pub inline_bytes: Option<u64>,
    // That owner's actual selected source protocol, bounded by approved M<=4.
    pub handoffs_upper: u64,
}

pub(in crate::schema_validation) struct GeneratedWorkLayouts {
    pub cache_inline_bytes: Option<usize>,
    pub transfers: BTreeMap<GeneratedLayoutKey, GeneratedTransferOperand>,
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct GeneratedBoundaryWork {
    pub declarations: BTreeMap<DeclarationKey, WorkLedger>,
    pub total: WorkLedger,
    pub input_caps: [u64; 2],
    pub sources: BTreeMap<DeclarationKey, GeneratedBodyWorkInputs>,
    pub layout_requirements: BTreeSet<GeneratedLayoutKey>,
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum GeneratedWorkRefusal {
    Premise(Refusal),
    Source,
    Roster,
    MissingLayout(GeneratedLayoutKey),
    ScopeEffect,
    Overflow,
}

impl From<Refusal> for GeneratedWorkRefusal {
    fn from(refusal: Refusal) -> Self {
        Self::Premise(refusal)
    }
}

const OWN: &[usize] = &[0, 1, 5];
const HELPER: &[usize] = &[0, 1, 5, 6, 7, 10, 12];
const ITERATOR: &[usize] = &[0, 1, 2, 3, 5, 6, 7, 10, 12];
const LOOKUP: &[usize] = &[3, 6];
const ENGINE: &[usize] = &[3, 6, 10, 11, 12, 13];
const FORMAT: &[usize] = &[0, 1, 2, 5, 6, 7, 10, 12];

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct GeneratedWorkSource {
    pub declarations: BTreeMap<DeclarationKey, GeneratedBodyWorkInputs>,
    pub formats: FormatWorkProjection,
    // F=L is heap_peak_bytes + the named I_meta_cache operand, never heap alone.
    pub engine: BTreeMap<String, super::ProgramEngineDiagnostic>,
}

// Borrow the same checked observation; this view adds no capture or authority.
pub(in crate::schema_validation) struct Observation<'a>(&'a CurrentPremiseObservation);

impl Deref for Observation<'_> {
    type Target = CurrentPremiseObservation;

    fn deref(&self) -> &Self::Target {
        self.0
    }
}

impl<'observation> Observation<'observation> {
    pub(super) fn new(current: &'observation CurrentPremiseObservation) -> Self {
        Self(current)
    }

    pub(in crate::schema_validation) fn generated_work_source(
        &self,
        histories: &SourceHistories,
        formats: &FormatStackData,
        calls: &SourceCallCensus,
    ) -> Result<GeneratedWorkSource, GeneratedWorkRefusal> {
        self.check_generated_source_caps(histories)
            .inspect_err(|_error| source_refusal("generated_work_source/caps", None))?;
        self.check_generated_populations(histories)
            .inspect_err(|_error| source_refusal("generated_work_source/populations", None))?;
        let mut declarations = BTreeMap::new();
        for profile in &histories.profiles {
            let key = (profile.owner.clone(), profile.marker.clone());
            let input = generated_body_work(profile, self.caps.nodes).inspect_err(|_error| {
                source_refusal(
                    "generated_work_source/body",
                    Some((&profile.owner, &profile.marker)),
                );
            })?;
            if declarations.insert(key, input).is_some() {
                return Err(GeneratedWorkRefusal::Roster);
            }
        }
        let source_formats =
            format_work_projection(formats, calls, self.caps.bytes).map_err(|_error| {
                source_refusal("generated_work_source/formats", None);
                GeneratedWorkRefusal::Source
            })?;
        let engine = self
            .program_engine_diagnostics(None)
            .inspect_err(|_error| source_refusal("generated_work_source/engine", None))?;
        Ok(GeneratedWorkSource {
            declarations,
            formats: source_formats,
            engine,
        })
    }

    fn check_generated_populations(
        &self,
        histories: &SourceHistories,
    ) -> Result<(), GeneratedWorkRefusal> {
        let roster = self.generated_engine_roster(histories)?;
        let mut hostname = 0_u64;
        let mut seen = BTreeSet::new();
        for profile in &histories.profiles {
            let key = (profile.owner.clone(), profile.marker.clone());
            if !seen.insert(key.clone()) {
                return Err(GeneratedWorkRefusal::Roster);
            }
            let declaration = roster
                .declarations
                .get(&key)
                .ok_or(GeneratedWorkRefusal::Roster)?;
            let bounds = profile.bounds.as_ref().map_err(|_error| {
                source_refusal(
                    "generated_populations/bounds",
                    Some((&profile.owner, &profile.marker)),
                );
                GeneratedWorkRefusal::Source
            })?;
            let programs = bounds.program_populations().map_err(|_error| {
                source_refusal(
                    "generated_populations/program_populations",
                    Some((&profile.owner, &profile.marker)),
                );
                GeneratedWorkRefusal::Source
            })?;
            if programs.len() != declaration.programs.len() {
                return Err(GeneratedWorkRefusal::Roster);
            }
            for ((local, fresh, calls), program) in programs.into_iter().zip(&declaration.programs)
            {
                check_program_source(&key, local, fresh, calls, program, &roster.searches)?;
                let actual = self
                    .program_engine_inputs
                    .get(&program.history.identity)
                    .ok_or(GeneratedWorkRefusal::Roster)?;
                if actual.cache_histories != fresh || actual.search_multiplier != 1 {
                    return Err(GeneratedWorkRefusal::Roster);
                }
            }
            hostname = hostname
                .checked_add(generated_hostname_population(profile, declaration)?)
                .ok_or(GeneratedWorkRefusal::Overflow)?;
        }
        let actual = self
            .program_engine_inputs
            .get(roster.hostname)
            .ok_or(GeneratedWorkRefusal::Roster)?;
        if hostname != actual.cache_histories
            || hostname != actual.search_multiplier
            || seen.len() != roster.declarations.len()
        {
            return Err(GeneratedWorkRefusal::Roster);
        }
        Ok(())
    }

    pub(in crate::schema_validation) fn generated_boundary_work(
        &self,
        histories: &SourceHistories,
        layouts: &GeneratedWorkLayouts,
        formats: &FormatWorkProjection,
    ) -> Result<GeneratedBoundaryWork, GeneratedWorkRefusal> {
        self.check_generated_source_caps(histories)?;
        if layouts.cache_inline_bytes.is_none() {
            return Err(GeneratedWorkRefusal::MissingLayout(
                GeneratedLayoutKey::MetaCache,
            ));
        }
        let engine = self.generated_engine_parts(histories, layouts.cache_inline_bytes)?;
        let mut declarations = BTreeMap::new();
        let mut sources = BTreeMap::new();
        let mut used_layouts = BTreeSet::from([GeneratedLayoutKey::MetaCache]);
        for profile in &histories.profiles {
            let key = (profile.owner.clone(), profile.marker.clone());
            let parts = engine.get(&key).ok_or(GeneratedWorkRefusal::Roster)?;
            let input = generated_body_work(profile, self.caps.nodes)?;
            let mut total = [0; 14];
            self.generated_declaration_work(
                profile,
                &input,
                parts,
                &mut ExtraRows {
                    layouts,
                    formats,
                    used_layouts: &mut used_layouts,
                    total: &mut total,
                },
            )?;
            if sources.insert(key.clone(), input).is_some()
                || declarations.insert(key, ledger(total)).is_some()
            {
                return Err(GeneratedWorkRefusal::Roster);
            }
        }
        if declarations.len() != engine.len()
            || used_layouts.len()
                != layouts
                    .transfers
                    .len()
                    .checked_add(1)
                    .ok_or(GeneratedWorkRefusal::Overflow)?
        {
            return Err(GeneratedWorkRefusal::Roster);
        }
        generated_result(
            declarations,
            sources,
            [self.caps.bytes, self.caps.nodes],
            used_layouts,
        )
    }

    fn check_generated_source_caps(
        &self,
        histories: &SourceHistories,
    ) -> Result<(), GeneratedWorkRefusal> {
        super::check_constants(&self.constants)?;
        super::check_approved_caps(&self.caps)?;
        if histories.profiles.is_empty()
            || histories.input_limits.serialized_bytes != self.caps.bytes
            || histories.input_limits.nodes != self.caps.nodes
        {
            return Err(GeneratedWorkRefusal::Roster);
        }
        Ok(())
    }

    fn generated_declaration_work(
        &self,
        profile: &DeclarationProfiles,
        input: &GeneratedBodyWorkInputs,
        engine: &[WorkLedger],
        context: &mut ExtraRows<'_>,
    ) -> Result<(), GeneratedWorkRefusal> {
        let key = (profile.owner.clone(), profile.marker.clone());
        *context.total = generated_own_source(profile, input)?;
        self.generated_factory_owners(input, context.total)?;
        for environment in &input.environments {
            self.generated_environment_work(&key, environment, context)?;
        }
        self.generated_boundary_rows(&key, &input.boundaries, context)?;
        for contribution in engine {
            add_work(context.total, contribution, ENGINE, 1)?;
        }
        let property = input
            .property
            .property_visits_upper()
            .map_err(|_error| GeneratedWorkRefusal::Source)?;
        set_semantics(context.total, property, input.absence)
    }

    fn generated_boundary_rows(
        &self,
        key: &DeclarationKey,
        rows: &[GeneratedBoundaryWorkInput],
        context: &mut ExtraRows<'_>,
    ) -> Result<(), GeneratedWorkRefusal> {
        for row in rows {
            if !known_helpers::accumulate(
                &self.constants,
                [self.caps.bytes, self.caps.nodes],
                &row.role,
                row.invocations_upper,
                context.total,
            )? {
                self.generated_additional_row(key, rows, row, context)?;
            }
        }
        Ok(())
    }

    fn generated_additional_row(
        &self,
        key: &DeclarationKey,
        rows: &[GeneratedBoundaryWorkInput],
        row: &GeneratedBoundaryWorkInput,
        context: &mut ExtraRows<'_>,
    ) -> Result<(), GeneratedWorkRefusal> {
        match &row.role {
            GeneratedWorkRole::EngineConstruction | GeneratedWorkRole::EngineSearch { .. } => {}
            GeneratedWorkRole::Readiness => {
                let work = helpers::shell(
                    &self.constants,
                    helpers::Shell::Readiness,
                    row.invocations_upper,
                    &[],
                )
                .map_err(|_error| GeneratedWorkRefusal::ScopeEffect)?;
                add_work(context.total, &work, HELPER, 1)?;
            }
            GeneratedWorkRole::InputNew { lineage } => {
                check_input_chain(rows, row, lineage)?;
                let request = GeneratedLayoutKey::Input;
                let transfers = transfer(context.layouts, &request)?;
                context.used_layouts.insert(request);
                let work = helpers::shell(
                    &self.constants,
                    helpers::Shell::Input,
                    row.invocations_upper,
                    &[transfers],
                )
                .map_err(|_error| GeneratedWorkRefusal::ScopeEffect)?;
                add_work(context.total, &work, HELPER, 1)?;
            }
            GeneratedWorkRole::InputEarliest { lineage } => check_input_origin(rows, row, lineage)?,
            GeneratedWorkRole::FactoryMap { inner, outer } => {
                let work = self.generated_factory_map_work(
                    key,
                    row.invocations_upper,
                    inner,
                    outer,
                    context,
                )?;
                add_work(context.total, &work, HELPER, 1)?;
            }
            GeneratedWorkRole::Format(kind) => {
                let work = self.generated_format_work(*kind, context)?;
                add_work(context.total, &work, FORMAT, row.invocations_upper)?;
            }
            GeneratedWorkRole::A1(_)
            | GeneratedWorkRole::R1(_)
            | GeneratedWorkRole::N1(_)
            | GeneratedWorkRole::J1 { .. }
            | GeneratedWorkRole::I1 { .. } => {
                return Err(GeneratedWorkRefusal::ScopeEffect);
            }
        }
        Ok(())
    }

    fn generated_factory_map_work(
        &self,
        key: &DeclarationKey,
        calls: u64,
        inner: &str,
        outer: &str,
        context: &mut ExtraRows<'_>,
    ) -> Result<WorkLedger, GeneratedWorkRefusal> {
        let requests = factory_layout_requests(key, inner, outer);
        let transfers = requests
            .iter()
            .map(|request| transfer(context.layouts, request))
            .collect::<Result<Vec<_>, _>>()?;
        context.used_layouts.extend(requests);
        helpers::shell(
            &self.constants,
            helpers::Shell::OptionResult,
            calls,
            &transfers,
        )
        .map_err(|_error| GeneratedWorkRefusal::ScopeEffect)
    }

    fn generated_factory_owners(
        &self,
        input: &GeneratedBodyWorkInputs,
        total: &mut [u64; 14],
    ) -> Result<(), GeneratedWorkRefusal> {
        let factory = input.own.last().ok_or(GeneratedWorkRefusal::Roster)?;
        for owner in &input.factory_owners {
            let construction = WorkLedger {
                construction_visits: Some(1),
                ..WorkLedger::default()
            };
            add_work(total, &construction, &[10], factory.population)?;
            match &owner.role {
                GeneratedFactoryOwnerRole::Struct { fields } => {
                    let shell = helpers::retirement(
                        &self.constants,
                        helpers::RetirementShell::Struct { fields: *fields },
                        &[],
                    )
                    .map_err(|_error| GeneratedWorkRefusal::ScopeEffect)?;
                    add_work(total, &shell, HELPER, factory.population)?;
                }
                // The exact input Some tag is consumed by the matched E map.
                // Child aggregates are separate rows; meta::Cache payloads P2/G.
                GeneratedFactoryOwnerRole::OptionInput { .. } => {}
            }
        }
        Ok(())
    }

    fn generated_environment_work(
        &self,
        key: &DeclarationKey,
        environment: &GeneratedEnvironmentWork,
        context: &mut ExtraRows<'_>,
    ) -> Result<(), GeneratedWorkRefusal> {
        let request = GeneratedLayoutKey::Environment {
            owner: key.0.clone(),
            marker: key.1.clone(),
            site: environment.site.clone(),
        };
        let operand = transfer(context.layouts, &request)?;
        context.used_layouts.insert(request);
        let work = environment_units(&self.constants, environment.fields_upper, operand)?;
        add_work(context.total, &work, HELPER, environment.creations_upper)
    }

    fn generated_format_work(
        &self,
        kind: PropertyNonJson,
        context: &mut ExtraRows<'_>,
    ) -> Result<WorkLedger, GeneratedWorkRefusal> {
        let function = match kind {
            PropertyNonJson::UuidBytes => FormatFunction::Uuid,
            PropertyNonJson::HostnameBytes => FormatFunction::Hostname,
            PropertyNonJson::Readiness
            | PropertyNonJson::CacheConstruction
            | PropertyNonJson::RegexInput
            | PropertyNonJson::RegexHalfSearch => return Err(GeneratedWorkRefusal::ScopeEffect),
        };
        if context.formats.serialized_bytes_cap != self.caps.bytes {
            return Err(GeneratedWorkRefusal::Roster);
        }
        let formats = context.formats;
        let source = formats
            .functions
            .get(&function)
            .ok_or(GeneratedWorkRefusal::Source)?;
        let own = source
            .own
            .own_work(&source.populations)
            .map_err(|_error| GeneratedWorkRefusal::Source)?;
        let mut total = [0; 14];
        add_work(&mut total, &own, OWN, 1)?;
        for slot in &source.slots {
            if slot.function != function || slot.profile != format_profile(slot.kind) {
                return Err(GeneratedWorkRefusal::ScopeEffect);
            }
            if let Some((work, axes)) = self.generated_format_slot(slot, context)? {
                add_work(&mut total, &work, axes, 1)?;
            }
        }
        for region in &source.own.regions {
            if let Population::Callback(site) = &region.population {
                let fields = match function {
                    FormatFunction::Uuid => 0,
                    FormatFunction::Hostname => 1,
                };
                let request = GeneratedLayoutKey::FormatEnvironment {
                    function,
                    lexical: site.lexical.clone(),
                };
                let operand = transfer(context.layouts, &request)?;
                context.used_layouts.insert(request);
                let work = environment_units(&self.constants, fields, operand)?;
                add_work(&mut total, &work, HELPER, 1)?;
            }
        }
        if let Some(elements) = source.decoded_elements {
            let constructions = elements
                .checked_add(1)
                .ok_or(GeneratedWorkRefusal::Overflow)?;
            let initialization = WorkLedger {
                copied_bytes: Some(elements),
                construction_visits: Some(constructions),
                ..WorkLedger::default()
            };
            add_work(&mut total, &initialization, &[7, 10], 1)?;
        }
        Ok(ledger(total))
    }

    fn generated_format_slot(
        &self,
        slot: &FormatSlot,
        context: &mut ExtraRows<'_>,
    ) -> Result<Option<(WorkLedger, &'static [usize])>, GeneratedWorkRefusal> {
        use FormatSlotKind as Kind;
        let work = match slot.kind {
            Kind::UuidPrefix => {
                helpers::uuid_prefix(&self.constants, self.caps.bytes, self.caps.bytes, 1, 1)
                    .map_err(|_error| GeneratedWorkRefusal::ScopeEffect)?
            }
            Kind::UuidParser => self.generated_u1_work()?,
            Kind::HostnameLength => {
                helpers::shell(&self.constants, helpers::Shell::Primitive, 1, &[])
                    .map_err(|_error| GeneratedWorkRefusal::ScopeEffect)?
            }
            Kind::HostnameReadiness => {
                helpers::shell(&self.constants, helpers::Shell::Readiness, 1, &[])
                    .map_err(|_error| GeneratedWorkRefusal::ScopeEffect)?
            }
            Kind::HostnameBorrow | Kind::HostnameResult => {
                self.a1_source_effects(&[(partition::AccessorHelper::Fixed, 1)])?
            }
            Kind::HostnameOption => {
                self.a1_source_effects(&[(partition::AccessorHelper::OptionShell, 1)])?
            }
            Kind::UuidAsBytes | Kind::UuidAsOut | Kind::UuidResult | Kind::HostnameInput => {
                return self
                    .generated_format_transfer(slot.kind, context)
                    .map(|effect| Some((effect, HELPER)));
            }
            // The prefix owns Bytes/any/ASCII as a whole. Borrowed scalar and
            // metadata retirement stays in the selected complete H/E/T scopes.
            // These engine slots keep the original P1/P2/G owner, charged once.
            Kind::UuidBytes
            | Kind::UuidAscii
            | Kind::BorrowedCleanup
            | Kind::EngineCacheCreate
            | Kind::EngineSearch
            | Kind::EngineCacheDrop => return Ok(None),
        };
        let axes = if slot.kind == Kind::UuidPrefix || slot.kind == Kind::UuidParser {
            FORMAT
        } else {
            HELPER
        };
        Ok(Some((work, axes)))
    }

    fn generated_format_transfer(
        &self,
        kind: FormatSlotKind,
        context: &mut ExtraRows<'_>,
    ) -> Result<WorkLedger, GeneratedWorkRefusal> {
        let (request, shell) = match kind {
            FormatSlotKind::UuidAsBytes => {
                (GeneratedLayoutKey::UuidSlice, helpers::Shell::UuidView)
            }
            FormatSlotKind::UuidAsOut => (GeneratedLayoutKey::UuidOut, helpers::Shell::UuidView),
            FormatSlotKind::UuidResult => {
                (GeneratedLayoutKey::UuidResult, helpers::Shell::OptionResult)
            }
            FormatSlotKind::HostnameInput => (GeneratedLayoutKey::Input, helpers::Shell::Input),
            FormatSlotKind::UuidBytes
            | FormatSlotKind::UuidPrefix
            | FormatSlotKind::UuidAscii
            | FormatSlotKind::UuidParser
            | FormatSlotKind::BorrowedCleanup
            | FormatSlotKind::HostnameLength
            | FormatSlotKind::HostnameReadiness
            | FormatSlotKind::HostnameBorrow
            | FormatSlotKind::HostnameOption
            | FormatSlotKind::HostnameResult
            | FormatSlotKind::EngineCacheCreate
            | FormatSlotKind::EngineSearch
            | FormatSlotKind::EngineCacheDrop => return Err(GeneratedWorkRefusal::ScopeEffect),
        };
        let operand = transfer(context.layouts, &request)?;
        context.used_layouts.insert(request);
        helpers::shell(&self.constants, shell, 1, &[operand])
            .map_err(|_error| GeneratedWorkRefusal::ScopeEffect)
    }

    fn generated_u1_work(&self) -> Result<WorkLedger, GeneratedWorkRefusal> {
        u1_bounded_per_call(&self.constants, self.caps.bytes)
    }

    fn generated_engine_parts(
        &self,
        histories: &SourceHistories,
        inline: Option<usize>,
    ) -> Result<BTreeMap<DeclarationKey, Vec<WorkLedger>>, GeneratedWorkRefusal> {
        let original = self.program_engine_work(inline)?;
        let inline_bytes = inline.ok_or(GeneratedWorkRefusal::ScopeEffect)?;
        let roster = self.generated_engine_roster(histories)?;
        let hostname = roster.hostname;
        let mut parts = BTreeMap::new();
        let mut totals = BTreeMap::new();
        let mut hostname_histories = 0_u64;
        for profile in &histories.profiles {
            let key = (profile.owner.clone(), profile.marker.clone());
            let declaration = roster
                .declarations
                .get(&key)
                .ok_or(GeneratedWorkRefusal::Roster)?;
            let bounds = profile
                .bounds
                .as_ref()
                .map_err(|_error| GeneratedWorkRefusal::Source)?;
            let populations = bounds
                .program_populations()
                .map_err(|_error| GeneratedWorkRefusal::Source)?;
            if populations.len() != declaration.programs.len() {
                return Err(GeneratedWorkRefusal::Roster);
            }
            let mut body = Vec::new();
            for (population, program) in populations.into_iter().zip(&declaration.programs) {
                let work =
                    generated_program_work(&key, population, program, &roster.searches, &original)?;
                accumulate_engine(&mut totals, &program.history.identity, &work)?;
                body.push(work);
            }
            let callbacks = generated_hostname_population(profile, declaration)?;
            hostname_histories = hostname_histories
                .checked_add(callbacks)
                .ok_or(GeneratedWorkRefusal::Overflow)?;
            let work = self.generated_hostname_part(hostname, callbacks, inline_bytes)?;
            accumulate_engine(&mut totals, hostname, &work)?;
            body.push(work);
            if parts.insert(key, body).is_some() {
                return Err(GeneratedWorkRefusal::Roster);
            }
        }
        let host_source = self
            .program_engine_inputs
            .get(hostname)
            .ok_or(GeneratedWorkRefusal::Roster)?;
        if hostname_histories != host_source.cache_histories
            || hostname_histories != host_source.search_multiplier
            || parts.len() != roster.declarations.len()
            || totals.len() != original.len()
        {
            return Err(GeneratedWorkRefusal::Roster);
        }
        check_engine_totals(&totals, &original)?;
        Ok(parts)
    }

    fn generated_engine_roster<'a>(
        &self,
        histories: &'a SourceHistories,
    ) -> Result<EngineRoster<'a>, GeneratedWorkRefusal> {
        let mut generated = BTreeSet::new();
        let mut declarations = BTreeMap::new();
        for row in &histories.declarations {
            let key = (row.owner.clone(), row.marker.clone());
            if declarations.insert(key, row).is_some() {
                return Err(GeneratedWorkRefusal::Roster);
            }
            for program in &row.programs {
                if !generated.insert(program.history.identity.as_str()) {
                    return Err(GeneratedWorkRefusal::Roster);
                }
            }
        }
        let mut searches = BTreeMap::new();
        for row in &histories.searches {
            let program = self
                .programs
                .get(&row.identity)
                .ok_or(GeneratedWorkRefusal::Roster)?;
            let calls = u64::try_from(program.counters.calls)
                .map_err(|_error| GeneratedWorkRefusal::Overflow)?;
            let bytes = u64::try_from(program.counters.searched_bytes)
                .map_err(|_error| GeneratedWorkRefusal::Overflow)?;
            if program.pattern != row.pattern
                || row.calls != calls
                || row
                    .input_bytes
                    .checked_mul(row.calls)
                    .ok_or(GeneratedWorkRefusal::Overflow)?
                    != bytes
            {
                return Err(GeneratedWorkRefusal::Roster);
            }
            if searches.insert(row.identity.as_str(), row).is_some() {
                return Err(GeneratedWorkRefusal::Roster);
            }
        }
        if searches
            .keys()
            .copied()
            .ne(self.programs.keys().map(String::as_str))
        {
            return Err(GeneratedWorkRefusal::Roster);
        }
        let remaining = searches
            .keys()
            .copied()
            .filter(|identity| !generated.contains(identity))
            .collect::<Vec<_>>();
        let [hostname] = remaining.as_slice() else {
            return Err(GeneratedWorkRefusal::Roster);
        };
        Ok(EngineRoster {
            declarations,
            searches,
            hostname,
        })
    }

    fn generated_hostname_part(
        &self,
        identity: &str,
        histories: u64,
        inline: usize,
    ) -> Result<WorkLedger, GeneratedWorkRefusal> {
        let program = self
            .programs
            .get(identity)
            .ok_or(GeneratedWorkRefusal::Roster)?;
        let original = self
            .program_engine_inputs
            .get(identity)
            .ok_or(GeneratedWorkRefusal::Roster)?;
        // Original dimensions stay with the same owner; only the disjoint
        // declaration's source callback population changes. No certificate clone.
        let source = programs::ProgramEngineInputs {
            eager_bytes: original.eager_bytes,
            heap_peak_bytes: original.heap_peak_bytes,
            map_buckets: original.map_buckets,
            cache_histories: histories,
            search_multiplier: histories,
        };
        self.program_engine_row(program, &source, inline)
            .map(|row| row.ledger)
            .map_err(Into::into)
    }
}

impl GeneratedWorkSource {
    pub(in crate::schema_validation) fn layout_requirements(
        &self,
    ) -> Result<BTreeSet<GeneratedLayoutKey>, GeneratedWorkRefusal> {
        let mut requests = BTreeSet::from([GeneratedLayoutKey::MetaCache]);
        for (key, body) in &self.declarations {
            for environment in &body.environments {
                requests.insert(GeneratedLayoutKey::Environment {
                    owner: key.0.clone(),
                    marker: key.1.clone(),
                    site: environment.site.clone(),
                });
            }
            for row in &body.boundaries {
                match &row.role {
                    GeneratedWorkRole::InputNew { .. } => {
                        requests.insert(GeneratedLayoutKey::Input);
                    }
                    GeneratedWorkRole::FactoryMap { inner, outer } => {
                        requests.extend(factory_layout_requests(key, inner, outer));
                    }
                    GeneratedWorkRole::Format(kind) => {
                        self.format_layout_requirements(*kind, &mut requests)?;
                    }
                    GeneratedWorkRole::A1(_)
                    | GeneratedWorkRole::R1(_)
                    | GeneratedWorkRole::N1(_)
                    | GeneratedWorkRole::J1 { .. }
                    | GeneratedWorkRole::I1 { .. }
                    | GeneratedWorkRole::Readiness
                    | GeneratedWorkRole::InputEarliest { .. }
                    | GeneratedWorkRole::EngineSearch { .. }
                    | GeneratedWorkRole::EngineConstruction => {}
                }
            }
        }
        Ok(requests)
    }

    fn format_layout_requirements(
        &self,
        kind: PropertyNonJson,
        requests: &mut BTreeSet<GeneratedLayoutKey>,
    ) -> Result<(), GeneratedWorkRefusal> {
        let function = match kind {
            PropertyNonJson::UuidBytes => {
                requests.extend([
                    GeneratedLayoutKey::UuidSlice,
                    GeneratedLayoutKey::UuidOut,
                    GeneratedLayoutKey::UuidResult,
                ]);
                FormatFunction::Uuid
            }
            PropertyNonJson::HostnameBytes => {
                requests.insert(GeneratedLayoutKey::Input);
                FormatFunction::Hostname
            }
            PropertyNonJson::Readiness
            | PropertyNonJson::CacheConstruction
            | PropertyNonJson::RegexInput
            | PropertyNonJson::RegexHalfSearch => return Err(GeneratedWorkRefusal::ScopeEffect),
        };
        let source = self
            .formats
            .functions
            .get(&function)
            .ok_or(GeneratedWorkRefusal::Source)?;
        for region in &source.own.regions {
            if let Population::Callback(site) = &region.population {
                requests.insert(GeneratedLayoutKey::FormatEnvironment {
                    function,
                    lexical: site.lexical.clone(),
                });
            }
        }
        Ok(())
    }
}

fn u1_bounded_per_call(
    constants: &super::RequiredConstants,
    bytes: u64,
) -> Result<WorkLedger, GeneratedWorkRefusal> {
    super::check_constants(constants)?;
    let required = |value: Option<u64>| {
        value.ok_or(GeneratedWorkRefusal::Premise(Refusal::MissingNumeric(
            super::Premise::U1,
        )))
    };
    let guarded_length = required(constants.u1_length)?;
    if bytes < guarded_length {
        return Err(GeneratedWorkRefusal::Roster);
    }
    Ok(WorkLedger {
        source_visits: Some(required(constants.u1_cached_dispatch)?),
        control_visits: Some(0),
        iterator_visits: Some(0),
        scalar_comparisons: Some(required(constants.u1_length_guard)?),
        scanned_bytes: Some(required(constants.u1_scanned)?),
        copied_bytes: Some(required(constants.u1_copied)?),
        construction_visits: Some(required(constants.u1_cold_initialization)?),
        cleanup_visits: Some(0),
        ..WorkLedger::default()
    })
}

fn format_profile(kind: FormatSlotKind) -> FormatDependencyProfile {
    use FormatDependencyProfile as Profile;
    use FormatSlotKind as Kind;
    match kind {
        Kind::UuidBytes | Kind::HostnameLength => Profile::FixedH,
        Kind::UuidPrefix => Profile::UuidPrefix,
        Kind::UuidAscii => Profile::UuidAsciiE,
        Kind::UuidAsBytes | Kind::UuidAsOut => Profile::UuidViewHPlusT,
        Kind::UuidParser => Profile::UuidParserU1,
        Kind::UuidResult => Profile::ResultEPlusT,
        Kind::BorrowedCleanup => Profile::BorrowedScalarCleanup,
        Kind::HostnameReadiness => Profile::CompletedReadH,
        Kind::HostnameBorrow | Kind::HostnameResult => Profile::OptionAccessorA1,
        Kind::HostnameOption => Profile::OptionShellA1,
        Kind::HostnameInput => Profile::InputHPlusT,
        Kind::EngineCacheCreate | Kind::EngineCacheDrop => Profile::EngineP2,
        Kind::EngineSearch => Profile::EngineP1,
    }
}

fn environment_units(
    constants: &super::RequiredConstants,
    fields: u64,
    operand: helpers::Transfer,
) -> Result<WorkLedger, GeneratedWorkRefusal> {
    let inline = operand.stride.ok_or(GeneratedWorkRefusal::ScopeEffect)?;
    let handoffs = operand.handoffs;
    let copied = inline
        .checked_mul(handoffs)
        .and_then(|moved| moved.checked_add(inline))
        .ok_or(GeneratedWorkRefusal::Overflow)?;
    let constructed = fields
        .checked_add(1)
        .and_then(|count| count.checked_add(handoffs))
        .ok_or(GeneratedWorkRefusal::Overflow)?;
    let h = fields
        .checked_add(1)
        .and_then(|count| count.checked_add(fields))
        .ok_or(GeneratedWorkRefusal::Overflow)?;
    let retirement = helpers::coordinator_bases(constants, h, 0)
        .map_err(|_error| GeneratedWorkRefusal::ScopeEffect)?;
    let mut total = [0; 14];
    add_work(&mut total, &retirement, HELPER, 1)?;
    let own = WorkLedger {
        copied_bytes: Some(copied),
        construction_visits: Some(constructed),
        ..WorkLedger::default()
    };
    add_work(&mut total, &own, &[7, 10], 1)?;
    Ok(ledger(total))
}

fn generated_own_source(
    profile: &DeclarationProfiles,
    source: &GeneratedBodyWorkInputs,
) -> Result<[u64; 14], GeneratedWorkRefusal> {
    let mut roots = BTreeSet::new();
    let mut total = [0; 14];
    for own in &source.own {
        if !profile.recipe.roots.contains(&own.root) || !roots.insert(own.root) {
            return Err(GeneratedWorkRefusal::Roster);
        }
        for (each, all) in own.rows {
            let expected = each
                .checked_mul(own.population)
                .ok_or(GeneratedWorkRefusal::Overflow)?;
            if expected != all {
                return Err(GeneratedWorkRefusal::Roster);
            }
        }
        let [(_, visits), (_, controls), (_, scalar)] = own.rows;
        add_work(
            &mut total,
            &WorkLedger::own_source(visits, controls, scalar),
            OWN,
            1,
        )?;
    }
    if roots.len() != profile.recipe.roots.len() {
        return Err(GeneratedWorkRefusal::Roster);
    }
    Ok(total)
}

fn generated_body_work(
    profile: &DeclarationProfiles,
    nodes: u64,
) -> Result<GeneratedBodyWorkInputs, GeneratedWorkRefusal> {
    let bounds = profile.bounds.as_ref().map_err(|_error| {
        source_refusal(
            "generated_body_work/bounds",
            Some((&profile.owner, &profile.marker)),
        );
        GeneratedWorkRefusal::Source
    })?;
    if bounds.node_cap() != nodes
        || bounds
            .validation_boundary_profiles(&profile.recipe)
            .map_err(|_error| {
                source_refusal(
                    "generated_body_work/validation_boundary_profiles",
                    Some((&profile.owner, &profile.marker)),
                );
                GeneratedWorkRefusal::Source
            })?
            != profile.sites
        || bounds
            .factory_boundary_profiles(&profile.recipe)
            .map_err(|_error| {
                source_refusal(
                    "generated_body_work/factory_boundary_profiles",
                    Some((&profile.owner, &profile.marker)),
                );
                GeneratedWorkRefusal::Source
            })?
            != profile.factory_sites
    {
        return Err(GeneratedWorkRefusal::Roster);
    }
    bounds
        .generated_work_inputs(&profile.recipe)
        .map_err(|_error| {
            source_refusal(
                "generated_body_work/generated_work_inputs",
                Some((&profile.owner, &profile.marker)),
            );
            GeneratedWorkRefusal::Source
        })
}

fn generated_hostname_population(
    profile: &DeclarationProfiles,
    declaration: &DeclarationHistory,
) -> Result<u64, GeneratedWorkRefusal> {
    let bounds = profile.bounds.as_ref().map_err(|_error| {
        source_refusal(
            "generated_populations/bounds",
            Some((&profile.owner, &profile.marker)),
        );
        GeneratedWorkRefusal::Source
    })?;
    let (per_validation, callbacks) =
        bounds
            .hostname_populations(&profile.recipe)
            .map_err(|_error| {
                source_refusal(
                    "generated_populations/hostname_populations",
                    Some((&profile.owner, &profile.marker)),
                );
                GeneratedWorkRefusal::Source
            })?;
    check_declaration_scope(profile, declaration, per_validation, callbacks)?;
    Ok(callbacks)
}

fn check_declaration_scope(
    profile: &DeclarationProfiles,
    declaration: &DeclarationHistory,
    per_validation: u64,
    callbacks: u64,
) -> Result<(), GeneratedWorkRefusal> {
    let bounds = profile
        .bounds
        .as_ref()
        .map_err(|_error| GeneratedWorkRefusal::Source)?;
    if declaration.factory_wrapper_map_site.as_ref() != Some(bounds.factory_wrapper_map_site())
        || declaration.hostname_callbacks_per_validation != per_validation
        || declaration.hostname_callbacks_upper != callbacks
        || declaration.hostname_factory_callback_sites
            != partition::hostname_profile_sites(&profile.factory_sites)
        || declaration.hostname_validation_callback_sites
            != partition::hostname_profile_sites(&profile.sites)
    {
        return Err(GeneratedWorkRefusal::Roster);
    }
    Ok(())
}

struct ExtraRows<'a> {
    layouts: &'a GeneratedWorkLayouts,
    formats: &'a FormatWorkProjection,
    used_layouts: &'a mut BTreeSet<GeneratedLayoutKey>,
    total: &'a mut [u64; 14],
}

fn factory_layout_requests(
    key: &DeclarationKey,
    inner: &str,
    outer: &str,
) -> [GeneratedLayoutKey; 2] {
    [
        (FactoryRepresentation::InputOption, inner),
        (FactoryRepresentation::OutputOption, outer),
    ]
    .map(
        |(representation, cache_type)| GeneratedLayoutKey::FactoryCache {
            owner: key.0.clone(),
            marker: key.1.clone(),
            representation,
            cache_type: cache_type.to_owned(),
        },
    )
}

fn transfer(
    layouts: &GeneratedWorkLayouts,
    key: &GeneratedLayoutKey,
) -> Result<helpers::Transfer, GeneratedWorkRefusal> {
    let operand = layouts
        .transfers
        .get(key)
        .ok_or_else(|| GeneratedWorkRefusal::MissingLayout(key.clone()))?;
    let stride = operand
        .inline_bytes
        .ok_or_else(|| GeneratedWorkRefusal::MissingLayout(key.clone()))?;
    if operand.handoffs_upper == 0 || operand.handoffs_upper > helpers::MAX_TRANSFER_HANDOFFS {
        return Err(GeneratedWorkRefusal::ScopeEffect);
    }
    Ok(helpers::Transfer {
        stride: Some(stride),
        handoffs: operand.handoffs_upper,
    })
}

fn check_input_chain(
    rows: &[GeneratedBoundaryWorkInput],
    original: &GeneratedBoundaryWorkInput,
    lineage: &Binding,
) -> Result<(), GeneratedWorkRefusal> {
    let mut earliest = 0_usize;
    let mut searches = 0_usize;
    for row in rows {
        let matched = match &row.role {
            GeneratedWorkRole::InputEarliest { lineage: input } if input == lineage => {
                earliest = earliest
                    .checked_add(1)
                    .ok_or(GeneratedWorkRefusal::Overflow)?;
                true
            }
            GeneratedWorkRole::EngineSearch { input } if input == lineage => {
                searches = searches
                    .checked_add(1)
                    .ok_or(GeneratedWorkRefusal::Overflow)?;
                true
            }
            GeneratedWorkRole::A1(_)
            | GeneratedWorkRole::R1(_)
            | GeneratedWorkRole::I1 { .. }
            | GeneratedWorkRole::J1 { .. }
            | GeneratedWorkRole::N1(_)
            | GeneratedWorkRole::Readiness
            | GeneratedWorkRole::InputNew { .. }
            | GeneratedWorkRole::EngineConstruction
            | GeneratedWorkRole::FactoryMap { .. }
            | GeneratedWorkRole::Format(_)
            | GeneratedWorkRole::InputEarliest { .. }
            | GeneratedWorkRole::EngineSearch { .. } => false,
        };
        if matched && row.invocations_upper != original.invocations_upper {
            return Err(GeneratedWorkRefusal::Roster);
        }
    }
    if earliest != 1 || searches != 1 {
        return Err(GeneratedWorkRefusal::Roster);
    }
    Ok(())
}

fn check_input_origin(
    rows: &[GeneratedBoundaryWorkInput],
    original: &GeneratedBoundaryWorkInput,
    lineage: &Binding,
) -> Result<(), GeneratedWorkRefusal> {
    let matches = rows
        .iter()
        .filter(|row| {
            matches!(&row.role, GeneratedWorkRole::InputNew { lineage: input } if input == lineage)
                && row.invocations_upper == original.invocations_upper
        })
        .count();
    if matches != 1 {
        return Err(GeneratedWorkRefusal::Roster);
    }
    Ok(())
}

fn add_work(
    total: &mut [u64; 14],
    work: &WorkLedger,
    owned: &[usize],
    population: u64,
) -> Result<(), GeneratedWorkRefusal> {
    for (index, value) in work.components().into_iter().enumerate() {
        match (owned.contains(&index), value) {
            (true, Some(each)) => {
                let amount = each
                    .checked_mul(population)
                    .ok_or(GeneratedWorkRefusal::Overflow)?;
                let slot = total
                    .get_mut(index)
                    .ok_or(GeneratedWorkRefusal::ScopeEffect)?;
                *slot = slot
                    .checked_add(amount)
                    .ok_or(GeneratedWorkRefusal::Overflow)?;
            }
            (false, None | Some(0)) => {}
            (true, None) | (false, Some(_)) => return Err(GeneratedWorkRefusal::ScopeEffect),
        }
    }
    Ok(())
}

fn ledger(units: [u64; 14]) -> WorkLedger {
    let [
        source,
        control,
        iterator,
        map,
        property,
        scalar,
        scanned,
        copied,
        equality,
        uniqueness,
        construction,
        relocated,
        cleanup,
        search,
    ] = units;
    WorkLedger {
        source_visits: Some(source),
        control_visits: Some(control),
        iterator_visits: Some(iterator),
        map_visits: Some(map),
        property_visits: Some(property),
        scalar_comparisons: Some(scalar),
        scanned_bytes: Some(scanned),
        copied_bytes: Some(copied),
        equality_visits: Some(equality),
        uniqueness_visits: Some(uniqueness),
        construction_visits: Some(construction),
        relocated_bytes: Some(relocated),
        cleanup_visits: Some(cleanup),
        search_transitions: Some(search),
    }
}

fn set_semantics(
    total: &mut [u64; 14],
    property: u64,
    absence: (u64, u64),
) -> Result<(), GeneratedWorkRefusal> {
    if absence != (0, 0) {
        return Err(GeneratedWorkRefusal::Source);
    }
    for (index, value) in [(4, property), (8, absence.0), (9, absence.1)] {
        let slot = total
            .get_mut(index)
            .ok_or(GeneratedWorkRefusal::ScopeEffect)?;
        if *slot != 0 {
            return Err(GeneratedWorkRefusal::ScopeEffect);
        }
        *slot = value;
    }
    Ok(())
}

struct EngineRoster<'a> {
    declarations: BTreeMap<DeclarationKey, &'a DeclarationHistory>,
    searches: BTreeMap<&'a str, &'a SearchHistory>,
    hostname: &'a str,
}

fn generated_program_work(
    key: &DeclarationKey,
    population: (&str, u64, u64),
    program: &ProgramPopulation,
    searches: &BTreeMap<&str, &SearchHistory>,
    original: &BTreeMap<String, super::ProgramEngineWork>,
) -> Result<WorkLedger, GeneratedWorkRefusal> {
    let (local, fresh, calls) = population;
    check_program_source(key, local, fresh, calls, program, searches)?;
    let priced = original
        .get(&program.history.identity)
        .ok_or(GeneratedWorkRefusal::Roster)?;
    if priced.cache_histories != fresh
        || priced.search_calls != calls
        || priced.searched_bytes
            != program
                .history
                .input_bytes
                .checked_mul(calls)
                .ok_or(GeneratedWorkRefusal::Overflow)?
    {
        return Err(GeneratedWorkRefusal::Roster);
    }
    Ok(priced.ledger.clone())
}

fn check_engine_totals(
    totals: &BTreeMap<String, [u64; 14]>,
    original: &BTreeMap<String, super::ProgramEngineWork>,
) -> Result<(), GeneratedWorkRefusal> {
    for (identity, expected) in original {
        let actual = totals.get(identity).ok_or(GeneratedWorkRefusal::Roster)?;
        for (index, value) in expected.ledger.components().into_iter().enumerate() {
            if let Some(expected_value) = value
                && actual.get(index) != Some(&expected_value)
            {
                return Err(GeneratedWorkRefusal::Roster);
            }
        }
    }
    Ok(())
}

fn generated_result(
    declarations: BTreeMap<DeclarationKey, WorkLedger>,
    sources: BTreeMap<DeclarationKey, GeneratedBodyWorkInputs>,
    caps: [u64; 2],
    layout_requirements: BTreeSet<GeneratedLayoutKey>,
) -> Result<GeneratedBoundaryWork, GeneratedWorkRefusal> {
    let mut total = [0; 14];
    for work in declarations.values() {
        add_work(
            &mut total,
            work,
            &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13],
            1,
        )?;
    }
    Ok(GeneratedBoundaryWork {
        declarations,
        sources,
        total: ledger(total),
        input_caps: caps,
        layout_requirements,
    })
}

fn check_program_source(
    key: &DeclarationKey,
    local: &str,
    fresh: u64,
    calls: u64,
    program: &ProgramPopulation,
    searches: &BTreeMap<&str, &SearchHistory>,
) -> Result<(), GeneratedWorkRefusal> {
    let prefix = format!("{}::{}::", key.0, key.1);
    let symbol = program
        .history
        .identity
        .strip_prefix(&prefix)
        .ok_or(GeneratedWorkRefusal::Roster)?;
    let Some((module, local_symbol)) = local.rsplit_once("::") else {
        return Err(GeneratedWorkRefusal::Roster);
    };
    if symbol.is_empty()
        || symbol.contains("::")
        || module.is_empty()
        || local_symbol != symbol
        || program.cache_constructions_upper != fresh
        || program.history.calls != calls
        || searches.get(program.history.identity.as_str()).copied() != Some(&program.history)
    {
        return Err(GeneratedWorkRefusal::Roster);
    }
    Ok(())
}

fn accumulate_engine(
    totals: &mut BTreeMap<String, [u64; 14]>,
    identity: &str,
    work: &WorkLedger,
) -> Result<(), GeneratedWorkRefusal> {
    add_work(
        totals.entry(identity.to_owned()).or_insert([0; 14]),
        work,
        ENGINE,
        1,
    )
}

#[cfg(test)]
mod tests {
    use super::super::RequiredConstants;
    use super::{
        FactoryRepresentation, GeneratedLayoutKey, GeneratedTransferOperand, GeneratedWorkLayouts,
        GeneratedWorkRefusal, HELPER, WorkLedger, add_work, factory_layout_requests, helpers,
        ledger, set_semantics, transfer, u1_bounded_per_call,
    };
    use std::collections::BTreeMap;

    #[test]
    fn complete_scope_merge_preserves_all_fourteen_literal_components() {
        let work = helper_work();
        let mut total = [0; 14];
        assert_eq!(add_work(&mut total, &work, HELPER, 2), Ok(()));
        assert_eq!(set_semantics(&mut total, 23, (0, 0)), Ok(()));
        assert_eq!(total, [6, 10, 0, 0, 23, 14, 22, 26, 0, 0, 34, 0, 38, 0]);
        assert_eq!(ledger(total).components(), total.map(Some));
    }

    #[test]
    fn scope_omission_extra_axis_and_overflow_refuse_without_zero_fallback() {
        let mut missing = helper_work();
        missing.copied_bytes = None;
        let mut extra = helper_work();
        extra.property_visits = Some(1);
        for population in [0, 2] {
            assert_eq!(
                add_work(&mut [0; 14], &missing, HELPER, population),
                Err(GeneratedWorkRefusal::ScopeEffect)
            );
            assert_eq!(
                add_work(&mut [0; 14], &extra, HELPER, population),
                Err(GeneratedWorkRefusal::ScopeEffect)
            );
        }
        let mut overflowing = helper_work();
        overflowing.source_visits = Some(u64::MAX);
        assert_eq!(
            add_work(&mut [0; 14], &overflowing, HELPER, 2),
            Err(GeneratedWorkRefusal::Overflow)
        );
        let mut charged = [0; 14];
        *charged.get_mut(4).unwrap() = 1;
        assert_eq!(
            set_semantics(&mut charged, 23, (0, 0)),
            Err(GeneratedWorkRefusal::ScopeEffect)
        );
        assert_eq!(
            set_semantics(&mut [0; 14], 23, (1, 0)),
            Err(GeneratedWorkRefusal::Source)
        );
    }

    #[test]
    fn input_and_factory_complete_representation_prices_have_independent_literals() {
        let constants = RequiredConstants::reviewed();
        let input = [helpers::Transfer {
            stride: Some(13),
            handoffs: 4,
        }];
        let input_result = helpers::shell(&constants, helpers::Shell::Input, 3, &input).unwrap();
        assert_eq!(
            input_result.components(),
            [
                Some(192),
                Some(96),
                None,
                None,
                None,
                Some(96),
                Some(0),
                Some(24_732),
                None,
                None,
                Some(3_084),
                None,
                Some(3_072),
                None,
            ]
        );
        let factory = [
            helpers::Transfer {
                stride: Some(5),
                handoffs: 4,
            },
            helpers::Transfer {
                stride: Some(7),
                handoffs: 4,
            },
        ];
        let factory_result =
            helpers::shell(&constants, helpers::Shell::OptionResult, 3, &factory).unwrap();
        assert_eq!(
            factory_result.components(),
            [
                Some(48),
                Some(6),
                None,
                None,
                None,
                Some(6),
                Some(0),
                Some(6_288),
                None,
                None,
                Some(792),
                None,
                Some(768),
                None,
            ]
        );
    }

    #[test]
    fn complete_layout_and_per_call_overflow_are_checked_before_zero_calls() {
        let key = GeneratedLayoutKey::Input;
        let mut layouts = GeneratedWorkLayouts {
            cache_inline_bytes: None,
            transfers: BTreeMap::new(),
        };
        assert_eq!(
            transfer(&layouts, &key),
            Err(GeneratedWorkRefusal::MissingLayout(key.clone()))
        );
        layouts.transfers.insert(
            key.clone(),
            GeneratedTransferOperand {
                inline_bytes: None,
                handoffs_upper: 4,
            },
        );
        assert_eq!(
            transfer(&layouts, &key),
            Err(GeneratedWorkRefusal::MissingLayout(key.clone()))
        );
        layouts.transfers.insert(
            key.clone(),
            GeneratedTransferOperand {
                inline_bytes: Some(u64::MAX),
                handoffs_upper: 4,
            },
        );
        let overflowing = transfer(&layouts, &key).unwrap();
        assert_eq!(
            helpers::shell(
                &RequiredConstants::reviewed(),
                helpers::Shell::Input,
                0,
                &[overflowing]
            ),
            Err(helpers::Refusal::Overflow)
        );
        layouts.transfers.insert(
            key.clone(),
            GeneratedTransferOperand {
                inline_bytes: Some(13),
                handoffs_upper: 5,
            },
        );
        assert_eq!(
            transfer(&layouts, &key),
            Err(GeneratedWorkRefusal::ScopeEffect)
        );
    }

    #[test]
    fn factory_layout_keys_distinguish_complete_input_and_output_not_nested_fields() {
        let key = ("owner".to_owned(), "Marker".to_owned());
        let requests = factory_layout_requests(&key, "InnerCache", "OuterCache");
        assert_eq!(
            requests,
            [
                GeneratedLayoutKey::FactoryCache {
                    owner: "owner".to_owned(),
                    marker: "Marker".to_owned(),
                    representation: FactoryRepresentation::InputOption,
                    cache_type: "InnerCache".to_owned(),
                },
                GeneratedLayoutKey::FactoryCache {
                    owner: "owner".to_owned(),
                    marker: "Marker".to_owned(),
                    representation: FactoryRepresentation::OutputOption,
                    cache_type: "OuterCache".to_owned(),
                },
            ]
        );
        assert_ne!(requests.first(), requests.last());
    }

    #[test]
    fn format_contributions_cannot_smuggle_an_engine_charge_or_missing_scope() {
        let mut format = helper_work();
        format.iterator_visits = Some(0);
        assert_eq!(add_work(&mut [0; 14], &format, super::FORMAT, 0), Ok(()));
        format.search_transitions = Some(1);
        assert_eq!(
            add_work(&mut [0; 14], &format, super::FORMAT, 0),
            Err(GeneratedWorkRefusal::ScopeEffect)
        );
        assert_eq!(
            add_work(&mut [0; 14], &WorkLedger::default(), super::FORMAT, 0),
            Err(GeneratedWorkRefusal::ScopeEffect)
        );
    }

    #[test]
    fn u1_parser_is_bounded_independently_of_prefix_and_unknown_layouts() {
        let constants = RequiredConstants::reviewed();
        let parser = u1_bounded_per_call(&constants, 0x0001_0000).unwrap();
        assert_eq!(
            parser.components(),
            [
                Some(1),
                Some(0),
                Some(0),
                None,
                None,
                Some(1),
                Some(72),
                Some(16),
                None,
                None,
                Some(1),
                None,
                Some(0),
                None,
            ]
        );
        let mut changed = RequiredConstants::reviewed();
        changed.u1_copied = Some(17);
        assert_eq!(
            u1_bounded_per_call(&changed, 0x0001_0000),
            Err(GeneratedWorkRefusal::Premise(
                super::super::Refusal::NumericChanged(super::super::Premise::U1)
            ))
        );
    }

    const ACCUMULATOR_SEED: [u64; 14] = [11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61];
    const LITERAL_H: [u64; 14] = [64, 32, 0, 0, 0, 32, 0, 8_192, 0, 0, 1_024, 0, 1_024, 0];
    const LITERAL_E: [u64; 14] = [16, 2, 0, 0, 0, 2, 0, 2_048, 0, 0, 256, 0, 256, 0];

    // The view still borrows the original checked observation. Only layout DATA
    // is substituted, to exercise arithmetic rather than claim a target layout.
    // Some(1) is the minimum-positive control; missing/zero still refuse.
    pub(in crate::schema_validation) fn assert_extra_accumulation(
        view: &super::Observation<'_>,
        source: &super::GeneratedWorkSource,
        histories: &super::SourceHistories,
        original: &GeneratedWorkLayouts,
    ) {
        assert_eq!(view.caps.bytes, 0x0001_0000);
        for distinct in [false, true] {
            let layouts = literal_layouts(original, distinct);
            let complete = view
                .generated_boundary_work(histories, &layouts, &source.formats)
                .unwrap();
            let engines = view
                .generated_engine_parts(histories, layouts.cache_inline_bytes)
                .unwrap();
            let mut aggregate = [0; 14];
            assert_eq!(complete.sources, source.declarations);
            for (key, body) in &source.declarations {
                let mut expected = [0; 14];
                for own in &body.own {
                    let [(_, visits), (_, controls), (_, scalar)] = own.rows;
                    literal_add(
                        &mut expected,
                        &[visits, controls, 0, 0, 0, scalar, 0, 0, 0, 0, 0, 0, 0, 0],
                        1,
                    );
                }
                assert_factory_accumulation(view, body, &mut expected);
                for environment in &body.environments {
                    assert_environment_accumulation(
                        view,
                        key,
                        environment,
                        source,
                        &layouts,
                        &mut expected,
                    );
                }
                assert_additional_rows(view, key, body, source, &layouts, &mut expected);
                for engine in &engines[key] {
                    literal_owned_add(&mut expected, engine, super::ENGINE);
                }
                assert_eq!(body.absence, (0, 0));
                *expected.get_mut(4).unwrap() = body.property.property_visits_upper().unwrap();
                assert_eq!(
                    complete.declarations[key].components(),
                    expected.map(Some),
                    "exact generated declaration accumulator: {key:?}, distinct={distinct}"
                );
                literal_add(&mut aggregate, &expected, 1);
            }
            assert_eq!(complete.total.components(), aggregate.map(Some));
        }
    }

    fn literal_layouts(original: &GeneratedWorkLayouts, distinct: bool) -> GeneratedWorkLayouts {
        let transfers = original
            .transfers
            .keys()
            .map(|key| {
                let bytes = match key {
                    GeneratedLayoutKey::Input => 13,
                    GeneratedLayoutKey::UuidSlice => 11,
                    GeneratedLayoutKey::UuidOut => 17,
                    GeneratedLayoutKey::UuidResult => 19,
                    GeneratedLayoutKey::Environment { .. } => 23,
                    GeneratedLayoutKey::FormatEnvironment { .. } => 29,
                    GeneratedLayoutKey::FactoryCache {
                        representation: FactoryRepresentation::InputOption,
                        ..
                    } => 5,
                    GeneratedLayoutKey::FactoryCache {
                        representation: FactoryRepresentation::OutputOption,
                        ..
                    } => 7,
                    GeneratedLayoutKey::MetaCache => {
                        panic!("meta::Cache retains its separate component-owned operand")
                    }
                };
                (
                    key.clone(),
                    GeneratedTransferOperand {
                        inline_bytes: Some(if distinct { bytes } else { 1 }),
                        handoffs_upper: 4,
                    },
                )
            })
            .collect();
        GeneratedWorkLayouts {
            cache_inline_bytes: original.cache_inline_bytes,
            transfers,
        }
    }

    fn assert_factory_accumulation(
        view: &super::Observation<'_>,
        body: &super::GeneratedBodyWorkInputs,
        total: &mut [u64; 14],
    ) {
        let population = body.own.last().unwrap().population;
        let mut units = [0; 14];
        for owner in &body.factory_owners {
            let mut construction = [0; 14];
            *construction.get_mut(10).unwrap() = 1;
            literal_add(&mut units, &construction, population);
            match &owner.role {
                super::GeneratedFactoryOwnerRole::Struct { fields } => {
                    literal_add(
                        &mut units,
                        &LITERAL_H,
                        fields
                            .checked_add(1)
                            .unwrap()
                            .checked_mul(population)
                            .unwrap(),
                    );
                }
                // E owns the input tag, not the returned Option<OuterCache>.
                super::GeneratedFactoryOwnerRole::OptionInput { .. } => {}
            }
        }
        let mut actual = ACCUMULATOR_SEED;
        view.generated_factory_owners(body, &mut actual).unwrap();
        let mut expected = ACCUMULATOR_SEED;
        literal_add(&mut expected, &units, 1);
        assert_eq!(
            actual, expected,
            "factory constructors and struct retirement"
        );
        literal_add(total, &units, 1);
    }

    fn assert_environment_accumulation(
        view: &super::Observation<'_>,
        key: &super::DeclarationKey,
        environment: &super::GeneratedEnvironmentWork,
        source: &super::GeneratedWorkSource,
        layouts: &GeneratedWorkLayouts,
        total: &mut [u64; 14],
    ) {
        let request = GeneratedLayoutKey::Environment {
            owner: key.0.clone(),
            marker: key.1.clone(),
            site: environment.site.clone(),
        };
        let units = literal_environment(environment.fields_upper, &request, layouts);
        let mut actual = ACCUMULATOR_SEED;
        let mut used = super::BTreeSet::new();
        let mut context = super::ExtraRows {
            layouts,
            formats: &source.formats,
            used_layouts: &mut used,
            total: &mut actual,
        };
        view.generated_environment_work(key, environment, &mut context)
            .unwrap();
        let mut expected = ACCUMULATOR_SEED;
        literal_add(&mut expected, &units, environment.creations_upper);
        assert_eq!(
            actual, expected,
            "environment creation, transfer and retirement"
        );
        assert_eq!(used, super::BTreeSet::from([request]));
        literal_add(total, &units, environment.creations_upper);
    }

    fn assert_additional_rows(
        view: &super::Observation<'_>,
        key: &super::DeclarationKey,
        body: &super::GeneratedBodyWorkInputs,
        source: &super::GeneratedWorkSource,
        layouts: &GeneratedWorkLayouts,
        total: &mut [u64; 14],
    ) {
        for row in &body.boundaries {
            let Some(units) = literal_additional_row(view, key, row, source, layouts) else {
                assert!(
                    super::known_helpers::accumulate(
                        &view.constants,
                        [view.caps.bytes, view.caps.nodes],
                        &row.role,
                        row.invocations_upper,
                        total,
                    )
                    .unwrap()
                );
                continue;
            };
            let mut actual = ACCUMULATOR_SEED;
            let mut used = super::BTreeSet::new();
            let mut context = super::ExtraRows {
                layouts,
                formats: &source.formats,
                used_layouts: &mut used,
                total: &mut actual,
            };
            view.generated_additional_row(key, &body.boundaries, row, &mut context)
                .unwrap();
            let mut expected = ACCUMULATOR_SEED;
            literal_add(&mut expected, &units, row.invocations_upper);
            assert_eq!(actual, expected, "additional row: {:?}", row.role);
            literal_add(total, &units, row.invocations_upper);
        }
    }

    fn literal_additional_row(
        view: &super::Observation<'_>,
        key: &super::DeclarationKey,
        row: &super::GeneratedBoundaryWorkInput,
        source: &super::GeneratedWorkSource,
        layouts: &GeneratedWorkLayouts,
    ) -> Option<[u64; 14]> {
        use super::GeneratedWorkRole as Role;
        let mut units = match &row.role {
            Role::Readiness | Role::InputNew { .. } => LITERAL_H,
            Role::FactoryMap { .. } => LITERAL_E,
            Role::Format(kind) => {
                return Some(assert_format_accumulation(view, *kind, source, layouts));
            }
            Role::InputEarliest { .. } | Role::EngineConstruction | Role::EngineSearch { .. } => {
                [0; 14]
            }
            Role::A1(_) | Role::R1(_) | Role::I1 { .. } | Role::J1 { .. } | Role::N1(_) => {
                return None;
            }
        };
        match &row.role {
            Role::InputNew { .. } => {
                literal_transfer(&mut units, &GeneratedLayoutKey::Input, layouts);
            }
            Role::FactoryMap { inner, outer } => {
                for (representation, cache_type) in [
                    (FactoryRepresentation::InputOption, inner),
                    (FactoryRepresentation::OutputOption, outer),
                ] {
                    let request = GeneratedLayoutKey::FactoryCache {
                        owner: key.0.clone(),
                        marker: key.1.clone(),
                        representation,
                        cache_type: cache_type.clone(),
                    };
                    literal_transfer(&mut units, &request, layouts);
                }
            }
            Role::Readiness
            | Role::InputEarliest { .. }
            | Role::EngineConstruction
            | Role::EngineSearch { .. }
            | Role::Format(_)
            | Role::A1(_)
            | Role::R1(_)
            | Role::I1 { .. }
            | Role::J1 { .. }
            | Role::N1(_) => {}
        }
        Some(units)
    }

    fn assert_format_accumulation(
        view: &super::Observation<'_>,
        kind: super::PropertyNonJson,
        source: &super::GeneratedWorkSource,
        layouts: &GeneratedWorkLayouts,
    ) -> [u64; 14] {
        let function = match kind {
            super::PropertyNonJson::UuidBytes => super::FormatFunction::Uuid,
            super::PropertyNonJson::HostnameBytes => super::FormatFunction::Hostname,
            super::PropertyNonJson::Readiness
            | super::PropertyNonJson::CacheConstruction
            | super::PropertyNonJson::RegexInput
            | super::PropertyNonJson::RegexHalfSearch => panic!("not a format body"),
        };
        let body = &source.formats.functions[&function];
        let mut expected = [0; 14];
        let own = body.own.own_work(&body.populations).unwrap();
        literal_owned_add(&mut expected, &own, super::OWN);
        let mut actual = [0; 14];
        let mut used = super::BTreeSet::new();
        let mut context = super::ExtraRows {
            layouts,
            formats: &source.formats,
            used_layouts: &mut used,
            total: &mut actual,
        };
        for slot in &body.slots {
            let units = literal_format_slot(slot.kind, layouts);
            let mut isolated = ACCUMULATOR_SEED;
            if let Some((work, axes)) = view.generated_format_slot(slot, &mut context).unwrap() {
                add_work(&mut isolated, &work, axes, 1).unwrap();
            }
            let mut slot_expected = ACCUMULATOR_SEED;
            literal_add(&mut slot_expected, &units, 1);
            assert_eq!(isolated, slot_expected, "format slot: {:?}", slot.kind);
            literal_add(&mut expected, &units, 1);
        }
        for region in &body.own.regions {
            if let super::Population::Callback(site) = &region.population {
                let fields = match function {
                    super::FormatFunction::Uuid => 0,
                    super::FormatFunction::Hostname => 1,
                };
                let request = GeneratedLayoutKey::FormatEnvironment {
                    function,
                    lexical: site.lexical.clone(),
                };
                literal_add(
                    &mut expected,
                    &literal_environment(fields, &request, layouts),
                    1,
                );
            }
        }
        match function {
            super::FormatFunction::Uuid => {
                assert_eq!(body.decoded_elements, Some(16));
                // [0_u8; 16]: sixteen byte copies, one array + sixteen elements.
                literal_add(
                    &mut expected,
                    &[0, 0, 0, 0, 0, 0, 0, 16, 0, 0, 17, 0, 0, 0],
                    1,
                );
            }
            super::FormatFunction::Hostname => assert_eq!(body.decoded_elements, None),
        }
        let work = view.generated_format_work(kind, &mut context).unwrap();
        assert_eq!(
            work.components(),
            expected.map(Some),
            "whole format: {function:?}"
        );
        expected
    }

    fn literal_format_slot(
        kind: super::FormatSlotKind,
        layouts: &GeneratedWorkLayouts,
    ) -> [u64; 14] {
        use super::FormatSlotKind as Kind;
        let mut units = match kind {
            // H*(2+65_537) + E*65_536, plus 65_537 advances/65_536 scanned bytes.
            Kind::UuidPrefix => [
                5_243_072,
                2_228_320,
                0x0001_0001,
                0,
                0,
                2_228_320,
                0x0001_0000,
                671_113_216,
                0,
                0,
                83_889_152,
                0,
                83_889_152,
                0,
            ],
            Kind::UuidParser => [1, 0, 0, 0, 0, 1, 72, 16, 0, 0, 1, 0, 0, 0],
            Kind::HostnameLength
            | Kind::HostnameReadiness
            | Kind::UuidAsBytes
            | Kind::UuidAsOut
            | Kind::HostnameInput => LITERAL_H,
            Kind::HostnameBorrow
            | Kind::HostnameOption
            | Kind::HostnameResult
            | Kind::UuidResult => LITERAL_E,
            // Covered prefix/engine scopes and source-witnessed noDrop add no
            // second charge. Every axis, including cleanup, is asserted exactly.
            Kind::UuidBytes
            | Kind::UuidAscii
            | Kind::BorrowedCleanup
            | Kind::EngineCacheCreate
            | Kind::EngineSearch
            | Kind::EngineCacheDrop => [0; 14],
        };
        let request = match kind {
            Kind::UuidAsBytes => Some(GeneratedLayoutKey::UuidSlice),
            Kind::UuidAsOut => Some(GeneratedLayoutKey::UuidOut),
            Kind::UuidResult => Some(GeneratedLayoutKey::UuidResult),
            Kind::HostnameInput => Some(GeneratedLayoutKey::Input),
            Kind::UuidPrefix
            | Kind::UuidParser
            | Kind::HostnameLength
            | Kind::HostnameReadiness
            | Kind::HostnameBorrow
            | Kind::HostnameOption
            | Kind::HostnameResult
            | Kind::UuidBytes
            | Kind::UuidAscii
            | Kind::BorrowedCleanup
            | Kind::EngineCacheCreate
            | Kind::EngineSearch
            | Kind::EngineCacheDrop => None,
        };
        if let Some(key) = request {
            literal_transfer(&mut units, &key, layouts);
        }
        units
    }

    fn literal_environment(
        fields: u64,
        request: &GeneratedLayoutKey,
        layouts: &GeneratedWorkLayouts,
    ) -> [u64; 14] {
        let operand = &layouts.transfers[request];
        let inline = operand.inline_bytes.unwrap();
        assert_eq!(operand.handoffs_upper, 4);
        let mut units = [0; 14];
        literal_add(
            &mut units,
            &LITERAL_H,
            fields.checked_mul(2).unwrap().checked_add(1).unwrap(),
        );
        let mut own = [0; 14];
        *own.get_mut(7).unwrap() = inline.checked_mul(5).unwrap();
        *own.get_mut(10).unwrap() = fields.checked_add(5).unwrap();
        literal_add(&mut units, &own, 1);
        units
    }

    fn literal_transfer(
        units: &mut [u64; 14],
        key: &GeneratedLayoutKey,
        layouts: &GeneratedWorkLayouts,
    ) {
        let operand = &layouts.transfers[key];
        assert_eq!(operand.handoffs_upper, 4);
        let copied = operand.inline_bytes.unwrap().checked_mul(4).unwrap();
        literal_add(units, &[0, 0, 0, 0, 0, 0, 0, copied, 0, 0, 4, 0, 0, 0], 1);
    }

    fn literal_owned_add(total: &mut [u64; 14], work: &WorkLedger, axes: &[usize]) {
        for (index, (destination, component)) in total.iter_mut().zip(work.components()).enumerate()
        {
            if axes.contains(&index) {
                *destination = destination.checked_add(component.unwrap()).unwrap();
            } else {
                assert!(component.is_none() || component == Some(0));
            }
        }
    }

    fn literal_add(total: &mut [u64; 14], units: &[u64; 14], population: u64) {
        for (destination, each) in total.iter_mut().zip(units) {
            *destination = destination
                .checked_add(each.checked_mul(population).unwrap())
                .unwrap();
        }
    }

    fn helper_work() -> WorkLedger {
        WorkLedger {
            source_visits: Some(3),
            control_visits: Some(5),
            scalar_comparisons: Some(7),
            scanned_bytes: Some(11),
            copied_bytes: Some(13),
            construction_visits: Some(17),
            cleanup_visits: Some(19),
            ..WorkLedger::default()
        }
    }
}
