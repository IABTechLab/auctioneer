//! Resolved own-type structure DATA; no destructor or cost certificate.

mod resolve;

use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy)]
pub(super) struct SourceModule<'a> {
    pub module: &'a str,
    pub file: &'a syn::File,
}

#[derive(Clone, Copy)]
pub(super) struct Root<'a> {
    pub module: &'a str,
    pub name: &'a str,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::schema_validation) struct Id {
    pub module: String,
    pub name: String,
    pub arguments: Vec<Ty>,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::schema_validation) enum Ty {
    Own(Id),
    External(&'static str, Vec<Self>),
    Parameter(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Field {
    pub name: String,
    pub ty: Ty,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Variant {
    pub name: String,
    pub fields: Vec<Field>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum Body {
    Struct(Vec<Field>),
    Enum(Vec<Variant>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Graph {
    pub roots: Vec<Id>,
    pub nodes: BTreeMap<Id, Body>,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) struct TypedBoxField {
    pub owner: Id,
    pub field: String,
    pub pointee: Id,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum Refusal {
    UnsupportedItem { module: String, item: String },
}

pub(super) fn unsupported_item(module: &str, item: &str) -> Refusal {
    Refusal::UnsupportedItem {
        module: module.to_owned(),
        item: item.to_owned(),
    }
}

pub(super) fn derive(sources: &[SourceModule<'_>], roots: &[Root<'_>]) -> Result<Graph, Refusal> {
    resolve::derive(sources, roots)
}

pub(super) fn resolve_type(
    sources: &[SourceModule<'_>],
    module: &str,
    ty: &syn::Type,
) -> Result<Ty, Refusal> {
    resolve::resolve_type(sources, module, ty)
}

pub(super) fn typed_box_fields(graph: &Graph) -> Result<Vec<TypedBoxField>, Refusal> {
    if graph.roots.is_empty() {
        return Err(unsupported_item("<graph>", "<roots>"));
    }
    let mut fields = BTreeSet::new();
    for (owner, body) in &graph.nodes {
        if !owner.arguments.is_empty() {
            if !transparent_presence_wrapper(owner, body) {
                return Err(unsupported_item(&owner.module, &owner.name));
            }
            continue;
        }
        match body {
            Body::Struct(owner_fields) => {
                for field in owner_fields {
                    collect_typed_boxes(&field.ty, owner, &field.name, graph, &mut fields)?;
                }
            }
            Body::Enum(variants) => {
                for variant in variants {
                    for field in &variant.fields {
                        let name = format!("{}::{}", variant.name, field.name);
                        collect_typed_boxes(&field.ty, owner, &name, graph, &mut fields)?;
                    }
                }
            }
        }
    }
    Ok(fields.into_iter().collect())
}

fn transparent_presence_wrapper(owner: &Id, body: &Body) -> bool {
    let [payload] = owner.arguments.as_slice() else {
        return false;
    };
    let Body::Enum(variants) = body else {
        return false;
    };
    matches!(
        variants.as_slice(),
        [
            Variant { name: missing, fields: missing_fields },
            Variant { name: null, fields: null_fields },
            Variant { name: value, fields: value_fields },
        ] if missing == "Missing"
            && missing_fields.is_empty()
            && null == "Null"
            && null_fields.is_empty()
            && value == "Value"
            && matches!(value_fields.as_slice(), [field]
                if field.name == "0" && field.ty == *payload)
    )
}

fn collect_typed_boxes(
    ty: &Ty,
    owner: &Id,
    field: &str,
    graph: &Graph,
    output: &mut BTreeSet<TypedBoxField>,
) -> Result<(), Refusal> {
    match ty {
        Ty::Own(id) => {
            if !graph.nodes.contains_key(id) {
                return Err(unsupported_item(&id.module, &id.name));
            }
            for argument in &id.arguments {
                collect_typed_boxes(argument, owner, field, graph, output)?;
            }
        }
        Ty::External(name, arguments) if *name == "std::boxed::Box" => {
            let [pointee] = arguments.as_slice() else {
                return Err(unsupported_item(
                    &owner.module,
                    &format!("{}.{}", owner.name, field),
                ));
            };
            match pointee {
                Ty::External("core::primitive::str" | "serde_json::value::RawValue", args)
                    if args.is_empty() => {}
                Ty::Own(id) if graph.nodes.contains_key(id) => {
                    if !output.insert(TypedBoxField {
                        owner: owner.clone(),
                        field: field.to_owned(),
                        pointee: id.clone(),
                    }) {
                        return Err(unsupported_item(
                            &owner.module,
                            &format!("{}.{}", owner.name, field),
                        ));
                    }
                    for argument in &id.arguments {
                        collect_typed_boxes(argument, owner, field, graph, output)?;
                    }
                }
                Ty::Own(_) | Ty::External(_, _) | Ty::Parameter(_) => {
                    return Err(unsupported_item(
                        &owner.module,
                        &format!("{}.{}", owner.name, field),
                    ));
                }
            }
        }
        Ty::External(_, arguments) => {
            for argument in arguments {
                collect_typed_boxes(argument, owner, field, graph, output)?;
            }
        }
        Ty::Parameter(_) => {
            return Err(unsupported_item(
                &owner.module,
                &format!("{}.{}", owner.name, field),
            ));
        }
    }
    Ok(())
}

pub(super) fn imported_binding(
    sources: &[SourceModule<'_>],
    module: &str,
    name: &str,
    expected: &[&str],
) -> Result<bool, Refusal> {
    resolve::imported_binding(sources, module, name, expected)
}

#[cfg(test)]
mod tests {
    use super::{
        Body, Field, Graph, Id, Refusal, Root, SourceModule, Ty, Variant, derive, typed_box_fields,
    };
    use crate::schema_validation::operations::source_syntax::tokens;
    use std::collections::BTreeMap;

    fn id(module: &str, name: &str, arguments: Vec<Ty>) -> Id {
        Id {
            module: module.to_owned(),
            name: name.to_owned(),
            arguments,
        }
    }

    fn external(name: &'static str, arguments: Vec<Ty>) -> Ty {
        Ty::External(name, arguments)
    }

    fn field(name: &str, ty: Ty) -> Field {
        Field {
            name: name.to_owned(),
            ty,
        }
    }

    fn fixture() -> Vec<syn::File> {
        vec![
            syn::parse_quote! {
                pub mod request;
                pub mod child;
                pub mod presence;
            },
            syn::parse_quote! {
                use crate::child::Child;
                use crate::presence::Presence;
                pub struct FakeRequest {
                    pub child: Option<Box<Child>>,
                    pub list: Vec<Presence<Child>>,
                    pub second: Presence<Box<Child>>,
                    pub text: Presence<String>,
                    pub raw: Box<serde_json::value::RawValue>,
                    pub string: Box<str>,
                    pub passthrough: serde_json::Map<String, serde_json::Value>,
                }
            },
            syn::parse_quote! {
                pub struct Child { pub label: String }
                pub struct Unreached { pub unsupported: fn() }
            },
            syn::parse_quote! {
                pub enum Presence<T> { Missing, Null, Value(T) }
            },
        ]
    }

    fn source_modules(files: &[syn::File]) -> Vec<SourceModule<'_>> {
        ["fake", "fake::request", "fake::child", "fake::presence"]
            .into_iter()
            .zip(files)
            .map(|(module, file)| SourceModule { module, file })
            .collect()
    }

    fn analyze(files: &[syn::File]) -> Result<Graph, Refusal> {
        let sources = source_modules(files);
        derive(
            &sources,
            &[Root {
                module: "fake::request",
                name: "FakeRequest",
            }],
        )
    }

    fn presence_body(payload: Ty) -> Body {
        Body::Enum(vec![
            Variant {
                name: "Missing".to_owned(),
                fields: vec![],
            },
            Variant {
                name: "Null".to_owned(),
                fields: vec![],
            },
            Variant {
                name: "Value".to_owned(),
                fields: vec![field("0", payload)],
            },
        ])
    }

    fn expected() -> Graph {
        let child = id("fake::child", "Child", vec![]);
        let request = id("fake::request", "FakeRequest", vec![]);
        let presence = id("fake::presence", "Presence", vec![Ty::Own(child.clone())]);
        let boxed_presence = id(
            "fake::presence",
            "Presence",
            vec![external("std::boxed::Box", vec![Ty::Own(child.clone())])],
        );
        let string_presence = id(
            "fake::presence",
            "Presence",
            vec![external("std::string::String", vec![])],
        );
        Graph {
            roots: vec![request.clone()],
            nodes: BTreeMap::from([
                (
                    string_presence.clone(),
                    presence_body(external("std::string::String", vec![])),
                ),
                (
                    boxed_presence.clone(),
                    presence_body(external("std::boxed::Box", vec![Ty::Own(child.clone())])),
                ),
                (
                    child.clone(),
                    Body::Struct(vec![field(
                        "label",
                        external("std::string::String", vec![]),
                    )]),
                ),
                (presence.clone(), presence_body(Ty::Own(child.clone()))),
                (
                    request,
                    Body::Struct(vec![
                        field(
                            "child",
                            external(
                                "core::option::Option",
                                vec![external("std::boxed::Box", vec![Ty::Own(child)])],
                            ),
                        ),
                        field("list", external("std::vec::Vec", vec![Ty::Own(presence)])),
                        field("second", Ty::Own(boxed_presence)),
                        field("text", Ty::Own(string_presence)),
                        field(
                            "raw",
                            external(
                                "std::boxed::Box",
                                vec![external("serde_json::value::RawValue", vec![])],
                            ),
                        ),
                        field(
                            "string",
                            external(
                                "std::boxed::Box",
                                vec![external("core::primitive::str", vec![])],
                            ),
                        ),
                        field(
                            "passthrough",
                            external(
                                "serde_json::Map",
                                vec![
                                    external("std::string::String", vec![]),
                                    external("serde_json::Value", vec![]),
                                ],
                            ),
                        ),
                    ]),
                ),
            ]),
        }
    }

    #[test]
    fn own_type_closure_retains_wrappers_payloads_and_nominal_identity() {
        let expected = expected();
        assert_eq!(expected.roots.len(), 1);
        assert_eq!(expected.nodes.len(), 5);
        let files = fixture();
        assert_eq!(files.len(), 4);
        assert_eq!(source_modules(&files).len(), 4);
        let actual = analyze(&files);
        assert_eq!(actual, Ok(expected));
    }

    #[derive(Clone, Copy, Debug)]
    enum Drift {
        UnknownField,
        Recursive,
        ShadowedPrelude,
        Alias,
        DuplicateDeclaration,
        ConditionalDeclaration,
        ConditionalField,
        UnknownAttribute,
        ConditionalImport,
        WrongImport,
        MissingModule,
        ConditionalModule,
        PathModule,
        GlobImport,
        MacroExpansion,
        GenericBound,
        GrowingGeneric,
        WrongGenericArity,
        UnresolvedAssociatedType,
    }

    fn request(files: &mut [syn::File]) -> &mut syn::ItemStruct {
        files[1]
            .items
            .iter_mut()
            .find_map(|item| {
                if let syn::Item::Struct(model) = item {
                    Some(model)
                } else {
                    None
                }
            })
            .unwrap()
    }

    fn first_field(files: &mut [syn::File]) -> &mut syn::Field {
        request(files).fields.iter_mut().next().unwrap()
    }

    fn alter(files: &mut [syn::File], drift: Drift) {
        assert_eq!(files.len(), 4);
        match drift {
            Drift::UnknownField => first_field(files).ty = syn::parse_quote!(Unknown),
            Drift::Recursive => first_field(files).ty = syn::parse_quote!(Box<FakeRequest>),
            Drift::ShadowedPrelude => files[1].items.push(syn::parse_quote! {
                pub struct Option<T> { pub hidden: Unknown, pub payload: T }
            }),
            Drift::Alias => {
                files[1].items.push(syn::parse_quote!(
                    type Alias = Child;
                ));
                first_field(files).ty = syn::parse_quote!(Alias);
            }
            Drift::DuplicateDeclaration => {
                files[2].items.push(syn::parse_quote!(
                    pub struct Child {
                        pub other: String,
                    }
                ));
            }
            Drift::ConditionalDeclaration => {
                request(files).attrs.push(syn::parse_quote!(#[cfg(any())]));
            }
            Drift::ConditionalField => {
                first_field(files)
                    .attrs
                    .push(syn::parse_quote!(#[cfg(any())]));
            }
            Drift::UnknownAttribute => request(files).attrs.push(syn::parse_quote!(#[fake_expand])),
            Drift::ConditionalImport => {
                let syn::Item::Use(import) = &mut files[1].items[0] else {
                    panic!()
                };
                import.attrs.push(syn::parse_quote!(#[cfg(any())]));
            }
            Drift::WrongImport => {
                files[1].items[0] = syn::parse_quote!(
                    use crate::missing::Child;
                );
            }
            Drift::MissingModule => {
                files[0].items.remove(1);
            }
            Drift::ConditionalModule => {
                let syn::Item::Mod(module) = &mut files[0].items[1] else {
                    panic!()
                };
                module.attrs.push(syn::parse_quote!(#[cfg(any())]));
            }
            Drift::PathModule => {
                let syn::Item::Mod(module) = &mut files[0].items[1] else {
                    panic!()
                };
                module.attrs.push(syn::parse_quote!(#[path = "fake.rs"]));
            }
            Drift::GlobImport => {
                files[1].items.push(syn::parse_quote!(
                    use crate::child::*;
                ));
                files[2].items.push(syn::parse_quote!(
                    pub struct Option<T> {
                        pub payload: T,
                    }
                ));
            }
            Drift::MacroExpansion => {
                files[1].items.push(syn::parse_quote!(FakeRequest!();));
            }
            Drift::GenericBound => {
                let syn::Item::Enum(model) = &mut files[3].items[0] else {
                    panic!()
                };
                model.generics = syn::parse_quote!(<T: Copy>);
            }
            Drift::GrowingGeneric => {
                let syn::Item::Enum(model) = &mut files[3].items[0] else {
                    panic!()
                };
                model
                    .variants
                    .push(syn::parse_quote!(Again(Box<Presence<Vec<T>>>)));
            }
            Drift::WrongGenericArity => {
                first_field(files).ty = syn::parse_quote!(Presence<Child, Child>);
            }
            Drift::UnresolvedAssociatedType => {
                first_field(files).ty = syn::parse_quote!(Child::Item);
            }
        }
    }

    #[test]
    fn own_type_closure_refuses_unknown_shadowed_conditional_and_recursive_inputs() {
        let original = fixture();
        let before = original.iter().map(tokens).collect::<Vec<_>>();
        let expected = expected();
        let mut positives = vec![analyze(&original)];
        let mut outcomes = Vec::new();
        for drift in [
            Drift::UnknownField,
            Drift::Recursive,
            Drift::ShadowedPrelude,
            Drift::Alias,
            Drift::DuplicateDeclaration,
            Drift::ConditionalDeclaration,
            Drift::ConditionalField,
            Drift::UnknownAttribute,
            Drift::ConditionalImport,
            Drift::WrongImport,
            Drift::MissingModule,
            Drift::ConditionalModule,
            Drift::PathModule,
            Drift::GlobImport,
            Drift::MacroExpansion,
            Drift::GenericBound,
            Drift::GrowingGeneric,
            Drift::WrongGenericArity,
            Drift::UnresolvedAssociatedType,
        ] {
            let mut changed = fixture();
            alter(&mut changed, drift);
            assert_ne!(
                changed.iter().map(tokens).collect::<Vec<_>>(),
                before,
                "{drift:?}"
            );
            outcomes.push((drift, analyze(&changed)));
            positives.push(analyze(&fixture()));
        }
        assert_eq!(outcomes.len(), 19);
        assert_eq!(positives.len(), 20);
        for (drift, result) in &outcomes {
            assert!(
                matches!(result, Err(Refusal::UnsupportedItem { .. })),
                "own type closure must refuse {drift:?}: {result:#?}"
            );
            let (module, item) = match drift {
                Drift::UnknownField | Drift::ConditionalField => {
                    ("fake::request", "FakeRequest.child")
                }
                Drift::ShadowedPrelude => ("fake::request", "Option.hidden"),
                Drift::Alias => ("fake::request", "Alias"),
                Drift::DuplicateDeclaration => ("fake::child", "Child"),
                Drift::MacroExpansion => ("fake::request", "macro invocation FakeRequest"),
                Drift::ConditionalDeclaration | Drift::UnknownAttribute | Drift::Recursive => {
                    ("fake::request", "FakeRequest")
                }
                Drift::GlobImport => ("fake::request", "Option"),
                Drift::ConditionalImport | Drift::UnresolvedAssociatedType => {
                    ("fake::request", "Child")
                }
                Drift::WrongImport => ("fake", "missing"),
                Drift::MissingModule | Drift::ConditionalModule | Drift::PathModule => {
                    ("fake", "child")
                }
                Drift::GenericBound | Drift::WrongGenericArity | Drift::GrowingGeneric => {
                    ("fake::presence", "Presence")
                }
            };
            assert!(
                matches!(result, Err(Refusal::UnsupportedItem {
                    module: actual_module,
                    item: actual_item,
                }) if actual_module == module && actual_item == item),
                "refusal identity for {drift:?}: {result:#?}"
            );
        }
        assert!(
            positives
                .iter()
                .all(|result| *result == Ok(expected.clone())),
            "the valid root closure must not be replaced by blanket refusal: {positives:#?}"
        );
    }

    type LexicalExpansionCase = (&'static str, syn::Item, Option<syn::Attribute>, bool);

    fn lexical_expansion_cases() -> [LexicalExpansionCase; 6] {
        [
            (
                "unvisited function",
                syn::parse_quote!(
                    #[fake_expand]
                    fn helper() {}
                ),
                None,
                false,
            ),
            (
                "unvisited type",
                syn::parse_quote!(
                    #[fake_expand]
                    struct Helper;
                ),
                None,
                false,
            ),
            (
                "conditional metadata prefix",
                syn::parse_quote!(
                    #[cfg(any())]
                    use other_macros as auctioneer_macros;
                ),
                Some(syn::parse_quote!(#[derive(auctioneer_macros::OpenRtbFieldMetadata)])),
                true,
            ),
            (
                "wrong metadata prefix",
                syn::parse_quote!(
                    use other_macros as auctioneer_macros;
                ),
                Some(syn::parse_quote!(#[derive(auctioneer_macros::OpenRtbFieldMetadata)])),
                true,
            ),
            (
                "conditional serde prefix",
                syn::parse_quote!(
                    #[cfg(any())]
                    use other_serde as serde;
                ),
                Some(syn::parse_quote!(#[derive(Serialize, Deserialize)])),
                true,
            ),
            (
                "wrong serde prefix",
                syn::parse_quote!(
                    use other_serde as serde;
                ),
                Some(syn::parse_quote!(#[derive(Serialize, Deserialize)])),
                true,
            ),
        ]
    }

    #[test]
    fn lexical_expansions_and_shadowed_derive_prefixes_refuse() {
        let baseline = fixture();
        let wanted = expected();
        let mut results = Vec::new();
        for (name, addition, derives, refuses) in lexical_expansion_cases() {
            let mut changed = fixture();
            let mut unvisited = syn::File {
                frontmatter: None,
                shebang: None,
                attrs: Vec::new(),
                items: Vec::new(),
            };
            let before = analyze(&baseline);
            let unvisited_case = matches!(name, "unvisited function" | "unvisited type");
            if unvisited_case {
                unvisited.items.push(addition);
            } else {
                changed[1].items.push(addition);
            }
            if let Some(attribute) = derives {
                request(&mut changed).attrs.push(attribute);
                if name.contains("serde") {
                    changed[1].items.push(syn::parse_quote!(
                        use serde::{Serialize, Deserialize};
                    ));
                }
            }
            let mut changed_tokens = changed.iter().map(tokens).collect::<Vec<_>>();
            if unvisited_case {
                changed_tokens.push(tokens(&unvisited));
            }
            assert_ne!(
                changed_tokens,
                baseline.iter().map(tokens).collect::<Vec<_>>(),
                "{name}"
            );
            let altered = if unvisited_case {
                let mut sources = source_modules(&changed);
                sources.push(SourceModule {
                    module: "fake::unused",
                    file: &unvisited,
                });
                derive(
                    &sources,
                    &[Root {
                        module: "fake::request",
                        name: "FakeRequest",
                    }],
                )
            } else {
                analyze(&changed)
            };
            let expected_changed = if refuses {
                Err(Refusal::UnsupportedItem {
                    module: "fake::request".to_owned(),
                    item: "FakeRequest".to_owned(),
                })
            } else {
                Ok(wanted.clone())
            };
            results.push((name, before, altered, expected_changed, analyze(&fixture())));
        }
        assert_eq!(
            results.len(),
            6,
            "both expansion and dependency-prefix paths must execute"
        );
        assert!(
            results
                .iter()
                .all(|(_, before, altered, expected, restored)| {
                    *before == Ok(wanted.clone())
                        && *altered == *expected
                        && *restored == Ok(wanted.clone())
                }),
            "unvisited expansion/derive binding controls: {results:#?}"
        );
    }

    #[test]
    fn only_reached_items_and_direct_module_edges_can_refuse_with_identity() {
        let wanted = expected();
        let mut unrelated = fixture();
        unrelated[1].items.extend([
            syn::parse_quote!(
                #[cfg(test)]
                fn helper() {}
            ),
            syn::parse_quote!(
                #[allow(dead_code)]
                #[derive(Clone, Debug)]
                struct Helper;
            ),
            syn::parse_quote!(
                extern crate fake_dependency as helper_crate;
            ),
        ]);
        assert_eq!(analyze(&unrelated), Ok(wanted.clone()));

        let mut unused_source: syn::File = syn::parse_quote!(
            unrelated_macro!();
            #[fake_expand]
            fn helper() {}
            #[cfg_attr(any(), fake_expand)]
            fn conditional() {}
            #[derive(fake::Expand)]
            struct Helper;
            pub struct Unused;
        );
        unused_source.attrs.push(syn::parse_quote!(#![fake_expand]));
        let mut sources = source_modules(&unrelated);
        sources.push(SourceModule {
            module: "fake::unused",
            file: &unused_source,
        });
        assert_eq!(
            derive(
                &sources,
                &[Root {
                    module: "fake::request",
                    name: "FakeRequest",
                }]
            ),
            Ok(wanted)
        );

        let mut reached_macro = fixture();
        reached_macro[1]
            .items
            .push(syn::parse_quote!(unrelated_macro!();));
        assert_eq!(
            analyze(&reached_macro),
            Err(Refusal::UnsupportedItem {
                module: "fake::request".to_owned(),
                item: "macro invocation unrelated_macro".to_owned(),
            })
        );

        let mut reached_type = fixture();
        let child = reached_type[2]
            .items
            .iter_mut()
            .find_map(|candidate| {
                if let syn::Item::Struct(structure) = candidate {
                    (structure.ident == "Child").then_some(structure)
                } else {
                    None
                }
            })
            .unwrap();
        child.attrs.push(syn::parse_quote!(#[cfg(any())]));
        assert_eq!(
            analyze(&reached_type),
            Err(Refusal::UnsupportedItem {
                module: "fake::child".to_owned(),
                item: "Child".to_owned(),
            })
        );

        let mut reached_module = fixture();
        let child_module = reached_module[0]
            .items
            .iter_mut()
            .find_map(|candidate| {
                if let syn::Item::Mod(module) = candidate {
                    (module.ident == "child").then_some(module)
                } else {
                    None
                }
            })
            .unwrap();
        child_module.attrs.push(syn::parse_quote!(#[cfg(any())]));
        assert_eq!(
            analyze(&reached_module),
            Err(Refusal::UnsupportedItem {
                module: "fake".to_owned(),
                item: "child".to_owned(),
            })
        );
    }

    #[test]
    fn reached_item_attributes_fail_closed_and_inert_builtins_are_accepted() {
        let wanted = expected();
        let mut builtins = fixture();
        builtins[1].items.extend([
            syn::parse_quote!(
                #[cfg(test)]
                fn helper() {}
            ),
            syn::parse_quote!(
                #[allow(dead_code)]
                #[inline]
                fn inline_helper() {}
            ),
            syn::parse_quote!(
                #[derive(Clone, Debug)]
                struct Helper;
            ),
            syn::parse_quote!(
                #[expect(dead_code)]
                fn expected_helper() {}
            ),
            syn::parse_quote!(
                #[repr(C)]
                struct ReprHelper;
            ),
            syn::parse_quote!(
                #[doc(hidden)]
                fn hidden_documentation_helper() {}
            ),
        ]);
        assert_eq!(analyze(&builtins), Ok(wanted.clone()));

        for (item, expected_name) in [
            (
                syn::parse_quote!(
                    #[test]
                    fn helper() {}
                ),
                "helper",
            ),
            (
                syn::parse_quote!(
                    #[fake_expand]
                    fn helper() {}
                ),
                "helper",
            ),
            (
                syn::parse_quote!(
                    #[cfg_attr(any(), fake_expand)]
                    fn helper() {}
                ),
                "helper",
            ),
            (
                syn::parse_quote!(
                    #[derive(fake::Expand)]
                    struct Helper;
                ),
                "Helper",
            ),
        ] {
            let mut reached = fixture();
            reached[1].items.push(item);
            assert_eq!(
                analyze(&reached),
                Err(Refusal::UnsupportedItem {
                    module: "fake::request".to_owned(),
                    item: expected_name.to_owned(),
                }),
                "reached item {expected_name}"
            );
        }

        let mut wrong_derive_binding = fixture();
        wrong_derive_binding[1].items.push(syn::parse_quote!(
            use crate::fake::Serialize;
        ));
        wrong_derive_binding[1].items.push(syn::parse_quote!(
            #[derive(Serialize)]
            struct Helper;
        ));
        assert_eq!(
            analyze(&wrong_derive_binding),
            Err(Refusal::UnsupportedItem {
                module: "fake::request".to_owned(),
                item: "Helper".to_owned(),
            }),
            "a derive name alone does not establish the approved macro binding"
        );
    }

    #[test]
    fn unreached_attribute_expansions_are_ignored() {
        let source = fixture();
        let mut sources = source_modules(&source);
        let ignored: syn::File = syn::parse_quote! {
            #[fake_expand]
            fn helper() {}
            #[cfg_attr(any(), fake_expand)]
            fn conditional() {}
            #[derive(fake::Expand)]
            struct Helper;
        };
        sources.push(SourceModule {
            module: "fake::unreached",
            file: &ignored,
        });
        assert_eq!(
            derive(
                &sources,
                &[Root {
                    module: "fake::request",
                    name: "FakeRequest",
                }]
            ),
            Ok(expected())
        );
    }

    #[test]
    fn explicit_bindings_keep_unrelated_glob_imports_out_of_the_reached_graph() {
        let mut sources = fixture();
        sources[1].items.extend([
            syn::parse_quote!(
                use core::option::Option;
            ),
            syn::parse_quote!(
                use crate::child::*;
            ),
        ]);

        assert_eq!(analyze(&sources), Ok(expected()));
    }

    #[test]
    fn a_glob_that_can_bind_a_reached_type_is_not_ignored() {
        let mut sources = fixture();
        let syn::Item::Struct(request) = &mut sources[1].items[2] else {
            panic!("fixture request item remains a struct");
        };
        let syn::Fields::Named(fields) = &mut request.fields else {
            panic!("fixture request fields remain named");
        };
        fields.named.push(syn::parse_quote!(pub shadow: Shadow));
        sources[1].items.push(syn::parse_quote!(
            use crate::child::*;
        ));
        sources[2].items.push(syn::parse_quote!(
            pub struct Shadow;
        ));

        assert_eq!(
            analyze(&sources),
            Err(Refusal::UnsupportedItem {
                module: "fake::request".to_owned(),
                item: "Shadow".to_owned(),
            })
        );

        let mut foreign_shadow = fixture();
        foreign_shadow[1].items.push(syn::parse_quote!(
            use crate::child::*;
        ));
        foreign_shadow[2].items.push(syn::parse_quote!(
            pub mod std;
        ));
        let syn::Item::Struct(foreign_request) = &mut foreign_shadow[1].items[2] else {
            panic!("fixture request item remains a struct");
        };
        let syn::Fields::Named(foreign_fields) = &mut foreign_request.fields else {
            panic!("fixture request fields remain named");
        };
        foreign_fields.named[0].ty = syn::parse_quote!(std::boxed::Box<Child>);
        assert_eq!(
            analyze(&foreign_shadow),
            Err(Refusal::UnsupportedItem {
                module: "fake::request".to_owned(),
                item: "std".to_owned(),
            })
        );
    }

    #[test]
    fn empty_prefix_and_unknown_target_globs_refuse_unresolved_names() {
        let wanted = expected();
        assert_eq!(analyze(&fixture()), Ok(wanted));
        for (glob, label) in [
            (
                syn::parse_quote!(
                    use {*, crate::child::*};
                ),
                "empty-prefix",
            ),
            (
                syn::parse_quote!(
                    use crate::missing::*;
                ),
                "unknown-target",
            ),
        ] {
            let mut sources = fixture();
            sources[1].items.push(glob);
            let syn::Item::Struct(request) = &mut sources[1].items[2] else {
                panic!("fixture request declaration remains at its source position");
            };
            let syn::Fields::Named(fields) = &mut request.fields else {
                panic!("fixture request fields are named");
            };
            fields.named.clear();
            fields
                .named
                .push(syn::parse_quote!(pub unresolved: Option<Child>));
            assert_eq!(
                analyze(&sources),
                Err(Refusal::UnsupportedItem {
                    module: "fake::request".to_owned(),
                    item: "Option".to_owned(),
                }),
                "{label} glob must not silently shadow the prelude"
            );
        }
    }

    #[test]
    fn typed_box_inventory_preserves_the_owned_pointee() {
        let sources = fixture();
        let graph = analyze(&sources).unwrap();
        let request = id("fake::request", "FakeRequest", vec![]);
        let child = id("fake::child", "Child", vec![]);
        assert_eq!(
            typed_box_fields(&graph),
            Ok(vec![
                super::TypedBoxField {
                    owner: request.clone(),
                    field: "child".to_owned(),
                    pointee: child.clone(),
                },
                super::TypedBoxField {
                    owner: request.clone(),
                    field: "second".to_owned(),
                    pointee: child,
                },
            ])
        );
        assert_eq!(
            typed_box_fields(&Graph {
                roots: vec![],
                nodes: graph.nodes.clone(),
            }),
            Err(Refusal::UnsupportedItem {
                module: "<graph>".to_owned(),
                item: "<roots>".to_owned(),
            }),
            "an empty graph cannot certify source fields"
        );
    }

    #[test]
    fn typed_box_inventory_refuses_unknown_allocators_and_generic_shapes() {
        let graph = analyze(&fixture()).unwrap();
        let request = id("fake::request", "FakeRequest", vec![]);
        let child = id("fake::child", "Child", vec![]);
        let mut changed_allocator = graph.clone();
        let Some(Body::Struct(allocator_fields)) = changed_allocator.nodes.get_mut(&request) else {
            panic!("request struct")
        };
        allocator_fields[0].ty = external(
            "std::boxed::Box",
            vec![Ty::Own(child), external("fake::Allocator", vec![])],
        );
        assert_eq!(
            typed_box_fields(&changed_allocator),
            Err(Refusal::UnsupportedItem {
                module: "fake::request".to_owned(),
                item: "FakeRequest.child".to_owned(),
            }),
            "a custom allocator is outside the approved Box<T> row"
        );
        assert!(
            typed_box_fields(&graph).is_ok(),
            "restored graph is accepted"
        );

        let mut changed_duplicate = graph.clone();
        let Some(Body::Struct(duplicate_fields)) = changed_duplicate.nodes.get_mut(&request) else {
            panic!("request struct")
        };
        let duplicate = duplicate_fields[0].clone();
        duplicate_fields.push(duplicate);
        assert_eq!(
            typed_box_fields(&changed_duplicate),
            Err(Refusal::UnsupportedItem {
                module: "fake::request".to_owned(),
                item: "FakeRequest.child".to_owned(),
            }),
            "duplicate field ownership refuses rather than being deduplicated"
        );
        assert!(
            typed_box_fields(&graph).is_ok(),
            "restored graph is accepted"
        );

        let mut changed_pointee = graph.clone();
        let Some(Body::Struct(pointee_fields)) = changed_pointee.nodes.get_mut(&request) else {
            panic!("request struct")
        };
        pointee_fields[0].ty = external(
            "std::boxed::Box",
            vec![external("std::string::String", vec![])],
        );
        assert_eq!(
            typed_box_fields(&changed_pointee),
            Err(Refusal::UnsupportedItem {
                module: "fake::request".to_owned(),
                item: "FakeRequest.child".to_owned(),
            }),
            "unreviewed external pointee types refuse"
        );
        assert!(
            typed_box_fields(&graph).is_ok(),
            "restored graph is accepted"
        );

        let mut changed_presence = graph.clone();
        let generic = changed_presence
            .nodes
            .keys()
            .find(|id| id.module == "fake::presence" && !id.arguments.is_empty())
            .cloned()
            .expect("presence instantiation");
        let Some(Body::Enum(presence_variants)) = changed_presence.nodes.get_mut(&generic) else {
            panic!("presence enum")
        };
        presence_variants.push(Variant {
            name: "Extra".to_owned(),
            fields: vec![],
        });
        assert_eq!(
            typed_box_fields(&changed_presence),
            Err(Refusal::UnsupportedItem {
                module: "fake::presence".to_owned(),
                item: "Presence".to_owned(),
            }),
            "an unrecognized generic wrapper cannot hide or duplicate ownership"
        );
        assert!(
            typed_box_fields(&graph).is_ok(),
            "restored wrapper is accepted"
        );
    }
}
