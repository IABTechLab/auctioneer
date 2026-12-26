//! Compiled wire-metadata agreement DATA, not destructor or resource evidence.
//!
//! The ownership graph remains authoritative. Parsed modules are supplied from
//! the existing source window because Graph does not retain serde attributes.
//! The current-source owner supplies `REQUEST` and direct `Imp::MODEL` inside
//! that window and retains the owned outcome. No additional source read occurs.

use super::graph::{self, Body, Graph, Id, SourceModule, Ty};
use crate::schema_validation::operations::source_syntax::{tokens, without_docs};
use auctioneer_openrtb::field_metadata::{Model, Storage};
use std::collections::{BTreeMap, BTreeSet};
use syn::ext::IdentExt as _;
use syn::punctuated::Punctuated;
use syn::token::Paren;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Refusal {
    Mismatch,
}

/// Cross-check only wire names, field order/flatten/storage/children and local
/// declaration identity. Each root pairs a resolved source Id with a compiled
/// entry point. Use `Model::same_declaration`, never `rust_name` or serialized `TypeId`.
/// Ownership-only nodes and forwarding layers must not become wire-model nodes.
pub(super) fn cross_check(
    graph: &Graph,
    sources: &[SourceModule<'_>],
    roots: &[(&Id, &Model)],
) -> Result<(), Refusal> {
    if roots.is_empty() {
        return Err(Refusal::Mismatch);
    }
    let mut agreement = Agreement {
        graph,
        sources,
        declarations: BTreeMap::new(),
        active: BTreeSet::new(),
    };
    let mut unique = BTreeSet::new();
    for (id, model) in roots {
        if !graph.roots.contains(id) || !unique.insert(*id) {
            return Err(Refusal::Mismatch);
        }
        agreement.model(id, model)?;
    }
    Ok(())
}

struct Agreement<'a, 'source> {
    graph: &'a Graph,
    sources: &'a [SourceModule<'source>],
    declarations: BTreeMap<Id, Model>,
    active: BTreeSet<Id>,
}

impl Agreement<'_, '_> {
    fn model(&mut self, id: &Id, model: &Model) -> Result<(), Refusal> {
        // Compiler-local identities corroborate repeated source declarations;
        // diagnostic labels are deliberately not part of this association.
        for (known, compiled) in &self.declarations {
            if (known == id) != compiled.same_declaration(model) {
                return Err(Refusal::Mismatch);
            }
        }
        self.declarations.insert(id.clone(), *model);
        if !self.active.insert(id.clone()) {
            return Err(Refusal::Mismatch);
        }
        let result = self.fields(id, model);
        self.active.remove(id);
        result
    }

    fn fields(&mut self, id: &Id, model: &Model) -> Result<(), Refusal> {
        let file = source_file(self.sources, id)?;
        let declaration = file
            .items
            .iter()
            .find_map(|item| {
                if let syn::Item::Struct(declaration) = item
                    && declaration.ident == id.name
                {
                    Some(declaration)
                } else {
                    None
                }
            })
            .ok_or(Refusal::Mismatch)?;
        let Some(Body::Struct(owned)) = self.graph.nodes.get(id) else {
            return Err(Refusal::Mismatch);
        };
        if !derived(&declaration.attrs)?
            || !id.arguments.is_empty()
            || !declaration.generics.params.is_empty()
            || declaration.generics.where_clause.is_some()
            || !matches!(declaration.fields, syn::Fields::Named(_))
            || object_name(declaration)? != model.wire_name
            || declaration.fields.len() != owned.len()
            || owned.len() != model.fields.len()
        {
            return Err(Refusal::Mismatch);
        }
        serde_options(&declaration.attrs, false)?;
        for ((field, own), compiled) in declaration.fields.iter().zip(owned).zip(model.fields) {
            let name = field.ident.as_ref().ok_or(Refusal::Mismatch)?;
            if *name != own.name {
                return Err(Refusal::Mismatch);
            }
            let (renamed, flattened) = serde_options(&field.attrs, true)?;
            let wire_name = if flattened {
                name.unraw().to_string()
            } else {
                renamed.unwrap_or_else(|| name.unraw().to_string())
            };
            let (storage, child) = self.projection(&own.ty, &mut BTreeSet::new())?;
            if wire_name != compiled.name
                || flattened != compiled.flattened
                || storage != compiled.storage
            {
                return Err(Refusal::Mismatch);
            }
            match (child, compiled.child) {
                (Some(descendant), Some(actual)) => self.model(&descendant, actual)?,
                (None, None) => {}
                _ => return Err(Refusal::Mismatch),
            }
        }
        Ok(())
    }

    fn projection(
        &self,
        ty: &Ty,
        path: &mut BTreeSet<Id>,
    ) -> Result<(Storage, Option<Id>), Refusal> {
        match ty {
            Ty::External(name, children) => match (*name, children.as_slice()) {
                ("serde_json::value::RawValue", []) => Ok((Storage::RawJson, None)),
                (
                    "serde_json::Map",
                    [
                        Ty::External("std::string::String", key),
                        Ty::External("serde_json::Value", value),
                    ],
                ) if key.is_empty() && value.is_empty() => Ok((Storage::JsonMap, None)),
                ("core::option::Option" | "std::vec::Vec" | "std::boxed::Box", [child]) => {
                    self.wrapped(child, path)
                }
                (
                    "std::collections::BTreeMap",
                    [Ty::External("std::string::String", key), value],
                ) if key.is_empty() => self.wrapped(value, path),
                (scalar_name, []) if scalar(scalar_name) => Ok((Storage::Typed, None)),
                _ => Err(Refusal::Mismatch),
            },
            Ty::Own(id) => {
                if !path.insert(id.clone()) {
                    return Err(Refusal::Mismatch);
                }
                let result = self.own_projection(id, path);
                path.remove(id);
                result
            }
            Ty::Parameter(_) => Err(Refusal::Mismatch),
        }
    }

    fn wrapped(&self, ty: &Ty, path: &mut BTreeSet<Id>) -> Result<(Storage, Option<Id>), Refusal> {
        let (storage, child) = self.projection(ty, path)?;
        Ok((
            if storage == Storage::RawJson {
                Storage::RawJson
            } else {
                Storage::Typed
            },
            child,
        ))
    }

    fn own_projection(
        &self,
        id: &Id,
        path: &mut BTreeSet<Id>,
    ) -> Result<(Storage, Option<Id>), Refusal> {
        let body = self.graph.nodes.get(id).ok_or(Refusal::Mismatch)?;
        if id.module == "auctioneer_openrtb::types::field" && id.name == "JsonField" {
            let [payload] = id.arguments.as_slice() else {
                return Err(Refusal::Mismatch);
            };
            let Body::Enum(variants) = body else {
                return Err(Refusal::Mismatch);
            };
            let [missing, null, value] = variants.as_slice() else {
                return Err(Refusal::Mismatch);
            };
            let [payload_field] = value.fields.as_slice() else {
                return Err(Refusal::Mismatch);
            };
            if missing.name != "Missing"
                || !missing.fields.is_empty()
                || null.name != "Null"
                || !null.fields.is_empty()
                || value.name != "Value"
                || payload_field.name != "0"
                || &payload_field.ty != payload
            {
                return Err(Refusal::Mismatch);
            }
            return self.wrapped(payload, path);
        }
        let file = source_file(self.sources, id)?;
        let declaration = file
            .items
            .iter()
            .find_map(|item| {
                if let syn::Item::Struct(declaration) = item
                    && declaration.ident == id.name
                {
                    return Some(&declaration.attrs);
                }
                if let syn::Item::Enum(declaration) = item
                    && declaration.ident == id.name
                {
                    return Some(&declaration.attrs);
                }
                None
            })
            .ok_or(Refusal::Mismatch)?;
        if derived(declaration)? {
            return Ok((Storage::Typed, Some(id.clone())));
        }
        let forwarding = manual_target(self.sources, id, file)?;
        if let Some(target) = forwarding {
            let required = Ty::External(
                "core::option::Option",
                vec![Ty::External(
                    "std::boxed::Box",
                    vec![Ty::Own(target.clone())],
                )],
            );
            if !matches!(body, Body::Struct(fields) if matches!(fields.as_slice(), [field] if field.ty == required))
            {
                return Err(Refusal::Mismatch);
            }
            self.projection(&Ty::Own(target), path)
        } else if matches!(body, Body::Enum(variants) if variants.iter().flat_map(|variant| &variant.fields).all(|field| matches!(&field.ty, Ty::External(name, children) if children.is_empty() && scalar(name))))
        {
            Ok((Storage::Typed, None))
        } else {
            Err(Refusal::Mismatch)
        }
    }
}

fn source_file<'a>(sources: &[SourceModule<'a>], id: &Id) -> Result<&'a syn::File, Refusal> {
    let mut files = sources.iter().filter(|source| source.module == id.module);
    let file = files.next().ok_or(Refusal::Mismatch)?.file;
    if files.next().is_some() {
        return Err(Refusal::Mismatch);
    }
    Ok(file)
}

fn scalar(name: &str) -> bool {
    matches!(
        name,
        "()" | "core::primitive::bool"
            | "core::primitive::char"
            | "core::primitive::str"
            | "std::string::String"
            | "serde_json::Number"
            | "serde_json::Value"
            | "core::primitive::i8"
            | "core::primitive::i16"
            | "core::primitive::i32"
            | "core::primitive::i64"
            | "core::primitive::i128"
            | "core::primitive::isize"
            | "core::primitive::u8"
            | "core::primitive::u16"
            | "core::primitive::u32"
            | "core::primitive::u64"
            | "core::primitive::u128"
            | "core::primitive::usize"
            | "core::primitive::f32"
            | "core::primitive::f64"
    )
}

fn derived(attrs: &[syn::Attribute]) -> Result<bool, Refusal> {
    let mut found = false;
    for attr in attrs.iter().filter(|attr| attr.path().is_ident("derive")) {
        for path in attr
            .parse_args_with(Punctuated::<syn::Path, syn::Token![,]>::parse_terminated)
            .map_err(|_error| Refusal::Mismatch)?
        {
            if tokens(&path) == "auctioneer_macros :: OpenRtbFieldMetadata" {
                if found {
                    return Err(Refusal::Mismatch);
                }
                found = true;
            }
        }
    }
    Ok(found)
}

fn object_name(declaration: &syn::ItemStruct) -> Result<String, Refusal> {
    let mut seen = BTreeSet::new();
    let mut name = declaration.ident.unraw().to_string();
    for attr in declaration
        .attrs
        .iter()
        .filter(|attr| attr.path().is_ident("openrtb_metadata"))
    {
        attr.parse_nested_meta(|meta| {
            let option = tokens(&meta.path);
            if !seen.insert(option) {
                return Err(meta.error("duplicate metadata option"));
            }
            if meta.path.is_ident("name") {
                name = meta.value()?.parse::<syn::LitStr>()?.value();
            } else if meta.path.is_ident("crate_path") {
                let interface = meta.value()?.parse::<syn::Path>()?;
                let canonical: syn::Path = syn::parse_quote!(crate::field_metadata);
                if tokens(&interface) != tokens(&canonical) {
                    return Err(meta.error("unknown metadata interface"));
                }
            } else {
                return Err(meta.error("unsupported metadata option"));
            }
            Ok(())
        })
        .map_err(|_error| Refusal::Mismatch)?;
    }
    Ok(name)
}

fn serde_options(attrs: &[syn::Attribute], field: bool) -> Result<(Option<String>, bool), Refusal> {
    if field
        && attrs
            .iter()
            .any(|attr| attr.path().is_ident("openrtb_metadata"))
    {
        return Err(Refusal::Mismatch);
    }
    let mut seen = BTreeSet::new();
    let mut renamed = None;
    let mut flattened = false;
    for attr in attrs.iter().filter(|attr| attr.path().is_ident("serde")) {
        attr.parse_nested_meta(|meta| {
            if !seen.insert(tokens(&meta.path)) {
                return Err(meta.error("duplicate serde option"));
            }
            if meta.path.is_ident("default") {
                if meta.input.peek(syn::Token![=]) {
                    meta.value()?.parse::<syn::LitStr>()?;
                }
            } else if field && meta.path.is_ident("skip_serializing_if") {
                meta.value()?.parse::<syn::LitStr>()?;
            } else if field && meta.path.is_ident("rename") {
                renamed = Some(meta.value()?.parse::<syn::LitStr>()?.value());
            } else if field && meta.path.is_ident("flatten") {
                if meta.input.peek(syn::Token![=]) || meta.input.peek(Paren) {
                    return Err(meta.error("flatten must be a flag"));
                }
                flattened = true;
            } else {
                return Err(meta.error("unsupported serde option"));
            }
            Ok(())
        })
        .map_err(|_error| Refusal::Mismatch)?;
    }
    Ok((renamed, flattened))
}

fn manual_target(
    sources: &[SourceModule<'_>],
    id: &Id,
    file: &syn::File,
) -> Result<Option<Id>, Refusal> {
    for name in ["FieldMetadata", "Storage"] {
        if !graph::imported_binding(
            sources,
            &id.module,
            name,
            &["crate", "field_metadata", name],
        )
        .map_err(|_error| Refusal::Mismatch)?
        {
            return Err(Refusal::Mismatch);
        }
    }
    let mut implementations = Vec::new();
    for item in &file.items {
        if let syn::Item::Impl(block) = item
            && let Some((interface, _)) = &block.trait_
            && interface.is_ident("FieldMetadata")
            && graph::resolve_type(sources, &id.module, &block.self_ty)
                .map_err(|_error| Refusal::Mismatch)?
                == Ty::Own(id.clone())
        {
            implementations.push(block);
        }
    }
    let [implementation] = implementations.as_slice() else {
        return Err(Refusal::Mismatch);
    };
    let owner = syn::Ident::new(&id.name, proc_macro2::Span::call_site());
    let model_value = implementation.items.iter().find_map(|item| {
        if let syn::ImplItem::Const(value) = item
            && value.ident == "MODEL"
        {
            Some(&value.expr)
        } else {
            None
        }
    });
    let (expected, projected): (syn::Item, Option<Id>) = if let Some(target) = model_value {
        if !graph::imported_binding(
            sources,
            &id.module,
            "Model",
            &["crate", "field_metadata", "Model"],
        )
        .map_err(|_error| Refusal::Mismatch)?
        {
            return Err(Refusal::Mismatch);
        }
        let syn::Expr::Path(expression) = target else {
            return Err(Refusal::Mismatch);
        };
        let mut path = expression.path.clone();
        if expression.qself.is_some()
            || path
                .segments
                .pop()
                .is_none_or(|segment| segment.ident != "MODEL")
            || path.segments.is_empty()
        {
            return Err(Refusal::Mismatch);
        }
        path.segments.pop_punct();
        let ty: syn::Type = syn::parse_quote!(#path);
        let Ty::Own(projected) =
            graph::resolve_type(sources, &id.module, &ty).map_err(|_error| Refusal::Mismatch)?
        else {
            return Err(Refusal::Mismatch);
        };
        (
            syn::parse_quote! {
                impl FieldMetadata for #owner {
                    const STORAGE: Storage = Storage::Typed;
                    const MODEL: Option<&'static Model> = #path::MODEL;
                }
            },
            Some(projected),
        )
    } else {
        (
            syn::parse_quote! {
                impl FieldMetadata for #owner { const STORAGE: Storage = Storage::Typed; }
            },
            None,
        )
    };
    if tokens(&without_docs(syn::Item::Impl((*implementation).clone()))) != tokens(&expected) {
        return Err(Refusal::Mismatch);
    }
    Ok(projected)
}

#[cfg(test)]
mod tests {
    use super::{Refusal, cross_check};
    use crate::schema_validation::type_support::graph::{
        self, Body, Field as OwnField, Graph, Id, Root, SourceModule, Ty,
    };
    use auctioneer_openrtb::field_metadata::{Field, FieldMetadata, Model, Storage};
    use auctioneer_openrtb::types::field::JsonField;
    use serde_json::value::RawValue;
    use serde_json::{Map, Value};

    // Nominal fixture identities and compiler-resolved field types use only the
    // existing public API. Diagnostic labels deliberately carry no identity.
    struct BidRequest;
    struct Imp;
    struct BrandVersion;
    struct BrandVersionFields;
    struct ImpostorImp;
    struct FakeScalarModel;

    const LABEL: &str = "identical diagnostic label";
    const REQUEST_FIELDS: [Field; 4] = [
        Field::of::<Vec<Imp>>("imp", "imp", false),
        Field::of::<Option<Box<Imp>>>("again", "again", false),
        Field::of::<Option<Box<RawValue>>>("wire_ext", "wire_ext", false),
        Field::of::<Map<String, Value>>("other", "other", true),
    ];
    const REQUEST: &Model = &Model::new::<BidRequest>("BidRequest", LABEL, &REQUEST_FIELDS);
    const IMP: &Model = &Model::new::<Imp>(
        "Imp",
        LABEL,
        &[
            Field::of::<String>("id", "id", false),
            Field::of::<JsonField<BrandVersion>>("brand", "brand", false),
        ],
    );
    const FIELDS: &Model = &Model::new::<BrandVersionFields>(
        "BrandVersion",
        LABEL,
        &[
            Field::of::<Vec<String>>("version", "version", false),
            Field::of::<Map<String, Value>>("other", "other", true),
        ],
    );
    const IMPOSTOR: &Model = &Model::new::<ImpostorImp>("Imp", LABEL, IMP.fields);

    impl FieldMetadata for BidRequest {
        const STORAGE: Storage = Storage::Typed;
        const MODEL: Option<&'static Model> = Some(REQUEST);
    }

    impl FieldMetadata for Imp {
        const STORAGE: Storage = Storage::Typed;
        const MODEL: Option<&'static Model> = Some(IMP);
    }

    impl FieldMetadata for BrandVersionFields {
        const STORAGE: Storage = Storage::Typed;
        const MODEL: Option<&'static Model> = Some(FIELDS);
    }

    impl FieldMetadata for BrandVersion {
        const STORAGE: Storage = Storage::Typed;
        const MODEL: Option<&'static Model> = BrandVersionFields::MODEL;
    }

    fn fixture() -> Vec<syn::File> {
        vec![
            syn::parse_quote! { pub mod types; },
            syn::parse_quote! {
                pub mod bid_request;
                pub mod device;
                pub mod field;
            },
            syn::parse_quote! {
                use crate::types::device::BrandVersion;
                use crate::types::field::JsonField;
                #[derive(auctioneer_macros::OpenRtbFieldMetadata)]
                pub struct BidRequest {
                    pub imp: Vec<Imp>,
                    pub again: Option<Box<Imp>>,
                    #[serde(rename = "wire_ext")]
                    pub ext: Option<Box<serde_json::value::RawValue>>,
                    #[serde(flatten)]
                    pub other: serde_json::Map<String, serde_json::Value>,
                }
                #[derive(auctioneer_macros::OpenRtbFieldMetadata)]
                pub struct Imp {
                    pub id: String,
                    pub brand: JsonField<BrandVersion>,
                }
            },
            syn::parse_quote! {
                use crate::field_metadata::{FieldMetadata, Model, Storage};
                pub struct BrandVersion {
                    fields: Option<Box<BrandVersionFields>>,
                }
                impl FieldMetadata for BrandVersion {
                    const STORAGE: Storage = Storage::Typed;
                    const MODEL: Option<&'static Model> = BrandVersionFields::MODEL;
                }
                #[derive(auctioneer_macros::OpenRtbFieldMetadata)]
                #[openrtb_metadata(name = "BrandVersion")]
                pub struct BrandVersionFields {
                    pub version: Vec<String>,
                    #[serde(flatten)]
                    pub other: serde_json::Map<String, serde_json::Value>,
                }
                #[derive(auctioneer_macros::OpenRtbFieldMetadata)]
                pub struct OtherFields {
                    pub version: Vec<String>,
                    #[serde(flatten)]
                    pub other: serde_json::Map<String, serde_json::Value>,
                }
            },
            syn::parse_quote! {
                pub enum JsonField<T> { Missing, Null, Value(T) }
            },
        ]
    }

    fn sources(files: &[syn::File]) -> Vec<SourceModule<'_>> {
        assert_eq!(files.len(), 5);
        [
            "auctioneer_openrtb",
            "auctioneer_openrtb::types",
            "auctioneer_openrtb::types::bid_request",
            "auctioneer_openrtb::types::device",
            "auctioneer_openrtb::types::field",
        ]
        .into_iter()
        .zip(files)
        .map(|(module, file)| SourceModule { module, file })
        .collect()
    }

    fn id(module: &str, name: &str) -> Id {
        Id {
            module: module.to_owned(),
            name: name.to_owned(),
            arguments: vec![],
        }
    }

    fn request_id() -> Id {
        id("auctioneer_openrtb::types::bid_request", "BidRequest")
    }

    fn imp_id() -> Id {
        id("auctioneer_openrtb::types::bid_request", "Imp")
    }

    fn graph(files: &[syn::File]) -> Graph {
        graph::derive(
            &sources(files),
            &[
                Root {
                    module: "auctioneer_openrtb::types::bid_request",
                    name: "Imp",
                },
                Root {
                    module: "auctioneer_openrtb::types::bid_request",
                    name: "BidRequest",
                },
            ],
        )
        .expect("each control must reach the metadata checker with a valid own graph")
    }

    fn check(files: &[syn::File], request: &Model, imp: &Model) -> Result<(), Refusal> {
        let graph = graph(files);
        cross_check(
            &graph,
            &sources(files),
            &[(&imp_id(), imp), (&request_id(), request)],
        )
    }

    const fn request(fields: &'static [Field]) -> Model {
        Model::new::<BidRequest>("BidRequest", LABEL, fields)
    }

    fn model<'a>(files: &'a mut [syn::File], index: usize, name: &str) -> &'a mut syn::ItemStruct {
        files[index]
            .items
            .iter_mut()
            .find_map(|item| {
                if let syn::Item::Struct(model) = item
                    && model.ident == name
                {
                    Some(model)
                } else {
                    None
                }
            })
            .expect("fixture declaration")
    }

    fn assert_canonical_scalar_fields() {
        const SCALARS: &Model = &Model::new::<FakeScalarModel>(
            "FakeScalarModel",
            LABEL,
            &[
                Field::of::<bool>("enabled", "enabled", false),
                Field::of::<Option<i32>>("sequence", "sequence", false),
                Field::of::<f64>("ratio", "ratio", false),
            ],
        );
        let file: syn::File = syn::parse_quote! {
            #[derive(auctioneer_macros::OpenRtbFieldMetadata)]
            struct FakeScalarModel {
                enabled: bool,
                sequence: Option<i32>,
                ratio: f64,
            }
        };
        let sources = [SourceModule {
            module: "fake",
            file: &file,
        }];
        let graph = graph::derive(
            &sources,
            &[Root {
                module: "fake",
                name: "FakeScalarModel",
            }],
        )
        .unwrap();
        assert_eq!(graph.roots.len(), 1);
        assert_eq!(graph.nodes.len(), 1);
        let root = graph.roots.first().unwrap();
        assert_eq!(
            cross_check(&graph, &sources, &[(root, SCALARS)]),
            Ok(()),
            "compiled primitive fields must match resolved core identities, including wrappers"
        );
    }

    #[test]
    fn compiled_metadata_retains_owned_agreement_without_collapsing_ownership() {
        let result = {
            let files = fixture();
            let graph = graph(&files);
            let brand = id("auctioneer_openrtb::types::device", "BrandVersion");
            let fields = id("auctioneer_openrtb::types::device", "BrandVersionFields");
            assert_eq!(
                graph.nodes.get(&brand),
                Some(&Body::Struct(vec![OwnField {
                    name: "fields".to_owned(),
                    ty: Ty::External(
                        "core::option::Option",
                        vec![Ty::External(
                            "std::boxed::Box",
                            vec![Ty::Own(fields.clone())]
                        )],
                    ),
                }]))
            );
            assert!(graph.nodes.contains_key(&fields));
            let mut presence = id("auctioneer_openrtb::types::field", "JsonField");
            presence.arguments.push(Ty::Own(brand));
            assert!(matches!(graph.nodes.get(&presence), Some(Body::Enum(_))));
            assert_eq!(graph.nodes.len(), 5);
            assert!(BrandVersion::MODEL.unwrap().same_declaration(FIELDS));

            // Separate descriptor values with changed diagnostics remain the same
            // declarations, including the Imp reached again through REQUEST.
            let request = Model {
                rust_name: "not a source path",
                ..*REQUEST
            };
            let imp = Model {
                rust_name: "also not a source path",
                ..*Imp::MODEL.unwrap()
            };
            assert!(IMP.same_declaration(&imp));
            assert_ne!(IMP.rust_name, imp.rust_name);
            cross_check(
                &graph,
                &sources(&files),
                &[(&imp_id(), &imp), (&request_id(), &request)],
            )
        };
        // The caller can retain the result after every input borrow has ended.
        assert_eq!(result, Ok(()));
        assert_canonical_scalar_fields();
    }

    #[test]
    fn compiled_metadata_refuses_field_signature_drift() {
        // Named const slices provide the static backing required by Model.
        const WRONG_NAME_FIELDS: &[Field] = &[
            Field::of::<Vec<Imp>>("wrong", "wrong", false),
            REQUEST_FIELDS[1],
            REQUEST_FIELDS[2],
            REQUEST_FIELDS[3],
        ];
        const MISSING_FIELDS: &[Field] = &[REQUEST_FIELDS[0], REQUEST_FIELDS[1], REQUEST_FIELDS[2]];
        const EXTRA_FIELDS: &[Field] = &[
            REQUEST_FIELDS[0],
            REQUEST_FIELDS[1],
            REQUEST_FIELDS[2],
            REQUEST_FIELDS[3],
            Field::of::<String>("extra", "extra", false),
        ];
        const WRONG_STORAGE_FIELDS: &[Field] = &[
            REQUEST_FIELDS[0],
            REQUEST_FIELDS[1],
            Field::of::<String>("wire_ext", "wire_ext", false),
            REQUEST_FIELDS[3],
        ];
        const WRONG_FLATTEN_FIELDS: &[Field] = &[
            REQUEST_FIELDS[0],
            REQUEST_FIELDS[1],
            REQUEST_FIELDS[2],
            Field::of::<Map<String, Value>>("other", "other", false),
        ];
        const REORDERED_FIELDS: &[Field] = &[
            REQUEST_FIELDS[1],
            REQUEST_FIELDS[0],
            REQUEST_FIELDS[2],
            REQUEST_FIELDS[3],
        ];
        const CASES: [(&str, Model); 7] = [
            (
                "object wire name",
                Model {
                    wire_name: "WrongRequest",
                    ..*REQUEST
                },
            ),
            ("field wire name", request(WRONG_NAME_FIELDS)),
            ("missing field", request(MISSING_FIELDS)),
            ("extra field", request(EXTRA_FIELDS)),
            ("raw storage", request(WRONG_STORAGE_FIELDS)),
            ("flatten flag", request(WRONG_FLATTEN_FIELDS)),
            ("field order", request(REORDERED_FIELDS)),
        ];
        let outcomes = CASES
            .iter()
            .map(|(name, changed)| {
                (
                    *name,
                    check(&fixture(), REQUEST, IMP),
                    check(&fixture(), changed, IMP),
                    check(&fixture(), REQUEST, IMP),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(outcomes.len(), 7);
        assert!(
            outcomes.iter().all(|(_, before, changed, restored)| {
                *before == Ok(()) && *changed == Err(Refusal::Mismatch) && *restored == Ok(())
            }),
            "field signature controls, including valid before/restored: {outcomes:#?}"
        );
    }

    #[test]
    fn compiled_metadata_refuses_child_and_declaration_drift() {
        const MISSING_CHILD_FIELDS: &[Field] = &[
            Field::of::<String>("imp", "imp", false),
            REQUEST_FIELDS[1],
            REQUEST_FIELDS[2],
            REQUEST_FIELDS[3],
        ];
        const WRONG_CHILD_FIELDS: &[Field] = &[
            Field::of::<Vec<BrandVersion>>("imp", "imp", false),
            REQUEST_FIELDS[1],
            REQUEST_FIELDS[2],
            REQUEST_FIELDS[3],
        ];
        const IMPOSTOR_CHILD_FIELDS: &[Field] = &[
            Field {
                child: Some(IMPOSTOR),
                ..REQUEST_FIELDS[0]
            },
            REQUEST_FIELDS[1],
            REQUEST_FIELDS[2],
            REQUEST_FIELDS[3],
        ];
        const CASES: [(&str, Model, &Model); 4] = [
            ("missing child", request(MISSING_CHILD_FIELDS), IMP),
            ("wrong child", request(WRONG_CHILD_FIELDS), IMP),
            (
                "same-label child declaration",
                request(IMPOSTOR_CHILD_FIELDS),
                IMP,
            ),
            ("same-label direct root declaration", *REQUEST, IMPOSTOR),
        ];
        assert_eq!(IMP.wire_name, IMPOSTOR.wire_name);
        assert_eq!(IMP.rust_name, IMPOSTOR.rust_name);
        assert!(!IMP.same_declaration(IMPOSTOR));
        let mut outcomes = CASES
            .iter()
            .map(|(name, request, imp)| {
                (
                    *name,
                    check(&fixture(), REQUEST, IMP),
                    check(&fixture(), request, imp),
                    check(&fixture(), REQUEST, IMP),
                )
            })
            .collect::<Vec<_>>();
        let files = fixture();
        outcomes.push((
            "no compiled roots",
            check(&files, REQUEST, IMP),
            cross_check(&graph(&files), &sources(&files), &[]),
            check(&fixture(), REQUEST, IMP),
        ));
        assert_eq!(outcomes.len(), 5);
        assert!(
            outcomes.iter().all(|(_, before, changed, restored)| {
                *before == Ok(()) && *changed == Err(Refusal::Mismatch) && *restored == Ok(())
            }),
            "child/declaration controls, including valid before/restored: {outcomes:#?}"
        );
    }

    #[test]
    fn compiled_metadata_checks_source_wire_attributes() {
        let mut outcomes = Vec::new();
        for name in ["object wire name", "field wire name", "flatten flag"] {
            let before = check(&fixture(), REQUEST, IMP);
            let mut changed = fixture();
            match name {
                "object wire name" => model(&mut changed, 2, "Imp")
                    .attrs
                    .push(syn::parse_quote!(#[openrtb_metadata(name = "WrongImp")])),
                "field wire name" => {
                    let field = model(&mut changed, 2, "BidRequest")
                        .fields
                        .iter_mut()
                        .nth(2)
                        .unwrap();
                    assert_eq!(field.ident.as_ref().unwrap(), "ext");
                    field.attrs = vec![syn::parse_quote!(#[serde(rename = "different")])];
                }
                "flatten flag" => {
                    let field = model(&mut changed, 2, "BidRequest")
                        .fields
                        .iter_mut()
                        .nth(3)
                        .unwrap();
                    assert_eq!(field.ident.as_ref().unwrap(), "other");
                    assert_eq!(field.attrs.len(), 1);
                    field.attrs.clear();
                }
                _ => panic!("fixture case"),
            }
            // These changes are invisible in Graph: the supplied parsed source
            // facts, not conventions such as "other is always flat", must win.
            assert_eq!(graph(&changed), graph(&fixture()), "{name}");
            outcomes.push((
                name,
                before,
                check(&changed, REQUEST, IMP),
                check(&fixture(), REQUEST, IMP),
            ));
        }
        assert_eq!(outcomes.len(), 3);
        assert!(
            outcomes.iter().all(|(_, before, changed, restored)| {
                *before == Ok(()) && *changed == Err(Refusal::Mismatch) && *restored == Ok(())
            }),
            "independent source wire controls: {outcomes:#?}"
        );
    }

    #[test]
    fn compiled_metadata_checks_forwarding_without_erasing_nominals() {
        let mut outcomes = Vec::new();
        for name in ["forward target", "forward storage", "owned target"] {
            let before = check(&fixture(), REQUEST, IMP);
            let mut changed = fixture();
            if name == "owned target" {
                let field = model(&mut changed, 3, "BrandVersion")
                    .fields
                    .iter_mut()
                    .next()
                    .unwrap();
                assert_eq!(field.ident.as_ref().unwrap(), "fields");
                field.ty = syn::parse_quote!(Option<Box<OtherFields>>);
                assert_ne!(graph(&changed), graph(&fixture()));
            } else {
                let block = changed[3]
                    .items
                    .iter_mut()
                    .find_map(|item| {
                        if let syn::Item::Impl(block) = item {
                            Some(block)
                        } else {
                            None
                        }
                    })
                    .unwrap();
                *block = if name == "forward target" {
                    syn::parse_quote! {
                        impl FieldMetadata for BrandVersion {
                            const STORAGE: Storage = Storage::Typed;
                            const MODEL: Option<&'static Model> = OtherFields::MODEL;
                        }
                    }
                } else {
                    syn::parse_quote! {
                        impl FieldMetadata for BrandVersion {
                            const STORAGE: Storage = Storage::RawJson;
                            const MODEL: Option<&'static Model> = BrandVersionFields::MODEL;
                        }
                    }
                };
                assert_eq!(graph(&changed), graph(&fixture()), "{name}");
            }
            outcomes.push((
                name,
                before,
                check(&changed, REQUEST, IMP),
                check(&fixture(), REQUEST, IMP),
            ));
        }
        assert_eq!(outcomes.len(), 3);
        assert!(
            outcomes.iter().all(|(_, before, changed, restored)| {
                *before == Ok(()) && *changed == Err(Refusal::Mismatch) && *restored == Ok(())
            }),
            "forwarding controls preserve distinct owning and wire declarations: {outcomes:#?}"
        );
    }
}
