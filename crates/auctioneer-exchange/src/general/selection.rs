//! One prepaid, tainting selection transaction for response-stage masks.

use auctioneer_provider::general::{
    AggregateActions, AggregateFacts, FinalFacts, GeneralError, GeneralModule, RawResponseActions,
    RawResponseFacts,
};

/// Only an explicit commit exposes a mask; discarded scratch is never a selection.
#[derive(Debug, Eq, PartialEq)]
pub(super) enum ResponseOutcome<'scratch> {
    Committed(&'scratch [bool]),
    Discarded(GeneralError),
}

#[derive(Debug, Eq, PartialEq)]
pub(super) enum ObservationOutcome {
    Observed,
    Discarded(GeneralError),
}

pub(super) fn raw_response<'scratch>(
    module: &dyn GeneralModule,
    facts: &RawResponseFacts<'_>,
    scope: &[usize],
    keep: &'scratch mut [bool],
) -> Result<ResponseOutcome<'scratch>, GeneralError> {
    if facts.candidates.len() != scope.len()
        || facts
            .candidates
            .iter()
            .zip(scope)
            .any(|(candidate, index)| {
                candidate.original_index != *index
                    || candidate.receiver.original_index != facts.receiver.original_index
                    || candidate.receiver.requested != facts.receiver.requested
                    || candidate.receiver.canonical != facts.receiver.canonical
            })
    {
        return Err(GeneralError::InvalidAction);
    }
    let mut selection = Selection::new(scope, keep)?;
    let callback = module.raw_bidder_response(facts, &mut selection);
    match selection.finish(callback) {
        Ok(mask) => Ok(ResponseOutcome::Committed(mask)),
        Err(error) => Ok(ResponseOutcome::Discarded(error)),
    }
}

pub(super) fn aggregate_response<'scratch>(
    module: &dyn GeneralModule,
    facts: &AggregateFacts<'_>,
    scope: &[usize],
    keep: &'scratch mut [bool],
) -> Result<ResponseOutcome<'scratch>, GeneralError> {
    if facts.candidates.len() != scope.len()
        || facts
            .candidates
            .iter()
            .zip(scope)
            .any(|(candidate, index)| candidate.original_index != *index)
    {
        return Err(GeneralError::InvalidAction);
    }
    let mut selection = Selection::new(scope, keep)?;
    let callback = module.all_processed_bid_responses(facts, &mut selection);
    match selection.finish(callback) {
        Ok(mask) => Ok(ResponseOutcome::Committed(mask)),
        Err(error) => Ok(ResponseOutcome::Discarded(error)),
    }
}

pub(super) fn observe_final(
    module: &dyn GeneralModule,
    facts: &FinalFacts<'_>,
) -> ObservationOutcome {
    match module.auction_response(facts) {
        Ok(()) => ObservationOutcome::Observed,
        Err(error) => ObservationOutcome::Discarded(error),
    }
}

struct Selection<'scope, 'scratch> {
    scope: &'scope [usize],
    keep: &'scratch mut [bool],
    // The caller's qualified stage peak includes one population-sized work mask.
    selected: Vec<bool>,
    refusal: Option<GeneralError>,
}

impl<'scope, 'scratch> Selection<'scope, 'scratch> {
    fn new(scope: &'scope [usize], keep: &'scratch mut [bool]) -> Result<Self, GeneralError> {
        if keep.len() != scope.len() {
            return Err(GeneralError::CapacityUnavailable);
        }
        if scope
            .iter()
            .zip(scope.iter().skip(1))
            .any(|(earlier, later)| earlier >= later)
        {
            return Err(GeneralError::InvalidAction);
        }
        let mut selected = Vec::new();
        selected
            .try_reserve_exact(scope.len())
            .map_err(|_error| GeneralError::CapacityUnavailable)?;
        selected.resize(scope.len(), false);
        keep.fill(true);
        Ok(Self {
            scope,
            keep,
            selected,
            refusal: None,
        })
    }

    fn validate_indices(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
        if let Some(error) = self.refusal {
            return Err(error);
        }
        let invalid = indices.len() > self.scope.len()
            || indices
                .iter()
                .any(|value| self.scope.binary_search(value).is_err());
        if invalid {
            self.refusal = Some(GeneralError::InvalidAction);
            return Err(GeneralError::InvalidAction);
        }
        Ok(())
    }

    fn restrict(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
        self.validate_indices(indices)?;
        self.selected.fill(false);
        for index in indices {
            let position = self
                .scope
                .binary_search(index)
                .map_err(|_error| GeneralError::InvalidAction)?;
            let selected = self
                .selected
                .get_mut(position)
                .ok_or(GeneralError::CapacityUnavailable)?;
            *selected = true;
        }
        for (retained, selected) in self.keep.iter_mut().zip(&self.selected) {
            *retained &= *selected;
        }
        Ok(())
    }

    fn exclude_indices(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
        self.validate_indices(indices)?;
        for index in indices {
            let position = self
                .scope
                .binary_search(index)
                .map_err(|_error| GeneralError::InvalidAction)?;
            let retained = self
                .keep
                .get_mut(position)
                .ok_or(GeneralError::CapacityUnavailable)?;
            *retained = false;
        }
        Ok(())
    }

    fn finish(self, callback: Result<(), GeneralError>) -> Result<&'scratch [bool], GeneralError> {
        if let Some(error) = self.refusal.or(callback.err()) {
            self.keep.fill(false);
            return Err(error);
        }
        Ok(self.keep)
    }
}

impl RawResponseActions for Selection<'_, '_> {
    fn restrict_to(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
        self.restrict(indices)
    }

    fn exclude(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
        self.exclude_indices(indices)
    }
}

impl AggregateActions for Selection<'_, '_> {
    fn restrict_to(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
        self.restrict(indices)
    }

    fn exclude(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
        self.exclude_indices(indices)
    }
}

#[cfg(any(test, feature = "test-support"))]
pub(super) const fn layouts() -> [super::LayoutRow; 3] {
    [
        super::layout::<Selection<'static, 'static>>("Selection"),
        super::layout::<ResponseOutcome<'static>>("ResponseOutcome"),
        super::layout::<ObservationOutcome>("ObservationOutcome"),
    ]
}

#[cfg(test)]
mod tests {
    use super::{
        ObservationOutcome, ResponseOutcome, Selection, aggregate_response, observe_final,
        raw_response,
    };
    use auctioneer_config_data::types::MediaType;
    use auctioneer_provider::general::{
        AggregateActions, AggregateFacts, CandidateFacts, FinalFacts, GeneralError, GeneralModule,
        RawResponseActions, RawResponseFacts, ReceiverFacts,
    };
    use auctioneer_provider::test_support::fake_general::{
        FakeGeneral, FakeGeneralProgram, SelectionProgram,
    };
    use std::ptr;
    use std::sync::atomic::{AtomicBool, Ordering};

    const SCOPE: [usize; 4] = [1, 2, 11, 14];

    #[derive(Clone, Copy)]
    enum ResponseStage {
        Raw,
        Aggregate,
    }

    fn receiver() -> ReceiverFacts<'static> {
        ReceiverFacts {
            original_index: 3,
            requested: "fake_alias",
            canonical: "fake_bidder",
        }
    }

    fn candidate(original_index: usize) -> CandidateFacts<'static> {
        CandidateFacts {
            original_index,
            receiver: receiver(),
            impression_index: 5,
            media: MediaType::Banner,
            advertiser_domains: Some(&["advertiser.example"]),
            categories: Some(&["IAB1"]),
            taxonomy: Some(1),
            attributes: Some(&[2]),
            deal_id: Some("fake_deal"),
        }
    }

    fn candidates() -> [CandidateFacts<'static>; 4] {
        [candidate(1), candidate(2), candidate(11), candidate(14)]
    }

    fn assert_original_candidates(input: &[CandidateFacts<'_>]) {
        assert_eq!(input.len(), 4);
        assert_eq!(input[0].original_index, 1);
        assert_eq!(input[1].original_index, 2);
        assert_eq!(input[2].original_index, 11);
        assert_eq!(input[3].original_index, 14);
    }

    fn invoke_response<'scratch>(
        stage: ResponseStage,
        module: &dyn GeneralModule,
        input: &[CandidateFacts<'_>],
        scope: &[usize],
        scratch: &'scratch mut [bool],
    ) -> Result<ResponseOutcome<'scratch>, GeneralError> {
        match stage {
            ResponseStage::Raw => raw_response(
                module,
                &RawResponseFacts {
                    receiver: receiver(),
                    candidates: input,
                    blocking_state: None,
                },
                scope,
                scratch,
            ),
            ResponseStage::Aggregate => aggregate_response(
                module,
                &AggregateFacts {
                    candidates: input,
                    blocking_states: &[],
                },
                scope,
                scratch,
            ),
        }
    }

    #[test]
    fn unmodified_selection_preserves_original_scope_and_prepaid_storage() {
        let before = SCOPE;
        let mut scratch = [false; 4];
        let storage = scratch.as_ptr();
        let selected = Selection::new(&SCOPE, &mut scratch)
            .unwrap()
            .finish(Ok(()))
            .unwrap();
        assert_eq!(selected, [true, true, true, true]);
        assert!(ptr::eq(selected.as_ptr(), storage));
        assert_eq!(SCOPE, before);
        let mut empty = [];
        assert!(
            Selection::new(&[], &mut empty)
                .unwrap()
                .finish(Ok(()))
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn selection_requires_monotonic_ids_before_entering_a_response_module() {
        for scope in [[2, 7, 11, 14], [7, 2, 11, 14], [2, 7, 7, 14]] {
            let mut scratch = [false; 4];
            let result = Selection::new(&scope, &mut scratch);
            if scope == [2, 7, 11, 14] {
                result.expect("strictly increasing sparse scope is admitted");
            } else {
                assert_eq!(result.err(), Some(GeneralError::InvalidAction));
            }
        }
    }

    #[test]
    fn selection_requires_exact_workspace_and_unique_original_indices() {
        for length in [3, 5] {
            let mut scratch = vec![false; length];
            assert_eq!(
                Selection::new(&SCOPE, &mut scratch).err(),
                Some(GeneralError::CapacityUnavailable)
            );
        }
        let mut scratch = [false; 4];
        Selection::new(&SCOPE, &mut scratch).expect("the adjacent unique scope is admitted");
        assert_eq!(
            Selection::new(&[1, 2, 1, 14], &mut scratch).err(),
            Some(GeneralError::InvalidAction)
        );
    }

    #[test]
    fn large_sparse_reversed_masks_accept_duplicates_without_resurrection() {
        let count: usize = 0x0001_0000;
        let last = count.checked_sub(1).unwrap();
        let scope: Vec<_> = (0..count)
            .map(|index| index.checked_mul(3).unwrap())
            .collect();
        let indices: Vec<_> = scope.iter().rev().step_by(2).copied().collect();
        let mut scratch = vec![false; count];
        let mut selection = Selection::new(&scope, &mut scratch).unwrap();
        selection.restrict(&indices).unwrap();
        selection
            .exclude_indices(&[scope[last], scope[last]])
            .unwrap();
        selection.restrict(&indices).unwrap();
        let mask = selection.finish(Ok(())).unwrap();
        assert_eq!(
            mask.iter().filter(|kept| **kept).count(),
            count.checked_div(2).unwrap().checked_sub(1).unwrap()
        );
        for (index, kept) in mask.iter().enumerate() {
            assert_eq!(*kept, !index.is_multiple_of(2) && index != last);
        }
    }

    #[test]
    fn repeated_restrictions_intersect_without_reordering_or_resurrection() {
        let mut scratch = [false; 4];
        let mut selection = Selection::new(&SCOPE, &mut scratch).unwrap();
        selection.restrict(&[11, 1]).unwrap();
        selection.exclude_indices(&[1]).unwrap();
        selection.restrict(&[14, 11, 1]).unwrap();
        assert_eq!(
            selection.finish(Ok(())).unwrap(),
            [false, false, true, false]
        );
        assert_eq!(SCOPE, [1, 2, 11, 14]);
        let mut narrowed_scratch = [false; 4];
        let mut narrowed_selection = Selection::new(&SCOPE, &mut narrowed_scratch).unwrap();
        narrowed_selection.restrict(&[1, 11]).unwrap();
        narrowed_selection.restrict(&[11, 14]).unwrap();
        assert_eq!(
            narrowed_selection.finish(Ok(())).unwrap(),
            [false, false, true, false]
        );
    }

    #[test]
    fn repeated_in_range_indices_are_idempotent_in_both_response_sinks() {
        for aggregate in [false, true] {
            let mut scratch = [false; 4];
            let mut selection = Selection::new(&SCOPE, &mut scratch).unwrap();
            if aggregate {
                let sink: &mut dyn AggregateActions = &mut selection;
                sink.restrict_to(&[11, 1, 1, 11]).unwrap();
                sink.exclude(&[1, 1]).unwrap();
            } else {
                let sink: &mut dyn RawResponseActions = &mut selection;
                sink.restrict_to(&[11, 1, 1, 11]).unwrap();
                sink.exclude(&[1, 1]).unwrap();
            }
            assert_eq!(
                selection.finish(Ok(())).unwrap(),
                [false, false, true, false]
            );
            assert_eq!(SCOPE, [1, 2, 11, 14]);
        }
    }

    #[test]
    fn overlength_repeated_indices_taint_without_changing_the_original_scope() {
        for restrict in [false, true] {
            let mut scratch = [false; 4];
            let mut selection = Selection::new(&SCOPE, &mut scratch).unwrap();
            let result = if restrict {
                selection.restrict(&[1, 1, 1, 1, 1])
            } else {
                selection.exclude_indices(&[1, 1, 1, 1, 1])
            };
            assert_eq!(result, Err(GeneralError::InvalidAction));
            assert_eq!(
                selection.finish(Ok(())).err(),
                Some(GeneralError::InvalidAction)
            );
            assert_eq!(scratch, [false; 4]);
            assert_eq!(SCOPE, [1, 2, 11, 14]);
        }
    }

    #[test]
    fn ignored_invalid_restriction_taints_the_whole_transaction() {
        for invalid in [&[11, 99][..], &[1, 1, 1, 1, 1][..]] {
            let mut scratch = [false; 4];
            let mut selection = Selection::new(&SCOPE, &mut scratch).unwrap();
            selection.exclude_indices(&[2]).unwrap();
            assert_eq!(
                selection.restrict(invalid),
                Err(GeneralError::InvalidAction)
            );
            assert_eq!(selection.restrict(&[11]), Err(GeneralError::InvalidAction));
            assert_eq!(
                selection.finish(Ok(())).err(),
                Some(GeneralError::InvalidAction)
            );
            assert_eq!(scratch, [false; 4]);
        }
    }

    #[test]
    fn ignored_invalid_exclusion_taints_even_after_a_valid_restriction() {
        for invalid in [&[1, 99][..], &[2, 2, 2, 2, 2][..]] {
            let mut scratch = [false; 4];
            let mut selection = Selection::new(&SCOPE, &mut scratch).unwrap();
            selection.restrict(&[1, 11]).unwrap();
            assert_eq!(
                selection.exclude_indices(invalid),
                Err(GeneralError::InvalidAction)
            );
            assert_eq!(
                selection.exclude_indices(&[]),
                Err(GeneralError::InvalidAction)
            );
            assert_eq!(
                selection.finish(Ok(())).err(),
                Some(GeneralError::InvalidAction)
            );
            assert_eq!(scratch, [false; 4]);
        }
    }

    #[test]
    fn callback_failure_discards_a_valid_staged_mask() {
        let mut scratch = [false; 4];
        let mut selection = Selection::new(&SCOPE, &mut scratch).unwrap();
        selection.exclude_indices(&[2, 14]).unwrap();
        assert_eq!(
            selection.finish(Err(GeneralError::TaxonomyConflict)).err(),
            Some(GeneralError::TaxonomyConflict)
        );
        assert_eq!(scratch, [false; 4]);
        assert_eq!(SCOPE, [1, 2, 11, 14]);
    }

    #[test]
    fn empty_restriction_is_a_valid_empty_mask_not_an_auction_rejection() {
        let mut scratch = [false; 4];
        let mut selection = Selection::new(&SCOPE, &mut scratch).unwrap();
        selection.exclude_indices(&[]).unwrap();
        selection.restrict(&[]).unwrap();
        assert_eq!(selection.finish(Ok(())).unwrap(), [false; 4]);
    }

    #[test]
    fn raw_and_aggregate_sinks_share_the_same_original_index_mask() {
        let mut raw_scratch = [false; 4];
        let mut raw = Selection::new(&SCOPE, &mut raw_scratch).unwrap();
        let raw_sink: &mut dyn RawResponseActions = &mut raw;
        raw_sink.restrict_to(&[11, 1]).unwrap();
        raw_sink.exclude(&[1]).unwrap();
        assert_eq!(raw.finish(Ok(())).unwrap(), [false, false, true, false]);
        let mut aggregate_scratch = [false; 4];
        let mut aggregate = Selection::new(&SCOPE, &mut aggregate_scratch).unwrap();
        let aggregate_sink: &mut dyn AggregateActions = &mut aggregate;
        aggregate_sink.restrict_to(&[11, 1]).unwrap();
        aggregate_sink.exclude(&[1]).unwrap();
        assert_eq!(
            aggregate.finish(Ok(())).unwrap(),
            [false, false, true, false]
        );
    }

    #[test]
    fn raw_controller_commits_original_candidate_mask() {
        let input = candidates();
        let observed = AtomicBool::new(false);
        let hook = |facts: &RawResponseFacts<'_>, actions: &mut dyn RawResponseActions| {
            observed.store(
                facts.receiver.original_index == 3
                    && facts.receiver.requested == "fake_alias"
                    && facts.receiver.canonical == "fake_bidder"
                    && facts.candidates.len() == 4
                    && facts.candidates[2].original_index == 11,
                Ordering::Relaxed,
            );
            actions.restrict_to(&[14, 1])
        };
        let module = FakeGeneral {
            raw_response: Some(&hook),
            ..FakeGeneral::default()
        };
        let mut scratch = [false; 4];
        let storage = scratch.as_ptr();
        assert_eq!(input.len(), 4);
        assert_eq!(input[0].original_index, 1);
        assert_eq!(input[3].original_index, 14);
        assert!(!observed.load(Ordering::Relaxed));
        let outcome = invoke_response(ResponseStage::Raw, &module, &input, &SCOPE, &mut scratch)
            .expect("valid raw setup");
        assert_eq!(
            outcome,
            ResponseOutcome::Committed(&[true, false, false, true])
        );
        let ResponseOutcome::Committed(mask) = outcome else {
            panic!("a valid selection must commit its mask");
        };
        assert!(ptr::eq(mask.as_ptr(), storage));
        assert!(observed.load(Ordering::Relaxed));
        assert_eq!(input[0].original_index, 1);
        assert_eq!(input[3].original_index, 14);
    }

    #[test]
    fn aggregate_controller_commits_original_candidate_mask() {
        let mut input = candidates();
        input[1].receiver = ReceiverFacts {
            original_index: 8,
            requested: "fake_other_alias",
            canonical: "fake_other_bidder",
        };
        let observed = AtomicBool::new(false);
        let hook = |facts: &AggregateFacts<'_>, actions: &mut dyn AggregateActions| {
            assert_eq!(facts.candidates.len(), 4);
            observed.store(
                facts.candidates.len() == 4
                    && facts.candidates[1].receiver.original_index == 8
                    && facts.candidates[2].original_index == 11,
                Ordering::Relaxed,
            );
            actions.restrict_to(&[11, 2])
        };
        let module = FakeGeneral {
            aggregate: Some(&hook),
            ..FakeGeneral::default()
        };
        let mut scratch = [false; 4];
        let storage = scratch.as_ptr();
        assert_eq!(input.len(), 4);
        assert_eq!(input[1].original_index, 2);
        assert_eq!(input[1].receiver.original_index, 8);
        assert!(!observed.load(Ordering::Relaxed));
        let outcome = invoke_response(
            ResponseStage::Aggregate,
            &module,
            &input,
            &SCOPE,
            &mut scratch,
        )
        .expect("valid aggregate setup");
        assert_eq!(
            outcome,
            ResponseOutcome::Committed(&[false, true, true, false])
        );
        let ResponseOutcome::Committed(mask) = outcome else {
            panic!("a valid aggregate selection must commit its mask");
        };
        assert!(ptr::eq(mask.as_ptr(), storage));
        assert!(observed.load(Ordering::Relaxed));
        assert_eq!(input[1].original_index, 2);
        assert_eq!(input[1].receiver.original_index, 8);
    }

    #[test]
    fn response_controllers_discard_callback_error_after_valid_action() {
        for stage in [ResponseStage::Raw, ResponseStage::Aggregate] {
            let input = candidates();
            let observed = AtomicBool::new(false);
            let raw = |_facts: &RawResponseFacts<'_>, actions: &mut dyn RawResponseActions| {
                actions.exclude(&[2, 14])?;
                observed.store(true, Ordering::Relaxed);
                Err(GeneralError::CapacityUnavailable)
            };
            let aggregate = |_facts: &AggregateFacts<'_>, actions: &mut dyn AggregateActions| {
                actions.exclude(&[2, 14])?;
                observed.store(true, Ordering::Relaxed);
                Err(GeneralError::CapacityUnavailable)
            };
            let module = FakeGeneral {
                raw_response: Some(&raw),
                aggregate: Some(&aggregate),
                ..FakeGeneral::default()
            };
            let mut committed = [true; 4];
            let mut scratch = [false; 4];
            assert_eq!(committed, [true, true, true, true]);
            assert_eq!(input[1].original_index, 2);
            assert_eq!(input[3].original_index, 14);
            match invoke_response(stage, &module, &input, &SCOPE, &mut scratch)
                .expect("callback errors are not setup failures")
            {
                ResponseOutcome::Committed(mask) => committed.copy_from_slice(mask),
                ResponseOutcome::Discarded(error) => {
                    assert_eq!(error, GeneralError::CapacityUnavailable);
                }
            }
            assert!(observed.load(Ordering::Relaxed));
            assert_eq!(scratch, [false, false, false, false]);
            assert_eq!(committed, [true, true, true, true]);
            assert_eq!(input[1].original_index, 2);
            assert_eq!(input[3].original_index, 14);
        }
    }

    #[test]
    fn response_controllers_discard_ignored_invalid_action() {
        for stage in [ResponseStage::Raw, ResponseStage::Aggregate] {
            let input = candidates();
            let observed = AtomicBool::new(false);
            let raw = |_facts: &RawResponseFacts<'_>, actions: &mut dyn RawResponseActions| {
                actions.restrict_to(&[1, 11])?;
                let _ignored = actions.exclude(&[99]);
                observed.store(true, Ordering::Relaxed);
                Ok(())
            };
            let aggregate = |_facts: &AggregateFacts<'_>, actions: &mut dyn AggregateActions| {
                actions.restrict_to(&[1, 11])?;
                let _ignored = actions.exclude(&[99]);
                observed.store(true, Ordering::Relaxed);
                Ok(())
            };
            let module = FakeGeneral {
                raw_response: Some(&raw),
                aggregate: Some(&aggregate),
                ..FakeGeneral::default()
            };
            let mut committed = [true; 4];
            let mut scratch = [false; 4];
            assert_eq!(committed, [true, true, true, true]);
            assert_eq!(input[0].original_index, 1);
            assert_eq!(input[2].original_index, 11);
            match invoke_response(stage, &module, &input, &SCOPE, &mut scratch)
                .expect("invalid callback actions are not setup failures")
            {
                ResponseOutcome::Committed(mask) => committed.copy_from_slice(mask),
                ResponseOutcome::Discarded(error) => {
                    assert_eq!(error, GeneralError::InvalidAction);
                }
            }
            assert!(observed.load(Ordering::Relaxed));
            assert_eq!(scratch, [false, false, false, false]);
            assert_eq!(committed, [true, true, true, true]);
            assert_eq!(input[0].original_index, 1);
            assert_eq!(input[2].original_index, 11);
        }
    }

    #[test]
    fn response_controllers_do_not_resurrect_or_renumber_candidates() {
        for stage in [ResponseStage::Raw, ResponseStage::Aggregate] {
            let input = candidates();
            let raw = |_facts: &RawResponseFacts<'_>, actions: &mut dyn RawResponseActions| {
                actions.restrict_to(&[11, 1])?;
                actions.exclude(&[1])?;
                actions.restrict_to(&[14, 11, 1])
            };
            let aggregate = |_facts: &AggregateFacts<'_>, actions: &mut dyn AggregateActions| {
                actions.restrict_to(&[11, 1])?;
                actions.exclude(&[1])?;
                actions.restrict_to(&[14, 11, 1])
            };
            let module = FakeGeneral {
                raw_response: Some(&raw),
                aggregate: Some(&aggregate),
                ..FakeGeneral::default()
            };
            let mut scratch = [false; 4];
            assert_eq!(input[0].original_index, 1);
            assert_eq!(input[1].original_index, 2);
            assert_eq!(input[2].original_index, 11);
            assert_eq!(input[3].original_index, 14);
            assert_eq!(
                invoke_response(stage, &module, &input, &SCOPE, &mut scratch),
                Ok(ResponseOutcome::Committed(&[false, false, true, false]))
            );
            assert_eq!(input[0].original_index, 1);
            assert_eq!(input[1].original_index, 2);
            assert_eq!(input[2].original_index, 11);
            assert_eq!(input[3].original_index, 14);
        }
    }

    #[test]
    fn response_controllers_commit_a_valid_empty_selection() {
        let input = [candidate(11)];
        let module = FakeGeneral {
            program: Some(FakeGeneralProgram {
                raw_response: SelectionProgram::Exclude(11),
                aggregate: SelectionProgram::Exclude(11),
                ..FakeGeneralProgram::default()
            }),
            ..FakeGeneral::default()
        };
        for stage in [ResponseStage::Raw, ResponseStage::Aggregate] {
            let mut scratch = [false];
            assert_eq!(input.len(), 1);
            assert_eq!(input[0].original_index, 11);
            assert_eq!(
                invoke_response(stage, &module, &input, &[11], &mut scratch),
                Ok(ResponseOutcome::Committed(&[false]))
            );
            assert_eq!(input.len(), 1);
            assert_eq!(input[0].original_index, 11);
        }
    }

    #[test]
    fn raw_controller_refuses_foreign_receiver_before_callback() {
        let input = candidates();
        let called = AtomicBool::new(false);
        let hook = |_facts: &RawResponseFacts<'_>, _actions: &mut dyn RawResponseActions| {
            called.store(true, Ordering::Relaxed);
            Ok(())
        };
        let module = FakeGeneral {
            raw_response: Some(&hook),
            ..FakeGeneral::default()
        };
        assert_eq!(input[0].receiver.original_index, 3);
        assert_eq!(input[0].receiver.requested, "fake_alias");
        assert_eq!(input[0].receiver.canonical, "fake_bidder");
        for foreign_receiver in [
            ReceiverFacts {
                original_index: 8,
                ..receiver()
            },
            ReceiverFacts {
                requested: "fake_other_alias",
                ..receiver()
            },
            ReceiverFacts {
                canonical: "fake_other_bidder",
                ..receiver()
            },
        ] {
            let facts = RawResponseFacts {
                receiver: foreign_receiver,
                candidates: &input,
                blocking_state: None,
            };
            let mut scratch = [true, false, true, false];
            assert!(!called.load(Ordering::Relaxed));
            assert_eq!(
                raw_response(&module, &facts, &SCOPE, &mut scratch),
                Err(GeneralError::InvalidAction)
            );
            assert!(!called.load(Ordering::Relaxed));
            assert_eq!(scratch, [true, false, true, false]);
            assert_eq!(input[0].receiver.original_index, 3);
            assert_eq!(input[0].receiver.requested, "fake_alias");
            assert_eq!(input[0].receiver.canonical, "fake_bidder");
            let valid_facts = RawResponseFacts {
                receiver: receiver(),
                candidates: &input,
                blocking_state: None,
            };
            assert_eq!(
                raw_response(&module, &valid_facts, &SCOPE, &mut scratch),
                Ok(ResponseOutcome::Committed(&[true, true, true, true]))
            );
            assert!(called.load(Ordering::Relaxed));
            called.store(false, Ordering::Relaxed);
        }
    }

    #[test]
    fn raw_controller_checks_later_candidates_for_each_receiver_binding() {
        let called = AtomicBool::new(false);
        let hook = |_facts: &RawResponseFacts<'_>, _actions: &mut dyn RawResponseActions| {
            called.store(true, Ordering::Relaxed);
            Ok(())
        };
        let module = FakeGeneral {
            raw_response: Some(&hook),
            ..FakeGeneral::default()
        };
        for foreign in [
            ReceiverFacts {
                original_index: 8,
                ..receiver()
            },
            ReceiverFacts {
                requested: "fake_other_alias",
                ..receiver()
            },
            ReceiverFacts {
                canonical: "fake_other_bidder",
                ..receiver()
            },
        ] {
            let expected = receiver_identity(&foreign);
            let mut input = candidates();
            assert_eq!(input.len(), 4);
            input[3].receiver = foreign;
            assert_eq!(
                receiver_identity(&input[0].receiver),
                (3, "fake_alias", "fake_bidder"),
            );
            assert_eq!(receiver_identity(&input[3].receiver), expected,);
            let mut scratch = [true, false, true, false];
            assert!(!called.load(Ordering::Relaxed));
            assert_eq!(
                raw_response(
                    &module,
                    &RawResponseFacts {
                        receiver: receiver(),
                        candidates: &input,
                        blocking_state: None
                    },
                    &SCOPE,
                    &mut scratch,
                ),
                Err(GeneralError::InvalidAction),
            );
            assert!(!called.load(Ordering::Relaxed));
            assert_eq!(scratch, [true, false, true, false]);
            assert_eq!(receiver_identity(&input[3].receiver), expected,);
            input[3].receiver = receiver();
            assert_eq!(
                raw_response(
                    &module,
                    &RawResponseFacts {
                        receiver: receiver(),
                        candidates: &input,
                        blocking_state: None
                    },
                    &SCOPE,
                    &mut scratch,
                ),
                Ok(ResponseOutcome::Committed(&[true, true, true, true])),
            );
            assert!(called.load(Ordering::Relaxed));
            called.store(false, Ordering::Relaxed);
        }
    }

    fn receiver_identity<'facts>(
        facts: &ReceiverFacts<'facts>,
    ) -> (usize, &'facts str, &'facts str) {
        (facts.original_index, facts.requested, facts.canonical)
    }

    #[test]
    fn response_controllers_refuse_workspace_length_before_callback() {
        let input = candidates();
        for stage in [ResponseStage::Raw, ResponseStage::Aggregate] {
            let called = AtomicBool::new(false);
            let raw = |_facts: &RawResponseFacts<'_>, _actions: &mut dyn RawResponseActions| {
                called.store(true, Ordering::Relaxed);
                Ok(())
            };
            let aggregate = |_facts: &AggregateFacts<'_>, _actions: &mut dyn AggregateActions| {
                called.store(true, Ordering::Relaxed);
                Ok(())
            };
            let module = FakeGeneral {
                raw_response: Some(&raw),
                aggregate: Some(&aggregate),
                ..FakeGeneral::default()
            };
            let mut short = [true, false, true];
            let mut long = [true, false, true, false, true];
            assert_eq!(input.len(), 4);
            assert_eq!(short, [true, false, true]);
            assert_eq!(long, [true, false, true, false, true]);
            assert!(!called.load(Ordering::Relaxed));
            assert_eq!(
                invoke_response(stage, &module, &input, &SCOPE, &mut short),
                Err(GeneralError::CapacityUnavailable)
            );
            assert!(!called.load(Ordering::Relaxed));
            assert_eq!(short, [true, false, true]);
            assert_eq!(
                invoke_response(stage, &module, &input, &SCOPE, &mut long),
                Err(GeneralError::CapacityUnavailable)
            );
            assert!(!called.load(Ordering::Relaxed));
            assert_eq!(short, [true, false, true]);
            assert_eq!(long, [true, false, true, false, true]);
            assert_eq!(input.len(), 4);
            let mut valid_scratch = [true, false, true, false];
            assert_eq!(valid_scratch, [true, false, true, false]);
            assert_eq!(
                invoke_response(stage, &module, &input, &SCOPE, &mut valid_scratch),
                Ok(ResponseOutcome::Committed(&[true, true, true, true]))
            );
            assert!(called.load(Ordering::Relaxed));
        }
    }

    #[test]
    fn response_controllers_refuse_duplicate_or_mismatched_scope_before_callback() {
        for stage in [ResponseStage::Raw, ResponseStage::Aggregate] {
            let input = candidates();
            let called = AtomicBool::new(false);
            let raw = |_facts: &RawResponseFacts<'_>, _actions: &mut dyn RawResponseActions| {
                called.store(true, Ordering::Relaxed);
                Ok(())
            };
            let aggregate = |_facts: &AggregateFacts<'_>, _actions: &mut dyn AggregateActions| {
                called.store(true, Ordering::Relaxed);
                Ok(())
            };
            let module = FakeGeneral {
                raw_response: Some(&raw),
                aggregate: Some(&aggregate),
                ..FakeGeneral::default()
            };
            let mut duplicate_input = candidates();
            assert_eq!(duplicate_input[2].original_index, 11);
            duplicate_input[2].original_index = 1;
            assert_eq!(duplicate_input[2].original_index, 1);
            let mut scratch = [true, false, true, false];
            assert!(!called.load(Ordering::Relaxed));
            assert_eq!(
                invoke_response(
                    stage,
                    &module,
                    &duplicate_input,
                    &[1, 2, 1, 14],
                    &mut scratch
                ),
                Err(GeneralError::InvalidAction)
            );
            assert!(!called.load(Ordering::Relaxed));
            assert_eq!(scratch, [true, false, true, false]);
            assert_original_candidates(&input);
            for mismatched_scope in [
                [2, 1, 11, 14],
                [1, 2, 99, 14],
                [0, 2, 11, 14],
                [1, 2, 12, 14],
            ] {
                assert_eq!(
                    invoke_response(stage, &module, &input, &mismatched_scope, &mut scratch),
                    Err(GeneralError::InvalidAction)
                );
                assert!(!called.load(Ordering::Relaxed));
                assert_eq!(scratch, [true, false, true, false]);
                assert_original_candidates(&input);
            }
            let mut short_scope_scratch = [true, false, true];
            assert_eq!(
                invoke_response(
                    stage,
                    &module,
                    &input,
                    &[1, 2, 11],
                    &mut short_scope_scratch
                ),
                Err(GeneralError::InvalidAction)
            );
            assert!(!called.load(Ordering::Relaxed));
            assert_eq!(short_scope_scratch, [true, false, true]);
            assert_eq!(
                invoke_response(stage, &module, &input[..3], &SCOPE, &mut scratch),
                Err(GeneralError::InvalidAction)
            );
            assert!(!called.load(Ordering::Relaxed));
            assert_eq!(scratch, [true, false, true, false]);
            assert_eq!(
                invoke_response(stage, &module, &input, &SCOPE, &mut scratch),
                Ok(ResponseOutcome::Committed(&[true, true, true, true]))
            );
            assert!(called.load(Ordering::Relaxed));
        }
    }

    #[test]
    fn final_controller_observes_selected_facts_without_mutation() {
        let selected = [candidate(11), candidate(4)];
        let observed = AtomicBool::new(false);
        let hook = |facts: &FinalFacts<'_>| {
            assert_eq!(facts.selected.len(), 2);
            observed.store(
                ptr::eq(facts.selected.as_ptr(), selected.as_ptr())
                    && facts.selected.len() == 2
                    && facts.selected[0].original_index == 11
                    && facts.selected[1].original_index == 4,
                Ordering::Relaxed,
            );
            Ok(())
        };
        let module = FakeGeneral {
            final_response: Some(&hook),
            ..FakeGeneral::default()
        };
        assert_eq!(selected.len(), 2);
        assert_eq!(selected[0].original_index, 11);
        assert_eq!(selected[1].original_index, 4);
        assert!(!observed.load(Ordering::Relaxed));
        assert_eq!(
            observe_final(
                &module,
                &FinalFacts {
                    selected: &selected
                }
            ),
            ObservationOutcome::Observed
        );
        assert!(observed.load(Ordering::Relaxed));
        assert_eq!(selected.len(), 2);
        assert_eq!(selected[0].original_index, 11);
        assert_eq!(selected[1].original_index, 4);
    }

    #[test]
    fn final_controller_discards_callback_error_without_veto() {
        let selected = [candidate(11), candidate(4)];
        let module = FakeGeneral {
            program: Some(FakeGeneralProgram {
                final_selected: Some(3),
                ..FakeGeneralProgram::default()
            }),
            ..FakeGeneral::default()
        };
        assert_eq!(selected.len(), 2);
        assert_eq!(selected[0].original_index, 11);
        assert_eq!(selected[1].original_index, 4);
        assert_eq!(
            observe_final(
                &module,
                &FinalFacts {
                    selected: &selected
                }
            ),
            ObservationOutcome::Discarded(GeneralError::InvalidAction)
        );
        assert_eq!(selected.len(), 2);
        assert_eq!(selected[0].original_index, 11);
        assert_eq!(selected[1].original_index, 4);
    }
}
