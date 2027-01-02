//! Ordinary module recipient authorization uses the original resolved context.

use super::{GeoMode, RecipientGrants};
use crate::gvl::Vendor;
use crate::purposes::{
    EnforceFlags, consent_established, effective_publisher_restriction, li_established,
};
use crate::resolve::SPECIAL_FEATURE_GEO;
use crate::{Activity, Component, HostRestrictions, PrivacyContext};
use auctioneer_config_data::modules::RecipientRequirements;

const ENFORCED: EnforceFlags = EnforceFlags {
    enforce_purpose: true,
    enforce_vendors: true,
};

/// Fixed refusal categories; no configuration or protected values are retained.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum RecipientUnavailable {
    #[error("module recipient requirements invalid")]
    Requirements,
    #[error("module recipient role invalid")]
    Role,
    #[error("module recipient host ceiling unavailable")]
    HostCeiling,
    #[error("module recipient regulatory authority unavailable")]
    Regulatory,
}

pub(super) fn evaluate(
    context: &PrivacyContext,
    component: Component<'_>,
    requirements: &RecipientRequirements<'_>,
    host: Option<HostRestrictions>,
) -> Result<RecipientGrants, RecipientUnavailable> {
    if !requirements.is_valid() {
        return Err(RecipientUnavailable::Requirements);
    }
    let activity = match component {
        Component::Rtd(_) => Activity::EnrichUfpd,
        Component::Analytics(_) => Activity::ReportAnalytics,
        Component::Bidder(_) | Component::General(_) => return Err(RecipientUnavailable::Role),
    };
    let ceilings = host.ok_or(RecipientUnavailable::HostCeiling)?;
    let vendor = if context.enforcement_active {
        let authority = context
            .gvl
            .vendor(requirements.vendor_id)
            .ok_or(RecipientUnavailable::Regulatory)?;
        if authority.is_deleted_at(context.authorization_now) {
            return Err(RecipientUnavailable::Regulatory);
        }
        if !legal_basis(context, requirements, authority)? {
            return Ok(denied());
        }
        Some(authority)
    } else {
        None
    };
    if !ceilings.allow_fetch || !context.activity_allow(activity, component) {
        return Ok(denied());
    }
    let us_opt_out = context.module_us_opt_out();
    let allow_user_fpd = !us_opt_out
        && !context.independent.coppa
        && ceilings.allow_user_fpd
        && context.activity_allow(Activity::TransmitUfpd, component);
    let geo = if context.independent.coppa {
        GeoMode::RemoveAll
    } else if us_opt_out
        || context.independent.lmt
        || !ceilings.allow_precise_geo
        || !context.activity_allow(Activity::TransmitPreciseGeo, component)
        || !exact_geo_authorized(context, requirements, vendor)
    {
        GeoMode::Coarsen
    } else {
        GeoMode::Pass
    };
    Ok(RecipientGrants {
        allow_work: true,
        allow_ids: allow_user_fpd
            && ceilings.allow_ids
            && !context.independent.lmt
            && ids_authorized(context, requirements, vendor),
        allow_user_fpd,
        allow_tid: ceilings.allow_tid && context.activity_allow(Activity::TransmitTid, component),
        geo,
    })
}

fn legal_basis(
    context: &PrivacyContext,
    requirements: &RecipientRequirements<'_>,
    vendor: &Vendor,
) -> Result<bool, RecipientUnavailable> {
    if !context.consent_usable {
        return Err(RecipientUnavailable::Regulatory);
    }
    let tcf = context
        .tcf
        .as_deref()
        .ok_or(RecipientUnavailable::Regulatory)?;
    // Required bases reuse the shared legs, not bidder-name exceptions or
    // basic-enforcement downgrades. Publisher restrictions stay in those legs.
    for (is_li, purposes) in [
        (false, requirements.purposes),
        (true, requirements.legitimate_interests),
    ] {
        for purpose in purposes {
            let restriction = effective_publisher_restriction(
                context.tcf.as_ref(),
                *purpose,
                requirements.vendor_id,
            );
            let established = if is_li {
                li_established(
                    tcf,
                    vendor,
                    *purpose,
                    requirements.vendor_id,
                    ENFORCED,
                    restriction,
                )
            } else {
                consent_established(
                    tcf,
                    vendor,
                    *purpose,
                    requirements.vendor_id,
                    ENFORCED,
                    restriction,
                )
            };
            if !established {
                return Ok(false);
            }
        }
    }
    // SF1 controls exact geo separately; other declared features gate work.
    Ok(requirements.special_features.iter().all(|feature| {
        *feature == SPECIAL_FEATURE_GEO
            || (vendor.special_features.contains(feature)
                && tcf.special_feature_optins.contains(feature))
    }))
}

fn ids_authorized(
    context: &PrivacyContext,
    requirements: &RecipientRequirements<'_>,
    vendor: Option<&Vendor>,
) -> bool {
    if !context.enforcement_active {
        return true;
    }
    if !context.consent_usable {
        return false;
    }
    let (Some(tcf), Some(authority)) = (context.tcf.as_deref(), vendor) else {
        return false;
    };
    (2_u8..=10).any(|purpose| {
        let restriction =
            effective_publisher_restriction(context.tcf.as_ref(), purpose, requirements.vendor_id);
        consent_established(
            tcf,
            authority,
            purpose,
            requirements.vendor_id,
            ENFORCED,
            restriction,
        ) || li_established(
            tcf,
            authority,
            purpose,
            requirements.vendor_id,
            ENFORCED,
            restriction,
        )
    })
}

fn exact_geo_authorized(
    context: &PrivacyContext,
    requirements: &RecipientRequirements<'_>,
    vendor: Option<&Vendor>,
) -> bool {
    !context.enforcement_active
        || !context.sf1_enforced
        || (requirements.special_features.contains(&SPECIAL_FEATURE_GEO)
            && vendor
                .is_some_and(|authority| authority.special_features.contains(&SPECIAL_FEATURE_GEO))
            && context
                .tcf
                .as_deref()
                .is_some_and(|tcf| tcf.special_feature_optins.contains(&SPECIAL_FEATURE_GEO)))
}

const fn denied() -> RecipientGrants {
    RecipientGrants {
        allow_work: false,
        allow_ids: false,
        allow_user_fpd: false,
        allow_tid: false,
        geo: GeoMode::RemoveAll,
    }
}

#[cfg(test)]
mod tests {
    use super::{GeoMode, RecipientGrants, RecipientUnavailable};
    use crate::test_support::tc_encode::{
        CoreSpec, PubRestrictionSpec, RangeEntrySpec, VendorSectionSpec, encode_core,
        valid_core_spec, with_minimal_dv,
    };
    use crate::testkit::{POLICY_VERSION, VendorSpec, enforcing_host, resolve_request};
    use crate::{Activity, Component, HostRestrictions, PrivacyContext, ccpa::NoSale};
    use auctioneer_config_data::modules::RecipientRequirements;
    use auctioneer_config_data::types::{AccountConfig, HostConfig, TriState};
    use auctioneer_openrtb::types::bid_request::BidRequest;
    use serde_json::json;

    const HOST: HostRestrictions = HostRestrictions {
        allow_fetch: true,
        allow_ids: true,
        allow_precise_geo: true,
        allow_user_fpd: true,
        allow_tid: true,
    };

    const fn requirements() -> RecipientRequirements<'static> {
        RecipientRequirements {
            vendor_id: 8,
            purposes: &[1],
            legitimate_interests: &[],
            special_features: &[1],
        }
    }

    const fn recipients() -> [Component<'static>; 2] {
        [
            Component::Rtd("fake_enrichment_recipient"),
            Component::Analytics("fake_analytics_recipient"),
        ]
    }

    fn inputs() -> (CoreSpec, VendorSpec) {
        let mut core = valid_core_spec();
        core.tcf_policy_version = POLICY_VERSION;
        core.vendor_list_version = 42;
        core.purposes_consent = vec![1, 2, 4];
        core.special_feature_optins = vec![1];
        core.vendor_consent = VendorSectionSpec::Bitfield {
            max_vendor_id: 8,
            set: vec![8],
        };
        let mut vendor = VendorSpec::consenting(8, &[1, 2, 4]);
        vendor.special_features = vec![1];
        (core, vendor)
    }

    fn request(core: &CoreSpec) -> BidRequest {
        serde_json::from_value(json!({
            "id": "fake_recipient_request", "site": {},
            "regs": {"gdpr": 1, "coppa": 0, "us_privacy": "1YNN"},
            "device": {"lmt": 0},
            "user": {"consent": with_minimal_dv(&encode_core(core))}
        }))
        .expect("valid encoded request fixture")
    }

    fn context(
        core: &CoreSpec,
        vendor: VendorSpec,
        account: &AccountConfig,
        host: &HostConfig,
    ) -> PrivacyContext {
        resolve_request(
            &request(core),
            account,
            host,
            NoSale::default(),
            core.vendor_list_version,
            &[vendor],
        )
    }

    fn positive() -> PrivacyContext {
        let (core, vendor) = inputs();
        let context = context(
            &core,
            vendor,
            &AccountConfig::default(),
            &enforcing_host(true),
        );
        assert!(context.enforcement_active && context.consent_usable && context.sf1_enforced);
        let tcf = context.tcf.as_deref().expect("real usable consent");
        assert!(tcf.vendor_consent.contains(8));
        assert!(tcf.purposes_consent.contains(&1));
        assert!(tcf.special_feature_optins.contains(&1));
        let declared = context.gvl.vendor(8).expect("resolved declared recipient");
        assert!(declared.purposes.contains(&1));
        assert!(declared.special_features.contains(&1));
        assert!(
            !context.ccpa_should_enforce()
                && !context.independent.lmt
                && !context.independent.coppa
        );
        context
    }

    fn grants(
        context: &PrivacyContext,
        component: Component<'_>,
        host: HostRestrictions,
    ) -> RecipientGrants {
        context
            .recipient_decision(component, &requirements(), Some(host))
            .expect("evaluable recipient and explicit host ceiling")
    }

    fn assert_grants(actual: RecipientGrants, expected: (bool, bool, bool, bool, GeoMode)) {
        assert_eq!(
            (
                actual.allow_work(),
                actual.allow_ids(),
                actual.allow_user_fpd(),
                actual.allow_tid(),
                actual.geo()
            ),
            expected
        );
    }

    #[test]
    fn recipient_work_requires_real_vendor_consent_even_without_activity_rules() {
        let allowed = positive();
        assert!(allowed.activities.is_empty());
        let (mut core, vendor) = inputs();
        core.vendor_consent = VendorSectionSpec::Bitfield {
            max_vendor_id: 8,
            set: Vec::new(),
        };
        let refused = context(
            &core,
            vendor,
            &AccountConfig::default(),
            &enforcing_host(true),
        );
        assert!(refused.consent_usable && refused.activities.is_empty());
        assert!(!refused.tcf.as_deref().unwrap().vendor_consent.contains(8));
        for component in recipients() {
            assert_grants(
                grants(&allowed, component, HOST),
                (true, true, true, true, GeoMode::Pass),
            );
            assert_grants(
                grants(&refused, component, HOST),
                (false, false, false, false, GeoMode::RemoveAll),
            );
        }
    }

    #[test]
    fn recipient_host_fetch_is_an_independent_work_gate_for_both_roles() {
        let allowed = positive();
        for component in recipients() {
            assert_grants(
                grants(&allowed, component, HOST),
                (true, true, true, true, GeoMode::Pass),
            );
            assert_grants(
                grants(
                    &allowed,
                    component,
                    HostRestrictions {
                        allow_fetch: false,
                        ..HOST
                    },
                ),
                (false, false, false, false, GeoMode::RemoveAll),
            );
            assert_eq!(
                allowed.recipient_decision(component, &requirements(), None),
                Err(RecipientUnavailable::HostCeiling)
            );
        }
    }

    #[test]
    fn recipient_data_ceilings_do_not_cross_authorize_domains() {
        let allowed = positive();
        for component in recipients() {
            for (host, expected) in [
                (
                    HostRestrictions {
                        allow_ids: false,
                        ..HOST
                    },
                    (true, false, true, true, GeoMode::Pass),
                ),
                (
                    HostRestrictions {
                        allow_user_fpd: false,
                        ..HOST
                    },
                    (true, false, false, true, GeoMode::Pass),
                ),
                (
                    HostRestrictions {
                        allow_tid: false,
                        ..HOST
                    },
                    (true, true, true, false, GeoMode::Pass),
                ),
                (
                    HostRestrictions {
                        allow_precise_geo: false,
                        ..HOST
                    },
                    (true, true, true, true, GeoMode::Coarsen),
                ),
            ] {
                assert_grants(grants(&allowed, component, host), expected);
            }
        }
    }

    #[test]
    fn recipient_purpose_one_only_preserves_other_grants_but_withholds_ids() {
        let allowed = positive();
        let (mut core, mut vendor) = inputs();
        assert_eq!(core.purposes_consent, [1, 2, 4]);
        assert_eq!(vendor.purposes, [1, 2, 4]);
        core.purposes_consent = vec![1];
        vendor.purposes = vec![1];
        let restricted = context(
            &core,
            vendor,
            &AccountConfig::default(),
            &enforcing_host(true),
        );
        assert!(restricted.enforcement_active && restricted.consent_usable);
        let tcf = restricted.tcf.as_deref().unwrap();
        assert_eq!(
            tcf.purposes_consent.iter().copied().collect::<Vec<_>>(),
            [1]
        );
        assert!(tcf.purposes_li_transparency.is_empty());
        let declared = restricted.gvl.vendor(8).unwrap();
        assert_eq!(declared.purposes.iter().copied().collect::<Vec<_>>(), [1]);
        assert!(declared.leg_int_purposes.is_empty());
        for component in recipients() {
            assert_grants(
                grants(&allowed, component, HOST),
                (true, true, true, true, GeoMode::Pass),
            );
            assert_grants(
                grants(&restricted, component, HOST),
                (true, false, true, true, GeoMode::Pass),
            );
        }
    }

    #[test]
    fn recipient_ids_require_matching_user_and_gvl_purpose_two_through_ten() {
        let mut policy = enforcing_host(true);
        for purpose in 2_u8..=10 {
            let flags = policy.gdpr.tcf2.purposes.get_mut(&purpose).unwrap();
            flags.enforce_purpose = TriState::Disabled;
            flags.enforce_vendors = TriState::Disabled;
        }
        for purpose in 2_u8..=10 {
            for (user_grant, gvl_grant, expected_ids) in [
                (true, true, true),
                (false, true, false),
                (true, false, false),
            ] {
                let (mut core, mut vendor) = inputs();
                core.purposes_consent = vec![1, purpose];
                vendor.purposes = vec![1, purpose];
                assert!(core.purposes_consent.contains(&purpose));
                assert!(vendor.purposes.contains(&purpose));
                if !user_grant {
                    core.purposes_consent.retain(|id| *id != purpose);
                }
                if !gvl_grant {
                    vendor.purposes.retain(|id| *id != purpose);
                }
                let resolved = context(&core, vendor, &AccountConfig::default(), &policy);
                assert!(resolved.enforcement_active && resolved.consent_usable);
                assert_eq!(
                    resolved
                        .tcf
                        .as_deref()
                        .unwrap()
                        .purposes_consent
                        .contains(&purpose),
                    user_grant
                );
                assert_eq!(
                    resolved.gvl.vendor(8).unwrap().purposes.contains(&purpose),
                    gvl_grant
                );
                for component in recipients() {
                    assert_grants(
                        grants(&resolved, component, HOST),
                        (true, expected_ids, true, true, GeoMode::Pass),
                    );
                }
            }
        }
    }

    #[test]
    fn recipient_ids_require_matching_legitimate_interest_user_and_vendor_basis() {
        for missing in [None, Some("user"), Some("vendor"), Some("declaration")] {
            let (mut core, mut vendor) = inputs();
            core.purposes_consent = vec![1];
            vendor.purposes = vec![1];
            core.purposes_li_transparency = vec![7];
            core.vendor_li = VendorSectionSpec::Bitfield {
                max_vendor_id: 8,
                set: vec![8],
            };
            vendor.leg_int_purposes = vec![7];
            assert!(core.purposes_li_transparency.contains(&7));
            assert!(vendor.leg_int_purposes.contains(&7));
            match missing {
                Some("user") => core.purposes_li_transparency.clear(),
                Some("vendor") => {
                    core.vendor_li = VendorSectionSpec::Bitfield {
                        max_vendor_id: 8,
                        set: Vec::new(),
                    };
                }
                Some("declaration") => vendor.leg_int_purposes.clear(),
                None => {}
                _ => panic!("closed identifier basis fixture"),
            }
            let resolved = context(
                &core,
                vendor,
                &AccountConfig::default(),
                &enforcing_host(true),
            );
            assert!(resolved.enforcement_active && resolved.consent_usable);
            let tcf = resolved.tcf.as_deref().unwrap();
            assert_eq!(
                tcf.purposes_li_transparency.contains(&7),
                missing != Some("user")
            );
            assert_eq!(tcf.vendor_li.contains(8), missing != Some("vendor"));
            assert_eq!(
                resolved
                    .gvl
                    .vendor(8)
                    .unwrap()
                    .leg_int_purposes
                    .contains(&7),
                missing != Some("declaration")
            );
            for component in recipients() {
                assert_grants(
                    grants(&resolved, component, HOST),
                    (true, missing.is_none(), true, true, GeoMode::Pass),
                );
            }
        }
    }

    #[test]
    fn recipient_ids_cannot_use_bidder_only_purpose_bypasses() {
        for basic in [false, true] {
            let (mut core, mut vendor) = inputs();
            core.purposes_consent = vec![1];
            vendor.purposes = vec![1];
            let names = vec![
                "fake_enrichment_recipient".to_owned(),
                "fake_analytics_recipient".to_owned(),
            ];
            let mut account = AccountConfig::default();
            let mut policy = enforcing_host(true);
            if basic {
                account.gdpr.basic_enforcement_vendors = names.clone();
                core.purposes_consent.push(2);
            } else {
                for purpose in 2_u8..=10 {
                    policy
                        .gdpr
                        .tcf2
                        .purposes
                        .get_mut(&purpose)
                        .unwrap()
                        .vendor_exceptions = names.clone();
                }
            }
            let restricted = context(&core, vendor, &account, &policy);
            assert!(restricted.enforcement_active && restricted.consent_usable);
            assert_eq!(restricted.gvl.vendor(8).unwrap().purposes.len(), 1);
            for name in &names {
                assert_eq!(restricted.basic_enforcement_vendors.contains(name), basic);
                assert_eq!(
                    restricted.per_purpose_effective[&2]
                        .vendor_exceptions
                        .contains(name),
                    !basic
                );
            }
            for component in recipients() {
                assert_grants(
                    grants(&restricted, component, HOST),
                    (true, false, true, true, GeoMode::Pass),
                );
            }
        }
    }

    #[test]
    fn recipient_work_requires_user_optin_for_declared_sf2() {
        let required = RecipientRequirements {
            special_features: &[1, 2],
            ..requirements()
        };
        assert!(required.is_valid());
        for opted_in in [true, false] {
            let (mut core, mut vendor) = inputs();
            core.special_feature_optins.push(2);
            vendor.special_features.push(2);
            assert!(core.special_feature_optins.contains(&2));
            if !opted_in {
                core.special_feature_optins.retain(|id| *id != 2);
            }
            let resolved = context(
                &core,
                vendor,
                &AccountConfig::default(),
                &enforcing_host(true),
            );
            assert!(
                resolved.enforcement_active && resolved.consent_usable && resolved.sf1_enforced
            );
            assert_eq!(
                resolved
                    .tcf
                    .as_deref()
                    .unwrap()
                    .special_feature_optins
                    .contains(&2),
                opted_in
            );
            assert!(
                resolved
                    .tcf
                    .as_deref()
                    .unwrap()
                    .special_feature_optins
                    .contains(&1)
            );
            assert!(
                resolved
                    .gvl
                    .vendor(8)
                    .unwrap()
                    .special_features
                    .contains(&2)
            );
            for component in recipients() {
                let actual = resolved
                    .recipient_decision(component, &required, Some(HOST))
                    .unwrap();
                if opted_in {
                    assert_grants(actual, (true, true, true, true, GeoMode::Pass));
                } else {
                    assert_grants(actual, (false, false, false, false, GeoMode::RemoveAll));
                }
            }
        }
    }

    #[test]
    fn recipient_work_requires_gvl_declaration_for_declared_sf2() {
        let required = RecipientRequirements {
            special_features: &[1, 2],
            ..requirements()
        };
        assert!(required.is_valid());
        for declared in [true, false] {
            let (mut core, mut vendor) = inputs();
            core.special_feature_optins.push(2);
            vendor.special_features.push(2);
            assert!(vendor.special_features.contains(&2));
            if !declared {
                vendor.special_features.retain(|id| *id != 2);
            }
            let resolved = context(
                &core,
                vendor,
                &AccountConfig::default(),
                &enforcing_host(true),
            );
            assert!(
                resolved.enforcement_active && resolved.consent_usable && resolved.sf1_enforced
            );
            assert!(
                resolved
                    .tcf
                    .as_deref()
                    .unwrap()
                    .special_feature_optins
                    .contains(&2)
            );
            assert_eq!(
                resolved
                    .gvl
                    .vendor(8)
                    .unwrap()
                    .special_features
                    .contains(&2),
                declared
            );
            assert!(
                resolved
                    .gvl
                    .vendor(8)
                    .unwrap()
                    .special_features
                    .contains(&1)
            );
            for component in recipients() {
                let actual = resolved
                    .recipient_decision(component, &required, Some(HOST))
                    .unwrap();
                if declared {
                    assert_grants(actual, (true, true, true, true, GeoMode::Pass));
                } else {
                    assert_grants(actual, (false, false, false, false, GeoMode::RemoveAll));
                }
            }
        }
    }

    #[test]
    fn recipient_exact_geo_requires_declared_sf1() {
        let allowed = positive();
        assert_eq!(requirements().special_features, &[1]);
        let undeclared = RecipientRequirements {
            special_features: &[],
            ..requirements()
        };
        for component in recipients() {
            assert_grants(
                grants(&allowed, component, HOST),
                (true, true, true, true, GeoMode::Pass),
            );
            let result = allowed
                .recipient_decision(component, &undeclared, Some(HOST))
                .unwrap();
            assert_grants(result, (true, true, true, true, GeoMode::Coarsen));
        }
    }

    #[test]
    fn recipient_exact_geo_requires_user_sf1_optin() {
        let allowed = positive();
        let (mut core, vendor) = inputs();
        assert_eq!(core.special_feature_optins, [1]);
        core.special_feature_optins.clear();
        let refused = context(
            &core,
            vendor,
            &AccountConfig::default(),
            &enforcing_host(true),
        );
        assert!(refused.consent_usable && refused.sf1_enforced);
        assert!(
            refused
                .tcf
                .as_deref()
                .unwrap()
                .special_feature_optins
                .is_empty()
        );
        assert!(refused.gvl.vendor(8).unwrap().special_features.contains(&1));
        for component in recipients() {
            assert_grants(
                grants(&allowed, component, HOST),
                (true, true, true, true, GeoMode::Pass),
            );
            assert_grants(
                grants(&refused, component, HOST),
                (true, true, true, true, GeoMode::Coarsen),
            );
        }
    }

    #[test]
    fn recipient_exact_geo_requires_gvl_sf1() {
        let allowed = positive();
        let (core, mut vendor) = inputs();
        assert_eq!(vendor.special_features, [1]);
        vendor.special_features.clear();
        let refused = context(
            &core,
            vendor,
            &AccountConfig::default(),
            &enforcing_host(true),
        );
        assert!(refused.consent_usable && refused.sf1_enforced);
        assert!(
            refused
                .tcf
                .as_deref()
                .unwrap()
                .special_feature_optins
                .contains(&1)
        );
        assert!(refused.gvl.vendor(8).unwrap().special_features.is_empty());
        for component in recipients() {
            assert_grants(
                grants(&allowed, component, HOST),
                (true, true, true, true, GeoMode::Pass),
            );
            assert_grants(
                grants(&refused, component, HOST),
                (true, true, true, true, GeoMode::Coarsen),
            );
        }
    }

    #[test]
    fn recipient_work_requires_every_declared_purpose_and_gvl_basis() {
        let required = RecipientRequirements {
            purposes: &[1, 4],
            ..requirements()
        };
        let allowed = positive();
        for component in recipients() {
            assert_grants(
                allowed
                    .recipient_decision(component, &required, Some(HOST))
                    .unwrap(),
                (true, true, true, true, GeoMode::Pass),
            );
        }
        for remove_from_user in [false, true] {
            let (mut core, mut vendor) = inputs();
            assert!(core.purposes_consent.contains(&4) && vendor.purposes.contains(&4));
            if remove_from_user {
                core.purposes_consent.retain(|id| *id != 4);
            } else {
                vendor.purposes.retain(|id| *id != 4);
            }
            let refused = context(
                &core,
                vendor,
                &AccountConfig::default(),
                &enforcing_host(true),
            );
            for component in recipients() {
                assert_grants(
                    refused
                        .recipient_decision(component, &required, Some(HOST))
                        .unwrap(),
                    (false, false, false, false, GeoMode::RemoveAll),
                );
            }
        }
    }

    #[test]
    fn recipient_legitimate_interest_requires_its_own_user_and_vendor_bits() {
        let required = RecipientRequirements {
            legitimate_interests: &[7],
            ..requirements()
        };
        for missing in [None, Some("user"), Some("vendor")] {
            let (mut core, mut vendor) = inputs();
            core.purposes_consent.push(7);
            core.purposes_li_transparency = vec![7];
            core.vendor_li = VendorSectionSpec::Bitfield {
                max_vendor_id: 8,
                set: vec![8],
            };
            assert!(!vendor.purposes.contains(&7));
            vendor.leg_int_purposes = vec![7];
            if missing == Some("user") {
                core.purposes_li_transparency.clear();
            }
            if missing == Some("vendor") {
                core.vendor_li = VendorSectionSpec::Bitfield {
                    max_vendor_id: 8,
                    set: Vec::new(),
                };
            }
            let resolved = context(
                &core,
                vendor,
                &AccountConfig::default(),
                &enforcing_host(true),
            );
            assert!(
                resolved
                    .tcf
                    .as_deref()
                    .unwrap()
                    .purposes_consent
                    .contains(&7)
            );
            for component in recipients() {
                let actual = resolved
                    .recipient_decision(component, &required, Some(HOST))
                    .unwrap();
                if missing.is_none() {
                    assert_grants(actual, (true, true, true, true, GeoMode::Pass));
                } else {
                    assert_grants(actual, (false, false, false, false, GeoMode::RemoveAll));
                }
            }
        }
    }

    #[test]
    fn recipient_publisher_restrictions_cannot_be_bypassed_by_declared_basis() {
        let allowed = positive();
        for component in recipients() {
            assert_grants(
                grants(&allowed, component, HOST),
                (true, true, true, true, GeoMode::Pass),
            );
        }
        for restriction_types in [&[0][..], &[2][..], &[1, 2][..]] {
            let (mut core, vendor) = inputs();
            core.pub_restrictions = restriction_types
                .iter()
                .map(|kind| PubRestrictionSpec {
                    purpose_id: 1,
                    restriction_type: *kind,
                    entries: vec![RangeEntrySpec::Single(8)],
                })
                .collect();
            let refused = context(
                &core,
                vendor,
                &AccountConfig::default(),
                &enforcing_host(true),
            );
            assert!(refused.consent_usable);
            assert!(refused.tcf.as_deref().unwrap().vendor_consent.contains(8));
            for component in recipients() {
                assert_grants(
                    grants(&refused, component, HOST),
                    (false, false, false, false, GeoMode::RemoveAll),
                );
            }
        }
    }

    #[test]
    fn recipient_activity_rules_match_the_actual_non_bidder_role() {
        let allowed = positive();
        for (activity, kind, name, selected) in [
            (
                Activity::EnrichUfpd,
                "rtd",
                "fake_enrichment_recipient",
                Component::Rtd("fake_enrichment_recipient"),
            ),
            (
                Activity::ReportAnalytics,
                "analytics",
                "fake_analytics_recipient",
                Component::Analytics("fake_analytics_recipient"),
            ),
        ] {
            let mut account = AccountConfig::default();
            let wire_activity = serde_json::to_value(activity).unwrap();
            let activity_key = wire_activity.as_str().unwrap();
            account.privacy.allowactivities = serde_json::from_value(json!({
                (activity_key): {"rules": [{"allow": false, "condition": {
                    "componentType": [kind], "componentName": [name]
                }}]}
            }))
            .unwrap();
            let (core, vendor) = inputs();
            let refused = context(&core, vendor, &account, &enforcing_host(true));
            assert!(!refused.activity_allow(activity, selected));
            assert!(refused.activity_allow(activity, Component::Bidder(name)));
            assert_grants(
                grants(&allowed, selected, HOST),
                (true, true, true, true, GeoMode::Pass),
            );
            for component in recipients() {
                if component == selected {
                    assert_grants(
                        grants(&refused, component, HOST),
                        (false, false, false, false, GeoMode::RemoveAll),
                    );
                } else {
                    assert_grants(
                        grants(&refused, component, HOST),
                        (true, true, true, true, GeoMode::Pass),
                    );
                }
            }
        }
    }

    #[test]
    fn recipient_work_cannot_use_bidder_only_consent_bypasses() {
        let (mut core, vendor) = inputs();
        core.vendor_consent = VendorSectionSpec::Bitfield {
            max_vendor_id: 8,
            set: Vec::new(),
        };
        let mut account = AccountConfig::default();
        account.gdpr.basic_enforcement_vendors = vec![
            "fake_enrichment_recipient".into(),
            "fake_analytics_recipient".into(),
        ];
        let mut policy = enforcing_host(true);
        policy
            .gdpr
            .tcf2
            .purposes
            .get_mut(&1)
            .unwrap()
            .vendor_exceptions = account.gdpr.basic_enforcement_vendors.clone();
        let refused = context(&core, vendor, &account, &policy);
        assert!(refused.consent_usable);
        assert!(!refused.tcf.as_deref().unwrap().vendor_consent.contains(8));
        for component in recipients() {
            assert_grants(
                grants(&refused, component, HOST),
                (false, false, false, false, GeoMode::RemoveAll),
            );
        }
    }

    #[test]
    fn recipient_unavailable_identity_and_unsupported_role_never_mint_grants() {
        let allowed = positive();
        for component in recipients() {
            for invalid in [
                RecipientRequirements {
                    vendor_id: 0,
                    ..requirements()
                },
                RecipientRequirements {
                    purposes: &[],
                    ..requirements()
                },
            ] {
                assert_eq!(
                    allowed.recipient_decision(component, &invalid, Some(HOST)),
                    Err(RecipientUnavailable::Requirements)
                );
            }
            let absent = RecipientRequirements {
                vendor_id: 9,
                ..requirements()
            };
            assert!(allowed.gvl.vendor(9).is_none());
            assert_eq!(
                allowed.recipient_decision(component, &absent, Some(HOST)),
                Err(RecipientUnavailable::Regulatory)
            );
        }
        for component in [
            Component::General("fake_local"),
            Component::Bidder("fake_bidder"),
        ] {
            assert_eq!(
                allowed.recipient_decision(component, &requirements(), Some(HOST)),
                Err(RecipientUnavailable::Role)
            );
        }
    }

    #[test]
    fn recipient_deleted_vendor_is_unevaluable_even_with_real_user_consent() {
        let (core, mut vendor) = inputs();
        vendor.deleted_date = Some("2026-08-28T00:00:00Z");
        let refused = context(
            &core,
            vendor,
            &AccountConfig::default(),
            &enforcing_host(true),
        );
        assert!(
            refused.consent_usable && refused.tcf.as_deref().unwrap().vendor_consent.contains(8)
        );
        assert!(
            refused
                .gvl
                .vendor(8)
                .unwrap()
                .is_deleted_at(refused.authorization_now)
        );
        for component in recipients() {
            assert_eq!(
                refused.recipient_decision(component, &requirements(), Some(HOST)),
                Err(RecipientUnavailable::Regulatory)
            );
        }
    }

    #[test]
    fn recipient_transmission_activities_withhold_only_their_own_domains() {
        let allowed = positive();
        for (activity, expected) in [
            (
                Activity::TransmitUfpd,
                (true, false, false, true, GeoMode::Pass),
            ),
            (
                Activity::TransmitTid,
                (true, true, true, false, GeoMode::Pass),
            ),
            (
                Activity::TransmitPreciseGeo,
                (true, true, true, true, GeoMode::Coarsen),
            ),
        ] {
            for (kind, name, selected) in [
                ("rtd", "fake_enrichment_recipient", recipients()[0]),
                ("analytics", "fake_analytics_recipient", recipients()[1]),
            ] {
                let wire_activity = serde_json::to_value(activity).unwrap();
                let activity_key = wire_activity.as_str().unwrap();
                let mut account = AccountConfig::default();
                account.privacy.allowactivities = serde_json::from_value(json!({
                    (activity_key): {"rules": [{"allow": false, "condition": {
                        "componentType": [kind], "componentName": [name]
                    }}]}
                }))
                .unwrap();
                let (core, vendor) = inputs();
                let restricted = context(&core, vendor, &account, &enforcing_host(true));
                assert!(!restricted.activity_allow(activity, selected));
                assert!(restricted.activity_allow(activity, Component::Bidder(name)));
                assert_grants(
                    grants(&allowed, selected, HOST),
                    (true, true, true, true, GeoMode::Pass),
                );
                assert_grants(grants(&restricted, selected, HOST), expected);
                for other in recipients()
                    .into_iter()
                    .filter(|candidate| *candidate != selected)
                {
                    assert_grants(
                        grants(&restricted, other, HOST),
                        (true, true, true, true, GeoMode::Pass),
                    );
                }
            }
        }
    }

    #[test]
    fn recipient_independent_policies_survive_bidder_no_sale_exemptions() {
        let allowed = positive();
        for (policy, expected) in [
            ("ccpa", (true, false, false, true, GeoMode::Coarsen)),
            ("lmt", (true, false, true, true, GeoMode::Coarsen)),
            ("coppa", (true, false, false, true, GeoMode::RemoveAll)),
        ] {
            let (core, vendor) = inputs();
            let mut wire = request(&core);
            assert_eq!(wire.regs.as_ref().unwrap().coppa, Some(0_i32));
            assert_eq!(wire.device.as_ref().unwrap().lmt, Some(0_i32));
            match policy {
                "ccpa" => wire.regs.as_mut().unwrap().us_privacy = Some("1YYN".into()),
                "lmt" => wire.device.as_mut().unwrap().lmt = Some(1_i32),
                "coppa" => wire.regs.as_mut().unwrap().coppa = Some(1_i32),
                _ => panic!("closed policy fixture"),
            }
            let no_sale = NoSale::validate(&["*".into()], |_| true).unwrap();
            assert!(no_sale.exempts("fake_bidder"));
            let restricted = resolve_request(
                &wire,
                &AccountConfig::default(),
                &enforcing_host(true),
                no_sale,
                core.vendor_list_version,
                &[vendor],
            );
            assert_eq!(restricted.ccpa_should_enforce(), policy == "ccpa");
            assert_eq!(restricted.independent.lmt, policy == "lmt");
            assert_eq!(restricted.independent.coppa, policy == "coppa");
            assert!(
                !restricted
                    .bidder_decision("fake_bidder", "fake_bidder")
                    .ccpa
            );
            for component in recipients() {
                assert_grants(
                    grants(&allowed, component, HOST),
                    (true, true, true, true, GeoMode::Pass),
                );
                assert_grants(grants(&restricted, component, HOST), expected);
            }
        }
    }

    #[test]
    fn recipient_sf1_permission_uses_the_resolved_enforcement_scope() {
        let (mut core, _) = inputs();
        core.special_feature_optins.clear();
        for enforced in [false, true] {
            let (_, vendor) = inputs();
            let resolved = context(
                &core,
                vendor,
                &AccountConfig::default(),
                &enforcing_host(enforced),
            );
            assert!(resolved.enforcement_active && resolved.consent_usable);
            assert_eq!(resolved.sf1_enforced, enforced);
            assert!(
                resolved
                    .tcf
                    .as_deref()
                    .unwrap()
                    .special_feature_optins
                    .is_empty()
            );
            for component in recipients() {
                let actual = grants(&resolved, component, HOST);
                assert!(actual.allow_work() && actual.allow_ids());
                assert_eq!(
                    actual.geo(),
                    if enforced {
                        GeoMode::Coarsen
                    } else {
                        GeoMode::Pass
                    }
                );
            }
        }
    }

    #[test]
    fn recipient_sf1_vendor_exceptions_cannot_restore_exact_geo_under_enforcement() {
        for missing in [None, Some("user"), Some("declaration")] {
            let (mut core, mut vendor) = inputs();
            assert!(core.special_feature_optins.contains(&1));
            assert!(vendor.special_features.contains(&1));
            if missing == Some("user") {
                core.special_feature_optins.clear();
            }
            if missing == Some("declaration") {
                vendor.special_features.clear();
            }
            let mut policy = enforcing_host(true);
            policy
                .gdpr
                .tcf2
                .special_features
                .get_mut(&1)
                .unwrap()
                .vendor_exceptions = vec![
                "fake_enrichment_recipient".into(),
                "fake_analytics_recipient".into(),
            ];
            let resolved = context(&core, vendor, &AccountConfig::default(), &policy);
            assert!(
                resolved.enforcement_active && resolved.consent_usable && resolved.sf1_enforced
            );
            assert_eq!(
                resolved
                    .tcf
                    .as_deref()
                    .unwrap()
                    .special_feature_optins
                    .contains(&1),
                missing != Some("user")
            );
            assert_eq!(
                resolved
                    .gvl
                    .vendor(8)
                    .unwrap()
                    .special_features
                    .contains(&1),
                missing != Some("declaration")
            );
            assert_eq!(
                resolved.sf1_effective.as_ref().unwrap().vendor_exceptions,
                ["fake_enrichment_recipient", "fake_analytics_recipient"]
            );
            for component in recipients() {
                assert_grants(
                    grants(&resolved, component, HOST),
                    (
                        true,
                        true,
                        true,
                        true,
                        if missing.is_none() {
                            GeoMode::Pass
                        } else {
                            GeoMode::Coarsen
                        },
                    ),
                );
            }
        }
    }

    #[test]
    fn recipient_unusable_consent_cannot_inherit_out_of_scope_permissions() {
        let (core, vendor) = inputs();
        let mut absent = request(&core);
        assert!(absent.user.as_ref().unwrap().consent.is_some());
        absent.user.as_mut().unwrap().consent = None;
        let unavailable = resolve_request(
            &absent,
            &AccountConfig::default(),
            &enforcing_host(true),
            NoSale::default(),
            core.vendor_list_version,
            &[vendor],
        );
        assert!(unavailable.enforcement_active && !unavailable.consent_usable);
        assert!(unavailable.gvl.vendor(8).is_none());
        absent.regs.as_mut().unwrap().gdpr = Some(0_i32);
        let (_, scoped_vendor) = inputs();
        let out_of_scope = resolve_request(
            &absent,
            &AccountConfig::default(),
            &enforcing_host(true),
            NoSale::default(),
            core.vendor_list_version,
            &[scoped_vendor],
        );
        assert!(!out_of_scope.enforcement_active);
        for component in recipients() {
            assert_eq!(
                unavailable.recipient_decision(component, &requirements(), Some(HOST)),
                Err(RecipientUnavailable::Regulatory)
            );
            assert_grants(
                grants(&out_of_scope, component, HOST),
                (true, true, true, true, GeoMode::Pass),
            );
        }
    }
}
