//! Exact caller support for impression-local monotonicity only.
//! No whole-root node/byte bound or privacy Work/Storage/Stack price follows.
//! Shared preflight signatures support only immutability under the existing
//! Rust-soundness and owned-type graph premises. All body costs and compiled
//! target/Stack/Storage correspondence retain their existing owners.

use super::{
    Ast, CallerAdmissionSource, CallerAst, CallerContract, CallerStackExpressions, CallerStackSite,
    CallerStorageRefusal, CallerUnit, CapExpression, OriginalCall, Owner, ParsedSources, Refusal,
    SourceAnchor, SourceRole, caller_anchor, context_anchor, free_rule, import_leaves, imports,
    literal_doc, match_free, module, module_free_recipe, module_function_group, module_impl_recipe,
    module_method_recipe, module_production_recipe, only, same, same_impl_kind,
    schema_storage_body, scope_gate, tokens, without_docs,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct MutationSource {
    pub source: SourceAnchor,
    pub signature: Ast<syn::Signature>,
    pub body: Ast<syn::Block>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum ImpRemoval {
    OptionalStringTake,
    MapTidRemove,
    MalformedShadowExtRemove,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct RemovalSite {
    pub source: CallerStackSite,
    pub rule: ImpRemoval,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct ReadOnlyPreflight {
    pub caller: CallerStackSite,
    pub source: SourceAnchor,
    pub signature: Ast<syn::Signature>,
}

/// Conditional support for the Imp forest only, never the scrubbed full root.
/// The paired caller/type/target owners still owe all external boundaries.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CallerImpPreservation {
    scrub_source: SourceAnchor,
    scrub_body: Ast<syn::Block>,
    scrub_calls: Vec<OriginalCall>,
    covered_scrub_calls: Vec<OriginalCall>,
    requested_key: Ast<syn::ItemStruct>,
    impressions_upper: CapExpression,
    imp_nodes_upper: CapExpression,
    requested_identity: CallerStackSite,
    before_scrub: CallerStackSite,
    handoffs: Vec<CallerStackSite>,
    sources: Vec<MutationSource>,
    child_signatures: Vec<(SourceAnchor, Ast<syn::Signature>)>,
    identities: Vec<super::CallerSupportIdentity>,
    removals: Vec<RemovalSite>,
    preflight_boundaries: Vec<CallerStackSite>,
    read_only_preflights: Vec<ReadOnlyPreflight>,
    namespace: Vec<Ast<syn::Item>>,
}

impl CallerImpPreservation {
    // Correspondence with the two original mutation entries only. This does
    // not price preflight bodies or discharge their existing target owners.
    pub(in crate::schema_validation) fn matches_admission(
        &self,
        admission: &CallerAdmissionSource,
    ) -> Result<(), CallerStorageRefusal> {
        if self.scrub_source != admission.imp_mutation_source
            || self.scrub_body != admission.imp_mutation_body
            || self.scrub_calls != admission.imp_mutation_calls
            || self.covered_scrub_calls != admission.unexpanded_imp_mutations
            || self.requested_key != admission.key
        {
            return Err(CallerStorageRefusal::PopulationSource);
        }
        Ok(())
    }
    pub(in crate::schema_validation) fn covered_scrub_calls(&self) -> &[OriginalCall] {
        &self.covered_scrub_calls
    }
    pub(in crate::schema_validation) fn impressions_upper(&self) -> &CapExpression {
        &self.impressions_upper
    }
    pub(in crate::schema_validation) fn imp_nodes_upper(&self) -> &CapExpression {
        &self.imp_nodes_upper
    }
    pub(in crate::schema_validation) fn requested_identity(&self) -> &CallerStackSite {
        &self.requested_identity
    }
    pub(in crate::schema_validation) fn before_scrub(&self) -> &CallerStackSite {
        &self.before_scrub
    }
    pub(in crate::schema_validation) fn handoffs(&self) -> &[CallerStackSite] {
        &self.handoffs
    }
    pub(in crate::schema_validation) fn sources(&self) -> &[MutationSource] {
        &self.sources
    }
    pub(in crate::schema_validation) fn child_signatures(
        &self,
    ) -> &[(SourceAnchor, Ast<syn::Signature>)] {
        &self.child_signatures
    }
    pub(in crate::schema_validation) fn identities(&self) -> &[super::CallerSupportIdentity] {
        &self.identities
    }
    pub(in crate::schema_validation) fn removals(&self) -> &[RemovalSite] {
        &self.removals
    }
    pub(in crate::schema_validation) fn read_only_preflights(&self) -> &[ReadOnlyPreflight] {
        &self.read_only_preflights
    }
    pub(in crate::schema_validation) fn namespace(&self) -> &[Ast<syn::Item>] {
        &self.namespace
    }
    pub(in crate::schema_validation) fn preflight_boundaries(&self) -> &[CallerStackSite] {
        &self.preflight_boundaries
    }
}

fn scrub_namespace(parsed: &ParsedSources) -> Result<Vec<Ast<syn::Item>>, Refusal> {
    let unit = CallerUnit::ScrubRoot;
    let owner = Owner::Caller(unit);
    let file = parsed.file(owner)?;
    let declarations: [syn::ItemMod; 6] = [
        syn::parse_quote!(
            pub mod audit;
        ),
        syn::parse_quote!(
            pub mod classified;
        ),
        syn::parse_quote!(
            pub mod decision;
        ),
        syn::parse_quote!(
            pub mod fields;
        ),
        syn::parse_quote!(
            pub mod limits;
        ),
        syn::parse_quote!(
            pub mod value;
        ),
    ];
    let mut namespace = Vec::new();
    for expected in declarations {
        module(parsed, unit, &expected)?;
        let actual = only(
            file.items.iter().filter(|item| {
                matches!(item, syn::Item::Mod(declaration) if declaration.ident == expected.ident)
            }),
            owner,
        )?;
        namespace.push(actual.clone().into());
    }
    for expected in [
        syn::parse_quote!(
            pub use audit::{ChangeKind, DisclosureAudit};
        ),
        syn::parse_quote!(
            pub use classified::apply_classified;
        ),
        syn::parse_quote!(
            pub(crate) use classified::apply_classified_with_limits;
        ),
    ] {
        namespace.push(checked_reexport(file, owner, &expected)?.into());
    }
    let decisions = super::identity_structure_source(
        parsed,
        owner,
        &syn::parse_quote! {
            #[derive(Clone, Copy, Debug)]
            pub struct ScrubDecisions {
                pub pass_id: bool, pub pass_geo: bool, pub transmit_ufpd: bool,
                pub transmit_precise_geo: bool, pub transmit_tid: bool,
                pub ccpa: bool, pub lmt: bool, pub coppa: bool,
            }
        },
    )?;
    namespace.push(syn::Item::Struct(decisions.clone()).into());
    Ok(namespace)
}

fn checked_reexport(
    file: &syn::File,
    owner: Owner,
    expected: &syn::ItemUse,
) -> Result<syn::Item, Refusal> {
    let mut wanted = Vec::new();
    let mut selected = None;
    import_leaves(&expected.tree, "", &mut wanted);
    for (name, _) in &wanted {
        let actual = only(
            file.items.iter().filter_map(|item| {
                let syn::Item::Use(import) = item else {
                    return None;
                };
                let mut leaves = Vec::new();
                import_leaves(&import.tree, "", &mut leaves);
                leaves
                    .iter()
                    .any(|(local, _)| local == name)
                    .then_some(import)
            }),
            owner,
        )?;
        same(owner, actual, expected)?;
        if let Some(previous) = &selected {
            same(owner, previous, actual)?;
        } else {
            selected = Some(actual.clone());
        }
    }
    // A selected unconditional declaration/reexport cannot be redirected by
    // an extra alias. Macro-generated duplicate bindings remain a compiler
    // correspondence obligation, not source permission to resolve by text.
    Ok(syn::Item::Use(selected.ok_or_else(|| super::shape(owner))?))
}

fn read_only_preflights(
    parsed: &ParsedSources,
    callers: &[CallerStackSite],
) -> Result<Vec<ReadOnlyPreflight>, Refusal> {
    let unit = CallerUnit::ScrubLimits;
    let owner = Owner::Caller(unit);
    imports(
        parsed,
        owner,
        &[
            (
                "BidRequest",
                "auctioneer_openrtb::types::bid_request::BidRequest",
            ),
            ("AuctionError", "crate::AuctionError"),
        ],
    )?;
    unshadowed_result(parsed.file(owner)?, owner)?;
    let mut profiles = Vec::new();
    let expected: [(&str, syn::ItemFn, syn::Expr); 2] = [
        (
            "request",
            syn::parse_quote! {
                pub(crate) fn request(req: &BidRequest) -> Result<(), AuctionError> {}
            },
            syn::parse_quote!(limits::request(req)),
        ),
        (
            "request_with_limits",
            syn::parse_quote! {
                pub(crate) fn request_with_limits(req: &BidRequest, max_nodes: u64, max_depth: u32)
                    -> Result<(), AuctionError> {}
            },
            syn::parse_quote!(limits::request_with_limits(req, nodes, depth)),
        ),
    ];
    for (name, header, expression) in expected {
        let source = caller_anchor(unit, name);
        let rule = free_rule(source, header.clone());
        let (signature, _) = match_free(parsed.file(owner)?, &rule, &header)?;
        let caller = only(
            callers
                .iter()
                .filter(|caller| caller.expression == tokens(&expression)),
            owner,
        )?;
        profiles.push(ReadOnlyPreflight {
            caller: caller.clone(),
            source,
            signature: signature.into(),
        });
    }
    Ok(profiles)
}

fn unshadowed_result(file: &syn::File, owner: Owner) -> Result<(), Refusal> {
    for declaration in &file.items {
        let shadow = match declaration {
            syn::Item::Use(import) => {
                let mut leaves = Vec::new();
                import_leaves(&import.tree, "", &mut leaves);
                leaves
                    .iter()
                    .any(|(name, _)| name == "Result" || name == "*")
            }
            syn::Item::Type(item) => item.ident == "Result",
            syn::Item::Struct(item) => item.ident == "Result",
            syn::Item::Enum(item) => item.ident == "Result",
            syn::Item::Union(item) => item.ident == "Result",
            syn::Item::Trait(item) => item.ident == "Result",
            syn::Item::TraitAlias(item) => item.ident == "Result",
            syn::Item::Mod(item) => item.ident == "Result",
            syn::Item::Fn(item) => item.sig.ident == "Result",
            syn::Item::Const(item) => item.ident == "Result",
            syn::Item::Static(item) => item.ident == "Result",
            syn::Item::Impl(_) => false,
            syn::Item::Macro(_)
            | syn::Item::ForeignMod(_)
            | syn::Item::ExternCrate(_)
            | syn::Item::Verbatim(_)
            | _ => true,
        };
        if shadow {
            return Err(super::shape(owner));
        }
    }
    Ok(())
}

fn checked_function(
    parsed: &ParsedSources,
    unit: CallerUnit,
    name: &'static str,
    expected: syn::ItemFn,
) -> Result<MutationSource, Refusal> {
    let anchor = caller_anchor(unit, name);
    let mut header = expected;
    let body = header.block.clone();
    header.block.stmts.clear();
    let rule = free_rule(anchor, header.clone());
    let (signature, actual) = match_free(parsed.file(anchor.owner)?, &rule, &header)?;
    same(anchor.owner, &actual, body.as_ref())?;
    Ok(MutationSource {
        source: anchor,
        signature: signature.into(),
        body: actual.into(),
    })
}

fn child_signatures(
    parsed: &ParsedSources,
) -> Result<Vec<(SourceAnchor, Ast<syn::Signature>)>, Refusal> {
    let mut selected = Vec::new();
    for (name, expected) in [
        (
            "user",
            syn::parse_quote! {
                pub(crate) fn user(user: &mut User, mutation: &mut Mutation<'_>) -> Result<(), AuctionError> {}
            },
        ),
        (
            "device",
            syn::parse_quote! {
                #[expect(
                    clippy::too_many_lines,
                    reason = "one exhaustive Device adapter keeps every typed slot and sparse field compile-checked"
                )]
                pub(crate) fn device(device: &mut Device, mutation: &mut Mutation<'_>) -> Result<(), AuctionError> {}
            },
        ),
    ] {
        let anchor = caller_anchor(CallerUnit::ScrubFields, name);
        let rule = free_rule(anchor, expected);
        let super::Declaration::Free(header) = &rule.declaration else {
            return Err(super::shape(anchor.owner));
        };
        let (signature, _) = match_free(parsed.file(anchor.owner)?, &rule, header)?;
        selected.push((anchor, signature.into()));
    }
    // The exact run body already pins this call. Bind its shared request
    // parameter too: an implicit reborrow would leave the call unchanged if
    // the callee became mutable inside the admitted Imp nonexpansion window.
    let anchor = context_anchor(SourceRole::ExchangeRun, "bind_bidder_configuration");
    imports(
        parsed,
        anchor.owner,
        &[
            ("AuctionContext", "crate::context::AuctionContext"),
            ("PerBidderRequest", "crate::split::PerBidderRequest"),
            ("Bidder", "auctioneer_provider::Bidder"),
            (
                "BidderRequestInfo",
                "auctioneer_provider::BidderRequestInfo",
            ),
        ],
    )?;
    unshadowed_result(parsed.file(anchor.owner)?, anchor.owner)?;
    let header: syn::ItemFn = syn::parse_quote! {
        fn bind_bidder_configuration<'a>(
            ctx: &'a AuctionContext<'_>,
            pbr: &PerBidderRequest,
            adapter: &'a dyn Bidder,
            info: &mut BidderRequestInfo<'a>,
        ) -> Result<bool, auctioneer_provider::BidderError> {}
    };
    let rule = free_rule(anchor, header.clone());
    let (signature, _) = match_free(parsed.file(anchor.owner)?, &rule, &header)?;
    selected.push((anchor, signature.into()));
    Ok(selected)
}

fn support_bindings(parsed: &ParsedSources) -> Result<(), Refusal> {
    module(
        parsed,
        CallerUnit::ExchangeRoot,
        &syn::parse_quote!(
            mod privacy_projection;
        ),
    )?;
    module(
        parsed,
        CallerUnit::ExchangeRoot,
        &syn::parse_quote!(
            pub mod scrub;
        ),
    )?;
    imports(
        parsed,
        Owner::Caller(CallerUnit::PrivacyProjection),
        &[
            (
                "BidRequest",
                "auctioneer_openrtb::types::bid_request::BidRequest",
            ),
            ("Regs", "auctioneer_openrtb::types::regs::Regs"),
            ("User", "auctioneer_openrtb::types::user::User"),
            (
                "LegacyProjection",
                "auctioneer_privacy::sources::LegacyProjection",
            ),
        ],
    )?;
    imports(
        parsed,
        Owner::Caller(CallerUnit::ScrubClassified),
        &[
            (
                "BidRequest",
                "auctioneer_openrtb::types::bid_request::BidRequest",
            ),
            ("Disclosure", "super::decision::Disclosure"),
            ("Mutation", "super::value::Mutation"),
            ("TransformScratch", "super::value::TransformScratch"),
            ("fields", "super::fields"),
            ("limits", "super::limits"),
            ("DisclosureAudit", "super::DisclosureAudit"),
            ("ScrubDecisions", "super::ScrubDecisions"),
            ("IpKeepBits", "auctioneer_config_data::types::IpKeepBits"),
            ("AuctionError", "crate::AuctionError"),
        ],
    )?;
    field_bindings(parsed)?;
    imports(
        parsed,
        Owner::Context(SourceRole::ExchangeRun),
        &[
            (
                "apply_legacy_projection",
                "crate::privacy_projection::apply_legacy_projection",
            ),
            ("apply_classified", "crate::scrub::apply_classified"),
            (
                "apply_classified_with_limits",
                "crate::scrub::apply_classified_with_limits",
            ),
        ],
    )
}

fn field_bindings(parsed: &ParsedSources) -> Result<(), Refusal> {
    imports(
        parsed,
        Owner::Caller(CallerUnit::ScrubFields),
        &[
            (
                "BidRequest",
                "auctioneer_openrtb::types::bid_request::BidRequest",
            ),
            ("Imp", "auctioneer_openrtb::types::bid_request::Imp"),
            ("ImpExt", "auctioneer_openrtb::ext::imp::ImpExt"),
            ("Source", "auctioneer_openrtb::types::source::Source"),
            ("User", "auctioneer_openrtb::types::user::User"),
            ("Device", "auctioneer_openrtb::types::device::Device"),
            ("Map", "serde_json::Map"),
            ("Value", "serde_json::Value"),
            ("ChangeKind", "super::ChangeKind"),
            ("DisclosureAudit", "super::DisclosureAudit"),
            ("Mutation", "super::value::Mutation"),
            ("AuctionError", "crate::AuctionError"),
        ],
    )
}

fn site(source: &MutationSource, expression: &syn::Expr) -> Result<CallerStackSite, Refusal> {
    CallerStackExpressions::new(source.source, &source.body)
        .site(expression)
        .map_err(|_error| super::shape(source.source.owner))
}

pub(super) fn project(
    ast: &CallerAst,
    contract: &CallerContract,
    admission: &CallerAdmissionSource,
) -> Result<CallerImpPreservation, Refusal> {
    module_handoff_sources(&ast.sources)?;
    let namespace = scrub_namespace(&ast.sources)?;
    support_bindings(&ast.sources)?;
    let sources = mutation_sources(&ast.sources)?;
    let child_signatures = child_signatures(&ast.sources)?;
    let (removals, preflight_boundaries) = mutation_sites(&sources)?;
    let read_only_preflights = read_only_preflights(&ast.sources, &preflight_boundaries)?;
    let (requested_identity, before_scrub, handoffs) = caller_handoffs(ast)?;
    let covered_scrub_calls = bind_scrub_calls(ast, admission, &handoffs)?;
    Ok(CallerImpPreservation {
        scrub_source: admission.imp_mutation_source,
        scrub_body: admission.imp_mutation_body.clone(),
        scrub_calls: admission.imp_mutation_calls.clone(),
        covered_scrub_calls,
        requested_key: admission.key.clone(),
        impressions_upper: contract.original_impressions_upper.clone(),
        imp_nodes_upper: contract.scoped_nodes_upper.clone(),
        requested_identity,
        before_scrub,
        handoffs,
        sources,
        child_signatures,
        removals,
        identities: ast.sources.support_identities.clone(),
        preflight_boundaries,
        read_only_preflights,
        namespace,
    })
}

fn bind_scrub_calls(
    ast: &CallerAst,
    admission: &CallerAdmissionSource,
    handoffs: &[CallerStackSite],
) -> Result<Vec<OriginalCall>, Refusal> {
    let source = context_anchor(SourceRole::ExchangeRun, "scrub_bidder_requests");
    let original = schema_storage_body(ast, source).map_err(|_error| super::shape(source.owner))?;
    if admission.imp_mutation_source != source
        || admission.imp_mutation_body != Ast::from(original.clone())
    {
        return Err(super::shape(source.owner));
    }
    let identity = format!("{:?}::{}", source.owner, source.item);
    let expected = [
        (
            "apply_classified_with_limits",
            vec![
                "& mut pbr . request",
                "disclosure",
                "keep_bits",
                "audit",
                "scope_limits . max_nodes",
                "MAX_CONSTRUCTION_DEPTH",
            ],
        ),
        (
            "apply_classified",
            vec!["& mut pbr . request", "disclosure", "keep_bits", "audit"],
        ),
    ];
    let mut covered = Vec::new();
    for (name, arguments) in expected {
        let mut selected = admission
            .imp_mutation_calls
            .iter()
            .enumerate()
            .filter(|(_, call)| call.callee == name);
        let (ordinal, call) = selected.next().ok_or_else(|| super::shape(source.owner))?;
        if selected.next().is_some()
            || call.function != identity
            || call.ordinal != ordinal
            || call.receiver.is_some()
            || call
                .arguments
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>()
                != arguments
            || !handoffs
                .iter()
                .any(|site| site.source == source && site.expression == call.expression)
        {
            return Err(super::shape(source.owner));
        }
        covered.push(call.clone());
    }
    // Retain lexical order from the existing call owner; do not erase the raw
    // unresolved rows or turn an empty census into a preservation receipt.
    covered.sort_by_key(|call| call.ordinal);
    if covered != admission.unexpanded_imp_mutations {
        return Err(super::shape(source.owner));
    }
    Ok(covered)
}

fn mutation_sites(
    sources: &[MutationSource],
) -> Result<(Vec<RemovalSite>, Vec<CallerStackSite>), Refusal> {
    let source = |unit, name| {
        sources
            .iter()
            .find(|source| source.source == caller_anchor(unit, name))
            .ok_or_else(|| super::shape(Owner::Caller(unit)))
    };
    let removals = vec![
        RemovalSite {
            source: site(
                source(CallerUnit::ScrubFields, "tid_option")?,
                &syn::parse_quote!(slot.take()),
            )?,
            rule: ImpRemoval::OptionalStringTake,
        },
        RemovalSite {
            source: site(
                source(CallerUnit::ScrubFields, "tid_map")?,
                &syn::parse_quote!(other.remove("tid")),
            )?,
            rule: ImpRemoval::MapTidRemove,
        },
        RemovalSite {
            source: site(
                source(CallerUnit::ScrubFields, "Imp::clear_canonical_tid")?,
                &syn::parse_quote!(other.remove("ext")),
            )?,
            rule: ImpRemoval::MalformedShadowExtRemove,
        },
    ];
    let classified_scope = source(CallerUnit::ScrubClassified, "scope")?;
    // Each exact call is paired below with its non-generic shared signature.
    // This is no preflight body/cost or full-root monotonicity claim.
    let preflight_boundaries = vec![
        site(
            classified_scope,
            &syn::parse_quote!(limits::request_with_limits(req, nodes, depth)),
        )?,
        site(classified_scope, &syn::parse_quote!(limits::request(req)))?,
    ];
    Ok((removals, preflight_boundaries))
}

type CallerHandoffs = (CallerStackSite, CallerStackSite, Vec<CallerStackSite>);

fn caller_handoffs(ast: &CallerAst) -> Result<CallerHandoffs, Refusal> {
    let scope = context_anchor(SourceRole::ExchangeRun, "scrub_bidder_requests");
    let scope_body = schema_storage_body(ast, scope).map_err(|_error| super::shape(scope.owner))?;
    same(scope.owner, scope_body, &scope_gate())?;
    let expressions = CallerStackExpressions::new(scope, scope_body);
    let selected = |expression: &syn::Expr| {
        expressions
            .site(expression)
            .map_err(|_error| super::shape(scope.owner))
    };
    let requested_identity = selected(&syn::parse_quote!(decisions.get(&pbr.bidder)))?;
    let before_scrub = selected(&syn::parse_quote!(scope_limits.ensure(&pbr.request)))?;
    let mut handoffs = vec![
        selected(&syn::parse_quote!(apply_classified_with_limits(
            &mut pbr.request,
            disclosure,
            keep_bits,
            audit,
            scope_limits.max_nodes,
            MAX_CONSTRUCTION_DEPTH,
        )))?,
        selected(&syn::parse_quote!(apply_classified(
            &mut pbr.request,
            disclosure,
            keep_bits,
            audit
        )))?,
    ];
    let run = context_anchor(SourceRole::ExchangeRun, "run_make_requests");
    let run_body = schema_storage_body(ast, run).map_err(|_error| super::shape(run.owner))?;
    let legacy: syn::Expr = syn::parse_quote!(apply_legacy_projection(
        &mut pbr.request,
        projection,
        info.openrtb.gpp_supported
    ));
    handoffs.push(
        CallerStackExpressions::new(run, run_body)
            .site(&legacy)
            .map_err(|_error| super::shape(run.owner))?,
    );
    Ok((requested_identity, before_scrub, handoffs))
}

fn mutation_sources(parsed: &ParsedSources) -> Result<Vec<MutationSource>, Refusal> {
    let mut result = legacy_sources(parsed)?;
    result.extend(entry_sources(parsed)?);
    result.extend(classified_sources(parsed)?);
    result.extend(tid_scalar_sources(parsed)?);
    result.extend(tid_imp_sources(parsed)?);
    Ok(result)
}

fn legacy_sources(parsed: &ParsedSources) -> Result<Vec<MutationSource>, Refusal> {
    Ok(vec![checked_function(
        parsed,
        CallerUnit::PrivacyProjection,
        "apply_legacy_projection",
        syn::parse_quote! {
            pub(crate) fn apply_legacy_projection(
                request: &mut BidRequest,
                projection: LegacyProjection<'_>,
                gpp_supported: bool,
            ) {
                if projection.clear_legacy_usp
                    && let Some(regs) = request.regs.as_mut()
                {
                    regs.us_privacy = None;
                }
                if gpp_supported {
                    return;
                }

                if let Some(gdpr) = projection.gdpr {
                    let regs = request.regs.get_or_insert_with(Regs::default);
                    if regs.gdpr.is_none() {
                        regs.gdpr = Some(gdpr);
                    }
                }
                if let Some(consent) = projection.consent {
                    let user = request.user.get_or_insert_with(User::default);
                    if user.consent.as_deref().is_none_or(str::is_empty) {
                        user.consent = Some(consent.to_owned());
                    }
                }
                if let Some(usp) = projection.usp {
                    let regs = request.regs.get_or_insert_with(Regs::default);
                    if regs.us_privacy.as_deref().is_none_or(str::is_empty) {
                        // Usp guarantees four ASCII bytes, so no fallible UTF-8 conversion is needed.
                        regs.us_privacy = Some(usp.as_bytes().iter().copied().map(char::from).collect());
                    }
                }
            }
        },
    )?])
}

fn entry_sources(parsed: &ParsedSources) -> Result<Vec<MutationSource>, Refusal> {
    Ok(vec![
        checked_function(
            parsed,
            CallerUnit::ScrubClassified,
            "apply_classified",
            syn::parse_quote! {
                pub fn apply_classified(
                    req: &mut BidRequest,
                    decisions: ScrubDecisions,
                    keep_bits: IpKeepBits,
                    audit: &mut DisclosureAudit,
                ) -> Result<(), AuctionError> {
                    scope(req, decisions, keep_bits, audit, None)
                }
            },
        )?,
        checked_function(
            parsed,
            CallerUnit::ScrubClassified,
            "apply_classified_with_limits",
            syn::parse_quote! {
                pub(crate) fn apply_classified_with_limits(
                    req: &mut BidRequest,
                    decisions: ScrubDecisions,
                    keep_bits: IpKeepBits,
                    audit: &mut DisclosureAudit,
                    max_nodes: u64,
                    max_depth: u32,
                ) -> Result<(), AuctionError> {
                    scope(
                        req,
                        decisions,
                        keep_bits,
                        audit,
                        Some((max_nodes, max_depth)),
                    )
                }
            },
        )?,
    ])
}

fn classified_sources(parsed: &ParsedSources) -> Result<Vec<MutationSource>, Refusal> {
    Ok(vec![
        checked_function(
            parsed,
            CallerUnit::ScrubClassified,
            "scope",
            syn::parse_quote! {
                fn scope(
                    req: &mut BidRequest,
                    decisions: ScrubDecisions,
                    keep_bits: IpKeepBits,
                    audit: &mut DisclosureAudit,
                    allowance: Option<(u64, u32)>,
                ) -> Result<(), AuctionError> {
                    audit.start_scope();
                    let admitted = match allowance {
                        Some((nodes, depth)) => limits::request_with_limits(req, nodes, depth),
                        None => limits::request(req),
                    };
                    let result = admitted.and_then(|()| mutate(req, decisions, keep_bits, audit));
                    if result.is_err() {
                        audit.fail_scope();
                    }
                    result
                }
            },
        )?,
        checked_function(
            parsed,
            CallerUnit::ScrubClassified,
            "mutate",
            syn::parse_quote! {
                fn mutate(
                    req: &mut BidRequest,
                    decisions: ScrubDecisions,
                    keep_bits: IpKeepBits,
                    audit: &mut DisclosureAudit,
                ) -> Result<(), AuctionError> {
                    let disclosure = Disclosure::resolve(decisions, keep_bits);
                    if disclosure.unrestricted() {
                        return Ok(());
                    }
                    let mut mutation = Mutation {
                        disclosure,
                        transforms: TransformScratch::default(),
                        audit,
                    };
                    if disclosure.protected() {
                        if let Some(user) = req.user.as_mut() {
                            fields::user(user, &mut mutation)?;
                        }
                        if let Some(device) = req.device.as_mut() {
                            fields::device(device, &mut mutation)?;
                        }
                    }
                    if disclosure.deny_tid {
                        fields::tid(req, mutation.audit);
                    }
                    Ok(())
                }
            },
        )?,
    ])
}

fn tid_scalar_sources(parsed: &ParsedSources) -> Result<Vec<MutationSource>, Refusal> {
    Ok(vec![
        checked_function(
            parsed,
            CallerUnit::ScrubFields,
            "tid_option",
            syn::parse_quote! {
                fn tid_option(slot: &mut Option<String>, audit: &mut DisclosureAudit) {
                    if slot.take().is_some() {
                        audit.record(ChangeKind::Tid);
                    }
                }
            },
        )?,
        checked_function(
            parsed,
            CallerUnit::ScrubFields,
            "tid_map",
            syn::parse_quote! {
                fn tid_map(other: &mut Map<String, Value>, audit: &mut DisclosureAudit) {
                    if other.remove("tid").is_some() {
                        audit.record(ChangeKind::Tid);
                    }
                }
            },
        )?,
    ])
}

fn tid_imp_sources(parsed: &ParsedSources) -> Result<Vec<MutationSource>, Refusal> {
    let owner = Owner::Caller(CallerUnit::ScrubFields);
    let expected: syn::ItemTrait = syn::parse_quote! {
        pub(crate) trait CanonicalTid {
            fn canonical_tid(&self) -> Option<&str>;
            fn clear_canonical_tid(&mut self, audit: &mut DisclosureAudit);
        }
    };
    let actual = only(
        parsed.file(owner)?.items.iter().filter_map(|item| {
            if let syn::Item::Trait(declaration) = item
                && declaration.ident == expected.ident
            {
                Some(declaration)
            } else {
                None
            }
        }),
        owner,
    )?;
    let mut identity = actual.clone();
    identity.attrs.retain(|attribute| !literal_doc(attribute));
    for member in &mut identity.items {
        if let syn::TraitItem::Fn(method) = member {
            method.attrs.retain(|attribute| !literal_doc(attribute));
        }
    }
    same(owner, &identity, &expected)?;
    Ok(vec![
        checked_function(
            parsed,
            CallerUnit::ScrubFields,
            "tid",
            syn::parse_quote! {
                pub(crate) fn tid(req: &mut BidRequest, audit: &mut DisclosureAudit) {
                    if let Some(source) = req.source.as_mut() {
                        source.clear_canonical_tid(audit);
                    }
                    for imp in &mut req.imp {
                        imp.clear_canonical_tid(audit);
                    }
                }
            },
        )?,
        checked_tid_impl(parsed, "Source::clear_canonical_tid", source_tid_impl())?,
        checked_tid_impl(parsed, "Imp::clear_canonical_tid", imp_tid_impl())?,
    ])
}

fn source_tid_impl() -> syn::ItemImpl {
    syn::parse_quote! {
        impl CanonicalTid for Source {
            fn canonical_tid(&self) -> Option<&str> {
                self.tid.as_deref()
            }

            #[expect(
                clippy::unneeded_field_pattern,
                reason = "exhaustive Source pattern enforces exact TID ownership when the model grows"
            )]
            fn clear_canonical_tid(&mut self, audit: &mut DisclosureAudit) {
                let Source {
                    fd: _,
                    tid,
                    pchain: _,
                    ext: _,
                    other,
                } = self;
                tid_option(tid, audit);
                tid_map(other, audit);
            }
        }
    }
}

fn imp_tid_impl() -> syn::ItemImpl {
    syn::parse_quote! {
        impl CanonicalTid for Imp {
            fn canonical_tid(&self) -> Option<&str> {
                let extension = self.ext.as_ref()?;
                extension.tid.as_deref()
            }

            #[expect(
                clippy::unneeded_field_pattern,
                reason = "exhaustive Imp and ImpExt patterns enforce exact TID ownership when models grow"
            )]
            fn clear_canonical_tid(&mut self, audit: &mut DisclosureAudit) {
                let Imp {
                    id: _,
                    banner: _,
                    video: _,
                    native: _,
                    audio: _,
                    bidfloor: _,
                    bidfloorcur: _,
                    secure: _,
                    ext,
                    other,
                } = self;
                if let Some(ImpExt {
                    tid,
                    prebid: _,
                    bidder: _,
                    other: ext_other,
                }) = ext.as_mut()
                {
                    tid_option(tid, audit);
                    tid_map(ext_other, audit);
                }
                match other.get_mut("ext") {
                    Some(Value::Object(shadow_ext)) => tid_map(shadow_ext, audit),
                    Some(_) => {
                        other.remove("ext");
                        audit.record(ChangeKind::Malformed);
                    }
                    None => {}
                }
            }
        }
    }
}

fn checked_tid_impl(
    parsed: &ParsedSources,
    name: &'static str,
    expected: syn::ItemImpl,
) -> Result<MutationSource, Refusal> {
    let anchor = caller_anchor(CallerUnit::ScrubFields, name);
    let actual = only(
        parsed.file(anchor.owner)?.items.iter().filter_map(|item| {
            if let syn::Item::Impl(implementation) = item
                && tokens(&implementation.self_ty) == tokens(&expected.self_ty)
                && same_impl_kind(implementation, &expected)
            {
                Some(implementation)
            } else {
                None
            }
        }),
        anchor.owner,
    )?;
    // Match the whole typed impl, including the read getter and all members,
    // before exposing its clear body as an Imp-preservation mutation owner.
    same(
        anchor.owner,
        &without_docs(syn::Item::Impl(actual.clone())),
        &without_docs(syn::Item::Impl(expected)),
    )?;
    let method = only(
        actual.items.iter().filter_map(|member| {
            if let syn::ImplItem::Fn(method) = member
                && method.sig.ident == "clear_canonical_tid"
            {
                Some(method)
            } else {
                None
            }
        }),
        anchor.owner,
    )?;
    Ok(MutationSource {
        source: anchor,
        signature: method.sig.clone().into(),
        body: method.block.clone().into(),
    })
}

// New hook support must be source-bound before extending the old scrub receipt.
#[rustfmt::skip]
fn participation_receivers_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    pub(crate) fn retain_receivers(&mut self, permitted: &[BidderName]) {
        self.per_bidder_imps
            .retain(|name, _indices| permitted.binary_search(name).is_ok());
    }
    }
}

#[rustfmt::skip]
fn participation_entries_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    pub(crate) fn retain_entries(&mut self, keep: &[bool]) -> Result<(), AuctionError> {
        let count = self
            .per_bidder_imps
            .values()
            .try_fold(0_usize, |total, indices| {
                total
                    .checked_add(indices.len())
                    .ok_or(auctioneer_runtime::ResourceError::CapacityOverflow)
            })?;
        if count != keep.len() {
            return Err(AuctionError::Internal(
                "invalid module membership mask".into(),
            ));
        }
        let mut entries = keep.iter();
        self.per_bidder_imps.retain(|_name, indices| {
            indices.retain(|_original_index| entries.next().copied().unwrap_or(false));
            !indices.is_empty()
        });
        Ok(())
    }
    }
}

#[rustfmt::skip]
fn original_scope_recipe() -> syn::ItemImpl {
    syn::parse_quote! {
impl OriginalModuleScope {
    pub(super) fn capture(participation: &BidderParticipation) -> Result<Self, AuctionError> {
        let count = participation
            .bidder_imps()
            .values()
            .try_fold(0_usize, |sum, indices| {
                sum.checked_add(indices.len())
                    .ok_or(ResourceError::CapacityOverflow)
            })?;
        ensure_slots::<BidderName>(participation.bidder_imps().len())?;
        ensure_slots::<(usize, usize)>(count)?;
        let mut receivers = Vec::with_capacity(participation.bidder_imps().len());
        let mut entries = Vec::with_capacity(count);
        for (receiver_index, (name, impressions)) in participation.bidder_imps().iter().enumerate()
        {
            receivers.push(name.clone());
            entries.extend(impressions.iter().map(|index| (receiver_index, *index)));
        }
        Ok(Self { receivers, entries })
    }

    pub(super) fn requested<'a>(
        &'a self,
        aliases: &'a AliasMap,
    ) -> Result<Vec<RequestedEntryFacts<'a>>, AuctionError> {
        ensure_slots::<RequestedEntryFacts<'_>>(self.entries.len())?;
        self.entries
            .iter()
            .enumerate()
            .map(|(original_index, (receiver_index, impression_index))| {
                let name = self
                    .receivers
                    .get(*receiver_index)
                    .ok_or_else(invalid_scope)?;
                Ok(RequestedEntryFacts {
                    original_index,
                    receiver: receiver_facts(*receiver_index, name, aliases),
                    impression_index: *impression_index,
                })
            })
            .collect()
    }

    pub(super) fn receiver<'a>(
        &'a self,
        name: &BidderName,
        aliases: &'a AliasMap,
    ) -> Result<ReceiverFacts<'a>, AuctionError> {
        let (index, original) = self
            .receivers
            .iter()
            .enumerate()
            .find(|(_, candidate)| *candidate == name)
            .ok_or_else(invalid_scope)?;
        Ok(receiver_facts(index, original, aliases))
    }
}
    }
}

#[rustfmt::skip]
fn receiver_facts_recipe() -> syn::ItemFn {
    syn::parse_quote! {
fn receiver_facts<'a>(
    index: usize,
    name: &'a BidderName,
    aliases: &'a AliasMap,
) -> ReceiverFacts<'a> {
    ReceiverFacts {
        original_index: index,
        requested: name.as_str(),
        canonical: aliases.bases.get(name).unwrap_or(name).as_str(),
    }
}
    }
}

#[rustfmt::skip]
fn receiver_selector_recipe() -> syn::ItemFn {
    syn::parse_quote! {
pub(super) fn receiver_stage<'call, 'run, 'budget>(
    general: Option<&'call mut GeneralExecution<'run, 'budget>>,
    original: Option<&'call OriginalModuleScope>,
    plan: &'call AuctionPlan,
    source: &'call BidRequest,
    bidder: &BidderName,
    decisions: &BTreeMap<BidderName, BidderDecision>,
    keep_bits: IpKeepBits,
) -> Result<Option<ReceiverStage<'call, 'run, 'budget>>, AuctionError> {
    match (general, original) {
        (Some(driver), Some(scope))
            if plan.general_plan().is_some_and(|checked| {
                !checked.for_stage(GeneralStage::BidderRequest).is_empty()
            }) =>
        {
            let decision = decisions.get(bidder).ok_or_else(|| {
                AuctionError::Internal("missing survivor privacy decision".into())
            })?;
            Ok(Some(ReceiverStage {
                driver,
                original: scope,
                aliases: &plan.aliases.map,
                source,
                disclosure: Disclosure::resolve(receiver_scrub_decisions(decision), keep_bits),
            }))
        }
        _ => Ok(None),
    }
}
    }
}

#[rustfmt::skip]
fn receiver_apply_recipe() -> syn::ItemImpl {
    syn::parse_quote! {
impl ReceiverStage<'_, '_, '_> {
    pub(super) fn apply(
        &mut self,
        name: &BidderName,
        request: &mut BidRequest,
    ) -> Result<ReceiverOutcome, GeneralExecutionError> {
        let receiver = self
            .original
            .receiver(name, self.aliases)
            .map_err(|_error| GeneralExecutionError::InvalidInput)?;
        ensure_slots::<usize>(request.imp.len())
            .map_err(|_error| GeneralExecutionError::CapacityUnavailable)?;
        let indices = request
            .imp
            .iter()
            .map(|imp| {
                self.source
                    .imp
                    .iter()
                    .position(|original| original.id == imp.id)
                    .ok_or(GeneralExecutionError::InvalidInput)
            })
            .collect::<Result<Vec<_>, _>>()?;
        self.driver
            .receiver(request, &receiver, &indices, self.disclosure)
    }
}
    }
}

#[rustfmt::skip]
fn driver_construction_recipe() -> syn::ItemFn {
    syn::parse_quote! {
pub(super) fn general_driver<'run, 'budget>(
    ctx: &'run AuctionContext<'budget>,
    plan: &'run AuctionPlan,
    deadline: AuctionDeadline,
) -> Result<Option<GeneralExecution<'run, 'budget>>, AuctionError>
where
    'budget: 'run,
{
    let Some(input) = ctx.modules else {
        return if plan.general_plan().is_some() {
            Err(unavailable())
        } else {
            Ok(None)
        };
    };
    input
        .resources()
        .admit_execution(input.selection())
        .map_err(|_error| unavailable())?;
    if !plans_match(plan.general_plan(), input.selection().general) {
        return Err(unavailable());
    }
    let Some(general) = plan.general_plan() else {
        return Ok(None);
    };
    let receipt = ctx.projection_reservation.ok_or_else(unavailable)?;
    receipt.ensure_capacity(
        ChargeKind::Projection,
        input.resources().catalog_costs().context_per_auction_bytes,
    )?;
    let limits = ctx.construction_limits.ok_or_else(unavailable)?;
    let driver = GeneralExecution::new(GeneralExecutionInput {
        plan: general,
        resources: input.resources(),
        settings: input.selection().settings.general,
        clock: ctx.clock,
        deadline,
        request_timing: input.request_timing(),
        keep_bits: ctx.account.config.ip_keep_bits(),
        limits,
        receiver_limits: limits.with_supplement(
            ctx.host.resource_limits.max_parsed_nodes,
            ctx.host.resource_limits.max_outbound_raw_bytes,
        )?,
        projection_receipt: receipt,
    })
    .map_err(general_error)?;
    Ok(Some(driver))
}
    }
}

#[rustfmt::skip]
fn transaction_declarations_recipe() -> syn::File {
    syn::parse_quote! {
use crate::context::RequestConstructionLimits;
use auctioneer_openrtb::types::bid_request::BidRequest;
use auctioneer_provider::general::{
    AttributeMedia, AuctionDecision, BidderActions, BidderFacts, BlockingAddition, GeneralError,
    GeneralMembership, GeneralModule, GeneralSelection, ProcessedActions, ProcessedFacts,
    ReceiverDecision,
};
use auctioneer_runtime::json_preflight::{MAX_CONSTRUCTION_DEPTH, preflight};
use auctioneer_runtime::serialized_json_bytes;
use serde::Serialize;
use serde_json::{Map, Value};

pub(super) struct ImpressionSlot {
    pub original_index: usize,
    pub request_index: usize,
}

struct RequestTransaction<'scope, 'mask, 'scratch> {
    prospective: BidRequest,
    scope: &'scope [ImpressionSlot],
    membership: Option<GeneralMembership<'mask, 'scratch>>,
    limits: RequestConstructionLimits,
    used_nodes: u64,
    used_bytes: u64,
    may_add_blocking: bool,
    refusal: Option<GeneralError>,
}

pub(super) struct Commit<'mask, D> {
    pub request: BidRequest,
    pub membership: Option<GeneralSelection<'mask>>,
    pub decision: D,
}

/// A discarded invocation exposes neither a request nor a usable selection.
pub(super) struct RequestOutcome<'mask, D>(pub Result<Commit<'mask, D>, GeneralError>);

impl<'mask, D> From<Result<Commit<'mask, D>, GeneralError>> for RequestOutcome<'mask, D> {
    fn from(result: Result<Commit<'mask, D>, GeneralError>) -> Self {
        Self(result)
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "membership and its independently funded workspace are separate borrows"
)]
pub(super) fn processed_request<'mask>(
    module: &dyn GeneralModule,
    facts: &ProcessedFacts<'_>,
    prospective: BidRequest,
    scope: &[ImpressionSlot],
    membership: &'mask mut [bool],
    scratch: &mut [bool],
    limits: RequestConstructionLimits,
    may_add_blocking: bool,
) -> Result<RequestOutcome<'mask, AuctionDecision>, GeneralError> {
    let mut transaction = RequestTransaction::begin(
        prospective,
        scope,
        Some((membership, scratch)),
        limits,
        may_add_blocking,
    )?;
    let callback = module.processed_auction_request(facts, &mut transaction);
    Ok(transaction.finish(callback).into())
}

pub(super) fn receiver_request(
    module: &dyn GeneralModule,
    facts: &BidderFacts<'_>,
    prospective: BidRequest,
    scope: &[ImpressionSlot],
    limits: RequestConstructionLimits,
    may_add_blocking: bool,
) -> Result<RequestOutcome<'static, ReceiverDecision>, GeneralError> {
    let mut transaction =
        RequestTransaction::begin(prospective, scope, None, limits, may_add_blocking)?;
    let callback = module.bidder_request(facts, &mut transaction);
    Ok(transaction.finish(callback).into())
}
    }
}

#[rustfmt::skip]
fn transaction_begin_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn begin(
        prospective: BidRequest,
        scope: &'scope [ImpressionSlot],
        membership: Option<(&'mask mut [bool], &'scratch mut [bool])>,
        limits: RequestConstructionLimits,
        may_add_blocking: bool,
    ) -> Result<Self, GeneralError> {
        let (used_nodes, used_bytes) = measure_usage(&prospective, limits.max_nodes)
            .map_err(|_error| GeneralError::CapacityUnavailable)?;
        if used_bytes > limits.max_serialized_bytes {
            return Err(GeneralError::CapacityUnavailable);
        }
        if scope.iter().enumerate().any(|(index, slot)| {
            slot.request_index >= prospective.imp.len()
                || scope.iter().take(index).any(|earlier| {
                    earlier.original_index == slot.original_index
                        || earlier.request_index == slot.request_index
                })
        }) {
            return Err(GeneralError::InvalidAction);
        }
        Ok(Self {
            prospective,
            scope,
            membership: membership
                .map(|(entries, scratch)| GeneralMembership::new(entries, scratch))
                .transpose()
                .map_err(|_error| GeneralError::CapacityUnavailable)?,
            limits,
            used_nodes,
            used_bytes,
            may_add_blocking,
            refusal: None,
        })
    }
    }
}

#[rustfmt::skip]
fn transaction_stage_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn stage(&mut self, change: BlockingAddition<'_>) -> Result<(), GeneralError> {
        if let Some(error) = self.refusal {
            return Err(error);
        }
        let result = if self.may_add_blocking {
            changed_usage(&self.prospective, self.scope, change, self.limits.max_nodes).and_then(
                |old| {
                    self.apply(change)?;
                    let new = changed_usage(
                        &self.prospective,
                        self.scope,
                        change,
                        self.limits.max_nodes,
                    )?;
                    self.account(old, new)
                },
            )
        } else {
            Err(GeneralError::InvalidAction)
        };
        if let Err(error) = result {
            self.refusal = Some(error);
        }
        result
    }
    }
}

#[rustfmt::skip]
fn transaction_account_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn account(&mut self, old: (u64, u64), new: (u64, u64)) -> Result<(), GeneralError> {
        let nodes = self
            .used_nodes
            .checked_sub(old.0)
            .and_then(|nodes| nodes.checked_add(new.0))
            .ok_or(GeneralError::InvalidAction)?;
        let bytes = self
            .used_bytes
            .checked_sub(old.1)
            .and_then(|bytes| bytes.checked_add(new.1))
            .ok_or(GeneralError::InvalidAction)?;
        if nodes > self.limits.max_nodes || bytes > self.limits.max_serialized_bytes {
            return Err(GeneralError::InvalidAction);
        }
        self.used_nodes = nodes;
        self.used_bytes = bytes;
        Ok(())
    }
    }
}

#[rustfmt::skip]
fn transaction_apply_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn apply(&mut self, change: BlockingAddition<'_>) -> Result<(), GeneralError> {
        match change {
            BlockingAddition::AdvertiserDomains(values) => {
                self.check_strings(values)?;
                union_strings(&mut self.prospective.other, "badv", values)
            }
            BlockingAddition::AppBundles(values) => {
                self.check_strings(values)?;
                union_strings(&mut self.prospective.other, "bapp", values)
            }
            BlockingAddition::Categories { taxonomy, values } => {
                self.check_strings(values)?;
                union_categories(&mut self.prospective.other, taxonomy, values)
            }
            BlockingAddition::BannerTypes {
                impression_index,
                values,
            } => {
                self.check_input(values)?;
                union_codes(
                    self.media(impression_index, AttributeMedia::Banner)?,
                    "btype",
                    values,
                    CodeSet::Banner,
                )
            }
            BlockingAddition::MediaAttributes {
                impression_index,
                media,
                values,
            } => {
                self.check_input(values)?;
                union_codes(
                    self.media(impression_index, media)?,
                    "battr",
                    values,
                    CodeSet::Attribute,
                )
            }
        }
    }
    }
}

#[rustfmt::skip]
fn transaction_input_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn check_input<T: Serialize>(&self, values: &[T]) -> Result<(), GeneralError> {
        let count = u64::try_from(values.len()).map_err(|_error| GeneralError::InvalidAction)?;
        if count > self.limits.max_nodes {
            return Err(GeneralError::InvalidAction);
        }
        // Bound copied proposals before allocating. These logical limits do not
        // replace the caller's independently funded staging/growth envelope.
        let bytes = serialized_json_bytes(values).map_err(|_error| GeneralError::InvalidAction)?;
        if bytes > self.limits.max_serialized_bytes {
            return Err(GeneralError::InvalidAction);
        }
        Ok(())
    }
    }
}

#[rustfmt::skip]
fn transaction_strings_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn check_strings(&self, values: &[&str]) -> Result<(), GeneralError> {
        if u64::try_from(values.len()).map_err(|_error| GeneralError::InvalidAction)?
            > self.limits.max_nodes
        {
            return Err(GeneralError::InvalidAction);
        }
        let mut bytes = 0_u64;
        for value in values {
            bytes = bytes
                .checked_add(
                    u64::try_from(value.len()).map_err(|_error| GeneralError::InvalidAction)?,
                )
                .filter(|candidate| *candidate <= self.limits.max_serialized_bytes)
                .ok_or(GeneralError::InvalidAction)?;
        }
        self.check_input(values)
    }
    }
}

#[rustfmt::skip]
fn transaction_media_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn media(
        &mut self,
        original_index: usize,
        media: AttributeMedia,
    ) -> Result<&mut Map<String, Value>, GeneralError> {
        let index = self
            .scope
            .iter()
            .find(|slot| slot.original_index == original_index)
            .ok_or(GeneralError::InvalidAction)?
            .request_index;
        let impression = self
            .prospective
            .imp
            .get_mut(index)
            .ok_or(GeneralError::InvalidAction)?;
        match media {
            AttributeMedia::Banner => impression.banner.as_mut().map(|value| &mut value.other),
            AttributeMedia::Video => impression.video.as_mut().map(|value| &mut value.other),
            AttributeMedia::Audio => impression.audio.as_mut().map(|value| &mut value.other),
        }
        .ok_or(GeneralError::InvalidAction)
    }
    }
}

#[rustfmt::skip]
fn transaction_select_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn select(&mut self, indices: &[usize], exclude: bool) -> Result<(), GeneralError> {
        if let Some(error) = self.refusal {
            return Err(error);
        }
        let result = self
            .membership
            .as_mut()
            .ok_or(GeneralError::InvalidAction)
            .and_then(|membership| {
                let result = if exclude {
                    membership.exclude(indices)
                } else {
                    membership.restrict_to(indices)
                };
                result.map_err(|_error| GeneralError::InvalidAction)
            });
        if let Err(error) = result {
            self.refusal = Some(error);
        }
        result
    }
    }
}

#[rustfmt::skip]
fn transaction_finish_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn finish<D>(
        self,
        callback: Result<D, GeneralError>,
    ) -> Result<Commit<'mask, D>, GeneralError> {
        if let Some(error) = self.refusal {
            return Err(error);
        }
        let decision = callback?;
        self.limits
            .ensure(&self.prospective)
            .map_err(|_error| GeneralError::InvalidAction)?;
        let membership = self
            .membership
            .map(GeneralMembership::finish)
            .transpose()
            .map_err(|_error| GeneralError::InvalidAction)?;
        Ok(Commit {
            request: self.prospective,
            membership,
            decision,
        })
    }
    }
}

#[rustfmt::skip]
fn blocking_usage_recipe() -> syn::File {
    syn::parse_quote! {
fn measure_usage<T: Serialize>(value: &T, max_nodes: u64) -> Result<(u64, u64), GeneralError> {
    let stats = preflight(value, max_nodes, MAX_CONSTRUCTION_DEPTH)
        .map_err(|_error| GeneralError::InvalidAction)?;
    let bytes = serialized_json_bytes(value).map_err(|_error| GeneralError::InvalidAction)?;
    Ok((stats.nodes, bytes))
}

fn root_usage(
    fields: &Map<String, Value>,
    keys: &[&str],
    max_nodes: u64,
) -> Result<(u64, u64), GeneralError> {
    let mut nodes = 0_u64;
    let mut bytes = 0_u64;
    for key in keys {
        if let Some(value) = fields.get(*key) {
            let (value_nodes, value_bytes) = measure_usage(value, max_nodes)?;
            nodes = nodes
                .checked_add(1)
                .and_then(|sum| sum.checked_add(value_nodes))
                .ok_or(GeneralError::InvalidAction)?;
            let key_bytes =
                serialized_json_bytes(key).map_err(|_error| GeneralError::InvalidAction)?;
            bytes = bytes
                .checked_add(key_bytes)
                .and_then(|sum| sum.checked_add(2))
                .and_then(|sum| sum.checked_add(value_bytes))
                .ok_or(GeneralError::InvalidAction)?;
        }
    }
    Ok((nodes, bytes))
}

fn media_usage(
    request: &BidRequest,
    scope: &[ImpressionSlot],
    original_index: usize,
    media: AttributeMedia,
    max_nodes: u64,
) -> Result<(u64, u64), GeneralError> {
    let index = scope
        .iter()
        .find(|slot| slot.original_index == original_index)
        .ok_or(GeneralError::InvalidAction)?
        .request_index;
    let impression = request.imp.get(index).ok_or(GeneralError::InvalidAction)?;
    match media {
        AttributeMedia::Banner => measure_usage(
            impression
                .banner
                .as_ref()
                .ok_or(GeneralError::InvalidAction)?,
            max_nodes,
        ),
        AttributeMedia::Video => measure_usage(
            impression
                .video
                .as_ref()
                .ok_or(GeneralError::InvalidAction)?,
            max_nodes,
        ),
        AttributeMedia::Audio => measure_usage(
            impression
                .audio
                .as_ref()
                .ok_or(GeneralError::InvalidAction)?,
            max_nodes,
        ),
    }
}

fn changed_usage(
    request: &BidRequest,
    scope: &[ImpressionSlot],
    change: BlockingAddition<'_>,
    max_nodes: u64,
) -> Result<(u64, u64), GeneralError> {
    match change {
        BlockingAddition::AdvertiserDomains(_) => root_usage(&request.other, &["badv"], max_nodes),
        BlockingAddition::AppBundles(_) => root_usage(&request.other, &["bapp"], max_nodes),
        BlockingAddition::Categories { .. } => {
            root_usage(&request.other, &["bcat", "cattax"], max_nodes)
        }
        BlockingAddition::BannerTypes {
            impression_index, ..
        } => media_usage(
            request,
            scope,
            impression_index,
            AttributeMedia::Banner,
            max_nodes,
        ),
        BlockingAddition::MediaAttributes {
            impression_index,
            media,
            ..
        } => media_usage(request, scope, impression_index, media, max_nodes),
    }
}
    }
}

#[rustfmt::skip]
fn blocking_string_union_recipe() -> syn::File {
    syn::parse_quote! {
pub(super) fn string_array<'a>(
    fields: &'a Map<String, Value>,
    key: &str,
) -> Result<Option<&'a Vec<Value>>, GeneralError> {
    fields
        .get(key)
        .map(|member| {
            let values = member.as_array().ok_or(GeneralError::InvalidAction)?;
            if values
                .iter()
                .any(|value| value.as_str().is_none_or(str::is_empty))
            {
                return Err(GeneralError::InvalidAction);
            }
            Ok(values)
        })
        .transpose()
}

fn union_strings(
    fields: &mut Map<String, Value>,
    key: &str,
    values: &[&str],
) -> Result<(), GeneralError> {
    let prior = string_array(fields, key)?;
    if values.iter().any(|value| value.is_empty()) {
        return Err(GeneralError::InvalidAction);
    }
    if values.is_empty() {
        return Ok(());
    }
    let mut pending = Vec::new();
    pending
        .try_reserve_exact(values.len())
        .map_err(|_error| GeneralError::CapacityUnavailable)?;
    pending.extend((0..values.len()).map(|index| (index, true)));
    pending.sort_unstable_by_key(|(index, _)| (values.get(*index), *index));
    pending.dedup_by_key(|(index, _)| values.get(*index));
    if let Some(existing) = prior {
        for entry in existing {
            let value = entry.as_str().ok_or(GeneralError::InvalidAction)?;
            if let Ok(index) =
                pending.binary_search_by(|(index, _)| values.get(*index).copied().cmp(&Some(value)))
            {
                let slot = pending.get_mut(index).ok_or(GeneralError::InvalidAction)?;
                slot.1 = false;
            }
        }
    }
    pending.sort_unstable_by_key(|(index, _)| *index);
    let output = fields
        .entry(key)
        .or_insert_with(|| Value::Array(Vec::new()))
        .as_array_mut()
        .ok_or(GeneralError::InvalidAction)?;
    for (index, add) in pending {
        if add {
            let value = values
                .get(index)
                .copied()
                .ok_or(GeneralError::InvalidAction)?;
            output.push(Value::String(value.to_owned()));
        }
    }
    Ok(())
}
    }
}

#[rustfmt::skip]
fn blocking_code_view_recipe() -> syn::File {
    syn::parse_quote! {
#[derive(Clone, Copy)]
pub(super) enum CodeSet {
    Banner,
    Attribute,
    Taxonomy,
}

impl CodeSet {
    fn contains(self, code: i64) -> bool {
        // OpenRTB 2.6 banner types; AdCOM 1.0 at 26c59ba1 for attributes
        // and taxonomy. The latter lists reserve 500+ for vendor-specific codes.
        match self {
            Self::Banner => matches!(code, 1..=4),
            Self::Attribute => matches!(code, 1..=23 | 500..),
            Self::Taxonomy => matches!(code, 1..=9 | 500..),
        }
    }
}

pub(super) fn code_array<'fields>(
    fields: &'fields Map<String, Value>,
    key: &str,
    codes: CodeSet,
) -> Result<Option<&'fields Vec<Value>>, GeneralError> {
    fields
        .get(key)
        .map(|member| {
            let values = member.as_array().ok_or(GeneralError::InvalidAction)?;
            if values
                .iter()
                .any(|value| value.as_i64().is_none_or(|code| !codes.contains(code)))
            {
                return Err(GeneralError::InvalidAction);
            }
            Ok(values)
        })
        .transpose()
}

pub(super) fn category_taxonomy(fields: &Map<String, Value>) -> Result<Option<i64>, GeneralError> {
    fields
        .get("cattax")
        .map(|value| {
            value
                .as_i64()
                .filter(|code| CodeSet::Taxonomy.contains(*code))
                .ok_or(GeneralError::InvalidAction)
        })
        .transpose()
}
    }
}

#[rustfmt::skip]
fn blocking_code_union_recipe() -> syn::File {
    syn::parse_quote! {
fn union_codes(
    fields: &mut Map<String, Value>,
    key: &str,
    values: &[i64],
    codes: CodeSet,
) -> Result<(), GeneralError> {
    if values.iter().any(|value| !codes.contains(*value)) {
        return Err(GeneralError::InvalidAction);
    }
    let prior = code_array(fields, key, codes)?;
    if values.is_empty() {
        return Ok(());
    }
    let mut pending = Vec::new();
    pending
        .try_reserve_exact(values.len())
        .map_err(|_error| GeneralError::CapacityUnavailable)?;
    pending.extend((0..values.len()).map(|index| (index, true)));
    pending.sort_unstable_by_key(|(index, _)| (values.get(*index), *index));
    pending.dedup_by_key(|(index, _)| values.get(*index));
    if let Some(existing) = prior {
        for entry in existing {
            let value = entry.as_i64().ok_or(GeneralError::InvalidAction)?;
            if let Ok(index) =
                pending.binary_search_by(|(index, _)| values.get(*index).copied().cmp(&Some(value)))
            {
                let slot = pending.get_mut(index).ok_or(GeneralError::InvalidAction)?;
                slot.1 = false;
            }
        }
    }
    pending.sort_unstable_by_key(|(index, _)| *index);
    let output = fields
        .entry(key)
        .or_insert_with(|| Value::Array(Vec::new()))
        .as_array_mut()
        .ok_or(GeneralError::InvalidAction)?;
    for (index, add) in pending {
        if add {
            let value = values
                .get(index)
                .copied()
                .ok_or(GeneralError::InvalidAction)?;
            output.push(Value::from(value));
        }
    }
    Ok(())
}

fn union_categories(
    fields: &mut Map<String, Value>,
    taxonomy: i64,
    values: &[&str],
) -> Result<(), GeneralError> {
    if !CodeSet::Taxonomy.contains(taxonomy) || values.iter().any(|value| value.is_empty()) {
        return Err(GeneralError::InvalidAction);
    }
    let nonempty = string_array(fields, "bcat")?.is_some_and(|existing| !existing.is_empty());
    let effective = category_taxonomy(fields)?.unwrap_or(1);
    let allowed = string_array(fields, "acat")?.is_some_and(|existing| !existing.is_empty());
    if (taxonomy != effective && (nonempty || values.is_empty())) || (!values.is_empty() && allowed)
    {
        return Err(GeneralError::TaxonomyConflict);
    }
    union_strings(fields, "bcat", values)?;
    if taxonomy != effective {
        fields.insert("cattax".into(), Value::from(taxonomy));
    }
    Ok(())
}
    }
}

#[rustfmt::skip]
fn blocking_actions_recipe() -> syn::File {
    syn::parse_quote! {

impl ProcessedActions for RequestTransaction<'_, '_, '_> {
    fn add_blocking(&mut self, change: BlockingAddition<'_>) -> Result<(), GeneralError> {
        self.stage(change)
    }

    fn restrict_to(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
        self.select(indices, false)
    }

    fn exclude(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
        self.select(indices, true)
    }
}

impl BidderActions for RequestTransaction<'_, '_, '_> {
    fn add_blocking(&mut self, change: BlockingAddition<'_>) -> Result<(), GeneralError> {
        self.stage(change)
    }
}
    }
}

#[rustfmt::skip]
fn contextual_header_recipe() -> syn::File {
    syn::parse_quote! {
use crate::context::RequestConstructionLimits;
use auctioneer_openrtb::types::bid_request::BidRequest;
use auctioneer_openrtb::types::inventory::Site;
use auctioneer_provider::enrichment::{ContentContext, ContextualFacts, ContextualPatch};
use auctioneer_runtime::json_preflight::{MAX_CONSTRUCTION_DEPTH, preflight};
use auctioneer_runtime::serialized_json_bytes;
use serde::Serialize;
use serde_json::{Map, Value};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ContextualError {
    Malformed,
    NoSite,
    Construction,
}

pub(super) fn facts(request: &BidRequest) -> Result<ContextualFacts<'_>, ContextualError> {
    let Some(site) = request.site.as_ref() else {
        return Ok(ContextualFacts {
            site_domain: None,
            content_context: None,
        });
    };
    Ok(ContextualFacts {
        site_domain: site.domain.as_deref(),
        content_context: existing_context(publisher_content(site)?)?,
    })
}

fn publisher_content(site: &Site) -> Result<Option<&Map<String, Value>>, ContextualError> {
    site.other
        .get("content")
        .map(|value| value.as_object().ok_or(ContextualError::Malformed))
        .transpose()
}

fn existing_context(
    content: Option<&Map<String, Value>>,
) -> Result<Option<ContentContext>, ContextualError> {
    content
        .and_then(|object| object.get("context"))
        .map(|value| {
            let code = value.as_i64().ok_or(ContextualError::Malformed)?;
            ContentContext::try_from(code).map_err(|_error| ContextualError::Malformed)
        })
        .transpose()
}

#[derive(Serialize)]
struct ContentMember {
    context: ContentContext,
}

fn member_bytes<T: Serialize>(
    key: &str,
    value: &T,
    has_members: bool,
) -> Result<u64, ContextualError> {
    let key_bytes = serialized_json_bytes(key).map_err(|_error| ContextualError::Construction)?;
    let value_bytes =
        serialized_json_bytes(value).map_err(|_error| ContextualError::Construction)?;
    // Quoted key and value are measured; only colon and an optional comma remain.
    key_bytes
        .checked_add(1)
        .and_then(|bytes| bytes.checked_add(value_bytes))
        .and_then(|bytes| bytes.checked_add(u64::from(has_members)))
        .ok_or(ContextualError::Construction)
}
    }
}

#[rustfmt::skip]
fn contextual_apply_recipe() -> syn::File {
    syn::parse_quote! {
fn ensure_growth(
    request: &BidRequest,
    limits: RequestConstructionLimits,
    added_nodes: u64,
    added_bytes: u64,
) -> Result<(), ContextualError> {
    // The flat integer fill creates no container deeper than root/site/content.
    // Inspect the entire original tree, including opaque siblings, at the existing cap.
    let stats = preflight(request, limits.max_nodes, MAX_CONSTRUCTION_DEPTH)
        .map_err(|_error| ContextualError::Construction)?;
    let nodes = stats
        .nodes
        .checked_add(added_nodes)
        .ok_or(ContextualError::Construction)?;
    let bytes = serialized_json_bytes(request)
        .map_err(|_error| ContextualError::Construction)?
        .checked_add(added_bytes)
        .ok_or(ContextualError::Construction)?;
    if nodes > limits.max_nodes || bytes > limits.max_serialized_bytes {
        return Err(ContextualError::Construction);
    }
    Ok(())
}

pub(super) fn apply(
    request: &mut BidRequest,
    patch: ContextualPatch,
    limits: RequestConstructionLimits,
) -> Result<(), ContextualError> {
    let Some(context) = patch.site_content_context else {
        return Ok(());
    };
    let site = request.site.as_ref().ok_or(ContextualError::NoSite)?;
    let fields = publisher_content(site)?;
    if let Some(existing) = existing_context(fields)? {
        if existing != context {
            return Err(ContextualError::Malformed);
        }
        return ensure_growth(request, limits, 0, 0);
    }
    let (added_nodes, added_bytes) = if let Some(object) = fields {
        // Existing content adds only the context key and integer value.
        (2, member_bytes("context", &context, !object.is_empty())?)
    } else {
        let site_bytes =
            serialized_json_bytes(site).map_err(|_error| ContextualError::Construction)?;
        // New content adds its key/object plus the context key/integer.
        (
            4,
            member_bytes("content", &ContentMember { context }, site_bytes != 2)?,
        )
    };
    ensure_growth(request, limits, added_nodes, added_bytes)?;

    // No mutation or allocation precedes whole-proposal admission. There is
    // no callback/await between that check and this single field insertion.
    let destination = request.site.as_mut().ok_or(ContextualError::NoSite)?;
    match destination.other.get_mut("content") {
        Some(Value::Object(object)) => {
            object.insert("context".into(), Value::from(i64::from(context)));
        }
        Some(_) => return Err(ContextualError::Malformed),
        None => {
            let mut object = Map::new();
            object.insert("context".into(), Value::from(i64::from(context)));
            destination
                .other
                .insert("content".into(), Value::Object(object));
        }
    }
    Ok(())
}
    }
}

#[rustfmt::skip]
fn execution_new_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    pub(crate) fn new(
        input: GeneralExecutionInput<'run, 'budget>,
    ) -> Result<Self, GeneralExecutionError> {
        let context_bytes = input.resources.catalog_costs().context_per_auction_bytes;
        input
            .projection_receipt
            .ensure_capacity(ChargeKind::Projection, context_bytes)
            .map_err(|_error| GeneralExecutionError::CapacityUnavailable)?;
        let population = general_population(input.plan)?;
        let count = u64::try_from(population)
            .map_err(|_error| GeneralExecutionError::CapacityUnavailable)?;
        if count > input.resources.domain().active_owners {
            return Err(GeneralExecutionError::CapacityUnavailable);
        }
        let bytes = count
            .checked_mul(
                u64::try_from(size_of::<GeneralInstance<'run>>())
                    .map_err(|_error| GeneralExecutionError::CapacityUnavailable)?,
            )
            .ok_or(GeneralExecutionError::CapacityUnavailable)?;
        checked_allocation_capacity(bytes)
            .map_err(|_error| GeneralExecutionError::CapacityUnavailable)?;
        let capacity =
            usize::try_from(count).map_err(|_error| GeneralExecutionError::CapacityUnavailable)?;
        let instances = construct_instances(
            input.plan,
            &[],
            input.settings,
            Vec::with_capacity(capacity),
        )
        .map_err(|_error| GeneralExecutionError::CapacityUnavailable)?;
        Ok(Self {
            plan: input.plan,
            settings: input.settings,
            clock: input.clock,
            deadline: input.deadline,
            request_timing: input.request_timing,
            keep_bits: input.keep_bits,
            limits: input.limits,
            receiver_limits: input.receiver_limits,
            projection: ProjectionBinding::Qualified {
                receipt: input.projection_receipt,
                context_bytes,
            },
            maximum_sync_duration: input.resources.envelope().maximum_sync_duration,
            instances,
            disclosures: Vec::with_capacity(capacity),
            engine_diagnostics: Cell::new(0),
            initialized: false,
            blocking: Vec::new(),
            pending_processed: None,
            pending_receiver: None,
        })
    }
    }
}

#[rustfmt::skip]
fn execution_processed_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    pub(crate) fn processed(
        &mut self,
        request: &mut BidRequest,
        entries: &[RequestedEntryFacts<'_>],
        privacy: &PrivacyContext,
        host: &dyn HostRestrictionSource,
    ) -> Result<ProcessedOutcome, GeneralExecutionError> {
        self.pending_processed = None;
        if self.clock.now_monotonic() >= self.deadline.deadline_at {
            return Err(GeneralExecutionError::Expired);
        }
        let mut warnings = Vec::new();
        if let Some(owner) = self.initialize(privacy, host, &mut warnings)? {
            add_warning(
                &mut warnings,
                owner,
                GeneralStage::ProcessedAuctionRequest,
                None,
                GeneralWarningKind::HostUnavailable,
            )?;
            return Ok(ProcessedOutcome {
                decision: ProcessedDecision::HostUnavailable,
                keep: identity(entries.len())?,
                warnings,
            });
        }
        if ![
            GeneralStage::ProcessedAuctionRequest,
            GeneralStage::BidderRequest,
        ]
        .iter()
        .any(|stage| {
            self.plan.for_stage(*stage).iter().any(|owner| self.grant(owner).is_some())
        })
        {
            return Ok(ProcessedOutcome {
                decision: ProcessedDecision::Continue,
                keep: identity(entries.len())?,
                warnings,
            });
        }
        self.request_fence()?;
        #[cfg(any(test, feature = "test-support"))]
        if general_faults::should_refuse(GeneralStage::ProcessedAuctionRequest, None) {
            return Err(GeneralExecutionError::CapacityUnavailable);
        }
        self.check_request(request)?;
        validate_entries(request, entries)?;
        let mut outcome = ProcessedOutcome {
            decision: ProcessedDecision::Continue,
            keep: identity(entries.len())?,
            warnings,
        };
        if let Err(error) = self.processed_stages(request, entries, &mut outcome) {
            self.mark_diagnostics(&mut outcome.warnings);
            self.pending_processed = Some(outcome);
            return Err(error);
        }
        self.mark_diagnostics(&mut outcome.warnings);
        Ok(outcome)
    }
    }
}

#[rustfmt::skip]
fn execution_processed_stages_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn processed_stages(
        &mut self,
        request: &mut BidRequest,
        entries: &[RequestedEntryFacts<'_>],
        outcome: &mut ProcessedOutcome,
    ) -> Result<(), GeneralExecutionError> {
        let plan = self.plan;
        for &owner in plan.for_stage(GeneralStage::ProcessedAuctionRequest) {
            let Some(grant) = self.grant(owner) else {
                continue;
            };
            self.request_fence()?;
            let capability = stage_inputs(owner, GeneralStage::ProcessedAuctionRequest)?;
            let visible = visible_entries(entries, &outcome.keep, capability.may_add_blocking)?;
            let mut staged = copy_mask(&outcome.keep)?;
            let started = self.clock.now_monotonic();
            let invocation = self.invoke_processed(owner, request, &visible, &mut staged, grant);
            let within_work = self.request_finished(started, owner, GeneralStage::ProcessedAuctionRequest)?;
            if let Some(commit) = request_commit(
                invocation,
                within_work,
                owner,
                GeneralStage::ProcessedAuctionRequest,
                None,
                &mut outcome.warnings,
            )? {
                self.accept_processed(owner, commit, request, entries, outcome)?;
                if outcome.decision == ProcessedDecision::RejectAuction {
                    break;
                }
            }
        }
        Ok(())
    }
    }
}

#[rustfmt::skip]
fn execution_receiver_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    pub(crate) fn receiver(
        &mut self,
        request: &mut BidRequest,
        receiver: &ReceiverFacts<'_>,
        original_impressions: &[usize],
        disclosure: Disclosure,
    ) -> Result<ReceiverOutcome, GeneralExecutionError> {
        self.pending_receiver = None;
        let now = self.clock.now_monotonic();
        if now >= self.deadline.deadline_at {
            return Err(GeneralExecutionError::Expired);
        }
        self.require_initialized()?;
        if !self
            .plan
            .for_stage(GeneralStage::BidderRequest)
            .iter()
            .any(|owner| self.grant(owner).is_some())
        {
            return Ok(ReceiverOutcome {
                decision: ReceiverDecision::Continue,
                warnings: Vec::new(),
            });
        }
        self.request_fence_at(now)?;
        #[cfg(any(test, feature = "test-support"))]
        if general_faults::should_refuse(GeneralStage::BidderRequest, Some(receiver.original_index))
        {
            return Err(GeneralExecutionError::CapacityUnavailable);
        }
        self.check_context()?;
        self.receiver_limits
            .ensure(request)
            .map_err(|_error| GeneralExecutionError::CapacityUnavailable)?;
        validate_impressions(request, original_impressions)?;
        let mut outcome = ReceiverOutcome {
            decision: ReceiverDecision::Continue,
            warnings: Vec::new(),
        };
        if let Err(error) = self.receiver_stages(
            request,
            receiver,
            original_impressions,
            disclosure,
            &mut outcome,
        ) {
            self.mark_diagnostics(&mut outcome.warnings);
            self.pending_receiver = Some(outcome);
            return Err(error);
        }
        self.mark_diagnostics(&mut outcome.warnings);
        Ok(outcome)
    }
    }
}

#[rustfmt::skip]
fn execution_receiver_stages_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn receiver_stages(
        &mut self,
        request: &mut BidRequest,
        receiver: &ReceiverFacts<'_>,
        original_impressions: &[usize],
        disclosure: Disclosure,
        outcome: &mut ReceiverOutcome,
    ) -> Result<(), GeneralExecutionError> {
        let plan = self.plan;
        for &owner in plan.for_stage(GeneralStage::BidderRequest) {
            let Some(grant) = self.grant(owner) else {
                continue;
            };
            self.request_fence()?;
            let started = self.clock.now_monotonic();
            let invocation = self.invoke_receiver(
                owner,
                request,
                receiver,
                original_impressions,
                grant,
                disclosure,
            );
            let within_work = self.request_finished(started, owner, GeneralStage::BidderRequest)?;
            if let Some(commit) = request_commit(
                invocation,
                within_work,
                owner,
                GeneralStage::BidderRequest,
                Some(receiver.original_index),
                &mut outcome.warnings,
            )? {
                self.accept_receiver(
                    owner,
                    receiver.original_index,
                    original_impressions,
                    commit,
                    request,
                    outcome,
                )?;
                if outcome.decision == ReceiverDecision::RejectReceiver {
                    break;
                }
            }
        }
        Ok(())
    }
    }
}

#[rustfmt::skip]
fn execution_initialize_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn initialize(
        &mut self,
        privacy: &PrivacyContext,
        host: &dyn HostRestrictionSource,
        warnings: &mut Vec<GeneralWarning>,
    ) -> Result<Option<&'static GeneralRegistration>, GeneralExecutionError> {
        if self.initialized {
            return Ok(None);
        }
        let mut answers: Vec<(&'static GeneralRegistration, Option<HostRestrictions>)> =
            slots(general_population(self.plan)?)?;
        for owner in plan_entries(self.plan) {
            if answers.iter().any(|(prior, _)| ptr::eq(*prior, owner)) {
                continue;
            }
            answers.push((
                owner,
                host.module_restrictions(Component::General(owner.key)),
            ));
        }
        if let Some((owner, _)) = answers.iter().find(|(_, answer)| answer.is_none()) {
            return Ok(Some(*owner));
        }
        let mut disclosures = slots(answers.len())?;
        for (owner, answer) in answers {
            match privacy
                .general_decision(owner.key, answer)
                .map_err(|_error| GeneralExecutionError::InvalidInput)?
            {
                GeneralDecision::Run(grant) => disclosures.push((owner, grant, Cell::new(0))),
                GeneralDecision::HostSkipped => {
                    add_warning(
                        warnings,
                        owner,
                        first_stage(self.plan, owner)?,
                        None,
                        GeneralWarningKind::HostExecutionDenied,
                    )?;
                }
            }
        }
        self.disclosures = disclosures;
        self.initialized = true;
        Ok(None)
    }
    }
}

#[rustfmt::skip]
fn execution_accept_processed_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn accept_processed(
        &mut self,
        owner: &'static GeneralRegistration,
        commit: Commit<'_, AuctionDecision>,
        request: &mut BidRequest,
        entries: &[RequestedEntryFacts<'_>],
        outcome: &mut ProcessedOutcome,
    ) -> Result<(), GeneralExecutionError> {
        let accepted = committed_mask(commit.membership, outcome.keep.len())?;
        let retained =
            if commit.decision == AuctionDecision::Continue && self.retains_blocking(owner) {
                retained_processed(owner, &commit.request, entries, &accepted)?
            } else {
                Vec::new()
            };
        let mut warnings = Vec::new();
        record_drops(entries, &outcome.keep, &accepted, owner, &mut warnings)?;
        self.prepare_retention(&retained)?;
        let warning_count = outcome
            .warnings
            .len()
            .checked_add(warnings.len())
            .ok_or(GeneralError::CapacityUnavailable)?;
        reserve_slots(&mut outcome.warnings, warning_count)?;
        self.request_fence()?;
        // No fallible step remains after making the staged transaction visible.
        if commit.decision == AuctionDecision::RejectAuction {
            self.blocking.clear();
        } else {
            self.blocking.retain(|state| {
                let start = entries
                    .partition_point(|entry| entry.receiver.original_index < state.receiver_index);
                entries
                    .iter()
                    .zip(&accepted)
                    .skip(start)
                    .take_while(|(entry, _)| entry.receiver.original_index == state.receiver_index)
                    .any(|(_, keep)| *keep)
            });
        }
        self.commit_retention(retained);
        *request = commit.request;
        outcome.keep = accepted;
        outcome.warnings.extend(warnings);
        if commit.decision == AuctionDecision::RejectAuction {
            outcome.decision = ProcessedDecision::RejectAuction;
        }
        Ok(())
    }
    }
}

#[rustfmt::skip]
fn execution_accept_receiver_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn accept_receiver(
        &mut self,
        owner: &'static GeneralRegistration,
        receiver_index: usize,
        originals: &[usize],
        commit: Commit<'_, ReceiverDecision>,
        request: &mut BidRequest,
        outcome: &mut ReceiverOutcome,
    ) -> Result<(), GeneralExecutionError> {
        let retained =
            if commit.decision == ReceiverDecision::Continue && self.retains_blocking(owner) {
                let mut retained = slots(1)?;
                retained.push(RetainedBlocking::capture(
                    owner,
                    receiver_index,
                    OwnedRoot::capture(&commit.request, originals)?,
                    originals,
                )?);
                retained
            } else {
                Vec::new()
            };
        let mut warnings = Vec::new();
        if commit.decision == ReceiverDecision::RejectReceiver {
            add_warning(
                &mut warnings,
                owner,
                GeneralStage::BidderRequest,
                Some(receiver_index),
                GeneralWarningKind::PreDispatchDrop,
            )?;
        }
        self.prepare_retention(&retained)?;
        let warning_count = outcome
            .warnings
            .len()
            .checked_add(warnings.len())
            .ok_or(GeneralError::CapacityUnavailable)?;
        reserve_slots(&mut outcome.warnings, warning_count)?;
        self.request_fence()?;
        if commit.decision == ReceiverDecision::RejectReceiver {
            self.blocking
                .retain(|state| state.receiver_index != receiver_index);
        }
        self.commit_retention(retained);
        *request = commit.request;
        outcome.decision = commit.decision;
        outcome.warnings.extend(warnings);
        Ok(())
    }
    }
}

#[rustfmt::skip]
fn execution_retains_blocking_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn retains_blocking(&self, owner: &GeneralRegistration) -> bool {
        [
            GeneralStage::RawBidderResponse,
            GeneralStage::AllProcessedBidResponses,
        ]
        .into_iter()
        .any(|stage| {
            self.plan
                .for_stage(stage)
                .iter()
                .any(|entry| ptr::eq(*entry, owner))
        })
    }
    }
}

#[rustfmt::skip]
fn execution_retain_receivers_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
        pub(crate) fn retain_receivers(&mut self, mut retained: impl FnMut(usize) -> bool) {
            self.blocking.retain(|state| retained(state.receiver_index));
        }
    }
}

#[rustfmt::skip]
fn execution_grant_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn grant(&self, owner: &'static GeneralRegistration) -> Option<GeneralDisclosure> {
        self.disclosures
            .iter()
            .find_map(|(registered, grant, _)| ptr::eq(*registered, owner).then_some(*grant))
    }
    }
}

#[rustfmt::skip]
fn execution_initialized_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn require_initialized(&self) -> Result<(), GeneralExecutionError> {
        if !self.initialized {
            return Err(GeneralExecutionError::Unavailable);
        }
        Ok(())
    }
    }
}

#[rustfmt::skip]
fn execution_request_fence_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn request_fence(&self) -> Result<(), GeneralExecutionError> {
        self.request_fence_at(self.clock.now_monotonic())
    }
    }
}

#[rustfmt::skip]
fn execution_request_at_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn request_fence_at(&self, now: MonotonicInstant) -> Result<(), GeneralExecutionError> {
        request_window(
            self.plan,
            self.deadline.deadline_at,
            self.request_timing,
            now,
        )
    }
    }
}

#[rustfmt::skip]
fn execution_request_finished_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn request_finished(
        &self,
        started: MonotonicInstant,
        owner: &'static GeneralRegistration,
        stage: GeneralStage,
    ) -> Result<bool, GeneralExecutionError> {
        let now = self.clock.now_monotonic();
        let within_work = self.within_work(started, now);
        let fence = self.request_fence_at(now);
        if now < self.deadline.deadline_at
            && fence.is_err()
            && within_work.as_ref().is_ok_and(|within| !within)
            && self.first_diagnostic(owner.key, stage, GeneralWarningKind::WorkLimitExceeded)
        {
            log::warn!(target: "auctioneer::modules", "general_work_limit_exceeded; stage={stage:?}; owner={}", owner.key);
        }
        fence?;
        within_work
    }
    }
}

#[rustfmt::skip]
fn execution_failure_log_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    pub(crate) fn record_engine_failure(&self, stage: GeneralStage) {
        let bit = 1_u8 << diagnostic_stage(stage);
        if self.engine_diagnostics.get() & bit == 0 {
            self.engine_diagnostics.set(self.engine_diagnostics.get() | bit);
            record_engine_failure(self.clock, self.deadline, stage);
        }
    }
    }
}

#[rustfmt::skip]
fn engine_failure_log_recipe() -> syn::File {
    syn::parse_quote! {
pub(crate) fn record_engine_failure(
    clock: &dyn Clock,
    deadline: AuctionDeadline,
    stage: GeneralStage,
) {
    if !matches!(stage, GeneralStage::ProcessedAuctionRequest | GeneralStage::BidderRequest)
        || clock.now_monotonic() < deadline.deadline_at
    {
        log::warn!(target: "auctioneer::modules", "general_engine_unavailable; stage={stage:?}");
    }
}
fn diagnostic_stage(stage: GeneralStage) -> u8 {
    match stage {
        GeneralStage::ProcessedAuctionRequest => 0,
        GeneralStage::BidderRequest => 1,
        GeneralStage::RawBidderResponse => 2,
        GeneralStage::AllProcessedBidResponses => 3,
        GeneralStage::AuctionResponse => 4,
    }
}
    }
}

#[rustfmt::skip]
fn execution_first_diagnostic_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn first_diagnostic(&self, owner: &str, stage: GeneralStage, kind: GeneralWarningKind) -> bool {
        let reason = match kind {
            GeneralWarningKind::RequiredFactsUnavailable => 0,
            GeneralWarningKind::CallbackFailed => 1,
            GeneralWarningKind::InvalidAction => 2,
            GeneralWarningKind::WorkLimitExceeded => 3,
            GeneralWarningKind::HostUnavailable
            | GeneralWarningKind::HostExecutionDenied
            | GeneralWarningKind::PreDispatchDrop => return false,
        };
        let Some((_, _, emitted)) = self.disclosures.iter().find(|(entry, _, _)| entry.key == owner) else {
            return false;
        };
        let bit = 1_u32 << ((u32::from(diagnostic_stage(stage)) << 2_u32) | reason);
        let first = emitted.get() & bit == 0;
        emitted.set(emitted.get() | bit);
        first
    }
    }
}

#[rustfmt::skip]
fn execution_mark_diagnostics_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn mark_diagnostics(&self, warnings: &mut [GeneralWarning]) {
        let now = self.clock.now_monotonic();
        for warning in warnings {
            warning.emit_diagnostic = (diagnostic_stage(warning.stage) >= 2 || now < self.deadline.deadline_at)
                && self.first_diagnostic(warning.owner, warning.stage, warning.kind);
        }
    }
    }
}

#[rustfmt::skip]
fn execution_work_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn within_work(
        &self,
        started: MonotonicInstant,
        now: MonotonicInstant,
    ) -> Result<bool, GeneralExecutionError> {
        let elapsed = now
            .checked_duration_since(started)
            .ok_or(GeneralExecutionError::ClockRegressed)?;
        Ok(elapsed <= self.maximum_sync_duration)
    }
    }
}

#[rustfmt::skip]
fn execution_invoke_processed_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn invoke_processed<'mask>(
        &mut self,
        owner: &'static GeneralRegistration,
        request: &BidRequest,
        entries: &[RequestedEntryFacts<'_>],
        membership: &'mask mut [bool],
        grant: GeneralDisclosure,
    ) -> Result<RequestOutcome<'mask, AuctionDecision>, GeneralError> {
        let originals = original_indices(request.imp.len())?;
        let mut selected = slots(entries.len())?;
        selected.extend(entries.iter().map(|entry| entry.impression_index));
        let mut backing = RequestBacking::new(request, &originals, &selected)?;
        let root = root_blocks(request, &mut backing.root)?;
        let impressions = impression_views(&backing.scoped, &mut backing.media)?;
        let capability = stage_inputs(owner, GeneralStage::ProcessedAuctionRequest)?;
        let data = if capability.facts.is_empty() {
            None
        } else {
            Some(build_data(
                ViewInput {
                    request,
                    impressions: &backing.scoped,
                },
                capability.facts,
                grant,
                None,
                self.keep_bits,
                &mut backing.tids,
            )?)
        };
        let prospective = request.clone();
        let mut membership_scratch = identity(membership.len())?;
        self.request_fence()
            .map_err(|_error| GeneralError::CapacityUnavailable)?;
        let module = self.instances.ensure(self.plan, owner, self.settings)?;
        request_window(
            self.plan,
            self.deadline.deadline_at,
            self.request_timing,
            self.clock.now_monotonic(),
        )
        .map_err(|_error| GeneralError::CapacityUnavailable)?;
        processed_request(
            module,
            &ProcessedFacts {
                root,
                impressions: &impressions,
                requested_entries: entries,
                data: data.as_ref(),
            },
            prospective,
            &backing.slots,
            membership,
            &mut membership_scratch,
            self.limits,
            may_write(owner, capability),
        )
    }
    }
}

#[rustfmt::skip]
fn execution_invoke_receiver_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn invoke_receiver(
        &mut self,
        owner: &'static GeneralRegistration,
        request: &BidRequest,
        receiver: &ReceiverFacts<'_>,
        originals: &[usize],
        grant: GeneralDisclosure,
        disclosure: Disclosure,
    ) -> Result<RequestOutcome<'static, ReceiverDecision>, GeneralError> {
        let mut backing = RequestBacking::new(request, originals, originals)?;
        let root = root_blocks(request, &mut backing.root)?;
        let impressions = impression_views(&backing.scoped, &mut backing.media)?;
        let capability = stage_inputs(owner, GeneralStage::BidderRequest)?;
        let data = if capability.facts.is_empty() {
            None
        } else {
            Some(build_data(
                ViewInput {
                    request,
                    impressions: &backing.scoped,
                },
                capability.facts,
                grant,
                Some(disclosure),
                self.keep_bits,
                &mut backing.tids,
            )?)
        };
        let prospective = request.clone();
        self.request_fence()
            .map_err(|_error| GeneralError::CapacityUnavailable)?;
        let module = self.instances.ensure(self.plan, owner, self.settings)?;
        request_window(
            self.plan,
            self.deadline.deadline_at,
            self.request_timing,
            self.clock.now_monotonic(),
        )
        .map_err(|_error| GeneralError::CapacityUnavailable)?;
        receiver_request(
            module,
            &BidderFacts {
                receiver: copy_receiver(receiver),
                root,
                impressions: &impressions,
                data: data.as_ref(),
            },
            prospective,
            &backing.slots,
            self.receiver_limits,
            may_write(owner, capability),
        )
    }
    }
}

#[rustfmt::skip]
fn execution_check_request_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn check_request(&self, request: &BidRequest) -> Result<(), GeneralExecutionError> {
        self.check_context()?;
        self.limits
            .ensure(request)
            .map_err(|_error| GeneralExecutionError::CapacityUnavailable)
    }
    }
}

#[rustfmt::skip]
fn execution_check_context_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn check_context(&self) -> Result<(), GeneralExecutionError> {
        match &self.projection {
            ProjectionBinding::Qualified {
                receipt,
                context_bytes,
            } => receipt
                .ensure_capacity(ChargeKind::Projection, *context_bytes)
                .map_err(|_error| GeneralExecutionError::CapacityUnavailable),
            #[cfg(test)]
            ProjectionBinding::ComponentControl => Ok(()),
        }
    }
    }
}

#[rustfmt::skip]
fn execution_backing_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn new(
        request: &'request BidRequest,
        originals: &[usize],
        included: &[usize],
    ) -> Result<Self, GeneralError> {
        let mut backing = Self::impressions(request, originals, included)?;
        backing.root = request_root_backing(request)?;
        Ok(backing)
    }
    }
}

#[rustfmt::skip]
fn execution_impression_backing_recipe() -> syn::ImplItemFn {
    syn::parse_quote! {
    fn impressions(
        request: &'request BidRequest,
        originals: &[usize],
        included: &[usize],
    ) -> Result<Self, GeneralError> {
        validate_impressions(request, originals)?;
        if included.iter().any(|index| !originals.contains(index)) {
            return Err(GeneralError::InvalidAction);
        }
        let mut scoped = slots(originals.len())?;
        let mut media = slots(originals.len())?;
        let mut bindings = slots(originals.len())?;
        for (request_index, (original_index, impression)) in
            originals.iter().zip(&request.imp).enumerate()
        {
            if !included.contains(original_index) {
                continue;
            }
            scoped.push(ScopedImpression {
                original_index: *original_index,
                impression,
            });
            let banner = impression.banner.as_ref().map(|value| &value.other);
            media.push(ImpressionBacking {
                banner_types: slots(banner.map_or(0, |fields| array_len(fields, "btype")))?,
                banner_attributes: slots(banner.map_or(0, |fields| array_len(fields, "battr")))?,
                video_attributes: slots(
                    impression
                        .video
                        .as_ref()
                        .map_or(0, |value| array_len(&value.other, "battr")),
                )?,
                audio_attributes: slots(
                    impression
                        .audio
                        .as_ref()
                        .map_or(0, |value| array_len(&value.other, "battr")),
                )?,
            });
            bindings.push(ImpressionSlot {
                original_index: *original_index,
                request_index,
            });
        }
        Ok(Self {
            root: RootBacking {
                advertiser_domains: Vec::new(),
                app_bundles: Vec::new(),
                categories: Vec::new(),
            },
            tids: slots(scoped.len())?,
            scoped,
            media,
            slots: bindings,
        })
    }
    }
}

#[rustfmt::skip]
fn execution_root_backing_recipe() -> syn::File {
    syn::parse_quote! {
fn request_root_backing(request: &BidRequest) -> Result<RootBacking<'_>, GeneralError> {
    Ok(RootBacking {
        advertiser_domains: slots(array_len(&request.other, "badv"))?,
        app_bundles: slots(array_len(&request.other, "bapp"))?,
        categories: slots(array_len(&request.other, "bcat"))?,
    })
}
    }
}

#[rustfmt::skip]
fn execution_window_recipe() -> syn::File {
    syn::parse_quote! {
fn request_window(
    plan: &GeneralPlan,
    deadline: MonotonicInstant,
    timing: Option<ModuleRequestTiming>,
    now: MonotonicInstant,
) -> Result<(), GeneralExecutionError> {
    if deadline
        .checked_duration_since(now)
        .is_none_or(|remaining| remaining.is_zero())
    {
        return Err(GeneralExecutionError::Expired);
    }
    if plan
        .for_stage(GeneralStage::ProcessedAuctionRequest)
        .is_empty()
        && plan.for_stage(GeneralStage::BidderRequest).is_empty()
    {
        return Ok(());
    }
    let configured_timing = timing.ok_or(GeneralExecutionError::InvalidInput)?;
    request_stage_cutoff(
        deadline,
        now,
        Duration::from_millis(configured_timing.minimum_bidder_window_ms),
        Duration::from_millis(configured_timing.construction_allowance_ms),
    )?;
    Ok(())
}
    }
}

#[rustfmt::skip]
fn execution_slots_recipe() -> syn::File {
    syn::parse_quote! {
fn slots<T>(count: usize) -> Result<Vec<T>, GeneralError> {
    let bytes = u64::try_from(count)
        .ok()
        .and_then(|population| {
            let width = u64::try_from(size_of::<T>()).ok()?;
            population.checked_mul(width)
        })
        .ok_or(GeneralError::CapacityUnavailable)?;
    checked_allocation_capacity(bytes).map_err(|_error| GeneralError::CapacityUnavailable)?;
    Ok(Vec::with_capacity(count))
}
    }
}

#[rustfmt::skip]
fn execution_reserve_recipe() -> syn::File {
    syn::parse_quote! {
fn reserve_slots<T>(storage: &mut Vec<T>, required: usize) -> Result<(), GeneralError> {
    let bytes = u64::try_from(required)
        .ok()
        .and_then(|count| {
            let width = u64::try_from(size_of::<T>()).ok()?;
            count.checked_mul(width)
        })
        .ok_or(GeneralError::CapacityUnavailable)?;
    checked_allocation_capacity(bytes).map_err(|_error| GeneralError::CapacityUnavailable)?;
    if required > storage.capacity() {
        storage
            .try_reserve_exact(required.saturating_sub(storage.len()))
            .map_err(|_error| GeneralError::CapacityUnavailable)?;
    }
    Ok(())
}
    }
}

#[rustfmt::skip]
fn execution_masks_recipe() -> syn::File {
    syn::parse_quote! {
fn identity(count: usize) -> Result<Vec<bool>, GeneralError> {
    let mut mask = slots(count)?;
    mask.resize(count, true);
    Ok(mask)
}

fn copy_mask(mask: &[bool]) -> Result<Vec<bool>, GeneralError> {
    let mut copy = slots(mask.len())?;
    copy.extend_from_slice(mask);
    Ok(copy)
}

fn original_indices(count: usize) -> Result<Vec<usize>, GeneralError> {
    let mut indices = slots(count)?;
    indices.extend(0..count);
    Ok(indices)
}
    }
}

#[rustfmt::skip]
fn execution_inputs_recipe() -> syn::File {
    syn::parse_quote! {
fn stage_inputs(
    owner: &GeneralRegistration,
    stage: GeneralStage,
) -> Result<&GeneralStageRegistration, GeneralError> {
    owner
        .stages
        .iter()
        .find(|inputs| inputs.stage == stage)
        .ok_or(GeneralError::UnsupportedStage)
}
    }
}

#[rustfmt::skip]
fn execution_commit_recipe() -> syn::File {
    syn::parse_quote! {
fn request_commit<'mask, D>(
    invocation: Result<RequestOutcome<'mask, D>, GeneralError>,
    within_work: bool,
    owner: &GeneralRegistration,
    stage: GeneralStage,
    receiver_index: Option<usize>,
    warnings: &mut Vec<GeneralWarning>,
) -> Result<Option<Commit<'mask, D>>, GeneralExecutionError> {
    let result = match invocation {
        Err(GeneralError::CapacityUnavailable) => {
            return Err(GeneralExecutionError::CapacityUnavailable);
        }
        Err(GeneralError::UnsupportedStage) => return Err(GeneralExecutionError::InvalidInput),
        Err(error) => {
            let kind = if error == GeneralError::MissingRequiredFact {
                GeneralWarningKind::RequiredFactsUnavailable
            } else {
                callback_warning(error)
            };
            add_warning(warnings, owner, stage, receiver_index, kind)?;
            return Ok(None);
        }
        Ok(RequestOutcome(result)) => result,
    };
    if !within_work {
        add_warning(
            warnings,
            owner,
            stage,
            receiver_index,
            GeneralWarningKind::WorkLimitExceeded,
        )?;
        return Ok(None);
    }
    match result {
        Ok(commit) => Ok(Some(commit)),
        Err(error) => {
            add_warning(
                warnings,
                owner,
                stage,
                receiver_index,
                callback_warning(error),
            )?;
            Ok(None)
        }
    }
}
    }
}

#[rustfmt::skip]
fn execution_committed_mask_recipe() -> syn::File {
    syn::parse_quote! {
fn committed_mask(
    selection: Option<GeneralSelection<'_>>,
    count: usize,
) -> Result<Vec<bool>, GeneralError> {
    let committed = selection.ok_or(GeneralError::InvalidAction)?;
    let mut mask = identity(count)?;
    mask.fill(false);
    for index in committed.indices() {
        *mask.get_mut(index).ok_or(GeneralError::InvalidAction)? = true;
    }
    Ok(mask)
}
    }
}

#[rustfmt::skip]
fn execution_entries_recipe() -> syn::File {
    syn::parse_quote! {
fn validate_entries(
    request: &BidRequest,
    entries: &[RequestedEntryFacts<'_>],
) -> Result<(), GeneralError> {
    let mut previous: Option<&ReceiverFacts<'_>> = None;
    for (index, entry) in entries.iter().enumerate() {
        if entry.original_index != index
            || entry.impression_index >= request.imp.len()
            || previous.is_some_and(|earlier| {
                earlier.original_index > entry.receiver.original_index
                    || (earlier.original_index == entry.receiver.original_index
                        && !same_receiver(earlier, &entry.receiver))
            })
        {
            return Err(GeneralError::InvalidAction);
        }
        previous = Some(&entry.receiver);
    }
    Ok(())
}
    }
}

#[rustfmt::skip]
fn execution_impressions_recipe() -> syn::File {
    syn::parse_quote! {
fn validate_impressions(request: &BidRequest, originals: &[usize]) -> Result<(), GeneralError> {
    if originals.len() != request.imp.len()
        || originals
            .iter()
            .enumerate()
            .any(|(index, value)| originals.iter().take(index).any(|prior| prior == value))
    {
        return Err(GeneralError::InvalidAction);
    }
    Ok(())
}
    }
}

#[rustfmt::skip]
fn execution_visible_recipe() -> syn::File {
    syn::parse_quote! {
fn visible_entries<'a>(
    entries: &[RequestedEntryFacts<'a>],
    keep: &[bool],
    writer: bool,
) -> Result<Vec<RequestedEntryFacts<'a>>, GeneralError> {
    if entries.len() != keep.len() {
        return Err(GeneralError::InvalidAction);
    }
    let mut visible = slots(entries.len())?;
    for (entry, retained) in entries.iter().zip(keep) {
        if writer || *retained {
            visible.push(RequestedEntryFacts {
                original_index: entry.original_index,
                receiver: copy_receiver(&entry.receiver),
                impression_index: entry.impression_index,
            });
        }
    }
    Ok(visible)
}
    }
}

#[rustfmt::skip]
fn execution_plan_population_recipe() -> syn::File {
    syn::parse_quote! {
fn plan_entries(plan: &GeneralPlan) -> impl Iterator<Item = &'static GeneralRegistration> + '_ {
    [
        GeneralStage::ProcessedAuctionRequest,
        GeneralStage::BidderRequest,
        GeneralStage::RawBidderResponse,
        GeneralStage::AllProcessedBidResponses,
        GeneralStage::AuctionResponse,
    ]
    .into_iter()
    .flat_map(move |stage| plan.for_stage(stage).iter().copied())
}

fn general_population(plan: &GeneralPlan) -> Result<usize, GeneralExecutionError> {
    plan_entries(plan)
        .enumerate()
        .try_fold(0_usize, |count, (index, owner)| {
            if plan_entries(plan)
                .take(index)
                .any(|earlier| ptr::eq(earlier, owner))
            {
                Ok(count)
            } else {
                count
                    .checked_add(1)
                    .ok_or(GeneralExecutionError::CapacityUnavailable)
            }
        })
}
    }
}

#[rustfmt::skip]
fn blocking_layout_recipe() -> syn::ItemFn {
    syn::parse_quote! {
#[cfg(any(test, feature = "test-support"))]
pub(super) const fn layouts() -> [super::LayoutRow; 6] {
    [
        super::layout::<ImpressionSlot>("ImpressionSlot"),
        super::layout::<RequestTransaction<'static, 'static, 'static>>("RequestTransaction"),
        super::layout::<Commit<'static, AuctionDecision>>("ProcessedCommit"),
        super::layout::<Commit<'static, ReceiverDecision>>("ReceiverCommit"),
        super::layout::<RequestOutcome<'static, AuctionDecision>>("ProcessedRequestOutcome"),
        super::layout::<RequestOutcome<'static, ReceiverDecision>>("ReceiverRequestOutcome"),
    ]
}
    }
}

pub(super) fn module_imp_handoff_gate(
    split: &syn::File,
    modules: &syn::File,
    execution: &syn::File,
    blocking: &syn::File,
    contextual: &syn::File,
) -> Result<(), Refusal> {
    module_handoff_recipe(split, modules, execution, blocking, contextual)
        .map_err(|_error| super::shape(Owner::Context(SourceRole::ExchangeRun)))
}

fn module_handoff_sources(parsed: &ParsedSources) -> Result<(), Refusal> {
    enrichment_type_bindings(parsed)
        .inspect_err(|_error| super::super::source_refusal("caller/imp_enrichment_types", None))?;
    enrichment_execution_gate(parsed.file(Owner::Caller(CallerUnit::ExchangeEnrichmentExecution))?)
        .inspect_err(|_error| {
            super::super::source_refusal("caller/imp_enrichment_execution", None);
        })?;
    module_imp_handoff_gate(
        parsed.file(Owner::Context(SourceRole::ExchangeSplit))?,
        parsed.file(Owner::Caller(CallerUnit::ExchangeModules))?,
        parsed.file(Owner::Caller(CallerUnit::ExchangeGeneralExecution))?,
        parsed.file(Owner::Caller(CallerUnit::ExchangeGeneralBlocking))?,
        parsed.file(Owner::Caller(CallerUnit::ExchangeEnrichmentContextual))?,
    )
    .inspect_err(|_error| super::super::source_refusal("caller/imp_module_handoff", None))
}

pub(super) fn enrichment_execution_gate(file: &syn::File) -> Result<(), Refusal> {
    let owner = Owner::Caller(CallerUnit::ExchangeEnrichmentExecution);
    super::checked_work_prelude_scope(file).map_err(|_error| super::shape(owner))?;
    super::imports_file(
        file,
        owner,
        &[
            (
                "BidRequest",
                "auctioneer_openrtb::types::bid_request::BidRequest",
            ),
            ("contextual", "super::contextual"),
            (
                "RequestConstructionLimits",
                "crate::context::RequestConstructionLimits",
            ),
            (
                "EnrichmentProvider",
                "auctioneer_provider::enrichment::EnrichmentProvider",
            ),
            (
                "ContextualFacts",
                "auctioneer_provider::enrichment::ContextualFacts",
            ),
            (
                "EnrichmentRegistration",
                "auctioneer_provider::enrichment::EnrichmentRegistration",
            ),
        ],
    )?;
    for (name, expected) in [
        ("execute", enrichment_stage_recipe()),
        ("execute_owner", enrichment_owner_recipe()),
        ("apply_responses", enrichment_responses_recipe()),
    ] {
        module_free_recipe(
            file,
            CallerUnit::ExchangeEnrichmentExecution,
            name,
            &expected,
        )?;
    }
    Ok(())
}

fn enrichment_type_bindings(parsed: &ParsedSources) -> Result<(), Refusal> {
    let owner = Owner::Caller(CallerUnit::ProviderEnrichment);
    let role = parsed.file(owner)?;
    for expected in [
        syn::parse_quote! {
            pub use crate::contextual::{
                ContentContext, ContentContextError, ContextualFacts, ContextualPatch,
            };
        },
        syn::parse_quote! {
            pub use crate::enrichment_contract::{
                EnrichmentFactory, EnrichmentProvider, EnrichmentRegistration,
            };
        },
    ] {
        checked_reexport(role, owner, &expected)?;
    }
    for expected in [
        syn::parse_quote!(
            mod contextual;
        ),
        syn::parse_quote!(
            mod enrichment_contract;
        ),
        syn::parse_quote!(
            pub mod enrichment;
        ),
    ] {
        module(parsed, CallerUnit::BidderRoot, &expected)?;
    }
    let unit = CallerUnit::ProviderEnrichmentContract;
    imports(
        parsed,
        Owner::Caller(unit),
        &[
            ("ContextualFacts", "crate::contextual::ContextualFacts"),
            ("ContextualPatch", "crate::contextual::ContextualPatch"),
            ("ModuleError", "crate::module_contract::ModuleError"),
            ("ModuleRequestSink", "crate::sink::ModuleRequestSink"),
            ("BidderHttpResponse", "crate::BidderHttpResponse"),
            ("Duration", "std::time::Duration"),
        ],
    )?;
    let file = parsed.file(Owner::Caller(unit))?;
    super::checked_work_prelude_scope(file).map_err(|_error| super::shape(Owner::Caller(unit)))?;
    let actual = only(
        file.items.iter().filter_map(|item| {
            if let syn::Item::Trait(declaration) = item
                && declaration.ident == "EnrichmentProvider"
            {
                Some(declaration)
            } else {
                None
            }
        }),
        Owner::Caller(unit),
    )?;
    let mut declaration = actual.clone();
    declaration
        .attrs
        .retain(|attribute| !literal_doc(attribute));
    for member in &mut declaration.items {
        if let syn::TraitItem::Fn(method) = member {
            method.attrs.retain(|attribute| !literal_doc(attribute));
        }
    }
    same(
        Owner::Caller(unit),
        &declaration,
        &enrichment_trait_recipe(),
    )
}

#[rustfmt::skip]
fn enrichment_trait_recipe() -> syn::ItemTrait {
    syn::parse_quote! {
        pub trait EnrichmentProvider: Send + Sync {
            fn make_requests(
                &self, facts: &ContextualFacts<'_>, remaining: Duration,
                sink: &mut ModuleRequestSink<'_, '_>,
            ) -> Result<(), ModuleError>;
            fn make_patch(
                &self, response: &BidderHttpResponse, remaining: Duration,
            ) -> Result<ContextualPatch, ModuleError>;
        }
    }
}

#[rustfmt::skip]
fn enrichment_stage_recipe() -> syn::ItemFn {
    syn::parse_quote! {
pub(crate) async fn execute(
    request: &mut BidRequest,
    input: EnrichmentExecutionInput<'_>,
) -> Result<EnrichmentOutcome, EnrichmentExecutionError> {
    if input.owners.is_empty() {
        return Ok(EnrichmentOutcome::default());
    }
    let mut fence = Fence::new(&input)?;
    let mut outcome = EnrichmentOutcome {
        invoked: false,
        warnings: slots(input.owners.len())?,
        failure: None,
    };
    let Some(answers) = host_answers(&input, &mut fence, &mut outcome)? else {
        return Ok(outcome);
    };
    for (owner, ceilings) in input.owners.iter().copied().zip(answers) {
        let result = execute_owner(
            request,
            &input,
            owner,
            ceilings,
            &mut fence,
            &mut outcome.invoked,
        )
        .await;
        if let Err(stop) = result
            && !record_stop(&mut outcome, owner.key, stop)
        {
            break;
        }
    }
    Ok(outcome)
}
    }
}

#[rustfmt::skip]
fn enrichment_owner_recipe() -> syn::ItemFn {
    syn::parse_quote! {
async fn execute_owner(
    request: &mut BidRequest,
    input: &EnrichmentExecutionInput<'_>,
    owner: &'static EnrichmentRegistration,
    ceilings: HostRestrictions,
    fence: &mut Fence<'_>,
    invoked: &mut bool,
) -> Result<(), Stop> {
    let grants = fence
        .pure(|_remaining| {
            input.privacy.recipient_decision(
                Component::Rtd(owner.key),
                &owner.recipient,
                Some(ceilings),
            )
        })?
        .map_err(|_error| Stop::Warning(EnrichmentWarningKind::RecipientUnavailable))?;
    if !grants.allow_work() {
        let reason = if !ceilings.allow_fetch {
            EnrichmentWarningKind::HostExecutionDenied
        } else if !input.privacy.activity_allow(Activity::EnrichUfpd, Component::Rtd(owner.key)) {
            EnrichmentWarningKind::ActivityExecutionDenied
        } else {
            EnrichmentWarningKind::ConsentExecutionDenied
        };
        return Err(Stop::Warning(reason));
    }
    if !grants.satisfies(&owner.data_access) {
        return Err(Stop::Warning(EnrichmentWarningKind::RequiredAccessDenied));
    }
    let endpoint = fence
        .pure(|_remaining| (owner.endpoint)(input.settings))?
        .map_err(|_error| Stop::Warning(EnrichmentWarningKind::InvalidEndpoint))?;
    let facts = fence
        .pure(|_remaining| contextual::facts(request))?
        .map_err(|_error| Stop::Warning(EnrichmentWarningKind::InvalidFacts))?;
    fence
        .pure(|_remaining| input.limits.ensure(request))?
        .map_err(|_error| Stop::Fatal(EnrichmentExecutionError::InvalidInput))?;
    let module = fence.pure(|_remaining| (owner.factory)(input.settings))?;
    let calls = construct_calls(module.as_ref(), &facts, endpoint, input, fence, invoked)?;
    if calls.is_empty() {
        return Ok(());
    }
    let count = calls.len();
    fence.observe()?;
    let returned = input
        .transport
        .send_all(Role::Enrichment, owner.key, calls, fence.cutoff)
        .await;
    fence.observe()?;
    let responses =
        returned.map_err(|_error| Stop::Warning(EnrichmentWarningKind::TransportFailed))?;
    if responses.len() != count {
        return Err(Stop::Warning(EnrichmentWarningKind::TransportFailed));
    }
    let prospective = apply_responses(request, module.as_ref(), responses, input, fence)?;
    fence.observe()?;
    *request = prospective;
    Ok(())
}
    }
}

#[rustfmt::skip]
fn enrichment_responses_recipe() -> syn::ItemFn {
    syn::parse_quote! {
fn apply_responses(
    request: &BidRequest,
    module: &dyn EnrichmentProvider,
    responses: Vec<BidderCallResult>,
    input: &EnrichmentExecutionInput<'_>,
    fence: &mut Fence<'_>,
) -> Result<BidRequest, Stop> {
    let mut prospective = fence.pure(|_remaining| request.clone())?;
    for result in responses {
        let response = result
            .result
            .map_err(|_error| Stop::Warning(EnrichmentWarningKind::TransportFailed))?;
        if u64::try_from(response.body_len())
            .map_err(|_error| Stop::Fatal(EnrichmentExecutionError::CapacityUnavailable))?
            > input.max_decoded_bytes
        {
            return Err(Stop::Warning(EnrichmentWarningKind::TransportFailed));
        }
        let sealed = response.within_node_budget(input.max_parsed_nodes);
        let patch = fence
            .pure(|remaining| module.make_patch(&sealed, remaining))?
            .map_err(|_error| Stop::Warning(EnrichmentWarningKind::CallbackFailed))?;
        fence
            .pure(|_remaining| contextual::apply(&mut prospective, patch, input.limits))?
            .map_err(|_error| Stop::Warning(EnrichmentWarningKind::InvalidPatch))?;
    }
    fence
        .pure(|_remaining| input.limits.ensure(&prospective))?
        .map_err(|_error| Stop::Warning(EnrichmentWarningKind::InvalidPatch))?;
    Ok(prospective)
}

    }
}

fn module_handoff_recipe(
    split: &syn::File,
    modules: &syn::File,
    execution: &syn::File,
    blocking: &syn::File,
    contextual: &syn::File,
) -> Result<(), Refusal> {
    for (name, method) in [
        (
            "BidderParticipation::retain_receivers",
            participation_receivers_recipe(),
        ),
        (
            "BidderParticipation::retain_entries",
            participation_entries_recipe(),
        ),
    ] {
        let expected = syn::parse_quote! { impl BidderParticipation { #method } };
        // Split remains a context owner in the original receipt. Map only this
        // closed additional handoff's refusal at the component boundary.
        let mut header: syn::ItemImpl = expected;
        let supported = header.clone();
        for member in &mut header.items {
            if let syn::ImplItem::Fn(function) = member {
                function.block.stmts.clear();
            }
        }
        let anchor = context_anchor(SourceRole::ExchangeSplit, name);
        let rule = super::method_rule(anchor, header.clone());
        let (_, actual) = super::match_method(split, &rule, &header)?;
        let [syn::ImplItem::Fn(function)] = supported.items.as_slice() else {
            return Err(super::shape(anchor.owner));
        };
        same(anchor.owner, &actual, &function.block)?;
    }
    let unit = CallerUnit::ExchangeModules;
    module_impl_recipe(modules, unit, &original_scope_recipe())?;
    module_impl_recipe(modules, unit, &receiver_apply_recipe())?;
    for (name, expected) in [
        ("receiver_facts", receiver_facts_recipe()),
        ("receiver_stage", receiver_selector_recipe()),
        ("general_driver", driver_construction_recipe()),
    ] {
        module_free_recipe(modules, unit, name, &expected)?;
    }
    execution_handoff_recipes(execution)?;
    blocking_handoff_recipes(blocking)?;
    let mut expected = contextual_header_recipe();
    expected.items.extend(contextual_apply_recipe().items);
    module_production_recipe(
        contextual,
        CallerUnit::ExchangeEnrichmentContextual,
        &expected,
    )
}

fn execution_driver_handoff_recipes(file: &syn::File) -> Result<(), Refusal> {
    let unit = CallerUnit::ExchangeGeneralExecution;
    for (name, method) in [
        ("GeneralExecution::new", execution_new_recipe()),
        ("GeneralExecution::processed", execution_processed_recipe()),
        (
            "GeneralExecution::processed_stages",
            execution_processed_stages_recipe(),
        ),
        ("GeneralExecution::receiver", execution_receiver_recipe()),
        (
            "GeneralExecution::receiver_stages",
            execution_receiver_stages_recipe(),
        ),
        (
            "GeneralExecution::initialize",
            execution_initialize_recipe(),
        ),
        (
            "GeneralExecution::accept_processed",
            execution_accept_processed_recipe(),
        ),
        (
            "GeneralExecution::accept_receiver",
            execution_accept_receiver_recipe(),
        ),
        (
            "GeneralExecution::retains_blocking",
            execution_retains_blocking_recipe(),
        ),
        (
            "GeneralExecution::retain_receivers",
            execution_retain_receivers_recipe(),
        ),
        ("GeneralExecution::grant", execution_grant_recipe()),
        (
            "GeneralExecution::require_initialized",
            execution_initialized_recipe(),
        ),
        (
            "GeneralExecution::request_fence",
            execution_request_fence_recipe(),
        ),
        (
            "GeneralExecution::request_fence_at",
            execution_request_at_recipe(),
        ),
        (
            "GeneralExecution::request_finished",
            execution_request_finished_recipe(),
        ),
        (
            "GeneralExecution::record_engine_failure",
            execution_failure_log_recipe(),
        ),
        (
            "GeneralExecution::first_diagnostic",
            execution_first_diagnostic_recipe(),
        ),
        (
            "GeneralExecution::mark_diagnostics",
            execution_mark_diagnostics_recipe(),
        ),
        ("GeneralExecution::within_work", execution_work_recipe()),
        (
            "GeneralExecution::invoke_processed",
            execution_invoke_processed_recipe(),
        ),
        (
            "GeneralExecution::invoke_receiver",
            execution_invoke_receiver_recipe(),
        ),
        (
            "GeneralExecution::check_request",
            execution_check_request_recipe(),
        ),
        (
            "GeneralExecution::check_context",
            execution_check_context_recipe(),
        ),
    ] {
        let expected = syn::parse_quote! {
            impl<'run, 'budget> GeneralExecution<'run, 'budget> { #method }
        };
        module_method_recipe(file, unit, name, &expected)?;
    }
    Ok(())
}

fn execution_handoff_recipes(file: &syn::File) -> Result<(), Refusal> {
    execution_driver_handoff_recipes(file)?;
    let unit = CallerUnit::ExchangeGeneralExecution;
    for (name, method) in [
        ("RequestBacking::new", execution_backing_recipe()),
        (
            "RequestBacking::impressions",
            execution_impression_backing_recipe(),
        ),
    ] {
        module_method_recipe(
            file,
            unit,
            name,
            &syn::parse_quote! {
                impl<'request> RequestBacking<'request> { #method }
            },
        )?;
    }
    for expected in [
        execution_root_backing_recipe(),
        execution_window_recipe(),
        execution_slots_recipe(),
        execution_reserve_recipe(),
        execution_masks_recipe(),
        execution_inputs_recipe(),
        execution_commit_recipe(),
        execution_committed_mask_recipe(),
        execution_entries_recipe(),
        execution_impressions_recipe(),
        execution_visible_recipe(),
        execution_plan_population_recipe(),
        engine_failure_log_recipe(),
    ] {
        module_function_group(file, unit, &expected)?;
    }
    Ok(())
}

fn blocking_handoff_recipes(file: &syn::File) -> Result<(), Refusal> {
    let begin = transaction_begin_recipe();
    let stage = transaction_stage_recipe();
    let account = transaction_account_recipe();
    let apply = transaction_apply_recipe();
    let input = transaction_input_recipe();
    let strings = transaction_strings_recipe();
    let media = transaction_media_recipe();
    let select = transaction_select_recipe();
    let finish = transaction_finish_recipe();
    let implementation = syn::parse_quote! {
        impl<'scope, 'mask, 'scratch> RequestTransaction<'scope, 'mask, 'scratch> {
            #begin #stage #account #apply #input #strings #media #select #finish
        }
    };
    let mut expected = transaction_declarations_recipe();
    expected.items.push(syn::Item::Impl(implementation));
    for fragment in [
        blocking_usage_recipe(),
        blocking_string_union_recipe(),
        blocking_code_view_recipe(),
        blocking_code_union_recipe(),
        blocking_actions_recipe(),
    ] {
        expected.items.extend(fragment.items);
    }
    expected.items.push(syn::Item::Fn(blocking_layout_recipe()));
    module_production_recipe(file, CallerUnit::ExchangeGeneralBlocking, &expected)
}
