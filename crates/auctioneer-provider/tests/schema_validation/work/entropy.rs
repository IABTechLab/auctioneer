//! Tests-first caller-side entropy contract. No actual-source or cost authority.
//!
//! `N_seed` counts the whole `std::hash::RandomState::new` entry, not OS calls.
//! Warm TLS does not erase an entry; cold acquisition/retries remain within the
//! existing whole-body `HostEntropy` service. Its fact/lifetime controls stay in
//! operations, including thread/process populations, never an `N_seed` multiple.
//! Map setup, initial-state insertion, hashing/probing/growth and cleanup remain
//! ordinary common obligations. No ledger unit is priced by this sidecar.
//! Seed multiplicity is the validated technical premise, not a derivation from
//! private engine/std bodies. Constructor and hostname invocation populations
//! are source-derived in Work from Recipe and bounded caller populations;
//! ordered partial prefixes remain Storage schedule obligations.
//!
//! All branch/pattern conditions, compiler/features, source snapshots, ordered
//! caller rows and invocation ceilings below are DATA. Actual use must join the
//! existing checked `Recipe` and storage owner schedule to the same captured
//! program certificates and bracket source interpretation with existing reads.
//! This file opens no new loader, classifier, engine or source-completion path.

use super::histories::DeclarationHistory;
use crate::schema_validation::operations::{
    Primitive, WorkLedger,
    model::{Recipe, Site},
    premises,
};
use crate::schema_validation::storage::{OwnerSchedule, owner_schedule_data};
use std::collections::BTreeSet;
use std::path::PathBuf;

// Source roles only, not additional WorkLedger units.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::schema_validation) enum SourceUnit {
    Hostname,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Direction {
    Forward,
    Reverse,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PatternScope {
    SelectedAnchoredOrEndAnchored,
    ReverseInner,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CacheBranch {
    PairedHybrid,
    ReverseInner,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Condition {
    PatternScope,
    CacheBranch,
    HostnameGuard,
    SeedMultiplicity,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CompilerData {
    executable: PathBuf,
    verbose: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct SourceData {
    unit: SourceUnit,
    path: PathBuf,
    before: Vec<u8>,
    after: Vec<u8>,
    sha256: String,
}

// Supplied projection of a generated initializer, not a replacement storage
// schedule or a constructor of storage::source's private OwnerSchedule.
#[derive(Clone, Debug, Eq, PartialEq)]
struct ConstructorData {
    site: Site,
    program: String,
    field: String,
    completed_siblings: Vec<String>,
    pattern: String,
    scope: Option<PatternScope>,
    branch: Option<CacheBranch>,
    directions: Vec<Direction>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CallbackData {
    site: Site,
    pattern: String,
    scope: Option<PatternScope>,
    branch: Option<CacheBranch>,
    guarded_creation: Option<bool>,
    directions: Vec<Direction>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ConstructionData {
    premise: premises::FixturePremiseData<'static>,
    binding: premises::FixtureBinding<'static>,
    compiler: CompilerData,
    workspace: PathBuf,
    features: BTreeSet<String>,
    sources: Vec<SourceData>,
    constructors: Vec<ConstructorData>,
    hostname: CallbackData,
}

// Source-site invocation hypotheses. Zero still needs a present site record.
#[derive(Clone, Debug, Eq, PartialEq)]
struct InvocationData {
    constructors: Vec<(Site, u64)>,
    hostname: (Site, u64),
}

#[derive(Debug, Eq, PartialEq)]
struct SeedContract {
    entry: &'static str,
    constructor_sites: Vec<Site>,
    hostname_site: Site,
    programs: Vec<String>,
    // Possible seed-entry counts for each ordered constructor prefix, not
    // private direction order, reachable paths or prices for partial cleanup.
    prefixes: Vec<[u64; 3]>,
    generated_cache_calls: u64,
    hostname_cache_calls: u64,
    seed_entries: u64,
    source_requirements: BTreeSet<SourceUnit>,
    ordinary_obligations: BTreeSet<Primitive>,
    ledger: WorkLedger,
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Refusal {
    Premise(premises::Refusal),
    MissingSourceProof,
    MissingSource(SourceUnit),
    DuplicateSource(SourceUnit),
    SourceChanged(SourceUnit),
    SourcePath(SourceUnit),
    SourceShape(SourceUnit),
    CompilerMismatch,
    FeatureMismatch,
    MissingCondition(Condition),
    UnsupportedBranch,
    Schedule,
    MissingDirection(Direction),
    DuplicateDirection(Direction),
    DirectionOrder,
    MissingInvocation,
    DuplicateInvocation,
    Overflow,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct SeedEntryPopulation {
    generated_cache_constructions_upper: u64,
    hostname_cache_constructions_upper: u64,
    cache_constructions_upper: u64,
    seed_entries_per_cache: u64,
    seed_entries_upper: u64,
}

impl SeedEntryPopulation {
    pub(in crate::schema_validation) fn counts(&self) -> (u64, u64, u64, u64, u64) {
        (
            self.generated_cache_constructions_upper,
            self.hostname_cache_constructions_upper,
            self.cache_constructions_upper,
            self.seed_entries_per_cache,
            self.seed_entries_upper,
        )
    }
}

pub(in crate::schema_validation) fn seed_entry_population(
    declarations: &[DeclarationHistory],
    seed_entries_per_cache_premise: Option<u64>,
) -> Result<SeedEntryPopulation, Refusal> {
    let seed_entries_per_cache = seed_entries_per_cache(seed_entries_per_cache_premise)?;
    if declarations.is_empty() {
        return Err(Refusal::MissingSourceProof);
    }

    let mut identities = BTreeSet::new();
    let mut generated_cache_constructions_upper = 0_u64;
    let mut hostname_cache_constructions_upper = 0_u64;
    for declaration in declarations {
        if !identities.insert((declaration.owner.as_str(), declaration.marker.as_str())) {
            return Err(Refusal::DuplicateInvocation);
        }
        if declaration.hostname_callbacks_upper < declaration.hostname_callbacks_per_validation {
            return Err(Refusal::MissingInvocation);
        }
        for program in &declaration.programs {
            generated_cache_constructions_upper = generated_cache_constructions_upper
                .checked_add(program.cache_constructions_upper)
                .ok_or(Refusal::Overflow)?;
        }
        hostname_cache_constructions_upper = hostname_cache_constructions_upper
            .checked_add(declaration.hostname_callbacks_upper)
            .ok_or(Refusal::Overflow)?;
    }

    let cache_constructions_upper = generated_cache_constructions_upper
        .checked_add(hostname_cache_constructions_upper)
        .ok_or(Refusal::Overflow)?;
    let seed_entries_upper =
        random_state_seed_entries(cache_constructions_upper, Some(seed_entries_per_cache))?;
    Ok(SeedEntryPopulation {
        generated_cache_constructions_upper,
        hostname_cache_constructions_upper,
        cache_constructions_upper,
        seed_entries_per_cache,
        seed_entries_upper,
    })
}

#[cfg(test)]
mod tests {
    use super::super::histories::ProgramPopulation;
    use super::*;
    use crate::schema_build::schema_regex_vendor::FEATURES;
    use crate::schema_build::selected::probe_compiler;
    use crate::schema_formats::HOSTNAME_SOURCE;
    use crate::schema_residency::read_regular;
    use crate::schema_validation::operations::{
        self,
        model::{self, Kind, Origin},
        premises::tests::{compiler_slot, packet_binding_mut, std_abi_allocator_service_slot},
    };
    use quote::{ToTokens as _, quote};
    use sha2::{Digest as _, Sha256};
    use std::str::from_utf8;
    use std::{path::Path, slice};

    fn source_requirements() -> BTreeSet<SourceUnit> {
        BTreeSet::from([SourceUnit::Hostname])
    }

    fn declaration(
        owner: &str,
        marker: &str,
        constructors: &[u64],
        hostname_per_validation: u64,
        hostname_upper: u64,
    ) -> DeclarationHistory {
        DeclarationHistory {
            owner: owner.to_owned(),
            marker: marker.to_owned(),
            factory_wrapper_map_site: None,
            programs: constructors
                .iter()
                .enumerate()
                .map(|(index, upper)| ProgramPopulation {
                    history: super::super::histories::SearchHistory {
                        identity: format!("{owner}:program:{index}"),
                        pattern: "^fake".to_owned(),
                        input_bytes: 12,
                        calls: 1,
                    },
                    cache_constructions_upper: *upper,
                })
                .collect(),
            hostname_factory_callback_sites: Vec::new(),
            hostname_validation_callback_sites: Vec::new(),
            hostname_callbacks_per_validation: hostname_per_validation,
            hostname_callbacks_upper: hostname_upper,
        }
    }

    #[test]
    fn seed_entry_population_uses_source_bounded_callback_invocations() {
        let declarations = [
            declaration("fake_alpha", "FakeSchema0", &[3, 2], 4, 12),
            declaration("fake_beta", "FakeSchema1", &[1], 7, 21),
        ];
        assert_eq!(
            seed_entry_population(&declarations, Some(2)),
            Ok(SeedEntryPopulation {
                generated_cache_constructions_upper: 6,
                hostname_cache_constructions_upper: 33,
                cache_constructions_upper: 39,
                seed_entries_per_cache: 2,
                seed_entries_upper: 78,
            })
        );

        let repeated_callbacks = [
            declaration("fake_alpha", "FakeSchema0", &[3, 2], 4, 13),
            declarations[1].clone(),
        ];
        assert_eq!(
            seed_entry_population(&repeated_callbacks, Some(2))
                .map(|population| population.seed_entries_upper),
            Ok(80)
        );
    }

    #[test]
    fn seed_entry_population_refuses_missing_duplicate_and_overflowing_inputs() {
        let one = declaration("fake_alpha", "FakeSchema0", &[1], 2, 6);
        assert_eq!(
            seed_entry_population(slice::from_ref(&one), None),
            Err(Refusal::MissingCondition(Condition::SeedMultiplicity))
        );
        assert_eq!(
            seed_entry_population(&[], Some(2)),
            Err(Refusal::MissingSourceProof)
        );
        assert_eq!(
            seed_entry_population(&[one.clone(), one], Some(2)),
            Err(Refusal::DuplicateInvocation)
        );
        let inconsistent = declaration("fake_beta", "FakeSchema1", &[1], 7, 6);
        assert_eq!(
            seed_entry_population(&[inconsistent], Some(2)),
            Err(Refusal::MissingInvocation)
        );
        let overflow = declaration("fake_overflow", "FakeSchema2", &[u64::MAX, 1], 0, 0);
        assert_eq!(
            seed_entry_population(&[overflow], Some(2)),
            Err(Refusal::Overflow)
        );
    }

    #[test]
    fn seed_entry_work_uses_invocation_population_and_refuses_bad_premises() {
        assert_eq!(seed_entries_per_cache(Some(2)), Ok(2));
        assert_eq!(
            seed_entries_per_cache(None),
            Err(Refusal::MissingCondition(Condition::SeedMultiplicity))
        );
        assert_eq!(
            seed_entries_per_cache(Some(0)),
            Err(Refusal::MissingCondition(Condition::SeedMultiplicity))
        );
        assert_eq!(random_state_seed_entries(10, Some(2)), Ok(20));
        assert_eq!(random_state_seed_entries(10, Some(3)), Ok(30));
        assert_eq!(random_state_seed_entries(0, Some(2)), Ok(0));
        assert_eq!(
            random_state_seed_entries(10, None),
            Err(Refusal::MissingCondition(Condition::SeedMultiplicity))
        );
        assert_eq!(
            random_state_seed_entries(10, Some(0)),
            Err(Refusal::MissingCondition(Condition::SeedMultiplicity))
        );
        assert_eq!(
            random_state_seed_entries(u64::MAX, Some(2)),
            Err(Refusal::Overflow)
        );
    }

    fn ordinary_obligations() -> BTreeSet<Primitive> {
        BTreeSet::from([
            Primitive::CacheConstruction,
            Primitive::StateMapConstruction,
            Primitive::HostnameFormat,
            Primitive::IteratorProtocol,
            Primitive::Cleanup,
        ])
    }

    fn digest(bytes: &[u8]) -> String {
        hex::encode(Sha256::digest(bytes))
    }

    // Existing bounded capture/reader owners, fixture DATA only. The cloned
    // expected compiler and FEATURES constant are not the actual manifest join.
    // No source is silently optional and no private file loader is introduced.
    fn capture() -> ConstructionData {
        let (executable, verbose) = probe_compiler().expect("existing bounded compiler capture");
        let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("workspace crates parent")
            .to_owned();
        let path = workspace.join("crates/auctioneer-provider/src/schema/staging.rs");
        let before = read_regular(&path).expect("existing regular bounded source read");
        let after = read_regular(&path).expect("existing regular bounded source reread");
        assert_eq!(before, after);
        let sources = vec![SourceData {
            unit: SourceUnit::Hostname,
            path,
            sha256: digest(&before),
            before,
            after,
        }];
        ConstructionData {
            premise: premises::tests::packet(),
            binding: premises::tests::binding(),
            compiler: CompilerData {
                executable,
                verbose,
            },
            workspace,
            features: FEATURES.into_iter().map(str::to_owned).collect(),
            sources,
            constructors: Vec::new(),
            hostname: CallbackData {
                site: Site {
                    function: 0,
                    lexical: Vec::new(),
                },
                pattern: HOSTNAME_SOURCE.to_owned(),
                scope: Some(PatternScope::SelectedAnchoredOrEndAnchored),
                branch: Some(CacheBranch::PairedHybrid),
                guarded_creation: Some(true),
                directions: vec![Direction::Forward, Direction::Reverse],
            },
        }
    }

    // Ordinary classifier input, never selected source. No search of either
    // generated cache is present: constructing inactive siblings still seeds.
    fn fixture_recipe() -> Recipe {
        let syntax = syn::parse2(quote! {
            struct FakeEntropyMarker;
            struct FakeEntropyMarkerSearchCache { __inner: __fakeentropymarker_impl::__SearchCache }
            impl FakeEntropyMarker {
                fn is_valid(instance: &serde_json::Value, cache: &mut FakeEntropyMarkerSearchCache) -> bool {
                    { __fakeentropymarker_impl::entry_is_valid(instance, &mut cache.__inner) }
                }
                fn new_search_cache() -> Option<FakeEntropyMarkerSearchCache> {
                    __fakeentropymarker_impl::new_search_cache().map(|inner| FakeEntropyMarkerSearchCache { __inner: inner })
                }
                fn initialize_regexes() -> bool { __fakeentropymarker_impl::initialize_regexes() }
            }
            mod __fakeentropymarker_impl {
                use regex_automata as __ra;
                use std::sync::LazyLock as __Lazy;
                static PATTERN_0_REGEX: __Lazy<Option<__ra::meta::Regex>> = __Lazy::new(|| None);
                static PATTERN_1_REGEX: __Lazy<Option<__ra::meta::Regex>> = __Lazy::new(|| None);
                struct __SearchCache { pattern_0_cache: __ra::meta::Cache, pattern_1_cache: __ra::meta::Cache }
                fn initialize_regexes() -> bool { true }
                fn new_search_cache() -> Option<__SearchCache> {
                    if !initialize_regexes() { return None; }
                    Some(__SearchCache {
                        pattern_0_cache: PATTERN_0_REGEX.as_ref()?.create_cache(),
                        pattern_1_cache: PATTERN_1_REGEX.as_ref()?.create_cache(),
                    })
                }
                fn entry_is_valid(instance: &serde_json::Value, cache: &mut __SearchCache) -> bool {
                    match instance {
                        serde_json::Value::Array(values) => values.iter().all(|value| match value {
                            serde_json::Value::String(text) => crate::schema::staging::formats::hostname(text),
                            _ => false,
                        }),
                        _ => false,
                    }
                }
            }
        }).expect("typed emitter-shaped fixture");
        operations::classify_source_body(&syntax, &[], &[])
            .expect("reuse the ordinary operation classifier")
            .recipe()
            .clone()
    }

    fn fixture() -> (Recipe, ConstructionData, CompilerData, InvocationData) {
        let recipe = fixture_recipe();
        let mut data = capture();
        let mut constructors = Vec::new();
        let mut callbacks = Vec::new();
        for function in recipe.functions.values() {
            model::walk(&function.body, &mut |op| {
                if let Kind::Primitive {
                    lemma: Primitive::CacheConstruction,
                    ..
                } = &op.kind
                {
                    let Origin::Static(program) = &op.value.origin else {
                        panic!("static fixture program");
                    };
                    constructors.push((op.site.clone(), program.clone()));
                }
                if matches!(
                    &op.kind,
                    Kind::Primitive {
                        lemma: Primitive::HostnameFormat,
                        ..
                    }
                ) {
                    callbacks.push(op.site.clone());
                }
                Ok(())
            })
            .expect("shared recipe walk");
        }
        assert_eq!(constructors.len(), 2);
        assert_eq!(callbacks.len(), 1);
        let fields = ["pattern_0_cache", "pattern_1_cache"];
        let patterns = ["^[0-9]+$", r"\.[a-zA-Z]{2,3}$"];
        for (ordinal, ((site, program), (field, pattern))) in constructors
            .into_iter()
            .zip(fields.into_iter().zip(patterns))
            .enumerate()
        {
            data.constructors.push(ConstructorData {
                site,
                program,
                field: field.to_owned(),
                completed_siblings: fields
                    .get(..ordinal)
                    .unwrap()
                    .iter()
                    .map(|name| (*name).to_owned())
                    .collect(),
                pattern: pattern.to_owned(),
                scope: Some(PatternScope::SelectedAnchoredOrEndAnchored),
                branch: Some(CacheBranch::PairedHybrid),
                directions: vec![Direction::Forward, Direction::Reverse],
            });
        }
        data.hostname.site = callbacks.pop().unwrap();
        assert_fixture_bindings(&recipe, &data);
        let expected = data.compiler.clone();
        let invocations = InvocationData {
            constructors: data
                .constructors
                .iter()
                .map(|row| (row.site.clone(), 1))
                .collect(),
            hostname: (data.hostname.site.clone(), 0),
        };
        (recipe, data, expected, invocations)
    }

    fn assert_fixture_bindings(recipe: &Recipe, data: &ConstructionData) {
        let programs = vec![
            "__fakeentropymarker_impl::PATTERN_0_REGEX".to_owned(),
            "__fakeentropymarker_impl::PATTERN_1_REGEX".to_owned(),
        ];
        assert_eq!(recipe.initialization.len(), 1);
        assert_eq!(recipe.initialization.values().next().unwrap(), &programs);
        assert_eq!(
            data.constructors
                .iter()
                .map(|row| row.program.clone())
                .collect::<Vec<_>>(),
            programs
        );
        assert_eq!(
            data.constructors
                .iter()
                .map(|row| row.field.as_str())
                .collect::<Vec<_>>(),
            ["pattern_0_cache", "pattern_1_cache"]
        );
        assert_eq!(
            data.constructors
                .iter()
                .map(|row| row.pattern.as_str())
                .collect::<Vec<_>>(),
            ["^[0-9]+$", r"\.[a-zA-Z]{2,3}$"]
        );
        assert_eq!(data.hostname.pattern, HOSTNAME_SOURCE);
        assert_eq!(
            data.hostname.scope,
            Some(PatternScope::SelectedAnchoredOrEndAnchored)
        );
        assert_eq!(data.hostname.branch, Some(CacheBranch::PairedHybrid));
        assert!(data.compiler.executable.is_absolute());
    }

    fn assert_contract(
        recipe: &Recipe,
        data: &ConstructionData,
        compiler: &CompilerData,
        invocations: &InvocationData,
        expected_counts: [u64; 3],
    ) {
        let [generated_cache_calls, hostname_cache_calls, seed_entries] = expected_counts;
        let expected = SeedContract {
            entry: "std::hash::RandomState::new",
            constructor_sites: data
                .constructors
                .iter()
                .map(|row| row.site.clone())
                .collect(),
            hostname_site: data.hostname.site.clone(),
            programs: vec![
                "__fakeentropymarker_impl::PATTERN_0_REGEX".to_owned(),
                "__fakeentropymarker_impl::PATTERN_1_REGEX".to_owned(),
            ],
            prefixes: vec![[0, 1, 2], [2, 3, 4]],
            generated_cache_calls,
            hostname_cache_calls,
            seed_entries,
            source_requirements: source_requirements(),
            ordinary_obligations: ordinary_obligations(),
            ledger: WorkLedger::default(),
        };
        let view = |contract: SeedContract| {
            (
                contract.entry,
                contract.constructor_sites,
                contract.hostname_site,
                contract.programs,
                contract.prefixes,
                contract.generated_cache_calls,
                contract.hostname_cache_calls,
                contract.seed_entries,
                contract.source_requirements,
                contract.ordinary_obligations,
                contract.ledger,
            )
        };
        assert_eq!(
            source_contract(recipe, data, compiler, invocations).map(view),
            Ok(view(expected))
        );
    }

    fn edit_source(
        data: &mut ConstructionData,
        unit: SourceUnit,
        edit: impl FnOnce(&mut syn::File),
    ) {
        let source = data
            .sources
            .iter_mut()
            .find(|source| source.unit == unit)
            .unwrap();
        let mut syntax = syn::parse_file(from_utf8(&source.before).unwrap()).unwrap();
        let original = syntax.to_token_stream().to_string();
        edit(&mut syntax);
        let changed = syntax.to_token_stream().to_string();
        assert_ne!(changed, original, "actual source fixture must change");
        source.before = changed.into_bytes();
        source.after.clone_from(&source.before);
        source.sha256 = digest(&source.before);
    }

    #[test]
    fn constructor_default_and_std_identity_are_required() {
        let (recipe, data, compiler, invocations) = fixture();
        assert_contract(&recipe, &data, &compiler, &invocations, [2, 0, 4]);
        for attribute in [
            syn::parse_quote!(#![cfg(any())]),
            syn::parse_quote!(#![doc = fake_dynamic_documentation]),
        ] {
            let mut active = data.clone();
            edit_source(&mut active, SourceUnit::Hostname, |syntax| {
                syntax.attrs.push(attribute);
            });
            assert_eq!(
                source_contract(&recipe, &active, &compiler, &invocations),
                Err(Refusal::SourceShape(SourceUnit::Hostname))
            );
        }
        assert_source_records(&recipe, &data, &compiler, &invocations);
        // Constructor/default identity now belongs to the technical premise,
        // not a parsed dependency body. Check both sides, even at zero calls.
        let mut zero = invocations.clone();
        for (_, count) in &mut zero.constructors {
            *count = 0;
        }
        zero.hostname.1 = 0;
        let slots: [for<'a> fn(&'a mut premises::FixtureBinding<'static>) -> &'a mut &'static str;
            2] = [compiler_slot, std_abi_allocator_service_slot];
        for calls in [&invocations, &zero] {
            for slot in slots {
                let mut changed_binding = data.clone();
                assert!(!slot(&mut changed_binding.binding).is_empty());
                *slot(&mut changed_binding.binding) = "changed-technical-identity";
                assert_ne!(changed_binding.binding, data.binding);
                assert_eq!(
                    source_contract(&recipe, &changed_binding, &compiler, calls),
                    Err(Refusal::Premise(premises::Refusal::Identity))
                );
                let mut changed_premise = data.clone();
                assert!(!slot(packet_binding_mut(&mut changed_premise.premise)).is_empty());
                *slot(packet_binding_mut(&mut changed_premise.premise)) =
                    "changed-technical-identity";
                assert_ne!(changed_premise.premise, data.premise);
                assert_eq!(
                    source_contract(&recipe, &changed_premise, &compiler, calls),
                    Err(Refusal::Premise(premises::Refusal::Identity))
                );
            }
        }
        for feature in ["std", "hybrid"] {
            let mut changed_features = data.clone();
            assert!(changed_features.features.remove(feature));
            assert_eq!(
                source_contract(&recipe, &changed_features, &compiler, &invocations),
                Err(Refusal::FeatureMismatch)
            );
        }
        let mut changed_compiler = compiler.clone();
        changed_compiler.verbose.push_str("\nunmatched compiler");
        assert_eq!(
            source_contract(&recipe, &data, &changed_compiler, &invocations),
            Err(Refusal::CompilerMismatch)
        );
    }

    fn assert_source_records(
        recipe: &Recipe,
        data: &ConstructionData,
        compiler: &CompilerData,
        invocations: &InvocationData,
    ) {
        for unit in source_requirements() {
            let record = data
                .sources
                .iter()
                .find(|source| source.unit == unit)
                .unwrap()
                .clone();
            assert_eq!(record.sha256, digest(&record.before));
            let mut missing = data.clone();
            missing.sources.retain(|source| source.unit != unit);
            assert_eq!(
                data.sources
                    .iter()
                    .filter(|source| source.unit == unit)
                    .count(),
                1
            );
            assert_eq!(
                source_contract(recipe, &missing, compiler, invocations),
                Err(Refusal::MissingSource(unit))
            );
            let mut duplicate = data.clone();
            duplicate.sources.push(record.clone());
            assert_eq!(
                source_contract(recipe, &duplicate, compiler, invocations),
                Err(Refusal::DuplicateSource(unit))
            );
            let mut unstable = data.clone();
            unstable
                .sources
                .iter_mut()
                .find(|source| source.unit == unit)
                .unwrap()
                .after
                .push(b' ');
            assert_eq!(
                source_contract(recipe, &unstable, compiler, invocations),
                Err(Refusal::SourceChanged(unit))
            );
            let mut wrong_path = data.clone();
            wrong_path
                .sources
                .iter_mut()
                .find(|source| source.unit == unit)
                .unwrap()
                .path = data.workspace.join("unmatched-source.rs");
            assert_ne!(
                record.path,
                wrong_path
                    .sources
                    .iter()
                    .find(|source| source.unit == unit)
                    .unwrap()
                    .path
            );
            assert_eq!(
                source_contract(recipe, &wrong_path, compiler, invocations),
                Err(Refusal::SourcePath(unit))
            );
        }
    }

    #[test]
    fn ordered_seed_prefixes_include_eager_inactive_siblings() {
        let (recipe, data, compiler, invocations) = fixture();
        assert_contract(&recipe, &data, &compiler, &invocations, [2, 0, 4]);
        assert_eq!(
            data.constructors[0].completed_siblings,
            Vec::<String>::new()
        );
        assert_eq!(
            data.constructors[1].completed_siblings,
            vec!["pattern_0_cache"]
        );
        for direction in [Direction::Forward, Direction::Reverse] {
            let mut missing = data.clone();
            assert!(missing.constructors[0].directions.contains(&direction));
            missing.constructors[0]
                .directions
                .retain(|value| *value != direction);
            assert_eq!(
                source_contract(&recipe, &missing, &compiler, &invocations),
                Err(Refusal::MissingDirection(direction))
            );
        }
        let mut duplicate = data.clone();
        duplicate.constructors[0].directions = vec![Direction::Forward, Direction::Forward];
        assert_eq!(
            source_contract(&recipe, &duplicate, &compiler, &invocations),
            Err(Refusal::DuplicateDirection(Direction::Forward))
        );
        let mut reversed = data.clone();
        reversed.constructors[0].directions.reverse();
        assert_eq!(
            source_contract(&recipe, &reversed, &compiler, &invocations),
            Err(Refusal::DirectionOrder)
        );
        let mut wrong_prefix = data.clone();
        wrong_prefix.constructors[1].completed_siblings.clear();
        assert_eq!(
            source_contract(&recipe, &wrong_prefix, &compiler, &invocations),
            Err(Refusal::Schedule)
        );
        assert_constructor_conditions(&recipe, &data, &compiler, &invocations);
    }

    fn assert_constructor_conditions(
        recipe: &Recipe,
        data: &ConstructionData,
        compiler: &CompilerData,
        invocations: &InvocationData,
    ) {
        let mut missing_scope = data.clone();
        assert_eq!(
            missing_scope.constructors[0].scope.take(),
            Some(PatternScope::SelectedAnchoredOrEndAnchored)
        );
        assert_eq!(
            source_contract(recipe, &missing_scope, compiler, invocations),
            Err(Refusal::MissingCondition(Condition::PatternScope))
        );
        let mut missing_branch = data.clone();
        assert_eq!(
            missing_branch.constructors[0].branch.take(),
            Some(CacheBranch::PairedHybrid)
        );
        assert_eq!(
            source_contract(recipe, &missing_branch, compiler, invocations),
            Err(Refusal::MissingCondition(Condition::CacheBranch))
        );
        let mut unsupported_scope = data.clone();
        unsupported_scope.constructors[0].scope = Some(PatternScope::ReverseInner);
        assert_eq!(
            source_contract(recipe, &unsupported_scope, compiler, invocations),
            Err(Refusal::UnsupportedBranch)
        );
        let mut unsupported_branch = data.clone();
        unsupported_branch.constructors[0].branch = Some(CacheBranch::ReverseInner);
        assert_eq!(
            source_contract(recipe, &unsupported_branch, compiler, invocations),
            Err(Refusal::UnsupportedBranch)
        );
    }

    fn change_hostname_guard(syntax: &mut syn::File) {
        let formats = syntax
            .items
            .iter_mut()
            .find_map(|item| {
                if let syn::Item::Mod(module) = item
                    && module.ident == "formats"
                {
                    module.content.as_mut()
                } else {
                    None
                }
            })
            .unwrap();
        let hostname = formats
            .1
            .iter_mut()
            .find_map(|item| {
                if let syn::Item::Fn(function) = item
                    && function.sig.ident == "hostname"
                {
                    Some(function)
                } else {
                    None
                }
            })
            .unwrap();
        let expected: syn::Block = syn::parse_quote!({
            value.len() < 256
                && HOSTNAME_PATTERN.as_ref().is_some_and(|pattern| {
                    let mut cache = pattern.create_cache();
                    pattern
                        .search_half_with(&mut cache, &Input::new(value).earliest(true))
                        .is_some()
                })
        });
        assert_eq!(
            hostname.block.to_token_stream().to_string(),
            expected.to_token_stream().to_string()
        );
        let mut changed = expected;
        let syn::Stmt::Expr(syn::Expr::Binary(and), _) = &mut changed.stmts[0] else {
            panic!("hostname short-circuit guard");
        };
        let syn::Expr::Binary(guard) = and.left.as_mut() else {
            panic!("hostname length comparison");
        };
        *guard.right = syn::parse_quote!(257);
        *hostname.block = changed;
    }

    #[test]
    fn hostname_seed_work_accumulates_and_overflow_refuses() {
        let (recipe, data, compiler, mut invocations) = fixture();
        invocations.hostname.1 = 3;
        assert_contract(&recipe, &data, &compiler, &invocations, [2, 3, 10]);
        let mut changed_hostname = data.clone();
        edit_source(
            &mut changed_hostname,
            SourceUnit::Hostname,
            change_hostname_guard,
        );
        assert_eq!(
            source_contract(&recipe, &changed_hostname, &compiler, &invocations),
            Err(Refusal::SourceShape(SourceUnit::Hostname))
        );
        let mut one_hostname = invocations.clone();
        one_hostname.hostname.1 = 1;
        assert_contract(&recipe, &data, &compiler, &one_hostname, [2, 1, 6]);
        let mut repeated_factory = invocations.clone();
        for (_, count) in &mut repeated_factory.constructors {
            *count = 2;
        }
        assert_contract(&recipe, &data, &compiler, &repeated_factory, [4, 3, 14]);
        let mut missing_guard = data.clone();
        assert_eq!(missing_guard.hostname.guarded_creation.take(), Some(true));
        assert_eq!(
            source_contract(&recipe, &missing_guard, &compiler, &invocations),
            Err(Refusal::MissingCondition(Condition::HostnameGuard))
        );
        let mut missing_direction = data.clone();
        assert_eq!(
            missing_direction.hostname.directions.pop(),
            Some(Direction::Reverse)
        );
        assert_eq!(
            source_contract(&recipe, &missing_direction, &compiler, &invocations),
            Err(Refusal::MissingDirection(Direction::Reverse))
        );
        let mut missing_site = invocations.clone();
        assert!(missing_site.constructors.pop().is_some());
        assert_eq!(
            source_contract(&recipe, &data, &compiler, &missing_site),
            Err(Refusal::MissingInvocation)
        );
        let mut zero = invocations.clone();
        for (_, count) in &mut zero.constructors {
            *count = 0;
        }
        zero.hostname.1 = 0;
        assert_contract(&recipe, &data, &compiler, &zero, [0, 0, 0]);
        let mut zero_missing_source = data.clone();
        zero_missing_source
            .sources
            .retain(|source| source.unit != SourceUnit::Hostname);
        assert_eq!(
            source_contract(&recipe, &zero_missing_source, &compiler, &zero),
            Err(Refusal::MissingSource(SourceUnit::Hostname))
        );
        let mut constructor_overflow = zero.clone();
        constructor_overflow.constructors[0].1 = u64::MAX;
        assert_eq!(
            source_contract(&recipe, &data, &compiler, &constructor_overflow),
            Err(Refusal::Overflow)
        );
        let mut hostname_overflow = zero.clone();
        hostname_overflow.hostname.1 = u64::MAX;
        assert_eq!(
            source_contract(&recipe, &data, &compiler, &hostname_overflow),
            Err(Refusal::Overflow)
        );
        let mut sum_overflow = zero;
        sum_overflow.constructors[0].1 = u64::MAX.checked_div(2).unwrap();
        sum_overflow.hostname.1 = 1;
        assert_eq!(
            source_contract(&recipe, &data, &compiler, &sum_overflow),
            Err(Refusal::Overflow)
        );
    }
}

// Conditional DATA only. Actual use must join this technical premise to the
// same captured Recipe, certificates, graph and own-source window. Neither the
// synthetic binding nor these counts establish CommonSourceComplete.
fn source_contract(
    recipe: &Recipe,
    data: &ConstructionData,
    expected_compiler: &CompilerData,
    invocations: &InvocationData,
) -> Result<SeedContract, Refusal> {
    premises::validate_fixture(&data.premise, &data.binding).map_err(Refusal::Premise)?;
    let hostname_caches = source::check(data, expected_compiler)?;
    // The per-cache coefficient comes from the same validated premise packet;
    // invocation multiplicity remains Work-owned, including repeated callbacks.
    let per_cache = seed_entries_per_cache(data.premise.seed_entries_per_cache())?;
    for row in &data.constructors {
        conditions(row.scope, row.branch)?;
        directions(&row.directions)?;
        if row.pattern.is_empty() {
            return Err(Refusal::MissingCondition(Condition::PatternScope));
        }
    }
    conditions(data.hostname.scope, data.hostname.branch)?;
    match data.hostname.guarded_creation {
        Some(true) => {}
        Some(false) => return Err(Refusal::UnsupportedBranch),
        None => return Err(Refusal::MissingCondition(Condition::HostnameGuard)),
    }
    directions(&data.hostname.directions)?;
    let schedule = owner_schedule(recipe)?;
    check_schedule(&schedule, data)?;
    let prefixes = prefixes(&schedule, per_cache)?;
    let (generated_cache_calls, hostname_cache_calls) = invocation_counts(data, invocations)?;
    let hostname_cache_constructions = hostname_cache_calls
        .checked_mul(hostname_caches)
        .ok_or(Refusal::Overflow)?;
    let cache_constructions = generated_cache_calls
        .checked_add(hostname_cache_constructions)
        .ok_or(Refusal::Overflow)?;
    let seed_entries =
        random_state_seed_entries(cache_constructions, data.premise.seed_entries_per_cache())?;
    Ok(SeedContract {
        entry: "std::hash::RandomState::new",
        constructor_sites: data
            .constructors
            .iter()
            .map(|row| row.site.clone())
            .collect(),
        hostname_site: data.hostname.site.clone(),
        programs: schedule
            .initializers()
            .map(|(_, program, _, _)| program.to_owned())
            .collect(),
        prefixes,
        generated_cache_calls,
        hostname_cache_calls,
        seed_entries,
        source_requirements: source::requirements(),
        ordinary_obligations: BTreeSet::from([
            Primitive::CacheConstruction,
            Primitive::StateMapConstruction,
            Primitive::HostnameFormat,
            Primitive::IteratorProtocol,
            Primitive::Cleanup,
        ]),
        ledger: WorkLedger::default(),
    })
}

fn seed_entries_per_cache(value: Option<u64>) -> Result<u64, Refusal> {
    value
        .filter(|count| *count > 0)
        .ok_or(Refusal::MissingCondition(Condition::SeedMultiplicity))
}

fn random_state_seed_entries(
    cache_constructions: u64,
    per_cache: Option<u64>,
) -> Result<u64, Refusal> {
    cache_constructions
        .checked_mul(seed_entries_per_cache(per_cache)?)
        .ok_or(Refusal::Overflow)
}

fn conditions(scope: Option<PatternScope>, branch: Option<CacheBranch>) -> Result<(), Refusal> {
    match scope {
        Some(PatternScope::SelectedAnchoredOrEndAnchored) => {}
        Some(PatternScope::ReverseInner) => return Err(Refusal::UnsupportedBranch),
        None => return Err(Refusal::MissingCondition(Condition::PatternScope)),
    }
    match branch {
        Some(CacheBranch::PairedHybrid) => Ok(()),
        Some(CacheBranch::ReverseInner) => Err(Refusal::UnsupportedBranch),
        None => Err(Refusal::MissingCondition(Condition::CacheBranch)),
    }
}

fn directions(found: &[Direction]) -> Result<(), Refusal> {
    for direction in [Direction::Forward, Direction::Reverse] {
        if found.iter().filter(|value| **value == direction).count() > 1 {
            return Err(Refusal::DuplicateDirection(direction));
        }
    }
    for direction in [Direction::Forward, Direction::Reverse] {
        if !found.contains(&direction) {
            return Err(Refusal::MissingDirection(direction));
        }
    }
    if found != [Direction::Forward, Direction::Reverse] {
        return Err(Refusal::DirectionOrder);
    }
    Ok(())
}

fn owner_schedule(recipe: &Recipe) -> Result<OwnerSchedule, Refusal> {
    use crate::schema_validation::operations::model::Ty;
    let mut factories = recipe
        .roots
        .iter()
        .filter_map(|id| recipe.functions.get(id))
        .filter(|function| function.identity.ends_with("::new_search_cache"));
    let factory = factories.next().ok_or(Refusal::MissingSourceProof)?;
    if factories.next().is_some() {
        return Err(Refusal::Schedule);
    }
    let (marker, _) = factory
        .identity
        .rsplit_once("::")
        .ok_or(Refusal::Schedule)?;
    let Ty::Option(result) = &factory.result else {
        return Err(Refusal::Schedule);
    };
    let Ty::Cache(wrapper) = result.as_ref() else {
        return Err(Refusal::Schedule);
    };
    // Synthetic selectors are DATA, never a descriptor receipt. The shared
    // owner must still recognize the complete factory/validation/cache links.
    let graph = serde_json::json!({
        "auxiliary": {
            "dispatch_edges": [
                {"from": "validate_native", "to": marker, "role": "validation-call-cache-factory"},
                {"from": "validate_native", "to": marker, "role": "is-valid-with-call-cache"}
            ],
            "roots": [{"kind": "inline-retention-row", "details": {
                "owner": marker, "marker": marker, "cache": wrapper
            }}]
        }
    });
    owner_schedule_data(recipe, &graph, marker, marker).map_err(|_error| Refusal::Schedule)
}

fn check_schedule(schedule: &OwnerSchedule, data: &ConstructionData) -> Result<(), Refusal> {
    let rows: Vec<_> = schedule.initializers().collect();
    if rows.len() != data.constructors.len() {
        return Err(Refusal::Schedule);
    }
    for ((field, program, site, completed), row) in rows.into_iter().zip(&data.constructors) {
        if field != row.field
            || program != row.program
            || site != &row.site
            || completed != row.completed_siblings
        {
            return Err(Refusal::Schedule);
        }
    }
    let callbacks: Vec<_> = schedule
        .callbacks()
        .filter(|(_, helper, _)| *helper == Primitive::HostnameFormat)
        .collect();
    let [(site, _, _)] = callbacks.as_slice() else {
        return Err(Refusal::Schedule);
    };
    if *site != &data.hostname.site {
        return Err(Refusal::Schedule);
    }
    Ok(())
}

fn prefixes(schedule: &OwnerSchedule, per_cache: u64) -> Result<Vec<[u64; 3]>, Refusal> {
    let mut completed = 0_u64;
    let mut result = Vec::new();
    for _ in schedule.initializers() {
        let partial = completed.checked_add(1).ok_or(Refusal::Overflow)?;
        let complete = completed.checked_add(per_cache).ok_or(Refusal::Overflow)?;
        result.push([completed, partial, complete]);
        completed = complete;
    }
    Ok(result)
}

fn invocation_counts(
    data: &ConstructionData,
    calls: &InvocationData,
) -> Result<(u64, u64), Refusal> {
    if calls.constructors.len() != data.constructors.len() || calls.hostname.0 != data.hostname.site
    {
        return Err(Refusal::MissingInvocation);
    }
    let mut generated = 0_u64;
    for row in &data.constructors {
        let mut matching = calls
            .constructors
            .iter()
            .filter(|(site, _)| *site == row.site);
        let (_, count) = matching.next().ok_or(Refusal::MissingInvocation)?;
        if matching.next().is_some() {
            return Err(Refusal::MissingInvocation);
        }
        generated = generated.checked_add(*count).ok_or(Refusal::Overflow)?;
    }
    Ok((generated, calls.hostname.1))
}

// This consumes already-joined bytes, not a ConstructionData label, path or
// new reader. The enclosing source owner still authenticates and closes them.
pub(super) fn hostname_history(bytes: &[u8], pattern: &str) -> Result<(u64, u64), ()> {
    source::borrowed_hostname(bytes, pattern).map_err(|_error| ())
}

mod source {
    use super::{CompilerData, ConstructionData, Refusal, SourceUnit};
    use crate::schema_build::schema_regex_vendor::FEATURES;
    use crate::schema_validation::handoff::SourceInputs;
    use crate::schema_validation::operations::source_syntax::{
        literal_doc, literal_root_doc, parse_file, tokens as spelling,
    };
    use proc_macro2::TokenStream;
    use quote::quote;
    use std::collections::{BTreeMap, BTreeSet};
    use syn::visit_mut::{self, VisitMut};

    struct Sources(BTreeMap<SourceUnit, syn::File>);

    pub(super) fn requirements() -> BTreeSet<SourceUnit> {
        BTreeSet::from([SourceUnit::Hostname])
    }

    fn capture(data: &ConstructionData, expected: &CompilerData) -> Result<Sources, Refusal> {
        if data.compiler != *expected
            || !data.workspace.is_absolute()
            || !expected.executable.is_absolute()
            || expected
                .executable
                .file_name()
                .is_none_or(|name| name != "rustc")
        {
            return Err(Refusal::CompilerMismatch);
        }
        // Expected compiler/features must come from the same selected manifest
        // at actual use. Fixture equality is not that authentic binding.
        let features: BTreeSet<String> = FEATURES.into_iter().map(str::to_owned).collect();
        if data.features != features {
            return Err(Refusal::FeatureMismatch);
        }
        let mut files = BTreeMap::new();
        for unit in requirements() {
            let path = data
                .workspace
                .join("crates/auctioneer-provider/src/schema/staging.rs");
            let (_, bytes, _) = SourceInputs::checked_record_data(
                data.sources.iter().map(|record| {
                    (
                        record.unit,
                        (
                            record.path.as_path(),
                            record.before.as_slice(),
                            record.after.as_slice(),
                            record.sha256.as_str(),
                        ),
                    )
                }),
                &unit,
                Some(path.as_path()),
                (
                    Refusal::MissingSource(unit),
                    Refusal::DuplicateSource(unit),
                    Refusal::SourcePath(unit),
                    Refusal::SourceChanged(unit),
                ),
            )?;
            let file = parse(bytes)?;
            files.insert(unit, file);
        }
        Ok(Sources(files))
    }

    fn parse(bytes: &[u8]) -> Result<syn::File, Refusal> {
        let unit = SourceUnit::Hostname;
        let file = parse_file(bytes).map_err(|()| Refusal::SourceShape(unit))?;
        if file.shebang.is_some()
            || file.frontmatter.is_some()
            || file
                .attrs
                .iter()
                .any(|attribute| !literal_root_doc(attribute))
        {
            return Err(Refusal::SourceShape(unit));
        }
        Ok(file)
    }

    pub(super) fn borrowed_hostname(bytes: &[u8], pattern: &str) -> Result<(u64, u64), Refusal> {
        let sources = Sources(BTreeMap::from([(SourceUnit::Hostname, parse(bytes)?)]));
        let history = hostname(&sources, pattern)?;
        Ok((history.input_bytes, history.searches))
    }

    impl Sources {
        fn items(&self, unit: SourceUnit) -> Result<&[syn::Item], Refusal> {
            self.0
                .get(&unit)
                .map(|file| file.items.as_slice())
                .ok_or(Refusal::MissingSource(unit))
        }

        fn exact(&self, unit: SourceUnit, wanted: &TokenStream) -> Result<(), Refusal> {
            if self
                .items(unit)?
                .iter()
                .filter(|item| {
                    let mut actual: syn::Item = (**item).clone();
                    match &mut actual {
                        syn::Item::Type(value) => {
                            value.attrs.retain(|attribute| !literal_doc(attribute));
                        }
                        syn::Item::Use(value) => {
                            value.attrs.retain(|attribute| !literal_doc(attribute));
                        }
                        syn::Item::Static(value) => {
                            value.attrs.retain(|attribute| !literal_doc(attribute));
                        }
                        syn::Item::Const(value) => {
                            value.attrs.retain(|attribute| !literal_doc(attribute));
                        }
                        syn::Item::Mod(value) => {
                            value.attrs.retain(|attribute| !literal_doc(attribute));
                        }
                        syn::Item::Enum(_)
                        | syn::Item::ExternCrate(_)
                        | syn::Item::Fn(_)
                        | syn::Item::ForeignMod(_)
                        | syn::Item::Impl(_)
                        | syn::Item::Macro(_)
                        | syn::Item::Struct(_)
                        | syn::Item::Trait(_)
                        | syn::Item::TraitAlias(_)
                        | syn::Item::Union(_)
                        | syn::Item::Verbatim(_)
                        | _ => return false,
                    }
                    spelling(&actual) == spelling(wanted)
                })
                .count()
                != 1
            {
                return Err(Refusal::SourceShape(unit));
            }
            Ok(())
        }

        fn binding(
            &self,
            unit: SourceUnit,
            local: &str,
            wanted: &TokenStream,
            attrs: &TokenStream,
        ) -> Result<(), Refusal> {
            let mut found = Vec::new();
            for item in self.items(unit)? {
                let syn::Item::Use(import) = item else {
                    continue;
                };
                let mut leaves = Vec::new();
                import_leaves(&import.tree, Vec::new(), &mut leaves);
                for (name, path) in leaves {
                    if name != local {
                        continue;
                    }
                    let actual_attrs = &import.attrs;
                    if spelling(&quote!(#(#actual_attrs)*)) != spelling(attrs)
                        || import.leading_colon.is_some()
                        || !matches!(import.vis, syn::Visibility::Inherited)
                    {
                        return Err(Refusal::SourceShape(unit));
                    }
                    found.push(path);
                }
            }
            if found != [spelling(wanted)] {
                return Err(Refusal::SourceShape(unit));
            }
            Ok(())
        }
    }

    fn import_leaves(
        tree: &syn::UseTree,
        mut prefix: Vec<syn::Ident>,
        out: &mut Vec<(String, String)>,
    ) {
        match tree {
            syn::UseTree::Path(path) => {
                prefix.push(path.ident.clone());
                import_leaves(&path.tree, prefix, out);
            }
            syn::UseTree::Group(group) => {
                for item in &group.items {
                    import_leaves(item, prefix.clone(), out);
                }
            }
            syn::UseTree::Name(name) => {
                if name.ident != "self" {
                    prefix.push(name.ident.clone());
                }
                if let Some(local) = prefix.last() {
                    out.push((local.to_string(), spelling(&quote!(#(#prefix)::*))));
                }
            }
            syn::UseTree::Rename(name) => {
                if name.ident != "self" {
                    prefix.push(name.ident.clone());
                }
                out.push((name.rename.to_string(), spelling(&quote!(#(#prefix)::*))));
            }
            syn::UseTree::Glob(_) => {}
        }
    }

    pub(super) fn check(data: &ConstructionData, expected: &CompilerData) -> Result<u64, Refusal> {
        let sources = capture(data, expected)?;
        hostname(&sources, &data.hostname.pattern).map(|history| history.caches)
    }

    struct HostnameHistory {
        input_bytes: u64,
        searches: u64,
        caches: u64,
    }

    fn hostname(sources: &Sources, pattern: &str) -> Result<HostnameHistory, Refusal> {
        let unit = SourceUnit::Hostname;
        let mut modules = sources.items(unit)?.iter().filter_map(|item| match item {
            syn::Item::Mod(module) if module.ident == "formats" => Some(module),
            syn::Item::Const(_)
            | syn::Item::Enum(_)
            | syn::Item::ExternCrate(_)
            | syn::Item::Fn(_)
            | syn::Item::ForeignMod(_)
            | syn::Item::Impl(_)
            | syn::Item::Macro(_)
            | syn::Item::Mod(_)
            | syn::Item::Static(_)
            | syn::Item::Struct(_)
            | syn::Item::Trait(_)
            | syn::Item::TraitAlias(_)
            | syn::Item::Type(_)
            | syn::Item::Union(_)
            | syn::Item::Use(_)
            | syn::Item::Verbatim(_)
            | _ => None,
        });
        let module = modules.next().ok_or(Refusal::SourceShape(unit))?;
        if modules.next().is_some() {
            return Err(Refusal::SourceShape(unit));
        }
        let attrs = &module.attrs;
        if spelling(&quote!(#(#attrs)*))
            != spelling(
                &quote!(#[cfg(any(not(target_arch = "wasm32"), feature = "schema-artifact-staging"))]),
            )
            || !matches!(module.vis, syn::Visibility::Inherited)
        {
            return Err(Refusal::SourceShape(unit));
        }
        let (_, items) = module.content.as_ref().ok_or(Refusal::SourceShape(unit))?;
        let nested = Sources(BTreeMap::from([(
            unit,
            syn::File {
                shebang: None,
                frontmatter: None,
                attrs: Vec::new(),
                items: items.clone(),
            },
        )]));
        nested.binding(
            unit,
            "Regex",
            &quote!(regex_automata::meta::Regex),
            &quote!(),
        )?;
        nested.binding(unit, "Input", &quote!(regex_automata::Input), &quote!())?;
        nested.binding(
            unit,
            "MatchKind",
            &quote!(regex_automata::MatchKind),
            &quote!(),
        )?;
        nested.binding(
            unit,
            "syntax",
            &quote!(regex_automata::util::syntax),
            &quote!(),
        )?;
        nested.binding(unit, "LazyLock", &quote!(std::sync::LazyLock), &quote!())?;
        hostname_pattern(&nested, items, pattern)?;
        hostname_function(items)
    }

    fn hostname_pattern(
        nested: &Sources,
        items: &[syn::Item],
        pattern: &str,
    ) -> Result<(), Refusal> {
        let unit = SourceUnit::Hostname;
        let mut literals = items.iter().filter_map(|item| match item {
            syn::Item::Const(value) if value.ident == "HOSTNAME_SOURCE" => Some(value),
            syn::Item::Const(_)
            | syn::Item::Enum(_)
            | syn::Item::ExternCrate(_)
            | syn::Item::Fn(_)
            | syn::Item::ForeignMod(_)
            | syn::Item::Impl(_)
            | syn::Item::Macro(_)
            | syn::Item::Mod(_)
            | syn::Item::Static(_)
            | syn::Item::Struct(_)
            | syn::Item::Trait(_)
            | syn::Item::TraitAlias(_)
            | syn::Item::Type(_)
            | syn::Item::Union(_)
            | syn::Item::Use(_)
            | syn::Item::Verbatim(_)
            | _ => None,
        });
        let literal = literals.next().ok_or(Refusal::SourceShape(unit))?;
        if literals.next().is_some()
            || !literal.attrs.is_empty()
            || !matches!(literal.vis, syn::Visibility::Inherited)
            || spelling(&literal.ty) != spelling(&quote!(&str))
        {
            return Err(Refusal::SourceShape(unit));
        }
        let syn::Expr::Lit(expression) = literal.expr.as_ref() else {
            return Err(Refusal::SourceShape(unit));
        };
        let syn::Lit::Str(value) = &expression.lit else {
            return Err(Refusal::SourceShape(unit));
        };
        if value.value() != pattern || !expression.attrs.is_empty() {
            return Err(Refusal::SourceShape(unit));
        }
        let expected: syn::ItemStatic = syn::parse2(quote!(
            static HOSTNAME_PATTERN: LazyLock<Option<Regex>> = LazyLock::new(|| {
                Regex::builder()
                    .configure(
                        Regex::config()
                            .match_kind(MatchKind::LeftmostFirst)
                            .utf8_empty(true)
                            .nfa_size_limit(Some(0x0001_0000))
                            .hybrid_cache_capacity(0x0001_0000)
                            .pool_capacity(1),
                    )
                    .syntax(syntax::Config::default().utf8(true))
                    .build(HOSTNAME_SOURCE)
                    .ok()
            });
        ))
        .map_err(|_error| Refusal::SourceShape(unit))?;
        nested.exact(unit, &quote!(#expected))
    }

    fn hostname_input_limit(expression: &syn::Expr) -> Option<u64> {
        let syn::Expr::Lit(literal) = expression else {
            return None;
        };
        let syn::Lit::Int(limit) = &literal.lit else {
            return None;
        };
        let value = limit.base10_parse::<u64>().ok()?;
        value.checked_sub(1)
    }

    fn hostname_function(items: &[syn::Item]) -> Result<HostnameHistory, Refusal> {
        struct Caches {
            count: Option<u64>,
            searches: Option<u64>,
            input_bytes: Option<u64>,
        }
        impl VisitMut for Caches {
            fn visit_expr_method_call_mut(&mut self, i: &mut syn::ExprMethodCall) {
                if i.method == "create_cache" {
                    self.count = self.count.and_then(|count| count.checked_add(1));
                }
                if i.method == "search_half_with" {
                    self.searches = self.searches.and_then(|count| count.checked_add(1));
                }
                visit_mut::visit_expr_method_call_mut(self, i);
            }

            fn visit_expr_binary_mut(&mut self, i: &mut syn::ExprBinary) {
                if spelling(&i.left) == spelling(&quote!(value.len())) {
                    self.input_bytes = hostname_input_limit(&i.right);
                }
                visit_mut::visit_expr_binary_mut(self, i);
            }
        }
        let unit = SourceUnit::Hostname;
        let expected: syn::ItemFn = syn::parse2(quote!(
            pub(super) fn hostname(value: &str) -> bool {
                value.len() < 256
                    && HOSTNAME_PATTERN.as_ref().is_some_and(|pattern| {
                        let mut cache = pattern.create_cache();
                        pattern
                            .search_half_with(&mut cache, &Input::new(value).earliest(true))
                            .is_some()
                    })
            }
        ))
        .map_err(|_error| Refusal::SourceShape(unit))?;
        let mut functions = items.iter().filter_map(|item| match item {
            syn::Item::Fn(function) if function.sig.ident == "hostname" => Some(function),
            syn::Item::Const(_)
            | syn::Item::Enum(_)
            | syn::Item::ExternCrate(_)
            | syn::Item::Fn(_)
            | syn::Item::ForeignMod(_)
            | syn::Item::Impl(_)
            | syn::Item::Macro(_)
            | syn::Item::Mod(_)
            | syn::Item::Static(_)
            | syn::Item::Struct(_)
            | syn::Item::Trait(_)
            | syn::Item::TraitAlias(_)
            | syn::Item::Type(_)
            | syn::Item::Union(_)
            | syn::Item::Use(_)
            | syn::Item::Verbatim(_)
            | _ => None,
        });
        let mut function = functions
            .next()
            .cloned()
            .ok_or(Refusal::SourceShape(unit))?;
        if functions.next().is_some() {
            return Err(Refusal::SourceShape(unit));
        }
        function.attrs.retain(|attribute| !literal_doc(attribute));
        if spelling(&function) != spelling(&expected) {
            return Err(Refusal::SourceShape(unit));
        }
        let mut caches = Caches {
            count: Some(0),
            searches: Some(0),
            input_bytes: None,
        };
        caches.visit_item_fn_mut(&mut function);
        Ok(HostnameHistory {
            input_bytes: caches.input_bytes.ok_or(Refusal::SourceShape(unit))?,
            searches: caches.searches.ok_or(Refusal::Overflow)?,
            caches: caches.count.ok_or(Refusal::Overflow)?,
        })
    }
}
