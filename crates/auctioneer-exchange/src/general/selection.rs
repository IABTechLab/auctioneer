//! One prepaid, tainting selection transaction for response-stage masks.

use auctioneer_provider::general::{AggregateActions, GeneralError, RawResponseActions};

struct Selection<'scope, 'scratch> {
    scope: &'scope [usize],
    keep: &'scratch mut [bool],
    refusal: Option<GeneralError>,
}

impl<'scope, 'scratch> Selection<'scope, 'scratch> {
    fn new(_scope: &'scope [usize], _keep: &'scratch mut [bool]) -> Result<Self, GeneralError> {
        Err(GeneralError::CapacityUnavailable)
    }

    fn restrict(&mut self, _indices: &[usize]) -> Result<(), GeneralError> {
        self.refusal = Some(GeneralError::InvalidAction);
        Err(GeneralError::InvalidAction)
    }

    fn exclude_indices(&mut self, _indices: &[usize]) -> Result<(), GeneralError> {
        self.refusal = Some(GeneralError::InvalidAction);
        Err(GeneralError::InvalidAction)
    }

    fn finish(self, _callback: Result<(), GeneralError>) -> Result<&'scratch [bool], GeneralError> {
        let Self {
            scope: _scope,
            keep: _keep,
            refusal: _refusal,
        } = self;
        Err(GeneralError::InvalidAction)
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
        assert!(Selection::new(&SCOPE, &mut scratch).is_ok());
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
