//! Syntax DATA only. Parsing does not establish source identity or semantics.

use proc_macro2::TokenStream;
use quote::ToTokens;
use serde::Serialize;
use std::fmt::{self, Debug, Formatter};
use std::ops::{Deref, DerefMut};
use std::str::from_utf8;
use syn::parse::{ParseStream, Parser as _};
use syn::visit_mut::{self, VisitMut as _};

// Retain syntax without enabling syn's optional extra-traits feature. Equality
// follows this recognizer's existing complete-token contract, never byte/source
// identity, resolved meaning, or qualification authority.
#[derive(Clone)]
pub(in crate::schema_validation) struct Ast<T>(T);

impl<T> Ast<T> {
    pub(in crate::schema_validation) fn into_syntax(self) -> T {
        self.0
    }
}

impl<T> From<T> for Ast<T> {
    fn from(syntax: T) -> Self {
        Self(syntax)
    }
}

impl<T> Deref for Ast<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T> DerefMut for Ast<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}

impl<T: ToTokens> ToTokens for Ast<T> {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        self.0.to_tokens(tokens);
    }
}

impl<T: ToTokens> Debug for Ast<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Ast").field(&tokens(&self.0)).finish()
    }
}

impl<T: ToTokens> PartialEq for Ast<T> {
    fn eq(&self, other: &Self) -> bool {
        tokens(&self.0) == tokens(&other.0)
    }
}

impl<T: ToTokens> Eq for Ast<T> {}

// Lexical DATA, not resolved calls, invocation counts or resource authority.
// Full expression tokens retain generics, nested operands and callback bodies.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub(in crate::schema_validation) struct OriginalCall {
    pub function: String,
    pub ordinal: usize,
    pub expression: String,
    pub callee: String,
    pub receiver: Option<String>,
    pub arguments: Vec<String>,
}

pub(in crate::schema_validation) fn original_calls(
    function: &str,
    body: &syn::Block,
) -> Vec<OriginalCall> {
    // Visit a syntax-only clone without rewriting it. Classification refusal
    // cannot truncate this separate lexical observation of the selected body.
    let mut syntax = body.clone();
    let mut census = OriginalCalls {
        function,
        calls: Vec::new(),
    };
    census.visit_block_mut(&mut syntax);
    census.calls
}

pub(in crate::schema_validation) fn original_expression_calls(
    function: &str,
    expression: &syn::Expr,
) -> Vec<OriginalCall> {
    let mut syntax = expression.clone();
    let mut census = OriginalCalls {
        function,
        calls: Vec::new(),
    };
    census.visit_expr_mut(&mut syntax);
    census.calls
}

// Keep the supported macro grammar shared with the semantic lowerer. Neither
// caller expands arbitrary macros or supplies meaning to an unknown pattern.
pub(super) fn matches_input(mac: &syn::Macro) -> syn::Result<(syn::Expr, syn::Pat)> {
    let parser = |input: ParseStream<'_>| {
        let value: syn::Expr = input.parse()?;
        input.parse::<syn::Token![,]>()?;
        let pattern = syn::Pat::parse_multi_with_leading_vert(input)?;
        if !input.is_empty() {
            input.parse::<syn::Token![,]>()?;
        }
        Ok((value, pattern))
    };
    parser.parse2(mac.tokens.clone())
}

struct OriginalCalls<'a> {
    function: &'a str,
    calls: Vec<OriginalCall>,
}

impl visit_mut::VisitMut for OriginalCalls<'_> {
    fn visit_expr_call_mut(&mut self, i: &mut syn::ExprCall) {
        self.calls.push(OriginalCall {
            function: self.function.to_owned(),
            ordinal: self.calls.len(),
            expression: tokens(i),
            callee: tokens(&i.func),
            receiver: None,
            arguments: i.args.iter().map(tokens).collect(),
        });
        visit_mut::visit_expr_call_mut(self, i);
    }

    fn visit_expr_method_call_mut(&mut self, i: &mut syn::ExprMethodCall) {
        self.calls.push(OriginalCall {
            function: self.function.to_owned(),
            ordinal: self.calls.len(),
            expression: tokens(i),
            callee: i.method.to_string(),
            receiver: Some(tokens(&i.receiver)),
            arguments: i.args.iter().map(tokens).collect(),
        });
        visit_mut::visit_expr_method_call_mut(self, i);
    }

    fn visit_macro_mut(&mut self, i: &mut syn::Macro) {
        // This hook covers both expression and semicolon-terminated statement
        // macros; walking only ExprMacro would miss the latter entrypoint.
        if i.path.is_ident("matches")
            && let Ok((mut operand, _)) = matches_input(i)
        {
            self.visit_expr_mut(&mut operand);
        }
    }

    // A declaration is not an invocation in the enclosing function. Its own
    // body needs an independently selected function identity and ordinal.
    fn visit_item_mut(&mut self, _i: &mut syn::Item) {}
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
