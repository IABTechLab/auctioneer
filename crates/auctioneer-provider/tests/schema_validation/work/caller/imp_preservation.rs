//! Exact caller support for impression-local monotonicity only.
//! No whole-root node/byte bound or privacy Work/Storage/Stack price follows.
//! Shared preflight signatures support only immutability under the existing
//! Rust-soundness and owned-type graph premises. All body costs and compiled
//! target/Stack/Storage correspondence retain their existing owners.

use super::{
    Ast, CallerAdmissionSource, CallerAst, CallerContract, CallerStackExpressions, CallerStackSite,
    CallerStorageRefusal, CallerUnit, CapExpression, OriginalCall, Owner, ParsedSources, Refusal,
    SourceAnchor, SourceRole, caller_anchor, context_anchor, free_rule, import_leaves, imports,
    literal_doc, match_free, module, only, same, same_impl_kind, schema_storage_body, scope_gate,
    tokens, without_docs,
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
            #[cfg(test)]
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
            #[cfg(test)]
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
            #[cfg(test)]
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
#[cfg(test)]
pub(super) fn module_imp_handoff_gate(
    _split: &syn::File,
    _modules: &syn::File,
    _execution: &syn::File,
    _blocking: &syn::File,
    _contextual: &syn::File,
) -> Result<(), Refusal> {
    Err(super::shape(Owner::Context(SourceRole::ExchangeRun)))
}
