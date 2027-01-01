//! Caller-owned selection staging; never a privacy or funding grant.

/// Closed failure reasons without provider text or rejected input values.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GeneralMembershipError {
    ScratchLength,
    TooManyIndices,
    IndexOutOfScope,
}

/// A borrowed staged mask in original input order, not live committed state.
/// The engine must fund that storage and bind the stage's original indices.
/// No operation can restore a false entry or grant access to another scope.
#[must_use = "finish the staged selection and handle its refusal before committing"]
pub struct GeneralMembership<'a, 'scratch> {
    entries: &'a mut [bool],
    scratch: &'scratch mut [bool],
    refusal: Option<GeneralMembershipError>,
}

/// Successful immutable selection; the stage owner still validates sibling actions.
pub struct GeneralSelection<'a> {
    entries: &'a [bool],
}

impl<'a, 'scratch> GeneralMembership<'a, 'scratch> {
    /// Borrow an already-funded staging mask and equally sized work mask.
    /// Neither storage is allocated here; scratch never changes live membership.
    ///
    /// # Errors
    /// Refuses a work mask whose length differs from the original population.
    pub fn new(
        entries: &'a mut [bool],
        scratch: &'scratch mut [bool],
    ) -> Result<Self, GeneralMembershipError> {
        if entries.len() != scratch.len() {
            return Err(GeneralMembershipError::ScratchLength);
        }
        Ok(Self {
            entries,
            scratch,
            refusal: None,
        })
    }

    /// Intersect with original indices; a refusal must invalidate the whole stage.
    /// Uses one pass over the list and population with caller-funded scratch.
    ///
    /// # Errors
    /// Refuses overlength lists and indices outside the original population.
    pub fn restrict_to(&mut self, indices: &[usize]) -> Result<(), GeneralMembershipError> {
        self.validate_indices(indices)?;
        self.scratch.fill(false);
        for index in indices {
            if let Some(selected) = self.scratch.get_mut(*index) {
                *selected = true;
            }
        }
        for (retained, selected) in self.entries.iter_mut().zip(self.scratch.iter()) {
            *retained &= *selected;
        }
        Ok(())
    }

    /// Remove original indices, preserving all other staged membership.
    ///
    /// # Errors
    /// Refuses overlength lists and indices outside the original population.
    pub fn exclude(&mut self, indices: &[usize]) -> Result<(), GeneralMembershipError> {
        self.validate_indices(indices)?;
        // Validate the complete list before changing any entry; duplicates are idempotent.
        for index in indices {
            if let Some(retained) = self.entries.get_mut(*index) {
                *retained = false;
            }
        }
        Ok(())
    }

    /// Consume the staging handle; a refused operation cannot produce a selection.
    ///
    /// # Errors
    /// Returns the first operation refusal, including one ignored by a provider.
    pub fn finish(self) -> Result<GeneralSelection<'a>, GeneralMembershipError> {
        if let Some(error) = self.refusal {
            return Err(error);
        }
        Ok(GeneralSelection {
            entries: self.entries,
        })
    }

    fn validate_indices(&mut self, indices: &[usize]) -> Result<(), GeneralMembershipError> {
        if let Some(error) = self.refusal {
            return Err(error);
        }
        let result = if indices.len() > self.entries.len() {
            Err(GeneralMembershipError::TooManyIndices)
        } else if indices.iter().any(|index| *index >= self.entries.len()) {
            Err(GeneralMembershipError::IndexOutOfScope)
        } else {
            Ok(())
        };
        if let Err(error) = result {
            self.refusal = Some(error);
        }
        result
    }
}

impl GeneralSelection<'_> {
    /// Retained original indices in input order, without another mask or allocation.
    pub fn indices(&self) -> impl Iterator<Item = usize> + '_ {
        self.entries
            .iter()
            .enumerate()
            .filter_map(|(index, retained)| retained.then_some(index))
    }
}

#[cfg(test)]
mod tests {
    use super::{GeneralMembership, GeneralMembershipError};

    #[test]
    fn intersection_preserves_input_order_and_does_not_resurrect_removed_entries() {
        let mut entries = [true, false, true, true];
        let mut scratch = [false; 4];
        let mut mask = GeneralMembership::new(&mut entries, &mut scratch).unwrap();
        mask.restrict_to(&[3, 1, 2]).unwrap();
        assert_eq!(
            mask.finish().unwrap().indices().collect::<Vec<_>>(),
            vec![2, 3]
        );
    }

    #[test]
    fn successive_intersections_can_only_shrink_membership() {
        let mut entries = [true; 4];
        let mut scratch = [false; 4];
        let mut mask = GeneralMembership::new(&mut entries, &mut scratch).unwrap();
        mask.restrict_to(&[0, 2]).unwrap();
        mask.restrict_to(&[1, 2, 3]).unwrap();
        assert_eq!(
            mask.finish().unwrap().indices().collect::<Vec<_>>(),
            vec![2]
        );
    }

    #[test]
    fn exclusion_removes_only_named_entries_and_cannot_be_reversed() {
        let mut entries = [true; 4];
        let mut scratch = [false; 4];
        let mut mask = GeneralMembership::new(&mut entries, &mut scratch).unwrap();
        mask.exclude(&[3, 1]).unwrap();
        mask.restrict_to(&[0, 1, 2, 3]).unwrap();
        assert_eq!(
            mask.finish().unwrap().indices().collect::<Vec<_>>(),
            vec![0, 2]
        );
    }

    #[test]
    fn empty_intersection_and_exclusion_have_distinct_meanings() {
        let mut entries = [true, false, true];
        let mut scratch = [false; 3];
        let mut mask = GeneralMembership::new(&mut entries, &mut scratch).unwrap();
        mask.exclude(&[]).unwrap();
        assert_eq!(&*mask.entries, &[true, false, true]);
        mask.restrict_to(&[]).unwrap();
        assert_eq!(mask.finish().unwrap().indices().count(), 0);
    }

    #[test]
    fn duplicate_indices_are_idempotent_within_the_population_bound() {
        let mut entries = [true; 3];
        let mut scratch = [false; 3];
        let mut mask = GeneralMembership::new(&mut entries, &mut scratch).unwrap();
        mask.exclude(&[1, 1]).unwrap();
        assert_eq!(&*mask.entries, &[true, false, true]);
        mask.restrict_to(&[2, 2]).unwrap();
        mask.exclude(&[0, 0]).unwrap();
        assert_eq!(
            mask.finish().unwrap().indices().collect::<Vec<_>>(),
            vec![2]
        );
    }

    #[test]
    fn out_of_scope_refusal_is_atomic_and_survives_a_later_valid_operation() {
        for restrict in [true, false] {
            let mut entries = [true; 3];
            let mut scratch = [false; 3];
            let mut mask = GeneralMembership::new(&mut entries, &mut scratch).unwrap();
            let result = if restrict {
                mask.restrict_to(&[1, 3])
            } else {
                mask.exclude(&[1, 3])
            };
            assert_eq!(result, Err(GeneralMembershipError::IndexOutOfScope));
            assert_eq!(&*mask.entries, &[true; 3]);
            assert_eq!(
                mask.restrict_to(&[0]),
                Err(GeneralMembershipError::IndexOutOfScope)
            );
            assert_eq!(
                mask.exclude(&[0]),
                Err(GeneralMembershipError::IndexOutOfScope)
            );
            assert_eq!(
                mask.restrict_to(&[0, 0, 0, 0]),
                Err(GeneralMembershipError::IndexOutOfScope)
            );
            assert_eq!(&*mask.entries, &[true; 3]);
            assert!(matches!(
                mask.finish(),
                Err(GeneralMembershipError::IndexOutOfScope)
            ));
        }
    }

    #[test]
    fn overlength_refusal_precedes_mutation_even_when_every_index_is_in_range() {
        for restrict in [true, false] {
            let mut entries = [true; 2];
            let mut scratch = [false; 2];
            let mut mask = GeneralMembership::new(&mut entries, &mut scratch).unwrap();
            let result = if restrict {
                mask.restrict_to(&[0, 0, 0])
            } else {
                mask.exclude(&[0, 0, 0])
            };
            assert_eq!(result, Err(GeneralMembershipError::TooManyIndices));
            assert_eq!(&*mask.entries, &[true; 2]);
            assert_eq!(
                mask.exclude(&[7]),
                Err(GeneralMembershipError::TooManyIndices)
            );
            assert!(matches!(
                mask.finish(),
                Err(GeneralMembershipError::TooManyIndices)
            ));
        }
    }

    #[test]
    fn an_empty_population_has_no_valid_index() {
        let mut entries = [];
        let mut scratch = [];
        let mut mask = GeneralMembership::new(&mut entries, &mut scratch).unwrap();
        mask.restrict_to(&[]).unwrap();
        mask.exclude(&[]).unwrap();
        assert_eq!(mask.finish().unwrap().indices().count(), 0);
        let mut empty_scope = GeneralMembership::new(&mut entries, &mut scratch).unwrap();
        assert_eq!(
            empty_scope.exclude(&[0]),
            Err(GeneralMembershipError::TooManyIndices)
        );
        assert!(matches!(
            empty_scope.finish(),
            Err(GeneralMembershipError::TooManyIndices)
        ));
    }

    #[test]
    fn a_refusal_preserves_preceding_shrinkage_but_never_returns_a_selection() {
        for restrict in [true, false] {
            let mut entries = [true; 3];
            let mut scratch = [false; 3];
            let mut mask = GeneralMembership::new(&mut entries, &mut scratch).unwrap();
            mask.exclude(&[1]).unwrap();
            assert_eq!(&*mask.entries, &[true, false, true]);
            let result = if restrict {
                mask.restrict_to(&[0, 3])
            } else {
                mask.exclude(&[0, 3])
            };
            assert_eq!(result, Err(GeneralMembershipError::IndexOutOfScope));
            assert_eq!(&*mask.entries, &[true, false, true]);
            assert!(matches!(
                mask.finish(),
                Err(GeneralMembershipError::IndexOutOfScope)
            ));
        }
    }

    #[test]
    fn population_length_refusal_precedes_out_of_scope_indices() {
        for restrict in [true, false] {
            let mut entries = [true; 2];
            let mut scratch = [false; 2];
            let mut mask = GeneralMembership::new(&mut entries, &mut scratch).unwrap();
            let result = if restrict {
                mask.restrict_to(&[9, 9, 9])
            } else {
                mask.exclude(&[9, 9, 9])
            };
            assert_eq!(result, Err(GeneralMembershipError::TooManyIndices));
            assert_eq!(&*mask.entries, &[true; 2]);
            assert!(matches!(
                mask.finish(),
                Err(GeneralMembershipError::TooManyIndices)
            ));
        }
    }

    #[test]
    fn a_selection_borrows_the_original_staging_storage() {
        let mut entries = [false, true];
        let mut scratch = [false; 2];
        let original = entries.as_ptr();
        let selection = GeneralMembership::new(&mut entries, &mut scratch)
            .unwrap()
            .finish()
            .unwrap();
        assert_eq!(selection.entries.as_ptr(), original);
        assert_eq!(selection.indices().collect::<Vec<_>>(), vec![1]);
    }

    #[test]
    fn work_mask_must_cover_exactly_the_population_before_any_mutation() {
        for length in [2, 4] {
            let mut entries = [true, false, true];
            let mut scratch = vec![true; length];
            assert!(matches!(
                GeneralMembership::new(&mut entries, &mut scratch),
                Err(GeneralMembershipError::ScratchLength)
            ));
            assert_eq!(entries, [true, false, true]);
            assert!(scratch.iter().all(|value| *value));
        }
    }

    #[test]
    fn large_reversed_restrictions_preserve_duplicates_and_never_resurrect() {
        let count: usize = 0x0001_0000;
        let mut entries = vec![true; count];
        entries[2] = false;
        let mut scratch = vec![true; count];
        let mut indices: Vec<_> = (0..count)
            .rev()
            .filter(|value| value.is_multiple_of(2))
            .collect();
        indices.push(0);
        let mut mask = GeneralMembership::new(&mut entries, &mut scratch).unwrap();
        mask.restrict_to(&indices).unwrap();
        mask.exclude(&[0, 0]).unwrap();
        mask.restrict_to(&indices).unwrap();
        let kept: Vec<_> = mask.finish().unwrap().indices().collect();
        assert_eq!(
            kept.len(),
            count.checked_div(2).unwrap().checked_sub(2).unwrap()
        );
        assert_eq!(kept.first(), Some(&4));
        assert_eq!(kept.last(), Some(&count.checked_sub(2).unwrap()));
        assert!(
            kept.windows(2)
                .all(|pair| matches!(pair, [left, right] if left.checked_add(2) == Some(*right)))
        );
    }
}
