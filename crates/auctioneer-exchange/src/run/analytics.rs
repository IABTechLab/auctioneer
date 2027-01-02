//! Terminal-only analytics projection; admission and completion remain caller-owned.

use crate::response::ResponseInput;
use crate::targeting::Winner;
use auctioneer_privacy::module_decision::{
    DerivedReadSet, RecipientGrants, derived_analytics_allowed,
};
use auctioneer_privacy::{Component, HostRestrictionSource, PrivacyContext};
use auctioneer_provider::BidderName;
use auctioneer_provider::analytics::{AnalyticsOutcome, AnalyticsRegistration, AnalyticsSummary};
use auctioneer_runtime::{MonotonicInstant, checked_allocation_capacity};
use std::time::Duration;

/// Actual transport facts for one original privacy-admitted requested receiver.
/// The collector supplies these before diagnostics/decoding lose that distinction.
/// A split receiver may be both successful and failed; aliases stay distinct.
#[derive(Clone, Copy)]
pub(super) struct AnalyticsReceiverFacts<'a> {
    pub requested: &'a BidderName,
    pub attempted: bool,
    pub successful: bool,
    pub failed: bool,
}

/// Original privacy-admitted aliases, captured before General masks or sampling.
/// The caller funds names/cells and records only real returned transport calls.
pub(super) struct AnalyticsReceivers {
    receivers: Vec<(BidderName, bool, bool, bool)>,
}

impl AnalyticsReceivers {
    pub(super) fn capture(
        names: &[BidderName],
        capacity: usize,
    ) -> Result<Self, AnalyticsProjectionError> {
        if names.len() > capacity {
            return Err(AnalyticsProjectionError::CapacityUnavailable);
        }
        bounded_slots::<(BidderName, bool, bool, bool)>(capacity)?;
        if names
            .windows(2)
            .any(|pair| matches!(pair, [earlier, later] if earlier >= later))
        {
            return Err(AnalyticsProjectionError::InvalidInput);
        }
        let mut receivers = Vec::with_capacity(names.len());
        for name in names {
            bounded_slots::<u8>(name.as_str().len())?;
            receivers.push((name.clone(), false, false, false));
        }
        Ok(Self { receivers })
    }

    pub(super) fn record(
        &mut self,
        name: &BidderName,
        result_is_ok: bool,
    ) -> Result<(), AnalyticsProjectionError> {
        let index = self
            .receivers
            .binary_search_by(|row| row.0.cmp(name))
            .map_err(|_missing| AnalyticsProjectionError::InvalidInput)?;
        let row = self
            .receivers
            .get_mut(index)
            .ok_or(AnalyticsProjectionError::InvalidInput)?;
        row.1 = true;
        row.2 |= result_is_ok;
        row.3 |= !result_is_ok;
        Ok(())
    }

    pub(super) fn facts(
        &self,
    ) -> Result<Vec<AnalyticsReceiverFacts<'_>>, AnalyticsProjectionError> {
        bounded_slots::<AnalyticsReceiverFacts<'_>>(self.receivers.len())?;
        let mut facts = Vec::with_capacity(self.receivers.len());
        for (requested, attempted, successful, failed) in &self.receivers {
            facts.push(AnalyticsReceiverFacts {
                requested,
                attempted: *attempted,
                successful: *successful,
                failed: *failed,
            });
        }
        Ok(facts)
    }
}

/// Already-accepted Context populations, never defaults or a new reservation.
#[derive(Clone, Copy)]
pub(super) struct AnalyticsProjectionLimits {
    pub recipient_capacity: usize,
    pub receiver_capacity: usize,
}

/// Borrowed terminal inputs only. No settings, request or service enters the handoff.
/// The caller has admitted the selected canonical registrations and funded these
/// complete populations; this helper neither qualifies storage nor starts delivery.
pub(super) struct AnalyticsTerminalInput<'a> {
    pub privacy: &'a PrivacyContext,
    pub reads: DerivedReadSet,
    pub host_restrictions: Option<&'a dyn HostRestrictionSource>,
    pub selected: &'a [&'static AnalyticsRegistration],
    pub response: &'a ResponseInput,
    pub winners: Option<&'a [Option<Winner>]>,
    pub general_rejected: bool,
    pub request_started: MonotonicInstant,
    pub now: MonotonicInstant,
    pub receivers: &'a [AnalyticsReceiverFacts<'a>],
    pub limits: AnalyticsProjectionLimits,
}

/// The entire owned post-response projection: no result, request or settings.
pub struct AnalyticsProjection {
    pub summary: AnalyticsSummary,
    pub recipients: Vec<(&'static AnalyticsRegistration, RecipientGrants)>,
    pub reads: DerivedReadSet,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum AnalyticsProjectionError {
    CapacityUnavailable,
    HostUnavailable,
    InvalidInput,
    ClockRegressed,
}

/// Gate recipients before deriving terminal counts. The response-completion
/// owner must still admit/fund delivery; returning this value is not activation.
pub(super) fn project_terminal(
    input: &AnalyticsTerminalInput<'_>,
) -> Result<Option<AnalyticsProjection>, AnalyticsProjectionError> {
    validate_storage(input)?;
    let recipients = authorized_recipients(input)?;
    if recipients.is_empty() {
        return Ok(None);
    }
    let elapsed = input
        .now
        .checked_duration_since(input.request_started)
        .ok_or(AnalyticsProjectionError::ClockRegressed)?;
    validate_terminal(input)?;
    let summary = terminal_summary(input, elapsed)?;
    Ok(Some(AnalyticsProjection {
        summary,
        recipients,
        reads: input.reads,
    }))
}

fn authorized_recipients(
    input: &AnalyticsTerminalInput<'_>,
) -> Result<Vec<(&'static AnalyticsRegistration, RecipientGrants)>, AnalyticsProjectionError> {
    let mut recipients = Vec::with_capacity(input.selected.len());
    if input.selected.is_empty() {
        return Ok(recipients);
    }
    let source = input
        .host_restrictions
        .ok_or(AnalyticsProjectionError::HostUnavailable)?;
    for (index, &owner) in input.selected.iter().enumerate() {
        if input
            .selected
            .iter()
            .take(index)
            .any(|prior| prior.key == owner.key)
        {
            return Err(AnalyticsProjectionError::InvalidInput);
        }
        let host = source
            .module_restrictions(Component::Analytics(owner.key))
            .ok_or(AnalyticsProjectionError::HostUnavailable)?;
        let Ok(grants) = input.privacy.recipient_decision(
            Component::Analytics(owner.key),
            &owner.recipient,
            Some(host),
        ) else {
            log::warn!(target: "auctioneer::modules", "analytics_recipient_unavailable; owner={}", owner.key);
            continue;
        };
        if derived_analytics_allowed(input.reads, &owner.data_access, &grants) {
            recipients.push((owner, grants));
        } else {
            log::info!(target: "auctioneer::modules", "analytics_recipient_denied; owner={}", owner.key);
        }
    }
    Ok(recipients)
}

fn validate_terminal(input: &AnalyticsTerminalInput<'_>) -> Result<(), AnalyticsProjectionError> {
    if input
        .receivers
        .windows(2)
        .any(|pair| matches!(pair, [earlier, later] if earlier.requested >= later.requested))
    {
        return Err(AnalyticsProjectionError::InvalidInput);
    }
    for row in input.receivers {
        let invalid_terminal = (row.successful || row.failed) && !row.attempted;
        let unbound_attempt = row.attempted
            && !input
                .response
                .bundles
                .get(row.requested)
                .is_some_and(|bundle| bundle.dispatched);
        if invalid_terminal || unbound_attempt {
            return Err(AnalyticsProjectionError::InvalidInput);
        }
    }
    if input.response.bundles.iter().any(|(name, bundle)| {
        bundle.dispatched
            && input
                .receivers
                .binary_search_by(|row| row.requested.cmp(name))
                .is_err()
    }) {
        return Err(AnalyticsProjectionError::InvalidInput);
    }
    if let Some(winners) = input.winners {
        for winner in winners.iter().flatten() {
            if input
                .response
                .bundles
                .get(&winner.bidder)
                .and_then(|bundle| bundle.bids.get(winner.bid_index))
                .is_none()
            {
                return Err(AnalyticsProjectionError::InvalidInput);
            }
        }
    }
    if input.general_rejected
        && (input.receivers.iter().any(|row| row.attempted)
            || input
                .winners
                .is_some_and(|winners| winners.iter().any(Option::is_some))
            || input.response.bundles.values().any(|bundle| {
                bundle.dispatched || !bundle.bids.is_empty() || bundle.browser_auctions.is_some()
            }))
    {
        return Err(AnalyticsProjectionError::InvalidInput);
    }
    Ok(())
}

fn terminal_summary(
    input: &AnalyticsTerminalInput<'_>,
    elapsed: Duration,
) -> Result<AnalyticsSummary, AnalyticsProjectionError> {
    let admitted = u32::try_from(input.receivers.len())
        .map_err(|_error| AnalyticsProjectionError::CapacityUnavailable)?;
    let mut attempted = 0_u32;
    let mut successful = 0_u32;
    let mut failed = 0_u32;
    for row in input.receivers {
        attempted = attempted
            .checked_add(u32::from(row.attempted))
            .ok_or(AnalyticsProjectionError::CapacityUnavailable)?;
        successful = successful
            .checked_add(u32::from(row.successful))
            .ok_or(AnalyticsProjectionError::CapacityUnavailable)?;
        failed = failed
            .checked_add(u32::from(row.failed))
            .ok_or(AnalyticsProjectionError::CapacityUnavailable)?;
    }
    let outcome = if input.general_rejected {
        AnalyticsOutcome::GeneralRejected
    } else if input
        .response
        .bundles
        .values()
        .any(|bundle| !bundle.bids.is_empty())
    {
        AnalyticsOutcome::Bids
    } else {
        AnalyticsOutcome::NoBid
    };
    AnalyticsSummary::new(outcome, admitted, attempted, successful, failed, elapsed)
        .map_err(|_error| AnalyticsProjectionError::InvalidInput)
}

fn validate_storage(input: &AnalyticsTerminalInput<'_>) -> Result<(), AnalyticsProjectionError> {
    if input.selected.len() > input.limits.recipient_capacity
        || input.receivers.len() > input.limits.receiver_capacity
        || input.response.bundles.len() > input.limits.receiver_capacity
    {
        return Err(AnalyticsProjectionError::CapacityUnavailable);
    }
    bounded_slots::<(&'static AnalyticsRegistration, RecipientGrants)>(
        input.limits.recipient_capacity,
    )?;
    bounded_slots::<AnalyticsReceiverFacts<'_>>(input.limits.receiver_capacity)
}

fn bounded_slots<T>(count: usize) -> Result<(), AnalyticsProjectionError> {
    let bytes = u64::try_from(count)
        .ok()
        .and_then(|population| {
            let width = u64::try_from(size_of::<T>()).ok()?;
            population.checked_mul(width)
        })
        .ok_or(AnalyticsProjectionError::CapacityUnavailable)?;
    checked_allocation_capacity(bytes)
        .map(|_layout| ())
        .map_err(|_error| AnalyticsProjectionError::CapacityUnavailable)
}

#[cfg(test)]
mod tests {
    use super::{
        AnalyticsProjection, AnalyticsProjectionError, AnalyticsProjectionLimits,
        AnalyticsReceiverFacts, AnalyticsReceivers, AnalyticsTerminalInput, project_terminal,
    };
    use crate::response::{BidderResultBundle, ErrorEntry, ResponseInput};
    use crate::targeting::Winner;
    use auctioneer_config_data::modules::{
        Access, DataAccess, GeneralFact, GeneralFactAccess, GeneralFactRequirement,
        GeneralPrecision, RecipientRequirements,
    };
    use auctioneer_config_data::types::{HostConfig, MediaType};
    use auctioneer_privacy::gcl::{CmpRecord, Gcl};
    use auctioneer_privacy::gvl::{Gvl, GvlStore};
    use auctioneer_privacy::module_decision::{DerivedReadSet, derived_analytics_allowed};
    use auctioneer_privacy::{Component, HostRestrictionSource, HostRestrictions, PrivacyContext};
    use auctioneer_provider::analytics::{
        AnalyticsOutcome, AnalyticsProvider, AnalyticsRegistration,
    };
    use auctioneer_provider::module_settings::analytics::SettingsMap;
    use auctioneer_provider::test_support::fake_analytics::{
        FakeAnalyticsProgram, FakeAnalyticsSettingsView, configured_endpoint,
        create_analytics_with_program,
    };
    use auctioneer_provider::{BidderName, ConfiguredEndpoint, ModuleError, TypedBid};
    use auctioneer_runtime::MonotonicInstant;
    use serde_json::json;
    use std::{collections::BTreeMap, iter, ptr, time::Duration};

    static SETTINGS: FakeAnalyticsSettingsView<'static> = FakeAnalyticsSettingsView {
        endpoint: Some("https://recipient.example.test/report"),
        forbid_construction: true,
    };

    fn endpoint(_settings: Option<&SettingsMap>) -> Result<ConfiguredEndpoint<'_>, ModuleError> {
        configured_endpoint(Some(&SETTINGS))
    }

    fn forbidden(_settings: Option<&SettingsMap>) -> Box<dyn AnalyticsProvider + '_> {
        create_analytics_with_program(SETTINGS, FakeAnalyticsProgram::ForbidConstruction)
    }

    const RECIPIENT: RecipientRequirements<'static> = RecipientRequirements {
        vendor_id: 8,
        purposes: &[1],
        legitimate_interests: &[],
        special_features: &[1],
    };

    static REGISTRY: [AnalyticsRegistration; 5] = [
        AnalyticsRegistration {
            key: "fake_analytics_omit",
            resource_contract: "fake_terminal_projection",
            data_access: DataAccess {
                ufpd: Access::Omit,
                precise_geo: Access::Omit,
                transaction_ids: Access::Omit,
            },
            recipient: RECIPIENT,
            endpoint,
            factory: forbidden,
        },
        AnalyticsRegistration {
            key: "fake_analytics_optional",
            resource_contract: "fake_terminal_projection",
            data_access: DataAccess {
                ufpd: Access::Optional,
                precise_geo: Access::Optional,
                transaction_ids: Access::Optional,
            },
            recipient: RECIPIENT,
            endpoint,
            factory: forbidden,
        },
        AnalyticsRegistration {
            key: "fake_analytics_required_ufpd",
            resource_contract: "fake_terminal_projection",
            data_access: DataAccess {
                ufpd: Access::Required,
                precise_geo: Access::Optional,
                transaction_ids: Access::Optional,
            },
            recipient: RECIPIENT,
            endpoint,
            factory: forbidden,
        },
        AnalyticsRegistration {
            key: "fake_analytics_required_geo",
            resource_contract: "fake_terminal_projection",
            data_access: DataAccess {
                ufpd: Access::Optional,
                precise_geo: Access::Required,
                transaction_ids: Access::Optional,
            },
            recipient: RECIPIENT,
            endpoint,
            factory: forbidden,
        },
        AnalyticsRegistration {
            key: "fake_analytics_required_tid",
            resource_contract: "fake_terminal_projection",
            data_access: DataAccess {
                ufpd: Access::Optional,
                precise_geo: Access::Optional,
                transaction_ids: Access::Required,
            },
            recipient: RECIPIENT,
            endpoint,
            factory: forbidden,
        },
    ];

    const PERMITTED: HostRestrictions = HostRestrictions {
        allow_fetch: true,
        allow_ids: true,
        allow_precise_geo: true,
        allow_user_fpd: true,
        allow_tid: true,
    };

    struct Host {
        restrictions: HostRestrictions,
        missing: Option<&'static str>,
    }

    impl HostRestrictionSource for Host {
        fn restrictions(&self, _requested: &str, _canonical: &str) -> HostRestrictions {
            self.restrictions
        }

        fn module_restrictions(&self, component: Component<'_>) -> Option<HostRestrictions> {
            let Component::Analytics(name) = component else {
                return None;
            };
            if self.missing == Some(name) {
                return None;
            }
            Some(self.restrictions)
        }
    }

    fn host() -> Host {
        Host {
            restrictions: PERMITTED,
            missing: None,
        }
    }

    fn no_reads() -> DerivedReadSet {
        DerivedReadSet::from_requirements(iter::empty())
    }

    fn read(fact: GeneralFact) -> DerivedReadSet {
        let precision = match fact {
            GeneralFact::UserCoordinates
            | GeneralFact::DeviceCoordinates
            | GeneralFact::DeviceIpv4
            | GeneralFact::DeviceIpv6 => Some(GeneralPrecision::Coarse),
            GeneralFact::UserKeywords
            | GeneralFact::UserId
            | GeneralFact::BuyerUid
            | GeneralFact::DeviceAdvertisingId
            | GeneralFact::SourceTid
            | GeneralFact::ImpressionTids => None,
        };
        DerivedReadSet::from_requirements(&[GeneralFactRequirement {
            fact,
            access: GeneralFactAccess::Optional,
            precision,
        }])
    }

    fn response(names: &[&str]) -> ResponseInput {
        ResponseInput {
            bidder_visible_tmax_ms: 29,
            auction_timestamp_ms: 0,
            return_all_bid_status: false,
            seatnonbid: BTreeMap::new(),
            bundles: names
                .iter()
                .map(|name| (BidderName::new(*name), BidderResultBundle::default()))
                .collect(),
            construction_diagnostics: BTreeMap::new(),
            prebid_errors: Vec::new(),
            prebid_warnings: Vec::new(),
        }
    }

    fn receivers<'a>(
        response: &'a ResponseInput,
        flags: &[(bool, bool, bool)],
    ) -> Vec<AnalyticsReceiverFacts<'a>> {
        assert_eq!(response.bundles.len(), flags.len());
        response
            .bundles
            .keys()
            .zip(flags)
            .map(
                |(requested, (attempted, successful, failed))| AnalyticsReceiverFacts {
                    requested,
                    attempted: *attempted,
                    successful: *successful,
                    failed: *failed,
                },
            )
            .collect()
    }

    // Logical component capacities only; no executable profile or Context qualification.
    fn input<'a>(
        response: &'a ResponseInput,
        receivers: &'a [AnalyticsReceiverFacts<'a>],
        privacy: &'a PrivacyContext,
        host: &'a Host,
        selected: &'a [&'static AnalyticsRegistration],
    ) -> AnalyticsTerminalInput<'a> {
        let request_started = MonotonicInstant::now();
        AnalyticsTerminalInput {
            privacy,
            reads: no_reads(),
            host_restrictions: Some(host),
            selected,
            response,
            winners: None,
            general_rejected: false,
            request_started,
            now: request_started
                .checked_add(Duration::from_millis(17))
                .unwrap(),
            receivers,
            limits: AnalyticsProjectionLimits {
                recipient_capacity: selected.len(),
                receiver_capacity: response.bundles.len().max(receivers.len()),
            },
        }
    }

    fn projected(input: &AnalyticsTerminalInput<'_>) -> AnalyticsProjection {
        project_terminal(input)
            .unwrap()
            .expect("authorized terminal projection must exist")
    }

    fn assert_absent(input: &AnalyticsTerminalInput<'_>) {
        assert_eq!(
            project_terminal(input)
                .unwrap()
                .map(|projection| projection.recipients.len()),
            None
        );
    }

    fn project_one(
        owner: &'static AnalyticsRegistration,
        reads: DerivedReadSet,
        host: &Host,
    ) -> Option<usize> {
        let response = response(&[]);
        let privacy = PrivacyContext::allow_all_no_scrub();
        let selected = [owner];
        let mut terminal = input(&response, &[], &privacy, host, &selected);
        terminal.reads = reads;
        project_terminal(&terminal).unwrap().map(|projection| {
            assert_eq!(projection.reads.ids(), reads.ids());
            assert_eq!(projection.reads.user_fpd(), reads.user_fpd());
            assert_eq!(projection.reads.tids(), reads.tids());
            assert_eq!(projection.reads.exact_geo(), reads.exact_geo());
            projection.recipients.len()
        })
    }

    fn mixed_transport_response() -> ResponseInput {
        let mut response = response(&["fake_a", "fake_b", "fake_c", "fake_d", "fake_e"]);
        for name in ["fake_a", "fake_b", "fake_c"] {
            response
                .bundles
                .get_mut(&BidderName::new(name))
                .unwrap()
                .dispatched = true;
        }
        response
            .bundles
            .get_mut(&BidderName::new("fake_a"))
            .unwrap()
            .bids
            .push(TypedBid {
                bid: serde_json::from_value(
                    json!({"id": "fake_bid", "impid": "fake_imp", "price": 1.5_f64}),
                )
                .unwrap(),
                media_type: MediaType::Banner,
                source_seat: None,
            });
        for name in ["fake_b", "fake_e"] {
            response
                .bundles
                .get_mut(&BidderName::new(name))
                .unwrap()
                .errors
                .push(ErrorEntry {
                    code: 4,
                    message: "fake decoder or preflight diagnostic".into(),
                });
        }
        response
    }

    #[test]
    fn terminal_projection_uses_distinct_transport_facts_not_bids_or_diagnostics() {
        let response = mixed_transport_response();
        let receivers = receivers(
            &response,
            &[
                (true, true, true),
                (true, true, false),
                (true, false, true),
                (false, false, false),
                (false, false, false),
            ],
        );
        assert_eq!(
            receivers
                .iter()
                .map(|row| row.requested.as_str())
                .collect::<Vec<_>>(),
            ["fake_a", "fake_b", "fake_c", "fake_d", "fake_e"]
        );
        assert_eq!(
            receivers
                .iter()
                .map(|row| (row.attempted, row.successful, row.failed))
                .collect::<Vec<_>>(),
            [
                (true, true, true),
                (true, true, false),
                (true, false, true),
                (false, false, false),
                (false, false, false)
            ]
        );
        assert!(
            response.bundles[&BidderName::new("fake_a")]
                .errors
                .is_empty()
        );
        assert!(response.bundles[&BidderName::new("fake_b")].bids.is_empty());
        assert_eq!(response.bundles[&BidderName::new("fake_b")].errors.len(), 1);
        assert_eq!(response.bundles[&BidderName::new("fake_e")].errors.len(), 1);
        let privacy = PrivacyContext::allow_all_no_scrub();
        let host = host();
        let selected = [&REGISTRY[1], &REGISTRY[0]];
        let winners = [Some(Winner {
            bidder: BidderName::new("fake_a"),
            bid_index: 0,
            price: 1.5_f64,
            has_deal: false,
        })];
        let mut terminal = input(&response, &receivers, &privacy, &host, &selected);
        terminal.winners = Some(&winners);
        assert_eq!(terminal.winners.unwrap().len(), 1);
        assert!(!terminal.general_rejected);
        assert_eq!(
            terminal
                .now
                .checked_duration_since(terminal.request_started),
            Some(Duration::from_millis(17))
        );
        let projection = projected(&terminal);
        assert_eq!(projection.summary.outcome(), AnalyticsOutcome::Bids);
        assert_eq!(projection.summary.admitted(), 5);
        assert_eq!(projection.summary.attempted(), 3);
        assert_eq!(projection.summary.successful(), 2);
        assert_eq!(projection.summary.failed(), 2);
        assert_eq!(projection.summary.elapsed(), Duration::from_millis(17));
        let [(first, first_grants), (second, _)] = projection.recipients.as_slice() else {
            panic!("two recipients expected");
        };
        assert!(ptr::eq(ptr::from_ref(*first), ptr::from_ref(&REGISTRY[1])));
        assert!(ptr::eq(ptr::from_ref(*second), ptr::from_ref(&REGISTRY[0])));
        assert!(first_grants.allow_work());
        assert!(!projection.reads.ids());
        assert!(!projection.reads.user_fpd());
        assert!(!projection.reads.tids());
        assert!(!projection.reads.exact_geo());
    }

    #[test]
    fn terminal_projection_keeps_requested_aliases_and_empty_successes_distinct() {
        let mut response = response(&["fake_alias_a", "fake_alias_b"]);
        for bundle in response.bundles.values_mut() {
            bundle.implementation = Some("fake_same_implementation");
            bundle.dispatched = true;
            assert!(bundle.bids.is_empty());
        }
        let receivers = receivers(&response, &[(true, true, false), (true, true, false)]);
        let privacy = PrivacyContext::allow_all_no_scrub();
        let host = host();
        let selected = [&REGISTRY[0]];
        let projection = projected(&input(&response, &receivers, &privacy, &host, &selected));
        assert_eq!(projection.summary.outcome(), AnalyticsOutcome::NoBid);
        assert_eq!(projection.summary.admitted(), 2);
        assert_eq!(projection.summary.attempted(), 2);
        assert_eq!(projection.summary.successful(), 2);
        assert_eq!(projection.summary.failed(), 0);
    }

    #[test]
    fn terminal_projection_general_rejection_has_only_original_admission_counts() {
        let response = response(&["fake_a", "fake_b", "fake_c"]);
        let receivers = receivers(&response, &[(false, false, false); 3]);
        let privacy = PrivacyContext::allow_all_no_scrub();
        let host = host();
        let selected = [&REGISTRY[0]];
        let mut terminal = input(&response, &receivers, &privacy, &host, &selected);
        terminal.general_rejected = true;
        assert!(terminal.general_rejected);
        let projection = projected(&terminal);
        assert_eq!(
            projection.summary.outcome(),
            AnalyticsOutcome::GeneralRejected
        );
        assert_eq!(projection.summary.admitted(), 3);
        assert_eq!(projection.summary.attempted(), 0);
        assert_eq!(projection.summary.successful(), 0);
        assert_eq!(projection.summary.failed(), 0);
    }

    #[test]
    fn terminal_projection_denial_precedes_invalid_terminal_data_and_clock() {
        let response = response(&["fake_a"]);
        let receivers = receivers(&response, &[(false, true, true)]);
        let privacy = PrivacyContext::allow_all_no_scrub();
        let denied_host = Host {
            restrictions: HostRestrictions {
                allow_fetch: false,
                ..PERMITTED
            },
            missing: None,
        };
        let selected = [&REGISTRY[0]];
        let mut terminal = input(&response, &receivers, &privacy, &denied_host, &selected);
        terminal.now = terminal.request_started;
        terminal.request_started = terminal.now.checked_add(Duration::from_millis(17)).unwrap();
        assert_absent(&terminal);
        let permitted = host();
        terminal.host_restrictions = Some(&permitted);
        assert_eq!(
            project_terminal(&terminal).err(),
            Some(AnalyticsProjectionError::ClockRegressed)
        );
    }

    #[test]
    fn terminal_projection_missing_host_facts_are_not_a_successful_denial() {
        let response = response(&[]);
        let privacy = PrivacyContext::allow_all_no_scrub();
        let host = Host {
            restrictions: HostRestrictions {
                allow_fetch: false,
                ..PERMITTED
            },
            missing: Some("fake_analytics_optional"),
        };
        for selected in [[&REGISTRY[0], &REGISTRY[1]], [&REGISTRY[1], &REGISTRY[0]]] {
            let mut terminal = input(&response, &[], &privacy, &host, &selected);
            assert_eq!(
                project_terminal(&terminal).err(),
                Some(AnalyticsProjectionError::HostUnavailable)
            );
            terminal.host_restrictions = None;
            assert_eq!(
                project_terminal(&terminal).err(),
                Some(AnalyticsProjectionError::HostUnavailable)
            );
        }
    }

    #[test]
    fn terminal_projection_unavailable_recipient_preserves_authorized_siblings() {
        static UNAVAILABLE: AnalyticsRegistration = AnalyticsRegistration {
            key: "fake_analytics_unavailable",
            resource_contract: "fake_terminal_projection",
            data_access: DataAccess {
                ufpd: Access::Omit,
                precise_geo: Access::Omit,
                transaction_ids: Access::Omit,
            },
            recipient: RecipientRequirements {
                vendor_id: 0,
                purposes: &[1],
                legitimate_interests: &[],
                special_features: &[],
            },
            endpoint,
            factory: forbidden,
        };
        let response = response(&[]);
        let privacy = PrivacyContext::allow_all_no_scrub();
        let host = host();
        for selected in [[&UNAVAILABLE, &REGISTRY[0]], [&REGISTRY[0], &UNAVAILABLE]] {
            testing_logger::setup();
            let terminal = input(&response, &[], &privacy, &host, &selected);
            let projection = project_terminal(&terminal).unwrap().unwrap();
            assert_eq!(projection.recipients.len(), 1);
            assert_eq!(projection.recipients[0].0.key, "fake_analytics_omit");
            testing_logger::validate(|captured| {
                assert_eq!(captured.len(), 1);
                assert_eq!(captured[0].target, "auctioneer::modules");
                assert_eq!(captured[0].level, log::Level::Warn);
                assert_eq!(
                    captured[0].body,
                    "analytics_recipient_unavailable; owner=fake_analytics_unavailable"
                );
            });
        }
        let selected = [&UNAVAILABLE];
        assert!(
            project_terminal(&input(&response, &[], &privacy, &host, &selected))
                .unwrap()
                .is_none()
        );
    }

    fn deleted_vendor_authorities(list: u16, cmp: u16) -> (GvlStore, Gcl) {
        use time::macros::datetime;
        let gvl = Gvl::load_from_json(
            &json!({
                "gvlSpecificationVersion": 3_u32, "tcfPolicyVersion": 5_u32,
                "vendorListVersion": list, "lastUpdated": "2026-07-01T00:00:00Z",
                "purposes": {"1": {"id": 1_u8, "name": "Purpose"}},
                "specialPurposes": {}, "features": {},
                "specialFeatures": {"1": {"id": 1_u8, "name": "Location"}},
                "vendors": {
                    "8": {"id": 8_u16, "name": "fake_consented", "purposes": [1_u8],
                        "legIntPurposes": [], "flexiblePurposes": [], "specialFeatures": [1_u8]},
                    "9": {"id": 9_u16, "name": "fake_deleted", "purposes": [1_u8],
                        "legIntPurposes": [], "flexiblePurposes": [], "specialFeatures": [1_u8],
                        "deletedDate": "2026-08-28T00:00:00Z"}
                }
            })
            .to_string(),
            None,
        )
        .unwrap();
        assert!(
            gvl.vendor(9)
                .unwrap()
                .is_deleted_at(datetime!(2026-08-29 12:00 UTC))
        );
        (
            GvlStore::for_test(vec![(3, u32::from(list), gvl)]),
            Gcl::for_test(
                vec![CmpRecord {
                    id: cmp,
                    deleted_date: None,
                }],
                datetime!(2027-01-01 00:00 UTC),
            ),
        )
    }

    fn deleted_vendor_policy() -> HostConfig {
        use auctioneer_config_data::types::{
            EnforceAlgo, PurposeEnforcement, SpecialFeatureEnforcement, TriState,
        };
        let mut policy = HostConfig::default();
        policy.gdpr.enabled = true;
        policy.gdpr.tcf2.enabled = true;
        policy.gdpr.tcf2.purposes.insert(
            1,
            PurposeEnforcement {
                enforce_algo: EnforceAlgo::Full,
                enforce_purpose: TriState::Enabled,
                enforce_vendors: TriState::Enabled,
                vendor_exceptions: Vec::new(),
            },
        );
        policy.gdpr.tcf2.special_features.insert(
            1,
            SpecialFeatureEnforcement {
                enforce: TriState::Enabled,
                vendor_exceptions: Vec::new(),
            },
        );
        policy
    }

    #[test]
    fn terminal_projection_deleted_vendor_cannot_silence_a_consented_sibling() {
        use auctioneer_config_data::types::AccountConfig;
        use auctioneer_openrtb::types::bid_request::BidRequest;
        use auctioneer_privacy::ResolveOptions;
        use auctioneer_privacy::module_decision::RecipientUnavailable;
        use auctioneer_privacy::tcf::parse_tcf_v2;
        use auctioneer_privacy::test_support::tc_encode::{
            VendorSectionSpec, encode_core, valid_core_spec, with_minimal_dv,
        };
        use time::macros::datetime;

        static DELETED: AnalyticsRegistration = AnalyticsRegistration {
            key: "fake_analytics_deleted",
            resource_contract: "fake_terminal_projection",
            data_access: DataAccess {
                ufpd: Access::Omit,
                precise_geo: Access::Omit,
                transaction_ids: Access::Omit,
            },
            recipient: RecipientRequirements {
                vendor_id: 9,
                ..RECIPIENT
            },
            endpoint,
            factory: forbidden,
        };
        let mut core = valid_core_spec();
        core.tcf_policy_version = 5;
        core.purposes_consent = vec![1];
        core.special_feature_optins = vec![1];
        core.vendor_consent = VendorSectionSpec::Bitfield {
            max_vendor_id: 9,
            set: vec![8, 9],
        };
        let request: BidRequest = serde_json::from_value(json!({
            "id": "fake_auction", "imp": [], "regs": {"gdpr": 1_i32},
            "user": {"consent": with_minimal_dv(&encode_core(&core))}
        }))
        .unwrap();
        let policy = deleted_vendor_policy();
        assert!(
            parse_tcf_v2(request.user.as_ref().unwrap().consent.as_deref().unwrap())
                .unwrap()
                .vendor_consent
                .contains(9)
        );
        let (store, gcl) = deleted_vendor_authorities(core.vendor_list_version, core.cmp_id);
        let privacy = PrivacyContext::resolve(
            &request,
            &AccountConfig::default(),
            &policy,
            &store,
            &gcl,
            datetime!(2026-08-29 12:00 UTC),
            ResolveOptions::default(),
        )
        .unwrap()
        .context;
        assert_eq!(
            privacy.recipient_decision(
                Component::Analytics(DELETED.key),
                &DELETED.recipient,
                Some(PERMITTED)
            ),
            Err(RecipientUnavailable::Regulatory)
        );
        assert!(
            privacy
                .recipient_decision(
                    Component::Analytics(REGISTRY[0].key),
                    &REGISTRY[0].recipient,
                    Some(PERMITTED)
                )
                .unwrap()
                .allow_work()
        );
        let response = response(&[]);
        let host = host();
        for selected in [[&DELETED, &REGISTRY[0]], [&REGISTRY[0], &DELETED]] {
            let projection = project_terminal(&input(&response, &[], &privacy, &host, &selected))
                .unwrap()
                .unwrap();
            assert_eq!(projection.recipients.len(), 1);
            assert_eq!(projection.recipients[0].0.key, "fake_analytics_omit");
        }
    }

    #[test]
    fn terminal_projection_required_ufpd_and_identifier_union_are_independent() {
        let denied = Host {
            restrictions: HostRestrictions {
                allow_ids: false,
                ..PERMITTED
            },
            missing: None,
        };
        let permitted = host();
        let response = response(&[]);
        let privacy = PrivacyContext::allow_all_no_scrub();
        let selected = [&REGISTRY[1]];
        let mut terminal = input(&response, &[], &privacy, &denied, &selected);
        terminal.reads = read(GeneralFact::UserId);
        let grants = terminal
            .privacy
            .recipient_decision(
                Component::Analytics(REGISTRY[1].key),
                &REGISTRY[1].recipient,
                terminal
                    .host_restrictions
                    .unwrap()
                    .module_restrictions(Component::Analytics(REGISTRY[1].key)),
            )
            .unwrap();
        assert!(grants.allow_user_fpd());
        assert!(!grants.allow_ids());
        assert!(terminal.reads.ids());
        assert!(!derived_analytics_allowed(
            terminal.reads,
            &REGISTRY[1].data_access,
            &grants
        ));
        assert_absent(&terminal);
        assert_eq!(
            project_one(&REGISTRY[1], read(GeneralFact::UserId), &permitted),
            Some(1)
        );
        assert_eq!(
            project_one(&REGISTRY[0], read(GeneralFact::UserId), &permitted),
            None
        );
        assert_eq!(project_one(&REGISTRY[2], no_reads(), &denied), None);
        assert_eq!(project_one(&REGISTRY[2], no_reads(), &permitted), Some(1));
        let denied_fpd = Host {
            restrictions: HostRestrictions {
                allow_user_fpd: false,
                ..PERMITTED
            },
            missing: None,
        };
        assert_eq!(
            project_one(&REGISTRY[1], read(GeneralFact::UserKeywords), &denied_fpd),
            None
        );
        assert_eq!(
            project_one(&REGISTRY[1], read(GeneralFact::UserKeywords), &permitted),
            Some(1)
        );
        assert_eq!(project_one(&REGISTRY[2], no_reads(), &denied_fpd), None);
    }

    #[test]
    fn terminal_projection_geo_union_requires_exact_capable_recipient_authority() {
        let coarse = Host {
            restrictions: HostRestrictions {
                allow_precise_geo: false,
                ..PERMITTED
            },
            missing: None,
        };
        let permitted = host();
        assert_eq!(
            project_one(&REGISTRY[1], read(GeneralFact::DeviceIpv4), &coarse),
            None
        );
        assert_eq!(
            project_one(&REGISTRY[1], read(GeneralFact::DeviceIpv4), &permitted),
            Some(1)
        );
        assert_eq!(
            project_one(&REGISTRY[0], read(GeneralFact::DeviceIpv4), &permitted),
            None
        );
        assert_eq!(project_one(&REGISTRY[3], no_reads(), &coarse), None);
        assert_eq!(project_one(&REGISTRY[3], no_reads(), &permitted), Some(1));
    }

    #[test]
    fn terminal_projection_tid_declaration_permission_and_requiredness_are_independent() {
        let denied = Host {
            restrictions: HostRestrictions {
                allow_tid: false,
                ..PERMITTED
            },
            missing: None,
        };
        let permitted = host();
        assert_eq!(
            project_one(&REGISTRY[0], read(GeneralFact::SourceTid), &permitted),
            None
        );
        assert_eq!(
            project_one(&REGISTRY[1], read(GeneralFact::SourceTid), &denied),
            None
        );
        assert_eq!(
            project_one(&REGISTRY[1], read(GeneralFact::SourceTid), &permitted),
            Some(1)
        );
        assert_eq!(project_one(&REGISTRY[4], no_reads(), &denied), None);
        assert_eq!(project_one(&REGISTRY[4], no_reads(), &permitted), Some(1));
    }

    #[test]
    fn terminal_projection_checks_each_capacity_with_adjacent_accepted_populations() {
        let response = response(&["fake_a", "fake_b"]);
        let receivers = receivers(&response, &[(false, false, false); 2]);
        let privacy = PrivacyContext::allow_all_no_scrub();
        let host = host();
        let selected = [&REGISTRY[0], &REGISTRY[1]];
        let mut terminal = input(&response, &receivers, &privacy, &host, &selected);
        terminal.limits.recipient_capacity = 1;
        assert_eq!(
            project_terminal(&terminal).err(),
            Some(AnalyticsProjectionError::CapacityUnavailable)
        );
        terminal.limits.recipient_capacity = 2;
        assert_eq!(projected(&terminal).recipients.len(), 2);
        terminal.limits.receiver_capacity = 1;
        assert_eq!(
            project_terminal(&terminal).err(),
            Some(AnalyticsProjectionError::CapacityUnavailable)
        );
        terminal.limits.receiver_capacity = 2;
        assert_eq!(projected(&terminal).summary.admitted(), 2);
        terminal.limits.recipient_capacity = usize::MAX;
        assert_eq!(
            project_terminal(&terminal).err(),
            Some(AnalyticsProjectionError::CapacityUnavailable)
        );
        terminal.limits.recipient_capacity = 2;
        assert_eq!(projected(&terminal).recipients.len(), 2);
        terminal.limits.receiver_capacity = usize::MAX;
        assert_eq!(
            project_terminal(&terminal).err(),
            Some(AnalyticsProjectionError::CapacityUnavailable)
        );
        terminal.limits.receiver_capacity = 2;
        assert_eq!(projected(&terminal).summary.admitted(), 2);
    }

    #[test]
    fn terminal_projection_refuses_duplicate_receivers_and_impossible_transport_flags() {
        let response = response(&["fake_a"]);
        let privacy = PrivacyContext::allow_all_no_scrub();
        let host = host();
        let selected = [&REGISTRY[0]];
        for flags in [(false, true, false), (false, false, true)] {
            let receivers = receivers(&response, &[flags]);
            let terminal = input(&response, &receivers, &privacy, &host, &selected);
            assert_eq!(
                project_terminal(&terminal).err(),
                Some(AnalyticsProjectionError::InvalidInput)
            );
        }
        let one = receivers(&response, &[(false, false, false)]);
        assert_eq!(one.len(), 1);
        let duplicated = [one[0], one[0]];
        let terminal = input(&response, &duplicated, &privacy, &host, &selected);
        assert_eq!(
            project_terminal(&terminal).err(),
            Some(AnalyticsProjectionError::InvalidInput)
        );
        assert_eq!(
            projected(&input(&response, &one, &privacy, &host, &selected))
                .summary
                .admitted(),
            1
        );
    }

    #[test]
    fn terminal_projection_general_rejection_cannot_relabel_attempted_work() {
        let mut response = response(&["fake_a"]);
        response
            .bundles
            .get_mut(&BidderName::new("fake_a"))
            .unwrap()
            .dispatched = true;
        let receivers = receivers(&response, &[(true, false, true)]);
        let privacy = PrivacyContext::allow_all_no_scrub();
        let host = host();
        let selected = [&REGISTRY[0]];
        let mut terminal = input(&response, &receivers, &privacy, &host, &selected);
        terminal.general_rejected = true;
        assert_eq!(
            project_terminal(&terminal).err(),
            Some(AnalyticsProjectionError::InvalidInput)
        );
        terminal.general_rejected = false;
        let projection = projected(&terminal);
        assert_eq!(projection.summary.outcome(), AnalyticsOutcome::NoBid);
        assert_eq!(projection.summary.attempted(), 1);
        assert_eq!(projection.summary.failed(), 1);
    }

    #[test]
    fn terminal_projection_empty_selection_builds_no_handoff_without_host_facts() {
        let response = response(&[]);
        let privacy = PrivacyContext::allow_all_no_scrub();
        let host = host();
        let mut terminal = input(&response, &[], &privacy, &host, &[]);
        terminal.host_restrictions = None;
        assert_absent(&terminal);
    }

    #[test]
    fn receiver_ledger_preserves_requested_aliases_and_overlapping_split_terminals() {
        let names = ["fake_alias_a", "fake_alias_b", "fake_untouched"].map(BidderName::new);
        let mut ledger = AnalyticsReceivers::capture(&names, 3).unwrap();
        assert_eq!(
            ledger
                .facts()
                .unwrap()
                .iter()
                .map(|row| row.requested.as_str())
                .collect::<Vec<_>>(),
            ["fake_alias_a", "fake_alias_b", "fake_untouched"]
        );
        assert_eq!(
            ledger
                .facts()
                .unwrap()
                .iter()
                .map(|row| (row.attempted, row.successful, row.failed))
                .collect::<Vec<_>>(),
            [
                (false, false, false),
                (false, false, false),
                (false, false, false)
            ]
        );
        assert_eq!(names.len(), 3);
        ledger.record(&names[0], true).unwrap();
        ledger.record(&names[0], true).unwrap();
        ledger.record(&names[0], false).unwrap();
        ledger.record(&names[1], false).unwrap();
        ledger.record(&names[1], false).unwrap();
        ledger.record(&names[1], true).unwrap();
        assert_eq!(ledger.facts().unwrap().len(), 3);
        assert_eq!(
            ledger
                .facts()
                .unwrap()
                .iter()
                .map(|row| (row.attempted, row.successful, row.failed))
                .collect::<Vec<_>>(),
            [
                (true, true, true),
                (true, true, true),
                (false, false, false)
            ]
        );
    }

    #[test]
    fn receiver_ledger_refuses_foreign_calls_without_changing_original_receivers() {
        let names = [BidderName::new("fake_original")];
        let mut ledger = AnalyticsReceivers::capture(&names, 1).unwrap();
        assert_eq!(
            ledger
                .facts()
                .unwrap()
                .iter()
                .map(|row| (row.attempted, row.successful, row.failed))
                .collect::<Vec<_>>(),
            [(false, false, false)]
        );
        assert_eq!(
            ledger.record(&BidderName::new("fake_foreign"), true),
            Err(AnalyticsProjectionError::InvalidInput)
        );
        assert_eq!(
            ledger
                .facts()
                .unwrap()
                .iter()
                .map(|row| row.requested.as_str())
                .collect::<Vec<_>>(),
            ["fake_original"]
        );
        assert_eq!(
            ledger
                .facts()
                .unwrap()
                .iter()
                .map(|row| (row.attempted, row.successful, row.failed))
                .collect::<Vec<_>>(),
            [(false, false, false)]
        );
        assert_eq!(names.len(), 1);
        ledger.record(&names[0], true).unwrap();
        assert_eq!(
            ledger
                .facts()
                .unwrap()
                .iter()
                .map(|row| (row.attempted, row.successful, row.failed))
                .collect::<Vec<_>>(),
            [(true, true, false)]
        );
    }

    #[test]
    fn receiver_order_is_checked_before_binary_search() {
        let reversed = [BidderName::new("fake_b"), BidderName::new("fake_a")];
        assert_eq!(
            AnalyticsReceivers::capture(&reversed, 2).err(),
            Some(AnalyticsProjectionError::InvalidInput)
        );
        let response = response(&["fake_a", "fake_b"]);
        let privacy = PrivacyContext::allow_all_no_scrub();
        let host = host();
        let selected = [&REGISTRY[0]];
        let mut rows = receivers(&response, &[(false, false, false), (false, false, false)]);
        rows.reverse();
        assert_eq!(
            project_terminal(&input(&response, &rows, &privacy, &host, &selected)).err(),
            Some(AnalyticsProjectionError::InvalidInput)
        );
    }

    #[test]
    fn receiver_ledger_capture_checks_each_population_without_collapsing_aliases() {
        let one = [BidderName::new("fake_alias_a")];
        assert_eq!(
            AnalyticsReceivers::capture(&one, 0).err(),
            Some(AnalyticsProjectionError::CapacityUnavailable)
        );
        let accepted = AnalyticsReceivers::capture(&one, 1).unwrap();
        assert_eq!(accepted.facts().unwrap().len(), 1);
        let duplicates = [
            BidderName::new("fake_alias_a"),
            BidderName::new("fake_alias_a"),
        ];
        assert_eq!(
            AnalyticsReceivers::capture(&duplicates, 2).err(),
            Some(AnalyticsProjectionError::InvalidInput)
        );
        let aliases = [
            BidderName::new("fake_alias_a"),
            BidderName::new("fake_alias_b"),
        ];
        let distinct = AnalyticsReceivers::capture(&aliases, 2).unwrap();
        assert_eq!(
            distinct
                .facts()
                .unwrap()
                .iter()
                .map(|row| row.requested.as_str())
                .collect::<Vec<_>>(),
            ["fake_alias_a", "fake_alias_b"]
        );
        assert_eq!(
            distinct
                .facts()
                .unwrap()
                .iter()
                .map(|row| (row.attempted, row.successful, row.failed))
                .collect::<Vec<_>>(),
            [(false, false, false), (false, false, false)]
        );
        assert_eq!(
            AnalyticsReceivers::capture(&aliases, usize::MAX).err(),
            Some(AnalyticsProjectionError::CapacityUnavailable)
        );
    }
}
