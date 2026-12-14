//! Symbolic retirement rules from the existing resolved own-type graph.
//!
//! These rules retain child ownership. Runtime populations, last-release
//! schedules, numeric helper effects and target layout/stack facts are separate.
//! `Value`, `Number` and map profiles still require the existing dependency premise.
//! The report owner still owes dependency-tuple checks; this data discharges none.
//! Exact types remain in the paired `Graph`; `Closure` alone is not source proof.

use super::graph::{Body, Field, Graph, Id, Ty, Variant};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Rule {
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
pub(in crate::schema_validation) enum NominalRule {
    Struct(Vec<(String, Rule)>),
    ScalarEnum,
    // Only one alternative is active; never sum all alternatives as owners.
    FixedPayloadEnum(Vec<FixedPayloadVariant>),
    JsonField { payload: Rule },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct FixedPayloadVariant {
    name: String,
    fields: Vec<(String, Ty, Rule)>,
}

impl FixedPayloadVariant {
    pub(in crate::schema_validation) fn name(&self) -> &str {
        &self.name
    }

    pub(in crate::schema_validation) fn fields(&self) -> &[(String, Ty, Rule)] {
        &self.fields
    }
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
pub(in crate::schema_validation) enum LastRelease {
    Unresolved,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum NormalRetirementRefusal {
    Correspondence,
}

/// Borrowed normal-cleanup type data from the existing source/rule pair.
/// This supplies no release-site join, population, cost or target fact.
#[derive(Debug)]
pub(in crate::schema_validation) struct NormalRetirement<'a> {
    graph: &'a Graph,
    closure: &'a Closure,
    last_release: LastRelease,
}

impl<'a> NormalRetirement<'a> {
    pub(super) fn new(
        graph: &'a Graph,
        closure: &'a Closure,
    ) -> Result<Self, NormalRetirementRefusal> {
        if graph.roots.is_empty()
            || graph.roots != closure.roots
            || graph.roots.iter().any(|id| !graph.nodes.contains_key(id))
            || !graph.nodes.keys().eq(closure.nodes.keys())
        {
            return Err(NormalRetirementRefusal::Correspondence);
        }
        Ok(Self {
            graph,
            closure,
            last_release: LastRelease::Unresolved,
        })
    }

    pub(in crate::schema_validation) fn roots(&self) -> &[Id] {
        &self.graph.roots
    }

    pub(in crate::schema_validation) fn nodes(&self) -> &BTreeMap<Id, NominalRule> {
        self.closure.nodes()
    }

    pub(in crate::schema_validation) const fn last_release(&self) -> LastRelease {
        self.last_release
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Refusal {
    MissingOwner,
    UnsupportedType,
    RecursiveOwner,
}

pub(super) fn derive(graph: &Graph) -> Result<Closure, Refusal> {
    if graph.roots.is_empty()
        || graph.roots.iter().collect::<BTreeSet<_>>().len() != graph.roots.len()
        || graph
            .roots
            .iter()
            .any(|root| !graph.nodes.contains_key(root))
    {
        return Err(Refusal::MissingOwner);
    }
    let mut nodes = BTreeMap::new();
    let mut visiting = BTreeSet::new();
    for root in &graph.roots {
        derive_owner(root, graph, &mut nodes, &mut visiting)?;
    }
    Ok(Closure {
        roots: graph.roots.clone(),
        nodes,
    })
}

fn derive_owner(
    id: &Id,
    graph: &Graph,
    nodes: &mut BTreeMap<Id, NominalRule>,
    visiting: &mut BTreeSet<Id>,
) -> Result<(), Refusal> {
    if nodes.contains_key(id) {
        return Ok(());
    }
    if !visiting.insert(id.clone()) {
        return Err(Refusal::RecursiveOwner);
    }
    let body = graph.nodes.get(id).ok_or(Refusal::MissingOwner)?;
    let rule = if id.module == "auctioneer_openrtb::types::field" && id.name == "JsonField" {
        derive_json_field(id, body, graph, nodes, visiting)?
    } else if id.module == "auctioneer_openrtb::ext::request_prebid" && id.name == "DebugSignal" {
        derive_debug_signal(id, body, graph, nodes, visiting)?
    } else {
        if !id.arguments.is_empty() {
            return Err(Refusal::UnsupportedType);
        }
        match body {
            Body::Struct(fields) => {
                let mut names = BTreeSet::new();
                let mut rules = Vec::new();
                for field in fields {
                    if !names.insert(field.name.as_str()) {
                        return Err(Refusal::UnsupportedType);
                    }
                    rules.push((
                        field.name.clone(),
                        derive_type(&field.ty, graph, nodes, visiting)?,
                    ));
                }
                NominalRule::Struct(rules)
            }
            Body::Enum(variants) => {
                let mut names = BTreeSet::new();
                if variants.is_empty()
                    || variants.iter().any(|variant| {
                        !variant.fields.is_empty() || !names.insert(variant.name.as_str())
                    })
                {
                    return Err(Refusal::UnsupportedType);
                }
                NominalRule::ScalarEnum
            }
        }
    };
    visiting.remove(id);
    nodes.insert(id.clone(), rule);
    Ok(())
}

// Only this existing canonical own type has the finite scalar-payload profile.
// The paired graph and existing compiled no-Drop witness still own provenance.
fn derive_debug_signal(
    id: &Id,
    body: &Body,
    graph: &Graph,
    nodes: &mut BTreeMap<Id, NominalRule>,
    visiting: &mut BTreeSet<Id>,
) -> Result<NominalRule, Refusal> {
    if !id.arguments.is_empty() {
        return Err(Refusal::UnsupportedType);
    }
    let Body::Enum(variants) = body else {
        return Err(Refusal::UnsupportedType);
    };
    let [
        Variant {
            name: int,
            fields: int_fields,
        },
        Variant {
            name: boolean,
            fields: bool_fields,
        },
    ] = variants.as_slice()
    else {
        return Err(Refusal::UnsupportedType);
    };
    let [
        Field {
            name: int_field,
            ty: Ty::External("core::primitive::i32", int_arguments),
        },
    ] = int_fields.as_slice()
    else {
        return Err(Refusal::UnsupportedType);
    };
    let [
        Field {
            name: bool_field,
            ty: Ty::External("core::primitive::bool", bool_arguments),
        },
    ] = bool_fields.as_slice()
    else {
        return Err(Refusal::UnsupportedType);
    };
    if int != "Int"
        || boolean != "Bool"
        || int_field != "0"
        || bool_field != "0"
        || !int_arguments.is_empty()
        || !bool_arguments.is_empty()
    {
        return Err(Refusal::UnsupportedType);
    }
    let alternatives = variants
        .iter()
        .map(|variant| {
            let fields = variant
                .fields
                .iter()
                .map(|field| {
                    Ok((
                        field.name.clone(),
                        field.ty.clone(),
                        derive_type(&field.ty, graph, nodes, visiting)?,
                    ))
                })
                .collect::<Result<Vec<_>, Refusal>>()?;
            Ok(FixedPayloadVariant {
                name: variant.name.clone(),
                fields,
            })
        })
        .collect::<Result<Vec<_>, Refusal>>()?;
    Ok(NominalRule::FixedPayloadEnum(alternatives))
}

fn derive_json_field(
    id: &Id,
    body: &Body,
    graph: &Graph,
    nodes: &mut BTreeMap<Id, NominalRule>,
    visiting: &mut BTreeSet<Id>,
) -> Result<NominalRule, Refusal> {
    let [payload] = id.arguments.as_slice() else {
        return Err(Refusal::UnsupportedType);
    };
    let Body::Enum(variants) = body else {
        return Err(Refusal::UnsupportedType);
    };
    if !matches!(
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
    ) {
        return Err(Refusal::UnsupportedType);
    }
    Ok(NominalRule::JsonField {
        payload: derive_type(payload, graph, nodes, visiting)?,
    })
}

fn derive_type(
    ty: &Ty,
    graph: &Graph,
    nodes: &mut BTreeMap<Id, NominalRule>,
    visiting: &mut BTreeSet<Id>,
) -> Result<Rule, Refusal> {
    match ty {
        Ty::Own(id) => {
            derive_owner(id, graph, nodes, visiting)?;
            Ok(Rule::Own(id.clone()))
        }
        Ty::Parameter(_) => Err(Refusal::UnsupportedType),
        Ty::External(name, arguments) => match (*name, arguments.as_slice()) {
            (
                "()"
                | "core::primitive::bool"
                | "core::primitive::char"
                | "core::primitive::u8"
                | "core::primitive::u16"
                | "core::primitive::u32"
                | "core::primitive::u64"
                | "core::primitive::u128"
                | "core::primitive::usize"
                | "core::primitive::i8"
                | "core::primitive::i16"
                | "core::primitive::i32"
                | "core::primitive::i64"
                | "core::primitive::i128"
                | "core::primitive::isize"
                | "core::primitive::f32"
                | "core::primitive::f64",
                [],
            ) => Ok(Rule::Scalar),
            ("std::string::String", []) => Ok(Rule::String),
            ("serde_json::Value", []) => Ok(Rule::Value),
            ("serde_json::Number", []) => Ok(Rule::Number),
            ("core::option::Option", [payload]) => Ok(Rule::Option(Box::new(derive_type(
                payload, graph, nodes, visiting,
            )?))),
            ("std::vec::Vec", [element]) => Ok(Rule::Vector(Box::new(derive_type(
                element, graph, nodes, visiting,
            )?))),
            (
                "std::boxed::Box",
                [
                    Ty::External(
                        "core::primitive::str" | "serde_json::value::RawValue",
                        pointee_arguments,
                    ),
                ],
            ) if pointee_arguments.is_empty() => Ok(Rule::RawString),
            // Every other accepted rule describes a known sized owner. Bare str,
            // RawValue, unknown types and custom-allocator arities never reach it.
            ("std::boxed::Box", [pointee]) => Ok(Rule::SizedBox(Box::new(derive_type(
                pointee, graph, nodes, visiting,
            )?))),
            ("std::collections::BTreeMap", [key, value]) => Ok(Rule::TreeMap {
                key: Box::new(derive_type(key, graph, nodes, visiting)?),
                value: Box::new(derive_type(value, graph, nodes, visiting)?),
            }),
            (
                "serde_json::Map",
                [
                    Ty::External("std::string::String", key_arguments),
                    Ty::External("serde_json::Value", value_arguments),
                ],
            ) if key_arguments.is_empty() && value_arguments.is_empty() => Ok(Rule::TreeMap {
                key: Box::new(Rule::String),
                value: Box::new(Rule::Value),
            }),
            _ => Err(Refusal::UnsupportedType),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::{Closure, FixedPayloadVariant, Refusal, derive};
    use crate::schema_validation::type_support::graph::{Body, Field, Graph, Id, Ty, Variant};
    use crate::schema_validation::type_support::{
        LastRelease, NominalRule, NormalRetirement, NormalRetirementRefusal, Rule,
    };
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
    fn normal_retirement_borrows_existing_roots_and_rules_with_last_release_open() {
        let graph = fixture();
        let closure = derive(&graph).unwrap();
        let normal = NormalRetirement::new(&graph, &closure).unwrap();
        assert_eq!(normal.roots(), &[owner("FakeParent")]);
        let root: &Id = &normal.roots()[0];
        let arguments: &[Ty] = &root.arguments;
        assert!(arguments.is_empty());
        assert_eq!(normal.nodes(), closure.nodes());
        assert_eq!(
            normal.nodes().get(&owner("FakeChild")),
            Some(&NominalRule::Struct(vec![("code".into(), Rule::Scalar)]))
        );
        assert_eq!(normal.last_release(), LastRelease::Unresolved);
    }

    #[test]
    fn normal_retirement_refuses_an_unpaired_source_or_root() {
        let graph = fixture();
        let closure = derive(&graph).unwrap();
        assert_eq!(NormalRetirement::new(&graph, &closure).map(|_| ()), Ok(()));
        let mut missing_source = graph.clone();
        assert!(missing_source.nodes.remove(&owner("FakeChild")).is_some());
        assert!(matches!(
            NormalRetirement::new(&missing_source, &closure),
            Err(NormalRetirementRefusal::Correspondence)
        ));
        let mut missing_root = closure.clone();
        missing_root.roots.clear();
        assert!(matches!(
            NormalRetirement::new(&graph, &missing_root),
            Err(NormalRetirementRefusal::Correspondence)
        ));
        assert_eq!(NormalRetirement::new(&graph, &closure).map(|_| ()), Ok(()));
    }

    fn debug_signal_graph() -> Graph {
        let id = Id {
            module: "auctioneer_openrtb::ext::request_prebid".into(),
            name: "DebugSignal".into(),
            arguments: vec![],
        };
        Graph {
            roots: vec![id.clone()],
            nodes: BTreeMap::from([(
                id,
                Body::Enum(vec![
                    Variant {
                        name: "Int".into(),
                        fields: vec![field("0", external("core::primitive::i32", vec![]))],
                    },
                    Variant {
                        name: "Bool".into(),
                        fields: vec![field("0", external("core::primitive::bool", vec![]))],
                    },
                ]),
            )]),
        }
    }

    #[test]
    fn retirement_exact_debug_signal_preserves_typed_alternatives() {
        let graph = debug_signal_graph();
        let id = Id {
            module: "auctioneer_openrtb::ext::request_prebid".into(),
            name: "DebugSignal".into(),
            arguments: vec![],
        };
        assert_eq!(
            derive(&graph),
            Ok(Closure {
                roots: vec![id.clone()],
                nodes: BTreeMap::from([(
                    id,
                    NominalRule::FixedPayloadEnum(vec![
                        FixedPayloadVariant {
                            name: "Int".into(),
                            fields: vec![(
                                "0".into(),
                                external("core::primitive::i32", vec![]),
                                Rule::Scalar,
                            )],
                        },
                        FixedPayloadVariant {
                            name: "Bool".into(),
                            fields: vec![(
                                "0".into(),
                                external("core::primitive::bool", vec![]),
                                Rule::Scalar,
                            )],
                        },
                    ]),
                )]),
            })
        );
    }

    #[test]
    fn retirement_exact_debug_signal_refuses_identity_shadow_and_shape_changes() {
        let original = debug_signal_graph();
        let id = original.roots[0].clone();
        let body = original.nodes[&id].clone();
        assert_eq!(derive(&original).map(|_| ()), Ok(()));
        let mut wrong_module = id.clone();
        wrong_module.module = "fake_module".into();
        let mut wrong_name = id.clone();
        wrong_name.name = "FakeScalar".into();
        let mut generic = id.clone();
        generic
            .arguments
            .push(external("core::primitive::u32", vec![]));
        for changed_id in [wrong_module, wrong_name, generic] {
            assert_eq!(
                derive(&Graph {
                    roots: vec![changed_id.clone()],
                    nodes: BTreeMap::from([(changed_id, body.clone())]),
                }),
                Err(Refusal::UnsupportedType)
            );
        }
        for ty in [
            external("core::primitive::u32", vec![]),
            external("std::string::String", vec![]),
            external("fake_module::i32", vec![]),
            Ty::Own(owner("i32")),
            Ty::Parameter("T".into()),
            external(
                "core::primitive::i32",
                vec![external("core::primitive::u32", vec![])],
            ),
        ] {
            let mut changed = debug_signal_graph();
            let Body::Enum(variants) = changed.nodes.get_mut(&id).unwrap() else {
                panic!("DebugSignal fixture")
            };
            variants[0].fields[0].ty = ty;
            assert_eq!(derive(&changed), Err(Refusal::UnsupportedType));
        }
        let Body::Enum(variants) = &body else {
            panic!("DebugSignal fixture")
        };
        let mut shapes = vec![Body::Struct(vec![])];
        let mut wrong_tag = variants.clone();
        wrong_tag[0].name = "Other".into();
        shapes.push(Body::Enum(wrong_tag));
        let mut wrong_field = variants.clone();
        wrong_field[0].fields[0].name = "value".into();
        shapes.push(Body::Enum(wrong_field));
        let mut reversed = variants.clone();
        reversed.reverse();
        shapes.push(Body::Enum(reversed));
        let mut extra = variants.clone();
        extra.push(Variant {
            name: "Extra".into(),
            fields: vec![],
        });
        shapes.push(Body::Enum(extra));
        let mut unit = variants.clone();
        for variant in &mut unit {
            variant.fields.clear();
        }
        shapes.push(Body::Enum(unit));
        let mut extra_field = variants.clone();
        extra_field[0]
            .fields
            .push(field("1", external("core::primitive::i32", vec![])));
        shapes.push(Body::Enum(extra_field));
        for changed_body in shapes {
            assert_eq!(
                derive(&Graph {
                    roots: vec![id.clone()],
                    nodes: BTreeMap::from([(id.clone(), changed_body)]),
                }),
                Err(Refusal::UnsupportedType)
            );
        }
        assert_eq!(derive(&debug_signal_graph()).map(|_| ()), Ok(()));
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
