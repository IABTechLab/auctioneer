//! Own-type source support, not cleanup costs or common completeness.

mod current;
mod graph;
#[cfg(test)]
pub(super) mod manifest;
mod metadata;
mod retirement;
mod witness;
pub(super) use current::{Inspection, assert_current, inspect};
pub(super) use graph::Id;
pub(super) use retirement::{
    CallerBorrowedStorageOperands, CallerCoverageOperands, CallerStorageBound,
    CallerStorageClosure, CallerStorageRequirement, DefaultReleaseStorage, LastRelease,
    NominalRule, NormalRetirement, NormalRetirementRefusal, OwnedNormalRetirement,
    RequestedHeapReleaseEffect, Rule, SchemaFieldBindingRefusal, SchemaLifeEffect,
};

use super::handoff::SourceInputs;
use super::operations::source_syntax::{literal_root_doc, parse_file, tokens, without_docs};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum TypeSourceUnit {
    RequestModels,
    DeviceModels,
    InventoryModels,
    UserModels,
    RegsModels,
    SourceModels,
    ImpExtensions,
    MiscExtensions,
    RequestExtensions,
    Normalized,
    TypeModules,
    ExtensionModules,
    ResponseTypes,
}

const TYPE_PATHS: [(TypeSourceUnit, &str); 13] = [
    (
        TypeSourceUnit::RequestModels,
        "crates/auctioneer-openrtb/src/types/bid_request.rs",
    ),
    (
        TypeSourceUnit::DeviceModels,
        "crates/auctioneer-openrtb/src/types/device.rs",
    ),
    (
        TypeSourceUnit::InventoryModels,
        "crates/auctioneer-openrtb/src/types/inventory.rs",
    ),
    (
        TypeSourceUnit::UserModels,
        "crates/auctioneer-openrtb/src/types/user.rs",
    ),
    (
        TypeSourceUnit::RegsModels,
        "crates/auctioneer-openrtb/src/types/regs.rs",
    ),
    (
        TypeSourceUnit::SourceModels,
        "crates/auctioneer-openrtb/src/types/source.rs",
    ),
    (
        TypeSourceUnit::ImpExtensions,
        "crates/auctioneer-openrtb/src/ext/imp.rs",
    ),
    (
        TypeSourceUnit::MiscExtensions,
        "crates/auctioneer-openrtb/src/ext/misc.rs",
    ),
    (
        TypeSourceUnit::RequestExtensions,
        "crates/auctioneer-openrtb/src/ext/request_prebid.rs",
    ),
    (
        TypeSourceUnit::Normalized,
        "crates/auctioneer-openrtb/src/normalized.rs",
    ),
    (
        TypeSourceUnit::TypeModules,
        "crates/auctioneer-openrtb/src/types/mod.rs",
    ),
    (
        TypeSourceUnit::ExtensionModules,
        "crates/auctioneer-openrtb/src/ext/mod.rs",
    ),
    (
        TypeSourceUnit::ResponseTypes,
        "crates/auctioneer-exchange/src/response.rs",
    ),
];

pub(super) fn source_paths() -> &'static [(TypeSourceUnit, &'static str)] {
    &TYPE_PATHS
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Refusal {
    MissingSource(TypeSourceUnit),
    ParentShape,
}

pub(super) fn current_parent(inputs: &SourceInputs<'_>) -> Result<(), Refusal> {
    let path = source_paths()
        .iter()
        .find(|row| row.0 == TypeSourceUnit::Normalized)
        .map(|row| row.1)
        .ok_or(Refusal::MissingSource(TypeSourceUnit::Normalized))?;
    let (_, bytes, _) = inputs
        .source_record(path)
        .ok_or(Refusal::MissingSource(TypeSourceUnit::Normalized))?;
    check_parent(bytes)
}

fn check_parent(bytes: &[u8]) -> Result<(), Refusal> {
    let file = parse_file(bytes).map_err(|()| Refusal::ParentShape)?;
    if !file.attrs.iter().all(literal_root_doc) {
        return Err(Refusal::ParentShape);
    }
    parent_imports(&file)?;
    let mut definitions = Vec::new();
    let mut derefs = Vec::new();
    let mut owned = Vec::new();
    for item in &file.items {
        if let syn::Item::Struct(model) = item
            && model.ident == "NormalizedBidRequest"
        {
            let mut definition = model.clone();
            // Built-in lint expectations cannot change fields or cfg.
            definition
                .attrs
                .retain(|attr| !attr.path().is_ident("expect"));
            definitions.push(without_docs(syn::Item::Struct(definition)));
        }
        if let syn::Item::Impl(block) = item
            && parent_owner(block)
        {
            if block.trait_.is_some() {
                derefs.push(without_docs(item.clone()));
            } else {
                owned.push(owned_parent_impl(block));
            }
        }
    }
    let expected_definition: syn::Item = syn::parse_quote! {
        #[derive(Debug)]
        pub struct NormalizedBidRequest {
            pub(crate) inner: BidRequest,
            pub(crate) warnings: Vec<NonFatalWarning>,
        }
    };
    let expected_deref: syn::Item = syn::parse_quote! {
        impl Deref for NormalizedBidRequest {
            type Target = BidRequest;
            #[inline]
            fn deref(&self) -> &BidRequest { &self.inner }
        }
    };
    let expected_owned: syn::Item = syn::parse_quote! {
        impl NormalizedBidRequest {
            #[must_use]
            #[inline]
            pub fn into_inner(self) -> BidRequest { self.inner }
        }
    };
    if !single_item(&definitions, &expected_definition)
        || !single_item(&derefs, &expected_deref)
        || !single_item(&owned, &expected_owned)
    {
        return Err(Refusal::ParentShape);
    }
    Ok(())
}

fn parent_imports(file: &syn::File) -> Result<(), Refusal> {
    let expected: [syn::ItemUse; 2] = [
        syn::parse_quote!(
            use crate::types::bid_request::BidRequest;
        ),
        syn::parse_quote!(
            use std::ops::Deref;
        ),
    ];
    let actual = file
        .items
        .iter()
        .filter_map(|item| {
            if let syn::Item::Use(import) = item {
                Some(tokens(import))
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    if actual != expected.iter().map(tokens).collect::<Vec<_>>() {
        return Err(Refusal::ParentShape);
    }
    Ok(())
}

fn parent_owner(block: &syn::ItemImpl) -> bool {
    matches!(block.self_ty.as_ref(), syn::Type::Path(owner)
        if owner.qself.is_none() && owner.path.is_ident("NormalizedBidRequest"))
}

fn owned_parent_impl(block: &syn::ItemImpl) -> syn::Item {
    let mut selected = block.clone();
    // Unrelated accessors are not added to the priced caller census.
    selected.items.retain(
        |item| matches!(item, syn::ImplItem::Fn(method) if method.sig.ident == "into_inner"),
    );
    without_docs(syn::Item::Impl(selected))
}

fn single_item(actual: &[syn::Item], expected: &syn::Item) -> bool {
    matches!(actual, [item] if tokens(item) == tokens(expected))
}

#[cfg(test)]
mod tests {
    use super::{Refusal, check_parent};
    use crate::schema_validation::operations::source_syntax::{parse_file, tokens};

    const NORMALIZED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../auctioneer-openrtb/src/normalized.rs"
    ));

    #[derive(Clone, Copy, Debug)]
    enum Drift {
        DerefImport,
        RequestImport,
        ParentField,
        Target,
        ReturnType,
        DerefBody,
        OwnedBody,
        BorrowedReceiver,
        ConditionalParent,
    }

    fn parent_file() -> syn::File {
        parse_file(NORMALIZED.as_bytes()).unwrap()
    }

    fn parent_impl(file: &mut syn::File, deref: bool) -> &mut syn::ItemImpl {
        file.items
            .iter_mut()
            .find_map(|item| {
                let syn::Item::Impl(block) = item else {
                    return None;
                };
                let syn::Type::Path(owner) = block.self_ty.as_ref() else {
                    return None;
                };
                (owner.path.is_ident("NormalizedBidRequest") && block.trait_.is_some() == deref)
                    .then_some(block)
            })
            .unwrap()
    }

    fn function<'a>(block: &'a mut syn::ItemImpl, name: &str) -> &'a mut syn::ImplItemFn {
        block
            .items
            .iter_mut()
            .find_map(|item| {
                if let syn::ImplItem::Fn(method) = item
                    && method.sig.ident == name
                {
                    Some(method)
                } else {
                    None
                }
            })
            .unwrap()
    }

    fn alter(file: &mut syn::File, drift: Drift) {
        match drift {
            Drift::DerefImport | Drift::RequestImport => alter_import(file, drift),
            Drift::ParentField => {
                let parent = file
                    .items
                    .iter_mut()
                    .find_map(|item| {
                        if let syn::Item::Struct(model) = item
                            && model.ident == "NormalizedBidRequest"
                        {
                            Some(model)
                        } else {
                            None
                        }
                    })
                    .unwrap();
                let field = parent
                    .fields
                    .iter_mut()
                    .find(|field| field.ident.as_ref().is_some_and(|name| name == "inner"))
                    .unwrap();
                field.ty = syn::parse_quote!(Vec<BidRequest>);
            }
            Drift::Target => {
                let target = parent_impl(file, true)
                    .items
                    .iter_mut()
                    .find_map(|item| {
                        if let syn::ImplItem::Type(alias) = item
                            && alias.ident == "Target"
                        {
                            Some(alias)
                        } else {
                            None
                        }
                    })
                    .unwrap();
                target.ty = syn::parse_quote!(NonFatalWarning);
            }
            Drift::ReturnType => {
                function(parent_impl(file, true), "deref").sig.output =
                    syn::parse_quote!(-> &NonFatalWarning);
            }
            Drift::DerefBody => {
                function(parent_impl(file, true), "deref").block =
                    syn::parse_quote!({ panic!("fake_parent") });
            }
            Drift::OwnedBody => {
                function(parent_impl(file, false), "into_inner").block =
                    syn::parse_quote!({ self.inner.clone() });
            }
            Drift::BorrowedReceiver => {
                function(parent_impl(file, false), "into_inner").sig.inputs =
                    syn::parse_quote!(&self);
            }
            Drift::ConditionalParent => {
                parent_impl(file, true)
                    .attrs
                    .push(syn::parse_quote!(#[cfg(any())]));
            }
        }
    }

    fn alter_import(file: &mut syn::File, drift: Drift) {
        let (old, new): (syn::ItemUse, syn::ItemUse) = match drift {
            Drift::DerefImport => (
                syn::parse_quote!(
                    use std::ops::Deref;
                ),
                syn::parse_quote!(
                    use crate::fake_parent::Deref;
                ),
            ),
            Drift::RequestImport => (
                syn::parse_quote!(
                    use crate::types::bid_request::BidRequest;
                ),
                syn::parse_quote!(
                    use crate::fake_parent::BidRequest;
                ),
            ),
            Drift::ParentField
            | Drift::Target
            | Drift::ReturnType
            | Drift::DerefBody
            | Drift::OwnedBody
            | Drift::BorrowedReceiver
            | Drift::ConditionalParent => {
                panic!("not an import mutation")
            }
        };
        let slot = file
            .items
            .iter_mut()
            .find_map(|item| {
                if let syn::Item::Use(import) = item
                    && tokens(import) == tokens(&old)
                {
                    Some(import)
                } else {
                    None
                }
            })
            .unwrap();
        *slot = new;
    }

    #[test]
    fn normalized_parent_binding_refuses_each_semantic_drift() {
        let original = parent_file();
        assert_eq!(check_parent(tokens(&original).as_bytes()), Ok(()));
        let drifts = [
            Drift::DerefImport,
            Drift::RequestImport,
            Drift::ParentField,
            Drift::Target,
            Drift::ReturnType,
            Drift::DerefBody,
            Drift::OwnedBody,
            Drift::BorrowedReceiver,
            Drift::ConditionalParent,
        ];
        let mut outcomes = Vec::new();
        for drift in drifts {
            let mut changed = parent_file();
            alter(&mut changed, drift);
            let changed_bytes = tokens(&changed);
            assert_ne!(
                changed_bytes,
                tokens(&original),
                "mutation before-state: {drift:?}"
            );
            outcomes.push((drift, check_parent(changed_bytes.as_bytes())));
            assert_eq!(check_parent(tokens(&parent_file()).as_bytes()), Ok(()));
        }
        assert_eq!(outcomes.len(), 9);
        assert!(
            outcomes
                .iter()
                .all(|(_, result)| *result == Err(Refusal::ParentShape)),
            "normalized-parent correspondence controls failed: {outcomes:#?}"
        );
    }
}
