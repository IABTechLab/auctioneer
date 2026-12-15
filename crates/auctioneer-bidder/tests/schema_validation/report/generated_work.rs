//! Generated V/factory source expression only. Native/Budget/Input/Counter
//! and S1/S2 remain with their original separate report owners.

use super::{Bodies, Refusal, StorageWorkFacts, collect_generated_helper_inputs};
use crate::schema_validation::operations::premises::generated::GeneratedWorkSource;

pub(super) fn source_projection(
    bodies: &Bodies<'_>,
    facts: StorageWorkFacts<'_>,
) -> Result<GeneratedWorkSource, Refusal> {
    // Reuse the existing sealed-body/Recipe/cap/population correspondence.
    collect_generated_helper_inputs(bodies, facts)?;
    let formats = facts
        .format_stack
        .as_ref()
        .map_err(|_error| Refusal::HelperWork)?;
    facts
        .numeric
        .generated()
        .generated_work_source(facts.histories, formats, facts.calls)
        .map_err(|_error| Refusal::HelperWork)
}
