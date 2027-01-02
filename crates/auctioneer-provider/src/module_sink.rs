//! Non-bidder construction facade over the same sink transaction owner.

use crate::module_contract::module_url_is_canonical;
use crate::sink::{CallBudget, RequestSinkState, SinkLimits, SinkOutcome};
use crate::{
    BodyWriteError, CappedWriter, ConstructionDiagnostic, EndpointRejectReason,
    ModuleEndpointValidator, OutboundBuildError, OutboundRequestMetaBuilder, SinkAbort,
};

/// Engine-owned construction over an admitted destination and shared call budget.
/// Providers borrow only a view; the engine retains the original terminal owner.
pub struct ModuleRequestConstruction<'budget> {
    state: RequestSinkState<'budget>,
    validator: &'budget dyn ModuleEndpointValidator,
}

/// Borrowed provider capability, never an owner or a commit/discard handle.
/// Replacing this view cannot replace the engine's construction state or validator.
pub struct ModuleRequestSink<'sink, 'budget> {
    construction: &'sink mut ModuleRequestConstruction<'budget>,
}

impl<'budget> ModuleRequestConstruction<'budget> {
    #[must_use]
    pub fn new(
        limits: SinkLimits,
        budget: &'budget CallBudget,
        validator: &'budget dyn ModuleEndpointValidator,
    ) -> Self {
        Self {
            state: RequestSinkState::new(limits, budget),
            validator,
        }
    }

    /// Lend construction operations without transferring terminal ownership.
    #[must_use]
    pub fn as_sink(&mut self) -> ModuleRequestSink<'_, 'budget> {
        ModuleRequestSink { construction: self }
    }

    #[must_use]
    pub const fn max_outbound_raw_bytes(&self) -> usize {
        self.state.max_outbound_raw_bytes()
    }

    /// Reserve before metadata, validate before body, and retain the result.
    ///
    /// # Errors
    /// Records the same fixed build failures and refundable slots as the bidder sink.
    pub fn push_request<M, B>(
        &mut self,
        build_metadata: M,
        build_body: B,
    ) -> Result<(), OutboundBuildError>
    where
        M: FnOnce(&mut OutboundRequestMetaBuilder<'_>) -> Result<(), SinkAbort>,
        B: FnOnce(&mut CappedWriter<'_>) -> Result<(), BodyWriteError>,
    {
        let validator = self.validator;
        self.state
            .push_request(build_metadata, build_body, |url, raw| {
                // Transport retains the raw spelling, so policy must approve those exact bytes.
                if !module_url_is_canonical(raw, url) {
                    return Err(EndpointRejectReason::AuthorityMismatch);
                }
                validator.validate(url)
            })
    }

    /// Serialize only after the sink admits metadata and its destination.
    ///
    /// # Errors
    /// Records the same failures as `push_request`.
    pub fn write_json<M, T>(
        &mut self,
        build_metadata: M,
        value: &T,
    ) -> Result<(), OutboundBuildError>
    where
        M: FnOnce(&mut OutboundRequestMetaBuilder<'_>) -> Result<(), SinkAbort>,
        T: serde::Serialize + ?Sized,
    {
        self.push_request(build_metadata, |writer| writer.write_json(value))
    }

    pub fn diagnostic(&mut self, diagnostic: ConstructionDiagnostic) {
        self.state.diagnostic(diagnostic);
    }

    #[must_use]
    pub const fn accepted_count(&self) -> usize {
        self.state.accepted_count()
    }

    #[must_use]
    pub fn into_outcome(self) -> SinkOutcome {
        self.state.into_outcome()
    }

    #[must_use]
    pub fn into_outcome_discarding_accepted(self) -> SinkOutcome {
        self.state.into_outcome_discarding_accepted()
    }

    /// Finalize an atomic module batch before committing any call slot.
    /// Providers cannot access this terminal operation through their sink view.
    ///
    /// # Errors
    /// Returns `construction_failure` when any sink operation failed, or the
    /// finalizer's error. Either failure refunds every accepted sibling.
    pub fn try_finalize<T, E, F>(self, construction_failure: E, finalize: F) -> Result<Vec<T>, E>
    where
        F: FnMut(crate::BidderHttpRequest) -> Result<T, E>,
    {
        self.state.try_finalize(construction_failure, finalize)
    }
}

impl ModuleRequestSink<'_, '_> {
    /// Read the installed ceiling without accessing the engine owner.
    #[must_use]
    pub const fn max_outbound_raw_bytes(&self) -> usize {
        self.construction.max_outbound_raw_bytes()
    }

    /// Construct through the original owner's budget and captured destination.
    ///
    /// # Errors
    /// Records the same fixed, refundable failures as the owned construction.
    pub fn push_request<M, B>(
        &mut self,
        build_metadata: M,
        build_body: B,
    ) -> Result<(), OutboundBuildError>
    where
        M: FnOnce(&mut OutboundRequestMetaBuilder<'_>) -> Result<(), SinkAbort>,
        B: FnOnce(&mut CappedWriter<'_>) -> Result<(), BodyWriteError>,
    {
        self.construction.push_request(build_metadata, build_body)
    }

    /// Serialize only after the original owner admits the request.
    ///
    /// # Errors
    /// Records the same failures as `push_request` without a second algorithm.
    pub fn write_json<M, T>(
        &mut self,
        build_metadata: M,
        value: &T,
    ) -> Result<(), OutboundBuildError>
    where
        M: FnOnce(&mut OutboundRequestMetaBuilder<'_>) -> Result<(), SinkAbort>,
        T: serde::Serialize + ?Sized,
    {
        self.construction.write_json(build_metadata, value)
    }

    /// Retain a bounded nonfatal diagnostic without access to terminal ownership.
    pub fn diagnostic(&mut self, diagnostic: ConstructionDiagnostic) {
        self.construction.diagnostic(diagnostic);
    }

    /// Observe accepted requests without receiving requests or their reservations.
    #[must_use]
    pub const fn accepted_count(&self) -> usize {
        self.construction.accepted_count()
    }
}

#[cfg(test)]
mod tests {
    use super::ModuleRequestConstruction;
    use crate::{
        BidderName, BidderRequestInfo, CallBudget, CappedWriter, ConstructionDiagnostic,
        EndpointRejectReason, EndpointValidator, EntryPoint, MAX_RETAINED_SINK_ERRORS,
        ModuleEndpointValidator, OutboundBuildError, OutboundRequestMetaBuilder,
        OutboundRequestSink, SinkAbort, SinkLimits,
    };
    use std::{cell::Cell, mem};

    const URL: &str = "https://module.example.test/context";

    struct Destination {
        calls: Cell<u32>,
        reject: bool,
        expected: &'static str,
    }

    impl Destination {
        fn observe(&self, url: &url::Url) {
            self.calls.set(self.calls.get().checked_add(1).unwrap());
            assert_eq!(url.as_str(), self.expected);
        }
    }

    impl ModuleEndpointValidator for Destination {
        fn validate(&self, url: &url::Url) -> Result<(), EndpointRejectReason> {
            self.observe(url);
            if self.reject {
                Err(EndpointRejectReason::HostNotAllowed)
            } else {
                Ok(())
            }
        }
    }

    impl EndpointValidator for Destination {
        fn validate(
            &self,
            url: &url::Url,
            _info: &BidderRequestInfo<'_>,
        ) -> Result<(), EndpointRejectReason> {
            ModuleEndpointValidator::validate(self, url)
        }
    }

    fn destination(reject: bool) -> Destination {
        Destination {
            calls: Cell::new(0),
            reject,
            expected: URL,
        }
    }

    fn meta(builder: &mut OutboundRequestMetaBuilder<'_>) -> Result<(), SinkAbort> {
        builder.set_method("POST")?;
        builder.set_url(URL)
    }

    fn body(writer: &mut CappedWriter<'_>) -> Result<(), crate::BodyWriteError> {
        writer.write_all(b"ok")
    }

    #[derive(Clone, Copy)]
    enum Terminal {
        Abandon,
        Discard,
        Commit,
    }

    #[test]
    fn module_finalization_commits_the_whole_batch_or_refunds_every_sibling() {
        for failed_index in [Some(0_usize), Some(1_usize), None] {
            let budget = CallBudget::new(2);
            let policy = destination(false);
            let mut construction =
                ModuleRequestConstruction::new(SinkLimits::new(2, 1), &budget, &policy);
            for _ in 0_usize..2 {
                construction.as_sink().push_request(meta, body).unwrap();
            }
            assert_eq!(budget.remaining(), 0);
            let mut next = 0_usize;
            let ready = construction.try_finalize("construction", |_request| {
                let index = next;
                next += 1;
                if Some(index) == failed_index {
                    Err("finalization")
                } else {
                    Ok(index)
                }
            });
            if failed_index.is_some() {
                assert_eq!(ready, Err("finalization"));
                assert_eq!(budget.remaining(), 2);
            } else {
                assert_eq!(ready, Ok(vec![0, 1]));
                assert_eq!(budget.remaining(), 0);
            }
        }
    }

    #[test]
    fn module_and_bidder_construction_share_one_call_budget_without_fake_module_identity() {
        let budget = CallBudget::new(2);
        let policy = destination(false);
        let mut module = ModuleRequestConstruction::new(SinkLimits::new(2, 1), &budget, &policy);
        module.as_sink().push_request(meta, body).unwrap();
        assert_eq!(module.accepted_count(), 1);
        assert_eq!(budget.remaining(), 1);
        let info = BidderRequestInfo::new(
            BidderName::new("fake_bidder"),
            BidderName::new("fake_bidder"),
            "fake_account",
            None,
            URL,
            &[],
            None,
            None,
            EntryPoint::Auction,
            &[],
        );
        let mut bidder = OutboundRequestSink::new(SinkLimits::new(2, 1), &budget, &policy);
        bidder.push_request(&info, meta, body).unwrap();
        assert_eq!(budget.remaining(), 0);
        assert_eq!(
            module.as_sink().push_request(meta, body),
            Err(OutboundBuildError::CallBudgetExhausted { max_calls: 2 })
        );
        assert_eq!(policy.calls.get(), 2);
        assert_eq!(module.into_outcome().accepted.len(), 1);
        assert_eq!(bidder.into_outcome().accepted.len(), 1);
        assert_eq!(budget.remaining(), 0);
    }

    #[test]
    fn module_zero_budget_never_runs_construction_or_destination_callbacks() {
        let budget = CallBudget::new(0);
        let policy = destination(false);
        let metadata = Cell::new(false);
        let body_called = Cell::new(false);
        let mut sink = ModuleRequestConstruction::new(SinkLimits::new(2, 1), &budget, &policy);
        assert_eq!(
            sink.as_sink().push_request(
                |builder| {
                    metadata.set(true);
                    meta(builder)
                },
                |writer| {
                    body_called.set(true);
                    body(writer)
                }
            ),
            Err(OutboundBuildError::CallBudgetExhausted { max_calls: 0 })
        );
        assert!(!metadata.get());
        assert!(!body_called.get());
        assert_eq!(policy.calls.get(), 0);
        assert_eq!(budget.remaining(), 0);
        let result = sink.into_outcome();
        assert_eq!(result.accepted.len(), 0);
        assert_eq!(result.errors.len(), 1);
        assert_eq!(result.rejected_call_count, 1);
        assert_eq!(result.suppressed_error_count, 0);
    }

    #[test]
    fn module_destination_refusal_precedes_body_and_refunds_the_shared_slot() {
        let budget = CallBudget::new(1);
        let policy = destination(true);
        let body_called = Cell::new(false);
        let mut sink = ModuleRequestConstruction::new(SinkLimits::new(2, 1), &budget, &policy);
        assert_eq!(
            sink.as_sink().push_request(meta, |writer| {
                body_called.set(true);
                body(writer)
            }),
            Err(OutboundBuildError::EndpointRejected {
                reason: EndpointRejectReason::HostNotAllowed
            })
        );
        assert_eq!(policy.calls.get(), 1);
        assert!(!body_called.get());
        assert_eq!(budget.remaining(), 1);
        let result = sink.into_outcome();
        assert!(result.accepted.is_empty());
        assert_eq!(result.errors.len(), 1);
        assert_eq!(result.rejected_call_count, 0);
    }

    fn assert_noncanonical_module_url_refused(raw: &str) {
        const CANONICAL: &str = "https://module.example.test/context?q=1";
        assert_ne!(raw, CANONICAL);
        assert_eq!(url::Url::parse(raw).unwrap().as_str(), CANONICAL);
        let budget = CallBudget::new(2);
        let policy = Destination {
            expected: CANONICAL,
            ..destination(false)
        };
        let mut owner = ModuleRequestConstruction::new(SinkLimits::new(2, 1), &budget, &policy);
        owner
            .as_sink()
            .push_request(
                |builder| {
                    builder.set_method("POST")?;
                    builder.set_url(CANONICAL)
                },
                body,
            )
            .unwrap();
        assert_eq!(owner.accepted_count(), 1);
        assert_eq!(budget.remaining(), 1);
        assert_eq!(policy.calls.get(), 1);

        let body_called = Cell::new(false);
        assert_eq!(
            owner.as_sink().push_request(
                |builder| {
                    builder.set_method("POST")?;
                    builder.set_url(raw)
                },
                |writer| {
                    body_called.set(true);
                    body(writer)
                },
            ),
            Err(OutboundBuildError::EndpointRejected {
                reason: EndpointRejectReason::AuthorityMismatch,
            }),
        );
        assert!(!body_called.get());
        assert_eq!(policy.calls.get(), 1);
        assert_eq!(budget.remaining(), 1);
        let outcome = owner.into_outcome();
        assert_eq!(outcome.accepted.len(), 1);
        assert_eq!(outcome.accepted[0].url(), CANONICAL);
        assert_eq!(outcome.accepted[0].body(), b"ok");
        assert_eq!(
            outcome.errors,
            [OutboundBuildError::EndpointRejected {
                reason: EndpointRejectReason::AuthorityMismatch,
            }],
        );
    }

    #[test]
    fn module_dot_segments_refuse_without_changing_the_accepted_canonical_url() {
        assert_noncanonical_module_url_refused(
            "https://module.example.test/anything/../context?q=1",
        );
    }

    #[test]
    fn module_encoded_dot_segments_refuse_without_changing_the_accepted_canonical_url() {
        assert_noncanonical_module_url_refused(
            "https://module.example.test/anything/%2e%2e/context?q=1",
        );
    }

    #[test]
    fn module_url_canonicality_does_not_rewrite_bidder_request_bytes() {
        const CANONICAL: &str = "https://module.example.test/context?q=1";
        for raw in [
            "https://module.example.test/anything/../context?q=1",
            "https://module.example.test/anything/%2e%2e/context?q=1",
        ] {
            let budget = CallBudget::new(1);
            let policy = Destination {
                expected: CANONICAL,
                ..destination(false)
            };
            let info = BidderRequestInfo::new(
                BidderName::new("fake_bidder"),
                BidderName::new("fake_bidder"),
                "fake_account",
                None,
                CANONICAL,
                &[],
                None,
                None,
                EntryPoint::Auction,
                &[],
            );
            let mut bidder = OutboundRequestSink::new(SinkLimits::new(2, 1), &budget, &policy);
            bidder
                .push_request(
                    &info,
                    |builder| {
                        builder.set_method("POST")?;
                        builder.set_url(raw)
                    },
                    body,
                )
                .unwrap();
            let outcome = bidder.into_outcome();
            assert_eq!(policy.calls.get(), 1);
            assert_eq!(budget.remaining(), 0);
            assert_eq!(outcome.accepted.len(), 1);
            assert_eq!(outcome.accepted[0].url(), raw);
            assert_eq!(outcome.accepted[0].body(), b"ok");
            assert!(outcome.errors.is_empty());
        }
    }

    #[test]
    fn module_diagnostic_owner_and_borrowed_view_preserve_independent_entries() {
        for discard in [false, true] {
            let budget = CallBudget::new(0);
            let policy = destination(false);
            let mut owner = ModuleRequestConstruction::new(SinkLimits::new(2, 1), &budget, &policy);
            owner.diagnostic(ConstructionDiagnostic::InvalidImpressionParameters);
            owner
                .as_sink()
                .diagnostic(ConstructionDiagnostic::UnsupportedMediaType);
            let outcome = if discard {
                owner.into_outcome_discarding_accepted()
            } else {
                owner.into_outcome()
            };
            assert_eq!(
                outcome.diagnostics.iter().copied().collect::<Vec<_>>(),
                [
                    ConstructionDiagnostic::InvalidImpressionParameters,
                    ConstructionDiagnostic::UnsupportedMediaType
                ],
            );
            assert!(outcome.accepted.is_empty());
            assert!(outcome.errors.is_empty());
            assert_eq!(outcome.rejected_call_count, 0);
            assert_eq!(outcome.suppressed_error_count, 0);
            assert_eq!(policy.calls.get(), 0);
            assert_eq!(budget.remaining(), 0);
        }
    }

    #[test]
    fn module_incomplete_malformed_and_unexpanded_metadata_refuse_before_validation() {
        for (method, url, expected) in [
            (None, Some(URL), OutboundBuildError::MissingMethod),
            (Some("POST"), None, OutboundBuildError::MissingUrl),
            (
                Some("POST"),
                Some("not-a-url"),
                OutboundBuildError::MalformedUrl,
            ),
            (
                Some("POST"),
                Some("https://module.example.test/{{.Secret}}"),
                OutboundBuildError::EndpointRejected {
                    reason: EndpointRejectReason::TemplateUnresolved,
                },
            ),
        ] {
            let budget = CallBudget::new(1);
            let policy = destination(false);
            let body_called = Cell::new(false);
            let mut sink = ModuleRequestConstruction::new(SinkLimits::new(2, 1), &budget, &policy);
            assert_eq!(
                sink.as_sink().push_request(
                    |builder| {
                        if let Some(declared_method) = method {
                            builder.set_method(declared_method)?;
                        }
                        if let Some(declared_url) = url {
                            builder.set_url(declared_url)?;
                        }
                        Ok(())
                    },
                    |writer| {
                        body_called.set(true);
                        body(writer)
                    },
                ),
                Err(expected.clone())
            );
            assert_eq!(budget.remaining(), 1);
            assert_eq!(policy.calls.get(), 0);
            assert!(!body_called.get());
            let outcome = sink.into_outcome();
            assert!(outcome.accepted.is_empty());
            assert_eq!(outcome.errors, [expected]);
            assert_eq!(outcome.rejected_call_count, 0);
        }
    }

    #[test]
    fn module_body_cap_and_both_terminal_refunds_are_exact() {
        for cap in [1_usize, 2_usize] {
            for terminal in [Terminal::Abandon, Terminal::Discard, Terminal::Commit] {
                let budget = CallBudget::new(3);
                let policy = destination(false);
                let mut sink =
                    ModuleRequestConstruction::new(SinkLimits::new(cap, 1), &budget, &policy);
                assert_eq!(sink.max_outbound_raw_bytes(), cap);
                let built = sink.as_sink().push_request(meta, body);
                if cap == 1 {
                    assert_eq!(built, Err(OutboundBuildError::OversizeRaw { limit: 1 }));
                    assert_eq!(budget.remaining(), 3);
                    assert_eq!(sink.accepted_count(), 0);
                    continue;
                }
                built.unwrap();
                assert_eq!(budget.remaining(), 2);
                assert_eq!(policy.calls.get(), 1);
                match terminal {
                    Terminal::Abandon => {
                        drop(sink);
                        assert_eq!(budget.remaining(), 3);
                    }
                    Terminal::Discard => {
                        let result = sink.into_outcome_discarding_accepted();
                        assert!(result.accepted.is_empty());
                        assert!(result.errors.is_empty());
                        assert_eq!(budget.remaining(), 3);
                    }
                    Terminal::Commit => {
                        let result = sink.into_outcome();
                        assert_eq!(result.accepted.len(), 1);
                        assert_eq!(result.accepted[0].body(), b"ok");
                        assert_eq!(budget.remaining(), 2);
                    }
                }
            }
        }
    }

    #[test]
    fn module_error_window_preserves_siblings_and_independent_exhaustion_count() {
        let budget = CallBudget::new(1);
        let policy = destination(false);
        let mut sink = ModuleRequestConstruction::new(SinkLimits::new(2, 1), &budget, &policy);
        for _ in 0..MAX_RETAINED_SINK_ERRORS.checked_add(3).unwrap() {
            assert_eq!(
                sink.as_sink()
                    .push_request(|builder| builder.set_url(URL), body),
                Err(OutboundBuildError::MissingMethod)
            );
            assert_eq!(budget.remaining(), 1);
        }
        sink.as_sink().push_request(meta, body).unwrap();
        for _ in 0_u8..3_u8 {
            assert_eq!(
                sink.as_sink().push_request(meta, body),
                Err(OutboundBuildError::CallBudgetExhausted { max_calls: 1 })
            );
        }
        let result = sink.into_outcome();
        assert_eq!(result.accepted.len(), 1);
        assert_eq!(result.errors.len(), 16);
        assert_eq!(result.errors.capacity(), MAX_RETAINED_SINK_ERRORS);
        assert!(
            result
                .errors
                .iter()
                .all(|error| *error == OutboundBuildError::MissingMethod)
        );
        assert_eq!(result.suppressed_error_count, 3);
        assert_eq!(result.rejected_call_count, 3);
        assert_eq!(budget.remaining(), 0);
    }

    #[test]
    fn replacing_a_borrowed_view_cannot_replace_the_engine_owner() {
        let original_budget = CallBudget::new(1);
        let replacement_budget = CallBudget::new(3);
        let original_policy = destination(true);
        let replacement_policy = destination(false);
        let mut original = ModuleRequestConstruction::new(
            SinkLimits::new(1, 1),
            &original_budget,
            &original_policy,
        );
        let mut replacement = ModuleRequestConstruction::new(
            SinkLimits::new(2, 1),
            &replacement_budget,
            &replacement_policy,
        );
        assert_eq!(original_budget.remaining(), 1);
        assert_eq!(replacement_budget.remaining(), 3);
        {
            let mut view = original.as_sink();
            let displaced = mem::replace(&mut view, replacement.as_sink());
            view.push_request(meta, body).unwrap();
            assert_eq!(view.accepted_count(), 1);
            assert_eq!(displaced.accepted_count(), 0);
            assert_eq!(original_budget.remaining(), 1);
            assert_eq!(replacement_budget.remaining(), 2);
        };
        assert_eq!(original.accepted_count(), 0);
        assert_eq!(original_policy.calls.get(), 0);
        assert_eq!(replacement_policy.calls.get(), 1);
        let outcome = original.into_outcome();
        assert!(outcome.accepted.is_empty());
        assert!(outcome.errors.is_empty());
        assert_eq!(original_budget.remaining(), 1);
        assert_eq!(replacement.accepted_count(), 1);
        assert!(
            replacement
                .into_outcome_discarding_accepted()
                .accepted
                .is_empty()
        );
        assert_eq!(replacement_budget.remaining(), 3);
    }
}
