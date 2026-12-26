//! Own-source test DATA only; snapshots do not bind a dependency premise.

use super::{Roots, ScalarData, SchemaInputLimits, SourceData, SourceUnit, derive_scalar_sources};
use crate::schema_residency::read_regular;
use crate::schema_validation::work::context::check_sources;
use crate::schema_validation::work::{
    BUDGET, ContextSources, DISPATCH_GENERATOR, EXCHANGE_LIMITS, EXCHANGE_RUN, EXCHANGE_SCHEMA,
    EXCHANGE_SPLIT, FORMATS, INPUT, JSON_FIELD, JSON_SIZE, NATIVE,
};
use quote::ToTokens as _;
use sha2::{Digest as _, Sha256};
use std::path::Path;
use std::str::from_utf8;

pub(super) const SOURCES: [(SourceUnit, &str); 3] = [
    (
        SourceUnit::Native,
        "crates/auctioneer-provider/src/schema/native.rs",
    ),
    (
        SourceUnit::Input,
        "crates/auctioneer-provider/src/schema/input.rs",
    ),
    (
        SourceUnit::JsonSize,
        "crates/auctioneer-runtime/src/json_size.rs",
    ),
];

pub(super) fn digest(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

pub(in crate::schema_validation::work) fn fixture() -> (ScalarData, SchemaInputLimits) {
    let roots = Roots {
        workspace: Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("workspace")
            .to_owned(),
    };
    let mut sources = Vec::new();
    for (unit, relative) in SOURCES {
        let path = roots.workspace.join(relative);
        let before = read_regular(&path).expect("existing bounded regular source reader");
        let after = read_regular(&path).expect("existing bounded regular source reread");
        assert_eq!(before, after);
        sources.push(SourceData {
            unit,
            path,
            sha256: digest(&before),
            before,
            after,
        });
    }
    (ScalarData { roots, sources }, native_limits())
}

fn native_limits() -> SchemaInputLimits {
    let sources = ContextSources {
        native: NATIVE,
        budget: BUDGET,
        input: INPUT,
        json_size: JSON_SIZE,
        json_field: JSON_FIELD,
        exchange_schema: EXCHANGE_SCHEMA,
        exchange_run: EXCHANGE_RUN,
        exchange_split: EXCHANGE_SPLIT,
        exchange_limits: EXCHANGE_LIMITS,
        dispatch_generator: DISPATCH_GENERATOR,
        formats: FORMATS,
    };
    let limits = check_sources(&sources).expect("existing source-only recipes");
    assert_eq!(limits.serialized_bytes, 0x0001_0000);
    assert_eq!(limits.nodes, 4_096);
    assert_eq!(limits.depth, 32);
    limits
}

pub(super) fn syntax(bytes: &[u8]) -> syn::File {
    syn::parse_file(from_utf8(bytes).unwrap()).unwrap()
}

pub(super) fn row(data: &ScalarData, unit: SourceUnit) -> &SourceData {
    let matching: Vec<_> = data
        .sources
        .iter()
        .filter(|source| source.unit == unit)
        .collect();
    assert_eq!(matching.len(), 1);
    matching.first().copied().unwrap()
}

pub(super) fn implementation_body<'a>(
    file: &'a mut syn::File,
    owner: &syn::Type,
    method: &str,
) -> &'a mut syn::Block {
    let mut matching = Vec::new();
    for item in &mut file.items {
        if let syn::Item::Impl(implementation) = item
            && implementation.self_ty.to_token_stream().to_string()
                == owner.to_token_stream().to_string()
        {
            for member in &mut implementation.items {
                if let syn::ImplItem::Fn(function) = member
                    && function.sig.ident == method
                {
                    matching.push(&mut function.block);
                }
            }
        }
    }
    assert_eq!(matching.len(), 1, "one concrete impl method: {method}");
    matching.pop().unwrap()
}

pub(super) fn changed(
    data: &ScalarData,
    unit: SourceUnit,
    edit: impl FnOnce(&mut syn::File),
) -> ScalarData {
    let mut updated = data.clone();
    let source = updated
        .sources
        .iter_mut()
        .find(|source| source.unit == unit)
        .unwrap();
    let original = source.before.clone();
    let mut file = syntax(&source.before);
    edit(&mut file);
    source.before = file.to_token_stream().to_string().into_bytes();
    source.after.clone_from(&source.before);
    source.sha256 = digest(&source.before);
    assert_ne!(source.before, original);
    assert_eq!(source.before, source.after);
    assert_eq!(source.sha256, digest(&source.before));
    updated
}

// These mutators create explicit synthetic DATA controls. They do not reread
// sources, claim an authenticated source window or construct an artifact fact.
pub(in crate::schema_validation::work) fn units() -> [SourceUnit; 3] {
    SOURCES.map(|(unit, _)| unit)
}

pub(in crate::schema_validation::work) fn assert_pristine(
    data: &ScalarData,
    limits: SchemaInputLimits,
) {
    assert_eq!(data.sources.len(), 3);
    for (unit, expected) in [
        (SourceUnit::Native, NATIVE),
        (SourceUnit::Input, INPUT),
        (SourceUnit::JsonSize, JSON_SIZE),
    ] {
        let source = row(data, unit);
        assert_eq!(source.before, expected);
        assert_eq!(source.before, source.after);
        assert_eq!(source.sha256, digest(&source.before));
    }
    let result = derive_scalar_sources(data, limits, 0);
    assert_eq!(result.as_ref().map(|_| ()), Ok(()));
    let contract = result.unwrap();
    assert_eq!(contract.raw_utf8_with_quotes_upper, 0);
    assert_eq!(contract.writes_per_nonempty_request_upper, 1);
    assert_eq!(contract.writes_per_empty_request_upper, 0);
    assert_eq!(contract.interrupted_retries_upper, 0);
    assert_eq!(contract.dependency_premise_binding, None);
    assert_eq!(
        contract.unresolved,
        [
            "S1/S2 actual dependency identity/features/call-profile join",
            "S1/S2 serializer/formatter work and writer-invocation effects",
            "std Write provided-method request protocol binding",
            "caller-owned map height/navigation",
            "ordinary error/unwind cleanup",
            "whole-operation dependency stack facts",
        ]
    );
}

pub(in crate::schema_validation::work) fn different_input_bytes(
    data: &ScalarData,
    unit: SourceUnit,
) -> ScalarData {
    let original = row(data, unit);
    assert_eq!(original.before, original.after);
    let mut updated = data.clone();
    let source = updated
        .sources
        .iter_mut()
        .find(|source| source.unit == unit)
        .unwrap();
    source.before.push(b' ');
    source.after.clone_from(&source.before);
    source.sha256 = digest(&source.before);
    assert_eq!(source.path, original.path);
    assert_ne!(source.before, original.before);
    assert_eq!(source.before, source.after);
    assert_eq!(source.sha256, digest(&source.before));
    assert_ne!(source.sha256, original.sha256);
    assert_eq!(
        syntax(&source.before).to_token_stream().to_string(),
        syntax(&original.before).to_token_stream().to_string()
    );
    updated
}

pub(in crate::schema_validation::work) fn without_source(
    data: &ScalarData,
    unit: SourceUnit,
) -> ScalarData {
    let original = row(data, unit);
    let mut updated = data.clone();
    let position = updated
        .sources
        .iter()
        .position(|source| source.unit == unit)
        .unwrap();
    assert_eq!(updated.sources.remove(position), *original);
    assert_eq!(
        updated.sources.len().checked_add(1),
        Some(data.sources.len())
    );
    updated
}

pub(in crate::schema_validation::work) fn duplicate_source(
    data: &ScalarData,
    unit: SourceUnit,
) -> ScalarData {
    let original = row(data, unit).clone();
    let mut updated = data.clone();
    updated.sources.push(original);
    assert_eq!(
        updated.sources.len(),
        data.sources.len().checked_add(1).unwrap()
    );
    updated
}

pub(in crate::schema_validation::work) fn changed_record(
    data: &ScalarData,
    unit: SourceUnit,
) -> ScalarData {
    let original = row(data, unit);
    assert_eq!(original.before, original.after);
    let mut updated = data.clone();
    let source = updated
        .sources
        .iter_mut()
        .find(|source| source.unit == unit)
        .unwrap();
    source.before.push(b' ');
    assert_eq!(source.after, original.after);
    assert_eq!(source.sha256, original.sha256);
    assert_ne!(source.before, source.after);
    updated
}

pub(in crate::schema_validation::work) fn wrong_path(
    data: &ScalarData,
    unit: SourceUnit,
) -> ScalarData {
    let original = row(data, unit);
    let mut updated = data.clone();
    let source = updated
        .sources
        .iter_mut()
        .find(|source| source.unit == unit)
        .unwrap();
    source.path.set_file_name("fake_wrong_scalar_source.rs");
    assert_ne!(source.path, original.path);
    assert_eq!(source.before, original.before);
    assert_eq!(source.after, original.after);
    assert_eq!(source.sha256, original.sha256);
    updated
}

pub(in crate::schema_validation::work) fn wrong_digest(
    data: &ScalarData,
    unit: SourceUnit,
) -> ScalarData {
    let original = row(data, unit);
    let mut updated = data.clone();
    let source = updated
        .sources
        .iter_mut()
        .find(|source| source.unit == unit)
        .unwrap();
    source.sha256.push('0');
    assert_eq!(source.path, original.path);
    assert_eq!(source.before, original.before);
    assert_eq!(source.after, original.after);
    assert_ne!(source.sha256, original.sha256);
    updated
}
