//! Select canonical protected slots before copying; authorization is supplied.

use crate::scrub::decision::{Action, Disclosure, GeoMode, Input, action, clear_object};
use crate::scrub::fields::CanonicalTid;
use crate::scrub::value::{coordinate, masked_address};
use auctioneer_config_data::disclosure::{Delegate, FieldId, Rule, SchemaId, Shape, Transform};
use auctioneer_config_data::modules::{
    GeneralFact, GeneralFactAccess, GeneralFactRequirement, GeneralPrecision,
};
use auctioneer_config_data::types::IpKeepBits;
use auctioneer_openrtb::ext::imp::ImpExt;
use auctioneer_openrtb::field_metadata::{FieldMetadata, Model, Storage};
use auctioneer_openrtb::types::bid_request::{BidRequest, Imp};
use auctioneer_openrtb::types::device::{Device, Geo};
use auctioneer_openrtb::types::source::Source;
use auctioneer_openrtb::types::user::User;
use auctioneer_privacy::module_decision::GeneralDisclosure;
use auctioneer_provider::general::{
    Coordinates, GeneralData, GeneralError, ImpressionTid, Ipv4Fact, Ipv6Fact, Precision,
};
use std::net::IpAddr;

pub(super) struct ScopedImpression<'a> {
    pub original_index: usize,
    pub impression: &'a Imp,
}

#[derive(Clone, Copy)]
pub(super) struct ViewInput<'request, 'scope> {
    pub request: &'request BidRequest,
    pub impressions: &'scope [ScopedImpression<'request>],
}

// One identifier owns both the compiled binding check and the typed borrow.
macro_rules! bound_slot {
    ($owner:expr, $model:ty, $schema:ident, $field:ident, $id:ident) => {{
        accessor::<$model>(SchemaId::$schema, FieldId::$id, stringify!($field))?;
        $owner.map(|owner: &$model| &owner.$field)
    }};
}

fn metadata_slot<T: FieldMetadata>(
    model_name: &str,
    field_name: &str,
    child: Option<&Model>,
) -> Result<(), GeneralError> {
    let model = T::MODEL.ok_or(GeneralError::InvalidAction)?;
    let field = model
        .fields
        .iter()
        .find(|field| field.rust_name == field_name)
        .ok_or(GeneralError::InvalidAction)?;
    let child_matches = match (field.child, child) {
        (None, None) => true,
        (Some(actual), Some(expected)) => actual.same_declaration(expected),
        (None, Some(_)) | (Some(_), None) => false,
    };
    if model.wire_name != model_name
        || field.name != field_name
        || field.flattened
        || field.storage != Storage::Typed
        || !child_matches
    {
        return Err(GeneralError::InvalidAction);
    }
    Ok(())
}

fn accessor<T: FieldMetadata>(
    schema: SchemaId,
    field: FieldId,
    field_name: &str,
) -> Result<(), GeneralError> {
    let owner = schema.descriptor();
    let descriptor = owner.field(field_name).ok_or(GeneralError::InvalidAction)?;
    if descriptor.id != field || descriptor.name != field_name {
        return Err(GeneralError::InvalidAction);
    }
    let child = match descriptor.child {
        Some(SchemaId::Geo) => Some(Geo::MODEL.ok_or(GeneralError::InvalidAction)?),
        None => None,
        Some(_) => return Err(GeneralError::InvalidAction),
    };
    metadata_slot::<T>(owner.name, field_name, child)
}

fn tid_bindings() -> Result<(), GeneralError> {
    metadata_slot::<Source>("Source", "tid", None)?;
    metadata_slot::<Imp>(
        "Imp",
        "ext",
        Some(ImpExt::MODEL.ok_or(GeneralError::InvalidAction)?),
    )?;
    metadata_slot::<ImpExt>("ImpExt", "tid", None)
}

pub(super) fn build_data<'request, 'view>(
    input: ViewInput<'request, '_>,
    requirements: &[GeneralFactRequirement],
    local: GeneralDisclosure,
    receiver: Option<Disclosure>,
    keep_bits: IpKeepBits,
    tids: &'view mut Vec<ImpressionTid<'request>>,
) -> Result<GeneralData<'view>, GeneralError>
where
    'request: 'view,
{
    let local_disclosure = Disclosure::general(local, keep_bits);
    let disclosure = receiver.map_or(local_disclosure, |recipient| {
        local_disclosure.intersect(recipient)
    });
    let mut data = GeneralData {
        user_keywords: None,
        user_id: None,
        buyer_uid: None,
        device_advertising_id: None,
        user_coordinates: None,
        device_coordinates: None,
        device_ipv4: None,
        device_ipv6: None,
        source_tid: None,
        impression_tids: &[],
    };
    tids.clear();
    for &requirement in requirements {
        if let Err(error) = select_fact(&input, requirement, disclosure, &mut data, tids) {
            tids.clear();
            return Err(error);
        }
    }
    data.impression_tids = tids;
    Ok(data)
}

fn binding(
    field: FieldId,
    shape: Shape,
    rule: Rule,
    transform: Option<Transform>,
    child: Option<SchemaId>,
    delegate: Option<Delegate>,
) -> Result<(), GeneralError> {
    let descriptor = field.descriptor();
    if descriptor.shape != shape
        || descriptor.rule != rule
        || descriptor.transform != transform
        || descriptor.child != child
        || descriptor.delegate != delegate
    {
        return Err(GeneralError::InvalidAction);
    }
    Ok(())
}

fn require<T>(
    requirement: GeneralFactRequirement,
    value: Option<T>,
) -> Result<Option<T>, GeneralError> {
    if requirement.access == GeneralFactAccess::Required && value.is_none() {
        return Err(GeneralError::MissingRequiredFact);
    }
    Ok(value)
}

fn select_fact<'request, 'view>(
    input: &ViewInput<'request, '_>,
    requirement: GeneralFactRequirement,
    disclosure: Disclosure,
    data: &mut GeneralData<'view>,
    tids: &mut Vec<ImpressionTid<'request>>,
) -> Result<(), GeneralError>
where
    'request: 'view,
{
    let needs_precision = match requirement.fact {
        GeneralFact::UserCoordinates
        | GeneralFact::DeviceCoordinates
        | GeneralFact::DeviceIpv4
        | GeneralFact::DeviceIpv6 => true,
        GeneralFact::UserKeywords
        | GeneralFact::UserId
        | GeneralFact::BuyerUid
        | GeneralFact::DeviceAdvertisingId
        | GeneralFact::SourceTid
        | GeneralFact::ImpressionTids => false,
    };
    if requirement.precision.is_some() != needs_precision {
        return Err(GeneralError::InvalidAction);
    }
    match requirement.fact {
        GeneralFact::UserKeywords
        | GeneralFact::UserId
        | GeneralFact::BuyerUid
        | GeneralFact::DeviceAdvertisingId
        | GeneralFact::SourceTid => select_strings(input.request, requirement, disclosure, data),
        GeneralFact::UserCoordinates
        | GeneralFact::DeviceCoordinates
        | GeneralFact::DeviceIpv4
        | GeneralFact::DeviceIpv6 => select_geo(input.request, requirement, disclosure, data),
        GeneralFact::ImpressionTids => {
            scoped_tids(input.impressions, requirement, disclosure, tids)
        }
    }
}

fn select_strings<'request, 'view>(
    request: &'request BidRequest,
    requirement: GeneralFactRequirement,
    disclosure: Disclosure,
    data: &mut GeneralData<'view>,
) -> Result<(), GeneralError>
where
    'request: 'view,
{
    let user = request.user.as_ref();
    let device = request.device.as_ref();
    match requirement.fact {
        GeneralFact::UserKeywords => {
            data.user_keywords = require(
                requirement,
                string_fact(
                    bound_slot!(user, User, User, keywords, UserKeywords)
                        .and_then(Option::as_deref),
                    FieldId::UserKeywords,
                    disclosure,
                )?,
            )?;
        }
        GeneralFact::UserId => {
            data.user_id = require(
                requirement,
                string_fact(
                    bound_slot!(user, User, User, id, UserId).and_then(Option::as_deref),
                    FieldId::UserId,
                    disclosure,
                )?,
            )?;
        }
        GeneralFact::BuyerUid => {
            data.buyer_uid = require(
                requirement,
                string_fact(
                    bound_slot!(user, User, User, buyeruid, UserBuyeruid)
                        .and_then(Option::as_deref),
                    FieldId::UserBuyeruid,
                    disclosure,
                )?,
            )?;
        }
        GeneralFact::DeviceAdvertisingId => {
            data.device_advertising_id = require(
                requirement,
                string_fact(
                    bound_slot!(device, Device, Device, ifa, DeviceIfa).and_then(Option::as_deref),
                    FieldId::DeviceIfa,
                    disclosure,
                )?,
            )?;
        }
        GeneralFact::SourceTid => {
            tid_bindings()?;
            data.source_tid = require(
                requirement,
                (!disclosure.deny_tid)
                    .then(|| {
                        request
                            .source
                            .as_ref()
                            .and_then(CanonicalTid::canonical_tid)
                    })
                    .flatten()
                    .filter(|value| !value.is_empty()),
            )?;
        }
        GeneralFact::UserCoordinates
        | GeneralFact::DeviceCoordinates
        | GeneralFact::DeviceIpv4
        | GeneralFact::DeviceIpv6
        | GeneralFact::ImpressionTids => return Err(GeneralError::InvalidAction),
    }
    Ok(())
}

fn select_geo(
    request: &BidRequest,
    requirement: GeneralFactRequirement,
    disclosure: Disclosure,
    data: &mut GeneralData<'_>,
) -> Result<(), GeneralError> {
    let user = request.user.as_ref();
    let device = request.device.as_ref();
    match requirement.fact {
        GeneralFact::UserCoordinates => {
            data.user_coordinates = require(
                requirement,
                coordinates(
                    bound_slot!(user, User, User, geo, UserGeo).and_then(Option::as_ref),
                    FieldId::UserGeo,
                    requirement,
                    disclosure,
                )?,
            )?;
        }
        GeneralFact::DeviceCoordinates => {
            data.device_coordinates = require(
                requirement,
                coordinates(
                    bound_slot!(device, Device, Device, geo, DeviceGeo).and_then(Option::as_ref),
                    FieldId::DeviceGeo,
                    requirement,
                    disclosure,
                )?,
            )?;
        }
        GeneralFact::DeviceIpv4 => {
            data.device_ipv4 = require(
                requirement,
                ipv4(
                    bound_slot!(device, Device, Device, ip, DeviceIp).and_then(Option::as_deref),
                    requirement,
                    disclosure,
                )?,
            )?;
        }
        GeneralFact::DeviceIpv6 => {
            data.device_ipv6 = require(
                requirement,
                ipv6(
                    bound_slot!(device, Device, Device, ipv6, DeviceIpv6)
                        .and_then(Option::as_deref),
                    requirement,
                    disclosure,
                )?,
            )?;
        }
        GeneralFact::UserKeywords
        | GeneralFact::UserId
        | GeneralFact::BuyerUid
        | GeneralFact::DeviceAdvertisingId
        | GeneralFact::SourceTid
        | GeneralFact::ImpressionTids => return Err(GeneralError::InvalidAction),
    }
    Ok(())
}

fn string_fact(
    value: Option<&str>,
    field: FieldId,
    disclosure: Disclosure,
) -> Result<Option<&str>, GeneralError> {
    let (rule, delegate) = if field == FieldId::UserKeywords {
        (Rule::Delegate, Some(Delegate::UserFpd))
    } else {
        (Rule::Id, None)
    };
    binding(field, Shape::String, rule, None, None, delegate)?;
    Ok(
        if action(Some(field.descriptor()), Input::Valid, disclosure) == Action::Keep {
            value.filter(|contents| !contents.is_empty())
        } else {
            None
        },
    )
}

fn precision(requirement: GeneralFactRequirement, disclosure: Disclosure) -> Option<Precision> {
    let requested = requirement.precision?;
    let transformed = requested == GeneralPrecision::Coarse || disclosure.geo != GeoMode::Pass;
    if requested == GeneralPrecision::Exact
        && transformed
        && requirement.access == GeneralFactAccess::Required
    {
        return None;
    }
    Some(if transformed {
        Precision::Coarse
    } else {
        Precision::Exact
    })
}

fn coordinates(
    geo: Option<&Geo>,
    parent: FieldId,
    requirement: GeneralFactRequirement,
    disclosure: Disclosure,
) -> Result<Option<Coordinates>, GeneralError> {
    binding(
        parent,
        Shape::Object,
        Rule::Child,
        None,
        Some(SchemaId::Geo),
        None,
    )?;
    for field in [FieldId::GeoLat, FieldId::GeoLon] {
        binding(
            field,
            Shape::Number,
            Rule::Transform,
            Some(Transform::Coordinate),
            None,
            None,
        )?;
    }
    let latitude_slot = bound_slot!(geo, Geo, Geo, lat, GeoLat);
    let longitude_slot = bound_slot!(geo, Geo, Geo, lon, GeoLon);
    if clear_object(SchemaId::Geo, disclosure) {
        return Ok(None);
    }
    if !matches!(
        action(Some(parent.descriptor()), Input::Valid, disclosure),
        Action::Keep | Action::Visit(SchemaId::Geo)
    ) {
        return Ok(None);
    }
    let Some(precision) = precision(requirement, disclosure) else {
        return Ok(None);
    };
    let Some((latitude, longitude)) = latitude_slot
        .copied()
        .flatten()
        .zip(longitude_slot.copied().flatten())
    else {
        return Ok(None);
    };
    if !latitude.is_finite()
        || !longitude.is_finite()
        || !(-90.0_f64..=90.0_f64).contains(&latitude)
        || !(-180.0_f64..=180.0_f64).contains(&longitude)
    {
        return Ok(None);
    }
    let transformed_disclosure = requested_disclosure(precision, disclosure);
    let selected = match action(
        Some(FieldId::GeoLat.descriptor()),
        Input::Valid,
        transformed_disclosure,
    ) {
        Action::Transform(Transform::Coordinate) => coordinate(latitude).zip(coordinate(longitude)),
        Action::Keep => Some((latitude, longitude)),
        Action::Transform(Transform::Ipv4 | Transform::Ipv6)
        | Action::Remove(_)
        | Action::Visit(_) => None,
    };
    Ok(
        selected.map(|(output_latitude, output_longitude)| Coordinates {
            latitude: output_latitude,
            longitude: output_longitude,
            precision,
        }),
    )
}

fn requested_disclosure(precision: Precision, disclosure: Disclosure) -> Disclosure {
    if precision == Precision::Coarse && disclosure.geo == GeoMode::Pass {
        Disclosure {
            geo: GeoMode::Coarsen,
            ..disclosure
        }
    } else {
        disclosure
    }
}

fn ip(
    raw: Option<&str>,
    field: FieldId,
    transform: Transform,
    requirement: GeneralFactRequirement,
    disclosure: Disclosure,
) -> Result<Option<(IpAddr, Precision)>, GeneralError> {
    binding(
        field,
        Shape::String,
        Rule::Transform,
        Some(transform),
        None,
        None,
    )?;
    let Some(precision) = precision(requirement, disclosure) else {
        return Ok(None);
    };
    let transformed_disclosure = requested_disclosure(precision, disclosure);
    let selected = raw.and_then(|value| {
        match action(
            Some(field.descriptor()),
            Input::Valid,
            transformed_disclosure,
        ) {
            Action::Transform(selected_transform) if selected_transform == transform => {
                masked_address(value, transform, transformed_disclosure)
            }
            Action::Keep => value.parse().ok(),
            Action::Transform(_) | Action::Remove(_) | Action::Visit(_) => None,
        }
    });
    Ok(selected.map(|address| (address, precision)))
}

fn ipv4(
    raw: Option<&str>,
    requirement: GeneralFactRequirement,
    disclosure: Disclosure,
) -> Result<Option<Ipv4Fact>, GeneralError> {
    let selected = ip(
        raw,
        FieldId::DeviceIp,
        Transform::Ipv4,
        requirement,
        disclosure,
    )?;
    Ok(match selected {
        Some((IpAddr::V4(address), precision)) => {
            let keep_bits = if precision == Precision::Exact {
                32
            } else {
                disclosure.ip_keep_bits.v4.min(32)
            };
            (precision == Precision::Exact || keep_bits < 32).then_some(Ipv4Fact {
                address,
                keep_bits,
                precision,
            })
        }
        Some((IpAddr::V6(_), _)) | None => None,
    })
}

fn ipv6(
    raw: Option<&str>,
    requirement: GeneralFactRequirement,
    disclosure: Disclosure,
) -> Result<Option<Ipv6Fact>, GeneralError> {
    let selected = ip(
        raw,
        FieldId::DeviceIpv6,
        Transform::Ipv6,
        requirement,
        disclosure,
    )?;
    Ok(match selected {
        Some((IpAddr::V6(address), precision)) => {
            let keep_bits = if precision == Precision::Exact {
                128
            } else {
                disclosure.ip_keep_bits.v6.min(128)
            };
            (precision == Precision::Exact || keep_bits < 128).then_some(Ipv6Fact {
                address,
                keep_bits,
                precision,
            })
        }
        Some((IpAddr::V4(_), _)) | None => None,
    })
}

fn scoped_tids<'request>(
    impressions: &[ScopedImpression<'request>],
    requirement: GeneralFactRequirement,
    disclosure: Disclosure,
    tids: &mut Vec<ImpressionTid<'request>>,
) -> Result<(), GeneralError> {
    tid_bindings()?;
    tids.clear();
    if disclosure.deny_tid || impressions.is_empty() {
        require::<()>(requirement, None)?;
        return Ok(());
    }
    let needed = impressions
        .iter()
        .filter(|scoped| {
            scoped
                .impression
                .canonical_tid()
                .is_some_and(|value| !value.is_empty())
        })
        .count();
    if requirement.access == GeneralFactAccess::Required && needed != impressions.len() {
        return Err(GeneralError::MissingRequiredFact);
    }
    if needed > tids.capacity() {
        return Err(GeneralError::CapacityUnavailable);
    }
    for scoped in impressions {
        if let Some(value) = scoped
            .impression
            .canonical_tid()
            .filter(|contents| !contents.is_empty())
        {
            tids.push(ImpressionTid {
                original_index: scoped.original_index,
                value,
            });
        }
    }
    Ok(())
}

#[cfg(any(test, feature = "test-support"))]
pub(super) const fn layouts() -> [super::LayoutRow; 2] {
    [
        super::layout::<ScopedImpression<'static>>("ScopedImpression"),
        super::layout::<ViewInput<'static, 'static>>("ViewInput"),
    ]
}

#[cfg(test)]
mod tests {
    use super::{
        ScopedImpression, ViewInput, accessor, binding, build_data, metadata_slot, tid_bindings,
    };
    use crate::scrub::ScrubDecisions;
    use crate::scrub::decision::{Disclosure, GeoMode};
    use auctioneer_config_data::disclosure::{Delegate, FieldId, Rule, SchemaId, Shape, Transform};
    use auctioneer_config_data::modules::{
        GeneralFact, GeneralFactAccess, GeneralFactRequirement, GeneralPrecision,
    };
    use auctioneer_config_data::types::{AccountConfig, HostConfig, IpKeepBits};
    use auctioneer_openrtb::field_metadata::{Field, FieldMetadata, Model, Storage};
    use auctioneer_openrtb::types::bid_request::BidRequest;
    use auctioneer_openrtb::types::device::{Device, Geo};
    use auctioneer_openrtb::types::user::User;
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
                GeneralFact::UserKeywords
                | GeneralFact::UserId
                | GeneralFact::BuyerUid
                | GeneralFact::DeviceAdvertisingId
                | GeneralFact::SourceTid
                | GeneralFact::ImpressionTids => None,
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

    fn assert_literal_before_state(req: &BidRequest) {
        let wire = serde_json::to_value(req).unwrap();
        for (pointer, expected) in [
            ("/user/keywords", json!("fake_keywords")),
            ("/user/id", json!("fake_user")),
            ("/user/buyeruid", json!("fake_buyer")),
            ("/device/ifa", json!("fake_ifa")),
            ("/user/geo/lat", json!(51.501_f64)),
            ("/user/geo/lon", json!(-0.121_f64)),
            ("/device/geo/lat", json!(40.711_f64)),
            ("/device/geo/lon", json!(-74.009_f64)),
            ("/device/ip", json!("192.0.2.129")),
            ("/device/ipv6", json!("2001:db8:1234:5678::1")),
            ("/source/tid", json!("fake_source_tid")),
            ("/imp/0/ext/tid", json!("fake_tid_a")),
            ("/imp/1/ext/tid", json!("fake_tid_b")),
        ] {
            assert_eq!(wire.pointer(pointer), Some(&expected), "{pointer}");
        }
    }

    #[test]
    fn coppa_required_facts_refuse_withheld_slots_but_keep_transaction_ids() {
        let permitted = request();
        assert_literal_before_state(&permitted);
        let mut coppa = permitted.clone();
        coppa.regs.as_mut().unwrap().coppa = Some(1_i32);
        assert_literal_before_state(&coppa);
        let permitted_scope = scope(&permitted);
        let coppa_scope = scope(&coppa);
        let coppa_local = local(&coppa, HOST);
        assert_eq!(
            Disclosure::general(coppa_local, KEEP).geo,
            GeoMode::RemoveAll
        );
        for (index, fact) in FACTS.into_iter().enumerate() {
            let declared = [requirement(fact, GeneralFactAccess::Required)];
            let mut positive_tids = Vec::with_capacity(2);
            let positive = admitted(build_data(
                ViewInput {
                    request: &permitted,
                    impressions: &permitted_scope,
                },
                &declared,
                local(&permitted, HOST),
                None,
                KEEP,
                &mut positive_tids,
            ));
            let mut expected = [false; 10];
            expected[index] = true;
            assert_eq!(present(&positive), expected, "{fact:?}");
            let mut denied_tids = Vec::with_capacity(2);
            let result = build_data(
                ViewInput {
                    request: &coppa,
                    impressions: &coppa_scope,
                },
                &declared,
                coppa_local,
                None,
                KEEP,
                &mut denied_tids,
            );
            if index < 8 {
                assert!(
                    matches!(result, Err(GeneralError::MissingRequiredFact)),
                    "{fact:?}"
                );
                assert!(denied_tids.is_empty());
            } else {
                let data = admitted(result);
                assert_eq!(present(&data), expected, "{fact:?}");
                if fact == GeneralFact::SourceTid {
                    assert_eq!(data.source_tid, Some("fake_source_tid"));
                } else {
                    assert_eq!(
                        data.impression_tids
                            .iter()
                            .map(|entry| (entry.original_index, entry.value))
                            .collect::<Vec<_>>(),
                        [(7, "fake_tid_b"), (2, "fake_tid_a")]
                    );
                }
            }
        }
    }

    #[test]
    fn coarse_declarations_distinguish_local_coarsening_from_coppa_parent_removal() {
        for (coppa, precise) in [(false, true), (false, false), (true, true)] {
            let mut req = request();
            assert_literal_before_state(&req);
            req.regs.as_mut().unwrap().coppa = Some(i32::from(coppa));
            let scoped = scope(&req);
            let disclosure = local(
                &req,
                HostRestrictions {
                    allow_precise_geo: precise,
                    ..HOST
                },
            );
            assert_eq!(
                Disclosure::general(disclosure, KEEP).geo,
                if coppa {
                    GeoMode::RemoveAll
                } else if precise {
                    GeoMode::Pass
                } else {
                    GeoMode::Coarsen
                }
            );
            for access in [GeneralFactAccess::Optional, GeneralFactAccess::Required] {
                for (index, fact) in [
                    (4, GeneralFact::UserCoordinates),
                    (5, GeneralFact::DeviceCoordinates),
                    (6, GeneralFact::DeviceIpv4),
                    (7, GeneralFact::DeviceIpv6),
                ] {
                    let declared = GeneralFactRequirement {
                        precision: Some(GeneralPrecision::Coarse),
                        ..requirement(fact, access)
                    };
                    let mut tids = Vec::new();
                    let result = build_data(
                        ViewInput {
                            request: &req,
                            impressions: &scoped,
                        },
                        &[declared],
                        disclosure,
                        None,
                        KEEP,
                        &mut tids,
                    );
                    if coppa && index < 6 && access == GeneralFactAccess::Required {
                        assert!(
                            matches!(result, Err(GeneralError::MissingRequiredFact)),
                            "{fact:?}"
                        );
                        continue;
                    }
                    let data = admitted(result);
                    let mut expected = [false; 10];
                    expected[index] = !coppa || index >= 6;
                    assert_eq!(
                        present(&data),
                        expected,
                        "{fact:?}, {access:?}, COPPA={coppa}"
                    );
                    assert_coarse_fact_values(&data);
                }
            }
        }
    }

    fn assert_coarse_fact_values(data: &GeneralData<'_>) {
        if let Some(coordinates) = &data.user_coordinates {
            assert_eq!(coordinates.precision, Precision::Coarse);
            assert_eq!(coordinates.latitude.to_bits(), 51.5_f64.to_bits());
            assert_eq!(coordinates.longitude.to_bits(), (-0.12_f64).to_bits());
        }
        if let Some(coordinates) = &data.device_coordinates {
            assert_eq!(coordinates.precision, Precision::Coarse);
            assert_eq!(coordinates.latitude.to_bits(), 40.71_f64.to_bits());
            assert_eq!(coordinates.longitude.to_bits(), (-74.01_f64).to_bits());
        }
        if let Some(ip) = &data.device_ipv4 {
            assert_eq!(ip.precision, Precision::Coarse);
            assert_eq!(ip.address, Ipv4Addr::new(192, 0, 2, 0));
            assert_eq!(ip.keep_bits, 24);
        }
        if let Some(ip) = &data.device_ipv6 {
            assert_eq!(ip.precision, Precision::Coarse);
            assert_eq!(
                ip.address,
                Ipv6Addr::new(0x2001, 0x0db8, 0x1234, 0x5600, 0, 0, 0, 0)
            );
            assert_eq!(ip.keep_bits, 56);
        }
    }

    #[test]
    fn optional_exact_local_coarsening_omits_full_width_ips_independently() {
        let req = request();
        assert_literal_before_state(&req);
        let scoped = scope(&req);
        let declared = [
            requirement(GeneralFact::UserCoordinates, GeneralFactAccess::Optional),
            requirement(GeneralFact::DeviceCoordinates, GeneralFactAccess::Optional),
            requirement(GeneralFact::DeviceIpv4, GeneralFactAccess::Optional),
            requirement(GeneralFact::DeviceIpv6, GeneralFactAccess::Optional),
        ];
        for (keep, ipv4_present, ipv6_present) in [
            (KEEP, true, true),
            (IpKeepBits { v4: 32, ..KEEP }, false, true),
            (IpKeepBits { v6: 128, ..KEEP }, true, false),
        ] {
            let mut positive_tids = Vec::new();
            let positive = admitted(build_data(
                ViewInput {
                    request: &req,
                    impressions: &scoped,
                },
                &declared,
                local(&req, HOST),
                None,
                keep,
                &mut positive_tids,
            ));
            let ipv4 = positive.device_ipv4.unwrap();
            assert_eq!(
                (ipv4.address, ipv4.keep_bits, ipv4.precision),
                (Ipv4Addr::new(192, 0, 2, 129), 32, Precision::Exact)
            );
            let ipv6 = positive.device_ipv6.unwrap();
            assert_eq!(
                (ipv6.address, ipv6.keep_bits, ipv6.precision),
                (
                    Ipv6Addr::new(0x2001, 0x0db8, 0x1234, 0x5678, 0, 0, 0, 1),
                    128,
                    Precision::Exact
                )
            );
            let mut tids = Vec::new();
            let data = admitted(build_data(
                ViewInput {
                    request: &req,
                    impressions: &scoped,
                },
                &declared,
                local(
                    &req,
                    HostRestrictions {
                        allow_precise_geo: false,
                        ..HOST
                    },
                ),
                None,
                keep,
                &mut tids,
            ));
            assert_eq!(
                present(&data),
                [
                    false,
                    false,
                    false,
                    false,
                    true,
                    true,
                    ipv4_present,
                    ipv6_present,
                    false,
                    false
                ]
            );
            let user_geo = data.user_coordinates.unwrap();
            assert_eq!(user_geo.precision, Precision::Coarse);
            assert_eq!(user_geo.latitude.to_bits(), 51.5_f64.to_bits());
            assert_eq!(user_geo.longitude.to_bits(), (-0.12_f64).to_bits());
            let device_geo = data.device_coordinates.unwrap();
            assert_eq!(device_geo.precision, Precision::Coarse);
            assert_eq!(device_geo.latitude.to_bits(), 40.71_f64.to_bits());
            assert_eq!(device_geo.longitude.to_bits(), (-74.01_f64).to_bits());
            if let Some(ip) = data.device_ipv4 {
                assert_eq!(
                    (ip.address, ip.keep_bits, ip.precision),
                    (Ipv4Addr::new(192, 0, 2, 0), 24, Precision::Coarse)
                );
            }
            if let Some(ip) = data.device_ipv6 {
                assert_eq!(
                    (ip.address, ip.keep_bits, ip.precision),
                    (
                        Ipv6Addr::new(0x2001, 0x0db8, 0x1234, 0x5600, 0, 0, 0, 0),
                        56,
                        Precision::Coarse
                    )
                );
            }
        }
    }

    #[test]
    fn required_receiver_denials_refuse_ids_user_fpd_and_tids_independently() {
        let req = request();
        assert_literal_before_state(&req);
        let scoped = scope(&req);
        for (index, fact, denied) in [
            (
                0,
                GeneralFact::UserKeywords,
                Disclosure {
                    deny_user_fpd: true,
                    ..receiver()
                },
            ),
            (
                1,
                GeneralFact::UserId,
                Disclosure {
                    deny_ids: true,
                    ..receiver()
                },
            ),
            (
                2,
                GeneralFact::BuyerUid,
                Disclosure {
                    deny_ids: true,
                    ..receiver()
                },
            ),
            (
                3,
                GeneralFact::DeviceAdvertisingId,
                Disclosure {
                    deny_ids: true,
                    ..receiver()
                },
            ),
            (
                8,
                GeneralFact::SourceTid,
                Disclosure {
                    deny_tid: true,
                    ..receiver()
                },
            ),
            (
                9,
                GeneralFact::ImpressionTids,
                Disclosure {
                    deny_tid: true,
                    ..receiver()
                },
            ),
        ] {
            let declared = [requirement(fact, GeneralFactAccess::Required)];
            let mut positive_tids = Vec::with_capacity(2);
            let positive = admitted(build_data(
                ViewInput {
                    request: &req,
                    impressions: &scoped,
                },
                &declared,
                local(&req, HOST),
                Some(receiver()),
                KEEP,
                &mut positive_tids,
            ));
            let mut expected = [false; 10];
            expected[index] = true;
            assert_eq!(present(&positive), expected, "{fact:?}");
            let mut tids = Vec::with_capacity(2);
            assert!(
                matches!(
                    build_data(
                        ViewInput {
                            request: &req,
                            impressions: &scoped
                        },
                        &declared,
                        local(&req, HOST),
                        Some(denied),
                        KEEP,
                        &mut tids,
                    ),
                    Err(GeneralError::MissingRequiredFact)
                ),
                "{fact:?}"
            );
            assert!(tids.is_empty());
        }
    }

    #[test]
    fn receiver_keep_bits_select_narrower_ipv4_and_ipv6_in_both_directions() {
        let req = request();
        assert_literal_before_state(&req);
        let scoped = scope(&req);
        let declared = [
            GeneralFactRequirement {
                precision: Some(GeneralPrecision::Coarse),
                ..requirement(GeneralFact::DeviceIpv4, GeneralFactAccess::Required)
            },
            GeneralFactRequirement {
                precision: Some(GeneralPrecision::Coarse),
                ..requirement(GeneralFact::DeviceIpv6, GeneralFactAccess::Required)
            },
        ];
        for (local_keep, receiver_keep, expected_v4, expected_v6) in [
            (KEEP, KEEP, 24, 56),
            (IpKeepBits { v4: 16, ..KEEP }, KEEP, 16, 56),
            (IpKeepBits { v4: 32, ..KEEP }, KEEP, 24, 56),
            (KEEP, IpKeepBits { v4: 16, ..KEEP }, 16, 56),
            (KEEP, IpKeepBits { v4: 32, ..KEEP }, 24, 56),
            (IpKeepBits { v6: 48, ..KEEP }, KEEP, 24, 48),
            (IpKeepBits { v6: 128, ..KEEP }, KEEP, 24, 56),
            (KEEP, IpKeepBits { v6: 48, ..KEEP }, 24, 48),
            (KEEP, IpKeepBits { v6: 128, ..KEEP }, 24, 56),
        ] {
            let mut tids = Vec::new();
            let data = admitted(build_data(
                ViewInput {
                    request: &req,
                    impressions: &scoped,
                },
                &declared,
                local(&req, HOST),
                Some(Disclosure {
                    ip_keep_bits: receiver_keep,
                    ..receiver()
                }),
                local_keep,
                &mut tids,
            ));
            let ipv4 = data.device_ipv4.unwrap();
            assert_eq!(
                ipv4.keep_bits, expected_v4,
                "local={local_keep:?}, receiver={receiver_keep:?}"
            );
            assert_eq!(ipv4.precision, Precision::Coarse);
            assert_eq!(
                ipv4.address,
                if expected_v4 == 16 {
                    Ipv4Addr::new(192, 0, 0, 0)
                } else {
                    Ipv4Addr::new(192, 0, 2, 0)
                }
            );
            let ipv6 = data.device_ipv6.unwrap();
            assert_eq!(
                ipv6.keep_bits, expected_v6,
                "local={local_keep:?}, receiver={receiver_keep:?}"
            );
            assert_eq!(ipv6.precision, Precision::Coarse);
            assert_eq!(
                ipv6.address,
                if expected_v6 == 48 {
                    Ipv6Addr::new(0x2001, 0x0db8, 0x1234, 0, 0, 0, 0, 0)
                } else {
                    Ipv6Addr::new(0x2001, 0x0db8, 0x1234, 0x5600, 0, 0, 0, 0)
                }
            );
        }
    }

    #[test]
    fn impression_tid_precision_declarations_are_invalid_even_without_values() {
        for populated in [true, false] {
            let mut req = request();
            assert_literal_before_state(&req);
            if !populated {
                for impression in &mut req.imp {
                    impression.ext.as_mut().unwrap().tid = None;
                }
            }
            let scoped = scope(&req);
            let mut positive_tids = Vec::with_capacity(2);
            let positive = admitted(build_data(
                ViewInput {
                    request: &req,
                    impressions: &scoped,
                },
                &[requirement(
                    GeneralFact::ImpressionTids,
                    if populated {
                        GeneralFactAccess::Required
                    } else {
                        GeneralFactAccess::Optional
                    },
                )],
                local(&req, HOST),
                None,
                KEEP,
                &mut positive_tids,
            ));
            if populated {
                assert_eq!(
                    positive
                        .impression_tids
                        .iter()
                        .map(|entry| (entry.original_index, entry.value))
                        .collect::<Vec<_>>(),
                    [(7, "fake_tid_b"), (2, "fake_tid_a")]
                );
            } else {
                assert!(positive.impression_tids.is_empty());
            }
            for access in [GeneralFactAccess::Optional, GeneralFactAccess::Required] {
                for precision in [GeneralPrecision::Exact, GeneralPrecision::Coarse] {
                    let declared = GeneralFactRequirement {
                        precision: Some(precision),
                        ..requirement(GeneralFact::ImpressionTids, access)
                    };
                    let mut tids = Vec::with_capacity(2);
                    assert!(
                        matches!(
                            build_data(
                                ViewInput {
                                    request: &req,
                                    impressions: &scoped
                                },
                                &[declared],
                                local(&req, HOST),
                                None,
                                KEEP,
                                &mut tids,
                            ),
                            Err(GeneralError::InvalidAction)
                        ),
                        "{access:?}, {precision:?}, populated={populated}"
                    );
                    assert!(tids.is_empty());
                }
            }
        }
    }

    #[test]
    fn geo_ip_declarations_without_precision_are_invalid_even_without_values() {
        for (fact, pointer, before) in [
            (
                GeneralFact::UserCoordinates,
                "/user/geo",
                json!({"lat":51.501_f64, "lon":-0.121_f64}),
            ),
            (
                GeneralFact::DeviceCoordinates,
                "/device/geo",
                json!({"lat":40.711_f64, "lon":-74.009_f64}),
            ),
            (GeneralFact::DeviceIpv4, "/device/ip", json!("192.0.2.129")),
            (
                GeneralFact::DeviceIpv6,
                "/device/ipv6",
                json!("2001:db8:1234:5678::1"),
            ),
        ] {
            for absent in [false, true] {
                let mut raw = raw_request();
                assert_eq!(raw.pointer(pointer), Some(&before));
                if absent {
                    *raw.pointer_mut(pointer).unwrap() = Value::Null;
                }
                let req = serde_json::from_value(raw).unwrap();
                let scoped = scope(&req);
                let mut positive_tids = Vec::new();
                let positive = admitted(build_data(
                    ViewInput {
                        request: &req,
                        impressions: &scoped,
                    },
                    &[requirement(
                        fact,
                        if absent {
                            GeneralFactAccess::Optional
                        } else {
                            GeneralFactAccess::Required
                        },
                    )],
                    local(&req, HOST),
                    None,
                    KEEP,
                    &mut positive_tids,
                ));
                assert_eq!(
                    present(&positive)
                        .into_iter()
                        .filter(|value| *value)
                        .count(),
                    usize::from(!absent)
                );
                for access in [GeneralFactAccess::Optional, GeneralFactAccess::Required] {
                    let declared = GeneralFactRequirement {
                        precision: None,
                        ..requirement(fact, access)
                    };
                    let mut tids = Vec::new();
                    assert!(
                        matches!(
                            build_data(
                                ViewInput {
                                    request: &req,
                                    impressions: &scoped
                                },
                                &[declared],
                                local(&req, HOST),
                                None,
                                KEEP,
                                &mut tids,
                            ),
                            Err(GeneralError::InvalidAction)
                        ),
                        "{fact:?}, {access:?}, absent={absent}"
                    );
                }
            }
        }
    }

    #[test]
    fn compiled_accessor_identity_refuses_wrong_owner_slot_and_child() {
        assert_eq!(
            accessor::<User>(SchemaId::User, FieldId::UserId, "id"),
            Ok(())
        );
        assert_eq!(
            accessor::<User>(SchemaId::User, FieldId::UserId, "buyeruid"),
            Err(GeneralError::InvalidAction)
        );
        assert_eq!(
            accessor::<Device>(SchemaId::User, FieldId::UserId, "id"),
            Err(GeneralError::InvalidAction)
        );
        assert_eq!(
            accessor::<User>(SchemaId::Device, FieldId::DeviceIfa, "ifa"),
            Err(GeneralError::InvalidAction)
        );
        assert_eq!(
            accessor::<Geo>(SchemaId::Geo, FieldId::GeoLat, "lat"),
            Ok(())
        );
        assert_eq!(
            accessor::<User>(SchemaId::User, FieldId::UserGeo, "geo"),
            Ok(())
        );
        assert_eq!(metadata_slot::<User>("User", "geo", Geo::MODEL), Ok(()));
        assert_eq!(
            metadata_slot::<User>("User", "geo", Device::MODEL),
            Err(GeneralError::InvalidAction)
        );
        assert_eq!(
            metadata_slot::<User>("User", "other", None),
            Err(GeneralError::InvalidAction)
        );
        assert_eq!(
            metadata_slot::<User>("User", "geo", None),
            Err(GeneralError::InvalidAction)
        );
        assert_eq!(tid_bindings(), Ok(()));
    }

    #[test]
    fn compiled_accessor_rejects_swapped_rust_to_wire_associations() {
        struct SwappedUser;
        impl FieldMetadata for SwappedUser {
            const STORAGE: Storage = Storage::Typed;
            const MODEL: Option<&'static Model> = Some(&Model::new::<Self>(
                "User",
                "fake_swapped_user",
                &[
                    Field::of::<String>("id", "buyeruid", false),
                    Field::of::<String>("buyeruid", "id", false),
                ],
            ));
        }
        let model = SwappedUser::MODEL.unwrap();
        assert_eq!(model.fields.len(), 2);
        assert_eq!(
            model
                .fields
                .iter()
                .map(|field| (field.rust_name, field.name))
                .collect::<Vec<_>>(),
            [("id", "buyeruid"), ("buyeruid", "id")]
        );
        for name in ["id", "buyeruid"] {
            assert!(model.fields.iter().any(|field| field.name == name));
            assert_eq!(
                metadata_slot::<SwappedUser>("User", name, None),
                Err(GeneralError::InvalidAction)
            );
        }
    }

    #[test]
    fn compiled_disposition_refuses_each_changed_binding_component() {
        assert_eq!(
            binding(
                FieldId::UserKeywords,
                Shape::String,
                Rule::Delegate,
                None,
                None,
                Some(Delegate::UserFpd)
            ),
            Ok(())
        );
        for (shape, rule, transform, child, delegate) in [
            (
                Shape::Integer,
                Rule::Delegate,
                None,
                None,
                Some(Delegate::UserFpd),
            ),
            (Shape::String, Rule::Id, None, None, Some(Delegate::UserFpd)),
            (
                Shape::String,
                Rule::Delegate,
                Some(Transform::Ipv4),
                None,
                Some(Delegate::UserFpd),
            ),
            (
                Shape::String,
                Rule::Delegate,
                None,
                Some(SchemaId::Geo),
                Some(Delegate::UserFpd),
            ),
            (Shape::String, Rule::Delegate, None, None, None),
        ] {
            assert_eq!(
                binding(
                    FieldId::UserKeywords,
                    shape,
                    rule,
                    transform,
                    child,
                    delegate
                ),
                Err(GeneralError::InvalidAction)
            );
        }
    }

    #[test]
    fn a_later_fact_refusal_erases_selected_tids_without_reallocation() {
        let mut req = request();
        assert_eq!(req.user.as_ref().unwrap().id.as_deref(), Some("fake_user"));
        req.user.as_mut().unwrap().id = None;
        let scoped = scope(&req);
        assert_eq!(
            scoped[0].impression.ext.as_ref().unwrap().tid.as_deref(),
            Some("fake_tid_b")
        );
        assert_eq!(
            scoped[1].impression.ext.as_ref().unwrap().tid.as_deref(),
            Some("fake_tid_a")
        );
        let mut tids = Vec::with_capacity(2);
        let storage = tids.as_ptr();
        let capacity = tids.capacity();
        assert!(matches!(
            build_data(
                ViewInput {
                    request: &req,
                    impressions: &scoped
                },
                &[
                    requirement(GeneralFact::ImpressionTids, GeneralFactAccess::Optional),
                    requirement(GeneralFact::UserId, GeneralFactAccess::Required),
                ],
                local(&req, HOST),
                None,
                KEEP,
                &mut tids,
            ),
            Err(GeneralError::MissingRequiredFact)
        ));
        assert!(tids.is_empty());
        assert_eq!(tids.capacity(), capacity);
        assert!(ptr::eq(tids.as_ptr(), storage));
    }

    #[test]
    fn declared_canonical_strings_are_borrowed_without_rewriting_input() {
        let req = request();
        let before = serde_json::to_value(&req).unwrap();
        let scoped = scope(&req);
        let mut tids = Vec::with_capacity(2);
        let tid_storage = tids.as_ptr();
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
        assert_eq!(data.impression_tids.len(), scoped.len());
        assert!(ptr::eq(data.impression_tids.as_ptr(), tid_storage));
        for (fact, source) in data.impression_tids.iter().zip(&scoped) {
            assert_eq!(fact.original_index, source.original_index);
            let canonical = source
                .impression
                .ext
                .as_ref()
                .unwrap()
                .tid
                .as_deref()
                .unwrap();
            assert_eq!(fact.value, canonical);
            assert!(ptr::eq(fact.value, canonical));
        }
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
                GeneralFact::UserId
                | GeneralFact::BuyerUid
                | GeneralFact::DeviceAdvertisingId
                | GeneralFact::UserCoordinates
                | GeneralFact::DeviceCoordinates
                | GeneralFact::DeviceIpv4
                | GeneralFact::DeviceIpv6
                | GeneralFact::ImpressionTids => HostRestrictions {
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
            GeneralFact::UserKeywords
            | GeneralFact::UserId
            | GeneralFact::BuyerUid
            | GeneralFact::DeviceAdvertisingId
            | GeneralFact::DeviceIpv4
            | GeneralFact::DeviceIpv6
            | GeneralFact::SourceTid
            | GeneralFact::ImpressionTids => panic!("coordinate fixture fact"),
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
                    GeneralFact::UserKeywords
                    | GeneralFact::UserId
                    | GeneralFact::BuyerUid
                    | GeneralFact::DeviceAdvertisingId
                    | GeneralFact::DeviceIpv4
                    | GeneralFact::DeviceIpv6
                    | GeneralFact::SourceTid
                    | GeneralFact::ImpressionTids => panic!("coordinate fixture fact"),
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
        let selected_count = {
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
            data.impression_tids.len()
        };
        assert_eq!(selected_count, 2);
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
