//! Syntax DATA only. Parsing does not establish source identity or semantics.

use crate::schema_validation::work;
use proc_macro2::TokenStream;
use quote::ToTokens;
use serde::Serialize;
use std::cell::RefCell;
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
    SOURCE_SYNTAX.with(|cache| cache.borrow_mut().parse_with(bytes, fresh_file))
}

thread_local! {
    // Syn syntax is thread-local data; every source/receipt check still runs.
    static SOURCE_SYNTAX: RefCell<SyntaxDataCache> = RefCell::new(SyntaxDataCache::new(
        work::syntax_context_bytes().chain(work::syntax_caller_bytes()),
    ));
}

fn fresh_file(bytes: &[u8]) -> Result<syn::File, ()> {
    let source = from_utf8(bytes).map_err(|_error| ())?;
    syn::parse_file(source).map_err(|_error| ())
}

struct SyntaxDataEntry {
    bytes: &'static [u8],
    parsed: Option<syn::File>,
}

// Finite raw syntax DATA. No source identity, interpreted recipe or verdict.
struct SyntaxDataCache {
    entries: Vec<SyntaxDataEntry>,
}

impl SyntaxDataCache {
    fn new(pristine: impl Iterator<Item = &'static [u8]>) -> Self {
        Self {
            entries: pristine
                .map(|bytes| SyntaxDataEntry {
                    bytes,
                    parsed: None,
                })
                .collect(),
        }
    }

    fn parse_with(
        &mut self,
        bytes: &[u8],
        mut parse: impl FnMut(&[u8]) -> Result<syn::File, ()>,
    ) -> Result<syn::File, ()> {
        let Some(entry) = self.entries.iter_mut().find(|entry| entry.bytes == bytes) else {
            return parse(bytes);
        };
        if let Some(parsed) = &entry.parsed {
            return Ok(parsed.clone());
        }
        let parsed = parse(bytes)?;
        entry.parsed = Some(parsed.clone());
        Ok(parsed)
    }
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

#[cfg(test)]
mod tests {
    use super::{SyntaxDataCache, fresh_file};
    use crate::schema_validation::work;
    use std::cell::Cell;

    const PRISTINE: &[u8] = b"fn alpha() {}";

    fn counted(
        cache: &mut SyntaxDataCache,
        bytes: &[u8],
        calls: &Cell<usize>,
    ) -> Result<syn::File, ()> {
        cache.parse_with(bytes, |input| {
            calls.set(calls.get().checked_add(1).unwrap());
            fresh_file(input)
        })
    }

    fn function_name(file: &syn::File) -> String {
        let [syn::Item::Fn(function)] = file.items.as_slice() else {
            panic!("exactly one function fixture required");
        };
        function.sig.ident.to_string()
    }

    #[test]
    fn pristine_syntax_is_parsed_once_per_cache_without_caching_a_verdict() {
        let mut cache = SyntaxDataCache::new([PRISTINE].into_iter());
        let calls = Cell::new(0_usize);
        assert_eq!(
            function_name(&counted(&mut cache, PRISTINE, &calls).unwrap()),
            "alpha"
        );
        assert_eq!(
            function_name(&counted(&mut cache, PRISTINE, &calls).unwrap()),
            "alpha"
        );
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn consumer_ast_mutation_cannot_poison_the_pristine_syntax() {
        let mut cache = SyntaxDataCache::new([PRISTINE].into_iter());
        let calls = Cell::new(0_usize);
        let mut first = counted(&mut cache, PRISTINE, &calls).unwrap();
        first.items.clear();
        let second = counted(&mut cache, PRISTINE, &calls).unwrap();
        assert_eq!(function_name(&second), "alpha");
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn complete_bytes_not_token_equivalence_select_reusable_syntax() {
        let mut cache = SyntaxDataCache::new([PRISTINE].into_iter());
        let calls = Cell::new(0_usize);
        let original = counted(&mut cache, PRISTINE, &calls).unwrap();
        for input in [b" fn alpha() {}".as_slice(), b"fn beta() {}".as_slice()] {
            for _attempt in 0_usize..2 {
                let changed = counted(&mut cache, input, &calls).unwrap();
                assert_eq!(
                    function_name(&changed),
                    if input[0] == b' ' { "alpha" } else { "beta" }
                );
            }
        }
        let restored = counted(&mut cache, PRISTINE, &calls).unwrap();
        assert_eq!(function_name(&original), "alpha");
        assert_eq!(function_name(&restored), "alpha");
        assert_eq!(calls.get(), 5);
        assert_eq!(cache.entries.len(), 1);
        assert_eq!(cache.entries[0].bytes, PRISTINE);
    }

    #[test]
    fn malformed_and_invalid_utf8_inputs_never_become_cached_results() {
        for input in [b"fn {".as_slice(), b"\xff".as_slice()] {
            let mut cache = SyntaxDataCache::new([input].into_iter());
            let calls = Cell::new(0_usize);
            for _attempt in 0_usize..2 {
                assert_eq!(counted(&mut cache, input, &calls).map(|_file| ()), Err(()));
            }
            assert_eq!(calls.get(), 2);
            assert!(cache.entries[0].parsed.is_none());
        }
    }

    #[test]
    fn cache_instances_and_empty_inventories_have_independent_parse_histories() {
        let mut first = SyntaxDataCache::new([PRISTINE].into_iter());
        let mut second = SyntaxDataCache::new([PRISTINE].into_iter());
        let mut empty = SyntaxDataCache::new([].into_iter());
        let calls = Cell::new(0_usize);
        counted(&mut first, PRISTINE, &calls).unwrap();
        counted(&mut second, PRISTINE, &calls).unwrap();
        for _attempt in 0_usize..2 {
            counted(&mut empty, PRISTINE, &calls).unwrap();
        }
        assert_eq!(calls.get(), 4);
        assert!(empty.entries.is_empty());
    }

    #[test]
    fn syntax_inventory_uses_existing_context_and_caller_byte_declarations_only() {
        let cache =
            SyntaxDataCache::new(work::syntax_context_bytes().chain(work::syntax_caller_bytes()));
        assert!(
            cache
                .entries
                .iter()
                .any(|entry| entry.bytes == include_bytes!("../../../src/schema/native.rs"))
        );
        assert!(
            cache.entries.iter().any(|entry| entry.bytes
                == include_bytes!("../../../../auctioneer-runtime/src/budget.rs"))
        );
        assert!(cache.entries.iter().all(|entry| entry.parsed.is_none()));
    }
}
