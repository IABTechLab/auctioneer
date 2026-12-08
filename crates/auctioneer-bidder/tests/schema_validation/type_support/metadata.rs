//! Compiled wire-metadata agreement DATA, not destructor or resource evidence.
//!
//! The ownership graph remains authoritative. Parsed modules are supplied from
//! the existing source window because Graph does not retain serde attributes.
//! Main must wire `REQUEST` and direct `Imp::MODEL` inside that same window and
//! retain this owned outcome; no reader, capture, metadata API or derive changes.

use super::graph::{Graph, Id, SourceModule};
use auctioneer_openrtb::field_metadata::Model;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Refusal {
    Pending,
    Mismatch,
}

/// Cross-check only wire names, field order/flatten/storage/children and local
/// declaration identity. Each root pairs a resolved source Id with a compiled
/// entry point. Use `Model::same_declaration`, never `rust_name` or serialized `TypeId`.
/// Ownership-only nodes and forwarding layers must not become wire-model nodes.
pub(super) fn cross_check(
    _graph: &Graph,
    _sources: &[SourceModule<'_>],
    _roots: &[(&Id, &Model)],
) -> Result<(), Refusal> {
    // Deliberately RED: implement only after the hosted test checkpoint.
    Err(Refusal::Pending)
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

    const LABEL: &str = "identical diagnostic label";
    const REQUEST_FIELDS: [Field; 4] = [
        Field::of::<Vec<Imp>>("imp", false),
        Field::of::<Option<Box<Imp>>>("again", false),
        Field::of::<Option<Box<RawValue>>>("wire_ext", false),
        Field::of::<Map<String, Value>>("other", true),
    ];
    const REQUEST: &Model = &Model::new::<BidRequest>("BidRequest", LABEL, &REQUEST_FIELDS);
    const IMP: &Model = &Model::new::<Imp>(
        "Imp",
        LABEL,
        &[
            Field::of::<String>("id", false),
            Field::of::<JsonField<BrandVersion>>("brand", false),
        ],
    );
    const FIELDS: &Model = &Model::new::<BrandVersionFields>(
        "BrandVersion",
        LABEL,
        &[
            Field::of::<Vec<String>>("version", false),
            Field::of::<Map<String, Value>>("other", true),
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
    }

    #[test]
    fn compiled_metadata_refuses_field_signature_drift() {
        // Named const slices provide the static backing required by Model.
        const WRONG_NAME_FIELDS: &[Field] = &[
            Field::of::<Vec<Imp>>("wrong", false),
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
            Field::of::<String>("extra", false),
        ];
        const WRONG_STORAGE_FIELDS: &[Field] = &[
            REQUEST_FIELDS[0],
            REQUEST_FIELDS[1],
            Field::of::<String>("wire_ext", false),
            REQUEST_FIELDS[3],
        ];
        const WRONG_FLATTEN_FIELDS: &[Field] = &[
            REQUEST_FIELDS[0],
            REQUEST_FIELDS[1],
            REQUEST_FIELDS[2],
            Field::of::<Map<String, Value>>("other", false),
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
            Field::of::<String>("imp", false),
            REQUEST_FIELDS[1],
            REQUEST_FIELDS[2],
            REQUEST_FIELDS[3],
        ];
        const WRONG_CHILD_FIELDS: &[Field] = &[
            Field::of::<Vec<BrandVersion>>("imp", false),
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
