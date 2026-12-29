//! Closed contextual proposals; authorization, funding and commit stay engine-owned.

use serde::{Deserialize, Serialize};
use std::{error::Error, fmt};

/// The seven approved `OpenRTB`/`AdCOM` content contexts, never arbitrary integers.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(try_from = "i64", into = "i64")]
pub enum ContentContext {
    Video,
    Game,
    Music,
    Application,
    Text,
    Other,
    Unknown,
}

/// Fixed refusal; rejected values are neither stored nor formatted.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ContentContextError;

impl fmt::Display for ContentContextError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("content context invalid")
    }
}

impl Error for ContentContextError {}

impl TryFrom<i64> for ContentContext {
    type Error = ContentContextError;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Video),
            2 => Ok(Self::Game),
            3 => Ok(Self::Music),
            4 => Ok(Self::Application),
            5 => Ok(Self::Text),
            6 => Ok(Self::Other),
            7 => Ok(Self::Unknown),
            _ => Err(ContentContextError),
        }
    }
}

impl From<ContentContext> for i64 {
    fn from(value: ContentContext) -> Self {
        match value {
            ContentContext::Video => 1,
            ContentContext::Game => 2,
            ContentContext::Music => 3,
            ContentContext::Application => 4,
            ContentContext::Text => 5,
            ContentContext::Other => 6,
            ContentContext::Unknown => 7,
        }
    }
}

/// Only the normalized domain and existing closed context after recipient admission.
/// This record grants no access to a request, URL, raw map or protected-data fallback.
pub struct ContextualFacts<'a> {
    pub site_domain: Option<&'a str>,
    pub content_context: Option<ContentContext>,
}

/// Untrusted fill-only proposal. `None` is a no-op, never a deletion or commit grant.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ContextualPatch {
    pub site_content_context: Option<ContentContext>,
}

#[cfg(test)]
mod tests {
    use super::{ContentContext, ContentContextError};
    use serde_json::json;

    const CONTEXTS: [(i64, ContentContext); 7] = [
        (1_i64, ContentContext::Video),
        (2_i64, ContentContext::Game),
        (3_i64, ContentContext::Music),
        (4_i64, ContentContext::Application),
        (5_i64, ContentContext::Text),
        (6_i64, ContentContext::Other),
        (7_i64, ContentContext::Unknown),
    ];

    #[test]
    fn contextual_codes_decode_every_literal_without_relabeling() {
        for (code, expected) in CONTEXTS {
            assert_eq!(ContentContext::try_from(code), Ok(expected));
            assert_eq!(
                serde_json::from_value::<ContentContext>(json!(code)).unwrap(),
                expected
            );
        }
    }

    #[test]
    fn contextual_codes_serialize_as_the_exact_protocol_integers() {
        for (expected, context) in CONTEXTS {
            assert_eq!(i64::from(context), expected);
            assert_eq!(serde_json::to_value(context).unwrap(), json!(expected));
        }
    }

    #[test]
    fn contextual_codes_refuse_non_table_values_and_wrong_json_types() {
        for code in [i64::MIN, -1_i64, 0_i64, 8_i64, i64::MAX] {
            assert_eq!(ContentContext::try_from(code), Err(ContentContextError));
            let _error = serde_json::from_value::<ContentContext>(json!(code)).unwrap_err();
        }
        for invalid in [
            json!(1.0_f64),
            json!(1.5_f64),
            json!("1"),
            json!("Video"),
            json!(true),
            json!(null),
            json!({}),
            json!([]),
            json!(u64::MAX),
        ] {
            let _error = serde_json::from_value::<ContentContext>(invalid).unwrap_err();
        }
    }
}
