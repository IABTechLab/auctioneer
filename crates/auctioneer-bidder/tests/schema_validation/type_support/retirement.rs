//! Symbolic retirement rules from the existing resolved own-type graph.
//!
//! These rules retain child ownership. Runtime populations, last-release
//! schedules, numeric helper effects and target layout/stack facts are separate.
//! `Value`, `Number` and map profiles still require the existing dependency premise.
//! The report owner still owes dependency-tuple checks; this data discharges none.
//! Exact types remain in the paired `Graph`; `Closure` alone is not source proof.

use super::graph::{Graph, Id};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum Rule {
    Scalar,
    String,
    RawString,
    // Opaque conditional dependency profiles, not interpreted dependency bodies.
    Value,
    Number,
    Own(Id),
    Option(Box<Self>),
    Vector(Box<Self>),
    SizedBox(Box<Self>),
    TreeMap { key: Box<Self>, value: Box<Self> },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum NominalRule {
    Struct(Vec<(String, Rule)>),
    ScalarEnum,
    JsonField { payload: Rule },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Closure {
    // The paired graph retains exact field types and fixed-enum tags.
    roots: Vec<Id>,
    nodes: BTreeMap<Id, NominalRule>,
}

impl Closure {
    pub(super) fn roots(&self) -> &[Id] {
        &self.roots
    }

    pub(super) fn nodes(&self) -> &BTreeMap<Id, NominalRule> {
        &self.nodes
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Refusal {
    NotDerived,
    MissingOwner,
    UnsupportedType,
    RecursiveOwner,
}

pub(super) fn derive(_graph: &Graph) -> Result<Closure, Refusal> {
    Err(Refusal::NotDerived)
}

#[cfg(test)]
mod tests {
    use super::{Closure, NominalRule, Refusal, Rule, derive};
    use crate::schema_validation::type_support::graph::{Body, Field, Graph, Id, Ty, Variant};
    use std::collections::BTreeMap;

    fn owner(name: &str) -> Id {
        Id {
            module: "fake_module".into(),
            name: name.into(),
            arguments: Vec::new(),
        }
    }

    fn external(name: &'static str, arguments: Vec<Ty>) -> Ty {
        Ty::External(name, arguments)
    }

    fn field(name: &str, ty: Ty) -> Field {
        Field {
            name: name.into(),
            ty,
        }
    }

    fn fixture() -> Graph {
        let child = owner("FakeChild");
        let parent = owner("FakeParent");
        Graph {
            roots: vec![parent.clone()],
            nodes: BTreeMap::from([
                (
                    child.clone(),
                    Body::Struct(vec![field(
                        "code",
                        external("core::primitive::u32", vec![]),
                    )]),
                ),
                (
                    parent,
                    Body::Struct(vec![
                        field("message", external("std::string::String", vec![])),
                        field(
                            "children",
                            external("std::vec::Vec", vec![Ty::Own(child.clone())]),
                        ),
                        field(
                            "optional",
                            external("core::option::Option", vec![Ty::Own(child.clone())]),
                        ),
                        field("boxed", external("std::boxed::Box", vec![Ty::Own(child)])),
                        field("json", external("serde_json::Value", vec![])),
                    ]),
                ),
            ]),
        }
    }

    #[test]
    fn retirement_keeps_struct_fields_and_each_owned_child_rule() {
        let child = owner("FakeChild");
        let parent = owner("FakeParent");
        assert_eq!(
            derive(&fixture()),
            Ok(Closure {
                roots: vec![parent.clone()],
                nodes: BTreeMap::from([
                    (
                        child.clone(),
                        NominalRule::Struct(vec![("code".into(), Rule::Scalar)])
                    ),
                    (
                        parent,
                        NominalRule::Struct(vec![
                            ("message".into(), Rule::String),
                            (
                                "children".into(),
                                Rule::Vector(Box::new(Rule::Own(child.clone())))
                            ),
                            (
                                "optional".into(),
                                Rule::Option(Box::new(Rule::Own(child.clone())))
                            ),
                            ("boxed".into(), Rule::SizedBox(Box::new(Rule::Own(child)))),
                            ("json".into(), Rule::Value),
                        ])
                    ),
                ]),
            })
        );
    }

    #[test]
    fn retirement_refuses_unowned_recursive_or_unpriced_types() {
        let mut missing = fixture();
        assert!(missing.nodes.remove(&owner("FakeChild")).is_some());
        assert_eq!(derive(&missing), Err(Refusal::MissingOwner));

        let mut recursive = fixture();
        recursive.nodes.insert(
            owner("FakeChild"),
            Body::Struct(vec![field("parent", Ty::Own(owner("FakeParent")))]),
        );
        assert_eq!(derive(&recursive), Err(Refusal::RecursiveOwner));

        for ty in [
            external("fake_shared_owner", vec![]),
            external("core::primitive::fake_scalar", vec![]),
            external("core::primitive::u32", vec![Ty::Own(owner("FakeChild"))]),
            external("std::rc::Rc", vec![Ty::Own(owner("FakeChild"))]),
            external("std::sync::Arc", vec![Ty::Own(owner("FakeChild"))]),
            external("std::boxed::Box", vec![external("fake_unsized", vec![])]),
            external("core::primitive::str", vec![]),
            external("serde_json::RawValue", vec![]),
            external("core::option::Option", vec![]),
            external(
                "std::vec::Vec",
                vec![
                    external("core::primitive::u32", vec![]),
                    external("fake_allocator", vec![]),
                ],
            ),
            external(
                "std::boxed::Box",
                vec![
                    external("core::primitive::u32", vec![]),
                    external("fake_allocator", vec![]),
                ],
            ),
            external(
                "std::collections::BTreeMap",
                vec![
                    external("std::string::String", vec![]),
                    external("serde_json::Value", vec![]),
                    external("fake_allocator", vec![]),
                ],
            ),
            external(
                "serde_json::Map",
                vec![
                    external("core::primitive::u32", vec![]),
                    external("serde_json::Value", vec![]),
                ],
            ),
            external(
                "serde_json::Number",
                vec![external("core::primitive::u32", vec![])],
            ),
            external(
                "serde_json::Value",
                vec![external("core::primitive::u32", vec![])],
            ),
            external("serde_json::value::RawValue", vec![]),
            Ty::Parameter("T".into()),
        ] {
            let mut unsupported = fixture();
            unsupported
                .nodes
                .insert(owner("FakeChild"), Body::Struct(vec![field("value", ty)]));
            assert_eq!(derive(&unsupported), Err(Refusal::UnsupportedType));
        }
        let mut duplicate_roots = fixture();
        duplicate_roots.roots.push(owner("FakeParent"));
        assert_eq!(derive(&duplicate_roots), Err(Refusal::MissingOwner));
        let mut no_roots = fixture();
        no_roots.roots.clear();
        assert_eq!(derive(&no_roots), Err(Refusal::MissingOwner));
        let mut missing_root = fixture();
        missing_root.roots.push(owner("FakeMissingRoot"));
        assert_eq!(derive(&missing_root), Err(Refusal::MissingOwner));

        for ty in [
            external("std::boxed::Box", vec![Ty::Own(owner("FakeParent"))]),
            external("core::option::Option", vec![Ty::Own(owner("FakeParent"))]),
        ] {
            let mut recursive_box = fixture();
            recursive_box
                .nodes
                .insert(owner("FakeChild"), Body::Struct(vec![field("parent", ty)]));
            assert_eq!(derive(&recursive_box), Err(Refusal::RecursiveOwner));
        }
        let mut duplicate_field = fixture();
        duplicate_field.nodes.insert(
            owner("FakeChild"),
            Body::Struct(vec![
                field("code", external("core::primitive::u32", vec![])),
                field("code", external("core::primitive::u32", vec![])),
            ]),
        );
        assert_eq!(derive(&duplicate_field), Err(Refusal::UnsupportedType));
        assert!(
            derive(&fixture()).is_ok(),
            "restored owners remain supported"
        );
    }

    #[test]
    fn retirement_maps_keep_keys_values_and_raw_string_owners() {
        let root = owner("FakeMap");
        let graph = Graph {
            roots: vec![root.clone()],
            nodes: BTreeMap::from([(
                root.clone(),
                Body::Struct(vec![
                    field(
                        "map",
                        external(
                            "std::collections::BTreeMap",
                            vec![
                                external("std::string::String", vec![]),
                                external("serde_json::Value", vec![]),
                            ],
                        ),
                    ),
                    field(
                        "raw",
                        external(
                            "std::boxed::Box",
                            vec![external("serde_json::value::RawValue", vec![])],
                        ),
                    ),
                    field(
                        "name",
                        external(
                            "std::boxed::Box",
                            vec![external("core::primitive::str", vec![])],
                        ),
                    ),
                    field(
                        "serde_map",
                        external(
                            "serde_json::Map",
                            vec![
                                external("std::string::String", vec![]),
                                external("serde_json::Value", vec![]),
                            ],
                        ),
                    ),
                    field("number", external("serde_json::Number", vec![])),
                    field(
                        "scalar_box",
                        external(
                            "std::boxed::Box",
                            vec![external("core::primitive::u32", vec![])],
                        ),
                    ),
                ]),
            )]),
        };
        assert_eq!(
            derive(&graph),
            Ok(Closure {
                roots: vec![root.clone()],
                nodes: BTreeMap::from([(
                    root,
                    NominalRule::Struct(vec![
                        (
                            "map".into(),
                            Rule::TreeMap {
                                key: Box::new(Rule::String),
                                value: Box::new(Rule::Value)
                            }
                        ),
                        ("raw".into(), Rule::RawString),
                        ("name".into(), Rule::RawString),
                        (
                            "serde_map".into(),
                            Rule::TreeMap {
                                key: Box::new(Rule::String),
                                value: Box::new(Rule::Value)
                            }
                        ),
                        ("number".into(), Rule::Number),
                        ("scalar_box".into(), Rule::SizedBox(Box::new(Rule::Scalar))),
                    ])
                )]),
            })
        );
    }

    #[test]
    fn retirement_enum_rule_accepts_only_fixed_tags_or_the_exact_json_field() {
        let scalar = owner("FakeScalar");
        let graph = Graph {
            roots: vec![scalar.clone()],
            nodes: BTreeMap::from([(
                scalar.clone(),
                Body::Enum(vec![
                    Variant {
                        name: "A".into(),
                        fields: vec![],
                    },
                    Variant {
                        name: "B".into(),
                        fields: vec![],
                    },
                ]),
            )]),
        };
        assert_eq!(
            derive(&graph),
            Ok(Closure {
                roots: vec![scalar.clone()],
                nodes: BTreeMap::from([(scalar.clone(), NominalRule::ScalarEnum)]),
            })
        );
        let mut empty_enum = graph.clone();
        empty_enum.nodes.insert(scalar.clone(), Body::Enum(vec![]));
        assert_eq!(derive(&empty_enum), Err(Refusal::UnsupportedType));
        let mut generic_scalar = scalar.clone();
        generic_scalar
            .arguments
            .push(external("core::primitive::u32", vec![]));
        let generic_enum = Graph {
            roots: vec![generic_scalar.clone()],
            nodes: BTreeMap::from([(generic_scalar, graph.nodes[&scalar].clone())]),
        };
        assert_eq!(derive(&generic_enum), Err(Refusal::UnsupportedType));
        let mut duplicate_tags = graph.clone();
        duplicate_tags.nodes.insert(
            scalar.clone(),
            Body::Enum(vec![
                Variant {
                    name: "A".into(),
                    fields: vec![],
                },
                Variant {
                    name: "A".into(),
                    fields: vec![],
                },
            ]),
        );
        assert_eq!(derive(&duplicate_tags), Err(Refusal::UnsupportedType));
        let mut payload = graph;
        let Body::Enum(variants) = payload.nodes.get_mut(&scalar).unwrap() else {
            panic!("fixed enum fixture");
        };
        variants[0]
            .fields
            .push(field("value", external("core::primitive::u32", vec![])));
        assert_eq!(derive(&payload), Err(Refusal::UnsupportedType));
    }

    #[test]
    fn retirement_json_field_preserves_only_its_active_payload() {
        let id = Id {
            module: "auctioneer_openrtb::types::field".into(),
            name: "JsonField".into(),
            arguments: vec![external("core::primitive::u32", vec![])],
        };
        let body = Body::Enum(vec![
            Variant {
                name: "Missing".into(),
                fields: vec![],
            },
            Variant {
                name: "Null".into(),
                fields: vec![],
            },
            Variant {
                name: "Value".into(),
                fields: vec![field("0", external("core::primitive::u32", vec![]))],
            },
        ]);
        let graph = Graph {
            roots: vec![id.clone()],
            nodes: BTreeMap::from([(id.clone(), body.clone())]),
        };
        assert_eq!(
            derive(&graph),
            Ok(Closure {
                roots: vec![id.clone()],
                nodes: BTreeMap::from([(
                    id.clone(),
                    NominalRule::JsonField {
                        payload: Rule::Scalar
                    }
                )]),
            })
        );
        assert_json_field_drifts(&graph, &id, &body);
    }

    fn assert_json_field_drifts(graph: &Graph, id: &Id, body: &Body) {
        for changed in ["WrongJsonField", "Value"] {
            let mut wrong_id = id.clone();
            wrong_id.name = changed.into();
            let wrong = Graph {
                roots: vec![wrong_id.clone()],
                nodes: BTreeMap::from([(wrong_id, body.clone())]),
            };
            assert_eq!(derive(&wrong), Err(Refusal::UnsupportedType));
        }
        let mut wrong_module = id.clone();
        wrong_module.module = "fake_module".into();
        assert_eq!(
            derive(&Graph {
                roots: vec![wrong_module.clone()],
                nodes: BTreeMap::from([(wrong_module, body.clone())]),
            }),
            Err(Refusal::UnsupportedType)
        );
        for arguments in [
            vec![],
            vec![external("core::primitive::u64", vec![])],
            vec![
                external("core::primitive::u32", vec![]),
                external("core::primitive::u32", vec![]),
            ],
            vec![Ty::Parameter("T".into())],
        ] {
            let mut changed_id = id.clone();
            changed_id.arguments = arguments;
            assert_eq!(
                derive(&Graph {
                    roots: vec![changed_id.clone()],
                    nodes: BTreeMap::from([(changed_id, body.clone())]),
                }),
                Err(Refusal::UnsupportedType)
            );
        }
        let Body::Enum(original_variants) = &body else {
            panic!("JsonField fixture")
        };
        let mut shapes = Vec::new();
        let mut renamed = original_variants.clone();
        renamed[0].name = "Absent".into();
        shapes.push(renamed);
        let mut missing_payload = original_variants.clone();
        missing_payload[0]
            .fields
            .push(field("0", external("core::primitive::u32", vec![])));
        shapes.push(missing_payload);
        let mut wrong_field = original_variants.clone();
        wrong_field[2].fields[0].name = "payload".into();
        shapes.push(wrong_field);
        let mut wrong_payload = original_variants.clone();
        wrong_payload[2].fields[0].ty = external("core::primitive::u64", vec![]);
        shapes.push(wrong_payload);
        let mut extra_variant = original_variants.clone();
        extra_variant.push(Variant {
            name: "Extra".into(),
            fields: vec![],
        });
        shapes.push(extra_variant);
        for variants in shapes {
            assert_eq!(
                derive(&Graph {
                    roots: vec![id.clone()],
                    nodes: BTreeMap::from([(id.clone(), Body::Enum(variants))]),
                }),
                Err(Refusal::UnsupportedType)
            );
        }
        assert!(
            derive(graph).is_ok(),
            "restored JsonField remains supported"
        );
    }
}
