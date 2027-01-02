//! Sealed-decoder conformance for this implementation's registered factory.

use crate::response_budget::{NoContentPolicy, response_budget_tests};
use auctioneer_provider::{Bidder, compiled_bidders};

fn bidder() -> Box<dyn Bidder> {
    let registration = compiled_bidders()
        .iter()
        .find(|row| row.key == "generic")
        .expect("the owning factory must be linked under its declared feature");
    (registration.factory)()
}

response_budget_tests!(
    bidder,
    "https://generic.example/openrtb2/auction",
    NoContentPolicy::SkipBody
);
