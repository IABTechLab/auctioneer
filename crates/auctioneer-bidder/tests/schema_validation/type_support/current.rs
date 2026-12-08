//! Actual own-type DATA, retained only through the existing source window.

use super::graph::{self, Body, Graph, Root, SourceModule, Ty};
use super::witness;
use crate::schema_build::application::CapturedSeed;
use crate::schema_validation::handoff::SourceInputs;
use crate::schema_validation::operations::source_syntax::parse_file;
use quote::quote;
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
    ("auctioneer_bidder", "crates/auctioneer-bidder/src/lib.rs"),
    (
        "auctioneer_bidder::types",
        "crates/auctioneer-bidder/src/types.rs",
    ),
];

#[derive(Debug)]
pub(in crate::schema_validation) struct Inspection {
    graph: Result<Graph, String>,
    witnesses: Result<Vec<(String, String)>, String>,
    manifest: super::manifest::Inspection,
}

pub(in crate::schema_validation) fn inspect(
    inputs: &SourceInputs<'_>,
    seed: &CapturedSeed,
) -> Inspection {
    let inspected = inspect_sources(inputs);
    let manifest = super::manifest::inspect(inputs, seed);
    match inspected {
        Ok((graph, witnesses)) => Inspection {
            graph: Ok(graph),
            witnesses,
            manifest,
        },
        Err(error) => Inspection {
            graph: Err(error.clone()),
            witnesses: Err(error),
            manifest,
        },
    }
}

type Witnesses = Result<Vec<(String, String)>, String>;

fn inspect_sources(inputs: &SourceInputs<'_>) -> Result<(Graph, Witnesses), String> {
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
    let witnesses = check_witnesses(&graph, &files);
    Ok((graph, witnesses))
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

fn canonical_type(ty: &Ty, root: &str) -> Result<syn::Type, String> {
    let (path, arguments) = match ty {
        Ty::Own(id) => (format!("{}::{}", id.module, id.name), &id.arguments),
        Ty::External(name, arguments) => ((*name).to_owned(), arguments),
        Ty::Parameter(name) => return Err(name.clone()),
    };
    let mut parts = path
        .split("::")
        .map(|part| syn::Ident::new(part, proc_macro2::Span::call_site()))
        .collect::<Vec<_>>();
    let own = parts.first().is_some_and(|part| part == root);
    if own && let Some(first) = parts.first_mut() {
        *first = syn::Ident::new("crate", proc_macro2::Span::call_site());
    }
    let base = if own {
        quote!(#(#parts)::*)
    } else {
        quote!(::#(#parts)::*)
    };
    let values = arguments
        .iter()
        .map(|child| canonical_type(child, root))
        .collect::<Result<Vec<_>, _>>()?;
    let tokens = if values.is_empty() {
        base
    } else {
        quote!(#base<#(#values),*>)
    };
    syn::parse2(tokens).map_err(|error| error.to_string())
}

fn check_witnesses(graph: &Graph, files: &[(&str, syn::File)]) -> Witnesses {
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
        let valid = if id.module == "auctioneer_openrtb::normalized"
            && id.name == "NormalizedBidRequest"
        {
            super::check_parent(&quote!(#file).to_string().into_bytes()).is_ok()
        } else if id.module == "auctioneer_openrtb::types::field" && id.name == "JsonField" {
            witness::generic_payload(file)
        } else if let Some(field) = witness_field(body, graph) {
            let member = field.name.parse::<u32>().map_or_else(
                |_| {
                    syn::Member::Named(syn::Ident::new(&field.name, proc_macro2::Span::call_site()))
                },
                |index| {
                    syn::Member::Unnamed(syn::Index {
                        index,
                        span: proc_macro2::Span::call_site(),
                    })
                },
            );
            let root = id
                .module
                .split("::")
                .next()
                .ok_or_else(|| id.module.clone())?;
            witness::field_move(file, &owner, &member, &canonical_type(&field.ty, root)?)
        } else {
            witness::empty_drop(file, &owner)
        };
        if !valid {
            missing.push(nominal);
        }
    }
    Ok(missing)
}

fn witness_field<'a>(body: &'a Body, graph: &Graph) -> Option<&'a graph::Field> {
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
        ("auctioneer_bidder::types", "BidderName"),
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
    assert_eq!(
        (
            actual_nominals,
            &inspected.witnesses,
            super::manifest::corresponds(&inspected.manifest)
        ),
        (Ok(expected), &Ok(Vec::new()), true),
        "actual own graph, compiler witnesses and manifest must all correspond: {:?}",
        inspected.manifest
    );
}
