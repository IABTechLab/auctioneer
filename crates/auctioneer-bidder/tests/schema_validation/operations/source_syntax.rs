//! Syntax DATA only. Parsing does not establish source identity or semantics.

use quote::ToTokens;
use std::str::from_utf8;

// Lexical DATA, not resolved calls, invocation counts or resource authority.
// Full expression tokens retain generics, nested operands and callback bodies.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct OriginalCall {
    pub function: String,
    pub ordinal: usize,
    pub expression: String,
    pub callee: String,
    pub receiver: Option<String>,
    pub arguments: Vec<String>,
}

pub(in crate::schema_validation) fn original_calls(
    _function: &str,
    _body: &syn::Block,
) -> Vec<OriginalCall> {
    Vec::new()
}

pub(in crate::schema_validation) fn parse_file(bytes: &[u8]) -> Result<syn::File, ()> {
    let source = from_utf8(bytes).map_err(|_error| ())?;
    syn::parse_file(source).map_err(|_error| ())
}

pub(in crate::schema_validation) fn tokens(value: &impl ToTokens) -> String {
    value.to_token_stream().to_string()
}

pub(in crate::schema_validation) fn literal_doc(attribute: &syn::Attribute) -> bool {
    if !matches!(&attribute.style, syn::AttrStyle::Outer) || !attribute.path().is_ident("doc") {
        return false;
    }
    let syn::Meta::NameValue(meta) = &attribute.meta else {
        return false;
    };
    matches!(&meta.value, syn::Expr::Lit(value) if matches!(&value.lit, syn::Lit::Str(_)))
}

pub(in crate::schema_validation) fn literal_root_doc(attribute: &syn::Attribute) -> bool {
    if !matches!(&attribute.style, syn::AttrStyle::Inner(_)) || !attribute.path().is_ident("doc") {
        return false;
    }
    let syn::Meta::NameValue(meta) = &attribute.meta else {
        return false;
    };
    matches!(&meta.value, syn::Expr::Lit(value)
        if value.attrs.is_empty() && matches!(&value.lit, syn::Lit::Str(_)))
}

pub(in crate::schema_validation) fn without_docs(mut item: syn::Item) -> syn::Item {
    if let syn::Item::Fn(function) = &mut item {
        function.attrs.retain(|attribute| !literal_doc(attribute));
        return item;
    }
    if let syn::Item::Const(constant) = &mut item {
        constant.attrs.retain(|attribute| !literal_doc(attribute));
        return item;
    }
    if let syn::Item::Struct(structure) = &mut item {
        structure.attrs.retain(|attribute| !literal_doc(attribute));
        for field in &mut structure.fields {
            field.attrs.retain(|attribute| !literal_doc(attribute));
        }
        return item;
    }
    if let syn::Item::Enum(enumeration) = &mut item {
        enumeration
            .attrs
            .retain(|attribute| !literal_doc(attribute));
        for variant in &mut enumeration.variants {
            variant.attrs.retain(|attribute| !literal_doc(attribute));
            for field in &mut variant.fields {
                field.attrs.retain(|attribute| !literal_doc(attribute));
            }
        }
        return item;
    }
    if let syn::Item::Impl(implementation) = &mut item {
        implementation
            .attrs
            .retain(|attribute| !literal_doc(attribute));
        for member in &mut implementation.items {
            if let syn::ImplItem::Fn(function) = member {
                function.attrs.retain(|attribute| !literal_doc(attribute));
            }
        }
    }
    item
}
