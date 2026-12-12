//! Bind idiomatic witness types to the resolved own-type graph before syntax checks.

use super::{empty_drop, field_move, generic_payload};
use crate::schema_validation::operations::source_syntax::{tokens, without_docs};
use crate::schema_validation::type_support::check_parent;
use crate::schema_validation::type_support::graph::{
    self, Body, Field, Graph, Id, SourceModule, Ty,
};
use quote::quote;
use std::collections::{BTreeMap, BTreeSet};
use syn::parse::Parser as _;
use syn::punctuated::Punctuated;
use syn::token::Comma;
use syn::visit_mut::{self, VisitMut};

pub(in crate::schema_validation::type_support) fn check(
    graph: &Graph,
    files: &[(&str, syn::File)],
) -> Result<Vec<(String, String)>, String> {
    let sources = files
        .iter()
        .map(|(module, file)| SourceModule { module, file })
        .collect::<Vec<_>>();
    let mut visited = BTreeSet::new();
    let mut missing = Vec::new();
    for (id, body) in &graph.nodes {
        let nominal = (id.module.clone(), id.name.clone());
        if !visited.insert(nominal.clone()) {
            continue;
        }
        let file = files
            .iter()
            .find(|(module, _)| *module == id.module)
            .map(|(_, file)| file)
            .ok_or_else(|| id.module.clone())?;
        let owner = syn::Ident::new(&id.name, proc_macro2::Span::call_site());
        let valid =
            if id.module == "auctioneer_openrtb::normalized" && id.name == "NormalizedBidRequest" {
                check_parent(&quote!(#file).to_string().into_bytes()).is_ok()
            } else if id.module == "auctioneer_openrtb::types::field" && id.name == "JsonField" {
                generic_witness(file, &sources, &id.module)
            } else if let Some(field) = witness_field(body, graph) {
                resolved_move(file, &sources, id, &owner, field)
            } else {
                scalar_witness(file, &owner)
            };
        if !valid {
            missing.push(nominal);
        }
    }
    Ok(missing)
}

fn definitely_noncopy(ty: &Ty, graph: &Graph) -> bool {
    match ty {
        Ty::External(name, children) => match *name {
            "std::string::String"
            | "std::boxed::Box"
            | "std::vec::Vec"
            | "serde_json::Map"
            | "serde_json::Value"
            | "std::collections::BTreeMap" => true,
            "core::option::Option" => children
                .iter()
                .any(|child| definitely_noncopy(child, graph)),
            _ => false,
        },
        Ty::Own(id) => match graph.nodes.get(id) {
            Some(Body::Struct(fields)) => fields
                .iter()
                .any(|field| definitely_noncopy(&field.ty, graph)),
            Some(Body::Enum(variants)) => variants
                .iter()
                .flat_map(|variant| &variant.fields)
                .any(|field| definitely_noncopy(&field.ty, graph)),
            None => false,
        },
        Ty::Parameter(_) => false,
    }
}

fn witness_field<'a>(body: &'a Body, graph: &Graph) -> Option<&'a Field> {
    let Body::Struct(fields) = body else {
        return None;
    };
    fields
        .iter()
        .find(|field| field.name == "other" && definitely_noncopy(&field.ty, graph))
        .or_else(|| {
            fields
                .iter()
                .find(|field| definitely_noncopy(&field.ty, graph))
        })
}

fn resolved_move(
    file: &syn::File,
    sources: &[SourceModule<'_>],
    id: &Id,
    owner: &syn::Ident,
    field: &Field,
) -> bool {
    let member = field.name.parse::<u32>().map_or_else(
        |_| syn::Member::Named(syn::Ident::new(&field.name, proc_macro2::Span::call_site())),
        |index| {
            syn::Member::Unnamed(syn::Index {
                index,
                span: proc_macro2::Span::call_site(),
            })
        },
    );
    let mut outputs = BTreeMap::new();
    for item in &file.items {
        if let syn::Item::Const(constant) = item
            && constant.ident == "_"
            && let syn::Type::FnPtr(function) = constant.ty.as_ref()
            && let syn::ReturnType::Type(_, output) = &function.output
        {
            outputs.entry(tokens(output)).or_insert(output.as_ref());
        }
    }
    outputs
        .into_values()
        .filter(|output| {
            graph::resolve_type(sources, &id.module, output).as_ref() == Ok(&field.ty)
                && field_move(file, owner, &member, output)
        })
        .count()
        == 1
}

fn scalar_witness(file: &syn::File, owner: &syn::Ident) -> bool {
    let scoped_item: syn::Item = syn::parse_quote! {
        const _: () = {
            use ::core::mem::needs_drop;
            ::core::assert!(!needs_drop::<#owner>(), "schema scalar must have no destructor");
        };
    };
    let scoped = scoped_scalar_tokens(scoped_item);
    let canonical: syn::Item = syn::parse_quote! {
        const _: () = ::core::assert!(!::core::mem::needs_drop::<#owner>());
    };
    let mut normalized = file.clone();
    for item in &mut normalized.items {
        if scoped_scalar_tokens(item.clone()) == scoped {
            *item = canonical.clone();
        }
    }
    empty_drop(&normalized, owner)
}

fn scoped_scalar_tokens(source: syn::Item) -> String {
    let mut item = without_docs(source);
    if let syn::Item::Const(constant) = &mut item
        && let syn::Expr::Block(body) = constant.expr.as_mut()
        && let [_, syn::Stmt::Macro(assertion)] = body.block.stmts.as_mut_slice()
        && let Ok(arguments) = Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated
            .parse2(assertion.mac.tokens.clone())
    {
        // Macro bodies retain source/quote-specific punctuation jointness until parsed.
        assertion.mac.tokens = quote!(#arguments);
    }
    tokens(&item)
}

struct QualifyOption;

impl VisitMut for QualifyOption {
    fn visit_path_mut(&mut self, i: &mut syn::Path) {
        visit_mut::visit_path_mut(self, i);
        if i.leading_colon.is_none()
            && let Some(first) = i.segments.first()
            && first.ident == "Option"
        {
            let mut qualified: syn::Path = syn::parse_quote!(::core::option::Option);
            if let Some(last) = qualified.segments.last_mut() {
                last.arguments = first.arguments.clone();
            }
            qualified
                .segments
                .extend(i.segments.iter().skip(1).cloned());
            *i = qualified;
        }
    }
}

fn generic_witness(file: &syn::File, sources: &[SourceModule<'_>], module: &str) -> bool {
    let option: syn::Type = syn::parse_quote!(Option<()>);
    if graph::resolve_type(sources, module, &option)
        != Ok(Ty::External(
            "core::option::Option",
            vec![Ty::External("()", Vec::new())],
        ))
    {
        return false;
    }
    let mut normalized = file.clone();
    for item in &mut normalized.items {
        if matches!(item, syn::Item::Fn(function) if function.sig.ident == "move_payload")
            || matches!(item, syn::Item::Const(constant) if constant.ident == "_" && matches!(constant.ty.as_ref(), syn::Type::FnPtr(_)))
        {
            QualifyOption.visit_item_mut(item);
            if let syn::Item::Fn(function) = item
                && let [syn::Stmt::Expr(syn::Expr::Match(payload), None)] =
                    function.block.stmts.as_mut_slice()
                && let Some(last) = payload.arms.last_mut()
            {
                // Only final-arm punctuation changes; the complete body must still match.
                last.comma = Some(Comma::default());
            }
        }
    }
    generic_payload(&normalized)
}

#[cfg(test)]
mod tests {
    use super::{check, generic_witness, scalar_witness};
    use crate::schema_validation::type_support::graph::{self, Root, SourceModule};

    #[test]
    fn idiomatic_witnesses_require_resolved_types_and_exact_scoped_primitives() {
        let file: syn::File = syn::parse_quote! {
            pub struct FakeOwner { pub message: String }
            const _: fn(FakeOwner) -> String = |value| value.message;
        };
        let inspect = |candidate: &syn::File| {
            let sources = [SourceModule {
                module: "fake",
                file: candidate,
            }];
            let graph = graph::derive(
                &sources,
                &[Root {
                    module: "fake",
                    name: "FakeOwner",
                }],
            )
            .unwrap();
            check(&graph, &[("fake", candidate.clone())]).unwrap()
        };
        assert_eq!(
            inspect(&file),
            Vec::new(),
            "resolved prelude output must supply the field witness"
        );
        let mut wrong = file.clone();
        let syn::Item::Const(witness) = &mut wrong.items[1] else {
            panic!("fixture witness")
        };
        witness.ty = syn::parse_quote!(fn(FakeOwner) -> Vec<u8>);
        assert_eq!(
            inspect(&wrong),
            vec![("fake".into(), "FakeOwner".into())],
            "a different resolved return type is not a witness"
        );
        assert_eq!(
            inspect(&file),
            Vec::new(),
            "restored type binding must pass"
        );
        let scalar: syn::File = syn::parse_quote! {
            const _: () = {
                use ::core::mem::needs_drop;
                ::core::assert!(!needs_drop::<FakeScalar>(), "schema scalar must have no destructor");
            };
        };
        let owner = syn::parse_quote!(FakeScalar);
        assert!(
            scalar_witness(&scalar, &owner),
            "the exact locally bound primitive must pass"
        );
        let changed: syn::File = syn::parse_quote! {
            const _: () = {
                use fake::needs_drop;
                ::core::assert!(!needs_drop::<FakeScalar>(), "schema scalar must have no destructor");
            };
        };
        assert!(
            !scalar_witness(&changed, &owner),
            "a replacement primitive must refuse"
        );
        assert!(
            scalar_witness(&scalar, &owner),
            "restored primitive binding must pass"
        );
        let generic: syn::File = syn::parse_quote! {
            enum JsonField<T> { Missing, Null, Value(T) }
            fn move_payload<T>(value: JsonField<T>) -> Option<T> {
                match value { JsonField::Missing | JsonField::Null => Option::None, JsonField::Value(payload) => Option::Some(payload) }
            }
            const _: fn(JsonField<()>) -> Option<()> = move_payload::<()>;
        };
        let valid = |candidate: &syn::File| {
            generic_witness(
                candidate,
                &[SourceModule {
                    module: "fake",
                    file: candidate,
                }],
                "fake",
            )
        };
        assert!(
            valid(&generic),
            "unshadowed prelude Option must normalize to its resolved identity"
        );
        let mut shadowed = generic.clone();
        shadowed.items.push(syn::parse_quote!(
            struct Option<T> {
                field: T,
            }
        ));
        assert!(
            !valid(&shadowed),
            "a same-spelling own Option must never normalize as core Option"
        );
        assert!(valid(&generic), "restored Option binding must pass");
    }
}
