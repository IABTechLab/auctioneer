//! Symbolic projections of the existing generated numeric kernel.
//! This is source-expression DATA, not a capture, certificate or target witness.
//! All fourteen coefficients are source-cap lifts; no observed count is fitted.

use super::{
    CurrentPremiseObservation, DeclarationKey, FactoryRepresentation, GeneratedBoundaryWork,
    GeneratedLayoutKey, GeneratedTransferOperand, GeneratedWorkLayouts, GeneratedWorkRefusal,
    GeneratedWorkSource, Observation,
};
use crate::schema_validation::{
    operations::{
        model::{Binding, Site, Ty},
        source_syntax::{Ast, OriginalCall, tokens},
    },
    stack::{FormatFunction, FormatSlotKind, FormatStackData},
    work::{
        FormatSourceWork, SourceCallCensus, SourceHistories,
        partition::{GeneratedFactoryOwnerRole, GeneratedWorkRole, PropertyNonJson},
        source_events::{Population, Rule},
    },
};
use std::array;
use std::collections::{BTreeMap, BTreeSet};
use std::ptr;
use syn::{Expr, Lit, Pat, Stmt};

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::schema_validation) enum ScopeId {
    Root {
        declaration: usize,
        ordinal: usize,
    },
    Boundary {
        declaration: usize,
        ordinal: usize,
    },
    Environment {
        declaration: usize,
        ordinal: usize,
    },
    FactoryOwner {
        declaration: usize,
        ordinal: usize,
    },
    Property(usize),
    StructuralAbsence(usize),
    FormatGroup(FormatFunction),
    FormatOwn(FormatFunction),
    FormatSlot {
        function: FormatFunction,
        ordinal: usize,
    },
    FormatEnvironment {
        function: FormatFunction,
        lexical: Vec<usize>,
    },
    Decoded(FormatFunction),
    Engine(String),
    EngineGroup,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum KernelPart {
    OwnEvents,
    A1,
    R1,
    I1,
    J1,
    N1,
    ReadinessH,
    InputHPlusT,
    FactoryMapEPlusT,
    EnvironmentCreationTransferRetirement,
    FactoryConstructionStructRetirement,
    FormatOwnEvents,
    DecodedInitialization,
    UuidPrefix,
    UuidViewHPlusT,
    U1,
    ResultEPlusT,
    FixedMetadataH,
    PropertyMapping,
    StructuralAbsence,
    P1P2G,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Pricing {
    ExistingKernel(KernelPart),
    CoveredBy(ScopeId),
    PerCallTemplate {
        template: ScopeId,
        invocations_upper: u64,
    },
    OptionConstruction {
        retirement: ScopeId,
    },
    BuiltinAndWholeScopeRetirement,
    EngineGroup,
    TemplateGroup,
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum NoDropBasis<'a> {
    BorrowedCapture {
        environment: ScopeId,
        site: &'a Site,
        binding: &'a Binding,
    },
    BuiltinScalarCapture {
        environment: ScopeId,
        site: &'a Site,
        binding: &'a Binding,
    },
    BuiltinU8ArrayDefaultDrop {
        function: FormatFunction,
        initializer: &'a str,
        elements: u64,
    },
    EmptyFormatCaptures {
        function: FormatFunction,
        expression: &'a str,
    },
    BorrowedFormatParameter {
        function: FormatFunction,
        expression: &'a str,
        source: &'a Ast<syn::ItemFn>,
    },
    SelectedBorrowedFormatCleanup {
        function: FormatFunction,
        expression: &'a str,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum EngineFunction {
    P1,
    SearchMapProbeAndHash,
    P2,
    G,
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct EngineExpression<'a> {
    pub program: &'a str,
    pub input: &'a super::super::ProgramEngineDiagnostic,
    pub heap_plus_inline: GeneratedLayoutKey,
    pub functions: [EngineFunction; 4],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct SourceCapLift {
    pub serialized_bytes: u64,
    pub input_tree_nodes: u64,
    pub representation_handoffs: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
// These are source join KEYS, not prices or C/I-to-work conversions.
// Carson must bind each to its actual priced source expression.
pub(in crate::schema_validation) enum RequiredJoin<'a> {
    FactoryOutputConsumption {
        declaration: &'a DeclarationKey,
        map: &'a Site,
        representation: GeneratedLayoutKey,
    },
    GeneratedDispatcherOwn {
        calls: &'a [OriginalCall],
    },
    StagingForwarderOwn {
        call: &'a OriginalCall,
    },
    EntropyServiceBody {
        entries_upper: u64,
    },
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct PopulationCap<'a> {
    pub declaration: &'a DeclarationKey,
    pub validation_root: usize,
    pub validations_upper: u64,
    pub factory_root: usize,
    pub factories_upper: u64,
}

pub(in crate::schema_validation) struct Work<'a> {
    pub owner: &'a CurrentPremiseObservation,
    pub source: &'a GeneratedWorkSource,
    pub histories: &'a SourceHistories,
    pub calls: &'a SourceCallCensus,
    pub cap_lift: SourceCapLift,
    pub layouts: BTreeSet<GeneratedLayoutKey>,
    pub scopes: BTreeMap<ScopeId, Pricing>,
    pub population_caps: Vec<PopulationCap<'a>>,
    pub required_joins: Vec<RequiredJoin<'a>>,
    pub no_drop: Vec<NoDropBasis<'a>>,
    pub engine: Vec<EngineExpression<'a>>,
    // Count only. The existing entropy-service owner must price its body once.
    pub external_seed_entries_upper: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum CheckedFunction {
    GeneratedBoundaryKernelAtSourceCaps,
}

pub(in crate::schema_validation) struct AxisFunction<'work, 'source> {
    pub unit: usize,
    pub function: CheckedFunction,
    pub work: &'work Work<'source>,
}

pub(in crate::schema_validation) fn fold<'a>(
    view: &Observation<'a>,
    source: &'a GeneratedWorkSource,
    histories: &'a SourceHistories,
    formats: &FormatStackData,
    calls: &'a SourceCallCensus,
) -> Result<Work<'a>, GeneratedWorkRefusal> {
    let expected = view.generated_work_source(histories, formats, calls)?;
    if &expected != source {
        return Err(GeneratedWorkRefusal::Roster);
    }
    let mut scopes = BTreeMap::new();
    let mut no_drop = Vec::new();
    declaration_scopes(source, &mut scopes, &mut no_drop)?;
    format_scopes(source, &mut scopes, &mut no_drop)?;
    let engine = engine_scopes(source, &mut scopes)?;
    validate_aliases(&scopes)?;
    let per_cache = view
        .seed_entries_per_cache()
        .ok_or(GeneratedWorkRefusal::ScopeEffect)?;
    let external_seed_entries_upper =
        source.engine.values().try_fold(0_u64, |total, program| {
            program
                .cache_histories
                .checked_mul(per_cache)
                .and_then(|entries| total.checked_add(entries))
                .ok_or(GeneratedWorkRefusal::Overflow)
        })?;
    Ok(Work {
        owner: view.0,
        source,
        histories,
        calls,
        cap_lift: SourceCapLift {
            serialized_bytes: histories.input_limits.serialized_bytes,
            input_tree_nodes: histories.input_limits.nodes,
            representation_handoffs: super::helpers::MAX_TRANSFER_HANDOFFS,
        },
        layouts: source.layout_requirements()?,
        scopes,
        no_drop,
        engine,
        population_caps: population_caps(source)?,
        required_joins: required_joins(source, calls, external_seed_entries_upper)?,
        external_seed_entries_upper,
    })
}

impl Work<'_> {
    // A_k(I_t)=projection_k(existing_generated_kernel(source at named caps,I_t)).
    // Aggregate at the retained independent F/V ceilings, NOT normalized per V.
    // Source bounds and the existing M<=4 cap justify b_k=c_k=0. Callers must
    // not multiply already-weighted generated counters by V again.
    pub(in crate::schema_validation) fn coefficients(
        &self,
    ) -> [(AxisFunction<'_, '_>, u64, u64); 14] {
        array::from_fn(|unit| {
            (
                AxisFunction {
                    unit,
                    function: CheckedFunction::GeneratedBoundaryKernelAtSourceCaps,
                    work: self,
                },
                0,
                0,
            )
        })
    }

    pub(in crate::schema_validation) fn evaluate(
        &self,
        layouts: &GeneratedWorkLayouts,
    ) -> Result<GeneratedBoundaryWork, GeneratedWorkRefusal> {
        common_domain(self.source, self)?;
        let lifted = lift_layouts(layouts)?;
        let result = self.owner.generated().generated_boundary_work(
            self.histories,
            &lifted,
            &self.source.formats,
        )?;
        if result.sources != self.source.declarations || result.layout_requirements != self.layouts
        {
            return Err(GeneratedWorkRefusal::Roster);
        }
        Ok(result)
    }
}

impl AxisFunction<'_, '_> {
    pub(in crate::schema_validation) fn evaluate(
        &self,
        layouts: &GeneratedWorkLayouts,
    ) -> Result<u64, GeneratedWorkRefusal> {
        self.work
            .evaluate(layouts)?
            .total
            .components()
            .get(self.unit)
            .copied()
            .flatten()
            .ok_or(GeneratedWorkRefusal::ScopeEffect)
    }
}

// Only the retained Recipe domain. This is NOT the global CommonWork predicate.
// Every required_joins entry must match a separately PRICED caller/coordinator
// expression before the final predicate accepts. Global CommonWork must join the
// original helper/type/source correspondence, native work, S1/S2 and services.
pub(in crate::schema_validation) fn common_domain(
    source: &GeneratedWorkSource,
    work: &Work<'_>,
) -> Result<(), GeneratedWorkRefusal> {
    if !ptr::eq(source, work.source)
        || source.declarations.is_empty()
        || work.scopes.is_empty()
        || work.cap_lift.serialized_bytes != source.formats.serialized_bytes_cap
        || work.cap_lift.serialized_bytes != work.histories.input_limits.serialized_bytes
        || work.cap_lift.input_tree_nodes != work.histories.input_limits.nodes
        || work.layouts != source.layout_requirements()?
    {
        return Err(GeneratedWorkRefusal::Roster);
    }
    let mut expected = BTreeMap::new();
    let mut bases = Vec::new();
    declaration_scopes(source, &mut expected, &mut bases)?;
    format_scopes(source, &mut expected, &mut bases)?;
    let expected_engine = engine_scopes(source, &mut expected)?;
    let per_cache = work
        .owner
        .seed_entries_per_cache()
        .ok_or(GeneratedWorkRefusal::ScopeEffect)?;
    let seeds = source.engine.values().try_fold(0_u64, |total, program| {
        program
            .cache_histories
            .checked_mul(per_cache)
            .and_then(|entries| total.checked_add(entries))
            .ok_or(GeneratedWorkRefusal::Overflow)
    })?;
    let axes_match = work
        .coefficients()
        .iter()
        .enumerate()
        .all(|(unit, (function, b, c))| {
            function.unit == unit
                && function.function == CheckedFunction::GeneratedBoundaryKernelAtSourceCaps
                && *b == 0
                && *c == 0
        });
    if !axes_match
        || expected != work.scopes
        || bases != work.no_drop
        || expected_engine != work.engine
        || population_caps(source)? != work.population_caps
        || required_joins(source, work.calls, seeds)? != work.required_joins
        || seeds != work.external_seed_entries_upper
        || work.cap_lift.representation_handoffs != super::helpers::MAX_TRANSFER_HANDOFFS
    {
        return Err(GeneratedWorkRefusal::ScopeEffect);
    }
    validate_aliases(&work.scopes)
}

fn population_caps(
    source: &GeneratedWorkSource,
) -> Result<Vec<PopulationCap<'_>>, GeneratedWorkRefusal> {
    source
        .declarations
        .iter()
        .map(|(declaration, body)| {
            let [validation, factory] = &body.own;
            if validation.root == factory.root {
                return Err(GeneratedWorkRefusal::Roster);
            }
            Ok(PopulationCap {
                declaration,
                validation_root: validation.root,
                validations_upper: validation.population,
                factory_root: factory.root,
                factories_upper: factory.population,
            })
        })
        .collect()
}

fn required_joins<'a>(
    source: &'a GeneratedWorkSource,
    calls: &'a SourceCallCensus,
    seeds: u64,
) -> Result<Vec<RequiredJoin<'a>>, GeneratedWorkRefusal> {
    let dispatcher = calls
        .dispatch
        .get("validate_native")
        .ok_or(GeneratedWorkRefusal::Source)?;
    let forwarder = calls
        .validation_forwarding
        .as_ref()
        .ok_or(GeneratedWorkRefusal::Source)?;
    let mut joins = vec![
        RequiredJoin::GeneratedDispatcherOwn { calls: dispatcher },
        RequiredJoin::StagingForwarderOwn { call: forwarder },
        RequiredJoin::EntropyServiceBody {
            entries_upper: seeds,
        },
    ];
    for (declaration, body) in &source.declarations {
        for row in &body.boundaries {
            if let GeneratedWorkRole::FactoryMap { outer, .. } = &row.role {
                joins.push(RequiredJoin::FactoryOutputConsumption {
                    declaration,
                    map: &row.site,
                    representation: GeneratedLayoutKey::FactoryCache {
                        owner: declaration.0.clone(),
                        marker: declaration.1.clone(),
                        representation: FactoryRepresentation::OutputOption,
                        cache_type: outer.clone(),
                    },
                });
            }
        }
    }
    Ok(joins)
}

fn lift_layouts(
    layouts: &GeneratedWorkLayouts,
) -> Result<GeneratedWorkLayouts, GeneratedWorkRefusal> {
    let mut transfers = BTreeMap::new();
    for key in layouts.transfers.keys() {
        let operand = super::transfer(layouts, key)?;
        transfers.insert(
            key.clone(),
            GeneratedTransferOperand {
                inline_bytes: operand.stride,
                handoffs_upper: super::helpers::MAX_TRANSFER_HANDOFFS,
            },
        );
    }
    Ok(GeneratedWorkLayouts {
        cache_inline_bytes: layouts.cache_inline_bytes,
        transfers,
    })
}

fn insert(
    scopes: &mut BTreeMap<ScopeId, Pricing>,
    id: ScopeId,
    pricing: Pricing,
) -> Result<(), GeneratedWorkRefusal> {
    if scopes.insert(id, pricing).is_some() {
        return Err(GeneratedWorkRefusal::Roster);
    }
    Ok(())
}

fn validate_aliases(scopes: &BTreeMap<ScopeId, Pricing>) -> Result<(), GeneratedWorkRefusal> {
    for (start, pricing) in scopes {
        let target = match pricing {
            Pricing::CoveredBy(target)
            | Pricing::OptionConstruction { retirement: target }
            | Pricing::PerCallTemplate {
                template: target, ..
            } => target,
            Pricing::ExistingKernel(_)
            | Pricing::BuiltinAndWholeScopeRetirement
            | Pricing::EngineGroup
            | Pricing::TemplateGroup => continue,
        };
        let mut active = BTreeSet::from([start]);
        let mut next = target;
        loop {
            if !active.insert(next) {
                return Err(GeneratedWorkRefusal::Roster);
            }
            match scopes.get(next).ok_or(GeneratedWorkRefusal::ScopeEffect)? {
                Pricing::CoveredBy(successor)
                | Pricing::OptionConstruction {
                    retirement: successor,
                }
                | Pricing::PerCallTemplate {
                    template: successor,
                    ..
                } => next = successor,
                Pricing::ExistingKernel(_)
                | Pricing::BuiltinAndWholeScopeRetirement
                | Pricing::EngineGroup
                | Pricing::TemplateGroup => break,
            }
        }
    }
    Ok(())
}

fn engine_scopes<'a>(
    source: &'a GeneratedWorkSource,
    scopes: &mut BTreeMap<ScopeId, Pricing>,
) -> Result<Vec<EngineExpression<'a>>, GeneratedWorkRefusal> {
    if source.engine.is_empty() {
        return Err(GeneratedWorkRefusal::Roster);
    }
    insert(scopes, ScopeId::EngineGroup, Pricing::EngineGroup)?;
    source
        .engine
        .iter()
        .map(|(program, input)| {
            if input.cache_inline_bytes.is_some() || input.nfa_states == 0 || input.map_buckets == 0
            {
                return Err(GeneratedWorkRefusal::ScopeEffect);
            }
            insert(
                scopes,
                ScopeId::Engine(program.clone()),
                Pricing::ExistingKernel(KernelPart::P1P2G),
            )?;
            Ok(EngineExpression {
                program,
                input,
                heap_plus_inline: GeneratedLayoutKey::MetaCache,
                functions: [
                    EngineFunction::P1,
                    EngineFunction::SearchMapProbeAndHash,
                    EngineFunction::P2,
                    EngineFunction::G,
                ],
            })
        })
        .collect()
}

fn declaration_scopes<'a>(
    source: &'a GeneratedWorkSource,
    scopes: &mut BTreeMap<ScopeId, Pricing>,
    no_drop: &mut Vec<NoDropBasis<'a>>,
) -> Result<(), GeneratedWorkRefusal> {
    for (declaration, body) in source.declarations.values().enumerate() {
        let mut roots = BTreeSet::new();
        for (ordinal, own) in body.own.iter().enumerate() {
            if !roots.insert(own.root) {
                return Err(GeneratedWorkRefusal::Roster);
            }
            for (each, all) in own.rows {
                if each
                    .checked_mul(own.population)
                    .ok_or(GeneratedWorkRefusal::Overflow)?
                    != all
                {
                    return Err(GeneratedWorkRefusal::Roster);
                }
            }
            insert(
                scopes,
                ScopeId::Root {
                    declaration,
                    ordinal,
                },
                Pricing::ExistingKernel(KernelPart::OwnEvents),
            )?;
        }
        for (ordinal, row) in body.boundaries.iter().enumerate() {
            let pricing = boundary_pricing(declaration, body, row)?;
            insert(
                scopes,
                ScopeId::Boundary {
                    declaration,
                    ordinal,
                },
                pricing,
            )?;
        }
        environment_scopes(declaration, body, scopes, no_drop)?;
        factory_scopes(declaration, body, scopes)?;
        body.property
            .property_visits_upper()
            .map_err(|_error| GeneratedWorkRefusal::Source)?;
        insert(
            scopes,
            ScopeId::Property(declaration),
            Pricing::ExistingKernel(KernelPart::PropertyMapping),
        )?;
        if body.absence != (0, 0) {
            return Err(GeneratedWorkRefusal::Source);
        }
        insert(
            scopes,
            ScopeId::StructuralAbsence(declaration),
            Pricing::ExistingKernel(KernelPart::StructuralAbsence),
        )?;
    }
    Ok(())
}

fn boundary_pricing(
    declaration: usize,
    body: &super::GeneratedBodyWorkInputs,
    row: &super::GeneratedBoundaryWorkInput,
) -> Result<Pricing, GeneratedWorkRefusal> {
    let part = match &row.role {
        GeneratedWorkRole::A1(_) => KernelPart::A1,
        GeneratedWorkRole::R1(_) => KernelPart::R1,
        GeneratedWorkRole::N1(_) => KernelPart::N1,
        GeneratedWorkRole::J1 { .. } => KernelPart::J1,
        GeneratedWorkRole::I1 {
            is_driver: true, ..
        } => KernelPart::I1,
        GeneratedWorkRole::I1 {
            driver,
            is_driver: false,
            ..
        } => {
            let ordinal = unique_boundary(body, |candidate| {
                matches!(&candidate.role,
                GeneratedWorkRole::I1 { driver: owner, is_driver: true, .. } if owner == driver)
            })?;
            return Ok(Pricing::CoveredBy(ScopeId::Boundary {
                declaration,
                ordinal,
            }));
        }
        GeneratedWorkRole::Readiness => KernelPart::ReadinessH,
        GeneratedWorkRole::InputNew { lineage } => {
            super::check_input_chain(&body.boundaries, row, lineage)?;
            KernelPart::InputHPlusT
        }
        GeneratedWorkRole::InputEarliest { lineage } => {
            super::check_input_origin(&body.boundaries, row, lineage)?;
            let ordinal = unique_boundary(body, |candidate| {
                matches!(&candidate.role,
                GeneratedWorkRole::InputNew { lineage: owner } if owner == lineage)
            })?;
            return Ok(Pricing::CoveredBy(ScopeId::Boundary {
                declaration,
                ordinal,
            }));
        }
        GeneratedWorkRole::EngineSearch { input } => {
            unique_boundary(body, |candidate| {
                matches!(&candidate.role,
                GeneratedWorkRole::InputNew { lineage } if lineage == input)
            })?;
            return Ok(Pricing::CoveredBy(ScopeId::EngineGroup));
        }
        GeneratedWorkRole::EngineConstruction => {
            return Ok(Pricing::CoveredBy(ScopeId::EngineGroup));
        }
        GeneratedWorkRole::FactoryMap { .. } => KernelPart::FactoryMapEPlusT,
        GeneratedWorkRole::Format(kind) => {
            return Ok(Pricing::PerCallTemplate {
                template: ScopeId::FormatGroup(format_function(*kind)?),
                invocations_upper: row.invocations_upper,
            });
        }
    };
    Ok(Pricing::ExistingKernel(part))
}

fn unique_boundary(
    body: &super::GeneratedBodyWorkInputs,
    selected: impl Fn(&super::GeneratedBoundaryWorkInput) -> bool,
) -> Result<usize, GeneratedWorkRefusal> {
    let rows = body
        .boundaries
        .iter()
        .enumerate()
        .filter(|(_, row)| selected(row))
        .map(|(ordinal, _)| ordinal)
        .collect::<Vec<_>>();
    let [ordinal] = rows.as_slice() else {
        return Err(GeneratedWorkRefusal::Roster);
    };
    Ok(*ordinal)
}

fn environment_scopes<'a>(
    declaration: usize,
    body: &'a super::GeneratedBodyWorkInputs,
    scopes: &mut BTreeMap<ScopeId, Pricing>,
    no_drop: &mut Vec<NoDropBasis<'a>>,
) -> Result<(), GeneratedWorkRefusal> {
    for (ordinal, environment) in body.environments.iter().enumerate() {
        if u64::try_from(environment.uses.len()).map_err(|_error| GeneratedWorkRefusal::Overflow)?
            != environment.fields_upper
        {
            return Err(GeneratedWorkRefusal::Roster);
        }
        let id = ScopeId::Environment {
            declaration,
            ordinal,
        };
        for (site, binding) in &environment.uses {
            let basis = if binding.borrowed {
                NoDropBasis::BorrowedCapture {
                    environment: id.clone(),
                    site,
                    binding,
                }
            } else if matches!(binding.ty, Ty::Bool | Ty::Scalar | Ty::Unit) {
                NoDropBasis::BuiltinScalarCapture {
                    environment: id.clone(),
                    site,
                    binding,
                }
            } else {
                return Err(GeneratedWorkRefusal::ScopeEffect);
            };
            no_drop.push(basis);
        }
        insert(
            scopes,
            id,
            Pricing::ExistingKernel(KernelPart::EnvironmentCreationTransferRetirement),
        )?;
    }
    Ok(())
}

fn factory_scopes(
    declaration: usize,
    body: &super::GeneratedBodyWorkInputs,
    scopes: &mut BTreeMap<ScopeId, Pricing>,
) -> Result<(), GeneratedWorkRefusal> {
    for (ordinal, owner) in body.factory_owners.iter().enumerate() {
        let pricing = match &owner.role {
            GeneratedFactoryOwnerRole::Struct { .. } => {
                Pricing::ExistingKernel(KernelPart::FactoryConstructionStructRetirement)
            }
            GeneratedFactoryOwnerRole::OptionInput { map } => {
                let boundary = unique_boundary(body, |row| {
                    row.site == *map && matches!(&row.role, GeneratedWorkRole::FactoryMap { .. })
                })?;
                Pricing::OptionConstruction {
                    retirement: ScopeId::Boundary {
                        declaration,
                        ordinal: boundary,
                    },
                }
            }
        };
        insert(
            scopes,
            ScopeId::FactoryOwner {
                declaration,
                ordinal,
            },
            pricing,
        )?;
    }
    Ok(())
}

fn format_function(kind: PropertyNonJson) -> Result<FormatFunction, GeneratedWorkRefusal> {
    match kind {
        PropertyNonJson::UuidBytes => Ok(FormatFunction::Uuid),
        PropertyNonJson::HostnameBytes => Ok(FormatFunction::Hostname),
        PropertyNonJson::Readiness
        | PropertyNonJson::CacheConstruction
        | PropertyNonJson::RegexInput
        | PropertyNonJson::RegexHalfSearch => Err(GeneratedWorkRefusal::ScopeEffect),
    }
}

fn format_scopes<'a>(
    source: &'a GeneratedWorkSource,
    scopes: &mut BTreeMap<ScopeId, Pricing>,
    no_drop: &mut Vec<NoDropBasis<'a>>,
) -> Result<(), GeneratedWorkRefusal> {
    let mut reached = BTreeSet::new();
    for body in source.declarations.values() {
        for row in &body.boundaries {
            if let GeneratedWorkRole::Format(kind) = row.role {
                reached.insert(format_function(kind)?);
            }
        }
    }
    for function in reached {
        let body = source
            .formats
            .functions
            .get(&function)
            .ok_or(GeneratedWorkRefusal::Source)?;
        insert(
            scopes,
            ScopeId::FormatGroup(function),
            Pricing::TemplateGroup,
        )?;
        insert(
            scopes,
            ScopeId::FormatOwn(function),
            Pricing::ExistingKernel(KernelPart::FormatOwnEvents),
        )?;
        for (ordinal, slot) in body.slots.iter().enumerate() {
            if slot.function != function || slot.profile != super::format_profile(slot.kind) {
                return Err(GeneratedWorkRefusal::ScopeEffect);
            }
            let pricing = format_pricing(function, ordinal, body)?;
            insert(scopes, ScopeId::FormatSlot { function, ordinal }, pricing)?;
            if slot.kind == FormatSlotKind::BorrowedCleanup {
                no_drop.push(NoDropBasis::SelectedBorrowedFormatCleanup {
                    function,
                    expression: &slot.expression,
                });
            }
        }
        format_environment_scopes(function, body, scopes, no_drop)?;
        match (function, body.decoded_elements) {
            (FormatFunction::Uuid, Some(elements)) => {
                let initializer = byte_array_basis(body, elements)?;
                no_drop.push(NoDropBasis::BuiltinU8ArrayDefaultDrop {
                    function,
                    initializer,
                    elements,
                });
                insert(
                    scopes,
                    ScopeId::Decoded(function),
                    Pricing::ExistingKernel(KernelPart::DecodedInitialization),
                )?;
            }
            (FormatFunction::Hostname, None) => {}
            (FormatFunction::Uuid, None) | (FormatFunction::Hostname, Some(_)) => {
                return Err(GeneratedWorkRefusal::Source);
            }
        }
    }
    Ok(())
}

fn format_pricing(
    function: FormatFunction,
    ordinal: usize,
    body: &FormatSourceWork,
) -> Result<Pricing, GeneratedWorkRefusal> {
    let slot = body
        .slots
        .get(ordinal)
        .ok_or(GeneratedWorkRefusal::Roster)?;
    let part = match slot.kind {
        FormatSlotKind::UuidPrefix => KernelPart::UuidPrefix,
        FormatSlotKind::UuidAsBytes | FormatSlotKind::UuidAsOut => KernelPart::UuidViewHPlusT,
        FormatSlotKind::UuidParser => KernelPart::U1,
        FormatSlotKind::UuidResult => KernelPart::ResultEPlusT,
        FormatSlotKind::HostnameLength => KernelPart::FixedMetadataH,
        FormatSlotKind::HostnameReadiness => KernelPart::ReadinessH,
        FormatSlotKind::HostnameBorrow
        | FormatSlotKind::HostnameResult
        | FormatSlotKind::HostnameOption => KernelPart::A1,
        FormatSlotKind::HostnameInput => KernelPart::InputHPlusT,
        FormatSlotKind::UuidBytes | FormatSlotKind::UuidAscii => {
            let matches = body
                .slots
                .iter()
                .enumerate()
                .filter(|(_, candidate)| candidate.kind == FormatSlotKind::UuidPrefix)
                .map(|(index, _)| index)
                .collect::<Vec<_>>();
            let [prefix] = matches.as_slice() else {
                return Err(GeneratedWorkRefusal::Roster);
            };
            return Ok(Pricing::CoveredBy(ScopeId::FormatSlot {
                function,
                ordinal: *prefix,
            }));
        }
        FormatSlotKind::EngineCacheCreate
        | FormatSlotKind::EngineSearch
        | FormatSlotKind::EngineCacheDrop => {
            return Ok(Pricing::CoveredBy(ScopeId::EngineGroup));
        }
        FormatSlotKind::BorrowedCleanup => return Ok(Pricing::BuiltinAndWholeScopeRetirement),
    };
    Ok(Pricing::ExistingKernel(part))
}

fn format_environment_scopes<'a>(
    function: FormatFunction,
    body: &'a FormatSourceWork,
    scopes: &mut BTreeMap<ScopeId, Pricing>,
    no_drop: &mut Vec<NoDropBasis<'a>>,
) -> Result<(), GeneratedWorkRefusal> {
    for region in &body.own.regions {
        if let Population::Callback(site) = &region.population {
            let basis = match function {
                FormatFunction::Uuid => NoDropBasis::EmptyFormatCaptures {
                    function,
                    expression: &region.expression,
                },
                FormatFunction::Hostname => {
                    borrowed_format_parameter(body)?;
                    NoDropBasis::BorrowedFormatParameter {
                        function,
                        expression: &region.expression,
                        source: &body.source,
                    }
                }
            };
            no_drop.push(basis);
            insert(
                scopes,
                ScopeId::FormatEnvironment {
                    function,
                    lexical: site.lexical.clone(),
                },
                Pricing::ExistingKernel(KernelPart::EnvironmentCreationTransferRetirement),
            )?;
        }
    }
    Ok(())
}

fn borrowed_format_parameter(body: &FormatSourceWork) -> Result<(), GeneratedWorkRefusal> {
    let parameters = body.source.sig.inputs.iter().collect::<Vec<_>>();
    let [syn::FnArg::Typed(parameter)] = parameters.as_slice() else {
        return Err(GeneratedWorkRefusal::Source);
    };
    let syn::Type::Reference(reference) = parameter.ty.as_ref() else {
        return Err(GeneratedWorkRefusal::Source);
    };
    let syn::Type::Path(path) = reference.elem.as_ref() else {
        return Err(GeneratedWorkRefusal::Source);
    };
    if reference.mutability.is_some() || path.qself.is_some() || !path.path.is_ident("str") {
        return Err(GeneratedWorkRefusal::Source);
    }
    Ok(())
}

fn byte_array_basis(body: &FormatSourceWork, elements: u64) -> Result<&str, GeneratedWorkRefusal> {
    let mut initializer = None;
    for statement in &body.source.block.stmts {
        if let Stmt::Local(local) = statement
            && let Some(value) = &local.init
            && let Expr::Repeat(repeat) = value.expr.as_ref()
        {
            let Pat::Ident(binding) = &local.pat else {
                return Err(GeneratedWorkRefusal::Source);
            };
            let (Expr::Lit(byte), Expr::Lit(length)) = (repeat.expr.as_ref(), repeat.len.as_ref())
            else {
                return Err(GeneratedWorkRefusal::Source);
            };
            let (Lit::Int(byte_value), Lit::Int(length_value)) = (&byte.lit, &length.lit) else {
                return Err(GeneratedWorkRefusal::Source);
            };
            if binding.ident != "decoded"
                || byte_value.suffix() != "u8"
                || byte_value
                    .base10_parse::<u8>()
                    .map_err(|_error| GeneratedWorkRefusal::Source)?
                    != 0
                || length_value
                    .base10_parse::<u64>()
                    .map_err(|_error| GeneratedWorkRefusal::Source)?
                    != elements
            {
                return Err(GeneratedWorkRefusal::Source);
            }
            let expression = tokens(repeat);
            let events = body
                .own
                .events
                .iter()
                .filter(|event| event.rule == Rule::Construction && event.expression == expression)
                .collect::<Vec<_>>();
            let [event] = events.as_slice() else {
                return Err(GeneratedWorkRefusal::Source);
            };
            if initializer.replace(event.expression.as_str()).is_some() {
                return Err(GeneratedWorkRefusal::Source);
            }
        }
    }
    initializer.ok_or(GeneratedWorkRefusal::Source)
}

#[cfg(test)]
mod tests {
    use super::{
        GeneratedLayoutKey, GeneratedTransferOperand, GeneratedWorkLayouts, GeneratedWorkRefusal,
        KernelPart, Pricing, ScopeId, byte_array_basis, lift_layouts, validate_aliases,
    };
    use crate::schema_validation::{
        operations::source_syntax::tokens,
        stack::FormatFunction,
        work::{FormatSourceWork, source_events},
    };
    use std::collections::BTreeMap;
    use syn::{ItemFn, Stmt};

    #[test]
    fn missing_shared_owner_and_cycles_refuse_even_without_numeric_work() {
        let first = ScopeId::Boundary {
            declaration: 0,
            ordinal: 0,
        };
        let second = ScopeId::Boundary {
            declaration: 0,
            ordinal: 1,
        };
        let missing = BTreeMap::from([(first.clone(), Pricing::CoveredBy(second.clone()))]);
        assert_eq!(
            validate_aliases(&missing),
            Err(GeneratedWorkRefusal::ScopeEffect)
        );
        let cycle = BTreeMap::from([
            (first.clone(), Pricing::CoveredBy(second.clone())),
            (second.clone(), Pricing::CoveredBy(first.clone())),
        ]);
        assert_eq!(validate_aliases(&cycle), Err(GeneratedWorkRefusal::Roster));
        let shared = BTreeMap::from([
            (first, Pricing::CoveredBy(second.clone())),
            (second, Pricing::ExistingKernel(KernelPart::InputHPlusT)),
        ]);
        assert_eq!(validate_aliases(&shared), Ok(()));
    }

    #[test]
    fn per_call_template_chains_reach_template_group_terminals() {
        let application = ScopeId::Boundary {
            declaration: 0,
            ordinal: 0,
        };
        let template = ScopeId::FormatGroup(FormatFunction::Uuid);
        let bridge = ScopeId::FormatOwn(FormatFunction::Uuid);
        let terminal = ScopeId::FormatSlot {
            function: FormatFunction::Uuid,
            ordinal: 0,
        };
        for invocations_upper in [0, 7] {
            let scopes = BTreeMap::from([
                (
                    application.clone(),
                    Pricing::PerCallTemplate {
                        template: template.clone(),
                        invocations_upper,
                    },
                ),
                (
                    template.clone(),
                    Pricing::PerCallTemplate {
                        template: bridge.clone(),
                        invocations_upper,
                    },
                ),
                (bridge.clone(), Pricing::CoveredBy(terminal.clone())),
                (terminal.clone(), Pricing::TemplateGroup),
            ]);
            assert_eq!(validate_aliases(&scopes), Ok(()));
        }
    }

    #[test]
    fn per_call_template_missing_owner_refuses_at_first_or_inner_hop() {
        let application = ScopeId::Boundary {
            declaration: 0,
            ordinal: 0,
        };
        let template = ScopeId::FormatGroup(FormatFunction::Uuid);
        let missing = ScopeId::FormatOwn(FormatFunction::Uuid);
        for invocations_upper in [0, 7] {
            let first = BTreeMap::from([(
                application.clone(),
                Pricing::PerCallTemplate {
                    template: missing.clone(),
                    invocations_upper,
                },
            )]);
            assert_eq!(
                validate_aliases(&first),
                Err(GeneratedWorkRefusal::ScopeEffect)
            );
            let inner = BTreeMap::from([
                (application.clone(), Pricing::CoveredBy(template.clone())),
                (
                    template.clone(),
                    Pricing::PerCallTemplate {
                        template: missing.clone(),
                        invocations_upper,
                    },
                ),
            ]);
            assert_eq!(
                validate_aliases(&inner),
                Err(GeneratedWorkRefusal::ScopeEffect)
            );
        }
    }

    #[test]
    fn per_call_template_direct_and_mixed_cycles_refuse_at_zero_too() {
        let application = ScopeId::Boundary {
            declaration: 0,
            ordinal: 0,
        };
        let template = ScopeId::FormatGroup(FormatFunction::Uuid);
        for invocations_upper in [0, 7] {
            let direct = BTreeMap::from([(
                application.clone(),
                Pricing::PerCallTemplate {
                    template: application.clone(),
                    invocations_upper,
                },
            )]);
            assert_eq!(validate_aliases(&direct), Err(GeneratedWorkRefusal::Roster));
            let outward = BTreeMap::from([
                (
                    application.clone(),
                    Pricing::PerCallTemplate {
                        template: template.clone(),
                        invocations_upper,
                    },
                ),
                (template.clone(), Pricing::CoveredBy(application.clone())),
            ]);
            assert_eq!(
                validate_aliases(&outward),
                Err(GeneratedWorkRefusal::Roster)
            );
            let inward = BTreeMap::from([
                (application.clone(), Pricing::CoveredBy(template.clone())),
                (
                    template.clone(),
                    Pricing::PerCallTemplate {
                        template: application.clone(),
                        invocations_upper,
                    },
                ),
            ]);
            assert_eq!(validate_aliases(&inward), Err(GeneratedWorkRefusal::Roster));
        }
    }

    #[test]
    fn handoff_cap_lifts_only_the_existing_approved_operand() {
        for incoming in [1, 4] {
            let layouts = GeneratedWorkLayouts {
                cache_inline_bytes: None,
                transfers: BTreeMap::from([(
                    GeneratedLayoutKey::Input,
                    GeneratedTransferOperand {
                        inline_bytes: Some(13),
                        handoffs_upper: incoming,
                    },
                )]),
            };
            let lifted = lift_layouts(&layouts).unwrap();
            assert_eq!(lifted.cache_inline_bytes, None);
            assert_eq!(
                lifted.transfers.get(&GeneratedLayoutKey::Input),
                Some(&GeneratedTransferOperand {
                    inline_bytes: Some(13),
                    handoffs_upper: 4,
                })
            );
        }
        let missing = GeneratedWorkLayouts {
            cache_inline_bytes: None,
            transfers: BTreeMap::from([(
                GeneratedLayoutKey::Input,
                GeneratedTransferOperand {
                    inline_bytes: None,
                    handoffs_upper: 4,
                },
            )]),
        };
        assert_eq!(
            lift_layouts(&missing).map(|_value| ()),
            Err(GeneratedWorkRefusal::MissingLayout(
                GeneratedLayoutKey::Input
            ))
        );
        let changed = GeneratedWorkLayouts {
            cache_inline_bytes: None,
            transfers: BTreeMap::from([(
                GeneratedLayoutKey::Input,
                GeneratedTransferOperand {
                    inline_bytes: Some(13),
                    handoffs_upper: 5,
                },
            )]),
        };
        assert_eq!(
            lift_layouts(&changed).map(|_value| ()),
            Err(GeneratedWorkRefusal::ScopeEffect)
        );
    }

    #[test]
    fn decoded_zero_cleanup_has_exact_builtin_array_source_basis() {
        let good = array_source(syn::parse_quote! {
            fn uuid(value: &str) -> bool { let mut decoded = [0_u8; 16]; true }
        });
        assert_eq!(byte_array_basis(&good, 16).map(|_basis| ()), Ok(()));
        let cases: [ItemFn; 4] = [
            syn::parse_quote! { fn uuid(value: &str) -> bool { let mut decoded = [0_u16; 16]; true } },
            syn::parse_quote! { fn uuid(value: &str) -> bool { let mut other = [0_u8; 16]; true } },
            syn::parse_quote! { fn uuid(value: &str) -> bool { let mut decoded = [0_u8; 17]; true } },
            syn::parse_quote! { fn uuid(value: &str) -> bool { let mut decoded = [String::new(); 16]; true } },
        ];
        for source in cases {
            assert_eq!(
                byte_array_basis(&array_source(source), 16),
                Err(GeneratedWorkRefusal::Source)
            );
        }
        let mut missing = array_source(syn::parse_quote! {
            fn uuid(value: &str) -> bool { let mut decoded = [0_u8; 16]; true }
        });
        missing.own.events.clear();
        assert_eq!(
            byte_array_basis(&missing, 16),
            Err(GeneratedWorkRefusal::Source)
        );
    }

    // Synthetic source-policy DATA only; this builds no binding or certificate.
    fn array_source(source: ItemFn) -> FormatSourceWork {
        let Some(Stmt::Local(local)) = source.block.stmts.first() else {
            panic!("byte binding");
        };
        let value = &local.init.as_ref().unwrap().expr;
        let function = "formats::uuid".to_owned();
        let site = source_events::Site {
            function: function.clone(),
            lexical: vec![0],
        };
        let event = source_events::Event {
            site,
            expression: tokens(value),
            population: source_events::Population::Function(function),
            rule: source_events::Rule::Construction,
            units: [1, 0, 0],
            covered_by: None,
        };
        FormatSourceWork {
            source: source.into(),
            calls: Vec::new(),
            own: source_events::Plan {
                events: vec![event],
                regions: Vec::new(),
                opaque_entries: Vec::new(),
            },
            populations: BTreeMap::new(),
            slots: Vec::new(),
            decoded_elements: Some(16),
        }
    }
}
