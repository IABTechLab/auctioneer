//! Syntactic witness candidates only, conditional on compilation and resolved types.
//! Recognition alone establishes neither non-Copy identity nor absence of Drop.

mod resolved;
pub(super) use resolved::check;

use crate::schema_validation::operations::source_syntax::{literal_root_doc, tokens, without_docs};

pub(super) fn field_move(
    file: &syn::File,
    owner: &syn::Ident,
    field: &syn::Member,
    output: &syn::Type,
) -> bool {
    let expected: syn::Item = syn::parse_quote! {
        const _: fn(#owner) -> #output = |value| value.#field;
    };
    exactly_one(file, &expected)
}

pub(super) fn empty_drop(file: &syn::File, owner: &syn::Ident) -> bool {
    let expected: syn::Item = syn::parse_quote! {
        const _: () = ::core::assert!(!::core::mem::needs_drop::<#owner>());
    };
    exactly_one(file, &expected)
}

pub(super) fn generic_payload(file: &syn::File) -> bool {
    let function: syn::Item = syn::parse_quote! {
        fn move_payload<T>(value: JsonField<T>) -> ::core::option::Option<T> {
            match value {
                JsonField::Missing | JsonField::Null => ::core::option::Option::None,
                JsonField::Value(payload) => ::core::option::Option::Some(payload),
            }
        }
    };
    let reference: syn::Item = syn::parse_quote! {
        const _: fn(JsonField<()>) -> ::core::option::Option<()> = move_payload::<()>;
    };
    exactly_one(file, &function) && exactly_one(file, &reference)
}

fn exactly_one(file: &syn::File, expected: &syn::Item) -> bool {
    if !file.attrs.iter().all(literal_root_doc) {
        return false;
    }
    let expected_tokens = tokens(expected);
    file.items
        .iter()
        .map(|item| without_docs(item.clone()))
        .filter(|item| tokens(item) == expected_tokens)
        .count()
        == 1
}

#[cfg(test)]
mod tests {
    use super::{empty_drop, field_move, generic_payload};
    use crate::schema_validation::operations::source_syntax::tokens;

    fn field_fixture() -> syn::File {
        syn::parse_quote! {
            const _: fn(FakeOwner) -> ::std::string::String = |value| value.message;
        }
    }

    fn empty_fixture() -> syn::File {
        syn::parse_quote! {
            const _: () = ::core::assert!(!::core::mem::needs_drop::<FakeScalar>());
        }
    }

    fn generic_fixture() -> syn::File {
        syn::parse_quote! {
            fn move_payload<T>(value: JsonField<T>) -> ::core::option::Option<T> {
                match value {
                    JsonField::Missing | JsonField::Null => ::core::option::Option::None,
                    JsonField::Value(payload) => ::core::option::Option::Some(payload),
                }
            }
            const _: fn(JsonField<()>) -> ::core::option::Option<()> = move_payload::<()>;
        }
    }

    fn field_controls() -> [(&'static str, syn::File); 12] {
        [
            ("omitted", syn::parse_quote! {}),
            (
                "nested const",
                syn::parse_quote! {
                    fn container() {
                        const _: fn(FakeOwner) -> ::std::string::String =
                            |value| value.message;
                    }
                },
            ),
            (
                "cfg",
                syn::parse_quote! {
                    #[cfg(any())]
                    const _: fn(FakeOwner) -> ::std::string::String = |value| value.message;
                },
            ),
            (
                "wrong owner",
                syn::parse_quote! {
                    const _: fn(OtherOwner) -> ::std::string::String = |value| value.message;
                },
            ),
            (
                "wrong field",
                syn::parse_quote! {
                    const _: fn(FakeOwner) -> ::std::string::String = |value| value.other;
                },
            ),
            (
                "borrow",
                syn::parse_quote! {
                    const _: fn(FakeOwner) -> ::std::string::String = |value| &value.message;
                },
            ),
            (
                "clone",
                syn::parse_quote! {
                    const _: fn(FakeOwner) -> ::std::string::String = |value| value.message.clone();
                },
            ),
            (
                "take",
                syn::parse_quote! {
                    const _: fn(FakeOwner) -> ::std::string::String =
                        |mut value| ::core::mem::take(&mut value.message);
                },
            ),
            (
                "reconstruction",
                syn::parse_quote! {
                    const _: fn(FakeOwner) -> ::std::string::String =
                        |value| (FakeOwner { message: value.message }).message;
                },
            ),
            (
                "wrong return",
                syn::parse_quote! {
                    const _: fn(FakeOwner) -> ::std::vec::Vec<u8> = |value| value.message;
                },
            ),
            (
                "conditional closure",
                syn::parse_quote! {
                    const _: fn(FakeOwner) -> ::std::string::String =
                        |value| if true { value.message } else { value.message };
                },
            ),
            (
                "partial function",
                syn::parse_quote! {
                    fn move_message(value: FakeOwner) -> ::std::string::String {
                        value.message
                    }
                },
            ),
        ]
    }

    #[test]
    fn field_move_requires_an_unconditional_exact_field_extraction() {
        let owner: syn::Ident = syn::parse_quote!(FakeOwner);
        let field: syn::Member = syn::parse_quote!(message);
        let output: syn::Type = syn::parse_quote!(::std::string::String);
        let mut candidate = field_fixture();
        let mut observed = Vec::new();
        let mut expected = Vec::new();
        for (name, control) in field_controls() {
            let before = field_move(&candidate, &owner, &field, &output);
            assert_ne!(
                tokens(&control),
                tokens(&field_fixture()),
                "{name} changes syntax"
            );
            candidate = control;
            let changed = field_move(&candidate, &owner, &field, &output);
            candidate = field_fixture();
            let restored = field_move(&candidate, &owner, &field, &output);
            observed.push((name, before, changed, restored));
            expected.push((name, true, false, true));
        }
        assert_eq!(
            observed, expected,
            "field witness before/control/restored outcomes"
        );
    }

    #[test]
    fn empty_drop_requires_an_unconditional_negative_needs_drop_assertion() {
        let owner: syn::Ident = syn::parse_quote!(FakeScalar);
        let controls: [(&str, syn::File); 6] = [
            ("omitted", syn::parse_quote! {}),
            (
                "nested const",
                syn::parse_quote! {
                    fn container() {
                        const _: () =
                            ::core::assert!(!::core::mem::needs_drop::<FakeScalar>());
                    }
                },
            ),
            (
                "cfg",
                syn::parse_quote! {
                    #[cfg(any())]
                    const _: () = ::core::assert!(!::core::mem::needs_drop::<FakeScalar>());
                },
            ),
            (
                "positive needs_drop",
                syn::parse_quote! {
                    const _: () = ::core::assert!(::core::mem::needs_drop::<FakeScalar>());
                },
            ),
            (
                "wrong type",
                syn::parse_quote! {
                    const _: () = ::core::assert!(!::core::mem::needs_drop::<OtherScalar>());
                },
            ),
            (
                "no assertion",
                syn::parse_quote! {
                    const _: bool = !::core::mem::needs_drop::<FakeScalar>();
                },
            ),
        ];
        let mut candidate = empty_fixture();
        let mut observed = Vec::new();
        let mut expected = Vec::new();
        for (name, control) in controls {
            let before = empty_drop(&candidate, &owner);
            assert_ne!(
                tokens(&control),
                tokens(&empty_fixture()),
                "{name} changes syntax"
            );
            candidate = control;
            let changed = empty_drop(&candidate, &owner);
            candidate = empty_fixture();
            let restored = empty_drop(&candidate, &owner);
            observed.push((name, before, changed, restored));
            expected.push((name, true, false, true));
        }
        assert_eq!(
            observed, expected,
            "empty witness before/control/restored outcomes"
        );
    }

    fn generic_controls() -> [(&'static str, syn::File); 8] {
        [
            ("omitted", syn::parse_quote! {}),
            (
                "Copy bound",
                syn::parse_quote! {
                    fn move_payload<T: Copy>(value: JsonField<T>) -> ::core::option::Option<T> {
                        match value {
                            JsonField::Missing | JsonField::Null => ::core::option::Option::None,
                            JsonField::Value(payload) => ::core::option::Option::Some(payload),
                        }
                    }
                    const _: fn(JsonField<()>) -> ::core::option::Option<()> = move_payload::<()>;
                },
            ),
            (
                "borrow",
                syn::parse_quote! {
                    fn move_payload<T>(value: &JsonField<T>) -> ::core::option::Option<&T> {
                        match value {
                            JsonField::Missing | JsonField::Null => ::core::option::Option::None,
                            JsonField::Value(payload) => ::core::option::Option::Some(payload),
                        }
                    }
                    const _: fn(&JsonField<()>) -> ::core::option::Option<&()> =
                        move_payload::<()>;
                },
            ),
            (
                "missing case",
                syn::parse_quote! {
                    fn move_payload<T>(value: JsonField<T>) -> ::core::option::Option<T> {
                        match value {
                            JsonField::Missing => ::core::option::Option::None,
                            JsonField::Value(payload) => ::core::option::Option::Some(payload),
                        }
                    }
                    const _: fn(JsonField<()>) -> ::core::option::Option<()> = move_payload::<()>;
                },
            ),
            (
                "cfg function",
                syn::parse_quote! {
                    #[cfg(any())]
                    fn move_payload<T>(value: JsonField<T>) -> ::core::option::Option<T> {
                        match value {
                            JsonField::Missing | JsonField::Null => ::core::option::Option::None,
                            JsonField::Value(payload) => ::core::option::Option::Some(payload),
                        }
                    }
                    const _: fn(JsonField<()>) -> ::core::option::Option<()> = move_payload::<()>;
                },
            ),
            (
                "cfg reference",
                syn::parse_quote! {
                    fn move_payload<T>(value: JsonField<T>) -> ::core::option::Option<T> {
                        match value {
                            JsonField::Missing | JsonField::Null => ::core::option::Option::None,
                            JsonField::Value(payload) => ::core::option::Option::Some(payload),
                        }
                    }
                    #[cfg(any())]
                    const _: fn(JsonField<()>) -> ::core::option::Option<()> = move_payload::<()>;
                },
            ),
            (
                "wrong payload",
                syn::parse_quote! {
                    fn move_payload<T>(value: JsonField<T>) -> ::core::option::Option<T> {
                        match value {
                            JsonField::Missing | JsonField::Null => ::core::option::Option::None,
                            JsonField::Value(payload) => {
                                let _ = payload;
                                ::core::option::Option::None
                            }
                        }
                    }
                    const _: fn(JsonField<()>) -> ::core::option::Option<()> = move_payload::<()>;
                },
            ),
            (
                "missing reference",
                syn::parse_quote! {
                    fn move_payload<T>(value: JsonField<T>) -> ::core::option::Option<T> {
                        match value {
                            JsonField::Missing | JsonField::Null => ::core::option::Option::None,
                            JsonField::Value(payload) => ::core::option::Option::Some(payload),
                        }
                    }
                },
            ),
        ]
    }

    #[test]
    fn generic_payload_requires_an_unconstrained_exhaustive_move_and_reference() {
        let mut candidate = generic_fixture();
        let mut observed = Vec::new();
        let mut expected = Vec::new();
        for (name, control) in generic_controls() {
            let before = generic_payload(&candidate);
            assert_ne!(
                tokens(&control),
                tokens(&generic_fixture()),
                "{name} changes syntax"
            );
            candidate = control;
            let changed = generic_payload(&candidate);
            candidate = generic_fixture();
            let restored = generic_payload(&candidate);
            observed.push((name, before, changed, restored));
            expected.push((name, true, false, true));
        }
        assert_eq!(
            observed, expected,
            "generic witness before/control/restored outcomes"
        );
    }
}
