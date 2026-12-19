//! Discovered local policy implementation owner. Stage admission is separate.

pub use crate::general_membership::{GeneralMembership, GeneralMembershipError, GeneralSelection};

include!(concat!(env!("OUT_DIR"), "/module_general.rs"));
