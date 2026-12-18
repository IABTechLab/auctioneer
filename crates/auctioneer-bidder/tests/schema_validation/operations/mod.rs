//! Finite source recognizer for generated validator bodies, not a common-source work certificate.
//!
//! Fixtures use the selected emitter's call shapes. Supplied ASTs, identities
//! and digests grant no source authority; the parent must join pristine bodies.
//! Primitive lemmas remain obligations, not zero-cost calls or fixture proofs.
//!
//! The ledger counts executed source events, never file/AST size, unique states,
//! elapsed time, machine instructions or native admission tokens:
//! - `source_visits`: a supported executable source-node/entry event, repeated
//!   whenever control reaches it, including primitive-library loop bodies.
//! - `control_visits`: an evaluated branch/guard, short-circuit or loop decision.
//! - `iterator_visits`: an iterator advancement, including a terminating `None`.
//! - `map_visits`: a bucket/probe or tree-node examination, not expected O(1).
//! - `property_visits`: an object-member/rule examination; key bytes are separate.
//! - `scalar_comparisons`: a scalar type, equality, order or predicate test.
//! - `scanned_bytes`: an inspected byte, including keys, strings and encoded states.
//! - `copied_bytes`: an initialized, formatted or copied byte outside relocation.
//! - `equality_visits`: a structural JSON node-pair comparison.
//! - `uniqueness_visits`: an item/pair examination by uniqueness machinery.
//! - `construction_visits`: an owner/element initialization or allocation request.
//! - `relocated_bytes`: a byte moved specifically for capacity growth.
//! - `cleanup_visits`: an owned element, bucket or reference release, including
//!   a deallocation request, on normal, partial-construction and failure paths.
//! - `search_transitions`: a search state/edge/transition processing event,
//!   including speculative lookups, misses and epsilon-closure processing.
//!
//! Different fields are not summed into a score. Immutable program construction
//! stays with C/I. Explicit service bodies have their own matched requirements;
//! their local call/setup/cleanup events remain here. Counting an allocation
//! request is not a claim about allocator CPU/latency or physical memory. Every
//! opaque primitive still needs its own supported source lemma; naming a call,
//! hashing its body or observing a sample cannot turn an unknown count into zero.
//! Compiler-inserted checks inside a matched intrinsic indexing entry belong
//! to its source-visit classification, not separate source predicate/control
//! events. Explicit Rust predicates still count normally. This grouping does
//! not assign zero CPU cost or establish an instruction/latency bound.

use serde::Serialize;
use sha2::{Digest as _, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::slice;

mod lower;
pub(super) mod model;
pub(super) mod premises;
mod resolve;
pub(super) mod source_syntax;

// One service body covers warm/cold TLS, process state and platform seeding.
// HashMap setup, ownership, hashing, probing, growth and drop remain common-source obligations.
const ENTROPY_ENTRY: &str = "std::hash::RandomState::new";

// Distinct source units, never an additive total, CPU units or native tokens.
// None denotes an unproved count; Some(0) needs a source-proven absence.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(in crate::schema_validation) struct WorkLedger {
    source_visits: Option<u64>,
    control_visits: Option<u64>,
    iterator_visits: Option<u64>,
    map_visits: Option<u64>,
    property_visits: Option<u64>,
    scalar_comparisons: Option<u64>,
    scanned_bytes: Option<u64>,
    copied_bytes: Option<u64>,
    equality_visits: Option<u64>,
    uniqueness_visits: Option<u64>,
    construction_visits: Option<u64>,
    relocated_bytes: Option<u64>,
    cleanup_visits: Option<u64>,
    search_transitions: Option<u64>,
}

impl WorkLedger {
    // Executable own-source events; the stage's source owner proves counts.
    // Opaque-helper work is separate.
    pub(in crate::schema_validation) fn own_source(
        source_visits: u64,
        control_visits: u64,
        scalar_comparisons: u64,
    ) -> Self {
        Self {
            source_visits: Some(source_visits),
            control_visits: Some(control_visits),
            scalar_comparisons: Some(scalar_comparisons),
            ..Self::default()
        }
    }

    // Read the actual partial ledger without reconstructing its event counts.
    pub(in crate::schema_validation) const fn components(&self) -> [Option<u64>; 14] {
        [
            self.source_visits,
            self.control_visits,
            self.iterator_visits,
            self.map_visits,
            self.property_visits,
            self.scalar_comparisons,
            self.scanned_bytes,
            self.copied_bytes,
            self.equality_visits,
            self.uniqueness_visits,
            self.construction_visits,
            self.relocated_bytes,
            self.cleanup_visits,
            self.search_transitions,
        ]
    }

    // P1 regex transitions and I1 iterator effects are disjoint source owners.
    // Keep all other unknown ledger units unknown.
    pub(in crate::schema_validation) fn with_disjoint_search_transitions(
        mut self,
        transitions: u64,
    ) -> Option<Self> {
        if self.search_transitions.is_some() {
            return None;
        }
        self.search_transitions = Some(transitions);
        Some(self)
    }

    // I1 tree-navigation events and J1 contains_key events have distinct
    // source boundaries. J1 owns only map visits and logical byte scans.
    pub(in crate::schema_validation) fn with_disjoint_lookup_work(
        mut self,
        lookup: &Self,
    ) -> Option<Self> {
        if lookup
            .components()
            .iter()
            .enumerate()
            .any(|(index, value)| !matches!(index, 3 | 6) && value.is_some())
        {
            return None;
        }
        self.map_visits = Some(self.map_visits?.checked_add(lookup.map_visits?)?);
        self.scanned_bytes = Some(self.scanned_bytes?.checked_add(lookup.scanned_bytes?)?);
        Some(self)
    }

    // Only the seven reviewed whole-helper units belong to this join.
    // Iterator, lookup, search and still-unknown owners remain unchanged.
    pub(in crate::schema_validation) fn with_disjoint_helper_work(
        mut self,
        helper: &Self,
    ) -> Option<Self> {
        let [
            Some(source),
            Some(control),
            None,
            None,
            None,
            Some(scalar),
            Some(scanned),
            Some(copied),
            None,
            None,
            Some(constructed),
            None,
            Some(cleaned),
            None,
        ] = helper.components()
        else {
            return None;
        };
        self.source_visits = Some(self.source_visits?.checked_add(source)?);
        self.control_visits = Some(self.control_visits?.checked_add(control)?);
        self.scalar_comparisons = Some(self.scalar_comparisons?.checked_add(scalar)?);
        self.scanned_bytes = Some(self.scanned_bytes?.checked_add(scanned)?);
        self.copied_bytes = Some(self.copied_bytes?.checked_add(copied)?);
        self.construction_visits = Some(self.construction_visits?.checked_add(constructed)?);
        self.cleanup_visits = Some(self.cleanup_visits?.checked_add(cleaned)?);
        Some(self)
    }

    // Source syntax and opaque helper bodies are disjoint event owners.
    pub(in crate::schema_validation) fn with_disjoint_own_source_work(
        mut self,
        own: &Self,
    ) -> Option<Self> {
        let [
            Some(source),
            Some(control),
            None,
            None,
            None,
            Some(scalar),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ] = own.components()
        else {
            return None;
        };
        self.source_visits = Some(self.source_visits?.checked_add(source)?);
        self.control_visits = Some(self.control_visits?.checked_add(control)?);
        self.scalar_comparisons = Some(self.scalar_comparisons?.checked_add(scalar)?);
        Some(self)
    }

    // Whole-engine rows include P1 once. Accumulate all program owners before
    // joining so a prior search/relocation subtotal cannot be charged twice.
    pub(in crate::schema_validation) fn with_disjoint_engine_work<'a>(
        mut self,
        programs: impl IntoIterator<Item = &'a Self>,
    ) -> Option<Self> {
        if self.relocated_bytes.is_some() || self.search_transitions.is_some() {
            return None;
        }
        let mut totals = [0_u64; 6];
        let mut seen = false;
        for program in programs {
            let [
                None,
                None,
                None,
                Some(map),
                None,
                None,
                Some(scanned),
                None,
                None,
                None,
                Some(constructed),
                Some(relocated),
                Some(cleaned),
                Some(search),
            ] = program.components()
            else {
                return None;
            };
            seen = true;
            for (total, value) in
                totals
                    .iter_mut()
                    .zip([map, scanned, constructed, relocated, cleaned, search])
            {
                *total = total.checked_add(value)?;
            }
        }
        if !seen {
            return None;
        }
        let [map, scanned, constructed, relocated, cleaned, search] = totals;
        self.map_visits = Some(self.map_visits?.checked_add(map)?);
        self.scanned_bytes = Some(self.scanned_bytes?.checked_add(scanned)?);
        self.construction_visits = Some(self.construction_visits?.checked_add(constructed)?);
        self.cleanup_visits = Some(self.cleanup_visits?.checked_add(cleaned)?);
        self.relocated_bytes = Some(relocated);
        self.search_transitions = Some(search);
        Some(self)
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub(super) enum Primitive {
    UuidFormat,
    StateMapConstruction,
    ValueAccess,
    StringAccess,
    MapAccess,
    IteratorProtocol,
    Numeric,
    RegexSearch,
    CacheConstruction,
    Readiness,
    HostnameFormat,
    Equality,
    Uniqueness,
    Cleanup,
}

#[derive(Clone)]
pub(super) struct PrimitiveSource {
    primitive: Primitive,
    callee: &'static str,
    receiver: &'static str,
    body: syn::ItemFn,
    source_sha256: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TraversalMeasure {
    ValuesAndKeys,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ExternalService {
    Clock,
    HostEntropy,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum ServiceFact {
    Work,
    TemporaryStorage,
    RetainedState,
    Stack,
    ThreadMultiplicity,
    /// Requires a matched process-state contract covering identity, shared
    /// ownership, lifetime and process population; never an `N_seed` multiple.
    ProcessRetainedState,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RetainedScope {
    Caller,
    Thread,
    /// The whole service body may retain thread- and process-lifetime state.
    ThreadAndProcess,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TemporaryScope {
    OutsideCache,
    CacheConstruction,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct ServiceBinding {
    service: ExternalService,
    entry: &'static str,
    receiver: &'static str,
    retained: RetainedScope,
    temporary: TemporaryScope,
    required_facts: BTreeSet<ServiceFact>,
}

// Conformance fixture DATA, not a service proof or a production constructor.
#[cfg(test)]
pub(super) fn clock_binding_fixture() -> ServiceBinding {
    ServiceBinding {
        service: ExternalService::Clock,
        entry: "fixture::RequestClock::expired",
        receiver: "fixture::RequestClock",
        retained: RetainedScope::Caller,
        temporary: TemporaryScope::OutsideCache,
        required_facts: BTreeSet::from([
            ServiceFact::Work,
            ServiceFact::TemporaryStorage,
            ServiceFact::RetainedState,
            ServiceFact::Stack,
        ]),
    }
}

#[derive(Debug, Eq, PartialEq)]
struct ServiceRequirement {
    binding: ServiceBinding,
    invocations: u64,
}

// A local classification only. There is no completed-proof/report conversion.
#[derive(Debug, Eq, PartialEq)]
pub(super) struct BodyOperations {
    // The maps below are source-site/per-body test projections, not invocation
    // bounds. Work and stack must consume this one owned structured recipe.
    recipe: model::Recipe,
    ledger: WorkLedger,
    calls: BTreeMap<String, u64>,
    // Every recorded site has the one supported ValuesAndKeys measure.
    traversals: BTreeSet<String>,
    required_lemmas: BTreeSet<Primitive>,
    services: Vec<ServiceRequirement>,
}

// Retain original syntax DATA even when this body's semantic lowering refuses.
#[derive(Debug, Eq, PartialEq)]
pub(super) struct SourceInspection {
    pub functions: BTreeMap<String, Vec<source_syntax::OriginalCall>>,
    pub classified: Result<BodyOperations, Refusal>,
}

pub(super) struct FormatInspection {
    pub functions: BTreeMap<String, Vec<source_syntax::OriginalCall>>,
    pub uuid: Result<PrimitiveSource, Refusal>,
    pub initialization: Result<(), Refusal>,
    pub validation_forwarding: Result<source_syntax::OriginalCall, Refusal>,
    pub validation_forwarding_source: Result<source_syntax::Ast<syn::ItemFn>, Refusal>,
}

impl BodyOperations {
    pub(super) fn recipe(&self) -> &model::Recipe {
        &self.recipe
    }

    fn traversal_measure(&self, site: &str) -> Option<TraversalMeasure> {
        self.traversals
            .contains(site)
            .then_some(TraversalMeasure::ValuesAndKeys)
    }
}

#[derive(Debug, Eq, PartialEq)]
pub(super) enum Refusal {
    UnclassifiedCall,
    ReceiverMismatch,
    UnboundedTraversal,
    MissingDecreasingMeasure,
    PrimitiveSemanticsChanged,
    MissingServiceBinding(ExternalService),
    ServiceIdentity(ExternalService),
    ServiceLifetime(ExternalService),
    MissingServiceFact(ExternalService, ServiceFact),
    UnknownCallback,
    UnsupportedNestedLiteralOwner,
    UnsupportedSource,
    Overflow,
    AtSource {
        function: String,
        lexical_site: Vec<usize>,
        cause: Box<Self>,
    },
}

// Recognition only declares source edges and outstanding lemmas. Neither a
// supplied body nor its digest can complete work, storage or target-stack proof.
pub(super) fn classify_source_body(
    syntax: &syn::File,
    primitives: &[PrimitiveSource],
    services: &[ServiceBinding],
) -> Result<BodyOperations, Refusal> {
    let index = resolve::Index::collect(syntax)?;
    classify_index(&index, primitives, services)
}

pub(super) fn inspect_source_body(
    syntax: &syn::File,
    primitives: &[PrimitiveSource],
    services: &[ServiceBinding],
) -> Result<SourceInspection, Refusal> {
    let index = resolve::Index::collect(syntax)?;
    let functions = index
        .sources()
        .map(|function| {
            (
                function.identity.clone(),
                source_syntax::original_calls(&function.identity, function.body),
            )
        })
        .collect();
    let classified = classify_index(&index, primitives, services);
    Ok(SourceInspection {
        functions,
        classified,
    })
}

fn classify_index(
    index: &resolve::Index<'_>,
    primitives: &[PrimitiveSource],
    services: &[ServiceBinding],
) -> Result<BodyOperations, Refusal> {
    let recipe = lower::recognize(index, primitives, services)?;
    recipe.project()
}

// Own-source semantic DATA only. The enclosing capture/window still proves
// which file and module these bytes belong to; this grants no dependency cost.
pub(in crate::schema_validation) fn current_uuid_primitive(
    bytes: &[u8],
) -> Result<PrimitiveSource, Refusal> {
    inspect_current_formats(bytes)?.uuid
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct HostnameCacheLifecycle {
    constructor: source_syntax::OriginalCall,
    search: source_syntax::OriginalCall,
    release_scope: HostnameCacheReleaseScope,
    source_function: source_syntax::Ast<syn::ItemFn>,
    source_bindings: Result<FormatSourceBindings, FormatSourceBindingRefusal>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum FormatSourceBindingRefusal {
    Imports,
    Declarations,
    Initializers,
    UuidBody,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct FormatSourceBindings {
    root_imports: Vec<source_syntax::Ast<syn::ItemUse>>,
    imports: Vec<source_syntax::Ast<syn::ItemUse>>,
    uuid: source_syntax::Ast<syn::ItemFn>,
    initializers: [source_syntax::Ast<syn::ItemFn>; 2],
    catalogue: CatalogueSourceBindings,
    hostname_pattern: source_syntax::Ast<syn::ItemStatic>,
    hostname_source: source_syntax::Ast<syn::ItemConst>,
}

// Retain from the existing staging parse. Missing/duplicate entries remain
// DATA here; the catalogue storage join must check them before using them.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CatalogueSourceBindings {
    pub functions: Vec<source_syntax::Ast<syn::ItemFn>>,
    pub generated: Vec<source_syntax::Ast<syn::ItemMod>>,
}

pub(in crate::schema_validation) fn current_catalogue_source_bindings(
    hostname: &HostnameCacheLifecycle,
) -> Result<&CatalogueSourceBindings, FormatSourceBindingRefusal> {
    hostname
        .source_bindings
        .as_ref()
        .map(|bindings| &bindings.catalogue)
        .map_err(|error| *error)
}

fn retained_catalogue_source_bindings(root: &[syn::Item]) -> CatalogueSourceBindings {
    let mut functions = Vec::new();
    let mut generated = Vec::new();
    for item in root {
        if let syn::Item::Fn(function) = item
            && ["native_owner", "native_required"]
                .contains(&function.sig.ident.to_string().as_str())
        {
            functions.push(function.clone().into());
        }
        if let syn::Item::Mod(module) = item
            && module.ident == "generated"
        {
            generated.push(module.clone().into());
        }
    }
    CatalogueSourceBindings {
        functions,
        generated,
    }
}

pub(in crate::schema_validation) struct FormatSourceFunctions<'a> {
    uuid: &'a syn::ItemFn,
    hostname: &'a syn::ItemFn,
    bindings: &'a FormatSourceBindings,
}

impl FormatSourceFunctions<'_> {
    pub(in crate::schema_validation) fn uuid(&self) -> &syn::ItemFn {
        self.uuid
    }

    pub(in crate::schema_validation) fn hostname(&self) -> &syn::ItemFn {
        self.hostname
    }

    pub(in crate::schema_validation) fn imports(&self) -> &[source_syntax::Ast<syn::ItemUse>] {
        &self.bindings.imports
    }

    pub(in crate::schema_validation) fn root_imports(&self) -> &[source_syntax::Ast<syn::ItemUse>] {
        &self.bindings.root_imports
    }

    pub(in crate::schema_validation) fn initializers(
        &self,
    ) -> &[source_syntax::Ast<syn::ItemFn>; 2] {
        &self.bindings.initializers
    }

    pub(in crate::schema_validation) fn hostname_pattern(&self) -> &syn::ItemStatic {
        &self.bindings.hostname_pattern
    }

    pub(in crate::schema_validation) fn hostname_source(&self) -> &syn::ItemConst {
        &self.bindings.hostname_source
    }
}

// Borrow the functions selected by the existing two owners. The original
// module imports and initializer/static bindings come from the hostname parse.
pub(in crate::schema_validation) fn current_format_source_functions<'a>(
    uuid: &'a PrimitiveSource,
    hostname: &'a HostnameCacheLifecycle,
) -> Result<FormatSourceFunctions<'a>, FormatSourceBindingRefusal> {
    lower::check_primitives(slice::from_ref(uuid))
        .map_err(|_error| FormatSourceBindingRefusal::UuidBody)?;
    if uuid.primitive != Primitive::UuidFormat {
        return Err(FormatSourceBindingRefusal::UuidBody);
    }
    let bindings = hostname.source_bindings.as_ref().map_err(|error| *error)?;
    let mut normalized = bindings.uuid.clone();
    normalized.vis = syn::Visibility::Inherited;
    if source_syntax::tokens(&normalized) != source_syntax::tokens(&uuid.body) {
        return Err(FormatSourceBindingRefusal::UuidBody);
    }
    Ok(FormatSourceFunctions {
        uuid: &bindings.uuid,
        hostname: &hostname.source_function,
        bindings,
    })
}

fn format_source_bindings(
    root: &[syn::Item],
    formats: &[syn::Item],
) -> Result<FormatSourceBindings, FormatSourceBindingRefusal> {
    let (root_imports, imports) = format_source_imports(root, formats)?;
    check_format_declarations(root, formats)?;
    initialization_profile(root, formats)
        .map_err(|_error| FormatSourceBindingRefusal::Initializers)?;
    uuid_primitive(formats).map_err(|_error| FormatSourceBindingRefusal::UuidBody)?;
    let hostname_pattern = retained_hostname_pattern(formats)?;
    let hostname_source = retained_hostname_source(formats)?;
    Ok(FormatSourceBindings {
        root_imports: root_imports.into_iter().map(Into::into).collect(),
        imports: imports.into_iter().map(Into::into).collect(),
        uuid: retained_format_function(formats, "uuid")?.into(),
        initializers: [
            retained_format_function(root, "initialize_native")?.into(),
            retained_format_function(formats, "initialize")?.into(),
        ],
        catalogue: retained_catalogue_source_bindings(root),
        hostname_pattern: hostname_pattern.into(),
        hostname_source: hostname_source.into(),
    })
}

fn format_source_imports(
    root: &[syn::Item],
    formats: &[syn::Item],
) -> Result<(Vec<syn::ItemUse>, Vec<syn::ItemUse>), FormatSourceBindingRefusal> {
    let root_import: syn::ItemUse = syn::parse_quote! {
        #[cfg(not(target_arch = "wasm32"))]
        use serde_json::Value;
    };
    let expected_imports: [syn::ItemUse; 3] = [
        syn::parse_quote!(
            use regex_automata::{Input, MatchKind, meta::Regex, util::syntax};
        ),
        syn::parse_quote!(
            use std::sync::LazyLock;
        ),
        syn::parse_quote!(
            use uuid_simd::AsOut as _;
        ),
    ];
    let imports = |items: &[syn::Item]| {
        items
            .iter()
            .filter_map(|item| {
                if let syn::Item::Use(import) = item {
                    Some(import.clone())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
    };
    let root_imports = imports(root);
    let module_imports = imports(formats);
    if root_imports
        .iter()
        .map(source_syntax::tokens)
        .collect::<Vec<_>>()
        != [source_syntax::tokens(&root_import)]
        || module_imports
            .iter()
            .map(source_syntax::tokens)
            .collect::<Vec<_>>()
            != expected_imports
                .iter()
                .map(source_syntax::tokens)
                .collect::<Vec<_>>()
    {
        return Err(FormatSourceBindingRefusal::Imports);
    }
    Ok((root_imports, module_imports))
}

// Close the lexical type/trait/module environment, not dependency internals.
// The generated child and cfg(test) child cannot introduce parent bindings.
fn check_format_declarations(
    root: &[syn::Item],
    formats: &[syn::Item],
) -> Result<(), FormatSourceBindingRefusal> {
    for item in root {
        let allowed = if matches!(item, syn::Item::Use(_)) {
            true
        } else if let syn::Item::Fn(function) = item {
            !["std", "regex_automata", "uuid_simd"]
                .contains(&function.sig.ident.to_string().as_str())
        } else if let syn::Item::Mod(module) = item {
            module.ident == "formats" || module.ident == "generated"
        } else {
            false
        };
        if !allowed {
            return Err(FormatSourceBindingRefusal::Declarations);
        }
    }
    for item in formats {
        let allowed = if matches!(item, syn::Item::Use(_)) {
            true
        } else if let syn::Item::Fn(function) = item {
            ["uuid", "hostname", "initialize"].contains(&function.sig.ident.to_string().as_str())
        } else if let syn::Item::Const(constant) = item {
            constant.ident == "HOSTNAME_SOURCE"
        } else if let syn::Item::Static(pattern) = item {
            pattern.ident == "HOSTNAME_PATTERN"
        } else if let syn::Item::Mod(module) = item {
            let expected: syn::Attribute = syn::parse_quote!(#[cfg(test)]);
            module.ident == "tests"
                && module
                    .attrs
                    .iter()
                    .map(source_syntax::tokens)
                    .collect::<Vec<_>>()
                    == [source_syntax::tokens(&expected)]
        } else {
            false
        };
        if !allowed {
            return Err(FormatSourceBindingRefusal::Declarations);
        }
    }
    Ok(())
}

fn retained_format_function(
    items: &[syn::Item],
    name: &str,
) -> Result<syn::ItemFn, FormatSourceBindingRefusal> {
    let mut found = items.iter().filter_map(|item| {
        if let syn::Item::Fn(function) = item
            && function.sig.ident == name
        {
            Some(function)
        } else {
            None
        }
    });
    let selected = found
        .next()
        .ok_or(FormatSourceBindingRefusal::Declarations)?;
    if found.next().is_some() {
        return Err(FormatSourceBindingRefusal::Declarations);
    }
    Ok(selected.clone())
}

fn retained_hostname_pattern(
    items: &[syn::Item],
) -> Result<syn::ItemStatic, FormatSourceBindingRefusal> {
    let mut found = items.iter().filter_map(|item| {
        if let syn::Item::Static(pattern) = item
            && pattern.ident == "HOSTNAME_PATTERN"
        {
            Some(pattern)
        } else {
            None
        }
    });
    let selected = found
        .next()
        .ok_or(FormatSourceBindingRefusal::Declarations)?;
    let initializer = &selected.expr;
    let expected: syn::ItemStatic = syn::parse_quote! {
        static HOSTNAME_PATTERN: LazyLock<Option<Regex>> = #initializer;
    };
    if found.next().is_some() || source_syntax::tokens(selected) != source_syntax::tokens(&expected)
    {
        return Err(FormatSourceBindingRefusal::Declarations);
    }
    Ok(selected.clone())
}

fn retained_hostname_source(
    items: &[syn::Item],
) -> Result<syn::ItemConst, FormatSourceBindingRefusal> {
    let mut found = items.iter().filter_map(|item| {
        if let syn::Item::Const(source) = item
            && source.ident == "HOSTNAME_SOURCE"
        {
            Some(source)
        } else {
            None
        }
    });
    let selected = found
        .next()
        .ok_or(FormatSourceBindingRefusal::Declarations)?;
    let expression = &selected.expr;
    let expected: syn::ItemConst = syn::parse_quote! {
        const HOSTNAME_SOURCE: &str = #expression;
    };
    if found.next().is_some() || source_syntax::tokens(selected) != source_syntax::tokens(&expected)
    {
        return Err(FormatSourceBindingRefusal::Declarations);
    }
    Ok(selected.clone())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum HostnameCacheReleaseScope {
    IsSomeAndThenClosureExit,
}

impl HostnameCacheLifecycle {
    pub(in crate::schema_validation) fn constructor_call(&self) -> &source_syntax::OriginalCall {
        &self.constructor
    }

    pub(in crate::schema_validation) fn search_call(&self) -> &source_syntax::OriginalCall {
        &self.search
    }

    pub(in crate::schema_validation) const fn release_scope(&self) -> HostnameCacheReleaseScope {
        self.release_scope
    }
}

pub(in crate::schema_validation) fn current_hostname_cache_lifecycle(
    bytes: &[u8],
) -> Result<HostnameCacheLifecycle, Refusal> {
    let file = source_syntax::parse_file(bytes).map_err(|()| Refusal::UnsupportedSource)?;
    let mut modules = file.items.iter().filter_map(|item| {
        if let syn::Item::Mod(module) = item
            && module.ident == "formats"
        {
            Some(module)
        } else {
            None
        }
    });
    let module = modules.next().ok_or(Refusal::PrimitiveSemanticsChanged)?;
    if modules.next().is_some() {
        return Err(Refusal::PrimitiveSemanticsChanged);
    }
    let (_, items) = module
        .content
        .as_ref()
        .ok_or(Refusal::PrimitiveSemanticsChanged)?;
    let mut functions = items.iter().filter_map(|item| {
        if let syn::Item::Fn(function) = item
            && function.sig.ident == "hostname"
        {
            Some(function)
        } else {
            None
        }
    });
    let function = functions.next().ok_or(Refusal::PrimitiveSemanticsChanged)?;
    if functions.next().is_some() {
        return Err(Refusal::PrimitiveSemanticsChanged);
    }
    let expected: syn::ItemFn = syn::parse_quote! {
        pub(super) fn hostname(value: &str) -> bool {
            value.len() < 256
                && HOSTNAME_PATTERN.as_ref().is_some_and(|pattern| {
                    let mut cache = pattern.create_cache();
                    pattern
                        .search_half_with(&mut cache, &Input::new(value).earliest(true))
                        .is_some()
                })
        }
    };
    if source_syntax::tokens(function) != source_syntax::tokens(&expected) {
        return Err(Refusal::PrimitiveSemanticsChanged);
    }
    let calls = source_syntax::original_calls("formats::hostname", &function.block);
    let constructor = calls
        .iter()
        .find(|call| call.callee == "create_cache")
        .ok_or(Refusal::PrimitiveSemanticsChanged)?;
    let search = calls
        .iter()
        .find(|call| call.callee == "search_half_with")
        .ok_or(Refusal::PrimitiveSemanticsChanged)?;
    Ok(HostnameCacheLifecycle {
        constructor: (*constructor).clone(),
        search: (*search).clone(),
        release_scope: HostnameCacheReleaseScope::IsSomeAndThenClosureExit,
        source_function: function.clone().into(),
        source_bindings: format_source_bindings(&file.items, items),
    })
}

pub(super) fn inspect_current_formats(bytes: &[u8]) -> Result<FormatInspection, Refusal> {
    let file = source_syntax::parse_file(bytes).map_err(|()| Refusal::UnsupportedSource)?;
    let mut modules = file.items.iter().filter_map(|item| {
        if let syn::Item::Mod(module) = item
            && module.ident == "formats"
        {
            Some(module)
        } else {
            None
        }
    });
    let module = modules.next().ok_or(Refusal::PrimitiveSemanticsChanged)?;
    if modules.next().is_some() {
        return Err(Refusal::PrimitiveSemanticsChanged);
    }
    let (_, items) = module
        .content
        .as_ref()
        .ok_or(Refusal::PrimitiveSemanticsChanged)?;
    let mut functions = BTreeMap::new();
    collect_format_calls(&file.items, "", &mut functions)?;
    collect_format_calls(items, "formats::", &mut functions)?;
    let forwarding = validation_forwarding_profile(&file.items);
    Ok(FormatInspection {
        functions,
        uuid: uuid_primitive(items),
        initialization: initialization_profile(&file.items, items),
        validation_forwarding: forwarding
            .as_ref()
            .map(|(call, _)| call.clone())
            .map_err(|_error| Refusal::PrimitiveSemanticsChanged),
        validation_forwarding_source: forwarding.map(|(_, function)| function),
    })
}

fn validation_forwarding_profile(
    root: &[syn::Item],
) -> Result<(source_syntax::OriginalCall, source_syntax::Ast<syn::ItemFn>), Refusal> {
    let expected: syn::ItemFn = syn::parse_quote! {
        #[cfg(not(target_arch = "wasm32"))]
        pub(super) fn validate_native(owner: &str, value: &Value) -> Option<bool> {
            generated::validate_native(owner, value)
        }
    };
    let mut candidates = root.iter().filter_map(|item| {
        if let syn::Item::Fn(function) = item
            && function.sig.ident == expected.sig.ident
        {
            Some(function)
        } else {
            None
        }
    });
    let actual = candidates
        .next()
        .ok_or(Refusal::PrimitiveSemanticsChanged)?;
    if candidates.next().is_some()
        || source_syntax::tokens(actual) != source_syntax::tokens(&expected)
    {
        return Err(Refusal::PrimitiveSemanticsChanged);
    }
    let calls = source_syntax::original_calls("validate_native", &actual.block);
    let [forwarding] = calls.as_slice() else {
        return Err(Refusal::PrimitiveSemanticsChanged);
    };
    Ok((forwarding.clone(), actual.clone().into()))
}

fn initialization_profile(root: &[syn::Item], formats: &[syn::Item]) -> Result<(), Refusal> {
    let outer: syn::ItemFn = syn::parse_quote! {
        #[cfg(not(target_arch = "wasm32"))]
        pub(super) fn initialize_native() -> bool {
            generated::retain_for_inspection();
            formats::initialize() && generated::initialize_native()
        }
    };
    let inner: syn::ItemFn = syn::parse_quote! {
        #[cfg(not(target_arch = "wasm32"))]
        pub(super) fn initialize() -> bool {
            HOSTNAME_PATTERN.is_some()
        }
    };
    for (items, expected) in [(root, outer), (formats, inner)] {
        let mut candidates = items.iter().filter_map(|item| {
            if let syn::Item::Fn(function) = item
                && function.sig.ident == expected.sig.ident
            {
                Some(function)
            } else {
                None
            }
        });
        let actual = candidates
            .next()
            .ok_or(Refusal::PrimitiveSemanticsChanged)?;
        if candidates.next().is_some()
            || source_syntax::tokens(actual) != source_syntax::tokens(&expected)
        {
            return Err(Refusal::PrimitiveSemanticsChanged);
        }
    }
    let import: syn::ItemUse = syn::parse_quote!(
        use std::sync::LazyLock;
    );
    if formats
        .iter()
        .filter(|item| {
            matches!(item, syn::Item::Use(actual)
            if source_syntax::tokens(actual) == source_syntax::tokens(&import))
        })
        .count()
        != 1
    {
        return Err(Refusal::PrimitiveSemanticsChanged);
    }
    Ok(())
}

fn collect_format_calls(
    items: &[syn::Item],
    prefix: &str,
    functions: &mut BTreeMap<String, Vec<source_syntax::OriginalCall>>,
) -> Result<(), Refusal> {
    for item in items {
        let (identity, calls) = if let syn::Item::Fn(function) = item {
            let identity = format!("{prefix}{}", function.sig.ident);
            let calls = source_syntax::original_calls(&identity, &function.block);
            (identity, calls)
        } else if let syn::Item::Static(initializer) = item {
            let identity = format!("{prefix}{}::<initializer>", initializer.ident);
            let calls = source_syntax::original_expression_calls(&identity, &initializer.expr);
            (identity, calls)
        } else {
            continue;
        };
        if functions.insert(identity, calls).is_some() {
            return Err(Refusal::PrimitiveSemanticsChanged);
        }
    }
    Ok(())
}

fn uuid_primitive(items: &[syn::Item]) -> Result<PrimitiveSource, Refusal> {
    let mut functions = items.iter().filter_map(|item| {
        if let syn::Item::Fn(function) = item
            && function.sig.ident == "uuid"
        {
            Some(function)
        } else {
            None
        }
    });
    let function = functions.next().ok_or(Refusal::PrimitiveSemanticsChanged)?;
    if functions.next().is_some()
        || !function.attrs.is_empty()
        || !matches!(&function.vis, syn::Visibility::Restricted(scope)
            if scope.in_token.is_none() && scope.path.is_ident("super"))
    {
        return Err(Refusal::PrimitiveSemanticsChanged);
    }
    // Visibility is established above; the existing semantic recognizer owns
    // the unchanged function signature/body, independent of its publication.
    let mut body = function.clone();
    body.vis = syn::Visibility::Inherited;
    let source_sha256 = hex::encode(Sha256::digest(source_syntax::tokens(&body).as_bytes()));
    let source = PrimitiveSource {
        primitive: Primitive::UuidFormat,
        callee: "crate::schema::staging::formats::uuid",
        receiver: "str",
        body,
        source_sha256,
    };
    lower::check_primitives(slice::from_ref(&source))?;
    Ok(source)
}

#[cfg(test)]
mod tests {
    use super::{
        ENTROPY_ENTRY, ExternalService, Primitive, PrimitiveSource, Refusal, RetainedScope,
        ServiceBinding, ServiceFact, TemporaryScope, TraversalMeasure, WorkLedger,
        classify_source_body,
    };
    use quote::ToTokens as _;
    use sha2::{Digest as _, Sha256};
    use std::collections::BTreeSet;
    use std::slice;

    fn body() -> syn::File {
        syn::parse_quote! {
            fn is_valid(instance: &serde_json::Value) -> bool {
                is_branch_valid_0(instance)
            }
            fn is_branch_valid_0(instance: &serde_json::Value) -> bool {
                match instance {
                    serde_json::Value::String(_) => true,
                    _ => false,
                }
            }
        }
    }

    #[test]
    fn disjoint_search_work_preserves_unknowns_and_refuses_overlap() {
        assert_eq!(
            WorkLedger::own_source(2, 3, 5).components(),
            [
                Some(2),
                Some(3),
                None,
                None,
                None,
                Some(5),
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
            ]
        );
        let iterator = WorkLedger {
            iterator_visits: Some(3),
            ..WorkLedger::default()
        };
        let combined = iterator
            .with_disjoint_search_transitions(17)
            .unwrap_or_else(|| panic!("iterator ledger has no search owner"));
        assert_eq!(
            combined.components(),
            [
                None,
                None,
                Some(3),
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                Some(17),
            ]
        );
        let already_priced = WorkLedger {
            search_transitions: Some(5),
            ..WorkLedger::default()
        };
        assert!(
            already_priced
                .with_disjoint_search_transitions(17)
                .is_none()
        );
    }

    #[test]
    fn disjoint_lookup_work_adds_only_owned_units_and_checks_overflow() {
        let baseline = || WorkLedger {
            iterator_visits: Some(3),
            map_visits: Some(5),
            scanned_bytes: Some(7),
            ..WorkLedger::default()
        };
        let lookup = WorkLedger {
            map_visits: Some(11),
            scanned_bytes: Some(13),
            ..WorkLedger::default()
        };
        let combined = baseline().with_disjoint_lookup_work(&lookup).unwrap();
        assert_eq!(combined.map_visits, Some(16));
        assert_eq!(combined.scanned_bytes, Some(20));
        assert_eq!(combined.iterator_visits, Some(3));
        assert_eq!(combined.source_visits, None);
        assert!(
            WorkLedger::default()
                .with_disjoint_lookup_work(&lookup)
                .is_none()
        );
        for overflow in [
            WorkLedger {
                map_visits: Some(u64::MAX),
                scanned_bytes: Some(0),
                ..WorkLedger::default()
            },
            WorkLedger {
                map_visits: Some(0),
                scanned_bytes: Some(u64::MAX),
                ..WorkLedger::default()
            },
        ] {
            assert!(baseline().with_disjoint_lookup_work(&overflow).is_none());
        }
        let foreign = WorkLedger {
            source_visits: Some(0),
            map_visits: Some(11),
            scanned_bytes: Some(13),
            ..WorkLedger::default()
        };
        assert!(baseline().with_disjoint_lookup_work(&foreign).is_none());
    }

    #[test]
    fn disjoint_numeric_work_preserves_other_owners_and_refuses_incomplete_units() {
        type UnitSlot = fn(&mut WorkLedger) -> &mut Option<u64>;
        let baseline = || WorkLedger {
            source_visits: Some(1),
            control_visits: Some(2),
            scalar_comparisons: Some(3),
            scanned_bytes: Some(4),
            copied_bytes: Some(5),
            construction_visits: Some(6),
            cleanup_visits: Some(7),
            iterator_visits: Some(11),
            map_visits: Some(13),
            ..WorkLedger::default()
        };
        let numeric = || WorkLedger {
            source_visits: Some(17),
            control_visits: Some(19),
            scalar_comparisons: Some(23),
            scanned_bytes: Some(29),
            copied_bytes: Some(31),
            construction_visits: Some(37),
            cleanup_visits: Some(41),
            ..WorkLedger::default()
        };
        assert_eq!(
            baseline()
                .with_disjoint_helper_work(&numeric())
                .unwrap()
                .components(),
            [
                Some(18),
                Some(21),
                Some(11),
                Some(13),
                None,
                Some(26),
                Some(33),
                Some(36),
                None,
                None,
                Some(43),
                None,
                Some(48),
                None
            ]
        );
        assert!(
            WorkLedger::default()
                .with_disjoint_helper_work(&numeric())
                .is_none()
        );
        let mut foreign = numeric();
        foreign.map_visits = Some(0);
        assert!(baseline().with_disjoint_helper_work(&foreign).is_none());
        let slots: [UnitSlot; 7] = [
            |row| &mut row.source_visits,
            |row| &mut row.control_visits,
            |row| &mut row.scalar_comparisons,
            |row| &mut row.scanned_bytes,
            |row| &mut row.copied_bytes,
            |row| &mut row.construction_visits,
            |row| &mut row.cleanup_visits,
        ];
        for select in slots {
            let mut missing = numeric();
            *select(&mut missing) = None;
            assert!(baseline().with_disjoint_helper_work(&missing).is_none());
            let mut overflowing = numeric();
            *select(&mut overflowing) = Some(u64::MAX);
            assert!(baseline().with_disjoint_helper_work(&overflowing).is_none());
        }
    }

    #[test]
    fn validation_own_events_preserve_other_units_and_refuse_incomplete_or_overflowing_inputs() {
        type UnitSlot = fn(&mut WorkLedger) -> &mut Option<u64>;
        let baseline = || WorkLedger {
            source_visits: Some(7),
            control_visits: Some(11),
            scalar_comparisons: Some(13),
            iterator_visits: Some(17),
            map_visits: Some(19),
            ..WorkLedger::default()
        };
        let own = || WorkLedger::own_source(2, 3, 5);
        assert_eq!(
            baseline()
                .with_disjoint_own_source_work(&own())
                .unwrap()
                .components(),
            [
                Some(9),
                Some(14),
                Some(17),
                Some(19),
                None,
                Some(18),
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None
            ]
        );
        assert!(
            WorkLedger::default()
                .with_disjoint_own_source_work(&own())
                .is_none()
        );
        let mut foreign = own();
        foreign.copied_bytes = Some(0);
        assert!(baseline().with_disjoint_own_source_work(&foreign).is_none());
        let slots: [UnitSlot; 3] = [
            |row| &mut row.source_visits,
            |row| &mut row.control_visits,
            |row| &mut row.scalar_comparisons,
        ];
        for select in slots {
            let mut missing = own();
            *select(&mut missing) = None;
            assert!(baseline().with_disjoint_own_source_work(&missing).is_none());
            let mut overflowing = own();
            *select(&mut overflowing) = Some(u64::MAX);
            assert!(
                baseline()
                    .with_disjoint_own_source_work(&overflowing)
                    .is_none()
            );
        }
    }

    #[test]
    fn disjoint_engine_rows_preserve_other_owners_and_refuse_missing_overlapping_or_overflowing_units()
     {
        type UnitSlot = fn(&mut WorkLedger) -> &mut Option<u64>;
        let baseline = || WorkLedger {
            source_visits: Some(2),
            map_visits: Some(3),
            scanned_bytes: Some(5),
            construction_visits: Some(7),
            cleanup_visits: Some(11),
            ..WorkLedger::default()
        };
        let engine = || WorkLedger {
            map_visits: Some(13),
            scanned_bytes: Some(17),
            construction_visits: Some(19),
            relocated_bytes: Some(23),
            cleanup_visits: Some(29),
            search_transitions: Some(31),
            ..WorkLedger::default()
        };
        let row = engine();
        assert_eq!(
            baseline()
                .with_disjoint_engine_work([&row, &row])
                .unwrap()
                .components(),
            [
                Some(2),
                None,
                None,
                Some(29),
                None,
                None,
                Some(39),
                None,
                None,
                None,
                Some(45),
                Some(46),
                Some(69),
                Some(62),
            ]
        );
        assert!(baseline().with_disjoint_engine_work([]).is_none());
        assert!(
            WorkLedger::default()
                .with_disjoint_engine_work([&row])
                .is_none()
        );
        for previous in [
            WorkLedger {
                relocated_bytes: Some(0),
                ..baseline()
            },
            WorkLedger {
                search_transitions: Some(0),
                ..baseline()
            },
        ] {
            assert!(previous.with_disjoint_engine_work([&row]).is_none());
        }
        let mut foreign = engine();
        foreign.source_visits = Some(0);
        assert!(baseline().with_disjoint_engine_work([&foreign]).is_none());
        let slots: [UnitSlot; 6] = [
            |component| &mut component.map_visits,
            |component| &mut component.scanned_bytes,
            |component| &mut component.construction_visits,
            |component| &mut component.relocated_bytes,
            |component| &mut component.cleanup_visits,
            |component| &mut component.search_transitions,
        ];
        for select in slots {
            let mut missing = engine();
            *select(&mut missing) = None;
            assert!(baseline().with_disjoint_engine_work([&missing]).is_none());
            let mut overflow = engine();
            *select(&mut overflow) = Some(u64::MAX);
            assert!(
                baseline()
                    .with_disjoint_engine_work([&overflow, &row])
                    .is_none()
            );
        }
    }

    fn root(syntax: &mut syn::File) -> &mut syn::ItemFn {
        let syn::Item::Fn(function) = syntax.items.first_mut().expect("fixture entry present")
        else {
            panic!("fixture entry must be a function");
        };
        function
    }

    fn fingerprint(body: &syn::ItemFn) -> String {
        hex::encode(Sha256::digest(
            body.to_token_stream().to_string().as_bytes(),
        ))
    }

    fn binding(service: ExternalService) -> ServiceBinding {
        let (entry, receiver, retained, temporary) = match service {
            ExternalService::Clock => (
                "fixture::RequestClock::expired",
                "fixture::RequestClock",
                RetainedScope::Caller,
                TemporaryScope::OutsideCache,
            ),
            ExternalService::HostEntropy => (
                ENTROPY_ENTRY,
                "std::hash::RandomState",
                RetainedScope::ThreadAndProcess,
                TemporaryScope::CacheConstruction,
            ),
        };
        let mut required_facts = BTreeSet::from([
            ServiceFact::Work,
            ServiceFact::TemporaryStorage,
            ServiceFact::RetainedState,
            ServiceFact::Stack,
        ]);
        if service == ExternalService::HostEntropy {
            required_facts.insert(ServiceFact::ThreadMultiplicity);
            required_facts.insert(ServiceFact::ProcessRetainedState);
        }
        ServiceBinding {
            service,
            entry,
            receiver,
            retained,
            temporary,
            required_facts,
        }
    }

    #[test]
    fn unclassified_call_refuses_completion() {
        let original = body();
        classify_source_body(&original, &[], &[]).expect("original body is classified");
        let mut attributed = original.clone();
        root(&mut attributed)
            .attrs
            .push(syn::parse_quote!(#[opaque_source_transform]));
        assert_eq!(
            classify_source_body(&attributed, &[], &[]),
            Err(Refusal::UnsupportedSource)
        );
        assert_coupled_source_contract();
        assert_call_refusals(&original);
        assert_original_calls_survive_semantic_refusal();
        assert_original_macro_calls();
    }

    fn macro_census_samples() -> [(&'static str, syn::Expr); 6] {
        [
            (
                "enum operand",
                syn::parse_quote!(matches!(fake_text.as_str(), "na" | "eu")),
            ),
            (
                "trailing comma",
                syn::parse_quote!(matches!(fake_text.as_str(), "na" | "eu",)),
            ),
            (
                "nested operand",
                syn::parse_quote!(fake_outer(matches!(matches!(fake_inner(), Some(_)), true))),
            ),
            (
                "block operand",
                syn::parse_quote!(matches!(
                    {
                        fake_before();
                        fake_text.as_str()
                    },
                    "na" | "eu"
                )),
            ),
            (
                "callback operand",
                syn::parse_quote!(
                    fake_values
                        .iter()
                        .all(|s| matches!(s.as_str(), "na" | "eu"))
                ),
            ),
            (
                "other macro stays opaque",
                syn::parse_quote!(fake_opaque!(fake_hidden(), _)),
            ),
        ]
    }

    type MacroCallTokens = (syn::Expr, Option<syn::Expr>, Vec<syn::Expr>);

    fn macro_census_expected_tokens() -> [Vec<MacroCallTokens>; 6] {
        // Independent literals, not a projection of the samples or collector output.
        [
            vec![(
                syn::parse_quote!(fake_text.as_str()),
                Some(syn::parse_quote!(fake_text)),
                vec![],
            )],
            vec![(
                syn::parse_quote!(fake_text.as_str()),
                Some(syn::parse_quote!(fake_text)),
                vec![],
            )],
            vec![
                (
                    syn::parse_quote!(fake_outer(matches!(matches!(fake_inner(), Some(_)), true))),
                    None,
                    vec![syn::parse_quote!(matches!(
                        matches!(fake_inner(), Some(_)),
                        true
                    ))],
                ),
                (syn::parse_quote!(fake_inner()), None, vec![]),
            ],
            vec![
                (syn::parse_quote!(fake_before()), None, vec![]),
                (
                    syn::parse_quote!(fake_text.as_str()),
                    Some(syn::parse_quote!(fake_text)),
                    vec![],
                ),
            ],
            vec![
                (
                    syn::parse_quote!(
                        fake_values
                            .iter()
                            .all(|s| matches!(s.as_str(), "na" | "eu"))
                    ),
                    Some(syn::parse_quote!(fake_values.iter())),
                    vec![syn::parse_quote!(|s| matches!(s.as_str(), "na" | "eu"))],
                ),
                (
                    syn::parse_quote!(fake_values.iter()),
                    Some(syn::parse_quote!(fake_values)),
                    vec![],
                ),
                (
                    syn::parse_quote!(s.as_str()),
                    Some(syn::parse_quote!(s)),
                    vec![],
                ),
            ],
            vec![],
        ]
    }

    fn assert_original_macro_calls() {
        let mut observed = Vec::new();
        for ((name, expression), expected_calls) in macro_census_samples()
            .into_iter()
            .zip(macro_census_expected_tokens())
        {
            let calls =
                super::source_syntax::original_expression_calls("fake_macro_owner", &expression);
            let block: syn::Block = syn::parse_quote!({ #expression; });
            assert_eq!(
                super::source_syntax::original_calls("fake_macro_owner", &block),
                calls,
                "both census entrypoints must retain {name}"
            );
            assert_eq!(
                calls.len(),
                expected_calls.len(),
                "literal call expectations must cover {name}"
            );
            for (ordinal, (call, (expected_expression, expected_receiver, expected_arguments))) in
                calls.iter().zip(expected_calls).enumerate()
            {
                assert_eq!(call.function, "fake_macro_owner");
                assert_eq!(call.ordinal, ordinal);
                assert_eq!(
                    call.expression,
                    expected_expression.to_token_stream().to_string(),
                    "{name} call {ordinal} expression"
                );
                assert_eq!(
                    call.receiver,
                    expected_receiver.map(|receiver| receiver.to_token_stream().to_string()),
                    "{name} call {ordinal} receiver"
                );
                assert_eq!(
                    call.arguments,
                    expected_arguments
                        .iter()
                        .map(|argument| argument.to_token_stream().to_string())
                        .collect::<Vec<_>>(),
                    "{name} call {ordinal} arguments"
                );
            }
            observed.push((
                name,
                calls
                    .into_iter()
                    .map(|call| call.callee)
                    .collect::<Vec<_>>(),
            ));
        }
        let expected: Vec<(&str, Vec<String>)> = vec![
            ("enum operand", vec!["as_str".into()]),
            ("trailing comma", vec!["as_str".into()]),
            (
                "nested operand",
                vec!["fake_outer".into(), "fake_inner".into()],
            ),
            ("block operand", vec!["fake_before".into(), "as_str".into()]),
            (
                "callback operand",
                vec!["all".into(), "iter".into(), "as_str".into()],
            ),
            ("other macro stays opaque", vec![]),
        ];
        assert_eq!(
            observed, expected,
            "matches operands require their original lexical calls"
        );
    }

    fn assert_original_calls_survive_semantic_refusal() {
        let mut syntax: syn::File = syn::parse_quote! {
            fn is_valid(instance: &serde_json::Value) -> bool {
                fake_unknown(instance);
                instance.as_array().map(|items| {
                    items.iter().any(|item| fake_after(item))
                });
                if fake_left(instance) {
                    fake_repeat(instance);
                } else {
                    fake_repeat(instance);
                }
                fn fake_unreached() { fake_noise(); }
                fake_last(fake_nested::<bool>(instance))
            }
            fn fake_other(instance: &serde_json::Value) -> bool {
                fake_other_call(instance)
            }
        };
        assert_eq!(
            classify_source_body(&syntax, &[], &[]),
            Err(Refusal::UnclassifiedCall)
        );
        let syn::Item::Fn(function) = &syntax.items[0] else {
            panic!("original census fixture function");
        };
        let calls = super::source_syntax::original_calls("is_valid", &function.block);
        assert_eq!(
            calls.len(),
            11,
            "refusal must not truncate the original calls"
        );
        let expected = [
            "fake_unknown",
            "map",
            "as_array",
            "any",
            "iter",
            "fake_after",
            "fake_left",
            "fake_repeat",
            "fake_repeat",
            "fake_last",
            "fake_nested :: < bool >",
        ];
        for (ordinal, (call, callee)) in calls.iter().zip(expected).enumerate() {
            assert_eq!(call.function, "is_valid");
            assert_eq!(call.ordinal, ordinal);
            assert_eq!(call.callee, callee);
            assert!(!call.expression.is_empty());
        }
        let receiver: syn::Expr = syn::parse_quote!(instance.as_array());
        assert_eq!(
            calls[1].receiver,
            Some(receiver.to_token_stream().to_string())
        );
        let receiver_argument: syn::Expr = syn::parse_quote!(instance);
        assert_eq!(
            calls[0].arguments,
            vec![receiver_argument.to_token_stream().to_string()]
        );
        let nested: syn::Expr = syn::parse_quote!(fake_nested::<bool>(instance));
        assert_eq!(
            calls[9].arguments,
            vec![nested.to_token_stream().to_string()]
        );
        assert_eq!(calls[10].expression, nested.to_token_stream().to_string());
        let mut first_body = root(&mut syntax).block.clone();
        first_body.stmts.clear();
        assert!(super::source_syntax::original_calls("is_valid", &first_body).is_empty());
        let syn::Item::Fn(other) = &syntax.items[1] else {
            panic!("separate census fixture function");
        };
        let second = super::source_syntax::original_calls("fake_other", &other.block);
        assert_eq!(second.len(), 1);
        assert_eq!(second[0].function, "fake_other");
        assert_eq!(second[0].ordinal, 0);
        assert_eq!(second[0].callee, "fake_other_call");
        let inspected = super::inspect_source_body(&syntax, &[], &[]).unwrap();
        assert_eq!(inspected.classified, Err(Refusal::UnclassifiedCall));
        assert_eq!(
            inspected
                .functions
                .keys()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["fake_other", "is_valid"]
        );
        assert_eq!(
            inspected.functions["is_valid"].len(),
            11,
            "original generated calls must survive the semantic refusal"
        );
        assert_eq!(inspected.functions["is_valid"], calls);
        assert_eq!(inspected.functions["fake_other"], second);
    }

    fn assert_coupled_source_contract() {
        let coupled: syn::File = syn::parse_quote! {
            struct Captured;
            #[doc(hidden)]
            #[allow(non_snake_case, dead_code, unused_imports, unused_variables, unreachable_code, clippy::all)]
            mod __captured_impl {
                pub(super) struct __SearchCache {}
                pub(super) fn initialize_regexes() -> bool { true }
                pub(super) fn new_search_cache() -> Option<__SearchCache> {
                    if !initialize_regexes() { return None; }
                    Some(__SearchCache {})
                }
                #[inline]
                pub(super) fn entry_is_valid(instance: &serde_json::Value, __cache: &mut __SearchCache) -> bool {
                    match instance { serde_json::Value::String(_) => true, _ => false }
                }
            }
            impl Captured {
                #[doc = " Initializes every generated pattern regex, including after a"]
                #[doc = " failed constructor. Returns false if any cached construction"]
                #[doc = " failed. Repeated calls do not reconstruct or retry regexes."]
                #[doc = " This does not initialize custom formats or bound search caches."]
                pub fn initialize_regexes() -> bool { __captured_impl::initialize_regexes() }
                fn new_search_cache() -> Option<CapturedSearchCache> {
                    __captured_impl::new_search_cache().map(|__inner| CapturedSearchCache { __inner })
                }
                fn is_valid(instance: &serde_json::Value, __cache: &mut CapturedSearchCache) -> bool {
                    __captured_impl::entry_is_valid(instance, &mut __cache.__inner)
                }
            }
            struct CapturedSearchCache { __inner: __captured_impl::__SearchCache }
        };
        classify_source_body(&coupled, &[], &[]).expect("coupled body is classified");
        let mut changed_documentation = coupled.clone();
        let syn::Item::Impl(marker) = &mut changed_documentation.items[2] else {
            panic!("coupled marker impl must be present");
        };
        let syn::ImplItem::Fn(initializer) = &mut marker.items[0] else {
            panic!("coupled initialization wrapper must be present");
        };
        initializer.attrs[0] = syn::parse_quote!(#[doc = "different documentation"]);
        assert_eq!(
            classify_source_body(&changed_documentation, &[], &[]),
            Err(Refusal::UnsupportedSource)
        );
        let mut changed_signature = coupled.clone();
        let syn::Item::Impl(signature_marker) = &mut changed_signature.items[2] else {
            panic!("coupled marker impl must be present");
        };
        let syn::ImplItem::Fn(signature_initializer) = &mut signature_marker.items[0] else {
            panic!("coupled initialization wrapper must be present");
        };
        signature_initializer
            .sig
            .inputs
            .push(syn::parse_quote!(unexpected: bool));
        assert_eq!(
            classify_source_body(&changed_signature, &[], &[]),
            Err(Refusal::UnsupportedSource)
        );
        let mut helper_attribute = coupled.clone();
        let syn::Item::Mod(module) = &mut helper_attribute.items[1] else {
            panic!("coupled module must be present");
        };
        let (_, items) = module.content.as_mut().unwrap();
        let syn::Item::Fn(helper) = &mut items[3] else {
            panic!("coupled entry helper must be present");
        };
        helper
            .attrs
            .push(syn::parse_quote!(#[cfg_attr(all(), inline)]));
        assert_eq!(
            classify_source_body(&helper_attribute, &[], &[]),
            Err(Refusal::UnsupportedSource)
        );
        let mut field_attribute = coupled.clone();
        let syn::Item::Struct(cache) = &mut field_attribute.items[3] else {
            panic!("coupled wrapper cache must be present");
        };
        cache
            .fields
            .iter_mut()
            .next()
            .unwrap()
            .attrs
            .push(syn::parse_quote!(#[opaque_source_transform]));
        assert_eq!(
            classify_source_body(&field_attribute, &[], &[]),
            Err(Refusal::UnsupportedSource)
        );
        let mut altered_allow = coupled;
        let syn::Item::Mod(altered_module) = &mut altered_allow.items[1] else {
            panic!("coupled module must be present");
        };
        altered_module.attrs[1] = syn::parse_quote!(#[allow(dead_code)]);
        assert_eq!(
            classify_source_body(&altered_allow, &[], &[]),
            Err(Refusal::UnsupportedSource)
        );
    }

    fn assert_call_refusals(original: &syn::File) {
        let mut changed = original.clone();
        *root(&mut changed).block = syn::parse_quote!({ unknown(instance) });
        assert_eq!(
            classify_source_body(&changed, &[], &[]),
            Err(Refusal::UnclassifiedCall)
        );
        let receiver: syn::File = syn::parse_quote! {
            fn is_valid(instance: &ForeignValue) -> bool { instance.is_string() }
        };
        assert_eq!(
            classify_source_body(&receiver, &[], &[]),
            Err(Refusal::ReceiverMismatch)
        );
        let bounded: syn::File = syn::parse_quote! {
            fn is_valid(instance: &serde_json::Value) -> bool {
                match instance {
                    serde_json::Value::Array(arr) => arr.iter().all(|item| {
                        match item { serde_json::Value::String(_) => true, _ => false }
                    }),
                    _ => false,
                }
            }
        };
        let selected_result = classify_source_body(&bounded, &[], &[]);
        assert_eq!(
            selected_result
                .as_ref()
                .map(|operations| operations.traversal_measure("is_valid::arr")),
            Ok(Some(TraversalMeasure::ValuesAndKeys))
        );
        let selected = selected_result.unwrap();
        let mut iteration_sites = 0_usize;
        for function in selected.recipe().functions.values() {
            super::model::walk(&function.body, &mut |op| {
                if let super::model::Kind::Iterate {
                    callee,
                    stop,
                    none_on_exhaustion,
                    bound,
                    parameters,
                    ..
                } = &op.kind
                {
                    iteration_sites = iteration_sites.checked_add(1).unwrap();
                    assert_eq!(callee, "Iterator::all");
                    assert_eq!(*stop, super::model::StopRule::FirstFalseOrExhaustion);
                    assert!(*none_on_exhaustion);
                    assert_eq!(bound.collection.ty, super::model::Ty::Array);
                    assert!(bound.collection.borrowed);
                    assert_eq!(bound.element, super::model::Ty::Value);
                    assert_eq!(parameters.len(), 1);
                    assert!(parameters[0].borrowed);
                }
                Ok(())
            })
            .unwrap();
        }
        assert_eq!(iteration_sites, 1);
        let shadowed: syn::File = syn::parse_quote! {
            fn is_valid(instance: &serde_json::Value) -> bool {
                let is_branch_valid_0 = false;
                is_branch_valid_0(instance)
            }
            fn is_branch_valid_0(instance: &serde_json::Value) -> bool { true }
        };
        assert_eq!(
            classify_source_body(&shadowed, &[], &[]),
            Err(Refusal::UnknownCallback)
        );
        let unbounded: syn::File = syn::parse_quote! {
            fn is_valid(instance: &serde_json::Value) -> bool {
                loop { if instance.is_string() { return true; } }
            }
        };
        assert_eq!(
            classify_source_body(&unbounded, &[], &[]),
            Err(Refusal::UnboundedTraversal)
        );
        *root(&mut changed).block = syn::parse_quote!({ is_valid(instance) });
        assert_eq!(
            classify_source_body(&changed, &[], &[]),
            Err(Refusal::MissingDecreasingMeasure)
        );
    }

    #[test]
    fn changed_branch_multiplicity_changes_the_recipe() {
        let original = body();
        let before_result = classify_source_body(&original, &[], &[]);
        assert_eq!(
            before_result
                .as_ref()
                .map(|operations| operations.calls.get("is_branch_valid_0")),
            Ok(Some(&1))
        );
        let before = before_result.unwrap();
        let mut changed = original.clone();
        *root(&mut changed).block =
            syn::parse_quote!({ is_branch_valid_0(instance) && is_branch_valid_0(instance) });
        let after_result = classify_source_body(&changed, &[], &[]);
        assert_eq!(
            after_result
                .as_ref()
                .map(|operations| operations.calls.get("is_branch_valid_0")),
            Ok(Some(&2))
        );
        let after = after_result.unwrap();
        assert_ne!(before.calls, after.calls);
        assert_ne!(before.recipe(), after.recipe());
    }

    #[test]
    fn deep_boolean_source_preserves_every_occurrence() {
        let mut source: syn::File = syn::parse_quote! {
            fn is_valid(instance: &serde_json::Value) -> bool { first(instance) }
            fn first(instance: &serde_json::Value) -> bool {
                match instance { serde_json::Value::String(_) => true, _ => false }
            }
            fn second(instance: &serde_json::Value) -> bool {
                match instance { serde_json::Value::Bool(_) => true, _ => false }
            }
        };
        let before = classify_source_body(&source, &[], &[]);
        assert_eq!(
            before
                .as_ref()
                .map(|operations| operations.calls.get("first")),
            Ok(Some(&1))
        );
        drop(before);

        // Match the emitter's left fold, including both parentheses per join.
        // This is source-occurrence coverage, not actual-input execution credit.
        let mut expression: syn::Expr = syn::parse_quote!(first(instance));
        let mut expected_order = vec!["first".to_owned()];
        for ordinal in 1_usize..32 {
            let (next, name): (syn::Expr, &str) = if ordinal.is_multiple_of(2) {
                (syn::parse_quote!(first(instance)), "first")
            } else {
                (syn::parse_quote!(second(instance)), "second")
            };
            expression = syn::parse_quote!((#expression) && (#next));
            expected_order.push(name.to_owned());
        }
        *root(&mut source).block = syn::parse_quote!({ #expression });
        let classified = classify_source_body(&source, &[], &[]);
        assert_eq!(
            classified
                .as_ref()
                .map(|operations| operations.calls.get("first")),
            Ok(Some(&16))
        );
        assert_eq!(
            classified
                .as_ref()
                .map(|operations| operations.calls.get("second")),
            Ok(Some(&16))
        );
        assert_eq!(
            classified
                .as_ref()
                .map(|operations| operations.ledger.scalar_comparisons),
            Ok(Some(32))
        );
        let operations = classified.unwrap();
        let recipe = operations.recipe();
        assert_eq!(recipe.roots.len(), 1);
        let root_id = *recipe.roots.first().unwrap();
        let function = &recipe.functions[&root_id];
        let mut actual_order = Vec::new();
        let mut sites = BTreeSet::new();
        let mut conjunctions = 0_usize;
        super::model::walk(&function.body, &mut |op| {
            assert_eq!(op.site.function, root_id);
            match &op.kind {
                super::model::Kind::Call { target, .. } => {
                    actual_order.push(recipe.functions[target].identity.clone());
                    assert!(sites.insert(op.site.lexical.clone()));
                }
                super::model::Kind::ShortCircuit(junction, operands) => {
                    assert_eq!(*junction, super::model::Junction::And);
                    assert_eq!(operands.len(), 2);
                    conjunctions += 1;
                }
                super::model::Kind::Value(_)
                | super::model::Kind::Scope { .. }
                | super::model::Kind::Bind { .. }
                | super::model::Kind::Evaluate(..)
                | super::model::Kind::ScalarTest(..)
                | super::model::Kind::Choice { .. }
                | super::model::Kind::Primitive { .. }
                | super::model::Kind::Service(_)
                | super::model::Kind::Iterate { .. }
                | super::model::Kind::Callback { .. }
                | super::model::Kind::Construct { .. }
                | super::model::Kind::Exit(..) => {}
            }
            Ok(())
        })
        .unwrap();
        assert_eq!(actual_order, expected_order);
        assert_eq!(sites.len(), 32);
        assert_eq!(conjunctions, 31);
        drop(operations);
        drop(source);
    }

    #[test]
    fn non_regex_declaration_has_a_nonempty_closure() {
        let operations = classify_source_body(&body(), &[], &[])
            .expect("non-regex type closure must be classified");
        let ledger = operations.ledger;
        assert!(ledger.source_visits.is_some_and(|count| count > 0));
        assert!(ledger.control_visits.is_some_and(|count| count > 0));
        assert_eq!(ledger.scalar_comparisons, Some(1));
        assert_eq!(ledger.iterator_visits, Some(0));
        assert_eq!(ledger.map_visits, Some(0));
        assert_eq!(ledger.property_visits, Some(0));
        assert_eq!(ledger.scanned_bytes, Some(0));
        assert_eq!(ledger.copied_bytes, Some(0));
        assert_eq!(ledger.equality_visits, Some(0));
        assert_eq!(ledger.uniqueness_visits, Some(0));
        assert_eq!(ledger.construction_visits, Some(0));
        assert_eq!(ledger.relocated_bytes, Some(0));
        assert_eq!(ledger.cleanup_visits, Some(0));
        assert_eq!(ledger.search_transitions, Some(0));
        assert_nested_decisions_remain_unproved();
        assert_owned_cleanup_remains_required();
        assert_guard_prefix_is_retained();
        assert_simple_pattern_events();
        assert_guarded_pattern_events();
    }

    fn assert_guarded_pattern_events() {
        let cases: [(syn::File, [u64; 3]); 2] = [
            (
                syn::parse_quote! {
                    fn is_valid(instance: &serde_json::Value) -> bool {
                        match instance {
                            serde_json::Value::String(_) if false => true,
                            _ => false,
                        }
                    }
                },
                [6, 2, 1],
            ),
            (
                syn::parse_quote! {
                    fn is_valid(instance: &serde_json::Value) -> bool {
                        match instance {
                            serde_json::Value::String(_) if false => true,
                            serde_json::Value::String(_) if true => false,
                            _ => true,
                        }
                    }
                },
                [7, 4, 2],
            ),
        ];
        let mut checked = 0_usize;
        for (syntax, expected) in cases {
            let classified = classify_source_body(&syntax, &[], &[]).unwrap();
            let ledger = classified.ledger;
            assert_eq!(
                [
                    ledger.source_visits,
                    ledger.control_visits,
                    ledger.scalar_comparisons
                ],
                expected.map(Some),
            );
            checked = checked.checked_add(1).unwrap();
        }
        assert_eq!(checked, 2);
    }

    fn simple_pattern_event_cases() -> [(syn::File, [u64; 3]); 5] {
        [
            (
                syn::parse_quote! {
                    fn is_valid(instance: &serde_json::Value) -> bool {
                        match instance {
                            serde_json::Value::String(_) => true,
                            _ => false,
                        }
                    }
                },
                [5, 1, 1],
            ),
            (
                syn::parse_quote! {
                    fn is_valid(instance: &serde_json::Value) -> bool {
                        match instance {
                            serde_json::Value::String(_) => true,
                            serde_json::Value::Bool(_) => true,
                            _ => false,
                        }
                    }
                },
                [5, 2, 2],
            ),
            (
                syn::parse_quote! {
                    fn is_valid(instance: &serde_json::Value) -> bool {
                        match instance {
                            serde_json::Value::String(_) => true,
                            serde_json::Value::Bool(_) => true,
                            serde_json::Value::Null => true,
                            _ => false,
                        }
                    }
                },
                [5, 3, 3],
            ),
            (
                syn::parse_quote! {
                    fn is_valid(instance: &serde_json::Value) -> bool {
                        match instance {
                            serde_json::Value::String(_) | serde_json::Value::Bool(_) => true,
                            _ => false,
                        }
                    }
                },
                [5, 2, 2],
            ),
            (
                syn::parse_quote! {
                    fn is_valid(instance: &serde_json::Value) -> bool {
                        match instance {
                            serde_json::Value::String(_)
                                | serde_json::Value::Bool(_)
                                | serde_json::Value::Null => true,
                            _ => false,
                        }
                    }
                },
                [5, 3, 3],
            ),
        ]
    }

    fn assert_simple_pattern_events() {
        let cases = simple_pattern_event_cases();
        assert_eq!(cases.len(), 5);
        let mut checked = 0_usize;
        for (syntax, expected) in cases {
            let classified = classify_source_body(&syntax, &[], &[]).unwrap();
            let recipe = classified.recipe();
            assert_eq!(recipe.roots.len(), 1);
            assert_eq!(recipe.functions.len(), 1);
            assert!(recipe.initialization.is_empty());
            assert!(classified.required_lemmas.is_empty());
            let ledger = classified.ledger;
            assert_eq!(
                [
                    ledger.source_visits,
                    ledger.control_visits,
                    ledger.scalar_comparisons
                ],
                expected.map(Some),
            );
            checked = checked.checked_add(1).unwrap();
        }
        assert_eq!(checked, 5);
    }

    fn assert_nested_decisions_remain_unproved() {
        let nested_bool: syn::File = syn::parse_quote! {
            fn is_valid(instance: &serde_json::Value) -> bool {
                match instance {
                    serde_json::Value::Bool(true) => true,
                    _ => false,
                }
            }
        };
        let nested_some: syn::File = syn::parse_quote! {
            fn is_valid(instance: &Option<serde_json::Value>) -> bool {
                match instance {
                    Some(serde_json::Value::Bool(true)) => true,
                    _ => false,
                }
            }
        };
        for nested in [nested_bool, nested_some] {
            let classified = classify_source_body(&nested, &[], &[]);
            assert_eq!(
                classified
                    .as_ref()
                    .map(|operations| operations.ledger.scalar_comparisons),
                Ok(None)
            );
            assert_eq!(
                classified
                    .as_ref()
                    .map(|operations| operations.ledger.source_visits),
                Ok(None)
            );
        }
    }

    fn assert_owned_cleanup_remains_required() {
        let owned: syn::File = syn::parse_quote! {
            fn is_valid(value: String) -> bool { true }
        };
        let classified = classify_source_body(&owned, &[], &[])
            .expect("owned parameter must retain cleanup obligation");
        assert!(classified.required_lemmas.contains(&Primitive::Cleanup));
        assert_eq!(classified.ledger.cleanup_visits, None);
        assert_eq!(classified.recipe().roots.len(), 1);
    }

    fn assert_guard_prefix_is_retained() {
        let guarded: syn::File = syn::parse_quote! {
            fn is_valid(instance: &serde_json::Value) -> bool {
                match instance {
                    serde_json::Value::String(_) if false => true,
                    serde_json::Value::String(_) if true => false,
                    _ => true,
                }
            }
        };
        let classified = classify_source_body(&guarded, &[], &[])
            .expect("guard prefix must be retained, not maxed away");
        assert_eq!(classified.ledger.control_visits, Some(4));
        assert_eq!(classified.ledger.scalar_comparisons, Some(2));
        let mut guards = 0_usize;
        let mut booleans = BTreeSet::new();
        for function in classified.recipe().functions.values() {
            super::model::walk(&function.body, &mut |op| {
                if let super::model::Kind::Choice { arms, .. } = &op.kind {
                    guards = guards
                        .checked_add(arms.iter().filter(|arm| arm.guard.is_some()).count())
                        .unwrap();
                }
                if let super::model::Kind::Value(super::model::Atom::Bool(value)) = &op.kind {
                    booleans.insert(*value);
                }
                Ok(())
            })
            .unwrap();
        }
        assert_eq!(guards, 2);
        assert_eq!(booleans, BTreeSet::from([false, true]));
    }

    fn assert_current_uuid_source(original: &syn::ItemFn) {
        let mut published = original.clone();
        published.vis = syn::parse_quote!(pub(super));
        let source: syn::File = syn::parse_quote! {
            mod formats { #published }
        };
        let inspected =
            super::inspect_current_formats(source.to_token_stream().to_string().as_bytes())
                .unwrap();
        assert_eq!(inspected.uuid.as_ref().map(|_profile| ()), Ok(()));
        assert_eq!(
            inspected
                .functions
                .keys()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["formats::uuid"]
        );
        let uuid_calls = &inspected.functions["formats::uuid"];
        assert_eq!(uuid_calls.len(), 7);
        assert_eq!(
            uuid_calls
                .iter()
                .map(|call| call.callee.as_str())
                .collect::<Vec<_>>(),
            [
                "any",
                "bytes",
                "is_ascii_uppercase",
                "is_ok",
                "uuid_simd :: parse_hyphenated",
                "as_bytes",
                "as_out"
            ]
        );
        let read = |candidate: &syn::File| {
            super::current_uuid_primitive(candidate.to_token_stream().to_string().as_bytes())
                .map(|profile| profile.source_sha256)
        };
        assert_eq!(read(&source), Ok(fingerprint(original)));
        let mut checked = 0_usize;
        for mutation in [
            "module",
            "duplicate-module",
            "function",
            "duplicate-function",
            "visibility",
            "cfg",
            "body",
        ] {
            let mut changed = source.clone();
            mutate_uuid_source(&mut changed, mutation);
            assert_ne!(
                changed.to_token_stream().to_string(),
                source.to_token_stream().to_string()
            );
            assert_eq!(
                read(&changed),
                Err(Refusal::PrimitiveSemanticsChanged),
                "{mutation}"
            );
            checked = checked.checked_add(1).unwrap();
        }
        assert_eq!(checked, 7);
        assert_format_call_scopes(&published);
    }

    fn hostname_lifecycle_fixture() -> syn::File {
        syn::parse_quote! {
            mod formats {
                pub(super) fn hostname(value: &str) -> bool {
                    value.len() < 256
                        && HOSTNAME_PATTERN.as_ref().is_some_and(|pattern| {
                            let mut cache = pattern.create_cache();
                            pattern
                                .search_half_with(
                                    &mut cache,
                                    &Input::new(value).earliest(true)
                                )
                                .is_some()
                        })
                }
            }
        }
    }

    fn change_hostname_lifecycle(source: &mut syn::File, mutation: &str) {
        let syn::Item::Mod(module) = source.items.first_mut().unwrap() else {
            panic!("hostname fixture module");
        };
        let (_, items) = module.content.as_mut().unwrap();
        let syn::Item::Fn(function) = items
            .iter_mut()
            .find(
                |item| matches!(item, syn::Item::Fn(function) if function.sig.ident == "hostname"),
            )
            .unwrap()
        else {
            panic!("hostname fixture function");
        };
        match mutation {
            "omitted-cache" => function.block = syn::parse_quote!({ true }),
            "unreleased-cache" => {
                function.block = syn::parse_quote!({
                    value.len() < 256
                        && HOSTNAME_PATTERN.as_ref().is_some_and(|pattern| {
                            let mut cache = pattern.create_cache();
                            let found = pattern
                                .search_half_with(&mut cache, &Input::new(value).earliest(true));
                            std::mem::forget(cache);
                            found.is_some()
                        })
                });
            }
            "different-cache" => {
                function.block = syn::parse_quote!({
                    value.len() < 256
                        && HOSTNAME_PATTERN.as_ref().is_some_and(|pattern| {
                            let mut cache = pattern.create_cache();
                            let mut other_cache = pattern.create_cache();
                            pattern
                                .search_half_with(
                                    &mut other_cache,
                                    &Input::new(value).earliest(true),
                                )
                                .is_some()
                        })
                });
            }
            _ => panic!("undeclared hostname lifecycle mutation"),
        }
    }

    #[test]
    fn hostname_callback_requires_a_fresh_local_cache_lifecycle() {
        let source = hostname_lifecycle_fixture();
        let bytes = source.to_token_stream().to_string();
        let lifecycle = super::current_hostname_cache_lifecycle(bytes.as_bytes()).unwrap();
        assert_eq!(
            lifecycle.release_scope(),
            super::HostnameCacheReleaseScope::IsSomeAndThenClosureExit
        );

        for mutation in ["omitted-cache", "unreleased-cache", "different-cache"] {
            let mut changed = source.clone();
            change_hostname_lifecycle(&mut changed, mutation);
            let changed_bytes = changed.to_token_stream().to_string();
            assert_ne!(changed_bytes, bytes, "{mutation}");
            assert_eq!(
                super::current_hostname_cache_lifecycle(changed_bytes.as_bytes()),
                Err(super::Refusal::PrimitiveSemanticsChanged),
                "{mutation}"
            );
        }
    }

    fn assert_format_call_scopes(uuid: &syn::ItemFn) {
        let syntax: syn::File = syn::parse_quote! {
            fn fake_forward(value: &str) -> bool { formats::uuid(value) }
            mod formats {
                #uuid
                static FAKE_FORMAT: std::sync::LazyLock<bool> =
                    std::sync::LazyLock::new(|| fake_initialize());
                fn fake_format(value: &str) -> bool {
                    fake_before(value) && fake_after(value)
                }
            }
        };
        let inspected =
            super::inspect_current_formats(syntax.to_token_stream().to_string().as_bytes())
                .unwrap();
        assert_eq!(inspected.uuid.as_ref().map(|_profile| ()), Ok(()));
        assert_eq!(
            inspected
                .functions
                .keys()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            [
                "fake_forward",
                "formats::FAKE_FORMAT::<initializer>",
                "formats::fake_format",
                "formats::uuid"
            ]
        );
        let forward = &inspected.functions["fake_forward"];
        assert_eq!(forward.len(), 1);
        assert_eq!(forward[0].callee, "formats :: uuid");
        let initializer = &inspected.functions["formats::FAKE_FORMAT::<initializer>"];
        assert_eq!(initializer.len(), 2);
        assert_eq!(initializer[0].callee, "std :: sync :: LazyLock :: new");
        assert_eq!(initializer[1].callee, "fake_initialize");
        let format = &inspected.functions["formats::fake_format"];
        assert_eq!(format.len(), 2);
        assert_eq!(
            format
                .iter()
                .map(|call| call.callee.as_str())
                .collect::<Vec<_>>(),
            ["fake_before", "fake_after"]
        );
    }

    fn mutate_uuid_source(source: &mut syn::File, mutation: &str) {
        if mutation == "duplicate-module" {
            source.items.push(source.items[0].clone());
            return;
        }
        let syn::Item::Mod(module) = source.items.first_mut().unwrap() else {
            panic!("owning formats fixture module");
        };
        if mutation == "module" {
            module.ident = syn::parse_quote!(other_formats);
            return;
        }
        let (_, items) = module.content.as_mut().unwrap();
        if mutation == "duplicate-function" {
            items.push(items[0].clone());
            return;
        }
        let syn::Item::Fn(function) = items.first_mut().unwrap() else {
            panic!("owning UUID fixture function");
        };
        match mutation {
            "function" => function.sig.ident = syn::parse_quote!(other_uuid),
            "visibility" => function.vis = syn::parse_quote!(pub(crate)),
            "cfg" => function.attrs.push(syn::parse_quote!(#[cfg(any())])),
            "body" => function.block = syn::parse_quote!({ true }),
            _ => panic!("undeclared source control"),
        }
    }

    #[test]
    fn changed_primitive_semantics_is_not_approved_by_rehashing() {
        let syntax: syn::File = syn::parse_quote! {
            fn is_valid(value: &str) -> bool { crate::schema::staging::formats::uuid(value) }
        };
        let original: syn::ItemFn = syn::parse_quote! {
            fn uuid(value: &str) -> bool {
                if value.bytes().any(|byte| byte.is_ascii_uppercase()) { return false; }
                let mut decoded = [0_u8; 16];
                uuid_simd::parse_hyphenated(value.as_bytes(), decoded.as_out()).is_ok()
            }
        };
        assert_current_uuid_source(&original);
        let mut primitive = PrimitiveSource {
            primitive: Primitive::UuidFormat,
            callee: "crate::schema::staging::formats::uuid",
            receiver: "str",
            source_sha256: fingerprint(&original),
            body: original,
        };
        assert_eq!(primitive.primitive, Primitive::UuidFormat);
        assert_eq!(primitive.callee, "crate::schema::staging::formats::uuid");
        assert_eq!(primitive.receiver, "str");
        let before_result = classify_source_body(&syntax, slice::from_ref(&primitive), &[]);
        assert_eq!(
            before_result
                .as_ref()
                .map(|operations| operations.required_lemmas.contains(&Primitive::UuidFormat)),
            Ok(true)
        );
        let before = before_result.unwrap();
        assert_eq!(before.ledger.scanned_bytes, None);
        let old_digest = primitive.source_sha256.clone();
        *primitive.body.block = syn::parse_quote!({
            if value.bytes().any(|byte| byte.is_ascii_lowercase()) {
                return false;
            }
            let mut decoded = [0_u8; 16];
            uuid_simd::parse_hyphenated(value.as_bytes(), decoded.as_out()).is_ok()
        });
        primitive.source_sha256 = fingerprint(&primitive.body);
        assert_ne!(primitive.source_sha256, old_digest);
        assert_eq!(
            classify_source_body(&syntax, &[primitive], &[]),
            Err(Refusal::PrimitiveSemanticsChanged)
        );
        assert_validation_forwarding_source();
    }

    fn assert_validation_forwarding_source() {
        let original: syn::ItemFn = syn::parse_quote! {
            #[cfg(not(target_arch = "wasm32"))]
            pub(super) fn validate_native(owner: &str, value: &Value) -> Option<bool> {
                generated::validate_native(owner, value)
            }
        };
        let source: syn::File = syn::parse_quote! {
            #original
            mod formats {}
        };
        let expected_call = super::source_syntax::OriginalCall {
            function: "validate_native".to_owned(),
            ordinal: 0,
            expression: "generated :: validate_native (owner , value)".to_owned(),
            callee: "generated :: validate_native".to_owned(),
            receiver: None,
            arguments: vec!["owner".to_owned(), "value".to_owned()],
        };
        let [syn::Stmt::Expr(expression, None)] = original.block.stmts.as_slice() else {
            panic!("fixture must contain the original tail call");
        };
        assert_eq!(
            expression.to_token_stream().to_string(),
            expected_call.expression
        );
        let inspect = |candidate: &syn::File| {
            let inspection =
                super::inspect_current_formats(candidate.to_token_stream().to_string().as_bytes())?;
            inspection.validation_forwarding
        };
        let mut observed = vec![("original", "positive", inspect(&source))];
        let mut expected = vec![("original", "positive", Ok(expected_call.clone()))];
        for mutation in [
            "missing-function",
            "duplicate-function",
            "cfg",
            "argument-swap",
            "owner-replacement",
            "value-replacement",
            "extra-call",
            "return-type",
            "body",
        ] {
            let mut changed = source.clone();
            assert_eq!(
                root(&mut changed).to_token_stream().to_string(),
                original.to_token_stream().to_string()
            );
            let before = inspect(&changed);
            change_validation_forwarding_fixture(&mut changed, mutation);
            assert_ne!(
                changed.to_token_stream().to_string(),
                source.to_token_stream().to_string(),
                "{mutation}"
            );
            let altered = inspect(&changed);
            match mutation {
                "missing-function" => changed.items.insert(0, syn::Item::Fn(original.clone())),
                "duplicate-function" => {
                    assert_eq!(changed.items.len(), 3);
                    let duplicate = changed.items.remove(1);
                    assert_eq!(
                        duplicate.to_token_stream().to_string(),
                        original.to_token_stream().to_string()
                    );
                }
                _ => *root(&mut changed) = original.clone(),
            }
            assert_eq!(
                changed.to_token_stream().to_string(),
                source.to_token_stream().to_string(),
                "{mutation} restored"
            );
            observed.extend([
                (mutation, "before", before),
                (mutation, "changed", altered),
                (mutation, "restored", inspect(&changed)),
            ]);
            expected.extend([
                (mutation, "before", Ok(expected_call.clone())),
                (mutation, "changed", Err(Refusal::PrimitiveSemanticsChanged)),
                (mutation, "restored", Ok(expected_call.clone())),
            ]);
        }
        assert_eq!(
            observed, expected,
            "forwarding is original call DATA, not proof"
        );
    }

    fn change_validation_forwarding_fixture(source: &mut syn::File, mutation: &str) {
        assert_eq!(source.items.len(), 2);
        if mutation == "missing-function" {
            source.items.remove(0);
            return;
        }
        if mutation == "duplicate-function" {
            let duplicate = source.items.first().unwrap().clone();
            source.items.insert(1, duplicate);
            return;
        }
        let function = root(source);
        match mutation {
            "cfg" => {
                function.attrs = vec![syn::parse_quote!(#[cfg(target_arch = "wasm32")])];
            }
            "argument-swap" => {
                function.block = syn::parse_quote!({ generated::validate_native(value, owner) });
            }
            "owner-replacement" => {
                function.block =
                    syn::parse_quote!({ generated::validate_native("fake-owner", value) });
            }
            "value-replacement" => {
                function.block =
                    syn::parse_quote!({ generated::validate_native(owner, &Value::Null) });
            }
            "extra-call" => {
                function.block = syn::parse_quote!({
                    fake_runtime();
                    generated::validate_native(owner, value)
                });
            }
            "return-type" => function.sig.output = syn::parse_quote!(-> bool),
            "body" => function.block = syn::parse_quote!({ None }),
            _ => panic!("undeclared forwarding source control"),
        }
    }

    #[test]
    fn expiry_binding_is_explicit() {
        let syntax: syn::File = syn::parse_quote! {
            fn is_valid(expired: &mut dyn FnMut() -> bool) -> bool { !expired() }
        };
        let clock = binding(ExternalService::Clock);
        let operations_result = classify_source_body(&syntax, &[], slice::from_ref(&clock));
        assert_eq!(
            operations_result.as_ref().map(|operations| operations
                .services
                .first()
                .map(|service| service.invocations)),
            Ok(Some(1))
        );
        let operations = operations_result.unwrap();
        assert_eq!(operations.services[0].binding, clock);
        assert_eq!(operations.services[0].invocations, 1);
        assert_eq!(
            classify_source_body(&syntax, &[], &[]),
            Err(Refusal::MissingServiceBinding(ExternalService::Clock))
        );
    }

    #[test]
    fn unknown_callback_is_not_a_free_source_edge() {
        let clock = binding(ExternalService::Clock);
        let known: syn::File = syn::parse_quote! {
            fn is_valid(expired: &mut dyn FnMut() -> bool) -> bool { !expired() }
        };
        classify_source_body(&known, &[], slice::from_ref(&clock))
            .expect("known callback is classified");
        let unknown: syn::File = syn::parse_quote! {
            fn is_valid(other: &mut dyn FnMut() -> bool) -> bool { !other() }
        };
        assert_eq!(
            classify_source_body(&unknown, &[], &[clock]),
            Err(Refusal::UnknownCallback)
        );
    }

    #[test]
    fn new_nested_literal_owner_requires_a_supported_proof() {
        classify_source_body(&body(), &[], &[]).expect("original body is classified");
        let nested: syn::File = syn::parse_quote! {
            fn is_valid(matcher: &aho_corasick::AhoCorasick, haystack: &[u8]) -> bool {
                matcher.find(haystack).is_some()
            }
        };
        assert_eq!(
            classify_source_body(&nested, &[], &[]),
            Err(Refusal::UnsupportedNestedLiteralOwner)
        );
    }

    #[test]
    fn cold_entropy_has_exact_identity_lifetime_and_nonfree_obligations() {
        let syntax: syn::File = syn::parse_quote! {
            fn new_search_cache() -> (StateMap, StateMap) {
                (std::collections::HashMap::new(), std::collections::HashMap::new())
            }
        };
        let constructor: syn::ItemFn = syn::parse_quote! {
            fn new() -> HashMap<K, V, RandomState> { Default::default() }
        };
        let primitive = PrimitiveSource {
            primitive: Primitive::StateMapConstruction,
            callee: "std::collections::HashMap::new",
            receiver: "std::collections::HashMap",
            source_sha256: fingerprint(&constructor),
            body: constructor,
        };
        assert_eq!(primitive.primitive, Primitive::StateMapConstruction);
        let entropy = binding(ExternalService::HostEntropy);
        let operations_result = classify_source_body(
            &syntax,
            slice::from_ref(&primitive),
            slice::from_ref(&entropy),
        );
        assert_eq!(
            operations_result.as_ref().map(|operations| operations
                .required_lemmas
                .contains(&Primitive::StateMapConstruction)),
            Ok(true)
        );
        let operations = operations_result.unwrap();
        assert_eq!(operations.ledger.construction_visits, None);
        assert_eq!(operations.ledger.cleanup_visits, None);
        let requirement = &operations.services[0];
        assert_eq!(requirement.binding.service, ExternalService::HostEntropy);
        assert_eq!(requirement.binding.entry, ENTROPY_ENTRY);
        assert_eq!(requirement.binding.receiver, "std::hash::RandomState");
        assert_eq!(requirement.invocations, 2);
        assert_eq!(
            requirement.binding.retained,
            RetainedScope::ThreadAndProcess
        );
        assert_eq!(
            requirement.binding.temporary,
            TemporaryScope::CacheConstruction
        );
        assert_eq!(requirement.binding.required_facts, entropy.required_facts);
        assert!(
            requirement
                .binding
                .required_facts
                .contains(&ServiceFact::ThreadMultiplicity)
        );
        assert!(
            requirement
                .binding
                .required_facts
                .contains(&ServiceFact::ProcessRetainedState)
        );
        assert_entropy_refusals(&syntax, &primitive, &entropy);
    }

    fn assert_entropy_refusals(
        syntax: &syn::File,
        primitive: &PrimitiveSource,
        entropy: &ServiceBinding,
    ) {
        assert_eq!(
            classify_source_body(syntax, slice::from_ref(primitive), &[]),
            Err(Refusal::MissingServiceBinding(ExternalService::HostEntropy))
        );
        let mut changed_entry = entropy.clone();
        changed_entry.entry = "std::sys::random::hashmap_random_keys";
        assert_eq!(
            classify_source_body(syntax, slice::from_ref(primitive), &[changed_entry]),
            Err(Refusal::ServiceIdentity(ExternalService::HostEntropy))
        );
        let mut changed_thread = entropy.clone();
        changed_thread.retained = RetainedScope::Thread;
        assert_eq!(
            classify_source_body(syntax, slice::from_ref(primitive), &[changed_thread]),
            Err(Refusal::ServiceLifetime(ExternalService::HostEntropy))
        );
        let mut changed_caller = entropy.clone();
        changed_caller.retained = RetainedScope::Caller;
        assert_eq!(
            classify_source_body(syntax, slice::from_ref(primitive), &[changed_caller]),
            Err(Refusal::ServiceLifetime(ExternalService::HostEntropy))
        );
        let mut changed_temporary = entropy.clone();
        changed_temporary.temporary = TemporaryScope::OutsideCache;
        assert_eq!(
            classify_source_body(syntax, slice::from_ref(primitive), &[changed_temporary]),
            Err(Refusal::ServiceLifetime(ExternalService::HostEntropy))
        );
        for fact in [
            ServiceFact::Work,
            ServiceFact::TemporaryStorage,
            ServiceFact::RetainedState,
            ServiceFact::Stack,
            ServiceFact::ThreadMultiplicity,
            ServiceFact::ProcessRetainedState,
        ] {
            let mut changed = entropy.clone();
            assert!(changed.required_facts.remove(&fact));
            assert_eq!(
                classify_source_body(syntax, slice::from_ref(primitive), &[changed]),
                Err(Refusal::MissingServiceFact(
                    ExternalService::HostEntropy,
                    fact
                ))
            );
        }
    }
}
