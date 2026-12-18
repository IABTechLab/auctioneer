//! Caller arithmetic over the existing checked observation and helper kernels.
//! Inputs and results are conditional DATA, not source, layout or target facts.

use super::{
    CurrentPremiseObservation, NodeBound, NodeOperands, Refusal, Reporting, RetainInput,
    RetirementShell, Shell, Transfer, WorkLedger, helpers,
};

pub(in crate::schema_validation) struct Observation<'a>(&'a CurrentPremiseObservation);

impl<'observation> Observation<'observation> {
    pub(super) fn new(current: &'observation CurrentPremiseObservation) -> Self {
        Self(current)
    }

    pub(in crate::schema_validation) fn shell(
        &self,
        kind: Shell,
        calls: u64,
        transfers: &[Transfer],
    ) -> Result<WorkLedger, Refusal> {
        helpers::shell(&self.0.constants, kind, calls, transfers)
            .map_err(|_error| Refusal::HelperWork)
    }

    pub(in crate::schema_validation) fn representation_transfers(
        &self,
        transfers: &[Transfer],
    ) -> Result<WorkLedger, Refusal> {
        super::check_constants(&self.0.constants)?;
        helpers::representation_transfers(transfers).map_err(|_error| Refusal::HelperWork)
    }

    pub(in crate::schema_validation) fn reporting(
        &self,
        operation: Reporting<'_>,
    ) -> Result<WorkLedger, Refusal> {
        helpers::reporting(&self.0.constants, operation).map_err(|_error| Refusal::HelperWork)
    }

    pub(in crate::schema_validation) fn retain(
        &self,
        input: RetainInput,
    ) -> Result<WorkLedger, Refusal> {
        helpers::retain(&self.0.constants, input).map_err(|_error| Refusal::HelperWork)
    }

    pub(in crate::schema_validation) fn retirement(
        &self,
        kind: RetirementShell,
        children: &[WorkLedger],
    ) -> Result<WorkLedger, Refusal> {
        helpers::retirement(&self.0.constants, kind, children).map_err(|_error| Refusal::HelperWork)
    }

    pub(in crate::schema_validation) fn node_bound(
        &self,
        input: NodeOperands,
    ) -> Result<NodeBound, Refusal> {
        super::check_constants(&self.0.constants)?;
        helpers::node_bound(input).map_err(|_error| Refusal::HelperWork)
    }
}
