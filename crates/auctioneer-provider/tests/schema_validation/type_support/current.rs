//! Actual own-type DATA, retained only through the existing source window.

use super::graph::{self, Graph, Id, Root, SourceModule, TypedBoxField};
use super::witness;
use super::{metadata, retirement};
use crate::schema_build::application::CapturedSeed;
use crate::schema_validation::handoff::SourceInputs;
use crate::schema_validation::operations::source_syntax::parse_file;
use auctioneer_openrtb::field_metadata::{FieldMetadata as _, REQUEST};
use auctioneer_openrtb::types::bid_request::Imp;
use std::collections::BTreeSet;

const MODULES: [(&str, &str); 19] = [
    ("auctioneer_openrtb", "crates/auctioneer-openrtb/src/lib.rs"),
    (
        "auctioneer_openrtb::types",
        "crates/auctioneer-openrtb/src/types/mod.rs",
    ),
    (
        "auctioneer_openrtb::types::bid_request",
        "crates/auctioneer-openrtb/src/types/bid_request.rs",
    ),
    (
        "auctioneer_openrtb::types::device",
        "crates/auctioneer-openrtb/src/types/device.rs",
    ),
    (
        "auctioneer_openrtb::types::inventory",
        "crates/auctioneer-openrtb/src/types/inventory.rs",
    ),
    (
        "auctioneer_openrtb::types::user",
        "crates/auctioneer-openrtb/src/types/user.rs",
    ),
    (
        "auctioneer_openrtb::types::regs",
        "crates/auctioneer-openrtb/src/types/regs.rs",
    ),
    (
        "auctioneer_openrtb::types::source",
        "crates/auctioneer-openrtb/src/types/source.rs",
    ),
    (
        "auctioneer_openrtb::types::field",
        "crates/auctioneer-openrtb/src/types/field.rs",
    ),
    (
        "auctioneer_openrtb::ext",
        "crates/auctioneer-openrtb/src/ext/mod.rs",
    ),
    (
        "auctioneer_openrtb::ext::imp",
        "crates/auctioneer-openrtb/src/ext/imp.rs",
    ),
    (
        "auctioneer_openrtb::ext::misc",
        "crates/auctioneer-openrtb/src/ext/misc.rs",
    ),
    (
        "auctioneer_openrtb::ext::request_prebid",
        "crates/auctioneer-openrtb/src/ext/request_prebid.rs",
    ),
    (
        "auctioneer_openrtb::normalized",
        "crates/auctioneer-openrtb/src/normalized.rs",
    ),
    (
        "auctioneer_exchange",
        "crates/auctioneer-exchange/src/lib.rs",
    ),
    (
        "auctioneer_exchange::split",
        "crates/auctioneer-exchange/src/split/mod.rs",
    ),
    (
        "auctioneer_exchange::response",
        "crates/auctioneer-exchange/src/response.rs",
    ),
    (
        "auctioneer_provider",
        "crates/auctioneer-provider/src/lib.rs",
    ),
    (
        "auctioneer_provider::types",
        "crates/auctioneer-provider/src/types.rs",
    ),
];

#[derive(Debug)]
pub(in crate::schema_validation) struct Inspection {
    // Keep exact source types/tags and their symbolic rules in the same capture.
    graph: Result<Graph, String>,
    witnesses: Result<Vec<(String, String)>, String>,
    metadata: Result<(), String>,
    typed_boxes: Result<Vec<TypedBoxField>, String>,
    retirement: Result<retirement::Closure, String>,
    manifest: super::manifest::Inspection,
}

impl Inspection {
    /// Borrow the retained pair; final-owner and caller cleanup joins stay open.
    pub(in crate::schema_validation) fn retirement(
        &self,
    ) -> Result<super::NormalRetirement<'_>, super::NormalRetirementRefusal> {
        let graph = self
            .graph
            .as_ref()
            .map_err(|_error| retirement::NormalRetirementRefusal::Correspondence)?;
        let closure = self
            .retirement
            .as_ref()
            .map_err(|_error| retirement::NormalRetirementRefusal::Correspondence)?;
        retirement::NormalRetirement::new(graph, closure)
    }
}

pub(in crate::schema_validation) fn inspect(
    inputs: &SourceInputs<'_>,
    seed: &CapturedSeed,
) -> Inspection {
    let inspected = inspect_sources(inputs);
    let manifest = super::manifest::inspect(inputs, seed);
    match inspected {
        Ok((graph, witnesses, metadata, typed_boxes)) => {
            let retirement = if witnesses.as_ref().is_ok_and(Vec::is_empty)
                && metadata.is_ok()
                && typed_boxes.is_ok()
                && super::manifest::corresponds(&manifest)
            {
                retirement::derive(&graph).map_err(|error| format!("{error:?}"))
            } else {
                Err("own-type correspondence incomplete".to_owned())
            };
            Inspection {
                graph: Ok(graph),
                witnesses,
                metadata,
                typed_boxes,
                retirement,
                manifest,
            }
        }
        Err(error) => Inspection {
            graph: Err(error.clone()),
            witnesses: Err(error.clone()),
            metadata: Err(error.clone()),
            typed_boxes: Err(error.clone()),
            retirement: Err(error),
            manifest,
        },
    }
}

type Witnesses = Result<Vec<(String, String)>, String>;
type TypedBoxes = Result<Vec<TypedBoxField>, String>;
type InspectedTypes = (Graph, Witnesses, Result<(), String>, TypedBoxes);

fn inspect_sources(inputs: &SourceInputs<'_>) -> Result<InspectedTypes, String> {
    let files = MODULES
        .iter()
        .map(|(module, path)| {
            let (_, bytes, _) = inputs
                .source_record(path)
                .ok_or_else(|| (*path).to_owned())?;
            let file = parse_file(bytes).map_err(|()| (*path).to_owned())?;
            Ok((*module, file))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let sources = files
        .iter()
        .map(|(module, file)| SourceModule { module, file })
        .collect::<Vec<_>>();
    let roots = [
        Root {
            module: "auctioneer_openrtb::types::bid_request",
            name: "Imp",
        },
        Root {
            module: "auctioneer_openrtb::types::bid_request",
            name: "BidRequest",
        },
        Root {
            module: "auctioneer_exchange::response",
            name: "ErrorEntry",
        },
        Root {
            module: "auctioneer_openrtb",
            name: "NormalizedBidRequest",
        },
        Root {
            module: "auctioneer_exchange",
            name: "PerBidderRequest",
        },
    ];
    let graph = graph::derive(&sources, &roots).map_err(|error| format!("{error:?}"))?;
    let witnesses = witness::check(&graph, &files);
    let metadata = compiled_wire(&graph, &sources);
    let typed_boxes = graph::typed_box_fields(&graph).map_err(|error| format!("{error:?}"));
    Ok((graph, witnesses, metadata, typed_boxes))
}

fn compiled_wire(graph: &Graph, sources: &[SourceModule<'_>]) -> Result<(), String> {
    let root = |name| {
        graph
            .roots
            .iter()
            .find(|id| id.module == "auctioneer_openrtb::types::bid_request" && id.name == name)
            .ok_or_else(|| format!("missing wire root: {name}"))
    };
    let request = root("BidRequest")?;
    let impression = root("Imp")?;
    let compiled_imp = Imp::MODEL.ok_or_else(|| "missing compiled impression model".to_owned())?;
    metadata::cross_check(
        graph,
        sources,
        &[(request, REQUEST), (impression, compiled_imp)],
    )
    .map_err(|error| format!("{error:?}"))
}

pub(in crate::schema_validation) fn assert_current(inspected: &Inspection) {
    let actual_nominals = inspected.graph.as_ref().map(|graph| {
        graph
            .nodes
            .keys()
            .map(|id| (id.module.as_str(), id.name.as_str()))
            .collect::<BTreeSet<_>>()
    });
    let mut expected = BTreeSet::new();
    for (module, names) in [
        (
            "auctioneer_openrtb::types::bid_request",
            "BidRequest BidRequestExt Imp Banner Format Video Native Audio",
        ),
        (
            "auctioneer_openrtb::types::device",
            "Device Geo UserAgent BrandVersion BrandVersionFields",
        ),
        (
            "auctioneer_openrtb::types::inventory",
            "Site App Dooh Publisher",
        ),
        ("auctioneer_openrtb::types::user", "User Eid EidUid"),
        ("auctioneer_openrtb::types::regs", "Regs"),
        ("auctioneer_openrtb::types::source", "Source"),
        ("auctioneer_openrtb::types::field", "JsonField"),
        ("auctioneer_openrtb::ext::imp", "ImpExt ExtImpPrebid"),
        (
            "auctioneer_openrtb::ext::misc",
            "SiteExt PublisherExt PublisherExtPrebid DeviceExt DeviceExtPrebid DeviceInterstitial RegsExt SourceExt UserExt",
        ),
        (
            "auctioneer_openrtb::ext::request_prebid",
            "ExtRequestPrebid ExtRequestTargeting DebugSignal Channel",
        ),
        (
            "auctioneer_openrtb::normalized",
            "NormalizedBidRequest NonFatalWarning WarningCode",
        ),
        ("auctioneer_exchange::response", "ErrorEntry"),
        ("auctioneer_exchange::split", "PerBidderRequest"),
        ("auctioneer_provider::types", "BidderName"),
    ] {
        for name in names.split_whitespace() {
            expected.insert((module, name));
        }
    }
    assert_eq!(
        expected.len(),
        44,
        "the independent current nominal roster must remain complete"
    );
    let typed_boxes = Ok(vec![
        TypedBoxField {
            owner: Id {
                module: "auctioneer_openrtb::types::device".to_owned(),
                name: "BrandVersion".to_owned(),
                arguments: Vec::new(),
            },
            field: "fields".to_owned(),
            pointee: Id {
                module: "auctioneer_openrtb::types::device".to_owned(),
                name: "BrandVersionFields".to_owned(),
                arguments: Vec::new(),
            },
        },
        TypedBoxField {
            owner: Id {
                module: "auctioneer_openrtb::types::device".to_owned(),
                name: "Device".to_owned(),
                arguments: Vec::new(),
            },
            field: "sua".to_owned(),
            pointee: Id {
                module: "auctioneer_openrtb::types::device".to_owned(),
                name: "UserAgent".to_owned(),
                arguments: Vec::new(),
            },
        },
    ]);
    assert_eq!(
        &inspected.typed_boxes, &typed_boxes,
        "typed-box applicability must bind to the two current owner fields"
    );
    assert_eq!(
        (
            actual_nominals,
            &inspected.witnesses,
            &inspected.metadata,
            super::manifest::corresponds(&inspected.manifest)
        ),
        (Ok(expected), &Ok(Vec::new()), &Ok(()), true),
        "actual own graph, compiler witnesses, compiled metadata and manifest must all correspond: {:?}",
        inspected.manifest
    );
    assert_current_retirement(inspected);
}

fn assert_current_debug_signal_retirement(inspected: &Inspection) {
    let id = Id {
        module: "auctioneer_openrtb::ext::request_prebid".to_owned(),
        name: "DebugSignal".to_owned(),
        arguments: Vec::new(),
    };
    let actual = inspected
        .retirement
        .as_ref()
        .map(|closure| match closure.nodes().get(&id) {
            Some(retirement::NominalRule::FixedPayloadEnum(variants)) => Some(
                variants
                    .iter()
                    .map(|variant| (variant.name().to_owned(), variant.fields().to_vec()))
                    .collect::<Vec<_>>(),
            ),
            _ => None,
        });
    assert_eq!(
        actual,
        Ok(Some(vec![
            (
                "Int".to_owned(),
                vec![(
                    "0".to_owned(),
                    super::graph::Ty::External("core::primitive::i32", Vec::new()),
                    retirement::Rule::Scalar,
                )],
            ),
            (
                "Bool".to_owned(),
                vec![(
                    "0".to_owned(),
                    super::graph::Ty::External("core::primitive::bool", Vec::new()),
                    retirement::Rule::Scalar,
                )],
            ),
        ])),
        "actual DebugSignal must retain its exact typed scalar alternatives"
    );
}

fn assert_current_retirement(inspected: &Inspection) {
    assert_current_debug_signal_retirement(inspected);
    assert_eq!(
        inspected.graph.as_ref().map(|graph| graph
            .roots
            .iter()
            .map(|id| (
                id.module.as_str(),
                id.name.as_str(),
                id.arguments.is_empty()
            ))
            .collect::<Vec<_>>()),
        Ok(vec![
            ("auctioneer_openrtb::types::bid_request", "Imp", true),
            ("auctioneer_openrtb::types::bid_request", "BidRequest", true),
            ("auctioneer_exchange::response", "ErrorEntry", true),
            (
                "auctioneer_openrtb::normalized",
                "NormalizedBidRequest",
                true
            ),
            ("auctioneer_exchange::split", "PerBidderRequest", true),
        ]),
        "the independent five-root retirement roster must remain exact"
    );
    assert_eq!(
        inspected
            .retirement
            .as_ref()
            .map(retirement::Closure::roots),
        inspected.graph.as_ref().map(|graph| graph.roots.as_slice()),
        "symbolic retirement must retain every root in source order"
    );
    assert_eq!(
        inspected
            .retirement
            .as_ref()
            .map(|closure| closure.nodes().keys().collect::<Vec<_>>()),
        inspected
            .graph
            .as_ref()
            .map(|graph| graph.nodes.keys().collect::<Vec<_>>()),
        "symbolic retirement must retain every reachable own instantiation"
    );
}
