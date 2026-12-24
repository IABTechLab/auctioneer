//! Closed General disclosure and derived-routing authorization contracts.
//!
//! Local disclosure reuses the originating resolved privacy state. These pure
//! decisions do not query a host, construct a provider or authorize activation.

use auctioneer_config_data::modules::{Access, DataAccess, GeneralFact, GeneralFactRequirement};

use crate::resolve::SPECIAL_FEATURE_GEO;
use crate::{Activity, Component, HostRestrictions, PrivacyContext};

/// Resolved disclosure mode, not a coordinate/IP value or a transformation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeoMode {
    Pass,
    Coarsen,
    RemoveAll,
}

/// Privacy-owned local grants. Only the checked General evaluator may issue one.
/// No default, unchecked constructor, public fields or mutators grant access.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GeneralDisclosure {
    deny_ids: bool,
    deny_user_fpd: bool,
    deny_tid: bool,
    geo: GeoMode,
}

impl GeneralDisclosure {
    /// Whether identifiers must be withheld from the local view.
    #[must_use]
    pub const fn deny_ids(&self) -> bool {
        self.deny_ids
    }

    /// Whether user first-party data must be withheld from the local view.
    #[must_use]
    pub const fn deny_user_fpd(&self) -> bool {
        self.deny_user_fpd
    }

    /// Whether source and impression transaction identifiers must be withheld.
    #[must_use]
    pub const fn deny_tid(&self) -> bool {
        self.deny_tid
    }

    /// Authorized geo/IP disclosure, independent of observed value precision.
    #[must_use]
    pub const fn geo(&self) -> GeoMode {
        self.geo
    }
}

/// A present host answer either skips the owner or permits a minimized view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeneralDecision {
    HostSkipped,
    Run(GeneralDisclosure),
}

/// A missing role/name ceiling is not an explicit host execution denial.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("General host ceiling unavailable")]
pub struct MissingHostCeiling;

#[expect(
    clippy::multiple_inherent_impl,
    reason = "General local disclosure is separate from bidder legal-basis evaluation"
)]
impl PrivacyContext {
    /// Evaluate local General access using the originating resolved privacy state
    /// and an immutable, already-collected host role/name answer. No host query,
    /// consent parse, factory, logging or I/O occurs here.
    ///
    /// # Errors
    /// Returns a missing-capability error when no host answer was supplied.
    pub fn general_decision(
        &self,
        name: &str,
        host: Option<HostRestrictions>,
    ) -> Result<GeneralDecision, MissingHostCeiling> {
        let ceilings = host.ok_or(MissingHostCeiling)?;
        if !ceilings.allow_fetch {
            return Ok(GeneralDecision::HostSkipped);
        }
        let component = Component::General(name);
        let transmit_ufpd = self.activity_allow(Activity::TransmitUfpd, component);
        let transmit_geo = self.activity_allow(Activity::TransmitPreciseGeo, component);
        let transmit_tid = self.activity_allow(Activity::TransmitTid, component);
        let ccpa = self.ccpa_should_enforce();
        let gdpr_ids_denied = self.enforcement_active && !self.consent_usable;
        let user_sf1_optin = self
            .tcf
            .as_deref()
            .is_some_and(|tcf| tcf.special_feature_optins.contains(&SPECIAL_FEATURE_GEO));
        let sf1_exact_denied = self.enforcement_active
            && self.sf1_enforced
            && (!self.consent_usable || !user_sf1_optin);
        Ok(GeneralDecision::Run(GeneralDisclosure {
            deny_ids: !transmit_ufpd
                || !ceilings.allow_user_fpd
                || !ceilings.allow_ids
                || ccpa
                || self.independent.lmt
                || self.independent.coppa
                || gdpr_ids_denied,
            deny_user_fpd: !transmit_ufpd || !ceilings.allow_user_fpd || self.independent.coppa,
            deny_tid: !transmit_tid || !ceilings.allow_tid,
            geo: if self.independent.coppa {
                GeoMode::RemoveAll
            } else if !transmit_geo
                || !ceilings.allow_precise_geo
                || ccpa
                || self.independent.lmt
                || sf1_exact_denied
            {
                GeoMode::Coarsen
            } else {
                GeoMode::Pass
            },
        }))
    }
}

/// Fixed-size declaration union for request-eligible General owners. It contains
/// no protected data and does not depend on which optional values are present.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DerivedReadSet {
    ids: bool,
    user_fpd: bool,
    tids: bool,
    exact_geo: bool,
}

impl DerivedReadSet {
    /// Union every declared stage/fact of each eligible owner. The caller removes
    /// host-skipped owners, but must not filter inactive stages, optional facts,
    /// absent values or case-(c) skips from the eligible owners' declarations.
    /// Coarse geo/IP reads also require exact-capable recipient authorization.
    #[must_use]
    pub fn from_requirements<'a, I>(requirements: I) -> Self
    where
        I: IntoIterator<Item = &'a GeneralFactRequirement>,
    {
        let mut reads = Self {
            ids: false,
            user_fpd: false,
            tids: false,
            exact_geo: false,
        };
        for requirement in requirements {
            match requirement.fact {
                GeneralFact::UserId | GeneralFact::BuyerUid | GeneralFact::DeviceAdvertisingId => {
                    reads.ids = true;
                }
                GeneralFact::UserKeywords => reads.user_fpd = true,
                GeneralFact::SourceTid | GeneralFact::ImpressionTids => reads.tids = true,
                GeneralFact::UserCoordinates
                | GeneralFact::DeviceCoordinates
                | GeneralFact::DeviceIpv4
                | GeneralFact::DeviceIpv6 => reads.exact_geo = true,
            }
        }
        reads
    }

    /// Whether any eligible owner declared an identifier read.
    #[must_use]
    pub const fn ids(&self) -> bool {
        self.ids
    }

    /// Whether any eligible owner declared user-keyword access.
    #[must_use]
    pub const fn user_fpd(&self) -> bool {
        self.user_fpd
    }

    /// Whether any eligible owner declared source/impression TID access.
    #[must_use]
    pub const fn tids(&self) -> bool {
        self.tids
    }

    /// Whether any coordinate or IP read requires exact-capable authorization.
    #[must_use]
    pub const fn exact_geo(&self) -> bool {
        self.exact_geo
    }
}

/// Closed effective grants for an ordinary recipient. The actual recipient
/// evaluator is not implemented by this scaffold; declarations never mint grants.
/// There is no public permissive constructor, default, field access or mutator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecipientGrants {
    allow_work: bool,
    allow_ids: bool,
    allow_user_fpd: bool,
    allow_tid: bool,
    geo: GeoMode,
}

impl RecipientGrants {
    /// Whether ordinary recipient work has been authorized.
    #[must_use]
    pub const fn allow_work(&self) -> bool {
        self.allow_work
    }

    /// Effective identifier authorization, separate from user-FPD authorization.
    #[must_use]
    pub const fn allow_ids(&self) -> bool {
        self.allow_ids
    }

    /// Effective user first-party-data authorization.
    #[must_use]
    pub const fn allow_user_fpd(&self) -> bool {
        self.allow_user_fpd
    }

    /// Effective source/impression transaction-ID authorization.
    #[must_use]
    pub const fn allow_tid(&self) -> bool {
        self.allow_tid
    }

    /// Effective recipient geo/IP authorization; only Pass is exact-capable.
    #[must_use]
    pub const fn geo(&self) -> GeoMode {
        self.geo
    }
}

/// Authorize derived routing only after ordinary recipient work and every
/// declared General read domain are permitted. Required recipient declarations
/// remain independent gates even when General declares no reads.
#[must_use]
pub fn derived_analytics_allowed(
    reads: DerivedReadSet,
    access: &DataAccess,
    grants: &RecipientGrants,
) -> bool {
    let ids = !matches!(access.ufpd, Access::Omit) && grants.allow_ids;
    let user_fpd = !matches!(access.ufpd, Access::Omit) && grants.allow_user_fpd;
    let tids = !matches!(access.transaction_ids, Access::Omit) && grants.allow_tid;
    let exact_geo =
        !matches!(access.precise_geo, Access::Omit) && matches!(grants.geo, GeoMode::Pass);
    grants.allow_work
        && (!matches!(access.ufpd, Access::Required) || (ids && user_fpd))
        && (!matches!(access.transaction_ids, Access::Required) || tids)
        && (!matches!(access.precise_geo, Access::Required) || exact_geo)
        && (!reads.ids || ids)
        && (!reads.user_fpd || user_fpd)
        && (!reads.tids || tids)
        && (!reads.exact_geo || exact_geo)
}

#[cfg(test)]
mod tests {
    use auctioneer_config_data::modules::{
        Access, DataAccess, GeneralFact, GeneralFactAccess, GeneralFactRequirement,
        GeneralPrecision,
    };
    use auctioneer_config_data::types::{
        AccountConfig, EnforceAlgo, HostConfig, PurposeEnforcement, SpecialFeatureEnforcement,
        TriState,
    };
    use auctioneer_openrtb::types::bid_request::BidRequest;
    use serde_json::{Value, json};
    use time::macros::datetime;

    use super::{
        DerivedReadSet, GeneralDecision, GeneralDisclosure, GeoMode, MissingHostCeiling,
        RecipientGrants, derived_analytics_allowed,
    };
    use crate::ccpa::NoSale;
    use crate::gcl::{CmpRecord, Gcl};
    use crate::gvl::GvlStore;
    use crate::test_support::tc_encode::{encode_core, valid_core_spec, with_minimal_dv};
    use crate::testkit::{AUTHORIZATION_NOW, CMP_ID, SPEC, TcfSpec, VendorSpec, gvl};
    use crate::{Activity, Component, HostRestrictions, PrivacyContext, ResolveOptions};

    const NAME: &str = "fake_general_reader";
    const VENDOR: u16 = 8;
    const HOST: HostRestrictions = HostRestrictions {
        allow_fetch: true,
        allow_ids: true,
        allow_precise_geo: true,
        allow_user_fpd: true,
        allow_tid: true,
    };

    fn request(opted_in: bool) -> Value {
        let tcf = TcfSpec {
            special_feature_optins: if opted_in { vec![1] } else { Vec::new() },
            ..TcfSpec::default()
        }
        .build();
        let mut core = valid_core_spec();
        core.tcf_policy_version = tcf.tcf_policy_version;
        core.vendor_list_version = tcf.vendor_list_version;
        core.cmp_id = tcf.cmp_id;
        core.purposes_consent = tcf.purposes_consent.iter().copied().collect();
        core.special_feature_optins = tcf.special_feature_optins.iter().copied().collect();
        json!({
            "id": "fake_request", "site": {},
            "regs": {"gdpr": 1, "coppa": 0, "us_privacy": "1YNN"},
            "device": {"lmt": 0},
            "user": {"consent": with_minimal_dv(&encode_core(&core))}
        })
    }

    fn host(sf1: bool) -> HostConfig {
        let mut host = HostConfig::default();
        host.gdpr.enabled = true;
        host.gdpr.default_value = "0".to_owned();
        host.gdpr.tcf2.enabled = true;
        host.gdpr.tcf2.purposes = (1_u8..=10)
            .map(|id| {
                (
                    id,
                    PurposeEnforcement {
                        enforce_algo: EnforceAlgo::Full,
                        enforce_purpose: TriState::Enabled,
                        enforce_vendors: TriState::Enabled,
                        vendor_exceptions: Vec::new(),
                    },
                )
            })
            .collect();
        host.gdpr.tcf2.special_features.insert(
            1,
            SpecialFeatureEnforcement {
                enforce: if sf1 {
                    TriState::Enabled
                } else {
                    TriState::Disabled
                },
                vendor_exceptions: Vec::new(),
            },
        );
        host.ccpa.enforce = true;
        host.lmt.enforce = true;
        host
    }

    fn resolve(
        raw_request: Value,
        account: &AccountConfig,
        host: &HostConfig,
        no_sale: NoSale,
    ) -> PrivacyContext {
        let request: BidRequest = serde_json::from_value(raw_request).expect("valid request JSON");
        let list = TcfSpec::default().vendor_list_version;
        let store = GvlStore::for_test(vec![(
            SPEC,
            u32::from(list),
            gvl(u32::from(list), &[VendorSpec::consenting(VENDOR, &[2, 4])]),
        )]);
        let gcl = Gcl::for_test(
            vec![CmpRecord {
                id: CMP_ID,
                deleted_date: None,
            }],
            datetime!(2027-01-01 0:00:00 UTC),
        );
        PrivacyContext::resolve(
            &request,
            account,
            host,
            &store,
            &gcl,
            AUTHORIZATION_NOW,
            ResolveOptions {
                no_sale,
                ..ResolveOptions::default()
            },
        )
        .expect("valid resolved fixture")
        .context
    }

    fn resolved(request: Value, sf1: bool) -> PrivacyContext {
        resolve(
            request,
            &AccountConfig::default(),
            &host(sf1),
            NoSale::default(),
        )
    }

    fn positive() -> PrivacyContext {
        let ctx = resolved(request(true), true);
        assert!(ctx.enforcement_active && ctx.consent_usable && ctx.sf1_enforced);
        let tcf = ctx.tcf.as_deref().expect("decoded usable consent");
        assert!(tcf.special_feature_optins.contains(&1));
        assert!(!tcf.vendor_consent.contains(VENDOR));
        assert!(tcf.purposes_consent.is_empty());
        let vendor = ctx.gvl.vendor(VENDOR).expect("resolved declared vendor");
        assert!(!vendor.special_features.contains(&1));
        assert!(!ctx.ccpa_should_enforce() && !ctx.independent.lmt && !ctx.independent.coppa);
        for activity in [
            Activity::TransmitUfpd,
            Activity::TransmitPreciseGeo,
            Activity::TransmitTid,
        ] {
            assert!(ctx.activity_allow(activity, Component::General(NAME)));
        }
        ctx
    }

    fn run(ctx: &PrivacyContext, ceilings: HostRestrictions) -> GeneralDisclosure {
        run_for(ctx, NAME, ceilings)
    }

    fn run_for(ctx: &PrivacyContext, name: &str, ceilings: HostRestrictions) -> GeneralDisclosure {
        match ctx
            .general_decision(name, Some(ceilings))
            .expect("present host ceiling")
        {
            GeneralDecision::Run(disclosure) => disclosure,
            GeneralDecision::HostSkipped => panic!("present execution grant must run"),
        }
    }

    fn assert_disclosure(
        disclosure: GeneralDisclosure,
        ids: bool,
        fpd: bool,
        tid: bool,
        geo: GeoMode,
    ) {
        assert_eq!(disclosure.deny_ids(), ids);
        assert_eq!(disclosure.deny_user_fpd(), fpd);
        assert_eq!(disclosure.deny_tid(), tid);
        assert_eq!(disclosure.geo(), geo);
    }

    #[test]
    fn resolved_positive_has_no_bidder_consent_or_vendor_sf1_dependency() {
        assert_disclosure(run(&positive(), HOST), false, false, false, GeoMode::Pass);
    }

    #[test]
    fn missing_host_ceiling_refuses_even_without_declared_facts() {
        assert_eq!(
            positive().general_decision(NAME, None),
            Err(MissingHostCeiling)
        );
    }

    #[test]
    fn present_host_execution_denial_is_a_skip_not_a_missing_ceiling() {
        let ctx = positive();
        assert_disclosure(run(&ctx, HOST), false, false, false, GeoMode::Pass);
        assert_eq!(
            ctx.general_decision(
                NAME,
                Some(HostRestrictions {
                    allow_fetch: false,
                    ..HOST
                })
            ),
            Ok(GeneralDecision::HostSkipped),
        );
        assert_eq!(
            ctx.general_decision(NAME, Some(HostRestrictions::default())),
            Ok(GeneralDecision::HostSkipped)
        );
    }

    #[test]
    fn independent_host_data_ceilings_only_restrict_their_domains() {
        let ctx = positive();
        assert_disclosure(run(&ctx, HOST), false, false, false, GeoMode::Pass);
        for (ceilings, ids, fpd, tid, geo) in [
            (
                HostRestrictions {
                    allow_ids: false,
                    ..HOST
                },
                true,
                false,
                false,
                GeoMode::Pass,
            ),
            (
                HostRestrictions {
                    allow_user_fpd: false,
                    ..HOST
                },
                true,
                true,
                false,
                GeoMode::Pass,
            ),
            (
                HostRestrictions {
                    allow_tid: false,
                    ..HOST
                },
                false,
                false,
                true,
                GeoMode::Pass,
            ),
            (
                HostRestrictions {
                    allow_precise_geo: false,
                    ..HOST
                },
                false,
                false,
                false,
                GeoMode::Coarsen,
            ),
        ] {
            assert_disclosure(run(&ctx, ceilings), ids, fpd, tid, geo);
        }
    }

    #[test]
    fn independent_activities_use_general_role_and_compiled_name() {
        assert_disclosure(run(&positive(), HOST), false, false, false, GeoMode::Pass);
        for (activity, ids, fpd, tid, geo) in [
            (Activity::TransmitUfpd, true, true, false, GeoMode::Pass),
            (Activity::TransmitTid, false, false, true, GeoMode::Pass),
            (
                Activity::TransmitPreciseGeo,
                false,
                false,
                false,
                GeoMode::Coarsen,
            ),
        ] {
            let mut account = AccountConfig::default();
            let activity_value = serde_json::to_value(activity).expect("activity name");
            let activity_key = activity_value.as_str().expect("string activity name");
            account.privacy.allowactivities = serde_json::from_value(json!({
                (activity_key): {"rules": [{"allow": false, "condition": {
                    "componentType": ["general"], "componentName": [NAME]
                }}]}
            }))
            .expect("valid activity rules");
            let ctx = resolve(request(true), &account, &host(true), NoSale::default());
            assert!(!ctx.activity_allow(activity, Component::General(NAME)));
            assert!(ctx.activity_allow(activity, Component::General("fake_other")));
            assert!(ctx.activity_allow(activity, Component::Bidder(NAME)));
            assert!(ctx.activity_allow(activity, Component::Rtd(NAME)));
            assert_disclosure(run(&ctx, HOST), ids, fpd, tid, geo);
            assert_disclosure(
                run_for(&ctx, "fake_other", HOST),
                false,
                false,
                false,
                GeoMode::Pass,
            );

            let mut bidder_account = AccountConfig::default();
            bidder_account.privacy.allowactivities = serde_json::from_value(json!({
                (activity_key): {"rules": [{"allow": false, "condition": {
                    "componentType": ["bidder"], "componentName": [NAME]
                }}]}
            }))
            .expect("valid bidder-only activity rule");
            let bidder_ctx = resolve(
                request(true),
                &bidder_account,
                &host(true),
                NoSale::default(),
            );
            assert!(!bidder_ctx.activity_allow(activity, Component::Bidder(NAME)));
            assert!(bidder_ctx.activity_allow(activity, Component::General(NAME)));
            assert_disclosure(run(&bidder_ctx, HOST), false, false, false, GeoMode::Pass);
        }
    }

    #[test]
    fn bidder_fetch_activity_is_not_a_general_execution_gate() {
        let mut account = AccountConfig::default();
        account.privacy.allowactivities = serde_json::from_value(json!({
            "fetchBids": {"default": false}
        }))
        .expect("valid activity rules");
        let ctx = resolve(request(true), &account, &host(true), NoSale::default());
        assert!(!ctx.activity_allow(Activity::FetchBids, Component::General(NAME)));
        assert_disclosure(run(&ctx, HOST), false, false, false, GeoMode::Pass);
    }

    #[test]
    fn enforced_sf1_requires_user_optin_but_not_vendor_consent() {
        assert_disclosure(run(&positive(), HOST), false, false, false, GeoMode::Pass);
        let ctx = resolved(request(false), true);
        assert!(ctx.enforcement_active && ctx.consent_usable && ctx.sf1_enforced);
        assert!(
            !ctx.tcf
                .as_deref()
                .expect("usable consent")
                .special_feature_optins
                .contains(&1)
        );
        assert_disclosure(run(&ctx, HOST), false, false, false, GeoMode::Coarsen);
    }

    #[test]
    fn unusable_consent_denies_ids_and_enforced_sf1_exact_geo_only() {
        assert_disclosure(run(&positive(), HOST), false, false, false, GeoMode::Pass);
        for consent in [json!(null), json!("not-valid-consent")] {
            let mut req = request(true);
            req["user"]["consent"] = consent;
            let ctx = resolved(req, true);
            assert!(ctx.enforcement_active && ctx.sf1_enforced);
            assert!(!ctx.consent_usable && ctx.tcf.is_none());
            assert_disclosure(run(&ctx, HOST), true, false, false, GeoMode::Coarsen);
        }
    }

    #[test]
    fn unenforced_sf1_allows_exact_with_usable_or_unusable_consent() {
        let usable = resolved(request(false), false);
        assert!(usable.enforcement_active && usable.consent_usable && !usable.sf1_enforced);
        assert_disclosure(run(&usable, HOST), false, false, false, GeoMode::Pass);
        let mut req = request(false);
        req["user"]["consent"] = json!(null);
        let unusable = resolved(req, false);
        assert!(unusable.enforcement_active && !unusable.consent_usable && !unusable.sf1_enforced);
        assert_disclosure(run(&unusable, HOST), true, false, false, GeoMode::Pass);
    }

    #[test]
    fn out_of_scope_does_not_add_tcf_denials_or_bypass_independent_host_ceiling() {
        let mut req = request(false);
        req["regs"]["gdpr"] = json!(0_i32);
        req["user"]["consent"] = json!(null);
        let ctx = resolved(req, true);
        assert!(!ctx.enforcement_active);
        assert_disclosure(run(&ctx, HOST), false, false, false, GeoMode::Pass);
        assert_disclosure(
            run(
                &ctx,
                HostRestrictions {
                    allow_ids: false,
                    ..HOST
                },
            ),
            true,
            false,
            false,
            GeoMode::Pass,
        );
    }

    #[test]
    fn general_uses_pre_exemption_ccpa_including_wildcard_no_sale() {
        assert_disclosure(run(&positive(), HOST), false, false, false, GeoMode::Pass);
        for names in [Vec::new(), vec![NAME.to_owned()], vec!["*".to_owned()]] {
            let no_sale = NoSale::validate(&names, |name| name == NAME).expect("valid no-sale");
            let exempt = !names.is_empty();
            assert_eq!(no_sale.exempts(NAME), exempt);
            let mut req = request(true);
            req["regs"]["us_privacy"] = json!("1YYN");
            let ctx = resolve(req, &AccountConfig::default(), &host(true), no_sale);
            assert!(ctx.ccpa_should_enforce());
            assert_eq!(ctx.independent.no_sale.exempts(NAME), exempt);
            assert!(!ctx.independent.lmt && !ctx.independent.coppa);
            assert_disclosure(run(&ctx, HOST), true, false, false, GeoMode::Coarsen);
        }
    }

    #[test]
    fn lmt_is_independent_of_user_fpd_and_tids() {
        assert_disclosure(run(&positive(), HOST), false, false, false, GeoMode::Pass);
        let mut req = request(true);
        req["device"]["lmt"] = json!(1_i32);
        let ctx = resolved(req, true);
        assert!(ctx.independent.lmt);
        assert!(!ctx.ccpa_should_enforce() && !ctx.independent.coppa);
        assert_disclosure(run(&ctx, HOST), true, false, false, GeoMode::Coarsen);
    }

    #[test]
    fn coppa_removes_geo_parent_and_user_fpd_but_not_tids() {
        assert_disclosure(run(&positive(), HOST), false, false, false, GeoMode::Pass);
        let mut req = request(true);
        req["regs"]["coppa"] = json!(1_i32);
        let ctx = resolved(req, true);
        assert!(ctx.independent.coppa);
        assert!(!ctx.ccpa_should_enforce() && !ctx.independent.lmt);
        assert_disclosure(run(&ctx, HOST), true, true, false, GeoMode::RemoveAll);
        assert_disclosure(
            run(
                &ctx,
                HostRestrictions {
                    allow_precise_geo: false,
                    ..HOST
                },
            ),
            true,
            true,
            false,
            GeoMode::RemoveAll,
        );
    }

    // Literal domains are the oracle, not an invocation of the production mapper.
    const FACT_DOMAINS: [(GeneralFact, (bool, bool, bool, bool)); 10] = [
        (GeneralFact::UserKeywords, (false, true, false, false)),
        (GeneralFact::UserId, (true, false, false, false)),
        (GeneralFact::BuyerUid, (true, false, false, false)),
        (
            GeneralFact::DeviceAdvertisingId,
            (true, false, false, false),
        ),
        (GeneralFact::SourceTid, (false, false, true, false)),
        (GeneralFact::ImpressionTids, (false, false, true, false)),
        (GeneralFact::UserCoordinates, (false, false, false, true)),
        (GeneralFact::DeviceCoordinates, (false, false, false, true)),
        (GeneralFact::DeviceIpv4, (false, false, false, true)),
        (GeneralFact::DeviceIpv6, (false, false, false, true)),
    ];

    fn requirements(fact: GeneralFact, geo: bool) -> Vec<GeneralFactRequirement> {
        let mut requirements = Vec::new();
        for access in [GeneralFactAccess::Optional, GeneralFactAccess::Required] {
            if geo {
                for precision in [GeneralPrecision::Exact, GeneralPrecision::Coarse] {
                    requirements.push(GeneralFactRequirement {
                        fact,
                        access,
                        precision: Some(precision),
                    });
                }
            } else {
                requirements.push(GeneralFactRequirement {
                    fact,
                    access,
                    precision: None,
                });
            }
        }
        requirements
    }

    fn domains(reads: DerivedReadSet) -> (bool, bool, bool, bool) {
        (
            reads.ids(),
            reads.user_fpd(),
            reads.tids(),
            reads.exact_geo(),
        )
    }

    fn grants() -> RecipientGrants {
        // Neutral gate inputs only; this is not a recipient evaluator fixture.
        RecipientGrants {
            allow_work: true,
            allow_ids: true,
            allow_user_fpd: true,
            allow_tid: true,
            geo: GeoMode::Pass,
        }
    }

    fn access() -> DataAccess {
        DataAccess {
            ufpd: Access::Optional,
            precise_geo: Access::Optional,
            transaction_ids: Access::Optional,
        }
    }

    #[test]
    fn derived_read_set_covers_every_fact_requiredness_and_precision_without_values() {
        assert_eq!(
            domains(DerivedReadSet::from_requirements(&[])),
            (false, false, false, false)
        );
        for (fact, expected) in FACT_DOMAINS {
            for requirement in requirements(fact, expected.3) {
                let reads = DerivedReadSet::from_requirements(&[requirement]);
                assert_eq!(domains(reads), expected, "{requirement:?}");
            }
        }
    }

    #[test]
    fn derived_read_set_unions_every_stage_including_optional_absent_facts() {
        let stages = [
            vec![GeneralFactRequirement {
                fact: GeneralFact::UserId,
                access: GeneralFactAccess::Optional,
                precision: None,
            }],
            vec![GeneralFactRequirement {
                fact: GeneralFact::UserKeywords,
                access: GeneralFactAccess::Required,
                precision: None,
            }],
            vec![
                GeneralFactRequirement {
                    fact: GeneralFact::SourceTid,
                    access: GeneralFactAccess::Optional,
                    precision: None,
                },
                GeneralFactRequirement {
                    fact: GeneralFact::DeviceIpv6,
                    access: GeneralFactAccess::Optional,
                    precision: Some(GeneralPrecision::Coarse),
                },
            ],
        ];
        let reads = DerivedReadSet::from_requirements(stages.iter().flatten());
        assert_eq!(domains(reads), (true, true, true, true));
        assert!(derived_analytics_allowed(reads, &access(), &grants()));
        for denied in [
            RecipientGrants {
                allow_ids: false,
                ..grants()
            },
            RecipientGrants {
                allow_user_fpd: false,
                ..grants()
            },
            RecipientGrants {
                allow_tid: false,
                ..grants()
            },
            RecipientGrants {
                geo: GeoMode::Coarsen,
                ..grants()
            },
        ] {
            assert!(!derived_analytics_allowed(reads, &access(), &denied));
        }
    }

    #[test]
    fn recipient_grant_getters_preserve_independent_closed_domains() {
        for (work, ids, fpd, tid, geo) in [
            (true, true, true, true, GeoMode::Pass),
            (false, false, false, false, GeoMode::RemoveAll),
            (true, false, true, false, GeoMode::Coarsen),
        ] {
            let grants = RecipientGrants {
                allow_work: work,
                allow_ids: ids,
                allow_user_fpd: fpd,
                allow_tid: tid,
                geo,
            };
            assert_eq!(grants.allow_work(), work);
            assert_eq!(grants.allow_ids(), ids);
            assert_eq!(grants.allow_user_fpd(), fpd);
            assert_eq!(grants.allow_tid(), tid);
            assert_eq!(grants.geo(), geo);
        }
    }

    #[test]
    fn derived_gate_requires_each_fact_declaration_and_its_independent_grant() {
        for (fact, (ids, fpd, tid, geo)) in FACT_DOMAINS {
            for requirement in requirements(fact, geo) {
                let reads = DerivedReadSet::from_requirements(&[requirement]);
                for declaration in [Access::Optional, Access::Required] {
                    let mut declared = access();
                    if ids || fpd {
                        declared.ufpd = declaration;
                    }
                    if tid {
                        declared.transaction_ids = declaration;
                    }
                    if geo {
                        declared.precise_geo = declaration;
                    }
                    assert!(
                        derived_analytics_allowed(reads, &declared, &grants()),
                        "authorized positive: {requirement:?} {declaration:?}"
                    );
                    assert!(!derived_analytics_allowed(
                        reads,
                        &declared,
                        &RecipientGrants {
                            allow_work: false,
                            ..grants()
                        }
                    ));
                    assert_eq!(
                        derived_analytics_allowed(
                            reads,
                            &declared,
                            &RecipientGrants {
                                allow_ids: false,
                                ..grants()
                            }
                        ),
                        !ids && !matches!(declared.ufpd, Access::Required)
                    );
                    assert_eq!(
                        derived_analytics_allowed(
                            reads,
                            &declared,
                            &RecipientGrants {
                                allow_user_fpd: false,
                                ..grants()
                            }
                        ),
                        !fpd && !matches!(declared.ufpd, Access::Required)
                    );
                    assert_eq!(
                        derived_analytics_allowed(
                            reads,
                            &declared,
                            &RecipientGrants {
                                allow_tid: false,
                                ..grants()
                            }
                        ),
                        !tid
                    );
                    for mode in [GeoMode::Coarsen, GeoMode::RemoveAll] {
                        assert_eq!(
                            derived_analytics_allowed(
                                reads,
                                &declared,
                                &RecipientGrants {
                                    geo: mode,
                                    ..grants()
                                }
                            ),
                            !geo
                        );
                    }
                    let mut omitted_ufpd = access();
                    omitted_ufpd.ufpd = Access::Omit;
                    assert_eq!(
                        derived_analytics_allowed(reads, &omitted_ufpd, &grants()),
                        !ids && !fpd
                    );
                    let mut omitted_tid = access();
                    omitted_tid.transaction_ids = Access::Omit;
                    assert_eq!(
                        derived_analytics_allowed(reads, &omitted_tid, &grants()),
                        !tid
                    );
                    let mut omitted_geo = access();
                    omitted_geo.precise_geo = Access::Omit;
                    assert_eq!(
                        derived_analytics_allowed(reads, &omitted_geo, &grants()),
                        !geo
                    );
                }
            }
        }
    }

    #[test]
    fn ordinary_work_and_required_ufpd_remain_independent_without_reader_domains() {
        let reads = DerivedReadSet::from_requirements(&[]);
        let omitted = DataAccess::default();
        assert!(derived_analytics_allowed(reads, &omitted, &grants()));
        assert!(!derived_analytics_allowed(
            reads,
            &omitted,
            &RecipientGrants {
                allow_work: false,
                ..grants()
            }
        ));
        let required = DataAccess {
            ufpd: Access::Required,
            ..DataAccess::default()
        };
        assert!(derived_analytics_allowed(reads, &required, &grants()));
        assert!(!derived_analytics_allowed(
            reads,
            &required,
            &RecipientGrants {
                allow_ids: false,
                ..grants()
            }
        ));
        assert!(!derived_analytics_allowed(
            reads,
            &required,
            &RecipientGrants {
                allow_user_fpd: false,
                ..grants()
            }
        ));
        let required_tid = DataAccess {
            transaction_ids: Access::Required,
            ..DataAccess::default()
        };
        assert!(derived_analytics_allowed(reads, &required_tid, &grants()));
        assert!(!derived_analytics_allowed(
            reads,
            &required_tid,
            &RecipientGrants {
                allow_tid: false,
                ..grants()
            }
        ));
        let required_geo = DataAccess {
            precise_geo: Access::Required,
            ..DataAccess::default()
        };
        for mode in [GeoMode::Coarsen, GeoMode::RemoveAll] {
            assert!(derived_analytics_allowed(reads, &required_geo, &grants()));
            assert!(!derived_analytics_allowed(
                reads,
                &required_geo,
                &RecipientGrants {
                    geo: mode,
                    ..grants()
                }
            ));
        }
    }
}
