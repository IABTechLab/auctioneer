//! Shared HTTP-egress conformance for already funded, completed engine results.

use crate::auction::CompletedResponse;
use crate::handlers::auction::render_completed_fixture;
use auctioneer_runtime::Clock;
use edgezero_core::{error::EdgeError, http::Response};

/// Use the production handler's serializer, status and egress-deadline path.
/// This does not simulate route ingress or grant module qualification. The
/// caller retains the response's funding and reports terminal completion.
///
/// # Errors
/// Returns the production HTTP builder's failure to construct a response.
pub fn render(
    completed: &mut CompletedResponse,
    clock: &(dyn Clock + Send + Sync),
) -> Result<Response, EdgeError> {
    render_completed_fixture(completed, clock)
}
