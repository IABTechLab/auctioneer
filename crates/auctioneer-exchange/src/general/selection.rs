//! One prepaid, tainting selection transaction for response-stage masks.

use auctioneer_provider::general::{AggregateActions, GeneralError, RawResponseActions};

struct Selection<'scope, 'scratch> {
    scope: &'scope [usize],
    keep: &'scratch mut [bool],
    refusal: Option<GeneralError>,
}

impl<'scope, 'scratch> Selection<'scope, 'scratch> {
    fn new(scope: &'scope [usize], keep: &'scratch mut [bool]) -> Result<Self, GeneralError> {
        if keep.len() != scope.len() {
            return Err(GeneralError::CapacityUnavailable);
        }
        if scope
            .iter()
            .enumerate()
            .any(|(index, value)| scope.iter().take(index).any(|earlier| earlier == value))
        {
            return Err(GeneralError::InvalidAction);
        }
        keep.fill(true);
        Ok(Self {
            scope,
            keep,
            refusal: None,
        })
    }

    fn validate_indices(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
        if let Some(error) = self.refusal {
            return Err(error);
        }
        let invalid = indices.len() > self.scope.len()
            || indices.iter().enumerate().any(|(index, value)| {
                !self.scope.contains(value)
                    || indices.iter().take(index).any(|earlier| earlier == value)
            });
        if invalid {
            self.refusal = Some(GeneralError::InvalidAction);
            return Err(GeneralError::InvalidAction);
        }
        Ok(())
    }

    fn restrict(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
        self.validate_indices(indices)?;
        for (index, retained) in self.scope.iter().zip(self.keep.iter_mut()) {
            *retained &= indices.contains(index);
        }
        Ok(())
    }

    fn exclude_indices(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
        self.validate_indices(indices)?;
        for (index, retained) in self.scope.iter().zip(self.keep.iter_mut()) {
            *retained &= !indices.contains(index);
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

#[cfg(test)]
mod tests {
    use super::Selection;
    use auctioneer_provider::general::{AggregateActions, GeneralError, RawResponseActions};
    use std::ptr;

    const SCOPE: [usize; 4] = [7, 2, 11, 4];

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
            Selection::new(&[7, 2, 7, 4], &mut scratch).err(),
            Some(GeneralError::InvalidAction)
        );
    }

    #[test]
    fn repeated_restrictions_intersect_without_reordering_or_resurrection() {
        let mut scratch = [false; 4];
        let mut selection = Selection::new(&SCOPE, &mut scratch).unwrap();
        selection.restrict(&[11, 7]).unwrap();
        selection.exclude_indices(&[7]).unwrap();
        selection.restrict(&[4, 11, 7]).unwrap();
        assert_eq!(
            selection.finish(Ok(())).unwrap(),
            [false, false, true, false]
        );
        assert_eq!(SCOPE, [7, 2, 11, 4]);
    }

    #[test]
    fn repeated_in_range_indices_are_idempotent_in_both_response_sinks() {
        for aggregate in [false, true] {
            let mut scratch = [false; 4];
            let mut selection = Selection::new(&SCOPE, &mut scratch).unwrap();
            if aggregate {
                let sink: &mut dyn AggregateActions = &mut selection;
                sink.restrict_to(&[11, 7, 7, 11]).unwrap();
                sink.exclude(&[7, 7]).unwrap();
            } else {
                let sink: &mut dyn RawResponseActions = &mut selection;
                sink.restrict_to(&[11, 7, 7, 11]).unwrap();
                sink.exclude(&[7, 7]).unwrap();
            }
            assert_eq!(
                selection.finish(Ok(())).unwrap(),
                [false, false, true, false]
            );
            assert_eq!(SCOPE, [7, 2, 11, 4]);
        }
    }

    #[test]
    fn overlength_repeated_indices_taint_without_changing_the_original_scope() {
        for restrict in [false, true] {
            let mut scratch = [false; 4];
            let mut selection = Selection::new(&SCOPE, &mut scratch).unwrap();
            let result = if restrict {
                selection.restrict(&[7, 7, 7, 7, 7])
            } else {
                selection.exclude_indices(&[7, 7, 7, 7, 7])
            };
            assert_eq!(result, Err(GeneralError::InvalidAction));
            assert_eq!(
                selection.finish(Ok(())).err(),
                Some(GeneralError::InvalidAction)
            );
            assert_eq!(scratch, [false; 4]);
            assert_eq!(SCOPE, [7, 2, 11, 4]);
        }
    }

    #[test]
    fn ignored_invalid_restriction_taints_the_whole_transaction() {
        for invalid in [&[11, 99][..], &[7, 7][..]] {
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
        for invalid in [&[7, 99][..], &[2, 2][..]] {
            let mut scratch = [false; 4];
            let mut selection = Selection::new(&SCOPE, &mut scratch).unwrap();
            selection.restrict(&[7, 11]).unwrap();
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
        selection.exclude_indices(&[2, 4]).unwrap();
        assert_eq!(
            selection.finish(Err(GeneralError::TaxonomyConflict)).err(),
            Some(GeneralError::TaxonomyConflict)
        );
        assert_eq!(scratch, [false; 4]);
        assert_eq!(SCOPE, [7, 2, 11, 4]);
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
        raw_sink.restrict_to(&[11, 7]).unwrap();
        raw_sink.exclude(&[7]).unwrap();
        assert_eq!(raw.finish(Ok(())).unwrap(), [false, false, true, false]);
        let mut aggregate_scratch = [false; 4];
        let mut aggregate = Selection::new(&SCOPE, &mut aggregate_scratch).unwrap();
        let aggregate_sink: &mut dyn AggregateActions = &mut aggregate;
        aggregate_sink.restrict_to(&[11, 7]).unwrap();
        aggregate_sink.exclude(&[7]).unwrap();
        assert_eq!(
            aggregate.finish(Ok(())).unwrap(),
            [false, false, true, false]
        );
    }
}
