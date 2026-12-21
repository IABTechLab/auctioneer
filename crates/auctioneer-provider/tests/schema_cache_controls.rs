//! Generated explicit-cache behavior, not a complete resource qualification.

#![cfg(not(target_arch = "wasm32"))]

#[cfg(test)]
fn target(value: &str) -> bool {
    value == "allowed"
}

#[cfg(test)]
fn test_panic(value: &str) -> bool {
    assert_ne!(value, "panic", "deliberately injected callback panic");
    value == "allowed"
}

#[cfg(test)]
use std::cell::Cell;

#[cfg(test)]
thread_local! {
    static FORMAT_CALLS: Cell<Option<usize>> = const { Cell::new(None) };
}

#[cfg(test)]
fn counted_format(value: &str) -> bool {
    FORMAT_CALLS.with(|calls| {
        let count = calls
            .get()
            .expect("a counted validation owns the callback counter");
        calls.set(Some(count.checked_add(1).unwrap()));
    });
    assert_ne!(
        value, "panic",
        "deliberately injected counted callback panic"
    );
    value == "allowed"
}

#[cfg(test)]
mod tests {
    use quote::quote;
    use serde_json::json;
    use std::any::Any;
    use std::cell::Cell;
    use std::collections::BTreeSet;
    use std::fs;
    use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
    use std::path::Path;
    use std::process::Command;
    use std::sync::Barrier;
    use std::thread::{self, LocalKey};
    use syn::visit_mut::{self, VisitMut};

    fn expanded(schema: &serde_json::Value, options: &str) -> syn::File {
        let literal = syn::LitStr::new(&schema.to_string(), proc_macro2::Span::call_site())
            .token()
            .to_string();
        let attributes = format!("schema = {literal}, {options}");
        syn::parse2(jsonschema_macros_core::expand(
            attributes.parse().unwrap(),
            "pub struct Control;".parse().unwrap(),
        ))
        .unwrap()
    }

    fn expansion_error(options: &str) -> String {
        let syntax = expanded(&json!({}), options);
        let errors: Vec<_> = syntax
            .items
            .iter()
            .filter_map(|item| {
                let syn::Item::Macro(mac) = item else {
                    return None;
                };
                mac.mac
                    .path
                    .segments
                    .last()
                    .is_some_and(|segment| segment.ident == "compile_error")
                    .then(|| mac.mac.parse_body::<syn::LitStr>().unwrap().value())
            })
            .collect();
        assert_eq!(errors.len(), 1, "expected one compiler refusal");
        errors.into_iter().next().unwrap()
    }

    #[test]
    fn repeated_and_collapsed_patterns_cannot_bypass_engine_construction_limits() {
        use quote::quote;

        struct Refusals(Vec<String>);
        impl VisitMut for Refusals {
            fn visit_macro_mut(&mut self, i: &mut syn::Macro) {
                if i.path.is_ident("compile_error") {
                    self.0.push(i.parse_body::<syn::LitStr>().unwrap().value());
                }
                visit_mut::visit_macro_mut(self, i);
            }
        }

        for pattern in ["^[a-z]{1,10000000}$", "a{1,10000000}"] {
            for explicit in [false, true] {
                for configured in [false, true] {
                    let mut builder = regex::RegexBuilder::new(pattern);
                    let limits = if configured {
                        builder.size_limit(0x0001_0000).dfa_size_limit(0x0001_0000);
                        quote!(size_limit = 65_536, dfa_size_limit = 65_536,)
                    } else {
                        quote!()
                    };
                    assert!(builder.build().is_err(), "engine must refuse {pattern}");
                    let cache = explicit.then(|| quote!(cache = explicit,));
                    let schema = syn::LitStr::new(
                        &json!({"type": "string", "pattern": pattern}).to_string(),
                        proc_macro2::Span::call_site(),
                    );
                    let mut syntax: syn::File = syn::parse2(jsonschema_macros_core::expand(
                        quote!(
                            schema = #schema, draft = Draft4,
                            pattern_options = { engine = regex, #cache #limits },
                            methods = { is_valid = true, validate = false, iter_errors = false, evaluate = false }
                        ),
                        quote!(
                            pub struct BoundedPattern;
                        ),
                    ))
                    .unwrap();
                    let mut errors = Refusals(Vec::new());
                    errors.visit_file_mut(&mut syntax);
                    assert_eq!(
                        errors.0,
                        [format!("Invalid `pattern` regular expression: {pattern}")],
                        "pattern={pattern}, explicit={explicit}, configured={configured}"
                    );
                }
            }
        }
    }

    fn inline_control_items(syntax: &syn::File) -> impl Iterator<Item = &syn::Item> {
        syntax
            .items
            .iter()
            .filter_map(|candidate| {
                let syn::Item::Mod(module) = candidate else {
                    return None;
                };
                module.content.as_ref().map(|(_, items)| items)
            })
            .flatten()
    }

    fn expected_memo_functions(expected: &BTreeSet<&str>) -> BTreeSet<String> {
        let mut expected_functions = BTreeSet::new();
        if expected.contains("results") {
            expected_functions.extend([
                "__ref_memo_key",
                "__ref_memo_end_scalar",
                "__ref_memo_clear_scalar",
                "__ref_memo_clear",
                "__ref_memo_clear_in_scope",
                "__ref_memo_is_valid",
                "__ref_memo_is_valid_in_scope",
            ]);
        }
        if expected.contains("scopes") {
            expected_functions.insert("__ref_memo_scope");
        }
        if expected.contains("key_results") {
            expected_functions.extend([
                "__ref_memo_clear_evaluated",
                "__ref_memo_cut",
                "__ref_memo_key_evaluated",
                "__ref_memo_item_evaluated",
            ]);
        }
        expected_functions.into_iter().map(str::to_owned).collect()
    }

    #[test]
    fn reference_and_evaluated_memo_state_is_conditional_and_context_owned() {
        use quote::quote;
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let refs: serde_json::Value = serde_json::from_slice(
            &fs::read(root.join("tests/support/fake_bidder/schemas/cache/revisited.json")).unwrap(),
        )
        .unwrap();
        let evaluated = json!({"type":"object", "$ref":"#/$defs/base",
            "$defs":{"base":{"properties":{"a":{}}}}, "unevaluatedProperties":false});
        let mut mixed: serde_json::Value = serde_json::from_slice(
            &fs::read(root.join("tests/support/fake_bidder/schemas/cache/scoped-revisited.json"))
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            mixed["$defs"]["node"]
                .as_object_mut()
                .unwrap()
                .remove("additionalProperties"),
            Some(json!(false))
        );
        mixed["$defs"]["node"]["unevaluatedProperties"] = json!(false);
        mixed["unevaluatedProperties"] = json!(false);
        for (schema, expected) in [
            (json!({"type":"string"}), BTreeSet::new()),
            (
                refs,
                BTreeSet::from([
                    "visits",
                    "results",
                    "scoped_results",
                    "scopes",
                    "scalar_scopes",
                ]),
            ),
            (
                evaluated,
                BTreeSet::from(["visits", "key_results", "item_results", "cuts"]),
            ),
            (
                mixed,
                BTreeSet::from([
                    "visits",
                    "results",
                    "scoped_results",
                    "scalar_scopes",
                    "scopes",
                    "key_results",
                    "item_results",
                    "cuts",
                ]),
            ),
        ] {
            let literal = syn::LitStr::new(&schema.to_string(), proc_macro2::Span::call_site());
            let syntax: syn::File = syn::parse2(jsonschema_macros_core::expand(
                quote! { schema = #literal, draft = Draft202012,
                    pattern_options = { engine = regex, cache = explicit },
                    methods = { is_valid = true, validate = false, iter_errors = false, evaluate = false }
                }, quote! { struct MemoGroups; },
            )).unwrap();
            let memo: Vec<_> = inline_control_items(&syntax)
                .filter_map(|item| {
                    let syn::Item::Struct(definition) = item else {
                        return None;
                    };
                    (definition.ident == "__RefMemo").then_some(definition)
                })
                .collect();
            assert_eq!(memo.len(), usize::from(!expected.is_empty()));
            let fields: BTreeSet<_> = memo
                .iter()
                .flat_map(|item| item.fields.iter())
                .map(|field| field.ident.as_ref().unwrap().to_string())
                .collect();
            let functions: BTreeSet<_> = inline_control_items(&syntax)
                .filter_map(|item| {
                    let syn::Item::Fn(function) = item else {
                        return None;
                    };
                    function
                        .sig
                        .ident
                        .to_string()
                        .starts_with("__ref_memo_")
                        .then(|| function.sig.ident.to_string())
                })
                .collect();
            assert_eq!(functions, expected_memo_functions(&expected));
            assert_eq!(
                fields,
                expected.into_iter().map(str::to_owned).collect(),
                "{schema}"
            );
        }
    }

    #[derive(Default)]
    struct ClosedMemoCalls {
        errors: Vec<String>,
        callbacks: usize,
        memo: bool,
    }
    impl VisitMut for ClosedMemoCalls {
        fn visit_macro_mut(&mut self, i: &mut syn::Macro) {
            if i.path
                .segments
                .last()
                .is_some_and(|part| part.ident == "compile_error")
            {
                self.errors
                    .push(i.parse_body::<syn::LitStr>().unwrap().value());
            }
            visit_mut::visit_macro_mut(self, i);
        }
        fn visit_expr_call_mut(&mut self, i: &mut syn::ExprCall) {
            if matches!(i.func.as_ref(), syn::Expr::Path(path)
                if path.path.segments.iter().map(|part| part.ident.to_string()).eq(["crate","target"]))
            {
                self.callbacks = self.callbacks.checked_add(1).unwrap();
            }
            visit_mut::visit_expr_call_mut(self, i);
        }
        fn visit_item_struct_mut(&mut self, i: &mut syn::ItemStruct) {
            self.memo |= i.ident == "__RefMemo";
            visit_mut::visit_item_struct_mut(self, i);
        }
    }
    fn inspect_closed_memo(
        schema: &serde_json::Value,
        callback: &proc_macro2::TokenStream,
    ) -> ClosedMemoCalls {
        let schema_literal = syn::LitStr::new(&schema.to_string(), proc_macro2::Span::call_site());
        let mut syntax: syn::File = syn::parse2(jsonschema_macros_core::expand(
            quote! {
                schema=#schema_literal,draft=Draft202012,validate_formats=true,
                formats={"named" => #callback},pattern_options={engine=regex,cache=explicit},
                methods={is_valid=true,validate=false,iter_errors=false,evaluate=false}
            },
            quote! { struct ClosedMemo; },
        ))
        .unwrap();
        let mut result = ClosedMemoCalls::default();
        result.visit_file_mut(&mut syntax);
        result
    }

    #[test]
    fn closed_memo_lowering_rejects_unknown_wrong_arity_and_unemitted_operations() {
        use quote::quote;
        let mut refs: serde_json::Value = serde_json::from_slice(
            &fs::read(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("tests/support/fake_bidder/schemas/cache/revisited.json"),
            )
            .unwrap(),
        )
        .unwrap();
        refs["$defs"]["node"]["properties"]["value"] = json!({"type":"string","format":"named"});
        let evaluated = json!({"type":"object","$ref":"#/$defs/base",
            "$defs":{"base":{"properties":{"a":{"type":"string","format":"named"}}}},"unevaluatedProperties":false});
        for (schema, operations) in [
            (
                refs,
                vec![
                    quote!(::__ref_memo::clear),
                    quote!(::__ref_memo::clear_in_scope),
                    quote!(::__ref_memo::is_valid),
                    quote!(::__ref_memo::is_valid_in_scope),
                ],
            ),
            (
                evaluated,
                vec![
                    quote!(::__ref_memo::clear_evaluated),
                    quote!(::__ref_memo::cut),
                    quote!(::__ref_memo::key_evaluated),
                    quote!(::__ref_memo::item_evaluated),
                ],
            ),
        ] {
            let positive = inspect_closed_memo(&schema, &quote!(crate::target));
            assert!(positive.errors.is_empty() && positive.callbacks > 0 && positive.memo);
            let unknown = inspect_closed_memo(&schema, &quote!(::__ref_memo::unknown));
            assert_eq!(
                unknown.errors,
                ["explicit cache lowering: unknown reference memo operation"]
            );
            for callback in operations {
                let negative = inspect_closed_memo(&schema, &callback);
                assert_eq!(
                    negative.errors,
                    ["explicit cache lowering: unexpected reference memo arity"]
                );
            }
        }
        let plain = json!({"type":"string","format":"named"});
        let positive = inspect_closed_memo(&plain, &quote!(crate::target));
        assert!(positive.errors.is_empty() && positive.callbacks > 0 && !positive.memo);
        let missing = inspect_closed_memo(&plain, &quote!(::__ref_memo::scope));
        assert_eq!(
            missing.errors,
            ["explicit cache lowering: reference memo operation outside emitted group"]
        );
    }

    #[test]
    fn direct_automata_dependency_preserves_the_locked_engine_feature_closure() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let output = Command::new("cargo")
            .args(["metadata", "--offline", "--locked", "--format-version", "1"])
            .current_dir(root)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        let metadata: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        let features = engine_features(&metadata).unwrap();
        assert_eq!(
            features,
            BTreeSet::from([
                "alloc",
                "dfa-onepass",
                "dfa-search",
                "hybrid",
                "meta",
                "nfa",
                "nfa-backtrack",
                "nfa-pikevm",
                "nfa-thompson",
                "perf",
                "perf-inline",
                "perf-literal",
                "perf-literal-multisubstring",
                "perf-literal-substring",
                "std",
                "syntax",
                "unicode",
                "unicode-age",
                "unicode-bool",
                "unicode-case",
                "unicode-gencat",
                "unicode-perl",
                "unicode-script",
                "unicode-segment",
                "unicode-word-boundary",
            ])
        );
    }

    fn engine_features(metadata: &serde_json::Value) -> Result<BTreeSet<&str>, &'static str> {
        let packages = metadata["packages"]
            .as_array()
            .ok_or("engine package identity")?;
        let mut matching = packages
            .iter()
            .filter(|package| package["name"].as_str() == Some("regex-automata"));
        let package = matching.next().ok_or("engine package identity")?;
        if matching.next().is_some() || package["version"].as_str() != Some("0.4.19") {
            return Err("engine package identity");
        }
        let id = package["id"]
            .as_str()
            .filter(|id| !id.is_empty())
            .ok_or("engine package identity")?;
        let nodes = metadata["resolve"]["nodes"]
            .as_array()
            .ok_or("engine feature node")?;
        let mut matching_nodes = nodes.iter().filter(|node| node["id"].as_str() == Some(id));
        let node = matching_nodes.next().ok_or("engine feature node")?;
        if matching_nodes.next().is_some() {
            return Err("engine feature node");
        }
        let features = node["features"].as_array().ok_or("engine feature node")?;
        let actual = features
            .iter()
            .map(|value| value.as_str().ok_or("engine feature node"))
            .collect::<Result<BTreeSet<_>, _>>()?;
        if actual.len() != features.len() {
            return Err("engine feature node");
        }
        Ok(actual)
    }

    #[test]
    fn feature_resolution_refuses_missing_duplicate_and_wrong_packages() {
        let original = json!({"packages": [{"name": "regex-automata", "version": "0.4.19", "id": "path+file:///reviewed#regex-automata@0.4.19"}], "resolve": {"nodes": [{"id": "path+file:///reviewed#regex-automata@0.4.19", "features": ["alloc"]}]}});
        assert_eq!(engine_features(&original), Ok(BTreeSet::from(["alloc"])));
        let mut missing_package = original.clone();
        missing_package["packages"] = json!([]);
        assert_eq!(
            engine_features(&missing_package),
            Err("engine package identity")
        );
        let mut duplicate_package = original.clone();
        duplicate_package["packages"]
            .as_array_mut()
            .unwrap()
            .push(original["packages"][0].clone());
        assert_eq!(
            engine_features(&duplicate_package),
            Err("engine package identity")
        );
        for (field, value) in [
            ("name", "regex"),
            ("version", "0.4.17"),
            ("id", "another-package"),
        ] {
            let mut changed = original.clone();
            changed["packages"][0][field] = json!(value);
            assert_eq!(
                engine_features(&changed),
                Err(if field == "id" {
                    "engine feature node"
                } else {
                    "engine package identity"
                }),
                "{field}"
            );
        }
        let mut duplicate_node = original.clone();
        duplicate_node["resolve"]["nodes"]
            .as_array_mut()
            .unwrap()
            .push(original["resolve"]["nodes"][0].clone());
        assert_eq!(engine_features(&duplicate_node), Err("engine feature node"));
        let mut missing_node = original;
        missing_node["resolve"]["nodes"] = json!([]);
        assert_eq!(engine_features(&missing_node), Err("engine feature node"));
    }

    #[test]
    fn cache_options_refuse_unknown_or_duplicate_policy_values() {
        assert_eq!(
            expansion_error("pattern_options = { engine = regex, cache = hidden }"),
            "Unknown cache policy. Expected `explicit`"
        );
        assert_eq!(
            expansion_error(
                "pattern_options = { engine = regex, cache = explicit, cache = explicit }"
            ),
            "Duplicate pattern_options key: `cache`"
        );
    }

    #[test]
    fn explicit_cache_refuses_incompatible_backends_engines_and_error_methods() {
        for (options, expected) in [
            (
                "pattern_options = { engine = fancy_regex, cache = explicit }",
                "`cache = explicit` requires `engine = regex`",
            ),
            (
                "backend = Pyo3, pattern_options = { engine = regex, cache = explicit }",
                "`cache = explicit` requires `backend = SerdeJson`",
            ),
            (
                "pattern_options = { engine = regex, cache = explicit }",
                "`cache = explicit` requires boolean-only methods: `is_valid = true, validate = false, iter_errors = false, evaluate = false`",
            ),
            (
                "pattern_options = { engine = regex, cache = explicit }, methods = { is_valid = true, validate = true, iter_errors = false, evaluate = false }",
                "`cache = explicit` requires boolean-only methods: `is_valid = true, validate = false, iter_errors = false, evaluate = false`",
            ),
            (
                "pattern_options = { engine = regex, cache = explicit }, methods = { is_valid = true, validate = false, iter_errors = true, evaluate = false }",
                "`cache = explicit` requires boolean-only methods: `is_valid = true, validate = false, iter_errors = false, evaluate = false`",
            ),
            (
                "pattern_options = { engine = regex, cache = explicit }, methods = { is_valid = true, validate = false, iter_errors = false, evaluate = true }",
                "`cache = explicit` requires boolean-only methods: `is_valid = true, validate = false, iter_errors = false, evaluate = false`",
            ),
            (
                "pattern_options = { engine = regex, cache = explicit }, methods = { is_valid = false, validate = false, iter_errors = false, evaluate = false }",
                "At least one of `is_valid`, `validate`, `iter_errors`, or `evaluate` must be enabled",
            ),
        ] {
            assert_eq!(expansion_error(options), expected, "{options}");
        }
    }

    #[derive(Default)]
    struct GeneratedShape {
        regexes: BTreeSet<String>,
        caches: BTreeSet<String>,
        searches: usize,
        pooled: Vec<String>,
        thread_locals: usize,
        boolean_helpers: usize,
        ambient_reference_memos: usize,
        reference_memo_contexts: usize,
    }

    #[expect(
        clippy::missing_trait_methods,
        reason = "Syn visitors intentionally inherit traversal for nodes they do not inspect"
    )]
    impl VisitMut for GeneratedShape {
        fn visit_item_static_mut(&mut self, i: &mut syn::ItemStatic) {
            if i.ident.to_string().ends_with("_REGEX") {
                assert!(self.regexes.insert(i.ident.to_string()));
            }
            visit_mut::visit_item_static_mut(self, i);
        }

        fn visit_item_struct_mut(&mut self, i: &mut syn::ItemStruct) {
            if i.ident == "__RefMemo" {
                self.reference_memo_contexts = self.reference_memo_contexts.checked_add(1).unwrap();
            }
            if i.ident == "__SearchCache" {
                for field in &i.fields {
                    if let syn::Type::Path(path) = &field.ty
                        && path.path.segments.last().unwrap().ident == "Cache"
                    {
                        assert!(
                            self.caches
                                .insert(field.ident.as_ref().unwrap().to_string())
                        );
                    }
                }
            }
            visit_mut::visit_item_struct_mut(self, i);
        }

        fn visit_expr_call_mut(&mut self, i: &mut syn::ExprCall) {
            if matches!(i.func.as_ref(), syn::Expr::Path(path)
                if path.path.segments.first().is_some_and(|segment| segment.ident == "__ref_memo"))
            {
                self.ambient_reference_memos = self.ambient_reference_memos.checked_add(1).unwrap();
            }
            visit_mut::visit_expr_call_mut(self, i);
        }

        fn visit_expr_method_call_mut(&mut self, i: &mut syn::ExprMethodCall) {
            match i.method.to_string().as_str() {
                "search_half_with" => {
                    self.searches = self.searches.checked_add(1).unwrap();
                    assert_eq!(i.args.len(), 2);
                    let syn::Expr::Reference(cache) = &i.args[0] else {
                        panic!("search must borrow its owned cache");
                    };
                    assert!(cache.mutability.is_some());
                    let syn::Expr::Field(field) = cache.expr.as_ref() else {
                        panic!("search must select an owned cache field");
                    };
                    assert!(
                        matches!(field.base.as_ref(), syn::Expr::Path(path) if path.path.is_ident("__cache"))
                    );
                }
                "is_match" | "search" | "search_half" | "clone" => {
                    self.pooled.push(i.method.to_string());
                }
                _ => {}
            }
            visit_mut::visit_expr_method_call_mut(self, i);
        }

        fn visit_item_macro_mut(&mut self, i: &mut syn::ItemMacro) {
            if i.mac.path.segments.last().unwrap().ident == "thread_local" {
                self.thread_locals = self.thread_locals.checked_add(1).unwrap();
            }
            visit_mut::visit_item_macro_mut(self, i);
        }

        fn visit_item_fn_mut(&mut self, i: &mut syn::ItemFn) {
            if i.sig.ident != "initialize_regexes"
                && matches!(&i.sig.output, syn::ReturnType::Type(_, ty) if matches!(ty.as_ref(), syn::Type::Path(path) if path.path.is_ident("bool")))
            {
                self.boolean_helpers = self.boolean_helpers.checked_add(1).unwrap();
                let syn::FnArg::Typed(input) = i.sig.inputs.last().unwrap() else {
                    panic!("boolean helper has no context parameter");
                };
                assert!(
                    matches!(input.ty.as_ref(), syn::Type::Reference(reference) if reference.mutability.is_some() && matches!(reference.elem.as_ref(), syn::Type::Path(path) if path.path.is_ident("__SearchCache")))
                );
            }
            visit_mut::visit_item_fn_mut(self, i);
        }
    }

    #[test]
    fn generated_pattern_caches_biject_with_deduplicated_helpers_without_ambient_searches() {
        let schema = json!({
            "type": "object",
            "properties": {
                "a": {"type": "string", "pattern": "^[a-z]+$"},
                "b": {"type": "string", "pattern": "^[a-z]+$"},
                "c": {"type": "string", "pattern": "[0-9]+"}
            }
        });
        let mut syntax = expanded(
            &schema,
            "pattern_options = { engine = regex, cache = explicit }, methods = { is_valid = true, validate = false, iter_errors = false, evaluate = false }",
        );
        let mut shape = GeneratedShape::default();
        shape.visit_file_mut(&mut syntax);
        assert_eq!(shape.regexes.len(), 2);
        assert_eq!(shape.caches.len(), 2);
        assert_eq!(shape.searches, 2);
        assert!(shape.boolean_helpers > 2);
        assert!(shape.pooled.is_empty(), "{:?}", shape.pooled);
        assert_eq!(shape.thread_locals, 0);
        assert_eq!(
            shape.regexes,
            shape
                .caches
                .iter()
                .map(|field| format!(
                    "{}_REGEX",
                    field.strip_suffix("_cache").unwrap().to_uppercase()
                ))
                .collect()
        );
        let public_cache = syntax
            .items
            .iter()
            .find_map(|item| {
                if let syn::Item::Struct(marker) = item
                    && marker.ident == "ControlSearchCache"
                {
                    Some(marker)
                } else {
                    None
                }
            })
            .unwrap();
        assert!(matches!(public_cache.vis, syn::Visibility::Public(_)));
        assert_eq!(public_cache.fields.len(), 1);
        assert!(
            public_cache
                .fields
                .iter()
                .all(|field| matches!(field.vis, syn::Visibility::Inherited))
        );
    }

    #[test]
    fn generated_reference_and_uri_helpers_have_no_thread_local_state() {
        for (schema, draft, format_options) in [
            (
                serde_json::from_str(include_str!(
                    "support/fake_bidder/schemas/cache/recursive.json"
                ))
                .unwrap(),
                "Draft201909",
                "",
            ),
            (
                serde_json::from_str(include_str!(
                    "support/fake_bidder/schemas/cache/recursive-array.json"
                ))
                .unwrap(),
                "Draft201909",
                "",
            ),
            (
                serde_json::from_str(include_str!(
                    "support/fake_bidder/schemas/cache/dynamic.json"
                ))
                .unwrap(),
                "Draft202012",
                "",
            ),
            (
                json!({"format": "uri"}),
                "Draft4",
                "validate_formats = true,",
            ),
        ] {
            let mut syntax = expanded(
                &schema,
                &format!(
                    "draft = {draft}, {format_options} pattern_options = {{ engine = regex, cache = explicit }}, methods = {{ is_valid = true, validate = false, iter_errors = false, evaluate = false }}"
                ),
            );
            let mut shape = GeneratedShape::default();
            shape.visit_file_mut(&mut syntax);
            assert!(shape.boolean_helpers > 0);
            assert_eq!(shape.thread_locals, 0, "{schema}");
            assert!(shape.pooled.is_empty(), "{schema}: {:?}", shape.pooled);
        }
    }

    #[test]
    fn revisited_reference_memos_and_dynamic_scopes_belong_to_each_context() {
        for schema in [
            serde_json::from_str(include_str!(
                "support/fake_bidder/schemas/cache/revisited.json"
            ))
            .unwrap(),
            serde_json::from_str(include_str!(
                "support/fake_bidder/schemas/cache/scoped-revisited.json"
            ))
            .unwrap(),
        ] {
            let mut syntax = expanded(
                &schema,
                "draft = Draft202012, pattern_options = { engine = regex, cache = explicit }, methods = { is_valid = true, validate = false, iter_errors = false, evaluate = false }",
            );
            let mut shape = GeneratedShape::default();
            shape.visit_file_mut(&mut syntax);
            assert_eq!(shape.reference_memo_contexts, 1, "{schema}");
            assert_eq!(shape.ambient_reference_memos, 0, "{schema}");
            assert_eq!(shape.thread_locals, 0, "{schema}");
            assert!(shape.pooled.is_empty(), "{schema}: {:?}", shape.pooled);
        }
    }

    #[jsonschema::validator(
        path = "tests/support/fake_bidder/schemas/initialization.json", draft = Draft4,
        pattern_options = { engine = regex, cache = explicit, size_limit = 65_536, dfa_size_limit = 65_536 },
        methods = { is_valid = true, validate = false, iter_errors = false, evaluate = false }
    )]
    struct ExplicitPatterns;

    #[jsonschema::validator(
        path = "tests/support/fake_bidder/schemas/initialization.json", draft = Draft4,
        pattern_options = { engine = regex, size_limit = 65_536, dfa_size_limit = 65_536 },
        methods = { is_valid = true, validate = false, iter_errors = false, evaluate = false }
    )]
    struct DefaultPatterns;

    #[jsonschema::validator(
        schema = "{}", draft = Draft4,
        pattern_options = { engine = regex, cache = explicit },
        methods = { is_valid = true, validate = false, iter_errors = false, evaluate = false }
    )]
    struct Empty;

    #[jsonschema::validator(
        path = "tests/support/fake_bidder/schemas/cache/branches.json", draft = Draft202012,
        pattern_options = { engine = regex, cache = explicit, size_limit = 65_536, dfa_size_limit = 65_536 },
        methods = { is_valid = true, validate = false, iter_errors = false, evaluate = false }
    )]
    struct Branches;

    #[jsonschema::validator(
        path = "tests/support/fake_bidder/schemas/cache/recursive.json", draft = Draft201909,
        pattern_options = { engine = regex, cache = explicit, size_limit = 65_536, dfa_size_limit = 65_536 },
        methods = { is_valid = true, validate = false, iter_errors = false, evaluate = false }
    )]
    struct Recursive;

    #[jsonschema::validator(
        path = "tests/support/fake_bidder/schemas/cache/recursive-array.json", draft = Draft201909,
        pattern_options = { engine = regex, cache = explicit, size_limit = 65_536, dfa_size_limit = 65_536 },
        methods = { is_valid = true, validate = false, iter_errors = false, evaluate = false }
    )]
    struct RecursiveArray;

    #[jsonschema::validator(
        path = "tests/support/fake_bidder/schemas/cache/dynamic.json", draft = Draft202012,
        pattern_options = { engine = regex, cache = explicit, size_limit = 65_536, dfa_size_limit = 65_536 },
        methods = { is_valid = true, validate = false, iter_errors = false, evaluate = false }
    )]
    struct Dynamic;

    #[jsonschema::validator(
        schema = "{\"type\":\"string\",\"format\":\"named\"}", draft = Draft4,
        validate_formats = true, formats = { "named" => crate::target },
        pattern_options = { engine = regex, cache = explicit },
        methods = { is_valid = true, validate = false, iter_errors = false, evaluate = false }
    )]
    struct CustomFormat;

    #[jsonschema::validator(
        schema = "{\"type\":\"string\",\"format\":\"uri\"}", draft = Draft4,
        validate_formats = true,
        pattern_options = { engine = regex, cache = explicit },
        methods = { is_valid = true, validate = false, iter_errors = false, evaluate = false }
    )]
    struct UriFormat;

    #[jsonschema::validator(
        path = "tests/support/fake_bidder/schemas/cache/panic-reference.json", draft = Draft202012,
        validate_formats = true, formats = { "test-panic" => crate::test_panic },
        pattern_options = { engine = regex, cache = explicit },
        methods = { is_valid = true, validate = false, iter_errors = false, evaluate = false }
    )]
    struct PanicReference;

    #[jsonschema::validator(
        path = "tests/support/fake_bidder/schemas/cache/revisited.json", draft = Draft202012,
        pattern_options = { engine = regex, cache = explicit },
        methods = { is_valid = true, validate = false, iter_errors = false, evaluate = false }
    )]
    struct Revisited;

    #[jsonschema::validator(
        path = "tests/support/fake_bidder/schemas/cache/scoped-revisited.json", draft = Draft202012,
        pattern_options = { engine = regex, cache = explicit },
        methods = { is_valid = true, validate = false, iter_errors = false, evaluate = false }
    )]
    struct ScopedRevisited;

    #[test]
    fn revisited_reference_results_do_not_survive_a_new_validation_or_cross_contexts() {
        let mut ordinary = Revisited::new_search_cache().unwrap();
        let mut scoped = ScopedRevisited::new_search_cache().unwrap();
        let mut other = Revisited::new_search_cache().unwrap();
        let mut value = json!({"value": 1_i32});
        for _ in 0_usize..12 {
            value = json!({"value": 1_i32, "child": value});
        }
        for expected in [true, false, true, false] {
            let mut leaf = &mut value;
            for _ in 0_usize..12 {
                leaf = leaf.get_mut("child").unwrap();
            }
            leaf["value"] = if expected { json!(1_i32) } else { json!("bad") };
            assert_eq!(Revisited::is_valid(&value, &mut ordinary), expected);
            assert_eq!(ScopedRevisited::is_valid(&value, &mut scoped), expected);
            assert_eq!(Revisited::is_valid(&value, &mut other), expected);
        }
    }

    #[test]
    fn nested_branches_property_names_and_pattern_properties_share_explicit_context() {
        let mut cache = Branches::new_search_cache().unwrap();
        for (value, expected) in [
            (
                json!({"choice": "prefix123", "items": [7_i32, "zz"], "names": {"ok_name": "123"}}),
                true,
            ),
            (json!({"choice": "none", "items": [], "names": {}}), false),
            (
                json!({"choice": "123", "items": ["bad"], "names": {}}),
                false,
            ),
            (
                json!({"choice": "123", "items": [], "names": {"bad": "123"}}),
                false,
            ),
            (
                json!({"choice": "123", "items": [], "names": {"ok_name": "bad"}}),
                false,
            ),
            (
                json!({"choice": "123", "items": [], "names": {}, "strict": true}),
                false,
            ),
            (
                json!({"choice": "aaa", "items": [], "names": {}, "strict": true}),
                true,
            ),
        ] {
            assert_eq!(Branches::is_valid(&value, &mut cache), expected, "{value}");
        }
    }

    #[test]
    fn recursive_and_dynamic_helpers_keep_state_inside_each_bundle() {
        let mut recursive = Recursive::new_search_cache().unwrap();
        let mut dynamic = Dynamic::new_search_cache().unwrap();
        for (value, expected) in [
            (
                json!({"value": "root", "children": [{"value": "child"}]}),
                true,
            ),
            (
                json!({"value": "root", "children": [{"value": "UPPER"}]}),
                false,
            ),
            (json!({"value": "root", "children": [{}]}), false),
            (json!({"value": "root", "other": true}), false),
        ] {
            assert_eq!(
                Recursive::is_valid(&value, &mut recursive),
                expected,
                "{value}"
            );
            assert_eq!(Dynamic::is_valid(&value, &mut dynamic), expected, "{value}");
        }
        let mut array = RecursiveArray::new_search_cache().unwrap();
        assert!(RecursiveArray::is_valid(
            &json!(["xxx", ["xx"]]),
            &mut array
        ));
        assert!(!RecursiveArray::is_valid(
            &json!(["xxx", ["bad"]]),
            &mut array
        ));
    }

    #[test]
    fn external_formatter_names_and_owned_uri_memoization_preserve_verdicts() {
        let mut custom = CustomFormat::new_search_cache().unwrap();
        assert!(CustomFormat::is_valid(&json!("allowed"), &mut custom));
        assert!(!CustomFormat::is_valid(&json!("denied"), &mut custom));
        let mut uri = UriFormat::new_search_cache().unwrap();
        for _ in 0_usize..4 {
            assert!(UriFormat::is_valid(
                &json!("https://example.invalid/path"),
                &mut uri
            ));
            assert!(!UriFormat::is_valid(&json!("not a URI"), &mut uri));
        }
    }

    #[test]
    fn caught_callback_panics_cannot_leave_permission_granting_reference_marks() {
        let mut cache = PanicReference::new_search_cache().unwrap();
        let mut input = json!({"value": "panic"});
        let panic = catch_unwind(AssertUnwindSafe(|| {
            PanicReference::is_valid(&input, &mut cache)
        }));
        let _payload = panic.unwrap_err();
        input["value"] = json!("denied");
        assert!(!PanicReference::is_valid(&input, &mut cache));
        input["value"] = json!("allowed");
        assert!(PanicReference::is_valid(&input, &mut cache));
    }

    #[test]
    fn explicit_cache_preserves_literal_pattern_verdicts_and_default_matching() {
        assert!(ExplicitPatterns::initialize_regexes());
        let mut cache = ExplicitPatterns::new_search_cache().unwrap();
        for (input, expected) in [
            (json!({"letters": "abc", "digits": "123"}), true),
            (json!({"letters": "A", "digits": "123"}), false),
            (json!({"letters": "abc", "digits": "x"}), false),
            (json!({}), false),
        ] {
            assert_eq!(ExplicitPatterns::is_valid(&input, &mut cache), expected);
            assert_eq!(DefaultPatterns::is_valid(&input), expected);
        }
    }

    #[test]
    fn patternless_validators_still_require_their_own_typed_cache() {
        let mut cache = Empty::new_search_cache().unwrap();
        for input in [json!(null), json!({}), json!([1_i32]), json!("anything")] {
            assert!(Empty::is_valid(&input, &mut cache));
        }
    }

    #[test]
    fn independently_owned_caches_interleave_without_cross_request_state() {
        let mut first = ExplicitPatterns::new_search_cache().unwrap();
        let mut second = ExplicitPatterns::new_search_cache().unwrap();
        let valid = json!({"letters": "abc", "digits": "123"});
        let invalid = json!({"letters": "A", "digits": "x"});
        for _ in 0_usize..8 {
            assert!(ExplicitPatterns::is_valid(&valid, &mut first));
            assert!(!ExplicitPatterns::is_valid(&invalid, &mut second));
            assert!(!ExplicitPatterns::is_valid(&invalid, &mut first));
            assert!(ExplicitPatterns::is_valid(&valid, &mut second));
        }
    }

    #[test]
    fn concurrent_validations_use_separate_explicit_bundles() {
        let barrier = Barrier::new(4);
        thread::scope(|scope| {
            for index in 0_usize..4 {
                let shared_barrier = &barrier;
                scope.spawn(move || {
                    let mut cache = ExplicitPatterns::new_search_cache().unwrap();
                    let input = if index.is_multiple_of(2) {
                        json!({"letters": "abc", "digits": "123"})
                    } else {
                        json!({"letters": "A", "digits": "x"})
                    };
                    shared_barrier.wait();
                    assert_eq!(
                        ExplicitPatterns::is_valid(&input, &mut cache),
                        index.is_multiple_of(2)
                    );
                });
            }
        });
    }

    struct FormatCallGuard {
        counter: &'static LocalKey<Cell<Option<usize>>>,
    }

    impl FormatCallGuard {
        fn new() -> Self {
            super::FORMAT_CALLS.with(|calls| {
                assert_eq!(
                    calls.get(),
                    None,
                    "no counter may leak from another validation"
                );
                calls.set(Some(0));
            });
            Self {
                counter: &super::FORMAT_CALLS,
            }
        }

        fn count(&self) -> usize {
            self.counter.with(|calls| calls.get().unwrap())
        }
    }

    impl Drop for FormatCallGuard {
        fn drop(&mut self) {
            self.counter.with(|calls| calls.set(None));
        }
    }

    fn assert_counted(
        expected: bool,
        expected_calls: usize,
        context: (&str, &serde_json::Value),
        validate: impl FnOnce() -> bool,
    ) {
        let calls = FormatCallGuard::new();
        assert_eq!(validate(), expected, "independent schema verdict");
        assert_eq!(
            calls.count(),
            expected_calls,
            "real format callback invocations: {context:?}"
        );
    }

    fn panic_message(payload: &(dyn Any + Send)) -> &str {
        payload
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| payload.downcast_ref::<&str>().copied())
            .unwrap()
    }

    fn assert_counted_panic(validate: impl FnOnce() -> bool) {
        let observed = Cell::new(None);
        let panic = catch_unwind(AssertUnwindSafe(|| {
            let calls = FormatCallGuard::new();
            let payload = catch_unwind(AssertUnwindSafe(validate)).unwrap_err();
            observed.set(Some(calls.count()));
            resume_unwind(payload);
        }));
        super::FORMAT_CALLS.with(|calls| assert_eq!(calls.get(), None));
        assert_eq!(
            observed.get(),
            Some(1),
            "the registered callback must run once before panic"
        );
        let payload = panic.unwrap_err();
        let message = panic_message(payload.as_ref());
        assert!(
            message.contains("deliberately injected counted callback panic"),
            "panic must come from the registered counted format callback"
        );
    }

    fn counted_runtime(schema: &serde_json::Value) -> jsonschema::Validator {
        jsonschema::options()
            .with_draft(jsonschema::Draft::Draft202012)
            .with_format("counted", crate::counted_format)
            .should_validate_formats(true)
            .build(schema)
            .unwrap()
    }

    fn assert_counted_call_correspondence(schema: &serde_json::Value, operation: &str) {
        use quote::quote;
        #[derive(Default)]
        struct Calls {
            callback: usize,
            memo: usize,
            operation: String,
        }
        impl VisitMut for Calls {
            fn visit_expr_call_mut(&mut self, i: &mut syn::ExprCall) {
                if let syn::Expr::Path(path) = i.func.as_ref() {
                    let names: Vec<_> = path
                        .path
                        .segments
                        .iter()
                        .map(|part| part.ident.to_string())
                        .collect();
                    if names == ["crate", "counted_format"] {
                        self.callback = self.callback.checked_add(1).unwrap();
                    }
                    if names.last() == Some(&self.operation) {
                        self.memo = self.memo.checked_add(1).unwrap();
                    }
                }
                visit_mut::visit_expr_call_mut(self, i);
            }
        }
        for explicit in [false, true] {
            let schema_literal =
                syn::LitStr::new(&schema.to_string(), proc_macro2::Span::call_site());
            let cache = explicit.then(|| quote!(cache = explicit,));
            let mut syntax: syn::File = syn::parse2(jsonschema_macros_core::expand(
                quote! { schema=#schema_literal,draft=Draft202012,validate_formats=true,
                    formats={"counted" => crate::counted_format},
                    pattern_options={engine=regex,#cache},
                    methods={is_valid=true,validate=false,iter_errors=false,evaluate=false}
                },
                quote! { struct CountedCallCorrespondence; },
            ))
            .unwrap();
            let mut calls = Calls {
                operation: if explicit {
                    format!("__ref_memo_{operation}")
                } else {
                    operation.to_owned()
                },
                ..Calls::default()
            };
            calls.visit_file_mut(&mut syntax);
            assert_eq!(
                calls.callback, 1,
                "one actual registered string-format call site"
            );
            assert!(
                calls.memo > 0,
                "the actual {operation} i must be present before interpreting counts"
            );
        }
    }

    #[jsonschema::validator(
        path = "tests/support/fake_bidder/schemas/cache/counted-unevaluated-object.json", draft = Draft202012,
        validate_formats = true, formats = { "counted" => crate::counted_format },
        pattern_options = { engine = regex, cache = explicit },
        methods = { is_valid = true, validate = false, iter_errors = false, evaluate = false }
    )]
    struct CountedObject;

    #[jsonschema::validator(
        path = "tests/support/fake_bidder/schemas/cache/counted-unevaluated-object.json", draft = Draft202012,
        validate_formats = true, formats = { "counted" => crate::counted_format },
        pattern_options = { engine = regex },
        methods = { is_valid = true, validate = false, iter_errors = false, evaluate = false }
    )]
    struct DefaultCountedObject;

    #[jsonschema::validator(
        path = "tests/support/fake_bidder/schemas/cache/counted-unevaluated-array.json", draft = Draft202012,
        validate_formats = true, formats = { "counted" => crate::counted_format },
        pattern_options = { engine = regex, cache = explicit },
        methods = { is_valid = true, validate = false, iter_errors = false, evaluate = false }
    )]
    struct CountedArray;

    #[jsonschema::validator(
        path = "tests/support/fake_bidder/schemas/cache/counted-unevaluated-array.json", draft = Draft202012,
        validate_formats = true, formats = { "counted" => crate::counted_format },
        pattern_options = { engine = regex },
        methods = { is_valid = true, validate = false, iter_errors = false, evaluate = false }
    )]
    struct DefaultCountedArray;

    fn check_counted_object(
        value: &serde_json::Value,
        expected: bool,
        expected_calls: usize,
        cache: &mut CountedObjectSearchCache,
        runtime: &jsonschema::Validator,
    ) {
        assert_counted(expected, expected_calls, ("explicit object", value), || {
            CountedObject::is_valid(value, cache)
        });
        assert_counted(expected, expected_calls, ("default object", value), || {
            DefaultCountedObject::is_valid(value)
        });
        assert_counted(expected, expected_calls, ("runtime", value), || {
            runtime.is_valid(value)
        });
    }

    fn check_counted_array(
        value: &serde_json::Value,
        expected: bool,
        expected_calls: usize,
        cache: &mut CountedArraySearchCache,
        runtime: &jsonschema::Validator,
    ) {
        assert_counted(expected, expected_calls, ("explicit array", value), || {
            CountedArray::is_valid(value, cache)
        });
        assert_counted(expected, expected_calls, ("default array", value), || {
            DefaultCountedArray::is_valid(value)
        });
        assert_counted(expected, expected_calls, ("runtime", value), || {
            runtime.is_valid(value)
        });
    }

    #[test]
    fn compiled_unevaluated_object_references_match_literal_runtime_and_default_verdicts() {
        let schema: serde_json::Value = serde_json::from_str(include_str!(
            "support/fake_bidder/schemas/cache/counted-unevaluated-object.json"
        ))
        .unwrap();
        assert_eq!(
            schema,
            json!({"type":"object","$ref":"#/$defs/base","$defs":{"base":{"properties":{"a":{"type":"string","format":"counted"}}}},"unevaluatedProperties":false})
        );
        assert_counted_call_correspondence(&schema, "key_evaluated");
        let runtime = counted_runtime(&schema);
        let mut cache = CountedObject::new_search_cache().unwrap();
        // The compiler runs typed/unevaluated checks before the untyped $ref
        // (codegen/object_schema.rs). Runtime keyword priorities likewise put
        // unevaluated before $ref. Extra members/items therefore refuse with
        // zero format calls; admitted strings reach exactly one callback.
        for (value, expected, calls) in [
            (json!({"a":"allowed"}), true, 1),
            (json!({"a":"denied"}), false, 1),
            (json!({"a":7_i32}), false, 0),
            (json!({"a":"allowed","extra":true}), false, 0),
            (json!({"extra":true}), false, 0),
            (json!({}), true, 0),
            (json!([]), false, 0),
        ] {
            check_counted_object(&value, expected, calls, &mut cache, &runtime);
        }
        let mut value = json!({"a":"allowed"});
        for (replacement, expected, calls) in [
            (json!("allowed"), true, 1),
            (json!("denied"), false, 1),
            (json!(7_i32), false, 0),
            (json!("allowed"), true, 1),
        ] {
            value["a"] = replacement;
            check_counted_object(&value, expected, calls, &mut cache, &runtime);
        }
        assert_eq!(
            value.as_object_mut().unwrap().remove("a"),
            Some(json!("allowed"))
        );
        check_counted_object(&value, true, 0, &mut cache, &runtime);
        assert_eq!(
            value
                .as_object_mut()
                .unwrap()
                .insert("extra".to_owned(), json!(true)),
            None
        );
        check_counted_object(&value, false, 0, &mut cache, &runtime);
        assert_eq!(
            value.as_object_mut().unwrap().remove("extra"),
            Some(json!(true))
        );
        check_counted_object(&value, true, 0, &mut cache, &runtime);
        let mut other = CountedObject::new_search_cache().unwrap();
        for _ in 0_usize..2 {
            check_counted_object(&json!({"a":"allowed"}), true, 1, &mut cache, &runtime);
            check_counted_object(&json!({"a":"denied"}), false, 1, &mut other, &runtime);
            check_counted_object(&json!({"a":"denied"}), false, 1, &mut cache, &runtime);
            check_counted_object(&json!({"a":"allowed"}), true, 1, &mut other, &runtime);
        }
    }

    #[test]
    fn compiled_unevaluated_array_references_match_literal_runtime_and_default_verdicts() {
        let schema: serde_json::Value = serde_json::from_str(include_str!(
            "support/fake_bidder/schemas/cache/counted-unevaluated-array.json"
        ))
        .unwrap();
        assert_eq!(
            schema,
            json!({"type":"array","$ref":"#/$defs/base","$defs":{"base":{"prefixItems":[{"type":"string","format":"counted"}]}},"unevaluatedItems":false})
        );
        assert_counted_call_correspondence(&schema, "item_evaluated");
        let runtime = counted_runtime(&schema);
        let mut cache = CountedArray::new_search_cache().unwrap();
        // The compiler runs typed/unevaluated checks before the untyped $ref
        // (codegen/object_schema.rs). Runtime keyword priorities likewise put
        // unevaluated before $ref. Extra members/items therefore refuse with
        // zero format calls; admitted strings reach exactly one callback.
        for (value, expected, calls) in [
            (json!(["allowed"]), true, 1),
            (json!(["denied"]), false, 1),
            (json!([7_i32]), false, 0),
            (json!(["allowed", true]), false, 0),
            (json!([]), true, 0),
            (json!({}), false, 0),
        ] {
            check_counted_array(&value, expected, calls, &mut cache, &runtime);
        }
        let mut value = json!(["allowed"]);
        for (replacement, expected, calls) in [
            (json!("allowed"), true, 1),
            (json!("denied"), false, 1),
            (json!(7_i32), false, 0),
            (json!("allowed"), true, 1),
        ] {
            value[0] = replacement;
            check_counted_array(&value, expected, calls, &mut cache, &runtime);
        }
        assert_eq!(value.as_array().unwrap().len(), 1);
        value.as_array_mut().unwrap().push(json!(true));
        check_counted_array(&value, false, 0, &mut cache, &runtime);
        assert_eq!(value.as_array_mut().unwrap().pop(), Some(json!(true)));
        check_counted_array(&value, true, 1, &mut cache, &runtime);
        assert_eq!(value.as_array_mut().unwrap().pop(), Some(json!("allowed")));
        check_counted_array(&value, true, 0, &mut cache, &runtime);
        let mut other = CountedArray::new_search_cache().unwrap();
        for _ in 0_usize..2 {
            check_counted_array(&json!(["allowed"]), true, 1, &mut cache, &runtime);
            check_counted_array(&json!(["denied"]), false, 1, &mut other, &runtime);
            check_counted_array(&json!(["denied"]), false, 1, &mut cache, &runtime);
            check_counted_array(&json!(["allowed"]), true, 1, &mut other, &runtime);
        }
    }

    #[test]
    fn counted_schema_callbacks_reset_after_panics_in_all_three_validation_paths() {
        let wrong_count = catch_unwind(|| {
            assert_counted_panic(|| {
                panic!("deliberately injected counted callback panic");
            });
        })
        .unwrap_err();
        assert!(panic_message(wrong_count.as_ref()).contains("registered callback must run once"));
        let wrong_payload = catch_unwind(|| {
            assert_counted_panic(|| {
                assert!(crate::counted_format("allowed"));
                panic!("unrelated test assertion panic");
            });
        })
        .unwrap_err();
        assert!(
            panic_message(wrong_payload.as_ref())
                .contains("panic must come from the registered counted format callback")
        );
        let object: serde_json::Value = serde_json::from_str(include_str!(
            "support/fake_bidder/schemas/cache/counted-unevaluated-object.json"
        ))
        .unwrap();
        let array: serde_json::Value = serde_json::from_str(include_str!(
            "support/fake_bidder/schemas/cache/counted-unevaluated-array.json"
        ))
        .unwrap();
        let object_runtime = counted_runtime(&object);
        let array_runtime = counted_runtime(&array);
        let mut object_cache = CountedObject::new_search_cache().unwrap();
        let mut array_cache = CountedArray::new_search_cache().unwrap();
        let object_panic = json!({"a":"panic"});
        let array_panic = json!(["panic"]);
        assert_counted_panic(|| CountedObject::is_valid(&object_panic, &mut object_cache));
        assert_counted_panic(|| DefaultCountedObject::is_valid(&object_panic));
        assert_counted_panic(|| object_runtime.is_valid(&object_panic));
        assert_counted_panic(|| CountedArray::is_valid(&array_panic, &mut array_cache));
        assert_counted_panic(|| DefaultCountedArray::is_valid(&array_panic));
        assert_counted_panic(|| array_runtime.is_valid(&array_panic));
        check_counted_object(
            &json!({"a":"denied"}),
            false,
            1,
            &mut object_cache,
            &object_runtime,
        );
        check_counted_object(
            &json!({"a":"allowed"}),
            true,
            1,
            &mut object_cache,
            &object_runtime,
        );
        check_counted_array(
            &json!(["denied"]),
            false,
            1,
            &mut array_cache,
            &array_runtime,
        );
        check_counted_array(
            &json!(["allowed"]),
            true,
            1,
            &mut array_cache,
            &array_runtime,
        );
    }
}
