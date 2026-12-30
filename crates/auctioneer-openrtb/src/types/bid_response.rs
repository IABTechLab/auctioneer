//! `BidResponse` + `SeatBid` + `Bid`.

use serde::{Deserialize, Serialize, Serializer};

use crate::ext::bid::ExtBid;

#[derive(Clone, Debug, Default, Deserialize)]
pub struct BidResponse {
    pub id: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub seatbid: Vec<SeatBid>,
    /// `nbr` — the engine's explicit terminal no-bid reason, when applicable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nbr: Option<i32>,
    /// Unspecified when empty; omitted from serialized responses in that case.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub cur: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ext: Option<serde_json::Value>,
    #[serde(flatten)]
    pub other: serde_json::Map<String, serde_json::Value>,
}

/// Borrow the original owners without constructing a second JSON tree. The
/// explicit unknown-error no-bid form carries its required empty seat array;
/// all other empty-seat/currency omission rules remain unchanged.
#[derive(Serialize)]
struct ResponseWire<'a> {
    id: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    seatbid: Option<&'a [SeatBid]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    nbr: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cur: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ext: Option<&'a serde_json::Value>,
    #[serde(flatten)]
    other: &'a serde_json::Map<String, serde_json::Value>,
}

impl Serialize for BidResponse {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        ResponseWire {
            id: &self.id,
            seatbid: (!self.seatbid.is_empty() || self.nbr == Some(0))
                .then_some(self.seatbid.as_slice()),
            nbr: self.nbr,
            cur: (!self.cur.is_empty()).then_some(self.cur.as_str()),
            ext: self.ext.as_ref(),
            other: &self.other,
        }
        .serialize(serializer)
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SeatBid {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub seat: String,
    #[serde(default, skip_serializing_if = "i32_zero")]
    pub group: i32,
    pub bid: Vec<Bid>,
    #[serde(flatten)]
    pub other: serde_json::Map<String, serde_json::Value>,
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde `skip_serializing_if` requires `fn(&T) -> bool` signature"
)]
fn i32_zero(value: &i32) -> bool {
    *value == 0_i32
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Bid {
    pub id: String,
    pub impid: String,
    pub price: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub w: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub h: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "dealid")]
    pub deal_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ext: Option<ExtBid>,
    #[serde(flatten)]
    pub other: serde_json::Map<String, serde_json::Value>,
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::test_support::round_trip;

    fn currency_response(populated: bool) -> BidResponse {
        let seatbid = if populated {
            vec![SeatBid {
                seat: "fictional-seat".into(),
                bid: vec![Bid {
                    id: "fictional-bid".into(),
                    impid: "fictional-slot".into(),
                    price: 1.5,
                    ..Default::default()
                }],
                ..Default::default()
            }]
        } else {
            Vec::new()
        };
        BidResponse {
            id: "fictional-auction".into(),
            seatbid,
            ..Default::default()
        }
    }

    fn expected_currency_response(populated: bool) -> Value {
        if populated {
            json!({"id":"fictional-auction","seatbid":[{
                "seat":"fictional-seat","bid":[{
                    "id":"fictional-bid","impid":"fictional-slot","price":1.5_f64
                }]
            }]})
        } else {
            json!({"id":"fictional-auction"})
        }
    }

    #[test]
    fn bidresponse_with_seatbid_round_trips() {
        let json = serde_json::json!({"id":"r1","seatbid":[{"seat":"fake_x","bid":[{"id":"b1","impid":"i1","price":1.23_f64}]}],"cur":"USD"});
        let resp: BidResponse = round_trip(&json);
        assert_eq!(resp.seatbid[0].seat, "fake_x");
        assert!((resp.seatbid[0].bid[0].price - 1.23).abs() < f64::EPSILON);
    }

    #[test]
    fn seat_identifier_is_optional_without_becoming_an_implicit_bidder_name() {
        let input = serde_json::json!({"id":"r", "cur":"USD", "seatbid":[
            {"bid":[{"id":"b", "impid":"i", "price":1.25_f64}]},
        ]});
        let response: BidResponse = serde_json::from_value(input.clone()).unwrap();
        assert_eq!(response.seatbid.len(), 1);
        assert!(response.seatbid[0].seat.is_empty());
        assert_eq!(response.seatbid[0].bid[0].id, "b");
        assert_eq!(serde_json::to_value(response).unwrap(), input);
    }

    #[test]
    fn default_response_currency_is_omitted() {
        for populated in [false, true] {
            let response = currency_response(populated);
            assert!(response.cur.is_empty());
            assert_eq!(
                serde_json::to_value(response).expect("serialize response"),
                expected_currency_response(populated)
            );
        }
    }

    #[test]
    fn unknown_error_no_bid_preserves_an_explicit_empty_seatbid_array() {
        let response = BidResponse {
            id: "fake_rejected_auction".into(),
            nbr: Some(0_i32),
            ext: Some(json!({"warnings": ["fake_prior_warning"]})),
            ..BidResponse::default()
        };
        assert!(response.seatbid.is_empty());
        assert!(response.cur.is_empty());
        assert_eq!(
            serde_json::to_value(&response).unwrap(),
            json!({
                "id": "fake_rejected_auction", "seatbid": [], "nbr": 0_i32,
                "ext": {"warnings": ["fake_prior_warning"]}
            })
        );
    }

    #[test]
    fn ordinary_no_live_and_post_dispatch_no_bids_keep_their_existing_omission_rules() {
        for reason in [None, Some(7_i32)] {
            let response = BidResponse {
                id: "fake_ordinary_no_bid".into(),
                nbr: reason,
                ..BidResponse::default()
            };
            let expected = reason.map_or_else(
                || json!({"id": "fake_ordinary_no_bid"}),
                |code| json!({"id": "fake_ordinary_no_bid", "nbr": code}),
            );
            assert_eq!(serde_json::to_value(response).unwrap(), expected);
        }
    }

    #[test]
    fn missing_and_empty_response_currency_normalize_to_omission() {
        for populated in [false, true] {
            for currency in [None, Some("")] {
                let expected = expected_currency_response(populated);
                let mut input = expected.clone();
                if let Some(value) = currency {
                    input["cur"] = json!(value);
                }
                let response: BidResponse = serde_json::from_value(input).expect("decode response");
                assert!(response.cur.is_empty());
                assert_eq!(
                    serde_json::to_value(response).expect("serialize response"),
                    expected
                );
            }
        }
    }

    #[test]
    fn nonempty_response_currency_preserves_exact_bytes() {
        for populated in [false, true] {
            for currency in ["USD", "EUR", "usd", " ", " USD "] {
                let mut expected = expected_currency_response(populated);
                expected["cur"] = json!(currency);
                let response: BidResponse =
                    serde_json::from_value(expected.clone()).expect("decode currency");
                assert_eq!(response.cur, currency);
                assert_eq!(
                    serde_json::to_value(response).expect("serialize response"),
                    expected
                );
            }
        }
    }

    #[test]
    fn nonstring_response_currency_stays_invalid() {
        for populated in [false, true] {
            for currency in [
                json!(null),
                json!(17_i32),
                json!(true),
                json!([]),
                json!({}),
            ] {
                let mut input = expected_currency_response(populated);
                input["cur"] = currency;
                serde_json::from_value::<BidResponse>(input)
                    .expect_err("non-string currency must not decode");
            }
        }
    }

    #[test]
    fn clearing_explicit_response_currency_removes_the_wire_field() {
        for populated in [false, true] {
            let mut response = currency_response(populated);
            response.cur = "USD".into();
            let before = serde_json::to_value(&response).expect("serialize explicit USD");
            assert_eq!(before.get("cur"), Some(&json!("USD")));
            response.cur.clear();
            assert_eq!(
                serde_json::to_value(response).expect("serialize cleared currency"),
                expected_currency_response(populated)
            );
        }
    }
}
