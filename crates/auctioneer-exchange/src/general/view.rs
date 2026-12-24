//! Select canonical protected slots before copying; authorization is supplied.

use crate::scrub::decision::Disclosure;
use auctioneer_config_data::modules::GeneralFactRequirement;
use auctioneer_config_data::types::IpKeepBits;
use auctioneer_openrtb::types::{bid_request::BidRequest, imp::Imp};
use auctioneer_privacy::module_decision::GeneralDisclosure;
use auctioneer_provider::general::{GeneralData, GeneralError, ImpressionTid};

struct ScopedImpression<'a> {
    original_index: usize,
    impression: &'a Imp,
}

struct ViewInput<'request, 'scope> {
    request: &'request BidRequest,
    impressions: &'scope [ScopedImpression<'request>],
}

fn build_data<'request, 'view>(
    ViewInput {
        request: _request,
        impressions: _impressions,
    }: ViewInput<'request, '_>,
    _requirements: &[GeneralFactRequirement],
    _local: GeneralDisclosure,
    _receiver: Option<Disclosure>,
    _keep_bits: IpKeepBits,
    _tids: &'view mut Vec<ImpressionTid<'request>>,
) -> Result<GeneralData<'view>, GeneralError>
where
    'request: 'view,
{
    Err(GeneralError::MissingRequiredFact)
}

#[cfg(test)]
mod tests {
    use super::{ScopedImpression, ViewInput, build_data};
    use crate::scrub::ScrubDecisions;
    use crate::scrub::decision::{Disclosure, GeoMode};
    use auctioneer_config_data::modules::{
        GeneralFact, GeneralFactAccess, GeneralFactRequirement, GeneralPrecision,
    };
    use auctioneer_config_data::types::{AccountConfig, HostConfig, IpKeepBits};
    use auctioneer_openrtb::types::bid_request::BidRequest;
    use auctioneer_privacy::gcl::Gcl;
    use auctioneer_privacy::gvl::GvlStore;
    use auctioneer_privacy::module_decision::{GeneralDecision, GeneralDisclosure};
    use auctioneer_privacy::{HostRestrictions, PrivacyContext, ResolveOptions};
    use auctioneer_provider::general::{GeneralData, GeneralError, Precision};
    use serde_json::{Value, json};
    use std::net::{Ipv4Addr, Ipv6Addr};
    use std::ptr;
    use time::OffsetDateTime;

    const KEEP: IpKeepBits = IpKeepBits { v4: 24, v6: 56 };
    const HOST: HostRestrictions = HostRestrictions {
        allow_fetch: true,
        allow_ids: true,
        allow_precise_geo: true,
        allow_user_fpd: true,
        allow_tid: true,
    };
    const FACTS: [GeneralFact; 10] = [
        GeneralFact::UserKeywords,
        GeneralFact::UserId,
        GeneralFact::BuyerUid,
        GeneralFact::DeviceAdvertisingId,
        GeneralFact::UserCoordinates,
        GeneralFact::DeviceCoordinates,
        GeneralFact::DeviceIpv4,
        GeneralFact::DeviceIpv6,
        GeneralFact::SourceTid,
        GeneralFact::ImpressionTids,
    ];

    fn raw_request() -> Value {
        json!({
            "id": "fake_request", "site": {}, "regs": {"gdpr": 0_i32},
            "user": {"id": "fake_user", "buyeruid": "fake_buyer", "keywords": "fake_keywords",
                "geo": {"lat": 51.501_f64, "lon": -0.121_f64},
                "ext": {"id": "fake_shadow_user", "buyeruid": "fake_shadow_buyer"}},
            "device": {"ifa": "fake_ifa", "ip": "192.0.2.129", "ipv6": "2001:db8:1234:5678::1",
                "geo": {"lat": 40.711_f64, "lon": -74.009_f64}},
            "source": {"tid": "fake_source_tid", "ext": {"tid": "fake_shadow_source_tid"}},
            "imp": [
                {"id": "fake_imp_a", "banner": {"w": 300_i32, "h": 250_i32}, "ext": {"tid": "fake_tid_a"}},
                {"id": "fake_imp_b", "banner": {"w": 320_i32, "h": 50_i32}, "ext": {"tid": "fake_tid_b"}}
            ]
        })
    }

    fn request() -> BidRequest {
        serde_json::from_value(raw_request()).expect("valid canonical view fixture")
    }

    fn scope(req: &BidRequest) -> [ScopedImpression<'_>; 2] {
        assert_eq!(req.imp.len(), 2);
        let scoped = [
            ScopedImpression {
                original_index: 7,
                impression: &req.imp[1],
            },
            ScopedImpression {
                original_index: 2,
                impression: &req.imp[0],
            },
        ];
        assert_eq!(scoped[0].original_index, 7);
        assert_eq!(scoped[0].impression.id, "fake_imp_b");
        assert_eq!(scoped[1].original_index, 2);
        assert_eq!(scoped[1].impression.id, "fake_imp_a");
        scoped
    }

    fn local(req: &BidRequest, ceilings: HostRestrictions) -> GeneralDisclosure {
        let mut host = HostConfig::default();
        host.gdpr.enabled = false;
        let context = PrivacyContext::resolve(
            req,
            &AccountConfig::default(),
            &host,
            &GvlStore::for_test(Vec::new()),
            &Gcl::for_test(Vec::new(), OffsetDateTime::UNIX_EPOCH),
            OffsetDateTime::UNIX_EPOCH,
            ResolveOptions::default(),
        )
        .unwrap()
        .context;
        match context
            .general_decision("fake_general_view", Some(ceilings))
            .unwrap()
        {
            GeneralDecision::Run(disclosure) => disclosure,
            GeneralDecision::HostSkipped => panic!("view fixture explicitly permits execution"),
        }
    }

    fn requirement(fact: GeneralFact, access: GeneralFactAccess) -> GeneralFactRequirement {
        GeneralFactRequirement {
            fact,
            access,
            precision: match fact {
                GeneralFact::UserCoordinates
                | GeneralFact::DeviceCoordinates
                | GeneralFact::DeviceIpv4
                | GeneralFact::DeviceIpv6 => Some(GeneralPrecision::Exact),
                _ => None,
            },
        }
    }

    fn requirements(access: GeneralFactAccess) -> Vec<GeneralFactRequirement> {
        FACTS
            .into_iter()
            .map(|fact| requirement(fact, access))
            .collect()
    }

    fn receiver() -> Disclosure {
        Disclosure::resolve(
            ScrubDecisions {
                pass_id: true,
                pass_geo: true,
                transmit_ufpd: true,
                transmit_precise_geo: true,
                transmit_tid: true,
                ccpa: false,
                lmt: false,
                coppa: false,
            },
            KEEP,
        )
    }

    fn admitted(result: Result<GeneralData<'_>, GeneralError>) -> GeneralData<'_> {
        match result {
            Ok(data) => data,
            Err(error) => panic!("authorized positive view refused: {error:?}"),
        }
    }

    fn present(data: &GeneralData<'_>) -> [bool; 10] {
        [
            data.user_keywords.is_some(),
            data.user_id.is_some(),
            data.buyer_uid.is_some(),
            data.device_advertising_id.is_some(),
            data.user_coordinates.is_some(),
            data.device_coordinates.is_some(),
            data.device_ipv4.is_some(),
            data.device_ipv6.is_some(),
            data.source_tid.is_some(),
            !data.impression_tids.is_empty(),
        ]
    }

    #[test]
    fn declared_canonical_strings_are_borrowed_without_rewriting_input() {
        let req = request();
        let before = serde_json::to_value(&req).unwrap();
        let scoped = scope(&req);
        let mut tids = Vec::with_capacity(2);
        let data = admitted(build_data(
            ViewInput {
                request: &req,
                impressions: &scoped,
            },
            &requirements(GeneralFactAccess::Optional),
            local(&req, HOST),
            None,
            KEEP,
            &mut tids,
        ));
        for (actual, expected) in [
            (
                data.user_keywords,
                req.user.as_ref().unwrap().keywords.as_deref(),
            ),
            (data.user_id, req.user.as_ref().unwrap().id.as_deref()),
            (
                data.buyer_uid,
                req.user.as_ref().unwrap().buyeruid.as_deref(),
            ),
            (
                data.device_advertising_id,
                req.device.as_ref().unwrap().ifa.as_deref(),
            ),
            (data.source_tid, req.source.as_ref().unwrap().tid.as_deref()),
        ] {
            let canonical = expected.expect("canonical source is independently present");
            assert_eq!(actual, Some(canonical));
            assert!(ptr::eq(
                ptr::from_ref(actual.unwrap()),
                ptr::from_ref(canonical)
            ));
        }
        assert_eq!(present(&data), [true; 10]);
        assert_eq!(serde_json::to_value(&req).unwrap(), before);
    }

    #[test]
    fn declarations_select_exactly_one_of_ten_present_canonical_facts() {
        let req = request();
        let scoped = scope(&req);
        for (index, fact) in FACTS.into_iter().enumerate() {
            let mut tids = Vec::with_capacity(2);
            let data = admitted(build_data(
                ViewInput {
                    request: &req,
                    impressions: &scoped,
                },
                &[requirement(fact, GeneralFactAccess::Optional)],
                local(&req, HOST),
                None,
                KEEP,
                &mut tids,
            ));
            let mut expected = [false; 10];
            expected[index] = true;
            assert_eq!(present(&data), expected, "{fact:?}");
        }
        let mut tids = Vec::new();
        let data = admitted(build_data(
            ViewInput {
                request: &req,
                impressions: &scoped,
            },
            &[],
            local(&req, HOST),
            None,
            KEEP,
            &mut tids,
        ));
        assert_eq!(present(&data), [false; 10]);
    }

    #[test]
    fn required_strings_refuse_missing_empty_and_denied_slots_not_shadow_values() {
        for (fact, pointer) in [
            (GeneralFact::UserKeywords, "/user/keywords"),
            (GeneralFact::UserId, "/user/id"),
            (GeneralFact::BuyerUid, "/user/buyeruid"),
            (GeneralFact::DeviceAdvertisingId, "/device/ifa"),
            (GeneralFact::SourceTid, "/source/tid"),
        ] {
            let positive_request = request();
            let positive_scope = scope(&positive_request);
            let mut positive_tids = Vec::new();
            admitted(build_data(
                ViewInput {
                    request: &positive_request,
                    impressions: &positive_scope,
                },
                &[requirement(fact, GeneralFactAccess::Required)],
                local(&positive_request, HOST),
                None,
                KEEP,
                &mut positive_tids,
            ));
            for replacement in [Value::Null, json!("")] {
                let mut raw = raw_request();
                assert!(
                    raw.pointer(pointer)
                        .unwrap()
                        .as_str()
                        .is_some_and(|value| !value.is_empty())
                );
                *raw.pointer_mut(pointer).unwrap() = replacement;
                let negative_request: BidRequest = serde_json::from_value(raw).unwrap();
                let negative_scope = scope(&negative_request);
                let mut negative_tids = Vec::new();
                assert!(
                    matches!(
                        build_data(
                            ViewInput {
                                request: &negative_request,
                                impressions: &negative_scope
                            },
                            &[requirement(fact, GeneralFactAccess::Required)],
                            local(&negative_request, HOST),
                            None,
                            KEEP,
                            &mut negative_tids
                        ),
                        Err(GeneralError::MissingRequiredFact)
                    ),
                    "{fact:?}"
                );
                assert_missing_optional_string(&negative_request, fact);
            }
            let denied = match fact {
                GeneralFact::UserKeywords => HostRestrictions {
                    allow_user_fpd: false,
                    ..HOST
                },
                GeneralFact::SourceTid => HostRestrictions {
                    allow_tid: false,
                    ..HOST
                },
                _ => HostRestrictions {
                    allow_ids: false,
                    ..HOST
                },
            };
            let mut denied_tids = Vec::new();
            assert!(
                matches!(
                    build_data(
                        ViewInput {
                            request: &positive_request,
                            impressions: &positive_scope
                        },
                        &[requirement(fact, GeneralFactAccess::Required)],
                        local(&positive_request, denied),
                        None,
                        KEEP,
                        &mut denied_tids
                    ),
                    Err(GeneralError::MissingRequiredFact)
                ),
                "{fact:?}"
            );
        }
    }

    fn assert_missing_optional_string(req: &BidRequest, fact: GeneralFact) {
        let scoped = scope(req);
        let mut tids = Vec::new();
        let data = admitted(build_data(
            ViewInput {
                request: req,
                impressions: &scoped,
            },
            &[requirement(fact, GeneralFactAccess::Optional)],
            local(req, HOST),
            None,
            KEEP,
            &mut tids,
        ));
        assert_eq!(present(&data), [false; 10], "{fact:?}");
    }

    #[test]
    fn denied_optional_strings_are_omitted_without_suppressing_permitted_siblings() {
        let req = request();
        let scoped = scope(&req);
        for (ceilings, expected) in [
            (
                HostRestrictions {
                    allow_ids: false,
                    ..HOST
                },
                [
                    true, false, false, false, true, true, true, true, true, true,
                ],
            ),
            (
                HostRestrictions {
                    allow_user_fpd: false,
                    ..HOST
                },
                [
                    false, false, false, false, true, true, true, true, true, true,
                ],
            ),
            (
                HostRestrictions {
                    allow_tid: false,
                    ..HOST
                },
                [true, true, true, true, true, true, true, true, false, false],
            ),
        ] {
            let mut tids = Vec::with_capacity(2);
            let data = admitted(build_data(
                ViewInput {
                    request: &req,
                    impressions: &scoped,
                },
                &requirements(GeneralFactAccess::Optional),
                local(&req, ceilings),
                None,
                KEEP,
                &mut tids,
            ));
            assert_eq!(present(&data), expected);
        }
    }

    fn with_bad_coordinates(
        req: &mut BidRequest,
        fact: GeneralFact,
        latitude: Option<f64>,
        longitude: Option<f64>,
    ) {
        let geo = match fact {
            GeneralFact::UserCoordinates => req.user.as_mut().unwrap().geo.as_mut().unwrap(),
            GeneralFact::DeviceCoordinates => req.device.as_mut().unwrap().geo.as_mut().unwrap(),
            _ => panic!("coordinate fixture fact"),
        };
        assert!(geo.lat.is_some() && geo.lon.is_some());
        geo.lat = latitude;
        geo.lon = longitude;
    }

    #[test]
    fn coordinate_presence_finiteness_and_ranges_gate_only_the_affected_fact() {
        for fact in [GeneralFact::UserCoordinates, GeneralFact::DeviceCoordinates] {
            for (latitude, longitude) in [
                (None, Some(0.0_f64)),
                (Some(0.0_f64), None),
                (Some(f64::NAN), Some(0.0_f64)),
                (Some(0.0_f64), Some(f64::INFINITY)),
                (Some(90.01_f64), Some(0.0_f64)),
                (Some(0.0_f64), Some(-180.01_f64)),
            ] {
                let mut req = request();
                with_bad_coordinates(&mut req, fact, latitude, longitude);
                let scoped = scope(&req);
                let mut required_tids = Vec::new();
                assert!(matches!(
                    build_data(
                        ViewInput {
                            request: &req,
                            impressions: &scoped
                        },
                        &[requirement(fact, GeneralFactAccess::Required)],
                        local(&req, HOST),
                        None,
                        KEEP,
                        &mut required_tids
                    ),
                    Err(GeneralError::MissingRequiredFact)
                ));
                let mut optional_tids = Vec::new();
                let data = admitted(build_data(
                    ViewInput {
                        request: &req,
                        impressions: &scoped,
                    },
                    &[
                        requirement(fact, GeneralFactAccess::Optional),
                        requirement(GeneralFact::UserId, GeneralFactAccess::Required),
                    ],
                    local(&req, HOST),
                    None,
                    KEEP,
                    &mut optional_tids,
                ));
                assert!(data.user_coordinates.is_none() && data.device_coordinates.is_none());
                assert_eq!(data.user_id, Some("fake_user"));
            }
        }
    }

    #[test]
    fn receiver_disclosure_intersects_local_grants_without_value_based_upgrades() {
        let req = request();
        let scoped = scope(&req);
        for (effective, expected) in [
            (receiver(), [true; 10]),
            (
                Disclosure {
                    deny_ids: true,
                    ..receiver()
                },
                [
                    true, false, false, false, true, true, true, true, true, true,
                ],
            ),
            (
                Disclosure {
                    deny_user_fpd: true,
                    ..receiver()
                },
                [false, true, true, true, true, true, true, true, true, true],
            ),
            (
                Disclosure {
                    deny_tid: true,
                    ..receiver()
                },
                [true, true, true, true, true, true, true, true, false, false],
            ),
        ] {
            let mut tids = Vec::with_capacity(2);
            let data = admitted(build_data(
                ViewInput {
                    request: &req,
                    impressions: &scoped,
                },
                &requirements(GeneralFactAccess::Optional),
                local(&req, HOST),
                Some(effective),
                KEEP,
                &mut tids,
            ));
            assert_eq!(present(&data), expected);
        }
        for (ceilings, expected) in [
            (
                HostRestrictions {
                    allow_ids: false,
                    ..HOST
                },
                [
                    true, false, false, false, true, true, true, true, true, true,
                ],
            ),
            (
                HostRestrictions {
                    allow_user_fpd: false,
                    ..HOST
                },
                [
                    false, false, false, false, true, true, true, true, true, true,
                ],
            ),
            (
                HostRestrictions {
                    allow_tid: false,
                    ..HOST
                },
                [true, true, true, true, true, true, true, true, false, false],
            ),
        ] {
            let mut tids = Vec::with_capacity(2);
            let data = admitted(build_data(
                ViewInput {
                    request: &req,
                    impressions: &scoped,
                },
                &requirements(GeneralFactAccess::Optional),
                local(&req, ceilings),
                Some(receiver()),
                KEEP,
                &mut tids,
            ));
            assert_eq!(present(&data), expected);
        }
    }

    #[test]
    fn unchanged_coarsened_coordinates_and_ip_never_satisfy_required_exact() {
        let mut req = request();
        let geo = req.user.as_mut().unwrap().geo.as_mut().unwrap();
        geo.lat = Some(51.5_f64);
        geo.lon = Some(-0.12_f64);
        req.device.as_mut().unwrap().ip = Some("192.0.2.0".to_owned());
        assert_eq!(
            req.user
                .as_ref()
                .unwrap()
                .geo
                .as_ref()
                .unwrap()
                .lat
                .unwrap()
                .to_bits(),
            51.5_f64.to_bits()
        );
        assert_eq!(
            req.device.as_ref().unwrap().ip.as_deref(),
            Some("192.0.2.0")
        );
        let scoped = scope(&req);
        let coarsened = HostRestrictions {
            allow_precise_geo: false,
            ..HOST
        };
        for fact in [GeneralFact::UserCoordinates, GeneralFact::DeviceIpv4] {
            let mut tids = Vec::new();
            assert!(matches!(
                build_data(
                    ViewInput {
                        request: &req,
                        impressions: &scoped
                    },
                    &[requirement(fact, GeneralFactAccess::Required)],
                    local(&req, coarsened),
                    None,
                    KEEP,
                    &mut tids
                ),
                Err(GeneralError::MissingRequiredFact)
            ));
        }
        let mut tids = Vec::new();
        let data = admitted(build_data(
            ViewInput {
                request: &req,
                impressions: &scoped,
            },
            &[
                requirement(GeneralFact::UserCoordinates, GeneralFactAccess::Optional),
                requirement(GeneralFact::DeviceIpv4, GeneralFactAccess::Optional),
            ],
            local(&req, coarsened),
            None,
            KEEP,
            &mut tids,
        ));
        let coordinates = data.user_coordinates.unwrap();
        assert_eq!(coordinates.precision, Precision::Coarse);
        assert_eq!(coordinates.latitude.to_bits(), 51.5_f64.to_bits());
        assert_eq!(coordinates.longitude.to_bits(), (-0.12_f64).to_bits());
        let ip = data.device_ipv4.unwrap();
        assert_eq!(ip.precision, Precision::Coarse);
        assert_eq!(ip.address, Ipv4Addr::new(192, 0, 2, 0));
        assert_eq!(ip.keep_bits, 24);
    }

    #[test]
    fn receiver_coarsening_is_retained_even_when_local_permission_is_exact() {
        let mut req = request();
        req.device.as_mut().unwrap().ip = Some("192.0.2.0".to_owned());
        assert_eq!(
            req.device.as_ref().unwrap().ip.as_deref(),
            Some("192.0.2.0")
        );
        let scoped = scope(&req);
        let mut receiver_required_tids = Vec::new();
        assert!(matches!(
            build_data(
                ViewInput {
                    request: &req,
                    impressions: &scoped
                },
                &[requirement(
                    GeneralFact::DeviceIpv4,
                    GeneralFactAccess::Required
                )],
                local(&req, HOST),
                Some(Disclosure {
                    geo: GeoMode::Coarsen,
                    ..receiver()
                }),
                KEEP,
                &mut receiver_required_tids
            ),
            Err(GeneralError::MissingRequiredFact)
        ));
        let mut receiver_optional_tids = Vec::new();
        let receiver_data = admitted(build_data(
            ViewInput {
                request: &req,
                impressions: &scoped,
            },
            &[requirement(
                GeneralFact::DeviceIpv4,
                GeneralFactAccess::Optional,
            )],
            local(&req, HOST),
            Some(Disclosure {
                geo: GeoMode::Coarsen,
                ..receiver()
            }),
            KEEP,
            &mut receiver_optional_tids,
        ));
        let receiver_ip = receiver_data.device_ipv4.unwrap();
        assert_eq!(receiver_ip.precision, Precision::Coarse);
        assert_eq!(receiver_ip.address, Ipv4Addr::new(192, 0, 2, 0));
        let coarsened = HostRestrictions {
            allow_precise_geo: false,
            ..HOST
        };
        let mut local_required_tids = Vec::new();
        assert!(matches!(
            build_data(
                ViewInput {
                    request: &req,
                    impressions: &scoped
                },
                &[requirement(
                    GeneralFact::DeviceIpv4,
                    GeneralFactAccess::Required
                )],
                local(&req, coarsened),
                Some(receiver()),
                KEEP,
                &mut local_required_tids,
            ),
            Err(GeneralError::MissingRequiredFact)
        ));
        let mut local_optional_tids = Vec::new();
        let local_data = admitted(build_data(
            ViewInput {
                request: &req,
                impressions: &scoped,
            },
            &[requirement(
                GeneralFact::DeviceIpv4,
                GeneralFactAccess::Optional,
            )],
            local(&req, coarsened),
            Some(receiver()),
            KEEP,
            &mut local_optional_tids,
        ));
        let local_ip = local_data.device_ipv4.unwrap();
        assert_eq!(local_ip.precision, Precision::Coarse);
        assert_eq!(local_ip.address, Ipv4Addr::new(192, 0, 2, 0));
    }

    #[test]
    fn coarse_declarations_force_the_shared_transform_under_exact_permission() {
        let req = request();
        let scoped = scope(&req);
        let mut declared = [
            requirement(GeneralFact::UserCoordinates, GeneralFactAccess::Required),
            requirement(GeneralFact::DeviceCoordinates, GeneralFactAccess::Required),
            requirement(GeneralFact::DeviceIpv4, GeneralFactAccess::Required),
            requirement(GeneralFact::DeviceIpv6, GeneralFactAccess::Required),
        ];
        for entry in &mut declared {
            entry.precision = Some(GeneralPrecision::Coarse);
        }
        let mut tids = Vec::new();
        let data = admitted(build_data(
            ViewInput {
                request: &req,
                impressions: &scoped,
            },
            &declared,
            local(&req, HOST),
            None,
            KEEP,
            &mut tids,
        ));
        let coordinates = data.user_coordinates.unwrap();
        assert_eq!(coordinates.precision, Precision::Coarse);
        assert_eq!(coordinates.latitude.to_bits(), 51.5_f64.to_bits());
        assert_eq!(coordinates.longitude.to_bits(), (-0.12_f64).to_bits());
        let ip = data.device_ipv4.unwrap();
        assert_eq!(ip.precision, Precision::Coarse);
        assert_eq!(ip.address, Ipv4Addr::new(192, 0, 2, 0));
        assert_eq!(ip.keep_bits, 24);
        let device_coordinates = data.device_coordinates.unwrap();
        assert_eq!(device_coordinates.precision, Precision::Coarse);
        assert_eq!(device_coordinates.latitude.to_bits(), 40.71_f64.to_bits());
        assert_eq!(
            device_coordinates.longitude.to_bits(),
            (-74.01_f64).to_bits()
        );
        let ipv6 = data.device_ipv6.unwrap();
        assert_eq!(ipv6.precision, Precision::Coarse);
        assert_eq!(
            ipv6.address,
            Ipv6Addr::new(0x2001, 0x0db8, 0x1234, 0x5600, 0, 0, 0, 0)
        );
        assert_eq!(ipv6.keep_bits, 56);
    }

    #[test]
    fn malformed_missing_and_empty_ip_values_reject_required_and_omit_optional() {
        for (fact, pointer, malformed) in [
            (GeneralFact::DeviceIpv4, "/device/ip", "999.1.2.3"),
            (GeneralFact::DeviceIpv6, "/device/ipv6", "2001:db8::gg"),
        ] {
            for replacement in [Value::Null, json!(""), json!(malformed)] {
                let mut raw = raw_request();
                assert!(
                    raw.pointer(pointer)
                        .unwrap()
                        .as_str()
                        .is_some_and(|value| !value.is_empty())
                );
                *raw.pointer_mut(pointer).unwrap() = replacement;
                let req: BidRequest = serde_json::from_value(raw).unwrap();
                let scoped = scope(&req);
                let mut tids = Vec::new();
                assert!(matches!(
                    build_data(
                        ViewInput {
                            request: &req,
                            impressions: &scoped
                        },
                        &[requirement(fact, GeneralFactAccess::Required)],
                        local(&req, HOST),
                        None,
                        KEEP,
                        &mut tids,
                    ),
                    Err(GeneralError::MissingRequiredFact)
                ));
                assert_missing_optional_string(&req, fact);
            }
        }
    }

    #[test]
    fn coordinate_range_endpoints_remain_valid_exact_pairs() {
        for fact in [GeneralFact::UserCoordinates, GeneralFact::DeviceCoordinates] {
            for (latitude, longitude) in [
                (-90.0_f64, -180.0_f64),
                (-90.0_f64, 180.0_f64),
                (90.0_f64, -180.0_f64),
                (90.0_f64, 180.0_f64),
            ] {
                let mut req = request();
                with_bad_coordinates(&mut req, fact, Some(latitude), Some(longitude));
                let scoped = scope(&req);
                let mut tids = Vec::new();
                let data = admitted(build_data(
                    ViewInput {
                        request: &req,
                        impressions: &scoped,
                    },
                    &[requirement(fact, GeneralFactAccess::Required)],
                    local(&req, HOST),
                    None,
                    KEEP,
                    &mut tids,
                ));
                let coordinates = match fact {
                    GeneralFact::UserCoordinates => data.user_coordinates.unwrap(),
                    GeneralFact::DeviceCoordinates => data.device_coordinates.unwrap(),
                    _ => panic!("coordinate fixture fact"),
                };
                assert_eq!(coordinates.latitude.to_bits(), latitude.to_bits());
                assert_eq!(coordinates.longitude.to_bits(), longitude.to_bits());
                assert_eq!(coordinates.precision, Precision::Exact);
            }
        }
    }

    #[test]
    fn receiver_geo_intersection_preserves_parent_removal_and_ip_masking() {
        for (coppa, precise, receiver_geo, expected_coordinates, expected_ip) in [
            (
                false,
                true,
                GeoMode::Pass,
                Some(Precision::Exact),
                Precision::Exact,
            ),
            (
                false,
                true,
                GeoMode::Coarsen,
                Some(Precision::Coarse),
                Precision::Coarse,
            ),
            (false, true, GeoMode::RemoveAll, None, Precision::Coarse),
            (
                false,
                false,
                GeoMode::Pass,
                Some(Precision::Coarse),
                Precision::Coarse,
            ),
            (
                false,
                false,
                GeoMode::Coarsen,
                Some(Precision::Coarse),
                Precision::Coarse,
            ),
            (false, false, GeoMode::RemoveAll, None, Precision::Coarse),
            (true, true, GeoMode::Pass, None, Precision::Coarse),
            (true, true, GeoMode::Coarsen, None, Precision::Coarse),
            (true, true, GeoMode::RemoveAll, None, Precision::Coarse),
        ] {
            let mut req = request();
            req.regs.as_mut().unwrap().coppa = Some(i32::from(coppa));
            assert!(req.user.as_ref().unwrap().geo.is_some());
            assert!(req.device.as_ref().unwrap().geo.is_some());
            let scoped = scope(&req);
            let mut tids = Vec::with_capacity(2);
            let data = admitted(build_data(
                ViewInput {
                    request: &req,
                    impressions: &scoped,
                },
                &requirements(GeneralFactAccess::Optional),
                local(
                    &req,
                    HostRestrictions {
                        allow_precise_geo: precise,
                        ..HOST
                    },
                ),
                Some(Disclosure {
                    geo: receiver_geo,
                    ..receiver()
                }),
                KEEP,
                &mut tids,
            ));
            assert_eq!(
                data.user_coordinates.as_ref().map(|value| value.precision),
                expected_coordinates
            );
            assert_eq!(
                data.device_coordinates
                    .as_ref()
                    .map(|value| value.precision),
                expected_coordinates
            );
            let ip = data.device_ipv4.unwrap();
            let ipv6 = data.device_ipv6.unwrap();
            assert_eq!(ip.precision, expected_ip);
            assert_eq!(ipv6.precision, expected_ip);
            match expected_ip {
                Precision::Exact => {
                    assert_eq!(ip.address, Ipv4Addr::new(192, 0, 2, 129));
                    assert_eq!(
                        ipv6.address,
                        Ipv6Addr::new(0x2001, 0x0db8, 0x1234, 0x5678, 0, 0, 0, 1)
                    );
                }
                Precision::Coarse => {
                    assert_eq!(ip.address, Ipv4Addr::new(192, 0, 2, 0));
                    assert_eq!(
                        ipv6.address,
                        Ipv6Addr::new(0x2001, 0x0db8, 0x1234, 0x5600, 0, 0, 0, 0)
                    );
                }
            }
        }
    }

    #[test]
    fn full_width_ip_prefixes_are_never_mislabeled_as_coarse() {
        let req = request();
        let scoped = scope(&req);
        let keep = IpKeepBits { v4: 32, v6: 128 };
        for fact in [GeneralFact::DeviceIpv4, GeneralFact::DeviceIpv6] {
            let mut declared = requirement(fact, GeneralFactAccess::Required);
            declared.precision = Some(GeneralPrecision::Coarse);
            let mut required_tids = Vec::new();
            assert!(matches!(
                build_data(
                    ViewInput {
                        request: &req,
                        impressions: &scoped
                    },
                    &[declared],
                    local(&req, HOST),
                    None,
                    keep,
                    &mut required_tids
                ),
                Err(GeneralError::MissingRequiredFact)
            ));
            declared.access = GeneralFactAccess::Optional;
            let mut optional_tids = Vec::new();
            let data = admitted(build_data(
                ViewInput {
                    request: &req,
                    impressions: &scoped,
                },
                &[declared],
                local(&req, HOST),
                None,
                keep,
                &mut optional_tids,
            ));
            assert!(data.device_ipv4.is_none() && data.device_ipv6.is_none());
        }
    }

    #[test]
    fn coppa_removes_coordinate_parents_but_uses_the_existing_ip_mask() {
        let mut req = request();
        req.regs.as_mut().unwrap().coppa = Some(1_i32);
        let scoped = scope(&req);
        let mut tids = Vec::with_capacity(2);
        let data = admitted(build_data(
            ViewInput {
                request: &req,
                impressions: &scoped,
            },
            &requirements(GeneralFactAccess::Optional),
            local(&req, HOST),
            None,
            KEEP,
            &mut tids,
        ));
        assert!(data.user_coordinates.is_none() && data.device_coordinates.is_none());
        assert!(
            data.user_keywords.is_none()
                && data.user_id.is_none()
                && data.device_advertising_id.is_none()
        );
        let ip = data.device_ipv4.unwrap();
        assert_eq!(ip.address, Ipv4Addr::new(192, 0, 2, 0));
        assert_eq!(ip.precision, Precision::Coarse);
        assert_eq!(data.source_tid, Some("fake_source_tid"));
    }

    #[test]
    fn impression_tids_keep_original_scoped_indices_and_require_every_member() {
        let positive_request = request();
        let positive_scope = scope(&positive_request);
        let declared = [requirement(
            GeneralFact::ImpressionTids,
            GeneralFactAccess::Required,
        )];
        let mut positive_tids = Vec::with_capacity(2);
        let positive_data = admitted(build_data(
            ViewInput {
                request: &positive_request,
                impressions: &positive_scope,
            },
            &declared,
            local(&positive_request, HOST),
            None,
            KEEP,
            &mut positive_tids,
        ));
        assert_eq!(
            positive_data
                .impression_tids
                .iter()
                .map(|entry| (entry.original_index, entry.value))
                .collect::<Vec<_>>(),
            [(7, "fake_tid_b"), (2, "fake_tid_a")]
        );
        for canonical_tid in [None, Some(String::new())] {
            let mut partial_request = request();
            let partial_extension = partial_request.imp[0].ext.as_mut().unwrap();
            assert_eq!(partial_extension.tid.as_deref(), Some("fake_tid_a"));
            partial_extension.tid = canonical_tid;
            assert_eq!(
                partial_extension
                    .other
                    .insert("tid".to_owned(), json!("fake_shadow_imp_tid")),
                None
            );
            assert_partial_impression_tids(&partial_request);
        }
    }

    fn assert_partial_impression_tids(partial_request: &BidRequest) {
        let partial_scope = scope(partial_request);
        let declared = [requirement(
            GeneralFact::ImpressionTids,
            GeneralFactAccess::Required,
        )];
        let mut required_tids = Vec::with_capacity(2);
        assert!(matches!(
            build_data(
                ViewInput {
                    request: partial_request,
                    impressions: &partial_scope
                },
                &declared,
                local(partial_request, HOST),
                None,
                KEEP,
                &mut required_tids
            ),
            Err(GeneralError::MissingRequiredFact)
        ));
        let mut optional_tids = Vec::with_capacity(2);
        let data = admitted(build_data(
            ViewInput {
                request: partial_request,
                impressions: &partial_scope,
            },
            &[requirement(
                GeneralFact::ImpressionTids,
                GeneralFactAccess::Optional,
            )],
            local(partial_request, HOST),
            None,
            KEEP,
            &mut optional_tids,
        ));
        assert_eq!(
            data.impression_tids
                .iter()
                .map(|entry| (entry.original_index, entry.value))
                .collect::<Vec<_>>(),
            [(7, "fake_tid_b")]
        );
        let mut empty_scope_tids = Vec::new();
        assert!(matches!(
            build_data(
                ViewInput {
                    request: partial_request,
                    impressions: &[]
                },
                &declared,
                local(partial_request, HOST),
                None,
                KEEP,
                &mut empty_scope_tids
            ),
            Err(GeneralError::MissingRequiredFact)
        ));
    }

    #[test]
    fn impression_tid_workspace_refuses_growth_beyond_its_prepaid_capacity() {
        let req = request();
        let scoped = scope(&req);
        let mut refused_tids = Vec::with_capacity(1);
        assert_eq!(refused_tids.capacity(), 1);
        let refused_storage = refused_tids.as_ptr();
        assert!(matches!(
            build_data(
                ViewInput {
                    request: &req,
                    impressions: &scoped
                },
                &[requirement(
                    GeneralFact::ImpressionTids,
                    GeneralFactAccess::Optional
                )],
                local(&req, HOST),
                None,
                KEEP,
                &mut refused_tids
            ),
            Err(GeneralError::CapacityUnavailable)
        ));
        assert_eq!(refused_tids.capacity(), 1);
        assert!(ptr::eq(refused_tids.as_ptr(), refused_storage));
        let mut accepted_tids = Vec::with_capacity(2);
        assert_eq!(accepted_tids.capacity(), 2);
        let accepted_storage = accepted_tids.as_ptr();
        {
            let data = admitted(build_data(
                ViewInput {
                    request: &req,
                    impressions: &scoped,
                },
                &[requirement(
                    GeneralFact::ImpressionTids,
                    GeneralFactAccess::Optional,
                )],
                local(&req, HOST),
                None,
                KEEP,
                &mut accepted_tids,
            ));
            assert_eq!(data.impression_tids.len(), 2);
        }
        assert_eq!(accepted_tids.capacity(), 2);
        assert!(ptr::eq(accepted_tids.as_ptr(), accepted_storage));
    }

    #[test]
    fn exact_ip_facts_retain_full_width_not_the_configured_coarsening_width() {
        let req = request();
        let scoped = scope(&req);
        let mut tids = Vec::new();
        let data = admitted(build_data(
            ViewInput {
                request: &req,
                impressions: &scoped,
            },
            &[
                requirement(GeneralFact::DeviceIpv4, GeneralFactAccess::Required),
                requirement(GeneralFact::DeviceIpv6, GeneralFactAccess::Required),
            ],
            local(&req, HOST),
            None,
            KEEP,
            &mut tids,
        ));
        let ipv4 = data.device_ipv4.unwrap();
        let ipv6 = data.device_ipv6.unwrap();
        assert_eq!(ipv4.address, Ipv4Addr::new(192, 0, 2, 129));
        assert_eq!(ipv4.keep_bits, 32);
        assert_eq!(ipv4.precision, Precision::Exact);
        assert_eq!(
            ipv6.address,
            "2001:db8:1234:5678::1".parse::<Ipv6Addr>().unwrap()
        );
        assert_eq!(ipv6.keep_bits, 128);
        assert_eq!(ipv6.precision, Precision::Exact);
    }
}
